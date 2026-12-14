// The server that attacks the clients of `depot` (choices 3466, 3467): it answers what a careful
// server never does, on raw sockets, to the client of each language as it comes out of the box.
// Each limit of an answer at its edge and one byte past it; heads that break HTTP; lengths that
// lie, chunks that are not chunks, a body cut short, one that never ends, one that says less than
// it sends; a server that says nothing, or a byte at a time; connections reset in a head and in a
// body; and over TLS, certificates a client must refuse, a version too old, a handshake answered
// with nothing or with garbage, and an answer cut without close_notify.
//
//	hostile CA [--brief]
//
// It listens on ports of its own and writes the root its good certificates come from to CA. Then
// it writes a line for each case, its fields split by tabs: `case`, its name, the address to ask,
// the address of a plain request to ask after it (on the same port, or for a case of TLS on a port
// with a good certificate), and a regular expression of what SG's client does by its documents.
// Then `ready`. When its input ends it writes `seen`, a case and what the client did on the
// connection of that case, for each case, and ends. A case that would hold a client for ever is
// cut after 40 s, 8 s with `--brief`, which is for SG's client given `--brief` (2 s for a read and
// for connecting).
package main

import (
	"bufio"
	"bytes"
	"compress/gzip"
	"crypto/tls"
	"errors"
	"fmt"
	"io"
	"net"
	"os"
	"sort"
	"strings"
	"sync"
	"time"

	"depot/depot"
)

var (
	brief bool
	cut   = 40 * time.Second
)

// What a case's answer leaves the connection to.
type after int

const (
	// The answer was whole: the connection serves the next request.
	keep after = iota
	// The answer broke HTTP: the connection is watched until the client goes or the cut.
	watch
	// The case ended the connection itself.
	ended
)

// A connection of a case, as plain TCP or TLS over it.
type conn struct {
	raw  *net.TCPConn
	rw   net.Conn
	read *bufio.Reader
}

type hostileCase struct {
	name string
	// The kind of listener: "" plain, "good" TLS with a good certificate, or a case of TLS of its own.
	on     string
	expect string
	serve  func(c *conn) after
}

// What was seen of each case, and the cases asked.
var (
	seenLock sync.Mutex
	seen     = map[string][]string{}
	asked    = map[string]bool{}
)

func saw(name, what string) {
	seenLock.Lock()
	seen[name] = append(seen[name], what)
	seenLock.Unlock()
}

func main() {
	args := os.Args[1:]
	if len(args) < 1 || len(args) > 2 || (len(args) == 2 && args[1] != "--brief") {
		fmt.Fprintln(os.Stderr, "usage: hostile CA [--brief]")
		os.Exit(2)
	}
	if len(args) == 2 {
		brief = true
		cut = 8 * time.Second
	}
	authority := depot.NewAuthority("depot hostile")
	if err := os.WriteFile(args[0], authority.PEM(), 0o644); err != nil {
		fmt.Fprintln(os.Stderr, "hostile:", err)
		os.Exit(1)
	}
	good := authority.Issue(depot.LocalLeaf())
	cases := plainCases()
	tlsCases := tlsCases()
	byName := map[string]hostileCase{}
	for _, c := range append(cases, tlsCases...) {
		byName[c.name] = c
	}
	plainPort := listen(nil, byName)
	goodPort := listen(&tls.Config{Certificates: []tls.Certificate{good}}, byName)
	ports := map[string]int{"": plainPort, "good": goodPort}
	for _, c := range tlsCases {
		if c.on == "good" {
			continue
		}
		ports[c.on] = listenTLSCase(c, authority, good, byName)
	}
	for _, c := range append(cases, tlsCases...) {
		scheme, plainOn := "http", ""
		if c.on != "" {
			scheme, plainOn = "https", "good"
		}
		plainScheme := "http"
		if plainOn != "" {
			plainScheme = "https"
		}
		fmt.Printf("case\t%s\t%s://127.0.0.1:%d/case/%s\t%s://127.0.0.1:%d/plain/%s\t%s\n",
			c.name, scheme, ports[c.on], c.name, plainScheme, ports[plainOn], c.name, c.expect)
	}
	fmt.Println("ready")
	io.Copy(io.Discard, os.Stdin)
	// What is left of a connection still held is the cut's.
	time.Sleep(200 * time.Millisecond)
	seenLock.Lock()
	defer seenLock.Unlock()
	names := make([]string, 0, len(byName))
	for name := range byName {
		names = append(names, name)
	}
	sort.Strings(names)
	for _, name := range names {
		what := strings.Join(seen[name], "; ")
		if what == "" {
			what = "-"
			if !asked[name] && !strings.HasPrefix(name, "tls-") {
				what = "not asked"
			}
		}
		fmt.Printf("seen\t%s\t%s\n", name, what)
	}
}

