package main

import (
	"context"
	"crypto/rand"
	"errors"
	"log/slog"
	"net/http"
	"runtime/debug"
	"strconv"
	"strings"
	"sync/atomic"
	"time"

	"github.com/jackc/pgx/v5/pgxpool"
)

// What every request shares.
type shop struct {
	db        *pgxpool.Pool
	payments  payments
	passwords *passwords
	counters  *counters
	mux       *http.ServeMux
	secret    []byte
	folder    string
	trial     bool
	// Set when the server is told to stop, and closed when it takes no more connections.
	ending atomic.Bool
	ended  chan struct{}
}

type access int

const (
	everybody access = iota
	aCustomer
	anAdministrator
)

// One of the 50 routes (README.md, "The routes"): `{...}` in its pattern stands for a number.
type route struct {
	pattern string
	access  access
	work    func(w http.ResponseWriter, r *request) error
}

// A request as a route is given it: who asks, and the number in its path.
type request struct {
	*http.Request
	caller
	number int64
	// Whether the trial asks for a panic.
	panics bool
}

func (s *shop) routes() []route {
	return []route{
		{"POST /customers", everybody, s.register},
		{"POST /session", everybody, s.signIn},
		{"GET /session", aCustomer, s.showSession},
		{"POST /session/renew", everybody, s.renew},
		{"DELETE /session", aCustomer, s.signOut},

		{"GET /account", aCustomer, s.showAccount},
		{"PUT /account", aCustomer, s.rename},
		{"PUT /account/password", aCustomer, s.newPassword},
		{"POST /account/close", aCustomer, s.closeAccount},
		{"GET /account/sessions", aCustomer, s.listSessions},
		{"GET /account/export", aCustomer, s.export},

		{"GET /addresses", aCustomer, s.listAddresses},
		{"POST /addresses", aCustomer, s.addAddress},
		{"PUT /addresses/{id}", aCustomer, s.changeAddress},
		{"DELETE /addresses/{id}", aCustomer, s.dropAddress},

		{"GET /products", everybody, s.listProducts},
		{"GET /products/search", everybody, s.searchProducts},
		{"GET /products/{id}", everybody, s.showProduct},
		{"POST /products", anAdministrator, s.addProduct},
		{"PUT /products/{id}", anAdministrator, s.changeProduct},
		{"DELETE /products/{id}", anAdministrator, s.dropProduct},
		{"PUT /products/{id}/image", anAdministrator, s.putImage},
		{"GET /products/{id}/image", everybody, s.getImage},

		{"GET /products/{id}/stock", everybody, s.showStock},
		{"GET /stock", anAdministrator, s.lowStock},
		{"POST /stock/{id}", anAdministrator, s.changeStock},

		{"GET /cart", aCustomer, s.showCart},
		{"POST /cart/items", aCustomer, s.addItem},
		{"PUT /cart/items/{product}", aCustomer, s.changeItem},
		{"DELETE /cart/items/{product}", aCustomer, s.dropItem},
		{"DELETE /cart", aCustomer, s.emptyCart},

		{"POST /orders", aCustomer, s.placeOrder},
		{"GET /orders", aCustomer, s.listOrders},
		{"GET /orders/{id}", aCustomer, s.showOrder},
		{"POST /orders/{id}/payment", aCustomer, s.pay},
		{"POST /orders/{id}/cancel", aCustomer, s.cancel},
		{"POST /orders/{id}/shipment", anAdministrator, s.ship},
		{"GET /orders/{id}/events", aCustomer, s.events},
		{"GET /orders/{id}/invoice", aCustomer, s.invoice},

		{"GET /reports/sales.csv", anAdministrator, s.salesReport},
		{"GET /reports/stock.csv", anAdministrator, s.stockReport},
		{"GET /reports/days", anAdministrator, s.daysReport},
		{"GET /reports/best", anAdministrator, s.bestReport},

		{"GET /admin/customers", anAdministrator, s.listCustomers},
		{"GET /admin/orders", anAdministrator, s.allOrders},
		{"PUT /admin/customers/{id}/role", anAdministrator, s.changeRole},
		{"DELETE /admin/customers/{id}/sessions", anAdministrator, s.endSessions},

		{"GET /health", everybody, s.health},
		{"GET /ready", everybody, s.ready},
		{"GET /metrics", everybody, s.metrics},
	}
}

func newShop(settings settings, db *pgxpool.Pool) *shop {
	s := &shop{
		db: db, payments: newPayments(settings.payments), passwords: newPasswords(), mux: http.NewServeMux(),
		secret: settings.secret, folder: settings.folder, trial: settings.trial, ended: make(chan struct{}),
	}
	routes := s.routes()
	s.counters = newCounters(routes)
	for _, route := range routes {
		s.mux.Handle(route.pattern, s.serving(route))
	}
	return s
}

// The answer to a request, and what its line of the log says of it.
type answer struct {
	http.ResponseWriter
	// 0 until the answer has begun.
	status   int
	customer int64
}

func (a *answer) WriteHeader(status int) {
	if a.status == 0 {
		a.status = status
	}
	a.ResponseWriter.WriteHeader(status)
}

