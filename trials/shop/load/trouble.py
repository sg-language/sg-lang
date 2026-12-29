#!/usr/bin/env python3
"""What the shop does when something goes wrong (choices 4525, 4527, 4528, 4529, 4530, 4531, 4533): a request panics, the program is ended where it stands, its database is
started again, the program or a table stands still, it may open no file more, its disk is full, it may take no more memory, its log is taken away
again and again, its servers are stopped one after the other as for a new version. trouble.md beside this file says what each case is for. Run from the repository's root:

    python3 trials/shop/load/trouble.py --linux          every case, three rounds, in the image `sg-server` (podman); on Linux itself without `--linux`
    python3 trials/shop/load/trouble.py panic kill       only the cases whose names begin so
    python3 trials/shop/load/trouble.py --closing        the second input of each case, when the module is closed
    python3 trials/shop/load/trouble.py --check          that every server goes through every case, both inputs, briefly; on macOS too
    python3 trials/shop/load/trouble.py --self-test      only the arithmetic
    python3 trials/shop/load/trouble.py --list           the cases, both inputs, nothing started
    python3 trials/shop/load/trouble.py --slowest 6000   the requests a second the load is two fifths of, instead of finding them
    python3 trials/shop/load/trouble.py --tables FILE    the tables again from the numbers of a run, nothing tried
    SG_COMPILER=path python3 trials/shop/load/trouble.py the same with another build of sg

Every case has the same load: the visits of `load.py` at two fifths of what the slowest of the three answers in time, by customers who press again
when an order or a payment is not answered, and beside them a probe every 2 ms (`probe.py`). Fifteen seconds in, the trouble begins; fifteen seconds
after its end the load ends. A program that ends is started again at once, whatever ended it, as by what runs a service.

A shop stands when no answer was wrong, the program ended only where the case ended it, every probe had some answer within a second of the limit the
shop gives itself, all was well again before the load ended, and the money adds up: every order is one a customer was told of or heard nothing of,
each is charged once, the stock is what was there less what was sold, and nothing is left open in the database. How long nobody was served, and how
long it took until answers came as fast as before, is counted beside that.
"""
import argparse
import bisect
import concurrent.futures
import contextlib
import datetime
import http.client
import io
import json
import math
import os
import random
import re
import resource
import select
import shutil
import signal
import socket
import ssl
import statistics
import subprocess
import sys
import threading
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE)]

import load  # noqa: E402
import check  # noqa: E402
import lasting  # noqa: E402
import measure  # noqa: E402
import postgres  # noqa: E402
import web  # noqa: E402
from load import NAMES  # noqa: E402
from measure import MACOS  # noqa: E402
from probe import HOW  # noqa: E402

RUNS = measure.OUT / "shop-trouble-runs"
# The share of what the slowest answers in time that the customers ask for.
SHARE = 0.4
# Seconds of the load before the trouble, once it is warm, and after its end, and those at the end in which all must be well.
BEFORE, AFTER, WELL = 5.0, 15.0, 2.0
# How long the shop gives a request with its database, and how long past that an answer may come.
LIMIT, GRACE = 5.0, 1.0
# The probes: seconds from one to the next, how many are on their way at most, and how long one waits for its answer.
GAP, ALONG, WAITS = 0.002, 256, 8.0
# For how many seconds a customer presses again when an order or a payment is not answered, and how long the service that takes payments takes.
PRESSES, PAYMENT = 30, 0.1
# A commit is in the log of PostgreSQL before it is answered, so that a server that falls loses none.
SETTINGS = {"synchronous_commit": "on"}
# What runs a service gives up when it had to start it so often in so many seconds (systemd: `StartLimitBurst`, `StartLimitIntervalSec`).
STARTS, WITHIN = 5, 10.0
SEED = 4525
# How many files a program may have open where a case holds it to that (`ulimit -n`), and how many customers come at once there: each has a
# connection, which is a file of the program.
FILES, FEW = 256, 100
# For how many seconds the crowd that holds those files goes on coming, where the program does not take all of it at once.
GATHERS = 5.0
RIGHT, REFUSED, BROKEN, CLOSED, SILENT, HELD, WRONG = range(len(HOW))
# Where a probe says, after when it was due, how long it took, how it ended and whether it asked for `/health`, that it opened a connection for itself.
FRESH = 4
MB = 1024 * 1024
# The megabytes of the disk a case keeps the pictures and the log of a shop on, and those of a check. Where the trial runs in a container, each
# folder of `DISKS` is such a disk, made with the container (`--tmpfs`): one for each server and input that a check runs side by side.
DISK, SMALL_DISK, DISKS = 256, 16, Path("/disks")
# The pictures that are sent at once where they are to fill the disk, each as large as one may be, the share of it that is sent before its
# sender goes, the bytes of a piece, and the room the disk has left when they come: half of what they send.
SENDERS, SENT, PIECE, MOST = 32, 0.75, 16384, 2 * MB
ROOM = int(SENDERS * SENT * MOST / 2)
# The share of its requests a log must have lines for once its disk has room again: when the two were counted is not one moment.
RESUMED = 0.9
# The megabytes of memory a case holds a program to, the share of them Go's collector is told of, how many sign in at one moment, how many send a
# picture at once, and for how many seconds one of either waits for its answer.
MEMORY, TOLD, SIGNERS, UPLOADS, WAITED = 128, 0.9, 100, 200, 30
# How often the log is taken away, how many seconds apart, and the same where it is taken often; and for how many seconds the program is
# waited for until the log is there again under its name.
TAKEN, APART, OFTEN, CLOSE, OPENS = 10, 1.0, 100, 0.1, 5.0
# What stands before two servers of a shop and hands each connection to one of them, the oldest of it that is taken, every how many
# milliseconds it asks each server whether it is ready, and how many answers in a row change what it holds of one.
BALANCER, OLDEST, ASKS, CHANGES = "haproxy", (2, 8), 100, 2
# How often each of the two servers is stopped and started again, how many seconds lie between one stop and the next, and for how many
# seconds a server that was told to stop is waited for: what it may take to answer what it has begun, with the time it goes on before that.
TURNS, EVERY, ENDS = 5, 2.0, 25 + check.DRAIN / 1000 + 5
# Where a server is stopped in the middle of something: how many customers wait at a stream of events, how many administrators read a report,
# over how many seconds each reads one, and how many seconds lie between one stop and the next there, in which a server ends what it has begun.
WAIT, READERS, READ, SLOWLY = 50, 4, 3.0, 5.0
# Where the system keeps its groups (cgroup v2), and what gives the trial one of its own to make others in, run by `root` with the number of
# the user and that of the process of the trial: that process goes into a group below it, and the user may write to both. A group with
# processes of its own gives its children no say over memory, but for the first of all groups; in a container, where the first is not that
# one, every process there is goes with ours.
GROUPS = Path("/sys/fs/cgroup")
GIVEN = """set -e
cd /sys/fs/cgroup
mkdir -p sg-trial/main
echo "$2" > sg-trial/main/cgroup.procs
if ! grep -qw memory cgroup.subtree_control; then
    for process in $(cat cgroup.procs); do echo "$process" > sg-trial/main/cgroup.procs 2>/dev/null || true; done
    echo +memory > cgroup.subtree_control
fi
echo +memory > sg-trial/cgroup.subtree_control
chown "$1" sg-trial sg-trial/cgroup.procs sg-trial/main sg-trial/main/cgroup.procs
"""


class Fell(Exception):
    """What a shop did not stand."""


# ---- one server

class Kept(load.Shop):
    """A server that is started again when it ends, at once and whatever ended it (`Restart=always`, `RestartSec=0`)."""
    def __init__(self, desk, name, payments):
        super().__init__(desk, name, payments)
        self.desk = desk
        # Whether requests may ask it to panic; the lives that ended, each with when, how, and the bytes its log had then; what was asked of each
        # before the case ended it; and the seconds of the processor those lives took.
        self.trial, self.lives, self.asked, self.spent, self.last = False, [], {}, 0.0, 0.0
        self.guard, self.over, self.gave_up, self.watching = threading.Lock(), False, False, None
        # The small disk its pictures and its log are on, where a case has one; what it had counted and the bytes of its log when that disk had
        # room again; and the lines its log has not, with those of them the standard error has.
        self.disk, self.marked, self.missing, self.aside = None, None, None, None
        # The bytes of memory Go's collector is told to stay below, where a case holds the program to some.
        self.told = None
        # The logs that were taken away from it, each under the name it was given, and the lines of all its logs that are no whole line.
        self.taken, self.torn = [], 0

    # How many servers it is.
    servers = 1

    def environment(self):
        # `GOMEMLIMIT` is read by the runtime of Go, and by nothing in the other two.
        return {**super().environment(), **({"SHOP_TRIAL": "1"} if self.trial else {}), **({"SHOP_FOLDER": str(self.disk.at / "images")} if self.disk else {}),
                **({"GOMEMLIMIT": str(self.told)} if self.told else {})}

    def on(self, disk):
        """Its pictures and its log are on DISK from now on."""
        shutil.move(self.folder / "images", disk.at / "images")
        self.disk, self.log = disk, disk.at / "log"

    def mark(self):
        """The disk has room again: from here on the log must have its lines."""
        with contextlib.suppress(OSError, AssertionError, ValueError):
            self.marked = (self.counted(), self.log.stat().st_size if self.log.exists() else 0)

    def start(self):
        super().start()
        if not self.watching:
            self.watching = threading.Thread(target=self.watch, daemon=True)
            self.watching.start()

    def watch(self):
        while True:
            process = self.process
            code = process.wait()
            with self.guard:
                if self.over:
                    return
                now = time.monotonic()
                # Read before the next one is there: what it wrote is all of the log up to here.
                size = self.log.stat().st_size if self.log.exists() else 0
                self.lives.append({"ended": now, "code": code, "size": size, "counted": self.asked.get(process.pid)})
                self.spent, self.last = self.spent + self.last, 0.0
                if sum(now - life["ended"] < WITHIN for life in self.lives) >= STARTS:
                    self.gave_up = True
                    return
                load.Shop.start(self)

    def kill(self):
        """Ends it where it stands, as the system does with a program that takes too much, and as `kill -9` does. What it had counted until then is
        asked first: its log must have as many lines."""
        counted = None
        with contextlib.suppress(OSError, AssertionError, ValueError):
            counted = self.counted()
        with self.guard:
            self.asked[self.process.pid] = counted
            self.process.send_signal(signal.SIGKILL)

    def lost(self):
        """How many lines of the log the lives that were ended lost, at least: the requests each had counted when it was last asked, less the lines
        it wrote. None where one could not be asked."""
        lines, start, lost = self.log.read_bytes() if self.log.exists() else b"", 0, 0
        for life in self.lives:
            if life["counted"] is None:
                return None
            lost += max(0, life["counted"] - lines[start:life["size"]].count(b'"route"'))
            start = life["size"]
        return lost

    def used(self):
        with self.guard:
            with contextlib.suppress(OSError, IndexError, ValueError):
                self.last = web.Server.used(self)
            return self.spent + self.last

    def holds(self, what="VmRSS"):
        with contextlib.suppress(OSError, AttributeError, ValueError, subprocess.CalledProcessError):
            return web.Server.holds(self, what)
        return 0

    def fail(self, why):
        said = (self.folder / "stderr").read_text(errors="replace")[-1500:].strip()
        raise Fell(f"it {why}" + (f"\n{said}" if said else ""))

    def end(self, panicked=0):
        """Stops it as a service is stopped, and holds the log of its last life to its counters. A program of SG that saw a panic ends with 1,
        which is taken where every panic it saw was asked for."""
        lines = self.answered() + 1
        with self.guard:
            self.over = True
        self.process.send_signal(signal.SIGTERM)
        try:
            code = self.process.wait(40)
        except subprocess.TimeoutExpired:
            self.fail("has not ended 40 s after SIGTERM")
        said = (self.folder / "stderr").read_text(errors="replace")
        if code != 0 and not (code == 1 and panicked and said.count("panic: ") == said.count("panic: asked to, ")):
            self.fail(f"ended with {code}")
        start, log = self.lives[-1]["size"] if self.lives else 0, self.log.read_bytes() if self.log.exists() else b""
        told = self.gone + log[start:].count(b'"route"')
        if self.taken:
            # Each request has its line in one of the files, whichever the program had open when it wrote it, and a line is whole where it is.
            parts = [taken.read_bytes() for taken in self.taken]
            told += sum(part.count(b'"route"') for part in parts)
            self.torn = sum(torn(part) for part in (*parts, log))
            self.missing = lines - told
            if self.torn:
                self.fail(f"has {self.torn:,} lines in its logs that are no whole line")
        if self.disk:
            # What was written while the disk was full is gone, or is where the program wrote it instead; both are counted, and neither is held
            # against it. A log that stays silent once there is room is.
            self.missing = max(0, lines - told)
            self.aside = min(self.missing, said.count('"route"'))
            if self.marked and (wrote := log[self.marked[1]:].count(b'"route"')) < RESUMED * (since := lines - self.marked[0]):
                self.fail(f"has {wrote:,} lines in its log for the {since:,} requests since its disk had room again")
        elif told != lines:
            self.fail(f"has {told:,} lines in its log{'s' if self.taken else ''} for the {lines:,} requests of its last life")

    def away(self):
        """Nothing of it goes on running, however its case ended."""
        with self.guard:
            self.over = True
        if getattr(self, "process", None) and self.process.poll() is None:
            self.process.kill()
            self.process.wait()


