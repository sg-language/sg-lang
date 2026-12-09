# json

The module `std.json`, inside the language's own module (see [`std`](../README.md)). JSON (RFC 8259) read strictly into a `JsonValue`, looked into without a panic, built and changed by hand, and written back on one line or indented; `JsonReader` gives the tokens of a text one after another, lent from the bytes it is given, for a text too large to hold as values; it is the reader beneath `Json.parse` too.

Types: `Json`, `JsonValue`, `JsonObject`, `JsonOptions`, `JsonError`, `JsonErrorKind`, `JsonReader`, `JsonToken`, `JsonText`. Every method, with programs that run: [JSON](https://sg-lang.org/library/json) on the site.

## Naming its types

The types are seen from every file of a program, with no `require` line and no `use` line
(see [`std`](../README.md#naming-a-type)).

## What is here

- `json.sg`: the module.
- `interpreter/tests/std/json/`: programs of one file, each with the `.out` file of what it prints. `cargo test`
  in `interpreter/` runs each interpreted and compiled, under the
  sanitizers; `sg <name>.sg` there runs one, and `UPDATE_GOLDEN=1 cargo test --release --test golden` writes the
  `.out` files again.
- `interpreter/tests/std/json/json-suite`: the 318 parsing cases of JSONTestSuite (`a_json_suite` in `interpreter/tests/cli.rs`).

Beneath all reading is `JsonReader` (choices 3240, 3248 to 3251): it is given bytes and lends each token from them, and `Json.parse` steps it and puts what it finds into values, the arrays and objects open waiting on a list. Arrays and objects are written by a recursion that goes on with a list of its own where the stack runs low (`System.stackLow()`, looked at every 16 levels; choices 1820, 1832, 2970). So a text as deep as `maxDepth` allows needs no deep stack either way; `ok_json_small_stack` is run compiled on a stack of 1 MB on Linux by `cli.rs`.

## How it was decided and built

Each row is a decision with its reason, in the order it was made, moved here from `design/rules/library.md`
when the module left `std` as a package (choice 2266; it is a module inside `std` since choice 2964, and the
rows keep the names of their day); the choices are in [the records by day](../../../../design/decisions/README.md).

| Topic | Decision | Reason |
|---|---|---|
| <a id="json-as-built"></a>JSON, as built | `Json.parse(read text)` gives a `Result<JsonValue, JsonError>` (`Json.parse(read text, options)` since the hundred-and-forty-eighth slice); `JsonValue` is `Null`, `Bool`, `Integer` (a whole number that fits a `long`), `Number` (every other, written back with a `.` or an exponent), `String`, `Array` or `Object`, a `JsonObject` that keeps its members in order (`add` panics on a name that is there, `set`, `remove`, `get`, `names()`) and finds a name by looking at each up to 16 members, through a table past that. `v.get(name)`, `v.at(i)` and `as*` give `null`, never a panic. `toJson()` on one line, `toJson(JsonOptions { indent = n })` on lines (`toJsonIndented(n)` until the hundred-and-forty-eighth slice), escaping only the quote, the backslash and the control characters; writing NaN or an infinity is a panic. Strict RFC 8259: no comments, trailing commas, `NaN` or byte order mark, a name twice an error, half of a surrogate pair an error, nesting to 128; a `JsonError` has the line, the column in characters and a `JsonErrorKind`, a character that cannot be seen named by its code. `==` compares objects in any order. In `std/json.sg`, tested with the 318 parsing cases of JSONTestSuite; 1.15 times cJSON's time. Approved on 19 November 2026, the hundred-and-twenty-eighth slice (choices 1411, 1434-1445) Since the hundred-and-forty-second slice (20 November, choice 1594, from the second scan of the library): a key in an error has the characters a reader does not see escaped (`UnicodeCategory.hides`, shared with `Log`, zip names and the command line); `remove` stays linear, as `IndexMap.shift_remove`; a value read takes 50 to 200 bytes a byte of text, written in the library page; `toJson` writes any depth, which `Json.parse` reads to 128. Since the hundred-and-forty-eighth slice (21 November, choices 1600, 1617-1619, 1623): `toJson` writes 128 levels too and one more is a panic; `JsonOptions { maxDepth = n, indent = k }`, `ICopyable` and given by value, sets the depth of both and the indentation of `toJson`, with no upper bound (each level takes some stack); `TooDeep(limit)` says the depth. Since the hundred-and-forty-ninth slice (21 November, choices 1638-1640, from measuring `std` against Rust and Zig): a `JsonValue` takes 32 bytes, not 96, since a `JsonObject` holds its members behind one pointer, `null` while it has none, and a value read takes about 10 to 30 bytes a byte of text; `o.values()` gives the values in the order of `o.names()`; on 100 MB SG reads, walks and writes JSON faster than `serde_json` and Zig's `std.json`, in less memory (the table is in [the library's benchmarks](../../../../benchmarks/library.md)). Since the hundred-and-sixty-sixth slice (24 November, choice 1814): `JsonReader`, the tokens of values one after another (`JsonToken`), a number as written and a name twice left to the program, over a text that may grow between calls (`more`, `rebase`); `Json.parseNext`, approved in 1806, was left out for it. After that slice (choice 1826): a `JsonToken` is `IFormattable`, `Name("id")`, `Number("1.50")`. Since the hundred-and-sixty-seventh slice (24 November, choice 1829): `Json.parse` and `toJson` keep what is open on a list, not in a recursion, so a level takes no stack and `maxDepth` is the only bound; reading costs 1% to 6% of the time of the recursion. Since the hundred-and-sixty-eighth slice (24 November, choices 1832-1834): they call themselves until no more than an eighth of the thread's stack is left (`System.stackLow()`, for `std` alone, looked at every 16 levels), and the list takes the rest; as fast as the recursion, and still bound only by `maxDepth`. Since the first slice of the part of JSON (9 December 2026, choices 3233, 3240, 3244 and 3248 to 3251): `JsonReader.next` is given bytes and lends its tokens, a name and a string as a `JsonText` (`written`, `escaped`, `equalsText`, `toString`) and a number as the text it is written with; `Json.parse` reads through the steps of the reader, the arrays and objects open on a list from the first level, as fast as it read by calling itself; a number written as a whole number that no `long` holds is `NumberOutOfRange`, where it was the nearest `double`; a string is gone over eight bytes at a time, and a `double` is made of the digits read as the number is gone over, by Eisel and Lemire's way where Clinger's does not reach; bytes that are not UTF-8 are `InvalidUtf8`. | serde_json's `Value` with `preserve_order`, which reads a name twice and keeps the last (Go's `encoding/json` too); SG refuses it so that two readers cannot disagree. No `#[derive(Serialize)]`: no reflection or macros |

## Licence

MIT or Apache 2.0, as the repository.
