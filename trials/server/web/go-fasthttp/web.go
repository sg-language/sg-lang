// The server of HTTP/1.1 in Go, on `fasthttp`: what `../README.md` says every server of this folder
// answers.
//
//	web PORT [--tls CHAIN KEY] [--log-file PATH] [--log-net HOST:PORT]
//
// How the server is made (a server and a listener of its own, `reuseport`, for each processor, and a
// `switch` over the paths) is that of `frameworks/go-fasthttp` of HttpArena
// (https://github.com/http-arena/HttpArena, commit 3ac680cc, MIT, (c) 2026 Diogo Martins). Ours are what each
// path answers and `StreamRequestBody`, without which a body is held whole before it is read.
package main

import (
	"bufio"
	"crypto/sha256"
	"crypto/tls"
	"encoding/hex"
	"encoding/json/v2"
	"fmt"
	"io"
	"log/slog"
	"mime/multipart"
	"net"
	"os"
	"runtime"
	"strings"
	"sync"
	"time"

	"github.com/valyala/fasthttp"
	"github.com/valyala/fasthttp/reuseport"
)

const (
	pieceBytes    = 65536
	downloadBytes = 10485760
	chunkCount    = 100
	every         = 100 * time.Millisecond
)

// Byte O of every body made here is 32 + O % 64, so that each piece of 64 KB is the same. It is made when it is first asked for.
var pattern = sync.OnceValue(func() []byte {
	made := make([]byte, 102400)
	for i := range made {
		made[i] = byte(32 + i%64)
	}
	return made
})

var log *slog.Logger

type orderLine struct {
	Sku      string `json:"sku"`
	Name     string `json:"name"`
	Quantity int64  `json:"quantity"`
	Cents    int64  `json:"cents"`
}

type order struct {
	ID       int64       `json:"id"`
	Customer string      `json:"customer"`
	Email    string      `json:"email"`
	Currency string      `json:"currency"`
	Paid     bool        `json:"paid"`
	Lines    []orderLine `json:"lines"`
}

type receipt struct {
	ID       int64       `json:"id"`
	Customer string      `json:"customer"`
	Currency string      `json:"currency"`
	Lines    []orderLine `json:"lines"`
	Total    int64       `json:"total"`
}

func respond(ctx *fasthttp.RequestCtx, status int, kind string, body []byte) {
	ctx.SetStatusCode(status)
	ctx.SetContentType(kind)
	ctx.SetBody(body)
}

func ping(ctx *fasthttp.RequestCtx) {
	if log != nil {
		log.LogAttrs(ctx, slog.LevelInfo, "request served", slog.String("method", string(ctx.Method())), slog.String("path", string(ctx.Path())),
			slog.Int("status", 200), slog.String("agent", string(ctx.UserAgent())))
	}
	respond(ctx, 200, "text/plain", []byte("pong"))
}

func takeOrder(ctx *fasthttp.RequestCtx) {
	var o order
	if err := json.Unmarshal(ctx.PostBody(), &o); err != nil {
		respond(ctx, 400, "text/plain", []byte("not an order"))
		return
	}
	made := receipt{ID: o.ID, Customer: o.Customer, Currency: o.Currency, Lines: o.Lines}
	for i := range made.Lines {
		made.Lines[i].Cents *= made.Lines[i].Quantity
		made.Total += made.Lines[i].Cents
	}
	body, err := json.Marshal(made)
	if err != nil {
		respond(ctx, 500, "text/plain", []byte("no receipt"))
		return
	}
	respond(ctx, 200, "application/json", body)
}

func upload(ctx *fasthttp.RequestCtx) {
	h := sha256.New()
	if _, err := io.CopyBuffer(h, ctx.RequestBodyStream(), make([]byte, pieceBytes)); err != nil {
		ctx.SetStatusCode(400)
		return
	}
	respond(ctx, 200, "text/plain", []byte(hex.EncodeToString(h.Sum(nil))))
}

// What a form brought: its fields and the bytes of their names and values, its files and theirs.
func form(ctx *fasthttp.RequestCtx) {
	var fields, bytes, files, size int64
	if strings.HasPrefix(string(ctx.Request.Header.ContentType()), "multipart/form-data") {
		parts := multipart.NewReader(ctx.RequestBodyStream(), string(ctx.Request.Header.MultipartFormBoundary()))
		for {
			part, err := parts.NextPart()
			if err == io.EOF {
				break
			}
			if err != nil {
				ctx.SetStatusCode(400)
				return
			}
			n, err := io.Copy(io.Discard, part)
			if err != nil {
				ctx.SetStatusCode(400)
				return
			}
			if part.FileName() == "" {
				fields++
				bytes += int64(len(part.FormName())) + n
			} else {
				files++
				size += n
			}
		}
	} else {
		for name, value := range ctx.PostArgs().All() {
			fields++
			bytes += int64(len(name) + len(value))
		}
	}
	respond(ctx, 200, "text/plain", fmt.Appendf(nil, "fields=%d bytes=%d files=%d size=%d\n", fields, bytes, files, size))
}

