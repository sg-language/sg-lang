# The allocator of release builds

The files of [mimalloc](https://github.com/microsoft/mimalloc), Microsoft's allocator, that a program built with
`sg build --release` takes the blocks of its values from ([choice
4067](../../../../design/decisions/2026-12-22.md#the-allocator-of-a-release-build), and for Linux [choice
4077](../../../../design/decisions/2026-12-22.md#the-allocator-of-a-release-build-on-linux)).

**The version:** 3.7.2, commit `d152301e379fd5040408a9a1f60b4b0db9811ab4` (1 December 2026). Every file here is the
file of that commit, byte for byte, at the path it has there:

- `include/` and `src/`: the C and its headers, without what other systems and other compilers need (Emscripten,
  WASI, the operators `new` and `delete` of C++, the events of Windows' tracing).
- `LICENSE`: the MIT licence the files are under, which goes for the copy in a program too.
- `SHA256SUMS`: the SHA-256 of each file, as `shasum -a 256` writes it, in the order of the bytes of the paths.

Nothing here is edited. A test of `src/mimalloc.rs` holds every file to its line of `SHA256SUMS`, and fails for a
file that is not listed or a line with no file.

## How a program gets it

`sg` brings the library ready: `build.rs` compiles it where `sg` itself is built, with the C compiler that is there ([choice
4620](../../../../design/decisions/2026-12-31.md#the-allocator-comes-ready)). `src/cc.rs` (`allocator`) writes it into the user's cache the first time a program needs it. Where
the ready one does not fit, `allocator` writes the files out, compiles them, and keeps that library, once for each compiler and
its flags: for a compiler that makes code for another place (another C library, another processor, Clang in place of GCC; `place` in
`src/allocator.rs`), for flags after `--` that would reach the allocator, and for a compiler that is a script or has a file of
flags, since nobody sees which these are. The program is compiled with `-DSG_MIMALLOC`, by
which `core.c` names mimalloc's functions where it would name C's, and linked with the library: the linker takes it
in only where the program calls it.

It is compiled in six parts beside each other, and beside the units of the program ([choice
4561](../../../../design/decisions/2026-12-31.md#a-program-is-compiled-in-units-that-are-kept)): each is `src/static.c`, which takes in
all its files of C, with the files of one folder, after the table in `src/allocator.rs`. The parts a program is in for each block (`alloc/`,
`arena/`, the page map) are compiled for release (`-O2`), those it is seldom in to little code (`-Os`): when it or a thread starts and ends,
where the system is asked for memory, what is counted. On Windows it is one part, `src/static.c` as it is, compiled as C++, as its own
build does there. It has neither its profiler nor what reads the environment (`MI_NO_GETENV`), so that no variable of it
(`MIMALLOC_...`) changes how a program of SG takes memory. Microsoft's headers are told to take a clang older than the one they were tested with
(`_ALLOW_COMPILER_AND_STL_VERSION_MISMATCH`), which they refuse otherwise.

On Linux `src/runtime/mimalloc_pages.h`, which is SG's own, stands in front of the part that asks the system for memory (`prim/`),
and changes which pages that asks for ([choice
4436](../../../../design/decisions/2026-12-29.md#huge-pages-where-a-program-fills-them)). The first gigabyte mimalloc reserves stays
in pages of the usual size, and a place of 2 MB in it is asked for as a huge page where the program fills it: at once where a
block of more than 80 KB begins the place, and for the small blocks of a program once it has filled two places in a row; the
first 4 MB stay small. Blocks of 10 to 80 KB never fill a place, since mimalloc leaves the end of each page it lays them in: for
them it is enough that one thread alone has filled two but for those ends ([choice
4723](../../../../design/decisions/2027-01-02.md#a-table-one-thread-fills-lies-in-huge-pages)). To see each piece taken, mimalloc is
compiled to take what it reserved piece by piece there (`MI_DEFAULT_ARENA_EAGER_COMMIT=0`), and what it reserves after the first
gigabyte it takes whole, in huge pages, as it does without the file.

On Linux a block that grows to 256 KB goes on in the C library's memory (`sg_grown` in `core.c`, [choice
4079](../../../../design/decisions/2026-12-22.md#the-allocator-of-a-release-build-on-linux)): its `realloc` makes a
large block longer where it lies or moves its pages, and mimalloc copies it each time. Where the C library is not glibc
`src/runtime/musl_memory.h` has these blocks, and the functions of C for memory with them ([choice
4595](../../../../design/decisions/2026-12-31.md#as-quick-with-musl)); it stands in front of the part each program with a block has
(`alloc/`), and of that one alone: what stands in two parts would be in the program twice.

What does not go through it: `Memory.allocate` and `Memory.free`, and the C files and C libraries of a program, which
give blocks to each other and stay with C's functions; a debug build, which counts its blocks; a program built with a
sanitizer (`-- -fsanitize=...`), which watches the system's allocator; and a library (`--library`, `--shared`), which
leaves the allocator to the program it goes into.

## A new version

Download the version by its tag, copy the files listed in `SHA256SUMS` over these (and any new one `src/static.c`
takes in on macOS, Linux or Windows), hold each to the hash git has for it in that commit, write `SHA256SUMS` again with
`shasum -a 256`, and change the version here and in the test of `src/mimalloc.rs`; a new folder of C needs a part in `src/allocator.rs`. See too that the new version still
reserves memory for blocks at a multiple of 256 MB (`MI_ARENA_ALIGNMENT`), a gigabyte at first, and still takes its own pages
in pieces of 64 KB and of 512 KB (`MI_SMALL_PAGE_SIZE`, `MI_MEDIUM_PAGE_SIZE`), all of which `mimalloc_pages.h` counts on; the
tests `a_small_program_takes_no_huge_page`, `a_program_of_tasks_that_start_others_takes_no_huge_page` and
`a_table_one_thread_fills_lies_in_huge_pages` fail on Linux where it does not. Then run the tests, and `trials/core` against the version before.
