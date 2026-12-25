// `files` in Go, on `os`, `bufio` and `path/filepath` (choice 4321). See ../sg/files.sg for the ways of using it and what
// it prints. Go has one kind of function, which may always wait, so `async` is `small` from many goroutines.
package main

import (
	"bufio"
	"bytes"
	"errors"
	"fmt"
	"io"
	"io/fs"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"sync"
)

const usage = "usage: files small FOLDER TIMES | write COUNT SIZE OUT | lines FILE TIMES | write-lines COUNT WIDTH OUT | filter WORD | random FILE COUNT SIZE any|rising | copy FOLDER OUT | list FOLDER TIMES | walk FOLDER TIMES | info FOLDER TIMES | tree COUNT DEPTH OUT | save COUNT SIZE OUT | root FOLDER TIMES | async FOLDER TASKS TIMES"

func namesOf(folder string) ([]string, error) {
	text, err := os.ReadFile(filepath.Join(folder, "files.txt"))
	if err != nil {
		return nil, err
	}
	return strings.Split(strings.TrimSuffix(string(text), "\n"), "\n"), nil
}

func pathsOf(folder string) ([]string, error) {
	names, err := namesOf(folder)
	if err != nil {
		return nil, err
	}
	base := filepath.Join(folder, "files")
	for i, name := range names {
		names[i] = filepath.Join(base, name)
	}
	return names, nil
}

func letters(length int) string {
	var text strings.Builder
	text.Grow(length)
	for i := range length {
		text.WriteByte(byte('a' + i%26))
	}
	return text.String()
}

func small(folder string, times int) error {
	paths, err := pathsOf(folder)
	if err != nil {
		return err
	}
	files, bytes := 0, 0
	for range times {
		for _, path := range paths {
			held, err := os.ReadFile(path)
			if err != nil {
				return err
			}
			text := string(held)
			files++
			bytes += len(text)
		}
	}
	fmt.Printf("files %d\nbytes %d\n", files, bytes)
	return nil
}

func write(count, size int, out string) error {
	text := letters(size + 26)
	folder := ""
	for i := range count {
		if i%100 == 0 {
			folder = filepath.Join(out, strconv.Itoa(i/100))
			if err := os.MkdirAll(folder, 0o777); err != nil {
				return err
			}
		}
		start := i % 26
		if err := os.WriteFile(filepath.Join(folder, strconv.Itoa(i)+".txt"), []byte(text[start:start+size]), 0o666); err != nil {
			return err
		}
	}
	fmt.Printf("files %d\n", count)
	return nil
}

func lines(path string, times int) error {
	lines, bytes, longest := 0, 0, 0
	for range times {
		file, err := os.Open(path)
		if err != nil {
			return err
		}
		scanner := bufio.NewScanner(file)
		scanner.Buffer(make([]byte, 65536), 1<<30)
		for scanner.Scan() {
			line := scanner.Bytes()
			lines++
			bytes += len(line)
			longest = max(longest, len(line))
		}
		file.Close()
		if err := scanner.Err(); err != nil {
			return err
		}
	}
	fmt.Printf("lines %d\nbytes %d\nlongest %d\n", lines, bytes, longest)
	return nil
}

// The line is written into the buffer's own room, as the page of `bufio.Writer.AvailableBuffer` shows it.
func writeLines(count, width int, out string) error {
	text := letters(width)
	file, err := os.Create(out)
	if err != nil {
		return err
	}
	writer := bufio.NewWriterSize(file, 65536)
	for i := range count {
		line := writer.AvailableBuffer()
		line = strconv.AppendInt(line, int64(i), 10)
		line = append(line, ' ')
		line = append(line, text...)
		line = append(line, ' ')
		line = strconv.AppendInt(line, int64(i*48271%1000003), 10)
		line = append(line, '\n')
		if _, err := writer.Write(line); err != nil {
			return err
		}
	}
	if err := writer.Flush(); err != nil {
		return err
	}
	if err := file.Close(); err != nil {
		return err
	}
	fmt.Printf("lines %d\n", count)
	return nil
}

