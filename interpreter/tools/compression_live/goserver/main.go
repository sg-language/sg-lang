// The server of tools/compression_live/run.sh: Go's net/http answering bodies that its own
// compress/gzip, compress/zlib and compress/flate wrote, for std.http's HttpClient to open (choices
// 3489 and 3490). `/gzip`, `/zlib` and `/bare` take `size` (bytes of text) and `level`; the body
// goes in chunks as the writer gives it, flushed every 64 KB when `flush=1`; `/members` is two
// members of gzip one after the other. Every answer says the SHA-256 of the text in `x-sha256`
// and what the client asked for in `x-asked`. Listens on the address it is given.
package main

import (
	"compress/flate"
	"compress/gzip"
	"compress/zlib"
	"crypto/sha256"
	"encoding/hex"
	"fmt"
	"io"
	"math/rand"
	"net/http"
	"os"
	"strconv"
)

// Text that compresses as a page does: words of a small list in an order of a fixed seed.
func text(size int) []byte {
	words := []string{"the ", "quick ", "brown ", "fox ", "jumps ", "over ", "lazy ", "dog ", "and ", "a ", "page ", "of ", "text\n"}
	r := rand.New(rand.NewSource(int64(size)))
	out := make([]byte, 0, size+16)
	for len(out) < size {
		out = append(out, words[r.Intn(len(words))]...)
	}
	return out[:size]
}

type flusher interface {
	io.WriteCloser
	Flush() error
}

func serve(w http.ResponseWriter, r *http.Request, coding string, make func(io.Writer, int) (flusher, error)) {
	size, _ := strconv.Atoi(r.URL.Query().Get("size"))
	level, err := strconv.Atoi(r.URL.Query().Get("level"))
	if err != nil {
		level = -1
	}
	body := text(size)
	sum := sha256.Sum256(body)
	w.Header().Set("x-sha256", hex.EncodeToString(sum[:]))
	w.Header().Set("x-asked", r.Header.Get("Accept-Encoding"))
	w.Header().Set("content-encoding", coding)
	w.Header().Set("content-type", "text/plain")
	z, err := make(w, level)
	if err != nil {
		http.Error(w, err.Error(), 500)
		return
	}
	flush := r.URL.Query().Get("flush") == "1"
	for at := 0; at < len(body); at += 65536 {
		end := min(at+65536, len(body))
		z.Write(body[at:end])
		if flush {
			z.Flush()
			w.(http.Flusher).Flush()
		}
	}
	z.Close()
}

func main() {
	http.HandleFunc("/gzip", func(w http.ResponseWriter, r *http.Request) {
		serve(w, r, "gzip", func(w io.Writer, level int) (flusher, error) { return gzip.NewWriterLevel(w, level) })
	})
	http.HandleFunc("/zlib", func(w http.ResponseWriter, r *http.Request) {
		serve(w, r, "deflate", func(w io.Writer, level int) (flusher, error) { return zlib.NewWriterLevel(w, level) })
	})
	http.HandleFunc("/bare", func(w http.ResponseWriter, r *http.Request) {
		serve(w, r, "deflate", func(w io.Writer, level int) (flusher, error) { return flate.NewWriter(w, level) })
	})
	http.HandleFunc("/members", func(w http.ResponseWriter, r *http.Request) {
		one, two := text(100000), text(50000)
		sum := sha256.Sum256(append(append([]byte{}, one...), two...))
		w.Header().Set("x-sha256", hex.EncodeToString(sum[:]))
		w.Header().Set("x-asked", r.Header.Get("Accept-Encoding"))
		w.Header().Set("content-encoding", "gzip")
		for _, part := range [][]byte{one, two} {
			z := gzip.NewWriter(w)
			z.Write(part)
			z.Close()
		}
	})
	if err := http.ListenAndServe(os.Args[1], nil); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}
