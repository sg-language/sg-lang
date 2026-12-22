# Compression

*Part 16 of [the foundation](README.md). Written on 8 December 2026, before any of it is built. Nothing here is
decided until the part starts and this page is gone over together (choice
[3069](../../decisions/2026-12-07.md#the-tagline-and-the-foundation)); the proposals are numbered on this page, and
get the numbers of choices then. It adds Brotli and zstd beside the DEFLATE, zlib and gzip `std` has, gives every
one an async side for the server of [part 5](http-server.md) and the client of [part 14](http-client.md), and lets
a zip archive be written as a stream. Some were decided before the part started, on 8 December 2026, each marked
where it stands: Brotli and zstd written in SG at every level (proposal 1, choices 3135 and 3136), and the bounds of
a decompression (proposal 6, choice 3135).*

**On this page:** [What it is for](#what-it-is-for) · [Where SG stands](#where-sg-stands) ·
[How others do it](#how-others-do-it) · [Brotli and zstd](#brotli-and-zstd) · [Over HTTP](#over-http) ·
[Bounds](#bounds) · [Zip as a stream](#zip-as-a-stream) · [Not taken](#not-taken) ·
[What the language gains](#what-the-language-gains) · [What it costs](#what-it-costs-and-how-it-is-measured) ·
[The slices](#the-slices)

## What it is for

An answer of JSON or of a page compressed by Brotli is a fifth of its size, and over a slow link that is most of
the time a user waits; zstd compresses as well as gzip at many times its speed, which is what a server pays for
when it compresses as it answers. Browsers speak both: Brotli for years, zstd since Chrome 123 and Firefox 126.
A client of [part 14](http-client.md) is answered in them, and a program that exports many files at once sends a
zip that it writes as it reads them.

The aim: Brotli and zstd in SG, both ways, as DEFLATE already is; every codec a stream, sync and async; an answer
compressed only when it pays and only when it is safe; every decompression bounded by what it gives and by the
memory it holds; and the speed of the libraries of C that the rivals call.

## Where SG stands

- `std.compression` holds DEFLATE, zlib and gzip in SG, both ways, at once or as a stream, the compressor giving
  zlib's bytes level by level ([compression](../../../website/docs/library/compression.md), choices 1465, 1466
  and 1482 to 1489); every decompression takes a limit on what it gives. Zip archives are read and written over
  them, checked for Zip Slip and bombs before anything is read.
- The streams are sync only (`IReader`, `IWriter`); the server and the client of HTTP read and write async ones.
- [Part 8](http-middleware.md#caching-and-compression) compresses answers with gzip and deflate, off over HTTPS
  unless a route asks, and counts a compressed body of a request after it is decompressed.

## How others do it

| | gzip and DEFLATE | Brotli | zstd |
|---|---|---|---|
| .NET | zlib-ng, a library of C, since .NET 9 | Google's library of C | Packages over the library of C |
| Go | `compress/gzip` in Go; klauspost/compress, faster, in Go | Packages, a port in Go | klauspost/compress, in Go |
| Rust | flate2 over miniz_oxide (Rust) or zlib-ng (C) | `brotli`, a port in Rust | `zstd`, over the library of C |

## Brotli and zstd

1. **Both written in SG, both ways, at every level,** as DEFLATE is. *Decided before the part started ([choices 3135
   and 3136](../../decisions/2026-12-08.md#brotli-and-zstd-every-level-in-sg)).* The decoders come first, since what
   they read comes from outside and is where memory safety pays most; then the encoders of the levels a server uses
   as it answers (Brotli 1 to 6, zstd 1 to 9); last the highest levels (Brotli 7 to 11, zstd 10 to 19 and its ultra
   levels 20 to 22), which cost seconds for a file and are used for files compressed ahead, when a site is built;
   part 8 sends the files they made. No library of C is under any of them. The dictionary of Brotli, 122 KB that RFC
   7932 sets, is in a program only when the program uses Brotli.

2. **The same shape as gzip's:** `Brotli.compress(data, level)`, `decompress(data, limit)`, a `reader`
   and a `writer` over a stream; and now `asyncReader` and `asyncWriter` for each codec, DEFLATE, zlib and gzip
   included.

3. **Encoders sized for an answer:** the window of an encoder no larger than what it is given, up to 4 MB, so that a
   small answer costs a small encoder; an encoder's tables kept for the next answer on the same worker, not made
   again each time.

## Over HTTP

4. **The coding chosen by the client's weights,** among those the server allows: zstd, then Brotli, then gzip when
   the client gives them the same weight, since zstd is the cheapest for the server at the same size. An answer is
   compressed by part 8's rules (a type of text, 1 KB at least, never over HTTPS for a route that does not ask, as
   BREACH reads a secret from the size of a compressed answer that also holds what an attacker sent).

5. **A client asks for all four** and decompresses what comes, within the bounds of proposal 6; a server takes a
   request's body in them when the route allows it ([part 8](http-middleware.md#limits)). Until then, and for any other
   coding, a handler of the client opens it with `HttpAnswer.reading` ([choice
   4037](../../decisions/2026-12-22.md#an-answer-over-a-stream-and-the-doors-not-opened)).

## Bounds

6. **Every decompression is bounded twice.** *Decided before the part started ([choice
   3135](../../decisions/2026-12-08.md#brotli-and-zstd-every-level-in-sg)).* It is bounded by the bytes it gives
   (the limit every call already takes), and by the memory it holds: a zstd frame that asks for a window larger than
   8 MB is refused, as RFC 9659 bounds it for HTTP, and a Brotli stream larger than its 16 MB. The decoders at work
   at once are counted for [`observability.md`](observability.md), so that what they hold together is seen.

## Zip as a stream

7. **`ZipWriter` over an async writer,** so that an archive is written into an answer as its files are read, with
   sizes and checksums after each entry (data descriptors), never held whole; an entry is compressed or stored as
   its name says (a `.png` is stored). Zip64 when an archive passes 4 GB or 65,535 entries.

8. **Reading a zip needs its directory,** which is at its end, so it is read from a file or from bytes, never from a
   stream: an archive uploaded is written to a file of its own first, within the limits of the route, and read
   from there with the checks it has today.

## Not taken

- **Dictionaries shared between a server and a browser** (Compression Dictionary Transport): new, and a cache of
  dictionaries is a store of its own; waits for a program that asks.
- **Libraries of C** for the codecs: SG's own, as DEFLATE is, so that a bomb or a broken stream meets a bounds
  check and not a write out of bounds.
- **Other formats** (xz, bzip2, lz4, tar): packages.

## What the language gains

Nothing.

## What it costs, and how it is measured

- **Bytes a second and the size made,** each codec at every level, on JSON, pages and logs, against the libraries of
  C (zlib-ng, libdeflate, Google's Brotli, Meta's zstd), Go's klauspost/compress and Rust's ports; **the memory** of
  an encoder and a decoder of each.
- **An answer of 10 KB of JSON** sent compressed and plain from the server of part 5: answers a second, and the
  bytes.

## The slices

1. **Async sides** for DEFLATE, zlib, gzip and zip; a zip written as a stream. Those of DEFLATE, zlib and gzip are
   built, with the types that take bytes a piece at a time, for the client of HTTP, which opens a body, and its
   server, which compresses an answer ([choices 3487 to
   3494](../../decisions/2026-12-14.md#a-compressed-body-and-compression-a-piece-at-a-time)); zip's and the stream
   of a zip are not.
2. **The decoder of zstd,** with its bound; HTTP's choice of a coding.
3. **The decoder of Brotli.**
4. **The encoders** of zstd and of Brotli, at the levels a server uses (proposal 1).
5. **The highest levels** of both, the last slice.

Each slice is tested interpreted and compiled, under the sanitizers, against the files of the reference libraries
both ways; the decoders are fuzzed, with streams made to ask for more than their bounds; each is measured before and
after, the two taken in turns.
