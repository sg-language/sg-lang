// The shop of `../README.md` in Go, on `net/http` of its library, pgx with its pool, and `log/slog`.
//
//	shop
//
// Its settings come from the environment.
package main

import (
	"context"
	"crypto/tls"
	"fmt"
	"io"
	"log"
	"log/slog"
	"net/http"
	"os"
	"os/signal"
	"syscall"
	"time"
)

func main() {
	settings, err := settingsOf(os.Getenv)
	if err != nil {
		quit(2, err)
	}
	if settings.log != "" {
		file, err := openRotating(settings.log)
		if err != nil {
			quit(2, fmt.Errorf("SHOP_LOG: %w", err))
		}
		slog.SetDefault(slog.New(slog.NewJSONHandler(file, nil)))
		go file.rotate()
	} else {
		slog.SetDefault(slog.New(slog.NewJSONHandler(os.Stderr, nil)))
	}
	certificate, err := tls.LoadX509KeyPair(settings.certificate, settings.key)
	if err != nil {
		quit(2, fmt.Errorf("SHOP_CERTIFICATE and SHOP_KEY: %w", err))
	}
	// It connects to nothing yet: the server answers while its database is not reached.
	db, err := openDatabase(settings.database, settings.connections)
	if err != nil {
		quit(2, fmt.Errorf("SHOP_DATABASE: %w", err))
	}

	shop := newShop(settings, db)
	server := &http.Server{
		Addr:              fmt.Sprintf("127.0.0.1:%d", settings.port),
		Handler:           shop,
		TLSConfig:         &tls.Config{Certificates: []tls.Certificate{certificate}},
		ReadHeaderTimeout: 30 * time.Second,
		IdleTimeout:       130 * time.Second,
		// What it says of a handshake that failed names the address of a person.
		ErrorLog: log.New(io.Discard, "", 0),
	}
	server.RegisterOnShutdown(func() { close(shop.ended) })

	told, _ := signal.NotifyContext(context.Background(), syscall.SIGTERM, os.Interrupt)
	failed := make(chan error, 1)
	go func() { failed <- server.ListenAndServeTLS("", "") }()
	select {
	case err := <-failed:
		quit(1, err)
	case <-told.Done():
	}

	shop.ending.Store(true)
	time.Sleep(settings.drain)
	limit, cancel := context.WithTimeout(context.Background(), 25*time.Second)
	defer cancel()
	if err := server.Shutdown(limit); err != nil {
		slog.Warn("requests were cut", "error", err)
		server.Close()
		return
	}
	db.Close()
}

func quit(code int, err error) {
	fmt.Fprintln(os.Stderr, "shop:", err)
	os.Exit(code)
}
