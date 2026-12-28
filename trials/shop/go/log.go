package main

import (
	"fmt"
	"os"
	"os/signal"
	"sync"
	"syscall"
)

// The file of the log, which SIGHUP opens again by its name: that is how one is rotated.
type rotating struct {
	path  string
	mutex sync.Mutex
	file  *os.File
}

func openRotating(path string) (*rotating, error) {
	log := &rotating{path: path}
	return log, log.open()
}

func (l *rotating) open() error {
	file, err := os.OpenFile(l.path, os.O_CREATE|os.O_APPEND|os.O_WRONLY, 0o644)
	if err != nil {
		return err
	}
	l.mutex.Lock()
	defer l.mutex.Unlock()
	if l.file != nil {
		l.file.Close()
	}
	l.file = file
	return nil
}

func (l *rotating) Write(line []byte) (int, error) {
	l.mutex.Lock()
	defer l.mutex.Unlock()
	return l.file.Write(line)
}

func (l *rotating) rotate() {
	signals := make(chan os.Signal, 1)
	signal.Notify(signals, syscall.SIGHUP)
	for range signals {
		if err := l.open(); err != nil {
			fmt.Fprintln(os.Stderr, "shop: SHOP_LOG:", err)
		}
	}
}
