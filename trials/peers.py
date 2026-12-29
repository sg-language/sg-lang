"""What a client of HTTP is measured against (choice 4402): nginx, which a client meets everywhere, and `trials/peer.c` for what
nginx has no answer to. Both run on this machine, beside the client and not in it, and are the same whatever language the client
is in; the time of the processor and the memory measured are the client's alone.

`measure.py` starts them before a trial that `USED_BY` names and stops them after it. A case names what it asks for by words:

    {http/NAME}    the address of NAME at nginx, over HTTP/1.1 or, to whoever begins with it, HTTP/2
    {https/NAME}   the same over TLS, where the two agree on HTTP/2 when the client offers it
    {once/NAME}    the same over HTTP/1.1, by a server that closes the connection after each answer
    {peer/NAME}    the address of NAME at `peer.c`, which says at its top what it answers
    {ca}           the root the certificate of nginx is signed by

What a NAME of nginx holds is made at its first use, from a seed. On Linux the two have one half of the cores and the client the
other, so that they do not take turns; macOS has no such call, and there they share all of them.

nginx is built from its source, of one version whose checksum is written here, into `trials/target/peers`: a package of the
system would be another version on each machine.
"""

import atexit
import hashlib
import json
import os
import random
import shutil
import socket
import subprocess
import sys
import tarfile
import threading
import time
import urllib.request
from pathlib import Path

NGINX = "1.30.9"
# Of `https://nginx.org/download/nginx-1.30.9.tar.gz`, whose signature by nginx's Roman Arutyunyan was checked on 26 December 2026.
NGINX_SHA256 = "ac9d2bdee6da1f98e12eedf25775048dab2ca2253a4979f54f0402eaaf414039"
USED_BY = {"std/http_client"}
SITE_SEED = 1
SECOND_SEED = 2
# Of the hundred orders of `rough`, those whose number leaves 3 when divided by 8 are missing, and at those that leave 7 the server fails.
MISSING, FAILING = 3, 7

CONF = """\
daemon off;
worker_processes {workers};
error_log logs/error.log warn;
pid logs/nginx.pid;
events {{ worker_connections 8192; }}
http {{
    access_log off;
    default_type application/octet-stream;
    sendfile on;
    open_file_cache max=1000 inactive=1h;
    open_file_cache_valid 1h;
    # As far as nginx is concerned a connection lives for ever: who closes one is the client.
    keepalive_timeout 1h;
    keepalive_requests 1000000000;
    http2 on;
    log_not_found off;
    server {{
        listen 127.0.0.1:{http} backlog=4096;
        listen 127.0.0.1:{https} ssl backlog=4096;
        ssl_certificate {keys}/chain.pem;
        ssl_certificate_key {keys}/key.pem;
        root {site};
        location /once/ {{
            alias {site}/;
            keepalive_timeout 0;
        }}
        location /orders/ {{ default_type application/json; }}
        location /rough/ {{
            default_type application/json;
            error_page 404 /missing.json;
        }}
        location = /missing.json {{ default_type application/json; }}
{failing}
        location ~ ^/(small-)?log$ {{ gzip_static always; }}
        location = /accepted {{ stub_status; }}
    }}
}}
"""


LISTENERS = range(20000, 32768)
GIVEN, GIVING = set(), threading.Lock()


def free_port():
    """A port for a server this script starts (choice 4538): one that nothing holds now, that this script has not given before,
    and below those the system gives to connections that go out (from 32768 on Linux, from 49152 on macOS and Windows). A port
    the system names itself is one of those, and a connection of the script took it now and then before the server had it."""
    chance = random.SystemRandom()
    with GIVING:
        for _ in range(100):
            port = chance.choice(LISTENERS)
            if port in GIVEN:
                continue
            with socket.socket() as s:
                try:
                    s.bind(("127.0.0.1", port))
                except OSError:
                    continue
            GIVEN.add(port)
            return port
    sys.exit(f"peers.py: no port from {LISTENERS[0]} to {LISTENERS[-1]} was free in a hundred tries")


def unpack(url, sha256, source):
    """The archive at `url`, held to its SHA-256 before it is opened, in the folder `source`."""
    archive = source.with_name(source.name + "-archive")
    with urllib.request.urlopen(url, timeout=60) as answer:
        archive.write_bytes(answer.read())
    if hashlib.sha256(archive.read_bytes()).hexdigest() != sha256:
        archive.unlink()
        sys.exit(f"{url} is not the one whose checksum is written here")
    shutil.rmtree(source, ignore_errors=True)
    with tarfile.open(archive) as packed:
        packed.extractall(source, filter="data")
    archive.unlink()


