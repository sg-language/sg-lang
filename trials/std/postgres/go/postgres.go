// `postgres` in Go: a server of PostgreSQL asked over one connection (choice 4505). See ../sg/main.sg for what each command
// does and prints. `with_pgx.go` asks with the calls of `pgx`, and `with_sql.go`, built with `-tags stdsql`, with `database/sql`
// over the same driver. Here is what the two share: what a row is read into, what is added up of it, and the command line.
package main

import (
	"context"
	"errors"
	"fmt"
	"os"
	"strconv"
	"time"

	"github.com/jackc/pgx/v5/pgconn"
	"github.com/jackc/pgx/v5/pgconn/ctxwatch"
	"github.com/shopspring/decimal"
)

const usage = "usage: postgres server DB | one DB TIMES | statements DB COUNT TIMES | rows DB TIMES | wide DB TIMES | typed DB TIMES | broad DB TIMES | insert DB ROWS | insert-each DB ROWS | batch DB ROWS SIZE | mixed DB BATCHES | transfer DB TIMES | conflicts DB TASKS TIMES | texts DB TIMES | documents DB TIMES | limit DB TIMES | cut DB TIMES"

// 2023-11-14T22:13:20Z, where the moments of the rows begin.
const start = 1700000000000

// How many accounts and tellers a branch of `pgbench` has.
const (
	accounts = 100000
	tellers  = 10
)

const (
	selectNumber   = "select id, number from numbers where id = $1"
	selectEvents   = "select id, customer, amount, note, created from events"
	selectEntries  = "select id, token, amount, day, at, created, details, marks, note, paid from entries"
	selectProducts = "select id, name, category, price, stock, weight, active, created from products order by id"
	selectBroad    = "select * from broad where id = $1"
	insertEvent    = "insert into events (id, customer, amount, note, created) values ($1, $2, $3, $4, $5)"
	insertOrder    = "insert into orders (customer, amount, note, created) values ($1, $2, $3, $4) returning id"
	updateEvent    = "update events set note = $1 where id = $2"
	deleteEvent    = "delete from events where id = $1"
	countBranches  = "select count(*) from pgbench_branches"
	updateAccount  = "update pgbench_accounts set abalance = abalance + $1 where aid = $2"
	selectAccount  = "select abalance from pgbench_accounts where aid = $1"
	updateTeller   = "update pgbench_tellers set tbalance = tbalance + $1 where tid = $2"
	updateBranch   = "update pgbench_branches set bbalance = bbalance + $1 where bid = $2"
	insertHistory  = "insert into pgbench_history (tid, bid, aid, delta, mtime) values ($1, $2, $3, $4, current_timestamp)"
	selectText     = "select body from texts where id = $1"
	selectDocument = "select body from documents where id = $1"
)

// How long a command may take where the case asks for a limit, and one that is meant to be cut.
const (
	enough = 5 * time.Second
	short  = 20 * time.Millisecond
)

// Numbers that look drawn, the same in each language: those of Park and Miller.
type drawn struct {
	state int64
}

func drawnFrom(seed int64) *drawn {
	return &drawn{seed*7919 + 1}
}

// One from 0 to `most`, without it.
func (d *drawn) below(most int64) int64 {
	d.state = d.state * 48271 % 2147483647
	return d.state % most
}

type numbers struct {
	rows, sum int64
}

func (n *numbers) add(id, number int32) {
	n.rows++
	n.sum += int64(id) + int64(number)
}

func (n *numbers) show() {
	fmt.Printf("rows %d\nsum %d\n", n.rows, n.sum)
}

type event struct {
	id       int64
	customer int32
	amount   float64
	note     string
	created  time.Time
}

// The event `id`, counted from 1, as the server's own have it.
func eventOf(id int64) event {
	drawn := (id - 1) * 2654435761 % 4294967296
	return event{id, int32(drawn % 100000), float64(drawn%1000000) / 100, "order " + strconv.FormatInt(id, 10) + " of a customer", time.UnixMilli(start + drawn)}
}

type events struct {
	rows, ids, customers, cents, bytes, moments int64
}

func (s *events) add(id int64, customer int32, amount float64, note []byte, created time.Time) {
	s.rows++
	s.ids += id
	s.customers += int64(customer)
	s.cents += int64(amount*100 + 0.5)
	s.bytes += int64(len(note))
	s.moments += created.UnixMilli() - start
}

func (s *events) show() {
	fmt.Printf("rows %d\nids %d\ncustomers %d\ncents %d\nbytes %d\nmoments %d\n", s.rows, s.ids, s.customers, s.cents, s.bytes, s.moments)
}

type details struct {
	Kind  string `json:"kind"`
	Size  int64  `json:"size"`
	Ready bool   `json:"ready"`
}

