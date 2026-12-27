//go:build !stdsql

// The calls of `pgx`, which most programs in Go that know their database is PostgreSQL take. It prepares a command the first time a
// connection runs it and keeps 512 of them, so nothing is prepared by hand.
package main

import (
	"context"
	"fmt"
	"math/rand/v2"
	"time"

	shopspring "github.com/jackc/pgx-shopspring-decimal"
	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgtype"
	"github.com/shopspring/decimal"
)

func pause(most int64) int64 {
	return rand.Int64N(most)
}

func open(ctx context.Context, address string) (*pgx.Conn, error) {
	config, err := pgx.ParseConfig(address)
	if err != nil {
		return nil, err
	}
	config.BuildContextWatcherHandler = stopping
	conn, err := pgx.ConnectConfig(ctx, config)
	if err != nil {
		return nil, err
	}
	shopspring.Register(conn.TypeMap())
	return conn, nil
}

func server(ctx context.Context, address string) error {
	conn, err := open(ctx, address)
	if err != nil {
		return err
	}
	defer conn.Close(ctx)
	var version string
	if err := conn.QueryRow(ctx, "select version()").Scan(&version); err != nil {
		return err
	}
	fmt.Println(version)
	return nil
}

func one(ctx context.Context, address string, times int64) error {
	conn, err := open(ctx, address)
	if err != nil {
		return err
	}
	defer conn.Close(ctx)
	drawn := drawnFrom(1)
	var seen numbers
	for range times {
		var id, number int32
		if err := conn.QueryRow(ctx, selectNumber, drawn.below(10000)+1).Scan(&id, &number); err != nil {
			return err
		}
		seen.add(id, number)
	}
	seen.show()
	return nil
}

func limited(ctx context.Context, address string, times int64) error {
	conn, err := open(ctx, address)
	if err != nil {
		return err
	}
	defer conn.Close(ctx)
	drawn := drawnFrom(1)
	var seen numbers
	for range times {
		var id, number int32
		within, stop := context.WithTimeout(ctx, enough)
		err := conn.QueryRow(within, selectNumber, drawn.below(10000)+1).Scan(&id, &number)
		stop()
		if err != nil {
			return err
		}
		seen.add(id, number)
	}
	seen.show()
	return nil
}

func statements(ctx context.Context, address string, count, times int64) error {
	conn, err := open(ctx, address)
	if err != nil {
		return err
	}
	defer conn.Close(ctx)
	drawn := drawnFrom(1)
	var seen numbers
	for range times {
		for n := range count {
			var id, number int32
			if err := conn.QueryRow(ctx, fmt.Sprintf("%s limit %d", selectNumber, n+1), drawn.below(10000)+1).Scan(&id, &number); err != nil {
				return err
			}
			seen.add(id, number)
		}
	}
	seen.show()
	return nil
}

func rows(ctx context.Context, address string, times int64) error {
	conn, err := open(ctx, address)
	if err != nil {
		return err
	}
	defer conn.Close(ctx)
	var seen events
	for range times {
		rows, err := conn.Query(ctx, selectEvents)
		if err != nil {
			return err
		}
		var id int64
		var customer int32
		var amount float64
		// The bytes of the row itself, there until the next one.
		var note pgtype.DriverBytes
		var created time.Time
		for rows.Next() {
			if err := rows.Scan(&id, &customer, &amount, &note, &created); err != nil {
				return err
			}
			seen.add(id, customer, amount, note, created)
		}
		if err := rows.Err(); err != nil {
			return err
		}
	}
	seen.show()
	return nil
}

func wide(ctx context.Context, address string, times int64) error {
	conn, err := open(ctx, address)
	if err != nil {
		return err
	}
	defer conn.Close(ctx)
	var seen entries
	epoch := time.Unix(0, 0).UTC()
	for range times {
		rows, err := conn.Query(ctx, selectEntries)
		if err != nil {
			return err
		}
		for rows.Next() {
			var id int64
			var token pgtype.UUID
			var amount decimal.NullDecimal
			var day pgtype.Date
			var at pgtype.Time
			var created pgtype.Timestamptz
			var said *details
			var marks []int32
			var note pgtype.DriverBytes
			var paid pgtype.Bool
			if err := rows.Scan(&id, &token, &amount, &day, &at, &created, &said, &marks, &note, &paid); err != nil {
				return err
			}
			seen.rows++
			seen.ids += id
			if token.Valid {
				seen.tokens += int64(token.Bytes[0]) + int64(token.Bytes[15])
			} else {
				seen.nulls++
			}
			if amount.Valid {
				seen.amounts = seen.amounts.Add(amount.Decimal)
			} else {
				seen.nulls++
			}
			if day.Valid {
				seen.days += int64(day.Time.Sub(epoch) / (24 * time.Hour))
			} else {
				seen.nulls++
			}
			if at.Valid {
				seen.clocks += at.Microseconds / 1000
			} else {
				seen.nulls++
			}
			if created.Valid {
				seen.moments += created.Time.UnixMilli() - start
			} else {
				seen.nulls++
			}
			if said != nil {
				seen.details(said)
			} else {
				seen.nulls++
			}
			if marks != nil {
				for _, mark := range marks {
					seen.marks += int64(mark)
				}
			} else {
				seen.nulls++
			}
			if note != nil {
				seen.bytes += int64(len(note))
			} else {
				seen.nulls++
			}
			if !paid.Valid {
				seen.nulls++
			} else if paid.Bool {
				seen.paid++
			}
		}
		if err := rows.Err(); err != nil {
			return err
		}
	}
	seen.show()
	return nil
}

