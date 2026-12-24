# std: bytes

The modules of `std` that take bytes and make other bytes of them, whatever they mean, each alone, in SG, Go and Rust:
`compression` and its `zip` (choice 4316). The modules of text and data have [a page of their own](README.md), and how anything here is
measured is in [How it is measured](../../benchmarks/method.md).

## Why these

- **Nearly every answer of a web server leaves compressed**, and so do logs that are kept, packages, backups and pictures. The
  work is large and is done for every byte, so a library that is slow at it shows on the bill of the machine.
- **An archive is what people send**: a document of Word, a sheet of Excel and an e-book are zip archives, and so is what a form for files gets.
- **Each is the call people know**: that of Go's library, or of the crate nearly every program of Rust takes for it, written as its
  documentation shows it, with nothing tuned.
- They are in [`measure.py`](../measure.py), `std/compression` and `std/zip`, with their inputs.

**What had been seen before.** Seven of the ten cases were run on 21 November 2026, in SG and Rust; what they told is in
[the library](../../benchmarks/library.md). So their first inputs are not new to us. New are the operations marked so below and **all
of the second inputs**, which are not run while SG is mended (choice 4057).

## compression

`Gzip` and `Zlib` of `std.compression`; `compress/gzip` and `compress/zlib` in Go; `flate2` in Rust.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `compress` | A file compressed in gzip into another, 64 KB at a time, at level 6 | What `gzip` does when nothing is said, and what a server does with a file it will send often | 100 MB of a log | The 211 MB of Silesia: novels, a dictionary, programs, a database, medical pictures, XML and a catalogue of stars. A compressor may be good at lines that are alike and at nothing else |
| `fast` **new** | The same at level 1 | An answer compressed while somebody waits for it, a log on its way to the disk: there is no time for level 6 | The log | 100 MB of records in JSON, the answers of a service |
| `decompress` | A gzip file opened, 64 KB at a time | Done far more often than compressing: once by the one who sends, by everybody who gets it | The log | Silesia: long matches in one file, hardly any in another |
| `records` | Each line compressed in zlib and opened again, in memory | Values in a cache, messages in a queue: many small texts, where beginning anew costs more than the bytes do | 99,640 records of about 370 bytes | Answers of 16 KB, 44 records each: beginning anew hardly counts, and matches are looked for in what one call was given |
| `compress`, noise | Bytes that do not compress, compressed | A picture or a film put through gzip by a server that does not look: the most work for nothing | 100 MB of random bytes | 100 MB of zeros, the other end: one match after another, each as long as they come |

