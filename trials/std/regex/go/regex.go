// `regex` in Go, on `regexp` (choices 4042 to 4045). See ../sg/regex.sg for what it prints.
package main

import (
	"bufio"
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"
)

const usage = "usage: regex find PATTERN FILE | fields FILE | replace FILE | split FILE | check COUNT | compile COUNT | hostile COUNT"

func fail(code int, args ...any) {
	fmt.Fprintln(os.Stderr, args...)
	os.Exit(code)
}

func find(re *regexp.Regexp, path string) {
	text, err := os.ReadFile(path)
	if err != nil {
		fail(1, "regex:", err)
	}
	found := re.FindAllIndex(text, -1)
	starts, bytes := 0, 0
	for _, m := range found {
		starts += m[0]
		bytes += m[1] - m[0]
	}
	fmt.Printf("matches %d\nstarts %d\nbytes %d\n", len(found), starts, bytes)
}

// Each line of `path`, without its end.
func eachLine(path string, f func(line string)) {
	file, err := os.Open(path)
	if err != nil {
		fail(1, "regex:", err)
	}
	defer file.Close()
	lines := bufio.NewScanner(file)
	lines.Buffer(make([]byte, 65536), 1<<20)
	for lines.Scan() {
		f(lines.Text())
	}
	if err := lines.Err(); err != nil {
		fail(1, "regex:", err)
	}
}

func fields(path string) {
	re := regexp.MustCompile(`^([0-9T:-]+Z) ([A-Z]+) +([^ ]+) ([A-Z]+) ([^ ]+) in ([0-9]+) ms: (.*)$`)
	count, people, milliseconds, messages := 0, 0, 0, 0
	eachLine(path, func(line string) {
		count++
		groups := re.FindStringSubmatchIndex(line)
		if groups == nil {
			fail(1, "regex: line", count, "is not one of the log")
		}
		people += groups[7] - groups[6]
		messages += groups[15] - groups[14]
		number, _ := strconv.Atoi(line[groups[12]:groups[13]])
		milliseconds += number
	})
	fmt.Printf("lines %d\npeople %d\nmilliseconds %d\nmessages %d\n", count, people, milliseconds, messages)
}

func replace(path string) {
	re := regexp.MustCompile(`([a-z]+)[0-9]+@example\.com`)
	count, bytes := 0, 0
	eachLine(path, func(line string) {
		count++
		bytes += len(re.ReplaceAllString(line, "${1}@hidden"))
	})
	fmt.Printf("lines %d\nbytes %d\n", count, bytes)
}

func split(path string) {
	re := regexp.MustCompile(" +")
	count, pieces, last := 0, 0, 0
	eachLine(path, func(line string) {
		count++
		cut := re.Split(line, -1)
		pieces += len(cut)
		last += len(cut[len(cut)-1])
	})
	fmt.Printf("lines %d\npieces %d\nlast %d\n", count, pieces, last)
}

func check(count int) {
	re := regexp.MustCompile(`^[a-z0-9._+-]{1,64}@([a-z0-9-]+\.)+[a-z]{2,10}$`)
	texts := [8]string{"ada@example.com", "grace.hopper+news@mail.example.org", "not an address", "linus@", "a@b.co", "someone@a.very.long.chain.of.names.example.net", "UPPER@example.com", "x@example.c0m"}
	matched := 0
	for i := range count {
		if re.MatchString(texts[i%8]) {
			matched++
		}
	}
	fmt.Printf("texts %d\nmatched %d\n", count, matched)
}

func compile(count int) {
	patterns := [8]string{"ERROR", `[a-z]+[0-9]+@example\.com (PUT|DELETE)`, `^([0-9]{4})-([0-9]{2})-([0-9]{2})$`, "(?i)timeout|refused|payment", `^[a-z0-9._+-]{1,64}@([a-z0-9-]+\.)+[a-z]{2,10}$`, `\p{Lu}\p{L}*`, "in [0-9]{4} ms: .*日本", `^/users/(?P<id>[0-9]+)/orders/(?P<order>[0-9a-f-]{36})$`}
	groups := 0
	for i := range count {
		re, err := regexp.Compile(patterns[i%8])
		if err != nil {
			fail(2, "regex:", err)
		}
		groups += re.NumSubexp()
	}
	fmt.Printf("patterns %d\ngroups %d\n", count, groups)
}

func hostile(count int) {
	re := regexp.MustCompile("^(a+)+$")
	text := strings.Repeat("a", count)
	fmt.Printf("letters %d\nmatched %t\n", count, re.MatchString(text))
	text += "b"
	fmt.Printf("with another at its end %t\n", re.MatchString(text))
}

func main() {
	args := os.Args[1:]
	if len(args) == 3 && args[0] == "find" {
		re, err := regexp.Compile(args[1])
		if err != nil {
			fail(2, "regex:", err)
		}
		find(re, args[2])
		return
	}
	if len(args) != 2 {
		fail(2, usage)
	}
	files := map[string]func(string){"fields": fields, "replace": replace, "split": split}
	if way, known := files[args[0]]; known {
		way(args[1])
		return
	}
	counts := map[string]func(int){"check": check, "compile": compile, "hostile": hostile}
	way, known := counts[args[0]]
	count, err := strconv.Atoi(args[1])
	if !known || err != nil || count < 0 {
		fail(2, usage)
	}
	way(count)
}
