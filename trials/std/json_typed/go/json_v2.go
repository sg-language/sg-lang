//go:build v2

package main

import (
	"bytes"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"io"
)

func unmarshal(text []byte, to any) error { return json.Unmarshal(text, to) }

func marshal(buffer *bytes.Buffer, value any) error { return json.MarshalWrite(buffer, value) }

// The values of a stream, one at each call, and `io.EOF` after the last.
func values(from io.Reader) func(to any) error {
	decoder := jsontext.NewDecoder(from)
	return func(to any) error { return json.UnmarshalDecode(decoder, to) }
}