func listen(config *tls.Config, cases map[string]hostileCase) int {
	listener, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		fmt.Fprintln(os.Stderr, "hostile:", err)
		os.Exit(1)
	}
	go func() {
		for {
			c, err := listener.Accept()
			if err != nil {
				return
			}
			raw := c.(*net.TCPConn)
			go func() {
				defer raw.Close()
				var rw net.Conn = raw
				if config != nil {
					t := tls.Server(raw, config)
					t.SetDeadline(time.Now().Add(cut))
					if err := t.Handshake(); err != nil {
						return
					}
					t.SetDeadline(time.Time{})
					rw = t
				}
				serveHTTP(&conn{raw: raw, rw: rw, read: bufio.NewReader(rw)}, cases, "")
			}()
		}
	}()
	return listener.Addr().(*net.TCPAddr).Port
}

// serveHTTP answers the requests of a connection: a plain one with its name, a case as the case
// does. `on` is the case a connection of TLS was made for, which answers every request.
func serveHTTP(c *conn, cases map[string]hostileCase, on string) {
	var last string
	for {
		c.rw.SetReadDeadline(time.Now().Add(cut))
		target, err := readRequest(c.read)
		if err != nil {
			if last != "" {
				switch {
				case errors.Is(err, io.EOF):
					saw(last, "then gone")
				case isTimeout(err):
					saw(last, "then idle to the cut")
				default:
					saw(last, "then reset")
				}
			}
			return
		}
		c.rw.SetReadDeadline(time.Time{})
		if last != "" {
			saw(last, "asked again on it")
			last = ""
		}
		name, isCase := strings.CutPrefix(target, "/case/")
		if !isCase {
			name = strings.TrimPrefix(target, "/plain/")
			body := "plain " + name
			if on != "" {
				saw(on, "the client took the certificate")
				body = "took " + on
			}
			fmt.Fprintf(c.rw, "HTTP/1.1 200 OK\r\ncontent-type: text/plain\r\ncontent-length: %d\r\n\r\n%s", len(body), body)
			continue
		}
		hc, ok := cases[name]
		seenLock.Lock()
		asked[name] = true
		seenLock.Unlock()
		if !ok {
			io.WriteString(c.rw, "HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\n\r\n")
			continue
		}
		switch hc.serve(c) {
		case keep:
			last = name
		case watch:
			gone(c, name, time.Now(), false)
			return
		case ended:
			return
		}
	}
}

// gone watches a connection after a broken answer until the client goes or the cut. With `quiet`,
// what the client sends is not told: an alert of TLS.
func gone(c *conn, name string, since time.Time, quiet bool) {
	c.rw.SetReadDeadline(since.Add(cut))
	buf := make([]byte, 4096)
	for {
		n, err := c.rw.Read(buf)
		if n > 0 {
			if !quiet {
				saw(name, "the client sent more on it")
				quiet = true
			}
			continue
		}
		took := time.Since(since).Seconds()
		switch {
		case isTimeout(err):
			saw(name, "held to the cut")
			c.raw.SetLinger(0)
		case errors.Is(err, io.EOF):
			saw(name, fmt.Sprintf("gone after %.1f s", took))
		default:
			saw(name, fmt.Sprintf("reset after %.1f s", took))
		}
		return
	}
}

func isTimeout(err error) bool {
	var ne net.Error
	return errors.As(err, &ne) && ne.Timeout()
}

// readRequest reads a request's head, of 64 KB at most, and gives its target; no body is read, as
// the clients send none here.
func readRequest(r *bufio.Reader) (string, error) {
	line, err := r.ReadString('\n')
	if err != nil {
		return "", err
	}
	fields := strings.Fields(line)
	if len(fields) != 3 {
		return "", errors.New("not a request line")
	}
	total := len(line)
	for {
		h, err := r.ReadString('\n')
		if err != nil {
			return "", err
		}
		total += len(h)
		if total > 65536 {
			return "", errors.New("a head too large")
		}
		if h == "\r\n" || h == "\n" {
			return fields[1], nil
		}
	}
}

