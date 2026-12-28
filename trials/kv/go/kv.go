// `kv`: a store of keys and values held in memory, each change written first to a log in the folder
// it is given, so that what was answered `OK` is there again when the store starts after a crash.
//
//	kv [--sync always|batch|never] DIR
//
// The commands come on the input, a line each: `SET key value` (the key ends at the next space, the
// value is the rest of the line, spaces and all), `GET key`, `DEL key` and `COMPACT`; a key and a
// value are bytes, UTF-8 or not, and a line ends at `\n` alone. `SET` answers `OK`, `GET` the value or
// `(nil)`, `DEL` `1` or `0`, `COMPACT` `OK`. A line that is not a command is told on the standard error,
// and the store ends with 1 once the input is done.
//
// The log, `DIR/log`, is records one after another (choice 1845), each
//
//	crc u32 | op u8 | key length u32 | value length u32 | key | value
//
// little-endian, the CRC-32 that of everything after it; the op is 1 for a set, 2 for a delete, whose
// value is empty. The input is read in blocks of up to 64 KB; what one block asks is answered after
// its records are on the disk (`--sync batch`, the default), or with the log only handed to the system
// (`never`); with `always` each command is answered after its record is on the disk. A record cut off at
// the end of the log, as a crash in the middle of a write leaves it, is cut away and told; a record whose
// CRC is wrong with more after it is damage, and the store does not start (choice 1847). When the log is
// more than twice what the store holds, and more than 1 MB, it is written again with only what is held,
// keys in the order of their bytes, into `DIR/log.new`, which then takes its place (choice 1848).
package main

import (
	"bufio"
	"bytes"
	"encoding/binary"
	"errors"
	"fmt"
	"hash/crc32"
	"io"
	"io/fs"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"unsafe"
)

const (
	headerLength = 13
	inputBlock   = 64 << 10
	opSet        = 1
	opDelete     = 2
	compactFrom  = 1 << 20
)

type syncMode int

const (
	syncBatch syncMode = iota
	syncAlways
	syncNever
)

type store struct {
	values  map[string]string
	folder  string
	logPath string
	file    *os.File
	log     *bufio.Writer
	sync    syncMode
	// The bytes of the log, and of the records of what is held.
	logLength, liveLength int64
	// Records written since the log was last put on the disk.
	unsynced bool
}

func recordLength(key, value int) int64 {
	return int64(headerLength + key + value)
}

// bytesOf gives the bytes of a text without a copy of them. Nobody may change them.
func bytesOf(text string) []byte {
	return unsafe.Slice(unsafe.StringData(text), len(text))
}

// writeRecord writes one record into the log.
func writeRecord(log *bufio.Writer, op byte, key, value []byte) error {
	head := append(log.AvailableBuffer(), 0, 0, 0, 0, op)
	head = binary.LittleEndian.AppendUint32(head, uint32(len(key)))
	head = binary.LittleEndian.AppendUint32(head, uint32(len(value)))
	head = append(head, key...)
	crc := crc32.Update(crc32.ChecksumIEEE(head[4:]), crc32.IEEETable, value)
	binary.LittleEndian.PutUint32(head, crc)
	if _, err := log.Write(head); err != nil {
		return err
	}
	_, err := log.Write(value)
	return err
}

// hold keeps a copy of the key and of the value.
func (s *store) hold(key, value []byte) {
	if held, there := s.values[string(key)]; there {
		s.liveLength -= recordLength(len(key), len(held))
	}
	s.values[string(key)] = string(value)
	s.liveLength += recordLength(len(key), len(value))
}

// drop lets go of a key, where it is there.
func (s *store) drop(key []byte) {
	if held, there := s.values[string(key)]; there {
		delete(s.values, string(key))
		s.liveLength -= recordLength(len(key), len(held))
	}
}

