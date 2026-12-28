package main

import (
	"bytes"
	"context"
	"encoding/json/v2"
	"fmt"
	"io"
	"net/http"
	"net/url"
	"time"
)

// The service that takes payments (README.md, "The order and the payment").
type payments struct {
	client  *http.Client
	charges string
}

func newPayments(address *url.URL) payments {
	transport := http.DefaultTransport.(*http.Transport).Clone()
	// It is one host, and by default two connections to a host are kept.
	transport.MaxIdleConnsPerHost = transport.MaxIdleConns
	return payments{&http.Client{Transport: transport, Timeout: 3 * time.Second}, address.JoinPath("charges").String()}
}

type charge struct {
	Order  int64  `json:"order"`
	Amount int64  `json:"amount"`
	Card   string `json:"card"`
}

type charged struct {
	ID string `json:"id"`
}

// What the other service said of a charge.
type chargeEnd int

const (
	// Whether the card was charged is not known.
	unknown chargeEnd = iota
	paid
	cardRefused
)

// Asks for a charge once for each attempt, and gives its id where it was made.
func (p payments) charge(ctx context.Context, asked charge, attempt int64) (string, chargeEnd) {
	body, err := json.Marshal(asked)
	if err != nil {
		return "", unknown
	}
	r, err := http.NewRequestWithContext(ctx, http.MethodPost, p.charges, bytes.NewReader(body))
	if err != nil {
		return "", unknown
	}
	r.Header.Set("Content-Type", "application/json")
	r.Header.Set("Idempotency-Key", fmt.Sprintf("order-%d-%d", asked.Order, attempt))
	answer, err := p.client.Do(r)
	if err != nil {
		return "", unknown
	}
	defer answer.Body.Close()
	said, err := io.ReadAll(io.LimitReader(answer.Body, bodyLimit))
	switch {
	case err != nil:
		return "", unknown
	case answer.StatusCode == http.StatusPaymentRequired:
		return "", cardRefused
	case answer.StatusCode != http.StatusOK:
		return "", unknown
	}
	var made charged
	if json.Unmarshal(said, &made) != nil || made.ID == "" {
		return "", unknown
	}
	return made.ID, paid
}
