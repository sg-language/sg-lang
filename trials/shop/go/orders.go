package main

import (
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"net/http"
	"strings"
	"time"

	"github.com/jackc/pgx/v5"
)

// README.md, "The cart, 5", "The orders, 8" and "The order and the payment".

type cartLine struct {
	Product int64  `json:"product"`
	Name    string `json:"name"`
	Price   int64  `json:"price"`
	Count   int64  `json:"count"`
	Total   int64  `json:"total"`
}

type cart struct {
	Items []cartLine `json:"items"`
	Total int64      `json:"total"`
}

func (s *shop) showCart(w http.ResponseWriter, r *request) error {
	ctx, cancel := within(r.Context())
	defer cancel()
	items, err := all[cartLine](ctx, s.db, `select c.product_id as product, p.name, p.price, c.count, c.count * p.price as total
		from cart_items c join products p on p.id = c.product_id where c.customer_id = $1 order by c.product_id`, r.customer)
	if err != nil {
		return err
	}
	found := cart{Items: items}
	for _, item := range items {
		found.Total += item.Total
	}
	return writeJSON(w, http.StatusOK, found)
}

type itemGiven struct {
	Product *int64 `json:"product"`
	Count   *int64 `json:"count"`
}

func (s *shop) addItem(w http.ResponseWriter, r *request) error {
	asked, err := readJSON[itemGiven](w, r)
	if err != nil {
		return err
	}
	if err := hold(rule{*asked.Count >= 1 && *asked.Count <= 99, "count"}); err != nil {
		return err
	}
	ctx, cancel := within(r.Context())
	defer cancel()
	added := count{Product: *asked.Product}
	err = s.db.QueryRow(ctx, `insert into cart_items (customer_id, product_id, count) select $1, id, $2 from products where id = $3 and active
		on conflict (customer_id, product_id) do update set count = least(99, cart_items.count + excluded.count) returning count`,
		r.customer, *asked.Count, *asked.Product).Scan(&added.Count)
	if err != nil {
		return absent(err, invalid("product"))
	}
	return writeJSON(w, http.StatusOK, added)
}

type countGiven struct {
	Count *int64 `json:"count"`
}

func (s *shop) changeItem(w http.ResponseWriter, r *request) error {
	asked, err := readJSON[countGiven](w, r)
	if err != nil {
		return err
	}
	if err := hold(rule{*asked.Count >= 1 && *asked.Count <= 99, "count"}); err != nil {
		return err
	}
	ctx, cancel := within(r.Context())
	defer cancel()
	done, err := s.db.Exec(ctx, "update cart_items set count = $1 where customer_id = $2 and product_id = $3", *asked.Count, r.customer, r.number)
	if err != nil {
		return err
	}
	if done.RowsAffected() == 0 {
		return errNotFound
	}
	return writeJSON(w, http.StatusOK, count{r.number, *asked.Count})
}

func (s *shop) dropItem(w http.ResponseWriter, r *request) error {
	ctx, cancel := within(r.Context())
	defer cancel()
	done, err := s.db.Exec(ctx, "delete from cart_items where customer_id = $1 and product_id = $2", r.customer, r.number)
	if err != nil {
		return err
	}
	return writeDone(w, done.RowsAffected())
}

func (s *shop) emptyCart(w http.ResponseWriter, r *request) error {
	ctx, cancel := within(r.Context())
	defer cancel()
	if _, err := s.db.Exec(ctx, "delete from cart_items where customer_id = $1", r.customer); err != nil {
		return err
	}
	return writeNothing(w)
}

type head struct {
	ID      int64     `json:"id"`
	Status  string    `json:"status"`
	Total   int64     `json:"total"`
	Created time.Time `json:"created"`
}

type addressChosen struct {
	Address *int64 `json:"address"`
}

type soldOut struct {
	Error   string `json:"error"`
	Product int64  `json:"product"`
}

// A line of an order beside what there is of its product.
type wanted struct {
	Product, Wanted, Price, Count int64
	Active                        bool
}

