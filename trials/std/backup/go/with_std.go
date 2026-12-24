//go:build !fast

package main

import (
	"compress/gzip"
	"context"
	"log/slog"
	"os"
)

// The library that comes with Go.
type opener = gzip.Reader

var newPacker = gzip.NewWriterLevel

// Its log: each line is written by itself.
type logger struct{ log *slog.Logger }

var none = context.Background()

func newLogger() logger {
	return logger{slog.New(slog.NewJSONHandler(os.Stderr, nil))}
}

func (l logger) end() {}

func (l logger) written(number int, p *part) {
	l.log.LogAttrs(none, slog.LevelInfo, "part written", slog.Int("part", number), slog.Int64("bytes", p.Bytes),
		slog.String("crc32", p.Crc32), slog.String("sha256", p.Sha256))
}

func (l logger) damaged(number int, why error) {
	l.log.LogAttrs(none, slog.LevelWarn, "part damaged", slog.Int("part", number), slog.String("why", why.Error()))
}
