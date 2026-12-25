// `identity` in Go, on `golang-jwt` (choice 4335). See ../sg/identity.sg for what it does and prints.
package main

import (
	"bufio"
	"bytes"
	"encoding/json"
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"time"

	"github.com/golang-jwt/jwt/v5"
)

const issuer = "https://accounts.example.com"
const audience = "https://api.example.com"

type account struct {
	ID    string   `json:"id"`
	Name  string   `json:"name"`
	Email string   `json:"email"`
	Roles []string `json:"roles"`
	Scope string   `json:"scope"`
}

type claims struct {
	jwt.RegisteredClaims
	Name  string   `json:"name"`
	Email string   `json:"email"`
	Roles []string `json:"roles"`
	Scope string   `json:"scope"`
}

type key struct {
	id     string
	way    jwt.SigningMethod
	secret any
	open   any
}

var errUnknownKey = errors.New("a key nobody holds")

func fail(code int, args ...any) {
	fmt.Fprintln(os.Stderr, args...)
	os.Exit(code)
}

func must[T any](value T, err error) T {
	if err != nil {
		fail(1, "identity:", err)
	}
	return value
}

func keysOf(path string) (keys []key) {
	folder := filepath.Dir(path)
	for line := range strings.Lines(string(must(os.ReadFile(path)))) {
		words := strings.Fields(line)
		if len(words) != 4 {
			fail(1, "identity:", path+": a line is a name, ES256 or RS256, and two files")
		}
		secret, open := must(os.ReadFile(filepath.Join(folder, words[2]))), must(os.ReadFile(filepath.Join(folder, words[3])))
		switch words[1] {
		case "ES256":
			keys = append(keys, key{words[0], jwt.SigningMethodES256, must(jwt.ParseECPrivateKeyFromPEM(secret)), must(jwt.ParseECPublicKeyFromPEM(open))})
		case "RS256":
			keys = append(keys, key{words[0], jwt.SigningMethodRS256, must(jwt.ParseRSAPrivateKeyFromPEM(secret)), must(jwt.ParseRSAPublicKeyFromPEM(open))})
		default:
			fail(1, "identity:", path+": a line is a name, ES256 or RS256, and two files")
		}
	}
	return keys
}

func issue(key *key, id string, claims *claims) string {
	token := jwt.NewWithClaims(key.way, claims)
	token.Header["kid"] = id
	return must(token.SignedString(key.secret))
}

func claimsOf(account *account, over, elsewhere bool) *claims {
	now := time.Now()
	from, until, whom := now, now.Add(time.Hour), audience
	if over {
		from, until = now.Add(-2*time.Hour), now.Add(-time.Hour)
	}
	if elsewhere {
		whom = "https://shop.example.com"
	}
	return &claims{jwt.RegisteredClaims{Issuer: issuer, Audience: jwt.ClaimStrings{whom}, Subject: account.ID,
		IssuedAt: jwt.NewNumericDate(from), ExpiresAt: jwt.NewNumericDate(until)}, account.Name, account.Email, account.Roles, account.Scope}
}

func number(text string) int {
	n, err := strconv.Atoi(text)
	if err != nil || n < 0 {
		fail(2, "usage: identity KEYS ACCOUNTS COUNT CHECKS EVERY")
	}
	return n
}

func main() {
	args := os.Args[1:]
	if len(args) != 5 {
		fail(2, "usage: identity KEYS ACCOUNTS COUNT CHECKS EVERY")
	}
	count, checks, every := number(args[2]), number(args[3]), number(args[4])
	// One audience is a text in the claims, as the others write it, and not a list of one.
	jwt.MarshalSingleStringAsArray = false
	keys := keysOf(args[0])
	var accounts []account
	for lines := bufio.NewScanner(bytes.NewReader(must(os.ReadFile(args[1])))); lines.Scan(); {
		var one account
		if err := json.Unmarshal(lines.Bytes(), &one); err != nil {
			fail(1, "identity:", err)
		}
		accounts = append(accounts, one)
	}
	if len(keys) == 0 || len(accounts) == 0 {
		fail(1, "identity: no key or no account")
	}
	parser := jwt.NewParser(jwt.WithValidMethods([]string{"ES256", "RS256"}), jwt.WithAudience(audience), jwt.WithIssuer(issuer), jwt.WithExpirationRequired())
	held := func(token *jwt.Token) (any, error) {
		for i := range keys {
			if keys[i].id == token.Header["kid"] {
				if keys[i].way != token.Method {
					return nil, jwt.ErrTokenSignatureInvalid
				}
				return keys[i].open, nil
			}
		}
		return nil, errUnknownKey
	}
	total, good, writing, signatures, over, unknown, elsewhere := 0, 0, 0, 0, 0, 0, 0
	for i := range count {
		// 0 for a good one, else 1 to 4.
		fault := 0
		if every > 0 && i%every == every-1 {
			fault = i/every%4 + 1
		}
		key := &keys[i%len(keys)]
		id := key.id
		if fault == 3 {
			id = "2020-01"
		}
		token := issue(key, id, claimsOf(&accounts[i%len(accounts)], fault == 2, fault == 4))
		if fault == 1 {
			at := strings.LastIndexByte(token, '.') + 1
			other := "A"
			if token[at] == 'A' {
				other = "B"
			}
			token = token[:at] + other + token[at+1:]
		}
		total += len(token)
		for range checks {
			var found claims
			_, err := parser.ParseWithClaims(token, &found, held)
			switch {
			case err == nil:
				good++
				for word := range strings.SplitSeq(found.Scope, " ") {
					if word == "orders:write" {
						writing++
						break
					}
				}
			case errors.Is(err, errUnknownKey):
				unknown++
			case errors.Is(err, jwt.ErrTokenSignatureInvalid):
				signatures++
			case errors.Is(err, jwt.ErrTokenExpired):
				over++
			case errors.Is(err, jwt.ErrTokenInvalidAudience), errors.Is(err, jwt.ErrTokenInvalidIssuer):
				elsewhere++
			default:
				fail(1, "identity:", err)
			}
		}
	}
	fmt.Printf("tokens %d\nbytes %d\ngood %d\nthat may write %d\n", count, total, good, writing)
	fmt.Printf("refused: signature %d, over %d, key %d, not for us %d\n", signatures, over, unknown, elsewhere)
}
