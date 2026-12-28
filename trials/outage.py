#!/usr/bin/env python3
"""What a service does when its database goes wrong (choice 4511): when PostgreSQL falls and comes back, stops answering, loses connections or has
no room for more, and when a request panics in the middle of a transaction. The service is that of `trials/server/outage`, accounts and the
transfers between them, in SG, Go and Rust with the pools of `std/pool`. Run from the repository's root:

    python3 trials/outage.py               every case, three rounds, the first input of each
    python3 trials/outage.py --linux       the same in the image `sg-server` (podman)
    python3 trials/outage.py restart full  only the cases of these names
    python3 trials/outage.py --closing     the second input of each case, when the module is closed
    python3 trials/outage.py --check       only that every service does its work and loses no money, in short forms of both inputs; with `--short`
                                           of the first alone
    python3 trials/outage.py --self-test   only the arithmetic
    python3 trials/outage.py --list        the cases, both inputs, nothing started
    python3 trials/outage.py --only SG,"Go pgxpool"   only these builds
    python3 trials/outage.py --rounds 1    one round instead of three
    python3 trials/outage.py --tables FILE the tables again from the numbers of a run, nothing tried
    SG_COMPILER=path python3 trials/outage.py   the same with another build of sg

Every case has the same load: 400 requests a second that come one by one, a fifth of them transfers, and beside them, four times a second, 20
reports at once that take 20 ms each, so that every connection the service may have is used, and, between two of those, five transfers at once that
take as long, so that the trouble meets transactions on their way. A request goes out when it is due, whether those
before were answered or not, and is timed from then. Three seconds in, the trouble begins; eight seconds after its end the load ends.

A service stands when it still runs, no answer was wrong, every request had some answer within a second of its limit, all was well again before
the load ended, and the money adds up: each transfer that was answered is written down once, no transfer that panicked is, every account
holds what the transfers say, and no transaction is left open. How many requests were not served, and for how long, is counted beside that.
"""
import argparse
import asyncio
import concurrent.futures
import contextlib
import datetime
import io
import json
import os
import random
import signal
import statistics
import subprocess
import sys
import time
from pathlib import Path

import measure
import postgres
import web
import web_sql
from measure import TRIALS

HERE = TRIALS / "server" / "outage"
OUT = measure.OUT / "outage"
RUNS = measure.OUT / "outage-runs"
# How many connections each service may have, and how long a request may take with the database, which each service has written in it.
CONNECTIONS, LIMIT = 20, 2.0
ACCOUNTS, EACH = 1000, 1000
BANK, ROLE = f"bank-{ACCOUNTS}", "service"
# The load: seconds from one request to the next, from one bunch of reports to the next, how many reports and how many slow transfers, how many
# milliseconds one takes, and the keys of those transfers.
GAP, BUNCH, REPORTS, TRANSFERS, SLOW, SLOW_KEYS = 0.0025, 0.25, 20, 5, 20, 1_000_000
# Seconds of the load before the trouble and after it, those at the end in which all must be well, and how long past its limit a request may be
# answered. The trouble begins between two bunches of reports, in the middle of the slow transfers: five connections are in a transaction then, and the
# others idle. A client gives up long after its limit, so that how late an answer is can be told.
BEFORE, AFTER, WELL, GRACE, PATIENCE = 3 + BUNCH / 2, 8.0, 2.0, 1.0, 30.0
SEED = 4511


# ---- what is asked

class Asked:
    """A request: when it was due, how long after that it was over, and how it ended: `right`, `refused` (503), `panicked` (500), `closed` where the
    connection ended without an answer, `silent` where the client gave up, `wrong`."""

    __slots__ = ("due", "method", "path", "key", "panics", "held", "took", "ended", "said")

    def __init__(self, due, method, path, held, key=None, panics=False):
        self.due, self.method, self.path, self.held, self.key, self.panics = due, method, path, held, key, panics
        self.took, self.ended, self.said = None, "silent", ""


