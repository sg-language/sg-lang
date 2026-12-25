// `uuid` in Go, on its own package `uuid` (choices 4042 to 4045, 4306). See ../sg/uuid.sg for what it
// prints.
package main

import (
	"encoding/binary"
	"fmt"
	"math/bits"
	"os"
	"slices"
	"strconv"
	"strings"
	"time"
	"uuid"
)

const usage = "usage: uuid v4|v7|write COUNT alone|batches | read COUNT good|mixed|late | sort COUNT v4|v7|owners"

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

// What is asked of the ids `v4` made.
type seen struct {
	ones  int64
	named bool
}

func (s *seen) look(id uuid.UUID) {
	s.ones += int64(bits.OnesCount64(binary.BigEndian.Uint64(id[:8])) + bits.OnesCount64(binary.BigEndian.Uint64(id[8:])))
	if id[6]>>4 != 4 || id[8]>>6 != 2 {
		s.named = false
	}
}

func v4(count int64, batches bool) {
	seen := seen{0, true}
	if batches {
		ids := make([]uuid.UUID, 0, 1000)
		for left := count; left > 0; left -= 1000 {
			ids = ids[:0]
			for range min(left, 1000) {
				ids = append(ids, uuid.NewV4())
			}
			for _, id := range ids {
				seen.look(id)
			}
		}
	} else {
		for range count {
			seen.look(uuid.NewV4())
		}
	}
	off := seen.ones - 63*count
	fmt.Printf("ids %d\nnamed %t\nbits near half %t\n", count, seen.named, off*off <= 36*61*count/2)
}

// What is asked of the ids `v7` made.
type timed struct {
	ones          int64
	named, inTime bool
	start         int64
}

func (t *timed) look(id uuid.UUID) {
	t.ones += int64(bits.OnesCount32(binary.BigEndian.Uint32(id[12:])))
	if id[6]>>4 != 7 || id[8]>>6 != 2 {
		t.named = false
	}
	if int64(binary.BigEndian.Uint64(id[:8])>>16) < t.start {
		t.inTime = false
	}
}

func v7(count int64, batches bool) {
	timed := timed{0, true, true, time.Now().UnixMilli()}
	if batches {
		ids := make([]uuid.UUID, 0, 1000)
		for left := count; left > 0; left -= 1000 {
			ids = ids[:0]
			for range min(left, 1000) {
				ids = append(ids, uuid.NewV7())
			}
			for _, id := range ids {
				timed.look(id)
			}
		}
	} else {
		for range count {
			timed.look(uuid.NewV7())
		}
	}
	off := timed.ones - 16*count
	fmt.Printf("ids %d\nnamed %t\nin time %t\nbits near half %t\n", count, timed.named, timed.inTime, off*off <= 36*8*count)
}

func write(count int64, batches bool) {
	random := splitMix{1}
	characters, sum := int64(0), int64(0)
	if batches {
		text := make([]byte, 0, 37000)
		for i := range count {
			if i%1000 == 0 {
				text = text[:0]
			}
			at := len(text)
			text, _ = drawn(&random).AppendText(text)
			text = append(text, ',')
			characters += int64(len(text) - at)
			sum += int64(text[at+int(i%37)])
		}
	} else {
		text := make([]byte, 0, 36)
		for i := range count {
			text, _ = drawn(&random).AppendText(text[:0])
			characters += int64(len(text))
			sum += int64(text[i%36])
		}
	}
	fmt.Printf("ids %d\ncharacters %d\nsum %d\n", count, characters, sum)
}

// The text of an id in capitals, one in four made into none, as ../sg/uuid.sg says.
func spoiled(random *splitMix, i int) string {
	text := strings.ToUpper(drawn(random).String())
	if i%4 != 3 {
		return text
	}
	switch i / 4 % 4 {
	case 0:
		at := int(random.next() % 36)
		return text[:at] + "G" + text[at+1:]
	case 1:
		return text[:35]
	case 2:
		return text + "0"
	default:
		return text[:13] + "_" + text[14:]
	}
}

// The text of an id in small letters or in capitals, by turns; in two of four the last character is no digit.
func late(random *splitMix, i int) string {
	text := drawn(random).String()
	if i%4 >= 2 {
		text = text[:35] + "g"
	}
	if i%2 == 1 {
		return strings.ToUpper(text)
	}
	return text
}

func read(count int64, form string) {
	random := splitMix{1}
	texts := make([]string, 1024)
	for i := range texts {
		switch form {
		case "mixed":
			texts[i] = spoiled(&random, i)
		case "late":
			texts[i] = late(&random, i)
		default:
			texts[i] = drawn(&random).String()
		}
	}
	refused, sum := 0, int64(0)
	for i := range count {
		id, err := uuid.Parse(texts[i%1024])
		if err != nil {
			refused++
		} else {
			sum += int64(id[i%16])
		}
	}
	fmt.Printf("ids %d\nrefused %d\nsum %d\n", count, refused, sum)
}

// The id number `i` of version 7 of several machines whose clocks are some milliseconds apart.
func later(random *splitMix, i int64) uuid.UUID {
	bits := random.next()
	at := 1798102800000 + uint64(i/4) + bits>>61
	var id uuid.UUID
	binary.BigEndian.PutUint64(id[:8], at<<16|0x7000|bits&0xFFF)
	binary.BigEndian.PutUint64(id[8:], random.next()&0x3FFF_FFFF_FFFF_FFFF|0x8000_0000_0000_0000)
	return id
}

func sort(count int64, form string) {
	random := splitMix{1}
	var owners []uuid.UUID
	if form == "owners" {
		owners = make([]uuid.UUID, 1000)
		for i := range owners {
			owners[i] = drawn(&random)
		}
	}
	ids := make([]uuid.UUID, count)
	for i := range ids {
		switch form {
		case "v7":
			ids[i] = later(&random, int64(i))
		case "owners":
			ids[i] = owners[random.next()%1000]
		default:
			ids[i] = drawn(&random)
		}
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
	if len(os.Args) == 4 {
		way, form := os.Args[1], os.Args[3]
		if count, err := strconv.ParseInt(os.Args[2], 10, 64); err == nil && count >= 0 {
			ways := map[string]func(int64, bool){"v4": v4, "v7": v7, "write": write}
			switch {
			case ways[way] != nil && (form == "alone" || form == "batches"):
				ways[way](count, form == "batches")
				return
			case way == "read" && (form == "good" || form == "mixed" || form == "late"):
				read(count, form)
				return
			case way == "sort" && (form == "v4" || form == "v7" || form == "owners"):
				sort(count, form)
				return
			}
		}
	}
	fmt.Fprintln(os.Stderr, usage)
	os.Exit(2)
}
