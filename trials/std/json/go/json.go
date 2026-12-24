// `json` in Go, on `encoding/json` or, built with the tag `v2`, on `encoding/json/v2` (choice 4302). See
// ../sg/json.sg for the ways of using it and what it prints.
//
// A document nobody knows beforehand is read into an `any`, as Go's people do: an object is a map, which has no
// order, and every number a `float64`. The inputs hold no number with a fraction that is whole and none past 2^53, so
// that which of them are whole can be told from the value.
package main

import (
	"bufio"
	"fmt"
	"math"
	"os"
	"strconv"
	"strings"
)

type counts struct {
	values, nulls, bools, integers, numbers, strings, arrays, objects int
	stringBytes, nameBytes                                            int
	integerSum                                                        int64
	numberBits                                                        uint64
}

func (c *counts) walk(value any) {
	c.values++
	switch v := value.(type) {
	case nil:
		c.nulls++
	case bool:
		c.bools++
	case float64:
		if v == math.Trunc(v) {
			c.integers++
			c.integerSum += int64(v)
		} else {
			c.numbers++
			c.numberBits += math.Float64bits(v)
		}
	case string:
		c.strings++
		c.stringBytes += len(v)
	case []any:
		c.arrays++
		for _, item := range v {
			c.walk(item)
		}
	case map[string]any:
		c.objects++
		for name, member := range v {
			c.nameBytes += len(name)
			c.walk(member)
		}
	}
}

func (c *counts) show() {
	fmt.Printf("values %d\nnull %d\nbool %d\ninteger %d\nnumber %d\nstring %d\narray %d\nobject %d\n",
		c.values, c.nulls, c.bools, c.integers, c.numbers, c.strings, c.arrays, c.objects)
	fmt.Printf("string bytes %d\nname bytes %d\ninteger sum %d\nnumber bits %d\n",
		c.stringBytes, c.nameBytes, c.integerSum, c.numberBits)
}

func fail(code int, args ...any) {
	fmt.Fprintln(os.Stderr, args...)
	os.Exit(code)
}

func usage() { fail(2, "usage: json sum|copy|lines FILE | get MEMBERS TIMES") }

func lines(path string) error {
	file, err := os.Open(path)
	if err != nil {
		return err
	}
	defer file.Close()
	reader := bufio.NewScanner(file)
	reader.Buffer(make([]byte, 65536), 1<<20)
	var c counts
	documents := 0
	for reader.Scan() {
		documents++
		var document any
		if err := unmarshal(reader.Bytes(), &document); err != nil {
			return fmt.Errorf("line %d: %w", documents, err)
		}
		c.walk(document)
	}
	if err := reader.Err(); err != nil {
		return err
	}
	fmt.Printf("documents %d\n", documents)
	c.show()
	return nil
}

func whole(path string, copied bool) error {
	text, err := os.ReadFile(path)
	if err != nil {
		return err
	}
	var document any
	if err := unmarshal(text, &document); err != nil {
		return err
	}
	if copied {
		out := bufio.NewWriterSize(os.Stdout, 65536)
		if err := marshal(out, document); err != nil {
			return err
		}
		return out.Flush()
	}
	var c counts
	c.walk(document)
	c.show()
	return nil
}

// SplitMix64 over a place, so that the numbers are the same in every language.
func mixed(place uint64) uint64 {
	z := place + 0x9E3779B97F4A7C15
	z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9
	z = (z ^ (z >> 27)) * 0x94D049BB133111EB
	return z ^ (z >> 31)
}

const objectCount = 1000

func get(members, times int) error {
	words := []string{"id", "email", "status", "created", "quantity", "price", "country", "comment"}
	var names []string
	for i := range members + members/4 {
		names = append(names, words[i%8]+strconv.Itoa(i))
	}
	var text strings.Builder
	text.WriteByte('[')
	for j := range objectCount {
		if j > 0 {
			text.WriteByte(',')
		}
		text.WriteByte('{')
		for i := range members {
			if i > 0 {
				text.WriteByte(',')
			}
			fmt.Fprintf(&text, "%q:%d", names[i], j*members+i)
		}
		text.WriteByte('}')
	}
	text.WriteByte(']')
	var document any
	if err := unmarshal([]byte(text.String()), &document); err != nil {
		return err
	}
	objects := document.([]any)
	found, missing, sum := 0, 0, int64(0)
	for t := range times {
		draw := mixed(uint64(t))
		object := objects[(draw>>32)%objectCount].(map[string]any)
		if value, ok := object[names[(draw&0xFFFFFFFF)%uint64(len(names))]].(float64); ok {
			found++
			sum += int64(value)
		} else {
			missing++
		}
	}
	fmt.Printf("found %d\nmissing %d\nsum %d\n", found, missing, sum)
	return nil
}

func main() {
	args := os.Args[1:]
	var err error
	switch {
	case len(args) == 3 && args[0] == "get":
		members, wrong := strconv.Atoi(args[1])
		times, wrongToo := strconv.Atoi(args[2])
		if wrong != nil || wrongToo != nil || members < 1 || times < 0 {
			usage()
		}
		err = get(members, times)
	case len(args) == 2 && args[0] == "sum":
		err = whole(args[1], false)
	case len(args) == 2 && args[0] == "copy":
		err = whole(args[1], true)
	case len(args) == 2 && args[0] == "lines":
		err = lines(args[1])
	default:
		usage()
	}
	if err != nil {
		fail(1, "json:", args[1], err)
	}
}
