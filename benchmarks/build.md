# Building a program against Go and Rust

From a saved file to a program that answers: how long a build takes, on a machine that has nothing yet and after an edit, how large what it makes is, and how soon it is up. All 57 programs of the
trials that are written in SG, Go and Rust were built, and four of them were looked at more closely, with one of 146,000 lines beside them. [The trial](../trials/build.md) says why each case is there, what is done in it and whom that favours;
[How it is measured](method.md) has the rules.

The middle of the 57 programs (the geometric mean), on a server with x86-64 / on one with Arm:

| | SG | Go | Rust |
|---|---:|---:|---:|
| A release build from nothing, seconds | 1.71 / 1.45 | 5.29 / 4.65 | 4.01 / 4.30 |
| the time of all its processors | 4.91 / 4.06 | 15.7 / 12.9 | 9.35 / 9.47 |
| the memory it took, MB | 237 / 230 | 326 / 331 | 740 / 673 |
| The same on a machine that has built other programs | 1.72 / 1.43 | 0.34 / 0.32 | 4.07 / 4.37 |
| After an edit | 0.20 / 0.21 | 0.21 / 0.21 | 0.68 / 0.78 |
| the time of all its processors | 0.24 / 0.25 | 0.37 / 0.33 | 1.40 / 1.45 |
| the memory it took, MB | 74.8 / 74.9 | 95.7 / 95.6 | 298 / 270 |
| With nothing changed | 0.006 / 0.005 | 0.069 / 0.066 | 0.025 / 0.025 |
| The program, MB | 0.45 / 0.45 | 2.59 / 2.51 | 0.89 / 0.85 |
| the program packed with gzip, MB | 0.22 / 0.22 | 2.27 / 2.09 | 0.46 / 0.45 |

The machine that has built other programs has built three of the 57, which are left out of its row.

**In short.** On a machine that has nothing yet, as one that builds each push is, SG takes a third of Go's time and 0.3 to 0.4 of Rust's: it is not behind Go in 55 of the 57 programs, and not behind Rust in 46 and 49.
After an edit it takes as long as Go and 0.3 of Rust's time, and with nothing changed it is done before either. A program of SG is a sixth of Go's in size and half of Rust's. Go is ahead in three cases ([where SG is behind](#where-sg-is-behind)):
with the first build of a program on a machine that has built others, by far, since it keeps each package of its library compiled and SG compiles what a program uses of the library anew; with a service of 2,130 lines built from nothing; and, by far, with a program of 146,000 lines.

**Taken** on 31 December 2026, SG at `089cb4d1`. The machines are servers GitHub runs its jobs on, of 4 processors and 16 GB each, virtual and shared with others: Ubuntu 24.04, GCC 13.3.0, which compiles the C of SG.
Go is 1.27.4 and Rust 1.99.1. The 57 programs were built in five parts, each on a server of its own, so **a column is not one machine**: on x86-64 an AMD EPYC 9V74 and an Intel Xeon Platinum 8573C had two parts each
and an Intel Xeon 6975P-C one, and on Arm a Neoverse N2 had all five. The four below and the large one were built on an EPYC 7763 and a Neoverse N2.
Each of the 57 was built once from nothing and once after other programs, so a single one may be off by a tenth and now and then by more; after an edit and with nothing changed it was built three times, and the middle one counts.
The four below were built three times from nothing and five times after an edit.

## By kind

Seconds, SG / Go / Rust, and the size of the program without the names a debugger reads. On x86-64:

| Programs | From nothing | After other programs | After an edit | Nothing changed | The program, MB |
|---|---:|---:|---:|---:|---:|
| Programs of a public benchmark, 13 | 0.81 / 4.41 / 1.00 | 0.66 / 0.18 / 0.87 | 0.19 / 0.17 / 0.30 | 0.005 / 0.065 / 0.018 | 0.27 / 1.91 / 0.53 |
| One part of the library or of the language, 32 | 1.62 / 4.86 / 3.80 | 1.68 / 0.29 / 3.74 | 0.17 / 0.20 / 0.66 | 0.005 / 0.067 / 0.023 | 0.42 / 2.31 / 0.79 |
| Tools and services that use several parts of the library, 11 | 3.91 / 7.84 / 18.6 | 3.87 / 0.82 / 18.6 | 0.33 / 0.30 / 1.58 | 0.007 / 0.080 / 0.044 | 0.80 / 4.52 / 1.92 |
| The shop, 1 | 18.2 / 11.6 / 70.4 | 17.7 / 4.48 / 70.4 | 1.15 / 0.80 / 11.8 | 0.011 / 0.077 / 0.097 | 5.15 / 12.4 / 10.5 |

On Arm:

