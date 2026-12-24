// `backup` in Go, on `compress/gzip`, `crypto/sha256`, `hash/crc32` and `log/slog`, or, built with the tag `fast`, on
// `klauspost/compress` and `zap` with its buffer (choice 4320). See ../sg/backup.sg for what it does and prints. What
// compresses, opens and logs is in with_std.go and with_fast.go.
package main

import (
	"bufio"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"hash"
	"hash/crc32"
	"io"
	"os"
	"path/filepath"
	"strconv"
)

const (
	piece = 65536
	usage = "usage: backup make FILE SIZE FOLDER | backup check FOLDER"
)

// What is known of a part before it is compressed.
type part struct {
	Bytes  int64  `json:"bytes"`
	Crc32  string `json:"crc32"`
	Sha256 string `json:"sha256"`
}

type manifest struct {
	Bytes int64  `json:"bytes"`
	Parts []part `json:"parts"`
}

// What is added up of the bytes of a part. It and the others below are kept and begun again for each part, by the calls
// the library has for it.
type sums struct {
	crc32  hash.Hash32
	sha256 hash.Hash
}

func newSums() sums {
	return sums{crc32.NewIEEE(), sha256.New()}
}

func (s sums) reset() {
	s.crc32.Reset()
	s.sha256.Reset()
}

func (s sums) part(bytes int64) part {
	return part{bytes, fmt.Sprintf("%08x", s.crc32.Sum32()), hex.EncodeToString(s.sha256.Sum(nil))}
}

func nameOf(number int) string {
	return fmt.Sprintf("part-%05d.gz", number)
}

func write(log logger, path string, size int64, folder string) error {
	source, err := os.Open(path)
	if err != nil {
		return err
	}
	defer source.Close()
	info, err := source.Stat()
	if err != nil {
		return err
	}
	if err := os.MkdirAll(folder, 0o755); err != nil {
		return err
	}
	target := bufio.NewWriterSize(nil, piece)
	packer, err := newPacker(target, 6)
	if err != nil {
		return err
	}
	sums := newSums()
	// A writer that hands what it is given to each of the three.
	all := io.MultiWriter(sums.crc32, sums.sha256, packer)
	buffer := make([]byte, piece)
	one := func(name string) (part, error) {
		file, err := os.Create(name)
		if err != nil {
			return part{}, err
		}
		defer file.Close()
		target.Reset(file)
		packer.Reset(target)
		sums.reset()
		bytes, err := io.CopyBuffer(all, io.LimitReader(source, size), buffer)
		if err != nil {
			return part{}, err
		}
		if err := packer.Close(); err != nil {
			return part{}, err
		}
		if err := target.Flush(); err != nil {
			return part{}, err
		}
		return sums.part(bytes), file.Close()
	}
	made := manifest{Parts: []part{}}
	for number := range int((info.Size() + size - 1) / size) {
		p, err := one(filepath.Join(folder, nameOf(number)))
		if err != nil {
			return err
		}
		log.written(number, &p)
		made.Bytes += p.Bytes
		made.Parts = append(made.Parts, p)
	}
	text, err := json.Marshal(&made)
	if err != nil {
		return err
	}
	return os.WriteFile(filepath.Join(folder, "manifest.json"), text, 0o644)
}

// Whether every part is what the manifest says.
func check(log logger, folder string) (bool, error) {
	text, err := os.ReadFile(filepath.Join(folder, "manifest.json"))
	if err != nil {
		return false, err
	}
	var kept manifest
	if err := json.Unmarshal(text, &kept); err != nil {
		return false, err
	}
	source := bufio.NewReaderSize(nil, piece)
	var reader opener
	sums := newSums()
	both := io.MultiWriter(sums.crc32, sums.sha256)
	buffer := make([]byte, piece)
	// What a part holds, opened no further than a byte past the bytes it should have.
	opened := func(name string, bytes int64) (part, error) {
		file, err := os.Open(name)
		if err != nil {
			return part{}, err
		}
		defer file.Close()
		source.Reset(file)
		if err := reader.Reset(source); err != nil {
			return part{}, err
		}
		sums.reset()
		held, err := io.CopyBuffer(both, io.LimitReader(&reader, bytes+1), buffer)
		return sums.part(held), err
	}
	damaged, whole := 0, int64(0)
	for number, p := range kept.Parts {
		found, err := opened(filepath.Join(folder, nameOf(number)), p.Bytes)
		if err == nil && found != p {
			err = errors.New("it holds something else")
		}
		if err == nil {
			whole += p.Bytes
			continue
		}
		damaged++
		fmt.Println("damaged", nameOf(number))
		log.damaged(number, err)
	}
	fmt.Printf("parts %d\ndamaged %d\nbytes %d\nmanifest %x\n", len(kept.Parts), damaged, whole, sha256.Sum256(text))
	return damaged == 0, nil
}

func run(args []string) int {
	size := int64(0)
	if len(args) == 4 && args[0] == "make" {
		size, _ = strconv.ParseInt(args[2], 10, 64)
	}
	checks := len(args) == 2 && args[0] == "check"
	if size < 1 && !checks {
		fmt.Fprintln(os.Stderr, usage)
		return 2
	}
	log := newLogger()
	defer log.end()
	folder := args[len(args)-1]
	var err error
	if !checks {
		err = write(log, args[1], size, folder)
	}
	whole := false
	if err == nil {
		whole, err = check(log, folder)
	}
	if err != nil {
		fmt.Fprintf(os.Stderr, "backup: %s: %v\n", args[1], err)
	}
	if !whole {
		return 1
	}
	return 0
}

func main() {
	os.Exit(run(os.Args[1:]))
}
