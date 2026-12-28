package main

import (
	"encoding/json/v2"
	"io"
	"net/http"
	"net/url"
	"reflect"
	"strconv"
	"strings"
	"unicode/utf8"
)

// An answer of the page that is no success.
type refusal struct {
	status int
	body   any
}

func (r *refusal) Error() string {
	return http.StatusText(r.status)
}

// An error that is not the database's: a file that cannot be written.
type failure struct {
	error
}

func (f *failure) Unwrap() error {
	return f.error
}

type complaint struct {
	Error string `json:"error"`
}

type fieldComplaint struct {
	Error string `json:"error"`
	Field string `json:"field"`
}

func refused(status int, why string) error {
	return &refusal{status, complaint{why}}
}

func invalid(field string) error {
	return &refusal{http.StatusUnprocessableEntity, fieldComplaint{"invalid", field}}
}

var (
	errNotFound   = refused(http.StatusNotFound, "not found")
	errSignIn     = refused(http.StatusUnauthorized, "sign in")
	errNotAllowed = refused(http.StatusForbidden, "not allowed")
	errNotJSON    = refused(http.StatusBadRequest, "not the JSON asked for")
)

func writeJSON(w http.ResponseWriter, status int, value any) error {
	body, err := json.Marshal(value)
	if err != nil {
		return &failure{err}
	}
	w.Header().Set("Content-Type", "application/json")
	w.Header().Set("Content-Length", strconv.Itoa(len(body)))
	w.WriteHeader(status)
	w.Write(body)
	return nil
}

func writeText(w http.ResponseWriter, kind, text string) error {
	w.Header().Set("Content-Type", kind)
	w.Header().Set("Content-Length", strconv.Itoa(len(text)))
	io.WriteString(w, text)
	return nil
}

func writeNothing(w http.ResponseWriter) error {
	w.WriteHeader(http.StatusNoContent)
	return nil
}

// 204 when a command found its row.
func writeDone(w http.ResponseWriter, rows int64) error {
	if rows == 0 {
		return errNotFound
	}
	return writeNothing(w)
}

const bodyLimit = 64 * 1024

// The body of a request as a T, whose members are pointers: one that is not there, or null, stays nil and is refused.
func readJSON[T any](w http.ResponseWriter, r *request) (T, error) {
	var asked T
	kind, _, _ := strings.Cut(r.Header.Get("Content-Type"), ";")
	if !strings.EqualFold(strings.TrimSpace(kind), "application/json") {
		return asked, refused(http.StatusUnsupportedMediaType, "not JSON")
	}
	body, err := io.ReadAll(http.MaxBytesReader(w, r.Body, bodyLimit))
	if err != nil {
		return asked, err
	}
	if json.Unmarshal(body, &asked) != nil {
		return asked, errNotJSON
	}
	members := reflect.ValueOf(asked)
	for i := range members.NumField() {
		if members.Field(i).IsNil() {
			return asked, errNotJSON
		}
	}
	return asked, nil
}

// One rule of a field, of a body or of a query, and the name of that field.
type rule struct {
	fits  bool
	field string
}

// Refuses the first field that is not what the page says.
func hold(rules ...rule) error {
	for _, rule := range rules {
		if !rule.fits {
			return invalid(rule.field)
		}
	}
	return nil
}

// One line of `least` to `most` bytes.
func isText(value string, least, most int) bool {
	if len(value) < least || len(value) > most || !utf8.ValidString(value) {
		return false
	}
	return !strings.ContainsFunc(value, func(c rune) bool {
		return c < 0x20 || c >= 0x7F && c <= 0x9F || c == 0x2028 || c == 0x2029
	})
}

func isEmail(value string) bool {
	name, host, _ := strings.Cut(value, "@")
	return isText(value, 3, 254) && !strings.Contains(value, " ") && name != "" && host != "" && !strings.Contains(host, "@")
}

func isPassword(value string) bool {
	return isText(value, 10, 200)
}

// An `idempotency-key` or a card: 1 to 64 of `A-Z a-z 0-9 _ -`.
func isKey(value string) bool {
	if len(value) < 1 || len(value) > 64 {
		return false
	}
	for _, c := range []byte(value) {
		if !(c >= 'a' && c <= 'z' || c >= 'A' && c <= 'Z' || c >= '0' && c <= '9' || c == '_' || c == '-') {
			return false
		}
	}
	return true
}

// An address of mail as it is kept: `A` to `Z` alone in small letters.
func small(text string) string {
	return strings.Map(func(c rune) rune {
		if c >= 'A' && c <= 'Z' {
			return c + 'a' - 'A'
		}
		return c
	}, text)
}

// A number of a query, `otherwise` when it is not given or empty.
func askedNumber(query url.Values, name string, otherwise, least, most int64) (int64, error) {
	text := query.Get(name)
	if text == "" {
		return otherwise, nil
	}
	if strings.ContainsFunc(text, func(c rune) bool { return c < '0' || c > '9' }) {
		return 0, invalid(name)
	}
	value, err := strconv.ParseInt(text, 10, 64)
	if err != nil || value < least || value > most {
		return 0, invalid(name)
	}
	return value, nil
}

// A page of a list: the rows before it, and those on it.
type page struct {
	start, size int64
}

func askedPage(query url.Values) (page, error) {
	number, err := askedNumber(query, "page", 0, 0, 1_000_000)
	if err != nil {
		return page{}, err
	}
	size, err := askedNumber(query, "size", 20, 1, 100)
	return page{number * size, size}, err
}
