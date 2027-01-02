#!/usr/bin/env python3
"""Three whole programs on the network, in SG, Go and Rust (choice 4634): a store that speaks a part of Redis's protocol
(`trials/server/resp`), a gateway that stands before two servers of HTTP (`trials/server/gateway`), and rooms where what one says all the
others hear (`trials/server/live`). What each answers in a second, how long its clients wait, and what that costs of the processor and of
memory. Run from the repository's root:

    python3 trials/web_programs.py                 measured, three rounds; on Linux alone, since the program and what asks it each need
                                                   cores of their own
    python3 trials/web_programs.py --linux         the same in the image `sg-server` (podman)
    python3 trials/web_programs.py store live      only the cases whose names begin so; a whole name is that case alone
    python3 trials/web_programs.py --closing       the second input of each program, when the module is closed
    python3 trials/web_programs.py --check         only that every program does what it must; on macOS too. With `--short` the cases are
                                                   left out, and those `oha` and `h2load` ask in are gone through only where the two are
    python3 trials/web_programs.py --self-test     only the reading of what the tools tell and the arithmetic of the tables
    python3 trials/web_programs.py --list          the cases, both inputs, nothing started
    python3 trials/web_programs.py --rounds 1      one round instead of three
    python3 trials/web_programs.py --slowest N     the answers a second the steady rate of the gateway is a share of, instead of finding them
    python3 trials/web_programs.py --tables FILE   the tables again from the numbers of a run, nothing measured
    SG_COMPILER=path python3 trials/web_programs.py   the same with another build of sg

It asks in the way of `web.py`: each program is started anew for each case, in an order drawn anew, and has two seconds of the same load
that do not count before the ten that do. The store and the rooms have one half of the cores (four at most) and what asks them the other.
The gateway has a quarter of them, the two servers behind it a half and what asks a quarter, so that it is the gateway that falls behind.
"""
import argparse
import concurrent.futures
import contextlib
import datetime
import gzip
import hashlib
import http.client
import http.server
import io
import json
import os
import random
import resource
import signal
import socket
import subprocess
import sys
import threading
import time
from pathlib import Path

import measure
import peers
import web
from measure import MACOS, TRIALS
from web import MB
from web_sql import quarters

HERE = TRIALS / "server"
OUT = measure.OUT / "web-programs"
# How many rooms are used, and how often one says something in each, in milliseconds.
ROOMS, EVERY = 50, 200
# The rooms each program has, and the most bytes of a message (`server/live/README.md`).
ALL_ROOMS, MOST_MESSAGE = 64, 65536
# `web.report` shows them where a case has them.
web.SHOWN = {**web.SHOWN, "heard": ("A message is heard after, the middle, ms", "{:.3f}", 1000, False), "heard99": ("99% heard within, ms", "{:.3f}", 1000, False),
             "heard999": ("99.9% heard within, ms", "{:.3f}", 1000, False), "listener": ("Processor for a message to one listener, µs", "{:.2f}", 1, False)}


# ---- the programs

FOLDERS = {"store": "resp", "gateway": "gateway", "live": "live"}


def builds_of(program, only=None):
    """(name, how it is built, the folder it is built in, the program), as `web.builds_of` gives them."""
    folder = FOLDERS[program]
    here = HERE / folder
    every = [("SG", [measure.SG, "build", here / "sg" / f"{folder}.sg", "--release", "-o", OUT / f"{program}-sg"], measure.ROOT, OUT / f"{program}-sg"),
             ("Go", ["go", "build", "-o", OUT / f"{program}-go", "."], here / "go", OUT / f"{program}-go"),
             ("Rust", ["cargo", "build", "--release", "--quiet", "--target-dir", OUT / f"cargo-{program}"], here / "rust", OUT / f"cargo-{program}/release/{folder}")]
    return [b for b in every if not only or b[0] in only]


def build(programs, only=None):
    """Program -> name -> what is run."""
    OUT.mkdir(parents=True, exist_ok=True)
    web.build_askers("asks", "load")
    with concurrent.futures.ThreadPoolExecutor() as pool:
        return dict(zip(programs, pool.map(lambda p: web.build_servers(builds_of(p, only)), programs)))


# ---- what stands behind the gateway

SMALL, MEGABYTE = web.PATTERN[:1024], web.MEGABYTE
CONF = """\
daemon off;
worker_processes {workers};
error_log {folder}/error.log warn;
pid {folder}/nginx.pid;
events {{ worker_connections 8192; }}
http {{
    access_log off;
    default_type application/octet-stream;
    sendfile on;
    open_file_cache max=100 inactive=1h;
    open_file_cache_valid 1h;
    # A connection lives for as long as the gateway keeps it.
    keepalive_timeout 1h;
    keepalive_requests 1000000000;
    server {{
        listen 127.0.0.1:{port} backlog=4096;
        root {site};
    }}
}}
"""


class Behind:
    """Two servers of the same kind: nginx, which has a file of 1 KB and one of 1 MB, or `peer.c`, which tells what a body it was sent held."""

    def __init__(self, kind, cores, name):
        self.running, self.addresses = [], []
        for i in range(2):
            theirs = cores[i::2] if cores else None
            (self.nginx if kind == "nginx" else self.peer)(i, theirs, OUT / "behind" / f"{name}-{i}")

    def start(self, command, cores, **more):
        pin = ["taskset", "-c", ",".join(map(str, cores))] if cores else []
        # In a group of its own, so that nginx and its workers fall at once.
        self.running.append(subprocess.Popen([*pin, *map(str, command)], start_new_session=True, **more))

    def nginx(self, _, cores, folder):
        folder.mkdir(parents=True, exist_ok=True)
        site = OUT / "site"
        port = web.next_port()
        (folder / "nginx.conf").write_text(CONF.format(workers=len(cores or [0, 0]), folder=folder, port=port, site=site))
        with open(folder / "early.log", "wb") as early:
            self.start([peers.build_nginx(measure.OUT / "peers", measure.run), "-p", folder, "-e", folder / "error.log", "-c", folder / "nginx.conf"], cores, stdout=early, stderr=early)
        self.addresses.append(f"127.0.0.1:{port}")
        until = time.monotonic() + 10
        while True:
            try:
                socket.create_connection(("127.0.0.1", port), timeout=1).close()
                return
            except OSError:
                if time.monotonic() > until:
                    sys.exit(f"nginx does not answer; what it says is in {folder}")
                time.sleep(0.02)

    def peer(self, _, cores, folder):
        self.start([OUT / "peer"], cores, stdout=subprocess.PIPE, text=True)
        self.addresses.append(f"127.0.0.1:{int(self.running[-1].stdout.readline())}")

    def kill(self, i):
        with contextlib.suppress(ProcessLookupError):
            os.killpg(self.running[i].pid, signal.SIGKILL)
        self.running[i].wait()

    def __enter__(self):
        return self

    def __exit__(self, *_):
        for i in range(len(self.running)):
            self.kill(i)


