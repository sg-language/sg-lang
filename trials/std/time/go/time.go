// `time` in Go, on its package `time` (choices 1553, 1667, 1668, 4307). See ../sg/time.sg for what it does and prints.
//
// The dates of HTTP are written with the layout `net/http` gives (`http.TimeFormat`) and read as its `ParseTime`
// reads them, both written here: with the whole of `net/http` in it, the program would start with more memory in
// every other case.
package main

import (
	"bufio"
	"fmt"
	"os"
	"strconv"
	"time"
)

const usage = "usage: time format COUNT mixed|whole | parse FILE | local COUNT far|near | clock COUNT steady|wall\n" +
	"       | http-date COUNT good|mixed"

// http.TimeFormat.
const timeFormat = "Mon, 02 Jan 2006 15:04:05 GMT"

type splitMix struct{ state uint64 }

func (s *splitMix) next() uint64 {
	s.state += 0x9E3779B97F4A7C15
	z := s.state
	z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9
	z = (z ^ (z >> 27)) * 0x94D049BB133111EB
	return z ^ (z >> 31)
}

func fail(code int, args ...any) {
	fmt.Fprintln(os.Stderr, args...)
	os.Exit(code)
}

// The first seconds of 1900, 2000, 2020, 2030 and 2200, since 1970.
const (
	of1900 = -2208988800
	of2000 = 946684800
	of2020 = 1577836800
	of2030 = 1893456000
	of2200 = 7258118400
)

// The start of a second from low up to high.
func (s *splitMix) secondOf(low, high int64) int64 {
	return low + int64(s.next()%uint64(high-low))
}

// A part of a second in as many units: never one that ends in a zero, which RFC3339Nano leaves out.
func (s *splitMix) part(units uint64) int64 {
	count := int64(s.next() % units)
	if count%10 == 0 {
		return count + 1
	}
	return count
}

// A moment from low up to high: whole seconds, or a fraction of milliseconds, microseconds or
// nanoseconds, each as likely.
func (s *splitMix) moment(low, high int64) time.Time {
	seconds, nanoseconds := s.secondOf(low, high), int64(0)
	switch s.next() % 4 {
	case 1:
		nanoseconds = s.part(1000) * 1000000
	case 2:
		nanoseconds = s.part(1000000) * 1000
	case 3:
		nanoseconds = s.part(1000000000)
	}
	return time.Unix(seconds, nanoseconds).UTC()
}

func format(count int, whole bool) {
	random := splitMix{1}
	text := make([]byte, 0, 64)
	characters, sum := 0, 0
	for i := range count {
		var t time.Time
		if whole {
			t = time.Unix(random.secondOf(of1900, of2200), 0).UTC()
		} else {
			t = random.moment(of1900, of2200)
		}
		text = t.AppendFormat(text[:0], time.RFC3339Nano)
		characters += len(text)
		sum += int(text[i%len(text)])
	}
	fmt.Printf("moments %d\ncharacters %d\nsum %d\n", count, characters, sum)
}

func parse(path string) {
	file, err := os.Open(path)
	if err != nil {
		fail(1, "time:", err)
	}
	defer file.Close()
	lines := bufio.NewScanner(file)
	lines.Buffer(make([]byte, 65536), 1<<20)
	count, seconds, nanoseconds, offsets := 0, int64(0), 0, 0
	for lines.Scan() {
		count++
		seen, err := time.Parse(time.RFC3339, lines.Text())
		if err != nil {
			fail(1, "time: line", count, "is not a moment:", err)
		}
		_, offset := seen.Zone()
		utc := seen.UTC()
		seconds += utc.Unix()
		nanoseconds += utc.Nanosecond()
		offsets += offset
	}
	if err := lines.Err(); err != nil {
		fail(1, "time:", err)
	}
	fmt.Printf("lines %d\nseconds %d\nnanoseconds %d\noffsets %d\n", count, seconds, nanoseconds, offsets)
}

