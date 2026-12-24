#!/usr/bin/env python3
"""How long a service lets its users wait while it has much to do, and what that costs of the processor and of memory
(choice 4095). The service is `tasks service` in SG, Go and Rust (`trials/tasks/*/service.*`): requests come at a steady
rate, whether the ones before are answered or not, and each answer is timed from the moment its request should have come.
Run from the repository's root:

    python3 trials/service.py               measured, five rounds
    python3 trials/service.py --linux       the same on Linux in the image `sg-server` (podman), at six tenths of the rates
    python3 trials/service.py --closing     the second input, when the module is closed: a quiet hour, and one nearly full
    python3 trials/service.py --check       only that every build answers the same, at a low rate
    python3 trials/service.py --self-test   only the reading of what a program tells and the arithmetic of the tables
    python3 trials/service.py --rounds 1    one round instead of five
    python3 trials/service.py --tables FILE the tables again from the numbers of a run, nothing measured
    SG_COMPILER=path python3 trials/service.py   the same with another build of sg

In a round every build serves alone, once at each rate, in an order drawn anew, after one round that does not count. The
program itself tells how long its answers took: the middle one, the one 99 of 100 are quicker than, the one 999 of 1000
are, and the longest. The time of the processor and the most memory held are the system's, of the whole process, the
asking included; the seconds on the clock are given by the rate and are not shown.
"""
import argparse
import datetime
import json
import random
import re
import statistics
import sys
from pathlib import Path

import measure
from measure import LINE

OUT = measure.OUT / "service"
SECONDS = 5
# (requests a second on the Mac these are measured on, which service). A tenth of the requests of `long` compute for 5 ms,
# all of those of `short` for 0.2 ms, so the first input asks for ten and eight cores' work of the Mac's sixteen. The second
# asks for about a tenth of that, and for about all twelve of its fast cores. Those of `long` were 2000 and 24,000 (choice 4133).
FIRST = [(20_000, "long"), (40_000, "short")]
SECOND = [(3000, "long"), (4000, "short"), (25_000, "long"), (56_000, "short")]
# The Mac's twelve fast cores and four slow ones do the work of about thirteen and a half; the virtual machine Linux runs in has
# eight. It is asked for the same share of what it can do (choice 4125).
LINUX_SHARE = 0.6
COMPUTES = {"long": "a tenth compute 5 ms", "short": "each computes 0.2 ms"}
SMALL = [("small", 500, "long"), ("small", 500, "short")]
TOLD = re.compile(r"microseconds: middle (\d+), 99% (\d+), 99\.9% (\d+), most (\d+)\n")
# What the tables show of a run: (what, its key, how it is written, what it is divided by).
SHOWN = [("Middle answer, ms", "middle", "{:.2f}", 1000), ("99% within, ms", "99%", "{:.2f}", 1000),
         ("99.9% within, ms", "99.9%", "{:.2f}", 1000), ("The longest, ms", "most", "{:.2f}", 1000),
         ("Time of the processor, s", "processor", "{:.2f}", 1), ("The most memory, MB", "peak", "{:.1f}", 1048576)]


def cases_of(rates, share):
    """[(what the tables call it, requests a second, which service)], at that share of the rates."""
    asked = [(round(rate * share), which) for rate, which in rates]
    return [(f"{COMPUTES[which]}, {rate if rate < 10_000 else f'{rate:,}'} a second", rate, which) for rate, which in asked]


def told(text):
    """The microseconds a service tells on its standard error."""
    found = TOLD.fullmatch(text)
    if not found:
        sys.exit(f"  a service told {text!r}")
    return dict(zip(("middle", "99%", "99.9%", "most"), map(int, found.groups())))


def serve(program, rate, seconds, which):
    errors = []
    code, answers, used = measure.run_once(program, ["service", str(rate), str(seconds), which], None, True, errors)
    if code != 0:
        sys.exit(f"  {program} ended with {code}: {errors[0].decode(errors='replace')}")
    return answers.decode(), {**told(errors[0].decode()), "processor": used["user"] + used["system"], "peak": used["peak"]}


def round_of(built, cases, seconds, draw):
    """Every build once at each rate: [{build: what was seen}], in the order of `cases`. They must answer the same."""
    seen = []
    for name, rate, which in cases:
        answers, runs = {}, {}
        for build in draw.sample(list(built), len(built)):
            answers[build], runs[build] = serve(built[build], rate, seconds, which)
        if len(set(answers.values())) != 1:
            sys.exit(f"  the builds do not answer the same, {name}: {answers}")
        seen.append(runs)
    return seen


