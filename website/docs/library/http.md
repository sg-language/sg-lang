---
title: HTTP
description: HttpApp, a program built by its own start from a host and run with the errors of its endpoint answered; HttpServer, which serves an application of the program over HTTP/1.1, stops in order and answers an error or a panic itself, and reads forms and files sent as parts; HttpConnection, the server's side of HTTP/1.1 beneath it, a request pulled and answered at a time, read where it lies, with the limits a server on the internet needs on from the start; HttpClient, the client shared by a program, over a pool of connections and a policy of the addresses it may reach, HTTPS through the TLS of std, and the forms and parts it sends; HttpClientConnection, the client's side of one connection; Url, HttpHeaders and HttpMethod, which both sides share.
sidebar_position: 20
---

# HTTP

A program is built by a function of its own from the host the framework gives it, and run by
[`HttpApp.runAsync`](#httpapp), which answers the errors its endpoint gives back. Under it, `HttpServer` serves an application of the program, an [`IHttpApplication`](#ihttpapplication): it takes the
connections of its listeners, reads each request, gives it to the application with its answer in an
[`HttpContext`](#httpcontext), and stops in order ([below](#httpserver)). Beneath it,
`HttpConnection` is the server's side of HTTP/1.1 (RFC 9112) on any [`IStream`](./files.md#the-contracts-of-a-stream), a `TcpStream`, a `UnixStream` or a stream of a program's own, written in SG in
`std.http`, inside the module `std`, and a program names its types with no `use` line. There are no callbacks: the program pulls a request, looks at it, and answers it, so the
connection is an ordinary loop in an ordinary task,
and its errors, its time limits and its cancellation are those of every other task.

A request is read where it lies. The method, the target and each header are places in the connection's block,
found once and never copied, so a request costs nothing to read beyond the bytes that came. The block starts at
4 KB and grows only as far as a head needs, never for a body, which is read as a stream; once the request is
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
that type, with no table between: through a table they cost 1.5% of the processor's time for each answer
([measured](../benchmarks/library.md#http)). A stream chosen when the program runs, behind an `IStream*`,
is served through a struct of the program's own that names `IStream` and passes each call to it.

## `HttpApp`

A program of HTTP is built by a function of its own, `start`, from the host the framework gives it, and run by
`HttpApp.runAsync`, which names the host, reads [the settings of the server](#the-settings-of-the-server), calls
`start` once, binds the listeners `start` asked for (or those of the settings, or `localhost:8080`), writes in
the log where each listens and in which environment, and serves until the program is stopped. `HttpApp` is the application [`HttpServer`](#httpserver) runs; it holds the state of the program, a
struct of its own made in `start` and held `shared`, the [links](#the-pipeline) a request goes through, its
[routes](#routes), and the fallback, the endpoint of what no route takes.

```sg
struct Shop {
    atomic long served
}

struct Hello : IEndpoint {
    shared Shop shop

    public async Result<void, HttpError> handleAsync(read this, ref HttpContext ctx) {
        if ctx.request.path() != "/hello" {
            return Error(HttpError.status(404))
        }
        var count = this.shop.served.fetchAdd(1) + 1
        try await ctx.response.respondAsync(200, "text/plain", $"hello {count}\n".toString().asBytes())
        return Ok()
    }
}

async Result<HttpApp<Shop>, AppError> start(ref AppHost host) {
    var shop = new shared Shop { served = atomic 0 }
    var app = HttpApp(host, share shop)
    app.server.stopOnSignals = false
    app.listenUnix("hello.sock")
    app.fallback(new Hello { shop = share shop })
    return Ok(app)
}

// The connection, once the server listens.
async Result<UnixStream, IoError> connect() {
    for _ in 0..500 {
        var tried = await UnixStream.connectAsync("hello.sock")
        if tried is Ok(_) {
            return tried
        }
        await Task.delay(10)
    }
    return Error(IoError.ConnectionRefused)
}

// A client in the same program, so that the example ends: it asks twice, then stops the server. It
// names the trace of its requests, so that the answer is the same each time.
async Result<void, IoError> ask(CancellationSource stop) {
    for path in (List<string> { "/hello", "/other" }) {
        var conn = try await connect()
        try await conn.writeBytesAsync($"GET {path} HTTP/1.1\r\nhost: here\r\nconnection: close\r\ntraceparent: 00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01\r\n\r\n".toString().asBytes())
        var got = List<byte>()
        var buffer = byte[4096](0)
        while true {
            var n = try await conn.readBytesAsync(ref buffer[..])
            if n == 0 {
                break
            }
            got.addAll(buffer[0..n])
        }
        var text = string.fromUtf8(got[..]) ?? ""
        print($"{path}: {text.before("\r\n") ?? ""}, {text.after("\r\n\r\n") ?? ""}".toString().trim())
    }
    stop.cancel()
    return Ok()
}

async Result<void, AppError> main(List<string> args) {
    var stop = CancellationSource()
    var token = stop.token()
    var client = ask(stop)
    try await HttpApp.runAsync(start, "SHOP", args, token)
    _ = await client
    return Ok()
}
```

It prints, with the log's line on the standard error:

```text
/hello: HTTP/1.1 200 OK, hello 1
/other: HTTP/1.1 404 Not Found, {"type":"about:blank","title":"Not Found","status":404,"instance":"/other","traceId":"4bf92f3577b34da6a3ce929d0e0e4736"}
```

| Signature | What it does |
|---|---|
| `HttpApp<S> HttpApp(read AppHost host, shared S state)` | An application of `host` that holds `state`; the environment and the clock of the host are copied, so it keeps no borrow of it |
| `async Result<void, AppError> HttpApp.runAsync(read Func<ref AppHost, async Result<HttpApp<S>, AppError>> start, read string name, List<string> args = List<string>(), read CancellationToken token = CancellationToken.None)` | Runs a program: the host named `name`, its environment the variable `{name}__ENVIRONMENT`, its command line `args`; `start` called once; its listeners bound; the [work in the background](#beside-a-server) `start` added started; served until `token` is cancelled, a signal comes when `server.stopOnSignals` is on, `stop()` of the program's [life](#applifetime) is called, or a work fails. Then the server stops, and the work is told to end after it. A name that is not one, a name of an environment that is not letters, digits, `-` and `_`, an error of `start`, links added out of their [order](#the-order-of-the-links), [routes](#routes) that do not read or tie, a name two works share and a listener that does not bind end the run before it serves and before any work runs; a work that failed is the error of the run. The type `S` is found from what `start` gives |
| `void listen(ref this, read string address, ListenOptions options = ListenOptions {})` | Listens for TCP at `host:port` once the application runs, as [`HttpServer.listen`](#httpserver) does |
| `void listenUnix(ref this, read string path, ListenOptions options = ListenOptions {})` | Listens at a path of the machine once the application runs |
| `void use(ref this, IMiddleware* link)` | Adds a [link](#the-pipeline) after those added before it |
| `void useBeforeRouting(ref this, IMiddleware* link)` | Adds a link that runs before the endpoint is found, before every link of `use`; `start` adds these first, and one added after a link of `use` ends the run before it serves |
| `void useDefaults(ref this)` | Adds the links a server on the internet should have, [each in its place](#the-defaults) when the run starts: the log of requests, the forwarded headers and the hosts when the settings name them, the headers of security, and the protection against requests from other sites; one the program adds itself is taken in place of the default |
| `void useHttpLogging(ref this, HttpLogging options = HttpLogging {})` | Adds the [log of requests](#the-log-of-requests), the first link of `std`, around the rest, as ASP.NET Core's `UseHttpLogging` |
| `void useForwardedHeaders(ref this, ForwardedHeaders options = ForwardedHeaders {})` | Adds the link of [forwarded headers](#the-links-in-front), after the log, as ASP.NET Core's `UseForwardedHeaders` |
| `void useHostFiltering(ref this, HostFiltering options = HostFiltering {})` | Adds the link of [hosts](#the-links-in-front), after the forwarded headers, as ASP.NET Core's `UseHostFiltering` |
| `void usePathBase(ref this, read string base)` | Adds the link that takes `base` off the front of the path, after the host, as ASP.NET Core's `UsePathBase` |
| `void useHsts(ref this, Hsts options = Hsts {})` | Adds the link of [HSTS](#once-the-endpoint-is-found), the first once the endpoint is found, as ASP.NET Core's `UseHsts` |
| `void useHttpsRedirection(ref this, HttpsRedirection options = HttpsRedirection {})` | Adds the link that sends a request over HTTP to [HTTPS](#once-the-endpoint-is-found), after HSTS, as ASP.NET Core's `UseHttpsRedirection` |
| `void useSecurityHeaders(ref this, SecurityHeaders options = SecurityHeaders {})` | Adds the link of the [headers of security](#once-the-endpoint-is-found), after HTTPS |
| `void useNetworkFiltering(ref this, NetworkFiltering options = NetworkFiltering {})` | Adds the link of the [networks](#once-the-endpoint-is-found) taken, after the headers of security |
| `void useCors(ref this, Cors options)` | Adds the link of [CORS](#requests-from-other-origins), after the networks, as ASP.NET Core's `UseCors` |
| `void useAuthentication(ref this, Authentication options)` | Adds the link of [authentication](#who-sends-a-request), after CORS, as ASP.NET Core's `UseAuthentication` |
| `void useCrossOriginProtection(ref this, CrossOriginProtection options = CrossOriginProtection {})` | Adds the [protection against requests from other sites](#requests-from-other-origins), after authentication, as Go's `CrossOriginProtection` |
| `void useRateLimiter(ref this, RateLimiter options)` | Adds the link of [limits on rate](#limits-on-rate), after the protection, as ASP.NET Core's `UseRateLimiter` |
| `void useRequestTimeouts(ref this, RequestTimeouts options)` | Adds the link of [timeouts](#the-time-of-a-request), after the limits on rate, as ASP.NET Core's `UseRequestTimeouts` |
| `void useResponseCompression(ref this, ResponseCompression options = ResponseCompression {})` | Adds the link of [compression](#compression-of-answers), after the timeouts, as ASP.NET Core's `UseResponseCompression` |
| `void useOutputCache(ref this, OutputCache options = OutputCache {})` | Adds the link of the [cache of answers](#the-cache-of-answers), after compression, as ASP.NET Core's `UseOutputCache` |
| `void shapeProblems(ref this, IProblemShaper* shaper)` | Adds a [shaper](#iproblemshaper) run on every problem the application writes, after those added before it |
| `void fallback(ref this, IEndpoint* endpoint)` | The endpoint of a request that no [route](#routes) takes, as ASP.NET Core's `MapFallback`: a page that a script in the browser routes itself; with none, such a request is answered 404 |
| `async Result<void, IoError> handleAsync(read this, ref HttpContext ctx)` | Runs the links and the endpoint, and answers the error one of them gives back, as [`HttpError`](#httperror) says |

| Field | What it is |
|---|---|
| `HttpServerOptions server` | The options of the server, [`HttpServerOptions`](#httpserveroptions): what [the settings of the server](#the-settings-of-the-server) give, and what `start` sets over them |
| `Routes routes` | The [routes](#routes) of the application |
| `string environment` | The environment of the host, read-only |
| `Clock clock` | The [clock](./time.md#clock) of the host, read-only |

## `Routes`

A route is a method, a template and the endpoint that answers what they take, added with `app.routes.add`. A
template is segments between `/`: a word, matched as written whatever the case of its letters of ASCII (`/Orders`
finds `/orders`, `/ÜRÜN` does not find `/ürün`, and `%2E` in a template is three characters, not a `.`); `{name}`,
one whole segment that is not empty, its value; and `{*name}`, last, the rest of the path, slashes and all. The
endpoint reads a value with [`ctx.request.routeValue(name)`](#httpserverrequest), decoded: a `%2F` inside a segment
is a `/` of its value and never cuts the path in two. At each segment, from the left, a word beats `{name}`, which beats `{*name}`, among the
routes of the request's method: `POST /orders/new` finds `POST /orders/{id}` past `GET /orders/new`.

```sg
struct Show : IEndpoint {
    string name

    public async Result<void, HttpError> handleAsync(read this, ref HttpContext ctx) {
        var id = ctx.request.routeValue("id") ?? "-"
        try await ctx.response.respondAsync(200, "text/plain", $"{this.name} {id}".toString().asBytes())
        return Ok()
    }
}

struct Shop {}

async Result<HttpApp<Shop>, AppError> start(ref AppHost host) {
    var app = HttpApp(host, new shared Shop {})
    app.server.stopOnSignals = false
    app.listenUnix("routes.sock")
    app.routes.add("GET", "/orders/{id}", new Show { name = "order" })
    app.routes.add("GET", "/orders/new", new Show { name = "the form of a new order" })
    app.routes.add("POST", "/orders", new Show { name = "placed" })
    return Ok(app)
}

// The connection, once the server listens.
async Result<UnixStream, IoError> connect() {
    for _ in 0..500 {
        var tried = await UnixStream.connectAsync("routes.sock")
        if tried is Ok(_) {
            return tried
        }
        await Task.delay(10)
    }
    return Error(IoError.ConnectionRefused)
}

// A client in the same program, so that the example ends.
async Result<void, IoError> ask(CancellationSource stop) {
    for request in (List<string> { "GET /orders/7", "GET /Orders/new", "DELETE /orders", "POST /orders/" }) {
        var conn = try await connect()
        try await conn.writeBytesAsync($"{request} HTTP/1.1\r\nhost: here\r\naccept: text/plain\r\nconnection: close\r\n\r\n".toString().asBytes())
        var got = List<byte>()
        var buffer = byte[4096](0)
        while true {
            var n = try await conn.readBytesAsync(ref buffer[..])
            if n == 0 {
                break
            }
            got.addAll(buffer[0..n])
        }
        var text = string.fromUtf8(got[..]) ?? ""
        var allow = ""
        for line in text.split("\r\n") {
            if line.startsWith("allow:") || line.startsWith("location:") {
                allow = $" ({line})".toString()
            }
        }
        print($"{request}: {text.before("\r\n") ?? ""}{allow}, {text.after("\r\n\r\n") ?? ""}".toString().trim())
    }
    stop.cancel()
    return Ok()
}

async Result<void, AppError> main(List<string> args) {
    var stop = CancellationSource()
    var token = stop.token()
    var client = ask(stop)
    try await HttpApp.runAsync(start, "SHOP", args, token)
    _ = await client
    return Ok()
}
```

It prints, with the log's line on the standard error:

```text
GET /orders/7: HTTP/1.1 200 OK, order 7
GET /Orders/new: HTTP/1.1 200 OK, the form of a new order -
DELETE /orders: HTTP/1.1 405 Method Not Allowed (allow: OPTIONS, POST), Method Not Allowed
POST /orders/: HTTP/1.1 308 Permanent Redirect (location: /orders),
```

A path that routes of other methods take is answered 405 with `allow`, which names their methods, `HEAD` with
`GET`, and `OPTIONS`. `HEAD` with no route of its own goes to the route of `GET`, and the server sends the head
alone; `OPTIONS` with no route of its own is answered 204 with `allow`. A slash at the end counts: `/orders` and
`/orders/` are two paths, and a request that no route takes, whose path with the slash added or taken away has a
route of its method, is sent there with 308, its query kept, unless that would lead off the site (`/\host/`).
`{*name}` takes no path that ends before it: `/files` is sent to `/files/` by the route `/files/{*path}`. A path
with a segment `.` or `..`, `%2E` a `.`, is answered 400. These answers, like an endpoint's, come after the links
of `use`; what no route takes goes to the [fallback](#httpapp), else is answered 404.

The route is found once, where the links of `useBeforeRouting` end and those of `use` begin: a link before
routing sees no value of a route, a link of `use` sees them. The routes are made into a tree of segments as they
are added, and a request walks it once, in time that follows its path and not the number of routes; finding the
route allocates nothing. An application with no routes looks at nothing.

Two routes of one method that some path takes, of which neither is more specific than the other, are an error of
the start, as is a template that does not read: `runAsync` names every one and ends the run before it serves.

```text
the routes `GET /orders/{id}` and `GET /{a}/edit` both take some requests, `/orders/edit` among them, and neither is more specific than the other: a request would not know which to go to
the route `GET /v{n}`: a segment is a value or a word, not both: `v{n}`
```

`app.routes` is a `Routes<S>`, of the state `S` of the application, which it gives to the endpoints of
[functions](#endpoints-of-a-function).

| Signature | What it does |
|---|---|
| `void add(ref this, read string method, read string template, IEndpoint* endpoint, read Route route = Route {})` | Adds a route: requests of `method`, a token found whatever the case of its letters, whose path `template` takes are answered by `endpoint`. A template starts with `/`; it has no empty segment but the last, no `?` or `#`, no `.` or `..`, no segment that is a value and a word (`/v{n}`), no name twice, and `{*name}` only last; a name is letters and digits of ASCII and `_`, no digit first. A template that does not read, and a route that ties with one added before, is not added, and `HttpApp.runAsync` names it before it listens |
| `void get<T, A>(ref this, read string template, Func<T, read S, ref HttpContext, async Result<A, HttpError>> endpoint, read Route route = Route {}) where T : IDecodable where A : IAnswer` | Adds a route of `GET` whose endpoint is a function, async or not, as [below](#endpoints-of-a-function) |
| `void delete<T, A>(ref this, read string template, Func<T, read S, ref HttpContext, async Result<A, HttpError>> endpoint, read Route route = Route {}) where T : IDecodable where A : IAnswer` | The same for `DELETE` |
| `void map<T, A>(ref this, read List<string> methods, read string template, Func<T, read S, ref HttpContext, async Result<A, HttpError>> endpoint, read Route route = Route {}) where T : IDecodable where A : IAnswer` | The same for each of `methods`: an endpoint of other methods, which reads a body itself from the context |
| `void post<T, B, A>(ref this, read string template, Func<T, B, read S, ref HttpContext, async Result<A, HttpError>> endpoint, read Route route = Route {}) where T : IDecodable where B : IDecodable, ISendable where A : IAnswer` | Adds a route of `POST` whose endpoint is a function that takes the body after the struct, as [below](#endpoints-of-a-body) |
| `void put<T, B, A>(ref this, read string template, Func<T, B, read S, ref HttpContext, async Result<A, HttpError>> endpoint, read Route route = Route {}) where T : IDecodable where B : IDecodable, ISendable where A : IAnswer` | The same for `PUT` |
| `void patch<T, B, A>(ref this, read string template, Func<T, B, read S, ref HttpContext, async Result<A, HttpError>> endpoint, read Route route = Route {}) where T : IDecodable where B : IDecodable, ISendable where A : IAnswer` | The same for `PATCH` |
| `void filter(ref this, IEndpointFilter* filter)` | Gives the endpoint of every route a [filter](#filters-of-an-endpoint), the routes added before and after; the first given runs first |
| `RouteGroup<T> group<T>(ref this, read string prefix, shared T state, read Route route = Route {}) from this where T : ISendable` | A [group](#groups-of-routes) of routes whose templates start with `prefix`, its endpoints given `state` |
| `RouteGroup<T> host<T>(ref this, read string host, shared T state, read Route route = Route {}) from this where T : ISendable` | A group whose routes a request to `host` alone sees, its port aside: `api.example.com`, or `*.example.com` for every name below it |
| `void health(ref this, read string prefix, Health? health = null, read Route route = Route {})` | Adds the [probes of health](#the-probes-of-health) under `prefix`, `GET {prefix}/live` and `GET {prefix}/ready`, as ASP.NET Core's `MapHealthChecks` |
| `void files(ref this, read string prefix, read string folder, read StaticFiles options = StaticFiles {}, read Route route = Route {})` | Adds the [files](#files) of `folder` under `prefix`, `GET` and `HEAD` of `{prefix}/{*path}`, `/` for the whole site, as ASP.NET Core's `MapStaticAssets` |
| `RouteGroup<T> listener<T>(ref this, read string name, shared T state, read Route route = Route {}) from this where T : ISendable` | A group whose routes a request through the listener `name` alone sees (`ListenOptions.name`) |
| `Links links(read this)` | The [links](#links-made-from-a-route) to the routes added so far, as `ctx.links` gives them in a request: for links made outside one |

| Field | What it is |
|---|---|
| `RouterOptions options` | How the routes are found |
| `ApiVersioning versioning` | How the [versions of the API](#versions-of-an-api) a request asks for are read, read when `HttpApp.runAsync` starts |

`RouterOptions` has one field: `bool redirectSlash = true`, whether a request is sent with 308 to the path with
the slash at its end added or taken away.

## Endpoints of a function

An endpoint is most often a function, given to `app.routes.get` or `delete` with its template. It takes one
struct of what the route and the query say, the state of the application and the context, and gives back an
[answer](#ianswer) or an error; the types of the struct and of the answer are found from the function, which is
async or not. One of `post`, `put` or `patch` takes the [body](#endpoints-of-a-body) too.

```sg
struct Order : IEncodable {
    long id
    bool withLines
}

// What a request of an order says: `id` from the route, `withLines` from the query.
struct OrderKey : IDecodable {
    long id
    bool withLines = false
}

struct Shop {
    string name
}

async Result<JsonAnswer<Order>, HttpError> getOrder(OrderKey key, read Shop shop, ref HttpContext ctx) {
    if key.id == 0 {
        return Error(HttpError.status(404))
    }
    return Ok(JsonAnswer { value = Order { id = key.id, withLines = key.withLines } })
}

// A function that does not wait is an endpoint too.
Result<NoContent, HttpError> deleteOrder(OrderKey key, read Shop shop, ref HttpContext ctx) {
    return Ok(NoContent {})
}

async Result<HttpApp<Shop>, AppError> start(ref AppHost host) {
    var app = HttpApp(host, new shared Shop { name = "corner" })
    app.server.stopOnSignals = false
    app.listenUnix("endpoints.sock")
    app.routes.get("/orders/{id}", getOrder)
    app.routes.delete("/orders/{id}", deleteOrder)
    return Ok(app)
}

// The connection, once the server listens.
async Result<UnixStream, IoError> connect() {
    for _ in 0..500 {
        var tried = await UnixStream.connectAsync("endpoints.sock")
        if tried is Ok(_) {
            return tried
        }
        await Task.delay(10)
    }
    return Error(IoError.ConnectionRefused)
}

// A client in the same program, so that the example ends. Each request names its trace, which the
// answer of an error gives back.
async Result<void, IoError> ask(CancellationSource stop) {
    for request in (List<string> { "GET /orders/7?withLines=true", "GET /orders/seven?withLines=maybe", "DELETE /orders/7" }) {
        var conn = try await connect()
        try await conn.writeBytesAsync($"{request} HTTP/1.1\r\nhost: here\r\naccept: application/json\r\ntraceparent: 00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01\r\nconnection: close\r\n\r\n".toString().asBytes())
        var got = List<byte>()
        var buffer = byte[4096](0)
        while true {
            var n = try await conn.readBytesAsync(ref buffer[..])
            if n == 0 {
                break
            }
            got.addAll(buffer[0..n])
        }
        var text = string.fromUtf8(got[..]) ?? ""
        print($"{request}: {text.before("\r\n") ?? ""}, {text.after("\r\n\r\n") ?? ""}".toString().trim())
    }
    stop.cancel()
    return Ok()
}

async Result<void, AppError> main(List<string> args) {
    var stop = CancellationSource()
    var token = stop.token()
    var client = ask(stop)
    try await HttpApp.runAsync(start, "SHOP", args, token)
    _ = await client
    return Ok()
}
```

It prints, with the log's line on the standard error:

```text
GET /orders/7?withLines=true: HTTP/1.1 200 OK, {"id":7,"withLines":true}
GET /orders/seven?withLines=maybe: HTTP/1.1 400 Bad Request, {"type":"https://sg-lang.org/problems/invalid-request","title":"The request has values that are not taken.","status":400,"detail":"The route or the query does not read as the type the endpoint asks for.","instance":"/orders/seven","traceId":"4bf92f3577b34da6a3ce929d0e0e4736","errors":[{"parameter":"id","code":"wrongKind","detail":"must be a whole number"},{"parameter":"withLines","code":"wrongKind","detail":"must be true or false"}]}
DELETE /orders/7: HTTP/1.1 204 No Content,
```

The struct is read by the rules of [`IDecodable`](./encoding.md#reading-a-value-from-a-format): a field whose name is a value of the
template takes the value of the route, and any other a value of the query, a name found whatever the case of its
letters of ASCII (`?WithLines=true`). A field that is a `T?` or has a default may be left out; a list takes a key
written several times (`?tag=a&tag=b`), and any other field given twice is an error. A number is written as it
is (`7`, `-2`, `0.5`), a `bool` is `true` or `false` whatever the case of its letters, an enum is the name of its
variant the same way, a `char` one character, and a type with a text of its own, a `Duration`, is read from it
(`25s`). An empty value, `?page=`, is a value: a text takes it, a number does not. A name of the query that is no
field is passed over.

What does not read, and a check of [`IValidatable`](./encoding.md#ivalidatable-and-checks) that fails, is answered
400 before the function is called, with each error placed by `parameter`, as an [`HttpError`](#httperror) of the
variant `Values`. At most 100 errors are told.

The start checks what the route and the query cannot give: a type that is not a struct, a field that holds a
struct, a map, a union, bytes, a value of any kind or a list in a list, a value of the template that is not a field
of the struct, and one that is a list. `runAsync` names each and ends the run before it serves.

```text
the route `GET /nothing/{id}`: `{id}` is not a field of `NoArgs`, which its endpoint asks for
the route `GET /nested`: the field `inner` of `Nested` holds a struct, which the route and the query do not give: they give a field one value of a text, or a list of them
```

An endpoint that asks for nothing takes `NoArgs`, a struct of `std` with no fields. One that reads a body as a
stream, or the parts of a form, itself takes what it needs from the context, `ctx.request.bodyReader()`.

## Endpoints of a body

An endpoint given to `app.routes.post`, `put` or `patch` takes the body after the struct of the route and the
query, read by the type the request says. Its type is found from the function too.

```sg
struct Order : IEncodable {
    long id
    string customer
    int count
}

struct NewOrder : IDecodable, IValidatable {
    string customer
    int count = 1

    public void validate(read this, ref Checks check) {
        check.range("count", this.count, 1, 100)
    }
}

struct Shop {
    string name
}

async Result<Created<Order>, HttpError> placeOrder(NoArgs args, NewOrder order, read Shop shop, ref HttpContext ctx) {
    return Ok(Created { location = "/orders/12", value = Order { id = 12, customer = order.customer.clone(), count = order.count } })
}

async Result<HttpApp<Shop>, AppError> start(ref AppHost host) {
    var app = HttpApp(host, new shared Shop { name = "corner" })
    app.server.stopOnSignals = false
    app.listenUnix("bodies.sock")
    app.routes.post("/orders", placeOrder)
    return Ok(app)
}

// The connection, once the server listens.
async Result<UnixStream, IoError> connect() {
    for _ in 0..500 {
        var tried = await UnixStream.connectAsync("bodies.sock")
        if tried is Ok(_) {
            return tried
        }
        await Task.delay(10)
    }
    return Error(IoError.ConnectionRefused)
}

// A client in the same program, so that the example ends: a body of each type, and a type the route does
// not take. Each request names its trace, which the answer of an error gives back.
async Result<void, IoError> ask(CancellationSource stop) {
    var bodies = List<string> {
        "application/json", "{\"customer\":\"ada\",\"count\":2}",
        "application/x-www-form-urlencoded", "customer=bo&count=3",
        "application/x-www-form-urlencoded", "customer=cy&count=0",
        "text/plain", "ada"
    }
    var i = 0
    while i < bodies.length() {
        var conn = try await connect()
        try await conn.writeBytesAsync($"POST /orders HTTP/1.1\r\nhost: here\r\naccept: application/json\r\ntraceparent: 00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01\r\ncontent-type: {bodies[i]}\r\ncontent-length: {bodies[i + 1].length()}\r\nconnection: close\r\n\r\n{bodies[i + 1]}".toString().asBytes())
        var got = List<byte>()
        var buffer = byte[4096](0)
        while true {
            var n = try await conn.readBytesAsync(ref buffer[..])
            if n == 0 {
                break
            }
            got.addAll(buffer[0..n])
        }
        var text = string.fromUtf8(got[..]) ?? ""
        print($"{bodies[i]} {bodies[i + 1]}: {text.before("\r\n") ?? ""}, {text.after("\r\n\r\n") ?? ""}".toString().trim())
        i += 2
    }
    stop.cancel()
    return Ok()
}

async Result<void, AppError> main(List<string> args) {
    var stop = CancellationSource()
    var token = stop.token()
    var client = ask(stop)
    try await HttpApp.runAsync(start, "SHOP", args, token)
    _ = await client
    return Ok()
}
```

It prints, with the log's line on the standard error:

```text
application/json {"customer":"ada","count":2}: HTTP/1.1 201 Created, {"id":12,"customer":"ada","count":2}
application/x-www-form-urlencoded customer=bo&count=3: HTTP/1.1 201 Created, {"id":12,"customer":"bo","count":3}
application/x-www-form-urlencoded customer=cy&count=0: HTTP/1.1 422 Unprocessable Content, {"type":"https://sg-lang.org/problems/invalid-request","title":"The request has values that are not taken.","status":422,"detail":"The form does not read as the type the endpoint asks for.","instance":"/orders","traceId":"4bf92f3577b34da6a3ce929d0e0e4736","errors":[{"pointer":"#/count","code":"range","detail":"must be from 1 to 100"}]}
text/plain ada: HTTP/1.1 415 Unsupported Media Type, {"type":"about:blank","title":"Unsupported Media Type","status":415,"instance":"/orders","traceId":"4bf92f3577b34da6a3ce929d0e0e4736"}
```

The body is read by its `content-type`, and the function is called once it has read:

| The body | How it is read |
|---|---|
| JSON: `application/json`, or a type of `application` that ends in `+json`, `application/merge-patch+json` | By [`readJsonAsync`](#httpserverrequest): 1 MiB at most, past it 413; a text that is not JSON 400; values not taken, a check of [`IValidatable`](./encoding.md#ivalidatable-and-checks) among them, 422 with each placed by `pointer` |
| A form: `application/x-www-form-urlencoded` | When the body's type is a struct the query could fill, its fields values of a text and lists of them, by the rules of the [query](#endpoints-of-a-function): names found whatever the case of their letters of ASCII, a field given twice that is no list an error, a name no field has passed over. Its values not taken are an [`HttpError`](#httperror) of the variant `Form`, 422, each placed by `pointer`, `#/count`. A body that holds a struct, a map or a union, or that is no struct, a list, is read from JSON alone. A form the server refuses, past a [limit](#httpformoptions) or not UTF-8, is answered by the server |

Each with no `charset` or `utf-8`. Another type, another charset, and none are answered 415, with `accept-post` for
`POST` and `accept-patch` for `PATCH` naming the types the route takes; a request with no body, or one of
`content-length: 0`, is answered 400. The struct of the route and the query is read first, and when it does not
read, the body is not looked at. An endpoint of a method that sends no body is written with `map`.

A browser sends a form from a page of another site without asking first: an endpoint that changes something for a
user it knows by a cookie checks where its requests come from, `sec-fetch-site` and `origin`.

## Filters of an endpoint

A filter given with `app.routes.filter` runs around the call of the endpoint of every route, once what the endpoint
asks for has been read and checked, which a link of the [pipeline](#the-pipeline) cannot see: it runs before they
are read. It is an [`IEndpointFilter`](#iendpointfilter), given an [`EndpointCall`](#endpointcall), which lends
the struct of the route and the query and the body, and calls the endpoint with `call.nextAsync`. A filter that
does not call it answers in place of the endpoint, or gives back an error; one that does reads, once it returns,
the status the answer was written with.

```sg
struct OrderKey : IDecodable {
    long id
}

struct Order : IEncodable {
    long id
    string customer
}

struct Shop {
    string name
}

// Orders below 100 are archived: the filter answers for them, and the endpoint is not called.
struct Archived : IEndpointFilter {
    public async Result<void, HttpError> invokeAsync(read this, ref HttpContext ctx, ref EndpointCall call) {
        var key = call.args<OrderKey>()
        if key is not null && key.id < 100 {
            return Error(HttpError.problem(410, "Gone", $"Order {key.id} is archived.".toString()))
        }
        return await call.nextAsync(ref ctx)
    }
}

// Writes each call of an endpoint and the status of its answer.
struct Calls : IEndpointFilter {
    public async Result<void, HttpError> invokeAsync(read this, ref HttpContext ctx, ref EndpointCall call) {
        var done = await call.nextAsync(ref ctx)
        var status = done is Ok ? $"{call.status()}".toString() : "an error"
        print($"  called {ctx.request.path()}: {status}".toString())
        return done
    }
}

async Result<JsonAnswer<Order>, HttpError> getOrder(OrderKey key, read Shop shop, ref HttpContext ctx) {
    return Ok(JsonAnswer { value = Order { id = key.id, customer = shop.name.clone() } })
}

async Result<HttpApp<Shop>, AppError> start(ref AppHost host) {
    var app = HttpApp(host, new shared Shop { name = "corner" })
    app.server.stopOnSignals = false
    app.listenUnix("filters.sock")
    app.routes.filter(new Calls {})
    app.routes.filter(new Archived {})
    app.routes.get("/orders/{id}", getOrder)
    return Ok(app)
}

// The connection, once the server listens.
async Result<UnixStream, IoError> connect() {
    for _ in 0..500 {
        var tried = await UnixStream.connectAsync("filters.sock")
        if tried is Ok(_) {
            return tried
        }
        await Task.delay(10)
    }
    return Error(IoError.ConnectionRefused)
}

// A client in the same program, so that the example ends: an order, one that is archived, and a
// path whose order is not a number.
async Result<void, IoError> ask(CancellationSource stop) {
    for path in read (List<string> { "/orders/120", "/orders/7", "/orders/x" }) {
        var conn = try await connect()
        try await conn.writeBytesAsync($"GET {path} HTTP/1.1\r\nhost: here\r\naccept: application/json\r\ntraceparent: 00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01\r\nconnection: close\r\n\r\n".toString().asBytes())
        var got = List<byte>()
        var buffer = byte[4096](0)
        while true {
            var n = try await conn.readBytesAsync(ref buffer[..])
            if n == 0 {
                break
            }
            got.addAll(buffer[0..n])
        }
        var text = string.fromUtf8(got[..]) ?? ""
        print($"{path}: {text.before("\r\n") ?? ""}, {text.after("\r\n\r\n") ?? ""}".toString().trim())
    }
    stop.cancel()
    return Ok()
}

async Result<void, AppError> main(List<string> args) {
    var stop = CancellationSource()
    var token = stop.token()
    var client = ask(stop)
    try await HttpApp.runAsync(start, "SHOP", args, token)
    _ = await client
    return Ok()
}
```

It prints, with the log's line on the standard error:

```text
  called /orders/120: 200
/orders/120: HTTP/1.1 200 OK, {"id":120,"customer":"corner"}
  called /orders/7: an error
/orders/7: HTTP/1.1 410 Gone, {"type":"about:blank","title":"Gone","status":410,"detail":"Order 7 is archived.","instance":"/orders/7","traceId":"4bf92f3577b34da6a3ce929d0e0e4736"}
/orders/x: HTTP/1.1 400 Bad Request, {"type":"https://sg-lang.org/problems/invalid-request","title":"The request has values that are not taken.","status":400,"detail":"The route or the query does not read as the type the endpoint asks for.","instance":"/orders/x","traceId":"4bf92f3577b34da6a3ce929d0e0e4736","errors":[{"parameter":"id","code":"wrongKind","detail":"must be a whole number"}]}
```

A filter is given every route, those added before it and after, the routes of `add` too. The first given runs
first, outside those given after it, as ASP.NET Core's endpoint filters do: what each does before `nextAsync` runs
in the order they were given, and what each does after it in the other order. A request is filtered only once
its route is found and what the endpoint asks for has read: a value of the route, the query or the body that does
not read is answered 400, 413, 415 or 422 without them, and so are 405, the 204 to `OPTIONS`, the 308 of the slash
and the fallback. An error the endpoint gives back reaches the filters as what `nextAsync` returns, and one of
them may answer it itself; else it is answered by the application, after the filters, which see the status 0.

The endpoint is given what it asks for: once it has been called, `call.args<T>()` and `call.body<B>()` are
`null`, and a filter cannot call it again. A filter that calls `nextAsync` a second time runs the filters after it
again, and a panic when they would call the endpoint once more. An endpoint with no filters pays nothing for them;
one with filters keeps what it asks for in an [`Items`](./collections.md#items) for the time of the call.

## Groups of routes

A group gathers routes under a prefix, a host or a listener, with a state, links and filters of their own: a
feature of a program, or a package, adds its routes to a group it is handed, and sees its own state and nothing of
the program's. `app.routes.group(prefix, share state)` gives a [`RouteGroup<S>`](#routegroup), lent from the
routes for as long as it is used; its routes are added as those of `app.routes` are, their templates after the
prefix, `""` for the prefix itself, and its endpoints of a function are given its state.

```sg
struct Tenants {
    List<string> names
}

struct Shop {
    string name
    shared Tenants tenants
}

struct TenantKey : IDecodable {
    int id
}

// What a feature gives: it adds its routes to a group of its own state.
void addRoutes(ref RouteGroup<Tenants> group) {
    group.get("", listTenants)
    group.get("/{id}", getTenant)
}

Result<TextAnswer, HttpError> listTenants(NoArgs args, read Tenants tenants, ref HttpContext ctx) {
    return Ok(TextAnswer { text = $"{tenants.names.length()} tenants".toString() })
}

Result<TextAnswer, HttpError> getTenant(TenantKey key, read Tenants tenants, ref HttpContext ctx) {
    var name = tenants.names.get(key.id) ?? return Error(HttpError.status(404))
    return Ok(TextAnswer { text = name.clone() })
}

Result<TextAnswer, HttpError> home(NoArgs args, read Shop shop, ref HttpContext ctx) {
    return Ok(TextAnswer { text = $"the site of {shop.name}".toString() })
}

Result<TextAnswer, HttpError> apiHome(NoArgs args, read Shop shop, ref HttpContext ctx) {
    return Ok(TextAnswer { text = $"the API of {shop.name}".toString() })
}

// A link of the group of the tenants alone.
struct Noted : IMiddleware {
    public async Result<void, HttpError> invokeAsync(read this, ref HttpContext ctx, read Next next) {
        print($"  the link of the tenants sees {ctx.request.path()}".toString())
        return await next.runAsync(ref ctx)
    }
}

async Result<HttpApp<Shop>, AppError> start(ref AppHost host) {
    var shop = new shared Shop { name = "the corner", tenants = new shared Tenants { names = List<string> { "acme", "globex" } } }
    var app = HttpApp(host, share shop)
    app.server.stopOnSignals = false
    app.listenUnix("groups.sock")
    app.routes.get("/", home)
    var tenants = app.routes.group("/api/tenants", share shop.tenants)
    tenants.use(new Noted {})
    addRoutes(ref tenants)
    var api = app.routes.host("api.example.com", share shop)
    api.get("/", apiHome)
    return Ok(app)
}

// The connection, once the server listens.
async Result<UnixStream, IoError> connect() {
    for _ in 0..500 {
        var tried = await UnixStream.connectAsync("groups.sock")
        if tried is Ok(_) {
            return tried
        }
        await Task.delay(10)
    }
    return Error(IoError.ConnectionRefused)
}

// A client in the same program, so that the example ends.
async Result<void, IoError> ask(CancellationSource stop) {
    var asked = List<string> { "GET /api/tenants", "GET /api/tenants/1", "DELETE /api/tenants", "GET /", "GET /" }
    var hosts = List<string> { "here", "here", "here", "here", "API.example.com:8443" }
    for i in 0..asked.length() {
        var conn = try await connect()
        try await conn.writeBytesAsync($"{asked[i]} HTTP/1.1\r\nhost: {hosts[i]}\r\naccept: text/plain\r\nconnection: close\r\n\r\n".toString().asBytes())
        var got = List<byte>()
        var buffer = byte[4096](0)
        while true {
            var n = try await conn.readBytesAsync(ref buffer[..])
            if n == 0 {
                break
            }
            got.addAll(buffer[0..n])
        }
        var text = string.fromUtf8(got[..]) ?? ""
        print($"{asked[i]} to {hosts[i]}: {text.before("\r\n") ?? ""}, {text.after("\r\n\r\n") ?? ""}".toString().trim())
    }
    stop.cancel()
    return Ok()
}

async Result<void, AppError> main(List<string> args) {
    var stop = CancellationSource()
    var token = stop.token()
    var client = ask(stop)
    try await HttpApp.runAsync(start, "SHOP", args, token)
    _ = await client
    return Ok()
}
```

It prints, with the log's line on the standard error:

```text
  the link of the tenants sees /api/tenants
GET /api/tenants to here: HTTP/1.1 200 OK, 2 tenants
  the link of the tenants sees /api/tenants/1
GET /api/tenants/1 to here: HTTP/1.1 200 OK, globex
DELETE /api/tenants to here: HTTP/1.1 405 Method Not Allowed, Method Not Allowed
GET / to here: HTTP/1.1 200 OK, the site of the corner
GET / to API.example.com:8443: HTTP/1.1 200 OK, the API of the corner
```

Every group is given a state, the program's own most often: the program gives its state a name, `var shop = new
shared Shop {...}`, and the application `share shop`. A prefix is `""` or starts with `/`, ends with no `/`, may
have values (`/tenants/{tenant}`) and has no `{*name}`; a template of a group is `""`, for the prefix itself, or
starts with `/`, so `/api/tenants/` is the prefix and `"/"`. A group is kept in a variable before it is handed on:
a value made by a call is lent `read`, never `ref`. While a group is used, the routes it was lent from wait: a
borrow ends at its last use.

`app.routes.host(name, share state)` gives a group whose routes only a request to that host sees, its port aside
and the case of its letters ignored; `*.example.com` is every name below `example.com`, not the name itself.
`app.routes.listener(name, share state)` gives one whose routes only a request through the listener of that name
sees, as [`ListenOptions.name`](#listenoptions) names it: a port of the inner network, a Unix socket. A request
that does not see a route finds it no more than a path no route has: it goes to the fallback, 404 with none, and
405 with its `allow`, 204 to `OPTIONS` and 308 are made from the routes it sees, so nothing says the others are
there. A group inside a group, `group.group(prefix, share state)`, adds its prefix after the other's and keeps its
host and listener; `group.host` and `group.listener` give one that replaces them.

The template comes first: a request finds the most specific route it sees. Of routes of one template, the one of
a listener comes before one of none, the one of a host before one of `*.` and a name, the longer name first,
before one of none, so `/` of `api.example.com`, `/` of `*.example.com` and `/` are three routes. Two routes a
request could both find of which neither is more specific end the run before it serves, as two templates that tie
do: a route of a host and one of a listener, of one template, are such two.

The links a group's `use` gives run for its routes alone, once the links of the application's `use` have run and
the route is found, before the filters of the endpoint; those its `filter` gives run after the filters of every
route. Those of an outer group run first, and those given after the routes are theirs too. The answers the routes
give themselves, 405, 308 and 204 to `OPTIONS`, and the fallback run none of them. A link or a filter for one
route is a group of one, `app.routes.group("", share state)`. Groups that do not read, a host with a port among
them, are errors of the start:

```text
the group `/admin/`: a prefix ends with no `/`, which the template of each route starts with: `/admin`
the group of the host `api.example.com:8080`: a host is a name, `api.example.com`, or `*.` before one for every name below it, `*.example.com`, with no port: a group of a listener takes the requests of a port
the routes `GET /y` of the host `shop.example.com` and `GET /y` of the listener `admin` both take some requests, those through `admin` to `shop.example.com`, and neither is more specific than the other: a request would not know which to go to
```

A program of many endpoints keeps each feature in a folder of its own, which adds its routes to the group it is
handed: [a program of many endpoints](./many-endpoints.md) builds one.

## What a route says of itself

A route says what the links before its endpoint need to know of it with a [`Route`](#route), given after the
endpoint: a `name` of its own, and `maxBodyBytes`, the most bytes of a request's body in place of the server's
limit, for an endpoint that takes uploads. A group given one, after its state, gives it to each of its routes; a
route's own is over its group's, and a group's over that of the group it is in.

Once the route of a request is found, `ctx.endpoint` holds its [`Endpoint`](#endpoint): its name, the method, the
template with the prefixes of its groups, and what its route says, for the links of `use` and the filters, as
ASP.NET Core's `HttpContext.GetEndpoint()`. The name is the one `Route` gives, else the method and the template,
`GET /orders/{id}`: as in ASP.NET Core, the function of a route gives it no name, since one function may be given to
several routes. A link of `useBeforeRouting` finds `null`, and so does every link for a request no route takes: those answered 405, 308 and 204 to `OPTIONS`, and the fallback. `HEAD` finds the endpoint of `GET`.
The limit of a body is set when the route is found, so a link after it may set another with
[`ctx.request.setMaxBodyBytes`](#httpserverrequest).

```sg
struct Shop {
    string name
}

struct OrderKey : IDecodable {
    long id
}

struct Upload : IDecodable {
    string name
}

// A link that writes what the routes found.
struct Logged : IMiddleware {
    public async Result<void, HttpError> invokeAsync(read this, ref HttpContext ctx, read Next next) {
        var endpoint = read ctx.endpoint
        if endpoint is null {
            print("  no endpoint")
        } else {
            var said = $"  {endpoint.method} {endpoint.template}, named {endpoint.name}".toString()
            var limit = endpoint.route.maxBodyBytes
            if limit is not null {
                said = $"{said}, a body of at most {limit} bytes".toString()
            }
            print(said)
        }
        return await next.runAsync(ref ctx)
    }
}

Result<TextAnswer, HttpError> getOrder(OrderKey key, read Shop state, ref HttpContext ctx) {
    return Ok(TextAnswer { text = $"order {key.id}".toString() })
}

Result<TextAnswer, HttpError> upload(NoArgs args, Upload body, read Shop state, ref HttpContext ctx) {
    return Ok(TextAnswer { text = $"kept {body.name}".toString() })
}

async Result<HttpApp<Shop>, AppError> start(ref AppHost host) {
    var shop = new shared Shop { name = "corner" }
    var app = HttpApp(host, share shop)
    app.server.stopOnSignals = false
    app.listenUnix("said.sock")
    app.use(new Logged {})
    app.routes.get("/orders/{id}", getOrder)
    var files = app.routes.group("/files", share shop, Route { maxBodyBytes = 50_000_000 })
    files.post("", upload, Route { name = "upload" })
    return Ok(app)
}

// The connection, once the server listens.
async Result<UnixStream, IoError> connect() {
    for _ in 0..500 {
        var tried = await UnixStream.connectAsync("said.sock")
        if tried is Ok(_) {
            return tried
        }
        await Task.delay(10)
    }
    return Error(IoError.ConnectionRefused)
}

// A client in the same program, so that the example ends.
async Result<void, IoError> ask(CancellationSource stop) {
    var asked = List<string> {
        "GET /orders/7 HTTP/1.1\r\nhost: here\r\nconnection: close\r\n\r\n",
        "POST /files HTTP/1.1\r\nhost: here\r\ncontent-type: application/json\r\ncontent-length: 16\r\nconnection: close\r\n\r\n{\"name\":\"a.txt\"}",
        "GET /nowhere HTTP/1.1\r\nhost: here\r\naccept: text/plain\r\nconnection: close\r\n\r\n"
    }
    for request in read asked {
        var conn = try await connect()
        try await conn.writeBytesAsync(request.asBytes())
        var got = List<byte>()
        var buffer = byte[4096](0)
        while true {
            var n = try await conn.readBytesAsync(ref buffer[..])
            if n == 0 {
                break
            }
            got.addAll(buffer[0..n])
        }
        var text = string.fromUtf8(got[..]) ?? ""
        print($"{request.before(" HTTP") ?? ""}: {text.before("\r\n") ?? ""}, {text.after("\r\n\r\n") ?? ""}".toString().trim())
    }
    stop.cancel()
    return Ok()
}

async Result<void, AppError> main(List<string> args) {
    var stop = CancellationSource()
    var token = stop.token()
    var client = ask(stop)
    try await HttpApp.runAsync(start, "SHOP", args, token)
    _ = await client
    return Ok()
}
```

It prints, with the log's line on the standard error:

```text
  GET /orders/{id}, named GET /orders/{id}
GET /orders/7: HTTP/1.1 200 OK, order 7
  POST /files, named upload, a body of at most 50000000 bytes
POST /files: HTTP/1.1 200 OK, kept a.txt
  no endpoint
GET /nowhere: HTTP/1.1 404 Not Found, Not Found
```

The routes of one name have one template, of any method, as ASP.NET Core's attribute routes: `get` and `delete`
of `/orders/{id}` can share one. A name given to two templates ends the run before it serves, as an empty name, a
negative limit and a name given to a group do:

```text
the routes `GET /a` and `GET /b` are both named `same`, and the routes of one name have one template
the route `POST /d`: `maxBodyBytes` is -1: a limit is not negative
the group `/named`: a group gives its routes no name, as the routes of one name have one template: `Route { name = ... }` is given to a route
```

## Links made from a route

A link to an endpoint is made from its function and the struct the function is given: `ctx.links.path(getOrder,
OrderKey { id = 7 })` is the path of the route of `getOrder`, its groups' prefixes in front, with those values,
as ASP.NET Core's `LinkGenerator` makes one. The function says the struct, so a struct of another type is an
error of the compiler, and the link reads back as the same struct: each field the template names fills its
segment, and the others go to the query in the order of the struct, each item of a list under the name again, a
`T?` that holds nothing left out, and a field at its default written. Each value is escaped where it goes: in a
segment a byte that is not a letter, a digit or one of `-._~` is `%` and two digits, so a `/` in a value is `%2F`,
in `{*name}` its slashes kept, and in the query an `&` is `%26`. The struct names `IEncodable` beside `IDecodable`.

`ctx.links` holds the links in a request, and `app.routes.links()` makes them of the routes added so far, for what
makes links outside one, a work in the background that sends them in a mail. A link goes to a route of `get`,
`delete` or `map`; a route that takes a body has none yet. A function given to several templates links to the one
whose routes `Route` gives no name, and the others are named. A value of a segment that is a word of another route at that place, `new` for
`/orders/{id}` beside `/orders/new`, leads to that route, as it does in ASP.NET Core: a word is found first.

```sg
struct Shop {}

struct OrderKey : IDecodable, IEncodable {
    long id
    bool lines = false
    List<string> tags = List<string>()
}

struct FileKey : IDecodable, IEncodable {
    string path
}

Result<TextAnswer, HttpError> getOrder(OrderKey key, read Shop state, ref HttpContext ctx) {
    return Ok(TextAnswer { text = $"order {key.id}, lines {key.lines}, tags {key.tags}".toString() })
}

Result<TextAnswer, HttpError> getFile(FileKey key, read Shop state, ref HttpContext ctx) {
    return Ok(TextAnswer { text = $"the file {key.path}".toString() })
}

// A page of links to the other endpoints, one on each line.
Result<TextAnswer, HttpError> index(NoArgs args, read Shop state, ref HttpContext ctx) {
    var order = ctx.links.path(getOrder, OrderKey { id = 7, tags = List<string> { "new", "a&b" } })
    var file = ctx.links.path(getFile, FileKey { path = "docs/read me.txt" })
    return Ok(TextAnswer { text = $"{order}\n{file}".toString() })
}

async Result<HttpApp<Shop>, AppError> start(ref AppHost host) {
    var shop = new shared Shop {}
    var app = HttpApp(host, share shop)
    app.server.stopOnSignals = false
    app.listenUnix("links.sock")
    app.routes.get("/", index)
    var orders = app.routes.group("/shop", share shop)
    orders.get("/orders/{id}", getOrder)
    app.routes.get("/files/{*path}", getFile)
    // The same links outside a request, for a work in the background.
    var links = app.routes.links()
    print(links.path(getOrder, OrderKey { id = 8, lines = true }))
    return Ok(app)
}

// The connection, once the server listens.
async Result<UnixStream, IoError> connect() {
    for _ in 0..500 {
        var tried = await UnixStream.connectAsync("links.sock")
        if tried is Ok(_) {
            return tried
        }
        await Task.delay(10)
    }
    return Error(IoError.ConnectionRefused)
}

// The body of the answer to `GET target`.
async Result<string, IoError> body(read string target) {
    var conn = try await connect()
    try await conn.writeBytesAsync($"GET {target} HTTP/1.1\r\nhost: here\r\nconnection: close\r\n\r\n".toString().asBytes())
    var got = List<byte>()
    var buffer = byte[4096](0)
    while true {
        var n = try await conn.readBytesAsync(ref buffer[..])
        if n == 0 {
            break
        }
        got.addAll(buffer[0..n])
    }
    var text = string.fromUtf8(got[..]) ?? ""
    return Ok((text.after("\r\n\r\n") ?? "").clone())
}

// A client in the same program, so that the example ends: the page of links, then each link.
async Result<void, IoError> ask(CancellationSource stop) {
    var page = try await body("/")
    for link in page.split("\n") {
        print($"{link}: {try await body(link)}".toString())
    }
    stop.cancel()
    return Ok()
}

async Result<void, AppError> main(List<string> args) {
    var stop = CancellationSource()
    var token = stop.token()
    var client = ask(stop)
    try await HttpApp.runAsync(start, "SHOP", args, token)
    _ = await client
    return Ok()
}
```

It prints, with the log's line on the standard error:

```text
/shop/orders/8?lines=true
/shop/orders/7?lines=false&tags=new&tags=a%26b: order 7, lines false, tags ["new", "a&b"]
/files/docs/read%20me.txt: the file docs/read me.txt
```

A link that no request would take to its route is a mistake of the program, a panic that names the function: a
function no route has, or one of several templates of which none or more than one are given no name, and a value
of a segment that holds nothing, is empty, or is `.` or `..`, which a request is answered 400 for.

```text
panic: the link to `getFile` has a segment `.` or `..` in `{*path}`, `a/../b`: a request with one is answered 400
```

## Versions of an API

A route serves versions of an API when `Route` names them, `Route { versions = List<string> { "1.0", "2.0" } }`:
given to a group, for each of its routes, and to a route for some of its group's, as `Asp.Versioning`'s
`HasApiVersion` and `MapToApiVersion`. A version is a major and a minor, `1.0`, or a major alone, `1`, which is
the same version; a date, `2026-12-16`, alone or before numbers, `2026-12-16.1.0`; and a status after them,
`1.0-beta`.

A request asks for a version in the segment `{version}` of the template, a `v` and the version
(`/api/v2/tenants`), or in the query, `/orders?api-version=2.0`. `app.routes.versioning`, an
[`ApiVersioning`](#apiversioning), names a header and a parameter of the media type to read as well, turns the
query off, adds readers of the program's own, and names the version a request of none is of. Routes of one
template and method that serve versions apart are two routes, and a request goes to the one of its version,
which `ctx.apiVersion` holds; a route of a word that does not serve it leaves the request to a route of a value
that does. A route of no versions takes a request whatever it asks for.

A route of the method of other versions answers the request 400 with a problem of RFC 9457, which says the
versions the path is served in: one asks for [no version](../problems/unspecified-api-version.md), for one that
[is not a version](../problems/invalid-api-version.md), for one [no route of the path
serves](../problems/unsupported-api-version.md), or for [two](../problems/ambiguous-api-version.md). A version no
route serves that only the path says, and one that is not a version when nothing but the path is read, are
answered as a path no route has, 404, as `Asp.Versioning` answers them; so is a segment `{version}` that is not a
`v` and more.

A link made in a request of a version is of that version: `{version}` is `v` and the version, unless the struct
of the link has a field `version`, which a link made outside a request needs.

```sg
struct Shop {}

struct TenantKey : IDecodable, IEncodable {
    string id
}

// The version of the request, or `none`.
string shown(read ApiVersion? version) {
    return version is not null ? $"{version}".toString() : "none"
}

Result<TextAnswer, HttpError> getTenantV1(TenantKey key, read Shop state, ref HttpContext ctx) {
    return Ok(TextAnswer { text = $"tenant {key.id}, as 1.0 has it".toString() })
}

Result<TextAnswer, HttpError> getTenant(TenantKey key, read Shop state, ref HttpContext ctx) {
    var link = ctx.links.path(getTenant, TenantKey { id = key.id.clone() })
    return Ok(TextAnswer { text = $"tenant {key.id} in {shown(ctx.apiVersion)}, at {link}".toString() })
}

Result<TextAnswer, HttpError> listOrders(NoArgs args, read Shop state, ref HttpContext ctx) {
    return Ok(TextAnswer { text = $"the orders in {shown(ctx.apiVersion)}".toString() })
}

Result<TextAnswer, HttpError> health(NoArgs args, read Shop state, ref HttpContext ctx) {
    return Ok(TextAnswer { text = $"well, in {shown(ctx.apiVersion)}".toString() })
}

async Result<HttpApp<Shop>, AppError> start(ref AppHost host) {
    var shop = new shared Shop {}
    var app = HttpApp(host, share shop)
    app.server.stopOnSignals = false
    app.listenUnix("versions.sock")
    // The version in the path: the group's routes serve 1.0 and 2.0, a route one of them.
    var tenants = app.routes.group("/api/{version}/tenants", share shop, Route { versions = List<string> { "1.0", "2.0" } })
    tenants.get("/{id}", getTenantV1, Route { versions = List<string> { "1.0" } })
    tenants.get("/{id}", getTenant, Route { versions = List<string> { "2.0" } })
    // The version in the query.
    app.routes.get("/orders", listOrders, Route { versions = List<string> { "1.0", "2.0" } })
    // No versions.
    app.routes.get("/health", health)
    return Ok(app)
}

// The connection, once the server listens.
async Result<UnixStream, IoError> connect() {
    for _ in 0..500 {
        var tried = await UnixStream.connectAsync("versions.sock")
        if tried is Ok(_) {
            return tried
        }
        await Task.delay(10)
    }
    return Error(IoError.ConnectionRefused)
}

// The status and the body of the answer to `GET target`, a problem as a line of text.
async Result<string, IoError> answer(read string target) {
    var conn = try await connect()
    try await conn.writeBytesAsync($"GET {target} HTTP/1.1\r\nhost: here\r\naccept: text/plain\r\nconnection: close\r\n\r\n".toString().asBytes())
    var got = List<byte>()
    var buffer = byte[4096](0)
    while true {
        var n = try await conn.readBytesAsync(ref buffer[..])
        if n == 0 {
            break
        }
        got.addAll(buffer[0..n])
    }
    var text = string.fromUtf8(got[..]) ?? ""
    return Ok($"{text[9..12]} {(text.after("\r\n\r\n") ?? "").trim()}".toString())
}

// A client in the same program, so that the example ends.
async Result<void, IoError> ask(CancellationSource stop) {
    for target in (List<string> { "/api/v1/tenants/7", "/api/v2/tenants/7", "/api/v3/tenants/7", "/orders?api-version=2", "/orders?api-version=3", "/orders", "/health?api-version=x" }) {
        print($"{target}: {try await answer(target)}".toString())
    }
    stop.cancel()
    return Ok()
}

async Result<void, AppError> main(List<string> args) {
    var stop = CancellationSource()
    var token = stop.token()
    var client = ask(stop)
    try await HttpApp.runAsync(start, "SHOP", args, token)
    _ = await client
    return Ok()
}
```

It prints, with the log's line on the standard error:

```text
/api/v1/tenants/7: 200 tenant 7, as 1.0 has it
/api/v2/tenants/7: 200 tenant 7 in 2, at /api/v2/tenants/7
/api/v3/tenants/7: 404 Not Found
/orders?api-version=2: 200 the orders in 2
/orders?api-version=3: 400 The path is not served in the version of the API the request asks for. The path is served in the versions 1.0 and 2.0.
/orders: 400 The request asks for no version of the API. The path is served in the versions 1.0 and 2.0: a request asks for one of them.
/health?api-version=x: 200 well, in none
```

What does not read is an error of the start, which `HttpApp.runAsync` gives back before it listens: a version
that is not one, none, or one given twice; a version of a route that its group does not serve; two routes of one
template and method that serve a version both; a route of versions beside one of none that takes the same
requests; `{*version}` in a route of versions; an `assumed` that is not a version; and a route of versions with no
`{version}` when nothing else is read and no version is assumed, which no request could ask one of.

### What an answer says of its versions

With `ApiVersioning { report = true }`, as `Asp.Versioning`'s `ReportApiVersions`, an answer of a route of versions
says the versions its path is served in: `api-supported-versions`, and `api-deprecated-versions` for those a policy
has deprecated by now, each version in one of the two. The answer of the endpoint says them, an error it gives back
too, and so does the 400 of a version the path is not served in; a link that answers before the endpoint does not,
nor does a 404. Of routes of one template found only for a host or a listener, an answer says the versions of those
its request sees. A header of them that the endpoint sets itself is its own.

`ApiVersioning.policies` says when versions are deprecated and when they go, an
[`ApiVersionPolicy`](#apiversionpolicy) for each version, for every route of it at once, as `Asp.Versioning`'s
`options.Policies`. An answer of a request of the version says `deprecation`, the moment as RFC 9745 writes it, `@`
and the seconds since 1970; `sunset`, as RFC 8594 writes it, a date of HTTP; and the `link` of each, with
`rel="deprecation"` and `rel="sunset"`; before their moment and after. A moment is a date, `2027-01-01`, at midnight
in UTC, or a moment of RFC 3339, `2027-01-01T09:00:00+03:00`, and the time is the application's clock, `app.clock`.
With `report` off, the default, an answer says nothing of the versions, nor of the policies.

```sg
struct Shop {}

Result<TextAnswer, HttpError> listOrders(NoArgs args, read Shop state, ref HttpContext ctx) {
    return Ok(TextAnswer { text = "the orders" })
}

async Result<HttpApp<Shop>, AppError> start(ref AppHost host) {
    var app = HttpApp(host, new shared Shop {})
    app.server.stopOnSignals = false
    app.listenUnix("report.sock")
    app.routes.versioning = ApiVersioning {
        report = true,
        policies = List<ApiVersionPolicy> {
            ApiVersionPolicy { version = "1.0", deprecated = "2026-01-01", sunset = "2027-07-01", link = "https://example.com/api/v1" }
        }
    }
    app.routes.get("/orders", listOrders, Route { versions = List<string> { "1.0", "2.0" } })
    return Ok(app)
}

// The connection, once the server listens.
async Result<UnixStream, IoError> connect() {
    for _ in 0..500 {
        var tried = await UnixStream.connectAsync("report.sock")
        if tried is Ok(_) {
            return tried
        }
        await Task.delay(10)
    }
    return Error(IoError.ConnectionRefused)
}

// The status of the answer to `GET target`, and the headers it says of the versions.
async Result<string, IoError> answer(read string target) {
    var conn = try await connect()
    try await conn.writeBytesAsync($"GET {target} HTTP/1.1\r\nhost: here\r\naccept: text/plain\r\nconnection: close\r\n\r\n".toString().asBytes())
    var got = List<byte>()
    var buffer = byte[4096](0)
    while true {
        var n = try await conn.readBytesAsync(ref buffer[..])
        if n == 0 {
            break
        }
        got.addAll(buffer[0..n])
    }
    var text = string.fromUtf8(got[..]) ?? ""
    var said = string.withCapacity(256)
    said.write(text[9..12])
    for line in (text.before("\r\n\r\n") ?? "").split("\r\n") {
        if line.startsWith("api-") || line.startsWith("deprecation") || line.startsWith("sunset") || line.startsWith("link") {
            said.write($"\n  {line}")
        }
    }
    return Ok(said)
}

// A client in the same program, so that the example ends.
async Result<void, IoError> ask(CancellationSource stop) {
    for target in (List<string> { "/orders?api-version=1", "/orders?api-version=2", "/orders?api-version=3" }) {
        print($"{target}: {try await answer(target)}".toString())
    }
    stop.cancel()
    return Ok()
}

async Result<void, AppError> main(List<string> args) {
    var stop = CancellationSource()
    var token = stop.token()
    var client = ask(stop)
    try await HttpApp.runAsync(start, "SHOP", args, token)
    _ = await client
    return Ok()
}
```

It prints, with the log's line on the standard error:

```text
/orders?api-version=1: 200
  api-supported-versions: 2.0
  api-deprecated-versions: 1.0
  sunset: Thu, 01 Jul 2027 00:00:00 GMT
  link: <https://example.com/api/v1>; rel="sunset"
  deprecation: @1767225600
  link: <https://example.com/api/v1>; rel="deprecation"
/orders?api-version=2: 200
  api-supported-versions: 2.0
  api-deprecated-versions: 1.0
/orders?api-version=3: 400
  api-supported-versions: 2.0
  api-deprecated-versions: 1.0
```

A policy that does not read is an error of the start: of a version that is not one, that no route serves, or that
has two policies; of neither moment; of a moment that does not read; of a deprecation after the sunset, since a
version is deprecated before it goes or as it goes; and of a link that is neither a path of the site, `/api/v1`, nor
an address of `http` or `https`, or that has a space, `<`, `>` or `"`.

## `RouteGroup`

A group of routes, `RouteGroup<S>`, of the state `S` its endpoints are given, lent from the routes it was made
from.

| Signature | What it does |
|---|---|
| `void use(ref this, IMiddleware* link)` | Adds a link that runs for the routes of the group alone, after the application's and before the filters, outside those given after it and those of a group inside this one |
| `void filter(ref this, IEndpointFilter* filter)` | Gives the endpoints of the group's routes a filter, inside those of every route and of the groups this one is in; the routes added before and after |
| `void add(ref this, read string method, read string template, IEndpoint* endpoint, read Route route = Route {})` | Adds a route as `app.routes.add` does, its template after the prefix |
| `void get<T, A>(ref this, read string template, Func<T, read S, ref HttpContext, async Result<A, HttpError>> endpoint, read Route route = Route {}) where T : IDecodable where A : IAnswer` | Adds a route of `GET` whose endpoint is a function given the state of the group; `delete` and `map` the same |
| `void post<T, B, A>(ref this, read string template, Func<T, B, read S, ref HttpContext, async Result<A, HttpError>> endpoint, read Route route = Route {}) where T : IDecodable where B : IDecodable, ISendable where A : IAnswer` | Adds a route of `POST` whose endpoint takes the body; `put` and `patch` the same |
| `RouteGroup<T> group<T>(ref this, read string prefix, shared T state, read Route route = Route {}) from this where T : ISendable` | A group inside this one, its prefix after this one's |
| `RouteGroup<T> host<T>(ref this, read string host, shared T state, read Route route = Route {}) from this where T : ISendable` | A group inside this one whose routes a request to `host` alone sees |
| `RouteGroup<T> listener<T>(ref this, read string name, shared T state, read Route route = Route {}) from this where T : ISendable` | A group inside this one whose routes a request through the listener `name` alone sees |
| `void health(ref this, read string prefix, Health? health = null, read Route route = Route {})` | Adds the [probes of health](#the-probes-of-health) under `prefix`, after the prefix of the group: on a group of a listener, for the platform alone |
| `void files(ref this, read string prefix, read string folder, read StaticFiles options = StaticFiles {}, read Route route = Route {})` | Adds the [files](#files) of `folder` under `prefix`, after the prefix of the group: behind the group's links, a folder only some may read |

## `Route`

What a route says of itself, given after its endpoint or a group's state; `Route {}` says nothing.

| Field | What it is |
|---|---|
| `string? name = null` | The name of the endpoint in place of the one it is given, `Endpoint.name`, in place of the method and the template: the routes of one name have one template, of any method; not empty, and not given to a group |
| `long? maxBodyBytes = null` | The most bytes of a request's body, in place of the server's `maxBodyBytes`; `null` for the server's. Set when the route is found; not negative |
| `List<string>? versions = null` | The [versions of the API](#versions-of-an-api) the route serves, `List<string> { "1.0", "2.0" }`, each as `ApiVersion.parse` reads it; `null` for a route of no versions. A route's are among its group's |
| `List<string>? allowNetworks = null` | The networks whose clients the route takes, in place of the server's, each as [`IpNetwork.parse`](./network.md#ipnetwork) reads it: a client of none of them is answered 403 by the [link of networks](#once-the-endpoint-is-found), which a route that names networks needs. `null` for its group's, or the server's; an empty list restricts nothing |
| `List<string>? denyNetworks = null` | The networks whose clients the route refuses, 403, as `allowNetworks`; a client of one of them is refused even when `allowNetworks` takes it |
| `string? cors = null` | The name of the route's [policy of CORS](#requests-from-other-origins), one of those `app.useCors(...)` is given; `null` for its group's, or the default policy. A name the link does not have, and any with no link, end the run before it serves |
| `bool? crossOriginProtection = null` | `false` for a route the [protection against requests from other sites](#requests-from-other-origins) lets through, one that takes forms from other sites; `null` for its group's, protected |
| `string? rateLimit = null` | The name of the route's [policy of limits on rate](#limits-on-rate), one of those `app.useRateLimiter(...)` is given, which counts its requests after the global one; `null` for its group's, or none. A name the link does not have, and any with no link, end the run before it serves |
| `bool? rateLimiting = null` | `false` for a route no [policy of limits on rate](#limits-on-rate) counts, the global one too, as ASP.NET Core's `DisableRateLimiting`; `null` for its group's, counted. A route that also names a policy ends the run before it serves |
| `Duration? timeout = null` | The [time of a request](#the-time-of-a-request) of the route, as ASP.NET Core's `WithRequestTimeout`, kept by `app.useRequestTimeouts(...)`, which a route that says one needs; `Duration.fromSeconds(0)` for none, over the default; `null` for its group's, or the default. A negative one ends the run before it serves |
| `bool? compressedBodies = null` | `true` for a route whose requests may send their [bodies compressed](#bodies-sent-compressed), in gzip or deflate, given opened by every read; `null` for its group's, as they came |
| `bool? compress = null` | `true` for a route whose answers are [compressed](#compression-of-answers) over HTTPS too, by `app.useResponseCompression()`, which a route that says either needs: one whose answers hold no secret beside text a client sent; `false` for one whose answers are never compressed; `null` for its group's, compressed over HTTP alone |
| `string? cache = null` | The name of the policy of the [cache of answers](#the-cache-of-answers) of the route, one of those `app.useOutputCache(...)` is given, as ASP.NET Core's `CacheOutput("name")`; `null` for its group's, or none. An empty one, one with no link, and one the link is not given end the run before it serves |

## `Endpoint`

The endpoint the routes found for a request, in `ctx.endpoint`.

| Field | What it is |
|---|---|
| `string name` | The name of the endpoint, for the log of requests and the links that read `ctx.endpoint`: the one `Route` gives, else the method and the template, `GET /orders/{id}` |
| `string method` | The method of the route, in capitals: that of `GET` for a request of `HEAD` |
| `string template` | The template of the route, the prefixes of its groups before its own: `/api/tenants/{id}` |
| `Route route` | What the route says of itself, its groups' under its own |

## `Links`

The [links](#links-made-from-a-route) to the routes of an application: `ctx.links` in a request, and
`app.routes.links()` outside one.

| Signature | What it does |
|---|---|
| `string path<T, S, A>(read this, Func<T, read S, ref HttpContext, async Result<A, HttpError>> endpoint, read T values) where T : IEncodable` | The path of the route of `endpoint`, a function given to `get`, `delete` or `map`, with `values`: the fields its template names in their segments, the others in the query. A panic for a function no route has, for one of several templates that has not one given no name, for a value of a segment that is `null`, empty, `.` or `..`, for a route of versions whose `{version}` has no value, outside a request of a version and with no field `version`, and for a context of a server not run by `HttpApp.runAsync` |

## `ApiVersioning`

How the [versions of the API](#versions-of-an-api) a request asks for are read, `app.routes.versioning`, as
`Asp.Versioning`'s `ApiVersioningOptions`; read when `HttpApp.runAsync` starts. The segment `{version}` of a route
of versions is read whatever it says. A request in which two places say versions that are not the same is answered
400.

| Field | What it is |
|---|---|
| `string? query = "api-version"` | The name of the version in the query, each time it is there; `null` for none |
| `string? header = null` | The header of the version, each line of it: `"x-api-version"`; `null` for none |
| `string? mediaType = null` | The parameter of the version in the media type of `content-type` and of each type of `accept`, `application/json; v=2.0`: `"v"`; `null` for none |
| `List<IApiVersionReader*> readers` | The program's own readers, after these; none by default |
| `string? assumed = null` | The version a request of none is of, `"1.0"`; `null` answers such a request 400. One that is not a version is an error of the start |
| `bool report = false` | Whether an answer of a route of versions [says them](#what-an-answer-says-of-its-versions), `api-supported-versions` and `api-deprecated-versions`, and what the policy of its version says |
| `List<ApiVersionPolicy> policies` | When versions are deprecated and when they go, an [`ApiVersionPolicy`](#apiversionpolicy) for each version; none by default |

## `ApiVersionPolicy`

When a version of the API is deprecated and when it goes, for every route of it, as `Asp.Versioning`'s policies of
deprecation and of sunset; read when `HttpApp.runAsync` starts, and written in an answer when `ApiVersioning.report`
is on. A moment is a date, `2027-01-01`, at midnight in UTC, or a moment of RFC 3339, `2027-01-01T09:00:00+03:00`,
of the years 1677 to 2262; a policy says one of the two moments at least.

| Field | What it is |
|---|---|
| `string version` | The version, as `ApiVersion.parse` reads it, which a route serves |
| `string? deprecated = null` | The moment the version is deprecated: from it on, it is in `api-deprecated-versions` and no longer in `api-supported-versions`; `deprecation` says it before and after. Not after `sunset` |
| `string? sunset = null` | The moment the version goes, which `sunset` says; the routes still serve it after, until the program no longer gives them the version |
| `string? link = null` | The page that says why and what comes in its place, a path of the site, `/docs/v1`, or an address of `http` or `https`: a `link` for each of the two moments the policy has |

## `ApiVersion`

A version of an API: a major and a minor, `1.0`, or a major alone, `1`, the same version; a date, `2026-12-16`,
alone or before numbers, `2026-12-16.1.0`; and a status after them, `1.0-beta`, of letters and digits, two
statuses the same whatever the case of their letters. In order by the date, none first, then the numbers, and a
version with a status before the same without one. It is equal, compared and written as text.

| Field | What it is |
|---|---|
| `DateTime? date = null` | The date, at midnight in UTC; `null` for a version of numbers alone |
| `int? major = null` | The major |
| `int? minor = null` | The minor; `null` when it is not written, which is `0` |
| `string? status = null` | What comes after `-`; `null` for none |

| Signature | What it does |
|---|---|
| `ApiVersion? parse(read string text)` | The version `text` writes, or `null` when it is not one: `v2` is not, the `v` of a segment `{version}` being the route's |
| `int compare(read this, read ApiVersion other)` | The order of the two versions |
| `ApiVersion clone(read this)` | A copy |

## `IApiVersionReader`

What reads the versions a request asks for from a place `ApiVersioning` does not name, a reader of the program's
own: it adds each text it finds, as the request wrote it, and nothing when the request says none.

| Signature | What it does |
|---|---|
| `void versionsOf(read this, read HttpServerRequest request, ref List<string> found)` | Adds the versions the request asks for to `found` |

## `IEndpointFilter`

`public interface IEndpointFilter : ISendable { async Result<void, HttpError> invokeAsync(read this, ref
HttpContext ctx, ref EndpointCall call) }`: a filter of the endpoints, given with `app.routes.filter` or a
group's `filter`. One value for
every request, lent `read`, as a link of the pipeline is.

## `EndpointCall`

The call of the endpoint of a route, lent to a filter for the time of its call.

| Signature | What it does |
|---|---|
| `async Result<void, HttpError> nextAsync(ref this, ref HttpContext ctx)` | Runs the next filter, or the endpoint after the last. A panic when the endpoint has been called |
| `read T? args<T>(read this)` | The struct the endpoint asks for of the route and the query, lent; `null` when it asks for another type, for an endpoint `add` was given, and once it has been called |
| `read B? body<B>(read this)` | The body the endpoint of `post`, `put` or `patch` asks for, lent as `args` is; `null` for an endpoint of no body |
| `read Endpoint endpoint(read this) from this` | The [endpoint](#endpoint) the filter is called for, as `ctx.endpoint` holds it once the route is found, here never `null` |
| `int status(read this)` | Once `nextAsync` has returned: the status the answer began with, as the [filters of the answer](#ianswerfilter) left it, or that of the redirect asked for; 0 when none was written, as when the endpoint gave back an error |

## `NoArgs`

`public struct NoArgs : IDecodable {}`: what an endpoint of a function takes when it asks for nothing of the route
and the query.

## `IAnswer`

`public interface IAnswer { async Result<void, HttpError> writeAsync(ref this, ref HttpContext ctx) }`: what an
endpoint of a function gives, written into the context once the function has returned. A type of the program
that names it writes itself, a union of two kinds of success among them. `std` has the answers a program gives
most, below.

An error is not an answer: it is the `HttpError` of the `Result`, answered as a [problem](#httperror). A plain
`T` is not written by itself: `JsonAnswer { value = order }` says the format.

## `JsonAnswer`, `Created` and `Accepted`

| Answer | What is sent |
|---|---|
| `JsonAnswer<T> { T value }` | 200 and `value` as JSON, `application/json; charset=utf-8` |
| `Created<T> { string location, T value }` | 201, `location`, a path of the site or an address, and `value` as JSON |
| `Accepted<T> { string location = "", T value }` | 202, `location` when it is not empty, and `value` as JSON |

## `TextAnswer` and `BytesAnswer`

| Answer | What is sent |
|---|---|
| `TextAnswer { string text }` | 200 and `text`, `text/plain; charset=utf-8` |
| `BytesAnswer { string type = "application/octet-stream", List<byte> bytes }` | 200 and `bytes` of `type` |

## `Redirect`

`Redirect { string to, int status = 302, bool away = false }`: a [redirect](#redirects), 301, 302, 303, 307 or 308,
with no body. To a path of the site, `Redirect { to = "/orders/7" }`, and a path that would leave it, `//host`, is
answered 400; with `away`, to an address of `http` or `https` of another site, `Redirect { to = url, away = true }`.

## `NoContent`, `Status` and `Written`

| Answer | What is sent |
|---|---|
| `NoContent {}` | 204 |
| `Status { int code }` | `code`, from 200 to 399, and no body; another is a panic: an error is an `HttpError` |
| `Written {}` | Nothing more: the endpoint wrote its answer itself through `ctx.response`, a [stream of events](#a-stream-of-events) among them |

## `FileAnswer`

`FileAnswer { string path, string type = "application/octet-stream", string name = "" }`: a file, or a range of it,
sent as a server of files sends one, ASP.NET Core's `PhysicalFile` with the rules of its static files.

```sg nocheck
async Result<FileAnswer, HttpError> report(ReportKey key, read Shop shop, ref HttpContext ctx) {
    return Ok(FileAnswer { path = shop.reportPath(key.year), type = "application/pdf", name = $"report-{key.year}.pdf".toString() })
}
```

- `path` starts at the root of the system, `/srv/reports/2026.pdf` (`C:\reports\2026.pdf` on Windows); any other
  path is a panic. A file that cannot be opened is the error of its opening, answered 500.
- The answer has `last-modified` (the time of the file, to the second), `etag` (made from that time and the
  length), `accept-ranges: bytes` and `x-content-type-options: nosniff`. `name`, when it is not empty, sends
  `content-disposition: attachment` with `filename` in ASCII, each other character a `_`, and `filename*` in UTF-8.
- The conditions of a request are answered in the order of RFC 9110: 412 when `if-match` holds none of the tags of
  the file (compared strongly: a weak tag never passes), or, without `if-match`, when `if-unmodified-since` is
  before the file; then 304 to a `GET` or a `HEAD` whose `if-none-match` holds its tag (compared weakly) or `*`,
  or, without `if-none-match`, whose `if-modified-since` is not before the file. Another method whose
  `if-none-match` holds the tag is answered 412. A date that does not read is passed over.
- A `GET` with `range: bytes=...` gets one range, 206 with `content-range`: `bytes=0-99`, `bytes=100-` to the end,
  `bytes=-500` the last 500, the end cut to the length. A range that starts past the end, or a last part of 0
  bytes, is 416 with `content-range: bytes */length`. Several ranges, another unit, a range that does not read, an
  empty file, and an `if-range` that no longer names the file (its tag, compared strongly, or its time) get the
  whole file.
- A `HEAD` reads none of the file. The bytes are copied in pieces of 64 KB.

## Files

`app.routes.files(prefix, folder)` serves the files of a folder as a route, as ASP.NET Core's `MapStaticAssets`
does: `GET` and `HEAD` of `{prefix}/{*path}`, from the folder `Directory.openRoot` opens as the run starts, so that
no path leads out of it, `..`, a link or a name of the system. A path not whole is from the folder the program runs
in; a folder that does not open ends the run before it listens.

```sg nocheck
async Result<HttpApp<Shop>, AppError> start(ref AppHost host) {
    var app = HttpApp(host, new shared Shop {})
    app.routes.get("/api/orders/{id}", order)
    // A build of Vite: the page, and the scripts whose names hold a hash of what they hold.
    app.routes.files("/", "dist", StaticFiles { fallback = "index.html" })
    app.routes.files("/assets", "dist/assets", StaticFiles { cacheControl = "public, max-age=31536000, immutable" })
    return Ok(app)
}
```

- The route takes a path only when the folder has a file there: a request for one it does not have goes on as if
  the route were not there, to another route, 405, 308, the fallback of the application or 404. A `POST` of a
  path with no file is 404, and of a file there is 405. Being a route, it passes every link, and an endpoint of the
  program wins over it by the rule of the most specific: `/api/orders/7` above goes to `order`.
- A folder is its `index.html`; a path to it without the slash at its end is sent there with 308, its query kept.
  No list of a folder is given. A name that starts with `.`, of a file or of a folder on the way (`.env`,
  `.git/config`), is not there.
- A file is sent as [`FileAnswer`](#fileanswer) sends one: `etag`, `last-modified`, 304, 412, one range,
  `x-content-type-options: nosniff`. Its type is told by its extension, whatever its case: `text/html`, `text/css`,
  `text/javascript`, `application/json`, `image/svg+xml`, `font/woff2`, `application/wasm` and the other common
  types of the web, without a charset; `application/octet-stream` for an extension the table does not have, never
  guessed from the bytes.
- A file compressed beforehand beside it, `app.js.br` or `app.js.gz`, is sent in its place to a client whose
  `accept-encoding` takes it, the greater weight first and brotli on a tie, with `content-encoding`, a tag of its
  own, and `vary: accept-encoding` with every answer of the file. One written before the file it was made from is
  not sent.
- The files of a group pass its links, `app.routes.group("/reports", share shop, Route {...}).files("", "reports")`.

## `StaticFiles`

How a [route of files](#files) answers.

| Field | Default | What it is |
|---|---|---|
| `string cacheControl` | `"no-cache"` | The `cache-control` of each file and of its 304; none when empty. `no-cache` has the client ask each time, which `etag` answers with 304; a folder whose names hold a hash of what they hold is given `public, max-age=31536000, immutable`. No name is guessed from. A value with a line break or another byte of control ends the run before it serves |
| `string fallback` | `""` | A file of the folder sent, with `cache-control: no-cache`, to a `GET` or a `HEAD` of a path of the route that has no file and whose last segment has no `.`, as ASP.NET Core's `MapFallbackToFile`: `index.html`, for an application of one page that reads its paths itself. A missing `app.js` is still 404. One that is not a file of the folder ends the run before it serves |

## `StreamAnswer`

`StreamAnswer<R> { string type = "application/octet-stream", long? length = null, R reader } where R : IAsyncReader,
ISendable`: 200 and what `reader` gives, copied out as it is read, with `content-length` when `length` is known and
in chunks when it is not, as ASP.NET Core's `Results.Stream`. The client going ends the reading; a stream that ends
before `length` cuts the answer. The reader comes back from the endpoint's task, so it is one that may go to
another task: a file's `StreamReader`, a `MemoryReader`, a type of the program.

```sg nocheck
async Result<StreamAnswer<MemoryReader>, HttpError> orders(NoArgs args, read Shop shop, ref HttpContext ctx) {
    return Ok(StreamAnswer { type = "text/csv", reader = MemoryReader(shop.ordersCsv()) })
}
```

## A stream of events

`ctx.response.events()` lends the writer of a stream of events (`text/event-stream`), as .NET 10's
`TypedResults.ServerSentEvents` writes one. The answer begins with the first event: 200,
`cache-control: no-cache,no-store`, never compressed, and each event is sent as it is written. The endpoint goes
on while its client stays and the server runs, and gives back `Written`; this one sends the price every second:

```sg nocheck
async Result<Written, HttpError> prices(NoArgs args, read Shop shop, ref HttpContext ctx) {
    var events = ctx.response.events()
    while !ctx.stopping.isCancelled() {
        try await events.sendJsonAsync("price", shop.price())
        _ = await Task.delay(1000, ctx.stopping)
    }
    return Ok(Written {})
}
```

Nothing is sent while there is no event, as in .NET: a client that a proxy cut off for being quiet connects again,
as a browser's `EventSource` does by itself. A client that has gone makes the next event an error of the
connection, and the stream ends there; an endpoint that waits on `ctx.stopping` ends as the server stops, its
last chunk sent. A stream of events lets go of the [time of its request](#the-time-of-a-request) as it begins.
`events()` once the answer has begun is a panic.

## `HttpEvents`

| Signature | What it does |
|---|---|
| `async Result<void, JsonError> sendJsonAsync<T>(ref this, read string type, read T value, read string id = "") where T : IEncodable` | One event of `value` as JSON: `event: price` unless `type` is empty, `data: {"amount":12}`, and `id: 7` when `id` is not empty. An error of the connection is `JsonErrorKind.Write` |
| `async Result<void, IoError> sendTextAsync(ref this, read string type, read string text, read string id = "")` | One event of `text`, a `data:` line for each of its lines, ended by `\n`, `\r` or `\r\n` |

A `type` or an `id` that holds the end of a line or a zero byte is a panic: it would start another field.

## `HttpValueError`

`public struct HttpValueError : IEquatable, IFormattable`: a value of the route or the query that the struct of an
endpoint does not take, in an [`HttpError`](#httperror) of the variant `Values`, or one of a form that its body
does not take, of the variant `Form`. No value of the request is in it.

| Member | What it is |
|---|---|
| `DecodeError code` | What is wrong: `WrongKind`, `OutOfRange`, `Missing`, `Twice`, `Failed` for a check |
| `string parameter` | The name of the field, as the struct writes it: `id` |
| `string check` | Of `Failed`, the code the check gave, `range`; empty otherwise |
| `string message(read this)` | What is wrong, in English, without the place: `must be a whole number`, or the message of a check |

It is written `` `id`: must be a whole number ``.

## The pipeline

Before its endpoint, a request goes through the links of the application, in the order `start` added them. A link
is an [`IMiddleware`](#imiddleware): it is given the context and the rest of the pipeline, a
[`Next`](#next), and awaits the rest when it wants to. One that answers the request itself, or gives back an
error, returns without awaiting it, and the links after it and the endpoint never see the request. What it writes
after the rest returns runs once the answer is written. A link is one value for every request, lent `read`: what
it keeps between requests is `atomic` or `locked`, and what it keeps for one request is a variable of its call.

A link that changes the answer the rest writes gives the rest a filter, an [`IAnswerFilter`](#ianswerfilter),
with `next.runWithAsync`: the filter sees the head of the answer as it begins and each part of its body as it is
written, and writes what it makes of them to the filters outside it and then to the connection. Of filters given
inside each other, the inner one sees the answer first. An answer the rest began and did not end is ended through
the filter when the rest returns; an answer that never began, such as the one to an error given back, goes without
it. An error of a filter cuts the answer, so that the client never takes a body cut short for a whole one. A
request with no filter pays one test of a length as its answer begins.

```sg
struct Shop {
    atomic long served
}

// A link before routing: it counts every request, answered or refused.
struct Count : IMiddleware {
    shared Shop shop

    public async Result<void, HttpError> invokeAsync(read this, ref HttpContext ctx, read Next next) {
        _ = this.shop.served.fetchAdd(1)
        return await next.runAsync(ref ctx)
    }
}

// A link that refuses a request without its key.
struct RequireKey : IMiddleware {
    public async Result<void, HttpError> invokeAsync(read this, ref HttpContext ctx, read Next next) {
        if ctx.request.header("x-key") is null {
            return Error(HttpError.status(401))
        }
        return await next.runAsync(ref ctx)
    }
}

// A link that gives the rest a filter, which signs the answer under its body.
struct Sign : IMiddleware {
    public async Result<void, HttpError> invokeAsync(read this, ref HttpContext ctx, read Next next) {
        return await next.runWithAsync(ref ctx, new Signed {})
    }
}

struct Signed : IAnswerFilter {
    public void starting(ref this, ref AnswerHead head) {
        _ = head.headers.add("x-signed", "yes")
        var length = head.length
        if length is not null {
            head.length = length + "-- the shop\n".length()
        }
    }

    public async Result<void, IoError> writeAsync(ref this, read byte[] part, ref IAnswerSink to) {
        return await to.writeAsync(part)
    }

    public async Result<void, IoError> flushAsync(ref this, ref IAnswerSink to) {
        return Ok()
    }

    public async Result<void, IoError> endAsync(ref this, ref IAnswerSink to) {
        return await to.writeAsync("-- the shop\n".asBytes())
    }
}

struct Hello : IEndpoint {
    shared Shop shop

    public async Result<void, HttpError> handleAsync(read this, ref HttpContext ctx) {
        try await ctx.response.respondAsync(200, "text/plain", $"hello, request {this.shop.served.load()}\n".toString().asBytes())
        return Ok()
    }
}

async Result<HttpApp<Shop>, AppError> start(ref AppHost host) {
    var shop = new shared Shop { served = atomic 0 }
    var app = HttpApp(host, share shop)
    app.server.stopOnSignals = false
    app.listenUnix("links.sock")
    app.useBeforeRouting(new Count { shop = share shop })
    app.use(new RequireKey {})
    app.use(new Sign {})
    app.fallback(new Hello { shop = share shop })
    return Ok(app)
}

// The connection, once the server listens.
async Result<UnixStream, IoError> connect() {
    for _ in 0..500 {
        var tried = await UnixStream.connectAsync("links.sock")
        if tried is Ok(_) {
            return tried
        }
        await Task.delay(10)
    }
    return Error(IoError.ConnectionRefused)
}

// A client in the same program, so that the example ends: it asks without the key and with it.
async Result<void, IoError> ask(CancellationSource stop) {
    for key in (List<string> { "", "x-key: 1\r\n" }) {
        var conn = try await connect()
        try await conn.writeBytesAsync($"GET / HTTP/1.1\r\nhost: here\r\naccept: text/plain\r\n{key}connection: close\r\n\r\n".toString().asBytes())
        var got = List<byte>()
        var buffer = byte[4096](0)
        while true {
            var n = try await conn.readBytesAsync(ref buffer[..])
            if n == 0 {
                break
            }
            got.addAll(buffer[0..n])
        }
        var text = string.fromUtf8(got[..]) ?? ""
        print($"{text.before("\r\n") ?? ""}: {(text.after("\r\n\r\n") ?? "").trim().replaceAll("\n", " / ")}".toString())
    }
    stop.cancel()
    return Ok()
}

async Result<void, AppError> main(List<string> args) {
    var stop = CancellationSource()
    var token = stop.token()
    var client = ask(stop)
    try await HttpApp.runAsync(start, "SHOP", args, token)
    _ = await client
    return Ok()
}
```

It prints, with the log's line on the standard error:

```text
HTTP/1.1 401 Unauthorized: Unauthorized
HTTP/1.1 200 OK: hello, request 2 / -- the shop
```

### The order of the links

The links run in the order `start` adds them. Those of `useBeforeRouting` run first, before the endpoint is found,
for what changes the request it is found by: a rewrite, the scheme and the host a proxy forwarded, the path taken
off in front. A link of `useBeforeRouting` added after one of `use` ends the run before it serves, with the order
written in the error. Each link of `std` is added by a method of its own, `app.useForwardedHeaders()`, which puts
it in its place, or by [`app.useDefaults()`](#the-defaults): one added after a link of `std` whose place is after its own, one added twice, and one of
those before routing added after a link of `use` end the run before it serves, the error naming the two links
and writing their order, so that a program never runs in an order it does not say. A link of the program's own
runs where `start` adds it, and one that does one of these things takes its place:

| | Links | ASP.NET Core |
|---|---|---|
| 1 | `useHttpLogging`, around the rest and the answers of errors | `UseHttpLogging`, early |
| 2 | The answers of errors | `UseExceptionHandler`, first |
| 3 | `useForwardedHeaders`, `useHostFiltering`, `usePathBase`, in that order, and the links of `useBeforeRouting` | `UseForwardedHeaders`, `UseHostFiltering`, `UsePathBase` |
| | *The endpoint is found* | `UseRouting` |
| 4 | `useHsts`, `useHttpsRedirection`, `useSecurityHeaders`, `useNetworkFiltering`, in that order | `UseHsts`, `UseHttpsRedirection` |
| 5 | `useCors` | `UseCors` |
| 6 | `useAuthentication` | `UseAuthentication` |
| 7 | `useCrossOriginProtection` | `UseAntiforgery` |
| 8 | Authorization | `UseAuthorization` |
| 9 | Sessions | `UseSession` |
| 10 | `useRateLimiter` | `UseRateLimiter` |
| 11 | `useRequestTimeouts` | `UseRequestTimeouts` |
| 12 | `useResponseCompression` | `UseResponseCompression` |
| 13 | `useOutputCache` | `UseOutputCache` |
| 14 | The program's own links | Anywhere |
| | *The links of the route's [groups](#groups-of-routes), the outer group's first* | |
| | *The endpoint, inside its [filters](#filters-of-an-endpoint)* | Endpoint filters |

A link that answers the request itself goes after those that must see every request (the log, the answers of
errors) and before what it saves the rest from. A link only for development is added under an `if` in `start`:
the pipeline is made as the program starts.

### The links in front

The links of `std` that run before the endpoint is found:

- **Forwarded headers** (`useForwardedHeaders`), from the proxies the program names alone: for a request that
  comes from one, `ctx.connection.remote()` is the client of `X-Forwarded-For`, `ctx.connection.proxy()` the
  proxy, and `ctx.request.scheme()` the scheme of `X-Forwarded-Proto`. A proxy writes over the headers it sets and
  passes on the others as the client sent them, so the host (`X-Forwarded-Host`) and the prefix of the path
  (`X-Forwarded-Prefix`) are taken only when [`ForwardedHeaders`](#forwardedheaders) says the proxy sets them, and
  RFC 7239's `Forwarded` only in place of the others. The proxies are named in `ForwardedHeaders` or in the
  settings' [`server.proxies`](#the-settings-of-the-server), and a link that names none ends the run before it
  serves when the program listens for TCP: even a proxy on `localhost` is named. The peer of a unix socket is a
  proxy without being named, as ASP.NET Core takes a connection with no address: who may reach the socket the
  rights of its file say. One proxy is taken by default, the last; with `limit`, as many as
  pass, each named. A set of values a proxy wrote that does not read ends the taking, and what came before it is
  kept. The host and the scheme it sets are those the routes find a request by, and a scheme of `https` keeps
  the answer from being compressed until the application allows it, as over TLS.
- **The hosts** (`useHostFiltering`): a request for a host [`HostFiltering`](#hostfiltering) or the settings'
  `server.hosts` does not name is answered 400, so that a name someone else points at the server (DNS rebinding)
  reaches nothing; a host is found whatever its port and the case of its letters, `*.shop.example` takes every
  name under `shop.example`, and `*` every host. A request for the address the client reached the server at is
  taken too, as a platform's probe asks for the pod's address (`Host: 10.1.2.3:8080`): a link made from it leads
  to the server itself; any other address is refused. With none named, every host is taken, and in production the
  log says so at the start.
- **The path base** (`usePathBase("/shop")`): a request whose path starts with `/shop`, whatever the case of its
  letters and however they are escaped, has it taken off in front, so that the program's routes are those it has
  at `/`; `ctx.request.pathBase()` is `/shop`, after a prefix a proxy forwarded, and every
  [link](#links-made-from-a-route) and the redirect of a slash start with it. A request whose path does not start
  with it, `/shopping`, is passed on as it came.

```sg nocheck
struct Shop {}

struct Who : IDecodable, IEncodable {
    int page = 1
}

async Result<TextAnswer, HttpError> who(Who key, read Shop shop, ref HttpContext ctx) {
    var proxy = ctx.connection.proxy()
    var by = proxy is not null ? proxy.host() : "none"
    var client = ctx.connection.remote()
    var from = proxy is not null && client is not null ? client.host() : "the socket"
    var link = ctx.links.path(who, key)
    return Ok(TextAnswer { text = $"{from} by {by}, {ctx.request.scheme()}://{ctx.request.host()}, base {ctx.request.pathBase()}, {ctx.request.path()}, {link}\n".toString() })
}

async Result<HttpApp<Shop>, AppError> start(ref AppHost host) {
    var app = HttpApp(host, new shared Shop {})
    app.server.stopOnSignals = false
    app.useForwardedHeaders(ForwardedHeaders { proxies = List<string> { "127.0.0.1" } })
    app.useHostFiltering(HostFiltering { hosts = List<string> { "shop.example", "*.shop.example" } })
    app.usePathBase("/shop")
    app.routes.get("/who", who)
    app.listen("127.0.0.1:8080")
    return Ok(app)
}
```

A proxy at `127.0.0.1` that sends `GET /shop/who` for `shop.example` with `x-forwarded-for: 203.0.113.7` and
`x-forwarded-proto: https` is answered `203.0.113.7 by 127.0.0.1, https://shop.example, base /shop, /who,
/shop/who?page=1`; the same request without the headers, `the socket by none, http://shop.example, base /shop,
/who, /shop/who?page=1`; one for `evil.example`, 400.

A link of `std` given what is wrong ends the run before it serves, every mistake told at once:

```text
`app.useHostFiltering()`: the host `shop.example:80` has a port: a host is taken at every port
`app.useForwardedHeaders()` was called after `app.useHostFiltering()`, whose link runs after its own: `start` adds the links of `std` in the order they run, `useHttpLogging` around the rest; `useForwardedHeaders`, `useHostFiltering` and `usePathBase`, in that order, before the endpoint is found; then `useHsts`, `useHttpsRedirection`, `useSecurityHeaders`, `useNetworkFiltering`, `useCors`, `useAuthentication`, `useCrossOriginProtection` and `useRateLimiter`, in that order; the program's own links run where `start` adds them
`app.useForwardedHeaders()`: the proxy `10.0.0.1/8` is not an address or a network, `10.0.0.5` or `10.0.0.0/8`
`app.usePathBase()` was called twice: each link of `std` runs once
```

### Once the endpoint is found

The links of `std` that run once the endpoint is found, before the program's links that come after them:

- **HSTS** (`useHsts`): an answer over HTTPS, the connection's or a proxy's through the forwarded headers, says
  `strict-transport-security: max-age=31536000`, a year, so that the browser comes back over HTTPS alone; never
  for `localhost`, `127.0.0.1` and `[::1]`, so that a developer's browser is not bound to HTTPS for every program
  it reaches there. `includeSubDomains` and `preload` are said when [`Hsts`](#hsts) asks, since they bind names
  other than the program's.
- **HTTPS** (`useHttpsRedirection`): a request over HTTP is sent to the same host over HTTPS with 308, so that
  its method and body are kept, its path base, path and query as the client wrote them; one with no host, as
  HTTP/1.0 may send, is answered 400. The port is [`HttpsRedirection`](#httpsredirection)'s `httpsPort`, else the
  settings' `server.httpsPort`, else that of the one listener of HTTPS; with none of them the run ends before it
  serves, as ASP.NET Core would redirect nothing and serve every client over HTTP. Behind a proxy of HTTPS, the
  port is the proxy's, 443, and the scheme the proxy's through the forwarded headers.
- **The headers of security** (`useSecurityHeaders`): every answer that goes past the link says
  `x-content-type-options: nosniff`, `x-frame-options: DENY`, `referrer-policy: strict-origin-when-cross-origin`,
  `cross-origin-opener-policy: same-origin` and `content-security-policy: frame-ancestors 'none'`, each set
  otherwise or left out in [`SecurityHeaders`](#securityheaders). They are set before the rest runs, as helmet
  sets them for Node, so an answer that sets one itself writes over it: a page with a whole
  `content-security-policy` of its own has it alone. ASP.NET Core sets none of them.
- **The networks** (`useNetworkFiltering`): a client in a network refused, or in none of those taken when some
  are named, is answered 403. A route or a [group](#groups-of-routes) names its own in
  [`Route`](#route)`.allowNetworks` and `Route.denyNetworks`, each in place of the server's, so that a group for
  administration is reached from an office alone; the server's are
  [`NetworkFiltering`](#networkfiltering)'s, else the settings' `server.allowNetworks` and `server.denyNetworks`,
  and a request no route takes is looked at by them. The client is the one the forwarded headers left; one with
  no address, of a unix socket no proxy named one for, is in no network. A route that names networks with no
  link of them ends the run before it serves.

```sg nocheck
struct Shop {}

async Result<TextAnswer, HttpError> home(NoArgs none, read Shop shop, ref HttpContext ctx) {
    return Ok(TextAnswer { text = "home\n" })
}

async Result<HttpApp<Shop>, AppError> start(ref AppHost host) {
    var app = HttpApp(host, new shared Shop {})
    app.useForwardedHeaders(ForwardedHeaders { proxies = List<string> { "127.0.0.1" } })
    app.useHsts()
    app.useHttpsRedirection(HttpsRedirection { httpsPort = 443 })
    app.useSecurityHeaders()
    app.useNetworkFiltering()
    app.routes.get("/", home)
    var admin = app.routes.group("/admin", new shared Shop {}, Route { allowNetworks = List<string> { "10.0.0.0/8" } })
    admin.get("/", home)
    app.listen("127.0.0.1:8080")
    return Ok(app)
}
```

`GET /` for `shop.example` from the proxy without `x-forwarded-proto` is answered `308` to
`https://shop.example/`; with `x-forwarded-proto: https`, `200` with `strict-transport-security` and the headers
of security; `GET /admin/` from a client the proxy names `203.0.113.7`, `403`, and from `10.1.2.3`, `200`.

### Requests from other origins

A page of one origin (a scheme, a host and a port) may send a request to another, and the browser keeps the
answer from the page unless the server says the page may read it: that is CORS. `app.useCors(...)` says it by
policies, as ASP.NET Core's `UseCors`, each named by the routes it is for in [`Route`](#route)`.cors`, a
[group's](#groups-of-routes) for its routes, a route's own over it; a route that names none takes the default
policy, and so does a request no route takes.

- A request whose `Origin` the policy takes is answered with `access-control-allow-origin` (its origin, or `*` for
  a policy of any origin without credentials), `access-control-allow-credentials: true` when the policy says
  `credentials`, and the headers the page may read in `access-control-expose-headers`. They are set before the
  rest runs, so the answer of an error has them too. A request of another origin is answered as if the link were
  not there, and the browser keeps the answer from the page; CORS lets pages read, it refuses nothing.
- An origin is taken by its scheme, its host and its port, whatever the case of their letters:
  `https://app.shop.example`, `http://localhost:5173`; `https://*.shop.example` for every name under
  `shop.example`, not the name itself; `null`, which a browser sends from a frame in a sandbox or a file, only
  when the policy names it; any origin for `*`, which `credentials` does not go with, since every site could then
  read the answers to the user's cookies.
- A preflight, `OPTIONS` with `access-control-request-method`, which a browser sends before a request a form could
  not send (JSON, a `PUT`, a header of its own), is answered 204 by the policy of the route a request of that
  method would reach, whose endpoint does not run: with `access-control-allow-methods`, `-headers` and
  `-max-age` when the policy takes its origin, its method and every header it asks for, without them when not.
  With no policy, the routes answer it as any `OPTIONS`.
- Every answer of a policy that does not take any origin says `vary: origin`, with an `Origin` or without one, so
  that a cache in front does not give a page the answer it kept for another.

A form, unlike JSON, is sent to another site with no preflight, with the user's cookies, and changes something
before CORS has a word to say. `app.useCrossOriginProtection()` refuses it, as Go's `CrossOriginProtection`, with
no token hidden in the form: a request of any method but `GET`, `HEAD` and `OPTIONS` is answered 403 when the
browser marks it as from another origin (`sec-fetch-site` neither `same-origin` nor `none`; `same-site` too, since
a name under the program's own may be another's), or, from a browser too old to say it, when its `Origin` names
another host than the request's. A request with neither header comes from no browser, and passes. It is taken
when its origin is one of [`CrossOriginProtection`](#crossoriginprotection)'s `trustedOrigins`, or one the policy
of CORS of its route takes; a route or a group that takes forms from other sites, as a provider of payments sends
its client back, says `Route { crossOriginProtection = false }`. [`useDefaults()`](#the-defaults) adds it.

```sg nocheck
struct Shop {}

struct NewOrder : IDecodable {
    string item
}

async Result<TextAnswer, HttpError> order(NoArgs none, NewOrder body, read Shop shop, ref HttpContext ctx) {
    return Ok(TextAnswer { text = $"ordered {body.item}\n".toString() })
}

async Result<TextAnswer, HttpError> paid(NoArgs none, read Shop shop, ref HttpContext ctx) {
    return Ok(TextAnswer { text = "paid\n" })
}

async Result<HttpApp<Shop>, AppError> start(ref AppHost host) {
    var app = HttpApp(host, new shared Shop {})
    app.useDefaults()
    app.useCors(Cors { policies = List<CorsPolicy> {
        CorsPolicy { name = "app", origins = List<string> { "https://app.shop.example" }, headers = List<string> { "content-type" }, credentials = true }
    } })
    app.routes.post("/api/orders", order, Route { cors = "app" })
    app.routes.map(List<string> { "POST" }, "/payments/back", paid, Route { crossOriginProtection = false })
    app.listen("127.0.0.1:8080")
    return Ok(app)
}
```

A preflight from `https://app.shop.example` for `POST /api/orders` with `content-type` is answered 204 with
`access-control-allow-origin: https://app.shop.example`, `access-control-allow-credentials: true`,
`access-control-allow-methods: POST` and `access-control-allow-headers: content-type`; the `POST` after it, 200
with the first two. The same from `https://evil.example`, 204 and 403 without them; a form of `evil.example`
posted to `/payments/back`, 200. A policy of any origin with credentials, an origin that is not one, two policies
of one name and a route that names a policy the link does not have end the run before it serves.

### Who sends a request

`app.useAuthentication(...)` finds the user of each request, as ASP.NET Core's `UseAuthentication`: the request
is given to its scheme, an [`IAuthenticationScheme`](#iauthenticationscheme), which reads its credentials and
gives the [`User`](#user) they name, none, or a failure. The user is `ctx.user`, `null` for a request of none,
which goes on: what needs a user asks for one. An endpoint that needs a user the request does not have gives
back `HttpError.Challenge`, and one whose user may not do what it asks `HttpError.Forbid`; the scheme of the
request answers each its own way, a challenge 401 with `www-authenticate` or a redirect to a page of login, a
refusal 403. With no link of authentication they are 401 and 403.

The scheme of a request is the one [`Authentication`](#authentication)'s `choose` names for it, a function of the
program, as ASP.NET Core's `ForwardDefaultSelector`, else `default`, else the scheme when there is one: cookies
for the pages and a key for `/api/` in one program. A name `choose` gives that no scheme has is answered 500 and
written in the log. `ctx.signInAsync(user)` has the scheme keep the user for the client's next requests, as the
cookie of a login does, and makes it the request's user; `ctx.signOutAsync()` lets it go. A scheme that keeps no
login, as the key of an API, panics at either: the program signs in through one that does.

[`ApiKeyScheme`](#apikeyscheme) reads a key of an API from the header `x-api-key`, in any case, takes its SHA-256,
and looks it up in its store, comparing the hash found with its own in a time that does not depend on where
they differ. A request with no such header is of no user; one with a key the store does not have, an empty one,
or two, fails, and is asked for a key, 401 with `www-authenticate: ApiKey header="x-api-key"`, when what it
reaches needs a user. [`ApiKeys`](#apikeys) keeps the keys of the settings in memory by their hashes, so that the
settings hold no key; a table of a database is an [`IApiKeyStore`](#iapikeystore) of the program's.

```sg nocheck
struct Shop {}

async Result<TextAnswer, HttpError> report(NoArgs none, read Shop shop, ref HttpContext ctx) {
    var user = read ctx.user
    if user is null {
        return Error(HttpError.Challenge)
    }
    if !user.isInRole("reports") {
        return Error(HttpError.Forbid)
    }
    return Ok(TextAnswer { text = $"a report for {user.id}\n".toString() })
}

struct Keys : IDecodable {
    string reportsHash
}

async Result<HttpApp<Shop>, AppError> start(ref AppHost host) {
    var keys = try await host.settingsAsync<Keys>()
    var app = HttpApp(host, new shared Shop {})
    var store = ApiKeys(List<ApiKey> {
        ApiKey { hash = keys.reportsHash.clone(), user = User { id = "reports", roles = List<string> { "reports" } } }
    })
    app.useAuthentication(Authentication { schemes = List<IAuthenticationScheme*> { new ApiKeyScheme { store = new store } } })
    app.routes.get("/api/report", report)
    app.listen("127.0.0.1:8080")
    return Ok(app)
}
```

The settings hold `ApiKeys.hashOf(key)` of a key the program made, 32 random bytes in hex. A request with that
key in `x-api-key` is answered 200; one with no key or another, 401; one of a key whose user has no role
`reports`, 403. The [cache of answers](#the-cache-of-answers) passes over a request of a user, and a
[limit on rate](#limits-on-rate) counts each user apart with `RatePartition.User`. No scheme, two of one name,
several with no `default`, and a `default` no scheme has end the run before it serves.

### Limits on rate

`app.useRateLimiter(...)` counts each request in a partition, as ASP.NET Core's `UseRateLimiter`, by the policies
of [`RateLimiter`](#ratelimiter): the one `global` names counts every request first, one no route takes among
them, and then the one its [`Route`](#route)`.rateLimit` names, a [group's](#groups-of-routes) for its routes, a
route's own over it. A request past either is answered 429 at once, as a [problem](#httperror), with
`retry-after` in whole seconds until a permit is freed; no request waits in the server's memory. A route that
says `Route { rateLimiting = false }` is counted by none, the global policy too: a probe of
[health](#the-probes-of-health) under a global limit.

- **What a policy counts** is its [`kind`](#ratelimitkind): `permits` requests in each fixed `window`; in any
  window that moves in `segments` steps; tokens of a bucket that holds `permits` and gains `tokensPerWindow`
  each `window`, a request taking one; or `permits` requests served at once, which frees a permit when one ends,
  also when its endpoint panics, and whose 429 says no `retry-after`.
- **Whom it counts together** is its [`partition`](#ratepartition): each client apart (the default), an address
  of v4 by itself and one of v6 by its `/64`, since one machine holds 2^64 of them, the client being the one the
  [forwarded headers](#the-links-in-front) left; every request together; or by the key an
  [`IRateKey`](#iratekey) of the program gives, an account or a tenant, which counts none of a request it gives
  `null` for; or by the [user](#who-sends-a-request) the link of authentication found, a request of none by its
  client.
- **The table** of a policy keeps `maxPartitions` (100,000) partitions, in 64 parts each with a lock of its own,
  so the counts are exact with every thread counting; a new partition past it lets go of the one of its part used
  least lately, never one of a concurrency still serving a request, so that a flood of new addresses cannot grow
  it.

```sg nocheck
struct Shop {}

async Result<TextAnswer, HttpError> item(NoArgs none, read Shop shop, ref HttpContext ctx) {
    return Ok(TextAnswer { text = "item\n" })
}

// The tenant of a request, in its header `x-tenant`; none for a request without it.
struct TenantKey : IRateKey {
    public string? keyOf(read this, read HttpContext ctx) {
        var tenant = ctx.request.header("x-tenant") ?? return null
        return (string.fromUtf8(tenant) ?? "").clone()
    }
}

async Result<HttpApp<Shop>, AppError> start(ref AppHost host) {
    var app = HttpApp(host, new shared Shop {})
    app.useRateLimiter(RateLimiter {
        policies = List<RateLimitPolicy> {
            RateLimitPolicy { name = "each", kind = RateLimitKind.TokenBucket, permits = 100, window = Duration.fromSeconds(1), tokensPerWindow = 20 },
            RateLimitPolicy { name = "reports", kind = RateLimitKind.Concurrency, permits = 4, partition = RatePartition.All },
            RateLimitPolicy { name = "tenant", kind = RateLimitKind.SlidingWindow, permits = 1000, window = Duration.fromSeconds(60), segments = 6, partition = RatePartition.Key, key = new TenantKey {} }
        },
        global = "each"
    })
    app.routes.get("/items", item, Route { rateLimit = "tenant" })
    app.routes.get("/reports", item, Route { rateLimit = "reports" })
    app.routes.health("/health")
    app.listen("127.0.0.1:8080")
    return Ok(app)
}
```

A client gets 100 requests at once and 20 a second after them; a tenant 1,000 in any minute; the server makes 4
reports at once, whoever asks. A policy of a kind given a field it does not read (`segments` on a fixed window),
missing one it needs, a `global` no policy is named, and a route that names a policy the link does not have end
the run before it serves.

### The time of a request

`app.useRequestTimeouts(...)` gives each request a time, as ASP.NET Core's `UseRequestTimeouts`: its
[route's](#route) `timeout`, a [group's](#groups-of-routes) for its routes, or the `defaultTimeout` of
[`RequestTimeouts`](#requesttimeouts). When it runs out, `ctx.aborted` is cancelled, as the client going cancels
it: what the endpoint waits on with it ends with `Cancelled`, a delay, a read of the body, a file, a channel, a
call of the [client](#httpclient). An endpoint that gives that error back before its answer has begun is answered
504, as a [problem](#httperror); one whose answer has begun is cut. The time does not stop an endpoint where it
stands: one that waits on no token runs until it ends, and is answered as it says, as is one that turns the cancel
into an error of its own.

```sg nocheck
struct Shop {}

async Result<TextAnswer, HttpError> report(NoArgs none, read Shop shop, ref HttpContext ctx) {
    // Past the route's minute, the delay ends with `Cancelled`, and the request is answered 504.
    try await Task.delay(5000, ctx.aborted)
    return Ok(TextAnswer { text = "the report\n" })
}

async Result<HttpApp<Shop>, AppError> start(ref AppHost host) {
    var app = HttpApp(host, new shared Shop {})
    app.useRequestTimeouts(RequestTimeouts { defaultTimeout = Duration.fromSeconds(10) })
    app.routes.get("/reports", report, Route { timeout = Duration.fromSeconds(60) })
    app.routes.get("/export", report, Route { timeout = Duration.fromSeconds(0) })
    app.listen("127.0.0.1:8080")
    return Ok(app)
}
```

A route of `Duration.fromSeconds(0)` has no time; with no default, only the routes that say one have one. An
answer of [events](#a-stream-of-events), which lasts as long as its client stays, lets go of the time of its
request as it begins. A time that is negative, and a route that says a time with no link, end the run before it
serves.

### Bodies sent compressed

A route that says `Route { compressedBodies = true }`, or whose group does, takes a body of `content-encoding:
gzip` (`x-gzip` too) or `deflate`, in zlib's format or bare, as ASP.NET Core's `UseRequestDecompression` takes
one: every read of the body, as a [stream](#httpbodyreader), JSON, a [form or parts](#forms-and-files), gives it
opened, over HTTP/1.1 and HTTP/2. What it opens to is held to the limit of the body, the route's `maxBodyBytes`
or the server's, as what comes is: a body of a hundred bytes that opens to a gigabyte stops at the limit, answered
413 when no answer has begun. A body that does not open, or ends cut, is answered 400; each closes the
connection. A body of another coding, of several, or to a route that does not take them, is given as it came.
The headers stay as the client wrote them: `content-length` is the length of what came.

```sg nocheck
app.routes.post("/events", ingest, Route { compressedBodies = true, maxBodyBytes = 10000000 })
```

### Compression of answers

`app.useResponseCompression()` compresses the answers of the application, as ASP.NET Core's
`UseResponseCompression`: an answer of text, of 1 KB or more when its length is known, in gzip or deflate as the
request's `accept-encoding` weighs them, at the level that costs least, as it is written, with `vary:
accept-encoding`; the rules of [compressed answers](#compressed-answers), which the link turns on for each
request. The types of text are `text/*`, JSON, JavaScript, XML and SVG, and those whose name ends `+json` or
`+xml`; [`ResponseCompression`](#responsecompression) names others in their place.

Over HTTPS, the connection's or a proxy's, an answer is compressed only for a [route](#route) or a
[group](#groups-of-routes) that says `Route { compress = true }`, or once the endpoint calls
`ctx.response.allowCompression()`: an answer that holds a secret beside text a client sent tells the secret by
its size (BREACH), so ASP.NET Core leaves HTTPS out unless it is told, and the program knows which answers hold
none. A route that says `Route { compress = false }` is never compressed, over HTTP either. A file compressed
beforehand is sent as it is.

```sg nocheck
app.useResponseCompression()
app.routes.get("/catalog", catalog, Route { compress = true })
app.routes.get("/account", account)
app.routes.get("/archive.tar", archive, Route { compress = false })
```

A route that says `compress` with no link, a type that is not one, and `app.server.compressAnswers` beside the
link end the run before it serves: the answers of an application are compressed by the link alone. The link comes
before the [cache of answers](#the-cache-of-answers), so an answer the cache gives is compressed as well.

### The cache of answers

`app.useOutputCache(...)` keeps answers for the next client, as ASP.NET Core's `UseOutputCache`: the answer of
200 to a `GET` or a `HEAD` of a [route](#route) that names a policy in `Route.cache`, a group's for its routes, is
kept under the key of its request, and given to each request of that key that comes within the policy's time,
60 seconds unless it says, with no link after the cache nor the endpoint run. The key is the method, the scheme,
the host, the path in any case, the values of the query, every one unless the policy names those it holds, in
any order, and the values of the headers the policy names. An answer given says its `age`, and a weak `etag` of
the hash of its body when the endpoint gave it none, so that a client that has it is answered 304 by the
[conditions](#conditional-requests) of its request.

```sg nocheck
async Result<HttpApp<Shop>, AppError> start(ref AppHost host) {
    var cache = MemoryOutputCache()
    var app = HttpApp(host, new shared Shop { cache = cache.clone() })
    app.useOutputCache(OutputCache {
        policies = List<CachePolicy> {
            CachePolicy { name = "products", tags = List<string> { "products" } },
            CachePolicy { name = "search", expiry = Duration.fromSeconds(10), varyByQuery = List<string> { "q" } }
        },
        store = new cache
    })
    app.routes.get("/products", products, Route { cache = "products" })
    app.routes.get("/search", search, Route { cache = "search" })
    app.routes.post("/products", addProduct)
    return Ok(app)
}

async Result<Created<Product>, HttpError> addProduct(NoArgs args, Product product, read Shop shop, ref HttpContext ctx) {
    try shop.products.add(product.clone())
    try await shop.cache.evictAsync("products", ctx.aborted)
    return Ok(Created { location = $"/products/{product.id}".toString(), value = product })
}
```

A write lets go of what it changed by a tag of the policies, `evictAsync`, on the store the program made and
keeps a clone of; with no `store` the link makes one of its own, which no endpoint reaches, and its answers go
only as their time runs out. One request of a key fills it while the others of that key wait for its answer, so
an answer whose time ran out under load is made once; when it is not kept, or the request that fills it panics,
each of them runs on its own. A [`MemoryOutputCache`](#memoryoutputcache) holds 100 MB unless it is told, and lets
go of the answer used least lately to make room; a store of the program's own, one that several servers share,
is an [`IOutputCacheStore`](#ioutputcachestore).

Not kept: an answer that sets a cookie, one of another status, one whose `content-encoding` the program set, a
stream of [events](#a-stream-of-events), one with trailers, and a body longer than `maxBodyBytes`, 64 MB unless
said; and a request of a [user](#who-sends-a-request) the link of authentication found, or with
`authorization`, is neither given an answer kept nor keeps one. A client's
`cache-control` is not looked at: the cache is the program's, by its policies. The headers the links before the
cache set are set for each request anew, so the headers of [CORS](#requests-from-other-origins) are those of the
request's own origin; those the endpoint and the links after the cache set are kept with the answer. A policy
that is not one, and a route that names one the link is not given, end the run before it serves.

An answer that depends on what its key does not hold, a cookie, a header the policy does not name, the client's
address, is given to every request of the key as the first one made it: a page of one user shown to the next, or
a header an attacker sent kept for everyone. A route whose answer is so names the header in `varyByHeader`, or
names no policy.

### The log of requests

`app.useHttpLogging()` writes a line in the [log](./log.md) for each request once it is answered: the method, the
template of the route and not its path, the status, the bytes of the body read and written, the time, the
[trace](#traceid), and the name of the endpoint when its [`Route`](#route) gives one.

```text
2026-12-19T20:15:03.123Z INFO  GET /customers/{email} 200 in=0 out=25 time=1.2ms trace=4bf92f3577b34da6a3ce929d0e0e4736
2026-12-19T20:15:03.130Z INFO  POST /notes 200 in=13 out=9 time=0.8ms trace=0af7651916cd43dd8448eb211c80319c endpoint=addNote
2026-12-19T20:15:03.141Z INFO  GET (no route) 404 in=0 out=127 time=0.1ms trace=b7ad6b7169203331b7ad6b7169203331
```

A path holds values, an email or the token of a link that resets a password, so nothing of a request's values is
written unless [`HttpLogging`](#httplogging) names it: a value of the route, written in its template in place of
its name (`GET /orders/42`); the path of a request no route takes (`GET (no route) /wp-login.php 404`); a header,
`user-agent="curl/8.7"`; the client's address. The body is not written. A 5xx is written as an error, the rest as
information, and a line of a level that is off is not made; `aborted` stands in place of the status of a client
gone before it was answered. The log is the first of the links of `std`, around the rest and the answers of
errors, so a request a link in front answers, 400 for its host, 308 to HTTPS, 403 for its network, is written
too, with the client the forwarded headers named.

### The probes of health

`app.routes.health("/health", health)` adds the two probes a platform asks, as ASP.NET Core's
`MapHealthChecks`: `GET /health/live` answers 200 while the process can answer at all, and `GET /health/ready`
200 while every check passes, 503 while one fails and once the server begins to stop, through its `drainDelay`,
so that the platform sends no new client. A check is an [`IHealthCheck`](#ihealthcheck), given to
[`Health`](#health) by its name.

```sg nocheck
struct Shop {
    shared Pool pool
}

struct DatabaseCheck : IHealthCheck {
    shared Pool pool

    public async Result<void, string> checkAsync(read this, read CancellationToken token) {
        if await this.pool.pingAsync(token) is Error(e) {
            return Error($"the database: {e}".toString())
        }
        return Ok()
    }
}

async Result<HttpApp<Shop>, AppError> start(ref AppHost host) {
    var shop = new shared Shop { pool = Pool.open(host) }
    var app = HttpApp(host, share shop)
    var health = Health()
    health.check("database", new DatabaseCheck { pool = share shop.pool })
    app.routes.health("/health", health)
    return Ok(app)
}
```

The checks run together, each given a token cancelled after 5 s; one that ends after it fails. Their result is
kept a second, and a probe that comes while they run waits for it, so that probes cannot drive a database. The
answer is `ok` or `failing`, `cache-control: no-store, no-cache`; why a check failed is written in the log, never
in the answer, since a probe that answers anyone tells them what the program depends on. With `health.detailed`,
the answer names each check, `{"status":"failing","checks":{"database":"failing"}}`, for probes only the platform
reaches: on a [group of a listener](#groups-of-routes) of its own, `app.routes.listener("inner",
share shop).health("/health", health)`. A check of no name or two of one name end the run before it serves.

### The defaults

`app.useDefaults()` adds the links a server on the internet should have, each in its place, when the run starts:
the log of requests; the forwarded headers when the settings' `server.proxies` names proxies or the program
listens at a unix socket, whose peer is a proxy; the hosts when the settings' `server.hosts` names hosts, and with
none named the log says at the start in production that every host is taken; the headers of security; and the
[protection against requests from other sites](#requests-from-other-origins), with no origin trusted. HSTS and
HTTPS are not among them, since a proxy in front often holds the certificate. A link the program adds itself,
with options of its own, is taken in place of the default one, written before `useDefaults()` or after it, as
ASP.NET Core's `WebApplication` leaves out a link of its own the program adds:

```sg nocheck
app.useDefaults()
app.useHsts()
app.useSecurityHeaders(SecurityHeaders { contentSecurityPolicy = "default-src 'self'" })
```

The defaults' links go each right after the link of `std` before it in the order, or first: the headers of
security after HSTS here.

## `HttpLogging`

What the [log of requests](#the-log-of-requests) writes of a request besides its shape, as ASP.NET Core's
`HttpLoggingOptions` names what it writes.

| Field | Default | What it is |
|---|---|---|
| `List<string> values` | empty | The values of the route written in its template in place of their names, escaped as a link escapes them: with `id`, `GET /orders/42` for the route `/orders/{id}`, and with `path`, `/files/a/b%20c.txt` for `/files/{*path}`. A name that is not one ends the run before it serves |
| `bool path` | `false` | Whether a request no route takes is written with its path as the client wrote it, `GET (no route) /wp-login.php 404` |
| `List<string> headers` | empty | The headers of the request written at the end of its line, each `name="value"`, its `"` and `\` escaped; one the request lacks is left out |
| `bool client` | `false` | Whether the client's address is written without its port, as the forwarded headers left it, `client=203.0.113.9`; `client=-` for a client of a unix socket no proxy named |

## `Health`

The checks of the [probe `ready`](#the-probes-of-health), made with `Health()`.

| Signature | What it does |
|---|---|
| `Health Health()` | No checks: `ready` answers 200 while the server serves |
| `void check(ref this, read string name, IHealthCheck* check)` | Adds a check of `name`: letters, digits, `-`, `_` and `.`, one name for each check |

| Field | Default | What it is |
|---|---|---|
| `bool detailed` | `false` | Whether the answer names each check, `{"status":"ok","checks":{"database":"ok"}}`, in place of `ok` or `failing` alone |

## `IHealthCheck`

`public interface IHealthCheck : ISendable { async Result<void, string> checkAsync(read this, read
CancellationToken token) }`: a check of what the program needs to serve, as ASP.NET Core's `IHealthCheck`. `Ok()`
when it serves; an error that says why when it does not, which the log writes. One value for every probe, lent
`read` to several at once. Its token is cancelled 5 s after it starts, and a check that ends after it fails.

## `ForwardedHeaders`

What the link of forwarded headers takes, and from whom, as ASP.NET Core's `ForwardedHeadersOptions`.

| Field | Default | What it is |
|---|---|---|
| `List<string> proxies` | empty | The proxies whose headers are taken, each an address or a network as [`IpNetwork.parse`](./network.md#ipnetwork) reads it (`10.0.0.5`, `10.0.0.0/8`, `::1`); empty for those of the settings' `server.proxies`, and a link with none there either ends the run before it serves when the program listens for TCP. The peer of a unix socket is a proxy without being named |
| `int limit` | 1 | How many proxies a request passes whose headers are taken, from the last, as ASP.NET Core's `ForwardLimit`: past the first, each only when the address the one after it named is a proxy of `proxies`; 1 at least |
| `bool host` | `false` | `X-Forwarded-Host` taken too, for a proxy that writes it over what the client sent |
| `bool prefix` | `false` | `X-Forwarded-Prefix` taken too, the part of the path the proxy took off in front, which `ctx.request.pathBase()` gives |
| `bool standard` | `false` | RFC 7239's `Forwarded` read in place of `X-Forwarded-For`, `X-Forwarded-Proto` and `X-Forwarded-Host`, its `for`, `proto` and `host`, for a proxy that writes it; it names no prefix, so `prefix` with it ends the run before it serves |

A client is an address of v4 or v6, with its port or without (`203.0.113.7`, `[2001:db8::1]:4711`), its port 0
when it has none; `unknown`, a name RFC 7239 hides (`_x`), a zone and a port past 65535 do not read. A scheme is
`http` or `https` in any case, a host a name or an address with its port or without, and a prefix segments of a
path. A `Forwarded` whose quote does not end gives nothing.

## `HostFiltering`

The hosts the link of hosts takes requests for, as ASP.NET Core's `HostFilteringOptions`. A request for the
address the client reached the server at is taken besides them, as a platform's probe asks for it.

| Field | Default | What it is |
|---|---|---|
| `List<string> hosts` | empty | The hosts, without a port: `shop.example`, `*.shop.example` for every name under it (not the name itself), `127.0.0.1`, `[::1]`, and `*` for every host; empty for those of the settings' `server.hosts`. A host with a port, a `*` elsewhere than `*.` at its start, and one not in ASCII (written as its DNS writes it, `xn--...`) end the run before it serves |
| `bool allowEmpty` | `true` | Whether a request with no host is taken, as HTTP/1.0 may send one |

## `Hsts`

What the link of HSTS says to a client over HTTPS, as ASP.NET Core's `HstsOptions`.

| Field | Default | What it is |
|---|---|---|
| `Duration? maxAge` | `null` | How long the browser comes back over HTTPS alone, from the last answer that said it, in whole seconds; `null` for a year. A negative time ends the run before it serves; 0 has the browser forget what an answer said before |
| `bool includeSubDomains` | `false` | Every name under the host too, which binds names other than the program's |
| `bool preload` | `false` | The host asks to be on the list browsers are built with, from which it is not taken off soon; the list takes it with `includeSubDomains` and a year at least |

## `HttpsRedirection`

Where the link of HTTPS sends a request over HTTP, as ASP.NET Core's `HttpsRedirectionOptions`.

| Field | Default | What it is |
|---|---|---|
| `int? httpsPort` | `null` | The port of HTTPS the client is sent to, 443 behind a proxy, from 1 to 65535; `null` for the settings' `server.httpsPort`, else the port of the one listener of HTTPS. With none of them, or with several listeners of HTTPS and no port named, the run ends before it serves |

## `SecurityHeaders`

The headers the link of the headers of security writes on every answer, each the value written, or empty to
write none. A value with a line break or another byte of control ends the run before it serves.

| Field | Default | What it is |
|---|---|---|
| `string contentTypeOptions` | `nosniff` | `x-content-type-options`: a browser takes the type of the answer as it is written |
| `string frameOptions` | `DENY` | `x-frame-options`: no page of another site shows this one in a frame |
| `string referrerPolicy` | `strict-origin-when-cross-origin` | `referrer-policy`: a link to another site is told the origin alone, and over HTTPS alone |
| `string crossOriginOpenerPolicy` | `same-origin` | `cross-origin-opener-policy`: a page of another site that opened this one does not reach it |
| `string contentSecurityPolicy` | `frame-ancestors 'none'` | `content-security-policy`: the newer form of `frameOptions`; a whole policy is written here, or in the answers it is for |

## `NetworkFiltering`

The networks the link of networks takes requests from, for every route that names none of its own in
[`Route`](#route) and for a request no route takes.

| Field | Default | What it is |
|---|---|---|
| `List<string> allowNetworks` | empty | The networks whose clients are taken, each an address or a network as [`IpNetwork.parse`](./network.md#ipnetwork) reads it; a client of none of them is answered 403. Empty for the settings' `server.allowNetworks`; with none there either, every client is taken |
| `List<string> denyNetworks` | empty | The networks whose clients are refused, 403, even when `allowNetworks` takes them; empty for the settings' `server.denyNetworks` |

## `Cors`

The policies of the link of [CORS](#requests-from-other-origins), as ASP.NET Core's `CorsOptions`. A policy with no
name, two of one name, and a default no policy is named end the run before it serves.

| Field | Default | What it is |
|---|---|---|
| `List<CorsPolicy> policies` | empty | The policies, each of a name of its own |
| `string? defaultPolicy` | `null` | The name of the policy of a route that names none, and of a request no route takes; `null` for none, so that such a request passes as if the link were not there |

## `CorsPolicy`

The origins whose pages may read the answers of the routes that name it, and what they may send and read. What is
wrong with one ends the run before it serves.

| Field | Default | What it is |
|---|---|---|
| `string name` | `""` | Its name, which `Route.cors` and `Cors.defaultPolicy` give |
| `List<string> origins` | empty | The origins taken, each a scheme, a host and a port as a browser writes them in `Origin`: `https://app.shop.example`, `http://localhost:5173`; `https://*.shop.example` for every name under it; `null` for a page of no origin; `*` for any, which `credentials` does not go with. One at least |
| `List<string> methods` | empty | The methods a preflight may ask for, as a browser writes them, `PUT`; empty for any, since a preflight is answered by the route of the method it asks for |
| `List<string> headers` | empty | The headers a request may send besides those always safe (`accept`, `accept-language`, `content-language`, and a `content-type` of a form or of text): `content-type` for JSON, `authorization` for a bearer token; `*` for any |
| `List<string> exposedHeaders` | empty | The headers of an answer a page may read besides those it always may: `location`, `etag`; `*` for every one, which `credentials` does not go with |
| `bool credentials` | `false` | Whether a page may send the user's cookies and read the answer to them |
| `Duration? maxAge` | `null` | How long a browser keeps the answer of a preflight, in whole seconds, not negative; `null` for the browser's own time |

## `CrossOriginProtection`

What the [protection against requests from other sites](#requests-from-other-origins) takes from them.

| Field | Default | What it is |
|---|---|---|
| `List<string> trustedOrigins` | empty | The origins whose requests are taken, as `CorsPolicy.origins` writes them but `*`; the origins the policy of CORS of a request's route takes are taken besides. One that is not an origin ends the run before it serves |

## `Authentication`

The schemes of the link of [authentication](#who-sends-a-request), as ASP.NET Core's `AuthenticationOptions`. No
scheme, a name that is empty or has spaces, two of one name, several with no `default`, and a `default` no scheme
has end the run before it serves.

| Field | Default | What it is |
|---|---|---|
| `List<IAuthenticationScheme*> schemes` | empty | The schemes, each of a name of its own; one at least |
| `string? default` | `null` | The name of the scheme of a request `choose` names none for; `null` for the scheme when there is one |
| `Func<read HttpContext, string?>? choose` | `null` | A function of the program that names the scheme of a request, `null` for `default`, as ASP.NET Core's `ForwardDefaultSelector`: `ctx.request.path().startsWith("/api/") ? "apikey" : null`. A name no scheme has is answered 500 and written in the log |

## `IAuthenticationScheme`

A way of finding who sends a request, as ASP.NET Core's handler of a scheme. It is shared by every connection's
task, so it is lent `read`; what it keeps between requests is `atomic` or `locked`.

| Signature | What it does |
|---|---|
| `string schemeName(read this)` | Its name, `apikey`, which `default` and `choose` give; asked once, when the link is made |
| `async Result<AuthenticateResult, HttpError> authenticateAsync(read this, ref HttpContext ctx)` | Who sends the request, as its credentials say: [below](#authenticateresult) |
| `async Result<void, HttpError> challengeAsync(read this, ref HttpContext ctx, read string? failure)` | Asks the client for credentials, as a request is answered that gave back `HttpError.Challenge`: 401 with `www-authenticate`, or a redirect to a page of login; `failure` is the message of the failure the scheme found for the request, `null` for none. Writes the answer, or gives back the error it is answered with |
| `async Result<void, HttpError> forbidAsync(read this, ref HttpContext ctx)` | Refuses the user what it asks, as a request is answered that gave back `HttpError.Forbid`: 403, or a page that says so |
| `async Result<void, HttpError> signInAsync(read this, ref HttpContext ctx, read User user)` | Keeps `user` for the client's next requests, as a cookie of a login does; a scheme that keeps no login panics |
| `async Result<void, HttpError> signOutAsync(read this, ref HttpContext ctx)` | Lets go of what keeps the user of the client; a scheme that keeps no login panics |

## `AuthenticateResult`

`public union AuthenticateResult { Success(User user), NoResult, Failure(string message) }`: what a scheme found
of a request, as ASP.NET Core's. `Success`, the user its credentials name; `NoResult`, no credentials of the
scheme, a request of no user; `Failure`, credentials that do not hold, a key not known or a token out of its time:
a request of no user, whose `message` is given to the scheme's challenge.

## `User`

Who sends a request, as its scheme found it: `ctx.user`. A scheme of the program makes one as a struct of
options, `User { id = "42", roles = List<string> { "staff" } }`; it is `IClonable`.

| Field | Default | What it is |
|---|---|---|
| `string scheme` | `""` | The name of the scheme that found the user, which the link sets |
| `string id` | `""` | Who the user is, one value for each: the identifier of an account, the subject of a token, the name of a key |
| `string name` | `""` | A name to show; empty for none |
| `List<string> roles` | empty | The roles of the user |
| `List<Claim> claims` | empty | What else is said of the user, each a [`Claim`](#claim): its tenant, a scope of its token |

| Signature | What it does |
|---|---|
| `bool isInRole(read this, read string role)` | Whether the user has the role, as it is written |
| `read string? claim(read this, read string type)` | The value of the first claim of the type; `null` for none |
| `bool hasClaim(read this, read string type, read string value)` | Whether the user has a claim of the type and the value |
| `User clone(read this)` | A copy, its roles and its claims copied |

## `Claim`

`public struct Claim : IClonable, IEquatable { string type, string value }`: what is said of a user beside its
roles, as ASP.NET Core's `Claim`.

## `ApiKeyScheme`

The scheme of a key of an API sent in a header of every request, found by its SHA-256 in its store. A key keeps no
login: signing in or out through it panics.

| Field | Default | What it is |
|---|---|---|
| `string name` | `"apikey"` | Its name, which `Authentication.default` and `choose` give |
| `string header` | `"x-api-key"` | The name of the header of the key, in any case |
| `IApiKeyStore* store` | | Where the keys are, by their hashes: an [`ApiKeys`](#apikeys), or a store of the program's |

## `IApiKeyStore`

`public interface IApiKeyStore : ISendable { async Result<ApiKey?, HttpError> findAsync(read this, read string hash, read CancellationToken token) }`:
where the keys of an API are found, by the SHA-256 of their text in lower-case hex: the [`ApiKey`](#apikey) of
the hash, `null` for a key the store does not have. A table of a database looks the hash up by an index; the
scheme compares the hash found with its own in a time that does not depend on where they differ.

## `ApiKey`

A key of an API kept by its hash, never by its text, so that what keeps it does not let it be read.

| Field | Default | What it is |
|---|---|---|
| `string hash` | `""` | The SHA-256 of the key's text, 64 digits of hex, as `ApiKeys.hashOf(key)` gives it |
| `User user` | `User {}` | The user of the requests that send it: `id` names the key, `roles` and `claims` what it may do |

## `ApiKeys`

The keys of an API kept in the memory of the process, those the settings give, by their hashes. A clone is the
same store.

| Signature | What it does |
|---|---|
| `ApiKeys(read List<ApiKey> keys)` | A store of `keys`; a panic for a hash that is not 64 digits of hex, and for one given twice |
| `string ApiKeys.hashOf(read string key)` | The SHA-256 of `key` in lower-case hex, as the store finds the key by it |
| `ApiKeys clone(read this)` | The same store |

## `RateLimiter`

The policies of the link of [limits on rate](#limits-on-rate), as ASP.NET Core's `RateLimiterOptions`. A policy
with no name, two of one name, a `global` no policy is named and `maxPartitions` under one end the run before it
serves.

| Field | Default | What it is |
|---|---|---|
| `List<RateLimitPolicy> policies` | empty | The policies, each of a name of its own |
| `string? global` | `null` | The name of the policy that counts every request before the policy of its route, one no route takes among them, as ASP.NET Core's `GlobalLimiter`; `null` for none |
| `int maxPartitions` | 100000 | The most partitions each policy keeps; a new one past it lets go of the one used least lately in its part of the table |

## `RateLimitPolicy`

A policy of limits on rate: what it counts, and whom together. A field its kind does not read, one it needs that
is missing, and fewer than one permit end the run before it serves.

| Field | Default | What it is |
|---|---|---|
| `string name` | `""` | Its name, which `Route.rateLimit` and `RateLimiter.global` give |
| `RateLimitKind kind` | `FixedWindow` | How it counts: [below](#ratelimitkind) |
| `int permits` | 0 | The requests of a window, the tokens of a full bucket, or the requests served at once; one at least |
| `Duration? window` | `null` | The time of a window, or the time in which a bucket gains `tokensPerWindow`; longer than none, and not of `Concurrency` |
| `int? segments` | `null` | The steps a sliding window moves in, one at least, each `window` divided by them; only of `SlidingWindow`, which needs them |
| `int? tokensPerWindow` | `null` | The tokens a bucket gains each `window`, never past `permits`; only of `TokenBucket`, which needs them |
| `RatePartition partition` | `Address` | Whom it counts together: [below](#ratepartition) |
| `IRateKey*? key` | `null` | What gives the key of a request, for `RatePartition.Key`, which needs it; of no other |

## `RateLimitKind`

ASP.NET Core's four limiters, with no queue.

| Value | What it counts |
|---|---|
| `FixedWindow` | `permits` requests in each `window`, counted again from none when it ends |
| `SlidingWindow` | `permits` requests in any `window`, which moves in `segments` steps: a request is counted until the window has moved past the step it came in |
| `TokenBucket` | A bucket of `permits` tokens, full at first, a request taking one; `tokensPerWindow` more each `window` |
| `Concurrency` | `permits` requests served at once; a request past them is answered with no `retry-after`, as no time frees a permit |

## `RatePartition`

| Value | Whom a policy counts together |
|---|---|
| `All` | Every request: a limit of the whole server, or of an endpoint that costs much |
| `Address` | Each client, as the forwarded headers leave it: an address of v4 by itself, one of v6 by its `/64`, a v4 address in v6 as the v4 one; the clients of a unix socket no proxy named are one |
| `Key` | The requests of each key the policy's `key` gives |
| `User` | The requests of each [user](#who-sends-a-request) the link of authentication found, by its scheme and its `id`; a request of none by its client, as `Address` |

## `IRateKey`

`public interface IRateKey : ISendable { string? keyOf(read this, read HttpContext ctx) }`: the key of a request's
partition, for a policy of `RatePartition.Key`, as the function of ASP.NET Core's `RateLimitPartition`: the account
a login names, so that its tries are counted for the account and not only for each address; the tenant of a
route. `null` for a request the policy does not count. It is shared by every connection's task, so it is lent
`read`, and is called once the route is found, before the endpoint reads the body.

## `RequestTimeouts`

The options of [`app.useRequestTimeouts(...)`](#the-time-of-a-request), as ASP.NET Core's `RequestTimeoutOptions`.

| Field | What it is |
|---|---|
| `Duration? defaultTimeout = null` | The time of a request whose route says none; `null` or `Duration.fromSeconds(0)` for none, so that only the routes that say a time have one. A negative one, or one past 2,147,483,647 milliseconds, ends the run before it serves |

## `ResponseCompression`

The options of [`app.useResponseCompression()`](#compression-of-answers), as ASP.NET Core's
`ResponseCompressionOptions`.

| Field | What it is |
|---|---|
| `List<string>? types = null` | The types of what is compressed, in place of those of text: one, `application/wasm`, or all of one kind, `image/*`, in any case; `null` for `text/*`, JSON, JavaScript, XML, SVG and the types whose name ends `+json` or `+xml`. One with parameters, `*/*`, and one that is not a type end the run before it serves |

## `OutputCache`

The options of [`app.useOutputCache(...)`](#the-cache-of-answers), as ASP.NET Core's `OutputCacheOptions`.

| Field | What it is |
|---|---|
| `List<CachePolicy> policies = List<CachePolicy>()` | The policies, each of a name of its own, which `Route.cache` names |
| `IOutputCacheStore*? store = null` | Where answers are kept; `null` for a `MemoryOutputCache` of 100 MB of the link's own, which no endpoint reaches |
| `long maxBodyBytes = 67108864` | The most bytes of a body kept, 64 MB, as ASP.NET Core's `MaximumBodySize`: a longer answer is sent as it is and not kept. Less than one ends the run before it serves |

## `CachePolicy`

A policy of the [cache of answers](#the-cache-of-answers), as ASP.NET Core's policy of `Expire`, `Tag`,
`SetVaryByQuery` and `SetVaryByHeader`. A policy with no name, two of one name, a time of none, an empty tag, an
empty name of the query and a header that is not a name end the run before it serves.

| Field | What it is |
|---|---|
| `string name = ""` | Its name, which `Route.cache` gives |
| `Duration? expiry = null` | How long an answer is kept; `null` for 60 seconds |
| `List<string> tags = List<string>()` | The tags of its answers, by which `evictAsync` lets them go |
| `List<string>? varyByQuery = null` | The names of the values of the query its key holds, in any case; `null` for every one, an empty list for none |
| `List<string> varyByHeader = List<string>()` | The names of the headers of the request its key holds, `accept-language` |

## `IOutputCacheStore`

Where the [cache of answers](#the-cache-of-answers) keeps them, as ASP.NET Core's `IOutputCacheStore`: a value is
an answer as the link wrote it, given back as it is; one that does not read is taken for none. It is shared by
every connection's task, so it is lent `read`. A store that gives an error is passed over: the request is
answered by its endpoint, and the error written in the log.

| Signature | What it does |
|---|---|
| `async Result<List<byte>?, IoError> getAsync(read this, read string key, read CancellationToken token)` | The value kept under `key`; `null` for none, or one whose time is over |
| `async Result<void, IoError> setAsync(read this, read string key, read byte[] value, read List<string> tags, Duration validFor, read CancellationToken token)` | Keeps `value` under `key` for `validFor`, with `tags`, in place of what was kept under it |
| `async Result<void, IoError> evictAsync(read this, read string tag, read CancellationToken token)` | Lets go of every value kept with `tag` |

## `MemoryOutputCache`

The [`IOutputCacheStore`](#ioutputcachestore) of the memory of the process, as ASP.NET Core's store of memory. A
clone is the same store, so that a program keeps one in its state to evict by a tag.

| Signature | What it does |
|---|---|
| `MemoryOutputCache(long maxBytes = 104857600, Clock? clock = null)` | A store of `maxBytes` at most, 100 MB, the values, their keys and their tags counted; the one used least lately is let go of to make room, and a value larger than the whole is not kept. Times are told by `clock`, the system's unless said, which a test moves. A panic for less than one byte |

## `IMiddleware`

`public interface IMiddleware : ISendable { async Result<void, HttpError> invokeAsync(read this, ref HttpContext
ctx, read Next next) }`: a link of the pipeline. It is shared by every connection's task, so it is lent `read`.

## `Next`

The rest of the pipeline, lent to a link for the time of its call.

| Signature | What it does |
|---|---|
| `async Result<void, HttpError> runAsync(read this, ref HttpContext ctx)` | Runs the next link, or the endpoint after the last |
| `async Result<void, HttpError> runWithAsync(read this, ref HttpContext ctx, IAnswerFilter* filter)` | Runs the rest with `filter` on its answer, inside the filters of the links before; ends through the filter an answer the rest began and did not end. A panic when the answer has begun |

## `IAnswerFilter`

What a link puts on the answer the rest of the pipeline writes: what ASP.NET Core does with `OnStarting`, a header
added as the answer begins, and with a body it wraps, a compression. One value for one request, owned by the
answer while the link's `next` runs; what it keeps between parts are its fields, and it is let go of after
`endAsync`. An answer of 204 or 304, which has no body, is seen by `starting` and ended by `endAsync`, and what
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

## `AppHost`

What the framework knows of a program before the program is built, given to `start`. A program does not make
one. Its fields are read-only. `HttpApp.runAsync` makes it for a program of HTTP, and `AppHost.runAsync` for
[a program with no server](#work-in-the-background).

| Field | What it is |
|---|---|
| `string name` | The name of the program's settings in the environment, `SHOP` for `SHOP__ENVIRONMENT`: capital letters and digits, a letter first, with one `_` between words |
| `string environment` | The word `--environment=development` of the command line, before a lone `--`, or the variable `{name}__ENVIRONMENT`, and `production` when neither is set or it is empty. `development` and `test` are the other two the framework knows; any other name of letters, digits, `-` and `_` is taken as it is |
| `Clock clock` | The [clock](./time.md#clock) the framework and the program read: the system's |
| `List<string> args` | The command line, as `main` was given it and passed to `runAsync` |
| `AppLifetime lifetime` | The [life](#applifetime) of the program: `host.lifetime.clone()` goes where the program stops itself or waits for its start |

| Signature | What it does |
|---|---|
| `bool isDevelopment(read this)`, `isTest(read this)`, `isProduction(read this)` | Whether the environment is `development`, `test` or `production`; a name written wrong is none of them |
| `async Result<T, AppError> settingsAsync<T>(read this) where T : IDecodable, ISendable` | The [settings](#settings) of the program, read into a `T` from the files of the working folder, the environment and the command line; every error of theirs at once, as `AppError.Settings` |
| `void addBackground(ref this, read string name, IBackgroundService* work)` | Adds [work in the background](#work-in-the-background), started once `start` has given back and the listeners of a server are bound. `name` is what the log calls it: an empty one is a panic, and one given to two works is an error of the start |
| `async Result<void, AppError> AppHost.runAsync(read Func<ref AppHost, async Result<void, AppError>> start, read string name, List<string> args = List<string>(), read CancellationToken token = CancellationToken.None)` | Runs [a program with no server](#work-in-the-background): names the host, calls `start` once, starts the work it added and runs until the program is stopped. An error before the work starts, and a work that failed, are given back, and `main` ends with 1 |

## Work in the background

A work in the background runs beside the program from its start until it ends or is told to: a reader of a
queue, a job on a timer, a cache kept warm. It is a value of a type that names `IBackgroundService`, added in
`start` under the name the log calls it. `HttpApp.runAsync` runs it [beside the server](#beside-a-server). A
program whose work is all it does has no server, and `AppHost.runAsync` runs it: the same host, with its
settings, its environment and its end.

```sg
struct MailerSettings : IDecodable {
    string queue = "letters"
    int batch = 20
}

// Sends what waits in the queue, three times here, and then stops the program.
struct Mailer : IBackgroundService {
    MailerSettings settings
    AppLifetime life

    public async Result<void, AppError> runAsync(read this, read CancellationToken stopping) {
        var rounds = 0
        while !stopping.isCancelled() && rounds < 3 {
            rounds += 1
            print($"round {rounds}: up to {this.settings.batch} of the queue `{this.settings.queue}`".toString())
            _ = await Task.delay(10, stopping)
        }
        this.life.stop()
        return Ok()
    }
}

async Result<void, AppError> start(ref AppHost host) {
    var settings = try await host.settingsAsync<MailerSettings>()
    host.addBackground("mailer", new Mailer { settings = settings, life = host.lifetime.clone() })
    return Ok()
}

async Result<void, AppError> main(List<string> args) {
    return await AppHost.runAsync(start, "MAILER", args)
}
```

```text
round 1: up to 20 of the queue `letters`
round 2: up to 20 of the queue `letters`
round 3: up to 20 of the queue `letters`
```

The settings are read as those of any program: `settings.json`, `MAILER__QUEUE=letters` in the environment,
`--queue=letters` on the command line. The log says `started (production)` once the work runs.

**The program runs until it is stopped:** by `SIGTERM` or Ctrl-C, by the token `runAsync` was given, or by
`stop()` of its [life](#applifetime). A work that ends with `Ok` leaves the program as it runs, also when it was
the last one: a work that is the whole of a program calls `this.life.stop()` as it ends, as the mailer above
does after its third round.

**A work that fails stops the program.** One that gives back an error, or panics, is written in the log with its
name, the program stops as a signal stops it, and ends with 1 (on Windows on Arm a panic ends the program at
once, as [every panic does there](./tasks.md#taskgroup)):

```text
ERROR the work in the background "mailer" ended with an error: the queue is gone; the program stops
error: the program stopped: the work in the background failed: "mailer"
```

**The end.** The token of each work is cancelled, and each is waited for. What the works hold is let go of as the
last of them ends: a value shared between them, a `shared Ledger`, ends there, and its `dispose` runs. They are
given the time `shutdownTimeout` of the section `server` of the settings, 25 s when nothing sets it and a second
at least: `MAILER__SERVER__SHUTDOWN_TIMEOUT=10s`, `--server.shutdownTimeout=10s`, or
`"server": { "shutdownTimeout": "10s" }` in `settings.json`; a program with no server has no other setting in that
section. A work that has not ended by then is named in the log and the program ends with 1 at once, since a task
is not stopped from outside; so a work passes `stopping` to every wait of its own. A second signal ends the
program at once.

```text
ERROR the work in the background did not end in 10000 ms: "mailer"; the program ends
```

### Beside a server

`HttpApp.runAsync` starts the work `start` added once the listeners are bound, and tells it to end after the
server has stopped:

```sg
struct Shop {
    // What the work `rates` keeps up to date, and the endpoint reads.
    atomic long rate
}

struct Price : IEndpoint {
    shared Shop shop

    public async Result<void, HttpError> handleAsync(read this, ref HttpContext ctx) {
        try await ctx.response.respondAsync(200, "text/plain", $"the rate is {this.shop.rate.load()}\n".toString().asBytes())
        return Ok()
    }
}

// Keeps the rate up to date until the program ends.
struct Rates : IBackgroundService {
    shared Shop shop

    public async Result<void, AppError> runAsync(read this, read CancellationToken stopping) {
        while !stopping.isCancelled() {
            // Here it would ask for the rate of the hour, and store it.
            _ = await Task.delay(3600000, stopping)
        }
        print("rates: the server has stopped, and the work ends")
        return Ok()
    }
}

// A client in the same program, so that the example ends: it waits until the server takes
// connections, asks once, and stops the program.
struct Probe : IBackgroundService {
    AppLifetime life

    public async Result<void, AppError> runAsync(read this, read CancellationToken stopping) {
        if await this.life.startedAsync(stopping) is Error(_) {
            return Ok()
        }
        var conn = try await UnixStream.connectAsync("rates.sock")
        try await conn.writeBytesAsync("GET /price HTTP/1.1\r\nhost: here\r\nconnection: close\r\n\r\n".asBytes())
        var got = List<byte>()
        var buffer = byte[4096](0)
        while true {
            var n = try await conn.readBytesAsync(ref buffer[..])
            if n == 0 {
                break
            }
            got.addAll(buffer[0..n])
        }
        var answer = string.fromUtf8(got[..]) ?? "?"
        print($"probe: {answer[(answer.indexOf("\r\n\r\n") ?? 0) + 4..].trim()}".toString())
        this.life.stop()
        return Ok()
    }
}

async Result<HttpApp<Shop>, AppError> start(ref AppHost host) {
    var shop = new shared Shop { rate = atomic 40 }
    var app = HttpApp(host, share shop)
    app.listenUnix("rates.sock")
    app.fallback(new Price { shop = share shop })
    host.addBackground("rates", new Rates { shop = share shop })
    host.addBackground("probe", new Probe { life = host.lifetime.clone() })
    return Ok(app)
}

async Result<void, AppError> main(List<string> args) {
    return await HttpApp.runAsync(start, "SHOP", args)
}
```

```text
probe: the rate is 40
rates: the server has stopped, and the work ends
```

**The start.** `start` is called, the listeners are bound, the log says where they listen, the work starts, and
the program serves: a work that awaited `startedAsync`, as the probe above, connects at once. An error before
that, a listener that does not bind among them, ends the run with no work started.

**The end.** A signal, the token of `runAsync`, `stop()` and a work that failed stop the server first, as
[`HttpServer`](#httpserver) stops: it serves on for `drainDelay`, closes its listeners, and gives the requests
being served `shutdownTimeout`. Then the token of each work is cancelled, since a request still served may have
needed what a work holds, and each is waited for. Last the state of the program is let go of.

**One time holds the whole end.** The work is given what the server left of `drainDelay` and `shutdownTimeout`
together, and a second at least; a work that has not ended by then is named in the log, and the program ends
with 1 at once, as above. The host listens for `SIGTERM` and Ctrl-C when `app.server.stopOnSignals` is on, as it
is unless `start` sets it off, and a second signal ends the program at once.

## `IBackgroundService`

`public interface IBackgroundService : ISendable`: a [work in the background](#work-in-the-background).

| Signature | What it does |
|---|---|
| `async Result<void, AppError> runAsync(read this, read CancellationToken stopping)` | The work, run as a task of the host. `stopping` is cancelled when the program ends. An error given back, and a panic, stop the program, which ends with 1; `Ok` leaves it as it runs |

## `AppLifetime`

What a program keeps of its own life: `host.lifetime.clone()`, put in a field of a work in the background or of
the state. A clone is the same life.

| Signature | What it does |
|---|---|
| `void stop(read this)` | Begins the end of the program from inside, as a signal does. The code that called it goes on, and is stopped with the rest |
| `async Result<void, Cancelled> startedAsync(read this, read CancellationToken token = CancellationToken.None)` | Waits until the program serves: the listeners of a server are bound and the work in the background has been started. `Error(Cancelled)` when `token` is cancelled first |

A work that waits for the start gives its own `stopping`, and ends when the program stopped before it served:

```sg
struct Reindex : IBackgroundService {
    AppLifetime life

    public async Result<void, AppError> runAsync(read this, read CancellationToken stopping) {
        if await this.life.startedAsync(stopping) is Error(_) {
            return Ok()
        }
        print("the program serves: the index is built")
        this.life.stop()
        return Ok()
    }
}

async Result<void, AppError> start(ref AppHost host) {
    host.addBackground("reindex", new Reindex { life = host.lifetime.clone() })
    return Ok()
}

async Result<void, AppError> main(List<string> args) {
    return await AppHost.runAsync(start, "SEARCH", args)
}
```

```text
the program serves: the index is built
```

## `AppError`

`public open union AppError { Io(IoError error), Json(JsonError error), Settings(SettingsError error), Text(string text) }`:
the error of a program's start, of a part of `std` the start met, which `try` turns into it, what is wrong with
its [settings](#settings), or a text of the program's. It is written as the error it holds, so `main` that ends
with one says it. It is `open`: a `match` on it ends with `_`.

## Settings

`host.settingsAsync<T>()` reads the settings of a program into one struct of its own, any type that names
`IDecodable`, from four sources, each over the one before:

1. `settings.json` in the working folder;
2. `settings.{environment}.json` beside it, `settings.production.json` when nothing names the environment;
3. the environment: every variable under the name of the program, `SHOP__`;
4. the command line: every word `--path=value` before a lone `--`.

| The setting | In a file | In the environment | On the command line |
|---|---|---|---|
| A field of a struct inside another, `database.maxConnections` | `{ "database": { "maxConnections": 40 } }` | `SHOP__DATABASE__MAX_CONNECTIONS=40` | `--database.maxConnections=40` |
| An item of a list, `admins` | `{ "admins": ["ada", "bob"] }` | `SHOP__ADMINS__0=ada`, `SHOP__ADMINS__1=bob` | `--admins.0=ada`, `--admins.1=bob` |
| A key of a map, `limits` | `{ "limits": { "freeTier": 10 } }` | `SHOP__LIMITS__FREE_TIER=10` | `--limits.freeTier=10` |

**The names.** A file and the command line write the name of a field as the struct writes it, with `.` between
levels on the command line. The environment writes it in capitals, with `_` between its words and `__` after
the name of the program and between levels: `maxConnections` is `MAX_CONNECTIONS`, `http2Window` is
`HTTP2_WINDOW`. A key of a map is read back the other way, `FREE_TIER` as `freeTier`; a key that is not written
so is given in a file or on the command line. A word with no `=`, and every word after `--`, is the program's
own; `host.args` holds them all.

**One source over another.** A struct and a map are laid over one another member by member: a file gives
`database.url` and a variable `database.maxConnections`. A list a source gives takes the place of the whole
list of the sources before it, so `"admins": ["ada", "bob", "cy"]` in a file and `SHOP__ADMINS__0=zed` give
`["zed"]`; the items of the environment and the command line are numbered from 0 with none left out. A union
is an object with a member `type` that names its variant, as [JSON writes one](./json.md), and the last source
that names the variant takes the place of the whole value.

**What a value may be.** A value of a file keeps its kind of JSON, so `"port": "5432"` is not a number; a file
may hold comments (`//` and `/* */`) and a comma after the last item. A variable and a word of the command line
hold a text, read as the type of the field: a `bool` is `true` or `false`, a number is written as SG reads one,
an enum is the name of its variant, and a type with a text of its own reads it (`30s` for a `Duration`). An
empty text is `null` for a `T?`, `""` for a `string`, and an error for any other type.

**What must be set.** A field that is a `T?` or has a default may be left out of every source. Any other is an
error when no source sets it. A struct that names [`IValidatable`](./encoding.md#ivalidatable-and-checks) is checked once it is read, and
so is each struct inside it: one start tells every check that fails, whatever its depth. A time is a `Duration`,
written with its unit, `"30s"`: a number alone is told as `must be a time with its unit: "25s"`.
A name that is no setting is an error in every source, in a file as in the environment and on the command line,
so `SHOP__DATABSE__URL` stops the program at its start. The section `server` and the name `ENVIRONMENT` are the
framework's: the section holds [the settings of the server](#the-settings-of-the-server).

**Secrets.** A variable whose name ends in `_FILE` names a file, and the setting is the text of that file
without one line break at its end: `SHOP__DATABASE__PASSWORD_FILE=/run/secrets/db` sets `database.password`, as
Docker and Kubernetes hand secrets over. The setting given both ways is an error, as is a file that is not
there, is not text or holds more than 1 MiB. A field whose own name ends so, `logFile`, is set by its variable,
`SHOP__LOG_FILE`, as any other field is. A field of the type [`Secret`](#secret) is written as `***` wherever the
settings are written.

**The files.** Each of the two may be missing. Each holds one object, and one of more than 1 MiB is an error.
The environment chooses the second: `SHOP__ENVIRONMENT=development`, or `--environment=development`, reads
`settings.development.json`. A file does not name the environment. Its name is letters, digits, `-` and `_`:
any other, `../x`, ends the program at its start with
`command line --environment: the name of an environment is letters, digits, `-` and `_`: "production", "staging-2"`.

```sg
struct DatabaseSettings : IDecodable, IValidatable {
    string url
    Secret password
    int maxConnections = 10

    public void validate(read this, ref Checks check) {
        check.range("maxConnections", this.maxConnections, 1, 100)
    }
}

struct ShopSettings : IDecodable {
    DatabaseSettings database
    int pageSize = 20
    List<string> admins = List<string>()
    Duration? timeout = null
}

struct Shop {
    int pageSize
}

async Result<HttpApp<Shop>, AppError> start(ref AppHost host) {
    var settings = try await host.settingsAsync<ShopSettings>()
    print($"{settings.database.url} {settings.database.password} {settings.database.maxConnections}")
    print($"{settings.pageSize} {settings.admins} {settings.timeout ?? Duration.fromSeconds(5)}")
    var app = HttpApp(host, new shared Shop { pageSize = settings.pageSize })
    app.listenUnix("shop.sock")
    return Ok(app)
}

// The words a shell would give the program, and a token cancelled already, so that the example ends.
async Result<void, AppError> main() {
    var words = List<string> { "--database.url=postgres://db/shop", "--database.password=hunter2", "--admins.0=ada", "--admins.1=bob", "--timeout=30s" }
    var stop = CancellationSource()
    stop.cancel()
    return await HttpApp.runAsync(start, "SHOP", words, stop.token())
}
```

```text
postgres://db/shop *** 10
20 ["ada", "bob"] 30s
```

## The settings of the server

The section `server` of the same four sources sets the server without a new build: `"server": { ... }` in a
file, `SHOP__SERVER__LIMITS__MAX_BODY_BYTES=1000000` in the environment, `--server.limits.maxBodyBytes=1000000`
on the command line. `runAsync` reads it before it calls `start`, and `HttpApp(host, state)` begins `app.server`
from it: what `start` sets is over the settings field by field, and `start` reads what an operator set.

| Setting | What it sets |
|---|---|
| `urls` | The addresses the server listens at, `http://host:port` with `;` between two: `http://*:8080;http://localhost:9090` |
| `limits` | The limits of a connection, `app.server.connection`: every field of [`HttpOptions`](#httpoptions) under its name, `limits.maxBodyBytes`, and those of HTTP/2 under `limits.http2`, `limits.http2.maxStreams` |
| `shutdownTimeout` | The time the requests being served are given to end, `app.server.shutdownTimeout`, and the [work in the background](#beside-a-server) what they left of it |
| `drainDelay` | The time the server goes on serving after it is told to stop, `app.server.drainDelay` |
| `maxConnections` | The most connections open at once, `app.server.maxConnections` |
| `proxies` | The proxies whose forwarded headers [`useForwardedHeaders`](#the-links-in-front) takes, addresses and networks with `;` between two: `10.0.0.0/8;192.168.1.5` |
| `hosts` | The hosts [`useHostFiltering`](#the-links-in-front) takes requests for, with `;` between two, as ASP.NET Core's `AllowedHosts`: `shop.example;*.shop.example`, `*` for every one |
| `allowNetworks`, `denyNetworks` | The networks whose clients [`useNetworkFiltering`](#once-the-endpoint-is-found) takes and refuses, as `proxies` is written |
| `httpsPort` | The port of HTTPS [`useHttpsRedirection`](#once-the-endpoint-is-found) sends to, as ASP.NET Core's `https_port`: `443` behind a proxy |

A setting no source gives, or one that is `null`, leaves the option as [`HttpServerOptions`](#httpserveroptions)
writes it. `stopOnSignals` and `compressAnswers` are set by the program alone.

**Times.** A time is written with its unit, as a `Duration` is: `"25s"`, `"500ms"`,
`SHOP__SERVER__SHUTDOWN_TIMEOUT=25s`. A number with no unit is an error, `must be a time with its unit: "25s"`. The options hold a time in
milliseconds: a part of a millisecond counts as a whole one, and a time is `2073600s` (24 days) at most.

**The addresses.** The host of an address is a name, an address of IPv4, one of IPv6 between `[` and `]`, or
`*` for every address of the machine; the port is written, 0 for one the system chooses, and nothing comes
after it. An address of `https://` is an error: the settings hold no certificate, so `start` asks for that
listener itself, `app.listen(address, options)`. Once `start` asks for a listener, `urls` is not used, and the
log says so in a warning. With neither, the server listens at `localhost:8080`.

**Errors.** A name that is no setting, a value its field does not read and a limit out of its range end the
program before `start` runs, each on a line that says where the value came from, as a
[`SettingsError`](#settingserror) writes them:

```text
error: settings.json: $.server.shutdownTimeout: must be a time with its unit: "25s" (line 4, column 28)
    environment SHOP__SERVER__LIMITS__HEAD_TIMEOUT: must be a time with its unit: "25s"
    settings.json: $.server.compressAnswers: is no setting (line 5, column 28)
```

A limit out of its range is told with every other of the section, of the server, of a connection and of
HTTP/2, at one start:

```text
error: environment SHOP__SERVER__LIMITS__HTTP2__MAX_STREAMS: must be at least 1
    environment SHOP__SERVER__LIMITS__MAX_HEADERS: must be at least 1
    command line --server.limits.idleTimeout: must be at most 2073600s, 24 days
    command line --server.maxConnections: must be at least 1
```

```sg
struct Shop {
    int count
}

async Result<HttpApp<Shop>, AppError> start(ref AppHost host) {
    var app = HttpApp(host, new shared Shop { count = 0 })
    // What the settings gave, and what the program sets over them.
    print($"{app.server.connection.maxBodyBytes} {app.server.connection.headTimeout} {app.server.shutdownTimeout}")
    app.server.shutdownTimeout = 5000
    print($"{app.server.shutdownTimeout}")
    app.listenUnix("shop.sock")
    return Ok(app)
}

// The words a shell would give the program, and a token cancelled already, so that the example ends.
async Result<void, AppError> main() {
    var words = List<string> { "--server.limits.maxBodyBytes=1000000", "--server.limits.headTimeout=10s", "--server.shutdownTimeout=2s" }
    var stop = CancellationSource()
    stop.cancel()
    return await HttpApp.runAsync(start, "SHOP", words, stop.token())
}
```

```text
1000000 10000 2000
5000
```

## `SettingsError`

What is wrong with the settings of a program: every error, in the order they were found, each a line that says
where the value came from and what it must be, and never the value. A value of a file is named by its file, its
path, its line and its column; a variable and a word of the command line by their names; and a field no source
sets by its path alone. It is written as its lines, one after another, so a `main` that ends with it writes
them on the standard error and the program ends with 1 before it listens.

| Field | What it is |
|---|---|
| `List<string> lines` | The errors, each on a line of its own; read-only |

```sg panic
struct DatabaseSettings : IDecodable {
    string url
    Secret password
}

struct ShopSettings : IDecodable {
    DatabaseSettings database
    int pageSize = 20
    List<string> admins = List<string>()
}

struct Shop {
    int pageSize
}

async Result<HttpApp<Shop>, AppError> start(ref AppHost host) {
    var settings = try await host.settingsAsync<ShopSettings>()
    return Ok(HttpApp(host, new shared Shop { pageSize = settings.pageSize }))
}

async Result<void, AppError> main() {
    var words = List<string> { "--database.url=postgres://db/shop", "--pageSize=many", "--admins.0=ada", "--admins.2=cy", "--pagesize=50" }
    return await HttpApp.runAsync(start, "SHOP", words)
}
```

```text
error: $.database.password: is missing
    command line --pageSize: must be a whole number
    command line --admins.2: the item 1 is not set
    command line --pagesize: is no setting
```

The same errors of a file and of the environment:

```text
settings.json: $.pageSize: must be a whole number (line 4, column 17)
environment SHOP__PAGE_SIZE: must be a whole number
environment SHOP__DATABASE__PASSWORD_FILE: its file cannot be read: not found
environment SHOP__DATABSE__URL: is no setting
```

## `Secret`

A text the program keeps hidden: a password, a key of an API, an address of a database with its password in it.
It is read from a text, as the settings of a program read one, and is written as `***` wherever it is written,
in a text, in the log, in JSON. Its bytes lie in one place, which it takes with it when it moves, and are written
over with zeros where it ends. It is neither copied nor compared: a copy would be a second place its bytes lie
in, and `==` would take a time that tells where two of them differ. A text it was made from is the program's
own, and stays where it was.

| Signature | What it does |
|---|---|
| `Secret Secret(read string text)` | A secret of a copy of `text` |
| `read string reveal(read this)` | The text, lent to the call that needs it, with no copy |
| `bool isEmpty(read this)` | Whether it holds no text |

```sg
struct Database : IDecodable, IEncodable {
    string host
    Secret password
}

void main() {
    match Json.decode<Database>("{\"host\": \"db.local\", \"password\": \"hunter2\"}") {
        Ok(db) => {
            print($"{db.password}")
            print(Json.encode(db) ?? "")
            print(db.password.reveal().length())
        }
        Error(e) => print(e)
    }
}
```

```text
***
{"host":"db.local","password":"***"}
7
```

## `IEndpoint`

`public interface IEndpoint : ISendable { async Result<void, HttpError> handleAsync(read this, ref HttpContext ctx)
}`: what answers a request. It is shared by every connection's task, so it is lent `read`, and what it changes
is `atomic` or `locked`; it reaches the state of the program through a `share` of it, given when it is made.

## `HttpError`

`public open union HttpError { Problem(Problem problem), Json(JsonError error), Io(IoError error), Header(HttpHeaderError error), Values(List<HttpValueError> errors), Form(List<HttpValueError> errors), Cancelled(Cancelled cause), Challenge, Forbid }`:
the error of an endpoint or a link. `try` turns a `JsonError`, an `IoError`, an
[`HttpHeaderError`](#httpheadererror) and a `Cancelled` into it, so an endpoint writes `try ctx.response.headers.set(name, value)`
and `try await Task.delay(ms, ctx.aborted)`.
It is `open`: a `match` on it ends with `_`.

The application answers it, when no answer has begun, as a problem of RFC 9457: `application/problem+json`, or
one line of text, its `title` and its `detail`, to a client whose `Accept` takes neither
`application/problem+json`, `application/json` nor `*/*`. A client that sends no `Accept` is answered JSON.

| The error | The answer |
|---|---|
| A [`Problem`](#problem) | As it says |
| A `Json` of a body that is not JSON, or is cut short | 400 |
| A `Json` of a body longer than its reader takes, `TooLong` or `TooLarge` | 413 |
| A `Json` of a body that is JSON whose values are not taken, a check of [`IValidatable`](./encoding.md#ivalidatable-and-checks) that failed among them | 422, of the type [`https://sg-lang.org/problems/invalid-request`](../problems/invalid-request.md), with `errors` |
| `Values`, the values of the route or the query that an [endpoint of a function](#endpoints-of-a-function) does not take | 400, of the type [`https://sg-lang.org/problems/invalid-request`](../problems/invalid-request.md), with `errors`, each placed by `parameter` |
| `Form`, the values of a form that the body of an [endpoint](#endpoints-of-a-body) does not take | 422, of the type [`https://sg-lang.org/problems/invalid-request`](../problems/invalid-request.md), with `errors`, each placed by `pointer`, `#/count` |
| A `Header` of a redirect that was not taken, `InvalidRedirect` | 400: where a redirect leads is most often what a client asked for (`?next=`) |
| An `Io`, a `Json` of writing, a `Header` of a header or a cookie that was not taken, or any other | 500, its error written in the log with the trace; in the environment `development` its `detail` is the text of the error. Where the error was given back is not said: a `Result` does not carry it |
| An `Io` of a client that has gone, or of a connection a limit closed | Nothing: the server counts it |
| A `Cancelled`, or an `Io` or a `Json` of reading that is `Cancelled`, once the [time of the request](#the-time-of-a-request) ran out | 504; another `Cancelled` is a 500, or nothing when the client has gone |
| `Challenge`, a request that needs a user it does not have | As the [scheme](#who-sends-a-request) of the request asks for credentials: 401 with `www-authenticate`, or a redirect to a page of login; 401 with no link of authentication |
| `Forbid`, a user that may not do what it asks | As the scheme of the request refuses it, 403; 403 with no link of authentication |

```json
{
  "type": "https://sg-lang.org/problems/invalid-request",
  "title": "The request has values that are not taken.",
  "status": 422,
  "detail": "The body does not read as the type the endpoint asks for.",
  "instance": "/orders",
  "traceId": "4bf92f3577b34da6a3ce929d0e0e4736",
  "errors": [
    { "pointer": "#/lines/1/price", "code": "wrongKind", "detail": "must be a number" }
  ]
}
```

Every answer has `type`, `title`, `status` and `instance`, the path of the request without its query, which may
hold a token, and `traceId`, the [trace](#traceid) of the request; `detail` when there is more to say, then the
members the program [added](#problem). Each item of `errors` is a value the body sent that is not taken: its
`pointer`, a JSON Pointer in the names the client sent; its `code`, the [`DecodeError`](./encoding.md#decodeerror) in
camelCase (`wrongKind`, `missing`, `outOfRange`, `unknownMember`) or the code a check gave; and its `detail`,
what is wrong in English. No value the request sent is written back. A form or a body of parts the server
refuses, and a body past `maxBodyBytes`, are answered by the server itself, a line of text, before the endpoint
is given an error.

Once an answer has begun, the connection is cut. The [shapers](#iproblemshaper) run on every problem before it is
written.

| Signature | What it does |
|---|---|
| `HttpError HttpError.status(int status)` | An answer of `status` and its words, `HttpError.status(404)`; a panic for a status that is not from 400 to 599 |
| `HttpError HttpError.problem(int status, read string title, read string detail)` | An answer of `status` with the program's words; never write back what the request sent |

## `Problem`

An answer a program chose for an error, written as a problem of RFC 9457. A program makes one with
`Problem.create`, adds what more it has to say, and gives it back:

```sg
struct Money : IEncodable {
    long cents
    string currency
}

HttpError tooLow(long cents) {
    var problem = Problem.create(409, "Not enough", "the balance is too low")
    problem.type = "https://example.com/problems/balance"
    problem.add("balance", Money { cents = cents, currency = "EUR" })
    return HttpError.Problem(problem)
}

void main() {
    match tooLow(3050) {
        Problem(p) => print($"{p.status} {p.title}, {p.type}")
        _ => {}
    }
}
```

It prints:

```text
409 Not enough, https://example.com/problems/balance
```

and the client is answered
`{"type":"https://example.com/problems/balance","title":"Not enough","status":409,"detail":"the balance is too low","instance":"/pay","balance":{"cents":3050,"currency":"EUR"},"traceId":"..."}`.

| Field | What it is |
|---|---|
| `int status` | From 400 to 599 |
| `string title` | The words of the status, `Not Found`, or the program's |
| `string detail` | What more the client is told; nothing when empty |
| `string type` | An address that names the kind of problem; `about:blank`, which says no more than the status, unless the program names its own |
| `string instance` | The path of the request, which the application sets before the shapers run |

| Signature | What it does |
|---|---|
| `Problem Problem.create(int status, read string title, read string detail = "")` | A problem of `status` with the program's words; a panic for a status that is not from 400 to 599 |
| `void add<T>(ref this, read string name, read T value) where T : IEncodable` | Adds a member of the program's own, written as JSON writes `value`, after those of RFC 9457; a name added again has its value replaced. A panic for a name the application writes (`type`, `title`, `status`, `detail`, `instance`, `traceId`, `errors`) and for a value JSON cannot write |
| `Problem clone(read this)` | The same problem, its members copied |

## `IProblemShaper`

`public interface IProblemShaper : ISendable { void shape(read this, ref Problem problem, read HttpContext ctx,
read HttpError error) }`: what changes every problem before it is written, given with `app.shapeProblems(...)`
and run in the order given, as ASP.NET Core's `CustomizeProblemDetails`. It adds members, the version of the
API or a code of the program's, or sets the status and the `type` from the error it is given. `traceId` and
`errors` are written after it, so it cannot take them out; a status it sets outside 400 to 599 is a panic.

```sg nocheck
struct Versioned : IProblemShaper {
    public void shape(read this, ref Problem problem, read HttpContext ctx, read HttpError error) {
        problem.add("version", "2")
    }
}
```

## `HttpServer`

A server is made of an application and its options, listens at one address or more, and runs until its token is
cancelled or the program is told to stop by `SIGTERM` or Ctrl-C. Each connection is a task of its own, which keeps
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
| `async void serveConnectionAsync<S>(read this, S stream, ListenOptions options = ListenOptions {})`, `where S : IStream` | Serves a connection the program took itself, a stream in memory or a socket of a kind SG does not have, with the limits and the stop of the server's own, as a listener with `options` serves one: its name, TLS, its versions of HTTP, the [PROXY protocol](#before-http-the-proxy-protocol-and-the-links-of-a-connection), its links and the log of its bytes; ends when the connection ends. It is not counted against `maxConnections`; a panic for options of TLS that `listen` would refuse |
| `long connectionLimit(read this)` | How many connections the listeners keep open at once |
| `long refusedConnections(read this)` | How many connections were closed as they came, the limit reached |
| `long abortedRequests(read this)` | How many requests were left unanswered because their client went |
| `long abusiveConnections(read this)` | How many connections of [HTTP/2](#http2) a bound against an attack ended |

The listeners keep as many connections open at once as the process may open files, less 64 for its own files,
its log and its connections to databases: the server raises the soft limit of open files to the hard one when it is
made, as Go does for every program (on macOS to `kern.maxfilesperproc` at most, past which the system refuses).
Windows has no such limit on sockets, and keeps 16384. `maxConnections` sets a number, held to what the system
allows when it is more. Past the limit a connection is taken and closed at once, so that its client hears no and
can try elsewhere instead of waiting in the listener's queue, and it is counted.

When it is told to stop, the server cancels `ctx.stopping` and goes on taking and serving for `drainDelay`, for a
balancer to send it no more; then its listeners close, a connection that waits for a request is closed at once,
and a request being served ends as it would, its answer saying `connection: close`. After `shutdownTimeout` the
token `ctx.aborted` of each request left is cancelled, and a second later what is still open is let go: each of
its waits ends with `Cancelled`. A second signal ends the program.

When a client goes while its request is served, closing the connection, or only its sending half, or breaking it
off, `ctx.aborted` is cancelled within milliseconds: a program gives it to every call it makes for the request (a
query, a call of another service, `Task.delay(ms, ctx.aborted)`), and each ends at its next wait with `Cancelled`,
letting go of what it held. The server sees the close of a listener's connection as it happens, also behind the
bytes of a next request; for a stream given to `serveConnectionAsync`, a read or a write that fails tells it. A
request whose client went is not answered: the answer's calls write nothing and give `Cancelled`, an application
that returns `Ok` is answered nothing, the connection closes, and the request is counted in `abortedRequests()`. A
limit that closes the connection (a body too slow or too large, an answer not taken in) cancels `ctx.aborted` too,
and is not counted.

An application that returns `Ok` with no answer is answered 200 with no body, with the headers and the cookies it
set, or the status of its [redirect](#redirects), unless a limit closed the connection (a body too slow, answered 408), and one that began an answer and did
not end it has it ended. An error it gives back before an answer is begun is answered 500, with nothing of the error
in the answer, and written in the [log](./log.md) at `Error`, with nothing of the request; once an answer is begun,
the connection is cut where it stands, so that the client does not take half an answer for a whole one. A panic
ends the task of its connection alone: the request is answered 500 with `connection: close` when no answer was
begun, as the task unwinds, and the other connections are served on; the program then ends with 1, as it does
after any task of a group panicked.

## `HttpServerOptions`

In a program run by [`HttpApp.runAsync`](#httpapp), an operator sets the limits of a connection, the two times and
`maxConnections` through [the settings of the server](#the-settings-of-the-server).

| Field | Default | What it is |
|---|---|---|
| `HttpOptions connection` | the defaults | The limits of each connection, those of [`HttpOptions`](#httpoptions) |
| `int drainDelay` | 0 | Milliseconds the server goes on taking and serving once told to stop |
| `int shutdownTimeout` | 25000 | Milliseconds the requests being served are given to end once the listeners close |
| `bool stopOnSignals` | `true` | Whether `SIGTERM` and Ctrl-C stop it, as well as its token |
| `long? maxConnections` | `null` | The most connections the listeners keep open at once; `null` for what the system allows |
| `bool compressAnswers` | `false` | Compresses an answer of text in gzip or deflate for a client that takes one: [compressed answers](#compressed-answers). An [`HttpApp`](#httpapp) compresses by its [link](#compression-of-answers) instead, and ends the run before it serves when this is set |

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
within 10 seconds and cancelled when the server stops, and the time of its head is counted after it. Options with
no certificate are `InvalidInput` from `listen`. The protocols of ALPN are those `protocols` allows when the options name none, `h2` before
`http/1.1`, so that a client that offers both speaks [HTTP/2](#http2); a client that offers protocols and none of
them is refused, and options that name a protocol of HTTP `protocols` leaves out are `InvalidInput` from `listen`. A
client that speaks HTTP to the port is sent an alert. The
application reads what was agreed from `ctx.connection.tls()`, and the server ends each connection with its
`CloseNotify`. Over HTTPS, `compressAnswers` compresses only an answer whose application called
`allowCompression()` ([compressed answers](#compressed-answers)).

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
    var certificate = match await TlsCertificate.fromPemFilesAsync("chain.pem", "key.pem") {
        Ok(loaded) => loaded
        Error(e) => {
            print($"the certificate: {e}")
            return Ok()
        }
    }
    var server = HttpServer(Hello {})
    try server.listen(":8443", ListenOptions { tls = TlsServerOptions { certificates = List<TlsCertificate> { certificate } } })
    try server.listen(":8080")
    return await server.runAsync(CancellationToken.None)
}
```

Given `chain.pem` and `key.pem` for `localhost`, `curl https://localhost:8443/` reads
`hello over Tls13, the name localhost`, and `curl http://localhost:8080/` reads `hello over plain HTTP`.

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
`HttpContext`, and its limits, its forms, compression, its errors and its panics go as they go over HTTP/1.1. The
streams of a connection are answered at once, those with something to write taking turns: there is no order of
priority, and the header `priority` and the frame `PRIORITY` are read and passed over. A body comes within windows
that follow the reading: a connection may send `connectionWindow` bytes the program has not read, a stream
`streamWindow`, and each is opened again as the program reads. An answer is sent no faster than the client's
windows let it; one whose window stays shut is held to `minAnswerRate`, then its stream is reset.

`ctx.response.trailers` go after the body of any answer over HTTP/2, as gRPC sends its status; over HTTP/1.1 only
in an answer in chunks to a request that said `te: trailers`. `ctx.response.supportsTrailers()` tells which.

Each bound against what an attacker sends ends the connection with `ENHANCE_YOUR_CALM`, and is counted in
`ctx.server.abusiveConnections()`; the bounds are fixed, the sizes in [`Http2Options`](#http2options):

| Attack | Bound |
|---|---|
| Streams at once | `maxStreams`; more are refused (`REFUSED_STREAM`), and a stream reset counts until its request ends |
| Streams opened and reset (Rapid Reset) | More resets in 10 s than `maxStreams` and 2 for each answer sent whole |
| Headers continued without end (`CONTINUATION`) | `maxHeadBytes` and 1 KB, checked at each frame; the headers decoded are held to `maxHeadBytes` and `maxHeaders` |
| Frames that bring no request (`PING`, `SETTINGS`, `WINDOW_UPDATE`, empty `DATA`, `PRIORITY`) | More than 1,000 in 10 s, and more than the requests |

When the server stops it sends a `GOAWAY` that takes no new stream and a `PING` behind it, then, once the `PING`
comes back or a second has passed, a `GOAWAY` that names the last stream it answers; the streams up to it are
answered within `shutdownTimeout`. A connection with no stream open is closed after `idleTimeout`.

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
| `CancellationToken aborted` | A field: cancelled when the connection closes, its client gone, `abort` called or the stop's time run out |
| `void abort(ref this)` | Closes the connection; its requests being served see `ctx.aborted` cancelled |

## `ConnectionNext`

| Signature | What it does |
|---|---|
| `async Result<void, IoError> runAsync(read this, ref ConnectionContext conn)` | Runs the next link, or serves the connection after the last; returns when the connection ends |

## `IHttpApplication`

`public interface IHttpApplication : ISendable { async Result<void, IoError> handleAsync(read this, ref HttpContext
ctx) }`: what a server serves. It is given each request with its answer, and answers it through `ctx.response`.

## `HttpContext`

A request and its answer, with the connection and two tokens. Its parts are fields, so a program reads the request
and writes the answer at once; a program does not make one, the server gives it.

| Field | What it is |
|---|---|
| `HttpServerRequest request` | The request, where it lies in the block of the connection |
| `HttpServerResponse response` | The answer |
| `HttpConnectionInfo connection` | The connection the request came on |
| `HttpServerCounters server` | What the server counts, as [`HttpServer`](#httpserver) gives it: an application answers its own `/stats` with it |
| `CancellationToken aborted` | Cancelled when the request is not to be served any longer: its client went, a limit closed the connection, the server stopped and its time ran out, or the [time of the request](#the-time-of-a-request) ran out |
| `CancellationToken stopping` | Cancelled when the server begins to stop: an answer that goes on for as long as its client stays ends then |
| `TraceId traceId` | The [trace](#traceid) of the request: the client's `traceparent` when it is in the form of version `00`, else a new one |
| `shared Endpoint? endpoint` | The [endpoint](#what-a-route-says-of-itself) the routes of `HttpApp` found for the request, and what its route says of itself; `null` before they look, and for a request no route takes |
| `ApiVersion? apiVersion` | The [version of the API](#versions-of-an-api) the request asked for, when the route found serves versions; `null` before the routes look, and for a route of no versions |
| `Links links` | The [links](#links-made-from-a-route) to the routes of `HttpApp`: `ctx.links.path(getOrder, OrderKey { id = 7 })` |
| `Items items` | [What the request carries](#the-items-of-a-request) from one part of the program to another, each value under a key: empty when the request comes, let go when it has been served |
| `User? user` | [Who sends the request](#who-sends-a-request), as the scheme of the link of authentication found it or `signInAsync` set it; `null` for a request of no user, and before the link runs. A link of the program's own may set it |

| Signature | What it does |
|---|---|
| `async Result<void, HttpError> signInAsync(ref this, User user)` | Signs `user` in through the [scheme](#who-sends-a-request) of the request, which keeps it for the client's next requests, and makes it the request's user; a panic before the link of authentication has run, and through a scheme that keeps no login |
| `async Result<void, HttpError> signOutAsync(ref this)` | Signs the user of the client out through the scheme of the request, which lets go of what keeps it; the request is of no user from here on. A panic as `signInAsync` says |
| `void abort(ref this)` | Cuts the connection on purpose, for a client that sends what the program will not read on: `aborted` is cancelled, nothing more is read or sent, and the request is not answered; an answer begun is cut. Over HTTP/1.1 the connection closes once the application returns; over HTTP/2 its stream alone is reset at once, with `INTERNAL_ERROR`. Not counted in `abortedRequests()` |

## `HttpServerRequest`

As [`HttpRequest`](#httprequest): `method()`, `target()`, `minorVersion()`, `header(name)`,
`headerCount()`, `headerName(i)`, `headerValue(i)`, `hasBody()`, read where they lie; and:

| Signature | What it does |
|---|---|
| `read string host(read this)` | The host the request is for, with its port when it has one, as written: that of the target when it is a whole URL, of `:authority` over HTTP/2, else of `Host`; empty for HTTP/1.0 without one. A proxy's, once [`useForwardedHeaders`](#the-links-in-front) has taken it |
| `read string scheme(read this)` | `https` over TLS, else `http`; a proxy's, once `useForwardedHeaders` has taken it |
| `bool preconditionFails(read this, read string etag, DateTime? modified = null)` | Whether a [condition](#conditional-requests) of the request, `if-match`, `if-unmodified-since` or `if-none-match`, fails for the resource as it is now, of the tag `etag` (`"7"` or `W/"7"`, empty for none) and changed at `modified` (`null` for no date): what an endpoint that changes a resource asks before it does, and answers 412 when it does. Of a `GET` or a `HEAD`, a condition that would be answered 304 does not fail: the server answers 304 itself once the answer has the tag |
| `read string pathBase(read this)` | The part of the path the [links in front](#the-links-in-front) took off it, a proxy's prefix and then what `usePathBase` took, as the request wrote it, decoded; empty when none was |
| `read string? contentType(read this)` | The type of the body as its `content-type` says it, parameters included; `null` with none |
| `long? contentLength(read this)` | The length of the body as its `content-length` says it; `null` with none, as for a body in chunks |
| `bool accepts(read this, read string mediaType)` | Whether the request's `Accept` takes `mediaType`: with no `Accept`, every type; else the range that names it most nearly decides (`type/sub`, then `type/*`, then `*/*`), and a weight of 0 refuses it. Parameters of a range other than `q` are not looked at |
| `yield HttpWeighed weighed(read this, read string name)` | The items of the lists of every header named `name` (`accept-language`), in the order written, each with its [weight](#httpweighed); an item whose weight does not read is left out. Nothing is sorted or kept |
| `int majorVersion(read this)` | 2 for a stream of [HTTP/2](#http2), 1 otherwise; `minorVersion()` is 0 over HTTP/2 |
| `read string path(read this)` | The path, its escapes decoded but `%2F`, which stays, so that a decoded `/` never makes two segments of one; as written when it decodes to what is not UTF-8; `/` for a whole URL with no path, empty for `*` |
| `string? query(read this, read string name)` | The value of the first `name=value` of the query with that name, both decoded, `+` a space; `null` when there is none. A name is found whatever the case of its letters of ASCII, as ASP.NET Core finds it: `query("page")` reads `?Page=2` |
| `yield string queryAll(read this, read string name)` | Every value of the query with that name, decoded, in the order written: `for tag in ctx.request.queryAll("tag")` gives `a`, then `b c`, of `?tag=a&page=2&tag=b%20c`. A pair with no `=` has an empty value |
| `string? routeValue(read this, read string name)` | The value of the [route's](#routes) `{name}`: the segment of the path it took, its escapes decoded (`%2F` a `/`), or for `{*name}` the rest of the path; as written when what it decodes to is not UTF-8. A name is found whatever the case of its letters of ASCII; `null` when no route took the request or its route has no value of that name |
| `string? cookie(read this, read string name)` | The value of the [cookie](#cookies) with that name, its escapes decoded (`%41` an `A`; a `+` stays); `null` when there is none. A name is found whatever the case of its letters of ASCII, and of several of one name the last is taken, as ASP.NET Core reads them |
| `HttpBodyReader bodyReader(ref this)` | The body as a stream, lent from the request, of any length up to its limit: the one way a body is read, as in Kestrel. A program that wants the whole body reads it into a list of its own |
| `async Result<T, JsonError> readJsonAsync<T>(ref this, JsonOptions options = JsonOptions {}) where T : IDecodable, ISendable` | Reads the body as the JSON of one `T`, through `Json.decodeFromAsync` over `bodyReader()`, so that only the value is held, `options.maxBytes` (1 MiB unless said) bounding it. An error of the stream is `JsonErrorKind.Read`, and closes the connection as a read of `bodyReader()` does; a text that is not JSON, or not a `T`, is the error `Json.decodeBytes` gives, for the program to answer. The type the request says is not looked at |
| `void setMaxBodyBytes(ref this, long? bytes)` | Sets the most bytes of this request's body in place of `maxBodyBytes`, as an endpoint that takes uploads does; `null` for no limit, the rate still held. A panic once the body is read |
| `async Result<bool, IoError> receiveFormAsync(ref this, HttpFormOptions options = HttpFormOptions {})` | Reads the body as a form of `application/x-www-form-urlencoded`, as a stream into a block of the form's own, `maxTextBytes` at most, and decodes it there: `true` when it is read; `false` when it was answered 415 (another type, or a charset other than UTF-8), 413 (past the body's limit or one of `options`) or 400 (a name or a value that is not UTF-8, or chunks that break HTTP), or the client went or a rate ran out, each of which closes the connection and cancels `ctx.aborted`. A request without a body or a type has an empty form; a type it gives must be a form's without a body too. A panic once a part of the body was read as a stream |
| `HttpForm form(read this)` | The form `receiveFormAsync` read, lent from the request; a panic before |
| `HttpMultipartReader multipartReader(ref this, HttpFormOptions options = HttpFormOptions {})` | The body as `multipart/form-data`, a stream of parts lent from the request; a panic once the body was read as a form |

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
`ConnectionReset`. Each closes the connection and cancels `ctx.aborted`, and the answer then writes nothing. A
body in gzip or deflate is given opened to a route of `HttpApp` that [takes it](#bodies-sent-compressed), what it
opens to held to the same limit; one that does not open gives `InvalidData` and 400. The
first read sends `100 Continue` when the client waits for it and no answer has begun; a body whose `content-length`
is past the limit is answered 413 instead, before the client sends it, as Kestrel answers it. What a request did not read
of its body is read and let go of before the next request on the connection, held to the rate; a body with no limit
is let go of part by part, as it comes, not gathered in memory. When the connection closes after the answer instead,
its sending side is closed first, so that the client reads the end of the answer, and what comes of the body is read
and let go of until the client stops for 100 ms (2 s and 1 MB at most), so that the reset of a socket closed on
bytes not read does not take the answer from the client. The head stays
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
token = None)` reads bytes of the body into `buffer`, at least one while there are more, and 0 at its end.
`ctx.request.bodyReader()` gives one, lent from the request.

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
| `string? safeFileName(read this)` | The name of the file made a name of one file that [`Path.joinInside`](./files.md) takes on Linux, macOS and Windows: what follows its last `/` or `\`; a control character, a character that turns text around (U+202E, U+2066) and `<>:"\|?*` each made `_`; the dots and spaces at its end taken away; a `.` at its start made `_`; a `_` before the name of a device of Windows (`CON`, `nul.txt`, `COM¹`); at most 255 bytes. `null` when it is not a file, or no name is left (`..`) |
| `read string? contentType(read this)` | The type the client gave the part; `null` without one |
| `read byte[]? header(read this, read string name)` | The value of the part's first header of this name, in any case |
| `async Result<nint, IoError> readBytesAsync(ref this, ref byte[] buffer, read CancellationToken token = None)` | Bytes of the part's body: at least one while there are more, 0 at its end, and before the first part and after the last |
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
| `beginAsync(ref this, int status, read string contentType, long? length = null)`, `writeAsync(ref this, read byte[] part)`, `endAsync(ref this)`, `flushAsync(ref this)` | An answer in parts, as `HttpConnection` writes one. Under the [filters](#ianswerfilter) of an application's links, each goes through them, and `respondAsync` is a begin, a part and an end |
| `bool hasStarted(read this)` | Whether the answer has begun, so that its status and headers are set |
| `HttpEvents events(ref this) from this` | The writer of a [stream of events](#a-stream-of-events), lent from the answer, which begins with its first event and is never compressed; a panic once the answer has begun |
| `Result<void, HttpHeaderError> appendCookie(ref this, read string name, read string value, read CookieOptions options = CookieOptions {})` | A [cookie](#cookies) of the answer, a `set-cookie` of its own, as [`CookieOptions`](#cookieoptions) say; the value is escaped, so any text is taken. `InvalidCookie`, and nothing set, when the name is not a token or the path or the domain holds a `;` or a control |
| `Result<void, HttpHeaderError> deleteCookie(ref this, read string name, read CookieOptions options = CookieOptions {})` | Takes a cookie away from the client: it is sent empty with a time in the past, and the path and the domain of `options`, which are those it was set with; a `set-cookie` this answer already had for it is taken out |
| `Result<void, HttpHeaderError> redirect(ref this, read string path, int status = 302)` | [Sends the client](#redirects) to a path of this site: `location` is set, and the answer goes when the application returns. `InvalidRedirect` for what is not one `/` that neither a `/` nor a `\` follows, or holds a control |
| `Result<void, HttpHeaderError> redirectAway(ref this, read string url, int status = 302)` | Sends the client to another site: an address of `http` or `https` with its host, as [`Url.parse`](#url) reads it, else `InvalidRedirect` |
| `void closeAfterAnswer(ref this)` | Closes the connection once the request is answered |
| `HttpHeaders trailers` | The trailers of the answer, a public field, sent after its body when `supportsTrailers()` and dropped otherwise; `content-length`, `transfer-encoding` and `connection` are `InvalidInput` as the answer ends |
| `bool supportsTrailers(read this)` | Whether `trailers` are sent: over [HTTP/2](#http2) always, over HTTP/1.1 when the request said `te: trailers` and the answer goes in chunks, begun without a length |
| `void allowCompression(ref this)` | Lets this answer be compressed over HTTPS, before it begins, when `compressAnswers` or [the link of compression](#compression-of-answers) says so: for an answer that holds no secret beside text the client sent. Over HTTP it changes nothing |

The calls take no token: the limits of the connection and the stop of the server hold them. Once the client has
gone or a limit has closed the connection they write nothing and give `Cancelled`; a request the stop's time ran out
for may still be answered in the second it is given.

## Cookies

A cookie is read from the request by its name and set on the answer with a name, a value and
[`CookieOptions`](#cookieoptions), as in ASP.NET Core. The value is escaped as it is written and decoded as it is
read, so it is any text: a token, a number, a name with a space or a `;`.

```sg nocheck
async Result<void, HttpError> handleAsync(read this, ref HttpContext ctx) {
    // cookie: theme=dark; session=abc123
    var session = ctx.request.cookie("session") ?? return Error(HttpError.status(401))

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
with, or the browser keeps it. An endpoint that sets a cookie and returns with no answer of its own is answered
200 with it.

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
async Result<void, HttpError> handleAsync(read this, ref HttpContext ctx) {
    // GET /login?next=/orders/7
    var next = ctx.request.query("next") ?? "/"
    try ctx.response.redirect(next)          // 302, location: /orders/7
    return Ok()
}
```

Where a client asks to be sent is not trusted: `//evil.example`, `/\evil.example`, `https://evil.example` and
`orders` are `HttpHeaderError.InvalidRedirect`, and nothing is set. `try` gives the error back, and the
application answers 400. A program that would rather send the client to its first page looks at the error:

```sg nocheck
if ctx.response.redirect(next) is Error(_) {
    try ctx.response.redirect("/")
}
```

The status is 302 unless said: 301 and 308 for a path that has moved for good, 303 to have the client ask with
`GET` after a form, 307 and 308 to have it ask again with the same method. Another status is a panic, and so is a
redirect once the answer has begun: it is said before `respondAsync` or `beginAsync`, and in their place.

```sg nocheck
try ctx.response.redirect("/orders/7", 303)
try ctx.response.redirectAway("https://id.example/authorize?client=shop")
```

## The items of a request

`ctx.items` is where one part of a program leaves a value for the parts that serve the same request after it, as
ASP.NET Core's `HttpContext.Items`: a link of the chain finds the tenant of the request and keeps it, and the
endpoint reads it without knowing which link found it. It is an [`Items`](./collections.md#items): values of any
types, each under a key, read back by the key and the type.

```sg nocheck
struct Tenant {
    long id
    string name
}

struct Tenants : IMiddleware {
    public async Result<void, HttpError> invokeAsync(read this, ref HttpContext ctx, read Next next) {
        var named = ctx.request.query("tenant")
        if named is not null {
            ctx.items.set("tenant", Tenant { id = named.length(), name = named })
        }
        return await next.runAsync(ref ctx)
    }
}

struct Orders : IEndpoint {
    public async Result<void, HttpError> handleAsync(read this, ref HttpContext ctx) {
        var tenant = ctx.items.get<Tenant>("tenant")
        if tenant is null {
            return Error(HttpError.status(400))
        }
        var text = $"orders of {tenant.name}\n".toString()
        try await ctx.response.respondAsync(200, "text/plain", text.asBytes())
        return Ok()
    }
}
```

The items are the request's. A request finds them empty, on a connection that served others before it too,
and what is left in them when the request has been served is let go then, in the order it was kept, after
the answer has gone; so is what a request that failed kept. `get` gives `null` for a key nothing was kept
under and for a value of another type, so two parts that pick the same key by chance do not read each other's
value as their own; a key with the name of its part in front, `"tenants.current"`, keeps them apart.

## Compressed answers

With `compressAnswers`, the server compresses an answer for a client whose `accept-encoding` takes gzip or deflate,
and the application writes it as it would any other; the answers of an [`HttpApp`](#httpapp) are compressed by
its [link of compression](#compression-of-answers) instead, by these rules. The coding is the one of the greater weight, named or taken by
`*`, gzip when the two weigh the same; one of weight 0 is not taken. Deflate is zlib's format, as RFC 9110 names it.
It is off by default, as in ASP.NET Core and nginx: over HTTPS, an answer that holds a secret beside text the client
sent tells the secret by its size (BREACH). So over [HTTPS](#https) an answer is compressed only once its
application calls `ctx.response.allowCompression()`, as ASP.NET Core's `EnableForHttps` is off by default.

- **Which answers.** Those of text: a `content-type`, the call's or the application's header, of `text/*`, JSON,
  JavaScript, XML or SVG, or one whose name ends `+json` or `+xml`; of 1 KB or more when the length is known. Not
  one whose `content-encoding` or `content-range` the application set, nor 204, 304 or the answer to `HEAD`.
- **Its headers.** `content-encoding`, and `vary: accept-encoding` on every answer that a client's
  `accept-encoding` changes, compressed or not, so that a cache keeps the two apart, unless the application's
  `vary` names it already. A strong `etag` is made weak, `W/"v1"`, as nginx makes it: the bytes are no longer
  those it named.
- **As it is written.** `respondAsync` compresses the body at once and says its length. An answer in parts goes in
  chunks, compressed as each part is written, at level 1; `flushAsync` sends all that was compressed so far, so
  that the client opens every byte written. One begun with a length is held to it as one sent as it is: a part
  past it is a panic, and an answer that ends short is cut, its last chunk not sent. To HTTP/1.0 it goes until the
  connection closes.

```sg nocheck
struct Pages : IHttpApplication {
    public async Result<void, IoError> handleAsync(read this, ref HttpContext ctx) {
        var page = "<p>the quick brown fox</p>\n".repeat(100)
        // In gzip to a browser, as it is to a client that takes no coding.
        return await ctx.response.respondAsync(200, "text/html; charset=utf-8", page.asBytes())
    }
}

async Result<void, IoError> serve(CancellationToken token) {
    var server = HttpServer(Pages {}, HttpServerOptions { compressAnswers = true })
    try server.listen(":8080")
    return await server.runAsync(token)
}
```

## Conditional requests

The server holds every answer to the conditions of its request, as nginx does, with no link nor option: an answer
of 200 to a `GET` or a `HEAD` that has an `etag` or a `last-modified` is answered 304, with no body, when the
request's `if-none-match` names its tag (compared weakly) or `*`, or, without `if-none-match`, its
`if-modified-since` is not before the date; and 412 when `if-match` names none of its tags (compared strongly: a
weak tag never passes), or, without `if-match`, `if-unmodified-since` is before the date, in the order of RFC 9110
(13.2.2). The answer of 304 keeps the headers the application set, its tag made weak and `vary` as they would have
been on the answer compressed; whatever the application writes of the body after it begins is dropped, so an
answer given whole, begun with a length or in chunks, and through the [filters](#the-pipeline) of links, are all
held to them. An answer of another status, one of no tag nor date, and a request of another method are as the
application gives them. A date that does not read is passed over; a request of no condition costs nothing more.

A tag the application gives is one it knows without making the body, a version or the time of a change, so a
client that asks again is answered with no body; an answer the [cache of answers](#the-cache-of-answers) gives has
a weak tag of the hash of its body when it has none:

```sg nocheck
async Result<JsonAnswer<Order>, HttpError> getOrder(OrderKey key, read Shop shop, ref HttpContext ctx) {
    var order = try shop.orders.find(key.id)
    try ctx.response.headers.set("etag", $"\"{order.version}\"".toString())
    return Ok(JsonAnswer { value = order })
}
```

A request that changes a resource is held to its conditions before it changes it, by the program, which alone
knows the resource as it is: `ctx.request.preconditionFails(etag, modified)` says whether one fails, and the
endpoint answers 412, so that a client that read the resource does not write over a change it has not seen.

```sg nocheck
async Result<NoContent, HttpError> deleteOrder(OrderKey key, read Shop shop, ref HttpContext ctx) {
    var order = try shop.orders.find(key.id)
    if ctx.request.preconditionFails($"\"{order.version}\"".toString()) {
        return Error(HttpError.status(412))
    }
    try shop.orders.remove(key.id)
    return Ok(NoContent {})
}
```

## `HttpConnectionInfo`

| Signature | What it does |
|---|---|
| `long id(read this)` | The number of the connection, from 1, in the order the server took them |
| `read string listener(read this)` | The listener's name; for `serveConnectionAsync` the name its options give, empty by default |
| `SocketAddress? remote(read this)`, `SocketAddress? local(read this)` | The addresses of the client and of the server, for TCP, as the [PROXY header](#before-http-the-proxy-protocol-and-the-links-of-a-connection) gave them on a listener that reads it; `null` otherwise. The client a proxy named, once [`useForwardedHeaders`](#the-links-in-front) has taken it, its port 0 when the proxy named none |
| `SocketAddress? proxy(read this)` | The address of the proxy the request came from, once `useForwardedHeaders` has taken from it the client it named; `null` otherwise |
| `read TlsInfo? tls(read this)` | What TLS agreed on, over [HTTPS](#https): its [`version()`, `cipher()`, `protocol()` and `serverName()`](./tls.md#the-servers-side); `null` over HTTP |

## `HttpServerCounters`

What the server counts while it serves, read through `ctx.server`.

| Signature | What it does |
|---|---|
| `long connectionLimit(read this)` | How many connections the listeners keep open at once |
| `long refusedConnections(read this)` | How many connections were closed as they came, the limit reached |
| `long abortedRequests(read this)` | How many requests were left unanswered because their client went |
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
connection. A read of a body in chunks, or at its end, is given 1 KB of room at least.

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
| A head over `maxHeadBytes` (32 KB), or more than `maxHeaders` headers (100) | 431 |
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
comes and lets it go until the client stops for 100 ms (2 s and 1 MB at most), and then closes, as nginx does and
RFC 9112 asks. A connection closed after an answer to a request whose body was not read to its end, a multipart's
epilogue or the last chunk among it, is let go of the same way. A client that reads the answer only once it has sent
its whole body may still lose it to the reset when it sends more than that, as such a client does with any server.

## `HttpOptions`

| Field | Default | What it is |
|---|---|---|
| `int maxHeadBytes` | 32768 | The most bytes of the request line and the headers: 414 past it while the request line goes on, 431 after |
| `int maxRequestLineBytes` | 8192 | The most bytes of the request line, its line feed counted: 414 past it |
| `int maxHeaders` | 100 | The most headers |
| `long maxBodyBytes` | 30000000 | The most bytes of a body, read as a stream; `HttpServer`'s `ctx.request.setMaxBodyBytes` sets it for one request |
| `int headTimeout` | 30000 | Milliseconds a head may take from its first byte, counted once however slowly the rest comes; past it, 408; 0 for none |
| `int minBodyRate` | 240 | The fewest bytes a second a body comes in once `bodyRateGrace` has passed; under it, 408; 0 for none |
| `int bodyRateGrace` | 5000 | Milliseconds of waiting for a body before `minBodyRate` is held to |
| `int minAnswerRate` | 240 | The fewest bytes a second the client takes an answer in once `answerRateGrace` has passed; 0 for none |
| `int answerRateGrace` | 5000 | Milliseconds of waiting for an answer to be taken in before `minAnswerRate` is held to |
| `int idleTimeout` | 130000 | Milliseconds a connection may wait for the next request, one of HTTP/2 with no stream open; 0 for none |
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
both, and the connection is closed. When another time limit runs out (`idleTimeout`, with no byte of a request), or
a client takes an answer in slower than `minAnswerRate`, the connection is closed with no answer. Then the next call gives
`false`, or an answer that could not be sent is let go of. When the token a call is given is cancelled, the
call gives `IoError.Cancelled`, so the program can tell the server being stopped from a slow client.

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

Each origin has 100 connections at most, and a call waits for one when all are busy. A connection idle for 90 s is
closed, and one 5 minutes old when it is next idle, so a change of DNS reaches the client. A connection of the pool
that fails before the first byte of its answer, as one the remote closed while it was idle does, is tried once more
on a new connection when the request may be repeated: `GET`, `HEAD`, `OPTIONS`, `PUT`, `DELETE`, and a `POST` that
carries `idempotency-key`. A host is reached by Happy Eyeballs (RFC 8305): its addresses of v6 and v4 in turn, v6
first, each tried 250 ms after the one before or as soon as it fails, within `connectTimeout`.

An address of `https` is reached over [TLS 1.3 or 1.2](./tls.md), which the client opens itself on the connection
Happy Eyeballs took, a connector's too, within what is left of `connectTimeout`. The server is checked as `tls` says:
by the system's check unless it names roots or a key to pin. The client offers the versions of `protocols` by ALPN,
`h2` before `http/1.1`, and sends the name of the host by SNI when it is a name. A handshake that fails is `Tls`, a certificate not taken among its
reasons. A server that closes without `close_notify` ends a body of a known length, or an idle connection, with no
error; a body that ends with the close is then `Io(InvalidData)`, since a cut there could be taken for its end.

Over `https` the client speaks HTTP/2 when the server chooses `h2`, and HTTP/1.1 when it chooses `http/1.1`; over
`http` it speaks HTTP/1.1, and HTTP/2 by prior knowledge when `protocols` is `Http2` alone. An origin that speaks
HTTP/2 has one connection for its requests, which go on it at once as streams, up to the streams its server takes;
another is made when it is full. The first request to such an origin makes the connection, and those that come
while it is made wait for it rather than each making one. A stream the server did not take (`REFUSED_STREAM`, or
above the last a `GOAWAY` names) is sent again on another, whatever its method, up to five times, unless a body that
is a stream was read; a connection that ended, that the server stopped, or that is idle or old as above, is left for
a new one. An answer let go of before its end resets its stream instead of reading on. A connection silent for 60 s
while a request waits on it is asked with a `PING`, and closed if no answer comes in 10 s. The rest, the request and
its body, the answer, compression, the limits and the errors, is as over HTTP/1.1.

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
| `async Result<T, HttpClientError> getJsonAsync<T>(read this, Url url, read CancellationToken token)` | `GET` with `accept: application/json`, the body read as a `T`; a status that is not 2xx is `Status`, a body that is not a `T` is `Json` |
| `async Result<TOut, HttpClientError> postJsonAsync<TIn, TOut>(read this, Url url, read TIn value, read CancellationToken token)` | `POST` of `value` written as JSON, and the answer read as a `TOut` |
| `send`, `getJson`, `postJson` | The same, waiting on the thread: called from a function that is not async, or through `Task.run` |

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
| `TlsClientOptions tls` | the system's check | How the server of an `https` address is checked: `roots`, `pinnedKey`, `lowest`; `protocols` stays empty, the client offering its own |
| `HttpProtocols protocols` | `Http1 \| Http2` | The versions of HTTP the client speaks: over `https` those the server agrees to by ALPN; over `http` HTTP/1.1, or HTTP/2 by prior knowledge when it is alone |

## `HttpRequestMessage`

A request: `HttpRequestMessage(HttpMethod.Post, url)` makes one with no headers and no body, and its public fields
`method`, `url`, `headers` (an `HttpHeaders`) and `body` are set after. `body` is an `HttpBody`, an `open union` of
`None`, `Bytes(List<byte> bytes)`, `Stream(IHttpBodyStream* reader, long? length)`, `Form(HttpFormContent form)`
and `Multipart(HttpMultipartContent parts)` ([Forms and parts sent](#forms-and-parts-sent)). A request that carries
`idempotency-key` says it may be sent again.

A body that is a stream is read as it is sent, in pieces of 64 KB, and never held whole, so a file of any size goes
out in the memory of one piece. With `length` the request says `content-length`, and the stream gives exactly that
many bytes: fewer or more is `Io(InvalidInput)`, and the end of the body is not sent. Without it the body goes in
chunks. A stream that fails is `Io` of its error, a read whose token is cancelled `Cancelled`, and the connection is
closed after each. A stream is read once, so a request whose stream was read is not sent again, whatever its method;
the pool does not take a connection its server let go of while it was idle, so such a request does not fail on one.
The stream is an `IHttpBodyStream`, an `IAsyncReader` that may go to another task, since the call runs as one:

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
307 or 308, or on a new connection, as bytes are, each file opened again, unless a stream among the parts was read.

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
- **Given as answered.** A redirect from `https` to `http`, one with no `location`, and one that would send a
  body of `HttpBody.Stream`, or parts with a stream among them, again are not followed: the call gives the 3xx answer itself. So does any redirect when
  `maxRedirects` is 0.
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
  came, with its headers.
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
its body whole or closes it. Its connection goes back to the pool when the body is read whole, or when it is closed
with what is left of its body read within 2 s and 64 KB; otherwise the connection is closed.

| Signature | What it does |
|---|---|
| `HttpAnswer(int status, HttpHeaders headers, List<byte> body)` | An answer made in memory, as a handler or a test gives one |
| `int status(read this)` | The status: 200, 404 |
| `read Url url(read this)` | The address that answered, after the redirects; a panic for an answer made in memory before the client gives it on, when it takes the request's address |
| `read HttpHeaders headers(read this)` | The headers, their names in lower case; a value that is not UTF-8 is empty |
| `readBytesAsync(ref this, ref byte[] buffer, read CancellationToken token)`, `readBytes` | The body as a stream, opened when it came compressed; 0 at its end |
| `async Result<List<byte>, HttpClientError> readAllBytesAsync(this, read CancellationToken token)`, `readAllBytes(this)` | The whole body, up to the connection's `maxBodyBytes` (`TooLarge` past it) |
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
policy, and the origin it is for; Happy Eyeballs is the client's. It gives bytes alone: for `https` the client
opens TLS over what it gives, and checks the server.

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
| `async Result<void, HttpClientError> endAsync(ref this, read CancellationToken token)` | Ends it and sends what waits; `Io(InvalidInput)` for a body begun with a length and not all sent |
| `async Result<void, HttpClientError> receiveHeadAsync(ref this, read CancellationToken token)` | Reads the head of the answer, past answers of 1xx |
| `HttpAnswerHead<S> answer(read this)` | The head of the answer, where it lies, until the next request is sent; a panic when there is none |
| `async Result<nint, IoError> readBytesAsync(ref this, ref byte[] buffer, read CancellationToken token = None)` | Reads bytes of the body, 0 at its end, as an [`IAsyncReader`](./files.md#the-contracts-of-a-stream) does; a failure is an `IoError`, and `error()` tells it whole |
| `async Result<void, HttpClientError> receiveBodyAsync(ref this, read CancellationToken token)` | Reads the body whole, `maxBodyBytes` at most |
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
`Connect(IoError error)`, a host the client could not connect to (`HostNotFound` for a name with no address);
`Status(int status)`, an answer that is not 2xx where a value was asked for; `Refused`, an address the policy or
the list of hosts does not let the client reach, without saying which; `Json(JsonError error)`, a body that is not
the value asked for; `Tls(TlsError error)`, a handshake of TLS that failed, its certificate not taken among them;
`TooManyRedirects`, more redirects than `maxRedirects`.
`HttpClient` gives `Timeout` when the time of a call or of connecting is gone. More kinds
come, so a `match` ends in `_`. `print` writes it in words.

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
token, or whose path or domain holds a `;` or a control; or `InvalidRedirect`, a [redirect](#redirects) to what is
not a path of this site or, away from it, not an address of `http` or `https`. An `open enum`, printed in words.

## `HttpMethod`

`Get`, `Head`, `Post`, `Put`, `Delete`, `Options`, `Patch`, and `Other(string token)` for the rest, written as
it is sent: methods are told apart by case. An `open union`, matched by name: `if req.method() is Get or Head`.
`HttpMethod.parse(token)` gives the method a token names, or `null` when the text is not a token; `print`
writes the token.

## How fast

`HttpApp` and `HttpServer` are not measured yet. An HTTP server written on `HttpConnection`, with its limits on, answers within
2.2% of one written by hand on `TcpStream` ([the tables](../benchmarks/library.md#http)). A server of files written on it answers files of
1 MB and more at the rate of the same server in C, and files of 1 KB at 0.71 times it
([Servers](../benchmarks/server.md#files)).

## Not here yet

For the client: tickets of TLS and a certificate of the client, trying again,
and bodies in Brotli and zstd. For the server: `sendfile`, answers in Brotli and zstd, a form
read into a struct, endpoints that read the values of their route into a type, and WebSocket.
