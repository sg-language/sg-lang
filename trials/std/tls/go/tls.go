// `tls` in Go, on `crypto/tls` (choices 4042 to 4046). See ../sg/tls.sg for what it prints.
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

const usage = "usage: tls handshakes CERTS COUNT CLIENTS | echo CERTS SIZE CLIENTS ROUNDS | stream CERTS MEGABYTES SIZE"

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

type counts struct {
	bytes, sum int
	agreed     bool
}

type outcome struct {
	counts
	err error
}

func serverConfig(certs string) (*tls.Config, error) {
	pair, err := tls.LoadX509KeyPair(certs+"/chain.pem", certs+"/key.pem")
	return &tls.Config{Certificates: []tls.Certificate{pair}, MinVersion: tls.VersionTLS13, CurvePreferences: []tls.CurveID{tls.X25519}}, err
}

func clientConfig(certs string) (*tls.Config, error) {
	text, err := os.ReadFile(certs + "/root.pem")
	if err != nil {
		return nil, err
	}
	roots := x509.NewCertPool()
	if !roots.AppendCertsFromPEM(text) {
		return nil, errors.New("the root is not a certificate")
	}
	return &tls.Config{RootCAs: roots, ServerName: "server.example.com", MinVersion: tls.VersionTLS13, CurvePreferences: []tls.CurveID{tls.X25519}}, nil
}

func asMeant(conn *tls.Conn) bool {
	state := conn.ConnectionState()
	return state.Version == tls.VersionTLS13 && state.CipherSuite == tls.TLS_AES_128_GCM_SHA256 && state.CurveID == tls.X25519
}

func echoBack(conn net.Conn, size, total int) error {
	defer conn.Close()
	buffer := make([]byte, size)
	for left := total; left > 0; {
		n, err := conn.Read(buffer)
		if err != nil {
			return err
		}
		if _, err := conn.Write(buffer[:n]); err != nil {
			return err
		}
		left -= n
	}
	return nil
}

func serve(listener net.Listener, connections, size, rounds int) error {
	done := make(chan error, connections)
	for range connections {
		conn, err := listener.Accept()
		if err != nil {
			return err
		}
		go func() { done <- echoBack(conn, size, size*rounds) }()
	}
	for range connections {
		if err := <-done; err != nil {
			return err
		}
	}
	return nil
}

func ask(conn *tls.Conn, size, rounds int) outcome {
	defer conn.Close()
	message := make([]byte, size)
	for i := range message {
		message[i] = 7
	}
	back := make([]byte, size)
	all := counts{agreed: asMeant(conn)}
	for round := range rounds {
		message[size-1] = byte(round)
		if _, err := conn.Write(message); err != nil {
			return outcome{err: err}
		}
		if _, err := io.ReadFull(conn, back); err != nil {
			return outcome{err: err}
		}
		all.sum += int(back[size-1])
		all.bytes += size
	}
	if _, err := conn.Read(back); err != io.EOF {
		return outcome{err: fmt.Errorf("no end: %v", err)}
	}
	return outcome{counts: all}
}

// The server on a port of its own, and what its clients are given.
func started(certs string, connections, size, rounds int) (address string, client *tls.Config, served chan error, err error) {
	server, err := serverConfig(certs)
	if err != nil {
		return
	}
	if client, err = clientConfig(certs); err != nil {
		return
	}
	listener, err := tls.Listen("tcp", "127.0.0.1:0", server)
	if err != nil {
		return
	}
	served = make(chan error, 1)
	go func() { served <- serve(listener, connections, size, rounds) }()
	return listener.Addr().String(), client, served, nil
}

func gathered(asking chan outcome, clients int, served chan error) outcome {
	all := counts{agreed: true}
	for range clients {
		one := <-asking
		if one.err != nil {
			return one
		}
		all.bytes += one.bytes
		all.sum += one.sum
		all.agreed = all.agreed && one.agreed
	}
	return outcome{all, <-served}
}

func echo(certs string, size, clients, rounds int) outcome {
	address, config, served, err := started(certs, clients, size, rounds)
	if err != nil {
		return outcome{err: err}
	}
	asking := make(chan outcome, clients)
	for range clients {
		conn, err := tls.Dial("tcp", address, config)
		if err != nil {
			return outcome{err: err}
		}
		go func() { asking <- ask(conn, size, rounds) }()
	}
	return gathered(asking, clients, served)
}

func handshakes(certs string, count, clients int) outcome {
	address, config, served, err := started(certs, count, 1, 1)
	if err != nil {
		return outcome{err: err}
	}
	asking := make(chan outcome, clients)
	for i := range clients {
		mine := count / clients
		if i < count%clients {
			mine++
		}
		go func() {
			all := counts{agreed: true}
			for range mine {
				conn, err := tls.Dial("tcp", address, config)
				if err != nil {
					asking <- outcome{err: err}
					return
				}
				one := ask(conn, 1, 1)
				if one.err != nil {
					asking <- one
					return
				}
				all.bytes += one.bytes
				all.agreed = all.agreed && one.agreed
			}
			asking <- outcome{counts: all}
		}()
	}
	return gathered(asking, clients, served)
}

func stream(certs string, megabytes, size int) outcome {
	server, err := serverConfig(certs)
	if err != nil {
		return outcome{err: err}
	}
	client, err := clientConfig(certs)
	if err != nil {
		return outcome{err: err}
	}
	listener, err := tls.Listen("tcp", "127.0.0.1:0", server)
	if err != nil {
		return outcome{err: err}
	}
	sent := make(chan error, 1)
	go func() {
		conn, err := tls.Dial("tcp", listener.Addr().String(), client)
		if err != nil {
			sent <- err
			return
		}
		buffer := make([]byte, size)
		for i := range buffer {
			buffer[i] = byte(i*31 + 7)
		}
		for range megabytes * 1048576 / size {
			if _, err := conn.Write(buffer); err != nil {
				sent <- err
				return
			}
		}
		if err := conn.CloseWrite(); err != nil {
			sent <- err
			return
		}
		if _, err := io.Copy(io.Discard, conn); err != nil {
			sent <- err
			return
		}
		sent <- conn.Close()
	}()
	conn, err := listener.Accept()
	if err != nil {
		return outcome{err: err}
	}
	buffer := make([]byte, size)
	all := counts{}
	for {
		n, err := conn.Read(buffer)
		for at := (64 - all.bytes%64) % 64; at < n; at += 64 {
			all.sum += int(buffer[at])
		}
		all.bytes += n
		if err == io.EOF {
			break
		}
		if err != nil {
			return outcome{err: err}
		}
	}
	all.agreed = asMeant(conn.(*tls.Conn))
	if err := conn.Close(); err != nil {
		return outcome{err: err}
	}
	return outcome{all, <-sent}
}

func main() {
	args := os.Args[1:]
	var result outcome
	switch {
	case len(args) == 4 && args[0] == "handshakes":
		result = handshakes(args[1], number(args[2], 1000000000), number(args[3], 1000))
	case len(args) == 5 && args[0] == "echo":
		result = echo(args[1], number(args[2], 16777216), number(args[3], 10000), number(args[4], 1000000000))
	case len(args) == 4 && args[0] == "stream" && 1048576%number(args[3], 1048576) == 0:
		result = stream(args[1], number(args[2], 1000000), number(args[3], 1048576))
	default:
		fail(2, usage)
	}
	if result.err != nil {
		fail(1, "tls:", result.err)
	}
	fmt.Printf("bytes %d\nsum %d\nTLS 1.3, AES-128-GCM, X25519 %t\n", result.bytes, result.sum, result.agreed)
}
