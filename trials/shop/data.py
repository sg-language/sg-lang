"""What the shop holds when a trial begins: its customers, products, stock and the orders of a year, drawn from a seed. The database is filled from
it and the model of `model.py` begins with the same rows, so that what the model expects is not read from the server that is tried."""
import datetime
import random

UTC = datetime.timezone.utc
YEAR = datetime.datetime(2026, 1, 1, tzinfo=UTC)
# Everybody's password, and what Argon2id makes of it with the settings of README.md; the salt is one too, since ten thousand of them would take
# three minutes to make. It is a password of this trial and of nothing else.
PASSWORD = "correct horse battery"
HASHED = "$argon2id$v=19$m=19456,t=2,p=1$kgECH8qaG0zhddzpZ6iFbg$5qxAeDmbLOJVciUAEDWQE7ZEFDO7+MhHbdEVS1vl6F4"
ADMINS = 3
FIRST = ["Ada", "Ayşe", "Grace", "Linus", "Zoë", "Mehmet", "Ken", "Björn", "Katherine", "李"]
LAST = ["Lovelace", "Yılmaz", "Hopper", "O'Neill", "Çelik", "Thompson", "Åkesson", "Johnson & Sons", "<Smith>", "\"Mac\" Donald"]
KINDS = ["tea", "coffee", "kitchen", "garden", "books", "lamps", "tools", "toys"]
KIND_OF = ["Green", "Black", "Small", "Large", "Old", "Quiet", "Bright", "Copper", "Wooden", "Folding"]
THING = ["kettle", "cup", "lamp", "chair", "spade", "novel", "hammer", "puzzle", "basket", "mirror"]
WORDS = ("made by hand from oak and steel for a garden or a kitchen that is used every day it lasts for years and comes with two spare parts and a "
         "guide light enough to carry in one hand").split()
CITIES = [("GB", "London", "N1 9GU"), ("TR", "İzmir", "35220"), ("DE", "Köln", "50667"), ("SE", "Malmö", "211 34"), ("JP", "Tokyo", "100-0001")]


class Data:
    def __init__(self, seed, customers, products, orders):
        draw = random.Random(seed)
        self.customers = [{"id": i, "email": f"customer{i}@example.com", "name": f"{draw.choice(FIRST)} {draw.choice(LAST)}",
                           "role": "admin" if i <= ADMINS else "customer", "created": YEAR} for i in range(1, customers + 1)]
        self.addresses = []
        for one in self.customers:
            country, city, postcode = draw.choice(CITIES)
            self.addresses.append({"id": one["id"], "customer": one["id"], "name": one["name"], "line": f"{draw.randint(1, 200)} Example Street",
                                   "postcode": postcode, "city": city, "country": country})
        self.products = []
        for i in range(1, products + 1):
            name = f"{draw.choice(KIND_OF)} {draw.choice(THING)} {i}" + (", 2\" wide" if i % 10 == 0 else "")
            self.products.append({"id": i, "sku": f"P-{i:05}", "name": name, "description": " ".join(draw.choices(WORDS, k=draw.randint(8, 40))),
                                  "category": draw.choice(KINDS), "price": draw.randint(99, 50_000), "active": i % 20 != 0,
                                  "stock": draw.choice([0, 1, 2, 5, 9, 10, 50, 100, 200])})
        self.orders = []
        for i in range(1, orders + 1):
            items = [{"product": number, "count": draw.randint(1, 4), "price": self.products[number - 1]["price"]}
                     for number in sorted(draw.sample(range(1, products + 1), draw.randint(1, min(3, products))))]
            whose = draw.choice(self.customers)
            place = self.addresses[whose["id"] - 1]
            status = draw.choices(["shipped", "paid", "cancelled", "placed"], [80, 8, 6, 6])[0]
            self.orders.append({"id": i, "customer": whose["id"], "key": f"past-{i}", "status": status, "total": sum(one["count"] * one["price"] for one in items),
                                "address": address_text(place), "created": YEAR + datetime.timedelta(seconds=i * 360 * 86400 // orders),
                                "attempt": 0 if status in ("cancelled", "placed") else 1, "payment": None if status in ("cancelled", "placed") else f"past-{i}",
                                "items": items})

    def sql(self):
        """What fills the tables of `schema.sql`, for `psql`."""
        yield from table("customers (id, email, name, password, role, created)",
                         ((c["id"], c["email"], c["name"], HASHED, c["role"], c["created"].isoformat()) for c in self.customers))
        yield from table("addresses (id, customer_id, name, line, postcode, city, country)",
                         ((a["id"], a["customer"], a["name"], a["line"], a["postcode"], a["city"], a["country"]) for a in self.addresses))
        yield from table("products (id, sku, name, description, category, price, active)",
                         ((p["id"], p["sku"], p["name"], p["description"], p["category"], p["price"], p["active"]) for p in self.products))
        yield from table("stock (product_id, count)", ((p["id"], p["stock"]) for p in self.products))
        yield from table("orders (id, customer_id, key, status, total, address, created, attempt, payment)",
                         ((o["id"], o["customer"], o["key"], o["status"], o["total"], o["address"], o["created"].isoformat(), o["attempt"], o["payment"]) for o in self.orders))
        yield from table("order_items (order_id, product_id, count, price)",
                         ((o["id"], i["product"], i["count"], i["price"]) for o in self.orders for i in o["items"]))
        for name, rows in (("customers", self.customers), ("addresses", self.addresses), ("products", self.products), ("orders", self.orders)):
            yield f"alter table {name} alter column id restart with {len(rows) + 1};\n"
        yield "vacuum analyze;\n"


def address_text(a):
    return f"{a['name']}, {a['line']}, {a['postcode']} {a['city']}, {a['country']}"


def table(name, rows):
    yield f"copy {name} from stdin;\n"
    for row in rows:
        yield "\t".join("\\N" if value is None else str(value).replace("\\", "\\\\").replace("\t", "\\t").replace("\n", "\\n") for value in row) + "\n"
    yield "\\.\n"
