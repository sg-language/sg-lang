// `tunnel` in Go, on `crypto/tls` (choice 4350). See ../sg/tunnel.sg for what it does and prints.
package main

import (
	"crypto/tls"
	"crypto/x509"
	"errors"
	"fmt"
	"io"
	"net"
	"os"
	"strconv"
)

const usage = "usage: tunnel CERTS CONNECTIONS CLIENTS ROUNDS REQUEST ANSWER"

func fail(code int, args ...any) {
	fmt.Fprintln(os.Stderr, args...)
	os.Exit(code)
}

func number(text string, most int) int {
	n, err := strconv.Atoi(text)
	if err != nil || n < 1 || n > most {
		fail(2, usage)
	}
	return n
}

// What the visitors do on each connection.
type work struct{ rounds, request, answer int }

type counts struct {
	bytes, sum int
	agreed     bool
}

// ---- the tunnel

// Carries what comes from one side to the other, and its end after it.
func carry(from io.Reader, to interface {
	io.Writer
	CloseWrite() error
}) error {
	if _, err := io.Copy(to, from); err != nil {
		return err
	}
	return to.CloseWrite()
}

func tunnel(conn net.Conn, service string) error {
	visitor := conn.(*tls.Conn)
	defer visitor.Close()
	if err := visitor.Handshake(); err != nil {
		return err
	}
	dialed, err := net.Dial("tcp", service)
	if err != nil {
		return err
	}
	inside := dialed.(*net.TCPConn)
	defer inside.Close()
	asks := make(chan error, 1)
	go func() { asks <- carry(visitor, inside) }()
	if err := carry(inside, visitor); err != nil {
		return err
	}
	return <-asks
}

// ---- the service behind it, which knows nothing of TLS

func answer(conn net.Conn, w work) error {
	defer conn.Close()
	asked := make([]byte, w.request)
	page := make([]byte, w.answer)
	for i := range page {
		page[i] = byte(i*31 + 7)
	}
	for range w.rounds {
		if _, err := io.ReadFull(conn, asked); err != nil {
			return err
		}
		page[0] = asked[w.request-1]
		if _, err := conn.Write(page); err != nil {
			return err
		}
	}
	if err := conn.(*net.TCPConn).CloseWrite(); err != nil {
		return err
	}
	// The visitor asks for no more: what comes now is its end.
	if _, err := conn.Read(asked); err != io.EOF {
		return fmt.Errorf("no end: %v", err)
	}
	return nil
}

// ---- those who listen

func listen(listener net.Listener, connections int, take func(net.Conn) error) error {
	done := make(chan error, connections)
	for range connections {
		conn, err := listener.Accept()
		if err != nil {
			return err
		}
		go func() { done <- take(conn) }()
	}
	for range connections {
		if err := <-done; err != nil {
			return err
		}
	}
	return nil
}

// ---- the visitors

func visit(address string, config *tls.Config, connections int, w work) (all counts, err error) {
	all.agreed = true
	question := make([]byte, w.request)
	for i := range question {
		question[i] = 7
	}
	page := make([]byte, w.answer)
	for range connections {
		if err := ask(address, config, w, question, page, &all); err != nil {
			return all, err
		}
	}
	return all, nil
}

func ask(address string, config *tls.Config, w work, question, page []byte, all *counts) error {
	conn, err := tls.Dial("tcp", address, config)
	if err != nil {
		return err
	}
	defer conn.Close()
	state := conn.ConnectionState()
	all.agreed = all.agreed && state.Version == tls.VersionTLS13 && state.CipherSuite == tls.TLS_AES_128_GCM_SHA256 && state.CurveID == tls.X25519
	for round := range w.rounds {
		question[w.request-1] = byte(round)
		if _, err := conn.Write(question); err != nil {
			return err
		}
		if _, err := io.ReadFull(conn, page); err != nil {
			return err
		}
		all.sum += int(page[0]) + int(page[w.answer-1])
		all.bytes += w.answer
	}
	if _, err := conn.Read(page); err != io.EOF {
		return fmt.Errorf("no end: %v", err)
	}
	return nil
}

func run(certs string, connections, clients int, w work) (all counts, err error) {
	pair, err := tls.LoadX509KeyPair(certs+"/chain.pem", certs+"/key.pem")
	if err != nil {
		return all, err
	}
	root, err := os.ReadFile(certs + "/root.pem")
	if err != nil {
		return all, err
	}
	roots := x509.NewCertPool()
	if !roots.AppendCertsFromPEM(root) {
		return all, errors.New("the root is not a certificate")
	}
	// Nobody resumes here, so no ticket is made for it.
	server := &tls.Config{Certificates: []tls.Certificate{pair}, MinVersion: tls.VersionTLS13, CurvePreferences: []tls.CurveID{tls.X25519},
		SessionTicketsDisabled: true}
	client := &tls.Config{RootCAs: roots, ServerName: "server.example.com", MinVersion: tls.VersionTLS13, CurvePreferences: []tls.CurveID{tls.X25519}}
	inside, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		return all, err
	}
	door, err := tls.Listen("tcp", "127.0.0.1:0", server)
	if err != nil {
		return all, err
	}
	served := make(chan error, 2)
	go func() { served <- listen(inside, connections, func(conn net.Conn) error { return answer(conn, w) }) }()
	go func() {
		served <- listen(door, connections, func(conn net.Conn) error { return tunnel(conn, inside.Addr().String()) })
	}()
	type outcome struct {
		counts
		err error
	}
	visiting := make(chan outcome, clients)
	for i := range clients {
		mine := connections / clients
		if i < connections%clients {
			mine++
		}
		go func() {
			one, err := visit(door.Addr().String(), client, mine, w)
			visiting <- outcome{one, err}
		}()
	}
	all.agreed = true
	for range clients {
		one := <-visiting
		if one.err != nil {
			return all, one.err
		}
		all.bytes += one.bytes
		all.sum += one.sum
		all.agreed = all.agreed && one.agreed
	}
	return all, errors.Join(<-served, <-served)
}

func main() {
	args := os.Args[1:]
	if len(args) != 6 {
		fail(2, usage)
	}
	w := work{rounds: number(args[3], 1000000000), request: number(args[4], 16777216), answer: number(args[5], 16777216)}
	all, err := run(args[0], number(args[1], 1000000000), number(args[2], 1000), w)
	if err != nil {
		fail(1, "tunnel:", err)
	}
	fmt.Printf("bytes %d\nsum %d\nTLS 1.3, AES-128-GCM, X25519 %t\n", all.bytes, all.sum, all.agreed)
}
