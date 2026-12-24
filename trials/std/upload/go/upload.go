// `upload` in Go, on `archive/zip`, `compress/gzip`, `crypto/hmac`, `crypto/rand` and `log/slog`, or, built with the tag
// `fast`, on `klauspost/compress` and `zap` with its buffer (choice 4320). See ../sg/upload.sg for what it does and prints.
// What opens, compresses and logs is in with_std.go and with_fast.go.
package main

import (
	"bufio"
	"bytes"
	"crypto/hmac"
	"crypto/rand"
	"crypto/sha256"
	"encoding/binary"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"hash"
	"os"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
	"unicode/utf8"
)

const (
	mostEntries  = 1000
	mostUnpacked = 50_000_000
	textName     = "word/document.xml"
)

type request struct {
	signature string
	body      []byte
}

// Why an upload is refused.
type refusal struct {
	status int
	why    string
}

var (
	notSigned = &refusal{401, "the signature is not that of the body"}
	notWhole  = &refusal{400, "the body is not a whole archive"}
	leadsOut  = &refusal{400, "a name in the archive leads out of it"}
	tooMany   = &refusal{413, "the archive has too many entries"}
	tooLarge  = &refusal{413, "the archive opens into too much"}
	noText    = &refusal{422, "the archive has no text"}
	notText   = &refusal{400, "the text is not one"}
)

type entry struct {
	Name string `json:"name"`
	Size uint64 `json:"size"`
}

type kept struct {
	Name    string  `json:"name"`
	Link    string  `json:"link"`
	Bytes   int     `json:"bytes"`
	Text    int     `json:"text"`
	Entries []entry `json:"entries"`
}

type problem struct {
	Status int    `json:"status"`
	Error  string `json:"error"`
}

type answer struct {
	status, entries, text int
	id                    uint64
	packed                []byte
}

// The service. What the library can begin again is kept from one upload to the next: the keyed hash, the compressor and what
// it writes into.
type service struct {
	log    logger
	mac    hash.Hash
	packer *gzipWriter
	packed bytes.Buffer
}

// Whether the signature is that of the body under the key.
func (s *service) isSigned(signature string, body []byte) bool {
	digits, found := strings.CutPrefix(signature, "sha256=")
	sent, err := hex.DecodeString(digits)
	if !found || err != nil {
		return false
	}
	s.mac.Reset()
	s.mac.Write(body)
	return hmac.Equal(s.mac.Sum(nil), sent)
}

