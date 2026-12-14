// The client of `depot` in Go, on net/http (choices 3444-3450), as ../../README.md describes it:
// a goroutine for each session of the scenario, its requests one after another, each body read
// from its pieces as it is sent; what came back is written for ../../check.py to hold to its model.
//
//	client BASE SCENARIO OUT [--ca FILE]
package main

import (
	"bytes"
	"crypto/sha256"
	"crypto/tls"
	"crypto/x509"
	"encoding/base64"
	"encoding/hex"
	"fmt"
	"io"
	"net/http"
	"net/url"
	"os"
	"strconv"
	"strings"
	"sync"

	"depot/depot"
)

const smallBody = 65536

type piece struct {
	text      []byte
	generated bool
	seed      uint64
	length    int64
}

type request struct {
	method  string
	target  string
	headers []string
	hasBody bool
	chunked bool
	pieces  []piece
	// The SHA-256 and the length of the body, `-` without one: made before the sessions start.
	wasSent string
}

// pieces reads a body from its pieces as it is sent: never held whole.
type pieces struct {
	list      []piece
	at        int
	done      int64
	generator *depot.Generator
}

func (p *pieces) Read(buf []byte) (int, error) {
	for p.at < len(p.list) {
		current := p.list[p.at]
		if p.done == current.length {
			p.at++
			p.done = 0
			continue
		}
		n := int64(len(buf))
		if current.length-p.done < n {
			n = current.length - p.done
		}
		if current.generated {
			if p.done == 0 {
				p.generator = depot.NewGenerator(current.seed)
			}
			p.generator.Fill(buf[:n])
		} else {
			copy(buf[:n], current.text[p.done:p.done+n])
		}
		p.done += n
		return int(n), nil
	}
	return 0, io.EOF
}

// sent is the SHA-256 and the length of a body's bytes, made again from its pieces.
func sent(list []piece) string {
	hash := sha256.New()
	n, _ := io.CopyBuffer(hash, &pieces{list: list}, make([]byte, 65536))
	return fmt.Sprintf("%s.%d", hex.EncodeToString(hash.Sum(nil)), n)
}

// words is an error on one line, without the address net/http names.
func words(err error) string {
	if e, ok := err.(*url.Error); ok {
		err = e.Err
	}
	return strings.NewReplacer("\t", " ", "\n", " ").Replace(err.Error())
}

func ask(client *http.Client, base string, session, index int, r request) string {
	line := fmt.Sprintf("%d\t%d\t", session, index)
	wasSent := r.wasSent
	var body io.Reader
	if r.hasBody {
		body = &pieces{list: r.pieces}
	}
	address := base + r.target
	if strings.HasPrefix(r.target, "http") {
		address = r.target
	}
	req, err := http.NewRequest(r.method, address, body)
	if err != nil {
		return line + "E\t" + words(err) + "\t-\t" + wasSent + "\n"
	}
	for _, header := range r.headers {
		name, value, _ := strings.Cut(header, ": ")
		req.Header.Add(name, value)
	}
	if r.hasBody {
		if r.chunked {
			req.ContentLength = -1
		} else {
			var total int64
			for _, p := range r.pieces {
				total += p.length
			}
			req.ContentLength = total
			if total == 0 {
				req.Body = http.NoBody
			}
		}
	}
	resp, err := client.Do(req)
	if err != nil {
		return line + "E\t" + words(err) + "\t-\t" + wasSent + "\n"
	}
	defer resp.Body.Close()
	kind := resp.Header.Get("Content-Type")
	if kind == "" {
		kind = "-"
	}
	line += fmt.Sprintf("%d\t%s\t", resp.StatusCode, kind)
	hash := sha256.New()
	var start bytes.Buffer
	var length int64
	buf := make([]byte, 65536)
	for {
		n, err := resp.Body.Read(buf)
		if n > 0 {
			hash.Write(buf[:n])
			if length <= smallBody {
				start.Write(buf[:n])
			}
			length += int64(n)
		}
		if err == io.EOF {
			break
		}
		if err != nil {
			return line + "(the body failed: " + words(err) + ")\t" + wasSent + "\n"
		}
	}
	if length <= smallBody {
		line += "b" + base64.StdEncoding.EncodeToString(start.Bytes())
	} else {
		line += fmt.Sprintf("h%s.%d", hex.EncodeToString(hash.Sum(nil)), length)
	}
	return line + "\t" + wasSent + "\n"
}