class Copy(Kept):
    """One of the two servers of a shop that has a balancer before it: the port, the log and the lives are its own, and all else is the shop's."""
    def __init__(self, pair, number):
        self.__dict__.update(pair.__dict__)
        self.pair, self.name, self.folder = pair, f"{pair.name}, server {number}", pair.folder / f"server-{number}"
        self.folder.mkdir()
        self.port, self.log = postgres.free_port(), self.folder / "log"
        self.lives, self.asked, self.spent, self.last = [], {}, 0.0, 0.0
        self.guard, self.over, self.gave_up, self.watching = threading.Lock(), False, False, None

    def environment(self):
        # It goes on for a while once it is told to stop, which is when the balancer learns of it: `load.Shop` has nobody who would.
        return {**super().environment(), "SHOP_FOLDER": str(self.pair.folder / "images"), "SHOP_DRAIN": str(check.DRAIN)}


class Pair(Kept):
    """Two servers of one shop, with one database, one folder of pictures and one secret, and before them a balancer that hands each connection
    to a server which says it is ready (HAProxy, `mode tcp`): it reads nothing of what is said, so that a customer speaks TLS and HTTP with the
    server itself, and it is the server that sends its customers elsewhere when it stops. The port of the shop is that of the balancer."""
    servers = 2
    lives = property(lambda self: sorted((life for copy in self.copies for life in copy.lives), key=lambda life: life["ended"]), lambda self, lives: None)
    gave_up = property(lambda self: any(copy.gave_up for copy in self.copies), lambda self, gave_up: None)
    copies = ()

    def start(self):
        self.copies = [Copy(self, number) for number in (1, 2)]
        for copy in self.copies:
            copy.start()
        for copy in self.copies:
            copy.until("/ready", 200)
        self.tells = postgres.free_port()
        # Nothing is tried twice and nothing is sent to the other server instead: a connection the balancer could not hand on is one a customer lost.
        setting = f"""global
    maxconn 20000
    stats socket 127.0.0.1:{self.tells} level admin
defaults
    mode tcp
    retries 0
    timeout connect 2s
    timeout client 1h
    timeout server 1h
    timeout check 2s
frontend customers
    bind 127.0.0.1:{self.port}
    default_backend shop
backend shop
    balance roundrobin
    option httpchk
    http-check send meth GET uri /ready ver HTTP/1.1 hdr host 127.0.0.1 hdr connection close
    http-check expect status 200
    default-server check check-ssl verify none inter {ASKS}ms fall {CHANGES} rise {CHANGES}
""" + "".join(f"    server s{number} 127.0.0.1:{copy.port}\n" for number, copy in enumerate(self.copies, 1))
        (self.folder / "balancer").write_text(setting)
        # With what asks, and not with what is asked.
        self.process = subprocess.Popen([*load.pinned(self.desk.cores[2]), balancer(), "-db", "-f", self.folder / "balancer"],
                                        stdout=open(self.folder / "stdout", "w"), stderr=open(self.folder / "stderr", "a"))
        for copy in self.copies:
            self.knows(copy)

    def says(self):
        """What the balancer tells of each server, by the number of the server."""
        with socket.create_connection(("127.0.0.1", self.tells), 2) as line:
            line.settimeout(2)
            line.sendall(b"show stat\n")
            text = b"".join(iter(lambda: line.recv(65536), b"")).decode()
        head, *rows = text.strip().splitlines()
        names = head.lstrip("# ").split(",")
        rows = [dict(zip(names, row.split(","))) for row in rows]
        return {int(row["svname"][1:]): row for row in rows if row["pxname"] == "shop" and row["svname"][1:].isdigit()}

    def knows(self, copy, seconds=5.0):
        """Waits until the balancer holds a server to be ready, which says so itself by now."""
        until, number, last = time.monotonic() + seconds, self.copies.index(copy) + 1, None
        while time.monotonic() < until:
            with contextlib.suppress(OSError, KeyError):
                if (last := self.says()[number]["status"]) == "UP":
                    return
            if self.process.poll() is not None:
                break
            time.sleep(0.01)
        said = (self.folder / "stderr").read_text(errors="replace")[-1500:].strip()
        sys.exit(f"  {self.name}: the balancer does not hold server {number} to be ready {seconds:.0f} s after it said so, but {last}\n{said}")

    def used(self):
        return sum(copy.used() for copy in self.copies)

    def holds(self, what="VmRSS"):
        return sum(copy.holds(what) for copy in self.copies)

    def lost(self):
        lost = [copy.lost() for copy in self.copies]
        return None if None in lost else sum(lost)

    def end(self, panicked=0):
        """The balancer first: it asks each server whether it is ready ten times a second, and a server is held to its log once nobody asks."""
        self.process.terminate()
        self.process.wait(10)
        for copy in self.copies:
            copy.end(panicked)

    def away(self):
        for copy in self.copies:
            copy.away()
        super().away()


def balancer():
    """The program that balances, which must be there and not older than `OLDEST`."""
    if not (found := shutil.which(BALANCER)):
        sys.exit(f"{BALANCER} is needed, {'.'.join(map(str, OLDEST))} or newer: https://www.haproxy.org")
    said = subprocess.run([found, "-v"], capture_output=True, text=True).stdout
    version = re.search(r"version (\d+)\.(\d+)[.\d]*", said)
    if not version or tuple(map(int, version.groups())) < OLDEST:
        sys.exit(f"{BALANCER} {'.'.join(map(str, OLDEST))} or newer is needed, and {found} says: {said.strip()[:200]}")
    balancer.version = version[0].removeprefix("version ")
    return found


def torn(text):
    """How many lines of a log are no whole line: each is what one event says, from its first brace to its last, and ends where the next begins."""
    *lines, last = text.split(b"\n")
    return sum(not (line.startswith(b"{") and line.endswith(b"}")) for line in lines) + bool(last)


class Probes:
    """The probes beside the load, in a process of their own."""
    def __init__(self, desk, shop, keep=True, again=False):
        self.to = shop.folder / "probes.json"
        setting = {"port": shop.port, "certificate": str(check.OUT / "certificate.pem"), "products": shop.sizes[1], "gap": desk.gap, "along": ALONG, "patience": WAITS,
                   "seed": SEED, "to": str(self.to), "keep": keep, "again": again}
        self.process = subprocess.Popen([sys.executable, HERE / "probe.py"], stdin=subprocess.PIPE, text=True)
        self.process.stdin.write(json.dumps(setting) + "\n")
        self.process.stdin.close()

    def end(self):
        """Every probe: when it was due, how long it took, how it ended."""
        self.process.send_signal(signal.SIGTERM)
        try:
            code = self.process.wait(WAITS + 20)
        except subprocess.TimeoutExpired:
            self.process.kill()
            code = self.process.wait()
        if code != 0 or not self.to.exists():
            sys.exit(f"  what probes the shop ended with {code}")
        return json.loads(self.to.read_text())


class Desk(load.Desk):
    """That of `load.py`, with how long the load goes on before the trouble and after it, how far apart the probes are and how long a customer presses again."""
    def __init__(self, *args, **more):
        super().__init__(*args, **more)
        self.before, self.after, self.gap, self.patience = (1.5, 5.0, 0.01, 3) if self.small else (BEFORE, AFTER, GAP, PRESSES)
        # Which of the small disks of a container is this one's.
        self.spot = 0


# ---- what goes wrong. `happen` does it and says when it was over.

class Trouble:
    """What a case does to a shop under its load. `panics` are the shares of all requests and of the orders that are asked to panic while it lasts,
    `ends` how often the case itself ends the program, `still` that the program can answer nothing meanwhile, `complaints` what PostgreSQL may
    say of it in its log, and `lasts` the seconds it is given. `files` is how many files the program may have open and `clients` how many
    customers come at once, where those are not as ever; `queued` says that the program can take no new connection meanwhile, `alone` that every
    request comes over a connection of its own, and `share` is the part of the load that is asked for. `disk` says that the pictures and the log
    are on a small disk of their own, `memory` that the program is held to so much memory, and `whole` that the case takes nothing a probe
    needs, so that each must be served. `pair` says that the shop is two servers with a balancer before them, and `served` that every request
    of the customers must be served as well, and that a server which is stopped has a line in its log for all it had counted. What a case
    counted itself is in `seen`, and what the shop did not stand in it in `fell`."""
    panics, ends, still, complaints, lasts = None, 0, False, None, 0
    files, clients, queued, alone, share = None, None, False, False, 1.0
    disk, memory, whole = False, False, False
    pair, served, http2 = False, False, False

    def __init__(self, desk, shop):
        self.desk, self.shop, self.seen, self.fell = desk, shop, {}, []

    def ready(self):
        """What a case needs of a shop that is there, before its customers come."""

    def happen(self):
        time.sleep(self.lasts)
        return time.monotonic()

    def let_go(self):
        """The load is over: what a case still holds of the shop is let go, and what it finds then is in `seen` and `fell` as well."""


class Panics(Trouble):
    """One request in a thousand is asked to panic, before its work begins, for thirty seconds."""
    panics = (0.001, 0.001)

    def __init__(self, desk, shop):
        super().__init__(desk, shop)
        self.lasts = desk.few(30, 3)
        # So few requests are asked in a check that none of a thousand would be drawn.
        if desk.small:
            self.panics = tuple(min(1, 200 * share) for share in self.panics)


class OrderPanics(Panics):
    """One order in ten, once its rows are written and before they are kept."""
    panics = (0, 0.1)

    def __init__(self, desk, shop):
        super().__init__(desk, shop)
        self.panics = (0, 0.5) if desk.small else self.panics


class Killed(Trouble):
    """The program is ended where it stands, `times` times, `apart` seconds from one to the next."""
    times, apart = 1, 3

    def __init__(self, desk, shop):
        super().__init__(desk, shop)
        # What starts a program again gives up after five times in ten seconds, and a check has them closer together.
        self.times = desk.few(self.times, min(self.times, 3))
        self.ends, self.apart = self.times, desk.few(self.apart, 1.5)
        self.lasts = self.apart * (self.times - 1) + 1

    def happen(self):
        for turn in range(self.times):
            if turn:
                time.sleep(self.apart)
            self.shop.kill()
        return time.monotonic()


class KilledOften(Killed):
    times = 5


class Restarted(Trouble):
    """PostgreSQL is told to stop, with whoever is connected, and is started again at once, as when it is upgraded."""
    how, away = signal.SIGINT, 0
    complaints = r"terminating connection due to administrator command|the database system is shutting down"

    def __init__(self, desk, shop):
        super().__init__(desk, shop)
        self.away = desk.few(self.away, min(self.away, 2))
        self.lasts = self.away + 5

    def happen(self):
        database = self.desk.database
        database.end(self.how)
        time.sleep(self.away)
        return database.start(**SETTINGS)


class Away(Restarted):
    """PostgreSQL falls, as when its machine fails, and is there again ten seconds later."""
    how, away = signal.SIGQUIT, 10
    complaints = (r"terminating connection because of crash of another server process|terminating connection due to immediate shutdown command"
                  r"|the database system is in recovery mode|the database system is not yet accepting connections|the database system is shutting down")


