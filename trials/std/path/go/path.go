// `path` in Go, on `path/filepath` (choice 4322). See ../sg/path.sg for the ways of using it and what it prints. Go has no
// call that adds a part to a path where it lies: whoever has many parts gives them to `filepath.Join` at once, which is what
// `push` does here.
package main

import (
	"fmt"
	"os"
	"path/filepath"
	"strconv"
	"strings"
)

const usage = "usage: path show PATH... | safe NAME... | push COUNT usual|deep | join COUNT usual|deep | inside COUNT usual|deep"
const uploads = "/srv/uploads"

type shape struct {
	folders [10]string
	names   [16]string
	least   int
	span    int
}

var shapes = map[string]*shape{
	"usual": {
		folders: [10]string{"src", "lib", "docs", "tests", "assets", "build", "images", "2026", "café", "日本"},
		names: [16]string{"report.txt", "main.rs", "index.html", "photo.jpeg", "README", "data.json", "archive.tar.gz", "notes.md", "Makefile",
			"app.sg", "style.css", "logo.png", "LICENSE", "table.csv", "server.go", "résumé.pdf"},
		least: 1,
		span:  4,
	},
	"deep": {
		folders: [10]string{"Müşteri belgeleri", "写真とビデオ", "Фотографии 2026", "données partagées", "Αρχείο εγγράφων", "projekte und pläne",
			"공유 문서함", "yılbaşı hazırlığı", "old backups (copy)", "مستندات العمل"},
		names: [16]string{"rapport d'activité (final).pdf", "集合写真.jpeg", "Отчёт за год.docx", "özet tablo.xlsx", "σημειώσεις.txt", "회의록.md",
			"yedek kopya.tar.gz", "LIESMICH", "façade nord.png", "فاتورة.pdf", "写真一覧", "protokoll märz.txt", "план работ.csv",
			"ışık ölçümü.json", "naïve approach.sg", "très long titre de document.odt"},
		least: 8,
		span:  8,
	},
}

type sums struct {
	bytes, names, extensions, withExtension, folders int
}

func (s *sums) take(path string) {
	s.bytes += len(path)
	s.names += len(filepath.Base(path))
	extension := filepath.Ext(path)
	s.extensions += len(extension)
	if extension != "" {
		s.withExtension++
	}
	s.folders += len(filepath.Dir(path))
}

func (s *sums) tell(count int) {
	fmt.Printf("paths %d\nbytes %d\nnames %d\nextensions %d in %d\nfolders %d\n", count, s.bytes, s.names, s.extensions, s.withExtension, s.folders)
}

func next(x int) int {
	return x * 48271 % 2147483647
}

func show(paths []string) {
	for _, path := range paths {
		fmt.Printf("%s: %s %s %s %s\n", path, filepath.Base(path), filepath.Ext(path), filepath.Dir(path), filepath.Join(path, "more.txt"))
	}
}

func safe(names []string) {
	for _, name := range names {
		if filepath.IsLocal(name) {
			fmt.Printf("%s: %s\n", name, filepath.Join(uploads, name))
		} else {
			fmt.Printf("%s: refused\n", name)
		}
	}
}

func push(s *shape, count int) {
	var total sums
	var parts []string
	x := 1
	for range count {
		x = next(x)
		depth := s.least + x%s.span
		x = next(x)
		parts = parts[:0]
		if x%5 == 0 {
			parts = append(parts, "/")
		}
		for range depth {
			x = next(x)
			parts = append(parts, s.folders[x%10])
		}
		x = next(x)
		parts = append(parts, s.names[x%16])
		total.take(filepath.Join(parts...))
	}
	total.tell(count)
}

func join(s *shape, count int) {
	var total sums
	x := 1
	for range count {
		x = next(x)
		depth := s.least + x%s.span
		x = next(x)
		path := ""
		if x%5 == 0 {
			path = "/"
		}
		for range depth {
			x = next(x)
			path = filepath.Join(path, s.folders[x%10])
		}
		x = next(x)
		total.take(filepath.Join(path, s.names[x%16]))
	}
	total.tell(count)
}

func namesFromOutside(s *shape) []string {
	names := make([]string, 0, 1000)
	x := 1
	for range 1000 {
		x = next(x)
		depth := s.least + x%s.span
		x = next(x)
		way := x % 30
		var name strings.Builder
		switch way {
		case 0:
			name.WriteString("../")
		case 10:
			name.WriteString("/")
		}
		for range depth {
			x = next(x)
			name.WriteString(s.folders[x%10] + "/")
		}
		if way == 20 {
			name.WriteString(strings.Repeat("../", depth+1))
		}
		x = next(x)
		name.WriteString(s.names[x%16])
		names = append(names, name.String())
	}
	return names
}

func inside(s *shape, count int) {
	names := namesFromOutside(s)
	refused, bytes := 0, 0
	for i := range count {
		name := names[i%1000]
		if !filepath.IsLocal(name) {
			refused++
			continue
		}
		bytes += len(filepath.Join(uploads, name))
	}
	fmt.Printf("names %d\nrefused %d\nbytes %d\n", count, refused, bytes)
}

func main() {
	args := os.Args[1:]
	if len(args) >= 2 && args[0] == "show" {
		show(args[1:])
		return
	}
	if len(args) >= 2 && args[0] == "safe" {
		safe(args[1:])
		return
	}
	if len(args) == 3 {
		count, err := strconv.Atoi(args[1])
		s := shapes[args[2]]
		ways := map[string]func(*shape, int){"push": push, "join": join, "inside": inside}
		if way := ways[args[0]]; err == nil && count > 0 && s != nil && way != nil {
			way(s, count)
			return
		}
	}
	fmt.Fprintln(os.Stderr, usage)
	os.Exit(2)
}
