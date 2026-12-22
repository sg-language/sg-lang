// `crypto` in Go, on its own packages of `crypto` and `x/crypto` (choices 4042 to 4046). See
// ../sg/crypto.sg for what it prints.
package main

import (
	"bytes"
	"crypto"
	"crypto/aes"
	"crypto/cipher"
	"crypto/ecdh"
	"crypto/ecdsa"
	"crypto/ed25519"
	"crypto/rand"
	"crypto/rsa"
	"crypto/sha256"
	"crypto/x509"
	"encoding/binary"
	"encoding/pem"
	"errors"
	"fmt"
	"os"
	"strconv"

	"golang.org/x/crypto/chacha20poly1305"
)

const usage = "usage: crypto aead aes128|aes256|chacha20 SIZE MEGABYTES | agree x25519|p256 COUNT | sign ed25519|p256|rsa COUNT KEY | verify ed25519|p256|rsa COUNT KEY"

func fail(code int, args ...any) {
	fmt.Fprintln(os.Stderr, args...)
	os.Exit(code)
}

func must[T any](value T, err error) T {
	if err != nil {
		fail(1, "crypto:", err)
	}
	return value
}

func number(text string) int {
	n, err := strconv.Atoi(text)
	if err != nil || n < 0 {
		fail(2, usage)
	}
	return n
}

func aead(key cipher.AEAD, size, megabytes int) {
	plain := make([]byte, size)
	for i := range plain {
		plain[i] = byte(i*31 + 7)
	}
	sealed := make([]byte, 0, size+16)
	opened := make([]byte, 0, size)
	nonce := make([]byte, 12)
	pieces := megabytes * 1048576 / size
	tags, sum := 0, 0
	for i := range pieces {
		binary.BigEndian.PutUint64(nonce[4:], uint64(i))
		sealed = key.Seal(sealed[:0], nonce, plain, nil)
		opened = must(key.Open(opened[:0], nonce, sealed, nil))
		tags += int(sealed[size+15])
		sum += int(opened[i%size])
	}
	fmt.Printf("pieces %d\ntags %d\nsum %d\n", pieces, tags, sum)
}

func agree(curve ecdh.Curve, count int) {
	same := 0
	for range count {
		mine := must(curve.GenerateKey(rand.Reader))
		theirs := must(curve.GenerateKey(rand.Reader))
		// The values as they are sent, each read by the other side.
		myValue := must(curve.NewPublicKey(mine.PublicKey().Bytes()))
		theirValue := must(curve.NewPublicKey(theirs.PublicKey().Bytes()))
		if bytes.Equal(must(mine.ECDH(theirValue)), must(theirs.ECDH(myValue))) {
			same++
		}
	}
	fmt.Printf("secrets %d\nthe same %d\n", count, same)
}

func message(number int) []byte {
	text := bytes.Repeat([]byte{7}, 64)
	binary.BigEndian.PutUint64(text, uint64(number))
	return text
}

var pss = &rsa.PSSOptions{SaltLength: rsa.PSSSaltLengthEqualsHash, Hash: crypto.SHA256}

func signed(key crypto.Signer, text []byte) []byte {
	switch key := key.(type) {
	case ed25519.PrivateKey:
		return ed25519.Sign(key, text)
	case *ecdsa.PrivateKey:
		hash := sha256.Sum256(text)
		return must(ecdsa.SignASN1(rand.Reader, key, hash[:]))
	default:
		hash := sha256.Sum256(text)
		return must(key.Sign(rand.Reader, hash[:], pss))
	}
}

func good(key crypto.PublicKey, text, signature []byte) bool {
	switch key := key.(type) {
	case ed25519.PublicKey:
		return ed25519.Verify(key, text, signature)
	case *ecdsa.PublicKey:
		hash := sha256.Sum256(text)
		return ecdsa.VerifyASN1(key, hash[:], signature)
	case *rsa.PublicKey:
		hash := sha256.Sum256(text)
		return rsa.VerifyPSS(key, crypto.SHA256, hash[:], signature, pss) == nil
	}
	return false
}

func sign(key crypto.Signer, count int) {
	var last []byte
	for i := range count {
		last = signed(key, message(i))
	}
	fmt.Printf("signatures %d\nthe last one good %t\n", count, count == 0 || good(key.Public(), message(count-1), last))
}

func verify(key crypto.Signer, count int) {
	open := key.Public()
	var signatures [64][]byte
	for i := range signatures {
		signatures[i] = signed(key, message(i))
	}
	held := 0
	for i := range count {
		if good(open, message(i%64), signatures[i%64]) {
			held++
		}
	}
	fmt.Printf("signatures %d\ngood %d\nof another message %t\n", count, held, good(open, message(64), signatures[0]))
}

func readKey(path string) (crypto.Signer, error) {
	text, err := os.ReadFile(path)
	if err != nil {
		return nil, err
	}
	block, _ := pem.Decode(text)
	if block == nil {
		return nil, errors.New("no PEM in it")
	}
	key, err := x509.ParsePKCS8PrivateKey(block.Bytes)
	if err != nil {
		return nil, err
	}
	return key.(crypto.Signer), nil
}

func main() {
	args := os.Args[1:]
	switch {
	case len(args) == 4 && args[0] == "aead":
		size, megabytes := number(args[2]), number(args[3])
		if size == 0 || size > 1048576 {
			fail(2, usage)
		}
		secret := bytes.Repeat([]byte{1}, 32)
		switch args[1] {
		case "aes128":
			aead(must(cipher.NewGCM(must(aes.NewCipher(secret[:16])))), size, megabytes)
		case "aes256":
			aead(must(cipher.NewGCM(must(aes.NewCipher(secret)))), size, megabytes)
		case "chacha20":
			aead(must(chacha20poly1305.New(secret)), size, megabytes)
		default:
			fail(2, usage)
		}
	case len(args) == 3 && args[0] == "agree" && args[1] == "x25519":
		agree(ecdh.X25519(), number(args[2]))
	case len(args) == 3 && args[0] == "agree" && args[1] == "p256":
		agree(ecdh.P256(), number(args[2]))
	case len(args) == 4 && (args[0] == "sign" || args[0] == "verify") && (args[1] == "ed25519" || args[1] == "p256" || args[1] == "rsa"):
		count := number(args[2])
		key, err := readKey(args[3])
		if err != nil {
			fail(1, "crypto:", err)
		}
		if args[0] == "sign" {
			sign(key, count)
		} else {
			verify(key, count)
		}
	default:
		fail(2, usage)
	}
}
