// `checksum` in Go, on `hash/crc32` and `hash/adler32` (choice 4317). See ../sg/checksum.sg for the ways of using it and
// what it prints.
package main

import (
	"bufio"
	"fmt"
	"hash"
	"hash/adler32"
	"hash/crc32"
	"io"
	"os"
	"strconv"
)

const usage = "usage: checksum crc32|adler32 FILE PIECE | lines FILE"

func whole(sum hash.Hash32, path string, piece int) error {
	source, err := os.Open(path)
	if err != nil {
		return err
	}
	defer source.Close()
	buffer := make([]byte, 65536)
	for {
		count, err := source.Read(buffer)
		for part := buffer[:count]; len(part) > 0; {
			length := min(piece, len(part))
			sum.Write(part[:length])
			part = part[length:]
		}
		if err == io.EOF {
			break
		}
		if err != nil {
			return err
		}
	}
	fmt.Printf("%08x\n", sum.Sum32())
	return nil
}

func lines(path string) error {
	source, err := os.Open(path)
	if err != nil {
		return err
	}
	defer source.Close()
	scanner := bufio.NewScanner(source)
	scanner.Buffer(make([]byte, 65536), 1<<30)
	count := 0
	all := uint32(0)
	for scanner.Scan() {
		all ^= crc32.ChecksumIEEE(scanner.Bytes())
		count++
	}
	if err := scanner.Err(); err != nil {
		return err
	}
	fmt.Printf("lines %d\nxor %08x\n", count, all)
	return nil
}

func wrongUse() {
	fmt.Fprintln(os.Stderr, usage)
	os.Exit(2)
}

func main() {
	args := os.Args[1:]
	var err error
	if len(args) == 3 && (args[0] == "crc32" || args[0] == "adler32") {
		piece, bad := strconv.Atoi(args[2])
		if bad != nil || piece < 1 {
			wrongUse()
		}
		if args[0] == "crc32" {
			err = whole(crc32.NewIEEE(), args[1], piece)
		} else {
			err = whole(adler32.New(), args[1], piece)
		}
	} else if len(args) == 2 && args[0] == "lines" {
		err = lines(args[1])
	} else {
		wrongUse()
	}
	if err != nil {
		fmt.Fprintf(os.Stderr, "checksum: %s: %v\n", args[1], err)
		os.Exit(1)
	}
}
