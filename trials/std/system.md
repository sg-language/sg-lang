# std: the system

The modules of `std` that ask the system for what it keeps and what it runs, each alone, in SG, Go and Rust. The first is `files`, with its folders (choice 4321).
The modules of [text and data](README.md) and those of [bytes](bytes.md) have pages of their own, and how anything here is measured is in
[How it is measured](../../benchmarks/method.md).

## Why these

- **Nearly every program reads a file before it does anything else**, and most tools do nothing else: a build, a backup, a search, a server that sends what lies in a folder.
- **The work is the system's, and the way to it is the library's.** One read costs the system the same in every language. How many times it is asked, how much is
  copied on the way and what is made for each name is up to the library, and that is what is measured here.
- **Many small files are not one large one.** With one the bytes count; with many the opening, the asking and the closing do. So each stands here for itself.
- **Each is the call people know**: that of Go's library and of Rust's, or of the crate nearly every program of Rust takes where its library has none, written as its documentation shows it, with nothing
  tuned.
- They are in [`measure.py`](../measure.py), `std/files`, with their inputs.

**What had been seen before.** Nothing: no case of `files` had been run in any of the three languages when it was put here, but to see that they say the same and to choose how many times each does its work.
The second inputs are not run while SG is mended (choice 4057).

## files

`File`, `Directory`, `StreamReader` and `StreamWriter` of `std.files`; `os`, `bufio` and `path/filepath` in Go; `std::fs` and `std::io` in Rust, with `walkdir`, `cap-std` and `tokio`.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `small` | Each file of a list read whole, as text | Sources, templates, settings, pages: how most files are read | 50,000 files of 1 to 16 KB, a hundred in a folder | 4 files of 50 MB in many writings: the opening is gone, the bytes and what each language does with a text are left |
| `write` | Files written whole, each from one text | What a build, an export and a cache leave behind | 10,000 files of 4 KB | 10 files of 10 MB |
| `lines` | Each line of a file read, one after another | Every log and every list there is. **The memory is worth a look**: it should be that of a line | 1 GB of a log | Lines of no word to two, many past ASCII, 200 MB of them: what a line costs, with hardly a byte in it |
| `write-lines` | Lines written, each a number, a text and a number | A log, a CSV, a report: many small writes, which must not each go to the system | 10,000,000 lines of about 35 bytes | 300,000 lines of 1 KB: the copying is left |
| `filter` | The lines of the standard input that hold a word, printed | A program between two others, as `grep` stands in a pipe | 1 GB of a log, one line in seven printed | The short lines, every one of them printed |
| `random` | A piece read from one place of a file, then from another | A database, an index, a film somebody moves about in | 100,000 pieces of 4 KB, a page of a database, from anywhere in 1 GB | 1,000,000 records of 64 bytes, each a little behind the one before: whoever read more than was asked for has the next one already |
| `copy` | Files copied, each into a new one | An install, a backup, a site put in its place | 20 files of 10 MB | 5,000 files of 1 to 16 KB out of deep folders |
| `list` | The names in a folder, in order, and which of them are folders | `ls`; an index; what is there before anything is done with it | One folder of 100,000 names | 5,000 folders of 20 names: the opening of a folder, and no longer the putting in order |
| `walk` | Everything below a folder, and the size of each file | `du`, a search, a build that looks for what changed | 100,000 files in 10,000 folders, up to nine deep, as the packages of a project lie | 8,000 files in folders ten deep whose names are sentences past ASCII: long paths |
| `info` | The size of each file of a list | Is it there, did it change: a cache, a build and a server ask it before each file | 50,000 files | 50,000 names, half of which are not there: a file that is missing is an ordinary answer, and should not cost more than one that is there |
| `tree` | Folders made with those above them, a file in each, and all of it deleted | A folder for a test or a build, cleared up afterwards | 1,000 folders three deep | 60 folders a hundred deep |
| `save` | A file written anew beside the old one and put in its place | How settings and states are saved, so that nobody ever reads half a file | 1 KB, 4,000 times | 1 MB, 200 times |
| `root` | `small`, but by names that may not lead out of the folder | A server and an unpacker are given names by strangers | 50,000 files, two parts to a name | 5,000 files eight folders deep: each folder on the way must be looked at |
| `async` | `small`, by many tasks at once, each waiting for its file | What a server does that reads what it sends | 50,000 files, 64 tasks | 200 files of 1 MB, 8 tasks |

