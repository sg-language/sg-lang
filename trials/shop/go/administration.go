package main

import (
	"net/http"
	"slices"
	"strconv"
	"time"
)

// README.md, "The administration, 4".

type customer struct {
	ID      int64     `json:"id"`
	Email   string    `json:"email"`
	Name    string    `json:"name"`
	Role    string    `json:"role"`
	Created time.Time `json:"created"`
}

type customers struct {
	Total     int64      `json:"total"`
	Customers []customer `json:"customers"`
}

func (s *shop) listCustomers(w http.ResponseWriter, r *request) error {
	query := r.URL.Query()
	begins := small(query.Get("email"))
	if err := hold(rule{isText(begins, 0, 254), "email"}); err != nil {
		return err
	}
	page, err := askedPage(query)
	if err != nil {
		return err
	}
	ctx, cancel := within(r.Context())
	defer cancel()
	connection, err := s.db.Acquire(ctx)
	if err != nil {
		return err
	}
	defer connection.Release()
	var found customers
	if err := connection.QueryRow(ctx, "select count(*) from customers where not closed and starts_with(email, $1)", begins).Scan(&found.Total); err != nil {
		return err
	}
	found.Customers, err = all[customer](ctx, connection, `select id, email, name, role, created from customers where not closed and starts_with(email, $1)
		order by id limit $2 offset $3`, begins, page.size, page.start)
	if err != nil {
		return err
	}
	return writeJSON(w, http.StatusOK, found)
}

type orderOfAll struct {
	ID       int64     `json:"id"`
	Status   string    `json:"status"`
	Total    int64     `json:"total"`
	Created  time.Time `json:"created"`
	Customer int64     `json:"customer"`
}

type ordersOfAll struct {
	Total  int64        `json:"total"`
	Orders []orderOfAll `json:"orders"`
}

func (s *shop) allOrders(w http.ResponseWriter, r *request) error {
	query := r.URL.Query()
	where, values := "true", []any{}
	if status := query.Get("status"); status != "" {
		if !slices.Contains([]string{"placed", "paying", "paid", "cancelled", "shipped"}, status) {
			return invalid("status")
		}
		where, values = "status = $1", append(values, status)
	}
	page, err := askedPage(query)
	if err != nil {
		return err
	}
	ctx, cancel := within(r.Context())
	defer cancel()
	connection, err := s.db.Acquire(ctx)
	if err != nil {
		return err
	}
	defer connection.Release()
	var found ordersOfAll
	if err := connection.QueryRow(ctx, "select count(*) from orders where "+where, values...).Scan(&found.Total); err != nil {
		return err
	}
	size, start := "$"+strconv.Itoa(len(values)+1), "$"+strconv.Itoa(len(values)+2)
	found.Orders, err = all[orderOfAll](ctx, connection, "select id, status, total, created, customer_id as customer from orders where "+where+
		" order by id desc limit "+size+" offset "+start, append(values, page.size, page.start)...)
	if err != nil {
		return err
	}
	return writeJSON(w, http.StatusOK, found)
}

type roleGiven struct {
	Role *string `json:"role"`
}

func (s *shop) changeRole(w http.ResponseWriter, r *request) error {
	asked, err := readJSON[roleGiven](w, r)
	if err != nil {
		return err
	}
	if err := hold(rule{*asked.Role == "customer" || *asked.Role == "admin", "role"}); err != nil {
		return err
	}
	if r.number == r.customer {
		return refused(http.StatusConflict, "yourself")
	}
	ctx, cancel := within(r.Context())
	defer cancel()
	changed, err := first[customer](ctx, s.db, `with c as (update customers set role = $1 where id = $2 and not closed returning id, email, name, role, created),
		gone as (delete from sessions where customer_id in (select id from c)) select id, email, name, role, created from c`, *asked.Role, r.number)
	if err != nil {
		return absent(err, errNotFound)
	}
	return writeJSON(w, http.StatusOK, changed)
}

func (s *shop) endSessions(w http.ResponseWriter, r *request) error {
	ctx, cancel := within(r.Context())
	defer cancel()
	var there int64
	err := s.db.QueryRow(ctx, `with gone as (delete from sessions where customer_id = $1) select count(*) from customers where id = $1 and not closed`, r.number).Scan(&there)
	if err != nil {
		return err
	}
	return writeDone(w, there)
}