func typed(ctx context.Context, address string, times int64) error {
	conn, err := open(ctx, address)
	if err != nil {
		return err
	}
	defer conn.Close(ctx)
	var seen products
	for range times {
		rows, err := conn.Query(ctx, selectProducts)
		if err != nil {
			return err
		}
		all, err := pgx.CollectRows(rows, pgx.RowToStructByName[product])
		if err != nil {
			return err
		}
		for i := range all {
			seen.add(&all[i])
		}
	}
	seen.show()
	return nil
}

func broadly(ctx context.Context, address string, times int64) error {
	conn, err := open(ctx, address)
	if err != nil {
		return err
	}
	defer conn.Close(ctx)
	var seen broads
	for range times {
		rows, err := conn.Query(ctx, selectBroad, 1)
		if err != nil {
			return err
		}
		found, err := pgx.CollectExactlyOneRow(rows, pgx.RowToStructByName[broad])
		if err != nil {
			return err
		}
		seen.add(&found)
	}
	seen.show()
	return nil
}

func insert(ctx context.Context, address string, count int64) error {
	conn, err := open(ctx, address)
	if err != nil {
		return err
	}
	defer conn.Close(ctx)
	tx, err := conn.Begin(ctx)
	if err != nil {
		return err
	}
	defer tx.Rollback(ctx)
	var rows int64
	for id := int64(1); id <= count; id++ {
		e := eventOf(id)
		done, err := tx.Exec(ctx, insertEvent, e.id, e.customer, e.amount, e.note, e.created)
		if err != nil {
			return err
		}
		rows += done.RowsAffected()
	}
	if err := tx.Commit(ctx); err != nil {
		return err
	}
	fmt.Printf("rows %d\n", rows)
	return nil
}

func insertEach(ctx context.Context, address string, count int64) error {
	conn, err := open(ctx, address)
	if err != nil {
		return err
	}
	defer conn.Close(ctx)
	var ids int64
	for id := int64(1); id <= count; id++ {
		e := eventOf(id)
		var given int64
		if err := conn.QueryRow(ctx, insertOrder, e.customer, e.amount, e.note, e.created).Scan(&given); err != nil {
			return err
		}
		ids += given
	}
	fmt.Printf("ids %d\n", ids)
	return nil
}

// Sends the commands of a batch in one trip, in a transaction of their own, and gives how many rows they changed.
func send(ctx context.Context, conn *pgx.Conn, commands *pgx.Batch) (int64, error) {
	answers := conn.SendBatch(ctx, commands)
	var rows int64
	for range commands.Len() {
		done, err := answers.Exec()
		if err != nil {
			answers.Close()
			return 0, err
		}
		rows += done.RowsAffected()
	}
	return rows, answers.Close()
}

func batch(ctx context.Context, address string, count, size int64) error {
	conn, err := open(ctx, address)
	if err != nil {
		return err
	}
	defer conn.Close(ctx)
	var rows int64
	for next := int64(1); next <= count; {
		commands := &pgx.Batch{}
		for ; next <= count && int64(commands.Len()) < size; next++ {
			e := eventOf(next)
			commands.Queue(insertEvent, e.id, e.customer, e.amount, e.note, e.created)
		}
		changed, err := send(ctx, conn, commands)
		if err != nil {
			return err
		}
		rows += changed
	}
	fmt.Printf("rows %d\n", rows)
	return nil
}

func copyIn(ctx context.Context, address string, count int64) error {
	conn, err := open(ctx, address)
	if err != nil {
		return err
	}
	defer conn.Close(ctx)
	next := int64(1)
	rows, err := conn.CopyFrom(ctx, pgx.Identifier{"events"}, []string{"id", "customer", "amount", "note", "created"}, pgx.CopyFromFunc(func() ([]any, error) {
		if next > count {
			return nil, nil
		}
		e := eventOf(next)
		next++
		return []any{e.id, e.customer, e.amount, e.note, e.created}, nil
	}))
	if err != nil {
		return err
	}
	fmt.Printf("rows %d\n", rows)
	return nil
}

