// The server of Go's net/http that run.sh points the client of `client.sg` at (choice 3517): HTTP/2
// by prior knowledge on the port given and over TLS with ALPN on the next. `/who` says the version
// of HTTP, the method and the path; `/echo` answers the body after `echo:`; `/big` answers
// 3,000,000 bytes; `/trailers` sends a part and the trailer `grpc-status: 0`; `/slow` waits 100 ms
// and answers as `/who`. Each answer says the connection it came on in `x-connection`.
//
//	goserver <port> <certificate.pem> <key.pem>
package main

import (
	"bytes"
	"fmt"
	"io"
	"net"
	"net/http"
	"os"
	"strconv"
	"time"
)

func main() {
	port, _ := strconv.Atoi(os.Args[1])
	handler := http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("x-connection", r.RemoteAddr)
		switch r.URL.Path {
		case "/echo":
			body, _ := io.ReadAll(r.Body)
			w.Write(append([]byte("echo:"), body...))
		case "/big":
			w.Write(bytes.Repeat([]byte("x"), 3000000))
		case "/trailers":
			w.Header().Set("Trailer", "grpc-status")
			w.Write([]byte("part\n"))
			w.Header().Set("grpc-status", "0")
		default:
			if r.URL.Path == "/slow" {
				time.Sleep(100 * time.Millisecond)
			}
			fmt.Fprintf(w, "%s %s %s", r.Proto, r.Method, r.URL.Path)
		}
	})
	var plain http.Protocols
	plain.SetUnencryptedHTTP2(true)
	alone := &http.Server{Handler: handler, Protocols: &plain}
	secure := &http.Server{Handler: handler}
	first, err := net.Listen("tcp", fmt.Sprintf("127.0.0.1:%d", port))
	if err != nil {
		panic(err)
	}
	second, err := net.Listen("tcp", fmt.Sprintf("127.0.0.1:%d", port+1))
	if err != nil {
		panic(err)
	}
	go alone.Serve(first)
	go secure.ServeTLS(second, os.Args[2], os.Args[3])
	fmt.Println("ready")
	select {}
}
