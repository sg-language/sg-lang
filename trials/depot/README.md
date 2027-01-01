# depot

A small store of a web service, its server and a client that drives it, each written in SG, in Go (`net/http`)
and in Rust (axum and reqwest), the client of each language held to the server of each, nine pairs on the same
requests made from a seed, and every answer held to a model in Python (choices 3444-3450). It is the trial of
`std.http`: `HttpServer` with its bodies read as streams, its forms and its parts, and `HttpClient` with its pool
and its bodies sent from a stream, against the servers and clients the two other languages are written with.

```
server PORT DIR                        # serves at 127.0.0.1:PORT, its blobs kept in DIR
client BASE SCENARIO OUT [--ca FILE]   # sends what SCENARIO asks of the server at BASE, writes what came into OUT
client BASE --load N TARGET OUT        # SG's: asks GET TARGET N times at once, writes what came into OUT
python3 trials/depot/check.py [--short | --tiny] [--https] [--servers sg,sg-i,go,rust] [--clients sg,sg-i,go,rust] [--seed N]
python3 trials/depot/check.py --attack [--short] [--servers sg,go,rust]
python3 trials/depot/check.py --hostile [--short] [--clients sg,sg-i,go,rust]
python3 trials/depot/check.py --soak MINUTES [--no-sanitizers] [--servers sg,go,rust] [--clients sg,go,rust]
python3 trials/depot/check.py --stop [--short] [--servers sg,go,rust] [--clients sg]
```

`BASE` is `http://127.0.0.1:PORT`, or `https://127.0.0.1:PORT` with `--ca`, the file of PEM of the root the
client trusts alone; a target of the scenario that is an address itself is asked as it is.

The server ends at `SIGTERM` or Ctrl-C with 0, once what it serves has ended. Nothing is measured here yet
(choice 3448): the client's runs and the servers are ready for it, as they were written.

## What the server answers

An id is 1 to 64 of `A-Z a-z 0-9 _ -`, after its escapes are decoded; another is 400. A number in a query is 1
to 18 of the digits `0-9`, with no sign; another is 400. A body past its limit is 413. A path the server does not
have is 404, and one it has asked with another method 405. Errors carry `{"error": "..."}`, whose words are each
server's own; only the status is held.

| Request | Answer |
|---|---|
| `PUT /items/{id}`, an item as JSON, 64 KB at most | 201 when it is new, 200 when it takes the place of one; the item stored |
| `GET /items/{id}` | 200 and the item; 404 |
| `DELETE /items/{id}` | 204; 404 |
| `GET /items?prefix=&page=&size=` | 200, `{"total": n, "items": [...]}`: the items whose id starts with `prefix` (empty by default), in the order of their ids' bytes, page `page` (from 0, 0 by default) of `size` (1 to 100, 20 by default) |
| `PUT /blobs/{id}`, any bytes, 1 GB at most, read as a stream | 201 or 200, `{"id": id, "size": n, "sha256": hex}`; the bytes go to a file of `DIR` named by the hex of the id's bytes (macOS and Windows take `a` and `A` for one name), which takes the place of the one before only once they are whole |
| `GET /blobs/{id}` | 200, `application/octet-stream` with its length, the bytes read from the file as a stream; 404 |
| `DELETE /blobs/{id}` | 204; 404 |
| `POST /upload`, `multipart/form-data`, 1 GB at most | 200, `{"fields": [[name, value], ...], "files": [{"field": name, "fileName": safe, "size": n, "sha256": hex}, ...]}`, in the order of the parts; a file's bytes are read as a stream and kept nowhere |
| `POST /form`, `application/x-www-form-urlencoded`, 1 MB at most | 200, `{"values": {name: [value, ...]}}`; another type is 415, with no body too (choice 3455) |
| `GET /gen?bytes=&seed=` | 200, `application/octet-stream` in chunks, with no length: `bytes` (1 GB at most) of the generator from `seed` |
| `GET /slow?ms=` | 200, `{"slept": ms}`, after `ms` (60,000 at most) |
| `GET /wait?id=&ms=` | 200 and the item as soon as there is one of that id; 204 when there is none after `ms` (60,000 at most) |
| `GET /stats` | 200, `{"requests": n, "items": n, "blobs": n, "refused": n, "aborted": n}`: the requests served, this one with them; what is stored; the connections refused, the limit reached; and the requests whose client went before its answer was whole (choice 3468) |

