# How it is measured

Every number in these pages is taken by a script in this repository, so anyone can take it again. This page says how, on what, and by which rules.

## Fairness

No measurement is made, chosen or reported so that it favours SG. In particular:

- **The other languages are written as their own people write them.** Go and Rust get the idiomatic
  program and the library people use for the job, in their fastest ordinary build; nothing is slowed down, left
  unbuffered or written the long way. When a faster ordinary way is shown for one of them, it is taken and
  everything is measured again, also when SG loses by it.
- **Taken from their people where they wrote it** (choices 3634, 4401): a server or a client of HTTP that SG is held to
  comes from a source its own people wrote, so that no result can be put down to a rival written badly. For a server it is the entry
  of [HttpArena](https://github.com/http-arena/HttpArena), at a fixed commit and with its licence, and where that has none
  the example of the library itself, its source and commit written beside it, and what is added kept small
  and marked. The client is on the library each has for it, used as its documentation says (choice 4402): there is no program of
  others that does these calls. Load is given by known tools, not by a client of SG's own: [`oha`](https://github.com/hatoo/oha) at a fixed rate, over HTTP/1.1 and HTTP/2, which counts an answer
  from when its request was due, and `h2load` for the most a server answers. Only what neither does, such as
  thousands of connections that say nothing, is done by a program of ours in C, the same for every language. A whole service is asked by [`k6`](https://github.com/grafana/k6), which does what a customer does, one request after another (choice 4522).
- **The same work.** The same algorithm where one is named, the same input, the same output byte for byte,
  checked before anything is timed; a case where the programs do different work (a check one skips, a
  Unicode rule one ignores) is said beside the numbers or made the same.
- **Every case is published.** The cases are chosen before the numbers are seen, and none is dropped,
  changed or put out of sight because SG loses it; a case where SG loses stays in the table, and the
  difference goes into [Slower than C](slower-than-c.md) with what would fix it.
- **SG as it ships.** SG is measured in its release build with every check of safety it has by default, and
  once more with its arithmetic checked. Nothing is turned off, and nothing is tuned for a measurement alone (1543):
  a change counts only where it serves every program.
- **Time, processor and memory together.** No measurement is written down by its time alone: beside it stand the time
  of the processor and the most memory the program held, for every language, in a table, in a page that sums one up and in
  a note of a change. A program that is quicker because it keeps ten times the memory, or works on every core, has not
  won, and a reader has to see it (choice 4068).
- **Said plainly.** The machine, the compilers and their versions, the build flags, how time, memory and
  size are taken, and what is left out (a shared library Zig loads) are written beside every table, and a
  difference that comes from the tools rather than the language (another C compiler, another LLVM) is
  named as such.

For the programs against C: the C is the ordinary program a C programmer writes, written by hand with no
checks; every program measured is shown, also where SG loses; and SG keeps every check it has by default.

## The rival and the yardstick

SG is held to **Go and Rust doing the same work** (choice 4056): Go is the language servers are most often written
in, and Rust the safe language with no collector that is fast. The line, in each case of a module or a program:

- SG's time, its time of the processor and its memory are each within 5% of the best build of Go or Rust, whichever
  of them that is, or better (choice 4055). The 5% is what two runs of one program can differ by; it is not a
  handicap, and the ratio is shown to two places whether the line is held or not.
- **Every build of theirs counts**, also the one with a feature or a tuning people turn on for speed. SG has one
  build that counts, the one `sg build --release` gives.
- A case past the line is in bold in its table, and stands in [Slower than C](slower-than-c.md) with its cause: a
  check safety needs, which the other program does not run, is the price of the guarantee, named and not turned
  off; anything else is ours to mend, in the code SG writes or in its library.

SG compiles through C, so C written by hand is the ceiling of what SG can reach. Where the program that exists is C (a
port of a tool of C, as gifsicle), SG is measured against that, and the cause of a difference is written beside it.
Zig is measured no more (choice 4301): tables with it in them are of the dates written beside them, and are not run again.

## Before a module is measured, and after

What keeps "mended until it holds the line" from becoming "fitted to the test" (choice 4057):

1. The cases, their inputs and the line are in this repository before the first number of a module is taken, and the page of
   the trial says of each case why it was chosen, why its input is what it is, why the programs are written the way they
   are, and whom that favours ([the core](../trials/core/README.md) is the first, [tasks](../trials/tasks/README.md) the second; choices 4059, 4093). A case
   added, changed or taken out after that is said beside the table, with why.
   Beside our own cases stand [programs of a public benchmark](../trials/public/README.md), whose Go and Rust are not ours
   and not changed (choice 4060).
2. A change made to win counts only where it serves every program, never the case alone.
3. Each case has a second input, of another seed and another shape, that is not run while SG is being mended (`--closing`
   runs it). The module is closed on both, and both are published.
4. **A faster program of Go or Rust is welcome.** Whoever knows a faster ordinary way to write or build one of them
   can open an issue or a pull request: it is taken, and everything is measured again, also when SG loses by it.

## Against C

`interpreter/bench/run.py` compiles each program of [`interpreter/bench/`](../interpreter/bench) three
ways: SG as a release build (overflow wraps), SG with overflow checked, and the C written by hand. All three
go through the C compiler `sg build` uses (`cc` on Linux and macOS, Clang on Windows) with `-O2`, without
fused multiply-add (SG's rule for fractional numbers). It prints the best of five runs of each.

The tables were taken on an Apple M3 Max with macOS and Apple clang 21 on arm64, and on Windows 11 on 64-bit
Arm in a virtual machine on the same Mac ([SG against C on Windows](against-c-windows.md) says how that one
was run).

## Against Go and Rust

`trials/measure.py` checks that every build of a case gives the same output, byte for byte, then measures it.

- **Rounds.** One round to warm up, then ten that count. A round runs every build once, in an order drawn anew for each
  round from a seed, so that what else the machine does falls on all of them alike and none always runs after the
  same other one (choices 4045, 4053).
- **What is taken**, of each run: the time on the clock; the time of the processor, in the program and in the system
  for it, on every core together, so that a collector or a pool working beside the program is counted; and the most
  memory it held (its peak resident set). The tables show the median, and the lowest and the highest time.
- **A program that is over in a moment** is started many times, one after another, by [`trials/once.c`](../trials/once.c) (choice 4322): a program that
  only reads its command line. Its case says how many times, the times are those of all the starts together, and the memory is the mean of theirs.
- **What is kept.** Every run's numbers, the seed, the machine, the versions of the tools and the command that built
  each program go into one file, and the tables are made from that file alone: `--tables FILE` makes them again.
- **How each is built.** SG with `sg build --release`, and once more with its arithmetic checked (the C of `sg emit-c`
  at `-O3`, with the allocator a release build brings), which is shown and not held to the line; Go with `go build`, with no profile (PGO), which was tried and
  changed nothing that could be told (choice 4063); Rust with `cargo build --release`, and once
  more tuned, with fat LTO and one codegen unit (choice 4054). Where people turn on a feature for speed (`flate2`
  with `zlib-rs`, `json/v2` in Go, another hash and another allocator in Rust for the core), that is a build of its own. No
  build is made for the one processor it runs on.
- **A client is measured against another program**, the same for every language: nginx, built from its source of one version, and a small server in C ([`trials/peers.py`](../trials/peers.py), choice 4402). What they take is not counted. On Linux they have one half of
  the processors and the client the other. The connections each build opens are counted there and stand under the table.
- **The size** is that of the program stripped, and the lines those that are neither blank nor only a comment.

**On Linux.** A module is measured on Linux and on macOS, and Linux counts first: it is where servers run, most of them in a
container (choice 4126). `--linux` runs `measure.py`, `memory.py`, `service.py`, `reload.py` of the store of `trials/kv`, `web.py`, `web_files.py`, `web_programs.py`, `web_trouble.py`, `web_sql.py`, `outage.py`, and `load.py` and `trouble.py` of the shop, in a container of the image
`trials/server/Containerfile` makes, with the repository copied in and the ordinary limits of a container left as they are, but for the last eight, whose servers may have more files open (524,288 for those of `web.py` and `web_trouble.py`, and 65,536 for the others) and
as many clients waiting to be taken as they ask for. That of `trouble.py` has small disks in its memory beside that, and a group of the system in which the trial makes others that hold a
program to so much memory; `root` makes it before the trial goes on as its user, and the labels of SELinux, which keep a container from the groups of the system, are off for that container.

- **Servers, where a page names them.** [The tasks](tasks.md), [text and data](data.md), [bytes](bytes.md) and [files and the system](system.md) were measured on machines GitHub runs its jobs on, four at a time, two with x86-64 and two with
  arm64, and [a database](database.md) on one of each, by `measure.py` in a job of Actions without a container. They have four processors each and are shared with others, so a page gives each
  machine a column of its own and says how far apart the runs lay. A run that is too long for one job is made in parts, each on a machine of its own, and the page says which processor each part met; [the network](network.md) is such a run. A service is asked on the machine below, whose processors do not change from run to run.
- **Their table of connections is made larger first**, where a trial opens many. Those machines keep each connection in a table of 262,144
  (`nf_conntrack`) for two minutes after it ended. Ten thousand short ones a run fill it, and the system then drops what asks for a new one: a program
  of any language stands still for half a minute, or is told that the time to connect is over. So the job begins with
  `sudo sysctl -w net.netfilter.nf_conntrack_max=4194304 net.netfilter.nf_conntrack_tcp_timeout_time_wait=1`.
- **The machine of `--linux` is a virtual one**, of eight processors, on the Mac the other tables are of. Its numbers are held to each other,
  not to those of the Mac, and a table says of what it is.
- **The builds.** SG's C is compiled by GCC there, as `cc` is GCC on most Linux systems; Rust is of the version the Mac has. Go is not
  in the image: `go build` makes its programs outside, for Linux, without C, which none of them needs.
- **The memory** of a program is told by [`trials/once.c`](../trials/once.c), which starts it (choice 4124). On Linux the largest resident set of a
  process counts what the one that started it held, until it became a program of its own: started by Python, a program of 2 MB seems to hold 20.
  The time on the clock is taken there too, from before the program was started until it had ended.
- **A service is asked at six tenths of the rates** (choice 4125), since eight processors do about six tenths of the work of the Mac's
  twelve fast cores and four slow ones.

**What a service holds of memory while it lives** is measured by `trials/memory.py` (choice 4076): it tells a program on
its input what to do, looks at it from outside while it works, the moment its work ends, a second later and ten seconds later, three
times over, and checks that every build answers the same. On macOS it reads the footprint of the process, on Linux its
resident set without the pages it gave back; five rounds count, and the tables show the median. The builds of a round live side by side and
work one at a time. Its [page](../trials/core/README.md#a-service-that-lives-long) says what is asked and why.

**How long a service lets its users wait** is measured by `trials/service.py` (choice 4095): requests come at a steady rate, whether
the ones before are answered or not, and each answer is timed from the moment its request should have come, so that a program
that falls behind cannot hide it. The tables show the middle answer, the one 99 of 100 are quicker than, the one 999 of 1000 are
and the longest, with the time of the processor and the memory; five rounds count, each build serving alone, and the
tables show the median. The time on the clock is given by the rate and is not shown. Its [page](../trials/tasks/README.md#the-two-programs)
says at which rates and why.

**What a server of HTTP answers, and how late**, over HTTP/1.1 and HTTP/2, is measured by `trials/web.py` (choices 4409, 4500), on Linux alone: each server has one half of the
processors, four at the most, and what asks it the other, on the same machine. `h2load` tells how much it answers, `oha` how long answers take at a steady rate, counted from
when each request was due, and programs of ours in C do what neither can, each answer held to its bytes. A server is started anew for each case and has two seconds of the load before the ten that count; three
rounds count, and the tables show the median. The processor and the memory are the server's alone. Where what asks had no time left, the number has a mark. Its [page](../trials/server/web/README.md) says what is asked and why, and whom each case favours.

**What it costs to build a program and to have it answer** is measured by `trials/build.py` (choice 4560): four programs that were there, from 24 lines to 2,130, each built from nothing, after an edit and without optimising, and the servers among them started alone and in
an image. The builds of a program are taken in turn, and the median is shown. With `--every` (choice 4563) it builds each program of the trials there is in SG, Go and Rust: from nothing, after others were built, after an edit and with nothing changed. Its [page](../trials/build.md)
says why each case is there and whom it favours.

**What a server of files answers** is measured by `trials/web_files.py` (choice 4633) in the same way. The files are read once before each case, so that no server waits for the disk, and lie on a file system of the machine's own. Of a file of 1 GB the megabytes that come in a second count, and the processor for each.
nginx is asked the same and stands in a table beside those compared. Its [page](../trials/server/files/README.md#beside-go-and-rust) says what is asked and why, and whom each case favours.

**What three whole programs on the network do** is measured by `trials/web_programs.py` (choice 4634) in the same way: a [store](../trials/server/resp/README.md) that speaks a part of Redis's protocol, a [gateway](../trials/server/gateway/README.md) before two servers of HTTP, and [rooms](../trials/server/live/README.md) where what one says
all the others hear. The gateway has a quarter of the processors, the two servers behind it a half and what asks it a quarter. In the rooms a message is timed from when it was due to be said to when each listener has it. Each page says what is asked and why, and whom each case favours.

**What servers do when their clients are not good ones** is tried by `trials/web_trouble.py`, on Linux alone, with the store and the five servers of `web.py`. Clients reset, close half, crawl, read nothing, send what is no request or outnumber the files a server may have open, a million times where that can be had (choice 4635); the table says whether
the server stood, and why not, and how many of the clients that close half it left without their answers. A client of HTTP/2 floods the server with requests it takes back or with headers that never end, on a quarter of the processors, while 100 others ask at a steady rate on another quarter: how long those wait before the flood, in it and after it is what counts, and a request that was due and not answered is counted (choice 4636).
And, when it is named, a server is asked for half an hour, and what it holds and how late it is at the end stands beside minutes 5 to 10 (choice 4637). A server that falls ends its own case and no other. Its [page](../trials/server/trouble.md) says what each case is for, and whom it favours.

**What a server with a database behind it answers** is measured by `trials/web_sql.py` (choice 4509) in the same way, on Linux with four processors or more: PostgreSQL has half of them, the server a quarter and what asks it a quarter. What PostgreSQL took for an answer has a row of its own, a table whose database had no time left
says so, and PostgreSQL counts what was read and changed, to which the answers are held. Its [page](../trials/server/sql/README.md) says what is asked and why, and whom each case favours.

**What a service does when its database goes wrong** is tried by `trials/outage.py` (choice 4511), on Linux and on macOS. The load is small and the same in every case, and goes on while PostgreSQL falls, hangs, loses connections or has no room for more. A table says first whether the service stood: every request over in time, all well again before the end, and no
money lost. How many requests were not served, and how long after the trouble the last of them came, is counted beside that. Its [page](../trials/server/outage/README.md) says what each case is for.

**How long the customers of a whole service wait** is measured by `trials/shop/load/load.py` (choice 4522), on Linux with four processors or more: the [shop](../trials/shop/README.md), a service of 50 routes with PostgreSQL behind it, has an eighth of them, PostgreSQL two thirds of the others, and [k6](https://github.com/grafana/k6), which does what customers do one
after another, the rest. The most it answers is asked on twelve or more, or PostgreSQL is full as soon as the server is. The tables have the middle answer, 95, 99 and 999 in a thousand and the longest, for all requests and for each route. k6 times a request from when it is sent, so a run in which it left out a visit that was due does not count, nor one in which k6 or PostgreSQL had less than a fifth of the time of its processors left. The orders, the payments and the stock are counted
in the database after each. Its [page](../trials/shop/load/README.md) says what is asked and why, and whom it favours.

**What a whole service does when something goes wrong** is tried by `trials/shop/load/trouble.py` (choices 4525, 4527, 4528, 4529, 4530, 4531 and 4533), with the same shop, the same split of the processors and the same customers at two fifths of what the slowest answers in time, who press again when an order or a payment is not answered. A request panics, the program is ended where it stands and started again at once, PostgreSQL is started again, the program or a table stands still, the program is held to 256 open files while a crowd holds them or every request comes over a connection of its own, the small disk of its pictures and its log is full for ten seconds or is filled by pictures that are sent at once, the program is held to 128 MB of memory while a hundred sign in at one moment or 200 pictures of 2 MB are sent at once, its log is taken away and it is told to open it again (`SIGHUP`), ten times a second apart or a hundred times 100 ms apart, and it is two servers behind a balancer (HAProxy) that are stopped and started again one after the other, as for a new version, also while customers wait at streams of events and reports are read slowly. A table says first whether the shop stood: no answer wrong, every request answered in some way within a second of the shop's own limit, all well again before the end, every order
charged once and the stock right. A probe every 2 ms from a process of its own tells how long nobody was served and when answers came as fast as before. Its [page](../trials/shop/load/trouble.md) says what each case is for.

**How soon a store is there again that fell with a log of 1 GB** is tried by `trials/kv/reload.py` (choice 4534), the last of those cases and the one without the shop. The store of
[`trials/kv`](../trials/kv/README.md#opening-a-log-of-1-gb) in SG, Go and Rust is started on that log, which is in the memory of the system, with a question in its input from before
its start, for the key of the last record. What counts is the time from the start to the answer, with the time of the processor until then and in all, the most memory, and
how long the program takes to end; each is the middle one of ten rounds, in which the three come in an order drawn anew. A store whose answer is not what the log says, that
says anything else, does not end with 0 or does not leave its log as it was, was not there again.

The tables taken before 22 December 2026 show the best of five runs, with no time of the processor and no tuned build;
those with Zig in them have it built twice, `ReleaseFast` and `ReleaseSafe`, which keeps its checks of bounds and
overflow (1542). The size of Zig's `grep` leaves out PCRE2, which it loads as a shared library (about 650 KB).

Apple M3 Max, macOS, 20 November 2026; 100 MB of text from `trials/inputs/text.sg` (seed 1). SG is compiled by
the system's `cc` (Apple clang 21), Rust by its own LLVM (23.1), Zig 0.17.1 (LLVM too) with PCRE2 10.49.

The modules of `std` were measured on the same machine on 21 November 2026, with macOS 27.2, Apple clang
21.0, rustc 1.99.1 and Zig 0.17.1.

## The checks left

Every index and every range end of SG is checked in every build, and the C compiler takes away the checks it can
prove are never taken. Where SG is slower, the first question is often whether a check is left in the loop.
`interpreter/bench/checks_left.py` answers it: it builds the program as `sg build --release` does, with debug
information, and lists each check left in the machine code by its line of SG, with the kind of check, how many
copies are left (a function inlined in several places can leave one in each) and the functions they ended up in.
It does not say how hot a check is; a profiler says that. It says whether a change (an `assert`, a slice taken once
before the loop, a `for` over the items) took a check away ([choice 2308](../design/decisions/2026-11-29.md#checks-left)).

```
$ python3 bench/checks_left.py ../trials/lox/sg
../trials/lox/sg/compiler.sg:124  range         1 copy   in errorAt
../trials/lox/sg/compiler.sg:177  index       15 copies  in declaration ×2, emitLoop ×3, ...
...
463 checks left on 166 lines (llvm-symbolizer)
```

It needs `objdump` and one of `llvm-symbolizer`, `atos` (on every Mac) or `addr2line`, and runs on Linux and
macOS; `CC=gcc` or `CC=clang` picks the C compiler, as for `sg build`. Windows keeps its debug information as PDB,
which these tools do not read. In its own build it keeps the call of each failing check apart: the C compiler
otherwise makes one call of the calls of several checks, which has no line. That step comes after the checks
are taken away, so the checks left are the same.

## Running them again

From the `interpreter` folder, on Linux, macOS or Windows:

```
python3 bench/run.py                  # every program against C
python3 bench/run.py fib nbody        # only these
python3 bench/run.py --runs 1 spawn   # one run instead of the best of five
python3 bench/checks_left.py prog.sg  # the bounds checks left in its release build, by line
python3 bench/checks_left.py --self-test
```

From the repository's root, with Rust, Go 1.27, OpenSSL, PCRE2 and a C compiler installed:

```
python3 trials/measure.py               # every trial: checked, then measured
python3 trials/measure.py grep          # one trial
python3 trials/measure.py std/json      # one module of std
python3 trials/measure.py core --closing # the second input of each case
python3 trials/measure.py --check       # only that the outputs are the same
python3 trials/measure.py --tables FILE # the tables again, from the numbers of a run
python3 trials/memory.py                # what a service that lives long holds of memory; --linux for Linux
python3 trials/service.py               # how long a service lets its users wait, asked at a steady rate; --linux for Linux
python3 trials/web.py --linux           # what a server of HTTP answers, how late, and what that costs
python3 trials/build.py                 # what it costs to build a program and to have it answer; --every for how long each program there is takes to build
python3 trials/web_sql.py --linux       # the same of a server with PostgreSQL behind it
python3 trials/web_files.py --linux     # the same of a server of files
python3 trials/web_programs.py --linux  # the same of a store, a gateway and rooms
python3 trials/outage.py                # what a service does when PostgreSQL falls, hangs or has no room; --linux for Linux
python3 trials/shop/load/load.py --linux # how long the customers of a whole service wait
python3 trials/shop/load/trouble.py --linux # what a whole service does when it panics, is ended, loses its database, stands still, may open no file more, has a full disk or no more memory
python3 trials/measure.py --linux tasks # a trial on Linux, in a container (podman)
```
