# Code made from the fields of a struct

*Part 2 of [the foundation](README.md). Written on 7 December 2026, before any of it is built. Nothing here is
decided until the part starts and this page is gone over together (choice
[3069](../../decisions/2026-12-07.md#the-tagline-and-the-foundation)); the proposals are numbered on this page,
and get the numbers of choices then. The options of a field were decided before the part started: they are
attributes of the language, for JSON ([proposals 9 and 10](#attributes), choices
[3074 to 3082](../../decisions/2026-12-07.md#attributes-of-a-field-for-json)).*

**On this page:** [What it is for](#what-it-is-for) · [Where SG stands](#where-sg-stands) ·
[How others do it](#how-others-do-it) · [The two interfaces](#the-two-interfaces) · [The model](#the-model) ·
[Writing](#writing) · [Reading](#reading) · [Attributes](#attributes) · [Limits](#limits) ·
[Reading without a copy](#reading-without-a-copy) · [Formats](#formats) · [What uses it](#what-uses-it) ·
[What the language gains](#what-the-language-gains) · [What it costs](#what-it-costs-and-how-it-is-measured) ·
[The slices](#the-slices)

## What it is for

Most values a program takes from outside, or gives out, are structs with names: a request read from JSON and an
answer written as JSON, the settings of a program read from a file and the environment, a row of a database, the
values of a route and a query, the fields of a line of the log. Today each is read and written by hand, field by
field: a `JsonValue` looked into with `get` and `asLong`, a row read with `value(i)` and matched on `DbValue`.
A struct of twenty fields takes some sixty lines each way, and every line written by hand is a place for a
mistake that no test of the format finds.

The aim: a struct says once what it holds, and every format reads into it and writes from it, with no line
written for each field, at the cost of a walk written by hand, and with every limit that input from outside
needs.

## Where SG stands

- The compiler already writes four members from the fields of a type, when the type names the interface and
  writes no body: `equals` and `hash` ([equality](../../rules/types.md#equality)), `format`
  ([generated text](../../rules/types.md#generated-text), `Place { line = 3, file = "a.txt" }`) and `clone`
  ([`IClonable`, as built](../../rules/ownership.md#clonable-as-built)). Each walks the fields for one
  purpose; none gives their names to code outside the type, and none reads a value in.
- There are no macros ([macros](../../rules/foundations.md#macros)), no code made by code while compiling
  (comptime stays out, [deferred](../../deferred.md)), no type information at run time, and no attributes on a
  field.
- `std.json` reads a text into a `JsonValue` tree and writes one back, and gives the tokens of a text with
  `JsonReader`; `std.sql` gives a column as a `DbValue`; `std.commandline` is declared by calls.

## How others do it

| | How the code is made | Options on a field | A name in another case · a name twice · a name not known |
|---|---|---|---|
| Rust, serde | A macro (`#[derive(Serialize, Deserialize)]`) writes two functions against a model of 29 kinds of value; every format implements the model | `rename`, `rename_all`, `default`, `skip`, `skip_serializing_if`, `flatten`, `borrow`, `deny_unknown_fields`, the tag of an enum | Not matched · an error · skipped |
| .NET, System.Text.Json | Reflection at run time; a source generator writes the code while compiling, needed for native AOT | `[JsonPropertyName]`, `[JsonIgnore]`, `[JsonRequired]`, `[JsonInclude]`, `[JsonExtensionData]`, a naming policy | Matched under the web defaults · the last wins (refused by `AllowDuplicateProperties = false` and by the `Strict` preset of .NET 10) · skipped (refused by `UnmappedMemberHandling.Disallow`) |
| Go, `encoding/json` | Reflection at run time, kept for each type; the options are text in a tag, read at run time | `json:"name,omitempty,string"`, `-` | Matched · the last wins · skipped. Version 2 (`encoding/json/v2`): not matched, an error, skipped, with `omitzero`, `inline` and `unknown` |
| Zig, `std.json` | The library walks the fields while compiling (`@typeInfo`) | None; a type writes `jsonParse` or `jsonStringify`; options for each call | Not matched · an error · an error unless `ignore_unknown_fields` |
| Swift, `Codable` | The compiler writes `init(from:)` and `encode(to:)`, and an enum of the keys | The enum of the keys, written by hand, renames and leaves out | Not matched · not checked · skipped |
| Kotlin, `kotlinx.serialization` | A plugin of the compiler writes a serializer | `@SerialName`, `@Transient`, `@Required`; a property with a default may be missing | Not matched · not checked · an error unless `ignoreUnknownKeys` |
| C++26 | Static reflection and `template for`: a library walks the members while compiling | What each library defines | What each library chooses |

There are three ways among them.

1. **At run time, from what the program keeps about its types** (Go, .NET by default, Java). SG keeps no
   type information at run time and wants none; the fields of a type are found while the program runs and
   looked up at every value, and .NET writes a source generator for speed and for native AOT.
2. **A library walks the fields while compiling** (Zig, C++26). One feature serves every format, and no model
   stands between. But it is code made while compiling, which SG keeps out; the body of the walk is checked
   again for each type of field at each use, as C++ and Zig check theirs, which SG refused for its generics
   ([generics](../../rules/types.md#generics): checked once, so that what is wrong is said in the words of the
   `where`); and every module writes its own walk with its own options on a field.
3. **The compiler writes two members from the fields, against a small model that every format implements**
   (Swift and Kotlin in the compiler, Rust through a macro). One walk serves every format, checked once where
   the type is written, and a format is ordinary code over the model. The price is the model: a value that does
   not fit it writes its two members by hand.

SG takes the third, as it already takes it for `equals`, `hash`, `format` and `clone`. Its differences from
serde: no macro, the language does it; the model is made of SG's own types, smaller than serde's; a format reads
by asking for the next value (a reader that pulls), where serde hands a visitor to the format, the hardest part
of a format of serde to write; and the options on a field are attributes of the language alone, checked by the
compiler where they are written, never before a function, and not text in a tag.

## The two interfaces

1. **`IEncodable` and `IDecodable` are interfaces of the language.** A struct, a union or an enum names them,
   and when it writes no body the compiler writes it from the fields, as it writes `equals`:

   ```sg
   struct Order : IEncodable, IDecodable {
       long id
       string customer
       List<Line> lines = List<Line>()
       string? note = null
       Status status = Status.Open
   }

   enum Status : IEncodable, IDecodable {
       Open
       Paid
       Sent
   }
   ```

   Every field's type has the interface too, or the type is an error that names the field, as for
   `IFormattable`. The names follow Swift's `Encodable` and `Decodable`: a value is encoded into a format and
   decoded out of one, and the words do not meet `IReader` and `IWriter`, which are streams. A type that only
   goes out (an answer) names `IEncodable` alone.

2. **Their members:**

   ```sg
   void encode<E>(read this, ref E to) where E : IEncoder
   Result<Self, DecodeError> decode<D>(ref D from) where D : IDecoder
   ```

   `encode` has a type parameter, so there is a copy for each format a program uses, and each call inside it
   goes straight to the format, with no table: the walk the compiler writes is the walk a program would write by
   hand. An error of writing stays in the encoder, which writes nothing after it and gives it to the call that
   started the writing, as an error stays in the `Formatter` ([`IFormattable`](../../rules/types.md#formattable)):
   no `try` at every field of a hand-written `encode`. `decode` is a function of the type, since there is no
   value before it is read, and gives a `Result`.

## The model

3. **What a format sees** is one of a few kinds of value:

   | Type in SG | Seen as |
   |---|---|
   | `bool` | a truth value |
   | A whole number of any width, a distinct type of one | a whole number, signed or not; read back into the range of its field |
   | `float`, `double`, a distinct type of one | a fraction |
   | `char`, `string` | text |
   | `List<byte>`, `byte[]` | bytes |
   | `T?` | null, or what `T` is seen as |
   | `List<T>`, `T[]`, `HashSet<T>`, a tuple | a list |
   | `HashMap<K, V>`, `K` text, a whole number, an enum or a distinct type | a map, in the order the `HashMap` gives, which is [not promised](../../rules/collections.md#order-of-a-hashmap) |
   | A struct | its fields, in the order they are written, each by its name |
   | An enum | a variant: its name, and its number for an enum with numbers; a flags enum, the names it holds |
   | A union | a variant: its name, and what it carries as the fields of a struct (`Circle(int radius)` carries `radius`) |
   | `T*`, `shared T` | what it owns |

   A borrow (but see [proposal 12](#reading-without-a-copy)), `weak`, `locked`, `atomic` and `raw` values, a
   task, a channel, a function value and an interface as a type (`IShape*`) are not in the model: a field of one
   is an error at the type, which names the field. "One of these types" is a union, whose variants the model
   knows.

4. **The types of `std` that have a text of their own write and read it by hand:** `DateTime`,
   `DateTimeOffset`, `Duration`, `Instant`, `SocketAddress`, `DbValue`, and `JsonValue`, which holds any value,
   and goes through the model, so it is written to every format. A format says whether people read it
   (`readable`, serde's `is_human_readable`): a time is text in JSON and a number in a format of bytes.

## Writing

5. **The `encode` the compiler writes** tells the encoder where a struct begins and ends and which field comes,
   by its place among the names of the type, and lets the value of each field encode itself. Shown in SG for
   reading; the compiler makes it as a tree, checked as any body:

   ```sg
   void encode<E>(read this, ref E to) where E : IEncoder {
       to.beginStruct(read Order#names)
       to.field(0)
       id.encode(ref to)
       to.field(1)
       customer.encode(ref to)
       // ... one pair for each field
       to.endStruct()
   }
   ```

   `Order#names` is a const the compiler makes, as it makes `port#812` for the default value of a parameter
   ([proposal 7](#reading)). Nothing is allocated: what is written goes into the encoder's buffer.

## Reading

6. **The `decode` the compiler writes pulls.** It asks the decoder for the name of the next member, finds it
   among the names of the type, and reads the value with the field's own `decode`; at the end it builds the
   struct. The rules are those of a literal of the struct, so that there is one rule to learn:
   - **A member the input leaves out is a field a literal leaves out:** its default value if it has one, and an
     error that names it if not ([the default value of a field](../../rules/types.md#the-default-value-of-a-field)).
     A `T?` is no exception: a member that may be missing is written `string? note = null`. This is Kotlin's
     rule; serde and .NET take a missing `Option` or reference as empty.
   - **A `null` is a value of a `T?` alone;** in any other field it is an error, never its default.
   - **A member twice is an error,** in every format: the code knows which fields it has read. `std.json`
     already refuses a name twice in an object.
   - **A member the type does not have is passed over,** unless the format is told to refuse it, an option of
     the format: a client that sends a newer field still reaches an older server, as with serde, .NET and Go.
   - **A name is matched exactly.** JSON never matches a name in another case. A format whose names are folded
     by the other side (a database) may ask the lookup to ignore the case of ASCII letters. Case ignored by
     default and "the last one wins" are how one layer checks a value and the next reads another; Go's
     second version and the `Strict` preset of .NET 10 turned both off, and SG never has them on.
   - **A number that does not fit its field is an error,** never wrapped or cut, and a fraction is an error in a
     field of whole numbers.

7. **The names of a type are a table made while compiling,** one for each type that names one of the two
   interfaces: each name as it is written (camelCase), and in the cases formats ask for, snake_case,
   kebab-case, PascalCase and UPPER_CASE with underscores, made once, so a case asked for at run time costs
   nothing. A format picks one case for a whole value; the names of a JSON answer are the fields as written,
   which is what the web writes. The lookup is code made for the type, called straight from its `decode`: by the
   length of the name, then by its bytes, trying first the field after the one found last, since members mostly
   come in the order they were written (the order System.Text.Json tries first too).

8. **A type that writes its own `create` gets no `decode` made for it;** it writes its own, which may read a
   plain struct and give it to `create`. `create` is where a type checks what it is given
   ([constructor](../../rules/types.md#constructor)), and a `decode` made from the fields would let input from
   outside past those checks, which is what a field that is not `public` already prevents for a literal in
   another module.

## Attributes

*Decided on 7 December 2026, before the part started: proposal 9 whole (choices 3074 to 3077), and the parts of
proposal 10 that name a choice (3078 to 3082); the rest of proposal 10 is proposed.*

9. **The options of a field are attributes of the language, for JSON:**

   ```sg
   struct SignUp : IDecodable {
       [Name("user_name")]
       [NotNull("A name is needed")]
       string userName

       [Range(min: 13, max: 120)]
       int age

       [Ignore]
       string passwordHash = ""
   }
   ```

   - **Before a field, or before a variant of an enum or a union, and nowhere else** (3074). Before a function, a
     method, a type or a module an attribute is an error. Routing, authorization and filters stay code: the
     language does not become a framework of attributes, as Go never did, whose tags stand on fields alone.
   - **The language's own** (3075). A program or a package defines none, for now.
   - Proposed: **they are checked where they are written,** as the macro of Rust's derive checks its own: an
     unknown name, an argument that is wrong or missing, an attribute twice before one field, and one before a
     field of a type that names neither `IEncodable` nor `IDecodable` are compile errors. Nothing is passed over
     in silence, as a mistyped key of a tag is in Go.
   - **One argument is written without a name; more, each with its name and a colon** (3076):
     `[Range(min: 1, max: 123)]`, and an argument the attribute lets go is left out, `[Range(min: 1)]`. An
     argument is what a const can be. Names of arguments exist in attributes alone; a call has none.
   - **For JSON** (3077). The code made for a type applies them in its copy for the writer and the reader of
     `std.json`, which the JSON of an HTTP request and answer is, and in no other copy. The other formats
     (settings, the rows of a database, the values of a route and a query) see the fields without them and set
     out their own rule on their own pages. The table of names of the type (proposal 7) holds them as consts.
   - Proposed: each attribute stands in brackets of its own, on a line of its own before the field, in any
     order; `sg fmt` writes them so.

10. **What each attribute does:**
    - **`[Name("user_name")]`**: the name of the member in JSON, written and read; no case of the format changes
      it. It is not empty and not the name of another member of the type, and a character JSON escapes is
      escaped when compiled, so the table holds the name ready to write. Before a variant, the name the variant
      is written and read by.
    - **`[Ignore]`**: the field is neither written nor read in JSON, so it needs a default value, and one
      without is an error. For a cache, or the hash of a password that must never go into an answer.
    - **`[NotNull("message")]`** (3078): the message of the error the type already makes, a `null` or a member
      missing where the field has no default value. The rule is the type's, since a field that is not a `T?` is
      never null, and before a `T?` the attribute is a compile error.
    - **`[Range(min: 1, max: 123)]`** (3082): the number of the field lies between `min` and `max`, both of
      them values it lets through, as .NET's `[Range]`: `[Range(min: 13, max: 120)]` takes 13 and 120. Either
      may be given alone, which leaves the other side open, `[Range(min: 1)]`; with neither it is an error.
      Proposed besides: it stands before a number, whole or a fraction or of a distinct type of one, and before
      anything else is an error; each bound fits the type of the field and `min` is not above `max`, checked
      when compiled. `message:` gives the message.
    - **A failed check is a value, not only a text** (3079): its code (the attribute, `NotNull` or `Range`, or
      one of the model's, a member missing, a value of another kind or out of the range of its type, a member
      twice), the path of the value (`$.user.age`), the arguments of the attribute (`min` 13, `max` 120) and
      the message. The JSON of an HTTP answer carries the code, the path and the message as problem details
      (RFC 9457), so a client can show them in its own language, from the code.
    - **The standard messages are English** (3080), as every message of SG, one for each code, with its
      arguments: "must be between 13 and 120". A message left out or empty is the standard one (3078).
    - **Translation is a part of its own** (3081, [`localization.md`](README.md#the-parts-in-order)): the text
      of a message is its key in a catalog, so without a catalog a message is its text, and with one its
      translation. This is how ASP.NET Core translates the message of an attribute; Go's library translates
      nothing and gives errors as values, which a program or a package of translations turns into text.
    - Proposed: **the errors of one value are gathered.** An error of the format (its syntax) or of a limit
      (proposal 11) stops the reading; any other (a member missing, a `null`, a value of another kind or out of
      its range, a failed check) is kept, the reading goes on, and all are given together, up to a limit, so an
      answer lists every member that is wrong at once, as ASP.NET Core's validation does.
    - Proposed: **a check runs where a value is read, and nowhere else.** A value the program builds is not
      checked: `SignUp { userName = "a", age = 500 }` builds, since a check at every literal would cost what no
      line shows. A type whose every value must keep a rule writes `create` (proposal 8).

Not taken, each with its reason:
- **Words in place of attributes**, `as "name"` after a field and `skip` in front of it, proposed first: they
  take neither the arguments of a check nor its message (3074).
- **Attributes a program or a package defines**, as in .NET and Rust: not now (3075).
- **Attributes before a function, a method, a type or a module**: never (3074).
- **Text in a tag**, as in Go: checked by nothing, and read while the program runs.
- **Moving the fields of an inner struct up one level** (serde's `flatten`, Go's embedded struct): serde holds
  every member in a buffer to do it and is slower for it; a field of the inner type does the same with one
  level more.
- **A condition for each field on writing** (`omitempty`, `skip_serializing_if`): an option of the format,
  "leave out members that are null", covers what they are mostly used for.
- **A case for the names of one type** (`rename_all`): the case is the format's, for the whole value.
- **A converter on a field:** a type of its own, with `encode` and `decode` written by hand.

## Limits

11. **Input from outside cannot break a program that reads it:**
    - **Depth.** The decoder counts the levels of structs, lists and maps against its limit and looks at the
      stack at each (`System.stackLow()`, as `std.json` does), so an input that goes too deep is an error,
      never a crash, also through a `T*` field that holds its own type. Writing stops at the same limit, so a
      circle through `shared` values is an error of the encoder.
    - **Counts.** Room is never reserved from a count the input claims beyond what the rest of the input can
      hold: a format of bytes that says a list has four billion items reserves what its remaining bytes allow.
    - **Errors say where.** The path of the value (`$.lines[3].price`) and the place in the input (a line and a
      column for JSON, a column for a row). A name from the input is written with what cannot be seen escaped,
      as the errors of `std.json` are today, and no value from the input is put into an error.

## Reading without a copy

12. **A struct that carries a borrow can be read without copying its text.** `struct Login<from input>` with
    `read string user` lends its text from the buffer it was read from, so a request read from its body
    allocates nothing for its text; the struct lives while the request does, which ownership already checks
    ([types that carry a borrow](../../rules/ownership.md#types-that-carry-a-borrow)). A text with an escape
    (`\n`, `\u00e9`) differs from its bytes in the input; the way proposed is RapidJSON's reading in place: the
    decoder writes the text without its escapes over the input, which it never makes longer, and lends that.
    Only the model's part is here: a decoder that lends text, and a `decode` of a type with a source. The JSON
    part is set out in [`json.md`](README.md#the-parts-in-order) and decided with it.

## Formats

13. **`IEncoder` and `IDecoder` are interfaces of `std`,** asked for after `where`, so a format is given as a
    type and every call is direct; a format is a type of its own module (the writer and the reader of JSON, the
    reader of a row, the reader of settings). The encoder takes a null, a truth value, a whole number, a
    fraction, a text, bytes, the beginning and the end of a list, a map and a struct, the field that comes, and a
    variant; the decoder gives the same back, the next field, item or key, and passes over a value. The exact
    list is set by the first slice, with the writer and the reader of JSON written against it.

## What uses it

- **JSON** ([`json.md`](README.md#the-parts-in-order)): a struct read from a text or a stream and written into
  one, the names of its calls, how a union is written, the options of the format, the attributes (proposals 9
  and 10), reading in place.
- **Settings**: a file, the environment and the command line, one over the other, read into one struct of the
  program; a source keyed by paths (`DATABASE__PORT`) sees a struct as fields at each level. Set out with the
  start of a program in [`http-framework.md`](README.md#the-parts-in-order).
- **Databases** ([`sql.md`](README.md#the-parts-in-order)): a row read into a struct by the names of its
  columns, the columns matched to fields once for each query and not for each row, as Dapper does; the
  parameters of a command written from a struct.
- **A request** ([`http-routing.md`](README.md#the-parts-in-order)): the values of the route, the query, the
  headers and a form read into the struct an endpoint asks for, as ASP.NET Core's `[AsParameters]`; a text
  read into a number on the way.
- **The log** ([`observability.md`](README.md#the-parts-in-order)): the fields of a struct written as the fields
  of a line. A field `[Ignore]` leaves out of JSON is one the log must not write either; that page says how.
- **Messages in the language of the reader** ([`localization.md`](README.md#the-parts-in-order)): the messages of
  the attributes and the standard ones, translated from a catalog.
- **The command line** could read into a struct too, as clap's derive does; it is not in the order of parts,
  and is proposed when its module is next opened.
- **Formats others write** (MessagePack, CBOR, TOML, YAML) implement the two interfaces of `std`, and every
  type that names `IEncodable` goes to them with nothing more written.

## What the language gains

- Two interfaces whose bodies the compiler makes from the fields (proposals 1, 2, 5, 6).
- In an interface of the language, a method with a type parameter (`encode<E>`) and a function of the type
  (`decode`). Like an interface that names `Self`, they are asked for after `where` and are never the type of a
  value. Interfaces of a program do not get them now
  ([an interface of your own](../../rules/types.md#an-interface-of-your-own)); they can come when a program
  needs them.
- Attributes of the language before a field or a variant, `[Name]`, `[Ignore]`, `[NotNull]` and `[Range]`,
  with names of arguments inside them alone, and the errors of a value gathered as values (proposals 9, 10).
- A table of names for each type that names one of the two interfaces, and its lookup (proposal 7).
- Reading into a type that carries a borrow (proposal 12).

## What it costs, and how it is measured

- **At run time, what a walk written by hand costs.** Measured as the generics were: the `encode` and `decode`
  the compiler writes against the same walk written by hand over the same encoder and decoder, taken in turns,
  on small, medium and large values. A difference is a fault of the compiler.
- **Memory.** Writing allocates nothing but its output. Reading allocates what the fields own (a block for each
  text, list and map) and nothing for a struct of numbers; read without a copy (proposal 12), nothing for its
  text either.
- **The size of the program and the time to compile it,** a copy for each type and each format a program uses:
  measured on a program of fifty types written to two formats.
- **At the end** (`json.md` and `benchmarks.md`): serde_json with its derive, System.Text.Json with its source
  generator, Go's `encoding/json` in both versions and Zig's `std.json`, reading the files of json-benchmark
  (canada, citm_catalog, twitter) into types and writing them back, and the small objects of an API, with C
  where it marks the ceiling.

## The slices

1. **Writing.** The model and the two interfaces in `std`, `encode` made for every kind of type, `encode`
   written by hand, and an encoder of the tests that writes what it is told, line by line. The page of types
   on the site gains `IEncodable`.
2. **Reading.** `decode`, the table of names and its lookup, the rules of proposal 6, the limits of proposal 11
   and the errors; `IDecodable` on the site.
3. **The attributes** and the errors of their checks, gathered, and the rule of `create`.
4. **Reading without a copy,** with the reader of JSON, when [`json.md`](README.md#the-parts-in-order) is built.

Each slice is tested interpreted and compiled, under the sanitizers, with the cases a hostile input makes
(proposal 11); then JSON is built on it, the fourth part.
