# Trials

Programs that people write, written in SG, in Go and in Rust, the same algorithm each time and written
plainly, then measured against each other (choices 1418, 4056): Go is the language servers are most often written in, and
Rust the safe language with no collector that is fast. The trials of November 2026 were written in Rust and Zig. Zig is measured no more:
its programs stay beside the dated tables they are of, and are not built (choice 4301), and a trial gets its program in Go
when the turn of its module comes. Each difference found is a numbered choice in
the [choices of each slice](../design/decisions/README.md), fixed and measured again.

**The numbers are in [`benchmarks/`](../benchmarks/README.md)**: the trials in
[Programs against Rust and Zig](../benchmarks/programs.md), [the core](../benchmarks/core.md), [the tasks](../benchmarks/tasks.md), [text and data](../benchmarks/data.md), [bytes](../benchmarks/bytes.md), [files and the system](../benchmarks/system.md), [the network](../benchmarks/network.md) and [a database](../benchmarks/database.md) against Go and Rust, the modules of `std` in
[The library against Rust and Zig](../benchmarks/library.md), and how they are measured, with the rules
that keep it fair, in [How it is measured](../benchmarks/method.md). This folder holds the code.

| Trial | What it is | Slice |
|---|---|---|
| [wc](wc) | The lines, words and bytes of files, read in pieces of 64 KB | 133 |
| [grep](grep) | The lines a regular expression matches, with `-c`, `-i`, `-n` and `-v`; a line is read and searched as bytes, so one that is not UTF-8 is written as it is (choice 1840) | 133, 173 |
| [jq](jq) | The jq people use, held byte for byte to jq 1.8.2, on records, lines and numbers of JSON and on inputs that break things (choices 1804-1822); jq and jaq measured beside it | 166 |
| [kv](kv) | A store of keys and values with a log written before each change, synced each block, each record or never; read back, cut by a crash, damaged, compacted; held to a model in Python and killed in the middle; SG, Go, Rust and Zig (choices 1844-1853, 4523) | 175 |
| [hashsum](hashsum) | The SHA-256 of each file from a pool of workers, written in the order given, byte for byte as GNU's `sha256sum` writes it; small files, large ones, one of 1 GB, a load that is not even, and the scaling with the workers (choices 1854-1860) | 176 |
| [giftool](giftool) | A GIF read, changed and written again: LZW by hand, cropped, flipped, turned, drawn whole (`--unoptimize`) and cut to what changed (`-O1`, `-O2`); `--info` byte for byte as `gifsicle -I`; held to a model in Python and to gifsicle (choices 1874-1881) | 179 |
| [lox](lox) | An interpreter of Lox after clox, the bytecode interpreter of *Crafting Interpreters*: compiler, machine, closures, classes and a collector over a heap of handles, NaN boxing; held byte for byte to clox on the book's 246 tests and 5,000 programs from a seed, and measured against it (choices 1883-1894); SG and clox only | 181 |
| [core](core) | The ordinary operations of `List`, `HashMap`, `HashSet`, `string`, `sort` and `shared`, 36 of them, each alone, and two programs that use them together: a log of 1 GB summed up and CSV into HTML; and a service that lives long, whose memory [`memory.py`](memory.py) looks at from outside, under load and after it; why each is there is on [its page](core/README.md); SG, Go and Rust | choices 4059, 4076 |
| [tasks](tasks) | The ordinary operations of tasks, channels, the clock and values shared between tasks, 23 of them, each alone; the log of 1 GB summed up on every core; and a service asked at a steady rate, whose answers [`service.py`](service.py) times; why each is there is on [its page](tasks/README.md); SG, Go and Rust | choices 4093-4095 |
| [public](public) | Thirteen programs of a public benchmark, most of them from The Computer Language Benchmarks Game, the Go and Rust ones as they are published; which and why is on [its page](public/README.md); SG, Go and Rust | choices 4060, 4096, 4313, 4403 |
| [depot](depot) | A store of items and files over HTTP: its server and its client in SG, Go and Rust, each client sending the requests of a scenario made from a seed to each server, every answer held to a model in Python (choices 3444-3450) | choice 3444 |
| [shop](shop) | A shop of 50 routes over HTTPS with PostgreSQL behind it: customers, carts, orders and their payment, pictures, reports, a log and counters; every answer held to a model in Python, and the money and the stock counted in the database afterwards; SG, Go and Rust. [Its customers](shop/load/README.md): how long they wait and whether an order or a piece of the stock is lost, asked by k6 | choices 4516, 4522 |