Each server counts `refused` and `aborted` its own way: SG's reads what `HttpServer` counts, through `ctx.server`
(choice 3475); Go's `net/http` and Rust's hyper keep no limit of connections and refuse none, and their servers
count a request aborted when the request's context is cancelled before an answer is begun (Go), or when hyper drops
its handler before it gave an answer (Rust). The memory and the open files of a server are measured from outside,
by `check.py`, the same way for the three.

An item is an object with `name`, a string of 1 to 200 bytes; `count`, a whole number that fits 64 bits; and `tags`,
an array of 16 strings at most. A member it does not have is passed over; a body that is not JSON, or not such an
object, is 400. The item the server gives has `id` and `version` too: 1 when it is made, one more each time a
`PUT` takes its place.

A part of `/upload` is a file when its `content-disposition` has a `filename`, and a field otherwise; a field's
value is UTF-8. Its `fileName` is the name its client sent made a safe name of one file, `std.http`'s
`safeFileName()`, which Go and Rust write by hand: what follows the last `/` or `\`; each control character
(below 32, 127 to 159), each of `<>:"|?*` and each character that turns text around (U+061C, U+200E, U+200F, U+2028
to U+202E, U+2066 to U+2069, U+FEFF) made `_`; cut to 255 bytes, not within a character, then the dots and spaces
at its end taken away; a `.` at its start made `_`; and a `_` put before a name that Windows takes for a device
(`CON`, `PRN`, `AUX`, `NUL`, `CONIN$`, `CONOUT$`, `COM` or `LPT` with a digit or `¹²³`, in any case, before the first
`.` and the spaces before it). `null` when nothing is left.

The generator is SplitMix64: the state starts at the seed and grows by `0x9E3779B97F4A7C15` before each number,
which is the state mixed (`z ^= z >> 30; z *= 0xBF58476D1CE4E5B9; z ^= z >> 27; z *= 0x94D049BB133111EB;
z ^= z >> 31`), and each number gives eight bytes, the low one first.

## The scenario

`check.py` makes the requests from its seed into a file, a request a line, the fields split by tabs:

```
session  method  target  headers  body
```

Sessions are sent at once, each by a task (a goroutine in Go) of the client, and the requests of a session one
after another; each session's ids start with `s<session>-`, so that what one asks does not depend on the
others. `headers` is `-` or `name: value` pairs split by `|`. `body` is `-` for none, or `L:` (sent with its
length) or `C:` (sent in chunks) and its pieces split by `,`: `t` and Base64 for bytes as they are, `g<seed>.<n>`
for `n` bytes of the generator. A body is sent from a stream, read as it goes, and never held whole.

The client writes a line for each request, in the order of the sessions and of their requests:

```
session  index  status  type  body  sent
```

`type` is the answer's `content-type`, `-` without one; `body` is `b` and the Base64 of a body of 64 KB at most,
or `h<sha256>.<length>` of a larger one, read as a stream; `sent` is the SHA-256 and the length of the body it
sent, `-` without one, which the model holds to its own. A request that fails has status `E` and its error.
The client makes `sent` of every body as it reads the scenario, before the sessions start: SG's interpreted client
runs its tasks on one thread, and a session hashing a body of 1 MB there held up another that had sent the head of
its request for longer than the five seconds a server waits for a body's first bytes (`minBodyRate`'s grace, as
Kestrel's), which then closed its connection.

## What is held

For each pair: each status is the model's; a JSON answer read is the model's value, the order of an object's
members aside; the bytes of a blob, of the generator and of a file's hash are the model's; `content-type` is the
model's, its parameters aside. After the run, `/stats` is the model's, none refused or aborted, and the server's folder holds the model's
blobs, byte for byte, and nothing else. The server then ends at `SIGTERM` with 0.

Rust's server answers a request whose body it did not read (a 400 or a 413 before the body) and closes the
connection without saying `connection: close`, as hyper does; the next request a client sends on it is then reset
and not served. The sessions share the client's connections, so the request reset may be any session's; each
such close resets one at most, or the request refused itself, whose answer is lost while its client still sends.
For the Rust server `check.py` takes a request that failed as one of those, as many as the scenario has bodies
answered with an error: one reset as if it had not been sent, a refusal as having changed nothing, counted by the
server or not in `/stats`. It holds the rest to the model and says how many there were; SG's server reads what is left of the body first (choice
3454), and Go's up to 256 KB.