// The cart becomes an order, whole or not at all: whatever ends this before its commit rolls the transaction back.
func (s *shop) placeOrder(w http.ResponseWriter, r *request) error {
	key := r.Header.Get("Idempotency-Key")
	if !isKey(key) {
		return refused(http.StatusBadRequest, "no key")
	}
	asked, err := readJSON[addressChosen](w, r)
	if err != nil {
		return err
	}
	ctx, cancel := within(r.Context())
	defer cancel()
	tx, err := s.db.Begin(ctx)
	if err != nil {
		return err
	}
	defer tx.Rollback(ctx)
	var name, line, postcode, city, country string
	err = tx.QueryRow(ctx, "select name, line, postcode, city, country from addresses where id = $1 and customer_id = $2", *asked.Address, r.customer).
		Scan(&name, &line, &postcode, &city, &country)
	if err != nil {
		return absent(err, invalid("address"))
	}
	made := head{Status: "placed"}
	err = tx.QueryRow(ctx, "insert into orders (customer_id, key, address) values ($1, $2, $3) on conflict (customer_id, key) do nothing returning id, created",
		r.customer, key, fmt.Sprintf("%s, %s, %s %s, %s", name, line, postcode, city, country)).Scan(&made.ID, &made.Created)
	if errors.Is(err, pgx.ErrNoRows) {
		before, err := first[head](ctx, tx, "select id, status, total, created from orders where customer_id = $1 and key = $2", r.customer, key)
		if err != nil {
			return absent(err, errNotFound)
		}
		return writeJSON(w, http.StatusOK, before)
	}
	if err != nil {
		return err
	}
	lines, err := tx.Exec(ctx, `with cart as (delete from cart_items where customer_id = $1 returning product_id, count)
		insert into order_items (order_id, product_id, count, price) select $2, c.product_id, c.count, p.price from cart c join products p on p.id = c.product_id`,
		r.customer, made.ID)
	if err != nil {
		return err
	}
	if lines.RowsAffected() == 0 {
		return refused(http.StatusConflict, "the cart is empty")
	}
	if r.panics {
		panic("asked to, in the middle of an order")
	}
	// Locked in the order of their numbers, so that no two orders wait for each other.
	items, err := all[wanted](ctx, tx, `select i.product_id as product, i.count as wanted, i.price, s.count, p.active from order_items i
		join stock s on s.product_id = i.product_id join products p on p.id = i.product_id where i.order_id = $1 order by i.product_id for update of s`, made.ID)
	if err != nil {
		return err
	}
	for _, item := range items {
		if item.Count < item.Wanted || !item.Active {
			return &refusal{http.StatusConflict, soldOut{"sold out", item.Product}}
		}
		made.Total += item.Wanted * item.Price
	}
	batch := &pgx.Batch{}
	batch.Queue("update stock s set count = s.count - i.count from order_items i where i.order_id = $1 and s.product_id = i.product_id", made.ID)
	batch.Queue("update orders set total = $1 where id = $2", made.Total, made.ID)
	if err := tx.SendBatch(ctx, batch).Close(); err != nil {
		return err
	}
	if err := tx.Commit(ctx); err != nil {
		return err
	}
	return writeJSON(w, http.StatusCreated, made)
}

type orders struct {
	Total  int64  `json:"total"`
	Orders []head `json:"orders"`
}

func (s *shop) listOrders(w http.ResponseWriter, r *request) error {
	page, err := askedPage(r.URL.Query())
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
	var found orders
	if err := connection.QueryRow(ctx, "select count(*) from orders where customer_id = $1", r.customer).Scan(&found.Total); err != nil {
		return err
	}
	found.Orders, err = all[head](ctx, connection, "select id, status, total, created from orders where customer_id = $1 order by id desc limit $2 offset $3",
		r.customer, page.size, page.start)
	if err != nil {
		return err
	}
	return writeJSON(w, http.StatusOK, found)
}

type orderLine struct {
	Product int64  `json:"product"`
	Name    string `json:"name"`
	Price   int64  `json:"price"`
	Count   int64  `json:"count"`
}

type order struct {
	ID      int64       `json:"id"`
	Status  string      `json:"status"`
	Total   int64       `json:"total"`
	Created time.Time   `json:"created"`
	Address string      `json:"address"`
	Items   []orderLine `json:"items" db:"-"`
}

