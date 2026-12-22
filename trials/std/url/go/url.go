// `url` in Go, on `net/url` (choices 4042 to 4045). See ../sg/url.sg for what it prints.
package main

import (
	"bufio"
	"fmt"
	"net/url"
	"os"
	"strconv"
)

const usage = "usage: url parse FILE | resolve COUNT | build COUNT"
const page = "https://docs.example.com/guide/start/index.html?lang=en"

var links = [8]string{"install.html", "../api/list.html#items", "/search?q=x", "?lang=tr", "#top", "./../../a/b/../c", "images/logo.png", "https://cdn.example.com/x.js"}
var people = [8]string{"ada", "grace hopper", "a/b", "ayşe", "50%", "linus", "日本", "x?y#z"}
var states = [8]string{"open", "open&paid", "a=b", "café", "x+y", "sent", "100%", "a/b"}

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

func resolve(count int) {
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
func build(count int) {
	var m made
	for i := range count {
		m.add("https://shop.example.com/users/" + url.PathEscape(people[i%8]) + "/orders?page=" + strconv.Itoa(i%1000) +
			"&status=" + url.QueryEscape(states[i/8%8]))
	}
	m.print()
}

func main() {
	if len(os.Args) != 3 {
		fail(2, usage)
	}
	if os.Args[1] == "parse" {
		parse(os.Args[2])
		return
	}
	count, err := strconv.Atoi(os.Args[2])
	if err != nil || count < 0 {
		fail(2, usage)
	}
	switch os.Args[1] {
	case "resolve":
		resolve(count)
	case "build":
		build(count)
	default:
		fail(2, usage)
	}
}
