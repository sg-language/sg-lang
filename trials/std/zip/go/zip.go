// `zip`: `std`'s zip archives measured against Go's `archive/zip`, and, built with `-tags klauspost`, against the one of
// `klauspost/compress`, which has the same calls (choice 4316). Five ways of using them:
//
//	zip write FILE SIZE OUT        FILE cut into parts of SIZE bytes, `logs/part-00000.txt` and on, each deflated at
//	                               level 6 into the archive OUT
//	zip read ARCHIVE               every entry of ARCHIVE opened into memory, its CRC-32 checked
//	zip list ARCHIVE               the name and the size of every entry, as the archive lists them
//	zip open ARCHIVE COUNT NAME    ARCHIVE, held in memory, opened COUNT times, each time the entry NAME looked up and
//	                               opened, as a document that was sent in is
//	zip copy ARCHIVE OUT           the first entry of ARCHIVE written into the file OUT, a piece at a time
//
// What all but `list` print: how many entries and their bytes. An archive that cannot be read, or has no entry of that
// name, is told on the standard error, with exit code 1; a wrong use, with 2.
package main

import (
	"bufio"
	"bytes"
	"errors"
	"fmt"
	"io"
	"os"
	"strconv"
	"sync"
	"time"
)

// Compressors that are used again, as `archive/zip` keeps its own of level 5: a level is chosen by registering one.
var deflaters sync.Pool

type pooled struct{ *deflater }

func (p pooled) Close() error {
	err := p.deflater.Close()
	deflaters.Put(p.deflater)
	return err
}

func levelSix(target io.Writer) (io.WriteCloser, error) {
	if kept, ok := deflaters.Get().(*deflater); ok {
		kept.Reset(target)
		return pooled{kept}, nil
	}
	made, err := newDeflater(target, 6)
	return pooled{made}, err
}

func write(path, out string, size int) error {
	data, err := os.ReadFile(path)
	if err != nil {
		return err
	}
	file, err := os.Create(out)
	if err != nil {
		return err
	}
	defer file.Close()
	when := time.Date(2026, 11, 20, 13, 45, 30, 0, time.UTC)
	// It has a buffer of its own.
	archive := newWriter(file)
	archive.RegisterCompressor(deflated, levelSix)
	entries := 0
	for at := 0; at < len(data); at += size {
		header := &archiveHeader{Name: fmt.Sprintf("logs/part-%05d.txt", entries), Method: deflated, Modified: when}
		entry, err := archive.CreateHeader(header)
		if err != nil {
			return err
		}
		if _, err := entry.Write(data[at:min(at+size, len(data))]); err != nil {
			return err
		}
		entries++
	}
	if err := archive.Close(); err != nil {
		return err
	}
	fmt.Printf("entries %d\nbytes %d\n", entries, len(data))
	return file.Close()
}

// The bytes of an entry, read to its end, where its CRC-32 is checked.
func opened(file *archiveFile) ([]byte, error) {
	source, err := file.Open()
	if err != nil {
		return nil, err
	}
	defer source.Close()
	data := bytes.NewBuffer(make([]byte, 0, file.UncompressedSize64+bytes.MinRead))
	_, err = data.ReadFrom(source)
	return data.Bytes(), err
}

func read(path string) error {
	archive, err := openReader(path)
	if err != nil {
		return err
	}
	defer archive.Close()
	total := 0
	for _, file := range archive.File {
		data, err := opened(file)
		if err != nil {
			return err
		}
		total += len(data)
	}
	fmt.Printf("entries %d\nbytes %d\n", len(archive.File), total)
	return nil
}

func list(path string) error {
	archive, err := openReader(path)
	if err != nil {
		return err
	}
	defer archive.Close()
	out := bufio.NewWriterSize(os.Stdout, 65536)
	for _, file := range archive.File {
		fmt.Fprintf(out, "%s %d\n", file.Name, file.UncompressedSize64)
	}
	return out.Flush()
}

func find(archive *archiveReader, name string) *archiveFile {
	for _, file := range archive.File {
		if file.Name == name {
			return file
		}
	}
	return nil
}

func open(path, name string, count int) error {
	data, err := os.ReadFile(path)
	if err != nil {
		return err
	}
	total := 0
	for range count {
		archive, err := newReader(bytes.NewReader(data), int64(len(data)))
		if err != nil {
			return err
		}
		file := find(archive, name)
		if file == nil {
			return errors.New("no entry " + name)
		}
		entry, err := opened(file)
		if err != nil {
			return err
		}
		total += len(entry)
	}
	fmt.Printf("entries %d\nbytes %d\n", count, total)
	return nil
}

func copyFirst(path, out string) error {
	archive, err := openReader(path)
	if err != nil {
		return err
	}
	defer archive.Close()
	source, err := archive.File[0].Open()
	if err != nil {
		return err
	}
	defer source.Close()
	target, err := os.Create(out)
	if err != nil {
		return err
	}
	defer target.Close()
	total, err := io.Copy(target, source)
	if err != nil {
		return err
	}
	fmt.Printf("entries 1\nbytes %d\n", total)
	return target.Close()
}

func main() {
	args := os.Args[1:]
	number := 0
	if len(args) == 4 {
		number, _ = strconv.Atoi(args[2])
	}
	usage := number > 0 && (args[0] == "write" || args[0] == "open") ||
		len(args) == 3 && args[0] == "copy" ||
		len(args) == 2 && (args[0] == "read" || args[0] == "list")
	if !usage {
		fmt.Fprintln(os.Stderr, "usage: zip write FILE SIZE OUT | read ARCHIVE | list ARCHIVE | open ARCHIVE COUNT NAME | copy ARCHIVE OUT")
		os.Exit(2)
	}
	var err error
	switch args[0] {
	case "write":
		err = write(args[1], args[3], number)
	case "open":
		err = open(args[1], args[3], number)
	case "copy":
		err = copyFirst(args[1], args[2])
	case "read":
		err = read(args[1])
	default:
		err = list(args[1])
	}
	if err != nil {
		fmt.Fprintf(os.Stderr, "zip: %s: %v\n", args[1], err)
		os.Exit(1)
	}
}
