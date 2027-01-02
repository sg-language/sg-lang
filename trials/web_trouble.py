#!/usr/bin/env python3
"""What servers do when their clients are not good ones, and when they are asked for a long time, in SG, Go and Rust. Three things are asked of
the servers of `trials/server/web` and of the store of `trials/server/resp`:

- `stand-`: eight things clients do that a server must stand (`trials/server/load/stand.c`), a million times where that can be had: they reset,
  close half, send a byte at a time, never read, send what is not the protocol, outnumber its files (choice 4635);
- `flood-`: a few clients of HTTP/2 keep a server busy for nothing (`trials/server/load/floods.c`) while others ask it at a steady rate: how
  long those wait before it, in it and after it (choice 4636);
- `soak-`: half of what the slowest answers, for half an hour: what a server holds and how late it is at the end beside the beginning (choice 4637).

Run from the repository's root:

    python3 trials/web_trouble.py                 `stand-` once and `flood-` three times; on Linux alone, since a server and what asks it each
                                                  need cores of their own. An hour or more, most of it the clients that send a byte at a time
    python3 trials/web_trouble.py --linux         the same in the image `sg-server` (podman)
    python3 trials/web_trouble.py flood stand-web only the cases whose names begin so; a whole name is that case alone
    python3 trials/web_trouble.py soak            the long runs, half an hour for each server: four hours. They are run when they are named, never else
    python3 trials/web_trouble.py --closing       the second input of each, when the module is closed
    python3 trials/web_trouble.py --check         every case of both inputs, briefly, SG's servers held to standing them; on macOS too. Those with
                                                  `oha` are gone through only where it is
    python3 trials/web_trouble.py --self-test     only the reading of what the tools tell and the arithmetic of the tables
    python3 trials/web_trouble.py --list          the cases, both inputs, nothing started
    python3 trials/web_trouble.py --scale 0.02    the clients of `stand-` that many times as many, for a short try
    python3 trials/web_trouble.py --minutes 2     `soak-` so long, for a short try
    python3 trials/web_trouble.py --rounds N      each N times
    python3 trials/web_trouble.py --slowest N     the answers a second `soak-` is a share of, instead of finding them
    python3 trials/web_trouble.py --tables FILE   the tables again from the numbers of a run, nothing measured
    SG_COMPILER=path python3 trials/web_trouble.py   the same with another build of sg

A server that falls, hangs or answers wrongly ends its own case and no other: the table says that it fell and why. A server has one half of the
cores (four at most) and what asks it the other, as in `web.py`; in `flood-` half of that other half is the flood's, so that it does not
take the time of those who ask.
"""
import argparse
import concurrent.futures
import contextlib
import datetime
import io
import json
import os
import random
import resource
import signal
import socket
import statistics
import subprocess
import sys
import threading
import time
from pathlib import Path

import measure
import web
import web_programs
from measure import LINE, MACOS
from web import MB

OUT = measure.OUT / "web-trouble"
STORE, WEB = "store", "web"
# A server that holds more is stopped by the stand, before the machine runs out (choice 1759).
MOST_MB = 6000
MINUTES = 30
# What the tables show of `flood-` and `soak-`, before what `web.SHOWN` has.
web.SHOWN = {
    "calm": ("Before the flood: middle answer, ms", "{:.3f}", 1000, False),
    "calm99": ("Before the flood: 99% within, ms", "{:.3f}", 1000, False),
    "flooded": ("In the flood: middle answer, ms", "{:.3f}", 1000, False),
    "flooded99": ("In the flood: 99% within, ms", "{:.3f}", 1000, False),
    "flooded999": ("In the flood: 99.9% within, ms", "{:.3f}", 1000, False),
    "lost": ("In the flood: requests due and not answered", "{:,.0f}", 1, False),
    "busy": ("In the flood: processor, ms a second", "{:,.0f}", 1, False),
    "after": ("After the flood: middle answer, ms", "{:.3f}", 1000, False),
    "after99": ("After the flood: 99% within, ms", "{:.3f}", 1000, False),
    "early99": ("99% within, minutes 5 to 10, ms", "{:.3f}", 1000, False),
    "late99": ("99% within, the last five minutes, ms", "{:.3f}", 1000, False),
    "worst99": ("99% within, the worst ten seconds after minute 5, ms", "{:.3f}", 1000, False),
    "early": ("Memory, minutes 5 to 10, MB", "{:.1f}", MB, False),
    "late": ("Memory, the last five minutes, MB", "{:.1f}", MB, False),
    **web.SHOWN,
}


class Fell(Exception):
    """A server that did not stand what was done to it, and how that was seen."""


# ---- the programs

def builds_of(program, only=None):
    """(name, how it is built, the folder it is built in, the program): the servers of `web.py`, and the store of `web_programs.py`."""
    return web.builds_of(only) if program == WEB else web_programs.builds_of(STORE, only)


def build(programs, only=None):
    """Program -> name -> what is run."""
    for folder in (OUT, web_programs.OUT):
        folder.mkdir(parents=True, exist_ok=True)
    cc = web.build_askers("load", "floods")
    measure.run([cc, "-std=c11", "-O2", "-Wall", "-o", OUT / "stand", web.LOAD / "stand.c"])
    with concurrent.futures.ThreadPoolExecutor() as pool:
        return dict(zip(programs, pool.map(lambda p: web.build_servers(builds_of(p, only)), programs)))


# ---- what is done to a server