`sg` is SG compiled with `--release`, `sg-i` interpreted. `--short` is four sessions of 60 requests and bodies of
up to 3 MB; `--tiny` two sessions of 40 and bodies of up to 256 KB. `cargo test` (`the_trial_of_depot`) runs
`--short` with SG's server and client compiled, and `--tiny` with each of them interpreted; it builds the two
once for all its trials and gives their folder to `check.py` in `DEPOT_BUILT`. Without either: 32
sessions of 300 and bodies of up to 64 MB, and one of 1 GB sent and read back. Go and Rust are built by `check.py`
with `go` and `cargo`, the Rust crates pinned in `rust/Cargo.lock`. The model takes the generator's bytes of a
long run from a program of twenty lines in C that `check.py` writes and builds with the machine's C compiler,
none of the three measured: Python would take an hour over the 7 GB of the whole run.

## The attack

`go/attack` is a client that sends what a careful client never does, on raw sockets (choices 3446, 3456-3458):

```
attack PORT [--pid PID] [--brief] [--expect sg] [--only NAME,...]
```

- each limit at its edge and one byte past it: the request line (8 KB, its line feed counted), the head (32 KB, the
  request line and the headers), 100 headers, an item, a form, its values and names, the parts of `/upload`, their
  boundary, headers and fields, a blob past 1 GB, and what the depot holds an id and a number to;
- requests that would be smuggled past a proxy, a length and chunks, two lengths, codings, folded lines, bare
  returns, a missing or doubled `Host` and more, each with a plain request behind it, which shows whether the
  server read the first as whole;
- clients that send a head or a body a byte every 130 ms, that say nothing, or that ask for a gigabyte and do not
  read it, all at once, with plain requests asked among them;
- a thousand requests pipelined, answered in their order; connections reset in a head, a body, a form and an
  answer, and a blob cut by a reset not kept; and more connections at once than SG's server keeps, opened in waves of
  100, since a burst past the queue the system keeps for a listener (128 on macOS) loses connections at any server
  that takes them slower than they come.

It writes a line for each case: its name and what the server did, a status for each answer and how the connection
ended (`closed`, `reset`, `open`). With `--expect sg` it adds what SG's documents say and `ok` or `wrong`. Between
its parts a plain request must be answered, and at its end the server must hold no more descriptors than before
(`--pid`, on Linux and macOS). `server --brief` gives SG's server short limits for it: 2 s for a head and for the
wait for a request, 1 s of grace before a rate, an answer taken in at 1 MB a second, and 64 connections; `attack
--brief` expects them.

`check.py --attack` builds the servers and the attack, runs it on each server and prints a table of what each did;
SG's server is held to its documents, and each server to standing it and to ending at SIGTERM with 0. Go's and
Rust's servers keep the limits they have by default (3456). With `--short` SG's server has the limits of
`--brief` and the attack takes about 20 s a server; without it SG's has its own, and the attack waits out a head of
30 s and an idle connection of 130 s, opens 1,000 connections at once and sends a blob of 1 GB. `cargo test`
(`the_depot_stands`) runs `--attack --short` on SG's server compiled, when Go and Python are there; a night of
`fuzz/night.sh` over all its targets ends with the whole attack on the three.

## Over HTTPS

SG has no server of TLS yet, so `go/front` takes HTTPS before a server (choice 3467):

```
front PORT BACKEND CA   # takes HTTPS at 127.0.0.1:PORT, hands each connection's bytes to 127.0.0.1:BACKEND
```

It makes a root of its own when it starts, writes it to `CA` and serves a certificate for `127.0.0.1` signed by it.
A close of the server's is handed on with `close_notify`, a reset as a reset, and a client that closes its side has
the server's side closed. `check.py --https` puts a front before each server and has each client ask it, trusting
that root alone: the client in SG through `TlsClientOptions.roots`, Go's through `RootCAs`, Rust's, on rustls,
through `add_root_certificate`. `/stats` is asked of the server itself.

## The server that attacks the clients

`go/hostile` is a server that answers what a careful server never does, on raw sockets (choices 3466, 3467):

```
hostile CA [--brief]
```

