// The server of HTTP in Go, on `net/http` of its library: what `../README.md` says every server
// of this folder answers.
//
//	web PORT [--http2] [--tls CHAIN KEY] [--log-file PATH] [--log-net HOST:PORT]
//
// How the server is made (a `ServeMux` with the method in its patterns, `http.Server` as it comes, HTTP/2 without
// TLS by its `Protocols`) is that of `frameworks/go-stdlib` of HttpArena (https://github.com/http-arena/HttpArena, commit 3ac680cc, MIT, (c)
// 2026 Diogo Martins). What each path answers is ours, written with the library as its documentation shows.
package main

import (
	"crypto/sha256"
	"crypto/tls"
	"encoding/hex"
	"encoding/json/v2"
	"fmt"
	"io"
	"log/slog"
	"net"
	"net/http"
	"os"
	"strconv"
	"strings"
	"sync"
	"time"
)

const (
	pageBytes     = 1024
	largeBytes    = 102400
	megabyteBytes = 1048576
	pieceBytes    = 65536
	downloadBytes = 10485760
	chunkCount    = 100
	every         = 100 * time.Millisecond
)

// Byte O of every body made here is 32 + O % 64, so that each piece of 64 KB is the same. It is made when it is first asked for.
var pattern = sync.OnceValue(func() []byte {
	made := make([]byte, megabyteBytes)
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

func respond(w http.ResponseWriter, status int, kind string, body []byte) {
	w.Header().Set("Content-Type", kind)
	w.Header().Set("Content-Length", strconv.Itoa(len(body)))
	w.WriteHeader(status)
	w.Write(body)
}

func ping(w http.ResponseWriter, r *http.Request) {
	if log != nil {
		log.LogAttrs(r.Context(), slog.LevelInfo, "request served", slog.String("method", r.Method), slog.String("path", r.URL.Path),
			slog.Int("status", 200), slog.String("agent", r.UserAgent()))
	}
	respond(w, 200, "text/plain", []byte("pong"))
}

func page(w http.ResponseWriter, r *http.Request) {
	respond(w, 200, "text/html", pattern()[:pageBytes])
}

func large(w http.ResponseWriter, r *http.Request) {
	respond(w, 200, "application/octet-stream", pattern()[:largeBytes])
}

func megabyte(w http.ResponseWriter, r *http.Request) {
	respond(w, 200, "application/octet-stream", pattern())
}

func last(w http.ResponseWriter, r *http.Request) {
	w.Header().Set("Connection", "close")
	large(w, r)
}

// One service calling another: who calls is asked, and the number of the request goes back with the answer.
func call(w http.ResponseWriter, r *http.Request) {
	if r.Header.Get("Authorization") == "" {
		respond(w, 401, "text/plain", []byte("who is it"))
		return
	}
	w.Header().Set("X-Request-Id", r.Header.Get("X-Request-Id"))
	respond(w, 200, "text/plain", []byte("pong"))
}

func takeOrder(w http.ResponseWriter, r *http.Request) {
	var o order
	if err := json.UnmarshalRead(r.Body, &o); err != nil {
		respond(w, 400, "text/plain", []byte("not an order"))
		return
	}
	made := receipt{ID: o.ID, Customer: o.Customer, Currency: o.Currency, Lines: o.Lines}
	for i := range made.Lines {
		made.Lines[i].Cents *= made.Lines[i].Quantity
		made.Total += made.Lines[i].Cents
	}
	body, err := json.Marshal(made)
	if err != nil {
		respond(w, 500, "text/plain", []byte("no receipt"))
		return
	}
	respond(w, 200, "application/json", body)
}

func upload(w http.ResponseWriter, r *http.Request) {
	h := sha256.New()
	if _, err := io.CopyBuffer(h, r.Body, make([]byte, pieceBytes)); err != nil {
		w.WriteHeader(400)
		return
	}
	respond(w, 200, "text/plain", []byte(hex.EncodeToString(h.Sum(nil))))
}

// What a form brought: its fields and the bytes of their names and values, its files and theirs.
func form(w http.ResponseWriter, r *http.Request) {
	var fields, bytes, files, size int64
	if strings.HasPrefix(r.Header.Get("Content-Type"), "multipart/form-data") {
		parts, err := r.MultipartReader()
		for err == nil {
			part, e := parts.NextPart()
			if e == io.EOF {
				break
			}
			if e != nil {
				err = e
				break
			}
			n, e := io.Copy(io.Discard, part)
			err = e
			if part.FileName() == "" {
				fields++
				bytes += int64(len(part.FormName())) + n
			} else {
				files++
				size += n
			}
		}
		if err != nil {
			w.WriteHeader(400)
			return
		}
	} else {
		if err := r.ParseForm(); err != nil {
			w.WriteHeader(400)
			return
		}
		for name, values := range r.PostForm {
			for _, value := range values {
				fields++
				bytes += int64(len(name) + len(value))
			}
		}
	}
	respond(w, 200, "text/plain", fmt.Appendf(nil, "fields=%d bytes=%d files=%d size=%d\n", fields, bytes, files, size))
}

func download(w http.ResponseWriter, r *http.Request) {
	w.Header().Set("Content-Type", "application/octet-stream")
	w.Header().Set("Content-Length", strconv.Itoa(downloadBytes))
	for range downloadBytes / pieceBytes {
		if _, err := w.Write(pattern()[:pieceBytes]); err != nil {
			return
		}
	}
}

func chunks(w http.ResponseWriter, r *http.Request) {
	w.Header().Set("Content-Type", "text/csv")
	flusher := http.NewResponseController(w)
	for range chunkCount {
		if _, err := w.Write(pattern()[:pageBytes]); err != nil {
			return
		}
		flusher.Flush()
	}
}

// An event each 100 ms until the client is gone, each with the moment it was due, so that one that is
// late is seen to be.
func events(more string) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Content-Type", "text/event-stream")
		w.Header().Set("Cache-Control", "no-cache")
		flusher := http.NewResponseController(w)
		if flusher.Flush() != nil {
			return
		}
		due := time.Now()
		timer := time.NewTimer(every)
		defer timer.Stop()
		for {
			due = due.Add(every)
			timer.Reset(time.Until(due))
			select {
			case <-timer.C:
			case <-r.Context().Done():
				return
			}
			if _, err := fmt.Fprintf(w, "data: %d%s\n\n", due.UnixMicro(), more); err != nil || flusher.Flush() != nil {
				return
			}
		}
	}
}

