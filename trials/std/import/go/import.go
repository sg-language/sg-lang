// `import` in Go, on `encoding/json` or, built with the tag `v2`, on `encoding/json/v2`, and the packages of
// `std/uuid`, `std/decimal`, `std/unicode` and the others (choice 4310). See ../sg/import.sg for what it does and
// prints.
package main

import (
	"bufio"
	"bytes"
	"cmp"
	"fmt"
	"net/url"
	"os"
	"regexp"
	"slices"
	"strings"
	"time"
	"uuid"

	"github.com/shopspring/decimal"
	"golang.org/x/text/unicode/norm"
)

const longestNote = 4000

type item struct {
	Sku      string          `json:"sku"`
	Quantity int64           `json:"quantity"`
	Price    decimal.Decimal `json:"price"`
}

type order struct {
	ID       uuid.UUID       `json:"id"`
	At       time.Time       `json:"at"`
	Name     string          `json:"name"`
	Email    string          `json:"email"`
	Currency string          `json:"currency"`
	Amount   decimal.Decimal `json:"amount"`
	Referrer *string         `json:"referrer"`
	Items    []item          `json:"items"`
	Note     *string         `json:"note"`
}

type dayAndCurrency struct {
	year     int
	month    time.Month
	day      int
	currency int
}

type total struct {
	orders int64
	amount decimal.Decimal
}

type counts struct {
	orders, refused int64
	refusedFirst    []int64
	refusedSum      int64
	least, most     uuid.UUID
	direct          int64
	days            map[dayAndCurrency]*total
	sites           map[string]int64
	customers       map[string]int64
}

type dayTotal struct {
	Day      string `json:"day"`
	Currency string `json:"currency"`
	Orders   int64  `json:"orders"`
	Amount   string `json:"amount"`
}

type most struct {
	Name   string `json:"name"`
	Orders int64  `json:"orders"`
}

type summary struct {
	Orders        int64      `json:"orders"`
	Refused       int64      `json:"refused"`
	RefusedFirst  []int64    `json:"refusedFirst"`
	RefusedSum    int64      `json:"refusedSum"`
	Least         string     `json:"least"`
	Most          string     `json:"most"`
	Direct        int64      `json:"direct"`
	SiteCount     int        `json:"siteCount"`
	CustomerCount int        `json:"customerCount"`
	Days          []dayTotal `json:"days"`
	Sites         []most     `json:"sites"`
	Customers     []most     `json:"customers"`
}

var email = regexp.MustCompile(`^[a-z0-9._+-]{1,64}@([a-z0-9-]+\.)+[a-z]{2,10}$`)
var currencies = []string{"EUR", "GBP", "TRY", "USD"}

// Whether the items of an order are ones and make its amount.
func (o *order) itemsHold() bool {
	sum := decimal.Zero
	for i := range o.Items {
		it := &o.Items[i]
		if it.Sku == "" || it.Quantity < 1 {
			return false
		}
		sum = sum.Add(it.Price.Mul(decimal.NewFromInt(it.Quantity)))
	}
	return len(o.Items) > 0 && sum.Equal(o.Amount)
}

// Counts an order; false, and nothing counted, for one that is refused.
func (c *counts) take(o *order) bool {
	if !email.MatchString(o.Email) || (o.Note != nil && len(*o.Note) > longestNote) || !o.itemsHold() {
		return false
	}
	currency := slices.Index(currencies, o.Currency)
	if currency < 0 {
		return false
	}
	if o.Referrer == nil {
		c.direct++
	} else {
		from, err := url.Parse(*o.Referrer)
		if err != nil || (from.Scheme != "https" && from.Scheme != "http") || from.Host == "" {
			return false
		}
		c.sites[from.Hostname()]++
	}
	c.orders++
	year, month, date := o.At.UTC().Date()
	key := dayAndCurrency{year, month, date, currency}
	day := c.days[key]
	if day == nil {
		day = &total{}
		c.days[key] = day
	}
	day.orders++
	day.amount = day.amount.Add(o.Amount)
	c.customers[norm.NFC.String(o.Name)]++
	if c.orders == 1 || o.ID.Compare(c.least) < 0 {
		c.least = o.ID
	}
	if c.orders == 1 || o.ID.Compare(c.most) > 0 {
		c.most = o.ID
	}
	return true
}

// The ten names with the most orders, the first by name where two have as many.
func ten(counted map[string]int64) []most {
	all := make([]most, 0, len(counted))
	for name, orders := range counted {
		all = append(all, most{name, orders})
	}
	slices.SortFunc(all, func(a, b most) int {
		return cmp.Or(cmp.Compare(b.Orders, a.Orders), strings.Compare(a.Name, b.Name))
	})
	return all[:min(10, len(all))]
}

func (c *counts) summary() *summary {
	days := make([]dayTotal, 0, len(c.days))
	for key, day := range c.days {
		days = append(days, dayTotal{
			Day: fmt.Sprintf("%04d-%02d-%02d", key.year, key.month, key.day), Currency: currencies[key.currency], Orders: day.orders,
			Amount: day.amount.StringFixed(2),
		})
	}
	slices.SortFunc(days, func(a, b dayTotal) int {
		return cmp.Or(strings.Compare(a.Day, b.Day), strings.Compare(a.Currency, b.Currency))
	})
	s := &summary{
		Orders: c.orders, Refused: c.refused, RefusedFirst: c.refusedFirst, RefusedSum: c.refusedSum, Direct: c.direct,
		SiteCount: len(c.sites), CustomerCount: len(c.customers), Days: days, Sites: ten(c.sites), Customers: ten(c.customers),
	}
	if c.orders > 0 {
		s.Least, s.Most = c.least.String(), c.most.String()
	}
	return s
}

func countsOf(path string) (*counts, error) {
	file, err := os.Open(path)
	if err != nil {
		return nil, err
	}
	defer file.Close()
	c := &counts{refusedFirst: []int64{}, days: map[dayAndCurrency]*total{}, sites: map[string]int64{}, customers: map[string]int64{}}
	lines := bufio.NewScanner(file)
	lines.Buffer(make([]byte, 65536), 1<<20)
	for number := int64(1); lines.Scan(); number++ {
		var o order
		if unmarshal(lines.Bytes(), &o) == nil && c.take(&o) {
			continue
		}
		c.refused++
		c.refusedSum += number
		if len(c.refusedFirst) < 10 {
			c.refusedFirst = append(c.refusedFirst, number)
		}
	}
	return c, lines.Err()
}

func main() {
	if len(os.Args) != 2 {
		fmt.Fprintln(os.Stderr, "usage: import FILE")
		os.Exit(2)
	}
	c, err := countsOf(os.Args[1])
	var text bytes.Buffer
	if err == nil {
		err = marshal(&text, c.summary())
	}
	if err != nil {
		fmt.Fprintln(os.Stderr, "import:", err)
		os.Exit(1)
	}
	fmt.Printf("%s\n", text.Bytes())
}
