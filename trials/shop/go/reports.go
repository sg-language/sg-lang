package main

import (
	"bufio"
	"context"
	"net/http"
	"net/url"
	"strconv"
	"strings"
	"time"

	"github.com/jackc/pgx/v5"
)

// README.md, "The reports, 4". Those in CSV are written as their rows are read.

func askedDays(query url.Values) (first, end time.Time, err error) {
	if first, err = time.Parse(time.DateOnly, query.Get("from")); err != nil {
		return first, end, invalid("from")
	}
	if end, err = time.Parse(time.DateOnly, query.Get("to")); err != nil {
		return first, end, invalid("to")
	}
	return first, end, nil
}

// A field of CSV: in quotes when it holds a comma or a quote, each quote twice. `encoding/csv` also puts one in quotes that begins with a space.
func appendField(line []byte, field string) []byte {
	if !strings.ContainsAny(field, `,"`) {
		return append(line, field...)
	}
	line = append(line, '"')
	line = append(line, strings.ReplaceAll(field, `"`, `""`)...)
	return append(line, '"')
}

// The bytes a report gathers before it writes them.
const gathered = 16 * 1024

// Answers with the rows of a command as CSV, each written by `write`.
func (s *shop) report(w http.ResponseWriter, r *request, header string, write func(line []byte, rows pgx.Rows) ([]byte, error), command string, values ...any) error {
	// The first row is waited for before the answer begins, so that a database that does not give it is a 503; the others take as long as their client.
	ctx, cancel := context.WithCancel(r.Context())
	defer cancel()
	limit := time.AfterFunc(databaseLimit, cancel)
	defer limit.Stop()
	rows, err := s.db.Query(ctx, command, values...)
	if err != nil {
		return err
	}
	defer rows.Close()
	more := rows.Next()
	if err := rows.Err(); err != nil {
		return err
	}
	limit.Stop()

	w.Header().Set("Content-Type", "text/csv; charset=utf-8")
	out := bufio.NewWriterSize(w, gathered)
	out.WriteString(header)
	for ; more; more = rows.Next() {
		line, err := write(out.AvailableBuffer(), rows)
		if err != nil {
			return err
		}
		if _, err := out.Write(line); err != nil {
			return err
		}
	}
	if err := rows.Err(); err != nil {
		return err
	}
	return out.Flush()
}

func (s *shop) salesReport(w http.ResponseWriter, r *request) error {
	first, end, err := askedDays(r.URL.Query())
	if err != nil {
		return err
	}
	write := func(line []byte, rows pgx.Rows) ([]byte, error) {
		var order, customer, product, count, price int64
		var created time.Time
		var name string
		if err := rows.Scan(&order, &created, &customer, &product, &name, &count, &price); err != nil {
			return nil, err
		}
		line = append(strconv.AppendInt(line, order, 10), ',')
		line = append(created.AppendFormat(line, time.RFC3339), ',')
		line = append(strconv.AppendInt(line, customer, 10), ',')
		line = append(strconv.AppendInt(line, product, 10), ',')
		line = append(appendField(line, name), ',')
		line = append(strconv.AppendInt(line, count, 10), ',')
		line = append(strconv.AppendInt(line, price, 10), ',')
		return append(strconv.AppendInt(line, count*price, 10), '\n'), nil
	}
	return s.report(w, r, "order,created,customer,product,name,count,price,total\n", write, `select o.id, o.created, o.customer_id, i.product_id, p.name, i.count, i.price
		from orders o join order_items i on i.order_id = o.id join products p on p.id = i.product_id
		where o.status in ('paid', 'shipped') and o.created >= $1 and o.created < $2 order by o.id, i.product_id`, first, end)
}

func (s *shop) stockReport(w http.ResponseWriter, r *request) error {
	write := func(line []byte, rows pgx.Rows) ([]byte, error) {
		var product, count int64
		var sku, name string
		if err := rows.Scan(&product, &sku, &name, &count); err != nil {
			return nil, err
		}
		line = append(strconv.AppendInt(line, product, 10), ',')
		line = append(appendField(line, sku), ',')
		line = append(appendField(line, name), ',')
		return append(strconv.AppendInt(line, count, 10), '\n'), nil
	}
	return s.report(w, r, "product,sku,name,count\n", write, `select p.id, p.sku, p.name, s.count from products p join stock s on s.product_id = p.id
		where p.active order by p.id`)
}

type daySold struct {
	Day    string `json:"day"`
	Orders int64  `json:"orders"`
	Total  int64  `json:"total"`
}

type days struct {
	Days []daySold `json:"days"`
}

func (s *shop) daysReport(w http.ResponseWriter, r *request) error {
	first, end, err := askedDays(r.URL.Query())
	if err != nil {
		return err
	}
	ctx, cancel := within(r.Context())
	defer cancel()
	sold, err := all[daySold](ctx, s.db, `select to_char(created at time zone 'UTC', 'YYYY-MM-DD') as day, count(*) as orders, sum(total)::bigint as total
		from orders where status in ('paid', 'shipped') and created >= $1 and created < $2 group by 1 order by 1`, first, end)
	if err != nil {
		return err
	}
	return writeJSON(w, http.StatusOK, days{sold})
}

type productSold struct {
	Product int64  `json:"product"`
	Name    string `json:"name"`
	Count   int64  `json:"count"`
	Total   int64  `json:"total"`
}

type best struct {
	Products []productSold `json:"products"`
}

func (s *shop) bestReport(w http.ResponseWriter, r *request) error {
	first, end, err := askedDays(r.URL.Query())
	if err != nil {
		return err
	}
	ctx, cancel := within(r.Context())
	defer cancel()
	sold, err := all[productSold](ctx, s.db, `select i.product_id as product, p.name, sum(i.count)::bigint as count, sum(i.count * i.price)::bigint as total
		from orders o join order_items i on i.order_id = o.id join products p on p.id = i.product_id
		where o.status in ('paid', 'shipped') and o.created >= $1 and o.created < $2 group by i.product_id, p.name order by total desc, i.product_id limit 20`, first, end)
	if err != nil {
		return err
	}
	return writeJSON(w, http.StatusOK, best{sold})
}
