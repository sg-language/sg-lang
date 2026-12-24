// `unicode` in Go, on `golang.org/x/text/unicode/norm`, `unicode` and `unicode/utf8` (choice 4304). See
// ../sg/unicode.sg for what it prints. It has no `category` (choice 4305): Go has a table for each category and
// no call that gives the category of a character.
package main

import (
	"bufio"
	"fmt"
	"os"
	"strconv"
	"unicode"
	"unicode/utf8"

	"golang.org/x/text/unicode/norm"
)

const usage = "usage: unicode nfc FILE OUT | nfd FILE OUT | check FILE | kinds FILE | utf8 BYTES TIMES FILE"

func fail(code int, args ...any) {
	fmt.Fprintln(os.Stderr, args...)
	os.Exit(code)
}

func must(err error) {
	if err != nil {
		fail(1, "unicode:", err)
	}
}

// Each line of `path`, without its end; the bytes are those of the reader and hold until the next line.
func eachLine(path string, f func(line []byte)) {
	file, err := os.Open(path)
	must(err)
	defer file.Close()
	lines := bufio.NewScanner(file)
	lines.Buffer(make([]byte, 65536), 1<<20)
	for lines.Scan() {
		f(lines.Bytes())
	}
	must(lines.Err())
}

func normalize(form norm.Form, path, out string) {
	file, err := os.Create(out)
	must(err)
	target := bufio.NewWriterSize(file, 65536)
	count := 0
	eachLine(path, func(line []byte) {
		target.Write(form.Bytes(line))
		target.WriteByte('\n')
		count++
	})
	must(target.Flush())
	must(file.Close())
	fmt.Printf("lines %d\n", count)
}

func check(path string) {
	count, normalized := 0, 0
	eachLine(path, func(line []byte) {
		count++
		if norm.NFC.IsNormal(line) {
			normalized++
		}
	})
	fmt.Printf("lines %d\nnormalized %d\n", count, normalized)
}

func kinds(path string) {
	upper, lower, numbers, spaces := 0, 0, 0, 0
	eachLine(path, func(line []byte) {
		for _, c := range string(line) {
			switch {
			case unicode.IsUpper(c):
				upper++
			case unicode.IsLower(c):
				lower++
			case unicode.IsNumber(c):
				numbers++
			case unicode.IsSpace(c):
				spaces++
			}
		}
	})
	fmt.Printf("upper %d\nlower %d\nnumbers %d\nspaces %d\n", upper, lower, numbers, spaces)
}

func utf8Of(size, times int, path string) {
	bytes, err := os.ReadFile(path)
	must(err)
	// Where each piece ends.
	var ends []int
	start := 0
	for i, b := range bytes {
		if b == '\n' && i+1-start >= size {
			ends = append(ends, i+1)
			start = i + 1
		}
	}
	if start < len(bytes) {
		ends = append(ends, len(bytes))
	}
	asked, valid, held := 0, 0, 0
	for range times {
		from := 0
		for _, end := range ends {
			asked++
			if piece := bytes[from:end]; utf8.Valid(piece) {
				valid++
				held += len(piece)
			}
			from = end
		}
	}
	fmt.Printf("asked %d\nvalid %d\nbytes %d\n", asked, valid, held)
}

func main() {
	args := os.Args[1:]
	switch {
	case len(args) == 2 && args[0] == "check":
		check(args[1])
	case len(args) == 2 && args[0] == "kinds":
		kinds(args[1])
	case len(args) == 3 && args[0] == "nfc":
		normalize(norm.NFC, args[1], args[2])
	case len(args) == 3 && args[0] == "nfd":
		normalize(norm.NFD, args[1], args[2])
	case len(args) == 4 && args[0] == "utf8":
		size, err := strconv.Atoi(args[1])
		times, wrong := strconv.Atoi(args[2])
		if err != nil || wrong != nil || size < 0 || times < 0 {
			fail(2, usage)
		}
		utf8Of(size, times, args[3])
	default:
		fail(2, usage)
	}
}