def make_behind(with_nginx):
    """What the two kinds need: the files, the program of `peer.c` and that of nginx."""
    site = OUT / "site"
    site.mkdir(parents=True, exist_ok=True)
    for name, held in (("small", SMALL), ("megabyte", MEGABYTE)):
        (site / name).write_bytes(held)
    measure.run([os.environ.get("CC") or "cc", "-O2", "-Wall", TRIALS / "peer.c", "-o", OUT / "peer", "-pthread"])
    if with_nginx:
        (measure.OUT / "peers").mkdir(parents=True, exist_ok=True)
        peers.build_nginx(measure.OUT / "peers", measure.run)


# ---- what asks

class Deaf:
    """Clients that ask to hear a room and never read a byte. Their connections have packets of the size a network has and not that of the
    loopback, 64 KB, which gives each a buffer of megabytes at the server that no client far away is given."""

    def __init__(self, server, rooms):
        self.sockets = []
        for room in rooms:
            s = socket.socket()
            with contextlib.suppress(OSError):
                s.setsockopt(socket.IPPROTO_TCP, socket.TCP_MAXSEG, 1448)
            s.setsockopt(socket.SOL_SOCKET, socket.SO_RCVBUF, 4096)
            s.settimeout(10)
            s.connect(("127.0.0.1", server.port))
            s.sendall(f"GET /rooms/{room} HTTP/1.1\r\nHost: localhost\r\n\r\n".encode())
            self.sockets.append(s)

    def __enter__(self):
        return self

    def __exit__(self, *_):
        for s in self.sockets:
            s.close()


class Desk(web.Desk):
    # -- the store

    def store(self, server, clients, *more, keys=10_000, value=64):
        """`load.c` puts every key in, and then asks for keys drawn at random; one in ten is written anew unless MORE says otherwise."""
        clients = self.clients(clients)
        keys = min(keys, 200) if self.small else keys
        what = ["--value", value, "--conns", clients, "--threads", min(self.threads, clients)]
        self.ask(server, [web.OUT / "load", "resp", server.address, "--fill", "--keys", keys, "--value", value, "--conns", 4, "--pipeline", 16 if value < 4096 else 4])

        def run(seconds):
            said, share = self.ask(server, [web.OUT / "load", "resp", server.address, "--keys", keys, *what, "--duration", seconds, "--warmup", 0, "--check", *more])
            seen = json.loads(said.splitlines()[-1])
            if not seen["answers"]:
                server.fail(f"answered nothing in {seconds} s")
            # A single client keeps one core busy, however many there are.
            return {"rate": seen["per_second"], "middle": seen["p50_us"], "99%": seen["p99_us"]}, seen["answers"], share * self.threads / min(self.threads, clients)
        return self.counted(server, run)

    def store_silent(self, server, clients):
        """Clients that ask once and then say nothing: what each costs, and what is left of it when they are gone."""
        clients = self.clients(clients)
        self.ask(server, [web.OUT / "load", "resp", server.address, "--conns", 1, "--threads", 1, "--duration", 0.1, "--warmup", 0])
        before, seen = server.holds(), {}
        errors = OUT / f"{server.program}.silent"
        with open(errors, "wb") as to:
            silent = subprocess.Popen(list(map(str, [web.OUT / "load", "resp", server.address, "--conns", 0, "--idle", clients, "--threads", self.threads, "--duration", self.seconds,
                                                     "--warmup", 0, "--sources", 1 if MACOS else 2])), stdout=subprocess.PIPE, stderr=to, text=True)
        late = threading.Timer(web.LIMIT, silent.kill)
        late.start()
        try:
            if not (said := silent.stdout.readline()).startswith(f"ready {clients} idle connections, 0 failed"):
                server.fail(f"did not answer {clients:,} clients once: {said}")
            time.sleep(self.seconds / 2)
            seen["each"] = (server.holds() - before) / clients
            silent.stdout.read()
            if silent.wait():
                server.fail(f"closed clients that were silent: {errors.read_text(errors='replace')[-1000:]}")
        finally:
            late.cancel()
            silent.kill()
        time.sleep(self.seconds / 2)
        return {**seen, "peak": server.holds("VmHWM"), "left": server.holds(), "share": 0}

    # -- the gateway

    def falls(self, server, behind, path, clients, streams):
        """The load of `h2load` over HTTP/2, one of the two servers behind the gateway killed in the middle of what counts. Not every request can be
        answered then, so the numbers are of those that were, and beside them how many were not."""
        clients = self.clients(clients)
        measured = []

        def run(seconds):
            told_in = OUT / f"{server.program}.h2load"
            told_in.unlink(missing_ok=True)
            measured.append(seconds)
            fall = threading.Timer(seconds / 2, behind.kill, [0]) if len(measured) == 2 else None
            if fall:
                fall.start()
            try:
                _, share = self.ask(server, [self.tools / "h2load", "-m", streams, "-c", clients, "-t", min(self.threads, clients), "-D", f"{round(seconds * 1000)}ms",
                                             f"--output-file={told_in}", f"http://{server.address}{path}"])
            finally:
                if fall:
                    fall.join()
            served, unserved, rate = served_of(told_in.read_text())
            if not served or (unserved and not fall):
                server.fail(f"left {unserved} requests of h2load without their answer, and answered {served}")
            return {"rate": rate, "unserved": unserved}, served, share
        return self.counted(server, run)

    # -- the rooms

    def rooms(self, server, clients, text=b"", deaf=0):
        """Listeners in ROOMS rooms, and a message in each room every EVERY milliseconds, timed from when it was due to when a listener has it.
        One that does not come to a listener, or comes twice or out of its order, ends the run."""
        clients, rooms = min(clients, 100) if self.small else clients, ROOMS
        words = [web.asked(f"live-{len(text)}-{room}", "GET", f"/rooms/{room}", 200, text + b"\n\n") for room in range(rooms)]
        spent = []

        def ready():
            time.sleep(self.warm)
            spent.append((server.used(), time.monotonic()))
            time.sleep(self.seconds)
            spent.append((server.used(), time.monotonic()))
        with Deaf(server, range(deaf)):
            said, share = self.ask(server, [web.OUT / "asks", server.address, *(w for word in words for w in ("--ask", word)), "--events", EVERY, "--tell", "--conns", clients,
                                            "--threads", self.threads, "--duration", self.seconds, "--warmup", self.warm], ready)
        seen = json.loads(said.splitlines()[-1])
        a_second = (spent[1][0] - spent[0][0]) / (spent[1][1] - spent[0][1])
        return {"heard": seen["p50_us"], "heard99": seen["p99_us"], "heard999": seen["p999_us"], "listener": a_second * 1e6 / (clients * 1000 / EVERY),
                "peak": server.holds("VmHWM"), "share": share}


