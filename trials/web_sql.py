#!/usr/bin/env python3
"""What a server of HTTP with PostgreSQL behind it answers in a second, how long it lets its clients wait, and what that costs of the
processor and of memory (choice 4509). The servers are those of `trials/server/sql`, one program for each library: SG's `HttpServer` and
`DbSource`, Go's `net/http` and `fasthttp` with `pgxpool`, Rust's axum and actix-web with `deadpool-postgres`. Run from the repository's root:

    python3 trials/web_sql.py                 measured, three rounds; on Linux alone, since the server, PostgreSQL and what asks each
                                              need cores of their own
    python3 trials/web_sql.py --linux         the same in the image `sg-server` (podman)
    python3 trials/web_sql.py query page      only the cases whose names begin so; a whole name is that case alone
    python3 trials/web_sql.py --closing       the second input of each case, when the module is closed
    python3 trials/web_sql.py --check         only that every server answers what it must; on macOS too. With `--short` the cases are left
                                              out on Linux as well, and with them the tools they need
    python3 trials/web_sql.py --self-test     only the reading of the names and the arithmetic
    python3 trials/web_sql.py --list          the cases, both inputs, nothing started
    python3 trials/web_sql.py --rounds 1      one round instead of three
    python3 trials/web_sql.py --slowest query=9000 page=4000
                                              the answers a second the steady rates are shares of, instead of finding them
    python3 trials/web_sql.py --tables FILE   the tables again from the numbers of a run, nothing measured
    SG_COMPILER=path python3 trials/web_sql.py   the same with another build of sg

It asks with the tools of `web.py` and in its way: each server is started anew for each case, in an order drawn anew, and has two
seconds of the same load that do not count before the ten that do. PostgreSQL is made for the run by `postgres.py`. It has half of the
cores, the server a quarter and what asks it the last quarter, so that the server is what falls behind first; where it was not, the table says
so. The time of the processor and the memory are the server's alone, and what PostgreSQL took for an answer has a row of its own.

PostgreSQL counts how often its tables were read and how many rows were changed, and after each case that is held to the answers the
server gave: one that kept a row in its memory would be found out.
"""
import argparse
import concurrent.futures
import contextlib
import datetime
import http.client
import io
import json
import os
import random
import resource
import signal
import statistics
import sys
import threading
import time
from fractions import Fraction
from pathlib import Path

import measure
import postgres
import web
from measure import MACOS, TRIALS

HERE = TRIALS / "server" / "sql"
OUT = measure.OUT / "web-sql"
# How many connections to PostgreSQL each server may have, as in `std/pool`.
CONNECTIONS = 20
NUMBERS, ITEMS = 10_000, 100_000
SERVICE = f"service-{NUMBERS}-{ITEMS}"
# How many rows the requests of the second inputs ask for: the counts of TechEmpower's tests, and the limits of HttpArena's requests.
COUNTS, LIMITS = (1, 5, 10, 15, 20), (5, 10, 20, 35, 50)
# The clients that ask for those rows, each for the smallest count first.
IN_TURN = 200
MOST = 500


class Operation:
    """What a server is asked, and what PostgreSQL must have been asked for it: how often `table` is read for one answer, and how many of its rows
    are changed. `mixed` are the paths of the second input, where a row is by its number of rows."""

    def __init__(self, what, path, table, reads=1, changes=0, mixed=()):
        self.what, self.path, self.table, self.reads, self.changes, self.mixed = what, path, table, reads, changes, mixed


OPERATIONS = {
    "query": Operation("One row by its key", "/query", "numbers"),
    "queries": Operation("20 rows, each with a command of its own", "/queries?count=20", "numbers", 20, 0, [f"/queries?count={n}" for n in COUNTS]),
    # A row is found again to be changed.
    "updates": Operation("20 rows read, and written back with new numbers", "/updates?count=20", "numbers", 40, 20, [f"/updates?count={n}" for n in COUNTS]),
    "page": Operation("A page of 50 items", "/page?min=10&max=50&limit=50", "items"),
}


