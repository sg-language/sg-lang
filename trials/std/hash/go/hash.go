// `hash` in Go, on `crypto/sha256`, `crypto/sha512` and `crypto/hmac` (choice 4317). See ../sg/hash.sg for the ways of
// using it and what it prints.
package main

import (
	"bufio"
	"crypto/hmac"
	"crypto/sha256"
	"crypto/sha512"
	"fmt"
	"hash"
	"io"
	"os"
	"strconv"
)

const usage = "usage: hash sha256|sha384|sha512 FILE PIECE | chain COUNT 32|64 | hmac FILE"

func whole(h hash.Hash, path string, piece int) error {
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
			h.Write(part[:length])
			part = part[length:]
		}
		if err == io.EOF {
			break
		}
		if err != nil {
			return err
		}
	}
	fmt.Printf("%x\n", h.Sum(nil))
	return nil
}

func chain(count int64) {
	var h [32]byte
	for range count {
		h = sha256.Sum256(h[:])
	}
	fmt.Printf("%x\n", h)
}

func nodes(count int64) {
	var pair [64]byte
	var h [32]byte
	side := 0
	for range count {
		h = sha256.Sum256(pair[:])
		copy(pair[side:], h[:])
		side = 32 - side
	}
	fmt.Printf("%x\n", h)
}

func sign(path string) error {
	source, err := os.Open(path)
	if err != nil {
		return err
	}
	defer source.Close()
	key := make([]byte, 32)
	for i := range key {
		key[i] = byte(i)
	}
	scanner := bufio.NewScanner(source)
	scanner.Buffer(make([]byte, 65536), 1<<30)
	// Kept and begun again for each line, as a program that signs many texts under one key keeps it: after the first
	// `Reset` the key is not taken in anew.
	mac := hmac.New(sha256.New, key)
	var tag, all [32]byte
	lines := 0
	for scanner.Scan() {
		mac.Reset()
		mac.Write(scanner.Bytes())
		mac.Sum(tag[:0])
		for i := range all {
			all[i] ^= tag[i]
		}
		lines++
	}
	if err := scanner.Err(); err != nil {
		return err
	}
	fmt.Printf("lines %d\nxor %x\n", lines, all)
	return nil
}

func wrongUse() {
	fmt.Fprintln(os.Stderr, usage)
	os.Exit(2)
}

func main() {
	args := os.Args[1:]
	if len(args) == 3 && args[0] == "chain" {
		count, err := strconv.ParseInt(args[1], 10, 64)
		if err != nil || count < 0 {
			wrongUse()
		}
		switch args[2] {
		case "32":
			chain(count)
		case "64":
			nodes(count)
		default:
			wrongUse()
		}
		return
	}
	made := map[string]func() hash.Hash{"sha256": sha256.New, "sha384": sha512.New384, "sha512": sha512.New}
	var err error
	if len(args) == 3 && made[args[0]] != nil {
		piece, bad := strconv.Atoi(args[2])
		if bad != nil || piece < 1 {
			wrongUse()
		}
		err = whole(made[args[0]](), args[1], piece)
	} else if len(args) == 2 && args[0] == "hmac" {
		err = sign(args[1])
	} else {
		wrongUse()
	}
	if err != nil {
		fmt.Fprintf(os.Stderr, "hash: %s: %v\n", args[1], err)
		os.Exit(1)
	}
}
