//go:build klauspost

package main

import "github.com/klauspost/compress/gzip"

// The library people take in place of Go's for speed, with the same calls.
var newPacker = gzip.NewWriterLevel