class Desk(web.Desk):
    """`flooders` are the cores of the flood. `scale` is of the clients of `stand-`, `minutes` of `soak-`."""
    flooders, scale, minutes = None, 1.0, MINUTES
    slowest_of = {}

    # -- `stand.c`, which starts the server itself

    def stand(self, kind, path, words, seed):
        words = briefly(words.split()) if self.small else scaled(words.split(), self.scale)
        pin = ["taskset", "-c", ",".join(map(str, self.servers))] if self.servers else []
        errors = OUT / f"{Path(path).name}.{words[0]}"
        began = time.monotonic()
        # The stand finds a free port and gives it to the server, and another program may have taken it by then: such a start is made again.
        for _ in range(5):
            with open(errors, "wb") as to:
                standing = subprocess.Popen(list(map(str, [OUT / "stand", kind, *words, "--seed", seed, "--sources", 1 if MACOS else 4, "--most-rss", MOST_MB, "--sanity", 5000,
                                                           "--timeout", 3600, "--", *pin, path, "PORT"])), stdout=subprocess.PIPE, stderr=to, text=True)
            try:
                said = standing.communicate()[0]
            finally:
                if standing.poll() is None:
                    # As when its own time is up: it says where it was, and ends the server it started.
                    standing.send_signal(signal.SIGALRM)
                    standing.wait(10)
            why = errors.read_text(errors="replace").strip()
            if "inuse" not in why.lower().replace(" ", "") or "starting the server" not in why:
                break
        if standing.returncode == 2:
            sys.exit(f"  the stand was asked for what it does not know: {why[-1000:]}")
        return read_stand(said, why, time.monotonic() - began)

    # -- `floods.c`, with `oha` beside it

    def flooded(self, server, rate, *flood):
        """100 clients who ask for 1 KB at a steady rate, all the while: before the flood, in it and after it."""
        clients, rate = self.clients(100), 500 if self.small else rate

        def others(seconds):
            said, share = self.ask(server, [self.tools / "oha", "-q", rate, "--latency-correction", "-z", f"{round(seconds * 1000)}ms", "-c", clients, "--http2", "-p", 1,
                                            "--no-tui", "--output-format", "json", f"http://{server.address}/page"])
            stands(server)
            return read_others(said, rate, seconds), share
        others(self.warm)
        calm, _ = others(self.seconds)
        flooding = flood_of(server, flood, self.seconds + 1, self.flooders)
        try:
            time.sleep(0.2)
            used, began = server.used(), time.monotonic()
            hit, share = others(self.seconds)
            busy = (server.used() - used) * 1000 / (time.monotonic() - began)
            code, said = ended(flooding, web.LIMIT)
        finally:
            flooding.kill()
            flooding.wait()
        if code != 0:
            sys.exit(f"  the flood ended with {code}")
        after, _ = others(self.seconds)
        time.sleep(self.seconds / 2)
        stands(server)
        return {"calm": calm["middle"], "calm99": calm["99%"], "flooded": hit["middle"], "flooded99": hit["99%"], "flooded999": hit["99.9%"], "lost": hit["lost"], "busy": busy,
                "after": after["middle"], "after99": after["99%"], "peak": server.holds("VmHWM"), "left": server.holds(), "share": share, "flood": json.loads(said)}

    # -- `load.c`, for a long time

    def most_of(self, server, kind, words):
        """What a server answers in a second when 50 clients ask as fast as they are answered."""
        said, _ = self.ask(server, [web.OUT / "load", kind, server.address, *words, "--conns", self.clients(50), "--threads", self.threads, "--duration", self.seconds, "--warmup", self.warm])
        return json.loads(said.splitlines()[-1])["per_second"]

    def soak(self, server, kind, words, rate, clients, again):
        """`rate` requests a second for `minutes`, each connection opened again after `again` answers. The server is looked at 180 times."""
        seconds, clients = self.minutes * 60, self.clients(clients)
        every = seconds / 180
        errors = OUT / f"{server.program}.soak"
        with open(errors, "wb") as to:
            asking = subprocess.Popen(list(map(str, [web.OUT / "load", kind, server.address, *words, "--rate", round(rate), "--conns", clients, "--threads", self.threads, "--reconnect", again,
                                                     "--sources", 1 if MACOS else 4, "--duration", seconds, "--warmup", self.warm, "--report", every])),
                                      stdout=subprocess.PIPE, stderr=to, text=True)
        # What it tells is little and comes at its end, so nobody has to read before then.
        held, used, began = [], server.used(), time.monotonic()
        try:
            while asking.poll() is None:
                if time.monotonic() - began > seconds + self.warm + web.LIMIT:
                    server.fail(f"left the load waiting for more than {web.LIMIT} s past its end")
                if server.proc.poll() is not None:
                    server.fail(f"ended after {time.monotonic() - began:.0f} s")
                held.append((time.monotonic() - began - self.warm, server.holds()))
                if len(held) % 30 == 0 and seconds >= 60:
                    print(f"    {server.program}: {held[-1][0] / 60:.0f} of {self.minutes:g} minutes, {held[-1][1] / MB:.1f} MB", file=sys.stderr, flush=True)
                with contextlib.suppress(subprocess.TimeoutExpired):
                    asking.wait(every)
            busy, said = server.used() - used, asking.stdout.read()
        finally:
            asking.kill()
            asking.wait()
        if asking.returncode != 0:
            server.fail(f"did not answer every request: {said.splitlines()[-1:]}\n{errors.read_text(errors='replace')[-1000:]}")
        time.sleep(min(30, seconds / 4))
        stands(server)
        return {**read_soak(said, held, seconds), "processor": busy * 1e6 / json.loads(said.splitlines()[-1])["answers"], "peak": server.holds("VmHWM"), "left": server.holds(), "share": 0}


