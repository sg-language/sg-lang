#!/usr/bin/env python3
"""How soon a store is there again that fell with a log of 1 GB (choice 4534): `trials/kv` in SG, Go and Rust is started on that log with a
question waiting for it, and what counts is the time until its answer, with the processor and the memory that took. README.md beside this file
says what the store is and why the log looks as it does. Run from the repository's root:

    python3 trials/kv/reload.py               ten rounds on the first log
    python3 trials/kv/reload.py --linux       the same in the image `sg-server` (podman)
    python3 trials/kv/reload.py --closing     the second log, when the module is closed
    python3 trials/kv/reload.py --check       only that each store answers what its log says, from short forms of both logs, and leaves them as they were
    python3 trials/kv/reload.py --self-test   only the arithmetic
    python3 trials/kv/reload.py --list        the logs, nothing started
    python3 trials/kv/reload.py --only SG,Go  only these builds
    python3 trials/kv/reload.py --rounds 3    three rounds instead of ten
    python3 trials/kv/reload.py --tables FILE the tables again from the numbers of a run, nothing tried
    SG_COMPILER=path python3 trials/kv/reload.py   the same with another build of sg

The question is a `GET` of the key of the last record of the log, so the answer is right only where the whole log was read. It lies in the input of
the store before the store is started, and the time runs from that start. The log is in the memory of the system by then: a round that does not
count comes first. Then the input is closed, and the store must end with 0, having said nothing else and left its log as it was. The most
memory is what the store held when it answered on Linux (`VmHWM`), and in its whole life on macOS (`wait4`).
"""
import argparse
import contextlib
import datetime
import io
import json
import mmap
import os
import random
import shutil
import signal
import statistics
import struct
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent)]

import measure  # noqa: E402
from measure import MACOS  # noqa: E402

OUT = measure.OUT / "kv-reload"
RUNS = measure.OUT / "kv-reload-runs"
NAMES = ["SG", "Go", "Rust"]
ROUNDS = 10
# How long a store may take from its start to its end, before it is ended and said to hang.
LIMIT = 300
CHANGED = "it did not leave its log as it was"
HEAD = struct.Struct("<IBII")
MB = 1 << 20

# The logs: what `measure.py` calls each, what the tables say of it, and its short form in a check, which has as many records for each key:
# the keys, the part of the records that are deletes, the length of a value.
LOGS = [("kv-log-1g", "A log of 1 GB of records that are alike: a million keys, values of 100 bytes, a record in twenty a delete",
         (4_000, 0.05, lambda draw: 100)),
        ("kv-log-uneven", "A log of 1 GB of records of every length: half a million keys, values of 1 to 10,000 bytes, a record in four a delete",
         (2_000, 0.25, lambda draw: round(10 ** (4 * draw.random()))))]
SHORT = 4 * MB


# ---- a log

def records(log):
    """(op, where its key begins, where its value begins, where the record ends) of each record of a log that is whole."""
    at, size = 0, len(log)
    while at < size:
        _, op, key, value = HEAD.unpack_from(log, at)
        yield op, at + HEAD.size, at + HEAD.size + key, at + HEAD.size + key + value
        at += HEAD.size + key + value
    assert at == size, f"the log ends in the middle of a record, at {at:,} of {size:,}"


def last_of(path):
    """The key of the last record of a log, what a store answers to a `GET` of it, and how many records the log has."""
    with open(path, "rb") as f, mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ) as log:
        count, last = 0, None
        for last in records(log):
            count += 1
        op, key, value, end = last
        return log[key:value], said_of(log[value:end] if op == 1 else None), count


def held(path):
    """What a store holds that has read a log: key -> value."""
    found = {}
    with open(path, "rb") as f, mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ) as log:
        for op, key, value, end in records(log):
            if op == 1:
                found[log[key:value]] = log[value:end]
            else:
                found.pop(log[key:value], None)
    return found


def said_of(value):
    return b"(nil)\n" if value is None else value + b"\n"


def short(name, path):
    """The short form of a log, written to `path`: the same draws over fewer keys."""
    keys, deletes, length = next(form for known, _, form in LOGS if known == name)
    draw = random.Random(f"{measure.KV_SEED}-short-{name}")
    pool = measure.kv_pool(draw)
    written = 0
    with open(path, "wb") as f:
        while written < SHORT:
            key = b"key:%012d" % draw.randrange(keys)
            record = measure.kv_record(2, key, b"") if draw.random() < deletes else measure.kv_record(1, key, measure.kv_value(draw, pool, length(draw)))
            f.write(record)
            written += len(record)
    return path


# ---- a start

def used(pid):
    """The seconds of the processor a program has taken so far, where the system tells that of a program that still runs."""
    if MACOS:
        return None
    fields = Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()
    return (int(fields[11]) + int(fields[12])) / os.sysconf("SC_CLK_TCK")


