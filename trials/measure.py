#!/usr/bin/env python3
"""Builds each trial in SG, Go and Rust, checks that they give the same
output, and measures them (choices 1418, 1525-1532, 1540-1542, 4042). The modules of `std` are measured the same way, each in
`trials/std/<module>` (choices 1553, 1629-1637). Run from the repository's root:

    python3 trials/measure.py               every trial: checked, then measured
    python3 trials/measure.py grep          only this one
    python3 trials/measure.py core          the operations of lists, maps, texts, sorting and shared values
    python3 trials/measure.py public/nbody  a program of a public benchmark; `public` alone runs all of them
    python3 trials/measure.py --linux public/http-server   the one of them that is measured on Linux alone
    python3 trials/measure.py std/json      only the module of `std`
    python3 trials/measure.py std/compression std/zip
    python3 trials/measure.py std/hash std/checksum
    python3 trials/measure.py std/encoding std/unicode
    python3 trials/measure.py std/time std/random std/log
    python3 trials/measure.py std/net std/http_client
    python3 trials/measure.py std/streams
    python3 trials/measure.py std/command_line std/environment std/path
    python3 trials/measure.py std/uuid std/url std/decimal std/regex
    python3 trials/measure.py std/crypto std/tls
    python3 trials/measure.py std/json_typed std/date
    python3 trials/measure.py std/files std/process
    python3 trials/measure.py std/import std/requests
    python3 trials/measure.py std/backup std/upload
    python3 trials/measure.py std/mirror std/runner
    python3 trials/measure.py std/sql std/postgres std/pool std/load std/report
    python3 trials/measure.py --check       only checked, nothing measured (what Linux runs)
    python3 trials/measure.py --check --short   the short cases of the check alone, without the inputs that are measured
    python3 trials/measure.py --closing     the second input of each case that has one, when a module is closed
    python3 trials/measure.py --linux tasks on Linux, in the image `sg-server` (podman)
    python3 trials/measure.py --runs 1      one round instead of ten
    python3 trials/measure.py --tables FILE the tables again from the numbers of a run, nothing measured
    python3 trials/measure.py --self-test   the arithmetic of the tables held to numbers worked out by hand
    SG_COMPILER=path python3 trials/measure.py grep   the same with another build of sg, for a before and after
    python3 trials/measure.py --only sg     only the builds of SG, checked against each other, for a before and after

For each case the standard output and the exit code of the three must be the same, byte for byte;
the standard error is not compared, since each language words its errors its own way. Where the
programs write what they may each write their own way (compressed data, an archive), the case
names a check that opens what each wrote into `{out}` with Python's `gzip` or `zipfile` and
holds it to the input, and the size each wrote is shown under the table (1634, 1642, 1643). What
must come out the same everywhere but is too large for the standard output (Base64, normal forms
of Unicode) is written into `{out}` too and held to what Python's `base64` and `unicodedata` make
of the input (1660, 1662). What a log writes on the standard error is held to the form of its library, each line a
time to the millisecond or finer, the level and the message, or the fields of a line of JSON, and what the lines say, in order of
their text, must be the same everywhere (1670, 4319). Every program runs with `TZ=Europe/Istanbul`, or the time zone its case names (4308), and
without `SG_LOG` or `RUST_LOG` (1668, 1670). The addresses `std/net` writes into `{out}` are held to what Python's
`ipaddress` writes of each line of the input, `invalid` where it is none (1681, 4400). `kv` runs in a folder made anew before each run, empty or
with a log Python wrote (`{kvdir}`), and the log it leaves is held to be the same, byte for byte, in every
build (1845); `backup` is given a folder that is not there yet, and what it writes into it is opened by Python and held to
the input, with its manifest and its log (4320); what `std/files` writes, names, modes and bytes, is held to be the same in every build, in a
folder of the system's own for what need not stay, where its inputs lie too (4321); there also lies what `std/mirror` keeps the same as
another folder, from run to run as such a program finds it, held by Python to that folder and to a manifest of its own, and what `std/runner` has
its jobs write (4325); a file of SQLite `std/sql` wrote is opened by Python and held, table by table and row by row, to one Python made, one it changes is a
copy made anew before each run, and a case marked `within N MB` is one whose memory may not grow with what is read (4503);
`std/postgres` asks a server of `trials/postgres.py`, which runs beside the programs and whose time of the processor is shown apart, and what a database holds
that a program changed is summed up by the server and held to be the same in every build (4505); `std/pool` asks that server too, which tells how many
connections each run opened, and in a case marked `burst` the program writes when each task asked for a connection and when it had its answer, from which
come how many had one, how long they waited and how many that asked later went before them (4507); what `std/load` leaves in the database is held to
what Python makes of the same file, and what `std/report` writes into `{out}` to what the server makes of the same sales (4510); a case marked `once` is measured once after its warming run, being the disk's time (1849). `hashsum`
runs in the folder of its inputs, each `{hs:NAME}` being every file of the folder `NAME` there, given by its
name in that folder so that 20,000 of them stay within the length of a command line; the system's
`sha256sum` is measured beside it for reference, and left out of a case marked `pool`, which gives `-j`
(1857), as Go is of one marked `no Go`, where its library has no call for what is asked (4305). A help each library words its own way is held
only to its exit code (1798). `std/environment` reads `SG_TRIAL_TEXT` and `SG_TRIAL_BYTES` (not
UTF-8, which each language answers its own way), which every program is given, and `SG_TRIAL_MISSING`,
which none is (1799); a case marked `crowded` has a thousand variables more, one of them of 4 KB (4322). The work of
`std/command_line` is over in microseconds, so a case marked `1000 starts` starts its program so many times, one after
another, and shows the time of all of them and the mean of their memory; one marked `refused` must end with the code of a wrong
use (4322), and one marked `exit 1` with 1, as a program does whose work in part failed (4325). A trial written in SG
alone, as every trial is from slice 180 on, has no `go/` and no `rust/`: it is measured against the C program
it mirrors, its reference, held to its output as the builds are (`lox` against clox, and both with the place in
the code in a local variable: `SG --ip-local` is SG run with a flag of its own, choice 1894).
Measured:
the time on the clock, the time of the processor (in the program and in the system for it, on every core
together) and the most memory held (the peak resident set, all three from `wait4`), the size of the program
once stripped, and its lines that are neither blank nor only a comment. A round runs each build once, in an order drawn anew for each
round from a seed the run prints; one round warms up, ten count, and the median is shown with the lowest and
the highest beside it (choices 4045, 4053). Every run's numbers, the machine, the tools and how each program
was built go into `trials/target/results/`, and the tables are made from that file alone. A trial that needs
another program to talk to is given those of `trials/peers.py`, which run beside it and are not measured, and the connections each build
opened there are counted and may be no more than twice what the case says is enough, `connections N`; in a case marked `rate` the program writes how long
each of its calls took into `{out}`, and the middle one, the 99th of a hundred and the 999th of a thousand have a table (4402); `{rate/40}` there is 40% of
what the slowest build did in the check of the case marked `capacity` (4507). The last table
holds SG to the best build of Go or Rust in each case, in time, processor and memory: more than 5% behind is
behind (choice 4055). SG is built with `sg build --release`, and once more with its arithmetic checked:
the C of `sg emit-c` compiled with `-O3` as `--release` compiles it (`sg build` alone compiles with
`-O0`, for a debugger); Rust with `cargo build --release`; Go with `go build`. A trial is built in
the languages it has a folder for, `go/` and `rust/`; a program in Zig that some still have is of the dated tables and is
not built (choice 4301). A trial may build Rust once more with a
feature people turn on (`flate2` with `zlib-rs`, 1632). `std/sql` is linked with one library of SQLite in all three languages, built here from the source
the lock file of its Rust program names (4503). When measured, each build of Rust is built once more tuned,
with fat LTO and one codegen unit, which people turn on for speed (choice 4054); SG has no such build. Everything built and every input goes to
`trials/target`. The measurements follow the rules of fairness in `benchmarks/method.md` (1554): every case
is reported, also those SG loses. A run that has not ended after `HUNG_SECONDS` stops the measuring:
what its threads were doing (`sample` on macOS) and the files it held open (`lsof`) are written to
`trials/target/hung-PID.txt` before it is killed (1683). A measured run that exits with a code other
than 0 stops it too, so that a program that gave up early is never counted fast (1685).
"""

import argparse
import bisect
import concurrent.futures
import contextlib
import csv
import datetime
import decimal
import functools
import hashlib
import json
import math
import os
import platform
import random
import re
import resource
import shutil
import statistics
import subprocess
import sys
import tempfile
import threading
import time
import uuid
from pathlib import Path

import peers
import postgres

ROOT = Path(__file__).resolve().parent.parent
TRIALS = ROOT / "trials"
OUT = TRIALS / "target"
# The compiler: the repository's own, or another one `SG_COMPILER` names, to measure one compiler against
# another on the same programs and inputs (choice 2298).
SG = Path(os.environ["SG_COMPILER"]) if os.environ.get("SG_COMPILER") else ROOT / "interpreter" / "target" / "release" / "sg"
MACOS = sys.platform == "darwin"
# Far longer than any case takes; a run still going then waits for something that never comes.
HUNG_SECONDS = 300
# How far behind the best build of Go or Rust SG may be, in time, processor or memory, and still hold the
# line (choice 4055): what two runs of one program differ by on a quiet machine, and a little more.
LINE = 1.05

# The text of `inputs/text.sg`: megabytes and seed.
TEXT_MB = 100
TEXT_SEED = 1


def text_input():
    return OUT / f"text-{TEXT_MB}.log"


def small_input():
    return OUT / "text-2.log"


# The inputs made by `inputs/json.sg`: placeholder -> (kind, megabytes, file name), and the seed where it is not
# `JSON_SEED`: those of the second inputs are of another (choice 4302). Made the first time a case names them.
JSON_INPUTS = {
    "records": ("records", 100, "records-100.json"),
    "lines": ("lines", 100, "lines-100.ndjson"),
    "numbers": ("numbers", 100, "numbers-100.json"),
    "small-records": ("records", 2, "records-2.json"),
    "small-lines": ("lines", 2, "lines-2.ndjson"),
    "small-numbers": ("numbers", 2, "numbers-2.json"),
    "records-10": ("records", 10, "records-10.json"),
    "records-1g": ("records", 1000, "records-1000.json"),
    **{f"{kind}": (kind, 100, f"{kind}-100.json", 2) for kind in ("texts", "measures", "tiny", "shuffled", "shuffled-lines", "late", "large")},
    **{f"small-{kind}": (kind, 2, f"{kind}-2.json", 2) for kind in ("texts", "measures", "tiny", "shuffled", "shuffled-lines", "late", "large")},
    "texts-10": ("texts", 10, "texts-10.json", 2),
    # The second input of `std/compression`: an answer of 16 KB a line (choice 4316).
    "pages": ("pages", 100, "pages-100.ndjson", 2),
    "small-pages": ("pages", 2, "pages-2.ndjson", 2),
    # The second input of `std/hash`: what a service sends to another, 4 KB a line (choice 4317).
    "bodies": ("bodies", 100, "bodies-100.ndjson", 2),
    "small-bodies": ("bodies", 2, "bodies-2.ndjson", 2),
}
JSON_SEED = 1


# The other inputs, each made the first time a case names it: placeholder -> file name. The
# compressed ones are made by Python's `gzip` and `zipfile` (zlib at level 6), which none of the
# programs measured is.
OTHER_INPUTS = {
    "random": "random-100.bin",
    "text-gz": "text-100.log.gz",
    "small-gz": "text-2.log.gz",
    "records-lines": "lines-37.ndjson",
    "parts": "parts-100.zip",
    "small-parts": "parts-2.zip",
    "many": "many-100000.zip",
    "small-many": "many-1000.zip",
    "small-random": "random-2.bin",
    # The second inputs of `std/compression` and `std/zip`, and those of their newer cases (choice 4316).
    "silesia": "silesia.bin",
    "silesia-gz": "silesia.bin.gz",
    "zeros": "zeros-100.bin",
    "small-zeros": "zeros-2.bin",
    "mixed": "mixed-1000.zip",
    "small-mixed": "mixed-60.zip",
    "deep": "deep-100000.zip",
    "small-deep": "deep-1000.zip",
    "document": "document.zip",
    "package": "package.zip",
    "workbook": "workbook.zip",
    "small-workbook": "workbook-small.zip",
    "one-log": "one-log-100.zip",
    "small-one-log": "one-log-2.zip",
    "one-film": "one-film-100.zip",
    "small-one-film": "one-film-2.zip",
    # The second inputs of `std/checksum` (choice 4317).
    "ones": "ones-100.bin",
    "small-ones": "ones-2.bin",
    "cache-keys": "cache-keys-10000000.txt",
    "small-cache-keys": "cache-keys-1000.txt",
    "random-b64": "random-100.b64",
    "small-random-b64": "random-2.b64",
    # The second inputs of `std/encoding`, of another seed, and each 1,024 bytes in a Base64 of their own (choice 4306).
    "bytes": "bytes-100.bin",
    "small-bytes": "bytes-2.bin",
    "bytes-lines": "bytes-100-lines.b64",
    "small-bytes-lines": "bytes-2-lines.b64",
    "bad-lines": "bytes-bad-lines.b64",
    "unicode": "unicode-100.txt",
    "small-unicode": "unicode-2.txt",
    "unicode-nfd": "unicode-100-nfd.txt",
    "small-unicode-nfd": "unicode-2-nfd.txt",
    # The second inputs of `std/unicode` and `std/regex`, of another seed and of a shape of their own (choice 4304).
    "marks": "unicode-marks-100.txt",
    "small-marks": "unicode-marks-2.txt",
    "marks-nfd": "unicode-marks-100-nfd.txt",
    "small-marks-nfd": "unicode-marks-2-nfd.txt",
    "cases": "unicode-cases-100.txt",
    "small-cases": "unicode-cases-2.txt",
    "short-lines": "short-lines-50.txt",
    "small-short-lines": "short-lines-1.txt",
    "short": "unicode-short-100.txt",
    "small-short": "unicode-short-2.txt",
    "access": "access-100.log",
    "small-access": "access-2.log",
    "time": "time-100.txt",
    "small-time": "time-2.txt",
    # The second inputs of `std/time` and `std/decimal`, of another seed and of a shape of their own (choice 4307).
    "log-time": "time-log-100.txt",
    "small-log-time": "time-log-2.txt",
    "bad-time": "time-bad.txt",
    "long-amounts": "amounts-long-5000000.txt",
    "small-long-amounts": "amounts-long-1000.txt",
    "urls": "urls-1000000.txt",
    "small-urls": "urls-1000.txt",
    # The second input of `std/url`, of another seed and of a shape of its own (choice 4306).
    "long-urls": "urls-long-100000.txt",
    "small-long-urls": "urls-long-1000.txt",
    "bad-url": "url-bad.txt",
    "amounts": "amounts-10000000.txt",
    "small-amounts": "amounts-1000.txt",
    "bad-amount": "amount-bad.txt",
    # The two of `std/import`, the second of another seed and of a shape of its own (choice 4310).
    "orders": "orders-1000.ndjson",
    "small-orders": "orders-2.ndjson",
    "rough-orders": "orders-rough-1000.ndjson",
    "small-rough-orders": "orders-rough-2.ndjson",
    # The two of `std/load`, the second of another seed and of a shape of its own (choice 4510).
    "sales": "sales-250.csv",
    "small-sales": "sales-2.csv",
    "rough-sales": "sales-rough-250.csv",
    "small-rough-sales": "sales-rough-2.csv",
    # What `std/backup` and `std/upload` get (choice 4320): the second input of the first, and folders.
    "noise": "bytes-1000.bin",
    "damaged-backup": "backup-damaged",
    "uploads": "uploads",
    "rough-uploads": "uploads-rough",
    "small-rough-uploads": "uploads-rough-small",
    "addresses": "addresses-10000000.txt",
    "small-addresses": "addresses-1000.txt",
    # The second inputs of `std/net`, of another seed and of shapes of their own (choice 4400).
    "rough-addresses": "addresses-rough-10000000.txt",
    "small-rough-addresses": "addresses-rough-1000.txt",
    "tiny": "unicode-tiny-100.txt",
    "small-tiny": "unicode-tiny-2.txt",
    # What the second download of `std/http_client` opens: a log of 200 MB (choice 4402).
    "long-text-gz": "text-200.log.gz",
    # The hostile inputs of `jq` (1808), made here by Python.
    "jq-string": "jq-string-100.json",
    "jq-object": "jq-object-10000000.json",
    "jq-deep": "jq-deep-10000.json",
    "jq-deeper": "jq-deep-10001.json",
    "jq-deep-objects": "jq-deep-objects-5000.json",
    "jq-bad-utf8": "jq-bad-utf8.json",
    "jq-surrogate": "jq-surrogate.json",
    "jq-nul": "jq-nul.json",
    "jq-bom": "jq-bom.json",
    "jq-crlf": "jq-crlf.ndjson",
    "jq-numbers": "jq-numbers.json",
    "jq-cut": "records-1000-cut.json",
    "jq-midstream": "jq-midstream.ndjson",
    "jq-quirks": "jq-quirks.txt",
}
UNICODE_SEED = 1
SECOND_SEED = 2
TIME_SEED = 1
ADDRESS_SEED = 1
# What `std/crypto` signs and checks with and `std/tls` serves with, made once by `openssl` (choices 4046, 4333).
KEYS_DIR = OUT / "keys"
URL_SEED = 1
DECIMAL_SEED = 1
ORDER_SEED = 1
DOS_TIME = (2026, 11, 20, 13, 45, 30)
# Silesia, the files compressors are held to one another by: texts, programs, pictures, tables and a database. They are their
# authors' own and not kept here, so they are fetched the first time a case names them, from a commit that does not
# change, and each is held to its SHA-256 (choice 4316).
SILESIA = "https://raw.githubusercontent.com/zlib-ng/corpora/fd01e05b0e8d1736e7178427297f3790402d4bf4/silesia/"
SILESIA_FILES = {
    "dickens": "ed4ba0a1380a45ea8ecf3ac472eec9968a92946e0a413b9a82b13fca794d9496",
    "mozilla": "657fc3764b0c75ac9de9623125705831ebbfbe08fed248df73bc2dc66e2a963b",
    "mr": "68637ed52e3e4860174ed2dc0840ac77d5f1a60abbcb13770d5754e3774d53e6",
    "nci": "fc63a31770947b8c2062d3b19ca94c00485a232bb91b502021948fee983e1635",
    "ooffice": "e7ee013880d34dd5208283d0d3d91b07f442e067454276095ded14f322a656eb",
    "osdb": "60f027179302ca3ad87c58ac90b6be72ec23588aaa7a3b7fe8ecc0f11def3fa3",
    "reymont": "0eac0114a3dfe6e2ee1f345a0f79d653cb26c3bc9f0ed79238af4933422b7578",
    "samba": "93ba07bc44d8267789c1d911992f40b089ffa2140b4a160fac11ccae9a40e7b2",
    "sao": "c2d0ea2cc59d4c21b7fe43a71499342a00cbe530a1d5548770e91ecd6214adcc",
    "webster": "9f8366f4895f9d11c53717e91b9c1e8f4e71d7c8442e76e5b98d2ac7728942de",
    "x-ray": "7de9fce1405dc44ae5e6813ed21cd5751e761bd4265655a005d39b9685d1c9ad",
    "xml": "0e82e54e695c1938e4193448022543845b33020c8be6bf3bf3ead2224903e08c",
}
# The files `core` reads: placeholder -> (the maker in `inputs/`, its arguments, file name). Those of seed 1
# are measured, those of 2 and 3 are the second inputs (choice 4062), of another shape too. `dna-N` is what the
# program `fasta` writes for N, which is the input the public benchmark gives `knucleotide`.
CORE_INPUTS = {
    "core-log": ("text", ["1000", "1"], "text-1000.log"),
    "core-csv": ("core", ["csv", "6000000", "1"], "core-csv.csv"),
    "core-paths": ("core", ["log", "1000", "2"], "core-paths.log"),
    "core-visits": ("core", ["visits", "1000", "3"], "core-visits.log"),
    "core-notes": ("core", ["notes", "250000", "2"], "core-notes.csv"),
    "small-core-csv": ("core", ["csv", "10000", "1"], "core-csv-small.csv"),
    "small-core-paths": ("core", ["log", "2", "2"], "core-paths-small.log"),
    "small-core-visits": ("core", ["visits", "2", "3"], "core-visits-small.log"),
    "small-core-notes": ("core", ["notes", "1000", "2"], "core-notes-small.csv"),
    "dna-25000": ("fasta", ["25000"], "dna-25000.txt"),
    "dna-250000": ("fasta", ["250000"], "dna-250000.txt"),
    "dna-2500000": ("fasta", ["2500000"], "dna-2500000.txt"),
    # Rows with fields missing and too many, cents that are no number, an empty line, and a last line without its end.
    "core-bad-csv": (None, b'1,a,b,5,c\n2,a,b\n3,a,b,5,c,d\n4,a,b,five,c\n5,a,b,,c\n\n6,"a ""b"", c","d\ne",7,\n7,a,b,'
                     b'99999999999999999999,c\n8,"",b,10,"<&>\'"', "core-bad.csv"),
}


# The inputs of `kv` (choices 1844-1849), made here by Python from a seed: placeholder -> file name. A
# key is 16 bytes and a value 100, as the cases say; a log is written by Python's `zlib.crc32` and
# `struct`, which none of the programs measured is.
KV_INPUTS = {
    "kv-sets": "kv-sets-1000000.txt",
    "kv-sets-10k": "kv-sets-10000.txt",
    "kv-mixed": "kv-mixed-1000000.txt",
    "kv-big": "kv-big-100.txt",
    "kv-gets": "kv-gets-1000.txt",
    "kv-compact": "kv-compact.txt",
    "kv-commands": "kv-commands.txt",
    "kv-log-1g": "kv-log-1000.bin",
    "kv-log-10m": "kv-log-10000000.bin",
    "kv-log-uneven": "kv-log-uneven.bin",
    "kv-gets-uneven": "kv-gets-uneven.txt",
    "kv-log-small": "kv-log-small.bin",
    "kv-log-cut": "kv-log-cut.bin",
    "kv-log-flipped": "kv-log-flipped.bin",
    "kv-log-zeros": "kv-log-zeros.bin",
    "kv-log-empty": "kv-log-empty.bin",
    "kv-small-gets": "kv-small-gets.txt",
}
KV_SEED = 1

# The inputs of `hashsum` (choice 1857), files of random bytes Python makes from a seed, each folder
# in `trials/target/hashsum-inputs`: name -> (count, smallest size, largest size); sizes between the
# two are drawn evenly on a scale of logarithms.
HASHSUM_FOLDERS = {
    "s": (20_000, 4096, 4096),
    "l": (16, 64 << 20, 64 << 20),
    "o": (1, 1 << 30, 1 << 30),
    "m": (2_000, 1024, 16 << 20),
    "c": (300, 0, 1 << 20),
}
HASHSUM_DIR = OUT / "hashsum-inputs"


def hashsum_inputs():
    """Makes the folders of `hashsum` that are not there yet, and the folder of names at their edges
    (`e`): a name with a line's end, a `\\`, a CR and a space, an empty file and a folder."""
    import random
    for name, (count, low, high) in HASHSUM_FOLDERS.items():
        folder = HASHSUM_DIR / name
        if folder.exists():
            continue
        partial = HASHSUM_DIR / (name + ".part")
        if partial.exists():
            shutil.rmtree(partial)
        partial.mkdir(parents=True)
        rng = random.Random(f"hashsum-{name}")
        width = len(str(count - 1))
        for n in range(count):
            size = low if low == high else int(round(math.exp(rng.uniform(math.log(max(low, 1)), math.log(high)))))
            if low == 0 and n % 50 == 0:
                size = 0
            with open(partial / f"{n:0{width}d}", "wb") as f:
                left = size
                while left > 0:
                    f.write(rng.randbytes(min(left, 1 << 24)))
                    left -= min(left, 1 << 24)
        partial.rename(folder)
    edges = HASHSUM_DIR / "e"
    if not edges.exists():
        partial = HASHSUM_DIR / "e.part"
        if partial.exists():
            shutil.rmtree(partial)
        partial.mkdir(parents=True)
        for name, data in (("plain", b"plain"), ("a line\nends", b"x"), ("back\\slash", b"y"),
                           ("c\rr", b"z"), ("all\\three\n\r", b"w"), ("with space", b"v" * 70000),
                           ("empty", b"")):
            (partial / name).write_bytes(data)
        (partial / "folder").mkdir()
        partial.rename(edges)
    (HASHSUM_DIR / "input.txt").write_bytes(b"what the input holds\n" * 5000)
    return HASHSUM_DIR


# The folders of `std/files` (choice 4321), each made from the seed of its name the first time it is needed: (how many files, the least and
# the most bytes of one). They lie in the system's folder for what need not stay, and not in `trials/target`: what looks at every
# new file of a home, the search of the system or an editor, would be at work beside what is measured.
FILES_DIR = Path(tempfile.gettempdir()) / "sg-trials-files"
FILES_FOLDERS = {
    "files": (50_000, 1_000, 16_000),
    "small-files": (300, 0, 16_000),
    "gone-files": (25_000, 0, 0),
    "small-gone-files": (150, 0, 100),
    "deep-files": (5_000, 1_000, 16_000),
    "small-deep-files": (100, 0, 16_000),
    "large-files": (4, 50_000_000, 50_000_000),
    "small-large-files": (2, 1_000_000, 1_000_000),
    "tens": (20, 10_000_000, 10_000_000),
    "megabytes": (200, 1_000_000, 1_000_000),
    "wide": (100_000, 0, 0),
    "small-wide": (1_000, 0, 0),
    "twenties": (100_000, 0, 0),
    "small-twenties": (1_000, 0, 0),
    "project": (100_000, 0, 200),
    "small-project": (1_000, 0, 200),
    "narrow": (8_000, 0, 200),
    "small-narrow": (100, 0, 200),
}
# The folders of `std/mirror` (choice 4325), which lie there too: how many files, the least and the most bytes of one, and of how many files one
# holds something else in `new` than in `old`, and of how many one is in `old` alone and one in `new` alone (0 for none). Those with no numbers
# are written out in `mirror_input`.
MIRROR_FOLDERS = {
    "site": (50_000, 200, 8_000, 25, 100),
    "small-site": (500, 0, 8_000, 25, 100),
    "films": (40, 12_500_000, 12_500_000, 40, 0),
    "small-films": (4, 1_000_000, 1_000_000, 4, 0),
    "turned": None,
    "no-manifest": None,
    "leads-out": None,
}
# The folders of `std/runner` (choice 4325): `jobs.txt`, with how many jobs. The others are written out in `JOBS`.
JOBS_FOLDERS = {"build": 2_000, "small-build": 100, "suite": 400, "small-suite": 40}
JOBS = {
    "rough-jobs": """# Jobs that end in every way there is, and what needs them.
last: first ; echo at the end
bad: first ; cat first.log missing.txt

after-bad: first bad ; echo never
after-both: after-bad ; echo never
first:;printenv RUNNER_JOB
absent: first ; sg-no-such-program now
late: first ; sleep 60
killed: ; sh -c kill${IFS}-9${IFS}$$
silent: ; false
zeros: ; sh -c head${IFS}-c${IFS}20000${IFS}/dev/zero;exit${IFS}3
latin: ; sh -c printf${IFS}'caf\\351';exit${IFS}4
""",
    "round-jobs": "first: ; true\none: first two ; true\ntwo: one ; true\n",
    "unmet-jobs": "one: two ; true\n",
    "twice-jobs": "one: ; true\none: ; true\n",
    "no-jobs": "one: ; true\nnot a job\n",
}
# Words of three writings, two of them past ASCII.
MANY_WORDS = "şehir çağrı ığdır größe naïve 日本 東京都 注文番号 заказ доставка сегодня the order was sent".split()


