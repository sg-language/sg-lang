package main

import (
	"context"
	"crypto/rand"
	"crypto/subtle"
	"encoding/base64"
	"fmt"
	"strings"

	"golang.org/x/crypto/argon2"
)

// Argon2id with 19 MB, 2 passes and one lane, what OWASP asks for at least.
const (
	memoryUsed = 19456
	passes     = 2
	lanes      = 1
)

// The passwords worked on: two at a time, since each takes 19 MB.
type passwords struct {
	turns chan struct{}
	// The hash of a password nobody has, worked on for an address that has no account.
	nobody string
}

func newPasswords() *passwords {
	return &passwords{turns: make(chan struct{}, 2), nobody: hashOf(rand.Text())}
}

func (p *passwords) turn(ctx context.Context) error {
	select {
	case p.turns <- struct{}{}:
		return nil
	case <-ctx.Done():
		return ctx.Err()
	}
}

func (p *passwords) hashed(ctx context.Context, password string) (string, error) {
	if err := p.turn(ctx); err != nil {
		return "", err
	}
	defer func() { <-p.turns }()
	return hashOf(password), nil
}

// Whether `kept` is a hash of `password`, compared in constant time.
func (p *passwords) verified(ctx context.Context, kept, password string) (bool, error) {
	if err := p.turn(ctx); err != nil {
		return false, err
	}
	defer func() { <-p.turns }()
	// ["", "argon2id", "v=19", "m=19456,t=2,p=1", SALT, HASH]
	parts := strings.Split(kept, "$")
	if len(parts) != 6 || parts[1] != "argon2id" || parts[2] != fmt.Sprintf("v=%d", argon2.Version) {
		return false, nil
	}
	var memory, time uint32
	var threads uint8
	if _, err := fmt.Sscanf(parts[3], "m=%d,t=%d,p=%d", &memory, &time, &threads); err != nil {
		return false, nil
	}
	salt, wrongSalt := base64.RawStdEncoding.DecodeString(parts[4])
	hash, wrongHash := base64.RawStdEncoding.DecodeString(parts[5])
	if wrongSalt != nil || wrongHash != nil {
		return false, nil
	}
	made := argon2.IDKey([]byte(password), salt, time, memory, threads, uint32(len(hash)))
	return subtle.ConstantTimeCompare(made, hash) == 1, nil
}

// `$argon2id$v=19$m=19456,t=2,p=1$SALT$HASH`, its salt new.
func hashOf(password string) string {
	salt := make([]byte, 16)
	rand.Read(salt)
	hash := argon2.IDKey([]byte(password), salt, passes, memoryUsed, lanes, 32)
	return fmt.Sprintf("$argon2id$v=%d$m=%d,t=%d,p=%d$%s$%s", argon2.Version, memoryUsed, passes, lanes,
		base64.RawStdEncoding.EncodeToString(salt), base64.RawStdEncoding.EncodeToString(hash))
}