def most(pid):
    """The most memory a program has held so far, in bytes. What `wait4` tells of that on Linux counts what Python held when it started the
    program (choice 4124), which is a log of 1 GB here."""
    if MACOS:
        return None
    return next(int(line.split()[1]) * 1024 for line in Path(f"/proc/{pid}/status").read_text().splitlines() if line.startswith("VmHWM:"))


def one(program, folder, key, right, limit=LIMIT):
    """A store started in `folder`, whose log is there, with a `GET` of `key` waiting in its input: the numbers of the tables, and in `fell` what
    it did wrong, nothing where it was there again as it must be."""
    log = folder / "log"
    before = log.stat()
    ours, theirs = os.pipe()[::-1]
    os.write(ours, b"GET " + key + b"\n")
    hung, spent, peak = [], None, None

    def end():
        hung.append(f"it was ended after {limit} s")
        store.kill()

    with tempfile.TemporaryFile() as errors:
        began = time.monotonic()
        store = subprocess.Popen([str(program), str(folder)], stdin=theirs, stdout=subprocess.PIPE, stderr=errors)
        os.close(theirs)
        watch = threading.Timer(limit, end)
        watch.start()
        try:
            answer = store.stdout.readline()
            first = time.monotonic() - began
            with contextlib.suppress(OSError):
                spent, peak = used(store.pid), most(store.pid)
            os.close(ours)
            closed = time.monotonic()
            more = store.stdout.read()
            _, status, usage = os.wait4(store.pid, 0)
            ended = time.monotonic() - closed
        finally:
            watch.cancel()
        store.stdout.close()
        store.returncode = os.waitstatus_to_exitcode(status)
        errors.seek(0)
        told = errors.read()
    fell = list(hung)
    if answer != right:
        fell.append(apart(answer, right))
    if more:
        fell.append(f"it said more than it was asked: {shown(more)}")
    if store.returncode != 0 and not hung:
        fell.append(f"it ended with {store.returncode}")
    if told:
        fell.append(f"it said on its standard error: {told.decode(errors='replace').strip()[:300]}")
    beside = sorted(entry.name for entry in folder.iterdir() if entry.name != "log")
    for name in beside:
        (folder / name).unlink()
    after = log.stat() if log.exists() else None
    if beside or after is None or (after.st_size, after.st_mtime_ns, after.st_ino) != (before.st_size, before.st_mtime_ns, before.st_ino):
        fell.append(CHANGED + (f", and left {', '.join(beside)} beside it" if beside else ""))
    return {"first": first, "until": spent, "processor": usage.ru_utime + usage.ru_stime, "peak": usage.ru_maxrss if MACOS else peak,
            "end": ended, "fell": fell}


def shown(text):
    return repr(text[:60] + b"..." if len(text) > 60 else text)[1:] if text else "nothing"


def apart(answer, right):
    """How a first answer is not the one the log says."""
    if not answer or not answer.endswith(b"\n"):
        return f"its first answer was {shown(answer)}, of {len(answer)} bytes with no end of a line, and the log says {shown(right)}, of {len(right)}"
    at = next((n for n, (a, b) in enumerate(zip(answer, right)) if a != b), min(len(answer), len(right)))
    return f"its first answer is not what the log says from byte {at} on: {shown(answer[at:])} of {len(answer)} bytes, and the log says {shown(right[at:])} of {len(right)}"


def folder_of(log, copied=False):
    """A folder of a store, made anew, with `log` in it: the file itself under another name, or a copy where a check looks at its bytes afterwards."""
    folder = OUT / "store"
    shutil.rmtree(folder, ignore_errors=True)
    folder.mkdir(parents=True)
    if not copied:
        with contextlib.suppress(OSError):
            os.link(log, folder / "log")
    if not (folder / "log").exists():
        shutil.copyfile(log, folder / "log")
    return folder


# ---- the check