def bunch_of(draw, number, due):
    """The bunch NUMBER, counted from 0: reports, or slow transfers, in turn."""
    if number % 2 == 0:
        return [Asked(due, "GET", f"/report?ms={SLOW}", lambda found: found == {"total": ACCOUNTS * EACH}) for _ in range(REPORTS)]
    return [moved(draw, due, SLOW_KEYS + TRANSFERS * number + at, more=f"&ms={SLOW}") for at in range(TRANSFERS)]


def moved(draw, due, key, hot=False, panics=False, more=""):
    """A transfer. The lower account is first, in every service, so that no two transfers wait for each other."""
    source, target = sorted(draw.sample(range(1, ACCOUNTS + 1), 2))
    path = f"/transfer?from={1 if hot else source}&to={target}&amount={draw.randint(-100, 100)}&key={key}{'&panic=1' if panics else ''}{more}"
    return Asked(due, "POST", path, lambda found: found == {"key": key}, key, panics)


def drawn(draw, number, due, panics):
    """The request NUMBER of the load. `panics` is what the case does to its transfers: None, `any`, or `hot`, where the money of one transfer in three
    comes from the account 1, those that panic among them. One transfer in ten panics."""
    if number % 5:
        id = draw.randint(1, ACCOUNTS)
        return Asked(due, "GET", f"/balance?id={id}", lambda found: found.get("id") == id and isinstance(found.get("balance"), int))
    turn = number // 5
    stops = panics is not None and turn % 10 == 0
    return moved(draw, due, number, panics == "hot" and (stops or turn % 3 == 0), stops)


class Client:
    """Asks a service over connections it keeps, as many as it needs."""

    def __init__(self, port):
        self.port, self.kept = port, []

    async def ask(self, one):
        try:
            async with asyncio.timeout(PATIENCE):
                status, body = await self.exchange(one)
            one.ended = {200: "right", 500: "panicked", 503: "refused"}.get(status, "wrong")
            if one.ended == "right":
                with contextlib.suppress(ValueError):
                    if one.held(json.loads(body)):
                        return
                one.ended = "wrong"
            if one.ended == "wrong":
                one.said = f"{status} {body[:200]!r}"
        except TimeoutError:
            pass
        except (OSError, asyncio.IncompleteReadError):
            one.ended = "closed"
        finally:
            one.took = time.monotonic() - one.due

    async def exchange(self, one):
        reader = None
        while self.kept and reader is None:
            reader, writer = self.kept.pop()
            if reader.at_eof() or writer.is_closing():
                writer.close()
                reader = None
        if reader is None:
            reader, writer = await asyncio.open_connection("127.0.0.1", self.port)
        try:
            writer.write(f"{one.method} {one.path} HTTP/1.1\r\nHost: 127.0.0.1\r\n{'Content-Length: 0' if one.method == 'POST' else 'Accept: */*'}\r\n\r\n".encode())
            head = (await reader.readuntil(b"\r\n\r\n")).decode("latin-1").lower()
            fields = dict(line.partition(":")[::2] for line in head.split("\r\n")[1:] if line)
            body = await reader.readexactly(int(fields["content-length"]))
        except BaseException:
            writer.close()
            raise
        if fields.get("connection", "").strip() == "close":
            writer.close()
        else:
            self.kept.append((reader, writer))
        return int(head.split()[1]), body

    def close(self):
        for _, writer in self.kept:
            writer.close()


