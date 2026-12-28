package main

import (
	"encoding/hex"
	"fmt"
	"net/url"
	"strconv"
	"time"
)

// What the program is told by its environment (README.md, "The settings").
type settings struct {
	port, connections int
	database, folder  string
	payments          *url.URL
	certificate, key  string
	secret            []byte
	// The file of the log, or "" for the standard error.
	log   string
	drain time.Duration
	// Whether a request may ask for a panic.
	trial bool
}

func settingsOf(environment func(name string) string) (settings, error) {
	var wrong error
	fail := func(name, why string) {
		if wrong == nil {
			wrong = fmt.Errorf("%s is %s", name, why)
		}
	}
	given := func(name string) string {
		value := environment(name)
		if value == "" {
			fail(name, "not set")
		}
		return value
	}
	number := func(name string, otherwise, least, most int) int {
		text := environment(name)
		if text == "" && otherwise >= 0 {
			return otherwise
		}
		value, err := strconv.Atoi(text)
		if err != nil || value < least || value > most {
			fail(name, fmt.Sprintf("not a number from %d to %d", least, most))
		}
		return value
	}

	found := settings{
		port:        number("SHOP_PORT", -1, 1, 65535),
		database:    given("SHOP_DATABASE"),
		connections: number("SHOP_CONNECTIONS", 20, 1, 10000),
		folder:      given("SHOP_FOLDER"),
		certificate: given("SHOP_CERTIFICATE"),
		key:         given("SHOP_KEY"),
		log:         environment("SHOP_LOG"),
		drain:       time.Duration(number("SHOP_DRAIN", 0, 0, 600000)) * time.Millisecond,
		trial:       environment("SHOP_TRIAL") == "1",
	}
	payments := environment("SHOP_PAYMENTS")
	if payments == "" {
		payments = "http://127.0.0.1:9000"
	}
	var err error
	if found.payments, err = url.Parse(payments); err != nil || found.payments.Host == "" {
		fail("SHOP_PAYMENTS", "not an address")
	}
	if found.secret, err = hex.DecodeString(given("SHOP_SECRET")); err != nil || len(found.secret) != 32 {
		fail("SHOP_SECRET", "not 64 digits of hex")
	}
	return found, wrong
}
