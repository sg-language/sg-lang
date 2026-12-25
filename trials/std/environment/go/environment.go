// `environment` in Go, on `os.LookupEnv` (choice 4322). See ../sg/environment.sg for the ways of using it and what it prints.
// Go gives a variable as the bytes it holds, whether they are UTF-8 or not.
package main

import (
	"fmt"
	"os"
	"strconv"
)

func get(names []string) {
	for _, name := range names {
		if value, found := os.LookupEnv(name); found {
			fmt.Println(name, value)
		} else {
			fmt.Println(name, "missing")
		}
	}
}

func readMany(name string, count int) {
	bytes := 0
	for range count {
		if value, found := os.LookupEnv(name); found {
			bytes += len(value)
		}
	}
	fmt.Printf("reads %d\nbytes %d\n", count, bytes)
}

func main() {
	args := os.Args[1:]
	if len(args) >= 2 && args[0] == "get" {
		get(args[1:])
		return
	}
	if len(args) == 3 && args[0] == "read" {
		if count, err := strconv.Atoi(args[2]); err == nil && count >= 0 {
			readMany(args[1], count)
			return
		}
	}
	fmt.Fprintln(os.Stderr, "usage: environment get NAME... | read NAME COUNT")
	os.Exit(2)
}