class Frozen(Trouble):
    """The program stands still for thirty seconds, as one that the system has no memory or no processor for."""
    still = True

    def __init__(self, desk, shop):
        super().__init__(desk, shop)
        self.lasts = desk.few(30, 4)

    def happen(self):
        process = self.shop.process
        process.send_signal(signal.SIGSTOP)
        time.sleep(self.lasts)
        process.send_signal(signal.SIGCONT)
        return time.monotonic()


class Locked(Trouble):
    """The table of the orders is locked for thirty seconds, as by a migration that was not thought through."""
    def __init__(self, desk, shop):
        super().__init__(desk, shop)
        # It has the table once those who read it now are through.
        self.locked = desk.few(30, 3)
        self.lasts = self.locked + 2

    def happen(self):
        self.desk.database.ask(self.shop.db, f"begin;\nlock table orders in access exclusive mode;\nselect pg_sleep({self.locked});\ncommit;\n")
        return time.monotonic()


def takes(shop, seconds=1.0):
    """Whether the shop takes a new connection and greets it within SECONDS."""
    context = ssl.create_default_context(cafile=check.OUT / "certificate.pem")
    try:
        with socket.create_connection(("127.0.0.1", shop.port), timeout=seconds) as plain, context.wrap_socket(plain, server_hostname="127.0.0.1"):
            return True
    except OSError:
        return False


class Crowded(Trouble):
    """The program may have 256 files open. As many connections are opened to it, by a crowd that says nothing; it stays for ten seconds and goes.
    The program has files of its own, so it cannot take them all. A server that takes connections while it has a file for one leaves the rest
    before its door, where they take the place of whatever it closes, and can open no file meanwhile; one that keeps some files for the rest of
    its program, as SG's does, closes them as they come. Either way nothing new is served until the crowd goes."""
    files, clients, queued = FILES, FEW, True

    def __init__(self, desk, shop):
        super().__init__(desk, shop)
        self.stays = desk.few(10, 3)
        # The crowd is there within a second where the program takes it as it comes, and is looked at once.
        self.lasts = self.stays + GATHERS + 2

    def happen(self):
        crowd, until = [], time.monotonic() + GATHERS
        try:
            # A program lets no more wait before its door than it asked for when it began to listen, 128 with Rust's server, and one that is
            # busy when the crowd comes has as many waiting before it has taken one: who finds no room there comes again, until the crowd is
            # whole. Once the program has no file left, the door fills for good, and the rest would come no nearer.
            while len(crowd) < self.files and time.monotonic() < until:
                try:
                    crowd.append(socket.create_connection(("127.0.0.1", self.shop.port), timeout=1))
                except OSError:
                    time.sleep(0.05)
            time.sleep(1)
            # A program that ended under the crowd greets again as it is started, and is told of as one that ended.
            if takes(self.shop) and not self.shop.lives:
                sys.exit(f"  {self.shop.name}: with a crowd of {len(crowd)} it still greets a connection, and may have {self.files} files open: nothing held it to that")
            self.seen = {"crowd": len(crowd)}
            time.sleep(self.stays)
        finally:
            for one in crowd:
                one.close()
        return time.monotonic()


class Alone(Trouble):
    """The same limit, and every request of the customers and of the probes comes over a connection of its own, which is closed with its answer: a
    tenth of the load, each request a handshake. Nothing happens at one moment: a program that keeps a file of a connection that is gone, or is
    slow to give them back, has none left after some hundred requests."""
    files, clients, alone, share = FILES, FEW, True, 0.1

    def __init__(self, desk, shop):
        super().__init__(desk, shop)
        self.lasts = desk.few(30, 3)
        # A check asks for so little that a tenth of it would be a few requests.
        self.share = desk.few(self.share, 1.0)


class Disk:
    """A small disk in the memory of the machine: macOS has one made and puts it into a folder of the shop, a container has those it was started
    with, and elsewhere the system is asked for one (`sudo mount`), as on a machine of GitHub."""
    def __init__(self, desk, shop):
        self.megabytes, self.number, self.at, self.device = desk.few(DISK, SMALL_DISK), desk.spot, shop.folder / "disk", None
        self.given = not MACOS and os.path.ismount(DISKS / str(self.number))

    def make(self):
        if self.given:
            self.at = DISKS / str(self.number)
            for old in self.at.iterdir():
                shutil.rmtree(old) if old.is_dir() else old.unlink()
        else:
            self.at.mkdir(exist_ok=True)
            if os.path.ismount(self.at):
                # One that a run before this left, which was ended before it took it away.
                self.device = subprocess.run(["df", self.at], capture_output=True, text=True, check=True).stdout.splitlines()[-1].split()[0]
                self.end()
            if MACOS:
                self.device = subprocess.run(["hdiutil", "attach", "-nomount", f"ram://{self.megabytes * 2048}"], capture_output=True, text=True, check=True).stdout.split()[0]
                subprocess.run(["newfs_hfs", self.device], capture_output=True, check=True)
                subprocess.run(["diskutil", "mount", "-mountPoint", self.at, self.device], capture_output=True, check=True)
            else:
                how = f"size={self.megabytes}m,uid={os.getuid()},gid={os.getgid()},mode=700"
                if subprocess.run(["sudo", "-n", "mount", "-t", "tmpfs", "-o", how, "tmpfs", self.at], capture_output=True).returncode != 0:
                    sys.exit(f"  no small disk: {DISKS}/{self.number} is none, as `--linux` makes it, and `sudo -n mount -t tmpfs` is refused")
        if not 0.9 * self.megabytes * MB <= (has := self.room()) <= 1.1 * self.megabytes * MB:
            sys.exit(f"  the small disk at {self.at} has {has / MB:,.1f} MB free, and is to have {self.megabytes}")

    def end(self):
        if self.given:
            return
        if MACOS:
            subprocess.run(["hdiutil", "detach", self.device, "-force"], capture_output=True, check=False)
        else:
            subprocess.run(["sudo", "-n", "umount", "-l", self.at], capture_output=True, check=False)

    def room(self):
        """The bytes a program can still write to it."""
        has = os.statvfs(self.at)
        return has.f_bavail * has.f_frsize

    def fill(self, leave=0):
        """Takes its room but LEAVE bytes, with a file nobody reads; with none to leave, to the last byte."""
        with open(self.at / "ballast", "ab", buffering=0) as file:
            if (much := self.room() - max(leave, MB)) > 0 and hasattr(os, "posix_fallocate"):
                os.posix_fallocate(file.fileno(), 0, much)
                file.seek(0, os.SEEK_END)
            for piece in (MB, 4096, 1):
                with contextlib.suppress(OSError):
                    while self.room() - leave >= piece or not leave:
                        file.write(bytes(piece))

    def empty(self):
        (self.at / "ballast").unlink()


class Full(Trouble):
    """The pictures and the log are on a small disk, and that is full for ten seconds, to the last byte, and then has its room again. A picture that
    is sent meanwhile has no place, and a line of the log has none either; whatever needs no room goes on."""
    disk, whole = True, True

    def __init__(self, desk, shop):
        super().__init__(desk, shop)
        self.stays = desk.few(10, 3)
        self.lasts = self.stays + 2

    def happen(self):
        disk = self.shop.disk
        disk.fill()
        if disk.room():
            sys.exit(f"  {self.shop.name}: the disk still has {disk.room():,} bytes of room once it was filled: nothing was tried")
        time.sleep(self.stays)
        disk.empty()
        ended = time.monotonic()
        time.sleep(0.5)
        self.shop.mark()
        return ended


def sent(shop, number, until, found, share=1.0, product=None):
    """One picture as large as one may be, SHARE of it, a piece at a time, so that the last is sent at UNTIL: how it ended is added to FOUND. Who
    sends less than all of it goes at UNTIL, and who sends all of it waits for the answer. It is the picture of PRODUCT, or of one of those the
    customers look at, which a picture that is never whole does nothing to."""
    said, whole = b"", share == 1.0
    cookie = shop.model.cookie(1 + number % len(shop.admins), "admin", shop.admins[number % len(shop.admins)])
    head = f"PUT /products/{product or 1 + number % shop.sizes[1]}/image HTTP/1.1\r\nhost: 127.0.0.1\r\ncookie: shop={cookie}\r\ncontent-type: image/png\r\ncontent-length: {MOST}\r\n\r\n"
    left, piece = int(share * MOST) - len(check.PNG), os.urandom(PIECE)
    pieces = math.ceil(left / PIECE)

    def heard(seconds):
        """Whatever comes within SECONDS is its answer, but for what TLS says of itself, which is no bytes of ours: False once the other side closed."""
        nonlocal said
        while not said and select.select([line], [], [], max(0, seconds))[0]:
            line.settimeout(0.01)
            try:
                if not (said := line.recv(4096)):
                    return False
            except (ssl.SSLWantReadError, TimeoutError):
                break
            finally:
                line.settimeout(5)
        return True
    try:
        with socket.create_connection(("127.0.0.1", shop.port), timeout=5) as plain, shop.tls.wrap_socket(plain, server_hostname="127.0.0.1") as line:
            line.sendall(head.encode() + check.PNG)
            began = time.monotonic()
            for turn in range(1, pieces + 1):
                if not heard(began + turn * (until - began) / pieces - time.monotonic()):
                    return found.append("closed")
                if said or not whole and time.monotonic() >= until:
                    break
                line.sendall(piece[:min(PIECE, left)])
                left -= PIECE
            waits = time.monotonic() + WAITED
            while whole and not said and time.monotonic() < waits:
                if not heard(waits - time.monotonic()):
                    return found.append("closed")
            # The rest of an answer that came in pieces.
            while said and b"\r\n\r\n{" not in said and (more := line.recv(4096)):
                said += more
    except OSError:
        # Closed under what was still sent: an answer may have come before that, and is lost with the connection.
        return found.append("closed")
    if not said:
        return found.append("unanswered")
    status, body = said.partition(b"\r\n")[0].decode(errors="replace"), said.partition(b"\r\n\r\n")[2]
    return found.append("kept" if " 200" in status else "full" if " 500" in status and body.startswith(b'{"error":"broken"}') else "refused" if " 503" in status else status)


class Sent(Trouble):
    """The disk has little room left, and those who run the shop send more pictures at once than it has room for, each as large as one may be
    and slowly; they go with a quarter still to send. The shop fills its disk itself, with the pieces it keeps of each until it is whole. Those
    that find no room are 500 `broken`, and the piece of each goes with its answer, or with its sender: a second after the last is gone, there
    is room again, and no piece is left."""
    disk, whole = True, True

    def __init__(self, desk, shop):
        super().__init__(desk, shop)
        self.stays, self.senders = desk.few(10, 3), desk.few(SENDERS, 8)
        self.room = int(self.senders * SENT * MOST / 2)
        self.lasts = self.stays + 3

    def happen(self):
        shop, found = self.shop, []
        disk, images = shop.disk, shop.disk.at / "images"
        disk.fill(self.room)
        until = time.monotonic() + self.stays
        crowd = [threading.Thread(target=sent, args=(shop, number, until, found, SENT)) for number in range(self.senders)]
        for one_ in crowd:
            one_.start()
        for one_ in crowd:
            one_.join()
        ended = time.monotonic()
        time.sleep(1)
        # A customer's picture is on its way at any moment, and is small: what stays of those that were sent to fill the disk is not.
        left = 0
        for piece in images.glob("*.part"):
            with contextlib.suppress(OSError):
                left += piece.stat().st_size
        if left > MOST:
            self.fell.append(f"{left / MB:,.1f} MB of pictures that were never whole were still in its folder a second after those who sent them were gone")
        disk.empty()
        time.sleep(0.5)
        shop.mark()
        self.seen = {"sent": len(found), "full": found.count("full"), "unanswered": found.count("unanswered") + found.count("closed")}
        if wrong := sorted({how for how in found if how not in ("full", "refused", "unanswered", "closed")}):
            self.fell.append(f"a picture that was sent while the disk filled was answered {', '.join(wrong)}")
        if not self.seen["full"]:
            self.fell.append(f"none of the {len(found)} pictures that were sent at once was answered 500 `broken`, and they are more than the disk had room for")
        return ended


