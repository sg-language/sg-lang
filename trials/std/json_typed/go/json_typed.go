// `json_typed` in Go, on `encoding/json` or, built with the tag `v2`, on `encoding/json/v2`
// (choices 4042 to 4045, 4047). See ../sg/json_typed.sg for what it prints.
package main

import (
	"bufio"
	"bytes"
	"fmt"
	"io"
	"os"
	"strconv"
)

const usage = "usage: json_typed read FILE | write FILE TIMES | lines FILE | part FILE | stream FILE"

type address struct {
	Street string    `json:"street"`
	City   string    `json:"city"`
	Zip    string    `json:"zip"`
	Geo    []float64 `json:"geo"`
}

type event struct {
	At    int64  `json:"at"`
	Event string `json:"event"`
	Ok    bool   `json:"ok"`
}

type record struct {
	ID      int64    `json:"id"`
	Name    string   `json:"name"`
	Email   string   `json:"email"`
	Active  bool     `json:"active"`
	Score   float64  `json:"score"`
	Balance float64  `json:"balance"`
	Tags    []string `json:"tags"`
	Address address  `json:"address"`
	Note    *string  `json:"note"`
	History []event  `json:"history"`
}

type part struct {
	ID     int64   `json:"id"`
	Name   string  `json:"name"`
	Email  string  `json:"email"`
	Active bool    `json:"active"`
	Score  float64 `json:"score"`
	Note   *string `json:"note"`
}

func fail(code int, args ...any) {
	fmt.Fprintln(os.Stderr, args...)
	os.Exit(code)
}

func one(b bool) int64 {
	if b {
		return 1
	}
	return 0
}

type counts struct {
	records, bytes, tags, events int
	whole                        int64
	sum                          float64
}

func (c *counts) add(r *record) {
	c.records++
	c.bytes += len(r.Name) + len(r.Email) + len(r.Address.Street) + len(r.Address.City) + len(r.Address.Zip)
	if r.Note != nil {
		c.bytes += len(*r.Note)
	}
	c.tags += len(r.Tags)
	for _, tag := range r.Tags {
		c.bytes += len(tag)
	}
	c.events += len(r.History)
	for i := range r.History {
		e := &r.History[i]
		c.bytes += len(e.Event)
		c.whole += e.At%1000 + one(e.Ok)
	}
	c.whole += r.ID + one(r.Active)
	c.sum += r.Score + r.Balance
	for _, g := range r.Address.Geo {
		c.sum += g
	}
}

func (c *counts) print() {
	fmt.Printf("records %d\nbytes %d\ntags %d\nevents %d\nwhole %d\nsum %.3f\n", c.records, c.bytes, c.tags, c.events, c.whole, c.sum)
}

func recordsOf(path string) ([]record, error) {
	text, err := os.ReadFile(path)
	if err != nil {
		return nil, err
	}
	var records []record
	return records, unmarshal(text, &records)
}

func read(path string) error {
	records, err := recordsOf(path)
	if err != nil {
		return err
	}
	var c counts
	for i := range records {
		c.add(&records[i])
	}
	c.print()
	return nil
}

func write(path string, times int) error {
	records, err := recordsOf(path)
	if err != nil {
		return err
	}
	written, sum := 0, 0
	for range times {
		var buffer bytes.Buffer
		if err := marshal(&buffer, records); err != nil {
			return err
		}
		text := buffer.Bytes()
		written += len(text)
		for at := 0; at < len(text); at += 64 {
			sum += int(text[at])
		}
	}
	fmt.Printf("bytes %d\nsum %d\n", written, sum)
	return nil
}

// Each line of `path`, without its end.
func eachLine(path string, f func(line []byte) error) error {
	file, err := os.Open(path)
	if err != nil {
		return err
	}
	defer file.Close()
	lines := bufio.NewScanner(file)
	lines.Buffer(make([]byte, 65536), 1<<20)
	for lines.Scan() {
		if err := f(lines.Bytes()); err != nil {
			return err
		}
	}
	return lines.Err()
}

func lines(path string) error {
	var c counts
	err := eachLine(path, func(line []byte) error {
		var r record
		if err := unmarshal(line, &r); err != nil {
			return err
		}
		c.add(&r)
		return nil
	})
	if err == nil {
		c.print()
	}
	return err
}

func partOf(path string) error {
	var c counts
	err := eachLine(path, func(line []byte) error {
		var p part
		if err := unmarshal(line, &p); err != nil {
			return err
		}
		c.records++
		c.bytes += len(p.Name) + len(p.Email)
		if p.Note != nil {
			c.bytes += len(*p.Note)
		}
		c.whole += p.ID + one(p.Active)
		c.sum += p.Score
		return nil
	})
	if err == nil {
		c.print()
	}
	return err
}

func stream(path string) error {
	file, err := os.Open(path)
	if err != nil {
		return err
	}
	defer file.Close()
	next := values(file)
	var c counts
	for {
		var r record
		err := next(&r)
		if err == io.EOF {
			break
		}
		if err != nil {
			return err
		}
		c.add(&r)
	}
	c.print()
	return nil
}

func main() {
	args := os.Args[1:]
	var err error
	switch {
	case len(args) == 3 && args[0] == "write":
		times, wrong := strconv.Atoi(args[2])
		if wrong != nil || times < 0 {
			fail(2, usage)
		}
		err = write(args[1], times)
	case len(args) == 2 && args[0] == "read":
		err = read(args[1])
	case len(args) == 2 && args[0] == "lines":
		err = lines(args[1])
	case len(args) == 2 && args[0] == "part":
		err = partOf(args[1])
	case len(args) == 2 && args[0] == "stream":
		err = stream(args[1])
	default:
		fail(2, usage)
	}
	if err != nil {
		fail(1, "json_typed:", args[1], err)
	}
}
