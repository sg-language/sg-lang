// `pool` in Go: the connections to PostgreSQL that the goroutines of a program share (choice 4507). See ../sg/main.sg for what each
// command does and prints. `with_pgxpool.go` has the pool of `pgx`, and `with_sql.go`, built with `-tags stdsql`, that of Go's own
// `database/sql` over the same driver. Here is what the two share: what is asked, by how many, and the command line.
package main

import (
	"context"
	"errors"
	"fmt"
	"os"
	"strconv"
	"sync"
	"time"
)

const usage = "usage: pool single DB TIMES | changed DB TIMES | many DB TASKS CONNECTIONS TIMES | transactions DB TASKS CONNECTIONS TIMES | burst DB TASKS CONNECTIONS OUT | leaving DB TASKS CONNECTIONS OUT | rate DB A_SECOND SECONDS CONNECTIONS OUT | slow DB A_SECOND SECONDS CONNECTIONS OUT | idle DB CONNECTIONS | fat DB CONNECTIONS"

const (
	// How many rows `numbers` has.
	numbers = 10000
	// How long a goroutine waits for a connection in a burst, and when one in ten gives up in `leaving`.
	impatient = time.Second
	leaving   = 50 * time.Millisecond
	// The goroutines of a steady rate, as many as a server has clients.
	clients = 1000
)

const (
	selectNumber  = "select id, number from numbers where id = $1"
	selectFound   = "select number, current_setting('lock_timeout') as setting from numbers where id = $1"
	setTimeout    = "set lock_timeout = 5000"
	selectCurrent = "select number from numbers where id = $1"
	takeAway      = "update numbers set number = number - $1 where id = $2"
	addTo         = "update numbers set number = number + $1 where id = $2"
	selectTwice   = "select $1::bigint * 2"
	sleepShortly  = "select $1::bigint from pg_sleep(0.005)"
	sleepLong     = "select $1::bigint from pg_sleep(0.1)"
	selectText    = "select body from texts where id = $1"
	// What puts a session back as it was opened, and keeps the commands it has prepared: what `deadpool-postgres` in Rust and SG's driver send.
	asNew = "close all; set session authorization default; reset all; unlisten *; select pg_advisory_unlock_all(); discard temp; discard sequences"
)

// Numbers that look drawn, the same in each language: those of Park and Miller.
type drawn struct {
	state int64
}

func drawnFrom(seed int64) *drawn {
	return &drawn{seed*7919 + 1}
}

// One from 0 to `most`, without it.
func (d *drawn) below(most int64) int64 {
	d.state = d.state * 48271 % 2147483647
	return d.state % most
}

// What `count` goroutines give, in their order, or the first error.
func each[T any](count int64, work func(n int64) (T, error)) ([]T, error) {
	found, failed := make([]T, count), make([]error, count)
	var working sync.WaitGroup
	for n := range count {
		working.Go(func() { found[n], failed[n] = work(n) })
	}
	working.Wait()
	return found, errors.Join(failed...)
}

// ---- one goroutine

type seen struct {
	rows, sum int64
}

func ask(ctx context.Context, db *pool, seed, times int64) (seen, error) {
	drawn := drawnFrom(seed)
	var all seen
	for range times {
		id, number, err := db.number(ctx, int32(drawn.below(numbers)+1))
		if err != nil {
			return all, err
		}
		all.rows++
		all.sum += int64(id) + int64(number)
	}
	return all, nil
}

func single(ctx context.Context, address string, times int64) error {
	db, err := open(ctx, address, 1, false)
	if err != nil {
		return err
	}
	defer db.Close()
	all, err := ask(ctx, db, 1, times)
	if err != nil {
		return err
	}
	fmt.Printf("rows %d\nsum %d\n", all.rows, all.sum)
	return nil
}

func changed(ctx context.Context, address string, times int64) error {
	db, err := open(ctx, address, 1, true)
	if err != nil {
		return err
	}
	defer db.Close()
	drawn := drawnFrom(1)
	var clean, sum int64
	for range times {
		number, setting, err := change(ctx, db, int32(drawn.below(numbers)+1))
		if err != nil {
			return err
		}
		sum += int64(number)
		if setting == "0" {
			clean++
		}
	}
	fmt.Printf("clean %d\nsum %d\n", clean, sum)
	return nil
}

func change(ctx context.Context, db *pool, id int32) (number int32, setting string, err error) {
	conn, err := db.take(ctx)
	if err != nil {
		return 0, "", err
	}
	defer conn.giveBack()
	if err := conn.read(ctx, selectFound, id, &number, &setting); err != nil {
		return 0, "", err
	}
	return number, setting, conn.run(ctx, setTimeout)
}

