# The HTTP server

*Part 5 of [the foundation](README.md). Written on 7 December 2026, before any of it is built. Nothing here is
decided until the part starts and this page is gone over together (choice
[3069](../../decisions/2026-12-07.md#the-tagline-and-the-foundation)); the proposals are numbered on this page,
and get the numbers of choices then. It is the layer of Kestrel: what takes connections, keeps the limits and
stops. The layer of ASP.NET Core above it, the context of a request as a program sees it, the pipeline, the state
and the services of a program, is [`http-framework.md`](http-framework.md), part 6; TLS is part 12,
HTTP/2 and WebSocket part 15. Gone over when the part started, on 13 December 2026 ([choices 3423 to
3429](../../decisions/2026-12-13.md#the-server)): the application's call is `handleAsync`, given a context of parts
whose answer takes no token (proposals 1 and 15); `runAsync` takes a token always, and the signals stop it unless a
program says not (proposal 4); the limits of proposal 9 are set again; a request's token is cancelled when its client
goes (proposal 16); the stop is proposal 20's; the body is read as a stream or in two steps whole (proposal 17); and
the first slice is three pull requests, the first built: the server, its context, TCP and the machine's sockets,
`serveConnectionAsync`, errors and panics, and the stop. The second built the limits of proposals 9 and 10
([choices 3430 to 3432](../../decisions/2026-12-13.md#the-limits-of-the-server)): the rates named as Kestrel names
them, each with its own grace; a number of connections past the system's held to it; 16384 on Windows; and each
wait given its time by the rate, without the heartbeat of proposal 9, which waits for the measurements. The third is
two: the first built the token of proposal 16 ([choices 3433 to
3437](../../decisions/2026-12-13.md#the-client-that-goes)), told by the loop of the network for a listener's
connection, Windows asking its driver for the close rather than posting a read of no bytes; a request that came whole
is served and answered whether or not its client has closed by then ([choice
4688](../../decisions/2027-01-01.md#a-request-that-came-whole-is-served-though-its-client-has-gone)). The second built the body as a stream (proposal 17, [as
built](../../decisions/2026-12-13.md#the-body-as-a-stream)), its limit set for each request, held to the rate alone,
the data of a chunk given where it lies. Proposals 6 and 11 wait for the measurements before the preview. The other
proposals stand as written.*

**On this page:** [What it is for](#what-it-is-for) · [Where SG stands](#where-sg-stands) ·
[How others do it](#how-others-do-it) · [The server](#the-server) ·
[Listeners and transports](#listeners-and-transports) · [Middleware of a connection](#middleware-of-a-connection) ·
[Limits](#limits) · [The memory of a connection](#the-memory-of-a-connection) ·
[The slowest answers](#the-slowest-answers) · [What the application is given](#what-the-application-is-given) ·
[Stopping gracefully](#stopping-gracefully) · [Several processes](#several-processes) ·
[What it counts](#what-it-counts) · [What changes for a program](#what-changes-for-a-program-today) ·
[Not taken](#not-taken) · [What the language gains](#what-the-language-gains) ·
[What it costs](#what-it-costs-and-how-it-is-measured) · [The slices](#the-slices)

## What it is for

A server on the internet is the program that the most strangers talk to. Every connection may be slow on
purpose, every head too large, every body never finished; at the same time the clients who mean no harm want
their answer in the same time at the thousandth connection as at the first, and the server is stopped,
restarted and replaced while they are still asking.

The aim: one call that serves an application on any number of addresses; every limit that a server on the
internet needs, on from the start and computed into one ceiling of memory; a connection that waits holding
almost nothing; the slowest answers close to the rest; a stop that loses no request; and a server that answers
at least as fast as the fastest rival, written on the same protocol layer that SG already has.

## Where SG stands

- `std.http` is the protocol layer and nothing above it: `HttpConnection<S>` speaks HTTP/1.1 over any `IStream`,
  and the program pulls a request, looks at it and answers it ([HTTP](../../../website/docs/library/http.md)).
  It keeps connections open, answers pipelined requests in order and sends their answers together, and refuses
  the ways a request is smuggled past a proxy. Its limits: a head of 8 KB, 100 headers, a body of 1 MB, 10 s for
  a head, 60 s for a body, 60 s of waiting. It is fuzzed, compared with hyper on the same requests, and answers
  within 2.2% of a loop written by hand on `TcpStream` ([library](../../../benchmarks/library.md#http)).
- There is no server. Each program writes the loop that takes connections, the group that holds them, the limit
  on them, the stop on a signal and the time given to those open: 102 lines in
  [the server of the trials](../../../trials/server/http/sg-connection/http.sg), and four rules on
  [the page of tasks](../../../website/docs/library/tasks.md#writing-a-server). A program that writes no limit on
  connections has none; one that writes `TaskGroup(n)` leaves those past it in the queue of the listener, where a
  client waits until its own time runs out.
- A body larger than the block of the connection cannot be read as a stream, and a file is sent by reading it
  into the program (by the system itself since [choice 4675](../../decisions/2027-01-01.md#a-writer-takes-what-a-reader-has)). The connections of one listener are taken by one task, on the loop of one
  thread, which hands each to a thread with nothing to do and takes the next at once (choice 3465). A connection
  lets the others of its thread go first after 16 requests in a row (choice 3691).
- Under it, each thread of the pool waits on a loop of the network of its own (choices 1708 to 1714), and a panic
  in a task of a `TaskGroup` ends that task alone (choices 2619 to 2634). The process still ends on a panic
  outside a group, inside a `lock` block, on memory or a stack that ran out, and on every panic on Windows on Arm.
- Measured on 22 and 23 November 2026 ([Servers](../../../benchmarks/server.md#http), Linux, 8 cores): with 1,000
  connections kept open SG answers 1,350,000 times a second holding 6.2 MB, hyper 865,000 holding 13.6 MB, C
  1,481,000 holding 5.5 MB. Where it loses ([Slower than C](../../../benchmarks/slower-than-c.md#tasks-async-and-signals)):
  at 70% of the slowest's answers a second its p99 is 1.01 ms against 195 µs for hyper; a connection for each
  request gets 171,000 answers a second, as `tokio` does, against C's 203,000; the breaking point is at 470,000 a
  second against C's 499,000 (hyper's at 321,000); an idle connection of the store, whose block is the same
  4 KB, holds 4.96 KB (C 4.17 KB); and after 10,000 slow clients are closed the memory does not fall (52.7 MB
  with them, 54.0 MB after).

## How others do it

| | The model | Listeners, transports | Limits by default | An idle connection | Stopping | Processes |
|---|---|---|---|---|---|---|
| Kestrel (.NET) | A server under a host; `IHttpApplication` called for each request, the context made from features | `Listen`, `ListenUnixSocket`, `ListenNamedPipe`, `ListenHandle`; transports behind `IConnectionListenerFactory` (sockets, named pipes, QUIC); middleware of a connection on each listener (`ListenOptions.Use`), where TLS is one | Request line 8 KB, head 32 KB, 100 headers, body 30,000,000 bytes, head 30 s, keep-alive 130 s, at least 240 bytes a second both ways after 5 s; connections without limit | Waits for data before it takes a block from its pool (`WaitForDataBeforeAllocatingBuffer`); since .NET 10 the pool gives idle blocks back to the system | The host's time limit; connections told to close after their request; what is left cut | One |
| Go, `net/http` | A goroutine for each connection, a `Handler` | Any `net.Listener` given to `Serve` | Head 1 MB; no time limit, no limit on body or connections unless set | A goroutine and its buffers | `Shutdown`: listeners closed, idle connections closed, the busy waited for until idle, those taken over (WebSocket) left to the program | One |
| hyper (Rust), with axum | The program accepts, hyper serves a connection with a `Service` | The program's own loop over any stream | Head read in 30 s, a buffer of about 400 KB, 100 headers; no limit on connections | A task and its buffer | `GracefulShutdown` of hyper-util watches the connections and asks each to end | One |
| nginx | A master and workers, an event loop in each | `listen`, with `reuseport` | Request line and a header line 8 KB, head 32 KB, body 1 MB, 60 s for a head, between two reads of a body and two writes; keep-alive 75 s, 1,000 requests a connection; 512 connections a worker | Gives back the block of a kept connection that waits | `SIGQUIT`: stops taking, ends what is open, without a time limit unless set | Several; `SIGHUP` starts new workers and ends the old ones, a new build takes the listening sockets over |
| Zig, `std.http.Server` | The protocol over a connection the program accepted, as `HttpConnection` is | The program's | The size of the buffer the program gives | The program's | The program's | The program's |

SG takes Kestrel's shape: a server that calls an application for each request, listeners each with middleware
of a connection, its limits and its rates, its idle connection that holds no block and its pool that gives memory
back; from Go, the order of a stop; from nginx, several processes over the same listening sockets, a reload that
refuses no one, and the block given back; and from hyper, a connection of any stream handed to the server by the
program.

## The server

1. **`HttpServer` serves an application,** in `std.http`, over the protocol of `HttpConnection`: it takes
   connections from its listeners, reads each request, calls the application, keeps the limits and stops
   gracefully. It is generic in the type of the application, so a call into it is a call of that type, with no
   table between:

   ```sg
   public interface IHttpApplication : ISendable {
       async Result<void, IoError> handleAsync(read this, ref HttpContext ctx)
   }

   struct Hello : IHttpApplication {
       public async Result<void, IoError> handleAsync(read this, ref HttpContext ctx) {
           return await ctx.response.respondAsync(200, "text/plain", "hello\n".asBytes())
       }
   }

   async Result<void, IoError> main() {
       var server = HttpServer(Hello {})
       try server.listen(":8080")
       return await server.runAsync(CancellationToken.None)
   }
   ```

   A program rarely writes an `IHttpApplication`: the framework of part 6 is one (its pipeline, its routing), and
   `HttpServer` is what it runs on, as ASP.NET Core runs on Kestrel. A program that wants the server bare writes
   one struct, as above. `runAsync` serves until `SIGTERM` or Ctrl-C, or until the token it is given is
   cancelled, then stops ([proposal 20](#stopping-gracefully)). `HttpConnection` stays as the layer beneath, for
   a program that pulls its requests itself.

2. **The application is shared by every connection,** so it is lent `read`: the server holds it `shared`, each
   connection's task holds the same, and what the application changes as it serves is `atomic` or `locked`, as
   the services of ASP.NET Core that live for the whole program must be safe to call from many threads. The
   compiler holds a program to it.

3. **An error or a panic of the application.** An error it gives back before an answer is begun is answered
   500, with nothing of the error in the answer, and written in the log; once an answer is begun, the connection
   is cut where it stands, so that the client does not take half an answer for a whole one. A panic ends the
   task of that connection alone (choices 2619 to 2634); the connection, let go of as the task unwinds, sends a
   500 with `connection: close` when no answer was begun and the system takes the bytes at once, and closes.

## Listeners and transports

4. **Listeners, each with options of its own.** `listen(address)` takes TCP at `host:port`, `listenUnix(path)`
   a socket of the machine, `listenHandles()` the sockets the program was handed when it started: by systemd
   (`LISTEN_FDS`, socket activation) or by the master of [several processes](#several-processes). A server
   listens on any number at once, and each takes `ListenOptions`: a name (for the log and the counts), the
   protocols it speaks (HTTP/1.1 until [part 15](http2.md) adds HTTP/2), TLS ([part 12](tls.md#the-stream)), the PROXY protocol
   ([proposal 8](#middleware-of-a-connection)), and its middleware of a connection. The queue of the system is as long as the system lets it be, and no option
   ([choice 4644](../../decisions/2027-01-01.md#a-listeners-queue-is-as-long-as-the-system-lets-it-be)).

   ```sg
   var server = HttpServer(Shop {}, HttpServerOptions { processes = 2 })
   try server.listen(":8080")
   try server.listen(":8443", ListenOptions { name = "behind-balancer", proxyProtocol = true })
   try server.listenUnix("/run/app/admin.sock")
   try await server.runAsync()
   ```

   *TLS built ([choices 3501 and 3502](../../decisions/2026-12-15.md#tls-the-server-of-tls-13)):* `ListenOptions.tls` takes `TlsServerOptions`, and the
   listener speaks HTTPS: each connection's handshake runs in its own task, within 10 s, and the time of its head is
   counted after it; the protocols of ALPN are `http/1.1` when none are named, so a client offering `h2` alone is
   refused. Over HTTPS `compressAnswers` compresses only an answer whose application called
   `ctx.response.allowCompression()` (BREACH); over HTTP nothing changes. An `HttpApp` compresses by its link,
   `useResponseCompression`, and not by `compressAnswers` ([choice
   3832](../../decisions/2026-12-20.md#conditional-requests-and-compression-of-answers)). *Out of `std` since 20
   December 2026 ([choices 3844 and 3849](../../decisions/2026-12-20.md#the-framework-taken-out)): the server
   compresses no answer and answers no condition of its own; `compressAnswers` and `allowCompression` are gone.*

5. **A transport of the program's own** goes through one call, `serveConnectionAsync<S>(S stream) where S :
   IStream`: the program takes its connections where it takes them (a socket of a kind SG does not have, a
   channel of SSH, a stream in memory) and hands each to the server, which serves it with every limit, and with
   the stop, as one of its own. The call is generic, so a stream of the program's own costs no table either,
   where Kestrel's transports all go through one; it is hyper's `serve_connection`. The server in memory that
   tests run against, [`http-framework.md`'s](http-framework.md#the-server-in-memory), is this call with a stream of two ends in memory.

6. **Connections taken on every thread.** Each thread of the pool takes connections from every listener as its
   loop finds them, and serves a connection where it took it, so that no connection is handed from one thread to
   another. On Linux one socket on the loop of every thread, which the system wakes one of (`EPOLLEXCLUSIVE`),
   or a socket for each thread (`SO_REUSEPORT`), whichever measures better while it keeps the tail; on macOS the
   socket on every loop; on Windows an `AcceptEx` waiting on the port of each thread. A thread with nothing to do
   is the one waiting, so the connections go where there is room. Today one task takes them all and hands each
   to another thread, as Go and Kestrel do (choice 3465); C's server, which answers a connection for each request
   at 203,000 a second against SG's 171,000, takes them on every thread.

## Middleware of a connection

7. **A chain that runs once for each connection,** before HTTP and around it, as Kestrel's `ListenOptions.Use`:
   each link is an async method of an interface that is given the connection and awaits the next link through
   the interface (choice 2938), so that it can look at the connection first, refuse it, and see it end. It has
   the shape of the middleware of a request, which [`http-framework.md`](http-framework.md#the-pipeline) sets out, so that one rule serves both.
   It is given a `ConnectionContext`: a number for the connection, the listener's name, the addresses of both
   ends (the client's may be set, by the PROXY protocol), a token cancelled when the connection closes, the
   first bytes read into the connection's block for a link that reads before HTTP, and a way to close it. Its
   cost is a call through a table for each link, once for each connection, never for each request. What wraps
   the stream (TLS) is a type of stream that the listener's options name, not a link: the stream's methods then
   stay calls of its type.

8. **Two links come with it.** The **PROXY protocol**, versions 1 and 2 (HAProxy's), with which a balancer in
   front of the server (AWS's network balancer, HAProxy, nginx) says who the client is: it is read only on a
   listener whose options turn it on, since a header from anyone else would let a client say it is someone it is
   not, and a connection there without one is refused. And a **log of the bytes** of a connection, both ways, in
   the log at the level of debugging, as Kestrel's `UseConnectionLogging`, to find what a client really sent.
   A filter of addresses and limits for each address are middleware of [`http-middleware.md`](http-middleware.md#in-front).

   *Built on 16 December 2026, the fourth slice without its counts ([choices 3583 and 3635 to 3638,
   3646](../../decisions/2026-12-16.md#the-first-slices-of-the-framework-and-the-server)):* a link is an
   `IConnectionMiddleware` added by `ListenOptions.use`, and does not read bytes before HTTP: the PROXY header is
   read by the server itself (3637); the log of the bytes is the option `logBytes`, not a link, since it wraps the
   stream as TLS does, and logs after TLS (3636); `LOCAL`, the balancer's own check of health, is taken and keeps
   the socket's addresses, the TLVs of version 2 are passed over, and the header is read within the time of a head
   (3638). `serveConnectionAsync` takes `ListenOptions`, so a stream of the program's own is served as a
   listener's is (3646). The rule is [Before HTTP, as built](../../rules/library.md#before-http-as-built).

## Limits

9. **The limits, set again against those of the others.** In `HttpOptions` (each connection) and
   `HttpServerOptions` (the server):

   | Limit | Today | Proposed | Kestrel | nginx | Go |
   |---|---|---|---|---|---|
   | Request line | 8 KB, inside the head | 8 KB | 8 KB | 8 KB | Inside the head |
   | Head | 8 KB | 32 KB | 32 KB | 32 KB | 1 MB |
   | Headers | 100 | 100 | 100 | - | - |
   | Body | 1 MB | 1 MB, changed by an endpoint before it reads | 30,000,000 bytes | 1 MB | None |
   | A head's time | 10 s | 10 s | 30 s | 60 s | None |
   | A body's time | 60 s in all | 60 s in all, and 240 bytes a second after 5 s | 240 bytes a second after 5 s | 60 s between two reads | None |
   | An answer taken in | 60 s for each wait | 240 bytes a second after 5 s | 240 bytes a second after 5 s | 60 s between two writes | None |
   | Waiting for the next request | 60 s | 130 s | 130 s | 75 s | None |
   | Connections | None | From the open files ([10](#limits)) | None | 512 a worker | None |

   Built with a head's time of 30 s and no time for a whole body but the rate, as Kestrel's
   ([3459](../../decisions/2026-12-13.md#the-times-of-kestrel)).

   A head of 8 KB refuses a request with large cookies that Kestrel, nginx and Go take; the block still starts at
   4 KB and grows only for a head that needs it. The rates are what a time in all cannot say: an answer of
   100 MB taken in a byte a minute holds the connection for ever under a limit on each wait, and an endpoint that
   takes bodies of 1 GB needs a time in all it cannot know. 240 bytes a second is Kestrel's. The clock looks at
   every connection once a second, as Kestrel's heartbeat does, for the rates and the times alike: a connection
   writes when its wait began, a plain store, where today every wait given a token goes on the clock's list and
   off it under one lock, which costs 3.2% to 3.9% of the answers
   ([Servers](../../../benchmarks/server.md#a-group-of-tasks-slow-clients-and-a-limit-on-a-request)). A time
   is then kept to within a second. 130 s of waiting is longer than the 60 s after which the common balancers
   (AWS's) close a connection they keep to a server: a server that closes first races the balancer's next request
   on it, which the balancer answers 502.

10. **A limit on connections, from the system's.** The default is the number of files the process may open
    less a reserve (64) for its files, its logs and its connections to databases, with the soft limit raised
    to the hard one when the server starts, as Go raises it for every program. Past the limit a connection waits
    in the queue of the listener for one of those open to end; where none has for a second it is closed, and those
    behind it with it, so that their clients hear no and try elsewhere instead of waiting until their own time runs
    out, and each is counted ([4709](../../decisions/2027-01-02.md#a-full-server-has-its-clients-wait-a-second)). A
    program may set a number.

11. **One ceiling of memory, computed from the options.** The most a server can hold is the connections times
    the most each may hold (its block at the largest head or body, its answers waiting, its task), plus the
    server's own; `HttpServer` says it when it starts, and a test in CI fills every limit at once and holds the
    server to it. Kestrel has no such figure; with it, a program knows before it runs whether the limits it set
    fit the machine.

## The memory of a connection

12. **A connection that waits holds no block.** When nothing of the next request is in its block, a connection
    gives the block back and waits for its socket to be readable with none, whatever size the last request made
    it; when bytes come it takes one, of 4 KB, and reads. Kestrel does it (`WaitForDataBeforeAllocatingBuffer`),
    and nginx; on Windows the wait is a read of no bytes, as Kestrel's is. An idle connection should then hold
    about 1 KB, its task, its slot on the loop and its state, against the 4.96 KB of the store's today (its
    100,000 idle connections hold 486 MB; about 100 MB then), and below C's server, which keeps its block.

13. **A pool of blocks that gives memory back.** Each thread keeps the blocks its connections give back and
    takes from them first; the blocks lie in slabs taken from the system (`mmap`, `VirtualAlloc`), and a slab
    no connection has used for a while is given back to it, as Kestrel's pool does since .NET 10. Today a block
    is freed into the program's heap, and glibc keeps the pages in the middle of it: 10,000 slow clients closed
    leave the server holding what they held. After a burst, the memory falls.

## The slowest answers

14. **The tail is mended here,** since a server is where it shows. The losses are of the runtime, not of HTTP:
    at 70% of the slowest's answers a second the p99 is five times hyper's, 10,000 connections that each ask once
    a second wait 6.8 ms at p99 against C's 3.0, and 1,000 connections with 16 requests in flight wait 15.8 ms
    against C's 10.5 ([Slower than C](../../../benchmarks/slower-than-c.md#tasks-async-and-signals)). The
    candidates written there: a thread with nothing to do that hears at once of the ready sockets of a busy
    thread's loop (one `epoll` over the loops' own), and a slot for the task woken last, which runs it before
    those that wait (`tokio`'s). Three tries that did not mend it are written there too. The tail is measured on a
    machine of its own, where a core does not take a millisecond to wake as in the virtual machine of today's
    numbers.

## What the application is given

15. **The server's part of `HttpContext`.** [`http-framework.md`](http-framework.md#the-context-of-a-request) sets out the context as a program uses it; the
    server puts in it: the request where it lies in the block (method, target, host, version, headers), its body
    ([17](#what-the-application-is-given)), the answer (a status, headers, a body whole or in parts, as
    `HttpConnection` writes them today), the connection (its number, the listener, the addresses, and
    `ctx.connection.tls()`, what TLS agreed on, `null` over HTTP), the limits of this request, which an endpoint changes before it reads the body (Kestrel's
    `IHttpMaxRequestBodySizeFeature`), `closeAfterAnswer`, `abort`, which cuts the connection at once, and the
    token of the request ([16](#what-the-application-is-given)).

16. **Every request comes with a token that is cancelled when its client goes.** *Decided with the direction
    (choice [3072](../../decisions/2026-12-07.md#the-tagline-and-the-foundation)).* `ctx.aborted` lends it, as
    ASP.NET Core's `HttpContext.RequestAborted`, and the application gives it to every call it makes for the
    request: a query of a database, a call of another service, a file read, a wait. When the client closes its
    connection, each of those calls ends at its next wait with `IoError.Cancelled`, and what it held (a connection
    of the pool, a block, a task it started) is let go of then, not when the work would have ended, for an answer
    nobody reads. An endpoint of the router is given it with its context
    ([`http-routing.md`](http-routing.md#what-an-endpoint-asks-for)), as a minimal API of ASP.NET Core is given a
    `CancellationToken`. The token is cancelled:
    - when the client closes the connection or it breaks: seen while the request is served, by the hang-up of
      its socket, in the registration the socket already has on its loop (`EPOLLRDHUP` on Linux, `EV_EOF` on
      macOS), and by a read or a write that fails;
    - when a limit of the server closes the connection (a body too slow, an answer not taken in);
    - when the server is stopped and its time for requests has run out ([proposal 20](#stopping-gracefully)).

    A request whose token was cancelled by its client is not answered: the connection is closed, and the request
    is counted as nginx counts its 499 ("client closed request"). The bytes of a pipelined next request waiting
    in the socket are no hang-up. A client that closes only its side of sending after a request, which few do, is
    taken as gone, as nginx takes it. *Changed on 1 January 2027 ([choice
    4688](../../decisions/2027-01-01.md#a-request-that-came-whole-is-served-though-its-client-has-gone)): the token is
    cancelled as before, and the request is served and answered, as Go does it, since one that came whole and was not
    given to the application was lost with nothing said.* On Windows a read of no bytes, posted while the request is served, ends
    when the client goes; when the bytes of a next request already wait, it ends for them, and a hang-up behind
    them is seen when the request is answered.

    It costs a request nothing: the connection makes one source when it starts, linked once to the server's, and
    the requests that came before its client closed are served with it as it is, so the source is never made again. A test holds a
    request in a wait of 10 s, closes its client, and sees the wait end with `Cancelled` within milliseconds, on
    the three systems and under the sanitizers.

17. **A body read as a stream,** of any length up to the limit: an `IAsyncReader` over the block of the
    connection, chunks taken out as it goes, the rate held as it is read. It is the one way a body is read, as in
    Kestrel ([choices 3460 and 3461](../../decisions/2026-12-14.md#the-body-as-a-stream-alone)): JSON is read from
    it by `readJsonAsync<T>()`, `Json.decodeFromAsync` of [`json.md`](json.md#streams), and a form into a block of
    its own.

18. **A file sent by the system** (`sendfile` on Linux and macOS, `TransmitFile` on Windows), a whole file or a
    range, when nothing changes its bytes on the way (no TLS but the kernel's, no compression): Kestrel's
    `SendFileAsync`. The static files of [`http-middleware.md`](http-middleware.md#files) send through it. Files of 1 MB and more are already
    sent at C's rate; the system's call saves the copy into the program, and the processor's time it costs. *Built
    on 1 January 2027 on Linux and macOS, with no call of its own ([choice 4675](../../decisions/2027-01-01.md#a-writer-takes-what-a-reader-has)):
    `ctx.response.writeFromAsync(ref file)` takes a part of the answer from any stream, and the system sends it
    when it is a file. A range is the same after a `seek`, with its length.*

19. **The headers every request is asked for are found as the head is read.** `host`, `content-length`,
    `transfer-encoding`, `connection`, `expect`, `content-type`, `accept`, `accept-encoding`, `authorization`,
    `cookie`, `if-none-match` and a few more have their place noted when their name is matched, so asking for one
    is a load, where `header(name)` walks the list today. Kestrel generates such code for its known headers.

## Stopping gracefully

20. **A stop in Go's order, with Kestrel's time.** When the server is told to stop (`SIGTERM`, Ctrl-C, the
    token of `runAsync`):
    1. it waits `drainDelay` (0 by default), taking and serving as before, for a balancer that sees the server is
       not ready (the health of [`http-middleware.md`](http-middleware.md#health)) to send no more;
    2. it stops taking connections: a listening socket is closed once what waits in its queue at that moment is
       taken, so that a connection the system had already taken for the server is served, its request answered
       with `connection: close`, rather than reset;
    3. the connections that wait for a request are closed at once;
    4. a request being served ends as it would, and its answer says `connection: close`;
    5. after `shutdownTimeout` (25 s), the tokens of the requests left are cancelled, and a second later what is
       still open is cut;
    6. a second signal ends the program at once.

    25 s is below the 30 s that Kubernetes gives a program between `SIGTERM` and `SIGKILL`, so that the server
    ends in its own order; .NET's host gives 30 s. The framework hears of each step ([`http-framework.md`'s start
    and end of a program](http-framework.md#start-and-end)). A test stops a server under load and counts the requests that failed: none.

## Several processes

21. **A master and workers, when a program asks for them.** With `processes = n`, the process that starts is a
    master: it binds the listeners, starts `n` workers, each the same program with the listening sockets handed
    down (as systemd hands them, `listenHandles`), and serves nothing. A worker that ends when it should not, a
    panic outside a group, memory that ran out, is replaced, after a pause that grows if it keeps ending; the
    others go on, so one bad request costs the requests of one worker, not the service. The workers share the
    processors (each takes its share of `Task.processorCount()`). What the program starts on the start of the
    server ([`http-framework.md`](http-framework.md#the-program)) runs in the workers alone. The default is one process with no master: systemd
    and Kubernetes already restart a program that ends, and a container holds one process.

22. **A reload that refuses no one.** On `SIGHUP`, the master starts new workers from the program's file as it is
    on disk now, a new build too, waits until each says it is serving, and then stops the old ones gracefully;
    a new worker that fails to start leaves the old ones serving, and the failure is written in the log. The
    listening sockets never close, so no connection is refused while the program changes: nginx's reload and its
    upgrade of the binary in one step. On Windows, where there is no `SIGHUP`, a call of the program asks for it.

## What it counts

23. **Counts for each listener,** kept by each thread and added up when read: connections open, taken,
    refused at the limit, and their time; requests open; bytes each way; and each limit each time it is hit, by
    its name (a head too large, a body too slow, an answer not taken in). Named as OpenTelemetry names those of
    Kestrel (`kestrel.active_connections`, `kestrel.rejected_connections`, `kestrel.connection.duration`); they
    are read and sent by [`observability.md`](observability.md). The server writes no address of a
    client and no part of a request in its log by itself: what a program logs of its clients is the program's
    choice.

## What changes for a program today

- A server is written in a few lines on `HttpServer`; the server of the trials is written again on it, and kept
  beside the one on `HttpConnection` and the one by hand, to measure the cost of each layer.
- `HttpConnection` stays, beneath the server. Its limits change as [proposal 9](#limits) does: a head of 32 KB,
  130 s of waiting, the rates.
- The page of HTTP on the site gains the server, its listeners, limits, stop and processes; the part of the page
  of tasks on writing a server points to it.

## Not taken

- **A `server` header on every answer** (Kestrel's `AddServerHeader`, on by default): it tells everyone which
  server to look up flaws of. A program adds it if it wants.
- **Handlers that wait on the thread** (Kestrel's `AllowSynchronousIO`, off by default): the application is
  async. The calls of `HttpConnection` that wait on the thread stay, for a program that pulls.
- **A queue of requests inside the server** (IIS's): what the server cannot serve now waits in the queue of the
  system, or is refused at once, never held in its memory.
- **A socket of its own for each worker** (`SO_REUSEPORT` across processes): the connections waiting in the queue
  of a worker that stops are reset on Linux, Windows has no such option and macOS does not spread connections
  over the sockets. The master's sockets, handed down, have none of this.
- **A limit on the requests of one connection** (nginx's `keepalive_requests`): it is there to give back what a
  connection gathers, and here a connection gathers nothing between two requests.
- **`io_uring`** was here until 28 December 2026: it was measured once the rest stood, and is a way of the loop
  since ([4419](../../decisions/2026-12-28.md#the-network-on-io_uring)), not a second server.
- **A thread for each connection,** as the Zig server of the trials is written: 272 KB a connection, and no
  100,000.

## What the language gains

Nothing in the language. The types of a connection, which are the compiler's own, and the runtime gain: a socket
handed to a process the program starts and taken by it (`std.process` and the listeners; also systemd's), a wait
for a socket to be readable without a block, its hang-up seen while a request is served, connections taken on
every thread's loop, a pool of blocks in slabs that gives memory back, the clock's look at every connection once a
second, and the call of the system that sends a file. The server is code of `std` over them, with interfaces and
generics as the language has them (an async method through a table, 2936 to 2942; `where`, 2812).

## What it costs, and how it is measured

- **The server's own cost:** a server without middleware answers at most 2% slower than a loop written on
  `HttpConnection`, measured before the first slice is merged.
- **Each slice before and after,** taken in turns, on the stand of `trials/server`: the table of HTTP, the
  breaking point, the slow clients, the idle connections (the memory of each; the aim about 1 KB), the long run.
- **New cases:** a stop under load (requests failed: none), a reload under load (connections refused: none), a
  worker that ends (requests failed: those it held), 1,000 clients that go during a request of 10 s (each token
  cancelled, and what each request held let go of, within milliseconds), the memory after a burst of 10,000 slow
  clients (it falls), 1,000 connections that each sent a body of 1 MB and then wait (they hold what idle ones
  hold), connections past the limit (served as others go, or refused after a second and counted), and the ceiling of [proposal 11](#limits) filled.
- **The tail** on a machine of its own.
- **At the end,** in [`benchmarks.md`](benchmarks.md): against Kestrel bare (an `IHttpApplication`)
  and under ASP.NET Core's minimal API, hyper and axum, Go's `net/http`, Zig's `std.http.Server` and nginx
  answering from its configuration, with C as the ceiling, on Linux.

## The slices

*Before the preview ([choices 3304 and 3305](../../decisions/2026-12-11.md#what-is-built-before-the-preview)): slice 1, built, and ([choice 3583](../../decisions/2026-12-16.md#the-last-large-work-before-the-preview)) slice 4 without its counts, which come with [the metrics](observability.md); slices 2, 3 and 6 are the server's measurement before the preview; slice 5 comes after it.*

1. **The server:** `HttpServer`, `IHttpApplication`, the server's part of `HttpContext` and the token of each
   request, TCP and Unix listeners, connections taken on every thread, the limits of proposals 9 and 10, the
   ceiling, a body as a stream, errors and panics answered, the stop; the server of the trials on it, measured
   against the one on `HttpConnection`.
2. **The memory of a connection:** no block while it waits, the pool in slabs that gives back.
3. **The slowest answers,** in the runtime, on a machine of its own.
4. **Middleware of a connection,** the PROXY protocol, the log of bytes, and the counts. *Built on 16 December
   2026 without the counts, which come with the metrics.*
5. **Several processes:** sockets handed down, systemd's too, the master, the reload.
6. **Speed:** the headers found as the head is read, a file sent by the system.

TLS and HTTP/2 come with their parts, 12 and 15. Each slice is tested interpreted and compiled, under the
sanitizers, with a test for every limit and every way a client can misbehave, and what parses input from outside
(the head, the chunks, the PROXY protocol) is fuzzed; the conformance test against hyper runs on the server as it
runs on `HttpConnection`.
