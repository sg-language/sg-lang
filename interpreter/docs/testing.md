# How it is tested

Tests are golden files: every `.sg` file in `examples/` and `tests/cases/` is run and its output (what it
printed, then the error or panic message) is compared with the `.out` file next to it. After an intended change,
regenerate them with `UPDATE_GOLDEN=1 cargo test` and review the diff. What the program wrote to the standard
error comes after what it printed, and an exit code other than 0 and 1 is a last line (`exit code 3`). A
`.args` file next to a program gives its command line, one word on each line, where `{dir}` is an empty folder
of its own to write files into (it is written back as `{dir}` in the output); a `.in` file gives its input.
A place in `std` that an output shows (`--> <built-in>/std/http/server.sg:400:49`) is held to the line that stands
there and not to its number, which every line put above it moves: the program has to give the number the line has
now, the `.out` file may have an older one.

The tests of `tests/golden.rs` build and run their programs several at a time: together they keep as many
programs going as the machine has threads, and a report lists what differs in the order of the files, as a run
one by one would. Each program is given a folder of its own (`{dir}`), and a program that listens takes a port
the system chooses (`127.0.0.1:0`), so two programs never meet. They all run in the folder the tests run in, where
a program interpreted inside the process of the tests and the same program compiled would meet in a file of a name
the program chose, a socket or a log: the runs of one program take turns, held by the name of its file (choice
3821). On a machine of 16 threads the file takes about seven minutes; the longest tests are `compiled` and
`golden`.

On CI the tests are built once, by `cargo nextest archive`, and run in parts on several machines at once
(`.github/workflows/linux.yml` and `windows.yml`). The programs of `compiled` and `golden` are shared out among
the parts by `GOLDEN_SHARD=k/n`, which takes the k-th of every n in the order the test lists them, the longest
first (the three that take the longest each, one in each part, `LONGEST` in `golden.rs`, then the folders `app`,
`crypto`, `http` and `tls` of `tests/std`)
(`GOLDEN_SHARD=2/4 cargo test --release --test golden` runs the second quarter on any machine), the two tests one
after the other in each part. Every other test runs in one of the groups of about the same time named in the
workflows: `cli.rs` with the lighter tests of the language server, the five tests over every file of its examples
(on Linux in two groups, `complete` with `index` and `inlay`, and `signature` with `rename`), and the rest,
whatever the others do not name. nextest runs each test in a process of its own, so what the tests of a
file do once, as building `sg-test-tool` or the server and client of `depot`, is done once for a run among its
processes, and what they do one at a time is held by a lock on a file (`tests/common/mod.rs`); the places of
`golden.rs` that build or run a program, one for each thread of the machine, are locks on the files
`target/slots/0` and on, shared by its tests in every process. `.config/nextest.toml` names a test that runs past
a minute, stops one past half an hour, runs alone the tests that measure time against time and those that hold a
limit of time against a busy machine (the stand of the server lane, `makeUnique` with its count held, the
language's own module in the language server), and runs the tests over every file of the examples of the
language server one at a time, since each keeps every processor busy by itself. A change of what is compiled, or
of the runtime, is tested on Linux on its branch before it is merged: `gh workflow run linux.yml --ref <branch>`.

The test `compiled` builds each program as `sg build` does (`-O1`) and again under the address and
undefined-behaviour sanitizers, a program on several threads also under the thread sanitizer, and runs each
build. Under the address sanitizer a large C (3 MB or more, as a program of HTTP gives) is not optimized: it finds
as much, and compiles four times faster; a small one is (`-O1`), and a program of cryptography runs 25 times
faster so. Its debugging information is the tables of lines alone (`-g1`): a report names each frame with its file
and line, and GCC compiles the long function of an `async` `main` in a third of the time. Under the thread
sanitizer no program is optimized. Each program is then looked at for leaks: by
LeakSanitizer in its build under the address sanitizer, on Linux and on macOS where the C compiler has it (LLVM's
Clang, as `CC` is set in [`README.md`](../README.md)); with Apple's Clang by the `leaks` tool of macOS, near three
seconds a program where LeakSanitizer takes a tenth of one. On macOS a program LeakSanitizer saw leak is looked at
again by the tool, and fails if the tool sees a leak too: LeakSanitizer takes for leaks what the libraries of the
system keep for a thread (the tables of CoreFoundation, the blocks of libdispatch), which the tool sees are held.

On a machine of a person `compiled` passes over a program that passed before as it is now: each program that
passes is recorded in `target/compiled/passed/` with a hash of all it is built and run from (its C, which holds
the runtime; each command that builds it, the objects of `std` it links named by the hash of their C; the C
compiler and its version; its words, its input and the files its words name; the output it must give;
`tests/golden.rs` itself and `sg-test-tool`), and one with the same hash is not built or run again. A change of
the back end or of the runtime changes the C of every program, and all of them run; a change of a page of `std`
runs the programs that use it. CI runs all of them (`CI` is set there), and so does `GOLDEN_ALL=1`; the `golden`
test, which interprets them, runs all of them each time.

The `golden` test interprets its programs inside its own process, each of them twice: with numbers, truths and
characters kept as their bytes, and with a cell for each item (`SG_ITEMS=cells`); what differs one way is told
beside what differs the other way. The second time it also leaves aside the processor's AES instructions and the
interpreter's own SHA-256 and SHA-512 (`SG_HARDWARE=none`), so that the code `std` has for a processor without
them is run interpreted too. A list or an array of bytes
takes about 100 bytes for each item the second time, sixteen million of them 1.7 GB, so a program that needs
megabytes only to fill an answer or a file keeps them as text (`"x".repeat(count)`, read with `asBytes()`),
which takes the same both ways. On Linux the test gives the memory a program let go back to the system when
the program has ended, which glibc does not do on its own; it holds 1.8 GB at most on a machine of 8 threads.
`GOLDEN_MEMORY=/tmp/memory.tsv cargo test --release --test golden -- --exact golden` runs the programs one at a
time and writes, for each and for both ways, how many MB the process held at most while it ran (on Linux):
`sort -n` puts the largest last.

Programs with modules are in `tests/modules/`: the folders there (`stock`, `billing`, `shop/parts`, `leaky`,
`links`, `aliasleak`, `clib`, `timing`) are modules, and each `.sg` file next to them is a program of one file that uses them. A folder with a `main.sg`
(`tests/modules/rootdir`, `examples/shop`, `examples/zlib`) is a program run as a folder; its output is in `main.out` and what
the test command prints for it in `tests.out`.

Two kinds of trying are not part of `cargo test`. The front end is fuzzed (`fuzz/` at the root of the
repository, a crate of its own with its own `README.md`): on any text, the parser, and all `sg build` does
before the C compiler runs, must end with a result or a message, never a panic, a hang or a stack run out
(1349-1355). And mutants are tried on the functions that make the rules of safety, named in
`.cargo/mutants.toml` with the commands that run them (1356-1360): a mutant the tests do not notice is a
test that is missing. A change to those functions is tried where it touched them with `git diff | cargo
mutants --in-diff /dev/stdin`, with the arguments `.cargo/mutants.toml` gives.
