// `process` in Go, on `os/exec` (choices 4042 to 4045, 4047, 4323). See ../sg/process.sg for what it
// prints.
package main

import (
	"bufio"
	"bytes"
	"context"
	"fmt"
	"io"
	"os"
	"os/exec"
	"strconv"
	"strings"
	"time"
)

const usage = "usage: process run COUNT MEGABYTES | output COUNT [FILE] | many COUNT TASKS | read MEGABYTES | lines FILE | pipe MEGABYTES PIECE | pipeline COUNT BYTES | limit COUNT MILLISECONDS SECONDS"

func fail(code int, args ...any) {
	fmt.Fprintln(os.Stderr, args...)
	os.Exit(code)
}

// The program has the streams of this one, which `os/exec` gives only where it is told to.
func ours(command *exec.Cmd) *exec.Cmd {
	command.Stdin, command.Stdout, command.Stderr = os.Stdin, os.Stdout, os.Stderr
	return command
}

// What the program writes, as text; its errors stay with this one, which `Output` else would read too.
func textOf(command *exec.Cmd) (string, error) {
	command.Stderr = os.Stderr
	text, err := command.Output()
	return string(text), err
}

func run(count, megabytes int) error {
	held := bytes.Repeat([]byte{1}, megabytes*1048576)
	for range count {
		if err := ours(exec.Command("true")).Run(); err != nil {
			return err
		}
	}
	// One byte of each 4 KB is looked at, so that all of it was held until now.
	pages := 0
	for place := 0; place < len(held); place += 4096 {
		pages += int(held[place])
	}
	fmt.Printf("runs %d\npages %d\n", count, pages)
	return nil
}

func echo(i int) *exec.Cmd {
	return exec.Command("echo", "line "+strconv.Itoa(i))
}

func output(count int, file string) error {
	size := 0
	for i := range count {
		command := echo(i)
		if file != "" {
			command = exec.Command("cat", file)
		}
		text, err := textOf(command)
		if err != nil {
			return err
		}
		size += len(text)
	}
	fmt.Printf("runs %d\nbytes %d\n", count, size)
	return nil
}

func many(count, tasks int) error {
	type done struct {
		size int
		err  error
	}
	running := make(chan done, tasks)
	for first := range tasks {
		go func() {
			size := 0
			for i := first; i < count; i += tasks {
				text, err := textOf(echo(i))
				if err != nil {
					running <- done{err: err}
					return
				}
				size += len(text)
			}
			running <- done{size: size}
		}()
	}
	size := 0
	for range tasks {
		one := <-running
		if one.err != nil {
			return one.err
		}
		size += one.size
	}
	fmt.Printf("runs %d\nbytes %d\n", count, size)
	return nil
}

func readAll(from io.Reader, piece int) (int, error) {
	// Pieces smaller than a pipe holds are taken from a buffer.
	if piece < 65536 {
		from = bufio.NewReaderSize(from, 65536)
	}
	buffer := make([]byte, piece)
	size := 0
	for {
		n, err := from.Read(buffer)
		size += n
		if err == io.EOF {
			return size, nil
		}
		if err != nil {
			return size, err
		}
	}
}

func read(megabytes int) error {
	head := exec.Command("head", "-c", strconv.Itoa(megabytes*1048576), "/dev/zero")
	head.Stderr = os.Stderr
	from, err := head.StdoutPipe()
	if err != nil {
		return err
	}
	if err := head.Start(); err != nil {
		return err
	}
	size, err := readAll(from, 65536)
	if err != nil {
		return err
	}
	if err := head.Wait(); err != nil {
		return err
	}
	fmt.Printf("bytes %d\n", size)
	return nil
}

func lines(file string) error {
	cat := exec.Command("cat", file)
	cat.Stderr = os.Stderr
	from, err := cat.StdoutPipe()
	if err != nil {
		return err
	}
	if err := cat.Start(); err != nil {
		return err
	}
	lines, size := 0, 0
	scanner := bufio.NewScanner(from)
	scanner.Buffer(make([]byte, 65536), 1<<30)
	for scanner.Scan() {
		lines++
		size += len(scanner.Bytes())
	}
	if err := scanner.Err(); err != nil {
		return err
	}
	if err := cat.Wait(); err != nil {
		return err
	}
	fmt.Printf("lines %d\nbytes %d\n", lines, size)
	return nil
}

