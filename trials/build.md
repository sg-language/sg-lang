# From a saved file to the first answer

What it costs to build a program and to have it answer, in SG, Go and Rust (choice 4560): how long a build takes, on an empty machine and after an edit, how large what it
makes is, and how long the program and its container take until the first request is answered. [`build.py`](build.py) builds, starts and asks, and makes the tables. How anything
here is measured is in [How it is measured](../benchmarks/method.md).

A service is written once and built and started many times: at each push by a machine that keeps nothing, at each edit by the one who writes it, and at each deployment, restart
and scale-up by whatever runs its containers. None of that shows in how many requests it answers a second.

## The programs

All of them were there before this page, each the same work in the three languages, so none was written with its build in mind.

| Program | What it is | Lines in SG, Go and Rust | Why it is here |
|---|---|---:|---|
| `nsieve` | [A program of a public benchmark](public/README.md): primes crossed out in a list | 24, 31, 25 | What the language itself costs when the program is next to nothing |
| `backup` | [A large file put away in compressed parts](std/system.md), with a manifest and a log | 190, 281, 188 | A tool of the command line that takes a handful of libraries: gzip, SHA-256, CRC-32, JSON, a log |
| `web` | [A server of HTTP](server/web/README.md) over HTTP/1.1, HTTP/2 and TLS, with JSON, forms and a log | 300, 301, 358 | A small service, most of whose code is its library's. Two servers in Go and two in Rust, those of its page |
| `shop` | [A shop with 50 endpoints](shop/README.md) on PostgreSQL | 2,130, 2,669, 2,526 | A service of the size people have, whose own code is as much to compile as a part of its libraries |

## The cases

| Case | What is done | Why it is here |
|---|---|---|
| `clean` | A release build with nothing kept from an earlier one. What the program needs from the network was fetched before | A machine that builds each push from nothing, and `docker build` when a line of the source has changed: its layer starts with an empty cache |
| `edit` | One number in the program changed, and the release build again with all it kept | Who measures, or ships by hand, and a machine that keeps the caches of its builds |
| `dev` | One number changed, and the build again that the language makes without optimising | What an editor's "build" does, all day |
| `run` | One number changed, and the time until the program has answered (`web`) or ended (`nsieve` and `backup`, with little to do), started as one does while writing: `sg web.sg`, `go run .`, `cargo run` | The wait that whoever writes a program feels most often. SG interprets it and compiles nothing; what that costs while it runs is another matter |
| `size` | The bytes of the program, without the names a debugger reads, and packed with gzip | What is copied to the machine that runs it |
| `start` | The program started, 20 times, until `GET /ping` is answered with 200 | A restart after a failure, a function started for one request, a service scaled up. Its files are in memory |
| `cold` | The same after the system forgot all files it had in memory | The first start on a machine that has just fetched the image |
| `idle` | The memory a second after the first answer, and the threads | How many services one machine holds: most of them have nothing to do most of the time |
| `image` | An image with the program alone on a base, its size packed and unpacked, and the time from `docker run` to the first answer | What a deployment moves and waits for |

`start` to `image` ask `web` alone: the other three have no server, or need a database first.

## A large program

No program of the trials is larger than 2,700 lines, and what a compiler does again after every edit shows only once a program has grown. `python3 trials/build.py large` builds one that
[`large.py`](large.py) writes: 100 files of 100 functions each, 146,000 lines in each of the three languages, for `clean`, `edit`, `dev` and `size`. Nobody wrote it, so what it shows is how the time of a build grows
and not what a program of that size takes: all functions are of five kinds (a loop over records, a text put together, something made that may fail, a count in a map, a sort by a function), and
none awaits, is generic or uses a library beside the standard one. In Go each file is a package, as a program of that size is parted there; in Rust it is one crate, and in SG one folder.

## Every program there is

Four programs tell how a service is built, and not what a tool of 40 lines or one full of generics takes. `--every` builds each program of the trials that is written in SG, Go and Rust, 57 of them: the public
benchmarks, one or two for each part of the library, the servers and the shop. `depot` is left out, a server and a client in one folder, which no language builds with one command.

| Case | What is done |
|---|---|
| `clean` | A release build with nothing kept from an earlier one |
| `used` | The same on a machine that has built three other programs before: one of 30 lines, a tool of the command line and a small server. Go keeps each package of its library compiled from then on. SG keeps its units, but one of the library holds what one program uses of a module and hardly ever fits another program. Cargo keeps nothing for another program. The three themselves are not built so, and are in no mean of it |
| `edit` | A text the program holds is another one, or a number where it holds none, and the release build again. The edit is one that makes the program another one, so none of the three has nothing to do |
| `same` | The release build again with nothing changed |
| `size` | The bytes of the program, as it is built and without the names a debugger reads |

One round is enough for what it is to tell, how the three stand to each other over many programs: `python3 trials/build.py --every --rounds 1`, on five machines at once with `--part 1/5` to `--part 5/5`.

## How it is done

- **Each build works on a copy of the source**, in a folder of its own, and an edit gives the number a value it never had, so that nothing kept can fit.
- **As its people build it.** SG: `sg build --release`, with the C compiler of the machine. Go: `go build` with `CGO_ENABLED=0`, as the guides for containers have it, which is also the quicker
  build. Rust: `cargo build --release` with the profile of each program: `web` and its two servers have the profile the entries of HttpArena have (LTO, one codegen unit), the others Cargo's own.
- **In turn**: the builds of a program are taken one after another, in an order that moves on each round. Three rounds of `clean`, five of `edit`, `dev` and `run`; the median is shown.
- **The processor** is the time of all its cores together, for the build and all it starts; **the memory** is the most that all of them held together, looked at every 50 ms.
- **The base of an image** is what its people take: nothing (`scratch`) for Go, whose program needs nothing beside it, and `distroless/cc`, which has C's library, for Rust and SG. `web` is built with
  `sg build --static` as well, which puts the library of C into the program, and that one stands on nothing too. It is the column `SG --static`, where the machine has `musl-gcc` (`apt install musl-tools`).
  `Rust hyper, musl` is the same for Rust, Cargo's target for musl, where `rustup target add` has fetched its library.
- **The program answers when it has answered.** Not when it listens: a client connects and asks every 0.2 ms from the moment the program is started.

## Whom it favours, and what to know

- **Go compiles in many small parts and keeps each.** After an edit it compiles the package that changed and links. That is what it was designed for, and `edit` shows it.
- **The profile of `web` makes Rust slow to build**: whole-program LTO with one codegen unit is compiled anew after each edit. It is the profile its speed is measured with, and so is SG's.
- **SG hands its program to a C compiler, in units it keeps** ([choice 4561](../design/decisions/2026-12-31.md#a-program-is-compiled-in-units-that-are-kept)), and what that takes depends on the C compiler. GCC is what Linux has;
  `--sg "clang=,CC=clang"` adds a build with another, and `--sg "SG one text=,,-v"` one of the program in one text, as it was before.
- **The first build of SG on a machine compiles the C files of its library that the program uses**, which are kept for all programs from then on. `clean` has that in it, as Go's has the standard library of Go; Rust's comes compiled. The allocator comes compiled with `sg`, by the C compiler `sg` was built with: with another kind of compiler `clean` has it in it as well.
- **`dev` is not the same work in all three**: Go has one kind of build, which optimises; `cargo build` and `sg build` do not optimise and check for overflow.
- **The network is left out**: what Cargo and Go fetch before their first build (SG's library comes with `sg`), and what a registry takes to send an image.
- **`docker run` takes most of its time itself**, the same for all of them. What is left between two programs is what `start` and `cold` show.
