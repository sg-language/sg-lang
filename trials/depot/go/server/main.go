// The server of `depot` in Go, on net/http (choices 3444-3450), as ../../README.md describes it:
// the same answers as the servers in SG and Rust, held by ../../check.py to its model.
//
//	server PORT DIR
package main

import (
	"context"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"mime"
	"net/http"
	"os"
	"os/signal"
	"path/filepath"
	"sort"
	"strconv"
	"strings"
	"sync"
	"syscall"
	"time"
	"unicode/utf8"

	"depot/depot"
)

const (
	itemLimit = 65536
	formLimit = 1048576
	blobLimit = 1073741824
	piece     = 65536
)

type stored struct {
	ID      string   `json:"id"`
	Name    string   `json:"name"`
	Count   int64    `json:"count"`
	Tags    []string `json:"tags"`
	Version int64    `json:"version"`
}

type blob struct {
	size   int64
	sha256 string
}

type store struct {
	mu       sync.Mutex
	items    map[string]stored
	blobs    map[string]blob
	requests int64
	// The requests whose client went before an answer was begun.
	aborted int64
	written int64
	// Closed and made again each time an item is put, for those that wait for one.
	changed chan struct{}
	folder  string
}

func answer(w http.ResponseWriter, status int, value any) {
	w.Header().Set("Content-Type", "application/json")
	w.WriteHeader(status)
	_ = json.NewEncoder(w).Encode(value)
}

func refuse(w http.ResponseWriter, status int) {
	answer(w, status, map[string]string{"error": http.StatusText(status)})
}

// fileOf is the name of the file of a blob: the hex of its id's bytes, since macOS and Windows take
// "a" and "A" for one name.
func fileOf(id string) string {
	return hex.EncodeToString([]byte(id))
}

func validID(id string) bool {
	if len(id) < 1 || len(id) > 64 {
		return false
	}
	for i := 0; i < len(id); i++ {
		b := id[i]
		if !(b >= 'a' && b <= 'z' || b >= 'A' && b <= 'Z' || b >= '0' && b <= '9' || b == '_' || b == '-') {
			return false
		}
	}
	return true
}

// number reads a number of a query: missing without one, -1 for a text that is not 1 to 18 digits.
func number(r *http.Request, name string, missing int64) int64 {
	q := r.URL.Query()
	if !q.Has(name) {
		return missing
	}
	text := q.Get(name)
	if len(text) < 1 || len(text) > 18 {
		return -1
	}
	for i := 0; i < len(text); i++ {
		if text[i] < '0' || text[i] > '9' {
			return -1
		}
	}
	n, _ := strconv.ParseInt(text, 10, 64)
	return n
}

// tooLarge says whether a read failed on its limit.
func tooLarge(err error) bool {
	var limit *http.MaxBytesError
	return errors.As(err, &limit)
}

func (s *store) putItem(w http.ResponseWriter, r *http.Request) {
	id := r.PathValue("id")
	if !validID(id) {
		refuse(w, 400)
		return
	}
	body, err := io.ReadAll(http.MaxBytesReader(w, r.Body, itemLimit))
	if err != nil {
		if tooLarge(err) {
			refuse(w, 413)
		}
		return
	}
	var in struct {
		Name  *string   `json:"name"`
		Count *int64    `json:"count"`
		Tags  *[]string `json:"tags"`
	}
	if json.Unmarshal(body, &in) != nil || in.Name == nil || in.Count == nil || in.Tags == nil || len(*in.Name) < 1 || len(*in.Name) > 200 || len(*in.Tags) > 16 {
		refuse(w, 400)
		return
	}
	s.mu.Lock()
	item := stored{ID: id, Name: *in.Name, Count: *in.Count, Tags: *in.Tags, Version: 1}
	status := 201
	if old, ok := s.items[id]; ok {
		item.Version = old.Version + 1
		status = 200
	}
	s.items[id] = item
	close(s.changed)
	s.changed = make(chan struct{})
	s.mu.Unlock()
	answer(w, status, item)
}