func local(count int, near bool) {
	random := splitMix{1}
	low, high := int64(of1900), int64(of2200)
	if near {
		low, high = of2020, of2030
	}
	offsets, parts := 0, 0
	for range count {
		seen := random.moment(low, high).Local()
		_, offset := seen.Zone()
		year, month, day := seen.Date()
		hour, minute, _ := seen.Clock()
		offsets += offset
		parts += year + int(month) + day + hour + minute
	}
	fmt.Printf("moments %d\noffsets %d\nparts %d\n", count, offsets, parts)
}

// `time.Since` reads the monotonic clock alone, where `time.Now` reads that of the calendar too.
func steady(count int) {
	start := time.Now()
	last := time.Since(start)
	forward := true
	for range count {
		now := time.Since(start)
		if now < last {
			forward = false
		}
		last = now
	}
	fmt.Printf("reads %d\nforward %t\n", count, forward)
}

func wall(count int) {
	// `Round(0)` leaves the monotonic reading out, so that the clock of the calendar is what is compared.
	first := time.Now().Round(0)
	before, after := first.Add(-time.Minute), first.Add(time.Minute)
	near := true
	for range count {
		now := time.Now()
		if now.Before(before) || now.After(after) {
			near = false
		}
	}
	fmt.Printf("reads %d\nnear %t\n", count, near)
}

// The date of HTTP of a moment as another may send it, the one at index: as it is, in one of the two older
// forms, or as something that is no date.
func sent(made time.Time, index int) string {
	switch index % 16 {
	case 3:
		return "0"
	case 7:
		return "-1"
	case 11:
		return "2026-12-24T09:41:30Z"
	case 15:
		return made.Format(time.RFC1123Z)
	case 5:
		return made.Format("Monday, 02-Jan-06 15:04:05 GMT")
	case 13:
		return made.Format(time.ANSIC)
	}
	return made.Format(timeFormat)
}

var timeFormats = []string{timeFormat, time.RFC850, time.ANSIC}

// http.ParseTime.
func parseTime(text string) (t time.Time, err error) {
	for _, layout := range timeFormats {
		t, err = time.Parse(layout, text)
		if err == nil {
			return
		}
	}
	return
}

func httpDate(count int, mixed bool) {
	random := splitMix{1}
	moments := make([]time.Time, 1024)
	texts := make([]string, 1024)
	for i := range moments {
		moments[i] = time.Unix(random.secondOf(of2000, of2030), 0).UTC()
		texts[i] = sent(moments[i], i)
	}
	refused, seconds, characters, sum := 0, int64(0), 0, 0
	for i := range count {
		if mixed {
			seen, err := parseTime(texts[i%1024])
			if err != nil {
				refused++
				continue
			}
			seconds += seen.Unix()
			text := seen.UTC().Format(timeFormat)
			characters += len(text)
			sum += int(text[i%len(text)])
		} else {
			text := moments[i%1024].Format(timeFormat)
			characters += len(text)
			sum += int(text[i%len(text)])
			seen, err := parseTime(text)
			if err != nil {
				refused++
				continue
			}
			seconds += seen.Unix()
		}
	}
	fmt.Printf("dates %d\nrefused %d\nseconds %d\ncharacters %d\nsum %d\n", count, refused, seconds, characters, sum)
}

func main() {
	args := os.Args[1:]
	if len(args) == 2 && args[0] == "parse" {
		parse(args[1])
		return
	}
	if len(args) == 3 {
		count, err := strconv.Atoi(args[1])
		if err == nil && count >= 0 {
			switch args[0] + " " + args[2] {
			case "format mixed", "format whole":
				format(count, args[2] == "whole")
				return
			case "local far", "local near":
				local(count, args[2] == "near")
				return
			case "clock steady":
				steady(count)
				return
			case "clock wall":
				wall(count)
				return
			case "http-date good", "http-date mixed":
				httpDate(count, args[2] == "mixed")
				return
			}
		}
	}
	fail(2, usage)
}