func write(c *conn, text string) {
	io.WriteString(c.rw, text)
}

// answer writes a whole answer and keeps the connection.
func answer(text string) func(c *conn) after {
	return func(c *conn) after {
		write(c, text)
		return keep
	}
}

// broken writes an answer that breaks HTTP and watches what the client does then.
func broken(text string) func(c *conn) after {
	return func(c *conn) after {
		write(c, text)
		return watch
	}
}

// reset writes text and resets the connection.
func reset(text string) func(c *conn) after {
	return func(c *conn) after {
		write(c, text)
		time.Sleep(50 * time.Millisecond)
		c.raw.SetLinger(0)
		c.raw.Close()
		return ended
	}
}

// closed writes text and closes the connection, without close_notify over TLS.
func closed(text string) func(c *conn) after {
	return func(c *conn) after {
		write(c, text)
		c.raw.CloseWrite()
		time.Sleep(50 * time.Millisecond)
		c.raw.Close()
		return ended
	}
}

// filled is a head of `lines` bytes, the status line and the headers with their line ends, and
// the empty line and a body of two bytes after it: SG's client takes a head of 65,536 bytes.
func filled(lines int) string {
	start := "HTTP/1.1 200 OK\r\ncontent-length: 2\r\n"
	fill := lines - len(start) - len("x-fill: \r\n")
	return start + "x-fill: " + strings.Repeat("a", fill) + "\r\n\r\nok"
}

// headers is a head of n headers, content-length among them.
func headers(n int) string {
	var b strings.Builder
	b.WriteString("HTTP/1.1 200 OK\r\ncontent-length: 2\r\n")
	for i := 1; i < n; i++ {
		fmt.Fprintf(&b, "x-h%d: %d\r\n", i, i)
	}
	b.WriteString("\r\nok")
	return b.String()
}

// drip writes text a byte every 130 ms.
func drip(text string, then after) func(c *conn) after {
	return func(c *conn) after {
		for i := 0; i < len(text); i++ {
			if _, err := c.rw.Write([]byte{text[i]}); err != nil {
				return ended
			}
			time.Sleep(130 * time.Millisecond)
		}
		return then
	}
}

// endless writes start, then piece again and again, every `every`, until the client goes or the
// cut; it says how much it wrote.
func endless(name, start, piece string, every time.Duration) func(c *conn) after {
	return func(c *conn) after {
		since := time.Now()
		write(c, start)
		var sent int64
		for time.Since(since) < cut {
			c.rw.SetWriteDeadline(since.Add(cut))
			n, err := io.WriteString(c.rw, piece)
			sent += int64(n)
			if err != nil {
				if isTimeout(err) {
					break
				}
				saw(name, fmt.Sprintf("gone after %.1f s and %s", time.Since(since).Seconds(), size(sent)))
				return ended
			}
			if every > 0 {
				time.Sleep(every)
			}
		}
		saw(name, fmt.Sprintf("held to the cut, %s taken", size(sent)))
		c.raw.SetLinger(0)
		c.raw.Close()
		return ended
	}
}

func size(n int64) string {
	switch {
	case n >= 1<<20:
		return fmt.Sprintf("%d MB", n>>20)
	case n >= 1<<10:
		return fmt.Sprintf("%d KB", n>>10)
	}
	return fmt.Sprintf("%d bytes", n)
}

// silent reads the request and says nothing.
func silent(c *conn) after {
	return watch
}

var (
	bombOnce sync.Once
	bomb     []byte
)

// gzipBomb is a body of gzip of 1 GB of zeros (64 MB with `--brief`), about a thousandth of that.
// SG's client asked for gzip and opens it as the client reads it, as a stream, with no bound of
// its own and its memory the same (choice 3490): read whole, the same body is `TooLarge` at 4 MB.
func gzipBomb(c *conn) after {
	bombOnce.Do(func() {
		var b bytes.Buffer
		w, _ := gzip.NewWriterLevel(&b, gzip.BestCompression)
		zeros := make([]byte, 1<<20)
		n := 1024
		if brief {
			n = 64
		}
		for i := 0; i < n; i++ {
			w.Write(zeros)
		}
		w.Close()
		bomb = b.Bytes()
	})
	fmt.Fprintf(c.rw, "HTTP/1.1 200 OK\r\ncontent-type: text/plain\r\ncontent-encoding: gzip\r\ncontent-length: %d\r\n\r\n", len(bomb))
	c.rw.Write(bomb)
	return keep
}

