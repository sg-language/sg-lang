// `regex` in Go, on `regexp` (choices 4042 to 4045, 4304). See ../sg/regex.sg for what it prints.
package main

import (
	"bufio"
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"
)

const usage = "usage: regex find PATTERN FILE | fields log|access FILE | replace FILE | split PATTERN FILE | check mixed|late COUNT | compile eight|words COUNT | hostile PATTERN COUNT"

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

// A line of a log: its pattern, and the groups that say who it is of, hold a number and hold words.
type form struct {
	pattern            string
	who, number, words int
}

var forms = map[string]form{
	"log":    {`^([0-9T:-]+Z) ([A-Z]+) +([^ ]+) ([A-Z]+) ([^ ]+) in ([0-9]+) ms: (.*)$`, 3, 6, 7},
	"access": {`^([0-9.]+) ([^ ]+) ([^ ]+) \[([^\]]+)\] "([A-Z]+) ([^ "]+) HTTP/[0-9.]+" ([0-9]{3}) ([0-9]+|-) "([^"]*)" "([^"]*)"$`, 3, 8, 10},
}

func fields(f form, path string) {
	re := regexp.MustCompile(f.pattern)
	count, who, numbers, words := 0, 0, 0, 0
	eachLine(path, func(line string) {
		count++
		groups := re.FindStringSubmatchIndex(line)
		if groups == nil {
			fail(1, "regex: line", count, "is not one of the log")
		}
		who += groups[2*f.who+1] - groups[2*f.who]
		words += groups[2*f.words+1] - groups[2*f.words]
		number, _ := strconv.Atoi(line[groups[2*f.number]:groups[2*f.number+1]])
		numbers += number
	})
	fmt.Printf("lines %d\nwho %d\nnumbers %d\nwords %d\n", count, who, numbers, words)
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

func split(re *regexp.Regexp, path string) {
	count, pieces, last := 0, 0, 0
	eachLine(path, func(line string) {
		count++
		cut := re.Split(line, -1)
		pieces += len(cut)
		last += len(cut[len(cut)-1])
	})
	fmt.Printf("lines %d\npieces %d\nlast %d\n", count, pieces, last)
}

func check(late bool, count int) {
	re := regexp.MustCompile(`^[a-z0-9._+-]{1,64}@([a-z0-9-]+\.)+[a-z]{2,10}$`)
	texts := [8]string{"ada@example.com", "grace.hopper+news@mail.example.org", "not an address", "linus@", "a@b.co", "someone@a.very.long.chain.of.names.example.net", "UPPER@example.com", "x@example.c0m"}
	if late {
		texts = [8]string{"ada@example.co7", "grace.hopper+news@mail.example.or9", "a@b.c3", "linus@kernel.example.org2", "someone@a.very.long.chain.of.names.example.ne1", "barbara_liskov@department.university.example.edu4", "margaret-h@apollo.example.com5", "x@y.example.info6"}
	}
	matched := 0
	for i := range count {
		if re.MatchString(texts[i%8]) {
			matched++
		}
	}
	fmt.Printf("texts %d\nmatched %d\n", count, matched)
}

// `(?i)\b(katoka|tokaka|...)\b`: 200 words, each of three syllables and no two the same.
func filter() string {
	syllables := [10]string{"ka", "to", "mi", "ra", "ne", "su", "lo", "pe", "vi", "du"}
	words := make([]string, 200)
	for i := range words {
		words[i] = syllables[i%10] + syllables[i/10%10] + syllables[i/100]
	}
	return `(?i)\b(` + strings.Join(words, "|") + `)\b`
}

func compile(words bool, count int) {
	patterns := []string{"ERROR", `[a-z]+[0-9]+@example\.com (PUT|DELETE)`, `^([0-9]{4})-([0-9]{2})-([0-9]{2})$`, "(?i)timeout|refused|payment", `^[a-z0-9._+-]{1,64}@([a-z0-9-]+\.)+[a-z]{2,10}$`, `\p{Lu}\p{L}*`, "in [0-9]{4} ms: .*日本", `^/users/(?P<id>[0-9]+)/orders/(?P<order>[0-9a-f-]{36})$`}
	if words {
		patterns = []string{filter()}
	}
	groups := 0
	for i := range count {
		re, err := regexp.Compile(patterns[i%len(patterns)])
		if err != nil {
			fail(2, "regex:", err)
		}
		groups += re.NumSubexp()
	}
	fmt.Printf("patterns %d\ngroups %d\n", count, groups)
}

func hostile(re *regexp.Regexp, count int) {
	text := strings.Repeat("a", count)
	fmt.Printf("letters %d\nmatched %t\n", count, re.MatchString(text))
	text += "b"
	fmt.Printf("with another at its end %t\n", re.MatchString(text))
}

// The pattern of the command line.
func given(pattern string) *regexp.Regexp {
	re, err := regexp.Compile(pattern)
	if err != nil {
		fail(2, "regex:", err)
	}
	return re
}

func main() {
	args := os.Args[1:]
	if len(args) == 2 && args[0] == "replace" {
		replace(args[1])
		return
	}
	if len(args) != 3 {
		fail(2, usage)
	}
	switch args[0] {
	case "find":
		find(given(args[1]), args[2])
		return
	case "split":
		split(given(args[1]), args[2])
		return
	case "fields":
		f, known := forms[args[1]]
		if !known {
			fail(2, usage)
		}
		fields(f, args[2])
		return
	}
	count, err := strconv.Atoi(args[2])
	if err != nil || count < 0 {
		fail(2, usage)
	}
	switch {
	case args[0] == "check" && (args[1] == "mixed" || args[1] == "late"):
		check(args[1] == "late", count)
	case args[0] == "compile" && (args[1] == "eight" || args[1] == "words"):
		compile(args[1] == "words", count)
	case args[0] == "hostile":
		hostile(given(args[1]), count)
	default:
		fail(2, usage)
	}
}
