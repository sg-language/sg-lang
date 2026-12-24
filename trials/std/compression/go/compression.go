// `compression`: `std`'s compression measured against Go's `compress/gzip` and `compress/zlib`, and, built with
// `-tags klauspost`, against `klauspost/compress`, which has the same calls (choice 4316). Four ways of using it, at
// level 6, zlib's default, but for `fast`:
//
//	compression compress FILE OUT  FILE in gzip into OUT, read and written a piece at a time
//	compression fast FILE OUT      the same at level 1, the quickest
//	compression decompress FILE    the gzip FILE opened on the standard output, a piece at a time
//	compression records FILE       each line of FILE, without its `\n`, compressed in zlib and opened again in memory
//
// What `compress` and `fast` print: the bytes they read. What `records` prints: how many lines, their bytes, and how
// many came back the same; the bytes they took compressed go to the standard error, as the size of what they write is not
// compared: each compressor finds its own matches. A file that cannot be read or opened is told on the standard error,
// with exit code 1; a wrong use, with 2.
package main

import (
	"bufio"
	"bytes"
	"fmt"
	"io"
	"os"
)

// What is read from `source` written to `target`, 64 KB at a time.
func pass(target io.Writer, source io.Reader) (int64, error) {
	buffer := make([]byte, 65536)
	total := int64(0)
	for {
		count, err := source.Read(buffer)
		if _, bad := target.Write(buffer[:count]); bad != nil {
			return total, bad
		}
		total += int64(count)
		if err == io.EOF {
			return total, nil
		}
		if err != nil {
			return total, err
		}
	}
}

func compress(path, out string, level int) error {
	source, err := os.Open(path)
	if err != nil {
		return err
	}
	defer source.Close()
	file, err := os.Create(out)
	if err != nil {
		return err
	}
	defer file.Close()
	target := bufio.NewWriterSize(file, 65536)
	writer, err := newGzipWriter(target, level)
	if err != nil {
		return err
	}
	total, err := pass(writer, source)
	if err != nil {
		return err
	}
	if err := writer.Close(); err != nil {
		return err
	}
	if err := target.Flush(); err != nil {
		return err
	}
	fmt.Println("bytes", total)
	return file.Close()
}

func decompress(path string) error {
	source, err := os.Open(path)
	if err != nil {
		return err
	}
	defer source.Close()
	reader, err := newGzipReader(bufio.NewReaderSize(source, 65536))
	if err != nil {
		return err
	}
	_, err = pass(os.Stdout, reader)
	return err
}

func records(path string) error {
	source, err := os.Open(path)
	if err != nil {
		return err
	}
	defer source.Close()
	scanner := bufio.NewScanner(source)
	scanner.Buffer(make([]byte, 65536), 1<<30)
	// Both are kept and begun again for each line, as a program with many small texts keeps them.
	var packed, opened bytes.Buffer
	var held bytes.Reader
	var reader io.ReadCloser
	writer, err := newZlibWriter(&packed, 6)
	if err != nil {
		return err
	}
	var lines, size, same, compressed int64
	for scanner.Scan() {
		line := scanner.Bytes()
		packed.Reset()
		writer.Reset(&packed)
		if _, err := writer.Write(line); err != nil {
			return err
		}
		if err := writer.Close(); err != nil {
			return err
		}
		held.Reset(packed.Bytes())
		if reader == nil {
			reader, err = newZlibReader(&held)
		} else {
			err = reader.(zlibResetter).Reset(&held, nil)
		}
		if err != nil {
			return err
		}
		opened.Reset()
		if _, err := opened.ReadFrom(reader); err != nil {
			return err
		}
		lines++
		size += int64(len(line))
		compressed += int64(packed.Len())
		if bytes.Equal(opened.Bytes(), line) {
			same++
		}
	}
	if err := scanner.Err(); err != nil {
		return err
	}
	fmt.Printf("records %d\nbytes %d\nsame %d\n", lines, size, same)
	fmt.Fprintf(os.Stderr, "compressed %d\n", compressed)
	return nil
}

func main() {
	args := os.Args[1:]
	usage := len(args) == 3 && (args[0] == "compress" || args[0] == "fast") ||
		len(args) == 2 && (args[0] == "decompress" || args[0] == "records")
	if !usage {
		fmt.Fprintln(os.Stderr, "usage: compression compress FILE OUT | fast FILE OUT | decompress FILE | records FILE")
		os.Exit(2)
	}
	var err error
	switch args[0] {
	case "compress":
		err = compress(args[1], args[2], 6)
	case "fast":
		err = compress(args[1], args[2], 1)
	case "decompress":
		err = decompress(args[1])
	default:
		err = records(args[1])
	}
	if err != nil {
		fmt.Fprintf(os.Stderr, "compression: %s: %v\n", args[1], err)
		os.Exit(1)
	}
}
