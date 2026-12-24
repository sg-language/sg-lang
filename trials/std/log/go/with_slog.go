//go:build !zap

package main

import (
	"context"
	"log/slog"
	"os"
)

// The log that comes with Go: each line is written by itself, by the one who makes it.
type logger struct{ log *slog.Logger }

var none = context.Background()

func newText() logger {
	return logger{slog.New(slog.NewTextHandler(os.Stderr, nil))}
}

func newJSON() logger {
	return logger{slog.New(slog.NewJSONHandler(os.Stderr, nil))}
}

// Go's log has no categories: a part of a program is given a logger of its own, with its own level, beside that of
// the program.
func newQuiet() logger {
	slog.SetDefault(slog.New(slog.NewTextHandler(os.Stderr, &slog.HandlerOptions{Level: slog.LevelDebug})))
	return logger{slog.New(slog.NewTextHandler(os.Stderr, &slog.HandlerOptions{Level: slog.LevelInfo}))}
}

func (l logger) withTen() logger {
	return logger{l.log.With(slog.String("service", "orders"), slog.String("version", "4.12.0"), slog.String("host", "ist-web-07"),
		slog.String("region", "eu-central-1"), slog.String("zone", "eu-central-1b"), slog.Int("pid", 4821), slog.Int("shard", 12),
		slog.Bool("canary", false), slog.Float64("weight", 0.25), slog.String("trace", "4bf92f3577b34da6"))}
}

func (l logger) withTwo() logger {
	return logger{l.log.With(slog.String("service", "orders"), slog.String("version", "4.12.0"))}
}

func (l logger) end() {}

func (l logger) took(request, ms int64) {
	l.log.LogAttrs(none, slog.LevelInfo, "request took", slog.Int64("request", request), slog.Int64("ms", ms))
}

func (l logger) taskTook(task, request, ms int64) {
	l.log.LogAttrs(none, slog.LevelInfo, "request took", slog.Int64("task", task), slog.Int64("request", request), slog.Int64("ms", ms))
}

func (l logger) from(request int64, agent string) {
	l.log.LogAttrs(none, slog.LevelInfo, "request from", slog.Int64("request", request), slog.String("agent", agent))
}

func (l logger) looked(request, ms int64) {
	l.log.LogAttrs(none, slog.LevelDebug, "request took", slog.Int64("request", request), slog.Int64("ms", ms))
}

// What `slog` asks for the value of a field, once the line is to be written.
func (o *order) LogValue() slog.Value {
	return slog.StringValue(o.described())
}

func (l logger) has(number int64, given *order) {
	l.log.LogAttrs(none, slog.LevelDebug, "order has", slog.Int64("order", number), slog.Any("items", given))
}

func (l logger) served(r *request) {
	l.log.LogAttrs(none, slog.LevelInfo, "request served", slog.String("method", r.method), slog.String("path", r.path),
		slog.Int("status", r.status), slog.Float64("ms", r.ms), slog.Int64("bytes", r.bytes), slog.String("client", r.client),
		slog.Int64("user", r.user), slog.String("agent", r.agent), slog.String("trace", r.trace), slog.Bool("cached", r.cached))
}

func (l logger) servedPlain() {
	l.log.LogAttrs(none, slog.LevelInfo, "served")
}
