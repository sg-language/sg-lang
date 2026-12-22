#!/usr/bin/env python3
"""What a service that lives long holds of memory: while it works, the moment its work ends, a second later and ten
seconds later, three times over (choice 4076). The service is `core sessions` in SG, Go and Rust
(`trials/core/*/sessions.*`); this script tells it on its input what to do and looks at it from outside. Run from the
repository's root:

    python3 trials/memory.py               measured, five rounds, on this machine
    python3 trials/memory.py --linux       the same on Linux in the image `sg-server` (podman)
    python3 trials/memory.py --closing     the second input, when the module is closed
    python3 trials/memory.py --check       only that every build answers the same, on a small input
    python3 trials/memory.py --self-test   what it reads of a process, held to one whose memory is known
    python3 trials/memory.py --rounds 1    one round instead of five
    python3 trials/memory.py --tables FILE the tables again from the numbers of a run, nothing measured
    SG_COMPILER=path python3 trials/memory.py   the same with another build of sg

A round starts every build once. They live side by side, and one at a time works: the next begins when the one before it
waits, so that no two take each other's time and the seconds of waiting are those of all of them. The order in which they
come is drawn anew for each round. What is taken, from the system and not from the program:

- the memory held. On macOS the footprint (`phys_footprint`), the number macOS itself judges a program by: pages a
  program gave back can stay in its resident set until another wants them, and would be counted there. On Linux the
  resident set without what was given back and not taken yet (`Rss` less `LazyFree` of `smaps_rollup`);
- the most held in the work of a turn, which the system keeps (`ri_interval_max_phys_footprint`, `VmHWM`), both set
  back before each turn;
- the time on the clock and the time of the processor of the work of a turn, and the time of the processor of the ten
  seconds in which the program was asked for nothing.
"""
import argparse
import concurrent.futures
import ctypes
import datetime
import json
import os
import random
import shutil
import statistics
import subprocess
import sys
import threading
import time
from pathlib import Path

import measure
from measure import LINE, MACOS, ROOT, TRIALS

OUT = measure.OUT / "memory"
TURNS = 3
WORDS = ["fill", "serve", "expire"]
# Seconds after the end of the work at which the memory is looked at; the last is how long nothing is asked.
AFTER = [0, 1, 10]
# Sessions, requests in a turn, and which sessions are used: the first input and the one run when the module is closed.
FIRST, SECOND, SMALL = (["1000000", "1000000", "scattered"], ["2000000", "1000000", "newest"], ["2000", "10000", "scattered"])
# A turn that has not ended after this is not going to.
HUNG_SECONDS = 120


class Usage(ctypes.Structure):
    """`struct rusage_info_v4` of macOS's `sys/resource.h`."""
    _fields_ = [("uuid", ctypes.c_uint8 * 16)] + [(name, ctypes.c_uint64) for name in (
        "user_time system_time pkg_idle_wkups interrupt_wkups pageins wired_size resident_size phys_footprint proc_start_abstime "
        "proc_exit_abstime child_user_time child_system_time child_pkg_idle_wkups child_interrupt_wkups child_pageins "
        "child_elapsed_abstime diskio_bytesread diskio_byteswritten cpu_time_qos_default cpu_time_qos_maintenance "
        "cpu_time_qos_background cpu_time_qos_utility cpu_time_qos_legacy cpu_time_qos_user_initiated "
        "cpu_time_qos_user_interactive billed_system_time serviced_system_time logical_writes lifetime_max_phys_footprint "
        "instructions cycles billed_energy serviced_energy interval_max_phys_footprint runnable_time").split()]


class Timebase(ctypes.Structure):
    _fields_ = [("numerator", ctypes.c_uint32), ("denominator", ctypes.c_uint32)]


if MACOS:
    LIBC = ctypes.CDLL(None, use_errno=True)
    TIMEBASE = Timebase()
    LIBC.mach_timebase_info(ctypes.byref(TIMEBASE))


def usage(pid):
    taken = Usage()
    if LIBC.proc_pid_rusage(pid, 4, ctypes.byref(taken)) != 0:
        raise OSError(ctypes.get_errno(), "proc_pid_rusage")
    return taken