| Programs | From nothing | After other programs | After an edit | Nothing changed | The program, MB |
|---|---:|---:|---:|---:|---:|
| Programs of a public benchmark, 13 | 0.72 / 3.91 / 1.18 | 0.57 / 0.17 / 1.02 | 0.21 / 0.16 / 0.37 | 0.005 / 0.061 / 0.018 | 0.29 / 1.88 / 0.52 |
| One part of the library or of the language, 32 | 1.40 / 4.39 / 4.28 | 1.42 / 0.28 / 4.25 | 0.18 / 0.20 / 0.76 | 0.005 / 0.065 / 0.023 | 0.43 / 2.24 / 0.76 |
| Tools and services that use several parts of the library, 11 | 2.93 / 6.20 / 15.6 | 2.91 / 0.73 / 15.6 | 0.32 / 0.28 / 1.55 | 0.006 / 0.073 / 0.042 | 0.73 / 4.28 / 1.70 |
| The shop, 1 | 17.3 / 12.2 / 75.7 | 17.4 / 4.95 / 75.7 | 1.44 / 0.97 / 14.5 | 0.012 / 0.094 / 0.12 | 4.13 / 11.5 / 8.99 |

- **From nothing** SG compiles the functions the program uses of its library, and Go the packages; Rust's library comes compiled. So Rust is ahead with a program of a few lines that uses little of the library, and far behind with one that takes in packages, which Cargo compiles.
- **After other programs**: the machine has built a program of 30 lines, a tool and a small server before. Go has the packages those three use by then, and compiles what this program is the first to use. SG has their units, and hardly one of them fits: a unit of the library holds the functions one program uses of a module. Of the 294 units of seven other programs two were there. So it takes as long as from nothing.
- **After an edit** SG compiles the units the edit changed, mostly one, and links. Go compiles the package and links; Rust compiles the program, and what of its packages is generic with it.
- **Nothing changed**: each of the three sees it and stops. SG [reads the sources](../design/decisions/2026-12-31.md#a-build-with-nothing-changed-ends-once-it-has-read-the-sources) for it, Go and Cargo look at the times and sums of the files.

## Four programs, more closely

x86-64 / Arm. [The trial](../trials/build.md#the-programs) says what each is. "Without optimising" is what each language makes while one writes: `sg build`, `go build`, `cargo build`. The last way is with no build at all where a language has it: `sg web.sg`, `go run .`, `cargo run`.

**`nsieve`**, 24 lines of a public benchmark, nothing but the language:

| | SG | Go | Rust |
|---|---:|---:|---:|
| From nothing, seconds | 0.50 / 0.36 | 5.08 / 3.65 | 0.16 / 0.19 |
| the time of all its processors | 1.06 / 0.73 | 13.8 / 9.45 | 0.17 / 0.20 |
| the memory it took, MB | 142 / 137 | 293 / 306 | 218 / 174 |
| After an edit, seconds | 0.22 / 0.20 | 0.18 / 0.15 | 0.15 / 0.17 |
| the same without optimising | 0.09 / 0.08 | 0.18 / 0.15 | 0.10 / 0.18 |
| From an edit to the first answer, started as one does while writing | 0.37 / 0.36 | 0.13 / 0.11 | 0.12 / 0.19 |
| The program, MB | 0.18 / 0.20 | 1.54 / 1.55 | 0.34 / 0.33 |
| packed, MB | 0.09 / 0.10 | 1.44 / 1.33 | 0.19 / 0.18 |

**`backup`**, a tool of 190 lines that uses gzip, hashes, JSON and a log:

| | SG | Go | Rust |
|---|---:|---:|---:|
| From nothing, seconds | 4.34 / 2.83 | 7.37 / 4.89 | 11.9 / 9.36 |
| the time of all its processors | 15.0 / 9.64 | 21.2 / 14.0 | 38.7 / 29.2 |
| the memory it took, MB | 329 / 315 | 297 / 311 | 1,215 / 1,130 |
| After an edit, seconds | 0.65 / 0.60 | 0.28 / 0.23 | 1.17 / 1.07 |
| the same without optimising | 0.30 / 0.23 | 0.28 / 0.23 | 0.43 / 0.67 |
| From an edit to the first answer, started as one does while writing | 1.89 / 1.69 | 0.20 / 0.17 | 0.46 / 0.70 |
| The program, MB | 0.58 / 0.59 | 3.24 / 3.04 | 0.82 / 0.79 |
| packed, MB | 0.31 / 0.32 | 2.82 / 2.57 | 0.45 / 0.45 |

**`web`**, a server of 300 lines over HTTP/1.1, HTTP/2 and TLS. Rust's have the profile their entries of HttpArena have, whole-program optimisation, with which SG's speed is compared as well:

| | SG | SG --static | Go net/http | Go fasthttp | Rust hyper | Rust hyper, musl | Rust actix-web |
|---|---:|---:|---:|---:|---:|---:|---:|
| From nothing, seconds | 13.8 / 8.71 | 15.7 / 9.64 | 13.6 / 8.86 | 17.2 / 11.1 | 75.4 / 63.3 | 73.8 / 63.3 | 79.7 / 59.8 |
| the time of all its processors | 50.9 / 31.9 | 58.3 / 36.4 | 43.1 / 26.8 | 57.5 / 35.8 | 180 / 133 | 174 / 132 | 261 / 187 |
| the memory it took, MB | 629 / 582 | 666 / 575 | 381 / 375 | 484 / 514 | 1,291 / 1,216 | 1,272 / 1,218 | 1,400 / 1,319 |
| After an edit, seconds | 0.73 / 0.58 | 0.70 / 0.57 | 0.48 / 0.40 | 0.48 / 0.41 | 22.3 / 23.1 | 22.3 / 23.0 | 14.4 / 12.1 |
| the same without optimising | 0.86 / 0.67 | 0.85 / 0.66 | 0.49 / 0.40 | 0.51 / 0.41 | 1.71 / 2.69 | 2.68 / 2.65 | 2.06 / 3.49 |
| From an edit to the first answer, started as one does while writing | 0.33 / 0.26 | 0.30 / 0.24 | 0.35 / 0.30 | 0.36 / 0.32 | 1.76 / 2.78 | 2.66 / 2.71 | 2.02 / 3.58 |
| The program, MB | 2.64 / 2.10 | 2.78 / 2.23 | 7.31 / 6.74 | 7.39 / 6.82 | 5.37 / 4.21 | 5.51 / 4.14 | 5.95 / 4.80 |
| packed, MB | 1.25 / 1.06 | 1.34 / 1.16 | 5.93 / 5.39 | 6.03 / 5.49 | 2.33 / 2.19 | 2.43 / 2.25 | 2.70 / 2.61 |

Started with `sg web.sg` it answers a quarter to a third of a second after an edit, as soon as Go's with `go run .`. `sg build --static` takes one to two seconds longer from nothing: the allocator `sg` brings ready is made for glibc,
and one for musl is compiled with the first program.

**`shop`**, a service of 2,130 lines with 50 endpoints on PostgreSQL:

| | SG | Go | Rust |
|---|---:|---:|---:|
| From nothing, seconds | 27.6 / 17.8 | 19.0 / 12.2 | 104 / 77.3 |
| the time of all its processors | 102 / 66.4 | 63.2 / 39.1 | 365 / 262 |
| the memory it took, MB | 674 / 643 | 607 / 596 | 1,286 / 1,143 |
| After an edit, seconds | 1.62 / 1.29 | 1.25 / 0.94 | 16.4 / 14.2 |
| the same without optimising | 1.71 / 1.35 | 1.27 / 0.93 | 6.92 / 8.85 |
| The program, MB | 5.15 / 4.13 | 12.4 / 11.5 | 10.5 / 8.99 |
| packed, MB | 2.10 / 1.82 | 8.92 / 8.14 | 4.73 / 4.70 |

### `web` on its way up

| | SG | SG --static | Go net/http | Go fasthttp | Rust hyper | Rust hyper, musl | Rust actix-web |
|---|---:|---:|---:|---:|---:|---:|---:|
| Started, until the first answer, ms | 2.44 / 1.99 | 1.74 / 1.43 | 3.43 / 2.61 | 3.62 / 2.64 | 2.09 / 1.82 | 1.47 / 1.47 | 4.36 / 3.52 |
| the same with its files no longer in memory, ms | 12.6 / 10.2 | 10.1 / 7.26 | 19.2 / 17.1 | 20.5 / 17.8 | 12.8 / 11.4 | 10.7 / 8.94 | 16.2 / 13.7 |
| The memory it holds then, MB | 6.05 / 5.48 | 3.08 / 2.97 | 5.99 / 5.91 | 6.91 / 6.94 | 4.56 / 3.82 | 2.41 / 2.30 | 22.2 / 19.6 |
| of it its own alone, MB | 0.61 / 0.62 | 0.49 / 0.48 | 1.11 / 1.09 | 1.61 / 1.67 | 0.56 / 0.50 | 0.45 / 0.27 | 15.1 / 13.0 |
| The image, MB | 30.6 / 40.7 | 3.04 / 2.55 | 10.7 / 9.90 | 10.9 / 10.1 | 33.9 / 43.6 | 6.30 / 5.24 | 34.9 / 44.7 |
| the image packed, MB | 12.0 / 12.1 | 1.34 / 1.16 | 5.93 / 5.39 | 6.03 / 5.49 | 13.1 / 13.3 | 2.43 / 2.25 | 13.5 / 13.7 |
| From `docker run` to the first answer, ms | 110 / 84.9 | 110 / 81.5 | 107 / 79.9 | 107 / 79.7 | 107 / 82.9 | 104 / 83.5 | 112 / 85.6 |

The image is the program on a base: nothing for Go, which needs nothing beside its program, and `distroless/cc`, which has the library of C, for Rust and SG. That base is 28 of the 30.6 MB of SG's image on x86-64.
`sg build --static` and Cargo's target for musl put the library of C into the program, and that one stands on nothing too: it is then the smallest image of all, 0.28 and 0.26 of the size of Go's, and starts sooner for it, since no loader looks for libraries first.
On Arm a program is laid out for pages of 64 KB by the linker of Linux, so the same code takes more room in its file there; packed it does not.

## A program of 146,000 lines

[Written by a program](../trials/build.md#a-large-program), 100 files of 100 functions each, the same in each language; so it shows how the time of a build grows, and not what a program of that size takes:

| | SG | Go | Rust |
|---|---:|---:|---:|
| From nothing, seconds | 250 / 145 | 12.4 / 8.12 | 123 / 92.3 |
| the time of all its processors | 935 / 554 | 40.7 / 26.2 | 400 / 288 |
| the memory it took, MB | 769 / 763 | 292 / 314 | 2,170 / 2,149 |
| After an edit, seconds | 3.33 / 2.80 | 0.42 / 0.35 | 124 / 92.7 |
| the same without optimising | 3.99 / 3.48 | 0.42 / 0.35 | 33.3 / 34.4 |
| The program, MB | 21.4 / 19.8 | 6.75 / 6.40 | 12.4 / 10.7 |
| packed, MB | 2.51 / 2.33 | 3.19 / 2.99 | 1.37 / 1.20 |

## Where SG is behind

| Case | What is seen | Why | What is done about it |
|---|---|---|---|
| The first build of a program on a machine that has built others | 5.1 times Go on x86-64 and 4.4 on Arm, 1.72 s against 0.34 and 1.43 against 0.32; 0.4 and 0.3 of Rust | Go compiles each package of its library once, whole, for the first program that uses it, and Rust's library comes compiled. SG compiles the functions a program uses of its library, in units that no other program has | Open: the library is to come compiled. [Function by function](../design/decisions/2026-12-31.md#an-edit-waits-for-less-of-a-program) the programs were 3% slower for it, so it would have to come in whole modules |
| A service of 2,130 lines from nothing, beside Go | The shop takes 1.5 times as long on both machines, 27.6 s against 19.0 and 17.8 against 12.2; it takes 0.3 and 0.2 of Rust's time | The C compiler does more to each function than Go's, and takes longer for it. In a small program that weighs less than the packages of the library, which Go compiles whole | Open |
| After an edit, some programs beside Go | The middle program takes as long as in Go, but 13 of the 57 take 1.4 times as long or more on x86-64, and 12 on Arm: `json` 0.59 s against 0.16 on x86-64 and 0.96 against 0.20 on Arm, the server of HTTP of the public benchmark 0.82 against 0.29 and 0.97 against 0.35, `kv` 0.38 against 0.15 and 0.56 against 0.19, the shop 1.15 against 0.80 and 1.44 against 0.97 | The edit is in a function that goes round a loop, most often `main`. So that a loop is as quick as in one text, its unit has the bodies of what it calls in the library as well, and the C compiler takes longest over loops: that one unit was 416 of the 507 ms of `json` and 259 of the 324 of `kv` in a container on Arm. For the servers and the shop most of it is `sg` itself, which checks the whole program again: 225 of 324 ms for `web` there, and 430 of 670 for the shop | Open |
| A program of 146,000 lines | From nothing 20 times Go's time and twice Rust's on x86-64, 250 s against 12.4 and 123; 18 and 1.6 times on Arm, 145 s against 8.1 and 92. After an edit 8 times Go's on both, 3.3 s against 0.42 and 2.8 against 0.35 | One function in five sorts by an order of its own, and the C compiler is given the parts of a sort that go over the items for each of them, with that order written into them: 0.2 to 0.3 s of a processor for each, 2,000 times, seven tenths of the time in all. Rust makes a copy for each as well; Go calls the order from one sort for all. The programs above have one such sort or none. After an edit it is `sg` that checks 146,000 lines again, and the linker | Open |
| `backup` started with no build | 1.89 s against 0.20 of Go and 0.46 of Rust on x86-64, 1.69 against 0.17 and 0.70 on Arm | `sg main.sg` interprets the program, and here it packs a file: compiled code does that some ten times as fast | Kept: a program with much to compute is built |

## Running it again

```sh
python3 trials/build.py --every --rounds 1
python3 trials/build.py nsieve backup web shop
python3 trials/build.py large --cases clean,edit,dev,size
```

The first takes some 40 minutes on one such server, and `--part 1/5` to `--part 5/5` part it among five; the second as long, with Docker for the images; the third half an hour.