// recover reads the log into the map. A record cut off at the end is cut away; one whose CRC or op is
// wrong with more after it stops the store.
func (s *store) recover() error {
	file, err := os.Open(s.logPath)
	if err != nil {
		return err
	}
	defer file.Close()
	info, err := file.Stat()
	if err != nil {
		return err
	}
	reader, size := bufio.NewReaderSize(file, inputBlock), info.Size()
	var header [headerLength]byte
	var body []byte
	at := int64(0)
	for at < size {
		if _, err := io.ReadFull(reader, header[:]); errors.Is(err, io.ErrUnexpectedEOF) {
			break
		} else if err != nil {
			return err
		}
		crc, op := binary.LittleEndian.Uint32(header[:]), header[4]
		key, value := int64(binary.LittleEndian.Uint32(header[5:])), int64(binary.LittleEndian.Uint32(header[9:]))
		length := headerLength + key + value
		if length > size-at {
			break
		}
		body = slices.Grow(body[:0], int(key+value))[:key+value]
		if _, err := io.ReadFull(reader, body); err != nil {
			return err
		}
		right := crc32.Update(crc32.ChecksumIEEE(header[4:]), crc32.IEEETable, body) == crc
		if !right && at+length == size {
			// The last record of the log, written only in part before a crash.
			break
		}
		switch {
		case right && op == opSet:
			s.hold(body[:key], body[key:])
		case right && op == opDelete && value == 0:
			s.drop(body)
		default:
			return fmt.Errorf("log: a damaged record at %d", at)
		}
		at += length
	}
	s.logLength = at
	if at == size {
		return nil
	}
	fmt.Fprintf(os.Stderr, "kv: log: a record cut off at %d, %d bytes cut\n", at, size-at)
	if err := s.file.Truncate(at); err != nil {
		return err
	}
	if s.sync == syncNever {
		return nil
	}
	return toDisk(s.file)
}

// compact writes the log again with only what the store holds, in the order of the keys' bytes.
func (s *store) compact() error {
	if err := s.log.Flush(); err != nil {
		return err
	}
	type entry struct {
		key, value string
	}
	entries := make([]entry, 0, len(s.values))
	for key, value := range s.values {
		entries = append(entries, entry{key, value})
	}
	slices.SortFunc(entries, func(a, b entry) int { return strings.Compare(a.key, b.key) })
	freshPath := filepath.Join(s.folder, "log.new")
	fresh, err := os.Create(freshPath)
	if err != nil {
		return err
	}
	log, length := bufio.NewWriterSize(fresh, inputBlock), int64(0)
	for _, one := range entries {
		if err := writeRecord(log, opSet, bytesOf(one.key), bytesOf(one.value)); err != nil {
			return err
		}
		length += recordLength(len(one.key), len(one.value))
	}
	if err := log.Flush(); err != nil {
		return err
	}
	if s.sync != syncNever {
		if err := toDisk(fresh); err != nil {
			return err
		}
	}
	if err := fresh.Close(); err != nil {
		return err
	}
	if err := os.Rename(freshPath, s.logPath); err != nil {
		return err
	}
	if s.sync != syncNever {
		if err := folderToDisk(s.folder); err != nil {
			return err
		}
	}
	if err := s.file.Close(); err != nil {
		return err
	}
	if err := s.open(); err != nil {
		return err
	}
	s.logLength, s.liveLength = length, length
	return nil
}

// open opens the log to write at its end, and makes it when it is not there.
func (s *store) open() error {
	file, err := os.OpenFile(s.logPath, os.O_APPEND|os.O_CREATE|os.O_WRONLY, 0o666)
	if err != nil {
		return err
	}
	s.file, s.log = file, bufio.NewWriterSize(file, inputBlock)
	return nil
}

func folderToDisk(folder string) error {
	opened, err := os.Open(folder)
	if err != nil {
		return err
	}
	defer opened.Close()
	return opened.Sync()
}

// logged writes a record; after `always`, it is on the disk.
func (s *store) logged(op byte, key, value []byte) error {
	if err := writeRecord(s.log, op, key, value); err != nil {
		return err
	}
	s.logLength += recordLength(len(key), len(value))
	if s.sync != syncAlways {
		s.unsynced = true
		return nil
	}
	if err := s.log.Flush(); err != nil {
		return err
	}
	return toDisk(s.file)
}

func (s *store) afterChange() error {
	if s.logLength > compactFrom && s.logLength > 2*s.liveLength {
		return s.compact()
	}
	return nil
}