# ---- the programs

def builds_of(only=None):
    """(name, how it is built, the folder it is built in, the program), as `web.builds_of` gives them."""
    every = [("SG", [measure.SG, "build", OUT / "sg", "--release", "-L", postgres.pg_config("--libdir"), "-o", OUT / "sql-sg"], measure.ROOT, OUT / "sql-sg"),
             ("Go net/http", ["go", "build", "-o", OUT / "sql-go", "."], HERE / "go", OUT / "sql-go"),
             ("Go fasthttp", ["go", "build", "-o", OUT / "sql-go-fasthttp", "."], HERE / "go-fasthttp", OUT / "sql-go-fasthttp"),
             ("Rust axum", ["cargo", "build", "--release", "--quiet", "--target-dir", OUT / "cargo-axum"], HERE / "rust-axum", OUT / "cargo-axum/release/sql-axum"),
             ("Rust actix-web", ["cargo", "build", "--release", "--quiet", "--target-dir", OUT / "cargo-actix"], HERE / "rust-actix", OUT / "cargo-actix/release/sql-actix")]
    return [b for b in every if not only or b[0] in only]


def build(only=None):
    OUT.mkdir(parents=True, exist_ok=True)
    web.build_askers("asks")
    measure.with_modules(HERE / "sg", OUT / "sg", measure.SG_MODULES["server/sql"])
    return web.build_servers(builds_of(only))


