// `requests` in Go, on `encoding/json` or, built with the tag `v2`, on `encoding/json/v2`, and the packages of
// `std/uuid`, `std/decimal`, `std/unicode` and the others (choice 4311). See ../sg/requests.sg for what it does
// and prints.
package main

import (
	"bytes"
	"encoding/base64"
	"encoding/binary"
	"fmt"
	"net/url"
	"os"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"time"
	"uuid"

	"github.com/shopspring/decimal"
	"golang.org/x/text/unicode/norm"
)

const requestCount = 64

// An hour that is long past, and one that is far away.
const (
	past    = 1700000000
	farAway = 4102444800
)

type request struct {
	address, token string
	body           []byte
}

type claims struct {
	Sub   uuid.UUID `json:"sub"`
	Scope string    `json:"scope"`
	Exp   int64     `json:"exp"`
}

type item struct {
	Sku      string          `json:"sku"`
	Name     string          `json:"name"`
	Quantity int64           `json:"quantity"`
	Price    decimal.Decimal `json:"price"`
}

type order struct {
	Customer string  `json:"customer"`
	Email    string  `json:"email"`
	Currency string  `json:"currency"`
	Coupon   *string `json:"coupon"`
	Items    []item  `json:"items"`
}

type line struct {
	Sku      string `json:"sku"`
	Name     string `json:"name"`
	Quantity int64  `json:"quantity"`
	Price    string `json:"price"`
	Total    string `json:"total"`
}

type reply struct {
	ID         uuid.UUID `json:"id"`
	Link       string    `json:"link"`
	CreatedAt  time.Time `json:"createdAt"`
	Shop       uuid.UUID `json:"shop"`
	CustomerID uuid.UUID `json:"customerId"`
	Customer   string    `json:"customer"`
	Email      string    `json:"email"`
	Currency   string    `json:"currency"`
	Coupon     *string   `json:"coupon"`
	Lines      []line    `json:"lines"`
	Net        string    `json:"net"`
	Discount   string    `json:"discount"`
	Tax        string    `json:"tax"`
	Shipping   string    `json:"shipping"`
	Total      string    `json:"total"`
}

type problem struct {
	Status int    `json:"status"`
	Error  string `json:"error"`
}

type answer struct {
	status int
	total  decimal.Decimal
	text   []byte
}

var email = regexp.MustCompile(`^[a-z0-9._+-]{1,64}@([a-z0-9-]+\.)+[a-z]{2,10}$`)

var (
	cent         = decimal.New(1, -2)
	taxRate      = decimal.New(20, -2)
	freeShipping = decimal.NewFromInt(500)
	shippingCost = decimal.New(750, -2)
)

// SplitMix64 over a place, so that the numbers are the same in every language.
func mixed(place uint64) uint64 {
	z := place + 0x9E3779B97F4A7C15
	z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9
	z = (z ^ (z >> 27)) * 0x94D049BB133111EB
	return z ^ (z >> 31)
}

// The id of version 4 whose bits are those of two places.
func idOf(place uint64) (id uuid.UUID) {
	binary.BigEndian.PutUint64(id[:8], mixed(place)&0xFFFF_FFFF_FFFF_0FFF|0x4000)
	binary.BigEndian.PutUint64(id[8:], mixed(place+1)&0x3FFF_FFFF_FFFF_FFFF|0x8000_0000_0000_0000)
	return id
}

const (
	good = iota - 1
	ended
	notAllowed
	notBase64
	otherPath
	notShop
	cutBody
	noQuantity
	commaPrice
)

// Why the request at `index` is refused, or `good`.
func faultOf(index int, some bool) int {
	if some && index%4 == 3 {
		return index / 4 % 8
	}
	return good
}

func tokenOf(index, fault int) string {
	place := uint64(10000 + 10*index)
	scope, exp := "orders:read orders:write profile", farAway
	if fault == notAllowed {
		scope = "orders:read profile"
	}
	if fault == ended {
		exp = past
	}
	text := fmt.Sprintf(`{"iss":"https://login.example.com/","sub":"%s","scope":"%s","iat":1798102800,"exp":%d}`, idOf(place), scope, exp)
	var signature [32]byte
	for k := range 4 {
		binary.BigEndian.PutUint64(signature[8*k:], mixed(place+2+uint64(k)))
	}
	middle := base64.RawURLEncoding.EncodeToString([]byte(text))
	if fault == notBase64 {
		middle = middle[:20] + "!" + middle[21:]
	}
	return base64.RawURLEncoding.EncodeToString([]byte(`{"alg":"HS256","typ":"JWT"}`)) + "." + middle + "." +
		base64.RawURLEncoding.EncodeToString(signature[:])
}

