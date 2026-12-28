package main

import (
	"net/http"
	"time"

	"github.com/jackc/pgx/v5"
)

// README.md, "The customer, 6" and "The addresses, 4".

type account struct {
	ID      int64     `json:"id"`
	Email   string    `json:"email"`
	Name    string    `json:"name"`
	Role    string    `json:"role"`
	Created time.Time `json:"created"`
	Orders  int64     `json:"orders"`
}

const selectAccount = `select id, email, name, role, created, (select count(*) from orders where customer_id = c.id) as orders
	from customers c where id = $1 and not closed`

func (s *shop) showAccount(w http.ResponseWriter, r *request) error {
	ctx, cancel := within(r.Context())
	defer cancel()
	found, err := first[account](ctx, s.db, selectAccount, r.customer)
	if err != nil {
		return absent(err, errSignIn)
	}
	return writeJSON(w, http.StatusOK, found)
}

type renaming struct {
	Name *string `json:"name"`
}

func (s *shop) rename(w http.ResponseWriter, r *request) error {
	asked, err := readJSON[renaming](w, r)
	if err != nil {
		return err
	}
	if err := hold(rule{isText(*asked.Name, 1, 100), "name"}); err != nil {
		return err
	}
	ctx, cancel := within(r.Context())
	defer cancel()
	changed, err := first[account](ctx, s.db, `update customers c set name = $1 where id = $2 and not closed
		returning id, email, name, role, created, (select count(*) from orders where customer_id = c.id) as orders`, *asked.Name, r.customer)
	if err != nil {
		return absent(err, errSignIn)
	}
	return writeJSON(w, http.StatusOK, changed)
}

// The hash of the customer's password, once `password` is found to be the one it is of.
func (s *shop) proven(r *request, password string) (string, error) {
	ctx, cancel := within(r.Context())
	defer cancel()
	var kept string
	if err := s.db.QueryRow(ctx, "select password from customers where id = $1 and not closed", r.customer).Scan(&kept); err != nil {
		return "", absent(err, errSignIn)
	}
	right, err := s.passwords.verified(r.Context(), kept, password)
	if err != nil {
		return "", err
	}
	if !right {
		return "", refused(http.StatusForbidden, "wrong password")
	}
	return kept, nil
}

type passwordChange struct {
	Password *string `json:"password"`
	Next     *string `json:"next"`
}

func (s *shop) newPassword(w http.ResponseWriter, r *request) error {
	asked, err := readJSON[passwordChange](w, r)
	if err != nil {
		return err
	}
	if err := hold(rule{isPassword(*asked.Password), "password"}, rule{isPassword(*asked.Next), "next"}); err != nil {
		return err
	}
	kept, err := s.proven(r, *asked.Password)
	if err != nil {
		return err
	}
	password, err := s.passwords.hashed(r.Context(), *asked.Next)
	if err != nil {
		return err
	}
	ctx, cancel := within(r.Context())
	defer cancel()
	// Only while the password is still the one that was proven: of two changes at once the second is of a password that is gone.
	var id int64
	err = s.db.QueryRow(ctx, `with changed as (update customers set password = $1 where id = $2 and password = $3 returning id),
		gone as (delete from sessions where customer_id in (select id from changed) and id <> $4) select id from changed`, password, r.customer, kept, r.session).Scan(&id)
	if err != nil {
		return absent(err, refused(http.StatusForbidden, "wrong password"))
	}
	return writeNothing(w)
}

type passwordGiven struct {
	Password *string `json:"password"`
}

func (s *shop) closeAccount(w http.ResponseWriter, r *request) error {
	asked, err := readJSON[passwordGiven](w, r)
	if err != nil {
		return err
	}
	if err := hold(rule{isPassword(*asked.Password), "password"}); err != nil {
		return err
	}
	if _, err := s.proven(r, *asked.Password); err != nil {
		return err
	}
	ctx, cancel := within(r.Context())
	defer cancel()
	// A batch outside a transaction is one of its own.
	batch := &pgx.Batch{}
	batch.Queue("update customers set closed = true, email = 'closed-' || id, name = '', password = '', role = 'customer' where id = $1", r.customer)
	batch.Queue("delete from sessions where customer_id = $1", r.customer)
	batch.Queue("delete from addresses where customer_id = $1", r.customer)
	batch.Queue("delete from cart_items where customer_id = $1", r.customer)
	if err := s.db.SendBatch(ctx, batch).Close(); err != nil {
		return err
	}
	takeCookie(w)
	return writeNothing(w)
}

type session struct {
	Created time.Time `json:"created"`
	Expires time.Time `json:"expires"`
	Current bool      `json:"current"`
}

type sessions struct {
	Sessions []session `json:"sessions"`
}