class Group:
    """A group of the system that holds what is started in it to so much memory, with nothing to put aside (cgroup v2: `memory.max`, and
    `memory.swap.max` 0), which is what `MemoryMax=` and `MemorySwapMax=0` ask of systemd. The trial needs a group of its own to make it in: a
    container is started with one (`--linux`), and elsewhere the system is asked for one (`sudo`), as on a machine of GitHub. macOS has no such
    thing: there nothing holds the program, and the check goes through the load alone."""
    def __init__(self):
        self.megabytes, self.at = MEMORY, None

    @staticmethod
    def ours():
        """The group this process is in, and whether it may make others beside it that hold their memory."""
        found = re.search(r"^0::(.*)$", Path("/proc/self/cgroup").read_text(), re.M)
        own = GROUPS / found[1].lstrip("/") if found else None
        given = own and own != GROUPS and os.access(own.parent / "cgroup.procs", os.W_OK) and "memory" in (own.parent / "cgroup.subtree_control").read_text().split()
        return own, given

    def make(self):
        if MACOS:
            return
        own, given = self.ours()
        if not given:
            asked = subprocess.run(["sudo", "-n", "sh", "-c", GIVEN, "sh", str(os.getuid()), str(os.getpid())], capture_output=True, text=True)
            own, given = self.ours()
            if not given:
                sys.exit(f"  no group that holds a program to its memory: this process is in {own}, where it may make none, as `--linux` gives it one, and "
                         f"`sudo -n` did not either: {asked.stderr.strip()[-300:]}")
        self.at = own.parent / f"shop-{os.getpid()}"
        self.at.mkdir(exist_ok=True)
        (self.at / "memory.max").write_text(str(self.megabytes * MB))
        if (aside := self.at / "memory.swap.max").exists():
            aside.write_text("0")

    @property
    def into(self):
        return self.at / "cgroup.procs" if self.at else None

    def has(self, process):
        return self.at is None or str(process.pid) in (self.at / "cgroup.procs").read_text().split()

    def most(self):
        """The most bytes it held at once: its programs, and what the system kept in memory of the files they read and wrote."""
        with contextlib.suppress(OSError, ValueError):
            return int((self.at / "memory.peak").read_text())
        return None

    def ended(self):
        """How many of its programs the system ended, because the group had no memory left."""
        return int(re.search(r"^oom_kill (\d+)", (self.at / "memory.events").read_text(), re.M)[1])

    def end(self):
        if self.at:
            with contextlib.suppress(OSError):
                self.at.rmdir()


class Signed(Trouble):
    """The program may take 128 MB, with a thousand customers, and a hundred more sign in at one moment, each with the password of an account of
    their own. A password takes 19 MB while it is worked on: a shop that works on two at a time, as its page says, takes 38 MB for them and lets
    the others wait, and one that begins each as it comes asks for 2 GB, and is ended by the system."""
    memory, clients, whole = True, 1000, True

    def __init__(self, desk, shop):
        super().__init__(desk, shop)
        self.lasts = desk.few(10, 6)

    def sign(self, number, together, found):
        """One who signs in: connected first, so that the hundred requests come at one moment and not their handshakes."""
        line = http.client.HTTPSConnection("127.0.0.1", self.shop.port, context=self.shop.tls, timeout=WAITED)
        try:
            line.connect()
            together.wait(WAITED)
            # The first three accounts are of those who run the shop.
            line.request("POST", "/session", json.dumps({"email": f"customer{4 + number}@example.com", "password": check.PASSWORD}), {"content-type": "application/json"})
            answer = line.getresponse()
            answer.read()
            found.append("in" if answer.status == 200 else "refused" if answer.status == 503 else f"{answer.status} {answer.reason}")
        except (OSError, http.client.HTTPException, threading.BrokenBarrierError):
            found.append("unanswered")
        finally:
            line.close()

    def happen(self):
        found, together = [], threading.Barrier(SIGNERS)
        crowd = [threading.Thread(target=self.sign, args=(number, together, found)) for number in range(SIGNERS)]
        for one_ in crowd:
            one_.start()
        for one_ in crowd:
            one_.join()
        self.seen = {"signed": len(found), "let_in": found.count("in"), "kept_out": found.count("refused") + found.count("unanswered")}
        if wrong := sorted({how for how in found if how not in ("in", "refused", "unanswered")}):
            self.fell.append(f"one who signed in with the others was answered {', '.join(wrong)}")
        if not self.seen["let_in"]:
            self.fell.append(f"none of the {len(found)} who signed in at one moment was let in")
        return time.monotonic()


class Uploaded(Trouble):
    """The same limit with all the customers, and those who run the shop send 200 pictures at once, each as large as one may be and slowly, so
    that all of them are on their way for ten seconds: 400 MB. A shop that reads each into a file as it comes holds a piece of each, and one
    that holds a picture until it is whole asks for three times what it may take."""
    memory, whole = True, True

    def __init__(self, desk, shop):
        super().__init__(desk, shop)
        # In a check still more than the program may take, and little faster for a sender than in the run, a quarter of a megabyte a second:
        # the machine of a check also runs the customers and the database, and what came faster than a shop wrote it waited in its memory.
        self.stays, self.senders, self.products = desk.few(10, 8), desk.few(UPLOADS, 80), []
        self.lasts = self.stays + desk.few(5, 4)

    def ready(self):
        """A product for each picture: those the customers look at keep theirs, which each of them knows."""
        shop, client = self.shop, check.Client(self.shop)
        for number in range(self.senders):
            thing = {"sku": f"picture-{number}", "name": "A large picture", "description": "sent slowly", "category": "new", "price": 1990, "stock": 0}
            answer = client.send(check.asked("POST", "/products", thing, shop.model.cookie(1 + number % len(shop.admins), "admin", shop.admins[number % len(shop.admins)])), tally=False)
            if answer.status != 201:
                sys.exit(f"  {shop.name}: {answer.status} {answer.bytes[:200]!r} for a product to send a picture for")
            self.products.append(json.loads(answer.bytes)["id"])

    def happen(self):
        found, until = [], time.monotonic() + self.stays
        crowd = [threading.Thread(target=sent, args=(self.shop, number, until, found, 1.0, self.products[number])) for number in range(self.senders)]
        for one_ in crowd:
            one_.start()
        for one_ in crowd:
            one_.join()
        self.seen = {"uploads": len(found), "kept": found.count("kept"), "not_kept": len(found) - found.count("kept")}
        if wrong := sorted({how for how in found if how not in ("kept", "refused", "unanswered", "closed")}):
            self.fell.append(f"a picture that was sent with the others was answered {', '.join(wrong)}")
        if not self.seen["kept"]:
            self.fell.append(f"none of the {len(found)} pictures that were sent at once was kept")
        return time.monotonic()


def opened(process):
    """The names of the files a process has open, each as the system calls the file now."""
    if (files := Path(f"/proc/{process}/fd")).exists():
        names = []
        for file in files.iterdir():
            with contextlib.suppress(OSError):
                names.append(os.readlink(file))
        return names
    return [line[1:] for line in subprocess.run(["lsof", "-a", "-p", str(process), "-Fn"], capture_output=True, text=True).stdout.splitlines() if line.startswith("n")]


class Rotated(Trouble):
    """The log is taken away ten times, a second apart, as by what rotates logs: the file is given another name, and the program is told to open
    its log again by the name it has (`SIGHUP`). What it writes until it has done so goes to the file that was taken, which nobody reads before
    the program has ended. A request has its line in one of the files and in one only, a line is whole where it is, and a second after the last
    time the program has none of the files open that were taken."""
    whole, times, apart, brief = True, TAKEN, APART, (3, 0.5)

    def __init__(self, desk, shop):
        super().__init__(desk, shop)
        self.times, self.apart = desk.few((self.times, self.apart), self.brief)
        self.lasts = self.times * self.apart + 2

    def happen(self):
        shop, slowest, began = self.shop, 0.0, time.monotonic()
        for turn in range(1, self.times + 1):
            time.sleep(max(0, began + (turn - 1) * self.apart - time.monotonic()))
            taken = shop.log.with_name(f"log.{turn}")
            shop.log.rename(taken)
            shop.taken.append(taken)
            told = time.monotonic()
            shop.process.send_signal(signal.SIGHUP)
            # The next time is not before the log is there again: what rotates logs takes a file that is there.
            while not shop.log.exists():
                if time.monotonic() - told > OPENS or shop.lives:
                    self.seen = {"rotations": turn}
                    self.fell.append(f"its log was not there again {time.monotonic() - told:.1f} s after `SIGHUP`, when it was taken away for time {turn} of {self.times}")
                    return time.monotonic()
                time.sleep(0.0005)
            slowest = max(slowest, time.monotonic() - told)
        ended = time.monotonic()
        time.sleep(1)
        names = {os.path.realpath(taken) for taken in shop.taken}
        kept = sum(os.path.realpath(name) in names for name in opened(shop.process.pid))
        if kept:
            self.fell.append(f"it still had {kept} of the {len(shop.taken)} logs open that were taken away, a second after the last")
        self.seen = {"rotations": self.times, "opened": 1000 * slowest, "kept_open": kept}
        return ended


class RotatedOften(Rotated):
    """A hundred times, 100 ms apart: the program is told again while it may still be about the time before."""
    times, apart, brief = OFTEN, CLOSE, (10, 0.1)


class Stopped(Trouble):
    """The shop is two servers with a balancer before them, and each is stopped as a service is and started again, one after the other, as when
    a new version of it is brought out; five times over. A server that is told to stop (`SIGTERM`) says at once that it is not ready, goes on
    for half a second, in which the balancer learns of it and hands it no new connection, and then sends the customers it still has elsewhere
    and ends with 0. The next is not stopped before the balancer holds this one to be ready again. No request is lost by it: every probe and
    every request of the customers is served. The customers speak HTTP/2, where a server can say that it takes no more over a connection
    (`GOAWAY`) and nothing that was already sent is in doubt: over HTTP/1.1 a request may be on its way while the server closes the
    connection it thought idle, and nobody can tell whether it was done."""
    pair, whole, served, http2, turns, brief, every = True, True, True, True, TURNS, 1, EVERY

    def __init__(self, desk, shop):
        super().__init__(desk, shop)
        self.turns = desk.few(self.turns, self.brief)
        self.ends = 2 * self.turns
        self.lasts = self.ends * self.every + 2

    def happen(self):
        shop, began, ended, back = self.shop, time.monotonic(), 0.0, 0.0
        for stop in range(self.ends):
            time.sleep(max(0, began + stop * self.every - time.monotonic()))
            copy = shop.copies[stop % 2]
            # What it had counted until then is asked first: its log must have as many lines when it has ended.
            counted, lives = None, len(copy.lives)
            with contextlib.suppress(OSError, AssertionError, ValueError):
                counted = copy.counted()
            with copy.guard:
                copy.asked[copy.process.pid] = counted
                told = time.monotonic()
                copy.process.send_signal(signal.SIGTERM)
            while len(copy.lives) == lives:
                if time.monotonic() - told > ENDS:
                    self.seen = {"stops": stop}
                    self.fell.append(f"server {stop % 2 + 1} had not ended {ENDS:.0f} s after `SIGTERM`, when it was stopped for time {stop // 2 + 1} of {self.turns}")
                    return time.monotonic()
                time.sleep(0.002)
            # What watches it writes the life down and starts the next under the same lock.
            with copy.guard:
                life = copy.lives[lives]
            if life["code"] != 0:
                self.fell.append(f"server {stop % 2 + 1} ended with {life['code']} when it was stopped for time {stop // 2 + 1} of {self.turns}")
            if copy.gave_up:
                break
            copy.until("/ready", 200)
            shop.knows(copy)
            ended, back = max(ended, life["ended"] - told), max(back, time.monotonic() - life["ended"])
        told = shop.says()
        # What the balancer could not hand on: a server that takes no connection while the balancer still holds it to be ready. And the
        # connections a server ended as one that is broken off (`RST`), which is how a connection ends that is closed while something the
        # customer said was not read yet: that is counted, and it is the customers who say whether they lost something by it.
        count = lambda what: sum(int(told[number][what] or 0) for number in told)
        if refused := count("econ"):
            self.fell.append(f"the balancer could not hand on {refused:,} connections: a server took none while it still said it was ready")
        self.seen = {"stops": self.ends, "stopped": 1000 * ended, "started": 1000 * back, "handed": count("stot"), "not_handed": refused, "reset": count("eresp")}
        return time.monotonic()


