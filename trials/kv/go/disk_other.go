//go:build !linux

package main

import "os"

// toDisk puts the bytes of a file on the disk: on macOS `Sync` asks for `F_FULLFSYNC`, which empties the cache of the disk too.
func toDisk(file *os.File) error {
	return file.Sync()
}