func (s *shop) listSessions(w http.ResponseWriter, r *request) error {
	ctx, cancel := within(r.Context())
	defer cancel()
	found, err := all[session](ctx, s.db, `select created, expires, id = $1 as current from sessions where customer_id = $2 and expires > now()
		order by number desc`, r.session, r.customer)
	if err != nil {
		return err
	}
	return writeJSON(w, http.StatusOK, sessions{found})
}

type address struct {
	ID       int64  `json:"id"`
	Name     string `json:"name"`
	Line     string `json:"line"`
	Postcode string `json:"postcode"`
	City     string `json:"city"`
	Country  string `json:"country"`
}

type addresses struct {
	Addresses []address `json:"addresses"`
}

const selectAddresses = "select id, name, line, postcode, city, country from addresses where customer_id = $1 order by id"

type exported struct {
	Customer  account   `json:"customer"`
	Addresses []address `json:"addresses"`
	Orders    []head    `json:"orders"`
}

func (s *shop) export(w http.ResponseWriter, r *request) error {
	ctx, cancel := within(r.Context())
	defer cancel()
	connection, err := s.db.Acquire(ctx)
	if err != nil {
		return err
	}
	defer connection.Release()
	var found exported
	if found.Customer, err = first[account](ctx, connection, selectAccount, r.customer); err != nil {
		return absent(err, errSignIn)
	}
	if found.Addresses, err = all[address](ctx, connection, selectAddresses, r.customer); err != nil {
		return err
	}
	if found.Orders, err = all[head](ctx, connection, "select id, status, total, created from orders where customer_id = $1 order by id", r.customer); err != nil {
		return err
	}
	w.Header().Set("Content-Disposition", `attachment; filename="account.json"`)
	return writeJSON(w, http.StatusOK, found)
}

func (s *shop) listAddresses(w http.ResponseWriter, r *request) error {
	ctx, cancel := within(r.Context())
	defer cancel()
	found, err := all[address](ctx, s.db, selectAddresses, r.customer)
	if err != nil {
		return err
	}
	return writeJSON(w, http.StatusOK, addresses{found})
}

type addressGiven struct {
	Name     *string `json:"name"`
	Line     *string `json:"line"`
	Postcode *string `json:"postcode"`
	City     *string `json:"city"`
	Country  *string `json:"country"`
}

func readAddress(w http.ResponseWriter, r *request) (addressGiven, error) {
	asked, err := readJSON[addressGiven](w, r)
	if err != nil {
		return asked, err
	}
	return asked, hold(rule{isText(*asked.Name, 1, 100), "name"}, rule{isText(*asked.Line, 1, 200), "line"}, rule{isText(*asked.Postcode, 1, 20), "postcode"},
		rule{isText(*asked.City, 1, 100), "city"}, rule{isCountry(*asked.Country), "country"})
}

func isCountry(value string) bool {
	return len(value) == 2 && value[0] >= 'A' && value[0] <= 'Z' && value[1] >= 'A' && value[1] <= 'Z'
}

func (s *shop) addAddress(w http.ResponseWriter, r *request) error {
	a, err := readAddress(w, r)
	if err != nil {
		return err
	}
	ctx, cancel := within(r.Context())
	defer cancel()
	added, err := first[address](ctx, s.db, `insert into addresses (customer_id, name, line, postcode, city, country) select $1, $2, $3, $4, $5, $6
		where (select count(*) from addresses where customer_id = $1) < 20 returning id, name, line, postcode, city, country`,
		r.customer, *a.Name, *a.Line, *a.Postcode, *a.City, *a.Country)
	if err != nil {
		return absent(err, refused(http.StatusConflict, "too many"))
	}
	return writeJSON(w, http.StatusCreated, added)
}

func (s *shop) changeAddress(w http.ResponseWriter, r *request) error {
	a, err := readAddress(w, r)
	if err != nil {
		return err
	}
	ctx, cancel := within(r.Context())
	defer cancel()
	changed, err := first[address](ctx, s.db, `update addresses set name = $1, line = $2, postcode = $3, city = $4, country = $5
		where id = $6 and customer_id = $7 returning id, name, line, postcode, city, country`,
		*a.Name, *a.Line, *a.Postcode, *a.City, *a.Country, r.number, r.customer)
	if err != nil {
		return absent(err, errNotFound)
	}
	return writeJSON(w, http.StatusOK, changed)
}

func (s *shop) dropAddress(w http.ResponseWriter, r *request) error {
	ctx, cancel := within(r.Context())
	defer cancel()
	done, err := s.db.Exec(ctx, "delete from addresses where id = $1 and customer_id = $2", r.number, r.customer)
	if err != nil {
		return err
	}
	return writeDone(w, done.RowsAffected())
}
