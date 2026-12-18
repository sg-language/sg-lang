#!/usr/bin/env python3
"""The trial of `depot` (choices 3444-3450): the requests of a scenario made from a seed, sent by the client of
each language to the server of each, every answer held to the model below.

    python3 trials/depot/check.py [--short | --tiny] [--https] [--servers sg,go,rust] [--clients sg,go,rust] [--seed N]
    python3 trials/depot/check.py --attack [--short] [--servers sg,go,rust]
    python3 trials/depot/check.py --hostile [--short] [--clients sg,go,rust]
    python3 trials/depot/check.py --soak MINUTES [--no-sanitizers] [--servers sg,go,rust] [--clients sg,go,rust]
    python3 trials/depot/check.py --stop [--short] [--servers sg,go,rust] [--clients sg]

The builds are `sg` (compiled), `sg-i` (interpreted), `go` and `rust`. `--short` is four sessions of 60 requests,
bodies of up to 3 MB; `--tiny`, the run of `cargo test` for the interpreted ones, two sessions of 40, bodies of up
to 256 KB. Without either: 32 sessions of 300, bodies of up to 64 MB, and one session that sends 1 GB and reads
it back. What each pair does wrong is printed, and the exit code is 1. `--https` puts the front of `go/front` before
each server (choice 3467), and each client asks it over HTTPS, trusting the root it makes alone.

`--attack` runs the attack of `go/attack` on each server instead (choices 3456-3458), and prints what each did in a
table: SG's server is held to what its documents say, and each server to standing it, answering a plain request
between the parts, holding no more descriptors after it than before, and ending at SIGTERM with 0. With
`--short` SG's server is given the short limits of `server --brief`; Go's and Rust's are as they come.

`--hostile` runs each client against the server of `go/hostile` instead (choices 3466, 3467), a session for each of
its cases, the case and then a plain request, and prints what each client did in a table: SG's client is held to
what its documents say and to answering the plain request after each case. With `--short` SG's client is given 2 s
for a read and for connecting, and a case that would hold a client for ever is cut after 8 s, where it is 40.

`--soak` keeps each server running for MINUTES under the short scenario, round after round on new seeds, each round
held to the model and its store emptied after (choice 3469); it is held to its descriptors ending where they began
and, in a run of five minutes or more, its memory growing less than 5% over the second half, and prints them a minute
a line; `samples.tsv` in its folder has each round's. Unless `--no-sanitizers`,
SG's server then serves a short scenario under the sanitizers. `--stop` sends SIGTERM to each server while 5,000
requests to `/slow` are in flight, sent by SG's client with `--load` (choice 3470): each must be answered whole or
refused, and the server must end with 0 within 25 s; `--short` sends 500.

`DEPOT_BUILT` names a folder where SG's server and client are built already, `sg-server` and `sg-client`: they are
run as they are, not built again (`cargo test` builds them once for its trials).
"""

import argparse
import base64
import copy
import hashlib
import http.client
import json
import os
import random
import re
import shutil
import signal
import socket
import struct
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
# `cargo test` gives a folder of its own.
TARGET = Path(os.environ["DEPOT_TARGET"]) if os.environ.get("DEPOT_TARGET") else ROOT / "trials" / "target" / "depot"
SG = Path(os.environ["SG_COMPILER"]) if os.environ.get("SG_COMPILER") else ROOT / "interpreter" / "target" / "release" / "sg"
BUILT = Path(os.environ["DEPOT_BUILT"]) if os.environ.get("DEPOT_BUILT") else None
WINDOWS = os.name == "nt"
EXE = ".exe" if WINDOWS else ""

MASK = (1 << 64) - 1
ITEM_LIMIT = 65536
FORM_LIMIT = 1048576
BLOB_LIMIT = 1073741824
SMALL_BODY = 65536


# ---- the generator

def generated(seed, n):
    """`n` bytes of SplitMix64 from `seed`."""
    out = bytearray()
    state = seed & MASK
    pack = struct.Struct("<Q").pack
    words = (n + 7) // 8
    for _ in range(words):
        state = (state + 0x9E3779B97F4A7C15) & MASK
        z = state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & MASK
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & MASK
        out += pack(z ^ (z >> 31))
    del out[n:]
    return bytes(out)


# The generator in C, for the long runs, whose gigabytes would take Python an hour: it writes `n` bytes of the
# generator from `seed` to its output, and the model hashes them. It is built by `check.py` with the C compiler
# of the machine; without one, Python makes them.
GENERATOR_C = r"""
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#ifdef _WIN32
#include <fcntl.h>
#include <io.h>
#endif
int main(int argc, char **argv) {
    if (argc != 3) return 2;
#ifdef _WIN32
    _setmode(_fileno(stdout), _O_BINARY);
#endif
    uint64_t state = strtoull(argv[1], 0, 10), n = strtoull(argv[2], 0, 10);
    static unsigned char buffer[65536];
    while (n > 0) {
        size_t take = n < sizeof buffer ? (size_t)n : sizeof buffer;
        for (size_t i = 0; i < take; i += 8) {
            state += 0x9E3779B97F4A7C15ULL;
            uint64_t z = state;
            z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9ULL;
            z = (z ^ (z >> 27)) * 0x94D049BB133111EBULL;
            z ^= z >> 31;
            for (int k = 0; k < 8; k++) buffer[i + k] = (unsigned char)(z >> (8 * k));
        }
        if (fwrite(buffer, 1, take, stdout) != take) return 1;
        n -= take;
    }
    return fflush(stdout) != 0;
}
"""


def generator_program():
    """The generator in C, built once a run; `None` without a C compiler."""
    if not hasattr(generator_program, "built"):
        generator_program.built = None
        cc = os.environ.get("CC") or shutil.which("cc") or shutil.which("clang") or shutil.which("gcc")
        if cc:
            TARGET.mkdir(parents=True, exist_ok=True)
            source = TARGET / "generator.c"
            source.write_text(GENERATOR_C)
            out = TARGET / f"generator{EXE}"
            if subprocess.run([cc, "-O2", "-o", str(out), str(source)], capture_output=True).returncode == 0:
                generator_program.built = str(out)
    return generator_program.built


class Hashes:
    """The SHA-256 of the generator's bytes, those of more than 8 MB kept between runs."""

    def __init__(self):
        self.path = TARGET / "generated-sha256.json"
        try:
            self.known = json.loads(self.path.read_text())
        except (OSError, ValueError):
            self.known = {}


    def of(self, seed, n):
        key = f"{seed}.{n}"
        if key not in self.known:
            h = hashlib.sha256()
            feed(h, seed, n)
            self.known[key] = h.hexdigest()
            if n > 8 * 1048576:
                TARGET.mkdir(parents=True, exist_ok=True)
                self.path.write_text(json.dumps(self.known))
        return self.known[key]