func mixed(ctx context.Context, address string, batches int64) error {
	conn, err := open(ctx, address)
	if err != nil {
		return err
	}
	defer conn.Close(ctx)
	var branches, rows int64
	if err := conn.QueryRow(ctx, countBranches).Scan(&branches); err != nil {
		return err
	}
	drawn := drawnFrom(1)
	for b := range batches {
		first := b*4 + 1
		commands := &pgx.Batch{}
		for id := first; id < first+4; id++ {
			e := eventOf(id)
			commands.Queue(insertEvent, e.id, e.customer, e.amount, e.note, e.created)
		}
		delta := drawn.below(10001) - 5000
		teller := drawn.below(branches*tellers) + 1
		branch := drawn.below(branches) + 1
		account := drawn.below(branches*accounts) + 1
		commands.Queue(updateAccount, delta, account)
		commands.Queue(updateTeller, delta, teller)
		commands.Queue(updateBranch, delta, branch)
		commands.Queue(insertHistory, teller, branch, account, delta)
		commands.Queue(updateEvent, "changed", first)
		commands.Queue(deleteEvent, first+1)
		changed, err := send(ctx, conn, commands)
		if err != nil {
			return err
		}
		rows += changed
	}
	fmt.Printf("rows %d\n", rows)
	return nil
}

// The five commands of `pgbench`, each waiting for the answer of the one before.
func move(ctx context.Context, conn *pgx.Conn, options pgx.TxOptions, t transfer) (int64, error) {
	var balance int32
	err := pgx.BeginTxFunc(ctx, conn, options, func(tx pgx.Tx) error {
		if _, err := tx.Exec(ctx, updateAccount, t.delta, t.account); err != nil {
			return err
		}
		if err := tx.QueryRow(ctx, selectAccount, t.account).Scan(&balance); err != nil {
			return err
		}
		if _, err := tx.Exec(ctx, updateTeller, t.delta, t.teller); err != nil {
			return err
		}
		if _, err := tx.Exec(ctx, updateBranch, t.delta, t.branch); err != nil {
			return err
		}
		_, err := tx.Exec(ctx, insertHistory, t.teller, t.branch, t.account, t.delta)
		return err
	})
	return int64(balance), err
}

func transfers(ctx context.Context, address string, times int64) error {
	conn, err := open(ctx, address)
	if err != nil {
		return err
	}
	defer conn.Close(ctx)
	var branches, balances int64
	if err := conn.QueryRow(ctx, countBranches).Scan(&branches); err != nil {
		return err
	}
	drawn := drawnFrom(1)
	for range times {
		balance, err := move(ctx, conn, pgx.TxOptions{}, transferOf(drawn, branches))
		if err != nil {
			return err
		}
		balances += balance
	}
	fmt.Printf("done %d\nbalances %d\n", times, balances)
	return nil
}

func moves(ctx context.Context, address string, seed, times int64) (int64, error) {
	conn, err := open(ctx, address)
	if err != nil {
		return 0, err
	}
	defer conn.Close(ctx)
	if _, err := conn.Exec(ctx, "set synchronous_commit = on"); err != nil {
		return 0, err
	}
	var branches, moved int64
	if err := conn.QueryRow(ctx, countBranches).Scan(&branches); err != nil {
		return 0, err
	}
	drawn := drawnFrom(seed)
	for range times {
		t := transferOf(drawn, branches)
		if err := retried(func() error {
			_, err := move(ctx, conn, pgx.TxOptions{IsoLevel: pgx.Serializable}, t)
			return err
		}); err != nil {
			return 0, err
		}
		moved += t.delta
	}
	return moved, nil
}

func texts(ctx context.Context, address string, times int64) error {
	conn, err := open(ctx, address)
	if err != nil {
		return err
	}
	defer conn.Close(ctx)
	var count, bytes, sum int64
	if err := conn.QueryRow(ctx, "select count(*) from texts").Scan(&count); err != nil {
		return err
	}
	for n := range times {
		var body string
		if err := conn.QueryRow(ctx, selectText, n%count+1).Scan(&body); err != nil {
			return err
		}
		bytes += int64(len(body))
		sum += int64(body[0]) + int64(body[len(body)-1])
	}
	fmt.Printf("bytes %d\nsum %d\n", bytes, sum)
	return nil
}

func documents(ctx context.Context, address string, times int64) error {
	conn, err := open(ctx, address)
	if err != nil {
		return err
	}
	defer conn.Close(ctx)
	var count int64
	if err := conn.QueryRow(ctx, "select count(*) from documents").Scan(&count); err != nil {
		return err
	}
	var seen orders
	for n := range times {
		var found order
		if err := conn.QueryRow(ctx, selectDocument, n%count+1).Scan(&found); err != nil {
			return err
		}
		seen.add(&found)
	}
	seen.show()
	return nil
}

func cut(ctx context.Context, address string, times int64) error {
	conn, err := open(ctx, address)
	if err != nil {
		return err
	}
	defer conn.Close(ctx)
	var cut, answers int64
	ask := func(limit time.Duration, text string, n int64) (int64, error) {
		within, stop := context.WithTimeout(ctx, limit)
		defer stop()
		var answer int64
		err := conn.QueryRow(within, text, n).Scan(&answer)
		return answer, err
	}
	for n := int64(1); n <= times; n++ {
		if _, err := ask(short, "select $1::bigint from pg_sleep(30)", n); err != nil {
			if !ended(err) {
				return err
			}
			cut++
		}
		answer, err := ask(enough, "select $1::bigint * 2", n)
		if err != nil {
			return err
		}
		if answer == n*2 {
			answers++
		}
	}
	fmt.Printf("cut %d\nanswers %d\n", cut, answers)
	return nil
}
