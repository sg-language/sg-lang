#!/usr/bin/env python3
"""What a server of HTTP/1.1 answers in a second, how long it lets its clients wait, and what that costs of the processor
and of memory (choice 4409); and the same of HTTP/2, in the cases whose names begin with `http2-` (choice 4500). The servers are
those of `trials/server/web`, one program for each library: SG's `HttpServer`, Go's `net/http` and `fasthttp`, Rust's hyper and
actix-web. Run from the repository's root:

    python3 trials/web.py                 measured, three rounds; on Linux alone, since the server and its load each need
                                          cores of their own
    python3 trials/web.py --linux         the same in the image `sg-server` (podman)
    python3 trials/web.py ping json       only the cases whose names begin so; a whole name is that case alone
    python3 trials/web.py --closing       the second input of each case, when the module is closed
    python3 trials/web.py --check         only that every server answers what it must, byte for byte, and agrees on the
                                          same TLS with each tool (choice 4545); on macOS too
    python3 trials/web.py --self-test     only the reading of what the tools tell and the arithmetic of the tables
    python3 trials/web.py --list          the cases, both inputs, nothing started
    python3 trials/web.py --rounds 1      one round instead of three
    python3 trials/web.py --slowest N     the answers a second the steady rates are shares of, instead of finding them
                                          (`--slowest-http2` for those of HTTP/2)
    python3 trials/web.py --tables FILE   the tables again from the numbers of a run, nothing measured
    SG_COMPILER=path python3 trials/web.py   the same with another build of sg

In a round every server is started anew for each case, in an order drawn anew, and has two seconds of the same load that do
not count before the ten that do. It has one half of the cores (four at most) and what asks it the other, so that they do not
take turns. What asks is one program for every server: `h2load` where the question is how much a server answers, `oha` where
requests come at a steady rate and each answer is timed from the moment its request was due, and `load/asks.c`, `load/streams.c`
and `load/load.c` for what neither can do. The time of the processor and the memory are the server's alone, from `/proc`; when it is
what asks that had no time left, the number is marked and says nothing of the server.
"""
import argparse
import concurrent.futures
import contextlib
import datetime
import hashlib
import http.client
import io
import json
import os
import random
import re
import resource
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
from urllib.parse import quote_plus

import measure
import peers
from measure import LINE, MACOS, TRIALS

HERE = TRIALS / "server" / "web"
LOAD = TRIALS / "server" / "load"
OUT = measure.OUT / "web"
SECONDS, WARM, LIMIT = 10, 2, 120
SEED, SECOND_SEED = 1, 2
# The library of `streams.c`, of the version and the archive `h2load` is built from in `load/tools.sh`.
NGHTTP2 = "1.72.0"
NGHTTP2_SHA256 = "19c0d906518f5bdd83d15a682380c5feada51af719ba80060d0d8b770ee7ef6e"
# Those asked over HTTP/2: `fasthttp` does not speak it, and actix-web has it from `h2`, the crate hyper has it from.
OVER_HTTP2 = ("SG", "Go net/http", "Rust hyper")
MB = 1 << 20
# Byte O of what the servers send is 32 + O % 64.
PATTERN = bytes(32 + i % 64 for i in range(65536))
# One of a browser: sixteen lines of a head, 700 bytes.
BROWSER = [("User-Agent", "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/142.0.0.0 Safari/537.36"),
           ("Accept", "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,*/*;q=0.8"),
           ("Accept-Language", "tr-TR,tr;q=0.9,en-US;q=0.8,en;q=0.7"), ("Accept-Encoding", "gzip, deflate, br, zstd"),
           ("Cache-Control", "max-age=0"), ("Referer", "http://localhost/orders?page=2&sort=date"), ("Upgrade-Insecure-Requests", "1"),
           ("Sec-Fetch-Dest", "document"), ("Sec-Fetch-Mode", "navigate"), ("Sec-Fetch-Site", "same-origin"), ("Sec-Fetch-User", "?1"),
           ("Sec-Ch-Ua-Mobile", "?0"), ("Sec-Ch-Ua-Platform", "\"Linux\""), ("If-None-Match", "\"5f3a9c1e-400\""),
           ("Cookie", "session=9f8e7d6c5b4a39281706f5e4d3c2b1a0; theme=dark; consent=1")]
# What one service sends another through a gateway: 30 headers, 1.4 KB. Each `#` is a digit that is another one in each request.
CALL = [("Authorization", f"Bearer eyJhbGciOiJFUzI1NiIsInR5cCI6IkpXVCJ9.{'eyJzdWIiOiI0MiIsInNjb3BlIjoib3JkZXJz' * 8}.{'#' * 86}"),
        ("Traceparent", f"00-{'#' * 32}-{'#' * 16}-01"), ("Tracestate", "gateway=t61rcWkgMzE,shop=00f067aa0ba902b7"), ("X-Request-Id", "#" * 32),
        ("Baggage", "customer.tier=gold,release=2026-12-27"), ("X-Forwarded-For", "203.0.113.7, 198.51.100.12"), ("X-Forwarded-Host", "shop.example.com"),
        ("X-Forwarded-Proto", "https"), ("X-Forwarded-Port", "443"), ("X-Real-Ip", "203.0.113.7"), ("Via", "2 gateway-3.internal"),
        ("User-Agent", "orders-service/4.18.2"), ("Accept", "application/json"), ("Accept-Encoding", "gzip, br"), ("Accept-Language", "tr-TR,tr;q=0.9,en;q=0.8"),
        ("Cache-Control", "no-cache"), ("Content-Type", "application/json"), ("Te", "trailers"), ("Origin", "https://shop.example.com"), ("Priority", "u=1"),
        ("X-Api-Version", "2026-11-01"), ("X-Tenant-Id", "a3f1c9d2-5b7e-4f60-8c1d-2e9b7a6f5d40"), ("X-User-Id", "42"), ("X-Client-Name", "web-checkout"),
        ("X-Client-Version", "11.4.0"), ("X-Region", "eu-central-1"), ("X-Feature-Flags", "new-basket,fast-pay,gift-cards"), ("X-B3-Sampled", "1"),
        ("X-Deadline-Ms", "1500"), ("X-Retry-Count", "0")]
LONG_AGENT = "A program with much to tell/1.0 (\"quoted\"; ünlü; " + "x" * 900 + ")"

# What the tables show: key -> (what, how it is written, what it is divided by, whether more is better).
SHOWN = {
    "rate": ("Answers a second", "{:,.0f}", 1, True),
    "intime": ("Answered in time at the most, a second", "{:,.0f}", 1, True),
    "bends": ("The rate at which one in a thousand is late", "{:,.0f}", 1, True),
    "middle": ("Middle answer, ms", "{:.3f}", 1000, False),
    "95%": ("95% within, ms", "{:.3f}", 1000, False),
    "99%": ("99% within, ms", "{:.3f}", 1000, False),
    "99.9%": ("99.9% within, ms", "{:.3f}", 1000, False),
    "longest": ("The longest, ms", "{:.1f}", 1000, False),
    # Of the shop (`shop/load/load.py`).
    "double": ("Answered in time at twice that rate, a second", "{:,.0f}", 1, True),
    "doubleall": ("Answered at all at twice that rate, a second", "{:,.0f}", 1, True),
    "opened": ("Middle first answer, its connection with it, ms", "{:.1f}", 1000, False),
    "opened95": ("95% of the first answers within, ms", "{:.1f}", 1000, False),
    "opened99": ("99% of the first answers within, ms", "{:.1f}", 1000, False),
    "openedmost": ("The last first answer, ms", "{:.1f}", 1000, False),
    "told": ("Middle buyer knows after, ms", "{:.0f}", 1000, False),
    "told95": ("95% of the buyers know after, ms", "{:.0f}", 1000, False),
    "told99": ("99% of the buyers know after, ms", "{:.0f}", 1000, False),
    "toldmost": ("The last buyer knows after, ms", "{:.0f}", 1000, False),
    "again": ("Orders that had to be sent again", "{:,.0f}", 1, False),
    "paying": ("Middle payment, ms", "{:.0f}", 1000, False),
    "paying99": ("99% of the payments within, ms", "{:.0f}", 1000, False),
    "unserved": ("Requests not served", "{:,.0f}", 1, False),
    "start": ("From the start to the first answer, ms", "{:.1f}", 1000, False),
    "startmost": ("The slowest start, ms", "{:.1f}", 1000, False),
    "first": ("Memory at the first answer, MB", "{:.1f}", MB, False),
    "size": ("The program, stripped, MB", "{:.1f}", MB, False),
    "small": ("Middle page, its small answers there, ms", "{:.3f}", 1000, False),
    "small99": ("99% of pages, their small answers there, ms", "{:.3f}", 1000, False),
    "whole": ("Middle page, all of it there, ms", "{:.3f}", 1000, False),
    "whole99": ("99% of pages, all of them there, ms", "{:.3f}", 1000, False),
    "processor": ("Processor for an answer, µs", "{:.2f}", 1, False),
    "awake": ("Processor while all are silent, ms a second", "{:.1f}", 1, False),
    "database": ("PostgreSQL's processor for an answer, µs", "{:.2f}", 1, False),
    "peak": ("The most memory, MB", "{:.1f}", MB, False),
    "each": ("Memory for each client, KB", "{:.1f}", 1024, False),
    "left": ("Memory once they are gone, MB", "{:.1f}", MB, False),
}