def ended(proc, limit):
    """(its exit code, what it told). One that is not done in `limit` seconds is ended: -9."""
    late = threading.Timer(limit, proc.kill)
    late.start()
    try:
        said = proc.communicate()[0]
    finally:
        late.cancel()
    return proc.returncode, said


def stands(server):
    if server.proc.poll() is not None:
        server.fail("fell")


def flood_of(server, flood, seconds, cores):
    pin = ["taskset", "-c", ",".join(map(str, cores))] if cores else []
    return subprocess.Popen(list(map(str, [*pin, web.OUT / "floods", server.address, *flood, "--duration", seconds, "--threads", len(cores or [0])])), stdout=subprocess.PIPE, text=True)


def briefly(words):
    """A few clients and a round or two of a scenario of `stand.c`, for the check. The memory is not held to the rounds, which needs a quiet machine."""
    # macOS keeps the port of a connection 30 s after it was closed, and has 16,384 of them.
    few = {"answers": 200, "fds": 400, "reset": 400, "half": 200, "split": 40, "trickle": 40, "noread": 20, "fuzz": 1000 if MACOS else 5000}[words[0]]
    less = {"--conns": few, "--at-once": 50, "--nofile": 256, "--rounds": 1 if words[0] in ("fds", "noread", "fuzz") else 2}
    return [str(less.get(before, word)) for before, word in zip([None, *words], words)] + ["--no-memory"]


def scaled(words, scale):
    """The clients of `stand.c`, in all and at once, `scale` times as many."""
    return [str(max(1, round(int(word) * scale))) if before in ("--conns", "--at-once") else word for before, word in zip([None, *words], words)]


# ---- what the tools tell

def read_stand(said, why, took):
    line = next((l for l in said.splitlines() if l.startswith("{")), None)
    seen = json.loads(line) if line else {}
    if not seen.get("stood"):
        # What it held is told all the same, where the stand came so far.
        raise Fell(" / ".join(why.splitlines()[:3]) or "the stand says nothing of it", told(seen, took))
    return told(seen, took)


def told(seen, took):
    """The bytes a server held once it rested after the last round, the most it held, how much it grew by for clients that do not read, and how many of those
    who closed their half it left without their answers."""
    numbers = {"took": took}
    if seen.get("idle_kb"):
        numbers |= {"left": seen["idle_kb"][-1] * 1024, "peak": max(seen["peak_kb"]) * 1024}
    if seen.get("growth_kb", -1) >= 0:
        numbers["grew"] = seen["growth_kb"] * 1024
    if seen.get("scenario") == "half":
        numbers["unanswered"] = seen["unanswered"]
    return numbers


def read_others(text, rate, seconds):
    """The microseconds of those who were answered, and how many were not though their request was due. Where nobody was answered, they all waited
    for as long as it lasted."""
    seen = json.loads(text)
    served, within = seen["statusCodeDistribution"].get("200", 0), seen["latencyPercentiles"]
    whole = {"middle": "p50", "99%": "p99", "99.9%": "p99.9"}
    return {**{key: within[name] * 1e6 if served else seconds * 1e6 for key, name in whole.items()}, "lost": max(0, round(rate * seconds) - served)}


def read_soak(said, held, seconds):
    """The beginning beside the end: the second sixth of the time, minutes 5 to 10 of 30, and the last."""
    late = [json.loads(line) for line in said.splitlines() if line.startswith('{"interval"')]
    sixth = seconds / 6
    times = lambda start, end: [i["p99_us"] for i in late if start <= i["from"] < end and i["answers"]]
    memory = lambda start, end: [bytes for at, bytes in held if start <= at < end] or [held[-1][1]]
    return {"early99": statistics.median(times(sixth, 2 * sixth)), "late99": statistics.median(times(5 * sixth, seconds + 1)), "worst99": max(times(sixth, seconds + 1)),
            "early": statistics.median(memory(sixth, 2 * sixth)), "late": statistics.median(memory(5 * sixth, seconds + 1))}


# ---- the cases. Each is (its name, what it is, the program, whether it needs `oha`, how often it is run, what is done to it).

