---
title: Encryption
description: ChaCha20Poly1305, Aes128Gcm, Aes256Gcm and CryptoError, a message sealed under a key both sides hold and opened only when nothing of it was changed.
sidebar_position: 11.5
---

# Encryption

`ChaCha20Poly1305` seals a message under a key both sides hold (RFC 8439): the text is encrypted, and a tag
of 16 bytes is written after it that only someone with the key can make. Opening checks the tag first, so a
message that was changed on the way, or was sealed under another key, gives an error and not one byte of text.
It is what TLS and WireGuard seal with, and what a program seals a cookie, a token or a file with.
`Aes128Gcm` and `Aes256Gcm` do the same with AES-GCM (NIST SP 800-38D), for what has to be read by something
that speaks AES. They are in `std.crypto`, inside the module `std`.

There is no encryption without the tag here: a cipher alone hides a message and lets anyone change it.

| Signature | What it does |
|---|---|
| `ChaCha20Poly1305 ChaCha20Poly1305(read byte[32] secret)` | The key of these 32 secret bytes |
| `Aes128Gcm Aes128Gcm(read byte[16] secret)` | A key of AES-128-GCM, of these 16 secret bytes |
| `Aes256Gcm Aes256Gcm(read byte[32] secret)` | A key of AES-256-GCM, of these 32 secret bytes |
| `void key.seal(read byte[12] nonce, read byte[] plain, read byte[] extra, ref byte[] sealed)` | Writes the text encrypted and its tag into `sealed`, which has 16 bytes more than `plain` |
| `Result<void, CryptoError> key.open(read byte[12] nonce, read byte[] sealed, read byte[] extra, ref byte[] plain)` | Writes the text into `plain`, which has 16 bytes fewer than `sealed`; `CryptoError.Invalid`, and zeros in `plain`, when the tag is not right |

The three keys seal and open the same way: what this page says of one holds for all, but for the length of
the secret, and a program changes from one to another by the name of the type.

