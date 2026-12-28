// `load` in Go: `encoding/csv`, `pgx` and `shopspring/decimal`. What it does is told in `../sg/main.sg` (choice 4510).
//
//	load DB FILE
package main

import (
	"context"
	"encoding/csv"
	"fmt"
	"io"
	"os"
	"slices"
	"strconv"
	"strings"
	"time"

	"github.com/google/uuid"
	shopspring "github.com/jackc/pgx-shopspring-decimal"
	"github.com/jackc/pgx/v5"
	"github.com/shopspring/decimal"
)

const usage = "usage: load DB FILE"
const columns = 11
const trip = 1000

const insertOrder = `insert into orders (id, ordered_at, customer, email, address, sku, quantity, price, amount, currency, note)
	values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) on conflict (id) do nothing`
const insertRefused = "insert into refused (number, id, reason) values ($1, $2, $3)"

var currencies = []string{"EUR", "GBP", "TRY", "USD"}

// What a row is refused for, in the order they are looked at.
type reason int

const (
	fields reason = iota
	id
	moment
	email
	quantity
	price
	amount
	currency
	repeated
)

var reasons = []string{"fields", "id", "moment", "email", "quantity", "price", "amount", "currency", "repeated"}

// An order: what goes to the server, and what is kept until it has answered.
type order struct {
	number    int64
	id        uuid.UUID
	orderedAt time.Time
	quantity  int
	price     decimal.Decimal
	amount    decimal.Decimal
	currency  int
}

func isEmail(text string) bool {
	name, host, found := strings.Cut(text, "@")
	return found && name != "" && host != ""
}

// Reads the order of a row; nil, and what for, where the row is refused.
func orderOf(number int64, row []string) (*order, reason) {
	if len(row) != columns {
		return nil, fields
	}
	o := &order{number: number}
	var err error
	// `Parse` takes other ways to write one too, none of which is in the file.
	if o.id, err = uuid.Parse(row[0]); err != nil {
		return nil, id
	}
	if o.orderedAt, err = time.Parse(time.RFC3339, row[1]); err != nil {
		return nil, moment
	}
	if !isEmail(row[3]) {
		return nil, email
	}
	if o.quantity, err = strconv.Atoi(row[6]); err != nil || o.quantity < 1 {
		return nil, quantity
	}
	if o.price, err = decimal.NewFromString(row[7]); err != nil {
		return nil, price
	}
	if o.amount, err = decimal.NewFromString(row[8]); err != nil || !o.amount.Equal(o.price.Mul(decimal.NewFromInt(int64(o.quantity)))) {
		return nil, amount
	}
	if o.currency = slices.Index(currencies, row[9]); o.currency < 0 {
		return nil, currency
	}
	return o, 0
}

type load struct {
	conn *pgx.Conn
	// The commands of the next trip: the orders, and the rows that are refused in between.
	commands *pgx.Batch
	// For each command the order it is, or nil for a row that is refused.
	sent    []*order
	taken   int64
	refused []int64
	amounts []decimal.Decimal
}

func (l *load) add(o *order, row []string) {
	// An empty one is `null`.
	var note any
	if row[10] != "" {
		note = row[10]
	}
	l.commands.Queue(insertOrder, o.id, o.orderedAt, row[2], row[3], row[4], row[5], o.quantity, o.price, o.amount, row[9], note)
	l.sent = append(l.sent, o)
}

func (l *load) refuse(number int64, id string, why reason) {
	l.refused[why]++
	l.commands.Queue(insertRefused, number, id, reasons[why])
	l.sent = append(l.sent, nil)
}

// Sends what is there in one trip. An order that changed no row has the id of one that is there: it is refused, with the next trip.
func (l *load) send(ctx context.Context) error {
	answers := l.conn.SendBatch(ctx, l.commands)
	sent := l.sent
	l.commands, l.sent = &pgx.Batch{}, make([]*order, 0, trip)
	for _, o := range sent {
		done, err := answers.Exec()
		if err != nil {
			answers.Close()
			return err
		}
		if o == nil {
			continue
		}
		if done.RowsAffected() == 1 {
			l.taken++
			l.amounts[o.currency] = l.amounts[o.currency].Add(o.amount)
		} else {
			l.refuse(o.number, o.id.String(), repeated)
		}
	}
	return answers.Close()
}

func run(ctx context.Context, address, path string) error {
	file, err := os.Open(path)
	if err != nil {
		return err
	}
	defer file.Close()
	conn, err := pgx.Connect(ctx, address)
	if err != nil {
		return err
	}
	defer conn.Close(ctx)
	shopspring.Register(conn.TypeMap())
	reader := csv.NewReader(file)
	// A row that lacks fields is refused, and is no error of the file. The slice is used again; the texts are not, and a trip holds them.
	reader.FieldsPerRecord = -1
	reader.ReuseRecord = true
	l := load{conn: conn, commands: &pgx.Batch{}, refused: make([]int64, len(reasons)), amounts: make([]decimal.Decimal, len(currencies))}
	if _, err := conn.Exec(ctx, "delete from refused"); err != nil {
		return err
	}
	// The names of the columns.
	if _, err := reader.Read(); err != nil && err != io.EOF {
		return err
	}
	var rows int64
	for {
		row, err := reader.Read()
		if err == io.EOF {
			break
		}
		if err != nil {
			return err
		}
		rows++
		if o, why := orderOf(rows, row); o != nil {
			l.add(o, row)
		} else {
			l.refuse(rows, row[0], why)
		}
		if l.commands.Len() >= trip {
			if err := l.send(ctx); err != nil {
				return err
			}
		}
	}
	// The last trip may leave orders that were there already, whose refusal is a trip of its own.
	for l.commands.Len() > 0 {
		if err := l.send(ctx); err != nil {
			return err
		}
	}
	fmt.Printf("rows %d\ntaken %d\n", rows, l.taken)
	for why, count := range l.refused {
		fmt.Printf("refused %s %d\n", reasons[why], count)
	}
	for i, sum := range l.amounts {
		fmt.Printf("amount %s %s\n", currencies[i], sum.StringFixed(2))
	}
	return nil
}

func main() {
	if len(os.Args) != 3 {
		fmt.Fprintln(os.Stderr, usage)
		os.Exit(2)
	}
	if err := run(context.Background(), os.Args[1], os.Args[2]); err != nil {
		fmt.Fprintln(os.Stderr, "load:", err)
		os.Exit(1)
	}
}
