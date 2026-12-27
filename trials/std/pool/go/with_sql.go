//go:build stdsql

// The pool of Go's own `database/sql`, the same for every database, over `pgx`. It keeps two idle connections unless it is told to keep as
// many as it may have, which its documentation asks for, and gives a connection that comes back to any of those that wait.
package main

import (
	"context"
	"database/sql"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/stdlib"
)

type pool struct {
	*sql.DB
}

type taken struct {
	*sql.Conn
}

// A pool of `most` connections; with `clean` each session is put back before it is given again.
func open(ctx context.Context, address string, most int, clean bool) (*pool, error) {
	config, err := pgx.ParseConfig(address)
	if err != nil {
		return nil, err
	}
	var options []stdlib.OptionOpenDB
	if clean {
		options = append(options, stdlib.OptionResetSession(func(ctx context.Context, conn *pgx.Conn) error {
			_, err := conn.PgConn().Exec(ctx, asNew).ReadAll()
			return err
		}))
	}
	made := stdlib.OpenDB(*config, options...)
	made.SetMaxOpenConns(most)
	made.SetMaxIdleConns(most)
	return &pool{made}, nil
}

func (db *pool) opened() int {
	return db.Stats().OpenConnections
}

func (db *pool) number(ctx context.Context, key int32) (id, number int32, err error) {
	err = db.QueryRowContext(ctx, selectNumber, key).Scan(&id, &number)
	return id, number, err
}

func (db *pool) read(ctx context.Context, text string, value int64, into *int64) error {
	return db.QueryRowContext(ctx, text, value).Scan(into)
}

func (db *pool) move(ctx context.Context, first, second, delta int32) (int64, error) {
	tx, err := db.BeginTx(ctx, nil)
	if err != nil {
		return 0, err
	}
	defer tx.Rollback()
	var number int32
	if err := tx.QueryRowContext(ctx, selectCurrent, first).Scan(&number); err != nil {
		return 0, err
	}
	if _, err := tx.ExecContext(ctx, takeAway, delta, first); err != nil {
		return 0, err
	}
	done, err := tx.ExecContext(ctx, addTo, delta, second)
	if err != nil {
		return 0, err
	}
	moved, err := done.RowsAffected()
	if err != nil {
		return 0, err
	}
	return moved, tx.Commit()
}

func (db *pool) take(ctx context.Context) (*taken, error) {
	conn, err := db.Conn(ctx)
	if err != nil {
		return nil, err
	}
	return &taken{conn}, nil
}

func (conn *taken) giveBack() {
	conn.Close()
}

func (conn *taken) read(ctx context.Context, text string, value any, into ...any) error {
	return conn.QueryRowContext(ctx, text, value).Scan(into...)
}

func (conn *taken) run(ctx context.Context, text string) error {
	_, err := conn.ExecContext(ctx, text)
	return err
}
