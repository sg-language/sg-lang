// The attack on a server of `depot` (choices 3446, 3456-3458): what a careful client never sends,
// on raw sockets, against the server of each language as it comes out of the box. Each limit at its
// edge and one byte past it; requests that would be smuggled past a proxy, each with a plain one
// behind it; clients that send a head or a body a byte at a time, that say nothing, that do not
// read; a thousand requests pipelined; connections reset in a head, in a body and in an answer;
// and more connections at once than the server keeps. Between the parts a plain request must be
// answered, and at the end the server holds no more descriptors than it did before the attack.
//
//	attack PORT [--pid PID] [--brief] [--expect sg] [--only NAME,...]
//
// A line for each case, its fields split by tabs: its name, what the server did, and with
// `--expect sg` what SG's server does by its documents, and `ok` or `wrong`. Then `stood true`, or
// `stood false` and why. `--brief` is for a server given the short limits of `server --brief`
// (2 s for a head and for the wait for a request, 1 s of grace before a rate, an answer taken in
// at 1 MB a second, 64 connections);
// without it, SG's are the ones it has by default. `--pid` lets the attack count the server's
// descriptors, on Linux and macOS. It ends with 0 when the server stood and did what was expected,
// 1 otherwise.
package main

import (
	"bufio"
	"bytes"
	"errors"
	"fmt"
	"io"
	"net"
	"net/http"
	"os"
	"os/exec"
	"runtime"
	"sort"
	"strconv"
	"strings"
	"sync"
	"syscall"
	"time"
)

var (
	address string
	brief   bool
	expect  bool
	pid     int
	only    []string
)

// The limits of SG's server, as `--brief` or its defaults give them.
type limits struct {
	head, idle, bodyGrace time.Duration
	connections           int
	// How long the slow clients are kept at it.
	held time.Duration
	// How many connections the flood opens.
	flood int
}

var limit limits

func main() {
	args := os.Args[1:]
	if len(args) < 1 {
		usage()
	}
	address = "127.0.0.1:" + args[0]
	for i := 1; i < len(args); i++ {
		switch args[i] {
		case "--brief":
			brief = true
		case "--expect":
			i++
			if i == len(args) || args[i] != "sg" {
				usage()
			}
			expect = true
		case "--pid":
			i++
			if i == len(args) {
				usage()
			}
			n, err := strconv.Atoi(args[i])
			if err != nil {
				usage()
			}
			pid = n
		case "--only":
			i++
			if i == len(args) {
				usage()
			}
			only = strings.Split(args[i], ",")
		default:
			usage()
		}
	}
	if brief {
		limit = limits{head: 2 * time.Second, idle: 2 * time.Second, bodyGrace: time.Second, connections: 64, held: 8 * time.Second, flood: 200}
	} else {
		limit = limits{head: 30 * time.Second, idle: 130 * time.Second, bodyGrace: 5 * time.Second, connections: 0, held: 140 * time.Second, flood: 1000}
	}
	if !attack() {
		os.Exit(1)
	}
}

func usage() {
	fmt.Fprintln(os.Stderr, "usage: attack PORT [--pid PID] [--brief] [--expect sg] [--only NAME,...]")
	os.Exit(2)
}

// ---- the cases

// A case: its name, what SG's server does by its documents, and how it is run. A want of the form
// `<end> at A-B s` holds a time too; `match` holds what is not a plain equality.
type attackCase struct {
	name  string
	want  string
	run   func() string
	match func(got, want string) bool
}

type report struct {
	mu     sync.Mutex
	wrong  int
	failed []string
}

var out report

func (r *report) line(c attackCase, got string) {
	r.mu.Lock()
	defer r.mu.Unlock()
	if !expect {
		fmt.Printf("%s\t%s\n", c.name, got)
		return
	}
	ok := got == c.want
	if c.match != nil {
		ok = c.match(got, c.want)
	} else if strings.Contains(c.want, " at ") {
		ok = timed(got, c.want)
	}
	verdict := "ok"
	if !ok {
		verdict = "wrong"
		r.wrong++
	}
	fmt.Printf("%s\t%s\t%s\t%s\n", c.name, got, c.want, verdict)
}

func (r *report) fail(why string) {
	r.mu.Lock()
	defer r.mu.Unlock()
	r.failed = append(r.failed, why)
}

func selected(name string) bool {
	if only == nil {
		return true
	}
	for _, o := range only {
		if strings.HasPrefix(name, o) {
			return true
		}
	}
	return false
}