def look(pid):
    """What the process holds now, in bytes, and the seconds of the processor it has taken since it started."""
    if MACOS:
        taken = usage(pid)
        ticks = taken.user_time + taken.system_time
        return {"held": taken.phys_footprint, "resident": taken.resident_size,
                "processor": ticks * TIMEBASE.numerator / TIMEBASE.denominator / 1e9}
    sizes = {}
    for line in Path(f"/proc/{pid}/smaps_rollup").read_text().splitlines()[1:]:
        name, size = line.split(":")
        sizes[name] = int(size.split()[0]) * 1024
    # The clock of the processor of another process (`clock_getcpuclockid`), finer than the hundredths in `/proc/PID/stat`.
    return {"held": sizes["Rss"] - sizes["LazyFree"], "resident": sizes["Rss"], "processor": time.clock_gettime((~pid << 3) | 2)}


def forget_most(pid):
    """Sets back the most the process has held to what it holds now."""
    if MACOS:
        if LIBC.proc_reset_footprint_interval(pid) != 0:
            raise OSError(ctypes.get_errno(), "proc_reset_footprint_interval")
    else:
        Path(f"/proc/{pid}/clear_refs").write_text("5")


def most(pid):
    if MACOS:
        return usage(pid).interval_max_phys_footprint
    status = Path(f"/proc/{pid}/status").read_text()
    return next(int(l.split()[1]) * 1024 for l in status.splitlines() if l.startswith("VmHWM:"))


def ask(process, word):
    process.stdin.write(word + "\n")
    process.stdin.flush()
    return process.stdout.readline().rstrip("\n")