func fail(err error) {
	fmt.Fprintln(os.Stderr, "web:", err)
	os.Exit(1)
}

func usage() {
	fmt.Fprintln(os.Stderr, "usage: web PORT [--http2] [--tls CHAIN KEY] [--log-file PATH] [--log-net HOST:PORT]")
	os.Exit(2)
}

func main() {
	args := os.Args[1:]
	if len(args) == 0 {
		usage()
	}
	port, chain, key, http2 := args[0], "", "", false
	for i := 1; i < len(args); {
		switch {
		case args[i] == "--http2":
			http2 = true
			i++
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

	mux := http.NewServeMux()
	mux.HandleFunc("GET /ping", ping)
	mux.HandleFunc("GET /page", page)
	mux.HandleFunc("GET /large", large)
	mux.HandleFunc("GET /last", last)
	mux.HandleFunc("GET /megabyte", megabyte)
	mux.HandleFunc("GET /call", call)
	mux.HandleFunc("GET /download", download)
	mux.HandleFunc("GET /chunks", chunks)
	mux.HandleFunc("GET /events", events(""))
	long := sync.OnceValue(func() http.HandlerFunc { return events(" " + string(pattern()[:pageBytes])) })
	mux.HandleFunc("GET /events/long", func(w http.ResponseWriter, r *http.Request) { long()(w, r) })
	mux.HandleFunc("POST /json", takeOrder)
	mux.HandleFunc("POST /upload", upload)
	mux.HandleFunc("POST /form", form)

	var protocols http.Protocols
	protocols.SetHTTP1(!http2)
	protocols.SetHTTP2(http2)
	protocols.SetUnencryptedHTTP2(http2)
	// A connection of TLS is agreed on with X25519 and nothing else, as in the other servers of this folder (`../README.md`).
	server := &http.Server{Addr: ":" + port, Handler: mux, Protocols: &protocols,
		TLSConfig: &tls.Config{MinVersion: tls.VersionTLS13, CurvePreferences: []tls.CurveID{tls.X25519}}}
	if chain != "" {
		fail(server.ListenAndServeTLS(chain, key))
	}
	fail(server.ListenAndServe())
}
