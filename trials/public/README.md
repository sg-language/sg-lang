# public

Thirteen programs of a public benchmark, [Programming Language Benchmarks](https://programming-language-benchmarks.vercel.app/)
([repository](https://github.com/hanabi1224/Programming-Language-Benchmarks), commit `ad18b203dd1769724f4eea94fc3ac1e99f6593e0`),
most of which come from [The Computer Language Benchmarks Game](https://benchmarksgame-team.pages.debian.net/benchmarksgame/)
(choices 4060, 4096, 4313, 4403).

**Why:** we chose neither the problems nor the programs we are measured against. The Go and Rust programs are the site's,
not a character changed; only those of SG are ours, and [one line left out](#what-to-know-before-reading-the-tables) of a second
build of Rust's `json-serde`.

| Program | What it does | Go | Rust |
|---|---|---|---|
| [binarytrees](binarytrees) | Builds and walks millions of small trees: the allocator | `1.go` | `5.rs` |
| [coro-prime-sieve](coro-prime-sieve) | Sifts the first 4,000 primes through a chain of 4,000 tasks: channels | `1.go` | `5.rs` |
| [fannkuch-redux](fannkuch-redux) | Flips the front of every order of ten numbers: small arrays | `3.go` | `1.rs` |
| [fasta](fasta) | Writes 25 MB of made-up DNA: numbers and output | `3.go` | `6.rs` |
| [http-server](http-server) | Answers 3,000 calls made at once, a number in JSON each: a server and a client of HTTP in one program | `1.go`, `2.go` | `1.rs`, `2.rs` |
| [json-serde](json-serde) | Reads a map of Canada in JSON sixteen times and writes it as one list: numbers with a fraction | `1.go` | `2.rs` |
| [knucleotide](knucleotide) | Counts short pieces in that DNA: maps | `7.go` | `8.rs` |
| [lru](lru) | A cache that lets go of what was not used longest: a map and a linked list | `3.go` | `1.rs` |
| [mandelbrot](mandelbrot) | Draws the set: floating point, eight points side by side | `1.go` | `8.rs` |
| [nbody](nbody) | Moves five bodies five million steps: floating point | `1.go` | `1.rs` |
| [nsieve](nsieve) | Crosses out what is not prime: a large list of `bool` | `1.go` | `1.rs` |
| [regex-redux](regex-redux) | Holds that DNA to fifteen patterns and replaces what six of them find | `3.go` | `7.rs` |
| [spectral-norm](spectral-norm) | Multiplies a matrix that is never stored: division | `1.go` | `7.rs` |

## How they were chosen

- **The problems** are those of the site that use what the [core](../core/README.md) is about, and its one of
  [tasks](../tasks/README.md), measured with that module, as are its two of [text and data](../std/README.md), `json-serde` and
  `regex-redux`, and its one of [the network](../std/network.md), `http-server`. Those that need numbers of any size or a
  curve SG has no library for are left out.
- **The programs** are the ones the site itself runs (`bench_go.yaml`, `bench_rust.yaml`) that are in safe code for the
  stable compiler, with no processor's own instructions and, where the site has such a one, on one core. Where that leaves
  several, the fastest was taken, found by running them against each other within their language before any program of SG
  had been timed: `binarytrees` 5 and 4 in 0.87 s, 3 in 0.96 s; `nbody` 1 in 0.13 s, 2 in 0.17 s; `spectral-norm` 7 in
  0.35 s, 2 in 0.41 s; `fasta` 6 in 0.10 s, 1c in 0.11 s, 1 in 0.15 s (Rust); `nsieve` 1 in 0.20 s, 2 in 0.53 s (Go).
  `coro-prime-sieve` joined on 23 December 2026 with the module of tasks: 5 in 0.27 s, 3-m in 0.42 s, 3 in 0.56 s, 4 in
  1.64 s, 1 in 2.92 s (Rust; medians of five). `json-serde` joined on 24 December 2026 with those of text and data: 2 and 3
  in 0.178 s, 1 in 0.256 s (Rust; medians of twenty). 3 keeps each text once in a pool, which changes nothing here, so 2,
  the plainer one, was taken; 4 and 5 read JSON with one processor's own instructions. Of `http-server` nothing was chosen: all
  four programs the site runs over HTTP/1.1 are here, Go's `1.go` on the server of its library and `2.go` on `fasthttp`, Rust's
  `1.rs` on axum and `2.rs` on warp, and SG is held to each.
- **The inputs** are the site's: its largest where that runs for no more than a few seconds. The second inputs are
  others of its own, but for `coro-prime-sieve`, which has 8000 (see [Changed since](#changed-since)). `canada.json` and
  `sample.json` are the site's files; the DNA is what `fasta` writes.
- **The programs of SG** follow the steps of the Rust program in the same order, but for one of `json-serde`, below.

## What to know before reading the tables

- `coro-prime-sieve` is the one that is meant for several cores, so Rust's program is the quickest of all five the site
  runs, whatever threads it takes. It keeps many cores busy for that, 3.9 s of the processor; `3.rs`, on one thread, takes
  0.56 s of both. When the last prime is written, Go's and Rust's programs end over the heads of their
  4,000 tasks. SG lets no task be cut off so, and its program waits until the chain has come to its end, which is in its
  time.
- Go's `fannkuch-redux`, `fasta` and `knucleotide` spread their work over several cores, and the site has no other. SG's and
  Rust's run on one. There the **time of the processor** is what compares them; on the clock Go is ahead by its cores.
- `json-serde`: **Rust makes a tree of the whole list before it writes it** (`json!(array)`), which nobody has to do and neither
  Go nor SG does. That would favour SG, so there is a second build, `Rust direct`, which is the site's program without that
  line, and SG is held to it too. It took 0.135 s where the site's took 0.178, and held 55 MB where the site's held 245.
- `json-serde`: Go reads every copy into the same variable, and its lists into the memory of the copy before. So its list
  holds one map fifteen times, where those of Rust and SG hold fifteen, which **favours Go** in memory and time.
- `json-serde` tells the 31 MB it writes by their MD5, which is part of its time. Go's MD5 is in assembly; SG's is 80 lines of the
  program, with the steps of the crate Rust's takes.
- `regex-redux`: Rust counts nine of the patterns and replaces the other five beside each other, on two cores
  (`rayon::join`), and so does SG (`Task.run`); the site has no other in Rust. Go does all of it on one. On the clock that
  favours Rust and SG; the **time of the processor** is what compares them with Go.
- `regex-redux`: Rust writes each replaced text into one of two buffers it keeps, Go and SG make a new text each time, as
  their libraries' `ReplaceAll` and `replaceAll` do. That favours Rust a little. Rust and Go read the DNA as bytes, SG as a
  text, whose UTF-8 it checks once.
- `lru`: Rust links its entries with counted pointers, SG by their places in a list, which **favours SG**: the list lies
  together in memory. Go's program is its library's `container/list`.
- `mandelbrot`, `spectral-norm`: Rust's programs use crates that hold four or eight numbers as one, SG's write the same
  steps as loops over an array.
- `mandelbrot` tells its picture by MD5. The library of SG has none, since nothing new should use it, so 60 of the
  program's lines are MD5. On Arm, Go rounds a multiplication and the addition after it once, as its language allows, and a
  few points of its picture differ: there its answer is not held to the others.
- `http-server`: **nearly each of the 3,000 calls opens a connection of its own** in every program, counted on Linux: 2,985 to 3,000 in
  SG's, some 3,000 in Go's and Rust's (Go with `fasthttp` had a run of 350). Each of the 3,000 tasks asks once, and a client opens a
  connection only where none is free. SG's client, which stops at 100 for a server when nothing is said, is told 3,000 so that it is held
  back no more than theirs.
- `http-server`: Go's programs and Rust's `2.rs` ask at `localhost`, which is `::1` first and refused there, so they try some 6,000 times for
  their 3,000. Rust's library lets 128 connections wait at a listener, and 500 to 2,800 times in a run one finds that full; what the
  system then sends again, up to some 180 times in a run, goes after a time of its own, which is on the clock and not in the **time of the
  processor**. They are the site's programs as they are.
- `http-server`: axum 0.6, warp 0.3 and hyper 0.14 are what the site's programs are written for. Newer ones are out, so this says nothing of
  what Rust's servers can do today.
- `http-server`: Go and Rust draw the port they listen at and begin to ask at once, again and again until the server is there. SG lets
  the system choose one and asks when it listens. When all is answered Go and Rust end over the heads of their connections.
  SG's program cuts its server and its connections off too, with no wait for requests that might still be on their way, and then
  waits until they have ended, which is in its time.
- The builds are ours, not the site's: each program is built as [everything here](../../benchmarks/method.md) is, and
  Rust's once more tuned as the site builds it, with full LTO and one codegen unit. The site's own numbers are of another
  machine and cannot be set beside ours.

## Licences

The programs of Go and Rust are not ours. Those of the site are under the MIT licence, and those from the Benchmarks Game
under its Revised BSD licence; both texts are in [LICENSES.md](LICENSES.md). `go.mod` and `Cargo.toml` are ours: they
name the program and the crates it uses.

## Running

```sh
python3 trials/measure.py public           # all thirteen, checked, then measured
python3 trials/measure.py public/nbody     # one
python3 trials/measure.py --linux public/http-server   # in the image `sg-server`, from any system
```

`http-server` is measured on Linux alone. The ports its programs draw lie among those Linux gives to connections, and a run leaves
3,000 of these taken for a minute: Go's then ends in a panic, and Rust's asks for ever. `--linux` moves the ports of connections out of the
way in a container of its own; on Linux itself it is run by itself, and `measure.py` says how to set the system for it. macOS has 16,384 ports for connections, which a few runs use
up, so there it is only checked.

## Changed since

- **`coro-prime-sieve`** was added on 23 December 2026 (choice 4096), before SG's program had been measured. The
  programs of the core stayed as they were.
- Its second input is 8000 since 24 December 2026 (choice 4115). The 1000 it had was run while SG was being mended, which a
  second input never is.
- **`json-serde` and `regex-redux`** were added on 24 December 2026 (choice 4313), before SG's programs had been measured.
- **`http-server`** was added on 27 December 2026 (choice 4403), before any of its programs had been measured. Since 2 January 2027
  SG's program does not wait for the orderly stop of its server (choice 4696); its second input had been measured by then.
