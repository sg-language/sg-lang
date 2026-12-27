# std: the system

The modules of `std` that ask the system for what it keeps and what it runs, each alone, in SG, Go and Rust: `files`, with its folders
(choice 4321), `path`, `environment` and `command_line` (choice 4322), and `process` (choices 4047, 4323). [Two programs](#two-programs) have them at once (choice 4325).
The modules of [text and data](README.md) and those of [bytes](bytes.md) have pages of their own, and how anything here is measured is in
[How it is measured](../../benchmarks/method.md). The numbers are in [Files and the system against Go and Rust](../../benchmarks/system.md).

## Why these

- **Nearly every program reads a file before it does anything else**, and most tools do nothing else: a build, a backup, a search, a server that sends what lies in a folder.
- **The work is the system's, and the way to it is the library's.** One read costs the system the same in every language. How many times it is asked, how much is
  copied on the way and what is made for each name is up to the library, and that is what is measured here.
- **Many small files are not one large one.** With one the bytes count; with many the opening, the asking and the closing do. So each stands here for itself.
- **A path is made for every file and every page asked for**, a variable and a command line are read when a program begins. They are small, and stand here because each is in every program, and because a tool that
  is started a thousand times by a script pays for its beginning a thousand times.
- **Builds, editors, runners of tests and deployments are programs that start programs.** The one started costs the same whoever starts it, so what is measured is the way there: how it is begun beside a large program, how its
  output comes back, and how many are waited for at once.
- **Each is the call people know**: that of Go's library and of Rust's, or of the package or crate nearly every program takes where the library has none, written as its documentation shows it, with nothing
  tuned.
- They are in [`measure.py`](../measure.py), `std/files`, `std/path`, `std/environment`, `std/command_line`, `std/process`, `std/mirror` and `std/runner`, with their inputs.

**What had been seen before.** Of `files` nothing: no case of it had been run in any of the three languages when it was put here, but to see that they say the same and to choose how many times each does its work.
Paths pushed and joined, a variable read and a usual command line were run in SG and Rust on 23 November 2026, the last two for their memory alone; what they told is in [the library](../../benchmarks/library.md). Those
of paths have other names in them since, and `inside` is new, as are all three in Go. Five of the first inputs of `process` were run in all three languages on 22 December 2026, before Go and Rust were told to leave the errors where
they are; its `pipeline` and `limit` are new. Both programs are new too, and nothing of them had been measured but how long SG takes for their first inputs, by which their sizes were chosen. **The second inputs** are not run while SG is mended (choice 4057).

## files

`File`, `Directory`, `DirectoryWalk`, `StreamReader` and `StreamWriter` of `std.files`; `os`, `bufio` and `path/filepath` in Go; `std::fs` and `std::io` in Rust, with `walkdir`, `cap-std` and `tokio`.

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
- **`random` favours Go and Rust, on purpose of theirs**: they have a call that takes the place and the piece at once (`ReadAt`, `read_exact_at`) and reads that and no more. SG has `seek` and then a read, and its reader takes
  4 KB after a `seek` far away and more with each read that goes on from there (choice 4398; it was 64 KB at once before that). The second input is where that pays.
- **`copy` is one call in SG and in Rust**, and Go has none, so its program is the one people write, around `io.Copy`. On Linux all three have the system copy the bytes. On macOS, where the disk is APFS, the call of SG, for a
  file of 128 KB or more, and that of Rust make a clone, which copies nothing until one of the two is written to; `io.Copy` copies the bytes there.
- **`list` asks for the names in order**, which SG's and Go's calls give. Rust's gives them as they come, and its program sorts them, as its documentation says to. **`walk` favours Rust a little**: it needs no order, and
  `walkdir` makes none, where SG and Go have put each folder in order before they give it.
- **`walk` is a loop in SG and Rust and a function given to a call in Go**: `Directory.walk`, `walkdir`, `filepath.WalkDir`. The size of each file is asked for by its path in all three.
- **`root` is not done the same way.** Go opens each folder on the way by itself, on every system. SG and `cap-std` have Linux do it in one call, and SG has macOS do so too. All three refuse a name that leads out,
  by `..`, by a `/` before it or by a link. SG refuses also what Windows would take for something else (`CON`, `a:b`), on every system.
- **`async` is a call of its own in SG and in `tokio`**, which give it to a thread that may wait; on Linux SG reads a file of up to 256 KB that the system has at hand without one (choice 4397). Go has one kind of function, and its scheduler takes another thread when one waits, so its program is `small` from 64 goroutines.
- **What is written is held to be the same**, by name, by mode and by byte, in every build, before anything is timed.

**Left out:** waiting until the disk has the bytes (`sync`), which is the disk's time and not the program's; a file put in memory (`mapRead`), which is `unsafe` and which Go's library does not have; the watching of a folder,
whose time is the system's, and which was [held to `inotifywait` and `fswatch`](../../design/decisions/2026-11-27.md#slice-199) where it was built; locks of files, links and modes, which a program asks for once; and the
search for a pattern in many files, which is [`grep`](../README.md).

## path

`Path` of `std.files`; `path/filepath` in Go; `std::path` in Rust. A path is a text in all three, and none of these calls asks the system anything.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `push` | A path built from its folders and a name, a part after another onto one text, then taken apart into its name, its extension and its folder | A program that walks a folder, unpacks an archive or answers with a file does it for each one | 5,000,000 paths of one to four folders with short names, a fifth of them from the root | 1,000,000 paths of eight to fifteen folders, whose names are long and past ASCII: the bytes copied, and the way back to the last `/`, are what is left |
| `join` | The same, but each part joined into a new text | How most code is written, since it needs no text to add to: `Path.join(folder, name)` | The same paths | The same deep paths: each part copies all that is before it once more |
| `inside` **new** | A name from outside joined to a folder, unless it leads out of it | A file asked for, a form with a file, an entry of an archive: the check that is forgotten | 10,000,000 names, a thousand over and over, one in ten of which leads out, by a `..`, by a `/` before it or by more `..` than it has folders | 2,000,000 deep names: whoever asks part by part, or letter by letter, does so for 250 bytes |

The parts are drawn from lists in the program, by the same small generator from the seed 1, and what the paths came to is printed: their bytes, and those of each kind of part.

**The builds.** Go has one. Rust has one, and the same [tuned](../../benchmarks/method.md). Both count.

**Whom it favours, and what to know.**

- **Go has no call that adds to a path where it lies.** Whoever has all the parts gives them to `filepath.Join` at once, so that is its `push`. It makes one text of them, of the length they need, where SG's and Rust's
  grows with each part.
- **`filepath.Join` cleans what it joined**, taking `.`, `..` and `//` out of it, each time. SG and Rust join what they are given as it is written. In `join` Go so looks at the whole path once for each part.
- **`inside` favours Go and Rust, on purpose of SG's.** Go has `filepath.IsLocal`. Rust has no call, and its program is the one people write: every part of the name must be an ordinary one (`Component::Normal`). SG's
  `Path.joinInside` refuses more, the same on every system: names Windows would take for something else (`CON`, `a:b`, `a.`), empty parts and characters of control. So it looks at each character. What is refused here is
  refused by all three.
- **Rust gives an extension without its `.`**, which its program counts, so that the bytes are the same. Where the three take a path apart in ways of their own (`a/file.`, `logs/`), nothing is measured; the
  differences stand in [the library](../../benchmarks/library.md#path).

## environment

`Environment.get` of `std.os`; `os.LookupEnv` in Go; `std::env::var` in Rust.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `read` | One variable read, over and over | Settings of a service come this way. A program should read them once, when it begins; many read them at each request, and it should not matter | A list of folders of 63 bytes, 5,000,000 times | A value of 4 KB, a certificate or a list of rights, in the middle of a thousand variables, 1,000,000 times: Kubernetes gives a program seven for each service beside it, and whoever looks for one from the first to the last goes past five hundred |

**The builds.** Go has one. Rust has one, and the same tuned. Both count.

**Whom it favours, and what to know.**

- **It favours Go**, which puts the variables into a map when the first is asked for, and gives a value where it lies. SG and Rust look through them all, as C's `getenv` does, and give a new text each time, which is the program's
  own. Rust also takes a lock, since its library can set a variable while another thread reads one; SG has no call that sets one.
- **SG and Rust look whether the value is UTF-8**, and Go does not. SG gives a value that is not as text too, with a character for each such byte (choice 1950), and Rust says it is none.

## command_line

`CommandLine` of `std.commandline`; [`pflag`](https://github.com/spf13/pflag) in Go, the parser under Cobra, which `docker`, `kubectl` and `gh` are written with; [`clap`](https://github.com/clap-rs/clap) in Rust, with its
`derive`. The program is the front of a packer of files, `pack [OPTIONS] FORMAT FOLDER [FILES]...`: four flags, three options, two words in their places and the rest. It packs nothing, and prints what it read.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `usual` | The program started, its command line read, what it read printed | A tool in a script, in a build, in `xargs`: started for each file, it has to begin and to end quickly | `-vfn --level=9 -o out.zip zip src -xa*.tmp --exclude *.log notes.txt -- -odd.txt -`: every way people write one, 1,000 starts | The same with `--exlude`: the error, with the option it takes to be meant, and the exit code 2 |
| `words` | The same with a long command line | `tool *` in a full folder, and `xargs` | 10,000 names of files, 300 starts | `--exclude` with a pattern 10,000 times, 300 starts: values of an option in place of words, twice as many |

**The builds.** Go has one, `pflag`: the `flag` of its own library reads neither `-vfn` nor `-xa*.tmp`, and stops at the first word that is no option. Rust has `clap`, as most of its programs do, and once more
[`lexopt`](https://github.com/blyxxyz/lexopt), a parser as small as SG's, with the help written by hand (choice 1796); each also tuned. All of them count.

**Whom it favours, and what to know.**

- **What is measured is mostly the start of a program.** To read thirteen words takes a few microseconds, and the system needs hundreds of times that to begin a program and to clear up after it. That is what the user of a tool waits for, and here
  a language shows what it does before `main` and how large its programs are.
- **The program is started by [`once.c`](../once.c), one after another** (choice 4322), and the times are those of all the starts together. The memory is the mean of theirs.
- **Each checks as much as its library does.** `clap` and SG look for the option that was meant, when one is not known; `lexopt` and `pflag` do not, but `pflag` writes the whole help beside the error, where the others write a few lines.
- **The help is each library's own**, so only the exit code of `--help` is held to be the same.

## process

`Command`, `Process` and `Pipeline` of `std.os`; `os/exec` in Go; `std::process` in Rust, and `tokio::process` where many are awaited or one has a limit. The programs started are those of the system, `true`, `echo`,
`cat`, `head`, `wc` and `sleep`, the same files for the three languages.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `run` | A program started and waited for, one after another | A build that calls a compiler, a hook, a script: what a start costs by itself | `true`, 2,000 times | The same by a program that holds 1 GB: a system that copies the program to start another (`fork`) pays for each page of it, and one that is told what to start (`posix_spawn`) does not |
| `output` | The same, and what it wrote taken as text | `git rev-parse HEAD`, a version, a list: most programs are run to be asked something | `echo` with a line, 2,000 times | 1 MB in many writings from `cat`, 1,000 times: how a text grows whose length nobody knows before, and the look whether it is UTF-8 |
| `many` | `output` from many tasks at once, each waiting for its own | A build with `-j`, a runner of tests | 8,000 lines, 8 tasks | 8,000 lines, 64 tasks, more than there are cores: the waiting is left |
| `read` | What a program writes, read while it runs | The log of a build, a dump of a database, a film being converted | 8 GB, 64 KB at a time | 1 GB of a log by its lines, as whoever follows a build reads it |
| `pipe` | Bytes given to a program and read back from it at the same time | A filter, a compressor, a formatter of code. Who writes all of it before reading any waits for ever | 4 GB through `cat`, 64 KB at a time | 4 GB, 4 KB at a time: many small writes, which must not each go to the system |
| `pipeline` **new** | Three programs joined by pipes, and what the last wrote taken | `a \| b \| c` of a shell, without the shell | `head`, `cat` and `wc` over 100 bytes, 1,000 times: three starts, two pipes, three ends | 1 GB through the three, 4 times: the bytes go from one to the next, and should cost the program that joined them nothing |
| `limit` **new** | A program that may run only so long, and is stopped after that | A test that hangs, a tool called by a server: whoever starts programs of others needs it, and it is what is forgotten | `sleep 0`, 2,000 times, with 10 seconds that none of them needs: what the limit costs when all is well | `sleep 60`, 300 times, with 10 milliseconds: each is stopped and waited for until it is gone |

**The builds.** Go has one. Rust has one, and the same [tuned](../../benchmarks/method.md). Both count.

**Whom it favours, and what to know.**

- **The programs started are in the numbers.** The system counts the time of the processor of a program with that of those it started and waited for, and gives as memory that of the largest among them. It is the same amount for each
  language, and makes the ratios smaller than they would be without it: most of `pipe` is `cat`.
- **Each leaves to the program the streams it does not take.** SG does so by itself. Go gives a program the null device where nothing is said, and `Output` of Go and `output` of Rust read the errors as well, through a pipe
  more, so both are told to leave them, or SG would win by doing less.
- **SG looks whether what it takes as text is UTF-8, as Rust's program does**, and Go does not.
- **A read takes what the pipe holds in Go and Rust, and fills its 64 KB in SG** (`readBytes`; `readSome` gives what is there). Where the pieces are of 4 KB Go and Rust have 64 KB before the pipe, on both ways, which SG has by itself.
- **On macOS the runtime of `tokio` has four threads**, and by itself it would have one for each core. The system refuses some of the starts there when more than eight or so come in the same moment, from Rust's program in nearly every run
  of 16 tasks or 64; with four it ended every time with a short `PATH`, and 8 tasks were done no later (choice 4324). With
  a long one, `echo` in its 18th folder, 15 of 16 runs from 8 tasks ended with that error also with four, since Rust has the system try a start in each folder before it: so on macOS give `process` and `runner` the folders of the system first in `PATH`. Go and SG start theirs without that. On Linux nothing is set.
- **`many` and `limit` wait without a thread in SG and in `tokio`**, and Go's goroutines do so by themselves. In `limit` Go's program is the example of `CommandContext`, and Rust's is a `timeout` around `wait`, with `kill` after it, which
  waits until the program is gone, as SG and Go do. A `timeout` around `output` with `kill_on_drop` would be shorter and leave that to later.
- **With 10 milliseconds for each, 300 runs take three seconds in any language.** What can differ is how late the program is stopped and what the waiting costs the processor.

**Left out:** groups, sessions and a terminal for a program (`newGroup`, `newSession`, `terminal`), which a shell needs once for each job; a program let go of (`detach`); the signals a program listens for, which come once; and a
folder or variables of its own for the program started, which the system is told in the same call.

## Two programs

`mirror` keeps a folder the same as another and `runner` runs jobs that wait for one another (choice 4325). Each calls the modules of this page as often as such a program does, so that a table says what is left of a difference where a
call has the share of the work it has in a program.

| Program | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `mirror` **new** | Walks a folder, takes the SHA-256 of every file in it and holds it to a manifest, a list as `sha256sum` writes one. What is new or holds something else is copied beside the other folder and put in its place in one step, what is gone is deleted with the folders that are empty then, and the manifest is replaced the same way | What puts a site in its place does, what keeps a second disk or a package up to date, and what a build does that asks which of its sources changed. It goes by what the files hold and not by their times, which are all new where a folder was just built or checked out, so every byte is read each time | A site of 49,500 files of 200 bytes to 8 KB in 5,000 folders, two versions: 2,000 files hold something else, 500 are new and 500 are gone; first the one is followed, then the other | 40 films of 12.5 MB, of which one holds something else, two versions: hardly a file is opened and hardly one is copied, and what is left is the reading and the hash |
| `runner` **new** | Reads a list of jobs, each a name, the jobs it needs and a program with its words, and runs each when all it needs have passed, no more than 8 at once, in a folder, with a variable of its own, its output and its errors in a file and a limit of 10 minutes. At the end it tells which failed, with the last lines of what they wrote, and how many passed, failed and were skipped | What `make -j`, `ninja`, a runner of tests and a service of builds do: programs that start programs, know what comes after what, and must not fall behind while many run | 2,000 jobs of a build, each a small program that prints its name or joins what those before it wrote: 40 with nothing before them, 1,600 that need one or two, 320 that need five of these, 40 that need four of those | 400 jobs that write 1 MB each, one in four failing after that, and all but the first 100 behind another: what needs a job that failed is skipped, and the end of each long log is read |

**What each asks of the modules:**

| Module | `mirror` | `runner` |
|---|---|---|
| `files` | Each folder listed in the order of its names, each file opened and read 64 KB at a time; files copied, put in the place of others and deleted; the manifest read and written by its lines | The jobs read by their lines; for each job a file made for what it writes, and its size at the end; the last 8 KB of the log of one that failed |
| `path` | A path for each folder and each file; a name of the manifest joined to the folder, which it may not lead out of | A path for each log |
| `process` | | Each job started in the folder of the logs, with nothing to read and its two streams in one file, up to eight awaited at once, each with a limit |
| `environment` | | How many at once, where the command line does not say; and for each job all the variables with one more |
| `command_line` | Two flags, an option that may be given again and the words | Three options with numbers and two words |
| `hash` | The SHA-256 of every file | |

The two versions of a folder and the copy of the first are made by `measure.py` from a seed, and lie where the folders of [`files`](#files) do. **The copy stays from one run to the next**: a run follows the second version and then the first, and so
leaves it as it found it, with a manifest the next one reads, whatever language that is in. The site has a folder `.git` too, which each is told to pass over. The jobs are of a seed as well, and stand in their list in no order. What the
programs print, the copy and its manifest, and the logs are held to be the same in every build before anything is timed, the copy by Python to the folder it follows.

**The builds.** Go has one, with `pflag`. Rust has one, with `walkdir`, `sha2`, `hex` and `clap` in `mirror` and with `tokio` and `clap` in `runner`, and the same [tuned](../../benchmarks/method.md). All of them count.

**Whom it favours, and what to know.**

- **What is said of [`files`](#files), [`path`](#path) and [`process`](#process) holds here too**: Rust's copy makes a clone on macOS, and Go and Rust have Linux copy the bytes; the programs that are started are in the numbers of `runner`, the
  same for each language; and the runtime of `tokio` has four threads on macOS.
- **`mirror` walks with the call each language has**, as `walk` of [`files`](#files) does. `Directory.walk` and `filepath.WalkDir` give the names in order, and `walkdir` is told to.
- **Each is on one thread in `mirror`.** To take the sums on several would be quicker in all three, and is another program.
- **The names in the manifest favour Go**, which cuts the sum and the name out of one text of the line. SG and Rust make a text of each.
- **A name that leads out of the folder is refused by all three**, and SG refuses also what Windows would take for something else (`a:b`), on every system. No input has one.
- **What a job writes does not go through `runner`.** The file is opened before the job starts and handed to it, for the output and the errors both, in all three, so 1 MB costs the runner no more than a line does.
- **Each job gets all the variables of the runner and one more**, by the call each library has for it: `setVariable`, `Environ` with one put behind it, `env`. Each makes them anew for each job.
- **`runner` starts a task for each job**, which waits for its program and its limit: an async function in SG, a goroutine in Go, a task of a `JoinSet` in Rust. The programs are started on several threads in all three; the rest of the program is on one.

**Left out:** a comparison by time and size, which reads no file and stands in `info` of [`files`](#files); waiting until the disk has the bytes; links, which `mirror` passes over; what a runner shows on a terminal while it works; and
jobs that are run again when they fail.

## Running

```sh
python3 trials/measure.py std/files            # checked, then measured
python3 trials/measure.py std/files --closing  # the second inputs
python3 trials/measure.py std/files --check    # only that every build says the same
```

`std/path`, `std/environment`, `std/command_line`, `std/process`, `std/mirror` and `std/runner` in the place of `std/files` do the same.
