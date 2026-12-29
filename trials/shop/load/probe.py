#!/usr/bin/env python3
"""What asks a shop while something goes wrong with it (choice 4525): a request every few milliseconds, each sent when it is due, whether those
before it were answered or not, and timed from then. `trouble.py` starts it in a process of its own, so that nothing else delays a request, tells
it on its standard input whom to ask, ends it with SIGTERM and reads what came of each request from the file it named.

Nine of ten ask for a product, which the shop reads from its database, and the tenth for `/health`, which it answers by itself. A request goes
over a connection an earlier one left, where one is free, and else over a new one. No more than `along` are on their way at once: one that is due
while so many still wait, and that no connection is free for, is not sent, and counts as not served. With `keep` false every request has a
connection of its own, which it asks the shop to close.
"""
import asyncio
import json
import random
import signal
import socket
import ssl
import sys
import time

# How a request ended: with what it asked for, with 503, with 500, with its connection closed or refused, with no answer in time, not sent at all, or
# with an answer that is none of these.
HOW = ("right", "refused", "broken", "closed", "silent", "held", "wrong")


async def probing(setting):
    port, gap, along, patience, keep = setting["port"], setting["gap"], setting["along"], setting["patience"], setting.get("keep", True)
    again = setting.get("again", False)
    context = ssl.create_default_context(cafile=setting["certificate"])
    draw, kept, asked, on_their_way, said = random.Random(setting["seed"]), [], [], set(), []
    over, loop = asyncio.Event(), asyncio.get_running_loop()
    loop.add_signal_handler(signal.SIGTERM, over.set)

    async def opened():
        """A connection of its own. Its socket is made here: asyncio sets TCP_NODELAY on one it made itself once that is connected, which macOS
        refuses for a connection the other side has reset by then, as a server that stands still does when its queue is full; and what asyncio
        had half made of it then stays in the way of every connection after it."""
        made = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        try:
            made.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
            made.setblocking(False)
            await loop.sock_connect(made, ("127.0.0.1", port))
        except BaseException:
            made.close()
            raise
        return await asyncio.open_connection(sock=made, ssl=context, server_hostname="127.0.0.1")

    last = "" if keep else "connection: close\r\n"

    async def exchange(one, path, new=False):
        reader, heard = None, False
        while kept and reader is None and not new:
            reader, writer = kept.pop()
            if reader.at_eof() or writer.is_closing():
                writer.transport.abort()
                reader = None
        if reader is None:
            # It waits for the shop to take it, which one that has no file left to open does not.
            one[4] = True
            reader, writer = await opened()
        try:
            writer.write(f"GET {path} HTTP/1.1\r\nhost: 127.0.0.1\r\n{last}\r\n".encode())
            first = await reader.readexactly(1)
            heard = True
            head = (first + await reader.readuntil(b"\r\n\r\n")).decode("latin-1").lower()
            fields = dict(line.partition(":")[::2] for line in head.split("\r\n")[1:] if line)
            body = await reader.readexactly(int(fields["content-length"]))
        except BaseException as error:
            # Not `close`, which would wait for the other side to say goodbye: it may stand still.
            writer.transport.abort()
            # A connection that was kept may be closed by the server just when the next request is sent on it, and what may be asked twice is
            # then asked once more over a new one, as a browser does. Once a byte of an answer has come, it is not.
            if again and not heard and not one[4] and not new and isinstance(error, (OSError, EOFError)):
                return await exchange(one, path, True)
            raise
        if not keep or fields.get("connection", "").strip() == "close":
            writer.close()
        else:
            kept.append((reader, writer))
        return int(head.split()[1]), body

    async def ask(one, path, begins):
        try:
            async with asyncio.timeout(patience):
                status, body = await exchange(one, path)
            one[2] = {200: "right", 500: "broken", 503: "refused"}.get(status, "wrong")
            if one[2] == "right" and not body.startswith(begins):
                one[2] = "wrong"
            if one[2] == "wrong" and len(said) < 3:
                said.append(f"GET {path}: {status} {body[:200]!r}")
        except TimeoutError:
            one[2] = "silent"
        except (OSError, EOFError):
            one[2] = "closed"
        except (ValueError, KeyError, IndexError, RuntimeError, asyncio.LimitOverrunError) as e:
            one[2] = "wrong"
            if len(said) < 3:
                said.append(f"GET {path}: an answer nothing can be made of, {e!r}")
        one[1] = time.monotonic() - one[0]

    products, number, lag = setting["products"], 0, 0.0
    began = time.monotonic() + 0.05
    while not over.is_set():
        due = began + number * gap
        if (ahead := due - time.monotonic()) > 0:
            await asyncio.sleep(ahead)
        lag = max(lag, time.monotonic() - due)
        number += 1
        # When it was due, how long it took, how it ended, whether it asked for `/health`, and whether it opened a connection for itself.
        one = [due, 0.0, "silent", number % 10 == 0, False]
        asked.append(one)
        if not kept and len(on_their_way) >= along:
            one[2] = "held"
            continue
        if number % 10 == 0:
            path, begins = "/health", b""
        else:
            # Each twentieth product is not sold any more, and is 404.
            product = draw.randrange(1, products + 1)
            product -= product % 20 == 0
            path, begins = f"/products/{product}", f'{{"id":{product},'.encode()
        task = asyncio.create_task(ask(one, path, begins))
        on_their_way.add(task)
        task.add_done_callback(on_their_way.discard)
    if on_their_way:
        await asyncio.wait(on_their_way)
    for _, writer in kept:
        writer.transport.abort()
    with open(setting["to"], "w") as to:
        json.dump({"asked": [[due, took, HOW.index(how), health, fresh] for due, took, how, health, fresh in asked], "said": said, "lag": lag}, to)


if __name__ == "__main__":
    asyncio.run(probing(json.loads(sys.stdin.readline())))
