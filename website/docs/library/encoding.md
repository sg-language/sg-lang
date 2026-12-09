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
is written ([Writing a value into a format](#writing-a-value-into-a-format)).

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
    print(string.fromUtf8(read bytes) ?? "not UTF-8")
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

A text goes in with `read`, as any text does; one that a call has just made is lent the same way:

```sg
void main() {
    var message = "Hi, SG!"
    var hex = Hex.encode(message.asBytes())
    var standard = Base64.encode(message.asBytes())
    var url = Base64.encodeUrl(message.asBytes())
    print(hex)
    print(standard)
    print(url)
    var back = Base64.decode(read standard) ?? List<byte>()
    print(string.fromUtf8(read back) ?? "")
    var id = "user-"
    Hex.encodeInto(ref id, read byte[4] { 0xDE, 0xAD, 0xBE, 0xEF })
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
        match Base64.decodeUrlInto(ref bytes, read text) {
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
straight. A format is a type that names [`IEncoder`](#iencoder) and writes its 28 calls; JSON is built on it in a
part to come. Here a format of the program shows what a value tells it:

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
        line.write(read this.name)
        line.write(text)
        this.name.clear()
        this.lines.add(line)
    }

    public bool readable(read this) { return true }
    public void writeNull(ref this) { this.put("null") }
    public void writeNotNull(ref this) {}
    public void writeBool(ref this, bool value) { this.put(read $"bool {value}".toString()) }
    public void writeSbyte(ref this, sbyte value) { this.put(read $"sbyte {value}".toString()) }
    public void writeByte(ref this, byte value) { this.put(read $"byte {value}".toString()) }
    public void writeShort(ref this, short value) { this.put(read $"short {value}".toString()) }
    public void writeUshort(ref this, ushort value) { this.put(read $"ushort {value}".toString()) }
    public void writeInt(ref this, int value) { this.put(read $"int {value}".toString()) }
    public void writeUint(ref this, uint value) { this.put(read $"uint {value}".toString()) }
    public void writeLong(ref this, long value) { this.put(read $"long {value}".toString()) }
    public void writeUlong(ref this, ulong value) { this.put(read $"ulong {value}".toString()) }
    public void writeFloat(ref this, float value) { this.put(read $"float {value}".toString()) }
    public void writeDouble(ref this, double value) { this.put(read $"double {value}".toString()) }
    public void writeChar(ref this, char value) { this.put(read $"char {value}".toString()) }
    public void writeString(ref this, read string value) { this.put(read $"string \"{value}\"".toString()) }
    public void writeBytes(ref this, read byte[] value) { this.put(read $"bytes {value}".toString()) }
    public void writeSpecial(ref this, read SpecialValue value) { this.put(read $"special {value}".toString()) }

    public void beginList(ref this, nint count) {
        this.put(read $"list of {count}:".toString())
        this.depth += 1
    }

    public void endList(ref this) { this.depth -= 1 }

    public void beginMap(ref this, nint count) {
        this.put(read $"map of {count}:".toString())
        this.depth += 1
    }

    public void endMap(ref this) { this.depth -= 1 }

    public void beginStruct(ref this, read TypeNames names) {
        this.put(read $"{names.typeName()}:".toString())
        this.depth += 1
    }

    // The name of each field as a format of the web would write it, in snake_case.
    public void field(ref this, read TypeNames names, nint index) { this.name = $"{names.name(index, NameCase.Snake)} = ".toString() }
    public void endStruct(ref this) { this.depth -= 1 }

    public void writeVariant(ref this, read TypeNames names, nint index) {
        this.put(read $"{names.typeName()}.{names.name(index, NameCase.AsWritten)}, number {names.number(index)}".toString())
    }

    public void beginVariant(ref this, read TypeNames names, nint index) {
        this.put(read $"{names.typeName()}.{names.name(index, NameCase.AsWritten)}:".toString())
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
    string customerName
    List<Line> lines
    Status status
    Payment payment
    string? note
}

void main() {
    var order = Order {
        id = 7,
        customerName = "Ada",
        lines = List<Line> { Line { product = "tea", count = 2 } },
        status = Status.PaidLate,
        payment = Payment.Card("4242"),
        note = null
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
  customer_name = string "Ada"
  lines = list of 1:
    Line:
      product = string "tea"
      count = int 2
  status = Status.PaidLate, number 1
  payment = Payment.Card:
    last_digits = string "4242"
  note = null
```

What each type tells the encoder:

| Type | What the encoder is given |
|---|---|
| `bool`, `char` | `writeBool`, `writeChar` |
| A whole number, a distinct type of one | The call of its width, `writeInt` for an `int`; an `nint` is given to `writeLong`, an `nuint` to `writeUlong` |
| `float`, `double`, a distinct type of one | `writeFloat`, `writeDouble` |
| `string` | `writeString` |
| `List<byte>`, `byte[]`, `byte[N]` | `writeBytes` |
| `List<T>`, `T[]`, `T[N]`, `HashSet<T>`, a tuple of 2 to 8 items | `beginList` with the count, each item, `endList` |
| `HashMap<K, V>`, `K` a text, a whole number, an enum or a distinct type | `beginMap` with the count, each key and its value, `endMap` |
| `T?` | `writeNull`, or `writeNotNull` and the value |
| `T*`, `shared T` | The value it points to |
| A struct | `beginStruct` with the table of its names, `field` and the value of each field, `endStruct` |
| An enum | `writeVariant` with its table and the place of the variant |
| A `flags enum` | A list of the flags it holds, each by `writeVariant` |
| A union | `beginVariant`, then `field` and the value of each field the variant carries, `endVariant` |
| `DateTime`, `DateTimeOffset` | `writeSpecial`, with a [`SpecialValue`](#specialvalue) |

A field of another type is an error at its type, which names the field: a borrow, a function, a `weak`, `atomic` or
`locked` value, an interface as a type, a tuple of more than 8 items, a key of a map that is not one of those above,
and until values are read as well as written, a `Duration`, an `Instant` and a `SocketAddress`. Every `flags enum`
is `IEncodable` with nothing written. A type that writes something else writes its own `encode`, which is `public`,
since `std.encoding` calls it for a list of the type:

```sg nocheck
public void encode<E>(read this, ref E to) where E : IEncoder {
    to.beginStruct(read SecretNames)
    to.field(read SecretNames, 0)
    this.name.encode(ref to)
    to.endStruct()
}
```

## `IEncoder`

A format names `IEncoder` and writes each of its calls. None gives an error: an error of writing stays in the
encoder, which writes nothing after it and tells it when its work is asked for, as the `Formatter` given to a
`format` keeps its own.

| Interface | Its methods | What they do |
|---|---|---|
| `IEncoder` | `bool readable(read this)` | Whether people read the format: a type with a text of its own writes the text there, and a number in a format of bytes |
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
| | `void writeSpecial(ref this, read SpecialValue value)` | A kind of its own ([`SpecialValue`](#specialvalue)) |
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

## `TypeNames` and `NameCase`

The compiler makes a table of the names of each type that names `IEncodable`, once, as a static: the name of the
type, and the name of each field or variant in the five cases of `NameCase`, `AsWritten` (`customerName`), `Snake`
(`customer_name`), `Kebab` (`customer-name`), `Pascal` (`CustomerName`) and `UpperSnake` (`CUSTOMER_NAME`). A
format picks one case for a whole value; a case asked for as the program runs costs nothing. `NameCase` is `open`:
a case added later breaks no `match` outside `std`.

| Signature | What it does |
|---|---|
| `read string typeName(read this)` | The name of the type as it is written, `Order`; of a variant of a union, the variant's |
| `nint count(read this)` | How many fields or variants it names |
| `read string name(read this, nint index, NameCase case)` | The name of the member `index` in `case` |
| `long number(read this, nint index)` | The number of the variant `index` of an enum: the one written for it, its bit in a flags enum, or its place in an enum without numbers. Of an enum whose numbers are `unsigned`, its 64 bits: `wrappingToUlong()` gives the number |
| `bool unsigned(read this)` | Whether the numbers of the enum are of an unsigned type: a `ulong` one may pass `long.MaxValue`, and a format writes it as a `ulong` |
| `read TypeNames carried(read this, nint index)` | The names of the fields the variant `index` of a union carries |
| `TypeNames TypeNames.of(read string type, read string names)` | The table of a struct, for an `encode` written by hand: `names` holds the name of each field in the five cases, one after another, each followed by a line feed |
| `TypeNames TypeNames.ofEnum(read string type, read string names, read long[] numbers, bool unsigned)` | The table of an enum, with the number of each variant |
| `TypeNames TypeNames.ofUnion(read string type, read string names, List<TypeNames> carried)` | The table of a union, with that of the fields each variant carries |

## `SpecialValue`

A kind of the model of its own goes to a format by one call, `writeSpecial`, as a value of this `open` union: a
format writes the variants it knows its own way, and any other as its text, so a kind added later breaks no format.

| Variant | What it holds |
|---|---|
| `DateTime(DateTime value)` | A moment in UTC |
| `DateTimeOffset(DateTimeOffset value)` | A moment with the offset of its place |

## How fast

On an Apple M3 Max, 100 MB go into Base64 in 0.069 seconds and come back in 0.066, against 0.050 and 0.057
for Rust's `base64` ([the tables](../benchmarks/library.md#encoding)).

