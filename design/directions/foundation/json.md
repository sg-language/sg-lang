# JSON

*Part 4 of [the foundation](README.md). Written on 7 December 2026, before any of it was built, and gone over
together when the part started, on 9 December 2026 (choice
[3069](../../decisions/2026-12-07.md#the-tagline-and-the-foundation)): every proposal on it is decided, each marked
where it stands ([choices 3232 to 3247](../../decisions/2026-12-09.md#the-start-of-the-part-of-json)), and
[what grows without breaking](#what-grows-without-breaking) was written then. Read against the language of that day,
three things changed: a whole number past a `long` is an error in a `JsonValue` ([proposal 2](#the-calls)), the
errors of one value are kept up to `maxErrors` ([proposal 9](#the-options)), and a value is read in place from a
reader that lends ([proposal 15](#reading-in-place)). It is built on [`fields.md`](fields.md): the two interfaces,
the model, the rules of reading, and the words `as "name"` and `skip` (choices 3083 and 3084), built in its first
three slices; its proposals 12 and 13 are set out here for JSON. Four of its proposals were decided before the part
started (choices
[3085 to 3088](../../decisions/2026-12-07.md#four-choices-of-json-before-its-part)): `Json.parse` stays and `toJson` goes ([proposal 2](#the-calls)), a union is named by
`"type"` ([proposal 5](#reading-into-a-type)), and JSON is escaped for HTML by default and a value from a stream
stops at 1 MiB ([proposal 9](#the-options)). Its first slice, the reader of bytes, was built the day the part
started ([choices 3248 to 3251](../../decisions/2026-12-09.md#the-first-slice-of-json)); its second, the writer, and
its third in three parts, a type written, a type read and a `JsonValue` read as a type is, the day after
([choices 3252 to 3256](../../decisions/2026-12-10.md#the-second-slice-of-json), [3257 to
3260](../../decisions/2026-12-10.md#a-type-written-as-json), [3263 to
3267](../../decisions/2026-12-10.md#a-type-read-from-json) and [3268 to
3272](../../decisions/2026-12-10.md#a-jsonvalue-read-through-decode)), and its fourth, the streams, that day
too ([choices 3289 to 3292](../../decisions/2026-12-10.md#json-from-a-stream)); its fifth and last, reading in
place, on 11 December ([choices 3297 to 3303](../../decisions/2026-12-11.md#a-value-of-json-read-in-place)).*

**On this page:** [What it is for](#what-it-is-for) · [Where SG stands](#where-sg-stands) ·
[How others do it](#how-others-do-it) · [The calls](#the-calls) · [Reading into a type](#reading-into-a-type) ·
[Writing from a type](#writing-from-a-type) · [The options](#the-options) ·
[Tokens](#a-reader-and-a-writer-of-tokens) · [Streams](#streams) ·
[Reading in place](#reading-in-place) · [Limits](#limits) · [Speed](#speed) ·
[What changes for a program](#what-changes-for-a-program-today) · [Not taken](#not-taken) ·
[What grows without breaking](#what-grows-without-breaking) ·
[What the language gains](#what-the-language-gains) · [What it costs](#what-it-costs-and-how-it-is-measured) ·
[The slices](#the-slices)

## What it is for

JSON is how most programs talk over HTTP, how many keep their settings, and how a line of a log is written for a
machine to read. A server reads the body of a request into the type its endpoint asks for and writes its answer
from a type, many thousand times a second, and every body comes from someone who may mean harm.

The aim: a type read from JSON and written to it with one call and no line for each field; reading that holds no
more than the value it gives; a reader and a writer of tokens beneath, for what a type does not fit; files and
connections read and written as streams; every limit that input from outside needs; and all of it faster than
every rival.

## Where SG stands

- `std.json` reads a text into a `JsonValue` (`Json.parse`) and writes one back (`toJson` when the part started,
  `Json.encode` since its second slice), strictly as RFC 8259 writes it: a name given twice in one object is an error, nesting stops at 128 unless `JsonOptions.maxDepth`
  says another depth, and a value however deep is read and written without running out of stack. A number
  written as a whole number is an `Integer`, a `long` or an error since the first slice, and one with a fraction
  or an exponent a `Number` ([JSON](../../../website/docs/library/json.md)).
- `JsonReader` gives the tokens of values written one after another, over bytes that may grow between two
  calls (`more`, `rebase`); the jq trial is built on it (choice 1814). Since the first slice a token lends from
  the bytes and owns nothing; before it, a name or a string was a new `string`, and a number a copy of its text.
- When the part started nothing read into a struct: a program wrote its `fromJson` by hand, some sixty lines for
  twenty fields. Nothing wrote one either, and its `toJson` was as long. Since the first part of the third slice
  `Json.encode` writes any type that names `IEncodable`, and since the second `Json.decode` reads any that names
  `IDecodable`.
- `Json.parse` takes a `string`, which was checked to be UTF-8 when it was made, so the bytes of a body are
  looked at once to become a text and again to become a value; the reader of tokens takes bytes since the first
  slice.
- When the part started `toJson` made the whole text before it was written, so writing 100 MB of records back to
  a file held 95 MB more than reading them ([library](../../../benchmarks/library.md#json)), and a `NaN` or an
  infinity was a panic when it was written. Since the second slice `Json.encodeTo` passes the text on in blocks,
  and what JSON cannot write is an error of the call.
- A number with a fraction was read by Clinger's fast path and, past it, by the C library's `strtod` after a
  copy of its text; since the first slice Eisel and Lemire's way comes between the two. It is written by
  Dragonbox, with the fewest digits that read back as the same number.
- Measured on 24 November 2026 (Apple M3 Max, 100 MB of each): SG reads records into a `JsonValue` in 0.495 s,
  serde_json into its `Value` in 0.678 s and Zig's `std.json` in 0.548 s, and is ahead of both in the four cases
  of `std/json`, holding less memory ([library](../../../benchmarks/library.md#json)). Against C it read at
  1.15 times cJSON then, every string, list and object being a block of its own and each value coming up through
  a `Result`; measured again on 9 December 2026, after the first slice, it takes 0.96 of cJSON's time
  ([against C](../../../benchmarks/against-c.md)). No case read into a type then, where serde_json is at its
  fastest; since the second part of the third slice SG reads records of 100 MB into types in 0.259 s and into a
  `JsonValue` in 0.458 s ([library](../../../benchmarks/library.md#json)), and the others are measured into types
  before the preview, when each module of the library is measured.

## How others do it

| | Into a type | Tokens and streams | Text lent from the input | Defaults that matter here |
|---|---|---|---|---|
| Rust, serde_json | `from_str`, `from_slice` through serde's derive; `Value` for any value | No reader of tokens of its own; `from_reader`, which its own documentation calls slower than reading the whole input first; `StreamDeserializer` for values one after another; `to_writer` | A `&str` field is lent when its text has no escape, and is an error when it has one; a `Cow<str>` lends or copies | Depth 128; a name twice in a struct is an error; a `NaN` is written as `null` |
| .NET, System.Text.Json | `JsonSerializer`, with a source generator for speed and for native AOT; `JsonDocument` and `JsonNode` for any value | `Utf8JsonReader` over bytes, which lends each token as its bytes and reads an escape when asked, and goes on across buffers; `Utf8JsonWriter`, which checks the structure; `DeserializeAsync` over a stream, and `DeserializeAsyncEnumerable` for the items of an array, one at a time | `JsonDocument` keeps the input and reads a value from it when asked | Depth 64; a `NaN` is an error; `<`, `>`, `&` and every character past ASCII written as `\u` escapes; under the web defaults a name matched in any case and a number read from a string |
| Go, `encoding/json` | `Unmarshal` and `Marshal`, by reflection | `Decoder.Token`; a `Decoder` reads a whole value into its buffer before it reads it into a type | `RawMessage` keeps the text of a value | Depth 10,000; `<`, `>` and `&` escaped; bytes that are not UTF-8 replaced by U+FFFD without a word; the keys of a map sorted |
| Go, `encoding/json/v2` | `Unmarshal` and `Marshal`; a type may write `MarshalJSONTo` and `UnmarshalJSONFrom` against the streams of `jsontext` | `jsontext.Decoder` and `Encoder`, token by token, over a stream | `jsontext.Value` | Bytes that are not UTF-8 and a name twice are errors; names matched exactly; nothing escaped for HTML; the keys of a map sorted only when asked |
| Zig, `std.json` | `parseFromSlice(T, ...)`, the fields walked while compiling; `Value` | `Scanner` over a whole input, and a reader over a stream | With `.alloc_if_needed`, a string with no escape is lent | A name twice and a name not known are errors |
| C and C++: simdjson, yyjson, RapidJSON | Trees, and simdjson's On-Demand, which reads a value when the program asks for it | RapidJSON's SAX; simdjson's `iterate_many` for values one after another | yyjson and RapidJSON read "in place": a string is written without its escapes over the input; simdjson writes them into one block for the document | Each is the ceiling of its kind: simdjson finds the structure with vectors, 64 bytes at a time, before it reads |

SG takes serde's way of reading and writing a type (set out in [`fields.md`](fields.md)); from System.Text.Json, a
reader that lends a token as its bytes and reads an escape only when asked, a writer that checks the structure,
and names written from a table; Go's second version's strict defaults; from Go's first version and .NET, the
characters of HTML escaped by default, and from Go's first `Decoder`, a whole value gathered from a stream before
it is read; from RapidJSON, yyjson and Rust's simd-json, reading in place; and from Jackson's limits, what they
are for, the memory, as one budget.

## The calls

1. **Four calls read a type and write one,** any type that names the interfaces of [`fields.md`](fields.md).
   *Decided when the part started ([choice 3232](../../decisions/2026-12-09.md#the-start-of-the-part-of-json)).*

   ```sg
   public struct Json {
       public Result<T, JsonError> decode<T>(read string text, JsonOptions options = JsonOptions {}) where T : IDecodable
       public Result<T, JsonError> decodeBytes<T>(read byte[] bytes, JsonOptions options = JsonOptions {}) where T : IDecodable
       public Result<string, JsonError> encode<T>(read T value, JsonOptions options = JsonOptions {}) where T : IEncodable
       public Result<void, JsonError> encodeTo<T>(ref IWriter writer, read T value, JsonOptions options = JsonOptions {}) where T : IEncodable
   }
   ```

   ```sg
   struct Order : IEncodable, IDecodable {
       long id
       string customer
       List<Line> lines = List<Line>()
       string? note = null
   }

   match Json.decode<Order>(text) {
       Ok(order) => print(order.customer)
       Error(e) => print(e)    // $.lines[2].price: must be a number (line 1, column 214)
   }
   var answer = try Json.encode(order)
   ```

   The names follow the interfaces: a value is encoded into JSON and decoded out of it. `decodeBytes` reads bytes
   that have not been made a text, as the body of a request: UTF-8 is checked where it can be wrong, inside
   strings, as they are read, so the bytes are looked at once.

   *Reading built in the second part of the third slice ([choices 3263 to 3267](../../decisions/2026-12-10.md#a-type-read-from-json)).*
   `Json.decode<T>` and `Json.decodeBytes<T>` read any type that names `IDecodable`, through a decoder of JSON
   the module keeps to itself, which steps the one `JsonReader`: no parser of its own. From bytes a name and a
   string are checked to be UTF-8 as each is stepped, in a member passed over too.

2. **`JsonValue` is a type like any other.** *Decided when the part started ([choice
   3233](../../decisions/2026-12-09.md#the-start-of-the-part-of-json)), with a whole number past a `long` made an
   error then.* It names both interfaces and writes them by hand ([`fields.md`](fields.md#the-model), proposal 4),
   so `Json.decode<JsonValue>(text)` reads any value and `Json.encode(value)` writes one, and a field of a
   type may be a `JsonValue`, for a part whose shape is not known.

   *Decided before the part started ([choice 3085](../../decisions/2026-12-07.md#four-choices-of-json-before-its-part)):* **`Json.parse(text)` stays, as the short name
   of `Json.decode<JsonValue>(text)`,** the same code, the call a program reaches for first when it reads a
   value whose shape it does not know. It gives a `JsonValue` and not a `JsonObject`, since a text of JSON may
   hold any value (`[1, 2]`, `"Ada"`, `42`), of which an object is one. **`toJson()` goes:** the text of a
   `JsonValue` is what `print(doc)` and `$"{doc}"` give, as today, with the default options, and a `string` of
   it is `$"{doc}".toString()`, as of any value. With other options (indented), or with what JSON cannot write
   given back as an error, it is `Json.encode(doc, options)`; `$"{doc}"` has no way to give an error, so a
   `NaN`, an infinity or a value nested too deep is a panic there, as today.

   *Built for writing in the first part of the third slice ([choices 3257 and
   3260](../../decisions/2026-12-10.md#a-type-written-as-json)).* `JsonValue` names `IEncodable` with an `encode`
   written by hand, so it is the `T` of `Json.encode` and `Json.encodeTo` as any type is, and a field, an item of a
   list or the value of a key of a type. `Null` is `writeNull`, so a field that holds it is left out with
   `writeNulls = false`, as any `null` is. Told to the writer call by call, a `JsonValue` took 16% longer than in
   the second slice; a module of `std` may ask whether a type parameter is one type
   (`System.typeIs<E, JsonWriter>()`, answered when the copy is compiled), and where the encoder is the writer of
   JSON a `JsonValue` walks itself into its text, as before. `toJson` is gone.

   *Read through `decode` in the third part ([choices 3268 and 3269](../../decisions/2026-12-10.md#a-jsonvalue-read-through-decode)).* `JsonValue` names
   `IDecodable`, and `Json.parse(text, options)` is `Json.decode<JsonValue>(text, options)`: one code for the
   value of a text and for a `JsonValue` that is a field, an item of a list or the value of a key of a type. From
   the decoder of JSON an array or an object is read to its end in one place, with no call of the model between
   its values (`System.typeIs<D, JsonDecoder>()`), as fast as the reader it replaces; from any other decoder it
   is read kind by kind, and gives the same value. A name given twice in one object and a number nothing holds
   are errors of the value, `Twice` and `OutOfRange`, each with its path, as in a type (proposal 6): the kinds
   `DuplicateKey` and `NumberOutOfRange` of an error of the text are gone. `-0` is a `Number`, which keeps its
   sign.

   For a `JsonValue` the decoder says the kind of the next value, which a type that takes any value asks first
   (serde's `deserialize_any`; `nextKind` in [the model as built](fields.md#formats)), and tells a number written
   without a fraction or an exponent, an `Integer`, from any other, a `Number`, as `JsonValue` does today.

   **A number written as a whole number is a `long`, or an error.** Before this part a whole number past a `long`
   became the nearest `double` without a word: `18446744073709551615` was read as `18446744073709552000.0`, so a
   `ulong` that SG wrote as a number ([choice 3210](../../decisions/2026-12-09.md#the-first-slice-of-the-fields))
   came back from a `JsonValue` as another number. It is an error, as `1e400` already is, and as a number
   that does not fit its field is in a type (proposal 3): `OutOfRange`, an error of the value, since the third
   part of the third slice. A number with a fraction or an exponent stays the nearest
   `double`, the range and the precision RFC 8259 tells a writer to expect of a reader. A program that needs the
   digits reads into a type (a `ulong`, a [`decimal`](decimal.md#read-from-outside)) or reads tokens (proposal 10),
   which keep them. Go's first version read every number of a value of any shape as a `float64` and added
   `UseNumber`; serde_json keeps the digits behind a feature of Cargo, which changes the numbers of every package of
   a program at once; Zig keeps a whole number past 64 bits as its text, in a variant of its value; .NET keeps the
   bytes of every number. `JsonValue` is not `open`, since JSON has no kind of value to come, so a variant for such
   a number could not be added once programs match on it; an error can be loosened, by an option that asks for the
   nearest `double` ([what grows](#what-grows-without-breaking)).

## Reading into a type

3. **The rules of reading of [`fields.md`](fields.md#reading) (proposal 6), in JSON.** *Decided when the part
   started ([choice 3234](../../decisions/2026-12-09.md#the-start-of-the-part-of-json)).* A member left out takes
   its field's default or is an error; `null` is a value of a `T?` alone; a name twice is an error; a member the
   type does not have, and one named as a field with `skip`, is passed over, its value still read and checked to the
   same depth; a name is matched byte for byte once its escapes are read, so `"id"` is `id`, and is a name twice
   beside it. A field of a whole number takes only a number written without a fraction or an exponent, `3` and not
   `3.0` or `3e0`, the rule by which `JsonValue` tells an `Integer` from a `Number` (serde, .NET and Go refuse them
   too; Zig takes them); a field of a fraction takes a whole number as well, and a field of a
   [`decimal`](decimal.md#read-from-outside) any number it holds exactly, and a string of one.

   *Built in the second part of the third slice ([a type read from JSON](../../decisions/2026-12-10.md#a-type-read-from-json)).* Each rule is a code
   of `DecodeError` kept with its path and its place (proposal 6). A `float` is made of the digits of the number
   and not of the nearest `double`, which would round it twice; a number below what its field holds, `1e-400`,
   is 0, and one above it `OutOfRange`. A `char` is a string of one character, and one of none or of two is
   `WrongLength`.

4. **What each type is in JSON.** *Decided when the part started ([choice
   3235](../../decisions/2026-12-09.md#the-start-of-the-part-of-json)), with the rows of [the model as
   built](fields.md#the-model).*

   | Type in SG | In JSON |
   |---|---|
   | `bool` | `true`, `false` |
   | A whole number of any width | a number with no fraction or exponent, in the range of the field |
   | `float`, `double` | a number, with the fewest digits that read back as the same number |
   | `decimal` | a number, with its digits as it holds them (`12.50`), read exactly and never through a `double`, from a string of a number too since 24 December 2026 ([`decimal.md`](decimal.md#read-from-outside)) |
   | `char`, `string` | a string; a `char` is one character |
   | `List<byte>`, `byte[]`, `byte[N]` | a string in Base64 with its padding (RFC 4648), as .NET and Go write bytes; serde writes a list of numbers. A `byte[N]` is read back only from exactly N bytes |
   | `T?` | `null`, or what `T` is |
   | `T*`, `shared T` | what it owns |
   | `List<T>`, `T[]`, `T[N]`, `HashSet<T>`, a tuple of 2 to 8 | an array; a tuple's and a `T[N]`'s are as long as their types |
   | `HashMap<K, V>` | an object; a key that is a whole number, an enum or a distinct type is written as a string (`"12"`, `"Open"`) and read back from one, as serde, .NET and Go do |
   | A struct | an object, its members written in the order of its fields and read in any order |
   | An enum | the name of its variant, as a string; a flags enum, an array of the names it holds |
   | A union | an object whose first member names the variant, then what the variant carries (proposal 5) |
   | `DateTime`, `DateTimeOffset` | a string in RFC 3339, a moment of the model ([`fields.md`, proposal 15](fields.md#kinds-of-their-own)) |
   | `Uuid` | a string, its text of RFC 9562 ([`uuid.md`](uuid.md#its-text-and-its-bytes)) |
   | `Duration`, `SocketAddress` | a string, the text each prints (`"1.5s"`, `"127.0.0.1:8080"`), read back by its `parse` ([`fields.md`](fields.md#the-model), proposal 4, as built on 9 December 2026); an `Instant` is in no format, a moment of this machine's clock alone (choice [3216](../../decisions/2026-12-09.md#the-second-slice-of-the-fields)) |

   A distinct type is what its type is. The rows of `decimal` and `Uuid` come with their types, each a variant of
   [the kinds of their own](fields.md#kinds-of-their-own) then, in the same version as the type. The names written
   are those of [the table of names](fields.md#reading)
   (proposal 7), in the case the options ask for (proposal 9), and `as "name"` wins over every case.

   *Written since the first part of the third slice ([choice
   3257](../../decisions/2026-12-10.md#a-type-written-as-json)),* every row but those of `decimal` and `Uuid`, which
   wait for their types. A `float` is written in the fewest digits that read back as the same `float`, a `ulong`
   with all its digits, and a `double` always with a `.` or an exponent. The key of a map is a text, a `char`, a
   whole number, a variant of an enum or a distinct type of one of them; the compiler takes no other for a map that
   is written, and an `encode` written by hand that gives another is a panic. A `JsonValue` is the value it is. A
   window of an array, being a borrow, is the `T` of no call: it writes itself through a writer,
   `items.encode(ref writer)`.

   *Read since the second part ([choice 3265](../../decisions/2026-12-10.md#a-type-read-from-json)),* each row from what it is written as. Bytes
   are read from Base64 with its padding and in the standard alphabet, what `Base64.decode` reads, and no other
   way: a string without its padding, in the alphabet of URLs, or with a space in it is `InvalidText`, so that
   each set of bytes has one text. The key of a map that is a whole number is read from its string, `"12"`, a digit
   at a time, and `"012"`, `"1.0"` and `""` are no key of one; a key twice, also once its escapes are read, and an
   item twice in a set are `Twice`. A `JsonValue` is read in the third part.

5. **A union carries its tag inside:** `{"type":"Circle","radius":3}`, and `{"type":"Empty"}` for a variant that
   carries nothing. *Decided when the part started ([choice
   3236](../../decisions/2026-12-09.md#the-start-of-the-part-of-json)).*

   ```sg
   union Shape : IEncodable, IDecodable {
       Circle(double radius)
       Rect(double width, double height)
       Empty
   }
   ```

   It is the shape TypeScript's unions, the `discriminator` of OpenAPI and .NET's polymorphism (`$type`) use, so a
   client in another language reads it as an object with a member that says its kind; in SG every variant carries
   named fields, so every union can be written so, which serde cannot promise for its own. The tag is written
   first. When reading, it may come anywhere among the members: when it is not first, the decoder looks ahead in
   the input it holds for it, and goes back, which costs a scan of the object and keeps nothing, since every
   value is read from a buffer (proposal 12). serde holds the members in values of its own until it finds the tag,
   which makes such unions slow; .NET refuses a tag that is not first unless told. A database may give the members of
   an object in another order (PostgreSQL's `jsonb` keeps them by length), and a reader must still read it.

   *Decided before the part started ([choice 3088](../../decisions/2026-12-07.md#four-choices-of-json-before-its-part)):* the member is named `"type"`, for every union; a
   variant with a field of that name outside is an error of the union, found when it is compiled. Another name
   for one union waits until a program needs one; it comes then as a word on the union, as `as "name"` is on a
   field ([what is deferred](../../deferred.md)), since an option of the format would name the tag of every union
   in a value at once and could not be checked when the program is compiled.

   *Written since the first part of the third slice ([choice
   3258](../../decisions/2026-12-10.md#a-type-written-as-json)).* The member follows the case of the names, so that
   an object has its names in one case: `"type"` as written, in snake_case and in kebab-case, `"Type"` in
   PascalCase and `"TYPE"` in UPPER_SNAKE_CASE; the name of the variant is in that case too, `{"type":"paid_late"}`.
   The error of a field of that name is for `type`, `Type` and `TYPE` alike, in a union that names `IEncodable` or
   `IDecodable`, since any of the three is the member in one of the cases; what a variant carries takes no
   `as "name"`, so no other spelling reaches it.

   *Read wherever it comes since the second part ([a type read from JSON](../../decisions/2026-12-10.md#a-type-read-from-json)).* Where the
   member is the first, it is read and the rest follows. Where it is not, the decoder steps ahead through the
   object for it, reads the name of the variant, and puts the reader back at the first member: the arrays and
   objects open are what they were there, so going back is one position, and nothing is kept. The member is
   passed over when the members are read, and a second one is `Twice`. An object without it is `Missing` at
   `type`, and a name the union does not have `UnknownVariant`; either way the object is passed over and the
   reading goes on. A name written with an escape, `"\u0074ype"`, is the member too.

6. **An error of reading is a `JsonError`.** *Decided when the part started ([choice
   3237](../../decisions/2026-12-09.md#the-start-of-the-part-of-json)).* It holds, for an error of the text (its
   syntax, a limit), its kind, its line and its column, as today; for the errors of a value
   ([`fields.md`](fields.md#reading): a member missing, a `null` in a field that is not a `T?`, a value of another
   kind or out of range, a name twice, a name not known when that is refused), each with its code, its path
   (`$.lines[2].price`), and its line and column, gathered as `fields.md` proposes. No value from the input is put
   into an error; a name from it is written with what cannot be seen escaped, as the errors of `std.json` are today.
   *As [the fields built it](fields.md#reading) (choice 3213),* the `decode` of a type gives one code, a
   `DecodeError`, and the decoder of JSON keeps every error of the value with its path and its place, up to
   `maxErrors` (proposal 9), and puts them into the `JsonError` the call gives; how a `JsonError` holds them is set
   by the slice that reads a type.

   *Set and built in the second part of the third slice ([choices 3263 and 3264](../../decisions/2026-12-10.md#a-type-read-from-json)).* The
   errors of a value are in the kind of the error, `JsonErrorKind.InvalidValue(List<JsonValueError> errors)`,
   in the order of the text; the `line` and the `column` of the `JsonError` are those of the first, and `{e}`
   writes the first and how many more there are. A text that is not JSON is that error alone, with no list, also
   when values before the mistake were wrong, so a `match` on the kind tells a body that is not JSON from one
   whose values are not taken ([choice 3093](../../decisions/2026-12-08.md#checks-of-what-a-request-sent)). A
   `JsonValueError` is a type of `std.json`: `code`, `path`, `line` and `column` (and, since [16 December
   2026](../../decisions/2026-12-16.md#the-errors-of-the-framework), `pointer`, the same place as a JSON Pointer,
   `check`, the code of a check of `IValidatable`, and `message()`), written as
   `$.lines[2].price: must be a number (line 1, column 40)`, its message from the code and from what was read
   for (`must be from 0 to 255`, `must be a string`, `is missing`). Nothing of a path is kept while a value is
   read: when the reading has ended with errors the text is walked once more, token by token, and each error,
   kept with where the reader was, is given the arrays and objects open there as its path and the start of its
   token as its place. A member left out is placed at the end of its object. A name of the text in a path that
   is not written as an identifier is, the key of a map among them, is in brackets, `$.counts["two words"]`,
   escaped as the errors of the text escape a name, and cut after 64 bytes.

   *Since the third part ([choice 3268](../../decisions/2026-12-10.md#a-jsonvalue-read-through-decode)),* the errors of a `JsonValue` are among them: a name
   given twice is `$.id: is given twice (line 3, column 3)` and a whole number past a `long`
   `$.big[1]: must be from -9223372036854775808 to 9223372036854775807 (line 1, column 42)`, from `Json.parse`
   and from a `JsonValue` inside a type alike, every one of them up to `maxErrors`. A limit of memory passed is
   an error of the text, `TooLarge(limit)`, placed where the reading stopped.

## Writing from a type

7. **A value is written as it goes, into a buffer that is used again.** *Decided when the part started ([choice
   3238](../../decisions/2026-12-09.md#the-start-of-the-part-of-json)).* `encode` writes into the writer's buffer
   and makes the text from it; `encodeTo` passes the buffer to the `IWriter` each time it holds a block, so a value
   of any size is written with a buffer of one size, and the 95 MB that `copy` holds today go. A name is copied from
   the type's table with its quotes and its colon, no character of it looked at: no name, written or given by `as`,
   holds one that needs an escape ([`fields.md`](fields.md#words-on-a-field), proposal 9).

   *Built for a `JsonValue` in the second slice ([choice 3253](../../decisions/2026-12-10.md#the-second-slice-of-json)).* `Json.encode(value, options)`
   and `Json.encodeTo(ref writer, value, options)` take a `JsonValue` from that slice on, and any type that
   names `IEncodable` from the third, with the same spelling. `encodeTo` passes the text on each time 64 KB of it
   are written, and the 95 MB of `copy` are gone: 799 MB where `toJson` and `print` hold 896.

   *Built for a type in the first part of the third slice ([choice
   3257](../../decisions/2026-12-10.md#a-type-written-as-json)).* The name of a field is one copy from the table
   of the type, with its comma, its quotes and its colon, `,"id":`, in the case the options ask for:
   `TypeNames.label(index, case)` gives it, a call of the table beside `name`. On lines, or with
   `writeNulls = false`, a name is written in its parts. `encodeTo` writes through an encoder of its own, which
   holds the stream and passes each 64 KB on; a map whose keys are put in order is passed on when it has ended.
   Records of 2 MB held in types are written in 2.34 ms where the same records in a `JsonValue` take 2.70 ms, and a
   record of 458 bytes in 537 ns where it takes 598.

8. **An error of writing is a value, not a panic:** a `NaN` or an infinity, which JSON cannot write (serde writes
   `null` in its place, which changes the value without a word; .NET and Go refuse it); a value nested deeper than
   `maxDepth`, which is how a circle through `shared` values ends; and an error of the stream. *Decided when the
   part started ([choice 3238](../../decisions/2026-12-09.md#the-start-of-the-part-of-json)).* The encoder keeps the
   first, writes nothing after it, and the call gives it back ([`fields.md`](fields.md#the-two-interfaces), proposal
   2). They are panics today, and a panic stops a server with every connection on it, while a `NaN` can be made from
   what a client sent.

   *Built in the second slice ([choices 3253 and 3255](../../decisions/2026-12-10.md#the-second-slice-of-json)).* The kinds are `NotFinite`, `TooDeep(limit)`,
   which reading had, and `Write(IoError cause)`. An error of writing has no place in a text, so the `line` and the
   `column` of its `JsonError` are 0; a path is of an error of a value read (proposal 6).
   `print(doc)` and `$"{doc}"` stay panics, having no way to give an error.

   *For a type, in the first part of the third slice ([choice
   3259](../../decisions/2026-12-10.md#a-type-written-as-json)).* A value that holds itself through `shared checked`
   values ends as `TooDeep` at the limit, and the walk of it ends there too: `IEncoder` has `stopped()`, which the
   `encode` the compiler writes asks where a struct and a union begin. Before it the writer kept the error and
   wrote nothing more, but was told the value until the stack ended. What an `encode` written by hand does wrong
   to the structure (a value where the key of a map is waited for, an end that closes another kind, a value left
   open) is the program's mistake and a panic, which names `Json.encode` or `Json.encodeTo`.

## The options

9. **`JsonOptions` holds the options of both ways,** one struct as today, each default the strict and safe way.
   *Decided when the part started ([choice 3239](../../decisions/2026-12-09.md#the-start-of-the-part-of-json)), with
   `maxErrors` added then.*

   | Option | Default | What it does |
   |---|---|---|
   | `maxDepth` | 128 | As today: how deep arrays and objects are nested, in reading and in writing |
   | `indent` | `null` | As today: `null` for one line with no spaces |
   | `names` | as written | The case of every name written and read: those of fields and of variants. `NameCase.Snake` writes `accessToken` as `access_token` and the variant `PaidLate` as `paid_late`, as the APIs of GitHub and Stripe write both. A name given by `as` keeps its case |
   | `refuseUnknown` | `false` | A member the type does not have is an error, not passed over |
   | `writeNulls` | `true` | When `false`, a member whose value is `null` is left out. A type read back from it gives its `T?` fields a default, `= null` ([`fields.md`](fields.md#reading)) |
   | `sortKeys` | `false` | The keys of a `HashMap` written in the order of their bytes, so that a value gives the same text on every run, for a test, a hash or a cache; Go's first version always sorted, its second sorts when asked. It costs a sort for each map |
   | `escapeHtml` | `true` | `<`, `>`, `&`, U+2028 and U+2029 written as `\u` escapes in every text of JSON, `$"{doc}"` included, so JSON put into a page of HTML never closes a `<script>`; a reader of JSON reads the same value. Go's first version and .NET escape by default; Go's second and serde do not, and leave it to templates of HTML, which SG does not have ([choice 3086](../../decisions/2026-12-07.md#four-choices-of-json-before-its-part)) |
   | `maxErrors` | 100 | How many errors of one value are kept before the reading stops with `TooManyErrors` ([`fields.md`](fields.md#reading), choice 3194). It is the number a request is given ([choice 3093](../../decisions/2026-12-08.md#checks-of-what-a-request-sent)), so a text and a body are read alike; each error holds its path, so the limit bounds what a wrong input makes a program keep. With `1` the reading stops at the first. At least 1 |
   | `maxMemory` | `null`: 32 times the bytes of the text, and no less than 1 MiB | How many bytes one reading may count for what its value holds: its texts, the items of its lists, the entries of its maps, its boxes (proposal 16). At least 0 |
   | `maxBytes` | 1 MiB | The most bytes one value read from a stream may take (proposal 12, [choice 3087](../../decisions/2026-12-07.md#four-choices-of-json-before-its-part)) |

   The names of the options are a proposal; each is a field of the struct, as today, and a call that leaves the
   options out reads and writes the strict and safe way: `Json.encode(page, JsonOptions { indent = 2 })`. A
   default does not change once it is published ([what does not grow](#what-grows-without-breaking)), which is why
   each is the strict way from the start.

   *`escapeHtml` built in the second slice ([choice 3254](../../decisions/2026-12-10.md#the-second-slice-of-json)),* with the writer of strings, which applies
   it. *`names`, `writeNulls` and `sortKeys` built in the first part of the third ([choices 3257 and
   3258](../../decisions/2026-12-10.md#a-type-written-as-json)),* the options of writing: `NameCase` has
   `AsWritten`, `Snake`, `Kebab`, `Pascal` and `UpperSnake`, and the member that names the variant of a union
   follows it (proposal 5). With `writeNulls = false` a field that holds `null` is left out, of a struct and of
   what a variant carries; an item of a list and the value of a key are written still. `sortKeys` puts the members
   of a `JsonObject` in order as it does the keys of a `HashMap`; it does not put the items of a `HashSet` in
   order, since an encoder is told a list and cannot tell a set from one, and it stays so ([choice
   3262](../../decisions/2026-12-10.md#a-type-written-as-json)). *`refuseUnknown` and `maxErrors` built in the
   second part ([a type read from JSON](../../decisions/2026-12-10.md#a-type-read-from-json)),* with `names` read as it is written. With as
   many errors kept as `maxErrors` says the reading stops, and the list of that length says so: no kind of its
   own tells it. A `maxErrors` below 1 is a panic, as a `maxDepth` below 1 is. *`maxMemory` built in the third
   part ([choices 3269 to 3271](../../decisions/2026-12-10.md#a-jsonvalue-read-through-decode)),* a `long?`: `null` leaves the limit to the length of the text, 0
   lets nothing be kept outside the value itself, and a limit below 0 is a panic. *`maxBytes` built in the
   fourth slice ([JSON from a stream](../../decisions/2026-12-10.md#json-from-a-stream)),* a `long`: the most
   bytes of a value read from a stream, of the one value `decodeFrom` reads and of each value of a
   `JsonValues<T>` on its own, the spaces around and between them not counted ([choice
   3293](../../decisions/2026-12-10.md#the-one-value-of-a-stream-is-looked-for)); 0 is a limit and a value below it a panic.

## A reader and a writer of tokens

10. **`JsonReader` reads bytes and lends its tokens.** *Decided when the part started ([choice
    3240](../../decisions/2026-12-09.md#the-start-of-the-part-of-json)).* It is the reader beneath everything else,
    given `read byte[]` (a text by `text.asBytes()`), with UTF-8 checked inside strings as it goes. A name, a string
    and a number are lent as the bytes they are written with, with whether an escape is among them; their text is
    read only when it is asked for, into a new `string` or the program's own buffer. A program that compares a name
    with its own looks at the bytes and allocates nothing, as with `Utf8JsonReader`'s `ValueSpan`, `ValueIsEscaped`
    and `CopyString`. A number is read when asked, as a `long`, a `double` or a `decimal`, from its bytes, with no
    copy, or kept as it is written, as jq keeps it. A token lends from the text it was given, so the reader still
    keeps no text, and `more` and `rebase` stay: the text grows between two calls, and a token is used before the
    next.

    *Built in the first slice ([choices 3248 to 3250](../../decisions/2026-12-09.md#the-first-slice-of-json)).*
    `reader.next(bytes, more)` gives a `JsonToken` that borrows from `bytes`. A name and a string are a
    `JsonText`: `written`, the text between the quotes as it is written, and `escaped`, whether a `\` is in it.
    It is a `read string` and not bytes, since the reader checks a name and a string to be UTF-8 as it lends them
    and bytes would lose that; `name.equalsText("id")` holds it to a text with the escapes read and allocates
    nothing, `name.toString()` gives the text as a new `string`, and `$"{name}"` writes it where the program
    writes. A number is `Number(read string text)`, the text it is written with, which `long.parse` and
    `double.parse` read as they read any text, and `decimal.parse` once it is built. A token is used before the
    bytes it was lent from change, which the compiler holds a program to. With `more`, an escape the end of the
    bytes cuts is `UnexpectedEnd` too, where it was an `InvalidEscape` before the slice.

11. **`JsonWriter` writes tokens:** the beginning and the end of an object and of an array, a name, a string, a
    whole number, a fraction, a decimal, a truth value and `null`, into its buffer, passed on to an `IWriter` when
    asked (`flushTo`), or to an `IAsyncWriter` with `await` (`flushToAsync`). *Decided when the part started
    ([choice 3240](../../decisions/2026-12-09.md#the-start-of-the-part-of-json)).* It checks the structure (a name
    before each value of an object, a value after each name, nothing after the end), so that what it gives is JSON:
    a mistake is the program's, and a panic, as adding a member twice is today. It is the `IEncoder` of JSON
    ([`fields.md`](fields.md#formats), proposal 13), so an `encode` written by hand writes through it, and a program
    that writes JSON without a type uses it directly. The check costs a bit for each level open; if it costs more
    than 1% on the records, the `encode` the compiler writes, right by how it is made, is spared it.

    *Built in the second slice ([choices 3252 and 3256](../../decisions/2026-12-10.md#the-second-slice-of-json)).* The calls are `beginObject`, `endObject`,
    `beginArray`, `endArray` and `name`, as the tokens of the reader are named, and `writeString`, `writeLong`,
    `writeUlong`, `writeDouble`, `writeBool` and `writeNull`, as `IEncoder` names them; `take()` gives the text or
    the error the writer kept, `text()` lends what is written, `flushTo` and `flushToAsync` pass it on, and
    `error()` says what stopped the writing. A writer writes one value; a name written twice is not looked for. The
    check cost 4% on the records when a `JsonValue` was written through it, so a `JsonValue`, right by what it is,
    is written into the writer's text without it, as the `encode` the compiler writes will be. A decimal waits for
    its type, and naming `IEncoder` for the third slice.

    *It names `IEncoder` since the first part of the third slice ([choices 3257 and
    3260](../../decisions/2026-12-10.md#a-type-written-as-json)).* The calls of the second slice are those of the
    interface where the two name the same thing, and the rest of its 29 are beside them: a list is an array, a
    struct and what a variant carries an object, and a map an object whose keys come as values, so
    `order.encode(ref writer)` writes a type in the middle of a program's own tokens. The `encode` the compiler
    writes is held to the structure as one written by hand is, and is not spared the look as this proposal first
    said: the two write through the same calls, and a type the compiler wrote the `encode` of may hold a field
    whose type wrote its own, so the writer keeps what it waits for through both. What the look costs a type was
    not measured apart; a type is written 10% to 14% sooner than the same value walked as a `JsonValue`, which is
    spared it.

## Streams

12. **A value from a stream is gathered whole, then read.** *Decided when the part started ([choice
    3241](../../decisions/2026-12-09.md#the-start-of-the-part-of-json)).* `Json.decodeFrom<T>(ref IReader reader)`
    and `await Json.decodeFromAsync<T>(ref IAsyncReader reader, token)` fill a buffer until the value ends,
    which a scan finds that keeps its depth and whether it is inside a string from one read to the next, so each
    byte is scanned once; then the value is read from the buffer, as from a text. Only spaces may follow it. Go's
    first `Decoder` does the same. Reading from a buffer that holds the whole value is what lets a union look ahead
    (proposal 5) and a value be read in place (proposal 15), and what lets `decode`, which does not wait, read from
    a connection that does. The scan holds the limits as the bytes come: deeper than `maxDepth` or longer than
    `maxBytes` is an error then, so a client that sends bytes for ever is stopped at the limit and not when memory
    runs out. `maxBytes` is 1 MiB by default, the body of a request in `HttpOptions.maxBodyBytes`; a program that
    reads a larger file says so, `JsonOptions { maxBytes = 200000000 }` ([choice
    3087](../../decisions/2026-12-07.md#four-choices-of-json-before-its-part)). A value read from a text or bytes in
    memory has no such limit; its size is the caller's. The calls that wait, `decodeFromAsync` here and `nextAsync`
    in proposal 13, ask `ISendable` of the type beside `IDecodable`, as every async function that gives a `T` back
    does: what comes back from a task owns all it holds ([what an async call is
    given](../../rules/concurrency.md#what-an-async-call-is-given)). *Built in the fourth slice ([JSON from a
    stream](../../decisions/2026-12-10.md#json-from-a-stream)), and as it is here since [choice
    3293](../../decisions/2026-12-10.md#the-one-value-of-a-stream-is-looked-for).* After the value the stream is read to
    its end and not kept, and anything but a space there is `TrailingText`: the value and the errors are those
    `Json.decodeBytes` gives of the same bytes, however many each read gives, and a stream that stays open
    after its value is read with `JsonValues<T>`, which gives a value when it has ended. Since the stream is
    read to its end, the end of the value is looked for by the scan only in a stream longer than `maxBytes`;
    of a shorter one the decoder is tried on the whole, and says where the value ended. `maxBytes` bounds the
    bytes of the value, the spaces around it not counted, and a longer one is `TooLong(limit)` when that many
    have come, told where the value starts; an error of the stream is `Read(cause)`.

13. **Values one after another,** a type at a time: JSON Lines, values parted by spaces as jq reads them, and the
    items of one array at the top, read one at a time as .NET's `DeserializeAsyncEnumerable` reads them, so a file
    of a million records is read with the memory of one. *Decided when the part started ([choice
    3241](../../decisions/2026-12-09.md#the-start-of-the-part-of-json)).* `JsonValues<T>` keeps the buffer and lets
    go of what it has read; `next(ref reader)` gives the next value, or `null` at the end, and
    `nextAsync(ref reader, token)` awaits it. The stream is given at each call, as the text is to `JsonReader`.
    *Built in the fourth slice ([choices 3289 to
    3292](../../decisions/2026-12-10.md#json-from-a-stream)).* What a stream is, its first byte says: one that
    starts with `[` is one array whose items are read, any other is values one after another, so arrays one
    after another are not read through it (3289). `next` gives a `Result<T?, JsonError>`, and a `T` that may be
    `null` is not read (3290). After an error of a value, `InvalidValue`, the next call gives the value that
    follows; after any other error it gives `null` (3291). An error says its line and its column in the stream,
    and the path of an item from the array, `$[2].price`: what the whole read from memory as a `List<T>` would
    say (3292). A value is tried by the decoder at once where the block holds more bytes than the last value
    had, and is gathered by a scan first where it does not, the scan of proposal 12, which holds `maxBytes` and
    `maxDepth` as the bytes come; every error is the decoder's, so a stream gives the same values and errors
    however it hands its bytes out. The items of an array of 100 MB are read in 289 ms holding 3 MB, where
    `Json.decodeBytes<List<T>>` takes 299 ms and holds 276 MB.

14. **A value to a stream:** `encodeTo` writes as it goes (proposal 7). *Decided when the part started ([choice
    3241](../../decisions/2026-12-09.md#the-start-of-the-part-of-json)).*
    `await Json.encodeToAsync(ref IAsyncWriter writer, value, token)` writes the value into the buffer
    whole, then awaits its writing: an `encode` does not wait, so it cannot hand its buffer on half way, and an
    answer of HTTP is written so. A value too large to hold is written in parts, with a `JsonWriter` and
    `flushToAsync` between the items of an array. *Built in the fourth slice ([JSON from a
    stream](../../decisions/2026-12-10.md#json-from-a-stream)):* the text is passed on in one write, an error of
    the stream is `Write(cause)`, and of a value JSON cannot write nothing is passed on.

## Reading in place

15. **A type that carries a borrow is read in place, from a reader that lends** (the JSON side of
    [`fields.md`](fields.md#reading-without-a-copy), proposal 12). *Decided when the part started ([choice
    3242](../../decisions/2026-12-09.md#the-start-of-the-part-of-json)), in the form a type parameter allows today.*
    `Json.inPlace(ref bytes)` gives a reader over bytes the program owns and may write over, which names
    [`ILendingDecoder`](fields.md#reading-without-a-copy), and the type reads itself from it:

    ```sg
    struct Login<from input> : IDecodable {
        read string user
        read string password
    }

    var reader = Json.inPlace(ref body)
    match Login.decode(ref reader) {
        Ok(login) => check(login.user, login.password)
        Error(code) => return Error(reader.error(code))
    }
    ```

    A string with no escape is lent where it lies; one with escapes is written without them over its own bytes,
    which it never makes longer, and lent from there, as RapidJSON, yyjson and Rust's simd-json read in place.
    A field that owns its text (`string`) is copied, as anywhere. The bytes are not JSON after it, and stay
    borrowed while the value lives, which ownership checks. The reader reads one value: when the value ends it looks
    at what follows, and anything but spaces is an error of that `decode`, so `Ok` says the bytes held one value and
    nothing more, with no second call to forget. `decode` gives a code, as every `decode` does, and
    `reader.error(code)` the `JsonError` of it, with every path and place.

    *Built in the fifth slice ([choices 3297 to
    3303](../../decisions/2026-12-11.md#a-value-of-json-read-in-place)).* The reader is a `JsonInPlace`, over the
    decoder of `Json.decodeBytes`, so the two accept the same texts and give the same errors. It writes bytes it
    also lends, which [a value that holds a `ref`](../../rules/ownership.md#borrows-that-do-not-go-together) may
    not: the checker lets two types of `std` do it, by their names, and they check when the program runs that
    nothing lent is written. Bytes in Base64 are lent the same way, read over their own string. What is written
    over is kept until the reader ends, so an error says its place in the text as it was sent. Text after the
    value is `WrongLength` to the `decode`, and an error the decoder kept on the way is given by the call that
    reads the end of the value.

    The page first wrote one call, `Json.decodeInPlace<Login>(ref body)`, which cannot be written: a type parameter
    that the result of a function names is not a type that carries a borrow ([the slice that reads a value that
    borrows](../../decisions/2026-12-09.md#reading-a-value-that-borrows-from-its-input), choice 3214). The rule
    could be widened for a result that borrows from a parameter, a change to what ownership checks, for one line of
    a program. It is not widened now; the call can come later beside the reader and break nothing ([what is
    deferred](../../deferred.md)). An async function gives no borrow back either ([what an async call is
    given](../../rules/concurrency.md#what-an-async-call-is-given)), so the body of a request is read in place in
    two steps whichever way JSON reads it: the body is awaited, then read where it lies, which
    [`http-framework.md`](http-framework.md#the-context-of-a-request) sets out when its part starts.

## Limits

16. **The memory one reading takes is bounded.** *Decided when the part started ([choice
    3243](../../decisions/2026-12-09.md#the-start-of-the-part-of-json)).* The size of the input does not bound it:
    `[{},{},...]` read into a `List<Big>` whose `Big` has fifty fields with defaults makes some 400 bytes from every
    3, and a body of 30 MB would take 4 GB; into a `JsonValue`, `0,` makes 32 bytes from 2. Every list, map and
    string the decoder fills draws from a budget, and past it the reading stops with `TooLarge`. By default the
    budget is a multiple of the input, which the slice sets from what real documents need (canada, citm_catalog,
    twitter, the records of the trials) with room over; `maxMemory` sets another. It costs a subtraction and a
    comparison for each allocation, not for each value. Jackson limits the tokens since 2.15 (a number of 1,000
    characters, a string of 20 million, 1,000 levels); SG limits what they are for, with one number.

    *Built in the third part of the third slice ([choices 3269 to 3272](../../decisions/2026-12-10.md#a-jsonvalue-read-through-decode)).* A decoder is asked for
    room before an item of a list, an entry of a map or what a box owns is kept (`IDecoder.reserve`,
    [`fields.md`](fields.md#formats)), and counts the texts it gives itself; past `maxMemory` the reading stops
    with `TooLarge(limit)`. Without a limit said a reading may count 32 times the bytes of its text, and no less
    than 1 MiB. Documents count 2 to 5 times their bytes read into a `JsonValue` (citm_catalog 1.8, twitter 2.0,
    canada 2.4, the records of the trials 4.9), and no text makes a `JsonValue` count more than 32 times: an
    object of one member around another, `{"":` and `}`, is 5 bytes and counts 160. So `Json.parse` refuses no
    text for its memory unless a limit is said, and a type is held to what a `JsonValue` of the same text could
    take; the 1 MiB lets a short text be read into a type whose values are large. What is counted is what the
    value holds, an item by the bytes it is held in and a text by its length, so that a text is read or refused
    the same on every machine: the room a list keeps for the items to come is not counted, and the memory held
    is 1.4 to 2.6 times what is counted, 4 times at the worst. It costs a subtraction and a comparison for each
    item and each text, as it turned out, and not for each allocation: 2% of the time of reading into a type,
    and nothing a `JsonValue` shows.

17. **The time of a reading follows the length of its input, whatever the input holds,** each a test that CI runs: a
    number of a million digits, a string of a million escapes, a name of a megabyte, a hundred thousand members not
    known, a union whose tag comes last in a large object (a union inside unions looks ahead at most once for each
    level, so never more than `maxDepth` times the input). *Decided when the part started ([choice
    3243](../../decisions/2026-12-09.md#the-start-of-the-part-of-json)).* The names of a type are found by the table
    made when it is compiled, with no hash; the keys of a `HashMap` by a hash with a secret key, SipHash once they look chosen
    ([`HashMap`](../../rules/collections.md#hashmap-and-hashset-in-compiled-code)), so keys chosen by a client
    cannot all collide. Depth stays as it is (128, the stack looked at so a value however deep is an error and never
    a crash).

    *The test is built in the third part ([a `JsonValue` read through `decode`](../../decisions/2026-12-10.md#a-jsonvalue-read-through-decode)):*
    `json_reads_in_the_time_of_its_length` of `tests/cli.rs` reads 28 texts at 250 KB and at 2 MB, into a type
    and into a `JsonValue`: a number of two million digits, a string of escapes, a name of two megabytes kept,
    passed over and refused, members the type does not have, one name over and over, a union known by its last
    member, the same inside a hundred unions known the same way, arrays to the depth allowed, a hundred errors at
    the end of a long list. Each takes 7 to 10 times as long for 8 times the bytes, and the test fails past 32.
    The unions inside unions are read at 316 ns a byte where one is read at 6, the bound above reached: only a
    type that holds itself through a union can be sent it, and a lower `maxDepth` bounds it.

18. **Every way in is fuzzed.** *Decided when the part started ([choice
    3243](../../decisions/2026-12-09.md#the-start-of-the-part-of-json)).* The `json` target of `fuzz/` reads into a
    type that holds every kind of field, a union and a map, reads in place, gathers values from a stream given a
    byte at a time, and writes back what it read; what `Json.decode<JsonValue>` reads is held to what `Json.parse`
    read before this part, but for a whole number past a `long` (proposal 2), and the cases of JSONTestSuite stay.
    *Since the third part of the third slice* the type of the harness holds a `JsonValue?`, a list and a map of
    `JsonValue`, is read with a limit of memory of twice the bytes and of none, and a `JsonValue` is read with as
    much memory as the text has bytes: the value or the error it is without a limit, or `TooLarge` with that
    limit. *Since the fourth slice* any bytes are read as a stream too, given all at once, a byte at a read and
    a few at a read: the three give the same values and the same errors, nothing follows an error that is not of
    a value, an array read an item at a time gives the items and the errors of the list `Json.decodeBytes`
    reads of it, and `decodeFrom` gives what `decodeBytes` does, with a `maxBytes` of the bytes between the
    spaces around the value, of one less and of half of them too, where it is `TooLong` of a value that is
    longer and of no other; the limit of the memory, where the options set none, is of the bytes of the value
    in the one and of the text in the other. *Since the fifth slice* any bytes are read in place into the same
    type and give the value or the error `Json.decodeBytes` gives; a type that borrows its texts is read in
    place and held to its twin that owns them; and a text and bytes are lent at the top.

## Speed

The rivals are serde_json with its derive, System.Text.Json with its source generator, both versions of Go's,
and Zig's `std.json`, each reading into a type and writing one, and each reading into its tree, as SG does
today; simdjson and yyjson are the ceiling, as C is. What decides the speed is no tree between the input and
the type, one pass, no text copied that need not be, and names found by the table
([`fields.md`](fields.md#reading), proposal 7). Beyond that:

19. **Numbers.** *Decided when the part started ([choice
    3244](../../decisions/2026-12-09.md#the-start-of-the-part-of-json)).* A whole number is read eight digits at a
    time, the eight bytes taken as one word, checked to be digits and made a number with three multiplications
    (simdjson's way). A fraction is read by Clinger's fast path, then by Eisel and Lemire's (one multiplication by a
    power of five held in 128 bits, which Go's `strconv` and Rust's standard library use), and only what neither
    settles goes to `strtod`, rarely. A whole number is written two digits at a time; a fraction by Dragonbox, as
    now.

    *Its reading built in the first slice ([choice 3251](../../decisions/2026-12-09.md#the-first-slice-of-json)).*
    The digits of a number are read as the reader goes over it, and `Json.parse` makes its `double` of them with
    no second look at the text: Clinger's fast path written in SG, then Eisel and Lemire's by
    `System.nearestDouble`, a call of `std` alone, and the text read by `double.parse` only when its digits are
    more than 64 bits hold or the way does not settle it. `double.parse` takes the same way after its own fast
    path, for every program: the table of five to the -342 up to the 308, 10 KB, is in a program that reads a
    `double`.

    *Its writing built in the second slice ([the record](../../decisions/2026-12-10.md#the-second-slice-of-json)).* A whole number is written two digits at a
    time by every compiled program, `print(n)` and `$"{n}"` too: one division by a hundred and a pair copied from a
    table of 200 bytes, the digits counted four at a time by comparing.

20. **Strings eight bytes at a time.** *Decided when the part started ([choice
    3244](../../decisions/2026-12-09.md#the-start-of-the-part-of-json)).* The quote, the backslash and a control
    character are found in a word of 64 bits (and a byte past ASCII, where UTF-8 is checked), and the runs between
    them copied whole, in reading and in writing. Vectors of 16 bytes, through [the door of
    `vector`](../../rules/c-and-the-machine.md#vectors-of-c-as-built) as the check of UTF-8 does ([choices 2421 to
    2426](../../rules/input-output.md#files-and-input-in-compiled-code)), only if measurement shows eight are not
    enough.

    *Its reading built in the first slice.* The end of a name or a string, a `\` and a control character are
    looked for in words of 64 bits; whether its bytes are UTF-8 is checked once, by `string.fromUtf8` when the
    text of a token is made of them, and not at all in `Json.parse`, whose text is UTF-8 already.

    *Its writing built in the second slice ([the record](../../decisions/2026-12-10.md#the-second-slice-of-json)).* A name or a string shorter than eight bytes
    is looked at a byte at a time, one of 8 to 16 by the two words at its ends, a longer one eight bytes at a time
    with the runs between two escapes copied whole: a text of 100 bytes is written in 18 ns where it took 58, and
    one of two in 5.4 ns where it took 4.8. Vectors were not needed.

21. **The error is small on its way up.** *Decided when the part started ([choice
    3244](../../decisions/2026-12-09.md#the-start-of-the-part-of-json)), and built so by the fields (choice 3213).*
    `decode` gives a `Result<T, DecodeError>` whose error is a code, one word; the path and the place are kept in
    the decoder and put into the `JsonError` once, at the end. A `Result` of a `long` and a code comes back in
    registers; today each value comes up in a `Result` whose error holds a `JsonError`, one of the costs that put
    `Json.parse` at 1.15 times cJSON.

## What changes for a program today

- `Json.parse(text)` stays (choice 3085). `value.toJson()` goes: `print(value)` and `$"{value}"` write
  its text, as today, and `Json.encode(value, options)` writes it indented or gives an error back
  (proposals 2 and 8). `<`, `>` and `&` are written escaped, unless `escapeHtml` is turned off (choice 3086).
  Since the second slice `Json.encode` and `Json.encodeTo` write a `JsonValue`, what closes a tag of HTML is
  escaped, and the panics of `toJson` say that `Json.encode` gives the error back; `toJson` itself went with the
  first part of the third: a program writes `$"{value}"`, or `Json.encode(value)`, where it wrote
  `value.toJson()`.
- A type that names `IEncoder` has one call more to write, `stopped()` (choice 3259), since the first part of the
  third slice, and a union that names `IEncodable` or `IDecodable` no field `Type` or `TYPE` among what a variant
  carries (choice 3258), as it had none named `type`.
- A whole number past a `long` is an error of `Json.parse`, where it was the nearest `double` (proposal 2).
- A name given twice and a number nothing holds are errors of the value since the third part of the third slice
  (choice 3268): a program matches `InvalidValue(errors)` and the `code` of each, `Twice` or `OutOfRange`, where
  it matched `DuplicateKey(name)` and `NumberOutOfRange`.
- A type that names `IDecoder` has one call more to write, `reserve(bytes)` (choice 3269): a format with no limit
  of memory gives `Ok()`.
- A token of `JsonReader` lends its bytes, and its text and number are read when asked (proposal 10): since
  the first slice `reader.next(text.asBytes())` in place of `reader.next(text)`, a `Name(name)` and a
  `String(text)` whose text is `name.toString()`, and a `Number(text)` that is lent. A program that changes the
  text while it still uses a token of it no longer compiles: it takes what it keeps first. The jq trial changed
  with it, and is measured before and after.
- The page of JSON on the site loses the walk written by hand and gains the four calls, the table of types,
  unions, the options, the tokens and streams.

## Not taken

*Decided when the part started ([choice 3245](../../decisions/2026-12-09.md#the-start-of-the-part-of-json)).*

- **Comments, a comma before a closing bracket, `NaN` written as a word, quotes of one mark** (JSON5): reading
  stays as RFC 8259 writes it, so that two readers never read one text two ways. A file of settings that wants
  comments, as .NET's do, is proposed with the settings in [`http-framework.md`](http-framework.md#settings), off for input from outside.
- **A name matched in any case, a number read from a string or written as one** (.NET's web defaults, Go's
  `,string`): one rule for names and one for numbers. A field that a reader in JavaScript must get exactly beyond
  2^53 is a `string` of the program, or a type with an `encode` of its own. *Since 24 December 2026 a `decimal`, and it
  alone, is read from a string of a number as well ([choice
  4312](../../decisions/2026-12-24.md#an-amount-written-as-a-text)).*
- **Every character past ASCII escaped** (.NET's default): text in Turkish or Japanese up to six times as long,
  for no reader that needs it.
- **A value kept as its text** (Go's `RawMessage`, serde's `RawValue`): the model of `fields.md` would have to
  know one format among the others; a `JsonValue` holds a part whose shape is not known.
- **A text lent or copied as the input decides** (serde's `Cow<str>`, Zig's `.alloc_if_needed`), **or lent or an
  error** (serde's `&str`): a field would need a type that is either, which SG does not have, and an escape from a
  client would turn a request into an error. Reading in place lends every text.
- **simdjson's two stages,** every structural character found with vectors before anything is read: they need
  the whole input and an index beside it, and their gain is in vectors, which SG reaches only through C. simdjson is measured as
  the ceiling.
- **An encoding that waits half way** (.NET's converters, which stop and go on when the buffer of a stream is
  full): every `encode` would be async, or a machine of states. A large value is written in parts (proposal 14).

## What grows without breaking

*Written when the part started ([choice 3152](../../decisions/2026-12-08.md#growing-without-breaking)) and decided
with the rest ([choice 3246](../../decisions/2026-12-09.md#the-start-of-the-part-of-json)).*

- **A call of `Json`,** a function beside the others: a value read in place by one call, should the rule of type
  parameters be widened (proposal 15).
- **An option,** a field of `JsonOptions`, with its default written where zero is not the right value ([choice
  3147](../../decisions/2026-12-08.md#growing-without-breaking)): a whole number past a `long` read as the nearest
  `double` (proposal 2), or the comments of a file of settings ([`http-framework.md`](http-framework.md#settings)).
  A call that leaves it out reads and writes as before.
- **A kind of error:** `JsonErrorKind` and `DecodeError` are `open`, so a kind a new version adds goes to the `_` of
  a program's `match`.
- **A kind of its own** ([`fields.md`](fields.md#kinds-of-their-own)): `decimal` and `Uuid` get their rows in the
  table of proposal 4 with their types, in the same version, and so does a kind that comes later, a day without its
  time.
- **Another name for the tag of one union,** a word on the union ([what is deferred](../../deferred.md)).
- **A case of names:** `NameCase` is `open`, and a case added is one more column in each table of names.
- **A type the table of proposal 4 does not take,** a field or a key of which is an error at its type today
  ([`fields.md`](fields.md#what-grows-without-breaking)).
- **A method of `JsonText`,** beside `equalsText` and `toString`: its text held to another in any case, or
  written into bytes of the program. What it holds does not change: `written` and `escaped` are read by programs.
- **A call of `JsonWriter`,** beside those of the second slice: a number as it is written, a `decimal`, a token of
  a `JsonReader` written as it was lent, values one after another from one writer, which the fourth slice looks at.
  That a writer holds the program to the structure, and that `take` gives a `Result`, does not change.

What does not grow:

- **What each type is in JSON,** the table of proposal 4: a text one version wrote is read by every later one, so
  the table is right when its slice is built or it is wrong for good. Go's first version wrote a `[N]byte` as a list
  of numbers and a slice that is `nil` as `null`, and could change them only in its second, behind options that
  keep the old way.
- **The default of an option.** A default that changed would change what a program reads and writes without a word,
  so each is the strict and safe way from its first version, and what is looser is asked for. Go's first version
  matched a name in any case, kept the last of a name given twice and replaced bytes that are not UTF-8, and its
  second could turn them off only as a new package; .NET 10 gave strictness a preset, since its defaults could not
  move.
- **The kinds of a `JsonValue` and of a `JsonToken`,** which are the kinds of value and of token JSON has: neither
  is `open`, and a program's `match` names them all.
- **A switch for the whole program.** An option is a value given to a call. serde_json's `arbitrary_precision` and
  `preserve_order` are features of Cargo: one package that turns one on changes the numbers, or the order of
  members, of every other package in the program.

## What the language gains

Nothing of its own: JSON is code of `std` over what [`fields.md`](fields.md#what-the-language-gains) adds (the two
interfaces and the code made for them, the table of names, a type that carries a borrow read in) and over what
the language has (methods with type parameters, `ref IReader`, async).

## What it costs, and how it is measured

- **Each slice before and after,** taken in turns: the four cases of `std/json` in [library](../../../benchmarks/library.md#json),
  the cases of the jq trial ([programs](../../../benchmarks/programs.md#jq)), and `json` against cJSON. A slice
  that makes one slower says so, with what it buys.
- **New cases:** the files of json-benchmark (canada, citm_catalog, twitter) read into types and into a
  `JsonValue` and written back; the small values of an API (a login of 60 bytes, an order of a kilobyte), the
  time and the allocations of one call; a million records read and written one at a time from a stream, the
  memory held. *Not measured as a set:* what each slice measured of them is in its record, the records read
  one at a time from a stream in [the fourth](../../decisions/2026-12-10.md#json-from-a-stream).
- **The size of a program and the time to compile it,** fifty types written and read.
- **At the end,** in [`benchmarks.md`](benchmarks.md): against serde_json with its derive,
  System.Text.Json with its source generator, Go's `encoding/json` in both versions and Zig's `std.json`, with
  simdjson and yyjson as the ceiling, on Linux.

## The slices

*Decided when the part started ([choice 3247](../../decisions/2026-12-09.md#the-start-of-the-part-of-json)).* The
part started before [part 3](async-function-values.md), which nothing needs before [routing](http-routing.md): JSON
is what the first three slices of the fields were built for.

1. **The reader of bytes,** tokens lent, UTF-8 checked inside strings, numbers eight digits at a time and by
   Eisel and Lemire; `Json.parse` read through it, its result unchanged but for a whole number past a `long`, an
   error from this slice on (proposal 2). Measured on the cases of today. *Built on 9 December 2026 ([choices 3248
   to 3251](../../decisions/2026-12-09.md#the-first-slice-of-json)).* A name and a string are lent as a `JsonText`
   and a number as the text it is written with (proposal 10). Read through the tokens as first written,
   `Json.parse` was 6% to 11% slower than its own parser; with a step that moves the reader itself and is put where
   it is called, and the digits of a number read as it is gone over, it reads records as fast as before (0.484 s
   and 0.480 s for 100 MB), a document a line within 1% (0.403 s and 0.406 s), and coordinates of 17 digits 18%
   faster (0.347 s and 0.285 s); the jq trial, which reads the tokens, is 2% to 6% faster and reads a text of 100
   MB in two thirds of the time. A program that reads JSON is 16 KB larger, a page, of which the table of Eisel and
   Lemire's way is 10 KB.
2. **The writer,** as it goes, its structure checked; a `JsonValue` written through it, and an error of writing a
   value. *Built on 10 December 2026 ([choices 3252 to 3256](../../decisions/2026-12-10.md#the-second-slice-of-json)).* `JsonWriter` writes tokens and is held
   to the structure of JSON; `Json.encode` and `Json.encodeTo` write a `JsonValue`, the second in blocks of 64 KB;
   `escapeHtml` came with it, and the kinds `NotFinite` and `Write`. A `JsonValue` is written without the look at
   the structure, which cost 4% on the records. Records are written 6% to 8% sooner than before the slice (0.165 s
   and 0.155 s for 100 MB, 3.12 ms and 2.87 ms for 2 MB), coordinates in the time they took (0.2330 s and 0.2333
   s), a record of 61 bytes in 91.6 ns where it took 90.8 and an order of 408 bytes in 620 ns where it took 631;
   `encodeTo` writes 100 MB in the time of `toJson` and `print` with 95 MB less held.
3. **A type read and written,** once [`fields.md`](fields.md#the-slices) has its first two slices: the encoder
   and the decoder of JSON, the table of types, unions, the options, the errors, the budget of memory;
   `JsonValue` through the interfaces, `Json.parse` read through `decode`, and `toJson` gone. *Cut in three
   before it was started ([choice 3257](../../decisions/2026-12-10.md#a-type-written-as-json)), the largest of the
   five:*
   - **A type written.** *Built on 10 December 2026 ([choices 3257 to
     3260](../../decisions/2026-12-10.md#a-type-written-as-json)).* `JsonWriter` names `IEncoder`, and
     `Json.encode<T>` and `Json.encodeTo<T>` write any type that names `IEncodable`: the table of types, a union
     with its tag in the case of the names, `names`, `writeNulls` and `sortKeys`; `JsonValue` names `IEncodable`,
     and `toJson` is gone. `IEncoder` has `stopped()`, which ends the walk of a value that holds itself. Records of
     2 MB held in types are written in 2.34 ms and a record of 458 bytes in 537 ns, 14% and 10% sooner than the
     same in a `JsonValue`, which is written in the time it took before (2.72 ms and 2.70 ms, 597 ns and 598 ns;
     100 MB read and written back in 0.623 s and 0.618 s). A program that uses `std.json` is compiled with the
     model of the formats, as one that names `IEncodable` is: 9 ms more before the C compiler starts (27 ms and
     36 ms), and a program that writes a `JsonValue` has 1,500 more lines of C, the calls of the writer that
     `sortKeys` walks it through, and is built for release in 0.706 s where it took 0.652 s, 1.6 KB larger.
   - **A type read:** `Json.decode<T>` and `decodeBytes<T>`, the rules of reading, the tag of a union wherever it
     comes, `refuseUnknown`, `maxErrors`, and a `JsonError` with its path and its list. *Built on 10 December 2026
     ([choices 3263 to 3267](../../decisions/2026-12-10.md#a-type-read-from-json)).* The decoder steps the one reader, with a copy of the
     step and of the scanners of its own, as each caller has now: a program with both readers read 3% to 6%
     slower while the scanners were shared. The errors of a value are in the kind of the error, each a
     `JsonValueError` with its path and its place, found by a second walk of the text when there is an error. A
     `decode` written by hand reads to its end what it began ([`fields.md`](fields.md#formats)). Records of 100
     MB are read into types in 259 ms where a `JsonValue` takes 458 ms, holding 265 MB where it holds 799; a
     record of 341 bytes in 684 ns where it takes 1,146; coordinates of 100 MB in 191 ms where it takes 267.
     From bytes records take 9% longer, each name and string checked. A program that uses `std.json` is
     compiled 6.5 ms later (40.8 ms and 47.3 ms before the C compiler starts), the decoder read with it.
   - **`JsonValue` read through `decode`:** `JsonValue : IDecodable`, `Json.parse` and `decode` one code,
     `maxMemory`, the tests of time, the fuzzing of a type, and the new cases of the measurements. *Built on 10
     December 2026 ([choices 3268 to 3272](../../decisions/2026-12-10.md#a-jsonvalue-read-through-decode)).* A name given twice and a number nothing holds are
     errors of the value, with their paths. A reading counts what its value holds through `IDecoder.reserve`,
     32 times the bytes of its text and no less than 1 MiB unless `maxMemory` says another. A `JsonValue` is
     read 1% to 5% sooner than before the part (records of 100 MB in 440 ms where they took 445, coordinates in
     235 ms where they took 245), the drop of an enum that holds itself looking at its tag where the value is
     dropped; a type is read 2% later, the count of each item and text (records of 100 MB in 262 ms where they
     took 258). A program that calls `Json.parse` alone has the decoder in it: 34 KB larger (140,560 bytes where
     it was 106,064) and built for release in 0.78 s where it took 0.57. A test holds 28 texts made to be slow
     to the time of their length. The new cases of the measurements, the files other libraries are measured
     with read into types, small values of an API and fifty types compiled, were not measured with the slice.
4. **Streams:** a value gathered from a stream, in both ways of waiting; values one after another; a value
   written to a stream. *Built on 10 December 2026 ([choices 3289 to
   3292](../../decisions/2026-12-10.md#json-from-a-stream)).* `Json.decodeFrom` and `decodeFromAsync`,
   `JsonValues<T>` with `next` and `nextAsync`, `Json.encodeToAsync`, `maxBytes` in `JsonOptions`, and the kinds
   `Read` and `TooLong`. Records of 100 MB, one a line, are read in 292 ms where `readLine` and `Json.decode` of
   each line take 268 ms, a stream being read from bytes, each name and string checked; as the items of one
   array in 289 ms holding 3 MB, where the whole read from its bytes takes 299 ms and holds 276 MB;
   `decodeFrom` of the whole in 301 ms, holding 276 MB (398 MB before [choice
   3293](../../decisions/2026-12-10.md#the-one-value-of-a-stream-is-looked-for), its block copied as it doubled). The place of an error in the
   stream costs 1.3% of the instructions where each value has a line and 11% for an array written indented.
   What was there before reads as it did. The test of time reads six streams at two lengths.
5. **Reading in place,** with the fourth slice of `fields.md`: the reader that lends, which writes a text without
   its escapes over the bytes it reads (proposal 15). *Built on 11 December 2026 ([choices 3297 to
   3303](../../decisions/2026-12-11.md#a-value-of-json-read-in-place)).* `Json.inPlace(ref bytes)` and
   `JsonInPlace`, with `readLentString`, `readLentBytes` and `error(code)`. Records of 100 MB read an item at a
   time into a type that borrows its texts take 247 ms where the same type owning them takes 273 ms, 10% less;
   277 ms and 291 ms where every letter past ASCII is an escape; 304 ms and 302 ms where every string has one, a
   string written over being copied twice. What is kept for the place of an error is 11 MB to 27 MB of them.
   The test of time reads eight more texts at two lengths.

Each slice is tested interpreted and compiled, under the sanitizers, with the inputs of proposals 16 and 17,
and fuzzed; then the HTTP server and its framework, the fifth and sixth parts, read their bodies through it.
