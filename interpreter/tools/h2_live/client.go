// The client of Go's net/http that run.sh points at the server of `server.sg` (choices 3509 to
// 3518): HTTP/2 by prior knowledge on the listener of HTTP/2 alone and on the one of both, and over
// TLS with ALPN; a line for each case.
//
//	client <port> <root.pem>
package main

import (
	"bytes"
	"crypto/tls"
	"crypto/x509"
	"fmt"
	"io"
	"net/http"
	"os"
	"strconv"
	"sync"
)

func main() {
	port, _ := strconv.Atoi(os.Args[1])
	root, err := os.ReadFile(os.Args[2])
	if err != nil {
		panic(err)
	}
	roots := x509.NewCertPool()
	roots.AppendCertsFromPEM(root)

	var plain http.Protocols
	plain.SetUnencryptedHTTP2(true)
	h2c := &http.Client{Transport: &http.Transport{Protocols: &plain}}
	secure := &http.Client{Transport: &http.Transport{TLSClientConfig: &tls.Config{RootCAs: roots}, ForceAttemptHTTP2: true}}

	for _, c := range []struct {
		name   string
		client *http.Client
		base   string
	}{
		{"prior knowledge, HTTP/2 alone", h2c, fmt.Sprintf("http://127.0.0.1:%d", port+1)},
		{"prior knowledge, both", h2c, fmt.Sprintf("http://127.0.0.1:%d", port)},
		{"TLS with ALPN", secure, fmt.Sprintf("https://localhost:%d", port+2)},
	} {
		fmt.Printf("%s:\n", c.name)
		run(c.client, c.base)
	}
}

func run(client *http.Client, base string) {
	answer, err := client.Get(base + "/who")
	if err != nil {
		fmt.Printf("  who: %v\n", err)
		return
	}
	who, _ := io.ReadAll(answer.Body)
	answer.Body.Close()
	fmt.Printf("  who: %s, %s\n", answer.Proto, who)

	sent := bytes.Repeat([]byte("0123456789"), 100000)
	answer, err = client.Post(base+"/echo", "application/octet-stream", bytes.NewReader(sent))
	if err != nil {
		fmt.Printf("  echo: %v\n", err)
		return
	}
	echoed, _ := io.ReadAll(answer.Body)
	answer.Body.Close()
	fmt.Printf("  echo of 1,000,000 bytes: %v\n", bytes.Equal(echoed, append([]byte("echo:"), sent...)))

	answer, err = client.Get(base + "/big")
	if err != nil {
		fmt.Printf("  big: %v\n", err)
		return
	}
	big, _ := io.ReadAll(answer.Body)
	answer.Body.Close()
	fmt.Printf("  big: %d bytes\n", len(big))

	answer, err = client.Get(base + "/trailers")
	if err != nil {
		fmt.Printf("  trailers: %v\n", err)
		return
	}
	part, _ := io.ReadAll(answer.Body)
	answer.Body.Close()
	fmt.Printf("  trailers: %q, grpc-status %q\n", part, answer.Trailer.Get("grpc-status"))

	// Fifty requests at once, on the connection the client holds.
	var wait sync.WaitGroup
	var lock sync.Mutex
	good := 0
	for i := 0; i < 50; i++ {
		wait.Add(1)
		go func(i int) {
			defer wait.Done()
			answer, err := client.Get(fmt.Sprintf("%s/at/%d", base, i))
			if err != nil {
				return
			}
			text, _ := io.ReadAll(answer.Body)
			answer.Body.Close()
			if string(text) == fmt.Sprintf("HTTP/2.0 GET /at/%d", i) {
				lock.Lock()
				good++
				lock.Unlock()
			}
		}(i)
	}
	wait.Wait()
	fmt.Printf("  50 at once: %d answered\n", good)
}