def build_nginx(out, run):
    """The program of nginx, built when it is not there yet; `run` is the one of `measure.py`."""
    program = out / f"nginx-{NGINX}"
    if program.exists():
        return program
    source = out / "nginx-source"
    unpack(f"https://nginx.org/download/nginx-{NGINX}.tar.gz", NGINX_SHA256, source)
    folder = source / f"nginx-{NGINX}"
    # Homebrew keeps OpenSSL out of the folders a compiler looks in by itself.
    brew = shutil.which("brew")
    openssl = run([brew, "--prefix", "openssl@3"]).stdout.strip() if brew else None
    where = [f"--with-cc-opt=-I{openssl}/include", f"--with-ld-opt=-L{openssl}/lib"] if openssl else []
    run(["./configure", f"--prefix={out}", "--without-http_gzip_module", "--with-http_ssl_module", "--with-http_v2_module",
         "--with-http_gzip_static_module", "--with-http_stub_status_module", *where], cwd=folder)
    run(["make", f"-j{os.cpu_count() or 1}"], cwd=folder)
    shutil.copy(folder / "objs" / "nginx", program)
    shutil.rmtree(source)
    return program


def make_keys(folder, run):
    """A root, and the certificate of `127.0.0.1` and `localhost` signed by it."""
    if (folder / "chain.pem").exists():
        return
    folder.mkdir(parents=True, exist_ok=True)
    for name in ("root-key", "key"):
        run(["openssl", "genpkey", "-algorithm", "EC", "-pkeyopt", "ec_paramgen_curve:P-256", "-out", f"{name}.pem"], cwd=folder)
    run(["openssl", "req", "-x509", "-new", "-key", "root-key.pem", "-days", "3650", "-subj", "/CN=The root of the peers of a trial",
         "-addext", "basicConstraints=critical,CA:TRUE", "-addext", "keyUsage=critical,keyCertSign", "-out", "root.pem"], cwd=folder)
    run(["openssl", "req", "-new", "-key", "key.pem", "-subj", "/CN=localhost", "-out", "asked.csr"], cwd=folder)
    (folder / "extensions").write_text("subjectAltName=DNS:localhost,IP:127.0.0.1\nbasicConstraints=critical,CA:FALSE\n"
                                       "keyUsage=critical,digitalSignature\nextendedKeyUsage=serverAuth\n")
    run(["openssl", "x509", "-req", "-in", "asked.csr", "-CA", "root.pem", "-CAkey", "root-key.pem", "-CAcreateserial", "-days", "3650",
         "-extfile", "extensions", "-out", "made.pem"], cwd=folder)
    (folder / "made.pem").rename(folder / "chain.pem")


FIRST_NAMES = ["Ada", "Émile", "Grace", "Jürgen", "Linus", "Ömer", "Søren", "Zoë"]
LAST_NAMES = ["Çelik", "Hopper", "Núñez", "Smith", "Weiß"]
THINGS = ["a lamp of brass", "a chair", "ein Kühlschrank", "a \"smart\" kettle", "şemsiye", "a rope, 10 m", "une théière", "a box of nails"]


def order(rng, number, size):
    """An order in JSON of about `size` bytes: as many lines as fit."""
    made = {"id": number, "customer": f"{rng.choice(FIRST_NAMES)} {rng.choice(LAST_NAMES)}", "email": f"user{rng.randrange(100_000)}@example.com",
            "currency": rng.choice(["EUR", "TRY", "USD"]), "paid": rng.random() < 0.8, "lines": []}
    while True:
        made["lines"].append({"sku": f"{rng.choice('ABCDEFGH')}{rng.randrange(10_000_000):07d}", "name": rng.choice(THINGS),
                              "quantity": rng.randrange(1, 12), "cents": rng.randrange(50, 500_000)})
        text = json.dumps(made, ensure_ascii=False, separators=(",", ":")).encode()
        if len(text) > size - 45:
            return text