// What is in the archive a body is, and the bytes of its text, or why it is no document.
func documentOf(body []byte) ([]entry, []byte, *refusal) {
	archive, err := newReader(bytes.NewReader(body), int64(len(body)))
	if err != nil {
		return nil, nil, notWhole
	}
	if len(archive.File) > mostEntries {
		return nil, nil, tooMany
	}
	entries := make([]entry, len(archive.File))
	var text *archiveFile
	unpacked := uint64(0)
	for i, file := range archive.File {
		// The library lets such a name through, and says to look at it.
		if !filepath.IsLocal(file.Name) || strings.Contains(file.Name, `\`) {
			return nil, nil, leadsOut
		}
		unpacked += file.UncompressedSize64
		if unpacked > mostUnpacked {
			return nil, nil, tooLarge
		}
		if file.Name == textName {
			text = file
		}
		entries[i] = entry{file.Name, file.UncompressedSize64}
	}
	if text == nil {
		return nil, nil, noText
	}
	source, err := text.Open()
	if err != nil {
		return nil, nil, notWhole
	}
	defer source.Close()
	held := bytes.NewBuffer(make([]byte, 0, text.UncompressedSize64+bytes.MinRead))
	if _, err := held.ReadFrom(source); err != nil {
		return nil, nil, notWhole
	}
	if !utf8.Valid(held.Bytes()) {
		return nil, nil, notText
	}
	return entries, held.Bytes(), nil
}

// The JSON of a value in gzip. It is good until the next one is made.
func (s *service) compressed(value any) []byte {
	text, err := json.Marshal(value)
	if err != nil {
		panic(err)
	}
	s.packed.Reset()
	s.packer.Reset(&s.packed)
	if _, err := s.packer.Write(text); err != nil {
		panic(err)
	}
	if err := s.packer.Close(); err != nil {
		panic(err)
	}
	return s.packed.Bytes()
}

func (s *service) refused(upload int, r *refusal, size int, name string) answer {
	s.log.told(upload, r.status, r.why, size, 0, name)
	return answer{status: r.status, packed: s.compressed(&problem{r.status, r.why})}
}

func (s *service) answered(upload int, signature string, body []byte) answer {
	if !s.isSigned(signature, body) {
		return s.refused(upload, notSigned, len(body), "")
	}
	sum := sha256.Sum256(body)
	name := hex.EncodeToString(sum[:])
	entries, text, why := documentOf(body)
	if why != nil {
		return s.refused(upload, why, len(body), name)
	}
	var token [32]byte
	rand.Read(token[:])
	s.log.told(upload, 201, "kept", len(body), len(entries), name)
	return answer{201, len(entries), len(text), binary.BigEndian.Uint64(sum[:8]), s.compressed(&kept{
		Name: name, Link: "https://files.example.com/d/" + hex.EncodeToString(token[:]), Bytes: len(body), Text: len(text), Entries: entries,
	})}
}

func inboxOf(folder string) (key []byte, requests []request, err error) {
	if key, err = os.ReadFile(filepath.Join(folder, "key")); err != nil {
		return nil, nil, err
	}
	list, err := os.Open(filepath.Join(folder, "requests.txt"))
	if err != nil {
		return nil, nil, err
	}
	defer list.Close()
	bodies := map[string][]byte{}
	lines := bufio.NewScanner(list)
	for lines.Scan() {
		signature, name, found := strings.Cut(lines.Text(), " ")
		if !found {
			return nil, nil, errors.New("a line of requests.txt names no body")
		}
		if bodies[name] == nil {
			if bodies[name], err = os.ReadFile(filepath.Join(folder, name)); err != nil {
				return nil, nil, err
			}
		}
		requests = append(requests, request{signature, bodies[name]})
	}
	if len(requests) == 0 && lines.Err() == nil {
		return nil, nil, errors.New("no uploads")
	}
	return key, requests, lines.Err()
}

func main() {
	count := -1
	if len(os.Args) == 3 {
		if n, err := strconv.Atoi(os.Args[1]); err == nil {
			count = n
		}
	}
	if count < 0 {
		fmt.Fprintln(os.Stderr, "usage: upload COUNT FOLDER")
		os.Exit(2)
	}
	key, requests, err := inboxOf(os.Args[2])
	if err != nil {
		fmt.Fprintf(os.Stderr, "upload: %s: %v\n", os.Args[2], err)
		os.Exit(1)
	}
	packer, err := newGzipWriter(nil, 6)
	if err != nil {
		panic(err)
	}
	s := &service{log: newLogger(), mac: hmac.New(sha256.New, key), packer: packer}
	defer s.log.end()
	statuses := [5]int{201, 400, 401, 413, 422}
	var answers [5]int
	entries, text, ids, size := 0, 0, uint64(0), 0
	for upload := range count {
		r := &requests[upload%len(requests)]
		// Received: a body is bytes of its own, as a server reads it from a connection.
		a := s.answered(upload, r.signature, bytes.Clone(r.body))
		answers[slices.Index(statuses[:], a.status)]++
		entries += a.entries
		text += a.text
		ids += a.id
		size += int(binary.LittleEndian.Uint32(a.packed[len(a.packed)-4:]))
	}
	for k, status := range statuses {
		fmt.Println(status, answers[k])
	}
	fmt.Printf("entries %d\ntext %d\nnames %016x\nanswers %d\n", entries, text, ids, size)
}