func (a *answer) Write(bytes []byte) (int, error) {
	if a.status == 0 {
		a.status = http.StatusOK
	}
	return a.ResponseWriter.Write(bytes)
}

// What `http.ResponseController` flushes.
func (a *answer) Unwrap() http.ResponseWriter {
	return a.ResponseWriter
}

func (s *shop) ServeHTTP(w http.ResponseWriter, r *http.Request) {
	began := time.Now()
	a := &answer{ResponseWriter: w}
	defer func() {
		why := recover()
		if why != nil && why != http.ErrAbortHandler {
			slog.Error("a panic", "why", why, "stack", string(debug.Stack()))
			if a.status == 0 {
				http.Error(a, "a panic", http.StatusInternalServerError)
				why = nil
			}
		}
		took := time.Since(began)
		name := r.Pattern
		if name == "" {
			name = noRoute
		}
		s.counters.count(name, a.status, took)
		slog.LogAttrs(r.Context(), slog.LevelInfo, "request", slog.String("method", r.Method), slog.String("route", name), slog.Int("status", a.status),
			slog.Float64("ms", float64(took.Microseconds())/1000), slog.Int64("customer", a.customer), slog.String("request", rand.Text()))
		if why != nil {
			// What has begun is cut, so that its client does not take the half for the whole.
			panic(http.ErrAbortHandler)
		}
	}()
	a.Header().Set("Cache-Control", "no-store")
	a.Header().Set("X-Content-Type-Options", "nosniff")
	s.mux.ServeHTTP(a, r)
}

func (s *shop) serving(route route) http.HandlerFunc {
	open := strings.IndexByte(route.pattern, '{')
	name := ""
	if open >= 0 {
		name = route.pattern[open+1 : strings.IndexByte(route.pattern, '}')]
	}
	return func(w http.ResponseWriter, r *http.Request) {
		a := w.(*answer)
		if err := s.serve(a, r, route, name); err != nil {
			s.refuse(a, r, err)
		}
	}
}

func (s *shop) serve(a *answer, r *http.Request, route route, name string) error {
	asked := &request{Request: r}
	if name != "" {
		var there bool
		if asked.number, there = numberOf(r.PathValue(name)); !there {
			// It is a path the shop does not have, and is counted as one.
			r.Pattern = ""
			return errNotFound
		}
	}
	if route.access != everybody {
		var there bool
		if asked.caller, there = s.callerOf(r, false); !there {
			return errSignIn
		}
		a.customer = asked.customer
		if route.access == anAdministrator {
			if err := s.holdAdministrator(asked); err != nil {
				return err
			}
		}
	}
	asked.panics = s.trial && r.Header.Get("X-Trial") != ""
	if asked.panics && route.pattern != "POST /orders" {
		panic("asked to, by a trial")
	}
	return route.work(a, asked)
}

// A number of a path: 1 to 18 digits, the first not 0.
func numberOf(text string) (int64, bool) {
	if len(text) < 1 || len(text) > 18 || text[0] == '0' {
		return 0, false
	}
	for _, digit := range []byte(text) {
		if digit < '0' || digit > '9' {
			return 0, false
		}
	}
	number, err := strconv.ParseInt(text, 10, 64)
	return number, err == nil
}

// Answers a request whose route ended with an error.
func (s *shop) refuse(a *answer, r *http.Request, err error) {
	var refused *refusal
	var tooLong *http.MaxBytesError
	var broken *failure
	switch {
	case a.status != 0:
		// What has begun is cut, so that its client does not take the half for the whole.
		if r.Context().Err() == nil {
			slog.Warn("an answer was cut", "error", err)
		}
		panic(http.ErrAbortHandler)
	case errors.As(err, &refused):
		writeJSON(a, refused.status, refused.body)
	case errors.As(err, &tooLong):
		writeJSON(a, http.StatusRequestEntityTooLarge, complaint{"too long"})
	case r.Context().Err() != nil:
		// Its client is gone, and hears nothing of this.
		a.WriteHeader(499)
	case errors.As(err, &broken):
		slog.Error("what a request needs is broken", "error", err)
		// What the route said of the answer it meant to give is not said of this one, which no cache may keep.
		a.Header().Set("Cache-Control", "no-store")
		a.Header().Del("Etag")
		writeJSON(a, http.StatusInternalServerError, complaint{"broken"})
	default:
		slog.Warn("the database", "error", err)
		writeJSON(a, http.StatusServiceUnavailable, complaint{"try again"})
	}
}

type state struct {
	Status string `json:"status"`
}

func (s *shop) health(w http.ResponseWriter, r *request) error {
	return writeJSON(w, http.StatusOK, state{"ok"})
}

func (s *shop) ready(w http.ResponseWriter, r *request) error {
	if !s.ending.Load() {
		ctx, cancel := context.WithTimeout(r.Context(), time.Second)
		defer cancel()
		var one int
		if err := s.db.QueryRow(ctx, "select 1").Scan(&one); err == nil {
			return writeJSON(w, http.StatusOK, state{"ready"})
		}
	}
	return writeJSON(w, http.StatusServiceUnavailable, state{"not ready"})
}

func (s *shop) metrics(w http.ResponseWriter, r *request) error {
	return writeText(w, "text/plain; version=0.0.4", s.counters.text())
}