def cases(closing):
    """The first inputs, or the second, which nothing is mended against (choice 4057)."""
    seed = web.SECOND_SEED if closing else web.SEED
    first = [("answers", "A million clients who ask as they should, 5,000 at once", "answers --conns 250000 --at-once 5000 --rounds 4"),
             ("files", "100,000 clients at once, and 1,024 files a server may have open", "fds --nofile 1024 --conns 100000 --rounds 3"),
             ("reset", "A million connections reset at a point drawn at random, 100,000 at once", "reset --conns 250000 --at-once 100000 --rounds 4"),
             ("half", "A million clients who close their half and wait for their answers, 10,000 at once", "half --conns 250000 --at-once 10000 --rounds 4"),
             ("split", "100,000 clients who send and read a byte at a time, 2,000 at once", "split --conns 25000 --at-once 2000 --rounds 4"),
             ("trickle", "75,000 clients who wait up to 20 ms after each byte, 5,000 at once", "trickle --conns 25000 --at-once 5000 --rounds 3"),
             ("noread", "10,000 clients who ask for much and read nothing", "noread --conns 10000 --value 4096 --rounds 3"),
             ("fuzz", "A million requests that are not the protocol, 500 at once", "fuzz --conns 1000000 --at-once 500 --rounds 1")]
    second = [("answers", "A million clients who ask as they should, 50,000 at once", "answers --conns 250000 --at-once 50000 --rounds 4"),
              ("files", "20,000 clients at once, and 256 files a server may have open", "fds --nofile 256 --conns 20000 --rounds 5"),
              ("reset", "A million connections reset at a point drawn at random, 1,000 at once", "reset --conns 250000 --at-once 1000 --rounds 4"),
              ("half", "A million clients who close their half and wait for their answers, 200 at once", "half --conns 250000 --at-once 200 --rounds 4"),
              ("split", "80,000 clients who send and read a byte at a time, 10,000 at once", "split --conns 20000 --at-once 10000 --rounds 4"),
              ("trickle", "30,000 clients who wait up to 200 ms after each byte, 10,000 at once", "trickle --conns 10000 --at-once 10000 --gap 200 --rounds 3"),
              ("noread", "500 clients who ask for much, the store for values of 1 MB, and read nothing", "noread --conns 500 --rounds 8"),
              ("fuzz", "A million requests that are not the protocol, 5,000 at once", "fuzz --conns 1000000 --at-once 5000 --rounds 1")]
    kinds = {STORE: "resp", WEB: "http"}
    stood = [(f"stand-{program}-{name}", what, program, False, 1, lambda d, path, _, program=program, words=words: d.stand(kinds[program], path, words, seed))
             for program in (STORE, WEB) for name, what, words in (second if closing else first)]

    def flood(name, what, *words):
        return (f"flood-{name}", f"{what}, and 100 others who ask for 1 KB, 10,000 requests a second", WEB, True, 3, lambda d, path, _: on(d, path, lambda s: d.flooded(s, 10_000, *words), "--http2"))

    def soak(program, what, words, part, clients, again):
        return (f"soak-{program}", f"{part}% of what the slowest answers for half an hour, {clients:,} clients, {what}, a connection opened again after {again:,} answers", program, False, 1,
                lambda d, path, name: on(d, path, lambda s: d.soak(s, kinds[program], words, d.slowest_of[name] * part / 100, clients, again), fill=words if program == STORE else None))
    if closing:
        return [*stood,
                flood("begun", "100 connections with 100 requests of 100 KB each, taken back as their answers begin", "begun", "--conns", 100, "--path", "/large"),
                flood("empty", "Headers that never end, in frames with nothing in them, on 100 connections", "empty", "--conns", 100),
                soak(STORE, "values of 1 KB, half of them written anew", ["--value", 1024, "--sets", 50], 25, 200, 50),
                soak(WEB, "100 KB back", ["--get", "/large,102400"], 25, 200, 50)]
    return [*stood,
            flood("resets", "Requests taken back at once, as fast as they can be sent, on 10 connections", "resets", "--conns", 10),
            flood("heads", "Headers that never end, as fast as they can be sent, on 10 connections", "heads", "--conns", 10),
            soak(STORE, "values of 64 bytes, one in ten written anew", [], 50, 1000, 1000),
            soak(WEB, "1 KB back", ["--get", "/page,1024"], 50, 1000, 1000)]


def words_of(case, closing):
    """What the store or the server is asked in a long run, to find the slowest with."""
    return {("soak-store", False): [], ("soak-web", False): ["--get", "/page,1024"], ("soak-store", True): ["--value", 1024, "--sets", 50], ("soak-web", True): ["--get", "/large,102400"]}[case, closing]


def on(desk, path, run, *args, fill=None):
    """`run` on a server that is started for it, the store with its keys in it."""
    with web.Server(path, desk.servers, *args) as server:
        if fill is not None:
            value = fill[fill.index("--value") + 1] if "--value" in fill else 64
            desk.ask(server, [web.OUT / "load", "resp", server.address, "--fill", "--keys", 10_000, "--value", value, "--conns", 4, "--pipeline", 16])
        return run(server)


def asked_of(case, builds):
    """The builds a case is for: a flood is of HTTP/2, which three of the servers speak."""
    return [b for b in builds if not case[0].startswith("flood-") or b in web.OVER_HTTP2]


def one(desk, case, path):
    """The numbers of a case, or `fell`: why. One server that falls ends no other's run."""
    if desk.askers:
        # A flood takes half of the cores of what asks.
        os.sched_setaffinity(0, desk.askers)
    try:
        return case[5](desk, path, case[0])
    except Fell as why:
        return {**why.args[1], "fell": why.args[0]}
    except SystemExit as why:
        # `web.Server.fail`, with what the server had said.
        if not isinstance(why.code, str) or "the stand was asked" in why.code or "the flood ended" in why.code:
            raise
        return {"fell": " / ".join(str(why).split("\n")[:3]).strip()}
    except FileNotFoundError as why:
        # Of a server that ended there is nothing to read in `/proc`.
        if not str(why.filename).startswith("/proc/"):
            raise
        return {"fell": "it ended"}


# ---- the check

