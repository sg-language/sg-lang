// Package depot holds what the server and the client of `depot` in Go share: the generator, and
// the safe name of a file, as ../../README.md describes them.
package depot

import "strings"

// Generator is SplitMix64; each number gives eight bytes, the low one first, and a Fill takes up
// where the one before stopped.
type Generator struct {
	state uint64
	word  uint64
	left  int
}

// NewGenerator starts the generator at seed.
func NewGenerator(seed uint64) *Generator {
	return &Generator{state: seed}
}

// Fill writes the next bytes into buf.
func (g *Generator) Fill(buf []byte) {
	for i := range buf {
		if g.left == 0 {
			g.state += 0x9E3779B97F4A7C15
			z := g.state
			z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9
			z = (z ^ (z >> 27)) * 0x94D049BB133111EB
			g.word = z ^ (z >> 31)
			g.left = 8
		}
		buf[i] = byte(g.word)
		g.word >>= 8
		g.left--
	}
}

func unsafeInName(c rune) bool {
	if c < 32 || (c >= 127 && c < 160) || strings.ContainsRune(`<>:"|?*`, c) {
		return true
	}
	return c == 0x061C || c == 0x200E || c == 0x200F || (c >= 0x2028 && c <= 0x202E) || (c >= 0x2066 && c <= 0x2069) || c == 0xFEFF
}

// cut cuts the name to most bytes, not within a character, then takes the dots and spaces at its end away.
func cut(name string, most int) string {
	if len(name) > most {
		end := most
		for end > 0 && name[end]&0xC0 == 0x80 {
			end--
		}
		name = name[:end]
	}
	return strings.TrimRight(name, ". ")
}

func isDevice(part string) bool {
	base := part
	if dot := strings.IndexByte(part, '.'); dot >= 0 {
		base = part[:dot]
	}
	base = strings.TrimRight(base, " ")
	for _, device := range []string{"CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"} {
		if strings.EqualFold(base, device) {
			return true
		}
	}
	if len(base) < 3 || !(strings.EqualFold(base[:3], "COM") || strings.EqualFold(base[:3], "LPT")) {
		return false
	}
	tail := base[3:]
	return (len(tail) == 1 && tail[0] >= '0' && tail[0] <= '9') || tail == "¹" || tail == "²" || tail == "³"
}

func staysInside(part string) bool {
	if part == "" || strings.HasSuffix(part, ".") || strings.HasSuffix(part, " ") {
		return false
	}
	for _, c := range part {
		if c < 32 || (c >= 127 && c < 160) {
			return false
		}
	}
	return !isDevice(part)
}

// SafeFileName is the name a client sent made a safe name of one file; "" and false when nothing is left.
func SafeFileName(name string) (string, bool) {
	if at := strings.LastIndexAny(name, `/\`); at >= 0 {
		name = name[at+1:]
	}
	var out strings.Builder
	for _, c := range name {
		if unsafeInName(c) {
			out.WriteByte('_')
		} else {
			out.WriteRune(c)
		}
	}
	safe := cut(out.String(), 255)
	if safe == "" {
		return "", false
	}
	if safe[0] == '.' {
		safe = "_" + safe[1:]
	}
	if !staysInside(safe) {
		device := cut("_"+safe, 255)
		if !staysInside(device) {
			return "", false
		}
		return device, true
	}
	return safe, true
}
