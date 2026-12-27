// The server of HTTP with PostgreSQL behind it in Go, on `net/http` of its library and `pgxpool`: what `../README.md` says every server of
// this folder answers.
//
//	sql PORT DB CONNECTIONS
//
// How the server and its pool are made is that of `frameworks/go-stdlib` of HttpArena (https://github.com/http-arena/HttpArena, commit
// 3ac680cc, MIT, (c) 2026 Diogo Martins), and so is the page of items. The rows of numbers are those of TechEmpower's tests, written here.
package main

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"math/rand/v2"
	"net/http"
	"os"
	"slices"
	"strconv"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"
)

const (
	numbers      = 10000
	mostNumbers  = 500
	mostItems    = 50
	selectNumber = "select id, number from numbers where id = $1"
	updateNumber = "update numbers set number = $1 where id = $2"
	selectItems  = "select id, name, category, price, quantity, active, tags, rating_score, rating_count from items where price between $1 and $2 limit $3"
)

type number struct {
	ID     int32 `json:"id"`
	Number int32 `json:"number"`
}

type rating struct {
	Score int32 `json:"score"`
	Count int32 `json:"count"`
}

type item struct {
	ID       int32    `json:"id"`
	Name     string   `json:"name"`
	Category string   `json:"category"`
	Price    int32    `json:"price"`
	Quantity int32    `json:"quantity"`
	Active   bool     `json:"active"`
	Tags     []string `json:"tags"`
	Rating   rating   `json:"rating"`
}

type page struct {
	Items []item `json:"items"`
	Count int    `json:"count"`
}

var db *pgxpool.Pool

func respond(w http.ResponseWriter, status int, kind string, body []byte) {
	w.Header().Set("Content-Type", kind)
	w.Header().Set("Content-Length", strconv.Itoa(len(body)))
	w.WriteHeader(status)
	w.Write(body)
}

// What was found as JSON, or 500 where the database refused.
func answer(w http.ResponseWriter, found any, err error) {
	var body []byte
	if err == nil {
		body, err = json.Marshal(found)
	}
	if err != nil {
		fmt.Fprintln(os.Stderr, "sql:", err)
		respond(w, 500, "text/plain", []byte("the database did not answer"))
		return
	}
	respond(w, 200, "application/json", body)
}

// The number a request gives, within its bounds; `otherwise` where it gives none.
func asked(r *http.Request, name string, otherwise, least, most int) int {
	n, err := strconv.Atoi(r.URL.Query().Get(name))
	if err != nil {
		return otherwise
	}
	return min(max(n, least), most)
}

func drawn() int32 {
	return rand.Int32N(numbers) + 1
}

// One row by its key: the one the request names, or one drawn.
func query(w http.ResponseWriter, r *http.Request) {
	var row number
	err := db.QueryRow(r.Context(), selectNumber, asked(r, "id", int(drawn()), 0, 1<<31-1)).Scan(&row.ID, &row.Number)
	if err == pgx.ErrNoRows {
		respond(w, 404, "text/plain", []byte("no such row"))
		return
	}
	answer(w, row, err)
}

// So many rows drawn, each with a command of its own that waits for the answer to the one before.
func drawnRows(ctx context.Context, conn *pgxpool.Conn, count int) ([]number, error) {
	rows := make([]number, count)
	for i := range rows {
		if err := conn.QueryRow(ctx, selectNumber, drawn()).Scan(&rows[i].ID, &rows[i].Number); err != nil {
			return nil, err
		}
	}
	return rows, nil
}

func read(ctx context.Context, count int) ([]number, error) {
	conn, err := db.Acquire(ctx)
	if err != nil {
		return nil, err
	}
	defer conn.Release()
	return drawnRows(ctx, conn, count)
}

// The same rows with new numbers, which are written in one trip and one transaction, in the order of their keys, so that no two
// requests wait for each other.
func update(ctx context.Context, count int) ([]number, error) {
	conn, err := db.Acquire(ctx)
	if err != nil {
		return nil, err
	}
	defer conn.Release()
	rows, err := drawnRows(ctx, conn, count)
	if err != nil {
		return nil, err
	}
	slices.SortFunc(rows, func(a, b number) int { return int(a.ID - b.ID) })
	commands := &pgx.Batch{}
	for i := range rows {
		rows[i].Number = drawn()
		commands.Queue(updateNumber, rows[i].Number, rows[i].ID)
	}
	return rows, conn.SendBatch(ctx, commands).Close()
}

func queries(w http.ResponseWriter, r *http.Request) {
	rows, err := read(r.Context(), asked(r, "count", 1, 1, mostNumbers))
	answer(w, rows, err)
}

func updates(w http.ResponseWriter, r *http.Request) {
	rows, err := update(r.Context(), asked(r, "count", 1, 1, mostNumbers))
	answer(w, rows, err)
}

func items(w http.ResponseWriter, r *http.Request) {
	rows, err := db.Query(r.Context(), selectItems, asked(r, "min", 10, 0, 1<<31-1), asked(r, "max", 50, 0, 1<<31-1), asked(r, "limit", mostItems, 1, mostItems))
	if err != nil {
		answer(w, nil, err)
		return
	}
	found, err := pgx.CollectRows(rows, func(row pgx.CollectableRow) (i item, err error) {
		err = row.Scan(&i.ID, &i.Name, &i.Category, &i.Price, &i.Quantity, &i.Active, &i.Tags, &i.Rating.Score, &i.Rating.Count)
		return i, err
	})
	answer(w, page{found, len(found)}, err)
}

func fail(err error) {
	fmt.Fprintln(os.Stderr, "sql:", err)
	os.Exit(1)
}

func main() {
	args := os.Args[1:]
	connections := 0
	if len(args) == 3 {
		connections, _ = strconv.Atoi(args[2])
	}
	if connections < 1 {
		fmt.Fprintln(os.Stderr, "usage: sql PORT DB CONNECTIONS")
		os.Exit(2)
	}
	config, err := pgxpool.ParseConfig(args[1])
	if err != nil {
		fail(err)
	}
	config.MaxConns = int32(connections)
	if db, err = pgxpool.NewWithConfig(context.Background(), config); err != nil {
		fail(err)
	}

	mux := http.NewServeMux()
	mux.HandleFunc("GET /query", query)
	mux.HandleFunc("GET /queries", queries)
	mux.HandleFunc("GET /updates", updates)
	mux.HandleFunc("GET /page", items)
	server := &http.Server{Addr: ":" + args[0], Handler: mux}
	fail(server.ListenAndServe())
}
