#!/usr/bin/env python3
"""Holds each server of the shop to the model of `model.py`, as README.md says (choice 4516). Run from the repository's root:

    python3 trials/shop/check.py                       the three servers, 6,000 requests drawn from a seed after those written here by hand
    python3 trials/shop/check.py --servers sg          one of them
    python3 trials/shop/check.py --short               1,000 requests drawn
    python3 trials/shop/check.py --seed 7              another draw
    SG_COMPILER=path python3 trials/shop/check.py      the same with another build of sg

It makes a server of PostgreSQL of its own and takes the payments itself. Nothing is measured.
"""
import argparse
import collections
import concurrent.futures
import dataclasses
import hashlib
import http.client
import http.server
import json
import os
import random
import re
import secrets
import select
import shutil
import signal
import ssl
import subprocess
import sys
import threading
import time
import traceback
import urllib.parse
from email.utils import parsedate_to_datetime
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent), str(HERE)]

import measure  # noqa: E402
import postgres  # noqa: E402
from data import PASSWORD, Data  # noqa: E402
from model import ROUTES, Model, known, learn, written  # noqa: E402

OUT = measure.OUT / "shop"
CONNECTIONS = 20
DRAIN = 500
PNG = b"\x89PNG\r\n\x1a\n"
# What SG's driver sends before the first command of a connection given again, so that its session is as a new one's: a transaction, which ends with a
# `commit`; those of Go and Rust send nothing.
RESET = ("begin isolation level read committed", "close all", "set session authorization default", "reset all", "unlisten *",
         "select pg_catalog.pg_advisory_unlock_all()", "discard temp", "discard sequences")


@dataclasses.dataclass
class Ask:
    method: str
    path: str
    query: dict = dataclasses.field(default_factory=dict)
    headers: dict = dataclasses.field(default_factory=dict)
    body: bytes = b""
    cookie: str | None = None
    session: str | None = None

    @property
    def target(self):
        return self.path + ("?" + urllib.parse.urlencode(self.query, quote_via=urllib.parse.quote) if self.query else "")


def asked(method, path, body=None, cookie=None, query=None, **headers):
    headers = {name.replace("_", "-"): value for name, value in headers.items()}
    if body is not None and not isinstance(body, bytes):
        body = json.dumps(body, ensure_ascii=random.random() < 0.5).encode()
        headers.setdefault("content-type", "application/json")
    return Ask(method, path, query or {}, headers, body or b"", cookie)


