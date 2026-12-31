#!/usr/bin/env python3
"""What a server of files answers in a second, and what that costs of the processor and of memory (choice 4633). The servers are those of
`trials/server/files`: SG's, Go's `http.FileServer`, `ServeDir` of Rust's `tower-http` and a server written by hand on hyper, with nginx
measured beside them. Run from the repository's root:

    python3 trials/web_files.py                 measured, three rounds; on Linux alone, since the server and what asks it each need cores
                                                of their own
    python3 trials/web_files.py --linux         the same in the image `sg-server` (podman)
    python3 trials/web_files.py small range     only the cases whose names begin so; a whole name is that case alone
    python3 trials/web_files.py --closing       the second input of each case, when the module is closed
    python3 trials/web_files.py --check         only that every server answers what it must; on macOS too. With `--short` the cases are
                                                left out
    python3 trials/web_files.py --self-test     only the files that are made and the arithmetic of the tables
    python3 trials/web_files.py --list          the cases, both inputs, nothing started
    python3 trials/web_files.py --rounds 1      one round instead of three
    python3 trials/web_files.py --tables FILE   the tables again from the numbers of a run, nothing measured
    SG_COMPILER=path python3 trials/web_files.py   the same with another build of sg

It asks in the way of `web.py`: each server is started anew for each case, in an order drawn anew, and has two seconds of the same load
that do not count before the ten that do. It has one half of the cores (four at most) and what asks it the other. What asks is
`load/load.c`, which knows what each file holds, and `load/asks.c` where files of several kinds are asked for; both hold every answer to
its bytes. The files are read once before each case, so that the disk is measured in none.

Where whole files of 1 GB or parts of one are sent, what counts is how much comes in a second, whether the answer was whole when the time
was up or not, and the processor is that for a megabyte.
"""
import argparse
import concurrent.futures
import contextlib
import datetime
import email.utils
import http.client
import importlib.util
import io
import json
import os
import random
import re
import resource
import shutil
import signal
import socket
import statistics
import subprocess
import sys
import threading
import time
from pathlib import Path
from urllib.parse import quote

import measure
import web
from measure import MACOS, TRIALS
from web import MB

HERE = TRIALS / "server" / "files"
OUT = measure.OUT / "web-files"
# The files, the folders and nginx are made as `files/measure.py` makes them, which measures the same server of SG beside C and Zig.
spec = importlib.util.spec_from_file_location("files_lane", HERE / "measure.py")
lane = importlib.util.module_from_spec(spec)
spec.loader.exec_module(lane)

NGINX = "nginx"
GB = 1 << 30
# When every file of a site was last changed, and a day before it, which is what a browser says that has the page from then.
CHANGED = 1_767_225_600
BEFORE = CHANGED - 86400
# `web.report` shows them where a case has them.
web.SHOWN = {"flow": ("Megabytes a second", "{:,.0f}", 1, True), "megabyte": ("Processor for a megabyte, µs", "{:.1f}", 1, False), **web.SHOWN}


# ---- the programs

def builds_of(only=None):
    """(name, how it is built, the folder it is built in, the program), as `web.builds_of` gives them."""
    every = [("SG", [measure.SG, "build", HERE / "sg" / "files.sg", "--release", "-o", OUT / "files-sg"], measure.ROOT, OUT / "files-sg"),
             ("Go net/http", ["go", "build", "-o", OUT / "files-go", "."], HERE / "go", OUT / "files-go"),
             ("Rust ServeDir", ["cargo", "build", "--release", "--quiet", "--target-dir", OUT / "cargo-axum"], HERE / "rust-axum", OUT / "cargo-axum/release/files-axum"),
             ("Rust hyper", ["cargo", "build", "--release", "--quiet", "--target-dir", OUT / "cargo-hyper"], HERE / "rust", OUT / "cargo-hyper/release/files")]
    return [b for b in every if not only or b[0] in only]


def build(only=None):
    OUT.mkdir(parents=True, exist_ok=True)
    web.build_askers("asks", "load")
    return web.build_servers(builds_of(only))


def nginx():
    """The script that starts nginx as it is run to serve files, where there is one."""
    if MACOS or not shutil.which("nginx"):
        return None
    script = OUT / "files-nginx"
    script.write_text(lane.NGINX_WRAPPER)
    script.chmod(0o755)
    return script


