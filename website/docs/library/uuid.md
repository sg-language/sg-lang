---
title: UUIDs
description: Uuid, an identifier of RFC 9562 made anywhere, as a version 7 that sorts by when it was made or a version 4 of random bits.
sidebar_position: 7.2
---

# UUIDs

A `Uuid` is a name of 128 bits for a thing, made where the thing is made, by any process on any machine, with no
counter to ask: the key of a row made before the row reaches the database, the id of an order, of a message on a
queue, of an upload. It is a UUID of RFC 9562, held in 16 bytes, copied, and seen with no `use`, as `DateTime` is.
It has no zero value: a field of type `Uuid` is given in every literal, and one that may be missing is a `Uuid?`.

## Making a `Uuid`

Each version is made by its name; there is no `Uuid.new()`, whose version a later release could change.

| Signature | What it does |
|---|---|
| `Uuid Uuid.newV7()` | A version 7: the milliseconds since 1970 in its first 48 bits, then the fraction of that millisecond, then 62 random bits of the system. An id made later sorts later, so a database index takes it at its end, as it takes a counter: the key of a row |
| `Uuid Uuid.newV4()` | A version 4: 122 random bits of the system. It says nothing of when it was made |

The random bits are read from the system, as `SecureRandom`'s are, never from a generator the program seeds. The
ids of one millisecond come in the order of the clock as finely as it tells times apart (macOS reads it to the
microsecond), and those it does not tell apart in any order; that is not promised, and a clock set back makes ids
that sort before those made before it. The ids of one millisecond are close together, which is what an index
needs.

**Neither version is a secret.** RFC 9562 says a UUID must not be taken as a capability, an id whose holder may do
what it names, and a version 7 tells whoever reads it when it was made, to the millisecond. A token of a session, of
a reset or of an invitation is `SecureRandom.hexString(32)`, and an id shown to others that must not say when its
thing was made, when an account was opened, is a version 4.

## Its text, its bytes and `UuidError`

| Signature | What it does |
|---|---|
| `Result<Uuid, UuidError> Uuid.parse(read string text)` | RFC 9562's text, 36 characters, its hex digits in either case; `UuidError.InvalidText(position)` names the first character that does not fit, the length of a text that stops too soon, and 36 for one that goes on |
| `Uuid Uuid.fromBytes(read byte[16] bytes)` | Any 16 bytes, in the order of the text, of any version |
| `byte[16] bytes(read this)` | Its 16 bytes in the order of its text, on every machine |
| `int version(read this)` | The number its 4 bits of version hold: 4 or 7 for those made here, 0 to 15 for one read |

`print(id)` and `$"{id}"` write RFC 9562's text in small letters, and a letter after it in a `$"..."`, `{id:X}`, is
an error. `parse` reads that form alone: no braces, no `urn:uuid:` in front, no 32 digits without hyphens. A
program that is given another form takes off what is around it first, or reads 32 digits with `Hex.decode` and
gives them to `fromBytes`.

## Equal and in order

Two are equal when their bytes are, and ordered by their bytes from the first, as unsigned numbers: the order of
their text, of PostgreSQL's `uuid`, and of the milliseconds of a version 7. `<`, `compare`, `sort`, a key of a
`HashMap` and an item of a `HashSet` all go by that.

```sg
void main() {
    // The examples of RFC 9562's appendix A, a version 7 and a version 4.
    var seven = Uuid.parse("017F22E2-79B0-7CC3-98C4-DC0C0C07398F") ?? panic("not a UUID")
    var four = Uuid.parse("919108f7-52d1-4320-9bac-f847db4148a8") ?? panic("not a UUID")
    print($"{seven} is a version {seven.version()}")
    print(seven.bytes())
    print(Uuid.fromBytes(seven.bytes()) == seven)
    print(seven < four)

    match Uuid.parse("{017f22e2-79b0-7cc3-98c4-dc0c0c07398f}") {
        Ok(id) => print(id)
        Error(e) => print(e)
    }

    var order = Uuid.newV7()
    var later = Uuid.newV7()
    print($"{order.version()} {later.version()} {order != later}")
}
```

It prints:

```text
017f22e2-79b0-7cc3-98c4-dc0c0c07398f is a version 7
[1, 127, 34, 226, 121, 176, 124, 195, 152, 196, 220, 12, 12, 7, 57, 143]
true
true
InvalidText(0)
7 7 true
```

## In JSON and in a database

A `Uuid` is a kind of its own for every format. JSON writes it as a string of its text and reads it from one in
either case; any other string, a number or a `null` where a `Uuid` is asked for is told at its place,
`$.order: must be a UUID`. A `Uuid` given to a [`SqlText`](sql.md) is a `DbValue.Uuid`, which a database with a UUID
of its own, PostgreSQL's `uuid`, keeps in its 16 bytes. A column is read as one with `get<Uuid>(i)` from a
`DbValue.Uuid`, from a text in either case, and from 16 bytes in the order of the text.

SQLite has no UUID of its own: the SQLite of the examples keeps one as its text in small letters, as Go's packages
write one, so a column that keeps one is declared `TEXT`. What other programs wrote is read too, with two things to
know:

- **A text in capitals,** as Entity Framework writes a `Guid`, is read as its UUID, but `where id = {id}` does not
  find it: SQLite compares a text byte by byte.
- **16 bytes** are read in the order of RFC 9562, as Rust's sqlx and PostgreSQL write them. The bytes of .NET's
  `Guid.ToByteArray()`, which Microsoft.Data.Sqlite binds, have their first three groups turned around, and are
  read as another UUID with no error: nothing in 16 bytes says which order wrote them. A driver that knows its
  database was written so turns them around and gives a `DbValue.Uuid` itself.

## Not here

- Versions 1, 3, 5, 6 and 8 are not made: 1 and 6 hold a node, often the address of the network card; 3 and 5
  hash a name with MD5 and SHA-1. A UUID of every version is read and written.
- No default version, no other form of text, no second order of the bytes, no order of the ids of one millisecond
  promised, and no `Uuid.nil()`: `Uuid?` says there is none.