def make_site(folder, name, files):
    """What nginx answers when asked for `name`, made when it is not there yet. `files` says, for a name that is large, which file of
    `measure.py` it is."""
    target = folder / name
    if name in files:
        # nginx is told to look for a compressed one, and finds none else.
        target = folder / (name + ".gz") if name.endswith("log") else target
        if not target.exists():
            target.symlink_to(files[name]())
    elif target.exists():
        return
    elif name in ("small", "megabyte"):
        size = {"small": 1024, "megabyte": 1 << 20}[name]
        target.write_bytes(random.Random(SITE_SEED).randbytes(size))
    elif name in ("orders", "rough"):
        rng = random.Random(SITE_SEED if name == "orders" else SECOND_SEED)
        making = folder / f"{name}-making"
        shutil.rmtree(making, ignore_errors=True)
        making.mkdir()
        for number in range(100):
            if name == "orders" or number % 8 not in (MISSING, FAILING):
                (making / str(number)).write_bytes(order(rng, number, 1024 if name == "orders" else 20480))
        (folder / "missing.json").write_text('{"error":"there is no such order"}')
        making.rename(target)
    elif name == "pictures":
        # What is sent and not asked for: twenty files of what does not compress, from 100 KB to 10 MB, 71 MB together.
        rng = random.Random(SECOND_SEED)
        making = folder / "pictures-making"
        shutil.rmtree(making, ignore_errors=True)
        making.mkdir()
        for number in range(20):
            (making / f"picture-{number:02d}.jpg").write_bytes(rng.randbytes(round(100_000 * 100 ** (number / 19))))
        making.rename(target)
    elif name != "missing.txt":
        sys.exit(f"nginx has nothing of the name {name}")


class Peers:
    """The two, running, from the moment it is made until `stop`."""

    def __init__(self, out, run, files):
        self.out, self.files = out / "peers", files
        self.site = self.out / "site"
        self.site.mkdir(parents=True, exist_ok=True)
        keys = self.out / "keys"
        make_keys(keys, run)
        nginx = build_nginx(self.out, run)
        peer = self.out / "peer"
        run([os.environ.get("CC") or "cc", "-O2", "-Wall", Path(__file__).with_name("peer.c"), "-o", peer, "-pthread"])
        self.running = []
        atexit.register(self.stop)
        self.cores = os.sched_getaffinity(0) if hasattr(os, "sched_getaffinity") else None
        halves = sorted(self.cores or range(os.cpu_count() or 1))
        half = max(1, len(halves) // 2)
        if self.cores and len(halves) > 1:
            os.sched_setaffinity(0, halves[half:])
        self.http, self.https = free_port(), free_port()
        (self.out / "logs").mkdir(exist_ok=True)
        self.log = self.out / "logs" / "error.log"
        self.log.unlink(missing_ok=True)
        failing = "\n".join(f"        location = /rough/{number} {{ default_type application/json; return 500 '{{\"error\":\"the server failed\"}}'; }}"
                            for number in range(100) if number % 8 == FAILING)
        conf = self.out / "nginx.conf"
        conf.write_text(CONF.format(workers=min(half, 4), http=self.http, https=self.https, keys=keys, site=self.site, failing=failing))
        # What nginx says before it has read where its log is goes to a file too.
        early = open(self.out / "logs" / "early.log", "w")
        self.running.append(subprocess.Popen([nginx, "-p", self.out, "-e", self.log, "-c", conf], stdout=early, stderr=early))
        self.running.append(subprocess.Popen([peer], stdout=subprocess.PIPE, text=True))
        self.peer = int(self.running[1].stdout.readline())
        if self.cores and len(halves) > 1:
            os.sched_setaffinity(0, halves[:half])
        for _ in range(100):
            try:
                self.accepted()
                break
            except OSError:
                time.sleep(0.05)
        else:
            sys.exit(f"nginx does not answer; what it says is in {self.out / 'logs'}")

    def stop(self):
        for process in self.running:
            process.terminate()
        for process in self.running:
            process.wait()
        self.running = []
        if self.cores:
            os.sched_setaffinity(0, self.cores)

    def said(self):
        """What nginx had to complain of, which is nothing when all went well: a client that goes away is none of it."""
        return self.log.read_text(errors="replace") if self.log.exists() else ""

    def accepted(self):
        """How many connections the two have taken so far, those that ask this not counted."""
        with urllib.request.urlopen(f"http://127.0.0.1:{self.http}/accepted", timeout=10) as answer:
            words = answer.read().split()
        self.asked = getattr(self, "asked", 0) + 1
        with urllib.request.urlopen(f"http://127.0.0.1:{self.peer}/accepted", timeout=10) as answer:
            return int(words[7]) - self.asked + int(answer.read())

    def word(self, word):
        """What a word of a case stands for; a word that is none of these is given back as it is."""
        where, _, name = word.strip("{}").partition("/")
        if word == "{ca}":
            return str(self.out / "keys" / "root.pem")
        if not (word.startswith("{") and word.endswith("}")) or where not in ("http", "https", "once", "peer", "sent"):
            return word
        if where == "peer":
            return f"http://127.0.0.1:{self.peer}/{name}"
        make_site(self.site, name, self.files)
        if where == "sent":
            return str(self.site / name)
        return {"http": f"http://127.0.0.1:{self.http}/{name}", "https": f"https://127.0.0.1:{self.https}/{name}",
                "once": f"http://127.0.0.1:{self.http}/once/{name}"}[where]
