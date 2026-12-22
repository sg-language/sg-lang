package main

import (
	"bufio"
	"bytes"
	"cmp"
	"fmt"
	"os"
	"slices"
	"strconv"
	"strings"
)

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

// summary tells a log by its paths and its users: how often each path was asked for, how long it took in all, and
// the 50th and 99th percentile of its times; the paths that took the most first, then the users.
func summary(out *bufio.Writer, name string) error {
	file, err := os.Open(name)
	if err != nil {
		return err
	}
	defer file.Close()
	paths := make(map[string]*pathTimes)
	users := make(map[string]*userCount)
	lines, wrong := 0, 0
	scanner := newLineScanner(file)
	for scanner.Scan() {
		lines++
		entry, ok := readLogLine(scanner.Bytes())
		if !ok {
			wrong++
			continue
		}
		path := paths[string(entry.path)]
		if path == nil {
			path = &pathTimes{path: string(entry.path)}
			paths[path.path] = path
		}
		path.total += int64(entry.milliseconds)
		path.times = append(path.times, entry.milliseconds)
		user := users[string(entry.user)]
		if user == nil {
			user = &userCount{user: string(entry.user)}
			users[user.user] = user
		}
		user.count++
	}
	if err := scanner.Err(); err != nil {
		return err
	}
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
