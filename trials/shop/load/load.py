#!/usr/bin/env python3
"""How the shop bears its customers (choice 4522): how long they wait, what that costs of the processor and of memory, and that no order, no payment
and no piece of the stock is lost on the way. README.md beside this file says what each case is for. Run from the repository's root:

    python3 trials/shop/load/load.py --linux            measured, three rounds, in the image `sg-server` (podman); on Linux itself without `--linux`
    python3 trials/shop/load/load.py steady sale        only the cases whose names begin so
    python3 trials/shop/load/load.py --closing          the second input of each case, when the module is closed
    python3 trials/shop/load/load.py --check            that every server goes through every case, both inputs, briefly; on macOS too
    python3 trials/shop/load/load.py --day --rate 1500  the three for 24 hours, side by side; twelve cores or more
    python3 trials/shop/load/load.py --tools            k6 held to `oha`: the same page at the same rate
    python3 trials/shop/load/load.py --self-test        only the shares of the visits and the arithmetic
    python3 trials/shop/load/load.py --list             the cases, both inputs, nothing started
    python3 trials/shop/load/load.py --slowest 6000     the requests a second the steady rates are shares of, instead of finding them
    python3 trials/shop/load/load.py --cores 2,3,3      two cores for the server, three for PostgreSQL and three for k6; of the four each server has in
                                                        the day, 1,2,1, with `ramp`, tells what the rate of the day is half of
    python3 trials/shop/load/load.py --tables FILE      the tables again from the numbers of a run, nothing measured
    SG_COMPILER=path python3 trials/shop/load/load.py   the same with another build of sg

Each server is started anew for each case, with a database filled anew, in an order drawn anew. It has an eighth of the cores, PostgreSQL two thirds of
the others, and what asks, k6 and the service that takes payments, the rest. A row does not count when k6 left out a visit that was due, or when its cores or those of
PostgreSQL had less than a fifth of their time to spare: it would say how fast those are.
"""
import argparse
import concurrent.futures
import contextlib
import datetime
import hashlib
import html
import http.client
import io
import json
import math
import os
import random
import re
import resource
import secrets
import selectors
import shutil
import signal
import ssl
import statistics
import subprocess
import sys
import tempfile
import threading
import time
import types
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent.parent), str(HERE.parent)]

import check  # noqa: E402
import measure  # noqa: E402
import postgres  # noqa: E402
import web  # noqa: E402
from data import KIND_OF, KINDS, PASSWORD, THING, table  # noqa: E402
from measure import LINE, MACOS  # noqa: E402
from model import ROUTES  # noqa: E402

K6 = "v2.4.0"
NAMES = {"sg": "SG", "go": "Go", "rust": "Rust"}
RUNS = measure.OUT / "shop-load-runs"
# How long a steady rate is held, how long any other load is, and how long one that does not count comes before them.
STEADY, SECONDS, WARM, STAGE = 600, 60, 10, 5
# The most customers there are at once where visits come at a steady rate, each with a connection of its own: a server may stand still for a second before nobody is
# left to come. And how many of them open theirs in a second before the load begins, about half of what the one core of a server can do.
CUSTOMERS, OPENING = 2000, 2000
# An hour of the day is asked in parts of so many seconds: k6 keeps every time it took until its end, ninety bytes for a request.
PART = 600
# The rows a shop begins with: customers, products and the orders of the year; and those of a check.
SIZES, SMALL = (12_000, 2_000, 50_000), (1_200, 400, 3_000)
STOCK = 1_000_000
# An answer that comes later than this is late, in milliseconds.
INTIME = 100
EVENTS = 100
# What k6 calls the time of a request, from when it was sent to the end of its answer.
TIMES = "http_req_duration"

# ---- the visits. How many requests each is made of, by the group they are counted in; `visits.js` carries them out.
GROUPS = {
    "browse": ["GET /products", "GET /products/search"],
    "product": ["GET /products/{id}", "GET /products/{id}/stock"],
    "cart": ["GET /cart", "POST /cart/items", "PUT /cart/items/{product}", "DELETE /cart/items/{product}", "DELETE /cart"],
    "order": ["POST /orders", "GET /orders", "GET /orders/{id}", "POST /orders/{id}/payment", "POST /orders/{id}/cancel", "GET /orders/{id}/invoice", "GET /orders/{id}/events"],
    "image": ["GET /products/{id}/image"],
    "refused": ["refused"],
}
GROUPS["rest"] = [route for route in ROUTES if not any(route in names for names in GROUPS.values())]
VISITS = {"look": 8, "buy": 7, "fill": 7, "follow": 4, "account": 6, "sign": 3, "life": 6, "admin": 13, "catalog": 4, "ops": 1, "wrong": 1}
# The shares of the requests in the hundred, of the first input and of the second.
MIX = {"browse": 55, "product": 22, "cart": 12, "order": 5, "image": 3, "refused": 2, "rest": 1}
ORDERS = {"browse": 27, "product": 17, "cart": 20, "order": 30, "image": 3, "refused": 2, "rest": 1}
# Within how many milliseconds 95 and 99 of 100 answers are to be there. Argon2 alone takes thirty, and two are worked on at a time.
LIMITS = {**dict.fromkeys([*ROUTES, "refused"], (50, 100)), **dict.fromkeys(["POST /session", "POST /customers", "PUT /account/password", "POST /account/close"], (250, 500)),
          **dict.fromkeys(["GET /reports/stock.csv", "GET /account/export", "GET /reports/best", "GET /reports/sales.csv"], (100, 250))}


def visits_of(shares):
    """How many visits of each kind a thousand requests are made of, and how often a step of `look` is which, so that the requests come out as SHARES."""
    each = {group: 10 * share for group, share in shares.items()}
    visits = {"follow": 0.16 * each["order"] / 4, "buy": 0.84 * each["order"] / 3, "wrong": each["refused"],
              # One request in 300,000 works on a password, one of `sign` and three of `life`. It takes thirty milliseconds and more, in which hundreds of others come:
              # so two to five in a thousand of all wait beside one, which the 999 in a thousand tell of and the 99 in a hundred do not.
              "account": 0.6223 * each["rest"] / 6, "sign": 0.0004 * each["rest"] / 3, "life": 0.0004 * each["rest"] / 6, "admin": 0.1835 * each["rest"] / 13, "ops": 0.193 * each["rest"],
              # A product is put in once in a million requests. PostgreSQL looks at each new one in every search until it cleans up: were there two a second, it would work
              # half as long again on each request after ten minutes.
              "catalog": 0.0004 * each["rest"] / 4}
    visits["fill"] = (each["cart"] - 2 * visits["buy"]) / 5
    # Whoever buys or fills a cart looks at a list and at a product first.
    look = {"browse": each["browse"] - visits["buy"] - visits["fill"], "product": each["product"] - visits["buy"] - visits["fill"], "image": each["image"]}
    visits["look"] = sum(look.values()) / VISITS["look"]
    assert min(*visits.values(), *look.values()) >= 0, (visits, look)
    return visits, look


def fractions(weights):
    whole = sum(weights.values())
    return [[name, weight / whole] for name, weight in weights.items()]


def a_visit(shares):
    """The requests of a visit, in the mean."""
    return 1000 / sum(visits_of(shares)[0].values())


# ---- the cores

