// `tls` in Go, on `crypto/tls` (choices 4042 to 4046, 4334). See ../sg/tls.sg for what it prints.
package main

import (
	"bytes"
	"crypto/tls"
	"crypto/x509"
	"errors"
	"fmt"
	"io"
	"net"
	"os"
	"strconv"
)

const usage = "usage: tls handshakes CERTS COUNT CLIENTS | echo CERTS SIZE CLIENTS ROUNDS | stream CERTS MEGABYTES SIZE CONNECTIONS | " +
	"idle CERTS CONNECTIONS BYTES [ASKED] | refused CERTS COUNT CLIENTS http|protocol"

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
	// Nobody resumes here, so no ticket is made for it.
	return &tls.Config{Certificates: []tls.Certificate{pair}, MinVersion: tls.VersionTLS13, CurvePreferences: []tls.CurveID{tls.X25519},
		SessionTicketsDisabled: true}, err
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
	// All are open before the first one says a word, so that they are open at once; 16 goroutines open them.
	open := make([]*tls.Conn, clients)
	opening := make(chan error, 16)
	for first := range 16 {
		go func() {
			for i := first; i < clients; i += 16 {
				conn, err := tls.Dial("tcp", address, config)
				if err != nil {
					opening <- err
					return
				}
				open[i] = conn
			}
			opening <- nil
		}()
	}
	for range 16 {
		if err := <-opening; err != nil {
			return outcome{err: err}
		}
	}
	asking := make(chan outcome, clients)
	for _, conn := range open {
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

func send(address string, client *tls.Config, pieces, size int) error {
	conn, err := tls.Dial("tcp", address, client)
	if err != nil {
		return err
	}
	defer conn.Close()
	buffer := make([]byte, size)
	for i := range buffer {
		buffer[i] = byte(i*31 + 7)
	}
	for range pieces {
		if _, err := conn.Write(buffer); err != nil {
			return err
		}
	}
	if err := conn.CloseWrite(); err != nil {
		return err
	}
	_, err = io.Copy(io.Discard, conn)
	return err
}

func take(conn net.Conn, size int) outcome {
	defer conn.Close()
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
	return outcome{counts: all}
}

func stream(certs string, megabytes, size, connections int) outcome {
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
	sent := make(chan error, connections)
	taking := make(chan outcome, connections)
	for range connections {
		go func() { sent <- send(listener.Addr().String(), client, megabytes*1048576/size, size) }()
		conn, err := listener.Accept()
		if err != nil {
			return outcome{err: err}
		}
		go func() { taking <- take(conn, size) }()
	}
	served := make(chan error, 1)
	go func() {
		var failed error
		for range connections {
			failed = errors.Join(failed, <-sent)
		}
		served <- failed
	}()
	return gathered(taking, connections, served)
}

// What a client asked for, `size` bytes. The buffer is gone before the connection is silent.
func answer(conn net.Conn, size int) error {
	buffer := bytes.Repeat([]byte{7}, 16384)
	for left := size; left > 0; {
		n, err := conn.Write(buffer[:min(left, len(buffer))])
		if err != nil {
			return err
		}
		left -= n
	}
	return nil
}

// One client: the `asked` bytes of it are answered, and at the next, when all the others have come, it goes.
func hold(conn net.Conn, size, asked int) error {
	defer conn.Close()
	var one [1]byte
	if _, err := conn.Read(one[:]); err != nil {
		return err
	}
	if asked > 1 {
		if err := received(conn, asked-1); err != nil {
			return err
		}
	}
	if err := answer(conn, size); err != nil {
		return err
	}
	_, err := conn.Read(one[:])
	return err
}

func received(conn net.Conn, size int) error {
	buffer := make([]byte, 16384)
	for got := 0; got < size; {
		n, err := conn.Read(buffer)
		if err != nil {
			return err
		}
		got += n
	}
	return nil
}

func openHeld(address string, config *tls.Config, count, size, asked int) (open []*tls.Conn, all counts, err error) {
	all.agreed = true
	hello := bytes.Repeat([]byte{1}, asked)
	for range count {
		conn, err := tls.Dial("tcp", address, config)
		if err != nil {
			return nil, all, err
		}
		if _, err := conn.Write(hello); err != nil {
			return nil, all, err
		}
		if err := received(conn, size); err != nil {
			return nil, all, err
		}
		all.bytes += size
		all.agreed = all.agreed && asMeant(conn)
		open = append(open, conn)
	}
	return open, all, nil
}

func idle(certs string, connections, size, asked int) outcome {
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
	done := make(chan error, connections)
	go func() {
		for range connections {
			conn, err := listener.Accept()
			if err != nil {
				done <- err
				return
			}
			go func() { done <- hold(conn, size, asked) }()
		}
	}()
	type held struct {
		open []*tls.Conn
		outcome
	}
	opening := make(chan held, 16)
	for i := range 16 {
		mine := connections / 16
		if i < connections%16 {
			mine++
		}
		go func() {
			open, all, err := openHeld(listener.Addr().String(), client, mine, size, asked)
			opening <- held{open, outcome{all, err}}
		}()
	}
	all := counts{agreed: true}
	var open []*tls.Conn
	for range 16 {
		one := <-opening
		if one.err != nil {
			return one.outcome
		}
		all.bytes += one.bytes
		all.agreed = all.agreed && one.agreed
		open = append(open, one.open...)
	}
	// All of them are open here, and none has anything to say.
	all.sum = len(open)
	var bye [1]byte
	for _, conn := range open {
		if _, err := conn.Write(bye[:]); err != nil {
			return outcome{err: err}
		}
		if _, err := conn.Read(bye[:]); err != io.EOF {
			return outcome{err: fmt.Errorf("no end: %v", err)}
		}
		conn.Close()
	}
	for range connections {
		if err := <-done; err != nil {
			return outcome{err: err}
		}
	}
	return outcome{counts: all}
}

// Whether the server refused one.
func turnedAway(conn net.Conn) bool {
	defer conn.Close()
	return conn.(*tls.Conn).Handshake() != nil
}

// A request as a browser or a bot sends it to the port of HTTPS, with no TLS; what comes back is read to its end.
func askPlain(address string) error {
	conn, err := net.Dial("tcp", address)
	if err != nil {
		return err
	}
	defer conn.Close()
	if _, err := conn.Write([]byte("GET / HTTP/1.1\r\nHost: server.example.com\r\n\r\n")); err != nil {
		return err
	}
	buffer := make([]byte, 1024)
	for {
		if _, err := conn.Read(buffer); err != nil {
			return nil
		}
	}
}

func askStrange(address string, config *tls.Config) error {
	conn, err := tls.Dial("tcp", address, config)
	if err != nil {
		return nil
	}
	conn.Close()
	return errors.New("it was not refused")
}

func refused(certs string, count, clients int, plain bool) (int, error) {
	server, err := serverConfig(certs)
	if err != nil {
		return 0, err
	}
	server.NextProtos = []string{"http/1.1"}
	client, err := clientConfig(certs)
	if err != nil {
		return 0, err
	}
	client.NextProtos = []string{"acme-tls/1"}
	listener, err := tls.Listen("tcp", "127.0.0.1:0", server)
	if err != nil {
		return 0, err
	}
	turned := make(chan bool, clients)
	failed := make(chan error, clients+1)
	go func() {
		for range count {
			conn, err := listener.Accept()
			if err != nil {
				failed <- err
				return
			}
			go func() { turned <- turnedAway(conn) }()
		}
	}()
	address := listener.Addr().String()
	for i := range clients {
		mine := count / clients
		if i < count%clients {
			mine++
		}
		go func() {
			for range mine {
				var err error
				if plain {
					err = askPlain(address)
				} else {
					err = askStrange(address, client)
				}
				if err != nil {
					failed <- err
					return
				}
			}
			failed <- nil
		}()
	}
	total := 0
	for left, asking := count, clients; left > 0 || asking > 0; {
		select {
		case one := <-turned:
			left--
			if one {
				total++
			}
		case err := <-failed:
			asking--
			if err != nil {
				return 0, err
			}
		}
	}
	return total, nil
}

func main() {
	args := os.Args[1:]
	var result outcome
	switch {
	case len(args) == 4 && args[0] == "handshakes":
		result = handshakes(args[1], number(args[2], 1000000000), number(args[3], 1000))
	case len(args) == 5 && args[0] == "echo":
		result = echo(args[1], number(args[2], 16777216), number(args[3], 10000), number(args[4], 1000000000))
	case len(args) == 5 && args[0] == "stream":
		result = stream(args[1], number(args[2], 1000000), number(args[3], 1048576), number(args[4], 1000))
	case (len(args) == 4 || len(args) == 5) && args[0] == "idle":
		asked := 1
		if len(args) == 5 {
			asked = number(args[4], 1000000)
		}
		result = idle(args[1], number(args[2], 10000), number(args[3], 1000000000), asked)
	case len(args) == 5 && args[0] == "refused" && (args[4] == "http" || args[4] == "protocol"):
		count := number(args[2], 1000000000)
		turned, err := refused(args[1], count, number(args[3], 1000), args[4] == "http")
		if err != nil {
			fail(1, "tls:", err)
		}
		fmt.Printf("connections %d\nrefused %d\n", count, turned)
		return
	default:
		fail(2, usage)
	}
	if result.err != nil {
		fail(1, "tls:", result.err)
	}
	fmt.Printf("bytes %d\nsum %d\nTLS 1.3, AES-128-GCM, X25519 %t\n", result.bytes, result.sum, result.agreed)
}
