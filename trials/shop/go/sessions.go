package main

import (
	"crypto/hmac"
	"crypto/rand"
	"crypto/sha256"
	"encoding/base64"
	"encoding/hex"
	"errors"
	"fmt"
	"net/http"
	"strconv"
	"strings"
	"time"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgconn"
)

// The seconds a cookie lets a customer in, and those it is kept, as long as its session stands (README.md, "The cookie").
const (
	fresh = 30 * 60
	kept  = 14 * 24 * 60 * 60
)

// Whom a cookie names.
type caller struct {
	session       string
	customer      int64
	administrator bool
}

type who struct {
	ID    int64  `json:"id"`
	Email string `json:"email"`
	Name  string `json:"name"`
	Role  string `json:"role"`
}

func (s *shop) tag(said string) string {
	mac := hmac.New(sha256.New, s.secret)
	mac.Write([]byte(said))
	return base64.RawURLEncoding.EncodeToString(mac.Sum(nil))
}

func (s *shop) giveCookie(w http.ResponseWriter, session string, customer int64, role string) {
	w.(*answer).customer = customer
	said := fmt.Sprintf("%s.%d.%s.%d", session, customer, role, time.Now().Unix()+fresh)
	http.SetCookie(w, &http.Cookie{Name: "shop", Value: said + "." + s.tag(said), Path: "/", MaxAge: kept, HttpOnly: true, Secure: true, SameSite: http.SameSiteLaxMode})
}

func takeCookie(w http.ResponseWriter) {
	http.SetCookie(w, &http.Cookie{Name: "shop", Path: "/", MaxAge: -1, HttpOnly: true, Secure: true, SameSite: http.SameSiteLaxMode})
}

// Whom the cookie of the request names, when its tag is right and, unless it may be `old`, its 30 minutes have not gone by.
func (s *shop) callerOf(r *http.Request, old bool) (caller, bool) {
	cookie, err := r.Cookie("shop")
	if err != nil {
		return caller{}, false
	}
	end := strings.LastIndexByte(cookie.Value, '.')
	if end < 0 || !hmac.Equal([]byte(s.tag(cookie.Value[:end])), []byte(cookie.Value[end+1:])) {
		return caller{}, false
	}
	parts := strings.Split(cookie.Value[:end], ".")
	if len(parts) != 4 {
		return caller{}, false
	}
	customer, wrongCustomer := strconv.ParseInt(parts[1], 10, 64)
	until, wrongUntil := strconv.ParseInt(parts[3], 10, 64)
	if wrongCustomer != nil || wrongUntil != nil || !old && until <= time.Now().Unix() {
		return caller{}, false
	}
	return caller{parts[0], customer, parts[2] == "admin"}, true
}

// Whether the session of an administrator still stands and is still an administrator's.
func (s *shop) holdAdministrator(r *request) error {
	if !r.administrator {
		return errNotAllowed
	}
	ctx, cancel := within(r.Context())
	defer cancel()
	var role string
	err := s.db.QueryRow(ctx, `select c.role from sessions s join customers c on c.id = s.customer_id
		where s.id = $1 and s.customer_id = $2 and s.expires > now() and not c.closed`, r.session, r.customer).Scan(&role)
	if err != nil {
		return absent(err, errSignIn)
	}
	if role != "admin" {
		return errNotAllowed
	}
	return nil
}

func newSession() string {
	id := make([]byte, 16)
	rand.Read(id)
	return hex.EncodeToString(id)
}

type registration struct {
	Email    *string `json:"email"`
	Name     *string `json:"name"`
	Password *string `json:"password"`
}

func (s *shop) register(w http.ResponseWriter, r *request) error {
	asked, err := readJSON[registration](w, r)
	if err != nil {
		return err
	}
	if err := hold(rule{isEmail(*asked.Email), "email"}, rule{isText(*asked.Name, 1, 100), "name"}, rule{isPassword(*asked.Password), "password"}); err != nil {
		return err
	}
	password, err := s.passwords.hashed(r.Context(), *asked.Password)
	if err != nil {
		return err
	}
	email, session := small(*asked.Email), newSession()
	ctx, cancel := within(r.Context())
	defer cancel()
	var id int64
	err = s.db.QueryRow(ctx, `with c as (insert into customers (email, name, password) values ($1, $2, $3) returning id)
		insert into sessions (id, customer_id) select $4, id from c returning customer_id`, email, *asked.Name, password, session).Scan(&id)
	if err != nil {
		return taken(err)
	}
	s.giveCookie(w, session, id, "customer")
	return writeJSON(w, http.StatusCreated, who{id, email, *asked.Name, "customer"})
}