func attack() bool {
	if !plain("the start") {
		fmt.Println("stood\tfalse\tno answer to a plain request before the attack")
		return false
	}
	warm()
	base := descriptors()
	parts := []struct {
		name  string
		cases []attackCase
		// How many of its cases run at once.
		width int
	}{
		{"the edges", edges(), 16},
		{"the smuggled", smuggled(), 16},
		{"the slow", slow(), 1000},
		{"the pipelined", []attackCase{pipelined()}, 1},
		{"the resets", resets(), 1},
		{"the flood", []attackCase{flood()}, 1},
	}
	for _, part := range parts {
		var cases []attackCase
		for _, c := range part.cases {
			if selected(c.name) {
				cases = append(cases, c)
			}
		}
		if len(cases) == 0 {
			continue
		}
		got := make([]string, len(cases))
		room := make(chan struct{}, part.width)
		var wg sync.WaitGroup
		for i, c := range cases {
			wg.Add(1)
			room <- struct{}{}
			go func() {
				defer wg.Done()
				got[i] = c.run()
				<-room
			}()
		}
		wg.Wait()
		for i, c := range cases {
			out.line(c, got[i])
		}
		if !alive() {
			out.fail("the server ended in " + part.name)
			break
		}
		plain(part.name)
	}
	if base >= 0 {
		// Connections closed by the attack may linger at the server a while (SG's 2 s at most).
		end := time.Now().Add(30 * time.Second)
		now := descriptors()
		for now > base && time.Now().Before(end) {
			time.Sleep(200 * time.Millisecond)
			now = descriptors()
		}
		if now > base {
			out.fail(fmt.Sprintf("the server holds %d descriptors, %d before the attack", now, base))
		} else {
			fmt.Printf("descriptors\t%d, %d before\n", now, base)
		}
	}
	if len(out.failed) > 0 {
		fmt.Printf("stood\tfalse\t%s\n", strings.Join(out.failed, "; "))
		return false
	}
	fmt.Println("stood\ttrue")
	return out.wrong == 0
}

// A request the server must answer, on a connection of its own, within 5 s.
func plain(after string) bool {
	c, err := dial()
	if err == nil {
		defer c.Close()
		c.SetDeadline(time.Now().Add(5 * time.Second))
		if _, err = c.Write([]byte("GET /stats HTTP/1.1\r\nHost: depot\r\n\r\n")); err == nil {
			var resp *http.Response
			if resp, err = http.ReadResponse(bufio.NewReader(c), nil); err == nil {
				io.Copy(io.Discard, resp.Body)
				resp.Body.Close()
				if resp.StatusCode == 200 {
					return true
				}
				err = fmt.Errorf("status %d", resp.StatusCode)
			}
		}
	}
	out.fail(fmt.Sprintf("no answer to a plain request after %s: %v", after, err))
	return false
}

// The server's paths, each asked once, so that what it opens the first time is open before its
// descriptors are counted.
func warm() {
	for _, r := range [][]byte{
		request("PUT", "/items/atk-warm", nil, []byte(`{"name":"warm","count":1,"tags":[]}`)),
		request("PUT", "/blobs/atk-warm", nil, []byte("warm")),
		request("GET", "/blobs/atk-warm", nil, nil),
		request("GET", "/gen?bytes=100000&seed=1", nil, nil),
		request("POST", "/form", []string{"Content-Type: application/x-www-form-urlencoded"}, []byte("a=b")),
	} {
		exchange(r, 500*time.Millisecond)
	}
}

// ---- the edges: each limit and one byte past it