// The cases on plain TCP. Each expectation is of SG's client: the summary `check.py` makes of what
// it wrote for the case, `//`, and what this server saw of the connection.
func plainCases() []hostileCase {
	interim := strings.Repeat("HTTP/1.1 103 Early Hints\r\nlink: </a.css>; rel=preload\r\n\r\n", 1000)
	return []hostileCase{
		{name: "head-at-limit", expect: `^200 'ok'`, serve: answer(filled(65536))},
		{name: "head-past-limit", expect: `^E the answer is larger than the limit // gone`, serve: broken(filled(65537))},
		{name: "head-endless", expect: `^E the answer is larger than the limit // gone`, serve: endless("head-endless", "HTTP/1.1 200 OK\r\nx-endless: ", strings.Repeat("a", 16384), 0)},
		{name: "headers-at-limit", expect: `^200 'ok'`, serve: answer(headers(100))},
		{name: "headers-past-limit", expect: `^E the answer is larger than the limit // gone`, serve: broken(headers(101))},
		{name: "status-bad", expect: `^E the remote broke HTTP // gone`, serve: broken("HTTP/1.1 2OO OK\r\ncontent-length: 0\r\n\r\n")},
		{name: "status-999", expect: `^999 'ok'`, serve: answer("HTTP/1.1 999 Odd\r\ncontent-length: 2\r\n\r\nok")},
		{name: "status-099", expect: `^E the remote broke HTTP // gone`, serve: broken("HTTP/1.1 099 Odd\r\ncontent-length: 2\r\n\r\nok")},
		{name: "not-http", expect: `^E the remote broke HTTP // gone`, serve: broken("SSH-2.0-OpenSSH_9.9\r\n")},
		{name: "version-2", expect: `^E the remote broke HTTP // gone`, serve: broken("HTTP/2.0 200 OK\r\ncontent-length: 2\r\n\r\nok")},
		{name: "length-and-chunks", expect: `^E the remote broke HTTP // gone`, serve: broken("HTTP/1.1 200 OK\r\ncontent-length: 3\r\ntransfer-encoding: chunked\r\n\r\n5\r\nhello\r\n0\r\n\r\n")},
		{name: "two-lengths", expect: `^E the remote broke HTTP // gone`, serve: broken("HTTP/1.1 200 OK\r\ncontent-length: 2\r\ncontent-length: 3\r\n\r\nok!")},
		{name: "length-negative", expect: `^E the remote broke HTTP // gone`, serve: broken("HTTP/1.1 200 OK\r\ncontent-length: -1\r\n\r\nok")},
		{name: "length-overflow", expect: `^E the remote broke HTTP // gone`, serve: broken("HTTP/1.1 200 OK\r\ncontent-length: 99999999999999999999\r\n\r\nok")},
		{name: "coding-unknown", expect: `^E the remote broke HTTP // gone`, serve: broken("HTTP/1.1 200 OK\r\ntransfer-encoding: zip\r\n\r\nok")},
		{name: "body-short", expect: `^200 \(the body failed: invalid data\)`, serve: closed("HTTP/1.1 200 OK\r\ncontent-length: 1000\r\n\r\n" + strings.Repeat("a", 500))},
		{name: "body-long", expect: `^200 'hello' // then gone$`, serve: answer("HTTP/1.1 200 OK\r\ncontent-type: text/plain\r\ncontent-length: 5\r\n\r\nhelloWORLD")},
		{name: "no-content-with-body", expect: `^204 '' // then gone$`, serve: answer("HTTP/1.1 204 No Content\r\ncontent-length: 5\r\n\r\nhello")},
		{name: "chunk-size-bad", expect: `^200 \(the body failed: invalid data\) // gone`, serve: broken("HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\nzz\r\nhello\r\n0\r\n\r\n")},
		{name: "chunk-size-overflow", expect: `^200 \(the body failed: invalid data\) // gone`, serve: broken("HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\n1ffffffffffffffff\r\nhello\r\n0\r\n\r\n")},
		{name: "chunk-without-end", expect: `^200 \(the body failed: invalid data\) // gone`, serve: broken("HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\n5\r\nhelloXX0\r\n\r\n")},
		{name: "trailers-past-limit", expect: `^200 \(the body failed: too long\) // gone`, serve: broken("HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\n2\r\nok\r\n0\r\nx-fill: " + strings.Repeat("a", 65536) + "\r\n\r\n")},
		{name: "interim-flood", expect: `^E the remote broke HTTP`, serve: answer(interim + "HTTP/1.1 200 OK\r\ncontent-length: 2\r\n\r\nok")},
		{name: "silent", expect: `^E the remote was silent past the time limit // gone`, serve: silent},
		{name: "head-drip", expect: `^200 'ok'`, serve: drip("HTTP/1.1 200 OK\r\ncontent-length: 2\r\n\r\nok", keep)},
		{name: "body-drip", expect: `^200 'slow but met'`, serve: drip("HTTP/1.1 200 OK\r\ncontent-length: 12\r\n\r\nslow but met", keep)},
		{name: "head-drip-endless", expect: `^E a read or a write failed: connection reset // held to the cut`, serve: endless("head-drip-endless", "HTTP/1.1 200 OK\r\nx-slow: ", "a", time.Second)},
		{name: "body-endless", expect: `^200 \(the body failed: connection reset\) // held to the cut`, serve: endless("body-endless", "HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\n", "100000\r\n"+strings.Repeat("z", 1<<20)+"\r\n", 10*time.Millisecond)},
		{name: "reset-in-head", expect: `^E a read or a write failed: connection reset`, serve: reset("HTTP/1.1 200 OK\r\ncontent-le")},
		{name: "reset-in-body", expect: `^200 \(the body failed: connection reset\)`, serve: reset("HTTP/1.1 200 OK\r\ncontent-length: 1000\r\n\r\n" + strings.Repeat("a", 500))},
		{name: "close-before-answer", expect: `^E a read or a write failed: connection reset`, serve: closed("")},
		{name: "no-length-1.0", expect: `^200 'read to the close'`, serve: closed("HTTP/1.0 200 OK\r\ncontent-type: text/plain\r\n\r\nread to the close")},
		{name: "no-length-1.1", expect: `^200 'read to the close'`, serve: closed("HTTP/1.1 200 OK\r\ncontent-type: text/plain\r\n\r\nread to the close")},
		{name: "bare-line-feeds", expect: `^200 'ok'`, serve: answer("HTTP/1.1 200 OK\ncontent-type: text/plain\ncontent-length: 2\n\nok")},
		{name: "mixed-line-ends", expect: `^E the remote broke HTTP // gone`, serve: broken("HTTP/1.1 200 OK\r\ncontent-type: text/plain\ncontent-length: 2\r\n\r\nok")},
		{name: "folded-header", expect: `^E the remote broke HTTP // gone`, serve: broken("HTTP/1.1 200 OK\r\ncontent-length: 2\r\nx-folded: a\r\n b\r\n\r\nok")},
		{name: "nul-in-header", expect: `^E the remote broke HTTP // gone`, serve: broken("HTTP/1.1 200 OK\r\ncontent-length: 2\r\nx-nul: a\x00b\r\n\r\nok")},
		{name: "space-before-colon", expect: `^E the remote broke HTTP // gone`, serve: broken("HTTP/1.1 200 OK\r\ncontent-length : 2\r\n\r\nok")},
		{name: "gzip-bomb", expect: `^200 (64|1024) MB // asked again on it`, serve: gzipBomb},
	}
}

