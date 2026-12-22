// `core` in Go: the ordinary operations of slices, maps, strings, sorting and pointers, each alone, and two
// programs that use them together. What each is and why it is here is in ../README.md; ../sg/main.sg lists the
// commands.
//
// A wrong use is told on the standard error, with exit code 2; a file that cannot be read, with 1.
package main

import (
	"bufio"
	"fmt"
	"os"
	"strconv"
)

var operations = map[string]func(count, rounds int64) int64{
	"list-add":           listAdd,
	"list-remove-last":   listRemoveLast,
	"list-insert":        listInsert,
	"list-remove-at":     listRemoveAt,
	"list-index":         listIndex,
	"list-loop":          listLoop,
	"list-index-of":      listIndexOf,
	"list-clone":         listClone,
	"list-clone-texts":   listCloneTexts,
	"sort-numbers":       sortNumbers,
	"sort-sorted":        sortSorted,
	"sort-texts":         sortTexts,
	"sort-records":       sortRecords,
	"sort-nearly-sorted": sortNearlySorted,
	"map-add":            mapAdd,
	"map-find":           mapFind,
	"map-miss":           mapMiss,
	"map-remove":         mapRemove,
	"map-loop":           mapLoop,
	"map-count":          mapCount,
	"map-add-texts":      mapAddTexts,
	"map-find-texts":     mapFindTexts,
	"set-add":            setAdd,
	"text-write":         textWrite,
	"text-join":          textJoin,
	"text-find":          textFind,
	"text-split":         textSplit,
	"text-replace":       textReplace,
	"text-upper":         textUpper,
	"text-characters":    textCharacters,
	"text-to-number":     textToNumber,
	"text-from-number":   textFromNumber,
	"text-compare":       textCompare,
	"owner-new":          ownerNew,
	"shared-new":         sharedNew,
	"shared-share":       sharedShare,
}

func wrongUse() {
	fmt.Fprintln(os.Stderr, "usage: core OPERATION COUNT ROUNDS | summary FILE | page FILE | sessions SESSIONS REQUESTS scattered|newest")
	os.Exit(2)
}

func main() {
	words := os.Args[1:]
	if len(words) == 2 && (words[0] == "summary" || words[0] == "page") {
		program := summary
		if words[0] == "page" {
			program = page
		}
		out := bufio.NewWriterSize(os.Stdout, 64<<10)
		err := program(out, words[1])
		if err == nil {
			err = out.Flush()
		}
		if err != nil {
			fmt.Fprintln(os.Stderr, "core:", err)
			os.Exit(1)
		}
		return
	}
	if len(words) == 4 && words[0] == "sessions" && (words[3] == "scattered" || words[3] == "newest") {
		sessions, _ := strconv.ParseInt(words[1], 10, 64)
		requests, _ := strconv.ParseInt(words[2], 10, 64)
		if sessions < 10 || sessions%10 != 0 || sessions/10%7_919 == 0 || requests < 1 {
			wrongUse()
		}
		if err := live(os.Stdin, crowd{sessions, words[3] == "scattered"}, requests); err != nil {
			fmt.Fprintln(os.Stderr, "core:", err)
			os.Exit(1)
		}
		return
	}
	if len(words) != 3 {
		wrongUse()
	}
	operation, known := operations[words[0]]
	count, countErr := strconv.ParseInt(words[1], 10, 64)
	rounds, roundsErr := strconv.ParseInt(words[2], 10, 64)
	if !known || countErr != nil || roundsErr != nil || count < 2 || rounds < 1 {
		wrongUse()
	}
	fmt.Println(operation(count, rounds))
}
