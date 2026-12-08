# WebSocket

*Part 15 of [the foundation](README.md), with [`http2.md`](http2.md). Written on 8 December 2026, before any of it
is built. Nothing here is decided until the part starts and this page is gone over together (choice
[3069](../../decisions/2026-12-07.md#the-tagline-and-the-foundation)); the proposals are numbered on this page, and
get the numbers of choices then. Some were decided before the part started, on 8 December 2026, each marked where it
stands: who may open one (proposal 3, choice 3130), no token in the address (proposal 4, choice 3131), the bound of
a message (proposal 5, choice 3132), and compression off by default (proposal 8, choice 3133).*

**On this page:** [What it is for](#what-it-is-for) · [Where SG stands](#where-sg-stands) ·
[How others do it](#how-others-do-it) · [An endpoint](#an-endpoint) · [Who may open one](#who-may-open-one) ·
[Messages](#messages) · [Keeping it alive](#keeping-it-alive) · [Many connections](#many-connections) ·
[The client](#the-client) · [Not taken](#not-taken) · [What the language gains](#what-the-language-gains) ·
[What it costs](#what-it-costs-and-how-it-is-measured) · [The slices](#the-slices)

## What it is for

A page that shows what changes as it changes (an order on its way, a message, a price) keeps a connection open
both ways; a server holds tens of thousands of them, most silent most of the time. What makes it hard is not the
framing but the rest: a site of an attacker opening a socket with the user's cookies, a message of a gigabyte, a
client that stops reading while the server keeps sending, a balancer that cuts a silent connection, and the memory
of each idle one.

The aim: WebSocket from an endpoint of [part 7](http-routing.md), through the same middleware as a request; only
the site's own pages may open one with its cookies; messages bounded; a slow client that cannot make the server
hold more; an idle connection that holds no buffer; and the speed of the fastest server of the rivals.

## Where SG stands

- None. The server of [part 5](http-server.md) can hand a connection over after its head is read, and SHA-1, which
  the handshake needs, comes with [`crypto.md`](crypto.md#what-is-offered).

## How others do it

| | Where | Origins | A message's size | Kept alive |
|---|---|---|---|---|
| ASP.NET Core | `UseWebSockets`, `AcceptWebSocketAsync` in an endpoint; SignalR over it | `AllowedOrigins`, empty by default: every origin | No bound of its own | A ping every 2 minutes |
| Go | No package in `std`; gorilla/websocket and coder/websocket | Both check it by default | coder's 32 KB, gorilla's none | When the program pings |
| Rust | tokio-tungstenite, fastwebsockets | The program's | 64 MB in tungstenite | When the program pings |

## An endpoint

1. **A route that opens a WebSocket:**

   ```sg
   app.routes.websocket("/orders/{id}/live", followOrder)

   async Result<void, HttpError> followOrder(OrderKey key, read Shop shop, ref HttpContext ctx, ref WebSocket socket) {
       var changes = try await shop.orders.watchAsync(key.id, read ctx.aborted)
       while try await changes.nextAsync() is Some(change) {
           try await socket.sendJsonAsync(read change)
       }
       return Ok()
   }
   ```

   The request of the handshake goes through the middleware of [part 8](http-middleware.md) as any request does:
   authentication, authorization, limits on rate, the log. Only when it reaches the endpoint is the connection
   turned to WebSocket (`101`), and the endpoint holds it until it returns; the server's stop closes it with `1001`
   within the stop of [part 5](http-server.md#stopping-gracefully). Over HTTP/2 a WebSocket is a stream (RFC 8441),
   the same to the endpoint.

2. **Subprotocols** are named by the route (`Route { protocols = { "orders.v1" } }`), and the first the client
   offers among them is chosen; a client that offers none of them is refused.

## Who may open one

3. **Only the site's own pages, by default.** *Decided before the part started ([choice
   3130](../../decisions/2026-12-08.md#websockets-and-http2-without-tls)).* A browser sends its cookies with the
   handshake of a WebSocket to any site, and does not hold it to CORS: a page of an attacker could open a socket as
   the user (cross-site WebSocket hijacking). The `origin` of the handshake must be the server's own or one the
   route names; a request with no `origin` (not a browser) is taken. ASP.NET Core takes every origin unless told.

4. **No token in the address.** *Decided before the part started ([choice
   3131](../../decisions/2026-12-08.md#websockets-and-http2-without-tls)).* A browser cannot set headers on a
   WebSocket, so programs put a bearer token in the query, where logs and proxies keep it. A page of the same site
   signs in with its cookie (and the check of proposal 3); a page elsewhere asks an endpoint for a ticket of one use
   that lives 30 s and sends it as its first message, `std` giving the ticket; a client that is not a browser sends
   `authorization` with the handshake, as with any request.

## Messages

5. **Bounded.** *Decided before the part started ([choice
   3132](../../decisions/2026-12-08.md#websockets-and-http2-without-tls)).* A message is 64 KB at most by default
   (ASP.NET Core sets no bound, SignalR 32 KB, Node's `ws` 100 MiB), and the route may name more; the frames of one
   message counted together; a text checked as UTF-8 as it comes (`1007` when it is not); a frame from a client that
   is not masked, or a control frame over 125 bytes, ends the connection (`1002`), as RFC 6455 says.

6. **Read whole or as a stream:** `receiveAsync` gives a message whole within its bound, as text, bytes, or a type
   read by [`json.md`](json.md); `receiveStreamAsync` reads a large one as it comes, for a route that names no
   bound.

7. **Sending waits for the client:** a send waits while the socket's buffer is full, and a client that has not read
   for the time of an answer is closed, so a slow client cannot make the server keep what it sends.

8. **Compressed messages (`permessage-deflate`) are off by default,** and on for a route that asks. *Decided before
   the part started ([choice 3133](../../decisions/2026-12-08.md#websockets-and-http2-without-tls)).* They cost
   memory on every connection, a secret and what an attacker sends in one compressed message tell the secret by
   their size, and a small message can inflate to a large one. On, each message is counted after it is decompressed,
   and the window is bounded.

## Keeping it alive

9. **A ping after 30 s of silence, closed when no pong comes in 30 s more:** balancers in front cut a silent
   connection (AWS's after 60 s by default), and a client that went away without a word is found.

## Many connections

10. **An idle WebSocket holds no buffer,** as an idle connection of
    [part 5](http-server.md#the-memory-of-a-connection): its state and the task waiting on it, which part 5 counts.

11. **A message sent to many is framed once:** `WebSocketGroup` holds the sockets of a group, and `sendAsync` frames
    the message once and writes the same bytes to each, a slow member closed as proposal 7 says, not waited for.

## The client

12. **`WebSocketClient.connectAsync(url, token)`** through the client of [part 14](http-client.md): its TLS, its
    policy of addresses, its proxy, the same bounds on messages.

## Not taken

- **A protocol over WebSocket with fallbacks** (SignalR, Socket.IO): a package over this part.
- **A token in the query:** proposal 4.
- **Compression by default:** proposal 8.

## What the language gains

Nothing.

## What it costs, and how it is measured

- **Messages a second** of an echo of small messages, **the time** of a message sent to 10,000 sockets, and **the
  memory** of 100,000 idle sockets, against ASP.NET Core, Go's coder/websocket, Rust's fastwebsockets, and
  uWebSockets in C++ as the ceiling.

## The slices

1. **The server:** the handshake, frames, bounds, origins, pings, the stop.
2. **Groups,** the ticket of proposal 4, compression on request.
3. **The client,** and WebSocket over HTTP/2.

Each slice is tested interpreted and compiled, under the sanitizers, with the Autobahn suite of tests; frames are
fuzzed; each is measured before and after, the two taken in turns.
