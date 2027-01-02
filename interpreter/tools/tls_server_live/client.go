// The clients of Go that run.sh holds the server of HTTPS of std.http to: crypto/tls with each
// group, in TLS 1.3 and 1.2, each suite of 1.2 and each certificate, a protocol it does not speak,
// TLS 1.2 to a server of 1.3 alone, and net/http over a kept connection (which offers no protocol
// of ALPN when it is given its own configuration of TLS), with a body of 1 MiB each way, and over
// TLS 1.2; and coming back by tickets, three connections one after another. One line for each case.
//
//	go run . address address-of-1.3-alone root.pem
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
	address, only13, rootFile := os.Args[1], os.Args[2], os.Args[3]
	pem, err := os.ReadFile(rootFile)
	if err != nil {
		panic(err)
	}
	roots := x509.NewCertPool()
	roots.AppendCertsFromPEM(pem)
	dialTo := func(to string, name string, config *tls.Config) {
		config.RootCAs = roots
		if config.ServerName == "" {
			config.ServerName = "localhost"
		}
		conn, err := tls.Dial("tcp", to, config)
		if err != nil {
			fmt.Printf("%s: %v\n", name, err)
			return
		}
		defer conn.Close()
		state := conn.ConnectionState()
		fmt.Printf("%s: %s %s %q\n", name, tls.VersionName(state.Version), tls.CipherSuiteName(state.CipherSuite), state.NegotiatedProtocol)
	}
	dial := func(name string, config *tls.Config) { dialTo(address, name, config) }
	tls12 := func(config *tls.Config) *tls.Config {
		config.MaxVersion = tls.VersionTLS12
		return config
	}
	dial("X25519", &tls.Config{CurvePreferences: []tls.CurveID{tls.X25519}})
	dial("P-256", &tls.Config{CurvePreferences: []tls.CurveID{tls.CurveP256}})
	dial("P-384", &tls.Config{CurvePreferences: []tls.CurveID{tls.CurveP384}})
	dial("ALPN", &tls.Config{CurvePreferences: []tls.CurveID{tls.X25519}, NextProtos: []string{"h2", "http/1.1"}})
	dial("the RSA certificate", &tls.Config{CurvePreferences: []tls.CurveID{tls.X25519}, ServerName: "rsa.test"})
	dial("the Ed25519 certificate", &tls.Config{CurvePreferences: []tls.CurveID{tls.X25519}, ServerName: "ed.test"})
	dial("h2 alone", &tls.Config{NextProtos: []string{"h2"}})
	// In TLS 1.2 a certificate of ECDSA must be of a curve among the client's groups (RFC 8422):
	// ECDHE over X25519 and P-384 alone is spoken with the certificates of Ed25519 and RSA.
	dial("TLS 1.2, X25519", tls12(&tls.Config{CurvePreferences: []tls.CurveID{tls.X25519}, ServerName: "ed.test"}))
	dial("TLS 1.2, P-256", tls12(&tls.Config{CurvePreferences: []tls.CurveID{tls.CurveP256}}))
	dial("TLS 1.2, P-384", tls12(&tls.Config{CurvePreferences: []tls.CurveID{tls.CurveP384}, ServerName: "rsa.test"}))
	dial("TLS 1.2, AES-256-GCM", tls12(&tls.Config{CipherSuites: []uint16{tls.TLS_ECDHE_ECDSA_WITH_AES_256_GCM_SHA384}}))
	dial("TLS 1.2, ChaCha20-Poly1305", tls12(&tls.Config{CipherSuites: []uint16{tls.TLS_ECDHE_ECDSA_WITH_CHACHA20_POLY1305_SHA256}}))
	dial("TLS 1.2, ALPN", tls12(&tls.Config{NextProtos: []string{"h2", "http/1.1"}}))
	dial("TLS 1.2, the RSA certificate", tls12(&tls.Config{ServerName: "rsa.test"}))
	dial("TLS 1.2, the RSA certificate, ChaCha20-Poly1305", tls12(&tls.Config{ServerName: "rsa.test", CipherSuites: []uint16{tls.TLS_ECDHE_RSA_WITH_CHACHA20_POLY1305_SHA256}}))
	dial("TLS 1.2, the Ed25519 certificate", tls12(&tls.Config{ServerName: "ed.test"}))
	comesBack := func(name string, config *tls.Config) {
		config.RootCAs = roots
		config.ServerName = "localhost"
		config.ClientSessionCache = tls.NewLRUClientSessionCache(4)
		fmt.Printf("%s:", name)
		for i := 0; i < 3; i++ {
			conn, err := tls.Dial("tcp", address, config)
			if err != nil {
				fmt.Printf(" %v\n", err)
				return
			}
			// Go takes the tickets in as it reads.
			fmt.Fprintf(conn, "GET /info HTTP/1.1\r\nhost: localhost\r\nconnection: close\r\n\r\n")
			_, err = io.ReadAll(conn)
			fmt.Printf(" %v", conn.ConnectionState().DidResume)
			if err != nil {
				fmt.Printf(" (%v)", err)
			}
			conn.Close()
		}
		fmt.Println()
	}
	comesBack("back by tickets", &tls.Config{})
	comesBack("back by tickets, tried again", &tls.Config{CurvePreferences: []tls.CurveID{tls.X25519MLKEM768, tls.CurveP384}})
	comesBack("back by tickets, TLS 1.2", tls12(&tls.Config{}))
	dialTo(only13, "TLS 1.2 to a server of 1.3 alone", tls12(&tls.Config{}))
	dialTo(only13, "TLS 1.3 to a server of 1.3 alone", &tls.Config{})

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
	old := &http.Client{Transport: &http.Transport{TLSClientConfig: &tls.Config{RootCAs: roots, ServerName: "localhost", MaxVersion: tls.VersionTLS12}}}
	answer, err := old.Get("https://" + address + "/info")
	if err != nil {
		fmt.Printf("net/http, TLS 1.2: %v\n", err)
		return
	}
	body, _ := io.ReadAll(answer.Body)
	answer.Body.Close()
	fmt.Printf("net/http, TLS 1.2: %s %s", answer.Proto, body)
	sent := make([]byte, 1<<20)
	for i := range sent {
		sent[i] = byte(i % 251)
	}
	answer, err = client.Post("https://"+address+"/echo", "application/octet-stream", bytes.NewReader(sent))
	if err != nil {
		fmt.Printf("net/http, 1 MiB: %v\n", err)
		return
	}
	back, _ := io.ReadAll(answer.Body)
	answer.Body.Close()
	fmt.Printf("net/http, 1 MiB each way: %d bytes back, the same: %v\n", len(back), bytes.Equal(back, sent))
}