def served_of(text):
    """(whole answers of 2xx, requests that had none, whole answers of 2xx a second) of what `h2load` wrote. Its `failed` holds the answers of 4xx and 5xx
    and those that were cut (`errored`); its status codes count a cut answer as what its head said, and its rate every answer that was not cut."""
    seen = json.loads(text)["measurements"]
    requests = seen["requests"]
    return requests["succeeded"], requests["failed"], seen["request_per_second"] * requests["succeeded"] / ((requests["done"] - requests["errored"]) or 1)


# ---- the cases. Each is (its name, what it is, the kind of server behind it, whether it needs `h2load` and `oha`, what is done to it).

def uploads(behind):
    """Bodies of 1 MB, each with what `peer.c` answers when it is asked without a gateway."""
    draw, words = random.Random(web.SEED), []
    host, port = behind.addresses[0].split(":")
    client = http.client.HTTPConnection(host, int(port), timeout=10)
    for number in range(4):
        body = draw.randbytes(MB)
        client.request("POST", "/sink", body)
        words.append(web.asked(f"gateway-upload-{number}", "POST", "/sink", 200, client.getresponse().read(), body=body))
    client.close()
    return words


def cases(closing):
    """The first inputs, or the second, which nothing is mended against (choice 4057)."""
    if closing:
        hot = lambda *more: lambda d, s, b: d.store(s, 200, "--sets", 50, "--keys", 2 if d.small else 100, *more, value=1024)
        return [
            ("store-hot", "Values of 1 KB, half of them written anew, all of them of one key in a hundred, 200 clients", None, False, hot()),
            ("store-hot-pipeline", "The same with 16 commands on their way on each", None, False, hot("--pipeline", 16)),
            ("gateway-falls", "1 MB back over HTTP/2, 8 clients with 10 requests at once, and one of the two servers behind is killed halfway", "nginx", True,
             lambda d, s, b: d.falls(s, b, "/megabyte", 8, 10)),
            ("live-deaf", f"5,000 listeners in {ROOMS} rooms, messages of 4 KB, and in each room one who never reads", None, False,
             lambda d, s, b: d.rooms(s, 5000, b" " + web.PATTERN[:4096], deaf=ROOMS)),
        ]
    return [
        *[(f"store-{n}", f"Values of 64 bytes, one in ten written anew, {n:,} client{'s' if n > 1 else ''}", None, False, lambda d, s, b, n=n: d.store(s, n)) for n in (1, 50, 1000)],
        ("store-pipeline", "The same, 50 clients with 16 commands on their way on each", None, False, lambda d, s, b: d.store(s, 50, "--pipeline", 16)),
        ("store-4k", "Values of 4 KB, 50 clients", None, False, lambda d, s, b: d.store(s, 50, value=4096)),
        ("store-64k", "Values of 64 KB, 50 clients", None, False, lambda d, s, b: d.store(s, 50, keys=1000, value=65536)),
        ("store-idle", "10,000 silent clients", None, False, lambda d, s, b: d.store_silent(s, 10_000)),
        ("gateway-small", "1 KB back, 50 clients", "nginx", True, lambda d, s, b: d.most(s, "/small", 50)),
        ("gateway-rate", "1 KB back, 40% of what the slowest answers, 100 clients", "nginx", True, lambda d, s, b: d.steady(s, "/small", d.slowest * 0.4, 100)),
        ("gateway-upload", "1 MB sent, 8 clients", "peer", False, lambda d, s, b: d.turns(s, uploads(b), 8)),
        ("live", f"5,000 listeners in {ROOMS} rooms, a message in each every {EVERY} ms", None, False, lambda d, s, b: d.rooms(s, 5000)),
    ]


def program_of(case):
    return case[0].split("-")[0]


def one(desk, case, path):
    _, _, kind, _, drive = case
    if desk.askers:
        # The gateway and the others share the cores in two ways.
        os.sched_setaffinity(0, desk.askers)
    with contextlib.ExitStack() as last:
        behind = last.enter_context(Behind(kind, desk.behind, Path(path).name)) if kind else None
        args = [*(["--http2"] if case[0] == "gateway-falls" else []), *behind.addresses] if behind else []
        with web.Server(path, desk.servers, *args) as server:
            return drive(desk, server, behind)


# ---- the check

