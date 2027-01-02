# A server of HTTP

What a server answers in a second, how long it lets its clients wait, and what that costs, in SG, Go and Rust, over HTTP/1.1 (choice 4409) and [over HTTP/2](#over-http2) (choice 4500). Each folder here is one program that answers every path below; [`web.py`](../../web.py) starts
it, asks it and makes the tables. How anything here is measured is in [How it is measured](../../../benchmarks/method.md).

**The numbers are in [The network against Go and Rust](../../../benchmarks/network.md)**, of 1 and 2 January 2027. The cases and both of their inputs were chosen before a number was seen, and the second inputs were first run once SG had been mended by the first (choice 4057).

| Folder | What it stands on | Where it comes from |
|---|---|---|
| [`sg`](sg) | `HttpServer` of `std.http` | Ours |
| [`go`](go) | `net/http` of Go's library | How the server is made: `frameworks/go-stdlib` of [HttpArena](https://github.com/http-arena/HttpArena) |
| [`go-fasthttp`](go-fasthttp) | [`fasthttp`](https://github.com/valyala/fasthttp), which people take in Go for speed | `frameworks/go-fasthttp`: a server and a listener for each processor |
| [`rust-hyper`](rust-hyper) | [hyper](https://hyper.rs), on `tokio` | `frameworks/hyper`: a runtime of one thread for each processor, each with a listener of its own |
| [`rust-actix`](rust-actix) | [actix-web](https://actix.rs), the quick framework of Rust | `frameworks/actix`: a worker for each processor, with mimalloc |

HttpArena is a public benchmark whose entries their own people tune; its commit 3ac680cc ([MIT](LICENSE-HttpArena)) is taken. From there come the server, its threads, its listeners and the profile it is built with. What each path answers is written here, the same work in
each, with what its library has for it. SG is held to the best of the four, case by case.

## What they answer

| Path | Answer |
|---|---|
| `GET /ping` | `pong`; with a log, one line of JSON for it: the method, the path, the status and the client's `User-Agent` |
| `GET /page`, `GET /large` | 1 KB, 100 KB |
| `GET /last` | 100 KB, and the server closes the connection |
| `GET /megabyte` | 1 MB, handed over whole |
| `GET /call` | `pong`, with the `x-request-id` of the request brought back; 401 to who does not say who they are (`authorization`) |
| `GET /download` | 10 MB, written 64 KB at a time, its length told before |
| `GET /chunks` | 100 pieces of 1 KB, each sent at once, the length not told |
| `GET /events`, `GET /events/long` | An event each 100 ms for as long as the client stays, with the moment it was due; the second with 1 KB of text in each |
| `POST /json` | The receipt of an order: each line with its price times its quantity, and their sum. 400 for what is no order |
| `POST /upload` | The SHA-256 of the body, read as it comes and not held |
| `POST /form` | How many fields and files a form has, and their bytes, whether it is urlencoded or in parts |

The long bodies are cut from one pattern, which each server makes when it is first asked for such a body. So none of that is in the time a server takes to start, nor in what it holds before it is asked ([what a start costs](../../build.md)).

`web PORT [--http2] [--tls CHAIN KEY] [--log-file PATH] [--log-net HOST:PORT]` starts each of them. With `--http2` SG, `net/http` and hyper speak HTTP/2 and nothing else; the other two do not take it.

## The cases

| Case | What is asked | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `ping` | As much as the server answers | What a request costs when nothing is done for it: the frame of every other case | 4 bytes back, 50 and 1,000 clients | The head of a browser, sixteen lines and 700 bytes with its cookies, and 1 KB back, 200 clients: what comes from the world is not `Host: localhost` alone |
| `rate` | Requests at a steady rate, each answer timed from when its request was due | A user does not meet the most a server can do, but how long an answer takes on an ordinary day, and one in a thousand of them | 10%, 40% and 70% of what the slowest of the five answers, 100 clients | 25%, 55% and 85%, 400 clients |
| `ramp` | A tenth of that more every five seconds, until the server falls behind | A day that is not ordinary. Does it answer some in time, or all of them late? | 4 bytes back | 1 KB back |
| `close` | Connections that end | A check of health, a client with no pool, an old proxy | A new one for each request, 50 at a time | A new one after 16 requests |
| `json` | Orders in JSON, and a receipt back | What most services do all day | 1 KB, 50 clients | 20 KB, and a quarter of them broken, each to be refused with 400 |
| `upload` | A body sent, and its SHA-256 back | A picture, a backup. **The memory tells whether a body is held whole** | 10 MB, 8 clients | 64 KB in chunks, the length not told before, 64 clients |
| `form` | Forms, urlencoded and in parts, in turn | Every page with a button | 10 fields, and a file of 1 MB, 50 clients | 200 fields full of `%XX` and letters beyond ASCII, and 20 small files |
| `download` | A body the program writes in pieces | A report, an export | 10 MB, its length told, 8 clients | 100 pieces of 1 KB, each sent at once and none of the length told, 50 clients |
| `events` | Clients that listen, and an event for each every 100 ms | Prices, notices, the words of a language model as they come. **How late an event is** is what is measured | 1,000 clients, 30 bytes | 5,000 clients, 1 KB |
| `https` | `ping` over TLS | Nothing on the open network goes without. The cryptography alone has [its own page](../../std/crypto.md) | 4 bytes back, connections kept | 100 KB back, and a new handshake after 20 requests |
| `idle` | Clients that ask once and then say nothing | Browsers and phones keep connections open. **What each costs in memory**, and what is given back when they are gone | 1,000, 10,000 and 100,000 | 1,000 that each sent 1 MB before; 10,000 that each took four seconds to send 700 bytes |
| `log` | `ping` with a line of a log for each answer | No service runs without one | As much as it answers, to a file; 10,000 requests a second, to a collector on the network | The same with 1 KB of text in each line, quotes and letters beyond ASCII among them |

### Over HTTP/2

One connection carries many requests at once, each a stream of its own, and the two sides keep a table of the headers they have seen. Between a request and the program there are frames, windows and that table, and these cases ask what they cost and what they are good for.

| Case | What is asked | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `http2-ping` | As much as the server answers, 4 bytes back | The frame of the cases below. A thousand requests are on their way, as in `ping-1000`, so the two tables beside each other tell what the protocol costs | 10 clients with 100 requests at once: a proxy in front of a service | 100 clients with one at a time: what is left when nothing is shared |
| `http2-rate` | Requests at a steady rate | The same question as `rate` | 10%, 40% and 70% of what the slowest of the three answers over HTTP/2, 10 clients with 10 at once | 25%, 55% and 85%, 40 clients with 10 at once, over TLS, as browsers have it |
| `http2-page` | The 48 parts of a page at once, on a new connection each time: every sixth a picture of 100 KB, the others 1 KB | What HTTP/2 was made for. **When the small ones are there tells whether they wait behind the large** | One browser | 200 browsers |
| `http2-large` | 1 MB back | A server may send no more than the client has room for, and is told when there is more. What does stopping and going on cost? | 8 clients with 10 at once, whose windows never fill | 8 clients with 100 at once and windows of 64 KB, which is what a client has that says nothing about them |
| `http2-headers` | 30 headers, 1.4 KB, and 4 bytes back | One service calling another through a gateway. It is `http2-ping` but for the headers, so what is between the two is their cost | The same in each request: from the second on, most are a byte each | The token and the numbers of the request are other ones each time, as when a gateway carries the calls of many people |

## How they are asked

- **By known tools where one does it.** [`h2load`](https://nghttp2.org/documentation/h2load.1.html) of nghttp2 1.72.0 for the most a server answers, and [`oha`](https://github.com/hatoo/oha) 1.17.0 for a steady rate, both over HTTP/2 as well. `oha` counts from when a request was due (`--latency-correction`).
  `h2load` has a steady rate as well and counts from when the request was sent, so a server that stops for a second would be charged for one request and not for all that waited behind it. Both are built from their source, held to their SHA-256, by [`tools.sh`](../load/tools.sh).
- **By a program of ours for the rest**: [`asks.c`](../load/asks.c) sends requests of several shapes in turn and holds each answer to its bytes, keeps clients silent or slow, and times events; [`load.c`](../load/load.c) has the ramp. They are in C and the same for every server.
- **Over HTTP/2 [`streams.c`](../load/streams.c) asks for the page and sends headers that change**: `h2load` sends the same headers each time and has one time for all answers. It stands on the library `h2load` stands on, holds each answer to its bytes, and has the windows of Chrome, 6 MB for an answer and 15 MB for a connection.
- **The server has one half of the processors and what asks it the other**, four each at the most. Where what asks had no time left (more than nine tenths of its cores), the number has a mark: the server may do more than was asked of it.
- **The network is the loopback.** A request takes some tens of microseconds here, most of them the system's. Across a real network every server is a smaller part of a longer wait.
- A server is started anew for each case, and has two seconds of the same load before the ten that count.
- **Each log is held to its lines**: one that has fewer lines than there were answers ends the run. A library may drop lines when it falls behind (`tracing-appender` does so unless told not to), and that would be another work.

## Whom it favours, and what to know

- **HTTP/2 has three servers and not five.** `fasthttp` does not speak it. actix-web does, but by [`h2`](https://github.com/hyperium/h2), the crate hyper has it from, so it would be measured twice.
- **HTTP/2 is without TLS but for the second `http2-rate`.** That is how a service behind a proxy speaks it; browsers speak it over TLS alone. What TLS costs, `https` tells.
- **Go's server goes by what a browser says of each part** (`priority`, RFC 9218): what it calls urgent is sent first. SG and hyper give each stream its turn ([choice 3512](../../../design/decisions/2026-12-15.md#http2)). `http2-page` sends the header, as browsers do: the small parts are urgent (`u=1`) and the pictures are not (`u=5, i`). That is for Go.
- **hyper has a whole connection of HTTP/2 on one thread**, its 48 or 100 requests included, and ten connections may fall unevenly on four threads. In SG and Go the requests of one connection run on every thread there is. With one browser that is against hyper; with 200 it is against nobody.
- **A client may have 100 requests at once in SG, 200 in hyper and 250 in Go**, unless they are told otherwise. No case asks for more than 100.
- **`fasthttp` gives up something for its speed.** It holds a request in memory that the next one is written over, its interface is not that of Go's library, so what is written for that does not fit, and it has no HTTP/2. Its own page says that [it may not be for you](https://github.com/valyala/fasthttp#fasthttp-might-not-be-for-you).
  It counts all the same: people do take it.
- **None is quick by not looking.** Twelve requests that are wrong or doubtful were sent to each: no `Host` or two, two lengths, a length beside chunks, a length of `+5`, a space before the colon, a line that is folded, control characters in a header and in the path, a chunk whose size is no number,
  lines that end in LF alone, and HTTP/1.7. actix-web refused eleven, SG ten, `fasthttp` nine, `net/http` and hyper eight. What SG serves are the last two, which RFC 9112 allows; hyper leaves `Host` to what stands on it.
- **hyper is not what a service is written on**, but what the frameworks of Rust stand on: no router, no JSON, no form. Here each request is told apart by a `match`. SG is held to it as it is.
- **hyper and actix-web give each connection to one thread for its life**; in SG and both programs in Go all connections share one set of threads. The first is quicker while every connection asks as much as the next, as they do here, and slower when a few of them have all the work.
- **SG has limits the others do not have unless they are told**: 30 seconds for the head of a request, 130 seconds for a silent connection, and a least rate for a body. They are left as they come, and are against SG. actix-web has two of them, of 5 seconds each, which would have closed the silent clients before their memory
  was read: they are set to SG's.
- **Rust and Go have the log in a library made for it**: `log/slog`, which writes each line at once, and `tracing` with `tracing-appender`, which hands it to a thread of its own. SG's `Log` is in `std`.
- **An event of SG waits for a whole millisecond**, as `tokio`'s clock does, and Go's does not. An answer that is a tenth of a second apart from the next does not see it; the table of `events` does.
- **TLS is each library's own.** Go has it in its library, SG in `std.tls`, and Rust has `rustls` with the arithmetic of `aws-lc-rs`, which it takes when nothing is said. HttpArena's entries have it with `ring`, which `rustls` has given up since.
- **Every connection of TLS is TLS 1.3 with X25519 and AES-128-GCM, in all five, whatever a tool offers.** Left to themselves the servers agree to different work with the same tool. `oha` offers X25519MLKEM768 first, the exchange of keys that
  stands a quantum computer: Go and Rust take it, and SG does not have it. Rust takes the cipher a client names first, which is AES-256-GCM with `oha`. And with what `h2load` offers, Rust asks for the first message again to have P-384, a turn more for each
  handshake. So the two servers of Go are told the group (`CurvePreferences`), and the two of Rust the group and the cipher; SG takes these by itself. They are told in the servers and not in the tools, since `oha` has no word for either, and a server
  answers every tool the same so. It is what [the trials of TLS](../../std/crypto.md) do. What the exchange of keys that stands a quantum computer costs Go and Rust is not measured here.
- **A client that comes back takes its session of TLS up again where the server gave it a ticket for that**, and checks no certificate then. The servers of Go and Rust give tickets unless they are told not to, and `std.tls` gives none yet. `h2load` keeps the ticket, so in `https` every new connection to SG is a whole handshake, and to the others
  only the first of each client. What asks is the one with no time left there, so that is what the row shows: hyper that was told to give no tickets had 0.95, 0.96 and 1.00 times the answers of SG (two Xeon 6975P-C and a Neoverse N2), and with them 1.15, 1.14 and 1.20 times.

**Left out:** clients that break off, crawl or flood the server, and long runs, which have [a page of their own](../trouble.md); files, which have [a lane of their own](../files); a database behind the server, which has [a trial of its own](../sql/README.md); compression, which [`bytes`](../../std/bytes.md) has; bodies and events over HTTP/2, which `--check` holds to their bytes and nothing times; and a router, since `std` has none.

## Running

```sh
podman build -t sg-server -f trials/server/Containerfile trials/server   # once
python3 trials/web.py --linux             # measured, in the image
python3 trials/web.py                     # measured, on Linux itself
python3 trials/web.py --linux http2       # only the cases over HTTP/2
python3 trials/web.py --list              # the cases
python3 trials/web.py --check             # only that every server answers what it must, on macOS too
```

The container may take four fifths of the memory of the machine: a server that needs more with 100,000 silent clients is
ended there, and not some other program of the machine.

On Linux itself the two tools are built into `trials/target/web/tools` at the first run, which needs cmake, pkg-config and the headers of libev, OpenSSL and zlib. The source of nghttp2's library is fetched there too, held to its SHA-256, and built
with `streams.c`; `--check` looks at HTTP/2 over TLS with `curl`. Nothing is installed.

`--check` also sends each server the first message of TLS as `oha` writes it and as `h2load` writes it (their ciphers and groups in their order, and the keys they send at once), and holds the answer to TLS 1.3, X25519 and AES-128-GCM; a server that
asks for the message again fails it too. It needs neither tool, so it runs on every system.
