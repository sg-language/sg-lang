// `crypto` in Go, on its own packages and `x/crypto` for ChaCha20-Poly1305 (choices 4042 to 4046, 4333).
// See ../sg/crypto.sg for what it prints.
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
	"crypto/sha512"
	"crypto/x509"
	"encoding/binary"
	"encoding/pem"
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"strconv"
	"strings"

	"golang.org/x/crypto/chacha20poly1305"
)

const usage = "usage: crypto aead aes128|aes256|chacha20 SIZE MEGABYTES | agree x25519|p256|p384 COUNT | " +
	"sign|verify ed25519|p256|p384|pss|pkcs1 SIZE COUNT KEY | keys COUNT KEY... | chain COUNT ROOTS LIST"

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

func message(number, size int) []byte {
	text := bytes.Repeat([]byte{7}, size)
	binary.BigEndian.PutUint64(text, uint64(number))
	return text
}

var pss = &rsa.PSSOptions{SaltLength: rsa.PSSSaltLengthEqualsHash, Hash: crypto.SHA256}

// One way to sign, and to check what was signed so.
type way struct {
	sign   func(key crypto.Signer, text []byte) []byte
	verify func(key crypto.PublicKey, text, signature []byte) bool
}

var ways = map[string]way{
	"ed25519": {
		func(key crypto.Signer, text []byte) []byte { return ed25519.Sign(key.(ed25519.PrivateKey), text) },
		func(key crypto.PublicKey, text, signature []byte) bool {
			return ed25519.Verify(key.(ed25519.PublicKey), text, signature)
		},
	},
	"p256": {
		func(key crypto.Signer, text []byte) []byte {
			hash := sha256.Sum256(text)
			return must(ecdsa.SignASN1(rand.Reader, key.(*ecdsa.PrivateKey), hash[:]))
		},
		func(key crypto.PublicKey, text, signature []byte) bool {
			hash := sha256.Sum256(text)
			return ecdsa.VerifyASN1(key.(*ecdsa.PublicKey), hash[:], signature)
		},
	},
	"p384": {
		func(key crypto.Signer, text []byte) []byte {
			hash := sha512.Sum384(text)
			return must(ecdsa.SignASN1(rand.Reader, key.(*ecdsa.PrivateKey), hash[:]))
		},
		func(key crypto.PublicKey, text, signature []byte) bool {
			hash := sha512.Sum384(text)
			return ecdsa.VerifyASN1(key.(*ecdsa.PublicKey), hash[:], signature)
		},
	},
	"pss": {
		func(key crypto.Signer, text []byte) []byte {
			hash := sha256.Sum256(text)
			return must(rsa.SignPSS(rand.Reader, key.(*rsa.PrivateKey), crypto.SHA256, hash[:], pss))
		},
		func(key crypto.PublicKey, text, signature []byte) bool {
			hash := sha256.Sum256(text)
			return rsa.VerifyPSS(key.(*rsa.PublicKey), crypto.SHA256, hash[:], signature, pss) == nil
		},
	},
	"pkcs1": {
		func(key crypto.Signer, text []byte) []byte {
			hash := sha256.Sum256(text)
			return must(rsa.SignPKCS1v15(nil, key.(*rsa.PrivateKey), crypto.SHA256, hash[:]))
		},
		func(key crypto.PublicKey, text, signature []byte) bool {
			hash := sha256.Sum256(text)
			return rsa.VerifyPKCS1v15(key.(*rsa.PublicKey), crypto.SHA256, hash[:], signature) == nil
		},
	},
}

func sign(key crypto.Signer, way way, size, count int) {
	text := message(0, size)
	var last []byte
	for i := range count {
		binary.BigEndian.PutUint64(text, uint64(i))
		last = way.sign(key, text)
	}
	fmt.Printf("signatures %d\nthe last one good %t\n", count, count == 0 || way.verify(key.Public(), text, last))
}

