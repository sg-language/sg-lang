#!/usr/bin/env python3
"""Who is in the middle of something when a server of the shop is stopped (choice 4533): customers who wait at an order for it to be sent, each
with the stream of its events open, and administrators who read a long report slowly. `trouble.py` has them beside the load of its case `stop`.

A stream of events is asked for over HTTP/1.1. A server that stops ends it as a stream ends, with its last chunk, and whoever waited asks again
at once, through the balancer, and is told how the order stands by the server that is left.

A report is asked for over HTTP/2, where it is the reader who says how much may be sent (the window of the stream): what the reader has not
asked for yet is still with the server, whatever the system holds between the two. Over HTTP/1.1 a report of a few hundred kilobytes is in the
buffers of the system the moment it is written, and a server that ended then would be seen to do nothing wrong. A reader asks for 16 KB at a
time, so that the report takes a few seconds; a server that is told to stop says so on the connection (`GOAWAY`) and still gives all of it.
"""
import math
import select
import selectors
import socket
import ssl
import threading
import time

import check

# What begins a connection of HTTP/2, the kinds of its frames that are looked at, and their flags.
PREFACE = b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n"
DATA, HEADERS, RESET, SETTINGS, PING, GOAWAY, UPDATE = 0, 1, 3, 4, 6, 7, 8
END_STREAM, ACK, END_HEADERS, PADDED = 1, 1, 4, 8
# The bytes a reader lets the server send before it asks for more, for how many seconds it waits for the next of them, and how a report begins.
WINDOW, PATIENCE, BEGINS = 16384, 30.0, b"order,created,customer,product,name,count,price,total\n"
# The report of all there is.
REPORT = "/reports/sales.csv?from=2026-01-01&to=2027-12-31"
# Within how many seconds a customer whose stream ended must be told again how the order stands, and how long one waits to ask once more.
AGAIN, ONCE_MORE = 5.0, 0.2


def frame(kind, flags, stream, payload=b""):
    return len(payload).to_bytes(3, "big") + bytes([kind, flags]) + stream.to_bytes(4, "big") + payload


def number(value, bits):
    """A number as the headers of HTTP/2 write one (RFC 7541, 5.1), in BITS of its first byte."""
    most = (1 << bits) - 1
    if value < most:
        return bytes([value])
    written, value = [most], value - most
    while value >= 128:
        written.append(value % 128 + 128)
        value //= 128
    return bytes([*written, value])


def named(index, value):
    """A header whose name is one of those every side knows by its number, and whose value is written out (RFC 7541, 6.2.2)."""
    return number(index, 4) + number(len(value), 7) + value.encode()


def report(shop, context, cookie, pace):
    """One report over a connection of HTTP/2 of its own, read at PACE bytes a second: how it ended (`whole`, or what went wrong), how many
    bytes of it came, and whether the server said meanwhile that it stops. `refused` is a server that stops and says it has not begun this."""
    got, told, began, held = bytearray(), False, time.monotonic(), bytearray()
    try:
        with socket.create_connection(("127.0.0.1", shop.port), timeout=PATIENCE) as plain, context.wrap_socket(plain, server_hostname="127.0.0.1") as line:
            if line.selected_alpn_protocol() != "h2":
                return "the server does not speak HTTP/2", 0, False

            def frame_by(until=None):
                """The next frame: its kind, its flags, its stream and what is in it. None where none came by UNTIL."""
                while len(held) < 9 or len(held) < 9 + int.from_bytes(held[:3], "big"):
                    if not line.pending() and not select.select([line], [], [], PATIENCE if until is None else max(0.0, until - time.monotonic()))[0]:
                        if until is None:
                            raise TimeoutError
                        return None
                    if not (more := line.recv(65536)):
                        raise EOFError
                    held.extend(more)
                first, payload = bytes(held[:9]), bytes(held[9:9 + int.from_bytes(held[:3], "big")])
                del held[:9 + len(payload)]
                return first[3], first[4], int.from_bytes(first[5:], "big") & 0x7fffffff, payload

            # GET, https, the path, the host and the cookie.
            head = b"\x82\x87" + named(4, REPORT) + named(1, "127.0.0.1") + named(32, f"shop={cookie}")
            line.sendall(PREFACE + frame(SETTINGS, 0, 0, b"\x00\x04" + WINDOW.to_bytes(4, "big")) + frame(HEADERS, END_STREAM | END_HEADERS, 1, head))
            # The bytes that came and that the server was not told yet it may send as many again, and when it may be told.
            owed, due = 0, None
            while True:
                if (found := frame_by(due)) is None:
                    # Whatever the server had sent by now is read, as by any client: it is not told to send more once it has sent the last.
                    line.sendall(frame(UPDATE, 0, 0, owed.to_bytes(4, "big")) + frame(UPDATE, 0, 1, owed.to_bytes(4, "big")))
                    owed, due = 0, None
                    continue
                kind, flags, stream, payload = found
                if kind == SETTINGS and not flags & ACK:
                    line.sendall(frame(SETTINGS, ACK, 0))
                elif kind == PING and not flags & ACK:
                    line.sendall(frame(PING, ACK, 0, payload))
                elif kind == GOAWAY:
                    # The last stream the server takes: where that is none, it has not begun this one, and says so.
                    if int.from_bytes(payload[:4], "big") & 0x7fffffff < 1:
                        return "refused", len(got), True
                    told = True
                elif kind == RESET and stream == 1:
                    return f"it was broken off (RST_STREAM {int.from_bytes(payload[:4], 'big')}) after {len(got):,} bytes", len(got), told
                elif kind == HEADERS and stream == 1 and flags & END_STREAM:
                    break
                elif kind == DATA and stream == 1:
                    got += payload[1:len(payload) - payload[0]] if flags & PADDED else payload
                    if flags & END_STREAM:
                        break
                    if payload:
                        owed, due = owed + len(payload), began + len(got) / pace
    except TimeoutError:
        return f"nothing came for {PATIENCE:.0f} s after {len(got):,} bytes of it", len(got), told
    except EOFError:
        return f"the connection was closed after {len(got):,} bytes of it", len(got), told
    except OSError as error:
        return f"the connection ended after {len(got):,} bytes of it: {error}", len(got), told
    if not (got.startswith(BEGINS) and got.endswith(b"\n")):
        return f"it is no report: {bytes(got[:100])!r} ... {bytes(got[-60:])!r}", len(got), told
    return "whole", len(got), told


