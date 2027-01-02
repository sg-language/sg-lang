# Slower than C, and could be better

Places where a measurement found SG slower than the same program in C and a fix is in sight. They are kept
here to be talked over when their time comes; none of them breaks a program, and none is fixed by turning a
check off.

Since the trials (choice 1418) the list also holds the cases where SG is slower than Go, Rust or Zig. Each entry
says what is slower, by how much and against what, the choice that measured it, and what would fix it.

SG is held to Go and Rust doing the same work, within 5% of the best build of either in time, processor and memory, and
C written by hand is the ceiling ([the line](method.md#the-rival-and-the-yardstick), choices 4055 and 4056; entries
older than 22 December 2026 are against Zig built ReleaseFast, choice 2389, or safe Rust, choice 2078). So an entry
also says **why** SG is slower, one of:

- **a check safety needs**: the bounds of a list, the count of a `shared` value, a check that text is UTF-8. A
  program of C, or of Zig built ReleaseFast, does not run it; it is not turned off, and the entry stays as what
  the guarantee costs there;
- **our code**: what SG writes for the C compiler is worse than what a programmer of C writes. Ours to mend;
- **our library**: the way `std` or the runtime does the work costs more than it has to. Ours to mend;
- **the system or the tools**: another C compiler, another kernel, a call the system does not have.

Which bounds checks the C compiler left in a program, and on which lines of SG, is listed by
`interpreter/bench/checks_left.py` ([how](method.md#the-checks-left)); before it, that took reading the assembly or
timing a copy of the C without checks.

An entry gets its **Why** when it is next looked at; nothing was measured again to give it one, and an entry
without one has not been looked at since 27 November 2026.

## The core

Measured on 22 December 2026 against Go and Rust, macOS, ten rounds ([all the numbers](core.md)); each figure is SG over
the best build of either.

- **Counting in a map** (`map-count` 1.46, 0.356 s against `hashbrown`'s 0.244 with a quicker hash; the log of 1 GB
  1.18; `knucleotide` 1.23 of the processor, and 39 MB against 23): a map keeps the order in which its keys were
  added, so what is found is a place in a list, and then the entry there. **Why**: our library, by choice: the
  order makes going over a map 12 times as quick as Rust's. Candidates: `withCapacity` for `HashMap` and `HashSet`,
  which have none; fewer steps when a table grows.
- **A list of texts copied** (`list-clone-texts`, 3.17 times Go and 1.67 of the processor, 0.90 of Rust): each text is
  copied into a block of its own, where Go shares it. **Why**: a text of SG can be written to. Candidate: a short
  text kept inside its own three words, which would serve maps with texts as keys as well, and touches every place
  that lends a text.
- **One more owner of a `shared` value** (`shared-share`, 1.75 times Go, which counts nothing; 1.25 times Rust's `Rc`).
  **Why**: not found for the part over `Rc`; it is not the allocator, which was tried.
- **A few numbers sorted** (`sort-numbers` 1.27 and `sort-sorted` 1.14 with 1,000 items, 0.75 and 1.02 with a million).
  **Why**: not found. Comparing them in place of going byte by byte was tried and is slower, 0.157 s for 0.127.
- **A text gone over by its characters** (`text-characters`, 1.09 and 1.50 times Go; Rust takes as long as SG). **Why**:
  not found for Clang. With a function of their own for the characters of several bytes English took 0.76 of the time,
  Turkish 1.6 times and Chinese 2.2 times as much, so that was left. With GCC a character of one byte and one of several
  shared the end of the step; each has a step of its own since 30 December 2026
  ([4556](../design/decisions/2026-12-30.md#a-character-of-a-text-steps-on-in-the-branch-of-its-length)), and English on
  Linux takes 0.95 to 1.17 times the best of Go and Rust, where it took 1.10 to 1.89.
- **`mandelbrot`** (1.11 times Rust, 0.263 s against 0.237, and 8.4 MB against 5.0). **Why**: not looked into yet.
- **Loops GCC does not see through, on Linux** (`fannkuch-redux` 3.02 to 3.75 times Rust in time of the processor, `mandelbrot` 1.55 to 2.03; measured on 30 December 2026 on [four servers](core.md#on-servers-with-linux)). **Why**: the C compiler:
  the same C compiled by Clang takes 0.96 to 1.25 and 0.98 to 1.03. What of these loops GCC does worse was not found.
- **The memory of what grows** (a list of 8 MB, 18.2 MB held against 11.7; a text, 16.1 against 9.5, macOS). **Why**: our
  allocator keeps the blocks a list left as it grew. In [a service that lives long](core.md#a-service-that-lives-long),
  which uses such blocks again, SG holds the least of all.
- **The memory of a program that has done nothing yet** (1.5 MB against Rust's 1.3 on macOS, 1.8 against 1.7 on Linux;
  Rust with `mimalloc` 1.7 and 5.9). **Why**: the allocator SG has in it is `mimalloc` as well, whose
  tables take, with the first blocks, some 170 KB on Linux.

## Tasks against Go and Rust

Measured on 25 December 2026 on four servers with Linux, of 4 processors each, ten rounds ([all the numbers](tasks.md)); each figure is
SG over the best build of either, for the first input / the second where both are given.

- **Two threads that wait for one list under a lock** (`lock-when`, 0.99 to 1.79 / 0.92 to 2.53 times Go, the most on a Xeon 6975P and a Neoverse V3, up to 4.7 times its
  processor). **Why**: our library: each of the two holds a thread, so the list goes from core to core, where Go's goroutines take turns on
  one. `await lock … when` in async functions takes turns too, 0.87 to 1.16 with room for 100.
- **The same between tasks, with room for 5000** (`await-when`, 2.29 times Go on the Xeon, 1.08 to 1.15 on the other three).
  **Why**: not looked into.
- **A lock nobody else wants** (`lock-alone`, 1.43 on the Xeon, 1.22 and 1.23 on the Neoverse V3 and N2, 1.07 on an EPYC 9V74). **Why**: not found; in a virtual machine
  on an M3 Max SG took 0.147 s where Rust took 0.144 (choice 4127).
- **One lock taken again and again by two tasks** (`lock-shared`, 2.01 on the Xeon with the second input), and **a channel many take from**
  (`workers` 2.27, `select` 1.30, on the Xeon with the first). **Why**: our library: the thread that waits for the lock looks at it too often. That it looks later
  was tried in some fifteen ways, and what made these quicker made programs that work between two takings slower on a Xeon (choice 4140). `select` was not looked into.
- **A lock taken between pieces of work** (`lock-work`, 1.18 times Rust with `parking_lot` on the EPYC, for no more of the processor; ahead on the others).
  **Why**: not looked into.
- **The log of 1 GB on every core** (1.16 on the EPYC and 1.20 on the Neoverse N2, 1.01 and 1.03 on the others; 0.89 to 0.94 with the second input). **Why**: our library, by choice: a map that keeps the order of its
  keys, as in [the core](#the-core). A profile shows no single place: the look into the maps and `memcmp`, and 14 to 17% in the splitting into words.
- **A piece of work given to another thread** (`run`, 0.017 to 0.020 s for 20,000 on the Neoverses, where Rust took 0.007 to 0.009; 1.09 / 1.10 on the EPYC, ahead on the Xeon). **Why**: our library, a quarter of a
  microsecond of it: a thread reads the clock as it wakes and as it goes to sleep (choice 4129).
- **An async function that never waits** (`call`, 1.17 / 1.40 for the same work on the Neoverse V3; 1.00 to 1.05 on the others) and **an atomic number two tasks add to** (`atomic-shared`, 1.10 on
  the Neoverse N2 and 1.14 on the EPYC with the second). **Why**: not looked into; Go's `call` is a plain one.
- **The processor in short waits** (`delay-short`, 0.97 to 2.23 / 1.60 to 2.06 times, 0.005 to 0.009 s in a run of 0.3 s with the first) and **in a map many read** (`lock-map`, 1.20 to
  1.65 times Go's with the first, for 0.69 to 1.06 of the time). **Why**: not looked into for the first; for the second SG has no lock that lets readers in together.
- **The memory of a task that waits** (`start-many`, 391 MB for a million, Rust with `mimalloc` 294 to 316, Go 2636 to 2648; 9.4 to 9.9 MB for ten thousand, Rust 7.1 to 8.2, and on a Mac 12.1 and 6.7).
  **Why**: not looked into; about 410 bytes a task. Of **a hundred tasks that are cancelled** (`cancel`, 4.7 to 5.2 MB, Rust 2.5 to 3.5). **Why**: not looked into. And of
  **3000 limits of time** (`timeout`, 12.6 to 13.0 MB, Rust 11.2 to 12.2). **Why**: not measured; each thread keeps its limits in a heap of its own (choice 4136).

## Text and data against Go and Rust

Measured on 25 December 2026 on servers with Linux, of 4 processors each, and on an M3 Max, ten rounds ([all the numbers](data.md)); each figure is
SG over the best build of either, on the servers unless it says otherwise, for the first input / the second where both are given.

- **An id of version 4** (`uuid v4`, 4.8 to 6.8 / 4.2 to 4.4 times Rust with `fast-rng`; 20 / 17 on the Mac, where version 7 is 1.14 / 1.16). **Why**: our library, by choice: the bytes come from the generator of the system and
  not from one in the program (choices 1676, 4346, 4386). On macOS `arc4random_buf` takes 165 ns for 16 bytes and 29 for 8, so there 16 asked for as twice 8 would take some 59 ns, from the same
  generator. Candidate, macOS alone.
- **An id written as text** (`uuid write`, 1.59 and 2.46 / 1.98 and 2.00 times Rust tuned on x86-64, 1.15 to 1.22 times Rust as it is built by default, 6 to 15 ns an id; 1.24 / 1.08 on the Mac; ahead on Arm). **Why**: not found; without GCC's reading of two
  fields as one it took 0.73 of the time on an EPYC 7763. Candidate: the two read apart in the source.
- **A few words in any case, past ASCII** (`regex find`, 1.26 to 1.78, 1.82 on the Mac, with the second input). **Why**: our library: a letter past ASCII, `s` or `k` in any case is no way for a match to start that a search can look for at many places at
  once (choice 4348), so the DFA reads every byte. Candidate: such ways, with the bytes of each case.
- **Short texts held to a pattern** (`regex check`, 1.04 to 1.28 / 1.11 to 1.60, 1.41 / 1.75 on the Mac; 2 to 23 ns a text). **Why**: not looked into. Candidate: what a call sets up before it reads the first byte.
- **Words of many writings** (`\p{L}+`, 1.16 and 1.17 on Arm, 1.20 on the Mac, 0.82 and 0.87 on x86-64). **Why**: our library, a trade: the loop of a DFA that stays where it is makes this a tenth slower on Arm, and short texts, `split` and the search
  for an address 3 to 12% quicker. On the Mac also **`split`** (1.15 / 0.71), **`hostile`** (1.61, 15 ms for 9) and two searches (1.09 and 1.10 with the second). **Why**: not looked into; `split` gives texts of their own where Rust lends.
- **JSON read into types** (on Arm a record a line 1.13 / 1.35 and six fields of one 1.28 / 1.18, requests of 300 bytes 1.15; on x86-64 six fields 1.05 and 1.22 / 1.35 and 1.45; within 3% or ahead on the Mac, but for 100 MB in an order of their own, 1.08). **Why**: our library; a profile has no
  single place: the step from token to token 18%, going over texts 16%, what is set up for each document 8%. A name out of its order is looked for among all (choice 4345).
- **JSON written** (records 0.96 to 1.11, long texts with escapes 1.22 to 1.26, 1.18 on the Mac) and **small documents into a tree** (three members a line, 1.06 to 1.21). **Why**: not looked into.
- **`json-serde`** (0.95 to 1.10 / 1.22 to 1.44, against a Rust program without the tree the published one makes). **Why**: a third of the first is the program's own MD5, which `std` does not have; the rest not looked into.
- **Characters of ASCII told apart** (`unicode kinds` on an access log, 1.17 to 1.36; 0.89 on the Mac; 0.47 to 0.56 in many writings). **Why**: not looked into.
- **Base64** (tokens of 1 KB 0.98 to 1.31, 0.85 on the Mac; the processor of a file written or read back 1.07 to 1.29, for 0.96 to 1.07 of the time). **Why: our code**, for a part: much Base64 read in memory takes 1.17 times Rust's time (0.21 s against 0.18 s for 400 MB,
  EPYC 7763, choice 4377), since six bytes go into the list with two stores and a look at its room, where Rust stores eight into a buffer it is given. Candidate: eight bytes stored and six counted, as `System.writeWord` does for a text.
- **An address made from values** (`url build`, 1.12 and 1.13 times Go on x86-64, 1.26 on the Mac, 0.93 and 0.96 on Arm; 0.62 to 0.77 with long values). **Why: a check safety needs**: Go does not look whether the text is an address (choice 4372).
- **A step of months** (`date months`, 1.05 to 1.13 / 1.06 to 1.21, 1.77 / 1.74 on the Mac; 1 to 4 ns). **Why**: our library, by choice: a `Date` is a count of days (choice 4370), which makes a step of days 0.46 to 0.61 of `chrono`'s.
- **`decimal` on Arm** (amounts read 1.18 and 1.19, numbers of mixed places and signs added 1.25 with the second; ahead on x86-64). **Why**: such a sum goes the long way (choice 4383); the reading was not looked into.
- **A moment in the time zone on macOS** (`time local`, 4.0 times Go / 3.6 times `chrono`; 0.55 to 0.85 on Linux). **Why**: by choice: each `toLocal()` asks the C library, which takes a lock and looks at `TZ` again, and follows a zone
  that is set while a program runs, as on a laptop that travels (choices 1675, 4371); Windows keeps the rules of its system.
- **Dates and the clock on the EPYC 9V74 with the second input** (dates of HTTP of which one in four is none 1.11 and 1.13, the clock of the calendar 1.08, whole seconds in ISO 8601 1.06) and **ISO 8601 on the Mac** (1.13 / 1.23 times Go). **Why**: not looked into.
- **The processor of `regex-redux`** (1.22 and 1.24 on x86-64 with the second input, 1.13 on the Mac with the first, for 0.94 to 0.97 of the time). **Why**: Rust's vector code compares with a table of the processor's own where a pattern is only counted (choice 4348); how much of it that is was not measured.
- **Memory of a megabyte or more** (orders of 20 KB as JSON 10.3 to 10.7 MB against 3.5 to 3.9; a stream of records of a megabyte 7.0 to 7.4 against 3.3 to 3.8; coordinates in a tree 528 against Go's 383, Rust 1042; `regex-redux` 107 against 77; a
  text of 10 MB held to a pattern 22 to 23 against 12 to 13). **Why**: not looked into, none of them. The orders come first when it is.

## Bytes against Go and Rust

Measured on 26 December 2026 on servers with Linux, of 4 processors each, and on 27 December 2026 on an M3 Max, ten rounds ([all the numbers](bytes.md)); each figure is
SG over the best build of either, on the servers unless it says otherwise, for the first input / the second where both are given.

- **Compressing DEFLATE** (`compression` at level 6, 1.23 to 1.33 / 1.09 to 1.21 times Go's `klauspost/compress`, 1.19 / 1.06 on the Mac, and 0.46 to 0.52 / 0.71 to 0.75 of `zlib-rs`; at level 1
  1.12 to 1.29 / 1.26 to 1.63, 1.07 / 1.05 on the Mac; an archive written 1.02 to 1.13 / 1.04 to 1.13; choice 4393). **Why**: our library, by choice: level 6 looks at 8 places where a match may begin, which is
  what makes its output smaller than Go's. With 3 it took 1.13 to 1.24 times and wrote as much. A single call on 50 bytes takes 5.6 µs, as its tables are made for it. Candidates: smaller tables for a short input; at level 1 one place in place of two.
- **Zeros compressed** (3.16 to 3.79 times `zlib-rs`, 1.22 to 1.58 times `klauspost/compress`, 2.52 on the Mac). **Why**: our library: every place inside a match goes into two tables. Candidate: a long match leaves out some of its places.
  **Noise** (1.07 to 1.25, 1.05 on the Mac). **Why**: not looked into since 4393.
- **Opening DEFLATE on x86-64** (1.13 and 1.15 / 1.07 and 1.05 times `zlib-rs`; 0.88 and 0.93 / 0.94 and 0.97 on Arm, 0.83 / 0.88 on the Mac; choices 4391, 4368). **Why: a check safety needs**, for much of it: each entry read from a table, each byte written
  and each piece copied is checked against the end of its slice, where `zlib-rs` copies in `unsafe` code. Candidate: slices of a known width whose two ends are checked once for a loop.
- **Names of an archive listed** (100,000 deep in folders, 1.56 to 1.86 times Go with the second input, 2.04 on the Mac, and 0.26 to 0.39 of Rust; ahead of both with short names). **Why: a check safety needs**: a name that leads out of the folder and two names of one file are refused
  (choices 1503, 1652). Candidate: an entry that keeps its name and its numbers in one block, the size of a record of the directory.
- **SHA-256 one call at a time** (`hash chain`, 32 bytes, 1.09 to 1.14, 4 to 6 ns a hash, 0.98 on the Mac; with 64 bytes 0.81 to 0.91). **Why**: what one call costs around its only block, of which choice 4388 took a part. And **SHA-512 on Arm** (1.07 and 1.05 / 1.06). **Why**: not looked into.
- **Texts signed and summed line by line** (`hash hmac` 0.90 to 1.05 / 1.15 to 1.21, 1.45 / 1.16 on the Mac; `checksum lines` 1.19 to 1.44 / 1.08 to 1.47, 1.26 / 1.31 on the Mac). **Why: a check safety needs**: SG reads its lines as text and checks that they are UTF-8,
  13 to 14 ms for 100 MB. On macOS an HMAC also sets and puts back the bit that keeps the time of the processor's instructions from what they work on (choice 3363), more than a quarter of the call. Candidate: a quicker check of short lines.
- **CRC-32 and Adler-32 of much at once** (CRC-32 1.09 to 1.22 / 1.08 to 1.16, Adler-32 1.04 to 1.27 / 1.04 to 1.23, 1 to 3 ms for 100 MB; choices 1656, 4387). **Why**: `crc32fast` folds sixteen streams from 4 KB on, which in SG's C took twice the time, the streams no longer kept in registers,
  and 64 bytes in a register where the processor has AVX-512. Adler-32 was not looked into. Candidate: sixteen streams written out by hand rather than as a loop.
- **A few bytes at a time through a contract** (`streams`, a byte 1.24 to 1.37 times Rust and 0.90 to 0.95 of Go, 1.45 on the Mac; 16 bytes 1.00 to 1.07 for 0.99 to 1.29 times the processor; four readers in one another 1.01 to 1.19 for 1.10 to 1.41; 64 bytes from memory 1.19 on the Mac alone;
  awaited 4 KB at a time 0.92 to 1.26, 64 bytes 0.98 to 1.15; choice 4389). **Why**: not looked into, for what is left.
- **Points in a square on a Neoverse V3** (`random pi`, 1.22; 1.05 on a Neoverse N2, 0.92 and 0.93 on two Xeons; measured on 31 December 2026, [choice 4604](../design/decisions/2026-12-31.md#an-if-that-only-counts-leaves-no-branch)). **Why**: not looked into.
- **Numbers of a range** (`random range`, up to 1,000 1.27 on Arm and 1.04 and 1.07 on x86-64; just past 2^62 1.55 to 2.53, and 0.65 to 0.98 of Go). **Why**: our library: Rust draws them in another way, and past 2^62 every second draw of SG is thrown away. Candidate: a multiplication of 128 bits; the numbers a seed gives
  would change, so before the preview or not at all. **Decks shuffled** (1.26 on Arm, 0.90 and 0.86 on x86-64): Rust takes several places out of one number; the order a seed gives is a promise of `shuffle` (choice 4315). **Bytes filled in, 16 at a time** (1.38 to 1.76, about 1 ns a call). **Why**: not looked into.
- **A token from the random bytes of the system** (`random tokens` 2.49 to 5.03 / 3.92 to 6.60 times Rust with `rand::rng()`, `codes` 6.11 to 7.21 / 4.91 to 6.67; 0.52 to 0.96 / 0.35 to 0.68 of Rust that asks the system). **Why**: our library, by choice (1676): a generator in the process has to see a `fork` and keep its key out
  of a dump of memory. Candidate, if it is ever wanted: the bytes of one call of the system shared by several small requests, under the same rules.
- **Lines of a log that are off** (1.25 to 1.33 / 1.39 to 1.55, 0.2 to 0.8 ns a line; 1.01 / 1.12 on the Mac). **Why**: not looked into.
- **Lines from 64 tasks, on the Mac** (2.19 times Rust with `tracing-appender` with the second input; 0.92 to 1.00 on the servers, and 0.84 from four tasks on the Mac). **Why**: not looked into; little more than one core was at work, so the threads waited.
- **The fields of a logger in a line of JSON** (`log`, ten fields, 1.37 to 1.89 times the processor of Go's `zap` for 0.42 to 1.27 times the time, 1.58 for 0.97 on the Mac; choice 4363). **Why**: our library. `zap` makes the text of the fields once, when the logger is given them; SG puts each field into each line, and the
  thread that writes makes its text each time. Candidate: a logger that keeps its fields as the bytes a line holds.
- **The two programs** (`backup` 1.10 to 1.14 / 1.11 to 1.16 times Go with `klauspost/compress`, 0.76 to 0.79 / 0.11 to 0.12 of Rust; `upload` 1.04 to 1.10 / 1.19 to 1.24). **Why**: for `backup` the compressor; `upload` was not looked into.
- **Memory of 2 MB or more** (what compresses 4.6 to 5.0 MB against 2.0 to 2.4, `backup` 7.8 to 8.0 against 2.3 to 2.7). **Why**: our library, a trade: the first block past 80 KB lies in a page of 2 MB, which maps gain by ([the page](bytes.md#two-megabytes-more-on-linux), choice 4436). Lines from 64 tasks (6.4 to 10.7 against 2.6 to 3.0),
  entries of up to 1 MB read (12.9 to 13.3 against 4.3 to 5.1), workbooks (9.6 to 10.0 against 5.1 to 5.9) and uploads of 2 MB (46.3 to 46.8 against 34.3 to 34.9). **Why**: not looked into, none of them.

## Files and the system against Go and Rust

Measured on 27 December 2026 on servers with Linux, of 4 processors each, and on an M3 Max, ten rounds ([all the numbers](system.md)); each figure is
SG over the best build of either, on the servers unless it says otherwise, for the first input / the second where both are given.

- **A variable of the environment** (`environment`, 2.91 to 5.27 times Go, 7.12 on the Mac; one of 4 KB among a thousand 19.87 to 27.58, 37.51 on the Mac; 1.06 to 1.12 / 1.00 to 1.16 of Rust). **Why**: our library: each read has the C library look through all variables, checks that the value is UTF-8 and copies it, where Go lends
  it from a map made at the first read. Candidate, first in line: an index made at the first read, which stays true since nothing in SG sets a variable.
- **Names from outside, deep and past ASCII** (`path inside`, 1.84 to 2.36 times Rust, 1.91 on the Mac, 0.77 to 0.89 of Go; usual names 0.91 to 1.03). **Why**: our library: `Path.joinInside` goes over a name several times, and over the characters of each part. Candidate, first in line: one
  pass over the bytes, with characters looked at only past ASCII. What is refused stays the same.
- **Lines read, and files of 50 MB read whole** (`lines` 1.48 to 1.64 / 1.23 to 1.48 times Go, 1.50 / 1.36 on the Mac, and 0.46 to 0.75 / 0.52 to 0.82 of Rust; lines from a pipe 0.93 to 1.08, 1.58 on the Mac; 50 MB read whole 1.75 on Arm, 0.78 and 0.76 on x86-64, 1.41 on the Mac; choice 4413).
  **Why: a check safety needs**: a text is UTF-8, and what comes from outside is looked at once. A line is copied into the text of the program too. For the whole files it was not measured apart. Candidate: 32 bytes at a time on Arm.
- **Lines that hold a word, printed** (`filter`, 1.07 to 1.36 / 1.53 to 1.75 times Go, 1.02 / 1.39 on the Mac). **Why**: the check above, for a part; the rest was not looked into.
- **The start of a program** (`command_line`, 1.20 to 1.30 / 1.18 to 1.25 times Rust with `lexopt`, 120 to 196 µs a start, 1.06 / 1.05 on the Mac; choice 4412). **Why**: our library, a trade: the start of `mimalloc`, without which 1,000 starts take 0.78 s in the place of 1.04, and with which values are quicker made (choice 4077). What it asks the system is 0.06 ms of a start; the rest was not looked into.
- **Lines of 1 KB written** (`write-lines`, 1.17 to 1.30 times Go, 1.00 on the Mac; short lines 0.74 to 0.80). **Why**: not looked into.
- **4 KB at a time through a pipe and back** (`process pipe`, 1.15 to 1.37 times Rust, 1.04 on the Mac, and 0.87 of Go's time, for 1.33 times its processor, on another virtual server). **Why**: not looked into.
- **Much read from a pipe on AMD** (`process read`, 1.53 times Go, 1.04 of Rust; 0.99 to 1.01 on the other servers). **Why**: Go's reader asks again and again while the pipe is empty, where SG and Rust sleep. Kept so: a program that waits leaves the processor to others.
- **Folders deep in one another** (`walk` ten deep 1.06 to 1.12 times Rust, `tree` a hundred deep 1.10 to 1.15; 1.02 and 1.00 on the Mac). **Why**: not looked into. `Directory.walk` puts each folder in order, which `walkdir` does not.
- **Files read by many tasks on macOS** (`async`, 1.24 times Go, and 179.9 MB against 28.8). **Why**: our library: each file goes to a thread of input and output, since macOS cannot be asked for a read that never waits, as Linux can (choice 4397).
- **Memory of 1.5 MB or more** (a folder of 100,000 names 14.6 to 15.0 MB against 11.1 to 11.7, 5,000 folders 5.1 to 5.5 against 2.5 to 3.2, files opened inside a root 5.0 to 5.5 against 2.5 to 3.2, a long command line of options 5.2 to 5.5 against 3.2 to 3.6; on the Mac outputs of 64 tasks
  7.2 against 2.7). **Why**: not looked into, none of them.

## The network against Go and Rust

Measured on 1 and 2 January 2027 on servers with Linux, of 4 processors each, one kind with x86-64 and one with Arm ([all the numbers](network.md)); each figure is SG over the best build of either, of the run of 2 January, for the first input / the second where both are given.

- **Bytes sent in small pieces** (`stream` and `both`: 1 GB in pieces of 4 KB 1.82 to 2.30 times Rust, and 2.96 to 4.06 with a thread for each; of 1,000 bytes 1.55 to 1.64 and 4.38 to 7.10; both ways on 64 connections 2.70 to 2.81 and 1.57 to 1.59). **Why**: a trade: each piece goes at once, as in Go, where the connection of Rust waits for a full packet unless it is told not to. Kept so: who asks and waits for an answer must not wait for the packet.
- **Datagrams** (of 64 bytes and 1 KB 1.31 to 1.51 times the best with `await` and 1.24 to 1.66 with a thread for each; of 8 KB 1.26 to 1.40 and 1.16 to 1.54; from 64 sockets 1.18 to 1.19 and 1.25 to 1.70). **Why**: our runtime: a socket stays on the loop of the thread that first waited for it, and a question and its answer wake two threads in turn. Three ways to bring them together made servers later, and were not taken
  ([1 January](../design/decisions/2027-01-01.md#a-socket-stays-on-the-loop-of-its-first-thread)). Candidate: a loop that hands a socket over once the other side is seen on the same thread.
- **Lines from a connection** (those of a log 1.13 to 1.29 times Go, 8 to 22 ms for 100 MB; of 10 bytes 1.36 to 1.56). **Why: a check safety needs**: a text is UTF-8, and a line is copied into the text of the program, as from a file.
- **A thread for each connection** (`echo`, blocking: 1 byte 1.07 to 1.10 times the best, 64 bytes 1.02 to 1.05, 4 KB 1.03 to 1.08). **Why**: a thread of SG sleeps in the system for each message, as one of Rust does; in Go nobody holds one.
- **The processor for a small answer** (1.10 to 1.20 times the processor of the best at a pace that is set, 0.96 to 1.14 as fast as they can). **Why**: our runtime: what the threads settle between them for each answer, where hyper keeps a connection on one. Three trials brought nothing.
- **Orders in JSON of 20 KB** (1.41 to 1.57 times Rust (1 January 1.44 to 1.78); of 1 KB 0.88 to 1.05). **Why**: our library: reading JSON takes 1.6 times what `serde` takes, whose readers are made for each type as the program is compiled. Candidate, first in line.
- **HTTP/2** (1.01 to 1.29 times hyper's processor at a pace that is set; 30 headers 0.98 to 1.31; 1 MB 0.62 to 1.28; the most memory 1.25 to 2.33 for large answers and whole pages). **Why**: our library: two tasks for each connection, one that reads and one that writes, where hyper has one, and room for each stream. Candidate: one task for both while neither has to wait.
- **1 MB through a gateway** (1.18 to 1.25 times Rust (1 January 1.11 to 1.22)). **Why**: our runtime: the ring of io_uring copies 256 KB for each of the connections in turn before any of them goes on, so nothing of a body is in the processor's caches when it is sent on. The room each body took anew is [kept since](../design/decisions/2027-01-02.md#the-room-of-a-large-body-goes-to-the-next), for 0.92 to 0.96 of the processor. Candidate: `splice`, with which Linux passes the bytes on by itself.
- **An event for each of a thousand clients ten times a second** (1.33 to 1.55 times the processor of the best; half of them 1.049 and 1.237 ms late, Go's 0.639 and 0.633). **Why**: our runtime: a wait is rounded up to a whole millisecond, as in Tokio, where Go does not round; and the clock is a thread of its own, which wakes the one that sends, where the loop of Tokio waits for its next moment itself. Candidate: a loop that sleeps until the next wait of its own tasks.
- **Rooms** (half of the messages heard after 1.08 to 1.16 times Rust's time, 99% after 1.22 to 1.27, for 1.08 to 1.16 times its processor). **Why**: our library: a message wakes those who wait for it by one lock, one after another. Candidate: wake them in groups, one for each thread.
- **Chunked bodies and TLS** (`upload` 64 KB in chunks 1.12 to 1.17 times hyper (1 January 1.51 to 1.54); 10 MB 1.12 to 1.15; `https` 1.18 to 1.26 times hyper, for 0.98 times its processor (1 January 1.11 to 1.25 and 1.27)). **Why**: of the first, our library: 10 µs for 64 KB and 0.8 to 1.5 ms for 10 MB are left since [larger parts are read](../design/decisions/2027-01-02.md#a-body-that-comes-fast-is-read-in-larger-parts), and were not looked into. Of the second, our library too: the others give a client that comes back a ticket with which it checks no certificate, and `std.tls` gave none. It has them [since](../design/decisions/2027-01-02.md#a-client-comes-back-by-a-ticket), and then SG has 0.99 to 1.03 times the answers of hyper on six servers.
- **The store's middle answer with 1,000 clients** (1.64 to 2.41 times Rust). **Why**: no slow place: SG serves all clients alike, and the mean, the clients by the answers a second, is 3.25 and 2.88 ms beside Rust's 3.38 and 3.17; in Tokio some are served at once again and again while one in a hundred waits 25.035 and 36.569 ms, where SG's wait 3.891 and 3.711.

## A database against Go and Rust

Measured on 1 and 2 January 2027 on servers with Linux, of 4 processors each, ten rounds ([all the numbers](database.md)); each figure is SG over the best build of either, on x86-64 / on Arm, for the first input unless it says otherwise.

- **Rows put into SQLite** (`insert`, 1.48 / 1.54 times Rust; with what is theirs, one user after another 1.27 / 1.32, and 400,000 comments 1.36 / 1.36; the second inputs 1.40 / 1.43 and 1.17 / 1.24). Go's are slower than SG's. **Why**: our library: an insert is 9,050 instructions, 5,490 of them SQLite's own step, and Rust's whole insert 7,010. For each command
  the driver makes a list of its values, and puts its text together to find the statement it keeps. Candidate: the statement found by what the program wrote, without a text, which took 1 to 5% off an insert when it was tried and asks for two members more in `std.sql`; the rest is spread thin.
- **Rows read from SQLite** (a million into a list 1.14 / 1.35 times Rust, 100 users at a time 1.19 / 1.46, a join 1.05 / 1.19; the second inputs 0.92 / 1.02 and 1.08 / 1.18). **Why**: our library: a row takes some 2,300 to 2,600 instructions, and no one place has many of them: the driver puts each column into a list of `DbValue`, and `get<T>` reads it from there, each through a call the compiler cannot look into.
  Candidate: none that was worth its code.
- **A session put back for each owner** (1,000 tasks over 20 connections 2.18 / 1.59 times the best, 1.70 / 1.51 in processor; a server that asks for one row gives 1.60 / 1.66 times fewer answers than the best and 1.16 / 1.34 times fewer than Go's). **Why: a choice of safety**: what one request leaves in a session, a setting, a lock, a table of its own, is not there for the next, so PostgreSQL runs nine statements
  before the first command of each owner (choices 4507 and [4665](../design/decisions/2027-01-01.md#the-session-is-put-back-in-the-trip-of-the-first-command)). Go and Rust do not. Without them a server that asks for one row gave 49,872 answers a second where it gave 40,026, and Go's 57,354 (a Xeon 6975P-C). That is half of what such an answer costs over actix-web's (24.9 µs of the processor, 20.1 without them, 14.8); the other half lies in no one place: the calls of the system 1.7 µs, our own code 1.8, the C library 0.8 and libpq 0.8. Of the second inputs, 50,000 transactions of three commands take 1.26 / 1.24 times the best; without the nine statements that was 1.04 on x86-64, and 1.32 in processor. Candidate: to send nothing where nothing was touched, which PostgreSQL tells of some settings only.
- **Rows as JSON** (`page` of the servers, 1.86 / 1.34 times fewer answers than Rust, and 0.83 / 0.82 of Go's). **Why**: our library: two thirds of the time are ours: a value copied out of the row, the row made, the list written. Candidate: not looked for.
- **Connections opened** (100 of them at once, 4.87 / 5.87 times the processor of the best). **Why: the system or the tools**: PostgreSQL's SCRAM asks for 4,096 rounds of a hash, and libpq hands the password to OpenSSL anew in each: 3.4 to 4.3 ms of a login where Rust takes 0.7 to 0.9. It is also why the slowest answers of a service are SG's: the first requests, which find no connection open, log in all at once. Candidate: a driver of our own, which speaks PostgreSQL's protocol itself.
- **Values sent to PostgreSQL** (a million rows put in, a thousand commands in a trip, 1.15 / 1.14 times Go, 1.34 / 1.54 in processor and 1.13 / 1.12 in PostgreSQL's own). **Why**: our library: what a command carries goes as text, which SG writes and PostgreSQL reads back; what comes from it comes as its own bytes. Candidate: the values as bytes too.
- **Memory of what asks PostgreSQL** (14.9 / 15.8 MB for one connection, where the best holds 4.1 / 3.0). **Why: the system or the tools**: 11 MB are the libraries the system's libpq brings along: OpenSSL 4.7, GnuTLS 1.6, p11-kit 1.2, Kerberos 0.6, and the C library 1.8 more. SG's own part is 0.7. Candidate: as above, a driver of our own.
- **Long texts from PostgreSQL** (10,000 of 1 MB, 1.09 / 1.02 times the best in time and 1.25 / 1.00 in processor). **Why**, by what was measured of texts of 10 MB in the next row and not of these: most of it is libpq's own, which copies a value from the buffer it read into to its result, and we copy it from there; `tokio-postgres` lends it out of its buffer. Candidate: a driver of our own.
- **What a connection read last** (100 connections that each read a text of 10 MB, a second input: 9.74 / 8.65 times the memory of Go, 1.23 / 1.30 in time, 1.54 / 2.50 in processor). **Why**: our driver kept the values of the last row it had read, for the next row to be written over them, and so did a connection that waited in the pool, here 10 MB. Another 10 MB are the buffer libpq reads into, which never gets smaller; `tokio-postgres` keeps as much, `pgx` 2.4. Most of the processor is libpq's own: a program of C that asks the same of it alone took 1.18 s where SG took 1.58. **Mended since** ([4707](../design/decisions/2027-01-02.md#the-driver-of-postgresql-lets-go-sooner)): the values go when the rows have ended, and the program takes some 1,000 MB where it took 1,981 (Linux on the Mac). It came up in an input not seen before, so it is not in the numbers of this row.
- **A transfer on a connection that has gone silent** (`silent` of [what a service stands](../trials/server/outage/README.md), a second input: the connections that are open never answer again, and new ones do). Three or four requests in each round, which have two seconds, were not over after thirty. **Why**: our driver asks the server on a connection of its own to stop the command, and is heard; the rollback then waited for the answer of the stopped command on the silent connection, for as long as a command may take, 30 seconds unless the program says otherwise. No money was lost. **Mended since** ([4708](../design/decisions/2027-01-02.md#the-driver-of-postgresql-lets-go-sooner)): a connection that says nothing for half a second after such a request is let go of, and the slowest request takes 2.5 s where it took 30.0 (a Mac). That is not in the tables either.
- **More statements than are kept** (300 texts in turn, a second input, 1.20 / 1.41 times Rust). **Why**: our driver keeps 256 statements of SQLite, so each of the 300 is gone when its turn comes and is prepared anew, as with the 16 that `rusqlite` keeps; ours then looks through all 256 for the one used least long ago (0.9 µs of 20 on x86-64), and does what it does for every command. Candidate: an order that finds the oldest without looking. Of PostgreSQL we keep 256 too, where `pgx` keeps 512 and `deadpool` all: 300 in turn take 1.51 / 1.89 times the best and 600 take 1.16 / 1.43 times, and PostgreSQL, which prepares them again each time, works 2.64 / 2.86 and 2.48 / 2.79 times as much; `sqlx`, which keeps 100, takes longer still. A program can give a number of its own (`statements`). Candidate: 512 where it gives none.
- **Rows of ten kinds from PostgreSQL** (a million, half of what may be null, a second input, 1.58 / 1.22 times the best in time and 1.28 / 1.59 in processor). **Why**: `tokio-postgres` reads the connection in a task of its own, so rows arrive on one processor while another takes them apart; the fastest build that does not, `sqlx`, is ahead of us by the work we do for a row. Candidate: as with SQLite's rows, the list of values between the driver and the program.
- **Values of 10 MB out of SQLite** (a second input, 1.21 / 1.22 times Rust in time and 3.17 / 3.27 in memory). **Why**: a value is copied once, from SQLite into the row (16% of the processor); Rust's program reads SQLite's own memory. And our driver let go of the bytes of the row before only once the copy was made, so that three values stood side by side. **Mended since** ([4722](../design/decisions/2027-01-02.md#the-driver-of-sqlite-lets-go-sooner)): the bytes are written over those of the row before, and the program takes 23.0 MB where it took 41.7 (Linux on the Mac). A connection also kept what it had read last, as with PostgreSQL above: 100 that had each read a text of 10 MB held 1,026 MB, and hold 50. That is not in the numbers of this row either.
- **Long texts kept** (10,000 texts of 50, 100 and 200 KB, 1.12 / 1.12, 1.31 / 1.31 and 1.31 / 1.31 times the memory of Rust). **Why**: our library, a trade: the allocator gives a block past 80 KB pages of its own, in steps of 64 KB, and since such a block begins a huge page (choice 4436) most of what it leaves is held too: 4,000 blocks of 100,000 bytes held 1.32 times what they asked for and 4,000 of 200,000 bytes 1.21 times, where the C library held 1.00 and 1.01. Candidate: blocks of that size from the C library, as those past 256 KB that grow are, to be measured for every program.

## The library

- **Down the columns of a table whose rows take 8 or 64 KB** (each row a `List<double>`, on Linux, medians of six rounds in
  [4723](../design/decisions/2027-01-02.md#a-table-one-thread-fills-lies-in-huge-pages)): 1,000 rows of 1,000 take 4.2 ms where Rust
  takes 1.4 on a Xeon 8573C, 4.2 against 0.7 on an EPYC 9V45 and 2.8 against 1.8 on a Neoverse N2; 500 rows of 8,000 take 8.9 against
  3.9 on the EPYC and 19.3 against 4.6 on the Neoverse. Go takes about as long as SG. Candidate: none tried yet. **Why:** our library,
  and not settled: the allocator lays every block of such a size at the same place of a page of 4 KB, so the numbers of a column may
  push each other out of the processor's cache.

- **The memory of watching on macOS** (`Directory.watchAll`, slice 199, choice 2064): 13.0 MB while 100,000
  files come, against `fswatch`'s 6.6 MB, and 13.3 MB with a tree of 110,000 names watched against 5.9 MB, whose
  start reads the tree (274 ms). The watcher keeps each name under the folder with its node, about 65 bytes a
  name, since FSEvents' flags hold what happened to a file seconds before, before the watch too, and `fswatch`
  tells such a file as made. The delay is FSEvents' for both (12.4 ms against 11.5 ms at the middle); on Linux
  SG keeps less than `inotifywait`. Candidates: names kept in one block, as the paths of a folder share their
  start; a table of hashes with the folders kept apart, so that a folder deleted can still take its names out.
  **Why:** our library. The names are kept to tell a change truly where FSEvents does not, not for safety.

- **A start at a terminal of its own** (`Command.terminal`, slice 198, choices 2045 and 2054): `true` started at
  a pseudo terminal and waited for, 5,000 times, takes 0.99 s on Linux against 0.94 s for C started the same
  way, by `posix_spawn` with `POSIX_SPAWN_SETSID` (1.06 times; 1.02 at 1,000 starts, up to about 10 µs a start);
  against C that forks, SG is 0.89 times, and on macOS, where both fork, 0.91 times. Since 2054 Linux starts it
  by `posix_spawn` (it was 1.15 times C that forks, by `fork` and the careful child of 2034). Not looked into
  yet: the likely cause is what SG does around every start (the environment and the arguments copied into
  strings of C, the streams moved above 2, two more descriptors of the end kept).
  **Why:** our library, by what is known; no check of safety is on this path.

- **Large values over a socket of the machine** (the store of RESP on macOS, `redis-benchmark`, 50
  connections, values of 64 KB, choice 1972, slice 190, one run): over a `UnixStream` SG answers 30,000 SET
  and 38,000 GET a second where Redis over the same answers 47,000 and 88,000; over TCP the two are even (59,000
  and 55,000 against 54,000 and 59,000), and with small values SG over a socket of the machine is 0.73 times
  Redis as over TCP. Not looked into yet: macOS gives a socket of the machine a small buffer (8 KB), so an
  answer of 64 KB goes out in many pieces, each a wait on the loop; Linux was not measured against Redis.

- **A regular expression where the DFA reads every byte** (`grep` on the address, 1.22 times Zig's PCRE2,
  choices 1535, 1536, 1541, 1803, slices 164, 165, 173 and 174): since the hundred-and-sixty-fifth slice SG
  searches from the inner text (`@example.com `) as Rust's `regex` does and is at Rust's time (0.127 s
  against 0.129 s, a line read as bytes since slice 173); PCRE2's JIT, which makes machine code of the
  pattern and, since 173, checks no byte of the line, takes 0.104 s. `findAll` over 100 MB (measured again
  in slice 174, best of five against Rust's `regex::bytes`) is at about Rust's time where a pattern has a rare
  inner text (`\bcache\b` 0.009 s against 0.008 s), and ahead of it in any case since slice 174 (`(?i)error`
  0.013 s against 0.021 s), but behind it where the DFA reads most of the text: 1.85 times on
  `in [0-9]{4} ms: .*日本` (0.104 s against 0.056 s), 1.6 times on `GET /[a-z]+[0-9]+` (0.029 s against
  0.018 s), 1.4 times on `[a-z]+ [a-z]+`, whose inner text, a space, is almost everywhere (0.259 s against
  0.181 s), 1.55 times on `(?i)error [a-z]+` (0.039 s against 0.025 s) and 1.15 times on the address (0.102 s
  against 0.089 s). The candidate is a cheaper loop of the DFA; for `日本`, whose inner text is rare, where
  the time goes is not looked into yet. Since the package `regex` left `std` (slice 201, choice 2280) the DFA's table is read with the
  check of its index, which `std` alone could leave out (1803): `grep` over 100 MB takes 3 to 6 per cent more
  (`-c ERROR` 0.040 s against 0.039, the address 0.138 against 0.133, `日本` 0.054 against 0.051, best of five on
  macOS); **a check safety needs** until the compiler can see that `row + b` stays inside the row. These are the numbers of slices 164 to 201. Since then a DFA that stays where it is reads on in a quicker loop
  (choice 4348), and `in [0-9]{4} ms: .*日本` takes 0.11 s where Rust's `regex` takes 0.11 (EPYC 7763; 0.09 and 0.08 on the Mac); the others are to be run again.
- **A text in any case found nowhere** (`findAll` of `(?i)qz` over 100 MB, 1.22 times Rust's `regex`, slice
  174): 0.0061 s against 0.0050 s. The search holds sixteen places at a time to the two rarest bytes of the
  text, read from two slices made for each block; read from one window, the release build took Rust's time,
  but the checked build checked each sum of the index and lost its vector code. The candidate is a form that
  needs neither: one slice whose two places the compiler can see. `grep -c -i` of a word found nowhere is
  not slower (0.038 s against 0.044 s before; Zig 0.034 s, Rust 0.055 s).

- **Reading RFC 3339, and lines of a log** (`std/time` and `std/log`, 1.09 times Zig's hand-written reader on
  3,407,285 moments, 0.136 s against 0.125, and 1.09 times Zig on a million lines, 1.864 s against 1.708;
  choices 1673, 1677): each line read is copied into a text checked to be UTF-8, where Zig's `takeDelimiter`
  lends the bytes of its buffer, and `DateTimeOffset.parse` gives each part through a `Result`. A copy of a
  few bytes with stores of a fixed size in place of `memcpy` was tried and gained nothing. The log's line is
  made in a text and written by `fwrite` under a lock, Zig's straight from its buffer.

## The trials

- **`jq`: a call of a function of the filter** (choice 1819, slice 166): the machine of SG's `jq` makes
  each call of a `def` with a frame of `shared` values on the heap, and its continuation with them; a `def`
  ten million deep in tail position takes 0.91 s against Rust's 0.39 s and Zig's 0.43 s, a million deep
  0.16 s against 0.09 s, and a million `.[$k] = $i` 0.56 s against 0.31 s (slice 171's table). A quarter of
  the first was the touching of the stack at each call of the machine, whose frame may take more than a
  page, until slice 170 (choice 1836) touched it only near the bottom of the stack (1.23 s before). The
  same machine walks `..`: of `every number added`, 2.03 s against Zig's 0.98 s, the numbers are no longer
  the part that differs. The machines are the same algorithm; Rust's and Zig's frames are cheaper to make
  and let go. What would fix it: frames kept in a list of the machine's own and reused, a count changed
  without an atomic where a frame never leaves its thread.
- **`jq`: the memory of numbers read** (slice 171, choice 1837): a number read that is not a whole
  number of up to 15 digits keeps its literal, in all three. SG holds it in two blocks, the `shared`
  value and its text, where Zig holds the text in the same block: 100 MB of coordinates of 17 digits take
  859 MB against Zig's 589 MB, and the records, whose fractions are such numbers too, 713 MB against
  558 MB (614 MB before, when a fraction of up to 15 digits was its `double`; its `sort_by` 1.44 s, 1.23 s
  before). What would fix it, put to the author and left: a fraction of up to 15 digits held as its
  `double` in the three (its `double` found from its digits by one division, as for whole numbers), and
  SG's short literal kept in a `byte[24]` of its value.
- **`kv`: a log of 1 GB read back** (slice 175): 2.70 s against Rust's 2.37 s (Zig 3.24 s), the map's work
  and not the log's: without the sets and deletes the reading and the CRC-32 take 0.3 s. Slice 175 gave the
  slots of a table 32 bits of each key's hash (2.67 s against Rust's 2.16 s before, measured on a quieter
  run); what was left was the search itself, one slot after another where Rust's hashbrown looks at sixteen
  with one instruction. Slice 180 (choice 1882) looks at eight at a time, as hashbrown does: 2.45 s in 177 MB,
  from 2.60 s in 194 MB measured the same day.
- **`giftool`: colors given indices** (slice 179): `--unoptimize` of 2,000 frames takes 1.94 s against Rust's
  1.79 s, `-O2` of 300 whole frames 0.262 s against 0.252. Each pixel's color is looked up in a
  `HashMap<uint, nint>`, whose lookup took 2.5 times Rust's until slice 180 (choice 1882) looked at its slots
  eight at a time and hashed a key of four bytes in one block (2.08 s and 0.275), and slice 181 (choice 1893)
  hashed it with a folded multiplication: a hundred million lookups 0.16 s, Rust's std 0.39 (before, 2.22 s and
  0.288). What is left is the loop that writes each pixel's index, and the encoder.
- **`lox`: fields and methods** (slice 181): `properties` 0.366 s against clox's 0.224, `zoo` 0.287 against 0.169,
  `invocation` 0.240 against 0.153, with the place in the code in a local in both. clox keeps a string's hash in
  the string and finds a field in one slot by comparing addresses; SG's `HashMap` hashes the handle of the name
  and goes from the control bytes to the index to the entry. Choice 1893 took SipHash out of it (0.75 s before);
  bounds checks on the stack, the frames and the code are about a quarter of what is left.
- **`lox`: the place in the code read through the frame** (slice 181): as the book writes clox, `ip` read through
  the frame at each byte, `equality` takes SG 3.41 s and clox 2.10. clox keeps the frame in a register; SG has no
  pointer local in safe code, and loads the list of frames, the frame and its `ip` at each byte. With `ip` in a
  local in both (choice 1894) the two take the same time.
- **`lox`: calls and objects** (slice 181): `fib(35)` 0.820 s against 0.658, `trees` 1.597 against 1.129 in 100.7 MB
  against 84.2: the checks, and an object as large as the largest variant of the enum `Obj`. What would fix the second: the large payloads of `Obj` (a class's and an instance's `HashMap`) held behind a `T*` in the program; values stored at the size of their own variant are not taken into the language (choice 2311).
- **`gifsicle`: the LZW encoder** (sg-gifsicle, choices 1895-1905): reading and writing again, without
  options, against gifsicle 1.99 as Homebrew builds it (median of seven): a 4000 by 4000 GIF 0.108 s against
  0.096, 3000 by 3000 of noise 0.295 against 0.244, blocks 0.088 against 0.081; reading alone is at C's time
  (0.042 against 0.041, 0.062 against 0.057, 0.035 against 0.037). Every write goes through it, so
  `--colors` (1.08-1.14 times) and `--lossy` (1.09-1.19) carry it; the dithers are faster than C's (0.88-0.91).
  Not the checks: the C of the port with no index checks takes the same time. clang puts the lossy search,
  called once, inside the encoder, and the loop that finds the longest code then keeps the bases of the five
  arrays of nodes on the stack: 3.85 billion instructions against C's 3.19 on the noise. With the lossy search
  kept out (`noinline` in the C), 3.52 billion and 1.17 times on the noise, 1.04 on the large GIF. The nodes
  as one array of structs, as C keeps them, were slower (1.33 times). What would fix it: a way for the program
  to keep a function apart, or an encoder written as two functions, the lossy one and the plain one.
- **`gifsicle`: compressing a frame again and again** (`-O3`, `-U -O2`, `--lossy`, sg-gifsicle's
  `tests/measure.py`): 1.23 to 1.31 times Homebrew's gifsicle on animations of 300 and 2,000 frames with `-O3`
  and `-U -O2` (`-O3` of 2,000 0.769 s against 0.589), 1.14 with `--lossy=80 -O2`. Sampled: the encoder above is most of it, and about 3% is the table of codes
  of 100 KB each compression makes and fills (its arrays start at zeros and -1), where C takes the memory as
  it comes. Built in place by hand in the generated C, without the temporaries of the struct literal, it took
  the same time. Screens of 16 bits, as C keeps them for fewer than 65,535 colors, gave 1.5 to 2%.
- **`gifsicle`: memory on animations** (sg-gifsicle): 1.2 to 1.7 times gifsicle's (2,000 frames read and
  written 14.8 MB against 8.8; `-O3` 36.2 against 22.2). The port reads the whole file into memory, where C
  reads it from a `FILE` (2.5 MB here), and macOS's allocator keeps more of what the port frees, many smaller
  blocks: the most it holds at once in `-O3` is C's (14.9 MB against 14.6). The program is 3.3 times
  gifsicle's size, stripped (666 KB against 201).
- **`kv`: the memory of a million gets, sets and deletes over 100,000 keys** (slice 175): 35.4 MB against
  Rust's 24.6 MB and Zig's 20.2 MB, in the same time. Not looked into yet.
- **`jq`: a text of 100 MB** (`length`): 0.30 s and 222 MB against Zig's 0.21 s and 113 MB (Rust 0.13 s,
  331 MB): the text is read whole into the reader's buffer and then copied into the value; Zig unescapes
  it from the buffer into the value once.

## Compiled code

- **A lambda that waits** (choices 3041 and 3042, measured on 7 December 2026, again once [the numbers of an
  async function were variables of C](../design/decisions/2026-12-07.md#the-numbers-of-an-async-function-as-variables-of-c),
  choice 3049, and once more after choice 3056): an awaited async function given a lambda that awaits,
  `await each(n, i => await work(i + round))`, takes 1.8 times the loop written by hand in the async function
  around it (21.8 ms against 12.0 ms for 100,000 items 200 times; 1.77 and 1.81 times at 1,000 and at 10,000,000
  items), and the time of the same code written as named async functions of the same depth, `main`, `eachAt`,
  `stepAt`, `work` (22.2 ms; 0.94 to 0.98 times). **Why: our code.** The lambda is an async function of its own,
  so one more frame is started and polled at each call; writing its steps into the machine of the copy that awaits
  it, as the body of a lambda that does not wait is put in its place, would save that frame (not tried). Until
  [choice 3056](../design/decisions/2026-12-07.md#a-for-and-an-iterator-that-wait) it took 1.2 times the named
  functions: at each item it read the address of what it reaches out of the copy's frame, wrote it into its own
  frame and read it back from there; that address is given to its machine each time it is polled now, and the
  copy keeps it as a variable of C. A lambda that does not wait, given to the same function, took twice the loop
  by hand until it held a copy of the number it reads instead of its address ([the
  change](../design/decisions/2026-12-07.md#a-lambda-holds-a-copy-of-what-it-only-reads)), and takes 2.6 ms now; the
  loop by hand, its numbers variables of C since choice 3049, is summed by the C compiler in closed form and takes
  no time to measure.

- **A loop whose body waits, over an iterator function** (choices 3043 and 3044, measured on 7 December 2026,
  choices 3057 to 3059): in an async function, `for x in upTo(n) { sum += await work(x + round) }` takes 2.5 times
  the loop written by hand, `for i in 0..n { sum += await work(i + round) }` (26.9 ms against 10.8 ms for 100,000
  items 200 times; 2.6 times at 1,000 and at 10,000,000 items). Over an iterator function that waits, `await for x
  in worked(n, round) { sum += x }` takes 1.5 times the loop by hand (15.8 ms against 10.8 ms), and 2.4 times when
  its body awaits as well (26.4 ms against 11.1 ms), although that loop does more than the first. **Why: our code.**
  The copy of the iterator function and the body of the loop are async machines of their own, each started at each
  item, writing what it is given, its place and its result into its frame and reading them back, where the loop by
  hand polls one machine. A machine that is awaited could take what it is given as arguments of C and write its
  frame only when it waits; that is a direction, not yet a plan. The first case took 3.2 times the loop by hand
  until the loops of a machine were made loops again, each entered only at its top, and the place a machine is at
  written into its frame only where it waits
  ([choices 3058 and 3059](../design/decisions/2026-12-07.md#the-loops-of-a-machine-made-loops-again)): before,
  the jump of the machine's `switch` into the middle of a loop left the C compiler no loop to keep in registers.
  A body that does not wait costs nothing: such a loop in an async function takes the time of the loop by hand and
  of the same loop in a function that does not wait (1.55 ms).

- **A small function not put in the place of its call** (the package `unicode`, slice 202): `codeAt`, the code
  of a character decoded from three or four bytes, was called, not inlined, by the C compiler, at each character
  of the quick check of the normal forms, and the call took a fifth of the time. **Why: our code.** Each
  function of SG is a `static` function of C with the place of its caller as one more argument, and a body with
  a check of each index is past what clang inlines at `-O2`. Since slice 203 (choices 2297-2299) a function of
  at most four statements and no loop is written `static inline`, and clang puts it in place: NFD 0.715 s →
  0.685 s, NFC 0.830 s → 0.795 s. What is left: a larger function is still left to clang's own measure, since
  eight statements made Lox's `equality` with `--ip-local` 1.08 times slower; and `codeAt` and `sizeOf` of two
  lines, put in place, still take 1.08 to 1.10 times the decoding written out, so the package keeps decoding in
  place. Not looked into yet: what the C of a `?:` and of the caller's place costs once inlined.

- **Bytes read one index at a time** (`hash`, choice 136): `data[at] | data[at + 1] << 8 | ...` checks
  each index, the C compiler cannot join the reads, and the program takes 3.5 times the time of C. Cutting
  the window first (`data[at..at + 8]`) already takes the time of C, and `ulong.fromLittleEndian` (301)
  does too, in the checked build as well. What is left: a hint from the checker where it sees the pattern.

- **Overflow tests on a product in a loop, in a checked build** (`vector` 1.6 times): `xs[i] = xs[i] * 3 +
  1` tests the product and the sum of an item, whose size nothing tells before the loop, and the tests
  keep the C compiler from working on several items at once. A release build has none, and the tests are
  real. No candidate yet. The rest of this entry is done: the overflow test of an index (`hash`, 1.23
  times) since the fifty-second slice (309), and the test of a sum kept in a loop (`buffer` 2.6 times,
  `vector`'s `sum += x`) since the fifty-third, which runs a loop without it for as many rounds as the sum
  has room for (315); the checked `buffer` now takes the time of C. A sum in a `while`, in a `for` over
  the parts of a text, written `sum = sum + x`, or in a loop with a loop inside or with a call keeps its
  test (316, 317); none of the measured programs has one where it costs.

- **Wrapping arithmetic in a loop that is only arithmetic** (`vector`'s first version, 1.28 times): C may
  assume a signed overflow never happens and turn `i * 7 + round` into a counter; wrapping is defined, so
  the C compiler keeps the arithmetic. Rust pays the same. No candidate yet.

- **Compiling a function with many lines of `print`** (found in slice 181, looked into on 2 December 2026,
  choices 2594-2597): a `main` of 1,000 `print`s of four values took Apple's clang 21 14.4 s at `-O2` and 6.4 s
  at `-O0`, GCC 14 on Linux on arm64 up to 24 s at `-O2`, a time that grows with the square of the lines. Not
  the buffers of the formatted values, as was first written here: lines of four `{n}`, which have none, took
  23.8 s. At `-O2` the C compiler put the runtime's writing of each piece (`sg_out_put`, and the digits of a
  number) in the place of each of its 9,000 calls, a `main` of 38,017 blocks; at `-O0` Clang's GlobalISel, which
  makes the code of Arm, takes the time. Now a function whose lines of `print` call more than 256 pieces calls
  twins of them that are not put in place, and a debug build by Clang is made without GlobalISel: the same `main`
  takes 1.9 s for release and 1.0 s for debug, and a function with fewer lines is compiled as before, byte for
  byte. Left: GCC on arm64 schedules the code of a long function before it gives out the registers
  (`-fschedule-insns`, which GCC on x86_64 does not do at `-O2`), 13 s for a thousand lines of four fractions,
  4.5 s without it; leaving it out would change the code of every program, so it stays. Not looked into: other
  parts of the runtime put in place a thousand times in one function.
- **A loop put into a large function** (`giftool`, `-O2` of 2,000 frames, slice 179): 0.852 s without checks
  against 0.716 s with them. Clang puts the function that finds the pixels that changed into the one that calls
  it when the function is small, as it is without checks, and the loop is slower compiled there; with checks it
  stays a function of its own. Not looked into further.
- **Several owners** (`tree`, 1.53 times C with plain pointers, choice 354): of the 0.033 s, the atomic
  counts are about 0.010 s and the checks of the borrows about 0.003 s; the rest is the larger blocks and
  the owner taken and let go at each step up the tree. Candidates: counts that are not atomic in a
  program with no tasks, which the compiler now knows (`SG_THREADS`, 378; the design keeps them atomic,
  348), and fewer owners taken on a walk (an owner
  of the parent is needed only because a `weak` look gives one).

- **Handing a buffer to C across calls** (`deflate`, 1.04 times C, choice 543): zlib reads its input
  between calls, and `buffer.pointer()` lasts only for one (523), so the `Deflater` copies each piece into
  raw memory a byte at a time, and copies what zlib wrote back the same way. Candidates: `Memory.copy`
  between a slice and raw memory, which compiles to `memcpy`, and a buffer lent to a value for as long as
  the value lives (a `raw` view that carries a borrow).

- **Checking that a line is UTF-8** (`netlines`, 1.22 times `getline`, which checks nothing; 1.09 times, and 0.89 without
  the check, when the check was measured, choice 493; 1.14 before 1550; `lines` takes 0.79 times with it): the reader checks its block at
  once (491), with sixteen bytes at a time while they are ASCII (492), and goes straight to the first byte
  past ASCII among them (1550), about 10 GB/s on a log with a character past ASCII every forty bytes; the
  check is still some 0.01 s of the 0.09 s. The output a program keeps of another (`capture`,
  1.49 times reading the pipe in C, 1.02 without the check, choice 612) has the same check, 0.1 s for 626
  MB. Since choices 2421 to 2426 (29 November 2026) the check is
  one with vector instructions, as `simdutf` does: NEON on ARM64, SSSE3 or, since choice 4413, AVX2 on x86-64, which the
  program asks for once with `cpuid`; a loop of `string.fromUtf8` checks such a log at 12.4 GB/s on macOS where it took
  6.8, and Chinese at 12.4 where it took 1.0 (Zig's `std.unicode.utf8ValidateSlice` 3.1 on both;
  [the table](library.md#utf-8)). `capture` was not measured again. `netlines` was, on 30 December 2026: 0.102 s against 0.081 s
  (1.25 times in the middle run of thirty, for 1.39 times the processor and 2.5 MB against 2.0); on eight servers with Linux 1.72 to 1.97 times.
  It had come to 1.45 times, and 1.94 to 2.46 on the servers, since the block of a connection's reader starts at 4 KB and not at 64 (choice 1736):
  what had come was fetched 4 KB a call. The block now grows to 16 KB where much comes at once
  ([choice 4553](../design/decisions/2026-12-30.md#the-block-of-a-connection-grows-where-much-comes-at-once)); to 64 KB it would take 1.14 times,
  and hold three times the memory where many connections send much at once. **Why**: a check safety
  needs, which Zig built ReleaseFast does not run on a line.

- **The size of a program without an operating system** (`kernel`, 2.31 times the same kernel in C, 5168
  bytes against 2236, choice 924): the runtime's part is fixed, about three kilobytes: its own `vsnprintf`
  writes each `$"..."` and each panic, the text of a panic carries its place and the line with a caret, and
  the message is checked to be UTF-8 before `onPanic` has it. Candidates: writers of each kind of value
  called directly instead of a format read at run time, and a short panic (the message and the place
  without the line) for a build that asks for it, as Rust's `panic_immediate_abort` and
  `-Zlocation-detail=none` do.

- **An owner of an interface that may be missing takes three words** (`IShape*?`, choice 2928): an `IShape*`
  is two words, where the value lies and the table of its type, and the `?` adds a flag beside them, 24 bytes
  where 16 would do, in a field, in a list and where it is passed. Not measured as time: it is seen in the
  layout, and a chain of nodes that each hold an `INode*?` takes 8 bytes more for each link. **Why: our
  code.** A `T*?` is the pointer, with the address of zero for the missing value; the same holds for the first
  word of an `IShape*`, but every place compiled code tests, makes and opens a `T*?` would have to know the
  two-word form. To be done alone, with a measurement of a list of such owners before and after.

- **An async method that wraps another through an interface takes its room at each call** (choice 2940): a
  call of a method that does almost nothing through an interface costs 2.1 ns, through a wrapper of a type
  that is known 2.9 ns, and through a wrapper that awaits it through an interface 6.8 ns, 11.4 ns two
  wrappers deep (6 December 2026, an M-series Mac, the median of seven runs of 100,000,000 calls). The 4 ns
  of each level are the room the wrapper's frame takes from the stack of its task and gives back, which
  nothing allocates but which is done again at every call. **Why: our code.** The frame of the wrapper lies
  where it lay at the call before, so its room could stay with it between two calls of one place; the caller
  would tell a frame it has used from a new one. Against one read of the system, 370 ns, it is 1%; to be done
  when a program shows it.

## Tasks, async and signals

- **A deep recursion in a program that unwinds a panic** (choices 2619, 2630, 2635, 2692, macOS, against the same
  program built before the change, the median of five runs): a program with a `TaskGroup` drops what each frame
  holds as a panic unwinds, so its locals carry cleanups and it is compiled with `-fexceptions`. It is 6 per cent
  larger (the jq trial with a group added), the three servers of the lane 10 to 16 per cent. The flag is not what
  costs: the same C compiled without it takes as much. A recursion of two million frames that each hold a text
  costs nothing measurable, and the HTTP server answers as many requests under `wrk` (113,000 to 116,000 a
  second, against 107,000 to 116,000). The drop of a value nested ten million deep took 0.91 s against 0.75 s and
  1,605 MB against 1,125 MB, the frames of its recursion larger with cleanups (208 bytes a level against 144);
  since 2692 such a value is dropped past 256 calls from a list on the heap, and the trial with a group takes
  0.82 s and 1,074 MB, against 0.86 s and 1,530 MB just before (the same as the trial without a group, 0.71 s and
  1,074 MB). A program without a `TaskGroup` is compiled as before. **Why:** our compiler (the C it writes) and
  Clang's inlining.

- **A hand-over through `wait` and `notifyOne`** (choices 2382-2388, against C on the system's own wait, best of
  five runs): two tasks that hand a number back and forth, each waiting for the other, take 3.48 µs a round on
  macOS against 2.64 µs for C on `os_sync_wait_on_address` (1.32 times; 3.32 against 2.83 µs at 10,000 rounds),
  and 21.6 µs against 19.9 µs for C on `futex` in a Linux virtual machine (1.09 times). `lock ... when` takes
  about as long as `wait` (3.53 and 21.8 µs). A wait sleeps in one of 256 places chosen by its address, each a
  mutex and a condition of the system, where C sleeps on the address itself; the C has no count of sleeping
  threads, which the panic of every task waiting needs. Since 23 December (choice 4098) a wait looks for some
  microseconds before it sleeps, and two tasks on two cores that answer each other at once seldom sleep: a round
  takes about 0.1 µs on macOS (0.021 s for 200,000, 0.716 s just before) and 0.17 µs on Linux (0.033 s, 4.402 s
  before), where C that sleeps each time was at 2.64 and 19.9 µs. What is left of the difference is in waits that
  do sleep. A candidate for them: the system's wait for a value of 4 bytes (Linux) or of 4 and 8 (macOS,
  Windows), with a count of sleepers kept beside it for that panic. **Why:** our library.

- **The count of waiting tasks, where a consumer of a `select` sleeps often** (choices 2002-2010, slice 193,
  macOS, against SG before the slice, the median of fifteen runs): two producers on threads and a consumer that
  takes their items with a `select` over two channels of 64 take 4 per cent longer (1,011 ms against 971 ms for
  10 million items), a ping-pong of two async tasks 2 per cent; the servers of the lane on Linux, and the other
  programs measured, are within the noise. Each sleep takes the thread off a count shared by every thread, under
  the sleeper's lock, which the producer that wakes it takes too. A candidate: a count of the threads of the
  pool folded into the word the pool keeps (`sg_pool_state`), and a way to take a thread off outside its lock
  without a panic that is wrong; neither is in sight yet.

- **A read given a token** (`trials/server`, `--idle-limit`, the 158th slice, choices 1720 and 1724): every wait
  of the network given a token goes on the token's list and off it under the clock's one lock, which every
  thread shares, so the store with a limit on each request gets 3.2% fewer answers with 50 connections and 3.9%
  fewer with 1,000, and a p99 a tenth higher (76 against 72 µs, 1.18 against 1.08 ms). `cancelAfter` itself is
  one atomic write. A list of waits for each thread, or a token that takes its waits only when it is
  cancelled, would take the lock away.

- **The network the async way, against Tokio and Zig** (`net`, choices 1689 and 1708-1714): since each thread
  has a loop of the network of its own (the 157th slice), a stream of 1 GB in pieces of 64 KB takes 0.140 s
  against 0.153 s for `tokio`, and 50,000 connections one after another 4.000 s against 3.972 s for Zig (1.01
  times); datagrams take 1.03 times Zig's threads. Where the two ends talk inside one program, see below. A
  red line since 22 November 2026: on the network SG is never to be worse than the best rival, under load or
  not.
- **Two ends that talk inside one program** (`net`, `echo`, `udpecho`, the 157th slice, choices 1708-1714): the
  echo of 64 bytes, server and clients tasks of one program, takes 1.546 s against 1.185 s for `tokio` (1.30
  times; 1.208 s before the slice), 1,000 connections at once 0.959 s against 0.765 s (1.25 times; 0.788 s
  before), and on Linux the datagrams of `udpecho` take 0.78 s where they took 0.41 s, now C's time. A socket
  goes on the loop of the thread with the fewest, so the two ends of a connection lie on the loops of two
  threads, and every message wakes the other's core, which slept in its loop, and reaches it with cold caches;
  `tokio` waits on one loop, whose thread runs both ends. Put on one loop, the sockets of `udpecho` take 0.45 s
  and those of `echo` on Linux 0.44 s, but then a server with outside clients is not spread over the cores, and
  putting a socket on the loop of the thread that first waits for it spreads neither (50 connections of the
  store get 382,000 answers a second). A socket that goes over to the thread its task waits on takes 60% off the
  echo of one connection and 8% off datagrams without io_uring, gives a server that is asked from outside nothing,
  and made a client with two connections nearly twice as slow on some machines, so it was not taken
  ([4646](../design/decisions/2027-01-01.md#a-socket-stays-on-the-loop-of-its-first-thread)). With io_uring, which
  Linux uses where it is allowed, connections do not wait on these loops. Candidate: a thread that looks at its
  loop a little longer before it sleeps while another thread works, which a first try of 50 µs made the tail at a
  fixed rate worse with (below).

- **Each connection of async code holds 1.4 KB** (`net`, choice 1690): 1,000 connections at once, a task
  on each side, hold 3.8 MB as `tokio`'s, but each further connection costs 1.39 KB against 0.80 KB for
  `tokio` and 0.51 KB for Zig. Most of it is the frames of the two tasks, 672 and 560 bytes, which keep
  every temporary of the function in a field of its own and, in the room of the call of the network, a
  wait whose delay (72 bytes) only a wait for the clock uses. Candidates: temporaries that are never alive at
  once share a field, as the calls of the network now share one, and the wait for a socket carries only what
  it uses.

- **A server on more than one core** (the server lane, [Servers](server.md), choices 1698 and 1708-1714): since
  each thread of the pool has a loop of the network of its own and a socket stays on the loop it was put on (the
  157th slice), 50 connections with a request in flight on each get 1,342,000 answers a second from SG's store,
  against 1,478,000 from C's thread on each core (0.91 times) and 903,000 from Zig's (1.49 times Zig), where
  they got 578,000 before; with 1,000 connections 1,331,000 against C's 1,503,000 (0.89 times). Not looked into
  yet; C has a listener on each thread and no pool, so no task moves between threads.
- **The tail with 1,000 connections and 16 requests in flight on each** (the server lane): the answers a second
  are those of the others (2.0 million, the load's own limit), but p99 is 15.8 ms, against 10.5 ms for C and
  11.3 ms for `tokio`: some connections wait while others are served. Candidate: a look at the slot of the last
  task woken, which runs a woken task before those waiting.
- **A server that takes each connection through one task** (the server lane): with a connection for each
  request SG answers 171,000 a second, as many as `tokio`, against Zig's 200,000 and C's 203,000, with the least time of the processor of all
  (4.0 ms for each thousand, C 9.3, Zig 14.6): every connection goes through the task that holds the list of tasks, a
  task to take the next connection and one for the connection, and `Task.whenAny` looks for the task that ended
  through the list and moves those after it, so a server with many connections pays for each that ends.
  Candidates: a group of tasks that takes its ended tasks out by itself, which a server hands its connections
  to, and `whenAny` that finds its task without a search.
- **One connection with 16 requests in flight, and memory** (the server lane; one run, which the median of three
  is to confirm): one connection with 16 requests in flight on it gets 477,000 answers a second from SG and
  580,000 from `tokio` (504,000 before the 157th slice, by the median of three); 10,000 connections that each ask
  once a second hold 53.2 MB in SG and 47.8 MB in `tokio`, and 1,000 connections with 16 in flight 10.0 MB
  against 9.8 MB; in the long run of 30 minutes (1,000 connections, each opened again after 1,000 answers, with
  the runtime before the 157th slice) SG holds 22.2 MB and `tokio` 13.3 MB, neither growing. Not looked into
  yet.
- **The tail at a fixed rate since a loop on each thread** (the server lane, the 157th slice, choices
  1708-1714): with 100 connections at 70% of the slowest's answers a second over HTTP, p99 is 1.01 ms in SG
  against 195 µs in hyper (441 µs before the slice), and with 10,000 idle connections beside 100 busy ones 805
  µs against 339 µs for `tokio` (364 µs before); 10,000 connections that each ask once a second wait 6.8 ms at
  p99, against 2.1 ms for Zig and 3.0 ms for C (1.9 ms before). C, with a loop on each thread too, has a p99 near
  SG's in the first two (997 and 668 µs), and the p50 is lower than `tokio`'s (51 µs against 67): a request that
  comes to the loop of a thread that is busy, or asleep in a core of the virtual machine that takes about a
  millisecond to wake, waits, where with one loop any thread awake took it. Neither a look at the loops of the
  other threads before sleeping, nor a look at its own for 50 µs more, nor the watch taken out mended it (each
  measured, the first two worse). Since 28 December 2026 a thread with nothing to do hears of the ready sockets of
  every loop where the tasks take 40 µs or more (an epoll of the loops' epolls, choice 4426). With tasks as short as
  these it made things worse, so they are as they were; to be measured on a machine of its own before more.
- **100,000 idle connections are not quite idle** (the server lane): in 10 seconds with every connection silent
  SG spends 0.42 s of the processor, `tokio` 0.32 s and C 0.21 s. Not looked into yet.
- **The breaking point of the store** (the server lane, the 160th slice, choice 1760): with two cores for the
  server and a load that rises by 25,000 requests a second every 10 s, SG's store answered at most 404,000 a
  second in time, against 474,000 for C and 449,000 for `tokio`. A profile with the kernel at a fixed 350,000 a
  second found SG reading its sockets with `read`, which on Linux goes the longer way through the kernel (with
  SELinux on, as in the virtual machine of the measurements, a check of the policy on every read); C and Rust
  call `recv`. Now `recv` reads a socket and `read` only the pipe of another program: the processor for the same
  load fell by 8% (968 ticks of 10 ms in 8 s to 888; Rust 906, C 800), and the store answers 449,000 a second in
  time (C 474,000, Rust 449,000), the HTTP server 470,000 (C 499,000, hyper 321,000 in that run; 438,000 for SG
  before). What is left, 11% more of the processor than C at that rate, is in the runtime: a fill of a reader
  takes the lock of the socket's slot twice (whether it is dry, and marking it dry), a wake is a compare and swap
  on the task, and the parsing in SG takes about 2.5 times C's. Most of it is in the processor's own time (165
  ticks against C's 106; in the kernel 720 against 693). A look at the slot without its lock saved 1%, within the
  noise, and the watch every millisecond, a pool that never steals and `TCP_NODELAY` changed nothing (each
  measured); the parsing and the wake are the candidates left.
- **Each answer of the file server, past the disk** (the server lane, the 177th and 178th slices, choices
  1861-1873): with files of 1 KB and 50 connections SG answers 452,000 a second against C's 637,000 (0.71 times),
  with 1,000 connections 409,000 against 649,000 (0.63), 404s 885,000 against 1,259,000 (0.70) and 304s 514,000
  against 713,000 (0.72), measured on 25 November; SG takes 6.6 ms of the processor for every thousand answers of
  1 KB, C 4.5 (1.45 times), and 3.1 against 2.1 for a 404. The 178th slice took one walk of the path and one close
  away from each file (`File.openRegular` and `reader.info()`, 1873: 0.66 and 0.52 before); a file of 1 KB still
  makes five calls of the system more than C's six, two of them the look through `O_PATH` that keeps a FIFO from
  being opened, which Linux 7.2's `OPENAT2_REGULAR` would make one. The rest is SG's own code, measured function
  by function on `/ping` (25 November): spread over some 25 functions of `std/http`, the tasks and the loop,
  none above 1.5% of the time. Two were taken away after 1873 (`indexOf` of a byte through `memchr`, and the
  wait for a socket on its token's lock rather than the clock's): `/ping` 1.35 million answers a second
  against C's 1.40 million (from 1.22), 404s 955,000 against 1.18 million (from 914,000). With 100 files of 64 KB and 1,000 connections SG
  answers the most of the four (196,000; C 128,000) but its p99 is 48.6 ms against C's 11.3. Candidates:
  `OPENAT2_REGULAR` where the kernel has it; what is left of SG's own code is small steps, not one.
- **A range read through a reader** (the server lane, the 177th slice): 4 KB at random places of a file of 1 GB
  get 216,000 answers a second from SG against C's 511,000 and Zig's 393,000. SG's server seeks its reader and
  reads, and each range then read 64 KB where the others read the 4 KB they send. Since choice 4398 a reader
  that was moved far reads what is asked for and no more, and a part of a file goes from the system's cache to the
  socket with no copy: [`large-range`](network.md#a-server-of-files), beside Go, Rust and nginx.

- **Eight tasks that spin on one queue** (`queue`, 1.39 times on macOS and 1.42 on Linux, choice 859): four producers and four
  consumers of `examples/queue`'s queue take 0.475 s against 0.341 s for the same queue in C. The loop of a
  producer is the same instructions as C's (one more for the bound of the list), and neither taking that
  test out, nor laying the queue and the counter out on the heap in C as SG lays them, nor giving the
  counter a line of the cache of its own changes either time; with two producers and two consumers SG
  takes 1.10 times C. What is left is where the eight threads that spin run on a machine of twelve fast
  and four slow cores, and in which order they start. Candidate: compare the order and the moment each
  task starts with C's, and the cores the threads land on.

- **A signal raised by the program wakes the relay** (`signals`, 1.27 times on macOS and 2.36 on Linux,
  choice 792): the handler writes each signal into the pipe, so the thread that waits for the pipe wakes
  and takes the lock even when `raise` has handed the signal on itself; without that wake the program
  takes the time of C on macOS and 1.16 times it on Linux. Candidate:
  the handler of a signal the thread raises itself keeps the kind in a variable of the thread, which
  `raise` hands on, so the pipe is left to signals from outside. Whether a handler may write a variable
  of the thread in every case is to be checked first.

- **Starting a task that ends at once** (`async`, 1.06 times C, choice 430): a task that never waits
  still takes its allocation and the atomic steps of a task that might be woken from another thread.
  Candidates: a task that ends before it first waits could skip those steps, and its block could come
  from a list of freed ones.

- **Reading the input the async way** (`asynclines`, 1.19 times C, choice 439; 1.37 before choice 491, 1.28 before 1550): a line the block holds
  is read in place, but each block of 64 KB is filled on a thread of input and output, and the task is
  woken through the pool after it: about 12 µs a block, 0.023 s of the 0.035 s. Candidates: the thread
  fills the next block while the task reads this one (reading ahead), a larger block for a reader read
  the async way, and a task that goes on on the thread that woke it.

- **Taking tasks out of a list** (`tasklist`, 1.26 times C, choice 451; the same tasks awaited one by one
  take 1.06): each list makes a group with a mutex and a condition, and each task takes its lock once when
  it ends and once when it is taken. Candidates: no group for a list whose tasks had all ended when they
  were added (a count is enough), a group kept from a list that ended for the next one, and room for the
  tasks reserved at once when the list is filled in a loop.

- **Waiting for the network the async way** (`echo`, 1.08 times C on macOS, for 1.48 times the processor, and 7.5 times on Linux in a
  container, choices 478, 674, 688, 700 and 1708-1714; 1.00 and 0.91 without async): since the 157th slice each
  thread of the pool waits on a loop of its own, and the server's end and the client's of a connection lie on
  the loops of two threads, so each message wakes the other's thread (0.89 times C on macOS and 7.2 times on
  Linux before); see the two ends that talk inside one program, above. Put on one loop, the sockets take 0.44 s
  on Linux, against 0.60 s now. Most of the distance from C on Linux is the C's: blocking threads woken by the
  system directly are cheap there (0.080 s), and Tokio was 5.5 times C too.

- **Datagrams the async way** (`udpecho`, 1.07 times C on macOS and 1.05 on Linux, choices 664, 674, 688,
  700 and 1708-1714; 1.01 and 1.00 without async): what is left of `echo`. On Linux the datagrams took 0.55
  times C with one loop, before the 157th slice. Candidates: those of `echo`.

## On Windows only

- **The calendar against the same algorithm in C** (`dates`, 1.16 times on Windows, choice 1077): on Windows
  the C takes a moment apart by hand with Howard Hinnant's `civil_from_days` (Windows' `gmtime_s` refuses a
  moment before 1970), and SG's calendar, written in SG in the language's own module, takes 0.123 s against
  0.106 s; the checked build takes 0.303 s. On macOS the C calls `gmtime_r`, which SG passes (0.29). Not
  looked into yet. Candidate: compare the C the back end writes for the calendar with the C by hand, and
  what the checked build tests in it.

- **Listing a folder on Windows** (`listing`, 1.14 times `FindFirstFileExW` in C, choice 1077; 0.99 on
  macOS): SG takes 0.316 s against 0.276 s, both with the same call and the names turned into UTF-8. Not
  looked into yet. Candidate: what SG does for each name besides (the kind of the entry, the check of the
  name) and the size of what it asks of each call.

- **The echo on Windows** (`echo` and `echosync`, 1.12 and 1.13 times C's threads with blocking sockets,
  choice 1077; 0.89 and 0.99 on macOS): eight clients sending 64 bytes and waiting for them, 20,000 times,
  through the loop of `\Device\Afd` and a completion port, against a thread for each connection that blocks
  in `recv`. Not looked into yet. Candidate: the round trips of a read that finds nothing and waits, against
  Tokio's numbers on Windows.

## The interpreter

- **The interpreter keeps every item in a cell of its own** (measured on 19 November 2026): a `List<T>` or
  a `T[N]` holds each item as a value on the heap of its own (`Rc<RefCell<Value>>`, about a hundred
  bytes), so that an item can be lent. A list of 64 million `int`s that a const builds while the program
  is compiled took 13 GB, where compiled code holds it in 256 MB, and a `byte[N]` takes about a hundred
  times its size. This touches programs run by the interpreter and the consts every build finds, not
  compiled programs. Candidate: hold plain data (numbers, `bool`, `char`, and structs and arrays
  of them) as its bytes, laid out as C lays it out, as Rust's evaluation of consts does (an allocation of
  bytes, with a mask of the bytes set and a table of the ones that hold a pointer); `raw.rs` already reads
  and writes values in that layout. Zig keeps an array of bytes as one slice of bytes too. The work is in
  how the interpreter lends an item that is no longer a cell, so it is a choice of its own. Chosen on
  3 December 2026 for lists, arrays and slices of numbers, `bool` and `char`
  ([the items of a list in the interpreter](../design/decisions/2026-12-03.md#the-items-of-a-list-in-the-interpreter),
  2658-2662), and done the same day: such items are kept as their bytes, sixteen million bytes in 21 MB where
  they took 1.4 GB, a `long[N]` in 8 bytes an item, and every program measured as fast or faster. What is
  left is a list of structs, of texts and of nullable items, still a cell for each item, and a list of bytes
  one of whose items is lent to change, which becomes cells.

- **A turn of a loop in the interpreter takes 138 ns** (measured on 3 December 2026, macOS, an M3 Max, built
  for release): `for i in 0..N { total += i & 1 }` with N of 16,777,216 takes 2.31 s and 5 MB, and reading an
  item of a list in the turn adds about 10 ns, so what a program of loops takes there is the loop's, not the
  list's. This touches programs run by the interpreter, not compiled ones. Done in part on 4 December 2026
  ([a round of a loop](../design/decisions/2026-12-04.md#a-round-of-a-loop), 2690): the cell of the variable
  of the loop is kept from round to round, two integers go straight to the arithmetic, and an empty list of
  what waits for `dispose` is not taken; `for i in 0..80000000 { total += i & 1 }` takes 6.08 s where it took
  10.36 s, 76 ns a turn where it took 129 on the same day (138 above). What is left is
  spread out; the largest part, about a tenth, is a name looked for by its text in each open scope, which a
  number the checker gives each name would find at once, a change to the whole interpreter.