func (s *store) getItem(w http.ResponseWriter, r *http.Request) {
	id := r.PathValue("id")
	if !validID(id) {
		refuse(w, 400)
		return
	}
	s.mu.Lock()
	item, ok := s.items[id]
	s.mu.Unlock()
	if !ok {
		refuse(w, 404)
		return
	}
	answer(w, 200, item)
}

func (s *store) deleteItem(w http.ResponseWriter, r *http.Request) {
	id := r.PathValue("id")
	if !validID(id) {
		refuse(w, 400)
		return
	}
	s.mu.Lock()
	_, ok := s.items[id]
	delete(s.items, id)
	s.mu.Unlock()
	if !ok {
		refuse(w, 404)
		return
	}
	w.WriteHeader(204)
}

func (s *store) list(w http.ResponseWriter, r *http.Request) {
	prefix := r.URL.Query().Get("prefix")
	page := number(r, "page", 0)
	size := number(r, "size", 20)
	if page < 0 || size < 1 || size > 100 {
		refuse(w, 400)
		return
	}
	s.mu.Lock()
	var ids []string
	for id := range s.items {
		if strings.HasPrefix(id, prefix) {
			ids = append(ids, id)
		}
	}
	sort.Strings(ids)
	chosen := []stored{}
	for at := page * size; at < int64(len(ids)) && at < (page+1)*size; at++ {
		chosen = append(chosen, s.items[ids[at]])
	}
	s.mu.Unlock()
	answer(w, 200, map[string]any{"total": len(ids), "items": chosen})
}

func (s *store) putBlob(w http.ResponseWriter, r *http.Request) {
	id := r.PathValue("id")
	if !validID(id) {
		refuse(w, 400)
		return
	}
	s.mu.Lock()
	s.written++
	part := filepath.Join(s.folder, fmt.Sprintf("%s.%d.part", fileOf(id), s.written))
	s.mu.Unlock()
	file, err := os.Create(part)
	if err != nil {
		refuse(w, 500)
		return
	}
	hash := sha256.New()
	size, err := io.CopyBuffer(io.MultiWriter(file, hash), http.MaxBytesReader(w, r.Body, blobLimit), make([]byte, piece))
	if closed := file.Close(); err == nil {
		err = closed
	}
	if err != nil {
		os.Remove(part)
		if tooLarge(err) {
			refuse(w, 413)
		}
		return
	}
	if err := os.Rename(part, filepath.Join(s.folder, fileOf(id))); err != nil {
		refuse(w, 500)
		return
	}
	sum := hex.EncodeToString(hash.Sum(nil))
	s.mu.Lock()
	_, old := s.blobs[id]
	s.blobs[id] = blob{size: size, sha256: sum}
	s.mu.Unlock()
	status := 201
	if old {
		status = 200
	}
	answer(w, status, map[string]any{"id": id, "size": size, "sha256": sum})
}

func (s *store) getBlob(w http.ResponseWriter, r *http.Request) {
	id := r.PathValue("id")
	if !validID(id) {
		refuse(w, 400)
		return
	}
	s.mu.Lock()
	b, ok := s.blobs[id]
	s.mu.Unlock()
	if !ok {
		refuse(w, 404)
		return
	}
	file, err := os.Open(filepath.Join(s.folder, fileOf(id)))
	if err != nil {
		refuse(w, 500)
		return
	}
	defer file.Close()
	w.Header().Set("Content-Type", "application/octet-stream")
	w.Header().Set("Content-Length", strconv.FormatInt(b.size, 10))
	w.WriteHeader(200)
	_, _ = io.CopyBuffer(w, file, make([]byte, piece))
}

