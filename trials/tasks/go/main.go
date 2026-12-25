// `tasks` in Go: the ordinary operations of goroutines, channels, the clock and values shared between goroutines, each
// alone, and two programs that use them together. What each is and why it is here is in ../README.md; ../sg/main.sg
// lists the commands.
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
	"run":           runEach,
	"run-all":       runAll,
	"start-many":    startMany,
	"tree":          trees,
	"call":          calls,
	"group":         groups,
	"when-any":      firstOfAll,
	"ping-pong":     pingPong,
	"stream":        stream,
	"many-senders":  manySenders,
	"workers":       workers,
	"select":        selects,
	"delay-many":    delayMany,
	"delay-short":   delayShort,
	"timeout":       timeouts,
	"cancel":        cancels,
	"lock-alone":    lockAlone,
	"lock-shared":   lockShared,
	"lock-work":     lockWork,
	"lock-map":      lockMap,
	"atomic-shared": atomicShared,
	"lock-when":     lockWhen,
	"await-when":    lockWhen, // a goroutine always gives its thread back while it waits
}

func wrongUse() {
	fmt.Fprintln(os.Stderr, "usage: tasks OPERATION COUNT ROUNDS | summary FILE | service RATE SECONDS long|short")
	os.Exit(2)
}

func main() {
	words := os.Args[1:]
	if len(words) == 2 && words[0] == "summary" {
		out := bufio.NewWriterSize(os.Stdout, 64<<10)
		err := summary(out, words[1])
		if err == nil {
			err = out.Flush()
		}
		if err != nil {
			fmt.Fprintln(os.Stderr, "tasks:", err)
			os.Exit(1)
		}
		return
	}
	if len(words) == 4 && words[0] == "service" && (words[3] == "long" || words[3] == "short") {
		rate, _ := strconv.ParseInt(words[1], 10, 64)
		seconds, _ := strconv.ParseInt(words[2], 10, 64)
		if rate < 1 || seconds < 1 {
			wrongUse()
		}
		service(rate, rate*seconds, words[3] == "long")
		return
	}
	if len(words) != 3 {
		wrongUse()
	}
	operation, known := operations[words[0]]
	count, countErr := strconv.ParseInt(words[1], 10, 64)
	rounds, roundsErr := strconv.ParseInt(words[2], 10, 64)
	if !known || countErr != nil || roundsErr != nil || count < 1 || rounds < 1 {
		wrongUse()
	}
	fmt.Println(operation(count, rounds))
}
