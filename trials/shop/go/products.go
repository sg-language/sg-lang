package main

import (
	"bytes"
	"crypto/rand"
	"crypto/sha256"
	"encoding/hex"
	"errors"
	"io"
	"net/http"
	"os"
	"path/filepath"
	"strconv"
)

// README.md, "The products, 8" and "The stock, 3".

const (
	mostPrice   = 100_000_000
	mostStock   = 1_000_000
	mostPicture = 2 * 1024 * 1024
)

type product struct {
	ID          int64  `json:"id"`
	SKU         string `json:"sku"`
	Name        string `json:"name"`
	Description string `json:"description"`
	Category    string `json:"category"`
	Price       int64  `json:"price"`
	Active      bool   `json:"active"`
	Stock       int64  `json:"stock"`
}

// A product in a list.
type line struct {
	ID       int64  `json:"id"`
	Name     string `json:"name"`
	Category string `json:"category"`
	Price    int64  `json:"price"`
	Stock    int64  `json:"stock"`
}

type products struct {
	Total    int64  `json:"total"`
	Products []line `json:"products"`
}

func (s *shop) listProducts(w http.ResponseWriter, r *request) error {
	query := r.URL.Query()
	category := query.Get("category")
	if err := hold(rule{category == "" || isText(category, 1, 50), "category"}); err != nil {
		return err
	}
	least, err := askedNumber(query, "min", 0, 0, mostPrice)
	if err != nil {
		return err
	}
	most, err := askedNumber(query, "max", mostPrice, 0, mostPrice)
	if err != nil {
		return err
	}
	order, there := map[string]string{
		"": "p.id", "id": "p.id", "price": "p.price, p.id", "-price": "p.price desc, p.id", "name": `p.name collate "C", p.id`,
	}[query.Get("sort")]
	if !there {
		return invalid("sort")
	}
	page, err := askedPage(query)
	if err != nil {
		return err
	}
	where, values := "p.active and p.price between $1 and $2", []any{least, most}
	if category != "" {
		where, values = where+" and p.category = $3", append(values, category)
	}
	ctx, cancel := within(r.Context())
	defer cancel()
	connection, err := s.db.Acquire(ctx)
	if err != nil {
		return err
	}
	defer connection.Release()
	var found products
	if err := connection.QueryRow(ctx, "select count(*) from products p where "+where, values...).Scan(&found.Total); err != nil {
		return err
	}
	size, start := "$"+strconv.Itoa(len(values)+1), "$"+strconv.Itoa(len(values)+2)
	found.Products, err = all[line](ctx, connection, "select p.id, p.name, p.category, p.price, s.count as stock from products p join stock s on s.product_id = p.id where "+
		where+" order by "+order+" limit "+size+" offset "+start, append(values, page.size, page.start)...)
	if err != nil {
		return err
	}
	return writeJSON(w, http.StatusOK, found)
}

type linesFound struct {
	Products []line `json:"products"`
}

func (s *shop) searchProducts(w http.ResponseWriter, r *request) error {
	words := r.URL.Query().Get("q")
	if err := hold(rule{isText(words, 1, 100), "q"}); err != nil {
		return err
	}
	ctx, cancel := within(r.Context())
	defer cancel()
	found, err := all[line](ctx, s.db, `select p.id, p.name, p.category, p.price, s.count as stock from products p join stock s on s.product_id = p.id
		where p.active and p.words @@ plainto_tsquery('simple', $1) order by p.id limit 20`, words)
	if err != nil {
		return err
	}
	return writeJSON(w, http.StatusOK, linesFound{found})
}

func (s *shop) showProduct(w http.ResponseWriter, r *request) error {
	ctx, cancel := within(r.Context())
	defer cancel()
	found, err := first[product](ctx, s.db, `select p.id, p.sku, p.name, p.description, p.category, p.price, p.active, s.count as stock
		from products p join stock s on s.product_id = p.id where p.id = $1 and p.active`, r.number)
	if err != nil {
		return absent(err, errNotFound)
	}
	return writeJSON(w, http.StatusOK, found)
}

type newProduct struct {
	SKU         *string `json:"sku"`
	Name        *string `json:"name"`
	Description *string `json:"description"`
	Category    *string `json:"category"`
	Price       *int64  `json:"price"`
	Stock       *int64  `json:"stock"`
}