func (s *store) deleteBlob(w http.ResponseWriter, r *http.Request) {
	id := r.PathValue("id")
	if !validID(id) {
		refuse(w, 400)
		return
	}
	s.mu.Lock()
	_, ok := s.blobs[id]
	delete(s.blobs, id)
	s.mu.Unlock()
	if !ok {
		refuse(w, 404)
		return
	}
	os.Remove(filepath.Join(s.folder, fileOf(id)))
	w.WriteHeader(204)
}

func upload(w http.ResponseWriter, r *http.Request) {
	r.Body = http.MaxBytesReader(w, r.Body, blobLimit)
	parts, err := r.MultipartReader()
	if err != nil {
		if errors.Is(err, http.ErrNotMultipart) {
			refuse(w, 415)
		} else {
			refuse(w, 400)
		}
		return
	}
	type file struct {
		Field    string  `json:"field"`
		FileName *string `json:"fileName"`
		Size     int64   `json:"size"`
		Sha256   string  `json:"sha256"`
	}
	fields := [][]string{}
	files := []file{}
	buffer := make([]byte, piece)
	fail := func(err error) {
		if tooLarge(err) {
			refuse(w, 413)
		} else {
			refuse(w, 400)
		}
	}
	for {
		// The raw part: nothing it says is decoded.
		part, err := parts.NextRawPart()
		if err == io.EOF {
			break
		}
		if err != nil {
			fail(err)
			return
		}
		_, params, err := mime.ParseMediaType(part.Header.Get("Content-Disposition"))
		if err != nil {
			refuse(w, 400)
			return
		}
		name := params["name"]
		fileName, isFile := params["filename"]
		if !isFile {
			value, err := io.ReadAll(io.LimitReader(part, 4194305))
			if err != nil {
				fail(err)
				return
			}
			if len(value) > 4194304 || !utf8.Valid(value) {
				refuse(w, 400)
				return
			}
			fields = append(fields, []string{name, string(value)})
			continue
		}
		hash := sha256.New()
		size, err := io.CopyBuffer(hash, part, buffer)
		if err != nil {
			fail(err)
			return
		}
		f := file{Field: name, Size: size, Sha256: hex.EncodeToString(hash.Sum(nil))}
		if safe, ok := depot.SafeFileName(fileName); ok {
			f.FileName = &safe
		}
		files = append(files, f)
	}
	answer(w, 200, map[string]any{"fields": fields, "files": files})
}

func form(w http.ResponseWriter, r *http.Request) {
	kind, _, err := mime.ParseMediaType(r.Header.Get("Content-Type"))
	if err != nil || kind != "application/x-www-form-urlencoded" {
		refuse(w, 415)
		return
	}
	r.Body = http.MaxBytesReader(w, r.Body, formLimit)
	if err := r.ParseForm(); err != nil {
		if tooLarge(err) {
			refuse(w, 413)
		} else {
			refuse(w, 400)
		}
		return
	}
	answer(w, 200, map[string]any{"values": r.PostForm})
}

func generate(w http.ResponseWriter, r *http.Request) {
	bytes := number(r, "bytes", -1)
	seed := number(r, "seed", -1)
	if bytes < 0 || bytes > blobLimit || seed < 0 {
		refuse(w, 400)
		return
	}
	w.Header().Set("Content-Type", "application/octet-stream")
	w.WriteHeader(200)
	// Sent at once, so that the body goes in chunks whatever its length.
	http.NewResponseController(w).Flush()
	generator := depot.NewGenerator(uint64(seed))
	buffer := make([]byte, piece)
	for left := bytes; left > 0; {
		take := min(int64(piece), left)
		generator.Fill(buffer[:take])
		if _, err := w.Write(buffer[:take]); err != nil {
			return
		}
		left -= take
	}
}

func slow(w http.ResponseWriter, r *http.Request) {
	ms := number(r, "ms", -1)
	if ms < 0 || ms > 60000 {
		refuse(w, 400)
		return
	}
	select {
	case <-time.After(time.Duration(ms) * time.Millisecond):
		answer(w, 200, map[string]int64{"slept": ms})
	case <-r.Context().Done():
	}
}

