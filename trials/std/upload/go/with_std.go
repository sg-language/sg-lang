//go:build !fast

package main

import (
	"archive/zip"
	"compress/gzip"
	"context"
	"log/slog"
	"os"
)

// The library that comes with Go.
type (
	archiveFile = zip.File
	gzipWriter  = gzip.Writer
)

var (
	newReader     = zip.NewReader
	newGzipWriter = gzip.NewWriterLevel
)

// Its log: each line is written by itself.
type logger struct{ log *slog.Logger }

var none = context.Background()

func newLogger() logger {
	return logger{slog.New(slog.NewJSONHandler(os.Stderr, nil))}
}

func (l logger) end() {}

// A line for each upload, kept or refused.
func (l logger) told(upload, status int, why string, size, entries int, name string) {
	l.log.LogAttrs(none, slog.LevelInfo, "upload answered", slog.Int("upload", upload), slog.Int("status", status),
		slog.String("why", why), slog.Int("bytes", size), slog.Int("entries", entries), slog.String("sha256", name))
}
