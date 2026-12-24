//go:build fast

package main

import (
	"os"

	"github.com/klauspost/compress/gzip"
	"github.com/klauspost/compress/zip"
	"go.uber.org/zap"
	"go.uber.org/zap/zapcore"
)

// The library people take in place of Go's for speed, with the same calls.
type (
	archiveFile = zip.File
	gzipWriter  = gzip.Writer
)

var (
	newReader     = zip.NewReader
	newGzipWriter = gzip.NewWriterLevel
)

// `zap`, which people take for its speed, with its buffer before the standard error: 256 KB, written when it is full,
// every 30 seconds, and at the end.
type logger struct {
	log    *zap.Logger
	buffer *zapcore.BufferedWriteSyncer
}

func newLogger() logger {
	config := zap.NewProductionEncoderConfig()
	config.EncodeTime = zapcore.ISO8601TimeEncoder
	buffer := &zapcore.BufferedWriteSyncer{WS: os.Stderr}
	return logger{zap.New(zapcore.NewCore(zapcore.NewJSONEncoder(config), buffer, zap.InfoLevel)), buffer}
}

func (l logger) end() {
	// What the buffer still holds is written; the standard error itself cannot be synced, and says so.
	_ = l.buffer.Stop()
}

// A line for each upload, kept or refused.
func (l logger) told(upload, status int, why string, size, entries int, name string) {
	l.log.Info("upload answered", zap.Int("upload", upload), zap.Int("status", status), zap.String("why", why),
		zap.Int("bytes", size), zap.Int("entries", entries), zap.String("sha256", name))
}