class Tree(web.Server):
    """nginx is a master and its workers: the time of all, and as memory the sum of their shares (Pss), so that a page two of them have is
    counted once. The system keeps no peak of that, so the most is what it is when it is asked for."""

    def __exit__(self, *_):
        self.proc.send_signal(signal.SIGTERM)
        try:
            self.proc.wait(10)
        except subprocess.TimeoutExpired:
            self.fail("did not end when it was told to")

    def all(self):
        yield self.proc.pid
        for task in Path(f"/proc/{self.proc.pid}/task").iterdir():
            yield from map(int, (task / "children").read_text().split())

    def used(self):
        spent = 0
        for pid in self.all():
            fields = Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()
            spent += int(fields[11]) + int(fields[12])
        return spent / os.sysconf("SC_CLK_TCK")

    def holds(self, what="VmRSS"):
        return 1024 * sum(int(re.search(r"^Pss:\s+(\d+) kB", Path(f"/proc/{pid}/smaps_rollup").read_text(), re.M).group(1)) for pid in self.all())


# ---- the files

def bytes_of(number, size):
    """What file NUMBER holds, as `load.c` expects it: byte O is (7 * NUMBER + O) mod 251."""
    start = 7 * number % 251
    return (bytes(range(251)) * ((start + size) // 251 + 1))[start:start + size]


def deep_path(number):
    """Where `load.c --deep` looks for file NUMBER."""
    return f"f/a/b/c/d/e/{number % 10}/{number // 10 % 10}/{number:06d}.bin"


# The twenty files the entries of HttpArena serve (`data/static` at its commit 3ac680cc), by their names and sizes.
ARENA = {"analytics.js": 12288, "app.js": 204800, "bold.woff2": 22528, "components.css": 204800, "footer.html": 56320, "header.html": 122880,
         "helpers.js": 22528, "hero.webp": 46080, "icon-sprite.svg": 71680, "layout.css": 25600, "logo.svg": 15344, "manifest.json": 2883,
         "regular.woff2": 18432, "reset.css": 8192, "router.js": 35840, "theme.css": 18432, "thumb1.webp": 8192, "thumb2.webp": 6144,
         "utilities.css": 61440, "vendor.js": 307200}


def site():
    """The files of a site: path -> size. Those of HttpArena, and what they lack of one: the pages, many small icons, and photographs, two of
    them as they came from the camera."""
    draw = random.Random(web.SECOND_SEED)
    between = lambda least, most: round(least * (most / least) ** draw.random())
    return {**{f"static/{name}": size for name, size in ARENA.items()}, **{f"page{i}.html": between(8 * 1024, 120 * 1024) for i in range(8)},
            **{f"icons/{i}.{'svg' if i % 2 else 'png'}": between(200, 4096) for i in range(40)},
            **{f"photos/{i}.{'webp' if i % 3 else 'jpg'}": between(10 * 1024, 200 * 1024) for i in range(28)}, "photos/large.jpg": MB, "photos/largest.jpg": 2 * MB}


def write_files(top, wanted):
    """Each set of files into a folder of TOP, made only when it is not there whole."""
    lane.write_sets(top, [name for name in wanted if name in lane.SETS])
    for name, files in (("deep", lambda: {deep_path(i): (i, 4096) for i in range(DEEP)}), ("site", lambda: {path: (i, size) for i, (path, size) in enumerate(site().items())})):
        folder = top / name
        done = folder / ".done"
        if name not in wanted or done.exists():
            continue
        shutil.rmtree(folder, ignore_errors=True)
        for path, (number, size) in files().items():
            (folder / path).parent.mkdir(parents=True, exist_ok=True)
            (folder / path).write_bytes(bytes_of(number, size))
            os.utime(folder / path, (CHANGED, CHANGED))
        done.write_text("")


DEEP = 10_000


def read_all(folder):
    """Every file read once, so that no server waits for the disk."""
    for path in folder.rglob("*"):
        if path.is_file():
            with open(path, "rb", buffering=0) as file:
                while file.read(8 * MB):
                    pass


# ---- what asks

def date(seconds):
    return email.utils.formatdate(seconds, usegmt=True)


# The head of a browser that has nothing of the page yet, so no tag of it either.
BROWSER = [(name, value) for name, value in web.BROWSER if name != "If-None-Match"]


def words_of_site(changed=False):
    """A request of a browser for each file of the site. With `changed` each file is asked for twice by one that has it already: once it is still
    the same, once it was changed since."""
    words = []
    for number, (path, size) in enumerate(site().items()):
        name = f"files-site-{number}"
        if changed:
            words += [web.asked(f"{name}-same", "GET", f"/{path}", 304, None, [*BROWSER, ("If-Modified-Since", date(CHANGED))]),
                      web.asked(f"{name}-changed", "GET", f"/{path}", 200, bytes_of(number, size), [*BROWSER, ("If-Modified-Since", date(BEFORE))])]
        else:
            words.append(web.asked(name, "GET", f"/{path}", 200, bytes_of(number, size), BROWSER))
    random.Random(web.SECOND_SEED).shuffle(words)
    return words


def words_of_missing():
    return [web.asked(f"files-missing-{i}", "GET", f"/f/none-{i}.bin", 404) for i in range(16)]


# What those ask who look for a way in: paths that lead out of the folder, written in several ways, and files that are often left lying about.
SOUGHT = ("/../secret.txt", "/../../../../../../etc/passwd", "/f/../../secret.txt", "/%2e%2e/secret.txt", "/%2e%2e%2f%2e%2e%2fetc%2fpasswd", "/f/%2e%2e/%2e%2e/secret.txt",
          "/f/..%2f..%2fsecret.txt", "/..%5c..%5csecret.txt", "/%c0%ae%c0%ae/secret.txt", "/%252e%252e/secret.txt", "/.env", "/.git/config", "/wp-login.php",
          "/admin/config.php", "/backup.zip")


def words_of_sought(server):
    """The same requests with what this server refuses each with, which is asked first: 400 and 403 are as good as 404, an answer is not."""
    client, words = http.client.HTTPConnection("127.0.0.1", server.port, timeout=10), []
    for number, path in enumerate(SOUGHT):
        client.request("GET", path)
        answer = client.getresponse()
        said = answer.read()
        if answer.status not in (400, 403, 404) or SECRET in said:
            server.fail(f"answers {path} with {answer.status}: {said[:100]}")
        words.append(web.asked(f"files-sought-{server.program}-{number}", "GET", path, answer.status))
    client.close()
    return words


SECRET = b"not to be seen by anybody"


class SlowReader:
    """A client that asks for the file of 1 GB and takes 64 KB of it each 10 ms, whatever comes: 6.5 MB a second. It holds what it gets to the
    bytes of the file, and the server to not leaving it waiting."""
    PIECE = 65536

    def __init__(self, server, size):
        self.server, self.size, self.over, self.wrong, self.longest, self.taken = server, size, False, None, 0.0, 0
        self.thread = threading.Thread(target=self.read)

    def __enter__(self):
        self.thread.start()
        return self

    def __exit__(self, kind, *_):
        self.over = True
        self.thread.join()
        if kind is None and (self.wrong or not self.taken or self.longest > 5):
            self.server.fail(f"left a slow client with {self.taken:,} bytes, once waiting {self.longest:.1f} s: {self.wrong or 'nothing wrong with them'}")

    def read(self):
        pattern = bytes_of(0, 251 + self.PIECE)
        try:
            with socket.socket() as s:
                # Before it connects: later the server would have been told of a larger one.
                s.setsockopt(socket.SOL_SOCKET, socket.SO_RCVBUF, 2 * self.PIECE)
                s.settimeout(10)
                s.connect(("127.0.0.1", self.server.port))
                came = s.makefile("rb", buffering=self.PIECE)
                while not self.over:
                    s.sendall(b"GET /f/000000.bin HTTP/1.1\r\nHost: localhost\r\n\r\n")
                    if not came.readline().startswith(b"HTTP/1.1 200 "):
                        raise ValueError("not answered with 200")
                    while came.readline() not in (b"\r\n", b""):
                        pass
                    at = 0
                    while at < self.size and not self.over:
                        time.sleep(0.01)
                        began = time.monotonic()
                        piece = came.read(min(self.PIECE, self.size - at))
                        self.longest = max(self.longest, time.monotonic() - began)
                        if not piece or piece != pattern[at % 251:at % 251 + len(piece)]:
                            raise ValueError(f"other bytes than those of the file at {at}")
                        at += len(piece)
                        self.taken += len(piece)
        except (OSError, ValueError) as why:
            self.wrong = why


class Desk(web.Desk):
    def __init__(self, top, **more):
        super().__init__(with_tools=False, **more)
        self.top = top

    def files(self, server, name, clients, *more, flow=False):
        """`load.c` asks for the files of set NAME, drawn at random. With `flow` what counts is how much comes and not how many answers."""
        count, size = (DEEP, 4096) if name == "deep" else lane.SETS[name]
        clients = self.clients(clients)
        threads = min(self.threads, clients)

        def run(seconds):
            said, share = self.ask(server, [web.OUT / "load", "files", server.address, "--files", count, "--size", size, "--conns", clients, "--threads", threads,
                                            "--duration", seconds, "--warmup", 0, "--check", "--sources", 1 if MACOS or clients < 1000 else 4, *more])
            seen = json.loads(said.splitlines()[-1])
            # A single client keeps one core busy, however many there are.
            share *= self.threads / threads
            if flow:
                return {"flow": seen["body_mb_per_second"]}, max(seen["body_bytes"], 1) / 1e6, share
            if not seen["answers"]:
                server.fail(f"answered nothing in {seconds} s")
            return {"rate": seen["per_second"]}, seen["answers"], share
        seen = self.counted(server, run)
        if flow:
            seen["megabyte"] = seen.pop("processor")
        return seen


def cases(closing):
    """The first inputs, or the second, which nothing is mended against (choice 4057): (name, what it is, the files it needs, what is asked)."""
    if closing:
        def huge(d, s):
            with SlowReader(s, lane.SETS["big"][1]):
                return d.files(s, "big", 7, flow=True)
        return [
            ("site", "The files of a site, 200 B to 2 MB, 200 clients with the head of a browser", "site", lambda d, s: d.turns(s, words_of_site(), 200)),
            ("huge", "A file of 1 GB, 8 clients, one of which reads slowly", "big", huge),
            ("range", "1 MB after another of a file of 1 GB, 50 clients", "big", lambda d, s: d.files(s, "big", 50, "--range", MB, "--in-order", flow=True)),
            ("fresh", "The files of a site, half of them changed since, 50 clients", "site", lambda d, s: d.turns(s, words_of_site(changed=True), 50)),
            ("many", "10,000 files of 4 KB eight folders deep, 50 clients", "deep", lambda d, s: d.files(s, "deep", 50, "--deep")),
            ("missing", "Paths that lead out of the folder, and what is looked for by those who want in, 50 clients", "1k", lambda d, s: d.turns(s, words_of_sought(s), 50)),
        ]
    whole = [(f"{name}-{clients}", f"{lane.SETS[files][0]:,} files of {size}, {clients:,} clients", files, lambda d, s, files=files, clients=clients: d.files(s, files, clients))
             for name, files, size in (("small", "1k", "1 KB"), ("middle", "64k", "64 KB"), ("large", "1m", "1 MB")) for clients in (50, 1000)]
    return [
        *whole,
        ("huge", "A file of 1 GB, one client", "big", lambda d, s: d.files(s, "big", 1, flow=True)),
        ("range", "4 KB at random places of a file of 1 GB, 50 clients", "big", lambda d, s: d.files(s, "big", 50, "--range", 4096)),
        ("fresh", "Files the client has already, 50 clients", "1k", lambda d, s: d.files(s, "1k", 50, "--since")),
        ("many", "10,000 files of 4 KB, 50 clients", "many", lambda d, s: d.files(s, "many", 50)),
        ("missing", "Files that are not there, 50 clients", "1k", lambda d, s: d.turns(s, words_of_missing(), 50)),
    ]


def one(desk, case, name, program):
    _, _, files, drive = case
    with (Tree if name == NGINX else web.Server)(program, desk.servers, desk.top / files) as server:
        return drive(desk, server)


# ---- the check

def hold(server, root, files):
    """What every server of files answers alike, whatever is its own of the rest: the bytes, their number, when they were changed and what they are;
    parts of a file; nothing where the client has it already or it is not there; the page of a folder; and nothing from outside."""
    client = http.client.HTTPConnection("127.0.0.1", server.port, timeout=10)

    def ask(path, method="GET", **headers):
        client.request(method, path, headers={name.replace("_", "-"): value for name, value in headers.items()})
        answer = client.getresponse()
        return answer.status, answer.headers, answer.read()

    def must(what, seen, wanted):
        if seen != wanted:
            server.fail(f"{what}: {str(seen)[:300]}, and it is to be {str(wanted)[:300]}")

    for path, (held, kind) in files.items():
        for method in ("GET", "HEAD"):
            status, headers, body = ask(path, method)
            must(f"{method} {path}", (status, headers["content-length"], headers["last-modified"], (headers["content-type"] or "").split(";")[0], body),
                 (200, str(len(held)), date(CHANGED), kind, held if method == "GET" else b""))
        for since, status in ((CHANGED, 304), (BEFORE, 200)):
            seen, _, body = ask(path, If_Modified_Since=date(since))
            must(f"{path}, asked for by one who has it from {date(since)}", (seen, body), (status, held if status == 200 else b""))
    path, held = "/f/data.bin", files["/f/data.bin"][0]
    size = len(held)
    for asked, first, last in (("0-9", 0, 9), ("70000-140000", 70000, 140000), (f"{size - 5}-", size - 5, size - 1), ("-7", size - 7, size - 1), (f"5-{size * 2}", 5, size - 1)):
        status, headers, body = ask(path, Range=f"bytes={asked}")
        must(f"{path}, bytes {asked}", (status, headers["content-range"], headers["content-length"], body), (206, f"bytes {first}-{last}/{size}", str(last - first + 1), held[first:last + 1]))
    must(f"{path}, bytes past its end", ask(path, Range=f"bytes={size}-")[0], 416)
    must("the page of a folder", ask("/folder/")[::2], (200, (root / "folder" / "index.html").read_bytes()))
    status, headers, _ = ask("/folder")
    must("a folder without its /", (status in (301, 307, 308), (headers["location"] or "").endswith("folder/")), (True, True))
    must("a file that is not there", ask("/f/none.bin")[0], 404)
    client.close()
    words_of_sought(server)


def write_root(top):
    """A folder with a file of each kind, and beside it one nobody is to have: path -> (its bytes, what they are)."""
    root = top / "root"
    (top / "secret.txt").parent.mkdir(parents=True, exist_ok=True)
    (top / "secret.txt").write_bytes(SECRET)
    kinds = {"page.html": "text/html", "style.css": "text/css", "app.js": "text/javascript", "data.json": "application/json", "note.txt": "text/plain", "icon.svg": "image/svg+xml",
             "picture.png": "image/png", "photo.jpg": "image/jpeg", "photo.webp": "image/webp", "letters.woff2": "font/woff2", "f/data.bin": "application/octet-stream",
             "a name with spaces.txt": "text/plain", "ünlü.txt": "text/plain", "empty.txt": "text/plain", "folder/index.html": "text/html"}
    files = {}
    for number, (name, kind) in enumerate(kinds.items()):
        held = bytes_of(number, 0 if name == "empty.txt" else 200_000 if name == "f/data.bin" else 1000 + number)
        (root / name).parent.mkdir(parents=True, exist_ok=True)
        (root / name).write_bytes(held)
        os.utime(root / name, (CHANGED, CHANGED))
        # Go sends `index.html` to its folder.
        if name != "folder/index.html":
            files["/" + quote(name)] = held, kind
    return root, files


def check(built, short):
    """The two servers that are written by hand are held to `files/check.py`, byte for byte at every edge. The other two do some things in ways of their
    own, so all four are held to what no server of files does otherwise; and, without `--short`, every case of both inputs is gone through briefly."""
    top = OUT / "check"
    shutil.rmtree(top, ignore_errors=True)
    root, files = write_root(top)
    by_hand = [f"{name.split()[0].lower()}={built[name]}" for name in ("SG", "Rust hyper") if name in built]
    if by_hand and subprocess.run([sys.executable, HERE / "check.py", *by_hand]).returncode:
        sys.exit(1)
    lane.SETS["big"] = (1, 64 * MB)
    if not short:
        write_files(top, {files for closing in (False, True) for _, _, files, _ in cases(closing)})
    desk = Desk(top, seconds=0.5, warm=0.2, small=True)

    def all_of(name, program):
        with web.Server(program, None, root) as server:
            hold(server, root, files)
        print(f"  {name} answers what it must", file=sys.stderr, flush=True)
        if not short:
            for case in [*cases(False), *cases(True)]:
                one(desk, case, name, program)
            print(f"  {name} has gone through every case", file=sys.stderr, flush=True)

    beside = {} if short or not (script := nginx()) else {NGINX: script}
    with concurrent.futures.ThreadPoolExecutor() as pool:
        wrong = [why for why in (each.exception() for each in [pool.submit(all_of, *each) for each in built.items()]) if why]
    # It is held to the cases alone: it is not one of those compared.
    for case in [*cases(False), *cases(True)] if beside else []:
        one(desk, case, NGINX, beside[NGINX])
    shutil.rmtree(top, ignore_errors=True)
    if wrong:
        sys.exit("\n".join(map(str, wrong)))


# ---- the tables

def report(result):
    # Whether what asks had time left is told below where bytes count, and not by the mark `web.report` has for answers.
    calm = lambda seen: {**seen, "share": 0} if "flow" in seen else seen
    web.report({**result, "rounds": [{name: {b: calm(seen) for b, seen in case.items()} for name, case in r.items()} for r in result["rounds"]]})
    busy = [f"{name} ({', '.join(theirs)})" for name, _ in result["cases"]
            if (theirs := [b for b in result["builds"] if "flow" in result["rounds"][0][name][b] and statistics.median(r[name][b]["share"] for r in result["rounds"]) > 0.9])]
    if busy:
        print(f"\nMegabytes a second are bounded by what asks, which had no time left, in: {'; '.join(busy)}. The server may do more.")
    if not result.get("nginx"):
        return
    print("\n### nginx beside them\n\nWith `sendfile`, as it is usually run. It is not one of those compared.\n")
    print("| | nginx | SG | |\n|---|---:|---:|---|")
    middle = lambda name, build, key: statistics.median(r[name][build][key] for r in result["rounds"])
    for name, _ in result["cases"]:
        for key in ("flow", "megabyte", "rate", "processor", "peak"):
            if key in result["rounds"][0][name][NGINX]:
                what, written, unit, _ = web.SHOWN[key]
                sg = written.format(middle(name, "SG", key) / unit) if "SG" in result["builds"] else "—"
                print(f"| {name} | {written.format(middle(name, NGINX, key) / unit)} | {sg} | {what[0].lower()}{what[1:]} |")


def self_test():
    assert bytes_of(0, 3) == b"\0\1\2" and bytes_of(36, 3) == b"\1\2\3" and len(bytes_of(5, 100_000)) == 100_000
    assert all(bytes_of(k, 600)[o] == (7 * k + o) % 251 for k in (0, 35, 36, 999) for o in (0, 1, 250, 251, 599))
    assert deep_path(4321) == "f/a/b/c/d/e/1/2/004321.bin" and deep_path(4321).count("/") == 8
    files = site()
    assert files == site() and len(files) == 98 and min(files.values()) >= 200 and max(files.values()) == 2 * MB, files
    for closing in (False, True):
        names = [case[0] for case in cases(closing)]
        assert len(names) == len(set(names)), names
    assert {name.split("-")[0] for name, *_ in cases(False)} - {"small", "middle", "large"} == {name for name, *_ in cases(True)} - {"site"}
    run = lambda rate: {"rate": rate, "processor": 20.0, "peak": 10 * MB, "share": 0.5}
    flow = lambda much, share: {"flow": much, "megabyte": 100.0, "peak": 20 * MB, "share": share}
    result = {"builds": ["SG", "Go net/http"], "cores": 4, "seconds": 10, "machine": {"system": "Linux", "architecture": "arm64"}, "nginx": "nginx/1.30",
              "cases": [("small-50", "Files of 1 KB"), ("huge", "A file of 1 GB")],
              "rounds": [{"small-50": {"SG": run(100.0), "Go net/http": run(200.0), NGINX: run(400.0)}, "huge": {"SG": flow(3000.0, 0.5), "Go net/http": flow(6000.0, 0.95), NGINX: flow(7000.0, 0.99)}}]}
    with contextlib.redirect_stdout(io.StringIO()) as written:
        report(result)
    for line in ("| Answers a second | 100 | 200 | **2.00** (Go net/http) |", "| Megabytes a second | 3,000 | 6,000 | **2.00** (Go net/http) |",
                 "| Processor for a megabyte, µs | 100.0 | 100.0 | 1.00 (Go net/http) |", "in: huge (Go net/http). The server may do more.",
                 "| small-50 | 400 | 100 | answers a second |", "| huge | 7,000 | 3,000 | megabytes a second |"):
        assert line in written.getvalue(), written.getvalue()
    assert "†" not in written.getvalue(), written.getvalue()
    print("the files are made as they are asked for, and the arithmetic of the tables holds")


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("names", nargs="*", metavar="CASE", help="only the cases whose names begin so; a whole name is that case alone")
    parser.add_argument("--linux", action="store_true", help="on Linux, in the image `sg-server`")
    parser.add_argument("--closing", action="store_true", help="the second input in place of the first")
    parser.add_argument("--check", action="store_true", help="only that every server answers what it must")
    parser.add_argument("--short", action="store_true", help="with --check: without the cases")
    parser.add_argument("--self-test", action="store_true", help="only the files and the arithmetic")
    parser.add_argument("--list", action="store_true", help="the cases, nothing started")
    parser.add_argument("--only", default="", help="only these builds, with commas between them; nginx is measured where none is named")
    parser.add_argument("--rounds", type=int, default=3)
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
                print(f"  {name:12} {what}")
        return
    if a.linux:
        programs = [(f"web-files/{Path(path).name}", folder, []) for _, how, folder, path in builds_of() if how[0] == "go"]
        settings = ("net.core.somaxconn=65535", "net.ipv4.tcp_max_syn_backlog=65535")
        # The files on a volume, whose file system is the machine's own (xfs), as those a server in a container serves: the layers of the image have no reads
        # that are told not to wait, which SG asks for first (choice 1872).
        sys.exit(measure.on_linux("trials/web_files.py", [w for w in sys.argv[1:] if w != "--linux"], programs, "web-files-runs", settings, files=65536, share=0.8,
                                  volumes=("sg-server-files:/files",)))
    if MACOS and not a.check:
        sys.exit("measured on Linux alone, where the server and what asks it each have cores of their own: --linux")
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
    if a.check:
        check(built, a.short)
        print("every server answers what it must")
        return
    top = Path("/files") if os.access("/files", os.W_OK) else OUT / "files"
    write_files(top, {case[2] for case in chosen})
    desk = Desk(top)
    os.environ["NGINX_WORKERS"] = str(len(desk.servers))
    beside = {NGINX: script} if not a.only and (script := nginx()) else {}
    seed = a.seed if a.seed is not None else random.SystemRandom().randrange(1 << 32)
    draw = random.Random(seed)
    taken = datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    rounds = []
    for i in range(a.rounds):
        seen = {}
        for case in draw.sample(chosen, len(chosen)):
            read_all(top / case[2])
            theirs = [*built.items(), *beside.items()]
            seen[case[0]] = {name: one(desk, case, name, program) for name, program in draw.sample(theirs, len(theirs))}
            print(f"  round {i + 1} of {a.rounds}: {case[0]}", file=sys.stderr, flush=True)
        rounds.append(seen)
    version = subprocess.run(["nginx", "-v"], capture_output=True, text=True, check=True).stderr.strip().removeprefix("nginx version: ") if beside else None
    result = {"cases": [case[:2] for case in chosen], "seconds": web.SECONDS, "taken": taken, "seed": seed, "closing": a.closing, "cores": len(desk.servers), "nginx": version,
              **measure.machine(), "builds": {name: " ".join(str(w).replace(str(measure.ROOT) + "/", "") for w in how) for name, how, _, _ in builds_of(built)}, "rounds": rounds}
    path = measure.OUT / "web-files-runs" / f"web-files{'-closing' if a.closing else ''}-{sys.platform}-{taken}.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(result, indent=1) + "\n", encoding="utf-8")
    print(f"  every number is in {path}", file=sys.stderr, flush=True)
    report(result)


if __name__ == "__main__":
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(1))
    main()
