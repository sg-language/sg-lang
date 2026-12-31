---
title: Building programs
description: Debug and release builds, the C that SG writes, what a program carries, a program that runs on every Linux, libraries, the three systems, machines without an operating system, laying out the files, and the editor.
sidebar_position: 14
---

# Building programs

`sg file.sg` runs a program in the interpreter, which is the reference: it checks the most and needs no C
compiler unless the program calls C. `sg build` compiles the same program through C into a native program
that prints the same. This chapter is about that second path. Setting up `sg` and a C compiler is in
[Install](../install.md).

## Debug and release builds

```bash
sg build main.sg                 # a debug build: ./main
sg build main.sg -o tool         # the same, named tool
sg build main.sg --release       # optimised
sg build shop                    # a folder is a program too: ./shop
sg build main.sg --static        # on Linux, a program that needs no library where it runs
```

What a build writes never takes the place of a source: `sg build main.sg -o main.sg`, or an `-o` that names
any file of SG or C, is refused before anything is compiled, and so is a library whose header would replace
one that `sg build` did not write. Nor does a build write through a link: a link at the name of what it writes
is refused, and `-o` names another place.

A **debug build** is compiled without optimisation (the C compiler's `-O0`) and checks what the interpreter
checks: integer overflow, a cast that does not fit, a shift past the bits of the type, an item of raw memory
at an address that is not aligned for its type, and, when `main` returns, any block of memory the program took and never gave back
(`shared` values that hold each other up are named; raw memory is the program's own business). A **release build** is optimised (`-O3`) and leaves those
checks out: overflow wraps, as in Rust, a cast keeps the bits that fit, and nothing is counted.

This program goes past the end of a `byte`. The interpreter stops it:

```sg panic
void main() {
    byte level = 250
    for _ in 0..10 {
        level += 1
    }
    print(level)
}
```

```text
panic: overflow: 255 + 1 does not fit in byte
  --> example.sg:4:9
 4 |         level += 1
   |         ^^^^^^^^^^
  hint: `tryAdd` gives `null` instead, and `wrappingAdd` wraps around
```

A debug build stops it with the same message, and a release build wraps:

```bash
$ sg build example.sg && ./example
panic: overflow: 255 + 1 does not fit in byte
  ...
$ sg build example.sg --release && ./example
4
```

What keeps memory safe is checked in every build: an index or a range outside a list or a text, division by
zero, a conflict of borrows on a `shared checked` value, `assert` and `panic`. When a program means to wrap or
to look, it says so, and then every build agrees:

```sg
void main() {
    byte level = 250
    print(level.wrappingAdd(10))
    print(level.tryAdd(10) ?? 0)
    print(level.saturatingAdd(10))
}
```

It prints:

```text
4
0
255
```

Another optimisation level is a flag of C (below). Deep recursion ends in a panic in both, `stack overflow`,
when the stack of 1 GB is full. The interpreter looks at what is left before each call and names the call;
compiled code, which would pay for a look on every call, runs on to the guard page of its stack, as C does,
and says so there. A call takes the interpreter about 2.5 KB of its stack, so it goes about 380,000 calls
deep, where compiled code goes past a million. Dropping a value nested deep (a long chain, a tree, JSON) has no such
bound in either: past 256 calls, compiled code drops what is left from a list on the heap, in the same order.

## The C that SG writes

`sg emit-c main.sg` prints the C that `sg build` compiles (`--release` for a release build). It is plain C11,
for reading, for a sanitizer, or for a build with flags of your own:

```bash
sg emit-c main.sg --release > main.c
cc -std=c11 -O3 -ffp-contract=off main.c -o main -lm -pthread
```

`-ffp-contract=off` keeps the C compiler from fusing a multiply and an add, so fractional results stay the same
as the interpreter's; `-lm` and `-pthread` bring C's math functions and threads. When the program names a
library in an `extern` block, the first line of the C says what to link (`/* sg-link: -lz */`).

`sg build` takes flags of C too, after `--`, on every kind of build; they come after sg's own, so the last
written wins:

```bash
sg build main.sg --release -- -march=native -flto
sg build main.sg -- -g -fsanitize=address
```

A flag that changes a promise of SG is still given, with a warning on every build: one that changes fractional
results (`-ffast-math`, `-Ofast`), one that takes a guard away (`-fno-stack-clash-protection`, an executable stack),
and a setting of SG's runtime (`-DSG_...`):

```text
warning: -ffast-math: fractional results may differ from the interpreter's and between machines
```

What sg decides itself is refused before anything is compiled: the output and what is made (`-o`, `-c`,
`-shared`), the standard of C (`-std=`), the machine (`--target`), and what changes the size of C's types
(`-m32`, `-funsigned-char`, `-fshort-enums`). A flag of C turns off no check: a debug build with `-O3` still stops
on an overflow, and only `--release` leaves the checks out.

Tests are compiled too: `sg test main.sg --compiled` builds and runs them, each in a process of its own, and
`sg build main.sg --test -o tests` keeps the program that runs them.

A debug build carries what the debugger of its system reads, on the lines of the `.sg` files: that is
[Debugging a program](./15-debugging.md).

## What the next build takes

`sg build` gives the C compiler a program in units, as many at a time as the machine has cores: the functions of
each file of the program in units of that file, those of each module of `std` it uses in others. The object of
every unit is kept in your cache (`SG_CACHE`, which holds the packages too), and the next build takes from there
all that did not change. The first release build of a program is the slow one, also where other programs were
built before: a unit of `std` holds what one program uses of that module, so it seldom fits another. After an edit
only the units that the edit changed are compiled. With nothing changed the program stays as it is, and the build
ends once it has read the sources, so a script may call `sg build` every time.

On a machine that builds each push, keep that folder from one run to the next, `~/.cache/sg` on Linux unless
`SG_CACHE` names another. In a container file a cache mount does it:

```dockerfile
RUN --mount=type=cache,target=/root/.cache/sg sg build . --release -o /app
```

Nothing has to be cleared away by hand: an object that no build has taken for five days is removed, and the
longest unused go first once all of them take more than 1 GB.

## What a program carries

A compiled program carries a small runtime, written in C and compiled into it: only the parts the program uses.
It is the C that `sg emit-c` shows after the `#include`s and before the program's own code, the same in every
program that carries it. There is no collector in it and no interpreter, and nothing of SG is installed beside
the program: a program is one file, which needs the C library of its system and what its `extern` blocks name,
or nothing at all when it is [built with `--static`](#a-program-that-runs-on-every-linux---static).

Every program has the core: texts, the checks and the message of a panic, the buffer of the output, and the
start of `main` on a stack of 1 GB, with what is said when it overflows. The rest comes with what the program
uses. Tasks bring the pool of threads and its clock, a channel its queue, the network its sockets and, the async
way, a loop of epoll (with io_uring where Linux allows it), kqueue or an I/O completion port; files, other programs, signals and the watching of a
folder each bring their own part. A release build then leaves out every function of them that nothing calls.
A program that seals with [`ChaCha20Poly1305` or a key of AES-GCM](../../library/crypto.md), or signs or
exchanges keys with [the types of signatures and key exchange](../../library/signatures.md), carries the C of
HACL\* its arithmetic is, under the MIT licence of HACL\*, for P-256, P-384, RSA, Ed25519 and X25519 also the machine code of s2n-bignum, under
its MIT-0 licence, for AES-GCM on ARM64 more of it and on x86-64 the machine code of BoringSSL, both under Apache-2.0, and one that uses P-384 on a processor that is neither ARM64 nor x86-64 the C of fiat-crypto, under its MIT licence; a program
that does not carries none of it. That C is the same in every
program, so `sg build` compiles it once for each set of flags and keeps it in your cache; the C of `sg emit-c` carries it whole and builds alone.

A release build takes the memory of its values from
[mimalloc](https://github.com/microsoft/mimalloc), Microsoft's allocator, under the MIT licence, which is quicker
than the system's in most of what programs do. sg brings it compiled, by the C compiler that was there when sg was built, and
adds it only to a program that takes memory for its values. For another kind of C compiler, or with flags after `--` that change what
it makes, sg compiles the allocator once, as it does the C above. On Linux a list or a text that grows past
256 KB goes on in the memory of the C library, which makes it longer without a copy. The allocator of the C library is also that of a debug build, one with `-- -fsanitize=...`, a library, the C of `sg emit-c`, and raw memory (`Memory.allocate`).
A program on the network gives memory back once a busy time is over: a second or two later the threads of its pool return the
pages that hold no value to the system.
The parts, one file of C each, are listed in
[`interpreter/src/runtime/`](https://github.com/sg-language/sg-lang/blob/main/interpreter/src/runtime/README.md).

What that comes to, built with `sg build --release` and stripped with `strip`:

| Program | macOS | Linux |
|---|---|---|
| `puts("hello")` in C, `cc -O3` | 32.6 KB | 66.0 KB |
| `print("hello")` | 50.7 KB | 66.3 KB |
| `print` of the sum of two `Task.run` | 183.3 KB | 194.9 KB |
| the first program of [Files and folders](../../library/files.md) | 166.2 KB | 194.8 KB |
| the first program of [The network](../../library/network.md) | 166.9 KB | 195.0 KB |
| the first program of [Programs and the system](../../library/process.md) | 184.7 KB | 259.2 KB |

macOS 27 on an Apple M3 Max with Apple's clang 21; Linux on arm64 with GCC 14. A program is laid out in pages:
of 16 KB on macOS, where SG's `print("hello")` is 18 KB larger than C's, 2 KB of code and one page of the
runtime's data (the buffer of the output, 64 KB, takes room in memory once written, not in the file); of 64 KB on
Linux on arm64, where C's program is about 66 KB too. The code of the allocator is about 90 KB of each program on macOS and
82 KB on Linux, but not of the first two, which take no memory for a value.

## A program that runs on every Linux: `--static`

On Linux a program needs the C library of the system it runs on, and one as new as that of the system it was built
on: a program built on Ubuntu 24.04 does not start on Debian 12, nor on Alpine, which has another C library.
`sg build --static` puts the library into the program:

```bash
sg build server.sg --release --static
```

What comes out is one file that needs nothing. It runs on every Linux of the same processor, old or new, and it
can be all there is in the image of a container:

```dockerfile
FROM scratch
COPY server /server
ENTRYPOINT ["/server"]
```

A web server of 300 lines, built both ways, on a machine with x86-64:

| | On `gcr.io/distroless/cc` | `--static`, on nothing |
|---|---:|---:|
| The image | 30.5 MB | 3.0 MB |
| The image packed, as it is pushed and pulled | 12.0 MB | 1.3 MB |
| Started, until the first answer | 2.1 ms | 1.6 ms |
| The memory it holds then | 6.0 MB | 3.1 MB |

The library is musl, so the program is built with a C compiler that links musl. `sg` takes `musl-gcc` where it is
installed (`apt install musl-tools` on Debian and Ubuntu, `dnf install musl-gcc` on Fedora), the system's own `cc` on
Alpine, and the one `CC` names before either. In what it does the program is the same, but for this:

- **A library that an `extern` block names has to be an archive built for musl**, `libsqlite3.a` for
  `extern "sqlite3"`; on Alpine these are in the packages whose names end in `-static`. Where there is none, the build
  names the library and the block and stops.
- **It loads no library while it runs**, so C's `dlopen` finds nothing.
- **An image that starts from nothing has none of the files of a system.** A program that calls others over TLS needs
  the certificates of the authorities, `/etc/ssl/certs/ca-certificates.crt`, copied into it, and one that shows the time
  of the place `TZ` names needs `/usr/share/zoneinfo`; without it the time is that of UTC.
- **The name of a machine with as many dots as `ndots` says** (`/etc/resolv.conf`) is looked up as it is, and not
  with the domains of `search` after it.

`--static` goes with `--release` and with `--test`, not with a library or `--freestanding`. On macOS it is an error,
since every program there loads the system's library. On Windows each program has C's library in it already.

## Giving a program to others

A program you write in SG is yours, under whatever licence you choose. The code it carries from SG and from other
projects ([What a program carries](#what-a-program-carries)) may go into a program you sell or whose source you
keep to yourself; most of its licences ask that their text goes with the program. One command prints them all:

```text
sg help licenses > LICENSES.txt
```

Put that file beside a program you give to others: in the archive, in the image of a container others pull, in the
installer. It is the same for every program, whichever parts it uses. A service that runs on your own servers is
given to nobody and needs no file. `sg help licenses` also says which code is in which programs; the licences of
the packages a program uses are in the packages.

## Libraries of C: `-L`

A library an `extern` block names (`extern "sqlite3" { }`) is looked for where the C compiler looks. When it
is somewhere else, `-L folder` names a folder to look in first, for the interpreter (before the file), for
`sg build` and for `sg test`:

```bash
sg -L ./vendor/lib main.sg
sg build main.sg -L ./vendor/lib -o main
```

The folder is written into the program (`rpath` on Linux and macOS), so it runs without `LD_LIBRARY_PATH`.
When a library is not found, the interpreter and the build both name it, with the folder to give:

```text
error: the library `nosuchlibrary` was not found
  looked for with `-lnosuchlibrary` where the C compiler `cc` looks
```

`sg build folder --library` and `--shared` build a library that a program of C links, with its header; that is
in [Working with C](./11-c.md).

## Linux, macOS and Windows

- **Linux**: the C compiler is `cc`, GCC or Clang. A build adds `-fstack-clash-protection`, so a function with
  a large frame cannot start below its stack, in another thread's memory.
- **macOS**: `cc` is Apple's Clang. A shared library is a `.dylib`. Apple's Clang compiles only for Apple's own
  machines, so building for another one (below) takes LLVM's Clang, named in `CC`.
- **Windows**: the C compiler is LLVM's Clang with the Build Tools of Visual Studio, and `CC` may name another
  Clang. A program gets `.exe`, carries C's library inside it so it needs nothing installed, reads and writes
  text as UTF-8, takes long paths, and has 1 GB of stack for `main` and each task, as on the other systems. What a debugger
  reads is beside the program, in `main.pdb`. Windows has no `rpath`, so `sg build` copies the DLLs it
  linked from the `-L` folders beside the program. C's `long` is 32 bits there, which is why SG writes it
  `CLong`. In an `if` on `OperatingSystem.isWindows()`, a function of C of the other system is not linked, so
  one file calls each system's own.

## Without an operating system

`sg build folder --freestanding` gives an object, `folder.o`, for a kernel, a boot loader or a device. It has no
`main`: the code that starts the machine calls its `export` functions. Three functions connect it to the
machine:

- `void onPanic(read string message)` receives the message of a panic, which it writes where it can be seen;
  after it the processor waits.
- `raw byte allocate(nuint size, nuint align)` and `void release(raw byte block, nuint size, nuint align)`
  give it memory. A program without them allocates nothing, and the build checks that statement by statement.

What needs a system (`print`, files, the clock, tasks, `HashMap`) is a compile error where it is written:

```text
$ sg build device.sg --freestanding
error: `print` writes to an output of the process, and this program is built without an operating system
  a program built with `--freestanding` runs where there is no operating system: what needs one is done through the machine itself, with raw memory and `Memory.writeVolatile`, or through a C file beside the program
```

and so is a list in a program that has no `allocate`, whose hint gives the two signatures. The object takes
nothing of C's library: what the runtime needs of it is written in, and `memcpy` and its kin are weak functions
of its own.

The repository has two such programs:

- **`examples/bare`** keeps a log of sensor readings in a `List`, writes through a `board_write` function the
  machine gives, and takes its memory from a block the machine hands it, with a small allocator written in SG.
  Its "machine" is a short C program that calls `start`, `report` and then `readingAt` past the end of the
  readings, so the panic reaches `onPanic` and stops the machine with code 101. It runs on Linux, macOS and
  Windows, and the log's tests run as any others with `sg test`.
- **`examples/kernel`** is a kernel for RISC-V that QEMU's `virt` machine boots with no firmware. It writes to
  the serial port, takes five interrupts of the timer 10 ms apart, counting them in a `static atomic ulong`,
  and powers the machine off. The serial port, the timer and the power device are driven in SG with
  `Memory.readVolatile` and `writeVolatile`; what SG has no words for (the start of the core, the vector of its
  traps, its registers and `wfi`) is in `machine.c`, compiled into the same object through an
  `extern "./machine.c"` block.

`--target` names the machine, and what follows `--` goes to the C compiler:

```bash
sg build examples/kernel --freestanding --target riscv64-unknown-elf -o kernel.o \
    -- -mcmodel=medany -march=rv64gc -mabi=lp64d
clang --target=riscv64-unknown-elf -march=rv64gc -mabi=lp64d -nostdlib -fuse-ld=lld \
    -Wl,--gc-sections -T examples/kernel/kernel.ld kernel.o -o kernel.elf
qemu-system-riscv64 -machine virt -bios none -m 128M -nographic -kernel kernel.elf
```

With `--target`, the build uses Clang (`CC`, or the first `clang` on the path), which compiles for every
machine. Each function lies in a section of its own, so `--gc-sections` leaves out what nothing calls. The
kernel prints:

```text
SG on RISC-V: a kernel in machine mode on QEMU's virt machine
the heap has 127 MB
the timer interrupts every 10 ms
tick 1
tick 2
tick 3
tick 4
tick 5
memory: 6 block(s) taken, 6 given back
powering off
```

## Laying out the files

`sg fmt` lays out every `.sg` file of the folder it is run in and of the folders inside it: how far in each line
is, the space between tokens, the empty lines, the comments at the ends of lines, the order of the `use` lines,
and, when `removeUnusedUses yes` asks, a `use` that brings no name, which goes. It never splits or joins a line, since a line end ends a statement.
The layout is the one of the language's own files unless an `sg.format` above the files says otherwise, with
lines such as `indent 2` or `spaceAroundOperators no`; `sg fmt --init` writes one with every setting and what it
does. It also tells of each name written against the naming rule, `read_line` where SG writes `readLine`, and never
renames it: the editor does that, as below. `sg fmt --check` changes nothing and fails when a file would change or a name is against the rule, for a
check before a commit or in CI.
The settings, and what each does, are on its page: `sg help sg-fmt`, or `sg fmt --help`.

## The editor

`sg lsp` is the language server an editor starts. As you type, it shows what is wrong in the program the file
belongs to, the first mistake of each function, method and test, each with its notes, its hint and a link to the
second place it names, and reads what the editor has not saved. A program of a folder is checked with every
module of the folder, also one that nothing uses yet. With the cursor on a name the editor shows what it is, as
the line that declares it (`int half(int value)`) with the `//` lines written right above it and its example
(`test half { ... }`, [An example of a declaration](./13-testing.md#an-example-of-a-declaration)), and goes to where
it is declared, in the file, in a module or in a package (a function of C, to its line of the `extern` block), or to where the type of a value is. A name of the
language's own module opens a copy of its file that cannot be edited; over a method of a type of the language
(`text.length()`) it shows the line of the library that tells of it. The outline of a file lists what it
declares, and its tests. The editor can list every place a name is used, and rename it everywhere the program writes it, in
the program and its `local` packages: the server checks the program again with the new name and gives the edits
only when nothing is wrong and every name means what it meant, so a new name that another already has where it
is used is refused, with why. A name of the language, of a package of the cache, or one C knows is not renamed.
A name against the naming rule has a quick fix that renames it as the rule writes it, and one that renames
every such name of the file or of the program. As you write, it offers what may be written at the cursor and nothing else, the
fields still to be written in the braces of a value and the variants in a `match` among it, and
shows the parameters of the call you are in; it colours the names by what they mean, tells which parts of a file
fold, and shows the type of each variable declared with `var` right after the word (`var ‹int› count = 3`); and
the editor finds the declarations of every program open by a few of their letters. Above `main` a lens runs the
program in a terminal of the editor, above each test one runs that test, and above each declaration one tells how
many places write its name, and lists them when clicked. The editor lists who calls a function and what it calls
(its call hierarchy), and goes from an interface after `:`, such as `IEquatable`, to the types that say it. Some hints are fixes applied with one click: a conversion `(int)x`, `.clone()` of a text that is only
borrowed, `_ = ` before a value dropped on purpose, a missing `use`, and the hints of the syntax that name what to
write (`count += 1` for `count++`). A name that is not known comes with the nearest one as a quick fix the editor
never makes on its own. In the braces of a value of a struct an action writes every field the value leaves out,
each with its value still to come (`Point { x = , y = }`). Asked to format a file, or the lines
picked, it lays them out as `sg fmt` does, with the same `sg.format`, and a name against the naming rule is a
warning on it. The extension for VS Code
(`editors/vscode`) brings colours, an icon for `.sg` files, brackets, comments and indentation, snippets for the
forms written most,
starts `sg lsp`, and is the formatter of
`.sg` files, so formatting on save works once `editor.formatOnSave` is on; beside the lenses that run it puts
lenses that debug ([Debugging a program](./15-debugging.md#in-an-editor)); how to install it is in
[Install](../install.md). The extension for Zed (`editors/zed`) brings colours, the outline, brackets and
indentation from a tree-sitter grammar of SG, a run button beside `main` and each test that offers the file or
its folder and can debug it, and starts `sg lsp` too, through which Zed lays a file out.
Another editor starts `sg lsp` the same way, with `--stdio` if its client adds it, or
runs `sg fmt --stdin-path file.sg -` to lay out what it holds.

## Help

`sg help read` prints the page of a word in the terminal: its forms, what it means, examples from the simplest
to the hardest, and what the compiler refuses. It is carried in `sg` itself, so it needs no network, and it is
the same text as the page on the site and the manual page. `sg help index` lists every name of SG with what it
is in one line, and `sg help` the commands and the words that have a page. A sign is found by its marks alone:
`sg help ??`. Each command prints its own page with `--help`: `sg build --help` is `sg help sg-build`.
`sg help licenses` prints the licences that go with [a program given to others](#giving-a-program-to-others).