The log, the bytes and the lines come from [`inputs/`](../inputs) and `measure.py`, of the seeds 1 and 2, and the folders are made by `measure.py`, each from a seed of its own. They lie in the system's folder
for what need not stay, `sg-trials-files` in it, and not in the repository: the search of a system and an editor look at each new file of a home, and would do so beside what is measured. They take
about 2 GB, and may be deleted at any time.

**The builds.** Go has one. Rust has one, and the same [tuned](../../benchmarks/method.md). Both count.

**Whom it favours, and what to know.**

- **The disk is not measured.** Each case runs once before it is timed, so what it reads is in the memory of the system by then. What is written goes there too, and no program waits until the
  disk has it.
- **`small`, `lines`, `filter`, `root` and `async` favour Go a little**: SG and Rust look whether each text is UTF-8, and Go does not. Before anything else is done with a text, somebody has to.
- **Three have 64 KB before a file they read or write in pieces**, which SG has by itself, and Go and Rust are given: `bufio` starts with 4 KB, `BufReader` and `BufWriter` with 8. In `write-lines` Go writes its numbers into
  the room the buffer has left, as the page of `AvailableBuffer` shows, which is quicker than `Fprintf`.
- **`filter` prints through a buffer in Go and Rust**, which people put there when there is much to print. SG's `print` has one by itself where it does not write to a terminal. `fmt.Println` and `println!` ask the
  system for each line, and would lose by that alone.
- **`random` favours Go and Rust, on purpose of theirs**: they have a call that takes the place and the piece at once (`ReadAt`, `read_exact_at`) and reads that and no more. SG has `seek` and then a read, and its reader fills
  its 64 KB. The second input is where that pays.
- **`copy` is one call in SG and in Rust**, and Go has none, so its program is the one people write, around `io.Copy`. On Linux Go and Rust have the system copy the bytes. On macOS, where the disk is APFS, Rust's call makes
  a clone, which copies nothing until one of the two is written to.
- **`list` asks for the names in order**, which SG's and Go's calls give. Rust's gives them as they come, and its program sorts them, as its documentation says to. **`walk` favours Rust a little**: it needs no order, and
  `walkdir` makes none, where SG and Go have put each folder in order before they give it.
- **`walk` is written out in SG**, which has no call for it: the program lists a folder and calls itself for each folder in it. Go has `filepath.WalkDir`.
- **`root` is not done the same way.** Go opens each folder on the way by itself, on every system. SG and `cap-std` have Linux do it in one call, and SG has macOS do so too. All three refuse a name that leads out,
  by `..`, by a `/` before it or by a link. SG refuses also what Windows would take for something else (`CON`, `a:b`), on every system.
- **`async` is a call of its own in SG and in `tokio`**, which give it to a thread that may wait. Go has one kind of function, and its scheduler takes another thread when one waits, so its program is `small` from 64 goroutines.
- **What is written is held to be the same**, by name, by mode and by byte, in every build, before anything is timed.

**Left out:** waiting until the disk has the bytes (`sync`), which is the disk's time and not the program's; a file put in memory (`mapRead`), which is `unsafe` and which Go's library does not have; the watching of a folder,
whose time is the system's, and which was [held to `inotifywait` and `fswatch`](../../design/decisions/2026-11-27.md#slice-199) where it was built; locks of files, links and modes, which a program asks for once; and the
search for a pattern in many files, which is [`grep`](../README.md).

## Running

```sh
python3 trials/measure.py std/files            # checked, then measured
python3 trials/measure.py std/files --closing  # the second inputs
python3 trials/measure.py std/files --check    # only that every build says the same
```
