---
title: JSON
description: Json, JsonValue and JsonObject, JSON read strictly into values or straight into the types of a program, from a text or a stream, looked into, built and changed, and a value of any type written as JSON, whole, to a stream, or token by token.
sidebar_position: 16
---

# JSON

`Json.parse` reads a JSON text (RFC 8259) into a `JsonValue`, `Json.decode` reads one straight into a
[type of the program](#reading-a-type) that names `IDecodable`, [from a stream](#from-a-stream) too and
[in place](#in-place) with its texts lent from the bytes, and `Json.encode` writes a value as one: a
`JsonValue`, or a value of any [type of the program](#types-of-the-program) that names `IEncodable`. It is written in
SG in `std.json`, inside the module `std`: a program names its types with no `use` line. Reading is strict: what the RFC does not allow is an error with its line and column,
and so is a name given twice in one object, which the RFC leaves to the reader. Two programs that read one
text never get two different values.

```sg nocheck
union JsonValue {
    Null
    Bool(bool value)
    Integer(long value)    // a number written as a whole number
    Number(double value)   // a number with a fraction or an exponent
    String(string value)
    Array(List<JsonValue> items)
    Object(JsonObject members)
}
```

A number written as a whole number is an `Integer`, so an id above 2^53, which a `double` cannot hold
exactly, comes through as it was written; one that no `long` holds (`18446744073709551615`) is an error of
the value, [`OutOfRange`](#what-a-jsonvalue-does-not-hold), and never another number without a word. A number written with a fraction or an exponent
(`1.0`, `1e3`), and `-0`, is a `Number`, the nearest `double`, and is written back with a `.` or an exponent
(`2.0`), so that reading what was written gives the same kind. A program that needs the digits of a number
no `long` holds reads the [tokens](#tokens-one-after-another), which keep them.

| Signature | What it does |
|---|---|
| `Result<JsonValue, JsonError> Json.parse(read string text, JsonOptions options = JsonOptions {})` | The value the text holds, spaces allowed around it, nested to 128 levels unless `options` says more |
| `JsonOptions { maxDepth = 128, indent = null, escapeHtml = true, names = NameCase.AsWritten, writeNulls = true, sortKeys = false, refuseUnknown = false, maxErrors = 100, comments = false, trailingCommas = false }` | How deep arrays and objects may be nested, in writing and in reading; the spaces of each level (`null`: one line); whether `<`, `>`, `&`, U+2028 and U+2029 are written as `\u` escapes; three [options of writing](#the-options-of-writing): the case of the names of a type, which reading follows too, whether a field that holds `null` is written, and whether the keys of a map are put in order; two [options of reading](#the-options-of-reading) a type: whether a member the type does not have is an error, and how many errors of one value are kept; and [comments and a comma at the end](#comments-and-a-comma-at-the-end), which a text read whole may have. A `maxDepth` or a `maxErrors` below 1, or a negative `indent`, is a panic |
| `read JsonValue? v.get(read string name)` | The member of an object, `null` when there is none or `v` is not an object |
| `read JsonValue? v.at(nint index)` | The item of an array, `null` when there is none or `v` is not an array |
| `read string? v.asString()` | The text of a string, `null` for anything else |
| `long? v.asLong()` | The number of an `Integer`, `null` for anything else, a `Number` too |
| `double? v.asDouble()` | The number of a `Number` or an `Integer`, `null` for anything else |
| `bool? v.asBool()` | `true` or `false`, `null` for anything else |
| `read List<JsonValue>? v.asArray()` | The items of an array |
| `read JsonObject? v.asObject()` | The members of an object |
| `bool v.isNull()` | Whether it is `null` |
| `JsonValue v.clone()` | A copy of the value and of everything in it |

`print(v)` and `$"{v}"` write the text of a value as [`Json.encode`](#writing) gives it with the default options,
and panic where that gives an error; their panic is shown where `v` is written.

Nothing that looks into a value panics: the data comes from outside, and a missing member is an ordinary
thing. `?.` goes down a path and stops at the first `null`, and `??` gives what to use instead:

```sg
void main() {
    var text = """
        {"user": {"name": "Ada", "id": 9007199254740993, "langs": ["en", "fr"]}, "score": 7.5}
        """
    match Json.parse(text) {
        Ok(doc) => {
            print(doc.get("user")?.get("name")?.asString() ?? "anonymous")
            print(doc.get("user")?.get("id")?.asLong() ?? 0)
            print(doc.get("user")?.get("langs")?.at(1)?.asString() ?? "-")
            print(doc.get("score")?.asDouble() ?? 0.0)
            print(doc.get("user")?.get("email") is null)
            print(doc.get("score")?.asLong() is null)
            print(Json.encode(doc, JsonOptions { indent = 2 }) ?? "not written")
        }
        Error(e) => print(e)
    }
}
```

It prints:

```text
Ada
9007199254740993
fr
7.5
true
true
{
  "user": {
    "name": "Ada",
    "id": 9007199254740993,
    "langs": [
      "en",
      "fr"
    ]
  },
  "score": 7.5
}
```

## Objects

A `JsonObject` keeps its members in the order they were read or added, and finds one by name: by looking at
each name while there are 16 or fewer, through a table past that.

| Signature | What it does |
|---|---|
| `JsonObject JsonObject()` | An empty object |
| `void o.add(read string name, JsonValue value)` | Adds a member at the end; a panic when there is one of that name, as `HashMap.add` |
| `void o.set(read string name, JsonValue value)` | Puts the value in place of the member of that name, where it is, or adds it at the end |
| `JsonValue? o.remove(read string name)` | Takes the member out and gives its value, `null` when there is none; the others keep their order |
| `read JsonValue? o.get(read string name)` | The value of the member, `null` when there is none |
| `bool o.contains(read string name)` | Whether there is a member of that name |
| `nint o.length()` | How many members there are |
| `read List<string> o.names()` | The names, in order |
| `read List<JsonValue> o.values()` | The values, in the order of the names: `values()[i]` is the value of `names()[i]` |

Two values are `==` when they are the same JSON: arrays item by item in order, objects member by member in
any order, since the RFC gives an object no order. `Integer(1)` and `Number(1.0)` are not the same.

## Types of the program

A struct, a union or an enum that names [`IEncodable`](encoding.md#writing-a-value-into-a-format) is written as
JSON by `Json.encode` and `Json.encodeTo`, with no code of the program for it. The compiler writes the `encode` of
the type from its fields, and the writer of JSON is the format it is written into: nothing is looked up as the
program runs.

```sg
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
    double price
}

struct Order : IEncodable {
    long id
    string customerName as "customer"
    List<Line> lines
    Status status
    Payment payment
    string? note
    skip bool draft = false
}

void main() {
    var order = Order {
        id = 7,
        customerName = "Ada",
        lines = List<Line> { Line { product = "tea", count = 2, price = 4.5 } },
        status = Status.PaidLate,
        payment = Payment.Card("4242"),
        note = null,
        draft = true
    }
    print(Json.encode(order) ?? "not written")
    print(Json.encode(order, JsonOptions { names = NameCase.Snake, writeNulls = false, indent = 2 }) ?? "not written")
    print(Json.encode(List<Payment> { Payment.Cash }) ?? "not written")
}
```

It prints:

```text
{"id":7,"customer":"Ada","lines":[{"product":"tea","count":2,"price":4.5}],"status":"PaidLate","payment":{"type":"Card","lastDigits":"4242"},"note":null}
{
  "id": 7,
  "customer": "Ada",
  "lines": [
    {
      "product": "tea",
      "count": 2,
      "price": 4.5
    }
  ],
  "status": "paid_late",
  "payment": {
    "type": "card",
    "last_digits": "4242"
  }
}
[{"type":"Cash"}]
```

`customerName` is written as `customer`, the name [`as`](../../words/as.md) gives it, in every case, and `draft`,
a field with [`skip`](../../words/skip.md), is not written. What each type is in JSON:

| Type | In JSON |
|---|---|
| `bool` | `true`, `false` |
| A whole number of any width | A number with no fraction and no exponent, a `ulong` with all its digits |
| `float`, `double` | A number, in the fewest digits that read back as the same number, always with a `.` or an exponent (`2.0`) |
| `decimal`, a distinct type of one | A number with its digits and the zeros at its end, `12.50`, never with an exponent; read from a string of one too |
| `char`, `string` | A string; a `char` is one character |
| `List<byte>`, `byte[]`, `byte[N]` | A string in Base64 with its padding (RFC 4648) |
| `T?` | `null`, or what `T` is |
| `T*`, `shared T` | What it owns |
| `List<T>`, `T[]`, `T[N]`, `HashSet<T>`, a tuple of 2 to 8 items | An array |
| `HashMap<K, V>` | An object. A key that is a whole number, an enum or a distinct type of one is written as a string: `"12"`, `"Open"` |
| A struct | An object, its members in the order of its fields |
| An enum | The name of its variant, as a string; a `flags enum`, an array of the names it holds |
| A union | An object whose first member, `"type"`, names the variant, then what the variant carries: `{"type":"Card","lastDigits":"4242"}`, and `{"type":"Cash"}` for one that carries nothing |
| `DateTime`, `DateTimeOffset` | A string in RFC 3339 |
| [`Uuid`](uuid.md) | A string of its text in small letters, `"017f22e2-79b0-7cc3-98c4-dc0c0c07398f"` |
| [`Date`](time.md#date) | A string of RFC 3339's `full-date`, `"2026-12-20"` |
| [`TimeOfDay`](time.md#timeofday) | A string of its text, the seconds always, `"09:30:05"` |
| `Duration`, `SocketAddress` | A string, the text each prints: `"1.5s"`, `"127.0.0.1:8080"` |
| `JsonValue` | The value it is, for a part whose shape is not known when the program is written |

A distinct type is what its type is. A union that is written has no field named `type` among what a variant
carries, in any case of the names: it would be the member that names the variant, and is an error when the
program is compiled. A type that writes something else writes [its own
`encode`](encoding.md#writing-a-value-into-a-format).

### The options of writing

| Option | Default | What it does |
|---|---|---|
| `names` | `NameCase.AsWritten` | The case of every name of a type: its fields, its variants, and the member that names the variant of a union. `NameCase.Snake` writes `customerName` as `customer_name` and `PaidLate` as `paid_late`, `Kebab` as `customer-name` and `paid-late`, `Pascal` as `CustomerName`, with `"Type"` naming the variant, and `UpperSnake` as `CUSTOMER_NAME`, with `"TYPE"`. A name given with `as` keeps its own in every case |
| `writeNulls` | `true` | When `false`, a field that holds `null` is left out, of a struct and of what a variant carries. An item of a list and the value of a key of a map are written still, as `null` |
| `sortKeys` | `false` | The keys of each `HashMap`, and the members of each `JsonObject`, are written in the order of their bytes, so that a value gives the same text whatever order its entries were added in, for a test, a hash or a cache. It costs a sort and a copy of the keys for each map. Without it a `HashMap` gives its keys in the order it holds them, and it promises none. A `HashSet` is written in the order it gives its items with either |

### Reading a type

A struct, a union or an enum that names [`IDecodable`](encoding.md#reading-a-value-from-a-format) is read from
JSON by `Json.decode` and `Json.decodeBytes`. The compiler writes the `decode` of the type from its fields, and
the reader of JSON is the format it is read from: the text is gone over once and each value is put straight into
its field, with no `JsonValue` made on the way.

| Signature | What it does |
|---|---|
| `Result<T, JsonError> Json.decode<T>(read string text, JsonOptions options = JsonOptions {}) where T : IDecodable` | A value of `T` read from the text, spaces allowed around it. A text that is not JSON is the error `Json.parse` gives; one that is JSON and whose value is not a `T` is [`InvalidValue`](#when-the-value-is-not-of-the-type), with every error of the value |
| `Result<T, JsonError> Json.decodeBytes<T>(read byte[] bytes, JsonOptions options = JsonOptions {}) where T : IDecodable` | The same from bytes that are no text yet, as the body of a request: they are checked to be UTF-8 inside names and strings, as each is read, so the bytes are looked at once. Bytes that are not UTF-8 are `InvalidUtf8` |

```sg
enum Status : IDecodable, IFormattable {
    Open
    PaidLate
}

union Payment : IDecodable, IFormattable {
    Card(string lastDigits)
    Cash
}

struct Line : IDecodable, IFormattable {
    string product
    int count = 1
    double price
}

struct Order : IDecodable, IFormattable {
    long id
    string customerName as "customer"
    List<Line> lines
    Status status
    Payment payment
    string? note
}

void main() {
    var text = """
        {
          "id": 7,
          "customer": "Ada",
          "lines": [{"product": "tea", "count": 2, "price": 4.5}, {"product": "milk", "price": 1}],
          "status": "PaidLate",
          "payment": {"lastDigits": "4242", "type": "Card"},
          "coupon": "SPRING"
        }
        """
    match Json.decode<Order>(text) {
        Ok(order) => print($"{order}")
        Error(e) => print(e)
    }
    match Json.decode<List<Payment>>("[{\"type\":\"Cash\"}]") {
        Ok(payments) => print(payments)
        Error(e) => print(e)
    }
    match Json.decode<HashMap<string, int>>("{\"tea\": 2, \"milk\": 1}") {
        Ok(counts) => print(counts)
        Error(e) => print(e)
    }
}
```

It prints:

```text
Order { id = 7, customerName = "Ada", lines = [Line { product = "tea", count = 2, price = 4.5 }, Line { product = "milk", count = 1, price = 1 }], status = PaidLate, payment = Card("4242"), note = null }
[Cash]
{"tea": 2, "milk": 1}
```

`T` is any type that names `IDecodable`: a struct, a union or an enum of the program, a number, a text, a list, a
map, a tuple, a `T?`. Each is read from what [the table above](#types-of-the-program) says it is written as. The
rules of reading:

- **A member the text leaves out** takes the default of its field (`count` above), is `null` in a `T?` (`note`),
  and is an error in any other field: a text from outside never makes up a `0` or a `""`.
- **`null` is a value of a `T?` alone.** In any other field it is an error, never the default.
- **A name twice is an error,** as it is to `Json.parse`.
- **A member the type does not have is passed over** (`coupon` above), so that a client that sends a newer
  member still reaches an older program. Its value is read and checked as any is, to the same depth.
  [`refuseUnknown`](#the-options-of-reading) makes it an error.
- **A name is matched byte for byte** once its escapes are read, in the case `names` asks for: `"Id"` is not `id`.
- **A whole number is one written without a fraction or an exponent,** in the range of its field: `3`, and not
  `3.0` or `3e0`. A field of a fraction takes a whole number as well.
- **A `decimal` is read from the digits of a number,** never through a `double`: `0.30000000000000004` keeps its
  17 digits and `12.50` its zeros, and an exponent moves the point (`1.5e3` is 1500). A number it does not hold, a
  digit other than 0 past the 28th after the point among them, is `OutOfRange`, never rounded
  (`$.total: a decimal does not hold it`).
- **A `decimal` is read from a string of a number as well,** `"12.50"`, as many services write money so that no reader
  makes a `double` of it: what [`decimal.parse`](numbers.md#decimal) reads, and nothing around it. `"12,50"`, `" 1"`
  and `""` are each `$.price: must be a number`. `Json.encode` writes a `decimal` as a number still. A `double` and a
  whole number are read from a number alone.
- **A `Uuid` is read from a string of RFC 9562's text,** its hex digits in either case, and only that form: braces,
  `urn:uuid:` or 32 digits without hyphens, and a number are each `$.id: must be a UUID`; a `null` is
  `must not be null`, as for any value that is not a `T?`.
- **A `Date` is read from a string of RFC 3339's `full-date`,** `"2026-12-20"`, and only that form: a day its
  month has not, a moment, `"20.12.2026"` and a number are each `$.birthday: must be a date`.
- **A `TimeOfDay` is read from a string `"09:30:05"`,** with 1 to 9 digits of a part of a second or none, or
  `"09:30"` with no seconds, as HTML's `<input type="time">` sends it: `"24:00:00"`, a leap second, a time with
  an offset, a moment and a number are each `$.opens: must be a time of day`.
- **Bytes are a string in Base64 with its padding** (RFC 4648), as `Json.encode` writes them and
  [`Base64.decode`](encoding.md#base64) reads them: a string without its padding, in the alphabet of URLs or
  with a space in it is an error.
- **A union is read by the member that names its variant, wherever it comes** in its object (`payment` above):
  where it is not the first, the reader looks ahead for it in the text it holds and goes back, which costs a
  second look at that object and keeps nothing. An object without it, or with a name the union does not have, is
  an error.
- **The key of a map** that is a whole number, an enum or a distinct type of one is read from the string it is
  written as, `"12"`, `"Open"`; a key twice, and an item twice in a `HashSet`, is an error.

A type that is read as something else than its fields writes [its own
`decode`](encoding.md#reading-a-value-from-a-format).

### The options of reading

| Option | Default | What it does |
|---|---|---|
| `names` | `NameCase.AsWritten` | The case the names of a type are read in, as they are [written](#the-options-of-writing): with `NameCase.Snake` the field `customerName` is read from `customer_name`, the variant `PaidLate` from `paid_late`. A name given with `as` keeps its own in every case |
| `refuseUnknown` | `false` | A member the type does not have is an error, `UnknownMember`, and is not passed over |
| `maxErrors` | 100 | How many errors of one value are kept before the reading stops. With 1 it stops at the first. A list of as many errors as `maxErrors` says that the reading stopped there, and the text may hold more |
| `maxDepth` | 128 | As for `Json.parse`: how deep arrays and objects may be nested, also inside a member that is passed over |
| `maxMemory` | `null` | How many bytes the value read may count, see [the memory of a reading](#the-memory-of-a-reading). `null` for 32 times the bytes of the text, and no less than 1 MiB |
| `maxBytes` | 1048576 | How many bytes one value read [from a stream](#from-a-stream) may have. A text or bytes in memory have no such limit. Below 0 is a panic |
| `comments` | `false` | Comments are spaces: `//` to the end of its line and `/*` to `*/`. See [comments and a comma at the end](#comments-and-a-comma-at-the-end) |
| `trailingCommas` | `false` | A `,` may follow the last item of an array and the last member of an object |

`Json.parse(text, options)` is `Json.decode<JsonValue>(text, options)`: the options and the errors of the two are
the same.

### Comments and a comma at the end

JSON is read as RFC 8259 writes it, with no comments and no comma after the last item: a body of a request is
read so. A file a person writes, as the settings of a program, may have both, as .NET's `appsettings.json` has:
`comments` reads `//` to the end of its line and `/*` to `*/` as spaces, and `trailingCommas` takes a `,` after the
last item of an array or the last member of an object. Each is on its own. They are read by every reading of a
text or bytes held whole, `Json.parse`, `Json.decode`, `Json.decodeBytes`, `Json.inPlace` and `JsonReader`; a
reading from a stream finds where a value ends before it reads it, and is a panic when it is given either. An
error is placed in the text with its comments, and a `/*` that is never closed is `UnexpectedEnd`.

```sg
struct Database : IDecodable {
    string host
    List<int> ports
}

void main() {
    string text = "{\n  // where the database is\n  \"host\": \"db.local\",\n  \"ports\": [5432, 5433,], /* two */\n}"
    var loose = JsonOptions { comments = true, trailingCommas = true }
    match Json.decode<Database>(text, loose) {
        Ok(db) => print($"{db.host} {db.ports}")
        Error(e) => print(e)
    }
    match Json.decode<Database>(text) {
        Ok(db) => print($"{db.host} {db.ports}")
        Error(e) => print(e)
    }
}
```

```text
db.local [5432, 5433]
line 2, column 3: unexpected character '/'
```

### When the value is not of the type

A text that is JSON and whose value is not a `T` gives a `JsonError` whose kind is `InvalidValue(errors)`: every
error of the value, in the order of the text, so that one answer tells of all that is wrong. Each is a
`JsonValueError`:

| Field | What it is |
|---|---|
| `DecodeError code` | What is wrong: `Missing`, `Null`, `WrongKind`, `OutOfRange`, `WrongLength`, `Twice`, `UnknownMember`, `UnknownVariant`, `InvalidText`, or `Failed`, a check of the type's [`validate`](encoding.md#checking-what-was-read) ([`DecodeError`](encoding.md#decodeerror)) |
| `string path` | Where the value is, from the value of the text, `$`: `$.lines[1].price`. A name not written as an identifier is stands in brackets, `$.counts["two words"]`, with what cannot be seen in it escaped, and a name of the text longer than 64 bytes is cut |
| `string pointer` | The same place as a JSON Pointer (RFC 6901) written as the fragment of an address, `#/lines/1/price`, as an answer of RFC 9457 places an error: a `~` of a name is written `~0`, a `/` `~1`, and a byte an address does not take in a fragment `%` and two digits, `#/counts/two%20words`. A name longer than 64 bytes is cut as in `path` |
| `long line`, `long column` | Where the value starts in the text, from 1, the column in characters; a member left out, and a field a check does not take, is placed at the end of its object |
| `string check` | Of `Failed`, the code the check gave, `"length"`, `"range"` or the program's; empty otherwise |

| Signature | What it does |
|---|---|
| `string message(read this)` | What is wrong, in English, without the place: `must be a number`, or the message of the check |

`{error}` writes one as `$.lines[1].price: must be a number (line 5, column 34)`, and `{e}` of the `JsonError`
writes the first and how many more there are; its `line` and `column` are those of the first. No value of the
text is put into an error. A text that is not JSON is that error alone, also when values before the mistake were
wrong.

```sg
struct Line : IDecodable {
    string product
    int count = 1
    double price
}

struct Order : IDecodable {
    long id
    string customer
    List<Line> lines
    string? note
}

void main() {
    var text = """
        {
          "id": "7",
          "lines": [
            {"product": "tea", "count": 2.5, "price": 4.5},
            {"product": null, "price": "low"}
          ],
          "note": 12
        }
        """
    match Json.decode<Order>(text) {
        Ok(_) => print("read")
        Error(e) => {
            print(e)
            match read e.kind {
                InvalidValue(errors) => {
                    for error in errors {
                        print($"{error.code} at {error.path}, line {error.line}")
                    }
                }
                _ => print("the text is not JSON")
            }
        }
    }
    match Json.decode<Order>(text, JsonOptions { maxErrors = 1 }) {
        Ok(_) => print("read")
        Error(e) => print(e)
    }
    match Json.decode<Order>("{\"id\": 7, \"customer\": \"Ada\", \"lines\": [], \"coupon\": 1}", JsonOptions { refuseUnknown = true }) {
        Ok(_) => print("read")
        Error(e) => print(e)
    }
    match Json.decode<Order>("{\"id\": 7,") {
        Ok(_) => print("read")
        Error(e) => print(e)
    }
}
```

It prints:

```text
$.id: must be a whole number (line 2, column 9), and 5 more
WrongKind at $.id, line 2
OutOfRange at $.lines[0].count, line 4
Null at $.lines[1].product, line 5
WrongKind at $.lines[1].price, line 5
WrongKind at $.note, line 7
Missing at $.customer, line 8
$.id: must be a whole number (line 2, column 9)
$.coupon: is not a member of its type (line 1, column 43)
line 1, column 10: the text ends before the value
```

A value of 100 MB of records is read into types in a little over half the time `Json.parse` takes to read it into
a `JsonValue`, and holds a third of the memory.

### What a `JsonValue` does not hold

A `JsonValue` is read as every type is, alone by `Json.parse` or as a field, an item or the value of a key of a
type, for a part whose shape is not known. Two things JSON allows are errors of its value, each with its path as
the others: a name given twice in one object is `Twice`, and its second value is passed over; a whole number
no `long` holds and a number no `double` holds (`1e400`) are `OutOfRange`.

```sg
struct Event : IDecodable {
    string name
    JsonValue data
}

void main() {
    match Json.parse("{\"id\": 1,\n \"id\": 2, \"sizes\": [1e400, 18446744073709551615]}") {
        Ok(value) => print(value)
        Error(e) => {
            print(e)
            match read e.kind {
                InvalidValue(errors) => {
                    for error in errors {
                        print($"{error.code} at {error.path}, line {error.line}")
                    }
                }
                _ => print("the text is not JSON")
            }
        }
    }
    match Json.decode<Event>("{\"name\": \"made\", \"data\": {\"tags\": [\"a\", \"b\"], \"at\": {\"line\": 3}}}") {
        Ok(event) => print($"{event.name}: {event.data}")
        Error(e) => print(e)
    }
    match Json.decode<Event>("{\"name\": \"made\", \"data\": {\"id\": 1, \"id\": 2}}") {
        Ok(event) => print($"{event.name}: {event.data}")
        Error(e) => print(e)
    }
}
```

It prints:

```text
$.id: is given twice (line 2, column 2), and 2 more
Twice at $.id, line 2
OutOfRange at $.sizes[0], line 2
OutOfRange at $.sizes[1], line 2
made: {"tags":["a","b"],"at":{"line":3}}
$.data.id: is given twice (line 1, column 36)
```

A program that needs the digits of such a number reads into a type (a `ulong`, a `decimal`) or reads the
[tokens](#tokens-one-after-another).

### The memory of a reading

A reading counts what its value holds as it is read: an item of a list, an entry of a map and what a box owns by
the bytes they are held in, and a text by its length. Past the `maxMemory` of the options the reading stops, and
the error is `TooLarge(limit)`, placed where it stopped. A `JsonValue` counts 32 bytes for each value inside an
array or an object, the length of each string, 24 bytes and its length for each name, and 104 bytes for an object
that has members.

With no `maxMemory`, a reading may count 32 times the bytes of its text, and no less than 1 MiB. No text makes a
`JsonValue` count more than 32 times its bytes, so `Json.parse` refuses no text for its memory unless a limit is
said; documents count 2 to 5 times their bytes. A type may count more: a list of large items, each read from
`{}`, takes as many times its text as an item is large, and is held to the same limit. A `maxMemory` below 0 is a
panic; with 0 nothing outside the value itself is kept.

What is counted is what the value holds, the same on every machine. The memory the program takes is more, by the
room a list keeps for the items to come: mostly one and a half to two and a half times what is counted, and up
to 4 times.

```sg
struct Point : IDecodable {
    long x = 0
    long y = 0
}

void main() {
    var text = "[{\"x\": 1, \"y\": 2}, {\"x\": 3}, {}]"
    // Three items of 16 bytes each.
    match Json.decode<List<Point>>(text, JsonOptions { maxMemory = 48 }) {
        Ok(points) => print($"read {points.length()}")
        Error(e) => print(e)
    }
    match Json.decode<List<Point>>(text, JsonOptions { maxMemory = 47 }) {
        Ok(points) => print($"read {points.length()}")
        Error(e) => print($"{e}: {e.kind == JsonErrorKind.TooLarge(47)}")
    }
    // Four values inside the array, 32 bytes each, and a string of 3 bytes.
    var mixed = "[1, \"two\", [3]]"
    match Json.parse(mixed, JsonOptions { maxMemory = 131 }) {
        Ok(value) => print(value)
        Error(e) => print(e)
    }
    match Json.parse(mixed, JsonOptions { maxMemory = 130 }) {
        Ok(value) => print(value)
        Error(e) => print(e)
    }
    // With no limit said: 32 times the bytes of the text, and no less than 1 MiB.
    match Json.parse(mixed) {
        Ok(value) => print(value)
        Error(e) => print(e)
    }
}
```

It prints:

```text
read 3
line 1, column 32: the value takes more memory than 47 bytes: true
[1,"two",[3]]
line 1, column 14: the value takes more memory than 130 bytes
[1,"two",[3]]
```

## From a stream

A value is read from an `IReader` or an `IAsyncReader` as it is from a text: a file, a connection, the standard
input. `Json.decodeFrom` reads the one value of a stream. `JsonValues<T>` reads the values of a stream one at a
time, so a file of a million records is read with the memory of one record: values written one after another,
with spaces, line ends or nothing between them (JSON Lines, what `jq` writes), or the items of one array.

| Signature | What it does |
|---|---|
| `Result<T, JsonError> Json.decodeFrom<T>(ref IReader reader, JsonOptions options = JsonOptions {}) where T : IDecodable` | The one value of the stream, read as `Json.decodeBytes` reads it from the same bytes, with the same errors. Only spaces may come around the value, so the stream is read to its end. The value has no more than `maxBytes` bytes. `comments` and `trailingCommas` are a panic here, as with `JsonValues<T>` |
| `async Result<T, JsonError> Json.decodeFromAsync<T>(ref IAsyncReader reader, JsonOptions options = JsonOptions {}, read CancellationToken token = CancellationToken.None) where T : IDecodable, ISendable` | The same, awaited: the thread is not held while the bytes come |
| `JsonValues<T> JsonValues<T>.create(JsonOptions options = JsonOptions {}) where T : IDecodable` | The values of a stream, before any of it is read. It keeps the bytes read and not yet given, and lets go of those given |
| `Result<T?, JsonError> values.next(ref IReader reader)` | The next value of the stream, read from `reader` as far as the value needs; `null` once the stream has ended |
| `async Result<T?, JsonError> values.nextAsync(ref IAsyncReader reader, read CancellationToken token = CancellationToken.None) where T : ISendable` | The same, awaited |

```sg
struct Order : IDecodable {
    long id
    string item
}

MemoryReader streamOf(read string text) {
    var bytes = List<byte>()
    bytes.addAll(text.asBytes())
    return MemoryReader.create(bytes)
}

void show(read string text) {
    var stream = streamOf(text)
    var orders = JsonValues<Order>.create()
    while true {
        match orders.next(ref stream) {
            Ok(order) => {
                if order is null {
                    break
                }
                print($"{order.id}: {order.item}")
            }
            Error(e) => print(e)
        }
    }
    print("the end")
}

void main() {
    // A value a line, the second of them no `Order`.
    show("{\"id\":1,\"item\":\"pen\"}\n{\"id\":\"two\",\"item\":\"ink\"}\n{\"id\":3,\"item\":\"cap\"}\n")
    // One array, with what is not JSON after its second item.
    show("[{\"id\":4,\"item\":\"nib\"},\n {\"id\":5},\n oops, {\"id\":6,\"item\":\"pad\"}]")
    // The one value of a stream, and a value that has more bytes than it may.
    var one = streamOf("  {\"id\":7,\"item\":\"clip\"}\n")
    match Json.decodeFrom<Order>(ref one) {
        Ok(order) => print($"{order.id}: {order.item}")
        Error(e) => print(e)
    }
    var long = streamOf("{\"id\":8,\"item\":\"a very long name of an item\"}")
    match Json.decodeFrom<Order>(ref long, JsonOptions { maxBytes = 32 }) {
        Ok(order) => print($"{order.id}: {order.item}")
        Error(e) => print(e)
    }
}
```

It prints:

```text
1: pen
$.id: must be a whole number (line 2, column 7)
3: cap
the end
4: nib
$[1].item: is missing (line 2, column 9)
line 3, column 2: unexpected character 'o'
the end
7: clip
line 1, column 1: the value is longer than 32 bytes
```

The first byte of a stream says what it is. A stream that starts with `[` is one array, and each of its items
is a `T`; any other stream is values of `T` one after another. So values that are themselves arrays, one on each
line, are not read with `JsonValues<List<long>>`: the first line would be taken for the array of all. Such a
file is read a line at a time, each line with `Json.decode`. A stream that holds `null` among its values is read
as `JsonValues<JsonValue>`, since `null` from `next` is the end: `JsonValues<int?>` is not a type.

An error says where it is in the stream: its line and its column are counted from the first byte of the stream,
and the path of an item starts at the array, `$[1].item`, as it would if the whole were read into a `List<T>`.
After [`InvalidValue`](#when-the-value-is-not-of-the-type), a value that is JSON and is not a `T`, the next call
gives the value that follows. After any other error nothing more is read, and each call gives `null`: a text
that is not JSON, a value past a limit, a stream that fails (`Read(cause)`, with its `IoError`). The values and
the errors are the same however many bytes each read of the stream gives.

Each value has the limits of the [options](#the-options-of-reading) on its own: `maxDepth`, `maxMemory`,
`maxErrors`, and `maxBytes`, the most bytes one value may have, 1 MiB unless said. A value with more is
`TooLong(limit)`, told when that many bytes have come and the value has not ended, so a stream that sends bytes
for ever is stopped there and not when the memory runs out; the spaces between values are not counted. A
program that reads larger values says so: `JsonOptions { maxBytes = 200000000 }`.

`Json.decodeFrom` reads its stream to the end, since only spaces may follow the one value of a stream: what
comes after the value is read and not kept, and anything but a space there is `TrailingText`, as it is in a
text. So the value and the errors are those `Json.decodeBytes` gives of the same bytes. `maxBytes` is the most
bytes of the value, the spaces around it not counted, and a value that is too long is told where it starts.
With no `maxMemory`, the value may count 32 times its own bytes, as each value of a `JsonValues<T>` may, where
a text may count 32 times all its bytes. While it reads, it holds the bytes of the value beside the value. A stream that stays open after a value, as a
connection kept for the next message does, is not read with it, since it waits for the stream to end: such a
stream is read with `JsonValues<T>`, which reads no further than the value it gives. A large array is read an
item at a time with `JsonValues<T>` too, in the time `Json.decodeBytes` takes and the memory of one item. A file
is a stream:

```sg nocheck
var file = try File.open(path)
var orders = JsonValues<Order>.create()
while true {
    var order = try orders.next(ref file)
    if order is null {
        break
    }
    total += order.id
}
```

## In place

A [type that borrows from its input](encoding.md#reading-without-a-copy) is read in place, from bytes the program
owns: the body of a request, a file read whole. `Json.inPlace(ref bytes)` gives a decoder over the bytes, a
`JsonInPlace`, and the type reads itself from it. Each `read string` and `read byte[]` of the type is lent from
the bytes: no text is copied, and nothing is allocated for one.

| Signature | What it does |
|---|---|
| `JsonInPlace Json.inPlace(ref byte[] bytes, JsonOptions options = JsonOptions {}) from bytes` | A decoder that reads the one value of `bytes` and lends from them, writing over them as it reads. The bytes stay borrowed while the decoder lives, and while a value read from it does |
| `JsonError reader.error(DecodeError code)` | The error of a `decode` that gave `code`: the one `Json.decodeBytes` gives of the same bytes |

```sg
struct Login<from input> : IDecodable {
    read string user
    read string password
    read byte[] key
}

void show(read string text) {
    // The bytes of a request, which the program owns.
    var body = List<byte>()
    body.addAll(text.asBytes())
    var reader = Json.inPlace(ref body)
    match Login.decode(ref reader) {
        Ok(login) => print($"{login.user}, a password of {login.password.length()} bytes, a key of {login.key.length()}")
        Error(code) => print(reader.error(code))
    }
}

void main() {
    // `user` is lent where it lies; `password` has escapes, and `key` is Base64.
    show("{\"user\":\"ada\",\"password\":\"caf\\u00e9\\n\",\"key\":\"AQIDBA==\"}")
    // A value that is no `Login`: its errors, each at its place in the text as it was given.
    show("{\"user\":\"a\\tb\",\"password\":7}")
    // Text after the value.
    show("{\"user\":\"ada\",\"password\":\"tea\",\"key\":\"\"} and more")
}
```

It prints:

```text
ada, a password of 6 bytes, a key of 4
$.password: must be a string (line 1, column 27), and 1 more
line 1, column 42: text after the value
```

A string with no escape is lent where it lies. One with escapes (`caf\u00e9\n`) is written without them over its
own bytes, which the text never outgrows, and lent from there; bytes are read out of their Base64 the same way,
over the string that held them. So the reading changes the bytes, and they are not JSON after it: a program
that needs the text again keeps a copy. While the decoder or the value is in use the program neither reads nor
changes the bytes, which the compiler checks as it checks every borrow. A field that owns its value, a `string`
or a `List<byte>`, is copied, as `Json.decode` copies it.

The decoder reads one value. `decode` gives a [`DecodeError`](encoding.md#decodeerror), a code, as the `decode`
of every type does, and `reader.error(code)` makes the `JsonError` of it: what `Json.decodeBytes` gives of the
same bytes, with every [error of the value](#when-the-value-is-not-of-the-type), its path, and its place in the
text as it was given, not as the reading left it. Anything but spaces after the value is an error of the `decode`,
so `Ok` says that the bytes held one value and nothing more. The [options](#the-options-of-reading) are those
of every reading. To say the place of an error the decoder keeps, until it ends, each string it wrote over,
which counts in [`maxMemory`](#the-memory-of-a-reading).

Records whose texts are lent are read in a tenth less time than into texts of their own where few strings have
an escape, and in the same time where every string has one, a string written over being copied twice.

A `decode` written by hand takes its texts with `from.readLentString()` and `from.readLentBytes()`
([`ILendingDecoder`](encoding.md#ilendingdecoder)). It reads to its end each list, map and struct it begins:
one that leaves a list open and gives `Ok` is not told when it is read in place, where `Json.decodeBytes` tells
it.

## Tokens one after another

`JsonReader` gives the tokens of JSON values written one after another, as jq and JSON Lines have them, for
a program that builds values of its own. It is given bytes, a text by `text.asBytes()`, and lends each token
from them: nothing is copied. It leaves to the program what `Json.parse` decides: a number comes as it is
written (`1.50`, `1e400`, twenty digits), and a name given twice comes twice. `next` gives a `JsonToken`:
`BeginArray`, `EndArray`, `BeginObject`, `EndObject`, `Name(name)`, `String(text)`, `Number(text)`, `True`,
`False`, `Null`, and `End` when only spaces are left. `print(token)` writes `BeginArray`, `Name("id")`,
`Number("1.50")`. `depth()` says how many arrays and objects are open, `position()` where the next token is
looked for.

A name and a string come as a `JsonText`: the text between the quotes as it is written, and what it stands
for when the program asks. A number comes as the text it is written with, which `long.parse` and
`double.parse` read as they read any text, and `clone` keeps.

| Signature | What it does |
|---|---|
| `Result<JsonToken, JsonError> reader.next(read byte[] bytes, bool more = false)` | The next token, lent from `bytes`; with `more`, the bytes may go on |
| `bool name.equalsText(read string text)` | Whether the name or the string stands for `text`, its escapes read: `"i\u0064"` is `id`. Nothing is allocated |
| `string name.toString()` | The text it stands for, as a new `string` |
| `$"{name}"` | The text it stands for, written where the program writes |
| `name.written` | A `readonly read string`: the text between the quotes as it is written, an escape still its `\` and what follows |
| `name.escaped` | A `readonly bool`: whether an escape is in it; when none is, `written` is the text itself |

A token borrows from the bytes it was read from, so it is used before they change: a program that keeps a
name or a string takes its `toString()`, and one that keeps a number its `clone()`. Changing the bytes while
a token of them is still used is a compile error. A name and a string are checked to be UTF-8 as they are
lent, so bytes that were never made a text are looked at once; what is not is `InvalidUtf8`.

The reader keeps where it is and what is open, not the bytes, so they may grow between two calls. With
`more`, a token that reaches the end of the bytes is `UnexpectedEnd` and the reader is left as it was, to be
called again once more is read; `rebase(n)` tells it the first `n` bytes it went past were let go. What is
refused is what `Json.parse` refuses, nested to the `maxDepth` of the `JsonOptions` given to `create`.

```sg
void main() {
    // Two values one after another, a name given twice and written two ways, and numbers no
    // `double` holds as written.
    var text = "{\"id\": 1.50, \"i\\u0064\": 2} [1e400, 12345678901234567890, \"caf\\u00e9\"]"
    var reader = JsonReader()
    long ids = 0
    var kept = List<string>()
    while true {
        match reader.next(text.asBytes()) {
            Ok(token) => {
                print($"{reader.depth()}: {token}")
                match token {
                    // Compared where it is: nothing is allocated, and the escape is read.
                    Name(name) => {
                        if name.equalsText("id") {
                            ids += 1
                        }
                    }
                    // Kept: the text it stands for, as a `string` of the program.
                    String(value) => kept.add(value.toString())
                    // Read when asked, by the number type the program wants.
                    Number(written) => {
                        match long.parse(written) {
                            Ok(whole) => print($"   a long: {whole}")
                            Error(_) => print($"   not a long; as a double: {double.parse(written) ?? 0.0}")
                        }
                    }
                    End => break
                    _ => {}
                }
            }
            Error(e) => {
                print(e)
                break
            }
        }
    }
    print($"{ids} names are id, kept {kept}")

    // Bytes that grow: with `more`, a token cut at the end is `UnexpectedEnd`, and the reader
    // waits where it was. A token is used before the bytes it is lent from change.
    var growing = JsonReader()
    var piece = "[tr"
    for _ in 0..2 {
        match growing.next(piece.asBytes(), true) {
            Ok(token) => print(token)
            Error(e) => print(e)
        }
    }
    piece.write("ue]")
    for _ in 0..2 {
        match growing.next(piece.asBytes(), true) {
            Ok(token) => print(token)
            Error(e) => print(e)
        }
    }
}
```

It prints:

```text
1: BeginObject
1: Name("id")
1: Number("1.50")
   not a long; as a double: 1.5
1: Name("id")
1: Number("2")
   a long: 2
0: EndObject
1: BeginArray
1: Number("1e400")
   not a long; as a double: Infinity
1: Number("12345678901234567890")
   not a long; as a double: 12345678901234567000
1: String("café")
0: EndArray
0: End
2 names are id, kept ["café"]
BeginArray
line 1, column 4: the text ends before the value
True
EndArray
```

## Writing

`Json.encode` gives the text of a value, a `JsonValue` or a value of a [type that names
`IEncodable`](#types-of-the-program), and `Json.encodeTo` passes the same text on to an `IWriter`, a file, a
connection or the standard output, in blocks of 64 KB: a value of any size is written with a buffer of one size.
`Json.encodeToAsync` passes it on to an `IAsyncWriter`.
`print(doc)` and `$"{doc}"` write the text of a `JsonValue` too.

| Signature | What it does |
|---|---|
| `Result<string, JsonError> Json.encode<T>(read T value, JsonOptions options = JsonOptions {}) where T : IEncodable` | The text of the value: on one line with no spaces, or on lines with `JsonOptions { indent = 2 }`, each level that many spaces further in |
| `Result<void, JsonError> Json.encodeTo<T>(ref IWriter writer, read T value, JsonOptions options = JsonOptions {}) where T : IEncodable` | The same text passed on to the stream each time 64 KB of it are written, so no text of the whole value is made. A map whose keys are put in order (`sortKeys`) is passed on when it has ended |
| `async Result<void, JsonError> Json.encodeToAsync<T>(ref IAsyncWriter writer, read T value, JsonOptions options = JsonOptions {}, read CancellationToken token = CancellationToken.None) where T : IEncodable` | The text passed on to a stream that is awaited, as the answer of a server is: the value is written whole first, and its text is given to the stream in one write. Of a value JSON cannot write nothing is passed on |

```sg
void main() {
    var doc = Json.parse("{\"name\": \"Ada\", \"page\": \"</script>\", \"tags\": [1, 2.0]}") ?? JsonValue.Null
    print(doc)
    match Json.encode(doc, JsonOptions { indent = 2, escapeHtml = false }) {
        Ok(text) => print(text)
        Error(e) => print(e)
    }
    if Json.encodeTo(ref Stdout, doc) is Error(e) {
        print(e)
    }
    print("")
    double zero = 0.0
    var bad = JsonValue.Array(List<JsonValue> { JsonValue.Number(1.0 / zero) })
    match Json.encode(bad) {
        Ok(text) => print(text)
        Error(e) => print(e)
    }
}
```

It prints:

```text
{"name":"Ada","page":"\u003c/script\u003e","tags":[1,2.0]}
{
  "name": "Ada",
  "page": "</script>",
  "tags": [
    1,
    2.0
  ]
}
{"name":"Ada","page":"\u003c/script\u003e","tags":[1,2.0]}
a number that is NaN or an infinity, which JSON cannot write
```

What is escaped is what JSON needs: the quote, the backslash and the control characters (`\n`, `\t`, others
as `\u001b`). `<`, `>`, `&`, U+2028 and U+2029 are written as `\u` escapes as well (`\u003c`), so JSON put
into a page of HTML never closes a `<script>`; a reader of JSON reads the same text, and
`JsonOptions { escapeHtml = false }` writes them as they are. Every other character stays as it is, in UTF-8.

What JSON cannot write is an error of the call, not a panic, since it may come from what a program was sent:
`NotFinite` for a number that is NaN or an infinity, which no reader of JSON would take, `TooDeep(limit)`
for arrays and objects nested deeper than `maxDepth`, and `Write(cause)` when the stream of `encodeTo` fails,
with its `IoError`. A value that holds itself through [`shared`](../../words/shared.md) values is nested without
an end, and ends as `TooDeep`. An error of writing has no place in a text: its `line` and its `column` are 0.
After an error `encodeTo` has passed on the part of the text written before it. The stream is not flushed: that
is its owner's to do. `encodeToAsync` holds the text of the whole value while it is written; a value too large
for that is written in parts, with a [`JsonWriter`](#tokens-written-one-by-one) and `flushToAsync` between its
items.

## Tokens written one by one

`JsonWriter` writes the tokens of one value, for a program that has no `JsonValue` to write: rows as they
come from a database, a value too large to hold. It writes into a text of its own, taken at the end with
`take`, or passed on to a stream with `flushTo` as often as the program asks, at any place of the value.

| Signature | What it does |
|---|---|
| `JsonWriter JsonWriter.create(JsonOptions options = JsonOptions {})` | A writer of one value, with the options of writing |
| `void w.beginObject()` | `{`: the members follow, each a `name` and its value |
| `void w.endObject()` | `}` |
| `void w.beginArray()` | `[`: the values follow |
| `void w.endArray()` | `]` |
| `void w.name(read string name)` | The name of a member, before its value |
| `void w.writeString(read string value)` | A text, in quotes and escaped |
| `void w.writeLong(long value)` | A whole number |
| `void w.writeUlong(ulong value)` | A whole number without a sign |
| `void w.writeDouble(double value)` | A number with a fraction, in the fewest digits that read back as the same `double`, always with a `.` or an exponent (`2.0`) |
| `void w.writeBool(bool value)` | `true` or `false` |
| `void w.writeNull()` | `null` |
| `Result<string, JsonError> w.take()` | The text of the value, once it has ended; the writer ends. The error, if one stopped the writing |
| `read string w.text()` | What is written and not passed on, lent |
| `Result<void, IoError> w.flushTo(ref IWriter writer)` | Passes what is written on to the stream, and holds none of it after |
| `async Result<void, IoError> w.flushToAsync(ref IAsyncWriter writer, read CancellationToken token = CancellationToken.None)` | The same, awaited |
| `JsonError? w.error()` | The error that stopped the writing, `null` when none did |

```sg
Result<void, JsonError> order() {
    var w = JsonWriter.create(JsonOptions { indent = 2 })
    w.beginObject()
    w.name("id")
    w.writeLong(7)
    w.name("customer")
    w.writeString("Ada <ada@example.org>")
    w.name("lines")
    w.beginArray()
    for price in (List<double> { 12.5, 3.0 }) {
        w.beginObject()
        w.name("price")
        w.writeDouble(price)
        w.endObject()
    }
    w.endArray()
    w.name("note")
    w.writeNull()
    w.endObject()
    print(try w.take())

    // What JSON cannot write is kept as an error, and nothing is written after it.
    double zero = 0.0
    var bad = JsonWriter.create()
    bad.beginArray()
    bad.writeDouble(zero / zero)
    bad.endArray()
    match bad.take() {
        Ok(text) => print(text)
        Error(e) => print(e)
    }
    return Ok()
}

// A million rows with the memory of one: the text is passed on after each.
Result<void, IoError> rows(ref IWriter stream) {
    var w = JsonWriter.create()
    w.beginArray()
    for i in 0..1000000 {
        w.beginObject()
        w.name("row")
        w.writeLong((long)i)
        w.endObject()
        try w.flushTo(ref stream)
    }
    w.endArray()
    return w.flushTo(ref stream)
}

void main() {
    if order() is Error(e) {
        print(e)
    }
    var stream = MemoryWriter.create()
    if rows(ref stream) is Error(cause) {
        print(cause)
    }
    print(stream.take().length())
}
```

It prints:

```text
{
  "id": 7,
  "customer": "Ada \u003cada@example.org\u003e",
  "lines": [
    {
      "price": 12.5
    },
    {
      "price": 3.0
    }
  ],
  "note": null
}
a number that is NaN or an infinity, which JSON cannot write
14888891
```

The writer holds the program to the structure of JSON, so that what it gives is JSON. A value of an object
with no `name` before it, a name with no value, a name in an array, an end that closes nothing or the other
kind, anything after the value has ended, and `take` before it has: each is a mistake of the program, and a
panic that says which. A name written twice in one object is not looked for, and a reader as strict as
`Json.parse` refuses it. What JSON cannot write, `NotFinite` and `TooDeep`, is not a panic: the writer keeps
the first, writes nothing after it, and gives it to `take` and to `error`. A program that passes the text on
with `flushTo` asks `error()` at the end, since the stream then holds only the part written before it.

A writer writes one value. A `ulong` past 2^53 is written with all its digits, which a reader that keeps
every number in a `double`, as JavaScript does, does not hold exactly.

`JsonWriter` is an [`IEncoder`](encoding.md#iencoder), the format `Json.encode` writes a type into, so a value of
a [type that names `IEncodable`](#types-of-the-program) is written in the middle of the program's own tokens,
wherever a value may come, by its `encode`:

```sg
struct Line : IEncodable {
    string product
    int count
}

void main() {
    var lines = List<Line> { Line { product = "tea", count = 2 }, Line { product = "ink", count = 1 } }
    var w = JsonWriter.create()
    w.beginObject()
    w.name("page")
    w.writeLong(1)
    w.name("lines")
    lines.encode(ref w)
    w.endObject()
    print(w.take() ?? "not written")
}
```

It prints:

```text
{"page":1,"lines":[{"product":"tea","count":2},{"product":"ink","count":1}]}
```

The writer holds an `encode` written by hand to the structure as it holds the program: a field named outside
a struct, a map ended as a struct, a key of a map that is no text, whole number or variant of an enum, each is
a panic where it is made.

## When the text is not JSON

`Json.parse` gives a `JsonError`: `e.line` and `e.column`, counted from 1, the column in characters, and
`e.kind`, a `JsonErrorKind`: `UnexpectedEnd`, `UnexpectedCharacter(found)`, `InvalidNumber`,
`InvalidEscape`, `LoneSurrogate`, `ControlCharacter`, `TooDeep(limit)`, `TrailingText`,
[`TooLarge(limit)`](#the-memory-of-a-reading) or, from bytes that are not a text, given to a `JsonReader` or to
`Json.decodeBytes`, `InvalidUtf8`. `{e}` writes them on one line. `Json.decode` gives the same for a text that is
not JSON, and both give [`InvalidValue(errors)`](#when-the-value-is-not-of-the-type) for one whose value is not
of the type read, a [`JsonValue`](#what-a-jsonvalue-does-not-hold) among them. The
`JsonError` of a call that [writes](#writing) has one of `TooDeep(limit)`, `NotFinite` and
`Write(cause)`, and no place in a text: the `line` and the `column` of such a `JsonError` are 0, and `{e}`
writes its kind alone. A call that reads [from a stream](#from-a-stream) gives two kinds more: `Read(cause)`
when the stream fails, which has no place either, and `TooLong(limit)` for a value with more bytes than
`maxBytes`. `JsonErrorKind` is `open`: a `match` on it has a `_`.

```sg
void main() {
    var texts = List<string> {
        "[1, 2,]",
        "{\"note\": 'single'}",
        "[01]",
        "[\"\\ud800\"]",
        "[1] [2]"
    }
    for text in read texts {
        match Json.parse(text) {
            Ok(value) => print(value)
            Error(e) => print(e)
        }
    }
}
```

It prints:

```text
line 1, column 7: unexpected character ']'
line 1, column 10: unexpected character '''
line 1, column 3: invalid number
line 1, column 3: half of a surrogate pair without the other
line 1, column 5: text after the value
```

What is refused:

- comments, a comma before `]` or `}`, single quotes, names without quotes, `NaN` and `Infinity`;
- a byte order mark before the value, and spaces other than the space, tab, `\n` and `\r`;
- a number with a leading zero (`01`) or a lone `.` (`1.`, `.5`); one below what a `double` holds (`1e-400`)
  is 0;
- a control character in a string that is not escaped, an escape JSON does not have, and half of a surrogate
  pair (`\ud800` alone);
- arrays and objects nested deeper than 128 (or the `maxDepth` of `JsonOptions`), so that a text cannot
  make a value deeper than the program expects;
- a value that counts more memory than the [`maxMemory`](#the-memory-of-a-reading) of `JsonOptions`.

A name twice in one object, a number beyond a `double` (`1e400`) and one written as a whole number beyond a
`long` (`9223372036854775808`) are JSON, and are refused as [errors of the
value](#what-a-jsonvalue-does-not-hold).

`Json.parse` reads the whole text first, and the
values take more room than the text ([`JsonValues<T>`](#from-a-stream) reads a stream a value at a time, and
`JsonReader` a token at a time): 3 to 8 bytes for each byte of a
document, and many more for a text of short values (a `JsonValue` takes 32 bytes, and each array and each object
with members is a block of its own), so 10 MB of zeros in an array take about 170 MB, as a tree of values does in
Go or Rust too. A program that reads JSON from outside bounds the length of the text before it reads it, and
[the memory of the reading](#the-memory-of-a-reading) with `maxMemory` where the default is too much.

A key in an error is shown with the characters a reader does not see escaped (`$["a\u202eb"]: is given twice`).
`remove` keeps the order of the others, so it takes a time that grows with the members after the one taken
out, as `shift_remove` of Rust's `IndexMap` does.

`Json.encode` writes as many levels as `Json.parse` reads, 128, and a value made in the program that is
nested deeper is `TooDeep`, as NaN is `NotFinite`: what is written is read back. `JsonOptions { maxDepth = n }`
given to both writes and reads deeper. There is no upper bound: reading keeps the arrays and objects open on a list, and
writing goes on with a list of its own where the stack of the thread runs low, so `maxDepth = 3000000` reads
and writes three million levels, as the memory of the value allows:

```sg
void main() {
    var options = JsonOptions { maxDepth = 300 }
    var text = string.withCapacity(600)
    for _ in 0..300 {
        text.write('[')
    }
    for _ in 0..300 {
        text.write(']')
    }
    match Json.parse(text) {
        Ok(_) => print("read")
        Error(e) => print(e)
    }
    var value = Json.parse(text, options) ?? JsonValue.Null
    print((Json.encode(value, options) ?? "").length())
    match Json.encode(value) {
        Ok(written) => print(written.length())
        Error(e) => print(e)
    }
}
```

```text
line 1, column 129: nested deeper than 128
600
nested deeper than 128
```

`Json.decode` reads a type as deep as `maxDepth` says too, each level a call of the `decode` of a type: it looks
at the stack as it goes in, and a text nested deeper than the stack of the thread holds is `TooDeep` there, never
a crash.
