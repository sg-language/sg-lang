// `json_typed` in Go, on `encoding/json` or, built with the tag `v2`, on `encoding/json/v2`
// (choices 4042 to 4045, 4047, 4302). See ../sg/json_typed.sg for what it prints.
package main

import (
	"bufio"
	"bytes"
	"fmt"
	"io"
	"os"
	"strconv"
)

const usage = "usage: json_typed read FILE | write FILE TIMES | lines FILE | part FILE | stream FILE | request ITEMS TIMES"

type address struct {
	Street string    `json:"street"`
	City   string    `json:"city"`
	Zip    string    `json:"zip"`
	Geo    []float64 `json:"geo"`
}

type event struct {
	At    int64  `json:"at"`
	Event string `json:"event"`
	Ok    bool   `json:"ok"`
}

type record struct {
	ID      int64    `json:"id"`
	Name    string   `json:"name"`
	Email   string   `json:"email"`
	Active  bool     `json:"active"`
	Score   float64  `json:"score"`
	Balance float64  `json:"balance"`
	Tags    []string `json:"tags"`
	Address address  `json:"address"`
	Note    *string  `json:"note"`
	History []event  `json:"history"`
}

type part struct {
	ID     int64   `json:"id"`
	Name   string  `json:"name"`
	Email  string  `json:"email"`
	Active bool    `json:"active"`
	Score  float64 `json:"score"`
	Note   *string `json:"note"`
}

type item struct {
	Sku      string  `json:"sku"`
	Name     string  `json:"name"`
	Quantity int64   `json:"quantity"`
	Price    int64   `json:"price"`
	Weight   float64 `json:"weight"`
}

type order struct {
	Customer string  `json:"customer"`
	Email    string  `json:"email"`
	Country  string  `json:"country"`
	Coupon   *string `json:"coupon"`
	Express  bool    `json:"express"`
	Items    []item  `json:"items"`
}

type replyLine struct {
	Sku       string  `json:"sku"`
	Name      string  `json:"name"`
	Image     string  `json:"image"`
	Quantity  int64   `json:"quantity"`
	Price     int64   `json:"price"`
	Total     int64   `json:"total"`
	Weight    float64 `json:"weight"`
	Available bool    `json:"available"`
}

type reply struct {
	ID       int64       `json:"id"`
	Status   string      `json:"status"`
	Customer string      `json:"customer"`
	Email    string      `json:"email"`
	Country  string      `json:"country"`
	Coupon   *string     `json:"coupon"`
	Lines    []replyLine `json:"lines"`
	Total    int64       `json:"total"`
	Tax      int64       `json:"tax"`
	Shipping int64       `json:"shipping"`
}

func fail(code int, args ...any) {
	fmt.Fprintln(os.Stderr, args...)
	os.Exit(code)
}

func one(b bool) int64 {
	if b {
		return 1
	}
	return 0
}

type counts struct {
	records, bytes, tags, events int
	whole                        int64
	sum                          float64
}

func (c *counts) add(r *record) {
	c.records++
	c.bytes += len(r.Name) + len(r.Email) + len(r.Address.Street) + len(r.Address.City) + len(r.Address.Zip)
	if r.Note != nil {
		c.bytes += len(*r.Note)
	}
	c.tags += len(r.Tags)
	for _, tag := range r.Tags {
		c.bytes += len(tag)
	}
	c.events += len(r.History)
	for i := range r.History {
		e := &r.History[i]
		c.bytes += len(e.Event)
		c.whole += e.At%1000 + one(e.Ok)
	}
	c.whole += r.ID + one(r.Active)
	c.sum += r.Score + r.Balance
	for _, g := range r.Address.Geo {
		c.sum += g
	}
}

func (c *counts) print() {
	fmt.Printf("records %d\nbytes %d\ntags %d\nevents %d\nwhole %d\nsum %.3f\n", c.records, c.bytes, c.tags, c.events, c.whole, c.sum)
}

func recordsOf(path string) ([]record, error) {
	text, err := os.ReadFile(path)
	if err != nil {
		return nil, err
	}
	var records []record
	return records, unmarshal(text, &records)
}

func read(path string) error {
	records, err := recordsOf(path)
	if err != nil {
		return err
	}
	var c counts
	for i := range records {
		c.add(&records[i])
	}
	c.print()
	return nil
}

func write(path string, times int) error {
	records, err := recordsOf(path)
	if err != nil {
		return err
	}
	written, sum := 0, 0
	for range times {
		var buffer bytes.Buffer
		if err := marshal(&buffer, records); err != nil {
			return err
		}
		text := buffer.Bytes()
		written += len(text)
		for at := 0; at < len(text); at += 64 {
			sum += int(text[at])
		}
	}
	fmt.Printf("bytes %d\nsum %d\n", written, sum)
	return nil
}

// Each line of `path`, without its end.
func eachLine(path string, f func(line []byte) error) error {
	file, err := os.Open(path)
	if err != nil {
		return err
	}
	defer file.Close()
	lines := bufio.NewScanner(file)
	lines.Buffer(make([]byte, 65536), 1<<20)
	for lines.Scan() {
		if err := f(lines.Bytes()); err != nil {
			return err
		}
	}
	return lines.Err()
}