def files_paths(name, count, rng):
    """The path of each file of a folder of `std/files`, below its `files`."""
    kind = name.removeprefix("small-")
    if kind == "deep-files":
        return [f"assets/2026/12/shop/pictures/{n % 7}/thumbs/{n % 50}/{n}.txt" for n in range(count)]
    if kind == "wide":
        return [f"0/order-{n:06d}.json" for n in rng.sample(range(count), count)]
    if kind == "twenties":
        # Two of the twenty names of a folder are folders themselves.
        return [f"{n // 20}/item-{n % 20}.txt" if n % 10 else f"{n // 20}/more-{n % 20}/item.txt" for n in range(count)]
    if kind == "project":
        # A folder for each ten files, put into one made before it, no more than nine deep.
        folders = [""]
        while len(folders) <= count // 10:
            above = rng.choice(folders)
            if above.count("/") < 9:
                folders.append(f"{above}module-{len(folders)}/")
        return [f"{rng.choice(folders)}part-{n}.js" for n in range(count)]
    if kind == "narrow":
        # Ten deep, two files in each, their names as people write them.
        return ["/".join(f"{level} Toplantı notları ve kararlar {n // 20 if level == 0 else level * 7}, 日本" for level in range(n % 20 // 2 + 1))
                + f"/bütçe görüşmesi {n % 2}.txt" for n in range(count)]
    return [f"{n // 100}/{n}.txt" for n in range(count)]


def files_input(name):
    """The folder `name` of `std/files`: its files in `files`, and their paths, one a line, in `files.txt`. One of `gone-files` names as
    many files that are not there."""
    folder = FILES_DIR / name
    if folder.exists():
        return folder
    count, least, most = FILES_FOLDERS[name]
    partial = FILES_DIR / f"{name}.part"
    shutil.rmtree(partial, ignore_errors=True)
    partial.mkdir(parents=True)
    rng = random.Random(name)
    text = some_text(rng, 1 << 20, "", "\n")
    made = set()
    paths = files_paths(name, count, rng)
    for path in paths:
        file = partial / "files" / path
        if file.parent not in made:
            file.parent.mkdir(parents=True, exist_ok=True)
            made.add(file.parent)
        if name.endswith("large-files"):
            file.write_bytes(many_words(rng, most, (4, 30)))
            continue
        size = rng.randint(least, most)
        start = rng.randrange(len(text) - 16_000)
        file.write_bytes((text[start:start + min(size, 16_000)] * (size // 16_000 + 1))[:size])
    if name.endswith("gone-files"):
        paths = [listed for path in paths for listed in (path, path + ".gone")]
    (partial / "files.txt").write_text("".join(f"{path}\n" for path in paths), encoding="utf-8")
    partial.rename(folder)
    return folder


def system_input(name):
    """A folder the trials of the system read, made the first time it is needed."""
    return mirror_input(name) if name in MIRROR_FOLDERS else files_input(name) if name in FILES_FOLDERS else jobs_input(name)


# Where the databases of `std/sql` lie, each made by Python's own SQLite the first time it is needed.
DATABASES = OUT / "sql"
# The tables and the first sizes are those of go-sqlite-bench, commit 81205009; `entries` and `files` are ours (choice 4503).
USERS_TABLE = ("create table users (id integer primary key not null, created integer not null, email text not null, active integer not null)",
               "create index users_created on users(created)")
POSTS_TABLES = (*USERS_TABLE,
                "create table articles (id integer primary key not null, created integer not null, userId integer not null references users(id), text text not null)",
                "create index articles_created on articles(created)", "create index articles_userId on articles(userId)",
                "create table comments (id integer primary key not null, created integer not null, articleId integer not null references articles(id), text text not null)",
                "create index comments_created on comments(created)", "create index comments_articleId on comments(articleId)")
ENTRIES_TABLE = ("create table entries (id integer primary key not null, account integer not null, name text not null, note text, price real, rate real, "
                 "paid boolean, photo blob, created datetime, shipped datetime, day date, token text)",)
# Where the moments of the rows begin, in milliseconds: 2023-10-01T10:00:00Z and 2025-08-17T00:00:00Z.
USERS_START, POSTS_START, ENTRIES_START = 1696154400000, 1755388800000, 1700000000000
POSTS_TEXTS = {"plain": "text text text text text text text text text text text text",
               "other": "Dün akşam yağmur vardı, 東京は晴れ, а в Москве снег 🙂 çok şükür"}


def user_rows(count):
    return ((i + 1, USERS_START + i * 60000, f"user{i + 1:08d}@example.com", 1) for i in range(count))


def entry_row(number):
    """The row `number` of `entries`, counted from 1, as the programs of `std/sql` make it: a number that looks drawn says what it holds, and its
    bits which columns are null. A moment is written as SQLite's own functions write one, which is none of the three languages' own way."""
    import uuid
    drawn = (number - 1) * 2654435761 % 4294967296
    epoch = datetime.datetime(1970, 1, 1)
    token = bytearray((drawn >> 8 * (k % 4) ^ k * 17) & 0xFF for k in range(16))
    token[6] = token[6] & 0x0F | 0x40
    token[8] = token[8] & 0x3F | 0x80

    def moment(milliseconds):
        return (epoch + datetime.timedelta(milliseconds=milliseconds)).isoformat(" ", "milliseconds")

    values = [f"Çağrı {number}: ödeme bekliyor, 注文 {drawn % 1000}", drawn % 1000000 / 100, drawn % 997 / 997, int(drawn % 3 == 0),
              bytes((drawn + k * 31) & 0xFF for k in range(64)), moment(ENTRIES_START + drawn), moment(ENTRIES_START + drawn + drawn % 30 * 86400000),
              (epoch + datetime.timedelta(days=19000 + drawn % 3000)).date().isoformat(), str(uuid.UUID(bytes=bytes(token)))]
    return (number, drawn * 1000 + 7, f"Customer {number}", *(None if drawn >> column & 1 else value for column, value in enumerate(values, 4)))


def post_rows(users, articles, comments, text):
    """Users with their articles and comments, in the order they are put in, each made a second after the one before it: (table, row)."""
    made = article = comment = 0
    for user in range(1, users + 1):
        yield "users", (user, POSTS_START + made * 1000, f"user{user:08d}@example.com", 1)
        made += 1
        for _ in range(articles):
            article += 1
            yield "articles", (article, POSTS_START + made * 1000, user, text)
            made += 1
            for _ in range(comments):
                comment += 1
                yield "comments", (comment, POSTS_START + made * 1000, article, text)
                made += 1


def database(name):
    """The database `name`: `db-users-COUNT`, `db-wal-COUNT` (the same with a log written ahead), `db-large-COUNT-BYTES` (an address of so many letters),
    `db-wide-COUNT`, `db-posts-USERS-ARTICLES-COMMENTS-TEXT`, `db-tree-USERS-ARTICLES-COMMENTS` or `db-blobs-COUNT-BYTES`."""
    import sqlite3
    path = DATABASES / f"{name}.db"
    if path.exists():
        return path
    DATABASES.mkdir(parents=True, exist_ok=True)
    partial = path.with_suffix(".part")
    remove_database(partial)
    _, kind, *words = name.split("-")
    sizes = [int(word) for word in words if word.isdigit()]
    minute = lambda number: USERS_START + number * 60000
    with contextlib.closing(sqlite3.connect(partial, isolation_level=None)) as db:
        db.execute("pragma synchronous = off")
        for text in {"wide": ENTRIES_TABLE, "blobs": ("create table files (id integer primary key not null, data blob not null)",)}.get(kind, POSTS_TABLES):
            db.execute(text)
        db.execute("begin")
        put = {table: f"insert into {table} values (?, ?, ?, ?)" for table in ("users", "articles", "comments")}
        if kind in ("users", "wal"):
            db.executemany(put["users"], user_rows(*sizes))
        elif kind == "large":
            db.executemany(put["users"], ((i + 1, USERS_START + i * 1000, "a" * sizes[1], 1) for i in range(sizes[0])))
        elif kind == "wide":
            db.executemany(f"insert into entries values ({', '.join('?' * 12)})", (entry_row(i + 1) for i in range(*sizes)))
        elif kind == "posts":
            for table, row in post_rows(*sizes, POSTS_TEXTS[words[-1]]):
                db.execute(put[table], row)
        elif kind == "tree":
            users, articles, comments = sizes
            db.executemany(put["users"], ((i, minute(i), f"user{i:08d}@example.com", int(i % 2 == 0)) for i in range(1, users + 1)))
            db.executemany(put["articles"], ((i, minute(i), (i - 1) // articles + 1, "article text") for i in range(1, users * articles + 1)))
            db.executemany(put["comments"], ((i, minute(i), (i - 1) // comments + 1, "comment text") for i in range(1, users * articles * comments + 1)))
        elif kind == "blobs":
            drawn = random.Random(SECOND_SEED)
            db.executemany("insert into files values (?, ?)", ((i + 1, drawn.randbytes(sizes[1])) for i in range(sizes[0])))
        else:
            sys.exit(f"no database is called {name}")
        db.execute("commit")
        if kind == "wal":
            db.execute("pragma journal_mode = wal")
    partial.rename(path)
    return path


def remove_database(path):
    """Takes a file of SQLite away, with what SQLite keeps beside one while it is written."""
    for end in ("", "-journal", "-wal", "-shm"):
        path.with_name(path.name + end).unlink(missing_ok=True)


def database_holds(path):
    """What a file of SQLite holds, as one SHA-256: its tables with the names and the types of their columns, its indexes, and every row in the order of
    its `id`; a moment by when it is, since each language writes one its own way. What SQLite itself finds wrong with the file is told in its place."""
    import sqlite3
    held = hashlib.sha256()
    with contextlib.closing(sqlite3.connect(f"file:{path}?mode=ro", uri=True)) as db:
        wrong = [text for text, in db.execute("pragma integrity_check") if text != "ok"] + db.execute("pragma foreign_key_check").fetchall()
        if wrong:
            return f"damaged: {wrong[:3]}"
        for name, kind in db.execute("select name, type from sqlite_master order by name").fetchall():
            columns = db.execute(f"pragma {'table' if kind == 'table' else 'index'}_info({name})").fetchall()
            held.update(repr((name, kind, columns)).encode())
            if kind == "table":
                moments = [place for place, _, declared, *_ in columns if declared.lower() == "datetime"]
                for row in db.execute(f"select * from {name} order by id"):
                    if moments:
                        row = [moment_of(value) if place in moments and value is not None else value for place, value in enumerate(row)]
                    held.update(repr(tuple(row)).encode())
    return held.hexdigest()


def moment_of(text):
    moment = datetime.datetime.fromisoformat(text)
    return (moment if moment.tzinfo else moment.replace(tzinfo=datetime.timezone.utc)).astimezone(datetime.timezone.utc).isoformat()


@functools.cache
def expected_database(name):
    return database_holds(database(name))


@functools.cache
def sqlite_library():
    """The one SQLite the three programs of `std/sql` are linked with, so that no language is measured with a newer or a better built one (choice 4503): the source
    that comes with `libsqlite3-sys`, whose version and checksum the lock file of the Rust program holds, compiled as SQLite says it is compiled when nothing is
    asked for, but for `HAVE_USLEEP`, without which it waits for a lock in whole seconds. A program of each language prints what it is linked with, and the
    three must say the same."""
    metadata = run(["cargo", "metadata", "--format-version", "1", "--locked"], cwd=TRIALS / "std" / "sql" / "rust", env=UTF8_ENVIRONMENT()).stdout
    crate = next(one for one in json.loads(metadata)["packages"] if one["name"] == "libsqlite3-sys")
    source = Path(crate["manifest_path"]).parent / "sqlite3"
    folder = OUT / "sqlite"
    folder.mkdir(parents=True, exist_ok=True)
    # `sg build -L` takes no library from a folder others may write into.
    folder.chmod(0o755)
    shutil.copyfile(source / "sqlite3.h", folder / "sqlite3.h")
    compiler = os.environ.get("CC") or "cc"
    run([compiler, "-O2", "-fPIC", "-w", "-DHAVE_USLEEP=1", "-c", source / "sqlite3.c", "-o", folder / "sqlite3.o"])
    (folder / "libsqlite3.a").unlink(missing_ok=True)
    run(["ar", "rcs", folder / "libsqlite3.a", folder / "sqlite3.o"])
    return folder


def library_of(trial):
    """What the builds of a trial that links a library of C are given: (the flags of `sg build`, those of the C compiler, the variables Go and Rust read)."""
    if trial in postgres.USED_BY:
        # libpq, which SG's driver calls; the others speak with the server themselves.
        folder = postgres.pg_config("--libdir")
        return ["-L", folder], ["-L", folder, "-lpq"], {}
    if trial != "std/sql":
        return [], [], {}
    folder = sqlite_library()
    return (["-L", folder], ["-L", folder, "-lsqlite3"],
            {"CGO_ENABLED": "1", "CGO_CFLAGS": f"-O2 -I{folder}", "CGO_LDFLAGS": f"-L{folder}", "SQLITE3_LIB_DIR": str(folder),
             "SQLITE3_INCLUDE_DIR": str(folder), "SQLITE3_STATIC": "1", "SQLITE3_NO_PKG_CONFIG": "1"})


def mirror_files(folder, excluded, below=""):
    """The names of the files of a folder but those passed over, in the order the programs of `std/mirror` meet them: by the bytes of the names
    in each folder."""
    for entry in sorted(os.scandir(folder / below), key=lambda one: os.fsencode(one.name)):
        if entry.name not in excluded:
            if entry.is_dir(follow_symlinks=False):
                yield from mirror_files(folder, excluded, f"{below}{entry.name}/")
            elif entry.is_file(follow_symlinks=False):
                yield below + entry.name


def mirror_manifest(folder, names):
    return "".join(f"{hashlib.sha256((folder / name).read_bytes()).hexdigest()}  {name}\n" for name in names)


def mirror_input(name):
    """The folder `name` of `std/mirror`: `old` and `new`, two versions of a folder, and `copy`, which is as `old` is, with its manifest
    `copy.sha256` beside it. A program is told to follow `new` and then `old`, and so leaves the copy as it found it."""
    folder = FILES_DIR / name
    if folder.exists():
        return folder
    partial = FILES_DIR / f"{name}.part"
    shutil.rmtree(partial, ignore_errors=True)
    partial.mkdir(parents=True)

    def write(version, path, data):
        file = partial / version / path
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_bytes(data)
        return file

    if name == "turned":
        # A file that becomes a folder and a folder that becomes a file, names past ASCII, a file that is empty, and one that comes to be so.
        for version, held in (("old", {"a": "1", "b/c.txt": "2", "b/d/e.txt": "3", "şehir/日本.txt": "4", "empty": "", "f f/g  g": "5", "h": "6"}),
                              ("new", {"a/x/y": "1", "a/x.txt": "2", "b": "3", "şehir/日本.txt": "4", "empty": "7", "f f/g  g": "", "h": "6"})):
            for path, text in held.items():
                write(version, path, text.encode())
            (partial / version / "a link").symlink_to("h")
        shutil.copytree(partial / "old", partial / "copy", ignore=shutil.ignore_patterns("a link"))
    elif name in ("no-manifest", "leads-out"):
        write("old", "kept.txt", b"kept\n")
        write("copy", "kept.txt", b"kept\n")
    else:
        count, least, most, changed, gone = MIRROR_FOLDERS[name]
        rng = random.Random(name)
        films = name.endswith("films")
        text = b"" if films else some_text(rng, 1 << 20, "", "\n")
        for n, path in enumerate([f"{n // 10}/film-{n}.mp4" for n in range(count)] if films else files_paths("project", count, rng)):
            size = rng.randint(least, most)
            start = 0 if films else rng.randrange(len(text) - most)
            data = rng.randbytes(size) if films else text[start:start + size]
            if not gone or n % gone != 11:
                write("copy", path, data)
                old = write("old", path, data)
                if n % changed != 3 and (not gone or n % gone != 7):
                    # The programs only read it, so it need not be there twice.
                    (partial / "new" / path).parent.mkdir(parents=True, exist_ok=True)
                    os.link(old, partial / "new" / path)
            if n % changed == 3:
                # One byte is another one, and the size is the same.
                data = data[:size // 2] + (b"*" if data[size // 2:size // 2 + 1] == b"#" else b"#") + data[size // 2 + 1:]
            if n % changed == 3 or gone and n % gone == 11:
                write("new", path, data)
        if not films:
            # What the programs are told to pass over.
            for n in range(100):
                for version in ("old", "new"):
                    write(version, f".git/objects/{n % 10}/{n}", b"an object\n")
    names = list(mirror_files(partial / "copy", ()))
    manifest = {"no-manifest": "no line of a manifest\n",
                "leads-out": f"{hashlib.sha256(b'kept').hexdigest()}  ../old/kept.txt\n"}.get(name) or mirror_manifest(partial / "copy", names)
    (partial / "copy.sha256").write_text(manifest, encoding="utf-8")
    partial.rename(folder)
    return folder


def mirror_holds(args):
    """Whether the copy of `std/mirror` is what the last folder it was told to follow holds, by name, by mode and by byte, with the manifest Python
    makes of that, no folder that is empty and nothing left beside it. A copy that is not is taken away, with the folders it is of, which are then
    made anew."""
    words = [Path(word) for word in args if not word.startswith("--")]
    copy, source, manifest = words[0], words[-1], Path(f"{words[0]}.sha256")
    names = list(mirror_files(source, {word.removeprefix("--exclude=") for word in args}))
    above = {str(folder) for name in names for folder in Path(name).parents} - {"."}
    same = (copy.is_dir() and manifest.is_file() and not Path(f"{copy}.new").exists() and list(mirror_files(copy, ())) == names
            and {str(path.relative_to(copy)) for path in copy.rglob("*") if path.is_dir()} == above
            and manifest.read_text(encoding="utf-8") == mirror_manifest(source, names) == mirror_manifest(copy, names)
            and all((copy / name).stat().st_mode == (source / name).stat().st_mode for name in names))
    if copy == FILES_DIR / "out":
        remove(copy)
        remove(manifest)
    elif not same:
        shutil.rmtree(copy.parent)
    return same


def jobs_input(name):
    """A folder of `std/runner`: the jobs in `jobs.txt`, and for `suite` what they print in `output.txt`."""
    folder = FILES_DIR / name
    if folder.exists():
        return folder
    partial = FILES_DIR / f"{name}.part"
    shutil.rmtree(partial, ignore_errors=True)
    partial.mkdir(parents=True)
    text = JOBS.get(name)
    if not text:
        count = JOBS_FOLDERS[name]
        rng = random.Random(name)
        if name.endswith("suite"):
            (partial / "output.txt").write_bytes(some_text(rng, 20_000 if name.startswith("small-") else 1_000_000, "ok ", "\n"))
            failing = set(rng.sample(range(count), count // 4))
            before = count // 4
            lines = [f"suite-{n}: {f'suite-{n - before} ' if n >= before else ''}; cat {folder / 'output.txt'}{f' missing-{n}.txt' if n in failing else ''}"
                     for n in range(count)]
        else:
            configured, compiled, linked = max(count // 50, 1), count * 4 // 5, count * 4 // 25

            def line(job, needs):
                return f"{job}: {' '.join(needs)} ; cat {' '.join(f'{need}.log' for need in needs)}"

            lines = [f"configure-{n}: ; printenv RUNNER_JOB" for n in range(configured)]
            for n in range(compiled):
                before = [f"compile-{rng.randrange(n)}"] if n and rng.random() < 0.5 else []
                lines.append(line(f"compile-{n}", [f"configure-{rng.randrange(configured)}", *before]))
            for n in range(linked):
                lines.append(line(f"link-{n}", [f"compile-{one}" for one in rng.sample(range(compiled), 5)]))
            for n in range(count - configured - compiled - linked):
                lines.append(line(f"test-{n}", [f"link-{one}" for one in rng.sample(range(linked), 4)]))
        rng.shuffle(lines)
        text = "".join(f"{line}\n" for line in lines)
    (partial / "jobs.txt").write_text(text, encoding="utf-8")
    partial.rename(folder)
    return folder


def many_words(rng, size, words):
    """About `size` bytes of lines of words in many writings, from the first to the last of `words` in each, drawn from `rng` a megabyte at a time."""
    megabyte = [" ".join(rng.choices(MANY_WORDS, k=rng.randint(*words))) for _ in range(1_000_000 // (9 * words[1]) + 1)]
    out = bytearray()
    while len(out) < size:
        rng.shuffle(megabyte)
        out += ("\n".join(megabyte) + "\n").encode()
    return bytes(out)


def left_behind(out):
    """What a program of `std/files` or a job of `std/runner` wrote, a file or a folder, and takes it away: how many names there are and the SHA-256 of all of them, of
    their modes and of what they hold."""
    if not out.exists():
        return b"nothing there"
    names = [out] if out.is_file() else sorted(out.rglob("*"))
    digest = hashlib.sha256()
    for path in names:
        digest.update(f"{path.relative_to(out)} {path.stat().st_mode:o}\n".encode())
        if path.is_file():
            digest.update(hashlib.sha256(path.read_bytes()).digest())
    remove(out)
    return f"{len(names)} names, {digest.hexdigest()}".encode()


def remove(path):
    """Takes a file or a folder away, if it is there."""
    if path.is_dir():
        shutil.rmtree(path)
    else:
        path.unlink(missing_ok=True)


# The GIFs of `giftool` (choices 1878, 1879), made by `trials/giftool/tests/inputs.py` from a seed
# with an encoder of its own, which none of the programs measured is.
GIFTOOL_DIR = OUT / "giftool-inputs"


def giftool_inputs():
    if not (GIFTOOL_DIR / "small").exists() or not (GIFTOOL_DIR / "large.gif").exists():
        sys.path.insert(0, str(TRIALS / "giftool" / "tests"))
        import inputs as gif_inputs
        gif_inputs.write_all(str(GIFTOOL_DIR))
    return GIFTOOL_DIR


def giftool_words(word):
    """`{gif:NAME}`: the GIF `NAME.gif`; `{gif-small}`: the 10,000 small ones, by their names in the
    folder of the inputs, where `giftool` runs."""
    folder = giftool_inputs()
    if word == "{gif-small}":
        return [f"small/{entry}" for entry in sorted(os.listdir(folder / "small"))]
    return [word[len("{gif:"):-1] + ".gif"]


# The programs of `lox` (choice 1889): the benchmarks of the book's tests, each with `clock()` made
# `0`, so that what they print is the same in every build and every run, and the sizes asked of a
# trial, small, medium and large; the largest of fib, binary_trees and trees are the book's own.
# `string_equality` does not compile, in clox either (more than 256 constants in one chunk), and
# `zoo_batch` counts the batches done in ten seconds by the clock, so neither is timed here.
LOX_DIR = OUT / "lox-inputs"
LOX_BOOK = ["equality", "instantiation", "invocation", "method_call", "properties", "zoo"]


def lox_inputs():
    if (LOX_DIR / "done").exists():
        return LOX_DIR
    sys.path.insert(0, str(TRIALS / "lox" / "tests"))
    import clox
    benchmark = clox.tests() / "benchmark"
    LOX_DIR.mkdir(parents=True, exist_ok=True)
    for name in LOX_BOOK:
        (LOX_DIR / f"{name}.lox").write_text((benchmark / f"{name}.lox").read_text().replace("clock()", "0"))
    fib = (benchmark / "fib.lox").read_text().replace("clock()", "0")
    for n, want in ((25, 75025), (30, 832040), (35, 9227465)):
        (LOX_DIR / f"fib-{n}.lox").write_text(fib.replace("fib(35) == 9227465", f"fib({n}) == {want}"))
    trees = (benchmark / "binary_trees.lox").read_text().replace("clock()", "0")
    for depth in (10, 12, 14):
        (LOX_DIR / f"binary_trees-{depth}.lox").write_text(trees.replace("var maxDepth = 14;", f"var maxDepth = {depth};"))
    wide = (benchmark / "trees.lox").read_text().replace("clock()", "0")
    for depth, walk in ((6, 4881), (7, 24412), (8, 122068)):
        (LOX_DIR / f"trees-{depth}.lox").write_text(wide.replace("Tree(8)", f"Tree({depth})").replace("122068", str(walk)))
    # Texts made, joined and interned: the same text again and again (found in the table of
    # strings), and a text that grows by one character in each thousand.
    for size, count in (("small", 100_000), ("medium", 1_000_000), ("large", 5_000_000)):
        (LOX_DIR / f"strings-{size}.lox").write_text(f"""var count = 0;
var grown = "g";
var j = 0;
var i = 0;
while (i < {count}) {{
  var a = "key" + "-";
  var b = a + grown;
  if (b == a + grown) count = count + 1;
  j = j + 1;
  if (j == 1000) {{
    grown = grown + "z";
    j = 0;
  }}
  i = i + 1;
}}
print count;
""")
    # Lists of objects made and dropped, so that the collector runs often.
    for size, count in (("small", 20_000), ("medium", 200_000), ("large", 1_000_000)):
        (LOX_DIR / f"objects-{size}.lox").write_text(f"""class Node {{ init(value, next) {{ this.value = value; this.next = next; }} }}
fun build(n) {{
  var list = nil;
  var i = 0;
  while (i < n) {{ list = Node(i, list); i = i + 1; }}
  return list;
}}
fun sum(list) {{
  var total = 0;
  while (list != nil) {{ total = total + list.value; list = list.next; }}
  return total;
}}
var round = 0;
while (round < 5) {{ print sum(build({count})); round = round + 1; }}
""")
    (LOX_DIR / "done").write_text("")
    return LOX_DIR


def lox_words(word):
    """`{lox:NAME}`: a program of the measurements; `{loxp:NAME}`: one of `trials/lox/tests/programs`."""
    if word.startswith("{loxp:"):
        return [str(TRIALS / "lox" / "tests" / "programs" / f"{word[len('{loxp:'):-1]}.lox")]
    return [str(lox_inputs() / f"{word[len('{lox:'):-1]}.lox")]


def hashsum_words(word):
    """`{hs:NAME}`: the names of the files of a folder of the inputs, in order."""
    folder = hashsum_inputs() / word[len("{hs:"):-1]
    return [f"{folder.name}/{entry}" for entry in sorted(os.listdir(folder))]


def kv_record(op, key, value):
    import struct
    import zlib
    body = struct.pack("<BII", op, len(key), len(value)) + key + value
    return struct.pack("<I", zlib.crc32(body)) + body


def kv_value(rng, pool, length=100):
    at = rng.randrange(len(pool) - length)
    return pool[at:at + length]


def kv_pool(rng):
    """A megabyte of printable bytes, spaces among them, that values are cut from."""
    letters = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 -_.:/"
    return bytes(letters[rng.randrange(len(letters))] for _ in range(1 << 20))


def kv_input(placeholder):
    import random
    path = OUT / "kv-inputs" / KV_INPUTS[placeholder]
    if path.exists():
        return path
    path.parent.mkdir(parents=True, exist_ok=True)
    rng = random.Random(f"{KV_SEED}-{placeholder}")
    pool = kv_pool(rng)
    key = lambda n: b"key:%012d" % n
    partial = path.with_name(path.name + ".part")
    with open(partial, "wb") as f:
        if placeholder in ("kv-sets", "kv-sets-10k"):
            count = 1_000_000 if placeholder == "kv-sets" else 10_000
            order = list(range(count))
            rng.shuffle(order)
            for n in order:
                f.write(b"SET " + key(n) + b" " + kv_value(rng, pool) + b"\n")
        elif placeholder == "kv-mixed":
            # A million commands over 100,000 keys: half `GET`, two fifths `SET`, a tenth `DEL`.
            for _ in range(1_000_000):
                r, n = rng.random(), rng.randrange(100_000)
                if r < 0.5:
                    f.write(b"GET " + key(n) + b"\n")
                elif r < 0.9:
                    f.write(b"SET " + key(n) + b" " + kv_value(rng, pool) + b"\n")
                else:
                    f.write(b"DEL " + key(n) + b"\n")
        elif placeholder == "kv-big":
            # A value of 100 MB, read back.
            f.write(b"SET big ")
            for _ in range(100):
                f.write(pool)
            f.write(b"\nGET big\n")
        elif placeholder in ("kv-gets", "kv-small-gets", "kv-gets-uneven"):
            count, keys = {"kv-gets": (1000, 1_000_000), "kv-small-gets": (200, 300), "kv-gets-uneven": (1000, 500_000)}[placeholder]
            for _ in range(count):
                f.write(b"GET " + key(rng.randrange(keys)) + b"\n")
        elif placeholder == "kv-compact":
            f.write(b"COMPACT\n")
            for _ in range(1000):
                f.write(b"GET " + key(rng.randrange(10_000_000)) + b"\n")
        elif placeholder == "kv-commands":
            # What the commands are at their edges: an empty key and value, spaces in a value, bytes
            # that are not UTF-8, a CR before the line's end, lines that are not commands, a last
            # line without its end, and enough writes over few keys that the log is compacted.
            lines = [b"SET a 1", b"SET b two words", b"GET a", b"GET b", b"GET c", b"DEL a", b"DEL a",
                     b"GET a", b"SET  empty key", b"GET ", b"SET k ", b"GET k", b"SET \xff\xfe bytes \xc3\x28",
                     b"GET \xff\xfe", b"SET cr value\r", b"GET cr", b"FOO", b"SET x", b"set a 1", b"", b"GET",
                     b"DEL", b"COMPACT", b"GET b", b"COMPACT x", b" SET a 1", b"SETa 1"]
            for n in range(20_000):
                lines.append(b"SET hot%d " % (n % 7) + kv_value(rng, pool))
            lines += [b"GET hot%d" % n for n in range(8)]
            lines += [b"DEL hot%d" % n for n in range(3)]
            lines.append(b"GET b")
            f.write(b"\n".join(lines))
        elif placeholder in ("kv-log-1g", "kv-log-10m", "kv-log-uneven", "kv-log-small", "kv-log-cut", "kv-log-flipped", "kv-log-zeros"):
            if placeholder == "kv-log-1g":
                # About 1 GB: sets over a million keys, a twentieth deletes.
                written = 0
                while written < 1_000_000_000:
                    n = rng.randrange(1_000_000)
                    record = kv_record(2, key(n), b"") if rng.random() < 0.05 else kv_record(1, key(n), kv_value(rng, pool))
                    f.write(record)
                    written += len(record)
            elif placeholder == "kv-log-uneven":
                # About 1 GB over half a million keys, a quarter deletes: values of 1 to 10,000 bytes, as many of 10 to 100 as of 1,000 to 10,000.
                written = 0
                while written < 1_000_000_000:
                    n = rng.randrange(500_000)
                    record = kv_record(2, key(n), b"") if rng.random() < 0.25 else kv_record(1, key(n), kv_value(rng, pool, round(10 ** (4 * rng.random()))))
                    f.write(record)
                    written += len(record)
            elif placeholder == "kv-log-10m":
                # Ten million keys with values of 8 bytes, then two million of them written again.
                for n in range(10_000_000):
                    f.write(kv_record(1, key(n), b"%08d" % n))
                for _ in range(2_000_000):
                    n = rng.randrange(10_000_000)
                    f.write(kv_record(1, key(n), b"again%03d" % rng.randrange(1000)))
            else:
                records = [kv_record(1, key(rng.randrange(300)), kv_value(rng, pool, rng.randrange(0, 200)))
                           if rng.random() < 0.9 else kv_record(2, key(rng.randrange(300)), b"") for _ in range(2000)]
                data = b"".join(records)
                if placeholder == "kv-log-cut":
                    # Cut in the middle of its last record, as a crash in a write leaves it.
                    data = data[:len(data) - len(records[-1]) // 2]
                elif placeholder == "kv-log-flipped":
                    # A bit of a value turned in the middle: the store must not start.
                    middle = sum(len(r) for r in records[:1000]) + 20
                    data = data[:middle] + bytes([data[middle] ^ 0x10]) + data[middle + 1:]
                elif placeholder == "kv-log-zeros":
                    # What a file system may leave after a crash: the length grown, the bytes zeros.
                    data += bytes(4096)
                f.write(data)
    partial.rename(path)
    return path


def zip_of_parts(text, size):
    """The archive `std/zip` writes: the text in parts of `size` bytes."""
    return [(f"logs/part-{n:05d}.txt", text[at:at + size]) for n, at in enumerate(range(0, len(text), size))]


def write_zip(path, entries):
    """An archive of `entries`, each its name, its bytes and, where it is not deflated, `ZIP_STORED`."""
    import zipfile
    partial = path.with_name(path.name + ".part")
    with zipfile.ZipFile(partial, "w", zipfile.ZIP_DEFLATED, compresslevel=6) as z:
        for name, data, *method in entries:
            info = zipfile.ZipInfo(name, DOS_TIME)
            info.compress_type = method[0] if method else zipfile.ZIP_DEFLATED
            z.writestr(info, data, compresslevel=6)
    partial.rename(path)


def zip_entries(placeholder):
    """What an archive of the newer cases of `std/zip` holds (choice 4316), the same on every machine."""
    from zipfile import ZIP_STORED
    small = placeholder.startswith("small-")
    kind = placeholder.removeprefix("small-")
    rng = random.Random(f"zip-{kind}")
    if kind == "one-log":
        return [("server.log", (small_input() if small else text_input()).read_bytes())]
    if kind == "one-film":
        return [("film.mp4", other_input("small-bytes" if small else "bytes").read_bytes(), ZIP_STORED)]
    if kind == "deep":
        return [(f"Arşiv/2026/müşteri-{i // 10000:02d}/proje-{i // 1000 % 10}/ölçümler/日本支社/図面/Zeichnungen für Größe {i // 100 % 10}/"
                 f"fotoğraf-{i:06d}.txt", f"entry {i}\n".encode()) for i in range(1000 if small else 100000)]
    if kind == "mixed":
        # Texts deflated and pictures, which are compressed already, stored, as the tools people pack with do.
        texts = other_input("small-access" if small else "access").read_bytes()
        pictures = other_input("small-bytes" if small else "bytes").read_bytes()
        entries = []
        for i in range(60 if small else 1000):
            size = round(math.exp(rng.uniform(math.log(100), math.log(100_000 if small else 1_000_000))))
            source = pictures if i % 2 else texts
            at = rng.randrange(len(source) - size)
            entries.append((f"photos/{i:04d}.jpg", source[at:at + size], ZIP_STORED) if i % 2 else (f"logs/{i:04d}.log", source[at:at + size]))
        return entries
    if kind == "package":
        return [(f"package/dist/module-{i // 100:02d}/part-{i:04d}.js", some_text(rng, rng.randrange(500, 4000), "exports.say(\"", "\")\n")) for i in range(2000)]
    if kind == "workbook":
        return workbook_entries(rng, 200 if small else 6000)
    return document_entries(rng, 40000, 30000)


WORDS = ("the order of a customer was sent on time and paid by card after we had found what was missing from their letter in "
         "March while another office kept its own list with prices that nobody there could explain to us").split()


def some_text(rng, size, before, after):
    """At least `size` bytes of words drawn from `rng`, 4 to 29 of them at a time between `before` and `after`."""
    out = ""
    while len(out) < size:
        out += before + " ".join(rng.choices(WORDS, k=rng.randrange(4, 30))) + after
    return out.encode()


def document_entries(rng, text, *pictures):
    """The entries of a document as Word writes one: a text of `text` bytes, what every document has beside it, and pictures of so
    many bytes, which are compressed already and stored."""
    from zipfile import ZIP_STORED
    paragraph = ('<w:p w:rsidR="00A77B3E"><w:pPr><w:spacing w:after="120"/></w:pPr><w:r><w:t xml:space="preserve">', "</w:t></w:r></w:p>")
    sizes = {"[Content_Types].xml": 1500, "_rels/.rels": 600, "word/document.xml": text, "word/_rels/document.xml.rels": 1200,
             "word/styles.xml": 30000, "word/settings.xml": 3000, "word/webSettings.xml": 600, "word/fontTable.xml": 1600,
             "word/numbering.xml": 9000, "word/theme/theme1.xml": 8000, "word/footnotes.xml": 1500, "word/endnotes.xml": 1500,
             "word/header1.xml": 1200, "word/footer1.xml": 1200, "word/comments.xml": 2500, "docProps/core.xml": 700,
             "docProps/app.xml": 700, "docProps/custom.xml": 500, "customXml/item1.xml": 300}
    return [*((name, some_text(rng, size, *paragraph)) for name, size in sizes.items()),
            *((f"word/media/image{i + 1}.jpeg", rng.randbytes(size), ZIP_STORED) for i, size in enumerate(pictures))]


def workbook_entries(rng, rows):
    """The entries of a workbook as Excel writes one, its first sheet of `rows` rows of ten cells: a day, whole numbers and prices."""
    sheet = ['<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>']
    for row in range(1, rows + 1):
        values = [46000 + row // 40, row, rng.randrange(100000), rng.randrange(1000), *(f"{rng.randrange(10_000_000) / 100}" for _ in range(6))]
        cells = "".join(f'<c r="{column}{row}" s="{style}"><v>{value}</v></c>' for column, style, value in zip("ABCDEFGHIJ", "1222333333", values))
        sheet.append(f'<row r="{row}" spans="1:10">{cells}</row>')
    sheet.append("</sheetData></worksheet>")
    paragraph = ('<si><t xml:space="preserve">', "</t></si>")
    sizes = {"[Content_Types].xml": 1200, "_rels/.rels": 600, "xl/workbook.xml": 1500, "xl/_rels/workbook.xml.rels": 900}
    after = {"xl/theme/theme1.xml": 8000, "xl/styles.xml": 6000, "xl/sharedStrings.xml": 20000, "docProps/core.xml": 700, "docProps/app.xml": 800}
    return [*((name, some_text(rng, size, *paragraph)) for name, size in sizes.items()), ("xl/worksheets/sheet1.xml", "".join(sheet).encode()),
            *((name, some_text(rng, size, *paragraph)) for name, size in after.items())]


def write_uploads(folder, kind):
    """What `std/upload` is given (choice 4320): a key, the bodies, and a line for each upload with the signature that came with it
    and the name of its body. `uploads` has 16 documents, all of them good. The others have 32 uploads, of which every fourth
    is refused, for eight reasons in turn; in `rough-uploads` the documents are of 2 MB."""
    import hmac
    import io
    import zipfile
    rng = random.Random(f"upload-{kind}")
    key = rng.randbytes(32)
    (folder / "key").write_bytes(key)

    def packed(entries):
        write_zip(folder / "made.zip", entries)
        data = (folder / "made.zip").read_bytes()
        (folder / "made.zip").unlink()
        return data

    def document():
        if kind == "uploads":
            return document_entries(rng, rng.randrange(20000, 60000), rng.randrange(10000, 50000))
        return document_entries(rng, 1_000_000, *[375_000] * 5) if kind == "rough-uploads" else document_entries(rng, 40000, 30000)

    whole = [document() for _ in range(16 if kind == "uploads" else 8)]
    bodies = {f"{i:02d}.docx": packed(entries) for i, entries in enumerate(whole)}
    # Each upload: the name of its body, and the one whose signature it has.
    uploads = [(name, name) for name in bodies]
    if kind != "uploads":
        changed = bytearray(bodies["02.docx"])
        text = zipfile.ZipFile(io.BytesIO(changed)).getinfo("word/document.xml")
        # A byte in the middle of what the text is compressed into.
        changed[text.header_offset + 30 + len(text.filename) + text.compress_size // 2] ^= 0x10
        entries = whole[3]
        bodies |= {
            "cut.docx": bodies["01.docx"][:len(bodies["01.docx"]) * 3 // 5],
            "letter.pdf": b"%PDF-1.7\n" + rng.randbytes(len(bodies["01.docx"])),
            "changed.docx": bytes(changed),
            "leads-out.docx": packed([*entries, ("../../.ssh/authorized_keys", b"ssh-ed25519 AAAA\n")]),
            "many.docx": packed([*entries, *((f"word/media/icon-{i:04d}.svg", b"<svg/>") for i in range(1000))]),
            "bomb.docx": packed([*entries, ("word/embeddings/sheet1.bin", bytes(60_000_000))]),
            "sheet.xlsx": packed([(name.replace("word/", "xl/"), *rest) for name, *rest in entries]),
        }
        wrong = [("00.docx", "01.docx"), *((name, name) for name in list(bodies)[8:])]
        good = [uploads[i % 8] for i in range(24)]
        uploads = [wrong[i // 4] if i % 4 == 3 else good[i - i // 4] for i in range(32)]
    for name, body in bodies.items():
        (folder / name).write_bytes(body)
    signed = {name: hmac.new(key, body, hashlib.sha256).hexdigest() for name, body in bodies.items()}
    (folder / "requests.txt").write_text("".join(f"sha256={signed[signature]} {name}\n" for name, signature in uploads))


def backup_name(number):
    return f"part-{number:05d}.gz"


@functools.cache
def backup_parts(path, size):
    """What `std/backup` writes down of each part of a file, worked out by Python: its bytes, its CRC-32 and its SHA-256."""
    import zlib
    parts = []
    with open(path, "rb") as f:
        while data := f.read(size):
            parts.append({"bytes": len(data), "crc32": f"{zlib.crc32(data):08x}", "sha256": hashlib.sha256(data).hexdigest()})
    return parts


def backup_manifest(parts):
    return json.dumps({"bytes": sum(part["bytes"] for part in parts), "parts": parts}, separators=(",", ":")).encode()


def write_damaged_backup(folder):
    """A backup of the small text in seven parts, of which the first and the last are whole: a byte of the second is changed, the
    third is cut short, the fourth is a whole gzip of something else, the fifth is not there and the sixth opens into a byte
    too many (choice 4320)."""
    import gzip
    size = 300_000
    text = small_input().read_bytes()
    parts = backup_parts(str(small_input()), size)
    packed = [gzip.compress(text[at:at + size], 6, mtime=0) for at in range(0, len(text), size)]
    changed = bytearray(packed[1])
    changed[len(changed) // 2] ^= 0x10
    packed[1:6] = [bytes(changed), packed[2][:len(packed[2]) // 2], packed[0], None, gzip.compress(text[5 * size:6 * size] + b"x", 6, mtime=0)]
    for number, data in enumerate(packed):
        if data is not None:
            (folder / backup_name(number)).write_bytes(data)
    (folder / "manifest.json").write_bytes(backup_manifest(parts))


def backup_holds(source, size, folder, error):
    """Whether `folder` is a backup of the file `source` in parts of `size` bytes: each part opens into its bytes, the manifest is
    what Python makes of them, nothing else is there, and the log has a line for each part that says the same."""
    import gzip
    import zlib
    parts = backup_parts(source, size)

    def opens(number):
        size, crc, sha = 0, 0, hashlib.sha256()
        try:
            with gzip.open(folder / backup_name(number)) as f:
                while data := f.read(1 << 20):
                    size += len(data)
                    crc = zlib.crc32(data, crc)
                    sha.update(data)
        except (OSError, EOFError, zlib.error):
            return False
        return {"bytes": size, "crc32": f"{crc:08x}", "sha256": sha.hexdigest()} == parts[number]

    if sorted(path.name for path in folder.iterdir()) != ["manifest.json", *map(backup_name, range(len(parts)))]:
        return False
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        whole = all(pool.map(opens, range(len(parts))))
    said = "".join(json.dumps({"time": "2026-12-25T00:00:00Z", "level": "info", "msg": "part written", "part": number, **part}) + "\n"
                   for number, part in enumerate(parts))
    return whole and (folder / "manifest.json").read_bytes() == backup_manifest(parts) and log_lines(error) == log_lines(said.encode())


def silesia():
    """The files of Silesia one after another, each fetched and held to its SHA-256."""
    import urllib.request

    def fetched(name):
        with urllib.request.urlopen(SILESIA + name, timeout=300) as answer:
            data = answer.read()
        if hashlib.sha256(data).hexdigest() != SILESIA_FILES[name]:
            sys.exit(f"{SILESIA}{name} is not the file it was")
        return data

    with concurrent.futures.ThreadPoolExecutor(6) as pool:
        return b"".join(pool.map(fetched, SILESIA_FILES))


def base64_lines(source):
    """Each 1,024 bytes of `source` in a Base64 of their own, one a line."""
    import base64
    return b"".join(base64.b64encode(source[at:at + 1024]) + b"\n" for at in range(0, len(source), 1024))


def cache_keys(count):
    """`count` names of 4 to 16 bytes, one a line, as a cache or a queue has them: small letters, digits and colons."""
    rng = random.Random(SECOND_SEED)
    lengths = [4 + b % 13 for b in rng.randbytes(count)]
    letters = b"abcdefghijklmnopqrstuvwxyz0123456789:"
    names = rng.randbytes(sum(lengths)).translate(bytes(letters[b % len(letters)] for b in range(256)))
    lines, at = [], 0
    for length in lengths:
        lines.append(names[at:at + length])
        at += length
    return b"\n".join(lines) + b"\n"


def other_input(placeholder):
    import gzip
    path = OUT / OTHER_INPUTS[placeholder]
    if path.exists():
        return path
    if placeholder in ("random", "small-random", "bytes", "small-bytes", "noise"):
        maker = OUT / "bytes-input"
        if not maker.exists():
            run([SG, "build", TRIALS / "inputs" / "bytes.sg", "--release", "-o", maker])
        with open(path, "wb") as f:
            seed = "1" if placeholder.endswith("random") else str(SECOND_SEED)
            megabytes = "2" if placeholder.startswith("small-") else "1000" if placeholder == "noise" else "100"
            subprocess.run([maker, megabytes, seed], stdout=f, check=True)
    elif placeholder in ("short-lines", "small-short-lines"):
        path.write_bytes(many_words(random.Random(SECOND_SEED), 1_000_000 if placeholder.startswith("small-") else 50_000_000, (0, 2)))
    elif placeholder in ("bytes-lines", "small-bytes-lines"):
        path.write_bytes(base64_lines(other_input(placeholder.removesuffix("-lines")).read_bytes()))
    elif placeholder == "silesia":
        data = silesia()
        path.write_bytes(data)
    elif placeholder == "silesia-gz":
        path.write_bytes(gzip.compress(other_input("silesia").read_bytes(), compresslevel=6, mtime=0))
    elif placeholder in ("zeros", "small-zeros"):
        path.write_bytes(bytes(100_000_000 if placeholder == "zeros" else 2_000_000))
    elif placeholder in ("ones", "small-ones"):
        path.write_bytes(b"\xff" * (100_000_000 if placeholder == "ones" else 2_000_000))
    elif placeholder in ("cache-keys", "small-cache-keys"):
        path.write_bytes(cache_keys(10_000_000 if placeholder == "cache-keys" else 1000))
    elif placeholder.removeprefix("small-") in ("mixed", "deep", "document", "package", "workbook", "one-log", "one-film"):
        write_zip(path, zip_entries(placeholder))
    elif placeholder == "bad-lines":
        path.write_bytes(b"QUJD\nQU!D\n")
    elif placeholder in ("random-b64", "small-random-b64"):
        import base64
        source = other_input(placeholder.removesuffix("-b64"))
        path.write_bytes(base64.b64encode(source.read_bytes()))
    elif placeholder.removeprefix("small-") in ("unicode", "marks", "cases", "short", "tiny"):
        # Of the shape in its name, and without one where it is `unicode`. A maker of before the shapes knows none.
        shape = placeholder.removeprefix("small-")
        maker = OUT / ("unicode-tiny-input" if shape == "tiny" else "unicode-shapes-input")
        if not maker.exists():
            run([SG, "build", TRIALS / "inputs" / "unicode.sg", "--release", "-o", maker])
        megabytes = "2" if placeholder.startswith("small-") else "100"
        words = [str(UNICODE_SEED)] if shape == "unicode" else [str(SECOND_SEED), shape]
        with open(path, "wb") as f:
            subprocess.run([maker, megabytes, *words], stdout=f, check=True)
    elif placeholder in ("access", "small-access"):
        maker = OUT / "access-input"
        if not maker.exists():
            run([SG, "build", TRIALS / "inputs" / "access.sg", "--release", "-o", maker])
        with open(path, "wb") as f:
            subprocess.run([maker, "100" if placeholder == "access" else "2", str(SECOND_SEED)], stdout=f, check=True)
    elif placeholder in ("time", "small-time", "log-time", "small-log-time"):
        # A maker of before the moments of a log knows none.
        maker = OUT / ("time-log-input" if "log" in placeholder else "time-input")
        if not maker.exists():
            run([SG, "build", TRIALS / "inputs" / "time.sg", "--release", "-o", maker])
        with open(path, "wb") as f:
            megabytes = "2" if placeholder.startswith("small-") else "100"
            words = [str(SECOND_SEED), "log"] if "log" in placeholder else [str(TIME_SEED)]
            subprocess.run([maker, megabytes, *words], stdout=f, check=True)
    elif placeholder.endswith("addresses"):
        # A maker of before the rough ones knows none.
        maker = OUT / ("address-rough-input" if "rough" in placeholder else "address-input")
        if not maker.exists():
            run([SG, "build", TRIALS / "inputs" / "address.sg", "--release", "-o", maker])
        with open(path, "wb") as f:
            words = [str(SECOND_SEED), "rough"] if "rough" in placeholder else [str(ADDRESS_SEED)]
            subprocess.run([maker, "1000" if placeholder.startswith("small-") else "10000000", *words], stdout=f, check=True)
    elif placeholder.split("-")[-1] in ("urls", "amounts"):
        kind, seed = ("url", URL_SEED) if placeholder.endswith("urls") else ("decimal", DECIMAL_SEED)
        # A maker of before the long addresses and amounts knows none.
        maker = OUT / (f"{kind}-long-input" if "long" in placeholder else f"{kind}-input")
        if not maker.exists():
            run([SG, "build", TRIALS / "inputs" / f"{kind}.sg", "--release", "-o", maker])
        with open(path, "wb") as f:
            words = [str(SECOND_SEED), "long"] if "long" in placeholder else [str(seed)]
            subprocess.run([maker, path.stem.split("-")[-1], *words], stdout=f, check=True)
    elif placeholder.endswith(("orders", "sales")):
        kind = placeholder.split("-")[-1]
        maker = OUT / f"{kind}-input"
        if not maker.exists():
            run([SG, "build", TRIALS / "inputs" / f"{kind}.sg", "--release", "-o", maker])
        with open(path, "wb") as f:
            words = [str(SECOND_SEED), "rough"] if "rough" in placeholder else [str(ORDER_SEED), "plain"]
            subprocess.run([maker, path.stem.split("-")[-1], *words], stdout=f, check=True)
    elif placeholder.endswith("uploads") or placeholder == "damaged-backup":
        partial = path.with_name(path.name + ".part")
        shutil.rmtree(partial, ignore_errors=True)
        partial.mkdir()
        if placeholder == "damaged-backup":
            write_damaged_backup(partial)
        else:
            write_uploads(partial, placeholder)
        partial.rename(path)
    elif placeholder == "bad-url":
        path.write_bytes(b"https://example.com/a\nhttps://exa mple.com/\n")
    elif placeholder == "bad-time":
        path.write_bytes(b"2026-12-24T09:41:30Z\n2026-02-30T00:00:00Z\n")
    elif placeholder == "bad-amount":
        path.write_bytes(b"12.50\n1.2.3\n")
    elif placeholder.startswith("jq-"):
        path.write_bytes(jq_input(placeholder))
    elif placeholder.endswith("-nfd"):
        import unicodedata
        source = other_input(placeholder.removesuffix("-nfd"))
        path.write_bytes(unicodedata.normalize("NFD", source.read_text(encoding="utf-8")).encode())
    elif placeholder == "long-text-gz":
        text = subprocess.run([OUT / "text", "200", str(SECOND_SEED)], capture_output=True, check=True).stdout
        path.write_bytes(gzip.compress(text, compresslevel=6, mtime=0))
    elif placeholder in ("text-gz", "small-gz"):
        source = text_input() if placeholder == "text-gz" else small_input()
        path.write_bytes(gzip.compress(source.read_bytes(), compresslevel=6, mtime=0))
    elif placeholder == "records-lines":
        with open(path, "wb") as f:
            subprocess.run([json_maker(), "lines", "37", str(JSON_SEED)], stdout=f, check=True)
    elif placeholder in ("parts", "small-parts"):
        source = text_input() if placeholder == "parts" else small_input()
        write_zip(path, zip_of_parts(source.read_bytes(), 10000))
    else:
        count = 100000 if placeholder == "many" else 1000
        write_zip(path, [(f"dir-{i // 1000:03d}/file-{i:06d}.txt", f"entry {i}\n".encode()) for i in range(count)])
    return path


def core_input(placeholder):
    maker, words, name = CORE_INPUTS[placeholder]
    path = OUT / name
    if path.exists():
        return path
    if maker is None:
        path.write_bytes(words)
        return path
    program = OUT / ("text" if maker == "text" else f"{maker}-input")
    if maker != "text" and not program.exists():
        source = TRIALS / "public" / "fasta" / "sg" / "fasta.sg" if maker == "fasta" else TRIALS / "inputs" / f"{maker}.sg"
        run([SG, "build", source, "--release", "-o", program])
    partial = path.with_name(path.name + ".part")
    with open(partial, "wb") as f:
        subprocess.run([program, *words], stdout=f, check=True)
    partial.rename(path)
    return path


def jq_input(placeholder):
    """The bytes of a hostile input of `jq` (choice 1808)."""
    if placeholder == "jq-string":
        # One text of 100 MB, with letters past ASCII and escapes along it.
        body = ("lorem ipsum dolor sit amet, café 日本 " * 3000000)[:100_000_000]
        return b'"' + body.encode() + b' \\"end\\" \\u00e9"' + b"\n"
    if placeholder == "jq-object":
        return b"{" + b",".join(b'"k%d":%d' % (i, i) for i in range(10_000_000)) + b"}\n"
    if placeholder == "jq-deep":
        return b"[" * 10000 + b"1" + b"]" * 10000 + b"\n"
    if placeholder == "jq-deeper":
        return b"[" * 10001 + b"1" + b"]" * 10001 + b"\n"
    if placeholder == "jq-deep-objects":
        return b'{"a":' * 5000 + b"1" + b"}" * 5000 + b"\n"
    if placeholder == "jq-bad-utf8":
        # Each kind of bad UTF-8 inside a text, and around escapes.
        kinds = [b"a\xc3b", b"\xe2\x82c", b"\xf0\x9f\x98d", b"\xc0\xafe", b"\xed\xa0\x80f", b"\xff",
                 b"a\xe2\x82", b"\xf4\x90\x80\x80", b"\xe0\x80\x80", b"\xe4\\n", b"ok\xe4", b"\xe4\xb8\xad"]
        return b"\n".join(b'"' + k + b'"' for k in kinds) + b"\n"
    if placeholder == "jq-surrogate":
        return b'"a" "\\ud800" "b"\n'
    if placeholder == "jq-nul":
        return b'"a\\u0000b" {"\\u0000":0}\n'
    if placeholder == "jq-bom":
        return b"\xef\xbb\xbf" + b'{"a":1}\n'
    if placeholder == "jq-crlf":
        return b'{"a":1}\r\n{"a":2}\r\n[3]\r\n'
    if placeholder == "jq-numbers":
        return (b"[1e1000, -1e1000, -0, 0.0, 1e-400, 18446744073709551617, 100000000000000000001, "
                b"123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456789, "
                b"0.1, 0.10000000000000000001, 1.5e3, 1.10, 2.0, 1e999999999, 1e-999999999999, 128218505994187403]\n")
    if placeholder == "jq-cut":
        source = json_input("records-1g").read_bytes()
        # Cut inside the last record, past its first member.
        return source[:len(source) - 200]
    if placeholder == "jq-midstream":
        return b'{"a":1}\n{"a":2}\n{"a":"three"}\n{"a":4}\n'
    if placeholder == "jq-quirks":
        return b"01 .5 nan\n"
    raise KeyError(placeholder)


def json_maker():
    """The program that makes the documents, built again where it is older than its source, which gains a kind now and then."""
    source, maker = TRIALS / "inputs" / "json.sg", OUT / "json-input"
    if not maker.exists() or maker.stat().st_mtime < source.stat().st_mtime:
        run([SG, "build", source, "--release", "-o", maker])
    return maker


def json_input(placeholder):
    kind, megabytes, name, *seed = JSON_INPUTS[placeholder]
    path = OUT / name
    if not path.exists():
        with open(path, "wb") as f:
            subprocess.run([json_maker(), kind, str(megabytes), str(*seed or [JSON_SEED])], stdout=f, check=True)
    return path


# The operations of `core`: name -> (what the tables call it, how many items and how often: measured, and as the
# second input). A million items are more than the caches near a core hold, a thousand lie in the nearest one. The
# rounds are such that SG took about 0.4 s when the trial was written, or as many more as leave about a tenth of its
# time or less to making what the operation works on (choice 4069), and are never changed for a result.
CORE_OPERATIONS = {
    "list-add": ("a list, items added at the end", (1_000_000, 500), (1000, 500_000)),
    "list-remove-last": ("a list, the last item taken off", (1_000_000, 500), (1000, 500_000)),
    "list-insert": ("a list, items put in at the middle", (20_000, 40), (1000, 15_000)),
    "list-remove-at": ("a list, items taken out of the middle", (20_000, 40), (1000, 15_000)),
    "list-index": ("a list, items read by their place", (1_000_000, 500), (1000, 1_000_000)),
    "list-loop": ("a list gone over", (1_000_000, 5000), (1000, 5_000_000)),
    "list-index-of": ("a list, an item searched for", (1_000_000, 1500), (1000, 1_500_000)),
    "list-clone": ("a list copied", (1_000_000, 2500), (1000, 2_500_000)),
    "list-clone-texts": ("a list of texts copied", (1_000_000, 70), (1000, 25_000)),
    "sort-numbers": ("numbers sorted", (1_000_000, 6), (1000, 15_000)),
    "sort-sorted": ("numbers sorted that are in order", (1_000_000, 1500), (1000, 1_000_000)),
    "sort-texts": ("texts sorted", (1_000_000, 12), (1000, 5000)),
    "sort-records": ("records sorted by a field", (1_000_000, 5), (1000, 12_000)),
    "sort-nearly-sorted": ("records sorted that are nearly in order", (1_000_000, 25), (1000, 90_000)),
    "map-add": ("a map, keys added", (1_000_000, 40), (1000, 65_000)),
    "map-find": ("a map, keys found", (1_000_000, 90), (1000, 150_000)),
    "map-miss": ("a map, keys not found", (1_000_000, 120), (1000, 150_000)),
    "map-remove": ("a map, keys taken out", (1_000_000, 20), (1000, 30_000)),
    "map-loop": ("a map gone over", (1_000_000, 2000), (1000, 2_000_000)),
    "map-count": ("a map, how often each key is met", (1_000_000, 35), (1000, 125_000)),
    "map-add-texts": ("a map, texts added as keys", (1_000_000, 18), (1000, 10_000)),
    "map-find-texts": ("a map, texts found", (1_000_000, 50), (1000, 35_000)),
    "set-add": ("a set, items added, half of them there", (1_000_000, 40), (1000, 45_000)),
    "text-write": ("a text put together of small ones", (1_000_000, 100), (1000, 100_000)),
    "text-join": ("three texts made into a new one", (1_000_000, 70), (1000, 25_000)),
    "text-find": ("a word searched for in a text", (1_000_000, 1000), (1000, 1_000_000)),
    "text-split": ("a text split at its commas", (1_000_000, 50), (1000, 55_000)),
    "text-replace": ("a word replaced in a text", (1_000_000, 80), (1000, 190_000)),
    "text-upper": ("a text in upper case", (1_000_000, 110), (1000, 125_000)),
    "text-characters": ("a text, its characters gone over", (1_000_000, 100), (1000, 140_000)),
    "text-to-number": ("numbers read from texts", (1_000_000, 90), (1000, 20_000)),
    "text-from-number": ("numbers written as texts", (1_000_000, 30), (1000, 55_000)),
    "text-compare": ("texts compared", (1_000_000, 300), (1000, 90_000)),
    "owner-new": ("values on the heap, one owner each", (1_000_000, 40), (1000, 50_000)),
    "shared-new": ("values on the heap that may be shared", (1_000_000, 35), (1000, 40_000)),
    "shared-share": ("a shared value given one more owner", (1_000_000, 250), (1000, 220_000)),
}


def core_cases(which):
    return [(row[0], [operation, *map(str, row[which])], None) for operation, row in CORE_OPERATIONS.items()]


# The operations of `tasks`: name -> (what the tables call it, COUNT and ROUNDS measured, those of the second input, and
# those it is checked with). What COUNT is differs, and is said above each operation in `trials/tasks/sg`: how many
# tasks, how much room in a channel. The second input is the other end of the same thing: few tasks in place of many, or
# many in place of few. The rounds are such that SG took about 0.4 s when the trial was written (choice 4094), and are
# never changed for a result. The second input of `lock-when` was room for 1 until 24 December 2026: it was run while SG was
# being mended, which a second input never is, so another that had not been run took its place (choice 4113). That of `group`,
# 1000 tasks until the same day, went the same way (choice 4115), and so did those of the channels and of `timeout`, room for 1
# and 1000 tasks (choice 4123); `timeout` had 400 pairs then until 25 December (choice 4138). On that day `start-many`, 1000 tasks
# until then, `group` with 2000, `when-any` with 10 and `timeout` with 10,000 pairs got theirs (choice 4331). `await-when` was added that day, after its two programs in SG and Go had been timed; its rounds
# are those of `lock-when` (choice 4132). `lock-work` was added on 25 December, after two builds of SG had been timed on a program
# like it, and before any program of Go or Rust had (choice 4139).
TASKS_OPERATIONS = {
    "run": ("work given to another thread and waited for", (1, 20_000), (1000, 20), [(50, 2)]),
    "run-all": ("pieces of a millisecond on every core", (1000, 5), (100, 45), [(4, 2)]),
    "start-many": ("tasks alive at once", (1_000_000, 1), (10_000, 80), [(1000, 2)]),
    "tree": ("tasks that start ten tasks each", (1_000_000, 9), (1000, 8500), [(1, 1), (1000, 2)]),
    "call": ("an async function that never waits", (1_000_000, 450), (1000, 450_000), [(100, 3)]),
    "group": ("tasks of which a thousand run at once", (1_000_000, 2), (10_000, 65), [(5000, 2)]),
    "when-any": ("the first of many tasks to end", (1000, 850), (3, 500_000), [(100, 2)]),
    "ping-pong": ("two tasks that ask and answer", (1, 2_500_000), (400, 25_000), [(1, 1000), (10, 100)]),
    "stream": ("numbers through a channel", (100, 10_000_000), (3, 6_000_000), [(100, 10_000), (1, 1000)]),
    "many-senders": ("many tasks that send to one", (16, 150_000), (400, 5000), [(16, 1000)]),
    "workers": ("tasks that take work from one channel", (16, 2_500_000), (400, 2_000_000), [(16, 10_000)]),
    "select": ("the first of two channels to have something", (100, 2_500_000), (3, 1_500_000), [(100, 10_000), (1, 1000)]),
    "delay-many": ("tasks that wait two seconds at once", (1_000_000, 1), (10_000, 1), [(1000, 1)]),
    "delay-short": ("a millisecond waited, again and again", (1, 300), (1000, 250), [(10, 20)]),
    "timeout": ("answers waited for with a limit of time", (1, 850_000), (3000, 280), [(3, 200)]),
    "cancel": ("tasks that wait an hour, cancelled", (100_000, 20), (100, 15_000), [(1000, 2)]),
    "lock-alone": ("a lock nobody else wants", (1000, 85_000), (1, 85_000_000), [(100, 7)]),
    "lock-shared": ("a lock many tasks want", (16, 2_500_000), (2, 30_000_000), [(16, 1000)]),
    "lock-work": ("a lock taken between pieces of work", (4, 1_000_000), (64, 62_500), [(4, 200), (64, 100)]),
    "lock-map": ("a map under a lock, many tasks", (16, 650_000), (2, 9_500_000), [(16, 1000)]),
    "atomic-shared": ("an atomic number many tasks add to", (16, 550_000), (2, 60_000_000), [(16, 1000)]),
    "lock-when": ("a queue under a lock, waited for", (100, 10_000_000), (2, 2_000_000), [(100, 10_000), (1, 1000)]),
    "await-when": ("a queue under a lock, waited for by tasks", (100, 10_000_000), (5000, 10_000_000), [(100, 10_000), (1, 1000)]),
}


def tasks_cases(which):
    return [(row[0], [operation, *map(str, row[which])], None) for operation, row in TASKS_OPERATIONS.items()]


# The programs of the public benchmark (choice 4060): name -> (the arguments it is checked with, those it is
# measured with, the second ones). They are the site's own; its largest are measured, but where they run for
# more than a few seconds or less than a tenth of one. The second one of `coro-prime-sieve` is not the site's: the 1000
# it has there was run while SG was being mended (choice 4115).
PUBLIC_PROGRAMS = {
    "binarytrees": (["6", "10"], ["18"], ["15"]),
    "coro-prime-sieve": (["1", "100"], ["4000"], ["8000"]),
    "fannkuch-redux": (["7", "9"], ["10"], ["11"]),
    "fasta": (["1000", "25000"], ["2500000"], ["250000"]),
    "http-server": (["10", "50"], ["3000"], ["500"]),
    "knucleotide": (["{dna-25000}"], ["{dna-2500000}"], ["{dna-250000}"]),
    "json-serde": (["sample 10", "canada 3"], ["canada 15"], ["sample 5000"]),
    "lru": (["10 1000", "77 7777", "100 10000"], ["1000 3000000"], ["100 500000"]),
    "mandelbrot": (["1", "200"], ["5000"], ["1000"]),
    "nbody": (["1000", "10000"], ["5000000"], ["500000"]),
    "nsieve": (["4", "5"], ["12"], ["10"]),
    "regex-redux": (["{dna-25000}"], ["{dna-2500000}"], ["{dna-250000}"]),
    "spectral-norm": (["100"], ["4000"], ["2000"]),
}


def public_cases(program):
    """Go may join a multiplication and the addition after it into one step, rounded once, where the processor has
    it, as Arm's do: a few points of `mandelbrot` fall on the other side there, so its picture is not held."""
    kind = ["fused"] if program == "mandelbrot" else []
    return {part: [(words.strip("{}"), words.split(), None, *kind) for words in inputs]
            for part, inputs in zip(("check", "measure", "closing"), PUBLIC_PROGRAMS[program])}


# The command line of `std/command_line` as people write one: letters put together, values behind `=`, behind the letter and in the
# next word, words between the options, and a `--` after which nothing is an option.
USUAL_LINE = ["-vfn", "--level=9", "-o", "out.zip", "zip", "src", "-xa*.tmp", "--exclude", "*.log", "notes.txt", "--", "-odd.txt", "-"]

# The month `std/report` adds up, from its first moment to that of the next.
NOVEMBER = ("2026-11-01T00:00:00Z", "2026-12-01T00:00:00Z")

# Each trial: the cases that are only checked (small, or the ways it fails), and those that are
# also measured. A case is (name, arguments, file given as the input or None). `{text}` and
# `{small}` stand for the inputs.
# `closing`, where a trial has it, is the second input of each case that is measured, of another size or another
# shape, run with `--closing` alone and not while SG is mended (choice 4062).
TRIALS_CASES = {
    "core": {
        "check": [
            *((f"{name}, {count} items, {rounds} times", [name, str(count), str(rounds)], None)
              for name in CORE_OPERATIONS for count, rounds in ((2, 1), (1000, 3))),
            ("a small log", ["summary", "{small}"], None),
            ("a small log of long paths", ["summary", "{small-core-paths}"], None),
            ("lines that are not of a log", ["summary", "{readme}"], None),
            ("an empty log", ["summary", "{empty}"], None),
            ("10,000 rows", ["page", "{small-core-csv}"], None),
            ("1,000 rows of long notes", ["page", "{small-core-notes}"], None),
            ("rows that are wrong", ["page", "{core-bad-csv}"], None),
            ("no rows", ["page", "{empty}"], None),
            ("a missing file", ["summary", "missing.log"], None),
            ("an operation there is not", ["list-paint", "1000", "1"], None),
            ("no items", ["list-add", "0", "1"], None),
            ("no command", [], None),
        ],
        "measure": [
            *core_cases(1),
            ("a log of 1 GB summed up", ["summary", "{core-log}"], None),
            ("6,000,000 rows of CSV into HTML", ["page", "{core-csv}"], None),
        ],
        "closing": [
            *core_cases(2),
            ("a log of 1 GB with 2,000,000 long paths", ["summary", "{core-paths}"], None),
            ("250,000 rows of long notes into HTML", ["page", "{core-notes}"], None),
        ],
    },
    # The service asked at a steady rate is measured by `service.py`, since what is asked of it is how long its answers take.
    "tasks": {
        "check": [
            *((f"{name}, {count}, {rounds} times", [name, str(count), str(rounds)], None)
              for name, row in TASKS_OPERATIONS.items() for count, rounds in row[3]),
            ("a small log", ["summary", "{small}"], None),
            ("a small log of long paths", ["summary", "{small-core-paths}"], None),
            ("a small log of many visitors", ["summary", "{small-core-visits}"], None),
            ("lines that are not of a log", ["summary", "{readme}"], None),
            ("an empty log", ["summary", "{empty}"], None),
            ("a missing file", ["summary", "missing.log"], None),
            ("a service that gives its work away", ["service", "500", "1", "long"], None),
            ("a service that works where it runs", ["service", "500", "1", "short"], None),
            ("an operation there is not", ["paint", "1000", "1"], None),
            ("no tasks", ["run", "0", "1"], None),
            ("a service nobody asks", ["service", "0", "1", "long"], None),
            ("no command", [], None),
        ],
        "measure": [
            *tasks_cases(1),
            ("a log of 1 GB summed up on every core", ["summary", "{core-log}"], None),
        ],
        "closing": [
            *tasks_cases(2),
            ("a log of 1 GB with 3,000,000 visitors, on every core", ["summary", "{core-visits}"], None),
        ],
    },
    **{f"public/{program}": public_cases(program) for program in PUBLIC_PROGRAMS},
    "wc": {
        "check": [
            ("two files and one missing", ["{small}", "missing.txt", "{readme}"], None),
            ("the input", [], "{small}"),
            ("an empty file", ["{empty}"], None),
        ],
        "measure": [
            ("100 MB", ["{text}"], None),
            ("100 MB from the input", [], "{text}"),
        ],
    },
    "grep": {
        "check": [
            ("names and numbers", ["-n", "café", "{small}", "{readme}"], None),
            ("a missing file", ["ERROR", "{small}", "missing.txt"], None),
            ("a bad pattern", ["a(", "{small}"], None),
            ("nothing found", ["no such words here", "{small}"], None),
            ("the input, inverted", ["-v", "-c", "INFO", ], "{small}"),
            ("a bad option", ["-x", "a"], None),
        ],
        "measure": [
            ("a word, counted", ["-c", "ERROR", "{text}"], None),
            ("a word, printed with numbers", ["-n", "timeout", "{text}"], None),
            ("ignoring case", ["-c", "-i", "error"], "{text}"),
            ("an address and a method", ["-c", r"[a-z]+[0-9]+@example\.com (PUT|DELETE)", "{text}"], None),
            ("a range and Unicode", ["in [0-9]{4} ms: .*日本", "{text}"], None),
            ("inverted", ["-v", "-c", "INFO", "{text}"], None),
        ],
    },
    "jq": {
        "check": [
            ("records, compact", ["-c", ".[0:3]", "{small-records}"], None),
            ("select and an object", ["-c", ".[] | select(.active and .score > 5000) | {id, name, city: .address.city}", "{small-records}"], None),
            ("group_by", ["-c", "group_by(.address.city) | map({city: .[0].address.city, n: length, avg: (map(.score) | add / length)})", "{small-records}"], None),
            ("csv, raw", ["-r", ".[] | [.id, .name, .score] | @csv", "{small-records}"], None),
            ("a record a line", ["-c", "select((.tags | length) > 2) | .tags", "{small-lines}"], None),
            ("the input, slurped", ["-c", "-s", "map(.id) | length"], "{small-lines}"),
            ("inputs", ["-n", "-c", "reduce inputs as $r (0; . + $r.id)"], "{small-lines}"),
            ("arguments", ["-c", "--arg", "x", "late", "--argjson", "y", "[1]", "[$x, $y]"], "{jq-crlf}"),
            ("indent and sorted names", ["--indent", "3", "-S", ".[0]", "{small-records}"], None),
            ("tab", ["--tab", ".[1].address", "{small-records}"], None),
            ("-e", ["-e", ".[0].note"], "{small-records}"),
            ("a missing file", [".", "{jq-crlf}", "missing.json"], None),
            ("a filter that does not read", [".[", "{jq-crlf}"], None),
            ("an error at a value", [".a", "{jq-numbers}"], None),
            ("an error in the middle", ["-c", ".a + 1", "{jq-midstream}"], None),
            ("10,000 levels", ["-c", "[paths] | length", "{jq-deep}"], None),
            ("10,001 levels", ["-c", "length", "{jq-deeper}"], None),
            ("5,000 objects deep", ["-c", "tojson | length", "{jq-deep-objects}"], None),
            ("bad UTF-8", ["-c", "., length"], "{jq-bad-utf8}"),
            ("a high surrogate alone", ["-c", "."], "{jq-surrogate}"),
            ("a zero character", ["-c", ".", "{jq-nul}"], None),
            ("a byte order mark", ["-c", ".", "{jq-bom}"], None),
            ("lines ended with CR LF", ["-c", ".", "{jq-crlf}"], None),
            ("numbers past a double", ["-c", ".[], (map(. + 0)), sort, (.[0] < .[1])", "{jq-numbers}"], None),
            ("jq's quirks, refused", ["-c", "."], "{jq-quirks}", "quirk"),
            ("deep comparison", ["-n", "-c", "reduce range(10001) as $i (0; [.]) | [. == ., ([.] | [sort?] | length)]"], None),
        ],
        "measure": [
            ("records, written back", [".", "{records}"], None),
            ("select and an object", ["-c", ".[] | select(.active and .score > 5000) | {id, name, city: .address.city}", "{records}"], None),
            ("group_by", ["-c", "group_by(.address.city) | map({city: .[0].address.city, n: length, avg: (map(.score) | add / length)})", "{records}"], None),
            ("sort_by", ["-c", "sort_by(.balance) | .[0].id, .[-1].id", "{records}"], None),
            ("csv, raw", ["-r", ".[] | [.id, .name, .score] | @csv", "{records}"], None),
            ("counted by city", ["-c", "reduce .[] as $r ({}; .[$r.address.city] += 1)", "{records}"], None),
            ("every number added", ["-c", "[.. | numbers] | add", "{numbers}"], None),
            ("a record a line", ["-c", "select((.tags | length) > 2) | .tags", "{lines}"], None),
            ("1 GB written back", ["-c", ".", "{records-1g}"], None),
            ("ten million lines out", ["-n", "-c", "range(10000000)"], None),
            ("a text of 100 MB", ["-c", "length", "{jq-string}"], None),
            ("an object of ten million", ["-c", "length", "{jq-object}"], None),
            ("ten million sorted", ["-n", "-c", "[range(10000000)] | sort | length"], None),
            ("added to, a million times", ["-n", "-c", "reduce range(1000000) as $i ([]; . + [$i]) | length"], None),
            ("set by name, a million times", ["-n", "-c", "reduce range(1000000) as $i ({}; .[$i | tostring] = $i) | length"], None),
            ("a def a million deep", ["-n", "-c", "def f: if . < 1000000 then (. + 1 | f) + 0 else . end; 0 | f"], None),
            ("a def ten million in tail", ["-n", "-c", "def f: if . < 10000000 then . + 1 | f else . end; 0 | f"], None),
            ("nested ten million deep", ["-n", "-c", "reduce range(10000000) as $i (0; [.]) | length"], None),
        ],
    },
    # Each case runs in `{kvdir}`, made anew: `kv fresh` empty, `kv log:NAME` with the log of `{NAME}`.
    "kv": {
        "check": [
            ("the commands at their edges", ["--sync", "never", "{kvdir}"], "{kv-commands}", "kv", "fresh"),
            ("a log read back", ["{kvdir}"], "{kv-small-gets}", "kv", "log:kv-log-small"),
            ("a log cut in its last record", ["{kvdir}"], "{kv-small-gets}", "kv", "log:kv-log-cut"),
            ("a bit turned in the middle of the log", ["{kvdir}"], "{kv-small-gets}", "kv", "log:kv-log-flipped"),
            ("zeros after the last record", ["{kvdir}"], "{kv-small-gets}", "kv", "log:kv-log-zeros"),
            ("an empty log", ["{kvdir}"], "{kv-small-gets}", "kv", "log:kv-log-empty"),
            ("a log.new left by a compaction", ["{kvdir}"], "{kv-small-gets}", "kv", "leftover:kv-log-small"),
            ("a folder whose parent is missing", ["{kvdir}/no/such"], "{kv-small-gets}", "kv", "fresh"),
            ("options not known", ["--sync", "sometimes", "{kvdir}"], "{kv-small-gets}", "kv", "fresh"),
        ],
        "measure": [
            ("a million sets, never synced", ["--sync", "never", "{kvdir}"], "{kv-sets}", "kv", "fresh"),
            ("a million sets, synced each block", ["--sync", "batch", "{kvdir}"], "{kv-sets}", "kv", "fresh"),
            ("ten thousand sets, each synced", ["--sync", "always", "{kvdir}"], "{kv-sets-10k}", "kv", "fresh", "once"),
            ("a million gets, sets and deletes", ["--sync", "batch", "{kvdir}"], "{kv-mixed}", "kv", "fresh"),
            ("a value of 100 MB", ["--sync", "batch", "{kvdir}"], "{kv-big}", "kv", "fresh"),
            ("a log of 1 GB read back", ["{kvdir}"], "{kv-gets}", "kv", "log:kv-log-1g"),
            ("ten million keys read and compacted", ["{kvdir}"], "{kv-compact}", "kv", "log:kv-log-10m"),
        ],
        "closing": [
            ("a log of 1 GB read back, its values of 1 to 10,000 bytes", ["{kvdir}"], "{kv-gets-uneven}", "kv", "log:kv-log-uneven"),
        ],
    },
    # Each case runs in the folder of the inputs; `{hs:NAME}` is every file of its folder `NAME`.
    # A case marked `pool` gives `-j`, which the system's `sha256sum` does not take.
    "hashsum": {
        "check": [
            ("names to escape, an empty file, a folder, a missing one and the input",
             ["{hs:e}", "missing", "-"], str(HASHSUM_DIR / "input.txt")),
            ("the same file twice and the input twice", ["e/plain", "e/plain", "-", "-"], str(HASHSUM_DIR / "input.txt")),
            ("a name after --", ["--", "e/plain"], None),
            ("more workers than files", ["-j", "64", "{hs:e}"], None, "pool"),
            ("one worker", ["-j", "1", "{hs:c}"], None, "pool"),
            ("three workers", ["-j", "3", "{hs:c}"], None, "pool"),
            ("no workers", ["-j", "0", "e/plain"], None, "pool"),
            ("an option not known", ["-x", "e/plain"], None, "pool"),
        ],
        "measure": [
            ("20,000 files of 4 KB", ["{hs:s}"], None),
            ("16 files of 64 MB", ["{hs:l}"], None),
            ("a file of 1 GB", ["{hs:o}"], None),
            ("2,000 files of 1 KB to 16 MB", ["{hs:m}"], None),
        ] + [(f"16 files of 64 MB, -j {j}", ["-j", str(j), "{hs:l}"], None, "pool") for j in (1, 2, 4, 8, 16)]
          + [(f"2,000 files of 1 KB to 16 MB, -j {j}", ["-j", str(j), "{hs:m}"], None, "pool") for j in (1, 2, 4, 8, 16)],
    },
    # Each case runs in the folder of the GIFs; `{gif:NAME}` is `NAME.gif` there (choice 1879).
    "giftool": {
        "check": [
            ("every disposal, written again", ["{gif:every-disposal}"], None),
            ("every disposal, --unoptimize", ["--unoptimize", "{gif:every-disposal}"], None),
            ("every disposal, -O2", ["-O2", "{gif:every-disposal}"], None),
            ("sprites, -O1, turned", ["-O1", "--rotate-90", "{gif:sprites}"], None),
            ("an animation, cropped and flipped", ["--crop", "10,5+60x40", "--flip-vertical", "{gif:test-animation}"], None),
            ("tables cleared late, early and never", ["{gif:deferred-early-wide}"], None),
            ("frames past the screen, turned", ["--rotate-270", "{gif:no-global-past-the-screen}"], None),
            ("its colors, --info", ["--info", "{gif:every-disposal}", "{gif:interlaced-odd}"], None),
            ("the input, --info", ["--info"], str(GIFTOOL_DIR / "sprites.gif")),
            ("more than 256 colors on the screen", ["--unoptimize", "{gif:many-colors}"], None),
            ("cut short", ["{gif:bad-truncated}"], None),
            ("a code past its table", ["{gif:bad-code-past-table}"], None),
            ("a frame of 65,535 by 65,535", ["{gif:bad-frame-too-large}"], None),
            ("not a GIF", ["--info", "{gif:bad-not-a-gif}"], None),
            ("a crop outside the screen", ["--crop", "5000,0+1x1", "{gif:sprites}"], None),
            ("-O3", ["-O3", "{gif:sprites}"], None),
        ],
        "measure": [
            ("2,000 frames, read and written", ["{gif:animation}"], None),
            ("8192 by 8192, read and written", ["{gif:large}"], None),
            ("2,000 frames, -O2", ["-O2", "{gif:animation}"], None),
            ("300 whole frames, -O2", ["-O2", "{gif:animation-full}"], None),
            ("2,000 frames, --unoptimize", ["--unoptimize", "{gif:animation}"], None),
            ("8192 by 8192, cropped and turned", ["--crop", "100,100+6000x5000", "--rotate-90", "{gif:large}"], None),
            ("8192 by 8192, flipped", ["--flip-horizontal", "{gif:large}"], None),
            ("10,000 small GIFs, --info", ["--info", "{gif-small}"], None),
        ],
    },
    # SG against clox, the C program it mirrors, and both with the place in the code held in a
    # local variable (choices 1889, 1894); no Rust or Zig (the rule of slice 180).
    "lox": {
        "check": [
            ("closures", ["{loxp:closures}"], None),
            ("classes", ["{loxp:classes}"], None),
            ("numbers", ["{loxp:numbers}"], None),
            ("texts", ["{loxp:strings}"], None),
            ("an error at run time", ["{loxp:runtime_errors}"], None),
            ("a stack overflow", ["{loxp:recursion_overflow}"], None),
            ("errors of compiling", ["{loxp:unterminated}"], None),
            ("a missing file", ["missing.lox"], None),
            ("fib(25)", ["{lox:fib-25}"], None),
        ],
        "measure": [
            ("fib(25)", ["{lox:fib-25}"], None),
            ("fib(30)", ["{lox:fib-30}"], None),
            ("fib(35)", ["{lox:fib-35}"], None),
            ("binary_trees, depth 10", ["{lox:binary_trees-10}"], None),
            ("binary_trees, depth 12", ["{lox:binary_trees-12}"], None),
            ("binary_trees, depth 14", ["{lox:binary_trees-14}"], None),
            ("trees, depth 6", ["{lox:trees-6}"], None),
            ("trees, depth 7", ["{lox:trees-7}"], None),
            ("trees, depth 8", ["{lox:trees-8}"], None),
            ("texts, 100,000", ["{lox:strings-small}"], None),
            ("texts, 1,000,000", ["{lox:strings-medium}"], None),
            ("texts, 5,000,000", ["{lox:strings-large}"], None),
            ("objects, 20,000 five times", ["{lox:objects-small}"], None),
            ("objects, 200,000 five times", ["{lox:objects-medium}"], None),
            ("objects, 1,000,000 five times", ["{lox:objects-large}"], None),
        ] + [(name, [f"{{lox:{name}}}"], None) for name in LOX_BOOK],
    },
    "std/json": {
        "check": [
            ("records, summed", ["sum", "{small-records}"], None),
            ("records, written back", ["copy", "{small-records}"], None, "members"),
            ("a document a line", ["lines", "{small-lines}"], None),
            ("coordinates, summed", ["sum", "{small-numbers}"], None),
            ("coordinates, written back", ["copy", "{small-numbers}"], None, "members"),
            ("long texts with escapes, summed", ["sum", "{small-texts}"], None),
            ("long texts with escapes, written back", ["copy", "{small-texts}"], None, "members"),
            ("short numbers, summed", ["sum", "{small-measures}"], None),
            ("three members a line", ["lines", "{small-tiny}"], None),
            ("members looked up by name", ["get", "10", "10000"], None),
            ("one member of one looked up", ["get", "1", "1000"], None),
            ("members of 1,000 looked up by name", ["get", "1000", "10000"], None),
            ("no members", ["get", "0", "10"], None),
            ("not JSON", ["sum", "{readme}"], None),
            ("a line that is not JSON", ["lines", "{readme}"], None),
            ("a missing file", ["sum", "missing.json"], None),
            ("a wrong use", ["walk", "{small-records}"], None),
        ],
        "measure": [
            ("records, read and summed", ["sum", "{records}"], None),
            ("records, read and written back", ["copy", "{records}"], None, "members"),
            ("a document a line, each read and summed", ["lines", "{lines}"], None),
            ("coordinates, read and summed", ["sum", "{numbers}"], None),
            ("members of 10 looked up by name", ["get", "10", "12000000"], None),
        ],
        "closing": [
            ("long texts with escapes, read and summed", ["sum", "{texts}"], None),
            ("long texts with escapes, read and written back", ["copy", "{texts}"], None, "members"),
            ("three members a line, each read and summed", ["lines", "{tiny}"], None),
            ("short numbers, read and summed", ["sum", "{measures}"], None),
            ("members of 1,000 looked up by name", ["get", "1000", "8000000"], None),
        ],
    },
    "std/compression": {
        "check": [
            ("a small text, compressed", ["compress", "{small}", "{out}"], None, "gzip"),
            ("a small text, compressed at level 1", ["fast", "{small}", "{out}"], None, "gzip"),
            ("an empty file, compressed", ["compress", "{empty}", "{out}"], None, "gzip"),
            ("an empty file, compressed at level 1", ["fast", "{empty}", "{out}"], None, "gzip"),
            ("bytes that do not compress, compressed at level 1", ["fast", "{small-random}", "{out}"], None, "gzip"),
            ("zeros, compressed", ["compress", "{small-zeros}", "{out}"], None, "gzip"),
            ("small records, compressed at level 1", ["fast", "{small-records}", "{out}"], None, "gzip"),
            ("a small text, opened", ["decompress", "{small-gz}"], None),
            ("records of a small file", ["records", "{small-lines}"], None, "stderr"),
            ("answers of 16 KB", ["records", "{small-pages}"], None, "stderr"),
            ("not gzip", ["decompress", "{readme}"], None),
            ("a missing file", ["compress", "missing.txt", "{out}"], None),
            ("a wrong use", ["compress", "{small}"], None),
        ],
        "measure": [
            ("100 MB of a log, compressed", ["compress", "{text}", "{out}"], None, "gzip"),
            ("100 MB of a log, compressed at level 1", ["fast", "{text}", "{out}"], None, "gzip"),
            ("100 MB of a log, opened", ["decompress", "{text-gz}"], None),
            ("99,640 records, each compressed and opened", ["records", "{records-lines}"], None, "stderr"),
            ("100 MB that do not compress, compressed", ["compress", "{random}", "{out}"], None, "gzip"),
        ],
        "closing": [
            ("the 211 MB of Silesia, compressed", ["compress", "{silesia}", "{out}"], None, "gzip"),
            ("100 MB of records in JSON, compressed at level 1", ["fast", "{records}", "{out}"], None, "gzip"),
            ("the 211 MB of Silesia, opened", ["decompress", "{silesia-gz}"], None),
            ("6,153 answers of 16 KB, each compressed and opened", ["records", "{pages}"], None, "stderr"),
            ("100 MB of zeros, compressed", ["compress", "{zeros}", "{out}"], None, "gzip"),
        ],
    },
    "std/zip": {
        "check": [
            ("a small archive, written", ["write", "{small}", "10000", "{out}"], None, "zip"),
            ("an archive of large entries, written", ["write", "{small-access}", "600000", "{out}"], None, "zip"),
            ("an archive of nothing, written", ["write", "{empty}", "10000", "{out}"], None, "zip"),
            ("a small archive, read", ["read", "{small-parts}"], None),
            ("entries of many sizes, half of them stored, read", ["read", "{small-mixed}"], None),
            ("1,000 entries, listed", ["list", "{small-many}"], None),
            ("1,000 entries deep in folders, listed", ["list", "{small-deep}"], None),
            ("a document opened for one entry", ["open", "{document}", "3", "word/document.xml"], None),
            ("a package of 2,000 files opened for one", ["open", "{package}", "3", "package/dist/module-15/part-1503.js"], None),
            ("a workbook opened for its sheet", ["open", "{small-workbook}", "3", "xl/worksheets/sheet1.xml"], None),
            ("an entry stored in a document", ["open", "{document}", "3", "word/media/image1.jpeg"], None),
            ("no such entry", ["open", "{document}", "3", "word/none.xml"], None),
            ("one log, copied out", ["copy", "{small-one-log}", "{out}"], None, "first"),
            ("one film, copied out", ["copy", "{small-one-film}", "{out}"], None, "first"),
            ("not an archive", ["read", "{readme}"], None),
            ("a missing archive", ["list", "missing.zip"], None),
            ("a wrong use", ["read"], None),
            ("parts of no bytes", ["write", "{small}", "0", "{out}"], None),
        ],
        "measure": [
            ("100 MB in 10,001 entries, written", ["write", "{text}", "10000", "{out}"], None, "zip"),
            ("10,001 entries, read", ["read", "{parts}"], None),
            ("100,000 entries, listed", ["list", "{many}"], None),
            ("17,000 documents of 20 entries, each opened for one", ["open", "{document}", "17000", "word/document.xml"], None),
            ("100 MB of a log, copied out", ["copy", "{one-log}", "{out}"], None, "first"),
        ],
        "closing": [
            ("100 MB in 4 entries, written", ["write", "{access}", "26214400", "{out}"], None, "zip"),
            ("1,000 entries of many sizes, half of them stored, read", ["read", "{mixed}"], None),
            ("100,000 entries deep in folders, listed", ["list", "{deep}"], None),
            ("80 workbooks, each opened for a sheet of 6,000 rows", ["open", "{workbook}", "80", "xl/worksheets/sheet1.xml"], None),
            ("100 MB stored, copied out", ["copy", "{one-film}", "{out}"], None, "first"),
        ],
    },
    "std/hash": {
        "check": [
            ("a small file, SHA-256", ["sha256", "{small}", "65536"], None),
            ("a small file, SHA-384", ["sha384", "{small}", "65536"], None),
            ("a small file, SHA-512", ["sha512", "{small}", "65536"], None),
            ("a small file given 1,000 bytes at a time, SHA-256", ["sha256", "{small-bytes}", "1000"], None),
            ("a small file given 1,000 bytes at a time, SHA-384", ["sha384", "{small-bytes}", "1000"], None),
            ("a small file given a byte at a time, SHA-512", ["sha512", "{small-bytes}", "1"], None),
            ("an empty file, SHA-256", ["sha256", "{empty}", "65536"], None),
            ("an empty file, SHA-384", ["sha384", "{empty}", "65536"], None),
            ("an empty file, SHA-512", ["sha512", "{empty}", "65536"], None),
            ("1,000 hashes, chained", ["chain", "1000", "32"], None),
            ("1,001 nodes of a tree", ["chain", "1001", "64"], None),
            ("each line of a small file, signed", ["hmac", "{small}"], None),
            ("bodies of 4 KB, each signed", ["hmac", "{small-bodies}"], None),
            ("an empty file, signed", ["hmac", "{empty}"], None),
            ("a missing file", ["hmac", "missing.txt"], None),
            ("a wrong use", ["chain", "many", "32"], None),
            ("a chain of 48 bytes", ["chain", "10", "48"], None),
            ("pieces of no bytes", ["sha256", "{small}", "0"], None),
        ],
        "measure": [
            ("100 MB of a log, SHA-256", ["sha256", "{text}", "65536"], None),
            ("100 MB of a log, SHA-512", ["sha512", "{text}", "65536"], None),
            ("10,000,000 hashes, chained", ["chain", "10000000", "32"], None),
            ("921,952 lines, each signed", ["hmac", "{text}"], None),
        ],
        "closing": [
            ("100 MB given 1,000 bytes at a time, SHA-256", ["sha256", "{bytes}", "1000"], None),
            ("100 MB given 1,000 bytes at a time, SHA-384", ["sha384", "{bytes}", "1000"], None),
            ("10,000,000 nodes of a tree, each of two hashes", ["chain", "10000000", "64"], None),
            ("24,312 bodies of 4 KB, each signed", ["hmac", "{bodies}"], None),
        ],
    },
    "std/checksum": {
        "check": [
            ("a small file, CRC-32", ["crc32", "{small}", "65536"], None),
            ("a small file, Adler-32", ["adler32", "{small}", "65536"], None),
            ("a small file given 1,000 bytes at a time, CRC-32", ["crc32", "{small-bytes}", "1000"], None),
            ("a small file given a byte at a time, CRC-32", ["crc32", "{small-bytes}", "1"], None),
            ("a small file given a byte at a time, Adler-32", ["adler32", "{small-bytes}", "1"], None),
            ("2 MB of the largest byte, Adler-32", ["adler32", "{small-ones}", "65536"], None),
            ("2 MB of the largest byte given 7,777 at a time, Adler-32", ["adler32", "{small-ones}", "7777"], None),
            ("an empty file, CRC-32", ["crc32", "{empty}", "65536"], None),
            ("an empty file, Adler-32", ["adler32", "{empty}", "65536"], None),
            ("each line of a small file, CRC-32", ["lines", "{small}"], None),
            ("1,000 keys of a cache, each a CRC-32", ["lines", "{small-cache-keys}"], None),
            ("a missing file", ["crc32", "missing.txt", "65536"], None),
            ("a wrong use", ["sum", "{small}", "65536"], None),
            ("pieces of no bytes", ["crc32", "{small}", "0"], None),
        ],
        "measure": [
            ("100 MB of a log, CRC-32", ["crc32", "{text}", "65536"], None),
            ("100 MB of a log, Adler-32", ["adler32", "{text}", "65536"], None),
            ("921,952 lines, each a CRC-32", ["lines", "{text}"], None),
        ],
        "closing": [
            ("100 MB given 1,000 bytes at a time, CRC-32", ["crc32", "{bytes}", "1000"], None),
            ("100 MB of the largest byte, Adler-32", ["adler32", "{ones}", "65536"], None),
            ("10,000,000 keys of a cache, each a CRC-32", ["lines", "{cache-keys}"], None),
        ],
    },
    "std/streams": {
        "check": [
            ("2 MB, copied 64 KB at a time", ["copy", "{small}", "65536", "{out}"], None, "same"),
            ("2 MB, copied 16 bytes at a time", ["copy", "{small}", "16", "{out}"], None, "same"),
            ("2 MB, copied 1 MB at a time", ["copy", "{small-bytes}", "1000000", "{out}"], None, "same"),
            ("2 MB, copied a byte at a time", ["copy", "{small-bytes}", "1", "{out}"], None, "same"),
            ("an empty file, copied", ["copy", "{empty}", "65536", "{out}"], None, "same"),
            ("2 MB, through a reader that wraps one", ["wrap", "{small}", "1", "{out}"], None, "upper"),
            ("2 MB, through four readers in one another", ["wrap", "{small-bytes}", "4", "{out}"], None, "upper"),
            ("2 MB of memory, added up", ["memory", "{small}", "64"], None),
            ("2 MB of memory, 7 bytes at a time", ["memory", "{small-bytes}", "7"], None),
            ("an empty file, added up", ["memory", "{empty}", "64"], None),
            ("2 MB of memory, awaited", ["async", "{small}", "4096"], None),
            ("2 MB of memory, awaited 64 bytes at a time", ["async", "{small-bytes}", "64"], None),
            ("an empty file, awaited", ["async", "{empty}", "64"], None),
            ("a missing file", ["memory", "missing.txt", "64"], None),
            ("a missing file, awaited", ["async", "missing.txt", "64"], None),
            ("a wrong use", ["sum", "{small}", "64"], None),
            ("pieces of no bytes", ["memory", "{small}", "0"], None),
        ],
        "measure": [
            ("100 MB, copied 64 KB at a time", ["copy", "{text}", "65536", "{out}"], None, "same"),
            ("100 MB, copied 16 bytes at a time", ["copy", "{text}", "16", "{out}"], None, "same"),
            ("100 MB, through a reader that wraps one", ["wrap", "{text}", "1", "{out}"], None, "upper"),
            ("100 MB of memory, 64 bytes at a time", ["memory", "{text}", "64"], None),
            ("100 MB of memory, awaited 4 KB at a time", ["async", "{text}", "4096"], None),
        ],
        "closing": [
            ("100 MB, copied 1 MB at a time", ["copy", "{bytes}", "1000000", "{out}"], None, "same"),
            ("100 MB, copied a byte at a time", ["copy", "{bytes}", "1", "{out}"], None, "same"),
            ("100 MB, through four readers in one another", ["wrap", "{bytes}", "4", "{out}"], None, "upper"),
            ("100 MB of memory, 7 bytes at a time", ["memory", "{bytes}", "7"], None),
            ("100 MB of memory, awaited 64 bytes at a time", ["async", "{bytes}", "64"], None),
        ],
    },
    "std/encoding": {
        "check": [
            ("2 MB, written in Base64", ["encode", "{small-random}", "{out}"], None, "base64"),
            ("an empty file, written in Base64", ["encode", "{empty}", "{out}"], None, "base64"),
            ("2.7 MB of Base64, read back", ["decode", "{small-random-b64}", "{out}"], None, "unbase64"),
            ("each 1 KB of 2 MB, written in Base64", ["encode-lines", "{small-bytes}", "{out}"], None, "base64-lines"),
            ("an empty file, each 1 KB written in Base64", ["encode-lines", "{empty}", "{out}"], None, "base64-lines"),
            ("lines of Base64, read back", ["decode-lines", "{small-bytes-lines}", "{out}"], None, "unbase64-lines"),
            ("1,000 values, in hex and back", ["hex", "1000", "32"], None),
            ("3 values of 1 MB, in hex and back", ["hex", "3", "1000000"], None),
            ("values of 9 bytes, in hex and back", ["hex", "10", "9"], None),
            ("1,000 tokens, in Base64 for URLs and back", ["tokens", "1000", "16", "48"], None),
            ("1,000 tokens of about 1 KB, in Base64 for URLs and back", ["tokens", "1000", "768", "1280"], None),
            ("1,000 values of a form, percent-encoded and back", ["percent", "1000", "plain"], None),
            ("1,000 values past ASCII, percent-encoded and back", ["percent", "1000", "letters"], None),
            ("not Base64", ["decode", "{readme}", "{out}"], None),
            ("a line that is not Base64", ["decode-lines", "{bad-lines}", "{out}"], None),
            ("a missing file", ["encode", "missing.bin", "{out}"], None),
            ("a wrong use", ["hex", "many", "32"], None),
            ("tokens of more at the least than at the most", ["tokens", "10", "48", "16"], None),
        ],
        "measure": [
            ("100 MB, written in Base64", ["encode", "{random}", "{out}"], None, "base64"),
            ("133 MB of Base64, read back", ["decode", "{random-b64}", "{out}"], None, "unbase64"),
            ("10,000,000 values of 32 bytes, in hex and back", ["hex", "10000000", "32"], None),
            ("10,000,000 tokens, in Base64 for URLs and back", ["tokens", "10000000", "16", "48"], None),
            ("5,000,000 values of a form, percent-encoded and back", ["percent", "5000000", "plain"], None),
        ],
        "closing": [
            ("each 1 KB of 100 MB, written in a Base64 of its own", ["encode-lines", "{bytes}", "{out}"], None, "base64-lines"),
            ("97,657 lines of Base64, each read back", ["decode-lines", "{bytes-lines}", "{out}"], None, "unbase64-lines"),
            ("200 values of 1 MB, in hex and back", ["hex", "200", "1000000"], None),
            ("500,000 tokens of about 1 KB, in Base64 for URLs and back", ["tokens", "500000", "768", "1280"], None),
            ("5,000,000 values past ASCII, percent-encoded and back", ["percent", "5000000", "letters"], None),
        ],
    },
    "std/unicode": {
        "check": [
            ("the categories of a small text", ["category", "{small-unicode}"], None, "no Go"),
            ("a small text in NFD, into NFC", ["nfc", "{small-unicode-nfd}", "{out}"], None, "nfc"),
            ("a small text in NFC, into NFD", ["nfd", "{small-unicode}", "{out}"], None, "nfd"),
            ("a small text, checked to be NFC", ["check", "{small-unicode}"], None),
            ("a small text in NFD, checked to be NFC", ["check", "{small-unicode-nfd}"], None),
            ("the categories of a log", ["category", "{small}"], None, "no Go"),
            ("not UTF-8", ["category", "{small-random}"], None, "no Go"),
            ("the categories of Korean and Vietnamese", ["category", "{small-marks}"], None, "no Go"),
            ("Korean and Vietnamese in NFD, into NFC", ["nfc", "{small-marks-nfd}", "{out}"], None, "nfc"),
            ("Korean and Vietnamese in NFC, into NFD", ["nfd", "{small-marks}", "{out}"], None, "nfd"),
            ("Korean and Vietnamese, checked to be NFC", ["check", "{small-marks}"], None),
            ("the kinds of character of a small text", ["kinds", "{small-unicode}"], None),
            ("the kinds of character of words in capitals too", ["kinds", "{small-cases}"], None),
            ("the kinds of character of ASCII", ["kinds", "{small-access}"], None),
            ("a small text, looked at as a whole", ["utf8", "2000000", "3", "{small-unicode}"], None),
            ("short lines, each looked at", ["utf8", "0", "2", "{small-short}"], None),
            ("pieces of 1 KB of what is not UTF-8", ["utf8", "1000", "2", "{small-random}"], None),
            ("nothing, looked at", ["utf8", "0", "2", "{empty}"], None),
            ("a missing file", ["check", "missing.txt"], None),
            ("a wrong use", ["nfkc", "{small}", "{out}"], None),
            ("a wrong number", ["utf8", "0", "often", "{small}"], None),
        ],
        "measure": [
            ("100 MB, the category of each character", ["category", "{unicode}"], None, "no Go"),
            ("121 MB in NFD, each line into NFC", ["nfc", "{unicode-nfd}", "{out}"], None, "nfc"),
            ("100 MB in NFC, each line into NFD", ["nfd", "{unicode}", "{out}"], None, "nfd"),
            ("950,206 lines, each checked to be NFC", ["check", "{unicode}"], None),
            ("100 MB, the capitals, small letters, numbers and spaces", ["kinds", "{unicode}"], None),
            ("100 MB of bytes looked at 40 times, whether they are UTF-8", ["utf8", "100000000", "40", "{unicode}"], None),
        ],
        "closing": [
            ("100 MB of Korean and Vietnamese, the category of each character", ["category", "{marks}"], None, "no Go"),
            ("Korean and Vietnamese in NFD, each line into NFC", ["nfc", "{marks-nfd}", "{out}"], None, "nfc"),
            ("100 MB of Korean and Vietnamese in NFC, each line into NFD", ["nfd", "{marks}", "{out}"], None, "nfd"),
            ("lines of Korean and Vietnamese, each checked to be NFC", ["check", "{marks}"], None),
            ("100 MB of ASCII, the capitals, small letters, numbers and spaces", ["kinds", "{access}"], None),
            ("100 MB in texts of 40 bytes, each looked at 20 times, whether it is UTF-8", ["utf8", "0", "20", "{short}"], None),
        ],
    },
    "std/time": {
        "check": [
            ("1,000 moments, written", ["format", "1000", "mixed"], None),
            ("1,000 whole seconds, written", ["format", "1000", "whole"], None),
            ("a small file of moments, read", ["parse", "{small-time}"], None),
            ("a small file of the moments of a log, read", ["parse", "{small-log-time}"], None),
            ("1,000 moments, in the time zone", ["local", "1000", "far"], None),
            ("1,000 moments of ten years, in New York", ["local", "1000", "near"], None, "TZ=America/New_York"),
            ("the clock, read 1,000 times", ["clock", "1000", "steady"], None),
            ("the clock of the calendar, read 1,000 times", ["clock", "1000", "wall"], None),
            ("2,000 dates of HTTP, written and read", ["http-date", "2000", "good"], None),
            ("2,000 dates others may send, one in four none", ["http-date", "2000", "mixed"], None),
            ("a day there is not", ["parse", "{bad-time}"], None),
            ("not moments", ["parse", "{readme}"], None),
            ("a missing file", ["parse", "missing.txt"], None),
            ("a wrong use", ["format", "many", "mixed"], None),
            ("a wrong form", ["clock", "10", "near"], None),
        ],
        "measure": [
            ("10,000,000 moments, written in ISO 8601", ["format", "10000000", "mixed"], None),
            ("3,407,285 moments in RFC 3339, read", ["parse", "{time}"], None),
            ("1,000,000 moments, in the time zone", ["local", "1000000", "far"], None),
            ("the clock, read 10,000,000 times", ["clock", "10000000", "steady"], None),
            ("5,000,000 dates of HTTP, written and read", ["http-date", "5000000", "good"], None),
        ],
        "closing": [
            ("10,000,000 whole seconds, written in ISO 8601", ["format", "10000000", "whole"], None),
            ("100 MB of the moments of a log, read", ["parse", "{log-time}"], None),
            ("2,000,000 moments of ten years, in New York", ["local", "2000000", "near"], None, "TZ=America/New_York"),
            ("the clock of the calendar, read 20,000,000 times", ["clock", "20000000", "wall"], None),
            ("7,000,000 dates others may send, one in four none", ["http-date", "7000000", "mixed"], None),
        ],
    },
    "std/random": {
        "check": [
            ("1,000 numbers", ["numbers", "1000"], None),
            ("1,000 rounds of a die, a chance and a coin", ["mixed", "1000"], None),
            ("1,000 numbers in a range", ["range", "1000", "thousand"], None),
            ("1,000 numbers in a range past 2^62", ["range", "1000", "wide"], None),
            ("1 MB of bytes, 64 KB at a time", ["fill", "1", "65536"], None),
            ("1 MB of bytes, 16 at a time", ["fill", "1", "16"], None),
            ("1,000 numbers from 0 to 1", ["doubles", "1000"], None),
            ("1,000 points", ["pi", "1000"], None),
            ("1,000 numbers, shuffled", ["shuffle", "1000", "1"], None),
            ("1,000 decks of cards, shuffled", ["shuffle", "52", "1000"], None),
            ("one number, shuffled", ["shuffle", "1", "3"], None),
            ("10 tokens of 32 bytes", ["tokens", "10", "32"], None),
            ("10 tokens of 16 bytes", ["tokens", "10", "16"], None),
            ("1,000 codes of six digits", ["codes", "1000", "6"], None),
            ("1,000 codes of twelve digits", ["codes", "1000", "12"], None),
            ("a wrong use", ["numbers", "many"], None),
            ("codes of eight digits", ["codes", "1000", "8"], None),
        ],
        "measure": [
            ("100,000,000 numbers of 64 bits", ["numbers", "100000000"], None),
            ("100,000,000 numbers up to 1,000", ["range", "100000000", "thousand"], None),
            ("100 MB of bytes, 64 KB at a time", ["fill", "100", "65536"], None),
            ("100,000,000 numbers from 0 to 1", ["doubles", "100000000"], None),
            ("10,000,000 numbers, shuffled", ["shuffle", "10000000", "1"], None),
            ("1,000,000 tokens of 32 bytes", ["tokens", "1000000", "32"], None),
            ("1,000,000 codes of six digits", ["codes", "1000000", "6"], None),
        ],
        "closing": [
            ("50,000,000 rounds of a die, a chance and a coin", ["mixed", "50000000"], None),
            ("100,000,000 numbers in a range past 2^62", ["range", "100000000", "wide"], None),
            ("100 MB of bytes, 16 at a time", ["fill", "100", "16"], None),
            ("50,000,000 points in a square", ["pi", "50000000"], None),
            ("1,000,000 decks of cards, shuffled", ["shuffle", "52", "1000000"], None),
            ("1,000,000 tokens of 16 bytes", ["tokens", "1000000", "16"], None),
            ("1,000,000 codes of twelve digits", ["codes", "1000000", "12"], None),
        ],
    },
    "std/uuid": {
        "check": [
            ("1,000 of version 4", ["v4", "1000", "alone"], None),
            ("2,500 of version 4 in lists of 1,000", ["v4", "2500", "batches"], None),
            ("1,000 of version 7", ["v7", "1000", "alone"], None),
            ("2,500 of version 7 in lists of 1,000", ["v7", "2500", "batches"], None),
            ("1,000 written", ["write", "1000", "alone"], None),
            ("2,500 written, 1,000 in one text", ["write", "2500", "batches"], None),
            ("2,000 read", ["read", "2000", "good"], None),
            ("2,000 in capitals read, one in four no id", ["read", "2000", "mixed"], None),
            ("2,000 read, half of them wrong in their last character", ["read", "2000", "late"], None),
            ("1,000 in order", ["sort", "1000", "v4"], None),
            ("1,000 of version 7 in order", ["sort", "1000", "v7"], None),
            ("5,000 ids of 1,000 owners in order", ["sort", "5000", "owners"], None),
            ("3 in order", ["sort", "3", "v4"], None),
            ("none", ["sort", "0", "v4"], None),
            ("a wrong use", ["v5", "10", "alone"], None),
            ("a wrong form", ["read", "10", "batches"], None),
        ],
        "measure": [
            ("10,000,000 of version 4", ["v4", "10000000", "alone"], None),
            ("10,000,000 of version 7", ["v7", "10000000", "alone"], None),
            ("50,000,000 written", ["write", "50000000", "alone"], None),
            ("50,000,000 read", ["read", "50000000", "good"], None),
            ("5,000,000 in order", ["sort", "5000000", "v4"], None),
        ],
        "closing": [
            ("2,500,000 of version 4 in lists of 1,000", ["v4", "2500000", "batches"], None),
            ("10,000,000 of version 7 in lists of 1,000", ["v7", "10000000", "batches"], None),
            ("20,000,000 written, 1,000 in one text", ["write", "20000000", "batches"], None),
            ("10,000,000 read, half of them wrong in their last character", ["read", "10000000", "late"], None),
            ("10,000,000 ids of 1,000 owners in order", ["sort", "10000000", "owners"], None),
        ],
    },
    "std/url": {
        "check": [
            ("1,000 addresses", ["parse", "{small-urls}"], None),
            ("an address that is none", ["parse", "{bad-url}"], None),
            ("1,000 long addresses", ["parse", "{small-long-urls}"], None),
            ("1,000 links", ["resolve", "1000", "near"], None),
            *((f"{count} links of a page deep in folders", ["resolve", str(count), "far"], None) for count in (1, 2, 3, 4, 5, 6, 7, 8, 1000)),
            ("6,400 made", ["build", "6400", "plain"], None),
            ("6,400 made from letters past ASCII", ["build", "6400", "letters"], None),
            ("6,400 made from long values", ["build", "6400", "long"], None),
            ("a missing file", ["parse", "missing.txt"], None),
            ("a wrong use", ["build", "many", "plain"], None),
            ("a wrong form", ["build", "10", "far"], None),
        ],
        "measure": [
            ("1,000,000 addresses read", ["parse", "{urls}"], None),
            ("5,000,000 links put on a page", ["resolve", "5000000", "near"], None),
            ("5,000,000 made from values", ["build", "5000000", "plain"], None),
        ],
        "closing": [
            ("100,000 addresses of 1 to 2 KB read", ["parse", "{long-urls}"], None),
            ("2,500,000 links put on a page deep in folders", ["resolve", "2500000", "far"], None),
            ("1,000,000 made from long values", ["build", "1000000", "long"], None),
        ],
    },
    "std/decimal": {
        "check": [
            ("1,000 amounts", ["parse", "{small-amounts}", "short"], None),
            ("1,000 long amounts", ["parse", "{small-long-amounts}", "long"], None),
            ("an amount that is none", ["parse", "{bad-amount}", "short"], None),
            ("10,000 additions", ["add", "10000", "short"], None),
            ("10,000 additions of long numbers", ["add", "10000", "long"], None),
            ("10,000 additions of mixed numbers", ["add", "10000", "mixed"], None),
            ("10,000 lines of an invoice", ["invoice", "10000", "short"], None),
            ("10,000 lines of an invoice in long numbers", ["invoice", "10000", "long"], None),
            ("10,000 lines of an invoice in mixed numbers", ["invoice", "10000", "mixed"], None),
            ("10,000 divisions", ["divide", "10000", "short"], None),
            ("10,000 divisions of long numbers", ["divide", "10000", "long"], None),
            ("10,000 written", ["write", "10000", "short"], None),
            ("10,000 long numbers written", ["write", "10000", "long"], None),
            ("a wrong use", ["add", "-1", "short"], None),
            ("a wrong form", ["add", "10", "wide"], None),
            ("mixed numbers where there are none", ["divide", "10", "mixed"], None),
        ],
        "measure": [
            ("10,000,000 amounts read and added", ["parse", "{amounts}", "short"], None),
            ("100,000,000 additions", ["add", "100000000", "short"], None),
            ("20,000,000 lines of an invoice", ["invoice", "20000000", "short"], None),
            ("10,000,000 divisions", ["divide", "10000000", "short"], None),
            ("20,000,000 written", ["write", "20000000", "short"], None),
        ],
        "closing": [
            ("5,000,000 long amounts read and added", ["parse", "{long-amounts}", "long"], None),
            ("100,000,000 additions of mixed numbers", ["add", "100000000", "mixed"], None),
            ("20,000,000 lines of an invoice in mixed numbers", ["invoice", "20000000", "mixed"], None),
            ("3,000,000 divisions of long numbers", ["divide", "3000000", "long"], None),
            ("8,000,000 long numbers written", ["write", "8000000", "long"], None),
        ],
    },
    "std/regex": {
        "check": [
            ("addresses found", ["find", r"[a-z]+[0-9]+@example\.com", "{small}"], None),
            ("letters past ASCII", ["find", "[A-Z][a-zß]+öß?e", "{small}"], None),
            ("the words of many writings", ["find", r"\p{L}+", "{small-unicode}"], None),
            ("three words in any case", ["find", "(?i)güneş|straße|москва", "{small-cases}"], None),
            ("dates found", ["find", "[0-9]{2}/[A-Z][a-z]{2}/[0-9]{4}", "{small-access}"], None),
            ("a word that is not there", ["find", "deadlock", "{small-access}"], None),
            ("a bad pattern", ["find", "a(", "{small}"], None),
            ("the fields of 2 MB", ["fields", "log", "{small}"], None),
            ("the fields of 2 MB of an access log", ["fields", "access", "{small-access}"], None),
            ("a line that is none", ["fields", "log", "{readme}"], None),
            ("a log that is none", ["fields", "error", "{small}"], None),
            ("2 MB with the numbers taken away", ["replace", "{small}"], None),
            ("2 MB with nothing to take away", ["replace", "{small-access}"], None),
            ("2 MB cut at its spaces", ["split", " +", "{small}"], None),
            ("2 MB cut at its few commas", ["split", ", *", "{small-access}"], None),
            ("1,000 texts held to a pattern", ["check", "mixed", "1000"], None),
            ("1,000 texts that fail at their last letter", ["check", "late", "1000"], None),
            ("80 patterns", ["compile", "eight", "80"], None),
            ("a pattern of 200 words, three times", ["compile", "words", "3"], None),
            ("a hostile text", ["hostile", "^(a+)+$", "10000"], None),
            ("another", ["hostile", "^(.*)(.*)(.*)a$", "10000"], None),
            ("a missing file", ["split", " +", "missing.txt"], None),
            ("a wrong use", ["check", "mixed", "many"], None),
        ],
        "measure": [
            ("addresses found in 100 MB", ["find", r"[a-z]+[0-9]+@example\.com", "{text}"], None),
            ("one of three words found in 100 MB", ["find", "timeout|refused|payment", "{text}"], None),
            ("the words of 100 MB in many writings", ["find", r"\p{L}+", "{unicode}"], None),
            ("the fields of 921,952 lines", ["fields", "log", "{text}"], None),
            ("921,952 lines with the numbers taken away", ["replace", "{text}"], None),
            ("921,952 lines cut at their spaces", ["split", " +", "{text}"], None),
            ("20,000,000 texts held to a pattern", ["check", "mixed", "20000000"], None),
            ("80,000 patterns compiled", ["compile", "eight", "80000"], None),
            ("a hostile text of 10,000,000 letters", ["hostile", "^(a+)+$", "10000000"], None),
        ],
        "closing": [
            ("dates found in 100 MB of an access log", ["find", "[0-9]{2}/[A-Z][a-z]{2}/[0-9]{4}", "{access}"], None),
            ("a word that is not in 100 MB", ["find", "deadlock", "{access}"], None),
            ("three words in any case in 100 MB", ["find", "(?i)güneş|straße|москва", "{cases}"], None),
            ("the ten fields of the lines of an access log", ["fields", "access", "{access}"], None),
            ("lines with nothing to replace", ["replace", "{access}"], None),
            ("lines cut at their few commas", ["split", ", *", "{access}"], None),
            ("8,000,000 texts that fail at their last letter", ["check", "late", "8000000"], None),
            ("a pattern of 200 words compiled 10,000 times", ["compile", "words", "10000"], None),
            ("another hostile text of 10,000,000 letters", ["hostile", "^(.*)(.*)(.*)a$", "10000000"], None),
        ],
    },
    "std/json_typed": {
        "check": [
            ("records, read", ["read", "{small-records}"], None),
            ("records, written twice", ["write", "{small-records}", "2"], None),
            ("a record a line", ["lines", "{small-lines}"], None),
            ("six fields of a record a line", ["part", "{small-lines}"], None),
            ("a stream of records", ["stream", "{small-lines}"], None),
            ("lines that are not records", ["lines", "{readme}"], None),
            ("a stream that is not JSON", ["stream", "{readme}"], None),
            ("a record where an array is asked for", ["read", "{small-lines}"], None),
            ("records in an order of their own", ["read", "{small-shuffled}"], None),
            ("the same, a record a line", ["lines", "{small-shuffled-lines}"], None),
            ("long texts with escapes, written twice", ["write", "{small-texts}", "2"], None),
            ("six fields at the end of 20 KB", ["part", "{small-late}"], None),
            ("a stream of records of a megabyte", ["stream", "{small-large}"], None),
            ("orders of three items answered", ["request", "3", "1000"], None),
            ("orders of 280 items answered", ["request", "280", "100"], None),
            ("orders of no items", ["request", "0", "10"], None),
            ("a missing file", ["part", "missing.json"], None),
            ("a wrong use", ["write", "{small-records}", "often"], None),
        ],
        "measure": [
            ("100 MB of records, read", ["read", "{records}"], None),
            ("10 MB of records, written ten times", ["write", "{records-10}", "10"], None),
            ("100 MB, a record a line, each read", ["lines", "{lines}"], None),
            ("100 MB, six fields of a record a line", ["part", "{lines}"], None),
            ("a stream of 100 MB of records", ["stream", "{lines}"], None),
            ("orders of 300 bytes read and answered", ["request", "3", "250000"], None),
        ],
        "closing": [
            ("100 MB of records in an order of their own, read", ["read", "{shuffled}"], None),
            ("10 MB of long texts with escapes, written ten times", ["write", "{texts-10}", "10"], None),
            ("100 MB in an order of their own, a record a line, each read", ["lines", "{shuffled-lines}"], None),
            ("100 MB, six fields at the end of 20 KB a line", ["part", "{late}"], None),
            ("a stream of 100 MB, a megabyte a record", ["stream", "{large}"], None),
            ("orders of 20 KB read and answered", ["request", "280", "4000"], None),
        ],
    },
    "std/date": {
        "check": [
            ("2,000 days read", ["parse", "2000", "far"], None),
            ("2,000 days of 2024 to 2028 read", ["parse", "2000", "near"], None),
            ("2,000 days written", ["write", "2000", "far"], None),
            ("2,000 days of 2024 to 2028 written", ["write", "2000", "near"], None),
            ("200,000 steps of days", ["days", "200000", "far"], None),
            ("200,000 steps of days in 2024 to 2028", ["days", "200000", "near"], None),
            ("200,000 steps of months", ["months", "200000", "far"], None),
            ("200,000 steps of months in 2024 to 2028", ["months", "200000", "near"], None),
            ("200,000 times of day", ["times", "200000", "far"], None),
            ("200,000 times of day in whole seconds", ["times", "200000", "near"], None),
            ("a wrong use", ["days", "many", "far"], None),
            ("a wrong form", ["days", "10", "wide"], None),
        ],
        "measure": [
            ("50,000,000 days read", ["parse", "50000000", "far"], None),
            ("50,000,000 days written", ["write", "50000000", "far"], None),
            ("50,000,000 steps of days", ["days", "50000000", "far"], None),
            ("50,000,000 steps of months", ["months", "50000000", "far"], None),
            ("50,000,000 times of day read and moved on", ["times", "50000000", "far"], None),
        ],
        "closing": [
            ("25,000,000 days of 2024 to 2028 read", ["parse", "25000000", "near"], None),
            ("20,000,000 days of 2024 to 2028 written", ["write", "20000000", "near"], None),
            ("50,000,000 steps of days in 2024 to 2028", ["days", "50000000", "near"], None),
            ("20,000,000 steps of months in 2024 to 2028", ["months", "20000000", "near"], None),
            ("50,000,000 times of day in whole seconds read and moved on", ["times", "50000000", "near"], None),
        ],
    },
    "std/import": {
        "check": [
            ("2 MB of orders", ["{small-orders}"], None),
            ("2 MB of orders, three in ten wrong", ["{small-rough-orders}"], None),
            ("an empty file", ["{empty}"], None),
            ("lines that are no orders", ["{readme}"], None),
            ("a missing file", ["missing.ndjson"], None),
            ("a wrong use", [], None),
        ],
        "measure": [
            ("1 GB of orders read, checked and summed", ["{orders}"], None),
        ],
        "closing": [
            ("1 GB of orders with long notes, three in ten wrong", ["{rough-orders}"], None),
        ],
    },
    "std/requests": {
        "check": [
            ("2,000 orders of three items", ["2000", "3", "good"], None),
            ("2,000 orders of three items, one in four refused", ["2000", "3", "mixed"], None),
            ("500 orders of 280 items", ["500", "280", "good"], None),
            ("500 orders of 280 items, one in four refused", ["500", "280", "mixed"], None),
            ("a wrong use", ["often", "3", "good"], None),
            ("a wrong form", ["10", "3", "some"], None),
        ],
        "measure": [
            ("150,000 orders of 300 bytes answered", ["150000", "3", "good"], None),
        ],
        "closing": [
            ("7,000 orders of 20 KB, one in four refused", ["7000", "280", "mixed"], None),
        ],
    },
    "std/backup": {
        "check": [
            ("2 MB of orders in parts of 300,000 bytes", ["make", "{small-orders}", "300000", "{out}"], None, "backup"),
            ("2 MB that do not compress in parts of 64 KB", ["make", "{small-bytes}", "65536", "{out}"], None, "backup"),
            ("a file smaller than a part", ["make", "{small}", "67108864", "{out}"], None, "backup"),
            ("an empty file", ["make", "{empty}", "1000", "{out}"], None, "backup"),
            ("a backup with five damaged parts of seven", ["check", "{damaged-backup}"], None),
            ("a folder with no manifest", ["check", "missing"], None),
            ("a missing file", ["make", "missing.ndjson", "1000", "{out}"], None),
            ("parts of no bytes", ["make", "{small}", "0", "{out}"], None),
            ("a wrong use", ["check"], None),
        ],
        "measure": [
            ("1 GB of orders in 15 parts of 64 MB", ["make", "{orders}", "67108864", "{out}"], None, "backup"),
        ],
        "closing": [
            ("1 GB that does not compress in 954 parts of 1 MB", ["make", "{noise}", "1048576", "{out}"], None, "backup"),
        ],
    },
    "std/upload": {
        "check": [
            ("320 documents", ["320", "{uploads}"], None, "log"),
            ("320 documents, one in four refused", ["320", "{small-rough-uploads}"], None, "log"),
            ("no uploads", ["0", "{uploads}"], None, "log"),
            ("a missing folder", ["10", "missing"], None),
            ("a wrong use", ["often", "{uploads}"], None),
        ],
        "measure": [
            ("5,000 documents of 50 KB received and answered", ["5000", "{uploads}"], None, "log"),
        ],
        "closing": [
            ("160 documents of 2 MB, one in four refused", ["160", "{rough-uploads}"], None, "log"),
        ],
    },
    "std/files": {
        "check": [
            ("300 files, read whole", ["small", "{small-files}", "2"], None),
            ("2 files of 1 MB in many writings, read whole", ["small", "{small-large-files}", "1"], None),
            ("a file that is not there, read whole", ["small", "{small-gone-files}", "1"], None),
            ("250 files of 4 KB, written whole", ["write", "250", "4000", "{files-out}"], None, "written"),
            ("2 files of 1 MB, written whole", ["write", "2", "1000000", "{files-out}"], None, "written"),
            ("2 MB, read by its lines", ["lines", "{small}", "2"], None),
            ("1 MB of short lines, read", ["lines", "{small-short-lines}", "1"], None),
            ("an empty file, read by its lines", ["lines", "{empty}", "1"], None),
            ("a missing file, read by its lines", ["lines", "missing.txt", "1"], None),
            ("10,000 lines written", ["write-lines", "10000", "20", "{files-out}"], None, "written"),
            ("1,000 lines of 1 KB written", ["write-lines", "1000", "1000", "{files-out}"], None, "written"),
            ("the errors among the lines of the input", ["filter", "ERROR"], "{small}"),
            ("every short line of the input", ["filter", ""], "{small-short-lines}"),
            ("1,000 places of 4 KB", ["random", "{small-bytes}", "1000", "4096", "any"], None),
            ("1,000 places of 64 bytes, one behind the other", ["random", "{small-bytes}", "1000", "64", "rising"], None),
            ("300 files, copied", ["copy", "{small-files}", "{files-out}"], None, "written"),
            ("100 files from deep folders, copied", ["copy", "{small-deep-files}", "{files-out}"], None, "written"),
            ("one folder of 1,000 names", ["list", "{small-wide}/files", "2"], None),
            ("50 folders of 20 names", ["list", "{small-twenties}/files", "2"], None),
            ("100 folders and 1,000 files, walked", ["walk", "{small-project}/files", "2"], None),
            ("folders ten deep, walked", ["walk", "{small-narrow}/files", "2"], None),
            ("the sizes of 300 files", ["info", "{small-files}", "2"], None),
            ("the sizes of 300 files, half of them not there", ["info", "{small-gone-files}", "2"], None),
            ("50 folders three deep, made and deleted", ["tree", "50", "3", "{files-out}"], None, "written"),
            ("2 folders fifty deep, made and deleted", ["tree", "2", "50", "{files-out}"], None, "written"),
            ("a file of 1 KB saved 50 times", ["save", "50", "1000", "{files-out}"], None, "written"),
            ("a file of 1 MB saved 3 times", ["save", "3", "1000000", "{files-out}"], None, "written"),
            ("300 files, opened inside a root", ["root", "{small-files}", "2"], None),
            ("100 files eight deep, opened inside a root", ["root", "{small-deep-files}", "2"], None),
            ("300 files, read by 16 tasks", ["async", "{small-files}", "16", "2"], None),
            ("a file that is not there, awaited", ["async", "{small-gone-files}", "4", "1"], None),
            ("a wrong use", ["small", "{small-files}", "0"], None),
        ],
        "measure": [
            ("50,000 files of 1 to 16 KB, read whole", ["small", "{files}", "1"], None),
            ("10,000 files of 4 KB, written whole", ["write", "10000", "4000", "{files-out}"], None, "written"),
            ("1 GB of a log, read by its lines", ["lines", "{core-log}", "1"], None),
            ("10,000,000 lines written", ["write-lines", "10000000", "20", "{files-out}"], None, "written"),
            ("1 GB of a log, its errors printed", ["filter", "ERROR"], "{core-log}"),
            ("100,000 places of 4 KB in 1 GB", ["random", "{noise}", "100000", "4096", "any"], None),
            ("20 files of 10 MB, copied", ["copy", "{tens}", "{files-out}"], None, "written"),
            ("one folder of 100,000 names, 8 times", ["list", "{wide}/files", "8"], None),
            ("10,000 folders and 100,000 files, walked", ["walk", "{project}/files", "1"], None),
            ("the sizes of 50,000 files, 4 times", ["info", "{files}", "4"], None),
            ("1,000 folders three deep, made and deleted", ["tree", "1000", "3", "{files-out}"], None, "written"),
            ("a file of 1 KB saved 4,000 times", ["save", "4000", "1000", "{files-out}"], None, "written"),
            ("50,000 files, opened inside a root", ["root", "{files}", "1"], None),
            ("50,000 files, read by 64 tasks", ["async", "{files}", "64", "1"], None),
        ],
        "closing": [
            ("4 files of 50 MB in many writings, read whole", ["small", "{large-files}", "4"], None),
            ("10 files of 10 MB, written whole", ["write", "10", "10000000", "{files-out}"], None, "written"),
            ("50 MB of short lines, read", ["lines", "{short-lines}", "4"], None),
            ("300,000 lines of 1 KB written", ["write-lines", "300000", "1000", "{files-out}"], None, "written"),
            ("50 MB of short lines, every one printed", ["filter", ""], "{short-lines}"),
            ("1,000,000 places of 64 bytes, one behind the other", ["random", "{noise}", "1000000", "64", "rising"], None),
            ("5,000 files from deep folders, copied", ["copy", "{deep-files}", "{files-out}"], None, "written"),
            ("5,000 folders of 20 names", ["list", "{twenties}/files", "2"], None),
            ("8,000 files in folders ten deep, walked", ["walk", "{narrow}/files", "5"], None),
            ("the sizes of 50,000 files, half of them not there", ["info", "{gone-files}", "4"], None),
            ("60 folders a hundred deep, made and deleted", ["tree", "60", "100", "{files-out}"], None, "written"),
            ("a file of 1 MB saved 200 times", ["save", "200", "1000000", "{files-out}"], None, "written"),
            ("5,000 files eight deep, opened inside a root", ["root", "{deep-files}", "10"], None),
            ("200 files of 1 MB, read by 8 tasks", ["async", "{megabytes}", "8", "5"], None),
        ],
    },
    "std/process": {
        "check": [
            ("10 runs", ["run", "10", "0"], None),
            ("10 runs by a program that holds 100 MB", ["run", "10", "100"], None),
            ("10 outputs", ["output", "10"], None),
            ("3 outputs of 1 MB in many writings", ["output", "3", "{small-large-files}/files/0/0.txt"], None),
            ("the output of a program that fails", ["output", "1", "missing.txt"], None),
            ("100 outputs of 8 tasks", ["many", "100", "8"], None),
            ("500 outputs of 64 tasks", ["many", "500", "64"], None),
            ("4 MB read", ["read", "4"], None),
            ("2 MB of a log, read by its lines", ["lines", "{small}"], None),
            ("nothing, read by its lines", ["lines", "{empty}"], None),
            ("4 MB through a pipe", ["pipe", "4", "65536"], None),
            ("4 MB through a pipe, 4 KB at a time", ["pipe", "4", "4096"], None),
            ("nothing through a pipe", ["pipe", "0", "65536"], None),
            ("5 pipelines of three programs", ["pipeline", "5", "100"], None),
            ("4 MB through three programs", ["pipeline", "1", "4000000"], None),
            ("5 runs with a limit none of them meets", ["limit", "5", "10000", "0"], None),
            ("5 runs stopped by a limit of 20 ms", ["limit", "5", "20", "60"], None),
            ("a wrong use", ["many", "10", "0"], None),
        ],
        "measure": [
            ("2,000 runs one after another", ["run", "2000", "0"], None),
            ("2,000 outputs one after another", ["output", "2000"], None),
            ("8,000 outputs of 8 tasks", ["many", "8000", "8"], None),
            ("8 GB read from a pipe", ["read", "8192"], None),
            ("4 GB through a pipe and back", ["pipe", "4096", "65536"], None),
            ("1,000 pipelines of three programs", ["pipeline", "1000", "100"], None),
            ("2,000 runs with a limit none of them meets", ["limit", "2000", "10000", "0"], None),
        ],
        "closing": [
            ("2,000 runs by a program that holds 1 GB", ["run", "2000", "1024"], None),
            ("1,000 outputs of 1 MB in many writings", ["output", "1000", "{small-large-files}/files/0/0.txt"], None),
            ("8,000 outputs of 64 tasks", ["many", "8000", "64"], None),
            ("1 GB of a log, read by its lines from a pipe", ["lines", "{core-log}"], None),
            ("4 GB through a pipe and back, 4 KB at a time", ["pipe", "4096", "4096"], None),
            ("4 times 1 GB through three programs", ["pipeline", "4", "1000000000"], None),
            ("300 runs stopped by a limit of 10 ms", ["limit", "300", "10", "60"], None),
        ],
    },
    "std/mirror": {
        "check": [
            ("a site of 495 files, copied", ["{files-out}", "{small-site}/new", "--exclude=.git"], None, "mirror"),
            ("a site that changed, and changed back", ["{small-site}/copy", "{small-site}/new", "{small-site}/old", "--exclude=.git", "--verbose"], None, "mirror"),
            ("what would change", ["{small-site}/copy", "{small-site}/new", "--exclude=.git", "--dry-run", "--verbose"], None),
            ("4 films, one of them another", ["{small-films}/copy", "{small-films}/new", "{small-films}/old", "--verbose"], None, "mirror"),
            ("files that become folders and folders that become files", ["{turned}/copy", "{turned}/new", "{turned}/old", "--verbose"], None, "mirror"),
            ("the same twice", ["{files-out}", "{turned}/new", "{turned}/new", "--verbose"], None, "mirror"),
            ("a manifest that is none", ["{no-manifest}/copy", "{no-manifest}/old"], None),
            ("a manifest that leads out of the folder", ["{leads-out}/copy", "{leads-out}/old"], None),
            ("a missing folder", ["{no-manifest}/copy", "missing"], None),
            ("a wrong use", ["{no-manifest}/copy"], None),
        ],
        "measure": [
            ("a site of 49,500 files, two versions", ["{site}/copy", "{site}/new", "{site}/old", "--exclude=.git"], None, "mirror"),
        ],
        "closing": [
            ("40 films of 12.5 MB, one of them another, two versions", ["{films}/copy", "{films}/new", "{films}/old"], None, "mirror"),
        ],
    },
    "std/runner": {
        "check": [
            ("100 jobs of a build", ["--jobs", "8", "{small-build}/jobs.txt", "{files-out}"], None, "written"),
            ("100 jobs of a build, one at a time", ["-j1", "{small-build}/jobs.txt", "{files-out}"], None, "written"),
            ("40 suites, one in four failing", ["--jobs", "8", "{small-suite}/jobs.txt", "{files-out}"], None, "written"),
            ("40 suites, 20 lines of each that fails", ["--jobs", "8", "--tail", "20", "{small-suite}/jobs.txt", "{files-out}"], None, "written"),
            ("jobs that end in every way", ["--jobs", "3", "--timeout", "1", "{rough-jobs}/jobs.txt", "{files-out}"], None, "written"),
            ("jobs that wait for each other", ["--jobs", "2", "{round-jobs}/jobs.txt", "{files-out}"], None, "written"),
            ("a job that needs one there is not", ["--jobs", "2", "{unmet-jobs}/jobs.txt", "{files-out}"], None, "written"),
            ("two jobs of one name", ["--jobs", "2", "{twice-jobs}/jobs.txt", "{files-out}"], None, "written"),
            ("a line that is no job", ["--jobs", "2", "{no-jobs}/jobs.txt", "{files-out}"], None, "written"),
            ("no jobs", ["--jobs", "2", "{empty}", "{files-out}"], None, "written"),
            ("a missing file of jobs", ["--jobs", "2", "missing.txt", "{files-out}"], None, "written"),
            ("a wrong use", ["--jobs", "0", "{empty}", "{files-out}"], None, "written"),
        ],
        "measure": [
            ("2,000 jobs of a build, 8 at once", ["--jobs", "8", "{build}/jobs.txt", "{files-out}"], None, "written"),
        ],
        "closing": [
            ("400 suites that write 1 MB, one in four failing, 8 at once", ["--jobs", "8", "{suite}/jobs.txt", "{files-out}"], None, "written", "exit 1"),
        ],
    },
    "std/crypto": {
        "check": [
            *((f"1 MB in pieces of {size}, {cipher}", ["aead", cipher, size, "1"], None)
              for cipher in ("aes128", "aes256", "chacha20") for size in ("64", "100", "1400", "16384")),
            *((f"100 secrets, {curve}", ["agree", curve, "100"], None) for curve in ("x25519", "p256", "p384")),
            *((f"{do} 100 of {size} bytes, {way} with {key}", [do, way, size, "100", f"{{keys/{key}.pem}}"], None)
              for do in ("sign", "verify") for size in ("8", "64", "1000")
              for way, key in (("ed25519", "ed25519"), ("p256", "p256"), ("p384", "p384"), ("pss", "rsa"), ("pkcs1", "rsa"), ("pkcs1", "rsa-4096"))),
            ("100 keys of P-256", ["keys", "100", "{keys/p256.pem}"], None),
            ("101 keys of four kinds", ["keys", "101", "{keys/rsa.pem}", "{keys/ed25519.pem}", "{keys/rsa-pkcs1.pem}", "{keys/p384.pem}"], None),
            ("100 chains of sites", ["chain", "100", "{keys/chains/roots.pem}", "{keys/chains/web.txt}"], None),
            ("100 chains of RSA, some not good", ["chain", "100", "{keys/chains/roots.pem}", "{keys/chains/large.txt}"], None),
            ("a missing key", ["sign", "pss", "64", "1", "missing.pem"], None),
            ("a wrong use", ["agree", "p521", "1"], None),
            ("a message too short for its number", ["sign", "p256", "7", "1", "{keys/p256.pem}"], None),
        ],
        "measure": [
            ("4 GB in pieces of 16 KB, AES-128-GCM", ["aead", "aes128", "16384", "4096"], None),
            ("4 GB in pieces of 16 KB, AES-256-GCM", ["aead", "aes256", "16384", "4096"], None),
            ("512 MB in pieces of 16 KB, ChaCha20-Poly1305", ["aead", "chacha20", "16384", "512"], None),
            ("256 MB in pieces of 64 bytes, AES-128-GCM", ["aead", "aes128", "64", "256"], None),
            ("10,000 secrets of X25519", ["agree", "x25519", "10000"], None),
            ("2,000 secrets of P-256", ["agree", "p256", "2000"], None),
            ("50,000 signatures of Ed25519", ["sign", "ed25519", "64", "50000", "{keys/ed25519.pem}"], None),
            ("10,000 signatures of P-256", ["sign", "p256", "64", "10000", "{keys/p256.pem}"], None),
            ("2,000 signatures of P-384", ["sign", "p384", "64", "2000", "{keys/p384.pem}"], None),
            ("1,000 signatures of RSA-2048, PSS", ["sign", "pss", "64", "1000", "{keys/rsa.pem}"], None),
            ("30,000 signatures of Ed25519 checked", ["verify", "ed25519", "64", "30000", "{keys/ed25519.pem}"], None),
            ("4,000 signatures of P-256 checked", ["verify", "p256", "64", "4000", "{keys/p256.pem}"], None),
            ("2,000 signatures of P-384 checked", ["verify", "p384", "64", "2000", "{keys/p384.pem}"], None),
            ("25,000 signatures of RSA-2048 checked, PSS", ["verify", "pss", "64", "25000", "{keys/rsa.pem}"], None),
            ("5,000 keys of P-256 read", ["keys", "5000", "{keys/p256.pem}"], None),
            ("800 chains of sites checked", ["chain", "800", "{keys/chains/roots.pem}", "{keys/chains/web.txt}"], None),
        ],
        "closing": [
            ("1 GB in pieces of 1,400 bytes, AES-128-GCM", ["aead", "aes128", "1400", "1024"], None),
            ("1 GB in pieces of 1,400 bytes, AES-256-GCM", ["aead", "aes256", "1400", "1024"], None),
            ("256 MB in pieces of 1,400 bytes, ChaCha20-Poly1305", ["aead", "chacha20", "1400", "256"], None),
            ("128 MB in pieces of 100 bytes, ChaCha20-Poly1305", ["aead", "chacha20", "100", "128"], None),
            ("500 secrets of P-384", ["agree", "p384", "500"], None),
            ("30,000 signatures of Ed25519, messages of 1,000 bytes", ["sign", "ed25519", "1000", "30000", "{keys/ed25519.pem}"], None),
            ("8,000 signatures of P-256, messages of 1,000 bytes", ["sign", "p256", "1000", "8000", "{keys/p256.pem}"], None),
            ("1,500 signatures of P-384, messages of 1,000 bytes", ["sign", "p384", "1000", "1500", "{keys/p384.pem}"], None),
            ("200 signatures of RSA-4096, PKCS #1", ["sign", "pkcs1", "1000", "200", "{keys/rsa-4096.pem}"], None),
            ("20,000 signatures of Ed25519 checked, messages of 1,000 bytes", ["verify", "ed25519", "1000", "20000", "{keys/ed25519.pem}"], None),
            ("3,000 signatures of P-256 checked, messages of 1,000 bytes", ["verify", "p256", "1000", "3000", "{keys/p256.pem}"], None),
            ("1,500 signatures of P-384 checked, messages of 1,000 bytes", ["verify", "p384", "1000", "1500", "{keys/p384.pem}"], None),
            ("5,000 signatures of RSA-4096 checked, PKCS #1", ["verify", "pkcs1", "1000", "5000", "{keys/rsa-4096.pem}"], None),
            ("1,000 keys of four kinds read", ["keys", "1000", "{keys/rsa.pem}", "{keys/ed25519.pem}", "{keys/rsa-pkcs1.pem}", "{keys/p384.pem}"], None),
            ("2,000 chains of RSA checked, one in five not good", ["chain", "2000", "{keys/chains/roots.pem}", "{keys/chains/large.txt}"], None),
        ],
    },
    "std/tls": {
        "check": [
            ("100 handshakes", ["handshakes", "{keys}", "100", "1"], None),
            ("101 handshakes of 8 clients", ["handshakes", "{keys}", "101", "8"], None),
            ("101 handshakes of 8 clients, RSA", ["handshakes", "{keys/rsa}", "101", "8"], None),
            ("echo, 1 byte", ["echo", "{keys}", "1", "8", "100"], None),
            ("echo, 64 bytes", ["echo", "{keys}", "64", "8", "100"], None),
            ("echo, 100 KB", ["echo", "{keys}", "100000", "2", "20"], None),
            ("100 connections at once", ["echo", "{keys}", "64", "100", "10"], None),
            ("4 MB in pieces of 4 KB", ["stream", "{keys}", "4", "4096", "1"], None),
            ("4 MB in pieces of 1,000 bytes", ["stream", "{keys}", "4", "1000", "1"], None),
            ("4 MB in pieces of 1 MB, 5 connections at once", ["stream", "{keys}", "4", "1048576", "5"], None),
            ("100 silent connections", ["idle", "{keys}", "100", "1"], None),
            ("50 connections silent after 100,000 bytes", ["idle", "{keys}", "50", "100000"], None),
            ("50 connections silent after a request of 40,000 bytes", ["idle", "{keys}", "50", "3", "40000"], None),
            ("101 requests with no TLS", ["refused", "{keys}", "101", "4", "http"], None),
            ("101 clients of another protocol", ["refused", "{keys}", "101", "4", "protocol"], None),
            ("no certificates", ["echo", "missing", "64", "1", "1"], None),
            ("a wrong use", ["echo", "{keys}", "0", "8", "100"], None),
        ],
        "measure": [
            ("1,500 handshakes one after another", ["handshakes", "{keys}", "1500", "1"], None),
            ("4,000 handshakes of 16 clients", ["handshakes", "{keys}", "4000", "16"], None),
            ("echo, 64 bytes", ["echo", "{keys}", "64", "8", "20000"], None),
            ("echo, 16 KB", ["echo", "{keys}", "16384", "8", "20000"], None),
            ("1,000 connections at once", ["echo", "{keys}", "64", "1000", "100"], None),
            ("2 GB in pieces of 16 KB", ["stream", "{keys}", "2048", "16384", "1"], None),
            ("512 MB in pieces of 16 KB on each of 8 connections", ["stream", "{keys}", "512", "16384", "8"], None),
            ("5,000 silent connections", ["idle", "{keys}", "5000", "1"], None),
            ("10,000 requests with no TLS, 16 clients", ["refused", "{keys}", "10000", "16", "http"], None),
        ],
        "closing": [
            ("1,000 handshakes one after another, RSA", ["handshakes", "{keys/rsa}", "1000", "1"], None),
            ("2,500 handshakes of 64 clients, RSA", ["handshakes", "{keys/rsa}", "2500", "64"], None),
            ("echo, 1 byte", ["echo", "{keys}", "1", "8", "20000"], None),
            ("echo, 100 KB", ["echo", "{keys}", "100000", "8", "4000"], None),
            ("4,000 connections at once", ["echo", "{keys}", "64", "4000", "25"], None),
            ("1 GB in pieces of 1,000 bytes", ["stream", "{keys}", "1024", "1000", "1"], None),
            ("64 MB in pieces of 64 KB on each of 64 connections", ["stream", "{keys}", "64", "65536", "64"], None),
            ("1,000 connections silent after 1 MB", ["idle", "{keys}", "1000", "1000000"], None),
            ("2,000 connections silent after a request of 8 KB", ["idle", "{keys}", "2000", "64", "8192"], None),
            ("5,000 clients of another protocol, 16 at once", ["refused", "{keys}", "5000", "16", "protocol"], None),
        ],
    },
    "std/identity": {
        "check": [
            ("200 tokens of ES256, each checked 3 times", ["{keys/identity/es256.txt}", "{keys/identity/accounts.txt}", "200", "3", "0"], None),
            ("200 of ES256, one in 4 not good", ["{keys/identity/es256.txt}", "{keys/identity/accounts.txt}", "200", "3", "4"], None),
            ("200 of RS256, one in 4 not good, many roles", ["{keys/identity/rs256.txt}", "{keys/identity/many-roles.txt}", "200", "3", "4"], None),
            ("no tokens", ["{keys/identity/es256.txt}", "{keys/identity/accounts.txt}", "0", "3", "0"], None),
            ("a missing file", ["missing", "{keys/identity/accounts.txt}", "1", "1", "0"], None),
            ("a wrong use", ["{keys/identity/es256.txt}", "{keys/identity/accounts.txt}", "often", "1", "0"], None),
        ],
        "measure": [
            ("500 tokens of ES256, each checked 10 times", ["{keys/identity/es256.txt}", "{keys/identity/accounts.txt}", "500", "10", "0"], None),
        ],
        "closing": [
            ("500 of RS256 with many roles, each checked 20 times, one in 4 not good",
             ["{keys/identity/rs256.txt}", "{keys/identity/many-roles.txt}", "500", "20", "4"], None),
        ],
    },
    "std/tunnel": {
        "check": [
            ("100 visitors at once, 5 requests each", ["{keys}", "100", "100", "5", "200", "16384"], None),
            ("50 visits of 8 visitors, 1 request each", ["{keys}", "50", "8", "1", "200", "16384"], None),
            ("11 visits of 3 visitors, requests and answers of 1 byte", ["{keys}", "11", "3", "7", "1", "1"], None),
            ("4 visitors, requests and answers of 100 KB, RSA", ["{keys/rsa}", "4", "4", "5", "100000", "100000"], None),
            ("no certificates", ["missing", "1", "1", "1", "1", "1"], None),
            ("a wrong use", ["{keys}", "1", "1", "1", "0", "1"], None),
        ],
        "measure": [
            ("100 visitors at once, 400 requests each", ["{keys}", "100", "100", "400", "200", "16384"], None),
        ],
        "closing": [
            ("2,000 visits of 8 visitors, 1 request each", ["{keys}", "2000", "8", "1", "200", "16384"], None),
        ],
    },
    "std/log": {
        "check": [
            ("1,000 lines", ["lines", "1000", "short"], None, "log"),
            ("1,000 lines with the name of a browser", ["lines", "1000", "long"], None, "log"),
            ("1,000 lines that are off", ["off", "1000", "program"], None, "log"),
            ("1,000 lines of a category that is off", ["off", "1000", "category"], None, "log"),
            ("1,000 lines from four tasks", ["tasks", "1000", "4"], None, "log"),
            ("1,003 lines from 64 tasks", ["tasks", "1003", "64"], None, "log"),
            ("1,000 lines of JSON with ten fields", ["fields", "1000", "short"], None, "log"),
            ("1,000 lines of JSON with ten fields, two of them long", ["fields", "1000", "long"], None, "log"),
            ("1,000 lines of a logger with ten fields", ["context", "1000", "ten"], None, "log"),
            ("1,000 lines of a logger with two fields", ["context", "1000", "two"], None, "log"),
            ("no lines", ["lines", "0", "short"], None, "log"),
            ("a wrong use", ["lines", "many", "short"], None),
            ("a wrong way", ["fields", "10", "ten"], None),
        ],
        "measure": [
            ("1,000,000 lines", ["lines", "1000000", "short"], None, "log"),
            ("100,000,000 lines that are off", ["off", "100000000", "program"], None, "log"),
            ("1,000,000 lines from four tasks", ["tasks", "1000000", "4"], None, "log"),
            ("500,000 lines of JSON with ten fields", ["fields", "500000", "short"], None, "log"),
            ("500,000 lines of JSON of a logger with ten fields", ["context", "500000", "ten"], None, "log"),
        ],
        "closing": [
            ("1,000,000 lines with the name of a browser", ["lines", "1000000", "long"], None, "log"),
            ("100,000,000 lines of a category that is off", ["off", "100000000", "category"], None, "log"),
            ("1,000,000 lines from 64 tasks", ["tasks", "1000000", "64"], None, "log"),
            ("250,000 lines of JSON with ten fields, two of them long", ["fields", "250000", "long"], None, "log"),
            ("1,000,000 lines of JSON of a logger with two fields", ["context", "1000000", "two"], None, "log"),
        ],
    },
    "std/http_client": {
        "check": [
            ("100 calls", ["calls", "{http/small}", "100"], None, "connections 1"),
            ("100 calls, each with a new connection", ["calls", "{once/small}", "100"], None, "connections 100"),
            ("100 tasks over 10 connections", ["many", "{http/small}", "100", "20", "10"], None, "connections 10"),
            ("16 tasks over as many as they need", ["many", "{http/small}", "16", "50", "0"], None, "connections 16"),
            ("100 orders read and sent on", ["json", "{http/orders}", "{peer/orders}", "4", "25"], None, "connections 8"),
            ("100 large orders, one in four refused", ["json", "{http/rough}", "{peer/orders}", "4", "25"], None),
            ("a body written into a file", ["download", "{http/two-megabytes}", "{out}"], None, "download"),
            ("a compressed body written into a file", ["download", "{http/small-log}", "{out}"], None, "download", "opened"),
            ("2 MB sent", ["upload", "{peer/sink}", "{small}"], None, "connections 1"),
            ("20 files sent as a form", ["parts", "{peer/parts}", "{sent/pictures}", "1"], None, "connections 1"),
            ("20 tasks on one connection of HTTP/2", ["h2", "{http/small}", "20", "50"], None, "connections 1"),
            ("1 MB answers of HTTP/2", ["h2", "{http/megabyte}", "4", "5"], None, "connections 1"),
            ("calls within a limit of time", ["limit", "{http/small}", "-", "8", "50"], None, "connections 8"),
            ("calls, every other past its limit", ["limit", "{peer/quick}", "{peer/slow?ms=5000}", "8", "6"], None, "connections 32"),
            ("500 calls a second", ["rate", "{http/small}", "500", "1", "8", "{out}"], None, "rate", "connections 8"),
            ("500 calls a second over TLS", ["rate", "{https/small}", "500", "1", "8", "{out}", "{ca}"], None, "rate"),
            ("an order that is not there", ["calls", "{http/missing.txt}", "1"], None),
            ("a server that is not there", ["calls", "http://127.0.0.1:9/", "1"], None),
            ("an address that is none", ["calls", "nowhere", "1"], None),
            ("a wrong use", ["many", "{http/small}", "0", "1", "1"], None),
        ],
        "measure": [
            ("calls one after another", ["calls", "{http/small}", "100000"], None, "connections 1"),
            ("1,000 tasks over 100 connections", ["many", "{http/small}", "1000", "200", "100"], None, "connections 100"),
            ("orders of 1 KB read and sent on by 16 tasks", ["json", "{http/orders}", "{peer/orders}", "16", "4000"], None, "connections 32"),
            ("1 GB received", ["download", "{http/gigabyte}"], None, "connections 1"),
            ("a file of 1 GB sent", ["upload", "{peer/sink}", "{core-log}"], None, "connections 1"),
            ("100 tasks on one connection of HTTP/2", ["h2", "{http/small}", "100", "2000"], None, "connections 1"),
            ("64 tasks, each call within 30 s", ["limit", "{http/small}", "-", "64", "3000"], None, "connections 64"),
            ("5,000 calls a second", ["rate", "{http/small}", "5000", "4", "64", "{out}"], None, "rate", "connections 64"),
        ],
        # Of each operation another size or shape; why each is what it is is in `trials/std/network.md` (choice 4402).
        "closing": [
            ("calls, each with a new connection", ["calls", "{once/small}", "20000"], None, "connections 20000"),
            ("64 tasks over as many connections as they need", ["many", "{http/small}", "64", "3000", "0"], None, "connections 64"),
            ("orders of 20 KB read and sent on by 16 tasks, one in four refused", ["json", "{http/rough}", "{peer/orders}", "16", "2000"], None),
            ("200 MB of a log received compressed", ["download", "{http/log}"], None, "connections 1", "opened"),
            ("20 files sent as a form, 10 times", ["parts", "{peer/parts}", "{sent/pictures}", "10"], None, "connections 1"),
            ("answers of 1 MB to 10 tasks over HTTP/2", ["h2", "{http/megabyte}", "10", "100"], None, "connections 1"),
            ("64 tasks, every other call cut off after 100 ms", ["limit", "{peer/quick}", "{peer/slow?ms=5000}", "64", "40"], None),
            ("5,000 calls a second over TLS", ["rate", "{https/small}", "5000", "4", "64", "{out}", "{ca}"], None, "rate"),
        ],
    },
    "std/net": {
        "check": [
            ("echo, 64 bytes, async", ["echo", "async", "64", "8", "100"], None),
            ("echo, 64 bytes, blocking", ["echo", "blocking", "64", "8", "100"], None),
            ("echo, 64 KB, async", ["echo", "async", "65536", "2", "20"], None),
            ("echo, 64 KB, blocking", ["echo", "blocking", "65536", "2", "20"], None),
            ("100 connections at once", ["echo", "async", "64", "100", "10"], None),
            ("echo, 100 KB, async", ["echo", "async", "100000", "2", "20"], None),
            ("100 connections one after another, async", ["connect", "async", "100", "1", "1"], None),
            ("100 connections one after another, blocking", ["connect", "blocking", "100", "1", "1"], None),
            ("101 connections of 16 clients, 4 KB on each, async", ["connect", "async", "101", "16", "4096"], None),
            ("101 connections of 16 clients, 4 KB on each, blocking", ["connect", "blocking", "101", "16", "4096"], None),
            ("1 MB in pieces of 4 KB, async", ["stream", "async", "1", "4096"], None),
            ("1 MB in pieces of 64 KB, blocking", ["stream", "blocking", "1", "65536"], None),
            ("4 MB in pieces of 1,000 bytes, async", ["stream", "async", "4", "1000"], None),
            ("4 MB each way at once, async", ["both", "async", "4", "65536", "1"], None),
            ("4 MB each way at once, blocking", ["both", "blocking", "4", "65536", "1"], None),
            ("1 MB each way in pieces of 1,000 bytes, 5 connections, async", ["both", "async", "1", "1000", "5"], None),
            ("1 MB each way in pieces of 1,000 bytes, 5 connections, blocking", ["both", "blocking", "1", "1000", "5"], None),
            ("a small file in lines, async", ["lines", "async", "{small}"], None),
            ("a small file in lines, blocking", ["lines", "blocking", "{small}"], None),
            ("2 MB in lines of 10 bytes, async", ["lines", "async", "{small-tiny}"], None),
            ("2 MB in lines of 10 bytes, blocking", ["lines", "blocking", "{small-tiny}"], None),
            ("datagrams of 8 KB, async", ["udp", "async", "8192", "8", "100"], None),
            ("datagrams of 64 bytes, blocking", ["udp", "blocking", "64", "8", "100"], None),
            ("datagrams of 1,400 bytes from 64 sockets, async", ["udp", "async", "1400", "64", "20"], None),
            ("echo, each read within 30 s", ["limit", "64", "8", "101", "kept"], None),
            ("50 connections, every other read past its limit", ["limit", "64", "50", "21", "passed"], None),
            ("2 connections, 1,000 steps computed for each message", ["work", "2", "100", "1000"], None),
            ("20 connections, 50,000 steps computed for each message", ["work", "20", "10", "50000"], None),
            ("100 silent connections", ["idle", "100", "1"], None),
            ("50 connections silent after 100,000 bytes", ["idle", "50", "100000"], None),
            ("1,000 addresses", ["address", "{small-addresses}"], None),
            ("1,000 addresses, written", ["print", "{small-addresses}", "{out}"], None, "address"),
            ("1,000 lines, one in four no address", ["address", "{small-rough-addresses}"], None),
            ("1,000 lines, one in four no address, written", ["print", "{small-rough-addresses}", "{out}"], None, "address"),
            ("lines that are not addresses", ["address", "{readme}"], None),
            ("a missing file", ["address", "missing.txt"], None),
            ("a wrong use", ["echo", "now", "64", "8", "100"], None),
            ("a wrong way", ["limit", "64", "8", "100", "often"], None),
        ],
        "measure": [
            ("echo, 64 bytes, async", ["echo", "async", "64", "8", "20000"], None),
            ("echo, 64 bytes, blocking", ["echo", "blocking", "64", "8", "20000"], None),
            ("echo, 4 KB, async", ["echo", "async", "4096", "8", "20000"], None),
            ("echo, 4 KB, blocking", ["echo", "blocking", "4096", "8", "20000"], None),
            ("echo, 64 KB, async", ["echo", "async", "65536", "8", "20000"], None),
            ("echo, 64 KB, blocking", ["echo", "blocking", "65536", "8", "20000"], None),
            ("1,000 connections at once, async", ["echo", "async", "64", "1000", "100"], None),
            ("50,000 connections one after another, async", ["connect", "async", "50000", "1", "1"], None),
            ("50,000 connections one after another, blocking", ["connect", "blocking", "50000", "1", "1"], None),
            ("1 GB in pieces of 4 KB, async", ["stream", "async", "1024", "4096"], None),
            ("1 GB in pieces of 4 KB, blocking", ["stream", "blocking", "1024", "4096"], None),
            ("1 GB in pieces of 64 KB, async", ["stream", "async", "1024", "65536"], None),
            ("1 GB in pieces of 64 KB, blocking", ["stream", "blocking", "1024", "65536"], None),
            ("1 GB each way at once, async", ["both", "async", "1024", "65536", "1"], None),
            ("1 GB each way at once, blocking", ["both", "blocking", "1024", "65536", "1"], None),
            ("100 MB in lines, async", ["lines", "async", "{text}"], None),
            ("100 MB in lines, blocking", ["lines", "blocking", "{text}"], None),
            ("datagrams of 64 bytes, async", ["udp", "async", "64", "8", "25000"], None),
            ("datagrams of 64 bytes, blocking", ["udp", "blocking", "64", "8", "25000"], None),
            ("datagrams of 1 KB, async", ["udp", "async", "1024", "8", "25000"], None),
            ("datagrams of 1 KB, blocking", ["udp", "blocking", "1024", "8", "25000"], None),
            ("datagrams of 8 KB, async", ["udp", "async", "8192", "8", "25000"], None),
            ("datagrams of 8 KB, blocking", ["udp", "blocking", "8192", "8", "25000"], None),
            ("echo, 64 bytes, each read within 30 s", ["limit", "64", "8", "20000", "kept"], None),
            ("2 connections, 300,000 steps computed for each message", ["work", "2", "2000", "300000"], None),
            ("10,000 silent connections", ["idle", "10000", "1"], None),
            ("10,000,000 addresses, read and written", ["address", "{addresses}"], None),
        ],
        "closing": [
            ("echo, 1 byte, async", ["echo", "async", "1", "8", "20000"], None),
            ("echo, 1 byte, blocking", ["echo", "blocking", "1", "8", "20000"], None),
            ("echo, 100 KB, async", ["echo", "async", "100000", "8", "10000"], None),
            ("echo, 100 KB, blocking", ["echo", "blocking", "100000", "8", "10000"], None),
            ("4,000 connections at once, async", ["echo", "async", "64", "4000", "25"], None),
            ("50,000 connections of 16 clients, 4 KB on each, async", ["connect", "async", "50000", "16", "4096"], None),
            ("50,000 connections of 16 clients, 4 KB on each, blocking", ["connect", "blocking", "50000", "16", "4096"], None),
            ("1 GB in pieces of 1,000 bytes, async", ["stream", "async", "1024", "1000"], None),
            ("1 GB in pieces of 1,000 bytes, blocking", ["stream", "blocking", "1024", "1000"], None),
            ("2 MB each way in pieces of 1,000 bytes on each of 64 connections, async", ["both", "async", "2", "1000", "64"], None),
            ("2 MB each way in pieces of 1,000 bytes on each of 64 connections, blocking", ["both", "blocking", "2", "1000", "64"], None),
            ("100 MB in lines of 10 bytes, async", ["lines", "async", "{tiny}"], None),
            ("100 MB in lines of 10 bytes, blocking", ["lines", "blocking", "{tiny}"], None),
            ("datagrams of 1,400 bytes from 64 sockets, async", ["udp", "async", "1400", "64", "3000"], None),
            ("datagrams of 1,400 bytes from 64 sockets, blocking", ["udp", "blocking", "1400", "64", "3000"], None),
            ("1,000 connections, every other read past its limit", ["limit", "64", "1000", "200", "passed"], None),
            ("64 connections, 30,000 steps computed for each message", ["work", "64", "500", "30000"], None),
            ("1,000 connections silent after 1 MB", ["idle", "1000", "1000000"], None),
            ("10,000,000 lines, one in four no address", ["address", "{rough-addresses}"], None),
        ],
    },
    # The first inputs have the tables and the sizes of go-sqlite-bench, asked more often where that is over in milliseconds; each second one has another
    # shape. Why each is what it is is in `trials/std/database.md` (choice 4503).
    "std/sql": {
        "check": [
            ("the SQLite each is linked with", ["library"], None),
            ("1,000 users put in", ["insert", "{files-out}", "1000"], None, "database db-users-1000"),
            ("1,000 users read 3 times", ["users", "{db-users-1000}", "3"], None),
            ("one user read 100 times", ["users", "{db-users-1}", "100"], None),
            ("1,000 rows of 12 columns put in", ["insert-wide", "{files-out}", "1000"], None, "database db-wide-1000"),
            ("1,000 rows of 12 columns read twice", ["wide", "{db-wide-1000}", "2"], None),
            ("5 users put in, each with its articles and comments", ["insert-posts", "{files-out}", "5", "3", "4", "plain"], None, "database db-posts-5-3-4-plain"),
            ("the same with text past ASCII", ["insert-posts", "{files-out}", "5", "3", "4", "other"], None, "database db-posts-5-3-4-other"),
            ("5 users looked up with all that is theirs", ["posts", "{db-posts-5-3-4-other}", "5", "3"], None),
            ("a tree put in", ["insert-tree", "{files-out}", "4", "3", "5"], None, "database db-tree-4-3-5"),
            ("a tree read twice", ["tree", "{db-tree-4-3-5}", "2"], None),
            ("a tree read twice into one struct a row", ["typed", "{db-tree-4-3-5}", "2"], None),
            ("300 texts that differ, 3 times", ["statements", "{db-users-1000}", "300", "3"], None),
            ("10 users with addresses of 50 KB", ["users", "{db-large-10-50000}", "2"], None),
            ("40 runs of 2 MB, none kept", ["blobs", "{db-blobs-40-2000000}", "1"], None, "within 40 MB"),
            # SQLite's copy of a value and the program's take 48 MB, and a third, the value of the row before, 24 more (choice 4722). Go's library makes each anew and leaves
            # it to the collector, which lets several gather.
            ("4 runs of 25 MB, none kept", ["blobs", "{db-blobs-4-25000000}", "1"], None, "within 62 MB", "no Go"),
            # A connection that kept what it read last would hold 10 MB, and the 40 of them 400. Go's program takes up to some 130, most of it garbage.
            ("40 connections that each read 10 MB and stay open", ["held", "{db-blobs-1-10000000}", "40"], None, "within 256 MB"),
            ("4 tasks read at once", ["together", "{db-users-1000}", "4"], None),
            ("4 tasks read beside one that writes", ["beside", "{files-out}", "4", "20", "100"], None, "copied db-wal-1000"),
            ("a file with nothing in it", ["users", "{empty}", "1"], None),
            ("a file that is no database", ["users", "{small}", "1"], None),
            ("a file that has the tables", ["insert", "{db-users-1000}", "10"], None),
            ("a folder that is not there", ["insert", "missing/folder/out.db", "10"], None),
            ("a wrong use", ["users", "{db-users-1000}", "often"], None),
            ("a wrong way", ["insert-posts", "{files-out}", "5", "3", "4", "long"], None),
        ],
        "measure": [
            ("1,000,000 users put in", ["insert", "{files-out}", "1000000"], None, "database db-users-1000000"),
            ("1,000,000 users read into a list, 5 times", ["users", "{db-users-1000000}", "5"], None),
            ("2,000 users put in one by one, each with 20 articles of 20 comments", ["insert-posts", "{files-out}", "2000", "20", "20", "plain"], None,
             "database db-posts-2000-20-20-plain"),
            ("100 users looked up with all that is theirs, 20 times", ["posts", "{db-posts-100-20-20-plain}", "100", "20"], None),
            ("200 users, 20,000 articles and 400,000 comments put in", ["insert-tree", "{files-out}", "200", "100", "20"], None, "database db-tree-200-100-20"),
            ("all of them read by one join, 5 times", ["tree", "{db-tree-200-100-20}", "5"], None),
            ("10 users read 200,000 times", ["users", "{db-users-10}", "200000"], None),
            ("100 users read 20,000 times", ["users", "{db-users-100}", "20000"], None),
            ("1,000 users read 2,000 times", ["users", "{db-users-1000}", "2000"], None),
            ("10,000 users with addresses of 50 KB, 8 times", ["users", "{db-large-10000-50000}", "8"], None),
            ("10,000 users with addresses of 100 KB, 4 times", ["users", "{db-large-10000-100000}", "4"], None),
            ("10,000 users with addresses of 200 KB, twice", ["users", "{db-large-10000-200000}", "2"], None),
            ("1,000,000 users read by each of 2 tasks", ["together", "{db-users-1000000}", "2"], None),
            ("1,000,000 users read by each of 4 tasks", ["together", "{db-users-1000000}", "4"], None),
            ("1,000,000 users read by each of 8 tasks", ["together", "{db-users-1000000}", "8"], None),
        ],
        "closing": [
            ("200,000 rows of 12 columns put in, half of what may be null", ["insert-wide", "{files-out}", "200000"], None, "database db-wide-200000"),
            ("those rows read one after another, 5 times", ["wide", "{db-wide-200000}", "5"], None, "within 40 MB"),
            ("5,000 users put in one by one, each with 5 articles of 20 comments, past ASCII", ["insert-posts", "{files-out}", "5000", "5", "20", "other"], None,
             "database db-posts-5000-5-20-other"),
            ("1,000 users looked up with all that is theirs, 10 times", ["posts", "{db-posts-1000-5-20-other}", "1000", "10"], None),
            ("the join of 400,000 rows, each into one struct, 5 times", ["typed", "{db-tree-200-100-20}", "5"], None),
            ("one user read 1,000,000 times", ["users", "{db-users-1}", "1000000"], None),
            ("300 texts that differ, 1,000 times", ["statements", "{db-users-1000}", "300", "1000"], None),
            # Each of the 4 times reads 1,000 MB. Go's program holds up to 131 of them at once, so the bound is 256 for every language.
            ("100 runs of 10 MB, 4 times, none kept", ["blobs", "{db-blobs-100-10000000}", "4"], None, "within 256 MB"),
            ("8 tasks read 200,000 users 5 times beside one that writes 5,000 times", ["beside", "{files-out}", "8", "5", "5000"], None, "copied db-wal-200000"),
        ],
    },
    # PostgreSQL over one connection: `one` is TechEmpower's and `transfer` is `pgbench`'s, and each second input has another shape. Why each is what it is is in `trials/std/database.md` (choice 4505).
    "std/postgres": {
        "check": [
            ("the server each asks", ["server", "{pg/numbers-10000}"], None),
            ("one row 1,000 times", ["one", "{pg/numbers-10000}", "1000"], None),
            ("7 texts that differ, 20 times", ["statements", "{pg/numbers-10000}", "7", "20"], None),
            ("600 texts that differ, twice", ["statements", "{pg/numbers-10000}", "600", "2"], None),
            ("1,000 rows of 5 columns twice", ["rows", "{pg/events-1000}", "2"], None),
            ("1,000 rows of 10 kinds twice", ["wide", "{pg/entries-1000}", "2"], None),
            ("100 rows into structs 10 times", ["typed", "{pg/products-100}", "10"], None),
            ("one row of 40 columns 10 times", ["broad", "{pg/products-100}", "10"], None),
            ("1,000 rows put in", ["insert", "{pg/changed}", "1000"], None, "changes empty", "as events-1000"),
            ("100 rows put in, each in a transaction", ["insert-each", "{pg/changed}", "100"], None, "changes empty"),
            ("1,000 rows put in, 300 in a trip", ["batch", "{pg/changed}", "1000", "300"], None, "changes empty", "as events-1000", "beside", "no Go database/sql", "no Rust sqlx"),
            ("50 trips of mixed commands", ["mixed", "{pg/changed}", "50"], None, "changes accounts-2", "no Go database/sql", "no Rust sqlx"),
            ("100 transactions of pgbench", ["transfer", "{pg/changed}", "100"], None, "changes accounts-2"),
            ("4 tasks with 50 of them each, serializable", ["conflicts", "{pg/changed}", "4", "50"], None, "changes accounts-2"),
            ("30 texts of 1 MB", ["texts", "{pg/texts-20-1000000}", "30"], None),
            ("150 documents of 20 KB", ["documents", "{pg/documents-100}", "150"], None),
            ("one row 1,000 times, each command with a limit", ["limit", "{pg/numbers-10000}", "1000"], None),
            ("10 commands cut, and what is asked after", ["cut", "{pg/numbers-10000}", "10"], None, "no Rust sqlx"),
            ("a table that is not there", ["one", "{pg/events-1000}", "10"], None),
            ("a row that is there", ["insert", "{pg/changed}", "10"], None, "changes events-1000", "as events-1000"),
            ("a server that is not there", ["one", "postgres://sg@127.0.0.1:1/none?sslmode=disable", "10"], None),
            ("a wrong use", ["one", "{pg/numbers-10000}", "often"], None),
            ("a wrong command", ["two", "{pg/numbers-10000}", "10"], None),
        ],
        "measure": [
            ("one row by its key, 100,000 times", ["one", "{pg/numbers-10000}", "100000"], None),
            ("1,000,000 rows of 5 columns, 10 times, none kept", ["rows", "{pg/events-1000000}", "10"], None, "within 40 MB"),
            ("100 rows into a list of structs, 20,000 times", ["typed", "{pg/products-100}", "20000"], None),
            ("100,000 rows put in, a command each", ["insert", "{pg/changed}", "100000"], None, "changes empty", "as events-100000"),
            ("1,000,000 rows put in, 1,000 commands in a trip", ["batch", "{pg/changed}", "1000000", "1000"], None, "changes empty", "as events-1000000", "beside",
             "no Go database/sql", "no Rust sqlx"),
            ("20,000 transactions of pgbench", ["transfer", "{pg/changed}", "20000"], None, "changes accounts-10"),
            ("10,000 texts of 1 MB", ["texts", "{pg/texts-200-1000000}", "10000"], None, "within 40 MB"),
            ("one row 100,000 times, each command with a limit", ["limit", "{pg/numbers-10000}", "100000"], None),
        ],
        "closing": [
            ("300 texts that differ, 300 times", ["statements", "{pg/numbers-10000}", "300", "300"], None),
            ("600 texts that differ, 150 times", ["statements", "{pg/numbers-10000}", "600", "150"], None),
            ("1,000,000 rows of 10 kinds, half of what may be null, 3 times", ["wide", "{pg/entries-1000000}", "3"], None, "within 40 MB"),
            ("one row of 40 columns into a struct, 100,000 times", ["broad", "{pg/products-100}", "100000"], None),
            ("100,000 rows put in, each in a transaction, its number given back", ["insert-each", "{pg/changed}", "100000"], None, "changes empty"),
            ("20,000 trips of ten commands of six kinds", ["mixed", "{pg/changed}", "20000"], None, "changes accounts-10", "no Go database/sql", "no Rust sqlx"),
            ("8 tasks with 2,000 transactions each, serializable", ["conflicts", "{pg/changed}", "8", "2000"], None, "changes accounts-10"),
            ("50,000 documents of 20 KB into structs", ["documents", "{pg/documents-100}", "50000"], None),
            ("200 commands cut after 20 ms, and what is asked after", ["cut", "{pg/numbers-10000}", "200"], None, "no Rust sqlx"),
        ],
    },
    "std/load": {
        "check": [
            ("2 MB of orders", ["{pg/changed}", "{small-sales}"], None, "changes intake", "loaded"),
            ("2 MB of orders, one in ten wrong", ["{pg/changed}", "{small-rough-sales}"], None, "changes intake", "loaded"),
            ("the same orders again", ["{pg/changed}", "{small-sales}"], None, "changes loaded-small-sales", "loaded again"),
            ("no orders", ["{pg/changed}", "{empty}"], None, "changes intake"),
            ("a file that is not there", ["{pg/changed}", "nothing.csv"], None, "changes intake"),
            ("a server that is not there", ["postgres://sg@127.0.0.1:1/none?sslmode=disable", "{small-sales}"], None),
            ("a wrong use", ["{small-sales}"], None),
        ],
        "measure": [
            ("250 MB of orders read, checked and put in", ["{pg/changed}", "{sales}"], None, "changes intake", "loaded", "within 40 MB"),
        ],
        "closing": [
            ("250 MB of orders with long notes, one in ten wrong", ["{pg/changed}", "{rough-sales}"], None, "changes intake", "loaded", "within 40 MB"),
        ],
    },
    "std/report": {
        "check": [
            ("10,000 sales of 300 customers", ["{pg/ledger-10000-300}", *NOVEMBER, "{out}"], None, "report"),
            ("10,000 sales of 20,000 customers", ["{pg/ledger-10000-20000}", *NOVEMBER, "{out}"], None, "report"),
            ("one day of them", ["{pg/ledger-10000-300}", "2026-11-30T00:00:00Z", NOVEMBER[1], "{out}"], None, "report"),
            # The first sale is at the moment this month ends, and is none of it.
            ("a month with no sales", ["{pg/ledger-10000-300}", "2026-10-01T00:00:00Z", NOVEMBER[0], "{out}"], None, "report"),
            ("a server that is not there", ["postgres://sg@127.0.0.1:1/none?sslmode=disable", *NOVEMBER, "{out}"], None),
            ("a wrong use", ["{pg/ledger-10000-300}", "yesterday", "today", "{out}"], None),
        ],
        "measure": [
            ("5,000,000 sales of 20,000 customers", ["{pg/ledger-5000000-20000}", *NOVEMBER, "{out}"], None, "report", "within 40 MB"),
        ],
        "closing": [
            ("5,000,000 sales of 500,000 customers", ["{pg/ledger-5000000-500000}", *NOVEMBER, "{out}"], None, "report"),
        ],
    },
    "std/pool": {
        "check": [
            ("one task, 1,000 rows", ["single", "{pg/numbers-10000}", "1000"], None, "connections 1"),
            ("one task, 100 owners that change a setting", ["changed", "{pg/numbers-10000}", "100"], None, "connections 1"),
            ("50 tasks, 5 connections, 2,000 rows", ["many", "{pg/numbers-10000}", "50", "5", "2000"], None, "connections 5"),
            ("50 tasks, 3 connections, 500 transactions", ["transactions", "{pg/changed}", "50", "3", "500"], None, "changes numbers-10000", "connections 3"),
            ("500 tasks at once, 5 connections", ["burst", "{pg/numbers-10000}", "500", "5", "{out}"], None, "burst", "connections 5"),
            ("2,000 tasks at once, 5 connections, a second to wait", ["burst", "{pg/numbers-10000}", "2000", "5", "{out}"], None, "burst", "connections 5"),
            ("500 tasks at once, 5 connections, one in ten gives up", ["leaving", "{pg/numbers-10000}", "500", "5", "{out}"], None, "burst", "connections 5"),
            ("500 rows a second", ["rate", "{pg/numbers-10000}", "500", "1", "5", "{out}"], None, "rate", "connections 5"),
            ("100 rows a second, one in ten slow", ["slow", "{pg/numbers-10000}", "100", "1", "5", "{out}"], None, "rate", "connections 5"),
            ("20 connections given back", ["idle", "{pg/numbers-10000}", "20"], None, "connections 20"),
            # What a connection read last is not held while it waits in the pool (4707): libpq keeps its buffer, 10 MB of it.
            ("10 connections that each read a text of 10 MB", ["fat", "{pg/texts-1-10000000}", "10"], None, "connections 10", "within 190 MB"),
            ("a table that is not there", ["single", "{pg/events-1000}", "10"], None),
            # `sqlx` asks for 30 s whether the server is there now.
            ("a server that is not there", ["single", "postgres://sg@127.0.0.1:1/none?sslmode=disable", "10"], None, "no Rust sqlx"),
            ("a wrong use", ["single", "{pg/numbers-10000}", "often"], None),
            ("a wrong command", ["double", "{pg/numbers-10000}", "10"], None),
        ],
        "measure": [
            ("one task, a row by its key 100,000 times", ["single", "{pg/numbers-10000}", "100000"], None, "connections 1"),
            ("1,000 tasks, 20 connections, 200,000 rows", ["many", "{pg/numbers-10000}", "1000", "20", "200000"], None, "connections 20", "capacity"),
            ("10,000 tasks at once, 20 connections, a second to wait", ["burst", "{pg/numbers-10000}", "10000", "20", "{out}"], None, "burst", "connections 20"),
            ("a steady rate, 40% of what the slowest does", ["rate", "{pg/numbers-10000}", "{rate/40}", "5", "20", "{out}"], None, "rate", "connections 20"),
            ("a steady rate, 70% of what the slowest does", ["rate", "{pg/numbers-10000}", "{rate/70}", "5", "20", "{out}"], None, "rate", "connections 20"),
            ("100 connections given back", ["idle", "{pg/numbers-10000}", "100"], None, "connections 100"),
        ],
        "closing": [
            ("one task, 50,000 owners that change a setting", ["changed", "{pg/numbers-10000}", "50000"], None, "connections 1"),
            ("1,000 tasks, 5 connections, 50,000 transactions of three commands", ["transactions", "{pg/changed}", "1000", "5", "50000"], None,
             "changes numbers-10000", "connections 5"),
            ("10,000 tasks at once, 20 connections, one in ten gives up after 50 ms", ["leaving", "{pg/numbers-10000}", "10000", "20", "{out}"], None, "burst", "connections 20"),
            ("1,000 rows a second, one command in ten taking 100 ms", ["slow", "{pg/numbers-10000}", "1000", "5", "20", "{out}"], None, "rate", "connections 20"),
            ("100 connections that each read a text of 10 MB", ["fat", "{pg/texts-1-10000000}", "100"], None, "connections 100"),
        ],
    },
    "std/command_line": {
        "check": [
            ("flags, options and words", ["-vf", "zip", "src"], None),
            ("nothing but the words", ["tar", "docs", "--", "--not-an-option", "-"], None),
            ("an option that is not one", ["--verbos", "zip", "src"], None),
            ("a word missing", ["-v", "zip"], None),
            ("an option with no value", ["zip", "src", "--output"], None),
            ("three patterns, one of them empty", ["zip", "src", "-x", "a", "--exclude=", "-xb c"], None),
            ("the help", ["--help"], None, "own"),
        ],
        "measure": [
            ("a usual command line, 1,000 starts", USUAL_LINE, None, "1000 starts"),
            ("10,000 words, 300 starts", ["--dry-run", "zip", "src", *[f"file-{i}.txt" for i in range(10000)]], None, "300 starts"),
        ],
        "closing": [
            ("the usual command line with an option misspelled, 1,000 starts", ["--exlude" if w == "--exclude" else w for w in USUAL_LINE], None,
             "1000 starts", "refused"),
            ("10,000 patterns given one by one, 300 starts",
             ["--dry-run", "zip", "src", *[w for i in range(10000) for w in ("--exclude", f"*.{i}")]], None, "300 starts"),
        ],
    },
    "std/environment": {
        "check": [
            ("a variable there and missing", ["get", "SG_TRIAL_TEXT", "SG_TRIAL_MISSING"], None),
            # Text in SG, its bytes written as characters from U+10FF80 (1950), the bytes themselves in Go, and refused by Rust.
            ("a variable that is not UTF-8", ["get", "SG_TRIAL_BYTES"], None, "own"),
            ("one of a thousand variables", ["get", "SG_TRIAL_LONG", "SG_TRIAL_TEXT"], None, "crowded"),
            ("a variable that is not there, read", ["read", "SG_TRIAL_MISSING", "1000"], None),
            ("a wrong use", ["read", "SG_TRIAL_TEXT", "many"], None),
        ],
        "measure": [
            ("a variable read 5,000,000 times", ["read", "SG_TRIAL_TEXT", "5000000"], None),
        ],
        "closing": [
            ("a variable of 4 KB among a thousand, read 1,000,000 times", ["read", "SG_TRIAL_LONG", "1000000"], None, "crowded"),
        ],
    },
    "std/path": {
        "check": [
            ("paths a program meets", ["show", "logs/report.txt", "/report.txt", "café/日本.tar.gz", "a/b/README", "/usr/local/lib/libz.so.1"], None),
            # Go takes the `./` away where it joins.
            ("a path that begins where the program runs", ["show", "./build.sg"], None, "no Go"),
            ("names from outside", ["safe", "report.txt", "2026/çağrı/report.txt", "..a/b..c", "../report.txt", "/etc/passwd", "a/../../report.txt", "a/b/../../..",
                                    "..", ""], None),
            ("1,000 paths, a part after another", ["push", "1000", "usual"], None),
            ("1,000 paths, each part into a new text", ["join", "1000", "usual"], None),
            ("1,000 deep paths, a part after another", ["push", "1000", "deep"], None),
            ("1,000 deep paths, each part into a new text", ["join", "1000", "deep"], None),
            ("2,000 names from outside", ["inside", "2000", "usual"], None),
            ("2,000 deep names from outside", ["inside", "2000", "deep"], None),
            ("a wrong use", ["push", "all", "usual"], None),
            ("a wrong way", ["glue", "1000", "usual"], None),
        ],
        "measure": [
            ("5,000,000 paths built and taken apart", ["push", "5000000", "usual"], None),
            ("the same, each part joined into a new text", ["join", "5000000", "usual"], None),
            ("10,000,000 names from outside", ["inside", "10000000", "usual"], None),
        ],
        "closing": [
            ("1,000,000 deep paths past ASCII, built and taken apart", ["push", "1000000", "deep"], None),
            ("the same, each part joined into a new text", ["join", "1000000", "deep"], None),
            ("2,000,000 deep names from outside", ["inside", "2000000", "deep"], None),
        ],
    },
}

# Rust built once more with a feature, or another program of the same crate (`--bin`): trial -> (name of the build,
# arguments of `cargo build`).
RUST_FEATURES = {
    # The port of zlib-ng behind the gzip reqwest opens (choices 1632, 4402).
    "std/http_client": [("Rust zlib-rs", ["--features", "zlib-rs"])],
    # The hash of `hashbrown` and Microsoft's allocator, which people take together for speed (choice 4061).
    "core": [("Rust fast", ["--features", "fast"])],
    # The same, and the locks of `parking_lot` (choice 4094).
    "tasks": [("Rust fast", ["--features", "fast"])],
    # The site's program without the tree it makes of the whole list before it writes it (choice 4313).
    "public/json-serde": [("Rust direct", ["--bin", "json-serde-direct"])],
    # The site's second program, whose server is warp in place of axum (choice 4403).
    "public/http-server": [("Rust warp", ["--bin", "http-server-warp"])],
    "std/compression": [("Rust zlib-rs", ["--features", "zlib-rs"])],
    # The Adler-32 `flate2` brings along when nothing is said (choice 4317).
    "std/checksum": [("Rust simd-adler32", ["--features", "simd-adler32"])],
    # What is secret from the generator `rand` keeps for each thread, and not from the system each time (choice 4318).
    "std/random": [("Rust thread-rng", ["--features", "thread-rng"])],
    # The lines written by a thread of their own, many at once (choice 4319).
    "std/log": [("Rust appender", ["--features", "appender"])],
    # The port of zlib-ng and the thread of the log together, and for `upload` the tokens of `rand::rng()` and Microsoft's
    # allocator too (choice 4320).
    "std/backup": [("Rust fast", ["--features", "fast"])],
    "std/upload": [("Rust fast", ["--features", "fast"])],
    # The library of C and assembly rustls takes by itself, with `ring`'s calls (choice 4046).
    "std/crypto": [("Rust aws-lc-rs", ["--no-default-features", "--features", "aws-lc-rs"])],
    # Its page names the feature for a program that makes many (choice 4044).
    "std/uuid": [("Rust fast-rng", ["--features", "fast-rng"])],
    "std/unicode": [("Rust unicode-normalization", ["--features", "unicode-normalization"])],
    "std/command_line": [("Rust lexopt", ["--no-default-features", "--features", "lexopt"])],
    # The library more people take, which reads a row into a struct by its columns (choice 4505).
    "std/postgres": [("Rust sqlx", ["--no-default-features", "--features", "sqlx"])],
    # The same library, which has a pool of its own (choice 4507).
    "std/pool": [("Rust sqlx", ["--no-default-features", "--features", "sqlx"])],
    # Microsoft's allocator, and for `report` the port of zlib-ng too (choice 4510).
    "std/load": [("Rust fast", ["--features", "fast"])],
    "std/report": [("Rust fast", ["--features", "fast"])],
}

# The builds that do a case by a call SG has none for, each a program that is built already, given a word before the others: they take part in
# the cases marked `beside` alone, are shown there, and SG is not held to them (choice 4505).
BESIDE = {"std/postgres": {"Go COPY": ("Go", "--copy"), "Rust COPY": ("Rust", "--copy")}}

# The flags of the plain build of Go, where its program is not built without any: the SQLite the other two are linked with, and not the one its
# driver brings (choice 4503).
GO_PLAIN = {"std/sql": ["-tags", "libsqlite3"]}
# The trials whose Go is part C, which Go does not build for another system than its own.
GO_WITH_C = {"std/sql"}
# The modules of an example of the language that a trial takes, copied beside its program before it is built: trial -> module -> its file.
SG_MODULES = {"std/sql": {"sqlite": ROOT / "interpreter" / "examples" / "sql" / "sqlite" / "sqlite.sg"},
              **dict.fromkeys((*sorted(postgres.USED_BY), "server/sql", "server/outage"), {"postgres": ROOT / "interpreter" / "examples" / "postgres" / "postgres" / "postgres.sg"})}

# The builds of Go beside the plain one, by the flags they are built with (choice 4047).
GO_FLAGS = {# The library people take in place of Go's for a compressed answer (choices 4316, 4402).
            "std/http_client": [("Go klauspost", ["-tags", "klauspost"])],
            # The site's second program, whose server is fasthttp in place of Go's own (choice 4403).
            "public/http-server": [("Go fasthttp", ["-C", "fasthttp"])],
            "std/json": [("Go json/v2", ["-tags", "v2"])], "std/json_typed": [("Go json/v2", ["-tags", "v2"])],
            "std/import": [("Go json/v2", ["-tags", "v2"])], "std/requests": [("Go json/v2", ["-tags", "v2"])],
            # The library people take in place of Go's for speed, with the same calls (choice 4316).
            "std/compression": [("Go klauspost", ["-tags", "klauspost"])], "std/zip": [("Go klauspost", ["-tags", "klauspost"])],
            # The log people take in place of Go's for speed, with its buffer (choice 4319).
            "std/log": [("Go zap", ["-tags", "zap"])],
            # The interface of Go's library over the same driver (choice 4505), and its pool (choice 4507).
            "std/postgres": [("Go database/sql", ["-tags", "stdsql"])], "std/pool": [("Go database/sql", ["-tags", "stdsql"])],
            # The library of `std/compression` once more (choice 4510).
            "std/report": [("Go klauspost", ["-tags", "klauspost"])],
            # Both together (choice 4320).
            "std/backup": [("Go fast", ["-tags", "fast"])], "std/upload": [("Go fast", ["-tags", "fast"])]}

# The builds that differ from the plain ones in what they open a compressed body with, and in nothing else: they take part in the cases
# marked `opened` alone (choice 4402).
OPENERS = {"std/http_client": {"Go klauspost", "Rust zlib-rs"}}

# The files each build of Rust or Go leaves out of its lines, where one program holds two ways.
LEFT_OUT = {
    "std/http_client": {"Go": {"with_klauspost.go"}, "Go klauspost": {"with_std.go"}},
    "public/json-serde": {"Rust": {"json-serde-direct.rs"}, "Rust direct": {"main.rs"}},
    "public/http-server": {"Go": {"fasthttp.go"}, "Go fasthttp": {"main.go"}, "Rust": {"http-server-warp.rs"}, "Rust warp": {"main.rs"}},
    "std/json": {"Go": {"json_v2.go"}, "Go json/v2": {"json_v1.go"}},
    "std/json_typed": {"Go": {"json_v2.go"}, "Go json/v2": {"json_v1.go"}},
    "std/import": {"Go": {"json_v2.go"}, "Go json/v2": {"json_v1.go"}},
    "std/requests": {"Go": {"json_v2.go"}, "Go json/v2": {"json_v1.go"}},
    "std/compression": {"Go": {"codec_klauspost.go"}, "Go klauspost": {"codec_std.go"}},
    "std/zip": {"Go": {"codec_klauspost.go"}, "Go klauspost": {"codec_std.go"}},
    "std/checksum": {"Rust": {"with_simd.rs"}, "Rust simd-adler32": {"with_adler2.rs"}},
    "std/random": {"Rust": {"with_thread.rs"}, "Rust thread-rng": {"with_sys.rs"}},
    "std/log": {"Rust": {"with_appender.rs"}, "Rust appender": {"with_log.rs"}, "Go": {"with_zap.go"}, "Go zap": {"with_slog.go"}},
    "std/backup": {"Rust": {"with_appender.rs"}, "Rust fast": {"with_subscriber.rs"}, "Go": {"with_fast.go"}, "Go fast": {"with_std.go"}},
    "std/upload": {"Rust": {"with_fast.rs"}, "Rust fast": {"with_plain.rs"}, "Go": {"with_fast.go"}, "Go fast": {"with_std.go"}},
    "std/command_line": {"Rust": {"with_lexopt.rs"}, "Rust lexopt": {"with_clap.rs"}},
    "std/postgres": {"Go": {"with_sql.go"}, "Go database/sql": {"with_pgx.go"}, "Go COPY": {"with_sql.go"},
                     "Rust": {"with_sqlx.rs"}, "Rust sqlx": {"with_tokio.rs"}, "Rust COPY": {"with_sqlx.rs"}},
    "std/pool": {"Go": {"with_sql.go"}, "Go database/sql": {"with_pgxpool.go"}, "Rust": {"with_sqlx.rs"}, "Rust sqlx": {"with_deadpool.rs"}},
    "std/report": {"Go": {"with_klauspost.go"}, "Go klauspost": {"with_std.go"}},
}

# The trials whose programs in Go and Rust listen at a port they draw, from 20,000 to 49,999, and end in a panic (Go) or ask for ever
# (Rust) where it is taken. A connection has its own port from the system, on Linux from 32,768 on, which is taken for a minute after the
# connection has ended, and a run leaves 3,000 of them; so there the ports of connections are to begin past those that are drawn. macOS
# has 16,384 for connections and keeps them for half a minute, which a few runs use up, so there such a trial is only checked (choice 4403).
DRAWS_ITS_PORT = {"public/http-server"}
CONNECTIONS_FROM = 50000
PORTS_OF_CONNECTIONS = f"net.ipv4.ip_local_port_range={CONNECTIONS_FROM} 65535"


def without_drawn_ports(trials, named):
    """`trials` without those of `DRAWS_ITS_PORT` where the port a program draws may be one a connection still has; one that was named
    itself ends the run instead, which is told how to set the system."""
    setting = Path("/proc/sys/net/ipv4/ip_local_port_range")
    drawn = [t for t in trials if t in DRAWS_ITS_PORT]
    if not drawn or not setting.exists() or int(setting.read_text().split()[0]) >= CONNECTIONS_FROM:
        return trials
    said = (f"  {', '.join(drawn)}: its programs draw the port they listen at, and the system gives connections the same ones; run it by itself, "
            f"after `sudo sysctl -w '{PORTS_OF_CONNECTIONS}'`, or with `--linux`")
    if named & DRAWS_ITS_PORT:
        sys.exit(said)
    print(f"{said}; left out")
    return [t for t in trials if t not in DRAWS_ITS_PORT]


# The folder a trial's programs run in, where it is not the one `measure.py` runs in.
TRIAL_CWD = {"hashsum": OUT / "hashsum-inputs", "giftool": GIFTOOL_DIR, "public/json-serde": TRIALS / "public" / "json-serde"}


def fresh_copy(source, target):
    """A program copied as a new file: macOS kills one whose signed bytes were written over in
    place (the kernel keeps what it checked of the old file), with SIGKILL when it starts."""
    Path(target).unlink(missing_ok=True)
    shutil.copy(source, target)


def run(command, **kw):
    """Runs a command that must succeed, showing it when it does not."""
    result = subprocess.run(command, capture_output=True, text=True, **kw)
    if result.returncode != 0:
        sys.exit(f"failed: {' '.join(map(str, command))}\n{result.stdout}{result.stderr}")
    return result


def build_sg():
    """The compiler of the tree as it is, so that an old one left there is never what is measured; one that
    `SG_COMPILER` names is taken as it is."""
    if not os.environ.get("SG_COMPILER"):
        run(["cargo", "build", "--release"], cwd=ROOT / "interpreter")


def make_inputs():
    OUT.mkdir(parents=True, exist_ok=True)
    maker = OUT / "text"
    run([SG, "build", TRIALS / "inputs" / "text.sg", "--release", "-o", maker])
    for path, megabytes in ((text_input(), TEXT_MB), (small_input(), 2)):
        if not path.exists():
            with open(path, "wb") as f:
                subprocess.run([maker, str(megabytes), str(TEXT_SEED)], stdout=f, check=True)
    (OUT / "empty.txt").write_bytes(b"")


# How each program of the trial at hand was built, name of the build -> the command, for the numbers kept.
HOW = {}
# What people who want the last of the speed write into the profile of their crate (choice 4054).
TUNED = ["--config", 'profile.release.lto="fat"', "--config", "profile.release.codegen-units=1"]


@functools.cache
def allocator_flags():
    """What links the allocator `sg build --release` brings (choices 4067, 4077) into the C of `sg emit-c`, so
    that the checked build differs from the release build in its checks alone. The flags are those of
    `interpreter/src/allocator.rs`, and what SG puts in front of it on Linux stands there too."""
    folder = ROOT / "interpreter" / "src" / "runtime" / "mimalloc"
    made = OUT / "mimalloc.o"
    pages = ["-DMI_DEFAULT_ARENA_EAGER_COMMIT=0", "-include", folder.parent / "mimalloc_pages.h"] if sys.platform.startswith("linux") else []
    run([os.environ.get("CC") or "cc", "-std=gnu11", "-O3", "-w", "-DNDEBUG", "-DMI_BUILD_RELEASE", "-DMI_DEBUG=0", "-DMI_PROFILE=0",
         "-DMI_NO_GETENV=1", "-fvisibility=hidden", "-ffunction-sections", "-fdata-sections", "-I", folder / "include",
         "-I", folder / "src", *pages, "-c", folder / "src" / "static.c", "-o", made])
    return ["-DSG_MIMALLOC", made, "-Wl,-dead_strip" if MACOS else "-Wl,--gc-sections"]


def go_builds(trial):
    """The builds of Go of a trial: (its name, where its program lies in `trials/target`, the flags it is built with)."""
    plain = Path(trial).name
    return [(name, f"{trial}/{plain}-{name.lower().replace(' ', '-').replace('/', '-')}", flags)
            for name, flags in [("Go", GO_PLAIN.get(trial, [])), *GO_FLAGS.get(trial, [])]]


def on_linux(script, argv, programs, results, settings=(), files=None, share=None, disks=(), groups=None, volumes=()):
    """Runs `script` on Linux, in a container of the image `sg-server` (`trials/server/Containerfile`) that has the
    repository copied in, and brings the files of numbers it writes into `results`, a folder in `trials/target`, out into the
    same folder here. Go is not in the image, so its programs are built here for it: `programs` says where each lies in
    `trials/target`, the folder of its source and its flags. `settings` are those of the network of the container (`--sysctl`), `files` how many a program may have open, and `share`
    the part of the memory of the machine it may take: past it a program of ours is ended, and no other container's. `disks` are small disks in
    its memory, each the folder it is found at and its megabytes, for a trial that fills one. `volumes` are kept from one run to the next, each NAME:FOLDER. `groups` is a script of the shell for a trial that
    holds a program to some memory: the container is started as `root`, which may write to the groups of the system there (cgroup v2; the labels of
    SELinux, which forbid that to a container, are off for it), `root` runs the script with the number of the user `sg` and that of its own process,
    and the trial is started from that process as `sg`, as ever."""
    crossed = OUT / "linux-go"
    shutil.rmtree(crossed, ignore_errors=True)
    crossed.mkdir(parents=True)
    for path, folder, flags in programs:
        (crossed / path).parent.mkdir(parents=True, exist_ok=True)
        run(["go", "build", *flags, "-o", crossed / path, "."], cwd=folder, env={**os.environ, "GOOS": "linux", "CGO_ENABLED": "0"})
    (OUT / results).mkdir(parents=True, exist_ok=True)
    here = machine()
    outside = {"processor": here["machine"]["processor"], "system": here["machine"]["system"], "go": here["tools"]["go"]}
    left = " ".join(f"--exclude=./{folder}" for folder in ("interpreter/target", "trials/target", "fuzz/target", "graphify-out"))
    inner = (f"cd /src && tar --warning=no-file-changed {left} -cf - . | tar -xf - -C ~/work && cd ~/work && mkdir -p trials/target/{results} && "
             f"cp -r /go/. trials/target/ && python3 {script} {' '.join(argv)}; code=$?; "
             f"cp trials/target/{results}/*.json trials/target/{results}/*.html /results/ 2>/dev/null; cp trials/target/hung-*.txt /results/ 2>/dev/null; exit $code")
    network = [word for one in settings for word in ("--sysctl", one)] + (["--ulimit", f"nofile={files}:{files}"] if files else [])
    network += [word for folder, megabytes in disks for word in ("--tmpfs", f"{folder}:rw,size={megabytes}m,mode=1777")]
    network += [word for volume in volumes for word in ("-v", volume)]
    if share:
        there = int(subprocess.run(["podman", "info", "--format", "{{.Host.MemTotal}}"], capture_output=True, text=True, check=True).stdout)
        network += ["--memory", str(int(there * share)), "--memory-swap", str(int(there * share))]
    started = ["bash", "-c", inner]
    if groups:
        network += ["--user", "root", "--security-opt", "label=disable", "--security-opt", "unmask=/sys/fs/cgroup"]
        started = ["bash", "-c", 'sh -c "$1" sh "$(id -u sg)" $$ && exec setpriv --reuid sg --regid sg --init-groups env HOME=/home/sg bash -c "$2"', "bash", groups, inner]
    return subprocess.run(["podman", "run", "--rm", *network, "-e", f"SG_TRIAL_OUTSIDE={json.dumps(outside)}", "-v", f"{ROOT}:/src:ro",
                           "-v", f"{crossed}:/go:ro", "-v", f"{OUT / results}:/results",
                           "-v", "sg-linux-target:/home/sg/work/interpreter/target", "-v", "sg-server-cargo:/home/sg/.cargo/registry",
                           "localhost/sg-server", *started]).returncode


def with_modules(source, into, modules):
    """The folder of a program of SG copied to INTO, with the modules it takes beside it: name -> file."""
    shutil.rmtree(into, ignore_errors=True)
    shutil.copytree(source, into)
    for module, file in modules.items():
        (into / module).mkdir()
        shutil.copy(file, into / module)
    return into


def build(trial, only_sg=False, tuned=False):
    """The programs of a trial: name of the build -> path of its executable; with `only_sg`, the
    builds of SG alone, without Go, Rust and the references (choice 2298); with `tuned`, each build
    of Rust once more with `TUNED`."""
    HOW.clear()
    if not MACOS:
        # Now, and not when several cases are checked at once and each would build it.
        once()
    folder = TRIALS / trial
    out = OUT / trial
    out.mkdir(parents=True, exist_ok=True)
    # `std/json` is built as `json`.
    full = trial
    trial = Path(trial).name
    sg_source = folder / "sg" / f"{trial}.sg"
    # A trial written in several files is the folder `sg/`.
    if not sg_source.exists():
        sg_source = folder / "sg"
    if full in SG_MODULES:
        sg_source = with_modules(folder / "sg", out / "sg", SG_MODULES[full])
    sg_flags, c_flags, variables = library_of(full)
    built = {}
    built["SG"] = out / f"{trial}-sg"
    run([SG, "build", sg_source, "--release", *sg_flags, "-o", built["SG"]])
    HOW["SG"] = "sg build --release"
    built["SG checked"] = out / f"{trial}-sg-checked"
    c_file = out / f"{trial}-checked.c"
    # `emit-c` gives the C of a debug build, which counts every block it takes, to tell of a leak when it ends, and
    # so keeps to C's `malloc`. Neither is a check of arithmetic, so the count is left out (choice 4070).
    counted = "#define SG_COUNT 1\n"
    c = run([SG, "emit-c", sg_source]).stdout
    if c.count(counted) != 1:
        sys.exit("the C of `sg emit-c` no longer says `#define SG_COUNT 1` once: see how a debug build counts its blocks now")
    c_file.write_text(c.replace(counted, ""))
    hardening = ["-fstack-clash-protection"] if sys.platform.startswith("linux") else []
    allocator = allocator_flags()
    run([os.environ.get("CC") or "cc", "-std=c11", "-O3", "-ffp-contract=off", *hardening, c_file,
         "-o", built["SG checked"], *c_flags, "-lm", "-pthread", *allocator])
    HOW["SG checked"] = " ".join(["sg emit-c, then cc -std=c11 -O3 -ffp-contract=off", *hardening, "with mimalloc"])
    for name, flags in BUILD_FLAGS.get(full, {}).items():
        built[name] = built["SG"]
        BUILD_ARGS[name] = flags
        HOW[name] = " ".join(["sg build --release, run with", *flags])
    if only_sg:
        return built
    # From slice 180 on a trial is written in SG alone, without `go/` and `rust/`.
    if not (folder / "rust").exists():
        if full in REFERENCES:
            built.update(REFERENCES[full]())
        return built
    if full in GO_WITH_C and not shutil.which("go"):
        print(f"  {full}: its Go is part C and is built where it runs, and Go is not here; left out")
    elif (folder / "go").exists():
        for name, path, flags in go_builds(full):
            built[name] = OUT / path
            # Go is not in the image, so its programs were built outside for it (`on_linux`).
            if shutil.which("go") or not built[name].exists():
                run(["go", "build", *flags, "-o", built[name], "."], cwd=folder / "go", env={**os.environ, **variables})
            HOW[name] = " ".join(["go build", *flags])
    # A script that builds a crate may read every variable of the environment as text, as `aws-lc-sys`'s
    # does, and stop at `SG_TRIAL_BYTES`.
    for name, features in [("Rust", []), *RUST_FEATURES.get(full, [])]:
        for name, features in [(name, features), (f"{name} tuned", [*features, *TUNED])][:2 if tuned else 1]:
            tag = "" if name == "Rust" else "-" + name.removeprefix("Rust ").lower().replace(" ", "-")
            target = out / f"cargo{tag}"
            run(["cargo", "build", "--release", "--quiet", *features, "--target-dir", target], cwd=folder / "rust", env={**UTF8_ENVIRONMENT(), **variables})
            built[name] = out / f"{trial}-rust{tag}"
            fresh_copy(target / "release" / (features[features.index("--bin") + 1] if "--bin" in features else trial), built[name])
            HOW[name] = " ".join(["cargo build --release", *features])
    for name, (same, word) in BESIDE.get(full, {}).items():
        built[name] = built[same]
        BUILD_ARGS[name] = [word]
        HOW[name] = f"{HOW[same]}, run with {word}"
    # The tools people use, measured beside the three for reference (1810): jq itself, the output
    # every build is held to, and jaq, which is not the same algorithm and not always the same output.
    if full in REFERENCES:
        for name, path in REFERENCES[full]().items():
            built[name] = path
    return built


def jq_references():
    jaq = OUT / "jaq" / "bin" / "jaq"
    if not jaq.exists():
        run(["cargo", "install", "jaq", "--version", JAQ_VERSION, "--locked", "--root", OUT / "jaq"])
    jq = shutil.which("jq")
    version = run([jq, "--version"]).stdout.strip() if jq else ""
    if version != "jq-1.8.2":
        sys.exit(f"  jq 1.8.2 is needed for the trial of jq; found {version or 'none'}")
    # jaq 3.2.0 panics before it starts when a variable of the environment is not UTF-8 (it reads
    # them with `std::env::vars`, for `$ENV`), as `SG_TRIAL_BYTES` is; it runs without them.
    NEEDS_UTF8_ENVIRONMENT.add(str(jaq))
    return {"jq 1.8.2": Path(jq), "jaq": jaq}


# The programs run with only the variables of the environment that are UTF-8.
NEEDS_UTF8_ENVIRONMENT = set()


def UTF8_ENVIRONMENT():
    out = {}
    for name, value in os.environb.items():
        try:
            out[name.decode()] = value.decode()
        except UnicodeDecodeError:
            pass
    return out


JAQ_VERSION = "3.2.0"
def hashsum_references():
    # GNU's on Linux, the system's own on macOS, which writes a name as it is (`\`, a line's end):
    # loose, so a case with such a name is marked, not failed.
    return {"sha256sum": Path(shutil.which("sha256sum") or "sha256sum")}


def giftool_references():
    # gifsicle, the tool people use for this work (1879): another algorithm, and another encoder, so
    # it writes other bytes; its `-I` is what `--info` is held to.
    gifsicle = shutil.which("gifsicle")
    version = run([gifsicle, "--version"]).stdout.splitlines()[0] if gifsicle else ""
    if "1.99" not in version:
        sys.exit(f"  gifsicle 1.99 is needed for the trial of giftool; found {version or 'none'}")
    return {"gifsicle": Path(gifsicle)}


def lox_references():
    # clox, the program the trial mirrors, built by its own Makefile in release, and clox with the
    # change of choice 1894; both are held to the output of SG.
    sys.path.insert(0, str(TRIALS / "lox" / "tests"))
    import clox
    return {"clox": clox.build(), "clox --ip-local": clox.build_ip_local()}


REFERENCES = {"jq": jq_references, "hashsum": hashsum_references, "giftool": giftool_references, "lox": lox_references}
# A build that is the SG program run with flags of its own: name -> flags (choice 1894).
BUILD_FLAGS = {"lox": {"SG --ip-local": ["--ip-local"]}}
BUILD_ARGS = {}
# References whose output is not held to the others: their runs are measured, and a case where one
# writes another output or exit code is marked in the table.
LOOSE = {"jaq", "sha256sum", "gifsicle"}
REFERENCE_NAMES = {"jq 1.8.2", "jaq", "sha256sum", "gifsicle"}


# The programs a trial talks to, while they run (`trials/peers.py`).
PEERS = []
# The server of PostgreSQL a trial asks, while it runs (`trials/postgres.py`).
SERVERS = []
# What `{http/NAME}` gives for the names that are large (choice 4402).
PEER_FILES = {"gigabyte": lambda: core_input("core-log"), "two-megabytes": small_input, "log": lambda: other_input("long-text-gz"),
              "small-log": lambda: other_input("small-gz")}


def expand(words, trial):
    values = {
        "text": str(text_input()),
        "small": str(small_input()),
        "empty": str(OUT / "empty.txt"),
        "readme": str(ROOT / "README.md"),
        "out": str(OUT / trial / "out"),
        "files-out": str(FILES_DIR / "out"),
    }
    words = [w.format(**values) if "{" in w and "}" in w and w.strip("{}") in values else w for w in words]
    words = [str(json_input(w.strip("{}"))) if w.startswith("{") and w.strip("{}") in JSON_INPUTS else w
             for w in words]
    words = [str(OUT / "kv" / "store") + w[len("{kvdir}"):] if w.startswith("{kvdir}") else w for w in words]
    words = [str(kv_input(w.strip("{}"))) if w.startswith("{") and w.strip("{}") in KV_INPUTS else w for w in words]
    words = [str(core_input(w.strip("{}"))) if w.startswith("{") and w.strip("{}") in CORE_INPUTS else w for w in words]
    folders = {**FILES_FOLDERS, **MIRROR_FOLDERS, **JOBS_FOLDERS, **JOBS}
    words = [str(system_input(w[1:w.index("}")])) + w[w.index("}") + 1:] if w.startswith("{") and w[1:].split("}")[0] in folders else w
             for w in words]
    words = [keys_word(w) if w.startswith("{keys") else w for w in words]
    words = [str(database(w.strip("{}"))) if w.startswith("{db-") else w for w in words]
    for beside in (*PEERS, *SERVERS):
        words = [beside.word(w) for w in words]
    words = [x for w in words for x in (hashsum_words(w) if w.startswith("{hs:") else [w])]
    words = [x for w in words for x in (giftool_words(w) if w.startswith("{gif") else [w])]
    words = [x for w in words for x in (lox_words(w) if w.startswith("{lox") else [w])]
    return [str(other_input(w.strip("{}"))) if w.startswith("{") and w.strip("{}") in OTHER_INPUTS else w
            for w in words]


def make_keys(folder):
    """What `std/crypto` signs and checks with and what `std/tls` serves with, all of it by `openssl` (choices 4046, 4333):
    a key of each kind; a root with the chain and the key of `server.example.com` under it, over P-256 here and of RSA in `rsa/`;
    in `chains/` 140 roots, as many as a system trusts, with two lists of chains, each line the name a client asks for and
    the file with what the server sends; and in `identity/` the keys and the accounts of `std/identity`."""
    def openssl(*words):
        run(["openssl", *words], cwd=folder)
    def key(name, *kind):
        openssl("genpkey", *kind, "-out", f"{name}.pem")
        return f"{name}.pem"
    def curve(name):
        return "-algorithm", "EC", "-pkeyopt", f"ec_paramgen_curve:{name}"
    def rsa(bits):
        return "-algorithm", "RSA", "-pkeyopt", f"rsa_keygen_bits:{bits}"
    def root(file, name, its_key):
        openssl("req", "-x509", "-new", "-key", its_key, "-days", "3650", "-subj", f"/CN={name}", "-addext", "basicConstraints=critical,CA:TRUE",
                "-addext", "keyUsage=critical,keyCertSign", "-out", file)
        return file
    def signed(file, name, its_key, by, by_key, *extensions):
        openssl("req", "-new", "-key", its_key, "-subj", f"/CN={name}", "-out", "asked.csr")
        (folder / "extensions").write_text("\n".join(extensions) + "\n")
        openssl("x509", "-req", "-in", "asked.csr", "-CA", by, "-CAkey", by_key, "-CAcreateserial", "-days", "3650", "-extfile", "extensions",
                "-out", file)
        return file
    def server(names):
        return (f"subjectAltName={','.join(f'DNS:{name}' for name in names)}", "basicConstraints=critical,CA:FALSE",
                "keyUsage=critical,digitalSignature", "extendedKeyUsage=serverAuth")
    def between(below):
        return f"basicConstraints=critical,CA:TRUE,pathlen:{below}", "keyUsage=critical,keyCertSign", "extendedKeyUsage=serverAuth"
    def text(*files):
        return "".join((folder / file).read_text() for file in files)
    key("ed25519", "-algorithm", "ed25519")
    p256, p384, small, large = key("p256", *curve("P-256")), key("p384", *curve("P-384")), key("rsa", *rsa(2048)), key("rsa-4096", *rsa(4096))
    # The older form of a key of RSA, which many a file still has.
    openssl("rsa", "-in", small, "-traditional", "-out", "rsa-pkcs1.pem")
    (folder / "rsa").mkdir()
    for place, kind in (("", curve("P-256")), ("rsa/", rsa(2048))):
        root_key, own = key(f"{place}root-key", *kind), key(f"{place}key", *kind)
        root(f"{place}root.pem", "The root of a trial", root_key)
        signed(f"{place}chain.pem", "server.example.com", own, f"{place}root.pem", root_key, *server(["server.example.com"]))
    # As the certificates of most sites are today: the site's own over P-256, one of P-384 above it, and a root of P-384.
    chains = folder / "chains"
    chains.mkdir()
    root("chains/web-root.pem", "A root over P-384", p384)
    web_key = key("chains/web-key", *curve("P-384"))
    signed("chains/web-between.pem", "One that signs for sites", web_key, "chains/web-root.pem", p384, *between(0))
    lines = []
    for number in range(16):
        name = f"site-{number}.example.com"
        signed("chains/own.pem", name, p256, "chains/web-between.pem", web_key, *server([name, f"www.{name}"]))
        (chains / f"web-{number}.pem").write_text(text("chains/own.pem", "chains/web-between.pem"))
        lines.append(f"{name} web-{number}.pem")
    (chains / "web.txt").write_text("\n".join(lines) + "\n")
    # All of RSA, two between the server's and the root, and a certificate for a hundred names, as a company or a network of delivery has.
    # Of ten that ask, one asks for a name that is not among them, and one is shown a chain to a root nobody trusts.
    names = [f"service-{number}.example.org" for number in range(100)]
    lines = [f"{names[-1 - 11 * number]} large.pem" for number in range(8)] + ["service-100.example.org large.pem", f"{names[-1]} strange.pem"]
    for kind in ("large", "strange"):
        root(f"chains/{kind}-root.pem", f"A {kind} root of RSA", large)
        first, second = key(f"chains/{kind}-first", *rsa(2048)), key(f"chains/{kind}-second", *rsa(2048))
        signed("chains/first.pem", f"The {kind} first", first, f"chains/{kind}-root.pem", large, *between(1))
        signed("chains/second.pem", f"The {kind} second", second, "chains/first.pem", first, *between(0))
        signed("chains/own.pem", names[0], small, "chains/second.pem", second, *server(names))
        (chains / f"{kind}.pem").write_text(text("chains/own.pem", "chains/second.pem", "chains/first.pem"))
    (chains / "large.txt").write_text("\n".join(lines) + "\n")
    # The others a system trusts: two in three of RSA. Nobody signs with them, so two keys do for all.
    others = [root("chains/other.pem", f"Another root, number {number}", small if number % 3 else p384) and text("chains/other.pem") for number in range(138)]
    (chains / "roots.pem").write_text("".join([*others[:69], text("chains/web-root.pem", "chains/large-root.pem"), *others[69:]]))
    # What `std/identity` signs its tokens with (choice 4335): two keys of each kind, one that goes and one that came for it, and its accounts.
    identity = folder / "identity"
    identity.mkdir()
    for way, kind in (("ES256", curve("P-256")), ("RS256", rsa(2048))):
        lines = []
        for name in ("2026-07", "2026-10"):
            secret = f"{way.lower()}-{name}"
            openssl("pkey", "-in", key(f"identity/{secret}", *kind), "-pubout", "-out", f"identity/{secret}-public.pem")
            lines.append(f"{name} {way} {secret}.pem {secret}-public.pem")
        (identity / f"{way.lower()}.txt").write_text("\n".join(lines) + "\n")
    rng = random.Random("identity")
    for file, most in (("accounts.txt", 3), ("many-roles.txt", 60)):
        accounts = []
        for number in range(1000):
            first, last = rng.choice(["Ada", "Émile", "Grace", "Jürgen", "Linus", "Ömer", "Søren", "Zoë"]), rng.choice(["Çelik", "Hopper", "Núñez", "Smith", "Weiß"])
            scope = "openid profile orders:read" + rng.choice(["", " orders:write"])
            accounts.append(json.dumps({"id": f"{rng.getrandbits(128):032x}", "name": f"{first} {last}", "email": f"user{number}@example.com",
                                        "roles": [f"group-{rng.randrange(1000):03d}" for _ in range(rng.randrange(most // 3, most + 1))], "scope": scope},
                                       ensure_ascii=False))
        (identity / file).write_text("\n".join(accounts) + "\n")


def keys_word(word):
    """A file of `KEYS_DIR`, or the folder itself for `{keys}`, made at the first use (see `make_keys`)."""
    if not (KEYS_DIR / "identity" / "many-roles.txt").exists():
        fresh = Path(tempfile.mkdtemp(dir=OUT))
        make_keys(fresh)
        if KEYS_DIR.exists():
            shutil.rmtree(KEYS_DIR)
        fresh.rename(KEYS_DIR)
    return str(KEYS_DIR / word.strip("{}").removeprefix("keys").lstrip("/"))


def kv_prepare(kind):
    """The folder of `kv`, made anew before a run: empty (`fresh`), with a log Python wrote
    (`log:NAME`), or with that log and a `log.new` a compaction left (`leftover:NAME`)."""
    store = OUT / "kv" / "store"
    if store.exists():
        shutil.rmtree(store)
    store.mkdir(parents=True)
    how, _, name = kind[1].partition(":")
    if name:
        shutil.copyfile(kv_input(name), store / "log")
    if how == "leftover":
        (store / "log.new").write_bytes(b"half of a compaction")


def prepare(kind, args):
    """What a case needs before each run: the folder of `kv`, or nothing at all where `backup`, `std/files` and the jobs of `std/runner` will write
    their own, and `std/mirror` where it does not keep one it was given; no database where `std/sql` makes one (`database NAME`), and a new copy where it changes one
    (`copied NAME`); the database at the server that `std/postgres` changes, `changes NAME`."""
    if kind and kind[0] == "kv":
        kv_prepare(kind)
    elif kind == ["backup"] or "written" in kind:
        FILES_DIR.mkdir(exist_ok=True)
        remove(Path(args[-1]))
    elif kind and str(kind[0]).startswith(("database ", "copied ")):
        FILES_DIR.mkdir(exist_ok=True)
        remove_database(Path(args[1]))
        if kind[0].startswith("copied "):
            shutil.copyfile(database(kind[0].split()[1]), args[1])
    elif kind and str(kind[0]).startswith("changes "):
        name = kind[0].split()[1]
        SERVERS[0].renew(loaded(other_input(name.removeprefix("loaded-"))) if name.startswith("loaded-") else name)
    elif kind == ["mirror"] and args[0] == str(FILES_DIR / "out"):
        remove(FILES_DIR / "out")
        remove(FILES_DIR / "out.sha256")


@functools.cache
def loaded(path, again=False):
    """The database `std/load` should leave, made by Python from the file of orders and put in by the server itself; `again`, where the
    file was there already, so that every order of it is refused."""
    name = f"loaded_{path.stem.replace('-', '_')}{'_again' if again else ''}"
    rows, refused = OUT / f"{name}-orders.csv", OUT / f"{name}-refused.csv"
    seen = set()
    with open(path, newline="", encoding="utf-8") as f, open(rows, "w", newline="", encoding="utf-8") as orders, open(refused, "w", newline="", encoding="utf-8") as wrong:
        reader, orders, wrong = csv.reader(f), csv.writer(orders), csv.writer(wrong)
        next(reader)
        for number, row in enumerate(reader, 1):
            reason = refusal(row)
            if reason is None:
                new = row[0] not in seen
                seen.add(row[0])
                if new:
                    orders.writerow(row)
                if new and not again:
                    continue
                reason = "repeated"
            wrong.writerow([number, row[0], reason])
    SERVERS[0].filled(name, "intake", {"orders": rows, "refused": refused})
    rows.unlink()
    refused.unlink()
    return name


def refusal(row):
    """What `std/load` refuses a row for, or None."""
    def reads(kind, text):
        try:
            return kind(text)
        except (ValueError, decimal.InvalidOperation):
            return None
    if len(row) != 11:
        return "fields"
    moment, price, amount = reads(datetime.datetime.fromisoformat, row[1]), reads(decimal.Decimal, row[7]), reads(decimal.Decimal, row[8])
    return next((reason for reason, holds in (
        ("id", reads(uuid.UUID, row[0])), ("moment", moment and moment.tzinfo), ("email", row[3].count("@") == 1 and row[3][0] != "@" != row[3][-1]),
        ("quantity", (reads(int, row[6]) or 0) > 0), ("price", price is not None), ("amount", None not in (price, amount) and amount == price * (reads(int, row[6]) or 0)),
        ("currency", row[9] in ("EUR", "GBP", "TRY", "USD"))) if not holds), None)


def reported(path, address, since, until):
    """Whether what `std/report` wrote is, opened, what the server makes of the same sales by itself; and its size."""
    import gzip
    wanted = SERVERS[0].ask(address.rpartition("/")[2].partition("?")[0], f"""copy (
        select c.id as customer, c.name, c.country, count(*) as sales, sum(net) as net, sum(tax) as tax, sum(net + tax) as gross,
               (max(sold_at) at time zone 'UTC')::date as last
        from (select customer, sold_at, quantity * price as net, round(quantity * price * rate / 100, 2) as tax from sales
              where sold_at >= '{since}' and sold_at < '{until}') s join customers c on c.id = s.customer
        group by c.id order by c.id) to stdout (format csv, header);""")
    size = path.stat().st_size
    try:
        same = gzip.decompress(path.read_bytes()).decode() == wanted + "\n"
    except (OSError, EOFError, ValueError) as e:
        same = f"not gzip: {e}"
    path.unlink()
    return same, size


def kv_log():
    """What a run of `kv` left: its log, held as its SHA-256 and its length."""
    log = OUT / "kv" / "store" / "log"
    if not log.exists():
        return b"no log"
    data = log.read_bytes()
    return f"log {len(data)} bytes, {hashlib.sha256(data).hexdigest()}".encode()


def run_once(program, args, stdin_path, capture, errors=None, cwd=None, more=None, starts=1):
    """Runs a program once: (exit code, standard output or None, and its seconds on the clock, the seconds of the
    processor in the program and in the system for it, on every core together, and its peak memory in bytes).
    With `errors`, a list, the standard error is added to it; with `cwd`, it runs in that folder, and with `more` it is given
    those variables beside the others. With `starts` it runs that many times, one after another: the seconds are those of all of
    them and the memory is the mean. Then, and on Linux always, the numbers are those `trials/once.c` tells, since what `wait4`
    tells on Linux of a child of Python counts the memory of Python."""
    stdin = open(stdin_path, "rb") if stdin_path else subprocess.DEVNULL
    stdout = subprocess.PIPE if capture else subprocess.DEVNULL
    # A file, not a pipe, so that a program writing much to both cannot wait on the other.
    stderr = tempfile.TemporaryFile() if errors is not None else subprocess.DEVNULL
    start = time.perf_counter()
    env = UTF8_ENVIRONMENT() if str(program) in NEEDS_UTF8_ENVIRONMENT else None
    if more:
        env = {**(env or os.environ), **more}
    direct = MACOS and starts == 1
    told, tell = (None, None) if direct else os.pipe()
    starter = [] if direct else [once(), str(tell), str(starts)]
    process = subprocess.Popen([*starter, program, *args], stdin=stdin, stdout=stdout, stderr=stderr, env=env, cwd=cwd,
                               pass_fds=[] if direct else [tell])
    if not direct:
        os.close(tell)
    hung = []
    watch = threading.Timer(HUNG_SECONDS, report_hung, (process, [program, *args], hung))
    watch.start()
    output = process.stdout.read() if capture else None
    _, status, usage = os.wait4(process.pid, 0)
    seconds = time.perf_counter() - start
    watch.cancel()
    if hung:
        sys.exit(f"  HUNG after {HUNG_SECONDS} s: {' '.join(map(str, [program, *args]))}; "
                 f"what it was doing is in {hung[0]}")
    process.returncode = os.waitstatus_to_exitcode(status)
    if stdin_path:
        stdin.close()
    if errors is not None:
        stderr.seek(0)
        errors.append(stderr.read())
        stderr.close()
    if direct:
        return process.returncode, output, {"seconds": seconds, "user": usage.ru_utime, "system": usage.ru_stime, "peak": usage.ru_maxrss}
    with open(told) as pipe:
        words = pipe.read().split()
    if process.returncode != 0 or len(words) != 5:
        sys.exit(f"  {starter[0]} ended with {process.returncode} and told {words}: {' '.join(map(str, [program, *args]))}")
    status, seconds, user, system, kilobytes = map(float, words)
    return os.waitstatus_to_exitcode(int(status)), output, {"seconds": seconds, "user": user, "system": system, "peak": int(kilobytes) * 1024}


@functools.cache
def once():
    """The program that starts another and tells what the system says of it, `trials/once.c` (choices 4124, 4322)."""
    OUT.mkdir(parents=True, exist_ok=True)
    run([os.environ.get("CC") or "cc", "-O2", "-Wall", TRIALS / "once.c", "-o", OUT / "once"])
    return OUT / "once"


def report_hung(process, command, hung):
    """Writes what a run that has not ended was doing into `trials/target/hung-PID.txt`, then
    kills it."""
    path = OUT / f"hung-{process.pid}.txt"
    with open(path, "w") as f:
        f.write(" ".join(map(str, command)) + "\n\n")
        f.flush()
        if MACOS:
            looks = [["sample", str(process.pid), "1"], ["lsof", "-p", str(process.pid)]]
        else:
            # The program is the child of `trials/once.c`; what each of its threads waits in, and its open files.
            look = 'cd /proc/$(cat /proc/$0/task/$0/children) && cat status && for t in task/*; do echo $t $(cat $t/wchan $t/syscall); done; ls -l fd'
            looks = [["sh", "-c", look, str(process.pid)]]
        for look in looks:
            try:
                subprocess.run(look, stdout=f, stderr=subprocess.STDOUT, timeout=60)
            except (OSError, subprocess.TimeoutExpired) as error:
                f.write(f"{look[0]}: {error}\n")
            f.flush()
    hung.append(path)
    process.kill()


@functools.cache
def expected(kind, path):
    """What Python makes of the input of a case whose `{out}` must be exactly that: its Base64
    (`base64`), each 1,024 bytes of it in a Base64 of their own (`base64-lines`), the bytes of its Base64
    (`unbase64`) or of the one on each of its lines (`unbase64-lines`), its NFC or NFD (`nfc`, `nfd`), each of its
    addresses as `ipaddress` writes it (`address`), the input itself (`same`), or the input with
    its small letters of ASCII as capitals (`upper`)."""
    import base64
    import ipaddress
    import unicodedata
    source = Path(path).read_bytes()
    if kind == "same":
        return source
    if kind == "upper":
        return source.upper()
    if kind == "address":
        def written(line):
            host, _, port = line.rpartition(":")
            if not re.fullmatch(r"\d{1,5}", port) or int(port) > 65535:
                return "invalid\n"
            try:
                if host.startswith("[") and host.endswith("]"):
                    return f"[{ipaddress.IPv6Address(host[1:-1]).compressed}]:{port}\n"
                return f"{ipaddress.IPv4Address(host)}:{port}\n"
            except ValueError:
                return "invalid\n"
        return "".join(written(line) for line in source.decode().splitlines()).encode()
    if kind == "base64":
        return base64.b64encode(source)
    if kind == "base64-lines":
        return base64_lines(source)
    if kind == "unbase64":
        return base64.b64decode(source, validate=True)
    if kind == "unbase64-lines":
        return b"".join(base64.b64decode(line, validate=True) for line in source.splitlines())
    return unicodedata.normalize(kind.upper(), source.decode()).encode()


# The time of a line, in UTC or with how far its zone is from it, to the millisecond or finer; the JSON of `slog` leaves
# out the zeros it ends with.
LOG_TIME = r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(?:\.\d{1,9})?(?:Z|[+-]\d\d:?\d\d)"
LOG_ONE_TIME = re.compile(LOG_TIME)
# A line of text of SG and of `env_logger`, which is given the same form, and one of `tracing`; one of `slog`; one of `zap`.
LOG_TEXT = re.compile(rf"^(?:{LOG_TIME} INFO  |{LOG_TIME}  INFO log: )(.*)$")
LOG_TEXTS = re.compile(LOG_TEXT.pattern, re.MULTILINE)
LOG_SLOG = re.compile(rf'time={LOG_TIME} level=INFO msg="([^"]*)"((?: \w+=(?:"(?:[^"\\]|\\.)*"|[^ "]+))+)')
LOG_ZAP = re.compile(rf"{LOG_TIME}\tinfo\t([^\t]*)\t(\{{.*\}})")
# What a line says whose values stand beside a message that is always the same, as SG's says it (choice 4319).
LOG_SAYS = {("request took", "request", "ms"): "request {request} took {ms} ms",
            ("request took", "task", "request", "ms"): "task {task} request {request} took {ms} ms",
            ("request from", "request", "agent"): "request {request} from {agent}"}


def log_line(line):
    """What a line of a log says, the same for every library that says it its own way: the message of a line of text,
    with a tab as SG writes it, and the fields of a line of JSON with those of its logger. None for a line that has no time, is
    not of the level Info, or has another form."""
    if line.startswith("{"):
        said = json.loads(line)
        time = said.pop("time", None) or said.pop("ts", None) or said.pop("timestamp", "")
        if not LOG_ONE_TIME.fullmatch(time) or said.pop("level").lower() != "info":
            return None
        # SG and `tracing` keep the fields apart from the rest, and `tracing` those of its span; `slog` and `zap` do not.
        fields = {**said.get("fields", said), **said.get("span", {})}
        message = said.get("message") or fields.pop("message", None) or fields.pop("msg", None)
        # The name `tracing` gives its span.
        fields.pop("name", None)
        return repr(sorted(fields.items())) if message else None
    if seen := LOG_TEXT.fullmatch(line):
        return seen[1].replace("\t", "\\t")
    if seen := LOG_SLOG.fullmatch(line):
        fields = dict(re.findall(r' (\w+)=("(?:[^"\\]|\\.)*"|[^ "]+)', seen[2]))
        fields = {name: json.loads(value) if value[0] == '"' else value for name, value in fields.items()}
    elif seen := LOG_ZAP.fullmatch(line):
        fields = json.loads(seen[2])
    else:
        return None
    says = LOG_SAYS.get((seen[1], *fields))
    return says and says.format(**fields).replace("\t", "\\t")


def log_lines(error):
    """The lines a log wrote, held to their form: how many, and a hash of what they say in order of
    their text, the same whatever order tasks wrote them in; or what is wrong."""
    lines = error.decode().split("\n")
    if lines[-1] != "":
        return b"malformed: the last line has no end"
    # Lines of text of SG's form are many, and read at once.
    messages = [said.replace("\t", "\\t") for said in LOG_TEXTS.findall(error.decode())]
    if len(messages) == len(lines) - 1:
        lines = [""]
    else:
        messages = []
    for line in lines[:-1]:
        try:
            said = log_line(line)
        except (ValueError, AttributeError):
            said = None
        if said is None:
            return b"malformed: " + line[:200].encode()
        messages.append(said)
    messages.sort()
    return f"log lines {len(messages)}, messages {hashlib.sha256('\n'.join(messages).encode()).hexdigest()}".encode()


def verify(kind, args, error):
    """What a build wrote that the others may write another way, checked: (what it says, the
    note shown under the table, or None). `gzip`: `{out}` opens to the file compressed; `zip`:
    `{out}` is an archive whose every entry is the part of the file it should be, its CRC-32 right;
    `first`: `{out}` is the first entry of the archive;
    `log`: the standard error is lines of a log, held to what they say, and their size is told;
    `report`: `{out}` opens to what the server makes of the same sales;
    `backup`: `{out}` is a folder with the parts of the file, the manifest Python makes of them, and a line of the log for each;
    `mirror`: the first folder is what the last one is, and its manifest says so;
    `rate`: `{out}` has how long each call took; `burst`: it has what became of each task that asked for a connection;
    `stderr`: the last word of the standard error, the bytes the program counted compressed;
    `database NAME`: the second word is a file of SQLite that holds what the database `NAME` does, and its size is told;
    `base64`, `base64-lines`, `unbase64`, `unbase64-lines`, `nfc`, `nfd`, `address`, `same`, `upper`: `{out}` is what Python makes of
    the input."""
    import gzip
    import zipfile
    if kind == "log":
        return log_lines(error), f"{len(error):,} bytes"
    if kind == "download":
        # The small ones of nginx, which are one text, with gzip and without.
        same = Path(args[2]).read_bytes() == small_input().read_bytes()
        Path(args[2]).unlink()
        return f"what it wrote opens to its input: {same}".encode(), None
    if kind == "rate":
        # Every call of the run was timed: so many a second for so many seconds, those meant to be slow among them.
        calls = len(Path(args[5]).read_text().splitlines())
        times_of(Path(args[5]))
        return f"what it wrote opens to its input: {calls == int(args[2]) * int(args[3])}".encode(), None
    if kind == "burst":
        seen = burst_of(Path(args[-1]))
        return f"what it wrote opens to its input: {seen['asked'] == int(args[2]) or seen}".encode(), None
    if kind.startswith("database "):
        path = Path(args[1])
        held, wanted = database_holds(path) if path.exists() else "nothing written", expected_database(kind.split()[1])
        size = path.stat().st_size if path.exists() else 0
        remove_database(path)
        return f"what it wrote opens to its input: {held == wanted or held}".encode(), f"{size:,} bytes"
    if kind == "stderr":
        words = error.split()
        return b"", words[-1].decode() if words else "?"
    if kind == "mirror":
        return f"what it wrote opens to its input: {mirror_holds(args)}".encode(), None
    out = Path(args[-1])
    if not out.exists():
        return b"nothing written", "-"
    if kind == "backup":
        same = backup_holds(args[1], int(args[2]), out, error)
        size = sum(path.stat().st_size for path in out.iterdir())
        shutil.rmtree(out)
        return f"what it wrote opens to its input: {same}".encode(), f"{size:,} bytes"
    if kind == "report":
        same, size = reported(out, *args[:3])
        return f"what it wrote opens to its input: {same}".encode(), f"{size:,} bytes"
    size = out.stat().st_size
    if kind in ("base64", "base64-lines", "unbase64", "unbase64-lines", "nfc", "nfd", "address", "same", "upper"):
        same = out.read_bytes() == expected(kind, args[1])
        out.unlink()
        return f"what it wrote opens to its input: {same}".encode(), None
    if kind == "first":
        with zipfile.ZipFile(args[1]) as z:
            same = out.read_bytes() == z.read(z.infolist()[0])
        out.unlink()
        return f"what it wrote opens to its input: {same}".encode(), None
    source = Path(args[1]).read_bytes()
    if kind == "gzip":
        try:
            same = gzip.decompress(out.read_bytes()) == source
        except (OSError, EOFError) as e:
            same = f"not gzip: {e}"
    else:
        try:
            with zipfile.ZipFile(out) as z:
                same = z.testzip() is None and [(i.filename, z.read(i)) for i in z.infolist()] == zip_of_parts(source, int(args[2]))
        except zipfile.BadZipFile as e:
            same = f"not an archive: {e}"
    out.unlink()
    return f"what it wrote opens to its input: {same}".encode(), f"{size:,} bytes"


def times_of(path):
    """How long each call of a run at a steady rate took, in seconds, the shortest first, without those meant to be slow, which say so; the file is deleted."""
    times = sorted(int(line) / 1e9 for line in path.read_text().splitlines() if not line.endswith(" slow"))
    path.unlink()
    if not times or times[0] <= 0:
        sys.exit(f"{path} says that a call took no time")
    return times


def shares(times):
    """What so many of a thousand stay within: the middle, 990 and 999."""
    return {f"within {share}": times[min(len(times) - 1, math.ceil(len(times) * share / 1000) - 1)] for share in WITHIN}


def burst_of(path):
    """What became of the tasks that asked for a connection at once (choice 4507): how many `asked`, had one (`in`), waited in vain (`late`) and gave up
    (`left`), and the seconds until the last had asked; of those that had one what the middle one waited, and the 99th of a hundred, and how many that
    had asked later went before it, 0 where the pool keeps to their order. The file is deleted."""
    ends = [(int(asked), int(done), how) for asked, done, how in map(str.split, path.read_text().splitlines())]
    path.unlink()
    if any(done < asked or how not in ("in", "late", "left") for asked, done, how in ends):
        return {"asked": -1}
    # From the last that asked to the first: when each that asked later had its connection, in order.
    later, passed = [], []
    for _, done, how in sorted(ends, reverse=True):
        if how == "in":
            passed.append(bisect.bisect_left(later, done))
            bisect.insort(later, done)
    waited, passed = shares(sorted((done - asked) / 1e9 for asked, done, how in ends if how == "in") or [0.0]), shares(sorted(passed) or [0])
    return {"asked": len(ends), **{way: sum(how == way for _, _, how in ends) for way in ("in", "late", "left")},
            "asking": (max(ends)[0] - min(ends)[0]) / 1e9, **{f"waited {share}": waited[f"within {share}"] for share in WITHIN[:2]},
            **{f"passed {share}": passed[f"within {share}"] for share in WITHIN[:2]}}


def told_of(seen):
    """One burst in words."""
    left = f", {seen['left']:,.0f} gave up" if seen["left"] else ""
    return (f"{seen['in']:,.0f} had one{left}; {seen['waited 500'] * 1000:.0f} and {seen['waited 990'] * 1000:.0f} ms; "
            f"{seen['passed 500']:,.0f} and {seen['passed 990']:,.0f} before it; all had asked after {seen['asking'] * 1000:.0f} ms")


# What the slowest build did in a second in the check of a case marked `capacity`, whose last word says how often it does it: trial -> number.
CAPACITY = {}


def at_rate(trial, args):
    """`{rate/40}` as a number: 40% of what the slowest build of the trial did in a second, in hundreds."""
    return [str(max(100, CAPACITY[trial] * int(word[6:-1]) // 10000 * 100)) if str(word).startswith("{rate/") else word for word in args]


def connections_of(kind):
    """How many connections are enough for a case, `connections N`; None where it does not say."""
    return next((int(word.split()[1]) for word in kind if str(word).startswith("connections ")), None)


def within_of(kind):
    """How many bytes of memory a case may take at most, `within N MB`; None where it does not say."""
    return next((int(word.split()[1]) * 1048576 for word in kind if str(word).startswith("within ")), None)


def same_json(one, other):
    """Whether two documents say the same, whatever the order of the members of their objects."""
    try:
        return json.loads(one) == json.loads(other)
    except ValueError:
        return False


def check(trial, built, cases, notes):
    """Every build must give the output and the exit code of the first. What a case's check
    notes of each build goes into `notes`: case -> build -> note. The cases of the core, of the tasks and of the
    public benchmark only read their inputs and write to their output, so several are checked at once; they are measured
    one after another, as every other is."""
    # The inputs are made here, before anything is run, so that no two cases make one at the same time.
    ready = [(name, expand(words, trial), expand([stdin], trial)[0] if stdin else None, kind) for name, words, stdin, *kind in cases]
    at_once = min(6, max(1, (os.cpu_count() or 1) // 2)) if trial in ("core", "tasks") or trial.startswith("public/") else 1
    with concurrent.futures.ThreadPoolExecutor(at_once) as pool:
        ok = all(list(pool.map(lambda case: check_case(trial, built, notes, *case), ready)))
    print(f"  {trial}: {len(cases)} cases, {'the same output from every build' if ok else 'NOT the same'}")
    return ok


def left_out(kind, build, trial=None):
    """Whether a build takes no part in a case: a reference that has no `-j`, Go or the build that is named where its library has no call
    for what is asked (`no Go`, choice 4305), a build that differs in what it opens a compressed body with where there is none (choice 4402),
    or one that is only shown beside the others where the case does not say so (choice 4505)."""
    return (f"no {build.removesuffix(' tuned')}" in kind or build in BESIDE.get(trial, ()) and "beside" not in kind
            or "pool" in kind and build in REFERENCE_NAMES or "no Go" in kind and build.split()[0] == "Go"
            or "opened" not in kind and build.removesuffix(" tuned") in OPENERS.get(trial, ()))


def surroundings(kind):
    """The variables a case is given beside those of every other: the time zone it names, `TZ=...` (choice 4308), and those of a
    machine with many where it is marked `crowded` (choice 4322)."""
    return {**{"TZ": word[3:] for word in kind if str(word).startswith("TZ=")}, **(crowd() if "crowded" in kind else {})}


def starts_of(kind):
    """How many times a case starts its program, `1000 starts`; once where it does not say (choice 4322)."""
    return next((int(word.split()[0]) for word in kind if str(word).endswith(" starts")), 1)


@functools.cache
def crowd():
    """A thousand variables, as Kubernetes gives a program: seven for each service of its namespace, here in an order of the
    seed 2; and among them, in the middle, `SG_TRIAL_LONG`, of 4 KB."""
    order = random.Random(SECOND_SEED)
    names = [f"{a}_{b}" for a in ("ORDERS", "PAYMENTS", "USERS", "SEARCH", "MAIL", "BILLING", "STOCK", "REPORTS", "GATEWAY", "MEDIA", "EVENTS", "CATALOG")
             for b in ("API", "DB", "CACHE", "WORKER", "ADMIN", "QUEUE", "PROXY", "WEB", "AUTH", "SYNC", "LOG", "METRICS")][:143]
    held = {}
    for name in names:
        host = f"10.96.{order.randrange(256)}.{order.randrange(1, 255)}"
        held |= {f"{name}_SERVICE_HOST": host, f"{name}_SERVICE_PORT": "8080", f"{name}_PORT": f"tcp://{host}:8080", f"{name}_PORT_8080_TCP": f"tcp://{host}:8080",
                 f"{name}_PORT_8080_TCP_PROTO": "tcp", f"{name}_PORT_8080_TCP_PORT": "8080", f"{name}_PORT_8080_TCP_ADDR": host}
    given = list(held.items())
    order.shuffle(given)
    given = given[:999]
    letters = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789+/"
    given.insert(len(given) // 2, ("SG_TRIAL_LONG", "".join(order.choices(letters, k=4096))))
    return dict(given)


def check_case(trial, built, notes, name, args, stdin_path, kind):
    """Whether every build gives the output and the exit code of the first in one case."""
    ok = True
    results = {}
    marks, most, room = kind, connections_of(kind), within_of(kind)
    args = at_rate(trial, args)
    kind = [word for word in kind if word not in ("opened", "beside", "capacity") and (word == "no Go" or not str(word).startswith(("connections ", "within ", "no ")))]
    for build, path in built.items():
        errors = []
        prepare(kind, args)
        if left_out(marks, build, trial):
            continue
        counts = PEERS[0].accepted if PEERS else functools.partial(SERVERS[0].sessions, args[1]) if SERVERS and most is not None else None
        before = counts() if counts else 0
        code, output, used = run_once(path, BUILD_ARGS.get(build, []) + args, stdin_path, True, errors, TRIAL_CWD.get(trial), surroundings(kind))
        if room is not None and used["peak"] > room:
            ok = False
            print(f"  WRONG {trial} / {name}: {build} took {used['peak'] / 1048576:.0f} MB, and {room // 1048576} are enough")
        if "capacity" in marks:
            CAPACITY[trial] = int(min(CAPACITY.get(trial, math.inf), int(args[-1]) / used["seconds"]))
        if counts:
            opened = counts() - before
            if PEERS:
                notes.setdefault(name, {})[build] = f"{opened:,}"
            # A library may begin a connection while another comes free, and take the one that is there first; twice as many is no such thing.
            if most is not None and opened > 2 * most:
                ok = False
                print(f"  WRONG {trial} / {name}: {build} opened {opened:,} connections, and {most:,} are enough")
        if kind and kind[0] == "kv":
            output += kv_log()
        elif "written" in kind:
            output += left_behind(Path(args[-1]))
        elif kind == ["own"]:
            output = b""
        elif kind and str(kind[0]).startswith("copied "):
            remove_database(Path(args[1]))
        elif kind and str(kind[0]).startswith("changes "):
            held = SERVERS[0].held()
            output += held.encode()
            if len(kind) > 1 and kind[1].startswith("as "):
                wanted = SERVERS[0].held(SERVERS[0].database(kind[1].split()[1])).splitlines()[0]
                if wanted not in held.splitlines():
                    ok = False
                    print(f"  WRONG {trial} / {name}: {build} did not leave what the server makes itself")
            elif len(kind) > 1 and kind[1].startswith("loaded") and held != SERVERS[0].held(loaded(Path(args[1]), kind[1] == "loaded again")):
                ok = False
                print(f"  WRONG {trial} / {name}: {build} did not leave what Python makes of the file")
        elif kind in (["pool"], ["no Go"]) or surroundings(kind) or starts_of(kind) > 1:
            pass
        elif kind == ["quirk"]:
            # jq takes what the three refuse (its quirks, in `trials/jq/README.md`).
            if build == "jq 1.8.2":
                continue
        elif kind == ["members"]:
            # A map of Go has no order, so the document it writes back is held by what it says and not by its bytes.
            if build == "SG":
                written = output
            elif build.startswith("Go") and code == 0 and same_json(output, written):
                output = written
        elif kind == ["fused"]:
            if build == "Go" and platform.machine() in ("arm64", "aarch64"):
                continue
        elif kind:
            said, note = verify(kind[0], args, errors[0])
            wrong = said.startswith(b"malformed") if kind[0] == "log" else \
                kind[0] != "stderr" and said != b"what it wrote opens to its input: True"
            if wrong:
                ok = False
                print(f"  WRONG {trial} / {name}: {build}: {said.decode()}")
            output += said
            if note is not None:
                notes.setdefault(name, {})[build] = note
        # The output is held as its SHA-256 and its length, so that a case of 1 GB is not
        # kept once for each build.
        results[build] = (code, hashlib.sha256(output).digest(), len(output))
    first = next(iter(results.values()))
    for build, result in results.items():
        if build in LOOSE:
            if result != first:
                notes.setdefault("loose", {}).setdefault(build, []).append(name)
            continue
        if result != first:
            ok = False
            print(f"  DIFFERENT {trial} / {name}: {build} gives exit {result[0]} and "
                  f"{result[2]} bytes, SG gives exit {first[0]} and {first[2]} bytes")
    return ok


def measure(trial, built, cases, runs, seed):
    """The numbers of every run of every case: [{"name", "load", "left_out", "fails", "runs": [...]}]."""
    order = random.Random(seed)
    measured = []
    for name, words, stdin, *kind in cases:
        args = at_rate(trial, expand(words, trial))
        stdin_path = expand([stdin], trial)[0] if stdin else None
        # A log writes into a file, as it would, not into `/dev/null`.
        errors = [] if kind == ["log"] else None
        if any(word.startswith("{rate/") for word in words):
            name = f"{name}: {int(args[2]):,} a second"
        case = {"name": name, "load": round(os.getloadavg()[0], 2) if hasattr(os, "getloadavg") else None,
                "left_out": [b for b in built if left_out(kind, b, trial)], "fails": [], "runs": []}
        builds = [b for b in built if b not in case["left_out"]]
        # One round to warm up, then `runs`, each build once in each (choice 4045), in an order drawn anew, so
        # that no build always runs after the same other one (choice 4053); a run that fails stops the
        # measuring, so that a program that gave up early is never counted fast (1685).
        for turn in range((1 if "once" in kind else runs) + 1):
            order.shuffle(builds)
            for build in list(builds):
                prepare(kind, args)
                spent = SERVERS[0].spent() if SERVERS else None
                code, _, used = run_once(built[build], BUILD_ARGS.get(build, []) + args, stdin_path, False, errors, TRIAL_CWD.get(trial),
                                         surroundings(kind), starts_of(kind))
                if code != 0 and build in LOOSE | REFERENCE_NAMES:
                    # A reference that fails a case is shown so, not counted.
                    case["fails"].append(build)
                    builds.remove(build)
                    continue
                if code != (2 if "refused" in kind else 1 if "exit 1" in kind else 0):
                    sys.exit(f"  FAILED {trial} / {name}: {build} gave exit {code}")
                if errors:
                    errors.clear()
                if spent is not None:
                    used["server"] = SERVERS[0].spent() - spent
                if turn > 0:
                    case["runs"].append({"round": turn, "build": build, **used, **(shares(times_of(Path(args[5]))) if "rate" in kind else {}),
                                         **(burst_of(Path(args[-1])) if "burst" in kind else {})})
        if kind == ["backup"] or "written" in kind:
            remove(Path(args[-1]))
        if kind and str(kind[0]).startswith(("database ", "copied ")):
            remove_database(Path(args[1]))
        case["runs"] = [r for r in case["runs"] if r["build"] not in case["fails"]]
        for build in built:
            taken = middle(case, build)
            print(f"  {trial} / {name}: {build} " + (f"{taken['seconds']:.3f} s, {taken['processor']:.3f} s of the processor, "
                  f"{taken['peak'] / 1048576:.1f} MB" if taken else "fails" if build in case["fails"] else "left out"),
                  file=sys.stderr, flush=True)
        measured.append(case)
    return measured


# Of a thousand calls at a steady rate, how many stay within the times that are shown (choice 4402).
WITHIN = (500, 990, 999)


def middle(case, build):
    """The medians of a build's runs of a case, with the lowest and the highest time; None when it has none."""
    runs = [r for r in case["runs"] if r["build"] == build]
    if not runs:
        return None
    seconds = [r["seconds"] for r in runs]
    within = {*(f"within {share}" for share in WITHIN), "server", "asked", "in", "late", "left", "asking", "waited 500", "waited 990", "passed 500", "passed 990"} & runs[0].keys()
    return {"seconds": statistics.median(seconds), "lowest": min(seconds), "highest": max(seconds),
            **{key: statistics.median(r[key] for r in runs) for key in within},
            "processor": statistics.median(r["user"] + r["system"] for r in runs),
            "peak": statistics.median(r["peak"] for r in runs)}


def behind(case, builds, what):
    """SG against the best build of Go or Rust in one case: (its `what` over the best one's, the name of
    that build), or None where there is none. Every build of theirs counts, the tuned ones too."""
    ours = middle(case, "SG")
    shown = {b for beside in BESIDE.values() for b in beside}
    theirs = [(taken[what], b) for b in builds if b.split()[0] in ("Go", "Rust") and b not in shown and (taken := middle(case, b))]
    if not ours or not theirs or min(theirs)[0] <= 0:
        return None
    best, name = min(theirs)
    return ours[what] / best, name


def stripped_size(path):
    copy = path.with_name(path.name + "-stripped")
    fresh_copy(path, copy)
    subprocess.run(["strip", copy], check=True, capture_output=True)
    return copy.stat().st_size


def lines(folder, suffix, left_out=frozenset()):
    """Lines that are neither blank nor only a comment."""
    count = 0
    for path in sorted(folder.rglob(f"*{suffix}")):
        if path.name in left_out or "target" in path.parts:
            continue
        for line in path.read_text(encoding="utf-8").splitlines():
            text = line.strip()
            if text and not text.startswith("//"):
                count += 1
    return count


def said(*command):
    """The first line a tool says of itself, or None when it is not there."""
    try:
        out = subprocess.run(command, capture_output=True, text=True, cwd=ROOT)
    except OSError:
        return None
    return (out.stdout.strip() or out.stderr.strip()).split("\n")[0] if out.returncode == 0 else None


def machine():
    """What the numbers were taken on and with. No name of the machine or of its user, since it is published."""
    if MACOS:
        processor, power = said("sysctl", "-n", "machdep.cpu.brand_string"), said("pmset", "-g", "batt")
    else:
        info = Path("/proc/cpuinfo").read_text() if Path("/proc/cpuinfo").exists() else ""
        processor = next((l.split(":", 1)[1].strip() for l in info.splitlines() if l.startswith("model name")), platform.processor())
        power = None
    # What `on_linux` tells of the machine the container runs on, whose processor the virtual one does not name.
    outside = json.loads(os.environ.get("SG_TRIAL_OUTSIDE", "{}"))
    changed = said("git", "status", "--porcelain", "--untracked-files=no")
    commit = (said("git", "rev-parse", "HEAD") or "unknown") + (", with changes" if changed else "")
    return {
        "machine": {"processor": outside.get("processor") or processor, "architecture": platform.machine(), "cores": os.cpu_count(),
                    "memory": os.sysconf("SC_PAGE_SIZE") * os.sysconf("SC_PHYS_PAGES"),
                    "system": f"macOS {platform.mac_ver()[0]}" if MACOS else platform.platform(), "power": power,
                    **({"outside": f"a container in a virtual machine on {outside['system']}"} if outside else {})},
        "tools": {"sg": "another build, named by SG_COMPILER" if os.environ.get("SG_COMPILER") else commit,
                  "cc": said(os.environ.get("CC") or "cc", "--version"), "go": outside.get("go") or said("go", "version"),
                  "rust": said("rustc", "--version")},
    }


def source_lines(trial, builds):
    folder = TRIALS / trial
    without = LEFT_OUT.get(trial, {})
    counts = {"SG": lines(folder / "sg", ".sg")}
    if trial == "lox":
        sys.path.insert(0, str(TRIALS / "lox" / "tests"))
        import clox
        counts["clox"] = clox.source_lines()
        # The loop of choice 1894 (`local.sg`) has no counterpart in clox as the book leaves it.
        counts["SG"] = lines(folder / "sg", ".sg", {"local.sg"})
    for b in builds:
        # A tuned build is the same program: what it leaves out is what the build it tunes leaves out.
        plain = b.removesuffix(" tuned")
        if b.startswith("Rust"):
            counts[b] = lines(folder / "rust", ".rs", without.get(plain, frozenset()))
        elif b.startswith("Go"):
            counts[b] = lines(folder / "go", ".go", without.get(plain, frozenset()))
    return {b: counts.get(b, counts[b.split()[0]]) for b in builds if b not in REFERENCE_NAMES}


def report(result):
    """The tables of one trial, made from the numbers kept and from nothing else."""
    trial, builds, cases = result["trial"], list(result["builds"]), result["cases"]

    def table(title, columns, rows):
        print(f"\n{title}\n\n| Case | " + " | ".join(columns) + " |")
        print("|---|" + "---|" * len(columns))
        for name, cells in rows:
            print(f"| {name} | " + " | ".join(cells) + " |")

    def cell(case, build, show):
        taken = middle(case, build)
        return show(taken) if taken else "fails" if build in case["fails"] else "—"

    print(f"\n### {trial}" + (", the second inputs" if result.get("closing") else "") + f", on {result['machine']['system']}")
    rounds = max((r["round"] for c in cases for r in c["runs"]), default=0)
    shown = lambda t: f"{t['seconds']:.3f} s, {t['processor']:.3f} s, {t['peak'] / 1048576:.1f} MB"
    sizes = [("Size, stripped", [f"{b['size'] / 1024:.0f} KB" if b["size"] else "—" for b in result["builds"].values()]),
             ("Lines", [str(b["lines"] or "—") for b in result["builds"].values()])]
    table(f"The time, the time of the processor, and the most memory held: medians of {rounds}.", builds,
          [(c["name"], [cell(c, b, shown) for b in builds]) for c in cases] + sizes)
    table("The lowest and the highest time.", builds,
          [(c["name"], [cell(c, b, lambda t: f"{t['lowest']:.3f} to {t['highest']:.3f} s") for b in builds]) for c in cases])
    timed = [c for c in cases if any("within 500" in r for r in c["runs"])]
    if timed:
        def ratios(case):
            found = [behind(case, builds, f"within {share}") for share in WITHIN]
            return "—" if None in found else ", ".join(f"{ratio:.2f} ({name})" for ratio, name in found)
        table("Calls at a steady rate, in milliseconds: the middle one, what 99 of 100 stay within and what 999 of 1000 do; medians of the rounds.",
              [*builds, "SG over the best of Go or Rust"],
              [(c["name"], [cell(c, b, lambda t: ", ".join(f"{t[f'within {share}'] * 1000:.3f}" for share in WITHIN)) for b in builds] + [ratios(c)])
               for c in timed])
    burst = [c for c in cases if any("asking" in r for r in c["runs"])]
    if burst:
        table("Tasks that asked for a connection at once: how many had one; what the middle one of those waited, and what 99 of 100 stay within; how many "
              "that had asked later went before the middle one, and what 99 of 100 stay within; and how long it took until all had asked; medians of the rounds.", builds, [(c["name"], [cell(c, b, told_of) for b in builds]) for c in burst])
    if any("server" in r for c in cases for r in c["runs"]):
        table(f"The time of the processor PostgreSQL {result['tools'].get('postgres', '')} took beside them, which is none of theirs.", builds,
              [(c["name"], [cell(c, b, lambda t: f"{t['server']:.2f} s") for b in builds]) for c in cases])
    held = {"seconds": "Time", "processor": "Processor", "peak": "Memory"}
    rows, lost = [], 0
    for c in cases:
        cells = []
        for what in held:
            found = behind(c, builds, what)
            late = found is not None and found[0] > LINE
            lost += late
            cells.append("—" if found is None else f"**{found[0]:.2f}** ({found[1]})" if late else f"{found[0]:.2f} ({found[1]})")
        rows.append((c["name"], cells))
    if any(cells != ["—"] * len(held) for _, cells in rows):
        table(f"SG over the best build of Go or Rust, which is named; past {LINE:.2f}, in bold, it is behind: {lost} of "
              f"{len(cases) * len(held)}.", list(held.values()), rows)
    notes = result["notes"]
    for build, names in notes.get("loose", {}).items():
        print(f"\n{build} writes another output or exit code in: " + ", ".join(names))
    for c in cases:
        if c["name"] in notes:
            what = "the connections opened" if trial in peers.USED_BY else "the size written"
            print(f"\n{c['name']}, {what}: " + ", ".join(f"{b} {notes[c['name']][b]}" for b in builds if b in notes[c["name"]]))


def keep(result):
    """The numbers of a run in a file of their own, never over those of another."""
    folder = OUT / "results"
    folder.mkdir(parents=True, exist_ok=True)
    path = folder / f"{result['trial'].replace('/', '-')}{'' if MACOS else '-linux'}{'-closing' if result['closing'] else ''}-{result['taken'].replace(':', '').replace('-', '')}.json"
    path.write_text(json.dumps(result, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"  every run is in {path.relative_to(ROOT)}", file=sys.stderr, flush=True)


def self_test():
    """The medians and the line on numbers worked out by hand."""
    def runs(build, seconds, user, peak):
        return [{"round": i + 1, "build": build, "seconds": s, "user": user, "system": 0.5, "peak": peak} for i, s in enumerate(seconds)]
    case = {"name": "a", "fails": ["jq"], "left_out": [], "runs":
            runs("SG", [1.0, 9.0, 1.1, 1.2], 0.5, 100) + runs("Go", [2.0, 2.0, 2.0, 2.0], 3.5, 400)
            + runs("Rust", [1.5, 1.0, 1.0, 1.0], 0.5, 90) + runs("Rust tuned", [1.0, 1.1, 1.2, 1.3], 0.3, 95) + runs("Zig", [0.1] * 4, 0.0, 1)}
    builds = ["SG", "Go", "Rust", "Rust tuned", "Zig", "jq"]
    taken = middle(case, "SG")
    # One slow run of four moves the median little, and is still shown as the highest.
    assert math.isclose(taken["seconds"], 1.15) and (taken["lowest"], taken["highest"]) == (1.0, 9.0), taken
    assert taken["processor"] == 1.0 and middle(case, "jq") is None
    # The best of Go and Rust, whichever build has it; Zig is shown and does not count.
    for what, ratio, name in (("seconds", 1.15, "Rust"), ("processor", 1.25, "Rust tuned"), ("peak", 100 / 90, "Rust")):
        found = behind(case, builds, what)
        assert math.isclose(found[0], ratio) and found[1] == name, (what, found)
    assert behind(case, ["SG", "Zig"], "seconds") is None
    # Of five that asked in turn, the third had its connection last, after two that asked later, and the first gave up before any had one.
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / "out"
        path.write_text("0 50 left\n1 100 in\n2 900 in\n3 200 in\n4 1000000004 late\n5 300 in\n")
        seen = burst_of(path)
        assert (seen["asked"], seen["in"], seen["late"], seen["left"], seen["passed 500"], seen["passed 990"]) == (6, 4, 1, 1, 0, 2) and not path.exists(), seen
        assert math.isclose(seen["asking"], 5e-9), seen
        assert math.isclose(seen["waited 500"], 197e-9) and math.isclose(seen["waited 990"], 898e-9), seen
        path.write_text("300 slow\n20\n10\n")
        assert times_of(path) == [1e-8, 2e-8]
    CAPACITY["a"] = 20_190
    assert at_rate("a", ["rate", "{rate/40}", "5"]) == ["rate", "8000", "5"] and CAPACITY.pop("a")
    # Who takes no part in a case: every build of Go where its library has no call, no other and in no other case.
    assert [b for b in [*builds, "Go json/v2"] if left_out(["no Go"], b)] == ["Go", "Go json/v2"]
    assert not any(left_out(kind, b) for kind in ([], ["nfc"]) for b in builds)
    # A case runs in the time zone it names, with the rest of its surroundings as they are, and in that of the trials without one.
    assert (surroundings(["TZ=America/New_York"]), surroundings([]), surroundings(["nfc"])) == ({"TZ": "America/New_York"}, {}, {})
    os.environ["TZ"] = "Europe/Istanbul"
    for kind, there in (([], b"Europe/Istanbul"), (["TZ=America/New_York"], b"America/New_York")):
        assert run_once("/bin/sh", ["-c", 'echo "$TZ ${PATH:+found}"'], None, True, more=surroundings(kind))[1] == there + b" found\n"
    more = surroundings(["crowded"])
    assert len(more) == 1000 and list(more)[499] == "SG_TRIAL_LONG" and len(more["SG_TRIAL_LONG"]) == 4096
    assert run_once("/bin/sh", ["-c", "echo ${#SG_TRIAL_LONG} ${PATH:+found}"], None, True, more=more)[1] == b"4096 found\n"
    # A program started many times: the times of all its runs, the memory of one, and the code each of them gave.
    code, _, used = run_once("/bin/sh", ["-c", "sleep 0.01; exit 2"], None, False, starts=20)
    assert (code, starts_of(["20 starts", "refused"]), starts_of(["own"])) == (2, 20, 1)
    assert 0.2 <= used["seconds"] < 5 and 0 < used["peak"] < 8 << 20, used
    # What the system says of a program is of that program alone: of `sh`, not of the Python that started it.
    code, output, used = run_once("/bin/sh", ["-c", "echo said; exit 3"], None, True)
    assert (code, output) == (3, b"said\n") and used["seconds"] < 1 and 0 < used["peak"] < 8 << 20, (code, output, used)
    # One line of a log as each library writes it, of text and of JSON, says the same.
    at = "2026-12-25T00:29:16.123"
    text = [f'{at}Z INFO  request 1 from a "b"\\tc', f'{at}Z INFO  request 1 from a "b"\tc', f'{at}456Z  INFO log: request 1 from a "b"\tc',
            f'time={at}+03:00 level=INFO msg="request from" request=1 agent="a \\"b\\"\\tc"',
            f'{at}+0300\tinfo\trequest from\t{{"request": 1, "agent": "a \\"b\\"\\tc"}}']
    assert {log_line(line) for line in text} == {'request 1 from a "b"\\tc'}, [log_line(line) for line in text]
    assert log_lines("\n".join([*text, ""]).encode()) == log_lines((text[0] + "\n").encode() * len(text)) != log_lines("\n".join([*text[1:], ""]).encode())
    assert log_lines((text[0] + "\nx\n").encode()) == b"malformed: x" and log_lines(text[0].encode()).startswith(b"malformed")
    fields = [f'{{"time":"{at}Z","level":"info","category":"c","message":"m 1","template":"m","fields":{{"id":1,"part":2.5}}}}',
              f'{{"time":"{at[:-1]}+03:00","level":"INFO","msg":"m","part":2.5,"id":1}}', f'{{"level":"info","ts":"{at}+0300","msg":"m","part":2.5,"id":1}}',
              f'{{"timestamp":"{at}456Z","level":"INFO","fields":{{"message":"m","id":1}},"target":"log","span":{{"part":2.5,"name":"c"}}}}']
    assert {log_line(line) for line in fields} == {"[('id', 1), ('part', 2.5)]"}, [log_line(line) for line in fields]
    assert log_line(f"{at}Z WARN  x") is None and log_line("x") is None and log_line('{"level":"info","msg":"m"}') is None
    print("the arithmetic of the tables holds")


def allow_open_files():
    """10,000 connections of `std/net`, both sides in one program, are 20,000 open files, 5,000 of `std/tls` half of that, 3,000 of
    `public/http-server` 6,000, and many a shell allows 1,024. Go raises that by itself as far as the system lets it, so the others get it
    raised too (choices 4334, 4400, 4403)."""
    soft, hard = resource.getrlimit(resource.RLIMIT_NOFILE)
    wanted = 65536 if hard == resource.RLIM_INFINITY else min(hard, 65536)
    if soft != resource.RLIM_INFINITY and soft < wanted:
        resource.setrlimit(resource.RLIMIT_NOFILE, (wanted, hard))


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("trials", nargs="*", help="the trials to run (all when none)")
    parser.add_argument("--check", action="store_true", help="only check that the outputs are the same")
    parser.add_argument("--short", action="store_true", help="with `--check`, without the inputs that are measured")
    parser.add_argument("--runs", type=int, default=10, help="rounds of each case, after one to warm up")
    parser.add_argument("--seed", type=int, default=None, help="the seed the order of the builds is drawn from")
    parser.add_argument("--tables", nargs="+", metavar="FILE", help="the tables of runs kept, nothing measured")
    parser.add_argument("--self-test", action="store_true", help="only the arithmetic of the tables")
    parser.add_argument("--closing", action="store_true", help="the second input of each case in place of the first")
    parser.add_argument("--linux", action="store_true", help="on Linux, in the image `sg-server`")
    parser.add_argument("--only", choices=["sg"], help="only the builds of SG, to hold one compiler to another")
    a = parser.parse_args()
    if a.short and not a.check:
        sys.exit("--short goes with --check")
    if a.self_test and not a.linux:
        return self_test()
    if a.tables:
        for path in a.tables:
            report(json.loads(Path(path).read_text(encoding="utf-8")))
        return
    seed = a.seed if a.seed is not None else random.SystemRandom().randrange(1 << 32)
    named = set(a.trials)
    a.trials = [t for word in a.trials for t in (TRIALS_CASES if word == "public" else [word]) if word != "public" or t.startswith("public/")]
    trials = a.trials or [t for t in TRIALS_CASES if not a.closing or "closing" in TRIALS_CASES[t]]
    if a.closing and any("closing" not in TRIALS_CASES[t] for t in trials):
        sys.exit("only these have a second input: " + ", ".join(t for t in TRIALS_CASES if "closing" in TRIALS_CASES[t]))
    if a.linux:
        options = [w for w in sys.argv[1:] if w != "--linux" and w not in named]
        # Those that need the network set up otherwise have a container of their own.
        apart = [t for t in trials if t in DRAWS_ITS_PORT and not a.self_test]
        codes = []
        for group, settings in (([t for t in trials if t not in apart], ()), (apart, (PORTS_OF_CONNECTIONS,))):
            if group:
                crossed = [t for t in group if (TRIALS / t / "go").exists() and t not in GO_WITH_C and not a.self_test]
                programs = [(path, TRIALS / t / "go", flags) for t in crossed for _, path, flags in go_builds(t)]
                codes.append(on_linux("trials/measure.py", [*options, *([] if a.self_test else group)], programs, "results", settings))
        sys.exit(max(codes))
    trials = without_drawn_ports(trials, named)
    os.environ["TZ"] = "Europe/Istanbul"
    for name in ("SG_LOG", "RUST_LOG", "SG_TRIAL_MISSING"):
        os.environ.pop(name, None)
    os.environ["SG_TRIAL_TEXT"] = "/usr/local/bin:/usr/bin:/bin:/opt/sg/bin:/home/ayşe/.local/bin"
    os.environb[b"SG_TRIAL_BYTES"] = b"caf\xe9"
    build_sg()
    make_inputs()
    all_ok = True
    for trial in trials:
        cases = TRIALS_CASES[trial]
        if trial in ("std/net", "std/tls", "public/http-server"):
            allow_open_files()
        built = build(trial, a.only == "sg", tuned=not a.check)
        if trial in peers.USED_BY:
            PEERS.append(peers.Peers(OUT, run, PEER_FILES))
        if trial in postgres.USED_BY:
            SERVERS.append(postgres.Postgres(OUT))
            print(f"  {trial}: asks PostgreSQL {SERVERS[0].version}")
        notes = {}
        measured_cases = [] if a.short else cases["closing" if a.closing else "measure"]
        all_ok &= check(trial, built, cases["check"] + measured_cases, notes)
        if MACOS and trial in DRAWS_ITS_PORT and not a.check:
            print(f"  {trial}: measured on Linux alone (`--linux`)")
        elif all_ok and not a.check:
            taken = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
            measured = measure(trial, built, measured_cases, a.runs, seed)
            counts, about = source_lines(trial, built), machine()
            if SERVERS:
                about["tools"]["postgres"] = SERVERS[0].version
            result = {"trial": trial, "closing": a.closing, "taken": taken, "seed": seed, **about, "builds": {
                b: {"built": HOW.get(b), "size": None if b in REFERENCE_NAMES else stripped_size(path), "lines": counts.get(b)}
                for b, path in built.items()}, "notes": notes, "cases": measured}
            keep(result)
            report(result)
        if PEERS:
            running = PEERS.pop()
            running.stop()
            if running.said():
                all_ok = False
                print(f"  WRONG {trial}: nginx complained:\n{running.said()[:2000]}")
        if SERVERS:
            running = SERVERS.pop()
            complained = running.said()
            running.stop()
            if complained:
                all_ok = False
                print(f"  WRONG {trial}: PostgreSQL complained:\n{complained[:2000]}")
    sys.exit(0 if all_ok else 1)


if __name__ == "__main__":
    main()
