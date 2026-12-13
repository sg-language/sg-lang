// The server of Go's net/http that run.sh reaches over HTTPS (choice 3422), with an idle time of
// 300 ms: `/who` says the client's address, the version of HTTP and the protocol ALPN chose;
// `/chunked` writes its body in three chunks; `/until-close` and `/cut` answer with no length, the
// body ended by the close, the first with close_notify and the second without it; `/length-cut`
// answers with a length, then closes without close_notify.
package main

import (
	"crypto/tls"
	"fmt"
	"net"
	"net/http"
	"os"
	"time"
)

func main() {
	cert, err := tls.LoadX509KeyPair(os.Args[2], os.Args[3])
	if err != nil {
		panic(err)
	}
	mux := http.NewServeMux()
	mux.HandleFunc("/who", func(w http.ResponseWriter, r *http.Request) {
		fmt.Fprintf(w, "%s %s %s", r.RemoteAddr, r.Proto, r.TLS.NegotiatedProtocol)
	})
	mux.HandleFunc("/chunked", func(w http.ResponseWriter, r *http.Request) {
		for i := 0; i < 3; i++ {
			fmt.Fprintf(w, "part %d;", i)
			w.(http.Flusher).Flush()
		}
	})
	mux.HandleFunc("/until-close", hijacked("HTTP/1.1 200 OK\r\n\r\nall of the body", true))
	mux.HandleFunc("/cut", hijacked("HTTP/1.1 200 OK\r\n\r\nall of the body", false))
	mux.HandleFunc("/length-cut", hijacked("HTTP/1.1 200 OK\r\nContent-Length: 15\r\n\r\nall of the body", false))
	server := &http.Server{Handler: mux, IdleTimeout: 300 * time.Millisecond, TLSConfig: &tls.Config{Certificates: []tls.Certificate{cert}}}
	listener, err := net.Listen("tcp", os.Args[1])
	if err != nil {
		panic(err)
	}
	fmt.Println("ready")
	panic(server.ServeTLS(listener, "", ""))
}

// Writes `answer` itself, then closes the connection: with close_notify, or the TCP under it alone.
func hijacked(answer string, notify bool) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		conn, out, err := w.(http.Hijacker).Hijack()
		if err != nil {
			panic(err)
		}
		_, _ = out.WriteString(answer)
		_ = out.Flush()
		if notify {
			_ = conn.Close()
		} else {
			_ = conn.(*tls.Conn).NetConn().Close()
		}
	}
}