- each limit of SG's client at its edge and one byte past it: a head of 64 KB, its line ends counted, 100 headers,
  trailers of 64 KB, and a head that never ends;
- heads that break HTTP: a status that is not three digits or below 100, a version of 2.0, a line that is not HTTP,
  a length and chunks together, two lengths, a length that is negative or too large, a coding not known, line ends
  of `\n` alone and mixed, a folded line, a NUL, a space before a colon, and a thousand answers of 1xx;
- bodies that lie: one cut short, one longer than its length, a 204 with a body, chunks that are not chunks, one read
  to the close, one that never ends, and gzip of 1 GB of zeros;
- a server that says nothing, or a head and a body a byte every 130 ms, or a head a byte a second for ever;
  connections reset in a head and in a body, and closed before an answer;
- over TLS: a certificate for another name, expired, not yet valid, from a root not trusted, of 300 KB, a server of
  TLS 1.1 alone, a handshake answered with nothing or with an answer of HTTP, and an answer read to the close cut
  without `close_notify`.

It writes its root to `CA` and a line for each case: its address, the address of a plain request to ask after it,
and a regular expression of what SG's client does by its documents. `check.py --hostile` makes a session of each
case, the case and then the plain request, runs each client on it, and prints a table of what each did, with what
the server saw of each connection: that the client went and when, sent more on a connection whose answer was
broken, asked again on one whose answer was whole, was held to the cut, or the alert of TLS it sent. SG's client is
held to its documents and to answering each plain request. The clients of Go and Rust are as they come, with no time
limit, and SG's has none on a call (`timeout` 0, for the gigabyte of the scenario), so a case that would hold a
client for ever is cut after 40 s. With `--short` SG's client is given `--brief`, 2 s for a read and for
connecting, the server cuts after 8 s, and the run takes about 10 s a client. `cargo test`
(`the_depot_clients_stand`) runs `--hostile --short` on SG's client compiled, and the tiny scenario over HTTPS with
SG's server and client, when Go and Python are there.

## A run of hours

`check.py --soak MINUTES` keeps each server running for `MINUTES` and has the clients send it the short scenario
again and again, a new seed each round, the clients taking turns (choice 3469). Each round is held to the model as a
pair is; check.py then deletes what the round stored, so that the next starts on an empty store and `/stats` says
nothing is held, and takes the server's resident memory and its descriptors once the round's connections are
closed. The run is held to the descriptors ending where they began, and, when it runs five minutes or more, to the
memory flat once it has warmed: grown by less than 5% over the second half. Each of the three servers grows for its
first two or three minutes and then levels off, which a shorter run cannot tell from a leak: on macOS, over three
minutes, SG's from 5 to 15 MB, Rust's from 8 to 20 MB and Go's from 20 to 24 MB; SG's live allocations stayed at
135 KB from the tenth round to the 800th, the rest pages its allocator keeps. It prints a table of the
last sample of each minute, and writes each round's to `samples.tsv` in its folder. Then, unless
`--no-sanitizers`, SG's server is built under the sanitizers of addresses and of undefined behaviour, and of threads
(not on Windows), and each serves the short scenario once: held to the model and to saying nothing. Memory and
descriptors are read on Linux (`/proc`) and macOS (`ps`, `lsof`), not on Windows. `cargo test`
(`the_depot_soaks_and_stops`) soaks SG's server compiled for 20 s, with no sanitizers; a night of `fuzz/night.sh`
soaks it for an hour.

## The stop

`check.py --stop` has SG's client, with `--load`, send 5,000 requests to `/slow?ms=10000` at once, each on a
connection of its own, opened in waves of 100; once the server has counted them all, check.py sends it SIGTERM
(choice 3470). Each request must be answered whole, or its connection refused; the server must end with 0 within its
25 s (`shutdownTimeout` in SG, the time `Shutdown` is given in Go; axum's waits for what it serves). It prints a
table of the three: what came of the requests, the seconds the server took to end, and its descriptors before, in
flight, and the last seen before it ended, which are not held: they are read as the process goes. `--short` sends
500 for 3 s. check.py raises its own limit of open files to the most the system allows, for the clients and the
servers it starts, which do not all raise theirs. `cargo test` (`the_depot_soaks_and_stops`) stops SG's server
compiled with `--short`; a night of `fuzz/night.sh` stops the three with 5,000.