def rows_of(result, at):
    """The rows of the table of the case at `at`: (what, build -> its median, SG over the best of Go and Rust, whose)."""
    builds = list(result["builds"])
    for what, key, _, _ in SHOWN:
        middle = {b: statistics.median(r[at][b][key] for r in result["rounds"]) for b in builds}
        best = min((b for b in builds if b.split()[0] in ("Go", "Rust")), key=middle.get)
        yield what, middle, middle["SG"] / middle[best] if middle[best] else None, best


def report(result):
    builds = list(result["builds"])
    print(f"\nOn {result['machine']['system']}, {result['seconds']} s at each rate, medians of {len(result['rounds'])}.")
    for at, (name, _, _) in enumerate(result["cases"]):
        print(f"\n### {name[0].upper()}{name[1:]}\n")
        print("| | " + " | ".join(builds) + " | SG / the best of Go and Rust |\n|---|" + "---:|" * (len(builds) + 1))
        for (what, middle, ratio, best), (_, _, written, unit) in zip(rows_of(result, at), SHOWN):
            shown = "—" if ratio is None else f"**{ratio:.2f}** ({best})" if ratio > LINE else f"{ratio:.2f} ({best})"
            print(f"| {what} | " + " | ".join(written.format(middle[b] / unit) for b in builds) + f" | {shown} |")


def self_test():
    assert told("microseconds: middle 12, 99% 340, 99.9% 5000, most 70000\n") == {"middle": 12, "99%": 340, "99.9%": 5000, "most": 70000}

    def run(middle, processor):
        return {"middle": middle, "99%": 2 * middle, "99.9%": 3 * middle, "most": 4 * middle, "processor": processor, "peak": 1 << 20}

    assert cases_of(FIRST, 1)[0] == ("a tenth compute 5 ms, 20,000 a second", 20_000, "long")
    assert [rate for _, rate, _ in cases_of(SECOND, LINUX_SHARE)] == [1800, 2400, 15_000, 33_600]
    rounds = [[{"SG": run(m, 2.0), "SG checked": run(1, 0.1), "Go": run(100, 4.0), "Rust": run(200, 1.0)}] for m in (110, 150, 900)]
    rows = {row[0]: row[1:] for row in rows_of({"builds": ["SG", "SG checked", "Go", "Rust"], "rounds": rounds}, 0)}
    # The middle of three, against the best of Go and Rust in that number; the checked build of SG is not held to.
    middle, ratio, best = rows["Middle answer, ms"]
    assert middle["SG"] == 150 and ratio == 1.5 and best == "Go", rows
    assert rows["Time of the processor, s"][1:] == (2.0, "Rust"), rows
    print("what a service tells is read, and the arithmetic of the tables holds")


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--linux", action="store_true", help="on Linux, in the image `sg-server`")
    parser.add_argument("--closing", action="store_true", help="the second input in place of the first")
    parser.add_argument("--check", action="store_true", help="only that every build answers the same")
    parser.add_argument("--self-test", action="store_true", help="only the reading and the arithmetic")
    parser.add_argument("--rounds", type=int, default=5, help="rounds that count, after one that does not")
    parser.add_argument("--seed", type=int, default=None, help="the seed the order of the builds is drawn from")
    parser.add_argument("--tables", nargs="+", metavar="FILE", help="the tables of runs kept, nothing measured")
    a = parser.parse_args()
    if a.self_test:
        self_test()
        return
    if a.tables:
        for path in a.tables:
            report(json.loads(Path(path).read_text(encoding="utf-8")))
        return
    if a.linux:
        programs = [(path, measure.TRIALS / "tasks" / "go", flags) for _, path, flags in measure.go_builds("tasks")]
        sys.exit(measure.on_linux("trials/service.py", [w for w in sys.argv[1:] if w != "--linux"], programs, "service"))
    seed = a.seed if a.seed is not None else random.SystemRandom().randrange(1 << 32)
    draw = random.Random(seed)
    measure.build_sg()
    built = measure.build("tasks", tuned=not a.check)
    if a.check:
        round_of(built, SMALL, 1, draw)
        print("every build answers the same")
        return
    cases = cases_of(SECOND if a.closing else FIRST, 1 if measure.MACOS else LINUX_SHARE)
    taken = datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    rounds = []
    for i in range(a.rounds + 1):
        seen = round_of(built, cases, SECONDS, draw)
        rounds += [seen] if i > 0 else []
        print(f"  round {i} of {a.rounds}", file=sys.stderr, flush=True)
    result = {"cases": cases, "seconds": SECONDS, "taken": taken, "seed": seed, "closing": a.closing, **measure.machine(),
              "builds": {name: measure.HOW.get(name) for name in built}, "rounds": rounds}
    path = OUT / f"service{'-closing' if a.closing else ''}-{sys.platform}-{taken}.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(result, indent=1) + "\n", encoding="utf-8")
    print(f"  every number is in {path}", file=sys.stderr, flush=True)
    report(result)


if __name__ == "__main__":
    main()
