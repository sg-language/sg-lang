//go:build stdsql

// The pool of Go's own `database/sql`, the same for every database, over `pgx`. It keeps two idle connections unless it is told to keep as
// many as it may have, which its documentation asks for.
package main

import (
	"context"
	"database/sql"
	"errors"

	_ "github.com/jackc/pgx/v5/stdlib"
)

type pool struct {
	*sql.DB
}

func open(ctx context.Context, address string, most int) (*pool, error) {
	made, err := sql.Open("pgx", address)
	if err != nil {
		return nil, err
	}
	made.SetMaxOpenConns(most)
	made.SetMaxIdleConns(most)
	return &pool{made}, made.PingContext(ctx)
}

func (db *pool) balance(ctx context.Context, id int64) (balance int64, err error) {
	err = db.QueryRowContext(ctx, selectBalance, id).Scan(&balance)
	if errors.Is(err, sql.ErrNoRows) {
		return 0, errNone
	}
	return balance, err
}

func (db *pool) total(ctx context.Context, ms int64) (total int64, err error) {
	err = db.QueryRowContext(ctx, selectTotal, ms).Scan(&total)
	return total, err
}

func (db *pool) transfer(ctx context.Context, t transfer) error {
	tx, err := db.BeginTx(ctx, nil)
	if err != nil {
		return err
	}
	defer tx.Rollback()
	if _, err := tx.ExecContext(ctx, takeAway, t.amount, t.source); err != nil {
		return err
	}
	if t.panics {
		panic("asked to, in the middle of a transfer")
	}
	if _, err := tx.ExecContext(ctx, addTo, t.amount, t.target, t.wait); err != nil {
		return err
	}
	if _, err := tx.ExecContext(ctx, writeDown, t.key, t.source, t.target, t.amount); err != nil {
		return err
	}
	return tx.Commit()
}
