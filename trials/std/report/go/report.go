// `report` in Go: `pgx`, `shopspring/decimal`, `encoding/csv` and `compress/gzip`, or, built with the tag `klauspost`, the gzip of
// `klauspost/compress`. What it does is told in `../sg/main.sg` (choice 4510).
//
//	report DB FROM TO FILE
package main

import (
	"cmp"
	"context"
	"encoding/csv"
	"fmt"
	"io"
	"os"
	"slices"
	"strconv"
	"time"

	shopspring "github.com/jackc/pgx-shopspring-decimal"
	"github.com/jackc/pgx/v5"
	"github.com/shopspring/decimal"
)

const usage = "usage: report DB FROM TO FILE"

type customer struct {
	id      int32
	name    string
	country string
	sales   int64
	net     decimal.Decimal
	tax     decimal.Decimal
	last    time.Time
}

func readCustomers(ctx context.Context, conn *pgx.Conn) (map[int32]*customer, error) {
	rows, err := conn.Query(ctx, "select id, name, country from customers")
	if err != nil {
		return nil, err
	}
	defer rows.Close()
	customers := map[int32]*customer{}
	for rows.Next() {
		c := &customer{}
		if err := rows.Scan(&c.id, &c.name, &c.country); err != nil {
			return nil, err
		}
		customers[c.id] = c
	}
	return customers, rows.Err()
}

func addSales(ctx context.Context, conn *pgx.Conn, customers map[int32]*customer, from, to time.Time) (int64, error) {
	rows, err := conn.Query(ctx, "select customer, quantity, price, rate, sold_at from sales where sold_at >= $1 and sold_at < $2", from, to)
	if err != nil {
		return 0, err
	}
	defer rows.Close()
	hundred := decimal.NewFromInt(100)
	var count int64
	for rows.Next() {
		var id, quantity int32
		var price, rate decimal.Decimal
		var soldAt time.Time
		if err := rows.Scan(&id, &quantity, &price, &rate, &soldAt); err != nil {
			return 0, err
		}
		count++
		c := customers[id]
		if c == nil {
			return 0, fmt.Errorf("a sale is of the customer %d, whom nobody knows", id)
		}
		net := price.Mul(decimal.NewFromInt32(quantity))
		c.sales++
		c.net = c.net.Add(net)
		// `Round` takes a tie away from zero.
		c.tax = c.tax.Add(net.Mul(rate).Div(hundred).Round(2))
		if soldAt.After(c.last) {
			c.last = soldAt
		}
	}
	return count, rows.Err()
}

func write(to io.Writer, served []*customer) (net, tax decimal.Decimal, err error) {
	packed, err := newPacker(to, 6)
	if err != nil {
		return net, tax, err
	}
	lines := csv.NewWriter(packed)
	if err := lines.Write([]string{"customer", "name", "country", "sales", "net", "tax", "gross", "last"}); err != nil {
		return net, tax, err
	}
	for _, c := range served {
		net, tax = net.Add(c.net), tax.Add(c.tax)
		if err := lines.Write([]string{
			strconv.Itoa(int(c.id)), c.name, c.country, strconv.FormatInt(c.sales, 10), c.net.StringFixed(2), c.tax.StringFixed(2),
			c.net.Add(c.tax).StringFixed(2), c.last.UTC().Format(time.DateOnly),
		}); err != nil {
			return net, tax, err
		}
	}
	lines.Flush()
	if err := lines.Error(); err != nil {
		return net, tax, err
	}
	return net, tax, packed.Close()
}

func run(ctx context.Context, address string, from, to time.Time, path string) error {
	conn, err := pgx.Connect(ctx, address)
	if err != nil {
		return err
	}
	defer conn.Close(ctx)
	shopspring.Register(conn.TypeMap())
	customers, err := readCustomers(ctx, conn)
	if err != nil {
		return err
	}
	count, err := addSales(ctx, conn, customers, from, to)
	if err != nil {
		return err
	}
	served := make([]*customer, 0, len(customers))
	for _, c := range customers {
		if c.sales > 0 {
			served = append(served, c)
		}
	}
	slices.SortFunc(served, func(a, b *customer) int { return cmp.Compare(a.id, b.id) })
	file, err := os.Create(path)
	if err != nil {
		return err
	}
	defer file.Close()
	net, tax, err := write(file, served)
	if err != nil {
		return err
	}
	if err := file.Close(); err != nil {
		return err
	}
	fmt.Printf("sales %d\ncustomers %d\nnet %s\ntax %s\ngross %s\n", count, len(served), net.StringFixed(2), tax.StringFixed(2), net.Add(tax).StringFixed(2))
	return nil
}

func moment(text string) time.Time {
	at, err := time.Parse(time.RFC3339, text)
	if err != nil {
		fail()
	}
	return at
}

func fail() {
	fmt.Fprintln(os.Stderr, usage)
	os.Exit(2)
}

func main() {
	if len(os.Args) != 5 {
		fail()
	}
	if err := run(context.Background(), os.Args[1], moment(os.Args[2]), moment(os.Args[3]), os.Args[4]); err != nil {
		fmt.Fprintln(os.Stderr, "report:", err)
		os.Exit(1)
	}
}