async def loaded(port, trouble, before, after):
    """The load, and TROUBLE beside it, which begins BEFORE seconds in and says when it ended: (every request, when it began, when it ended, how far
    behind its time a request went out at most)."""
    client, draw, asked, tasks, over, lag = Client(port), random.Random(SEED), [], [], None, 0.0
    began = time.monotonic() + 0.1
    beside = asyncio.create_task(trouble.run(began + before))
    number = bunch = 0
    while True:
        # The slow transfers go out half a bunch after the reports, and half of their time before the trouble may begin.
        at = bunch * BUNCH / 2 - (SLOW / 2000 if bunch % 2 else 0)
        due = began + min(number * GAP, at)
        if over is None and beside.done():
            over = beside.result()
        if over is not None and due > over + after:
            break
        if (ahead := due - time.monotonic()) > 0:
            await asyncio.sleep(ahead)
        if at <= number * GAP:
            some = bunch_of(draw, bunch, due)
            bunch += 1
        else:
            number += 1
            some = [drawn(draw, number, due, trouble.panics if began + before <= due and over is None else None)]
        lag = max(lag, time.monotonic() - due)
        asked += some
        tasks += [asyncio.create_task(client.ask(one)) for one in some]
    await asyncio.gather(*tasks)
    client.close()
    return asked, began + before, over, lag


# ---- what goes wrong. Each says when it was over; what `settings` says is how the server of the case is started.

class Trouble:
    """What a case does to the server of the database while the load goes on. `lasts` says that it goes on to the end, and that some requests may be
    refused as long, `after` that the load goes on for so many seconds after it, and not for `AFTER`."""

    settings, panics, lasts, after, note = {}, None, False, None, None

    def __init__(self, database, short):
        self.database, self.short = database, short

    async def ready(self):
        """Before the service is started."""

    async def run(self, at):
        await asyncio.sleep(max(0, at - time.monotonic()))
        return await self.happen()

    def cleared(self):
        """After the load, before the money is counted."""


class Restart(Trouble):
    """It falls at once, all connections with it, and is started again, `away` seconds later."""
    away = 0

    async def happen(self):
        await asyncio.to_thread(self.database.end, signal.SIGQUIT)
        await asyncio.sleep(min(self.away, 1) if self.short else self.away)
        return await asyncio.to_thread(lambda: self.database.start(**self.settings_of()))

    def settings_of(self):
        return {**SETTINGS, **self.settings}


class Away(Restart):
    away = 5


class Silent(Trouble):
    """All its processes stop where they are, and go on ten seconds later. The system still takes connections and bytes for it meanwhile."""

    async def happen(self):
        stopped = self.database.running()[:1]
        os.kill(stopped[0], signal.SIGSTOP)
        # Those it has now: it makes no other while it is stopped.
        for one in self.database.running()[1:]:
            with contextlib.suppress(ProcessLookupError):
                os.kill(one, signal.SIGSTOP)
                stopped.append(one)
        await asyncio.sleep(4 if self.short else 10)
        for one in reversed(stopped):
            with contextlib.suppress(ProcessLookupError):
                os.kill(one, signal.SIGCONT)
        return time.monotonic()


class Forgotten(Trouble):
    """The connections the service has now never answer again, and new ones are answered, as when a firewall forgets those that were open. Each is
    stopped while it has nothing to do, so that none holds a lock of the server. The load goes on for longer, since a pool may take its time to
    let go of a connection that does not even close."""
    after = 22.0

    async def happen(self):
        self.stopped = await asyncio.to_thread(self.stop)
        self.note = f"{len(self.stopped)} connections fell silent"
        return time.monotonic()

    def stop(self):
        stopped, left = [], set(pids(self.database, ""))
        for _ in range(200):
            for one in sorted(left & set(pids(self.database, "and state = 'idle'"))):
                with contextlib.suppress(ProcessLookupError):
                    os.kill(one, signal.SIGSTOP)
            idle = set(pids(self.database, "and state = 'idle'"))
            there = set(pids(self.database, ""))
            for one in left & there - idle:
                os.kill(one, signal.SIGCONT)
            stopped += sorted(left & idle)
            left = left & there - idle
            if not left:
                break
        return stopped

    def cleared(self):
        for one in self.stopped:
            with contextlib.suppress(ProcessLookupError):
                os.kill(one, signal.SIGCONT)