// ---- many goroutines

func many(ctx context.Context, address string, tasks int64, connections int, times int64) error {
	db, err := open(ctx, address, connections, false)
	if err != nil {
		return err
	}
	defer db.Close()
	found, err := each(tasks, func(n int64) (seen, error) { return ask(ctx, db, n+1, times/tasks) })
	if err != nil {
		return err
	}
	var all seen
	for _, one := range found {
		all.rows += one.rows
		all.sum += one.sum
	}
	fmt.Printf("rows %d\nsum %d\n", all.rows, all.sum)
	return nil
}

func moves(ctx context.Context, db *pool, seed, times int64) (int64, error) {
	drawn := drawnFrom(seed)
	var moved int64
	for range times {
		first := drawn.below(numbers-1) + 1
		second := first + 1 + drawn.below(numbers-first)
		delta := drawn.below(1000)
		// What one number loses another gets, the one with the lower key first, so that no two transactions wait for each other.
		count, err := db.move(ctx, int32(first), int32(second), int32(delta))
		if err != nil {
			return 0, err
		}
		moved += count
	}
	return moved, nil
}

func transactions(ctx context.Context, address string, tasks int64, connections int, times int64) error {
	db, err := open(ctx, address, connections, false)
	if err != nil {
		return err
	}
	defer db.Close()
	found, err := each(tasks, func(n int64) (int64, error) { return moves(ctx, db, n+1, times/tasks) })
	if err != nil {
		return err
	}
	var moved int64
	for _, one := range found {
		moved += one
	}
	fmt.Printf("moved %d\n", moved)
	return nil
}

// ---- all at once

// Every connection the pool may have, held at once.
func takeAll(ctx context.Context, db *pool, connections int) ([]*taken, error) {
	var held []*taken
	for range connections {
		conn, err := db.take(ctx)
		if err != nil {
			return held, err
		}
		held = append(held, conn)
	}
	return held, nil
}

func giveAllBack(held []*taken) {
	for _, conn := range held {
		conn.giveBack()
	}
}

// All of them, each asked for an answer of its own; gives how many were right.
func every(ctx context.Context, db *pool, connections int) (int64, error) {
	held, err := takeAll(ctx, db, connections)
	defer giveAllBack(held)
	if err != nil {
		return 0, err
	}
	var right int64
	for n, conn := range held {
		var answer int64
		if err := conn.read(ctx, selectTwice, int64(n), &answer); err != nil {
			return 0, err
		}
		if answer == int64(n)*2 {
			right++
		}
	}
	return right, nil
}

type waited struct {
	asked, done time.Duration
	how         string
}

func wait(ctx context.Context, db *pool, start time.Time, n int64, leaves bool) (waited, error) {
	one := waited{asked: time.Since(start), how: "in"}
	patience, how := impatient, "late"
	if leaves {
		patience, how = leaving, "left"
	}
	within, stop := context.WithTimeout(ctx, patience)
	conn, err := db.take(within)
	stop()
	one.done = time.Since(start)
	if errors.Is(err, context.DeadlineExceeded) {
		one.how = how
		return one, nil
	}
	if err != nil {
		return one, err
	}
	defer conn.giveBack()
	var answer int64
	if err := conn.read(ctx, sleepShortly, n, &answer); err != nil {
		return one, err
	}
	if answer != n {
		one.how = "wrong"
	}
	return one, nil
}

func burst(ctx context.Context, address string, tasks int64, connections int, out string, leaving bool) error {
	db, err := open(ctx, address, connections, false)
	if err != nil {
		return err
	}
	defer db.Close()
	// Every connection is open before the first goroutine asks.
	if _, err := every(ctx, db, connections); err != nil {
		return err
	}
	start := time.Now()
	found, err := each(tasks, func(n int64) (waited, error) { return wait(ctx, db, start, n, leaving && n%10 == 9) })
	if err != nil {
		return err
	}
	text := make([]byte, 0, 1048576)
	wrong := 0
	for _, one := range found {
		if one.how == "wrong" {
			wrong++
		}
		text = fmt.Appendf(text, "%d %d %s\n", one.asked.Nanoseconds(), one.done.Nanoseconds(), one.how)
	}
	if err := os.WriteFile(out, text, 0o644); err != nil {
		return err
	}
	// After it the pool has all it had.
	after, err := every(ctx, db, connections)
	if err != nil {
		return err
	}
	fmt.Printf("asked %d\nwrong %d\nafter %d\n", tasks, wrong, after)
	return nil
}

// ---- a steady rate

type took struct {
	time.Duration
	slow bool
}

