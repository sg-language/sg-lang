//go:build stdsql

// The calls of Go's own `database/sql`, the same for every database, over `pgx`, which prepares and keeps the commands as it does under its
// own calls. A pool of one connection, taken once, so that one is all there is. It has no call for commands sent together.
package main

import (
	"context"
	"database/sql"
	"encoding/json"
	"errors"
	"fmt"
	"math/rand/v2"
	"time"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgtype"
	"github.com/jackc/pgx/v5/stdlib"
	"github.com/shopspring/decimal"
)

func pause(most int64) int64 {
	return rand.Int64N(most)
}

type database struct {
	*sql.Conn
	pool *sql.DB
}

func (db *database) Close() {
	db.Conn.Close()
	db.pool.Close()
}

func open(ctx context.Context, address string) (*database, error) {
	config, err := pgx.ParseConfig(address)
	if err != nil {
		return nil, err
	}
	config.BuildContextWatcherHandler = stopping
	pool := stdlib.OpenDB(*config)
	pool.SetMaxOpenConns(1)
	conn, err := pool.Conn(ctx)
	if err != nil {
		pool.Close()
		return nil, err
	}
	return &database{conn, pool}, nil
}

func server(ctx context.Context, address string) error {
	conn, err := open(ctx, address)
	if err != nil {
		return err
	}
	defer conn.Close()
	var version string
	if err := conn.QueryRowContext(ctx, "select version()").Scan(&version); err != nil {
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
	defer conn.Close()
	drawn := drawnFrom(1)
	var seen numbers
	for range times {
		var id, number int32
		if err := conn.QueryRowContext(ctx, selectNumber, drawn.below(10000)+1).Scan(&id, &number); err != nil {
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
	defer conn.Close()
	drawn := drawnFrom(1)
	var seen numbers
	for range times {
		var id, number int32
		within, stop := context.WithTimeout(ctx, enough)
		err := conn.QueryRowContext(within, selectNumber, drawn.below(10000)+1).Scan(&id, &number)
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
	defer conn.Close()
	drawn := drawnFrom(1)
	var seen numbers
	for range times {
		for n := range count {
			var id, number int32
			if err := conn.QueryRowContext(ctx, fmt.Sprintf("%s limit %d", selectNumber, n+1), drawn.below(10000)+1).Scan(&id, &number); err != nil {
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
	defer conn.Close()
	var seen events
	for range times {
		rows, err := conn.QueryContext(ctx, selectEvents)
		if err != nil {
			return err
		}
		var id int64
		var customer int32
		var amount float64
		// The bytes of the row itself, there until the next one.
		var note sql.RawBytes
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
	defer conn.Close()
	types := pgtype.NewMap()
	var seen entries
	epoch := time.Unix(0, 0).UTC()
	for range times {
		rows, err := conn.QueryContext(ctx, selectEntries)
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
			var said []byte
			var marks []int32
			var note sql.RawBytes
			var paid pgtype.Bool
			if err := rows.Scan(&id, &token, &amount, &day, &at, &created, &said, types.SQLScanner(&marks), &note, &paid); err != nil {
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
				var held details
				if err := json.Unmarshal(said, &held); err != nil {
					return err
				}
				seen.details(&held)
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
	defer conn.Close()
	var seen products
	for range times {
		rows, err := conn.QueryContext(ctx, selectProducts)
		if err != nil {
			return err
		}
		var all []product
		for rows.Next() {
			var p product
			if err := rows.Scan(&p.ID, &p.Name, &p.Category, &p.Price, &p.Stock, &p.Weight, &p.Active, &p.Created); err != nil {
				return err
			}
			all = append(all, p)
		}
		if err := rows.Err(); err != nil {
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
	defer conn.Close()
	var seen broads
	for range times {
		var b broad
		err := conn.QueryRowContext(ctx, selectBroad, 1).Scan(&b.ID, &b.TextA, &b.TextB, &b.TextC, &b.TextD, &b.TextE, &b.TextF, &b.TextG, &b.TextH, &b.TextI, &b.TextJ, &b.WholeA, &b.WholeB, &b.WholeC,
			&b.WholeD, &b.WholeE, &b.WholeF, &b.WholeG, &b.WholeH, &b.WholeI, &b.WholeJ, &b.PartA, &b.PartB, &b.PartC, &b.PartD, &b.PartE, &b.PartF,
			&b.PartG, &b.PartH, &b.PartI, &b.PartJ, &b.FlagA, &b.FlagB, &b.FlagC, &b.FlagD, &b.FlagE, &b.MomentA, &b.MomentB, &b.MomentC, &b.MomentD)
		if err != nil {
			return err
		}
		seen.add(&b)
	}
	seen.show()
	return nil
}

func insert(ctx context.Context, address string, count int64) error {
	conn, err := open(ctx, address)
	if err != nil {
		return err
	}
	defer conn.Close()
	tx, err := conn.BeginTx(ctx, nil)
	if err != nil {
		return err
	}
	defer tx.Rollback()
	var rows int64
	for id := int64(1); id <= count; id++ {
		e := eventOf(id)
		done, err := tx.ExecContext(ctx, insertEvent, e.id, e.customer, e.amount, e.note, e.created)
		if err != nil {
			return err
		}
		changed, err := done.RowsAffected()
		if err != nil {
			return err
		}
		rows += changed
	}
	if err := tx.Commit(); err != nil {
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
	defer conn.Close()
	var ids int64
	for id := int64(1); id <= count; id++ {
		e := eventOf(id)
		var given int64
		if err := conn.QueryRowContext(ctx, insertOrder, e.customer, e.amount, e.note, e.created).Scan(&given); err != nil {
			return err
		}
		ids += given
	}
	fmt.Printf("ids %d\n", ids)
	return nil
}

var errNoCall = errors.New("database/sql has no call for this")

func batch(context.Context, string, int64, int64) error {
	return errNoCall
}

func copyIn(context.Context, string, int64) error {
	return errNoCall
}

func mixed(context.Context, string, int64) error {
	return errNoCall
}

// The five commands of `pgbench`, each waiting for the answer of the one before.
func move(ctx context.Context, conn *database, options *sql.TxOptions, t transfer) (int64, error) {
	tx, err := conn.BeginTx(ctx, options)
	if err != nil {
		return 0, err
	}
	defer tx.Rollback()
	var balance int32
	if _, err := tx.ExecContext(ctx, updateAccount, t.delta, t.account); err != nil {
		return 0, err
	}
	if err := tx.QueryRowContext(ctx, selectAccount, t.account).Scan(&balance); err != nil {
		return 0, err
	}
	if _, err := tx.ExecContext(ctx, updateTeller, t.delta, t.teller); err != nil {
		return 0, err
	}
	if _, err := tx.ExecContext(ctx, updateBranch, t.delta, t.branch); err != nil {
		return 0, err
	}
	if _, err := tx.ExecContext(ctx, insertHistory, t.teller, t.branch, t.account, t.delta); err != nil {
		return 0, err
	}
	return int64(balance), tx.Commit()
}

func transfers(ctx context.Context, address string, times int64) error {
	conn, err := open(ctx, address)
	if err != nil {
		return err
	}
	defer conn.Close()
	var branches, balances int64
	if err := conn.QueryRowContext(ctx, countBranches).Scan(&branches); err != nil {
		return err
	}
	drawn := drawnFrom(1)
	for range times {
		balance, err := move(ctx, conn, nil, transferOf(drawn, branches))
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
	defer conn.Close()
	if _, err := conn.ExecContext(ctx, "set synchronous_commit = on"); err != nil {
		return 0, err
	}
	var branches, moved int64
	if err := conn.QueryRowContext(ctx, countBranches).Scan(&branches); err != nil {
		return 0, err
	}
	drawn := drawnFrom(seed)
	for range times {
		t := transferOf(drawn, branches)
		if err := retried(func() error {
			_, err := move(ctx, conn, &sql.TxOptions{Isolation: sql.LevelSerializable}, t)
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
	defer conn.Close()
	var count, bytes, sum int64
	if err := conn.QueryRowContext(ctx, "select count(*) from texts").Scan(&count); err != nil {
		return err
	}
	for n := range times {
		var body string
		if err := conn.QueryRowContext(ctx, selectText, n%count+1).Scan(&body); err != nil {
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
	defer conn.Close()
	var count int64
	if err := conn.QueryRowContext(ctx, "select count(*) from documents").Scan(&count); err != nil {
		return err
	}
	var seen orders
	for n := range times {
		var body []byte
		if err := conn.QueryRowContext(ctx, selectDocument, n%count+1).Scan(&body); err != nil {
			return err
		}
		var found order
		if err := json.Unmarshal(body, &found); err != nil {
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
	defer conn.Close()
	var cut, answers int64
	ask := func(limit time.Duration, text string, n int64) (int64, error) {
		within, stop := context.WithTimeout(ctx, limit)
		defer stop()
		var answer int64
		err := conn.QueryRowContext(within, text, n).Scan(&answer)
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
