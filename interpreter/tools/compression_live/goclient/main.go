// The client of tools/compression_live/run.sh: Go's net/http asks std.http's HttpServer, which
// compresses its answers (choice 3491), for bodies of text, and opens them with compress/gzip and
// compress/zlib (choice 3493): Go's own way, which asks for gzip and opens it unseen, and asking
// for gzip, for deflate and for neither itself; answered whole, in parts, flushed and not, and in
// parts of a length said first; from no byte to 20 MB. What it opened is held to the server's
// `x-sha256`, the coding and `vary` to what choice 3491 says. A line `ok` for each that holds,
// `FAIL` for each that does not, and 1 at the end when one did not.
//
//	goclient BASE LARGEST
//
// LARGEST is the size of the largest body: 20 MB for the server built, less for the one
// interpreted, whose compression is the interpreter's.
package main

import (
	"compress/gzip"
	"compress/zlib"
	"crypto/sha256"
	"encoding/hex"
	"fmt"
	"io"
	"net/http"
	"os"
	"strconv"
	"strings"
)

type kase struct {
	path string
	size int
	// Whether the server compresses it for a client that takes a coding: a body of a known length
	// under 1 KB it does not.
	packed bool
}

func main() {
	base := os.Args[1]
	largest, err := strconv.Atoi(os.Args[2])
	if err != nil {
		panic(err)
	}
	cases := []kase{}
	for _, size := range []int{0, 1, 1023, 1024, 100_000, largest} {
		cases = append(cases, kase{fmt.Sprintf("/whole?size=%d", size), size, size >= 1024})
	}
	for _, size := range []int{0, 1, 100_000, largest} {
		cases = append(cases, kase{fmt.Sprintf("/parts?size=%d", size), size, true})
		cases = append(cases, kase{fmt.Sprintf("/parts?size=%d&flush=1", size), size, true})
	}
	for _, size := range []int{1023, 1024, 100_000} {
		cases = append(cases, kase{fmt.Sprintf("/length?size=%d", size), size, size >= 1024})
	}
	failed := false
	for _, k := range cases {
		for _, asks := range []string{"go", "gzip", "deflate", "identity"} {
			if err := check(base, k, asks); err != nil {
				fmt.Printf("FAIL %s asking %s: %v\n", k.path, asks, err)
				failed = true
			} else {
				fmt.Printf("ok %s asking %s\n", k.path, asks)
			}
		}
	}
	if err := flushed(base); err != nil {
		fmt.Printf("FAIL /flushed: %v\n", err)
		failed = true
	} else {
		fmt.Println("ok /flushed: what was flushed opened before the rest was written")
	}
	if failed {
		os.Exit(1)
	}
}

func check(base string, k kase, asks string) error {
	request, err := http.NewRequest("GET", base+k.path, nil)
	if err != nil {
		return err
	}
	if asks != "go" {
		request.Header.Set("Accept-Encoding", asks)
	}
	answer, err := http.DefaultClient.Do(request)
	if err != nil {
		return err
	}
	defer answer.Body.Close()
	coding := answer.Header.Get("Content-Encoding")
	var body io.Reader = answer.Body
	want := ""
	if k.packed {
		switch asks {
		case "gzip":
			want = "gzip"
		case "deflate":
			want = "deflate"
		}
	}
	switch {
	case asks == "go":
		// Go asked for gzip and opened it: the header is gone, `Uncompressed` says so.
		if answer.Uncompressed != k.packed {
			return fmt.Errorf("opened by Go: %v", answer.Uncompressed)
		}
	case coding != want:
		return fmt.Errorf("content-encoding %q, not %q", coding, want)
	case coding == "gzip":
		z, err := gzip.NewReader(answer.Body)
		if err != nil {
			return err
		}
		body = z
	case coding == "deflate":
		z, err := zlib.NewReader(answer.Body)
		if err != nil {
			return err
		}
		body = z
	}
	vary := strings.ToLower(strings.Join(answer.Header.Values("Vary"), ","))
	if strings.Contains(vary, "accept-encoding") != k.packed {
		return fmt.Errorf("vary %q", vary)
	}
	sum := sha256.New()
	n, err := io.Copy(sum, body)
	if err != nil {
		return err
	}
	if n != int64(k.size) || hex.EncodeToString(sum.Sum(nil)) != answer.Header.Get("x-sha256") {
		return fmt.Errorf("%d bytes opened, not the text of %d", n, k.size)
	}
	return nil
}

// Reads what the server flushed before it asks for the rest: the server waits for `/open`.
func flushed(base string) error {
	answer, err := http.Get(base + "/flushed")
	if err != nil {
		return err
	}
	defer answer.Body.Close()
	if !answer.Uncompressed {
		return fmt.Errorf("not compressed")
	}
	first := make([]byte, 1100)
	if _, err := io.ReadFull(answer.Body, first); err != nil {
		return err
	}
	open, err := http.Get(base + "/open")
	if err != nil {
		return err
	}
	open.Body.Close()
	rest, err := io.ReadAll(answer.Body)
	if err != nil {
		return err
	}
	if string(rest) != " and the rest, in time" {
		return fmt.Errorf("then %q", rest)
	}
	return nil
}
