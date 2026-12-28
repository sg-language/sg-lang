package main

import (
	"os"
	"syscall"
)

// toDisk puts the bytes of a file on the disk. `Sync` would wait for the times of the file too, which the log does not need.
func toDisk(file *os.File) error {
	for {
		if err := syscall.Fdatasync(int(file.Fd())); err != syscall.EINTR {
			return os.NewSyscallError("fdatasync", err)
		}
	}
}
