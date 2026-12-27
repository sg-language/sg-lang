# std: text and data

The modules of `std` that read, check, change and write text and data, each alone, in SG, Go and Rust: `json`, `regex`,
`unicode`, `encoding`, `url`, `uuid`, `decimal` and `time` (choice 4302). [Two programs](#two-programs) then have
all of them at once, and two of [a public benchmark](../public/README.md), `json-serde` and `regex-redux`, stand beside them.
The numbers are in [Text and data against Go and Rust](../../benchmarks/data.md).
How anything here is measured is in
[How it is measured](../../benchmarks/method.md); the core stands in [`core`](../core/README.md), tasks in
[`tasks`](../tasks/README.md), and compression, zip archives, hashes, checksums, streams, random numbers and the log on [the page of bytes](bytes.md), files, paths, the environment, the command line and other programs on [the page of the system](system.md),
and cryptography and TLS on [a page](crypto.md) too, each of the three with two programs of its own. The network and the client of HTTP have [one](network.md) as well, and so has [a database](database.md).

## Why these

- **They are what stands between a program and everybody else**: a request, a file, a log, a line of an invoice come as
  text and leave as text. A service that answers in a millisecond often spends most of it here.
- **Each is the call people know**: that of Go's library, or of the crate nearly every program of Rust takes for it, written as its
  documentation shows it, with nothing tuned.
- **Each runs alone**, in a process of its own, so that a slow one cannot hide behind the others. The two programs ask the other
  question: what is left of a difference where each call has the share of the work it has in a program.
- They are in [`measure.py`](../measure.py), `std/json` and the others, with their inputs.

**What had been seen before.** Most of these trials are older than the module's turn, and were run once or twice between 21
November and 23 December 2026, some with Zig; what they told is in [the library](../../benchmarks/library.md). So their first inputs are
not new to us. New are the operations marked so below and **all of the second inputs**, which were not run while SG was
mended (choice 4057); they were run once it was done, on 25 December 2026.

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

## encoding

Bytes as text: `Base64`, `Hex` and `Percent` of `std.encoding`; `encoding/base64`, `encoding/hex` and `net/url` in Go;
`base64`, `hex` and `percent-encoding`, the crate `url` is on, in Rust.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `encode` | A file written in Base64 | A picture in a mail or in a document of JSON | 100 MB of bytes that do not repeat, 48 KB at a time | `encode-lines`: each 1 KB in a Base64 of its own, as small files and keys come. What a call costs shows, and each ends in `==`, which a long text does once |
| `decode` | Base64 read back into the file | The other side of the same | The 133 MB of it, 64 KB at a time | `decode-lines`: the lines of 1 KB |
| `hex` | A value written in hex and read back | The name of a file by its SHA-256, a key in a configuration | Values of 32 bytes | Values of 1 MB: the digits alone, with no call to pay for |
| `tokens` | A token written in the Base64 of URLs, with no padding, and read back | A session or a reset sent in an address or a header, on every request | Tokens of 16 to 48 bytes | Of 768 to 1,280 bytes, as a JWT with its claims is |
| `percent` **new** | A value percent-encoded and read back as text | Every search, name and return address put into a link | Eight values of a form in turn, five with a space or a sign to encode and three with none | Eight in Japanese, Chinese, Korean, Russian, Greek and Turkish, of which every byte becomes three |

The bytes come from [`inputs/bytes.sg`](../inputs/bytes.sg), of the seed 1 and for the lines of the seed 2; the values of `hex` and `tokens`
are made by each program, the same in all. What is written into a file must be what Python's `base64` makes.

**Whom it favours, and what to know.**

- **All but `percent` write into buffers they keep** from one call to the next, in each language by the calls it has for that
  (`encodeInto`, `Encode`, `encode_slice`), so that what is measured is the encoding and not the memory for it.
- **`percent` makes a new text each time**, since Go has no call that writes into one of the program's. Where a value has nothing to encode, Go
  gives it back as it is, and Rust borrows it when it is read back; SG makes a new one in both.
- **`percent` favours Go a little**: SG and Rust look whether what was read back is UTF-8, which Go leaves to the program.
- **The signs in `percent` are those all three encode.** Go's `PathEscape` leaves `$ & + = : @` as they are and its `QueryEscape` writes a space
  as `+`, so none of the six is there and `PathEscape` is what is called.
- **Go passes over ends of lines in Base64**, and SG and Rust refuse them. No text here has one inside.

**Left out:** Base32 and the Base64 of mail with a line every 76 characters, which few programs write themselves, and readers of
Base64 in the wide instructions of one processor (`base64-simd`).

## url

Addresses: `Url` of `std.http`, `net/url` in Go, the crate `url` in Rust, on which `reqwest` stands.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `parse` | An address read, and its host, port, path, query and fragment asked for | Every request a client sends and every link a crawler, a proxy or a log has | A million of 80 bytes: names and IPv4 addresses, ports, some letters written `%C5%9F` | 100,000 of 1 to 2 KB, nearly all of it a query of what is to be followed, as links in mails have, and a host in four an IPv6 address: how the time grows with the length |
| `resolve` | A link put on the address of its page | Following a link or a redirect | Eight links of a page two folders deep in turn, one of them a whole address | Eight links of a page six folders deep: `../../../..`, more `..` than there are folders, `./` inside the path, two whole addresses |
| `build` | An address made from a name and two values, each encoded for its place | Calling another service | Eight names and eight states, most of them ASCII | The names of documents and addresses to come back to, of 60 to 90 bytes, a few of whose bytes need an escape: how the time grows with the length of a value |

The addresses come from [`inputs/url.sg`](../inputs/url.sg), of the seed 1 and, `long`, of the seed 2. They are written as each of the three
writes them again, so that none has more to change than the others.

**Whom it favours, and what to know.**

- **`build` favours Go**, which puts texts together, as its people do, and never looks whether the whole is an address. SG
  checks each piece of the template as it writes it ([4372](../../design/decisions/2026-12-25.md#an-address-checked-as-it-is-made)), and Rust builds
  the address from its parts.
- **Each reads an address by rules of its own.** Rust follows the browsers, which mend what is wrong; SG follows RFC 3986 and refuses it; Go
  is the most lenient. The inputs have nothing that is read in two ways.
- **An IPv6 host has its brackets in Rust** and none in SG and Go; the program in Rust takes them off before it counts.
- **`resolve` reads the link first in SG and Go**, and Rust's `join` does both at once. What is measured is the way from the text of the
  link to the whole address.

**Left out:** a value asked for by its name in a query, which `std.http` does for a request and is measured with it, and
names of hosts past ASCII (IDNA), which SG and Go refuse or leave as they are.

## uuid

Names of 128 bits: `Uuid` of `std.uuid`, `uuid` of Go's library, the crate `uuid` of Rust.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `v4` | An id of random bits | The id of a request, of an upload | One after another | Into a list, 1,000 at a time, as the rows of one insert are made |
| `v7` | An id that begins with the time | The key of a row, in the order rows are made | One after another | The same lists |
| `write` | An id written as text | Every answer, log and address that names a row | Into a text of 36 characters, made empty for each | 1,000 with commas into one text, as a query with `IN (...)` or a list in an answer has them |
| `read` | An id read from its text | Every request that names one | 1,024 good texts in turn, small letters | Half of them wrong in their last character alone, in small letters and in capitals by turns: what a refusal costs that shows only at the end |
| `sort` | Ids put in order | Rows brought together from several places | 5,000,000 of version 4: no order at all | 10,000,000 that name one of 1,000 owners, as a column of the rows of an order or a message does: each many times over |

The ids of `write`, `read` and `sort` are made by each program, the same in all. Those of `v4` and `v7` differ from run to run, so
each program says whether they name their version, whether their bits look random and whether their time is right.

**The builds.** Rust is built once more with the feature `fast-rng`, which its page names for a program that makes many (choice
4044), each also [tuned](../../benchmarks/method.md). All of them count.

**Whom it favours, and what to know.**

- **Where the random bytes come from is most of `v4` and `v7`.** SG and the plain build of Rust ask the system for each id. Go
  has a generator of its own between the system and the program, and so has `fast-rng`. All four are safe for a key, and the way each library
  gives them is what its people get.
- **Go and Rust make each id of version 7 greater than the last one**, for which they take a lock all threads share. SG promises
  the order of the clock alone, which favours it.
- **`read` in Rust works out what was wrong** with a text it refuses, and says where; SG says where, and Go only that it was wrong.
- **`write` leaves the choice of small letters or capitals to nobody**: all three write small ones.

**Left out:** versions 1, 3, 5 and 6, which SG reads and does not make, and the other forms Go and Rust read (in braces, with
no hyphens), which SG refuses.

## decimal

Numbers that hold money: the type `decimal` of SG, `shopspring/decimal`, which nearly every program in Go that has money takes, and the
crate `rust_decimal`. SG and Rust keep one in 16 bytes, 96 bits of them its digits; Go's has as many digits as it needs, on `math/big`.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `parse` | An amount read from a line and added up | A file of a bank, a column of a CSV, a field of a request | 10,000,000 amounts up to a million, half of them with two digits after the point | 5,000,000 with twelve to eighteen digits after the point, half of them below zero, as a ledger of a currency with eighteen has them |
| `add` | A price added to a sum | The sum of an account, of a report | 1,024 prices in turn, up to 10,000.00 | The same digits with none, two and three of them after the point in turn, as in yens, liras and dinars, one in four below zero: money given back. Neither the places nor the signs of two are most often the same |
| `invoice` | A price times a quantity, its tax rounded half to even, both added up | What a shop does for every line it sells | The same prices, the tax to two digits | Those of `add`, the tax to three digits |
| `divide` | A price divided by 1 to 100 and rounded | A price a piece, a share of a sum, an average | The same prices, to four digits | The long ones, to eight |
| `write` | A price written as text | Every amount in a page, a file or an answer | The same prices, two digits after the point | The long ones, all eighteen |

The amounts come from [`inputs/decimal.sg`](../inputs/decimal.sg), of the seed 1 and, `long`, of the seed 2; the prices are made by each program,
the same in all. A number of 64 bits holds nineteen digits, and all three have a quicker way for what fits in one. Of the long prices nearly
none does, and of the long amounts one in six; their sums grow to 29 digits, not far from the most that 96 bits hold.

**Whom it favours, and what to know.**

- **Numbers of a fixed size favour SG and Rust**: Go makes a new `big.Int` for every result. In exchange Go's never run out of digits, where
  SG and Rust stop the program at a sum that is too large. Go's own library has no type for money, and this one is what people use.
- **`divide` favours Go a little**: it stops at sixteen digits after the point, which is what the package does unless it is told
  otherwise, and SG and Rust go on to 28. All three round what they have to the same digits.
- **`parse` favours SG and Rust a little**, which read each line into a text they keep; a text of Go's is a new one each time.
- **`write` favours SG and Rust**, which write into a text they keep. `shopspring/decimal` has no call for that.

**Left out:** amounts kept as whole cents in a `long`, which is the arithmetic of the machine and the same in all three, and
square roots and powers, which SG's `decimal` does not have.

## time

Moments, the clocks and the time zones: `DateTime`, `DateTimeOffset` and `Instant` of SG, the package `time` of Go, and in Rust `chrono`,
`Instant` and `SystemTime` of the standard library and, for the dates of HTTP, `httpdate`, which `hyper` uses.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `format` | A moment written in ISO 8601 | The time of every line of a log, every field of JSON that holds one | Moments of 1900 to 2200, three in four with milliseconds, microseconds or nanoseconds | Whole seconds alone, as a time out of a database often is |
| `parse` | A moment read, with its offset, and taken to UTC | The other side of the same | 100 MB with offsets and with none to nine digits of a second | 100 MB as the lines of a log begin: in order, in UTC, with milliseconds |
| `local` | A moment seen in the time zone of the system | What a person is shown | 1900 to 2200 in Istanbul, whose rules changed often and which has had one offset since 2016 | 2020 to 2030 in New York, whose clocks change twice a year |
| `clock` | The clock read | How long something took, when something is due | The monotonic clock | That of the calendar, for the time of a line or a row |
| `http-date` **new** | A date written as HTTP writes it, and read back | `Date` and `Last-Modified` in every answer, `If-Modified-Since` in many requests | 1,024 moments of 2000 to 2030 in turn, each written and read | 1,024 texts others may send, each read and written again: one in four no date (`0`, `-1`, ISO 8601, an offset in place of `GMT`), one in eight of the two older forms RFC 9110 has a reader take |

The moments of `parse` come from [`inputs/time.sg`](../inputs/time.sg), of the seed 1 and, `log`, of the seed 2; the others are made by each
program, the same in all. A case can name a time zone of its own (choice 4308); the others run in `Europe/Istanbul`.

**Whom it favours, and what to know.**

- **`format`: Go writes no zero at the end of a fraction** (`RFC3339Nano`), where SG and Rust write three, six or nine digits. No fraction here
  ends in one, so Go writes the same text by the quick way it has for that form (choice 4309). SG and Go write into a text they keep, and
  Rust makes a new one: `to_rfc3339_opts` is what `chrono` offers for this form, and much quicker than its formats of `%` letters.
- **`parse` favours SG and Rust a little**, which read each line into a text they keep. Go also asks at each offset whether it is that of
  the time zone of the system, and SG and Rust do not.
- **`local`**: Go and Rust read the file of the zone and keep it. SG asks the C library.
- **`clock`**: Go is asked for `time.Since`, which reads the monotonic clock alone, and Rust for its `Instant`. For the clock of the calendar
  Go has `time.Now` only, which reads both, and that favours SG and Rust.
- **`http-date` favours Go a little**, which does not look whether the day of the week is that of the date; SG and Rust do. Go tries one form
  after another, as the `ParseTime` of `net/http` does. Its few lines stand in the program, since the whole of `net/http` would weigh on the
  memory of every other row.

**Left out:** a time zone named by the program and not by the system, which SG does not have, and forms a program makes up for
itself, `strftime`'s and Go's layouts, which SG does not have either.

## date

Days and times of day with no zone, also part of `std/time`: `Date` and `TimeOfDay` in SG, `NaiveDate` and `NaiveTime` of `chrono`. Go has no
type for them: a day is a `time.Time` at midnight of UTC, as its people write it.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `parse` | A day read, `2026-12-22` | A field of a form, a column of a file | 1,024 days of 1900 to 2200 in turn, none past the 28th | Days of 2024 to 2028, as nearly all days in a program are near today, with the ends of the months and a leap day among them |
| `write` | A day written | The same | The same days | The same as above |
| `days` | A day moved by up to 60 days, the days between two, the day of the week | When something is due, how long it has been | The same days | The same as above |
| `months` | A day moved by up to two years of months | A subscription, an instalment | The same days | The same years, days up to the 28th |
| `times` | A time of day read and moved on | Opening hours, a timetable | With milliseconds, `09:41:30.250` | Whole seconds, `09:41:30` |

**Whom it favours, and what to know.**

- **A day in Go is a moment of 24 bytes** with a zone, and in SG and Rust a day of 4. That favours SG and Rust, and is what Go has.
- **`months` has no day past the 28th**, since the languages do not agree on what a month after the 31st of January is: Go goes on into March,
  SG and `chrono` stop at the end of February.
- **`parse` in Rust also takes spaces** around the parts of a day, which SG and Go refuse, and works for it.

## Two programs

A call that is five times slower costs a program nothing where the program hardly makes it, and one that is a tenth slower costs it a tenth where it
does little else. `import` and `requests` have the eight modules at once, each as often as such a program calls it (choices 4310,
4311). Both are new, and nothing of either had been measured when its cases were settled but how long SG takes, which the number of requests was chosen by.

| Program | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `import` **new** | Reads a file of orders, holds each to its rules, adds up what it takes by day and currency, counts sites and customers, and writes a summary in JSON | What a program does at night with what another gave: a report, a migration, a step before the database. A line that is wrong is counted and must not stop it. **The memory is worth a look**: a file of any size should take that of one line and of the sums | 1 GB, 2.4 million orders of 420 bytes, a line in a hundred wrong | 1 GB with notes of 30 to 120 words, one in four an escape, and three lines in ten wrong: what a refusal costs, and what is read for nothing |
| `requests` **new** | Answers orders in memory, on one thread: the token, the address, the body, the sums, the answer | What a service does between the bytes that come in and those that go out. The network, which hides it in a load test, is not there | Orders of 300 bytes, answers of 750, none refused | Orders of 20 KB, one in four refused, each for one of eight reasons in turn: ended or wrong tokens, addresses there are none of, bodies cut short, prices with a comma |

**What each asks of the modules**, for an order of `import` and a request of `requests`:

| Module | `import` | `requests` |
|---|---|---|
| `json` | An order of nine members with 1 to 5 items read into its type; one summary written | The claims and the order read, the answer written |
| `regex` | The address of mail held to a pattern | The same |
| `unicode` | The customer's name put into NFC, one in three written as a Mac writes it | The same, one in two |
| `encoding` | | The claims and the signature read out of the Base64 of URLs |
| `url` | The referrer read for its host; one order in four has none | The address read, and its path taken apart |
| `uuid` | The id read, and compared | The shop and the customer read, an id of version 7 made, five written |
| `decimal` | The prices read, multiplied and added, and held to the amount | The same, with a coupon and a tax rounded half to even, and all of them written |
| `time` | The moment read with its offset, and its day in UTC | The clock read, and the time written |

The orders of `import` come from [`inputs/orders.sg`](../inputs/orders.sg), of the seed 1 and, `rough`, of the seed 2; the requests are made by each
program, 64 in turn, the same in all. There are as many requests as SG answers in about 0.4 s, as for `json_typed request`.

**The builds.** Go has `encoding/json` and `encoding/json/v2`, as for `json`; Rust has `serde_json` and the crates of the
modules above, with ICU4X for NFC, each also [tuned](../../benchmarks/method.md). All of them count.

**Whom it favours, and what to know.**

- **Each reads an order into texts of its own.** SG and Rust could lend them from the line, as `json_typed part` does, and most programs do not begin so.
  The types read themselves where the library or the crate offers it: an id and a moment in all three, an amount in Go and Rust, an address in Rust alone.
- **Amounts are texts in JSON** (`"12.50"`), as services that handle money write them, since a number may become a `double` on its
  way, and all three read them so. `rust_decimal` writes itself so too. SG writes a `decimal` as a number, and Go would write one without its last zero, so
  the programs in SG and Go make a text of two places for each amount written, which Rust does not in `requests`, and that favours Rust a little.
- **What is wrong is wrong for all three.** Go's `net/url` takes nearly any text as an address and its JSON leaves a missing member empty, so the program in Go asks
  for the scheme and the host, as SG's and Rust's do for what their types let through. No input has a line that one language would take and another refuse.
- **`requests` does not hold the token's signature to its key.** That is a hash, and hashes are measured in a module of their own. It is
  read and its length looked at, which no service could leave it at.
- **The answer holds the time in whole seconds** and an id of random bits, which differ from run to run. They stand at its beginning, and the sum the
  programs print looks at the last 200 bytes.

**Left out:** the same on many threads and over a network, which is what `tasks` and the servers are for, and a database behind it.

## Running

```sh
python3 trials/measure.py std/json std/json_typed std/regex std/unicode std/encoding std/url std/uuid std/decimal std/time std/date std/import std/requests public/json-serde public/regex-redux            # checked, then measured
python3 trials/measure.py std/json std/json_typed std/regex std/unicode std/encoding std/url std/uuid std/decimal std/time std/date std/import std/requests public/json-serde public/regex-redux --closing  # the second inputs
python3 trials/measure.py std/json std/json_typed std/regex std/unicode std/encoding std/url std/uuid std/decimal std/time std/date std/import std/requests public/json-serde public/regex-redux --check    # only that every build says the same
```

## Changed since

- **`json`** printed the sum of its numbers with a fraction, added in the order they came, until 24 December 2026. It prints the sum
  of their bits since then, for Go's sake (above). The work is that of an addition for each number, as before.
- **`regex`** took its patterns for `split` and `hostile` from its own text until 24 December 2026, and takes them from the command line since
  then, and `fields`, `check` and `compile` are told which of two inputs they have. The first inputs are the same as before.
- **`encoding`** made the bytes of `hex` and `tokens` one at a time in SG and eight at a time in Rust until 24 December 2026; all three make
  them eight at a time since then. The bytes are the same. `hex` is told the size of its values and `tokens` the least and the most of theirs.
- **`uuid read`** ended at the first text that was no id until 24 December 2026, and counts them since then; the first input has none.
  `uuid`, `url resolve` and `url build` are told which of two inputs they have, and the first ones are the same as before.
- **`uuid read`** has another second input since 25 December 2026
  ([4342](../../design/decisions/2026-12-25.md#eight-hex-digits-at-once)). The one planned, in capitals with one in four no id of four
  kinds, was run by mistake while the reading of an id was being made quicker, so it was no longer one that nobody had seen. It stays among the
  checks. The new one was chosen, and not run at its size, after that work was done.
- **`url build`** has another second input since 25 December 2026
  ([4374](../../design/decisions/2026-12-25.md#an-address-checked-as-it-is-made)). The one planned, names and states in letters past ASCII, was
  run once by mistake, in all three languages, as the making of an address began to be made quicker. It stays among the checks. The new one was
  chosen, and not run at its size, after most of that work was done.
- **`decimal add` and `decimal invoice`** have other second inputs since 25 December 2026
  ([4384](../../design/decisions/2026-12-25.md#the-long-way-of-a-sum)). The ones planned, prices of sixteen digits more, half of them below zero, were
  run by mistake, in SG alone, as the sum of two was made quicker, and one of three ways to do it was put aside by what they said. They stay among
  the checks. The new ones were chosen, and not run at their size, after that work was done, and they ask mostly for what it did not make quicker.
- **`uuid sort`** has another second input since 25 December 2026
  ([4379](../../design/decisions/2026-12-25.md#a-sort-with-no-room-beside-the-list)). The one planned, 10,000,000 ids of version 7 nearly in
  order, was run by mistake with 5,000,000 of them, in all three languages, as the sort began to be made quicker. It stays among the checks. The
  new one was chosen, and not run at its size, before the sort was merged; that a sort of few different values got quicker was known by then
  from a program of our own.
- **`time format` and `time local`** had fractions of a second that end in a zero until 24 December 2026, one in ten. The last digit of
  those is 1 since then, for Go's sake (above). `decimal`, `time` and `date` are told which of two inputs they have, and the other first
  inputs are the same as before.
- **`import` and `requests`** read their amounts in SG through a small type of the program until 24 December 2026, since JSON refused a text
  where a `decimal` is read. They read them as a `decimal` since then ([4312](../../design/decisions/2026-12-24.md#an-amount-written-as-a-text)).
  The languages had not been measured against one another on them.