// The pattern read for as many bytes as asked, in the pieces fasthttp asks for.
type repeated struct{ at int }

func (r *repeated) Read(to []byte) (int, error) {
	n := copy(to, pattern()[r.at%64:pieceBytes])
	r.at += n
	return n, nil
}

func download(ctx *fasthttp.RequestCtx) {
	ctx.SetContentType("application/octet-stream")
	ctx.SetBodyStream(io.LimitReader(&repeated{}, downloadBytes), downloadBytes)
}

func chunks(ctx *fasthttp.RequestCtx) {
	ctx.SetContentType("text/csv")
	ctx.SetBodyStreamWriter(func(w *bufio.Writer) {
		for range chunkCount {
			if _, err := w.Write(pattern()[:1024]); err != nil || w.Flush() != nil {
				return
			}
		}
	})
}

// An event each 100 ms until the client is gone, each with the moment it was due, so that one that is
// late is seen to be. fasthttp tells of a client that is gone by the write that fails.
func events(ctx *fasthttp.RequestCtx, more string) {
	ctx.SetContentType("text/event-stream")
	ctx.Response.Header.Set("Cache-Control", "no-cache")
	ctx.SetBodyStreamWriter(func(w *bufio.Writer) {
		due := time.Now()
		for {
			due = due.Add(every)
			time.Sleep(time.Until(due))
			if _, err := fmt.Fprintf(w, "data: %d%s\n\n", due.UnixMicro(), more); err != nil || w.Flush() != nil {
				return
			}
		}
	})
}

func handler(ctx *fasthttp.RequestCtx) {
	path := string(ctx.Path())
	switch string(ctx.Method()) {
	case "GET":
		switch path {
		case "/ping":
			ping(ctx)
		case "/page":
			respond(ctx, 200, "text/html", pattern()[:1024])
		case "/large":
			respond(ctx, 200, "application/octet-stream", pattern())
		case "/last":
			ctx.SetConnectionClose()
			respond(ctx, 200, "application/octet-stream", pattern())
		case "/download":
			download(ctx)
		case "/chunks":
			chunks(ctx)
		case "/events":
			events(ctx, "")
		case "/events/long":
			events(ctx, " "+string(pattern()[:1024]))
		default:
			ctx.SetStatusCode(fasthttp.StatusNotFound)
		}
	case "POST":
		switch path {
		case "/json":
			takeOrder(ctx)
		case "/upload":
			upload(ctx)
		case "/form":
			form(ctx)
		default:
			ctx.SetStatusCode(fasthttp.StatusNotFound)
		}
	default:
		ctx.SetStatusCode(fasthttp.StatusMethodNotAllowed)
	}
}

func fail(err error) {
	fmt.Fprintln(os.Stderr, "web:", err)
	os.Exit(1)
}

func usage() {
	fmt.Fprintln(os.Stderr, "usage: web PORT [--tls CHAIN KEY] [--log-file PATH] [--log-net HOST:PORT]")
	os.Exit(2)
}

func main() {
	args := os.Args[1:]
	if len(args) == 0 {
		usage()
	}
	port, chain, key := args[0], "", ""
	for i := 1; i < len(args); {
		switch {
		case args[i] == "--tls" && i+2 < len(args):
			chain, key = args[i+1], args[i+2]
			i += 3
		case args[i] == "--log-file" && i+1 < len(args):
			file, err := os.OpenFile(args[i+1], os.O_APPEND|os.O_CREATE|os.O_WRONLY, 0o600)
			if err != nil {
				fail(err)
			}
			log = slog.New(slog.NewJSONHandler(file, nil))
			i += 2
		case args[i] == "--log-net" && i+1 < len(args):
			conn, err := net.Dial("tcp", args[i+1])
			if err != nil {
				fail(err)
			}
			log = slog.New(slog.NewJSONHandler(conn, nil))
			i += 2
		default:
			usage()
		}
	}

	var wg sync.WaitGroup
	for range runtime.NumCPU() {
		listener, err := reuseport.Listen("tcp4", ":"+port)
		if err != nil {
			fail(err)
		}
		wg.Go(func() {
			server := &fasthttp.Server{
				Handler:            handler,
				MaxRequestBodySize: 25 * 1024 * 1024, // 25 MB
				StreamRequestBody:  true,
				// A form of parts is read as it comes, by `form`.
				DisablePreParseMultipartForm: true,
				// A connection of TLS is agreed on with X25519 and nothing else, as in the other servers of this folder (`../README.md`).
				TLSConfig: &tls.Config{MinVersion: tls.VersionTLS13, CurvePreferences: []tls.CurveID{tls.X25519}},
			}
			if chain != "" {
				fail(server.ServeTLS(listener, chain, key))
			}
			fail(server.Serve(listener))
		})
	}
	wg.Wait()
}
