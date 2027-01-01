# The HTTP framework

*Part 6 of [the foundation](README.md). Written on 7 December 2026, gone over and decided on 16 December 2026
([choices 3618 to 3634](../../decisions/2026-12-16.md#the-framework-gone-over)), before any of it is built. Some
proposals were decided before, on 8 December 2026, each marked where it stands: the state of a program and its items
(proposals 3, 4 and 11, choice 3094), the problems that answer errors and the check of what was read (proposals 20
and 21, choices 3092 and 3093), the names of settings in the environment (proposal 23, choice 3101), `HttpError`
open (proposal 19, choice 3148) and a setting left unset
(proposal 23, choice 3155). Forms and files (proposal 8) were built on 13 December 2026, before the rest ([choices
3438 to 3443](../../decisions/2026-12-13.md#the-forms-and-the-parts)); what the framework adds to the server's
context, `traceId`, `abort()` and the parts of the request of proposals 6 and 34, on 16 December 2026, before the
rest of the first slice ([choices 3648 to 3653](../../decisions/2026-12-16.md#the-context-of-a-request-built)). [The inventory of ASP.NET
Core](aspnetcore-inventory.md) added proposals 34 to 39 (choices 3586, 3593, 3595, 3596 and 3601, [the
record](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core)), each in its section. Gone over, the page was
brought to the server as built (3618 to 3621), its measurements left to those of the modules (3622), what leans on
several processes or on a file sent by the system left to those slices of the server (3623), and the rest taken as
it stood (3624 to 3633). It is the layer of ASP.NET Core: what a program writes, above [the server](http-server.md)
of part 5. Routing, what an endpoint asks for and the links made from a route are
[`http-routing.md`](http-routing.md), part 7; middleware ready to use is part 8.*

**On this page:** [What it is for](#what-it-is-for) · [Where SG stands](#where-sg-stands) ·
[How others do it](#how-others-do-it) · [The program](#the-program) ·
[The context of a request](#the-context-of-a-request) · [The pipeline](#the-pipeline) · [Errors](#errors) ·
[Settings](#settings) · [Start and end](#start-and-end) · [The server in memory](#the-server-in-memory) ·
[What changes for a program](#what-changes-for-a-program-today) · [Not taken](#not-taken) ·
[What the language gains](#what-the-language-gains) ·
[What it costs](#what-it-costs-and-how-it-is-measured) · [The slices](#the-slices)

## What it is for

A program that answers HTTP is some endpoints and the same dozen things around each of them: who asks, whether
they may, what they sent and whether it reads, what went wrong and how to say it, how long it took. Around the
program are a database, a few settings and a secret or two; it starts, it stops, and it is tested many times a
day.

The aim: a program written as a function that builds it, run by one call; a context of the request that lends
what was read where it lies, and lets an endpoint read the request while it writes the answer; middleware that
wraps the rest of the pipeline for the cost of a call through a table; the state of a program in a struct of its
own, with no container to find it; errors answered in one format that clients read; settings read into a struct
from files, the environment and the command line, and checked before the server listens; and tests that run the
program's own start against the real server, in memory.

## Where SG stands

- There is no layer above the server. `std.http` has `HttpServer`, which serves an `IHttpApplication` and gives it
  an `HttpContext` of a request, an answer, the connection, the server's counts and two tokens; a body read as a
  stream, as JSON into a type and as a form; and `HttpConnection` beneath it
  ([HTTP](../../../website/docs/library/http.md)). A program matches the path by hand, writes its own answers to
  errors, and keeps what it shares in its application.
- There are no settings: a program reads `Environment.get(name)` and its `CommandLine` itself, and reads a file of
  JSON into a type of its own.
- A test of a server binds a socket, or writes a stream of its own that gives the requests from memory and keeps
  the answers, as the tests of `std.http` do. A `test` block does not await: it waits for a task with `wait()`.
- What the framework is built from:
  - an async method of an interface, awaited through its table on the stack of the task, which may await itself
    through the table, so that a link of a chain awaits the next (choices
    [2936 to 2942](../../decisions/2026-12-06.md#async-methods-of-an-interface));
  - generics with `where`, compiled for each type; an interface has no type parameters
    ([an interface of your own](../../rules/types.md#an-interface-of-your-own));
  - the fields of a struct lent apart, `ref p.x` beside `read p.y`
    ([borrows that do not go together](../../rules/ownership.md#borrows-that-do-not-go-together));
  - `try`, which turns an error into the variant of a union that holds it
    ([error conversion](../../rules/errors.md#error-conversion));
  - a plain `shared T`, only read and counted atomically, which goes to every task (choice 361);
  - a lent async function, `read Func<A, async R>`, as a parameter of an async function (choices 3039 to 3042);
  - and from the parts before this one: code made from the fields of a struct ([`fields.md`](fields.md)), an
    async function kept as a value ([`async-function-values.md`](async-function-values.md)), JSON read into a
    struct and read in place ([`json.md`](json.md)), and the server ([`http-server.md`](http-server.md)).
- A lambda lives only as long as the call it is written in (choices 3013 to 3022), so nothing in the framework
  keeps one: what ASP.NET Core does with a delegate kept for later (a middleware written as a lambda,
  `OnStarting`) takes another form here.

## How others do it

| | The context | The pipeline | State and services | Data of one request | Start and end | Tests | Settings |
|---|---|---|---|---|---|---|---|
| ASP.NET Core | `HttpContext`: `Request`, `Response`, `Connection`, `User`, `Items`, `Features`, `RequestAborted` | `app.Use((ctx, next) => ...)`: delegates made into one `RequestDelegate` when the program starts; the endpoint found first, so that what runs after reads what it asks for | A container: singleton, scoped (one for each request), transient; given to constructors | `Items`, keyed by any object; `Features`, keyed by type | The generic host: hosted services, `ApplicationStarted`, `ApplicationStopping`, `ApplicationStopped`; 30 s to stop; an exception of a background service stops the host | `TestServer`, a server of its own in memory, in which Kestrel's code does not run; `WebApplicationFactory` starts the program's own `Program` with services replaced | `appsettings.json`, `appsettings.{Environment}.json`, the environment (`__` between levels), the command line, each over the one before; bound to classes, checked at start when asked, read again when a file changes |
| Go, `net/http` | `*http.Request` and `http.ResponseWriter`; `r.Context()` | `func(http.Handler) http.Handler`, a closure for each link | Variables of a package, or a struct whose methods are the handlers | `context.WithValue`, keyed by a value of a type of the package's own; the request copied for each value | The program's `main`; `Server.Shutdown` | `httptest.NewRecorder` calls a handler with no server; `httptest.NewServer` listens on a socket | Not in it: `flag`, `os.Getenv`, libraries |
| axum (Rust) | A `Request` and its parts, read by extractors | tower's `Layer`s, types nested in types, built with `ServiceBuilder`; `middleware::from_fn` gives a link a `Next` that calls the rest through a box | `State<S>`, one type for a router; its parts taken out with `FromRef` | `Extensions`, keyed by `TypeId` | The program's `main`; `with_graceful_shutdown` | A request sent to the router as a `Service` (`oneshot`), with no server | Not in it: the `config` and `figment` crates |
| http.zig | `*Request`, `*Response`, an arena for each request | A struct whose `execute` calls `executor.next()`, given to a route or to all | The server is generic in the program's type, whose value every action is given | The program's `dispatch` wraps every action and may give it a context of its own | The program's | - | - |

SG takes from ASP.NET Core the context in parts, the chain of `next` built at the start, the endpoint found
first, the answers of errors in one format, settings in layers read into a type and checked at start, work in
the background, the order of an end, and a test that starts the program's own code; from Go, the program's own
`main` and no container; from axum and http.zig, the state of a program as a type the compiler knows; from
ASP.NET Core, axum and Go alike, the data of a request kept by its type. And it runs its tests through the real
server, which `TestServer` does not.

## The program

1. **A program is a function that builds it.** The function is given a host, reads its settings from it, makes
   what the program holds, puts the pipeline and the routes together, and gives back the application;
   `HttpApp.runAsync` runs it, serves until the program is stopped, and ends it:

   ```sg
   struct Shop {
       ShopSettings settings
       DbSource db
   }

   async Result<HttpApp<Shop>, AppError> start(ref AppHost host) {
       var settings = try await host.settingsAsync<ShopSettings>()
       var db = try await DbSource.openAsync(drivers, settings.database.url, PoolOptions {})
       var shop = new shared Shop { settings = settings, db = db }
       var app = HttpApp(host, share shop)
       app.use(Audit { shop = share shop })
       app.routes.get("/orders/{id}", getOrder)
       app.routes.post("/orders", placeOrder)
       return Ok(app)
   }

   async Result<void, AppError> main(List<string> args) {
       return await HttpApp.runAsync(start, "SHOP", args)
   }
   ```

   `start` is given as a lent async function, `read Func<ref AppHost, async Result<HttpApp<S>, AppError>>`, the
   type `S` found from what it gives (choice 3624): `runAsync` awaits it once and keeps it not, so it needs no
   [async function value](async-function-values.md). `HttpApp(host, share shop)` copies from the host what it
   needs, the environment and the clock, and holds no borrow of it. A function and not lines of `main`,
   because three callers run it: `runAsync` in the one process, each worker when a program runs [several
   processes](http-server.md#several-processes) (the master runs none of it, so it opens no database; this comes
   with the server's slice 5, after the preview, choice 3623), and the
   [server in memory](#the-server-in-memory) of a test, which starts the program the way it starts in
   production. Before it is called the framework has read the settings of the server, set the log and named the
   environment; `"SHOP"` is the name of the program's settings in the environment, the first level of their
   names, `SHOP__` ([proposal 23](#settings)), capital letters and digits, a letter first, with one `_` between
   words (choice 3654). `args` is the command line, which `runAsync` is given as .NET's
   `WebApplication.CreateBuilder(args)` is, and the host gives `start` as `host.args` (choice 3655): `std`
   reaches it only through `main`, and a server of a test gives none.
   `AppError` holds an error of any part of `std` that a start meets, which `try` turns into it, or a text of
   the program's; it is an `open union`, as `HttpError` is, a variant added for each part of `std` a start meets
   (choice 3625):

   ```sg
   public open union AppError {
       Io(IoError error)
       Json(JsonError error)
       Settings(SettingsError error)
       Text(string text)
   }
   ```

2. **`HttpApp<S>` is the application of the server.** It names `IHttpApplication`
   ([part 5, proposal 1](http-server.md#the-server)), so `HttpServer` runs it as it runs any, and holds the state
   of the program, the pipeline and the routes. A program that wants the server bare still writes its own
   `IHttpApplication`, as part 5 shows.

3. **The state of a program is a struct of its own.** *Decided before the part started ([choice
   3094](../../decisions/2026-12-08.md#the-state-of-a-program-and-commands-on-the-pool)).* Its services are its
   fields: a source of connections to a database, a client of another service, a cache, the settings. It is made in
   `start`, in the order the program writes, each given what it needs, and held `shared`: every connection's task
   reads it, so what it changes while it serves is `atomic` or `locked`, and the compiler holds a program to that
   ([part 5, proposal 2](http-server.md#the-server)). An endpoint asks for it as a parameter, `read Shop shop` (part
   7); a link of the pipeline is given a `share` of it, or of the one service it needs, when it is built, as a
   middleware of ASP.NET Core is given its singletons in its constructor. There is no container: what a service
   needs is passed by the code that makes it, and a service missing is an error of the compiler, not of the first
   request. A source of a database is a pool, and runs a command on a connection of its own for that command alone
   ([`sql.md`, proposal 5](sql.md#a-source-with-a-pool)), so endpoints that share it wait for no one's long query,
   as Go's `sql.DB` and ADO.NET's `DbDataSource` let them.

   Go's `net/http` started the same way in 2012, with the state a struct of the program and no container, and
   Rust's frameworks came to it: actix-web's `Data<T>` and axum's `Extension<T>`, found by their type while the
   program ran, answered 500 when one was missing, and axum 0.6 made the state a type known when the program is
   compiled. The step after this one is [deferred](../../deferred.md): an endpoint that asks for what it needs by
   the type of each parameter, a service of the state or a value made for the request and let go of after it
   (ASP.NET Core's scoped service, axum's extractor), each found when the program is compiled. The shapes of
   [part 7](http-routing.md#what-an-endpoint-asks-for) are then the shapes it takes first, so an endpoint
   written for them does not change.

4. **What lives for one request is a value of the endpoint.** *Decided ([choice
   3094](../../decisions/2026-12-08.md#the-state-of-a-program-and-commands-on-the-pool)).* A connection taken from
   the pool, a transaction: an endpoint takes it and it is let go of when the endpoint ends, on every way out, by
   ownership; ASP.NET Core makes it a scoped service and lets it go with the scope. One that a link begins for the
   rest of the pipeline (a transaction for each request) is [an item](#the-context-of-a-request) the link sets and
   ends after `next`.

## The context of a request

5. **`HttpContext` is made of parts, lent apart.** Its parts are fields, so the rule that tells fields apart lets
   an endpoint read the request and write the answer at once:

   | Part | What it is |
   |---|---|
   | `request` | The request where it lies in the block of the connection: its head, its body, its form (proposals 6 to 8) |
   | `response` | The answer: its status, its headers and cookies, its body (proposal 9) |
   | `connection` | The connection: its number, the listener's name, the addresses of both ends, TLS (proposal 10) |
   | `server` | What the server counts, as built |
   | `user` | Who asks, once a link of authentication has said so; `null` before and without one (proposal 10) |
   | `items` | Values of the program's own types under the keys it gives, set by a link for the rest of the request (proposal 11) |

   ```sg
   async Result<void, HttpError> echo(ref HttpContext ctx) {
       var type = ctx.request.contentType() ?? "application/octet-stream"
       try await ctx.response.beginAsync(200, type)
       var body = ctx.request.bodyReader()
       var buffer = byte[16384](0)
       while true {
           var n = try await body.readBytesAsync(ref buffer[..])
           if n == 0 {
               break
           }
           try await ctx.response.writeAsync(buffer[0..n])
       }
       return await ctx.response.endAsync()
   }
   ```

   `ctx.aborted`, `ctx.stopping`, `ctx.traceId` and `ctx.endpoint` are `public` fields of the whole
   (proposals 12, 13, 16), so they too are lent beside a part that is lent `ref`, the token of the request
   beside the reader of its body. They are not `readonly`, which is given only when a value is built: the
   connection's one context takes a new trace for each request; a program may set its own, as ASP.NET Core's
   `TraceIdentifier` is set. The parts are types a program does not build, so it cannot put another in
   their place. A connection keeps one context
   and uses it again for each of its requests, so a request allocates none.

   It is the server's own `HttpContext`, which has `request`, `response`, `connection`, `server`, `aborted` and
   `stopping` as built: the framework adds its fields, `user`, `items`, `traceId` and `endpoint`, to it, with no
   type wrapped around it, so a link of a package and an endpoint see one context with the framework or without
   it, and the context of a server without the framework holds those few fields empty (choice 3621).
   `IHttpApplication` keeps `Result<void, IoError>`; `HttpApp` names it, and turns the `HttpError` of a link or
   an endpoint into its answer ([proposal 19](#errors)).

   The context is one type for every stream a server serves. The head and the body that fit the block are in
   memory, and an answer is written into the connection's buffer, as `HttpConnection` writes it today; the stream
   is reached only when a body is read past what the block holds or an answer is sent before it ends, through one
   call of a table for each such wait, where a wait on the network costs far more. So an `IHttpApplication` is
   one interface, and a request that fits the block calls no table on its way.

6. **The request,** read where it lies, each part found when it is first asked for. *Built on 16 December 2026
   but `pathBase` ([choices 3648 and 3649](../../decisions/2026-12-16.md#the-context-of-a-request-built)), which
   came with the link that takes the path off in front, part 8's `usePathBase`, on 19 December 2026 ([choice
   3808](../../decisions/2026-12-19.md#the-links-in-front)), the scheme and the host a proxy names with it; every value of
   the query and the cookies on 17 December 2026, as ASP.NET Core reads them ([choices 3713 and
   3714](../../decisions/2026-12-17.md#the-rest-of-the-request-and-the-answer)).*

   | Signature | What it does |
   |---|---|
   | `read string method(read this)` | As `HttpRequest` gives it today |
   | `read string path(read this)` | The path, `%` escapes decoded but `%2F`, which stays, as ASP.NET Core keeps it, so that a decoded `/` never makes two segments of one; lent from the block, or from the context's own room when it had escapes |
   | `read string pathBase(read this)` | The part of the path a link took off in front (a program served under `/shop`): a proxy's prefix, then what `usePathBase` took |
   | `string? query(read this, read string name)`, `yield string queryAll(read this, read string name)` | A value of the query, decoded, `+` a space; the first, or every one in the order written. A name is found whatever the case of its letters of ASCII |
   | `read byte[]? header(read this, read string name)`, `headerCount`, `headerName`, `headerValue` | As today; the headers asked for most are found as the head is read ([part 5, proposal 19](http-server.md#what-the-application-is-given)) |
   | `string? cookie(read this, read string name)` | A cookie of the request, every `cookie` header read when one is asked for: its escapes decoded, the name found whatever the case of its letters of ASCII, the last of that name |
   | `read string scheme(read this)`, `read string host(read this)` | `http` or `https`, and the host, as the connection says or as a link of forwarded headers (part 8) has set them from a proxy the program trusts; the host that of the target when it is a whole URL, of `:authority` over HTTP/2, else of `Host`, empty for HTTP/1.0 without one |
   | `read string? contentType(read this)`, `long? contentLength(read this)`, `bool hasBody(read this)` | What the head says of the body |

   What is lent from the request lasts until its body is read, which may move the block, as a view of
   `HttpConnection` lasts today; the compiler says where. What is needed after is copied first, or the body read
   first. A value of the query and a cookie are decoded, so each is a text of its own, which lasts.

7. **The body, as a stream or as a type,** as the server built it, and never whole (choices
   [3460](../../decisions/2026-12-14.md#the-body-as-a-stream-alone), 3618 and 3619):

   | Signature | What it does |
   |---|---|
   | `HttpBodyReader bodyReader(ref this)` | The body as a stream, an `IAsyncReader` that borrows the request, of any length up to the limit ([part 5, proposal 17](http-server.md#what-the-application-is-given)) |
   | `void keepBody(ref this, long most = 1048576)` | Keeps the body in memory as it is read, so that it is read more than once: each reader begins at its start ([choice 4674](../../decisions/2027-01-01.md#a-body-is-lent-to-a-request-and-the-body-of-a-request-is-kept)) |
   | `async Result<T, JsonError> readJsonAsync<T>(ref this, JsonOptions options = JsonOptions {}) where T : IDecodable, ISendable` | The body read into `T` over the stream, only the value held; `try` in an endpoint turns its error into `HttpError.Json`, answered 400, or 422 with where it went wrong ([proposal 20](#errors)) |

   `readJsonAsync` does not look at the type the request says: the 415 of a body that is not JSON belongs to the
   body an endpoint asks for, in [part 7](http-routing.md#what-an-endpoint-asks-for), as ASP.NET Core answers it
   where it binds a parameter from the body. Unless it is asked to (`keepBody`), the framework reads no body whole
   and none in place: a body held whole lets a client make the server hold as much as its limit allows, and an async call gives no borrow back
   ([what an async call is given](../../rules/concurrency.md#what-an-async-call-is-given)). A program that reads
   JSON in place reads the body into a list of its own through `bodyReader()` and gives it to
   [`Json.inPlace(ref bytes)`](json.md#reading-in-place).

   An endpoint that takes larger bodies raises its limit before it reads (`ctx.request.setMaxBodyBytes`, as
   built); part 7 lets a route say it.

8. **Forms and files.** `readFormAsync` reads `application/x-www-form-urlencoded` into a form whose values are
   decoded where they lie; `multipartReader` reads `multipart/form-data` as a stream of parts, each with its
   headers and a body read as a stream, so a file of a gigabyte passes through and is never held. Read into a
   struct, a form is a format of [`fields.md`](fields.md#formats) (part 7). Their limits, ASP.NET Core's
   `FormOptions`:

   | Limit | Proposed |
   |---|---|
   | Values of a form | 1,024 |
   | A name | 2 KB |
   | A value | 4 MB |
   | A body of parts | The body's limit, raised by the endpoint |
   | Headers of a part | 16, 16 KB together |
   | The boundary | 70 bytes, as RFC 2046 has it |

   The name of a file a client sent is given as it came and as `safeFileName`: no path, no `..`, no control
   character, no character that turns text around, at most 255 bytes, so that a program that writes it to a
   disk writes where it means to. A part is not trusted to be of the type it says.

   *Decided and built on 13 December 2026, ahead of the rest of this part ([choices 3438 to
   3443](../../decisions/2026-12-13.md#the-forms-and-the-parts)).* The form is read in two steps, as the body is:
   `receiveFormAsync()`, then `form()`; `multipartReader()` as written. The limits are given to each call as
   `HttpFormOptions`, with `maxTextBytes`, 16 MB of all the text read, beside the table above; a limit is answered
   413, a form that breaks the format 400, and either closes the connection. A form is read into a struct as the
   body of an endpoint of `post`, `put` or `patch` (part 7, [proposal 8](http-routing.md#what-an-endpoint-asks-for),
   built on 18 December 2026, choices 3737 to 3739): a struct the query could fill, its values not taken answered
   422, each placed by a pointer.

9. **The answer:**

   | Signature | What it does |
   |---|---|
   | `HttpHeaders headers` | The headers, a field, as built: `ctx.response.headers.set(name, value)` and `add`, each checked (choice 3620) |
   | `Result<void, HttpHeaderError> appendCookie(ref this, read string name, read string value, read CookieOptions options = CookieOptions {})` | A cookie, a `set-cookie` of its own. The value is escaped, every byte but a letter, a digit, `-`, `.`, `_` and `~` written `%XX`, so any text is taken and `cookie(name)` reads it back; `InvalidCookie` when the name is not a token, or the path or the domain holds a `;` or a control |
   | `async Result<void, HttpError> respondAsync(ref this, int status, read string contentType, read byte[] body)` | An answer whole, as today |
   | `async Result<void, HttpError> writeJsonAsync<T>(ref this, read T value, int status = 200) where T : IEncodable` | An answer of JSON, written into the buffer of the connection as it goes ([`json.md`, proposal 7](json.md#writing-from-a-type)) |
   | `beginAsync`, `writeAsync`, `flushAsync`, `endAsync` | An answer in parts, as today; `flushAsync` sends what is written now, for a stream of events |
   | `Result<void, HttpHeaderError> redirect(ref this, read string path, int status = 302)` | To a path of this site: one `/` that another `/` or a `\` does not follow, with no control; `//host`, `/\host` and `https://...` are `InvalidRedirect`, so that a client's `?next=` sends no one elsewhere |
   | `Result<void, HttpHeaderError> redirectAway(ref this, read string url, int status = 302)` | To another site; only an address of `http` or `https`, as `Url.parse` reads it |
   | `bool hasStarted(read this)` | Whether the head of the answer has gone |

   *The cookies and the redirects built on 17 December 2026, as ASP.NET Core has them ([choices 3715 to
   3717](../../decisions/2026-12-17.md#the-rest-of-the-request-and-the-answer)).*
   `CookieOptions` are ASP.NET Core's, safe by default: `httpOnly`, `secure`, `sameSite = SameSite.Lax`, the
   path `/`; a program turns each off by name, where ASP.NET Core's are off but for the path. A `domain`, a
   `maxAge` and an `expires` are given when a cookie has them; with neither of the last two it lasts until the
   browser is closed. `SameSite.None` without `secure`, which a browser throws away, is a warning in the log.

   A redirect sets `location` and keeps its status, 301, 302, 303, 307 or 308, as ASP.NET Core's `Redirect` sets
   them, and the answer, with no body, goes when the endpoint returns without one of its own; so do the headers
   and the cookies of an endpoint that set them and returned, with 200. A status that is not one of a redirect,
   and a redirect once the answer has begun, are panics that say what is asked.

   `try` in an endpoint turns an `HttpHeaderError` into `HttpError.Header`: a header or a cookie that was not
   taken is a mistake of the program, answered 500 and written in the log; a redirect that was not, most often
   what a client asked for in a `?next=`, is answered 400. A program that would rather send the client to its
   first page looks at the error, a value, and redirects again.

   A header set once the head has gone is not sent; a
   link that adds one after `next` asks `hasStarted` first, or uses the filter of [proposal 18](#the-pipeline).
   A file sent by the system, `sendFileAsync` ([part 5, proposal 18](http-server.md#what-the-application-is-given)),
   comes with the server's slice 6, among the measurements, and not in the slices of this part (choice 3623).

10. **The connection, and who asks.** `ctx.connection` gives the server's part ([part 5, proposal
    15](http-server.md#what-the-application-is-given)): a number, the listener's name, the addresses of both ends
    (the client's set by the PROXY protocol, or by the link of forwarded headers), and TLS once part 12 is built.
    `ctx.user` is a `User?`: an identifier, a name, the scheme that said so, and claims (roles among them), set by
    a link of authentication (part 8) and read by the links of authorization and by endpoints. *Built on 20
    December 2026 ([choice 3834](../../decisions/2026-12-20.md#who-sends-a-request)):* `User { scheme, id, name,
    roles, claims }`, its roles a list beside its claims, set by `app.useAuthentication(...)` and
    `ctx.signInAsync(user)`.

11. **Items: values under the keys a program gives, for the rest of the request.** *Decided and built on 17
    December 2026 ([choice 3718](../../decisions/2026-12-17.md#the-rest-of-the-request-and-the-answer),
    [choices 3719 to 3725](../../decisions/2026-12-17.md#items)), in the place of one value for each type
    (3094).* A link sets one, and what runs after it reads it by its key, as
    ASP.NET Core's `HttpContext.Items`, which lives for a request as this does; what lives for a session is the
    session's, a link of [part 8](http-middleware.md):

    ```sg
    struct Tenant {
        long id
        string name
    }

    // in a link, before next:
    ctx.items.set("tenant", Tenant { id = 7, name = "north" })

    // in an endpoint:
    var tenant = ctx.items.get<Tenant>("tenant") ?? return Error(HttpError.status(404))
    ```

    A key is a text, and two values of one type lie under two keys. `get<T>(key)` lends a `read T?`, `null` when
    nothing lies under the key or what lies there is of another type; `take<T>(key)` moves it out; a `set` under
    a key that has a value lets the old one go; and what is left is let go of when the request has been served,
    `dispose` and all. What `get` lends is read: a value is changed by `take` and `set`, or kept as a `shared
    checked` value (3723). Each value lies in a block of its own, so a value set costs one allocation; the table
    of the keys is the context's, and is used again for the next request of the connection.

    `Items` is a collection of the language, as `List` and `Map` are, which a program or a package makes for a
    use of its own (`Items()`); the context has one. A value of any type is kept and told from one of another by a
    record the compiler writes for each type a program keeps in one, [what the language gains](#what-the-language-gains)
    for it. Items are for what a program and its packages add; what `std` sets has a part of its own (`user`) or
    a field (`traceId`).

12. **Two tokens.** `ctx.aborted` is cancelled when the client goes
    ([part 5, proposal 16](http-server.md#what-the-application-is-given)); `ctx.stopping` when the server
    begins to stop. An answer that goes on for as long as the client stays, a stream of events or a long poll,
    waits on the second too and ends at once when the server stops, where its request would otherwise be cut at
    the end of the time to stop (`IHostApplicationLifetime.ApplicationStopping` in ASP.NET Core).

13. **A trace for each request.** *Built on 16 December 2026 ([choices 3643 and
    3650](../../decisions/2026-12-16.md#the-context-of-a-request-built)).* `ctx.traceId` is a `TraceId`, the
    identifier of W3C's trace context, sixteen bytes written as 32 hex digits in small letters, made for each
    request by a fast generator seeded from the system for each connection, or taken from the client's
    `traceparent` when the request has exactly one in the form of version `00` (55 bytes, small letters, neither
    identifier all zero), as
    [`observability.md`](observability.md) sets; it is in the log of the request and in every answer
    of an error ([proposal 20](#errors)), so that a client who reports an error gives the line of the log with it.

34. **Small parts of the context.** *Choice 3595 ([the inventory](aspnetcore-inventory.md#the-context-of-a-request));
    `abort` and the reader of lists built on 16 December 2026 ([choices 3651 and
    3652](../../decisions/2026-12-16.md#the-context-of-a-request-built)), `If-None-Match` left to the answers that
    send an `ETag`.*
    `ctx.abort()` cuts the connection on purpose, for a client that sends what the program will not read on:
    over HTTP/1.1 the connection closes, with no answer or the answer begun cut, once the application returns;
    over HTTP/2 its stream alone is reset at once, with `INTERNAL_ERROR`, as Kestrel's `Abort`;
    `ctx.response.deleteCookie(name, options)` sends the cookie empty with the path and the domain it was set
    with and a time in the past, 1 January 1970, and takes out a `set-cookie` the answer already had for it, as
    ASP.NET Core's `Delete` (built on 17 December 2026, choice 3716); and a reader of the lists of RFC 9110 and their weights reads `Accept`,
    `Accept-Encoding`, `Accept-Language` and `If-None-Match` where they lie
    (`ctx.request.accepts("application/json")`, `ctx.request.weighed("accept-encoding")`), which the answers of
    errors (proposal 20), files and compression read already, as ASP.NET Core's typed headers. `accepts` takes
    every type with no `Accept`, else lets the range that names the type most nearly decide (`type/sub`, then
    `type/*`, then `*/*`), a weight of 0 refusing it; `weighed` gives the items in the order written, each with
    its weight in thousandths, sorting and keeping nothing.

## The pipeline

14. **Middleware wraps the rest of the pipeline.** A link is a struct with an async method that is given the
    context and the rest, and awaits the rest when it wants to:

    ```sg
    public interface IMiddleware {
        async Result<void, HttpError> invokeAsync(read this, ref HttpContext ctx, read Next next)
    }

    struct Timing : IMiddleware {
        async Result<void, HttpError> invokeAsync(read this, ref HttpContext ctx, read Next next) {
            var started = Instant.now()
            var result = await next.runAsync(ref ctx)
            Log.info($"{ctx.request.method()} {ctx.request.path()} {started.elapsed()}")
            return result
        }
    }

    struct OnlyJson : IMiddleware {
        async Result<void, HttpError> invokeAsync(read this, ref HttpContext ctx, read Next next) {
            if ctx.request.hasBody() && !(ctx.request.contentType() ?? "").startsWith("application/json") {
                return Error(HttpError.status(415))
            }
            return await next.runAsync(ref ctx)
        }
    }
    ```

    `next.runAsync` awaits the next link through the table of `IMiddleware`, or the endpoint after the last; a
    link that answers itself does not call it. The frame of each link lies on the stack of the task, in the room
    taken once (choice 2940), so a chain of any length allocates nothing for a request after a connection's first
    requests. A link is one value for every request, lent `read`: what it keeps between requests is `atomic` or
    `locked`, and what it keeps for one request is a variable of its frame, or an item. The shape is the one
    [the middleware of a connection](http-server.md#middleware-of-a-connection) has in part 5.

15. **Built at the start, run in the order written.** `app.use(link)` adds a link; a link a program adds only in
    development is added under an `if`, since the chain is made when the program starts and not when it is
    compiled. `app.useBeforeRouting(link)` adds one that runs before the endpoint is found, for what changes the
    request it is found by: the path taken off in front, a rewrite, the scheme and host of a proxy. The links
    of a group of routes run after those of the app (part 7).

16. **The endpoint is found before the pipeline runs.** The method and the path are matched first, and the links
    read the endpoint and what it says of itself (`ctx.endpoint`): authorization its policy, CORS its own, a
    limit on rate its name, as `UseRouting` before them gives in ASP.NET Core. A request that matches nothing goes
    through the links too, and the end of the chain answers it 404, or 405 with `allow`. What an endpoint says of
    itself is set out in part 7.

17. **Through tables, unless a measurement says otherwise.** A call through the table of `IMiddleware` costs what
    a wrapper through an interface costs, 6.8 ns measured for one and 11.4 ns for two inside each other
    ([choices 2936 to 2942](../../decisions/2026-12-06.md#async-methods-of-an-interface)): five links some
    30 ns, where an answer of the table of HTTP has at most 6 µs of the processor (1,350,000 answers a second
    on 8 cores, [Servers](../../../benchmarks/server.md#http)), so about 0.5%. The other way is a chain of
    types, as tower's: each link a type parameter of the one around it, every call a call of its type, which the
    compiler can put in place. It needs a method with a type parameter in an interface of `std`, asked for only
    after `where` (the language has them only in its own, [`fields.md`](fields.md#what-the-language-gains)), and
    it changes the type of the app with each link, so a link added under an `if` needs a type for either way.
    Taken: the table (choice 3622). It is not measured while it is built: the two, the chain of types written by
    hand as the compiler would make it, with 1, 5 and 10 links on the table of HTTP, are measured with the modules
    before the preview ([choice 3310](../../decisions/2026-12-11.md#the-start-of-the-part-of-cryptography)); if
    the table costs more than 1% of an answer with five links there, the chain of types is proposed again, with
    what the language would gain for it.

18. **A link gives the rest of the pipeline a filter; it keeps no callback.** What ASP.NET Core does with
    `OnStarting`, a header added just before the head of the answer goes, and with a body it wraps, a compression
    of the answer, a link does with a filter it gives the answer for the time of its `next`:

    ```sg
    public interface IAnswerFilter {
        void starting(ref this, ref AnswerHead head)
        async Result<void, IoError> writeAsync(ref this, read byte[] part, ref IAnswerSink to)
        async Result<void, IoError> flushAsync(ref this, ref IAnswerSink to)
        async Result<void, IoError> endAsync(ref this, ref IAnswerSink to)
    }

    return await next.runWithAsync(ref ctx, new Gzip(level))
    ```

    The answer then goes through the filter: its head when it begins, each part as it is written, a flush, its
    end; when `next` returns, an answer begun and not ended is ended through it, and the filter is let go of. The
    filter is a value the answer owns, not a variable of the link lent to it, since the context names no lifetime
    that would hold such a borrow (choice 3660); a request with a filter allocates it once. An answer not begun
    when `next` returns, as the one to an error, goes without it (choice 3661). What ASP.NET Core does in
    `OnCompleted` is written after `next`. A request with no filter pays one test of a length when its answer
    begins.

35. **The order of the links, written down.** *Choice 3586.* The page of the middleware gives each link of `std`
    its place ([part 8, proposal 1](http-middleware.md#the-order)), and the start refuses a link out of it
    (choice 3106), from the first link of `std`, in part 8 (choice 3664); until then the page of the framework
    writes the order, and the start refuses a link of `useBeforeRouting` added after one of `use` (choice 3663). The places, beside the place ASP.NET Core's documentation gives each, are those of [the
    inventory](aspnetcore-inventory.md#the-order-of-the-middleware): the log of requests around everything
    ([choice 3813](../../decisions/2026-12-19.md#the-log-health-and-the-defaults)), then the answers of errors; before the endpoint
    is found, forwarded headers, the host and the path taken off in front; then HSTS, HTTPS, the headers of
    security and the networks taken, CORS, authentication, the language of the request, the protection against
    other sites, authorization, sessions, limits on rate, timeouts, compression, caching ([choice
    3833](../../decisions/2026-12-20.md#the-cache-of-answers)), the program's links,
    the links of the groups, the filters of the endpoint (part 7) and the endpoint. Files are a route, so they
    pass every link. The site writes the order on the page of the framework, as .NET writes it.

## Errors

19. **An error says the answer.** Endpoints and links give back `Result<_, HttpError>`:

    ```sg
    public open union HttpError {
        Problem(Problem problem)        // an answer the program chose: 404, 409, 422 ...
        Json(JsonError error)           // a body that did not read: 400 or 422
        Io(IoError error)               // the connection, a file, a limit
    }
    ```

    `try` turns a `JsonError` and an `IoError` into it, by [error
    conversion](../../rules/errors.md#error-conversion); the readers of a form, a query and a route (part 7) and the
    errors of `std` that a program meets in an endpoint (a database's, part 10) get variants as their parts are
    built. *Its being `open` was decided before the part started ([choice
    3148](../../decisions/2026-12-08.md#growing-without-breaking)):* a `match` on an `HttpError` outside `std` ends
    with `_`, so these variants break no program. An error of the program's own type is turned by the program,
    `HttpError.status(404)`, `HttpError.problem(...)`. The framework answers an error given back before the answer
    has begun, as [part 5, proposal 3](http-server.md#the-server) answers one of the application: a `Problem` as it
    says, a `Json` 400 or 422 (proposal 20), an `Io` 500, but an `Io` of a client that has gone gets no answer, as
    part 5 counts it. Once the answer has begun, the connection is cut. A panic ends the task of the connection
    alone (choices 2619 to 2634). Each answer is a problem of [proposal 20](#errors); a body too long for its reader
    is 413. A form or a body of parts the server refuses, and a body past the server's limit, are answered by the
    server itself as a line of text, before the endpoint is given an error ([choice
    3677](../../decisions/2026-12-17.md#the-answers-of-the-framework-as-problems)).

20. **The answers of errors are problems of RFC 9457.** *Decided before the part started ([choice
    3093](../../decisions/2026-12-08.md#checks-of-what-a-request-sent)).* Every error the framework answers, its
    own (404, 405, 413, 415, a body that did not read) and the program's, is `application/problem+json`, as
    ASP.NET Core writes it with `AddProblemDetails`, or one line of text for a client whose `Accept` takes no
    JSON. RFC 9457 sets the members `type`, `title`, `status`, `detail` and `instance`; it does not set a member
    for the errors of a request, and gives one only as an example, in its section 3. The framework writes that
    example's shape:

    ```json
    {
      "type": "https://sg-lang.org/problems/invalid-request",
      "title": "The request has values that are not taken.",
      "status": 422,
      "detail": "The body does not read as the type the endpoint asks for.",
      "instance": "/orders",
      "traceId": "4bf92f3577b34da6a3ce929d0e0e4736",
      "errors": [
        { "pointer": "#/lines/2/price", "code": "wrongKind", "detail": "must be a number" },
        { "pointer": "#/email", "code": "email", "detail": "is not an address" }
      ]
    }
    ```

    - **The status.** A body that is not JSON, or is cut short, is a 400, with no list: the request itself did
      not read. A body that reads as JSON but whose values are not taken, a text where the type has a number or
      a check of [proposal 21](#errors) that fails, is a 422, which RFC 9110 gives to content that reads but
      cannot be done, and which RFC 9457's example gives. A value of the query, the route or a header that is
      not taken is a 400 with the list, since it is not content. ASP.NET Core answers 400 in each case.
    - **The place of an error.** A value of the body, JSON or a form, is placed by `pointer`, a JSON Pointer
      (RFC 6901) in the names the client sent, those of `as "name"` included. A value of the query or the route
      is placed by `"parameter": "page"`, one of a header by `"header": "if-match"`, the names JSON:API gives
      them, since RFC 9457's pointer is for the content alone.
    - **The type.** `about:blank` says nothing more than the status, and defines no member, so the answer of
      a request whose values are not taken has a type of its own, an address of `sg-lang.org` whose page says
      what `errors`, `pointer`, `parameter`, `header` and `code` are (RFC 9457 asks that an address of a type
      opened by a person shows such a page). Every other answer of the framework is `about:blank`, its `title`
      the words of its status. A program gives its own `type` to its own problems.
    - **What is written.** `instance` is the path, never the query, which may hold a token. `errors` lists each
      error with its place, its code and its message ([choices 3079 to
      3081](../../decisions/2026-12-07.md#attributes-of-a-field-for-json)); the message is English, or in the
      language of the reader once [`localization.md`](localization.md) is built. No value from the request is
      written back, where ASP.NET Core writes `The value 'abc' is not valid`. A 500 says nothing of the error: it
      is written in the log with the trace, and the client is given the trace.
    - **How many.** All the errors are gathered into one answer, up to 100; at the hundredth the reading stops,
      so a list of a million wrong items does not make an answer of a million errors. ASP.NET Core stops at 200
      (`MaxModelValidationErrors`).

    ASP.NET Core's answer of the same kind is `ValidationProblemDetails`. Its envelope is the same; its `errors`
    is its own shape, not RFC 9457's example: a map from the path of a property of C# to its messages,
    `{"Lines[2].Price": ["The value 'abc' is not valid."]}`, with no code and the value written back. A
    program's `Problem` has the members above and may add its own, a type of the program that names
    `IEncodable`.

    *Built on 17 December 2026 ([choices 3670 to 3675 and
    3677](../../decisions/2026-12-17.md#the-answers-of-the-framework-as-problems)):* a code is the name of the
    `DecodeError` in camelCase (`wrongKind`) or a check's own; `Problem` has `type` and `instance` beside its
    status and words, is made with `Problem.create`, and `problem.add(name, value)` adds a member, a name the
    framework writes being a panic; a client whose `Accept` takes neither `application/problem+json`,
    `application/json` nor `*/*` is answered a line of text, one with no `Accept` JSON. The page of the type is
    [`sg-lang.org/problems/invalid-request`](../../../website/docs/problems/invalid-request.md). The members
    `parameter` and `header` come with the readers of the query, the route and the headers, in part 7.

21. **A type checks what was read.** *Decided before the part started ([choice
    3092](../../decisions/2026-12-08.md#checks-of-what-a-request-sent)).* A type that names `IValidatable`
    writes one method,

    ```sg
    struct SignUp : IDecodable, IValidatable {
        string name
        int age
        string email

        public void validate(read this, ref Checks check) {
            check.length("name", this.name, 1, 100)
            check.range("age", this.age, 13, 120)
            if !this.email.contains("@") {
                check.fail("email", "email", "is not an address")
            }
        }
    }
    ```

    and the `decode` that the compiler makes ([`fields.md`](fields.md#reading)) calls it once the fields are read,
    so every way a value comes in, a body, a form, a query, the settings, a row, checks it, and what it finds are
    errors of reading, with their codes, places and messages, all of them gathered ([proposal 20](#errors)). Each
    `check` adds its error and goes on to the next line. A field that did not read leaves no value to check, so
    `validate` is called only when every field has read: a client is told first of the values that did not read,
    then, once they read, of those that fail a check, as ASP.NET Core calls `IValidatableObject` only when its
    properties are valid. A rule over two fields is written the same way. A name given to `check` is a field's, and
    its place is written in the name the format reads (`as "name"`, [`fields.md`](fields.md#words-on-a-field)). This
    is a check of what comes in, not a rule that every value of the type holds: a program that builds a `SignUp` is
    not checked. The rule on every value, a word in front of a field (`range(13, 120) int age`, [deferred by choice
    3084](../../decisions/2026-12-07.md#two-words-on-a-field-again)), is not needed for the framework to start and
    waits; it can come later beside this, its failures errors of reading too. *Built on 16 December 2026 ([choices
    3665 to 3669 and 3676](../../decisions/2026-12-16.md#the-errors-of-the-framework)):* `Checks` has `fail`, `length`,
    which counts characters, and `range`; a failure is `DecodeError.Failed`, given to the decoder by
    `IDecoder.check`, and in JSON placed by a pointer beside its path. A name in `validate` that is no field the
    struct reads is an error of the compiler, one made while the program runs a panic. *On 17 December 2026
    ([choice 3703](../../decisions/2026-12-17.md#the-checks-of-every-value-of-one-reading)):* a value inside a
    struct that read and fails a check of its own is a value all the same, so the struct that holds it is checked
    too, at every depth: one request, and one start of a program, is told every check that fails. The
    `validate` of a struct is still called only when each of its own fields has read.

22. **In development, the error is shown.** When the environment ([proposal 27](#settings)) is `development`, the
    answer of a 500 says the error and where it was given back, as ASP.NET Core shows its page of exceptions
    there. In any other environment, and by default, it does not. *Built on 17 December 2026 ([choice
    3673](../../decisions/2026-12-17.md#the-answers-of-the-framework-as-problems)):* the `detail` of the 500 is the
    text of the error. Where it was given back is not said: a `Result` does not carry the place of its
    `Error(...)`, which would ask a feature of the language.

36. **A shaper of problems.** *Choice 3596.* An app is given values of a type that names `IProblemShaper`, run in
    the order given on every problem before it is written:

    ```sg
    public interface IProblemShaper {
        void shape(read this, ref Problem problem, read HttpContext ctx, read HttpError error)
    }
    ```

    It adds members (the version of the API, a code of the program's), or turns an error of a program's variant
    into its status and `type`, as `CustomizeProblemDetails` and `IProblemDetailsWriter` do. It cannot write a
    value of the request back where proposal 20 does not, and it cannot take `traceId` out. *Built on 17 December
    2026 ([choice 3675](../../decisions/2026-12-17.md#the-answers-of-the-framework-as-problems)):* given with
    `app.shapeProblems(shaper)`, a value as a filter is, run in the order given once `instance` is set;
    `traceId` and `errors` are written after it.

## Settings

23. **One struct, from several sources, each over the one before.** *The names in the environment were decided
    before the part started ([choice
    3101](../../decisions/2026-12-08.md#settings-in-the-environment)).*
    `host.settingsAsync<T>()` reads the program's settings into `T`, any type that names `IDecodable`, through
    [`fields.md`](fields.md#what-uses-it), from:
    1. `settings.json` in the working folder, and `settings.{environment}.json` over it, as ASP.NET Core reads
       `appsettings.json`;
    2. the environment: the program's name and the path of a field, in capitals, with `__` after the name and
       between levels and `_` between words, so `SHOP__DATABASE__MAX_CONNECTIONS` is `database.maxConnections`,
       `SHOP__PAGE_SIZE` is `pageSize`, and an item of a list its number, `SHOP__ADMINS__0`;
    3. the command line: `--database.maxConnections=20`;
    4. in a test, what the test gives ([proposal 32](#the-server-in-memory)).

    A field that is a `T?` or has a default written may be left out of all of them, and any other is an error at the
    start when none sets it, never a `0` or a `""` ([choice 3155](../../decisions/2026-12-08.md#zero-values)). A
    name under the program's name that is no setting is an error, so that `SHOP__DATABSE__PORT` fails at the start,
    where ASP.NET Core passes over it and the program runs with the default.

    The program's name is a level of its own, `SHOP__` and not `SHOP_`, so that what a platform sets is never
    under it. Kubernetes gives every container variables for each service beside it, for a service named `shop`
    `SHOP_SERVICE_HOST`, `SHOP_SERVICE_PORT`, `SHOP_PORT=tcp://10.0.0.11:80` and `SHOP_PORT_80_TCP_ADDR`, and
    none of them begins with `SHOP__`. Read under `SHOP_`, they would stop the program at its start, as they stop
    Confluent's images of Kafka, which read every variable that begins with `KAFKA_` as a setting, beside a
    service named `kafka`.

    *Built on 17 December 2026 ([choices 3679 to 3683, 3692 to
    3696](../../decisions/2026-12-17.md#the-settings-of-a-program)):* `try await host.settingsAsync<T>()`, awaited
    since it reads files. A struct and a map are laid over one another member by member, and a list a source
    gives takes the place of the whole list; a name of the environment is matched from the name of the field
    (`maxConnections` is `MAX_CONNECTIONS`), and a key of a map is read back the other way (`FREE_TIER` is
    `freeTier`); every word `--path=value` before a lone `--` is a setting. What a test gives comes with
    [the server in memory](#the-server-in-memory).

24. **A file of settings may hold comments,** and a comma after the last item, as .NET's do. JSON gains the
    options (`JsonOptions.comments` and `trailingCommas`, choice 3688, built), off by default, and the reader of settings alone turns it on: a body of a
    request is read as RFC 8259 writes it ([`json.md`](json.md#not-taken)).

25. **An error of a setting says where it came from, and never its value:**

    ```text
    settings.json: $.database.port: must be a whole number (line 4, column 17)
    environment SHOP__DATABASE__PORT: must be a whole number
    command line --pageSize: must be a whole number
    settings.production.json: $.pageSize: must be from 1 to 500 (line 2, column 17)
    environment SHOP__DATABSE__URL: is no setting
    $.database.url: is missing
    ```

    The settings are read and checked (proposal 21) where `start` asks for them, before anything listens; every
    error is written, and the program ends with 1, so a deployment with a wrong setting fails at once and not at
    its first request. *Built on 17 December 2026 ([choices 3689 and
    3693](../../decisions/2026-12-17.md#the-settings-of-a-program)):* `SettingsError` holds the lines, in
    `AppError.Settings`; a value of a file is told with its path, its line and its column, a variable and a word
    of the command line by their names, and a field no source sets by its path alone.

26. **Secrets.** A setting is read from a file when its variable ends in `_FILE`:
    `SHOP__DATABASE__PASSWORD_FILE=/run/secrets/db` sets `database.password` to the text of that file, without its
    last line break, as the images of PostgreSQL read theirs, and as Docker and Kubernetes hand secrets over; a
    field whose own name ends so, `logFile`, is set by its variable, `SHOP__LOG_FILE`, as any other is (choice
    3696, built). A
    field of the type `Secret` holds its text and writes `***` wherever it is written, `$"{settings}"`, the log,
    JSON; `reveal()` lends the text to the call that needs it, and its bytes are written over when it ends. A
    program that logs its settings at the start writes no password.

27. **Read once.** Settings are read at the start and do not change while the program serves: a program never
    holds two versions of them at once. A change is taken by a restart, or by [the reload of part
    5](http-server.md#several-processes), which starts new workers once the server's slice 5 is built, after the
    preview (choice 3623). The environment is named by
    `SHOP__ENVIRONMENT`, or by `--environment=development` on the command line (choice 3686, built),
    `production` by default; `development` and `test` are the other two the framework knows. Its name is
    letters, digits, `-` and `_`, as it is a part of the name of a file, and any other is an error of the
    start (choice 3697, built).

28. **The server's own settings come from the same sources.** The section `server` (its addresses, its limits,
    its times to stop) is read into the options of [part 5](http-server.md#limits) before `start` is called, so
    an operator changes a limit with a variable, `SHOP__SERVER__LIMITS__MAX_BODY_BYTES`, without a new build
    (choice 3690, built): `urls`, the addresses, `http://host:port` with `;` between two and `*` for every
    address (choice 3701); `limits`, every field of `HttpOptions` and, under `http2`, of `Http2Options`;
    `shutdownTimeout` and `drainDelay`; and `maxConnections` (choice 3699). A time is written with its unit,
    `25s`, as a `Duration` of the program's own settings is (choice 3700). `HttpApp(host, state)` begins
    `app.server` from the section, so a program that sets one in `start` wins over all of them, field by field,
    and reads what an operator set (choice 3698): it sets `app.server`, the options of `HttpServer`, and asks
    for its listeners with `app.listen(address, options)` and `app.listenUnix(path, options)`, bound when the
    application runs (choice 3656); `urls` is then not used, which the log says in a warning (choice 3702). With
    none, the server listens on `localhost:8080`; in a container it is given `SHOP__SERVER__URLS`. A certificate
    is not read from the settings, so an address of `https://` is an error of the start; the processes of the
    server come with its slice 5 (choice 3623). The host keeps the sources of the settings, read once, and the
    section and the program's own settings are read from them (choice 3698). The log says where each listener
    is and in which environment, and one that does not bind ends the run with an error.

## Start and end

29. **The order of a start.** The settings of the server are read, the log is set, `start` is called, which
    reads and checks the settings of the program (`host.settingsAsync<T>()`), the listeners are bound, the work in the background starts, and the
    server takes connections; the log says where it listens and in which environment. An error anywhere before
    the server takes connections is written and ends the program with 1, and what `start` made is let go of.

30. **Work in the background.** `host.addBackground("mailer", work)` adds a value of a type that names
    `IBackgroundService`, under the name the log calls it (choice 3710: SG keeps no name of a type while a
    program runs, and a log that cannot say which of three works failed is of little use); a name two works
    share is an error of the start:

    ```sg
    public interface IBackgroundService : ISendable {
        async Result<void, AppError> runAsync(read this, read CancellationToken stopping)
    }
    ```

    Each runs as a task of the host from the start until it ends or its token is cancelled. One that gives back an
    error, or panics, is written in the log and stops the program gracefully, which ends with 1, as ASP.NET Core
    stops its host by default since .NET 6 (and ends with a code that is not 0 since .NET 11): a worker that died
    quietly beside a server that still answers is a fault found late. One that ends with `Ok` leaves the program
    as it runs.

31. **The order of an end.** On `SIGTERM`, Ctrl-C or the token of `runAsync`: `ctx.stopping` is cancelled, the
    server stops as [part 5, proposal 20](http-server.md#stopping-gracefully) sets out (the time for requests, then
    their tokens), then the tokens of the work in the background are cancelled and each is awaited within the
    time left, since a request still served may have needed it, and last the state of the program is let go of.

    *The time (choice 3708).* One time holds the whole end, `server.shutdownTimeout` (25 s), as .NET's
    `HostOptions.ShutdownTimeout` does: the requests first, and the work in the background what is left of it,
    a second at least. A work that has not ended by then is named in the log and the program ends with 1 at
    once: a task is not stopped from outside, and a program that waits for one for ever is not restarted.

    *The state (choice 3709).* It is let go of by ownership, with nothing new to name: when the server and the
    work have ended, the last share of the state ends, its fields are dropped, the newest first, and `dispose`
    runs. An end that awaits (a goodbye to a database) is the tail of a work in the background, which waits for
    its token and then closes: the work ends after the server, so no request still needs what it closes. No
    type of `std` asks for more today; the source of connections of [`sql.md`](sql.md) is looked at again when
    it is built.

    *With no server (choice 3707).* A program with no HTTP, a worker that reads a queue, runs the same host,
    `AppHost.runAsync(start, "MAILER", args)`, with its settings, its work in the background and its end; its
    `start` gives nothing back, and of the section `server` it reads `shutdownTimeout` alone. It runs until it
    is stopped, also when all its work has ended, as .NET's host does: a work that is the whole of a program
    calls `stop()` as it ends, as the worker of .NET's pages calls `StopApplication()`.

37. **A clock.** *Choice 3593.* `host.clock` is the time the framework and its links read: limits on rate,
    sessions, the lives of cookies and tokens, the cache of answers, the time of a request, the health of a
    check. It is the system's in production, `Clock.system()`. A test of [the server in
    memory](#the-server-in-memory) gives `TestHost { clock = Clock.manual(start) }` and moves it
    (`clock.advance(Duration.fromSeconds(14 * 86400))`), so a cookie that runs out in 14 days is
    tested in a moment, as with .NET's `FakeTimeProvider`. A program reads it too, where its own rules follow
    time. `Clock` is one struct of `std.time`, not an interface (choice 3641): `utcNow()` and `instant()` read it,
    and a clone is the same clock, so the clone the framework holds moves with the test's; `advance` is a panic
    for the system's clock and for a span that is negative (choice 3658).

38. **The program stops itself, and work waits for the start.** *Choices 3595, 3705 and 3706.* The host is lent to
    `start` alone, so what a program keeps of its own life is a value it copies where it needs it,
    `host.lifetime.clone()`, an `AppLifetime`, as a service of .NET is given `IHostApplicationLifetime`: a field
    of a work in the background, of the state, of an endpoint. `life.stop()` begins the end of proposal 31 from
    inside, from an endpoint of administration or a background work that finds the program cannot go on
    (`StopApplication`); the code that called it goes on, and is stopped with the rest.
    `await life.startedAsync(stopping)` waits until the server takes connections (`ApplicationStarted`), before
    a work begins what needs the server: `Ok` then, and `Error(Cancelled)` when the token is cancelled first. It
    is a call and not a token, since a work waits for the start or for its own end, whichever comes first, and
    one token is one of the two.

## The server in memory

*After the preview, if it is asked for, and as a library: nothing is added to the language or to the compiler for a
test ([choice 3711](../../decisions/2026-12-17.md#nothing-of-the-language-for-a-test)). What follows is the
proposal it would be built from.*

32. **A test runs the program's own start, against the real server, in memory.**

    ```sg
    test "an order is placed and read back" {
        var server = try TestServer.startAsync(start, "SHOP", TestHost {
            settings = "{ \"database\": { \"url\": \"memory:\" } }"
        }).wait()
        var client = server.client()
        var placed = try client.postJsonAsync("/orders", NewOrder { customer = "Ada" }).wait()
        assert(placed.status == 201)
        var got = try client.getAsync(placed.header("location") ?? "").wait()
        var order = try got.json<Order>()
        assert(order.customer == "Ada")
        try server.stopAsync().wait()
    }
    ```

    `TestServer.startAsync` does what `runAsync` does, with the environment `test`, the test's settings over the
    program's, and no listener; each client is a connection over a stream of two ends in memory,
    `MemoryPipe.pair()`, a type of `std` as Go's `net.Pipe` is (choice 3632; .NET's `MemoryStream` is a buffer
    that runs one way, so its name would mislead), handed to the
    server by [`serveConnectionAsync`](http-server.md#listeners-and-transports), so a request of a test passes
    through the parser, the limits and the stop of the server a client meets. ASP.NET Core's `TestServer` is a
    server of its own and runs none of Kestrel's code. A client sends requests and reads answers (a status,
    headers, a body, JSON read into a type), and keeps cookies when asked; `server.connectAsync()` gives the
    client's end of a stream, for a test that writes bytes no client would. Tests run side by side, each with its
    server. A test waits for its tasks with `.wait()`, as every test does: a `test` block does not await.

33. **A test that wants services of its own builds the state itself.** There is no container to replace a service
    in; a program that wants a fake one in a test writes its start in two: one function makes the state, and one
    builds the app from a state, which the test calls with its own:

    ```sg
    async Result<HttpApp<Shop>, AppError> start(ref AppHost host) {
        var settings = try await host.settingsAsync<ShopSettings>()
        return build(host, new shared Shop { settings = settings, db = try await DbSource.openAsync(...) })
    }

    Result<HttpApp<Shop>, AppError> build(read AppHost host, shared Shop shop) { ... }
    ```

39. **An endpoint tested without a server.** *Choice 3601.* A test makes a context
    from a request written in memory, and calls an endpoint as a function; its answer is a value of its type,
    looked at with no HTTP between:

    ```sg
    test "a tenant is found" {
        var ctx = TestContext.get("/api/tenants/7")
        var answer = try getTenant(TenantKey { id = 7 }, tenants, ref ctx.context).wait()
        assert(answer.value.name == "north")
    }
    ```

    `TestContext.post(path, body)` gives a body, `withUser(user)` a user, `withClock(clock)` the clock; what the
    endpoint wrote through `ctx.response` is read back from `ctx`. `TestContext` is a type of the library as any
    other, of which the compiler knows nothing. A handler of the minimal APIs of ASP.NET Core is tested this way, a
    method that gives `TypedResults`.

## What changes for a program today

- A server is written as a function that builds it, on `HttpApp`. The server of the trials is written again on
  it and kept beside those on `HttpServer` and on `HttpConnection`, so that the measurements of the modules
  measure the cost of each layer.
- `HttpConnection` and `HttpServer` stay beneath it, for a program that wants them.
- JSON gains the option of comments, off by default.
- The site gains a page of the framework: the program, the context, middleware, errors, settings, start and end.
  The page of HTTP points to it, and so does the part of the page of tasks on writing a server.

## Not taken

- **A container of services** (ASP.NET Core's): the services are fields of the state, made in `start` in the
  order a program writes. A container finds them while the program runs, and its mistakes, a service missing or
  one that lives for a request held by one that lives for the program, are found then too. What it gives an
  endpoint, a service asked for by its type, comes later without it, found when the program is compiled
  ([proposal 3](#the-program)).
- **A context generic in the program's state,** `HttpContext<S>`, with a package's link asking
  `where S : IHasUser`: every link and every endpoint would be generic, and interfaces would need type
  parameters, which the language does not have. A link holds what it needs, and items carry what it finds for
  the rest.
- **Items with one value for each type** (axum's `Extensions`, ASP.NET Core's `Features`): a program gives the
  key, as ASP.NET Core's `Items`, so that two values of one type are kept, and reads back what it set under it
  (choice 3718).
- **A context reached from anywhere** (`IHttpContextAccessor`, kept in an `AsyncLocal`): the context is given,
  so a function that uses it says so in its signature.
- **Callbacks kept until the answer starts or ends** (`OnStarting`, `OnCompleted`): a link lends a filter for the
  rest (proposal 18), and writes after `next` what comes after.
- **Exceptions that answer** (`BadHttpRequestException`, a filter of exceptions): an error is a value.
- **A body read whole, or in place, by the framework** (choice 3618): a body is read as a stream, as JSON into a
  type or as a form, and a program that wants it in place reads it into a list of its own.
- **Settings read again when a file changes** (`IOptionsMonitor`): a program whose settings change under it while
  it serves has two of them at once.
- **A page of errors with the code and the stack anywhere but in development.**
- **A test server that is not the server** (ASP.NET Core's `TestServer`): the real one, in memory.
- **A `test` block that awaits, and a maker of a context that a `test` block alone calls** ([choice
  3711](../../decisions/2026-12-17.md#nothing-of-the-language-for-a-test)): nothing is added to the language or to the
  compiler for a test. A test waits for its tasks with `.wait()`, and what makes a context for a test is a function
  of a library.
- **A startup found by its name** (a `Startup` class with `ConfigureServices`): the start is a function given to
  `runAsync`.
- **Models, views and controllers, and pages made from templates** ([the foundation](README.md#how-the-work-is-done)).
- **Sessions kept in memory by default:** sessions are a link of part 8, with a store.

## What the language gains

- **`Items`, a collection that keeps values of any type under keys** (proposal 11; built, [choices 3719 to
  3724](../../decisions/2026-12-17.md#items)), which any program makes,
  and under it **a record of a type**: the compiler writes, once for each type a program keeps in one, its size,
  its alignment and what lets a value of it go, and the address of the record tells two
  types apart. It is not reflection: nothing of the fields, the names or the methods of the type. It is, for a
  type, what the record of an async function kept as a value is for a function
  ([`async-function-values.md`, proposal 3](async-function-values.md#the-value)).
- **`IValidatable`**, an interface of the language beside the two of `fields.md`, whose `validate` the `decode`
  that the compiler makes calls (proposal 21).
- **Only if the measurement of proposal 17 asks for it:** a method with a type parameter in an interface of
  `std`, asked for only after `where`.

The rest is code of `std` over what the parts before it add: the code made from fields (settings, forms, the
body), JSON, the server, and the lent async function that `start` is given as.

## What it costs, and how it is measured

*Nothing is measured while the part is built (choice 3622): what follows is measured with the modules before the
preview ([choice 3310](../../decisions/2026-12-11.md#the-start-of-the-part-of-cryptography)), unless a slice meets
a bottleneck too large to pass.*

- **The framework's own cost:** an `HttpApp` with no middleware and one endpoint answers at most 2% slower than
  an `IHttpApplication` written bare that matches the same path by hand; the table of HTTP gains the three
  layers, `HttpConnection`, `HttpServer` and `HttpApp`.
- **A link:** the chain through tables against the chain of types written by hand, with 1, 5 and 10 links that
  do nothing (proposal 17); then each link of part 8 on its page.
- **Allocations:** none for a request on the common path after a connection's first requests, a link and an item
  included. This one is a test, built with the slices: it serves 10,000 requests and counts.
- **Memory:** the size of a context, in each connection, written in the ceiling of [part 5, proposal
  11](http-server.md#limits).
- **The start:** the time from the start of the process to its first answer.
- **At the end,** in [`benchmarks.md`](benchmarks.md): one program of a few endpoints, with a log
  of requests, authentication and CORS, JSON in and out, against ASP.NET Core's minimal API, axum, Go's
  `net/http` with chi and http.zig, on Linux; the time to start against ASP.NET Core with and without native AOT.
  Each rival's program is built from its framework's own template or examples, the source and its commit written
  beside it, and the load is given by known tools ([its proposal 9](benchmarks.md#the-rules), choice 3634). A
  file sent by the system is not one of its cases (choice 3623).

## The slices

*Out of `std` ([choice 3838](../../decisions/2026-12-20.md#what-std-gives-and-what-leaves-it)): what was built of the framework is kept at the tag `archive/http-framework`, from which a package takes it, and no more of it is built in `std`. `std.http` keeps one contract of a handler, `IHttpApplication` ([choice 3839](../../decisions/2026-12-20.md#what-std-gives-and-what-leaves-it)).*

1. **The application and the context:** *Built on 16 December 2026: the context's part first (choices 3635 and
   3648 to 3653), then the rest (choices 3654 to 3659).*
   `AppHost` with its environment and its clock, `start` and `runAsync`,
   `HttpApp`, the framework's fields of the server's context (choice 3621), the parts of the request the server
   does not give yet, the two tokens as built, the trace, `abort`, the reader of lists and their weights; until
   part 7 builds routing, an app ends its pipeline in one `IEndpoint` of its own. The server of the trials on it.
2. **The pipeline:** *Built on 16 December 2026 (choices 3660 to 3664): the filter given as a value, the order
   written on the page of the framework and checked with the first link of `std` in part 8.*
   `IMiddleware`, `Next`, links before routing, the filter of an answer, the order of the links
   of `std` written and checked.
3. **Errors:** *Decided on 16 December 2026 (choices 3665 to 3676), in two pull requests, and built: the first,
   `IValidatable` with its checks and the JSON Pointer of an error, the same day; the second, the answers of RFC
   9457, the shaper and development's 500, on 17 December (choice 3677).* `HttpError`, `AppError`, problems of RFC
   9457, the shaper of problems, development's answer, and `IValidatable` with the reading of
   [`fields.md`](fields.md#the-slices).
4. **Settings:** *Decided on 17 December 2026 (choices 3678 to 3690), in three pull requests; the first, the
   options `comments` and `trailingCommas` of JSON, `Environment.names()` and `Secret`, and the second, the
   reader, `host.settingsAsync<T>()` (choices 3692 to 3696), and the third, the server's own settings (choices 3698 to 3702), built the same day.* The
   sources, comments in the file, names in the environment, the command line, `Secret` and
   `_FILE`, the check at the start, the server's own settings.
5. **Start and end:** *Decided on 17 December 2026 (choices 3705 to 3710), and built the same day in two pull
   requests: the first, the host's part, `IBackgroundService`, `host.addBackground`, `AppLifetime` and the
   program with no server, `AppHost.runAsync`; the second, the server's part, `HttpApp.runAsync` running the
   work beside the server.* Work in the background, `life.startedAsync` and
   `life.stop()`, the order of an end, the state
   let go of. The start run in each worker of several processes comes with the server's slice 5, after the
   preview (choice 3623).
6. **The server in memory:** *After the preview, if it is asked for, as a library with nothing of the compiler
   ([choice 3711](../../decisions/2026-12-17.md#nothing-of-the-language-for-a-test)).* `MemoryPipe`, `TestServer` and its
   client, `TestContext`, and the clock a test moves. `TestServer` takes the steps of the start of a run, the links
   of `useDefaults` and the folders of `files`, and the fuzzers of `std.http` serve through it then
   ([choice 3822](../../decisions/2026-12-20.md#beside-the-files)).
7. **The rest of the request and the answer:** *As ASP.NET Core has them (choice 3712), in two pull requests;
   the first, every value of the query, the cookies of a request and of an answer, `deleteCookie` and the
   redirects (choices 3713 to 3717), built on 17 December 2026; the second, items under the keys a program gives
   (choices 3718 to 3725), built on 17 December 2026.* The query, cookies, `deleteCookie` and the redirects, items
   with the record of a type.

Each slice is tested interpreted and compiled, under the sanitizers, and what reads input from outside (the query,
cookies, settings) is fuzzed. None is measured while it is built (choice 3622).
