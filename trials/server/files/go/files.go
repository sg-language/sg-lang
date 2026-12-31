// The file server in Go: `http.FileServer` of its library, as the documentation of `net/http` shows it (choice 4633).
//
//	files PORT ROOT
//
// Everything a request asks for is answered by the library: ranges, `If-Modified-Since`, folders, the type by the extension, and on
// Linux the body goes out with `sendfile`, which the library does by itself.
package main

import (
	"fmt"
	"mime"
	"net/http"
	"os"
)

func main() {
	if len(os.Args) != 3 {
		fmt.Fprintln(os.Stderr, "usage: files PORT ROOT")
		os.Exit(2)
	}
	// The library asks the system for the extensions it does not know, and reads 512 bytes of a file whose type nobody knows. What a
	// machine has installed is not to decide how much is read here, so the two such types that are served are named.
	for extension, kind := range map[string]string{".bin": "application/octet-stream", ".woff2": "font/woff2"} {
		if err := mime.AddExtensionType(extension, kind); err != nil {
			fail(err)
		}
	}
	fail(http.ListenAndServe(":"+os.Args[1], http.FileServer(http.Dir(os.Args[2]))))
}

func fail(err error) {
	fmt.Fprintf(os.Stderr, "files: %v\n", err)
	os.Exit(1)
}
