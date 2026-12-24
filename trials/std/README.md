# std: text and data

The modules of `std` that read, check, change and write text and data, each alone, in SG, Go and Rust: `json`, `regex` and
`unicode` so far, and `encoding`, `url`, `uuid`, `decimal` and `time` after them (choice 4302). How anything here is measured is in
[How it is measured](../../benchmarks/method.md); the core stands in [`core`](../core/README.md), tasks in
[`tasks`](../tasks/README.md).

## Why these

- **They are what stands between a program and everybody else**: a request, a file, a log, a line of an invoice come as
  text and leave as text. A service that answers in a millisecond often spends most of it here.
- **Each is the call people know**: that of Go's library, or of the crate nearly every program of Rust takes for it, written as its
  documentation shows it, with nothing tuned.
- **Each runs alone**, in a process of its own, so that a slow one cannot hide behind the others.
- They are in [`measure.py`](../measure.py), `std/json` and the others, with their inputs.

**What had been seen before.** Most of these trials are older than the module's turn, and were run once or twice between 21
November and 23 December 2026, some with Zig; what they told is in [the library](../../benchmarks/library.md). So their first inputs are
not new to us. New are the operations marked so below and **all of the second inputs**, which are not run while SG is
mended (choice 4057).

**Zig** is measured no more (choice 4301). Its programs stay in the folders of the older trials, beside the dated tables they
are of.

## json

`std/json` reads a document nobody knows beforehand, into a tree: `JsonValue` in SG, `any` in Go, `serde_json::Value` in Rust.
`std/json_typed` reads one into the types of the program and writes it from them, as nearly every program does:
`Json.decode`, `json.Unmarshal`, `serde`.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `json sum`, records | Reads a document whole and walks all of it | A document whose shape is not known: a tool, a store, a proxy | 100 MB of records of ten members | 100 MB of long notes, one word in four with an escape (`\n`, `\"`, `\u015f`): a reader that is quick over plain text meets what it has to change |
| `json sum`, numbers | The same | Reading a number is work of its own | 100 MB of coordinates of 17 digits, as `canada.json` | Whole numbers and those of one or two places, as nearly all numbers are |
| `json copy` | Reads and writes back | A proxy, a store | The records | The long notes: escapes read and written |
| `json lines` | A document on each line | Logs and exports (NDJSON) | A record a line, 340 bytes | Three members a line, 45 bytes: what one call costs, whatever it reads |
| `json get` **new** | Looks members up by their name in 1,000 objects | What a program does with a tree once it has it | Objects of 10 members | Of 1,000 members, where looking at one after another would show |
| `json_typed read` | An array read whole | The answer of another service | The records | Members in an order of their own in each record, five of fifteen unknown to the type: what a service gives that has grown since the program was written |
| `json_typed write` | Records written | Every answer in JSON | 10 MB, ten times | 10 MB of long notes, ten times: the escapes |
| `json_typed lines` | A record a line | An event at a time | The records | The order of their own, as above |
| `json_typed part` | Six members of a record read, the others passed over | A little out of a large document | The records | The six at the end of a line of 20 KB: passing over is all there is to do |
| `json_typed stream` | A record after another from a file, with the memory of one | An input larger than the memory. **The memory is the number to look at** | The records | Records of a megabyte: what is kept from one to the next |
| `json_typed request` **new** | The text of an order read and its answer written, in memory | A service's day. A large file hides what a call costs before it reads its first byte; this shows it | Orders of 300 bytes, answers of 700 | Orders of 20 KB |

The inputs come from [`inputs/json.sg`](../inputs/json.sg), the first from the seed 1 and the second from the seed 2; the orders and the
objects of `get` are made by each program, the same in all. How often those two are done is such that SG took about 0.4 s on the day they
were written, and 0.8 s for the objects of 1,000 members, whose making takes a tenth of it; the work is the same for all three, and is
never changed for a result.

**The builds.** Go has two: `encoding/json`, and `encoding/json/v2`, the new one people move to for its speed (choice 4047).
Rust has `serde_json`, each also [tuned](../../benchmarks/method.md). All of them count.

**Whom it favours, and what to know.**

