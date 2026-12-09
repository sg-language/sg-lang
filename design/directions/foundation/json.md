# JSON

*Part 4 of [the foundation](README.md). Written on 7 December 2026, before any of it is built. Nothing here is
decided until the part starts and this page is gone over together (choice
[3069](../../decisions/2026-12-07.md#the-tagline-and-the-foundation)); the proposals are numbered on this page,
and get the numbers of choices then. It is built on [`fields.md`](fields.md): the two interfaces, the model,
the rules of reading, and the words `as "name"` and `skip` (choices 3083 and 3084); its proposals 12 and 13 are
set out here for JSON. Four of its proposals were decided before the part started (choices
[3085 to 3088](../../decisions/2026-12-07.md#four-choices-of-json-before-its-part)): `Json.parse` stays and `toJson` goes ([proposal 2](#the-calls)), a union is named by
`"type"` ([proposal 5](#reading-into-a-type)), and JSON is escaped for HTML by default and a value from a stream
stops at 1 MiB ([proposal 9](#the-options)).*

**On this page:** [What it is for](#what-it-is-for) · [Where SG stands](#where-sg-stands) ·
[How others do it](#how-others-do-it) · [The calls](#the-calls) · [Reading into a type](#reading-into-a-type) ·
[Writing from a type](#writing-from-a-type) · [The options](#the-options) ·
[Tokens](#a-reader-and-a-writer-of-tokens) · [Streams](#streams) ·
[Reading in place](#reading-in-place) · [Limits](#limits) · [Speed](#speed) ·
[What changes for a program](#what-changes-for-a-program-today) · [Not taken](#not-taken) ·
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

- `std.json` reads a text into a `JsonValue` (`Json.parse`) and writes one back (`toJson`), strictly as RFC 8259
  writes it: a name given twice in one object is an error, nesting stops at 128 unless `JsonOptions.maxDepth`
  says another depth, and a value however deep is read and written without running out of stack. A whole number
  that fits a `long` is an `Integer`, every other number a `Number` ([JSON](../../../website/docs/library/json.md)).
- `JsonReader` gives the tokens of values written one after another, over a text that may grow between two
  calls (`more`, `rebase`); the jq trial is built on it (choice 1814). Each token owns its text: a name or a
  string is a new `string`, a number the text it was written with.
- Nothing reads into a struct or writes one: a program writes its `toJson` and `fromJson` by hand, some sixty
  lines each way for twenty fields.
- Reading takes a `string`, which was checked to be UTF-8 when it was made, so the bytes of a body are looked
  at once to become a text and again to become a value.
- `toJson` makes the whole text before it is written: writing 100 MB of records back to a file holds 95 MB more
  than reading them ([library](../../../benchmarks/library.md#json)). A `NaN` or an infinity is a panic when it
  is written.
- A number with a fraction is read by Clinger's fast path and, past it, by the C library's `strtod` after a copy
  of its text; it is written by Dragonbox, with the fewest digits that read back as the same number.
- Measured on 24 November 2026 (Apple M3 Max, 100 MB of each): SG reads records into a `JsonValue` in 0.495 s,
  serde_json into its `Value` in 0.678 s and Zig's `std.json` in 0.548 s, and is ahead of both in the four cases
  of `std/json`, holding less memory ([library](../../../benchmarks/library.md#json)). Against C it reads at
  1.15 times cJSON, since every string, list and object is a block of its own and each value comes up through a
  `Result` ([Slower than C](../../../benchmarks/slower-than-c.md)). No case reads into a type, where serde_json
  is at its fastest.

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

1. **Four calls read a type and write one,** any type that names the interfaces of [`fields.md`](fields.md):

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

   match Json.decode<Order>(read text) {
       Ok(order) => print(order.customer)
       Error(e) => print(e)    // $.lines[2].price: must be a number (line 1, column 214)
   }
   var answer = try Json.encode(read order)
   ```

   The names follow the interfaces: a value is encoded into JSON and decoded out of it. `decodeBytes` reads bytes
   that have not been made a text, as the body of a request: UTF-8 is checked where it can be wrong, inside
   strings, as they are read, so the bytes are looked at once.

2. **`JsonValue` is a type like any other.** It names both interfaces and writes them by hand
   ([`fields.md`](fields.md#the-model), proposal 4), so `Json.decode<JsonValue>(read text)` reads any value and
   `Json.encode(read value)` writes one, and a field of a type may be a `JsonValue`, for a part whose shape is not
   known.

   *Decided before the part started ([choice 3085](../../decisions/2026-12-07.md#four-choices-of-json-before-its-part)):* **`Json.parse(read text)` stays, as the short name
   of `Json.decode<JsonValue>(read text)`,** the same code, the call a program reaches for first when it reads a
   value whose shape it does not know. It gives a `JsonValue` and not a `JsonObject`, since a text of JSON may
   hold any value (`[1, 2]`, `"Ada"`, `42`), of which an object is one. **`toJson()` goes:** the text of a
   `JsonValue` is what `print(doc)` and `$"{doc}"` give, as today, with the default options, and a `string` of
   it is `$"{doc}".toString()`, as of any value. With other options (indented), or with what JSON cannot write
   given back as an error, it is `Json.encode(read doc, options)`; `$"{doc}"` has no way to give an error, so a
   `NaN`, an infinity or a value nested too deep is a panic there, as today.

   For a `JsonValue` the decoder says
   the kind of the next value, which a type that takes any value asks first (serde's `deserialize_any`), and
   tells a whole number written without a fraction or an exponent that fits a `long` from any other number, as
   `JsonValue` does today.

## Reading into a type

3. **The rules of reading of [`fields.md`](fields.md#reading) (proposal 6), in JSON:** a member left out takes
   its field's default or is an error; `null` is a value of a `T?` alone; a name twice is an error; a member the
   type does not have, and one named as a field with `skip`, is passed over, its value still read and checked
   to the same depth; a name is matched byte for byte once its escapes are read, so `"id"` is `id`, and is a
   name twice beside it. A field of a whole number takes only a number written without a fraction or an exponent,
   `3` and not `3.0` or `3e0`, the rule by which `JsonValue` tells an `Integer` from a `Number` (serde, .NET and
   Go refuse them too; Zig takes them); a field of a fraction takes a whole number as well, and a field of a
   [`decimal`](decimal.md#read-from-outside) any number it holds exactly.

4. **What each type is in JSON:**

   | Type in SG | In JSON |
   |---|---|
   | `bool` | `true`, `false` |
   | A whole number of any width | a number with no fraction or exponent, in the range of the field |
   | `float`, `double` | a number, with the fewest digits that read back as the same number |
   | `decimal` | a number, with its digits as it holds them (`12.50`), read exactly and never through a `double` ([`decimal.md`](decimal.md#read-from-outside)) |
   | `char`, `string` | a string; a `char` is one character |
   | `List<byte>`, `byte[]` | a string in Base64 with its padding (RFC 4648), as .NET and Go write bytes; serde writes a list of numbers |
   | `T?` | `null`, or what `T` is |
   | `List<T>`, `T[]`, `HashSet<T>`, a tuple | an array; a tuple's is as long as its type |
   | `HashMap<K, V>` | an object; a key that is a whole number, an enum or a distinct type is written as a string (`"12"`, `"Open"`) and read back from one, as serde, .NET and Go do |
   | A struct | an object, its members written in the order of its fields and read in any order |
   | An enum | the name of its variant, as a string; a flags enum, an array of the names it holds |
   | A union | an object whose first member names the variant, then what the variant carries (proposal 5) |
   | `DateTime`, `DateTimeOffset` | a string in RFC 3339, a moment of the model ([`fields.md`, proposal 15](fields.md#kinds-of-their-own)) |
   | `Uuid` | a string, its text of RFC 9562 ([`uuid.md`](uuid.md#its-text-and-its-bytes)) |
   | `Duration`, `SocketAddress` | a string, the text each prints (`"1.5s"`, `"127.0.0.1:8080"`), read back by its `parse` ([`fields.md`](fields.md#the-model), proposal 4, as built on 9 December 2026); an `Instant` is in no format, a moment of this machine's clock alone (choice [3216](../../decisions/2026-12-09.md#the-second-slice-of-the-fields)) |

   A distinct type is what its type is. The names written are those of [the table of names](fields.md#reading)
   (proposal 7), in the case the options ask for (proposal 9), and `as "name"` wins over every case.

5. **A union carries its tag inside:** `{"type":"Circle","radius":3}`, and `{"type":"Empty"}` for a variant
   that carries nothing.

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

6. **An error of reading is a `JsonError`:** for an error of the text (its syntax, a limit), its kind, its line
   and its column, as today; for the errors of a value ([`fields.md`](fields.md#reading): a member missing, a
   `null` in a field that is not a `T?`, a value of another kind or out of range, a name twice, a name not known
   when that is refused), each with its code, its path (`$.lines[2].price`), and its line and column, gathered
   as `fields.md` proposes. No value from the input is put into an error; a name from it is written with what
   cannot be seen escaped, as the errors of `std.json` are today.

## Writing from a type

7. **A value is written as it goes, into a buffer that is used again.** `encode` writes into the writer's buffer
   and makes the text from it; `encodeTo` passes the buffer to the `IWriter` each time it holds a block, so a
   value of any size is written with a buffer of one size, and the 95 MB that `copy` holds today go. A name is
   copied from the type's table with its quotes and its colon, no character of it looked at: no name, written
   or given by `as`, holds one that needs an escape ([`fields.md`](fields.md#words-on-a-field), proposal 9).

8. **An error of writing is a value, not a panic:** a `NaN` or an infinity, which JSON cannot write (serde writes
   `null` in its place, which changes the value without a word; .NET and Go refuse it); a value nested deeper than
   `maxDepth`, which is how a circle through `shared` values ends; and an error of the stream. The encoder keeps
   the first, writes nothing after it, and the call gives it back ([`fields.md`](fields.md#the-two-interfaces),
   proposal 2). They are panics today, and a panic stops a server with every connection on it, while a `NaN` can
   be made from what a client sent.

## The options

9. **`JsonOptions` holds the options of both ways,** one struct as today, each default the strict and safe
   way:

   | Option | Default | What it does |
   |---|---|---|
   | `maxDepth` | 128 | As today: how deep arrays and objects are nested, in reading and in writing |
   | `indent` | `null` | As today: `null` for one line with no spaces |
   | `names` | as written | The case of every name written and read: those of fields and of variants. `NameCase.Snake` writes `accessToken` as `access_token` and the variant `PaidLate` as `paid_late`, as the APIs of GitHub and Stripe write both. A name given by `as` keeps its case |
   | `refuseUnknown` | `false` | A member the type does not have is an error, not passed over |
   | `writeNulls` | `true` | When `false`, a member whose value is `null` is left out. A type read back from it gives its `T?` fields a default, `= null` ([`fields.md`](fields.md#reading)) |
   | `sortKeys` | `false` | The keys of a `HashMap` written in the order of their bytes, so that a value gives the same text on every run, for a test, a hash or a cache; Go's first version always sorted, its second sorts when asked. It costs a sort for each map |
   | `escapeHtml` | `true` | `<`, `>`, `&`, U+2028 and U+2029 written as `\u` escapes in every text of JSON, `$"{doc}"` included, so JSON put into a page of HTML never closes a `<script>`; a reader of JSON reads the same value. Go's first version and .NET escape by default; Go's second and serde do not, and leave it to templates of HTML, which SG does not have ([choice 3086](../../decisions/2026-12-07.md#four-choices-of-json-before-its-part)) |
   | `maxMemory` | a multiple of the input | What one reading may allocate (proposal 16) |
   | `maxBytes` | 1 MiB | The most bytes one value read from a stream may take (proposal 12, [choice 3087](../../decisions/2026-12-07.md#four-choices-of-json-before-its-part)) |

   The names of the options are a proposal; each is a field of the struct, as today, and a call that leaves the
   options out reads and writes the strict and safe way: `Json.encode(read page, JsonOptions { indent = 2 })`.

## A reader and a writer of tokens

10. **`JsonReader` reads bytes and lends its tokens.** It is the reader beneath everything else, given
    `read byte[]` (a text by `text.asBytes()`), with UTF-8 checked inside strings as it goes. A name, a string
    and a number are lent as the bytes they are written with, with whether an escape is among them; their text
    is read only when it is asked for, into a new `string` or the program's own buffer. A program that compares a
    name with its own looks at the bytes and allocates nothing, as with `Utf8JsonReader`'s `ValueSpan`,
    `ValueIsEscaped` and `CopyString`. A number is read when asked, as a `long`, a `double` or a `decimal`, from its
    bytes, with no copy, or kept as it is written, as jq keeps it. A token lends from the text it was given, so the
    reader still keeps no text, and `more` and `rebase` stay: the text grows between two calls, and a token is used
    before the next.

11. **`JsonWriter` writes tokens:** the beginning and the end of an object and of an array, a name, a string, a
    whole number, a fraction, a decimal, a truth value and `null`, into its buffer, passed on to an `IWriter` when
    asked (`flushTo`), or to an `IAsyncWriter` with `await` (`flushToAsync`). It checks the structure (a name before
    each value of an object, a value after each name, nothing after the end), so that what it gives is JSON: a
    mistake is the program's, and a panic, as adding a member twice is today. It is the `IEncoder` of JSON
    ([`fields.md`](fields.md#formats), proposal 13), so an `encode` written by hand writes through it, and a program
    that writes JSON without a type uses it directly. The check costs a bit for each level open; if it costs more
    than 1% on the records, the `encode` the compiler writes, right by how it is made, is spared it.

## Streams

12. **A value from a stream is gathered whole, then read.** `Json.decodeFrom<T>(ref IReader reader)` and
    `await Json.decodeFromAsync<T>(ref IAsyncReader reader, read token)` fill a buffer until the value ends, which
    a scan finds that keeps its depth and whether it is inside a string from one read to the next, so each byte is
    scanned once; then the value is read from the buffer, as from a text. Only spaces may follow it. Go's first
    `Decoder` does the same. Reading from a buffer that holds the whole value is what lets a union look ahead
    (proposal 5) and a value be read in place (proposal 15), and what lets `decode`, which does not wait, read
    from a connection that does. The scan holds the limits as the bytes come: deeper than `maxDepth` or longer
    than `maxBytes` is an error then, so a client that sends bytes for ever is stopped at the limit and not when
    memory runs out. `maxBytes` is 1 MiB by default, the body of a request in `HttpOptions.maxBodyBytes`; a
    program that reads a larger file says so, `JsonOptions { maxBytes = 200000000 }` ([choice 3087](../../decisions/2026-12-07.md#four-choices-of-json-before-its-part)). A
    value read from a text or bytes in memory has no such limit; its size is the caller's.

13. **Values one after another,** a type at a time: JSON Lines, values parted by spaces as jq reads them, and the
    items of one array at the top, read one at a time as .NET's `DeserializeAsyncEnumerable` reads them, so a file
    of a million records is read with the memory of one. `JsonValues<T>` keeps the buffer and lets go of what it
    has read; `next(ref reader)` gives the next value, or `null` at the end, and `nextAsync(ref reader, read
    token)` awaits it. The stream is given at each call, as the text is to `JsonReader`.

14. **A value to a stream:** `encodeTo` writes as it goes (proposal 7). `await Json.encodeToAsync(ref
    IAsyncWriter writer, read value, read token)` writes the value into the buffer whole, then awaits its writing:
    an `encode` does not wait, so it cannot hand its buffer on half way, and an answer of HTTP is written so. A
    value too large to hold is written in parts, with a `JsonWriter` and `flushToAsync` between the items of an
    array.

## Reading in place

15. **A type that carries a borrow is read in place** (the JSON side of [`fields.md`](fields.md#reading-without-a-copy),
    proposal 12). `Json.decodeInPlace<T>(ref byte[] bytes)` reads bytes the program owns and may write over:

    ```sg
    struct Login<from input> : IDecodable {
        read string user
        read string password
    }

    match Json.decodeInPlace<Login>(ref body) {
        Ok(login) => check(read login.user, read login.password)
        Error(e) => ...
    }
    ```

    A string with no escape is lent where it lies; one with escapes is written without them over its own bytes,
    which it never makes longer, and lent from there, as RapidJSON, yyjson and Rust's simd-json read in place.
    A field that owns its text (`string`) is copied, as anywhere. The bytes are not JSON after it, and stay
    borrowed while the value lives, which ownership checks. A request's body lies in the buffer of its
    connection, which lends it to this reading: set out in [`http-framework.md`](http-framework.md#the-context-of-a-request).
    *As [the slice that reads a value that borrows](../../decisions/2026-12-09.md#reading-a-value-that-borrows-from-its-input)
    built it on 9 December 2026,* a type parameter that the result of a function names is not a type that carries a
    borrow, so `decodeInPlace<Login>` cannot be written as it stands here: the type reads itself from a decoder that
    lends, `Login.decode(ref reader)` with a reader of JSON over the bytes that names `ILendingDecoder`, or the rule
    is widened for a result that borrows from a parameter. Which of the two is decided with this part.

## Limits

16. **The memory one reading takes is bounded.** The size of the input does not bound it: `[{},{},...]` read
    into a `List<Big>` whose `Big` has fifty fields with defaults makes some 400 bytes from every 3, and a body of
    30 MB would take 4 GB; into a `JsonValue`, `0,` makes 32 bytes from 2. Every list, map and string the decoder
    fills draws from a budget, and past it the reading stops with `TooLarge`. By default the budget is a multiple
    of the input, which the slice sets from what real documents need (canada, citm_catalog, twitter, the records
    of the trials) with room over; `maxMemory` sets another. It costs a subtraction and a comparison for each
    allocation, not for each value. Jackson limits the tokens since 2.15 (a number of 1,000 characters, a string
    of 20 million, 1,000 levels); SG limits what they are for, with one number.

17. **The time of a reading follows the length of its input, whatever the input holds,** each a test that CI
    runs: a number of a million digits, a string of a million escapes, a name of a megabyte, a hundred thousand
    members not known, a union whose tag comes last in a large object (a union inside unions looks ahead at most
    once for each level, so never more than `maxDepth` times the input). The names of a type are found by the
    table made when it is compiled, with no hash; the keys of a `HashMap` by its SipHash with a secret key
    ([`HashMap`](../../rules/collections.md#hashmap-and-hashset-in-compiled-code)), so keys chosen by a client
    cannot all collide. Depth stays as it is (128, the stack looked at so a value however deep is an error and
    never a crash).

18. **Every way in is fuzzed.** The `json` target of `fuzz/` reads into a type that holds every kind of field,
    a union and a map, reads in place, gathers values from a stream given a byte at a time, and writes back what
    it read; what `Json.decode<JsonValue>` reads is held to what `Json.parse` reads today, and the cases of
    JSONTestSuite stay.

## Speed

The rivals are serde_json with its derive, System.Text.Json with its source generator, both versions of Go's,
and Zig's `std.json`, each reading into a type and writing one, and each reading into its tree, as SG does
today; simdjson and yyjson are the ceiling, as C is. What decides the speed is no tree between the input and
the type, one pass, no text copied that need not be, and names found by the table
([`fields.md`](fields.md#reading), proposal 7). Beyond that:

19. **Numbers.** A whole number is read eight digits at a time, the eight bytes taken as one word, checked to be
    digits and made a number with three multiplications (simdjson's way). A fraction is read by Clinger's fast
    path, then by Eisel and Lemire's (one multiplication by a power of five held in 128 bits, which Go's
    `strconv` and Rust's standard library use), and only what neither settles goes to `strtod`, rarely. A whole
    number is written two digits at a time; a fraction by Dragonbox, as now.

20. **Strings eight bytes at a time.** The quote, the backslash and a control character are found in a word of
    64 bits (and a byte past ASCII, where UTF-8 is checked), and the runs between them copied whole, in reading
    and in writing. Vectors of 16 bytes, through [the door of `vector`](../../rules/c-and-the-machine.md#vectors-of-c-as-built)
    as the check of UTF-8 does ([choices 2421 to 2426](../../rules/input-output.md#files-and-input-in-compiled-code)),
    only if measurement shows eight are not enough.

21. **The error is small on its way up.** `decode` gives a `Result<T, DecodeError>` whose error is a code, one
    word; the path and the place are kept in the decoder and put into the `JsonError` once, at the end. A
    `Result` of a `long` and a code comes back in registers; today each value comes up in a `Result` whose error
    holds a `JsonError`, one of the costs that put `Json.parse` at 1.15 times cJSON.

## What changes for a program today

- `Json.parse(read text)` stays (choice 3085). `value.toJson()` goes: `print(value)` and `$"{value}"` write
  its text, as today, and `Json.encode(read value, options)` writes it indented or gives an error back
  (proposals 2 and 8). `<`, `>` and `&` are written escaped, unless `escapeHtml` is turned off (choice 3086).
- A token of `JsonReader` lends its bytes, and its text and number are read when asked (proposal 10); the jq
  trial changes with it, and is measured before and after.
- The page of JSON on the site loses the walk written by hand and gains the four calls, the table of types,
  unions, the options, the tokens and streams.

## Not taken

- **Comments, a comma before a closing bracket, `NaN` written as a word, quotes of one mark** (JSON5): reading
  stays as RFC 8259 writes it, so that two readers never read one text two ways. A file of settings that wants
  comments, as .NET's do, is proposed with the settings in [`http-framework.md`](http-framework.md#settings), off for input from outside.
- **A name matched in any case, a number read from a string or written as one** (.NET's web defaults, Go's
  `,string`): one rule for names and one for numbers. A field that a reader in JavaScript must get exactly beyond
  2^53 is a `string` of the program, or a type with an `encode` of its own.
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
  memory held.
- **The size of a program and the time to compile it,** fifty types written and read.
- **At the end,** in [`benchmarks.md`](benchmarks.md): against serde_json with its derive,
  System.Text.Json with its source generator, Go's `encoding/json` in both versions and Zig's `std.json`, with
  simdjson and yyjson as the ceiling, on Linux.

## The slices

1. **The reader of bytes,** tokens lent, UTF-8 checked inside strings, numbers eight digits at a time and by
   Eisel and Lemire; `Json.parse` read through it, its result unchanged. Measured on the cases of today.
2. **The writer,** as it goes, its structure checked; a `JsonValue` written through it, and an error of writing a
   value.
3. **A type read and written,** once [`fields.md`](fields.md#the-slices) has its first two slices: the encoder
   and the decoder of JSON, the table of types, unions, the options, the errors, the budget of memory;
   `JsonValue` through the interfaces, `Json.parse` read through `decode`, and `toJson` gone.
4. **Streams:** a value gathered from a stream, in both ways of waiting; values one after another; a value
   written to a stream.
5. **Reading in place,** with the fourth slice of `fields.md`.

Each slice is tested interpreted and compiled, under the sanitizers, with the inputs of proposals 16 and 17,
and fuzzed; then the HTTP server and its framework, the fifth and sixth parts, read their bodies through it.