def live(program, words, at_work, wait=True):
    """One life of the service: what it answered, and what was seen of it in each turn."""
    process = subprocess.Popen([program, "sessions", *words], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
    watch = threading.Timer(HUNG_SECONDS * TURNS, process.kill)
    watch.start()
    try:
        answers = [process.stdout.readline().rstrip("\n")]
        seen = {"start": look(process.pid)["held"], "turns": []}
        for _ in range(TURNS):
            with at_work:
                forget_most(process.pid)
                before, began = look(process.pid), time.perf_counter()
                answers += [ask(process, word) for word in WORDS]
                ended = time.perf_counter()
                after = look(process.pid)
                turn = {"seconds": ended - began, "processor": after["processor"] - before["processor"],
                        "most": max(most(process.pid), after["held"]), "after": {}}
            for at in AFTER if wait else []:
                time.sleep(max(0.0, ended + at - time.perf_counter()))
                now = after if at == 0 else look(process.pid)
                turn["after"][str(at)] = {"held": now["held"], "resident": now["resident"]}
                turn["idle"] = now["processor"] - after["processor"]
            seen["turns"].append(turn)
        process.stdin.close()
        if process.wait() != 0 or "" in answers:
            sys.exit(f"{program} ended with {process.returncode}, having answered {answers}")
        return answers, seen
    finally:
        watch.cancel()
        process.kill()


def build(linux_go=False):
    """The builds: name -> (path, how it was built). Go is not in the image, so its program for Linux is built outside."""
    OUT.mkdir(parents=True, exist_ok=True)
    core = TRIALS / "core"
    sg = ("SG", OUT / "core-sg", [measure.SG, "build", core / "sg", "--release", "-o", OUT / "core-sg"], ROOT, "sg build --release")
    go = ("Go", OUT / "core-go", ["go", "build", "-o", OUT / "core-go", "."], core / "go", "go build")
    if linux_go:
        measure.run(go[2], cwd=go[3], env={**os.environ, "GOOS": "linux", "CGO_ENABLED": "0"})
        return None
    rust = []
    for name, features in [("Rust", []), *measure.RUST_FEATURES["core"]]:
        for name, features in [(name, features), (f"{name} tuned", [*features, *measure.TUNED])]:
            target = OUT / ("cargo-" + name.lower().replace(" ", "-"))
            rust.append((name, target / "release" / "core", ["cargo", "build", "--release", "--quiet", *features, "--target-dir", target],
                         core / "rust", " ".join(["cargo build --release", *features])))
    wanted = [sg, *([go] if shutil.which("go") else []), *rust]
    with concurrent.futures.ThreadPoolExecutor() as pool:
        list(pool.map(lambda one: measure.run(one[2], cwd=one[3]), wanted))
    builds = {name: (path, how) for name, path, _, _, how in wanted}
    if "Go" not in builds:
        builds["Go"] = (OUT / "core-go", go[4])
    return builds


def round_of(builds, order, words, wait=True):
    """Every build once, side by side, one at a time at work; they must answer the same."""
    at_work = threading.Lock()
    with concurrent.futures.ThreadPoolExecutor(len(order)) as pool:
        lives = {name: pool.submit(live, builds[name][0], words, at_work, wait) for name in order}
        lives = {name: life.result() for name, life in lives.items()}
    said = {name: answers for name, (answers, _) in lives.items()}
    if any(answers != said["SG"] for answers in said.values()):
        sys.exit("the builds do not answer the same:\n" + "\n".join(f"{name}: {answers}" for name, answers in said.items()))
    return {name: seen for name, (_, seen) in lives.items()}


def self_test():
    """What is read of a process, held to one that takes 64 MB, gives it back, and works for half a second."""
    child = """
import mmap, sys, time
for word in sys.stdin:
    if word == "take\\n":
        block = mmap.mmap(-1, 64 << 20)
        for _ in range(64): block.write(b"x" * (1 << 20))
    elif word == "give\\n":
        block.close()
    else:
        end = time.process_time() + 0.5
        while time.process_time() < end: pass
    print("done", flush=True)
"""
    process = subprocess.Popen([sys.executable, "-c", child], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
    try:
        size, near = 64 << 20, 8 << 20
        ask(process, "work")
        start = look(process.pid)
        ask(process, "take")
        taken = look(process.pid)
        ask(process, "give")
        given, peak = look(process.pid), most(process.pid)
        assert abs(taken["held"] - start["held"] - size) < near, (start, taken)
        # Linux counts the most in batches of pages, so it can stand a little under what the pages told.
        assert abs(given["held"] - start["held"]) < near and abs(peak - taken["held"]) < near, (start, taken, given, peak)
        forget_most(process.pid)
        assert most(process.pid) < start["held"] + near, (start, most(process.pid))
        before = look(process.pid)["processor"]
        ask(process, "work")
        assert 0.45 < look(process.pid)["processor"] - before < 0.7
        idle = look(process.pid)["processor"]
        time.sleep(0.5)
        assert look(process.pid)["processor"] - idle < 0.01
    finally:
        process.kill()
    print("what is read of a process holds")


def rows_of(result):
    """The rows of the tables: (what, unit, a function of what was seen of one life)."""
    megabytes = 1 / 1048576
    held = [("At the start", lambda s: s["start"] * megabytes)]
    work = []
    for t in range(TURNS):
        held.append((f"Turn {t + 1}: the most while it works", lambda s, t=t: s["turns"][t]["most"] * megabytes))
        for at in AFTER:
            what = "the moment its work ends" if at == 0 else f"{at} s later"
            held.append((f"Turn {t + 1}: {what}", lambda s, t=t, at=at: s["turns"][t]["after"][str(at)]["held"] * megabytes))
    work.append(("Its work, on the clock", lambda s: sum(t["seconds"] for t in s["turns"])))
    work.append(("Its work, of the processor", lambda s: sum(t["processor"] for t in s["turns"])))
    work.append((f"{TURNS} times {AFTER[-1]} s of waiting, of the processor", lambda s: sum(t["idle"] for t in s["turns"])))
    return held, work


def report(result):
    names = list(result["builds"])
    held, work = rows_of(result)
    print(f"\n### core sessions {' '.join(result['words'])}, on {result['machine']['system']}\n")
    print(f"Memory in MB, medians of {len(result['rounds'])}; time in seconds.\n")
    print("| | " + " | ".join(names) + " | SG / the best of Go and Rust |\n|---|" + "---:|" * (len(names) + 1))
    for rows, shown in ((held, "{:.1f}"), (work, "{:.3f}")):
        for what, of in rows:
            middle = {name: statistics.median(of(r[name]) for r in result["rounds"]) for name in names}
            best = min((name for name in names if name != "SG"), key=middle.get)
            # Below a hundredth of a second of waiting a ratio says nothing.
            small = rows is work and max(middle["SG"], middle[best]) < 0.01
            ratio = middle["SG"] / middle[best] if middle[best] and not small else None
            told = "—" if ratio is None else f"**{ratio:.2f}** ({best})" if ratio > LINE else f"{ratio:.2f} ({best})"
            print(f"| {what} | " + " | ".join(shown.format(middle[name]) for name in names) + f" | {told} |")


def on_linux(argv):
    """Runs this script in the image `sg-server`, the repository copied in; Go's program is built here for it."""
    build(linux_go=True)
    folder = measure.OUT / "memory-linux"
    folder.mkdir(parents=True, exist_ok=True)
    measure.fresh_copy(OUT / "core-go", folder / "core-go")
    inner = ("cd /src && tar --exclude=./interpreter/target --exclude=./graphify-out --exclude=./trials/target --exclude=./fuzz/target "
             "-cf - . | tar -xf - -C ~/work && cd ~/work && mkdir -p trials/target/memory/results && "
             "cp /results/core-go trials/target/memory/ && python3 trials/memory.py " + " ".join(argv) +
             " && cp trials/target/memory/results/* /results/")
    return subprocess.run(["podman", "run", "--rm", "-v", f"{ROOT}:/src:ro", "-v", "sg-linux-target:/home/sg/work/interpreter/target",
                           "-v", "sg-server-cargo:/home/sg/.cargo/registry", "-v", f"{folder}:/results",
                           "localhost/sg-server", "bash", "-c", inner]).returncode


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--linux", action="store_true", help="on Linux, in the image `sg-server`")
    parser.add_argument("--closing", action="store_true", help="the second input in place of the first")
    parser.add_argument("--check", action="store_true", help="only that every build answers the same")
    parser.add_argument("--self-test", action="store_true", help="only what is read of a process, held to one that is known")
    parser.add_argument("--rounds", type=int, default=5, help="rounds that count")
    parser.add_argument("--seed", type=int, default=None, help="the seed the order of the builds is drawn from")
    parser.add_argument("--tables", nargs="+", metavar="FILE", help="the tables of runs kept, nothing measured")
    a = parser.parse_args()
    if a.tables:
        for path in a.tables:
            report(json.loads(Path(path).read_text(encoding="utf-8")))
        return 0
    if a.self_test:
        self_test()
        return 0
    if a.linux:
        return on_linux([w for w in sys.argv[1:] if w != "--linux"])
    measure.build_sg()
    builds = build()
    if a.check:
        round_of(builds, list(builds), SMALL, wait=False)
        print("every build answers the same")
        return 0
    seed = a.seed if a.seed is not None else random.SystemRandom().randrange(1 << 32)
    draw = random.Random(seed)
    words = SECOND if a.closing else FIRST
    taken = datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    rounds = []
    for i in range(a.rounds):
        order = draw.sample(list(builds), len(builds))
        rounds.append(round_of(builds, order, words))
        print(f"  round {i + 1} of {a.rounds}", file=sys.stderr, flush=True)
    names = ["SG", "Go", *[name for name in builds if name.startswith("Rust")]]
    result = {"words": words, "turns": TURNS, "taken": taken, "seed": seed, **measure.machine(),
              "builds": {name: builds[name][1] for name in names}, "rounds": rounds}
    path = OUT / "results" / f"memory{'-closing' if a.closing else ''}-{sys.platform}-{taken}.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(result, indent=1) + "\n", encoding="utf-8")
    print(f"  every number is in {path}", file=sys.stderr, flush=True)
    report(result)
    return 0


if __name__ == "__main__":
    sys.exit(main())
