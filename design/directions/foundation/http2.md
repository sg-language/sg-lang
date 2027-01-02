# HTTP/2

*Part 15 of [the foundation](README.md), with [`websockets.md`](websockets.md). Written on 8 December 2026, before
any of it was built. It joins the server of [part 5](http-server.md) and the client of [part 14](http-client.md),
over the stream of [`tls.md`](tls.md). One proposal was decided before the part started, on 8 December 2026: how
HTTP/2 is begun (proposal 1, choice 3134). The part started on 15 December 2026, brought before the preview by the
order of [choice 3476](../../decisions/2026-12-14.md#the-redirects-of-the-client), and the page was gone over then:
each proposal is marked with its choice ([choices 3509 to 3518](../../decisions/2026-12-15.md#http2)), four of them
smaller than first proposed.*

**On this page:** [What it is for](#what-it-is-for) · [Where SG stands](#where-sg-stands) ·
[How others do it](#how-others-do-it) · [Speaking it](#speaking-it) ·
[Streams and their windows](#streams-and-their-windows) · [Headers](#headers) ·
[What an attacker sends](#what-an-attacker-sends) · [Stopping](#stopping) · [The client](#the-client) ·
[Not taken](#not-taken) · [What the language gains](#what-the-language-gains) ·
[What it costs](#what-it-costs-and-how-it-is-measured) · [The slices](#the-slices)

## What it is for

A browser asks for a page and its hundred parts over one connection, each request a stream of its own, none waiting
for the one before it; gRPC is spoken only over HTTP/2, and needs its trailers; services that call each other keep
one connection where HTTP/1.1 keeps dozens. HTTP/2 is also where the attacks on servers of recent years were found:
streams opened and reset at once by the million (Rapid Reset, 2023), headers sent without end in frames that
continue them (2024), tables of compressed headers made to grow.

The aim: HTTP/2 behind the same context of a request, so that an endpoint does not know which protocol brought it;
windows that hold back a sender as the program reads; a bound on every thing an attacker can make the server keep
or do; and the speed of Kestrel's and Go's HTTP/2.

## Where SG stands

- The server of [part 5](http-server.md) speaks HTTP/1.1; its context of a request is one type for every kind of
  stream ([part 6](http-framework.md#the-context-of-a-request)).
- [`tls.md`](tls.md#what-it-speaks) chooses a protocol by ALPN; the client of [part 14](http-client.md) keeps a pool
  for each origin.

## How others do it

| | Speaks | Streams at once, a server's | Against the attacks of 2023 and 2024 |
|---|---|---|---|
| Kestrel | Over TLS by ALPN; without TLS by prior knowledge | 100 | Resets counted; the bound on headers checked as their frames come |
| Go, `net/http` | Over TLS; without TLS since Go 1.24, by an option | 250 | The endpoints of streams reset still counted until they end |
| hyper (Rust) | Both | 200 | Streams reset and not yet taken counted |
| nginx | Both | 128 | New streams counted against the requests a connection may make |

## Speaking it

1. **Over TLS by ALPN (`h2`), and without TLS by prior knowledge** on a listener whose options say so (gRPC behind a
   proxy, services on a private network). *Decided before the part started ([choice
   3134](../../decisions/2026-12-08.md#websockets-and-http2-without-tls)).* Not by `Upgrade` from HTTP/1.1, which
   RFC 9113 retired. *Choice 3510:* `flags HttpProtocols { Http1, Http2 }` as `ListenOptions.protocols`, both by
   default over TLS, `Http1` alone without it; `Http2` alone without TLS by prior knowledge, both told apart by the
   first 24 bytes, as Go 1.24 does.

2. **The same context:** a stream of HTTP/2 is a request with the `HttpContext` of
   [part 6](http-framework.md#the-context-of-a-request), its body a stream, its answer written as an answer of
   HTTP/1.1 is, its trailers (`ctx.response.trailers`) sent after its body for gRPC. A stream runs as a task of its
   own, and writes the frames of its answer itself into what the connection sends next; the connection has one task
   that reads frames and one that sends them ([choice 4640](../../decisions/2027-01-01.md#a-connection-of-http2-reads-while-it-writes)).
   *Choice 3511:* with
   `ctx.request.majorVersion()`, and `ctx.response.supportsTrailers()`, true over HTTP/1.1 only for a chunked
   answer to a request that said `te: trailers`.

3. **No order of priority** (*choice 3512*, smaller than proposed): the streams with something to write take
   turns, as in Kestrel and hyper; the `priority` header of RFC 9218 and the tree of RFC 7540 are read and passed
   over. RFC 9218 can come later without a program changing.

## Streams and their windows

4. **Windows that follow the reading:** 1 MB for a connection and 768 KB for a stream, as Kestrel's, the window
   opened again as the program reads, so a body the program does not read stops its sender. When sending, the
   server writes no more than the client's window, and a client that keeps its window shut longer than the time
   for an answer ([part 5](http-server.md#limits)) is closed, as a slow reader of HTTP/1.1 is. *Choice 3513.*

5. **What a connection costs:** the two tables of compressed headers, 4 KB each, and for each open stream its
   state; an idle connection of HTTP/2 holds its tables and no buffer.

## Headers

6. **HPACK with bounds:** the table of decoding 4 KB, the headers of a request bounded by the limit of
   [part 5](http-server.md#limits) counted as they are decoded, with every string checked before it is decoded by
   Huffman. When sending, `authorization`, `cookie` and `set-cookie` are written as never to be indexed, so that
   the compressed size of a header never tells a secret, as RFC 7541 advises. *Choice 3514*, smaller than
   proposed: the server sends by the static table and Huffman alone, with no table of its own.

## What an attacker sends

7. **A bound on everything a client can make the server keep or do:**

   | Attack | Bound |
   |---|---|
   | Streams at once | 100 |
   | Streams opened and reset at once (Rapid Reset) | A reset stream counts against the 100 until its endpoint has ended; more resets than 2 for each stream ended, over a window, ends the connection with `ENHANCE_YOUR_CALM`; one reset once its whole answer went counts as ended ([choice 4619](../../decisions/2026-12-31.md#a-stream-whose-answer-came-whole-is-not-reset)) |
   | Headers continued without end (`CONTINUATION`) | The bound of headers checked at each frame, not when the last comes |
   | Frames that make work and no request (`PING`, `SETTINGS`, `WINDOW_UPDATE`, empty `DATA`, `PRIORITY`) | More than 1,000 in a window of 10 s, with fewer requests than that, ends the connection; a client that reads long answers may send more ([choice 4501](../../decisions/2026-12-27.md#a-client-of-http2-that-reads-much)) |
   | A window that never opens | The time of an answer, as proposal 4 |

   Each bound ends a connection with its error and is counted for [`observability.md`](observability.md); each
   attack is a test that sends it. *Choice 3515:* the thresholds fixed; `HttpOptions.http2` sets `maxStreams`,
   `connectionWindow`, `streamWindow` and `maxFrameBytes`; a connection ended by a bound is counted in
   `ctx.server.abusiveConnections()`.

## Stopping

8. **`GOAWAY` in two steps, as RFC 9113 advises:** the first says the server takes no new streams but those already
   on their way, a `PING` makes sure the client has seen it, and the second names the last stream the server will
   answer; the streams below it are answered within the stop of [part 5](http-server.md#stopping-gracefully), and a
   stream opened between the two is one of them. *Choices 3516 and 4535.*

## The client

9. **One connection for many requests:** the pool of [part 14](http-client.md#connections) holds a connection of
   HTTP/2 for an origin and sends up to the streams the server allows on it, opening another when it is full, as
   .NET's `EnableMultipleHttp2Connections`. A connection silent for 60 s while a request waits on it is asked with
   a `PING`, and closed if no answer comes in 10 s. *Choice 3517:* `HttpClientOptions.protocols`, the same
   `HttpProtocols`, both over https by default as Go's client, `Http2` alone over http by prior knowledge.
10. **A body read whole waits once:** its frames are written to the list its call gets, whose windows open as they
    come; a body read by parts opens them as it is read. *[Choice
    4700](../../decisions/2027-01-02.md#a-body-read-whole-over-http2-comes-at-once).*

## Not taken

- **Server push:** browsers dropped it.
- **`Upgrade: h2c`:** retired by RFC 9113.
- **gRPC itself:** a package over this part, with its trailers and its framing.
- **HTTP/3 and QUIC.**

## What the language gains

Nothing. Frames, HPACK and windows are code of `std`.

## What it costs, and how it is measured

Measured with the tests of performance before the preview, not as the part is built ([choice
3518](../../decisions/2026-12-15.md#http2)):

- **h2load** (nghttp2's) with 100 streams on each connection: requests a second, the time of each, and the memory
  of a connection, against Kestrel, Go, hyper and nginx; the same case over HTTP/1.1, to see what HTTP/2 costs or
  saves.
- **The attacks of proposal 7,** sent at the server while it answers others: the answers a second of the others
  must hold.

## The slices

Three pull requests ([choice 3509](../../decisions/2026-12-15.md#http2)), before the preview by the order of choice
3476:

1. **The frames and HPACK,** with nothing public, tested from inside `std.http` with the vectors of RFC 7541.
   *Built.*
2. **The server:** streams, windows, the bounds of proposal 7, stopping, over TLS and without it; fuzzed through
   it, frames and HPACK with it.
   *Built.*
3. **The client.**
   *Built.*

Each is tested interpreted and compiled, under the sanitizers, with h2spec (the tests of conformance of HTTP/2) and
against clients and servers of other languages (`tools/h2_live`, choice 3518); measuring waits for the tests of
performance before the preview.