class Witness(threading.Thread):
    """A server that holds `floods.c` to what it says it does: it takes 1 MB of a connection, holds each frame to HTTP/2, and closes the connection as
    a server that has had enough does (GOAWAY, ENHANCE_YOUR_CALM)."""

    def __init__(self, flood):
        super().__init__(daemon=True)
        self.flood, self.wrong, self.connections = flood, [], 0
        self.listener = socket.create_server(("127.0.0.1", 0), backlog=64)
        self.address = f"127.0.0.1:{self.listener.getsockname()[1]}"
        self.start()

    def run(self):
        while True:
            try:
                conn, _ = self.listener.accept()
            except OSError:
                return
            try:
                with conn:
                    conn.settimeout(5)
                    self.hold(conn)
                self.connections += 1
            except Exception as why:
                self.wrong.append(repr(why))

    def hold(self, conn):
        with conn.makefile("rb") as came:
            preface = came.read(24)
            assert len(preface) == 24, "the flood ended"
            assert preface == b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n", "the preface"
            kind, flags, stream, held = self.frame(came)
            assert (kind, flags, stream) == (4, 0, 0) and held[:6] == bytes([0, 2, 0, 0, 0, 0]), "the settings"
            assert self.frame(came)[0] == 8, "the room for the whole connection"
            conn.sendall(bytes([0, 0, 0, 4, 0, 0, 0, 0, 0]) + bytes([0, 0, 8, 6, 0, 0, 0, 0, 0]) + b"a ping??")
            request = bytes([0x82, 0x86, 0x04, 5]) + b"/page" + bytes([0x01, len(self.address)]) + self.address.encode()
            taken, last, answered = 0, -1, set()
            open_ones, more = [], 0
            # What the flood says to the settings and to the ping comes behind what was on its way before it heard of them.
            waits = lambda: self.flood == "resets" and len(answered) < 2 and taken < 64 * MB
            while (taken < MB or waits()) and not (self.flood == "begun" and last > 1000):
                kind, flags, stream, held = self.frame(came)
                taken += 9 + len(held)
                if kind in (4, 6):
                    assert last == -1 or self.flood in ("resets", "begun"), "a frame in the middle of headers"
                    answered.add((kind, flags, stream, held))
                elif kind == 1:
                    assert held == request and stream == max(last + 2, 1) and flags == (1 if self.flood in ("heads", "empty") else 5), f"a request on {stream} after {last}: {flags}, {held}"
                    last = stream
                    open_ones.append(stream)
                    if self.flood == "begun":
                        assert len(open_ones) <= 100, "more than 100 at once"
                        # An answer that begins: 200, and nothing more of it.
                        conn.sendall(bytes([0, 0, 1, 1, 4]) + stream.to_bytes(4) + bytes([0x88]))
                elif kind == 3:
                    assert held == bytes([0, 0, 0, 8]) and stream in open_ones, f"{stream} is taken back, and open are {open_ones}"
                    open_ones.remove(stream)
                elif kind == 9:
                    assert self.flood in ("heads", "empty") and (flags, stream, last) == (0, 1, 1), "headers that go on"
                    assert len(held) == (16384 if self.flood == "heads" else 0), f"a frame of {len(held)}"
                    assert all(held[i:i + 10] == bytes([0, 10]) + b"x-flood-" and held[i + 12] == 115 for i in range(0, len(held), 128)), "headers that are none"
                    more += 1
                else:
                    raise AssertionError(f"a frame of kind {kind}")
            assert more > 50 if self.flood in ("heads", "empty") else last > 1000, f"{more} frames that go on, {last} the last request"
            if self.flood in ("resets", "begun"):
                assert answered == {(4, 1, 0, b""), (6, 1, 0, b"a ping??")}, f"what is said to the settings and to a ping: {answered}"
            # All of it has been looked at by now, and the flood may be gone when its time is up.
            with contextlib.suppress(OSError):
                conn.sendall(bytes([0, 0, 8, 7, 0, 0, 0, 0, 0]) + last.to_bytes(4) + (11).to_bytes(4))
                conn.shutdown(socket.SHUT_WR)
                # What is on its way is taken, so that the reason is not lost with it.
                until = time.monotonic() + 0.1
                while time.monotonic() < until and came.read1(1 << 16):
                    pass

    @staticmethod
    def frame(came):
        head = came.read(9)
        assert len(head) == 9, "the flood ended"
        return head[3], head[4], int.from_bytes(head[5:9]), came.read(int.from_bytes(head[:3]))


def hold_floods():
    for flood in ("resets", "begun", "heads", "empty"):
        witness = Witness(flood)
        said = measure.run([web.OUT / "floods", witness.address, flood, "--conns", "1", "--duration", "1"]).stdout
        witness.listener.close()
        seen = json.loads(said)
        # The last connection is cut in the middle, when the time is up.
        wrong = [why for why in witness.wrong if "the flood ended" not in why and "Reset" not in why and "Broken" not in why]
        if wrong or witness.connections < 2 or seen["closed"] < 2 or not seen["reasons"].get("ENHANCE_YOUR_CALM") or not seen["frames"] or seen["opened"] < seen["closed"]:
            sys.exit(f"  the flood {flood} is not what it says: {wrong[:2]}, {witness.connections} connections, {seen}")


def hold_under_flood(name, path):
    """What `oha` does in a case, without it: in each flood others are answered, and after it too. SG's server ends the connections of each but `begun`,
    whose answers may have gone out whole before they are taken back. The rates are not looked at."""
    for case in [*cases(False), *cases(True)]:
        if not case[0].startswith("flood-"):
            continue
        flood = {"flood-resets": ("resets",), "flood-heads": ("heads",), "flood-begun": ("begun", "--path", "/large"), "flood-empty": ("empty",)}[case[0]]
        with web.Server(path, None, "--http2") as server:
            def page(when):
                came = OUT / f"{server.program}.came"
                said = subprocess.run(["curl", "-sS", "--http2-prior-knowledge", "--max-time", "20", "-o", str(came), "-w", "%{http_version} %{http_code}", f"http://{server.address}/page"],
                                      capture_output=True, text=True)
                if said.stdout != "2 200" or came.read_bytes() != web.PATTERN[:1024]:
                    server.fail(f"does not answer another client {when} {case[0]}: {said.stdout} {said.stderr}")
            flooding = flood_of(server, [*flood, "--conns", 10], 1, None)
            for _ in range(3):
                page("in")
            code, said = ended(flooding, 60)
            if code != 0 or not json.loads(said)["frames"]:
                sys.exit(f"  {case[0]} of {name} ended with {code}: {said}")
            if name == "SG" and flood[0] != "begun" and not json.loads(said)["reasons"].get("ENHANCE_YOUR_CALM"):
                server.fail(f"does not end the connections of {case[0]}: {said}")
            page("after")


