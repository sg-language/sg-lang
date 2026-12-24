//go:build v2

package main

import (
	"bytes"
	"encoding/json/v2"
)

func unmarshal(text []byte, to any) error { return json.Unmarshal(text, to) }

func marshal(buffer *bytes.Buffer, value any) error { return json.MarshalWrite(buffer, value) }