// Every `clients`th command of the run from `first` on, each at its moment. One that is due while the one before it is under way counts
// from when it was due; one the goroutine has slept until counts from when it is awake.
func askInTime(ctx context.Context, db *pool, start time.Time, first, aSecond, count int64, slowly bool) ([]took, error) {
	drawn := drawnFrom(first + 1)
	var all []took
	for call := first; call < count; call += clients {
		from := start.Add(time.Duration(call) * time.Second / time.Duration(aSecond))
		if early := time.Until(from); early > 0 {
			time.Sleep(early)
			from = time.Now()
		}
		slow := slowly && call%10 == 9
		var err error
		if slow {
			var answer int64
			err = db.read(ctx, sleepLong, call, &answer)
		} else {
			_, _, err = db.number(ctx, int32(drawn.below(numbers)+1))
		}
		if err != nil {
			return nil, err
		}
		all = append(all, took{time.Since(from), slow})
	}
	return all, nil
}

func rate(ctx context.Context, address string, aSecond, seconds int64, connections int, out string, slowly bool) error {
	db, err := open(ctx, address, connections, false)
	if err != nil {
		return err
	}
	defer db.Close()
	if _, err := every(ctx, db, connections); err != nil {
		return err
	}
	start := time.Now()
	found, err := each(clients, func(first int64) ([]took, error) {
		return askInTime(ctx, db, start, first, aSecond, aSecond*seconds, slowly)
	})
	if err != nil {
		return err
	}
	text := make([]byte, 0, 1048576)
	calls := 0
	for _, all := range found {
		for _, one := range all {
			text = strconv.AppendInt(text, one.Nanoseconds(), 10)
			if one.slow {
				text = append(text, " slow"...)
			}
			text = append(text, '\n')
			calls++
		}
	}
	if err := os.WriteFile(out, text, 0o644); err != nil {
		return err
	}
	fmt.Printf("calls %d\n", calls)
	return nil
}

// ---- connections that wait to be used

func idle(ctx context.Context, address string, connections int) error {
	db, err := open(ctx, address, connections, false)
	if err != nil {
		return err
	}
	defer db.Close()
	right, err := every(ctx, db, connections)
	if err != nil {
		return err
	}
	fmt.Printf("right %d\nopen %d\n", right, db.opened())
	return nil
}

func readAll(ctx context.Context, db *pool, connections int) (int, error) {
	held, err := takeAll(ctx, db, connections)
	defer giveAllBack(held)
	if err != nil {
		return 0, err
	}
	bytes := 0
	for _, conn := range held {
		var body string
		if err := conn.read(ctx, selectText, int64(1), &body); err != nil {
			return 0, err
		}
		bytes += len(body)
	}
	return bytes, nil
}

func fat(ctx context.Context, address string, connections int) error {
	db, err := open(ctx, address, connections, false)
	if err != nil {
		return err
	}
	defer db.Close()
	bytes, err := readAll(ctx, db, connections)
	if err != nil {
		return err
	}
	fmt.Printf("bytes %d\nopen %d\n", bytes, db.opened())
	return nil
}

// ---- the command line

func fail() {
	fmt.Fprintln(os.Stderr, usage)
	os.Exit(2)
}

func number(text string, most int64) int64 {
	n, err := strconv.ParseInt(text, 10, 64)
	if err != nil || n < 1 || n > most {
		fail()
	}
	return n
}

func run(ctx context.Context, args []string) error {
	const most = 1_000_000_000
	if len(args) < 3 {
		fail()
	}
	command, address, first := args[0], args[1], number(args[2], most)
	switch {
	case command == "single" && len(args) == 3:
		return single(ctx, address, first)
	case command == "changed" && len(args) == 3:
		return changed(ctx, address, first)
	case command == "idle" && len(args) == 3:
		return idle(ctx, address, int(number(args[2], 1000)))
	case command == "fat" && len(args) == 3:
		return fat(ctx, address, int(number(args[2], 1000)))
	case command == "many" && len(args) == 5:
		return many(ctx, address, first, int(number(args[3], 1000)), number(args[4], most))
	case command == "transactions" && len(args) == 5:
		return transactions(ctx, address, first, int(number(args[3], 1000)), number(args[4], most))
	case (command == "burst" || command == "leaving") && len(args) == 5:
		return burst(ctx, address, first, int(number(args[3], 1000)), args[4], command == "leaving")
	case (command == "rate" || command == "slow") && len(args) == 6:
		return rate(ctx, address, first, number(args[3], 3600), int(number(args[4], 1000)), args[5], command == "slow")
	}
	fail()
	return nil
}

func main() {
	if err := run(context.Background(), os.Args[1:]); err != nil {
		fmt.Fprintln(os.Stderr, "pool:", err)
		os.Exit(1)
	}
}
