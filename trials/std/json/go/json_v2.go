//go:build v2

package main

import (
	"encoding/json/v2"
	"io"
)

func unmarshal(text []byte, to any) error { return json.Unmarshal(text, to) }

// The JSON of `value` and the end of a line.
func marshal(out io.Writer, value any) error {
	if err := json.MarshalWrite(out, value); err != nil {
		return err
	}
	_, err := io.WriteString(out, "\n")
	return err
}