class Readers:
    """Administrators who read the report of all sales one after another, each over SECONDS."""
    def __init__(self, shop, count, seconds):
        self.shop, self.over, self.guard = shop, threading.Event(), threading.Lock()
        self.context = ssl.create_default_context(cafile=check.OUT / "certificate.pem")
        self.context.set_alpn_protocols(["h2"])
        # Those that were read to their end, those of them whose server said meanwhile that it stops, and what became of those that were not whole.
        self.read, self.amid, self.cut = 0, 0, []
        how, size, _ = report(shop, self.context, self.cookie(0), math.inf)
        if how != "whole":
            shop.fail(f"does not give the report of its sales before anything went wrong: {how}")
        self.size, self.pace = size, size / seconds
        self.threads = [threading.Thread(target=self.reading, args=(number, number * seconds / count), daemon=True) for number in range(count)]
        for thread in self.threads:
            thread.start()

    def cookie(self, number):
        return self.shop.model.cookie(1 + number % len(self.shop.admins), "admin", self.shop.admins[number % len(self.shop.admins)])

    def reading(self, number, later):
        # Not all at one moment: whenever a server is stopped, somebody is at the beginning of a report and somebody near its end.
        self.over.wait(later)
        while not self.over.is_set():
            how, _, told = report(self.shop, self.context, self.cookie(number), self.pace)
            with self.guard:
                if how == "refused":
                    # Nothing of it was begun, and the reader asks again, as for a page that did not load.
                    self.over.wait(0.05)
                    continue
                self.read += 1
                self.amid += told and how == "whole"
                if how != "whole":
                    self.cut.append(how)
            if how != "whole":
                self.over.wait(ONCE_MORE)

    def end(self):
        """The report each is at is read to its end: how many there were, and what the shop did not stand."""
        self.over.set()
        for thread in self.threads:
            thread.join(2 * PATIENCE)
        fell = [f"{len(self.cut):,} of {self.read:,} reports that were read slowly were not given whole; the first: {self.cut[0]}"] if self.cut else []
        return {"reports": self.read, "amid": self.amid, "cut": len(self.cut)}, fell