def hold_store(server):
    """What a client may send and `load.c` does not: every command with every answer, a command that comes a byte at a time, and what is no command."""
    command = lambda *parts: b"*%d\r\n%s" % (len(parts), b"".join(b"$%d\r\n%s\r\n" % (len(p), p) for p in parts))
    unknown = b"-ERR unknown command or wrong number of arguments\r\n"
    talk = [(command(b"PING"), b"+PONG\r\n"), (command(b"get", b"a"), b"$-1\r\n"), (command(b"SET", b"a", b"one"), b"+OK\r\n"), (command(b"GeT", b"a"), b"$3\r\none\r\n"),
            (command(b"SET", b"a", b"longer"), b"+OK\r\n"), (command(b"GET", b"a"), b"$6\r\nlonger\r\n"), (command(b"SET", b"a", b""), b"+OK\r\n"), (command(b"GET", b"a"), b"$0\r\n\r\n"),
            (command(b"SET", b"b", b"\r\n\x00\xff"), b"+OK\r\n"), (command(b"GET", b"b"), b"$4\r\n\r\n\x00\xff\r\n"), (command(b"DEL", b"a", b"b", b"c"), b":2\r\n"),
            (command(b"GET", b"a"), b"$-1\r\n"), (command(b"GET"), unknown), (command(b"HELLO", b"3"), unknown), (command(b"SET", b"big", bytes(MB)), b"+OK\r\n"),
            (command(b"GET", b"big"), b"$1048576\r\n" + bytes(MB) + b"\r\n")]
    with socket.create_connection(("127.0.0.1", server.port), timeout=10) as s, s.makefile("rb") as came:
        for asked, wanted in talk:
            s.sendall(asked)
            if (got := came.read(len(wanted))) != wanted:
                server.fail(f"answers {asked[:60]} with {got[:60]}")
        for byte in command(b"SET", b"slow", b"value") + command(b"GET", b"slow"):
            s.sendall(bytes([byte]))
        if (got := came.read(16)) != b"+OK\r\n$5\r\nvalue\r\n":
            server.fail(f"answers a command that comes a byte at a time with {got}")
        # From 128 KB on a value is sent from where it lies (choice 4721): on both sides of that, one in the place of the other, and gone.
        held = lambda value: b"$%d\r\n%s\r\n" % (len(value), value)
        kinds = [bytes(97 + (at + size) % 26 for at in range(size)) for size in (131071, 131072, 131073, 5, 262144, 262144, 131071, MB)]
        for value in kinds:
            s.sendall(command(b"SET", b"kind", value) + command(b"GET", b"kind"))
            if (got := came.read(5 + len(held(value)))) != b"+OK\r\n" + held(value):
                server.fail(f"answers a value of {len(value)} bytes with {got[:60]}")
        s.sendall(command(b"DEL", b"kind") + command(b"GET", b"kind"))
        if (got := came.read(9)) != b":1\r\n$-1\r\n":
            server.fail(f"answers a value of 1 MB that was taken out with {got}")
        # Many at once, whose answers come in their order.
        s.sendall(command(b"SET", b"large", kinds[4]) + command(b"SET", b"small", kinds[3]))
        asked = [(b"large", kinds[4]), (b"small", kinds[3]), (b"large", kinds[4]), (b"large", kinds[4]), (b"none", None), (b"small", kinds[3])] * 5
        s.sendall(b"".join(command(b"PING") + command(b"GET", key) for key, _ in asked))
        wanted = b"+OK\r\n+OK\r\n" + b"".join(b"+PONG\r\n" + (b"$-1\r\n" if value is None else held(value)) for _, value in asked)
        if (got := came.read(len(wanted))) != wanted:
            server.fail("does not answer large and small values in the order they were asked for")
        # More answers than are gathered before they are sent: the commands behind them are answered with no further byte from the client.
        s.sendall(command(b"SET", b"page", kinds[6][:5000]) + command(b"GET", b"page") * 60 + command(b"PING"))
        wanted = b"+OK\r\n" + held(kinds[6][:5000]) * 60 + b"+PONG\r\n"
        if (got := came.read(len(wanted))) != wanted:
            server.fail("does not answer 300 KB of small values in the order they were asked for")
        # A value written anew, as long and shorter, while a client has asked for it many times and reads slowly: each answer is one value, whole.
        letters = (b"a" * MB, b"b" * MB, b"c" * 5, b"d" * MB, b"e" * 200_000)
        s.sendall(command(b"SET", b"anew", letters[0]))
        came.read(5)
        with socket.create_connection(("127.0.0.1", server.port), timeout=10) as slow, slow.makefile("rb") as told:
            slow.sendall(command(b"GET", b"anew") * 12)
            for turn in range(12):
                size = int(told.readline()[1:])
                s.sendall(command(b"SET", b"anew", letters[turn % len(letters)]))
                came.read(5)
                if (got := told.read(size)) not in letters or told.read(2) != b"\r\n":
                    server.fail(f"answers a value that is written anew with {size} bytes that are not one value")
    for broken in (b"PING\r\n", b"*0\r\n", b"*1025\r\n", b"*1\r\n+PING\r\n", b"*1\r\n$1048577\r\n", b"*1\r\n$4\r\nPINGxx", b"*1\r\n$-1\r\n", b"*x\r\n"):
        with socket.create_connection(("127.0.0.1", server.port), timeout=10) as s, s.makefile("rb") as came:
            s.sendall(command(b"PING") + broken)
            if (got := came.read()) != b"+PONG\r\n-ERR Protocol error\r\n":
                server.fail(f"answers {broken} with {got}, and is to close the connection with an error of the protocol")


class Witness(http.server.ThreadingHTTPServer):
    """A server behind the gateway that tells what it was asked, and answers in the ways a gateway may get wrong."""
    daemon_threads = True

    def __init__(self, port=0):
        self.connections, self.whole, self.broken = 0, [], []
        super().__init__(("127.0.0.1", port), Told)
        self.address = "127.0.0.1:%d" % self.server_address[1]
        self.open = set()
        threading.Thread(target=self.serve_forever, kwargs={"poll_interval": 0.02}, daemon=True).start()

    def process_request(self, request, client_address):
        self.connections += 1
        self.open.add(request)
        super().process_request(request, client_address)

    def fall(self):
        self.shutdown()
        self.server_close()
        for s in self.open:
            with contextlib.suppress(OSError):
                s.shutdown(socket.SHUT_RDWR)

    def handle_error(self, *_):
        pass


