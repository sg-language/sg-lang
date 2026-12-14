// The server of tools/forms_live/run.sh for the other way: Go's net/http reading the forms and the
// parts std.http's HttpClient sends (choices 3483 to 3485). `/form` answers each pair of the body,
// one a line, as the hex of its name and of its value, each decoded by url.QueryUnescape in the
// order sent; `/parts` first how the body came ("length N" or "chunks"), then each part as the hex
// of its form name, of its file name and of its type, its length and its SHA-256, as
// mime/multipart reads them. Listens on the address it is given.
package main

import (
	"crypto/sha256"
	"encoding/hex"
	"fmt"
	"io"
	"net/http"
	"net/url"
	"os"
	"strings"
)

func hx(s string) string {
	if s == "" {
		return "-"
	}
	return hex.EncodeToString([]byte(s))
}

func form(w http.ResponseWriter, r *http.Request) {
	if r.Header.Get("Content-Type") != "application/x-www-form-urlencoded" {
		http.Error(w, "type "+r.Header.Get("Content-Type"), 415)
		return
	}
	body, err := io.ReadAll(r.Body)
	if err != nil {
		http.Error(w, err.Error(), 400)
		return
	}
	var out strings.Builder
	if len(body) > 0 {
		for _, pair := range strings.Split(string(body), "&") {
			name, value, _ := strings.Cut(pair, "=")
			n, err1 := url.QueryUnescape(name)
			v, err2 := url.QueryUnescape(value)
			if err1 != nil || err2 != nil {
				http.Error(w, "bad escape in "+pair, 400)
				return
			}
			fmt.Fprintf(&out, "%s %s\n", hx(n), hx(v))
		}
	}
	io.WriteString(w, out.String())
}

func parts(w http.ResponseWriter, r *http.Request) {
	reader, err := r.MultipartReader()
	if err != nil {
		http.Error(w, err.Error(), 415)
		return
	}
	var out strings.Builder
	if r.ContentLength >= 0 {
		fmt.Fprintf(&out, "length %d\n", r.ContentLength)
	} else {
		out.WriteString("chunks\n")
	}
	for {
		part, err := reader.NextRawPart()
		if err == io.EOF {
			break
		}
		if err != nil {
			http.Error(w, err.Error(), 400)
			return
		}
		h := sha256.New()
		n, err := io.Copy(h, part)
		if err != nil {
			http.Error(w, err.Error(), 400)
			return
		}
		fmt.Fprintf(&out, "%s %s %s %d %s\n", hx(part.FormName()), hx(part.FileName()), hx(part.Header.Get("Content-Type")), n, hex.EncodeToString(h.Sum(nil)))
	}
	io.WriteString(w, out.String())
}

func main() {
	http.HandleFunc("/form", form)
	http.HandleFunc("/parts", parts)
	if err := http.ListenAndServe(os.Args[1], nil); err != nil {
		fmt.Println(err)
		os.Exit(1)
	}
}
