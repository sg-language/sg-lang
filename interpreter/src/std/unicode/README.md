# unicode

The module `std.unicode`, inside the language's own module (see [`std`](../README.md)). The general category of a character (`c.category()`), and the normal forms of Unicode (UAX #15): a text in NFC, NFD, NFKC or NFKD, and whether it is in one already.

Types: `UnicodeCategory`, `Unicode`, `NormalizationForm`. Every function, with programs that run: [Normal forms of Unicode](https://sg-lang.org/library/unicode) on the site.

## Naming its types

The types are seen from every file of a program, with no `require` line and no `use` line
(see [`std`](../README.md#naming-a-type)).

## What is here

- `category.sg`: `UnicodeCategory`, read from the tables of the compiler (`System.charCategory`); a file at the
  top of `std` until choice 2973, and read for a program that names the type or calls `category()`. Its test is `interpreter/tests/cases/ok_char_category`.
- `unicode.sg`: the normal forms.
- `tables.sg`: the tables of Unicode 17.0, made by `interpreter/tools/unicode_tables.py` from the Unicode
  Character Database (do not edit; run the tool, which checks every code point against Python's normalization).
- `interpreter/tests/std/unicode/`: programs of one file, each with the `.out` file of what it prints. `cargo test`
  in `interpreter/` runs each interpreted and compiled, under the
  sanitizers; `sg <name>.sg` there runs one, and `UPDATE_GOLDEN=1 cargo test --release --test golden` writes the
  `.out` files again.
- `interpreter/tests/std/unicode/normalization-suite`: Unicode's `NormalizationTest.txt` with `check.sg` (`a_normalization_suite` in
  `interpreter/tests/cli.rs`: compiled, every line and every other code point; interpreted, the lines).

## How it was decided and built

Each row is a decision with its reason, in the order it was made, moved here from `design/rules/text.md` when the
module left `std` as a package (choice 2287; it is a module inside `std` since choice 2964, and the rows
keep the names of their day); the choices are in [the records by day](../../../../design/decisions/README.md).

| Topic | Decision | Reason |
|---|---|---|
| <a id="normal-forms-of-unicode"></a>Normal forms of Unicode | *Decided on 20 and 21 November 2026 (choices 1599, 1611 to 1615), and built in the hundred-and-forty-seventh slice.* `text.normalize(form)` gives a new `string` in a normal form of UAX #15 and `text.isNormalized(form)` says whether the text is in it; the form is a `NormalizationForm` of `std`, `C`, `D`, `KC` or `KD` (C#'s names), always written. The work is the compiler's own, as the case of a text is: the interpreter and compiled code read the same tables (the combining class, the quick checks and the full decompositions of each code point, found in three steps, and the pairs that compose; Hangul by its rule), in compiled code only in a program that normalizes, apart from the tables of case. The quick check looks at the text first, and a text in the form is copied as it is; the rest is normalized a piece at a time, a piece ending before each starter the check says Yes to. The output is always Unicode's: no Stream-Safe Text Format, and the marks of a run are put in order by a stable sort, in O(n log n) however long the run. Tested by every line of `NormalizationTest.txt`, interpreted and compiled, and every code point against Python's Unicode 17.0. Zip names are compared by the canonical caseless match (D145) Since the two-hundred-and-second slice (28 November 2026, choices 2287-2290): `Unicode.normalize(read text, form)` and `Unicode.isNormalized(read text, form)` of the official package `unicode`, written in SG, with the tables in `tables.sg` made by `tools/unicode_tables.py` (each character of a decomposition held with its class and the bit of composing, so it needs no lookup); the compiler's own tables and code of normalization are gone, and `text.normalize` is told where the forms are. | Rust has them in the `unicode-normalization` crate (`s.nfc()`, `is_nfc`), Go in `golang.org/x/text/unicode/norm`, which inserts U+034F after 30 marks and so changes the text; C# has `Normalize` and `IsNormalized` |

## Licence

MIT or Apache 2.0, as the repository.
