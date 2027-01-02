---
title: HTTP
description: HttpServer, which serves an application of the program over HTTP/1.1, stops in order and answers an error or a panic itself, and reads forms and files sent as parts; HttpConnection, the server's side of HTTP/1.1 beneath it, a request pulled and answered at a time, read where it lies, with the limits a server on the internet needs on from the start; HttpClient, the client shared by a program, over a pool of connections and a policy of the addresses it may reach, HTTPS through the TLS of std, and the forms and parts it sends; HttpClientConnection, the client's side of one connection; Url, HttpHeaders and HttpMethod, which both sides share.
sidebar_position: 20
---

# HTTP

`HttpServer` serves an application of the program, an [`IHttpApplication`](#ihttpapplication): it takes the
connections of its listeners, reads each request, gives it to the application with its answer in an
[`HttpContext`](#httpcontext), and stops in order ([below](#httpserver)). Beneath it,
`HttpConnection` is the server's side of HTTP/1.1 (RFC 9112) on any [`IStream`](./files.md#the-contracts-of-a-stream), a `TcpStream`, a `UnixStream` or a stream of a program's own, written in SG in
`std.http`, inside the module `std`, and a program names its types with no `use` line. There are no callbacks: the program pulls a request, looks at it, and answers it, so the
connection is an ordinary loop in an ordinary task,
and its errors, its time limits and its cancellation are those of every other task.

A request is read where it lies. The method, the target and each header are places in the connection's block,
found once and never copied, so a request costs nothing to read beyond the bytes that came. The block starts at
1 KB and is of 4 KB from the first read that fills it, so that many connections that ask for little hold little. It
grows further as far as a head needs, and by 32 KB for a body, which is read as a stream, while that comes faster than it is
read; a body that comes slowly is waited for with 4 KB. Once the request is
answered it goes back to 4 KB, so a connection that stays open keeps nothing of a large request. A read of a head, or of a body in chunks, is
given 1 KB of room at least, so a body in small chunks does not come in reads of a few bytes. `conn.request()`
lends that view, an `HttpRequest`, until the connection reads again; the compiler holds a program to it.

The module does the parts of HTTP/1.1 that a server gets wrong when each writes them again: it keeps
connections open (1.0 and 1.1, `Connection: close`), answers pipelined requests in order and sends their
answers together, gives a body of `Content-Length` bytes or in chunks as a stream, sends `100 Continue` once the
body is read (and 413 before it is sent, for a body whose length is past the limit), lets go of a body nobody read before the next request, and writes `date` and `content-length`
itself. What is malformed, ambiguous or too large it answers itself, and closes the connection.

```sg
async Result<void, IoError> serve(TcpStream stream) {
    var conn = HttpConnection(stream)
    while try await conn.receiveHeadAsync() {
        var req = conn.request()
        if !(req.method() is Get or Head) {
            try conn.addHeader("allow", "GET, HEAD")
            try await conn.respondAsync(405, "text/plain", "method not allowed".asBytes())
        } else if req.target() == "/hello" {
            var agent = string.fromUtf8(req.header("user-agent") ?? "someone".asBytes()) ?? "someone"
            var text = $"hello, {agent}\n".toString()
            try await conn.respondAsync(200, "text/plain", text.asBytes())
        } else {
            try await conn.respondAsync(404, "text/plain", "not found\n".asBytes())
        }
    }
    try await conn.closeAsync()
    return Ok()
}

// A client in the same program, so that the example ends: it asks twice on one connection.
async Result<void, IoError> main() {
    var listener = try TcpListener.bind("127.0.0.1:0")
    var address = $"127.0.0.1:{listener.port()}".toString()
    var client = try await TcpStream.connectAsync(address)
    var accepted = try await listener.acceptAsync()
    var server = serve(accepted)
    try await client.writeBytesAsync("GET /hello HTTP/1.1\r\nHost: here\r\nUser-Agent: curl\r\n\r\nDELETE /hello HTTP/1.1\r\nHost: here\r\nConnection: close\r\n\r\n".asBytes())
    var got = List<byte>()
    var buffer = byte[4096](0)
    while true {
        var n = try await client.readBytesAsync(ref buffer[..])
        if n == 0 {
            break
        }
        got.addAll(buffer[0..n])
    }
    try await server
    var text = string.fromUtf8(got) ?? ""
    for line in text.split("\r\n") {
        if !line.startsWith("date: ") {
            print(line)
        }
    }
    return Ok()
}
```

```text
HTTP/1.1 200 OK
content-type: text/plain
content-length: 12

hello, curl
HTTP/1.1 405 Method Not Allowed
content-type: text/plain
allow: GET, HEAD
connection: close
content-length: 18

method not allowed
```

(The `date` line each answer has is left out of what is printed, since it changes.) A server takes
connections with a `TaskGroup` and gives each to a function like `serve`, as the [server of
Tasks](./tasks.md) does.

The connection owns the stream it is given, so it is closed as a writer is: `closeAsync` sends the answers
that wait and closes the stream, and says how it went; the compiler holds a program to it. Any `IStream` is
served: a `UnixStream` the same way, and in a test a stream of the program's own that gives the requests
from memory and keeps the answers, with no network. A connection, and the `HttpConnection` that holds it,
goes to another task.

`HttpConnection<S>` is generic in the type of its stream, `where S : IStream`, and the type is found from
the stream given, so it is written only where a connection or a request is named: `ref
HttpConnection<TcpStream> conn`, `read HttpRequest<TcpStream> req`. A read and a write are then calls of
that type, with no table between, which each answer would pay for. A stream chosen when the program runs, behind an `IStream*`,
is served through a struct of the program's own that names `IStream` and passes each call to it.

## `HttpServer`

A server is made of an application and its options, listens at one address or more, and runs until its token is
cancelled or the program is told to stop by `SIGTERM` or Ctrl-C. It listens for those signals once `runAsync`
is called, before it takes a connection; a program that runs its server in a task of its own, called without
`await`, cannot count on that task having begun when the call returns. Each connection is a task of its own, which keeps
one context for all of its requests and runs on a thread with nothing to do, while the listener takes the next; after
16 requests in a row it lets the other tasks of its thread go first, so a client that sends requests faster than it
reads the answers holds no thread from the others. The application is shared by them all and lent `read`, so what it changes as
it serves is `atomic` or `locked`.

```sg
struct Hello : IHttpApplication {
    public async Result<void, IoError> handleAsync(read this, ref HttpContext ctx) {
        if ctx.request.path() != "/hello" {
            return await ctx.response.respondAsync(404, "text/plain", "not found".asBytes())
        }
        var name = ctx.request.query("name") ?? "someone"
        _ = ctx.response.headers.set("cache-control", "no-store")
        return await ctx.response.respondAsync(200, "text/plain", $"hello, {name}\n".toString().asBytes())
    }
}

// A client in the same program, so that the example ends: it asks twice on one connection, then
// stops the server.
async Result<void, IoError> ask(int port, CancellationSource stop) {
    var client = try await TcpStream.connectAsync($"127.0.0.1:{port}".toString())
    try await client.writeBytesAsync("GET /hello?name=Ada HTTP/1.1\r\nHost: here\r\n\r\nGET /bye HTTP/1.1\r\nHost: here\r\nConnection: close\r\n\r\n".asBytes())
    var got = List<byte>()
    var buffer = byte[4096](0)
    while true {
        var n = try await client.readBytesAsync(ref buffer[..])
        if n == 0 {
            break
        }
        got.addAll(buffer[0..n])
    }
    var text = string.fromUtf8(got) ?? ""
    for line in text.split("\r\n") {
        if !line.startsWith("date: ") {
            print(line)
        }
    }
    stop.cancel()
    return Ok()
}

async Result<void, IoError> main() {
    var server = HttpServer(Hello {})
    try server.listen("127.0.0.1:0")
    var stop = CancellationSource()
    var token = stop.token()
    var client = ask(server.ports()[0], stop)
    try await server.runAsync(token)
    return await client
}
```

```text
HTTP/1.1 200 OK
content-type: text/plain
cache-control: no-store
content-length: 11

hello, Ada
HTTP/1.1 404 Not Found
content-type: text/plain
connection: close
content-length: 9

not found
```

| Signature | What it does |
|---|---|
| `HttpServer<A>(A app, HttpServerOptions options = HttpServerOptions {})`, `where A : IHttpApplication` | A server of `app`; it raises the process's limit of open files to the most the system allows (see below); a panic for a time or a rate that is negative, or `maxConnections` below 1 |
| `Result<void, IoError> listen(read this, read string address, ListenOptions options = ListenOptions {})` | Listens for TCP at `host:port`, as [`TcpListener.bind`](./network.md#tcplistener) reads it (`":8080"` for every address); the connections are taken once `runAsync` runs |
| `Result<void, IoError> listenUnix(read this, read string path, ListenOptions options = ListenOptions {})` | Listens at a path of the machine |
| `List<int> ports(read this)` | The ports it listens at for TCP, in the order of `listen`: the one the system chose for port 0 |
| `async Result<void, IoError> runAsync(read this, read CancellationToken token)` | Serves until the token is cancelled, or a signal comes, then stops; a second call is a panic |
| `async void serveConnectionAsync<S>(read this, S stream, ListenOptions options = ListenOptions {})`, `where S : IStream` | Serves a connection the program took itself, a stream in memory or a socket of a kind SG does not have, with the limits and the stop of the server's own, as a listener with `options` serves one: its name, TLS, its versions of HTTP, the [PROXY protocol](#before-http-the-proxy-protocol-and-the-links-of-a-connection), its links and the log of its bytes; ends when the connection ends. Over HTTP/2 such a stream is read and written in turn, where a socket is read while it is written to: its other end must read while it writes, and no time of a write is held against a body. It is not counted against `maxConnections`; a panic for options of TLS that `listen` would refuse |
| `long connectionLimit(read this)` | How many connections the listeners keep open at once |
| `long refusedConnections(read this)` | How many connections were closed with nothing read, past the limit and with none of those open gone for a second |
| `long abortedRequests(read this)` | How many requests had their client close its side of the connection, or break it off, before the answer was whole |
| `long abusiveConnections(read this)` | How many connections of [HTTP/2](#http2) a bound against an attack ended |

The listeners keep as many connections open at once as the process may open files, less 64 for its own files,
its log and its connections to databases: the server raises the soft limit of open files to the hard one when it is
made, as Go does for every program (on macOS to `kern.maxfilesperproc` at most, past which the system refuses).
Windows has no such limit on sockets, and keeps 16384. `maxConnections` sets a number, held to what the system
allows when it is more. Past the limit a connection waits in the listener's queue until one of those open ends, and
is served in its turn. Where none ends for a second, the first in the queue is closed and those behind it with it, so
that their clients hear no and can try elsewhere, and each is counted. In a long queue that moves, a client may wait
longer than a second.

When it is told to stop, the server cancels `ctx.stopping` and goes on taking and serving for `drainDelay`, for a
balancer to send it no more; then its listeners close, a connection that waits for a request is closed,
and a request being served ends as it would, its answer saying `connection: close`. What was sent before then
is served: the listeners first take the connections that wait in their queues, and a connection that waits for a
request is read once more, each until nothing has come for 20 ms. A connection that has not yet said what it
speaks (a PROXY header, a handshake of TLS, the first bytes on a listener of both versions) has a second for it,
so one that sends nothing does not hold the stop. After `shutdownTimeout` the
token `ctx.aborted` of each request left is cancelled, and a second later what is still open is let go: each of
its waits ends with `Cancelled`. A second signal ends the program.

Every request that came whole is given to the application, also when its client has closed by then: one that sends
its request and goes at once, and those it sent behind it on the same connection. Their bodies are read to the end.
On Windows the system lets go of what the server has not read yet when a client breaks its connection off, or when one
that has closed is written to, so that of many requests sent together and left the later ones may not come.

When a client closes its side of the connection while its request is served, or breaks it off, `ctx.aborted` is
cancelled within milliseconds. A program gives it to the calls whose result only that client wants (a query, a call
of another service, `Task.delay(ms, ctx.aborted)`), and each ends at its next wait with `Cancelled`, letting go of
what it held. What is to be done once it was asked for, such as storing an order, is not given it. The server sees
the close of a listener's connection as it happens, also behind the bytes of a next request; for a stream given to
`serveConnectionAsync`, a read or a write that fails tells it.

The answer is written all the same: over HTTP/1.1 a client may close its sending side alone and wait for it. A client
that has gone is found out by a write that fails, mostly the second, which gives the error of the connection
(`ConnectionReset`); nothing is written after it. Over HTTP/2 the end of what a client sends ends the connection, and
its answers go nowhere. `abortedRequests()` counts the requests whose client closed before the answer was whole, also
those of a client that closed its sending side alone and was answered. An application that gives a request up because
`ctx.aborted` was cancelled ends it with `ctx.abort()`: one that returns with no answer is answered 200. A limit that
closes the connection (a body too slow or too large, an answer not taken in) cancels `ctx.aborted` too, and is not
counted; the answer's calls then give `Cancelled`.

An application that returns `Ok` with no answer is answered 200 with no body, with the headers and the cookies it
set, or the status of its [redirect](#redirects), unless a limit closed the connection (a body too slow, answered 408), and one that began an answer and did
not end it has it ended. An error it gives back before an answer is begun is answered 500, with nothing of the error
in the answer, and written in the [log](./log.md) at `Error`, with nothing of the request, but for the `Cancelled` of
a call that ended because the client closed; once an answer is begun,
the connection is cut where it stands, so that the client does not take half an answer for a whole one. A panic
ends the task of its connection alone: the request is answered 500 with `connection: close` when no answer was
begun, as the task unwinds, and the other connections are served on; the program then ends with 1, as it does
after any task of a group panicked.

## `HttpServerOptions`

| Field | Default | What it is |
|---|---|---|
| `HttpOptions connection` | the defaults | The limits of each connection, those of [`HttpOptions`](#httpoptions) |
| `int drainDelay` | 0 | Milliseconds the server goes on taking and serving once told to stop |
| `int shutdownTimeout` | 25000 | Milliseconds the requests being served are given to end once the listeners close |
| `bool stopOnSignals` | `true` | Whether `SIGTERM` and Ctrl-C stop it, as well as its token |
| `long? maxConnections` | `null` | The most connections the listeners keep open at once, one past it waiting for a place (see above); `null` for what the system allows |

## `ListenOptions`

| Field | Default | What it is |
|---|---|---|
| `string name` | the address or the path | The listener's name, as `ctx.connection.listener()` gives it |
| `TlsServerOptions? tls` | `null` | The certificates and protocols of [TLS](./tls.md#the-servers-side): the listener speaks [HTTPS](#https) |
| `HttpProtocols? protocols` | `null` | The versions of HTTP the listener speaks: `null` for both over TLS, chosen by ALPN, and HTTP/1.1 alone without it ([HTTP/2](#http2)) |
| `bool proxyProtocol` | `false` | Each connection starts with the header of the [PROXY protocol](#before-http-the-proxy-protocol-and-the-links-of-a-connection), versions 1 and 2, which names the client |
| `bool logBytes` | `false` | Each read and write of a connection written in the log at the level of debugging, after TLS |
| `List<IConnectionMiddleware*> links` | empty | The [links of each connection](#before-http-the-proxy-protocol-and-the-links-of-a-connection), in the order they run |

| Signature | What it does |
|---|---|
| `void use(ref this, IConnectionMiddleware* link)` | Adds a link after those added before it |

## HTTPS

A listener whose options name `tls` speaks TLS 1.3, or 1.2 as its `lowest` allows, before HTTP: each connection's handshake runs in its own task,
within 10 seconds and within one once the server stops, and the time of its head is counted after it. Options with
no certificate and no [source of them](./tls.md#a-certificate-as-its-name-is-asked-for) are `InvalidInput` from `listen`; what
a source fails with is written in the log. The protocols of ALPN are those `protocols` allows when the options name none, `h2` before
`http/1.1`, so that a client that offers both speaks [HTTP/2](#http2); a client that offers protocols and none of
them is refused, and options that name a protocol of HTTP `protocols` leaves out are `InvalidInput` from `listen`. A
client that speaks HTTP to the port is sent an alert. One that [comes back by a ticket](./tls.md#coming-back-by-a-ticket) is
answered without a certificate; where several machines answer for one name, they are given the same
[`ticketSecret`](./tls.md#several-machines-with-one-name). The
application reads what was agreed from `ctx.connection.tls()`, and the server ends each connection with its
`CloseNotify`.

```sg
struct Hello : IHttpApplication {
    public async Result<void, IoError> handleAsync(read this, ref HttpContext ctx) {
        string said = "plain HTTP"
        match read ctx.connection.tls() {
            null => {}
            var tls => said = $"{tls.version()}, the name {tls.serverName() ?? "none"}".toString()
        }
        return await ctx.response.respondAsync(200, "text/plain", $"hello over {said}\n".toString().asBytes())
    }
}

async Result<void, IoError> main() {
    // Read again when they change, so a renewed certificate is taken while the server runs.
    var files = match await TlsCertificateFiles.openAsync("chain.pem", "key.pem") {
        Ok(opened) => opened
        Error(e) => {
            print($"the certificate: {e}")
            return Ok()
        }
    }
    var server = HttpServer(Hello {})
    try server.listen(":8443", ListenOptions { tls = TlsServerOptions { source = new files } })
    try server.listen(":8080")
    return await server.runAsync(CancellationToken.None)
}
```

Given `chain.pem` and `key.pem` for `localhost`, `curl https://localhost:8443/` reads
`hello over Tls13, the name localhost`, and `curl http://localhost:8080/` reads `hello over plain HTTP`. A tool that
renews the two files needs no restart of the server ([certificates that are
renewed](./tls.md#certificates-that-are-renewed)).

## HTTP/2

A listener over HTTPS speaks HTTP/2 as well as HTTP/1.1: TLS offers `h2` first, and the client chooses. Without TLS
it speaks HTTP/1.1 unless `ListenOptions.protocols` says otherwise: `HttpProtocols.Http2` alone speaks HTTP/2 to a
client that knows it does (by prior knowledge, as gRPC without TLS and `curl --http2-prior-knowledge` do), and
`Http1 | Http2` tells the two apart by the 24 bytes a client of HTTP/2 sends first. A request to upgrade
(`Upgrade: h2c`, which RFC 9113 retired) is answered in HTTP/1.1.

```sg nocheck
struct Hello : IHttpApplication {
    public async Result<void, IoError> handleAsync(read this, ref HttpContext ctx) {
        var said = $"hello over HTTP/{ctx.request.majorVersion()}\n".toString()
        return await ctx.response.respondAsync(200, "text/plain", said.asBytes())
    }
}

async Result<void, IoError> main() {
    var server = HttpServer(Hello {})
    // HTTP/1.1 and HTTP/2, told apart by the first bytes.
    try server.listen(":8080", ListenOptions { protocols = HttpProtocols.Http1 | HttpProtocols.Http2 })
    // HTTP/2 alone, by prior knowledge.
    try server.listen(":8081", ListenOptions { protocols = HttpProtocols.Http2 })
    return await server.runAsync(CancellationToken.None)
}
```

`curl --http2-prior-knowledge http://localhost:8080/` reads `hello over HTTP/2`, and `curl http://localhost:8080/`
reads `hello over HTTP/1`; port 8081 answers the first and not the second.

The application is the one of HTTP/1.1: each stream is a request, served as a task of its own with its own
`HttpContext`, and its limits, its forms, its errors and its panics go as they go over HTTP/1.1. The
streams of a connection are answered at once, those with something to write taking turns: there is no order of
priority, and the header `priority` and the frame `PRIORITY` are read and passed over. A body comes within windows
that follow the reading: a connection may send `connectionWindow` bytes the program has not read, a stream
`streamWindow`, and each is opened again as the program reads. An answer is sent no faster than the client's
windows let it, and `minAnswerRate` is held to for the time they are shut: a stream whose own window stays shut is
reset, and a connection whose window stays shut, or that takes in nothing of what is sent to it, is closed. An answer
that waits for the others of its connection is held to no rate. `minBodyRate` is held to by all that a connection
brings of its bodies, for a client may send them one behind the other, and not while less than half of
`connectionWindow` is open, for then it waits for the program to read.

`ctx.response.trailers` go after the body of any answer over HTTP/2, as gRPC sends its status; over HTTP/1.1 only
in an answer in chunks to a request that said `te: trailers`. `ctx.response.supportsTrailers()` tells which.

Each bound against what an attacker sends ends the connection with `ENHANCE_YOUR_CALM`, and is counted in
`ctx.server.abusiveConnections()`; the bounds are fixed, the sizes in [`Http2Options`](#http2options):

| Attack | Bound |
|---|---|
| Streams at once | `maxStreams`; more are refused (`REFUSED_STREAM`), a stream reset counts until its request ends. Refused as well is a stream opened while the answers of `maxStreams` others that ended wait to be sent, which a client that keeps to the bound never meets |
| Streams opened and reset (Rapid Reset) | More resets in 10 s than `maxStreams` and 2 for each answer sent whole; a stream reset once its whole answer went counts as answered |
| Headers continued without end (`CONTINUATION`) | Twice `maxHeadBytes` and 1 KB, checked at each frame, in 8 frames and one more for each 16 KB of that |
| A head of few bytes that decodes to many | What is over `maxHeadBytes` or `maxHeaders` is kept no more and only gone through, for the table of headers that the next requests share; past as much again as `maxHeadBytes` of it the connection ends |
| Frames that bring no request (`PING`, `SETTINGS`, `WINDOW_UPDATE`, `PRIORITY`, `GOAWAY`, empty `DATA`, and, for a stream that has ended, `HEADERS`, `RST_STREAM` and `DATA` of less than 1 KB) | More than 1,000 in 10 s, and more than the requests, the KB of bodies sent, and 3 for each frame of a body that the client's windows did not cut short |
| Frames the server answers (`PING`, `SETTINGS`, a stream refused), from a client that does not read the answers | 64 KB of those answers that wait to be sent |

When the server stops it sends a `GOAWAY` that takes no new stream and a `PING` behind it, then, once the `PING`
comes back or a second has passed, a `GOAWAY` that names the last stream it answers; the streams up to it are
answered within `shutdownTimeout`, those a client opened before it had read the first `GOAWAY` among them. A
connection with no stream open is closed after `idleTimeout`. After its last `GOAWAY`, also one that says what the
client did wrong, the server waits until the client closes, for 2 s at most, so that one far away reads it before the
connection is gone. Meanwhile it reads what the client still sends, as much as its windows let it send and 96 KB more,
and no more than that of one that sends on. A client with no stream open that did not answer the `PING` is not
waited for.

## Before HTTP: the PROXY protocol and the links of a connection

A server behind a balancer of TCP (AWS's network balancer, HAProxy, nginx's `stream`) sees the balancer as its
client. With `proxyProtocol` the balancer writes, before anything else, a header that names the client, and
`ctx.connection.remote()` gives it: version 1, a line of text (`PROXY TCP4 203.0.113.7 10.0.0.1 40000 443`), or
version 2, of bytes. Turn it on only on a listener that nothing but the balancer reaches, since anyone who reaches it
could say they are anyone. A connection without a header, or with one that does not read, is closed with no answer,
and so is one whose header does not end within `headTimeout`. `LOCAL`, the balancer's own check of health,
`UNKNOWN`, and a family other than TCP over IPv4 or IPv6 keep the addresses of the socket; what version 2 carries
after the addresses (its TLVs) is passed over. The header comes before TLS, as balancers send it.

A link of a connection runs once for each connection, never for each request, as Kestrel's middleware of a
connection: it is given the connection and the rest of the chain, and the connection is served when it awaits the
rest, which returns when the connection ends. A link that returns without the rest refuses the connection, which
closes with no answer and costs no handshake of TLS:

```sg nocheck
struct OnlyInside : IConnectionMiddleware {
    public async Result<void, IoError> invokeAsync(read this, ref ConnectionContext conn, read ConnectionNext next) {
        var remote = conn.remote()
        if remote is null || !remote.host().startsWith("10.") {
            return Ok()
        }
        return await next.runAsync(ref conn)
    }
}

async Result<void, IoError> main() {
    var server = HttpServer(Hello {})
    var options = ListenOptions { proxyProtocol = true }
    options.use(new OnlyInside {})
    try server.listen(":8080", options)
    return await server.runAsync(CancellationToken.None)
}
```

The order on a connection is the PROXY header, the links in the order `use` added them, TLS, the log of the bytes,
and HTTP. A link is one value for every connection of its listener, lent `read`: what it keeps between connections
is `atomic` or `locked`. An error it gives back is written in the log, and the connection closes. With `logBytes`
each read and write of a connection is a line of the log at the level of debugging, as text when it is UTF-8 and in
hex when it is not, after TLS, so that what a client really sent is seen: with its passwords and cookies, so for
development only.

## `IConnectionMiddleware`

`public interface IConnectionMiddleware : ISendable { async Result<void, IoError> invokeAsync(read this, ref
ConnectionContext conn, read ConnectionNext next) }`: a link of the chain of a connection.

## `ConnectionContext`

| Signature | What it does |
|---|---|
| `long id(read this)` | The number of the connection, the one `ctx.connection.id()` gives its requests |
| `read string listener(read this)` | The listener's name |
| `SocketAddress? remote(read this)`, `SocketAddress? local(read this)` | The addresses of the client and of the server, as the PROXY header gave them or as the socket has them; `null` for a connection of a socket of the machine or of `serveConnectionAsync` |
| `CancellationToken aborted` | A field: cancelled when the client closes its side of the connection, `abort` is called, or the stop's time has run out |
| `void abort(ref this)` | Closes the connection; its requests being served see `ctx.aborted` cancelled |

## `ConnectionNext`

| Signature | What it does |
|---|---|
| `async Result<void, IoError> runAsync(read this, ref ConnectionContext conn)` | Runs the next link, or serves the connection after the last; returns when the connection ends |

## `IHttpApplication`

`public interface IHttpApplication : ISendable { async Result<void, IoError> handleAsync(read this, ref HttpContext
ctx) }`: what a server serves. It is given each request with its answer, and answers it through `ctx.response`.

A framework, a router and middleware are not in `std`: each is an `IHttpApplication` of a package or of the
program. A link of the chain of a request is one that holds the next and calls it, before the rest runs, after it,
or in its place:

```sg
// Answers 401 to a request with no key, and hands the others to what it holds.
struct Keyed<N> : IHttpApplication where N : IHttpApplication {
    N next

    public async Result<void, IoError> handleAsync(read this, ref HttpContext ctx) {
        if ctx.request.header("x-key") is null {
            return await ctx.response.respondAsync(401, "text/plain", "a key, please\n".asBytes())
        }
        ctx.items.set("caller", "a client with a key")
        return await this.next.handleAsync(ref ctx)
    }
}

struct Hello : IHttpApplication {
    public async Result<void, IoError> handleAsync(read this, ref HttpContext ctx) {
        var caller = ctx.items.get<string>("caller") ?? "nobody"
        return await ctx.response.respondAsync(200, "text/plain", $"hello, {caller}\n".toString().asBytes())
    }
}

// A client in the same program, so that the example ends: it asks without a key and with one, then
// stops the server.
async Result<void, IoError> ask(int port, CancellationSource stop) {
    var client = try await TcpStream.connectAsync($"127.0.0.1:{port}".toString())
    try await client.writeBytesAsync("GET / HTTP/1.1\r\nHost: here\r\n\r\nGET / HTTP/1.1\r\nHost: here\r\nX-Key: 7\r\nConnection: close\r\n\r\n".asBytes())
    var got = List<byte>()
    var buffer = byte[4096](0)
    while true {
        var n = try await client.readBytesAsync(ref buffer[..])
        if n == 0 {
            break
        }
        got.addAll(buffer[0..n])
    }
    var text = string.fromUtf8(got) ?? ""
    for line in text.split("\n") {
        var bare = line.trim()
        if bare.startsWith("HTTP/") || bare.startsWith("hello") || bare.startsWith("a key") {
            print(bare)
        }
    }
    stop.cancel()
    return Ok()
}

async Result<void, IoError> main() {
    var server = HttpServer(Keyed { next = Hello {} })
    try server.listen("127.0.0.1:0")
    var stop = CancellationSource()
    var token = stop.token()
    var client = ask(server.ports()[0], stop)
    try await server.runAsync(token)
    return await client
}
```

```text
HTTP/1.1 401 Unauthorized
a key, please
HTTP/1.1 200 OK
hello, a client with a key
```

## What a link writes

A link of a package writes no field of the server's: what one needs is public, and `std`'s own goes through the
same calls. It writes the client of the request with `ctx.connection.setRemote`, its scheme, host, path base and
path with `ctx.request.setScheme`, `setHost`, `setPathBase` and `setPath`, and gives the answer a filter with
`ctx.response.addFilter`. What it writes is the request's alone: the next request of the connection finds the
connection's own again, and `ctx.connection.peer()` stays the other end of the socket, so that a link of
forwarded headers knows the proxy it takes them from.

```sg
// The text of the request's header named `name`; `null` when there is none.
string? said(read HttpServerRequest request, read string name) {
    var value = request.header(name) ?? return null
    return (string.fromUtf8(value) ?? "").clone()
}

// Takes the client and the scheme the proxy on this machine names, and gives every answer a filter.
struct FromProxy<N> : IHttpApplication where N : IHttpApplication {
    N next

    public async Result<void, IoError> handleAsync(read this, ref HttpContext ctx) {
        var peer = ctx.connection.peer()
        if peer is not null && peer.host() == "127.0.0.1" {
            var scheme = said(ctx.request, "x-forwarded-proto")
            if scheme is not null && (scheme == "https" || scheme == "http") {
                ctx.request.setScheme(scheme)
            }
            var client = said(ctx.request, "x-forwarded-for")
            if client is not null {
                if SocketAddress.parse($"{client}:0".toString()) is Ok(address) {
                    ctx.connection.setRemote(address)
                }
            }
        }
        ctx.response.addFilter(new Via {})
        return await this.next.handleAsync(ref ctx)
    }
}

// Adds a header to the answer as it begins, and lets its body through.
struct Via : IAnswerFilter {
    public void starting(ref this, ref AnswerHead head) {
        _ = head.headers.add("x-via", "a link")
    }

    public async Result<void, IoError> writeAsync(ref this, read byte[] part, ref IAnswerSink to) {
        return await to.writeAsync(part)
    }

    public async Result<void, IoError> flushAsync(ref this, ref IAnswerSink to) {
        return Ok()
    }

    public async Result<void, IoError> endAsync(ref this, ref IAnswerSink to) {
        return Ok()
    }
}

struct Hello : IHttpApplication {
    public async Result<void, IoError> handleAsync(read this, ref HttpContext ctx) {
        var remote = ctx.connection.remote()
        var client = remote is not null ? remote.host() : "?"
        return await ctx.response.respondAsync(200, "text/plain", $"{ctx.request.scheme()} from {client}\n".toString().asBytes())
    }
}

// Two requests on one connection, the first through the proxy's headers: the second finds the
// connection's own scheme and client again.
async Result<void, IoError> ask(int port, CancellationSource stop) {
    var client = try await TcpStream.connectAsync($"127.0.0.1:{port}".toString())
    try await client.writeBytesAsync("GET / HTTP/1.1\r\nHost: here\r\nX-Forwarded-Proto: https\r\nX-Forwarded-For: 203.0.113.7\r\n\r\nGET / HTTP/1.1\r\nHost: here\r\nConnection: close\r\n\r\n".asBytes())
    var got = List<byte>()
    var buffer = byte[4096](0)
    while true {
        var n = try await client.readBytesAsync(ref buffer[..])
        if n == 0 {
            break
        }
        got.addAll(buffer[0..n])
    }
    for line in (string.fromUtf8(got) ?? "").split("\n") {
        var bare = line.trim()
        if bare.startsWith("x-via") || bare.contains(" from ") {
            print(bare)
        }
    }
    stop.cancel()
    return Ok()
}

async Result<void, IoError> main() {
    var server = HttpServer(FromProxy { next = Hello {} })
    try server.listen("127.0.0.1:0")
    var stop = CancellationSource()
    var token = stop.token()
    var client = ask(server.ports()[0], stop)
    try await server.runAsync(token)
    return await client
}
```

```text
x-via: a link
https from 203.0.113.7
x-via: a link
http from 127.0.0.1
```

## `HttpContext`

A request and its answer, with the connection and two tokens. Its parts are fields, so a program reads the request
and writes the answer at once; a program does not make one, the server gives it.

| Field | What it is |
|---|---|
| `HttpServerRequest request` | The request, where it lies in the block of the connection |
| `HttpServerResponse response` | The answer |
| `HttpConnectionInfo connection` | The connection the request came on |
| `HttpServerCounters server` | What the server counts, as [`HttpServer`](#httpserver) gives it: an application answers its own `/stats` with it |
| `CancellationToken aborted` | Cancelled when no one may be waiting for the answer any longer: its client [closed its side of the connection](#httpserver), a limit closed it, or the server stopped and its time ran out. A link may put here a token it cancels sooner, made with `CancellationSource.linked(ctx.aborted)`, as a link of timeouts does; each request starts with the server's own |
| `CancellationToken stopping` | Cancelled when the server begins to stop: an answer that goes on for as long as its client stays ends then |
| `TraceId traceId` | The [trace](#traceid) of the request: the client's `traceparent` when it is in the form of version `00`, else a new one |
| `Items items` | [What the request carries](#the-items-of-a-request) from one part of the program to another, each value under a key: empty when the request comes, let go when it has been served |

| Signature | What it does |
|---|---|
| `void abort(ref this)` | Cuts the connection on purpose, for a client that sends what the program will not read on: `aborted` is cancelled, nothing more is read or sent, and the request is not answered; an answer begun is cut. Also for a request the program gives up because `aborted` was cancelled. Over HTTP/1.1 the connection closes once the application returns; over HTTP/2 its stream alone is reset at once, with `INTERNAL_ERROR`. Not counted in `abortedRequests()` |

## `HttpServerRequest`

As [`HttpRequest`](#httprequest): `method()`, `target()`, `minorVersion()`, `header(name)`,
`headerCount()`, `headerName(i)`, `headerValue(i)`, `hasBody()`, read where they lie; and:

| Signature | What it does |
|---|---|
| `read string host(read this)` | The host the request is for, with its port when it has one, as written: that of the target when it is a whole URL, of `:authority` over HTTP/2, else of `Host`; empty for HTTP/1.0 without one. The one a link [wrote](#what-a-link-writes), once one did |
| `read string scheme(read this)` | `https` over TLS, else `http`; the one a link wrote, once one did |
| `read string pathBase(read this)` | The part of the path in front of `path()` that the program is served under, decoded as `path()` is, as a link wrote it: the prefix a proxy took off, or the segments a link moved out of the path; empty when none was. `std` writes no link with it: it is where the links of packages that write it and those that read it meet |
| `read string? contentType(read this)` | The type of the body as its `content-type` says it, parameters included; `null` with none |
| `long? contentLength(read this)` | The length of the body as its `content-length` says it; `null` with none, as for a body in chunks |
| `bool accepts(read this, read string mediaType)` | Whether the request's `Accept` takes `mediaType`: with no `Accept`, every type; else the range that names it most nearly decides (`type/sub`, then `type/*`, then `*/*`), and a weight of 0 refuses it. Parameters of a range other than `q` are not looked at |
| `yield HttpWeighed weighed(read this, read string name)` | The items of the lists of every header named `name` (`accept-language`), in the order written, each with its [weight](#httpweighed); an item whose weight does not read is left out. Nothing is sorted or kept |
| `int majorVersion(read this)` | 2 for a stream of [HTTP/2](#http2), 1 otherwise; `minorVersion()` is 0 over HTTP/2 |
| `read string path(read this)` | The path, its escapes decoded but `%2F`, which stays, so that a decoded `/` never makes two segments of one; as written when it decodes to what is not UTF-8; `/` for a whole URL with no path, empty for `*`. The one a link wrote, once one did; `target()` and the query stay as the client wrote them |
| `string? query(read this, read string name)` | The value of the first `name=value` of the query with that name, both decoded, `+` a space; `null` when there is none. A name is found whatever the case of its letters of ASCII, as ASP.NET Core finds it: `query("page")` reads `?Page=2` |
| `yield string queryAll(read this, read string name)` | Every value of the query with that name, decoded, in the order written: `for tag in ctx.request.queryAll("tag")` gives `a`, then `b c`, of `?tag=a&page=2&tag=b%20c`. A pair with no `=` has an empty value |
| `string? cookie(read this, read string name)` | The value of the [cookie](#cookies) with that name, its escapes decoded (`%41` an `A`; a `+` stays); `null` when there is none. A name is found whatever the case of its letters of ASCII, and of several of one name the last is taken, as ASP.NET Core reads them |
| `HttpBodyReader bodyReader(ref this)` | The body as a stream, lent from the request, of any length up to its limit: the one way a body is read, as in Kestrel. A program that wants the whole body reads it into a list of its own. A panic once a byte of the body was read, unless it is [kept](#a-body-read-more-than-once) |
| `void keepBody(ref this, long most = 1048576)` | Keeps the body in memory as it is read, `most` bytes at most, so that it is [read more than once](#a-body-read-more-than-once). A panic once a byte of a body that is not kept was read, and for a `most` below 0 |
| `async Result<T, JsonError> readJsonAsync<T>(ref this, JsonOptions options = JsonOptions {}) where T : IDecodable, ISendable` | Reads the body as the JSON of one `T`, through `Json.decodeFromAsync` over `bodyReader()`, so that only the value is held, `options.maxBytes` (1 MiB unless said) bounding it. An error of the stream is `JsonErrorKind.Read`, and closes the connection as a read of `bodyReader()` does; a text that is not JSON, or not a `T`, is the error `Json.decodeBytes` gives, for the program to answer. The type the request says is not looked at |
| `void setMaxBodyBytes(ref this, long? bytes)` | Sets the most bytes of this request's body in place of `maxBodyBytes`, as an application that takes uploads does; `null` for no limit, the rate still held. A panic once the body is read |
| `async Result<bool, IoError> receiveFormAsync(ref this, HttpFormOptions options = HttpFormOptions {})` | Reads the body as a form of `application/x-www-form-urlencoded`, as a stream into a block of the form's own, `maxTextBytes` at most, and decodes it there: `true` when it is read; `false` when it was answered 415 (another type, or a charset other than UTF-8), 413 (past the body's limit or one of `options`) or 400 (a name or a value that is not UTF-8, or chunks that break HTTP), or the client went or a rate ran out, each of which closes the connection and cancels `ctx.aborted`. A request without a body or a type has an empty form; a type it gives must be a form's without a body too. A panic once the body was read otherwise, unless it is kept |
| `HttpForm form(read this)` | The form `receiveFormAsync` read, lent from the request; a panic before |
| `HttpMultipartReader multipartReader(ref this, HttpFormOptions options = HttpFormOptions {})` | The body as `multipart/form-data`, a stream of parts lent from the request; a panic once the body was read otherwise, unless it is kept |
| `void setScheme(ref this, read string scheme)` | Writes the scheme of this request over the connection's, as a link behind a proxy that ends TLS does: `http` or `https`, else a panic |
| `Result<void, HttpHeaderError> setHost(ref this, read string host)` | Writes the host of this request over its own, as a link does with the host a proxy named. `InvalidHost`, and nothing written, for one the head of a request would not carry: a name, an address of v4, or one of v6 in `[` and `]`, with a port or without |
| `Result<void, HttpHeaderError> setPathBase(ref this, read string base)` | Writes the path base, decoded: `/shop` or `/eu/shop`, with no `/` at its end, no segment empty, `.` or `..`, and no `?`, `#`, `%` or byte below a space; empty for none. `InvalidPath`, and nothing written, for anything else |
| `Result<void, HttpHeaderError> setPath(ref this, read string path)` | Writes the path of this request over its own, decoded as `path()` gives it, as a link that rewrites a path does, or one that moves its first segments into the path base. `InvalidPath`, and nothing written, for one that does not start with `/` |

What the four `set` methods write is let go of as the next request of the connection comes.

```sg
struct Negotiating : IHttpApplication {
    public async Result<void, IoError> handleAsync(read this, ref HttpContext ctx) {
        var languages = ""
        for item in ctx.request.weighed("accept-language") {
            languages.write($"{item.value}={item.weight} ")
        }
        var json = ctx.request.accepts("application/json")
        print($"{ctx.request.scheme()}://{ctx.request.host()} json {json} {languages}trace {ctx.traceId}")
        return await ctx.response.respondAsync(200, "text/plain", "seen".asBytes())
    }
}

async Result<void, IoError> ask(int port, CancellationSource stop) {
    var client = try await TcpStream.connectAsync($"127.0.0.1:{port}".toString())
    try await client.writeBytesAsync("GET / HTTP/1.1\r\nHost: shop.example\r\nAccept: text/*, application/json;q=0\r\nAccept-Language: tr, en;q=0.5\r\ntraceparent: 00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01\r\nConnection: close\r\n\r\n".asBytes())
    var buffer = byte[4096](0)
    while try await client.readBytesAsync(ref buffer[..]) > 0 {
    }
    stop.cancel()
    return Ok()
}

async Result<void, IoError> main() {
    var server = HttpServer(Negotiating {}, HttpServerOptions { stopOnSignals = false })
    try server.listen("127.0.0.1:0")
    var stop = CancellationSource()
    var token = stop.token()
    var client = ask(server.ports()[0], stop)
    try await server.runAsync(token)
    try await client
    return Ok()
}
```

It prints `http://shop.example json false tr=1000 en=500 trace 4bf92f3577b34da6a3ce929d0e0e4736`.

A body comes as the client sends it, through a buffer of the program's, so a body of any size takes no more memory
than the buffer; the block of the connection is not grown for it. Its reads are held to `minBodyRate` and to no time
of their own, so an upload of a gigabyte at 10 MB a second is not cut however long it takes.
The answer may be begun before it and written between two reads, and `ctx.aborted` given to each read, beside the
reader:

```sg
struct Echo : IHttpApplication {
    public async Result<void, IoError> handleAsync(read this, ref HttpContext ctx) {
        ctx.request.setMaxBodyBytes(1073741824)
        try await ctx.response.beginAsync(200, "application/octet-stream")
        var body = ctx.request.bodyReader()
        var buffer = byte[16384](0)
        while true {
            var n = try await body.readBytesAsync(ref buffer[..], ctx.aborted)
            if n == 0 {
                break
            }
            try await ctx.response.writeAsync(buffer[0..n])
        }
        return await ctx.response.endAsync()
    }
}

// A client that sends a body and reads what comes back, so that the example ends.
async Result<void, IoError> ask(int port, CancellationSource stop) {
    var client = try await TcpStream.connectAsync($"127.0.0.1:{port}".toString())
    try await client.writeBytesAsync("POST /echo HTTP/1.1\r\nHost: here\r\nConnection: close\r\nContent-Length: 5\r\n\r\nhello".asBytes())
    var got = List<byte>()
    var buffer = byte[4096](0)
    while true {
        var n = try await client.readBytesAsync(ref buffer[..])
        if n == 0 {
            break
        }
        got.addAll(buffer[0..n])
    }
    var text = string.fromUtf8(got[..]) ?? ""
    print(text.endsWith("5\r\nhello\r\n0\r\n\r\n"))
    stop.cancel()
    return Ok()
}

async Result<void, IoError> main() {
    var server = HttpServer(Echo {}, HttpServerOptions { stopOnSignals = false })
    try server.listen("127.0.0.1:0")
    var stop = CancellationSource()
    var token = stop.token()
    var client = ask(server.ports()[0], stop)
    try await server.runAsync(token)
    try await client
    return Ok()
}
```

A body past its limit gives `IoError.TooLong` and is answered 413 when no answer has begun; chunks that break HTTP
give `InvalidData` and 400; a body slower than its rate gives `Cancelled` and is answered 408 when no answer has begun, as Kestrel answers it; and a client that closed before its end
`ConnectionReset`. Each closes the connection and cancels `ctx.aborted`, and the answer then writes nothing. The
first read sends `100 Continue` when the client waits for it and no answer has begun; a body whose `content-length`
is past the limit is answered 413 instead, before the client sends it, as Kestrel answers it. What a request did not read
of its body is read and let go of before the next request on the connection, held to the rate; a body with no limit
is let go of part by part, as it comes, not gathered in memory. When the connection closes after the answer instead,
its sending side is closed first, so that the client reads the end of the answer, and what comes of the body is read
and let go of, however much it is, until the client closes or 2 s have passed, so that the reset of a socket
closed on bytes not read does not take the answer from the client. The head stays
where it lies, so `path()` and the headers are read after the body too. `readJsonAsync<T>()` reads JSON from it:

```sg
struct Point : IDecodable {
    int x
    int y
}

struct Sum : IHttpApplication {
    public async Result<void, IoError> handleAsync(read this, ref HttpContext ctx) {
        match await ctx.request.readJsonAsync<Point>() {
            Ok(p) => return await ctx.response.respondAsync(200, "text/plain", $"{p.x + p.y}".toString().asBytes())
            Error(e) => {
                if e.kind is Read(_) {
                    // The connection is closed: too large, too slow, or its client went.
                    return Ok()
                }
                return await ctx.response.respondAsync(400, "text/plain", $"{e}".toString().asBytes())
            }
        }
    }
}

// A client that sends a point and reads the sum, so that the example ends.
async Result<void, IoError> ask(int port, CancellationSource stop) {
    var client = try await TcpStream.connectAsync($"127.0.0.1:{port}".toString())
    try await client.writeBytesAsync("POST /sum HTTP/1.1\r\nHost: here\r\nConnection: close\r\nContent-Length: 16\r\n\r\n{\"x\": 2, \"y\": 3}".asBytes())
    var got = List<byte>()
    var buffer = byte[4096](0)
    while true {
        var n = try await client.readBytesAsync(ref buffer[..])
        if n == 0 {
            break
        }
        got.addAll(buffer[0..n])
    }
    var text = string.fromUtf8(got[..]) ?? ""
    print(text.endsWith("\r\n\r\n5"))
    stop.cancel()
    return Ok()
}

async Result<void, IoError> main() {
    var server = HttpServer(Sum {}, HttpServerOptions { stopOnSignals = false })
    try server.listen("127.0.0.1:0")
    var stop = CancellationSource()
    var token = stop.token()
    var client = ask(server.ports()[0], stop)
    try await server.runAsync(token)
    try await client
    return Ok()
}
```

```text
true
```

## `TraceId`

`public struct TraceId : ICopyable, IEquatable, IHashable, IFormattable`: the identifier of W3C's trace context,
sixteen bytes, written as 32 hex digits in small letters (`4bf92f3577b34da6a3ce929d0e0e4736`), never all zero. The
server gives each request one, `ctx.traceId`: that of the client's `traceparent` when the request has exactly one
and it is in the form of version `00` (55 bytes, small letters, neither identifier all zero), as .NET and
OpenTelemetry take it from any client; else a new one, from a fast generator, since it decides nothing.

## `HttpWeighed`

An item of a list of RFC 9110 with its weight, as [`weighed`](#httpserverrequest) gives it, lent from the request:

| Field | What it is |
|---|---|
| `read string value` | The item as written, without its parameters (`gzip`, `text/html`, `tr-TR`) |
| `int weight` | Its `q` in thousandths, 0 to 1000; 1000 when it has none |

## `HttpBodyReader`

`IAsyncReader`: `async Result<nint, IoError> readBytesAsync(ref this, ref byte[] buffer, read CancellationToken
token = None)` reads bytes of the body into `buffer`, at least one while there are more, and 0 at its end;
`long? remainingBytes(read this)` is how many are still to come, `null` for a body in chunks before its end; and
`Result<long, IoError> seek(ref this, SeekFrom to)` goes to a place in a body that is
[kept](#a-body-read-more-than-once), and is `NotSeekable` in one that is not.
`ctx.request.bodyReader()` gives one, lent from the request.

### A body read more than once

The bytes of a body are gone once they were read: the connection holds none of them. A link that reads the body
before the endpoint does, to check its signature, to log it or to send it on, says `ctx.request.keepBody()` first.
What is read from then on stays in memory, and every `bodyReader()`, `readJsonAsync`, `receiveFormAsync` and
`multipartReader` begins at the start of the body, as with `EnableBuffering` of ASP.NET Core:

```sg
struct Order : IDecodable {
    string item
    int count
}

// Lets through only the requests whose body was signed with the key both sides have, as a payment service
// signs the calls it makes.
struct Signed<N> : IHttpApplication where N : IHttpApplication {
    N next
    string key

    public async Result<void, IoError> handleAsync(read this, ref HttpContext ctx) {
        ctx.request.keepBody()
        var body = ctx.request.bodyReader()
        var all = List<byte>()
        var buffer = byte[4096](0)
        while true {
            var n = try await body.readBytesAsync(ref buffer[..], ctx.aborted)
            if n == 0 {
                break
            }
            all.addAll(buffer[..n])
        }
        var tag = Hex.encode(Hmac.sha256(this.key.asBytes(), all[..])[..])
        if !Bytes.equalInConstantTime(tag.asBytes(), ctx.request.header("x-signature") ?? "".asBytes()) {
            return await ctx.response.respondAsync(401, "text/plain", "not signed".asBytes())
        }
        return await this.next.handleAsync(ref ctx)
    }
}

struct Orders : IHttpApplication {
    public async Result<void, IoError> handleAsync(read this, ref HttpContext ctx) {
        match await ctx.request.readJsonAsync<Order>() {
            Ok(order) => return await ctx.response.respondAsync(200, "text/plain", $"{order.count} of {order.item}".toString().asBytes())
            Error(e) => return await ctx.response.respondAsync(400, "text/plain", $"{e}".toString().asBytes())
        }
    }
}

async void ask(int port, CancellationSource stop) {
    var api = HttpClient(HttpClientOptions { addresses = AddressPolicy.Any })
    var order = "{\"item\": \"pen\", \"count\": 3}".asBytes()
    for key in (List<string> { "the key", "another" }) {
        var request = HttpRequestMessage(HttpMethod.Post, Url.parse($"http://127.0.0.1:{port}/orders".toString()) ?? panic("not an address"))
        _ = request.headers.set("x-signature", Hex.encode(Hmac.sha256(key.asBytes(), order)[..]))
        var bytes = List<byte>()
        bytes.addAll(order)
        request.body = HttpBody.Bytes(bytes)
        match await api.sendAsync(request, CancellationToken.None) {
            Ok(answer) => print($"{answer.status()} {await answer.readAllTextAsync(CancellationToken.None) ?? "?"}")
            Error(e) => print($"{e}")
        }
    }
    stop.cancel()
}

async Result<void, IoError> main() {
    var app = Signed { next = Orders {}, key = "the key" }
    var server = HttpServer(app, HttpServerOptions { stopOnSignals = false })
    try server.listen("127.0.0.1:0")
    var stop = CancellationSource()
    var token = stop.token()
    var client = ask(server.ports()[0], stop)
    try await server.runAsync(token)
    await client
    return Ok()
}
```

```text
200 3 of pen
401 not signed
```

- **How much.** 1 MB, or the `most` that is given. A longer body is one past its limit: `IoError.TooLong`, answered
  413, by its `content-length` before the client sends it. Nothing is written to a file. The limit of the body holds
  beside it, whichever is less, so `setMaxBodyBytes(null)` does not lift this one. The last `keepBody` says the most.
- **For how long.** Until the application returns; the next request of the connection is not kept.
- **A place in it.** A reader of a kept body has `seek`: to a place from its start, from where it stands and, once its
  length is known, from its end. A place further on than was read is read up to.
- **Without it.** A second reader, after a byte was read, is a panic that names `keepBody`, since it would read the
  rest of the body and take it for the whole. A body that broke off gives an error to every reader.

## Forms and files

A form of `application/x-www-form-urlencoded` is read from the body as a stream into a block of its own, up to
`maxTextBytes` and the body's limit, and decoded there: its names and values are lent from the request. A body of `multipart/form-data` is read as a
stream of parts: `nextAsync()` moves to the next and reads its headers, and its body is read as a stream, so a file
of any size up to the body's limit passes through the program's buffer and is never held; `readTextAsync()` reads a
part that is a field as text, up to its limit.

```sg
struct Upload : IHttpApplication {
    public async Result<void, IoError> handleAsync(read this, ref HttpContext ctx) {
        ctx.request.setMaxBodyBytes(1073741824)
        var parts = ctx.request.multipartReader()
        var said = string.withCapacity(200)
        while try await parts.nextAsync() {
            var safe = parts.safeFileName()
            if safe is null {
                var value = try await parts.readTextAsync()
                said.write($"{parts.name()} = {value}\n")
                continue
            }
            // Where the file would be written: a name a client sent never leads out of the folder.
            var path = try Path.joinInside("uploads", safe)
            var buffer = byte[16384](0)
            long size = 0
            while true {
                var n = try await parts.readBytesAsync(ref buffer[..], ctx.aborted)
                if n == 0 {
                    break
                }
                size += n
            }
            said.write($"{parts.name()}: {parts.fileName() ?? ""} as {path}, {size} bytes\n")
        }
        return await ctx.response.respondAsync(200, "text/plain", said.asBytes())
    }
}

// A client that sends a field and a file whose name climbs out of the folder, so that the example ends.
async Result<void, IoError> ask(int port, CancellationSource stop) {
    var body = "--b\r\ncontent-disposition: form-data; name=\"title\"\r\n\r\nholiday\r\n--b\r\ncontent-disposition: form-data; name=\"photo\"; filename=\"../../.profile\"\r\ncontent-type: image/jpeg\r\n\r\n0123456789\r\n--b--\r\n"
    var client = try await TcpStream.connectAsync($"127.0.0.1:{port}".toString())
    try await client.writeBytesAsync($"POST /upload HTTP/1.1\r\nHost: here\r\nConnection: close\r\nContent-Type: multipart/form-data; boundary=b\r\nContent-Length: {body.length()}\r\n\r\n{body}".toString().asBytes())
    var got = List<byte>()
    var buffer = byte[4096](0)
    while true {
        var n = try await client.readBytesAsync(ref buffer[..])
        if n == 0 {
            break
        }
        got.addAll(buffer[0..n])
    }
    var text = string.fromUtf8(got[..]) ?? ""
    print(text[(text.indexOf("\r\n\r\n") ?? 0) + 4..])
    stop.cancel()
    return Ok()
}

async Result<void, IoError> main() {
    var server = HttpServer(Upload {}, HttpServerOptions { stopOnSignals = false })
    try server.listen("127.0.0.1:0")
    var stop = CancellationSource()
    var token = stop.token()
    var client = ask(server.ports()[0], stop)
    try await server.runAsync(token)
    try await client
    return Ok()
}
```

```text
title = holiday
photo: ../../.profile as uploads/_profile, 10 bytes

```

(On Windows the path is `uploads\_profile`.) What a client sends is not trusted. The readers take no pattern and
look at each byte a fixed number of times wherever the boundary falls, keep no more than the headers of one part,
and hold every count to a limit of [`HttpFormOptions`](#httpformoptions), what comes before the first part among
them. What two readers could read two ways is refused rather than chosen: two boundaries, two `content-disposition`
or `content-type` headers in a part, a parameter given twice, a `filename*` (RFC 7578 4.2) or a `name*`, a header
folded over two lines, a line that does not end in CR LF, bytes after a boundary on its line, and a body that ends
before the boundary that closes it. Nothing a part says is decoded or opened: its `content-transfer-encoding` and its
`content-length` are not looked at, and nothing is decompressed, so a small body never becomes a large one. A
part's `contentType()` is what its client wrote, not what it holds.

A body that breaks the format, a name or a text that is not UTF-8, or a body of another type gives
`IoError.InvalidData`, and a limit `TooLong`: each is answered 400, 415 or 413 when no answer has begun, closes the
connection and cancels `ctx.aborted`, and every call of the reader after gives it again. Nothing is logged: what a
client sends wrong is its own.

## `HttpForm`

| Signature | What it does |
|---|---|
| `nint count(read this)` | How many values the form has; a name may come more than once |
| `read string name(read this, nint i)`, `read string valueAt(read this, nint i)` | Value `i`, counted from 0 in the order they came: its name and its value |
| `read string? value(read this, read string name)` | The first value whose name is `name`; `null` when there is none |

`%XX` is a byte and `+` a space; a `%` that does not start an escape is itself, and an empty pair (`a=1&&b=2`) is
no value.

## `HttpMultipartReader`

`IAsyncReader`, lent from the request:

| Signature | What it does |
|---|---|
| `async Result<bool, IoError> nextAsync(ref this, read CancellationToken token = None)` | Moves to the next part and reads its headers: `true` when there is one, `false` after the last; what is left of the part before is let go of |
| `read string name(read this)` | The name its `content-disposition` gives the part |
| `read string? fileName(read this)` | The name of the file as its client sent it, its path and all; `null` when the part is not a file. Not for a path |
| `string? safeFileName(read this)` | The name of the file made a name of one file that [`Path.joinInside`](./files.md) takes on Linux, macOS and Windows: what follows its last `/` or `\`; a control character, a character that turns text around (U+202E, U+2066), one that stands for a byte of a name (U+10FF80 to U+10FFFF) and `<>:"\|?*` each made `_`; the dots and spaces at its end taken away; a `.` at its start made `_`; a `_` before the name of a device of Windows (`CON`, `nul.txt`, `COM¹`); at most 255 bytes. `null` when it is not a file, or no name is left (`..`) |
| `read string? contentType(read this)` | The type the client gave the part; `null` without one |
| `read byte[]? header(read this, read string name)` | The value of the part's first header of this name, in any case |
| `async Result<nint, IoError> readBytesAsync(ref this, ref byte[] buffer, read CancellationToken token = None)` | Bytes of the part's body: at least one while there are more, 0 at its end, and before the first part and after the last. A buffer of 16 KB or more takes them straight from the connection; 64 KB is best for large files |
| `async Result<string, IoError> readTextAsync(ref this, read CancellationToken token = None)` | What is left of the part's body as text, up to `maxValueBytes` and `maxTextBytes`; a panic before the first part and after the last |

## `HttpFormOptions`

The limits of a form, given to the call that reads it, ASP.NET Core's `FormOptions`. The body's own limit holds as
well, and it alone holds a file read as a stream.

| Field | Default | What it limits |
|---|---|---|
| `int maxValues` | 1024 | The values of a form, or the parts of a body of parts |
| `int maxNameBytes` | 2048 | The bytes of a name, decoded |
| `int maxValueBytes` | 4194304 | The bytes of a value of a form, or of a part read with `readTextAsync` |
| `long maxTextBytes` | 16777216 | The bytes of all the values of a form, or of all the parts read with `readTextAsync` |
| `int maxPartHeaders` | 16 | The headers of a part |
| `int maxPartHeaderBytes` | 16384 | The bytes of the headers of a part, and of what a body of parts holds before its first part |

A boundary has 1 to 70 of the characters RFC 2046 gives it, with no space at its end.

## `HttpServerResponse`

| Signature | What it does |
|---|---|
| `HttpHeaders headers` | The headers of the answer, a public field, sent as it begins and empty again for the next request; one the connection writes itself (`content-length`, `transfer-encoding`, `connection`, `date`) is `InvalidInput` then |
| `async Result<void, IoError> respondAsync(ref this, int status, read string contentType, read byte[] body)` | Answers with a body of known length |
| `beginAsync(ref this, int status, read string contentType, long? length = null)`, `writeAsync(ref this, read byte[] part)`, `endAsync(ref this)`, `flushAsync(ref this)` | An answer in parts, as `HttpConnection` writes one. Under the [filters](#ianswerfilter) of the answer, each goes through them, and `respondAsync` is a begin, a part and an end |
| `async Result<void, IoError> writeFromAsync(ref this, ref IAsyncReader source, long? length = null)` | A part of the answer taken from a stream: all `source` has, or exactly `length` bytes of it ([An answer from a stream](#an-answer-from-a-stream)) |
| `void addFilter(ref this, IAnswerFilter* filter)` | Gives the answer a [filter](#ianswerfilter) inside those given before it, so that it sees the answer first: a link gives one before it calls the next, and sees what the rest writes. A panic once the answer has begun: the filter would see a body whose head it did not |
| `bool hasStarted(read this)` | Whether the answer has begun, so that its status and headers are set |
| `HttpEvents events(ref this) from this` | The writer of a [stream of events](#a-stream-of-events), lent from the answer, which begins with its first event; a panic once the answer has begun |
| `Result<void, HttpHeaderError> appendCookie(ref this, read string name, read string value, read CookieOptions options = CookieOptions {})` | A [cookie](#cookies) of the answer, a `set-cookie` of its own, as [`CookieOptions`](#cookieoptions) say; the value is escaped, so any text is taken. `InvalidCookie`, and nothing set, when the name is not a token or the path or the domain holds a `;` or a control |
| `Result<void, HttpHeaderError> deleteCookie(ref this, read string name, read CookieOptions options = CookieOptions {})` | Takes a cookie away from the client: it is sent empty with a time in the past, and the path and the domain of `options`, which are those it was set with; a `set-cookie` this answer already had for it is taken out |
| `Result<void, HttpHeaderError> redirect(ref this, read string path, int status = 302)` | [Sends the client](#redirects) to a path of this site: `location` is set, and the answer goes when the application returns. `InvalidRedirect` for what is not one `/` that neither a `/` nor a `\` follows, or holds a control |
| `Result<void, HttpHeaderError> redirectAway(ref this, read string url, int status = 302)` | Sends the client to another site: an address of `http` or `https` with its host, as [`Url.parse`](#url) reads it, else `InvalidRedirect` |
| `void closeAfterAnswer(ref this)` | Closes the connection once the request is answered |
| `HttpHeaders trailers` | The trailers of the answer, a public field, sent after its body when `supportsTrailers()` and dropped otherwise; `content-length`, `transfer-encoding` and `connection` are `InvalidInput` as the answer ends |
| `bool supportsTrailers(read this)` | Whether `trailers` are sent: over [HTTP/2](#http2) always, over HTTP/1.1 when the request said `te: trailers` and the answer goes in chunks, begun without a length |

The calls take no token: the limits of the connection and the stop of the server hold them. Once the client has
gone or a limit has closed the connection they write nothing and give `Cancelled`; a request the stop's time ran out
for may still be answered in the second it is given.

### An answer from a stream

`writeFromAsync` takes a part of the answer from any [`IAsyncReader`](./files.md#the-contracts-of-a-stream): a file,
bytes in memory, the answer of another server, the body of the same request. The source says how much it has with
`remainingBytes()`, which is the length the answer is begun with; a source that does not say gives `null`, and the
answer goes in chunks. No number is written by hand:

```sg
struct Films : IHttpApplication {
    string path

    public async Result<void, IoError> handleAsync(read this, ref HttpContext ctx) {
        var film = try await File.openRegularAsync(this.path)
        try await ctx.response.beginAsync(200, "video/mp4", film.remainingBytes())
        try await ctx.response.writeFromAsync(ref film)
        return await ctx.response.endAsync()
    }
}

// Asks for the film and keeps it in a file as it comes, then stops the server, so that the example ends.
async Result<void, IoError> download(int port, CancellationSource stop) {
    var client = HttpClient(HttpClientOptions { addresses = AddressPolicy.Any })
    var url = Url.parse($"http://127.0.0.1:{port}/film".toString()) ?? panic("not an address")
    match await client.sendAsync(HttpRequestMessage(HttpMethod.Get, url), CancellationToken.None) {
        Ok(answer) => {
            print($"{answer.status()}, {answer.remainingBytes() ?? 0} bytes to come")
            var copy = try await File.createAsync("copy.mp4")
            try await copy.writeFromAsync(ref answer)
            try await copy.closeAsync()
            try await answer.closeAsync()
        }
        Error(e) => print(e)
    }
    stop.cancel()
    return Ok()
}

async Result<void, IoError> main() {
    try await File.writeBytesAsync("film.mp4", List<byte>.repeat(7, 1000000))
    var server = HttpServer(Films { path = "film.mp4" }, HttpServerOptions { stopOnSignals = false })
    try server.listen("127.0.0.1:0")
    var stop = CancellationSource()
    var token = stop.token()
    var client = download(server.ports()[0], stop)
    try await server.runAsync(token)
    try await client
    print(try await File.readBytesAsync("copy.mp4") == try await File.readBytesAsync("film.mp4"))
    try await File.deleteAsync("film.mp4")
    try await File.deleteAsync("copy.mp4")
    return Ok()
}
```

```text
200, 1000000 bytes to come
true
```

The answer of another server is given on the same way, its length with it: `beginAsync(answer.status(), type,
answer.remainingBytes())`, then `writeFromAsync(ref answer)`.

An answer begun with a length takes from the source what it still owes, and its client never takes a wrong body for a
whole one:

| The source | What happens |
|---|---|
| has more than the answer owes | `InvalidInput` before the last of it goes. Nothing goes of a source that says so; of one that does not say, the last piece waits until its end is seen |
| has less | The answer owes the rest: another part may follow, and `endAsync` without one is `InvalidInput` and closes the connection |
| fails | Its error, which the application gives back: the connection is closed, and the client sees the answer cut |

`writeFromAsync(ref source, length)` writes exactly `length` bytes and leaves the rest in the source: one part of a
file after a `seek`, or a file that may grow while it is sent. A source that ends before them is `InvalidInput`, and
more than the answer owes is a panic, as a part written by hand is.

On Linux and macOS a file goes from the system straight to the connection (`sendfile`), without its bytes coming into
the program: over HTTP/1.1 without TLS, for an answer that has a length or lasts until the connection closes, and
without filters. What is sent otherwise goes through a block of 64 KB at most, and the next is read once the client
has taken the last, so a slow client costs no more memory than a quick one. An answer to `HEAD` reads nothing of its
source, and the reads end with the first write that finds the client gone. A file that is written over or cut short where it lies before the
client has all of it may arrive with its new bytes: put a new version in its place with `File.replace`
([From one stream to another](./files.md#from-one-stream-to-another)).

## Cookies

A cookie is read from the request by its name and set on the answer with a name, a value and
[`CookieOptions`](#cookieoptions), as in ASP.NET Core. The value is escaped as it is written and decoded as it is
read, so it is any text: a token, a number, a name with a space or a `;`.

```sg nocheck
public async Result<void, IoError> handleAsync(read this, ref HttpContext ctx) {
    // cookie: theme=dark; session=abc123
    var session = ctx.request.cookie("session") ?? return await ctx.response.respondAsync(401, "", "".asBytes())

    // set-cookie: seen=a%20moment%20ago; Path=/; Max-Age=28800; Secure; HttpOnly; SameSite=Lax
    try ctx.response.appendCookie("seen", "a moment ago", CookieOptions { maxAge = Duration.fromSeconds(28800) })

    // set-cookie: basket=; Path=/; Expires=Thu, 01 Jan 1970 00:00:00 GMT; Secure; HttpOnly; SameSite=Lax
    try ctx.response.deleteCookie("basket")
    return await ctx.response.respondAsync(200, "text/plain", session.asBytes())
}
```

A cookie is safe unless its options say otherwise: kept from the scripts of the page, sent over HTTPS alone, and
not sent with a request another site makes but when the user follows a link. A program that serves plain HTTP on
its own machine sets `secure = false` there. A cookie is taken away with the path and the domain it was set
with, or the browser keeps it. An application that sets a cookie and returns with no answer of its own is
answered 200 with it.

## `CookieOptions`

How a [cookie](#cookies) is set, given to `appendCookie` and `deleteCookie`: `CookieOptions { maxAge = Duration.fromSeconds(28800) }`.

| Field | What it is |
|---|---|
| `bool httpOnly = true` | Kept from the scripts of the page |
| `bool secure = true` | Sent over HTTPS alone |
| `SameSite sameSite = SameSite.Lax` | When a request from another site carries it, a [`SameSite`](#samesite) |
| `string path = "/"` | The paths it is sent to, this one and those under it; empty writes none, and the browser takes the path of the request |
| `string? domain = null` | The host it is sent to, and those under it; `null` for the host that set it alone |
| `Duration? maxAge = null` | How long it lasts, in whole seconds; zero or less takes it away at once |
| `DateTime? expires = null` | When it ends; `maxAge` wins where a browser is given both. With neither, the cookie lasts until the browser is closed |

## `SameSite`

When a browser sends a [cookie](#cookies) with a request another site makes: `Lax`, when the user follows a link
there; `Strict`, never; `None`, always, which a browser takes only with `secure`, so without it a warning is
written in the log. An enum.

## Redirects

`redirect` sends the client to a path of this site and `redirectAway` to another site, as ASP.NET Core's `Redirect`
does after `IsLocalUrl`: the answer's `location` is set and its status kept, and the answer, with no body, goes
when the application returns without one of its own.

```sg nocheck
public async Result<void, IoError> handleAsync(read this, ref HttpContext ctx) {
    // GET /login?next=/orders/7
    var next = ctx.request.query("next") ?? "/"
    if ctx.response.redirect(next) is Error(_) {     // 302, location: /orders/7
        return await ctx.response.respondAsync(400, "", "".asBytes())
    }
    return Ok()
}
```

Where a client asks to be sent is not trusted: `//evil.example`, `/\evil.example`, `https://evil.example` and
`orders` are `HttpHeaderError.InvalidRedirect`, and nothing is set. A program that would rather send the client to
its first page does so on the error:

```sg nocheck
if ctx.response.redirect(next) is Error(_) {
    _ = ctx.response.redirect("/")
}
```

The status is 302 unless said: 301 and 308 for a path that has moved for good, 303 to have the client ask with
`GET` after a form, 307 and 308 to have it ask again with the same method. Another status is a panic, and so is a
redirect once the answer has begun: it is said before `respondAsync` or `beginAsync`, and in their place.

```sg nocheck
_ = ctx.response.redirect("/orders/7", 303)
_ = ctx.response.redirectAway("https://id.example/authorize?client=shop")
```

## The items of a request

`ctx.items` is where one part of a program leaves a value for the parts that serve the same request after it, as
ASP.NET Core's `HttpContext.Items`: a [link](#ihttpapplication) of the chain finds the tenant of the request and
keeps it, and what it calls reads it without knowing which link found it. It is an [`Items`](./collections.md#items): values of any
types, each under a key, read back by the key and the type.

```sg nocheck
struct Tenant {
    long id
    string name
}

struct Tenants<N> : IHttpApplication where N : IHttpApplication {
    N next

    public async Result<void, IoError> handleAsync(read this, ref HttpContext ctx) {
        var named = ctx.request.query("tenant")
        if named is not null {
            ctx.items.set("tenant", Tenant { id = named.length(), name = named })
        }
        return await this.next.handleAsync(ref ctx)
    }
}

struct Orders : IHttpApplication {
    public async Result<void, IoError> handleAsync(read this, ref HttpContext ctx) {
        var tenant = ctx.items.get<Tenant>("tenant")
        if tenant is null {
            return await ctx.response.respondAsync(400, "text/plain", "which tenant?\n".asBytes())
        }
        var text = $"orders of {tenant.name}\n".toString()
        return await ctx.response.respondAsync(200, "text/plain", text.asBytes())
    }
}
```

The items are the request's. A request finds them empty, on a connection that served others before it too,
and what is left in them when the request has been served is let go then, in the order it was kept, after
the answer has gone; so is what a request that failed kept. `get` gives `null` for a key nothing was kept
under and for a value of another type, so two parts that pick the same key by chance do not read each other's
value as their own; a key with the name of its part in front, `"tenants.current"`, keeps them apart. A value that
ends with `disposeAsync` is not kept here, as in every `Items`.

## A stream of events

`ctx.response.events()` lends the writer of a stream of events (`text/event-stream`), as .NET 10's
`TypedResults.ServerSentEvents` writes one. The answer begins with the first event: 200,
`cache-control: no-cache,no-store`, and each event is sent as it is written. The application goes on while its
client stays and the server runs; this one sends the price every second:

```sg nocheck
public async Result<void, IoError> handleAsync(read this, ref HttpContext ctx) {
    var events = ctx.response.events()
    while !ctx.stopping.isCancelled() {
        if await events.sendJsonAsync("price", this.shop.price()) is Error(_) {
            break
        }
        _ = await Task.delay(1000, ctx.stopping)
    }
    return Ok()
}
```

Nothing is sent while there is no event, as in .NET: a client that a proxy cut off for being quiet connects again,
as a browser's `EventSource` does by itself. Once a client has gone, one of the next events is an error of the
connection, and the stream ends there; an application that waits on `ctx.stopping` ends as the server stops, its
last chunk sent. `events()` once the answer has begun is a panic.

## `HttpEvents`

| Signature | What it does |
|---|---|
| `async Result<void, JsonError> sendJsonAsync<T>(ref this, read string type, read T value, read string id = "") where T : IEncodable` | One event of `value` as JSON: `event: price` unless `type` is empty, `data: {"amount":12}`, and `id: 7` when `id` is not empty. An error of the connection is `JsonErrorKind.Write` |
| `async Result<void, IoError> sendTextAsync(ref this, read string type, read string text, read string id = "")` | One event of `text`, a `data:` line for each of its lines, ended by `\n`, `\r` or `\r\n` |

A `type` or an `id` that holds the end of a line or a zero byte is a panic: it would start another field.

## `IAnswerFilter`

What a filter puts on an answer as it is written: what ASP.NET Core does with `OnStarting`, a header added as
the answer begins, and with a body it wraps, a compression. A link gives one with `ctx.response.addFilter`; of
filters given inside each other, the inner one, given last, sees the answer first. One value for one request,
owned by the answer; what it keeps between parts are its fields, and it is let go of after `endAsync`. When the
application returns with an answer begun and not ended, it is ended through the filters; with none begun, the
answer of no body that goes then goes through them; an answer to an error goes without them. An answer of 204 or 304, which has no body, is seen by `starting` and ended by `endAsync`, and what
the filter writes of it is dropped, as is the body of an answer to `HEAD`.

| Signature | What it does |
|---|---|
| `void starting(ref this, ref AnswerHead head)` | Sees the head before it goes, and changes what it changes: a header added, the length of a body it makes longer, or `null` for one it compresses |
| `async Result<void, IoError> writeAsync(ref this, read byte[] part, ref IAnswerSink to)` | A part of the body; what the filter makes of it is written to `to` |
| `async Result<void, IoError> flushAsync(ref this, ref IAnswerSink to)` | The program flushed the answer: what the filter keeps is written to `to`, which is then sent |
| `async Result<void, IoError> endAsync(ref this, ref IAnswerSink to)` | The body has ended: what the filter keeps is written to `to` |

## `AnswerHead`

The head of an answer as a filter sees it.

| Field | What it is |
|---|---|
| `int status` | The status |
| `string contentType` | The `content-type`, none when empty |
| `long? length` | The length of the body; `null` for one of no known length, sent in chunks over HTTP/1.1 |
| `HttpHeaders headers` | The headers of the answer |

## `IAnswerSink`

What a filter writes to: the filters outside it, then the connection.

| Signature | What it does |
|---|---|
| `async Result<void, IoError> writeAsync(ref this, read byte[] part)` | Writes a part of the body |

## `HttpConnectionInfo`

| Signature | What it does |
|---|---|
| `long id(read this)` | The number of the connection, from 1, in the order the server took them |
| `read string listener(read this)` | The listener's name; for `serveConnectionAsync` the name its options give, empty by default |
| `SocketAddress? remote(read this)` | The address of the client: the one a link [wrote](#what-a-link-writes) for this request with `setRemote`, else `peer()` |
| `void setRemote(ref this, SocketAddress address)` | Writes the client of this request over the peer, as a link does with the client a proxy named, its port 0 when the proxy named none; let go of as the next request of the connection comes |
| `SocketAddress? peer(read this)`, `SocketAddress? local(read this)` | The addresses of the other end of the connection and of the server, for TCP, as the [PROXY header](#before-http-the-proxy-protocol-and-the-links-of-a-connection) gave them on a listener that reads it; `null` otherwise. No link writes them: a link that takes a client from a proxy's headers looks at `peer()` for the proxy |
| `bool overUnixSocket(read this)` | Whether the connection came to a listener of a unix socket, whose peer is a process of the same machine and has no address |
| `read TlsInfo? tls(read this)` | What TLS agreed on, over [HTTPS](#https): its [`version()`, `cipher()`, `protocol()`, `serverName()` and `resumed()`](./tls.md#the-servers-side); `null` over HTTP |

## `HttpServerCounters`

What the server counts while it serves, read through `ctx.server`.

| Signature | What it does |
|---|---|
| `long connectionLimit(read this)` | How many connections the listeners keep open at once |
| `long refusedConnections(read this)` | How many connections were closed with nothing read, past the limit and with none of those open gone for a second |
| `long abortedRequests(read this)` | How many requests had their client close its side of the connection, or break it off, before the answer was whole |
| `long abusiveConnections(read this)` | How many connections of [HTTP/2](#http2) a bound against an attack ended |

## `HttpConnection`

| Signature | What it does |
|---|---|
| `HttpConnection<S>(S stream, HttpOptions options = HttpOptions {})`, `where S : IStream` | A connection over `stream`, which it owns, with the limits of `options` |
| `async Result<bool, IoError> receiveHeadAsync(ref this, read CancellationToken token = None)` | Reads the head of the next request: `true` when there is one; `false` when the client has gone, a time limit ran out, or the request was refused |
| `HttpRequest<S> request(read this)` | The request being served, where it lies; a panic when none is |
| `HttpConnectionBodyReader<S> bodyReader(ref this)` | The body of the request being served as a stream, lent from the connection, as `HttpServer`'s; a panic when no request is being served |
| `Result<void, IoError> addHeader(ref this, read string name, read string value)` | A header of the next answer; `InvalidInput` for a name that is not a token, a value with a line break or another control byte, or `content-length`, `transfer-encoding`, `connection` and `date`, which the module writes |
| `async Result<void, IoError> respondAsync(ref this, int status, read string contentType, read byte[] body, read CancellationToken token = None)` | Answers with a body of known length; `contentType` empty writes none; `InvalidInput` for a type with a line break |
| `async Result<void, IoError> beginAsync(ref this, int status, read string contentType, long? length = null, read CancellationToken token = None)` | Starts an answer sent in parts: of `length` bytes with `content-length`, or, without it, in chunks, or for HTTP/1.0 until the connection closes |
| `async Result<void, IoError> writeAsync(ref this, read byte[] part, read CancellationToken token = None)` | A part of it; an empty part sends nothing |
| `async Result<void, IoError> writeFromAsync(ref this, ref IAsyncReader source, long? length = null, read CancellationToken token = None)` | A part of it taken from a stream, as the answer of [`HttpServer`](#an-answer-from-a-stream) takes one |
| `async Result<void, IoError> endAsync(ref this, read CancellationToken token = None)` | Ends it; `InvalidInput` for an answer begun with a length and not all sent, after the connection is closed |
| `async Result<void, IoError> flushAsync(ref this, read CancellationToken token = None)` | Sends the answers that wait for the next request (see below) |
| `void closeAfterAnswer(ref this)` | Closes the connection once the request being served is answered: an answer not begun yet says `connection: close`, and the next `receiveHeadAsync` gives `false`; called after the answer, the connection ends without waiting for another request |
| `int? refused(read this)` | The status the module refused a request with (400, 413, 414, 431, 501, 505), or `null` |
| `async Result<void, IoError> closeAsync(this)` | Sends the answers that wait, within `minAnswerRate`, then closes the stream; the first error of the two. An answer begun and not ended is cut where it stands |

Each has a version that waits on the thread, without `Async` and without a token: `receiveHead`,
`respond`, `begin`, `write`, `end`, `flush`, `close`, and the body reader's `readBytes`. They have no time limits, since a blocking call of
the network has none to give them.

An answer begun with a length says `content-length`, has no chunks, and keeps the connection,
HTTP/1.0's too: what a file is sent with, its size known before its bytes are read. A part past the length is a
panic, a mistake of the program, which said how much it would send. An end before the length has come closes
the connection once what was sent is out, so that the client sees the answer cut and does not take the next
bytes for a new answer, as nginx does when a file shrinks while it is sent; `endAsync` then gives
`InvalidInput`. For HEAD the parts are counted and not sent, and an end before the length is no error.
A body of 16 KB or more given to `respondAsync`, and a part of 16 KB or more given to `writeAsync`, go out as
they lie, after what waits before them (in chunks, the size of the chunk), in one send of pieces (`writev`),
without being copied into the connection's block; the waiting versions do the same.

A request that is not answered before the next is received is a panic, as is an answer to no request, a
second answer, or a form asked for after the answer: each is a mistake in the program, and the client would
wait for an answer that never comes. A status is 200 to 999 (an answer of 1xx is the module's), and a 204 or
304 has no body.

For a HEAD request the module sends the head of the answer, with the length of the body it was given, and
not the body. An answer to a request that closes the connection says `connection: close`, and the connection
is closed once it is sent: `receiveHeadAsync` then gives `false`. A server that wants to close a
connection itself, to be stopped or to send a client elsewhere, calls `closeAfterAnswer`.

## `HttpRequest`

What `conn.request()` gives: a view of the request in the connection's block, `HttpRequest<from conn, S>`.

| Signature | What it does |
|---|---|
| `HttpMethod method(read this)` | [`HttpMethod`](#httpmethod): `Get`, `Post`, or `Other` with the token as written, the one part of a request that is copied |
| `read string target(read this)` | `/path?query`, as written, not decoded; a whole URL (`http://host/path`) when the client wrote one, as a proxy is asked; `*` for `OPTIONS *` |
| `read byte[] host(read this)` | The host the request is for, with its port when it has one: from the target when it is a whole URL, from `Host` otherwise (RFC 9112 puts the URL's first); empty when there is none, as HTTP/1.0 may send |
| `int minorVersion(read this)` | 0 for HTTP/1.0, 1 for HTTP/1.1 |
| `read byte[]? header(read this, read string name)` | The value of the first header of this name, in any case, without the spaces around it; `null` when there is none |
| `nint headerCount(read this)` | How many headers there are |
| `read string headerName(read this, nint i)`, `read byte[] headerValue(read this, nint i)` | Header `i`, in the order they came |
| `bool hasBody(read this)` | Whether a body comes, of a length or in chunks; `conn.bodyReader()` reads it |

A header's value is bytes, not text: HTTP lets it hold bytes that are not UTF-8, and `string.fromUtf8(value)`
makes text of it where the program wants text. The method and the target are text, since the module has
checked that they hold nothing but visible ASCII.

A view lasts until the connection reads again: to read the body, the view is let go, and a new one is taken
after.

```sg nocheck
var body = List<byte>()
var reader = conn.bodyReader()
var buffer = byte[16384](0)
while true {
    var n = try await reader.readBytesAsync(ref buffer[..])
    if n == 0 {
        break
    }
    body.addAll(buffer[0..n])
}
var req = conn.request()
```

## `HttpConnectionBodyReader`

`IAsyncReader` and `IReader`: `readBytesAsync(ref buffer, token = None)` and `readBytes(ref buffer)` read bytes of
the body into `buffer`, at least one while there are more, and 0 at its end; `readBytes` waits on the thread,
without the rate. `conn.bodyReader()` gives one, lent from the connection. A body past `maxBodyBytes` gives
`IoError.TooLong` and is answered 413 when no answer has begun, chunks that break HTTP `InvalidData` and 400, a
body slower than its rate `Cancelled` and 408, a client that closed before its end `ConnectionReset`; each closes the
connection. A read of a body in chunks, or at its end, is given 1 KB of room at least. The body is read once: another
`conn.bodyReader()` goes on where the one before it stopped, and `seek` is `NotSeekable`.

## What the module refuses

Each is answered, with `connection: close`, and the connection closed; `receiveHeadAsync` gives `false`, a
read of the body an error, and `refused()` the status. They are the ways a request is smuggled past a
proxy in front of a server, and the ways a client makes a server hold more than it should:

| Request | Answer |
|---|---|
| A request line or a header that is not HTTP: a space before the colon, a line folded onto the one before, a bare carriage return, a control byte in a value, two spaces in the request line | 400 |
| HTTP/1.1 without `Host`, two `Host` headers, or a `Host` that is not `host[:port]`: a user (`u@a`), a path, a port that is not digits, a port without a host | 400 |
| A target that is not a path (`/...`), a whole `http` or `https` URL with a host, or `*` for `OPTIONS` | 400 |
| `Content-Length` and `Transfer-Encoding` both; two lengths that differ; a length that is not digits | 400 |
| `Transfer-Encoding` that is not `chunked` alone, or in HTTP/1.0 | 400, or 501 for a coding it does not know |
| A chunk size that is not hex, a chunk longer than it said | 400 |
| A line that ends in a line feed alone among lines that end in `\r\n`, or the other way round, in a head; a line of chunks (a size, the end of a chunk's data, a trailer, the last line) that does not end in `\r\n` | 400 |
| A request line that has not ended within `maxRequestLineBytes` (8 KB) or `maxHeadBytes` | 414 |
| A head over `maxHeadBytes` (32 KB), or more than `maxHeaders` headers (100) | 431; over HTTP/2 the other requests of the connection go on, unless the head is over twice that |
| A body over `maxBodyBytes` (30,000,000 bytes), when it is read | 413 |
| `CONNECT` | 501 |
| A version that is not 1.x | 505 |

The lines of a head may all end in a line feed alone, as RFC 9112 lets a server take them, and empty lines
before a request are let go of, as it asks; one head does not mix the two ends.
An IPv6 address in brackets is looked at for the bytes it may hold (hex digits, colons, dots), not for its
whole form.
`Upgrade` is let be: the request is answered in HTTP/1.1. A client refused for a head or a body too large may
still be sending (414, 431, 413); were the connection closed on bytes it has not read, the system would send a reset, which
can take the answer away from the client, so the module closes its sending side after the answer (`closeSending`
of [`IStream`](./files.md#the-contracts-of-a-stream)), which tells the client the answer has ended, reads what
comes and lets it go, however much it is, until the client closes or 2 s have passed, and then closes, as
nginx does and RFC 9112 asks. A pause does not end it: the packets of a client far away come with more between them,
and one refused for being slow pauses too (408, [`HttpOptions`](#httpoptions)). A connection closed after an answer to a request whose body was not read to its end, a multipart's
epilogue or the last chunk among it, and one closed after a form that was refused, are let go of the same way. A client that reads the answer only once it has sent
its whole body may still lose it to the reset when it sends for longer than that, as such a client does with any server.

## `HttpOptions`

| Field | Default | What it is |
|---|---|---|
| `int maxHeadBytes` | 32768 | The most bytes of the request line and the headers: 414 past it while the request line goes on, 431 after |
| `int maxRequestLineBytes` | 8192 | The most bytes of the request line, its line feed counted: 414 past it |
| `int maxHeaders` | 100 | The most headers |
| `long maxBodyBytes` | 30000000 | The most bytes of a body, read as a stream; `HttpServer`'s `ctx.request.setMaxBodyBytes` sets it for one request |
| `int headTimeout` | 30000 | Milliseconds a head may take from its first byte, counted once however slowly the rest comes; past it, 408; 0 for none |
| `int minBodyRate` | 240 | The fewest bytes a second a body comes in once `bodyRateGrace` has passed; under it, 408; 0 for none. Over HTTP/2 counted for all the bodies of the connection |
| `int bodyRateGrace` | 5000 | Milliseconds of waiting for a body before `minBodyRate` is held to, 100 at the least |
| `int minAnswerRate` | 240 | The fewest bytes a second the client takes an answer in once `answerRateGrace` has passed; 0 for none. Over HTTP/2 counted for a stream by its window, and for the connection by its own |
| `int answerRateGrace` | 5000 | Milliseconds of waiting for an answer to be taken in before `minAnswerRate` is held to, 100 at the least |
| `int idleTimeout` | 130000 | Milliseconds a connection may wait for the next request, one of HTTP/2 with no stream open; 0 for none |
| `int tcpKeepAlive` | 15000 | Milliseconds with no byte either way after which the system asks a client of `HttpServer` over TCP whether it is still there, and between two asks, in whole seconds rounded up; 0 to not ask |
| `Http2Options http2` | the defaults | The limits of a connection of [HTTP/2](#http2), those of [`Http2Options`](#http2options) |

A rate is counted over the time the reads of a body, or the writes of an answer, wait for the client, not over
the time the program takes between two of them, as Kestrel counts it: each wait may last until the bytes so far
would come at the rate, the grace at least. With a rate to keep, an answer's large part is sent 64 KB at a time,
so that a client that takes it in slowly is let go of by what it took, at most 64 KB behind the rate. 240 bytes a
second, after 5 s, is what Kestrel asks, and so are 30 s for a head, no time for a body but the rate, and a body of
30,000,000 bytes at most; 130 s of waiting is longer than the 60 s after which the common balancers close a
connection they keep to a server, so that the server does not close one the balancer is about to use. A body is
read as a stream alone, as in Kestrel, so it takes no more memory than the program's buffer whatever its limit; a
program that wants it whole gathers it in a list of its own, and an endpoint that takes uploads sets its own limit.

When a head takes longer than `headTimeout` from its first byte, or a body comes slower than `minBodyRate`, the
request is answered `408 Request Timeout` with `connection: close` when no answer has begun, as Kestrel answers
both, and the connection is closed. A client that slow may pause between two writes, so what it still sends is read
and let go of until it closes, for 2 s at most, and it reads the answer whenever it stops within them. When another time limit runs out (`idleTimeout`, with no byte of a request), or
a client takes an answer in slower than `minAnswerRate`, the connection is closed with no answer. Then the next call gives
`false`, or an answer that could not be sent is let go of. When the token a call is given is cancelled, the
call gives `IoError.Cancelled`, so the program can tell the server being stopped from a slow client.

A client that lost its power or its network says nothing as it goes. When an answer writes nothing for long, as a
stream of events may, only `tcpKeepAlive` finds that out: the system asks, and after as many asks without an
answer as it allows, nine on Linux, the connection is broken and `ctx.aborted` is cancelled, a little over two
minutes later with 15 s. While something that was written waits to be taken in the system does not ask, and gives
up by its own rule, after about a quarter of an hour on Linux. The option is of the connections `HttpServer` takes over
TCP; an `HttpConnection` over a stream of the program's own leaves the stream as it is, and a `TcpStream` has
[`setKeepAlive`](./network.md#tcpstream).

A call made without a token keeps the connection's own source of cancellation and sets it again before each
wait that has a time limit, which costs one atomic write; a call given a token links a source to it for that call
([`CancellationSource.linked`](./tasks.md#cancellationsource-and-cancellationtoken)). A server that has one
token for all its connections gives it to `receiveHeadAsync`, where most of the waiting is.

## `Http2Options`

| Field | Default | What it is |
|---|---|---|
| `int maxStreams` | 100 | The most streams a client has open at once; a stream it reset counts until its request ends |
| `int connectionWindow` | 1048576 | The bytes of bodies a connection sends before the program reads them, 65,535 at least |
| `int streamWindow` | 786432 | The bytes of its body a stream sends before the program reads them |
| `int maxFrameBytes` | 16384 | The most bytes of the payload of a frame the client sends, 16,384 to 16,777,215 |

A value outside its range is a panic as the server is made, as Kestrel's are. The windows are as Kestrel's.

## `HttpProtocols`

`public flags enum HttpProtocols : byte { Http1, Http2 }`: the versions of HTTP a listener or a client speaks,
`Http1 | Http2` for both.

## Answers sent together

When a client sends requests one after another without waiting (pipelining), the next one is often whole in
the block already when an answer is written. The answer then waits, and goes out with the next ones in one
send, up to 64 KB; it goes as soon as the next request is not whole yet. A program that stops reading requests
after an answer calls `closeAfterAnswer`, and the next `receiveHeadAsync` sends what waits before it gives
`false`, or calls `flushAsync`; a connection let go of without either drops those answers, and the client,
which has had no answer to them, asks again.

## `HttpClient`

The client a program makes once and shares between its tasks: it keeps a pool of connections for each origin,
looks a host up and connects to it, reaches only the addresses its policy lets it, and gives an answer as a stream
whatever its status. Every call takes a token and ends after `timeout` (30 s) with `Timeout`; the body of an answer
is read within the same time.

```sg
struct Order : IDecodable, IEncodable {
    int id
    string name
}

async Result<void, HttpClientError> orders(Url shop, CancellationToken token) {
    var api = new shared HttpClient(HttpClientOptions { base = shop, addresses = AddressPolicy.Any })
    Order order = try await api.getJsonAsync<Order>($"orders/{42}", token)
    print($"{order.id} {order.name}")
    Order made = try await api.postJsonAsync<Order, Order>($"orders", Order { id = 43, name = "milk" }, token)
    print($"{made.id} {made.name}")

    var answer = try await api.sendAsync(HttpRequestMessage(HttpMethod.Get, $"orders/{7}/receipt"), token)
    if answer.status() == 200 {
        print(try await answer.readAllTextAsync(token))
    } else {
        print(answer.status())
        _ = await answer.closeAsync()
    }
    return Ok()
}

// A server in the same program, so that the example ends: it gives an order, takes one back as
// it was sent, and has no receipts.
async Result<void, IoError> serve(TcpStream stream) {
    var conn = HttpConnection(stream)
    while try await conn.receiveHeadAsync() {
        var body = try await wholeBody(ref conn)
        if conn.request().method() is Post {
            try await conn.respondAsync(200, "application/json", body[..])
        } else if conn.request().target() == "/orders/42" {
            try await conn.respondAsync(200, "application/json", "{\"id\": 42, \"name\": \"tea\"}".asBytes())
        } else {
            try await conn.respondAsync(404, "text/plain", "".asBytes())
        }
    }
    try await conn.closeAsync()
    return Ok()
}

// The whole body of the request being served, read from the stream.
async Result<List<byte>, IoError> wholeBody(ref HttpConnection<TcpStream> conn) {
    var body = List<byte>()
    var reader = conn.bodyReader()
    var buffer = byte[16384](0)
    while true {
        var n = try await reader.readBytesAsync(ref buffer[..])
        if n == 0 {
            return Ok(body)
        }
        body.addAll(buffer[0..n])
    }
}

async Result<void, IoError> main() {
    var listener = try TcpListener.bind("127.0.0.1:0")
    var shop = Url.parse($"http://127.0.0.1:{listener.port()}/".toString()) ?? panic("not an address")
    var client = orders(shop, CancellationToken.None)
    try await serve(try await listener.acceptAsync())
    if await client is Error(e) {
        print(e)
    }
    return Ok()
}
```

It prints, the three calls on one connection:

```text
42 tea
43 milk
404
```

`addresses` has no default, so a client is not compiled until its program says what it may reach:
`AddressPolicy.PublicOnly` for a client that fetches what users give it (a webhook, the picture at a link), which
refuses the addresses of the machine, of private networks, of links (`169.254.169.254`, where clouds answer a
machine with its credentials) and the others RFC 6890 reserves, in v4, v6 and v4 written in v6; `AddressPolicy.Any`
for a client of a program's own services. The policy is checked on each address a name gives, after it is looked up,
so a name that points elsewhere the second time gains nothing, and `hosts` narrows either to a list of names.

Each origin has 100 connections at most; the calls that find all of them busy are given one in the order they asked.
A connection idle for 90 s is closed, and one 5 minutes old when it is next idle, so a change of DNS reaches the
client. A connection of the pool that fails before the first byte of its answer, as one the remote closed while it
was idle does, is tried once more on a new connection when the request may be repeated: `GET`, `HEAD`, `OPTIONS`,
`PUT`, `DELETE`, and a `POST` that carries `idempotency-key`. A host is reached by Happy Eyeballs (RFC 8305): its addresses of v6 and v4 in turn, v6
first, each tried 250 ms after the one before or as soon as it fails, within `connectTimeout`. An address that says
nothing for a second is tried once more, beside the first try and from another port, and the first of the two to
connect is taken: a packet can be lost, and Windows may leave a connection without an answer when it comes from the
port of one that ended shortly before.

An address of `https` is reached over [TLS 1.3 or 1.2](./tls.md), which the client opens itself on the connection
Happy Eyeballs took, a connector's too, within what is left of `connectTimeout`. The server is checked as `tls` says:
by the system's check unless it names roots or a key to pin. The client offers the versions of `protocols` by ALPN,
`h2` before `http/1.1`, and sends the name of the host by SNI when it is a name. A new connection to a server it reached
before [comes back by a ticket](./tls.md#coming-back-by-a-ticket), and no certificate is checked again on it. A handshake that fails is `Tls`, a certificate not taken among its
reasons. A server that closes without `close_notify` ends a body of a known length, or an idle connection, with no
error; a body that ends with the close is then `Io(InvalidData)`, since a cut there could be taken for its end.

Over `https` the client speaks HTTP/2 when the server chooses `h2`, and HTTP/1.1 when it chooses `http/1.1`; over
`http` it speaks HTTP/1.1, and HTTP/2 by prior knowledge when `protocols` is `Http2` alone. An origin that speaks
HTTP/2 has one connection for its requests, which go on it at once as streams, up to the streams its server takes;
another is made when it is full. The first request to such an origin makes the connection, and those that come
while it is made wait for it rather than each making one. A stream the server did not take (`REFUSED_STREAM`, or
above the last a `GOAWAY` names) is sent again on another, whatever its method, up to eight times, at once and then
after 20 ms, twice as long each time, unless a body that is a stream was read; a connection that ended, that the
server stopped, or that is idle or old as above, is left for a new one. A body read whole, as bytes, text or JSON,
comes into one list while its call waits for the last byte, so reading one that fits in memory whole costs less
than reading it by parts. An answer let go of before all of it came resets its stream instead of reading on. A connection silent for 60 s while a request waits on it is asked with a
`PING`, and closed if no answer comes in 10 s. The rest, the request and its body, the answer, compression, the
limits and the errors, is as over HTTP/1.1.

```sg nocheck
async Result<string, HttpClientError> status(Roots ours, CancellationToken token) {
    var options = HttpClientOptions { addresses = AddressPolicy.Any }
    options.tls.roots = ours
    var api = new shared HttpClient(options)
    var answer = try await api.sendAsync(HttpRequestMessage(HttpMethod.Get, $"https://billing.internal:8443/status"), token)
    return await answer.readAllTextAsync(token)
}
```

| Signature | What it does |
|---|---|
| `HttpClient(HttpClientOptions options)` | A client; a panic for a `base` that is relative, for limits below 1, for `protocols` empty, and for protocols given in `tls` |
| `async Result<HttpAnswer, HttpClientError> sendAsync(read this, HttpRequestMessage request, read CancellationToken token)` | Sends the request through the handlers and gives its answer, whatever its status; a relative address is put on `base`, and is a panic without one |
| `async Result<HttpAnswer, HttpClientError> sendFromAsync(read this, HttpRequestMessage request, ref IAsyncReader body, read CancellationToken token)` | The same, its body read from `body`, which is [lent for the call](#a-body-that-is-lent): an open file, the body of a request the program serves, the answer of another server. A panic for a request that has a body of its own |
| `async Result<T, HttpClientError> getJsonAsync<T>(read this, Url url, read CancellationToken token)` | `GET` with `accept: application/json`, the body read as a `T`; a status that is not 2xx is `Status`, a body that is not a `T` is `Json` |
| `async Result<TOut, HttpClientError> postJsonAsync<TIn, TOut>(read this, Url url, read TIn value, read CancellationToken token)` | `POST` of `value` written as JSON, and the answer read as a `TOut` |
| `send`, `getJson`, `postJson` | `sendAsync`, `getJsonAsync` and `postJsonAsync`, waiting on the thread: called from a function that is not async, or through `Task.run` |

## `HttpClientOptions`

| Field | Default | What it is |
|---|---|---|
| `Url? base` | `null` | What a relative address is put on; absolute |
| `AddressPolicy addresses` | none: a client names it | `PublicOnly` or `Any` |
| `HashSet<string> hosts` | empty | The names the client may reach, in any case; empty for every one the policy lets it |
| `int timeout` | 30000 | Milliseconds a call may take, its body read; 0 for none |
| `int connectTimeout` | 10000 | Milliseconds to look a host up and connect |
| `int maxConnectionsPerOrigin` | 100 | The most connections of one origin, in use and idle |
| `int idleTime`, `int lifetime` | 90000, 300000 | Milliseconds a connection is kept idle, and lives |
| `int maxRedirects` | 10 | The redirects followed for one call; 0 gives a redirect as it is answered |
| `bool decompress` | `true` | Asks for a body in gzip or deflate and opens it: [compressed bodies](#compressed-bodies) |
| `HttpClientConnectionOptions connection` | the defaults | The limits of each connection |
| `List<IHttpClientHandler*> handlers` | empty | The handlers, the first given the request first |
| `IConnector*? connector` | `null` | A program's own way of connecting, in place of TCP |
| `TlsClientOptions tls` | the system's check | How the server of an `https` address is checked: `roots`, `pinnedKey`, `lowest`, and whether its `tickets` are kept; `protocols` stays empty, the client offering its own |
| `HttpProtocols protocols` | `Http1 \| Http2` | The versions of HTTP the client speaks: over `https` those the server agrees to by ALPN; over `http` HTTP/1.1, or HTTP/2 by prior knowledge when it is alone |

## `HttpRequestMessage`

A request: `HttpRequestMessage(HttpMethod.Post, url)` makes one with no headers and no body, and its public fields
`method`, `url`, `headers` (an `HttpHeaders`) and `body` are set after. `body` is an `HttpBody`, an `open union` of
`None`, `Bytes(List<byte> bytes)`, `Stream(IHttpBodyStream* reader, long? length)`, `Form(HttpFormContent form)`,
`Multipart(HttpMultipartContent parts)` ([Forms and parts sent](#forms-and-parts-sent)) and `Lent(long? length)`, which
is what a handler sees of [a body that is lent](#a-body-that-is-lent). A request that carries
`idempotency-key` says it may be sent again.

A body that is a stream is read as it is sent, in pieces of 64 KB, which grow to 256 KB while the stream fills them,
and never held whole, so a file of any size goes out in the memory of one piece. With `length` the request says `content-length`, and the stream gives exactly that
many bytes: fewer or more is `Io(InvalidInput)`, and the server sees the body cut, never a part of it as the whole,
since the last piece waits until the stream has ended. Without it the body goes in chunks. A stream that fails is
`Io` of its error, a read whose token is cancelled `Cancelled`, and the connection is closed after each.

A stream that can go back, one whose `seek` is not `NotSeekable`, is put back where it stood once it was sent, so its
request is sent again where one with bytes is: on a new connection, by a redirect of 307 and 308, by a handler that
asks again. One that cannot is read once. Its request is not sent again after a byte of it was read, whatever its
method, and a handler that does so is given `Io(NotSeekable)`, never a request with an empty body; the pool does not
take a connection its server let go of while it was idle, so such a request does not fail on one. The stream is an
`IHttpBodyStream`, an `IAsyncReader` that may go to another task, since the call runs as one:

```sg
// Lines of a log, made as they are read.
struct Lines : IHttpBodyStream {
    int count
    int made

    public async Result<nint, IoError> readBytesAsync(ref this, ref byte[] buffer, read CancellationToken token = CancellationToken.None) {
        if this.made == this.count {
            return Ok(0)
        }
        var line = $"line {this.made}\n".toString()
        var bytes = line.asBytes()
        for i in 0..bytes.length() {
            buffer[i] = bytes[i]
        }
        this.made += 1
        return Ok(bytes.length())
    }
}

async Result<void, HttpClientError> upload(int port) {
    var api = new shared HttpClient(HttpClientOptions { addresses = AddressPolicy.Any })
    var url = Url.parse($"http://127.0.0.1:{port}/log".toString()) ?? panic("not an address")
    var request = HttpRequestMessage(HttpMethod.Post, url)
    request.body = HttpBody.Stream(new Lines { count = 3, made = 0 }, null)
    var answer = try await api.sendAsync(request, CancellationToken.None)
    print(answer.status())
    print(try await answer.readAllTextAsync(CancellationToken.None))
    return Ok()
}

// A server in the same program, so that the example ends: it says how the body came, and gives it back.
async Result<void, IoError> serve(TcpStream stream) {
    var conn = HttpConnection(stream)
    while try await conn.receiveHeadAsync() {
        var chunked = conn.request().header("transfer-encoding") is not null
        var body = List<byte>()
        body.addAll($"in chunks {chunked}\n".toString().asBytes())
        var sent = try await wholeBody(ref conn)
        body.addAll(sent[..])
        try await conn.respondAsync(200, "text/plain", body[..])
    }
    try await conn.closeAsync()
    return Ok()
}

// The whole body of the request being served, read from the stream.
async Result<List<byte>, IoError> wholeBody(ref HttpConnection<TcpStream> conn) {
    var body = List<byte>()
    var reader = conn.bodyReader()
    var buffer = byte[16384](0)
    while true {
        var n = try await reader.readBytesAsync(ref buffer[..])
        if n == 0 {
            return Ok(body)
        }
        body.addAll(buffer[0..n])
    }
}

async Result<void, IoError> main() {
    var listener = try TcpListener.bind("127.0.0.1:0")
    var client = upload(listener.port())
    try await serve(try await listener.acceptAsync())
    if await client is Error(e) {
        print(e)
    }
    return Ok()
}
```

It prints:

```text
200
in chunks true
line 0
line 1
line 2

```

## A body that is lent

`sendFromAsync` reads the body of its request from a reader the program lends for as long as the call runs, so an open
file, the body of a request that is being served and the answer of another server go out without being gathered in
memory, and without a task of their own. It takes every `IAsyncReader`, one of the program's own too:

```sg
// Takes an upload and sends it on to the server that stores it, as it comes.
struct Passing : IHttpApplication {
    shared HttpClient client
    Url store

    public async Result<void, IoError> handleAsync(read this, ref HttpContext ctx) {
        ctx.request.setMaxBodyBytes(null)
        var body = ctx.request.bodyReader()
        // Not `ctx.aborted`: an upload that came whole is stored, also when its client has closed by then.
        var token = CancellationToken.None
        match await this.client.sendFromAsync(HttpRequestMessage(HttpMethod.Put, this.store.clone()), ref body, token) {
            Ok(answer) => {
                try await ctx.response.beginAsync(answer.status(), "text/plain", answer.remainingBytes())
                try await ctx.response.writeFromAsync(ref answer)
                _ = await answer.closeAsync()
                return await ctx.response.endAsync()
            }
            Error(_) => return await ctx.response.respondAsync(502, "text/plain", "the store did not answer".asBytes())
        }
    }
}

// The server that stores: it counts here.
struct Store : IHttpApplication {
    public async Result<void, IoError> handleAsync(read this, ref HttpContext ctx) {
        var body = ctx.request.bodyReader()
        var buffer = byte[16384](0)
        long size = 0
        while true {
            var n = try await body.readBytesAsync(ref buffer[..], ctx.aborted)
            if n == 0 {
                break
            }
            size += n
        }
        return await ctx.response.respondAsync(201, "text/plain", $"{size} bytes stored".toString().asBytes())
    }
}

async Result<void, IoError> run(HttpServer<Store> store, CancellationToken token) {
    return await store.runAsync(token)
}

// Sends a file, lent from here.
async Result<void, IoError> ask(shared HttpClient api, int port, CancellationSource stop) {
    var folder = try await Directory.createTempAsync()
    var path = Path.join(folder, "film")
    try await File.writeBytesAsync(path, List<byte>.repeat(7, 3000000))
    var film = try await File.openAsync(path)
    var to = Url.parse($"http://127.0.0.1:{port}/films/7".toString()) ?? panic("not an address")
    match await api.sendFromAsync(HttpRequestMessage(HttpMethod.Put, to), ref film, CancellationToken.None) {
        Ok(answer) => print($"{answer.status()} {await answer.readAllTextAsync(CancellationToken.None) ?? "?"}")
        Error(e) => print($"{e}")
    }
    // The file stands at its start again.
    print($"{film.remainingBytes() ?? 0} bytes to read")
    stop.cancel()
    return await Directory.deleteAllAsync(folder)
}

async Result<void, IoError> main() {
    var api = new shared HttpClient(HttpClientOptions { addresses = AddressPolicy.Any })
    var stop = CancellationSource()
    var store = HttpServer(Store {}, HttpServerOptions { stopOnSignals = false })
    try store.listen("127.0.0.1:0")
    var behind = Url.parse($"http://127.0.0.1:{store.ports()[0]}/".toString()) ?? panic("not an address")
    var front = HttpServer(Passing { client = share api, store = behind }, HttpServerOptions { stopOnSignals = false })
    try front.listen("127.0.0.1:0")
    var token = stop.token()
    var client = ask(api, front.ports()[0], stop)
    var storing = run(store, token.clone())
    try await front.runAsync(token)
    try await storing
    return await client
}
```

```text
201 3000000 bytes stored
3000000 bytes to read
```

- **The length** is what `body.remainingBytes()` tells, from where the reader stands; it goes as `content-length`, and
  as many bytes are sent, also of a file that grows meanwhile. A reader that does not tell sends its body in chunks. One
  that ends before its length is `Io(InvalidInput)`. Over `http` the system sends an open file itself, where it can.
- **Where the reader stands.** When the call has ended, also with an error, the reader is back where it stood. So the
  body goes out whole on a new connection, by a redirect of 307 and 308 and for a handler that asks again, and the
  program may send it to another server. That takes a reader that goes back (`seek`): an open file, a `MemoryReader`
  and the body of a request that is [kept](#a-body-read-more-than-once) do. Any other is read once, as the stream of
  an `HttpBody.Stream` is.
- **The body of a request** that is not kept can be lent once. Lent again after a byte of it was read, it is a panic that
  names `keepBody`, before the second server is asked. `HttpClientError.Connect` says that nothing was read, so after it
  the next server may be asked.
- **The handlers** see `HttpBody.Lent(length)` in the request, `null` for a length that is not told. One may put another
  body in its place, and the lent one is then not read.

## Forms and parts sent

A form of `application/x-www-form-urlencoded` is an [`HttpFormContent`](#httpformcontent), and parts of
`multipart/form-data` an [`HttpMultipartContent`](#httpmultipartcontent): the request takes one as
`HttpBody.Form(form)` or `HttpBody.Multipart(parts)`, and the client puts its type on the request, the boundary of
the parts in it, in place of a `content-type` the program set. The boundary is 60 hex digits from 30 random bytes,
and no part is searched for it: the chance that a part holds it is one in 2^240.

A form is encoded as a browser encodes one: a space is `+`; a letter, a digit and `*-._` stay; every other byte is
`%XX`. A name and a file name of a part go in quotes, `"` and `\` after a `\`, and a control byte, CR and LF
among them, as `%XX`, so that no name ends the header it is in; the other bytes go as they are, UTF-8. A file of
the disk is opened when the request is sent and read as it goes, never held whole, to the size the system gave
before the head went: a file whose size changes on the way is `Io(InvalidInput)`, one that cannot be opened `Io`
of its error, a folder `Io(IsDirectory)`. Parts that are not streams, and streams with a length, say
`content-length`; a stream without one sends the body in chunks. A form and parts are sent again on a redirect of
307 or 308, or on a new connection, as bytes are, each file opened again, unless a stream among the parts is read
once.

```sg
// A server in the same program, so that the example ends: it says what it read.
struct Show : IHttpApplication {
    public async Result<void, IoError> handleAsync(read this, ref HttpContext ctx) {
        var said = string.withCapacity(200)
        var parts = ctx.request.multipartReader()
        while try await parts.nextAsync() {
            if parts.fileName() is null {
                var value = try await parts.readTextAsync()
                said.write($"{parts.name()} = {value}\n")
                continue
            }
            var buffer = byte[16384](0)
            long size = 0
            while true {
                var n = try await parts.readBytesAsync(ref buffer[..], ctx.aborted)
                if n == 0 {
                    break
                }
                size += n
            }
            said.write($"{parts.name()}: {parts.fileName() ?? ""}, {parts.contentType() ?? ""}, {size} bytes\n")
        }
        return await ctx.response.respondAsync(200, "text/plain", said.asBytes())
    }
}

async Result<void, HttpClientError> upload(int port, string path, CancellationSource stop) {
    var api = new shared HttpClient(HttpClientOptions { addresses = AddressPolicy.Any })
    var parts = HttpMultipartContent()
    parts.addText("title", "holiday")
    // A type written here holds no control, so it is no error.
    _ = parts.addFile("photo", "beach.jpg", "image/jpeg", path)
    var url = Url.parse($"http://127.0.0.1:{port}/upload".toString()) ?? panic("not an address")
    var request = HttpRequestMessage(HttpMethod.Post, url)
    request.body = HttpBody.Multipart(parts)
    var answer = try await api.sendAsync(request, CancellationToken.None)
    print(answer.headers().get("content-type") ?? "")
    print(try await answer.readAllTextAsync(CancellationToken.None))
    stop.cancel()
    return Ok()
}

async Result<void, IoError> main() {
    var path = try await File.createTempPathAsync()
    try await File.writeBytesAsync(path, byte[150000](7)[..])
    var server = HttpServer(Show {}, HttpServerOptions { stopOnSignals = false })
    try server.listen("127.0.0.1:0")
    var stop = CancellationSource()
    var token = stop.token()
    var client = upload(server.ports()[0], path.clone(), stop)
    try await server.runAsync(token)
    if await client is Error(e) {
        print(e)
    }
    try await File.deleteAsync(path)
    return Ok()
}
```

It prints:

```text
text/plain
title = holiday
photo: beach.jpg, image/jpeg, 150000 bytes

```

## `HttpFormContent`

A form, its names and values in the order they are added, as .NET's `FormUrlEncodedContent`.

| Signature | What it does |
|---|---|
| `HttpFormContent()` | A form with no values |
| `void add(ref this, read string name, read string value)` | The value after the others; a name may come more than once |

## `HttpMultipartContent`

Parts of `multipart/form-data` (RFC 7578), in the order they are added, as .NET's `MultipartFormDataContent`. Each
part with a file name has a type, `application/octet-stream` when `type` is empty; a `type` with a control other
than a tab is `HttpHeaderError.InvalidValue`, and the part is not added. No `filename*` is written: RFC 7578 asks
not to, and a server of `std.http` refuses it.

| Signature | What it does |
|---|---|
| `HttpMultipartContent()` | No parts, and a new boundary |
| `void addText(ref this, read string name, read string value)` | A part of text, without a file name or a type |
| `Result<void, HttpHeaderError> addBytes(ref this, read string name, read string fileName, read string type, read byte[] bytes)` | A file of these bytes, held whole |
| `Result<void, HttpHeaderError> addFile(ref this, read string name, read string fileName, read string type, read string path)` | The file at `path`, opened when the request is sent and read as it goes, its size its length |
| `Result<void, HttpHeaderError> addStream(ref this, read string name, read string fileName, read string type, IHttpBodyStream* reader, long? length)` | A file read from `reader` as it is sent, as `HttpBody.Stream` is: with `length` exactly so many bytes; read once |

## Redirects

The client follows an answer of 301, 302, 303, 307 or 308 to the address its `location` names, relative ones
resolved against the address that answered, up to `maxRedirects` times in one call; one more is
`TooManyRedirects`, and a `location` that is not an address is `Protocol`. Each address is checked as the first
is, against `addresses` and `hosts`, and the whole way is within `timeout`. The handlers see the first request
and the last answer, and `answer.url()` says where the answer came from.

- **The method.** 301 and 302 make a `POST` a `GET`, and 303 every method but `GET` and `HEAD`; the body is then
  dropped, with every `content-` header. 307 and 308, and 301 and 302 of another method, send the method and the
  body again.
- **Who the caller is.** When the scheme, the host or the port changes, `authorization`, `proxy-authorization`,
  `cookie` and `cookie2` are dropped, and not given back on a later step. The other headers go on; no `referer`
  is added.
- **Given as answered.** A redirect from `https` to `http`, one with no `location`, and one that would send again a
  body that is read once (a stream that does not go back, in its place, lent or among the parts) are not followed: the
  call gives the 3xx answer itself. So does any redirect when `maxRedirects` is 0.
- **The fragment.** An address with a fragment keeps it when `location` names none.

```sg nocheck
async Result<void, HttpClientError> moved(Url old, CancellationToken token) {
    var api = new shared HttpClient(HttpClientOptions { addresses = AddressPolicy.PublicOnly })
    var answer = try await api.sendAsync(HttpRequestMessage(HttpMethod.Get, old), token)
    print($"{answer.status()} from {answer.url()}")
    _ = await answer.closeAsync()
    return Ok()
}
```

## Compressed bodies

The client asks for a body in gzip or deflate with `accept-encoding: gzip, deflate`, and opens what comes in one of
them, so that what reads the answer reads the body as it was before it was compressed, as Go's client does.
It asks once for a call, and on every redirect of it; not when the request names an `accept-encoding` of its own,
whose answer is given as it came, nor when it asks for a `range`, nor for `HEAD`, nor when `decompress` is
`false`.

- **What is opened.** A body whose `content-encoding` is `gzip` (or `x-gzip`) or `deflate`, one coding alone, on
  an answer that has one. Deflate is zlib's format, as RFC 9110 names it, or bare DEFLATE, which some servers
  send: the first two bytes tell them apart. Its `content-encoding` and `content-length` are taken from
  `headers()`, since they say what came, not what is read. Any other coding, `br` or two of them, is given as it
  came, with its headers; a handler may open it ([An answer over another](#an-answer-over-another)).
- **Bounded.** `readAllBytesAsync` and those that read the body whole count what it opens into, and what came of
  it, against `maxBodyBytes`: a few kilobytes that would open into gigabytes are `TooLarge` at 4 MB. Read as a
  stream, a body is bounded by what its reader takes, and what the client holds for it stays at a few hundred kilobytes.
- **Broken.** A body that does not open, changed, cut short or followed by more, is `Io(InvalidData)`, at its
  first byte that does not, after those before it; its connection is closed, not given back.

```sg nocheck
async Result<void, HttpClientError> page(Url url, CancellationToken token) {
    var api = new shared HttpClient(HttpClientOptions { addresses = AddressPolicy.PublicOnly })
    var answer = try await api.sendAsync(HttpRequestMessage(HttpMethod.Get, url), token)
    // Opened, if it came compressed: no `content-encoding` is left to look at.
    var text = try await answer.readAllTextAsync(token)
    print($"{text.length()} characters")
    return Ok()
}
```

## `HttpAnswer`

The answer to a request, an `IAsyncReader` and an `IReader` of its body, and an `IClosable`: what holds one reads
its body whole or closes it. Its connection goes back to the pool when the body is read whole, by the read that finds
its end, or when it is closed with what is left of its body read within 2 s and 64 KB; otherwise the connection is
closed, as it is when a task that holds the answer panics under a `TaskGroup`.

| Signature | What it does |
|---|---|
| `HttpAnswer(int status, HttpHeaders headers, List<byte> body)` | An answer made in memory, as a handler or a test gives one |
| `HttpAnswer.reading(int status, HttpHeaders headers, IHttpBodyStream* body, Url? address = null)` | An answer whose body is read from `body` as it is asked for ([An answer over another](#an-answer-over-another)); `address` is what `url()` gives, `null` for the request's |
| `int status(read this)` | The status: 200, 404 |
| `read Url url(read this)` | The address that answered, after the redirects; an answer a handler made with no address takes the request's as the handler gives it back, and is a panic before |
| `read HttpHeaders headers(read this)` | The headers, their names in lower case; a value that is not UTF-8 is empty |
| `readBytesAsync(ref this, ref byte[] buffer, read CancellationToken token)`, `readBytes` | The body as a stream, opened when it came compressed; 0 at its end |
| `long? remainingBytes(read this)` | How many bytes of the body are still to come: what `content-length` said, less what was read; `null` for a body in chunks, one that lasts until the connection closes, and one that is opened as it is read |
| `async Result<List<byte>, HttpClientError> readAllBytesAsync(this, read CancellationToken token)`, `readAllBytes(this)` | The whole body, up to the `maxBodyBytes` of the client's connections (`TooLarge` past it), 4 MB for an answer no client gave |
| `readAllTextAsync(this, token)`, `readAllText(this)` | The whole body as UTF-8; `Io(InvalidText(position))` when it is not |
| `readJsonAsync<T>(this, token)`, `readJson<T>(this)` | The whole body read as a `T`; a status that is not 2xx is `Status` |
| `async Result<void, IoError> closeAsync(this)`, `close(this)` | Lets the answer go, its body unread |

## Handlers and connectors

A handler wraps the sending, as .NET's `DelegatingHandler` does: it may change the request, answer it itself, or
give it on. The handlers are a list of the options, the first given the request first; the last gives it to the
pool.

```sg
struct Bearer : IHttpClientHandler {
    string secret

    public async Result<HttpAnswer, HttpClientError> sendAsync(read this, ref HttpRequestMessage request, read NextHandler next, read CancellationToken token) {
        _ = request.headers.set("authorization", $"Bearer {this.secret}".toString())
        return await next.sendAsync(ref request, token)
    }
}

// Answers `/me` itself, in memory: no connection is made.
struct Canned : IHttpClientHandler {
    public async Result<HttpAnswer, HttpClientError> sendAsync(read this, ref HttpRequestMessage request, read NextHandler next, read CancellationToken token) {
        if request.url.path() == "/me" {
            var said = (request.headers.get("authorization") ?? "").clone()
            var body = List<byte>()
            body.addAll(said.asBytes())
            return Ok(HttpAnswer(200, HttpHeaders(), body))
        }
        return await next.sendAsync(ref request, token)
    }
}

async Result<void, HttpClientError> main() {
    var handlers = List<IHttpClientHandler*>()
    handlers.add(new Bearer { secret = "s3" })
    handlers.add(new Canned {})
    var api = new shared HttpClient(HttpClientOptions { addresses = AddressPolicy.PublicOnly, handlers = handlers })
    var answer = try await api.sendAsync(HttpRequestMessage(HttpMethod.Get, $"https://api.example.com/me"), CancellationToken.None)
    print(try await answer.readAllTextAsync(CancellationToken.None))
    return Ok()
}
```

It prints:

```text
Bearer s3
```

An `IConnector` connects in place of TCP: `async Result<IStream*, IoError> connectAsync(read this, SocketAddress to,
read Url origin, read CancellationToken token)`. It is given an address the client looked up and checked against its
policy, and the origin it is for; Happy Eyeballs is the client's. It is called once more for an address it has not
connected to in a second, while the first call still runs, and the call that is not needed has its token cancelled.
It gives bytes alone: for `https` the client
opens TLS over what it gives, and checks the server.

### An answer over another

A handler may give an answer whose body it reads itself, over the body of the one it got: to open a coding `std` does
not know, to count the bytes that come, or to keep a copy. It writes an `IHttpBodyStream` that owns the answer it
wraps, and gives `HttpAnswer.reading` over it:

```sg
// The body of an answer, its small letters given as capitals.
struct Capitals : IHttpBodyStream {
    HttpAnswer inner

    public async Result<nint, IoError> readBytesAsync(ref this, ref byte[] buffer, read CancellationToken token = CancellationToken.None) {
        var n = try await this.inner.readBytesAsync(ref buffer, token)
        for i in 0..n {
            if buffer[i] >= 97 && buffer[i] <= 122 {
                buffer[i] -= 32
            }
        }
        return Ok(n)
    }
}

struct Shouts : IHttpClientHandler {
    public async Result<HttpAnswer, HttpClientError> sendAsync(read this, ref HttpRequestMessage request, read NextHandler next, read CancellationToken token) {
        var answer = try await next.sendAsync(ref request, token)
        var status = answer.status()
        var headers = answer.headers().clone()
        var url = answer.url().clone()
        return Ok(HttpAnswer.reading(status, headers, new Capitals { inner = answer }, url))
    }
}

// Answers in memory, in place of a server.
struct Greets : IHttpClientHandler {
    public async Result<HttpAnswer, HttpClientError> sendAsync(read this, ref HttpRequestMessage request, read NextHandler next, read CancellationToken token) {
        _ = next
        _ = token
        var body = List<byte>()
        body.addAll($"hello from {request.url.path()}".toString().asBytes())
        return Ok(HttpAnswer(200, HttpHeaders(), body))
    }
}

async Result<void, HttpClientError> main() {
    var handlers = List<IHttpClientHandler*>()
    handlers.add(new Shouts {})
    handlers.add(new Greets {})
    var api = new shared HttpClient(HttpClientOptions { addresses = AddressPolicy.PublicOnly, handlers = handlers })
    var answer = try await api.sendAsync(HttpRequestMessage(HttpMethod.Get, $"https://api.example.com/me"), CancellationToken.None)
    print(try await answer.readAllTextAsync(CancellationToken.None))
    return Ok()
}
```

It prints:

```text
HELLO FROM /ME
```

- **The connection** goes back to the pool when the stream reads the answer it wraps to its 0; the stream has nothing
  to close. When the answer over it is closed, up to 64 KB of the stream are read in 2 s to reach that end.
- **A coding** a handler opens is asked for by the handler, which sets `accept-encoding` on the request; the client
  then opens nothing itself. The handler takes `content-encoding` and `content-length` from the headers it gives on,
  since they say what came. A body that does not open is an `IoError` of the stream, `InvalidData`.
- **The limits** are the client's: `maxBodyBytes` holds what the stream gives, so a small body that opens into
  gigabytes is `TooLarge` when it is read whole, and the reads end with the time of the call.
- **A stream of the program's own**, a file or a cache, is given the same way, with no answer under it.

## `HttpClientConnection`

The client's side of one connection, the twin of `HttpConnection`: a program sends a request, reads the head of
its answer where it lies in the connection's block, and reads the body as a stream or whole. It has no pool and
connects to nothing: it is given a stream that is open, and `HttpClient` is built on it.

```sg
async Result<void, HttpClientError> fetch(TcpStream stream, CancellationToken token) {
    var conn = HttpClientConnection(stream)
    Url url = $"http://shop.example.com/orders/{42}"
    var headers = HttpHeaders()
    _ = headers.add("accept", "text/plain")
    if try await conn.sendAsync(HttpMethod.Get, url, headers, "".asBytes(), token) {
        try await conn.receiveHeadAsync(token)
        print(conn.answer().status())
        try await conn.receiveBodyAsync(token)
        print(string.fromUtf8(conn.body()) ?? "")
    }
    _ = await conn.closeAsync()
    return Ok()
}

// A server in the same program, so that the example ends: it answers with the path it was asked for.
async Result<void, IoError> serve(TcpStream stream) {
    var conn = HttpConnection(stream)
    while try await conn.receiveHeadAsync() {
        var path = conn.request().target().clone()
        try await conn.respondAsync(200, "text/plain", path.asBytes())
    }
    try await conn.closeAsync()
    return Ok()
}

async Result<void, IoError> main() {
    var listener = try TcpListener.bind("127.0.0.1:0")
    var client = try await TcpStream.connectAsync($"127.0.0.1:{listener.port()}".toString())
    var server = serve(try await listener.acceptAsync())
    if await fetch(client, CancellationToken.None) is Error(e) {
        print($"the client failed: {e}")
    }
    try await server
    return Ok()
}
```

It prints:

```
200
/orders/42
```

| Signature | What it does |
|---|---|
| `HttpClientConnection<S>(S stream, HttpClientConnectionOptions options = HttpClientConnectionOptions {})`, `where S : IStream` | A connection over `stream`, which it owns, with the limits of `options` |
| `async Result<bool, HttpClientError> sendAsync(ref this, read HttpMethod method, read Url url, read HttpHeaders headers, read byte[] body, read CancellationToken token)` | Sends a request with its body, which may be empty: `true` once it is sent, `false` when the connection carries no more requests, and nothing is sent |
| `async Result<bool, HttpClientError> beginAsync(ref this, read HttpMethod method, read Url url, read HttpHeaders headers, long? length, read CancellationToken token)` | Starts a request whose body is sent in parts: of `length` bytes with `content-length`, or, with `null`, in chunks |
| `async Result<void, HttpClientError> writeAsync(ref this, read byte[] part, read CancellationToken token)` | A part of it; an empty part sends nothing |
| `async Result<void, HttpClientError> writeFromAsync(ref this, ref IAsyncReader source, long? length, read CancellationToken token)` | A part of it taken from a stream: all `source` has, or, with a number, exactly so many bytes of it; its rules are [the answer's](#an-answer-from-a-stream), its `InvalidInput` and the errors of the source being `Io`. Once the server has answered, nothing more is read of the source |
| `async Result<void, HttpClientError> endAsync(ref this, read CancellationToken token)` | Ends it and sends what waits; `Io(InvalidInput)` for a body begun with a length and not all sent |
| `async Result<void, HttpClientError> receiveHeadAsync(ref this, read CancellationToken token)` | Reads the head of the answer, past answers of 1xx |
| `HttpAnswerHead<S> answer(read this)` | The head of the answer, where it lies, until the next request is sent; a panic when there is none |
| `async Result<nint, IoError> readBytesAsync(ref this, ref byte[] buffer, read CancellationToken token = None)` | Reads bytes of the body, 0 at its end, as an [`IAsyncReader`](./files.md#the-contracts-of-a-stream) does; a failure is an `IoError`, and `error()` tells it whole |
| `async Result<void, HttpClientError> receiveBodyAsync(ref this, read CancellationToken token)` | Reads the body whole, `maxBodyBytes` at most |
| `long? remainingBytes(read this)` | How many bytes of the body of the answer are still to come, `null` for one in chunks or that lasts until the connection closes |
| `read byte[] body(read this)` | The body `receiveBodyAsync` read |
| `HttpClientError? error(read this)` | The failure that ended the connection, which every call after it gives again; `null` while there is none |
| `void closeAfterAnswer(ref this)` | The next request says `connection: close`, and none is sent after its answer |
| `async Result<void, IoError> closeAsync(this)` | Closes the stream |

Each has a version that waits on the thread, without `Async` and without a token: `send`, `begin`, `write`, `end`,
`receiveHead`, `readBytes`, `receiveBody`, `close`. They have no time limits, and send no `expect`, having no time
to wait for its answer.

The connection writes `host` from the address, `content-length` for a body and for an empty one of `POST`, `PUT`
and `PATCH`, `transfer-encoding: chunked` for a body begun without a length, and `connection: close` after
`closeAfterAnswer`, and `expect: 100-continue` for a large body. A header of the program that names one of those, or
`connection`, `upgrade`, `te`, `trailer`, `keep-alive` or `proxy-connection`, is `HttpClientError.Header(name)`, and
nothing is sent. A body of 16 KB or more goes out as it lies, after the head, in one send of pieces.

A body of 1 MB or more, and one begun with no length or a length of 1 MB or more, goes after the server's `100
Continue`: the head says `expect: 100-continue` and goes alone, and the body follows when `100 Continue` comes, or
after a second with nothing from a server that does not know `expect`, as curl's does. A server that refuses the
request answers first, 413 for a body too large, 401 or a redirect, and the body is not sent: `sendAsync` gives
`true`, `receiveHeadAsync` reads the answer as any other, and the connection carries no more. A send that the server
breaks off, as one does that answers and stops reading, fails no call either: nothing more is sent and the answer
that came is read; when none came, `receiveHeadAsync` gives the failure of the send. Windows throws away an answer
not read once the server resets the connection, so there the wait for `100 Continue` is what keeps it. The address is absolute: a relative one is put on a base
first, with `base.resolve(url)`; sending a relative one is a panic, and so is a method `CONNECT` or `TRACE`, which a
client sends none of.

A request is sent once the answer before it is read: sending first is a panic. A body nobody read is let go of
before the next request, up to 64 KB; past that, the connection carries no more and `sendAsync` gives `false`. So it
does after an answer that says `connection: close`, one of HTTP/1.0 without `keep-alive`, one whose body has no
length and lasts until the remote closes, and one after which the remote sent more than its answer: those bytes are
nobody's.

An answer is read strictly. `content-length` with `transfer-encoding`, two lengths that differ, a coding but
`chunked` alone, a folded line, a bare CR, a line that does not end as the status line does, a status `101`, and a
version but 1.x are `Protocol`, and the connection carries no more: a proxy before the client that read such an
answer another way would put the rest of it at the head of the next. Bytes that cannot begin `HTTP/1.`, as a server
of another protocol greets with, are `Protocol` as they come, without a wait for the end of their line. The remote closing before the first byte of an
answer, as it does with a connection it kept idle too long, is `Io(ConnectionReset)`; within an answer, `Protocol`.

## `HttpAnswerHead`

What `conn.answer()` gives: a view of the head in the connection's block, `HttpAnswerHead<from conn, S>`.

| Signature | What it does |
|---|---|
| `int status(read this)` | The status: 200, 404 |
| `read string reason(read this)` | The words after the status, as written; empty when there are none or they are not UTF-8 |
| `int minorVersion(read this)` | 0 for HTTP/1.0, 1 for HTTP/1.1 |
| `read byte[]? header(read this, read string name)` | The value of the first header of this name, in any case, without the spaces around it; `null` when there is none |
| `nint headerCount(read this)` | How many headers there are |
| `read string headerName(read this, nint i)` | The name of header `i`, as written; a panic outside `0..headerCount()` |
| `read byte[] headerValue(read this, nint i)` | The value of header `i` |
| `bool hasBody(read this)` | Whether a body comes: not for an answer to `HEAD`, nor for 204 and 304 |

## `HttpClientConnectionOptions`

| Field | Default | What it is |
|---|---|---|
| `int maxHeadBytes` | 65536 | The most bytes of the head of an answer, and of the trailers after a body in chunks |
| `int maxHeaders` | 100 | The most headers |
| `long maxBodyBytes` | 4194304 | The most bytes of a body read whole; a body read as a stream has no limit but the program's |
| `int idleTimeout` | 30000 | Milliseconds an async read may wait for a byte, and a write for its bytes to be taken in; 0 for none |

## `HttpClientError`

An `open union`: `Io(IoError error)`, a read or a write failing after the connection was made, of the stream or
of a file or a stream of the body; `Timeout`, the remote silent past `idleTimeout`; `Cancelled`, the call's token cancelled; `TooLarge`, past a limit of the options; `Protocol`, the
remote broke HTTP; `Header(string name)`, a header the connection writes itself given with a request;
`Connect(HttpConnectError error)`, a host the client could not connect to;
`Status(int status)`, an answer that is not 2xx where a value was asked for; `Refused`, an address the policy or
the list of hosts does not let the client reach, without saying which; `Json(JsonError error)`, a body that is not
the value asked for; `Tls(TlsError error)`, a handshake of TLS that failed, its certificate not taken among them;
`TooManyRedirects`, more redirects than `maxRedirects`.
`HttpClient` gives `Timeout` when the time of a call or of connecting is gone. More kinds
come, so a `match` ends in `_`. `print` writes it in words.

`Io` is the only variant that holds an `IoError` alone, so in a function that gives `HttpClientError` a `try` on a
file or a stream gives `Io`.

## `HttpConnectError`

Why the client could not connect to a host: its field `IoError cause` is `HostNotFound` when the name has no address,
else why the last address tried refused, `ConnectionRefused` for one. A handler or a connector of the program's own makes one with
`HttpConnectError { cause = e }`.

## `Url`

An address of HTTP (RFC 3986): `http` or `https` with a host, or a relative address, a path, a query and a
fragment, that `resolve` puts on an absolute one. A `$"..."` given where a `Url` is asked for makes one, each
value encoded for the part of the address it lands in, so that no value adds a segment, a parameter or a
fragment, or changes the host:

```sg
void main() {
    var name = "a/../b"
    var status = "x&admin=1"
    Url url = $"https://shop.example.com/users/{name}/orders?status={status}"
    print(url)
    print(url.path())
    match url.segment("..") {
        Ok(next) => print(next)
        Error(error) => print(error)
    }
    match Url.parse("https://admin:secret@shop.example.com/") {
        Ok(parsed) => print(parsed)
        Error(error) => print(error)
    }
}
```

It prints:

```text
https://shop.example.com/users/a%2F..%2Fb/orders?status=x%26admin%3D1
/users/a%2F..%2Fb/orders
a segment of the path is empty, . or ..
an address has no user's part
```

| Signature | What it does |
|---|---|
| `Url url = $"..."` | Each value encoded as `Percent.encode` does, in the path, a name or a value of the query, and the fragment; a letter is taken (`{price:F2}`). A `Url` at the start gives its origin and path (`$"{api}orders/{id}"`), one elsewhere is a value (`?next={url}`). A panic, at the template: a value in the scheme, the host or the port; a width; a template whose own text is not an address; a value that is a whole segment of the path and is `""`, `.` or `..` |
| `Result<Url, UrlError> Url.parse(read string text)` | The address a text writes, checked and never encoded: see below |
| `read string asString(read this)` | The whole address as it is sent, what `print` writes, lent and not copied |
| `bool isAbsolute(read this)` | Whether it has a scheme and a host |
| `read string scheme(read this)`, `read string host(read this)` | `https`, `shop.example.com`, in lower case; a v6 host without its brackets; empty for a relative address |
| `int port(read this)` | The port written, or the scheme's own, 443 or 80; 0 for a relative address |
| `read string path(read this)`, `read string queryText(read this)`, `read string fragment(read this)` | As they are written, encoded; the query without its `?`, the fragment without its `#`; empty when there is none. An absolute address has a path of `/` at least |
| `read string origin(read this)`, `read string target(read this)` | `https://shop.example.com:8443`; `/path?query`, what a request asks for |
| `Url resolve(read this, read Url relative)` | The address `relative` names from this one, as a link is followed (RFC 3986, 5.2), `.` and `..` taken away; a panic when this one is relative |
| `Result<Url, UrlError> segment<T>(read this, read T value)` | One more segment at the end of the path, encoded, the query and the fragment kept; `DotSegment` for a value written `""`, `.` or `..`. A value from a user goes onto an address this way, so that its mistake is an error |
| `Url query<T>(read this, read string name, read T value)` | `name=value` added at the end of the query, each encoded |
| `==`, `clone()`, `print` | Equal when written the same; the address as it is sent |

`Url.parse` takes `http` and `https` alone and refuses what is not an address rather than encoding it: a
space, `\`, `<`, `>`, `"`, a control or a byte beyond ASCII; a `%` without two hex digits; a user's part
(`user:password@`), since a password in an address reaches logs and histories; a v4 host written any way but
four numbers (`127.1`, `0x7f.0.0.1` and `0177.0.0.1`, which a system reads as `127.0.0.1`, and a name whose
last label is a number); a v6 zone; a port outside 1 to 65535; and a relative address that starts with `//`,
which names another host. The scheme and the host are kept in lower case, the scheme's own port is left out,
so that one address is written one way.

A value that fills a segment of the path alone and is `..` is not changed by encoding, since `.` may stand in
an address, and a server reads `/users/../orders` as `/orders`; `%2E%2E` is read the same way by servers that
follow RFC 3986, and an empty segment is cleaned away by many. A template refuses the three with a panic; a value
that is part of a segment (`{name}.json`) is free, and `segment` gives the three back as an error.

## `UrlError`

`Scheme`, `UserPart`, `Host`, `Port`, `Character`, `Escape`, `DotSegment`: an `open enum`, so a `match`
outside `std` ends in `_`, printed in words (`the scheme is not http or https`).

## `HttpHeaders`

The headers of a request or an answer, in the order they were added; a name may come more than once.

| Signature | What it does |
|---|---|
| `HttpHeaders HttpHeaders.create()` | No headers |
| `Result<void, HttpHeaderError> add(ref this, read string name, read string value)` | A header after the others |
| `Result<void, HttpHeaderError> set(ref this, read string name, read string value)` | The header with this value alone: the others of the name taken away, the new one where the first was |
| `read string? get(read this, read string name)` | The value of the first of the name, in any case; `null` when there is none |
| `List<string> getAll(read this, read string name)` | The values of every one of the name |
| `bool has(read this, read string name)`, `bool remove(ref this, read string name)` | Whether one has the name; takes them all away, `true` when there was one |
| `nint count(read this)`, `read string name(read this, nint i)`, `read string value(read this, nint i)` | Header `i`, in order |

A name is a token and is kept in lower case, as HTTP/2 sends it. A value is kept without the spaces and tabs
around it, and holds no control but a tab: a value from a user that holds a CR or an LF would end the header
and start another, so it is `InvalidValue` where it is added, not a header nobody wrote.

## `HttpHeaderError`

`InvalidName`, a name that is not a token (empty, or with a space, `:`, a control or a byte beyond ASCII);
`InvalidValue`, a value with a control other than a tab; `InvalidCookie`, a [cookie](#cookies) whose name is not a
token, or whose path or domain holds a `;` or a control; `InvalidRedirect`, a [redirect](#redirects) to what is
not a path of this site or, away from it, not an address of `http` or `https`; `InvalidHost`, a host a link wrote
that the head of a request would not carry; or `InvalidPath`, a path that does not start with `/`, or a path base
that is not segments of one. An `open enum`, printed in words.

## `HttpMethod`

`Get`, `Head`, `Post`, `Put`, `Delete`, `Options`, `Patch`, and `Other(string token)` for the rest, written as
it is sent: methods are told apart by case. An `open union`, matched by name: `if req.method() is Get or Head`.
`HttpMethod.parse(token)` gives the method a token names, or `null` when the text is not a token; `print`
writes the token.

## Not here yet

For the client: a certificate of its own, trying again, and bodies in Brotli and zstd. For the server: a form read into
a struct, and WebSocket.