- **A tree in Go is a map**, and maps have no order. So what `copy` writes in Go is held by what it says and not by its
  bytes, and the numbers with a fraction are added up by their bits, which gives the same in any order. SG keeps the
  order of the members, and so does Rust with `preserve_order`, which people turn on when they want their document back as it was.
- **A number in Go's tree is a `float64`**, also a whole one, and 2^53 + 1 is not the number it was. SG and Rust keep
  whole numbers whole. That favours Go a little, which has less to tell apart. The inputs hold no whole number past 2^53.
- **Rust reads numbers to the nearest** (`float_roundtrip`), as SG and Go always do. Without it `serde_json` is quicker, and now
  and then one off in the last place (choice 1634).
- **`part` favours SG and Rust**, whose types can lend a text from the line. Go copies each.
- **`request`**: Go shares the texts of the order with its answer and Rust lends them. SG, which does not write a value that borrows, moves
  them: none of the three copies one.

**Left out:** readers of JSON for one kind of processor's instructions or in `unsafe` code (`simd-json`, `sonic`), and generators of code
for Go (`easyjson`), which people turn to when the plain way was too slow for them, and not first.

## regex

A pattern held to a text: `Regex` of `std.regex`, `regexp` of Go's library, the crate `regex` of Rust. In all three the time
a search takes grows with the text and no faster, whatever the pattern.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `find`, an address | Every match in one text | The most ordinary search. The text every match has in it (`@example.com`) lets an engine skip | `[a-z]+[0-9]+@example\.com` in 100 MB of a log | A date, `[0-9]{2}/[A-Z][a-z]{2}/[0-9]{4}`, in 100 MB of an access log: it begins with a digit, as much else there does, and has no word to look for |
| `find`, three words | The same | One of a few words, as `grep` is asked | `timeout\|refused\|payment` | `deadlock`, which is nowhere in the text: all of it is read for nothing |
| `find`, words **new** | The same | Letters past ASCII, which most of the world writes; nothing else here meets them | `\p{L}+` in 100 MB of many writings: every word is a match | `(?i)güneş\|straße\|москва` in words of which a third are in capitals and a third in small letters |
| `fields` | Each line taken apart into its groups | Reading a log without a parser | Seven groups of the log | Ten groups of the combined format of nginx and Apache, the pattern every tool for logs has |
| `replace` | Each address written anew in each line | Taking out what must not be kept | One match in each line | Lines with no match: how dear it is to change nothing |
| `split` | Each line cut | Columns with spaces between them | ` +`, twelve pieces a line | `, *` in lines with one comma or none |
| `check` | Short texts held to a pattern | An address, a name, a number of a form: what a service does with every field. What a call costs shows here | Eight texts in turn, half of them addresses | Eight that are none for their last letter alone, so that each is read to its end |
| `compile` | A pattern made ready | A filter a user writes, a rule from a file | Eight patterns in turn, short and ordinary | `(?i)\b(...)\b` of 200 words, as a filter of words has |
| `hostile` | A long text of one letter | A pattern that keeps an engine which goes back over the text busy for ever: it must take no longer than another text of its length | `^(a+)+$` | `^(.*)(.*)(.*)a$`, which such an engine tries in every way to cut the text in three |

The log comes from [`inputs/text.sg`](../inputs/text.sg), the text of many writings and the words in capitals from
[`inputs/unicode.sg`](../inputs/unicode.sg) and the access log from [`inputs/access.sg`](../inputs/access.sg); the first inputs
are of the seed 1, the second of the seed 2. The words of 200 are three syllables each, no two the same.

**Whom it favours, and what to know.**

- **The classes are written out**, `[0-9]` and not `\d`: `\d` is every digit of Unicode in Rust and those of ASCII in SG and Go.
- **`find` favours Go a little**: it reads the file as bytes, where SG and Rust look whether the text is UTF-8 first.
- **`split` favours Go and Rust**, whose pieces lie in the line, and **`replace` favours Rust where nothing matches**, which gives
  the line back; SG gives texts of its own in both, and Go in the second. That is what the calls of each library do, so it is left so.
- **`compile` counts what a library does when it is given the pattern.** SG and Rust build some of their tables while they
  search, and what is put off until then is in the other rows.
