// `date` in Go (choices 3929, 4042 to 4045, 4047, 4307), which has no type for a day or a time of day: a
// day is a `time.Time` at midnight of UTC, and a time of day one on the first of January of the
// year 0, as `time.Parse` gives it. See ../sg/date.sg for what it prints.
package main

import (
	"fmt"
	"os"
	"strconv"
	"time"
)

const usage = "usage: date parse COUNT SPAN | write COUNT SPAN | days COUNT SPAN | months COUNT SPAN | times COUNT SPAN\nSPAN is far or near"

type splitMix struct{ state uint64 }

func (s *splitMix) next() uint64 {
	s.state += 0x9E3779B97F4A7C15
	z := s.state
	z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9
	z = (z ^ (z >> 27)) * 0x94D049BB133111EB
	return z ^ (z >> 31)
}

func (s *splitMix) below(count uint64) int { return int(s.next() % count) }

func fail(code int, args ...any) {
	fmt.Fprintln(os.Stderr, args...)
	os.Exit(code)
}

func someDays(near bool) []time.Time {
	random := splitMix{1}
	days := make([]time.Time, 1024)
	for i := range days {
		if near {
			days[i] = time.Date(2024, time.January, 1+random.below(1827), 0, 0, 0, 0, time.UTC)
			continue
		}
		year, month := 1900+random.below(300), 1+random.below(12)
		days[i] = time.Date(year, time.Month(month), 1+random.below(28), 0, 0, 0, 0, time.UTC)
	}
	return days
}

func parse(count int, near bool) {
	texts := make([]string, 1024)
	for i, day := range someDays(near) {
		texts[i] = day.Format(time.DateOnly)
	}
	sum := 0
	for i := range count {
		day, err := time.Parse(time.DateOnly, texts[i%1024])
		if err != nil {
			fail(1, "date:", err)
		}
		year, month, of := day.Date()
		sum += year*10000 + int(month)*100 + of
	}
	fmt.Printf("days %d\nsum %d\n", count, sum)
}

func write(count int, near bool) {
	days := someDays(near)
	text := make([]byte, 0, 16)
	bytes, sum := 0, 0
	for i := range count {
		text = days[i%1024].AppendFormat(text[:0], time.DateOnly)
		bytes += len(text)
		sum += int(text[i%len(text)])
	}
	fmt.Printf("days %d\nbytes %d\nsum %d\n", count, bytes, sum)
}

func days(count int, near bool) {
	list := someDays(near)
	between, sundays, sum := 0, 0, 0
	for i := range count {
		moved := list[i%1024].AddDate(0, 0, i%121-60)
		between += int(moved.Sub(list[i*7%1024]) / (24 * time.Hour))
		if moved.Weekday() == time.Sunday {
			sundays++
		}
		sum += moved.Day()
	}
	fmt.Printf("steps %d\nbetween %d\nsundays %d\nsum %d\n", count, between, sundays, sum)
}

func months(count int, near bool) {
	list := someDays(near)
	for i, day := range list {
		// The languages end a month past its last day in ways of their own.
		list[i] = day.AddDate(0, 0, -max(day.Day()-28, 0))
	}
	sum := 0
	for i := range count {
		year, month, _ := list[i%1024].AddDate(0, i%49-24, 0).Date()
		sum += year*12 + int(month)
	}
	fmt.Printf("steps %d\nsum %d\n", count, sum)
}

func times(count int, near bool) {
	random := splitMix{1}
	texts := make([]string, 1024)
	for i := range texts {
		hour, minute, second := random.below(24), random.below(60), random.below(60)
		texts[i] = fmt.Sprintf("%02d:%02d:%02d", hour, minute, second)
		if !near {
			texts[i] += fmt.Sprintf(".%03d", 1+random.below(999))
		}
	}
	sum := 0
	for i := range count {
		at, err := time.Parse(time.TimeOnly, texts[i%1024])
		if err != nil {
			fail(1, "date:", err)
		}
		later := at.Add(time.Duration(i%100000) * time.Second)
		hour, minute, second := later.Clock()
		sum += hour*3600 + minute*60 + second + later.Nanosecond()/1000000
	}
	fmt.Printf("times %d\nsum %d\n", count, sum)
}

func main() {
	ways := map[string]func(int, bool){"parse": parse, "write": write, "days": days, "months": months, "times": times}
	if len(os.Args) == 4 && (os.Args[3] == "far" || os.Args[3] == "near") {
		way, known := ways[os.Args[1]]
		count, err := strconv.Atoi(os.Args[2])
		if known && err == nil && count >= 0 {
			way(count, os.Args[3] == "near")
			return
		}
	}
	fail(2, usage)
}
