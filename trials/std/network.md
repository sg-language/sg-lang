# std: the network

`net`, the connections and the datagrams every server and client stands on, alone, and [`http_client`](#http_client), a client of HTTP, in SG, Go and Rust (choices 1678-1682, 4400, 4402, 4426).
The modules of [text and data](README.md), those of [bytes](bytes.md), those of [the system](system.md) and [cryptography and TLS](crypto.md) have pages of their own, and how anything here is measured is in
[How it is measured](../../benchmarks/method.md).

## Why these

- **Nothing above it can be quicker than it.** A server of HTTP, a client of a database and a proxy read and write a connection for every answer they give. What is lost here is lost in each of them.
- **The operations are what protocols are made of**: a question and its answer, a connection opened and closed, bytes sent one way, bytes sent both ways, lines, datagrams, an address read from a list.
- **What a server lives with is part of the work**: a limit of time on each read, thousands of connections that say nothing, and clients that are gone after one question.
- **Each stands beside the plainest one.** `limit` is `echo` with a limit of time and nothing else, so the difference between the two is what the limit costs. `both` is `stream` in both directions.
- They are in [`measure.py`](../measure.py), `std/net` and `std/http_client`, with their inputs.
- A program that is not ours stands beside them: [`http-server`](../public/README.md) of a public benchmark, a server and a client of HTTP in one.

**What had been seen before, of `net`.** The first inputs of `echo`, `connect`, `stream`, `lines`, `udp` and `address` were run in SG, Rust and Zig on 22 November 2026, and [the library](../../benchmarks/library.md#net) has their numbers. Go had not been run in any of them.
In the case of 1,000 connections the first had done their rounds before the last was open, so it said little of so many at once. `both`, `limit`, `idle` and **all of the second inputs** were new, and nothing of them had been measured but how long SG takes, by which their sizes were chosen. The second ones were first run on 1 January 2027, once SG had been mended by the first (choice 4057).

## net

`TcpStream`, `TcpListener`, `UdpSocket` and `SocketAddress` of `std.net`; `net` and `net/netip` of Go's library; `tokio` and `std::net` in Rust. The server and its clients are one program, over the loopback.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `echo`, small | A message there and back on a connection that stays | A query to a store, a call of a service, a move in a game: the calls to the system are all there is | 64 bytes, 8 connections, 20,000 times | 1 byte: whatever is done once for each message is seen best |
| `echo`, middle | The same with what most answers are | A page of a table, an answer in JSON | 4 KB, as many | None of its own |
| `echo`, large | The same with a picture | The system takes it in pieces, so each side reads more than once | 64 KB, as many | 100 KB, 10,000 times: no whole number of the system's pieces |
| `connections` | The same on many connections in turn | A server of a site: many are open and few speak. **The memory is worth a look** | 1,000, with 64 bytes, 100 times | 4,000, 25 times |
| `connect` | Connections opened, a message there and back, and closed | A check of health, a client with no pool, a script | 50,000 one after another, with 1 byte | 50,000 by 16 clients side by side, with 4 KB on each: the server takes one while it answers others |
| `stream` | Bytes sent one way | A backup, a copy of a database, a film | 1 GB, in pieces of 4 KB and of 64 KB | 1 GB in pieces of 1,000 bytes, as a program writes that puts nothing before the connection |
| `both` **new** | Bytes sent both ways at once on one connection, which is split into the half that reads and the half that writes | A proxy, two stores that keep each other the same, a call with a picture | 1 GB each way on one connection, in pieces of 64 KB | 2 MB each way on each of 64 connections, in pieces of 1,000 bytes: many small calls, on every core |
| `lines` | A log sent over a connection and read line by line | Mail, Redis and most old protocols speak in lines, and so does a collector of logs | 100 MB, lines of about 110 bytes | 100 MB in lines of about 10 bytes, most of them past ASCII: ten times as many |
| `udp` | Datagrams there and back | Names looked up, metrics sent, games | 64 bytes, 1 KB and 8 KB, 8 sockets | 1,400 bytes, what fits into a packet of most networks, 64 sockets |
| `limit` **new** | `echo` with a limit of time on each read | No server that is open to the world reads without one, so the clock is set with each read and nearly never rings | 64 bytes, 8 connections, 20,000 times, 30 s that nobody needs | 1,000 connections, and every other read waits in vain for 10 ms: the server then asks with a byte whether the client is there, as WebSocket and SSH do |
| `work` **new** | `echo` where the server computes for each message, 300,000 steps that each need the one before | An answer with a picture made smaller, a hash of a password, a page put together. **Whoever computes keeps a core, and what comes for another connection meanwhile is to find a free one** | 64 bytes, 2 connections, 2,000 times: more cores than connections, so nobody has to wait | 64 connections, 500 times, 30,000 steps: more connections than cores, and little for each |
| `idle` **new** | Connections opened that then say nothing, all of them open at once | Chats, notices and the pools of clients. **It is here for its memory**: what a connection keeps that does nothing | 10,000, each after one byte | 1,000, each after 1 MB: whether what was made for the bytes is given back |
| `address` | Addresses with their ports read, and written back | A log, a list of who may come in, what a proxy passes on | 10,000,000, half of them v6 in four ways of writing | 10,000,000, one line in four no address: no port, a port of 65536, a part too large, a line cut off, a word |

`echo`, `connect`, `stream`, `both`, `lines` and `udp` run twice, `async` and `blocking`, but for the many connections, which nobody holds with a thread for each. `work` is async alone: with a thread for each connection the system finds the free core.

**The builds.** Go has one. Rust has one, and the same [tuned](../../benchmarks/method.md); its program has `tokio` where the case is async and `std::net` with a thread for each task where it is blocking. Both count.

**Whom it favours, and what to know.**

- **Both sides are measured at once**, the server's and the clients', in one program of the same language. A server alone, with one load for all languages, is among [the servers](../server).
- **Most of the time is the system's.** Over the loopback it copies memory and wakes threads, and no network stands between. What a language adds is best seen in the time of the processor and in the memory.
- **Go has one way to wait**, a goroutine and no thread, so its program is the same in the async and in the blocking case.
- **The blocking `connect` favours SG.** Rust's standard library starts a thread for each connection, as its people write it, and `Task.run` of SG gives a task a thread that has ended another. Whoever has so many connections takes Tokio, which stands
  beside it in the async case.
- **SG and Go send a small message at once, and Rust is told to** (`set_nodelay`) where messages go back and forth. In `stream` and `both` it is left as it comes: it then waits until a packet is full, which favours it where the pieces have 1,000 bytes.
- **`lines` favours Go.** SG and Rust hold each line to be text, UTF-8, and Go's `Scanner` gives bytes. Go and Rust are given 64 KB before the connection, which SG has by itself.
- **A limit of time is said in three ways.** Go sets a moment on the connection before each read. Tokio puts a length of time around the read. SG has a source that cancels itself, set anew for each read; once it has rung it is spent and another is made.
  SG's calls that block take no limit, so the case is async alone.
- **The clock on the wall says little in the second input of `limit`**: a hundred waits of 10 ms are a second in every language. Tokio counts whole milliseconds, and may wait one longer. The processor and the memory are what is to be read.
- **`work` was written with a mended SG in hand.** Its first input is the case in which SG took up to twice as long as the others ([choice 4426](../../design/decisions/2026-12-28.md#a-thread-that-sleeps-hears-for-one-that-computes)); the steps are the same in all three, and no compiler can leave one out.
- **Every connection of `echo`, `connections`, `limit` and `work` is open before the first says a word.** In `idle` they are counted once all are open.
- **`idle` gives back its own buffer** before a connection is silent, in all three. What is measured is what the library keeps, together with what a waiting task or goroutine does.
- **10,000 connections are 20,000 open files here**, since both sides are one program, and many a system allows 1,024. Go raises that by itself; `measure.py` raises it for the others.
- **The server closes first**, so that the ports of the clients are free again.
- **A datagram may be lost by right**, and the program would wait for it for ever. On the loopback the system has room for the one that each socket has under way; a run that hangs all the same is stopped after five minutes and told.
- **`address` favours SG and Rust** in that they read each line into the same text, and Go's `netip` takes a text of its own for each. A line that is none is an error with a message in Go, and a value in the others.

**Left out:** names looked up, whose time is the system's and the network's; multicast and the options of a socket, which are a call each when a program starts; the sockets of Unix, which go the same way as those of TCP; and TLS, which has [its own page](crypto.md#tls).

## http_client

`HttpClient` of `std.http`; `http.Client` of Go's library; `reqwest` in Rust, which nearly every program takes and which stands on `hyper` and `tokio` (choice 4402). One client for the whole run, shared by its tasks, as the documentation of each asks for.

**Why it is here.** Most services spend their day calling others: a store, a payment, a login, another service of the same house. A client differs from a server in what it has to do well: keep connections and hand them out, wait for many answers with little, and
give all of it back when a call is cut off. Nothing of it had been measured before these trials, but how long the runs take, by which their sizes were chosen.

**The other side is the same for every language, and is not measured.** [`peers.py`](../peers.py) starts nginx, built from its source of one version, and [`peer.c`](../peer.c), a small server in C for what nginx has no answer to: a check of what it was sent, and an
answer that comes late. The time, the processor and the memory are the client's alone. On Linux the client has one half of the processors and the two servers the other; macOS has no call for that, and there they share them.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `calls` | One task asks, one call after another | A service calls another. What a call costs when nothing else goes on: the head written, the head read, the body handed over | 100,000 answers of 1 KB on one connection | 20,000, each on a new connection, since the server closes after each answer: what a service meets behind some proxies |
| `many` | Many tasks ask at once | A page that needs answers from many places, a worker with many jobs. The pool of connections hands out and takes back | 1,000 tasks over 100 connections at most, 200 calls each: nine in ten wait for a place | 64 tasks, as many connections as they need, 3,000 calls each: nobody waits, so the pool is only passed through |
| `json` | An order read, summed up and sent on in JSON, and the receipt read | What services say to each other | 16 tasks, 64,000 orders of 1 KB | 16 tasks, 32,000 orders of 20 KB, of which one in four is refused with 404 or 500: the program counts them by their status and goes on |
| `download` | A body read in pieces of 64 KB, and only counted | A package, a backup, a film. **The memory tells whether the body is held whole** | 1 GB | A log of 200 MB sent in gzip and opened by the client, which every one of the three asks for by itself |
| `upload`, `parts` | Files sent as a body, none of them held whole | A backup stored, pictures of a form | A file of 1 GB | 20 files from 100 KB to 10 MB as the parts of one form, 71 MB, ten times |
| `h2` | Many tasks on one connection of HTTP/2 | How services behind a gateway speak, and gRPC | 100 tasks, 200,000 answers of 1 KB | 10 tasks, 1,000 answers of 1 MB: the windows that hold a sender back have to be opened in time |
| `limit` | Each call has a limit of time of its own | No service may wait for ever for another | 64 tasks, 192,000 calls within 30 s, which nobody needs: what the clock costs | 64 tasks, every other call to a server that says nothing, cut off after 100 ms: whether its connection and its memory are given back |
| `rate` | 5,000 calls a second for 4 s, each at its own moment, and how long each took | What the client **adds** to an answer, which a user waits for, and not how much it can do at most. The middle call, the 99th of a hundred and the 999th of a thousand have a table of their own | Over HTTP/1.1 | Over TLS and HTTP/2, on a connection that is open |

**The builds.** Go has two and Rust has two, the same but for what opens a compressed body: their library's own way, and the one people take for speed, `gzhttp` of `klauspost/compress` and `flate2` with `zlib-rs`. The second takes part in the case with gzip alone.
Rust is built once more [tuned](../../benchmarks/method.md). All of them count.

**Whom it favours, and what to know.**

- **How many connections a build opened is counted at the servers, and is under the table.** More than twice what a case needs is an error. A library may begin a connection while another comes free and take the one that is there first, so a few more are right.
- **Go keeps two idle connections for a server unless told otherwise**, and closes the others after their answer. With that it would open a connection for most calls of `many`. A program that asks one server much sets `MaxIdleConnsPerHost`, and so does this one.
- **reqwest has no limit on the connections to a server.** Its program has a `Semaphore` around each call, the usual way to hold them down. Go and SG have one in the pool (`MaxConnsPerHost`, `maxConnectionsPerOrigin`).
- **SG holds every call to a limit of 30 s, which the others do not have** unless they are told: `http.Client` and reqwest wait for ever. That is left as it comes, in every operation, and is against SG. In `limit` all three have one, and SG its own beside it.
- **`upload` favours Go and SG.** The system sends their file with no copy through the program (`sendfile`): Go's client sees that the body is a file, and SG's is lent the open file (`sendFromAsync`). reqwest has no such way, so Rust reads the file and writes it, 64 KB at a time here, where reqwest given a file reads 4 KB, which would be slower.
- **The first call of `h2` and of `rate` is made alone**, and opens the connection. Asked by many at once, Go opens one for each of those who find none, and in `h2` that would be another case than the one meant.
- **`json` reads and writes as the people of each do**: `getJsonAsync` and `postJsonAsync`, `encoding/json/v2`, `serde`. An answer that is refused has a body too. Go's program reads it to its end, so that the connection is used again; reqwest and SG see to that by themselves.
- **In `rate`, a call that is due while its task is still in the one before counts from when it was due.** One that its task slept until counts from when the task is awake: how late a sleep ends is the clock's doing, and Go, Tokio and SG round it differently.
- **The clock on the wall says nothing in `rate`, and little in the second input of `limit`**, where 20 waits of 100 ms are two seconds in every language. The processor, the memory and the table of the calls are what is to be read.
- **The network is the loopback**, so a call takes some tens of microseconds, of which most are the system's and the server's. Across a real network the same client is a smaller part of a longer wait.

**Left out:** proxies, cookies and redirects, which are a few steps beside a call; names looked up, whose time is the system's; and calls that hold a thread (`send` in place of `sendAsync`), which nobody makes by the thousand.

## Running

```sh
python3 trials/measure.py std/net std/http_client            # checked, then measured
python3 trials/measure.py std/net std/http_client --closing  # the second inputs
python3 trials/measure.py std/net std/http_client --check    # only that every build says the same
```

The first run of `std/http_client` fetches the source of nginx, held to its SHA-256, and builds it into `trials/target/peers`; it needs PCRE2 and OpenSSL with their headers. Nothing is installed.

## Changed since

- **`http_client upload`**: since 2 January 2027 SG's program lends the open file to the client ([choice 4696](../../design/decisions/2027-01-02.md#two-trial-programs-do-what-their-users-would)). Before, it wrapped the file in a stream of its own, from before the client could be lent one, and the client read it and wrote it. Both inputs had been measured by then.