`CryptoError` is an `open` union, so a `match` on it ends in `_`. `Invalid` says that a tag is wrong and nothing
else: not which byte, and not whether it was the key, the nonce or the message. It is also what a signature
that does not hold gives, on [the page of signatures and key exchange](signatures.md). `Key(string message)` is
a key in a file that is not read, and says why, on [the same page](signatures.md#keys-in-files).
`Other(string cause)` is what a [signer of the program's own](signatures.md#a-key-that-is-not-in-the-program) failed
with.

## Sealing and opening

```sg
void main() {
    // The key: 32 secret bytes, here made from a secret both sides share.
    var secret = byte[32]
    Hkdf.sha256("what both sides worked out".asBytes(), "".asBytes(), "messages".asBytes(), ref secret)
    var key = ChaCha20Poly1305(secret)
    Memory.zeroSecurely(ref secret)

    // A nonce never used before under this key: 12 random bytes, sent with the message.
    var nonce = byte[12]
    SecureRandom.fill(ref nonce)

    var text = "meet at nine".asBytes()
    var header = "message 7".asBytes()
    var sealed = List<byte>.repeat(0, text.length() + 16)
    key.seal(nonce, text, header, ref sealed)
    print(sealed.length())

    var plain = List<byte>.repeat(0, sealed.length() - 16)
    match key.open(nonce, sealed, header, ref plain) {
        Ok => print(string.fromUtf8(plain) ?? "not a text")
        Error(_) => print("not sealed with this key")
    }

    // One bit changed on the way: nothing of the message is given.
    sealed[0] ^= 1
    match key.open(nonce, sealed, header, ref plain) {
        Ok => print("opened")
        Error(error) => print($"{error}: {plain[0]} {plain[1]} {plain[2]}")
    }

    // A key is never written.
    print(key)
}
```

It prints:

```text
28
meet at nine
Invalid: 0 0 0
***
```

`extra` is what goes with the message and is not secret: a header, a number of the message, the name of what
the key is for. It is not written into `sealed`; the tag covers it, so the message opens only beside the same
bytes. It may be empty.

## AES-GCM

```sg
void main() {
    var secret = byte[32]
    SecureRandom.fill(ref secret)
    var key = Aes256Gcm(secret)
    Memory.zeroSecurely(ref secret)

    var nonce = byte[12]
    SecureRandom.fill(ref nonce)

    var text = "meet at nine".asBytes()
    var sealed = List<byte>.repeat(0, text.length() + 16)
    key.seal(nonce, text, "".asBytes(), ref sealed)

    var plain = List<byte>.repeat(0, text.length())
    match key.open(nonce, sealed, "".asBytes(), ref plain) {
        Ok => print(string.fromUtf8(plain) ?? "not a text")
        Error(_) => print("not sealed with this key")
    }
}
```

It prints `meet at nine`.

Which of the two ciphers is a choice of what reads the message. Where a program seals for itself, AES-GCM is the
quicker of the two on x86-64 and on ARM64, whose AES instructions it is made for; on a processor without them it
runs an AES written without tables, which is slower and takes the same care of the key. `ChaCha20Poly1305` asks for
no such instructions, so it is quick on every processor.

## The nonce

A nonce is 12 bytes that are used once under one key. Two messages sealed with the same key and the same nonce
can both be read by someone who sees them, who can then also make tags: this is the one mistake the type cannot
keep a program from. Either way is safe:

- **12 random bytes** from `SecureRandom`, sent with the message: safe for 2³² messages under one key.
- **A count** that goes up by one with each message and is never taken back, as a connection keeps.

A nonce is not secret. Its length is in its type, so a nonce of another length does not compile.

## Lengths

The places are the program's, and their lengths are the program's to get right: `sealed` has exactly 16 bytes
more than `plain`, and the other way round when opening. Another length is a mistake in the program, and a
panic. A sealed message shorter than a tag is not such a mistake, since it comes from outside: it is `Invalid`.
One message holds at most 4,294,967,295 bytes.

## The key

A key is a type of its own, not bytes passed about: it is not copied and not compared, it is written as
`***`, and its bytes are wiped where it ends. They lie in one place in memory, which the key takes with it
when it moves, so no copy of them is left behind. The bytes a key is made from are the program's own to
wipe, with `Memory.zeroSecurely`, as the examples do.

Those bytes are random ones, from `SecureRandom` or from `Hkdf`, never a password: a password takes a hash
made slow on purpose first.

## Time that does not depend on a secret

How long sealing, opening and making a key take says nothing of a key or of a text, and a wrong tag is refused
in the same time whichever of its bytes is wrong. That holds for a program built with `--release`. A build
without optimisation does not promise it: a program that works with secrets is built with `--release`.

On an ARM64 processor that has it (ARMv8.4 and later, every Apple processor), the library also sets the
processor's bit for time that does not depend on data (DIT) while it works with a key, and puts it back as it was
after. x86-64 has a bit of the same kind that only the operating system can set.

## Where the arithmetic comes from

The arithmetic of ChaCha20-Poly1305 is not written in SG: it is the C of [HACL\*](https://hacl-star.github.io),
proven to be memory safe, to compute what the standard says, and to take a time that does not depend on the
key or the text. A longer text goes through a second form of that C on x86-64 with AVX2 (2013 and later) and on
ARM64, over registers of 32 bytes. ARM64 has none so wide: each is made of two of its own there, by a small file of
the library that is not proven, and whose every operation is tested against what it stands for. A program that uses a key of this page is compiled with that C in it, and so carries code
under the MIT licence of HACL\*, whose text is in every file of it and in the C that `sg emit-c` writes; a
program that does not use one carries none of it. A program run with `sg file.sg` builds the same C when it
starts, with the C compiler `sg build` uses. A program built with `--freestanding` has none of the three keys:
that C is written over C's library.

AES-GCM is three pieces of code, and a program runs the one its processor has:

| Processor | The code |
|---|---|
| x86-64 with AES-NI, PCLMULQDQ, AVX and MOVBE (2013 and later) | The assembly of HACL\*, proven as its C is; for a text of 128 bytes or more on newer ones, which have VAES and VPCLMULQDQ, the machine code of [BoringSSL](https://github.com/google/boringssl) on Linux and Windows |
| ARM64 with its AES instructions | The machine code of [s2n-bignum](https://github.com/awslabs/s2n-bignum), proven too, for the whole blocks of 16 bytes of a text; the same instructions called from C for the key and for what is left of the text; the GCM around them in SG |
| Any other | An AES without tables and the GCM, written in SG after the design of [BearSSL](https://bearssl.org)'s |

What is neither HACL\*'s nor s2n-bignum's is not proven, the code of BoringSSL among it: no proven code is known for
the registers of 32 and 64 bytes it works in, which make a long text two to three times as fast. It is held to the vectors of NIST and of Wycheproof, to
the answers of the proven code on the same input, and to a test that its time does not depend on a key or a
text. A program run with `sg file.sg` runs the same three.

The machine code for ARM64 comes from OpenSSL's, and it and BoringSSL's are under the Apache-2.0 licence alone: a
program that names `Aes128Gcm` or `Aes256Gcm`, or speaks TLS, and is given to others goes with a copy of that licence.
[`sg help licenses`](../learn/book/14-building.md#giving-a-program-to-others) prints it with the others, as one file to
put beside the program.
