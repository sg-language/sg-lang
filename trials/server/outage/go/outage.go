// The service of `../README.md` in Go, on `net/http` of its library: accounts, and transfers between them. The pool is that of
// `with_pgxpool.go`, or of `with_sql.go` with the tag `stdsql`.
//
//	outage PORT DB CONNECTIONS
//
// DB is the address of the database `trials/outage.py` made, and CONNECTIONS how many connections to it the service may have.
package main

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"log"
	"net/http"
	"os"
	"strconv"
	"time"
)

// What a request has for all it does with the database.
const limit = 2 * time.Second

const (
	selectBalance = "select balance from accounts where id = $1"
	selectTotal   = "select sum(balance)::bigint from accounts, pg_sleep($1::bigint * 0.001::float8)"
	takeAway      = "update accounts set balance = balance - $1 where id = $2"
	addTo         = "update accounts set balance = balance + $1 from pg_sleep($3::bigint * 0.001::float8) where id = $2"
	writeDown     = "insert into ledger (key, source, target, amount) values ($1, $2, $3, $4)"
)

var errNone = errors.New("no such account")

type transfer struct {
	source, target, amount, key int64
	// The milliseconds its second command takes.
	wait int64
	// Whether it stops with a panic after the first of its three commands.
	panics bool
}

type account struct {
	ID      int64 `json:"id"`
	Balance int64 `json:"balance"`
}

type done struct {
	Key int64 `json:"key"`
}

type report struct {
	Total int64 `json:"total"`
}

// Answers with what `find` gives as JSON, or 503 where the database did not do it.
func answered[T any](find func(ctx context.Context, asked func(name string) int64, r *http.Request) (T, error)) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		ctx, cancel := context.WithTimeout(r.Context(), limit)
		defer cancel()
		query := r.URL.Query()
		found, err := find(ctx, func(name string) int64 {
			number, _ := strconv.ParseInt(query.Get(name), 10, 64)
			return number
		}, r)
		if errors.Is(err, errNone) {
			http.Error(w, err.Error(), http.StatusNotFound)
			return
		}
		if err != nil {
			log.Print("outage: ", err)
			http.Error(w, "the database did not answer", http.StatusServiceUnavailable)
			return
		}
		w.Header().Set("Content-Type", "application/json")
		text, _ := json.Marshal(found)
		w.Write(text)
	}
}

func main() {
	if len(os.Args) != 4 {
		fmt.Fprintln(os.Stderr, "usage: outage PORT DB CONNECTIONS")
		os.Exit(2)
	}
	connections, err := strconv.Atoi(os.Args[3])
	if err != nil {
		log.Fatal(err)
	}
	db, err := open(context.Background(), os.Args[2], connections)
	if err != nil {
		log.Fatal(err)
	}
	http.HandleFunc("GET /balance", answered(func(ctx context.Context, asked func(string) int64, _ *http.Request) (account, error) {
		balance, err := db.balance(ctx, asked("id"))
		return account{asked("id"), balance}, err
	}))
	http.HandleFunc("POST /transfer", answered(func(ctx context.Context, asked func(string) int64, r *http.Request) (done, error) {
		t := transfer{asked("from"), asked("to"), asked("amount"), asked("key"), asked("ms"), r.URL.Query().Has("panic")}
		return done{t.key}, db.transfer(ctx, t)
	}))
	http.HandleFunc("GET /report", answered(func(ctx context.Context, asked func(string) int64, _ *http.Request) (report, error) {
		total, err := db.total(ctx, asked("ms"))
		return report{total}, err
	}))
	log.Fatal(http.ListenAndServe(":"+os.Args[1], nil))
}