class StoppedAmid(Stopped):
    """The same while somebody is in the middle of something (`lasting.py`): fifty customers wait at an order for it to be sent, each with the
    stream of its events open, and four administrators read the report of all sales one after another, each over three seconds. A server that
    is told to stop ends its streams, as a stream ends, and whoever waited asks again and is told how the order stands by the other server. A
    report it has begun it gives whole, which is why a stop takes seconds here, and why the stops are five seconds apart."""
    def __init__(self, desk, shop):
        self.every, self.waiting, self.readers = desk.few(SLOWLY, 2.5), None, None
        super().__init__(desk, shop)

    def ready(self):
        self.waiting = lasting.Waiting(self.shop, self.desk.few(WAIT, 5))
        # In a check a server is stopped but once, and twice as many read, so that one of them is with it then.
        self.readers = lasting.Readers(self.shop, self.desk.few(READERS, 2 * READERS), self.desk.few(READ, 1.0))

    def happen(self):
        ended = super().happen()
        # The report each reader is at is read to its end, after the last stop.
        readers, self.readers = self.readers, None
        seen, fell = readers.end()
        if not seen["amid"] and not seen["cut"]:
            fell.append("no report was on its way with a server when that was told to stop: the case tried nothing")
        self.seen |= seen
        self.fell += fell
        return ended

    def let_go(self):
        if self.readers:
            self.readers.end()
        if self.waiting:
            waiting, self.waiting = self.waiting, None
            seen, fell = waiting.end()
            if not seen["streams_ended"]:
                fell.append("no stream of events was open with a server when that stopped: the case tried nothing")
            self.seen |= seen
            self.fell += fell


# Name -> what it is, the trouble of the first input, what the second is, its trouble.
CASES = {
    "panic": ("One request in a thousand panics, for thirty seconds", Panics, "One order in ten panics once its rows are written, for thirty seconds", OrderPanics),
    "kill": ("The program is ended where it stands, once (`kill -9`)", Killed, "The program is ended where it stands five times, three seconds apart", KilledOften),
    "restart": ("PostgreSQL is told to stop, with whoever is connected, and started again at once", Restarted, "PostgreSQL falls, and is away for ten seconds", Away),
    "freeze": ("The program stands still for thirty seconds (`SIGSTOP`)", Frozen, "The table of the orders is locked for thirty seconds", Locked),
    "descriptors": (f"The program may have {FILES} files open, and a crowd of as many connections that say nothing holds them for ten seconds, with {FEW} customers", Crowded,
                    f"The program may have {FILES} files open, and every request comes over a connection of its own, at a tenth of the load, with {FEW} customers", Alone),
    "disk": (f"The pictures and the log are on a disk of {DISK} MB, which is full for ten seconds, to the last byte", Full,
             f"The same disk has {ROOM // MB} MB left, and {SENDERS} pictures of {MOST // MB} MB are sent at once, slowly, three quarters of each: the shop fills it itself", Sent),
    "memory": (f"The program may take {MEMORY} MB of memory, and {SIGNERS} sign in at one moment, with {Signed.clients:,} customers", Signed,
               f"The program may take {MEMORY} MB of memory, and {UPLOADS} pictures of {MOST // MB} MB are sent at once, slowly, with all the customers", Uploaded),
    "rotate": (f"The log is taken away {TAKEN} times, a second apart: the file is given another name, and the program is told to open its log again (`SIGHUP`)", Rotated,
               f"The log is taken away {OFTEN} times, 100 ms apart", RotatedOften),
    "stop": (f"Two servers with a balancer before them (HAProxy, `mode tcp`, asks `/ready` every {ASKS} ms) are stopped and started again, one after the other, {TURNS} times", Stopped,
             f"The same while {WAIT} customers wait at a stream of events and {READERS} administrators read the report of all sales, each over {READ:.0f} s; "
             f"the stops are {SLOWLY:.0f} s apart", StoppedAmid),
}


# ---- a case

def begun(shop, asking, seconds=90):
    """When the load began, by the clock of this program: k6 says so with its first visit."""
    file, until = shop.folder / "k6", time.monotonic() + seconds
    while time.monotonic() < until:
        if file.exists() and (found := re.search(r"^began (\d+)", file.read_text(errors="replace"), re.M)):
            return int(found[1]) / 1000 - (time.time() - time.monotonic())
        if asking.done():
            asking.result()
            break
        time.sleep(0.05)
    raise Fell("it was not asked: k6 did not begin its load")


def within(took, share=0.99):
    """Within how many seconds SHARE of them were answered; one that was not served never was. None of nothing."""
    return sorted(took)[max(0, math.ceil(share * len(took)) - 1)] if took else None


def counted(asked, began, ended, over, still=False, well=None, queued=False, whole=False):
    """The numbers of a run from its probes, each (when it was due, how long it took, how it ended, as `probe.HOW` counts it, whether it asked for
    `/health`, whether it opened a connection for itself): the trouble lasted from BEGAN to ENDED and the load until OVER. STILL says that the
    program could answer nothing meanwhile, QUEUED that it could take no new connection, WELL how long after the trouble a probe may still not be
    served, WHOLE that the trouble took nothing a probe needs. The times are those of the probes that ask the database: `/health` is answered whatever has become of that."""
    ours = [a for a in asked if not a[3]]
    dues, took = [a[0] for a in ours], [a[1] if a[2] == RIGHT else math.inf for a in ours]
    part = lambda start, end: took[bisect.bisect_left(dues, start):bisect.bisect_left(dues, end)]
    arrived = sorted(a[0] + a[1] for a in ours if a[2] == RIGHT)
    unserved = [a for a in asked if a[2] != RIGHT]
    first = min((at - ended for at in arrived if at >= ended), default=math.inf)
    again = max((a[0] - ended for a in unserved), default=0)
    # From one right answer to the next, from the last before the trouble on; where none came any more, to the end.
    marks = [at for at in arrived if at < began][-1:] + [at for at in arrived if at >= began] + [over]
    dark = max((b - a for a, b in zip(marks, marks[1:])), default=0)
    # One that was never sent has no time. Where the program stood still, those it could not answer are not held to its limit; where it could take
    # no new connection, those that opened one are not: they waited before its door, and it never saw them.
    late = [a for a in asked if a[2] != HELD and a[1] > LIMIT + GRACE and not ((still or queued and a[FRESH]) and a[0] <= ended and a[0] + a[1] >= began)]
    early = sum(a[0] + a[1] < began for a in unserved)
    normal, during = within(part(began - 5, began)), within(part(began, ended))
    back, at = math.inf, ended
    while normal is not None and at + 1 <= over:
        if (now := within(part(at, at + 1))) is not None and now <= 2 * normal:
            back = at - ended
            break
        at += 0.1
    fell = []
    if wrong := sum(a[2] == WRONG for a in asked):
        fell.append(f"{wrong:,} probes were answered with what they did not ask for")
    if broken := sum(a[2] == BROKEN for a in asked):
        fell.append(f"{broken:,} probes were answered 500")
    if early:
        fell.append(f"{early:,} probes were not served before the trouble began")
    if whole and len(unserved) > early:
        fell.append(f"{len(unserved) - early:,} probes were not served once the trouble began, and it takes nothing a probe needs")
    if late:
        slowest = max(late, key=lambda a: a[1])
        fell.append(f"{len(late):,} probes were not over within {LIMIT + GRACE:.0f} s, the slowest after {slowest[1]:.1f} s, due {slowest[0] - ended:+.2f} s from the end of the trouble")
    if first == math.inf:
        fell.append("no probe that asks the database was served after the trouble")
    elif well is not None and again > well:
        fell.append(f"probes were still not served {again:.1f} s after the trouble")
    ms = lambda seconds: None if seconds is None else 1000 * seconds
    return {"asked": len(asked), "unserved": len(unserved), "refused": sum(a[2] == REFUSED for a in asked), "ended": sum(a[2] in (BROKEN, CLOSED, WRONG) for a in asked),
            "silent": sum(a[2] in (SILENT, HELD) for a in asked), "health": sum(a[3] for a in unserved), "early": early, "first": ms(first), "again": ms(max(0, again)),
            "dark": ms(dark), "normal": ms(normal), "during": ms(during), "back": ms(back), "fell": fell}


# What follows of an end by the system while the pictures came, and of nothing else: the probes that came until the program was there again, the
# pictures that were on their way, the end itself, and that it was none of the case.
ENDED = re.compile(r"^[\d,]+ probes were not served once the trouble began|^none of the \d+ pictures that were sent at once was kept$|^the system ended it (?:once|\d+ times): "
                   r"|^it ended (\d+) times \(with -9(?:, -9)*\), and the case ended it 0 times$")


# What a check says of that, on a line that is shown also where all was as it must be.
LET = "which a check holds against no shop"


def held_in_check(found, kind):
    """What of a case is held against a shop in a check, where many run side by side on whatever machine there is."""
    # How long an answer takes is not held to anything there.
    why = [w for w in found["fell"] if "not over within" not in w and "still not served" not in w]
    if kind is Uploaded and found.get("killed"):
        # Neither is it that the system ended the shop while the pictures came (choice 4537). The group is at its limit for as long as they come,
        # full of what the system keeps of the pictures that were written, and a machine that stands still for a moment ends a shop that holds
        # a piece of each and no more. It is told and counted, and a run holds it against the shop.
        why = [w for w in why if not ((said := ENDED.search(w)) and (said[1] is None or int(said[1]) == found["killed"]))]
    return why


def idle(shop):
    """Waits until the shop has nothing on its way in the database, and tells what it still has after five seconds. A request whose customer gave up
    may still end its transaction."""
    left = "1"
    for _ in range(50):
        left = shop.database.ask("postgres", f"select count(*) from pg_stat_activity where datname = '{shop.db}' and state <> 'idle'")
        if left == "0":
            break
        time.sleep(0.1)
    if left != "0":
        raise Fell(f"it has {left} commands or transactions left open")
    if (many := shop.database.connected(shop.db)) > (most := shop.servers * check.CONNECTIONS):
        raise Fell(f"it has {many} connections to its database, and may have {most}")


def paid_up(shop):
    """An order whose payment nobody knew the end of is taken up again after a minute. The minute passes in the database, each is asked for once more,
    and then none waits any more: how many there were."""
    ask = lambda text: shop.database.ask(shop.db, text)
    waiting = [tuple(map(int, line.split("|"))) for line in ask("select id || '|' || customer_id from orders where status = 'paying' order by id").split()]
    ask("update orders set asked = asked - interval '2 minutes' where status = 'paying'")
    client = check.Client(shop)
    for order, customer in waiting:
        answer = client.send(check.asked("POST", f"/orders/{order}/payment", {"card": "good-after"}, shop.model.cookie(customer, "customer")), tally=False)
        # 409 where it was paid between the look and the request.
        if answer.status not in (200, 409):
            raise Fell(f"it answers {answer.status} {answer.bytes[:200]!r} to the payment of order {order}, which nobody knew the end of, a minute later")
    if (left := ask("select count(*) from orders where status = 'paying'")) != "0":
        raise Fell(f"it has {left} orders whose payment nobody knows the end of, after each was asked for again")
    return len(waiting)


