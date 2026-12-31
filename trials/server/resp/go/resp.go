// The store of the server lane in Go (choices 1701, 1702, 4634), as `../c/resp.c` describes it: a part of
// RESP2 (PING, GET, SET, DEL) over 64 maps, each behind a lock of its own; each connection reads into a
// buffer of 4 KB, which grows when one command does not fit, answers every whole command the buffer
// holds and sends the answers together; a command of more than 1,024 parts or a part of more than
// 1 MB closes the connection.
//
//	resp PORT
//
// Each connection is a goroutine of its own, on the `net` of Go's library, which gives a socket TCP_NODELAY by
// itself. A map is looked up with the bytes of the key where they lie; a key is copied only when it is new.
package main

import (
	"fmt"
	"net"
	"os"
	"strconv"
	"sync"
	"time"
)

const (
	shards      = 64
	firstBuffer = 4096
	mostParts   = 1024
	mostPart    = 1 << 20
)

type shard struct {
	sync.Mutex
	held map[string][]byte
	// So that two locks do not lie in one line of the cache.
	_ [48]byte
}

type store [shards]shard

func (s *store) of(key []byte) *shard {
	h := uint64(14695981039346656037)
	for _, b := range key {
		h = (h ^ uint64(b)) * 1099511628211
	}
	return &s[h&(shards-1)]
}

func putNumber(out []byte, kind byte, n int) []byte {
	return append(strconv.AppendInt(append(out, kind), int64(n), 10), '\r', '\n')
}

type line int

const (
	whole line = iota
	incomplete
	wrong
)

// A number written in decimal and ended by CRLF at `at`: the number and where the line ends.
func readNumber(bytes []byte, at int) (line, int, int) {
	i, minus, value := at, false, 0
	if i < len(bytes) && bytes[i] == '-' {
		minus = true
		i++
	}
	digits := i
	for ; i < len(bytes) && bytes[i] >= '0' && bytes[i] <= '9'; i++ {
		if value > 1_000_000_000 {
			return wrong, 0, 0
		}
		value = value*10 + int(bytes[i]-'0')
	}
	if i+1 >= len(bytes) {
		if len(bytes)-at > 24 {
			return wrong, 0, 0
		}
		return incomplete, 0, 0
	}
	if i == digits || bytes[i] != '\r' || bytes[i+1] != '\n' {
		return wrong, 0, 0
	}
	if minus {
		value = -value
	}
	return whole, value, i + 2
}

func isWord(part []byte, word string) bool {
	if len(part) != len(word) {
		return false
	}
	for i, b := range part {
		if b|0x20 != word[i] {
			return false
		}
	}
	return true
}

func (s *store) run(parts [][]byte, out []byte) []byte {
	switch name := parts[0]; {
	case isWord(name, "ping") && len(parts) == 1:
		return append(out, "+PONG\r\n"...)
	case isWord(name, "get") && len(parts) == 2:
		in := s.of(parts[1])
		in.Lock()
		value, there := in.held[string(parts[1])]
		if there {
			out = append(append(putNumber(out, '$', len(value)), value...), '\r', '\n')
		} else {
			out = append(out, "$-1\r\n"...)
		}
		in.Unlock()
		return out
	case isWord(name, "set") && len(parts) == 3:
		in := s.of(parts[1])
		in.Lock()
		if value, there := in.held[string(parts[1])]; there && len(value) == len(parts[2]) {
			// As long as the one before: written over it, and the map is as it was.
			copy(value, parts[2])
		} else {
			in.held[string(parts[1])] = append(value[:0], parts[2]...)
		}
		in.Unlock()
		return append(out, "+OK\r\n"...)
	case isWord(name, "del") && len(parts) >= 2:
		gone := 0
		for _, key := range parts[1:] {
			in := s.of(key)
			in.Lock()
			if _, there := in.held[string(key)]; there {
				delete(in.held, string(key))
				gone++
			}
			in.Unlock()
		}
		return putNumber(out, ':', gone)
	}
	return append(out, "-ERR unknown command or wrong number of arguments\r\n"...)
}

// Answers every whole command in `bytes`; how many bytes it used, or -1 when the client broke the protocol.
func (s *store) serveAll(bytes []byte, parts [][]byte, out []byte) (int, [][]byte, []byte) {
	used := 0
	for used < len(bytes) {
		if bytes[used] != '*' {
			return -1, parts, out
		}
		how, count, at := readNumber(bytes, used+1)
		if how == incomplete {
			return used, parts, out
		}
		if how == wrong || count < 1 || count > mostParts {
			return -1, parts, out
		}
		parts = parts[:0]
		for range count {
			if at >= len(bytes) {
				return used, parts, out
			}
			if bytes[at] != '$' {
				return -1, parts, out
			}
			how, n, next := readNumber(bytes, at+1)
			if how == incomplete {
				return used, parts, out
			}
			if how == wrong || n < 0 || n > mostPart {
				return -1, parts, out
			}
			if len(bytes)-next < n+2 {
				return used, parts, out
			}
			end := next + n
			if bytes[end] != '\r' || bytes[end+1] != '\n' {
				return -1, parts, out
			}
			parts = append(parts, bytes[next:end])
			at = end + 2
		}
		out = s.run(parts, out)
		used = at
	}
	return used, parts, out
}

func (s *store) serve(conn net.Conn) {
	defer conn.Close()
	buffer, length := make([]byte, firstBuffer), 0
	var out []byte
	var parts [][]byte
	for {
		if length == len(buffer) {
			buffer = append(buffer, make([]byte, len(buffer))...)
		}
		n, err := conn.Read(buffer[length:])
		if err != nil {
			// A connection that fails ends alone.
			return
		}
		length += n
		used := 0
		used, parts, out = s.serveAll(buffer[:length], parts, out[:0])
		if used < 0 {
			_, _ = conn.Write(append(out, "-ERR Protocol error\r\n"...))
			return
		}
		if len(out) > 0 {
			if _, err := conn.Write(out); err != nil {
				return
			}
		}
		length = copy(buffer, buffer[used:length])
	}
}

func main() {
	if len(os.Args) != 2 {
		fmt.Fprintln(os.Stderr, "usage: resp PORT")
		os.Exit(2)
	}
	held := new(store)
	for i := range held {
		held[i].held = make(map[string][]byte)
	}
	listener, err := net.Listen("tcp", ":"+os.Args[1])
	if err != nil {
		fmt.Fprintln(os.Stderr, "resp:", err)
		os.Exit(1)
	}
	for {
		conn, err := listener.Accept()
		if err != nil {
			// Too many open files, say: try again soon.
			time.Sleep(10 * time.Millisecond)
			continue
		}
		go held.serve(conn)
	}
}
