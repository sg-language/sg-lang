---
title: SHA-2, HMAC and HKDF
description: Sha256, Sha384 and Sha512, Hmac and HmacSha256, Hkdf and Bytes.equalInConstantTime, the hashes, the keyed tag and the keys made from a secret of the standards.
sidebar_position: 11
---

# SHA-2, HMAC and HKDF

`Sha256`, `Sha384` and `Sha512` compute the SHA-2 hashes of FIPS 180-4: 32, 48 or 64 bytes that change
completely when one byte of the input changes, and that nobody knows how to match with other bytes. A program
uses one to tell whether a file is the one it expects, to name content by what it holds, or to check a
download against the hash its site gives. `Hmac` is HMAC (RFC 2104) over each of the three: a hash under a
secret key, the tag that shows a message comes from someone who holds the key and was not changed on the way;
webhooks, signed cookies and JWTs with `HS256`, `HS384` and `HS512` are checked with it. `Hkdf` is HKDF (RFC
5869): the keys a program makes from one secret, a key for each purpose. All are written in SG in `std.hash`,
inside the module `std`.

A message is sealed under a key with [`ChaCha20Poly1305`, `Aes128Gcm` or `Aes256Gcm`](./crypto.md), and
signed with [`PrivateKey`](./signatures.md), and a connection is sealed with [TLS](./tls.md). Hashes of passwords
do not come with the language yet: until they do, they are reached through a C library that is looked after for
that (libsodium), behind a module whose users write no `unsafe`.
A password is never stored as a hash of SHA-2: that takes a hash made slow on purpose, such as Argon2 from
libsodium.

| Signature | What it does |
|---|---|
| `byte[32] Sha256.of(read byte[] data)` | The SHA-256 of all the bytes at once |
| `byte[48] Sha384.of(read byte[] data)` | The SHA-384 of all the bytes at once |
| `byte[64] Sha512.of(read byte[] data)` | The SHA-512 of all the bytes at once |
| `Sha256 Sha256()`, `Sha384 Sha384()`, `Sha512 Sha512()` | A hash of no bytes yet, to take them in piece by piece |
| `void h.update(read byte[] data)` | Takes in more bytes |
| `byte[32] h.finish()` | The hash of the bytes taken in so far, 48 bytes of a `Sha384` and 64 of a `Sha512`; the hash itself does not change, and more bytes may be taken in after it |
| `byte[32] Hmac.sha256(read byte[] key, read byte[] data)` | The HMAC-SHA-256 of `data` under `key`; a key longer than 64 bytes is hashed first, as the RFC says |
| `byte[48] Hmac.sha384(read byte[] key, read byte[] data)` | The HMAC-SHA-384; a key longer than 128 bytes is hashed first |
| `byte[64] Hmac.sha512(read byte[] key, read byte[] data)` | The HMAC-SHA-512; a key longer than 128 bytes is hashed first |
| `HmacSha256 HmacSha256(read byte[] key)`, `HmacSha384 HmacSha384(read byte[] key)`, `HmacSha512 HmacSha512(read byte[] key)` | A key taken in once, for many texts |
| `byte[32] signer.of(read byte[] data)` | The tag of `data` under that key, what `Hmac.sha256` gives; 48 bytes of an `HmacSha384` and 64 of an `HmacSha512` |
| `void Hkdf.sha256(read byte[] secret, read byte[] salt, read byte[] info, ref byte[] target)` | Fills `target` with bytes made from the secret, the salt and the text that says what they are for; `Hkdf.sha384` and `Hkdf.sha512` do the same with their hash |
| `byte[32] Hkdf.sha256Extract(read byte[] salt, read byte[] secret)` | The first step alone: a key of the length of the hash; `sha384Extract` gives 48 bytes and `sha512Extract` 64 |
| `void Hkdf.sha256Expand(read byte[] key, read byte[] info, ref byte[] target)` | The second step alone: fills `target` from such a key; `sha384Expand` and `sha512Expand` likewise |
| `bool Bytes.equalInConstantTime(read byte[] a, read byte[] b)` | Whether `a` and `b` hold the same bytes, in a time that depends only on their length |

`Sha256.of` and the pieces give the same hash however the bytes are cut. `Hex.encode` writes it as text:

```sg
void main() {
    var hash = Sha256.of("abc".asBytes())
    print(Hex.encode(hash))

    var h = Sha256()
    h.update("a".asBytes())
    h.update("bc".asBytes())
    var same = h.finish()
    print(Hex.encode(same))
}
```

It prints:

```text
ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
```

`Sha384` and `Sha512` are used the same way, and give 48 and 64 bytes:

```sg
void main() {
    var data = "abc".asBytes()
    var short = Sha384.of(data)
    var long = Sha512.of(data)
    print(Hex.encode(short))
    print(Hex.encode(long))
}
```

It prints:

```text
cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7
ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f
```

