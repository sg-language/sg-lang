# A client of HTTP

*Part 14 of [the foundation](README.md). Written on 8 December 2026, before any of it is built. Nothing here is
decided until the part starts and this page is gone over together (choice
[3069](../../decisions/2026-12-07.md#the-tagline-and-the-foundation)); the proposals are numbered on this page, and
get the numbers of choices then. It takes .NET's `HttpClient` with its chain of handlers, over the stream of
[`tls.md`](tls.md); HTTP/2 joins it with [part 15](http2.md#the-client). Some were decided before the part started,
on 8 December 2026, each marked where it stands: `Url` (proposal 4, choice 3126), a proxy only when named (proposal
7, choice 3129), the set of resilience (proposal 9, choice 3127), what a client may reach, which every client says
(proposal 11, choice 3128), and the template of an address in the log of a call (proposal 13, choice 3145). Gone
over when the part started, on 12 December 2026 ([choices 3392 to
3395](../../decisions/2026-12-12.md#a-template-made-at-once)): the template that `Url` takes comes first, the client
is built in four layers and four pull requests ([the slices](#the-slices)), and every call takes a token (proposal
3). The types both sides share were gone over and built in the first pull request ([choices 3405 to
3409](../../decisions/2026-12-12.md#the-address-the-headers-and-the-method)): a `Url` relative or absolute, read
strictly and with no user's part, `HttpHeaders`, `HttpMethod`. The connection of a client was gone over and built in
the second ([choices 3410 to 3413](../../decisions/2026-12-12.md#the-connection-of-a-client)): the twin of the
server's, its head read where it lies, `HttpClientError` from then on, a twin that waits on the thread for every
async call, an answer read strictly. The client of a pool was gone over and built in the third, on 13 December 2026
([choices 3414 to 3418](../../decisions/2026-12-13.md#the-client-of-a-pool)): `new shared HttpClient(options)`,
`HttpRequestMessage(method, url)` and an `HttpAnswer` that is a stream, `IConnector` given an address the policy
checked, a connection of the pool tried again once for a request that may be repeated, and twins; a handler takes
the token too. The redirects of proposal 10 were gone over and built on 14 December 2026 ([choices 3477 to
3482](../../decisions/2026-12-14.md#the-redirects-of-the-client)), and a form and parts of a form sent by the
client, which no proposal named, on the same day ([choices 3483 to
3485](../../decisions/2026-12-14.md#the-forms-a-client-sends)). The other proposals stand as written.*

**On this page:** [What it is for](#what-it-is-for) · [Where SG stands](#where-sg-stands) ·
[How others do it](#how-others-do-it) · [The client](#the-client) · [Addresses](#addresses) ·
[Connections](#connections) · [The chain of handlers](#the-chain-of-handlers) · [Trying again](#trying-again) ·
[Redirects](#redirects) · [Reaching only what may be reached](#reaching-only-what-may-be-reached) ·
[Limits](#limits) · [Errors](#errors) · [Not taken](#not-taken) ·
[What the language gains](#what-the-language-gains) · [What it costs](#what-it-costs-and-how-it-is-measured) ·
[The slices](#the-slices)

## What it is for

A server calls other servers: a service of payments, a provider of sign-in that publishes its keys, a webhook of a
customer, another service of its own. Each call is where a server waits longest and fails most: a remote that
answers slowly holds a connection, one that fails is tried again by every client at once, an address given by a
user turns out to be the cloud's service of metadata, and an answer of a gigabyte is read by a program that wanted
a kilobyte.

The aim: a client shared by the whole program, with a pool for each remote; every call bounded in time, in size and
in what it may reach; failures tried again only when trying again is safe; a chain of handlers in which a program
adds its own; an address built from values that cannot change its shape; and the speed of the fastest client of
the rivals.

## Where SG stands

- No client of HTTP. A program reaches one through a C library wrapped by a module (`examples/curl`).
- `std.net` connects by TCP and looks names up on a thread of its own (`lookupAsync`); [`tls.md`](tls.md) brings
  HTTPS; [`json.md`](json.md) reads and writes bodies; the server of [part 5](http-server.md) reads and writes
  HTTP/1.1, and its reader of heads serves the client too.
- `std` has no type of a URL.

## How others do it

| | The client | Connections | Time | Trying again |
|---|---|---|---|---|
| .NET | `HttpClient` over `SocketsHttpHandler`, a chain of `DelegatingHandler`s, `IHttpClientFactory` for named and typed clients | A pool for each origin, no bound by default; a connection lives for ever unless `PooledConnectionLifetime` is set, so a change of DNS is not seen | 100 s for a request | `Microsoft.Extensions.Http.Resilience`: its standard set tries three times, with a time for each try, a breaker and a limit |
| Go, `net/http` | `Client` over a `Transport` (`RoundTripper`) | Two idle connections for each host by default, so a busy client opens and closes them | None unless set | None |
| Rust, reqwest | A `Client` over hyper, layers of `tower` | A pool for each host | None unless set | None in the crate |

SG takes .NET's shape (a client shared, a chain of handlers, the set of resilience) and sets what .NET and Go leave
open: a bound on connections and on their life, a time on every call, and trying again only what may be tried.

## The client

1. **`HttpClient` is made once and shared,** a value of the state of a program
   ([part 6](http-framework.md#the-program)) as the source of a database is, and every task calls through it:

   ```sg
   var pay = Url.parse("https://pay.example.com/v2/") ?? panic("not an address")
   var api = new shared HttpClient(HttpClientOptions { base = pay, addresses = AddressPolicy.PublicOnly })   // proposal 11
   Order order = try await api.getJsonAsync<Order>($"orders/{id}", ctx.aborted)
   var created = try await api.postJsonAsync<Charge, Receipt>($"charges", charge, ctx.aborted)
   ```

   Making a client for each call, which in .NET leaves sockets waiting to close, is not a mistake a program can
   make by accident here: the client holds the pools, and a program that makes one for each call is told by its
   counts.

2. **An answer is a stream,** whatever its status: `sendAsync` gives the status, the headers and a body read as the
   program reads it, the connection held until the body is read or the answer ends. An answer that ends unread
   gives its connection back after reading up to 64 KB of what is left, or closes it. The helpers that read a body
   into a type (`getJsonAsync<T>`) give `HttpClientError.Status` for a status that is not a success, with the
   problem of RFC 9457 when the remote sends one ([part 6](http-framework.md#errors)).

3. **Every call takes a token,** with no default. *Decided when the part started (choice 3395).* The token of the
   request a server is answering cancels the calls it made, so a client that left stops the work done for it.

## Addresses

4. **`Url`, a type of `std`.** *Decided before the part started ([choice
   3126](../../decisions/2026-12-08.md#addresses-trying-again-and-what-a-client-may-reach)).* It is read by RFC 3986
   with `http` and `https` only, a host checked (a name, four numbers of v4 or v6 in brackets, a port of 1 to
   65,535), and no user's part: a password in an address reaches logs and histories (choice 3406). A `Url` may be
   relative, and `base.resolve(relative)` puts it on an absolute one (choice 3405). A `Url` made from `$"..."`
   encodes each value for the place it stands in:

   ```sg
   Url url = $"https://shop.example.com/users/{name}/orders?status={status}"
   // name = "a/../b" is written users/a%2F..%2Fb, status = "x&admin=1" as status=x%26admin%3D1
   ```

   It is the template ([choice 3137](../../decisions/2026-12-08.md#a-template-one-feature-for-texts-kept-apart)) of
   [`Message`](localization.md#a-message) and [`SqlText`](sql.md#commands) a third time: a value given to the
   address cannot add a segment, a parameter or a fragment, and cannot change the host, which the template must
   write or take from a `Url`. A text made while the program runs goes through `Url.parse`, which checks it. A value
   that is a whole segment of the path and is `""`, `.` or `..`, which a server reads as another path, is a panic in
   a template and an error of `url.segment(value)`, the way for a value from a user (choice 3409).

## Connections

5. **A pool for each origin:** 100 connections at most for each, waited for when all are busy (within the time of
   the call); an idle connection closed after 90 s, as Go's; and every connection closed after 5 minutes of life
   when it is next idle, so that a change of DNS reaches the client, which .NET leaves to the program.

6. **Reaching a host:** its name looked up on a thread of its own, the addresses tried by Happy Eyeballs (RFC 8305:
   IPv6 first, IPv4 250 ms later, the first to answer taken), 10 s to connect; an address silent for a second is
   tried once more ([choice 4408](../../decisions/2026-12-27.md#an-address-that-says-nothing)). HTTPS by [`tls.md`](tls.md): SNI, the
   ALPN of the protocols the client speaks, tickets kept for each origin to resume. A certificate of the client and
   roots of its own are options of the client. *Built with SNI, ALPN, the roots and a pinned key ([choices 3419 to
   3422](../../decisions/2026-12-13.md#the-client-over-https)), and since 2 January 2027 with [tickets](../../decisions/2027-01-02.md#a-client-comes-back-by-a-ticket),
   which `std.tls` keeps; a certificate of the client comes after the preview.*

7. **A proxy only when named.** *Decided before the part started ([choice
   3129](../../decisions/2026-12-08.md#addresses-trying-again-and-what-a-client-may-reach)).*
   `proxy = Proxy.fromEnvironment()` reads `HTTPS_PROXY` and `NO_PROXY` when a program says so; Go and .NET read
   them by themselves, and a program does not see that its calls go elsewhere. In 2016 (httpoxy), a header `Proxy:`
   sent to a server that ran a program by CGI became that program's `HTTP_PROXY`, and clients that read it by
   themselves sent their calls through the sender's proxy.

## The chain of handlers

8. **Handlers wrap the sending,** as .NET's `DelegatingHandler`s and as the middleware of
   [part 6](http-framework.md#the-pipeline) wraps the rest of a pipeline, in the same shape:

   ```sg
   public interface IHttpClientHandler : ISendable {
       async Result<HttpAnswer, HttpClientError> sendAsync(read this, ref HttpRequestMessage request, read NextHandler next, read CancellationToken token)
   }

   struct Bearer : IHttpClientHandler {
       shared TokenSource tokens
       public async Result<HttpAnswer, HttpClientError> sendAsync(read this, ref HttpRequestMessage request, read NextHandler next, read CancellationToken token) {
           _ = request.headers.set("authorization", $"Bearer {try await this.tokens.currentAsync(token)}".toString())
           return await next.sendAsync(ref request, token)
       }
   }
   ```

   `std` gives the handlers of trying again, of time, of a breaker, of a limit on rate, of the log, and of
   decompression; [`observability.md`](observability.md) adds `traceparent` to every call. A test gives the client
   a handler that answers in memory, or the server in memory of [part 6](http-framework.md#the-server-in-memory),
   and no socket is opened. *Built ([choices 4037 to
   4039](../../decisions/2026-12-22.md#an-answer-over-a-stream-and-the-doors-not-opened)):* a handler gives an answer
   over a stream with `HttpAnswer.reading`, over the one it got too, which is how a package opens a coding `std` does
   not.

## Trying again

9. **The set of resilience, on by default,** .NET's standard one but for what it tries. *Decided before the part
   started ([choice 3127](../../decisions/2026-12-08.md#addresses-trying-again-and-what-a-client-may-reach)).*

   | | Default |
   |---|---|
   | The whole call | 30 s |
   | One try | 10 s |
   | Tries after the first | 3, waiting 2 s, then 4, then 8, each spread at random, or what `retry-after` says up to 30 s |
   | What is tried again | A failure to connect, a try past its time, 408, 429, 500, 502, 503, 504 |
   | Which requests | `GET`, `HEAD`, `OPTIONS`, `PUT`, `DELETE`, and a `POST` that carries `idempotency-key` |
   | The breaker | Opens for 5 s when a tenth of the calls to an origin failed in 30 s, with 100 calls at least |

   .NET's set tries a `POST` again unless told not to, and a payment sent twice is a payment made twice; SG's tries
   only a request that says it may be repeated. A body is tried again only when it can be sent whole: one that is
   held, and since [choice 4674](../../decisions/2027-01-01.md#a-body-is-lent-to-a-request-and-the-body-of-a-request-is-kept)
   a stream that goes back to where it stood; any other stream is sent once.

## Redirects

10. **Followed up to 10, as Go's,** and only from `https` to `https` or from `http` to either. `authorization`,
    `cookie` and `proxy-authorization` are dropped when the origin changes; 301, 302 and 303 turn a `POST` into a
    `GET`, as browsers do, and 307 and 308 send the method and body again when the body is held. Every address of
    the way is checked as the first is (proposal 11). *Built on 14 December 2026 ([choices 3477 to
    3482](../../decisions/2026-12-14.md#the-redirects-of-the-client)), before the slices after it: at the end of the
    chain, as .NET's, so that the handlers see the first request and the last answer; `maxRedirects = 10`;
    `cookie2` dropped too, and the origin is the scheme, the host and the port, with no exception for a subdomain;
    301 and 302 change a `POST` alone, 303 every method but `GET` and `HEAD`; a redirect to `http`, one without
    `location` and one that would send again a body that is read once are given as answered; `answer.url()` says where the
    answer came from.*

## Reaching only what may be reached

11. **Every client says what it may reach.** *Decided before the part started ([choice
    3128](../../decisions/2026-12-08.md#addresses-trying-again-and-what-a-client-may-reach)).*
    `HttpClientOptions.addresses` has no default, and an `AddressPolicy` has no zero value ([choice
    3154](../../decisions/2026-12-08.md#zero-values)), so a client is not compiled until its program writes one of
    two:

    ```sg
    var hooks = new shared HttpClient(HttpClientOptions { addresses = AddressPolicy.PublicOnly })   // what users give it
    var pay = new shared HttpClient(HttpClientOptions { base = settings.pay, addresses = AddressPolicy.Any })
    ```

    `PublicOnly` refuses the addresses of the machine, of private networks, of links (`169.254.0.0/16`:
    `169.254.169.254` is where clouds answer a machine with its metadata and the credentials it runs with), and the
    others RFC 6890 reserves, for IPv4 and IPv6 and IPv4 written in IPv6. It is checked on the address connected to,
    after the name is looked up and on every redirect, so that a name that points elsewhere the second time it is
    looked up (DNS rebinding) gains nothing. `Any` is for a client of a program's own services, which live on
    private networks. A client is made once or twice, in `start`, so the choice costs a line, and a client that
    fetches what users give it (a webhook, the picture at a link) is never left open by a line forgotten. A list of
    hosts allowed (`hosts = HashSet<string> { "pay.example.com" }`) narrows either further.

## Limits

12. **What the remote sends is bounded:** the head of an answer 64 KB, as .NET's; a body read into a type 4 MB, or
    the limit the call names; a body compressed (`gzip`, `deflate`, and `br` and `zstd` after
    [part 16](compression.md#over-http)) counted after it is decompressed, so that a small answer cannot become
    a large one in memory.

13. **The log of a call** writes its method, its origin, the template of the path of its `Url` and not the path
    (`GET https://shop.example.com/users/{name}/orders`), its status and its time: never a value given to the
    address, its query, its headers or its body, which carry tokens and the data of users. A `Url` read from a text
    by `Url.parse` has no template, and its log writes the origin alone. *Decided before the part started ([choice
    3145](../../decisions/2026-12-08.md#what-the-log-writes-of-a-value-and-of-a-request)).*

## Errors

14. **`HttpClientError`:** `Connect(IoError)`, `Tls(TlsError)`, `Timeout`, `Cancelled`, `Status(int status,
    Problem? problem)`, `TooLarge`, `TooManyRedirects`, `Refused` (an address the policy refuses, without saying
    which address, since a user may have given the name), `BreakerOpen`, `Protocol` (the remote broke HTTP). Part
    6's `HttpError` gains `Client(HttpClientError)`, a 502 by default and nothing of it in the answer. *Built with
    the connection ([choice 3411](../../decisions/2026-12-12.md#the-connection-of-a-client)) with `Io(IoError)`, the
    stream failing after it was connected (written `a read or a write failed: `, choice 3486), and `Header(name)`,
    a header the connection writes itself given with a request; the others come with the pull requests that give
    rise to them. `TooManyRedirects` came with the redirects (choice 3478).* *`Connect` carries an
    `HttpConnectError` with the `IoError` in it since 27 December 2026
    ([choice 4414](../../decisions/2026-12-27.md#a-host-that-refused-has-an-error-of-its-own)).*

## Not taken

- **A client of the program shared by every module through a global:** SG has no globals; the client is a value
  of the state.
- **A store of cookies by default:** a handler of its own, for a program that is a browser of some site.
- **HTTP/1.1 pipelining:** HTTP/2 does what it meant to do.
- **Clients made from a description of an API (OpenAPI):** after the description of [part 7](http-routing.md), which is put off (choice 3798).
- **HTTP/3.**

## What the language gains

Nothing of its own. `Url` takes a template ([choice
3137](../../decisions/2026-12-08.md#a-template-one-feature-for-texts-kept-apart)), a feature of the language with a
[page of its own](template.md), as `Message` and `SqlText` do; its first slice, made at once, is built before the
client (choice 3392). The client, the pools and the handlers are code of `std`.

## What it costs, and how it is measured

- **Calls a second** to a server on the same machine, over kept connections and over new ones, by one task and by a
  thousand; **the time a call adds** to a remote that answers at once, at the middle and at the 99th percentile; **the
  memory of an idle connection of the pool**; against .NET's `HttpClient`, Go's `net/http` and reqwest.
- **The handlers:** the default set of proposal 9 against none, on a call that succeeds: what resilience costs when
  nothing fails.

## The slices

*Before the preview ([choices 3304 and 3305](../../decisions/2026-12-11.md#what-is-built-before-the-preview)): slices 1 and 2. The template that `Url` takes is built before them ([choice 3392](../../decisions/2026-12-12.md#a-template-made-at-once)). Slices 3 to 5 come after it.*

The client is four layers (choice 3393), each one a writer of a library can build on, and none of which can reach
past the policy of addresses: `HttpClientConnection<S>`, one connection over an `IStream` with no pool, the twin of
the server's `HttpConnection<S>`; the chain of `IHttpClientHandler` (proposal 8), whose handlers of trying again and
of the breaker come with slice 3; `IConnector`, a program's own transport, `std`'s checking the `AddressPolicy` at the
address it connects to; and the types both sides of HTTP share, `HttpHeaders`, `HttpMethod` and `Url`, the body of
an answer an `IAsyncReader`. A header is checked on every path.

1. **The client over HTTP/1.1,** in three pull requests (choice 3394): (a) `Url` and the shared types, built
   ([choices 3405 to 3409](../../decisions/2026-12-12.md#the-address-the-headers-and-the-method)); (b)
   `HttpClientConnection<S>`, its limits, its readers fuzzed, built ([choices 3410 to
   3413](../../decisions/2026-12-12.md#the-connection-of-a-client)); (c) `HttpClient`: the pool, `IConnector`, Happy
   Eyeballs, the policy of addresses, which every client names from the first slice on, the handlers, `getJsonAsync`
   and `postJsonAsync`, built ([choices 3414 to 3418](../../decisions/2026-12-13.md#the-client-of-a-pool)).
2. **HTTPS** with [part 12](tls.md), the fourth pull request (d), built ([choices 3419 to
   3422](../../decisions/2026-12-13.md#the-client-over-https)): `std` opens TLS over the stream connected, a
   connector's too; a close without `close_notify` is an error only where the close ends the body.
3. **The chain of handlers** and the set of resilience.
4. **Redirects, decompression,** proxies. The redirects are built, first of these ([choices 3477 to
   3482](../../decisions/2026-12-14.md#the-redirects-of-the-client)), and a form and parts sent after them ([choices
   3483 to 3485](../../decisions/2026-12-14.md#the-forms-a-client-sends)), and the opening of a body in gzip or
   deflate after them ([choices 3487 to 3494](../../decisions/2026-12-14.md#a-compressed-body-and-compression-a-piece-at-a-time)).
5. **HTTP/2,** with [part 15](http2.md).

Each slice is tested interpreted and compiled, under the sanitizers, against the server of part 5 and against
servers of other languages; the readers of heads and of bodies are fuzzed as a remote's answers; each is measured
before and after, the two taken in turns.