# ---- what is asked and what it is answered: a file of each, for `asks.c`

def asked(name, method, path, status, answer=None, headers=(), body=None, chunk=0):
    """The word `REQUEST:ANSWER` of a request, its files made. `answer` is None when only the status is held to; `chunk` sends
    the body in chunks of so many bytes, its length not told."""
    head = [f"{method} {path} HTTP/1.1", "Host: localhost", *(f"{k}: {v}" for k, v in headers)]
    if body is not None:
        head.append("Transfer-Encoding: chunked" if chunk else f"Content-Length: {len(body)}")
    if chunk:
        pieces = [body[i:i + chunk] for i in range(0, len(body), chunk)]
        body = b"".join(b"%x\r\n%s\r\n" % (len(p), p) for p in pieces) + b"0\r\n\r\n"
    folder = OUT / "requests"
    folder.mkdir(parents=True, exist_ok=True)
    for kind, held in (("request", "\r\n".join(head).encode() + b"\r\n\r\n" + (body or b"")), ("answer", str(status).encode() + (b"" if answer is None else b"\n" + answer))):
        # In one step, since the check makes them for several servers at once.
        making = folder / f"{name}.{kind}-{threading.get_ident()}"
        making.write_bytes(held)
        making.replace(folder / f"{name}.{kind}")
    return f"{folder / name}.request:{folder / name}.answer"


def receipt(order):
    """What an order is answered with: its lines, each with its price times its quantity, and what they come to."""
    given = json.loads(order)
    lines = [{**line, "cents": line["cents"] * line["quantity"]} for line in given["lines"]]
    made = {"id": given["id"], "customer": given["customer"], "currency": given["currency"], "lines": lines,
            "total": sum(line["cents"] for line in lines)}
    return json.dumps(made, ensure_ascii=False, separators=(",", ":")).encode()