func addressOf(index, fault int) string {
	shop, last := idOf(uint64(20000+2*index)).String(), "orders"
	if fault == notShop {
		shop = shop[:30] + "x" + shop[31:]
	}
	if fault == otherPath {
		last = "refunds"
	}
	return fmt.Sprintf("https://api.example.com/v1/shops/%s/%s?source=web&campaign=spring%%20sale&page=%d", shop, last, index)
}

func bodyOf(index, items, fault int) []byte {
	// One name in two as a Mac writes it: the letter, and then its mark.
	customers := [8]string{
		"Ayşe Yılmaz", "Zoe\u0308 Bronte\u0308", "Łukasz Żółć", "Ays\u0327e C\u0327elik", "Grace Hopper", "Ju\u0308rgen Mu\u0308ller",
		"Nguyễn Thị Hương", "Jose\u0301 Garci\u0301a",
	}
	mails := [8]string{"ada", "grace.hopper", "linus", "ken+shop", "barbara", "dennis_r", "margaret", "alan"}
	products := [8]string{"linen shirt", "cam bardak", "Kaffeemühle", `13\" screen`, "notebook", "日本茶", "desk lamp", "wool socks"}
	currencies := [4]string{"EUR", "GBP", "TRY", "USD"}
	draw := mixed(uint64(index))
	coupon := "null"
	if index%2 != 0 {
		coupon = fmt.Sprintf(`"SAVE%d"`, 5+(draw>>24)%20)
	}
	var text bytes.Buffer
	fmt.Fprintf(&text, `{"customer":"%s","email":"%s%d@example.com","currency":"%s","coupon":%s,"items":[`,
		customers[draw%8], mails[(draw>>8)%8], draw>>54, currencies[(draw>>16)%4], coupon)
	for k := range items {
		d := mixed(uint64(30000 + index*items + k))
		quantity, cents, point := 1+(d>>30)%9, 100+(d>>35)%99900, '.'
		if k == items-1 && fault == noQuantity {
			quantity = 0
		}
		if k == items-1 && fault == commaPrice {
			point = ','
		}
		if k > 0 {
			text.WriteByte(',')
		}
		fmt.Fprintf(&text, `{"sku":"SKU-%d","name":"%s","quantity":%d,"price":"%d%c%02d"}`,
			d%100000, products[(d>>20)%8], quantity, cents/100, point, cents%100)
	}
	if fault != cutBody {
		text.WriteString("]}")
	}
	return text.Bytes()
}

func written(value any) []byte {
	var buffer bytes.Buffer
	if err := marshal(&buffer, value); err != nil {
		panic(err)
	}
	return buffer.Bytes()
}

func refused(status int, why string) answer {
	return answer{status: status, text: written(&problem{status, why})}
}

// The claims of a token of three parts, and whether it is one.
func claimsOf(token string) (c claims, ok bool) {
	parts := strings.Split(token, ".")
	if len(parts) != 3 {
		return c, false
	}
	signature, err := base64.RawURLEncoding.DecodeString(parts[2])
	if err != nil || len(signature) != 32 {
		return c, false
	}
	text, err := base64.RawURLEncoding.DecodeString(parts[1])
	if err != nil {
		return c, false
	}
	return c, unmarshal(text, &c) == nil
}

// The shop of the address `/v1/shops/SHOP/orders`, and whether it is such a one.
func shopOf(address string) (uuid.UUID, bool) {
	u, err := url.Parse(address)
	if err != nil {
		return uuid.UUID{}, false
	}
	parts := strings.Split(u.Path, "/")
	if len(parts) != 5 || parts[1] != "v1" || parts[2] != "shops" || parts[4] != "orders" {
		return uuid.UUID{}, false
	}
	shop, err := uuid.Parse(parts[3])
	return shop, err == nil
}

