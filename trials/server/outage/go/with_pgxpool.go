//go:build !stdsql

// The pool of `pgx`, which most programs in Go that know their database is PostgreSQL take.
package main

import (
	"context"
	"errors"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"
)

type pool struct {
	*pgxpool.Pool
}

func open(ctx context.Context, address string, most int) (*pool, error) {
	config, err := pgxpool.ParseConfig(address)
	if err != nil {
		return nil, err
	}
	config.MaxConns = int32(most)
	made, err := pgxpool.NewWithConfig(ctx, config)
	if err != nil {
		return nil, err
	}
	return &pool{made}, made.Ping(ctx)
}

func (db *pool) balance(ctx context.Context, id int64) (balance int64, err error) {
	err = db.QueryRow(ctx, selectBalance, id).Scan(&balance)
	if errors.Is(err, pgx.ErrNoRows) {
		return 0, errNone
	}
	return balance, err
}

func (db *pool) total(ctx context.Context, ms int64) (total int64, err error) {
	err = db.QueryRow(ctx, selectTotal, ms).Scan(&total)
	return total, err
}

func (db *pool) transfer(ctx context.Context, t transfer) error {
	tx, err := db.Begin(ctx)
	if err != nil {
		return err
	}
	defer tx.Rollback(ctx)
	if _, err := tx.Exec(ctx, takeAway, t.amount, t.source); err != nil {
		return err
	}
	if t.panics {
		panic("asked to, in the middle of a transfer")
	}
	if _, err := tx.Exec(ctx, addTo, t.amount, t.target, t.wait); err != nil {
		return err
	}
	if _, err := tx.Exec(ctx, writeDown, t.key, t.source, t.target, t.amount); err != nil {
		return err
	}
	return tx.Commit(ctx)
}