def one(desk, name, kind):
    """What a shop does in a case: the numbers of the tables, and in `fell` what it did not stand, nothing where it stood."""
    database = desk.database
    if database.process is not None and database.process.poll() is None:
        database.end()
    # What it said of the case before is not of this one.
    database.log.write_text("")
    database.start(**SETTINGS)
    payments = check.Payments()
    # As one that is asked over a network: some payments are on their way whenever the trouble comes.
    payments.wait = desk.few(PAYMENT, 1.0)
    shop = (Pair if kind.pair else Kept)(desk, name, payments)
    # Where PostgreSQL falls, it goes again through what it did since its last checkpoint: the load of this case, and not the making of its database.
    database.ask("postgres", "checkpoint")
    trouble = kind(desk, shop)
    shop.trial, shop.files = trouble.panics is not None, trouble.files
    found, probes, seen, disk = {"fell": []}, None, None, Disk(desk, shop) if trouble.disk else None
    group = Group() if trouble.memory else None

    def held(step):
        """A step of the look at the shop: what it does not stand is written down, and the look goes on."""
        try:
            return step()
        except (Fell, AssertionError) as e:
            found["fell"].append(str(e).strip())
        except SystemExit as e:
            found["fell"].append(str(e.code).strip())
        except OSError as e:
            found["fell"].append(f"it does not answer any more: {e}")
        return None

    try:
        if disk:
            disk.make()
            shop.on(disk)
        if group:
            group.make()
            # Go's collector is told of the limit, less a tenth for what it does not count, as its guide says of a program in a container.
            shop.into, shop.told = group.into, int(TOLD * MEMORY * MB)
        shop.start()
        shop.until("/ready", 200)
        if group and not group.has(shop.process):
            sys.exit(f"  {name}: the program is not in the group {group.at}: nothing holds it to its memory")
        trouble.ready()
        probes = Probes(desk, shop, not trouble.alone, trouble.served)
        lead = desk.warm + desk.before
        # In a check a customer waits two seconds for an answer and not ten, so that some give up while the program stands still for four.
        more = {"patience": desk.patience, **({"timeout": "2s"} if desk.small else {})}
        if trouble.panics:
            more |= {"panics": trouble.panics, "window": [1000 * lead, 1000 * (lead + trouble.lasts)]}
        if trouble.files or disk:
            # A picture is 500 `broken` where its file cannot be opened or has no room: not served, as the shop says, and not wrong.
            more |= {"broken": True}
        if trouble.alone:
            more |= {"options": {"noConnectionReuse": True}}
        if trouble.served:
            # Where none may be lost, k6 tells the first that were; and who asks a server that is told to stop whether it is ready is told no.
            more |= {"told": 3, "stops": True}
        with concurrent.futures.ThreadPoolExecutor(1) as pool:
            asking = pool.submit(desk.mix, shop, desk.slowest * SHARE * trouble.share, lead + trouble.lasts + desk.after, desk.few(trouble.clients or load.CUSTOMERS, 20), http2=trouble.http2, **more)
            try:
                start = begun(shop, asking)
                time.sleep(max(0, start + lead - time.monotonic()))
                began = time.monotonic()
                ended = trouble.happen()
            except BaseException:
                # Not waited for.
                subprocess.run(["pkill", "-P", str(os.getpid()), "-x", "k6"], check=False)
                raise
            seen = held(asking.result)
        # When the last visit was due. The probes go on until k6 has ended, with nobody beside them, and those are not counted.
        over = start + lead + trouble.lasts + desk.after
        told = probes.end()
        probes = None
        held(trouble.let_go)
        if over - ended < desk.after - 2:
            sys.exit(f"  {name}: the trouble took {ended - began:.1f} s and was given {trouble.lasts}: the load ended {over - ended:.1f} s after it, and not {desk.after}")
        if disk and disk.room() < MB:
            sys.exit(f"  {name}: the disk of {disk.megabytes} MB had {disk.room():,} bytes left when the load ended: its log alone fills it, and the case is not what filled it")
        numbers = counted([probe for probe in told["asked"] if probe[0] <= over], began, ended, over, trouble.still, desk.after - min(WELL, desk.after / 2), trouble.queued,
                          trouble.whole)
        found["fell"] += numbers.pop("fell") + trouble.fell
        found |= numbers | trouble.seen
        if told["said"]:
            found["fell"].append("; ".join(told["said"]))
        found |= {"lag": 1000 * told["lag"], "starts": len(shop.lives), "lines": shop.lost() if shop.lives else None}
        if trouble.served and found["lines"]:
            found["fell"].append(f"its logs have {found['lines']:,} lines fewer than its servers had counted requests when they were told to stop")
        if group:
            # Of its last life, where it had more than one.
            found["held"] = shop.holds("VmHWM") / MB
            if group.at:
                found |= {"limit": group.megabytes, "most": (group.most() or 0) / MB, "killed": group.ended()}
                if found["killed"]:
                    found["fell"].append(f"the system ended it {'once' if found['killed'] == 1 else str(found['killed']) + ' times'}: it asked for more than the {group.megabytes} MB it may take")
        if shop.gave_up:
            found["fell"].append(f"it ended {STARTS} times within {WITHIN:.0f} s, the last time with {shop.lives[-1]['code']}, and was not started again")
        elif len(shop.lives) != trouble.ends:
            codes = ", ".join(str(life["code"]) for life in shop.lives)
            found["fell"].append(f"it ended {len(shop.lives)} times (with {codes}), and the case ended it {trouble.ends} times")
        if seen:
            found |= {"requests": seen["answered"] + seen["unserved"], "lost": seen["unserved"], "left_out": seen["dropped"],
                      "pressed": seen["again"], **{key: seen[key] for key in ("placed", "paid", "panicked", "unclear", "gave_up", "broken")}}
            if trouble.panics and not seen["panicked"]:
                found["fell"].append("no request was asked to panic")
            # A visit that k6 cut off when it ended is none the shop lost.
            if trouble.served and (lost := seen["unserved"] - seen["cut"]) > 0:
                first = re.findall(r"^not served: (.*)$", (shop.folder / "k6").read_text(errors="replace"), re.M)
                found["fell"].append(f"{lost:,} requests of the customers were not served, and none may be lost where a server is stopped as a service is"
                                     + (f"; the first: {'; '.join(first)}" if first else ""))
        if not shop.gave_up:
            held(lambda: idle(shop))
            found["paying"] = held(lambda: paid_up(shop))
            if seen:
                # An order may be there that its customer was not told of: where they gave up on it, or k6 ended in the middle of their visit.
                told_of = {"placed": seen["placed"], "unserved": seen["gave_up"] + seen["cut"]}
                held(lambda: load.settled(shop, [told_of], more=seen["unserved"], quiet=False))
            said = [line for line in shop.database.said().splitlines() if not (trouble.complaints and re.search(trouble.complaints, line))]
            if said:
                found["fell"].append("PostgreSQL had something to say:\n" + "\n".join(said[:10]))
            held(lambda: shop.end(seen["panicked"] if seen else 0))
            if disk:
                found |= {"lines": shop.missing - shop.aside, "aside": shop.aside} if shop.missing is not None else {}
                if left := sorted(piece.name for piece in (disk.at / "images").glob("*.part")):
                    found["fell"].append(f"{len(left)} pictures that were never whole are still in its folder: {', '.join(left[:3])}")
            if shop.taken and shop.missing is not None:
                found |= {"lines": max(0, shop.missing), "twice": max(0, -shop.missing), "torn": shop.torn}
    except (Fell, AssertionError) as e:
        found["fell"].append(str(e).strip())
    finally:
        if probes:
            probes.process.kill()
            probes.process.wait()
        # Where the case did not come to its end.
        with contextlib.suppress(Exception, SystemExit):
            trouble.let_go()
        shop.away()
        payments.server.shutdown()
        payments.server.server_close()
        shutil.rmtree(shop.folder / "images", ignore_errors=True)
        if disk and disk.at.exists():
            disk.end()
        if group:
            group.end()
    return found


def cases(closing):
    """(name, what it is, its trouble): the first inputs, or the second, which nothing is mended against (choice 4057)."""
    return [(name, case[2 if closing else 0], case[3 if closing else 1]) for name, case in CASES.items()]


# ---- the tables

# What it is, its key, how it is written, and whether it is told where it is nothing for all.
SHOWN = [("Probes", "asked", "{:,.0f}", True), ("Not served", "unserved", "{:,.0f}", True), ("... refused, 503", "refused", "{:,.0f}", False),
         ("... the connection closed or refused, or 500", "ended", "{:,.0f}", False), ("... no answer in eight seconds, or nobody left to ask", "silent", "{:,.0f}", False),
         ("... of them for `/health`", "health", "{:,.0f}", False),
         ("The first right answer after the trouble, ms", "first", "{:,.1f}", True), ("The longest time with no right answer, ms", "dark", "{:,.0f}", True),
         ("The last probe not served came so long after it, ms", "again", "{:,.0f}", False),
         ("99 in 100 probes within, before the trouble, ms", "normal", "{:,.2f}", True), ("... while it lasted, ms", "during", "{:,.2f}", False),
         ("... twice that or less again, so long after it, ms", "back", "{:,.0f}", True),
         ("The crowd, connections that say nothing", "crowd", "{:,.0f}", False), ("Started again", "starts", "{:,.0f}", False),
         ("The log was taken away", "rotations", "{:,.0f}", False), ("It was there again so long after `SIGHUP`, at most, ms", "opened", "{:,.1f}", False),
         ("Logs that were taken away and that it still had open a second after the last", "kept_open", "{:,.0f}", False),
         ("A server had ended so long after it was told to stop, at most, ms", "stopped", "{:,.0f}", False),
         ("The balancer held it to be ready again so long after that, at most, ms", "started", "{:,.0f}", False),
         ("Connections the balancer handed to a server", "handed", "{:,.0f}", False), ("... that it could not hand on", "not_handed", "{:,.0f}", False),
         ("... that a server ended as one that is broken off", "reset", "{:,.0f}", False),
         ("Reports read slowly", "reports", "{:,.0f}", False), ("... on their way with a server when it was told to stop", "amid", "{:,.0f}", False),
         ("... not given whole", "cut", "{:,.0f}", False),
         ("Customers who wait at a stream of events", "streams", "{:,.0f}", False), ("Streams that a server ended when it stopped", "streams_ended", "{:,.0f}", False),
         ("... broken off, and not ended", "broken_off", "{:,.0f}", False), ("A customer asked for a stream again and got none", "not_again", "{:,.0f}", False),
         ("Lines of its log that were lost, at least", "lines", "{:,.0f}", False), ("Lines of its log that are there twice", "twice", "{:,.0f}", False),
         ("Lines of its log that are no whole line", "torn", "{:,.0f}", False),
         ("Lines of its log that it wrote to the standard error, for want of room", "aside", "{:,.0f}", False),
         ("Pictures sent at once, to fill the disk", "sent", "{:,.0f}", False), ("... answered 500, no room for them", "full", "{:,.0f}", False),
         ("... not answered when their sender went, or closed", "unanswered", "{:,.0f}", False),
         ("The memory it may take, MB", "limit", "{:,.0f}", False), ("The most its group held of that: the program, and its files in the memory of the system, MB", "most", "{:,.1f}", False),
         ("The most the program held itself, MB", "held", "{:,.1f}", False), ("The system ended it, no memory left", "killed", "{:,.0f}", False),
         ("Signed in at one moment", "signed", "{:,.0f}", False), ("... let in", "let_in", "{:,.0f}", False), ("... refused with 503, or not answered", "kept_out", "{:,.0f}", False),
         ("Pictures sent at once, whole", "uploads", "{:,.0f}", False), ("... kept", "kept", "{:,.0f}", False), ("... refused with 503, not answered, or closed", "not_kept", "{:,.0f}", False),
         ("Requests of the customers", "requests", "{:,.0f}", True), ("... not served", "lost", "{:,.0f}", False), ("... asked to panic, and answered 500", "panicked", "{:,.0f}", False),
         ("... of those not served, a picture whose file could not be opened or had no room, 500", "broken", "{:,.0f}", False),
         ("Visits left out, nobody free for them", "left_out", "{:,.0f}", False), ("A customer pressed again", "pressed", "{:,.0f}", False),
         ("Orders", "placed", "{:,.0f}", True), ("Orders a customer gave up on", "gave_up", "{:,.0f}", False),
         ("Payments nobody knew the end of, paid a minute later", "paying", "{:,.0f}", False)]


