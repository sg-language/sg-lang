# Servers whose clients are not good ones

What a server does while its clients break off, crawl, send what is no request or keep it busy for nothing, and what it holds after half an hour of work, in SG, Go and Rust (choices 4635, 4636 and 4637). [`web_trouble.py`](../web_trouble.py) starts the servers, does it to them and makes the tables. How anything here is
measured is in [How it is measured](../../benchmarks/method.md).

**The numbers are in [The network against Go and Rust](../../benchmarks/network.md)**, of 1 and 2 January 2027. The cases and both of their inputs were chosen before a number was seen, and the second inputs were first run once SG had been mended by the first (choice 4057), but for `flood-empty`, against which it was ([below](#whom-it-favours-and-what-to-know)). `stand-` was tried on SG, Rust, Zig and C in November 2026 with a fiftieth of the clients ([What the servers stand](../../benchmarks/robustness.md)), so what SG and Rust
do then has been known since.

The servers are those the other trials measure: the store of [`resp`](resp/README.md) in SG, Go and Rust, and the five servers of HTTP of [`web`](web/README.md), SG's `HttpServer`, Go's `net/http` and `fasthttp`, Rust's hyper and actix-web. None is told of a limit it does not have by itself.

## What clients do that a server must stand

[`stand.c`](load/stand.c) starts a server, does one thing to it many times over, and after each round holds it to this: it still runs, every answer that came was right, a plain client is answered within five seconds, it has no more files open than before, and it holds no more memory idle after the last round than after the second, but for a tenth
and 2 MB. **The table says whether it stood, and where it did not, why**; beside that what it held and how long it took. What it holds idle is the least of the three seconds after a round (choice 4701). What clients that reset had put into a store is taken out first (choice 4703). Each is done to the store (`stand-store-`) and to the servers of HTTP (`stand-web-`).

| Case | What the clients do | Why it is here | First input | Second input |
|---|---|---|---|---|
| `answers` | They ask as they should, up to 16 requests on their way, each answer held to its bytes | What the others are held beside | A million, 5,000 at once | 50,000 at once |
| `files` | More of them come than the server may have files open | A server at its limit must not spin, and must go on once there is room | 100,000, and 1,024 files | 20,000, and 256 files |
| `reset` | They reset the connection at a point drawn at random: before a request, in it, before the answer, in it | A phone that loses its network does this, and so does a balancer that gives up | A million, 100,000 at once | 1,000 at once: the places are used again at once |
| `half` | They say that they will send no more, and wait for their answers | Scripts and old proxies do. A server of HTTP may take that for a client that is gone | A million, 10,000 at once | 200 at once |
| `split` | They send and read a byte at a time | Nothing may hang on where a packet ends | 100,000, 2,000 at once | 80,000, 10,000 at once |
| `trickle` | They wait after each byte | A bad line, or one who wants to hold the server's places ("slowloris") | 75,000, up to 20 ms, 5,000 at once | 30,000, up to 200 ms, 10,000 at once |
| `noread` | They ask for much and read nothing | What a server has ready for them it holds, unless it stops | 10,000 | 500, the store asked for values of 1 MB |
| `fuzz` | They send what is not the protocol, 16 kinds of it | Each must be answered or closed within a second, and a plain client answered after every thousand | A million, 500 at once | Others, 5,000 at once |

SIGTERM, the ninth thing the stand knows, is not here: the [shop](../shop/load/trouble.md) is stopped in all three languages while its customers buy, and so are a panic, a `kill -9`, a full disk, a limit of memory and a server with no file left. They are not done twice.

## While somebody floods it

[`floods.c`](load/floods.c) is a client of HTTP/2 that means harm. No library sends such frames, so it writes them itself. Meanwhile 100 others ask the same server for 1 KB, 10,000 requests a second in all, and **how long those wait is what is measured**: for ten seconds before the flood, for ten in it, and for ten after it. `oha` asks for them and
counts from when a request was due.

| Case | What the flood is | Why it is here |
|---|---|---|
| `flood-resets` | Ten connections on which requests are taken back as soon as they are sent, as fast as the server takes them | "Rapid reset" ([CVE-2023-44487](https://nvd.nist.gov/vuln/detail/CVE-2023-44487)) brought down servers of every maker in 2023. To the client none of these requests is open, so no limit on how many may be holds it, and the server has begun on each |
| `flood-heads` | Ten connections with a request each whose headers never end | [CONTINUATION](https://kb.cert.org/vuls/id/421644) frames, 2024. What a server keeps of them, waiting for the end, is memory, and no log shows a request |
| `flood-begun` | The second input. A hundred connections with 100 requests of 100 KB on each, taken back when the answer begins | The same end by a slower way: fewer resets, and more done for each. A limit that counts what is reset at once does not see it |
| `flood-empty` | The second input. A hundred connections with headers that never end in frames that hold nothing | A limit on how large headers may be is never reached |

- **A flood takes what the server gives it.** It sends as fast as its connection takes, and one that is closed is opened again at once. So a server that ends such a connection early has more of them to open and less to do on each. What came of it stands under each table: connections, requests, megabytes, and the reason the server gave.
- The server has one half of the processors, the flood a quarter and the others a quarter, so that the flood does not take the time of those who ask.
- **A request that was due and had no answer is counted**, whether it was refused, cut or still waiting. Where nobody was answered, they are said to have waited all the time.
- Three servers and not five: `fasthttp` has no HTTP/2, and actix-web has it from `h2`, as hyper has.

## For half an hour

| Case | What is asked | Why it is here | First input | Second input |
|---|---|---|---|---|
| `soak-store`, `soak-web` | A steady rate for 30 minutes, connections closed and opened again all the while | Memory that grows by a little for each connection, a table that fills, a collector that falls behind: ten seconds show none of it | Half of what the slowest answers, 1,000 clients, values of 64 bytes and 1 KB back, a connection for 1,000 answers | A quarter of it, 200 clients, values of 1 KB with half of them written anew and 100 KB back, a connection for 50 answers |

The first five minutes warm the server up. Minutes 5 to 10 stand beside the last five, in how late one answer in a hundred is and in what the server holds, and the worst ten seconds after minute 5 have a row of their own. Half a minute after everybody has left, what it holds is read once more. These take half an hour for each server, four hours in all, and are run when
they are named and never else.

## Whom it favours, and what to know

- **The three stores hold 64 KB of answers for a client, or one value of 128 KB or more**, and go on when it has taken them ([the store](resp/README.md#whom-it-favours-and-what-to-know)). In the tables of 1 and 2 January 2027 only SG's did, and `stand-store-noread` is for SG there.
- **SG has limits on a slow client that the others have only when they are told**, 30 seconds for the head of a request and a least rate for what it takes. They are left as they come. Here they are for SG in `noread` and could be against it in `trickle`, where a client that is cut has no answer.
- **`half` is against hyper**, whose `half_close` is off by default: it takes a client that says it will send no more for one that is gone. A close with no answer is stood, an answer that is cut is not. How many clients a server left without every answer is a row of the table.
- **Go's and hyper's limits against floods are theirs, as they ship today**, and so are SG's ([what it does](../../website/docs/library/http.md)). They were made after 2023, and each has mended this in its own way.
- **`flood-empty` is for SG**, whose server never ended such a flood until 1 January 2027 ([GHSA-cqv5-cw65-3q78](https://github.com/sg-language/sg-lang/security/advisories/GHSA-cqv5-cw65-3q78)): the check of this trial showed it, and it was mended before anything was measured. The others are as they ship.
- **What asks may be what falls behind.** `stand.c` has one thread; it judges and does not race, so its seconds say how long a server was tried and not how fast it is.
- Everything is on one machine, over the loopback: a packet is never lost here, and a flood is as wide as memory.

**Left out:** a flood over TLS, which the two servers would feel as handshakes ([`https`](web/README.md#the-cases) has those); floods of other frames (`PING`, `SETTINGS`, `PRIORITY`), which the [tests of `std`](../../interpreter/tests/std/http) hold SG to; and one from many machines, which is the work of what stands before a server.

## Running

```sh
podman build -t sg-server -f trials/server/Containerfile trials/server   # once
python3 trials/web_trouble.py --linux                # `stand-` and `flood-`, in the image
python3 trials/web_trouble.py --linux flood          # only the floods
python3 trials/web_trouble.py --linux --scale 0.02   # `stand-` with a fiftieth of the clients, in some minutes
python3 trials/web_trouble.py --linux soak           # half an hour for each of the eight servers
python3 trials/web_trouble.py --check                # every case briefly, on macOS too
```

`--check` first holds `floods.c` to what it says it sends, with a server that reads its frames one by one; then it goes through every case of both inputs with a few clients. SG's servers must stand each of them and end a connection whose requests are taken back at once or whose headers never end, and every server must answer who asks as one should. Where `oha` is not, `curl` is the other client in a flood.