// The cases of TLS: each but the last on a port of its own with the certificate or the version it
// names; the last on the port of the good certificate.
func tlsCases() []hostileCase {
	return []hostileCase{
		{name: "tls-wrong-name", expect: `^E TLS failed: NotForName // the handshake ended: alert bad certificate`, on: "tls-wrong-name"},
		{name: "tls-expired", expect: `^E TLS failed: Expired // the handshake ended: alert expired certificate`, on: "tls-expired"},
		{name: "tls-not-yet-valid", expect: `^E TLS failed: NotYetValid // the handshake ended: alert expired certificate`, on: "tls-not-yet-valid"},
		{name: "tls-untrusted-root", expect: `^E TLS failed: NoPathToRoot // the handshake ended: alert unknown certificate authority`, on: "tls-untrusted-root"},
		{name: "tls-1.1", expect: `^E TLS failed: the other side sent the alert ProtocolVersion`, on: "tls-1.1"},
		{name: "tls-huge-certificate", expect: `^E TLS failed: this side sent the alert DecodeError`, on: "tls-huge-certificate"},
		{name: "tls-silent", expect: `^E the remote was silent past the time limit // gone`, on: "tls-silent"},
		{name: "tls-garbage", expect: `^E TLS failed: this side sent the alert UnexpectedMessage // gone`, on: "tls-garbage"},
		{name: "tls-cut-without-notify", expect: `^200 \(the body failed: invalid data\)`, on: "good", serve: closed("HTTP/1.1 200 OK\r\ncontent-type: text/plain\r\n\r\nread to the close")},
	}
}