func readScenario(text string) [][]request {
	var sessions [][]request
	for _, line := range strings.Split(text, "\n") {
		if line == "" {
			continue
		}
		fields := strings.Split(line, "\t")
		if len(fields) != 5 {
			panic("not a line of a scenario: " + line)
		}
		session, err := strconv.Atoi(fields[0])
		if err != nil {
			panic(err)
		}
		for len(sessions) <= session {
			sessions = append(sessions, nil)
		}
		r := request{method: fields[1], target: fields[2], hasBody: fields[4] != "-", chunked: strings.HasPrefix(fields[4], "C:")}
		if fields[3] != "-" {
			r.headers = strings.Split(fields[3], "|")
		}
		if r.hasBody && len(fields[4]) > 2 {
			for _, word := range strings.Split(fields[4][2:], ",") {
				if word[0] == 't' {
					data, err := base64.StdEncoding.DecodeString(word[1:])
					if err != nil {
						panic(err)
					}
					r.pieces = append(r.pieces, piece{text: data, length: int64(len(data))})
				} else {
					seed, length, _ := strings.Cut(word[1:], ".")
					s, err1 := strconv.ParseUint(seed, 10, 64)
					n, err2 := strconv.ParseInt(length, 10, 64)
					if err1 != nil || err2 != nil {
						panic("not a piece: " + word)
					}
					r.pieces = append(r.pieces, piece{generated: true, seed: s, length: n})
				}
			}
		}
		r.wasSent = "-"
		if r.hasBody {
			r.wasSent = sent(r.pieces)
		}
		sessions[session] = append(sessions[session], r)
	}
	return sessions
}

func main() {
	if len(os.Args) != 4 && (len(os.Args) != 6 || os.Args[4] != "--ca") {
		fmt.Fprintln(os.Stderr, "usage: client BASE SCENARIO OUT [--ca FILE]")
		os.Exit(2)
	}
	transport := &http.Transport{MaxIdleConnsPerHost: 100, MaxConnsPerHost: 100}
	if len(os.Args) == 6 {
		pem, err := os.ReadFile(os.Args[5])
		if err != nil {
			fmt.Fprintln(os.Stderr, "client:", err)
			os.Exit(1)
		}
		roots := x509.NewCertPool()
		if !roots.AppendCertsFromPEM(pem) {
			fmt.Fprintln(os.Stderr, "client: no roots in", os.Args[5])
			os.Exit(1)
		}
		transport.TLSClientConfig = &tls.Config{RootCAs: roots}
	}
	text, err := os.ReadFile(os.Args[2])
	if err != nil {
		fmt.Fprintln(os.Stderr, "client:", err)
		os.Exit(1)
	}
	sessions := readScenario(string(text))
	client := &http.Client{Transport: transport}
	base := os.Args[1]
	out := make([]string, len(sessions))
	var group sync.WaitGroup
	for s, requests := range sessions {
		group.Go(func() {
			var lines strings.Builder
			for i, r := range requests {
				lines.WriteString(ask(client, base, s, i, r))
			}
			out[s] = lines.String()
		})
	}
	group.Wait()
	if err := os.WriteFile(os.Args[3], []byte(strings.Join(out, "")), 0o644); err != nil {
		fmt.Fprintln(os.Stderr, "client:", err)
		os.Exit(1)
	}
}