func verify(key crypto.Signer, way way, size, count int) {
	open := key.Public()
	var messages, signatures [64][]byte
	for i := range signatures {
		messages[i] = message(i, size)
		signatures[i] = way.sign(key, messages[i])
	}
	held := 0
	for i := range count {
		if way.verify(open, messages[i%64], signatures[i%64]) {
			held++
		}
	}
	fmt.Printf("signatures %d\ngood %d\nof another message %t\n", count, held, way.verify(open, message(64, size), signatures[0]))
}

func textOf(path string) []byte {
	return must(os.ReadFile(path))
}

func keyOf(text []byte) (crypto.Signer, error) {
	block, _ := pem.Decode(text)
	if block == nil {
		return nil, errors.New("no PEM in it")
	}
	if block.Type == "RSA PRIVATE KEY" {
		return x509.ParsePKCS1PrivateKey(block.Bytes)
	}
	key, err := x509.ParsePKCS8PrivateKey(block.Bytes)
	if err != nil {
		return nil, err
	}
	return key.(crypto.Signer), nil
}

func keys(texts [][]byte, count int) {
	total, sum := 0, 0
	for i := range count {
		open := must(x509.MarshalPKIXPublicKey(must(keyOf(texts[i%len(texts)])).Public()))
		total += len(open)
		sum += int(open[len(open)/2]) + int(open[len(open)-1])
	}
	fmt.Printf("keys %d\nbytes %d\nsum %d\n", count, total, sum)
}

// A chain as a server sends it, the certificate of its own first, and the name the client asked for.
type asked struct {
	name  string
	chain [][]byte
}

// What `crypto/tls` does with the certificates of a server: read, then held to the name, the time and the roots.
func trusted(roots *x509.CertPool, asked asked) bool {
	var own *x509.Certificate
	between := x509.NewCertPool()
	for i, der := range asked.chain {
		certificate, err := x509.ParseCertificate(der)
		if err != nil {
			return false
		}
		if i == 0 {
			own = certificate
		} else {
			between.AddCert(certificate)
		}
	}
	_, err := own.Verify(x509.VerifyOptions{Roots: roots, Intermediates: between, DNSName: asked.name})
	return err == nil
}

func chains(rootsPath, listPath string, count int) {
	roots := x509.NewCertPool()
	if !roots.AppendCertsFromPEM(textOf(rootsPath)) {
		fail(1, "crypto:", rootsPath+": no certificate in it")
	}
	var all []asked
	for line := range strings.Lines(string(textOf(listPath))) {
		name, file, found := strings.Cut(strings.TrimSpace(line), " ")
		if !found {
			continue
		}
		var chain [][]byte
		for rest := textOf(filepath.Join(filepath.Dir(listPath), file)); ; {
			var block *pem.Block
			if block, rest = pem.Decode(rest); block == nil {
				break
			}
			chain = append(chain, block.Bytes)
		}
		all = append(all, asked{name, chain})
	}
	good := 0
	if len(all) > 0 {
		for i := range count {
			if trusted(roots, all[i%len(all)]) {
				good++
			}
		}
	}
	fmt.Printf("chains %d\ngood %d\n", count, good)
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
	case len(args) == 3 && args[0] == "agree" && args[1] == "p384":
		agree(ecdh.P384(), number(args[2]))
	case len(args) >= 3 && args[0] == "keys":
		count := number(args[1])
		var texts [][]byte
		for _, path := range args[2:] {
			texts = append(texts, textOf(path))
		}
		keys(texts, count)
	case len(args) == 4 && args[0] == "chain":
		chains(args[2], args[3], number(args[1]))
	case len(args) == 5 && (args[0] == "sign" || args[0] == "verify"):
		way, found := ways[args[1]]
		size, count := number(args[2]), number(args[3])
		if !found || size < 8 || size > 1048576 {
			fail(2, usage)
		}
		key := must(keyOf(textOf(args[4])))
		if args[0] == "sign" {
			sign(key, way, size, count)
		} else {
			verify(key, way, size, count)
		}
	default:
		fail(2, usage)
	}
}
