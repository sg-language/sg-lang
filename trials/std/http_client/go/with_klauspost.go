//go:build klauspost

package main

import (
	"net/http"

	"github.com/klauspost/compress/gzhttp"
)

// What opens a compressed answer: the library people take in place of Go's for speed (choice 4316).
func opening(transport *http.Transport) http.RoundTripper { return gzhttp.Transport(transport) }