func edges() []attackCase {
	var cases []attackCase
	add := func(name, want string, send []byte) {
		cases = append(cases, attackCase{name: name, want: want, run: func() string { return exchange(send, time.Second).String() }})
	}
	// The request line, its line feed counted, and the head.
	for _, n := range []int{8192, 8193} {
		target := "/stats?p=" + strings.Repeat("a", n-len("GET /stats?p= HTTP/1.1\r\n"))
		add(fmt.Sprintf("line of %d", n), map[int]string{8192: "200 open", 8193: "414 closed"}[n], []byte("GET "+target+" HTTP/1.1\r\nHost: depot\r\n\r\n"))
	}
	for _, n := range []int{32768, 32769} {
		head := "GET /stats HTTP/1.1\r\nHost: depot\r\nX-Pad: "
		head += strings.Repeat("a", n-len(head)-2) + "\r\n"
		add(fmt.Sprintf("head of %d", n), map[int]string{32768: "200 open", 32769: "431 closed"}[n], []byte(head+"\r\n"))
	}
	for _, n := range []int{100, 101} {
		var headers []string
		for i := 1; i < n; i++ {
			headers = append(headers, fmt.Sprintf("X-H%d: v", i))
		}
		add(fmt.Sprintf("%d headers", n), map[int]string{100: "200 open", 101: "431 closed"}[n], request("GET", "/stats", headers, nil))
	}
	// The bodies of each kind, at their limits: with a length and in chunks.
	for _, n := range []int{65536, 65537} {
		want := map[int]string{65536: "201 open", 65537: "413 closed"}[n]
		add(fmt.Sprintf("an item of %d", n), want, request("PUT", fmt.Sprintf("/items/atk-l%d", n), nil, item(n)))
		add(fmt.Sprintf("an item of %d in chunks", n), want, chunked("PUT", fmt.Sprintf("/items/atk-c%d", n), nil, item(n)))
	}
	formType := []string{"Content-Type: application/x-www-form-urlencoded"}
	for _, n := range []int{1048576, 1048577} {
		add(fmt.Sprintf("a form of %d", n), map[int]string{1048576: "200 open", 1048577: "413 closed"}[n], request("POST", "/form", formType, []byte("a="+strings.Repeat("b", n-2))))
	}
	for _, n := range []int{1024, 1025} {
		form := strings.TrimSuffix(strings.Repeat("a=b&", n), "&")
		add(fmt.Sprintf("a form of %d values", n), map[int]string{1024: "200 open", 1025: "413 closed"}[n], request("POST", "/form", formType, []byte(form)))
	}
	for _, n := range []int{2048, 2049} {
		add(fmt.Sprintf("a form's name of %d", n), map[int]string{2048: "200 open", 2049: "413 closed"}[n], request("POST", "/form", formType, []byte(strings.Repeat("n", n)+"=v")))
	}
	for _, n := range []int{1024, 1025} {
		parts := make([]part, n)
		for i := range parts {
			parts[i] = part{headers: `Content-Disposition: form-data; name="f"`, body: "v"}
		}
		add(fmt.Sprintf("%d parts", n), map[int]string{1024: "200 open", 1025: "413 closed"}[n], multipart("b0und", parts))
	}
	for _, n := range []int{70, 71} {
		add(fmt.Sprintf("a boundary of %d", n), map[int]string{70: "200 open", 71: "400 closed"}[n], multipart(strings.Repeat("b", n), []part{{headers: `Content-Disposition: form-data; name="f"`, body: "v"}}))
	}
	for _, n := range []int{16, 17} {
		headers := `Content-Disposition: form-data; name="f"`
		for i := 1; i < n; i++ {
			headers += fmt.Sprintf("\r\nX-P%d: v", i)
		}
		add(fmt.Sprintf("a part of %d headers", n), map[int]string{16: "200 open", 17: "413 closed"}[n], multipart("b0und", []part{{headers: headers, body: "v"}}))
	}
	for _, n := range []int{4194304, 4194305} {
		add(fmt.Sprintf("a field of %d", n), map[int]string{4194304: "200 open", 4194305: "413 closed"}[n], multipart("b0und", []part{{headers: `Content-Disposition: form-data; name="f"`, body: strings.Repeat("v", n)}}))
	}
	add("a blob past 1 GB", "413 closed", []byte("PUT /blobs/atk-big HTTP/1.1\r\nHost: depot\r\nContent-Length: 1073741825\r\n\r\n"))
	if !brief {
		cases = append(cases, attackCase{name: "a blob of 1 GB", want: "201 open", run: func() string {
			return exchangeStream("PUT /blobs/atk-whole HTTP/1.1\r\nHost: depot\r\nContent-Length: 1073741824\r\n\r\n", 1073741824, time.Second).String()
		}})
	}
	// What the depot holds to: an id, a number and the generator's bytes.
	add("an id of 64", "404 open", request("GET", "/items/"+strings.Repeat("i", 64), nil, nil))
	add("an id of 65", "400 open", request("GET", "/items/"+strings.Repeat("i", 65), nil, nil))
	add("a number of 18 digits", "200 open", request("GET", "/items?size=000000000000000020", nil, nil))
	add("a number of 19 digits", "400 open", request("GET", "/items?size=0000000000000000020", nil, nil))
	add("bytes past 1 GB", "400 open", request("GET", "/gen?bytes=1073741825&seed=1", nil, nil))
	add("a wait past 60 s", "400 open", request("GET", "/slow?ms=60001", nil, nil))
	add("expect 100 of a body too long", "413 closed", []byte("PUT /items/atk-e HTTP/1.1\r\nHost: depot\r\nContent-Length: 65537\r\nExpect: 100-continue\r\n\r\n"))
	return cases
}

// An item as JSON of exactly n bytes.
func item(n int) []byte {
	front, back := `{"name":"edge","count":1,"tags":[],"pad":"`, `"}`
	return []byte(front + strings.Repeat("p", n-len(front)-len(back)) + back)
}