The modules of `std` are measured the same way, each in `trials/std/<module>` (choices 1553, 1629-1637),
and their tables are in [The library against Rust and Zig](../benchmarks/library.md). `std/json`,
`std/compression` and `std/zip` are trials of [the modules inside `std`](../interpreter/src/std/README.md)
(choice 2964): their SG versions, and `jq`, `grep` and the HTTP server, name its types with no line. Those of text and data are
measured together, and [their page](std/README.md) says why each case is there (choice 4302); those of bytes have
[a page too](std/bytes.md) (choices 4316-4320), so have [those of the system](std/system.md) (choices 4321-4325), so have [`crypto` and `tls`](std/crypto.md) (choices 4333-4335, 4350), so have [`net` and the client of HTTP](std/network.md) (choices 4400, 4402), and so has [`sql`](std/database.md) (choices 4503, 4505, 4507, 4510):

| Module | What it is | Slice |
|---|---|---|
| [std/json](std/json) | A document read and walked, read and written back, a document a line read, and members looked up by their name; SG, Go and Rust | 149, choice 4302 |
| [std/compression](std/compression) | 100 MB of a log compressed in gzip at levels 6 and 1 and opened, 99,640 records each compressed and opened in zlib, 100 MB that do not compress; SG, Go and Rust | 150, choice 4316 |
| [std/zip](std/zip) | 100 MB written as 10,001 entries, the entries of an archive read, 100,000 entries listed, documents opened in memory for one entry, one of 100 MB copied out; SG, Go and Rust | 150, choice 4316 |
| [std/hash](std/hash) | The SHA-256 and the SHA-512 of 100 MB, ten million hashes chained, an HMAC-SHA-256 of each of 921,952 lines; SG, Go and Rust | 151, choice 4317 |
| [std/checksum](std/checksum) | The CRC-32 and the Adler-32 of 100 MB, the CRC-32 of each of 921,952 lines; SG, Go and Rust | 151, choice 4317 |
| [std/encoding](std/encoding) | 100 MB written in Base64 and read back, ten million values of 32 bytes in hex and back, ten million tokens in the Base64 of URLs and back, five million values of a form percent-encoded and back; SG, Go and Rust | 152, choice 4306 |
| [std/unicode](std/unicode) | The category of each character of 100 MB in many writings, each line into NFC and into NFD, each line checked to be NFC, its capitals, small letters, numbers and spaces counted, bytes looked at whether they are UTF-8; SG, Go and Rust | 152, choice 4304 |
| [std/time](std/time) | Ten million moments written in ISO 8601, 100 MB of RFC 3339 read, a million moments in a time zone, the clock read ten million times, five million dates of HTTP written and read; SG, Go and Rust | 153, choice 4307 |
| [std/random](std/random) | A hundred million numbers, as many in a range and from 0 to 1, 100 MB of bytes, ten million numbers shuffled, a million tokens and a million codes of the system's bytes; SG, Go and Rust | 153, choice 4318 |
| [std/streams](std/streams) | 100 MB copied through the contracts of a stream, 64 KB and 16 bytes at a time and through a reader that wraps another; bytes in memory added up through them, called and awaited; SG, Go and Rust | choices 2944-2954, 4318 |
| [std/log](std/log) | A million lines, a hundred million that are off, a million from four tasks, half a million lines of JSON with ten fields, and as many of a logger that has them; SG, Go and Rust | 153, choice 4319 |
| [std/uuid](std/uuid) | Ten million ids of version 4 and of version 7 made, fifty million written and fifty million read, five million put in order; SG, Go and Rust | choices 4042, 4306 |
| [std/url](std/url) | A million addresses read and taken apart, five million links put on the address of a page, five million addresses made from values; SG, Go and Rust | choices 4042, 4306 |
| [std/decimal](std/decimal) | Ten million amounts read, a hundred million additions, twenty million lines of an invoice with their tax rounded, ten million divisions, twenty million written; SG, Go and Rust | choices 4042, 4307 |
| [std/regex](std/regex) | Every match in a text of 100 MB, its words in many writings, the groups of each of its lines, a replacement and a split in each, short texts held to a pattern, patterns compiled, a text made to be slow; SG, Go and Rust | choices 4042, 4304 |
| [std/crypto](std/crypto) | Gigabytes sealed and opened with AES-GCM and ChaCha20-Poly1305 in pieces of 16 KB and of 64 bytes, secrets of X25519 and P-256 agreed on, signatures of Ed25519, P-256, P-384 and RSA made and checked, keys read from their files, chains of certificates held to 140 roots; SG, Go and Rust | choices 4046, 4333 |
| [std/tls](std/tls) | Whole handshakes of TLS 1.3 one after another and from 16 clients, echoes of 64 bytes and 16 KB, 1,000 connections at once, 2 GB one way, 512 MB on each of eight connections, 5,000 connections that say nothing, 10,000 that never spoke TLS; SG, Go and Rust | choices 4046, 4334 |
| [std/identity](std/identity) | Five hundred tokens (JWT) issued to the accounts of a site and each checked ten times, in memory; SG, Go and Rust | choice 4335 |
| [std/tunnel](std/tunnel) | A proxy that takes TLS off at the door and carries both ways at once to a service that speaks none: 100 visitors, each asking 400 times for a page of 16 KB; SG, Go and Rust | choice 4350 |
| [std/json_typed](std/json_typed) | 100 MB of records read into the types of the program whole, a line at a time, as a stream, and six fields of each alone; 10 MB of them written ten times; orders read and answered in memory; SG, Go and Rust | choices 4047, 4302 |
| [std/date](std/date) | Fifty million days read from their text, written, moved by days and by months, and as many times of day read and moved on; SG, Go and Rust | choices 4047, 4307 |
| [std/import](std/import) | 1 GB of orders in JSON, one a line, read, checked and summed by day and currency, the wrong ones counted; eight modules of `std` at once; SG, Go and Rust | choice 4310 |
| [std/requests](std/requests) | A hundred and fifty thousand orders answered in memory, from the token and the address to the answer in JSON; the same eight modules; SG, Go and Rust | choice 4311 |
| [std/backup](std/backup) | 1 GB cut into parts, each compressed into a file of its own with its CRC-32 and its SHA-256 in a manifest, then opened again and held to it; five modules of `std` at once; SG, Go and Rust | choice 4320 |
| [std/upload](std/upload) | Five thousand documents received in memory, from the signature of the body and the archive in it to the answer in gzip; seven modules of `std` at once; SG, Go and Rust | choice 4320 |
| [std/files](std/files) | Fifty thousand small files read whole, one after another, by 64 tasks and by names that may not lead out of their folder; files written, copied, saved and asked for their size; 1 GB read by its lines, ten million lines written; folders listed, walked, made and deleted; SG, Go and Rust | choice 4321 |
| [std/path](std/path) | Five million paths built from their parts and taken apart, on one text and each part into a new one, and ten million names from outside joined to a folder unless they lead out of it; SG, Go and Rust | choices 1800, 4322 |
| [std/environment](std/environment) | A variable of the environment read five million times; SG, Go and Rust | choices 1799, 4322 |
| [std/command_line](std/command_line) | A program started a thousand times to read a usual command line, and three hundred times to read ten thousand words; SG, Go and Rust | choices 1798, 4322 |
| [std/process](std/process) | Programs run one after another, from 8 tasks at once, three joined by pipes and with a limit of time; gigabytes read from the pipe of one and sent through one and back; SG, Go and Rust | choices 4047, 4323 |
| [std/mirror](std/mirror) | A folder of 49,500 files kept the same as another by the SHA-256 of each, what changed copied and put in its place in one step, what is gone deleted; SG, Go and Rust | choice 4325 |
| [std/runner](std/runner) | 2,000 jobs that need one another, each a program with its output in a file and a limit of time, 8 at once; SG, Go and Rust | choice 4325 |
| [std/net](std/net) | Echoes of 64 bytes to 64 KB, 1,000 connections at once, 50,000 one after another, 1 GB one way and both ways at once, 100 MB in lines, datagrams, a limit of time on each read, 10,000 connections that say nothing, ten million addresses read and written; async and blocking; SG, Go and Rust | 154, choice 4400 |
| [std/sql](std/sql) | SQLite through each language's way to a database, over one library of it: a million rows put in and read, users looked up with all that is theirs, a join of 400,000 rows, one command run 200,000 times, rows of 50 KB to 10 MB, several tasks on one file, a writer beside them; SG, Go and Rust | choice 4503 |
| [std/postgres](std/postgres) | PostgreSQL over one connection: a row by its key 100,000 times, a million rows read and none kept, rows into structs, a command a row and a thousand in a trip with `COPY` beside it, the transaction of `pgbench`, texts of 1 MB, commands with a limit; SG, Go with `pgx` and with `database/sql`, Rust with `tokio-postgres` and with `sqlx` | choice 4505 |
| [std/pool](std/pool) | The connections to PostgreSQL that the tasks of a program share: taken for one row 100,000 times, by 1,000 tasks with 20 of them, by 10,000 tasks at once that wait a second at most, at a steady rate, and a hundred of them given back; SG, Go with `pgxpool` and with `database/sql`, Rust with `deadpool-postgres` and with `sqlx` | choice 4507 |
| [std/load](std/load) | 250 MB of orders in CSV read, checked and put into PostgreSQL, a thousand commands in a trip, what is wrong and what was there already into a table of its own; files, CSV, ids, moments, decimals and the batch of `std.sql` at once; SG, Go and Rust | choice 4510 |
| [std/report](std/report) | Five million sales read one after another and added up for each of 20,000 customers, with the tax on each, written as CSV in gzip; SG, Go and Rust | choice 4510 |
| [std/http_client](std/http_client) | 100,000 calls one after another, 1,000 tasks over 100 connections, orders in JSON read and sent on, 1 GB received and sent, HTTP/2 on one connection, a limit of time on each call, and what the client adds to an answer at 5,000 calls a second; the other side is nginx and [`peer.c`](peer.c), the same for all ([`peers.py`](peers.py)); SG, Go and Rust | choice 4402 |

