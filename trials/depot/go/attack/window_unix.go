//go:build !windows

package main

import "syscall"

// A receive buffer of 4 KB, set before the connection is made so that the window it offers is
// small: the server's bytes then wait at the server, not in the attack's buffer.
func smallWindow(raw syscall.RawConn) error {
	var set error
	err := raw.Control(func(fd uintptr) {
		set = syscall.SetsockoptInt(int(fd), syscall.SOL_SOCKET, syscall.SO_RCVBUF, 4096)
	})
	if err != nil {
		return err
	}
	return set
}
