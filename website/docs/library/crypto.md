---
title: Encryption
description: ChaCha20Poly1305 and CryptoError, a message sealed under a key both sides hold and opened only when nothing of it was changed.
sidebar_position: 11.5
---

# Encryption

`ChaCha20Poly1305` seals a message under a key both sides hold (RFC 8439): the text is encrypted, and a tag
of 16 bytes is written after it that only someone with the key can make. Opening checks the tag first, so a
message that was changed on the way, or was sealed under another key, gives an error and not one byte of text.
It is what TLS and WireGuard seal with, and what a program seals a cookie, a token or a file with. It is in
`std.crypto`, inside the module `std`.

There is no encryption without the tag here: a cipher alone hides a message and lets anyone change it.

| Signature | What it does |
|---|---|
| `ChaCha20Poly1305 ChaCha20Poly1305(read byte[32] secret)` | The key of these 32 secret bytes |
| `void key.seal(read byte[12] nonce, read byte[] plain, read byte[] extra, ref byte[] sealed)` | Writes the text encrypted and its tag into `sealed`, which has 16 bytes more than `plain` |
| `Result<void, CryptoError> key.open(read byte[12] nonce, read byte[] sealed, read byte[] extra, ref byte[] plain)` | Writes the text into `plain`, which has 16 bytes fewer than `sealed`; `CryptoError.Invalid`, and zeros in `plain`, when the tag is not right |

`CryptoError` is an `open` enum, so a `match` on it ends in `_`. `Invalid` says that a tag is wrong and nothing
else: not which byte, and not whether it was the key, the nonce or the message.

## Sealing and opening

```sg
void main() {
    // The key: 32 secret bytes, here made from a secret both sides share.
    var secret = byte[32]
    Hkdf.sha256("what both sides worked out".asBytes(), "".asBytes(), "messages".asBytes(), ref secret)
    var key = ChaCha20Poly1305(read secret)
    Memory.zeroSecurely(ref secret)

    // A nonce never used before under this key: 12 random bytes, sent with the message.
    var nonce = byte[12]
    SecureRandom.fill(ref nonce)

    var text = "meet at nine".asBytes()
    var header = "message 7".asBytes()
    var sealed = List<byte>.repeat(0, text.length() + 16)
    key.seal(read nonce, text, header, ref sealed)
    print(sealed.length())

    var plain = List<byte>.repeat(0, sealed.length() - 16)
    match key.open(read nonce, read sealed, header, ref plain) {
        Ok => print(string.fromUtf8(read plain) ?? "not a text")
        Error(_) => print("not sealed with this key")
    }

    // One bit changed on the way: nothing of the message is given.
    sealed[0] ^= 1
    match key.open(read nonce, read sealed, header, ref plain) {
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
when it moves, so no copy of them is left behind. The 32 bytes a key is made from are the program's own to
wipe, with `Memory.zeroSecurely`, as the example does.

The 32 bytes are random ones, from `SecureRandom` or from `Hkdf`, never a password: a password takes a hash
made slow on purpose first.

## Where the arithmetic comes from

The arithmetic of ChaCha20-Poly1305 is not written in SG: it is the C of [HACL\*](https://hacl-star.github.io),
proven to be memory safe, to compute what the standard says, and to take a time that does not depend on the
key or the text. A program that uses `ChaCha20Poly1305` is compiled with that C in it, and so carries code
under the MIT licence of HACL\*, whose text is in every file of it and in the C that `sg emit-c` writes; a
program that does not use it carries none of it. A program run with `sg file.sg` builds the same C when it starts,
with the C compiler `sg build` uses. A program built with `--freestanding` has no `ChaCha20Poly1305`: that C
is written over C's library.
