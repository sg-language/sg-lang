//go:build !v2

package main

import (
	"encoding/json"
	"io"
)

func unmarshal(text []byte, to any) error { return json.Unmarshal(text, to) }

// The JSON of `value` and the end of a line, `<`, `>` and `&` written as they are, as the others write them.
func marshal(out io.Writer, value any) error {
	encoder := json.NewEncoder(out)
	encoder.SetEscapeHTML(false)
	return encoder.Encode(value)
}