class Waiting:
    """Customers who wait at an order that is paid for it to be sent: each holds the stream of its events open through the balancer, and asks for
    it again when it ends."""
    def __init__(self, shop, count):
        orders = [order for order in shop.model.orders.values() if order["status"] == "paid"][:count]
        self.shop, self.over, self.open = shop, threading.Event(), selectors.DefaultSelector()
        # The streams a server ended as a stream ends, those that were broken off, the times a customer asked again and got no stream, and the
        # orders that were sent meanwhile, whose stream ends by itself.
        self.ended, self.broken, self.refused, self.sent = 0, 0, 0, 0
        self.streams = [{"order": order, "line": None, "said": b"", "since": 0.0, "there": False, "next": 0.0, "done": False} for order in orders]
        for stream in self.streams:
            self.ask(stream)
        until = time.monotonic() + AGAIN
        while not all(stream["there"] for stream in self.streams):
            if time.monotonic() > until or self.refused:
                shop.fail("does not open the streams of events of its orders before anything went wrong")
            for key, _ in self.open.select(0.1):
                self.hear(key.data)
        self.thread = threading.Thread(target=self.look, daemon=True)
        self.thread.start()

    def ask(self, stream):
        """Asks for the events of an order over a connection of its own; what comes of it is heard where all the streams are."""
        order = stream["order"]
        cookie = self.shop.model.cookie(order["customer"], "customer")
        plain = socket.create_connection(("127.0.0.1", self.shop.port), timeout=AGAIN)
        try:
            line = self.shop.tls.wrap_socket(plain, server_hostname="127.0.0.1")
            line.sendall(f"GET /orders/{order['id']}/events HTTP/1.1\r\nhost: 127.0.0.1\r\ncookie: shop={cookie}\r\n\r\n".encode())
        except BaseException:
            plain.close()
            raise
        line.setblocking(False)
        stream |= {"line": line, "said": b"", "since": time.monotonic(), "there": False}
        self.open.register(line, selectors.EVENT_READ, stream)

    def let_go(self, stream, later=0.0):
        self.open.unregister(stream["line"])
        stream["line"].close()
        stream |= {"line": None, "there": False, "next": time.monotonic() + later}

    def hear(self, stream):
        line, closed = stream["line"], False
        while not closed:
            try:
                said = line.recv(65536)
            except ssl.SSLWantReadError:
                break
            except OSError:
                said = b""
            closed = not said
            stream["said"] += said
        head, answered, body = stream["said"].partition(b"\r\n\r\n")
        if answered and not head.startswith(b"HTTP/1.1 200"):
            self.refused += 1
            return self.let_go(stream, ONCE_MORE)
        stream["there"] = stream["there"] or b"event: status\ndata: " in body and b"\n\n" in body
        # The last chunk of a stream, which has nothing in it.
        last = body.endswith(b"\r\n0\r\n\r\n")
        if last or closed:
            if last and (b'"status":"shipped"' in body or b'"status":"cancelled"' in body):
                stream["done"], self.sent = True, self.sent + 1
            elif last and stream["there"]:
                self.ended += 1
            elif stream["there"]:
                self.broken += 1
            else:
                self.refused += 1
            self.let_go(stream, 0.0 if stream["there"] else ONCE_MORE)

    def look(self):
        while not self.over.is_set():
            for key, _ in self.open.select(0.05):
                self.hear(key.data)
            now = time.monotonic()
            for stream in self.streams:
                if stream["line"] is None and not stream["done"] and now >= stream["next"]:
                    try:
                        self.ask(stream)
                    except OSError:
                        self.refused, stream["next"] = self.refused + 1, now + ONCE_MORE
                elif stream["line"] is not None and not stream["there"] and now - stream["since"] > AGAIN:
                    self.refused += 1
                    self.let_go(stream)

    def end(self):
        """The customers go. A stream is a request that is over, and counted, once its server knows that its client went: how many streams
        there were, how they ended, and what the shop did not stand."""
        self.over.set()
        self.thread.join()
        shop, fell = self.shop, []
        servers = getattr(shop, "copies", None) or [shop]
        events = lambda: sum(count for server in servers for (route, _), count in check.counters(server).items() if route.endswith("/events"))
        there = [stream for stream in self.streams if stream["there"]]
        before, until = events(), time.monotonic() + AGAIN
        for stream in self.streams:
            if stream["line"] is not None:
                self.let_go(stream)
        while (now := events()) < before + len(there):
            if time.monotonic() > until:
                fell.append(f"it still holds {before + len(there) - now} streams of events {AGAIN:.0f} s after their clients went")
                break
            time.sleep(0.05)
        if self.broken:
            fell.append(f"{self.broken:,} streams of events were broken off, and not ended as a stream ends, with its last chunk")
        if self.refused:
            fell.append(f"a customer whose stream of events had ended asked for it again and was not told how the order stands, {self.refused:,} times")
        if missing := len(self.streams) - self.sent - len(there):
            fell.append(f"{missing} of {len(self.streams)} customers had no stream of events when the load ended")
        return {"streams": len(self.streams), "streams_ended": self.ended, "broken_off": self.broken, "not_again": self.refused}, fell
