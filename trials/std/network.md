# std: the network

`net`, the connections and the datagrams every server and client stands on, alone, in SG, Go and Rust (choices 1678-1682, 4400).
The modules of [text and data](README.md), those of [bytes](bytes.md), those of [the system](system.md) and [cryptography and TLS](crypto.md) have pages of their own, and how anything here is measured is in
[How it is measured](../../benchmarks/method.md).

## Why these

- **Nothing above it can be quicker than it.** A server of HTTP, a client of a database and a proxy read and write a connection for every answer they give. What is lost here is lost in each of them.
- **The operations are what protocols are made of**: a question and its answer, a connection opened and closed, bytes sent one way, bytes sent both ways, lines, datagrams, an address read from a list.
- **What a server lives with is part of the work**: a limit of time on each read, thousands of connections that say nothing, and clients that are gone after one question.
- **Each stands beside the plainest one.** `limit` is `echo` with a limit of time and nothing else, so the difference between the two is what the limit costs. `both` is `stream` in both directions.
- They are in [`measure.py`](../measure.py), `std/net`, with their inputs.

**What had been seen before.** The first inputs of `echo`, `connect`, `stream`, `lines`, `udp` and `address` were run in SG, Rust and Zig on 22 November 2026, and [the library](../../benchmarks/library.md#net) has their numbers. Go had not been run in any of them.
In the case of 1,000 connections the first had done their rounds before the last was open, so it said little of so many at once. `both`, `limit`, `idle` and **all of the second inputs** are new, and nothing of them had been measured but how long SG takes, by which their sizes were chosen. The second ones are not run while SG is mended (choice 4057).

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
| `idle` **new** | Connections opened that then say nothing, all of them open at once | Chats, notices and the pools of clients. **It is here for its memory**: what a connection keeps that does nothing | 10,000, each after one byte | 1,000, each after 1 MB: whether what was made for the bytes is given back |
| `address` | Addresses with their ports read, and written back | A log, a list of who may come in, what a proxy passes on | 10,000,000, half of them v6 in four ways of writing | 10,000,000, one line in four no address: no port, a port of 65536, a part too large, a line cut off, a word |

`echo`, `connect`, `stream`, `both`, `lines` and `udp` run twice, `async` and `blocking`, but for the many connections, which nobody holds with a thread for each.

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
- **Every connection of `echo`, `connections` and `limit` is open before the first says a word.** In `idle` they are counted once all are open.
- **`idle` gives back its own buffer** before a connection is silent, in all three. What is measured is what the library keeps, together with what a waiting task or goroutine does.
- **10,000 connections are 20,000 open files here**, since both sides are one program, and many a system allows 1,024. Go raises that by itself; `measure.py` raises it for the others.
- **The server closes first**, so that the ports of the clients are free again.
- **A datagram may be lost by right**, and the program would wait for it for ever. On the loopback the system has room for the one that each socket has under way; a run that hangs all the same is stopped after five minutes and told.
- **`address` favours SG and Rust** in that they read each line into the same text, and Go's `netip` takes a text of its own for each. A line that is none is an error with a message in Go, and a value in the others.

**Left out:** names looked up, whose time is the system's and the network's; multicast and the options of a socket, which are a call each when a program starts; the sockets of Unix, which go the same way as those of TCP; and TLS, which has [its own page](crypto.md#tls).

## Running

```sh
python3 trials/measure.py std/net            # checked, then measured
python3 trials/measure.py std/net --closing  # the second inputs
python3 trials/measure.py std/net --check    # only that every build says the same
```
