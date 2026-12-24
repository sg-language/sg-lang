//go:build zap

package main

import (
	"os"

	"go.uber.org/zap"
	"go.uber.org/zap/zapcore"
)

// `zap`, which people take for its speed, with its buffer before the standard error: 256 KB, written when it is full,
// every 30 seconds, and at the end.
type logger struct {
	log    *zap.Logger
	buffer *zapcore.BufferedWriteSyncer
}

func newZap(encoder func(zapcore.EncoderConfig) zapcore.Encoder, level zapcore.Level) logger {
	config := zap.NewProductionEncoderConfig()
	config.EncodeTime = zapcore.ISO8601TimeEncoder
	buffer := &zapcore.BufferedWriteSyncer{WS: os.Stderr}
	return logger{zap.New(zapcore.NewCore(encoder(config), buffer, level)), buffer}
}

func newText() logger {
	return newZap(zapcore.NewConsoleEncoder, zap.InfoLevel)
}

func newJSON() logger {
	return newZap(zapcore.NewJSONEncoder, zap.InfoLevel)
}

// A category is a named logger; the level is raised for it alone.
func newQuiet() logger {
	all := newZap(zapcore.NewConsoleEncoder, zap.DebugLevel)
	return logger{all.log.Named("shop.orders").WithOptions(zap.IncreaseLevel(zap.InfoLevel)), all.buffer}
}

func (l logger) withTen() logger {
	return logger{l.log.With(zap.String("service", "orders"), zap.String("version", "4.12.0"), zap.String("host", "ist-web-07"),
		zap.String("region", "eu-central-1"), zap.String("zone", "eu-central-1b"), zap.Int("pid", 4821), zap.Int("shard", 12),
		zap.Bool("canary", false), zap.Float64("weight", 0.25), zap.String("trace", "4bf92f3577b34da6")), l.buffer}
}

func (l logger) withTwo() logger {
	return logger{l.log.With(zap.String("service", "orders"), zap.String("version", "4.12.0")), l.buffer}
}

func (l logger) end() {
	// What the buffer still holds is written; the standard error itself cannot be synced, and says so.
	_ = l.buffer.Stop()
}

func (l logger) took(request, ms int64) {
	l.log.Info("request took", zap.Int64("request", request), zap.Int64("ms", ms))
}

func (l logger) taskTook(task, request, ms int64) {
	l.log.Info("request took", zap.Int64("task", task), zap.Int64("request", request), zap.Int64("ms", ms))
}

func (l logger) from(request int64, agent string) {
	l.log.Info("request from", zap.Int64("request", request), zap.String("agent", agent))
}

func (l logger) looked(request, ms int64) {
	l.log.Debug("request took", zap.Int64("request", request), zap.Int64("ms", ms))
}

// What `zap` asks for the text of a `Stringer`, once the line is to be written.
func (o *order) String() string {
	return o.described()
}

func (l logger) has(number int64, given *order) {
	l.log.Debug("order has", zap.Int64("order", number), zap.Stringer("items", given))
}

func (l logger) served(r *request) {
	l.log.Info("request served", zap.String("method", r.method), zap.String("path", r.path), zap.Int("status", r.status),
		zap.Float64("ms", r.ms), zap.Int64("bytes", r.bytes), zap.String("client", r.client), zap.Int64("user", r.user),
		zap.String("agent", r.agent), zap.String("trace", r.trace), zap.Bool("cached", r.cached))
}

func (l logger) servedPlain() {
	l.log.Info("served")
}
