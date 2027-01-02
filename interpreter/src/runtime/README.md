# The runtime of compiled programs

The C that `sg build` writes into a program besides the program's own code. It is the same in every
program that carries it, so it lives here as C, one file for each part (choice 2589), and
`src/emit_c.rs` takes each in with `include_str!` under the name of a constant (`RUNTIME` is
`core.c`, `IO_RUNTIME` is `io.c`). The code written for each program (its types, its functions and
the glue between them) is made in `emit_c.rs`.

These files are not compiled on their own. `emit_c.rs` puts the parts a program uses into its C,
one after the other in the order of the table below, after the `#include`s and the settings
(`#define SG_...`) it writes first; a part may use what a part before it defines. Its functions
are `static`, so the C compiler of a release build leaves out each one nothing calls; an object of
`--freestanding` has each function in a section of its own for a link with `--gc-sections`.

A file holds the text of its part exactly: what is in it is in the C of every program that
carries it, byte for byte, comments too. So a note about a whole file goes into this table or the
`///` comment of its constant in `emit_c.rs`, not at the top of the file.

| File | Constant | What it holds | Who carries it |
|---|---|---|---|
| `freestanding_prelude.c` | `FREESTANDING_PRELUDE` | In place of the headers of C's library: the little of it the runtime uses, `malloc` going to the program's `allocate` | a program built with `--freestanding`, first |
| `core.c` | `RUNTIME` | Texts, the checks and the text of a panic (written plain, `sg_sink_plain`, 2649; a text inside a value, `sg_quoted_to`, 2650), the output and its buffer, the start of `main` on a stack of 1 GB and what is said when it overflows | every program |
| `sort.c` | `SORT_RUNTIME` | The sort of a list, an array or a slice, for items of any size and any order, the parts of which that go over the items a program has for each order it sorts by; `src/sorting.rs` is the same sort in the interpreter, step for step | a program that sorts |
| `unicode.c` | `C_FUNCTIONS` (`unicode.rs`) | The case and the classes of a character, after the tables `unicode.rs` writes | a program that tests or changes the case of a character or a text |
| `raw.c` | `RAW_RUNTIME` | `Memory.allocate<T>(n)` and raw memory | a program with `raw` memory |
| `ffi.c` | `FFI_RUNTIME` | The name of a C function for the linker, and `CString` | a program with an `extern` block |
| `clock.c` | `CLOCK_RUNTIME` | The monotonic clock and the clock of the system | a program that reads a clock |
| `zone.c` | `ZONE_RUNTIME` | How far the clocks of the place are ahead of UTC at a moment (`sg_local_offset`). On Linux the file of the zone is read once, by the first who asks, and asked without a lock (choice 4371); what it does not hold, and a zone given as a rule, goes to `localtime_r`, as each moment does on macOS (`-DSG_OWN_ZONE` has the file read there too, for the test). Windows gives the offset by its own rules | a program that sees a moment in the time zone of the system |
| `processors.c` | `PROCESSORS_RUNTIME` | `Task.processorCount()` | a program that asks it |
| `random.c` | `RANDOM_RUNTIME` | On Linux, the random bytes of the system without a call into it: `getrandom` as the kernel lends it since 6.11, in the vDSO, with a place for the state of each thread that asks more than three times (`sg_random_fill`, choice 4346). `sg_entropy` of `core.c` alone elsewhere, on an older kernel, and with glibc 2.41 or later, which does the same; `-DSG_OWN_RANDOM` has it all the same, for its test | a program that asks for random bytes: `SecureRandom`, `Uuid`, `Random.fromSystem`, a key of `std.crypto` |
| `hardware_hash.c` | `HARDWARE_HASH_RUNTIME` | CRC-32, Adler-32, SHA-256, SHA-512 and SHA-384 by the processor's own instructions (on x86-64 the last two in its wide registers), and which of them the processor has (none in a program built with `-DSG_NO_HARDWARE`, for the tests of the code that does without) | a program that computes them, or seals with AES-GCM |
| `hardware_aes.c` | `HARDWARE_AES_RUNTIME` | On ARM64, three functions AES-GCM is written over: the round keys of a key, blocks in counter mode and the blocks of a GHASH, by the processor's AES and `PMULL` instructions (choice 3333), for what the machine code of [`s2n/`](s2n/README.md) does not do: a key made, a block alone, the end of a text; and whether AES-GCM runs by the processor's own instructions, on x86-64 too (`sg_aes_hw`, choice 4049); the interpreter has the same in Rust (`src/hardware_aes.rs`) | a program that seals with AES-GCM or speaks TLS, after `hardware_hash.c` |
| `timing.c` | `TIMING_RUNTIME` | On ARM64, the bit that holds the time of an instruction to the instruction alone (DIT), set by `sg_dit_begin` and put back by `sg_dit_end` around each operation of `std` on a secret, and whether the processor has it (choices 3363 to 3366); nothing elsewhere and with `-DSG_NO_DIT`. The two are not `static`: the test of time calls them | a program that works with a secret: HMAC, HKDF, a comparison in constant time, `std.crypto` |
| `dragonbox.c` | `DRAGONBOX` (`shortest.rs`) | The fewest digits of a `float` or a `double`, after the tables `shortest.rs` writes | a program that writes a fractional number |
| `nearest.c` | `NEAREST_RUNTIME` | The nearest `double` to digits times a power of ten by Eisel and Lemire's way (`sg_nearest_double`, choice 3244), with its table of the powers of five in 128 bits: what `double.parse` asks after Clinger's fast path and before the C library (`SG_FRACTIONS`), and what `System.nearestDouble` gives `std.json` | a program that reads a `double`: `double.parse` or `Json.parse` |
| `task.c` | `TASK_RUNTIME` | Threads of tasks and the tasks that wait for a core (`sg_spare`, `sg_tasks_go`, `sg_tasks_look`), those of them that somebody waits for (`sg_task_ask`, `sg_group_ask`, `sg_tasks_own`) and the threads that run before those which compute (`sg_spare_keen`, `sg_pool_keen`), the pool of async tasks, whose threads rest where the tasks are brief (`sg_pool_rest`), and their clock, cancellation, the boundary where a panic under a `TaskGroup` stops (`sg_bounded_run`, `sg_bounded_poll`, the tasks a panicked one left), the tasks left to end by themselves and the second they have as the program ends (`sg_task_leave`, `sg_left_runs`), and the stack a task keeps for the frames of the async methods it awaits through an interface (`sg_ichunk`, `sg_islot`) | a program with tasks, async functions or `locked` values |
| `chan.c` | `CHAN_RUNTIME` | `Channel<T>` and `Sender<T>` | a program with channels |
| `select.c` | `SELECT_RUNTIME` | `select` over channels | a program with `select` |
| `static.c` | `STATIC_RUNTIME` | A `static` found where it is first used | a program with such a static |
| `io.c` | `IO_RUNTIME` | Files read and written, the input, the command line, `exit` | a program that reads or writes files or reads its input |
| `log.c` | `LOG_RUNTIME` | `Log`: the categories and their levels, a ring of each thread its lines are made into, the thread that formats them in order and writes them to the standard error or the file of `Log.toFile`, and what writes them out first (a `print`, a panic, the end, a signal, a fault) | a program that logs |
| `log_feed.c` | `LOG_FEED_RUNTIME` | The outputs of the log (`Log.sendTo`): what each keeps of the lines the rings give, in lines and in bytes, the lines left out, and the wait of its task | a program that gives the log an output |
| `files.c` | `FILES_RUNTIME` | The file system beyond reading and writing, and the environment | a program that lists, moves or deletes, or reads the environment |
| `root.c` | `ROOT_RUNTIME` | `DirectoryRoot` | a program with `DirectoryRoot` |
| `process.c` | `PROCESS_RUNTIME` | Other programs (`Command`, `Process`, `Pipeline`) and the terminal | a program that starts another or uses the terminal |
| `net.c` | `NET_RUNTIME` | Sockets, `TcpListener` and `TcpStream` without async | a program with the network |
| `udp.c` | `UDP_RUNTIME` | `UdpSocket`, `SocketAddress` and a lookup of a name | a program with datagrams |
| `process_pipes.c` | `PROCESS_PIPES_RUNTIME` | The reader of a pipe from another program | a program that reads one |
| `async_io.c` | `ASYNC_IO_RUNTIME` | The threads that do blocking work for an async task | a program with async input and output |
| `uring.c` | `URING_RUNTIME` | A ring of io_uring as the kernel of Linux has it: opened, asked, told and read | a program with the network the async way |
| `net_async.c` | `NET_ASYNC_RUNTIME` | A loop of epoll, kqueue or AFD for each thread of the pool, and on Linux a ring of io_uring beside it where the system gives one | a program with the network the async way |
| `process_async.c` | `PROCESS_ASYNC_RUNTIME` | `System.waitAsync` | a program that waits for another the async way |
| `udp_async.c` | `UDP_ASYNC_RUNTIME` | `System.lookupAsync` | a program that looks up a name the async way |
| `socket_wait.c` | `SOCKET_WAIT_RUNTIME` | `SystemSocket.waitAsync` | a program that waits for a socket a library of C keeps |
| `send_file.c` | `SEND_FILE_RUNTIME` | A file the system itself sends to a connection (`writeFromAsync`) | a program that writes from a source; its code only where a file and a connection may meet |
| `signals.c` | `SIGNALS_RUNTIME` | `Signals.listen` and a `SignalListener` | a program that listens for signals |
| `watch.c` | `WATCH_RUNTIME` | `Directory.watch` and a `DirectoryWatcher` | a program that watches a folder |
| `test_support.c` | `TEST_SUPPORT` | What the `test` blocks call | a program of tests |
| `freestanding.c` | `FREESTANDING_RUNTIME` | The end of a panic, handed to `onPanic`, and the functions of memory a C compiler calls | a program built with `--freestanding` |
| `freestanding_division.c` | `FREESTANDING_DIVISION` | The division of 128 bits | a program built with `--freestanding` |
| `shared.c` | `SHARED_RUNTIME` | `shared`, `weak`, `shared checked` and `shared locked` values, and the leak report | a program with shared values |
| `when_told.c` | `WHEN_TOLD_RUNTIME` | `lock (token) ... when` | a program that waits so |
| `deep.c` | `DEEP_RUNTIME` | The list on the heap that drops a value of a type that holds itself past 256 calls of its drops, in the order of the recursion (choice 2692) | a program with a type that holds itself |
| `table.c` | `TABLE` | The hash table of a `HashMap` or a `HashSet`: a template, written once for each type of table, whose `@` marks `emit_c.rs` fills in | a program with a map or a set, where its types are written |
| `test_runner.c` | `TEST_RUNNER` | Each `test` block run in a process of its own | a program of tests, last |

