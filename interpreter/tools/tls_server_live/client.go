// The clients of Go that run.sh holds the server of HTTPS of std.http to: crypto/tls with each
// group, a version it refuses and a protocol it does not speak, and net/http over a kept
// connection (which offers no protocol of ALPN when it is given its own configuration of TLS), with a
// body of 1 MiB each way. One line for each case.
//
//	go run . address root.pem
package main

import (
	"bytes"
	"crypto/tls"
	"crypto/x509"
	"fmt"
	"io"
	"net/http"
	"os"
)

func main() {
	address, rootFile := os.Args[1], os.Args[2]
	pem, err := os.ReadFile(rootFile)
	if err != nil {
		panic(err)
	}
	roots := x509.NewCertPool()
	roots.AppendCertsFromPEM(pem)
	dial := func(name string, config *tls.Config) {
		config.RootCAs = roots
		if config.ServerName == "" {
			config.ServerName = "localhost"
		}
		conn, err := tls.Dial("tcp", address, config)
		if err != nil {
			fmt.Printf("%s: %v\n", name, err)
			return
		}
		defer conn.Close()
		state := conn.ConnectionState()
		fmt.Printf("%s: %s %s %q\n", name, tls.VersionName(state.Version), tls.CipherSuiteName(state.CipherSuite), state.NegotiatedProtocol)
	}
	dial("X25519", &tls.Config{CurvePreferences: []tls.CurveID{tls.X25519}})
	dial("P-256", &tls.Config{CurvePreferences: []tls.CurveID{tls.CurveP256}})
	dial("P-384", &tls.Config{CurvePreferences: []tls.CurveID{tls.CurveP384}})
	dial("ALPN", &tls.Config{CurvePreferences: []tls.CurveID{tls.X25519}, NextProtos: []string{"h2", "http/1.1"}})
	dial("the RSA certificate", &tls.Config{CurvePreferences: []tls.CurveID{tls.X25519}, ServerName: "rsa.test"})
	dial("the Ed25519 certificate", &tls.Config{CurvePreferences: []tls.CurveID{tls.X25519}, ServerName: "ed.test"})
	dial("TLS 1.2 alone", &tls.Config{MaxVersion: tls.VersionTLS12})
	dial("h2 alone", &tls.Config{NextProtos: []string{"h2"}})

	client := &http.Client{Transport: &http.Transport{TLSClientConfig: &tls.Config{RootCAs: roots, ServerName: "localhost"}}}
	for i := 0; i < 2; i++ {
		answer, err := client.Get("https://" + address + "/info")
		if err != nil {
			fmt.Printf("net/http: %v\n", err)
			return
		}
		body, _ := io.ReadAll(answer.Body)
		answer.Body.Close()
		fmt.Printf("net/http %d: %s %s", i+1, answer.Proto, body)
	}
	sent := make([]byte, 1<<20)
	for i := range sent {
		sent[i] = byte(i % 251)
	}
	answer, err := client.Post("https://"+address+"/echo", "application/octet-stream", bytes.NewReader(sent))
	if err != nil {
		fmt.Printf("net/http, 1 MiB: %v\n", err)
		return
	}
	back, _ := io.ReadAll(answer.Body)
	answer.Body.Close()
	fmt.Printf("net/http, 1 MiB each way: %d bytes back, the same: %v\n", len(back), bytes.Equal(back, sent))
}