def report(result):
    builds = list(result["builds"])
    print(f"\nOn {result['machine']['system']}, {result['machine']['architecture']}, PostgreSQL {result['postgres']}"
          f"{', HAProxy ' + result['balancer'] if result.get('balancer') else ''}, medians of {len(result['rounds'])}. "
          f"A server that did not stand one round did not stand."
          + (f" The customers ask for {SHARE * result['slowest']:,.0f} requests a second." if result.get("slowest") else ""))
    for name, what in result["cases"]:
        runs = {b: [r[name][b] for r in result["rounds"]] for b in builds}
        print(f"\n### {name}\n\n{what}.\n")
        print("| | " + " | ".join(builds) + " |\n|---|" + "---:|" * len(builds))
        fell = {b: sum(bool(r["fell"]) for r in runs[b]) for b in builds}
        print("| It stood | " + " | ".join(f"**no**, {fell[b]} of {len(runs[b])}" if fell[b] else "yes" for b in builds) + " |")
        for what, key, written, always in SHOWN:
            seen = {b: [v for r in runs[b] if (v := r.get(key)) is not None] for b in builds}
            if any(some for some in seen.values()) and (always or any(any(some) for some in seen.values())):
                print(f"| {what} | " + " | ".join(written.format(statistics.median(some)).replace("inf", "never") if some else "—" for some in seen.values()) + " |")
        for b in builds:
            for why in sorted({w for r in runs[b] for w in r["fell"]}):
                print(f"\n{b}: {why}.")
    if (late := max((r[name][b].get("lag", 0) for r in result["rounds"] for name, _ in result["cases"] for b in builds), default=0)) > 50:
        print(f"\nWhat probes was behind its own time by up to {late:,.0f} ms.")


# ---- the whole

def self_test():
    # The trouble from 10 to 12, the load to 20: a probe every 100 ms, none served from 10 to 12.5, one served late at 13, 2 ms as ever but 5 ms from 12.5 to 14.
    def probe(number):
        due = number / 10
        if 10 <= due < 12.5:
            return [due, 0.01, REFUSED if number % 2 else CLOSED, False]
        return [due, 1.2 if number == 130 else 0.005 if due < 14 and due >= 12.5 else 0.002, RIGHT, False]
    asked = [probe(number) for number in range(200)]
    found = counted(asked, 10, 12, 20, well=13)
    assert (found["asked"], found["unserved"], found["refused"], found["ended"], found["silent"], found["early"], found["fell"]) == (200, 25, 12, 13, 0, 0, []), found
    assert round(found["first"]) == 505 and round(found["again"]) == 400 and round(found["dark"]) == 2603 and round(found["normal"]) == 2, found
    assert found["during"] == math.inf and round(found["back"]) == 2000, found
    assert "still not served 0.4 s" in counted(asked, 10, 12, 20, well=0.3)["fell"][0]
    assert "1 probes were not over within 6 s, the slowest after 8.0 s" in counted([*asked[:150], [15.0, 8.0, SILENT, False], *asked[151:]], 10, 12, 20)["fell"][0]
    # A program that stood still is not held to its limit for what it could not answer, and one that was never sent has no time.
    assert counted([*asked[:110], [11.0, 8.0, SILENT, False], [11.1, 0.0, HELD, False], *asked[112:]], 10, 12, 20, still=True)["fell"] == []
    assert counted([*asked[:150], [15.0, 0.0, HELD, False], *asked[151:]], 10, 12, 20)["silent"] == 1
    # Where the program could take no new connection, a probe that opened one waited before its door and is not held to the limit; one that asked
    # over a connection it had is, and so is one that opened its own once the trouble was over.
    waited = lambda due, fresh: [*asked[:int(due * 10)], [due, 8.0, SILENT, False, fresh], *asked[int(due * 10) + 1:]]
    assert counted(waited(11.0, True), 10, 12, 20, queued=True)["fell"] == []
    for those, queued in ((waited(11.0, True), False), (waited(11.0, False), True), (waited(15.0, True), True)):
        assert "1 probes were not over within 6 s" in counted(those, 10, 12, 20, queued=queued)["fell"][0], (those[110], queued)
    assert "1 probes were answered 500" in counted([*asked[:50], [5.0, 0.01, BROKEN, False], *asked[51:]], 10, 12, 20)["fell"][0]
    assert "were not served before the trouble began" in counted([*asked[:50], [5.0, 0.01, REFUSED, False], *asked[51:]], 10, 12, 20)["fell"][0]
    # Where the trouble takes nothing a probe needs, each that was not served is held against the shop, and those before it are told once.
    assert counted(asked, 10, 12, 20, whole=True)["fell"] == ["25 probes were not served once the trouble began, and it takes nothing a probe needs"]
    assert counted([a if a[2] == RIGHT else [a[0], 0.002, RIGHT, False] for a in asked], 10, 12, 20, whole=True)["fell"] == []
    # A check holds neither the time of an answer against a shop nor, where the pictures are sent, that the system ended it, with what follows
    # of that alone. All else it holds, and the end by the system in any other case.
    slow = ["3 probes were not over within 6 s, the slowest after 8.0 s, due +1.00 s from the end of the trouble", "probes were still not served 0.4 s after the trouble"]
    ended = ["12 probes were not served once the trouble began, and it takes nothing a probe needs", "none of the 80 pictures that were sent at once was kept",
             "the system ended it once: it asked for more than the 128 MB it may take", "it ended 1 times (with -9), and the case ended it 0 times"]
    assert held_in_check({"fell": slow + ended, "killed": 1}, Uploaded) == [] and held_in_check({"fell": slow + ended, "killed": 1}, Signed) == ended
    assert held_in_check({"fell": ended[:2], "killed": 0}, Uploaded) == ended[:2] and held_in_check({"fell": ended[:2]}, Uploaded) == ended[:2]
    for other in ("1 probes were answered 500", "a picture that was sent with the others was answered 500 Internal Server Error", "it ended 2 times (with -9, -9), and the case ended it 0 times",
                  "it ended 1 times (with -11), and the case ended it 0 times", "it ended 5 times within 10 s, the last time with -9, and was not started again",
                  "no probe that asks the database was served after the trouble", "PostgreSQL had something to say:\nFATAL"):
        assert held_in_check({"fell": [*ended, other], "killed": 1}, Uploaded) == [other], other
    twice = ["the system ended it 2 times: it asked for more than the 128 MB it may take", "it ended 2 times (with -9, -9), and the case ended it 0 times"]
    assert held_in_check({"fell": twice, "killed": 2}, Uploaded) == []
    assert len(counted([*asked[:50], [5.0, 0.01, REFUSED, False], *[a if a[2] == RIGHT else [a[0], 0.002, RIGHT, False] for a in asked[51:]]], 10, 12, 20, whole=True)["fell"]) == 1
    # No right answer after the trouble from the database, though `/health` is answered all the time: that is no shop that is back.
    gone = [a if a[0] < 10 else [a[0], 0.01, CLOSED, False] for a in asked]
    never = counted(sorted([*gone, *([number + 0.05, 0.001, RIGHT, True] for number in range(20))]), 10, 12, 20, well=3)
    assert never["first"] == never["back"] == math.inf and round(never["dark"]) == 10098 and never["fell"] == ["no probe that asks the database was served after the trouble"], never
    assert (never["asked"], never["unserved"], never["health"]) == (220, 100, 0), never
    # And one of `/health` that is not served counts, with no time of its own.
    with_health = counted(sorted([*asked, [11.05, 8.0, SILENT, True], [15.05, 0.001, RIGHT, True]]), 10, 12, 20, still=True)
    assert (with_health["unserved"], with_health["health"], with_health["silent"], round(with_health["first"]), with_health["fell"]) == (26, 1, 1, 505, []), with_health
    assert within([]) is None and within([3.0]) == 3.0 and within(list(range(1, 101))) == 99 and within([1.0] * 99 + [math.inf] * 2) == math.inf
    for closing in (False, True):
        names = [case[0] for case in cases(closing)]
        assert len(names) == len(set(names)) == len(CASES) and all(issubclass(case[2], Trouble) for case in cases(closing))
    one_ = {**found, "lag": 1.0, "starts": 1, "lines": 7, "requests": 9000, "lost": 12, "left_out": 0, "placed": 40, "paid": 30, "pressed": 3, "panicked": 0, "unclear": 1, "paying": 2,
            "broken": 0}
    result = {"builds": ["SG", "Go"], "cases": [("kill", CASES["kill"][0])], "postgres": "18.1", "balancer": "3.0.11", "slowest": 5000, "machine": {"system": "Linux", "architecture": "arm64"},
              "rounds": [{"kill": {"SG": one_, "Go": {**one_, "unserved": 0, "lines": 0, "back": math.inf, "fell": ["it fell"]}}}]}
    with contextlib.redirect_stdout(io.StringIO()) as written:
        report(result)
    for line in ("### kill\n\nThe program is ended where it stands, once (`kill -9`).\n", "| It stood | yes | **no**, 1 of 1 |", "| Not served | 25 | 0 |",
                 "| Lines of its log that were lost, at least | 7 | 0 |", "| ... twice that or less again, so long after it, ms | 2,000 | never |", "Go: it fell.",
                 "The customers ask for 2,000 requests a second.", "On Linux, arm64, PostgreSQL 18.1, HAProxy 3.0.11, medians of 1.", "| A customer pressed again | 3 | 3 |", "| The last probe not served came so long after it, ms | 400 | 400 |"):
        assert line in written.getvalue(), written.getvalue()
    assert "asked to panic" not in written.getvalue() and "a picture whose file" not in written.getvalue() and "for want of room" not in written.getvalue()
    # A disk that was full: the lines that are nowhere and those on the standard error are two numbers, and so are the pictures by how they ended.
    full = {**one_, "starts": 0, "lines": 754, "aside": 0, "sent": 32, "full": 20, "unanswered": 12, "broken": 3}
    result["cases"], result["rounds"] = [("disk", CASES["disk"][2])], [{"disk": {"SG": {**full, "lines": 0, "aside": 759}, "Go": full}}]
    with contextlib.redirect_stdout(io.StringIO()) as written:
        report(result)
    for line in ("| Lines of its log that were lost, at least | 0 | 754 |", "| Lines of its log that it wrote to the standard error, for want of room | 759 | 0 |",
                 "| Pictures sent at once, to fill the disk | 32 | 32 |", "| ... answered 500, no room for them | 20 | 20 |", "| ... not answered when their sender went, or closed | 12 | 12 |",
                 "| ... of those not served, a picture whose file could not be opened or had no room, 500 | 3 | 3 |", "24 MB left, and 32 pictures of 2 MB"):
        assert line in written.getvalue(), written.getvalue()
    assert ROOM < SENDERS * SENT * MOST and DISK * MB > 4 * ROOM and all(case[1].disk == case[3].disk for case in CASES.values())
    # A program that is held to its memory: what it may take, what its group and the program held, and those who signed in, by how they ended.
    tight = {**one_, "starts": 0, "lines": None, "limit": 128, "most": 104.9, "held": 91.2, "killed": 0, "signed": 100, "let_in": 100, "kept_out": 0}
    result["cases"], result["rounds"] = [("memory", CASES["memory"][0])], [{"memory": {"SG": tight, "Go": {**tight, "killed": 1, "let_in": 0, "kept_out": 100, "fell": ["it fell"]}}}]
    with contextlib.redirect_stdout(io.StringIO()) as written:
        report(result)
    for line in ("| The memory it may take, MB | 128 | 128 |", "| The most its group held of that: the program, and its files in the memory of the system, MB | 104.9 | 104.9 |",
                 "| The most the program held itself, MB | 91.2 | 91.2 |", "| The system ended it, no memory left | 0 | 1 |", "| Signed in at one moment | 100 | 100 |",
                 "| ... let in | 100 | 0 |", "| ... refused with 503, or not answered | 0 | 100 |", "128 MB of memory, and 100 sign in at one moment, with 1,000 customers"):
        assert line in written.getvalue(), written.getvalue()
    assert "Pictures sent at once" not in written.getvalue() and "Lines of its log" not in written.getvalue()
    # Who begins every password as it comes, or holds every picture until it is whole, asks for more than there is, in a check too.
    assert all(case[1].memory == case[3].memory for case in CASES.values()) and SIGNERS * 19 > 2 * MEMORY and 80 * MOST > MEMORY * MB and UPLOADS * MOST > 2 * MEMORY * MB
    assert all(case[1].files == case[3].files and (case[1].files is None or case[1].clients < case[1].files) for case in CASES.values())
    # A log that was taken away: how often, how long the program took, and the lines that are nowhere, in two files, or no whole line.
    moved = {**one_, "starts": 0, "lines": 0, "twice": 0, "torn": 0, "rotations": 100, "opened": 1.4, "kept_open": 0}
    result["cases"], result["rounds"] = [("rotate", CASES["rotate"][2])], [{"rotate": {"SG": moved, "Go": {**moved, "lines": 12, "twice": 3, "torn": 1, "kept_open": 100, "fell": ["it fell"]}}}]
    with contextlib.redirect_stdout(io.StringIO()) as written:
        report(result)
    for line in ("The log is taken away 100 times, 100 ms apart.", "| The log was taken away | 100 | 100 |", "| It was there again so long after `SIGHUP`, at most, ms | 1.4 | 1.4 |",
                 "| Logs that were taken away and that it still had open a second after the last | 0 | 100 |", "| Lines of its log that were lost, at least | 0 | 12 |",
                 "| Lines of its log that are there twice | 0 | 3 |", "| Lines of its log that are no whole line | 0 | 1 |"):
        assert line in written.getvalue(), written.getvalue()
    # Servers that are stopped one after the other: how long one took to end and to be there again, what the balancer handed on, and, where
    # somebody was in the middle of something, the reports and the streams of events.
    turned = {**one_, "starts": 10, "lines": 0, "stops": 10, "stopped": 3571.2, "started": 231.4, "handed": 7400, "not_handed": 0, "reset": 0, "reports": 80, "amid": 21, "cut": 0,
              "streams": 50, "streams_ended": 240, "broken_off": 0, "not_again": 0}
    result["cases"] = [("stop", CASES["stop"][2])]
    result["rounds"] = [{"stop": {"SG": turned, "Go": {**turned, "not_handed": 3, "reset": 2, "cut": 1, "broken_off": 4, "not_again": 2, "fell": ["it fell"]}}}]
    with contextlib.redirect_stdout(io.StringIO()) as written:
        report(result)
    for line in ("The same while 50 customers wait at a stream of events and 4 administrators read the report of all sales, each over 3 s; the stops are 5 s apart.",
                 "| Started again | 10 | 10 |", "| A server had ended so long after it was told to stop, at most, ms | 3,571 | 3,571 |",
                 "| The balancer held it to be ready again so long after that, at most, ms | 231 | 231 |", "| Connections the balancer handed to a server | 7,400 | 7,400 |",
                 "| ... that it could not hand on | 0 | 3 |", "| ... that a server ended as one that is broken off | 0 | 2 |", "| Reports read slowly | 80 | 80 |",
                 "| ... on their way with a server when it was told to stop | 21 | 21 |", "| ... not given whole | 0 | 1 |", "| Customers who wait at a stream of events | 50 | 50 |",
                 "| Streams that a server ended when it stopped | 240 | 240 |", "| ... broken off, and not ended | 0 | 4 |", "| A customer asked for a stream again and got none | 0 | 2 |"):
        assert line in written.getvalue(), written.getvalue()
    # A server ends what it has begun before the next is stopped, and none is stopped so often that what runs it would give up.
    assert SLOWLY > READ + check.DRAIN / 1000 + 1 and 2 * EVERY * STARTS > WITHIN and all(case[1].pair == case[3].pair == case[1].served for case in CASES.values())
    # The numbers and the frames of HTTP/2 a reader of a report writes (RFC 7541, C.1; RFC 9113, 4.1).
    assert lasting.number(10, 5) == b"\x0a" and lasting.number(1337, 5) == bytes([31, 154, 10]) and lasting.number(127, 7) == b"\x7f\x00"
    assert lasting.named(4, "/a") == b"\x04\x02/a" and lasting.named(32, "b") == b"\x0f\x11\x01b"
    assert lasting.frame(lasting.UPDATE, 0, 1, (16384).to_bytes(4, "big")) == bytes([0, 0, 4, 8, 0, 0, 0, 0, 1, 0, 0, 64, 0])
    assert torn(b"") == 0 and torn(b'{"a":1}\n{"b":2}\n') == 0 and torn(b'{"a":1}\n{"b"') == 1 and torn(b'{"a":1}\n:2}\n') == 1 and torn(b'{"a":1}\n\n') == 1
    print("the probes are counted as they must be, and the tables hold")


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("names", nargs="*", metavar="CASE", help="only the cases whose names begin so")
    parser.add_argument("--linux", action="store_true", help="on Linux, in the image `sg-server`")
    parser.add_argument("--closing", action="store_true", help="the second input in place of the first")
    parser.add_argument("--check", action="store_true", help="every case of both inputs, briefly")
    parser.add_argument("--self-test", action="store_true", help="only the arithmetic")
    parser.add_argument("--list", action="store_true", help="the cases, nothing started")
    parser.add_argument("--only", default="sg,go,rust", help="only these servers, with commas between them")
    parser.add_argument("--rounds", type=int, default=3)
    parser.add_argument("--slowest", type=float, help="the requests a second the load is two fifths of")
    parser.add_argument("--seed", type=int, default=None, help="the seed the order of the servers is drawn from")
    parser.add_argument("--cores", type=lambda said: tuple(map(int, said.split(","))), metavar="S,P,K", help="so many cores for the server, PostgreSQL and what asks, as 2,3,3")
    parser.add_argument("--tables", nargs="+", metavar="FILE", help="the tables of runs kept, nothing tried")
    parser.add_argument("--part", choices=("first", "second"), help=argparse.SUPPRESS)
    a = parser.parse_args()
    if a.self_test:
        return self_test()
    if a.tables:
        for path in a.tables:
            report(json.loads(Path(path).read_text(encoding="utf-8")))
        return None
    if a.list:
        for name, (first, _, second, _) in CASES.items():
            print(f"{name:12} {first}\n{'':12} {second}")
        return None
    if a.linux:
        settings = ("net.core.somaxconn=65535", "net.ipv4.tcp_max_syn_backlog=65535")
        disks = [(DISKS / str(number), SMALL_DISK) for number in range(2 * len(NAMES))] if a.check else [(DISKS / "0", DISK)]
        sys.exit(measure.on_linux("trials/shop/load/trouble.py", [w for w in sys.argv[1:] if w != "--linux"], [("shop/shop-go", HERE.parent / "go", [])], RUNS.name, settings, files=65536, share=0.8,
                                  disks=disks, groups=GIVEN))
    if MACOS and not a.check:
        sys.exit("measured on Linux alone, where the server, PostgreSQL and what asks each have cores of their own: --linux")
    chosen = [case for case in cases(a.closing) if not a.names or any(case[0].startswith(n) for n in a.names)]
    if not chosen:
        sys.exit("no case has such a name; --list tells them")
    most = resource.getrlimit(resource.RLIMIT_NOFILE)[1]
    with contextlib.suppress(ValueError, OSError):
        resource.setrlimit(resource.RLIMIT_NOFILE, (most if most != resource.RLIM_INFINITY else 65536, most))
    names = a.only.split(",")
    programs = {name: check.OUT / f"shop-{name}" for name in names} if a.part else check.programs(names)
    if a.check and not a.part:
        return beside(programs, a.names)
    # In a check many run side by side, and none has cores of its own.
    cores = load.parts(a.cores) if not a.check else (None, None, None)
    if cores[2]:
        # This program and all it starts but the servers: k6 and the probes first of all.
        os.sched_setaffinity(0, cores[2])
    name = next(iter(programs))
    database = postgres.Postgres(check.OUT, cores[1], f"postgres-{name}-trouble-{a.part}" if a.check else "postgres")
    if a.check:
        desk = Desk(programs, database, cores, seconds=2, steady=2, small=True, beside=f"_trouble_{a.part}")
        desk.slowest, closing, unfit = 400, a.part == "second", []
        # Each of those that run side by side has a small disk of its own.
        desk.spot = 2 * list(NAMES).index(name) + closing
        for case, what, kind in (case for case in cases(closing) if not a.names or any(case[0].startswith(n) for n in a.names)):
            began = time.monotonic()
            found = one(desk, name, kind)
            why = held_in_check(found, kind)
            unfit += [f"{case}: {w}" for w in why]
            print(f"  {NAMES[name]}: {case}{', the second input' if closing else ''}, {time.monotonic() - began:.1f} s: {found.get('unserved', '?')} of {found.get('asked', '?')} probes not served"
                  f"{'; ' + '; '.join(found['fell']) if found['fell'] else ''}", file=sys.stderr, flush=True)
            if found.get("killed") and not any(ENDED.search(w) for w in why):
                # Told where the check is as it must be too, and on the page of a run of GitHub: how often it happens is worth knowing.
                print(f"{'::warning title=trouble.py::' if os.environ.get('GITHUB_ACTIONS') else '  '}{NAMES[name]}: {case}: the system ended the shop while the pictures came, "
                      f"{LET}", file=sys.stderr, flush=True)
            shown({"cases": [(case, what)], "rounds": [{case: {NAMES[name]: found}}], "builds": [NAMES[name]], "slowest": desk.slowest, "postgres": database.version})
        database.stop()
        if unfit:
            sys.exit("\n".join(unfit))
        return None
    desk = Desk(programs, database, cores)
    seed = a.seed if a.seed is not None else random.SystemRandom().randrange(1 << 32)
    draw, taken = random.Random(seed), datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    desk.slowest = a.slowest
    if not desk.slowest:
        slow = {name: load.ramp()(desk, name) for name in programs}
        desk.slowest = min(one_["intime"] for one_ in slow.values())
        print("  the most answered in time, a second: " + ", ".join(f"{NAMES[n]} {one_['intime']:,.0f}" for n, one_ in slow.items()), file=sys.stderr, flush=True)
    rounds = []
    for number in range(1, a.rounds + 1):
        seen = {}
        for case, _, kind in draw.sample(chosen, len(chosen)):
            found = {name: one(desk, name, kind) for name in draw.sample(list(programs), len(programs))}
            seen[case] = {NAMES[name]: found[name] for name in programs}
            print(f"  round {number} of {a.rounds}: {case}" + "".join(f"\n    {NAMES[n]}: {why}" for n in programs for why in found[n]["fell"]), file=sys.stderr, flush=True)
        rounds.append(seen)
    database.stop()
    result = {"cases": [case[:2] for case in chosen], "builds": [NAMES[name] for name in programs], "taken": taken, "seed": seed, "closing": a.closing, "slowest": desk.slowest,
              "cores": [len(some) for some in cores], "postgres": database.version, "rounds": rounds, **measure.machine(),
              # Of the balancer, where a case had one.
              **({"balancer": balancer.version} if hasattr(balancer, "version") else {})}
    RUNS.mkdir(parents=True, exist_ok=True)
    path = RUNS / f"shop-trouble-{'closing' if a.closing else 'first'}-{sys.platform}-{taken}.json"
    path.write_text(json.dumps(result, indent=1) + "\n", encoding="utf-8")
    print(f"  every number is in {path}", file=sys.stderr, flush=True)
    report(result)
    return None


