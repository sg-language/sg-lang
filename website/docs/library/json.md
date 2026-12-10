---
title: JSON
description: Json, JsonValue and JsonObject, JSON read strictly into values, looked into, built and changed, and a value of any type written as JSON, whole, to a stream, or token by token.
sidebar_position: 16
---

# JSON

`Json.parse` reads a JSON text (RFC 8259) into a `JsonValue`, and `Json.encode` writes a value as one: a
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
exactly, comes through as it was written; one that no `long` holds (`18446744073709551615`) is an error,
`NumberOutOfRange`, and never another number without a word. A number written with a fraction or an exponent
(`1.0`, `1e3`), and `-0`, is a `Number`, the nearest `double`, and is written back with a `.` or an exponent
(`2.0`), so that reading what was written gives the same kind. A program that needs the digits of a number
no `long` holds reads the [tokens](#tokens-one-after-another), which keep them.

| Signature | What it does |
|---|---|
| `Result<JsonValue, JsonError> Json.parse(read string text, JsonOptions options = JsonOptions {})` | The value the text holds, spaces allowed around it, nested to 128 levels unless `options` says more |
| `JsonOptions { maxDepth = 128, indent = null, escapeHtml = true, names = NameCase.AsWritten, writeNulls = true, sortKeys = false }` | How deep arrays and objects may be nested, in writing and in reading; the spaces of each level (`null`: one line); whether `<`, `>`, `&`, U+2028 and U+2029 are written as `\u` escapes; and three [options of writing](#the-options-of-writing): the case of the names of a type, whether a field that holds `null` is written, and whether the keys of a map are put in order. A `maxDepth` below 1 or a negative `indent` is a panic |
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
    match Json.parse(read text) {
        Ok(doc) => {
            print(doc.get("user")?.get("name")?.asString() ?? "anonymous")
            print(doc.get("user")?.get("id")?.asLong() ?? 0)
            print(doc.get("user")?.get("langs")?.at(1)?.asString() ?? "-")
            print(doc.get("score")?.asDouble() ?? 0.0)
            print(doc.get("user")?.get("email") is null)
            print(doc.get("score")?.asLong() is null)
            print(Json.encode(read doc, JsonOptions { indent = 2 }) ?? "not written")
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
    print(Json.encode(read order) ?? "not written")
    print(Json.encode(read order, JsonOptions { names = NameCase.Snake, writeNulls = false, indent = 2 }) ?? "not written")
    print(Json.encode(read List<Payment> { Payment.Cash }) ?? "not written")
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

No call reads a type from JSON yet. A program reads a `JsonValue`, takes what it needs out of it, and decides
there what a missing or wrong member means:

```sg
struct Point : ICopyable, IEncodable {
    double x
    double y
}

Point? fromJson(read JsonValue value) {
    var x = value.get("x")?.asDouble()
    var y = value.get("y")?.asDouble()
    if x is null || y is null {
        return null
    }
    return Point { x = x, y = y }
}

void main() {
    var points = List<Point> { Point { x = 1.5, y = -2.0 }, Point { x = 0.0, y = 3.0 } }
    var text = Json.encode(read points) ?? "[]"
    print(text)

    match Json.parse(read text) {
        Ok(doc) => {
            var items = doc.asArray()
            if items is not null {
                for item in items {
                    var p = fromJson(item)
                    if p is not null {
                        print($"({p.x}, {p.y})")
                    }
                }
            }
        }
        Error(e) => print(e)
    }
}
```

It prints:

```text
[{"x":1.5,"y":-2.0},{"x":0.0,"y":3.0}]
(1.5, -2)
(0, 3)
```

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
        match reader.next(read text.asBytes()) {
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
        match growing.next(read piece.asBytes(), true) {
            Ok(token) => print(token)
            Error(e) => print(e)
        }
    }
    piece.write("ue]")
    for _ in 0..2 {
        match growing.next(read piece.asBytes(), true) {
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
`print(doc)` and `$"{doc}"` write the text of a `JsonValue` too.

| Signature | What it does |
|---|---|
| `Result<string, JsonError> Json.encode<T>(read T value, JsonOptions options = JsonOptions {}) where T : IEncodable` | The text of the value: on one line with no spaces, or on lines with `JsonOptions { indent = 2 }`, each level that many spaces further in |
| `Result<void, JsonError> Json.encodeTo<T>(ref IWriter writer, read T value, JsonOptions options = JsonOptions {}) where T : IEncodable` | The same text passed on to the stream each time 64 KB of it are written, so no text of the whole value is made. A map whose keys are put in order (`sortKeys`) is passed on when it has ended |

```sg
void main() {
    var doc = Json.parse("{\"name\": \"Ada\", \"page\": \"</script>\", \"tags\": [1, 2.0]}") ?? JsonValue.Null
    print(doc)
    match Json.encode(read doc, JsonOptions { indent = 2, escapeHtml = false }) {
        Ok(text) => print(text)
        Error(e) => print(e)
    }
    if Json.encodeTo(ref Stdout, read doc) is Error(e) {
        print(e)
    }
    print("")
    double zero = 0.0
    var bad = JsonValue.Array(List<JsonValue> { JsonValue.Number(1.0 / zero) })
    match Json.encode(read bad) {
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
is its owner's to do.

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
`NumberOutOfRange`, `InvalidEscape`, `LoneSurrogate`, `ControlCharacter`, `DuplicateKey(name)`, `TooDeep(limit)`,
`TrailingText` or, from a `JsonReader` given bytes that are not a text, `InvalidUtf8`. `{e}` writes them on
one line. The `JsonError` of a call that [writes](#writing) has one of `TooDeep(limit)`, `NotFinite` and
`Write(cause)`, and no place in a text: the `line` and the `column` of such a `JsonError` are 0, and `{e}`
writes its kind alone. `JsonErrorKind` is `open`: a `match` on it has a `_`.

```sg
void main() {
    var texts = List<string> {
        "[1, 2,]",
        "{\"id\": 1,\n \"id\": 2}",
        "{\"note\": 'single'}",
        "[01]",
        "[1e400]",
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
line 2, column 2: duplicate key "id"
line 1, column 10: unexpected character '''
line 1, column 3: invalid number
line 1, column 2: number out of range
line 1, column 3: half of a surrogate pair without the other
line 1, column 5: text after the value
```

What is refused:

- comments, a comma before `]` or `}`, single quotes, names without quotes, `NaN` and `Infinity`;
- a byte order mark before the value, and spaces other than the space, tab, `\n` and `\r`;
- a number with a leading zero (`01`), a lone `.` (`1.`, `.5`), beyond a `double` (`1e400`), or written as a
  whole number beyond a `long` (`9223372036854775808`); one below what a `double` holds (`1e-400`) is 0;
- a control character in a string that is not escaped, an escape JSON does not have, and half of a surrogate
  pair (`\ud800` alone);
- a name twice in one object;
- arrays and objects nested deeper than 128 (or the `maxDepth` of `JsonOptions`), so that a text cannot
  make a value deeper than the program expects.

The reader takes about the time of cJSON on a document of 34 MB, 0.96 of it
([against C](../benchmarks/against-c.md)). `Json.parse` reads the whole text first, and the
values take more room than the text (`JsonReader`, above, reads a stream): about 10 to 30 bytes for each byte of it (a
`JsonValue` takes 32 bytes, and each array and each object with members is a block of its own), so 10 MB of
zeros in an array take about 170 MB, as a tree of values does in Go or Rust too. A program that reads JSON from outside bounds
the length of the text before it reads it.

A key in an error is shown with the characters a reader does not see escaped (`duplicate key "a\u202eb"`).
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
    match Json.parse(read text) {
        Ok(_) => print("read")
        Error(e) => print(e)
    }
    var value = Json.parse(read text, options) ?? JsonValue.Null
    print((Json.encode(read value, options) ?? "").length())
    match Json.encode(read value) {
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
