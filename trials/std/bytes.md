# std: bytes

The modules of `std` that take bytes and make other bytes of them, whatever they mean, each alone, in SG, Go and Rust:
`compression` and its `zip` (choice 4316), `hash` and `checksum` (choice 4317), `streams`, which hand bytes on, and `random`, which makes
them (choice 4318). With them stands `log`, whose lines leave a program from all of its tasks at once (choice 4319). [Two programs](#two-programs) then have
many of them at once (choice 4320). The modules of text and data have [a page of their own](README.md), and so have [those of the system](system.md), and how anything here is
measured is in [How it is measured](../../benchmarks/method.md). The numbers are in [Bytes against Go and Rust](../../benchmarks/bytes.md).

## Why these

- **Nearly every answer of a web server leaves compressed**, and so do logs that are kept, packages, backups and pictures. The
  work is large and is done for every byte, so a library that is slow at it shows on the bill of the machine.
- **An archive is what people send**: a document of Word, a sheet of Excel and an e-book are zip archives, and so is what a form for files gets.
- **A hash stands behind nearly everything a service trusts**: a file is the one that was sent, a request comes from who says so, a token was
  not changed. A checksum is in every gzip, every zip and every PNG, and picks the shard a key belongs to.
- **What reads and what writes meet in a contract**: a file, a connection, an archive and a hash are the same to the one who copies, and each piece that
  goes through costs a call that is not known when the program is compiled.
- **Random numbers are drawn where nobody looks**: a token of a session, a code sent by text message, the wait before a request is tried again, a test, a simulation.
- **A log is written by every request and read by hardly anybody**, so what a line costs is paid all day for the one hour somebody looks.
- **Each is the call people know**: that of Go's library, or of the crate nearly every program of Rust takes for it, written as its
  documentation shows it, with nothing tuned.
- They are in [`measure.py`](../measure.py), `std/compression`, `std/zip`, `std/hash`, `std/checksum`, `std/streams`, `std/random`, `std/log`, `std/backup`
  and `std/upload`, with their inputs.

**What had been seen before.** Twenty-four of the thirty-four cases were run between 21 November and 6 December 2026, in SG and Rust; what they told is in
[the library](../../benchmarks/library.md). So their first inputs are not new to us. New are the operations marked so below and **all
of the second inputs**, which were not run while SG was mended (choice 4057), but for two that [the page of the numbers](../../benchmarks/bytes.md#what-was-mended) names; they were run once it was done, on 26 and 27 December 2026.

## compression

`Gzip` and `Zlib` of `std.compression`; `compress/gzip` and `compress/zlib` in Go; `flate2` in Rust.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `compress` | A file compressed in gzip into another, 64 KB at a time, at level 6 | What `gzip` does when nothing is said, and what a server does with a file it will send often | 100 MB of a log | The 211 MB of Silesia: novels, a dictionary, programs, a database, medical pictures, XML and a catalogue of stars. A compressor may be good at lines that are alike and at nothing else |
| `fast` **new** | The same at level 1 | An answer compressed while somebody waits for it, a log on its way to the disk: there is no time for level 6 | The log | 100 MB of records in JSON, the answers of a service |
| `decompress` | A gzip file opened, 64 KB at a time | Done far more often than compressing: once by the one who sends, by everybody who gets it | The log | Silesia: long matches in one file, hardly any in another |
| `records` | Each line compressed in zlib and opened again, in memory | Values in a cache, messages in a queue: many small texts, where beginning anew costs more than the bytes do | 99,640 records of about 370 bytes | Answers of 16 KB, 44 records each: beginning anew hardly counts, and matches are looked for in what one call was given |
| `compress`, noise | Bytes that do not compress, compressed | A picture or a film put through gzip by a server that does not look: the most work for nothing | 100 MB of random bytes | 100 MB of zeros, the other end: one match after another, each as long as they come |

The log, the random bytes and the records come from [`inputs/`](../inputs), of the seed 1, but for the answers of 16 KB, of the seed 2. Silesia
is what compressors are held to one another by. Its files are their authors' own, so they are not kept here:
`measure.py` fetches them the first time they are needed, from a commit of [`zlib-ng/corpora`](https://github.com/zlib-ng/corpora) that
does not change, and holds each to its SHA-256. They are 210,806,959 bytes there and not 211,938,580, since the lines of `dickens` and `webster` end without a CR. What is opened was compressed by Python's `gzip`, which is none of the three.

**The builds.** Go has two: its own library, and `klauspost/compress`, which has the same calls and which people take for its speed. Rust has
`flate2` with the backend it comes with, `miniz_oxide`, and once more with `zlib-rs`, the port of zlib-ng to Rust that its page
names for speed, each also [tuned](../../benchmarks/method.md). All of them count.

**Whom it favours, and what to know.**

- **Each finds its own matches**, so what they write is not the same, and is opened by Python and held to the input before anything is timed.
  How many bytes each wrote stands under its table: a level is a promise of effort and not of a size, and one that is quicker and writes more has not won.
- **SG's compressor is its own** ([choice 4393](../../design/decisions/2026-12-26.md#a-compressor-of-sgs-own)), as Go's and `zlib-rs`'s are: at level 6 it writes less than
  `klauspost/compress` and more than `zlib-rs`, and takes a time between theirs.
- **Go's own library compresses by the way of `klauspost/compress`** since Go 1.27, so in `compress` and `fast` its two builds do nearly the same. They open by
  code of their own.
- **`records` keeps the compressor** from one line to the next in all three, by the call each has for it (`reset` of `Compression`, `Reset`, `reset`). What opens a record,
  and the lists both write into, **Go and Rust keep too, which favours them**: SG has no such call for opening, `Zlib.decompress` makes what it needs, and each record is a new list twice.
- **All three write 64 KB at a time.** SG's writer gathers as much by itself, and Rust and Go are given a buffer before the file.

**Left out:** level 9, which is the way of level 6 with a longer search; Brotli and Zstandard, which SG's and Go's libraries do not
have; and gzip on every core at once (`pgzip`), which is for a program that has them to spare.

## zip

`ZipReader` and `ZipWriter` of `std.compression.zip`; `archive/zip` in Go; the crate `zip` in Rust.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `write` | A file cut into parts, each an entry deflated at level 6 | A service that gives many files at once; an export | 100 MB of a log in 10,001 entries of 10,000 bytes | 100 MB of an access log in 4 entries, as logs that were turned over are: what an entry costs is gone, the bytes are left |
| `read` | Every entry opened into memory, its CRC-32 checked | An import, a package unpacked | The same 10,001 entries | 1,000 entries of 100 bytes to 1 MB, half of them stored: texts are deflated, and pictures, which are compressed already, are kept as they are |
| `list` | The name and the size of each entry | What is inside, before anything is opened | 100,000 names of 23 bytes in 100 folders | 100,000 names of 112 bytes, deep in folders and past ASCII, as people name them |
| `open` **new** | An archive in memory opened, one entry looked up by its name and read | What a service does with a document it was sent: the text of a `.docx`, the sheet of an `.xlsx` | A document of 20 entries, its text 40 KB | A workbook of ten entries whose sheet, 6,000 rows of ten cells and 2.4 MB, is read: nearly all of the work is the opening of one entry |
| `copy` **new** | One large entry written into a file, a piece at a time | A film or a dump taken out of an archive. **The memory is worth a look**: it should be that of a piece, and not of the entry | 100 MB of a log, deflated | 100 MB that do not compress, stored: the CRC-32 and the copying are left |

The archives that are read are made by Python's `zipfile`, which is none of the three, the document, the package and the workbook of words and numbers drawn from a seed. What `write` writes is opened by
Python and each entry held to its part of the input, and what `copy` writes must be the entry Python reads. `open` is done as often as takes SG about 0.4 s on
the day it was written; the work is the same for all three, and is never changed for a result.

**The builds.** Go has two, as above: `klauspost/compress` has an `archive/zip` of its own, with the same calls. Rust has the crate with the features
it comes with, which deflate with `zlib-rs`, also [tuned](../../benchmarks/method.md).

**Whom it favours, and what to know.**

- **SG holds every name against the others when it opens an archive** (choice 1503), and refuses one that leads out of the folder or stands there twice. Go and Rust open such an
  archive. A name that is there twice is how a harmless file is shown to the one who checks and another given to the one who opens it. It costs SG time in `list` and in the second
  input of `open`, on purpose.
- **Rust makes a table of the names** when it opens an archive, and looks one up there. SG and Go have a list, and the programs look through it.
- **`open` favours Go and Rust a little**: they read the archive where it lies, and SG's reader is given a copy of its own.
- **`write` in Go keeps its compressors** and begins them again, as its library does by itself for level 5, the one it takes when nothing is said. Level 6 has to be
  asked for, and is what the other two take.

**Left out:** encrypted archives, which SG and Go do not open; archives past 4 GB, which are the same work with longer fields; and other methods than Deflate.

## hash

`Sha256`, `Sha384`, `Sha512` and `Hmac` of `std.hash`; `crypto/sha256`, `crypto/sha512` and `crypto/hmac` in Go; the crates `sha2` and `hmac` in
Rust.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `sha256` | The SHA-256 of a file, read 64 KB at a time | What `sha256sum` does, and what a store of files, a build and an upload do | 100 MB of a log, each piece that is read given to the hash whole | 100 MB of random bytes given to it 1,000 at a time, which is no whole number of its blocks of 64: what is left of a piece has to be kept and put before the next |
| `sha512` **new** | The same with SHA-512 | The hash of Ed25519 and of the packages of npm; other instructions of the processor and blocks of 128 bytes | The log | SHA-384 of the random bytes, 1,000 at a time: the hash of many certificates, which is SHA-512 cut short |
| `chain` | 32 bytes hashed ten million times, each time the hash of the one before | Short values: a token before it is stored, an id made of a name. Nothing is read, so what one call costs is seen | 32 bytes, one block | 64 bytes, the two hashes a node of a Merkle tree is made of: two blocks, the second of them nothing but what SHA-256 puts at the end |
| `hmac` | Each line signed with HMAC-SHA-256 under one key | A token (JWT), a cookie, a link that was signed | 921,952 lines of about 107 bytes | 24,312 bodies of 4 KB in JSON, what one service tells another and signs (a webhook): the key hardly counts, the bytes do |

**Whom it favours, and what to know.**

- **All three hand the blocks to the processor** where it has instructions for them: for SHA-256 on ARM and x86-64, for SHA-512 on ARM. On x86-64 Go and Rust have
  SHA-512 written out for AVX2, and SG works it out in SG, so a table of SHA-512 made on ARM says nothing of x86-64.
- **`hmac` takes the key in once** in all three and keeps what came of it from one line to the next (`HmacSha256` in SG, `Reset` in Go, a copy of the keyed value in Rust), as a
  program with many texts under one key does.
- **SG wipes what it made of the key before `of` returns, and has the processor take a time that does not depend on the values** while it works (choices 3321, 3363).
  Go and Rust do neither of themselves. It costs SG time in `hmac`, on purpose.

**Left out:** HKDF, which is a few HMACs; SHA-1 and MD5, which are broken, and SHA-3 and BLAKE3, none of which SG's library has; the comparison
of two tags in a time that tells nothing, which alone takes too little time to tell; and a file on every core, which is [`hashsum`](../README.md).

## checksum

`Crc32` and `Adler32` of `std.hash`; `hash/crc32` and `hash/adler32` in Go; the crates `crc32fast` and `adler2` in Rust.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `crc32` | The CRC-32 of a file, read 64 KB at a time | In every gzip, zip and PNG, and before each record of many logs of databases | 100 MB of a log, each piece that is read given to the checksum whole | 100 MB of random bytes given to it 1,000 at a time, as records come: the quickest ways begin only where a piece is large |
| `adler32` | The Adler-32 of it, the same way | In every zlib text: PNG, and the answers of HTTP some servers call `deflate` | The log | 100 MB of the byte 255, from which its two sums grow as fast as they can: whoever takes the remainder too seldom is wrong here |
| `lines` | The CRC-32 of each line | A checksum of short values, one call each | 921,952 lines of about 107 bytes | 10,000,000 keys of 4 to 16 bytes, as a cache or a queue has them when it picks the shard of each: hardly any bytes, so the call is what counts |

**The builds.** Rust has two: `adler2`, which `miniz_oxide` takes when it is given no features, and once more `simd-adler32`, which `flate2` brings along when nothing is said, so that
nearly every program of Rust that compresses has it. It takes many bytes at a time. Their CRC-32 is the same. Both are also
[tuned](../../benchmarks/method.md), and all of them count.

**Whom it favours, and what to know.**

- **For CRC-32 all three have the processor's instructions**: a carry-less product, and on ARM the instruction for CRC-32 itself.
- **For Adler-32 no processor has one.** Go's library and `adler2` have no code for one processor or another. SG and `simd-adler32` add up many bytes at a time in the wide registers (AVX2, NEON), SG since 26 December 2026 (choice 4387), and in eight lanes before.
- **`lines` reads the file as text in SG**, which checks that each line is UTF-8. Go and Rust read bytes. The same is so in `hmac` above. It is part of what SG's
  `readLine` promises, and costs it a little time in both.

**Left out:** CRC-32C and the CRCs of 64 bits, which SG does not have; and the hashes of maps, which are inside the maps of [the core](../core/README.md).

The inputs of both are made here: the random bytes by [`inputs/bytes.sg`](../inputs/bytes.sg) and the bodies by [`inputs/json.sg`](../inputs/json.sg), of the seed 2, the keys and the bytes of 255 by
`measure.py`. What the programs print is held to one another there, and to Python's `hashlib`, `hmac` and `zlib` in the tests of the compiler.

## streams

`IReader`, `IWriter`, `IAsyncReader` and `IAsyncWriter` of `std.streams`; `io.Reader` and `io.Writer` in Go; `dyn Read` and `dyn Write` in Rust, and
`dyn AsyncRead` and `dyn AsyncWrite` of `tokio`.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `copy` | A file copied into another by a loop that knows only the contracts, 64 KB at a time | What a server does with a file it sends and one it is sent | 100 MB of a log | 100 MB of random bytes, 1 MB at a time: a piece larger than what a file keeps before it, which should go past it and not through it |
| `copy`, small pieces | The same, 16 bytes at a time | Whoever reads a format reads a few bytes, looks, and reads on: a call for each | The log | The random bytes, one at a time: nothing but the call is left |
| `wrap` | The file read through a reader of the program that holds another one and changes what it reads, 4 KB at a time | A body that is counted, held to a size, opened from gzip or put through a hash as it is read | The log, one reader around the file | The random bytes, four readers in one another, as a service has them: each hands every piece on to the next |
| `memory` | A reader of the program over bytes in memory, read into a writer of the program that adds them up, 64 bytes at a time | The contract alone, with nothing of the system between the calls | The log | The random bytes, 7 at a time, which is no whole number of anything the processor takes at once |
| `async` **new** | The same through the contracts that are awaited, though none of the calls has anything to wait for, 4 KB at a time | What is read from a connection is mostly there already: an `await` that does not wait should cost next to nothing | The log | The random bytes, 64 at a time: an `await` for each 64 bytes and one more to hand them on |

**Whom it favours, and what to know.**

- **Every call goes through the contract**, as it does in a program that takes any reader. A copy between two files that are known to be files has quicker ways, down to
  one call of the system for all of it, and `io.Copy` in Go and `io::copy` in Rust look for them; they are not what is asked here.
- **SG's files keep 64 KB before them by themselves.** Go's and Rust's have nothing, and people put a buffer there, which is 4 KB in Go and 8 KB in Rust when nothing is
  said. Here they are given 64 KB, so that all three ask the system as often.
- **Go has one kind of function**, which may always wait, so its `async` is its `memory`: that is what the same work costs there. Rust has two kinds and the library has no
  contract for the second, so `tokio`'s is taken, with the runtime `#[tokio::main]` makes. Neither SG nor Rust starts another task.
- **`wrap` with four readers finds small letters in the first alone.** The other three look at each byte all the same, since none of them knows what is inside it.

**Left out:** the standard streams, which are files here; a `TcpStream`, which is a stream too and stands with the network; reading a file by lines, which is in
[the trial of `wc`](../README.md); and a file sent without a copy (`sendfile`), which is in [the file servers](../server).

## random

`Random` and `SecureRandom` of `std.random`; `math/rand/v2` and `crypto/rand` in Go; the crates `rand` and `rand_xoshiro` in Rust.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `numbers` | Numbers of 64 bits from a seed | A generator, and nothing around it | 100,000,000 | `mixed`: 50,000,000 rounds of a die, a chance of one in four and a coin, from a generator the system seeded, as a game and a simulation draw them |
| `range` | Numbers in a range, counted in a histogram | The call most programs make: a place in a list, a wait before trying again | 100,000,000 from 0 up to 1,000 | 100,000,000 `long`s from 0 up to one more than 2^62: a range that is no power of two makes a careful generator draw again, and just past one it does so most often |
| `fill` | A buffer filled | Bytes for a test, noise for a picture | 100 MB, 64 KB at a time | 100 MB, 16 bytes at a time: the call and the last few bytes count |
| `doubles` **new** | Numbers from 0 up to 1, added up | What every simulation begins with | 100,000,000 | `pi`: 50,000,000 points in a square, and how many lie in the circle, the example of the method of Monte Carlo |
| `shuffle` **new** | A list put in another order | A draw, a playlist, the rows a model learns from | 10,000,000 numbers once: 40 MB, so the memory is what is waited for | A deck of 52 cards 1,000,000 times: all of it is close at hand, and the drawing counts |
| `tokens` | A token of 32 random bytes, in hexadecimal | The id of a session, a link to set a new password, a key of an API | 1,000,000 | 1,000,000 of 16 bytes, the size of a trace id |
| `codes` **new** | A code nobody can guess, of six digits | What is sent by text message to the one who signs in | 1,000,000 | 1,000,000 of twelve digits, the number of a gift card: past what an `int` holds |

The generators are not the same, so the numbers are not either, and nothing printed depends on them. Each program looks whether what it drew is as even as chance has it: the bits, each bar
of a histogram, a mean, how many numbers kept their place, each within six standard deviations.

**The builds.** Rust has two: what is secret comes from the system each time (`SysRng`), as in SG and Go, and once more from `rand::rng()`, which people write more often: a ChaCha kept in
the thread, which the system seeds, and seeds anew every 64 KB. `tokens` and `codes` differ, the rest is the same. Both are also [tuned](../../benchmarks/method.md), and all of them count.

**Whom it favours, and what to know.**

- **SG and Rust have the same generator here**, xoshiro256\*\* from the same seed, by the crate `rand_xoshiro`. Go's library has two: PCG, which is taken here, and
  ChaCha8, which cannot be guessed from what it gave and is the only one that fills a buffer, so `fill` in Go is a harder thing to do. Where no seed is asked for, `mixed` takes the functions of Go's
  package itself, as people do, and those are a ChaCha8 kept in each thread.
- **SG asks the system for every token and every code** (choice 1676). A generator kept in the program is quicker, and has to see that the program was copied by `fork` and to keep its key
  out of a dump of the memory. It costs SG time in `tokens` and `codes`, on purpose.
- **SG and Go draw a number of a range with every one as likely as the others**, however often that takes another draw. `rand` draws at most twice, and says that one
  number in 2^64 of a range of 64 bits, and one in 2^96 of 32, may come out otherwise for it. No program will see it, and it spares Rust the loop.
- **Rust takes several places out of one number when it shuffles**, as long as they are small, which `shuffle` with a deck shows. SG draws one number for each place, and the order a seed gives is part of what it
  promises (choice 4315).
- **Go's `crypto/rand.Int` counts in numbers of any size**, and makes one for each code. It is the call its library has for this.
- **`tokens` favours Rust**, which writes each token over the one before. SG and Go give a new text each time, since somebody is going to keep it.

**Left out:** picking from weighted choices and drawing from other distributions, which SG's library does not have; numbers with a seed on many threads; and ids, which are in
[`uuid`](README.md#uuid).

## log

`Log` and `Logger` of `std`; `log/slog` in Go; the crates `log`, `env_logger` and `tracing` in Rust.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `lines` | Lines of text, each with its time, its level and two numbers | What a program says of itself as it runs, one line for each request | 1,000,000 of `request 12 took 84 ms` | 1,000,000 that name a browser: 190 bytes somebody else wrote, with quotes, a tab and letters past ASCII, so the text counts and not the line |
| `off` | Lines of a level that is off | Every program is full of them, and they should cost nothing | 100,000,000 while the log writes from the level Info | 100,000,000 of a category that is off in a log that writes everything else, and what they would say, an order written out, takes long to make: it must not be made |
| `tasks` | Lines from several tasks at once | A server: every task writes into the same log, and no line may lie inside another | 1,000,000 from 4 tasks | 1,000,000 from 64, more than there are cores |
| `fields` **new** | Lines of JSON with ten fields: five texts, three whole numbers, a fraction and a `bool` | What a collector takes in (Loki, Elasticsearch, CloudWatch), and the first line of the table people of Go hold loggers to one another by, that of [`zap`](https://github.com/uber-go/zap#performance) | 500,000 of a request that was served, texts of 1 to 18 bytes | 250,000 with a path and a browser of about 200 bytes each, which has to be escaped |
| `context` **new** | Lines of JSON of a logger that was given its fields once | A request that has an id and a user, or a service that has a name, on each of its lines; the second line of `zap`'s table | 500,000 of a logger with ten fields, each with two of its own | 1,000,000 of a logger with two fields that say `served`: what the least line of JSON costs |

The lines go to the standard error, which leads into a file while they are timed. Each library writes them its own way, so `measure.py` reads each way, and holds what the
lines say to be the same: the message of a line of text, the fields of a line of JSON. How many bytes each wrote stands under its table.

**The builds.** What counts most is not how a line is made but how often the system is asked to write. Go's `slog`, `env_logger` and `tracing-subscriber` ask once for each
line; that is what people get who say nothing else, and it is the first build of each. SG gathers the lines of all threads and writes many at once (choice 3978), so to hold it to those alone would
flatter it. The second builds do as SG does: `zap` with its `BufferedWriteSyncer` in Go, and in Rust `tracing` with the thread of `tracing-appender`, which is given a buffer to write into. `env_logger` has
no JSON, so the lines of JSON are `tracing`'s in both builds of Rust. Both of Rust's are also [tuned](../../benchmarks/method.md), and all of them count.

**Whom it favours, and what to know.**

- **They do not promise the same when a program dies.** SG has what was logged written before a panic says why, at `exit`, and at a signal that ends the program. `zap` loses what is in its buffer, up to
  256 KB or 30 seconds of it, unless the program empties it; `tracing-appender` loses what waits when its guard is not dropped, and when nothing is said it leaves lines out once 128,000 wait. Here it is told to leave out none.
- **SG's line of JSON says more**: the message with the values in it, the template, and the values again as fields, so that a person reads it and a collector counts it. Go's and Rust's have a message that is always the same, and the fields. It
  costs SG bytes and time in `fields` and `context`, on purpose (choice 3974).
- **In a line of text SG escapes what could begin a new line or drive a terminal** (choice 1417). `slog` and `zap` put such a text in quotes. `env_logger` writes it as it is, which is less work, and `tracing` escapes only what drives a terminal.
- **Go takes the calls its documentation names for speed**, `LogAttrs` of `slog` and the typed fields of `zap`. The way of its first example, `slog.Info("hello", "count", 3)`, costs it more.
- **Where a value takes long to make**, SG and `tracing` do not look at it unless the line is written. `log` looks at it when the level is on and the category alone is off, so its program asks first (`log_enabled!`). Go always looks, so its
  programs give a value that makes its text when it is asked for it (`LogValuer`, `Stringer`). Each is what the page of the library says to do.
- **Go's log has no categories.** Its program makes a second logger with a level of its own.
- **`slog` and `zap` write the time where the machine is**, the others in UTC.

**Left out:** a log written into a file by the library, which in SG is the same writer; a log sent over the network (`Log.sendTo`), which stands with the network; and what SG does not have: a log that keeps one
line in a hundred (sampling), and files that are turned over by the library.

## Two programs

`backup` has five of the seven modules at once and `upload` all of them, each as often as such a program calls it (choice 4320), so that a table says what is left of a difference where a
call has the share of the work it has in a program. Both are new, and nothing of either had been measured when its cases were settled but how long SG takes for
`upload`, once, which the number of uploads was chosen by.

| Program | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `backup` **new** | Cuts a file into parts, each compressed in gzip into a file of its own, and writes a manifest with the size, the CRC-32 and the SHA-256 of each. Then it opens every part again and holds it to the manifest | What a program does each night with what must not be lost, and what one does that sends a large file to a store, which takes it in parts and wants the sum of each. A backup nobody has opened is none, so it opens it. **The memory is worth a look**: whatever the size of the file and of its parts, it should be that of a piece of 64 KB | 1 GB of orders in JSON in 15 parts of 64 MB | 1 GB that does not compress in 954 parts of 1 MB: what is being kept is mostly pictures and films, and with so many parts it counts what a part costs, a file made and opened, a compressor begun, a line of the log |
| `upload` **new** | Answers uploads in memory, on one thread: the signature of the body, its hash, the archive opened and held to its limits, the text in it read, a link with a token, an answer in JSON in gzip, a line of the log | What a service does that takes documents from people, or from another service that signs what it sends (a webhook), between the bytes that come in and those that go out. The network, which hides it in a load test, is not there | 5,000 documents of 32 to 64 KB, 16 in turn, none refused | 160 of 2 MB, one in four refused, each for one of eight reasons in turn: signed as another body is, cut short, no archive at all, a byte of its text changed, a name that leads out of the folder, more than 1,000 entries, 60 MB of zeros packed into 58 KB, no text in it. What a refusal costs, and bodies whose bytes count and not their number |

**What each asks of the modules**, for a part of `backup` and an upload:

| Module | `backup` | `upload` |
|---|---|---|
| `streams` | Each piece of 64 KB goes to a writer of the program's own, which adds it up and hands it on to the compressor, which hands it on to a file | The archive reads the body as it would read a file |
| `hash` | The SHA-256 of what is written, and of what is opened | The HMAC-SHA-256 of the body, held to the signature in a time that tells nothing, and its SHA-256, the name it is kept under |
| `checksum` | The CRC-32 of both, and the one gzip has inside | The one the archive has of its text, and the one of the answer's gzip |
| `compression` | Gzip at level 6, what people get who say nothing, and opened again | An answer of 1 KB in gzip at level 6 |
| `zip` | | An archive of 20 entries opened, the name and the size of each looked at, one entry read |
| `random` | | 32 bytes nobody can guess, for the link |
| `log` | A line of JSON with four fields | One with six |

The orders are those of [`import`](README.md#two-programs), and the bytes that do not compress come from [`inputs/`](../inputs), of the seed 2. The documents are made by
`measure.py` from a seed, with what Word puts into one: a text of 20 to 60 KB, styles, a theme, a picture. They lie in a folder with the key and the list of the uploads, and are
read before the first is answered. There are as many uploads of the first input as SG answers in about 0.4 s, as for `requests`: 244 MB of bodies. Those of the second
are 320 MB.

**The builds.** Each language is built once as people get it, and once with what they turn on for speed, all of it together, since a program that is written for speed takes all of it. Go has its library with `slog`,
and `klauspost/compress` with `zap` and its buffer. Rust has `flate2` and `zip` as they come with the lines of `tracing-subscriber`, and then `flate2` with `zlib-rs` and the
thread of `tracing-appender`, told to leave out none; in `upload` also tokens of `rand::rng()` and Microsoft's allocator, `mimalloc`, which SG brings by itself. Both of Rust's are also
[tuned](../../benchmarks/method.md). All of them count.

**Whom it favours, and what to know.**

- **What is compressed is each library's own**, so the programs print nothing that depends on it: the sums are those of the plain bytes, and the length of an answer is the one its gzip says it opens to. Before anything is timed,
  Python opens each part `backup` wrote, holds it to its share of the file, and the manifest to the one it makes itself. How many bytes the parts have stands under the table.
- **SG and Go keep the compressor of the answers** from one to the next, by the call each has for it (`reset` of `Compression`, `Reset`). The `GzEncoder` of `flate2` has no such call, so Rust begins a new one each time, which counts for something with an answer
  of 1 KB **and favours SG and Go**. Between the parts of `backup`, which are files, Go keeps its compressor too, and SG and Rust begin a new one. The key of the signature is taken in once in all three.
- **The names in an answer** are lent from the archive in Rust and shared in Go. In SG a struct that lends is not written as JSON by itself, so its program copies them.
- **A name that leads out of the folder** is refused by SG as it opens an archive. Go and Rust let it through and have a call to look at it (`filepath.IsLocal`, `enclosed_name`), which their programs make. The three do not draw the line at the same
  place: `/etc/passwd` is refused by SG and Go, and taken by `enclosed_name` for `etc/passwd`; `C:/x` is refused by SG alone, and by Go on Windows; two entries of one name are refused by SG alone. No input has one of these.
- **No upload is wrong in two ways**, since each program looks at a body in the order its library makes natural, and would give another of the two reasons.
- **All three hold what is opened to its limit.** The sizes an archive says are added up before anything is opened, and the text is opened no further than the size it says it has, by a limit that is given in SG and Rust and by the library itself in Go.
- **Two threads are at work in some builds.** SG and `tracing-appender` write the log from a thread of its own, and Go has its collector. The time of the processor, which stands in the table beside the other, says what that came to.
- **A line of the log tells the hash of a body and never its token**, as a service should have it. The lines are read by `measure.py` and held to say the same in all of them, as for [`log`](#log).

**Left out:** the network, and many uploads at once, which the servers are for; a disk that is asked to have written (`fsync`), which would be the disk's time and not the program's; a backup that keeps only what
changed; and one that is encrypted, which stands in [`crypto`](../README.md).

## Running

```sh
python3 trials/measure.py std/compression std/zip std/hash std/checksum std/streams std/random std/log std/backup std/upload            # checked, then measured
python3 trials/measure.py std/compression std/zip std/hash std/checksum std/streams std/random std/log std/backup std/upload --closing  # the second inputs
python3 trials/measure.py std/compression std/zip std/hash std/checksum std/streams std/random std/log std/backup std/upload --check    # only that every build says the same
```

## Changed since

- **`compression records`** made a new compressor for each line in Rust until 24 December 2026, and keeps one since then, as people write it who have many; SG's program is as it was.
- **`zip write`** is told the size of its parts since 24 December 2026, and the first input has the 10,000 bytes it always had.
- **`zip open`** has another second input since 26 December 2026 ([4390](../../design/decisions/2026-12-26.md#the-end-of-an-archive-looked-for-near-its-end)). The one planned,
  packages of 2,000 files of which one of 1 KB is read, was run and profiled by mistake, in all three languages, before an archive was made quicker to open, and the profile is where the checking of
  names was seen to cost. It stays among the checks. The new one was chosen, and not run at its size, after that work was done, and asks for what it did not make quicker.
- **`hash` and `checksum`** are told how many bytes to give at a time, and `chain` how many it hashes, since 25 December 2026; the first inputs are as they were, 64 KB and 32 bytes.
- **`hash hmac`** took the key in anew for each line in Rust and in SG until 25 December 2026, and takes it in once since then.
- **`streams`** is told how many bytes to take at a time and how many readers to put in one another since 25 December 2026; `small` is `copy` with 16. Its files are read and written with 64 KB before them in Rust since
  then, where they had the 8 KB of `BufReader` and `BufWriter`. The two cases of 2 MB are gone: they took 3 ms.
- **`random`** is told its range, the size of a piece and of a token since 25 December 2026; the first inputs are as they were.
- **`log`** is told what its lines say, which level is off and how many tasks write since 25 December 2026; the first inputs of `lines`, `off` and `tasks` are as they were.