Servers are measured in [server](server) (choices 1698-1707): a store that speaks a part of Redis's protocol,
an HTTP server, and an HTTP/1.1 file server with nginx beside it (choices 1861-1871), each in SG, Rust, Zig and
C, under one load written in C, on Linux, with their tables in
[Servers against Rust, Zig and C](../benchmarks/server.md). Beside them, [`server/web`](server/web/README.md) is a server of HTTP/1.1 and HTTP/2 as services use
one, in SG, Go and Rust, asked by known tools through [`web.py`](web.py) (choices 4409, 4500), and
[`server/sql`](server/sql/README.md) one with PostgreSQL behind it, asked through [`web_sql.py`](web_sql.py) (choice 4509).
The server of files is measured beside Go's `http.FileServer` and Rust's `ServeDir` as well, by [`web_files.py`](web_files.py) (choice 4633).
Three whole programs are measured in SG, Go and Rust by [`web_programs.py`](web_programs.py) (choice 4634): the [store](server/resp/README.md), a [gateway](server/gateway/README.md) before two servers, and
[rooms](server/live/README.md) where what one says all the others hear.
What the store and the servers of HTTP do when their clients break off, crawl or flood them, and what they hold after half an hour of work, is asked by [`web_trouble.py`](web_trouble.py)
([its page](server/trouble.md), choices 4635, 4636 and 4637).
[`server/outage`](server/outage/README.md) is what a service does when that PostgreSQL falls, hangs or has no room, tried by [`outage.py`](outage.py) (choice 4511).
[`shop/load`](shop/load/README.md) is a whole service under the load of its customers, the [shop](shop), asked by k6 through `load.py` (choice 4522), and
[what it does when something goes wrong](shop/load/trouble.md), a panic, an end where it stands, a database that is started again, a program or a table that stands still, no file left to open, a full disk, a limit of memory, a log that is rotated, two servers behind a balancer that are stopped one after the other, tried by `trouble.py` (choices 4525, 4527, 4528, 4529, 4530, 4531 and 4533).
The last of those cases is a store and no shop: [`kv`](kv/README.md#opening-a-log-of-1-gb) started again on a log of 1 GB, timed to its first answer by `kv/reload.py` (choice 4534).

From slice 180 on a new trial is written in SG alone and measured against the C program it mirrors (`lox`
against clox), not written again in Rust and Zig: three versions of every program took more time than the
language could spare. The trials before it keep theirs. A module of `std` that had not been measured by
22 December 2026 is written in SG, Go and Rust, and not in Zig (choice 4042): its folder has `go/` in place of `zig/`. [`depot`](depot), the trial of HTTP's two sides, is
written in SG, Go and Rust (choice 3445): what it holds them to is how they behave, nine pairs and one model,
not how fast they are, and Go and Rust are the languages of the server's lane.

## How they are written (1525-1532)

- Each trial has a folder with `sg/`, `go/` and `rust/` (choice 4042). Rust uses its standard library and the crates
  people use for the job (`regex`), pinned in `Cargo.lock`, and threads rather than an async runtime,
  except where SG's async functions are measured: `std/net` uses `tokio` for its async cases (1678). The programs in
  Zig that are left use its standard library, and a library of C where Zig has none, as Zig programs do: `grep` linked
  PCRE2 (with its JIT) through `build.zig` (1541), `std/unicode` ICU4C, Zig having no categories or
  normal forms (1659), and `std/time` the C library's `localtime_r`, Zig having no time zones; its
  calendar and its ISO 8601 are written by hand (1667). Go uses its standard library, and where that has
  none the module its people use (`shopspring/decimal`, `x/crypto` for ChaCha20-Poly1305, `x/text` for the normal forms), pinned in `go.sum`. SG uses only what comes with the language.
- The three give the same output, byte for byte, on the same input; their errors are worded each in its
  own language's way. `tests/cli.rs` (`the_trials`) runs the SG versions interpreted and compiled on a
  megabyte and holds them to what Rust printed, and `grep` to the bytes of lines that are not
  UTF-8; `the_trial_of_jq` holds `jq` to what jq 1.8.2 prints. `Regex` of `std.regex`, which `grep` leans on, is held
  to Rust's `regex` and PCRE2 by `interpreter/tests/std/regex/regex-suite/differ` (1841). A trial written in
  several files has its SG version as a folder, `sg/`, built whole.
- The trials are ruthless: each pushes the language as far as the world will (a text of 100 MB, ten
  million members, 10,000 levels and one more, bad UTF-8 of each kind, numbers past a `double`, a million
  calls deep, a file cut off), and no case is left out because SG is weak there (choice 1809).
- The page of a trial says of each case why it was chosen, why its input is what it is, why the programs are written the way
  they are and whom that favours, from `core` on (choice 4059).
- The programs of `public` in Go and Rust are copied, and are not changed, also where they are not written the way
  this list asks (choice 4060).
- Each language is written its own way, as its programmers write it; what is a way of working, an
  algorithm, goes into all three or into none (choice 1819).
- Nothing large is kept here: [`inputs/text.sg`](inputs/text.sg) makes lines of a log from a seed, the
  same bytes on every machine, [`inputs/json.sg`](inputs/json.sg) the documents of `std/json`, and
  [`inputs/bytes.sg`](inputs/bytes.sg) the bytes that do not compress of `std/compression` and
  `std/encoding`, [`inputs/unicode.sg`](inputs/unicode.sg) the texts in many writings of `std/unicode`
  and `std/regex`, [`inputs/access.sg`](inputs/access.sg) the log of a web server the two read second,
  [`inputs/time.sg`](inputs/time.sg) the moments in RFC 3339 of `std/time`, and
  [`inputs/address.sg`](inputs/address.sg) the v4 and v6 addresses with their ports of `std/net`, one in four of them spoiled in the second input,
  [`inputs/url.sg`](inputs/url.sg) the addresses of `std/url`, and [`inputs/decimal.sg`](inputs/decimal.sg)
  the amounts of `std/decimal`, and [`inputs/core.sg`](inputs/core.sg) the CSV and the log with long paths of `core`, and [`inputs/sales.sg`](inputs/sales.sg) the orders in CSV of `std/load`; the
  inputs of `jq` that break things are written by `measure.py` itself.
  The gzip, the archives, the Base64 and the NFD that the programs read are made by Python's `gzip`,
  `zipfile`, `base64` and `unicodedata`, which none of the programs measured is. Silesia, the second input of
  `std/compression`, is fetched once from a commit that does not change and held to its SHA-256 (choice 4316).
- Where each language may lawfully write other bytes (compressed data, an archive), the program writes
  into a file, and `measure.py` opens each one with Python and holds it to the input before anything is
  timed; the size each wrote is printed under its table. What is too large for the output and must be
  the same everywhere (Base64, a normal form) goes into a file too, held to what Python makes of the input.
- The keys `std/crypto` and `std/identity` sign with, the chains of certificates and what `std/tls` serves with are made by `openssl` the first
  time they are needed, into `trials/target/keys`, and kept nowhere else (choices 4046, 4333).
- What a log writes on the standard error goes into a file; each line is held to its form and the
  messages, in the order of their text, must be the same everywhere. Where the numbers drawn differ
  (Zig's generator is another), the programs print only whether they look random (1669, 1670). Every
  program runs with `TZ=Europe/Istanbul` and without `SG_LOG` or `RUST_LOG`.
- The network runs over the loopback, the server and its clients tasks of one program, each on a port the
  system chooses. The side that closes a connection first waits a while before its port is free again, and
  macOS has 16,384 ports for connections, so the server closes first (1684). A run that has not ended
  after five minutes stops the measuring, and what its threads were doing is written into
  `trials/target/hung-PID.txt` (1683); a run that exits with a code other than 0 stops it too, so that no
  program that gave up early is counted fast (1685).

## Fairness (1554)

No measurement is made, chosen or reported so that it favours SG. The rules are in
[How it is measured](../benchmarks/method.md#fairness).

## Measuring

From the repository's root, with Rust, Go 1.27, OpenSSL, PCRE2, ICU4C and a C compiler installed:

```
python3 trials/measure.py               # every trial: checked, then measured
python3 trials/measure.py grep          # one trial
python3 trials/measure.py std/json      # one module of std
python3 trials/measure.py core --closing # the second input of each case, run when a module is closed
python3 trials/measure.py --check       # only that the outputs are the same
python3 trials/measure.py --tables FILE # the tables again, from the numbers a run kept in trials/target/results
SG_COMPILER=path python3 trials/measure.py --only sg grep   # another build of sg, only the builds of SG
python3 trials/memory.py                # what a service that lives long holds of memory (--linux: in podman)
python3 trials/service.py               # how long a service asked at a steady rate lets its users wait (--linux too)
python3 trials/web.py --linux           # a server of HTTP: what it answers, how long it lets its clients wait, what that costs
python3 trials/build.py                 # what it costs to build a program and to have it answer (build.md)
python3 trials/build.py --every         # how long every program there is takes to build in the three languages, and how large it is
python3 trials/web_sql.py --linux       # the same of a server with PostgreSQL behind it
python3 trials/web_files.py --linux     # the same of a server of files
python3 trials/web_programs.py --linux  # the same of a store, a gateway and rooms
python3 trials/outage.py                # what a service does when PostgreSQL falls, hangs or has no room (--linux too)
python3 trials/shop/load/load.py --linux # the shop: how long its customers wait, and whether a sale or a day loses anything
python3 trials/shop/load/trouble.py --linux # the shop when it panics, is ended, loses its database, stands still, may open no file more, has a full disk or no more memory
python3 trials/kv/reload.py --linux     # the store started again on a log of 1 GB: how long until its first answer
python3 trials/measure.py --linux tasks # a trial on Linux, in a container (podman)
```

How the time, the memory, the size and the lines are taken, and how each language is built, is in
[How it is measured](../benchmarks/method.md#against-go-and-rust).

## Results

In [Programs against Rust and Zig](../benchmarks/programs.md) and
[The library against Rust and Zig](../benchmarks/library.md).