- **Another pattern than was planned for `hostile`:** `(.*)(.*)(.*)x` was to be its second. There is no `x` in the text, so an engine that
  looks for one first has nothing left to do, and the row would show that and not the pattern.

**Left out:** PCRE2, Oniguruma and Go's `regexp2`, which go back over the text and offer back references in exchange; and
sets of patterns looked for at once (`RegexSet`, Hyperscan), which SG and Go do not have.

## unicode

Characters: what kind each is, and whether two texts that look the same are the same. SG has `Unicode` of `std.unicode` and
the calls of `char`; Go has `unicode`, `unicode/utf8` and `golang.org/x/text/unicode/norm`; Rust has `char`, `str` and ICU4X.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `category` | The general category of each character, one of 29 | The whole table, for a tool that takes text apart | 100 MB of many writings, 43 characters in a hundred past ASCII | Korean and Vietnamese alone, 47 in a hundred: the one has 11,172 syllables in one long run of the table, the other letters from several places of it |
| `nfc` | Each line into NFC | What a name or a word typed on a Mac or by a phone goes through before it is kept or compared | The text in NFD, 121 MB | Korean and Vietnamese, of which every word changes: a quick look that most text passes helps nowhere |
| `nfd` | Each line into NFD | Taking accents off, the names of files on a Mac | The text in NFC | The same two |
| `check` | Whether each line is in NFC | What a service asks before it does the work; nearly always the answer is yes | The text | The same two: a syllable of Korean is NFC, and so is a letter with two marks, and each has to be looked at to know it |
| `kinds` **new** | Capitals, small letters, numbers and spaces counted | The questions a program asks of a character every day: a password, a name, the first letter of a word | The text of many writings | An access log, all of it ASCII, as most text on a server is |
| `utf8` **new** | Whether bytes are UTF-8 | Every text that comes from outside, before anything else is done with it | 100 MB as one, 40 times over | Lines of about 40 bytes, each looked at alone, as names and titles come: what a call costs |

The text comes from [`inputs/unicode.sg`](../inputs/unicode.sg), the second inputs from its shapes `marks` and `short` with the seed 2. The
lines are read as each language reads them, and the normal forms are written into a file that must be what
Python's `unicodedata` makes.

**The builds.** Rust has ICU4X, the fastest of its ways to a normal form, and is built once more with `unicode-normalization`, the
crate most programs have (choice 1659), each also [tuned](../../benchmarks/method.md).

**Whom it favours, and what to know.**

- **Go has no row in `category`** (choice 4305): its library has a table for each category and no call that says which one a
  character is of. A program that tried 29 tables after one another would measure something nobody writes. `kinds` asks Go what
  its people ask.
- **`kinds` does not ask what a letter is.** In SG and Go a letter is what Unicode's categories L say, in Rust what the property
  Alphabetic says, which holds some marks too. What is a capital differs the same way, by signs such as `Ⓐ`, and the text has none of them.
- **`check`, `kinds` and the normal forms favour Go a little**: it does not look whether a line it reads is UTF-8, and SG and Rust do.
- **`nfc` and `nfd` favour Rust a little**, which writes into a text it keeps, as ICU4X's `normalize_to` asks for. SG gives a new
  text for each line, and Go gives the line back where nothing changes, and new bytes where something does.
- **`utf8` in Rust is `str::from_utf8`**, which every program calls, and not the crate `simdutf8`, which people turn to when that was too slow.

**Left out:** NFKC and NFKD, which are the same work with a larger table, and characters as a reader sees them (grapheme clusters), which
neither SG nor the standard libraries of Go and Rust have.

## Running

```sh
python3 trials/measure.py std/json std/json_typed std/regex std/unicode            # checked, then measured
python3 trials/measure.py std/json std/json_typed std/regex std/unicode --closing  # the second inputs
python3 trials/measure.py std/json std/json_typed std/regex std/unicode --check    # only that every build says the same
```

## Changed since

- **`json`** printed the sum of its numbers with a fraction, added in the order they came, until 24 December 2026. It prints the sum
  of their bits since then, for Go's sake (above). The work is that of an addition for each number, as before.
- **`regex`** took its patterns for `split` and `hostile` from its own text until 24 December 2026, and takes them from the command line since
  then, and `fields`, `check` and `compile` are told which of two inputs they have. The first inputs are the same as before.
