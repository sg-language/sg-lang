// `encoding` in Go, on `encoding/base64`, `encoding/hex` and `net/url` (choice 4306). See ../sg/encoding.sg
// for the ways of using it and what it prints.
package main

import (
	"bufio"
	"encoding/base64"
	"encoding/binary"
	"encoding/hex"
	"errors"
	"fmt"
	"io"
	"net/url"
	"os"
	"strconv"
)

const usage = "usage: encoding encode FILE OUT | decode FILE OUT | encode-lines FILE OUT | decode-lines FILE OUT | hex COUNT SIZE | tokens COUNT LEAST MOST | percent COUNT plain|letters"

var plain = [8]string{"ada lovelace", "istanbul", "7f3a9c2e41", "40,50;60", "what is new?", "report-final_v2.pdf", "news/2026/12", "Please leave the parcel with the neighbour, thank you!"}
var letters = [8]string{"東京都渋谷区", "検索結果", "Москва", "новости", "Αθήνα", "서울특별시", "şığöüç", "北京市朝阳区建国路"}

func fail(code int, args ...any) {
	fmt.Fprintln(os.Stderr, args...)
	os.Exit(code)
}

func must(err error) {
	if err != nil {
		fail(1, "encoding:", err)
	}
}

type splitMix struct{ state uint64 }

func (s *splitMix) next() uint64 {
	s.state += 0x9E3779B97F4A7C15
	z := s.state
	z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9
	z = (z ^ (z >> 27)) * 0x94D049BB133111EB
	return z ^ (z >> 31)
}

// `buffer` filled from as many values as it needs, each value's lowest byte first.
func (s *splitMix) fill(buffer []byte) {
	for len(buffer) >= 8 {
		binary.LittleEndian.PutUint64(buffer, s.next())
		buffer = buffer[8:]
	}
	if len(buffer) > 0 {
		var last [8]byte
		binary.LittleEndian.PutUint64(last[:], s.next())
		copy(buffer, last[:])
	}
}

func lastEight(bytes []byte) uint64 {
	return binary.LittleEndian.Uint64(bytes[len(bytes)-8:])
}

// Reads `path` a full `buffer` at a time, and what is left at its end, gives each piece to `f` and writes
// what `f` gives into `out`.
func eachPiece(path, out string, buffer []byte, f func(piece []byte) []byte) {
	source, err := os.Open(path)
	must(err)
	defer source.Close()
	file, err := os.Create(out)
	must(err)
	target := bufio.NewWriterSize(file, 65536)
	written := 0
	for {
		count, err := io.ReadFull(source, buffer)
		if err == io.EOF {
			break
		}
		if !errors.Is(err, io.ErrUnexpectedEOF) {
			must(err)
		}
		made := f(buffer[:count])
		_, err = target.Write(made)
		must(err)
		written += len(made)
	}
	must(target.Flush())
	must(file.Close())
	fmt.Printf("bytes %d\n", written)
}

func encode(path, out string) {
	text := make([]byte, 65536)
	eachPiece(path, out, make([]byte, 49152), func(piece []byte) []byte {
		base64.StdEncoding.Encode(text, piece)
		return text[:base64.StdEncoding.EncodedLen(len(piece))]
	})
}

func decode(path, out string) {
	bytes := make([]byte, 49152)
	eachPiece(path, out, make([]byte, 65536), func(piece []byte) []byte {
		length, err := base64.StdEncoding.Decode(bytes, piece)
		if err != nil {
			fail(1, "encoding:", path+": not Base64:", err)
		}
		return bytes[:length]
	})
}

func encodeLines(path, out string) {
	lines := make([]byte, 0, 65536+1024)
	eachPiece(path, out, make([]byte, 49152), func(piece []byte) []byte {
		lines = lines[:0]
		for len(piece) > 0 {
			length := min(1024, len(piece))
			lines = base64.StdEncoding.AppendEncode(lines, piece[:length])
			lines = append(lines, '\n')
			piece = piece[length:]
		}
		return lines
	})
}