func (o *order) holds() bool {
	for i := range o.Items {
		it := &o.Items[i]
		if it.Sku == "" || it.Quantity < 1 || it.Quantity > 100 || !it.Price.IsPositive() {
			return false
		}
	}
	return len(o.Items) > 0 && email.MatchString(o.Email)
}

// The share of the price a coupon takes off, `SAVE10` a tenth.
func shareOf(coupon *string) decimal.Decimal {
	if coupon == nil {
		return decimal.Zero
	}
	percent, found := strings.CutPrefix(*coupon, "SAVE")
	n, err := strconv.Atoi(percent)
	if !found || err != nil {
		return decimal.Zero
	}
	return cent.Mul(decimal.NewFromInt(int64(n)))
}

func accepted(o *order, customer, shop uuid.UUID, now time.Time) answer {
	id := uuid.NewV7()
	net := decimal.Zero
	lines := make([]line, 0, len(o.Items))
	for i := range o.Items {
		it := &o.Items[i]
		total := it.Price.Mul(decimal.NewFromInt(it.Quantity))
		net = net.Add(total)
		lines = append(lines, line{Sku: it.Sku, Name: it.Name, Quantity: it.Quantity, Price: it.Price.StringFixed(2), Total: total.StringFixed(2)})
	}
	discount := net.Mul(shareOf(o.Coupon)).RoundBank(2)
	taxed := net.Sub(discount)
	tax := taxed.Mul(taxRate).RoundBank(2)
	shipping := shippingCost
	if taxed.GreaterThanOrEqual(freeShipping) {
		shipping = decimal.Zero
	}
	total := taxed.Add(tax).Add(shipping)
	return answer{201, total, written(&reply{
		ID: id, Link: "https://api.example.com/v1/shops/" + shop.String() + "/orders/" + id.String(), CreatedAt: now.UTC().Truncate(time.Second),
		Shop: shop, CustomerID: customer, Customer: norm.NFC.String(o.Customer), Email: o.Email, Currency: o.Currency, Coupon: o.Coupon,
		Lines: lines, Net: net.StringFixed(2), Discount: discount.StringFixed(2), Tax: tax.StringFixed(2), Shipping: shipping.StringFixed(2),
		Total: total.StringFixed(2),
	})}
}

func (r *request) answered() answer {
	now := time.Now()
	c, ok := claimsOf(r.token)
	if !ok || c.Exp <= now.Unix() {
		return refused(401, "the token is not one, or has ended")
	}
	if !slices.Contains(strings.Split(c.Scope, " "), "orders:write") {
		return refused(403, "the token does not allow orders")
	}
	shop, ok := shopOf(r.address)
	if !ok {
		return refused(404, "there is no such address")
	}
	var o order
	if unmarshal(r.body, &o) != nil {
		return refused(400, "the body is not an order")
	}
	if !o.holds() {
		return refused(422, "the order is not a whole one")
	}
	return accepted(&o, c.Sub, shop, now)
}

func main() {
	args := os.Args[1:]
	count, items := -1, 0
	if len(args) == 3 && (args[2] == "good" || args[2] == "mixed") {
		n, err := strconv.Atoi(args[0])
		k, errToo := strconv.Atoi(args[1])
		if err == nil && errToo == nil {
			count, items = n, k
		}
	}
	if count < 0 || items < 1 {
		fmt.Fprintln(os.Stderr, "usage: requests COUNT ITEMS good|mixed")
		os.Exit(2)
	}
	requests := make([]request, requestCount)
	for i := range requests {
		fault := faultOf(i, args[2] == "mixed")
		requests[i] = request{addressOf(i, fault), tokenOf(i, fault), bodyOf(i, items, fault)}
	}
	statuses := [6]int{201, 400, 401, 403, 404, 422}
	var answers [6]int
	size, sum, totals := 0, 0, decimal.Zero
	for i := range count {
		a := requests[i%requestCount].answered()
		answers[slices.Index(statuses[:], a.status)]++
		size += len(a.text)
		sum += int(a.text[len(a.text)-1-i%min(len(a.text), 200)])
		totals = totals.Add(a.total)
	}
	for k, status := range statuses {
		fmt.Println(status, answers[k])
	}
	fmt.Printf("bytes %d\nsum %d\ntotals %s\n", size, sum, totals.StringFixed(2))
}