func (s *shop) addProduct(w http.ResponseWriter, r *request) error {
	p, err := readJSON[newProduct](w, r)
	if err != nil {
		return err
	}
	if err := hold(rule{isText(*p.SKU, 1, 40), "sku"}); err != nil {
		return err
	}
	if err := holdProduct(*p.Name, *p.Description, *p.Category, *p.Price); err != nil {
		return err
	}
	if err := hold(rule{*p.Stock >= 0 && *p.Stock <= mostStock, "stock"}); err != nil {
		return err
	}
	ctx, cancel := within(r.Context())
	defer cancel()
	var id int64
	err = s.db.QueryRow(ctx, `with p as (insert into products (sku, name, description, category, price) values ($1, $2, $3, $4, $5) returning id)
		insert into stock (product_id, count) select id, $6 from p returning product_id`, *p.SKU, *p.Name, *p.Description, *p.Category, *p.Price, *p.Stock).Scan(&id)
	if err != nil {
		return taken(err)
	}
	return writeJSON(w, http.StatusCreated, product{id, *p.SKU, *p.Name, *p.Description, *p.Category, *p.Price, true, *p.Stock})
}

func holdProduct(name, description, category string, price int64) error {
	return hold(rule{isText(name, 1, 200), "name"}, rule{isText(description, 0, 4000), "description"}, rule{isText(category, 1, 50), "category"},
		rule{price >= 1 && price <= mostPrice, "price"})
}

type productChange struct {
	Name        *string `json:"name"`
	Description *string `json:"description"`
	Category    *string `json:"category"`
	Price       *int64  `json:"price"`
	Active      *bool   `json:"active"`
}

func (s *shop) changeProduct(w http.ResponseWriter, r *request) error {
	p, err := readJSON[productChange](w, r)
	if err != nil {
		return err
	}
	if err := holdProduct(*p.Name, *p.Description, *p.Category, *p.Price); err != nil {
		return err
	}
	ctx, cancel := within(r.Context())
	defer cancel()
	changed, err := first[product](ctx, s.db, `with p as (update products set name = $1, description = $2, category = $3, price = $4, active = $5 where id = $6
		returning id, sku, name, description, category, price, active) select p.*, s.count as stock from p join stock s on s.product_id = p.id`,
		*p.Name, *p.Description, *p.Category, *p.Price, *p.Active, r.number)
	if err != nil {
		return absent(err, errNotFound)
	}
	return writeJSON(w, http.StatusOK, changed)
}

func (s *shop) dropProduct(w http.ResponseWriter, r *request) error {
	ctx, cancel := within(r.Context())
	defer cancel()
	done, err := s.db.Exec(ctx, "update products set active = false where id = $1 and active", r.number)
	if err != nil {
		return err
	}
	return writeDone(w, done.RowsAffected())
}

type picture struct {
	SHA256 string `json:"sha256"`
	Type   string `json:"type"`
	Size   int64  `json:"size"`
}

// The type of a picture by its first bytes, or "" for what is none.
func pictureType(first []byte) string {
	switch {
	case bytes.HasPrefix(first, []byte("\x89PNG\r\n\x1a\n")):
		return "image/png"
	case bytes.HasPrefix(first, []byte("\xff\xd8\xff")):
		return "image/jpeg"
	case len(first) >= 12 && bytes.HasPrefix(first, []byte("RIFF")) && bytes.Equal(first[8:12], []byte("WEBP")):
		return "image/webp"
	}
	return ""
}

func (s *shop) putImage(w http.ResponseWriter, r *request) error {
	ctx, cancel := within(r.Context())
	defer cancel()
	var id int64
	if err := s.db.QueryRow(ctx, "select id from products where id = $1", r.number).Scan(&id); err != nil {
		return absent(err, errNotFound)
	}
	received, err := s.receive(http.MaxBytesReader(w, r.Body, mostPicture))
	if err != nil {
		return err
	}
	after, cancel := within(r.Context())
	defer cancel()
	_, err = s.db.Exec(after, `insert into images (product_id, sha256, type, size) values ($1, $2, $3, $4)
		on conflict (product_id) do update set sha256 = excluded.sha256, type = excluded.type, size = excluded.size`, r.number, received.SHA256, received.Type, received.Size)
	if err != nil {
		return err
	}
	return writeJSON(w, http.StatusOK, received)
}

