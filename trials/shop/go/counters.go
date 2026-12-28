package main

import (
	"fmt"
	"slices"
	"strconv"
	"strings"
	"sync/atomic"
	"time"
)

// The statuses a request of the shop may end with; another is counted with the last.
var statuses = [...]int{200, 201, 204, 304, 400, 401, 402, 403, 404, 405, 408, 409, 413, 415, 422, 429, 499, 500, 502, 503}

// The upper ends of the buckets of the histogram, in seconds.
var ends = [...]float64{0.001, 0.0025, 0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1, 5}

// The route of a path or a method the shop does not have.
const noRoute = "-"

// What `/metrics` answers (README.md, "Every request").
type counters struct {
	// The names of the routes, `GET /cart`, in the order they are written.
	names    []string
	requests map[string]*[len(statuses)]atomic.Int64
	// For each bucket the requests that ended in it and in none before, and after them those longer than the last.
	buckets     [len(ends) + 1]atomic.Int64
	nanoseconds atomic.Int64
}

func newCounters(routes []route) *counters {
	c := &counters{requests: map[string]*[len(statuses)]atomic.Int64{}}
	for _, route := range routes {
		c.names = append(c.names, route.pattern)
	}
	c.names = append(c.names, noRoute)
	for _, name := range c.names {
		c.requests[name] = new([len(statuses)]atomic.Int64)
	}
	return c
}

func (c *counters) count(route string, status int, took time.Duration) {
	at := slices.Index(statuses[:], status)
	if at < 0 {
		at = len(statuses) - 1
	}
	c.requests[route][at].Add(1)
	bucket := 0
	for bucket < len(ends) && took.Seconds() > ends[bucket] {
		bucket++
	}
	c.buckets[bucket].Add(1)
	c.nanoseconds.Add(int64(took))
}

// The text Prometheus reads.
func (c *counters) text() string {
	var text strings.Builder
	text.WriteString("# TYPE shop_requests_total counter\n")
	for _, name := range c.names {
		for at, status := range statuses {
			if count := c.requests[name][at].Load(); count > 0 {
				fmt.Fprintf(&text, "shop_requests_total{route=\"%s\",status=\"%d\"} %d\n", name, status, count)
			}
		}
	}
	text.WriteString("# TYPE shop_request_seconds histogram\n")
	var total int64
	for at, end := range ends {
		total += c.buckets[at].Load()
		fmt.Fprintf(&text, "shop_request_seconds_bucket{le=\"%s\"} %d\n", strconv.FormatFloat(end, 'f', -1, 64), total)
	}
	total += c.buckets[len(ends)].Load()
	fmt.Fprintf(&text, "shop_request_seconds_bucket{le=\"+Inf\"} %d\n", total)
	fmt.Fprintf(&text, "shop_request_seconds_sum %g\nshop_request_seconds_count %d\n", time.Duration(c.nanoseconds.Load()).Seconds(), total)
	return text.String()
}