class Told(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, *_):
        pass

    def body(self):
        """The body, or None when it ended before its end."""
        if self.headers["transfer-encoding"] != "chunked":
            size = int(self.headers["content-length"] or 0)
            held = self.rfile.read(size)
            return held if len(held) == size else None
        held = b""
        while True:
            line = self.rfile.readline()
            if not line.endswith(b"\r\n"):
                return None
            if (size := int(line, 16)) == 0:
                return held if self.rfile.readline() == b"\r\n" else None
            piece = self.rfile.read(size + 2)
            if len(piece) != size + 2:
                return None
            held += piece[:-2]

    def answer(self, status, body=b"", **headers):
        self.send_response(status)
        for name, value in headers.items():
            self.send_header(name.replace("_", "-"), value)
        if status not in (204, 304) and not {"Transfer_Encoding", "Content_Length"} & set(headers):
            self.send_header("Content-Length", len(body))
        self.end_headers()
        if self.command != "HEAD":
            self.wfile.write(body)

    def do(self):
        path = self.path.split("?")[0]
        held = self.body()
        if held is None:
            self.server.broken.append(self.path)
            self.close_connection = True
            return
        self.server.whole.append(self.path)
        if path == "/seen":
            told = {"method": self.command, "path": self.path, "headers": [[k.lower(), v] for k, v in self.headers.items()], "size": len(held), "sha256": hashlib.sha256(held).hexdigest()}
            self.answer(200, json.dumps(told).encode(), Content_Type="application/json", X_Two="a", x_two="b")
        elif path == "/moved":
            self.answer(302, b"", Location="/seen")
        elif path == "/packed":
            self.answer(200, gzip.compress(SMALL, mtime=0), Content_Type="text/plain", Content_Encoding="gzip")
        elif path == "/hops":
            self.answer(200, b"hops", Connection="keep-alive, x-private", X_Private="1", Keep_Alive="timeout=5", Proxy_Authenticate="Basic", X_Kept="1")
        elif path == "/none":
            self.answer(204)
        elif path == "/same":
            self.answer(304, ETag='"1"')
        elif path == "/failed":
            self.answer(503, b"not now", Retry_After="1")
        elif path == "/chunks":
            self.answer(200, b"400\r\n" + SMALL + b"\r\n" + b"3\r\nend\r\n0\r\n\r\n", Transfer_Encoding="chunked")
        elif path in ("/cut", "/cut-chunks"):
            self.close_connection = True
            if path == "/cut":
                self.answer(200, bytes(50_000), Content_Length="100000")
            else:
                self.answer(200, b"c350\r\n" + bytes(50_000) + b"\r\n", Transfer_Encoding="chunked")
        else:
            self.answer(404, b"no such path")

    do_GET = do_POST = do_HEAD = do_PUT = do_DELETE = do


def hold_gateway(name, path):
    """What a gateway may get wrong and a load does not see: which headers it gives on, how a body goes both ways, what becomes of an answer or a body
    that is cut, and what it does when those behind it fall and come back."""
    first, second = Witness(), Witness()
    with web.Server(path, None, first.address, second.address) as server:
        client = http.client.HTTPConnection("127.0.0.1", server.port, timeout=10)

        def ask(what, method="GET", body=None, headers=()):
            client.putrequest(method, what, skip_accept_encoding=True)
            chunked = body is not None and not isinstance(body, bytes)
            for k, v in [*headers, *([("Transfer-Encoding", "chunked")] if chunked else [("Content-Length", str(len(body)))] if body is not None else [])]:
                client.putheader(k, v)
            client.endheaders(body, encode_chunked=chunked)
            answer = client.getresponse()
            return answer, answer.read()

        def must(what, seen, wanted):
            if seen != wanted:
                server.fail(f"{what}: {str(seen)[:400]}, and it is to be {str(wanted)[:400]}")

        answer, said = ask("/seen?q=1%20x&r=%2F", headers=[("X-Test", "a"), ("X-Test", "b"), ("Cookie", "k=v"), ("Accept", "text/html"), ("Connection", "keep-alive, X-Private"), ("X-Private", "1"),
                                                         ("Keep-Alive", "timeout=5"), ("Proxy-Connection", "keep-alive"), ("X-Forwarded-For", "203.0.113.9"),
                                                         ("X-Forwarded-Proto", "https"), ("Forwarded", "for=203.0.113.9")])
        told = json.loads(said)
        headers = {}
        for k, v in told["headers"]:
            headers.setdefault(k, []).append(v)
        must("the request behind it", (told["method"], told["path"], told["size"]), ("GET", "/seen?q=1%20x&r=%2F", 0))
        must("the host behind it", headers["host"][0] in (first.address, second.address), True)
        must("what the client said", [", ".join(headers.get(k, [])) for k in ("x-test", "cookie", "accept")], ["a, b", "k=v", "text/html"])
        must("what is told of the client", [headers.get(k) for k in ("x-forwarded-for", "x-forwarded-host", "x-forwarded-proto")], [["127.0.0.1"], [f"127.0.0.1:{server.port}"], ["http"]])
        must("what is for one connection alone", [k for k in headers if k in ("x-private", "keep-alive", "proxy-connection", "forwarded", "transfer-encoding", "content-length")], [])
        must("the answer", (answer.status, answer.headers["content-type"], answer.headers.get_all("x-two"), answer.headers.get_all("via"), len(answer.headers.get_all("date"))),
             (200, "application/json", ["a", "b"], ["1.1 gateway"], 1))
        for size in (0, 1, 3 * MB):
            held = random.Random(size).randbytes(size)
            for method, body in (("POST", held), ("PUT", iter([held[i:i + 100_000] for i in range(0, size, 100_000)]))):
                told = json.loads(ask("/seen", method, body)[1])
                must(f"a body of {size} bytes, {method}", (told["method"], told["size"], told["sha256"]), (method, size, hashlib.sha256(held).hexdigest()))
        must("a HEAD", ((answer := ask("/seen", "HEAD")[0]).status, int(answer.headers["content-length"]) > 100), (200, True))
        for what, status, wanted, header in (("/moved", 302, b"", ("location", "/seen")), ("/packed", 200, gzip.compress(SMALL, mtime=0), ("content-encoding", "gzip")), ("/none", 204, b"", None),
                                             ("/same", 304, b"", ("etag", '"1"')), ("/failed", 503, b"not now", ("retry-after", "1")), ("/chunks", 200, SMALL + b"end", None),
                                             ("/hops", 200, b"hops", ("x-kept", "1")), ("/nowhere", 404, b"no such path", None)):
            answer, said = ask(what)
            must(what, (answer.status, said, answer.headers[header[0]] if header else None), (status, wanted, header[1] if header else None))
            must(f"{what}, what is for one connection alone", [k for k in ("x-private", "proxy-authenticate") if k in answer.headers], [])
        for _ in range(40):
            must("/seen", ask("/seen")[0].status, 200)
        must("both servers are asked, and their connections kept", (min(len(first.whole), len(second.whole)) > 10, max(first.connections, second.connections) < 8), (True, True))
        # An answer that was cut is not to look whole.
        for what in ("/cut", "/cut-chunks"):
            try:
                _, said = ask(what)
                server.fail(f"{what}: an answer that was cut is given on as a whole one of {len(said):,} bytes")
            except (http.client.HTTPException, OSError):
                client.close()
        # And neither is a body.
        for head in (b"Content-Length: 200000", b"Transfer-Encoding: chunked"):
            with socket.create_connection(("127.0.0.1", server.port), timeout=10) as s:
                s.sendall(b"POST /half HTTP/1.1\r\nHost: localhost\r\n" + head + b"\r\n\r\n" + (b"186a0\r\n" if b"chunked" in head else b"") + bytes(100_000) + (b"\r\n" if b"chunked" in head else b""))
                time.sleep(0.2)
        until = time.monotonic() + 5
        while len(first.broken) + len(second.broken) < 2 and time.monotonic() < until:
            time.sleep(0.02)
        must("the bodies cut by their client", ([w.whole.count("/half") for w in (first, second)], len(first.broken) + len(second.broken)), ([0, 0], 2))
        # One falls: every request that has no body is answered by the other.
        address = first.address
        first.fall()
        for _ in range(20):
            must("a request while one server is gone", ask("/seen")[0].status, 200)
        second.fall()
        must("a request while both are gone", [ask("/seen")[0].status for _ in range(3)], [502] * 3)
        must("a body while both are gone", ask("/seen", "POST", b"x" * 1000)[0].status, 502)
        # A server may answer before the body has come and then close the connection without saying so, as hyper does: the next request goes on a new one.
        client.close()
        first = Witness(int(address.split(":")[1]))
        until = time.monotonic() + 5
        while (status := ask("/seen")[0].status) != 200 and time.monotonic() < until:
            time.sleep(0.05)
        must("a request once one is back", status, 200)
        client.close()
        over_http2(path, first, hold=must)
        first.fall()
    print(f"  the gateway in {name} does what it must", file=sys.stderr, flush=True)