The folder [`hacl/`](hacl/README.md) is not of this table: it holds the C of HACL\*, the arithmetic of the
ciphers of `std.crypto`, as the files of one commit, byte for byte. That C is no part `emit_c.rs` puts in by a
name: a file of `std` names it as a program names a C file of its own (`extern "./hacl/chacha20poly1305.c"`,
`extern "./hacl/aesgcm.c"`), and it stands whole at the end of the C of a program that uses it
([choice 3314](../../../design/decisions/2026-12-11.md#the-ground-of-cryptography)), written out by `src/hacl.rs` where `sg` is built
([choice 4590](../../../design/decisions/2026-12-30.md#the-c-of-std-is-written-out-where-sg-is-built)), its files of assembly as
assembly at the level of the file (choice 3312). Nor are [`fiat/`](fiat/README.md), [`s2n/`](s2n/README.md) and [`boring/`](boring/README.md), the C of
fiat-crypto for P-384 where a processor has no machine code, the machine code of s2n-bignum for P-256, P-384, RSA,
Ed25519 and X25519 and for AES-GCM on ARM64, and that of BoringSSL for long texts of AES-GCM on x86-64, which get into a program
the same way ([choices 4420](../../../design/decisions/2026-12-28.md#p-256-by-proven-machine-code),
[4427](../../../design/decisions/2026-12-28.md#rsa-by-proven-machine-code),
[4428](../../../design/decisions/2026-12-29.md#ed25519-by-proven-machine-code),
[4433](../../../design/decisions/2026-12-29.md#p-384-by-proven-machine-code),
[4434](../../../design/decisions/2026-12-29.md#x25519-by-proven-machine-code),
[4422](../../../design/decisions/2026-12-28.md#aes-gcm-on-arm64-by-proven-machine-code) and
[4423](../../../design/decisions/2026-12-28.md#aes-gcm-on-x86-64-in-wide-registers)).

Nor is the folder [`mimalloc/`](mimalloc/README.md), the allocator of a release build and of `sg` itself, whose files are carried byte for
byte too, and compiled on their own, most often where `sg` itself is built (`build.rs`), else by `src/cc.rs`. `mimalloc_pages.h` is SG's part of it: on Linux it is compiled in front of
those files, and says which pages they ask the system for: huge ones only where a program fills them ([choices
4436](../../../design/decisions/2026-12-29.md#huge-pages-where-a-program-fills-them) and
[4723](../../../design/decisions/2027-01-02.md#a-table-one-thread-fills-lies-in-huge-pages)). A thread of the pool also gives back through it
what a busy time left ([choice 4615](../../../design/decisions/2026-12-31.md#what-a-busy-time-left-goes-back)).
`musl_memory.h` comes after it where the C library is not glibc, as in a program that musl is linked into: the functions of C for
memory and the large blocks, which are slow in musl ([choice 4595](../../../design/decisions/2026-12-31.md#as-quick-with-musl)).

The folder `musl/` holds no code: `COPYRIGHT` is the file of musl 1.2.5 under that name, and `NOTICES` those notices that stand in
its sources alone, each once. Both are printed by `sg help licenses`, for a program that is linked with musl.

Changing a file changes what every program that carries it is built from: the tests of the
interpreter (`cargo test`) build and run programs of each kind on every system.
`a_small_program_carries_a_small_runtime` in `tests/cli.rs` holds the smallest program to `core.c`
alone, and to at most 24 KB more than the same program in C; what programs carry is told in the
book, [What a program carries](../../../website/docs/learn/book/14-building.md#what-a-program-carries).

Each folder of files taken from another project holds the licence they are under, and `LICENSE-MIT` here is SG's own, a copy a test holds
to the one of the repository. `sg help licenses` prints them all, for the file that goes with a program given to
others (`src/licenses.rs`, [choice 4592](../../../design/decisions/2026-12-30.md#the-licences-of-what-a-program-carries)):
a test there fails where a file here or in `std` names a holder of a copyright that the command does not.