func filter(word string) error {
	scanner := bufio.NewScanner(os.Stdin)
	scanner.Buffer(make([]byte, 65536), 1<<30)
	out := bufio.NewWriterSize(os.Stdout, 65536)
	wanted := []byte(word)
	for scanner.Scan() {
		if line := scanner.Bytes(); bytes.Contains(line, wanted) {
			out.Write(line)
			out.WriteByte('\n')
		}
	}
	if err := scanner.Err(); err != nil {
		return err
	}
	return out.Flush()
}

func random(path string, count, size int, rising bool) error {
	file, err := os.Open(path)
	if err != nil {
		return err
	}
	defer file.Close()
	info, err := file.Stat()
	if err != nil {
		return err
	}
	places := info.Size() / int64(size)
	buffer := make([]byte, size)
	x, place := int64(1), int64(0)
	bytes, sum := 0, 0
	for range count {
		x = x * 48271 % 2147483647
		if rising {
			place = (place + 1 + x%16) % places
		} else {
			place = x % places
		}
		got, err := file.ReadAt(buffer, place*int64(size))
		if err != nil {
			return err
		}
		bytes += got
		sum += int(buffer[0]) + int(buffer[size-1])
	}
	fmt.Printf("reads %d\nbytes %d\nsum %d\n", count, bytes, sum)
	return nil
}

// Go's library has no call that copies a file; this is how it is written, and `io.Copy` hands the work to the system
// where it can. The mode is the one of the file, as SG's and Rust's calls give it.
func copyFile(from, to string) error {
	source, err := os.Open(from)
	if err != nil {
		return err
	}
	defer source.Close()
	info, err := source.Stat()
	if err != nil {
		return err
	}
	target, err := os.OpenFile(to, os.O_WRONLY|os.O_CREATE|os.O_EXCL, info.Mode().Perm())
	if err != nil {
		return err
	}
	if _, err := io.Copy(target, source); err != nil {
		target.Close()
		return err
	}
	return target.Close()
}

func copyAll(folder, out string) error {
	if err := os.MkdirAll(out, 0o777); err != nil {
		return err
	}
	paths, err := pathsOf(folder)
	if err != nil {
		return err
	}
	for i, path := range paths {
		if err := copyFile(path, filepath.Join(out, strconv.Itoa(i)+".txt")); err != nil {
			return err
		}
	}
	fmt.Printf("files %d\n", len(paths))
	return nil
}

func list(folder string, times int) error {
	inside, err := os.ReadDir(folder)
	if err != nil {
		return err
	}
	names, bytes, folders := 0, 0, 0
	ends := ""
	for range times {
		for _, one := range inside {
			entries, err := os.ReadDir(filepath.Join(folder, one.Name()))
			if err != nil {
				return err
			}
			for _, entry := range entries {
				names++
				bytes += len(entry.Name())
				if entry.IsDir() {
					folders++
				}
			}
			if len(entries) > 0 {
				ends = entries[0].Name() + " " + entries[len(entries)-1].Name()
			}
		}
	}
	fmt.Printf("names %d\nbytes %d\nfolders %d\nthe last from and to %s\n", names, bytes, folders, ends)
	return nil
}

func walk(folder string, times int) error {
	files, folders := 0, 0
	var bytes int64
	for range times {
		err := filepath.WalkDir(folder, func(path string, entry fs.DirEntry, err error) error {
			if err != nil {
				return err
			}
			if entry.IsDir() {
				folders++
				return nil
			}
			info, err := entry.Info()
			if err != nil {
				return err
			}
			files++
			bytes += info.Size()
			return nil
		})
		if err != nil {
			return err
		}
		// The folder itself is told too.
		folders--
	}
	fmt.Printf("files %d\nfolders %d\nbytes %d\n", files, folders, bytes)
	return nil
}

func info(folder string, times int) error {
	paths, err := pathsOf(folder)
	if err != nil {
		return err
	}
	files, missing := 0, 0
	var bytes int64
	for range times {
		for _, path := range paths {
			found, err := os.Stat(path)
			if errors.Is(err, fs.ErrNotExist) {
				missing++
				continue
			}
			if err != nil {
				return err
			}
			files++
			bytes += found.Size()
		}
	}
	fmt.Printf("files %d\nmissing %d\nbytes %d\n", files, missing, bytes)
	return nil
}