type part struct {
	headers, body string
}

func multipart(boundary string, parts []part) []byte {
	var b bytes.Buffer
	for _, p := range parts {
		fmt.Fprintf(&b, "--%s\r\n%s\r\n\r\n%s\r\n", boundary, p.headers, p.body)
	}
	fmt.Fprintf(&b, "--%s--\r\n", boundary)
	return request("POST", "/upload", []string{"Content-Type: multipart/form-data; boundary=" + boundary}, b.Bytes())
}

// ---- the smuggled: requests a proxy and the server behind it may read two ways, each with a
// plain request behind it, which a server that took the first as whole answers too

const behind = "GET /stats HTTP/1.1\r\nHost: depot\r\n\r\n"

func smuggled() []attackCase {
	var cases []attackCase
	add := func(name, want, head string) {
		cases = append(cases, attackCase{name: name, want: want, run: func() string { return exchange([]byte(head+behind), time.Second).String() }})
	}
	form := "POST /form HTTP/1.1\r\nHost: depot\r\nContent-Type: application/x-www-form-urlencoded\r\n"
	add("a length and chunks", "400 closed", form+"Content-Length: 3\r\nTransfer-Encoding: chunked\r\n\r\n3\r\na=b\r\n0\r\n\r\n")
	add("chunks and a length", "400 closed", form+"Transfer-Encoding: chunked\r\nContent-Length: 3\r\n\r\n3\r\na=b\r\n0\r\n\r\n")
	add("two lengths that differ", "400 closed", form+"Content-Length: 3\r\nContent-Length: 4\r\n\r\na=b&")
	add("two lengths the same", "200 200 open", form+"Content-Length: 3\r\nContent-Length: 3\r\n\r\na=b")
	add("a length with a sign", "400 closed", form+"Content-Length: +3\r\n\r\na=b")
	add("a length in hex", "400 closed", form+"Content-Length: 0x3\r\n\r\na=b")
	add("a length past 64 bits", "400 closed", form+"Content-Length: 99999999999999999999999\r\n\r\na=b")
	add("chunks, then identity", "501 closed", form+"Transfer-Encoding: chunked, identity\r\n\r\n3\r\na=b\r\n0\r\n\r\n")
	add("gzip, then chunks", "501 closed", form+"Transfer-Encoding: gzip, chunked\r\n\r\n3\r\na=b\r\n0\r\n\r\n")
	add("chunks twice", "400 closed", form+"Transfer-Encoding: chunked\r\nTransfer-Encoding: chunked\r\n\r\n3\r\na=b\r\n0\r\n\r\n")
	add("a coding not known", "501 closed", form+"Transfer-Encoding: xchunked\r\n\r\n3\r\na=b\r\n0\r\n\r\n")
	add("chunks in HTTP/1.0", "400 closed", "POST /form HTTP/1.0\r\nHost: depot\r\nContent-Type: application/x-www-form-urlencoded\r\nTransfer-Encoding: chunked\r\n\r\n3\r\na=b\r\n0\r\n\r\n")
	add("a space before the colon", "400 closed", form+"Transfer-Encoding : chunked\r\n\r\n3\r\na=b\r\n0\r\n\r\n")
	add("a tab before the coding", "200 200 open", form+"Transfer-Encoding:\tchunked\r\n\r\n3\r\na=b\r\n0\r\n\r\n")
	add("a folded line", "400 closed", form+"Content-Length: 3\r\nX-A: b\r\n c\r\n\r\na=b")
	add("a bare return", "400 closed", form+"Content-Length: 3\r\nX-A: b\rc\r\n\r\na=b")
	add("a line feed among returns", "400 closed", form+"Content-Length: 3\nX-A: b\r\n\r\na=b")
	add("a zero byte in a value", "400 closed", form+"Content-Length: 3\r\nX-A: b\x00c\r\n\r\na=b")
	// A size is read no further than the room the limit leaves, so it cannot overflow: past it, 413.
	add("a chunk size past 64 bits", "413 closed", form+"Transfer-Encoding: chunked\r\n\r\n10000000000000003\r\na=b\r\n0\r\n\r\n")
	add("a chunk longer than it said", "400 closed", form+"Transfer-Encoding: chunked\r\n\r\n3\r\na=bc\r\n0\r\n\r\n")
	add("a chunk size not hex", "400 closed", form+"Transfer-Encoding: chunked\r\n\r\n3g\r\na=b\r\n0\r\n\r\n")
	add("a chunk line ended by a line feed", "400 closed", form+"Transfer-Encoding: chunked\r\n\r\n3\na=b\r\n0\r\n\r\n")
	add("no host", "400 closed", "GET /stats HTTP/1.1\r\n\r\n")
	add("two hosts", "400 closed", "GET /stats HTTP/1.1\r\nHost: depot\r\nHost: other\r\n\r\n")
	add("a host with a user", "400 closed", "GET /stats HTTP/1.1\r\nHost: u@depot\r\n\r\n")
	add("a target that is not a path", "400 closed", "GET stats HTTP/1.1\r\nHost: depot\r\n\r\n")
	add("a whole URL", "200 200 open", "GET http://depot/stats HTTP/1.1\r\nHost: depot\r\n\r\n")
	add("two spaces in the line", "400 closed", "GET  /stats HTTP/1.1\r\nHost: depot\r\n\r\n")
	add("CONNECT", "501 closed", "CONNECT depot:443 HTTP/1.1\r\nHost: depot:443\r\n\r\n")
	add("HTTP/2.0", "505 closed", "GET /stats HTTP/2.0\r\nHost: depot\r\n\r\n")
	add("empty lines before", "200 200 open", "\r\n\r\nGET /stats HTTP/1.1\r\nHost: depot\r\n\r\n")
	return cases
}