class Cut(Trouble):
    """A connection of the service, drawn, is ended by the server every 100 ms."""
    one, every, times = "order by random() limit 1", 0.1, 100

    async def happen(self):
        times = max(2, self.times // 5) if self.short else self.times
        text = (f"select pg_terminate_backend(pid) from (select pid from pg_stat_activity where usename = '{ROLE}' {self.one}) theirs "
                f"\\watch i={self.every} c={times}\n")
        said = await asyncio.to_thread(self.database.ask, "postgres", text)
        self.note = f"{said.split().count('t')} connections cut"
        return time.monotonic()


class CutAll(Cut):
    one, every, times = "", 2, 5


class Full(Trouble):
    """The server has room for 10 connections of programs, and the service may have 20: from its start to its end."""
    settings, lasts = {"max_connections": 13}, True

    async def happen(self):
        await asyncio.sleep(2 if self.short else 10)
        return time.monotonic()


class Taken(Trouble):
    """Another program has 15 of the 20 connections there is room for when the service starts, and gives them back later."""
    settings = {"max_connections": 23}

    async def ready(self):
        place = ["-h", "127.0.0.1", "-p", str(self.database.port), "-U", "other", "-d", "postgres"]
        self.others = [subprocess.Popen([self.database.bin / "psql", "-X", "-q", *place, "-c", "select pg_sleep(600)"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
                       for _ in range(15)]
        self.theirs = []
        while len(self.theirs) < 15:
            await asyncio.sleep(0.02)
            self.theirs = [int(pid) for pid in self.database.ask("postgres", "select pid from pg_stat_activity where usename = 'other' and state = 'active'").split()]

    async def happen(self):
        await asyncio.sleep(1 if self.short else 5)
        # A signal to each, as `pg_terminate_backend` sends it: the server has no room at times for one more that asks.
        for pid in self.theirs:
            os.kill(pid, signal.SIGTERM)
        for one in self.others:
            await asyncio.to_thread(one.wait, 10)
        return time.monotonic()


class Panics(Trouble):
    """One transfer in ten panics after its first command: eight a second."""
    panics = "any"

    async def happen(self):
        await asyncio.sleep(2 if self.short else 10)
        return time.monotonic()


class HotPanics(Panics):
    panics = "hot"


# Name -> what it is, the trouble of the first input, what the second is, its trouble.
CASES = {
    "restart": ("PostgreSQL falls, and is started again at once", Restart, "PostgreSQL falls, and is away for five seconds", Away),
    "silent": ("PostgreSQL stops answering for ten seconds", Silent, "The connections that are open never answer again, and new ones do", Forgotten),
    "cut": ("A connection is cut every 100 ms, for ten seconds", Cut, "All connections are cut at once, five times, two seconds apart", CutAll),
    "full": ("The service may have 20 connections, and PostgreSQL has room for ten", Full,
             "Another program has all but five of the 20 connections, and gives them back", Taken),
    "panic": ("One transfer in ten panics in the middle", Panics, "The same, and a third of all transfers wait for the account of those that panic", HotPanics),
}
# A commit is in the log before it is answered, so that a server that falls loses none.
SETTINGS = {"synchronous_commit": "on"}


def pids(database, where):
    return map(int, database.ask("postgres", f"select pid from pg_stat_activity where usename = '{ROLE}' {where}").split())


# ---- the programs

def builds_of(only=None):
    """(name, how it is built, the folder it is built in, the program), as `web.builds_of` gives them."""
    rust = ["cargo", "build", "--release", "--quiet", "--target-dir"]
    every = [("SG", [measure.SG, "build", OUT / "sg", "--release", "-L", postgres.pg_config("--libdir"), "-o", OUT / "outage-sg"], measure.ROOT, OUT / "outage-sg"),
             ("Go pgxpool", ["go", "build", "-o", OUT / "outage-go", "."], HERE / "go", OUT / "outage-go"),
             ("Go database/sql", ["go", "build", "-tags", "stdsql", "-o", OUT / "outage-go-sql", "."], HERE / "go", OUT / "outage-go-sql"),
             ("Rust deadpool", [*rust, OUT / "cargo"], HERE / "rust", OUT / "cargo/release/outage"),
             ("Rust sqlx", [*rust, OUT / "cargo-sqlx", "--no-default-features", "--features", "sqlx"], HERE / "rust", OUT / "cargo-sqlx/release/outage")]
    return [b for b in every if not only or b[0] in only]


# ---- a case

def one(database, program, trouble, before, after, cores=None):
    """What a service does in a case, on `cores`: the numbers of the tables, and in `fell` what it did not stand, none where it stood."""
    if database.process.poll() is None:
        database.end()
    database.start(**{**SETTINGS, **trouble.settings})
    database.renew(BANK)
    asyncio.run(trouble.ready())
    with web.Server(program, cores, database.address(postgres.CHANGED, ROLE), CONNECTIONS) as server:
        asked, began, ended, lag = asyncio.run(loaded(server.port, trouble, before, after))
        died = server.proc.poll()
        spent, held = (None, None) if died is not None else (server.used(), server.holds("VmHWM"))
        trouble.cleared()
        found = counted(asked, began, ended, None if trouble.lasts else after - min(WELL, after / 2))
        if died is not None:
            found["fell"].insert(0, f"it ended with {died}")
        found["fell"] += money(database, asked, found)
        found |= {"processor": spent, "peak": held, "note": trouble.note, "lag": lag * 1000, "said": server.errors.read_text(errors="replace")[-1500:]}
    return found


def counted(asked, began, ended, well):
    """The numbers of a run, from its requests; `well` is how long after the end of the trouble one may still not be served. Those that were asked to
    panic are counted by themselves."""
    plain, wrong = [a for a in asked if not a.panics], [a for a in asked if a.ended == "wrong" or a.panics and a.ended == "right"]
    not_served = [a for a in plain if a.ended != "right"]
    first = [a.due + a.took - ended for a in plain if a.ended == "right" and a.due + a.took >= ended]
    late = [a for a in asked if a.took > LIMIT + GRACE]
    again = max([a.due - ended for a in not_served], default=0)
    fell = [f"{len(wrong)} answers were wrong, {wrong[0].method} {wrong[0].path}: {wrong[0].said or 'a transfer that panicked was answered'}"] if wrong else []
    if late:
        slowest = max(late, key=lambda a: a.took)
        fell.append(f"{len(late):,} requests were not over within {LIMIT + GRACE:.0f} s, the slowest after {slowest.took:.1f} s, {slowest.path.partition('?')[0]}, "
                    f"due {slowest.due - ended:+.2f} s from the end of the trouble")
    if well is not None and again > well:
        fell.append(f"requests were still not served {again:.1f} s after the trouble")
    return {"asked": len(plain), "unserved": len(not_served), **{how: sum(a.ended == how for a in not_served) for how in ("refused", "panicked", "closed", "silent")},
            "early": sum(a.due + a.took < began for a in not_served), "first": 1000 * min(first, default=float("inf")), "again": 1000 * max(0, again),
            "slowest": 1000 * max(a.took for a in plain), "slowest_right": 1000 * max((a.took for a in plain if a.ended == "right"), default=0),
            "stopped": sum(a.panics for a in asked), "fell": fell}


def money(database, asked, found):
    """What is wrong with what the service left in its database."""
    # A request that was given up may still end its transaction.
    left = 1
    for _ in range(40):
        left = int(database.ask("postgres", f"select count(*) from pg_stat_activity where usename = '{ROLE}' and state <> 'idle'"))
        if left == 0:
            break
        time.sleep(0.1)
    fell = [f"{left} commands or transactions are left open"] if left else []
    if (many := len(list(pids(database, "")))) > CONNECTIONS:
        fell.append(f"it has {many} connections, and may have {CONNECTIONS}")
    ask = lambda text: database.ask(postgres.CHANGED, text)
    written = set(map(int, ask("select key from ledger").split()))
    transfers = {a.key: a for a in asked if a.key is not None}
    # Told that it was not done, though it was: its commit was on its way when the connection was lost. No service can know better.
    found["untold"] = sum(key in transfers and transfers[key].ended != "right" for key in written)
    if lost := [key for key, a in transfers.items() if a.ended == "right" and key not in written]:
        fell.append(f"{len(lost)} transfers were answered and are not written down")
    if half := [key for key in written if key not in transfers or transfers[key].panics]:
        fell.append(f"{len(half)} transfers are written down that panicked, or that nobody asked for")
    if (total := int(ask("select sum(balance)::bigint from accounts"))) != ACCOUNTS * EACH:
        fell.append(f"the accounts hold {total:,}, and held {ACCOUNTS * EACH:,}")
    if odd := int(ask(f"""select count(*) from accounts a where balance <> {EACH} + coalesce((select sum(amount) from ledger where target = a.id), 0)
                          - coalesce((select sum(amount) from ledger where source = a.id), 0)""")):
        fell.append(f"{odd} accounts do not hold what the transfers say")
    return fell


def prepared(cores=None, name="postgres"):
    """The server, with the roles of the service and of the other program."""
    database = postgres.Postgres(OUT, cores, name)
    for role in (ROLE, "other"):
        database.ask("postgres", f"create role {role} login password '{database.password}'")
    return database


def lane(at, build, program, turn, names):
    """The cases NAMES of the check for one service, with the inputs TURN, 0 or 1, on a server of its own, beside the other lanes: what no service may
    do, or that it does not work while nothing is wrong with its database. What else it does not stand is for the tables."""
    # The ports of `web.next_port` end at 30,000, and no two lanes may have the same.
    assert at < 20
    web.PORT[0] += 500 * at
    web.OUT = OUT / f"lane-{at}"
    web.OUT.mkdir(parents=True, exist_ok=True)
    unfit, database = [], prepared(name=f"postgres-{at}")
    try:
        for name in names:
            kind = CASES[name][3 if turn else 1]
            found = one(database, program, kind(database, True), 1 + BUNCH / 2, 3.5)
            print(f"  {name} {turn + 1}, {build}: {found['unserved']:,} of {found['asked']:,} not served"
                  + "".join(f"; {what}" for what in (found["note"], *found["fell"]) if what), file=sys.stderr, flush=True)
            why = [w for w in found["fell"] if "not over within" not in w and "still not served" not in w]
            # Where the server is started with too little room, the trouble is there from the first request on.
            if why or found["early"] and not kind.settings:
                unfit.append(f"{build}, {name} {turn + 1}: {'; '.join(why) or 'requests were not served before the trouble began'}\n{found['said']}")
    finally:
        # A process of a pool ends without what `atexit` was told.
        database.stop()
    return unfit


# ---- the tables

SHOWN = [("Requests, those that panic left out", "asked", "{:,.0f}"), ("Not served", "unserved", "{:,.0f}"), ("... refused, 503", "refused", "{:,.0f}"),
         ("... the connection closed, or 500", "ended", "{:,.0f}"), ("The first right answer after the trouble, ms", "first", "{:,.0f}"),
         ("The last request not served came so long after it, ms", "again", "{:,.0f}"), ("The slowest right answer, ms", "slowest_right", "{:,.0f}"),
         ("The slowest of all to be over, ms", "slowest", "{:,.0f}"), ("Done, though the client was told it was not", "untold", "{:,.0f}"),
         ("The time of the processor, s", "processor", "{:.2f}"), ("The most memory, MB", "peak", "{:.1f}")]


def value(run, key):
    if key == "ended":
        return run["closed"] + run["panicked"] + run["silent"]
    return run[key] / web.MB if key == "peak" and run[key] else run[key]


def report(result):
    builds = list(result["builds"])
    print(f"\nOn {result['machine']['system']}, {result['machine']['architecture']}, PostgreSQL {result['postgres']}, medians of {len(result['rounds'])}. "
          f"A service that did not stand one round did not stand.")
    for name, what in result["cases"]:
        runs = {b: [r[name][b] for r in result["rounds"]] for b in builds}
        print(f"\n### {name}\n\n{what}.\n")
        print("| | " + " | ".join(builds) + " |\n|---|" + "---:|" * len(builds))
        fell = {b: sum(bool(r["fell"]) for r in runs[b]) for b in builds}
        print("| It stood | " + " | ".join(f"**no**, {fell[b]} of {len(runs[b])}" if fell[b] else "yes" for b in builds) + " |")
        for what, key, written in SHOWN:
            seen = {b: [v for r in runs[b] if (v := value(r, key)) is not None] for b in builds}
            if any(any(some) for some in seen.values()):
                print(f"| {what} | " + " | ".join(written.format(statistics.median(some)).replace("inf", "never") if some else "—" for some in seen.values()) + " |")
        for b in builds:
            for why in sorted({w for r in runs[b] for w in r["fell"]}):
                print(f"\n{b}: {why}.")
        notes = sorted({f"{b}: {r['note']}" for b in builds for r in runs[b] if r["note"]})
        print("\n" + "; ".join(notes) + "." if notes else "")
    if (late := max(r[name][b]["lag"] for r in result["rounds"] for name, _ in result["cases"] for b in builds)) > 50:
        print(f"\nWhat asks was behind its own time by up to {late:,.0f} ms.")


def self_test():
    def run(ended, took, due, panics=False):
        made = Asked(due, "GET", "/", None, panics=panics)
        made.ended, made.took = ended, took
        return made

    # The trouble from 3 to 4: one lost in it, one just after, and one that was served late.
    asked = [run("right", 0.001, 1), run("refused", 0.5, 3.2), run("closed", 0.01, 4.5), run("right", 1.2, 3), run("right", 0.001, 4.1), run("panicked", 0.1, 3.5, True)]
    found = counted(asked, 3, 4, 6)
    assert (found["asked"], found["unserved"], found["refused"], found["closed"], found["early"], found["stopped"], found["fell"]) == (5, 2, 1, 1, 0, 1, []), found
    assert round(found["first"]) == 101 and round(found["again"]) == 500 and round(found["slowest_right"]) == 1200, found
    assert "still not served 0.5 s" in counted(asked, 3, 4, 0.4)["fell"][0]
    assert "wrong" in counted([*asked, run("right", 0.1, 3.5, True)], 3, 4, 6)["fell"][0]
    assert "not over within 3 s, the slowest after 7.0 s" in counted([*asked, run("refused", 7, 3.5)], 3, 4, 6)["fell"][0]
    assert counted([run("refused", 0.1, 3)], 3, 4, None)["first"] == float("inf")
    draws = [[(a.path, a.panics) for a in map(lambda n: drawn(draw, n, 0, how), range(1, 400))] for how in (None, "any", "hot") for draw in [random.Random(1)]]
    assert not any(p for _, p in draws[0]) and all(sum(p for _, p in some) == 7 for some in draws[1:]), draws
    assert all(int(path.split("from=")[1].split("&")[0]) < int(path.split("to=")[1].split("&")[0]) for some in draws for path, _ in some if "from=" in path)
    assert all("from=1&" in path for path, p in draws[2] if p)
    one = {**found, "untold": 1, "processor": 1.5, "peak": 10 * web.MB, "note": "3 connections cut", "lag": 1.0}
    result = {"builds": ["SG", "Go pgxpool"], "cases": [("cut", CASES["cut"][0])], "postgres": "18.1", "machine": {"system": "Linux", "architecture": "arm64"},
              "rounds": [{"cut": {"SG": one, "Go pgxpool": {**one, "unserved": 0, "peak": None, "fell": ["it fell"]}}}]}
    with contextlib.redirect_stdout(io.StringIO()) as written:
        report(result)
    for line in ("### cut\n\nA connection is cut every 100 ms, for ten seconds.\n", "| It stood | yes | **no**, 1 of 1 |", "| Not served | 2 | 0 |", "| The most memory, MB | 10.0 | — |",
                 "Go pgxpool: it fell.", "SG: 3 connections cut"):
        assert line in written.getvalue(), written.getvalue()
    print("the requests are drawn alike for all, and the arithmetic holds")


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("names", nargs="*", metavar="CASE", help="only these cases")
    parser.add_argument("--linux", action="store_true", help="on Linux, in the image `sg-server`")
    parser.add_argument("--closing", action="store_true", help="the second input in place of the first")
    parser.add_argument("--check", action="store_true", help="only that every service does its work and loses no money")
    parser.add_argument("--short", action="store_true", help="with --check: the first inputs alone")
    parser.add_argument("--self-test", action="store_true", help="only the arithmetic")
    parser.add_argument("--list", action="store_true", help="the cases, nothing started")
    parser.add_argument("--only", default="", help="only these builds, with commas between them")
    parser.add_argument("--rounds", type=int, default=3)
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
        for name, (first, _, second, _) in CASES.items():
            print(f"{name:8} {first}\n{'':8} {second}")
        return
    if unknown := set(a.names) - set(CASES):
        sys.exit(f"no case is called {', '.join(sorted(unknown))}; --list tells them")
    if a.linux:
        programs = [(f"outage/{Path(path).name}", folder, how[2:-3]) for _, how, folder, path in builds_of() if how[0] == "go"]
        sys.exit(measure.on_linux("trials/outage.py", [w for w in sys.argv[1:] if w != "--linux"], programs, RUNS.name, files=65536, share=0.8))
    web.OUT.mkdir(parents=True, exist_ok=True)
    OUT.mkdir(parents=True, exist_ok=True)
    measure.build_sg()
    measure.with_modules(HERE / "sg", OUT / "sg", measure.SG_MODULES["server/outage"])
    built = web.build_servers(builds_of(a.only.split(",") if a.only else None))
    chosen = {name: case for name, case in CASES.items() if not a.names or name in a.names}
    if a.check:
        lanes = [(build, turn) for turn in ((0,) if a.short else (0, 1)) for build in built]
        with concurrent.futures.ProcessPoolExecutor(min(len(lanes), os.cpu_count())) as pool:
            running = [pool.submit(lane, at, build, built[build], turn, list(chosen)) for at, (build, turn) in enumerate(lanes)]
            unfit = [why for one_lane in running for why in one_lane.result()]
        if unfit:
            sys.exit("\n".join(unfit))
        print("every service does its work, and no money is lost")
        return
    servers, cores, askers = web_sql.quarters()
    if askers:
        # This program is what asks.
        os.sched_setaffinity(0, askers)
    database = prepared(cores)
    seed = a.seed if a.seed is not None else random.SystemRandom().randrange(1 << 32)
    draw = random.Random(seed)
    taken = datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    rounds = []
    for i in range(a.rounds):
        seen = {}
        for name in draw.sample(list(chosen), len(chosen)):
            kind = chosen[name][3 if a.closing else 1]
            runs = {build: one(database, built[build], kind(database, False), BEFORE, kind.after or AFTER, servers) for build in draw.sample(list(built), len(built))}
            seen[name] = {build: {key: v for key, v in runs[build].items() if key != "said"} for build in built}
            print(f"  round {i + 1} of {a.rounds}: {name}", file=sys.stderr, flush=True)
        rounds.append(seen)
    result = {"cases": [(name, case[2 if a.closing else 0]) for name, case in chosen.items()], "taken": taken, "seed": seed, "closing": a.closing, "postgres": database.version,
              "connections": CONNECTIONS, **measure.machine(),
              "builds": {name: " ".join(str(w).replace(str(measure.ROOT) + "/", "") for w in how) for name, how, _, _ in builds_of(built)}, "rounds": rounds}
    path = RUNS / f"outage{'-closing' if a.closing else ''}-{sys.platform}-{taken}.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(result, indent=1) + "\n", encoding="utf-8")
    print(f"  every number is in {path}", file=sys.stderr, flush=True)
    report(result)


if __name__ == "__main__":
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(1))
    main()