type entries struct {
	rows, nulls, ids, tokens, days, clocks, moments, sizes, marks, bytes, paid int64
	amounts                                                                    decimal.Decimal
}

func (s *entries) details(d *details) {
	s.sizes += int64(len(d.Kind)) + d.Size
	if d.Ready {
		s.sizes++
	}
}

func (s *entries) show() {
	fmt.Printf("rows %d\nnulls %d\nids %d\ntokens %d\namounts %d\ndays %d\nclocks %d\nmoments %d\nsizes %d\nmarks %d\nbytes %d\npaid %d\n", s.rows, s.nulls, s.ids, s.tokens,
		s.amounts.Mul(decimal.NewFromInt(10000)).IntPart(), s.days, s.clocks, s.moments, s.sizes, s.marks, s.bytes, s.paid)
}

type product struct {
	ID       int64
	Name     string
	Category *string
	Price    decimal.Decimal
	Stock    int32
	Weight   float64
	Active   bool
	Created  time.Time
}

type products struct {
	rows, ids, bytes, stock, active, moments int64
	prices                                   decimal.Decimal
	weight                                   float64
}

func (s *products) add(p *product) {
	s.rows++
	s.ids += p.ID
	s.bytes += int64(len(p.Name))
	if p.Category != nil {
		s.bytes += int64(len(*p.Category))
	}
	s.prices = s.prices.Add(p.Price)
	s.stock += int64(p.Stock)
	s.weight += p.Weight
	if p.Active {
		s.active++
	}
	s.moments += p.Created.UnixMilli() - start
}

func (s *products) show() {
	fmt.Printf("rows %d\nids %d\nbytes %d\nprices %d\nstock %d\nweight %d\nactive %d\nmoments %d\n", s.rows, s.ids, s.bytes, s.prices.Mul(decimal.NewFromInt(100)).IntPart(), s.stock,
		int64(s.weight*8), s.active, s.moments)
}

type broad struct {
	ID                                                                             int64
	TextA, TextB, TextC, TextD, TextE, TextF, TextG, TextH, TextI, TextJ           string
	WholeA, WholeB, WholeC, WholeD, WholeE, WholeF, WholeG, WholeH, WholeI, WholeJ int64
	PartA, PartB, PartC, PartD, PartE, PartF, PartG, PartH, PartI, PartJ           float64
	FlagA, FlagB, FlagC, FlagD, FlagE                                              bool
	MomentA, MomentB, MomentC, MomentD                                             time.Time
}

type broads struct {
	rows, bytes, wholes, flags, moments int64
	parts                               float64
}

func (s *broads) add(b *broad) {
	s.rows += b.ID
	s.bytes += int64(len(b.TextA) + len(b.TextE) + len(b.TextJ))
	s.wholes += b.WholeA + b.WholeE + b.WholeJ
	s.parts += b.PartA + b.PartE + b.PartJ
	for _, flag := range [...]bool{b.FlagA, b.FlagB, b.FlagE} {
		if flag {
			s.flags++
		}
	}
	s.moments += b.MomentA.Unix() + b.MomentD.Unix() - 2*start/1000
}

func (s *broads) show() {
	fmt.Printf("rows %d\nbytes %d\nwholes %d\nparts %d\nflags %d\nmoments %d\n", s.rows, s.bytes, s.wholes, int64(s.parts*8), s.flags, s.moments)
}

type transfer struct {
	account, teller, branch, delta int64
}

func transferOf(d *drawn, branches int64) transfer {
	return transfer{d.below(branches*accounts) + 1, d.below(branches*tellers) + 1, d.below(branches) + 1, d.below(10001) - 5000}
}

type order struct {
	Number   int64 `json:"number"`
	Paid     bool  `json:"paid"`
	Customer struct {
		Name  string `json:"name"`
		City  string `json:"city"`
		Since int64  `json:"since"`
	} `json:"customer"`
	Lines []struct {
		Sku      string  `json:"sku"`
		Title    string  `json:"title"`
		Quantity int64   `json:"quantity"`
		Price    float64 `json:"price"`
		Gift     bool    `json:"gift"`
		Note     *string `json:"note"`
	} `json:"lines"`
}

type orders struct {
	numbers, lines, bytes, quantity, gifts int64
	prices                                 float64
}

func (s *orders) add(o *order) {
	s.numbers += o.Number + o.Customer.Since
	if o.Paid {
		s.numbers++
	}
	s.bytes += int64(len(o.Customer.Name) + len(o.Customer.City))
	for i := range o.Lines {
		line := &o.Lines[i]
		s.lines++
		s.bytes += int64(len(line.Sku) + len(line.Title))
		if line.Note != nil {
			s.bytes += int64(len(*line.Note))
		}
		s.quantity += line.Quantity
		s.prices += line.Price
		if line.Gift {
			s.gifts++
		}
	}
}