// ---- the slow: clients that hold a connection, all at once, while plain requests are asked

func slow() []attackCase {
	var cases []attackCase
	within := func(ending string, d time.Duration) string {
		return fmt.Sprintf("%s at %s-%s s", ending, seconds(d-d/10), seconds(d+2*time.Second))
	}
	// A head or a body too slow is answered 408, as Kestrel answers it; a connection that says
	// nothing is closed.
	for i := 0; i < 10; i++ {
		cases = append(cases, attackCase{name: fmt.Sprintf("a head a byte at a time %d", i), want: within("408", limit.head), run: func() string {
			return drip("GET /stats HTTP/1.1\r\nHost: depot\r\nX-Slow: ", 'a')
		}})
	}
	for i := 0; i < 10; i++ {
		cases = append(cases, attackCase{name: fmt.Sprintf("nothing said %d", i), want: within("closed", limit.idle), run: func() string {
			return drip("", 0)
		}})
	}
	// About 8 bytes a second, far under 240: answered 408 once the grace has passed and the bytes
	// came slower than the rate over it.
	for i := 0; i < 10; i++ {
		head := fmt.Sprintf("PUT /blobs/atk-slow%d HTTP/1.1\r\nHost: depot\r\nContent-Length: 1000000\r\n\r\n", i)
		cases = append(cases, attackCase{name: fmt.Sprintf("a body a byte at a time %d", i), want: fmt.Sprintf("408 at %s-%s s", seconds(limit.bodyGrace-limit.bodyGrace/10), seconds(limit.bodyGrace+3*time.Second)), run: func() string {
			return drip(head, 'b')
		}})
	}
	// The answer of 1 MB a second asked by `--brief` cuts a client that does not read; Kestrel's 240
	// bytes a second do not, within the time it is held, what the system keeps for it being bytes
	// taken in.
	reader := "whole"
	if brief {
		reader = "cut"
	}
	for i := 0; i < 4; i++ {
		cases = append(cases, attackCase{name: fmt.Sprintf("an answer not read %d", i), want: reader, run: func() string {
			return notRead()
		}})
	}
	cases = append(cases, attackCase{name: "plain requests among them", want: "answered", run: func() string {
		end := time.Now().Add(limit.held)
		for time.Now().Before(end) {
			if !plain("a slow client") {
				return "not answered"
			}
			time.Sleep(500 * time.Millisecond)
		}
		return "answered"
	}})
	return cases
}

func seconds(d time.Duration) string {
	return strconv.FormatFloat(d.Seconds(), 'f', 1, 64)
}

// Sends `head`, then `b` every 130 ms (nothing when `b` is 0) until the server closes the
// connection or `limit.held` has passed: `closed at T s`, `reset at T s`, `open`, or the
// status the server answered. Not every 100 ms: a limit of whole seconds would then end just as
// a byte comes, which the server has not read when it closes, and the system resets the
// connection instead of closing it, now and then, as it does for any server.
func drip(head string, b byte) string {
	c, err := dial()
	if err != nil {
		return "not connected"
	}
	defer c.Close()
	start := time.Now()
	ended := make(chan string, 1)
	go func() {
		br := bufio.NewReader(c)
		c.SetReadDeadline(start.Add(limit.held))
		if _, err := br.Peek(1); err != nil {
			ended <- ending(err) + " at " + seconds(time.Since(start)) + " s"
			return
		}
		resp, err := http.ReadResponse(br, nil)
		if err != nil {
			ended <- "broken"
			return
		}
		ended <- fmt.Sprintf("%d at %s s", resp.StatusCode, seconds(time.Since(start)))
	}()
	if head != "" {
		c.Write([]byte(head))
	}
	tick := time.NewTicker(130 * time.Millisecond)
	defer tick.Stop()
	for {
		select {
		case got := <-ended:
			return got
		case <-tick.C:
			if b != 0 {
				c.Write([]byte{b})
			}
		}
	}
}

