// `command_line` in Go, on `pflag`, the parser under Cobra (choice 4322): the `flag` of Go's own library reads neither `-vfn`
// nor `-xa*.tmp`, and stops at the first word. See ../sg/command_line.sg for what the program is and what it prints.
package main

import (
	"fmt"
	"os"
	"strings"

	"github.com/spf13/pflag"
)

func main() {
	verbose := pflag.BoolP("verbose", "v", false, "Print each file as it is packed")
	quiet := pflag.BoolP("quiet", "q", false, "Print nothing but errors")
	force := pflag.BoolP("force", "f", false, "Write over an archive that exists")
	dryRun := pflag.BoolP("dry-run", "n", false, "Show what would be packed, and pack nothing")
	output := pflag.StringP("output", "o", "none", "Write the archive to `FILE`")
	level := pflag.StringP("level", "l", "none", "Compress at level `N`")
	exclude := pflag.StringArrayP("exclude", "x", nil, "Leave out the files that match `PATTERN`; may be given again")
	pflag.Usage = func() {
		fmt.Fprint(os.Stderr, "Packs files into an archive.\n\nUsage: pack [OPTIONS] FORMAT FOLDER [FILES]...\n\nOptions:\n")
		pflag.PrintDefaults()
	}
	pflag.Parse()
	words := pflag.Args()
	if len(words) < 2 {
		fmt.Fprintln(os.Stderr, "pack: missing FORMAT or FOLDER")
		os.Exit(2)
	}
	files := words[2:]

	var out strings.Builder
	fmt.Fprintf(&out, "verbose %t\nquiet %t\nforce %t\ndry-run %t\n", *verbose, *quiet, *force, *dryRun)
	fmt.Fprintf(&out, "output %s\nlevel %s\nexclude %d", *output, *level, len(*exclude))
	for _, pattern := range *exclude {
		out.WriteString(" " + pattern)
	}
	bytes := 0
	for _, file := range files {
		bytes += len(file)
	}
	fmt.Fprintf(&out, "\nformat %s\nfolder %s\nfiles %d %d", words[0], words[1], len(files), bytes)
	if len(files) > 0 {
		fmt.Fprintf(&out, " %s %s", files[0], files[len(files)-1])
	}
	fmt.Println(out.String())
}
