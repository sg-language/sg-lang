---
title: Signatures and key exchange
description: PrivateKey, PublicKey and Signature, a message signed by one key and checked by another, and X25519 and P256, a secret two sides come to over the open network.
sidebar_position: 11.7
---

# Signatures and key exchange

A `PrivateKey` signs a message, and anyone with its `PublicKey` checks that the message is the one it signed
and that no one else signed it: a certificate of TLS, a token of JWT, a file a program downloads. `X25519`,
`P256` and `P384` are the other half of a connection's security: two sides that have never met each send a public value,
and both come to the same secret, which no one who saw the two values can make. They are in `std.crypto`,
inside the module `std`, beside the [keys that seal messages](crypto.md); a certificate is read and its chain
checked on [its own page](certificates.md).

| Signature | What it does |
|---|---|
| `PrivateKey PrivateKey.ed25519(read byte[32] seed)` | A key of Ed25519, from its seed of 32 secret bytes |
| `Result<PrivateKey, CryptoError> PrivateKey.ecdsaP256(read byte[32] secret)` | A key of ECDSA over P-256, from its secret number, big-endian; `Invalid` when it is zero or not below the order of the curve |
| `Result<PrivateKey, CryptoError> PrivateKey.ecdsaP384(read byte[48] secret)` | The same over P-384, from 48 bytes |
| `PublicKey key.publicKey()` | The public key of a private key |
| `Result<List<byte>, CryptoError> key.sign(Signature algorithm, read byte[] message)` | The signature of `message`; `Invalid` when the key does not sign by `algorithm` |
| `bool key.signs(Signature algorithm)` | Whether `algorithm` is one of the key's kind |
| `Result<PublicKey, CryptoError> PublicKey.ed25519(read byte[32] key)` | A public key of Ed25519, from its 32 bytes; `Invalid` when they are not a point of the curve |
| `Result<PublicKey, CryptoError> PublicKey.ecdsaP256(read byte[65] point)` | A public key of ECDSA over P-256, from its point uncompressed (`0x04`, then x and y); `Invalid` when it is not a point of the curve |
| `Result<PublicKey, CryptoError> PublicKey.ecdsaP384(read byte[97] point)` | The same over P-384, x and y of 48 bytes each |
| `Result<void, CryptoError> key.verify(Signature algorithm, read byte[] message, read byte[] signature)` | `Ok` when `signature` is one the private key made over `message` by `algorithm`, else `Invalid` |
| `Result<PrivateKey, CryptoError> PrivateKey.fromPem(read string pem)` | The private key of the first block of PEM that holds one: `PRIVATE KEY` (PKCS #8), `EC PRIVATE KEY` (SEC 1) or `RSA PRIVATE KEY` (PKCS #1); `Key`, with what is wrong, when there is none, two, or one SG does not read |
| `Result<PublicKey, CryptoError> PublicKey.fromPem(read string pem)` | The public key of the first `PUBLIC KEY` (SPKI) or `RSA PUBLIC KEY` (PKCS #1) block |
| `Result<PrivateKey, CryptoError> PrivateKey.fromDer(read byte[] der)`, `PublicKey.fromDer(read byte[] der)` | The same key from its DER, without the lines of PEM |
| `string key.toPem()`, `List<byte> key.toDer()` | A private key as PKCS #8 and a public key as SPKI, in PEM or in DER, as OpenSSL writes them |
| `X25519 X25519(read byte[32] secret)` | A secret of a key exchange over Curve25519 |
| `Result<P256, CryptoError> P256(read byte[32] secret)` | A secret of a key exchange over P-256; `Invalid` when it is zero or not below the order of the curve |
| `Result<P384, CryptoError> P384(read byte[48] secret)` | The same over P-384, whose secret both sides share is 48 bytes |
| `byte[32] x.publicValue()`, `byte[65] p.publicValue()`, `byte[97] q.publicValue()` | The public value sent to the other side |
| `Result<void, CryptoError> x.agree(read byte[32] theirs, ref byte[32] agreed)` | The secret both sides share, from the other side's public value (65 bytes for `P256`, 97 for `P384`, which gives 48 bytes); it ends the secret. `Invalid`, and zeros, when the value is not one |

`Signature` is an `open` enum of the algorithms: `Ed25519`, `EcdsaP256Sha256`, `EcdsaP384Sha384`,
`EcdsaP256Sha384`, `EcdsaP384Sha256`, `RsaPkcs1Sha256`, `RsaPkcs1Sha384`, `RsaPkcs1Sha512`, `RsaPssSha256`, `RsaPssSha384` and `RsaPssSha512`. More
may come, so a `match` on it ends in `_`.

## Signing and checking

```sg
Result<void, CryptoError> main() {
    // A key of Ed25519 from 32 random bytes, which the program then wipes.
    var seed = byte[32]
    SecureRandom.fill(ref seed)
    var signer = PrivateKey.ed25519(seed)
    Memory.zeroSecurely(ref seed)

    var message = "pay 10 to Ada".asBytes()
    List<byte> signature = try signer.sign(Signature.Ed25519, message)
    print(signature.length())

    // Whoever has the public key checks the signature.
    var checker = signer.publicKey()
    try checker.verify(Signature.Ed25519, message, signature)
    print("signed by the key")

    // One byte of the message changed: the signature does not hold.
    var other = "pay 90 to Ada".asBytes()
    match checker.verify(Signature.Ed25519, other, signature) {
        Ok() => print("signed")
        Error(error) => print(error)
    }

    // A private key is never written.
    print(signer)
    return Ok()
}
```

It prints:

```text
64
signed by the key
Invalid
***
```

`Invalid` says that a signature does not hold and nothing else: not whether the message, the signature or the
key was the wrong one.

## The algorithms

- **Ed25519** (RFC 8032) signs the message itself, the same way each time, in 64 bytes. It is the one to choose
  where a program decides.
- **ECDSA over P-256 with SHA-256** (FIPS 186-5), `EcdsaP256Sha256`, is what most certificates of TLS hold and
  what JWT calls `ES256`. Its signature is DER, as TLS and a certificate write it: a SEQUENCE of the two numbers
  r and s, 70 to 72 bytes, seldom fewer. A check takes DER and nothing looser.
- **ECDSA over P-384 with SHA-384**, `EcdsaP384Sha384`, is the same over a larger curve: the roots and the
  intermediate certificates of many chains of TLS are signed with it, and JWT calls it `ES384`. Its signature is
  102 to 104 bytes of DER, seldom fewer.
- **ECDSA with the other hash**, `EcdsaP256Sha384` (SHA-384 cut to its first 32 bytes) and `EcdsaP384Sha256`
  (SHA-256 taken as a number of 48 bytes), as FIPS 186-5 pairs them: a certificate may be signed so, and in
  TLS 1.2 a server of P-384 may sign with SHA-256. Choose the matched pairs where a program decides.
- **RSA with PKCS #1 v1.5** (RFC 8017), `RsaPkcs1Sha256`, `RsaPkcs1Sha384` and `RsaPkcs1Sha512`, is what most
  certificates of RSA are signed with and what JWT calls `RS256`, `RS384` and `RS512`. It signs the same way each
  time. A check makes the bytes the signature must hold again, the hash's DigestInfo with its NULL, and compares
  them all, so a signature that holds anything else is refused.
- **RSA with PSS** (RFC 8017), `RsaPssSha256`, `RsaPssSha384` and `RsaPssSha512`, is what TLS 1.3 signs with when
  the key is RSA's, and what JWT calls `PS256`, `PS384` and `PS512`. Its mask is MGF1 with the same hash, and its
  salt is as long as the hash, as TLS 1.3 and JWT have it: random bytes for each signature, so two differ. A
  signature with a salt of another length is refused.

A signature of RSA is as long as the modulus of its key, in bytes (256 for a key of 2,048 bits), and a check
takes no other length.

ECDSA needs a number of its own for each signature, which must never be used twice nor be guessed: one that is
lets anyone work the key out. Here it is made as RFC 6979 makes it, from the key and the message, and as many
random bytes of `SecureRandom` as the key has (32 over P-256, 48 over P-384) are mixed in, as [draft-irtf-cfrg-det-sigs-with-noise](https://datatracker.ietf.org/doc/draft-irtf-cfrg-det-sigs-with-noise/)
says. So a poor source of random bytes cannot give the key away, and neither can a fault that makes the same
number twice; and two signatures of one message differ:

```sg
Result<void, CryptoError> main() {
    var secret = byte[32]
    SecureRandom.fill(ref secret)
    var signer = try PrivateKey.ecdsaP256(secret)
    Memory.zeroSecurely(ref secret)

    var message = "a token".asBytes()
    var first = try signer.sign(Signature.EcdsaP256Sha256, message)
    var second = try signer.sign(Signature.EcdsaP256Sha256, message)
    print(Hex.encode(first) == Hex.encode(second))

    var checker = signer.publicKey()
    try checker.verify(Signature.EcdsaP256Sha256, message, first)
    try checker.verify(Signature.EcdsaP256Sha256, message, second)
    print("both hold")

    // A key checks by the algorithm of its kind only.
    match checker.verify(Signature.Ed25519, message, first) {
        Ok() => print("checked")
        Error(error) => print(error)
    }
    return Ok()
}
```

It prints:

```text
false
both hold
Invalid
```

## A key knows its kind

A key is of one kind, the one it was made as, and signs and checks by the algorithms of that kind alone: a
key of Ed25519 asked for an ECDSA signature, or checked by one, gives `Invalid`. A key of RSA signs and checks by
both paddings of RSA and every hash of them. A token or a message that names
its own algorithm cannot turn a key into another kind, which is how tokens have been forged elsewhere (`alg:
none`, or a public key of RSA taken as the secret of HMAC).

The keys are types with nothing of their own to show: a program makes one from bytes and asks it to sign or
to check, and does not take it apart. They are made from bytes the program has: random bytes from
`SecureRandom`, or a key it was given. A number of P-256 drawn at random is not below the order of the curve
about once in 2³² draws: `Invalid`, and the program draws again. One of P-384 is not about once in 2¹⁹⁰.

## Keys of RSA

A key of RSA is read from a file, never made: a program that signs with one is given it, by `openssl genpkey`
or by whoever issued its certificate, and one that checks reads the public key of a certificate or of a JWK.
A key is read whose modulus has 2,048 to 8,192 bits and whose public exponent is odd, at least 3 and below 2³²
(65,537 nearly always). A key of more than two primes, and one that names the algorithm RSASSA-PSS in place of
RSA, are not read.

A private key is checked as it is read: its primes make its modulus, its exponents agree with them, and its
private exponent undoes its public one. One whose numbers do not agree is refused with what is wrong, before it
signs anything. Whether its two primes are prime is not looked for, as no key a tool makes has one that is not.
Each signature is checked with the public key before it is given, so a fault in the processor while it signs,
or a key made with a number that is not prime, gives `Invalid` and never a wrong signature that would let
anyone work the key out.

## Key exchange

```sg
Result<void, CryptoError> main() {
    // Each side draws a secret of its own and sends its public value.
    var a = byte[32]
    var b = byte[32]
    SecureRandom.fill(ref a)
    SecureRandom.fill(ref b)
    var alice = X25519(a)
    var bob = X25519(b)
    Memory.zeroSecurely(ref a)
    Memory.zeroSecurely(ref b)
    var fromAlice = alice.publicValue()
    var fromBob = bob.publicValue()

    // Each comes to the same 32 bytes from the other's value; `agree` ends the secret.
    var hers = byte[32]
    var his = byte[32]
    try alice.agree(fromBob, ref hers)
    try bob.agree(fromAlice, ref his)
    print(Bytes.equalInConstantTime(hers, his))

    // The shared bytes are not a key yet: HKDF makes keys of them.
    var secret = byte[32]
    Hkdf.sha256(hers, "".asBytes(), "messages".asBytes(), ref secret)
    var key = ChaCha20Poly1305(secret)
    Memory.zeroSecurely(ref secret)
    Memory.zeroSecurely(ref hers)
    Memory.zeroSecurely(ref his)
    print(key)
    return Ok()
}
```

It prints:

```text
true
***
```

A secret of an exchange is used once: `agree` takes it, so it cannot be used again, and wipes it. `P256` is the
same over the curve of NIST, which some servers ask for: its public value is a point, 65 bytes uncompressed, and
the secret both sides share is the x of the point they agree on, 32 bytes, as TLS takes it.

A public value that comes from the other side is checked before it is used. One of `P256` that is not a point
of the curve gives `Invalid`, so a value made to lie on another curve learns nothing of the secret. Every 32
bytes are a public value of `X25519`, but a few have a small order and would give the same shared bytes for every
secret, all zeros: those are `Invalid` too.

## A key that is not in the program

A key may stay in a service of a cloud or in a module of hardware, which signs and never gives it. `ISigner` is what
signs with it, and `PrivateKey` is one too, so what takes an `ISigner*` takes both: a server of TLS signs its
handshakes by one with [`TlsCertificate.signedBy`](./tls.md#the-servers-side).

| Signature | What it does |
|---|---|
| `PublicKey signer.publicKey(read this)` | The public key that checks what it signs, known without waiting |
| `bool signer.signs(read this, Signature algorithm)` | Whether it signs by an algorithm of its kind of key. A signer that signs by all of them leaves it out |
| `async Result<List<byte>, CryptoError> signer.signAsync(read this, Signature algorithm, read byte[] message, read CancellationToken token)` | The signature of `message`, the whole of it and not its hash, in the form of [the algorithm](#the-algorithms). What it could not do is `CryptoError.Other`, in its words |

The program signs through one that counts what it signs, as a service that bills for each signature does:

```sg
struct Bill {
    atomic int signatures
}

struct Counted : ISigner {
    PrivateKey key
    shared Bill bill

    public PublicKey publicKey(read this) {
        return this.key.publicKey()
    }

    public async Result<List<byte>, CryptoError> signAsync(read this, Signature algorithm, read byte[] message, read CancellationToken token) {
        _ = this.bill.signatures.fetchAdd(1)
        return await this.key.signAsync(algorithm, message, token)
    }
}

async Result<void, CryptoError> sign(ISigner* signer) {
    var message = "a message".asBytes()
    var signature = try await signer.signAsync(Signature.Ed25519, message, CancellationToken.None)
    try signer.publicKey().verify(Signature.Ed25519, message, signature)
    print("signed, and checked")
    return Ok()
}

async Result<void, CryptoError> main() {
    var seed = byte[32]
    SecureRandom.fill(ref seed)
    var bill = new shared Bill { signatures = atomic 0 }
    try await sign(new Counted { key = PrivateKey.ed25519(seed), bill = share bill })
    Memory.zeroSecurely(ref seed)
    print($"{bill.signatures.load()} signature")
    return Ok()
}
```

```text
signed, and checked
1 signature
```

## The keys

A private key and a secret of an exchange are not copied and not compared, are written as `***`, and are wiped
where they end. Their bytes lie in one place in memory, which the key takes with it when it moves. The bytes
a key is made from are the program's own to wipe, with `Memory.zeroSecurely`, as the examples do. A public key
is copied with `clone()`, and not compared or written: it is used to check.

A message is of any length, with every algorithm.

## Keys in files

A key is kept in a file in PEM, the text of `-----BEGIN PRIVATE KEY-----` that OpenSSL, certbot and most tools
write, and read back with `fromPem`:

```sg
Result<void, CryptoError> main() {
    var seed = byte[32]
    SecureRandom.fill(ref seed)
    var signer = PrivateKey.ed25519(seed)
    Memory.zeroSecurely(ref seed)

    // The key as OpenSSL writes it, which another program reads.
    string pem = signer.toPem()
    print(pem.startsWith("-----BEGIN PRIVATE KEY-----"))
    var again = try PrivateKey.fromPem(pem)

    // Its public key, to publish, read and used to check a signature of the first key.
    string published = again.publicKey().toPem()
    var checker = try PublicKey.fromPem(published)
    var message = "a message".asBytes()
    List<byte> signature = try signer.sign(Signature.Ed25519, message)
    try checker.verify(Signature.Ed25519, message, signature)
    print("checked")

    // A text that holds no private key says so.
    match PrivateKey.fromPem(published) {
        Ok(_) => print("read")
        Error(e) => print(e)
    }
    return Ok()
}
```

It prints:

```text
true
checked
the key cannot be read: the PEM holds no private key, only `PUBLIC KEY`
```

| Label | What it holds | Read by |
|---|---|---|
| `PRIVATE KEY` | A private key of PKCS #8 (RFC 5958), what `openssl genpkey` writes and `toPem` writes | `PrivateKey.fromPem` |
| `EC PRIVATE KEY` | A private key of P-256 or P-384 in SEC 1's own form (RFC 5915), what `openssl ecparam -genkey` and certbot write | `PrivateKey.fromPem` |
| `RSA PRIVATE KEY` | A private key of RSA in PKCS #1's own form (RFC 8017), what `openssl genrsa -traditional` and older tools write | `PrivateKey.fromPem` |
| `PUBLIC KEY` | A public key of SPKI (RFC 5280), what `openssl pkey -pubout` writes and `toPem` writes | `PublicKey.fromPem` |
| `RSA PUBLIC KEY` | A public key of RSA in PKCS #1's own form, its modulus and its exponent | `PublicKey.fromPem` |

`fromPem` reads the first block of its kind and passes over the blocks of other labels before and after it,
so a file that holds a chain of certificates and a key, or the `EC PARAMETERS` that `openssl ecparam` writes
before a key, is read as it is. Two private keys in one text are an error, since which one is meant is not
known. Lines may end in a carriage return, and text between the blocks is passed over.

Every way a key is not read is `CryptoError.Key`, whose message says what is wrong and never holds a byte of
the key: no block, a block that is not PEM, a key sealed with a password (`ENCRYPTED PRIVATE KEY`, which SG does
not read: a program's secrets reach it through its settings), a key of another kind (P-521, Ed448, DSA), a
curve given by its numbers rather than its name, a point compressed, bytes that are not a point of the curve,
a key of RSA of a size or exponent SG does not read or whose numbers do not agree, or a public key in the file
that is not the one of its private key. The DER inside is read
strictly: one way of writing each key, and nothing looser.

`fromDer` and `toDer` are the same without the lines of PEM: the bytes some settings keep in Base64. The bytes
of a private key read are wiped once the key is made of them, but a text is not: the `pem` given to `fromPem`,
and the text `toPem` gives, are the program's own to keep where only it reads them.

## Time that does not depend on a secret

How long signing, an exchange and making a key take says nothing of a key, in a program built with
`--release`. A signature of RSA is made from its two primes apart, each with its exponent blinded by a random
multiple of the prime less one, so that no two signatures raise to the same exponent. A build without optimisation does not promise it. On an ARM64 processor that has it, the library
sets the processor's bit for time that does not depend on data (DIT) while it works with a key, as it does for
[encryption](crypto.md#time-that-does-not-depend-on-a-secret).

## Where the arithmetic comes from

The arithmetic is code that others wrote and proved: to be memory safe, to compute what the standards say, and
to take a time that does not depend on a secret. `X25519` is the
machine code of [s2n-bignum](https://github.com/awslabs/s2n-bignum) on ARM64 and x86-64, which AWS's own
cryptography runs too, and the C of [HACL\*](https://hacl-star.github.io) on any other processor; that a public
value gives a secret at all is SG's to look at. P-256, for ECDSA and for `P256`, is of the same two; that a point is
on the curve, and the steps of a signature, are SG's. Ed25519 has its points, and its numbers modulo the order of its base point, from the same two;
its hashes and its steps are SG's. RSA multiplies, adds and compares its numbers by the machine code of s2n-bignum in the same way;
the power of a number modulo another that is made of those products is SG's own on ARM64 and x86-64, with no branch and
no read of memory that depends on a secret, and so are the paddings of RSA, its blinding and the sum of its two halves.
P-384, for ECDSA and for `P384`, is the machine code of s2n-bignum on ARM64 and x86-64 as well: a multiple of the
base point for a signature or a public key, a multiple of any point for an exchange, and for a check the sum of two
multiples at once. HACL\* has no P-384, so on any other processor its field and its scalars are the C that
[fiat-crypto](https://github.com/mit-plv/fiat-crypto) generates, proven correct and free of branches on what it
computes, as Go and RustCrypto take it, under points written in C by the complete formulas of Renes, Costello and
Batina, which add any two points with no branch. The hash of ECDSA, the number of each signature, the DER and every check of a length are SG's own. As
with [encryption](crypto.md), a program that uses a key of this page carries that code, under the MIT licence of
HACL\* and of fiat-crypto and the MIT-0 licence of s2n-bignum
([`sg help licenses`](../learn/book/14-building.md#giving-a-program-to-others) prints them); one that does not carries none of it, and a program built with `--freestanding`
cannot sign or check with these keys, nor exchange with them but over P-384, whose code asks nothing of a system. A key of RSA works out a few numbers of its modulus and its primes
once, as it is read, and keeps them.

An Ed25519 key of small or mixed order, which RFC 8032 lets a verifier take or refuse, is taken, as by a verifier
that does not multiply by the cofactor.
