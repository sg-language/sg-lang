// The store of the server lane in Go (choices 1701, 1702, 4634), as `../c/resp.c` describes it: a part of
// RESP2 (PING, GET, SET, DEL) over 64 maps, each behind a lock of its own; each connection reads into a
// buffer of 4 KB, which grows when one command does not fit, answers every whole command the buffer
// holds and sends the answers together; a command of more than 1,024 parts or a part of more than
// 1 MB closes the connection. Once 64 KB of answers are written they are sent, and the commands behind
// them are run after that, so that a client that asks for much and reads nothing holds so much of the
// server and not all it asked for. A value of 128 KB or more is not copied for a GET but sent from where
// it lies, after the answers before it and before the commands behind it (choice 4721).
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
	// From how many bytes on a value is large.
	largeFrom = 131072
	// The answers one round of a connection holds before it sends them.
	mostAnswers = 65536
)

type shard struct {
	sync.Mutex
	// What is held under a key. A small value is copied for each GET, and a later SET is written over it. A
	// large one lies as its answer goes out, `$`, its length and the ends of the lines with it, so that what is
	// held is `largeFrom` bytes or more for a large one alone, and it is never written again: a GET takes the
	// slice, and a later SET puts another in its place.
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

func putValue(out []byte, value []byte) []byte {
	return append(append(putNumber(out, '$', len(value)), value...), '\r', '\n')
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

// Puts `value` under `key`. What is copied of a large one is copied before the lock is taken.
func (s *store) put(key, value []byte) {
	in := s.of(key)
	if len(value) >= largeFrom {
		answer := putValue(make([]byte, 0, len(value)+16), value)
		in.Lock()
		in.held[string(key)] = answer
		in.Unlock()
		return
	}
	in.Lock()
	if held, there := in.held[string(key)]; there && len(held) == len(value) {
		// As long as the one before: written over it, and the map is as it was.
		copy(held, value)
	} else {
		if len(held) >= largeFrom {
			// It may be on its way to a client.
			held = nil
		}
		in.held[string(key)] = append(held[:0], value...)
	}
	in.Unlock()
}

// Runs one command: `out` with its answer behind what was there, or the answer on its own when it is a large value,
// which goes out after `out`.
func (s *store) run(parts [][]byte, out []byte) (answers, large []byte) {
	switch name := parts[0]; {
	case isWord(name, "ping") && len(parts) == 1:
		return append(out, "+PONG\r\n"...), nil
	case isWord(name, "get") && len(parts) == 2:
		in := s.of(parts[1])
		in.Lock()
		held, there := in.held[string(parts[1])]
		if len(held) >= largeFrom {
			large = held
		} else if there {
			out = putValue(out, held)
		} else {
			out = append(out, "$-1\r\n"...)
		}
		in.Unlock()
		return out, large
	case isWord(name, "set") && len(parts) == 3:
		s.put(parts[1], parts[2])
		return append(out, "+OK\r\n"...), nil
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
		return putNumber(out, ':', gone), nil
	}
	return append(out, "-ERR unknown command or wrong number of arguments\r\n"...), nil
}

// Answers the whole commands in `bytes` until `mostAnswers` bytes of answers are written or one of them is `large`;
// how many bytes it used, or -1 when the client broke the protocol.
func (s *store) serveAll(bytes []byte, parts [][]byte, out []byte) (used int, _ [][]byte, _, large []byte) {
	for used < len(bytes) && len(out) < mostAnswers && large == nil {
		if bytes[used] != '*' {
			return -1, parts, out, nil
		}
		how, count, at := readNumber(bytes, used+1)
		if how == incomplete {
			return used, parts, out, nil
		}
		if how == wrong || count < 1 || count > mostParts {
			return -1, parts, out, nil
		}
		parts = parts[:0]
		for range count {
			if at >= len(bytes) {
				return used, parts, out, nil
			}
			if bytes[at] != '$' {
				return -1, parts, out, nil
			}
			how, n, next := readNumber(bytes, at+1)
			if how == incomplete {
				return used, parts, out, nil
			}
			if how == wrong || n < 0 || n > mostPart {
				return -1, parts, out, nil
			}
			if len(bytes)-next < n+2 {
				return used, parts, out, nil
			}
			end := next + n
			if bytes[end] != '\r' || bytes[end+1] != '\n' {
				return -1, parts, out, nil
			}
			parts = append(parts, bytes[next:end])
			at = end + 2
		}
		out, large = s.run(parts, out)
		used = at
	}
	return used, parts, out, large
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
		for more := true; more; {
			var n int
			var large []byte
			n, parts, out, large = s.serveAll(buffer[used:length], parts, out[:0])
			if n < 0 {
				_, _ = conn.Write(append(out, "-ERR Protocol error\r\n"...))
				return
			}
			used += n
			if len(out) > 0 {
				if _, err := conn.Write(out); err != nil {
					return
				}
			}
			more = large != nil || len(out) >= mostAnswers
			if large != nil {
				if _, err := conn.Write(large); err != nil {
					return
				}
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
