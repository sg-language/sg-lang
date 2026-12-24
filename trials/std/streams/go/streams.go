// `streams` in Go, on `io.Reader` and `io.Writer` (choice 4318). See ../sg/streams.sg for the ways of using it and what
// it prints. Go has one kind of function, which may always wait, so `async` is `memory` here.
package main

import (
	"bufio"
	"fmt"
	"io"
	"os"
	"strconv"
)

const usage = "usage: streams copy IN PIECE OUT | wrap IN DEPTH OUT | memory IN PIECE | async IN PIECE"

// Gives the small letters of any reader as capitals.
type capitals struct{ inner io.Reader }

func (c *capitals) Read(buffer []byte) (int, error) {
	got, err := c.inner.Read(buffer)
	for i, b := range buffer[:got] {
		if b >= 97 && b <= 122 {
			buffer[i] = b - 32
		}
	}
	return got, err
}

// A reader over bytes in memory.
type memory struct {
	held []byte
	at   int
}

func (m *memory) Read(buffer []byte) (int, error) {
	if m.at == len(m.held) {
		return 0, io.EOF
	}
	count := copy(buffer, m.held[m.at:])
	m.at += count
	return count, nil
}

// A writer that adds up what it is given.
type sum struct{ count, sum uint64 }

func (s *sum) Write(bytes []byte) (int, error) {
	total := s.sum
	for _, b := range bytes {
		total += uint64(b)
	}
	s.sum = total
	s.count += uint64(len(bytes))
	return len(bytes), nil
}

// Written once for every reader and every writer. `io.CopyBuffer` is the same loop, but looks first whether the two
// have a way of their own around it.
func through(source io.Reader, target io.Writer, size int) (int64, error) {
	buffer := make([]byte, size)
	var total int64
	for {
		got, err := source.Read(buffer)
		if got > 0 {
			if _, err := target.Write(buffer[:got]); err != nil {
				return total, err
			}
			total += int64(got)
		}
		if err == io.EOF {
			return total, nil
		}
		if err != nil {
			return total, err
		}
	}
}

// The files have 64 KB before them, which is what SG's have by themselves.
func files(input, output string, depth, piece int) error {
	to, err := os.Create(output)
	if err != nil {
		return err
	}
	from, err := os.Open(input)
	if err != nil {
		return err
	}
	defer from.Close()
	var source io.Reader = bufio.NewReaderSize(from, 65536)
	for range depth {
		source = &capitals{source}
	}
	target := bufio.NewWriterSize(to, 65536)
	total, err := through(source, target, piece)
	if err != nil {
		return err
	}
	if err := target.Flush(); err != nil {
		return err
	}
	if err := to.Close(); err != nil {
		return err
	}
	fmt.Println(total)
	return nil
}

func inMemory(input string, piece int) error {
	held, err := os.ReadFile(input)
	if err != nil {
		return err
	}
	var added sum
	if _, err := through(&memory{held: held}, &added, piece); err != nil {
		return err
	}
	fmt.Println(added.count, added.sum)
	return nil
}

func main() {
	args := os.Args[1:]
	number := 0
	if len(args) == 4 && (args[0] == "copy" || args[0] == "wrap") || len(args) == 3 && (args[0] == "memory" || args[0] == "async") {
		number, _ = strconv.Atoi(args[2])
	}
	if number < 1 {
		fmt.Fprintln(os.Stderr, usage)
		os.Exit(2)
	}
	var err error
	switch args[0] {
	case "copy":
		err = files(args[1], args[3], 0, number)
	case "wrap":
		err = files(args[1], args[3], number, 4096)
	default:
		err = inMemory(args[1], number)
	}
	if err != nil {
		fmt.Fprintln(os.Stderr, "streams:", err)
		os.Exit(1)
	}
}
