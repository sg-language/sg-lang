//go:build klauspost

package main

import (
	"github.com/klauspost/compress/gzip"
	"github.com/klauspost/compress/zlib"
)

// The library people take in its place for speed, with the same calls.
type zlibResetter = zlib.Resetter

var (
	newGzipWriter = gzip.NewWriterLevel
	newGzipReader = gzip.NewReader
	newZlibWriter = zlib.NewWriterLevel
	newZlibReader = zlib.NewReader
)