// 409 for a value that must be one alone and is there already.
func taken(err error) error {
	if refusedWith(err, "23505") {
		return refused(http.StatusConflict, "taken")
	}
	return err
}

// Whether PostgreSQL refused a command with this code.
func refusedWith(err error, code string) bool {
	var said *pgconn.PgError
	return errors.As(err, &said) && said.Code == code
}

type credentials struct {
	Email    *string `json:"email"`
	Password *string `json:"password"`
}

func (s *shop) signIn(w http.ResponseWriter, r *request) error {
	asked, err := readJSON[credentials](w, r)
	if err != nil {
		return err
	}
	if err := hold(rule{isEmail(*asked.Email), "email"}, rule{isPassword(*asked.Password), "password"}); err != nil {
		return err
	}
	email := small(*asked.Email)
	ctx, cancel := within(r.Context())
	defer cancel()
	// Counted before the password is looked at, so that many at once are held to ten as well; a password that is right takes the count away.
	var tried int64
	err = s.db.QueryRow(ctx, `insert into sign_in_failures as f (email, count, last) values ($1, 1, now())
		on conflict (email) do update set count = case when f.last > now() - interval '15 minutes' then f.count + 1 else 1 end, last = now()
		where f.count < 10 or f.last <= now() - interval '15 minutes' returning count`, email).Scan(&tried)
	if err != nil {
		return absent(err, refused(http.StatusTooManyRequests, "wait"))
	}
	var id int64
	var name, role, password string
	err = s.db.QueryRow(ctx, "select id, name, role, password from customers where email = $1 and not closed", email).Scan(&id, &name, &role, &password)
	none := errors.Is(err, pgx.ErrNoRows)
	if none {
		// An address with no account takes as long: a hash of nobody's is worked on.
		password = s.passwords.nobody
	} else if err != nil {
		return err
	}
	right, err := s.passwords.verified(r.Context(), password, *asked.Password)
	if err != nil {
		return err
	}
	if none || !right {
		return refused(http.StatusUnauthorized, "wrong address or password")
	}
	session := newSession()
	after, cancel := within(r.Context())
	defer cancel()
	_, err = s.db.Exec(after, `with gone as (delete from sign_in_failures where email = $1) insert into sessions (id, customer_id) values ($2, $3)`, email, session, id)
	if err != nil {
		return err
	}
	s.giveCookie(w, session, id, role)
	return writeJSON(w, http.StatusOK, who{id, email, name, role})
}

func (s *shop) showSession(w http.ResponseWriter, r *request) error {
	ctx, cancel := within(r.Context())
	defer cancel()
	found, err := first[who](ctx, s.db, "select id, email, name, role from customers where id = $1 and not closed", r.customer)
	if err != nil {
		return absent(err, errSignIn)
	}
	return writeJSON(w, http.StatusOK, found)
}

func (s *shop) renew(w http.ResponseWriter, r *request) error {
	caller, there := s.callerOf(r.Request, true)
	if !there {
		return errSignIn
	}
	ctx, cancel := within(r.Context())
	defer cancel()
	found, err := first[who](ctx, s.db, `with s as (update sessions set expires = date_trunc('second', now()) + interval '14 days'
		where id = $1 and customer_id = $2 and expires > now() returning customer_id)
		select c.id, c.email, c.name, c.role from customers c join s on s.customer_id = c.id where not c.closed`, caller.session, caller.customer)
	if err != nil {
		return absent(err, errSignIn)
	}
	s.giveCookie(w, caller.session, found.ID, found.Role)
	return writeJSON(w, http.StatusOK, found)
}

func (s *shop) signOut(w http.ResponseWriter, r *request) error {
	ctx, cancel := within(r.Context())
	defer cancel()
	if _, err := s.db.Exec(ctx, "delete from sessions where id = $1", r.session); err != nil {
		return err
	}
	takeCookie(w)
	return writeNothing(w)
}