// Asks for a gigabyte and reads none of it while `limit.held` passes, then reads what comes, fast:
// `whole` when it is all there, `cut` when the server let go of the client.
func notRead() string {
	d := net.Dialer{Timeout: 5 * time.Second, Control: func(_, _ string, raw syscall.RawConn) error {
		return smallWindow(raw)
	}}
	conn, err := d.Dial("tcp", address)
	if err != nil {
		return "not connected"
	}
	c := conn.(*net.TCPConn)
	defer c.Close()
	c.Write([]byte("GET /gen?bytes=1073741824&seed=9 HTTP/1.1\r\nHost: depot\r\n\r\n"))
	time.Sleep(limit.held)
	c.SetReadDeadline(time.Now().Add(60 * time.Second))
	br := bufio.NewReaderSize(c, 1<<20)
	resp, err := http.ReadResponse(br, nil)
	if err != nil {
		return "cut"
	}
	n, _ := io.Copy(io.Discard, resp.Body)
	if n == 1073741824 {
		return "whole"
	}
	return "cut"
}

// ---- the pipelined: a thousand requests in one write, answered in their order

func pipelined() attackCase {
	return attackCase{name: "1000 pipelined", want: "1000 in order", run: func() string {
		c, err := dial()
		if err != nil {
			return "not connected"
		}
		defer c.Close()
		var b bytes.Buffer
		for i := 0; i < 1000; i++ {
			b.WriteString("GET /stats HTTP/1.1\r\nHost: depot\r\n\r\n")
		}
		go c.Write(b.Bytes())
		c.SetReadDeadline(time.Now().Add(30 * time.Second))
		br := bufio.NewReader(c)
		last := int64(-1)
		for i := 0; i < 1000; i++ {
			resp, err := http.ReadResponse(br, nil)
			if err != nil {
				return fmt.Sprintf("%d, then %s", i, ending(err))
			}
			body, _ := io.ReadAll(resp.Body)
			resp.Body.Close()
			if resp.StatusCode != 200 {
				return fmt.Sprintf("%d, then status %d", i, resp.StatusCode)
			}
			// Each counts the requests served, itself with them.
			n := requests(body)
			if last >= 0 && n != last+1 {
				return fmt.Sprintf("%d, then out of order", i)
			}
			last = n
		}
		return "1000 in order"
	}}
}

func requests(body []byte) int64 {
	s := string(body)
	at := strings.Index(s, `"requests":`)
	if at < 0 {
		return -1
	}
	s = strings.TrimLeft(s[at+len(`"requests":`):], " ")
	end := strings.IndexAny(s, ",}")
	if end < 0 {
		return -1
	}
	n, _ := strconv.ParseInt(strings.TrimSpace(s[:end]), 10, 64)
	return n
}

// ---- the resets

func resets() []attackCase {
	reset := func(c *net.TCPConn) {
		c.SetLinger(0)
		c.Close()
	}
	return []attackCase{
		{name: "reset in a head", want: "done", run: func() string {
			for i := 0; i < 200; i++ {
				if c, err := dial(); err == nil {
					c.Write([]byte("GET /stats HTTP/1.1\r\nHo"))
					reset(c)
				}
			}
			return "done"
		}},
		{name: "reset in a body", want: "404 open", run: func() string {
			if c, err := dial(); err == nil {
				c.Write([]byte("PUT /blobs/atk-reset HTTP/1.1\r\nHost: depot\r\nContent-Length: 10000000\r\n\r\n"))
				c.Write(bytes.Repeat([]byte("r"), 1000000))
				time.Sleep(200 * time.Millisecond)
				reset(c)
			}
			// A blob cut before its end is not kept.
			time.Sleep(500 * time.Millisecond)
			return exchange(request("GET", "/blobs/atk-reset", nil, nil), 500*time.Millisecond).String()
		}},
		{name: "reset in an answer", want: "done", run: func() string {
			for i := 0; i < 20; i++ {
				if c, err := dial(); err == nil {
					c.Write([]byte("GET /gen?bytes=268435456&seed=5 HTTP/1.1\r\nHost: depot\r\n\r\n"))
					io.ReadFull(c, make([]byte, 1000000))
					reset(c)
				}
			}
			return "done"
		}},
		{name: "reset in a form", want: "done", run: func() string {
			for i := 0; i < 20; i++ {
				if c, err := dial(); err == nil {
					c.Write([]byte("POST /upload HTTP/1.1\r\nHost: depot\r\nContent-Type: multipart/form-data; boundary=b0und\r\nContent-Length: 100000\r\n\r\n--b0und\r\nContent-Disposition: form-data; name=\"f\"; filename=\"a\"\r\n\r\nabc"))
					time.Sleep(10 * time.Millisecond)
					reset(c)
				}
			}
			return "done"
		}},
	}
}

