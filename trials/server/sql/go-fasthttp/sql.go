// The server of HTTP with PostgreSQL behind it in Go, on `fasthttp` and `pgxpool`: what `../README.md` says every server of this folder
// answers.
//
//	sql PORT DB CONNECTIONS
//
// How the server and its pool are made (a server and a listener of its own, `reuseport`, for each processor, and one pool for all of them) is
// that of `frameworks/go-fasthttp` of HttpArena (https://github.com/http-arena/HttpArena, commit 3ac680cc, MIT, (c) 2026 Diogo Martins),
// and so is the page of items. The rows of numbers are those of TechEmpower's tests, written here.
package main

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"math/rand/v2"
	"os"
	"runtime"
	"slices"
	"strconv"
	"sync"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"
	"github.com/valyala/fasthttp"
	"github.com/valyala/fasthttp/reuseport"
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

func respond(ctx *fasthttp.RequestCtx, status int, kind string, body []byte) {
	ctx.SetStatusCode(status)
	ctx.SetContentType(kind)
	ctx.SetBody(body)
}

// What was found as JSON, or 500 where the database refused.
func answer(ctx *fasthttp.RequestCtx, found any, err error) {
	var body []byte
	if err == nil {
		body, err = json.Marshal(found)
	}
	if err != nil {
		fmt.Fprintln(os.Stderr, "sql:", err)
		respond(ctx, 500, "text/plain", []byte("the database did not answer"))
		return
	}
	respond(ctx, 200, "application/json", body)
}

// The number a request gives, within its bounds; `otherwise` where it gives none.
func asked(ctx *fasthttp.RequestCtx, name string, otherwise, least, most int) int {
	n, err := strconv.Atoi(string(ctx.QueryArgs().Peek(name)))
	if err != nil {
		return otherwise
	}
	return min(max(n, least), most)
}

func drawn() int32 {
	return rand.Int32N(numbers) + 1
}

// One row by its key: the one the request names, or one drawn.
func query(ctx *fasthttp.RequestCtx) {
	var row number
	err := db.QueryRow(context.Background(), selectNumber, asked(ctx, "id", int(drawn()), 0, 1<<31-1)).Scan(&row.ID, &row.Number)
	if err == pgx.ErrNoRows {
		respond(ctx, 404, "text/plain", []byte("no such row"))
		return
	}
	answer(ctx, row, err)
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

func queries(ctx *fasthttp.RequestCtx) {
	rows, err := read(context.Background(), asked(ctx, "count", 1, 1, mostNumbers))
	answer(ctx, rows, err)
}

func updates(ctx *fasthttp.RequestCtx) {
	rows, err := update(context.Background(), asked(ctx, "count", 1, 1, mostNumbers))
	answer(ctx, rows, err)
}

func items(ctx *fasthttp.RequestCtx) {
	rows, err := db.Query(context.Background(), selectItems, asked(ctx, "min", 10, 0, 1<<31-1), asked(ctx, "max", 50, 0, 1<<31-1), asked(ctx, "limit", mostItems, 1, mostItems))
	if err != nil {
		answer(ctx, nil, err)
		return
	}
	found, err := pgx.CollectRows(rows, func(row pgx.CollectableRow) (i item, err error) {
		err = row.Scan(&i.ID, &i.Name, &i.Category, &i.Price, &i.Quantity, &i.Active, &i.Tags, &i.Rating.Score, &i.Rating.Count)
		return i, err
	})
	answer(ctx, page{found, len(found)}, err)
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

	handler := func(ctx *fasthttp.RequestCtx) {
		if !ctx.IsGet() {
			respond(ctx, 405, "text/plain", []byte("method not allowed"))
			return
		}
		switch string(ctx.Path()) {
		case "/query":
			query(ctx)
		case "/queries":
			queries(ctx)
		case "/updates":
			updates(ctx)
		case "/page":
			items(ctx)
		default:
			respond(ctx, 404, "text/plain", []byte("not found"))
		}
	}
	var wg sync.WaitGroup
	for range runtime.NumCPU() {
		listener, err := reuseport.Listen("tcp4", ":"+args[0])
		if err != nil {
			fail(err)
		}
		wg.Go(func() { fail((&fasthttp.Server{Handler: handler}).Serve(listener)) })
	}
	wg.Wait()
}