def check(built, tools):
    """Every case, briefly. SG's servers must stand each; what another does is told, but it must answer those who ask as they should."""
    hold_floods()
    print("  the floods are what they say", file=sys.stderr, flush=True)
    # Each server is asked on the cores there are: nothing is measured.
    desk = Desk(seconds=0.5, warm=0.2, small=True, with_tools=False, cores=(None, None))
    desk.tools, desk.minutes, desk.slowest_of = tools, 0.05, {"soak-store": 2000, "soak-web": 2000}

    def all_of(program, name, path):
        try:
            if name in web.OVER_HTTP2 and program == WEB:
                hold_under_flood(name, path)
            fell = []
            for closing in (False, True):
                for case in cases(closing):
                    if case[2] != program or name not in asked_of(case, [name]) or case[3] and not tools:
                        continue
                    seen = one(desk, case, path)
                    if "fell" in seen:
                        fell.append(f"{case[0]}{' (second input)' if closing else ''}: {seen['fell']}")
            must = [why for why in fell if name == "SG" or why.startswith(("stand-store-answers", "stand-web-answers", "flood-", "soak-"))]
            if must:
                sys.exit(f"  the {program} in {name}\n    " + "\n    ".join(must))
            print(f"  the {program} in {name} has gone through its cases" + "".join(f"\n    it fell in {why[:300]}" for why in fell), file=sys.stderr, flush=True)
        except Exception as why:
            sys.exit(f"  the {program} in {name}: {why!r}")

    # Two at a time: in some of the cases a plain client is to be answered in five seconds.
    with concurrent.futures.ThreadPoolExecutor(2) as pool:
        wrong = [why for why in (each.exception() for each in [pool.submit(all_of, program, *each) for program, theirs in built.items() for each in theirs.items()]) if why]
    if wrong:
        sys.exit("\n".join(map(str, wrong)))


# ---- the tables

def report(result):
    print(f"\nOn {result['machine']['system']}, {result['machine']['architecture']}, the server on {result['cores']} cores and what asks it on as many"
          + (f"; `stand-` with {result['scale']:g} times the clients" if result["scale"] != 1 else "") + ".")
    for name, what in result["cases"]:
        rounds = [r[name] for r in result["rounds"] if name in r]
        builds = [b for b in result["builds"][name] if b in rounds[0]]
        fell = {b: [r[b]["fell"] for r in rounds if "fell" in r[b]] for b in builds}
        print(f"\n### {name}: {what[0].lower()}{what[1:]}\n")
        (stood_table if name.startswith("stand-") else numbers_table)(name, rounds, builds, fell)
        for b in builds:
            if fell[b]:
                print(f"\n{b} fell{f' in {len(fell[b])} of {len(rounds)} rounds' if len(rounds) > 1 else ''}: {fell[b][0]}")
        if name.startswith("soak-") and name in result["slowest"]:
            print(f"\nThe slowest answers {result['slowest'][name]:,.0f} a second, {result['minutes']:g} minutes.")


def stood_table(_, rounds, builds, fell):
    print("| | " + " | ".join(builds) + " |\n|---|" + "---:|" * len(builds))
    print("| Stood | " + " | ".join("**no**" if fell[b] else "yes" for b in builds) + " |")
    for key, what, unit in (("left", "Memory held idle after it, MB", MB), ("peak", "The most memory, MB", MB), ("grew", "Grew by, for clients that do not read, MB", MB),
                            ("unanswered", "Clients not given every answer", 1), ("took", "Seconds", 1)):
        if any(key in r[b] for r in rounds for b in builds):
            middle = {b: [r[b][key] for r in rounds if key in r[b]] for b in builds}
            print(f"| {what} | " + " | ".join(f"{statistics.median(middle[b]) / unit:,.1f}" if middle[b] else "—" for b in builds) + " |")


def numbers_table(name, rounds, builds, fell):
    """As `web.report` has it, of those that stood in every round."""
    builds = [b for b in builds if not fell[b]]
    if not builds:
        return
    print("| | " + " | ".join(builds) + " | SG and the best of the others |\n|---|" + "---:|" * (len(builds) + 1))
    for key, middle, behind, best in web.rows_of({"rounds": [{name: r} for r in rounds], "builds": builds}, name):
        what, written, unit, _ = web.SHOWN[key]
        shown = "—" if behind is None else f"**{behind:.2f}** ({best})" if behind > LINE else f"{behind:.2f} ({best})"
        print(f"| {what} | " + " | ".join(written.format(middle[b] / unit) for b in builds) + f" | {shown} |")
    if any(statistics.median(r[b]["share"] for r in rounds) > 0.9 for b in builds):
        print("\nWhat asks had no time of its cores left: those who ask may have waited for each other.")
    if "flood" in rounds[0][builds[0]]:
        print("\n| What the flood came to | " + " | ".join(builds) + " |\n|---|" + "---:|" * len(builds))
        for key, what, unit in (("opened", "Connections opened", 1), ("closed", "Closed by the server", 1), ("requests", "Requests it took", 1), ("answers", "Answers that began", 1), ("bytes", "MB it took", MB)):
            print(f"| {what} | " + " | ".join(f"{statistics.median(r[b]['flood'][key] for r in rounds) / unit:,.0f}" for b in builds) + " |")
        print("| Reasons it gave | " + " | ".join(", ".join(sorted({why for r in rounds for why in r[b]["flood"]["reasons"]})) or "none" for b in builds) + " |")


