# crypto

The module `std.crypto`, inside the language's own module (see [`std`](../README.md)). A message sealed under a
key both sides hold, with a tag that says nothing of it was changed: ChaCha20-Poly1305 (RFC 8439). The
arithmetic is the C of HACL\*, proven correct ([choice 3115](../../../../design/decisions/2026-12-08.md#where-the-arithmetic-of-secrets-comes-from));
what is around it (the lengths, the key as a type, the errors) is SG. AES-GCM, the signatures and the key
exchange are the next slices of [the part of cryptography](../../../../design/directions/foundation/crypto.md).

Types: `ChaCha20Poly1305`, `CryptoError`. Every function, with a program that runs:
[Encryption](https://sg-lang.org/library/crypto) on the site.

## Naming its types

The types are seen from every file of a program, with no `require` line and no `use` line
(see [`std`](../README.md#naming-a-type)).

## The C under it

`crypto.sg` reaches HACL\* as a program reaches a C file of its own: an `extern "./hacl/chacha20poly1305.c"`
block declares the two functions it calls, inside `unsafe`, and nothing outside the file sees them. The C file
is a few `#include` lines that name the files of HACL\* it is made of; those are in
[`src/runtime/hacl/`](../../runtime/hacl/README.md), byte for byte as their commit has them. No such file is on
a disk where a program is built: `sg` carries them, and writes the C file out whole into the one file of C of a
compiled program, and into the wrappers the interpreter builds before a program runs
([choices 3314 and 3327](../../../../design/decisions/2026-12-11.md#encryption-chacha20-poly1305)). A program
that names no type of this module carries none of it.

That C reads the headers of C's library, so a program built with `--freestanding` is refused the types of this
module at the call it wrote; the hashes, `Hmac` and `Hkdf` of [`hash`](../hash/README.md) are SG's own, and it
has those.

## Secrets

A key is a type of its own: not `ICopyable`, with no `==`, written as `***`, and wiped by its `dispose`. Its
bytes lie in memory of their own (a `List<byte>` that never grows), so a key that moves takes their place with
it and copies none of them: there is one place to wipe, and `dispose` wipes it with `Memory.zeroSecurely`
([choice 3329](../../../../design/decisions/2026-12-11.md#encryption-chacha20-poly1305)). The bytes a key is
made from are the program's own to wipe.

`open` writes zeros over the place of the text when the tag is wrong, so nothing of a forged message is read.

## What is here

Each file is read for a program that names one of its types.

- `crypto.sg`: `ChaCha20Poly1305`, `CryptoError`.
- `hacl/chacha20poly1305.c`: the files of HACL\* the type is made of.

The tests are in [`tests/std/crypto/`](../../../tests/std/crypto): the example of RFC 8439, the vectors of
Wycheproof, every length of text up to 300 bytes against a hash worked out apart from SG, every bit of a sealed
message changed in turn, the lengths that are a panic, and what does not compile.