func tree(count, depth int, out string) error {
	for i := range count {
		folder := filepath.Join(out, strconv.Itoa(i))
		for level := 1; level < depth; level++ {
			folder = filepath.Join(folder, "d"+strconv.Itoa(level))
		}
		if err := os.MkdirAll(folder, 0o777); err != nil {
			return err
		}
		if err := os.WriteFile(filepath.Join(folder, "file.txt"), nil, 0o666); err != nil {
			return err
		}
	}
	if err := os.RemoveAll(out); err != nil {
		return err
	}
	_, err := os.Stat(out)
	fmt.Printf("folders %d\nthere still %t\n", count*depth, err == nil)
	return nil
}

func save(count, size int, out string) error {
	if err := os.MkdirAll(out, 0o777); err != nil {
		return err
	}
	text := letters(size + 26)
	path := filepath.Join(out, "settings.json")
	fresh := filepath.Join(out, "settings.json.new")
	for i := range count {
		start := i % 26
		if err := os.WriteFile(fresh, []byte(text[start:start+size]), 0o666); err != nil {
			return err
		}
		if err := os.Rename(fresh, path); err != nil {
			return err
		}
	}
	fmt.Printf("saved %d\n", count)
	return nil
}

func root(folder string, times int) error {
	names, err := namesOf(folder)
	if err != nil {
		return err
	}
	inside, err := os.OpenRoot(filepath.Join(folder, "files"))
	if err != nil {
		return err
	}
	defer inside.Close()
	files, bytes := 0, 0
	for range times {
		for _, name := range names {
			held, err := inside.ReadFile(name)
			if err != nil {
				return err
			}
			text := string(held)
			files++
			bytes += len(text)
		}
	}
	fmt.Printf("files %d\nbytes %d\n", files, bytes)
	return nil
}

func together(folder string, tasks, times int) error {
	paths, err := pathsOf(folder)
	if err != nil {
		return err
	}
	bytes := make([]int, tasks)
	errs := make([]error, tasks)
	var reading sync.WaitGroup
	for task := range tasks {
		reading.Go(func() {
			for range times {
				for i := task; i < len(paths); i += tasks {
					held, err := os.ReadFile(paths[i])
					if err != nil {
						errs[task] = err
						return
					}
					text := string(held)
					bytes[task] += len(text)
				}
			}
		})
	}
	reading.Wait()
	if err := errors.Join(errs...); err != nil {
		return err
	}
	total := 0
	for _, part := range bytes {
		total += part
	}
	fmt.Printf("files %d\nbytes %d\n", len(paths)*times, total)
	return nil
}

func main() {
	args := os.Args[1:]
	number := func(place int) int {
		if place >= len(args) {
			return 0
		}
		value, _ := strconv.Atoi(args[place])
		return max(value, 0)
	}
	err := errors.New(usage)
	wrong := err
	first, second, third := number(1), number(2), number(3)
	switch {
	case len(args) == 2 && args[0] == "filter":
		err = filter(args[1])
	case len(args) == 3 && args[0] == "copy":
		err = copyAll(args[1], args[2])
	case len(args) == 3 && second > 0:
		switch args[0] {
		case "small":
			err = small(args[1], second)
		case "lines":
			err = lines(args[1], second)
		case "list":
			err = list(args[1], second)
		case "walk":
			err = walk(args[1], second)
		case "info":
			err = info(args[1], second)
		case "root":
			err = root(args[1], second)
		}
	case len(args) == 4 && args[0] == "async" && second > 0 && third > 0:
		err = together(args[1], second, third)
	case len(args) == 4 && first > 0 && second > 0:
		switch args[0] {
		case "write":
			err = write(first, second, args[3])
		case "write-lines":
			err = writeLines(first, second, args[3])
		case "tree":
			err = tree(first, second, args[3])
		case "save":
			err = save(first, second, args[3])
		}
	case len(args) == 5 && args[0] == "random" && second > 0 && third > 0 && (args[4] == "any" || args[4] == "rising"):
		err = random(args[1], second, third, args[4] == "rising")
	}
	if err == wrong {
		fmt.Fprintln(os.Stderr, usage)
		os.Exit(2)
	}
	if err != nil {
		fmt.Fprintln(os.Stderr, "files:", err)
		os.Exit(1)
	}
}