def over_http2(path, behind, hold):
    """The same gateway with HTTP/2 before it: a request, a body, and an answer that is cut."""
    with web.Server(path, None, "--http2", behind.address) as server:
        came = OUT / f"{server.program}.came"

        def ask(what, *more):
            done = subprocess.run(["curl", "-sS", "--http2-prior-knowledge", "--max-time", "10", "-o", came, "-w", "%{http_version} %{http_code}", *more,
                                   f"http://127.0.0.1:{server.port}{what}"], capture_output=True, text=True)
            return done.returncode, done.stdout
        hold("a request over HTTP/2", ask("/seen?a=1", "-H", "X-Test: a"), (0, "2 200"))
        told = json.loads(came.read_bytes())
        headers = dict(map(tuple, told["headers"]))
        hold("the request behind it", (told["path"], [headers.get(k) for k in ("x-test", "x-forwarded-for", "x-forwarded-host", "x-forwarded-proto")]),
             ("/seen?a=1", ["a", "127.0.0.1", f"127.0.0.1:{server.port}", "http"]))
        sent = OUT / f"{server.program}.sent"
        sent.write_bytes(held := random.Random(7).randbytes(MB))
        hold("a body over HTTP/2", ask("/seen", "--data-binary", f"@{sent}"), (0, "2 200"))
        hold("the body behind it", json.loads(came.read_bytes())["sha256"], hashlib.sha256(held).hexdigest())
        for what in ("/cut", "/cut-chunks"):
            hold(f"{what} over HTTP/2 looks whole", ask(what)[0] == 0, False)
        hold("a request after them", ask("/packed")[1], "2 200")