// An order of the customer with its lines, by the numbers of their products.
func (s *shop) orderOf(r *request) (order, error) {
	ctx, cancel := within(r.Context())
	defer cancel()
	connection, err := s.db.Acquire(ctx)
	if err != nil {
		return order{}, err
	}
	defer connection.Release()
	found, err := first[order](ctx, connection, "select id, status, total, created, address from orders where id = $1 and customer_id = $2", r.number, r.customer)
	if err != nil {
		return found, absent(err, errNotFound)
	}
	found.Items, err = all[orderLine](ctx, connection, `select i.product_id as product, p.name, i.price, i.count
		from order_items i join products p on p.id = i.product_id where i.order_id = $1 order by i.product_id`, r.number)
	return found, err
}

func (s *shop) showOrder(w http.ResponseWriter, r *request) error {
	found, err := s.orderOf(r)
	if err != nil {
		return err
	}
	return writeJSON(w, http.StatusOK, found)
}

func (s *shop) invoice(w http.ResponseWriter, r *request) error {
	o, err := s.orderOf(r)
	if err != nil {
		return err
	}
	var text strings.Builder
	fmt.Fprintf(&text, "Invoice %d\n%s\n\n%s\n\n", o.ID, o.Created.Format(time.RFC3339), o.Address)
	for _, item := range o.Items {
		fmt.Fprintf(&text, "%d x %s: %s\n", item.Count, item.Name, amount(item.Count*item.Price))
	}
	fmt.Fprintf(&text, "Total: %s\n", amount(o.Total))
	return writeText(w, "text/plain; charset=utf-8", text.String())
}

// Cents with two digits after the point.
func amount(cents int64) string {
	return fmt.Sprintf("%d.%02d", cents/100, cents%100)
}

type cardGiven struct {
	Card *string `json:"card"`
}

func (s *shop) pay(w http.ResponseWriter, r *request) error {
	asked, err := readJSON[cardGiven](w, r)
	if err != nil {
		return err
	}
	if err := hold(rule{isKey(*asked.Card), "card"}); err != nil {
		return err
	}
	attempt, total, err := s.beginPayment(r)
	if err != nil {
		return err
	}
	// What follows is done also when the customer has gone meanwhile: the card may have been charged.
	whole := context.WithoutCancel(r.Context())
	payment, answered := s.payments.charge(whole, charge{r.number, total, *asked.Card}, attempt)
	ctx, cancel := within(whole)
	defer cancel()
	switch answered {
	case paid:
		found, err := first[head](ctx, s.db, `update orders set status = 'paid', payment = $1, asked = null where id = $2 and attempt = $3 and status = 'paying'
			returning id, status, total, created`, payment, r.number, attempt)
		if errors.Is(err, pgx.ErrNoRows) {
			// Another request went on with the attempt meanwhile and was told the same.
			found, err = first[head](ctx, s.db, "select id, status, total, created from orders where id = $1", r.number)
		}
		if err != nil {
			return absent(err, errNotFound)
		}
		return writeJSON(w, http.StatusOK, found)
	case cardRefused:
		_, err := s.db.Exec(ctx, "update orders set status = 'placed', asked = null where id = $1 and attempt = $2 and status = 'paying'", r.number, attempt)
		if err != nil {
			return err
		}
		return refused(http.StatusPaymentRequired, "refused")
	default:
		if _, err := s.db.Exec(ctx, "update orders set asked = null where id = $1 and attempt = $2 and status = 'paying'", r.number, attempt); err != nil {
			return err
		}
		return refused(http.StatusBadGateway, "no answer from the payments")
	}
}

