package main

import (
	"bufio"
	"encoding/csv"
	"fmt"
	"io"
	"os"
	"strconv"
)

// appendEscaped writes text as html.EscapeString does.
func appendEscaped(row []byte, text string) []byte {
	from := 0
	for i := range len(text) {
		var escape string
		switch text[i] {
		case '&':
			escape = "&amp;"
		case '<':
			escape = "&lt;"
		case '>':
			escape = "&gt;"
		case '"':
			escape = "&#34;"
		case '\'':
			escape = "&#39;"
		default:
			continue
		}
		row = append(row, text[from:i]...)
		row = append(row, escape...)
		from = i + 1
	}
	return append(row, text[from:]...)
}

func appendAmount(row []byte, cents int64) []byte {
	row = strconv.AppendInt(row, cents/100, 10)
	row = append(row, '.')
	return appendPadded(row, cents%100, 2)
}

// page writes CSV, `id,name,city,cents,note`, as a table of HTML.
func page(out *bufio.Writer, name string) error {
	file, err := os.Open(name)
	if err != nil {
		return err
	}
	defer file.Close()
	reader := csv.NewReader(bufio.NewReaderSize(file, 64<<10))
	reader.FieldsPerRecord = -1
	reader.ReuseRecord = true
	rows, wrong, total := 0, 0, int64(0)
	row := make([]byte, 0, 1024)
	out.WriteString("<table>\n")
	for {
		fields, err := reader.Read()
		if err == io.EOF {
			break
		}
		if err != nil {
			return fmt.Errorf("%s: %w", name, err)
		}
		if len(fields) != 5 {
			wrong++
			continue
		}
		cents, err := strconv.ParseInt(fields[3], 10, 64)
		if err != nil {
			wrong++
			continue
		}
		rows++
		total += cents
		row = append(row[:0], `<tr id="`...)
		row = append(row, fields[0]...)
		row = append(row, `"><td>`...)
		row = appendEscaped(row, fields[1])
		row = append(row, "</td><td>"...)
		row = appendEscaped(row, fields[2])
		row = append(row, "</td><td>"...)
		row = appendAmount(row, cents)
		row = append(row, "</td><td>"...)
		row = appendEscaped(row, fields[4])
		row = append(row, "</td></tr>\n"...)
		out.Write(row)
	}
	fmt.Fprintf(out, "</table>\n<p>%d rows, %d wrong, %s in all</p>\n", rows, wrong, appendAmount(nil, total))
	return nil
}
