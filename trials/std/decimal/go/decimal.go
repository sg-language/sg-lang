// `decimal` in Go, on `shopspring/decimal` (choices 4042 to 4045), whose numbers have as many
// digits as they need, on `math/big`. See ../sg/decimal.sg for what it prints.
package main

import (
	"bufio"
	"fmt"
	"os"
	"strconv"

	"github.com/shopspring/decimal"
)

const usage = "usage: decimal parse FILE | add COUNT | invoice COUNT | divide COUNT | write COUNT"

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

func priceList() []decimal.Decimal {
	random := splitMix{1}
	prices := make([]decimal.Decimal, 1024)
	for i := range prices {
		prices[i] = decimal.New(1+int64(random.next()%1000000), -2)
	}
	return prices
}

func parse(path string) {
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
	fmt.Printf("amounts %d\ntotal %s\n", count, total.StringFixed(4))
}

func add(count int64) {
	prices := priceList()
	total := decimal.Zero
	for i := range count {
		total = total.Add(prices[i%1024])
	}
	fmt.Printf("amounts %d\ntotal %s\n", count, total.StringFixed(2))
}

func invoice(count int64) {
	prices := priceList()
	rates := [3]decimal.Decimal{decimal.New(1, -2), decimal.New(10, -2), decimal.New(20, -2)}
	net, tax := decimal.Zero, decimal.Zero
	for i := range count {
		line := prices[i%1024].Mul(decimal.NewFromInt(1 + i%100))
		net = net.Add(line)
		tax = tax.Add(line.Mul(rates[i%3]).RoundBank(2))
	}
	fmt.Printf("lines %d\nnet %s\ntax %s\ntotal %s\n", count, net.StringFixed(2), tax.StringFixed(2), net.Add(tax).StringFixed(2))
}

func divide(count int64) {
	prices := priceList()
	total := decimal.Zero
	for i := range count {
		total = total.Add(prices[i%1024].Div(decimal.NewFromInt(1 + i%100)).RoundBank(4))
	}
	fmt.Printf("amounts %d\ntotal %s\n", count, total.StringFixed(4))
}

func write(count int64) {
	prices := priceList()
	bytes, sum := 0, 0
	for i := range int(count) {
		text := prices[i%1024].StringFixed(2)
		bytes += len(text)
		sum += int(text[i%len(text)])
	}
	fmt.Printf("amounts %d\nbytes %d\nsum %d\n", count, bytes, sum)
}

func main() {
	if len(os.Args) != 3 {
		fail(2, usage)
	}
	if os.Args[1] == "parse" {
		parse(os.Args[2])
		return
	}
	ways := map[string]func(int64){"add": add, "invoice": invoice, "divide": divide, "write": write}
	way, known := ways[os.Args[1]]
	count, err := strconv.ParseInt(os.Args[2], 10, 64)
	if !known || err != nil || count < 0 {
		fail(2, usage)
	}
	way(count)
}