def feed(h, seed, n):
    """Takes `n` bytes of the generator from `seed` into the hash `h`, from the generator in C when there is one,
    otherwise a megabyte at a time: each piece starts from the state the words before it leave, a piece being a
    whole number of words."""
    program = generator_program() if n > 65536 else None
    if program:
        with subprocess.Popen([program, str(seed), str(n)], stdout=subprocess.PIPE) as process:
            got = 0
            while piece := process.stdout.read(1048576):
                h.update(piece)
                got += len(piece)
        if process.returncode != 0 or got != n:
            sys.exit(f"check.py: the generator in C gave {got} of {n} bytes")
        return
    state = seed
    left = n
    while left > 0:
        take = min(1048576, left)
        h.update(generated(state, take))
        state = (state + 0x9E3779B97F4A7C15 * (take // 8)) & MASK
        left -= take


HASHES = Hashes()


# ---- bodies

class Body:
    """A body of a request: its pieces, bytes as they are and runs of the generator, and how it is sent."""

    def __init__(self, chunked=False):
        self.chunked = chunked
        self.pieces = []

    def text(self, data):
        if isinstance(data, str):
            data = data.encode()
        if data:
            self.pieces.append(("t", data))
        return self

    def run(self, seed, n):
        if n:
            self.pieces.append(("g", seed, n))
        return self

    def length(self):
        return sum(len(p[1]) if p[0] == "t" else p[2] for p in self.pieces)

    def field(self):
        words = []
        for p in self.pieces:
            if p[0] == "t":
                words.append("t" + base64.b64encode(p[1]).decode())
            else:
                words.append(f"g{p[1]}.{p[2]}")
        return ("C:" if self.chunked else "L:") + ",".join(words)

    def sha(self):
        h = hashlib.sha256()
        for p in self.pieces:
            if p[0] == "t":
                h.update(p[1])
            elif len(self.pieces) == 1:
                return HASHES.of(p[1], p[2])
            else:
                feed(h, p[1], p[2])
        return h.hexdigest()

    def whole(self):
        """The bytes, for a body small enough to hold."""
        out = bytearray()
        for p in self.pieces:
            out += p[1] if p[0] == "t" else generated(p[1], p[2])
        return bytes(out)


# ---- the model

def valid_id(text):
    return 1 <= len(text) <= 64 and all(c.isascii() and (c.isalnum() or c in "_-") for c in text)


def valid_number(text):
    return text is not None and 1 <= len(text) <= 18 and all(c in "0123456789" for c in text)


DEVICES = {"CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"}


def is_device(name):
    base = name.split(".", 1)[0].rstrip(" ")
    upper = base.upper() if base.isascii() else base
    if upper in DEVICES:
        return True
    head = base[:3]
    if not (head.isascii() and head.upper() in ("COM", "LPT")):
        return False
    tail = base[3:]
    return (len(tail) == 1 and tail in "0123456789") or tail in ("¹", "²", "³")


def unsafe_char(c):
    n = ord(c)
    if n < 32 or 127 <= n < 160 or c in '<>:"|?*':
        return True
    return n in (0x061C, 0x200E, 0x200F, 0xFEFF) or 0x2028 <= n <= 0x202E or 0x2066 <= n <= 0x2069


def cut(name, most):
    data = name.encode()
    if len(data) > most:
        end = most
        while end > 0 and (data[end] & 0xC0) == 0x80:
            end -= 1
        data = data[:end]
    return data.decode().rstrip(". ")


def stays_inside(part):
    if not part or part.endswith(".") or part.endswith(" "):
        return False
    if any(ord(c) < 32 or 127 <= ord(c) < 160 for c in part):
        return False
    return not is_device(part)


def safe_file_name(name):
    start = max(name.rfind("/"), name.rfind("\\")) + 1
    out = "".join("_" if unsafe_char(c) else c for c in name[start:])
    out = cut(out, 255)
    if not out:
        return None
    safe = "_" + out[1:] if out[0] == "." else out
    if not stays_inside(safe):
        device = cut("_" + safe, 255)
        return device if stays_inside(device) else None
    return safe


class Expect:
    """What a request is answered: its status, and what its body is held to."""

    def __init__(self, status, json_value=None, blob=None, ctype=None):
        self.status = status
        self.json = json_value
        self.blob = blob  # (sha256, length) of the bytes
        self.ctype = ctype


class Model:
    def __init__(self):
        self.items = {}
        self.blobs = {}
        self.requests = 0

    def answer(self, method, path, query, headers, body):
        """What the server answers, with the store changed as the server changes it."""
        self.requests += 1
        parts = path.split("/")
        if len(parts) == 3 and parts[1] in ("items", "blobs") and parts[2]:
            kind, ident = parts[1], parts[2]
            if method not in ("PUT", "GET", "DELETE"):
                return Expect(405)
            if not valid_id(ident):
                return Expect(400)
            return self.items_call(method, ident, body) if kind == "items" else self.blobs_call(method, ident, body)
        routes = {"/items": "GET", "/upload": "POST", "/form": "POST", "/gen": "GET", "/slow": "GET", "/wait": "GET", "/stats": "GET"}
        if path not in routes:
            return Expect(404)
        if method != routes[path]:
            return Expect(405)
        if path == "/items":
            return self.list(query)
        if path == "/upload":
            return self.upload(headers, body)
        if path == "/form":
            return self.form(headers, body)
        if path == "/gen":
            if not valid_number(query.get("bytes")) or not valid_number(query.get("seed")):
                return Expect(400)
            n = int(query["bytes"])
            if n > BLOB_LIMIT:
                return Expect(400)
            return Expect(200, blob=(HASHES.of(int(query["seed"]), n), n), ctype="application/octet-stream")
        if path == "/slow":
            if not valid_number(query.get("ms")) or int(query["ms"]) > 60000:
                return Expect(400)
            return Expect(200, {"slept": int(query["ms"])}, ctype="application/json")
        if path == "/wait":
            if query.get("id") is None or not valid_id(query["id"]) or not valid_number(query.get("ms")) or int(query["ms"]) > 60000:
                return Expect(400)
            item = self.items.get(query["id"])
            return Expect(200, item, ctype="application/json") if item else Expect(204)
        raise AssertionError("/stats is asked by check.py alone")

    def items_call(self, method, ident, body):
        if method == "GET":
            item = self.items.get(ident)
            return Expect(200, item, ctype="application/json") if item else Expect(404)
        if method == "DELETE":
            return Expect(204) if self.items.pop(ident, None) else Expect(404)
        if body.length() > ITEM_LIMIT:
            return Expect(413)
        try:
            value = json.loads(body.whole().decode())
        except ValueError:
            return Expect(400)
        if not valid_item(value):
            return Expect(400)
        old = self.items.get(ident)
        item = {"id": ident, "name": value["name"], "count": value["count"], "tags": value["tags"], "version": old["version"] + 1 if old else 1}
        self.items[ident] = item
        return Expect(200 if old else 201, item, ctype="application/json")

    def blobs_call(self, method, ident, body):
        if method == "GET":
            blob = self.blobs.get(ident)
            return Expect(200, blob=blob, ctype="application/octet-stream") if blob else Expect(404)
        if method == "DELETE":
            return Expect(204) if self.blobs.pop(ident, None) else Expect(404)
        if body.length() > BLOB_LIMIT:
            return Expect(413)
        old = ident in self.blobs
        blob = (body.sha(), body.length())
        self.blobs[ident] = blob
        return Expect(200 if old else 201, {"id": ident, "size": blob[1], "sha256": blob[0]}, ctype="application/json")

    def list(self, query):
        prefix = query.get("prefix", "")
        page = query.get("page", "0")
        size = query.get("size", "20")
        if not valid_number(page) or not valid_number(size) or not 1 <= int(size) <= 100:
            return Expect(400)
        ids = sorted((i for i in self.items if i.startswith(prefix)), key=lambda i: i.encode())
        start = int(page) * int(size)
        chosen = ids[start:start + int(size)]
        return Expect(200, {"total": len(ids), "items": [self.items[i] for i in chosen]}, ctype="application/json")

    def upload(self, headers, body):
        # The scenario sends well-formed bodies of parts alone: what one is, is in `parts`.
        fields, files = [], []
        for part in body.parts:
            if part[0] == "field":
                fields.append([part[1], part[2]])
            else:
                files.append({"field": part[1], "fileName": safe_file_name(part[2]), "size": part[3].length(), "sha256": part[3].sha()})
        return Expect(200, {"fields": fields, "files": files}, ctype="application/json")

    def form(self, headers, body):
        if headers.get("content-type", "").split(";")[0].strip().lower() != "application/x-www-form-urlencoded":
            return Expect(415)
        if body.length() > FORM_LIMIT:
            return Expect(413)
        values = {}
        for name, value in body.pairs:
            values.setdefault(name, []).append(value)
        return Expect(200, {"values": values}, ctype="application/json")


def valid_item(value):
    if not isinstance(value, dict):
        return False
    name, count, tags = value.get("name"), value.get("count"), value.get("tags")
    if not isinstance(name, str) or not 1 <= len(name.encode()) <= 200:
        return False
    if isinstance(count, bool) or not isinstance(count, int) or not -(1 << 63) <= count < (1 << 63):
        return False
    return isinstance(tags, list) and len(tags) <= 16 and all(isinstance(t, str) for t in tags)


# ---- the scenario

class Request:
    def __init__(self, session, method, target, headers=None, body=None):
        self.session = session
        self.method = method
        self.target = target
        self.headers = headers or {}
        self.body = body

    def line(self):
        headers = "|".join(f"{k}: {v}" for k, v in self.headers.items()) or "-"
        body = self.body.field() if self.body is not None else "-"
        return f"{self.session}\t{self.method}\t{self.target}\t{headers}\t{body}\n"


NAMES = ["tea", "a cup of tea", "çay ve simit", "日本語のテキスト", "quote \" and \\ back", "tab\tand\nline", "ünïcødé ✓", "emoji 🫖", "<b>&amp;</b>", "x" * 200]
TAGS = ["red", "green", "blue", "", "çok", "ü", "x" * 64, "a,b", "∑"]
FILE_NAMES = [
    "report.pdf", "../../etc/passwd", "a/b/c.txt", "CON", "con.txt", "COM1.log", "lpt9", "COM¹.txt", "nul .txt",
    "trailing. . ", ".hidden", "..", ".", "", "x<y>z:?*|.bin", "ünïcødé ✓.txt", "‮txt.exe", "dir/", "C:evil.txt",
    "ñ" * 140, "a" * 254 + "é", "name...", "photo.JPG", "comb.tar.gz", "LPT¹", "conin$.x", "aux.", "~$lock.docx",
]
FIELD_TEXTS = ["holiday", "", "a b c", "çok güzel", "line one\r\nline two", "&=?#%", "日本", "x" * 5000]
FORM_TEXTS = ["", "a", "two words", "a+b=c&d", "çağ", "日本語", "%41", "100%", "~!*()'", "é́"]


def query_text(pairs, rng):
    out = []
    for name, value in pairs:
        quote = (lambda s: urlquote(s, plus=True)) if rng.random() < 0.5 else (lambda s: urlquote(s, plus=False))
        out.append(f"{quote(name)}={quote(value)}")
    return "&".join(out)


def urlquote(text, plus):
    out = []
    for b in text.encode():
        c = chr(b)
        if c.isascii() and (c.isalnum() or c in "-._~"):
            out.append(c)
        elif c == " " and plus:
            out.append("+")
        else:
            out.append(f"%{b:02X}")
    return "".join(out)


def make_body(rng, size, chunked=None):
    body = Body(chunked=rng.random() < 0.5 if chunked is None else chunked)
    left = size
    while left > 0:
        take = left if rng.random() < 0.6 else rng.randint(1, left)
        if take <= 64 and rng.random() < 0.5:
            body.text(bytes(rng.getrandbits(8) for _ in range(take)))
        else:
            body.run(rng.getrandbits(40), take)
        left -= take
    return body


def item_json(rng):
    return {"name": rng.choice(NAMES), "count": rng.choice([0, 1, -1, 42, 2**53, -(2**63), 2**63 - 1, rng.randint(-10**9, 10**9)]), "tags": rng.sample(TAGS, rng.randint(0, 4))}


BAD_ITEMS = [
    b"", b"not json", b"[]", b"null", b"{}", b'{"name": "x", "count": 1}', b'{"name": "x", "tags": []}',
    b'{"count": 1, "tags": []}', b'{"name": 7, "count": 1, "tags": []}', b'{"name": "", "count": 1, "tags": []}',
    b'{"name": "x", "count": "1", "tags": []}', b'{"name": "x", "count": 1.5, "tags": []}',
    b'{"name": "x", "count": 9223372036854775808, "tags": []}', b'{"name": "x", "count": -9223372036854775809, "tags": []}',
    b'{"name": "x", "count": true, "tags": []}', b'{"name": "x", "count": 1, "tags": "a"}',
    b'{"name": "x", "count": 1, "tags": [1]}', b'{"name": "x", "count": 1, "tags": null}',
    b'{"name": "x", "count": 1, "tags": ["a","b","c","d","e","f","g","h","i","j","k","l","m","n","o","p","q"]}',
    ('{"name": "' + "y" * 201 + '", "count": 1, "tags": []}').encode(), b'{"name": "x", "count": 1, "tags": []',
    b'{"name": "x", "count": 1, "tags": []} {}',
]


def session(rng, s, steps, most, big):
    """The requests of session `s`, and the model's answer to each, in order."""
    model = Model()
    prefix = f"s{s}-"
    ids = [f"{prefix}{n}" for n in range(12)] + [f"{prefix}a", f"{prefix}A", f"{prefix}_", f"{prefix}-z"]
    requests = []

    def add(method, target, headers=None, body=None, path=None, query=None):
        request = Request(s, method, target, headers, body)
        # What the model is asked: replayed for each pair, as the requests a server did not serve are left out.
        request.call = (method, path if path is not None else target.split("?")[0], dict(query or {}), headers or {}, body)
        requests.append(request)
        request.expect = model.answer(*request.call)
        expects.append(request.expect)

    expects = []
    if big:
        size = BLOB_LIMIT
        add("PUT", f"/blobs/{prefix}big", body=Body(chunked=False).run(7, size))
        add("GET", f"/blobs/{prefix}big")
        add("GET", f"/gen?bytes={size}&seed=11", query={"bytes": str(size), "seed": "11"})
        add("DELETE", f"/blobs/{prefix}big")
        return requests, expects, model

    def size_of():
        r = rng.random()
        if r < 0.3:
            return rng.choice([0, 1, 7, 8, 9, 4095, 4096, 65535, 65536, 65537])
        if r < 0.85:
            return rng.randint(0, 300000)
        return rng.randint(0, most)

    for _ in range(steps):
        kind = rng.choices(
            ["put", "bad", "large", "get", "delete", "list", "badlist", "blob", "getblob", "delblob", "upload", "form", "formtype",
             "formlarge", "gen", "slow", "wait", "badid", "nopath", "method"],
            [14, 5, 2, 10, 5, 6, 2, 6, 5, 2, 5, 4, 1, 1, 4, 2, 3, 3, 2, 2])[0]
        ident = rng.choice(ids)
        if kind == "put":
            data = json.dumps(item_json(rng), ensure_ascii=rng.random() < 0.5)
            if rng.random() < 0.2:
                data = data[:-1] + ', "extra": {"deep": [1, 2, {"x": null}]}}'
            add("PUT", f"/items/{ident}", {"content-type": "application/json"}, Body(rng.random() < 0.3).text(data))
        elif kind == "bad":
            add("PUT", f"/items/{ident}", {"content-type": "application/json"}, Body(rng.random() < 0.3).text(rng.choice(BAD_ITEMS)))
        elif kind == "large":
            add("PUT", f"/items/{ident}", {"content-type": "application/json"}, make_body(rng, ITEM_LIMIT + rng.randint(1, 60000)))
        elif kind == "get":
            add("GET", f"/items/{ident}")
        elif kind == "delete":
            add("DELETE", f"/items/{ident}")
        elif kind == "list":
            query = {"prefix": prefix + rng.choice(["", "", "1", "a", "_", "-"])}
            if rng.random() < 0.6:
                query["page"] = str(rng.randint(0, 3))
            if rng.random() < 0.6:
                query["size"] = str(rng.choice([1, 2, 3, 5, 20, 100]))
            add("GET", "/items?" + query_text(list(query.items()), rng), path="/items", query=query)
        elif kind == "badlist":
            query = {"prefix": prefix, rng.choice(["page", "size"]): rng.choice(["x", "-1", "+1", "", "1.5", "0x10", "1234567890123456789"])}
            if "size" in query and rng.random() < 0.5:
                query["size"] = rng.choice(["0", "101"])
            add("GET", "/items?" + query_text(list(query.items()), rng), path="/items", query=query)
        elif kind == "blob":
            add("PUT", f"/blobs/{ident}", {"content-type": "application/octet-stream"}, make_body(rng, size_of()))
        elif kind == "getblob":
            add("GET", f"/blobs/{ident}")
        elif kind == "delblob":
            add("DELETE", f"/blobs/{ident}")
        elif kind == "upload":
            boundary = "----depot" + "".join(rng.choice("abcdefghijklmnopqrstuvwxyz0123456789'()+_,-./=?") for _ in range(rng.randint(1, 40)))
            body = Body(chunked=rng.random() < 0.5)
            body.parts = []
            body.text(rng.choice(["", "a preamble\r\n"]))
            for _ in range(rng.randint(0, 5)):
                name = rng.choice(["title", "note", "a b", "file", "çay", "x"])
                body.text(f"--{boundary}\r\n")
                if rng.random() < 0.5:
                    value = rng.choice(FIELD_TEXTS)
                    body.text(f'content-disposition: form-data; name="{name}"\r\n\r\n{value}\r\n')
                    body.parts.append(("field", name, value))
                else:
                    file_name = rng.choice(FILE_NAMES)
                    body.text(f'content-disposition: form-data; name="{name}"; filename="{file_name}"\r\ncontent-type: application/octet-stream\r\n\r\n')
                    content = make_body(rng, size_of() // 4)
                    for p in content.pieces:
                        body.pieces.append(p)
                    body.text("\r\n")
                    body.parts.append(("file", name, file_name, content))
            body.text(f"--{boundary}--\r\n")
            add("POST", "/upload", {"content-type": f'multipart/form-data; boundary="{boundary}"' if rng.random() < 0.5 else f"multipart/form-data; boundary={quote_boundary(boundary)}"}, body)
        elif kind in ("form", "formtype"):
            pairs = [(rng.choice(["a", "b", "name", "çay", "x y", "k&v"]), rng.choice(FORM_TEXTS)) for _ in range(rng.randint(0, 6))]
            body = Body(rng.random() < 0.3).text(query_text(pairs, rng))
            body.pairs = pairs
            ctype = "application/x-www-form-urlencoded" if kind == "form" else rng.choice(["text/plain", "application/json", "multipart/form-data; boundary=x"])
            add("POST", "/form", {"content-type": ctype}, body)
        elif kind == "formlarge":
            pairs = [("big", "z" * (FORM_LIMIT + rng.randint(1, 50000)))]
            body = Body(rng.random() < 0.5).text(query_text(pairs, rng))
            body.pairs = pairs
            add("POST", "/form", {"content-type": "application/x-www-form-urlencoded"}, body)
        elif kind == "gen":
            n, seed = size_of(), rng.getrandbits(40)
            if rng.random() < 0.1:
                query = {"bytes": rng.choice(["", "x", "-1", str(BLOB_LIMIT + 1), "1e3"]), "seed": str(seed)}
            else:
                query = {"bytes": str(n), "seed": str(seed)}
            add("GET", "/gen?" + query_text(list(query.items()), rng), path="/gen", query=query)
        elif kind == "slow":
            query = {"ms": rng.choice(["0", "1", "15", "30", "60001", "x"])}
            add("GET", "/slow?" + query_text(list(query.items()), rng), path="/slow", query=query)
        elif kind == "wait":
            # An id of the session's own, so that its answer does not depend on the others: there or not, it
            # stays so while it is waited for.
            query = {"id": ident, "ms": rng.choice(["0", "20", "50"])}
            if rng.random() < 0.1:
                query["id"] = rng.choice(["", "a b", "x" * 65])
            add("GET", "/wait?" + query_text(list(query.items()), rng), path="/wait", query=query)
        elif kind == "badid":
            bad = rng.choice(["a.b", "x%20y", "y" * 65, "%C3%A7", "a%2Fb", "*", "a:b"])
            # Each is no id once its escapes are decoded, a `%2F` too.
            add(rng.choice(["GET", "PUT", "DELETE"]), f"/{rng.choice(['items', 'blobs'])}/{bad}", body=Body().text("{}") if rng.random() < 0.3 else None)
        elif kind == "nopath":
            add(rng.choice(["GET", "POST"]), rng.choice(["/", "/item", "/items/a/b", "/genx", "/stats/x", "/blobs"]))
        elif kind == "method":
            target, path = rng.choice([("/items/" + ident, None), ("/gen?bytes=1&seed=1", "/gen"), ("/upload", None), ("/form", None), ("/items", None)])
            method = rng.choice(["POST", "PATCH"]) if path is None and target.startswith("/items/") else rng.choice(["PUT", "DELETE"])
            add(method, target, path=path)
    return requests, expects, model


def quote_boundary(boundary):
    # A boundary with a character a token does not take is sent quoted.
    if all(c.isalnum() or c in "'+_-." for c in boundary):
        return boundary
    return f'"{boundary}"'


SIZES = {"tiny": (2, 40, 262144), "short": (4, 60, 3 * 1048576), "full": (32, 300, 64 * 1048576)}


def scenario(seed, size):
    sessions, steps, most = SIZES[size]
    all_requests, all_expects, models = [], [], []
    for s in range(sessions):
        rng = random.Random(seed * 1000003 + s)
        requests, expects, model = session(rng, s, steps, most, False)
        all_requests.append(requests)
        all_expects.append(expects)
        models.append(model)
    if size == "full":
        requests, expects, model = session(random.Random(seed), sessions, 0, 0, True)
        all_requests.append(requests)
        all_expects.append(expects)
        models.append(model)
    return all_requests, all_expects, models


# ---- the run

def build(names):
    TARGET.mkdir(parents=True, exist_ok=True)
    programs = {}
    for name in names:
        if name == "sg":
            for side in ("server", "client"):
                if BUILT:
                    out = BUILT / f"sg-{side}{EXE}"
                    if not out.is_file():
                        sys.exit(f"check.py: DEPOT_BUILT has no {out.name}")
                else:
                    out = TARGET / f"sg-{side}{EXE}"
                    run([str(SG), "build", str(HERE / "sg" / f"{side}.sg"), "--release", "-o", str(out)])
                programs[("sg", side)] = [str(out)]
        elif name == "sg-i":
            for side in ("server", "client"):
                programs[("sg-i", side)] = [str(SG), str(HERE / "sg" / f"{side}.sg")]
        elif name == "go":
            for side in ("server", "client"):
                out = TARGET / f"go-{side}{EXE}"
                run(["go", "build", "-o", str(out), f"./{side}"], cwd=HERE / "go")
                programs[("go", side)] = [str(out)]
        elif name == "rust":
            run(["cargo", "build", "--release", "--quiet", "--manifest-path", str(HERE / "rust" / "Cargo.toml"), "--target-dir", str(TARGET / "rust")])
            for side in ("server", "client"):
                programs[("rust", side)] = [str(TARGET / "rust" / "release" / f"depot-{side}{EXE}")]
        else:
            sys.exit(f"check.py: no build {name}: sg, sg-i, go or rust")
    return programs


def run(argv, cwd=None):
    done = subprocess.run(argv, cwd=cwd, capture_output=True, timeout=1800)
    if done.returncode != 0:
        sys.exit(f"check.py: {' '.join(argv)} failed:\n{done.stdout.decode(errors='replace')}{done.stderr.decode(errors='replace')}")


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def wait_for(port, process, seconds):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        if process.poll() is not None:
            return False
        try:
            with socket.create_connection(("127.0.0.1", port), timeout=1):
                return True
        except OSError:
            time.sleep(0.02)
    return False


def held(expect, line, request):
    """What is wrong with an answer, or None."""
    fields = line.rstrip("\n").split("\t")
    if len(fields) != 6:
        return f"a line that is not six fields: {line!r}"
    _, _, status, ctype, body, sent = fields
    if status == "E":
        return f"failed: {ctype} {body}"
    if int(status) != expect.status:
        return f"status {status}, the model {expect.status}" + (f" ({decoded(body)[:200]!r})" if body.startswith("b") else "")
    if request.body is not None:
        want = f"{request.body.sha()}.{request.body.length()}"
        if sent != want:
            return f"sent {sent}, the model {want}"
    if expect.ctype is not None and ctype.split(";")[0].strip().lower() != expect.ctype:
        return f"content-type {ctype}, the model {expect.ctype}"
    if expect.status == 204 and body != "b":
        return f"a body after 204: {body}"
    if expect.json is not None:
        if not body.startswith("b"):
            return f"a JSON answer of {body}"
        try:
            value = json.loads(decoded(body))
        except ValueError:
            return f"not JSON: {decoded(body)[:200]!r}"
        if value != expect.json:
            return f"JSON {json.dumps(value)[:400]}, the model {json.dumps(expect.json)[:400]}"
    if expect.blob is not None:
        sha, n = expect.blob
        got = body[1:].split(".")[0] if body.startswith("h") else None
        if body.startswith("b"):
            data = base64.b64decode(body[1:])
            if n > SMALL_BODY or len(data) != n or hashlib.sha256(data).hexdigest() != sha:
                return f"{len(data)} bytes, the model {n} of {sha[:16]}"
        elif got != sha or int(body.split(".")[1]) != n or n <= SMALL_BODY:
            return f"bytes {body}, the model {sha}.{n}"
    return None


def decoded(body):
    return base64.b64decode(body[1:]).decode(errors="replace")


# The servers that close a connection after answering a request whose body they did not read, without
# saying `connection: close`: a request a client sends next on it may be reset, and is then not served.
# axum, on hyper, does so; SG's server reads what is left first (3454), and Go's up to 256 KB.
CLOSES_ON_UNREAD = {"rust"}


def started(server, programs, work, extra=()):
    """Starts a server with its store in `work`: its process, its port and its log, open."""
    store = work / "store"
    store.mkdir(parents=True)
    port = free_port()
    log = open(work / "server.log", "wb")
    process = subprocess.Popen(programs[(server, "server")] + [str(port), str(store)] + list(extra), stdout=log, stderr=subprocess.STDOUT,
                               creationflags=subprocess.CREATE_NEW_PROCESS_GROUP if WINDOWS else 0)
    return process, port, log


def write_scenario(path, requests):
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        for session_requests in requests:
            for r in session_requests:
                f.write(r.line())


def played(server, client, programs, work, requests, size, base, trust):
    """Has the client send the scenario to a server that runs, and holds each answer to the model: the problems,
    the models as the answers left them, how many requests were reset as `CLOSES_ON_UNREAD` says and how many of
    those may have been counted or not, and the seconds it took."""
    path = work / "scenario.tsv"
    write_scenario(path, requests)
    problems = []
    resets = uncertain = 0
    # A body the server answered with an error is one it may not have read to its end, and the connection it came
    # on may be closed after it; the sessions share the client's connections, so the request reset may be any
    # session's, but each such close resets one request at most.
    unread = sum(1 for rs in requests for r in rs if r.body is not None and r.expect.status >= 400)
    out = work / "answers.tsv"
    started_at = time.monotonic()
    try:
        done = subprocess.run(programs[(client, "client")] + [base, str(path), str(out)] + trust, capture_output=True, timeout=7200 if size == "full" else 600)
    except subprocess.TimeoutExpired:
        return ["the client did not end in its time"], [], 0, 0, time.monotonic() - started_at
    took = time.monotonic() - started_at
    if done.returncode != 0:
        problems.append(f"the client ended with {done.returncode}: {done.stderr.decode(errors='replace')[-2000:]}")
    lines = out.read_text(encoding="utf-8").splitlines(keepends=True) if out.exists() else []
    at = 0
    models = []
    for s, session_requests in enumerate(requests):
        model = Model()
        models.append(model)
        for i, r in enumerate(session_requests):
            if at >= len(lines):
                problems.append(f"{s}.{i} {r.method} {r.target}: no answer written")
                break
            line = lines[at]
            at += 1
            if not line.startswith(f"{s}\t{i}\t"):
                problems.append(f"{s}.{i}: the line {line[:80]!r} out of its order")
                break
            if line.split("\t")[2] == "E" and server in CLOSES_ON_UNREAD and resets < unread:
                resets += 1
                before = copy.deepcopy(model)
                e = model.answer(*r.call)
                if r.body is not None and e.status >= 400:
                    # The refusal itself, its answer lost as the client still sent: it changed nothing,
                    # and the server may have counted it or not.
                    uncertain += 1
                else:
                    model = models[s] = before
                continue
            e = model.answer(*r.call)
            wrong = held(e, line, r)
            if wrong:
                problems.append(f"{s}.{i} {r.method} {r.target[:100]}: {wrong}")
    return problems, models, resets, uncertain, took


def asked(port, method, target):
    """The status and the JSON of a request check.py asks itself."""
    conn = http.client.HTTPConnection("127.0.0.1", port, timeout=30)
    try:
        conn.request(method, target)
        answer = conn.getresponse()
        data = answer.read()
        return answer.status, json.loads(data) if data else None
    finally:
        conn.close()


def stats_held(port, want, uncertain, problems):
    """Holds `/stats` to `want`, its requests within `uncertain` below: what the server counted."""
    want = dict(want, refused=0, aborted=0)
    try:
        _, got = asked(port, "GET", "/stats")
        # Those that may have been served or not.
        if isinstance(got, dict) and want["requests"] - uncertain <= got.get("requests", -1) <= want["requests"]:
            want["requests"] = got["requests"]
        if got != want:
            problems.append(f"/stats {got}, the model {want}")
        return got.get("requests", 0) if isinstance(got, dict) else 0
    except (OSError, ValueError) as e:
        problems.append(f"/stats: {e}")
        return 0


def folder_held(store, models, problems):
    blobs = {}
    for m in models:
        blobs.update(m.blobs)
    # A blob's file is named by the hex of its id: macOS and Windows take `a` and `A` for one name.
    files = sorted(p.name for p in store.iterdir())
    if files != sorted(name.encode().hex() for name in blobs):
        problems.append(f"the folder holds {files[:10]}..., the model {sorted(name.encode().hex() for name in blobs)[:10]}...")
        return
    for name, (sha, n) in blobs.items():
        h = hashlib.sha256()
        with open(store / name.encode().hex(), "rb") as f:
            while chunk := f.read(1048576):
                h.update(chunk)
        if h.hexdigest() != sha:
            problems.append(f"the file {name} is not the model's")


def pair(server, client, programs, requests, size, front=None):
    """Runs one pair: the problems found, as lines, and how many requests were reset as `CLOSES_ON_UNREAD` says."""
    work = TARGET / f"{server}-{client}"
    shutil.rmtree(work, ignore_errors=True)
    process, port, log = started(server, programs, work)
    problems = []
    resets = 0
    base, trust, fronting = f"http://127.0.0.1:{port}", [], None
    if front is not None:
        front_port = free_port()
        ca = work / "front-ca.pem"
        fronting = subprocess.Popen([str(front), str(front_port), str(port), str(ca)], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        base, trust = f"https://127.0.0.1:{front_port}", ["--ca", str(ca)]
    try:
        if not wait_for(port, process, 60):
            return [f"the server did not listen at {port}: {(work / 'server.log').read_text(errors='replace')[-2000:]}"], 0
        if fronting is not None and not wait_for(front_port, fronting, 30):
            return ["the front did not listen"], 0
        problems, models, resets, uncertain, took = played(server, client, programs, work, requests, size, base, trust)
        # What is stored, asked once the client is done.
        want = {"requests": sum(m.requests for m in models) + 1, "items": sum(len(m.items) for m in models), "blobs": sum(len(m.blobs) for m in models)}
        stats_held(port, want, uncertain, problems)
        folder_held(work / "store", models, problems)
        said = f", {resets} reset after a body it did not read" if resets else ""
        over = " over HTTPS" if front is not None else ""
        print(f"  {server} <- {client}{over}: {sum(len(rs) for rs in requests)} requests in {took:.1f} s{said}", flush=True)
    finally:
        if fronting is not None:
            fronting.kill()
            fronting.wait()
        stop(process, work, problems)
        log.close()
    return problems, resets


def stop(process, work, problems):
    """Ends the server with SIGTERM (Ctrl-Break on Windows), which it must end at with 0 within 30 s."""
    if process.poll() is not None:
        return
    if WINDOWS:
        process.send_signal(signal.CTRL_BREAK_EVENT)
    else:
        process.send_signal(signal.SIGTERM)
    try:
        code = process.wait(timeout=30)
        if code != 0 and not WINDOWS:
            problems.append(f"the server ended with {code} at SIGTERM: {(work / 'server.log').read_text(errors='replace')[-2000:]}")
    except subprocess.TimeoutExpired:
        process.kill()
        problems.append("the server did not end at SIGTERM within 30 s")


# ---- what the servers hold, from outside (choice 3468)

def descriptors(pid):
    """The descriptors a process holds open, or None where they are not counted."""
    if sys.platform.startswith("linux"):
        try:
            return len(os.listdir(f"/proc/{pid}/fd"))
        except OSError:
            return None
    if sys.platform == "darwin":
        try:
            listed = subprocess.run(["lsof", "-n", "-P", "-p", str(pid)], capture_output=True, timeout=60).stdout.decode(errors="replace")
        except (OSError, subprocess.TimeoutExpired):
            return None
        # The descriptors are numbers, with their mode after them (`12u`).
        return sum(1 for line in listed.splitlines() if len(line.split()) > 3 and line.split()[3][0].isdigit()) or None
    return None


def memory(pid):
    """The resident memory of a process in KB, or None where it is not read."""
    if sys.platform.startswith("linux"):
        try:
            for line in open(f"/proc/{pid}/status"):
                if line.startswith("VmRSS:"):
                    return int(line.split()[1])
        except OSError:
            return None
        return None
    if sys.platform == "darwin":
        try:
            return int(subprocess.run(["ps", "-o", "rss=", "-p", str(pid)], capture_output=True, timeout=30).stdout.split()[0])
        except (OSError, subprocess.TimeoutExpired, ValueError, IndexError):
            return None
    return None


def raise_open_files():
    """Raises the limit of open files of check.py, and so of what it starts, to the most the system allows: the
    clients and Rust's server do not raise their own, and the stop holds thousands of connections."""
    if WINDOWS:
        return
    import resource
    soft, hard = resource.getrlimit(resource.RLIMIT_NOFILE)
    most = hard
    if sys.platform == "darwin":
        try:
            most = min(most, int(subprocess.run(["sysctl", "-n", "kern.maxfilesperproc"], capture_output=True).stdout))
        except ValueError:
            pass
    if most == resource.RLIM_INFINITY or most > 1048576:
        most = 1048576
    if soft < most:
        try:
            resource.setrlimit(resource.RLIMIT_NOFILE, (most, hard))
        except (ValueError, OSError):
            pass


# ---- a run of hours (choice 3469)

def emptied(port, models):
    """Deletes what the models hold, so that the next round starts on an empty store: the requests sent."""
    sent = 0
    for m in models:
        for kind, names in (("items", list(m.items)), ("blobs", list(m.blobs))):
            for name in names:
                status, _ = asked(port, "DELETE", f"/{kind}/{name}")
                sent += 1
                if status != 204:
                    raise OSError(f"DELETE /{kind}/{name} was {status}")
    return sent


def settled(pid, begin):
    """The descriptors of a server once the connections of a round are closed: what it held at the start, or what
    it holds after 5 s."""
    deadline = time.monotonic() + 5
    while True:
        now = descriptors(pid)
        if now is None or begin is None or now <= begin or time.monotonic() > deadline:
            return now
        time.sleep(0.1)


def steady(pid):
    """The descriptors of a server that has just started, once the connection `wait_for` made to it has closed: the
    same count twice, 300 ms apart, or what it holds after 5 s."""
    deadline = time.monotonic() + 5
    last = descriptors(pid)
    while time.monotonic() < deadline:
        time.sleep(0.3)
        now = descriptors(pid)
        if now == last:
            return now
        last = now
    return last


def soaked(server, clients, programs, minutes, seed):
    """Runs scenarios on one server, one after another with new seeds, for `minutes`: the samples, as (seconds, KB,
    descriptors) after each round, and the problems."""
    work = TARGET / f"soak-{server}"
    shutil.rmtree(work, ignore_errors=True)
    process, port, log = started(server, programs, work)
    problems, samples = [], []
    try:
        if not wait_for(port, process, 60):
            return [], [f"the server did not listen at {port}: {(work / 'server.log').read_text(errors='replace')[-2000:]}"]
        begin = steady(process.pid)
        samples.append((0.0, memory(process.pid), begin))
        counted = 0
        rounds = 0
        started_at = time.monotonic()
        while time.monotonic() - started_at < minutes * 60:
            client = clients[rounds % len(clients)]
            requests, _, _ = scenario(seed + rounds, "short")
            found, models, _, uncertain, _ = played(server, client, programs, work, requests, "short", f"http://127.0.0.1:{port}", [])
            found = [f"round {rounds} ({client}, seed {seed + rounds}): {p}" for p in found]
            want = {"requests": counted + sum(m.requests for m in models) + 1, "items": sum(len(m.items) for m in models), "blobs": sum(len(m.blobs) for m in models)}
            counted = stats_held(port, want, uncertain, found)
            folder_held(work / "store", models, found)
            try:
                counted += emptied(port, models) + 1
            except OSError as e:
                found.append(f"round {rounds}: {e}")
            stats_held(port, {"requests": counted, "items": 0, "blobs": 0}, 0, found)
            problems.extend(found)
            rounds += 1
            samples.append((time.monotonic() - started_at, memory(process.pid), settled(process.pid, begin)))
            with open(work / "samples.tsv", "a") as f:
                f.write("%.1f\t%s\t%s\n" % samples[-1])
            if found:
                break
        print(f"  {server}: {rounds} rounds, {counted} requests in {time.monotonic() - started_at:.0f} s", flush=True)
        problems.extend(soak_held(samples))
    finally:
        stop(process, work, problems)
        log.close()
    return samples, problems


# A soak shorter is not held to its memory: each of the three servers grows for its first two or three minutes,
# its allocator taking pages it keeps, before its memory levels off, and a shorter run cannot tell that from a leak.
WARMED_MINUTES = 5


def soak_held(samples):
    """Holds the samples of a soak: the descriptors end where they began, and, for a run of `WARMED_MINUTES` or
    more, the memory grows less than 5% over the second half, once it has warmed."""
    problems = []
    begin, end = samples[0][2], samples[-1][2]
    if begin is not None and end is not None and end > begin:
        problems.append(f"the server held {begin} descriptors at the start and {end} at the end")
    total = samples[-1][0]
    half = next((m for t, m, _ in samples if t >= total / 2), None)
    last = samples[-1][1]
    if total >= WARMED_MINUTES * 60 and half and last and last > half * 1.05:
        problems.append(f"its memory grew from {half} KB to {last} KB over the second half")
    return problems


def sanitized(programs):
    """SG's server built under the sanitizers of addresses and of threads: their names in `programs`."""
    names = []
    builds = [("sg-address", ["-O1", "-g", "-fsanitize=address,undefined", "-fno-sanitize-recover=all"])]
    if not WINDOWS:
        builds.append(("sg-thread", ["-O1", "-g", "-fsanitize=thread"]))
    for name, flags in builds:
        out = TARGET / f"{name}-server{EXE}"
        run([str(SG), "build", str(HERE / "sg" / "server.sg"), "-o", str(out), "--"] + flags)
        programs[(name, "server")] = [str(out)]
        names.append(name)
    return names


SANITIZER_SAID = re.compile(r"ERROR: AddressSanitizer|WARNING: ThreadSanitizer|runtime error:|LeakSanitizer|never given back")


def soak(servers, clients, minutes, seed, sanitizers):
    programs = build(sorted(set(servers) | set(clients)))
    results, failed = {}, False
    for server in servers:
        samples, problems = soaked(server, clients, programs, minutes, seed)
        results[server] = samples
        if problems:
            failed = True
            print(f"{server}: {len(problems)} wrong", flush=True)
            for p in problems[:40]:
                print(f"    {p}", flush=True)
    if sanitizers and "sg" in servers:
        for name in sanitized(programs):
            requests, _, _ = scenario(seed, "short")
            problems, _ = pair(name, clients[0], programs, requests, "short")
            said = [line for line in (TARGET / f"{name}-{clients[0]}" / "server.log").read_text(errors="replace").splitlines() if SANITIZER_SAID.search(line)]
            problems += [f"the sanitizer: {line}" for line in said[:20]]
            if problems:
                failed = True
                print(f"{name}: {len(problems)} wrong", flush=True)
                for p in problems[:40]:
                    print(f"    {p}", flush=True)
    # A line for each minute: the last sample within it.
    print("\n| Minute | " + " | ".join(f"{s} KB | {s} fds" for s in servers) + " |")
    print("|---|" + "---|---|" * len(servers))
    minutes_seen = sorted({int(t // 60) for samples in results.values() for t, _, _ in samples})
    for minute in minutes_seen:
        cells = []
        for server in servers:
            within = [(m, f) for t, m, f in results[server] if int(t // 60) == minute]
            m, f = within[-1] if within else ("-", "-")
            cells += [str(m if m is not None else "-"), str(f if f is not None else "-")]
        print(f"| {minute} | " + " | ".join(cells) + " |")
    print()
    if failed:
        sys.exit(1)
    print(f"depot: {len(servers)} servers soaked for {minutes:g} minutes")


# ---- the stop (choice 3470)

def stopped_under_load(server, programs, client, count, ms):
    """Stops one server with SIGTERM while `count` requests to `/slow` are in flight: a row of the table, and the
    problems."""
    work = TARGET / f"stop-{server}"
    shutil.rmtree(work, ignore_errors=True)
    process, port, log = started(server, programs, work)
    problems = []
    row = {"in flight": 0, "whole": 0, "refused": 0, "broken": 0, "exit": "-", "seconds": "-", "fds before": "-", "fds in flight": "-", "fds last seen": "-"}
    loading = None
    try:
        if not wait_for(port, process, 60):
            return row, [f"the server did not listen at {port}: {(work / 'server.log').read_text(errors='replace')[-2000:]}"]
        row["fds before"] = descriptors(process.pid)
        out = work / "load.tsv"
        loading = subprocess.Popen(programs[(client, "client")] + [f"http://127.0.0.1:{port}", "--load", str(count), f"/slow?ms={ms}", str(out)],
                                   stdout=subprocess.DEVNULL, stderr=open(work / "client.log", "wb"))
        # In flight once the server has counted them all, each of its own asks of /stats with them.
        asks = 0
        deadline = time.monotonic() + 60
        while True:
            _, got = asked(port, "GET", "/stats")
            asks += 1
            if got["requests"] - asks >= count:
                break
            if time.monotonic() > deadline:
                problems.append(f"only {got['requests'] - asks} of {count} requests came in 60 s")
                break
            time.sleep(0.05)
        row["in flight"] = got["requests"] - asks
        row["fds in flight"] = descriptors(process.pid)
        if WINDOWS:
            process.send_signal(signal.CTRL_BREAK_EVENT)
        else:
            process.send_signal(signal.SIGTERM)
        stopped_at = time.monotonic()
        last = None
        while process.poll() is None and time.monotonic() - stopped_at < 60:
            seen = descriptors(process.pid)
            if seen is not None:
                last = seen
            time.sleep(0.1)
        if process.poll() is None:
            process.kill()
            problems.append("the server did not end within 60 s of SIGTERM")
        took = time.monotonic() - stopped_at
        row["exit"], row["seconds"], row["fds last seen"] = process.wait(), f"{took:.1f}", last if last is not None else "-"
        if row["exit"] != 0 and not WINDOWS:
            problems.append(f"the server ended with {row['exit']} at SIGTERM: {(work / 'server.log').read_text(errors='replace')[-2000:]}")
        # Its shutdownTimeout, 25 s for the three, and a second.
        if took > 26:
            problems.append(f"the server took {took:.1f} s to end, past its 25 s")
        loading.wait(timeout=120)
        lines = out.read_text(encoding="utf-8").splitlines() if out.exists() else []
        if len(lines) != count:
            problems.append(f"the client wrote {len(lines)} lines of {count}")
        for line in lines:
            _, status, body = line.split("\t", 2)
            if status == "200" and slept(body) == ms:
                row["whole"] += 1
            elif status == "E" and "refused" in body.lower():
                row["refused"] += 1
            else:
                row["broken"] += 1
                if row["broken"] <= 10:
                    problems.append(f"a request was {status} {body[:200]}")
        if row["broken"]:
            problems.append(f"{row['broken']} requests were cut or failed")
    finally:
        if loading is not None and loading.poll() is None:
            loading.kill()
        if process.poll() is None:
            process.kill()
            process.wait()
        log.close()
    return row, problems


def slept(body):
    try:
        return json.loads(body).get("slept")
    except (ValueError, AttributeError):
        return None


def stop_run(servers, client, count, ms):
    programs = build(sorted(set(servers) | {client}))
    rows, failed = {}, False
    for server in servers:
        row, problems = stopped_under_load(server, programs, client, count, ms)
        rows[server] = row
        print(f"  {server}: {row['whole']} of {count} answered whole, ended with {row['exit']} after {row['seconds']} s", flush=True)
        if problems:
            failed = True
            print(f"{server}: {len(problems)} wrong", flush=True)
            for p in problems[:20]:
                print(f"    {p}", flush=True)
    columns = list(next(iter(rows.values())).keys())
    print("\n| | " + " | ".join(servers) + " |")
    print("|---|" + "---|" * len(servers))
    for column in columns:
        print(f"| {column} | " + " | ".join(str(rows[s][column]) for s in servers) + " |")
    print()
    if failed:
        sys.exit(1)
    print(f"depot: {len(servers)} servers stopped in order under {count} requests")


# ---- the attack

def attacked(server, programs, attacker, brief):
    """Runs the attack on one server: what it did in each case, as {case: (got, want, ok)}, and the problems."""
    work = TARGET / f"attack-{server}"
    shutil.rmtree(work, ignore_errors=True)
    store = work / "store"
    store.mkdir(parents=True)
    port = free_port()
    sg = server in ("sg", "sg-i")
    log = open(work / "server.log", "wb")
    argv = programs[(server, "server")] + [str(port), str(store)] + (["--brief"] if brief and sg else [])
    process = subprocess.Popen(argv, stdout=log, stderr=subprocess.STDOUT, creationflags=subprocess.CREATE_NEW_PROCESS_GROUP if WINDOWS else 0)
    problems, cases = [], {}
    try:
        if not wait_for(port, process, 60):
            return {}, [f"the server did not listen at {port}: {(work / 'server.log').read_text(errors='replace')[-2000:]}"]
        argv = [str(attacker), str(port), "--pid", str(process.pid)] + (["--brief"] if brief else []) + (["--expect", "sg"] if sg else [])
        started = time.monotonic()
        try:
            done = subprocess.run(argv, capture_output=True, timeout=600 if brief else 3600)
        except subprocess.TimeoutExpired:
            return {}, ["the attack did not end in its time"]
        lines = done.stdout.decode(errors="replace").splitlines()
        stood = False
        for line in lines:
            fields = line.split("\t")
            if fields[0] == "stood":
                stood = fields[1] == "true"
                if not stood:
                    problems.append(f"it did not stand: {fields[2] if len(fields) > 2 else ''}")
            elif fields[0] == "descriptors":
                cases[fields[0]] = (fields[1], None, True)
            elif len(fields) >= 2:
                got, want = fields[1], fields[2] if len(fields) > 2 else None
                ok = len(fields) < 4 or fields[3] == "ok"
                cases[fields[0]] = (got, want, ok)
                if not ok:
                    problems.append(f"{fields[0]}: {got}, its documents {want}")
        if not stood and not problems:
            problems.append(f"the attack ended with {done.returncode}: {done.stderr.decode(errors='replace')[-2000:]}")
        print(f"  {server}: {len(cases)} cases in {time.monotonic() - started:.1f} s", flush=True)
    finally:
        stop(process, work, problems)
        log.close()
    return cases, problems


def attack(servers, brief):
    programs = build(sorted(set(servers)))
    attacker = TARGET / f"go-attack{EXE}"
    run(["go", "build", "-o", str(attacker), "./attack"], cwd=HERE / "go")
    results, failed = {}, False
    for server in servers:
        cases, problems = attacked(server, programs, attacker, brief)
        results[server] = cases
        if problems:
            failed = True
            print(f"{server}: {len(problems)} wrong", flush=True)
            for p in problems[:40]:
                print(f"    {p}", flush=True)
    names = []
    for cases in results.values():
        for name in cases:
            if name not in names:
                names.append(name)
    print("\n| Case | " + " | ".join(servers) + " |")
    print("|---|" + "---|" * len(servers))
    for name in names:
        cells = []
        for server in servers:
            got, _, ok = results[server].get(name, ("-", None, True))
            cells.append(got if ok else f"**{got}**")
        print(f"| {name} | " + " | ".join(cells) + " |")
    print()
    if failed:
        sys.exit(1)
    print(f"depot: {len(servers)} servers stood the attack")


# ---- the server that attacks the clients

def summary(line):
    """What a client wrote for one request, in a few words: `E` and its error, or the status and the body."""
    fields = line.rstrip("\n").split("\t")
    if len(fields) != 6:
        return f"a line that is not six fields: {line[:80]!r}"
    _, _, status, ctype, body, _ = fields
    if status == "E":
        return f"E {ctype[:160]}"
    if body.startswith("(the body failed"):
        return f"{status} {body[:160]}"
    if body.startswith("h"):
        return f"{status} {int(body.split('.')[1]) >> 20} MB"
    data = base64.b64decode(body[1:])
    if len(data) <= 40:
        return f"{status} {data.decode(errors='replace')!r}"
    return f"{status} {len(data)} bytes"


def hostiled(client, programs, hostile, brief):
    """Runs one client against the hostile server: {case: (what it did, what was seen, ok)} and the problems."""
    work = TARGET / f"hostile-{client}"
    shutil.rmtree(work, ignore_errors=True)
    work.mkdir(parents=True)
    ca = work / "ca.pem"
    process = subprocess.Popen([str(hostile), str(ca)] + (["--brief"] if brief else []), stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
    cases = []
    while True:
        line = process.stdout.readline()
        if not line:
            process.kill()
            return {}, ["the hostile server ended before it was ready"]
        if line.strip() == "ready":
            break
        _, name, url, plain, expect = line.rstrip("\n").split("\t")
        cases.append((name, url, plain, expect))
    path = work / "scenario.tsv"
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        for s, (_, url, plain, _) in enumerate(cases):
            f.write(f"{s}\tGET\t{url}\t-\t-\n{s}\tGET\t{plain}\t-\t-\n")
    out = work / "answers.tsv"
    sg = client in ("sg", "sg-i")
    argv = programs[(client, "client")] + ["http://127.0.0.1:1", str(path), str(out), "--ca", str(ca)] + (["--brief"] if brief and sg else [])
    problems, results = [], {}
    started = time.monotonic()
    try:
        done = subprocess.run(argv, capture_output=True, timeout=600)
        if done.returncode != 0:
            problems.append(f"the client ended with {done.returncode}: {done.stderr.decode(errors='replace')[-2000:]}")
    except subprocess.TimeoutExpired:
        problems.append("the client did not end in its time")
    took = time.monotonic() - started
    seen, _ = process.communicate(input="", timeout=60)
    observed = {}
    for line in seen.splitlines():
        fields = line.split("\t")
        if fields[0] == "seen" and len(fields) == 3:
            observed[fields[1]] = fields[2]
    lines = out.read_text(encoding="utf-8").splitlines() if out.exists() else []
    answers = {}
    for line in lines:
        fields = line.split("\t")
        answers[(int(fields[0]), int(fields[1]))] = line
    for s, (name, _, _, expect) in enumerate(cases):
        got = summary(answers[(s, 0)]) if (s, 0) in answers else "no line"
        after = summary(answers[(s, 1)]) if (s, 1) in answers else "no line"
        what = observed.get(name, "-")
        ok = True
        if sg:
            whole = f"{got} // {what}"
            if expect and not re.search(expect, whole):
                ok = False
                problems.append(f"{name}: {whole}, its documents /{expect}/")
            if after != f"200 'plain {name}'" and not after.startswith("200 'took"):
                ok = False
                problems.append(f"{name}: the plain request after it: {after}")
        results[name] = (got, what, ok, after)
    print(f"  {client}: {len(cases)} cases in {took:.1f} s", flush=True)
    return results, problems


def hostile_run(clients, brief):
    programs = build(sorted(set(clients)))
    hostile = TARGET / f"go-hostile{EXE}"
    run(["go", "build", "-o", str(hostile), "./hostile"], cwd=HERE / "go")
    results, failed = {}, False
    for client in clients:
        cases, problems = hostiled(client, programs, hostile, brief)
        results[client] = cases
        if problems:
            failed = True
            print(f"{client}: {len(problems)} wrong", flush=True)
            for p in problems[:60]:
                print(f"    {p}", flush=True)
    names = []
    for cases in results.values():
        for name in cases:
            if name not in names:
                names.append(name)
    print("\n| Case | " + " | ".join(clients) + " |")
    print("|---|" + "---|" * len(clients))
    for name in names:
        cells = []
        for client in clients:
            got, what, ok, after = results[client].get(name, ("-", "-", True, "-"))
            cell = f"{got} // {what}".replace("|", "/")
            if not after.startswith("200"):
                cell += f" // after: {after}"
            cells.append(cell if ok else f"**{cell}**")
        print(f"| {name} | " + " | ".join(cells) + " |")
    print()
    if failed:
        sys.exit(1)
    print(f"depot: {len(clients)} clients met the hostile server")


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    sizes = parser.add_mutually_exclusive_group()
    sizes.add_argument("--short", action="store_true")
    sizes.add_argument("--tiny", action="store_true")
    parser.add_argument("--attack", action="store_true")
    parser.add_argument("--hostile", action="store_true")
    parser.add_argument("--https", action="store_true")
    parser.add_argument("--servers", default="sg,go,rust")
    parser.add_argument("--clients", default="sg,go,rust")
    parser.add_argument("--seed", type=int, default=7)
    parser.add_argument("--soak", type=float, metavar="MINUTES")
    parser.add_argument("--no-sanitizers", action="store_true")
    parser.add_argument("--stop", action="store_true")
    args = parser.parse_args()
    servers, clients = args.servers.split(","), args.clients.split(",")
    raise_open_files()
    if args.soak is not None:
        if args.short or args.tiny:
            sys.exit("check.py: --soak runs the short scenario, round after round")
        soak(servers, clients, args.soak, args.seed, not args.no_sanitizers)
        return
    if args.stop:
        if args.tiny:
            sys.exit("check.py: --stop is run as it is, or --short")
        stop_run(servers, clients[0], 500 if args.short else 5000, 3000 if args.short else 10000)
        return
    if args.attack:
        if args.tiny:
            sys.exit("check.py: --attack is run as it is, or --short")
        attack(servers, args.short)
        return
    if args.hostile:
        if args.tiny:
            sys.exit("check.py: --hostile is run as it is, or --short")
        hostile_run(clients, args.short)
        return
    programs = build(sorted(set(servers) | set(clients)))
    front = None
    if args.https:
        front = TARGET / f"go-front{EXE}"
        run(["go", "build", "-o", str(front), "./front"], cwd=HERE / "go")
    size = "tiny" if args.tiny else "short" if args.short else "full"
    requests, _, _ = scenario(args.seed, size)
    failed = False
    for server in servers:
        for client in clients:
            problems, _ = pair(server, client, programs, requests, size, front)
            if problems:
                failed = True
                print(f"{server} <- {client}: {len(problems)} wrong", flush=True)
                for p in problems[:25]:
                    print(f"    {p}", flush=True)
    if failed:
        sys.exit(1)
    over = " over HTTPS" if front is not None else ""
    print(f"depot: {len(servers)} servers x {len(clients)} clients held to the model{over}")


if __name__ == "__main__":
    main()
