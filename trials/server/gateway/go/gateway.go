// The gateway in Go, on `httputil.ReverseProxy` of its library: what `../README.md` says every gateway of
// this folder does.
//
//	gateway PORT [--http2] BACKEND BACKEND...
//
// The proxy is written as its documentation shows, with `Rewrite`. What it leaves to the program is here: which
// back end is asked, and that the next is when one does not answer, which is a `RoundTripper` over `http.Transport`.
package main

import (
	"errors"
	"fmt"
	"net/http"
	"net/http/httputil"
	"os"
	"sync"
	"sync/atomic"
	"time"
)

// How long a back end that did not answer is left alone.
const leftAlone = time.Second

type backend struct {
	address string
	// When it is asked again, in nanoseconds since the start; 0 for one that answers.
	again atomic.Int64
}

// The back ends in turn, those left alone passed over.
type balancer struct {
	backends []*backend
	turn     atomic.Uint64
	began    time.Time
	over     http.RoundTripper
}

func (b *balancer) next(but *backend) *backend {
	first, now := b.turn.Add(1), int64(time.Since(b.began))
	var some *backend
	for i := range uint64(len(b.backends)) {
		one := b.backends[(first+i)%uint64(len(b.backends))]
		if one == but {
			continue
		}
		if one.again.Load() <= now {
			return one
		}
		if some == nil {
			some = one
		}
	}
	return some
}

func (b *balancer) RoundTrip(asked *http.Request) (*http.Response, error) {
	var tried *backend
	for {
		one := b.next(tried)
		if one == nil {
			return nil, errors.New("no other back end")
		}
		// The request is the caller's, so its copy is what gets the address.
		request, url := *asked, *asked.URL
		url.Host = one.address
		request.URL = &url
		answer, err := b.over.RoundTrip(&request)
		if err == nil {
			if one.again.Load() != 0 {
				one.again.Store(0)
			}
			return answer, nil
		}
		if asked.Context().Err() != nil {
			return nil, err
		}
		one.again.Store(int64(time.Since(b.began) + leftAlone))
		// A body may have been read, and there is none to send again.
		if tried != nil || asked.Body != nil {
			return nil, err
		}
		tried = one
	}
}

// The buffers bodies go through, kept from one answer to the next.
type buffers struct{ sync.Pool }

func (b *buffers) Get() []byte  { return *b.Pool.Get().(*[]byte) }
func (b *buffers) Put(x []byte) { b.Pool.Put(&x) }

func main() {
	args, http2 := os.Args[1:], false
	if len(args) > 1 && args[1] == "--http2" {
		http2 = true
		args = append(args[:1:1], args[2:]...)
	}
	if len(args) < 2 {
		fmt.Fprintln(os.Stderr, "usage: gateway PORT [--http2] BACKEND BACKEND...")
		os.Exit(2)
	}
	var backends []*backend
	for _, address := range args[1:] {
		backends = append(backends, &backend{address: address})
	}
	proxy := &httputil.ReverseProxy{
		Rewrite: func(r *httputil.ProxyRequest) {
			r.Out.URL.Scheme = "http"
			r.Out.Host = ""
			r.Out.Header.Del("Expect")
			r.SetXForwarded()
		},
		ModifyResponse: func(answer *http.Response) error {
			answer.Header.Add("Via", "1.1 gateway")
			return nil
		},
		// Two idle connections for each host are the library's own number, for a client that asks many.
		Transport:  &balancer{backends: backends, began: time.Now(), over: &http.Transport{MaxIdleConnsPerHost: 1000, DisableCompression: true}},
		BufferPool: &buffers{sync.Pool{New: func() any { b := make([]byte, 64<<10); return &b }}},
		ErrorHandler: func(w http.ResponseWriter, r *http.Request, err error) {
			w.WriteHeader(http.StatusBadGateway)
		},
	}
	var protocols http.Protocols
	protocols.SetHTTP1(!http2)
	protocols.SetUnencryptedHTTP2(http2)
	server := &http.Server{Addr: ":" + args[0], Handler: proxy, Protocols: &protocols}
	fmt.Fprintln(os.Stderr, "gateway:", server.ListenAndServe())
	os.Exit(1)
}