A file is hashed a block at a time, so that it never has to be in memory whole. `readSome` fills the start
of the buffer and gives how many bytes it put there, 0 at the end of the file:

```sg
Result<string, IoError> hashOf(read string path) {
    var reader = try File.open(path)
    var buffer = byte[65536]
    var h = Sha256()
    while true {
        var count = try reader.readSome(ref buffer)
        if count == 0 {
            break
        }
        h.update(buffer[0..count])
    }
    var hash = h.finish()
    return Ok(Hex.encode(hash))
}

Result<void, IoError> main() {
    try File.writeText("abc.txt", "abc")
    print(try hashOf("abc.txt"))
    try File.delete("abc.txt")
    return Ok()
}
```

It prints:

```text
ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
```

## Checking a tag

The one who sends a message computes its tag with the key they share with the receiver; the receiver
computes it again and compares. The comparison is `Bytes.equalInConstantTime`, never `==`: `==` stops at the
first byte that differs, so the time it takes tells someone who sends guesses how many of their first bytes
were right, and they can find a valid tag byte by byte. `equalInConstantTime` goes over every byte whatever
they hold (two lengths that differ give `false` at once: a length is not the secret).

```sg
void main() {
    var key = "a key both sides hold".asBytes()
    var message = "amount=100&to=alice".asBytes()
    var tag = Hmac.sha256(key, message)

    var received = Hmac.sha256(key, message)
    print(Bytes.equalInConstantTime(tag, received))

    var forged = Hmac.sha256(key, "amount=900&to=alice".asBytes())
    print(Bytes.equalInConstantTime(tag, forged))
}
```

It prints:

```text
true
false
```

A program that signs or checks many texts under one key keeps the key: `HmacSha256(key)` takes it in once, where
`Hmac.sha256` does so in each call, and `of` gives the tag of a text. For a text of up to 55 bytes that is half
of the work; for one of many kilobytes it hardly counts. The kept key is not copied, is printed as `***`, and is
wiped where it ends.

```sg
void main() {
    var signer = HmacSha256("a key both sides hold".asBytes())
    for message in (List<string> { "amount=100&to=alice", "amount=5&to=bob" }) {
        var tag = signer.of(message.asBytes())
        print($"{message}: {Hex.encode(tag[..8])}...")
    }
    print(signer)
}
```

It prints:

```text
amount=100&to=alice: 8f7a986a127a3d3f...
amount=5&to=bob: ad39f4cc3457e4b9...
***
```

## Keys made from a secret

Two sides that share one secret (what a key exchange gave them, a key from a setting) need more than one
key: one for each direction, one for each purpose. `Hkdf.sha256` makes them. It takes the secret, a salt
that need not be secret and may be empty, and a text that says what the key is for, and fills the target
with as many bytes as it has. Another text gives bytes that tell nothing of the first ones.

```sg
void main() {
    var secret = "what both sides worked out".asBytes()
    var salt = "the two random values of this connection".asBytes()

    var toServer = byte[32]
    var toClient = byte[32]
    Hkdf.sha256(secret, salt, "client to server".asBytes(), ref toServer)
    Hkdf.sha256(secret, salt, "server to client".asBytes(), ref toClient)
    print(Hex.encode(toServer))
    print(Hex.encode(toClient))

    // The two steps, for a protocol that names them: one key from the secret, then keys from it.
    var key = Hkdf.sha256Extract(salt, secret)
    var again = byte[32]
    Hkdf.sha256Expand(key, "client to server".asBytes(), ref again)
    print(Bytes.equalInConstantTime(toServer, again))

    // A key that is not needed any more is wiped: zeros the C compiler keeps.
    Memory.zeroSecurely(ref key)
    Memory.zeroSecurely(ref toServer)
    Memory.zeroSecurely(ref toClient)
    Memory.zeroSecurely(ref again)
}
```

It prints:

```text
380efa0320906219885a93b36dad98523acaa5dc8af5af6fbbf900c490b07ada
82e5567f66a3f0e89572bcdb5dfea8cdcaa0a66d86ceab360344033ab2d804a4
true
```

HKDF makes at most 255 hashes: 8,160 bytes with SHA-256, 12,240 with SHA-384 and 16,320 with SHA-512. A
longer target is a mistake in the program, and a panic. The secret is not a password: a password takes a
hash made slow on purpose.

`Hmac` and `Hkdf` wipe what they make from a key on the way (the key padded to a block, the inner hash, the
key of the first step) before they return, and `HmacSha256`, `HmacSha384` and `HmacSha512` where they end. The keys a program holds are its own to wipe, with
`Memory.zeroSecurely`.

## The processor's own instructions

A compiled program uses the processor's SHA instructions where it has them. For SHA-384 and SHA-512 those are
the ones of ARM64; on x86-64 it uses the processor's wide registers (AVX2) in their place. The hash is the same
either way. Run by the interpreter, `sg program.sg`, a program has its blocks hashed by the interpreter's own
code, which asks for no such instructions.