def unfit(build, program, name):
    """What a store does wrong on the short form of a log: the start the tables are made of, and then a start with many questions, held to what
    Python reads from that log."""
    made = short(name, OUT / f"short-{name}.bin")
    key, right, _ = last_of(made)
    folder = folder_of(made, copied=True)
    found = one(program, folder, key, right, limit=30)["fell"]
    if (folder / "log").read_bytes() != made.read_bytes():
        found.append("the bytes of its log are not what they were")
    keys, _, _ = next(form for known, _, form in LOGS if known == name)
    model, draw = held(made), random.Random(name)
    # Some of them were never set.
    asked = [b"key:%012d" % draw.randrange(keys + keys // 10) for _ in range(500)]
    done = subprocess.run([str(program), str(folder)], input=b"".join(b"GET " + k + b"\n" for k in asked), capture_output=True, timeout=30)
    said = b"".join(said_of(model.get(k)) for k in asked)
    if (done.returncode, done.stdout, done.stderr) != (0, said, b""):
        lines, theirs = said.split(b"\n"), done.stdout.split(b"\n")
        odd = next((n for n, (a, b) in enumerate(zip(lines, theirs)) if a != b), min(len(lines), len(theirs)))
        found.append(f"of {len(asked)} questions it ended with {done.returncode}, having answered {len(theirs) - 1}; the first that is not right is that for "
                     f"{asked[min(odd, len(asked) - 1)].decode()}; {done.stderr.decode(errors='replace').strip()[:300]}")
    return [f"{build}, {name}: {why}" for why in found]


# ---- the tables

SHOWN = [("From its start to its first answer, s", "first", "{:.3f}"), ("The time of the processor until then, s", "until", "{:.2f}"),
         ("The time of the processor in all, s", "processor", "{:.3f}"), ("The most memory, MB", "peak", "{:,.0f}"),
         ("From the close of its input to its end, s", "end", "{:.3f}")]


def report(result):
    builds = list(result["builds"])
    print(f"\nOn {result['machine']['system']}, {result['machine']['architecture']}, medians of {len(result['rounds'])}. A store that was not there again "
          f"in one round was not there again.")
    print(f"\n### reload\n\n{result['log']}; {result['records']:,} records.\n")
    print("| | " + " | ".join(builds) + " |\n|---|" + "---:|" * len(builds))
    runs = {b: [r[b] for r in result["rounds"]] for b in builds}
    fell = {b: sum(bool(r["fell"]) for r in runs[b]) for b in builds}
    print("| It was there again | " + " | ".join(f"**no**, {fell[b]} of {len(runs[b])}" if fell[b] else "yes" for b in builds) + " |")
    for what, key, written in SHOWN:
        seen = {b: [r[key] / (MB if key == "peak" else 1) for r in runs[b] if r[key] is not None] for b in builds}
        if any(seen.values()):
            print(f"| {what} | " + " | ".join(written.format(statistics.median(some)) if some else "—" for some in seen.values()) + " |")
    for b in builds:
        for why in sorted({w for r in runs[b] for w in r["fell"]}):
            print(f"\n{b}: {why}.")


def self_test():
    OUT.mkdir(parents=True, exist_ok=True)
    path = OUT / "self-test.bin"
    wrote = [(1, b"a", b"one"), (1, b"b", b"two words"), (2, b"a", b""), (1, b"c", b""), (2, b"zz", b""), (1, b"b", b"three")]
    path.write_bytes(b"".join(measure.kv_record(*record) for record in wrote))
    assert last_of(path) == (b"b", b"three\n", 6), last_of(path)
    assert held(path) == {b"b": b"three", b"c": b""}, held(path)
    path.write_bytes(path.read_bytes() + measure.kv_record(2, b"c", b""))
    assert last_of(path) == (b"c", b"(nil)\n", 7), last_of(path)
    path.write_bytes(path.read_bytes()[:-3])
    try:
        last_of(path)
    except (AssertionError, struct.error):
        pass
    else:
        raise AssertionError("a log cut in its last record was read as a whole one")
    # A short form is the same each time, has a record for each of its keys and more, and ends where a record ends.
    for name, _, (keys, deletes, _) in LOGS:
        made = short(name, path)
        again = made.read_bytes()
        assert short(name, path).read_bytes() == again and SHORT <= len(again) < SHORT + 10_100
        key, right, count = last_of(made)
        model = held(made)
        assert right == said_of(model.get(key)) and count > keys and 0 < len(model) <= keys, (name, count, len(model))
    shutil.rmtree(OUT)
    assert shown(b"") == "nothing" and shown(b"x" * 70) == "'" + "x" * 60 + "...'"
    assert apart(b"abcd\n", b"abXd\n") == "its first answer is not what the log says from byte 2 on: 'cd\\n' of 5 bytes, and the log says 'Xd\\n' of 5"
    assert "from byte 3 on: '\\n' of 4 bytes, and the log says 'd\\n' of 5" in apart(b"abc\n", b"abcd\n")
    assert apart(b"", b"(nil)\n").startswith("its first answer was nothing, of 0 bytes with no end of a line") and "with no end of a line" in apart(b"ab", b"ab\n")
    run = {"first": 2.0, "until": 1.9, "processor": 2.5, "peak": 300 * MB, "end": 0.25, "fell": []}
    result = {"builds": {"SG": "", "Go": ""}, "log": LOGS[0][1], "records": 8_100_000, "machine": {"system": "Linux", "architecture": "arm64"},
              "rounds": [{"SG": run, "Go": {**run, "first": 3.0, "until": None}},
                         {"SG": {**run, "first": 4.0}, "Go": {**run, "first": 5.0, "until": None, "fell": ["it ended with 1"]}},
                         {"SG": {**run, "first": 1.0}, "Go": {**run, "first": 9.0, "until": None}}]}
    with contextlib.redirect_stdout(io.StringIO()) as written:
        report(result)
    for line in ("medians of 3.", "a record in twenty a delete; 8,100,000 records.", "| It was there again | yes | **no**, 1 of 3 |",
                 "| From its start to its first answer, s | 2.000 | 5.000 |", "| The time of the processor until then, s | 1.90 | — |",
                 "| The most memory, MB | 300 | 300 |", "| From the close of its input to its end, s | 0.250 | 0.250 |", "Go: it ended with 1."):
        assert line in written.getvalue(), written.getvalue()
    print("a log is read as a store reads it, and the arithmetic holds")


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--linux", action="store_true", help="on Linux, in the image `sg-server`")
    parser.add_argument("--closing", action="store_true", help="the second log in place of the first")
    parser.add_argument("--check", action="store_true", help="only that each store answers what its log says, from short forms of both logs")
    parser.add_argument("--self-test", action="store_true", help="only the arithmetic")
    parser.add_argument("--list", action="store_true", help="the logs, nothing started")
    parser.add_argument("--only", default="", help="only these builds, with commas between them")
    parser.add_argument("--rounds", type=int, default=ROUNDS)
    parser.add_argument("--seed", type=int, default=None, help="the seed the order of the builds is drawn from")
    parser.add_argument("--tables", nargs="+", metavar="FILE", help="the tables of runs kept, nothing tried")
    a = parser.parse_args()
    if a.self_test:
        self_test()
        return
    if a.tables:
        for path in a.tables:
            report(json.loads(Path(path).read_text(encoding="utf-8")))
        return
    if a.list:
        for _, what, _ in LOGS:
            print(what)
        return
    names = a.only.split(",") if a.only else NAMES
    if unknown := set(names) - set(NAMES):
        sys.exit(f"no build is called {', '.join(sorted(unknown))}; there are {', '.join(NAMES)}")
    if a.linux:
        programs = [(path, HERE / "go", flags) for _, path, flags in measure.go_builds("kv")]
        sys.exit(measure.on_linux("trials/kv/reload.py", [w for w in sys.argv[1:] if w != "--linux"], programs, RUNS.name))
    OUT.mkdir(parents=True, exist_ok=True)
    every = measure.build("kv")
    built = {name: every[name] for name in NAMES if name in names}
    if a.check:
        wrong = [why for name, _, _ in LOGS for build, program in built.items() for why in unfit(build, program, name)]
        shutil.rmtree(OUT, ignore_errors=True)
        if wrong:
            sys.exit("\n".join(wrong))
        print("every store answers what its log says, and leaves the log as it was")
        return
    name, what, _ = LOGS[1 if a.closing else 0]
    log = measure.kv_input(name)
    key, right, count = last_of(log)
    folder = folder_of(log)
    seed = a.seed if a.seed is not None else random.SystemRandom().randrange(1 << 32)
    draw = random.Random(seed)
    taken = datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    rounds = []
    try:
        # The first round brings the log into the memory of the system, and does not count.
        for i in range(a.rounds + 1):
            seen = {build: one(built[build], folder, key, right) for build in draw.sample(list(built), len(built))}
            if changed := [build for build in seen if any(why.startswith(CHANGED) for why in seen[build]["fell"])]:
                # The log in the folder is the file of the input itself, and every later start would read what this one left.
                sys.exit(f"{', '.join(changed)} changed the log it was given: {'; '.join(seen[changed[0]]['fell'])}. Remove {log}; the next run makes it anew")
            if i:
                rounds.append({build: seen[build] for build in built})
            print(f"  {f'round {i} of {a.rounds}' if i else 'the round that does not count'}: " + ", ".join(f"{build} {seen[build]['first']:.2f} s" + (" (fell)" if seen[build]["fell"] else "") for build in built),
                  file=sys.stderr, flush=True)
    finally:
        shutil.rmtree(OUT, ignore_errors=True)
    result = {"log": what, "records": count, "taken": taken, "seed": seed, "closing": a.closing, **measure.machine(),
              "builds": {build: measure.HOW.get(build, "") for build in built}, "rounds": rounds}
    path = RUNS / f"reload{'-closing' if a.closing else ''}-{sys.platform}-{taken}.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(result, indent=1) + "\n", encoding="utf-8")
    print(f"  every number is in {path}", file=sys.stderr, flush=True)
    report(result)


if __name__ == "__main__":
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(1))
    main()