func (s *store) wait(w http.ResponseWriter, r *http.Request) {
	id := r.URL.Query().Get("id")
	ms := number(r, "ms", -1)
	if !validID(id) || ms < 0 || ms > 60000 {
		refuse(w, 400)
		return
	}
	limit := time.After(time.Duration(ms) * time.Millisecond)
	for {
		s.mu.Lock()
		item, ok := s.items[id]
		changed := s.changed
		s.mu.Unlock()
		if ok {
			answer(w, 200, item)
			return
		}
		select {
		case <-changed:
		case <-limit:
			w.WriteHeader(204)
			return
		case <-r.Context().Done():
			return
		}
	}
}

// A writer that tells whether an answer was begun; NewResponseController reaches the one it wraps.
type beginning struct {
	http.ResponseWriter
	began bool
}

func (b *beginning) WriteHeader(status int) {
	b.began = true
	b.ResponseWriter.WriteHeader(status)
}

func (b *beginning) Write(p []byte) (int, error) {
	b.began = true
	return b.ResponseWriter.Write(p)
}

func (b *beginning) Unwrap() http.ResponseWriter {
	return b.ResponseWriter
}

func (s *store) stats(w http.ResponseWriter, r *http.Request) {
	s.mu.Lock()
	defer s.mu.Unlock()
	// net/http keeps no limit of connections, so it refuses none.
	answer(w, 200, map[string]int64{"requests": s.requests, "items": int64(len(s.items)), "blobs": int64(len(s.blobs)), "refused": 0, "aborted": s.aborted})
}

func main() {
	if len(os.Args) != 3 {
		fmt.Fprintln(os.Stderr, "usage: server PORT DIR")
		os.Exit(2)
	}
	s := &store{items: map[string]stored{}, blobs: map[string]blob{}, changed: make(chan struct{}), folder: os.Args[2]}
	mux := http.NewServeMux()
	mux.HandleFunc("PUT /items/{id}", s.putItem)
	mux.HandleFunc("GET /items/{id}", s.getItem)
	mux.HandleFunc("DELETE /items/{id}", s.deleteItem)
	mux.HandleFunc("GET /items", s.list)
	mux.HandleFunc("PUT /blobs/{id}", s.putBlob)
	mux.HandleFunc("GET /blobs/{id}", s.getBlob)
	mux.HandleFunc("DELETE /blobs/{id}", s.deleteBlob)
	mux.HandleFunc("POST /upload", upload)
	mux.HandleFunc("POST /form", form)
	mux.HandleFunc("GET /gen", generate)
	mux.HandleFunc("GET /slow", slow)
	mux.HandleFunc("GET /wait", s.wait)
	mux.HandleFunc("GET /stats", s.stats)
	counted := http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		s.mu.Lock()
		s.requests++
		s.mu.Unlock()
		began := &beginning{ResponseWriter: w}
		mux.ServeHTTP(began, r)
		// The request's context is cancelled when its client's connection closes.
		if !began.began && r.Context().Err() != nil {
			s.mu.Lock()
			s.aborted++
			s.mu.Unlock()
		}
	})
	server := &http.Server{Addr: "127.0.0.1:" + os.Args[1], Handler: counted}
	stop, cancel := signal.NotifyContext(context.Background(), os.Interrupt, syscall.SIGTERM)
	defer cancel()
	// What is served has ended once Shutdown returns, after the listener has closed.
	shut := make(chan struct{})
	go func() {
		<-stop.Done()
		ended, done := context.WithTimeout(context.Background(), 25*time.Second)
		defer done()
		_ = server.Shutdown(ended)
		close(shut)
	}()
	if err := server.ListenAndServe(); err != nil && !errors.Is(err, http.ErrServerClosed) {
		fmt.Fprintln(os.Stderr, "server:", err)
		os.Exit(1)
	}
	<-shut
}