def hold_live(server):
    """Who is in a room hears all that is said there and nothing else, once and in order; who falls behind is let go, and nobody waits for them."""
    def join(room, **options):
        s = socket.socket()
        if options.get("deaf"):
            s.setsockopt(socket.SOL_SOCKET, socket.SO_RCVBUF, 4096)
        s.settimeout(20)
        s.connect(("127.0.0.1", server.port))
        s.sendall(f"GET /rooms/{room} HTTP/1.1\r\nHost: localhost\r\n\r\n".encode())
        return s

    def head(s):
        """The answer has begun, so the client is in the room."""
        answer = http.client.HTTPResponse(s, method="GET")
        answer.begin()
        if (answer.status, answer.headers["content-type"], answer.headers["cache-control"]) != (200, "text/event-stream", "no-cache"):
            server.fail(f"answers who joins a room with {answer.status} {dict(answer.headers)}")
        return answer

    client = http.client.HTTPConnection("127.0.0.1", server.port, timeout=10)

    def say(room, message, status=(204,)):
        client.request("POST", f"/rooms/{room}", message)
        answer = client.getresponse()
        answer.read()
        if answer.status not in status:
            server.fail(f"answers a message of {len(message):,} bytes to room {room} with {answer.status} and not {status[0]}")
        if answer.headers["connection"] == "close":
            client.close()

    def hear(answer, wanted):
        if (got := answer.read(len(wanted))) != wanted:
            server.fail(f"tells a listener {got[:80]} and not {wanted[:80]}")

    say(3, b"nobody is here")
    sockets = [join(room) for room in (3, 3, 3, 4)]
    listeners = [head(s) for s in sockets]
    for message, event in ((b"one", b"data: one\n\n"), (b"two\nlines", b"data: two\ndata: lines\n\n"), ("ünlü".encode(), "data: ünlü\n\n".encode()), (bytes([97]) * MOST_MESSAGE, b"data: " + bytes([97]) * MOST_MESSAGE + b"\n\n")):
        say(3, message)
        for listener in listeners[:3]:
            hear(listener, event)
    say(4, b"four")
    hear(listeners[3], b"data: four\n\n")
    for room in (ALL_ROOMS, -1, "x", ""):
        # axum says 400 of what is no number.
        say(room, b"", (404, 400))
    say(3, bytes(MOST_MESSAGE + 1), (413,))
    # A listener who takes nothing, while more is said than all the buffers between hold.
    deaf = join(5, deaf=True)
    sockets.append(quick := join(5))
    beside = head(quick)
    time.sleep(0.2)
    many = [b"%06d" % i + bytes([98]) * 60_000 for i in range(400)]
    with concurrent.futures.ThreadPoolExecutor(1) as pool:
        heard = pool.submit(lambda: [hear(beside, b"data: " + message + b"\n\n") for message in many])
        for message in many:
            say(5, message)
            # The one who listens is given the time to.
            time.sleep(0.002)
        heard.result()
    got, whole = b"", b"".join(b"data: " + message + b"\n\n" for message in many)
    listener = head(deaf)
    ended = False
    try:
        while piece := listener.read1(MB):
            got += piece
        ended = True
    except (http.client.HTTPException, OSError):
        pass
    if ended or len(got) >= len(whole) or not whole.startswith(got):
        why = ", as if that were all" if ended else ", not those that were said" if not whole.startswith(got) else ""
        server.fail(f"gives one who fell behind {len(got):,} bytes of {len(whole):,}{why}")
    for s in (*sockets, deaf):
        s.close()
    client.close()


def check(built, short, tools):
    desks = [desk_of(p, seconds=0.5, warm=0.2, small=True, tools=tools) for p in FOLDERS]

    def of_store(name, path):
        with web.Server(path, None) as server:
            hold_store(server)
        print(f"  the store in {name} does what it must", file=sys.stderr, flush=True)

    def of_live(name, path):
        with web.Server(path, None) as server:
            hold_live(server)
        print(f"  the rooms in {name} do what they must", file=sys.stderr, flush=True)

    holds = {"store": of_store, "gateway": hold_gateway, "live": of_live}

    def all_of(program, name, path):
        try:
            of_one(program, name, path)
        except Exception as why:
            sys.exit(f"  {program} in {name}: {why!r}")

    def of_one(program, name, path):
        holds[program](name, path)
        left = []
        desk = desks[list(FOLDERS).index(program)]
        for case in [] if short else [*cases(False), *cases(True)]:
            if program_of(case) != program:
                continue
            if case[3] and not tools:
                left.append(case[0])
                continue
            one(desk, case, path)
        if not short:
            print(f"  {program} in {name} has gone through its cases{', but for ' + ', '.join(left) + ', which need h2load and oha' if left else ''}", file=sys.stderr, flush=True)

    with concurrent.futures.ThreadPoolExecutor() as pool:
        wrong = [why for why in (each.exception() for each in [pool.submit(all_of, program, *each) for program, theirs in built.items() for each in theirs.items()]) if why]
    if wrong:
        sys.exit("\n".join(map(str, wrong)))


# ---- the desks

CORES = {}


def desk_of(program, tools=None, **more):
    """The gateway has two servers behind it, which take cores of their own."""
    if not CORES:
        # Before the first desk, which takes this program to the cores of what asks.
        whole = quarters()
        CORES.update({"gateway": whole} if MACOS else {"gateway": whole, "others": web.halves()})
    if MACOS:
        desk = Desk(with_tools=False, **more)
        desk.behind = None
    elif program == "gateway":
        servers, behind, askers = CORES["gateway"]
        desk = Desk(with_tools=False, cores=(servers, askers), **more)
        desk.behind = behind
    else:
        desk = Desk(with_tools=False, cores=CORES["others"], **more)
        desk.behind = None
    desk.tools = tools
    desk.slowest = 1000
    return desk


# ---- the tables

def report(result):
    for program in FOLDERS:
        theirs = [case for case in result["cases"] if case[0].split("-")[0] == program]
        if theirs:
            behind = result["behind"]
            web.report({**result, "cases": theirs, "builds": list(result["builds"][program]), "cores": result["cores"][program], "slowest": result["slowest"] if program == "gateway" else None},
                       f", and the two servers behind it on {behind}" if program == "gateway" else "")