The log, the random bytes and the records come from [`inputs/`](../inputs), of the seed 1, but for the answers of 16 KB, of the seed 2. Silesia
is what compressors are held to one another by. Its files are their authors' own, so they are not kept here:
`measure.py` fetches them the first time they are needed, from a commit of [`zlib-ng/corpora`](https://github.com/zlib-ng/corpora) that
does not change, and holds each to its SHA-256. They are 210,806,959 bytes there and not 211,938,580, since the lines of `dickens` and `webster` end without a CR. What is opened was compressed by Python's `gzip`, which is none of the three.

**The builds.** Go has two: its own library, and `klauspost/compress`, which has the same calls and which people take for its speed. Rust has
`flate2` with the backend it comes with, `miniz_oxide`, and once more with `zlib-rs`, the port of zlib-ng to Rust that its page
names for speed, each also [tuned](../../benchmarks/method.md). All of them count.

**Whom it favours, and what to know.**

- **Each finds its own matches**, so what they write is not the same, and is opened by Python and held to the input before anything is timed.
  How many bytes each wrote stands under its table: a level is a promise of effort and not of a size, and one that is quicker and writes more has not won.
- **SG writes the bytes zlib writes**, at every level (choice 1485), which others do not promise. `zlib-rs` at level 6 looks for its matches by zlib-ng's way, which is
  quicker and leaves the file a little larger.
- **Go's own library compresses by the way of `klauspost/compress`** since Go 1.27, so in `compress` and `fast` its two builds do nearly the same. They open by
  code of their own.
- **`records` favours Go and Rust**, which keep a compressor and what it writes into from one line to the next, by the calls they have for it (`Reset`, `reset`).
  SG has none: `Zlib.compress` and `Zlib.decompress` make what they need and give a new list each time.
- **All three write 64 KB at a time.** SG's writer gathers as much by itself, and Rust and Go are given a buffer before the file.

**Left out:** level 9, which is the way of level 6 with a longer search; Brotli and Zstandard, which SG's and Go's libraries do not
have; and gzip on every core at once (`pgzip`), which is for a program that has them to spare.

## zip

`ZipReader` and `ZipWriter` of `std.compression.zip`; `archive/zip` in Go; the crate `zip` in Rust.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `write` | A file cut into parts, each an entry deflated at level 6 | A service that gives many files at once; an export | 100 MB of a log in 10,001 entries of 10,000 bytes | 100 MB of an access log in 4 entries, as logs that were turned over are: what an entry costs is gone, the bytes are left |
| `read` | Every entry opened into memory, its CRC-32 checked | An import, a package unpacked | The same 10,001 entries | 1,000 entries of 100 bytes to 1 MB, half of them stored: texts are deflated, and pictures, which are compressed already, are kept as they are |
| `list` | The name and the size of each entry | What is inside, before anything is opened | 100,000 names of 23 bytes in 100 folders | 100,000 names of 112 bytes, deep in folders and past ASCII, as people name them |
| `open` **new** | An archive in memory opened, one entry looked up by its name and read | What a service does with a document it was sent: the text of a `.docx`, the sheet of an `.xlsx` | A document of 20 entries, its text 40 KB | A package of 2,000 files, one of 1 KB read: nearly all of the work is the list of what is inside |
| `copy` **new** | One large entry written into a file, a piece at a time | A film or a dump taken out of an archive. **The memory is worth a look**: it should be that of a piece, and not of the entry | 100 MB of a log, deflated | 100 MB that do not compress, stored: the CRC-32 and the copying are left |

The archives that are read are made by Python's `zipfile`, which is none of the three, the document and the package of words drawn from a seed. What `write` writes is opened by
Python and each entry held to its part of the input, and what `copy` writes must be the entry Python reads. `open` is done as often as takes SG about 0.4 s on
the day it was written; the work is the same for all three, and is never changed for a result.

**The builds.** Go has two, as above: `klauspost/compress` has an `archive/zip` of its own, with the same calls. Rust has the crate with the features
it comes with, which deflate with `zlib-rs`, also [tuned](../../benchmarks/method.md).

**Whom it favours, and what to know.**

- **SG holds every name against the others when it opens an archive** (choice 1503), and refuses one that leads out of the folder or stands there twice. Go and Rust open such an
  archive. A name that is there twice is how a harmless file is shown to the one who checks and another given to the one who opens it. It costs SG time in `list` and in the second
  input of `open`, on purpose.
- **Rust makes a table of the names** when it opens an archive, and looks one up there. SG and Go have a list, and the programs look through it.
- **`open` favours Go and Rust a little**: they read the archive where it lies, and SG's reader is given a copy of its own.
- **`write` in Go keeps its compressors** and begins them again, as its library does by itself for level 5, the one it takes when nothing is said. Level 6 has to be
  asked for, and is what the other two take.

**Left out:** encrypted archives, which SG and Go do not open; archives past 4 GB, which are the same work with longer fields; and other methods than Deflate.

## Running

```sh
python3 trials/measure.py std/compression std/zip            # checked, then measured
python3 trials/measure.py std/compression std/zip --closing  # the second inputs
python3 trials/measure.py std/compression std/zip --check    # only that every build says the same
```

## Changed since

- **`compression records`** made a new compressor for each line in Rust until 24 December 2026, and keeps one since then, as people write it who have many; SG's program is as it was.
- **`zip write`** is told the size of its parts since 24 December 2026, and the first input has the 10,000 bytes it always had.
