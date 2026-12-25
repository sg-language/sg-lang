// `decimal` in Go, on `shopspring/decimal` (choices 4042 to 4045, 4307), whose numbers have as many
// digits as they need, on `math/big`. See ../sg/decimal.sg for what it prints.
package main

import (
	"bufio"
	"fmt"
	"os"
	"strconv"

	"github.com/shopspring/decimal"
)

const usage = "usage: decimal parse FILE SIZE | add COUNT SIZE | invoice COUNT SIZE | divide COUNT SIZE | write COUNT SIZE\nSIZE is short or long, and mixed too for add and invoice"

type splitMix struct{ state uint64 }

func (s *splitMix) next() uint64 {
	s.state += 0x9E3779B97F4A7C15
	z := s.state
	z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9
	z = (z ^ (z >> 27)) * 0x94D049BB133111EB
	return z ^ (z >> 31)
}

func fail(code int, args ...any) {
	fmt.Fprintln(os.Stderr, args...)
	os.Exit(code)
}

// The prices, the short ones or the long.
func priceList(size string) []decimal.Decimal {
	random := splitMix{1}
	prices := make([]decimal.Decimal, 1024)
	for i := range prices {
		digits := int32(2)
		if size == "mixed" {
			digits = [3]int32{0, 2, 3}[i%3]
		}
		prices[i] = decimal.New(1+int64(random.next()%1000000), -digits)
		if size == "mixed" && random.next()%4 == 0 {
			prices[i] = prices[i].Neg()
		}
		if size == "long" {
			prices[i] = prices[i].Add(decimal.New(int64(random.next()%10000000000000000), -18))
			if random.next()%2 == 0 {
				prices[i] = prices[i].Neg()
			}
		}
	}
	return prices
}

func sized(long bool) string {
	if long {
		return "long"
	}
	return "short"
}

// The digits after the point `add` and `invoice` give their results with.
func kept(size string) int32 {
	return map[string]int32{"short": 2, "long": 18, "mixed": 3}[size]
}

// The digits after the point: those of the short numbers, or of the long.
func places(long bool, ofShort, ofLong int32) int32 {
	if long {
		return ofLong
	}
	return ofShort
}

func parse(path string, long bool) {
	file, err := os.Open(path)
	if err != nil {
		fail(1, "decimal:", err)
	}
	defer file.Close()
	lines := bufio.NewScanner(file)
	lines.Buffer(make([]byte, 65536), 1<<20)
	count, total := 0, decimal.Zero
	for lines.Scan() {
		count++
		amount, err := decimal.NewFromString(lines.Text())
		if err != nil {
			fail(1, "decimal: line", count, err)
		}
		total = total.Add(amount)
	}
	if err := lines.Err(); err != nil {
		fail(1, "decimal:", err)
	}
	fmt.Printf("amounts %d\ntotal %s\n", count, total.StringFixed(places(long, 4, 18)))
}

func add(count int64, size string) {
	prices := priceList(size)
	total := decimal.Zero
	for i := range count {
		total = total.Add(prices[i%1024])
	}
	fmt.Printf("amounts %d\ntotal %s\n", count, total.StringFixed(kept(size)))
}

func invoice(count int64, size string) {
	prices := priceList(size)
	kept := kept(size)
	rates := [3]decimal.Decimal{decimal.New(1, -2), decimal.New(10, -2), decimal.New(20, -2)}
	net, tax := decimal.Zero, decimal.Zero
	for i := range count {
		line := prices[i%1024].Mul(decimal.NewFromInt(1 + i%100))
		net = net.Add(line)
		tax = tax.Add(line.Mul(rates[i%3]).RoundBank(kept))
	}
	fmt.Printf("lines %d\nnet %s\ntax %s\ntotal %s\n", count, net.StringFixed(kept), tax.StringFixed(kept), net.Add(tax).StringFixed(kept))
}

func divide(count int64, long bool) {
	prices := priceList(sized(long))
	kept := places(long, 4, 8)
	total := decimal.Zero
	for i := range count {
		total = total.Add(prices[i%1024].Div(decimal.NewFromInt(1 + i%100)).RoundBank(kept))
	}
	fmt.Printf("amounts %d\ntotal %s\n", count, total.StringFixed(kept))
}

func write(count int64, long bool) {
	prices := priceList(sized(long))
	kept := places(long, 2, 18)
	bytes, sum := 0, 0
	for i := range int(count) {
		text := prices[i%1024].StringFixed(kept)
		bytes += len(text)
		sum += int(text[i%len(text)])
	}
	fmt.Printf("amounts %d\nbytes %d\nsum %d\n", count, bytes, sum)
}

func main() {
	mixed := len(os.Args) == 4 && os.Args[3] == "mixed" && (os.Args[1] == "add" || os.Args[1] == "invoice")
	if len(os.Args) != 4 || os.Args[3] != "short" && os.Args[3] != "long" && !mixed {
		fail(2, usage)
	}
	long := os.Args[3] == "long"
	if os.Args[1] == "parse" {
		parse(os.Args[2], long)
		return
	}
	size := os.Args[3]
	ways := map[string]func(int64){
		"add":     func(count int64) { add(count, size) },
		"invoice": func(count int64) { invoice(count, size) },
		"divide":  func(count int64) { divide(count, long) },
		"write":   func(count int64) { write(count, long) },
	}
	way, known := ways[os.Args[1]]
	count, err := strconv.ParseInt(os.Args[2], 10, 64)
	if !known || err != nil || count < 0 {
		fail(2, usage)
	}
	way(count)
}
