# The file server

GET and HEAD of the files under a folder over HTTP/1.1, in SG, Rust, Zig and C (choices 1861-1873), under
the lane's load, with nginx measured beside them. What every version does the same way is written at the top
of [`c/files.c`](c/files.c); the numbers are in [Servers against Rust, Zig and C](../../../benchmarks/server.md#files).

The same server of SG is measured beside what Go and Rust serve files with, by [`web_files.py`](../../web_files.py) and in cases of its own (choice 4633):
[Beside Go and Rust](#beside-go-and-rust) says which and why.

| Folder | What it is |
|---|---|
| [sg](sg/files.sg) | On `HttpConnection` of the package `http`: the disk asked as tasks (`File.openRegularAsync`, which opens only a regular file, and `writeFromAsync`), the size and the time asked of the open file (`reader.info()`), each connection a task, a body begun with its length (`beginAsync(status, type, length)`) and taken from the file with `writeFromAsync`, which the system sends by itself (choice 4675) |
| [rust](rust) | hyper 1 on tokio with `tokio::fs` and `tokio-util`'s `ReaderStream`, written by hand and not with `tower-http`'s `ServeDir`, whose own ways (a folder listed, its own 404s and ranges) would keep the four from being held to one another |
| [go](go/files.go) | `http.FileServer` of Go's library, as the documentation of `net/http` shows it. For `web_files.py` alone |
| [rust-axum](rust-axum) | `ServeDir` of `tower-http` in [axum](https://github.com/tokio-rs/axum), as axum's `examples/static-file-server`. For `web_files.py` alone |
| [zig](zig/files.zig) | `std.http.Server` on `Io.Threaded`, a thread for each connection; the file read with `readPositional` into a buffer of 64 KB and written, never with `sendFile` |
| [c](c/files.c) | epoll, a loop on each core, `stat`, `open` and `pread` in the loop as nginx does without `aio threads`; with `-DSENDFILE` the body goes out with `sendfile`, measured beside the four as what reading the file into the program costs (1864) |
| [check.py](check.py) | Every server held to a model of the rules in Python, over raw sockets: 320 requests at every edge, 1,001 ranges at random, requests sent together, files cut, grown and removed while they are sent; with `--stand` clients of 1 GB that do not read, read slowly, reset halfway, and end their side and go; with `--nginx` where nginx answers otherwise, printed and not held |
| [measure.py](measure.py) | The cases, on Linux in the lane's image, on the machinery of `../measure.py` |

SG's server started with `--inside 1` opens its files through a `DirectoryRoot` of the root
([slice 200](../../../design/decisions/2026-11-27.md#slice-200)): a link under the root that leads out of it is
not followed, and its file is a 403. The four versions follow such a link, as nginx does, and `check.py` holds them
to that, so this way is not one of the four: `measure.py` measures it beside them as `sg-root`, to show what a root
costs a server. On 27 November 2026 it answered as many requests as the server without a root, within what one server
differs from itself between two runs (1,000 files of 1 KB over 50 connections: 454,354 and 477,626 answers a second
without, 467,670 and 471,942 with), in the same memory.

```sh
python3 trials/server/files/measure.py              # every case, on Linux in the image
python3 trials/server/files/measure.py --check      # check.py and the load's own check, natively
python3 trials/server/files/check.py --stand sg=trials/target/server-bin-darwin/files-sg ...
```

## Beside Go and Rust

What a server of files answers in a second and what that costs, in SG, Go and Rust (choice 4633). [`web_files.py`](../../web_files.py) starts each program, asks it and makes the tables, in the way of [`web`](../web/README.md#how-they-are-asked): one half of the processors for the
server and one for what asks it, two seconds that do not count before the ten that do, three rounds in an order drawn anew.

**The numbers are in [The network against Go and Rust](../../../benchmarks/network.md)**, of 1 and 2 January 2027. The cases and both of their inputs were chosen before a number of Go or of `ServeDir` was seen, and the second inputs were first run once SG had been mended by the first (choice 4057). The first inputs are those of the four versions above, whose numbers for SG and hyper have been known since 24 November 2026. Of the new servers one round of `huge` and of `fresh` was seen, first inputs, in a container on a Mac on 31 December 2026, to see that a run ends and makes its tables; of every other case only its small form in the check.

| Build | What it stands on |
|---|---|
| SG | [sg](sg/files.sg), by hand on `HttpConnection`: `std` has no server of files, so the rules of paths, ranges and dates are written in the program |
| Go `net/http` | [go](go/files.go), `http.FileServer` |
| Rust `ServeDir` | [rust-axum](rust-axum), what a service of Rust serves its files with |
| Rust hyper | [rust](rust), by hand as SG's is, so that Rust is not judged by a library alone. The quicker of the two counts |

SG is held to the best of the three, case by case. nginx is asked the same and has a table of its own: it is what files are served with where speed is all, and not one of those compared.

| Case | What is asked | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `small` | Files of 1 KB | Icons, small answers of an interface kept as files. Finding and opening the file is the work here, not sending it | 1,000 files, 50 and 1,000 clients | One for all three, `site`: the 98 files of a site, from an icon of 200 bytes to a photograph of 2 MB, asked for by 200 clients with the head of a browser. The names and sizes of twenty are those the entries of [HttpArena](https://github.com/http-arena/HttpArena) serve; pages, icons and photographs are added. **Sizes that change from one request to the next**, as they do on every site |
| `middle` | Files of 64 KB | A script or a picture of a page. One piece of the body, so reading and sending count as much as opening | 100 files, 50 and 1,000 clients | |
| `large` | Files of 1 MB | Photographs, archives. Nearly all of the work is moving bytes | 20 files, 50 and 1,000 clients | |
| `huge` | A file of 1 GB | A download, a film, a backup. **Megabytes a second count**, not answers | One client | 8 clients, one of which takes 6.5 MB a second: the others must not wait for it, and what it does not take must not pile up in the server |
| `range` | A part of the file of 1 GB | What a player of a film and a download that is taken up again ask for | 4 KB at random places, 50 clients | 1 MB after another, as a player asks, 50 clients |
| `fresh` | Files the client has already | Most of what a browser asks a site for a second time: the answer is a 304 with no body | All are still the same, 50 clients | The files of the site, half of them changed since, 50 clients. The client says from when it has them, and not their `ETag`, which `ServeDir` alone writes |
| `many` | One of 10,000 files of 4 KB | A store of many small files, where no file is asked for twice in a row | All in one folder, 50 clients | Eight folders deep, 100 folders with 100 files each |
| `missing` | A file that is not there | Links that have gone old. Nothing is opened, so this is the least a server does | 16 names, 50 clients | Paths that lead out of the folder, in ten ways, and what is looked for by those who want in (`/.env`, `/wp-login.php`), as any server on the net is asked all day. Each must be refused |

**How each is held to it.** Every answer of a case is held to its bytes while it is measured. `--check` holds SG and hyper to [check.py](check.py), at every edge, as before. Go's and `ServeDir`'s ways are their own (a folder without a page is listed by Go, a path that leads out is 404 in both and 400 in SG), so all four are held to
what no server of files does otherwise: the bytes, their number, the type and the time of the change; HEAD; parts of a file, and 416 past its end; 304 and 200 by the date; the page of a folder and the way to it; 404; and that a file beside the folder comes out by none of the paths of `missing`.

**Whom it favours, and what to know**

- **SG and Go send a file with `sendfile`**, where the kernel takes the bytes from its cache to the connection without the program: Go's `http.FileServer` does so by itself on Linux, and so does SG's `writeFromAsync` since 1 January 2027 ([choice 4675](../../../design/decisions/2027-01-01.md#a-writer-takes-what-a-reader-has)), which was made because the first numbers of this table showed what it cost to be without it. hyper and `ServeDir` read 64 KB and write them: tokio has no call that does it. That favours SG and Go, most in `large` and `huge`, and nginx too.
- **SG's server is 462 lines and Go's 34.** The numbers say nothing of that.
- **SG has its limits of time on**, as `HttpOptions` has them: how slowly a client may send its request and take its answer. Go's server, axum and hyper have none.
- **SG asks the kernel first for a read that does not wait**, which the file system has to know. The files lie on a volume of xfs in the image, as a container's data does; on the layers of an image each read of SG's goes to a thread and is slower.
- **Go is told the types of `.bin` and `.woff2`.** It asks the system for those it does not know, and reads 512 bytes of the file where nobody knows; what is installed on a machine would decide what is measured. In Go's favour.
- **`ServeDir` has mimalloc and the profile of the other programs on axum** ([sql](../sql/README.md)); axum's example has neither. In Rust's favour.
- **nginx has no type for `.bin` either way and writes no `ETag`**, which none of the four does; its memory is the sum of what its processes hold, each page they share counted once, and it has no peak.

**Left out:** files that lie compressed beside themselves (`.gz`, `.br`), which `ServeDir` and nginx can send and Go's library and SG's program cannot; files over TLS and HTTP/2, whose cost [`web`](../web/README.md) measures; and a disk that has to be waited for, since every file is read into the system's cache before a case.

```sh
python3 trials/web_files.py --linux           # measured, in the image
python3 trials/web_files.py                   # measured, on Linux itself
python3 trials/web_files.py --linux huge      # only the cases whose names begin so
python3 trials/web_files.py --list            # the cases
python3 trials/web_files.py --check           # only that every server answers what it must, on macOS too; `--short` without the cases
```

## Fairness of the four versions

- No version keeps a file in memory; each reads the system's cache, which every file is read into before a
  case, so that the disk is measured in none. The files lie on a volume of the machine's own file system (xfs),
  as a server in a container serves them: the layers of the image (overlayfs) and tmpfs have no reads told not
  to wait (`RWF_NOWAIT`), which SG asks for first (choice 1872), and on them every read of SG's goes to a thread.
- The body goes in pieces of 64 KB read into the program and written in Rust, Zig and C. In SG it did too when the
  four were measured against one another, in November 2026, `sendfile` being a way of working, which goes into all
  or none (choice 1819); since 1 January 2027 `std` sends a file so by itself (choice 4675), and the version to
  hold SG to is C's with `-DSENDFILE`. Rust's hyper and tokio do not have it. nginx uses it as it is usually run.
- The disk is asked as each language's server asks it: Rust hands every call to a pool of threads and waits, as
  `tokio::fs` does; SG asks first where the kernel promises not to wait and hands the call over only when it
  would (choices 1871, 1872: SG's rule is that nothing holds the thread in async code); Zig blocks the thread of
  its connection; C blocks its loop, as nginx does by default. Zig's io_uring (`Io.Evented`, `zig/uring.zig`)
  was to be measured beside its default and does not compile in Zig 0.17.1, which `measure.py` says.
- `If-Modified-Since` is let be where the request has an `If-None-Match`, as RFC 9110 has it (choice 4633): until 31 December 2026 the four answered 304 there. `ServeDir`, asked with the head of a browser, showed it.
- Each version opens the file before it looks at `If-Modified-Since` and `Range`, so a file that cannot be read
  is 403 whatever they ask, as nginx answers it (1873). C, Rust and Zig ask what the path is first (`stat`) and
  then open it, two calls; SG opens with `File.openRegular`, which on Linux looks at the path through a
  descriptor of the path alone and at the open file again, since nothing opens only a regular file in one call
  before Linux 7.2 (`OPENAT2_REGULAR`): four calls, two of them walking the path.
- What each language's HTTP refuses before the server sees it (a lower-case method, a byte that is not ASCII
  in the target) is held to its status only, or to the connection closed; Zig's `std.http.Server` writes
  `content-length: 0` on a 304, which `check.py` lets be.

## What it found

- `std/http` could not send an answer whose length was known before its body: an answer begun was always in
  chunks. `beginAsync` takes the length now (1865).
- `std` had no HTTP dates and no percent-encoding (1866, 1867).
- `File.info` was called as it is in an async function, holding the thread while the disk answered (1871).
- Measured first, every call of the disk handed to a thread, SG gave a sixth to an eighth of C's answers, level
  with Rust; asked first where the kernel will not wait (1872), with a body's large parts sent without a copy
  and a buffer the size of a small file, it gives what the tables show.
- `check.py` itself: a client's small buffer set after the connection made Linux drop what the server had sent
  into the larger window, and the resending backed off past 20 seconds for every server; it is set before.
- The scan of which function holds its thread missed a static function written `Type.f(...)`, so a function
  calling `File.exists` or `SocketAddress.lookup` was not found holding; and a task started inside `std` by
  another function of `std` was placed where the program called it, which C could not take as a constant.
- For a file of 1 KB SG made twice C's calls of the system: `File.infoAsync` and then `File.openAsync` each
  looked at the path through a descriptor of its own before the file was opened, so that no FIFO would be.
  `File.openRegular` and `reader.info()` (1873) take one walk of the path and one close away: 0.71 times C's answers of 1 KB with 50 connections where it was 0.66, and 0.63 with 1,000 where it was 0.52.
- Rust and Zig served a target with a byte that is not ASCII, which HTTP does not allow; SG accepted the last
  second a `DateTime` holds, where the three others stopped a second early. The four agree now.
