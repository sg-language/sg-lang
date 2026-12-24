# public

Ten programs of a public benchmark, [Programming Language Benchmarks](https://programming-language-benchmarks.vercel.app/)
([repository](https://github.com/hanabi1224/Programming-Language-Benchmarks), commit `ad18b203dd1769724f4eea94fc3ac1e99f6593e0`),
most of which come from [The Computer Language Benchmarks Game](https://benchmarksgame-team.pages.debian.net/benchmarksgame/)
(choice 4060).

**Why:** we chose neither the problems nor the programs we are measured against. The Go and Rust programs are the site's,
not a character changed; only those of SG are ours.

| Program | What it does | Go | Rust |
|---|---|---|---|
| [binarytrees](binarytrees) | Builds and walks millions of small trees: the allocator | `1.go` | `5.rs` |
| [coro-prime-sieve](coro-prime-sieve) | Sifts the first 4,000 primes through a chain of 4,000 tasks: channels | `1.go` | `5.rs` |
| [fannkuch-redux](fannkuch-redux) | Flips the front of every order of ten numbers: small arrays | `3.go` | `1.rs` |
| [fasta](fasta) | Writes 25 MB of made-up DNA: numbers and output | `3.go` | `6.rs` |
| [knucleotide](knucleotide) | Counts short pieces in that DNA: maps | `7.go` | `8.rs` |
| [lru](lru) | A cache that lets go of what was not used longest: a map and a linked list | `3.go` | `1.rs` |
| [mandelbrot](mandelbrot) | Draws the set: floating point, eight points side by side | `1.go` | `8.rs` |
| [nbody](nbody) | Moves five bodies five million steps: floating point | `1.go` | `1.rs` |
| [nsieve](nsieve) | Crosses out what is not prime: a large list of `bool` | `1.go` | `1.rs` |
| [spectral-norm](spectral-norm) | Multiplies a matrix that is never stored: division | `1.go` | `7.rs` |

## How they were chosen

- **The problems** are those of the site that use what the [core](../core/README.md) is about, and its one of
  [tasks](../tasks/README.md), measured with that module. Its problems with JSON, regular expressions and HTTP are
  measured with the modules they belong to. Those that need numbers of any size or a curve SG has no library for are
  left out.
- **The programs** are the ones the site itself runs (`bench_go.yaml`, `bench_rust.yaml`) that are in safe code for the
  stable compiler, with no processor's own instructions and, where the site has such a one, on one core. Where that leaves
  several, the fastest was taken, found by running them against each other within their language before any program of SG
  had been timed: `binarytrees` 5 and 4 in 0.87 s, 3 in 0.96 s; `nbody` 1 in 0.13 s, 2 in 0.17 s; `spectral-norm` 7 in
  0.35 s, 2 in 0.41 s; `fasta` 6 in 0.10 s, 1c in 0.11 s, 1 in 0.15 s (Rust); `nsieve` 1 in 0.20 s, 2 in 0.53 s (Go).
  `coro-prime-sieve` joined on 23 December 2026 with the module of tasks: 5 in 0.27 s, 3-m in 0.42 s, 3 in 0.56 s, 4 in
  1.64 s, 1 in 2.92 s (Rust; medians of five).
- **The inputs** are the site's: its largest where that runs for no more than a few seconds. The second inputs are
  others of its own, but for `coro-prime-sieve`, which has 8000 (see [Changed since](#changed-since)).
- **The programs of SG** follow the steps of the Rust program in the same order.

## What to know before reading the tables

- `coro-prime-sieve` is the one that is meant for several cores, so Rust's program is the quickest of all five the site
  runs, whatever threads it takes. It keeps many cores busy for that, 3.9 s of the processor; `3.rs`, on one thread, takes
  0.56 s of both. When the last prime is written, Go's and Rust's programs end over the heads of their
  4,000 tasks. SG lets no task be cut off so, and its program waits until the chain has come to its end, which is in its
  time.
- Go's `fannkuch-redux`, `fasta` and `knucleotide` spread their work over several cores, and the site has no other. SG's and
  Rust's run on one. There the **time of the processor** is what compares them; on the clock Go is ahead by its cores.
- `lru`: Rust links its entries with counted pointers, SG by their places in a list, which **favours SG**: the list lies
  together in memory. Go's program is its library's `container/list`.
- `mandelbrot`, `spectral-norm`: Rust's programs use crates that hold four or eight numbers as one, SG's write the same
  steps as loops over an array.
- `mandelbrot` tells its picture by MD5. The library of SG has none, since nothing new should use it, so 60 of the
  program's lines are MD5. On Arm, Go rounds a multiplication and the addition after it once, as its language allows, and a
  few points of its picture differ: there its answer is not held to the others.
- The builds are ours, not the site's: each program is built as [everything here](../../benchmarks/method.md) is, and
  Rust's once more tuned as the site builds it, with full LTO and one codegen unit. The site's own numbers are of another
  machine and cannot be set beside ours.

## Licences

The programs of Go and Rust are not ours. Those of the site are under the MIT licence, and those from the Benchmarks Game
under its Revised BSD licence; both texts are in [LICENSES.md](LICENSES.md). `go.mod` and `Cargo.toml` are ours: they
name the program and the crates it uses.

## Running

```sh
python3 trials/measure.py public           # all ten, checked, then measured
python3 trials/measure.py public/nbody     # one
```

## Changed since

- **`coro-prime-sieve`** was added on 23 December 2026 (choice 4096), before SG's program had been measured. The
  programs of the core stayed as they were.
- Its second input is 8000 since 24 December 2026 (choice 4115). The 1000 it had was run while SG was being mended, which a
  second input never is.