func decodeLines(path, out string) {
	source, err := os.Open(path)
	must(err)
	defer source.Close()
	file, err := os.Create(out)
	must(err)
	target := bufio.NewWriterSize(file, 65536)
	lines := bufio.NewScanner(source)
	lines.Buffer(make([]byte, 65536), 1<<20)
	bytes := make([]byte, 0, 1024)
	written := 0
	for lines.Scan() {
		bytes, err = base64.StdEncoding.AppendDecode(bytes[:0], lines.Bytes())
		if err != nil {
			fail(1, "encoding:", path+": not Base64:", err)
		}
		_, err = target.Write(bytes)
		must(err)
		written += len(bytes)
	}
	must(lines.Err())
	must(target.Flush())
	must(file.Close())
	fmt.Printf("bytes %d\n", written)
}

func hexOf(count, size int) {
	random := splitMix{1}
	value, text, back := make([]byte, size), make([]byte, size*2), make([]byte, size)
	digits, sum, all := 0, 0, uint64(0)
	for i := range count {
		random.fill(value)
		hex.Encode(text, value)
		if _, err := hex.Decode(back, text); err != nil {
			panic(err)
		}
		digits += len(text)
		sum += int(text[i%len(text)])
		all ^= lastEight(back)
	}
	fmt.Printf("values %d\ndigits %d\nsum %d\nxor %016x\n", count, digits, sum, all)
}

func tokens(count, least, most int) {
	random := splitMix{1}
	token, buffer, back := make([]byte, most), make([]byte, most*4/3+4), make([]byte, most)
	characters, sum, all := 0, 0, uint64(0)
	lengths := uint64(most - least + 1)
	for i := range count {
		length := least + int(random.next()%lengths)
		random.fill(token[:length])
		text := buffer[:base64.RawURLEncoding.EncodedLen(length)]
		base64.RawURLEncoding.Encode(text, token[:length])
		read, err := base64.RawURLEncoding.Decode(back, text)
		if err != nil {
			panic(err)
		}
		characters += len(text)
		sum += int(text[i%len(text)])
		all ^= lastEight(back[:read])
	}
	fmt.Printf("tokens %d\ncharacters %d\nsum %d\nxor %016x\n", count, characters, sum, all)
}

func percent(count int, values [8]string) {
	characters, bytes, sum := 0, 0, 0
	for i := range count {
		text := url.PathEscape(values[i%8])
		characters += len(text)
		sum += int(text[i%len(text)])
		back, err := url.PathUnescape(text)
		if err != nil {
			panic(err)
		}
		bytes += len(back)
		sum += int(back[i%len(back)])
	}
	fmt.Printf("values %d\ncharacters %d\nbytes %d\nsum %d\n", count, characters, bytes, sum)
}

func main() {
	args := os.Args[1:]
	files := map[string]func(path, out string){"encode": encode, "decode": decode, "encode-lines": encodeLines, "decode-lines": decodeLines}
	if len(args) == 3 && files[args[0]] != nil {
		files[args[0]](args[1], args[2])
		return
	}
	number := func(at int) int {
		if at < len(args) {
			if n, err := strconv.Atoi(args[at]); err == nil {
				return n
			}
		}
		return -1
	}
	// A value of less than 8 bytes has no last 8.
	count, least, most := number(1), number(2), number(3)
	switch {
	case count < 0:
		fail(2, usage)
	case len(args) == 3 && args[0] == "hex" && least >= 8:
		hexOf(count, least)
	case len(args) == 4 && args[0] == "tokens" && least >= 8 && most >= least:
		tokens(count, least, most)
	case len(args) == 3 && args[0] == "percent" && args[2] == "plain":
		percent(count, plain)
	case len(args) == 3 && args[0] == "percent" && args[2] == "letters":
		percent(count, letters)
	default:
		fail(2, usage)
	}
}