// listenTLSCase listens for one case of TLS.
func listenTLSCase(c hostileCase, authority *depot.Authority, good tls.Certificate, cases map[string]hostileCase) int {
	now := time.Now()
	leaf := depot.LocalLeaf()
	config := &tls.Config{Certificates: []tls.Certificate{good}}
	raw := false
	switch c.name {
	case "tls-wrong-name":
		leaf.Names, leaf.Addresses = []string{"other.example"}, []net.IP{net.IPv4(127, 0, 0, 2)}
		config.Certificates = []tls.Certificate{authority.Issue(leaf)}
	case "tls-expired":
		leaf.NotBefore, leaf.NotAfter = now.Add(-48*time.Hour), now.Add(-24*time.Hour)
		config.Certificates = []tls.Certificate{authority.Issue(leaf)}
	case "tls-not-yet-valid":
		leaf.NotBefore, leaf.NotAfter = now.Add(24*time.Hour), now.Add(48*time.Hour)
		config.Certificates = []tls.Certificate{authority.Issue(leaf)}
	case "tls-untrusted-root":
		config.Certificates = []tls.Certificate{depot.NewAuthority("not trusted").Issue(leaf)}
	case "tls-1.1":
		config.MinVersion, config.MaxVersion = tls.VersionTLS10, tls.VersionTLS11
	case "tls-huge-certificate":
		leaf.Padding = 300000
		config.Certificates = []tls.Certificate{authority.Issue(leaf)}
	case "tls-silent", "tls-garbage":
		raw = true
	}
	listener, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		fmt.Fprintln(os.Stderr, "hostile:", err)
		os.Exit(1)
	}
	go func() {
		for {
			accepted, err := listener.Accept()
			if err != nil {
				return
			}
			tcp := accepted.(*net.TCPConn)
			go func() {
				defer tcp.Close()
				since := time.Now()
				if raw {
					// The client's hello is read, and answered with nothing or with an answer of HTTP.
					tcp.SetReadDeadline(since.Add(cut))
					record := make([]byte, 5)
					if _, err := io.ReadFull(tcp, record); err != nil {
						saw(c.name, "no hello")
						return
					}
					hello := make([]byte, int(record[3])<<8|int(record[4]))
					if _, err := io.ReadFull(tcp, hello); err != nil {
						saw(c.name, "no hello")
						return
					}
					if c.name == "tls-garbage" {
						io.WriteString(tcp, "HTTP/1.1 400 Bad Request\r\ncontent-length: 0\r\nconnection: close\r\n\r\n")
					}
					plain := &conn{raw: tcp, rw: tcp, read: bufio.NewReader(tcp)}
					gone(plain, c.name, since, true)
					return
				}
				t := tls.Server(tcp, config)
				t.SetDeadline(since.Add(cut))
				if err := t.Handshake(); err != nil {
					saw(c.name, "the handshake ended: "+handshakeEnd(err, since))
					return
				}
				t.SetDeadline(time.Time{})
				serveHTTP(&conn{raw: tcp, rw: t, read: bufio.NewReader(t)}, cases, c.name)
			}()
		}
	}()
	return listener.Addr().(*net.TCPAddr).Port
}

// handshakeEnd says how a handshake the client did not finish ended: the alert it sent, or that
// it went.
func handshakeEnd(err error, since time.Time) string {
	text := err.Error()
	took := time.Since(since).Seconds()
	if i := strings.Index(text, "remote error: "); i >= 0 {
		return fmt.Sprintf("alert %s after %.1f s", strings.TrimPrefix(text[i+len("remote error: "):], "tls: "), took)
	}
	if errors.Is(err, io.EOF) {
		return fmt.Sprintf("gone after %.1f s", took)
	}
	if isTimeout(err) {
		return "held to the cut"
	}
	return fmt.Sprintf("%s after %.1f s", text, took)
}