// `megabytes` megabytes written to a pipe, `piece` bytes at a time, which is then closed.
func feed(to io.WriteCloser, megabytes, piece int) error {
	pieces := bytes.Repeat([]byte{7}, piece)
	count := megabytes * 1048576 / piece
	if piece >= 65536 {
		for range count {
			if _, err := to.Write(pieces); err != nil {
				return err
			}
		}
		return to.Close()
	}
	writer := bufio.NewWriterSize(to, 65536)
	for range count {
		if _, err := writer.Write(pieces); err != nil {
			return err
		}
	}
	if err := writer.Flush(); err != nil {
		return err
	}
	return to.Close()
}

func pipe(megabytes, piece int) error {
	cat := exec.Command("cat")
	cat.Stderr = os.Stderr
	to, err := cat.StdinPipe()
	if err != nil {
		return err
	}
	from, err := cat.StdoutPipe()
	if err != nil {
		return err
	}
	if err := cat.Start(); err != nil {
		return err
	}
	feeding := make(chan error, 1)
	go func() { feeding <- feed(to, megabytes, piece) }()
	size, err := readAll(from, piece)
	if err != nil {
		return err
	}
	if err := <-feeding; err != nil {
		return err
	}
	if err := cat.Wait(); err != nil {
		return err
	}
	fmt.Printf("bytes %d\n", size)
	return nil
}

func pipeline(count, size int) error {
	total := 0
	for range count {
		head := exec.Command("head", "-c", strconv.Itoa(size), "/dev/zero")
		cat := exec.Command("cat")
		wc := exec.Command("wc", "-c")
		head.Stderr, cat.Stderr = os.Stderr, os.Stderr
		var err error
		if cat.Stdin, err = head.StdoutPipe(); err != nil {
			return err
		}
		if wc.Stdin, err = cat.StdoutPipe(); err != nil {
			return err
		}
		if err := head.Start(); err != nil {
			return err
		}
		if err := cat.Start(); err != nil {
			return err
		}
		counted, err := textOf(wc)
		if err != nil {
			return err
		}
		if err := head.Wait(); err != nil {
			return err
		}
		if err := cat.Wait(); err != nil {
			return err
		}
		n, err := strconv.Atoi(strings.TrimSpace(counted))
		if err != nil {
			return err
		}
		total += n
	}
	fmt.Printf("runs %d\nbytes %d\n", count, total)
	return nil
}

func limit(count, milliseconds int, seconds string) error {
	done, stopped := 0, 0
	for range count {
		ctx, cancel := context.WithTimeout(context.Background(), time.Duration(milliseconds)*time.Millisecond)
		err := ours(exec.CommandContext(ctx, "sleep", seconds)).Run()
		late := ctx.Err() != nil
		cancel()
		if err == nil {
			done++
		} else if late {
			stopped++
		} else {
			return err
		}
	}
	fmt.Printf("done %d\nstopped %d\n", done, stopped)
	return nil
}

func main() {
	args := os.Args[1:]
	// The number an argument is, or -1.
	number := func(place int) int {
		if place < len(args) {
			if n, err := strconv.Atoi(args[place]); err == nil {
				return n
			}
		}
		return -1
	}
	way, first, second := "", number(1), number(2)
	if len(args) > 0 {
		way = args[0]
	}
	var err error
	switch {
	case way == "run" && len(args) == 3 && first >= 0 && second >= 0:
		err = run(first, second)
	case way == "output" && len(args) == 2 && first >= 0:
		err = output(first, "")
	case way == "output" && len(args) == 3 && first >= 0:
		err = output(first, args[2])
	case way == "many" && len(args) == 3 && first >= 0 && second > 0:
		err = many(first, second)
	case way == "read" && len(args) == 2 && first >= 0:
		err = read(first)
	case way == "lines" && len(args) == 2:
		err = lines(args[1])
	case way == "pipe" && len(args) == 3 && first >= 0 && second > 0:
		err = pipe(first, second)
	case way == "pipeline" && len(args) == 3 && first >= 0 && second > 0:
		err = pipeline(first, second)
	case way == "limit" && len(args) == 4 && first >= 0 && second > 0 && number(3) >= 0:
		err = limit(first, second, args[3])
	default:
		fail(2, usage)
	}
	if err != nil {
		fail(1, "process:", err)
	}
}
