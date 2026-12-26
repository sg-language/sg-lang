//go:build !klauspost

package main

import "net/http"

// What opens a compressed answer: the library itself, which asks for gzip and opens it when nobody says otherwise.
func opening(transport *http.Transport) http.RoundTripper { return transport }