func lines(path string) error {
	var c counts
	err := eachLine(path, func(line []byte) error {
		var r record
		if err := unmarshal(line, &r); err != nil {
			return err
		}
		c.add(&r)
		return nil
	})
	if err == nil {
		c.print()
	}
	return err
}

func partOf(path string) error {
	var c counts
	err := eachLine(path, func(line []byte) error {
		var p part
		if err := unmarshal(line, &p); err != nil {
			return err
		}
		c.records++
		c.bytes += len(p.Name) + len(p.Email)
		if p.Note != nil {
			c.bytes += len(*p.Note)
		}
		c.whole += p.ID + one(p.Active)
		c.sum += p.Score
		return nil
	})
	if err == nil {
		c.print()
	}
	return err
}

func stream(path string) error {
	file, err := os.Open(path)
	if err != nil {
		return err
	}
	defer file.Close()
	next := values(file)
	var c counts
	for {
		var r record
		err := next(&r)
		if err == io.EOF {
			break
		}
		if err != nil {
			return err
		}
		c.add(&r)
	}
	c.print()
	return nil
}

// SplitMix64 over a place, so that the numbers are the same in every language.
func mixed(place uint64) uint64 {
	z := place + 0x9E3779B97F4A7C15
	z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9
	z = (z ^ (z >> 27)) * 0x94D049BB133111EB
	return z ^ (z >> 31)
}

const orderCount = 64

// The text of order `b`, as a browser sends it.
func orderText(b, items uint64) []byte {
	customers := []string{"ada", "grace", "linus", "ken", "barbara", "dennis", "margaret", "alan"}
	products := []string{"linen shirt", "cam bardak", "Kaffeemühle", `13\" screen`, "notebook", "日本茶", "desk lamp", "wool socks"}
	countries := []string{"TR", "DE", "JP", "US"}
	draw := mixed(b)
	customer := customers[draw%8]
	coupon := "null"
	if b%2 != 0 {
		coupon = fmt.Sprintf(`"SAVE%d"`, (draw>>16)%50)
	}
	var text bytes.Buffer
	fmt.Fprintf(&text, `{"customer":"%s %d","email":"%s%d@example.com","country":"%s","coupon":%s,"express":%t,"items":[`,
		customer, draw>>54, customer, draw>>54, countries[(draw>>8)%4], coupon, b%3 == 0)
	for k := range items {
		d := mixed(1000 + b*items + k)
		if k > 0 {
			text.WriteByte(',')
		}
		fmt.Fprintf(&text, `{"sku":"SKU-%d","name":"%s","quantity":%d,"price":%d,"weight":%d.%d}`,
			d%100000, products[(d>>20)%8], 1+(d>>30)%9, 100+(d>>35)%99900, (d>>54)%30, 1+(d>>60)%9)
	}
	text.WriteString("]}")
	return text.Bytes()
}

func answered(o *order, id int64) *reply {
	r := &reply{ID: id, Status: "accepted", Customer: o.Customer, Email: o.Email, Country: o.Country, Coupon: o.Coupon, Shipping: 500}
	if o.Express {
		r.Shipping = 1500
	}
	for i := range o.Items {
		it := &o.Items[i]
		total := it.Quantity * it.Price
		r.Total += total
		r.Lines = append(r.Lines, replyLine{
			Sku: it.Sku, Name: it.Name, Image: "https://cdn.example.com/products/" + it.Sku + ".jpg", Quantity: it.Quantity,
			Price: it.Price, Total: total, Weight: it.Weight, Available: it.Quantity < 9,
		})
	}
	r.Tax = r.Total / 5
	return r
}

func request(items, times int) error {
	var orders [][]byte
	for b := range orderCount {
		orders = append(orders, orderText(uint64(b), uint64(items)))
	}
	written, sum, totals := 0, 0, int64(0)
	for t := range times {
		var o order
		if err := unmarshal(orders[t%orderCount], &o); err != nil {
			return err
		}
		r := answered(&o, int64(t))
		totals += r.Total
		var buffer bytes.Buffer
		if err := marshal(&buffer, r); err != nil {
			return err
		}
		text := buffer.Bytes()
		written += len(text)
		sum += int(text[t%len(text)])
	}
	fmt.Printf("answers %d\nbytes %d\nsum %d\ntotals %d\n", times, written, sum, totals)
	return nil
}

func main() {
	args := os.Args[1:]
	var err error
	switch {
	case len(args) == 3 && args[0] == "write":
		times, wrong := strconv.Atoi(args[2])
		if wrong != nil || times < 0 {
			fail(2, usage)
		}
		err = write(args[1], times)
	case len(args) == 3 && args[0] == "request":
		items, wrong := strconv.Atoi(args[1])
		times, wrongToo := strconv.Atoi(args[2])
		if wrong != nil || wrongToo != nil || items < 1 || times < 0 {
			fail(2, usage)
		}
		err = request(items, times)
	case len(args) == 2 && args[0] == "read":
		err = read(args[1])
	case len(args) == 2 && args[0] == "lines":
		err = lines(args[1])
	case len(args) == 2 && args[0] == "part":
		err = partOf(args[1])
	case len(args) == 2 && args[0] == "stream":
		err = stream(args[1])
	default:
		fail(2, usage)
	}
	if err != nil {
		fail(1, "json_typed:", args[1], err)
	}
}
