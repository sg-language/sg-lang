//go:build !stdsql

// The pool of `pgx`, which most programs in Go that know their database is PostgreSQL take. It has no limit of its own on how long one
// waits for a connection but the context's, and leaves a session as its owner left it unless it is told what to do with it.
package main

import (
	"context"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"
)

type pool struct {
	*pgxpool.Pool
}

type taken struct {
	*pgxpool.Conn
}

// A pool of `most` connections; with `clean` each session is put back before it is given again.
func open(ctx context.Context, address string, most int, clean bool) (*pool, error) {
	config, err := pgxpool.ParseConfig(address)
	if err != nil {
		return nil, err
	}
	config.MaxConns = int32(most)
	if clean {
		config.PrepareConn = func(ctx context.Context, conn *pgx.Conn) (bool, error) {
			_, err := conn.PgConn().Exec(ctx, asNew).ReadAll()
			return err == nil, err
		}
	}
	made, err := pgxpool.NewWithConfig(ctx, config)
	if err != nil {
		return nil, err
	}
	return &pool{made}, nil
}

func (db *pool) opened() int {
	return int(db.Stat().TotalConns())
}

func (db *pool) number(ctx context.Context, key int32) (id, number int32, err error) {
	err = db.QueryRow(ctx, selectNumber, key).Scan(&id, &number)
	return id, number, err
}

func (db *pool) read(ctx context.Context, text string, value int64, into *int64) error {
	return db.QueryRow(ctx, text, value).Scan(into)
}

func (db *pool) move(ctx context.Context, first, second, delta int32) (int64, error) {
	tx, err := db.Begin(ctx)
	if err != nil {
		return 0, err
	}
	defer tx.Rollback(ctx)
	var number int32
	if err := tx.QueryRow(ctx, selectCurrent, first).Scan(&number); err != nil {
		return 0, err
	}
	if _, err := tx.Exec(ctx, takeAway, delta, first); err != nil {
		return 0, err
	}
	moved, err := tx.Exec(ctx, addTo, delta, second)
	if err != nil {
		return 0, err
	}
	return moved.RowsAffected(), tx.Commit(ctx)
}

func (db *pool) take(ctx context.Context) (*taken, error) {
	conn, err := db.Acquire(ctx)
	if err != nil {
		return nil, err
	}
	return &taken{conn}, nil
}

func (conn *taken) giveBack() {
	conn.Release()
}

func (conn *taken) read(ctx context.Context, text string, value any, into ...any) error {
	return conn.QueryRow(ctx, text, value).Scan(into...)
}

func (conn *taken) run(ctx context.Context, text string) error {
	_, err := conn.Exec(ctx, text)
	return err
}
