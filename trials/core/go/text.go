package main

import (
	"bufio"
	"io"
	"math"
)

// newLineScanner reads lines of any length, each without its end, into a buffer that is kept.
func newLineScanner(reader io.Reader) *bufio.Scanner {
	scanner := bufio.NewScanner(reader)
	scanner.Buffer(make([]byte, 64<<10), math.MaxInt)
	return scanner
}

// appendPadded writes number with zeros before it, so that it has at least width digits.
func appendPadded(text []byte, number int64, width int) []byte {
	if number < 0 {
		text = append(text, '-')
		number = -number
	}
	var digits [20]byte
	at := len(digits)
	for number > 0 || len(digits)-at < width {
		at--
		digits[at] = byte('0' + number%10)
		number /= 10
	}
	return append(text, digits[at:]...)
}