class Payments:
    """The service that takes payments. A card whose name begins with `refused` is refused; `lost` is charged and its answer breaks off in the
    middle (with not a byte of it, a client may send a request that has an `idempotency-key` again by itself, as Go's and SG's do), `late` is
    charged and answered after 4 seconds, `broken` is answered 500 and not charged, the first two when the card is charged and `broken` when its key is new. A key that was charged is
    answered with its charge. `expected` says the same to the model, from what the model asked. Every answer comes `wait` seconds later."""
    def __init__(self):
        self.wait = 0
        self.lock, self.charges, self.theirs, self.seen, self.broken = threading.Lock(), {}, {}, set(), set()
        outer = self

        class Handler(http.server.BaseHTTPRequestHandler):
            protocol_version = "HTTP/1.1"
            # An answer leaves in one piece. In two, the second would wait 40 ms for the other side to say that it has the first.
            wbufsize, disable_nagle_algorithm = -1, True

            def do_POST(self):
                said = json.loads(self.rfile.read(int(self.headers["content-length"])))
                key = self.headers["idempotency-key"]
                assert self.path == "/charges" and set(said) == {"order", "amount", "card"}, "not what README.md says is sent"
                with outer.lock:
                    first = key not in outer.seen
                    outer.seen.add(key)
                    # Whether this request is the one the card is charged for: one that was `broken` before it was not.
                    status, made = 200, False
                    if key not in outer.charges:
                        if said["card"].startswith("refused"):
                            status = 402
                        elif said["card"].startswith("broken") and first:
                            status = 500
                        else:
                            outer.charges[key], made = (said["order"], said["amount"], outer.name(key)), True
                time.sleep(4 if made and said["card"].startswith("late") else outer.wait)
                if made and said["card"].startswith("lost"):
                    self.wfile.write(b"HTTP/1.1 200 OK\r\ncontent-type: appli")
                    self.close_connection = True
                    return
                body = json.dumps({"id": outer.name(key)} if status == 200 else {"error": "no"}).encode()
                self.send_response(status)
                self.send_header("content-type", "application/json")
                self.send_header("content-length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)

            def log_message(self, *_):
                pass

            def handle(self):
                try:
                    super().handle()
                except ConnectionError:
                    pass

        class Server(http.server.ThreadingHTTPServer):
            daemon_threads, request_queue_size = True, 256

        self.server = Server(("127.0.0.1", 0), Handler)
        self.port = self.server.server_address[1]
        threading.Thread(target=self.server.serve_forever, daemon=True).start()

    @staticmethod
    def name(key):
        return "ch_" + hashlib.sha256(key.encode()).hexdigest()[:20]

    def expected(self, key, order, amount, card):
        if key not in self.theirs:
            if card.startswith("refused"):
                return 402, None
            if card.startswith("broken") and key not in self.broken:
                self.broken.add(key)
                return 500, None
            self.theirs[key] = (order, amount, self.name(key))
            if card.startswith(("lost", "late")):
                return None, None
        return 200, self.name(key)


class Client:
    """One connection to the server, opened again when it was closed."""
    def __init__(self, shop):
        self.shop, self.connection = shop, None

    def send(self, ask, tally=True):
        headers = dict(ask.headers)
        if ask.cookie is not None:
            headers["cookie"] = f"shop={ask.cookie}"
        long = len(ask.body) > 1024 * 1024
        if long and self.connection is None:
            # The tickets of TLS come with the first answer; from then on what there is to read is an answer.
            self.send(asked("GET", "/health"))
        for again in (False, True):
            if self.connection is None:
                self.connection = http.client.HTTPSConnection("127.0.0.1", self.shop.port, context=self.shop.tls, timeout=30)
            used = self.connection.sock is not None
            try:
                if long and used:
                    self.pieces(ask, headers)
                else:
                    self.connection.request(ask.method, ask.target, ask.body or None, headers)
                answer = self.connection.getresponse()
                answer.bytes = answer.read()
                break
            except (ConnectionError, http.client.RemoteDisconnected, ssl.SSLError):
                self.connection.close()
                self.connection = None
                # A server may close a connection after an answer whose request it did not read whole.
                if again or not used:
                    raise
        if answer.will_close:
            self.connection.close()
            self.connection = None
        if tally:
            self.shop.count(ask, answer.status)
        return answer

    def pieces(self, ask, headers):
        """Sends a long body in pieces, and no more of it once the server has answered, as curl and browsers do. A server that refuses a body
        reads on for a while and then closes, and a client that sends all of it first may lose the answer."""
        connection = self.connection
        connection.putrequest(ask.method, ask.target)
        for name, value in {**headers, "content-length": len(ask.body)}.items():
            connection.putheader(name, value)
        connection.endheaders()
        for at in range(0, len(ask.body), 65536):
            if select.select([connection.sock], [], [], 0)[0]:
                return
            try:
                connection.send(ask.body[at:at + 65536])
            except (ConnectionError, ssl.SSLError):
                # The server closed between the look and the send: what it answered before that is still here to read.
                return


class Shop:
    """One server, its database, its folder and its log."""
    def __init__(self, name, program, database, payments, seed, sizes):
        self.name, self.program, self.database, self.payments = name, program, database, payments
        self.folder = OUT / "run" / name
        shutil.rmtree(self.folder, ignore_errors=True)
        (self.folder / "images").mkdir(parents=True)
        self.secret, self.port, self.log = secrets.token_hex(32), postgres.free_port(), self.folder / "log"
        self.db = f"shop_{name}"
        database.ask("postgres", f"drop database if exists {self.db};\ncreate database {self.db};\n")
        data = Data(seed, *sizes)
        database.ask(self.db, (HERE / "schema.sql").read_text() + "".join(data.sql()))
        database.ask(self.db, "create extension pg_stat_statements")
        self.model = Model(data, self.secret, payments)
        self.tls = ssl.create_default_context(cafile=OUT / "certificate.pem")
        self.tally, self.lock = collections.Counter(), threading.Lock()

    def count(self, ask, status):
        route, _ = Model.route_of(ask)
        with self.lock:
            self.tally[(ask.method, route or "-", status)] += 1

    def environment(self):
        return {**os.environ, "SHOP_PORT": str(self.port), "SHOP_DATABASE": self.database.address(self.db), "SHOP_CONNECTIONS": str(CONNECTIONS),
               "SHOP_FOLDER": str(self.folder / "images"), "SHOP_PAYMENTS": f"http://127.0.0.1:{self.payments.port}",
               "SHOP_CERTIFICATE": str(OUT / "certificate.pem"), "SHOP_KEY": str(OUT / "key.pem"), "SHOP_SECRET": self.secret,
               "SHOP_LOG": str(self.log), "SHOP_DRAIN": str(DRAIN), "SHOP_TRIAL": "1"}

    def start(self):
        self.process = subprocess.Popen([self.program], env=self.environment(), stdout=open(self.folder / "stdout", "w"), stderr=open(self.folder / "stderr", "w"))

    def until(self, path, status, seconds=15):
        """Asks `path` until it is answered so."""
        client, end, last = Client(self), time.monotonic() + seconds, None
        while time.monotonic() < end:
            assert self.process.poll() is None, f"the server ended with {self.process.returncode}: {(self.folder / 'stderr').read_text()[-2000:]}"
            try:
                last = client.send(asked("GET", path)).status
                if last == status:
                    return
            except OSError as e:
                last, client.connection = e, None
            time.sleep(0.02)
        raise AssertionError(f"{path} is not {status} after {seconds} s: {last}")


class Held:
    """Sends one request after another and holds each answer to the model."""
    def __init__(self, shop):
        self.shop, self.model, self.client, self.seen = shop, shop.model, Client(shop), collections.Counter()

    def ask(self, ask, status=None):
        """The answer; `status` says what it must be here, so that a step written by hand is held to the page and not to the model alone."""
        expected, route = self.model.answer(ask)
        assert status in (None, expected.status), f"the model answers {expected.status}, this step was written for {status}: {ask.method} {ask.target}"
        got = self.client.send(ask)
        try:
            self.hold(expected, got)
        except AssertionError as e:
            body = ask.body if len(ask.body) < 300 else ask.body[:300] + b"..."
            raise AssertionError(f"{ask.method} {ask.target} {ask.headers} {body!r}\n  as {ask.cookie}\n  answered {got.status} {got.bytes[:1500]!r}\n  {e}") from None
        self.seen[(route, expected.status)] += 1
        return got

    def hold(self, expected, got):
        assert got.status == expected.status, f"must be {expected.status} {written(expected.body)[:1000] if isinstance(expected.body, dict) else ''}"
        cookies = got.headers.get_all("set-cookie") or []
        if not expected.held:
            return
        if expected.body is None:
            assert got.bytes == b"", "must have no body"
        else:
            assert got.headers["content-type"] == expected.kind, f"its type is {got.headers['content-type']}, must be {expected.kind}"
            assert got.headers["x-content-type-options"] == "nosniff", "without nosniff"
            if isinstance(expected.body, dict):
                try:
                    learn(expected.body, json.loads(got.bytes), self.model)
                except ValueError:
                    raise AssertionError("is not JSON") from None
                must = written(expected.body).encode()
            else:
                must = expected.body if isinstance(expected.body, bytes) else expected.body.encode()
            assert got.bytes == must, f"must be {difference(got.bytes, must)}"
        for name, value in ({} if expected.kind != "application/json" and not expected.headers else {"cache-control": "no-store", **expected.headers}).items():
            assert expected.body is None and name == "cache-control" and "cache-control" not in expected.headers or got.headers[name] == value, \
                f"{name} is {got.headers[name]}, must be {value}"
        if expected.then:
            expected.then()
        assert len(cookies) == (expected.cookie is not None), f"cookies: {cookies}"
        if cookies:
            parts = [part.strip() for part in cookies[0].split(";")]
            name, value = parts[0].split("=", 1)
            more = [part.lower() for part in parts[1:]]
            # A cookie is taken away by an age of 0 or by a moment that is past, as the library of the language writes it.
            ages = [part for part in more if part.startswith(("max-age=", "expires="))]
            held = {"httponly", "secure", "samesite=lax", "path=/"} == set(more) - set(ages)
            if expected.cookie is False:
                held = held and value == "" and any(age == "max-age=0" or age.startswith("expires=") and parsedate_to_datetime(age[8:]).timestamp() < time.time() for age in ages)
            else:
                held = held and f"max-age={14 * 86400}" in ages
            assert name == "shop" and held, f"the cookie: {cookies[0]}"
            got.cookie = value
            if expected.cookie:
                expected.cookie(value)


def difference(got, must):
    at = next((i for i, (a, b) in enumerate(zip(got, must)) if a != b), min(len(got), len(must)))
    return f"{must[max(0, at - 60):at + 200]!r} from byte {max(0, at - 60)}, and is {got[max(0, at - 60):at + 200]!r}"


def by_hand(held):
    """What each route does at its edges, in an order that makes sense to read."""
    m, ask = held.model, held.ask

    def post(path, body, cookie=None, status=None, method="POST", **headers):
        return ask(asked(method, path, body, cookie, **headers), status)

    # An account, its session and its password.
    ada = {"email": "Ada@Example.com", "name": "Ada \"the\" <first> & only Ünal", "password": "a long enough one"}
    cookie = post("/customers", ada, status=201).cookie
    post("/customers", {**ada, "email": "aDA@example.com"}, status=409)
    for field, wrong in (("email", "a@b@c"), ("email", "@b"), ("email", "a b@c"), ("name", ""), ("name", "two\nlines"), ("name", "x" * 101), ("password", "short"),
                         ("password", "x" * 201), ("name", "a\u2028b")):
        post("/customers", {**ada, field: wrong}, status=422)
    post("/customers", {"email": 7, "name": "x", "password": "x" * 10}, status=400)
    post("/customers", {"email": "b@example.com"}, status=400)
    for wrong in (b"", b"{", b"[]", b"null", b"7", b"{\"email\":\"b@example.com\",}", b"\xff\xfe"):
        post("/customers", wrong, status=400, content_type="application/json")
    post("/customers", json.dumps(ada).encode(), status=415, content_type="text/plain")
    post("/customers", json.dumps({**ada, "more": "x" * 70_000}).encode(), status=413, content_type="application/json")
    ask(asked("GET", "/session", cookie=cookie), 200)
    ask(asked("GET", "/session"), 401)
    session, customer, role, until, tag = cookie.split(".")
    for wrong in (f"{session}.{customer}.admin.{until}.{tag}", f"{session}.1.{role}.{until}.{tag}", f"{session}.{customer}.{role}.{int(until) + 1}.{tag}", "x", "....", cookie[:-1],
                  cookie + "=", m.cookie(int(customer), "customer", session, time.time() - 5)):
        ask(asked("GET", "/session", cookie=wrong), 401)
        ask(asked("GET", "/admin/orders", cookie=wrong), 401)
    renewed = ask(asked("POST", "/session/renew", cookie=m.cookie(int(customer), "customer", session, time.time() - 5)), 200).cookie
    ask(asked("POST", "/session/renew", cookie=m.cookie(4, "customer")), 401)
    ask(asked("POST", "/session/renew"), 401)
    second = post("/session", {"email": "ada@EXAMPLE.com", "password": ada["password"]}, status=200).cookie
    ask(asked("GET", "/account/sessions", cookie=second), 200)
    post("/account/password", {"password": "not this one", "next": "another long one"}, renewed, 403, "PUT")
    post("/account/password", {"password": ada["password"], "next": "short"}, renewed, 422, "PUT")
    post("/account/password", {"password": ada["password"], "next": "another long one"}, renewed, 204, "PUT")
    ask(asked("POST", "/session/renew", cookie=second), 401)
    ask(asked("GET", "/account/sessions", cookie=renewed), 200)
    for email in ("ada@example.com", "nobody@example.com"):
        for _ in range(10):
            post("/session", {"email": email, "password": "not this one"}, status=401)
        post("/session", {"email": email, "password": "another long one"}, status=429)
    post("/account", {"name": "Ada Lovelace"}, renewed, 200, "PUT")
    post("/account", {"name": ""}, renewed, 422, "PUT")
    ask(asked("GET", "/account", cookie=renewed), 200)

    # Its addresses, to the last there may be.
    place = {"name": "Ada", "line": "1 \"Old\" Street", "postcode": "N1", "city": "Ürgüp", "country": "TR"}
    for i in range(20):
        post("/addresses", {**place, "line": f"{i} Street"}, renewed, 201)
    post("/addresses", place, renewed, 409)
    mine = next(a["id"] for a in m.addresses.values() if a["customer"] == int(customer))
    post(f"/addresses/{mine}", place, renewed, 200, "PUT")
    post(f"/addresses/{mine}", {**place, "country": "tr"}, renewed, 422, "PUT")
    post("/addresses/4", place, renewed, 404, "PUT")
    ask(asked("DELETE", "/addresses/4", cookie=renewed), 404)
    ask(asked("DELETE", f"/addresses/{mine + 1}", cookie=renewed), 204)
    ask(asked("GET", "/addresses", cookie=renewed), 200)

    # An administrator: products, their pictures and their stock.
    admin = post("/session", {"email": "customer1@example.com", "password": PASSWORD}, status=200).cookie
    ask(asked("GET", "/admin/orders", cookie=renewed), 403)
    ask(asked("GET", "/admin/orders", cookie=m.cookie(1, "admin")), 401)
    ask(asked("GET", "/admin/orders"), 401)
    lamp = {"sku": "NEW-1", "name": "Lamp, 10\" <b>&amp;</b>", "description": "", "category": "lamps", "price": 1990, "stock": 3}
    post("/products", lamp, admin, 201)
    new = m.last["product"]
    post("/products", lamp, admin, 409)
    for field, wrong in (("sku", ""), ("price", 0), ("price", 100_000_001), ("stock", -1), ("category", "x" * 51), ("description", "x" * 4001)):
        post("/products", {**lamp, field: wrong}, admin, 422)
    post("/products", lamp, renewed, 403)
    change = {"name": "Lamp", "description": "bright garden", "category": "lamps", "price": 2090, "active": True}
    post(f"/products/{new}", change, admin, 200, "PUT")
    post(f"/products/{new}", {**change, "active": 1}, admin, 400, "PUT")
    ask(asked("GET", f"/products/{new}"), 200)
    post("/products/999999", change, admin, 404, "PUT")
    pictures = [(PNG + os.urandom(150_000), "image/png"), (b"\xff\xd8\xff" + os.urandom(20), "image/jpeg"), (b"RIFF\x10\0\0\0WEBP" + os.urandom(2_000_000), "image/webp")]
    for picture, kind in pictures:
        got = ask(asked("PUT", f"/products/{new}/image", picture, admin, content_type=kind), 200)
        name = json.loads(got.bytes)["sha256"]
        assert ask(asked("GET", f"/products/{new}/image"), 200).headers["content-length"] == str(len(picture))
        ask(asked("GET", f"/products/{new}/image", if_none_match=f'"{name}"'), 304)
        ask(asked("GET", f"/products/{new}/image", if_none_match='"another"'), 200)
    for wrong, status in ((b"", 415), (b"GIF89a" + bytes(100), 415), (PNG + bytes(2 * 1024 * 1024), 413)):
        ask(asked("PUT", f"/products/{new}/image", wrong, admin), status)
    ask(asked("PUT", "/products/999999/image", pictures[0][0], admin), 404)
    ask(asked("GET", "/products/1/image"), 404)
    # A picture that is too large may be refused by the library, and what came of it is let go of a moment after the answer.
    there, end = sorted(hashlib.sha256(picture).hexdigest() for picture, _ in pictures), time.monotonic() + 2
    while (left := sorted(p.name for p in (held.shop.folder / "images").iterdir())) != there and time.monotonic() < end:
        time.sleep(0.01)
    assert left == there, f"the folder holds {left}"
    ask(asked("GET", f"/products/{new}/stock"), 200)
    post(f"/stock/{new}", {"change": -4}, admin, 409)
    post(f"/stock/{new}", {"change": 0}, admin, 422)
    post(f"/stock/{new}", {"change": -1}, admin, 200)
    ask(asked("GET", "/stock", cookie=admin, query={"below": "3", "size": "100"}), 200)
    ask(asked("GET", "/stock", cookie=admin, query={"below": "-1"}), 422)
    for query, status in (({}, 200), ({"category": "tea", "sort": "price"}, 200), ({"sort": "-price", "size": "100", "page": "1"}, 200), ({"sort": "name", "min": "500", "max": "9000"}, 200),
                          ({"category": "nothing"}, 200), ({"category": "", "page": ""}, 200), ({"sort": "stock"}, 422), ({"size": "0"}, 422), ({"size": "101"}, 422), ({"page": "x"}, 422),
                          ({"min": "+5"}, 422), ({"page": "9999"}, 200)):
        ask(asked("GET", "/products", query=query), status)
    for query, status in (({"q": "garden"}, 200), ({"q": "Kitchen OAK"}, 200), ({"q": "nothing"}, 200), ({}, 422), ({"q": "x" * 101}, 422), ({"q": "the kettle 1"}, 200)):
        ask(asked("GET", "/products/search", query=query), status)

    # The cart, the order and its payment.
    cart = [asked("GET", "/cart", cookie=renewed), asked("DELETE", "/cart/items/1", cookie=renewed)]
    ask(cart[0], 200)
    ask(cart[1], 404)
    post("/orders", {"address": mine}, renewed, 409, idempotency_key="empty")
    post("/cart/items", {"product": new, "count": 1}, renewed, 200)
    post("/cart/items", {"product": new, "count": 98}, renewed, 200)
    post("/cart/items", {"product": new, "count": 9}, renewed, 200)
    post("/cart/items", {"product": 999_999, "count": 1}, renewed, 422)
    post("/cart/items", {"product": 20, "count": 1}, renewed, 422)
    post("/cart/items", {"product": new, "count": 100}, renewed, 422)
    ask(cart[0], 200)
    post("/orders", {"address": mine}, renewed, 409, idempotency_key="too-many")
    post(f"/cart/items/{new}", {"count": 2}, renewed, 200, "PUT")
    post("/cart/items/5", {"count": 2}, renewed, 404, "PUT")
    ask(asked("DELETE", f"/cart/items/{new}", cookie=renewed), 204)
    ask(asked("DELETE", f"/cart/items/{new}", cookie=renewed), 404)
    post("/cart/items", {"product": new, "count": 2}, renewed, 200)
    post("/orders", {"address": mine}, renewed, 400)
    post("/orders", {"address": mine}, renewed, 400, idempotency_key="no spaces")
    post("/orders", {"address": 4}, renewed, 422, idempotency_key="k1")
    post("/orders", {"address": mine}, renewed, 201, idempotency_key="k1")
    order = m.last["order"]
    post("/orders", {"address": mine}, renewed, 200, idempotency_key="k1")
    ask(cart[0], 200)
    for path in ("", "/invoice"):
        ask(asked("GET", f"/orders/{order}{path}", cookie=renewed), 200)
        ask(asked("GET", f"/orders/{order}{path}", cookie=m.cookie(5, "customer")), 404)
    pay = f"/orders/{order}/payment"
    post(f"/orders/{order}/shipment", None, admin, 409)
    post(pay, {"card": "refused-1"}, renewed, 402)
    post(pay, {"card": "lost-1"}, renewed, 502)
    post(f"/orders/{order}/cancel", None, renewed, 409)
    post(pay, {"card": "good-1"}, renewed, 200)
    post(pay, {"card": "good-1"}, renewed, 409)
    post(pay, {"card": "not a card"}, renewed, 422)
    post("/orders/4/payment", {"card": "good-1"}, renewed, 404)
    post(f"/orders/{order}/shipment", None, admin, 200)
    ask(asked("GET", f"/orders/{order}/events", cookie=renewed), 200)
    for card in ("broken-1", "late-1"):
        post(f"/stock/{new}", {"change": 5}, admin, 200)
        post("/cart/items", {"product": new, "count": 1}, renewed, 200)
        post("/cart/items", {"product": 1, "count": 1}, renewed, 200)
        post("/stock/1", {"change": 5}, admin, 200)
        post("/orders", {"address": mine}, renewed, 201, idempotency_key=card)
        post(f"/orders/{m.last['order']}/payment", {"card": card}, renewed, 502)
        post(f"/orders/{m.last['order']}/payment", {"card": card}, renewed, 200)
    post("/cart/items", {"product": new, "count": 1}, renewed, 200)
    post("/orders", {"address": mine}, renewed, 201, idempotency_key="back")
    post(f"/orders/{m.last['order']}/cancel", None, renewed, 200)
    post(f"/orders/{m.last['order']}/cancel", None, renewed, 409)
    ask(asked("GET", f"/products/{new}/stock"), 200)
    post("/cart/items", {"product": new, "count": 1}, renewed, 200)
    ask(asked("DELETE", f"/products/{new}", cookie=admin), 204)
    ask(asked("DELETE", f"/products/{new}", cookie=admin), 404)
    ask(asked("GET", f"/products/{new}"), 404)
    post("/orders", {"address": mine}, renewed, 409, idempotency_key="gone")
    ask(asked("DELETE", "/cart", cookie=renewed), 204)
    ask(asked("GET", "/orders", cookie=renewed, query={"size": "3"}), 200)

    # The reports and the administration.
    for days in ({"from": "2026-01-01", "to": "2027-12-31"}, {"from": "2026-03-01", "to": "2026-03-08"}, {"from": "2026-03-08", "to": "2026-03-01"}):
        for path in ("/reports/sales.csv", "/reports/days", "/reports/best"):
            ask(asked("GET", path, cookie=admin, query=days), 200)
    for days in ({}, {"from": "2026-02-30", "to": "2026-03-01"}, {"from": "2026-03-01"}, {"from": "2026-3-1", "to": "2026-03-02"}):
        ask(asked("GET", "/reports/days", cookie=admin, query=days), 422)
    ask(asked("GET", "/reports/stock.csv", cookie=admin), 200)
    for query, status in (({}, 200), ({"email": "customer1", "size": "100"}, 200), ({"email": "%"}, 200), ({"email": "customer_"}, 200), ({"email": "ADA@"}, 200)):
        ask(asked("GET", "/admin/customers", cookie=admin, query=query), status)
    for query, status in (({}, 200), ({"status": "paid", "page": "1"}, 200), ({"status": "lost"}, 422)):
        ask(asked("GET", "/admin/orders", cookie=admin, query=query), status)
    post("/admin/customers/1/role", {"role": "customer"}, admin, 409, "PUT")
    post("/admin/customers/999999/role", {"role": "customer"}, admin, 404, "PUT")
    post(f"/admin/customers/{customer}/role", {"role": "owner"}, admin, 422, "PUT")
    post("/session", {"email": "customer2@example.com", "password": PASSWORD}, status=200)
    other = next(id for id, s in m.sessions.items() if s["customer"] == 2)
    post("/admin/customers/2/role", {"role": "customer"}, admin, 200, "PUT")
    ask(asked("GET", "/admin/orders", cookie=m.cookie(2, "admin", other)), 401)
    ask(asked("DELETE", f"/admin/customers/{customer}/sessions", cookie=admin), 204)
    ask(asked("DELETE", "/admin/customers/999999/sessions", cookie=admin), 404)
    ask(asked("POST", "/session/renew", cookie=renewed), 401)

    # The end of an account, and of a session.
    ask(asked("GET", "/account/export", cookie=renewed), 200)
    post("/account/close", {"password": "not this one"}, renewed, 403)
    post("/account/close", {"password": "another long one"}, renewed, 204)
    for path in ("/session", "/account", "/account/export"):
        ask(asked("GET", path, cookie=renewed), 401)
    ask(asked("GET", "/addresses", cookie=renewed), 200)
    post("/customers", {**ada, "name": "Ada again"}, status=201)
    third = post("/session", {"email": "customer3@example.com", "password": PASSWORD}, status=200).cookie
    ask(asked("DELETE", "/session", cookie=third), 204)
    ask(asked("GET", "/admin/orders", cookie=third), 401)

    # What no route takes.
    for method, path, status in (("GET", "/", 404), ("GET", "/nothing", 404), ("GET", "/products/0", 404), ("GET", "/products/x", 404), ("GET", "/products/1234567890123456789", 404),
                                 ("GET", "/products/1/", 404), ("GET", "/products/01", 404), ("PATCH", "/products/1", 405), ("DELETE", "/orders", 405), ("POST", "/health", 405)):
        ask(asked(method, path), status)
    ask(asked("GET", "/health"), 200)
    ask(asked("GET", "/ready"), 200)
    ask(asked("GET", "/metrics"), 200)
    return admin


class Drawn:
    """Requests drawn from a seed: most of them right, some with a field spoiled, a number that is not there or a cookie of somebody else."""
    def __init__(self, seed, model, admin):
        self.draw, self.model, self.admin, self.made = random.Random(seed), model, admin, 0
        self.customers = list(range(4, 12))
        weights = {"GET /products": 8, "GET /products/{id}": 8, "GET /products/search": 5, "POST /cart/items": 14, "GET /cart": 5, "POST /orders": 14, "GET /orders/{id}": 5,
                   "POST /orders/{id}/payment": 6, "POST /customers": 0.1, "POST /session": 0.1, "PUT /account/password": 0.1, "POST /account/close": 0.05, "POST /session/renew": 0.3,
                   "DELETE /admin/customers/{id}/sessions": 0.3, "PUT /admin/customers/{id}/role": 0, "DELETE /session": 0, "GET /metrics": 0.2, "POST /stock/{id}": 5, "DELETE /products/{id}": 0.3}
        self.routes, self.weights = zip(*((route, weights.get(route, 1.5)) for route in ROUTES))

    def word(self, least=1, most=20):
        return "".join(self.draw.choices("abc xyz éüß漢🍵\"'<>&\\/,;%_", k=self.draw.randint(least, most)))

    def body(self, route, whose):
        d = self.draw
        numbers = list(self.model.products)
        address = {"name": self.word(), "line": self.word(), "postcode": self.word(), "city": self.word(), "country": d.choice(["GB", "TR", "DE"])}
        product = {"name": self.word(1, 40), "description": self.word(0, 200), "category": d.choice(["tea", "books", self.word()]), "price": d.randint(1, 50_000)}
        places = [a["id"] for a in self.model.addresses.values() if a["customer"] == whose]
        return {
            "POST /customers": lambda: {"email": f"new{self.made}@example.com", "name": self.word(), "password": PASSWORD},
            "POST /session": lambda: {"email": f"customer{d.randint(4, 40)}@example.com", "password": d.choice([PASSWORD, "not this one"])},
            "PUT /account": lambda: {"name": self.word()}, "PUT /account/password": lambda: {"password": PASSWORD, "next": PASSWORD},
            "POST /account/close": lambda: {"password": "not this one"},
            "POST /addresses": lambda: address, "PUT /addresses/{id}": lambda: address,
            "POST /products": lambda: {"sku": f"N-{self.made}", **product, "stock": d.randint(0, 50)}, "PUT /products/{id}": lambda: {**product, "active": d.random() < 0.9},
            "POST /stock/{id}": lambda: {"change": d.choice([-5, 1, 20, 50])}, "POST /cart/items": lambda: {"product": d.choice(numbers), "count": d.choice([1, 1, 2, 5])},
            "PUT /cart/items/{product}": lambda: {"count": d.randint(1, 5)}, "POST /orders": lambda: {"address": d.choice(places) if places else 1},
            "POST /orders/{id}/payment": lambda: {"card": d.choice(["good-1", "good-2", "good-3", "refused-1", "lost-1", "broken-1"])},
        }.get(route, lambda: None)()

    def number(self, route, whose):
        d, m = self.draw, self.model
        if d.random() < 0.05:
            return d.choice([999_999, 123_456_789_012])
        kind = route.split(" ")[1].split("/")[1]
        found = {"addresses": [a["id"] for a in m.addresses.values() if a["customer"] == whose],
                 "cart": list(m.carts.get(whose, {})), "orders": [o["id"] for o in m.orders.values() if whose == 1 or o["customer"] == whose][-6:]}.get(kind)
        if kind == "admin":
            return d.randint(4, 40)
        if kind in ("products", "stock"):
            found = list(m.products)
        return d.choice(found) if found else 1

    def spoiled(self, body):
        d = self.draw
        name = d.choice(list(body))
        return d.choice([{k: v for k, v in body.items() if k != name}, {**body, name: None}, {**body, name: "" if isinstance(body[name], str) else -10_000_000},
                         {**body, name: [body[name]]}, {**body, name: "x" * 5000 if isinstance(body[name], str) else "7"}, {**body, "more": {"deep": [1, 2.5, None]}}])

    def next(self):
        d, m = self.draw, self.model
        self.made += 1
        route = d.choices(self.routes, self.weights)[0]
        access = ROUTES[route][0]
        whose = 1 if access == "A" else d.choice(self.customers)
        cookie = self.admin if access == "A" else m.cookie(whose, "customer") if access == "C" else None
        if access and d.random() < 0.03:
            cookie = d.choice([None, "x.1.admin.9999999999.x", m.cookie(whose, "customer"), m.cookie(whose, "customer", until=1)])
        method, path = route.split(" ")
        if "{" in path:
            path = path[:path.index("{")] + str(self.number(route, whose)) + path[path.index("}") + 1:]
        query, headers, body = {}, {}, self.body(route, whose)
        if route == "GET /products":
            query = {"category": d.choice(["", "tea", "books", "toys"]), "sort": d.choice(["", "id", "price", "-price", "name"]), "page": str(d.randint(0, 4)), "size": str(d.choice([5, 20, 100]))}
        elif route == "GET /products/search":
            # None of them can be made of the letters of `word`: what PostgreSQL takes for a word among signs is its own.
            query = {"q": " ".join(d.choices(["garden", "oak", "kettle", "from", "hand", "years", "none"], k=d.randint(1, 3)))}
        elif route.startswith("GET /reports"):
            query = {"from": f"2026-{d.randint(1, 12):02}-01", "to": f"2026-12-{d.randint(1, 31):02}"}
        elif method == "GET" and d.random() < 0.5 and route not in ("GET /orders/{id}/events",):
            query = {"page": str(d.randint(0, 3)), "size": str(d.randint(1, 100))}
        if route == "PUT /products/{id}/image":
            body = PNG + d.randbytes(d.randint(0, 200_000))
        elif body is not None and d.random() < 0.08:
            body = self.spoiled(body)
        if route == "POST /orders":
            headers["idempotency-key"] = f"k-{self.made if d.random() < 0.9 else self.made - 40}"
        if route == "GET /orders/{id}/events" and m.orders.get(int(path.split("/")[2]), {}).get("status") not in (None, "cancelled", "shipped"):
            return self.next()
        return asked(method, path, body, cookie, query, **headers)


def at_once(shop, asks):
    """The answers to many requests sent at once, each on a connection of its own."""
    gate = threading.Barrier(len(asks))

    def one(ask):
        client = Client(shop)
        client.send(asked("GET", "/health"))
        gate.wait()
        return client.send(ask)
    with concurrent.futures.ThreadPoolExecutor(len(asks)) as pool:
        return list(pool.map(one, asks))


def many(shop, held, admin):
    """What must hold when nobody knows who comes first: a sale, a key sent twice, a payment asked for twice, and orders of the same products."""
    m = shop.model
    crowd = range(101, 181)
    before = {number: p["stock"] for number, p in m.products.items()}
    last = m.last["order"]

    def more(product, to):
        held.ask(asked("POST", f"/stock/{product}", {"change": to - before[product]}, admin), 200)
        before[product] = to

    def fill(whose, products):
        for product in products:
            held.ask(asked("POST", "/cart/items", {"product": product, "count": 1}, m.cookie(whose, "customer")), 200)

    def order(whose, key="sale"):
        return asked("POST", "/orders", {"address": whose}, m.cookie(whose, "customer"), idempotency_key=key)

    active = [number for number, p in m.products.items() if p["active"]]
    wanted, *others = active[:6]
    before.update({n: m.products[n]["stock"] for n in active})
    more(wanted, 21 if before[wanted] == 20 else 20)
    there = before[wanted]
    for whose in crowd:
        fill(whose, [wanted])
    got = collections.Counter((a.status, a.bytes if a.status != 201 else b"") for a in at_once(shop, [order(whose) for whose in crowd]))
    assert got == {(201, b""): there, (409, b'{"error":"sold out","product":%d}' % wanted): len(crowd) - there}, f"a sale of {there} to {len(crowd)}: {got}"

    for product in others:
        more(product, 5000)
    draw = random.Random(1)
    for whose in range(181, 201):
        held.ask(asked("DELETE", "/cart", cookie=m.cookie(whose, "customer")), 204)
        fill(whose, draw.sample(others, len(others)))
    got = collections.Counter(a.status for a in at_once(shop, [order(whose, "ring") for whose in range(181, 201)]))
    assert got == {201: 20}, f"orders of the same products: {got}"

    fill(100, others[:1])
    answers = at_once(shop, [order(100, "twice")] * 12)
    assert sorted(a.status for a in answers) == [200] * 11 + [201] and len({a.bytes for a in answers}) == 1, f"one key twelve times: {[(a.status, a.bytes) for a in answers]}"
    number = json.loads(answers[0].bytes)["id"]
    answers = at_once(shop, [asked("POST", f"/orders/{number}/payment", {"card": f"good-{i}"}, m.cookie(100, "customer")) for i in range(12)])
    assert sorted(a.status for a in answers) == [200] + [409] * 11, f"one payment twelve times: {[(a.status, a.bytes) for a in answers]}"

    # What the database says came of it.
    sold = dict(map(int, line.split("|")) for line in shop.database.ask(shop.db, f"""select product_id || '|' || sum(count) from order_items where order_id > {last} group by product_id""").split())
    stock = dict(map(int, line.split("|")) for line in shop.database.ask(shop.db, "select product_id || '|' || count from stock").split())
    wrong = {n: (before[n], sold.get(n, 0), stock[n]) for n in stock if before.get(n, m.products[n]["stock"]) - sold.get(n, 0) != stock[n]}
    assert not wrong, f"the stock before, what was sold and the stock now: {wrong}"
    books(shop, {o["id"] for o in m.orders.values() if o["status"] == "paying"})
    return number


def books(shop, waits):
    """Holds the orders in the database to their lines and to what the other service took. One of WAITS, the orders that wait for an answer, may have been
    charged; every other charge is of an order that is paid."""
    says = shop.database.ask(shop.db, "select count(*) from orders o where total <> (select sum(count * price) from order_items where order_id = o.id)")
    assert says == "0", f"{says} orders whose total is not that of their lines"
    paid = {tuple(line.split("|")) for line in shop.database.ask(shop.db, "select id || '|' || total || '|' || payment from orders where payment like 'ch_%'").split()}
    charged = [(str(order), str(total), name) for order, total, name in shop.payments.charges.values() if order not in waits]
    assert sorted(charged) == sorted(paid), f"charged and not paid, paid and not charged: {set(charged) ^ paid}"


def streams(shop, admin, number):
    """The stream of an order that is paid already and is shipped while its customer looks on."""
    m, statuses, began = shop.model, [], threading.Event()

    def look():
        connection = http.client.HTTPSConnection("127.0.0.1", shop.port, context=shop.tls, timeout=20)
        ask = asked("GET", f"/orders/{number}/events", cookie=m.cookie(100, "customer"))
        connection.request("GET", ask.target, headers={"cookie": f"shop={ask.cookie}"})
        answer = connection.getresponse()
        assert answer.status == 200 and answer.headers["content-type"] == "text/event-stream", f"{answer.status} {answer.headers}"
        while line := answer.readline():
            if line.startswith(b"data:"):
                statuses.append(json.loads(line[5:])["status"])
                began.set()
        shop.count(ask, 200)
    with concurrent.futures.ThreadPoolExecutor(1) as pool:
        looking = pool.submit(look)
        assert began.wait(5), f"no event in 5 s: {looking.exception(1) if looking.done() else ''}"
        assert Client(shop).send(asked("POST", f"/orders/{number}/shipment", cookie=admin)).status == 200
        looking.result(5)
    assert statuses == ["paid", "shipped"], f"the events were {statuses}"


def gone(shop):
    """A customer who leaves while the order waits for a product another session has locked: PostgreSQL ends the command, and nothing is kept."""
    m, ask = shop.model, shop.database.ask
    product = next(number for number, p in m.products.items() if p["active"])
    cookie = m.cookie(100, "customer")
    assert Client(shop).send(asked("POST", "/cart/items", {"product": product, "count": 1}, cookie)).status == 200, "no item for the cart"
    waits = "select count(*) from pg_stat_activity where datname = current_database() and wait_event_type = 'Lock'"

    def until(count, what):
        end = time.monotonic() + 4
        while ask(shop.db, waits) != str(count):
            assert time.monotonic() < end, what
            time.sleep(0.01)

    holds = subprocess.Popen([shop.database.bin / "psql", "-q", "-A", "-t", shop.database.address(shop.db)], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
    try:
        holds.stdin.write(f"begin;\nselect product_id from stock where product_id = {product} for update;\n")
        holds.stdin.flush()
        assert holds.stdout.readline().strip() == str(product), "the product is not locked"
        client, ask_ = Client(shop), asked("POST", "/orders", {"address": 100}, cookie, idempotency_key="gone")
        client.send(asked("GET", "/health"))
        client.connection.request(ask_.method, ask_.target, ask_.body, {**ask_.headers, "cookie": f"shop={cookie}"})
        until(1, "the order does not wait for the product")
        client.connection.close()
        until(0, "4 s after its client went, the database still works on the order")
    finally:
        holds.communicate("rollback;\n", timeout=5)
    assert ask(shop.db, "select count(*) from orders where key = 'gone'") == "0", "an order whose client went is kept"
    shop.count(ask_, 499)


def refused(shop):
    """An upload that is refused before it is read: its client is still sending, and must hear the answer and not the end of its connection."""
    ask = asked("PUT", "/products/1/image", PNG + bytes(200_000))
    for i in range(40):
        connection = http.client.HTTPSConnection("127.0.0.1", shop.port, context=shop.tls, timeout=10)
        try:
            connection.request(ask.method, ask.target, ask.body)
            status = connection.getresponse().status
        except (ConnectionError, http.client.HTTPException) as e:
            raise AssertionError(f"upload {i + 1} of 40 without a cookie heard {e!r} and not 401") from None
        finally:
            connection.close()
        assert status == 401, f"an upload without a cookie is answered {status}"
        shop.count(ask, 401)


def broken(held, admin):
    """A file that cannot be made, named or opened: the answer is 500 `broken` each time and one no cache keeps, nothing of the file stays in
    the folder, and what is asked next is served as if nothing had been. How often it happened is given, for the log to be held to."""
    shop, images, aside = held.shop, held.shop.folder / "images", held.shop.folder / "aside"
    product = next(number for number, one in held.model.products.items() if one["active"])
    picture = PNG + os.urandom(70_000)
    name = hashlib.sha256(picture).hexdigest()
    put, get = asked("PUT", f"/products/{product}/image", picture, admin), asked("GET", f"/products/{product}/image")
    failed = 0

    def fails(ask, when):
        nonlocal failed
        failed += 1
        got = held.client.send(ask)
        said = (got.status, got.bytes, got.headers["content-type"], got.headers["cache-control"], got.headers["etag"])
        assert said == (500, b'{"error":"broken"}', "application/json", "no-store", None), f"{ask.method} {ask.path} {when} is answered {said}"

    def holds(must):
        end = time.monotonic() + 2
        while (left := sorted(file.name for file in images.iterdir())) != must and time.monotonic() < end:
            time.sleep(0.01)
        assert left == must, f"the folder holds {left}, and must hold {must}"

    # What an upload that was refused before this left behind is let go of a moment after its answer.
    there = sorted(file.name for file in images.iterdir() if file.suffix != ".part")
    holds(there)
    # The name the picture would take is a folder's: it is received whole and cannot be named.
    (images / name).mkdir()
    fails(put, "while a folder holds the name it would take")
    (images / name).rmdir()
    holds(there)
    # The folder is a file: nothing is made in it.
    images.rename(aside)
    images.write_bytes(b"")
    fails(put, "while its folder is a file")
    images.unlink()
    aside.rename(images)
    holds(there)
    # Neither changed what the product has.
    held.ask(get)
    held.ask(put, 200)
    held.ask(get, 200)
    # The file of a picture is gone and its row is there. Whether it is still that picture is answered from the row alone.
    (images / name).rename(aside)
    fails(get, "while its file is gone")
    held.ask(asked("GET", get.path, if_none_match=f'"{name}"'), 304)
    aside.rename(images / name)
    held.ask(get, 200)
    holds(sorted([*there, name]))
    return failed


def lines(shop, *files):
    """How often the log has each method, route and status."""
    found = collections.Counter()
    for file in files:
        for line in file.read_text().splitlines():
            said = json.loads(line)
            said = {**said, **said.get("fields", {})}
            if "route" in said:
                assert said["ms"] >= 0 and isinstance(said["customer"], int), f"a line of the log: {line}"
                found[(said["method"], said["route"], said["status"])] += 1
            assert "@example.com" not in line and shop.secret not in line, f"what does not belong into the log: {line}"
    return found


def failures(*files):
    """How often the log says, as an error, that a file failed."""
    said = [json.loads(line) for file in files for line in file.read_text().splitlines()]
    return sum(1 for line in said if line.get("level", "").lower() == "error" and (line.get("msg") or line.get("message") or "").startswith("what a request needs is broken"))


def counters(shop):
    text = Client(shop).send(asked("GET", "/metrics")).bytes.decode()
    found = {}
    for line in text.splitlines():
        if line.startswith("shop_requests_total{"):
            labels, value = line[len("shop_requests_total{"):].rsplit("} ", 1)
            route, status = labels.split('",')
            found[(route.removeprefix('route="'), int(status.removeprefix('status="').rstrip('"')))] = int(value)
    assert 'shop_request_seconds_bucket{le="+Inf"} ' + str(sum(found.values())) in text, f"the histogram counts something else: {text[-900:]}"
    return found


def commands(shop):
    """How often PostgreSQL ran each command of the shop, by its own count. A command is told by its text, whatever its values, how they are numbered,
    where its lines break and which of its letters are large; a transaction begins with one of two commands that are the same."""
    rows = json.loads(shop.database.ask(shop.db, f"""select json_agg(json_build_array(query, calls)) from pg_stat_statements
                                                     where dbid = (select oid from pg_database where datname = '{shop.db}')"""))
    found = collections.Counter()
    for query, calls in rows:
        text = " ".join(re.sub(r"\$\d+", "$", query).lower().split())
        found["begin" if text == "start transaction" else text] += calls
    found["commit"] -= found[RESET[0]]
    # How often `/ready` asked is a matter of time.
    for command in ("select $", *RESET):
        del found[command]
    return found


def wrong_settings(shop):
    """A setting that is missing or wrong ends the program with 2, and is named."""
    for name, value in (("SHOP_PORT", ""), ("SHOP_PORT", "70000"), ("SHOP_DATABASE", "nothing"), ("SHOP_CONNECTIONS", "many"), ("SHOP_FOLDER", ""), ("SHOP_PAYMENTS", "nothing"),
                        ("SHOP_KEY", str(shop.folder / "none")), ("SHOP_SECRET", "abc"), ("SHOP_LOG", str(shop.folder / "none" / "log"))):
        ended = subprocess.run([shop.program], env={**shop.environment(), name: value}, capture_output=True, text=True, timeout=10)
        assert ended.returncode == 2 and name in ended.stderr, f"{name}={value} ended it with {ended.returncode}: {ended.stderr[-500:]}"


def tried(shop, short, seed):
    """All of it, on one server. The database is down when the server starts."""
    wrong_settings(shop)
    shop.database.end()
    shop.start()
    shop.until("/health", 200)
    shop.until("/ready", 503)
    shop.database.start(shared_preload_libraries="pg_stat_statements")
    shop.database.ask(shop.db, "select pg_stat_statements_reset()")
    shop.until("/ready", 200)
    held = Held(shop)
    admin = by_hand(held)
    first = sum(held.seen.values())
    # Of those written by hand, and not of what a seed happens to draw.
    missing = [route for route in ROUTES if not any(seen == route and status < 300 for seen, status in held.seen)]
    assert not missing, f"never answered well: {missing}"
    drawn = Drawn(seed, shop.model, admin)
    for i in range(1000 if short else 6000):
        if i == 300:
            # What rotates a log: the file is moved, and the server told.
            shop.log.rename(shop.folder / "log.1")
            shop.process.send_signal(signal.SIGHUP)
            end = time.monotonic() + 5
            while not shop.log.exists():
                assert time.monotonic() < end, "no new log 5 s after SIGHUP"
                time.sleep(0.01)
        held.ask(drawn.next())
    shop.commands = commands(shop)
    streams(shop, admin, many(shop, held, admin))
    gone(shop)
    refused(shop)
    failed = broken(held, admin)
    client = Client(shop)
    assert client.send(asked("GET", "/health", x_trial="panic")).status == 500, "a panic is not 500"
    client.send(asked("GET", "/health"))
    if shutil.which("curl"):
        said = subprocess.run(["curl", "-s", "--http2", "--cacert", OUT / "certificate.pem", "-w", " %{http_version}", f"https://127.0.0.1:{shop.port}/health"], capture_output=True, text=True, timeout=20)
        assert said.stdout == '{"status":"ok"} 2', f"over HTTP/2: {said}"
        shop.count(asked("GET", "/health"), 200)
    must = collections.Counter()
    for (_, route, status), n in shop.tally.items():
        must[(route, status)] += n
    # A request is counted once it is answered, which its client may see a moment before; the look at `/metrics` is one more each time.
    end = time.monotonic() + 2
    while (got := counters(shop)) != must and time.monotonic() < end:
        must[("GET /metrics", 200)] += 1
        time.sleep(0.05)
    assert got == must, f"/metrics and what was asked: {set(got.items()) ^ set(must.items())}"
    # The end: `/ready` says so while the rest goes on, a stream of events with it.
    order = next(o for o in shop.model.orders.values() if o["status"] == "paid")
    looking, look = http.client.HTTPSConnection("127.0.0.1", shop.port, context=shop.tls, timeout=20), asked("GET", f"/orders/{order['id']}/events")
    looking.request("GET", look.target, headers={"cookie": f"shop={shop.model.cookie(order['customer'], 'customer')}"})
    stream = looking.getresponse()
    assert b"".join(stream.readline() for _ in range(3)) == b'event: status\ndata: {"status":"paid"}\n\n', "not the event of a paid order"
    told = time.monotonic()
    shop.process.send_signal(signal.SIGTERM)
    shop.until("/ready", 503, 2)
    assert Client(shop).send(asked("GET", "/products")).status == 200, "no answer while the server is only about to end"
    assert stream.read() == b"", "an event of an order that did not change"
    went = time.monotonic() - told
    assert DRAIN / 1000 * 0.9 < went < DRAIN / 1000 + 5, f"the stream of events ended {went:.2f} s after the server was told to stop"
    shop.count(look, 200)
    code = shop.process.wait(10)
    # One request was asked to panic. A program of SG in which a task panicked ends with 1 even when it stops in order; no other panic may be there.
    said = (shop.folder / "stderr").read_text()
    panics = said.count("panic: ")
    assert code == 0 or code == 1 and panics == said.count("panic: asked to, by a trial") == 1, f"ended with {code}: {said[-2000:]}"
    got = lines(shop, shop.folder / "log.1", shop.log)
    assert got == shop.tally, f"the log and what was asked: {(got - shop.tally) + (shop.tally - got)}"
    said = failures(shop.folder / "log.1", shop.log)
    assert said == failed, f"a file failed {failed} times, and the log says so {said} times"
    return first, sum(held.seen.values()) - first


def built(name):
    OUT.mkdir(parents=True, exist_ok=True)
    program = OUT / f"shop-{name}"
    if name == "sg":
        source = measure.with_modules(HERE / "sg", OUT / "sg", {"postgres": measure.ROOT / "interpreter" / "examples" / "postgres" / "postgres" / "postgres.sg"})
        # libpq, which the driver calls, and libsodium, for Argon2; Homebrew keeps the second where no linker looks.
        sodium = subprocess.run(["pkg-config", "--variable=libdir", "libsodium"], capture_output=True, text=True).stdout.strip() if shutil.which("pkg-config") else ""
        folders = [postgres.pg_config("--libdir"), sodium or "/opt/homebrew/opt/libsodium/lib"]
        measure.run([measure.SG, "build", source, "--release", *(word for folder in folders for word in ("-L", folder)), "-o", program])
    elif name == "go":
        # Go is not in the image, so there the program was built outside for it (`measure.on_linux`).
        if shutil.which("go") or not program.exists():
            measure.run(["go", "build", "-o", program, "."], cwd=HERE / "go")
    else:
        measure.run(["cargo", "build", "--release", "--target-dir", OUT / "rust"], cwd=HERE / "rust")
        shutil.copy(OUT / "rust" / "release" / "shop", program)
    return program


def programs(names):
    """The servers, built, and beside them the certificate each of them shows."""
    if "sg" in names:
        measure.build_sg()
    made = {name: built(name) for name in names}
    measure.run(["openssl", "req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:prime256v1", "-nodes", "-days", "3650", "-subj", "/CN=shop",
                 "-addext", "subjectAltName=IP:127.0.0.1", "-keyout", OUT / "key.pem", "-out", OUT / "certificate.pem"])
    return made


def main():
    parser = argparse.ArgumentParser()
    there = [name for name in ("sg", "go", "rust") if (HERE / name).is_dir()]
    parser.add_argument("--servers", default=",".join(there))
    parser.add_argument("--short", action="store_true")
    parser.add_argument("--seed", type=int, default=1)
    options = parser.parse_args()
    tried_ones = programs(options.servers.split(","))
    database = postgres.Postgres(OUT)
    failed, asked_first = 0, None
    for name, program in tried_ones.items():
        shop = None
        try:
            shop = Shop(name, program, database, Payments(), options.seed, (200, 400, 600))
            began = time.monotonic()
            first, drawn = tried(shop, options.short, options.seed)
            print(f"{name}: {first} requests written by hand, {drawn} drawn from seed {options.seed}, those at once, the log, the counters and the end: all as the model, "
                  f"{time.monotonic() - began:.1f} s", flush=True)
            # The same requests, one after another, are the same commands for the database, whoever answers them.
            asked_first = asked_first or (name, shop.commands)
            other, theirs = asked_first
            odd = {command: (shop.commands[command], theirs[command]) for command in shop.commands | theirs if shop.commands[command] != theirs[command]}
            assert not odd, f"how often PostgreSQL ran these for {name} and for {other}: {json.dumps(odd, indent=1)}"
        except Exception as e:  # noqa: BLE001: the next server is tried all the same.
            failed += 1
            print(f"{name}: WRONG: {e if isinstance(e, AssertionError) else traceback.format_exc()}", flush=True)
        finally:
            if shop is not None and getattr(shop, "process", None) and shop.process.poll() is None:
                shop.process.kill()
                shop.process.wait()
            if not database.process or database.process.poll() is not None:
                database.start()
    database.stop()
    return failed


if __name__ == "__main__":
    sys.exit(main())
