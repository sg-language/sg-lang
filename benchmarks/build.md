# Building a program against Go and Rust

From a saved file to a program that answers: how long a build takes, on a machine that has nothing yet and after an edit, how large what it makes is, and how soon it is up. All 57 programs of the
trials that are written in SG, Go and Rust were built, and four of them were looked at more closely, with one of 146,000 lines beside them. [The trial](../trials/build.md) says why each case is there, what is done in it and whom that favours;
[How it is measured](method.md) has the rules.

The middle of the 57 programs (the geometric mean), on a server with x86-64 / on one with Arm:

| | SG | Go | Rust |
|---|---:|---:|---:|
| A release build from nothing, seconds | 3.41 / 2.74 | 5.60 / 4.66 | 4.10 / 4.31 |
| the time of all its processors | 11.7 / 9.37 | 16.3 / 12.9 | 9.53 / 9.48 |
| the memory it took, MB | 305 / 310 | 327 / 330 | 736 / 672 |
| The same on a machine that has built other programs | 1.80 / 1.57 | 0.41 / 0.38 | 4.10 / 4.31 |
| After an edit | 0.33 / 0.35 | 0.23 / 0.21 | 0.69 / 0.78 |
| the time of all its processors | 0.35 / 0.36 | 0.39 / 0.33 | 1.39 / 1.46 |
| With nothing changed | 0.20 / 0.19 | 0.08 / 0.07 | 0.03 / 0.03 |
| The program, MB | 0.44 / 0.45 | 2.59 / 2.51 | 0.89 / 0.85 |
| the program packed with gzip, MB | 0.22 / 0.22 | 2.27 / 2.09 | 0.46 / 0.45 |

