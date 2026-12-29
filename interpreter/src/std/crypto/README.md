# crypto

The module `std.crypto`, inside the language's own module (see [`std`](../README.md)). A message sealed under a
key both sides hold, with a tag that says nothing of it was changed: ChaCha20-Poly1305 (RFC 8439) and AES-GCM
(NIST SP 800-38D). A message signed by a private key and checked by its public key: Ed25519 (RFC 8032), ECDSA
over P-256 and P-384 (FIPS 186-5), and RSA with PKCS #1 v1.5 and PSS (RFC 8017). A secret two sides come to over the open network: X25519 (RFC 7748) and ECDH
over P-256 and P-384. The arithmetic is HACL\*'s and s2n-bignum's (P-256, P-384, RSA, Ed25519 and X25519 where the processor is ARM64 or
x86-64), with fiat-crypto's for P-384 on any other processor, all proven correct, but for
long texts of AES-GCM on newer processors of x86-64, which BoringSSL's code does
([choices 3115](../../../../design/decisions/2026-12-08.md#where-the-arithmetic-of-secrets-comes-from),
[4420](../../../../design/decisions/2026-12-28.md#p-256-by-proven-machine-code),
[4427](../../../../design/decisions/2026-12-28.md#rsa-by-proven-machine-code),
[4428](../../../../design/decisions/2026-12-29.md#ed25519-by-proven-machine-code),
[4433](../../../../design/decisions/2026-12-29.md#p-384-by-proven-machine-code) and
[4434](../../../../design/decisions/2026-12-29.md#x25519-by-proven-machine-code)); what is around it (the lengths,
the key as a type, the errors, the DER of a signature, the steps of a signature over a curve, the powers and the paddings of RSA, the
files of keys) is SG's. A key is read from PEM and from DER (PKCS #8, SEC 1, PKCS #1, SPKI) and written to them.

Types: `ChaCha20Poly1305`, `Aes128Gcm`, `Aes256Gcm`, `CryptoError`, `Signature`, `PrivateKey`, `PublicKey`, `ISigner`,
`X25519`, `P256`, `P384`. Every function, with a program that runs: [Encryption](https://sg-lang.org/library/crypto) and
[Signatures and key exchange](https://sg-lang.org/library/signatures) on the site.

## Naming its types

The types are seen from every file of a program, with no `require` line and no `use` line
(see [`std`](../README.md#naming-a-type)).

## The C under it

`x25519.sg` reaches its arithmetic as a program reaches a C file of its own: an `extern "./s2n/x25519.c"`
block declares the functions of that file it calls, inside `unsafe`, and nothing outside the file sees them;
`signature.sg` does the same with `extern "./s2n/ed25519.c"`, `p256.sg` with `extern "./s2n/p256.c"`, `p384.sg` with
`extern "./s2n/p384.c"`, and `rsa.sg` with `extern "./s2n/rsa.c"`. The two ciphers lie in [`std.internal`](../internal/README.md), since `std.tls`
uses them too, and reach their C files the same way. A C file names, in a few `#include` lines, the files of HACL\*, of s2n-bignum, of
fiat-crypto or of BoringSSL it is made of; those are in [`src/runtime/hacl/`](../../runtime/hacl/README.md),
[`src/runtime/s2n/`](../../runtime/s2n/README.md), [`src/runtime/fiat/`](../../runtime/fiat/README.md) and
[`src/runtime/boring/`](../../runtime/boring/README.md), byte for byte as their commits have them. No such file is on
a disk where a program is built: `sg` carries them, and writes the C file out whole into the one file of C of a
compiled program, and into the wrappers the interpreter builds before a program runs
([choices 3314 and 3327](../../../../design/decisions/2026-12-11.md#encryption-chacha20-poly1305)). A program
that names no type of this module carries none of it, and a C file is compiled into a program only when the
program uses one of the functions its block declares.

That C reads the headers of C's library, so a program built with `--freestanding` is refused the types of this
module at the call it wrote. The one it has is `P384`, the key exchange: the C under P-384 takes nothing from C's
library, where it calls proven machine code and where it is fiat-crypto's C alike (a key of a signature over P-384
is refused all the same, since `sign`, `verify` and `publicKey` reach the C of the other kinds). The hashes, `Hmac`
and `Hkdf` of [`hash`](../hash/README.md) are SG's own, and it has those too.

## ChaCha20-Poly1305

`ChaCha20Poly1305` holds a `ChaCha20Poly1305Key` of [`std.internal`](../internal/README.md). Two forms of HACL\*'s C do
its arithmetic, both proven, and the length of the text chooses between them
([`hacl/chacha20poly1305.c`](../internal/hacl/chacha20poly1305.c), [choice
4424](../../../../design/decisions/2026-12-28.md#chacha20-poly1305-over-registers-of-32-bytes)):

- **The portable one**, a block of the cipher at a time, for a short text, and for every text on an x86-64 processor
  without AVX2 or on one of another kind.
- **The one over vectors of 32 bytes**, which takes eight blocks of the cipher and four of the tag together, for a text
  of 192 bytes or more on x86-64, of 384 on a Mac with ARM64, and of 1,024 on any other ARM64 processor. It works out
  whole groups of eight blocks however short the text is, so a short one is slower there. Its
  functions are compiled for AVX2 on x86-64, and the program asks its processor once whether it may call them.

HACL\* has the vector of 32 bytes for x86-64 alone. On ARM64 [`neon256.h`](../internal/hacl/neon256.h) makes it of two registers of NEON, an
operation at a time. That file is `std`'s own and not proven: `tests/arithmetic/vec256.c` holds each operation to its
meaning written in plain C, and runs over the instructions of AVX2 too, so the two mean the same. The forms are held to
each other, to OpenSSL's answers and to the vectors of Wycheproof with every text given to the second
(`-DSG_CHACHA20_WIDE_FROM=0`) and with the first alone (`-DSG_NO_HARDWARE`).

## AES-GCM

`Aes128Gcm` and `Aes256Gcm` hold an `AesGcmKey` of [`std.internal`](../internal/README.md). Three pieces of code do its arithmetic, and a key is held in the form of the one its processor runs, asked
once ([choices 3330 to 3334](../../../../design/decisions/2026-12-11.md#encryption-aes-gcm),
[4422](../../../../design/decisions/2026-12-28.md#aes-gcm-on-arm64-by-proven-machine-code) and
[4423](../../../../design/decisions/2026-12-28.md#aes-gcm-on-x86-64-in-wide-registers)):

| Processor | The code | The key is held as |
|---|---|---|
| x86-64 with AES-NI, PCLMULQDQ, AVX and MOVBE | The assembly of HACL\*, proven, behind the C of EverCrypt. A text of 128 bytes or more goes through the machine code of BoringSSL instead where the processor has VAES and VPCLMULQDQ, over registers of 32 bytes or of 64, but on macOS ([`hacl/aesgcm.c`](../internal/hacl/aesgcm.c)) | The round keys and the powers of the key of GHASH, and those once more as BoringSSL's code reads them: 384 bytes, 576 or 640 |
| ARM64 with its AES instructions | The whole blocks of a text by the machine code of s2n-bignum, proven ([`s2n/aesgcm.c`](../internal/s2n/aesgcm.c)), in one of two forms: eight blocks together with the instructions of SHA-3, four without. The round keys, a block alone and the end of a text by three functions of the runtime ([`hardware_aes.c`](../../runtime/README.md)) through `System.aesKeyHardware`, `System.aesCounterHardware` and `System.ghashHardware`; interpreted, the same three written in Rust (`src/hardware_aes.rs`). The GCM of [`aes.sg`](../internal/aes.sg) around them | The round keys, the key of GHASH, and its first 8 or 4 powers |
| Any other | `aes.sg` alone: an AES without tables and a GHASH without the processor's product, after the design of BearSSL's `aes_ct64` and `ghash_ctmul64` (its notice is in the file), under the same GCM | The round keys, then the key of GHASH |

The code of BoringSSL, the functions of the runtime, and what `aes.sg` writes itself, are not proven. They are held to the vectors of
NIST and of Wycheproof and to the answers of the proven code, and their time to not depending on a key or a text:
[`tests/timing/constant_time.sg`](../../../tests/timing/constant_time.sg) measures it as dudect does, in a
release build, with and without the instructions, over keys, texts and tags made before any of them is timed. A
debug build makes no such promise. The tests of the
interpreter run every program a second time with the instructions left unused (`SG_HARDWARE=none`), so the
third is run on a machine that has them.

Each operation on a secret here (a key made, read or written, sealing and opening, an exchange, a signature)
sets the bit of ARM64 that holds the time of an instruction to the instruction alone (DIT) while it works, and
puts back what was there after it: `System.timingBegin()` and `System.timingEnd(was)`, calls only `std` makes
([choices 3363 to 3366](../../../../design/decisions/2026-12-12.md#the-bit-of-time-that-does-not-depend-on-data)).
x86-64 has no such bit a program can set. Built with `-DSG_NO_DIT`, a program leaves the bit alone, for the
measurement that compares the two.

[`config.h`](../internal/hacl/config.h) is what HACL\*'s `configure` would write: it says where the assembly is compiled. A program
built with `-DSG_NO_HARDWARE` (`sg build file.sg -- -DSG_NO_HARDWARE`) compiles none of it and finds none of
the instructions of the processor: the tests build the third piece that way on a machine that has them. On x86-64
`-DSG_NO_VAES` leaves out the code of BoringSSL, `-DSG_NO_AVX512` its half for registers of 64 bytes, and
`-DSG_AES_WIDE_FROM=0` gives it every text.

## Secrets

A key is a type of its own: not `ICopyable`, with no `==`, written as `***`, and wiped by its `dispose`. Its
bytes lie in memory of their own (a `List<byte>` that never grows), so a key that moves takes their place with
it and copies none of them: there is one place to wipe, and `dispose` wipes it with `Memory.zeroSecurely`
([choice 3329](../../../../design/decisions/2026-12-11.md#encryption-chacha20-poly1305)). The bytes a key is
made from are the program's own to wipe.

`open` writes zeros over the place of the text when the tag is wrong, so nothing of a forged message is read.

The keys of signatures and the secrets of an exchange are held the same way ([choices 3336, 3339 and
3341](../../../../design/decisions/2026-12-11.md#signatures-and-key-exchange-x25519-p-256-ed25519-and-ecdsa)).
`PrivateKey` and `PublicKey` are structs whose fields no one else sees, so a key is never made but by the
functions that check its bytes, and is never another kind than the one it was made as: each signs and checks by
the algorithms of its kind, and gives `Invalid` for another. `ISigner` is what signs with a key that may be
somewhere else ([choice 4032](../../../../design/decisions/2026-12-22.md#a-certificate-and-a-key-from-elsewhere)),
and `PrivateKey` is one. A private key of Ed25519 holds the 96 bytes RFC 8032
makes of a seed, the public key, the scalar and the prefix, so a signature does not hash the seed again. One of P-256 or P-384 read from a file that holds its
public key too, as most do, keeps that once it is held to the scalar, so `publicKey` does not work it out a second
time. `agree` takes the secret of an exchange and wipes
it.

## Signatures

`signature.sg` writes what is around the arithmetic of ECDSA: the hash of the message (SG's `Sha256`, or
`Sha384` over P-384), the number of each signature, made as RFC 6979 makes it with as many bytes of
`SecureRandom` as the key has (32, or 48 over P-384) mixed into its steps d and f as
draft-irtf-cfrg-det-sigs-with-noise has them ([choice
3338](../../../../design/decisions/2026-12-11.md#signatures-and-key-exchange-x25519-p-256-ed25519-and-ecdsa)),
and the DER of a signature, written with the fewest bytes and read with nothing looser. `p256.sg` and
`p384.sg` refuse a number that is not below the order of the curve, or that gives an r or an s of zero, and RFC
6979 then takes the next one; whether the number is below the order is found in time that does not depend on it. A test of `src/source.rs` reaches the steps without the random bytes, to hold them to the vectors
of the RFC.

## Ed25519

`signature.sg` writes the steps of RFC 8032: a key made of its seed, the two hashes of a signature and the one of
its check, by SG's `Sha512`, and what is wiped of them. `s2n/ed25519.c` gives it the arithmetic of the curve and of
the numbers modulo the order of its base point ([choice 4428](../../../../design/decisions/2026-12-29.md#ed25519-by-proven-machine-code)):
machine code of s2n-bignum on ARM64 and x86-64, and the C of HACL\* on any other processor, behind the same five
functions.

- The point a scalar makes of the base point, for a public key and for the first half of a signature, comes from a
  table of 48 KB the machine code holds itself, every entry of a row read for each digit of the scalar.
- A check works out S B - k A with one function, both points together, and holds its bytes to the first half of the
  signature, R. So a signature holds only where R and the key are each written the one way RFC 8032 writes a
  point, and S is below the order. RFC 8032 lets a check multiply both sides by eight; this one does not, as
  HACL\*'s did not, and a key or an R that is no multiple of the base point is multiplied as it is.
- A message is of any length ([choice 4430](../../../../design/decisions/2026-12-29.md#a-message-of-ed25519-of-any-length)):
  its bytes go to `Sha512`, which counts them in 64 bits, and to nothing else.

`tests/arithmetic/ed25519.c` holds the forms of this arithmetic to each other over the same numbers, the ends of
their ranges among them, and to what is known beforehand: a signature it makes holds, a spoiled one does not, an S
of one less than the order holds and the order does not, and under a key with the point of order 2 added a
signature holds with the R that follows from it.

## X25519

`x25519.sg` holds a secret and wipes it; `s2n/x25519.c` gives it the function of RFC 7748 ([choice
4434](../../../../design/decisions/2026-12-29.md#x25519-by-proven-machine-code)): machine code of s2n-bignum on
ARM64 and x86-64, and the C of HACL\* on any other processor, behind the same two functions. The machine code is
proven to give what the RFC says for every 32 bytes of a secret and of a public value: it sets and clears the bits
of a secret that the RFC names, does not read the highest bit of a public value, and takes a value that is not
below the prime for what the prime leaves of it.

- A public value is the base point multiplied by the secret, by a function that takes the multiples of that point
  from a table of 48 KB in its own file, every entry of a row read for each digit of the secret.
- A secret agreed on is the public value of the other side multiplied by the secret, by the other function, in a
  time that depends on neither.
- The machine code does not look at what it gives, so `s2n/x25519.c` does: a public value of small order gives
  zeros under every secret, which is no secret (RFC 7748, 6.1), and `agree` gives `CryptoError.Invalid`. Whether
  it is so depends on the public value alone.
- On x86-64 the function for any point is in the program in both its forms, and the one for the base point in one,
  so that the table is there once: a processor without BMI2 and ADX makes a public value by the function for any
  point, of the value 9, which is the same value and takes nearly four times as long.

`tests/arithmetic/x25519.c` holds the forms of this arithmetic to each other over the same bytes, and to what is
known beforehand: the vectors of RFC 7748, two sides that come to one secret, the bits of a secret and of a public
value that the RFC does not read, a value at or above the prime, and the values of small order. A program built
with `-DSG_NO_ASSEMBLY` runs the C of HACL\*, and on x86-64 one with `-DSG_NO_HARDWARE` the machine code that asks
nothing of the processor.

## P-256

`s2n/p256.c` gives `p256.sg` the arithmetic of the field, of the scalars and of the points ([choice
4420](../../../../design/decisions/2026-12-28.md#p-256-by-proven-machine-code)): machine code of s2n-bignum on ARM64
and x86-64, and the C of HACL\* on any other processor, behind the same functions. That machine code checks
nothing it is given, so `p256.sg` does: a point is on the curve and its x and y are below the prime, a scalar is
above zero and below the order. The steps of a signature and of its check are SG's too.

- A multiple of the generator, for a signature or a public key, comes from a table of 52 KB,
  `s2n/p256_table.h`, every entry of a row read for each digit. `tools/p256_table.py` writes it.
- A check multiplies both points at once, with a digit only where one is not zero (`p256Digits`): its time depends
  on the signature and the key, which are public.
- The sum of two points is proven for any two that are not one point, and `sg_p256_sum` finds the case that is
  left out by its result. Only a check calls it.

`tests/arithmetic/p256.c` holds the forms of this arithmetic to each other over the same numbers, the ends of
their ranges among them, and the tables to points added up without them. A program built with
`-DSG_NO_ASSEMBLY` runs the C of HACL\*, and on x86-64 one with `-DSG_NO_HARDWARE` the machine code that asks
nothing of the processor.

## P-384

`s2n/p384.c` gives `p384.sg` the arithmetic of the field, of the scalars and of the points ([choice
4433](../../../../design/decisions/2026-12-29.md#p-384-by-proven-machine-code)): machine code of s2n-bignum on ARM64
and x86-64, and on any other processor the C of fiat-crypto under points that file writes itself, behind the same
functions (HACL\* has no P-384). That machine code checks nothing it is given, so `p384.sg` does: a point is on the
curve and its x and y are below the prime, a scalar is above zero and below the order. The steps of a signature and
of its check are SG's too.

- A multiple of the generator, for a signature or a public key, is one function of s2n-bignum, in a time that does
  not depend on the scalar. The multiples of the generator it adds up are a table in its own file, 46 KB.
- A secret agreed on is the point of the other side multiplied by the secret scalar, by another function, in a time
  that depends on neither.
- A check is one function as well: the point of the key by one number and the generator by another, added. Its
  time depends on the signature and the key, which are public. It is proven for every point of the curve and every
  pair of numbers, the two multiples being one point or a point and its negative among them; a sum at infinity is
  no signature.
- The inverse of a scalar is the function s2n-bignum has for a modulus of any length, and the inverse that gives
  the x and y of a point the one of the field.

Where there is no machine code, a point is three elements (X : Y : Z), and two are added by the complete formulas
of Renes, Costello and Batina (2015, algorithms 4 and 6 for a = -3), which take the point at infinity and a point
added to itself like any other, with no branch. A scalar multiplies a point four bits at a time, the multiple taken
from a table of 15 by reading every entry and keeping the right one by a mask; the generator is multiplied as any
point is, a check is two multiples added, and an inverse is a power by Fermat, whose exponent is no secret.

`tests/arithmetic/p384.c` holds the forms of this arithmetic to each other over the same numbers, the ends of
their ranges among them, and the three functions that multiply to each other. A program built with
`-DSG_NO_ASSEMBLY` runs the C over fiat-crypto, and on x86-64 one with `-DSG_NO_HARDWARE` the machine code that asks
nothing of the processor. `tests/timing/constant_time.sg` measures a signature over P-384, the public key of a key
and a secret agreed on, where the key itself is the scalar.

## RSA

`rsa.sg` signs and checks by RSA ([choices 3368 to
3371](../../../../design/decisions/2026-12-12.md#signatures-rsa)). A number is a `List<ulong>` of words of 64 bits,
the lowest first, a multiple of 8 of them. The arithmetic is in `s2n/rsa.c` ([choice
4427](../../../../design/decisions/2026-12-28.md#rsa-by-proven-machine-code)): on ARM64 and x86-64 each product, sum
and comparison is machine code of s2n-bignum, proven, and the powers are made of them by a few functions of `std`'s
own in C; on any other processor the C of HACL\* (`Hacl_Bignum64`) stands behind the same functions.

A product modulo a number is Montgomery's: the two numbers multiplied, in twice their words, and the reduction of
that. Both are made of products of blocks, in one of two ways. The program asks its processor once
(`sg_rsa_large_blocks`):

| Blocks | The functions | The reduction | Run by |
|---|---|---|---|
| Large: of 32, 16 or 8 words | Few multiplications and many sums (Karatsuba's way) | s2n-bignum's own, `bignum_emontredc_8n` | x86-64 with BMI2 and ADX; under Linux, processors of ARM64 with a slower multiplier (Neoverse N1 and before) |
| Small: of 8 words | Each word times each | The same products, by two numbers kept of the modulus | ARM64: Apple's processors, and Arm's from Neoverse V1 and N2 on; x86-64 without BMI2 and ADX |

- What depends on the modulus alone is found once, when a key is read (`sg_rsa_prepare`), and kept with the modulus
  and with each of the primes (`RsaModulus`).
- A power of a secret exponent takes it five bits at a time, by a table of 32 powers of which every one is read for
  each five bits (`sg_rsa_pick`), with no branch on them. A public exponent is taken bit by bit.
- What a function finds on its way it writes to memory SG gives it (`rsaRoom`) and wipes after it.

`tests/arithmetic/rsa.c` holds the forms to each other over the same numbers, the ends of their ranges among them, and
to writing nothing beside the places they are given. A program built with `-DSG_NO_HARDWARE` takes the way its
processor does not, and one with `-DSG_NO_ASSEMBLY` runs the C of HACL\*, whose masks are hidden from the C compiler,
which would branch on them ([the masks](../../runtime/hacl/README.md#the-masks)).

A signature is made from the two primes apart (the Chinese remainder theorem) and put together with Garner's
formula; each exponent is blinded, dP + r·(p − 1) with r of 64 random bits, so that no two signatures raise to
the same exponent. Each is raised to the public exponent and compared with what was signed before it is given:
a fault while it was made (the attack of Boneh, DeMillo and Lipton) gives `Invalid`, not a signature that
gives the key away. The paddings are SG's: PKCS #1 v1.5 is checked by writing the bytes the signature must hold
again, its DigestInfo with the NULL, and comparing them all; PSS takes a salt as long as the hash and MGF1 with
the same hash, and refuses any other. A key is read from PKCS #1 (`RSA PRIVATE KEY`, `RSA PUBLIC KEY`), from
PKCS #8 and from SPKI, and is checked as it is: a modulus of 2,048 to 8,192 bits, a public exponent odd, at least
3 and below 2³², primes whose product is the modulus, exponents below their numbers, qInv·q = 1 modulo p, dP and
dQ what d is modulo p − 1 and q − 1, and e·dP and e·dQ that are 1 modulo p − 1 and q − 1 (`sg_rsa_exponent_times`,
the public exponent taken bit by bit: no signature is made to read a key, choice 4543). Whether p and q are prime
is not looked for; the check of each signature answers for a key made with one that is not. A key is written as
PKCS #8 and SPKI.

## Keys in files

`keys.sg` reads a private key from PKCS #8 and from SEC 1, and a public key from SPKI, and writes them as
OpenSSL writes them ([choices 3347 to
3353](../../../../design/decisions/2026-12-11.md#keys-in-files-pem-pkcs-8-sec-1-and-spki)). Their DER is read by
`DerReader` and their PEM by `Pem`, which [`std.internal`](../internal/README.md) keeps for the modules of
`std`: DER and nothing looser, so each key has one way to be read. `fromPem` takes the first block of the
kind asked for and passes over the others; `fromDer` tells PKCS #8 from SEC 1 by what follows the version.
What a key is written as is the bytes OpenSSL puts before a key (`Ed25519Private`, `P256Public` and the others),
the lengths filled in, then the key's own: a key of one kind is always written the same length. Every way a
key is refused is `CryptoError.Key` with a message that says what is wrong and never holds a byte of the key.

The bytes of a private key read from PEM lie in a list of their own, which is wiped once the key is made of
them, and the scalar or the seed in a place on the stack, wiped too. A private key of Ed25519 keeps its seed
after the 96 bytes HACL\* makes of it, since PKCS #8 holds the seed. The PKCS #8 of version 1 and the SEC 1
that hold a public key have it held to the one of their private key.

## What is here

Each file is read for a program that names one of its types.

- `crypto.sg`: `ChaCha20Poly1305`, `CryptoError`.
- `aes.sg`: `Aes128Gcm`, `Aes256Gcm`.
- `x25519.sg`: `X25519`. `p256.sg`: `P256`, the checks of a point and of a scalar, and ECDSA over P-256.
- `s2n/p256.c`: the arithmetic of P-256, of s2n-bignum and of HACL\*. `s2n/p256_table.h`: the multiples of the
  generator.
- `signature.sg`: `Signature`, `PublicKey`, `ISigner`, `PrivateKey`, the steps of Ed25519, the number of RFC 6979, and DER.
- `keys.sg`: the keys read from PKCS #8, SEC 1, PKCS #1 and SPKI, and written to PKCS #8 and SPKI.
- `rsa.sg`: RSA's keys, its paddings, its signatures and its DER. `s2n/rsa.c`: the arithmetic of RSA, of s2n-bignum
  and of HACL\*, and the powers made of it.
- `p384.sg`: `P384`, ECDH over P-384 (choice 3386), the checks of a point and of a scalar, and ECDSA over P-384.
- `s2n/p384.c`: the arithmetic of P-384, of s2n-bignum and, where a processor has none of that, of fiat-crypto
  under points in C, with fiat-crypto's licence (its files carry none of their own).
- `s2n/ed25519.c`: the arithmetic of Ed25519, of s2n-bignum and of HACL\*.
- `s2n/x25519.c`: the arithmetic of X25519, of s2n-bignum and of HACL\*.

The tests are in [`tests/std/crypto/`](../../../tests/std/crypto): the examples of RFC 8439, RFC 7748, RFC 8032
and RFC 6979 (P-256 and P-384) and of the paper of GCM, the vectors of Wycheproof (RSA's signatures of PKCS #1
v1.5 and of PSS, and its signing keys, whose PKCS #8 and SPKI are written again byte for byte), keys of RSA of
odd shapes and every way one is refused, every length of text up to 300 bytes (200 for AES-GCM, and longer ones) against
a hash worked out apart from SG, every bit of a sealed message changed in turn, the first keys of a program
made by eight tasks at once, the lengths that are a panic, and what does not compile. `tests/golden.rs` runs
those of AES-GCM, of P-256, of P-384, of RSA, of Ed25519 and of X25519 once more with each of the other forms a processor may run, AES-GCM also over a
text of every length up to 1,100 bytes against what OpenSSL seals (`tests/arithmetic/aes_gcm.sg`), and `tests/constant_time.rs` the test of time, which measures the signatures of ECDSA, of RSA and of Ed25519, the
public key of P-384, the public value of X25519 and the exchanges over P-256, P-384 and X25519 too.
