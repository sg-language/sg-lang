# Code made from the fields of a struct

*Part 2 of [the foundation](README.md). Written on 7 December 2026, before any of it was built, and gone over
together when the part started, on 9 December 2026 (choice
[3069](../../decisions/2026-12-07.md#the-tagline-and-the-foundation)): every proposal on it is decided, each marked
where it stands ([choices 3187 to 3202](../../decisions/2026-12-09.md#the-start-of-the-part-of-the-fields)), and
[what grows without breaking](#what-grows-without-breaking) was written then. Some were decided before the part
started. The options of a field were decided as two words, `as "name"` and `skip`, for every format ([proposals 9
and 10](#words-on-a-field), choices [3083 and 3084](../../decisions/2026-12-07.md#two-words-on-a-field-again)),
which took the place of the attributes decided before them the same day. A third member beside the two, which
describes a type without a value, was decided on 8 December 2026 ([proposal 14](#a-description-of-a-type), choices
[3102 and 3103](../../decisions/2026-12-08.md#a-description-of-a-type-for-openapi)). The same day, with what the log
writes, the text the compiler makes for `IFormattable` was decided to leave a field with `skip` out ([proposal
10](#words-on-a-field), choice [3144](../../decisions/2026-12-08.md#what-the-log-writes-of-a-value-and-of-a-request)).
Then a member the input leaves out was decided to be missing only when its field is a `T?` or has a default written,
beside the zero values a literal gains ([proposal 6](#reading), choices [3154 and
3155](../../decisions/2026-12-08.md#zero-values)). A decimal, a uuid and a moment came into the model as kinds of their
own with the pages of [`Uuid`](uuid.md) and [`decimal`](decimal.md), on 9 December 2026 ([proposal
15](#kinds-of-their-own)). Its first slice, writing, was built the same day ([choices 3203 to
3210](../../decisions/2026-12-09.md#the-first-slice-of-the-fields)), the first half of its second, reading ([3212 to
3220](../../decisions/2026-12-09.md#the-second-slice-of-the-fields)), its second half, reading without a copy ([3221 to
3225](../../decisions/2026-12-09.md#reading-a-value-that-borrows-from-its-input)), and its third, the words on a field
([3226 to 3229](../../decisions/2026-12-09.md#the-words-on-a-field)); where one changed a proposal, the proposal says
so, as built.*

**On this page:** [What it is for](#what-it-is-for) · [Where SG stands](#where-sg-stands) ·
[How others do it](#how-others-do-it) · [The two interfaces](#the-two-interfaces) · [The model](#the-model) ·
[Writing](#writing) · [Reading](#reading) · [Words on a field](#words-on-a-field) · [Limits](#limits) ·
[Reading without a copy](#reading-without-a-copy) · [Formats](#formats) ·
[A description of a type](#a-description-of-a-type) · [Kinds of their own](#kinds-of-their-own) ·
[What uses it](#what-uses-it) · [What grows without breaking](#what-grows-without-breaking) ·
[What the language gains](#what-the-language-gains) · [What it costs](#what-it-costs-and-how-it-is-measured) ·
[The slices](#the-slices)

## What it is for

Most values a program takes from outside, or gives out, are structs with names: a request read from JSON and an
answer written as JSON, the settings of a program read from a file and the environment, a row of a database, the
values of a route and a query. Today each is read and written by hand, field by field: a `JsonValue` looked into
with `get` and `asLong`, a row read with `value(i)` and matched on `DbValue`. A struct of twenty fields takes some
sixty lines each way, and every line written by hand is a place for a mistake that no test of the format finds.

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
of a format of serde to write; and the options on a field are two words of the language, checked by the
compiler, not text in a tag or the arguments of an attribute.

## The two interfaces

1. **`IEncodable` and `IDecodable` are interfaces of the language.** *Decided when the part started ([choice
   3187](../../decisions/2026-12-09.md#the-start-of-the-part-of-the-fields)).* A struct, a union or an enum names
   them, and when it writes no body the compiler writes it from the fields, as it writes `equals`:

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

2. **Their members.** *Decided when the part started ([choice
   3188](../../decisions/2026-12-09.md#the-start-of-the-part-of-the-fields)).*

   ```sg
   void encode<E>(read this, ref E to) where E : IEncoder
   Result<Self, DecodeError> decode<D>(ref D from) where D : IDecoder
   ```

   `encode` has a type parameter, so there is a copy for each format a program uses, and each call inside it goes
   straight to the format, with no table: the walk the compiler writes is the walk a program would write by hand. An
   error of writing stays in the encoder, which writes nothing after it and gives it to the call that started the
   writing, as an error stays in the `Formatter` ([`IFormattable`](../../rules/types.md#formattable)): no `try` at
   every field of a hand-written `encode`. `decode` is a function of the type, since there is no value before it is
   read, and gives a `Result`. `DecodeError` is the error of reading a value, and its codes are `open`; the error of
   `std.encoding`, which had the name first, is `EncodingError`, after its module, as `JsonError` and `ZipError` are
   ([choice 3200](../../decisions/2026-12-09.md#the-start-of-the-part-of-the-fields)).

   *As built on 9 December 2026, in [the second slice](../../decisions/2026-12-09.md#the-second-slice-of-the-fields):* a
   `decode` written by hand is `public Result<Port, DecodeError> decode<D>(ref D from) where D : IDecoder`, called on
   the type, `Port.decode(ref from)`, and a type of the language is read the same way, `int.decode(ref from)`.
   `DecodeError` is one `open` enum of codes, and the error of a value, with its path, is kept by the decoder, which
   gives the list of every error with its own (choices 3212 and 3213).

## The model

3. **What a format sees** is one of a few kinds of value. *Decided when the part started ([choice
   3189](../../decisions/2026-12-09.md#the-start-of-the-part-of-the-fields)), with the arrays of a fixed length
   added then.*

   | Type in SG | Seen as |
   |---|---|
   | `bool` | a truth value |
   | A whole number of any width, a distinct type of one | a whole number, signed or not; read back into the range of its field |
   | `float`, `double`, a distinct type of one | a fraction |
   | `decimal`, a distinct type of one | a decimal ([proposal 15](#kinds-of-their-own)) |
   | `char`, `string` | text |
   | `List<byte>`, `byte[]`, `byte[N]` | bytes; a `byte[N]` read back only from exactly N |
   | `T?` | null, or what `T` is seen as |
   | `List<T>`, `T[]`, `T[N]`, `HashSet<T>`, a tuple | a list; a `T[N]` read back only from exactly N items |
   | `HashMap<K, V>`, `K` text, a whole number, an enum or a distinct type | a map, in the order the `HashMap` gives, which is [not promised](../../rules/collections.md#order-of-a-hashmap) |
   | A struct | its fields, in the order they are written, each by its name |
   | An enum | a variant: its name, and its number for an enum with numbers; a flags enum, the names it holds |
   | A union | a variant: its name, and what it carries as the fields of a struct (`Circle(int radius)` carries `radius`) |
   | `T*`, `shared T` | what it owns |

   A borrow (but see [proposal 12](#reading-without-a-copy)), `weak`, `locked`, `atomic` and `raw` values, a task, a
   channel, a function value and an interface as a type (`IShape*`) are not in the model: a field of one is an error
   at the type, which names the field, and so is the key of a map of a type the table does not give for one. "One of
   these types" is a union, whose variants the model knows. So the input never names a type, as Jackson's default
   typing and .NET's `BinaryFormatter` let it, which were holes for years; .NET 9 took the second out.

   *As built on 9 December 2026, in [the first slice](../../decisions/2026-12-09.md#the-first-slice-of-the-fields):*
   every `flags enum` is `IEncodable` without naming it, as it is `IFormattable`, and is no key of a map, since it is
   written as a list (choice 3207); a tuple of 2 to 8 items is written as a list, and a longer one is not `IEncodable`
   (3208); a `shared checked T` is written as what it points to, as a `shared T` is; and the numbers of an enum of an
   unsigned type go to a format as their 64 bits, which the table says are unsigned, so that a `ulong` number past
   `long.MaxValue` is written as it is (3210).

4. **The types of `std` that have a text of their own write and read it by hand:** `Duration`, `Instant`,
   `SocketAddress`, `DbValue`, and `JsonValue`, which holds any value, and goes through the model, so it is written
   to every format. *Decided when the part started ([choice
   3189](../../decisions/2026-12-09.md#the-start-of-the-part-of-the-fields)).* A format says whether people read it
   (`readable`, serde's `is_human_readable`): a `Duration` is text in JSON and a number in a format of bytes.
   `DateTime`, `DateTimeOffset` and `Uuid` are kinds of the model of their own, as `decimal` is ([proposal
   15](#kinds-of-their-own)). *As built on 9 December 2026 (choice 3209):* `Duration`, `Instant` and `SocketAddress`
   write their text in the slice of reading, where each is read back too; until then a field of one is an error.
   *As built in [the second slice](../../decisions/2026-12-09.md#the-second-slice-of-the-fields) (choices 3216 and
   3217):* an `Instant` is not in the model, since it is a moment of this machine's clock, which no other machine reads:
   a field of one is an error at its type, which says to write the time between two of them, a `Duration`. A `Duration`
   is the text `format` writes in a format people read (`1.5s`, `-2ms`), read back by a new `Duration.parse`, and its
   nanoseconds, a `long`, in another; a `SocketAddress` is its text in every format. Both are written and read by
   functions of the model, not by methods of their own, so a program that names a `Duration` does not check the model
   too.

## Writing

5. **The `encode` the compiler writes** tells the encoder where a struct begins and ends and which field comes, by
   its place among the names of the type, and lets the value of each field encode itself. *Decided when the part
   started ([choice 3190](../../decisions/2026-12-09.md#the-start-of-the-part-of-the-fields)).* Shown in SG for
   reading; the compiler makes it as a tree, checked as any body:

   ```sg
   public void encode<E>(read this, ref E to) where E : IEncoder {
       to.beginStruct(Order#names)
       to.field(Order#names, 0)
       this.id.encode(ref to)
       to.field(Order#names, 1)
       this.customer.encode(ref to)
       // ... one pair for each field
       to.endStruct()
   }
   ```

   `Order#names` is a table the compiler makes, as it makes `port#812` for the default value of a parameter
   ([proposal 7](#reading)). Nothing is allocated: what is written goes into the encoder's buffer. *As built on 9
   December 2026, in [the first slice](../../decisions/2026-12-09.md#the-first-slice-of-the-fields):* `field` is given
   the table at each call, so a format keeps none between `beginStruct` and `endStruct` (choice 3204); the table is a
   static given its value the first time it is read, not a const, which holds no text; and the `encode` of a value of
   a type of the language is the call it stands for, `this.id.encode(ref to)` read as `to.writeLong(this.id)`.

## Reading

6. **The `decode` the compiler writes pulls.** *Decided when the part started ([choice
   3191](../../decisions/2026-12-09.md#the-start-of-the-part-of-the-fields)).* It asks the decoder for the name of
   the next member, finds it among the names of the type, and reads the value with the field's own `decode`; at the
   end it builds the struct. The rules are those of a literal of the struct but one, so that there is little to
   learn:
   - **A member the input leaves out is an error, unless its field is a `T?` or has a default written.** *Decided
     before the part started ([choices 3154 and 3155](../../decisions/2026-12-08.md#zero-values)).* A `T?` is then
     `null`, as serde and .NET take a missing `Option` or reference, and a field with a default written takes it
     ([the default value of a field](../../rules/types.md#the-default-value-of-a-field)); any other member left out
     is an error that names it. Here alone the reading differs from a literal, which gives a field left out the zero
     value of its type: input from outside never makes a `0` or a `""` up, where .NET reads a member left out as its
     zero unless it is `[JsonRequired]`.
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

   *As built on 9 December 2026, in [the second slice](../../decisions/2026-12-09.md#the-second-slice-of-the-fields):*
   each rule is a code of `DecodeError`: a member left out is `Missing`, a `null` outside a `T?` is `Null`, a member
   twice `Twice`, a value of another kind `WrongKind` and a number that does not fit `OutOfRange` (choice 3213). An item
   given twice to a `HashSet`, a key given twice to a `HashMap` and a flag given twice are `Twice` too, where serde and
   .NET keep one of them without a word (3219). An array of a length, `T[N]`, is read when its item has a zero
   value, only as a field at first and wherever a value is since 24 December 2026
   ([4314](../../decisions/2026-12-24.md#an-array-of-a-length-read-anywhere)), and a list of another length is `WrongLength` (3220). The body of `decode` is built where it
   is checked, from the types of the fields as they are known there, so each copy of a generic type has its own.

7. **The names of a type are a table made while compiling,** one for each type that names one of the two interfaces:
   each name as it is written (camelCase), and in the cases formats ask for, snake_case, kebab-case, PascalCase and
   UPPER_CASE with underscores, made once, so a case asked for at run time costs nothing. *Decided when the part
   started ([choice 3192](../../decisions/2026-12-09.md#the-start-of-the-part-of-the-fields)).* A format picks one
   case for a whole value; the names of a JSON answer are the fields as written, which is what the web writes. The
   lookup is code made for the type, called straight from its `decode`: by the length of the name, then by its
   bytes, trying first the field after the one found last, since members mostly come in the order they were written
   (the order System.Text.Json tries first too).
   *As built on 9 December 2026 (choice [3218](../../decisions/2026-12-09.md#the-second-slice-of-the-fields)):* the
   lookup is no code made for each type but `TypeNames.find(name, case, first)`, a function of `std` that every format
   calls, by the length of the name and then by its bytes, with the member `first` tried before the others. The table is
   the one `encode` gives the encoder. *Since the writer of JSON was written against it, on 10 December 2026
   ([a type written as JSON](../../decisions/2026-12-10.md#a-type-written-as-json)):* the table holds each name as a
   format of text writes it after another member, with its comma, its quotes and its colon, `,"id":`, in each
   case, and `TypeNames.label(index, case)` lends it, so a name is written with one copy; `name` lends what is
   between the quotes.

8. **A type that writes its own `create` gets no `decode` made for it;** it writes its own, which may read a plain
   struct and give it to `create`. *Decided when the part started ([choice
   3193](../../decisions/2026-12-09.md#the-start-of-the-part-of-the-fields)).* `create` is where a type checks what
   it is given ([constructor](../../rules/types.md#constructor)), and a `decode` made from the fields would let
   input from outside past those checks, which is what a field that is not `public` already prevents for a literal
   in another module. Java's serialization made objects without their constructors, and its records are read through
   theirs. *Built on 9 December 2026 in the second slice, not with the words on a field (choice
   [3215](../../decisions/2026-12-09.md#the-second-slice-of-the-fields)):* a type made by a `create` of its own that
   names `IDecodable` writes its `decode`, and the compiler says so at the name of the type.

**The errors of reading** (choices 3079 to 3081, decided with the attributes and kept when they were let go):
- **An error is a value, not only a text** (3079): its code (a member missing, a `null` in a field that is not a
  `T?`, a value of another kind or out of the range of its type, a member twice), the path of the value
  (`$.user.age`) and the message. The JSON of an HTTP answer carries them as problem details (RFC 9457), so a
  client can show them in its own language, from the code.
- **The standard messages are English** (3080), as every message of SG, one for each code, with what it needs:
  "is missing", "must be a whole number".
- **Translation is a part of its own** (3081, [`localization.md`](localization.md)): the text of a
  message is its key in a catalog, so without a catalog a message is its text, and with one its translation, as
  ASP.NET Core translates its messages. Go's library translates nothing and gives errors as values, which a
  program or a package of translations turns into text.
- **The errors of one value are gathered.** *Decided when the part started ([choice
  3194](../../decisions/2026-12-09.md#the-start-of-the-part-of-the-fields)).* An error of the format (its syntax) or
  of a limit (proposal 11) stops the reading; any other (a member missing, a `null`, a value of another kind or out
  of the range of its type, a member twice) is kept, the reading goes on, and all are given together, up to the
  limit the format is given, 100 for a request ([choice
  3093](../../decisions/2026-12-08.md#checks-of-what-a-request-sent)), so an answer lists every member that is wrong
  at once, as ASP.NET Core's validation does. *As built on 9 December 2026 (choice
  [3213](../../decisions/2026-12-09.md#the-second-slice-of-the-fields)):* the codes that stop are `InvalidInput`,
  `TooDeep`, `TooLarge`, `TooManyErrors` and `ReadFailed`, as `stops()` says; the `decode` the compiler writes keeps the
  first code that does not stop, reads the rest of its value and gives that code, and the list of every error, with its
  path and its place, is the format's, given with its own error. *Since 11 December 2026 ([choice
  3302](../../decisions/2026-12-11.md#a-value-of-json-read-in-place)):* a code that does not stop given by
  `nextField` ends the members: it is kept as any other, and the members the value was left without are still
  told.

## Words on a field

*Decided on 7 December 2026, before the part started (choice 3083), in the place of the attributes decided before
them the same day (3074 to 3078 and 3082); a check on a field waits (3084).*

9. **`as "name"` gives the name outside**, for every format, and no case changes it:

   ```sg
   struct Token : IEncodable, IDecodable {
       string accessToken as "access_token"
       long expiresIn as "expires_in" = 3600
   }
   ```

   The name is not empty, not another field's, and has no character a format would have to escape: checked when
   compiled, so the table holds it ready to write. `as` already gives a name in SG (`read x as n { }`,
   `jobs.receive() as job =>`).

10. **`skip` in front of a field leaves it out of both:** it is not written, and it is not read, so it takes its
    default, written or the zero value of its type ([choice 3154](../../decisions/2026-12-08.md#zero-values)), and a
    field of a type with neither is an error. For a cache, or the hash of a password that must never go into an
    answer or a line of the log: `public skip string passwordHash = ""`. It stands where `readonly` stands.

    **Both words hold for every format** (3083): JSON, settings, the rows of a database and the values of a route
    and a query, since each writes and reads through the same `encode` and `decode`, and the table of names
    (proposal 7) is one for each type; and the log, which writes a struct by its text and opens none field by field.
    *Its text was decided before the part started ([choice
    3144](../../decisions/2026-12-08.md#what-the-log-writes-of-a-value-and-of-a-request)):* the text the compiler
    makes for `IFormattable` leaves a field with `skip` out, so `print(user)` does not show `passwordHash`, and
    neither does a line that writes `user` whole. *Decided when the part started ([choice
    3195](../../decisions/2026-12-09.md#the-start-of-the-part-of-the-fields)):* a word on a field that nothing reads
    is an error, `as "name"` on a type that names neither `IEncodable` nor `IDecodable`, and `skip` on one that
    names none of `IEncodable`, `IDecodable` and `IFormattable`.

    *As built on 9 December 2026, in [the third slice](../../decisions/2026-12-09.md#the-words-on-a-field):* a field is
    written `public readonly skip align(16) Type name as "name" : 4 = value`, and a word out of that order is an error
    that writes it whole (choice 3226); `skip` is a word only there, and a name anywhere else. A name outside is made of
    ASCII letters, digits, `_`, `-`, `.`, `$` and `@` (3227), so `@type` and `$ref` are names outside. "Not another
    field's" holds in every case a format may write: the names of each table the compiler makes, the fields of a
    struct, the variants of an enum or a union and what each variant carries, are told apart in each case, with a name
    outside or without, so `id` beside `ID`, both `id` in snake_case, is an error (3228). The words are written on a
    field of a struct alone, not on a variant or what it carries (3229). A word that nothing reads is an error where
    the type writes the member that would read it, too: `as` on a type that writes its own `encode` and `decode`, and
    `skip` on one that writes its own `format` and names neither of the others. A field with `skip` need not be of a
    type a format takes, and a struct whose fields are all `skip` is written as text by its name alone.

Not taken, each with its reason:
- **Attributes in brackets**, `[Name("user_name")]`, `[Ignore]`, `[NotNull("message")]` and `[Range(min: 13,
  max: 120)]`, decided first (3074 to 3078, 3082) and let go the same day (3083). JSON alone read them, so a check
  held on one path of a value: the same struct read from settings or a row, or built by the program, was never
  checked, and a rule of a type that holds on one path is not a rule of the type. They brought names of
  arguments that no call has, and `[NotNull]` said what the type says already, since a field that is not a `T?`
  is never null.
- **A check on a field** (`range(13, 120)`, `[EmailAddress]`), for now (3084): a check is code, a `create` that
  checks (proposal 8), a distinct type or an enum. When a page of HTTP asks for one, it comes as a word in front
  of a field, held wherever the field gets a value, as [what is deferred](../../deferred.md) sets out.
- **Text in a tag**, as in Go: checked by nothing, and read while the program runs.
- **Moving the fields of an inner struct up one level** (serde's `flatten`, Go's embedded struct): serde holds
  every member in a buffer to do it and is slower for it; a field of the inner type does the same with one
  level more.
- **A condition for each field on writing** (`omitempty`, `skip_serializing_if`): an option of the format,
  "leave out members that are null", covers what they are mostly used for.
- **A case for the names of one type** (`rename_all`): the case is the format's, for the whole value.
- **A converter on a field:** a type of its own, with `encode` and `decode` written by hand.

## Limits

11. **Input from outside cannot break a program that reads it.** *Decided when the part started ([choice
    3196](../../decisions/2026-12-09.md#the-start-of-the-part-of-the-fields)).*
    - **Depth.** The decoder counts the levels of structs, lists and maps against its limit and looks at the
      stack at each (`System.stackLow()`, as `std.json` does), so an input that goes too deep is an error,
      never a crash, also through a `T*` field that holds its own type. Writing stops at the same limit, so a
      circle through `shared` values is an error of the encoder. *As the writer of JSON built it ([choice
      3259](../../decisions/2026-12-10.md#a-type-written-as-json)):* the encoder keeps the error, and the `encode`
      the compiler writes asks it `stopped()` where a struct and a union begin and returns then; without the
      question the value was told to an encoder that wrote nothing until the stack ended.
    - **Counts.** Room is never reserved from a count the input claims beyond what the rest of the input can
      hold: a format of bytes that says a list has four billion items reserves what its remaining bytes allow.
    - **Errors say where.** The path of the value (`$.lines[3].price`) and the place in the input (a line and a
      column for JSON, a column for a row). A name from the input is written with what cannot be seen escaped,
      as the errors of `std.json` are today, and no value from the input is put into an error.

    *As built on 9 December 2026, in [the second slice](../../decisions/2026-12-09.md#the-second-slice-of-the-fields)
    (choices 3212 and 3213):* the model holds the limits as calls and codes of the decoder: `beginList` and `beginMap`
    give the count the input says, never more than the rest of it can hold, and `TooDeep`, `TooLarge` and
    `TooManyErrors` stop the reading. A format keeps them; the first that reads input from outside is JSON's.
    *Since 10 December 2026 ([choices 3269 and 3272](../../decisions/2026-12-10.md#a-jsonvalue-read-through-decode)),* the limit of memory is a call too:
    `reserve(nint bytes)` asks the decoder for room before an item of a list, an entry of a map or what a box owns
    is kept, and is `TooLarge` when the limit of the format has less left; the texts and the bytes a decoder gives
    it counts itself, and a format with no limit gives `Ok()`. The `decode` the compiler writes and the functions
    of the model that read a list, a set, a map and a box ask it, with the bytes the item is held in
    (`System.countedSize<T>()`, which the modules inside `std` alone may ask), so a `decode` written by hand that
    reads through them is counted with them.

## Reading without a copy

12. **A struct that carries a borrow can be read without copying its text.** *Decided when the part started ([choice
    3197](../../decisions/2026-12-09.md#the-start-of-the-part-of-the-fields)).* `struct Login<from input>` with
    `read string user` lends its text from the buffer it was read from, so a request read from its body allocates
    nothing for its text; the struct lives while the request does, which ownership already checks ([types that carry
    a borrow](../../rules/ownership.md#types-that-carry-a-borrow)). A text with an escape (`\n`, `\u00e9`) differs
    from its bytes in the input; the way proposed is RapidJSON's reading in place: the decoder writes the text
    without its escapes over the input, which it never makes longer, and lends that. Only the model's part is here:
    a decoder that lends text, and a `decode` of a type with a source, whose signature is set in the slice of
    reading, with a decoder of the tests that lends, before any format is written against `IDecodable`; serde added
    the borrow to `Deserialize` in its 1.0, and every `Deserialize` written by hand broke. The JSON part is set out
    in [`json.md`](json.md#reading-in-place) and was decided with it: a reader of JSON that lends, from which the
    type reads itself ([choice 3242](../../decisions/2026-12-09.md#the-start-of-the-part-of-json)). *Set on 9
    December 2026, in [the second slice](../../decisions/2026-12-09.md#the-second-slice-of-the-fields) (choice
    3214):* the signature comes in a slice of its own, the next: a type parameter lent with `ref` may then be a type
    that carries a borrow, a decoder that lends from its input names `ILendingDecoder<from source>`, and a type that
    borrows reads itself with `decode<D>(ref D from) from from.source`. The `decode` of a type that owns what it
    holds, and `IDecoder`, stay as they are. *Built on 9 December 2026, in [that
    slice](../../decisions/2026-12-09.md#reading-a-value-that-borrows-from-its-input) (choices 3221 to 3225):*
    `ILendingDecoder<from source>` is over `IDecoder` with `readLentString` and `readLentBytes`, which lend a text
    or bytes the input holds; the `decode` the compiler writes lends to a field that is a `read string`, a
    `read byte[]`, a value of a type that borrows from the input or a `?` of one, and a field that holds borrows
    inside it is an error that says to write `decode`; a decoder of the tests lends the lines of a text. Such a type
    is read and not written: a borrow is not `IEncodable`, so a value to write is held in a type whose fields own
    their values.

## Formats

13. **`IEncoder` and `IDecoder` are interfaces of `std`,** asked for after `where`, so a format is given as a type
    and every call is direct; a format is a type of its own module (the writer and the reader of JSON, the reader of
    a row, the reader of settings). *Decided when the part started ([choice
    3198](../../decisions/2026-12-09.md#the-start-of-the-part-of-the-fields)).* The encoder takes a null, a truth
    value, a whole number, a fraction, a text, bytes, the beginning and the end of a list, a map and a struct, the
    field that comes, a variant, and the kinds of proposal 15 by one call; the decoder gives the same back, the next
    field, item or key, and passes over a value. They are complete when they are published, and so is `IDescriber`
    (proposal 14), since an interface of `std` gains no method without a body after ([choice
    3151](../../decisions/2026-12-08.md#growing-without-breaking), read again by
    [3861](../../decisions/2026-12-20.md#methods-of-an-interface-with-a-body)): every call the members the compiler writes make
    is in them from their first version, and a call that may carry more takes a struct, which gains fields. The
    exact list is set by the first slice, with the writer and the reader of JSON written against it. *As built on 9
    December 2026:* `IEncoder` has 28 calls ([the first
    slice](../../decisions/2026-12-09.md#the-first-slice-of-the-fields)) and `IDecoder` 29 ([choice
    3212](../../decisions/2026-12-09.md#the-second-slice-of-the-fields)), each but `readable`, `fail` and `missing`
    giving a `Result` with a `DecodeError`; the writer and the reader of JSON are written against them in its part.
    *The writer of JSON, written against it on 10 December 2026, gave `IEncoder` its twenty-ninth call ([choice
    3259](../../decisions/2026-12-10.md#a-type-written-as-json)):* `bool stopped(read this)`, whether the encoder
    keeps an error and writes nothing more (proposal 11). *The decoder of JSON, written against `IDecoder` the same
    day, changed no call and one sentence of its contract ([choice
    3267](../../decisions/2026-12-10.md#a-type-read-from-json)):* a `decode` reads to its end the list, the map or
    the struct it began, also when it gives an error, as the one the compiler writes does. A decoder passes over a
    value that was given and not read, an item, the value of a key or of a member; it cannot pass over a list left
    open inside another, since `nextItem` does not say which list it asks of, and gives an error for one, never a
    value read wrong. Choice 3212 had said the decoder passes over all that such a `decode` left. *The limit of
    memory of JSON gave `IDecoder` its thirtieth call the same day ([choice 3269](../../decisions/2026-12-10.md#a-jsonvalue-read-through-decode)):*
    `Result<void, DecodeError> reserve(ref this, nint bytes)`, room asked of the limit of the format before a
    value is kept (proposal 11).

## A description of a type

*Decided on 8 December 2026, before the part started (choices
[3102 and 3103](../../decisions/2026-12-08.md#a-description-of-a-type-for-openapi)), for the description of an
API that [routing](http-routing.md#a-description-of-the-api) makes. Put off with it on 19 December 2026 (choice
[3798](../../decisions/2026-12-19.md#the-description-of-the-api-put-off)).*

14. **`describe` says what a type holds, without a value:**

    ```sg
    void describe<S>(ref S to) where S : IDescriber
    ```

    It is a function of the type, as `decode` is, since it describes the type and there is no value to give it; it
    has a type parameter, as `encode` has, so a format of schemas (OpenAPI, JSON Schema) gets a copy of its own and
    calls it straight. The compiler writes it from the fields, over the same model (proposal 3) and the same table
    of names (proposal 7): a struct's fields, each with its name outside, its type described by that type's own
    `describe`, and whether it has a default; an enum's variants; a union's variants, with what each carries.
    `as "name"` and `skip` hold for it as they hold for the other two: `encode`, `decode` and `describe` are one
    design, three walks of the same fields. The describer is given the name of each type, so that a format writes a
    type once and points to it after, as OpenAPI's components do, and a type that holds itself through a `T*` is not
    described for ever. What it is told of a field comes in a struct, which gains a field for the check of choice
    3084 when it comes ([choice 3198](../../decisions/2026-12-09.md#the-start-of-the-part-of-the-fields)).

    No interface names it, and there is no `IDescribable`: every type that names `IEncodable` or `IDecodable` has
    it, since what is read or written is what a schema describes. A program that never asks for a description
    pays nothing for it: what nothing calls is left out of the C ([slice
    204](../../decisions/2026-11-29.md#slice-204), choice 2300), so the member is written only into a program
    that makes a schema. A type that writes its `encode` or `decode` by hand writes its `describe` too, since only
    it knows what its text is: the types of `std` with a text of their own (proposal 4) write theirs. The kinds of
    proposal 15 are described as what they are, a moment as a text in the format `date-time` and a uuid in the
    format `uuid`. A description asked of a type that has none is an error of the compiler that names the type.

    What `validate` checks ([`IValidatable`](http-framework.md#errors)) is code, so a schema does not hold it; a
    check written as a word on a field ([deferred by choice
    3084](../../decisions/2026-12-07.md#two-words-on-a-field-again)) would be written into it.

## Kinds of their own

15. **A decimal, a uuid and a moment are kinds of the model, beside a whole number and a text:** a
    [`decimal`](decimal.md), a [`Uuid`](uuid.md), and a `DateTime` or a `DateTimeOffset` with its offset. *Decided
    when the part started ([choice 3199](../../decisions/2026-12-09.md#the-start-of-the-part-of-the-fields)); the
    decimal and the uuid were built with their types on 20 December 2026 ([choice
    3899](../../decisions/2026-12-20.md#a-decimal-read-from-outside), [choice
    3911](../../decisions/2026-12-20.md#a-uuid-an-identifier-made-anywhere)), a day without its time the same
    day and a time of day the next ([choice 3927](../../decisions/2026-12-20.md#a-day-and-a-time-of-day)).* The
    encoder takes them by one call, whose value is an `open` union with a variant for each kind, and the decoder is
    asked for one by its kind and gives it, or the text the format keeps for it, which the type reads. A format
    writes what it has for each: a format of text its text, JSON a decimal as a number with its digits and the other
    two as strings, a moment in RFC 3339; a format of bytes its own kinds, PostgreSQL's `numeric`, `uuid` and
    `timestamptz`, CBOR's tags 4, 37 and 1; and a kind it does not know, in the `_` of its `match`, as its text.
    Through them a driver sends a parameter as its type and tells a column from another, which a whole number, a
    text and bytes cannot say: a `uuid` from a `bytea`, a `timestamptz` from an `int8`, so that a column read as a
    type it is not stays an error ([`sql.md`, proposal 11](sql.md#reading-rows)).

    Serde has no such kinds, and the formats that need them pass them through a struct of a special name,
    `$serde_json::private::Number` for a number of any length and `$__toml_private_Datetime` for a time of TOML; its
    numbers of 128 bits came after its first version, as methods whose body fails in a format that has not written
    them. One call with an `open` union lets a kind come after `IEncoder` and `IDecoder` are published, since an
    interface of `std` gains no method without a body once it is ([choice
    3151](../../decisions/2026-12-08.md#growing-without-breaking), read again by
    [3861](../../decisions/2026-12-20.md#methods-of-an-interface-with-a-body)) and a union that is `open` gains variants: a day
    without its time, which .NET added in its sixth version and Java in its eighth, is a new variant, which a format
    that does not know it writes as its text. The variants of the types built by the first slice come with it, the
    others with their types.

    A kind that one database has, PostgreSQL's `inet` or `int4range` or SQL Server's `hierarchyid`, is no variant:
    where others plug in is not a closed list of `std` ([choice
    3150](../../decisions/2026-12-08.md#growing-without-breaking)). *Decided on 20 December 2026 ([choice
    3886](../../decisions/2026-12-20.md#reading-the-rows-of-a-database)):* it goes by its name and its text,
    `writeNamed(kind, text)` and `readNamed(kind)`, two methods with a body that write and read the text, so every
    format takes it unchanged; the type that holds it is written by the package of its driver. `SpecialValue` does
    not carry it, since it is `ICopyable` and holds no text. A format that keeps the kinds of its values, the
    parameters of a command, keeps the name with the text, as `DbValue.Other`, and a row of a database gives the text
    only from a column of that kind.

## What uses it

- **JSON** ([`json.md`](json.md)): a struct read from a text or a stream and written into
  one, the names of its calls, how a union is written, the options of the format, reading in place.
- **Settings**: a file, the environment and the command line, one over the other, read into one struct of the
  program; a source keyed by paths (`DATABASE__PORT`) sees a struct as fields at each level. Set out with the
  start of a program in [`http-framework.md`](http-framework.md#settings).
- **Databases** ([`sql.md`](sql.md#reading-rows)): a row read into a struct by the names of its
  columns, the columns matched to fields once for each query and not for each row, as Dapper does; the
  parameters of a command written from a struct.
- **A request** ([`http-routing.md`](http-routing.md#what-an-endpoint-asks-for)): the values of the route, the query, the
  headers and a form read into the struct an endpoint asks for, as ASP.NET Core's `[AsParameters]`; a text
  read into a number on the way.
- **The log** ([`observability.md`](observability.md#the-log)): no format of the fields, since a line writes the
  values its template names and a struct written whole is its text ([choice
  3144](../../decisions/2026-12-08.md#what-the-log-writes-of-a-value-and-of-a-request)); a field with `skip` is not
  in that text either (proposal 10).
- **A description of an API** ([`http-routing.md`](http-routing.md#a-description-of-the-api)): the types an
  endpoint reads and gives, written into the schemas of an OpenAPI document by `describe` (proposal 14); put off
  (choice 3798).
- **Messages in the language of the reader** ([`localization.md`](localization.md)): the standard
  messages of reading, translated from a catalog.
- **The command line** could read into a struct too, as clap's derive does; it is not in the order of parts,
  and is proposed when its module is next opened.
- **Formats others write** (MessagePack, CBOR, TOML, YAML) implement the two interfaces of `std`, and every
  type that names `IEncodable` goes to them with nothing more written.

## What grows without breaking

*Written when the part started ([choice 3152](../../decisions/2026-12-08.md#growing-without-breaking)) and decided
with the rest ([choice 3201](../../decisions/2026-12-09.md#the-start-of-the-part-of-the-fields)).*

- **A format.** A module writes a type that names `IEncoder`, `IDecoder` or both, and every type that names
  `IEncodable` goes to it with nothing more written; nothing in `std` changes.
- **An option of a format,** a field of the struct of its options, with its default written where zero is not the
  right value ([choice 3147](../../decisions/2026-12-08.md#growing-without-breaking)).
- **A code of an error of reading:** `DecodeError` is `open`, so a code a new version adds goes to the `_` of a
  program's `match`.
- **A type the model does not take today,** an `atomic` value or a `weak` one, as a field or as the key of a map: a
  field or a key of one is an error at its type today, so taking it later changes no program that compiles. Swift
  wrote a dictionary whose keys were neither texts nor numbers as a list of keys and values, and could give it the
  form of an object only for the types that ask for it (SE-0320), since what programs had written was read that way.
- **A kind of its own** (proposal 15): a variant of the `open` union the encoder takes, which a format that does not
  know it writes as its text, so that none breaks.
- **A word on a field,** the check of [choice 3084](../../decisions/2026-12-07.md#two-words-on-a-field-again) or
  another: a program that does not write it never meets it, and what it says reaches a describer through the struct
  of the facts of a field, which gains a field for it (proposal 13).
- **A case of names:** the cases a format picks from are an `open` enum, and a case added is one more column in each
  table of names (proposal 7).
- **Reading without a copy in another format:** the signature of a `decode` that lends is there from the slice of
  reading (proposal 12), so a format that lends adds no member.

What does not grow: the calls of `IEncoder`, `IDecoder` and `IDescriber`, which gain no method without a body
once they are published ([choice 3151](../../decisions/2026-12-08.md#growing-without-breaking), read again by
[3861](../../decisions/2026-12-20.md#methods-of-an-interface-with-a-body)), so every call the members the
compiler writes make is in them before they are, and a call that may carry more takes a struct. And what the
compiler writes for a type is what a format reads, so the fields go to it in the order they are written and by the
names of the table, in every version.

## What the language gains

- Two interfaces whose bodies the compiler makes from the fields (proposals 1, 2, 5, 6).
- In an interface of the language, a method with a type parameter (`encode<E>`) and a function of the type
  (`decode`). Like an interface that names `Self`, they are asked for after `where` and are never the type of a
  value. Interfaces of a program do not get them now
  ([an interface of your own](../../rules/types.md#an-interface-of-your-own)); they can come when a program
  needs them.
- Two words on a field, `as "name"` and `skip` (proposals 9, 10), and the errors of reading as values; `skip` leaves
  a field out of the text the compiler makes for `IFormattable` too (choice 3144).
- A table of names for each type that names one of the two interfaces, and its lookup (proposal 7).
- Reading into a type that carries a borrow (proposal 12), with an interface that lends from a source,
  `ILendingDecoder<from source>`, and a type parameter only lent with `ref` that may be such a type (choices 3214 and
  3222).
- `describe`, a third member made from the fields for every type that names one of the two interfaces, which
  describes the type without a value (proposal 14, choices 3102 and 3103); put off with the description of the API
  (choice 3798).
- A decimal, a uuid and a moment as kinds of the model, which the members the compiler writes give to a format
  (proposal 15).

## What it costs, and how it is measured

- **At run time, what a walk written by hand costs.** Measured as the generics were: the `encode` and `decode`
  the compiler writes against the same walk written by hand over the same encoder and decoder, taken in turns,
  on small, medium and large values. A difference is a fault of the compiler.
- **Memory.** Writing allocates nothing but its output. Reading allocates what the fields own (a block for each
  text, list and map) and nothing for a struct of numbers; read without a copy (proposal 12), nothing for its
  text either.
- **The size of the program and the time to compile it,** a copy for each type and each format a program uses:
  measured on a program of fifty types written to two formats.
- **At the end** ([`json.md`](json.md) and [`benchmarks.md`](benchmarks.md)): serde_json with its derive,
  System.Text.Json with its source generator, Go's `encoding/json` in both versions and Zig's `std.json`, reading
  the files of json-benchmark (canada, citm_catalog, twitter) into types and writing them back, and the small
  objects of an API, with C where it marks the ceiling.

## The slices

1. **Writing.** *Built on 9 December 2026 ([choices 3203 to
   3210](../../decisions/2026-12-09.md#the-first-slice-of-the-fields)).* The error of `std.encoding` renamed
   `EncodingError` (choice 3200); the model and the two interfaces in `std`; the `open` union of the kinds of proposal
   15, with the variants of the types that are built by then, `DateTime` and `DateTimeOffset`; `encode` made for every
   kind of type, `encode` written by hand, and an encoder of the tests that writes what it is told, line by line. The
   page of types on the site gains `IEncodable`.
2. **Reading.** *Built in its first half on 9 December 2026 ([choices 3212 to
   3220](../../decisions/2026-12-09.md#the-second-slice-of-the-fields)).* `decode`, the table of names and its lookup,
   the rules of proposal 6, the limits of proposal 11 as codes of the decoder, the errors, gathered, and the rule of
   `create`, which was to come with the words on a field (choice 3215); `Duration` and `SocketAddress` written and read
   as their text; `IDecodable` on the site. **Its second half is a slice of its own,** *built the same day ([choices
   3221 to 3225](../../decisions/2026-12-09.md#reading-a-value-that-borrows-from-its-input))*: the signature of a `decode` that lends, tried with a decoder of the tests that lends
   (proposal 12), and `ILendingDecoder` on the site.
3. **The words on a field**, `as` and `skip`, and `skip` in the text the compiler makes for `IFormattable` too.
   *Built on 9 December 2026 ([choices 3226 to 3229](../../decisions/2026-12-09.md#the-words-on-a-field)).*
4. **Reading without a copy in JSON,** its reading in place, when [`json.md`](json.md#the-slices) is built: a reader
   of JSON that names `ILendingDecoder`, its last slice ([choice
   3242](../../decisions/2026-12-09.md#the-start-of-the-part-of-json)). *Built on 11 December 2026 ([choices 3297 to
   3303](../../decisions/2026-12-11.md#a-value-of-json-read-in-place)):* `JsonInPlace`, which `Json.inPlace(ref
   bytes)` gives, lends a text where it lies and writes one with escapes over its own bytes.
5. **A description of a type,** `describe` and `IDescriber`, with the last slice of
   [routing](http-routing.md#the-slices), which writes it into OpenAPI. *Put off with it on 19 December 2026 (choice
   3798).*

Each slice is tested interpreted and compiled, under the sanitizers, with the cases a hostile input makes
(proposal 11); then JSON is built on it, the fourth part.
