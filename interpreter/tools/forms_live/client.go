// The client of tools/forms_live/run.sh: Go's url.Values and mime/multipart write forms and bodies of
// parts to SG's HttpServer (choice 3443), with a length and in chunks, and what the server read is
// held to what was sent. Prints one line for each case: "ok <case>" or "FAIL <case>" with the
// difference.
package main

import (
	"bytes"
	"crypto/sha256"
	"encoding/hex"
	"fmt"
	"io"
	"math/rand"
	"mime/multipart"
	"net/http"
	"net/textproto"
	"net/url"
	"os"
	"strings"
)

var base string

type file struct {
	field, name, safe, kind string
	body                    []byte
}

func post(path, kind string, body []byte, chunked bool) (string, error) {
	var reader io.Reader = bytes.NewReader(body)
	if chunked {
		// No length: net/http sends the body in chunks.
		reader = io.MultiReader(bytes.NewReader(body[:len(body)/2]), bytes.NewReader(body[len(body)/2:]))
	}
	req, err := http.NewRequest("POST", base+path, reader)
	if err != nil {
		return "", err
	}
	if chunked {
		req.ContentLength = -1
	}
	req.Header.Set("Content-Type", kind)
	resp, err := http.DefaultClient.Do(req)
	if err != nil {
		return "", err
	}
	defer resp.Body.Close()
	got, err := io.ReadAll(resp.Body)
	if resp.StatusCode != 200 {
		return "", fmt.Errorf("status %d: %s", resp.StatusCode, got)
	}
	return string(got), err
}

func check(name, want, got string, err error) {
	if err != nil {
		fmt.Printf("FAIL %s: %v\n", name, err)
	} else if got != want {
		fmt.Printf("FAIL %s:\nwant:\n%sgot:\n%s", name, want, got)
	} else {
		fmt.Printf("ok %s\n", name)
	}
}

func main() {
	base = os.Args[1]
	random := rand.New(rand.NewSource(7))

	form := url.Values{}
	form.Add("a", "1")
	form.Add("a", "2")
	form.Add("ünicode", "x y&z=é+%")
	form.Add("empty", "")
	// Encode writes the names in order, each name's values in the order added.
	want := "a=1\na=2\nempty=\nünicode=x y&z=é+%\n"
	got, err := post("/form", "application/x-www-form-urlencoded", []byte(form.Encode()), false)
	check("a form of url.Values", want, got, err)
	got, err = post("/form", "application/x-www-form-urlencoded", []byte(form.Encode()), true)
	check("a form of url.Values in chunks", want, got, err)

	big := make([]byte, 20<<20)
	random.Read(big)
	files := []file{
		{"photo", "holiday.jpg", "holiday.jpg", "image/jpeg", big},
		{"doc", `a"b\c.txt`, "c.txt", "application/octet-stream", []byte("quotes and a backslash")},
		{"doc", "résumé.pdf", "résumé.pdf", "application/pdf", make([]byte, 1)},
		{"doc", "../../.bashrc", "_bashrc", "text/plain", []byte("echo")},
		{"doc", "CON.txt", "_CON.txt", "text/plain", []byte{}},
		{"doc", "x\u202egnp.exe", "x_gnp.exe", "image/png", []byte("not a png")},
	}
	for _, boundary := range []string{"", "a'()+_,-./:=? b"} {
		var body bytes.Buffer
		w := multipart.NewWriter(&body)
		if boundary != "" {
			if err := w.SetBoundary(boundary); err != nil {
				panic(err)
			}
		}
		var lines strings.Builder
		_ = w.WriteField("title", "a field, ünicode")
		lines.WriteString(line("title", "-", "-", "-", []byte("a field, ünicode")))
		for _, f := range files {
			header := make(textproto.MIMEHeader)
			header.Set("Content-Disposition", fmt.Sprintf(`form-data; name="%s"; filename="%s"`, f.field, strings.NewReplacer(`\`, `\\`, `"`, `\"`).Replace(f.name)))
			header.Set("Content-Type", f.kind)
			part, err := w.CreatePart(header)
			if err != nil {
				panic(err)
			}
			// Bytes that start the delimiter, then the file.
			near := []byte("\r\n--" + w.Boundary()[:len(w.Boundary())-1])
			part.Write(near)
			part.Write(f.body)
			lines.WriteString(line(f.field, f.name, f.safe, f.kind, append(append([]byte{}, near...), f.body...)))
		}
		w.Close()
		kind := w.FormDataContentType()
		for _, chunked := range []bool{false, true} {
			name := fmt.Sprintf("parts of mime/multipart, boundary %q, chunked %v", w.Boundary(), chunked)
			if boundary == "" {
				name = fmt.Sprintf("parts of mime/multipart, a random boundary, chunked %v", chunked)
			}
			got, err := post("/parts", kind, body.Bytes(), chunked)
			check(name, lines.String(), got, err)
		}
	}
}

func line(field, name, safe, kind string, body []byte) string {
	sum := sha256.Sum256(body)
	return fmt.Sprintf("%s|%s|%s|%s|%d|%s\n", field, name, safe, kind, len(body), hex.EncodeToString(sum[:]))
}
