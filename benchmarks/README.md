# Benchmarks

SG's promise is software that is safe and fast. These pages are where that is measured: the
numbers, how they were taken, and where SG is still slower. SG is held to Go and Rust doing the same work: in time,
in time of the processor and in memory, within 5% of the better of the two or better than both
([the line](method.md#the-rival-and-the-yardstick)). The modules are measured again by that line one after another,
from 22 December 2026 on: [the core](core.md), [the tasks](tasks.md), [text and data](data.md), [bytes](bytes.md), [files and the system](system.md), [the network](network.md) and [a database](database.md) are closed; a table with Zig in it was taken
before. A case SG loses is shown as plainly as one it wins ([the rules](method.md#fairness)).

## The pages

| Page | What it holds |
|---|---|
| [The core against Go and Rust](core.md) | Lists, maps, sets, texts, sorting and `shared` values, two programs that use them together, and nine programs of a public benchmark: time, time of the processor and memory, with two inputs each; on four servers with Linux and on macOS; and what a service that lives long holds of memory; [every number of the servers](core-numbers.md) has a page of its own |
| [Tasks against Go and Rust](tasks.md) | Tasks, channels, the clock and values shared between tasks, a log summed up on every core, the sieve of a public benchmark, and how long a service lets its users wait: time, time of the processor and memory, with two inputs each, on four servers with Linux and on macOS; [every number](tasks-numbers.md) has a page of its own |
| [Text and data against Go and Rust](data.md) | JSON, regular expressions, Unicode, hex and Base64, addresses, ids, `decimal`, time and dates, 54 operations each alone, two programs that use them together and two of a public benchmark: time, time of the processor and memory, with two inputs each, on servers with Linux and on macOS; [every number](data-numbers.md) has a page of its own |
| [Bytes against Go and Rust](bytes.md) | Compression, zip archives, hashes, checksums, streams, random numbers and the log, 34 operations each alone, and two programs that use them together, a backup and a service that takes uploads: time, time of the processor and memory, with two inputs each, on servers with Linux and on macOS; [every number](bytes-numbers.md) has a page of its own |
| [Files and the system against Go and Rust](system.md) | Files and folders, paths, the environment, the command line and other programs, 27 operations each alone, and two programs that use them together, one that keeps a folder the same as another and one that runs the jobs of a build: time, time of the processor and memory, with two inputs each, on servers with Linux and on macOS; [every number](system-numbers.md) has a page of its own |
| [The network against Go and Rust](network.md) | Connections and datagrams, a client of HTTP, servers of HTTP/1.1 and HTTP/2, a server of files with nginx beside it, a store, a gateway and rooms where all hear what one says, 79 cases, and the same servers under clients that are not good ones and under floods: time, time of the processor and memory, with two inputs each, on servers with Linux; [every number](network-numbers.md) has a page of its own |
| [A database against Go and Rust](database.md) | SQLite in a file and PostgreSQL over one connection and through a pool, 29 operations each alone, and two programs that use them with the rest of the library, a load by night and the report of a month: time, time of the processor, memory and what PostgreSQL's own processors did, with two inputs each; servers that answer from PostgreSQL, and services whose database goes wrong; on servers with Linux; [every number](database-numbers.md) has a page of its own |
| [Building a program against Go and Rust](build.md) | How long a build takes from nothing, on a machine that has built other programs, after an edit and with nothing changed, how large the program is and how soon a server answers: 57 programs, four of them more closely, and one of 146,000 lines, on servers with Linux |
| [SG against C](against-c.md) | 61 small programs, each written in SG and in C by hand, on macOS |
| [SG against C on Windows](against-c-windows.md) | The same programs on Windows 11 on Arm |
| [Programs against Rust and Zig](programs.md) | `wc`, `grep`, `jq`, `kv`, `hashsum` and `giftool`, written in SG, Rust and Zig; `lox` against clox; gifsicle in SG against gifsicle |
| [Arrays of arrays against Zig and C](arrays.md) | A product of matrices and a stencil in `double[N][N]`, a list of rows and one flat list, against Zig and C |
| [The library against Rust and Zig](library.md) | The modules of `std`, and those inside it, against Rust's crates and Zig's library: JSON, compression, zip, hashes, checksums, hex and Base64, Unicode, time, random numbers, the log, the network |
| [Servers against Rust, Zig and C](server.md) | A store that speaks Redis's protocol, an HTTP server and a server of files with nginx beside it, on Linux, under one load: answers a second, p99 and p99.9, memory for each connection, idle and under load, the breaking point, and a run of 30 minutes |
| [What the servers stand](robustness.md) | The same servers against clients that reset, close half, send a byte at a time, do not read, send what is not the protocol, outnumber the descriptors, and SIGTERM |
| [Slower than C, and could be better](slower-than-c.md) | Every place where SG was found slower, and what would fix it |
| [How it is measured](method.md) | The rules of fairness, the machines, the compilers, how to find the bounds checks left, and how to run it all again |

## At a glance: the core against Go and Rust

SG's time divided by that of the best build of Go or Rust, the lowest and the highest on four servers with Linux with a million items; below 1 SG is faster. Of 47
cases SG is within 5% or faster in 30 to 32, by the server, in 31 to 33 in time of the processor and 16 or 17 in memory
([all of them, the Mac's too, and why the others are not](core.md)).

| Operation | Time | Processor | Memory |
|---|---:|---:|---:|
| A number added to a list | 0.37 to 0.73 | 0.37 to 0.73 | 1.08 to 1.10 |
| Numbers sorted | 1.08 to 1.76 | 1.08 to 1.76 | 2.00 to 2.05 |
| A key added to a map | 0.58 to 0.88 | 0.58 to 0.88 | 0.43 |
| A map gone over | 0.13 to 0.23 | 0.13 to 0.23 | 0.67 to 0.68 |
| How often each key is met, counted in a map | 1.40 to 1.68 | 1.40 to 1.68 | 0.67 to 0.68 |
| A word searched for in a text | 0.16 to 0.29 | 0.16 to 0.29 | 1.11 to 1.13 |
| A list of texts copied (Go shares the texts) | 1.09 to 1.71 | 0.95 to 1.02 | 1.06 |
| A log of 1 GB summed up | 1.01 to 1.22 | 1.01 to 1.22 | 1.26 |
| 6,000,000 rows of CSV written as HTML | 0.77 to 0.91 | 0.77 to 0.91 | 1.00 to 1.14 |
| A service with a million sessions, three rushes with a quiet time after each (not among the 47; Linux in a virtual machine) | 0.47 | 0.47 | 0.70 |

## At a glance: tasks against Go and Rust

SG's time divided by that of the best build of Go or Rust, the lowest and the highest on four servers with Linux; below 1 SG is faster. Of 25
cases SG is within 5% or faster in 20 or 21 of them, by the server, in 19 or 20 in time of the processor and in 8 to 11 in memory, where most of the others
are 0.1 to 0.8 MB away ([all of them, and why the others are not](tasks.md)).

| Operation | Time | Processor | Memory |
|---|---:|---:|---:|
| A million tasks alive at once | 0.50 to 0.93 | 0.33 to 0.63 | 1.21 to 1.33 |
| Tasks that start ten tasks each, down to a million | 0.28 to 0.34 | 0.26 to 0.34 | 0.40 to 0.43 |
| A million tasks of which a thousand run at once | 0.53 to 0.76 | 0.39 to 0.65 | 0.73 to 0.81 |
| Two tasks that ask and answer | 0.41 to 0.57 | 0.36 to 0.52 | 1.09 to 1.30 |
| Tasks that take work from one channel | 0.49 to 2.27 | 0.45 to 3.50 | 1.06 to 1.26 |
| Answers waited for with a limit of time | 0.40 to 0.47 | 0.29 to 0.31 | 0.82 to 0.95 |
| A lock nobody else wants | 1.07 to 1.43 | 1.07 to 1.43 | 1.06 to 1.27 |
| A map under a lock, many tasks | 0.69 to 1.06 | 1.20 to 1.65 | 1.51 to 1.73 |
| A list under a lock, waited for by threads (Go's goroutines take turns on one) | 0.99 to 1.79 | 1.73 to 3.15 | 1.08 to 1.33 |
| A log of 1 GB summed up on every core | 1.01 to 1.20 | 1.01 to 1.23 | 1.14 to 1.23 |
| A service asked 12,000 times a second, the middle answer (not among the 25; on a virtual machine) | 0.77 | 1.01 | 2.00 |

The first three rows were taken again on 30 December 2026, on four other servers, when a task called without `await` began to run beside its caller
([what moved with it](tasks.md)); the others are from before it.

## At a glance: text and data against Go and Rust

SG's time divided by that of the best build of Go or Rust, the lowest and the highest on four servers with Linux, with the input SG was mended by; below 1 SG is faster.
Of 58 cases SG is within 5% or faster in 48 to 54 of them, by the server, in 47 to 53 in time of the processor and in 16 to 20 in memory, where most of the others are 0.2 to 1 MB away. With a
second input, which nothing was mended for, it is so in 44 or 45 in time, 41 to 43 in time of the processor and 12 to 15 in memory ([all of them, and why the others are not](data.md)).

| Operation | Time | Processor | Memory |
|---|---:|---:|---:|
| 100 MB of JSON read into a tree and summed | 0.29 to 0.41 | 0.22 to 0.36 | 1.03 |
| 100 MB of JSON read into a list of records | 0.63 to 0.84 | 0.63 to 0.84 | 0.85 |
| Six fields of each record read from 100 MB of JSON, a record a line | 1.05 to 1.28 | 1.05 to 1.28 | 1.37 to 1.66 |
| Addresses found in a log of 100 MB by a pattern | 0.67 to 0.68 | 0.67 to 0.68 | 0.89 |
| Short texts held to a pattern | 1.04 to 1.28 | 1.04 to 1.29 | 0.95 to 1.04 |
| 100 MB of text brought into NFC, line by line | 0.76 to 0.82 | 0.74 to 0.79 | 1.18 to 1.39 |
| A file of 100 MB written in Base64 | 1.00 to 1.05 | 1.22 to 1.29 | 1.12 to 1.31 |
| Ids of version 4 (that build of Rust keeps a generator in the program) | 4.78 to 6.80 | 4.79 to 6.81 | 1.15 to 1.36 |
| Ids written as text | 0.58 to 2.46 | 0.58 to 2.46 | 1.16 to 1.34 |
| Amounts of money added up | 0.17 to 0.37 | 0.17 to 0.37 | 1.09 to 1.36 |
| Moments written in ISO 8601 | 0.83 to 1.02 | 0.83 to 1.01 | 1.09 to 1.35 |
| 1 GB of orders read, checked and summed up | 0.67 to 0.93 | 0.67 to 0.93 | 1.35 to 1.52 |
| 150,000 orders answered in memory | 0.70 to 0.85 | 0.70 to 0.85 | 0.83 to 0.89 |

## At a glance: bytes against Go and Rust

SG's time divided by that of the best build of Go or Rust, the lowest and the highest on four servers with Linux, with the input SG was mended by; below 1 SG is faster.
Of 36 cases SG is within 5% or faster in 18 to 24 of them, by the server, in 14 to 22 in time of the processor and in 5 to 8 in memory, where most of the others are 0.1 to 1 MB away and those that compress 2 to 6. With a
second input, which nothing was mended for, it is so in 13 to 16 in time, 12 to 16 in time of the processor and 4 or 5 in memory ([all of them, and why the others are not](bytes.md)).

| Operation | Time | Processor | Memory |
|---|---:|---:|---:|
| 100 MB of a log compressed at level 6, 3% smaller than that build of Go | 1.23 to 1.33 | 1.23 to 1.33 | 2.07 to 2.37 |
| The same opened again | 0.88 to 1.15 | 0.88 to 1.14 | 1.38 to 1.53 |
| 10,001 entries written into a zip archive | 1.02 to 1.13 | 1.00 to 1.12 | 1.04 to 1.05 |
| Zip archives of a document opened for its text | 0.91 to 0.98 | 0.91 to 0.98 | 0.85 to 0.93 |
| The SHA-256 of 100 MB | 1.02 to 1.04 | 1.01 to 1.04 | 1.09 to 1.23 |
| 921,952 lines, each signed | 0.90 to 1.05 | 0.90 to 1.05 | 1.08 to 1.27 |
| The same, each with a CRC-32 | 1.19 to 1.44 | 1.19 to 1.44 | 1.22 to 1.32 |
| A file copied 16 bytes at a time | 1.00 to 1.07 | 0.99 to 1.29 | 1.12 to 1.19 |
| Random numbers up to 1,000 | 1.04 to 1.27 | 1.04 to 1.27 | 1.08 to 1.40 |
| Tokens nobody can guess (that build of Rust keeps a generator in the program) | 2.49 to 5.03 | 2.49 to 5.04 | 1.13 to 1.39 |
| A million lines of a log | 0.43 to 0.53 | 0.57 to 0.86 | 1.39 to 1.56 |
| Lines of JSON of a logger with ten fields | 0.42 to 1.27 | 1.37 to 1.89 | 1.37 to 1.49 |
| 1 GB cut up, compressed, summed and opened again, a backup | 1.10 to 1.14 | 1.10 to 1.14 | 2.96 to 3.31 |
| 5,000 uploads answered in memory | 1.04 to 1.10 | 1.08 to 1.17 | 2.08 to 2.37 |

## At a glance: files and the system against Go and Rust

SG's time divided by that of the best build of Go or Rust, the lowest and the highest on four servers with Linux, with the input SG was mended by; below 1 SG is faster.
Of 29 cases SG is within 5% or faster in 20 to 24 of them, by the server, in 20 to 25 in time of the processor and in 9 to 21 in memory, where most of the others are 0.1 to 0.6 MB away. With a
second input, which nothing was mended for, it is so in 17 or 18 in time, 18 to 20 in time of the processor and 7 to 17 in memory ([all of them, and why the others are not](system.md)).

| Operation | Time | Processor | Memory |
|---|---:|---:|---:|
| 50,000 small files read whole | 0.90 to 0.93 | 0.90 to 0.93 | 0.87 to 0.90 |
| The same, read by 64 tasks | 0.76 to 0.99 | 0.24 to 0.32 | 0.54 to 0.57 |
| 10,000 files written whole | 0.99 to 1.01 | 0.99 to 1.01 | 0.91 to 1.00 |
| A log of 1 GB read by its lines (Go does not look whether they are UTF-8) | 1.48 to 1.64 | 1.47 to 1.63 | 1.06 to 1.14 |
| Ten million lines written | 0.74 to 0.80 | 0.73 to 0.80 | 1.03 to 1.14 |
| A page of a database read, from anywhere in 1 GB | 1.02 to 1.09 | 1.02 to 1.09 | 0.95 to 1.07 |
| A folder of 100,000 names listed | 0.72 to 0.82 | 0.72 to 0.82 | 1.28 to 1.32 |
| 100,000 files in 10,000 folders walked | 0.99 to 1.02 | 0.99 to 1.02 | 0.99 to 1.14 |
| Files opened by names from outside, held inside a folder | 0.98 to 1.00 | 0.98 to 1.00 | 0.91 to 0.96 |
| Paths built and taken apart | 0.50 to 0.58 | 0.50 to 0.58 | 1.11 to 1.23 |
| A variable of the environment read (Go keeps them in a map) | 2.91 to 5.27 | 2.91 to 5.24 | 1.20 to 1.24 |
| A program started for its command line | 1.20 to 1.30 | 1.14 to 1.26 | 0.95 to 1.17 |
| A program run and its output taken | 1.01 to 1.03 | 1.02 to 1.04 | 0.95 to 1.20 |
| A folder of 49,500 files kept the same as another | 0.97 to 0.99 | 0.96 to 0.99 | 0.98 |
| 2,000 jobs of a build, eight at once | 0.97 to 1.01 | 0.93 to 0.99 | 0.86 to 1.03 |

## At a glance: the network against Go and Rust

SG's time divided by that of the best build of Go or Rust, the lower and the higher of two servers with Linux, one with x86-64 and one with Arm, on 2 January 2027 with the input SG was mended by; below 1 SG is faster. Where a case has several times, this is the first of them: the answers a second, or the middle answer.
On [the line](method.md#the-rival-and-the-yardstick), within 5% of the best or better, are 54 of 79 cases on x86-64 and 47 on Arm, and with the second inputs 33 and 29 of 59. Beside Go alone it is 64 and 60 of 79, and 47 and 44 of 59 ([all of them, and why the others are not](network.md)).

| Operation | Time | Processor | Memory |
|---|---:|---:|---:|
| A message there and back on 8 connections, with `await` | 0.52 to 0.86 | 0.70 to 0.90 | 0.90 to 1.13 |
| The same, a thread for each connection | 1.02 to 1.05 | 1.00 to 1.09 | 1.01 to 1.28 |
| 50,000 connections made and closed | 0.71 to 0.83 | 0.71 to 0.85 | 0.94 to 1.09 |
| 1 GB one way, 64 KB at a time | 1.00 to 1.05 | 1.09 to 1.14 | 0.93 to 1.17 |
| The same, 4 KB at a time (Rust joins what SG and Go send at once) | 1.82 to 2.30 | 1.46 to 2.60 | 0.91 to 1.11 |
| Datagrams there and back | 1.31 to 1.50 | 1.08 to 1.11 | 0.88 to 1.04 |
| Calls of HTTP, one after another | 0.85 to 0.94 | 0.79 to 0.94 | 0.73 to 0.83 |
| 1,000 tasks that call over 100 connections | 0.62 to 0.82 | 0.62 to 0.81 | 0.92 to 0.97 |
| A file of 1 GB sent | 1.01 to 1.06 | 0.91 to 0.94 | 0.71 to 0.77 |
| A server's small answers, 50 clients | 1.00 to 1.01 | 1.02 to 1.05 | 1.03 to 1.21 |
| The same, 1,000 clients | 0.99 to 1.03 | 1.07 to 1.10 | 0.50 to 0.52 |
| A connection for each request | 0.99 to 1.00 | 0.96 to 1.10 | 1.10 to 1.32 |
| An order in JSON, and a receipt back | 0.88 to 1.05 | 0.88 to 1.05 | 1.20 to 1.40 |
| Forms with a file of 1 MB | 0.80 to 1.01 | 0.80 to 1.01 | 0.92 to 0.94 |
| An event for each of 1,000 clients ten times a second | 1.62 to 1.97 | 1.33 to 1.41 | 0.62 to 0.63 |
| Small answers over TLS | 1.03 | 1.16 to 1.32 | 0.87 to 0.93 |
| 100,000 silent clients | — | — | 0.43 |
| Small answers over HTTP/2, 1,000 at once | 0.87 to 0.93 | 0.87 to 0.93 | 1.06 to 1.21 |
| The 48 parts of a page over HTTP/2 | 0.64 to 0.76 | 0.92 to 1.05 | 1.72 to 2.29 |
| Files of 1 KB served | 0.39 | 0.40 | 0.63 to 0.65 |
| Files of 1 MB served | 0.92 to 1.17 | 0.63 to 0.69 | 0.24 to 0.26 |
| A store in memory, 50 clients | 0.79 to 0.90 | 0.83 to 0.93 | 1.06 to 1.24 |
| A gateway, small answers | 0.82 to 0.96 | 0.82 to 0.96 | 0.99 to 1.06 |
| A gateway, 1 MB sent through it | 1.18 to 1.25 | 1.18 to 1.25 | 0.91 to 0.92 |
| Rooms where 5,000 hear what one says | 1.08 to 1.10 | 1.08 to 1.15 | 0.74 |

While somebody floods a server of HTTP/2, SG's answers to others stay within 1.5 ms for 99 of a hundred; those of Go's library take 8.5 to 10.7 seconds in three of four floods, and hyper's 9.6 to 9.9 in one ([the floods](network.md#while-somebody-floods-it)).

## At a glance: a database against Go and Rust

SG's number divided by that of the best build of Go or Rust, on a server with x86-64 / on one with Arm, both with Linux and four processors, with the input SG was mended by; below 1 SG is better.
Of 31 cases SG is within 5% or faster in 12 and 11, in 15 and 10 in time of the processor and in 6 and 6 in memory, where what asks PostgreSQL holds some 11 MB more, the libraries libpq brings along. With a
second input, which nothing was mended for, it is so in 11 and 6 of 25 in time, 11 and 7 in time of the processor and 3 and 3 in memory ([all of them, and why the others are not](database.md)).

| Operation | Time | Processor | Memory |
|---|---:|---:|---:|
| A million rows put into SQLite | 1.48 / 1.54 | 1.48 / 1.54 | 1.12 / 1.16 |
| A million rows read from it into a list | 1.14 / 1.35 | 1.14 / 1.35 | 1.01 / 1.02 |
| A join of 400,000 rows read | 1.05 / 1.19 | 1.05 / 1.19 | 0.59 / 0.60 |
| A row of PostgreSQL by its key, 100,000 times | 0.73 / 0.95 | 0.48 / 1.06 | 3.68 / 5.23 |
| A million rows read from PostgreSQL, ten times | 0.90 / 0.84 | 0.98 / 1.30 | 3.72 / 5.37 |
| A hundred rows into a list of structs, 20,000 times | 0.72 / 0.96 | 0.60 / 0.81 | 3.55 / 5.13 |
| A million rows put in, a thousand commands in a trip | 1.15 / 1.14 | 1.34 / 1.54 | 2.70 / 3.46 |
| The transaction of `pgbench`, 20,000 times | 0.76 / 0.95 | 0.46 / 0.98 | 3.61 / 5.31 |
| 1,000 tasks over 20 connections (SG puts the session back for each) | 2.18 / 1.59 | 1.70 / 1.51 | 3.00 / 3.79 |
| 250 MB of orders read, checked and put in | 0.83 / 0.89 | 0.36 / 0.52 | 2.83 / 3.49 |
| A report of five million sales | 0.85 / 1.26 | 0.72 / 1.09 | 1.83 / 2.05 |

Servers with PostgreSQL behind them, how many times SG is behind the best of two of Go and two of Rust, and behind the better of Go's two; below 1 SG is better:

| What a server answers, 50 clients | Answers a second | The same beside Go | Processor for an answer | Memory |
|---|---:|---:|---:|---:|
| One row by its key | 1.60 / 1.66 | 1.16 / 1.34 | 1.60 / 1.62 | 1.42 / 1.51 |
| Twenty rows, a command each | 1.41 / 1.05 | 1.15 / 1.05 | 1.40 / 1.38 | 1.46 / 1.53 |
| Twenty rows read, changed and written back | 1.24 / 1.07 | 1.24 / 1.07 | 1.23 / 1.11 | 1.46 / 1.55 |
| Fifty rows of nine columns as JSON | 1.86 / 1.34 | 0.83 / 0.82 | 1.86 / 1.61 | 1.54 / 1.62 |

## At a glance: building a program against Go and Rust

SG's number divided by that of Go and by that of Rust, the middle of 57 programs (the geometric mean) on a server with x86-64 / on one with Arm, both with Linux and four processors; below 1 SG is quicker or smaller
([all of them, four programs more closely, and why SG is behind where it is](build.md)).

| What | Against Go | Against Rust |
|---|---:|---:|
| A release build from nothing | 0.32 / 0.31 | 0.43 / 0.34 |
| the time of all its processors | 0.31 / 0.31 | 0.53 / 0.43 |
| the memory it took | 0.73 / 0.69 | 0.32 / 0.34 |
| The same on a machine that has built other programs | 5.09 / 4.40 | 0.42 / 0.33 |
| After an edit | 0.95 / 1.02 | 0.30 / 0.27 |
| the time of all its processors | 0.65 / 0.76 | 0.17 / 0.17 |
| With nothing changed | 0.08 / 0.08 | 0.22 / 0.22 |
| The size of the program | 0.17 / 0.18 | 0.50 / 0.53 |
| A service of 2,130 lines from nothing (among the 57, built again) | 1.45 / 1.46 | 0.27 / 0.23 |
| A program of 146,000 lines from nothing (not among the 57) | 20.1 / 17.8 | 2.04 / 1.57 |
| the same after an edit | 7.86 / 8.06 | 0.03 / 0.03 |
| A server started until its first answer, against `net/http` and hyper (not among the 57) | 0.71 / 0.76 | 1.17 / 1.09 |

## At a glance: against C

The time of SG divided by the time of the same program in C, both built by the same C compiler with `-O2`;
1.00 is the same speed. Of 61 programs, 37 are within 5% of C, 14 are faster and
10 are slower ([all of them](against-c.md)).

| Program | SG / C |
|---|---|
| Recursive `fib(40)` | 0.98 |
| A linked list of a million nodes, built, walked and freed | 1.01 |
| A list of a million numbers, filled, changed, added up | 1.02 |
| Three hundred million lookups that give back a borrow or nothing | 1.01 |
| Counting in a hash table, with a keyed hash against crafted keys | 1.00 |
| A tree of folders with several owners each (`shared checked`, `weak`) | 1.53 |
| Printing two million structs | 0.47 |

## At a glance: against Rust and Zig

Every case of every trial and module, SG's release build against the fastest of Rust and Zig in their
release builds; below 1 SG is faster. SG is faster in 14 of the 36 cases, slower in 20, as fast in two. The
memory each held, the size of each program, and the builds with checks are on the pages of each.

| Area | Case | SG | Fastest of the others | SG / fastest |
|---|---|---|---|---|
| wc | 100 MB | 0.088 s | 0.067 s (Rust) | 1.31 |
| wc | 100 MB from the input | 0.088 s | 0.067 s (Rust) | 1.31 |
| grep | `-c ERROR` | 0.036 s | 0.036 s (Zig) | 1.00 |
| grep | `-n timeout` | 0.044 s | 0.045 s (Zig) | 0.98 |
| grep | `-c -i error` | 0.042 s | 0.047 s (Zig) | 0.89 |
| grep | `-c '[a-z]+[0-9]+@example\.com (PUT\|DELETE)'` | 0.127 s | 0.105 s (Zig) | 1.21 |
| grep | `'in [0-9]{4} ms: .*日本'` | 0.049 s | 0.049 s (Zig) | 1.00 |
| grep | `-v -c INFO` | 0.037 s | 0.039 s (Zig) | 0.95 |
| kv | A million sets, never synced | 0.240 s | 0.317 s (Rust) | 0.76 |
| kv | A million sets, synced each block | 8.492 s | 8.707 s (Rust) | 0.98 |
| kv | Ten thousand sets, each synced (the disk's time) | 41.938 s | 40.189 s (Zig) | 1.04 |
| kv | A million gets, sets and deletes | 4.484 s | 4.612 s (Rust) | 0.97 |
| kv | A value of 100 MB | 0.097 s | 0.099 s (Rust) | 0.98 |
| kv | A log of 1 GB read back | 2.697 s | 2.374 s (Rust) | 1.14 |
| kv | Ten million keys read and compacted | 4.285 s | 5.361 s (Rust) | 0.80 |
| hashsum | 20,000 files of 4 KB | 0.310 s | 0.290 s (Rust) | 1.07 |
| hashsum | 16 files of 64 MB | 0.049 s | 0.048 s (Zig) | 1.02 |
| hashsum | A file of 1 GB | 0.527 s | 0.463 s (Zig) | 1.14 |
| hashsum | 2,000 files of 1 KB to 16 MB | 0.322 s | 0.288 s (Zig) | 1.12 |
| json | Records, read and summed | 0.486 s | 0.545 s (Zig) | 0.89 |
| json | Records, read and written back | 0.633 s | 0.728 s (Zig) | 0.87 |
| json | A document a line, each read and summed | 0.417 s | 0.470 s (Zig) | 0.89 |
| json | Coordinates, read and summed | 0.283 s | 0.396 s (Rust) | 0.71 |
| compression | 100 MB of a log, compressed | 1.616 s | 0.949 s (Rust, `zlib-rs`) | 1.70 |
| compression | 100 MB of a log, opened | 0.084 s | 0.086 s (Rust, `zlib-rs`) | 0.98 |
| compression | 99,640 records, each compressed and opened | 1.562 s | 1.551 s (Rust) | 1.01 |
| compression | 100 MB that do not compress, compressed | 1.483 s | 1.267 s (Rust, `zlib-rs`) | 1.17 |
| zip | 100 MB in 10,001 entries, written | 1.068 s | 0.770 s (Rust) | 1.39 |
| zip | 10,001 entries, read | 0.139 s | 0.183 s (Rust) | 0.76 |
| zip | 100,000 entries, listed | 0.027 s | 0.008 s (Zig) | 3.38 |
| hash | 100 MB of a log, hashed | 0.049 s | 0.041 s (Zig) | 1.20 |
| hash | 10,000,000 hashes, chained | 0.331 s | 0.284 s (Zig) | 1.17 |
| hash | 921,952 lines, each signed | 0.138 s | 0.113 s (Zig) | 1.22 |
| checksum | 100 MB of a log, CRC-32 | 0.013 s | 0.010 s (Rust) | 1.30 |
| checksum | 100 MB of a log, Adler-32 | 0.024 s | 0.022 s (Rust) | 1.09 |
| checksum | 921,952 lines, each a CRC-32 | 0.044 s | 0.035 s (Rust) | 1.26 |

## Where the code is

| Folder | What is in it |
|---|---|
| [`interpreter/bench/`](../interpreter/bench) | The programs against C, `name.sg` and `name.c`, `run.py`, which measures them, and `checks_left.py`, which lists the bounds checks left in a release build by line of SG ([how](method.md#the-checks-left)) |
| [`trials/`](../trials/README.md) | The programs and the modules of `std` in SG, Rust and Zig, and `measure.py`, which measures them |

How to run them again is at the end of [How it is measured](method.md#running-them-again).
