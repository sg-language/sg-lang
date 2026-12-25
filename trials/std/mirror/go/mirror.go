// `mirror` in Go, on `os`, `path/filepath` and `crypto/sha256` (choice 4325). See ../sg/mirror.sg for what it does and what it
// prints.
package main

import (
	"bufio"
	"crypto/sha256"
	"encoding/hex"
	"errors"
	"fmt"
	"io"
	"io/fs"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"syscall"

	"github.com/spf13/pflag"
)

type state int

const (
	added state = iota
	changed
	same
)

// A file of the source, by its name below it.
type entry struct {
	name   string
	sha256 string
	state  state
}

type found struct {
	entries []entry
	bytes   int64
	passed  int
	buffer  []byte
}

// The SHA-256 of what a file holds, whose bytes are counted.
func (found *found) sumOf(path string) (string, error) {
	file, err := os.Open(path)
	if err != nil {
		return "", err
	}
	defer file.Close()
	sum := sha256.New()
	for {
		got, err := file.Read(found.buffer)
		sum.Write(found.buffer[:got])
		found.bytes += int64(got)
		if err == io.EOF {
			return hex.EncodeToString(sum.Sum(nil)), nil
		}
		if err != nil {
			return "", err
		}
	}
}

// Every file of `source`, in the order of the names in each folder.
func find(source string, excluded map[string]bool) (*found, error) {
	found := &found{buffer: make([]byte, 65536)}
	err := filepath.WalkDir(source, func(path string, one fs.DirEntry, err error) error {
		if err != nil {
			return err
		}
		if path == source {
			return nil
		}
		if excluded[one.Name()] {
			found.passed++
			if one.IsDir() {
				return filepath.SkipDir
			}
			return nil
		}
		if one.IsDir() {
			return nil
		}
		if !one.Type().IsRegular() {
			found.passed++
			return nil
		}
		name, err := filepath.Rel(source, path)
		if err != nil {
			return err
		}
		if strings.Contains(name, "\n") {
			return fmt.Errorf("a name with a line break in it: %s", name)
		}
		sum, err := found.sumOf(path)
		if err != nil {
			return err
		}
		found.entries = append(found.entries, entry{name: name, sha256: sum})
		return nil
	})
	return found, err
}

// The names and the sums of a manifest; none where there is no such file.
func manifestAt(path string) (map[string]string, error) {
	known := map[string]string{}
	file, err := os.Open(path)
	if errors.Is(err, fs.ErrNotExist) {
		return known, nil
	}
	if err != nil {
		return nil, err
	}
	defer file.Close()
	lines := bufio.NewScanner(file)
	lines.Buffer(make([]byte, 65536), 1<<30)
	number := 0
	for lines.Scan() {
		number++
		sum, name, _ := strings.Cut(lines.Text(), "  ")
		if len(sum) != 64 || name == "" {
			return nil, fmt.Errorf("%s, line %d: not a SHA-256, two spaces and a name", path, number)
		}
		known[name] = sum
	}
	return known, lines.Err()
}

func writeManifest(path, fresh string, entries []entry) error {
	file, err := os.Create(fresh)
	if err != nil {
		return err
	}
	writer := bufio.NewWriterSize(file, 65536)
	for _, entry := range entries {
		writer.WriteString(entry.sha256)
		writer.WriteString("  ")
		writer.WriteString(entry.name)
		writer.WriteByte('\n')
	}
	if err := errors.Join(writer.Flush(), file.Close()); err != nil {
		return err
	}
	return os.Rename(fresh, path)
}

// Where a name lies in the copy, which it may not lead out of.
func inside(folder, name string) (string, error) {
	if !filepath.IsLocal(name) {
		return "", fmt.Errorf("a name that leads out of the folder: %s", name)
	}
	return filepath.Join(folder, name), nil
}

// Deletes a file of the copy, and each folder it was the last one in. One that is not there was deleted by a run that was
// stopped.
func deleteFrom(copy, name string) error {
	path, err := inside(copy, name)
	if err != nil {
		return err
	}
	if err := os.Remove(path); err != nil && !errors.Is(err, fs.ErrNotExist) {
		return err
	}
	for folder := filepath.Dir(name); folder != "."; folder = filepath.Dir(folder) {
		err := os.Remove(filepath.Join(copy, folder))
		if errors.Is(err, syscall.ENOTEMPTY) {
			return nil
		}
		if err != nil && !errors.Is(err, fs.ErrNotExist) {
			return err
		}
	}
	return nil
}

