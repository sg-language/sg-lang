package main

import (
	"context"
	"errors"
	"time"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgtype"
	"github.com/jackc/pgx/v5/pgxpool"
)

// What a request has for what it asks of the database, the wait for a connection with it.
const databaseLimit = 5 * time.Second

func openDatabase(address string, most int) (*pgxpool.Pool, error) {
	config, err := pgxpool.ParseConfig(address)
	if err != nil {
		return nil, err
	}
	config.MaxConns = int32(most)
	config.AfterConnect = func(_ context.Context, connection *pgx.Conn) error {
		// A moment is read in UTC, as the page writes it, and not in the zone of this machine.
		types := connection.TypeMap()
		types.RegisterType(&pgtype.Type{Name: "timestamptz", OID: pgtype.TimestamptzOID, Codec: &pgtype.TimestamptzCodec{ScanLocation: time.UTC}})
		return nil
	}
	return pgxpool.NewWithConfig(context.Background(), config)
}

func within(ctx context.Context) (context.Context, context.CancelFunc) {
	return context.WithTimeout(ctx, databaseLimit)
}

// A pool, a connection of it or a transaction.
type querier interface {
	Query(ctx context.Context, command string, values ...any) (pgx.Rows, error)
}

// The rows of a command, each a T by the order of its fields.
func all[T any](ctx context.Context, db querier, command string, values ...any) ([]T, error) {
	rows, err := db.Query(ctx, command, values...)
	if err != nil {
		return nil, err
	}
	return pgx.CollectRows(rows, pgx.RowToStructByPos[T])
}

// The first row of a command, or `pgx.ErrNoRows`.
func first[T any](ctx context.Context, db querier, command string, values ...any) (T, error) {
	rows, err := db.Query(ctx, command, values...)
	if err != nil {
		var none T
		return none, err
	}
	return pgx.CollectOneRow(rows, pgx.RowToStructByPos[T])
}

// What a command that found no row is refused with, in the place of its error.
func absent(err, refusal error) error {
	if errors.Is(err, pgx.ErrNoRows) {
		return refusal
	}
	return err
}