func (s *orders) show() {
	fmt.Printf("numbers %d\nlines %d\nbytes %d\nquantity %d\nprices %d\ngifts %d\n", s.numbers, s.lines, s.bytes, s.quantity, int64(s.prices*8), s.gifts)
}

// What a connection does when the time of a command is over: the server is asked to stop the command, and the connection is kept. Without it
// `pgx` closes the connection.
func stopping(conn *pgconn.PgConn) ctxwatch.Handler {
	return &pgconn.CancelRequestContextWatcherHandler{Conn: conn, DeadlineDelay: enough}
}

// Whether a command was ended by its limit.
func ended(err error) bool {
	var said *pgconn.PgError
	return errors.Is(err, context.DeadlineExceeded) || errors.As(err, &said) && said.Code == "57014"
}

// Whether the database ended a transaction for a conflict with another, which a second try may not meet.
func met(err error) bool {
	var said *pgconn.PgError
	return errors.As(err, &said) && (said.Code == "40001" || said.Code == "40P01")
}

// Runs `work` again while it meets another transaction, with the pauses of SG's `transactionAsync`: from up to 10 ms to up to 80 ms, drawn.
func retried(work func() error) error {
	for try := 0; ; try++ {
		err := work()
		if err == nil || !met(err) {
			return err
		}
		if try%5 < 4 {
			time.Sleep(time.Duration(pause(int64(10<<(try%5))+1)) * time.Millisecond)
		}
	}
}

func fail() {
	fmt.Fprintln(os.Stderr, usage)
	os.Exit(2)
}

func number(text string, most int64) int64 {
	value, err := strconv.ParseInt(text, 10, 64)
	if err != nil || value < 1 || value > most {
		fail()
	}
	return value
}

func main() {
	args := os.Args[1:]
	copied := len(args) > 0 && args[0] == "--copy"
	if copied {
		args = args[1:]
	}
	if len(args) < 2 {
		fail()
	}
	ctx := context.Background()
	command, address := args[0], args[1]
	var err error
	const most = 1000000000
	switch {
	case command == "server" && len(args) == 2:
		err = server(ctx, address)
	case command == "one" && len(args) == 3:
		err = one(ctx, address, number(args[2], most))
	case command == "limit" && len(args) == 3:
		err = limited(ctx, address, number(args[2], most))
	case command == "statements" && len(args) == 4:
		err = statements(ctx, address, number(args[2], 1000000), number(args[3], most))
	case command == "rows" && len(args) == 3:
		err = rows(ctx, address, number(args[2], most))
	case command == "wide" && len(args) == 3:
		err = wide(ctx, address, number(args[2], most))
	case command == "typed" && len(args) == 3:
		err = typed(ctx, address, number(args[2], most))
	case command == "broad" && len(args) == 3:
		err = broadly(ctx, address, number(args[2], most))
	case command == "insert" && len(args) == 3:
		err = insert(ctx, address, number(args[2], most))
	case command == "insert-each" && len(args) == 3:
		err = insertEach(ctx, address, number(args[2], most))
	case command == "batch" && len(args) == 4 && copied:
		err = copyIn(ctx, address, number(args[2], most))
	case command == "batch" && len(args) == 4:
		err = batch(ctx, address, number(args[2], most), number(args[3], most))
	case command == "mixed" && len(args) == 3:
		err = mixed(ctx, address, number(args[2], most))
	case command == "transfer" && len(args) == 3:
		err = transfers(ctx, address, number(args[2], most))
	case command == "conflicts" && len(args) == 4:
		err = conflicts(ctx, address, number(args[2], 1000), number(args[3], most))
	case command == "texts" && len(args) == 3:
		err = texts(ctx, address, number(args[2], most))
	case command == "documents" && len(args) == 3:
		err = documents(ctx, address, number(args[2], most))
	case command == "cut" && len(args) == 3:
		err = cut(ctx, address, number(args[2], most))
	default:
		fail()
	}
	if err != nil {
		fmt.Fprintln(os.Stderr, "postgres:", err)
		os.Exit(1)
	}
}

// TASKS goroutines, each with a connection of its own.
func conflicts(ctx context.Context, address string, tasks, times int64) error {
	type result struct {
		moved int64
		err   error
	}
	results := make(chan result, tasks)
	for seed := int64(1); seed <= tasks; seed++ {
		go func() {
			moved, err := moves(ctx, address, seed, times)
			results <- result{moved, err}
		}()
	}
	var moved int64
	for range tasks {
		one := <-results
		if one.err != nil {
			return one.err
		}
		moved += one.moved
	}
	fmt.Printf("done %d\nmoved %d\n", tasks*times, moved)
	return nil
}
