// `uuid` in Go, on its own package `uuid` (choices 4042 to 4045). See ../sg/uuid.sg for what it
// prints.
package main

import (
	"encoding/binary"
	"fmt"
	"math/bits"
	"os"
	"slices"
	"strconv"
	"time"
	"uuid"
)

const usage = "usage: uuid v4 COUNT | v7 COUNT | write COUNT | read COUNT | sort COUNT"

type splitMix struct{ state uint64 }

func (s *splitMix) next() uint64 {
	s.state += 0x9E3779B97F4A7C15
	z := s.state
	z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9
	z = (z ^ (z >> 27)) * 0x94D049BB133111EB
	return z ^ (z >> 31)
}

func drawn(random *splitMix) uuid.UUID {
	var id uuid.UUID
	binary.BigEndian.PutUint64(id[:8], random.next())
	binary.BigEndian.PutUint64(id[8:], random.next())
	id[6] = id[6]&0x0F | 0x40
	id[8] = id[8]&0x3F | 0x80
	return id
}

func v4(count int64) {
	ones, named := int64(0), true
	for range count {
		id := uuid.NewV4()
		ones += int64(bits.OnesCount64(binary.BigEndian.Uint64(id[:8])) + bits.OnesCount64(binary.BigEndian.Uint64(id[8:])))
		if id[6]>>4 != 4 || id[8]>>6 != 2 {
			named = false
		}
	}
	off := ones - 63*count
	fmt.Printf("ids %d\nnamed %t\nbits near half %t\n", count, named, off*off <= 36*61*count/2)
}

func v7(count int64) {
	ones, named, inTime := int64(0), true, true
	start := time.Now().UnixMilli()
	for range count {
		id := uuid.NewV7()
		ones += int64(bits.OnesCount32(binary.BigEndian.Uint32(id[12:])))
		if id[6]>>4 != 7 || id[8]>>6 != 2 {
			named = false
		}
		if int64(binary.BigEndian.Uint64(id[:8])>>16) < start {
			inTime = false
		}
	}
	off := ones - 16*count
	fmt.Printf("ids %d\nnamed %t\nin time %t\nbits near half %t\n", count, named, inTime, off*off <= 36*8*count)
}

func write(count int64) {
	random := splitMix{1}
	text := make([]byte, 0, 36)
	characters, sum := int64(0), int64(0)
	for i := range count {
		text, _ = drawn(&random).AppendText(text[:0])
		characters += int64(len(text))
		sum += int64(text[i%36])
	}
	fmt.Printf("ids %d\ncharacters %d\nsum %d\n", count, characters, sum)
}

func read(count int64) {
	random := splitMix{1}
	texts := make([]string, 1024)
	for i := range texts {
		texts[i] = drawn(&random).String()
	}
	sum := int64(0)
	for i := range count {
		id, err := uuid.Parse(texts[i%1024])
		if err != nil {
			fmt.Fprintln(os.Stderr, "uuid:", err)
			os.Exit(1)
		}
		sum += int64(id[i%16])
	}
	fmt.Printf("ids %d\nsum %d\n", count, sum)
}

func sort(count int64) {
	random := splitMix{1}
	ids := make([]uuid.UUID, count)
	for i := range ids {
		ids[i] = drawn(&random)
	}
	slices.SortFunc(ids, uuid.UUID.Compare)
	fmt.Printf("ids %d\n", count)
	for tenth := range 10 {
		if at := len(ids) * tenth / 10; at < len(ids) {
			fmt.Println(ids[at])
		}
	}
}

func main() {
	ways := map[string]func(int64){"v4": v4, "v7": v7, "write": write, "read": read, "sort": sort}
	if len(os.Args) == 3 {
		way, known := ways[os.Args[1]]
		count, err := strconv.ParseInt(os.Args[2], 10, 64)
		if known && err == nil && count >= 0 {
			way(count)
			return
		}
	}
	fmt.Fprintln(os.Stderr, usage)
	os.Exit(2)
}