def beside(programs, names):
    """The check: each input of each server in a process of its own, side by side."""
    began, failed = time.monotonic(), False
    # Fetched here if it is not there, or each of them would fetch it.
    load.k6()
    jobs = [(name, part) for name in programs for part in ("first", "second")]

    def run(job):
        return subprocess.run([sys.executable, *sys.argv, "--only", job[0], "--part", job[1]], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    # On a small machine fewer at once, or a request would wait longer for a processor than its customer does.
    with concurrent.futures.ThreadPoolExecutor(max(1, os.cpu_count() * 3 // 4)) as pool:
        for (name, part), done in zip(jobs, pool.map(run, jobs)):
            failed |= done.returncode != 0
            let = "".join(f"{line}\n" for line in done.stdout.splitlines() if LET in line)
            print(f"{NAMES[name]}, {part}: {'WRONG' if done.returncode else 'as it must be'}\n{done.stdout if done.returncode or names else let}", end="", flush=True)
    print(f"{time.monotonic() - began:.0f} s", flush=True)
    sys.exit(failed)


def shown(result):
    """That the tables can be made of what a check saw."""
    result = {"taken": "now", **result, **measure.machine()}
    with contextlib.redirect_stdout(io.StringIO()) as text:
        report(result)
    assert all(f"### {case}" in text.getvalue() for case, _ in result["cases"]), text.getvalue()


if __name__ == "__main__":
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(1))
    sys.exit(main())