def orders(name, count, size, seed, broken=0):
    """`count` orders of about `size` bytes. One in `broken` is not an order: cut short, or with a word for a number."""
    rng, words = random.Random(seed), []
    kind = [("Content-Type", "application/json")]
    for number in range(count):
        text = peers.order(rng, number, size)
        if broken and number % broken == 0:
            text = text[:len(text) * 2 // 3] if number % (2 * broken) else text.replace(b'"quantity":', b'"quantity":"many","was":', 1)
            words.append(asked(f"{name}-{number}", "POST", "/json", 400, headers=kind, body=text))
        else:
            words.append(asked(f"{name}-{number}", "POST", "/json", 200, receipt(text), kind, text))
    return words


def uploads(name, count, size, seed, chunk=0):
    rng, words = random.Random(seed), []
    for number in range(count):
        body = rng.randbytes(size)
        words.append(asked(f"{name}-{number}", "POST", "/upload", 200, hashlib.sha256(body).hexdigest().encode(), body=body, chunk=chunk))
    return words


def told(fields, files):
    """What a form is answered with: how many fields and the bytes of their names and values, how many files and theirs."""
    count = sum(len(k.encode()) + len(v.encode()) for k, v in fields)
    return f"fields={len(fields)} bytes={count} files={len(files)} size={sum(len(f) for f in files)}\n".encode()


def form_of_fields(name, fields):
    body = "&".join(f"{quote_plus(k)}={quote_plus(v)}" for k, v in fields).encode()
    return asked(name, "POST", "/form", 200, told(fields, []), [("Content-Type", "application/x-www-form-urlencoded")], body)


def form_of_parts(name, fields, files):
    line = "----a-boundary-of-parts-7MA4YWxkTrZu0gW"
    body = b"".join(f'--{line}\r\nContent-Disposition: form-data; name="{k}"\r\n\r\n{v}\r\n'.encode() for k, v in fields)
    for number, held in enumerate(files):
        body += (f'--{line}\r\nContent-Disposition: form-data; name="pictures"; filename="picture-{number:02d}.jpg"\r\n'
                 f"Content-Type: image/jpeg\r\n\r\n").encode() + held + b"\r\n"
    body += f"--{line}--\r\n".encode()
    return asked(name, "POST", "/form", 200, told(fields, files), [("Content-Type", f"multipart/form-data; boundary={line}")], body)


PERSON = [("name", "Zoë Weiß"), ("email", "zoe@example.com"), ("phone", "+90 532 000 00 00"), ("street", "Bağdat Caddesi 1"), ("city", "İstanbul"),
          ("country", "TR"), ("newsletter", "on"), ("size", "M"), ("comment", "Please ring twice & wait."), ("token", "c2lnbmVkOjEyMzQ1Njc4OTA=")]


def forms_first():
    return [form_of_fields("form-fields", PERSON), form_of_parts("form-file", PERSON[:2], [random.Random(SEED).randbytes(MB)])]


def forms_second():
    rng = random.Random(SECOND_SEED)
    many = [(f"alan {n} / größe", "".join(rng.choice("abcçğıöşü%&=+ é") for _ in range(rng.randrange(5, 60)))) for n in range(200)]
    return [form_of_fields("form-many", many), form_of_parts("form-files", PERSON, [rng.randbytes(rng.randrange(500, 4000)) for _ in range(20)])]


def ping(name, *headers):
    return asked(name, "GET", "/ping", 200, b"pong", headers)


def of_a_page():
    """The parts of a page as a browser asks for them, all at once: 48, each sixth a picture of 100 KB and the others 1 KB. It says
    of each how much it is waited for (RFC 9218), which Go's server goes by and the others do not."""
    small = asked("part-small", "GET", "/page", 200, PATTERN[:1024], [*BROWSER, ("Priority", "u=1")])
    large = asked("part-large", "GET", "/large", 200, LARGE, [*BROWSER, ("Priority", "u=5, i")])
    return [small if i % 6 else large for i in range(48)]


def call(name, digits=None):
    """A call of one service to another. `digits` in place of those that are other ones each time, for who cannot do that."""
    return asked(name, "GET", "/call", 200, b"pong", same_digits(digits) if digits else CALL)


def same_digits(digits):
    return [(k, v.replace("#", digits)) for k, v in CALL]


DOWNLOAD = PATTERN * 160
MEGABYTE = PATTERN * 16
LARGE = (PATTERN * 2)[:102400]


# ---- the programs

def builds_of(only=None):
    """(name, how it is built, the folder it is built in, the program)."""
    every = [("SG", [measure.SG, "build", HERE / "sg", "--release", "-o", OUT / "web-sg"], measure.ROOT, OUT / "web-sg"),
             ("Go net/http", ["go", "build", "-o", OUT / "web-go", "."], HERE / "go", OUT / "web-go"),
             ("Go fasthttp", ["go", "build", "-o", OUT / "web-go-fasthttp", "."], HERE / "go-fasthttp", OUT / "web-go-fasthttp"),
             ("Rust hyper", ["cargo", "build", "--release", "--quiet", "--target-dir", OUT / "cargo-hyper"], HERE / "rust-hyper", OUT / "cargo-hyper/release/web-hyper"),
             ("Rust actix-web", ["cargo", "build", "--release", "--quiet", "--target-dir", OUT / "cargo-actix"], HERE / "rust-actix", OUT / "cargo-actix/release/web-actix")]
    return [b for b in every if not only or b[0] in only]


def build_askers(*tools):
    OUT.mkdir(parents=True, exist_ok=True)
    cc = os.environ.get("CC") or "cc"
    for tool in tools:
        measure.run([cc, "-O2", "-Wall", "-pthread", "-o", OUT / tool, LOAD / f"{tool}.c", "-lm"])
    return cc


def build(only=None):
    cc = build_askers("asks", "load")
    source = OUT / "nghttp2-source"
    library = source / f"nghttp2-{NGHTTP2}" / "lib"
    if not library.exists():
        peers.unpack(f"https://github.com/nghttp2/nghttp2/releases/download/v{NGHTTP2}/nghttp2-{NGHTTP2}.tar.xz", NGHTTP2_SHA256, source)
    measure.run([cc, "-O2", "-pthread", "-DNGHTTP2_STATICLIB", "-DHAVE_ARPA_INET_H", "-DHAVE_NETINET_IN_H", "-DHAVE_CLOCK_GETTIME", "-DHAVE_DECL_CLOCK_MONOTONIC=1",
                 "-I", library / "includes", "-I", library, "-o", OUT / "streams", LOAD / "streams.c", *sorted(library.glob("*.c")), "-lm"])
    return build_servers(builds_of(only))


def build_servers(every):
    """Name -> program of `(name, how it is built, the folder it is built in, the program)`. Go is not in the image, so its programs were built outside
    for it (`measure.on_linux`)."""
    missing = [(how, folder) for _, how, folder, program in every if how[0] != "go" or shutil.which("go") or not program.exists()]
    with concurrent.futures.ThreadPoolExecutor() as pool:
        list(pool.map(lambda one: measure.run(one[0], cwd=one[1]), missing))
    return {name: program for name, _, _, program in every}


def tools():
    """The folder of `h2load` and `oha`, built when they are not there yet."""
    for folder in (Path("/opt/load/bin"), OUT / "tools" / "bin"):
        if (folder / "h2load").exists() and (folder / "oha").exists():
            return folder
    subprocess.run(["sh", LOAD / "tools.sh", OUT / "tools"], check=True)
    return OUT / "tools" / "bin"


def halves():
    """The cores of the server and those of what asks it, or None where the system has no such call."""
    if MACOS:
        return None, None
    cores = sorted(os.sched_getaffinity(0))
    half = min(4, len(cores) // 2)
    if half == 0:
        sys.exit("a server and its load need two cores")
    return cores[:half], cores[half:2 * half]


# ---- one server

PORT, PORT_LOCK = [20_000], threading.Lock()


def next_port():
    """Below the ports the system gives to those who connect, so that none of them has it."""
    while True:
        with PORT_LOCK, socket.socket() as s:
            PORT[0] = 20_001 if PORT[0] >= 30_000 else PORT[0] + 1
            s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
            with contextlib.suppress(OSError):
                s.bind(("127.0.0.1", PORT[0]))
                return PORT[0]


class Server:
    def __init__(self, program, cores, *args):
        self.port, self.program = next_port(), Path(program).name
        self.address = f"127.0.0.1:{self.port}"
        self.errors = OUT / f"{self.program}.errors"
        pin = ["taskset", "-c", ",".join(map(str, cores))] if cores else []
        with open(self.errors, "wb") as errors:
            self.proc = subprocess.Popen([*pin, program, str(self.port), *map(str, args)], stdout=subprocess.DEVNULL, stderr=errors)
        until = time.monotonic() + 10
        while True:
            try:
                socket.create_connection(("127.0.0.1", self.port), timeout=1).close()
                return
            except OSError:
                if self.proc.poll() is not None or time.monotonic() > until:
                    self.fail("did not start to listen")
                time.sleep(0.02)

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.proc.kill()
        self.proc.wait()

    def fail(self, why):
        """Ends everything, with what the server had said and, where the system tells it, what its threads were doing."""
        doing = ""
        if self.proc.poll() is None and not MACOS:
            for task in sorted(Path(f"/proc/{self.proc.pid}/task").iterdir()):
                with contextlib.suppress(OSError):
                    doing += f"\n    thread {task.name}: {(task / 'wchan').read_text() or 'running'}"
        ended = "" if self.proc.poll() is None else f" (it ended with {self.proc.returncode})"
        self.proc.kill()
        self.proc.wait()
        sys.exit(f"  {self.program} {why}{ended}\n{self.errors.read_text(errors='replace')[-2000:]}{doing}")

    def used(self):
        """The seconds of the processor it has taken so far."""
        if MACOS:
            return 0.0
        fields = Path(f"/proc/{self.proc.pid}/stat").read_text().rsplit(")", 1)[1].split()
        return (int(fields[11]) + int(fields[12])) / os.sysconf("SC_CLK_TCK")

    def holds(self, what="VmRSS"):
        """The bytes of memory it holds, or the most it held (`VmHWM`)."""
        if MACOS:
            return 1024 * int(subprocess.run(["ps", "-o", "rss=", "-p", str(self.proc.pid)], capture_output=True, text=True, check=True).stdout)
        text = Path(f"/proc/{self.proc.pid}/status").read_text()
        found = re.search(rf"^{what}:\s+(\d+) kB", text, re.M)
        if not found:
            # One that has ended holds nothing.
            self.fail("is no longer there")
        return 1024 * int(found.group(1))


# ---- what asks

class Desk:
    """What the cases share: where the tools are, the cores each side has, and how long is measured."""

    def __init__(self, seconds=SECONDS, warm=WARM, small=False, with_tools=True, cores=None):
        """`cores` are those of the server and those of what asks it, a half each where nothing is said."""
        self.seconds, self.warm, self.small = seconds, warm, small
        self.servers, self.askers = cores or halves()
        self.tools = tools() if with_tools else None
        self.keys = OUT / "keys"
        peers.make_keys(self.keys, measure.run)
        self.threads = len(self.askers or range(4))
        self.slowest = self.slowest_http2 = None
        if self.askers:
            # This program too, and with it all it starts but the servers.
            os.sched_setaffinity(0, self.askers)

    def clients(self, wanted):
        return min(wanted, 40) if self.small else wanted

    def ask(self, server, command, ready=None, limit=LIMIT):
        """Runs what asks to its end: (what it told, its share of the time its cores had). `ready` is called once it has said so."""
        before, began = resource.getrusage(resource.RUSAGE_CHILDREN), time.monotonic()
        errors = OUT / f"{server.program}.asks"
        with open(errors, "wb") as to:
            proc = subprocess.Popen(list(map(str, command)), stdout=subprocess.PIPE, stderr=to, text=True)
        late = threading.Timer(limit, proc.kill)
        late.start()
        try:
            said = ""
            if ready:
                said = proc.stdout.readline()
                if said == "ready\n":
                    ready()
            said += proc.stdout.read()
            code = proc.wait()
        finally:
            late.cancel()
            proc.kill()
        name = Path(command[0]).name
        if time.monotonic() - began >= limit:
            server.fail(f"left {name} waiting for more than {limit} s")
        if code != 0:
            server.fail(f"is not answered for: {name} ended with {code}\n{said[-1000:]}{errors.read_text(errors='replace')[-2000:]}")
        after = resource.getrusage(resource.RUSAGE_CHILDREN)
        spent = after.ru_utime + after.ru_stime - before.ru_utime - before.ru_stime
        return said, spent / (time.monotonic() - began) / self.threads

    def counted(self, server, run):
        """The same load twice, first for the time that does not count: what `run(seconds)` gives the second time, with the
        processor for an answer and the most memory. `run` gives (its numbers, how many answers came, its share of its cores).
        Of many large answers at once none may be whole when the second of the check is over, nor of a server that has to open its
        connections to a database first: it asks for longer then."""
        _, first, _ = run(self.warm)
        seconds = self.seconds
        while True:
            before = server.used()
            seen, answers, share = run(seconds)
            if answers:
                return {**seen, "processor": (server.used() - before) * 1e6 / answers, "peak": server.holds("VmHWM"), "share": share, "answered": first + answers}
            if not self.small or seconds > 10:
                server.fail(f"gave no whole answer in {seconds:g} s")
            seconds *= 2

    # -- `h2load`: each client sends the next request when the last is answered

    def most(self, server, path, clients, *more, tls=False, streams=0):
        """`streams` is how many requests each client has on their way over HTTP/2; 0 is HTTP/1.1."""
        clients, version = self.clients(clients), ["-m", streams] if streams else ["--h1"]

        def run(seconds):
            told_in = OUT / f"{server.program}.h2load"
            told_in.unlink(missing_ok=True)
            paths = [path] if isinstance(path, str) else path
            _, share = self.ask(server, [self.tools / "h2load", *version, "-c", clients, "-t", min(self.threads, clients), "-D", f"{round(seconds * 1000)}ms",
                                         f"--output-file={told_in}", *more, *(f"{'https' if tls else 'http'}://{server.address}{p}" for p in paths)])
            rate, answers = read_h2load(told_in.read_text(), server)
            return {"rate": rate}, answers, share
        return self.counted(server, run)

    # -- `oha`: requests at a steady rate, an answer timed from the moment its request was due

    def steady(self, server, path, rate, clients, *more, tls=False, streams=0):
        clients, version = self.clients(clients), ["--http2", "-p", streams] if streams else []
        trust = ["--cacert", self.keys / "root.pem"] if tls else []

        def run(seconds):
            said, share = self.ask(server, [self.tools / "oha", "-q", round(rate), "--latency-correction", "-z", f"{round(seconds * 1000)}ms", "-c", clients,
                                            "--no-tui", "--output-format", "json", *version, *trust, *more, f"{'https' if tls else 'http'}://{server.address}{path}"])
            seen, answers = read_oha(said, server)
            return {**seen, "asked": rate}, answers, share
        return self.counted(server, run)

    # -- `asks.c`: requests of several shapes, each answer held to its bytes

    def turns(self, server, words, clients):
        clients = self.clients(clients)

        def run(seconds):
            said, share = self.ask(server, [OUT / "asks", server.address, *(w for word in words for w in ("--ask", word)), "--conns", clients,
                                            "--threads", min(self.threads, clients), "--duration", seconds, "--warmup", 0])
            seen = json.loads(said.splitlines()[-1])
            return {"rate": seen["per_second"]}, seen["answers"], share
        return self.counted(server, run)

    # -- `streams.c`: the same over HTTP/2, where the headers of a request may be other ones each time, or a page is asked for at once

    def streams(self, server, words, clients, *more):
        clients = self.clients(clients)

        def run(seconds):
            said, share = self.ask(server, [OUT / "streams", server.address, *(w for word in words for w in ("--ask", word)), "--conns", clients,
                                            "--threads", min(self.threads, clients), "--duration", seconds, "--warmup", 0, *more])
            seen = json.loads(said.splitlines()[-1])
            times = {"small": seen["small_p50_us"], "small99": seen["small_p99_us"], "whole": seen["p50_us"], "whole99": seen["p99_us"]} if "--page" in more else {}
            return {"rate": seen["per_second"], **times}, seen["answers"], share
        return self.counted(server, run)

    def events(self, server, word, clients):
        """Each client holds a stream of events open. An event is timed from the moment it was due."""
        clients, spent = self.clients(clients), []

        def ready():
            time.sleep(self.warm)
            spent.append((server.used(), time.monotonic()))
            time.sleep(self.seconds)
            spent.append((server.used(), time.monotonic()))
        said, share = self.ask(server, [OUT / "asks", server.address, "--ask", word, "--events", 100, "--conns", clients, "--threads", self.threads,
                                        "--duration", self.seconds, "--warmup", self.warm], ready)
        seen = json.loads(said.splitlines()[-1])
        a_second = (spent[1][0] - spent[0][0]) / (spent[1][1] - spent[0][1])
        return {"middle": seen["p50_us"], "99%": seen["p99_us"], "99.9%": seen["p999_us"], "processor": a_second * 1e6 / (clients * 10),
                "peak": server.holds("VmHWM"), "share": share}

    def silent(self, server, word, clients, *more):
        """Clients that ask once and then say nothing: what each costs, and what is left of it when they are gone."""
        clients = self.clients(clients)
        self.ask(server, [OUT / "asks", server.address, "--ask", word, "--conns", 1, "--duration", 0.1, "--warmup", 0])
        before, seen = server.holds(), {}

        def ready():
            time.sleep(1)
            used, began = server.used(), time.monotonic()
            time.sleep(max(self.seconds - 2, 0.5))
            seen["awake"] = (server.used() - used) * 1000 / (time.monotonic() - began)
            seen["each"] = (server.holds() - before) / clients
        said, share = self.ask(server, [OUT / "asks", server.address, "--ask", word, "--silent", "--conns", clients, "--threads", self.threads,
                                        "--duration", self.seconds, "--warmup", 0, "--sources", 1 if MACOS else 4, *more], ready)
        if json.loads(said.splitlines()[-1])["cut"]:
            server.fail("closed clients that were silent")
        time.sleep(self.seconds / 2)
        return {**seen, "peak": server.holds("VmHWM"), "left": server.holds(), "share": share}

    # -- `load.c`: more and more asked for, until the server falls behind

    def ramp(self, server, path, size):
        step, stage, stages = max(self.slowest / 10, 100), self.seconds / 2, 2 if self.small else 40
        said, share = self.ask(server, [OUT / "load", "http", server.address, "--get", f"{path},{size}", "--threads", self.threads, "--ramp",
                                        f"{step:.0f},{step:.0f},{stage}", "--stages", stages, "--conns", 20_000,
                                        "--sources", 1 if MACOS else 2], limit=LIMIT + stage * stages)
        return {**read_ramp(said), "peak": server.holds("VmHWM"), "share": share}

    # -- a line of a log for each answer

    def logged(self, count, wanted):
        """How many lines a log has, once it has as many as are wanted or five seconds have gone: lines are written in batches."""
        until = time.monotonic() + 5
        while (lines := count()) < wanted and time.monotonic() < until:
            time.sleep(0.05)
        return lines


def read_h2load(text, server):
    """(answers a second, answers) of what `h2load` wrote. One that failed or had another status than 2xx ends the run; that there are
    any is for `Desk.counted` to see to."""
    seen = json.loads(text)["measurements"]
    seen.pop("performance", None)
    bad = seen["requests"]["failed"] + seen["requests"]["errored"] + sum(n for kind, n in seen["status_codes"].items() if kind != "2xx")
    if bad:
        server.fail(f"left {bad} requests of h2load without the answer they were to have: {seen}")
    return seen["request_per_second"], seen["requests"]["succeeded"]


def read_oha(text, server):
    """The microseconds and the answers `oha` tells. The requests it cut off when its time was up are not errors; that there are any
    answers is for `Desk.counted` to see to."""
    seen = json.loads(text)
    errors = {why: n for why, n in seen["errorDistribution"].items() if "deadline" not in why}
    if errors or set(seen["statusCodeDistribution"]) - {"200"}:
        server.fail(f"did not answer every request of oha with 200: {seen['statusCodeDistribution']}, {errors}")
    if not seen["statusCodeDistribution"]:
        return {}, 0
    within = seen["latencyPercentiles"]
    return ({"middle": within["p50"] * 1e6, "99%": within["p99"] * 1e6, "99.9%": within["p99.9"] * 1e6, "came": seen["summary"]["requestsPerSec"]},
            seen["statusCodeDistribution"]["200"])


def read_ramp(text):
    """The most a server answered in time (100 ms) in a second, and the first rate at which one in a thousand was late."""
    stages = [json.loads(line) for line in text.splitlines() if line.startswith('{"stage"')]
    return {"intime": max(s["ok_per_second"] for s in stages),
            "bends": next((s["rate"] for s in stages if s["availability"] < 0.999), stages[-1]["rate"])}


# ---- what a connection of TLS is agreed on

X25519, P256, P384, P521, X25519MLKEM768 = 0x001D, 0x0017, 0x0018, 0x0019, 0x11EC
AES_128_GCM, AES_256_GCM, CHACHA20 = 0x1301, 0x1302, 0x1303
AGREED_ON = {X25519: "X25519", P256: "P-256", P384: "P-384", P521: "P-521", X25519MLKEM768: "X25519MLKEM768",
             AES_128_GCM: "AES-128-GCM", AES_256_GCM: "AES-256-GCM", CHACHA20: "ChaCha20-Poly1305"}
# The first message of each tool that asks over TLS, as `oha` 1.17.0 (`rustls`) and `h2load` of nghttp2 1.72.0 (OpenSSL 3.5) write theirs:
# the ciphers of TLS 1.3 and the groups for the exchange of keys in the tool's order, and the groups it sends a key of at once.
FIRST_MESSAGES = {"oha": ([AES_256_GCM, AES_128_GCM, CHACHA20], [X25519MLKEM768, X25519, P256, P384], [X25519MLKEM768, X25519]),
                  "h2load": ([AES_128_GCM, AES_256_GCM, CHACHA20], [X25519, P256, P384, P521], [X25519])}
# What every server is held to, whatever it is offered (`server/web/README.md`).
HELD_TO = "TLS 1.3, X25519, AES-128-GCM"
# The random number of an answer that asks for the first message again, with a key of another group (RFC 8446, 4.1.3).
ASKS_AGAIN = bytes.fromhex("cf21ad74e59a6111be1d8c021e65b891c2a211167abb8c5e079e09e2c8a8339c")


def first_message(ciphers, groups, keys, protocol):
    """The record of a first message of TLS 1.3 that offers these, for the name `localhost`. Its key of X25519 is the point 9, and
    its key of ML-KEM one whose numbers are all 0, which a server reads as a key: nothing is to come of either but the answer."""
    block = lambda size, data: len(data).to_bytes(size, "big") + data
    pairs = lambda numbers: b"".join(n.to_bytes(2, "big") for n in numbers)
    key = {X25519: bytes([9]) + bytes(31), X25519MLKEM768: bytes(1184) + bytes([9]) + bytes(31)}
    extensions = [(0, block(2, b"\x00" + block(2, b"localhost"))),                             # the name
                  (43, block(1, b"\x03\x04")),                                                # TLS 1.3 alone
                  (10, block(2, pairs(groups))),
                  (13, block(2, pairs([0x0403, 0x0804, 0x0401, 0x0503, 0x0805, 0x0501, 0x0806, 0x0601, 0x0807]))),  # the signatures
                  (16, block(2, block(1, protocol))),
                  (51, block(2, b"".join(pairs([group]) + block(2, key[group]) for group in keys)))]
    hello = (b"\x03\x03" + bytes(range(32)) + block(1, bytes(range(32, 64))) + block(2, pairs(ciphers)) + b"\x01\x00"
             + block(2, b"".join(pairs([kind]) + block(2, data) for kind, data in extensions)))
    return b"\x16\x03\x01" + block(2, b"\x01" + block(3, hello))


def first_answer(record):
    """What the record a server answers a first message with agrees to, in the words of `HELD_TO`; other words for any other answer."""
    if record[:1] == b"\x15":
        return f"an alert, {record[6]}"
    if record[:1] != b"\x16" or record[5] != 2:
        return "no answer of TLS"
    at = 5 + 4 + 2
    again = record[at:at + 32] == ASKS_AGAIN
    at += 32
    at += 1 + record[at]
    cipher = int.from_bytes(record[at:at + 2], "big")
    at += 3
    end = at + 2 + int.from_bytes(record[at:at + 2], "big")
    at += 2
    version = group = None
    while at < end:
        kind, size = int.from_bytes(record[at:at + 2], "big"), int.from_bytes(record[at + 2:at + 4], "big")
        if kind == 43:
            version = record[at + 4:at + 6]
        if kind == 51:
            group = int.from_bytes(record[at + 4:at + 6], "big")
        at += 4 + size
    name = lambda number: AGREED_ON.get(number, number)
    version = "1.3" if version == b"\x03\x04" else version
    return ("the first message asked for again, " if again else "") + f"TLS {version}, {name(group)}, {name(cipher)}"


def agrees(server, protocol):
    """Holds a server of TLS to `HELD_TO` for the first message of each tool: a server that agreed to more with one tool than
    another server does, or than it does with another tool, would be measured doing other work."""
    for tool, offered in FIRST_MESSAGES.items():
        with socket.create_connection(("127.0.0.1", server.port), timeout=10) as conn:
            conn.sendall(first_message(*offered, protocol))
            record = b""
            while len(record) < 5 or len(record) < 5 + int.from_bytes(record[3:5], "big"):
                more = conn.recv(65536)
                if not more:
                    server.fail(f"closes the connection on the first message of TLS that {tool} writes")
                record += more
        if first_answer(record) != HELD_TO:
            server.fail(f"answers the first message of TLS that {tool} writes with {first_answer(record)}, and every server is held to {HELD_TO}")


class Collector:
    """What the lines of a log are sent to: it counts them."""

    def __init__(self):
        self.lines = 0
        self.socket = socket.create_server(("127.0.0.1", 0))
        self.address = "127.0.0.1:%d" % self.socket.getsockname()[1]
        threading.Thread(target=self.take, daemon=True).start()

    def take(self):
        with contextlib.suppress(OSError):
            stream, _ = self.socket.accept()
            while got := stream.recv(MB):
                self.lines += got.count(b"\n")


# ---- the cases. Each is (its name, what it is, the arguments the server is started with, what is done to it).

def with_log(desk, server, count, drive):
    """What `drive` measures, held to a line of the log for every answer."""
    seen = drive(server)
    lines = desk.logged(count, seen["answered"])
    if lines < seen["answered"]:
        server.fail(f"wrote {lines} lines of its log for {seen['answered']} answers")
    return {**seen, "lines": lines}


def file_log(drive, desk, server):
    return with_log(desk, server, lambda: lines_of(OUT / f"{server.program}.log"), drive)


def lines_of(path):
    with open(path, "rb") as f:
        return sum(piece.count(b"\n") for piece in iter(lambda: f.read(MB), b""))


def plain(*_):
    return []


def with_tls(desk, _):
    return ["--tls", desk.keys / "chain.pem", desk.keys / "key.pem"]


def http2(*_):
    return ["--http2"]


def http2_with_tls(desk, _):
    return ["--http2", *with_tls(desk, _)]


def headers(pairs):
    return [w for k, v in pairs for w in ("-H", f"{k}: {v}")]


def logs_to_file(desk, program):
    path = OUT / f"{Path(program).name}.log"
    path.unlink(missing_ok=True)
    return ["--log-file", path]


COLLECTORS = {}


def logs_to_network(_, program):
    collector = COLLECTORS[Path(program).name] = Collector()
    return ["--log-net", collector.address]


def sent_log(drive, desk, server):
    return with_log(desk, server, lambda: COLLECTORS[server.program].lines, drive)


def cases(closing):
    """The first inputs, or the second, which nothing is mended against (choice 4057)."""
    share = lambda part: lambda d, s: d.steady(s, "/ping", d.slowest * part, 400 if closing else 100)
    share_http2 = lambda part: lambda d, s: d.steady(s, "/ping", d.slowest_http2 * part, 40 if closing else 10, tls=closing, streams=10)
    if closing:
        shares = [(f"rate-{part}", f"{part}% of what the slowest answers, 400 clients", plain, share(part / 100)) for part in (25, 55, 85)]
        shares_http2 = [(f"http2-rate-{part}", f"{part}% of what the slowest answers over HTTP/2, over TLS, 40 clients with 10 requests at once", http2_with_tls,
                         share_http2(part / 100)) for part in (25, 55, 85)]
        return [
            ("ping-browser", "The head of a browser (700 bytes), 1 KB back, 200 clients", plain, lambda d, s: d.most(s, "/page", 200, *headers(BROWSER))),
            *shares,
            ("ramp", "More and more asked for, 1 KB back", plain, lambda d, s: d.ramp(s, "/page", 1024)),
            ("close", "16 requests on each connection, 50 at a time", plain,
             lambda d, s: d.turns(s, [*[ping("ping")] * 15, ping("ping-last", ("Connection", "close"))], 50)),
            ("json", "Orders of 20 KB, a quarter of them broken, 50 clients", plain, lambda d, s: d.turns(s, orders("order-large", 96, 20480, SECOND_SEED, 4), 50)),
            ("upload", "64 KB in chunks, its length not told, 64 clients", plain, lambda d, s: d.turns(s, uploads("upload-chunks", 16, 65536, SECOND_SEED, 8192), 64)),
            ("form", "200 fields beyond ASCII and 20 small files, in turn, 50 clients", plain, lambda d, s: d.turns(s, forms_second(), 50)),
            ("download", "100 pieces of 1 KB, each sent at once, 50 clients", plain,
             lambda d, s: d.turns(s, [asked("chunks", "GET", "/chunks", 200, PATTERN[:1024] * 100)], 50)),
            ("events", "An event of 1 KB each 100 ms, 5,000 clients", plain,
             lambda d, s: d.events(s, asked("events-long", "GET", "/events/long", 200, b" " + PATTERN[:1024] + b"\n\n"), 5000)),
            ("https", "100 KB over TLS, a new handshake after 20 requests, 50 clients", with_tls, lambda d, s: d.most(s, ["/large"] * 19 + ["/last"], 50, tls=True)),
            ("idle-uploads", "1,000 silent clients that each sent 1 MB before", plain, lambda d, s: d.silent(s, uploads("upload-idle", 1, MB, SECOND_SEED)[0], 1000)),
            ("idle-slow", "10,000 silent clients that each sent 700 bytes in four seconds before", plain,
             lambda d, s: d.silent(s, ping("ping-browser", *BROWSER), 10_000, "--slow", "5,64" if d.small else "100,16")),
            ("log-file", "A line of the log for each answer, 1 KB of text in it, to a file, 50 clients", logs_to_file,
             lambda d, s: file_log(lambda s: d.most(s, "/ping", 50, "-H", f"User-Agent: {LONG_AGENT}"), d, s)),
            ("log-network", "The same over a connection, 10,000 requests a second", logs_to_network,
             lambda d, s: sent_log(lambda s: d.steady(s, "/ping", 500 if d.small else 10_000, 100, "-H", f"User-Agent: {LONG_AGENT}"), d, s)),
            ("http2-ping-100", "4 bytes back over HTTP/2, 100 clients with one request at a time", http2, lambda d, s: d.most(s, "/ping", 100, streams=1)),
            *shares_http2,
            ("http2-page", "The 48 parts of a page at once over HTTP/2, 8 of them of 100 KB, 200 browsers", http2,
             lambda d, s: d.streams(s, of_a_page(), 200, "--page")),
            ("http2-large", "1 MB back over HTTP/2, 8 clients with 100 requests at once and windows of 64 KB", http2,
             lambda d, s: d.most(s, "/megabyte", 8, "-w", 16, "-W", 16, streams=100)),
            ("http2-headers", "30 headers over HTTP/2, the token and the numbers of a request other ones each time, 10 clients with 100 at once", http2,
             lambda d, s: d.streams(s, [call("call")], 10, "--streams", 100)),
        ]
    shares = [(f"rate-{part}", f"{part}% of what the slowest answers, 100 clients", plain, share(part / 100)) for part in (10, 40, 70)]
    shares_http2 = [(f"http2-rate-{part}", f"{part}% of what the slowest answers over HTTP/2, 10 clients with 10 requests at once", http2, share_http2(part / 100))
                    for part in (10, 40, 70)]
    return [
        ("ping-50", "4 bytes back, 50 clients", plain, lambda d, s: d.most(s, "/ping", 50)),
        ("ping-1000", "4 bytes back, 1,000 clients", plain, lambda d, s: d.most(s, "/ping", 1000)),
        *shares,
        ("ramp", "More and more asked for, 4 bytes back", plain, lambda d, s: d.ramp(s, "/ping", 4)),
        ("close", "A connection for each request, 50 at a time", plain, lambda d, s: d.turns(s, [ping("ping-last", ("Connection", "close"))], 50)),
        ("json", "Orders of 1 KB, a receipt back, 50 clients", plain, lambda d, s: d.turns(s, orders("order", 100, 1024, SEED), 50)),
        ("upload", "10 MB sent, its SHA-256 back, 8 clients", plain, lambda d, s: d.turns(s, uploads("upload", 4, 10 * MB, SEED), 8)),
        ("form", "10 fields and a file of 1 MB, in turn, 50 clients", plain, lambda d, s: d.turns(s, forms_first(), 50)),
        ("download", "10 MB back, written 64 KB at a time, 8 clients", plain, lambda d, s: d.turns(s, [asked("download", "GET", "/download", 200, DOWNLOAD)], 8)),
        ("events", "An event each 100 ms, 1,000 clients", plain, lambda d, s: d.events(s, asked("events", "GET", "/events", 200, b"\n\n"), 1000)),
        ("https", "4 bytes back over TLS, connections kept, 50 clients", with_tls, lambda d, s: d.most(s, "/ping", 50, tls=True)),
        *[(f"idle-{n}", f"{n:,} silent clients", plain, lambda d, s, n=n: d.silent(s, ping("ping"), n)) for n in (1000, 10_000, 100_000)],
        ("log-file", "A line of the log for each answer, to a file, 50 clients", logs_to_file,
         lambda d, s: file_log(lambda s: d.most(s, "/ping", 50), d, s)),
        ("log-network", "A line of the log for each answer over a connection, 10,000 requests a second", logs_to_network,
         lambda d, s: sent_log(lambda s: d.steady(s, "/ping", 500 if d.small else 10_000, 100), d, s)),
        ("http2-ping-10", "4 bytes back over HTTP/2, 10 clients with 100 requests at once", http2, lambda d, s: d.most(s, "/ping", 10, streams=100)),
        *shares_http2,
        ("http2-page", "The 48 parts of a page at once over HTTP/2, 8 of them of 100 KB, one browser", http2, lambda d, s: d.streams(s, of_a_page(), 1, "--page")),
        ("http2-large", "1 MB back over HTTP/2, 8 clients with 10 requests at once", http2, lambda d, s: d.most(s, "/megabyte", 8, streams=10)),
        ("http2-headers", "30 headers over HTTP/2, the same in each request, 10 clients with 100 at once", http2,
         lambda d, s: d.most(s, "/call", 10, *headers(same_digits("7")), streams=100)),
    ]


def asked_of(name, builds):
    """Those of `builds` the case of this name is for."""
    return [b for b in builds if b in OVER_HTTP2 or not name.startswith("http2-")]


def one(desk, case, program):
    _, _, args, drive = case
    with Server(program, desk.servers, *args(desk, program)) as server:
        return drive(desk, server)


# ---- the check

def check(built, desk):
    """Every server held to every shape of request there is, few of each: byte for byte by `asks`, over TLS by Python, and, where the
    tools are, every case of both inputs, briefly."""
    held = [ping("ping"), ping("ping-last", ("Connection", "close")), asked("page", "GET", "/page", 200, PATTERN[:1024], BROWSER),
            asked("large", "GET", "/large", 200, LARGE), asked("large-last", "GET", "/last", 200, LARGE), asked("download", "GET", "/download", 200, DOWNLOAD),
            asked("chunks", "GET", "/chunks", 200, PATTERN[:1024] * 100), asked("none", "GET", "/none", 404),
            *orders("order-check", 8, 1024, 3), *orders("order-broken", 8, 20480, 3, 2), *uploads("upload-check", 1, 3 * MB, 3),
            *uploads("upload-check-chunks", 2, 65536, 3, 8192), *forms_first(), *forms_second()]
    streams = [asked(name, "GET", path, 200, rest) for name, path, rest in
               (("events-check", "/events", b"\n\n"), ("events-check-long", "/events/long", b" " + PATTERN[:1024] + b"\n\n"))]
    agent = ping("ping-agent", ("User-Agent", LONG_AGENT))
    calls = [asked("megabyte", "GET", "/megabyte", 200, MEGABYTE), call("call-same", "7"), asked("call-unknown", "GET", "/call", 401, b"who is it")]
    # What HTTP/2 has other words for: a connection that ends, and a body in chunks.
    streamed = [ping("ping"), asked("page", "GET", "/page", 200, PATTERN[:1024], BROWSER), asked("large", "GET", "/large", 200, LARGE),
                asked("download", "GET", "/download", 200, DOWNLOAD), asked("chunks", "GET", "/chunks", 200, PATTERN[:1024] * 100), asked("none", "GET", "/none", 404),
                *orders("order-check", 8, 1024, 3), *orders("order-broken", 8, 20480, 3, 2), *uploads("upload-check", 1, 3 * MB, 3), *forms_first(), *forms_second(),
                *calls, call("call")]

    def held_to(name, program):
        with Server(program, None) as server:
            for words in ([word] for word in held):
                desk.ask(server, [OUT / "asks", server.address, *(w for word in words for w in ("--ask", word)), "--conns", 4, "--threads", 2,
                                  "--duration", 0.05, "--warmup", 0])
            desk.ask(server, [OUT / "asks", server.address, *(w for word in held for w in ("--ask", word)), "--conns", 8, "--duration", 1, "--warmup", 0])
            for word in streams:
                desk.ask(server, [OUT / "asks", server.address, "--ask", word, "--events", 100, "--conns", 8, "--duration", 0.5, "--warmup", 0])
            desk.ask(server, [OUT / "asks", server.address, "--ask", held[2], "--slow", "5,40", "--silent", "--conns", 20, "--duration", 0.2, "--warmup", 0])
            desk.ask(server, [OUT / "load", "http", server.address, "--get", "/page,1024", "--check", "--conns", 4, "--duration", 0.2, "--warmup", 0])
        with Server(program, None, *with_tls(desk, program)) as server:
            trust = ssl.create_default_context(cafile=desk.keys / "root.pem")
            # The certificate of `peers.py` does not name the key it is signed with, which this flag asks for.
            trust.verify_flags &= ~ssl.VERIFY_X509_STRICT
            agrees(server, b"http/1.1")
            client = http.client.HTTPSConnection("localhost", server.port, context=trust, timeout=10)
            for path, wanted in (("/ping", b"pong"), ("/large", LARGE), ("/last", LARGE), ("/ping", b"pong")):
                client.request("GET", path)
                answer = client.getresponse()
                if (answer.status, answer.read()) != (200, wanted):
                    server.fail(f"does not answer {path} over TLS")
                if (answer.getheader("connection") == "close") != (path == "/last"):
                    server.fail(f"says {answer.getheader('connection')!r} of the connection after {path}")
            client.close()
        for args, count in ((logs_to_file, lambda path: lambda: lines_of(path)), (logs_to_network, lambda path: lambda: COLLECTORS[path.stem].lines)):
            path = OUT / f"{Path(program).name}.log"
            with Server(program, None, *args(desk, program)) as server:
                desk.ask(server, [OUT / "asks", server.address, "--ask", agent, "--silent", "--conns", 50, "--duration", 0.1, "--warmup", 0])
                lines = desk.logged(count(path), 50)
                if lines != 50:
                    server.fail(f"wrote {lines} lines of its log for 50 answers")
            if args is logs_to_file:
                line = json.loads(path.read_text(encoding="utf-8").splitlines()[0])
                inner = {**line, **line.get("fields", {})}
                if (inner.get("method"), inner.get("path"), inner.get("status"), inner.get("agent")) != ("GET", "/ping", 200, LONG_AGENT):
                    sys.exit(f"  {name} writes a line of its log as {line}")
        if name in OVER_HTTP2:
            held_over_http2(program)
        print(f"  {name} answers what it must", file=sys.stderr, flush=True)
        for case in [*cases(False), *cases(True)] if desk.tools else []:
            if asked_of(case[0], [name]):
                one(desk, case, program)
        if desk.tools:
            print(f"  {name} has gone through every case", file=sys.stderr, flush=True)

    def held_over_http2(program):
        with Server(program, None) as server:
            desk.ask(server, [OUT / "asks", server.address, *(w for word in calls for w in ("--ask", word)), "--conns", 3, "--duration", 0.1, "--warmup", 0])
        with Server(program, None, *http2()) as server:
            streams = lambda words, *more: desk.ask(server, [OUT / "streams", server.address, *(w for word in words for w in ("--ask", word)), "--warmup", 0, *more])
            for word in streamed:
                streams([word], "--conns", 2, "--streams", 2, "--threads", 2, "--duration", 0.05)
            streams(streamed, "--conns", 4, "--streams", 25, "--duration", 1)
            streams([call("call")], "--conns", 4, "--streams", 100, "--duration", 0.2)
            streams(of_a_page(), "--conns", 8, "--page", "--duration", 0.5)
        with Server(program, None, *http2_with_tls(desk, program)) as server:
            agrees(server, b"h2")
            for path, wanted in (("/ping", b"pong"), ("/large", LARGE)):
                came = OUT / f"{server.program}.came"
                said = measure.run(["curl", "-sS", "--http2", "--cacert", desk.keys / "root.pem", "--max-time", "10", "-o", came, "-w", "%{http_version} %{http_code}",
                                    f"https://localhost:{server.port}{path}"]).stdout
                if (said, came.read_bytes()) != ("2 200", wanted):
                    server.fail(f"does not answer {path} over TLS with HTTP/2 ({said})")

    desk.slowest = desk.slowest_http2 = 2000
    with concurrent.futures.ThreadPoolExecutor() as pool:
        wrong = [why for why in (one.exception() for one in [pool.submit(held_to, *each) for each in built.items()]) if why]
    if wrong:
        sys.exit("\n".join(map(str, wrong)))


# ---- the tables

def rows_of(result, name):
    """The rows of the table of a case: (its key, build -> its median, how far SG is behind the best of the others, whose that is).
    More than 1 is behind, whether more or less of the number is better."""
    runs = [r[name] for r in result["rounds"]]
    builds = [b for b in result["builds"] if b in runs[0]]
    for key, (_, _, _, more) in SHOWN.items():
        if key not in runs[0][builds[0]]:
            continue
        middle = {b: statistics.median(r[b][key] for r in runs) for b in builds}
        others = [b for b in builds if b != "SG"]
        if "SG" not in builds or not others:
            yield key, middle, None, None
            continue
        best = (max if more else min)(others, key=middle.get)
        over, under = (middle[best], middle["SG"]) if more else (middle["SG"], middle[best])
        yield key, middle, over / under if under > 0 else None, best


def report(result, beside=""):
    """`beside` is what else has cores of its own."""
    cores = result["cores"]
    print(f"\nOn {result['machine']['system']}, {result['machine']['architecture']}, the server on {cores} cores and what asks it on as many{beside}, "
          f"{result['seconds']} s each, medians of {len(result['rounds'])}. In the last column more than 1 is SG behind.")
    if result.get("slowest"):
        print(f"The slowest answers {result['slowest']:,.0f} a second; the steady rates are shares of that.")
    if result.get("slowest_http2"):
        print(f"Over HTTP/2 the slowest answers {result['slowest_http2']:,.0f} a second.")
    for name, what in result["cases"]:
        builds = asked_of(name, result["builds"])
        print(f"\n### {name}: {what[0].lower()}{what[1:]}\n")
        print("| | " + " | ".join(builds) + " | SG and the best of the others |\n|---|" + "---:|" * (len(builds) + 1))
        full = {b: statistics.median(r[name][b]["share"] for r in result["rounds"]) > 0.9 for b in builds}
        for key, middle, behind, best in rows_of(result, name):
            what, written, unit, _ = SHOWN[key]
            shown = "—" if behind is None else f"**{behind:.2f}** ({best})" if behind > LINE else f"{behind:.2f} ({best})"
            mark = {b: "†" if full[b] and key in ("rate", "intime", "bends") else "" for b in builds}
            print(f"| {what} | " + " | ".join(written.format(middle[b] / unit) + mark[b] for b in builds) + f" | {shown} |")
        if any(full.values()):
            print("\n† What asks had no time of its cores left: the server may do more.")
        waited = [b for b in builds if statistics.median(r[name][b].get("database_share", 0) for r in result["rounds"]) > 0.9]
        if waited:
            print(f"\nPostgreSQL had no time of its cores left: {', '.join(waited)}. The server may do more.")
        behind = [b for b in builds if any(r[name][b].get("came", 1) < 0.98 * r[name][b].get("asked", 0) for r in result["rounds"])]
        if behind:
            print(f"\nNot every request that was due went out: {', '.join(behind)}.")


def self_test():
    class Never:
        def fail(self, why):
            raise AssertionError(why)

        def used(self):
            return 0

        def holds(self, _):
            return MB

    text = {"measurements": {"request_per_second": 500.0, "requests": {"succeeded": 1000, "failed": 0, "errored": 0},
                             "status_codes": {"2xx": 1000, "3xx": 0, "4xx": 0, "5xx": 0}}}
    assert read_h2load(json.dumps(text), Never()) == (500.0, 1000)
    text["measurements"]["status_codes"]["5xx"] = 1
    with contextlib.suppress(AssertionError):
        read_h2load(json.dumps(text), Never())
        raise SystemExit("an answer of 500 is taken for one of 200")
    # No whole answer in the first seconds: the check asks for longer, and a run that is measured ends.
    desk, asked_for = Desk.__new__(Desk), []
    desk.warm, desk.seconds, desk.small = 0.3, 1, True
    late = lambda seconds: asked_for.append(seconds) or ({"rate": 1.0}, 5 if seconds > 2 else 0, 0.5)
    assert desk.counted(Never(), late)["answered"] == 5 and asked_for == [0.3, 1, 2, 4], asked_for
    desk.small = False
    with contextlib.suppress(AssertionError):
        desk.counted(Never(), late)
        raise SystemExit("a run without an answer is measured")
    text = {"summary": {"requestsPerSec": 100.0}, "latencyPercentiles": {"p50": 0.001, "p99": 0.002, "p99.9": 0.004},
            "statusCodeDistribution": {"200": 900}, "errorDistribution": {"aborted due to deadline": 3}}
    assert read_oha(json.dumps(text), Never()) == ({"middle": 1000.0, "99%": 2000.0, "99.9%": 4000.0, "came": 100.0}, 900)
    # A server that still opens its connections to a database: every request was cut off, and there is no time to tell.
    none = {"summary": {"requestsPerSec": 0.0}, "latencyPercentiles": {"p50": None, "p99": None, "p99.9": None},
            "statusCodeDistribution": {}, "errorDistribution": {"aborted due to deadline": 20}}
    assert read_oha(json.dumps(none), Never()) == ({}, 0)
    for wrong in ({"500": 1, "200": 9}, {"500": 1}):
        with contextlib.suppress(AssertionError):
            read_oha(json.dumps({**text, "statusCodeDistribution": wrong}), Never())
            raise SystemExit("an answer of 500 is taken for one of 200")
    stage = lambda rate, ok, available: json.dumps({"stage": 0, "rate": rate, "ok_per_second": ok, "availability": available})
    assert read_ramp("\n".join([stage(10, 10, 1.0), stage(20, 19.9, 0.995), stage(30, 15, 0.5)])) == {"intime": 19.9, "bends": 20}
    assert receipt(b'{"id":1,"customer":"Zo\xc3\xab","currency":"EUR","lines":[{"sku":"A","name":"b","quantity":2,"cents":5}]}') == \
        '{"id":1,"customer":"Zoë","currency":"EUR","lines":[{"sku":"A","name":"b","quantity":2,"cents":10}],"total":10}'.encode()
    assert told([("ü", "a b")], [b"123"]) == b"fields=1 bytes=5 files=1 size=3\n"
    run = lambda rate, peak: {"rate": rate, "peak": peak * MB, "share": 0.5}
    rounds = [{"ping": {"SG": run(r, 10), "Go net/http": run(100, 20), "Rust hyper": run(200, 8)}} for r in (90, 100, 400)]
    rows = {key: rest for key, *rest in rows_of({"builds": ["SG", "Go net/http", "Rust hyper"], "rounds": rounds}, "ping")}
    # The middle of three. SG is behind when it answers less than the best, and when it holds more.
    assert rows["rate"][1:] == [2.0, "Rust hyper"] and rows["peak"][1:] == [1.25, "Rust hyper"], rows
    # A case over HTTP/2 has the numbers of those that speak it, and no others.
    for each in rounds:
        each["http2-ping"] = {b: run(100, 10) for b in OVER_HTTP2}
    whole = {"builds": ["SG", "Go net/http", "Go fasthttp", "Rust hyper"], "rounds": rounds, "cores": 4, "seconds": 10, "slowest": 1000.0,
             "machine": {"system": "Linux", "architecture": "arm64"}, "cases": [("ping", "Four bytes back"), ("http2-ping", "The same over HTTP/2")]}
    rounds[0]["ping"]["SG"].update(asked=100, came=90)
    for each in rounds:
        each["ping"]["Go net/http"]["share"] = 0.95
        each["ping"]["Go fasthttp"] = run(50, 30)
    with contextlib.redirect_stdout(io.StringIO()) as written:
        report(whole)
    for line in ("### ping: four bytes back", "| Answers a second | 100 | 100† | 50 | 200 | **2.00** (Rust hyper) |", "| The most memory, MB | 10.0 | 20.0 | 30.0 | 8.0 | **1.25** (Rust hyper) |",
                 "| | SG | Go net/http | Rust hyper | SG and the best of the others |", "| Answers a second | 100 | 100 | 100 | 1.00 (Go net/http) |",
                 "Not every request that was due went out: SG."):
        assert line in written.getvalue(), written.getvalue()
    # An answer of TLS is read: what it agrees to, one that asks for the first message again, and an alert.
    answer = lambda random, cipher, group: (lambda hello: b"\x16\x03\x03" + len(hello).to_bytes(2, "big") + hello)(
        (lambda body: b"\x02" + len(body).to_bytes(3, "big") + body)(
            b"\x03\x03" + random + b"\x00" + cipher.to_bytes(2, "big") + b"\x00" + b"\x00\x0c" + b"\x00\x2b\x00\x02\x03\x04" + b"\x00\x33\x00\x02" + group.to_bytes(2, "big")))
    assert first_answer(answer(bytes(32), AES_128_GCM, X25519)) == HELD_TO
    assert first_answer(answer(bytes(32), AES_256_GCM, X25519MLKEM768)) == "TLS 1.3, X25519MLKEM768, AES-256-GCM"
    assert first_answer(answer(ASKS_AGAIN, AES_128_GCM, P384)) == "the first message asked for again, TLS 1.3, P-384, AES-128-GCM"
    assert first_answer(b"\x15\x03\x03\x00\x02\x02\x28") == "an alert, 40"
    for tool, (ciphers, groups, keys) in FIRST_MESSAGES.items():
        assert X25519 in groups and X25519 in keys and AES_128_GCM in ciphers, tool
        assert len(first_message(ciphers, groups, keys, b"h2")) == 5 + int.from_bytes(first_message(ciphers, groups, keys, b"h2")[3:5], "big")
    for closing in (False, True):
        names = [case[0] for case in cases(closing)]
        assert len(names) == len(set(names)), names
    assert len(CALL) == 30 and len({k.lower() for k, _ in CALL}) == 30
    print("what the tools tell is read, and the arithmetic of the tables holds")


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("names", nargs="*", metavar="CASE", help="only the cases whose names begin so; a whole name is that case alone")
    parser.add_argument("--linux", action="store_true", help="on Linux, in the image `sg-server`")
    parser.add_argument("--closing", action="store_true", help="the second input in place of the first")
    parser.add_argument("--check", action="store_true", help="only that every server answers what it must")
    parser.add_argument("--self-test", action="store_true", help="only the reading and the arithmetic")
    parser.add_argument("--list", action="store_true", help="the cases, nothing started")
    parser.add_argument("--only", default="", help="only these builds, with commas between them")
    parser.add_argument("--rounds", type=int, default=3)
    parser.add_argument("--slowest", type=float, help="the answers a second the steady rates are shares of")
    parser.add_argument("--slowest-http2", type=float, help="the same for those over HTTP/2")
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
                print(f"  {name:16} {what}")
        return
    if a.linux:
        programs = [(f"web/{path.name}", folder, []) for _, how, folder, path in builds_of() if how[0] == "go"]
        settings = ("net.core.somaxconn=65535", "net.ipv4.tcp_max_syn_backlog=65535")
        sys.exit(measure.on_linux("trials/web.py", [w for w in sys.argv[1:] if w != "--linux"], programs, "web-runs", settings, files=524288, share=0.8))
    if MACOS and not a.check:
        sys.exit("measured on Linux alone, where the server and what asks it each have cores of their own: --linux")
    # Every server may have as many clients as the system lets it.
    most = resource.getrlimit(resource.RLIMIT_NOFILE)[1]
    with contextlib.suppress(ValueError, OSError):
        resource.setrlimit(resource.RLIMIT_NOFILE, (most if most != resource.RLIM_INFINITY else 65536, most))
    measure.build_sg()
    built = build(a.only.split(",") if a.only else None)
    if a.check:
        check(built, Desk(1, 0.3, small=True, with_tools=not MACOS))
        print("every server answers what it must")
        return
    known = cases(a.closing)
    whole = {case[0] for case in known}
    chosen = [case for case in known if not a.names or any(case[0] == n if n in whole else case[0].startswith(n) for n in a.names)]
    if not chosen:
        sys.exit("no case has such a name; --list tells them")
    desk = Desk()
    seed = a.seed if a.seed is not None else random.SystemRandom().randrange(1 << 32)
    draw = random.Random(seed)
    desk.slowest, desk.slowest_http2 = a.slowest, a.slowest_http2

    def find_slowest(case, *how):
        found = {}
        for name in asked_of(case, built):
            with Server(built[name], desk.servers, *how) as server:
                found[name] = (desk.most(server, "/ping", 10, streams=100) if how else desk.most(server, "/ping", 50))["rate"]
        print(f"  {case}: the slowest answers {min(found.values()):,.0f} a second: {', '.join(f'{b} {r:,.0f}' for b, r in found.items())}", file=sys.stderr, flush=True)
        return min(found.values())
    if not desk.slowest and any(case[0].startswith(("rate", "ramp")) for case in chosen):
        desk.slowest = find_slowest("rate")
    if not desk.slowest_http2 and any(case[0].startswith("http2-rate") for case in chosen):
        desk.slowest_http2 = find_slowest("http2-rate", *http2())
    taken = datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    rounds = []
    for i in range(a.rounds):
        seen = {}
        for case in draw.sample(chosen, len(chosen)):
            theirs = asked_of(case[0], built)
            seen[case[0]] = {name: one(desk, case, built[name]) for name in draw.sample(theirs, len(theirs))}
            print(f"  round {i + 1} of {a.rounds}: {case[0]}", file=sys.stderr, flush=True)
        rounds.append(seen)
    versions = {tool: subprocess.run([desk.tools / tool, "--version"], capture_output=True, text=True, check=True).stdout.strip() for tool in ("h2load", "oha")}
    result = {"cases": [case[:2] for case in chosen], "seconds": SECONDS, "taken": taken, "seed": seed, "closing": a.closing, "slowest": desk.slowest, "slowest_http2": desk.slowest_http2,
              "cores": len(desk.servers), **measure.machine(), "asked_by": versions,
              "builds": {name: " ".join(str(w).replace(str(measure.ROOT) + "/", "") for w in how) for name, how, _, _ in builds_of(built)}, "rounds": rounds}
    path = measure.OUT / "web-runs" / f"web{'-closing' if a.closing else ''}-{sys.platform}-{taken}.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(result, indent=1) + "\n", encoding="utf-8")
    print(f"  every number is in {path}", file=sys.stderr, flush=True)
    report(result)


if __name__ == "__main__":
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(1))
    main()