def quarters():
    """The cores of the server, those of PostgreSQL and those of what asks: a quarter, a half and a quarter, of sixteen at the most. None of
    each where the system has no such call."""
    if MACOS:
        return None, None, None
    cores = sorted(os.sched_getaffinity(0))
    part = min(4, len(cores) // 4)
    if part == 0:
        sys.exit("a server, its load and PostgreSQL need four cores")
    return cores[:part], cores[part:3 * part], cores[3 * part:4 * part]


# ---- what asks

class Desk(web.Desk):
    def __init__(self, database, cores, **more):
        self.database, self.database_cores = database, len(cores[1] or range(1))
        super().__init__(cores=(cores[0], cores[2]), **more)
        self.slowest = {}

    def counted(self, server, run):
        """As `web.Desk` counts, with what PostgreSQL took for an answer and its share of the time its cores had."""
        def with_database(seconds):
            before, began = self.database.spent(quiet=False), time.monotonic()
            seen, answers, share = run(seconds)
            if before is None:
                return seen, answers, share
            spent, took = self.database.spent(quiet=False) - before, time.monotonic() - began
            return {**seen, "database": spent * 1e6 / max(answers, 1), "database_share": spent / took / self.database_cores}, answers, share
        return super().counted(server, with_database)


def words_of(database, name):
    """Requests of `query` and of `page` that name what they ask for, each with the bytes it must be answered with, which PostgreSQL tells."""
    draw = random.Random(web.SECOND_SEED)
    if name == "query":
        rows = held_numbers(database, database.database(SERVICE))
        there = [web.asked(f"sql-query-{n}", "GET", f"/query?id={n}", 200, compact({"id": n, "number": rows[n]})) for n in draw.sample(range(1, NUMBERS + 1), 48)]
        return there + [web.asked(f"sql-query-{n}", "GET", f"/query?id={n}", 404, b"no such row") for n in (0, *draw.sample(range(NUMBERS + 1, 1 << 31), 15))]
    return [web.asked(f"sql-page-{n}", "GET", f"/page?min=10&max=50&limit={n}", 200, page(database, 10, 50, n)) for n in LIMITS]


def compact(value):
    return json.dumps(value, ensure_ascii=False, separators=(",", ":")).encode()


def page(database, least, most, limit):
    rows = json.loads(database.ask(database.database(SERVICE), f"""select coalesce(json_agg(t), '[]') from (
        select id, name, category, price, quantity, active, tags, json_build_object('score', rating_score, 'count', rating_count) as rating
        from items where price between {least} and {most} limit {limit}) t"""))
    return compact({"items": rows, "count": len(rows)})


def held_numbers(database, name):
    return dict(tuple(map(int, line.split("|"))) for line in database.ask(name, "select id, number from numbers").splitlines())


# ---- the cases. Each is (its name, what it is, the operation it is of, what is done to the server).

def cases(closing):
    """The first inputs, or the second, which nothing is mended against (choice 4057)."""
    every = []
    for name, op in OPERATIONS.items():
        steady = lambda part, clients, name=name, op=op: lambda d, s: d.steady(s, op.path, d.slowest[name] * part, clients)
        if closing:
            if op.mixed:
                every.append((name, f"{', '.join(map(str, COUNTS))} rows in turn, {IN_TURN} clients", op, lambda d, s, op=op: d.most(s, op.mixed, IN_TURN)))
            elif name == "query":
                every.append((name, "The row the request names, one in four of which is not there, 200 clients", op, lambda d, s: d.turns(s, words_of(d.database, "query"), 200)))
            else:
                every.append((name, f"Pages of {', '.join(map(str, LIMITS))} items in turn, 200 clients", op, lambda d, s: d.turns(s, words_of(d.database, "page"), 200)))
            every.append((f"{name}-rate", f"{op.what}, 70% of what the slowest answers, 400 clients", op, steady(0.7, 400)))
        else:
            every += [(f"{name}-{clients}", f"{op.what}, {clients:,} clients", op, lambda d, s, op=op, clients=clients: d.most(s, op.path, clients)) for clients in (50, 1000)]
            every.append((f"{name}-rate", f"{op.what}, 40% of what the slowest answers, 100 clients", op, steady(0.4, 100)))
    return every


def one(desk, case, program, database):
    """What a case gives with a server that asks DATABASE, held to what PostgreSQL was asked meanwhile."""
    name, _, op, drive = case
    before = desk.database.touched(database, op.table)
    with web.Server(program, desk.servers, desk.database.address(database), CONNECTIONS) as server:
        seen = drive(desk, server)
    after = desk.database.touched(database, op.table)
    # The second input of an operation has its name alone.
    held_to(name, Path(program).name, seen["answered"], op, desk.clients(IN_TURN) if op.mixed and name in OPERATIONS else 0, after[0] - before[0], after[1] - before[1])
    return seen


def few_connections(desk, server, name, load):
    """No server has more connections than it may while LOAD runs. The middle of the counts is taken: when the load ends, those whose client went away
    may still be closing as others are opened."""
    seen = []
    with concurrent.futures.ThreadPoolExecutor(1) as beside:
        running = beside.submit(load)
        while not running.done():
            seen.append(desk.database.connected(name))
        running.result()
    if statistics.median(seen) > CONNECTIONS:
        server.fail(f"has {statistics.median(seen):.0f} connections to its database, and may have {CONNECTIONS}")


def held_to(name, program, answers, op, in_turn, reads, changes):
    """A row for each answer that says it was read. What was asked and not answered any more, when the time was up, comes on top. IN_TURN is how many clients
    asked for the counts in turn: each begins with the smallest, in the time that does not count and again in the one that does, and may have stopped
    after the small ones, so what that spares at the most is not asked for."""
    if in_turn:
        mean = Fraction(sum(COUNTS), len(COUNTS))
        spared = max(n * mean - sum(COUNTS[:n]) for n in range(len(COUNTS)))
        answers_of_most = (answers * mean - 2 * in_turn * spared) / max(COUNTS)
    else:
        answers_of_most = answers
    for what, seen, each in (("read its rows", reads, op.reads), ("changed rows", changes, op.changes)):
        if seen < answers_of_most * each:
            sys.exit(f"  {program} gave {answers:,} answers in {name}, and PostgreSQL {what} {seen:,} times: at least {float(answers_of_most * each):,.0f} are due")


# ---- the check

def check(built, desk):
    """Every server held to what it must answer: byte for byte where the request says what it asks for, and to the rows of its database where the server
    draws them; and, where the tools are, every case of both inputs, briefly. Each server has two databases of its own, one that is changed and one that
    is only read."""
    database = desk.database
    original = held_numbers(database, database.database(SERVICE))
    copies = {name: "changed_" + "".join(c if c.isalnum() else "_" for c in name.lower()) for name in built}
    only_read = {name: copy.replace("changed", "read") for name, copy in copies.items()}
    for copy in (*copies.values(), *only_read.values()):
        database.renew(SERVICE, copy)
    words = [*words_of(database, "query"), *words_of(database, "page"), web.asked("sql-page", "GET", "/page", 200, page(database, 10, 50, 50)),
             web.asked("sql-page-few", "GET", "/page?min=499&max=500&limit=500", 200, page(database, 499, 500, 50)),
             web.asked("sql-page-none", "GET", "/page?min=600&max=700&limit=5", 200, b'{"items":[],"count":0}'), web.asked("sql-none", "GET", "/none", 404)]
    several = [web.asked("sql-queries", "GET", "/queries?count=20", 200), web.asked("sql-updates", "GET", "/updates?count=20", 200)]

    def all_of(name, program):
        with web.Server(program, None, database.address(copies[name]), CONNECTIONS) as server:
            flags = lambda some: [w for word in some for w in ("--ask", word)]
            desk.ask(server, [web.OUT / "asks", server.address, *flags(words), "--conns", 40, "--duration", 1, "--warmup", 0])
            client = http.client.HTTPConnection("127.0.0.1", server.port, timeout=20)

            def rows(path, count):
                client.request("GET", path)
                answer = client.getresponse()
                body = answer.read()
                if (answer.status, answer.getheader("content-type")) != (200, "application/json"):
                    server.fail(f"answers {path} with {answer.status} and {answer.getheader('content-type')}")
                found = json.loads(body)
                if compact(found) != body or len(found) != count or any(list(row) != ["id", "number"] for row in found):
                    server.fail(f"answers {path} with {body[:300]}")
                return [(row["id"], row["number"]) for row in found]

            client.request("GET", "/query")
            row = json.loads(client.getresponse().read())
            for id, number in [(row["id"], row["number"]), *rows("/queries?count=20", 20), *rows("/queries", 1), *rows("/queries?count=0", 1), *rows("/queries?count=1000", MOST)]:
                if original.get(id) != number:
                    server.fail(f"says the number of {id} is {number}, which is {original.get(id)}")
            if len({id for id, _ in rows("/queries?count=500", MOST)}) < 400:
                server.fail("does not draw its rows")
            wanted = dict(original)
            for count in (20, 1, MOST):
                given = rows(f"/updates?count={count}", count)
                if [id for id, _ in given] != sorted(id for id, _ in given):
                    server.fail("does not write its rows in the order of their keys")
                wanted.update(given)
            if held_numbers(database, copies[name]) != wanted:
                server.fail("does not leave in the database what it answered")
            client.close()
            # Many at once: none may end in a deadlock, which would be an answer of 500.
            few_connections(desk, server, copies[name], lambda: desk.ask(server, [web.OUT / "asks", server.address, *flags(several), "--conns", 40, "--duration", 1,
                                                                                  "--warmup", 0]))
            left = held_numbers(database, copies[name])
            if set(left) != set(original) or not all(1 <= number <= NUMBERS for number in left.values()):
                server.fail("leaves rows in the database that no request can have written")
        print(f"  {name} answers what it must", file=sys.stderr, flush=True)
        if desk.tools:
            for case in [*cases(False), *cases(True)]:
                one(desk, case, program, (copies if case[2].changes else only_read)[name])
            print(f"  {name} has gone through every case", file=sys.stderr, flush=True)

    desk.slowest = dict.fromkeys(OPERATIONS, 500)
    with concurrent.futures.ThreadPoolExecutor() as pool:
        wrong = [why for why in (one.exception() for one in [pool.submit(all_of, *each) for each in built.items()]) if why]
    if wrong:
        sys.exit("\n".join(map(str, wrong)))
    if said := database.said():
        sys.exit(f"  PostgreSQL had something to say:\n{said}")


# ---- the arithmetic

def shares(words):
    """`query=9000` -> {"query": 9000.0}."""
    given = {}
    for word in words:
        name, _, rate = word.partition("=")
        if name not in OPERATIONS or not rate.replace(".", "", 1).isdigit():
            sys.exit(f"--slowest takes NAME=ANSWERS, NAME one of {', '.join(OPERATIONS)}: not {word}")
        given[name] = float(rate)
    return given


def report(result):
    web.report(result, f", PostgreSQL {result['postgres']} on {result['database_cores']}")
    if result["slowest_of"]:
        print(f"\nThe steady rates are shares of what the slowest answers a second: {', '.join(f'{name} {rate:,.0f}' for name, rate in sorted(result['slowest_of'].items()))}.")


def self_test():
    for closing in (False, True):
        names = [case[0] for case in cases(closing)]
        assert len(names) == len(set(names)) and {name.split("-")[0] for name in names} == set(OPERATIONS), names
    assert [case[0] for case in cases(True) if case[0] in OPERATIONS] == list(OPERATIONS) and not any(case[0] in OPERATIONS for case in cases(False))
    assert shares(["query=9000", "page=12.5"]) == {"query": 9000.0, "page": 12.5}
    op = OPERATIONS["updates"]
    held_to("updates-50", "one", 10, op, 0, 400, 200)
    held_to("updates", "one", 1000, op, 40, 1000 * 2 * 10, 1000 * 10)
    # 40 clients, answered three times each before the time was up, twice: 1, 5 and 10 rows, which are read and read again to be changed.
    held_to("updates", "one", 240, op, 40, 2560, 1280)
    for answers, in_turn, reads, changes in ((10, 0, 399, 200), (10, 0, 400, 199), (240, 40, 2559, 1280), (240, 40, 2560, 1279), (100_000, 200, 2_000_000, 1_000_000)):
        with contextlib.suppress(SystemExit):
            held_to("updates", "one", answers, op, in_turn, reads, changes)
            raise AssertionError("a server that does not ask its database is let through")
    run = {"rate": 100.0, "processor": 50.0, "database": 80.0, "peak": 10 * web.MB, "share": 0.5, "database_share": 0.95}
    result = {"builds": ["SG", "Rust axum"], "rounds": [{"query-50": {"SG": run, "Rust axum": {**run, "rate": 200.0, "database_share": 0.5}}}], "cores": 2, "database_cores": 4,
              "seconds": 10, "slowest_of": {"query": 9000.0}, "postgres": "18.1", "machine": {"system": "Linux", "architecture": "arm64"}, "cases": [("query-50", "One row by its key, 50 clients")]}
    with contextlib.redirect_stdout(io.StringIO()) as written:
        report(result)
    for line in ("PostgreSQL 18.1 on 4", "### query-50: one row by its key, 50 clients", "| Answers a second | 100 | 200 | **2.00** (Rust axum) |",
                 "| PostgreSQL's processor for an answer, µs | 80.00 | 80.00 | 1.00 (Rust axum) |", "PostgreSQL had no time of its cores left: SG.",
                 "The steady rates are shares of what the slowest answers a second: query 9,000."):
        assert line in written.getvalue(), written.getvalue()
    print("the names are read, and the arithmetic holds")


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("names", nargs="*", metavar="CASE", help="only the cases whose names begin so; a whole name is that case alone")
    parser.add_argument("--linux", action="store_true", help="on Linux, in the image `sg-server`")
    parser.add_argument("--closing", action="store_true", help="the second input in place of the first")
    parser.add_argument("--check", action="store_true", help="only that every server answers what it must")
    parser.add_argument("--short", action="store_true", help="with --check: without the cases")
    parser.add_argument("--self-test", action="store_true", help="only the names and the arithmetic")
    parser.add_argument("--list", action="store_true", help="the cases, nothing started")
    parser.add_argument("--only", default="", help="only these builds, with commas between them")
    parser.add_argument("--rounds", type=int, default=3)
    parser.add_argument("--slowest", nargs="+", default=[], metavar="NAME=ANSWERS", help="the answers a second the steady rates are shares of")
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
    if a.list:
        for closing in (False, True):
            print("The second input:" if closing else "The first input:")
            for name, what, _, _ in cases(closing):
                print(f"  {name:13} {what}")
        return
    given = shares(a.slowest)
    if a.linux:
        programs = [(f"web-sql/{Path(path).name}", folder, []) for _, how, folder, path in builds_of() if how[0] == "go"]
        settings = ("net.core.somaxconn=65535", "net.ipv4.tcp_max_syn_backlog=65535")
        sys.exit(measure.on_linux("trials/web_sql.py", [w for w in sys.argv[1:] if w != "--linux"], programs, "web-sql-runs", settings, files=65536, share=0.8))
    if MACOS and not a.check:
        sys.exit("measured on Linux alone, where the server, PostgreSQL and what asks each have cores of their own: --linux")
    known = cases(a.closing)
    whole = {case[0] for case in known}
    chosen = [case for case in known if not a.names or any(case[0] == n if n in whole else case[0].startswith(n) for n in a.names)]
    if not chosen:
        sys.exit("no case has such a name; --list tells them")
    most = resource.getrlimit(resource.RLIMIT_NOFILE)[1]
    with contextlib.suppress(ValueError, OSError):
        resource.setrlimit(resource.RLIMIT_NOFILE, (most if most != resource.RLIM_INFINITY else 65536, most))
    measure.build_sg()
    built = build(a.only.split(",") if a.only else None)
    cores = quarters()
    database = postgres.Postgres(OUT, cores[1])
    if a.check:
        check(built, Desk(database, cores, seconds=0.3, warm=0.3, small=True, with_tools=not MACOS and not a.short))
        print("every server answers what it must")
        return
    desk = Desk(database, cores)
    seed = a.seed if a.seed is not None else random.SystemRandom().randrange(1 << 32)
    draw = random.Random(seed)

    def run(case, name):
        op = case[2]
        if not op.changes:
            return one(desk, case, built[name], database.database(SERVICE))
        database.renew(SERVICE)
        return one(desk, case, built[name], postgres.CHANGED)

    for operation in {case[0].split("-")[0] for case in chosen if case[0].endswith("-rate")} - set(given):
        first = next(case for case in cases(False) if case[0] == f"{operation}-50")
        found = {name: run(first, name)["rate"] for name in built}
        given[operation] = min(found.values())
        print(f"  {operation}: the slowest answers {given[operation]:,.0f} a second: {', '.join(f'{b} {r:,.0f}' for b, r in found.items())}", file=sys.stderr, flush=True)
    desk.slowest = given
    taken = datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    rounds = []
    for i in range(a.rounds):
        seen = {}
        for case in draw.sample(chosen, len(chosen)):
            seen[case[0]] = {name: run(case, name) for name in draw.sample(list(built), len(built))}
            print(f"  round {i + 1} of {a.rounds}: {case[0]}", file=sys.stderr, flush=True)
        rounds.append(seen)
    if said := database.said():
        sys.exit(f"PostgreSQL had something to say:\n{said}")
    result = {"cases": [case[:2] for case in chosen], "seconds": web.SECONDS, "taken": taken, "seed": seed, "closing": a.closing,
              "slowest_of": given, "cores": len(desk.servers), "database_cores": len(cores[1]), "postgres": database.version, "connections": CONNECTIONS, **measure.machine(),
              "builds": {name: " ".join(str(w).replace(str(measure.ROOT) + "/", "") for w in how) for name, how, _, _ in builds_of(built)}, "rounds": rounds}
    path = measure.OUT / "web-sql-runs" / f"web-sql{'-closing' if a.closing else ''}-{sys.platform}-{taken}.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(result, indent=1) + "\n", encoding="utf-8")
    print(f"  every number is in {path}", file=sys.stderr, flush=True)
    report(result)


if __name__ == "__main__":
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(1))
    main()
