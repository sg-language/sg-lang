// `url` in Go, on `net/url` (choices 4042 to 4045, 4306). See ../sg/url.sg for what it prints.
package main

import (
	"bufio"
	"fmt"
	"net/url"
	"os"
	"strconv"
)

const usage = "usage: url parse FILE | resolve COUNT near|far | build COUNT plain|letters|long"
const page = "https://docs.example.com/guide/start/index.html?lang=en"
const deepPage = "https://www.example.org/docs/2026/guides/setup/linux/server/index.html?lang=en&v=12#install"

var near = [8]string{"install.html", "../api/list.html#items", "/search?q=x", "?lang=tr", "#top", "./../../a/b/../c", "images/logo.png", "https://cdn.example.com/x.js"}
var far = [8]string{"../../../../images/a.png", "../../..", "../../../../../../../../top.html", "https://www.example.com/a/b/c.html?x=1", "http://cdn.example.net:8080/lib.js", "./././changes.html", "one/two/three/../../four.html", "../././../x/../y/?q=1#z"}
var people = [8]string{"ada", "grace hopper", "a/b", "ayşe", "50%", "linus", "日本", "x?y#z"}
var states = [8]string{"open", "open&paid", "a=b", "café", "x+y", "sent", "100%", "a/b"}
var farPeople = [8]string{"Ayşe Yılmaz", "Łukasz Żółć", "Дмитрий", "山田太郎", "김민준", "Χρήστος", "Søren Ærø", "渋谷区神南一丁目"}
var farStates = [8]string{"açık", "отправлен", "発送済み", "완료", "εξέλιξη", "übermäßig", "zrušeno", "çözüldü"}
var titles = [8]string{"Quarterly report 2026 - final version reviewed by the board.pdf", "Minutes of the meeting on the new warehouse in Rotterdam - part 2.docx", "How to move a database of two terabytes without stopping the shop", "Invoice 2026-004417 for Hansen and Sons Shipping - corrected copy.pdf", "Photos of the autumn exhibition 0001 to 0480 - selected by Marta.zip", "Answers to the questions of the auditors about the travel costs of 2025.xlsx", "A long walk along the coast from Whitby to Scarborough in three days", "Release notes of version 14.2.1 with everything that changed since 14.1.0.md"}
var returns = [8]string{"https://shop.example.com/cart?item=48213&from=mail#delivery", "https://www.example.org/account/orders/2026/11/A-99120?tab=invoices&print=1", "https://shop.example.com/search?q=winter-boots&size=42&color=brown&page=3", "https://help.example.com/articles/1182/return-a-parcel?lang=en#step-4", "https://www.example.org/calendar/2026/12/25?view=week&zone=Europe/Istanbul", "https://shop.example.com/lists/holiday/shared?token=b1946ac92492d2347c6235b4d2611184", "https://news.example.net/2026/12/the-year-in-numbers.html?ref=front&position=2", "https://shop.example.com/checkout/payment?step=2&method=card&retry=1"}

func fail(code int, args ...any) {
	fmt.Fprintln(os.Stderr, args...)
	os.Exit(code)
}

// The port written, or the scheme's own.
func port(u *url.URL) int {
	if text := u.Port(); text != "" {
		number, _ := strconv.Atoi(text)
		return number
	}
	if u.Scheme == "https" {
		return 443
	}
	return 80
}

func parse(path string) {
	file, err := os.Open(path)
	if err != nil {
		fail(1, "url:", err)
	}
	defer file.Close()
	lines := bufio.NewScanner(file)
	lines.Buffer(make([]byte, 65536), 1<<20)
	count, hosts, ports, paths, queries, fragments := 0, 0, 0, 0, 0, 0
	for lines.Scan() {
		count++
		u, err := url.Parse(lines.Text())
		if err != nil {
			fail(1, "url: line", count, err)
		}
		hosts += len(u.Hostname())
		ports += port(u)
		paths += len(u.EscapedPath())
		queries += len(u.RawQuery)
		fragments += len(u.EscapedFragment())
	}
	if err := lines.Err(); err != nil {
		fail(1, "url:", err)
	}
	fmt.Printf("addresses %d\nhosts %d\nports %d\npaths %d\nqueries %d\nfragments %d\n", count, hosts, ports, paths, queries, fragments)
}

type made struct{ count, bytes, sum int }

func (m *made) add(text string) {
	m.sum += int(text[m.count%len(text)])
	m.bytes += len(text)
	m.count++
}

func (m *made) print() {
	fmt.Printf("addresses %d\nbytes %d\nsum %d\n", m.count, m.bytes, m.sum)
}

func resolve(count int, page string, links [8]string) {
	base, err := url.Parse(page)
	if err != nil {
		fail(1, "url:", err)
	}
	var m made
	for i := range count {
		u, err := base.Parse(links[i%8])
		if err != nil {
			fail(1, "url:", err)
		}
		m.add(u.String())
	}
	m.print()
}

// The text of each address, put together as Go's programs do, with its values escaped.
func build(count int, people, states [8]string) {
	var m made
	for i := range count {
		m.add("https://shop.example.com/users/" + url.PathEscape(people[i%8]) + "/orders?page=" + strconv.Itoa(i%1000) +
			"&status=" + url.QueryEscape(states[i/8%8]))
	}
	m.print()
}

func main() {
	args := os.Args[1:]
	if len(args) == 2 && args[0] == "parse" {
		parse(args[1])
		return
	}
	count := -1
	if len(args) == 3 {
		if n, err := strconv.Atoi(args[1]); err == nil {
			count = n
		}
	}
	switch {
	case count < 0:
		fail(2, usage)
	case args[0] == "resolve" && args[2] == "near":
		resolve(count, page, near)
	case args[0] == "resolve" && args[2] == "far":
		resolve(count, deepPage, far)
	case args[0] == "build" && args[2] == "plain":
		build(count, people, states)
	case args[0] == "build" && args[2] == "letters":
		build(count, farPeople, farStates)
	case args[0] == "build" && args[2] == "long":
		build(count, titles, returns)
	default:
		fail(2, usage)
	}
}
