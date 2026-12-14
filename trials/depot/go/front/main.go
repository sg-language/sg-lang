// The front of TLS (choice 3467): it takes HTTPS on a port and hands each connection's bytes, as
// they are, to a server of `depot` on another, so that the nine pairs run over HTTPS though SG has
// no server of TLS yet. Its root is made when it starts and written to a file, for the clients to
// trust; its certificate is for 127.0.0.1.
//
//	front PORT BACKEND CA
//
// It ends at SIGTERM or Ctrl-C. A connection the server closes is closed with close_notify, one it
// resets is reset, and a client that closes its side has the server's side closed too.
package main

import (
	"crypto/tls"
	"fmt"
	"io"
	"net"
	"os"
	"os/signal"
	"syscall"

	"depot/depot"
)

func main() {
	if len(os.Args) != 4 {
		fmt.Fprintln(os.Stderr, "usage: front PORT BACKEND CA")
		os.Exit(2)
	}
	authority := depot.NewAuthority("depot front")
	if err := os.WriteFile(os.Args[3], authority.PEM(), 0o644); err != nil {
		fmt.Fprintln(os.Stderr, "front:", err)
		os.Exit(1)
	}
	config := &tls.Config{Certificates: []tls.Certificate{authority.Issue(depot.LocalLeaf())}}
	listener, err := tls.Listen("tcp", "127.0.0.1:"+os.Args[1], config)
	if err != nil {
		fmt.Fprintln(os.Stderr, "front:", err)
		os.Exit(1)
	}
	backend := "127.0.0.1:" + os.Args[2]
	go func() {
		signals := make(chan os.Signal, 1)
		signal.Notify(signals, syscall.SIGTERM, os.Interrupt)
		<-signals
		os.Exit(0)
	}()
	for {
		conn, err := listener.Accept()
		if err != nil {
			continue
		}
		go pass(conn.(*tls.Conn), backend)
	}
}

func pass(client *tls.Conn, backend string) {
	defer client.Close()
	if err := client.Handshake(); err != nil {
		return
	}
	conn, err := net.Dial("tcp", backend)
	if err != nil {
		reset(client)
		return
	}
	server := conn.(*net.TCPConn)
	defer server.Close()
	done := make(chan struct{})
	go func() {
		// What the client sends, to the server; its end closes the server's side for writing.
		if _, err := io.Copy(server, client); err != nil {
			server.SetLinger(0)
			server.Close()
		} else {
			server.CloseWrite()
		}
		close(done)
	}()
	// What the server answers, to the client: a reset is passed on as one.
	if _, err := io.Copy(client, server); err != nil {
		reset(client)
	} else {
		client.CloseWrite()
	}
	<-done
}

// reset ends a connection of TLS with a reset of TCP, no close_notify sent.
func reset(client *tls.Conn) {
	if tcp, ok := client.NetConn().(*net.TCPConn); ok {
		tcp.SetLinger(0)
		tcp.Close()
	}
}
