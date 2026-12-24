//go:build fast

package main

import (
	"os"

	"github.com/klauspost/compress/gzip"
	"go.uber.org/zap"
	"go.uber.org/zap/zapcore"
)

// The library people take in place of Go's for speed, with the same calls.
type opener = gzip.Reader

var newPacker = gzip.NewWriterLevel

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

func (l logger) written(number int, p *part) {
	l.log.Info("part written", zap.Int("part", number), zap.Int64("bytes", p.Bytes), zap.String("crc32", p.Crc32),
		zap.String("sha256", p.Sha256))
}

func (l logger) damaged(number int, why error) {
	l.log.Warn("part damaged", zap.Int("part", number), zap.String("why", why.Error()))
}
