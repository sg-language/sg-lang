---
title: Hex, Base64 and percent
description: Hex, Base64 and the percent-encoding of URLs, bytes written as text and read back, strictly; and the model every format implements.
sidebar_position: 21
---

# Hex, Base64 and percent

Bytes go into text, a URL, a header or a file of settings as hex or as Base64 (RFC 4648), and come back out
the same; a URL carries what its characters cannot as `%` and two hex digits (RFC 3986). All three are
written in SG in `std.encoding`, inside the module `std`: a program names their types with no `use` line.
The same module holds the model every format implements, through which a value of a type that names `IEncodable`
is written ([Writing a value into a format](#writing-a-value-into-a-format)), and one that names `IDecodable` is read
back ([Reading a value from a format](#reading-a-value-from-a-format)).

Reading is strict. A space, a line break, a character of another alphabet, padding where it cannot be, or bits
left over beyond the last byte is an error with its place, never skipped: two programs cannot read one text as
two different sets of bytes, and each set of bytes has one text only. A text with line breaks in it is read
after they are taken out (`text.replaceAll("\n", "")`).

## `Hex`

| Signature | What it does |
|---|---|
| `string Hex.encode(read byte[] data)` | Two lower-case digits for each byte |
| `void Hex.encodeInto(ref string target, read byte[] data)` | The same digits written at the end of `target`, with no new text made |
| `Result<List<byte>, EncodingError> Hex.decode(read string text)` | The bytes of the digits, upper or lower case |
| `Result<void, EncodingError> Hex.decodeInto(ref List<byte> target, read string text)` | The same bytes added at the end of `target`; a text that is not hex leaves it as it was |

## `Base64`

| Signature | What it does |
|---|---|
| `string Base64.encode(read byte[] data)` | The standard alphabet (`+`, `/`), padded with `=` to a multiple of four |
| `string Base64.encodeUrl(read byte[] data)` | The alphabet safe in a URL or a file name (`-`, `_`), without padding |
| `Result<List<byte>, EncodingError> Base64.decode(read string text)` | The bytes of a padded text in the standard alphabet |
| `Result<List<byte>, EncodingError> Base64.decodeUrl(read string text)` | The bytes of an unpadded text in the URL alphabet |
| `void Base64.encodeInto(ref string target, read byte[] data)`, `encodeUrlInto` | The digits of `encode` or `encodeUrl` written at the end of `target` |
| `Result<void, EncodingError> Base64.decodeInto(ref List<byte> target, read string text)`, `decodeUrlInto` | The bytes of `decode` or `decodeUrl` added at the end of `target`; a text that cannot be read leaves it as it was |

## `Percent`

| Signature | What it does |
|---|---|
| `string Percent.encode(read byte[] data)` | Each byte that is not unreserved (`A`-`Z`, `a`-`z`, `0`-`9`, `-`, `.`, `_`, `~`) as `%` and two upper-case digits |
| `void Percent.encodeInto(ref string target, read byte[] data)` | The same text written at the end of `target` |
| `Result<List<byte>, EncodingError> Percent.decode(read string text)` | The bytes of the text, each `%` and two digits, upper or lower case, taken as the byte they write |
| `Result<void, EncodingError> Percent.decodeInto(ref List<byte> target, read string text)` | The same bytes added at the end of `target`; a text that cannot be read leaves it as it was |

What is decoded is bytes, not text: `%FF` is a byte a URL may hold that UTF-8 never writes, and
`string.fromUtf8` makes text of the bytes where the program wants text. A `+` stays a `+`, as it is in a
path; it is a space only in a form. A `%` without two hex digits after it is `InvalidCharacter` at the first
that is not one, or at the `%` when the text ends before them. `encode` encodes `/` too, so a path is encoded
a segment at a time.

```sg
void main() {
    print(Percent.encode("a b/ç".asBytes()))
    var bytes = Percent.decode("caf%C3%A9%20au+lait") ?? List<byte>()
    print(string.fromUtf8(bytes) ?? "not UTF-8")
    match Percent.decode("100%") {
        Ok(_) => print("read")
        Error(InvalidCharacter(at)) => print($"no digits after the % at {at}")
        Error(InvalidLength) => print("a length")
        Error(cause) => print(cause)
    }
}
```

It prints:

```text
a%20b%2F%C3%A7
café au+lait
no digits after the % at 3
```

## `EncodingError`

| Variant | When |
|---|---|
| `InvalidCharacter(long position)` | A byte that is not of the alphabet, padding where it cannot be, or bits left beyond the last byte: its place, counted in bytes from the start |
| `InvalidLength` | A length the encoding never writes: an odd count of hex digits, a padded text whose length is not a multiple of four, an unpadded one with a lone character at its end |

A text goes in lent, as any text given where a `read string` is taken; one that a call has just made is lent the
same way:

```sg
void main() {
    var message = "Hi, SG!"
    var hex = Hex.encode(message.asBytes())
    var standard = Base64.encode(message.asBytes())
    var url = Base64.encodeUrl(message.asBytes())
    print(hex)
    print(standard)
    print(url)
    var back = Base64.decode(standard) ?? List<byte>()
    print(string.fromUtf8(back) ?? "")
    var id = "user-"
    Hex.encodeInto(ref id, byte[4] { 0xDE, 0xAD, 0xBE, 0xEF })
    print(id)
}
```

It prints:

```text
48692c20534721
SGksIFNHIQ==
SGksIFNHIQ
Hi, SG!
user-deadbeef
```

A text that does not read back says where:

```sg
void check(read string text) {
    match Base64.decode(text) {
        Ok(bytes) => print($"{text}: {bytes.length()} bytes")
        Error(InvalidCharacter(at)) => print($"{text}: not Base64 at {at}")
        Error(InvalidLength) => print($"{text}: not a length Base64 has")
        Error(cause) => print($"{text}: {cause}")
    }
}

void main() {
    check("SGVsbG8=")
    check("SGVs bG8")
    check("SGVsbG8")
    check("SGVsbG9=")
}
```

It prints:

```text
SGVsbG8=: 5 bytes
SGVs bG8: not Base64 at 4
SGVsbG8: not a length Base64 has
SGVsbG9=: not Base64 at 6
```

`SGVsbG9=` has a digit whose last bits are not zero: it would read as the same five bytes as `SGVsbG8=`, so it
is refused.

## Many values, one buffer

`encode` and `decode` make a new text or list for each call. A program that writes or reads many values keeps
one and gives it to the forms that end in `Into`, clearing it in between: nothing is made for each value.

```sg
void main() {
    var text = string.withCapacity(64)
    var bytes = List<byte>.withCapacity(48)
    for word in (List<string> { "one", "two", "three" }) {
        text.clear()
        Base64.encodeUrlInto(ref text, word.asBytes())
        bytes.clear()
        match Base64.decodeUrlInto(ref bytes, text) {
            Ok => print($"{word} -> {text} -> {bytes.length()} bytes")
            Error(cause) => print(cause)
        }
    }
}
```

It prints:

```text
one -> b25l -> 3 bytes
two -> dHdv -> 3 bytes
three -> dGhyZWU -> 5 bytes
```

## Writing a value into a format

A struct, a union or an enum that names [`IEncodable`](../../words/interface.md) is written into a format field by
field. The value tells an encoder what it holds, a struct its fields by name, an enum its variant, a list its
items, and the encoder writes that its own way. The compiler writes the `encode` of such a type from its fields:
nothing is looked up as the program runs, and the copy of `encode` made for a format calls that format's methods
straight. A format is a type that names [`IEncoder`](#iencoder) and writes its 29 calls; the writer of
[JSON](json.md#types-of-the-program) is one. Here a format of the program shows what a value tells it:

```sg
// A format of the program's own: each value on a line, one step in for what is begun.
struct Outline : IEncoder {
    List<string> lines
    nint depth
    // The name of the field whose value comes next.
    string name

    void put(ref this, read string text) {
        var line = ""
        for _ in 0..this.depth {
            line.write("  ")
        }
        line.write(this.name)
        line.write(text)
        this.name.clear()
        this.lines.add(line)
    }

    public bool readable(read this) { return true }
    public bool stopped(read this) { return false }
    public void writeNull(ref this) { this.put("null") }
    public void writeNotNull(ref this) {}
    public void writeBool(ref this, bool value) { this.put($"bool {value}".toString()) }
    public void writeSbyte(ref this, sbyte value) { this.put($"sbyte {value}".toString()) }
    public void writeByte(ref this, byte value) { this.put($"byte {value}".toString()) }
    public void writeShort(ref this, short value) { this.put($"short {value}".toString()) }
    public void writeUshort(ref this, ushort value) { this.put($"ushort {value}".toString()) }
    public void writeInt(ref this, int value) { this.put($"int {value}".toString()) }
    public void writeUint(ref this, uint value) { this.put($"uint {value}".toString()) }
    public void writeLong(ref this, long value) { this.put($"long {value}".toString()) }
    public void writeUlong(ref this, ulong value) { this.put($"ulong {value}".toString()) }
    public void writeFloat(ref this, float value) { this.put($"float {value}".toString()) }
    public void writeDouble(ref this, double value) { this.put($"double {value}".toString()) }
    public void writeChar(ref this, char value) { this.put($"char {value}".toString()) }
    public void writeString(ref this, read string value) { this.put($"string \"{value}\"".toString()) }
    public void writeBytes(ref this, read byte[] value) { this.put($"bytes {value}".toString()) }
    public void writeSpecial(ref this, read SpecialValue value) { this.put($"special {value}".toString()) }

    public void beginList(ref this, nint count) {
        this.put($"list of {count}:".toString())
        this.depth += 1
    }

    public void endList(ref this) { this.depth -= 1 }

    public void beginMap(ref this, nint count) {
        this.put($"map of {count}:".toString())
        this.depth += 1
    }

    public void endMap(ref this) { this.depth -= 1 }

    public void beginStruct(ref this, read TypeNames names) {
        this.put($"{names.typeName()}:".toString())
        this.depth += 1
    }

    // The name of each field as a format of the web would write it, in snake_case.
    public void field(ref this, read TypeNames names, nint index) { this.name = $"{names.name(index, NameCase.Snake)} = ".toString() }
    public void endStruct(ref this) { this.depth -= 1 }

    public void writeVariant(ref this, read TypeNames names, nint index) {
        this.put($"{names.typeName()}.{names.name(index, NameCase.AsWritten)}, number {names.number(index)}".toString())
    }

    public void beginVariant(ref this, read TypeNames names, nint index) {
        this.put($"{names.typeName()}.{names.name(index, NameCase.AsWritten)}:".toString())
        this.depth += 1
    }

    public void endVariant(ref this) { this.depth -= 1 }
}

enum Status : IEncodable {
    Open
    PaidLate
}

union Payment : IEncodable {
    Card(string lastDigits)
    Cash
}

struct Line : IEncodable {
    string product
    int count
}

struct Order : IEncodable {
    long id
    // Its name in every format, whatever the case.
    string customerName as "customer"
    List<Line> lines
    Status status
    Payment payment
    string? note
    // Neither written nor read.
    skip string draft = ""
}

void main() {
    var order = Order {
        id = 7,
        customerName = "Ada",
        lines = List<Line> { Line { product = "tea", count = 2 } },
        status = Status.PaidLate,
        payment = Payment.Card("4242"),
        note = null,
        draft = "call back"
    }
    var to = Outline { lines = List<string>(), depth = 0, name = "" }
    order.encode(ref to)
    for line in to.lines {
        print(line)
    }
}
```

It prints:

```text
Order:
  id = long 7
  customer = string "Ada"
  lines = list of 1:
    Line:
      product = string "tea"
      count = int 2
  status = Status.PaidLate, number 1
  payment = Payment.Card:
    last_digits = string "4242"
  note = null
```

`customerName` goes as `customer`, its name outside, and `draft` not at all: the words on a field below.

What each type tells the encoder:

| Type | What the encoder is given |
|---|---|
| `bool`, `char` | `writeBool`, `writeChar` |
| A whole number, a distinct type of one | The call of its width, `writeInt` for an `int`; an `nint` is given to `writeLong`, an `nuint` to `writeUlong` |
| `float`, `double`, a distinct type of one | `writeFloat`, `writeDouble` |
| `string` | `writeString` |
| `List<byte>`, `byte[]`, `byte[N]` | `writeBytes` |
| `List<T>`, `T[]`, `T[N]`, `HashSet<T>`, a tuple of 2 to 8 items | `beginList` with the count, each item, `endList` |
| `HashMap<K, V>`, `K` a text, a whole number, an enum or a distinct type of a whole number | `beginMap` with the count, each key and its value, `endMap` |
| `T?` | `writeNull`, or `writeNotNull` and the value |
| `T*`, `shared T` | The value it points to |
| A struct | `beginStruct` with the table of its names, `field` and the value of each field, `endStruct` |
| An enum | `writeVariant` with its table and the place of the variant |
| A `flags enum` | A list of the flags it holds, each by `writeVariant` |
| A union | `beginVariant`, then `field` and the value of each field the variant carries, `endVariant` |
| `DateTime`, `DateTimeOffset` | `writeSpecial`, with a [`SpecialValue`](#specialvalue-and-specialkind) |
| `decimal`, a distinct type of one | `writeSpecial` with `SpecialValue.Decimal`: JSON writes it as a number with its digits, `12.50`, and a format with no decimal of its own as its text |
| [`Uuid`](uuid.md) | `writeSpecial` with `SpecialValue.Uuid`: a format of text writes its text in small letters, JSON as a string |
| [`Date`](time.md#date) | `writeSpecial` with `SpecialValue.Date`: a format of text writes its text, `2026-12-20`, JSON as a string |
| [`TimeOfDay`](time.md#timeofday) | `writeSpecial` with `SpecialValue.TimeOfDay`: a format of text writes its text, `09:30:05`, JSON as a string |
| `Duration` | In a format people read (`readable`), `writeString` with its text as `format` writes it, `1.5s`; in another, `writeLong` with its nanoseconds |
| `SocketAddress` | `writeString` with its text, `127.0.0.1:8080`, in every format |

A field of another type is an error at its type, which names the field: a borrow, a function, a `weak`, `atomic` or
`locked` value, an interface as a type, a tuple of more than 8 items, a key of a map that is not one of those above, and
an `Instant`, a moment of this machine's clock, which no other machine reads: the time between two of them, a
`Duration`, is written. Every `flags enum` is `IEncodable` with nothing written. A type that writes something else
writes its own `encode`, which is `public`, since `std.encoding` calls it for a list of the type:

```sg nocheck
public void encode<E>(read this, ref E to) where E : IEncoder {
    to.beginStruct(SecretNames)
    to.field(SecretNames, 0)
    this.name.encode(ref to)
    to.endStruct()
}
```

### Words on a field

Two words on a field of a struct change what the compiler writes from the fields, for every format:

- **`as "name"`** after the name of the field gives its name outside, the same in every case a format writes:
  `string accessToken as "access_token"` is `access_token` in a format that writes snake_case and in one that writes
  the names as written alike. The name is made of ASCII letters, digits, `_`, `-`, `.`, `$` and `@`, which no format
  escapes, so `@type` and `$ref` are names too.
- **[`skip`](../../words/skip.md)** in front of a field leaves it out: it is not written, and where a value is read it
  takes its default, written or the zero value of its type. Its type need not be one a format takes, so a cache or a
  counter may stand in a type that is written and read. The text the compiler makes for `IFormattable` leaves it out
  too, so `print(user)` does not show a `skip string passwordHash`.

They are written in this order with the other words of a field: `public readonly skip align(16) Type name as "name" :
4 = value`. The names of a type are told apart in every case of [`NameCase`](#typenames-and-namecase), with a name
outside or without one, so `id` beside `ID`, both `id` in snake_case, is an error. A variant of an enum or a union and
what it carries take neither word: they are written by their names in the case the format asks for. A word that
nothing reads is an error: `as` on a type that names neither `IEncodable` nor `IDecodable`, or that writes both
members itself, and `skip` on one that writes none of `encode`, `decode` and the text of `IFormattable` from its
fields.

## Reading a value from a format

A struct, a union or an enum that names [`IDecodable`](../../words/interface.md) is read back from a format the same
way: the compiler writes its `decode`, a function of the type that asks a decoder for each part of the value in the
order the input holds it. A format is a type that names [`IDecoder`](#idecoder) and writes its 31 calls. `decode` is
called on the type, since there is no value before it is read, and gives the value or the first error:

```sg nocheck
match Order.decode(ref from) {
    Ok(order) => print(order.customerName)
    Error(code) => print($"not an order: {code}")
}
```

The fields come by their names, in any order. A field the input leaves out takes its default when it has one, is
`null` when it is a `T?`, and is `Missing` otherwise; a field given twice is `Twice`, and a member the type does not
have is passed over, or kept as `UnknownMember` by a format told to refuse it. An error that does not stop the
reading ([`stops()`](#decodeerror) is `false`) is kept and the rest of the value is read, so one pass finds every
error of an input: the decoder keeps each with the path of the value it is in, and `decode` gives the first. A type
of the language is read by its `decode` too, `int.decode(ref from)`, `List<Line>.decode(ref from)`, and so is a
type parameter whose `where` asks for `IDecodable`, `T.decode(ref from)`.

What each type asks the decoder for:

| Type | What the decoder is asked for |
|---|---|
| `bool`, `char` | `readBool`, `readChar` |
| A whole number, a distinct type of one | The call of its width, `readInt` for an `int`; an `nint` by `readLong`, an `nuint` by `readUlong`, `OutOfRange` when it does not fit |
| `float`, `double`, a distinct type of one | `readFloat`, `readDouble` |
| `string` | `readString` |
| `List<byte>`, `byte[N]` | `readBytes`; bytes of another length than a `byte[N]` holds are `WrongLength` |
| `List<T>`, `HashSet<T>`, a tuple of 2 to 8 items | `beginList`, and each item after `nextItem`; an item of a set given twice is `Twice`, a tuple of another length `WrongLength` |
| `T[N]` | A list of exactly `N` items, each read in its place; one of another length is `WrongLength` |
| `HashMap<K, V>` | `beginMap`, and each key and its value after `nextEntry`; a key given twice is `Twice` |
| `T?` | `readNull`, and the value when it is not `null` |
| `T*`, `shared T` | The value it will point to |
| A struct | `beginStruct` with the table of its names, and each member after `nextField`, until it gives `null` |
| An enum | `readVariant` with its table |
| A `flags enum` | A list of the flags it holds, each by `readVariant`; a flag given twice, or one inside another given, is `Twice` |
| A union | `beginVariant`, then the fields the variant carries as a struct's, by `nextField` with `names.carried(index)` |
| `DateTime`, `DateTimeOffset` | `readSpecial` with a [`SpecialKind`](#specialvalue-and-specialkind), or `readString` when the format holds it as text |
| `decimal`, a distinct type of one | `readSpecial` with `SpecialKind.Decimal`, which JSON answers from the digits of a number, never through a `double`, or from a string of one, `"12.50"`; or `readString` and [`decimal.parse`](numbers.md) when the format holds it as text. A number it does not hold is `OutOfRange`, never rounded, and a text that is no number `InvalidText` |
| [`Uuid`](uuid.md) | `readSpecial` with `SpecialKind.Uuid`, which JSON answers from a string by `Uuid.parse`, telling any other value `must be a UUID`; or `readString` and `Uuid.parse` when the format gives `null`. A text that is not one is `InvalidText` |
| [`Date`](time.md#date) | `readSpecial` with `SpecialKind.Date`, which JSON answers from a string by `Date.parse`, telling any other value `must be a date`; or `readString` and `Date.parse` when the format gives `null`. A text that is not one is `InvalidText` |
| [`TimeOfDay`](time.md#timeofday) | `readSpecial` with `SpecialKind.TimeOfDay`, which JSON answers from a string by `TimeOfDay.parse`, telling any other value `must be a time of day`; or `readString` and `TimeOfDay.parse` when the format gives `null`. A text that is not one is `InvalidText` |
| `Duration` | `readSpecial` with [`SpecialKind.Duration`](#specialvalue-and-specialkind) first, which a format with times of its own answers; then, in a format people read, its text as `format` writes it, by [`Duration.parse`](time.md); in another, its nanoseconds by `readLong` |
| `SocketAddress` | Its text, by `SocketAddress.parse`, in every format |

A text that is not of its type is `InvalidText`. An array of a length, `T[N]`, is read wherever a value is, as a field,
an item of a list (`List<double[2]>`), the value of a map or an item of another array, when its items have a zero value
to start from: a number, a `bool`, a `string`, a `T?`, a collection, a `flags enum`, or a struct, a tuple or an array of
such. An array of enums or of `char`s is an error at its type that says to hold the items in a `List<T>`, which reads as
many as the input gives; so is an array of structs given to a generic struct of the program, `Holder<Point[2]>`.

A type made by a `create` of its own is not read field by field, since a value read so would be made without what
`create` sees to: one that names `IDecodable` writes its own `decode`, which reads the fields and gives them to
`create`. So does a type that is read as anything else than its fields. A `decode` written by the type is `public`,
and gives a value of the type or a `DecodeError`:

```sg nocheck
public Result<Port, DecodeError> decode<D>(ref D from) where D : IDecoder {
    int number = try int.decode(ref from)
    return Ok(Port(number))
}
```

### Checking what was read

A struct that names [`IValidatable`](#ivalidatable-and-checks) checks the value read into it: the `decode` the
compiler writes calls its `validate` once every field has read, so a value is checked the same way whatever format it
comes from. Each check names a field as the struct writes it, adds its error when the value fails it, and the next
check runs:

```sg
struct SignUp : IDecodable, IValidatable {
    string name
    int age
    string email

    public void validate(read this, ref Checks check) {
        check.length("name", this.name, 1, 100)
        check.range("age", this.age, 13, 120)
        if !this.email.contains("@") {
            check.fail("email", "email", "is not an address")
        }
    }
}

void main() {
    match Json.decode<SignUp>("{\"name\": \"Ann\", \"age\": 9, \"email\": \"ann\"}") {
        Ok(signUp) => print(signUp.name)
        Error(e) => print(e)
    }
}
```

This prints `$.age: must be from 13 to 120 (line 1, column 41), and 1 more`.

A check that fails is an error of the reading, `Failed`, kept by the decoder at the field it names, in the name the
format reads (`as "name"`), with the check's code and message, and gathered with the other errors up to the
format's limit: [JSON](json.md) lists `$.age: must be from 13 to 120` beside `$.lines[2].price: must be a number`. A
field that did not read leaves no value to check, so `validate` is not called then. A value inside the struct that
read and fails a check of its own is a value all the same: the struct that holds it is checked too, at every depth
and through a `?`, a list, a set and a map, so one reading tells every check that fails,
`$.lines[0].sku: must be 3 characters long` beside `$.age: must be from 13 to 120`. A `validate` therefore holds
for whatever the values inside are: it is called with one that failed its own check. A rule over two fields is
written in the same method. A value a program builds is not checked, and a `decode` written by hand calls no
`validate`.

A field a check names as a text in `validate` is checked by the compiler: a name the struct does not have, or a field
with `skip`, which no format reads, is an error, and the editor takes such a name for a use of its field: renaming the field renames it, and it goes to the field. A name made while the program runs that is no field is a panic. A
union or an enum is not checked by `IValidatable`.

### Reading without a copy

A struct or a union that [carries a borrow](../../words/struct.md) can name `IDecodable` too. Its texts and bytes
are not copied: they are lent from the input the value is read from, so reading them allocates nothing, and the value
lives no longer than the input, which the compiler checks as it checks every borrow. Such a type is read from a decoder
that lends, a type that names [`ILendingDecoder`](#ilendingdecoder), and what it reads borrows from where the decoder
borrows, not from the decoder: the decoder reads on while the values it gave are in use.

```sg nocheck
struct Login<from input> : IDecodable {
    read string user
    read string? note
    int age = 18
}

Result<Login, DecodeError> loginOf<D>(ref D from) from from.source where D : ILendingDecoder {
    return Login.decode(ref from)
}
```

A field that is a `read string` or a `read byte[]` is lent by `readLentString` or `readLentBytes`, a field of a type
that borrows from the input too is read by its own `decode`, and a `?` of either is `null` or the value. The other
fields are read as they are in a type that owns what it holds. A field that holds borrows inside it, a
`List<read string>`, a map or an array of them, and a borrow of another type, `read Point`, is an error at the field:
the type writes its own `decode` then, or holds values of their own there. A `decode` the type writes is the one the
compiler would:

```sg nocheck
public Result<Setting, DecodeError> decode<D>(ref D from) from from.source where D : ILendingDecoder {
    ...
}
```

Such a type is read and not written. The compiler writes `encode` only from fields that own their values, as it
always has: a borrow is not [`IEncodable`](#writing-a-value-into-a-format), so a type with a `read` field that names
`IEncodable` is an error at that field. A value read without a copy is for looking at its input where it lies; to
write one, put what it holds into a type whose fields own their values, or write its `encode` yourself.

## `IEncoder`

A format names `IEncoder` and writes each of its calls. None gives an error: an error of writing stays in the
encoder, which writes nothing after it and tells it when its work is asked for, as the `Formatter` given to a
`format` keeps its own.

| Interface | Its methods | What they do |
|---|---|---|
| `IEncoder` | `bool readable(read this)` | Whether people read the format: a type with a text of its own writes the text there, and a number in a format of bytes |
| | `bool stopped(read this)` | Whether the encoder keeps an error and writes nothing more. The `encode` the compiler writes asks it where a struct and a union begin, and tells the encoder nothing of them then: a value nested deeper than the format takes, one that holds itself through `shared` values among them, ends at the limit of the format |
| | `void writeNull(ref this)` | A `T?` that holds nothing |
| | `void writeNotNull(ref this)` | A `T?` that holds a value, before the value: a format of bytes marks it, one of text writes nothing |
| | `void writeBool(ref this, bool value)` | A truth value |
| | `void writeSbyte(ref this, sbyte value)` | A whole number of 8 bits, as `writeByte` is one without a sign |
| | `void writeByte(ref this, byte value)` | |
| | `void writeShort(ref this, short value)` | A whole number of 16 bits, and `writeUshort` |
| | `void writeUshort(ref this, ushort value)` | |
| | `void writeInt(ref this, int value)` | A whole number of 32 bits, and `writeUint` |
| | `void writeUint(ref this, uint value)` | |
| | `void writeLong(ref this, long value)` | A whole number of 64 bits, an `nint` too, and `writeUlong`, an `nuint` too |
| | `void writeUlong(ref this, ulong value)` | |
| | `void writeFloat(ref this, float value)` | A fraction of 32 bits |
| | `void writeDouble(ref this, double value)` | A fraction of 64 bits |
| | `void writeChar(ref this, char value)` | A character |
| | `void writeString(ref this, read string value)` | A text |
| | `void writeBytes(ref this, read byte[] value)` | Bytes |
| | `void writeSpecial(ref this, read SpecialValue value)` | A kind of its own ([`SpecialValue`](#specialvalue-and-specialkind)) |
| | `void writeNamed(ref this, read string kind, read string text)` | A value of a kind known by its name, which no type of `std` is, by its text: a kind of a database ([below](#a-kind-known-by-its-name)). Its body writes the text by `writeString`, so a format writes it only when it knows the kind |
| | `void beginList(ref this, nint count)` | A list of `count` items, each written before `endList` |
| | `void endList(ref this)` | |
| | `void beginMap(ref this, nint count)` | A map of `count` entries, a key and its value one after the other, before `endMap` |
| | `void endMap(ref this)` | |
| | `void beginStruct(ref this, read TypeNames names)` | A struct, its fields written before `endStruct` |
| | `void field(ref this, read TypeNames names, nint index)` | The field `index` of the struct, before its value |
| | `void endStruct(ref this)` | |
| | `void writeVariant(ref this, read TypeNames names, nint index)` | The variant `index` of an enum |
| | `void beginVariant(ref this, read TypeNames names, nint index)` | The variant `index` of a union; the fields it carries are written as a struct's, by `field` with `names.carried(index)`, before `endVariant` |
| | `void endVariant(ref this)` | |

## `IDecoder`

A format names `IDecoder` and writes each of its calls, which each give a `Result`. An error is kept in the decoder
with the path of the value it is in (`$.lines[3].price`) and its place in the input, and the call gives its code
back. A `decode` reads to its end the list, the map or the struct it began, also when it gives an error, as the
`decode` the compiler writes does: it keeps the error and reads on, or asks for what is left until none comes
(`while try from.nextItem() {}`). A value it was given and did not read, an item, the value of a key or of a member,
is passed over by the next `nextItem`, `nextEntry` or `nextField`. A list, a map or a struct left open is an error of
the reading, never a value read wrong.

| Interface | Its methods | What they do |
|---|---|---|
| `IDecoder` | `bool readable(read this)` | Whether people read the format: a type with a text of its own reads the text there, and a number in a format of bytes |
| | `Result<ValueKind, DecodeError> nextKind(ref this)` | What the next value is ([`ValueKind`](#valuekind)), for a type that reads any value |
| | `Result<bool, DecodeError> readNull(ref this)` | Whether the next value is `null`, read when it is: a `T?` that holds nothing |
| | `Result<bool, DecodeError> readBool(ref this)` | A truth value |
| | `Result<sbyte, DecodeError> readSbyte(ref this)` | A whole number of 8 bits, as `readByte` is one without a sign; a number that does not fit is `OutOfRange`, never cut |
| | `Result<byte, DecodeError> readByte(ref this)` | |
| | `Result<short, DecodeError> readShort(ref this)` | A whole number of 16 bits, and `readUshort` |
| | `Result<ushort, DecodeError> readUshort(ref this)` | |
| | `Result<int, DecodeError> readInt(ref this)` | A whole number of 32 bits, and `readUint` |
| | `Result<uint, DecodeError> readUint(ref this)` | |
| | `Result<long, DecodeError> readLong(ref this)` | A whole number of 64 bits, an `nint` too, and `readUlong`, an `nuint` too |
| | `Result<ulong, DecodeError> readUlong(ref this)` | |
| | `Result<float, DecodeError> readFloat(ref this)` | A fraction of 32 bits |
| | `Result<double, DecodeError> readDouble(ref this)` | A fraction of 64 bits |
| | `Result<char, DecodeError> readChar(ref this)` | A character |
| | `Result<string, DecodeError> readString(ref this)` | A text |
| | `Result<List<byte>, DecodeError> readBytes(ref this)` | Bytes |
| | `Result<SpecialValue?, DecodeError> readSpecial(ref this, SpecialKind kind)` | A kind of its own, or `null` when the format holds it as text, which the next call, `readString`, gives |
| | `Result<string, DecodeError> readNamed(ref this, read string kind)` | The text of a value of a kind known by its name, as `writeNamed` writes it. Its body reads it by `readString`; a format that keeps the kinds of its values gives it only from a value of that kind |
| | `Result<nint, DecodeError> beginList(ref this)` | A list: how many items the input says it has, never more than the rest of the input can hold, or 0 when it does not say |
| | `Result<bool, DecodeError> nextItem(ref this)` | Whether an item comes next; `false` reads the end of the list |
| | `Result<nint, DecodeError> beginMap(ref this)` | A map, as a list: each entry its key, then its value |
| | `Result<bool, DecodeError> nextEntry(ref this)` | Whether an entry comes next; `false` reads the end of the map |
| | `Result<void, DecodeError> beginStruct(ref this, read TypeNames names)` | A struct, whose members come after `nextField` |
| | `Result<nint?, DecodeError> nextField(ref this, read TypeNames names)` | The place among `names` of the member that comes next, or `null` when the struct ends, read then; a format of bytes, which writes no names, gives the fields in their order. An error of it that does not stop the reading ends the members: the `decode` the compiler writes keeps it, and still tells the members the input left out |
| | `Result<nint, DecodeError> readVariant(ref this, read TypeNames names)` | The place among `names` of the variant of an enum |
| | `Result<nint, DecodeError> beginVariant(ref this, read TypeNames names)` | The place of the variant of a union; what it carries comes as the members of a struct, after `nextField` with `names.carried(index)` |
| | `Result<void, DecodeError> skipValue(ref this)` | Passes over the next value, whatever it holds |
| | `Result<void, DecodeError> reserve(ref this, nint bytes)` | Asks for room in what the reading may hold: `bytes` more, for an item of a list, an entry of a map or what a box owns, said before it is kept. `TooLarge` when the limit of the format has less left; a format with no limit gives `Ok()`. The texts and the bytes a decoder gives it counts itself. The `decode` the compiler writes, and a list, a set, a map or a box read inside one written by hand, ask it |
| | `DecodeError fail(ref this, DecodeError code)` | Keeps an error a `decode` found itself, at the value being read, and gives the code to give back: `TooManyErrors` once the format's limit of errors is reached |
| | `DecodeError missing(ref this, read TypeNames names, nint index)` | Keeps the error of the member `index` of `names` that the input left out, and gives the code to give back, as `fail` does |
| | `DecodeError? check(ref this, read TypeNames names, nint index, read string code, read string message)` | Keeps the error of a check of [`IValidatable`](#ivalidatable-and-checks) that the member `index` of `names` fails, with the check's code and message, `"length"` and `"must be from 1 to 100 characters long"`, and gives `Failed`, or `TooManyErrors` as `fail` does. It is called once the struct has read, so the error is placed at its end, as one of a member left out is. A decoder may give `null` in place of `Failed`: the struct is then given to what holds it, which is read and checked too, so that one reading tells the checks of every value. The error is kept all the same, so a decoder gives `null` only when the call that ends its reading gives what it kept, and never for the struct that is the whole input when a program calls its `decode` itself: JSON gives `null` for a struct inside another value |

## `ILendingDecoder`

A decoder that lends from its input: a format that holds its whole input names `ILendingDecoder` and writes, besides
the calls of `IDecoder`, two that give a text or bytes the input holds without a copy. The type that has it borrows the
input, from a source named `source` (`struct Reader<from source> : ILendingDecoder`), and what the two calls give
borrows from there, not from the decoder, so it outlives the call and the decoder reads on. The decoder holds the
input with `read`: what is behind a `ref` field is lent as a borrow of the decoder itself, and cannot be given
`from source`. A format that reads a stream keeps no input, and lends nothing. The decoder of JSON that lends is
[`JsonInPlace`](json.md#in-place).

| Interface | Its methods | What they do |
|---|---|---|
| `ILendingDecoder<from source> : IDecoder` | `Result<read string, DecodeError> readLentString(ref this) from source` | A text the input holds: what `readString` gives, lent |
| | `Result<read byte[], DecodeError> readLentBytes(ref this) from source` | Bytes the input holds: what `readBytes` gives, lent |

## `IValidatable` and `Checks`

A type that checks what was read into it ([Checking what was read](#checking-what-was-read)), and what its checks
found. A `Checks` is given to `validate` by the `decode` the compiler writes; a program makes none. One that finds no
error holds no memory.

| Type | Signature | What it does |
|---|---|---|
| `IValidatable` | `void validate(read this, ref Checks check)` | Checks the value once every field has read; a struct writes it `public` |
| `Checks` | `void fail(ref this, read string name, read string code, read string message)` | The field `name` fails a check of the program's: `code` says which, for a client to tell it by, `"email"`, and `message` what is wrong, for a person, `"is not an address"`. Neither should hold what was read: they are written back to the client as they are |
| | `void length(ref this, read string name, read string text, nint min, nint max)` | The text has from `min` to `max` characters, counted as a person sees them, not as bytes; code `"length"`, message `"must be from 1 to 100 characters long"`, or `"must be 3 characters long"` when `min` is `max`. A panic for a `max` under `min` or a `min` under 0 |
| | `void range<T>(ref this, read string name, read T value, read T min, read T max) where T : IComparable, IFormattable` | The value is from `min` to `max`, both taken; code `"range"`, message `"must be from 13 to 120"`. A panic for a `max` under `min` |
| | `bool failed(read this)` | Whether a check failed |

## `DecodeError`

Why a value could not be read. The enum is `open`: a code added later goes to the `_` of a program's `match`.

| Variant | When it is given |
|---|---|
| `Missing` | A member the input leaves out, of a field that is neither a `T?` nor has a default |
| `Null` | A `null` where the type is not a `T?` |
| `WrongKind` | A value of another kind: a text where a number is read |
| `OutOfRange` | A number that does not fit its type, or a fraction where a whole number is read |
| `WrongLength` | A list of another length than a `T[N]`, a `byte[N]` or a tuple holds |
| `Twice` | A member, an item of a set, a key of a map or a flag given twice |
| `UnknownMember` | A member the type does not have, from a format told to refuse one |
| `UnknownVariant` | A variant the type does not have |
| `InvalidText` | A text its type does not read: a `Duration`, a moment, an address |
| `InvalidInput` | An input that is not of its format: a mistake of syntax |
| `TooDeep` | Values inside one another deeper than the format's limit |
| `TooLarge` | An input larger than the format's limit, or a value that takes more memory than it ([JSON's `maxMemory`](json.md#the-memory-of-a-reading)) |
| `TooManyErrors` | More errors than the format keeps |
| `ReadFailed` | An error of the stream the input comes from |
| `Failed` | A value that read, and that a check of its type's [`validate`](#ivalidatable-and-checks) does not take |

| Signature | What it does |
|---|---|
| `bool stops(read this)` | Whether the reading stops at it: a mistake of the input itself or of a limit, `InvalidInput`, `TooDeep`, `TooLarge`, `TooManyErrors` and `ReadFailed`. At any other code the error is kept, and the reading goes on |

## `ValueKind`

What the next value of the input is, as `nextKind` gives it: what a format that describes itself, as JSON does, says,
for a type that reads any value. The enum is `open`.

| Variant | What the value is |
|---|---|
| `Null` | `null` |
| `Bool` | A truth value |
| `Integer` | A whole number |
| `Number` | A number with a fraction or an exponent |
| `Text` | A text |
| `Bytes` | Bytes |
| `List` | A list |
| `Map` | A map |
| `Special` | A kind of its own, a `SpecialValue` |

## `TypeNames` and `NameCase`

The compiler makes a table of the names of each type that names `IEncodable` or `IDecodable`, once, as a static: the
name of the type, and the name of each field or variant in the five cases of `NameCase`, `AsWritten` (`customerName`),
`Snake` (`customer_name`), `Kebab` (`customer-name`), `Pascal` (`CustomerName`) and `UpperSnake` (`CUSTOMER_NAME`). A
format picks one case for a whole value; a case asked for as the program runs costs nothing. `NameCase` is `open`: a
case added later breaks no `match` outside `std`.

| Signature | What it does |
|---|---|
| `read string typeName(read this)` | The name of the type as it is written, `Order`; of a variant of a union, the variant's |
| `nint count(read this)` | How many fields or variants it names |
| `read string name(read this, nint index, NameCase case)` | The name of the member `index` in `case` |
| `read string label(read this, nint index, NameCase case)` | The same name as a format of text writes it after another member, with its comma, its quotes and its colon, `,"customer_name":`, so that a name is written as one copy; `label(index, case)[1..]` is the first member's, without the comma. No name of a member holds a character a text escapes |
| `long number(read this, nint index)` | The number of the variant `index` of an enum: the one written for it, its bit in a flags enum, or its place in an enum without numbers. Of an enum whose numbers are `unsigned`, its 64 bits: `wrappingToUlong()` gives the number |
| `bool unsigned(read this)` | Whether the numbers of the enum are of an unsigned type: a `ulong` one may pass `long.MaxValue`, and a format writes it as a `ulong` |
| `read TypeNames carried(read this, nint index)` | The names of the fields the variant `index` of a union carries |
| `nint? find(read this, read string name, NameCase case, nint first)` | The member whose name in `case` is `name`, or `null` when the type has none. The member `first` is tried before the others, since the members of a value mostly come in the order they are written: a decoder gives the one after the member it found last. A name is matched exactly, as `==` compares texts |
| `TypeNames TypeNames.of(read string type, read string names)` | The table of a struct, for an `encode` written by hand: `names` holds the name of each field in the five cases, one after another, each followed by a line feed |
| `TypeNames TypeNames.ofEnum(read string type, read string names, read long[] numbers, bool unsigned)` | The table of an enum, with the number of each variant |
| `TypeNames TypeNames.ofUnion(read string type, read string names, List<TypeNames> carried)` | The table of a union, with that of the fields each variant carries |

## `SpecialValue` and `SpecialKind`

A kind of the model of its own goes to a format by one call, `writeSpecial`, as a value of this `open` union: a
format writes the variants it knows its own way, and any other as its text, so a kind added later breaks no format.
A type reads one by `readSpecial` with the `SpecialKind` of its name, an `open` enum of the same names: the format
gives the value, or `null` when it holds the kind as text, which the type then reads by `readString`.

| Variant | What it holds |
|---|---|
| `DateTime(DateTime value)` | A moment in UTC |
| `DateTimeOffset(DateTimeOffset value)` | A moment with the offset of its place |
| `Duration(Duration value)` | A time, for a format with times of its own, which gives one read. No format of `std` has: a `Duration` is written as its text or its nanoseconds, and read, the decoder is asked with `SpecialKind.Duration` first, so a format people read knows that the text it gives next is a time, and tells an error of it as one |
| `Decimal(decimal value)` | A number of decimal digits, with the zeros at its end. JSON writes it as a number, `12.50`, and reads one, or a string of one, exactly; the parameter of a command is a `DbValue.Decimal`; a format with no decimal of its own writes its text |
| `Uuid(Uuid value)` | A [UUID](uuid.md). JSON writes it as a string of its text and reads one; the parameter of a command is a `DbValue.Uuid`; a format with no UUID of its own writes its text |
| `Date(Date value)` | A [day](time.md#date) without its time. JSON writes it as a string of its text, `2026-12-20`, and reads one; the parameter of a command is a `DbValue.Date`; a format with no day of its own writes its text |
| `TimeOfDay(TimeOfDay value)` | A [time of day](time.md#timeofday). JSON writes it as a string of its text, `09:30:05`, and reads one; the parameter of a command is a `DbValue.TimeOfDay`; a format with no time of day of its own writes its text |

## A kind known by its name

A kind that no type of `std` is, and that only some formats have, goes by its name and its text: an address of a
network that PostgreSQL keeps as `inet`, a range, a place of a tree in SQL Server. The type that holds it, written by
the package of a driver, writes it with `writeNamed` and reads it with `readNamed`. The two have bodies that write and
read the text, so every format takes such a type unchanged: JSON writes `"10.0.0.0/24"`. A format that knows the kind
writes its own: the parameters of a command of [`std.sql`](sql.md) keep the kind with the text, as
`DbValue.Other`, and a row of a database gives the text only from a column of that kind, so a text is never read as
one.

```sg
struct Inet : IEncodable, IDecodable {
    string text

    public void encode<E>(read this, ref E to) where E : IEncoder {
        to.writeNamed("inet", this.text)
    }

    public Result<Inet, DecodeError> decode<D>(ref D from) where D : IDecoder {
        return Ok(Inet { text = try from.readNamed("inet") })
    }
}

void main() {
    var json = Json.encode(Inet { text = "10.0.0.0/24" }) ?? ""
    print(json)
    match Json.decode<Inet>(json) {
        Ok(found) => print(found.text)
        Error(e) => print(e)
    }
}
```

```text
"10.0.0.0/24"
10.0.0.0/24
```

