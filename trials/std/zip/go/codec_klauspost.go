//go:build klauspost

package main

import (
	"github.com/klauspost/compress/flate"
	"github.com/klauspost/compress/zip"
)

// The library people take in its place for speed, with the same calls.
type (
	archiveReader = zip.Reader
	archiveWriter = zip.Writer
	archiveFile   = zip.File
	archiveHeader = zip.FileHeader
	deflater      = flate.Writer
)

const deflated = zip.Deflate

var (
	newReader   = zip.NewReader
	newWriter   = zip.NewWriter
	openReader  = zip.OpenReader
	newDeflater = flate.NewWriter
)
