//go:build !klauspost

package main

import (
	"compress/gzip"
	"compress/zlib"
)

// The library that comes with Go.
type zlibResetter = zlib.Resetter

var (
	newGzipWriter = gzip.NewWriterLevel
	newGzipReader = gzip.NewReader
	newZlibWriter = zlib.NewWriterLevel
	newZlibReader = zlib.NewReader
)