// The number of the attempt this request makes, or goes on with, and what the order costs.
func (s *shop) beginPayment(r *request) (attempt, total int64, err error) {
	ctx, cancel := within(r.Context())
	defer cancel()
	// `asked` is when the other service was asked, and null once it is known that its answer is not: the same attempt then goes on, as it does
	// after a minute, when the server that asked is gone.
	err = s.db.QueryRow(ctx, `update orders set status = 'paying', attempt = attempt + (status = 'placed')::integer, asked = now()
		where id = $1 and customer_id = $2 and (status = 'placed' or status = 'paying' and (asked is null or asked < now() - interval '1 minute'))
		returning attempt, total`, r.number, r.customer).Scan(&attempt, &total)
	if !errors.Is(err, pgx.ErrNoRows) {
		return attempt, total, err
	}
	status, err := s.status(ctx, r)
	if err != nil {
		return 0, 0, err
	}
	if status == "placed" || status == "paying" {
		return 0, 0, refused(http.StatusConflict, "being paid")
	}
	return 0, 0, refused(http.StatusConflict, "not to be paid")
}

// What an order of the customer is, or 404.
func (s *shop) status(ctx context.Context, r *request) (string, error) {
	var status string
	err := s.db.QueryRow(ctx, "select status from orders where id = $1 and customer_id = $2", r.number, r.customer).Scan(&status)
	return status, absent(err, errNotFound)
}

func (s *shop) cancel(w http.ResponseWriter, r *request) error {
	ctx, cancel := within(r.Context())
	defer cancel()
	tx, err := s.db.Begin(ctx)
	if err != nil {
		return err
	}
	defer tx.Rollback(ctx)
	cancelled, err := first[head](ctx, tx, `update orders set status = 'cancelled' where id = $1 and customer_id = $2 and status = 'placed'
		returning id, status, total, created`, r.number, r.customer)
	if errors.Is(err, pgx.ErrNoRows) {
		var status string
		if err := tx.QueryRow(ctx, "select status from orders where id = $1 and customer_id = $2", r.number, r.customer).Scan(&status); err != nil {
			return absent(err, errNotFound)
		}
		return refused(http.StatusConflict, "too late")
	}
	if err != nil {
		return err
	}
	// Locked in the order an order locks them.
	batch := &pgx.Batch{}
	batch.Queue("select s.product_id from stock s join order_items i on i.product_id = s.product_id where i.order_id = $1 order by s.product_id for update of s", r.number)
	batch.Queue("update stock s set count = s.count + i.count from order_items i where i.order_id = $1 and s.product_id = i.product_id", r.number)
	if err := tx.SendBatch(ctx, batch).Close(); err != nil {
		return err
	}
	if err := tx.Commit(ctx); err != nil {
		return err
	}
	return writeJSON(w, http.StatusOK, cancelled)
}

func (s *shop) ship(w http.ResponseWriter, r *request) error {
	ctx, cancel := within(r.Context())
	defer cancel()
	shipped, err := first[head](ctx, s.db, "update orders set status = 'shipped' where id = $1 and status = 'paid' returning id, status, total, created", r.number)
	if errors.Is(err, pgx.ErrNoRows) {
		var id int64
		if err := s.db.QueryRow(ctx, "select id from orders where id = $1", r.number).Scan(&id); err != nil {
			return absent(err, errNotFound)
		}
		return refused(http.StatusConflict, "not paid")
	}
	if err != nil {
		return err
	}
	return writeJSON(w, http.StatusOK, shipped)
}

// What the order is, at once and at each change, until it changes no more, its client goes or the server stops.
func (s *shop) events(w http.ResponseWriter, r *request) error {
	ctx, cancel := within(r.Context())
	status, err := s.status(ctx, r)
	cancel()
	if err != nil {
		return err
	}
	w.Header().Set("Content-Type", "text/event-stream")
	stream := http.NewResponseController(w)
	look := time.NewTicker(time.Second)
	defer look.Stop()
	for {
		data, err := json.Marshal(state{status})
		if err != nil {
			return &failure{err}
		}
		fmt.Fprintf(w, "event: status\ndata: %s\n\n", data)
		if status == "cancelled" || status == "shipped" || stream.Flush() != nil {
			return nil
		}
		for now := status; now == status; {
			select {
			case <-r.Context().Done():
				return nil
			case <-s.ended:
				return nil
			case <-look.C:
			}
			ctx, cancel := within(r.Context())
			// A database that does not answer now is asked again a second later.
			if err := s.db.QueryRow(ctx, "select status from orders where id = $1", r.number).Scan(&now); err != nil {
				now = status
			}
			cancel()
			if now != status {
				status = now
				break
			}
		}
	}
}