// ---- the flood: more connections at once than the server keeps, each held open until all have
// been answered or let go of, so that none makes room for another

func flood() attackCase {
	want := "all answered"
	if limit.connections > 0 {
		want = fmt.Sprintf("at most %d answered, the rest closed", limit.connections)
	}
	return attackCase{name: fmt.Sprintf("%d at once", limit.flood), want: want, match: func(got, want string) bool {
		var answered, closed, reset, open, unconnected int
		fmt.Sscanf(got, "%d answered, %d closed, %d reset, %d open, %d not connected", &answered, &closed, &reset, &open, &unconnected)
		if limit.connections == 0 {
			return answered == limit.flood
		}
		return answered >= 1 && answered <= limit.connections && open == 0
	}, run: func() string {
		// In waves of 100, each connected before the next: a burst past the queue the system keeps
		// for a listener (128 on macOS) tests how fast a server takes connections, not how many it
		// keeps.
		conns := make([]*net.TCPConn, limit.flood)
		var wg sync.WaitGroup
		for from := 0; from < len(conns); from += 100 {
			for i := from; i < min(from+100, len(conns)); i++ {
				wg.Add(1)
				go func() {
					defer wg.Done()
					if c, err := dial(); err == nil {
						conns[i] = c
					}
				}()
			}
			wg.Wait()
		}
		// Each asks once all are open.
		got := make([]string, len(conns))
		for i, c := range conns {
			if c == nil {
				got[i] = "not connected"
				continue
			}
			defer c.Close()
			wg.Add(1)
			go func() {
				defer wg.Done()
				r := exchange2(c, []byte("GET /stats HTTP/1.1\r\nHost: depot\r\n\r\n"), 3*time.Second)
				if len(r.statuses) > 0 {
					got[i] = "answered"
				} else {
					got[i] = r.end
				}
			}()
		}
		wg.Wait()
		count := map[string]int{}
		for _, g := range got {
			count[g]++
		}
		return fmt.Sprintf("%d answered, %d closed, %d reset, %d open, %d not connected", count["answered"], count["closed"], count["reset"], count["open"], count["not connected"])
	}}
}

// ---- the wire

func dial() (*net.TCPConn, error) {
	c, err := net.DialTimeout("tcp", address, 5*time.Second)
	if err != nil {
		return nil, err
	}
	return c.(*net.TCPConn), nil
}

// A request with `Host`, the headers given, and the body's length when it has one.
func request(method, target string, headers []string, body []byte) []byte {
	var b bytes.Buffer
	fmt.Fprintf(&b, "%s %s HTTP/1.1\r\nHost: depot\r\n", method, target)
	for _, h := range headers {
		b.WriteString(h + "\r\n")
	}
	if body != nil {
		fmt.Fprintf(&b, "Content-Length: %d\r\n", len(body))
	}
	b.WriteString("\r\n")
	b.Write(body)
	return b.Bytes()
}

// The same, its body in chunks of 4 KB.
func chunked(method, target string, headers []string, body []byte) []byte {
	var b bytes.Buffer
	fmt.Fprintf(&b, "%s %s HTTP/1.1\r\nHost: depot\r\nTransfer-Encoding: chunked\r\n", method, target)
	for _, h := range headers {
		b.WriteString(h + "\r\n")
	}
	b.WriteString("\r\n")
	for len(body) > 0 {
		n := min(len(body), 4096)
		fmt.Fprintf(&b, "%x\r\n", n)
		b.Write(body[:n])
		b.WriteString("\r\n")
		body = body[n:]
	}
	b.WriteString("0\r\n\r\n")
	return b.Bytes()
}

// What a connection gave: the statuses of the answers that came, and how it ended once they
// stopped: `closed`, `reset`, `open` (nothing more within the time given), or `broken` (bytes
// that are not an answer).
type result struct {
	statuses []int
	end      string
}

func (r result) String() string {
	var words []string
	for _, s := range r.statuses {
		words = append(words, strconv.Itoa(s))
	}
	return strings.Join(append(words, r.end), " ")
}