// Go's library has no call that copies a file; this is how it is written. The mode is the one of the file, as SG's and
// Rust's calls give it.
func copyFile(from, to string) error {
	source, err := os.Open(from)
	if err != nil {
		return err
	}
	defer source.Close()
	info, err := source.Stat()
	if err != nil {
		return err
	}
	target, err := os.OpenFile(to, os.O_WRONLY|os.O_CREATE|os.O_EXCL, 0o600)
	if err != nil {
		return err
	}
	_, err = io.Copy(target, source)
	return errors.Join(err, target.Chmod(info.Mode().Perm()), target.Close())
}

func copyInto(copy, source, name, fresh string) error {
	place, err := inside(copy, name)
	if err != nil {
		return err
	}
	if err := os.MkdirAll(filepath.Dir(place), 0o777); err != nil {
		return err
	}
	if err := copyFile(filepath.Join(source, name), fresh); err != nil {
		return err
	}
	return os.Rename(fresh, place)
}

func mirror(copy, source string, dryRun, verbose bool, excluded map[string]bool) error {
	manifest, fresh := copy+".sha256", copy+".new"
	found, err := find(source, excluded)
	if err != nil {
		return err
	}
	known, err := manifestAt(manifest)
	if err != nil {
		return err
	}
	counts := [3]int{}
	for i := range found.entries {
		entry := &found.entries[i]
		if sum, there := known[entry.name]; there {
			entry.state = changed
			if sum == entry.sha256 {
				entry.state = same
			}
			// What is left in `known` in the end is gone.
			delete(known, entry.name)
		}
		counts[entry.state]++
	}
	gone := make([]string, 0, len(known))
	for name := range known {
		gone = append(gone, name)
	}
	slices.Sort(gone)
	out := bufio.NewWriterSize(os.Stdout, 65536)
	defer out.Flush()
	if !dryRun {
		if err := os.MkdirAll(copy, 0o777); err != nil {
			return err
		}
		// What a run that was stopped left there.
		os.Remove(fresh)
	}
	for _, name := range gone {
		if verbose {
			fmt.Fprintln(out, "-", name)
		}
		if !dryRun {
			if err := deleteFrom(copy, name); err != nil {
				return err
			}
		}
	}
	for _, entry := range found.entries {
		if entry.state == same {
			continue
		}
		if verbose {
			sign := "+"
			if entry.state == changed {
				sign = "~"
			}
			fmt.Fprintln(out, sign, entry.name)
		}
		if !dryRun {
			if err := copyInto(copy, source, entry.name, fresh); err != nil {
				return err
			}
		}
	}
	if !dryRun {
		if err := writeManifest(manifest, fresh, found.entries); err != nil {
			return err
		}
	}
	fmt.Fprintf(out, "files %d\nbytes %d\nsame %d\nnew %d\nchanged %d\ngone %d\npassed over %d\n",
		len(found.entries), found.bytes, counts[same], counts[added], counts[changed], len(gone), found.passed)
	return nil
}

func main() {
	dryRun := pflag.BoolP("dry-run", "n", false, "Change nothing, and tell what would be")
	verbose := pflag.BoolP("verbose", "v", false, "Print each file that is copied or deleted")
	names := pflag.StringArrayP("exclude", "x", nil, "Pass over the files and folders of this `NAME`; may be given again")
	pflag.Usage = func() {
		fmt.Fprint(os.Stderr, "Keeps a folder the same as another, by what the files hold.\n\nUsage: mirror [OPTIONS] COPY SOURCE [SOURCE]...\n\nOptions:\n")
		pflag.PrintDefaults()
	}
	pflag.Parse()
	words := pflag.Args()
	if len(words) < 2 {
		fmt.Fprintln(os.Stderr, "mirror: missing COPY or SOURCE")
		os.Exit(2)
	}
	excluded := map[string]bool{}
	for _, name := range *names {
		excluded[name] = true
	}
	for _, source := range words[1:] {
		if err := mirror(words[0], source, *dryRun, *verbose, excluded); err != nil {
			fmt.Fprintln(os.Stderr, "mirror:", err)
			os.Exit(1)
		}
	}
}