// run does what one line asks and puts its answer behind `out`; false for a line that is not a command.
func (s *store) run(line, out []byte) ([]byte, bool, error) {
	word, rest, spaced := bytes.Cut(line, []byte{' '})
	if !spaced {
		if string(line) != "COMPACT" {
			return out, false, nil
		}
		return append(out, "OK\n"...), true, s.compact()
	}
	switch string(word) {
	case "SET":
		key, value, spaced := bytes.Cut(rest, []byte{' '})
		if !spaced {
			return out, false, nil
		}
		if err := s.logged(opSet, key, value); err != nil {
			return out, true, err
		}
		s.hold(key, value)
		return append(out, "OK\n"...), true, s.afterChange()
	case "GET":
		held, there := s.values[string(rest)]
		if !there {
			return append(out, "(nil)\n"...), true, nil
		}
		return append(append(out, held...), '\n'), true, nil
	case "DEL":
		if _, there := s.values[string(rest)]; !there {
			return append(out, "0\n"...), true, nil
		}
		if err := s.logged(opDelete, rest, nil); err != nil {
			return out, true, err
		}
		s.drop(rest)
		return append(out, "1\n"...), true, s.afterChange()
	}
	return out, false, nil
}

// answer writes what a block asked, once its records are where `--sync` says. When the output has gone,
// Go ends the program as a C program ends, by SIGPIPE.
func (s *store) answer(out []byte) error {
	if s.unsynced {
		if err := s.log.Flush(); err != nil {
			return err
		}
		if s.sync == syncBatch {
			if err := toDisk(s.file); err != nil {
				return err
			}
		}
		s.unsynced = false
	}
	if len(out) == 0 {
		return nil
	}
	_, err := os.Stdout.Write(out)
	return err
}

// serve answers what comes on the input until its end; false where a line was not a command.
func serve(sync syncMode, folder string) (bool, error) {
	if err := os.Mkdir(folder, 0o777); err != nil && !errors.Is(err, fs.ErrExist) {
		return false, err
	}
	s := &store{values: map[string]string{}, folder: folder, logPath: filepath.Join(folder, "log"), sync: sync}
	if err := os.Remove(filepath.Join(folder, "log.new")); err != nil && !errors.Is(err, fs.ErrNotExist) {
		return false, err
	}
	_, err := os.Stat(s.logPath)
	made := errors.Is(err, fs.ErrNotExist)
	if err := s.open(); err != nil {
		return false, err
	}
	if made && sync != syncNever {
		if err := folderToDisk(folder); err != nil {
			return false, err
		}
	}
	if err := s.recover(); err != nil {
		return false, err
	}

	block := make([]byte, inputBlock)
	// A line that goes on past the block it started in, and the answers of a block.
	var carried, out []byte
	number, good := 0, true
	run := func(line []byte) error {
		number++
		var known bool
		var err error
		if out, known, err = s.run(line, out); err != nil {
			return err
		}
		if !known {
			fmt.Fprintf(os.Stderr, "kv: line %d: not a command\n", number)
			good = false
		}
		// Each answer as soon as its record is on the disk.
		if sync == syncAlways {
			err = s.answer(out)
			out = out[:0]
		}
		return err
	}
	for {
		got, err := os.Stdin.Read(block)
		if errors.Is(err, io.EOF) {
			break
		} else if err != nil {
			return false, err
		}
		rest := block[:got]
		for len(rest) > 0 {
			line, after, whole := bytes.Cut(rest, []byte{'\n'})
			if !whole {
				carried = append(carried, rest...)
				break
			}
			if len(carried) > 0 {
				line = append(carried, line...)
				carried = line[:0]
			}
			if err := run(line); err != nil {
				return false, err
			}
			rest = after
		}
		if err := s.answer(out); err != nil {
			return false, err
		}
		out = out[:0]
	}
	// The last line, without its `\n`.
	if len(carried) > 0 {
		if err := run(carried); err != nil {
			return false, err
		}
		if err := s.answer(out); err != nil {
			return false, err
		}
	}
	return good, s.file.Close()
}

func usage() {
	fmt.Fprintln(os.Stderr, "usage: kv [--sync always|batch|never] DIR")
	os.Exit(2)
}

func main() {
	sync, folder := syncBatch, ""
	modes := map[string]syncMode{"always": syncAlways, "batch": syncBatch, "never": syncNever}
	for args := os.Args[1:]; len(args) > 0; args = args[1:] {
		switch {
		case args[0] == "--sync" && len(args) > 1:
			mode, known := modes[args[1]]
			if !known {
				usage()
			}
			sync, args = mode, args[1:]
		case folder == "" && !strings.HasPrefix(args[0], "-"):
			folder = args[0]
		default:
			usage()
		}
	}
	if folder == "" {
		usage()
	}
	good, err := serve(sync, folder)
	if err != nil {
		fmt.Fprintf(os.Stderr, "kv: %v\n", err)
	}
	if err != nil || !good {
		os.Exit(1)
	}
}
