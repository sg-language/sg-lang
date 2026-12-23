package main

import (
	"bufio"
	"bytes"
	"cmp"
	"errors"
	"fmt"
	"io"
	"math"
	"os"
	"runtime"
	"slices"
	"strconv"
	"strings"
	"sync"
)

// pieceBytes is how much of the file goes to a worker at once.
const pieceBytes = 4 << 20

type pathTimes struct {
	path  string
	total int64
	times []int32
}

type userCount struct {
	user  string
	count int64
}

type logLine struct {
	user         []byte
	path         []byte
	milliseconds int32
}

// readLogLine takes a line apart, whose texts stay those of the line; false for a line that is not one of a log:
//
//	2026-11-20T08:14:03Z WARN  ada7@example.com GET /api/items/4417 in 312 ms: slow cache
func readLogLine(line []byte) (entry logLine, ok bool) {
	at := 0
	for field := range bytes.FieldsSeq(line) {
		switch at {
		case 2:
			entry.user = field
		case 4:
			entry.path = field
		case 6:
			milliseconds, err := strconv.ParseInt(string(field), 10, 32)
			entry.milliseconds = int32(milliseconds)
			return entry, err == nil
		}
		at++
	}
	return entry, false
}

// counts is what a worker met in its pieces.
type counts struct {
	paths        map[string]*pathTimes
	users        map[string]*userCount
	lines, wrong int
}

func newCounts() *counts {
	return &counts{paths: make(map[string]*pathTimes), users: make(map[string]*userCount)}
}

// countsPieces counts the lines of the pieces it receives.
func countsPieces(pieces <-chan []byte) *counts {
	all := newCounts()
	for piece := range pieces {
		scanner := bufio.NewScanner(bytes.NewReader(piece))
		scanner.Buffer(make([]byte, 64<<10), math.MaxInt)
		for scanner.Scan() {
			all.lines++
			entry, ok := readLogLine(scanner.Bytes())
			if !ok {
				all.wrong++
				continue
			}
			path := all.paths[string(entry.path)]
			if path == nil {
				path = &pathTimes{path: string(entry.path)}
				all.paths[path.path] = path
			}
			path.total += int64(entry.milliseconds)
			path.times = append(path.times, entry.milliseconds)
			user := all.users[string(entry.user)]
			if user == nil {
				user = &userCount{user: string(entry.user)}
				all.users[user.user] = user
			}
			user.count++
		}
	}
	return all
}

// readsPieces cuts a file into pieces that end where a line does.
func readsPieces(file io.Reader, pieces chan<- []byte) error {
	defer close(pieces)
	reader := bufio.NewReaderSize(file, 64<<10)
	for {
		piece := make([]byte, pieceBytes, pieceBytes+1024)
		got, err := io.ReadFull(reader, piece)
		if err == io.EOF {
			return nil
		}
		if err != nil && !errors.Is(err, io.ErrUnexpectedEOF) {
			return err
		}
		rest, err := reader.ReadBytes('\n')
		if err != nil && err != io.EOF {
			return err
		}
		pieces <- append(piece[:got], rest...)
	}
}

// put adds what one worker met to what the ones before it did.
func (all *counts) put(part *counts) {
	all.lines += part.lines
	all.wrong += part.wrong
	for name, more := range part.paths {
		if path := all.paths[name]; path != nil {
			path.total += more.total
			path.times = append(path.times, more.times...)
		} else {
			all.paths[name] = more
		}
	}
	for name, more := range part.users {
		if user := all.users[name]; user != nil {
			user.count += more.count
		} else {
			all.users[name] = more
		}
	}
}

// summary is the log of `core summary` (../../core/go/summary.go), told in the same words by every processor together:
// one goroutine reads pieces of four megabytes that end where a line does, one for each processor counts the lines of
// the pieces it takes from a channel into maps of its own, and the maps are put together at the end.
func summary(out *bufio.Writer, name string) error {
	file, err := os.Open(name)
	if err != nil {
		return err
	}
	defer file.Close()
	workers := runtime.GOMAXPROCS(0)
	pieces := make(chan []byte, workers)
	read := make(chan error, 1)
	go func() { read <- readsPieces(file, pieces) }()
	parts := make([]*counts, workers)
	var group sync.WaitGroup
	for i := range parts {
		group.Go(func() { parts[i] = countsPieces(pieces) })
	}
	group.Wait()
	if err := <-read; err != nil {
		return err
	}
	all := newCounts()
	for _, part := range parts {
		all.put(part)
	}
	paths, users, lines, wrong := all.paths, all.users, all.lines, all.wrong
	rows := make([]*pathTimes, 0, len(paths))
	for _, path := range paths {
		slices.Sort(path.times)
		rows = append(rows, path)
	}
	slices.SortFunc(rows, func(a, b *pathTimes) int {
		if a.total != b.total {
			return cmp.Compare(b.total, a.total)
		}
		return strings.Compare(a.path, b.path)
	})
	names := make([]*userCount, 0, len(users))
	for _, user := range users {
		names = append(names, user)
	}
	slices.SortFunc(names, func(a, b *userCount) int {
		if a.count != b.count {
			return cmp.Compare(b.count, a.count)
		}
		return strings.Compare(a.user, b.user)
	})
	fmt.Fprintf(out, "%d lines, %d wrong, %d paths, %d users\n", lines, wrong, len(rows), len(names))
	for _, row := range rows {
		count := len(row.times)
		fmt.Fprintf(out, "%s %d %d %d %d\n", row.path, count, row.total, row.times[(count-1)*50/100], row.times[(count-1)*99/100])
	}
	for _, row := range names {
		fmt.Fprintf(out, "%s %d\n", row.user, row.count)
	}
	return nil
}
