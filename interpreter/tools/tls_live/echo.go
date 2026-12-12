// The server of Go's crypto/tls that run.sh reaches: TLS 1.3 alone or 1.2 alone (the fourth
// argument, 1.3 or 1.2), ALPN h2 and http/1.1, each connection sent back what it sends until the
// client closes, then closed with close_notify.
package main

import (
	"crypto/tls"
	"fmt"
	"io"
	"os"
)

func main() {
	cert, err := tls.LoadX509KeyPair(os.Args[2], os.Args[3])
	if err != nil {
		panic(err)
	}
	version := uint16(tls.VersionTLS13)
	if os.Args[4] == "1.2" {
		version = tls.VersionTLS12
	}
	config := &tls.Config{Certificates: []tls.Certificate{cert}, MinVersion: version, MaxVersion: version, NextProtos: []string{"h2", "http/1.1"}}
	listener, err := tls.Listen("tcp", os.Args[1], config)
	if err != nil {
		panic(err)
	}
	fmt.Println("ready")
	for {
		conn, err := listener.Accept()
		if err != nil {
			panic(err)
		}
		go func(conn *tls.Conn) {
			defer conn.Close()
			_, _ = io.Copy(conn, conn)
		}(conn.(*tls.Conn))
	}
}