// Sends `send` on a connection of its own while it reads the answers, as a client that reads
// while it sends; `quiet` is how long it waits for one more.
func exchange(send []byte, quiet time.Duration) result {
	c, err := dial()
	if err != nil {
		return result{end: "not connected"}
	}
	defer c.Close()
	return exchange2(c, send, quiet)
}

func exchange2(c *net.TCPConn, send []byte, quiet time.Duration) result {
	go func() {
		c.SetWriteDeadline(time.Now().Add(30 * time.Second))
		c.Write(send)
	}()
	return answers(c, quiet)
}

// The same, the body after the head `n` bytes of the generator, written as it goes.
func exchangeStream(head string, n int64, quiet time.Duration) result {
	c, err := dial()
	if err != nil {
		return result{end: "not connected"}
	}
	defer c.Close()
	go func() {
		c.SetWriteDeadline(time.Now().Add(10 * time.Minute))
		c.Write([]byte(head))
		piece := bytes.Repeat([]byte("g"), 1<<20)
		for n > 0 {
			k := min(n, int64(len(piece)))
			if _, err := c.Write(piece[:k]); err != nil {
				return
			}
			n -= k
		}
	}()
	c.SetReadDeadline(time.Now().Add(10 * time.Minute))
	br := bufio.NewReader(c)
	if _, err := br.Peek(1); err != nil {
		return result{end: ending(err)}
	}
	return answersFrom(c, br, quiet)
}

func answers(c *net.TCPConn, quiet time.Duration) result {
	return answersFrom(c, bufio.NewReaderSize(c, 65536), quiet)
}

func answersFrom(c *net.TCPConn, br *bufio.Reader, quiet time.Duration) result {
	var r result
	for {
		c.SetReadDeadline(time.Now().Add(quiet))
		if _, err := br.Peek(1); err != nil {
			r.end = ending(err)
			return r
		}
		c.SetReadDeadline(time.Now().Add(30 * time.Second))
		resp, err := http.ReadResponse(br, nil)
		if err != nil {
			r.end = "broken"
			if e := ending(err); e != "error" {
				r.end = e
			}
			return r
		}
		_, err = io.Copy(io.Discard, resp.Body)
		resp.Body.Close()
		if resp.StatusCode >= 200 {
			r.statuses = append(r.statuses, resp.StatusCode)
		}
		if err != nil {
			r.end = ending(err)
			return r
		}
	}
}

func ending(err error) string {
	var ne net.Error
	switch {
	case errors.Is(err, io.EOF), errors.Is(err, io.ErrUnexpectedEOF):
		return "closed"
	case errors.As(err, &ne) && ne.Timeout():
		return "open"
	case errors.Is(err, syscall.ECONNRESET), strings.Contains(err.Error(), "reset"), strings.Contains(err.Error(), "forcibly closed"):
		return "reset"
	}
	return "error"
}

// ---- the server's process

func alive() bool {
	if pid == 0 || runtime.GOOS == "windows" {
		return true
	}
	p, err := os.FindProcess(pid)
	return err == nil && p.Signal(syscall.Signal(0)) == nil
}

// How many descriptors the server holds, -1 when they cannot be counted.
func descriptors() int {
	if pid == 0 {
		return -1
	}
	switch runtime.GOOS {
	case "linux":
		entries, err := os.ReadDir(fmt.Sprintf("/proc/%d/fd", pid))
		if err != nil {
			return -1
		}
		return len(entries)
	case "darwin":
		listed, err := exec.Command("lsof", "-n", "-P", "-p", strconv.Itoa(pid)).Output()
		if err != nil {
			return -1
		}
		var fds []string
		for _, line := range strings.Split(string(listed), "\n") {
			fields := strings.Fields(line)
			// The descriptors are numbers, with their mode after them (`12u`).
			if len(fields) > 3 && fields[3] != "" && fields[3][0] >= '0' && fields[3][0] <= '9' {
				fds = append(fds, fields[3])
			}
		}
		sort.Strings(fds)
		return len(fds)
	}
	return -1
}

// Whether `got`, of the form `<end> at T s`, is the end `want` names within its window.
func timed(got, want string) bool {
	g := strings.Fields(got)
	w := strings.Fields(want)
	if len(g) != 4 || len(w) != 4 || g[0] != w[0] {
		return false
	}
	t, err := strconv.ParseFloat(g[2], 64)
	lo, hi, ok := strings.Cut(w[2], "-")
	if err != nil || !ok {
		return false
	}
	a, _ := strconv.ParseFloat(lo, 64)
	b, _ := strconv.ParseFloat(hi, 64)
	return t >= a && t <= b
}