def self_test():
    # What h2load 1.72.0 wrote of a server that answered 700 times with 200 and 200 times with 502, and cut 100 answers halfway.
    told = {"duration": 0.018908, "request_per_second": 47598.8999, "requests": {"total": 1000, "started": 1000, "done": 1000, "succeeded": 700, "failed": 300, "errored": 100, "timeout": 0},
            "status_codes": {"2xx": 800, "3xx": 0, "4xx": 0, "5xx": 200}}
    served, unserved, rate = served_of(json.dumps({"measurements": told}))
    assert (served, unserved) == (700, 300) and abs(rate - 700 / told["duration"]) < 1, (served, unserved, rate)
    for closing in (False, True):
        names = [case[0] for case in cases(closing)]
        assert len(names) == len(set(names)) and {program_of(case) for case in cases(closing)} == set(FOLDERS), names
    run = lambda rate, **more: {"rate": rate, "processor": 20.0, "peak": 10 * MB, "share": 0.5, **more}
    heard = lambda us: {"heard": us, "heard99": 2 * us, "heard999": 3 * us, "listener": 4.0, "peak": 20 * MB, "share": 0.5}
    result = {"builds": {"store": {"SG": "", "Go": ""}, "gateway": {"SG": "", "Go": ""}, "live": {"SG": "", "Go": ""}}, "cores": {"store": 4, "gateway": 2, "live": 4}, "behind": 4,
              "seconds": 10, "slowest": 5000.0, "machine": {"system": "Linux", "architecture": "arm64"},
              "cases": [("store-50", "Values of 64 bytes"), ("gateway-falls", "One falls"), ("live", "Rooms")],
              "rounds": [{"store-50": {"SG": run(100.0), "Go": run(200.0)}, "gateway-falls": {"SG": run(100.0, unserved=12), "Go": run(100.0, unserved=6)}, "live": {"SG": heard(500.0), "Go": heard(1000.0)}}]}
    with contextlib.redirect_stdout(io.StringIO()) as written:
        report(result)
    for line in ("| Answers a second | 100 | 200 | **2.00** (Go) |", "| Requests not served | 12 | 6 | **2.00** (Go) |", "| A message is heard after, the middle, ms | 0.500 | 1.000 | 0.50 (Go) |",
                 "the server on 2 cores and what asks it on as many, and the two servers behind it on 4", "the server on 4 cores and what asks it on as many, 10 s each"):
        assert line in written.getvalue(), written.getvalue()
    print("what the tools tell is read, and the arithmetic of the tables holds")


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("names", nargs="*", metavar="CASE", help="only the cases whose names begin so; a whole name is that case alone")
    parser.add_argument("--linux", action="store_true", help="on Linux, in the image `sg-server`")
    parser.add_argument("--closing", action="store_true", help="the second input in place of the first")
    parser.add_argument("--check", action="store_true", help="only that every program does what it must")
    parser.add_argument("--short", action="store_true", help="with --check: without the cases")
    parser.add_argument("--self-test", action="store_true", help="only the reading and the arithmetic")
    parser.add_argument("--list", action="store_true", help="the cases, nothing started")
    parser.add_argument("--only", default="", help="only these builds, with commas between them")
    parser.add_argument("--rounds", type=int, default=3)
    parser.add_argument("--slowest", type=float, help="the answers a second the steady rate of the gateway is a share of")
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
                print(f"  {name:18} {what}")
        return
    if a.linux:
        programs = [(f"web-programs/{Path(path).name}", folder, []) for program in FOLDERS for _, how, folder, path in builds_of(program) if how[0] == "go"]
        settings = ("net.core.somaxconn=65535", "net.ipv4.tcp_max_syn_backlog=65535")
        sys.exit(measure.on_linux("trials/web_programs.py", [w for w in sys.argv[1:] if w != "--linux"], programs, "web-programs-runs", settings, files=65536, share=0.8))
    if MACOS and not a.check:
        sys.exit("measured on Linux alone, where the program and what asks it each have cores of their own: --linux")
    known = cases(a.closing)
    whole = {case[0] for case in known}
    begins = lambda case: not a.names or any(case[0] == n if n in whole else case[0].startswith(n) for n in a.names)
    chosen = [case for case in known if begins(case)]
    if not chosen:
        sys.exit("no case has such a name; --list tells them")
    most = resource.getrlimit(resource.RLIMIT_NOFILE)[1]
    with contextlib.suppress(ValueError, OSError):
        resource.setrlimit(resource.RLIMIT_NOFILE, (most if most != resource.RLIM_INFINITY else 65536, most))
    measure.build_sg()
    programs = [p for p in FOLDERS if a.check and not a.names or any(program_of(case) == p for case in chosen)]
    built = build(programs, a.only.split(",") if a.only else None)
    if a.check:
        # They take minutes to build, so the check does without them where they are not.
        tools = next((folder for folder in (Path("/opt/load/bin"), web.OUT / "tools" / "bin") if (folder / "h2load").exists() and (folder / "oha").exists()), None)
        if not a.short:
            make_behind(with_nginx=tools)
        check(built, a.short, tools)
        print("every program does what it must")
        return
    tools = web.tools() if any(case[3] for case in chosen) else None
    if "gateway" in programs:
        make_behind(with_nginx=True)
    desks = {p: desk_of(p, tools=tools) for p in programs}
    seed = a.seed if a.seed is not None else random.SystemRandom().randrange(1 << 32)
    draw = random.Random(seed)
    slowest = a.slowest
    if not slowest and any(case[0] == "gateway-rate" for case in chosen):
        small = next(case for case in cases(False) if case[0] == "gateway-small")
        found = {name: one(desks["gateway"], small, path)["rate"] for name, path in built["gateway"].items()}
        slowest = min(found.values())
        print(f"  the slowest gateway answers {slowest:,.0f} a second: {', '.join(f'{b} {r:,.0f}' for b, r in found.items())}", file=sys.stderr, flush=True)
    if slowest:
        desks["gateway"].slowest = slowest
    taken = datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    rounds = []
    for i in range(a.rounds):
        seen = {}
        for case in draw.sample(chosen, len(chosen)):
            theirs = list(built[program_of(case)].items())
            seen[case[0]] = {name: one(desks[program_of(case)], case, path) for name, path in draw.sample(theirs, len(theirs))}
            print(f"  round {i + 1} of {a.rounds}: {case[0]}", file=sys.stderr, flush=True)
        rounds.append(seen)
    result = {"cases": [case[:2] for case in chosen], "seconds": web.SECONDS, "taken": taken, "seed": seed, "closing": a.closing, "slowest": slowest,
              "cores": {p: len(desks[p].servers) for p in programs}, "behind": len(CORES["gateway"][1]), **measure.machine(),
              "builds": {p: {name: " ".join(str(w).replace(str(measure.ROOT) + "/", "") for w in how) for name, how, _, _ in builds_of(p, built[p])} for p in programs}, "rounds": rounds}
    path = measure.OUT / "web-programs-runs" / f"web-programs{'-closing' if a.closing else ''}-{sys.platform}-{taken}.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(result, indent=1) + "\n", encoding="utf-8")
    print(f"  every number is in {path}", file=sys.stderr, flush=True)
    report(result)


if __name__ == "__main__":
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(1))
    main()