// The body of a request into a file of its own, as it comes; the file takes its name once it is whole, and goes when it does not get that far.
func (s *shop) receive(body io.Reader) (picture, error) {
	path := filepath.Join(s.folder, rand.Text()+".part")
	file, err := os.OpenFile(path, os.O_CREATE|os.O_EXCL|os.O_WRONLY, 0o644)
	if err != nil {
		return picture{}, &failure{err}
	}
	defer os.Remove(path)
	defer file.Close()

	// What tells a picture may come in pieces: the first twelve bytes are waited for.
	start := make([]byte, 12)
	n, err := io.ReadFull(body, start)
	if err != nil && err != io.EOF && err != io.ErrUnexpectedEOF {
		return picture{}, err
	}
	made := picture{Type: pictureType(start[:n])}
	if made.Type == "" {
		return picture{}, refused(http.StatusUnsupportedMediaType, "not a picture")
	}
	hash := sha256.New()
	made.Size, err = io.Copy(io.MultiWriter(file, hash), io.MultiReader(bytes.NewReader(start[:n]), body))
	if err != nil {
		return picture{}, fileError(err)
	}
	if err := file.Close(); err != nil {
		return picture{}, &failure{err}
	}
	made.SHA256 = hex.EncodeToString(hash.Sum(nil))
	if err := os.Rename(path, filepath.Join(s.folder, made.SHA256)); err != nil {
		return picture{}, &failure{err}
	}
	return made, nil
}

// The error of a copy into a file or out of one: that of the file is a failure, another is its client's.
func fileError(err error) error {
	var wrong *os.PathError
	if errors.As(err, &wrong) {
		return &failure{err}
	}
	return err
}

func (s *shop) getImage(w http.ResponseWriter, r *request) error {
	ctx, cancel := within(r.Context())
	defer cancel()
	found, err := first[picture](ctx, s.db, `select i.sha256, i.type, i.size from images i join products p on p.id = i.product_id
		where p.id = $1 and p.active`, r.number)
	if err != nil {
		return absent(err, errNotFound)
	}
	tag := `"` + found.SHA256 + `"`
	w.Header().Set("Etag", tag)
	w.Header().Set("Cache-Control", "public, max-age=3600")
	if r.Header.Get("If-None-Match") == tag {
		w.WriteHeader(http.StatusNotModified)
		return nil
	}
	file, err := os.Open(filepath.Join(s.folder, found.SHA256))
	if err != nil {
		return &failure{err}
	}
	defer file.Close()
	w.Header().Set("Content-Type", found.Type)
	w.Header().Set("Content-Length", strconv.FormatInt(found.Size, 10))
	_, err = io.Copy(w, file)
	return fileError(err)
}

type count struct {
	Product int64 `json:"product"`
	Count   int64 `json:"count"`
}

func (s *shop) showStock(w http.ResponseWriter, r *request) error {
	ctx, cancel := within(r.Context())
	defer cancel()
	found := count{Product: r.number}
	err := s.db.QueryRow(ctx, "select s.count from stock s join products p on p.id = s.product_id where p.id = $1 and p.active", r.number).Scan(&found.Count)
	if err != nil {
		return absent(err, errNotFound)
	}
	return writeJSON(w, http.StatusOK, found)
}

type stockLine struct {
	Product int64  `json:"product"`
	Name    string `json:"name"`
	Count   int64  `json:"count"`
}

type stock struct {
	Stock []stockLine `json:"stock"`
}

func (s *shop) lowStock(w http.ResponseWriter, r *request) error {
	query := r.URL.Query()
	below, err := askedNumber(query, "below", 10, 0, mostStock)
	if err != nil {
		return err
	}
	page, err := askedPage(query)
	if err != nil {
		return err
	}
	ctx, cancel := within(r.Context())
	defer cancel()
	found, err := all[stockLine](ctx, s.db, `select p.id as product, p.name, s.count from stock s join products p on p.id = s.product_id
		where p.active and s.count < $1 order by s.count, p.id limit $2 offset $3`, below, page.size, page.start)
	if err != nil {
		return err
	}
	return writeJSON(w, http.StatusOK, stock{found})
}

type stockChange struct {
	Change *int64 `json:"change"`
}

func (s *shop) changeStock(w http.ResponseWriter, r *request) error {
	asked, err := readJSON[stockChange](w, r)
	if err != nil {
		return err
	}
	change := *asked.Change
	if err := hold(rule{change != 0 && change >= -mostStock && change <= mostStock, "change"}); err != nil {
		return err
	}
	ctx, cancel := within(r.Context())
	defer cancel()
	changed := count{Product: r.number}
	err = s.db.QueryRow(ctx, `update stock s set count = s.count + $1 from products p where p.id = $2 and p.active and s.product_id = p.id returning s.count`,
		change, r.number).Scan(&changed.Count)
	// The table holds no count below 0.
	if refusedWith(err, "23514") {
		return refused(http.StatusConflict, "too few")
	}
	if err != nil {
		return absent(err, errNotFound)
	}
	return writeJSON(w, http.StatusOK, changed)
}
