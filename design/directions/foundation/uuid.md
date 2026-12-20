# A UUID, an identifier made anywhere

*A page of [the foundation](README.md) that [part 13, PostgreSQL](postgres.md#values), asks for before its slice of
values, as it asks for [`decimal`](decimal.md). That `std` gains it before that slice, as 16 bytes made by the
versions 4 and 7 of RFC 9562, was decided before this page was written ([choice
3122](../../decisions/2026-12-08.md#uuid-decimal-and-reaching-postgresql)). Written on 9 December 2026, before any
of it is built. The rest of it is gone over together before the slice that builds it; the proposals are numbered on
this page, and get the numbers of choices then. A proposal that says what 3122 decided is marked where it stands.*

*Decided and built on 20 December 2026, both slices in one pull request ([choices 3904 to
3915](../../decisions/2026-12-20.md#a-uuid-an-identifier-made-anywhere)): the nine proposals as written, but for
the two marked where they stand, with how SQLite keeps one and how 16 bytes are read.*

**On this page:** [What it is for](#what-it-is-for) · [Where SG stands](#where-sg-stands) ·
[How others do it](#how-others-do-it) · [The type](#the-type) · [Making one](#making-one) ·
[Its text and its bytes](#its-text-and-its-bytes) · [Equal and in order](#equal-and-in-order) ·
[Read and written by the foundation](#read-and-written-by-the-foundation) · [Not taken](#not-taken) ·
[What grows without breaking](#what-grows-without-breaking) ·
[What the language gains](#what-the-language-gains) · [What it costs](#what-it-costs-and-how-it-is-measured) ·
[The slices](#the-slices)

## What it is for

A UUID is 128 bits that name a thing, made where the thing is made, by any process on any machine, with no counter
to ask: the key of a row made before the row reaches the database, the id of an order in an API, of a message on a
queue, of an upload. RFC 9562 (May 2024, in place of RFC 4122) sets its layout, its text,
`01a25a23-7d48-7c41-9a07-5e1f3b8d2c64`, and eight versions, of which programs now make two:

| Version | What its 128 bits hold | What it is for |
|---|---|---|
| 4 | 122 random bits, beside the six of its version and its variant | A name that says nothing of the thing it names |
| 7 | The milliseconds since 1970 in its first 48 bits, then 74 random bits | A key of a row: an id made later sorts later, so an index takes it at its end, as it takes a counter, where a version 4 lands anywhere in it |

PostgreSQL keeps one as `uuid`, in 16 bytes, and most APIs pass one as its text. [The driver of
PostgreSQL](postgres.md#values) reads a `uuid` as a `Uuid`, which is why the type comes before the driver's values.

## Where SG stands

- **No type.** A program keeps a UUID as `byte[16]` or as a `string`, fills the bytes from `SecureRandom.fill`, sets
  the bits of the version by hand, and writes them with `Hex`.
- **The random bytes of the system** are `SecureRandom`'s, read from the system on every call and never an error
  ([the system's random bytes](../../rules/library.md#the-system-s-random-bytes)): `arc4random_buf` on macOS,
  `ProcessPrng` on Windows, `getrandom` on Linux. `Random`, seeded by the program, gives the same numbers again,
  which an identifier must not.
- **The clock:** `DateTime.now()` gives the nanoseconds since 1970 of the system's clock, which can be set, and can
  go back.
- **[The model of `fields.md`](fields.md#the-model)** sees a type of `std` with a text of its own through that text,
  or through a number in a format of bytes (its proposal 4); it has no kind for an identifier.

## How others do it

| | The type | What it makes | What was taken back, or stays |
|---|---|---|---|
| .NET | `Guid`, 16 bytes | `Guid.NewGuid()`, version 4; `Guid.CreateVersion7()` since .NET 9 | `ToByteArray()` gives the first three groups of the text in little-endian order, so its bytes are not those every other system writes; .NET 8 added `ToByteArray(bool bigEndian)`. SQL Server's `uniqueidentifier` orders the groups of bytes from the right, so a version 7 is in no order there |
| Java | `java.util.UUID`, two `long`s | `randomUUID()`, version 4; version 7 since Java 26 | `compareTo` compares the two halves as signed numbers, so its order is not that of the bytes, of the text or of a database; the fix was refused for the programs that rely on it (JDK-7025832), and is asked for again |
| Go | None until Go 1.27; then `uuid.UUID`, a `[16]byte` | `NewV4`, `NewV7`, and `New`, "at this time" the same as `NewV4`; versions 3 and 5 left out as "cryptographically broken" | Programs took `github.com/google/uuid` and others for years, each with a type of its own; the new `Parse` takes four forms of text to meet them |
| Python | `uuid.UUID` | `uuid4()`; `uuid7()`, with `uuid6()` and `uuid8()`, since 3.14 | |
| Rust | None in its library; the crate `uuid` | `Uuid::new_v4()`, `Uuid::now_v7()` | Seen by serde as its text in a format people read and as 16 bytes in a format of bytes: no kind of its own in the model |
| PostgreSQL | `uuid`, 16 bytes, ordered by its bytes | `gen_random_uuid()`; `uuidv7()` since 18, whose 12 bits after the milliseconds count a fraction of one, so that the ids of one connection come in order | |
| MySQL | None: `BINARY(16)` | `UUID()`, version 1; `UUID_TO_BIN(id, 1)` moves its time to the front | Version 1 puts the lowest bits of its time first, so its ids land anywhere in an index; RFC 9562 added version 6, the same with its time in order, and version 7 |

What SG takes from them, by what they had to take back ([choice
3146](../../decisions/2026-12-08.md#growing-without-breaking)):

- **The bytes in the order of the text, on every machine,** one order and no second (.NET's `ToByteArray`).
- **In order by its bytes, as unsigned numbers:** the order of its text, of PostgreSQL's `uuid` and of the time of a
  version 7, where Java's signed halves cannot be mended now.
- **Each version by its name, and no default** that a later version may change (Go's `New`, "at this time").
- **One type, in `std` from the start,** before programs each take another (Go's years of packages, whose forms of
  text its `Parse` now takes).
- **A kind of its own in the model,** so that a format of bytes and a database keep it as a UUID (Rust's crate, seen
  as a text or as bytes).

## The type

1. **`Uuid` is a struct of `std`, 16 bytes, copied.** *Decided before this page was written ([choice
   3122](../../decisions/2026-12-08.md#uuid-decimal-and-reaching-postgresql)): 16 bytes, made by the versions 4 and
   7 of RFC 9562.* It is `ICopyable`, `IEquatable`, `IHashable`, `IComparable` and `IFormattable`, as `DateTime` is,
   and allocates nothing. Its fields are `std`'s own, so it has no zero value ([the zero value of each
   type](../../decisions/2026-12-08.md#the-zero-value-of-each-type)): a field of type `Uuid` is given in every
   literal, and one that may be missing is a `Uuid?`.

## Making one

2. **`Uuid.newV4()` and `Uuid.newV7()`, each by its version:**

   ```sg
   var order = Order { id = Uuid.newV7(), customer = customer.id, lines = lines }   // a key: sorts by when
   var upload = Uuid.newV4()                                                         // says nothing of when
   ```

   A version 4 is 122 bits of the system's random bytes and the six bits of its version and variant. A version 7 is
   the milliseconds of `DateTime.now()` in its first 48 bits, which hold them until the year 10889, then its
   version, 74 random bits and its variant. The random bits come from the system, as `SecureRandom`'s do, and never
   from a generator seeded in the program: RFC 9562 asks for a generator fit for cryptography, so that no one
   guesses the next id from the last, and no two processes started from one image make the same ids. There is no
   `new()`: Go's `New` is version 4 "at this time", a default a later version may change under every program that
   took it.

3. **The ids made in one millisecond are in no order among themselves.** RFC 9562 lets a version 7 spend its random
   bits on a counter or on a finer clock, so that each id sorts after the one before (its section 6.2), and
   PostgreSQL 18's `uuidv7()` counts a fraction of a millisecond for each connection. A counter for the whole
   program would be one word written by every task of every thread for each id, where an index needs the ids of one
   millisecond on one page, which they are, in any order. The clock of the system can be set back, and a version 7
   made after it sorts before those made before it. A program that needs either promise keeps a generator of its own
   ([below](#what-grows-without-breaking)). *Decided with more (choice 3906): the 12 bits after the milliseconds hold
   the fraction of the millisecond, RFC 9562's method 3 as PostgreSQL 18 has it, read with the milliseconds and
   shared with nothing, so the ids of one millisecond come in the order of the clock as finely as it tells times
   apart, macOS's to the microsecond; still no promise, and 62 random bits are left.*

4. **Neither version is a secret.** RFC 9562 says a UUID must not be taken as a capability, an id whose holder may
   do what it names, and a version 7 tells whoever reads it when it was made, to the millisecond. A token of a
   session, of a reset or of an invitation is made by `SecureRandom`, never a `Uuid`, and an id shown to others that
   must not say when its thing was made (when an account was opened) is a version 4. The page of `Uuid` in the
   library says so, and `std` makes none of its own tokens from one.

## Its text and its bytes

5. **Its text is RFC 9562's: 36 characters, written in small letters, read in either case.** `$"{id}"` and
   `print(id)` write `01a25a23-7d48-7c41-9a07-5e1f3b8d2c64`, and `Uuid.parse(text)` reads it back as a
   `Result<Uuid, UuidError>`, an open union whose `InvalidText(nint position)` names the first character that does
   not fit, as `DateError` does for a date. Only that form is read: no braces, no `urn:uuid:` in front, no 32 digits
   without hyphens. Go's `Parse` takes four forms to meet the packages before it, .NET's five, Python's hyphens
   anywhere; one form is one thing to check, and a program that reads another takes off what is around it first, or
   reads 32 digits with `Hex.decode` and `Uuid.fromBytes`. A letter after a `Uuid` in a `$"..."` (`{id:X}`) is an
   error, as any letter that does not fit its value is ([the letters](../../rules/text.md#the-letters)).

6. **Its bytes are in the order of its text, on every machine:** `id.bytes()` gives a `byte[16]`, and
   `Uuid.fromBytes(read byte[16] bytes)` takes any 16, since a UUID read from outside may be of any version, the nil
   UUID among them. `id.version()` gives the number its version bits hold. .NET's `ToByteArray()` gives the first
   three groups in little-endian order, and .NET 8 added `ToByteArray(bool bigEndian)` to give the order of the
   text; a `Uuid` has that one alone.

## Equal and in order

7. **Two are equal when their bytes are, and ordered by their bytes from the first, as unsigned numbers:** the order
   of their text, of PostgreSQL's `uuid` and, for a version 7, of the milliseconds it was made in. `==` and
   `compare` are two compares of 64 bits, and the hash is that of the 16 bytes. Java's `compareTo`, signed, cannot
   change its order now.

## Read and written by the foundation

8. **A `Uuid` is a kind of its own in the model of `fields.md`, a uuid** ([`fields.md`, proposal
   15](fields.md#kinds-of-their-own)). A format of text writes its text, JSON as a string, and reads it back, a text
   in another form being an error at its place (`$.order: must be a UUID`); a format of bytes writes what it has for
   one, PostgreSQL's `uuid` in 16 bytes, CBOR its tag 37, and 16 bytes where it has nothing. Seen as bytes, as serde
   sees one, a driver could not tell it from a `bytea`, and would send it as one or leave the database to guess.

9. **Wherever the foundation reads a value, it reads a `Uuid`:** a parameter of a command made from a template
   ([`template.md`, proposal 12](template.md#the-five-of-std)), sent as a `uuid`; a column, `getUuid(i)`, and
   `DbValue.Uuid` ([`sql.md`, proposals 7 and 11](sql.md#reading-rows)); a field of the struct an endpoint takes
   from its route or its query ([part 7, proposal 7](http-routing.md#what-an-endpoint-asks-for)), so `/orders/{id}`
   with a field `Uuid id` answers 400 for a text that is not one, naming `"parameter": "id"`; a setting, a body, a
   field of a line of the log. *Decided without the route (choice 3912): routing left `std` (choice 3838), and a
   package of routing reads a `Uuid` through the model. A column is read with `get<Uuid>(i)`, from a `Uuid`, a text
   in either case or 16 bytes in the order of the text; the SQLite of the example keeps its text in small letters
   (choices 3913 and 3914).*

## Not taken

- **Versions 1, 3, 5, 6 and 8 made by `std`.** Versions 1 and 6 hold a node, often the address of the machine's
  network card; 3 and 5 hash a name with MD5 and SHA-1, which Go left out as "cryptographically broken"; 8 is a
  program's own layout, which `fromBytes` makes. A UUID of every version is read and written.
- **A default version** (Go's `New`, .NET's `NewGuid`).
- **Other forms of text,** read (braces, `urn:uuid:`, no hyphens) or written (capital letters, braces).
- **A second order of the bytes** (.NET's `ToByteArray()`).
- **A strict order of the ids of one millisecond** for the whole program (proposal 3).
- **The nil UUID and the largest as values of their own:** `Uuid?` says there is none, and one read from outside is
  a `Uuid` as any other.
- **A `Uuid` as a token** (proposal 4).

## What grows without breaking

- **A generator a program keeps,** in its state and lent where ids are made, that orders the ids it makes within one
  millisecond and through a clock set back, by RFC 9562's counter or finer clock: a type beside `Uuid`, with no
  state shared by every task.
- **Ids made from a name,** one name giving one id: version 5, or a version 8 of SHA-256 as RFC 9562 shows one, from
  a namespace and a name.
- **A version 7 of a given moment,** for old rows brought in and for tests, and the moment of one read back, which
  Go left out of its first version too.
- **Another form of text read by `parse`,** each a text that was an error, so that a program that took the error
  gets a `Uuid` instead.
- **`Uuid.nil()` and `Uuid.max()`,** should programs ask for them.
- **The text of a `Uuid` written in the program and checked when it is compiled,** should tests need ids that are
  known.

## What the language gains

Nothing: `Uuid` is a struct of `std`, written in SG. The model of `fields.md` gains its kind ([its proposal
15](fields.md#kinds-of-their-own)).

## What it costs, and how it is measured

- **Made:** a version 4 is 16 bytes of the system and two masks, a version 7 a reading of the clock as well. The
  bytes of the system cost a call into the kernel for each id on Linux, which glibc 2.41 makes in the process on
  Linux 6.11 and later. Measured on 10 million of each against .NET's `NewGuid` and `CreateVersion7`, Go's `NewV4`
  and `NewV7`, and Rust's crate `uuid`; if the call to the system is what loses, a buffer of its bytes for each
  thread is looked at with [`crypto.md`](crypto.md).
- **Its text:** 10 million written and read, with nothing allocated to write one, against the same.
- **Equal, in order and hashed:** two words; measured on a `HashSet<Uuid>` of a million and a sort of a million.
- **In a database and in JSON:** with the parts that read them, and at the end in [`benchmarks.md`](benchmarks.md).

## The slices

1. **The type:** `Uuid`, `newV4`, `newV7`, `parse` and `UuidError`, its text, `bytes`, `fromBytes`, `version`,
   equality, order and hash, written in SG; tested on the examples of RFC 9562's appendix and on a million ids, each
   of its version and variant, no two alike, those of version 7 in the order of the clock; the page of the library
   on the site, `sg help`, and the page from Rust to SG (the crate `uuid`).
2. **Its kind,** with the slice of [`fields.md`](fields.md#the-slices) that builds the model, or after it if `Uuid`
   comes later; the driver of PostgreSQL sends and reads it in [its slice of values](postgres.md#the-slices).

Each slice is tested interpreted and compiled, under the sanitizers, and measured before and after, the two taken in
turns.
