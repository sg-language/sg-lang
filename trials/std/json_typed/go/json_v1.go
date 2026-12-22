//go:build !v2

package main

import (
	"bytes"
	"encoding/json"
	"io"
)

func unmarshal(text []byte, to any) error { return json.Unmarshal(text, to) }

// The JSON of `value` in `buffer`, `<`, `>` and `&` written as they are, as the others write them.
func marshal(buffer *bytes.Buffer, value any) error {
	encoder := json.NewEncoder(buffer)
	encoder.SetEscapeHTML(false)
	if err := encoder.Encode(value); err != nil {
		return err
	}
	// The end of the line `Encode` writes.
	buffer.Truncate(buffer.Len() - 1)
	return nil
}

// The values of a stream, one at each call, and `io.EOF` after the last.
func values(from io.Reader) func(to any) error { return json.NewDecoder(from).Decode }