def self_test():
    for closing in (False, True):
        names = [case[0] for case in cases(closing)]
        assert len(names) == len(set(names)) == 20, names
        assert all(name in ("soak-store", "soak-web") and words_of(name, closing) is not None for name in names if name.startswith("soak"))
    assert scaled("reset --conns 250000 --at-once 100000 --rounds 4".split(), 0.02) == "reset --conns 5000 --at-once 2000 --rounds 4".split()
    line = {"kind": "http", "stood": True, "idle_kb": [2048, 3072], "peak_kb": [9216, 8192], "growth_kb": -1}
    assert read_stand("a word\n" + json.dumps(line), "", 5.0) == {"took": 5.0, "left": 3 * MB, "peak": 9 * MB}
    assert read_stand(json.dumps({**line, "scenario": "half", "unanswered": 7}), "", 5.0)["unanswered"] == 7
    try:
        read_stand(json.dumps({**line, "stood": False, "growth_kb": 1024}), "one\ntwo\nthree\nfour", 5.0)
        raise SystemExit("a server that fell is taken for one that stood")
    except Fell as why:
        assert why.args == ("one / two / three", {"took": 5.0, "left": 3 * MB, "peak": 9 * MB, "grew": MB})
    text = {"latencyPercentiles": {"p50": 0.001, "p99": 0.002, "p99.9": 0.004}, "statusCodeDistribution": {"200": 900, "503": 50}, "errorDistribution": {"aborted due to deadline": 3}}
    assert read_others(json.dumps(text), 100, 10) == {"middle": 1000.0, "99%": 2000.0, "99.9%": 4000.0, "lost": 100}
    nobody = {"latencyPercentiles": {"p50": None, "p99": None, "p99.9": None}, "statusCodeDistribution": {}, "errorDistribution": {"connection refused": 1000}}
    assert read_others(json.dumps(nobody), 100, 10) == {"middle": 1e7, "99%": 1e7, "99.9%": 1e7, "lost": 1000}
    # 60 s, looked at each second: it is slow in the first ten, once in the middle and at the end, and holds a megabyte more each second.
    slow = lambda i: 9000.0 if i < 10 or i == 30 else 2000.0 if i >= 50 else 1000.0
    said = "\n".join(json.dumps({"interval": i, "from": float(i), "answers": 10, "p99_us": slow(i)}) for i in range(60))
    assert read_soak(said, [(i, i * MB) for i in range(60)], 60) == {"early99": 1000.0, "late99": 2000.0, "worst99": 9000.0, "early": 14.5 * MB, "late": 54.5 * MB}
    flood = lambda us, why: {"calm": 100.0, "calm99": 200.0, "flooded": us, "flooded99": 2 * us, "flooded999": 3 * us, "lost": 0, "busy": 900.0, "after": 100.0, "after99": 200.0, "peak": 10 * MB,
                             "left": 5 * MB, "share": 0.5, "flood": {"opened": 1000, "closed": 990, "requests": 5, "answers": 0, "bytes": 3 * MB, "reasons": why}}
    stood = lambda **more: {"took": 12.0, "left": 3 * MB, "peak": 9 * MB, **more}
    result = {"machine": {"system": "Linux", "architecture": "arm64"}, "cores": 4, "scale": 0.02, "minutes": 30, "slowest": {}, "cases": [("stand-web-reset", "Clients reset"), ("flood-heads", "Headers")],
              "builds": {"stand-web-reset": ["SG", "Go net/http"], "flood-heads": ["SG", "Go net/http", "Rust hyper"]},
              "rounds": [{"stand-web-reset": {"SG": stood(), "Go net/http": stood(fell="it holds 9 files, 8 before")},
                          "flood-heads": {"SG": flood(300.0, {"ENHANCE_YOUR_CALM": 990}), "Go net/http": flood(150.0, {}), "Rust hyper": {"fell": "web-hyper fell"}}}]}
    with contextlib.redirect_stdout(io.StringIO()) as written:
        report(result)
    for line in ("| Stood | yes | **no** |", "| Memory held idle after it, MB | 3.0 | 3.0 |", "Go net/http fell: it holds 9 files, 8 before", "| In the flood: 99% within, ms | 0.600 | 0.300 | **2.00** (Go net/http) |",
                 "| In the flood: requests due and not answered | 0 | 0 | — |", "| Closed by the server | 990 | 990 |", "| Reasons it gave | ENHANCE_YOUR_CALM | none |", "Rust hyper fell: web-hyper fell", "`stand-` with 0.02 times the clients"):
        assert line in written.getvalue(), f"{line}\n{written.getvalue()}"
    print("what the tools tell is read, and the arithmetic of the tables holds")


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("names", nargs="*", metavar="CASE", help="only the cases whose names begin so; a whole name is that case alone")
    parser.add_argument("--linux", action="store_true", help="on Linux, in the image `sg-server`")
    parser.add_argument("--closing", action="store_true", help="the second input in place of the first")
    parser.add_argument("--check", action="store_true", help="every case briefly, nothing measured")
    parser.add_argument("--self-test", action="store_true", help="only the reading and the arithmetic")
    parser.add_argument("--list", action="store_true", help="the cases, nothing started")
    parser.add_argument("--only", default="", help="only these builds, with commas between them")
    parser.add_argument("--rounds", type=int, help="each case so often, in place of once or three times")
    parser.add_argument("--scale", type=float, default=1.0, help="so many times the clients of `stand-`")
    parser.add_argument("--minutes", type=float, default=MINUTES, help="how long `soak-` is")
    parser.add_argument("--slowest", type=float, help="the answers a second `soak-` is a share of")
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
            for name, what, *_ in cases(closing):
                print(f"  {name:20} {what}")
        return
    if a.linux:
        programs = [(f"{path.parent.name}/{path.name}", folder, []) for program in (STORE, WEB) for _, how, folder, path in builds_of(program) if how[0] == "go"]
        settings = ("net.core.somaxconn=65535", "net.ipv4.tcp_max_syn_backlog=65535")
        sys.exit(measure.on_linux("trials/web_trouble.py", [w for w in sys.argv[1:] if w != "--linux"], programs, "web-trouble-runs", settings, files=524288, share=0.8))
    if MACOS and not a.check:
        sys.exit("measured on Linux alone, where the server and what asks it each have cores of their own: --linux")
    known = cases(a.closing)
    whole = {case[0] for case in known}
    chosen = [case for case in known if (any(case[0] == n if n in whole else case[0].startswith(n) for n in a.names) if a.names else not case[0].startswith("soak-"))]
    if not chosen:
        sys.exit("no case has such a name; --list tells them")
    most = resource.getrlimit(resource.RLIMIT_NOFILE)[1]
    with contextlib.suppress(ValueError, OSError):
        resource.setrlimit(resource.RLIMIT_NOFILE, (most if most != resource.RLIM_INFINITY else 65536, most))
    measure.build_sg()
    programs = [p for p in (STORE, WEB) if a.check or any(case[2] == p for case in chosen)]
    built = build(programs, a.only.split(",") if a.only else None)
    if a.check:
        # It takes minutes to build, so the check does without it where it is not.
        tools = next((folder for folder in (Path("/opt/load/bin"), web.OUT / "tools" / "bin") if (folder / "oha").exists()), None)
        check(built, tools)
        print("SG's servers stand all of it" + ("" if tools else ", but the floods with `oha` beside them, which is not here")
              + ("; macOS itself may leave an answer unsent after resets, so who fell here is told on Linux" if MACOS else ""))
        return
    servers, askers = web.halves()
    tools = web.tools() if any(case[3] for case in chosen) else None
    desk = Desk(with_tools=False, cores=(servers, askers))
    desk.scale, desk.minutes = a.scale, a.minutes
    desks = {False: desk}
    if tools:
        if len(askers) < 2:
            sys.exit("a flood, those who ask beside it and the server need four cores")
        desks[True] = Desk(with_tools=False, cores=(servers, askers[len(askers) // 2:]))
        desks[True].tools, desks[True].flooders = tools, askers[:len(askers) // 2]
        os.sched_setaffinity(0, askers)
    seed = a.seed if a.seed is not None else random.SystemRandom().randrange(1 << 32)
    draw = random.Random(seed)
    slowest = {}
    for case in chosen:
        if case[0].startswith("soak-"):
            words, kind = words_of(case[0], a.closing), "http" if case[2] == WEB else "resp"
            found = {} if a.slowest else {name: on(desk, path, lambda s: desk.most_of(s, kind, words), fill=words if case[2] == STORE else None) for name, path in built[case[2]].items()}
            slowest[case[0]] = a.slowest or min(found.values())
            print(f"  {case[0]}: the slowest answers {slowest[case[0]]:,.0f} a second: {', '.join(f'{b} {r:,.0f}' for b, r in found.items())}", file=sys.stderr, flush=True)
    desk.slowest_of = slowest
    taken = datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    path = measure.OUT / "web-trouble-runs" / f"web-trouble{'-closing' if a.closing else ''}-{sys.platform}-{taken}.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    result = {"cases": [case[:2] for case in chosen], "seconds": web.SECONDS, "minutes": a.minutes, "scale": a.scale, "taken": taken, "seed": seed, "closing": a.closing, "slowest": slowest,
              "cores": len(servers), **measure.machine(), "builds": {case[0]: asked_of(case, built[case[2]]) for case in chosen},
              "built": {p: {name: " ".join(str(w).replace(str(measure.ROOT) + "/", "") for w in how) for name, how, _, _ in builds_of(p, built[p])} for p in programs}, "rounds": []}
    for i in range(max(a.rounds or case[4] for case in chosen)):
        now = [case for case in chosen if i < (a.rounds or case[4])]
        seen = {}
        result["rounds"].append(seen)
        for case in draw.sample(now, len(now)):
            theirs = asked_of(case, built[case[2]])
            seen[case[0]] = {}
            for name in draw.sample(theirs, len(theirs)):
                seen[case[0]][name] = one(desks[case[3]], case, built[case[2]][name])
                print(f"  round {i + 1}: {case[0]}, {name}{': it fell' if 'fell' in seen[case[0]][name] else ''}", file=sys.stderr, flush=True)
            # Hours of numbers are not lost with the case after them.
            path.write_text(json.dumps(result, indent=1) + "\n", encoding="utf-8")
    print(f"  every number is in {path}", file=sys.stderr, flush=True)
    report(result)


if __name__ == "__main__":
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(1))
    main()