**In short.** On a machine that has nothing yet, as one that builds each push is, SG takes 0.6 of Go's time and 0.6 to 0.8 of Rust's: it is not behind Go in 54 and 55 of the 57 programs, and not behind Rust in 35 and 43.
After an edit it takes half of Rust's time, and one and a half times Go's. A program of SG is a sixth of Go's in size and half of Rust's. Go is far ahead on a machine that has built other programs before:
it keeps its whole library compiled, and SG only what those programs used ([where SG is behind](#where-sg-is-behind)).

**Taken** on 31 December 2026, SG at `e604102c`. The machines are servers GitHub runs its jobs on, of 4 processors and 16 GB each, virtual and shared with others: Ubuntu 24.04, GCC 13.3.0, which compiles the C of SG.
Go is 1.27.4 and Rust 1.99.1. The 57 programs were built in five parts, each on a server of its own, so **a column is not one machine**: on x86-64 an AMD EPYC 9V74 had two parts,
an EPYC 7763, an EPYC 9V45 and an Intel Xeon Platinum 8573C one each, and on Arm a Neoverse N2 had all five. The four below were built on an EPYC 7763 and a Neoverse N2, the large one on an Intel Xeon 6975P-C and a Neoverse N2.
Each was built once for each case (`--rounds 1`), so a single program may be off by a tenth; the four below were built three times from nothing and five times after an edit, and the middle one is shown.

## By kind

Seconds, SG / Go / Rust, and the size of the program without the names a debugger reads. On x86-64:

| Programs | From nothing | After other programs | After an edit | Nothing changed | The program, MB |
|---|---:|---:|---:|---:|---:|
| Programs of a public benchmark, 13 | 2.48 / 4.71 / 1.05 | 0.91 / 0.32 / 1.05 | 0.32 / 0.18 / 0.31 | 0.12 / 0.07 / 0.02 | 0.27 / 1.91 / 0.53 |
| One part of the library or of the language, 32 | 3.24 / 5.25 / 3.96 | 1.74 / 0.33 / 3.96 | 0.27 / 0.22 / 0.67 | 0.18 / 0.07 / 0.02 | 0.41 / 2.31 / 0.79 |
| Tools and services that use several parts of the library, 11 | 4.82 / 7.54 / 17.0 | 3.52 / 0.81 / 17.0 | 0.56 / 0.30 / 1.41 | 0.36 / 0.08 / 0.04 | 0.80 / 4.52 / 1.92 |
| The shop, 1 | 25.3 / 16.5 / 96.2 | 23.1 / 5.93 / 96.2 | 2.18 / 1.07 / 15.8 | 1.88 / 0.10 / 0.13 | 5.03 / 12.4 / 10.5 |

On Arm:

| Programs | From nothing | After other programs | After an edit | Nothing changed | The program, MB |
|---|---:|---:|---:|---:|---:|
| Programs of a public benchmark, 13 | 1.98 / 3.92 / 1.19 | 0.84 / 0.29 / 1.19 | 0.35 / 0.16 / 0.37 | 0.13 / 0.06 / 0.02 | 0.28 / 1.88 / 0.52 |
| One part of the library or of the language, 32 | 2.56 / 4.38 / 4.25 | 1.49 / 0.31 / 4.25 | 0.28 / 0.20 / 0.76 | 0.18 / 0.06 / 0.02 | 0.42 / 2.24 / 0.76 |
| Tools and services that use several parts of the library, 11 | 4.13 / 6.34 / 15.9 | 3.11 / 0.74 / 15.9 | 0.59 / 0.29 / 1.59 | 0.35 / 0.07 / 0.04 | 0.73 / 4.28 / 1.70 |
| The shop, 1 | 16.6 / 11.3 / 71.3 | 15.9 / 4.42 / 71.3 | 1.94 / 0.86 / 13.3 | 1.63 / 0.09 / 0.11 | 4.00 / 11.5 / 8.99 |

- **From nothing** SG compiles the allocator it carries and what the program uses of its library, Go what the program uses of its library; Rust's library comes compiled. So Rust is ahead with a program of a few lines, and far behind with
  one that takes in packages, which Cargo compiles.
- **After other programs**: the machine has built a program of 30 lines, a tool and a small server before. Go has all of its library by then. SG has the parts those three use, and compiles what this one is the first to use.
- **After an edit** SG compiles the units the edit changed, mostly one, and links. Go compiles the package and links; Rust compiles the program, and what of its packages is generic with it.
- **Nothing changed**: Go and Cargo look at the times and sums of the files and stop. SG checks the program again and writes its C before it sees that each unit is there. That is a fifth of a second for most, and almost two for the shop.

## Four programs, more closely

x86-64 / Arm. [The trial](../trials/build.md#the-programs) says what each is. "Without optimising" is what each language makes while one writes: `sg build`, `go build`, `cargo build`. The last way is with no build at all where a language has it: `sg web.sg`, `go run .`, `cargo run`.

**`nsieve`**, 24 lines of a public benchmark, nothing but the language:

| | SG | Go | Rust |
|---|---:|---:|---:|
| From nothing, seconds | 2.39 / 1.37 | 5.04 / 3.31 | 0.16 / 0.18 |
| the time of all its processors | 7.14 / 4.61 | 13.6 / 8.58 | 0.17 / 0.19 |
| the memory it took, MB | 234 / 263 | 292 / 294 | 219 / 186 |
| After an edit, seconds | 0.31 / 0.28 | 0.19 / 0.14 | 0.14 / 0.16 |
| the same without optimising | 0.12 / 0.10 | 0.18 / 0.14 | 0.10 / 0.17 |
| From an edit to the first answer, started as one does while writing | 0.38 / 0.36 | 0.12 / 0.10 | 0.12 / 0.18 |
| The program, MB | 0.18 / 0.20 | 1.54 / 1.55 | 0.34 / 0.33 |
| packed, MB | 0.09 / 0.10 | 1.44 / 1.33 | 0.19 / 0.18 |

**`backup`**, a tool of 190 lines that uses gzip, hashes, JSON and a log:

| | SG | Go | Rust |
|---|---:|---:|---:|
| From nothing, seconds | 5.92 / 3.51 | 7.20 / 4.54 | 11.7 / 8.72 |
| the time of all its processors | 21.2 / 13.0 | 21.4 / 13.0 | 38.4 / 27.3 |
| the memory it took, MB | 332 / 365 | 302 / 307 | 1,206 / 1,160 |
| After an edit, seconds | 1.47 / 1.37 | 0.27 / 0.21 | 1.16 / 1.00 |
| the same without optimising | 0.52 / 0.40 | 0.28 / 0.22 | 0.43 / 0.68 |
| From an edit to the first answer, started as one does while writing | 2.02 / 1.80 | 0.20 / 0.17 | 0.46 / 0.71 |
| The program, MB | 0.57 / 0.59 | 3.24 / 3.04 | 0.82 / 0.79 |
| packed, MB | 0.31 / 0.31 | 2.82 / 2.57 | 0.45 / 0.45 |

**`web`**, a server of 300 lines over HTTP/1.1, HTTP/2 and TLS. Rust's have the profile their entries of HttpArena have, whole-program optimisation, with which SG's speed is compared as well:

| | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web |
|---|---:|---:|---:|---:|---:|
| From nothing, seconds | 14.5 / 8.65 | 13.4 / 8.18 | 17.3 / 10.3 | 75.2 / 59.9 | 80.7 / 56.3 |
| the time of all its processors | 52.9 / 32.0 | 42.9 / 25.1 | 57.5 / 33.4 | 180 / 125 | 265 / 177 |
| the memory it took, MB | 565 / 517 | 403 / 381 | 492 / 469 | 1,275 / 1,217 | 1,378 / 1,320 |
| After an edit, seconds | 1.21 / 0.92 | 0.48 / 0.36 | 0.50 / 0.38 | 22.0 / 21.1 | 14.4 / 11.1 |
| the same without optimising | 1.15 / 0.89 | 0.47 / 0.35 | 0.49 / 0.37 | 1.65 / 2.47 | 1.98 / 3.14 |
| From an edit to the first answer, started as one does while writing | 1.62 / 1.67 | 0.35 / 0.26 | 0.37 / 0.28 | 1.77 / 2.43 | 2.15 / 3.15 |
| The program, MB | 2.55 / 1.97 | 7.31 / 6.74 | 7.39 / 6.82 | 5.37 / 4.21 | 5.95 / 4.80 |
| packed, MB | 1.20 / 1.03 | 5.93 / 5.39 | 6.03 / 5.49 | 2.33 / 2.19 | 2.70 / 2.61 |

**`shop`**, a service of 2,130 lines with 50 endpoints on PostgreSQL:

| | SG | Go | Rust |
|---|---:|---:|---:|
| From nothing, seconds | 27.4 / 16.6 | 18.9 / 11.2 | 104 / 69.9 |
| the time of all its processors | 99.8 / 60.9 | 62.0 / 36.0 | 364 / 237 |
| the memory it took, MB | 679 / 638 | 599 / 555 | 1,299 / 1,136 |
| After an edit, seconds | 2.31 / 1.78 | 1.18 / 0.85 | 15.9 / 12.8 |
| the same without optimising | 2.50 / 2.00 | 1.18 / 0.87 | 6.44 / 8.27 |
| The program, MB | 5.03 / 4.00 | 12.4 / 11.5 | 10.5 / 8.99 |
| packed, MB | 2.06 / 1.75 | 8.92 / 8.14 | 4.73 / 4.70 |

### `web` on its way up

| | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web |
|---|---:|---:|---:|---:|---:|
| Started, until the first answer, ms | 2.35 / 1.62 | 3.16 / 2.13 | 3.39 / 2.36 | 2.00 / 1.62 | 4.17 / 3.09 |
| the same with its files no longer in memory, ms | 12.3 / 9.77 | 18.8 / 18.5 | 19.2 / 18.9 | 12.9 / 12.6 | 16.2 / 15.0 |
| The memory it holds then, MB | 5.98 / 5.41 | 6.12 / 5.95 | 6.87 / 6.91 | 4.60 / 3.81 | 22.3 / 19.6 |
| of it its own alone, MB | 0.62 / 0.63 | 1.11 / 1.09 | 1.57 / 1.62 | 0.56 / 0.50 | 15.1 / 13.0 |
| The image, MB | 30.5 / 40.5 | 10.7 / 9.90 | 10.9 / 10.1 | 33.9 / 43.6 | 34.9 / 44.7 |
| the image packed, MB | 12.0 / 12.1 | 5.93 / 5.39 | 6.03 / 5.49 | 13.1 / 13.3 | 13.5 / 13.7 |
| From `docker run` to the first answer, ms | 106 / 76.1 | 105 / 76.4 | 106 / 75.4 | 105 / 75.1 | 108 / 80.3 |

The image is the program on a base: nothing for Go, which needs nothing beside its program, and `distroless/cc`, which has the library of C, for Rust and SG. That base is 28 of the 30.5 MB of SG's image on x86-64.
`sg build --static` and Cargo's target for musl put the library of C into the program, and that one stands on nothing too: it is then the smallest image of all, @@TIMES@@ of Go's, and starts sooner for it, since no loader looks for libraries first.
On Arm a program is laid out for pages of 64 KB by the linker of Linux, so the same code takes more room in its file there; packed it does not.

## A program of 146,000 lines

[Written by a program](../trials/build.md#a-large-program), 100 files of 100 functions each, the same in each language; so it shows how the time of a build grows, and not what a program of that size takes:

| | SG | SG one text | Go | Rust |
|---|---:|---:|---:|---:|
| From nothing, seconds | 218 / 181 | 620 / 765 | 7.68 / 7.65 | 93.7 / 85.8 |
| the time of all its processors | 846 / 695 | 622 / 766 | 26.1 / 24.5 | 312 / 268 |
| the memory it took, MB | 855 / 843 | 4,067 / 4,009 | 298 / 310 | 2,173 / 2,146 |
| After an edit, seconds | 3.35 / 4.26 | 571 / 735 | 0.27 / 0.33 | 91.9 / 86.9 |
| the same without optimising | 4.00 / 5.58 | 4.03 / 5.64 | 0.27 / 0.34 | 23.8 / 33.2 |
| The program, MB | 24.8 / 21.2 | 20.2 / 17.5 | 6.75 / 6.40 | 12.4 / 10.7 |
| packed, MB | 2.78 / 2.52 | 1.21 / 1.74 | 3.19 / 2.99 | 1.37 / 1.20 |

"SG one text" is how SG built before it [parted a program into units](../design/decisions/2026-12-31.md#a-program-is-compiled-in-units-that-are-kept): the C compiler had the whole of it at once, on one processor, after every edit.

## Where SG is behind

| Case | What is seen | Why | What is done about it |
|---|---|---|---|
| A machine that has built other programs | 4.4 times Go on x86-64 and 4.2 on Arm, 1.80 s against 0.41 and 1.57 against 0.38; 0.4 of Rust | Go's library is compiled once, whole, in the first build that uses it, and Rust's comes compiled. SG compiles the parts a program is the first to use | Open: the library is to come compiled for the usual flags, so that no program waits for it |
| Nothing changed | 0.20 s against 0.08 of Go and 0.03 of Rust; the shop 1.88 against 0.10 and 0.13 | SG has no list of the files a program was made of. It reads, checks and writes C, and only then finds every unit in its cache | Open: the sums of all that went into a program kept beside it |
| After an edit, beside Go | 1.5 times Go on x86-64 and 1.7 on Arm, 0.33 s against 0.23 and 0.35 against 0.21; the shop 2.18 against 1.07 | The C compiler takes longer for one unit than Go for one package, and the rest is `sg` itself, which checks the whole program again | Open |
| A program of 146,000 lines, from nothing | 28 times Go's time and 2.3 times Rust's on x86-64, 218 s against 7.7 and 94; 24 and 2.1 times on Arm, 181 s against 7.7 and 86 | One function in five sorts by an order of its own, and for each the C compiler is given the whole sort, with that order written into it: 7 KB of code and a sixth of a second, 2,000 times, three quarters of the time in all. Rust makes a copy for each as well; Go calls the order from one sort for all. The programs above have one such sort or none | Open: a copy that holds only what a sort is mostly in |
| `backup` started with no build | 2.02 s against 0.20 of Go and 0.46 of Rust on x86-64 | `sg main.sg` interprets the program, and here it packs a file: compiled code does that some ten times as fast | Kept: a program with much to compute is built |

## Running it again

```sh
python3 trials/build.py --every --rounds 1
python3 trials/build.py nsieve backup web shop
python3 trials/build.py large --cases clean,edit,dev,size
```

The first takes an hour and a half on one such server, and `--part 1/5` to `--part 5/5` part it among five; the second three quarters of an hour, with Docker for the images; the third two hours, most of it for the build in one text (`--sg "SG one text=,,-v"`), which was added here.
