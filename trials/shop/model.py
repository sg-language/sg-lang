"""The shop of README.md in Python: what a server must answer to each request, byte for byte. It is written from that page and from nothing of the
three servers, and it is asked one request at a time. What it cannot know, the number of a new row, the moment of now and the id of a session,
it takes from the server's answer once, holds to what it may be, and keeps from then on."""
import base64
import datetime
import hashlib
import hmac
import json
import re
import time

from data import PASSWORD, UTC, address_text

LIMIT, PICTURE = 64 * 1024, 2 * 1024 * 1024
FRESH, KEPT, WAIT, TRIES = 30 * 60, 14 * 86400, 15 * 60, 10
MOST = 100_000_000
KEY = re.compile(r"[A-Za-z0-9_-]{1,64}")
NUMBER = r"([1-9][0-9]{0,17})"


class Moment:
    """Now, as the server's database has it, `later` seconds on."""
    def __init__(self, later=0):
        self.value, self.later, self.made = None, later, time.time()

    def take(self, value, model):
        assert isinstance(value, str) and re.fullmatch(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ", value), f"not a moment: {value!r}"
        at = datetime.datetime.fromisoformat(value)
        assert self.made - 3 <= at.timestamp() - self.later <= time.time() + 1, f"not now: {value}"
        self.value = at


class Fresh:
    """The number of a new row, larger than those before it."""
    def __init__(self, kind):
        self.value, self.kind = None, kind

    def take(self, value, model):
        assert type(value) is int and value > model.last[self.kind], f"not a new number: {value!r}"
        self.value = model.last[self.kind] = value


class Expected:
    """What the answer must be. `body` is a value of JSON, a text or bytes; without `held` its status alone counts. `cookie` is `None` for no cookie,
    `False` for one taken away, or the customer and the session it must be of. `then` runs once the answer is known to be right."""
    def __init__(self, status, body=None, kind="application/json", held=True, cookie=None, headers=None, then=None):
        self.status, self.body, self.kind, self.held, self.cookie, self.headers, self.then = status, body, kind, held, cookie, headers or {}, then


class Refused(Exception):
    def __init__(self, status, error=None, **more):
        self.expected = Expected(status, {"error": error, **more} if error else None, held=error is not None)


def known(value):
    return value.value if isinstance(value, (Moment, Fresh)) else value


def written(value):
    """`value` as JSON, what was learned in the place of what was not known."""
    def plain(one):
        one = known(one)
        if isinstance(one, datetime.datetime):
            return one.strftime("%Y-%m-%dT%H:%M:%SZ")
        if isinstance(one, dict):
            return {name: plain(what) for name, what in one.items()}
        return [plain(what) for what in one] if isinstance(one, list) else one
    return json.dumps(plain(value), separators=(",", ":"), ensure_ascii=False)


def learn(expected, got, model):
    """Takes from `got` what `expected` does not know yet."""
    if isinstance(expected, (Moment, Fresh)):
        if expected.value is None:
            expected.take(got, model)
    elif isinstance(expected, dict) and isinstance(got, dict):
        for name, what in expected.items():
            learn(what, got.get(name), model)
    elif isinstance(expected, list) and isinstance(got, list):
        for what, one in zip(expected, got):
            learn(what, one, model)


def is_text(value, least, most):
    return least <= len(value.encode()) <= most and not any(ord(c) < 32 or 127 <= ord(c) < 160 or c in "\u2028\u2029" for c in value)


def is_email(value):
    return is_text(value, 3, 254) and " " not in value and value.count("@") == 1 and value[0] != "@" and value[-1] != "@"


def small(text):
    return "".join(c.lower() if "A" <= c <= "Z" else c for c in text)


def text(least, most):
    return str, lambda value: is_text(value, least, most)


def whole(least, most):
    return int, lambda value: least <= value <= most


EMAIL, PASSWORD_, KEY_ = (str, is_email), text(10, 200), (str, lambda value: KEY.fullmatch(value))
ADDRESS = {"name": text(1, 100), "line": text(1, 200), "postcode": text(1, 20), "city": text(1, 100), "country": (str, lambda v: re.fullmatch("[A-Z]{2}", v))}
PRODUCT = {"name": text(1, 200), "description": text(0, 4000), "category": text(1, 50), "price": whole(1, MOST)}


class Model:
    def __init__(self, data, secret, payments):
        self.secret, self.payments = bytes.fromhex(secret), payments
        self.customers = {c["id"]: {**c, "password": PASSWORD, "closed": False} for c in data.customers}
        self.addresses = {a["id"]: dict(a) for a in data.addresses}
        self.products = {p["id"]: dict(p) for p in data.products}
        self.orders = {o["id"]: {**o, "waits": False} for o in data.orders}
        self.last = {"customer": len(self.customers), "address": len(self.addresses), "product": len(self.products), "order": len(self.orders)}
        self.sessions, self.carts, self.images, self.failures = {}, {}, {}, {}
        self.counts, self.line = {}, 0

    # The cookie.
    def cookie(self, customer, role, session="0" * 32, until=None):
        said = f"{session}.{customer}.{role}.{int(until or time.time() + FRESH)}"
        return said + "." + self.tag(said)

    def tag(self, said):
        return base64.urlsafe_b64encode(hmac.digest(self.secret, said.encode(), hashlib.sha256)).decode().rstrip("=")

    def read(self, cookie, fresh=True):
        """The session, the customer and the role of a cookie that holds."""
        parts = (cookie or "").split(".")
        if len(parts) != 5 or not hmac.compare_digest(self.tag(".".join(parts[:4])).encode(), parts[4].encode()) or fresh and int(parts[3]) <= time.time():
            raise Refused(401, "sign in")
        return parts[0], int(parts[1]), parts[2]

    def session(self, cookie, customer):
        """Holds the cookie of an answer to what it must be: one of `customer`, whose session is then known."""
        session, whose, role = self.read(cookie)
        until = int(cookie.split(".")[3])
        assert re.fullmatch("[0-9a-f]{32}", session), f"the session of the cookie: {session}"
        assert whose == known(customer["id"]) and role == customer["role"], f"the cookie is of {whose}, {role}"
        assert abs(until - time.time() - FRESH) < 5, f"the cookie holds until {until}"
        return session

    # What is asked.
    def fields(self, ask, spec):
        if (ask.headers.get("content-type") or "").split(";")[0].strip().lower() != "application/json":
            raise Refused(415)
        if len(ask.body) > LIMIT:
            raise Refused(413)
        try:
            found = json.loads(ask.body.decode())
        except ValueError:
            raise Refused(400, "not the JSON asked for") from None
        for name, (kind, _) in spec.items():
            if not isinstance(found, dict) or type(found.get(name)) is not kind:
                raise Refused(400, "not the JSON asked for")
        for name, (_, fits) in spec.items():
            if not fits(found[name]):
                raise Refused(422, "invalid", field=name)
        return {name: found[name] for name in spec}

    @staticmethod
    def number(ask, name, otherwise, least, most):
        said = ask.query.get(name) or str(otherwise)
        if not re.fullmatch("[0-9]{1,18}", said) or not least <= int(said) <= most:
            raise Refused(422, "invalid", field=name)
        return int(said)

    def page(self, ask):
        return self.number(ask, "page", 0, 0, 1_000_000), self.number(ask, "size", 20, 1, 100)

    @staticmethod
    def days(ask):
        found = []
        for name in ("from", "to"):
            said = ask.query.get(name) or ""
            try:
                assert re.fullmatch(r"\d{4}-\d\d-\d\d", said)
                found.append(datetime.datetime.fromisoformat(said).replace(tzinfo=UTC))
            except (AssertionError, ValueError):
                raise Refused(422, "invalid", field=name) from None
        return found

    def answer(self, ask):
        """What the request must be answered, and its route."""
        route, numbers = self.route_of(ask)
        if route is None:
            return Expected(404 if numbers is None else 405, held=False), "-"
        access, work = ROUTES[route]
        try:
            whose = None
            if access:
                session, whose, role = self.read(ask.cookie)
                if access == "A":
                    if role != "admin":
                        raise Refused(403, "not allowed")
                    if session not in self.sessions:
                        raise Refused(401, "sign in")
                    if self.customers[self.sessions[session]["customer"]]["role"] != "admin":
                        raise Refused(403, "not allowed")
                ask.session = session
            return work(self, ask, *([whose] if access else []), *numbers), route
        except Refused as refused:
            return refused.expected, route

    @staticmethod
    def route_of(ask):
        there = None
        for route, pattern in PATTERNS.items():
            found = pattern.fullmatch(ask.path)
            if found:
                method = route.split(" ")[0]
                if method == ask.method:
                    return route, [int(one) for one in found.groups()]
                there = there or []
        return None, there

    # What is there.
    def customer(self, number):
        one = self.customers.get(number)
        if one is None or one["closed"]:
            raise Refused(401, "sign in")
        return one

    def product(self, number, active=True):
        one = self.products.get(number)
        if one is None or active and not one["active"]:
            raise Refused(404, "not found")
        return one

    def order(self, number, whose=None):
        one = self.orders.get(number)
        if one is None or whose is not None and one["customer"] != whose:
            raise Refused(404, "not found")
        return one

    @staticmethod
    def who(c):
        return {name: c[name] for name in ("id", "email", "name", "role")}

    def account(self, c):
        return {**self.who(c), "created": c["created"], "orders": sum(o["customer"] == c["id"] for o in self.orders.values())}

    @staticmethod
    def place(a):
        return {name: a[name] for name in ("id", "name", "line", "postcode", "city", "country")}

    @staticmethod
    def brief(p):
        return {name: p[name] for name in ("id", "name", "category", "price", "stock")}

    @staticmethod
    def full(p):
        return {name: p[name] for name in ("id", "sku", "name", "description", "category", "price", "active", "stock")}

    @staticmethod
    def head(o):
        return {name: o[name] for name in ("id", "status", "total", "created")}

    def begun(self, status, c, before=None):
        """A session is begun, or the one of `before` goes on."""
        def then(cookie):
            session = self.session(cookie, c)
            if before is None:
                assert session not in self.sessions, "an old session given to a new one"
                self.line += 1
                self.sessions[session] = {"customer": known(c["id"]), "created": Moment(), "expires": Moment(KEPT), "line": self.line}
            else:
                assert session == before, "another session"
                self.sessions[session]["expires"] = Moment(KEPT)
        return Expected(status, self.who(c), cookie=then)

    def sessions_end(self, whose, but=None):
        self.sessions = {id: s for id, s in self.sessions.items() if s["customer"] != whose or id == but}

    # The session.
    def register(self, ask):
        said = self.fields(ask, {"email": EMAIL, "name": text(1, 100), "password": PASSWORD_})
        email = small(said["email"])
        if any(c["email"] == email for c in self.customers.values()):
            raise Refused(409, "taken")
        new = {"id": Fresh("customer"), "email": email, "name": said["name"], "password": said["password"], "role": "customer", "created": Moment(), "closed": False}
        expected = self.begun(201, new)

        def then():
            new["id"] = known(new["id"])
            self.customers[new["id"]] = new
        expected.then = then
        return expected

    def sign_in(self, ask):
        said = self.fields(ask, {"email": EMAIL, "password": PASSWORD_})
        email = small(said["email"])
        count, last = self.failures.get(email, (0, 0))
        if count >= TRIES and last > time.time() - WAIT:
            raise Refused(429, "wait")
        for c in self.customers.values():
            if c["email"] == email and not c["closed"] and c["password"] == said["password"]:
                self.failures.pop(email, None)
                return self.begun(200, c)
        self.failures[email] = (count + 1, time.time())
        raise Refused(401, "wrong address or password")

    def renew(self, ask):
        session, whose, _ = self.read(ask.cookie, fresh=False)
        if session not in self.sessions or self.sessions[session]["customer"] != whose:
            raise Refused(401, "sign in")
        return self.begun(200, self.customers[whose], before=session)

    def sign_out(self, ask, whose):
        self.sessions.pop(ask.session, None)
        return Expected(204, cookie=False)

    # The customer.
    def rename(self, ask, whose):
        said = self.fields(ask, {"name": text(1, 100)})
        one = self.customer(whose)
        one["name"] = said["name"]
        return Expected(200, self.account(one))

    def new_password(self, ask, whose):
        said = self.fields(ask, {"password": PASSWORD_, "next": PASSWORD_})
        one = self.customer(whose)
        if one["password"] != said["password"]:
            raise Refused(403, "wrong password")
        one["password"] = said["next"]
        self.sessions_end(whose, but=ask.session)
        return Expected(204)

    def close(self, ask, whose):
        said = self.fields(ask, {"password": PASSWORD_})
        one = self.customer(whose)
        if one["password"] != said["password"]:
            raise Refused(403, "wrong password")
        one.update(closed=True, name="", email=f"closed-{whose}", password="", role="customer")
        self.sessions_end(whose)
        self.addresses = {id: a for id, a in self.addresses.items() if a["customer"] != whose}
        self.carts.pop(whose, None)
        return Expected(204, cookie=False)

    def list_sessions(self, ask, whose):
        mine = sorted(((s["line"], id, s) for id, s in self.sessions.items() if s["customer"] == whose), reverse=True)
        return Expected(200, {"sessions": [{"created": s["created"], "expires": s["expires"], "current": id == ask.session} for _, id, s in mine]})

    def export(self, ask, whose):
        one = self.customer(whose)
        return Expected(200, {"customer": self.account(one), "addresses": [self.place(a) for _, a in sorted(self.addresses.items()) if a["customer"] == whose],
                              "orders": [self.head(o) for _, o in sorted(self.orders.items()) if o["customer"] == whose]},
                        headers={"content-disposition": 'attachment; filename="account.json"'})

    # The addresses.
    def list_addresses(self, ask, whose):
        return Expected(200, {"addresses": [self.place(a) for _, a in sorted(self.addresses.items()) if a["customer"] == whose]})

    def add_address(self, ask, whose):
        said = self.fields(ask, ADDRESS)
        if sum(a["customer"] == whose for a in self.addresses.values()) >= 20:
            raise Refused(409, "too many")
        new = {"id": Fresh("address"), "customer": whose, **said}

        def then():
            new["id"] = known(new["id"])
            self.addresses[new["id"]] = new
        return Expected(201, self.place(new), then=then)

    def change_address(self, ask, whose, number):
        said = self.fields(ask, ADDRESS)
        if self.addresses.get(number, {}).get("customer") != whose:
            raise Refused(404, "not found")
        self.addresses[number].update(said)
        return Expected(200, self.place(self.addresses[number]))

    def drop_address(self, ask, whose, number):
        if self.addresses.get(number, {}).get("customer") != whose:
            raise Refused(404, "not found")
        del self.addresses[number]
        return Expected(204)

    # The products.
    def list_products(self, ask):
        category = ask.query.get("category") or None
        if category is not None and not is_text(category, 1, 50):
            raise Refused(422, "invalid", field="category")
        least, most = self.number(ask, "min", 0, 0, MOST), self.number(ask, "max", MOST, 0, MOST)
        sort = ask.query.get("sort") or "id"
        orders = {"id": lambda p: p["id"], "price": lambda p: (p["price"], p["id"]), "-price": lambda p: (-p["price"], p["id"]),
                  "name": lambda p: (p["name"].encode(), p["id"])}
        if sort not in orders:
            raise Refused(422, "invalid", field="sort")
        page, size = self.page(ask)
        found = sorted((p for p in self.products.values() if p["active"] and (category is None or p["category"] == category) and least <= p["price"] <= most), key=orders[sort])
        return Expected(200, {"total": len(found), "products": [self.brief(p) for p in found[page * size:(page + 1) * size]]})

    def search(self, ask):
        said = ask.query.get("q") or ""
        if not is_text(said, 1, 100):
            raise Refused(422, "invalid", field="q")
        words = said.lower().split()
        found = [p for _, p in sorted(self.products.items())
                 if p["active"] and words and set(words) <= set(re.findall(r"[^\W_]+", (p["name"] + " " + p["description"]).lower()))]
        return Expected(200, {"products": [self.brief(p) for p in found[:20]]})

    def show_product(self, ask, number):
        return Expected(200, self.full(self.product(number)))

    def add_product(self, ask, whose):
        said = self.fields(ask, {"sku": text(1, 40), **PRODUCT, "stock": whole(0, 1_000_000)})
        if any(p["sku"] == said["sku"] for p in self.products.values()):
            raise Refused(409, "taken")
        new = {"id": Fresh("product"), "active": True, **said}

        def then():
            new["id"] = known(new["id"])
            self.products[new["id"]] = new
        return Expected(201, self.full(new), then=then)

    def change_product(self, ask, whose, number):
        said = self.fields(ask, {**PRODUCT, "active": (bool, lambda value: True)})
        self.product(number, active=False).update(said)
        return Expected(200, self.full(self.products[number]))

    def drop_product(self, ask, whose, number):
        self.product(number)["active"] = False
        return Expected(204)

    def put_image(self, ask, whose, number):
        self.product(number, active=False)
        if len(ask.body) > PICTURE:
            raise Refused(413)
        kind = ("image/png" if ask.body.startswith(b"\x89PNG\r\n\x1a\n") else "image/jpeg" if ask.body.startswith(b"\xff\xd8\xff")
                else "image/webp" if ask.body[:4] == b"RIFF" and ask.body[8:12] == b"WEBP" else None)
        if kind is None:
            raise Refused(415, "not a picture")
        self.images[number] = (hashlib.sha256(ask.body).hexdigest(), kind, ask.body)
        return Expected(200, {"sha256": self.images[number][0], "type": kind, "size": len(ask.body)})

    def get_image(self, ask, number):
        self.product(number)
        if number not in self.images:
            raise Refused(404, "not found")
        name, kind, held = self.images[number]
        headers = {"etag": f'"{name}"', "cache-control": "public, max-age=3600"}
        if ask.headers.get("if-none-match") == f'"{name}"':
            return Expected(304, headers=headers)
        return Expected(200, held, kind, headers={**headers, "content-length": str(len(held))})

    # The stock.
    def show_stock(self, ask, number):
        return Expected(200, {"product": number, "count": self.product(number)["stock"]})

    def low_stock(self, ask, whose):
        below = self.number(ask, "below", 10, 0, 1_000_000)
        page, size = self.page(ask)
        found = sorted((p for p in self.products.values() if p["active"] and p["stock"] < below), key=lambda p: (p["stock"], p["id"]))
        return Expected(200, {"stock": [{"product": p["id"], "name": p["name"], "count": p["stock"]} for p in found[page * size:(page + 1) * size]]})

    def change_stock(self, ask, whose, number):
        said = self.fields(ask, {"change": (int, lambda value: value != 0 and abs(value) <= 1_000_000)})
        one = self.product(number)
        if one["stock"] + said["change"] < 0:
            raise Refused(409, "too few")
        one["stock"] += said["change"]
        return Expected(200, {"product": number, "count": one["stock"]})

    # The cart.
    def show_cart(self, ask, whose):
        items = []
        for number, count in sorted(self.carts.get(whose, {}).items()):
            p = self.products[number]
            items.append({"product": number, "name": p["name"], "price": p["price"], "count": count, "total": count * p["price"]})
        return Expected(200, {"items": items, "total": sum(one["total"] for one in items)})

    def add_item(self, ask, whose):
        said = self.fields(ask, {"product": (int, lambda value: True), "count": whole(1, 99)})
        if not self.products.get(said["product"], {}).get("active"):
            raise Refused(422, "invalid", field="product")
        cart = self.carts.setdefault(whose, {})
        cart[said["product"]] = min(99, cart.get(said["product"], 0) + said["count"])
        return Expected(200, {"product": said["product"], "count": cart[said["product"]]})

    def change_item(self, ask, whose, number):
        said = self.fields(ask, {"count": whole(1, 99)})
        if number not in self.carts.get(whose, {}):
            raise Refused(404, "not found")
        self.carts[whose][number] = said["count"]
        return Expected(200, {"product": number, "count": said["count"]})

    def drop_item(self, ask, whose, number):
        if self.carts.get(whose, {}).pop(number, None) is None:
            raise Refused(404, "not found")
        return Expected(204)

    def empty_cart(self, ask, whose):
        self.carts.pop(whose, None)
        return Expected(204)

    # The orders.
    def place_order(self, ask, whose):
        key = ask.headers.get("idempotency-key") or ""
        if not KEY.fullmatch(key):
            raise Refused(400, "no key")
        said = self.fields(ask, {"address": (int, lambda value: True)})
        place = self.addresses.get(said["address"])
        if place is None or place["customer"] != whose:
            raise Refused(422, "invalid", field="address")
        for o in self.orders.values():
            if o["customer"] == whose and o["key"] == key:
                return Expected(200, self.head(o))
        cart = sorted(self.carts.get(whose, {}).items())
        if not cart:
            raise Refused(409, "the cart is empty")
        for number, count in cart:
            if self.products[number]["stock"] < count or not self.products[number]["active"]:
                raise Refused(409, "sold out", product=number)
        for number, count in cart:
            self.products[number]["stock"] -= count
        items = [{"product": number, "count": count, "price": self.products[number]["price"]} for number, count in cart]
        new = {"id": Fresh("order"), "customer": whose, "key": key, "status": "placed", "total": sum(i["count"] * i["price"] for i in items),
               "address": address_text(place), "created": Moment(), "attempt": 0, "payment": None, "items": items, "waits": False}
        self.carts.pop(whose)

        def then():
            new["id"], new["created"] = known(new["id"]), known(new["created"])
            self.orders[new["id"]] = new
        return Expected(201, self.head(new), then=then)

    def list_orders(self, ask, whose):
        page, size = self.page(ask)
        found = [o for _, o in sorted(self.orders.items(), reverse=True) if o["customer"] == whose]
        return Expected(200, {"total": len(found), "orders": [self.head(o) for o in found[page * size:(page + 1) * size]]})

    def show_order(self, ask, whose, number):
        o = self.order(number, whose)
        return Expected(200, {**self.head(o), "address": o["address"],
                              "items": [{"product": i["product"], "name": self.products[i["product"]]["name"], "price": i["price"], "count": i["count"]} for i in o["items"]]})

    def pay(self, ask, whose, number):
        said = self.fields(ask, {"card": KEY_})
        o = self.order(number, whose)
        if o["status"] == "paying" and not o["waits"]:
            raise Refused(409, "being paid")
        if o["status"] not in ("placed", "paying"):
            raise Refused(409, "not to be paid")
        if o["status"] == "placed":
            o["attempt"] += 1
        o.update(status="paying", waits=False)
        status, payment = self.payments.expected(f"order-{number}-{o['attempt']}", number, o["total"], said["card"])
        if status == 200:
            o.update(status="paid", payment=payment)
            return Expected(200, self.head(o))
        if status == 402:
            o["status"] = "placed"
            raise Refused(402, "refused")
        o["waits"] = True
        raise Refused(502, "no answer from the payments")

    def cancel(self, ask, whose, number):
        o = self.order(number, whose)
        if o["status"] != "placed":
            raise Refused(409, "too late")
        o["status"] = "cancelled"
        for item in o["items"]:
            self.products[item["product"]]["stock"] += item["count"]
        return Expected(200, self.head(o))

    def ship(self, ask, whose, number):
        o = self.order(number)
        if o["status"] != "paid":
            raise Refused(409, "not paid")
        o["status"] = "shipped"
        return Expected(200, self.head(o))

    def events(self, ask, whose, number):
        """The stream is held by `check.py`, which knows what happens while it goes on; an order that is over has one event."""
        o = self.order(number, whose)
        assert o["status"] in ("cancelled", "shipped"), "a stream that does not end asked for one request at a time"
        return Expected(200, f"event: status\ndata: {{\"status\":\"{o['status']}\"}}\n\n", "text/event-stream")

    def invoice(self, ask, whose, number):
        o = self.order(number, whose)
        lines = [f"Invoice {number}", o["created"].strftime("%Y-%m-%dT%H:%M:%SZ"), "", o["address"], ""]
        lines += [f"{i['count']} x {self.products[i['product']]['name']}: {amount(i['count'] * i['price'])}" for i in o["items"]]
        return Expected(200, "\n".join([*lines, f"Total: {amount(o['total'])}", ""]), "text/plain; charset=utf-8")

    # The reports.
    def sold(self, ask):
        first, end = self.days(ask)
        return [o for _, o in sorted(self.orders.items()) if o["status"] in ("paid", "shipped") and first <= o["created"] < end]

    def sales(self, ask, whose):
        lines = ["order,created,customer,product,name,count,price,total"]
        for o in self.sold(ask):
            lines += [f"{o['id']},{o['created'].strftime('%Y-%m-%dT%H:%M:%SZ')},{o['customer']},{i['product']},{field(self.products[i['product']]['name'])},"
                      f"{i['count']},{i['price']},{i['count'] * i['price']}" for i in o["items"]]
        return Expected(200, "\n".join([*lines, ""]), "text/csv; charset=utf-8")

    def stock_report(self, ask, whose):
        lines = ["product,sku,name,count"] + [f"{p['id']},{field(p['sku'])},{field(p['name'])},{p['stock']}" for _, p in sorted(self.products.items()) if p["active"]]
        return Expected(200, "\n".join([*lines, ""]), "text/csv; charset=utf-8")

    def sold_days(self, ask, whose):
        days = {}
        for o in self.sold(ask):
            one = days.setdefault(o["created"].strftime("%Y-%m-%d"), [0, 0])
            one[0] += 1
            one[1] += o["total"]
        return Expected(200, {"days": [{"day": day, "orders": n, "total": total} for day, (n, total) in sorted(days.items())]})

    def best(self, ask, whose):
        found = {}
        for o in self.sold(ask):
            for i in o["items"]:
                one = found.setdefault(i["product"], [0, 0])
                one[0] += i["count"]
                one[1] += i["count"] * i["price"]
        most = sorted(found.items(), key=lambda one: (-one[1][1], one[0]))[:20]
        return Expected(200, {"products": [{"product": n, "name": self.products[n]["name"], "count": count, "total": total} for n, (count, total) in most]})

    # The administration.
    def list_customers(self, ask, whose):
        begins = small(ask.query.get("email") or "")
        if begins and not is_text(begins, 1, 254):
            raise Refused(422, "invalid", field="email")
        page, size = self.page(ask)
        found = [c for _, c in sorted(self.customers.items()) if not c["closed"] and c["email"].startswith(begins)]
        return Expected(200, {"total": len(found), "customers": [{**self.who(c), "created": c["created"]} for c in found[page * size:(page + 1) * size]]})

    def all_orders(self, ask, whose):
        status = ask.query.get("status") or None
        if status not in (None, "placed", "paying", "paid", "cancelled", "shipped"):
            raise Refused(422, "invalid", field="status")
        page, size = self.page(ask)
        found = [o for _, o in sorted(self.orders.items(), reverse=True) if status in (None, o["status"])]
        return Expected(200, {"total": len(found), "orders": [{**self.head(o), "customer": o["customer"]} for o in found[page * size:(page + 1) * size]]})

    def change_role(self, ask, whose, number):
        said = self.fields(ask, {"role": (str, lambda value: value in ("customer", "admin"))})
        if number == whose:
            raise Refused(409, "yourself")
        one = self.customers.get(number)
        if one is None or one["closed"]:
            raise Refused(404, "not found")
        one["role"] = said["role"]
        self.sessions_end(number)
        return Expected(200, {**self.who(one), "created": one["created"]})

    def end_sessions(self, ask, whose, number):
        if self.customers.get(number, {"closed": True})["closed"]:
            raise Refused(404, "not found")
        self.sessions_end(number)
        return Expected(204)


def amount(cents):
    return f"{cents // 100}.{cents % 100:02}"


def field(value):
    return '"' + value.replace('"', '""') + '"' if "," in value or '"' in value else value


# Each route as README.md writes it, who may ask, and what it does.
ROUTES = {
    "POST /customers": (None, Model.register), "POST /session": (None, Model.sign_in),
    "GET /session": ("C", lambda m, ask, whose: Expected(200, m.who(m.customer(whose)))),
    "POST /session/renew": (None, Model.renew), "DELETE /session": ("C", Model.sign_out),
    "GET /account": ("C", lambda m, ask, whose: Expected(200, m.account(m.customer(whose)))), "PUT /account": ("C", Model.rename),
    "PUT /account/password": ("C", Model.new_password), "POST /account/close": ("C", Model.close), "GET /account/sessions": ("C", Model.list_sessions),
    "GET /account/export": ("C", Model.export),
    "GET /addresses": ("C", Model.list_addresses), "POST /addresses": ("C", Model.add_address), "PUT /addresses/{id}": ("C", Model.change_address),
    "DELETE /addresses/{id}": ("C", Model.drop_address),
    "GET /products": (None, Model.list_products), "GET /products/search": (None, Model.search), "GET /products/{id}": (None, Model.show_product),
    "POST /products": ("A", Model.add_product), "PUT /products/{id}": ("A", Model.change_product), "DELETE /products/{id}": ("A", Model.drop_product),
    "PUT /products/{id}/image": ("A", Model.put_image), "GET /products/{id}/image": (None, Model.get_image),
    "GET /products/{id}/stock": (None, Model.show_stock), "GET /stock": ("A", Model.low_stock), "POST /stock/{id}": ("A", Model.change_stock),
    "GET /cart": ("C", Model.show_cart), "POST /cart/items": ("C", Model.add_item), "PUT /cart/items/{product}": ("C", Model.change_item),
    "DELETE /cart/items/{product}": ("C", Model.drop_item), "DELETE /cart": ("C", Model.empty_cart),
    "POST /orders": ("C", Model.place_order), "GET /orders": ("C", Model.list_orders), "GET /orders/{id}": ("C", Model.show_order),
    "POST /orders/{id}/payment": ("C", Model.pay), "POST /orders/{id}/cancel": ("C", Model.cancel), "POST /orders/{id}/shipment": ("A", Model.ship),
    "GET /orders/{id}/events": ("C", Model.events), "GET /orders/{id}/invoice": ("C", Model.invoice),
    "GET /reports/sales.csv": ("A", Model.sales), "GET /reports/stock.csv": ("A", Model.stock_report), "GET /reports/days": ("A", Model.sold_days),
    "GET /reports/best": ("A", Model.best),
    "GET /admin/customers": ("A", Model.list_customers), "GET /admin/orders": ("A", Model.all_orders), "PUT /admin/customers/{id}/role": ("A", Model.change_role),
    "DELETE /admin/customers/{id}/sessions": ("A", Model.end_sessions),
    "GET /health": (None, lambda m, ask: Expected(200, {"status": "ok"})), "GET /ready": (None, lambda m, ask: Expected(200, {"status": "ready"})),
    "GET /metrics": (None, lambda m, ask: Expected(200, held=False)),
}
PATTERNS = {route: re.compile(re.sub(r"\\\{\w+\\\}", lambda _: NUMBER, re.escape(route.split(" ")[1]))) for route in ROUTES}
