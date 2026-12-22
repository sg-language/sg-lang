// `process` in Go, on `os/exec` (choices 4042 to 4045, 4047). See ../sg/process.sg for what it
// prints.
package main

import (
	"fmt"
	"io"
	"os"
	"os/exec"
	"strconv"
)

const usage = "usage: process run COUNT | output COUNT | many COUNT TASKS | read MEGABYTES | pipe MEGABYTES"

func fail(code int, args ...any) {
	fmt.Fprintln(os.Stderr, args...)
	os.Exit(code)
}

func run(count int) error {
	for range count {
		if err := exec.Command("true").Run(); err != nil {
			return err
		}
	}
	fmt.Printf("runs %d\n", count)
	return nil
}

func output(count int) error {
	bytes := 0
	for i := range count {
		text, err := exec.Command("echo", "line "+strconv.Itoa(i)).Output()
		if err != nil {
			return err
		}
		bytes += len(text)
	}
	fmt.Printf("runs %d\nbytes %d\n", count, bytes)
	return nil
}

func many(count, tasks int) error {
	type done struct {
		bytes int
		err   error
	}
	running := make(chan done, tasks)
	for first := range tasks {
		go func() {
			bytes := 0
			for i := first; i < count; i += tasks {
				text, err := exec.Command("echo", "line "+strconv.Itoa(i)).Output()
				if err != nil {
					running <- done{err: err}
					return
				}
				bytes += len(text)
			}
			running <- done{bytes: bytes}
		}()
	}
	bytes := 0
	for range tasks {
		one := <-running
		if one.err != nil {
			return one.err
		}
		bytes += one.bytes
	}
	fmt.Printf("runs %d\nbytes %d\n", count, bytes)
	return nil
}

func readAll(from io.Reader) (int, error) {
	buffer := make([]byte, 65536)
	bytes := 0
	for {
		n, err := from.Read(buffer)
		bytes += n
		if err == io.EOF {
			return bytes, nil
		}
		if err != nil {
			return bytes, err
		}
	}
}

func read(megabytes int) error {
	head := exec.Command("head", "-c", strconv.Itoa(megabytes*1048576), "/dev/zero")
	from, err := head.StdoutPipe()
	if err != nil {
		return err
	}
	if err := head.Start(); err != nil {
		return err
	}
	bytes, err := readAll(from)
	if err != nil {
		return err
	}
	fmt.Printf("bytes %d\n", bytes)
	return head.Wait()
}

func pipe(megabytes int) error {
	cat := exec.Command("cat")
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
	go func() {
		buffer := make([]byte, 65536)
		for i := range buffer {
			buffer[i] = 7
		}
		for range megabytes * 16 {
			if _, err := to.Write(buffer); err != nil {
				feeding <- err
				return
			}
		}
		feeding <- to.Close()
	}()
	bytes, err := readAll(from)
	if err != nil {
		return err
	}
	if err := <-feeding; err != nil {
		return err
	}
	fmt.Printf("bytes %d\n", bytes)
	return cat.Wait()
}

func main() {
	args := os.Args[1:]
	count := -1
	if len(args) >= 2 {
		if n, err := strconv.Atoi(args[1]); err == nil {
			count = n
		}
	}
	var err error
	ways := map[string]func(int) error{"run": run, "output": output, "read": read, "pipe": pipe}
	if len(args) == 3 && args[0] == "many" && count >= 0 {
		tasks, wrong := strconv.Atoi(args[2])
		if wrong != nil || tasks < 1 {
			fail(2, usage)
		}
		err = many(count, tasks)
	} else if len(args) == 2 && count >= 0 && ways[args[0]] != nil {
		err = ways[args[0]](count)
	} else {
		fail(2, usage)
	}
	if err != nil {
		fail(1, "process:", err)
	}
}