def split(cores):
    """The cores of the server, of PostgreSQL and of what asks: an eighth, and of the rest two thirds and one. PostgreSQL works on a request two to four times
    as long as the server in Go does, so with as many cores for each the load would fill those of PostgreSQL, and the tables would tell how fast that is."""
    server = max(1, len(cores) // 8)
    database = (len(cores) - server) * 2 // 3
    return cores[:server], cores[server:server + database], cores[server + database:]


def parts(wanted=None):
    """The same of all there are, or as many for each as is WANTED; none where the system has no such call."""
    if MACOS:
        return None, None, None
    cores = sorted(os.sched_getaffinity(0))
    if len(cores) < 4:
        sys.exit("a server, its load and PostgreSQL need four cores")
    if not wanted:
        return split(cores)
    server, database, asks = wanted
    if min(wanted) < 1 or sum(wanted) > len(cores):
        sys.exit(f"--cores: one at least for each, and {len(cores)} are there")
    return cores[:server], cores[server:server + database], cores[server + database:server + database + asks]


def busy(used, start, seconds=None):
    """How many processors were at work, by samples of (the time, the seconds taken until then): in the SECONDS from START on, or in the busiest half second
    after it."""
    used = [one for one in used if one[0] >= start and (seconds is None or one[0] <= start + seconds)]
    if seconds is not None:
        spans = [(used[0], used[-1])] if len(used) > 1 else []
    else:
        spans = [(one, later) for i, one in enumerate(used) if (later := next((other for other in used[i:] if other[0] >= one[0] + 0.5), None))]
    return max(((b[1] - a[1]) / (b[0] - a[0]) for a, b in spans), default=0.0)


def pinned(cores):
    return ["taskset", "-c", ",".join(map(str, cores))] if cores else []


def k6():
    """The program, of the one version."""
    for place in (Path("/opt/load/bin/k6"), web.OUT / "tools" / "bin" / "k6", shutil.which("k6")):
        if place and Path(place).exists() and K6 in subprocess.run([place, "version"], capture_output=True, text=True).stdout:
            return place
    if MACOS:
        sys.exit(f"k6 {K6} is needed: https://github.com/grafana/k6/releases/tag/{K6}")
    subprocess.run(["sh", web.LOAD / "k6.sh", web.OUT / "tools"], check=True, stdout=sys.stderr)
    return web.OUT / "tools" / "bin" / "k6"


# ---- one server

class Shop(check.Shop):
    """A server with what a load needs of its database: pictures, sessions of those who run the shop, and enough of everything."""
    # What `web.Server` tells of a process.
    used, holds, proc = web.Server.used, web.Server.holds, property(lambda self: self.process)

    def __init__(self, desk, name, payments):
        super().__init__(name + desk.beside, desk.programs[name], desk.database, payments, 1, desk.sizes)
        # How often it was asked for something, and the lines of the logs that were taken away.
        self.cores, self.sizes, self.tried, self.gone = desk.cores[0], desk.sizes, 0, 0
        draw = random.Random(2)
        self.pictures = []
        for i in range(200 if desk.sizes == SIZES else 20):
            # What compresses badly, as pictures do, 20 to 120 KB.
            picture = check.PNG + draw.randbytes(draw.randint(20_000, 120_000))
            self.pictures.append((hashlib.sha256(picture).hexdigest(), len(picture)))
            (self.folder / "images" / self.pictures[-1][0]).write_bytes(picture)
        # The one that is sent.
        (self.folder / "picture").write_bytes(check.PNG + draw.randbytes(60_000))
        self.admins = [secrets.token_hex(16) for _ in range(3)]
        products = range(1, self.sizes[1] + 1)
        database, rows = desk.database, [(n, *self.picture(n)) for n in products]
        database.ask(self.db, "".join([*table("images (product_id, sha256, type, size)", ((n, sha, "image/png", size) for n, sha, size in rows)),
                                       *table("sessions (id, customer_id)", zip(self.admins, range(1, 4)))]) + f"update stock set count = {STOCK};\nvacuum analyze;")
        self.ends = {kind: int(database.ask(self.db, f"select coalesce(max(id), 0) from {kind}")) for kind in ("orders", "products")}

    def picture(self, product):
        return self.pictures[product % len(self.pictures)]

    def environment(self):
        settings = {**super().environment(), "SHOP_DRAIN": "0"}
        del settings["SHOP_TRIAL"]
        return settings

    # How many files the program may have open at once, where a case of `trouble.py` holds it to fewer than the system gives, and the file a
    # process writes its number to that is to be in a group of the system which holds it to so much memory.
    files, into = None, None

    def start(self):
        # By the shell and not by `preexec_fn`, which is not safe where threads run: the program is started again from one. It is in its group
        # before it is itself: what a program took before it came into one stays with the group it left.
        first = (f"echo $$ > {self.into} && " if self.into else "") + (f"ulimit -n {self.files} && " if self.files else "")
        held = ["sh", "-c", f'{first}exec "$@"', "sh"] if first else []
        self.process = subprocess.Popen([*held, *pinned(self.cores), self.program], env=self.environment(), stdout=open(self.folder / "stdout", "w"), stderr=open(self.folder / "stderr", "a"))

    def fail(self, why):
        said = (self.folder / "stderr").read_text(errors="replace")[-2000:]
        sys.exit(f"  {self.name} {why}\n{said}")

    def counted(self):
        """How many requests it has counted so far; the look is one more, which the next one sees."""
        return sum(check.counters(self).values())

    def answered(self):
        """The same once nobody else asks: a request whose client was cut off is over a little later."""
        last, until = self.counted(), time.monotonic() + 30
        while time.monotonic() < until:
            time.sleep(0.1)
            if (now := self.counted()) == last + 1:
                return now
            last = now
        self.fail("still counts requests 30 s after the last was sent")

    def end(self):
        """Stops it as a service is stopped, and holds its log to its counters. The look at them is a line too."""
        lines = self.answered() + 1
        self.process.send_signal(signal.SIGTERM)
        try:
            code = self.process.wait(40)
        except subprocess.TimeoutExpired:
            self.fail("has not ended 40 s after SIGTERM")
        if code != 0:
            self.fail(f"ended with {code}")
        if (told := self.gone + self.lines(self.log)) != lines:
            self.fail(f"has {told:,} lines in its log for {lines:,} requests")

    @staticmethod
    def lines(log):
        return int(subprocess.run(["grep", "-c", '"route"', log], capture_output=True, text=True).stdout)

    def rotate(self):
        """Moves the log aside, as what rotates logs does, and tells the bytes it had. Each request must have its line in one of them."""
        aside, lines, until = self.folder / "log.1", self.answered() + 1, time.monotonic() + 10
        self.log.rename(aside)
        self.process.send_signal(signal.SIGHUP)
        while not self.log.exists() or (told := self.gone + self.lines(aside) + self.lines(self.log)) != lines:
            if time.monotonic() > until:
                self.fail(f"has {told:,} lines in its logs for {lines:,} requests" if self.log.exists() else "has no new log 10 s after SIGHUP")
            time.sleep(0.02)
        self.gone, size = self.gone + self.lines(aside), aside.stat().st_size
        aside.unlink()
        return size

    def archive(self):
        """Takes away what was ordered and put in, once it is counted, as a shop moves old orders elsewhere: a day has millions of them, and its last hour would tell of
        long tables."""
        orders, products = self.ends["orders"], self.ends["products"]
        self.database.ask(self.db, f"delete from order_items where order_id > {orders};\ndelete from orders where id > {orders};\n"
                          + "".join(f"delete from {rows} where {key} > {products};\n" for rows, key in (("images", "product_id"), ("stock", "product_id"), ("products", "id")))
                          + f"update stock set count = {STOCK};\nvacuum analyze;")
        with self.payments.lock:
            for kept in (self.payments.charges, self.payments.theirs, self.payments.seen):
                kept.clear()


@contextlib.contextmanager
def serving(desk, name, prepare=None, wait=0, begin=True):
    """A server with a database filled anew. PREPARE is given it before it starts; the service that takes payments answers after WAIT seconds."""
    payments = check.Payments()
    payments.wait = wait
    shop = Shop(desk, name, payments)
    try:
        if prepare:
            prepare(shop)
        if begin:
            shop.start()
            shop.until("/ready", 200)
        yield shop
        if begin:
            shop.end()
    finally:
        if getattr(shop, "process", None) and shop.process.poll() is None:
            shop.process.kill()
            shop.process.wait()
        payments.server.shutdown()
        payments.server.server_close()
        shutil.rmtree(shop.folder / "images", ignore_errors=True)


class Watchers:
    """Customers who wait at an order that is paid for it to be sent: each holds the stream of its events open, which k6 does not know."""
    def __init__(self, shop, count):
        orders = [o for o in shop.model.orders.values() if o["status"] == "paid"][:count]
        self.heard, self.open, self.over = 0, selectors.DefaultSelector(), threading.Event()
        for order in orders:
            line = http.client.HTTPSConnection("127.0.0.1", shop.port, context=shop.tls, timeout=20)
            line.request("GET", f"/orders/{order['id']}/events", headers={"cookie": f"shop={shop.model.cookie(order['customer'], 'customer')}"})
            answer = line.getresponse()
            assert answer.status == 200 and answer.readline() == b"event: status\n", f"the events of order {order['id']}: {answer.status}"
            answer.readline(), answer.readline()
            line.sock.setblocking(False)
            self.open.register(line.sock, selectors.EVENT_READ, (line, answer))
        self.count, self.ended = len(orders), 0
        self.thread = threading.Thread(target=self.look, daemon=True)
        self.thread.start()

    def look(self):
        while not self.over.is_set() and self.open.get_map():
            for key, _ in self.open.select(0.5):
                try:
                    said = key.fileobj.recv(65536)
                except ssl.SSLWantReadError:
                    continue
                except OSError:
                    said = b""
                self.heard += len(said)
                if not said:
                    self.ended += 1
                    self.open.unregister(key.fileobj)

    def end(self, shop):
        self.over.set()
        self.thread.join()
        if self.ended or self.heard:
            shop.fail(f"ended {self.ended} of {self.count} streams of events, and sent {self.heard} bytes for orders that did not change")
        # A stream is a request that is over, and counted, once the server knows that its client went. Each look is one request more.
        before, looks, until = shop.counted(), 1, time.monotonic() + 5
        for key in list(self.open.get_map().values()):
            key.data[0].close()
            key.fileobj.close()
        while (now := shop.counted()) - looks < before + self.count:
            if time.monotonic() > until:
                shop.fail(f"still holds {before + self.count + looks - now} streams of events 5 s after their clients went")
            looks += 1
            time.sleep(0.05)


# ---- what asks

class Desk:
    """What the cases share: the programs, the cores of each side, the database and how long is measured."""
    def __init__(self, programs, database, cores, seconds=SECONDS, steady=STEADY, small=False, beside=""):
        """BESIDE is added to the names of folders and databases, where the same server runs several times at once."""
        self.programs, self.database, self.cores, self.small, self.beside = programs, database, cores, small, beside
        self.seconds, self.steady, self.sizes, self.k6 = seconds, steady, SMALL if small else SIZES, k6()
        self.warm, self.stage, self.pause = (1, 1, 0.2) if small else (WARM, STAGE, 1)
        self.slowest = None

    def few(self, wanted, small):
        return small if self.small else wanted

    def plan(self, shop, scenarios, http2, **more):
        shop.tried += 1
        customers = shop.sizes[0]
        kept = 500 if not self.small else 50
        return {
            "base": f"https://127.0.0.1:{shop.port}", "proto": "HTTP/2.0" if http2 else "HTTP/1.1", "secret": shop.secret, "run": f"r{shop.tried}", "seed": shop.tried,
            "summary": str(shop.folder / "summary.json"), "customers": [4, customers - kept - 3], "kept": [customers - kept + 1, kept], "products": shop.sizes[1],
            "admins": shop.admins, "pictures": [sha for sha, _ in shop.pictures], "picture": str(shop.folder / "picture"), "password": PASSWORD, "categories": KINDS,
            "words": [w.lower() for w in (*KIND_OF, *THING)], "intime": INTIME, "pause": self.pause, "turns": self.few(0, 4), "cancels": self.few(0.05, 0.5), "payment": 200, "scenarios": scenarios, "options": {},
            # What is told apart has no limit here: k6 would sort all the times it has every two seconds, and after some minutes it would be late itself.
            "thresholds": {"wrong": ["count==0"], "unserved": ["count==0"], "dropped_iterations": ["count==0"], "iterations{scenario:mix}": [],
                           **{f"{TIMES}{{{which}}}": [] for which in ("scenario:mix", "part:rest", "part:payment", "part:first", *(f"name:{name}" for name in LIMITS))}}, **more}

    def ask(self, shop, plan, seconds, cores=None, burst=False):
        """Runs k6 on a plan for as long as SECONDS: what it tells, the share of their time the cores of what asks were at work while it asked, of a BURST in the
        busiest half second, and the seconds of the processor the server took from then on. What comes before the load is none of it."""
        file = shop.folder / "plan.json"
        file.write_text(json.dumps(plan))
        Path(plan["summary"]).unlink(missing_ok=True)
        env = {**os.environ, "K6_COMPATIBILITY_MODE": "base", "PLAN": str(file)}
        # The keys of a connection are agreed on with X25519 alone: SG's library does not have X25519MLKEM768 yet, and those that have it would do more.
        env["GODEBUG"] = "tlsmlkem=0" + (",http2client=0" if plan["proto"] == "HTTP/1.1" else "")
        began, used, served, over = time.monotonic(), [], [], threading.Event()
        with open(shop.folder / "k6", "w") as to:
            process = subprocess.Popen([*pinned(cores), self.k6, "run", "--quiet", "--no-usage-report", "--log-format", "raw", HERE / "visits.js"], env=env, stdout=to, stderr=to)

        def look():
            while not over.wait(0.1):
                served.append((time.time(), shop.used()))
                with contextlib.suppress(OSError):
                    used.append((time.time(), web.Server.used(types.SimpleNamespace(proc=process)) + time.process_time()))
        looking = threading.Thread(target=look, daemon=True)
        looking.start()
        try:
            code = process.wait(seconds + 90)
        except subprocess.TimeoutExpired:
            process.kill()
            code = process.wait()
        over.set()
        looking.join()
        took, said = time.monotonic() - began, (shop.folder / "k6").read_text()
        # 99 is a count that is not 0, which is looked at here or told by the table.
        if code not in (0, 99) or not Path(plan["summary"]).exists():
            shop.fail(f"is not asked: k6 ended with {code} after {took:.0f} s\n{said[-3000:]}")
        seen = json.loads(Path(plan["summary"]).read_text())["metrics"]
        if count(seen, "wrong"):
            shop.fail(f"gave {count(seen, 'wrong'):,} answers that are not what they must be:\n{said[:3000]}")
        start = seen["began"]["values"]["value"] / 1000
        share = busy(used, start, None if burst else seconds) / len(cores or self.cores[2] or range(os.cpu_count()))
        return seen, share, shop.used() - next((spent for at, spent in reversed(served) if at <= start), served[0][1])

    def counted(self, shop, load):
        """`load()` with what the server and PostgreSQL took for it."""
        database = self.database.spent(quiet=False)
        seen, share, processor = load()
        answers = asked(seen)["values"]["count"] - count(seen, "unserved")
        spent = {} if database is None else {"database": (self.database.spent(quiet=False) - database) * 1e6 / answers}
        return seen, {"processor": processor * 1e6 / answers, **spent, "peak": shop.holds("VmHWM"), "share": share, "answered": answers}

    def mix(self, shop, rate, seconds, clients, shares=MIX, http2=False, cores=None, **more):
        """RATE requests a second in the visits of SHARES. The visits come when they are due, whether those before them are over or not."""
        visits, look = visits_of(shares)
        starts = rate / a_visit(shares)
        # The two do not overlap, so it is the same virtual users that open their connections and then ask. The last half second is for the last of them.
        opening = 1 + clients // OPENING
        connect = {"executor": "per-vu-iterations", "exec": "connect", "vus": clients, "iterations": 1, "maxDuration": f"{opening}s", "gracefulStop": "0s"}
        scenario = {"executor": "constant-arrival-rate", "exec": "mix", "rate": max(1, round(starts * 10)), "timeUnit": "10s", "duration": f"{seconds}s",
                    "preAllocatedVUs": clients, "maxVUs": clients, "gracefulStop": "15s", "startTime": f"{opening}s"}
        plan = self.plan(shop, {"connect": connect, "mix": scenario}, http2, visits=fractions(visits), look=fractions(look), rate=scenario["rate"] / 10,
                         apart=(opening - 0.5) / clients, **more)
        minutes = [f"{TIMES}{{minute:{n}}}" for n in range(math.ceil(seconds / 60))]
        plan["thresholds"] |= {one: [] for one in minutes}
        seen, cost = self.counted(shop, lambda: self.ask(shop, plan, seconds, cores))
        dropped = count(seen, "dropped_iterations")
        # A visit that was still on its way when k6 ended was cut off in the middle of a request.
        unserved = count(seen, "unserved") + count(seen, "late") - count(seen, "iterations{scenario:mix}")
        if not unserved:
            shares_held(shop, seen, shares)
        came = cost["answered"] / seconds
        names = {name: times(seen[key]) for name in LIMITS if count(seen, key := f"{TIMES}{{name:{name}}}")}
        return {**times(asked(seen)), **cost, "asked": rate, "came": came, "dropped": dropped, "unserved": unserved,
                # The share of their time the cores of PostgreSQL were at work.
                "database_share": cost.get("database", 0) * came / 1e6 / len(self.cores[1] or range(os.cpu_count())),
                "late": seen["late"]["values"]["p(99)"] if "late" in seen else 0, "intime": count(seen, "intime") / seconds,
                "names": names, "parts": {part: times(seen[key]) for part in ("rest", "payment", "first") if count(seen, key := f"{TIMES}{{part:{part}}}")},
                "minutes": [times(seen[one]) for one in minutes if count(seen, one)],
                "crossed": crossed(names), "placed": count(seen, "placed"), "paid": count(seen, "paid"),
                # What `trouble.py` asks for beside that: the times a customer pressed again, the requests that panicked as they were asked to, the
                # payments and the orders whose customer gave up before the end of them was known, the pictures that were 500 for want of a file
                # the program could open, and the visits k6 cut off when it ended.
                **{what: count(seen, what) for what in ("again", "panicked", "unclear", "gave_up", "broken")}, "cut": count(seen, "late") - count(seen, "iterations{scenario:mix}")}


def count(seen, name):
    return int(seen[name]["values"].get("count", 0)) if name in seen else 0


def asked(seen):
    """The times of the requests that count: where the connections were opened before the load, only those of the load."""
    return seen[load if count(seen, load := f"{TIMES}{{scenario:mix}}") else TIMES]


def times(metric):
    """What k6 tells of a time, in microseconds."""
    values = metric["values"]
    return {"count": values["count"], **{key: values[theirs] * 1000 for key, theirs in
                                         (("middle", "med"), ("95%", "p(95)"), ("99%", "p(99)"), ("99.9%", "p(99.9)"), ("longest", "max"))}}


def crossed(names):
    """The limits that were passed: the route -> the limits."""
    found = {route: [f"{share} within {most} ms" for share, most in zip(("95%", "99%"), LIMITS[route]) if seen[share] >= 1000 * most] for route, seen in names.items()}
    return {route: limits for route, limits in found.items() if limits}


def shares_held(shop, seen, shares):
    """The requests came in the shares they were to have; where there were too few of them, the draw says little."""
    counts = {group: sum(count(seen, f"http_req_duration{{name:{name}}}") for name in names) for group, names in GROUPS.items()}
    if (whole := sum(counts.values())) > 50_000:
        for group, share in shares.items():
            if abs(100 * counts[group] / whole - share) > max(0.5, share / 20):
                shop.fail(f"was asked for {group} {100 * counts[group] / whole:.2f} times in the hundred, and not {share}")


def settled(shop, runs, stock=None, more=0, quiet=True):
    """Counts the money and the stock in the database when the customers have gone. An order whose client heard nothing may be there. STOCK is what there was of
    each product, all of them STOCK where nothing is said. Of one there may be MORE than that: who runs the shop puts one in and takes it out again, and may
    be cut off between the two. Less than that is a piece sold twice. PostgreSQL has nothing to say of it all, unless it was not QUIET by what the case did
    to it, and then a deadlock alone is told."""
    ask, last = (lambda text: shop.database.ask(shop.db, text)), shop.ends["orders"]
    check.books(shop, set(map(int, ask("select id from orders where status = 'paying'").split())))
    there = int(ask(f"select count(*) from orders where id > {last}"))
    placed, unserved = sum(run["placed"] for run in runs), sum(run["unserved"] for run in runs)
    if not placed <= there <= placed + unserved:
        shop.fail(f"has {there:,} new orders, and its customers were told of {placed:,} (and not answered {unserved:,} times)")
    first = f"case product_id {' '.join(f'when {n} then {c}' for n, c in stock.items())} else {STOCK} end" if stock else str(STOCK)
    odd = ask(f"""select product_id, count, sold, {first} as first from stock left join (select product_id, sum(count) as sold from order_items join orders on orders.id = order_id
                  where order_id > {last} and status <> 'cancelled' group by product_id) as gone using (product_id)
                  where product_id <= {shop.ends['products']} and count + coalesce(sold, 0) - {first} not between 0 and {more} limit 5""")
    if odd:
        shop.fail(f"does not have the stock that is left of what there was and what was sold (product|left|sold|there was): {odd}")
    # Orders lock their products in the order of the numbers, so that they never wait for each other in a ring.
    if said := quiet and shop.database.said() or "deadlock detected" in shop.database.log.read_text(errors="replace") and "a deadlock":
        sys.exit(f"  PostgreSQL had something to say:\n{said}")


# ---- the cases. Each gives what it saw of one server.

def steady(share, **more):
    """A share of what the slowest answers in time, for ten minutes."""
    def run(desk, name):
        rate = desk.slowest * share
        with serving(desk, name) as shop:
            watchers = Watchers(shop, desk.few(EVENTS, 5))
            first = desk.mix(shop, rate, desk.warm, desk.few(CUSTOMERS, 20), **more)
            seen = desk.mix(shop, rate, desk.steady, desk.few(CUSTOMERS, 20), **more)
            watchers.end(shop)
            settled(shop, [first, seen])
        return seen
    return run


def ramp(large=False):
    """More and more asked for, until one in a thousand is late, not served or left out; then twice that. LARGE are orders of thirty products."""
    def carts(shop):
        shop.database.ask(shop.db, f"""insert into cart_items select c, id, 1 from generate_series(4, {shop.sizes[0]}) c, generate_series(1, 30) i, lateral (select 1 + (c * 37 + i * 67) % {shop.sizes[1]} as id) p
                                       where id % 20 <> 0 on conflict do nothing""")

    def run(desk, name):
        # At twice the rate more come than are answered, and they pile up.
        clients, pile, runs = desk.few(CUSTOMERS, 20), desk.few(5000, 40), []
        with serving(desk, name) as shop:
            def stage(rate, seconds, clients=clients):
                if large:
                    carts(shop)
                seen = desk.mix(shop, rate, seconds, clients)
                asked = seen["answered"] + seen["unserved"] + seen["dropped"] * a_visit(MIX)
                seen["bent"] = asked - seen["intime"] * seconds > asked / 1000
                runs.append(seen)
                return seen
            stage(500 if not desk.small else 100, desk.warm)
            rate, step, held = (1000, 1.25, None) if not desk.small else (200, 1.25, None)
            while rate:
                seen = stage(rate, desk.stage)
                if desk.small and len(runs) == 3:
                    break
                if not seen["bent"]:
                    held, rate = rate, rate * step
                elif step > 1.1 and held:
                    # Back to the last rate it held, and on in smaller steps.
                    rate, step = held * 1.06, 1.06
                else:
                    break
            best = max(runs[1:], key=lambda one: one["intime"])
            double = stage(2 * rate, 2 * desk.stage if not desk.small else desk.stage, pile)
            settled(shop, runs, more=sum(one["unserved"] for one in runs))
            return {"intime": best["intime"], "bends": rate, "double": double["intime"], "doubleall": double["came"], "processor": best["processor"], **({"database": best["database"]} if "database" in best else {}),
                    "peak": double["peak"], **{what: max(one[what] for one in runs[1:-1]) for what in ("share", "database_share")}, "stages": [{k: v for k, v in one.items() if k not in ("names", "minutes")} for one in runs]}
    return run


def sale(several=False):
    """A thousand customers press at the same moment, ten times, each time for another product of which there are a hundred; with SEVERAL, for two
    of ten products."""
    def run(desk, name):
        buyers, rounds, there, every = desk.few(1000, 30), desk.few(10, 2), desk.few(100, 5), desk.few(4000, 1500)
        stock, carts = {}, []
        for round_ in range(rounds):
            wanted = [n for n in range(1 + 40 * round_, 1 + 40 * round_ + 40) if n % 20][:10 if several else 1]
            stock |= dict.fromkeys(wanted, there)
            for k in range(buyers):
                products = {wanted[k % 10], wanted[(k + 1 + k // 10 % 9) % 10]} if several else wanted
                carts += [(4 + round_ * buyers + k, n, 1) for n in products]

        def prepare(shop):
            shop.database.ask(shop.db, "".join(table("cart_items (customer_id, product_id, count)", carts)) + f"update stock set count = {there} where product_id in ({', '.join(map(str, stock))});")
        with serving(desk, name, prepare) as shop:
            length = every * (rounds + 1) / 1000
            scenario = {"executor": "per-vu-iterations", "exec": "sale", "vus": buyers, "iterations": rounds, "maxDuration": f"{length + 60:.0f}s"}
            plan = desk.plan(shop, {"sale": scenario}, False, buyers=buyers, every=every)
            seen, cost = desk.counted(shop, lambda: desk.ask(shop, plan, length + 60, burst=True))
            placed, soldout, heard = count(seen, "placed"), count(seen, "soldout"), seen["told"]["values"]
            settled(shop, [{"placed": placed, "unserved": count(seen, "unserved")}], stock)
            left = int(shop.database.ask(shop.db, f"select sum(count) from stock where product_id in ({', '.join(map(str, stock))})"))
            if placed + soldout != buyers * rounds or not several and (placed != there * rounds or left):
                shop.fail(f"sold {placed} times and refused {soldout} of {buyers * rounds}, with {left} left of {there * len(stock)}")
            return {"told": heard["med"] * 1000, "told95": heard["p(95)"] * 1000, "told99": heard["p(99)"] * 1000, "toldmost": heard["max"] * 1000, "again": count(seen, "again"), **cost}
    return run


def morning(http2=False):
    """Nobody, and a second later five thousand customers, each with a connection of its own, who stay and look around."""
    def run(desk, name):
        crowd = desk.few(5000, 50)
        with serving(desk, name) as shop:
            scenario = {"executor": "constant-arrival-rate", "exec": "morning", "rate": crowd, "timeUnit": "1s", "duration": "1s", "preAllocatedVUs": crowd + 5, "maxVUs": crowd + 5,
                        "gracefulStop": "60s"}
            plan = desk.plan(shop, {"morning": scenario}, http2, look=fractions(visits_of(MIX)[1]))
            # A handshake costs k6 more than it costs a server, and PostgreSQL has little to do meanwhile: k6 has its cores too.
            wide = desk.cores[2] and desk.cores[1] + desk.cores[2]
            seen, cost = desk.counted(shop, lambda: desk.ask(shop, plan, 80, cores=wide, burst=True))
            first, rest = seen["opened"]["values"], times(seen["http_req_duration{part:rest}"])
            return {"opened": first["med"] * 1000, "opened95": first["p(95)"] * 1000, "opened99": first["p(99)"] * 1000, "openedmost": first["max"] * 1000,
                    **{key: rest[key] for key in ("middle", "99%")}, "unserved": count(seen, "unserved"), "dropped": max(0, crowd - first["count"] - count(seen, "unserved")), **cost}
    return run


CUT = b"terminating connection due to administrator command"


def end_alone(database):
    """Ends the database where nobody is connected. PostgreSQL may still have a process for a connection that is gone, cuts it as it ends, and
    says so (choice 4539); that is nothing a shop did, and what comes after reads the same log."""
    size = database.log.stat().st_size
    database.end()
    said = database.log.read_bytes()
    database.log.write_bytes(said[:size] + b"".join(line for line in said[size:].splitlines(True) if CUT not in line))


def start(later=False):
    """From the start of the program to its first right answer that comes from the database, twenty times; with LATER the database is there five
    seconds after the program, and the time is from then."""
    def run(desk, name):
        took, held = [], []
        with serving(desk, name, begin=False) as shop:
            for _ in range(desk.few(5 if later else 20, 2)):
                if later:
                    # Nobody is connected: the program has ended, or is not started yet.
                    end_alone(desk.database)
                began = time.monotonic()
                shop.start()
                if later:
                    shop.until("/ready", 503)
                    time.sleep(max(0, desk.few(5, 0.5) - (time.monotonic() - began)))
                    began = desk.database.start()
                asking = check.Client(shop)
                while True:
                    try:
                        if asking.send(check.asked("GET", "/products?size=1"), tally=False).status == 200:
                            break
                    except OSError:
                        asking.connection = None
                    if shop.process.poll() is not None or time.monotonic() - began > 30:
                        shop.fail("does not answer 30 s after its start")
                    time.sleep(0.0005)
                took.append((time.monotonic() - began) * 1e6)
                held.append(shop.holds())
                shop.process.send_signal(signal.SIGTERM)
                if shop.process.wait(30) != 0:
                    shop.fail(f"ended with {shop.process.returncode}")
        size = measure.stripped_size(Path(shutil.copy(shop.program, shop.folder / "program")))
        return {"start": statistics.median(took), "startmost": max(took), "first": statistics.median(held), "size": size, "share": 0}
    return run


def payments(wait):
    """The mix at 40%, while the service that takes payments answers after WAIT seconds; a shop waits for three."""
    def run(desk, name):
        rate = desk.slowest * 0.4
        # Those who wait for their payment, on top of the others.
        more = round(rate * visits_of(MIX)[0]["buy"] / 1000 * min(wait, 3) * 1.5) + 10
        with serving(desk, name, wait=wait) as shop:
            how = {"clients": desk.few(CUSTOMERS, 20) + more, "payment": 200 if wait < 3 else 502}
            first, seen = desk.mix(shop, rate, desk.warm, **how), desk.mix(shop, rate, desk.seconds, **how)
            settled(shop, [first, seen])
        # That a payment passes the limit of its route is what this case is made of.
        seen["crossed"].pop("POST /orders/{id}/payment", None)
        return {**seen, **seen["parts"]["rest"], "paying": seen["parts"]["payment"]["middle"], "paying99": seen["parts"]["payment"]["99%"]}
    return run


def cases(closing):
    """(name, what it is, what runs it): the first inputs, or the second, which nothing is mended against (choice 4057)."""
    if closing:
        return [("steady-70", "A third of the requests about orders, over HTTP/2, 70% of what the slowest answers", steady(0.7, shares=ORDERS, http2=True)),
                ("ramp", "More and more, orders of thirty products", ramp(large=True)),
                ("sale", "1,000 customers at once for two of ten products each, 100 of each there, ten times", sale(several=True)),
                ("morning", "5,000 customers within a second, over HTTP/2", morning(http2=True)),
                ("start", "The database is there five seconds after the program", start(later=True)),
                ("payments", "The service that takes payments does not answer in time", payments(4))]
    return [("steady-40", "40% of what the slowest answers", steady(0.4)),
            ("steady-70", "70% of what the slowest answers", steady(0.7)),
            ("ramp", "More and more, until it falls behind, and twice that", ramp()),
            ("sale", "1,000 customers at once for one product, 100 of it there, ten times", sale()),
            ("morning", "5,000 customers within a second, each with a new connection", morning()),
            ("start", "From the start of the program to its first answer", start()),
            ("payments", "The service that takes payments answers after two seconds", payments(2))]


# ---- a day

def lane():
    """One server for a day, told what to do line by line: `{"seconds": 3600, "rate": 1500}`; its answers are lines too. The end of what it is told is its end."""
    setting = json.loads(sys.stdin.readline())
    name, cores = setting["name"], setting["cores"]
    if cores[2]:
        os.sched_setaffinity(0, cores[2])
    # Rows are changed all day, so what cleans up after them has to run.
    database = postgres.Postgres(check.OUT, cores[1], f"postgres-{name}")
    # No shop is there yet: the one connection was that of the question for the version of the server.
    end_alone(database)
    database.start(autovacuum="on")
    desk = Desk({name: setting["program"]}, database, cores, small=setting["small"], beside="_day")
    with serving(desk, name) as shop:
        watchers = Watchers(shop, desk.few(EVENTS, 5))
        print(json.dumps({"ready": True}), flush=True)
        for line in sys.stdin:
            told = json.loads(line)
            part = desk.few(PART, 1)
            runs = [desk.mix(shop, told["rate"], min(part, told["seconds"]), desk.few(CUSTOMERS // 4, 20), cores=cores[2]) for _ in range(max(1, told["seconds"] // part))]
            seen = whole(runs)
            seen["holds"] = shop.holds()
            seen["log"] = shop.rotate()
            seen["kept"] = int(database.ask(shop.db, f"select pg_database_size('{shop.db}')"))
            settled(shop, runs)
            shop.archive()
            print(json.dumps(seen), flush=True)
        watchers.end(shop)
    database.stop()


def whole(parts):
    """An hour of the day from its parts: the middle one of the times, the sum of what is counted, and the most or the mean of the rest."""
    how = {**dict.fromkeys(("middle", "95%", "99%", "99.9%"), statistics.median), **dict.fromkeys(("count", "answered", "dropped", "unserved", "placed", "paid"), sum),
           **dict.fromkeys(("longest", "peak", "share", "database_share", "late"), max)}
    return {key: how.get(key, statistics.mean)([one[key] for one in parts]) for key, value in parts[0].items() if isinstance(value, (int, float))}


def day(programs, rate, hours, seconds, alone, small):
    """Each server with cores and a database of its own, all at once for so many HOURS of so many SECONDS; before and after that each ALONE for a while."""
    cores = [] if MACOS else sorted(os.sched_getaffinity(0))
    each = len(cores) // len(programs)
    if not small and each < 4:
        sys.exit(f"a day needs four cores for each server and what goes with it: {4 * len(programs)}, and there are {len(cores)}")
    if each >= 4:
        lots = [split(cores[i * each:(i + 1) * each]) for i in range(len(programs))]
    else:
        lots = [(None, None, None)] * len(programs)
    lanes = {}

    def ask(name, line=None):
        if line:
            lanes[name].stdin.write(json.dumps(line) + "\n")
            lanes[name].stdin.flush()
        said = lanes[name].stdout.readline()
        if not said:
            sys.exit(f"  the day of {NAMES[name]} is over: its lane ended with {lanes[name].wait()}")
        return json.loads(said)

    def together(line):
        found = {}
        threads = [threading.Thread(target=lambda name=name: found.update({name: ask(name, line)})) for name in lanes]
        for thread in threads:
            thread.start()
        for thread in threads:
            thread.join()
        if set(found) != set(lanes):
            sys.exit("the day is over")
        return found
    try:
        for name, lot in zip(programs, lots):
            lanes[name] = subprocess.Popen([sys.executable, HERE / "load.py", "--lane"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
            lanes[name].stdin.write(json.dumps({"name": name, "program": str(programs[name]), "cores": lot, "small": small}) + "\n")
            lanes[name].stdin.flush()
        for name in lanes:
            ask(name)
        before = {name: ask(name, {"rate": rate, "seconds": alone}) for name in lanes}
        found = []
        for hour in range(hours):
            found.append(together({"rate": rate, "seconds": seconds}))
            print(f"  hour {hour + 1} of {hours}: " + ", ".join(f"{NAMES[n]} 99% {s['99%'] / 1000:.2f} ms, {s['holds'] / web.MB:.0f} MB" for n, s in found[-1].items()), file=sys.stderr, flush=True)
        after = {name: ask(name, {"rate": rate, "seconds": alone}) for name in lanes}
        for name, one in lanes.items():
            one.stdin.close()
            if one.wait(120) != 0:
                sys.exit(f"  the day of {NAMES[name]} did not end well")
        return {"before": before, "hours": found, "after": after, "rate": rate}
    finally:
        for one in lanes.values():
            if one.poll() is None:
                one.terminate()


# ---- the tables

NOTHING = "k6 left out visits that were due, or its cores or those of PostgreSQL had less than a fifth of their time left: this says nothing of the server."


def valid(one, dropped=True):
    """Whether a row says something of the server, and not of what asks it or of PostgreSQL. In `ramp` visits are DROPPED on purpose."""
    return not (dropped and one.get("dropped")) and one["share"] <= 0.8 and one.get("database_share", 0) <= 0.8


def report(result):
    print(f"\nOn {result['machine']['system']}, {result['machine']['architecture']}: the server on {result['cores'][0]} cores, PostgreSQL {result['postgres']} on {result['cores'][1]}, k6 {K6} and the "
          f"payments on {result['cores'][2]}; medians of {len(result['rounds'])}. In the last column more than 1 is SG behind.")
    if result.get("slowest"):
        print(f"The slowest answers {result['slowest']:,.0f} requests a second in time ({INTIME} ms); the steady rates are shares of that.")
    for name, what in result["cases"]:
        runs = [r[name] for r in result["rounds"]]
        builds = list(runs[0])
        print(f"\n### {name}: {what[0].lower()}{what[1:]}\n\n| | " + " | ".join(builds) + " | SG and the best of the others |\n|---|" + "---:|" * (len(builds) + 1))
        out = [b for b in builds if not all(valid(r[b], name != "ramp") for r in runs)]
        for key, middle, behind, best in web.rows_of(result, name):
            words, form, unit, _ = web.SHOWN[key]
            shown = "—" if behind is None else f"**{behind:.2f}** ({best})" if behind > LINE else f"{behind:.2f} ({best})"
            print(f"| {words} | " + " | ".join(form.format(middle[b] / unit) + ("†" if b in out else "") for b in builds) + f" | {shown} |")
        if out:
            print(f"\n† {NOTHING}")
        passed = {b: sorted({route for r in runs for route in r[b].get("crossed", {}) if route in LIMITS}) for b in builds}
        for b, routes in passed.items():
            if routes:
                print(f"\nPast their limit for {b}: {', '.join(routes)}.")
        if "names" in runs[0][builds[0]]:
            print("\n| 95% and 99% within, ms | " + " | ".join(builds) + " |\n|---|" + "---:|" * len(builds))
            for route in LIMITS:
                if all(route in r[b]["names"] for r in runs for b in builds):
                    cells = (" / ".join(f"{statistics.median(r[b]['names'][route][k] for r in runs) / 1000:.2f}" for k in ("95%", "99%")) for b in builds)
                    print(f"| `{route}` | " + " | ".join(cells) + " |")
    if "day" in result:
        report_day(result["day"])


DAY = [("Middle answer, ms", "middle", "{:.2f}", 1000), ("95% within, ms", "95%", "{:.2f}", 1000), ("99% within, ms", "99%", "{:.2f}", 1000), ("99.9% within, ms", "99.9%", "{:.2f}", 1000),
       ("The longest, ms", "longest", "{:.1f}", 1000), ("Processor for an answer, µs", "processor", "{:.1f}", 1), ("Memory at its end, MB", "holds", "{:.1f}", web.MB),
       ("Requests not served", "unserved", "{:,.0f}", 1), ("Visits k6 left out", "dropped", "{:,.0f}", 1), ("The log, MB", "log", "{:,.0f}", web.MB), ("The database, MB", "kept", "{:,.0f}", web.MB)]


def report_day(seen):
    builds, hours = list(seen["before"]), seen["hours"]
    print(f"\n### day: {len(hours)} hours at {seen['rate']:,.0f} requests a second, side by side\n")
    print("| | " + " | ".join(f"{NAMES[b]}, {when}" for b in builds for when in ("first hour", "last hour")) + " |\n|---|" + "---:|" * (2 * len(builds)))
    for words, key, form, unit in DAY:
        print(f"| {words} | " + " | ".join(form.format(hour[b][key] / unit) for b in builds for hour in (hours[0], hours[-1])) + " |")
    print("\nEach alone, the others idle:\n\n| | " + " | ".join(f"{NAMES[b]}, {when}" for b in builds for when in ("before", "after")) + " |\n|---|" + "---:|" * (2 * len(builds)))
    for words, key, form, unit in DAY[:6]:
        print(f"| {words} | " + " | ".join(form.format(seen[when][b][key] / unit) for b in builds for when in ("before", "after")) + " |")
    print("\n| Hour | " + " | ".join(f"{NAMES[b]}, 99% ms | {NAMES[b]}, MB" for b in builds) + " |\n|---:|" + "---:|" * (2 * len(builds)))
    for i, hour in enumerate(hours):
        print(f"| {i + 1} | " + " | ".join(f"{hour[b]['99%'] / 1000:.2f} | {hour[b]['holds'] / web.MB:.1f}" for b in builds) + " |")
    if out := [f"{NAMES[b]} in hour {i + 1}" for i, hour in enumerate(hours) for b in builds if not valid(hour[b])]:
        print(f"\n{', '.join(out)}: {NOTHING}")


def page(result, to):
    """The steady rates as a page of HTML: each route and each minute with the five times that count."""
    out = ["<!doctype html><html lang=en><meta charset=utf-8><meta name=viewport content='width=device-width'><title>The shop at a steady rate</title><style>"
           ":root{color-scheme:light dark}body{font:15px/1.5 system-ui,sans-serif;margin:2rem auto;max-width:80rem;padding:0 1rem}table{border-collapse:collapse;display:block;overflow-x:auto;margin:1rem 0 2rem}"
           "th,td{padding:.2rem .7rem;text-align:right;border-bottom:1px solid #8884;font-variant-numeric:tabular-nums;white-space:nowrap}th:first-child,td:first-child{text-align:left}</style>"
           f"<h1>The shop at a steady rate</h1><p>{html.escape(result['machine']['system'])}, {result['taken']}, asked by k6 {K6}. Milliseconds from the moment a request was sent to the end of its answer."]
    columns = (("50%", "middle"), ("95%", "95%"), ("99%", "99%"), ("99.9%", "99.9%"), ("longest", "longest"))
    for name, what in result["cases"]:
        if not name.startswith("steady"):
            continue
        runs = [r[name] for r in result["rounds"]]
        out.append(f"<h2>{html.escape(what)}</h2>")
        for build in runs[0]:
            routes = [("All of them", [r[build] for r in runs])] + [(route, [r[build]["names"][route] for r in runs]) for route in LIMITS if all(route in r[build]["names"] for r in runs)]
            minutes = [(str(n), seen) for n, seen in enumerate(zip(*(r[build]["minutes"] for r in runs)), 1)]
            out.append(f"<h3>{build}</h3>" + ("" if all(valid(r[build]) for r in runs) else f"<p>K6 left{NOTHING.removeprefix('k6 left')}"))
            for first, rows in (("Minute", minutes), ("Route", routes)):
                out.append(f"<table><tr><th>{first}<th>Requests" + "".join(f"<th>{c}" for c, _ in columns))
                for row, seen in rows:
                    out.append(f"<tr><td>{html.escape(row)}<td>{statistics.median(s['count'] for s in seen):,.0f}" + "".join(f"<td>{statistics.median(s[k] for s in seen) / 1000:.2f}" for _, k in columns))
                out.append("</table>")
    to.write_text("\n".join(out) + "\n", encoding="utf-8")


# ---- k6 held to another tool

@contextlib.contextmanager
def awake(cores):
    """Keeps processors from going to sleep: on each a loop that runs only while nothing else wants to."""
    loop = "import os\nos.sched_setscheduler(0, os.SCHED_IDLE, os.sched_param(0))\nwhile True: pass"
    loops = [subprocess.Popen([*pinned([core]), sys.executable, "-c", loop]) for core in cores]
    try:
        yield
    finally:
        for one in loops:
            one.kill()
            one.wait()


def tools(desk, name, rate):
    """The same page at the same rate, asked for by k6 and by `oha`; by `oha` from when a request was sent, as k6 counts, and from when it was due."""
    seconds, clients, rows = 7, 100, []

    def k6s(shop):
        scenario = {"executor": "constant-arrival-rate", "exec": "mix", "rate": round(rate), "timeUnit": "1s", "duration": f"{seconds}s", "preAllocatedVUs": clients, "maxVUs": clients}
        seen, share, _ = desk.ask(shop, desk.plan(shop, {"mix": scenario}, False, visits=[["one", 1]], look=[], rate=round(rate)), seconds)
        if count(seen, "dropped_iterations"):
            print(f"  k6 left out {count(seen, 'dropped_iterations')}", file=sys.stderr)
        return times(asked(seen)), share

    def ohas(shop, *more):
        before, began = resource.getrusage(resource.RUSAGE_CHILDREN), time.monotonic()
        said = json.loads(measure.run([web.tools() / "oha", "-q", str(round(rate)), *more, "-z", f"{seconds}s", "-c", str(clients), "--no-tui", "--output-format", "json",
                                       "--insecure", f"https://127.0.0.1:{shop.port}/products/17"]).stdout)
        after, took = resource.getrusage(resource.RUSAGE_CHILDREN), time.monotonic() - began
        within = said["latencyPercentiles"]
        return ({"middle": within["p50"] * 1e6, "95%": within["p95"] * 1e6, "99%": within["p99"] * 1e6, "99.9%": within["p99.9"] * 1e6, "longest": said["summary"]["slowest"] * 1e6},
                (after.ru_utime + after.ru_stime - before.ru_utime - before.ru_stime) / took / len(desk.cores[2] or range(os.cpu_count())))
    ways = {"k6, from when it was sent": k6s, "`oha`, from when it was sent": ohas, "`oha`, from when it was due": lambda shop: ohas(shop, "--latency-correction")}
    with serving(desk, name) as shop:
        for _ in range(2):
            rows += [(way, *ask(shop)) for way, ask in ways.items()]
        # The clock of `oha` counts in milliseconds: what is due within one goes out together, to processors that slept until then, and a virtual one takes long to
        # wake. k6 spreads them. Now none sleeps, and the two are to say the same.
        with awake(sum(desk.cores, [])):
            for _ in range(2):
                rows += [(f"{way}, no processor asleep", *ask(shop)) for way, ask in ways.items()]
    ways = [way + more for more in ("", ", no processor asleep") for way in ways]
    print(f"\n`GET /products/17` of {NAMES[name]}, {rate:,.0f} a second, {clients} clients, {seconds} s, two runs each in turn; ms\n\n| | 50% | 95% | 99% | 99.9% | longest | of its cores |\n|---|---:|---:|---:|---:|---:|---:|")
    for way, seen, share in sorted(rows, key=lambda row: ways.index(row[0])):
        print(f"| {way} | " + " | ".join(f"{seen[k] / 1000:.3f}" for k in ("middle", "95%", "99%", "99.9%", "longest")) + f" | {share:.0%} |")


# ---- the whole

def self_test():
    script = (HERE / "visits.js").read_text()
    # Every route of the shop is asked for, by its name.
    asked = set(re.findall(r"ask\('([A-Z]+ /[^']*)'", script)) | {"GET /health", "GET /ready", "GET /metrics"}
    assert asked == set(ROUTES), f"asked for and not there, there and not asked for: {asked ^ set(ROUTES)}"
    assert set(re.findall(r"^    (\w+)\(d\) \{", script, re.M)) == set(VISITS), "the visits of visits.js are not those counted here"
    assert sorted(name for names in GROUPS.values() for name in names) == sorted([*ROUTES, "refused"])
    for shares in (MIX, ORDERS):
        assert sum(shares.values()) == 100
        visits, look = visits_of(shares)
        got = {"browse": visits["buy"] + visits["fill"] + look["browse"], "product": visits["buy"] + visits["fill"] + look["product"], "cart": 2 * visits["buy"] + 5 * visits["fill"],
               "order": 3 * visits["buy"] + 4 * visits["follow"], "image": look["image"], "refused": visits["wrong"],
               "rest": sum(visits[one] * VISITS[one] for one in ("account", "sign", "life", "admin", "catalog", "ops"))}
        assert all(abs(got[group] - 10 * share) < 1e-9 for group, share in shares.items()), got
        assert abs(sum(visits[one] * VISITS[one] for one in visits) - 1000) < 1e-9
    for closing in (False, True):
        names = [case[0] for case in cases(closing)]
        assert len(names) == len(set(names))
    run = {"middle": 1000.0, "95%": 2000.0, "99%": 3000.0, "99.9%": 4000.0, "longest": 5000.0, "processor": 50.0, "peak": 10 * web.MB, "share": 0.5, "count": 7,
           "names": {"GET /products": {"middle": 1.0, "95%": 1500.0, "99%": 2500.0, "99.9%": 3.0, "longest": 4.0, "count": 5}}, "crossed": {"GET /products": ["99% within 100 ms"]}}
    result = {"rounds": [{"steady-40": {"SG": run, "Go": {**run, "99%": 1500.0, "share": 0.9, "crossed": {}}}}], "builds": ["SG", "Go"], "cores": [2, 2, 4], "postgres": "18.1", "slowest": 9000.0, "taken": "now",
              "machine": {"system": "Linux <1>", "architecture": "arm64"}, "cases": [("steady-40", "40% of what the slowest answers")]}
    with contextlib.redirect_stdout(io.StringIO()) as text:
        report(result)
    for line in ("| 99% within, ms | 3.000 | 1.500† | **2.00** (Go) |", f"† {NOTHING}", "Past their limit for SG: GET /products.", "| `GET /products` | 1.50 / 2.50 | 1.50 / 2.50 |",
                 "The slowest answers 9,000 requests a second in time"):
        assert line in text.getvalue(), text.getvalue()
    assert crossed({"GET /cart": {"95%": 49_999.0, "99%": 100_000.0}, "POST /session": {"95%": 50_000.0, "99%": 100_000.0}}) == {"GET /cart": ["99% within 100 ms"]}
    assert valid({"share": 0.5}) and valid({"share": 0.5, "dropped": 1}, False)
    assert not any(valid({"share": 0.5, **more}) for more in ({"share": 0.9}, {"dropped": 1}, {"database_share": 0.9}))
    # Two processors for a second, then half of one; what was taken before the start is not counted.
    used = [(0.0, 5.0), (1.0, 7.0), (1.5, 8.0), (2.0, 9.0), (2.5, 9.25), (3.0, 9.5)]
    assert busy(used, 1.0, 2.0) == 1.25 and busy(used, 1.0) == 2.0 and busy(used, 5.0) == busy(used, 5.0, 1.0) == 0.0
    hour = [{"99%": 3.0, "longest": 9.0, "dropped": 1, "processor": 50.0, "share": 0.5, "names": {}}, {"99%": 1.0, "longest": 7.0, "dropped": 0, "processor": 60.0, "share": 0.9, "names": {}},
            {"99%": 2.0, "longest": 8.0, "dropped": 2, "processor": 70.0, "share": 0.6, "names": {}}]
    assert whole(hour) == {"99%": 2.0, "longest": 9.0, "dropped": 3, "processor": 60.0, "share": 0.9}
    # Every part of a machine has a core, and none is in two parts.
    for there in (list(range(n)) for n in (4, 8, 12, 16, 64)):
        assert sum(split(there), []) == there and all(split(there))
    assert [[len(part) for part in split(list(range(n)))] for n in (4, 8, 12)] == [[1, 2, 1], [1, 4, 3], [1, 7, 4]]
    # Of what a server said while it was ended alone, only that it cut a connection is taken away; what it said before stays.
    with tempfile.TemporaryDirectory() as folder:
        log = Path(folder) / "log"
        before = b"LOG:  ready\nFATAL:  " + CUT + b"\n"
        log.write_bytes(before)
        alone = types.SimpleNamespace(log=log, end=lambda: log.write_bytes(log.read_bytes() + b"LOG:  fast shutdown\nFATAL:  " + CUT + b"\nFATAL:  the disk is full\n"))
        end_alone(alone)
        assert log.read_bytes() == before + b"LOG:  fast shutdown\nFATAL:  the disk is full\n", log.read_bytes()
    print("the visits make up their shares, and the arithmetic holds")


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("names", nargs="*", metavar="CASE", help="only the cases whose names begin so")
    parser.add_argument("--linux", action="store_true", help="on Linux, in the image `sg-server`")
    parser.add_argument("--closing", action="store_true", help="the second input in place of the first")
    parser.add_argument("--check", action="store_true", help="every case of both inputs, briefly")
    parser.add_argument("--day", action="store_true", help="24 hours, the servers side by side")
    parser.add_argument("--hours", type=int, default=24, help="with --day")
    parser.add_argument("--rate", type=float, help="with --day and --tools: the requests a second")
    parser.add_argument("--tools", action="store_true", help="k6 held to oha")
    parser.add_argument("--self-test", action="store_true", help="only the shares and the arithmetic")
    parser.add_argument("--list", action="store_true", help="the cases, nothing started")
    parser.add_argument("--only", default="sg,go,rust", help="only these servers, with commas between them")
    parser.add_argument("--rounds", type=int, default=3)
    parser.add_argument("--seconds", type=int, default=STEADY, help="how long a steady rate is held")
    parser.add_argument("--slowest", type=float, help="the requests a second the steady rates are shares of")
    parser.add_argument("--seed", type=int, default=None, help="the seed the order of the servers is drawn from")
    parser.add_argument("--cores", type=lambda said: tuple(map(int, said.split(","))), metavar="S,P,K", help="so many cores for the server, PostgreSQL and k6, as 2,3,3")
    parser.add_argument("--tables", nargs="+", metavar="FILE", help="the tables of runs kept, nothing measured")
    parser.add_argument("--lane", action="store_true", help=argparse.SUPPRESS)
    parser.add_argument("--part", choices=("first", "second", "day"), help=argparse.SUPPRESS)
    a = parser.parse_args()
    if a.self_test:
        return self_test()
    if a.lane:
        return lane()
    if a.tables:
        for path in a.tables:
            report(json.loads(Path(path).read_text(encoding="utf-8")))
        return None
    if a.list:
        for closing in (False, True):
            print("The second input:" if closing else "The first input:")
            for name, what, _ in cases(closing):
                print(f"  {name:10} {what}")
        return None
    if a.linux:
        settings = ("net.core.somaxconn=65535", "net.ipv4.tcp_max_syn_backlog=65535")
        sys.exit(measure.on_linux("trials/shop/load/load.py", [w for w in sys.argv[1:] if w != "--linux"], [("shop/shop-go", HERE.parent / "go", [])], RUNS.name, settings, files=65536, share=0.8))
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
    if a.part == "day":
        shown({"cases": [], "rounds": [], "day": day(programs, 200, 2, 2, 1, True), "cores": [0, 0, 0], "postgres": "of each server"}, "day")
        return None
    if a.day:
        if not a.rate:
            sys.exit("a day needs its rate: half of what the slowest answers in time")
        return keep({"cases": [], "rounds": [], "day": day(programs, a.rate, a.hours, 3600, 600, False), "cores": [0, 0, 0], "postgres": "of each server"}, "day")
    # In a check many run side by side, and none has cores of its own.
    cores = parts(a.cores) if not a.check else (None, None, None)
    if cores[2]:
        # This program and all it starts but the servers, k6 first of all.
        os.sched_setaffinity(0, cores[2])
    name = next(iter(programs))
    database = postgres.Postgres(check.OUT, cores[1], f"postgres-{name}-{a.part}" if a.check else "postgres")
    if a.check:
        desk = Desk(programs, database, cores, seconds=2, steady=2, small=True, beside=f"_{a.part}")
        desk.slowest, closing = 400, a.part == "second"
        tried, seen = [case for case in cases(closing) if not a.names or any(case[0].startswith(n) for n in a.names)], {}
        for case, _, run in tried:
            began = time.monotonic()
            seen[case] = {NAMES[name]: run(desk, name)}
            if left := seen[case][NAMES[name]].get("unserved"):
                sys.exit(f"  {case}: {left} requests were not served, or their answers broke off, and so few were asked at once")
            print(f"  {NAMES[name]}: {case}{', the second input' if closing else ''}, {time.monotonic() - began:.1f} s", file=sys.stderr, flush=True)
        database.stop()
        if not a.names and (never := set(LIMITS) - {route for one in seen.values() for route in one[NAMES[name]].get("names", ())}):
            sys.exit(f"  never asked for: {', '.join(sorted(never))}")
        shown({"cases": [case[:2] for case in tried], "rounds": [seen], "builds": [NAMES[name]], "slowest": desk.slowest, "cores": [0, 0, 0], "postgres": database.version}, name)
        return None
    desk = Desk(programs, database, cores, steady=a.seconds)
    if a.tools:
        return tools(desk, name, a.rate or 2000)
    seed = a.seed if a.seed is not None else random.SystemRandom().randrange(1 << 32)
    draw, taken = random.Random(seed), datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    desk.slowest = a.slowest
    if not desk.slowest and any(case[0].startswith(("steady", "payments")) for case in chosen):
        found = {name: ramp()(desk, name) for name in programs}
        desk.slowest = min(one["intime"] for one in found.values())
        print("  the most answered in time, a second: " + ", ".join(f"{NAMES[n]} {one['intime']:,.0f} (k6 at {one['share']:.0%})" for n, one in found.items()), file=sys.stderr, flush=True)
    rounds = []
    for number in range(1, a.rounds + 1):
        seen = {}
        for case, _, run in draw.sample(chosen, len(chosen)):
            found = {name: run(desk, name) for name in draw.sample(list(programs), len(programs))}
            seen[case] = {NAMES[name]: found[name] for name in programs}
            print(f"  round {number} of {a.rounds}: {case}", file=sys.stderr, flush=True)
        rounds.append(seen)
    keep({"cases": [case[:2] for case in chosen], "builds": [NAMES[name] for name in programs], "steady": a.seconds, "taken": taken, "seed": seed, "closing": a.closing, "slowest": desk.slowest,
          "cores": [len(some) for some in cores], "postgres": database.version, "rounds": rounds}, "closing" if a.closing else "first")
    return None


def beside(programs, names):
    """The check: each input of each server in a process of its own, and a day of a few seconds, side by side."""
    began, failed = time.monotonic(), False
    # Fetched here if it is not there, or each of them would fetch it.
    k6()
    jobs = [(name, part) for name in programs for part in (("first", "second") if names else ("first", "second", "day"))]

    def run(job):
        return subprocess.run([sys.executable, *sys.argv, "--only", job[0], "--part", job[1]], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    # On a small machine fewer at once, or a request would wait longer for a processor than its customer does.
    with concurrent.futures.ThreadPoolExecutor(max(1, os.cpu_count() * 3 // 4)) as pool:
        for (name, part), one in zip(jobs, pool.map(run, jobs)):
            failed |= one.returncode != 0
            print(f"{NAMES[name]}, {part}: {'WRONG' if one.returncode else 'as it must be'}\n{one.stdout if one.returncode or names else ''}", end="", flush=True)
    print(f"{time.monotonic() - began:.0f} s", flush=True)
    sys.exit(failed)


def shown(result, name):
    """That the tables and the page can be made of what a check saw."""
    result = {"taken": "now", **result, **measure.machine()}
    with contextlib.redirect_stdout(io.StringIO()) as text:
        report(result)
    page(result, check.OUT / f"steady-of-{name}.html")
    assert all(f"### {case}" in text.getvalue() for case, _ in result["cases"]), text.getvalue()


def keep(result, kind):
    taken = result.setdefault("taken", datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%SZ"))
    result |= measure.machine()
    RUNS.mkdir(parents=True, exist_ok=True)
    path = RUNS / f"shop-{kind}-{sys.platform}-{taken}.json"
    path.write_text(json.dumps(result, indent=1) + "\n", encoding="utf-8")
    if any(name.startswith("steady") for name, _ in result["cases"]):
        page(result, RUNS / "steady.html")
    print(f"  every number is in {path}", file=sys.stderr, flush=True)
    report(result)


if __name__ == "__main__":
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(1))
    sys.exit(main())
