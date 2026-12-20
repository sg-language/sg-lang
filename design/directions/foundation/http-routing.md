# HTTP routing

*Part 7 of [the foundation](README.md). Written on 7 December 2026, before any of it is built. Nothing here is
decided until the part starts and this page is gone over together (choice
[3069](../../decisions/2026-12-07.md#the-tagline-and-the-foundation)); the proposals are numbered on this page,
and get the numbers of choices then. Some were decided before, on 8 December 2026, each marked where it stands:
the template, the case of a path and the slash at its end (proposals 1 to 3, choices 3098 to 3100), the shapes of
an endpoint (proposal 9, choice 3096), a description of the API as the last slice (proposal 15, choices 3102 and
3103), and what a query and a link may leave out (proposals 7 and 14, choice 3155). It sets out how a request finds
its endpoint, what an endpoint asks for and gives, and the links made from a route, inside [the
framework](http-framework.md) of part 6; middleware ready to use is part 8. [The inventory of ASP.NET Core](aspnetcore-inventory.md) added proposals 16 to 22 on 16 December 2026 and changed 13 to 15 (choices 3587, 3592, 3594, 3596 and 3598 to 3603, [the record](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core)). The first slice decided proposals 4 to 6 and how a route is added until the second (choices 3726 to 3729, [the record](../../decisions/2026-12-18.md#templates-and-the-tree)). The groups of the third slice decided proposals 12, 18, 19 and 22 (choices 3764 to 3767, [the record](../../decisions/2026-12-19.md#groups-of-routes)). The description of the API, the last slice, was put off as it began (choice 3798, [the record](../../decisions/2026-12-19.md#the-description-of-the-api-put-off)).*

**On this page:** [What it is for](#what-it-is-for) · [Where SG stands](#where-sg-stands) ·
[How others do it](#how-others-do-it) · [Templates](#templates) · [Finding the endpoint](#finding-the-endpoint) ·
[What an endpoint asks for](#what-an-endpoint-asks-for) · [What an endpoint gives](#what-an-endpoint-gives) ·
[Groups and what a route says](#groups-and-what-a-route-says) ·
[Links made from a route](#links-made-from-a-route) · [Versions of an API](#versions-of-an-api) ·
[A description of the API](#a-description-of-the-api) ·
[Not taken](#not-taken) ·
[What the language gains](#what-the-language-gains) · [What it costs](#what-it-costs-and-how-it-is-measured) ·
[The slices](#the-slices)

## What it is for

A program of a hundred endpoints says, for each, which requests it answers, what it reads from them and what it
gives back, and the rest is the same for all: the path matched, its values read into numbers and checked, a body
read, an answer written, the wrong method told apart from the wrong path. Written by hand in each endpoint, it is
most of the code, and the place where an endpoint forgets a check.

The aim: an endpoint is a function whose parameters say what it asks for and whose result says what it gives; a
route is a method, a template and that function; a request finds its endpoint in time that follows the length of
its path and not the number of routes, and allocates nothing; two routes that could take the same request are an
error when the program starts, not a surprise in production; and a link to an endpoint is made from its route, so
a template changed in one place changes every link.

## Where SG stands

- There is no router. The server of the trials compares the target with `==`; a program of many endpoints writes a
  chain of `if`s, splits the path itself and reads each value with `long.parse`.
- What part 7 is built from: an async function kept as a value
  ([`async-function-values.md`](async-function-values.md)), whose sketch of routing this page takes up; code made
  from the fields of a struct ([`fields.md`](fields.md)), which reads the values of a route, a query and a body into
  the types an endpoint asks for; JSON ([`json.md`](json.md)); and the context, the pipeline, the errors and the
  checks of [part 6](http-framework.md).
- The language has no overloads ([what is deferred](../../deferred.md)) and no type parameters in any number, so a
  router cannot take a function of any signature, as ASP.NET Core and axum do; it takes functions of a few shapes,
  each a method of its own name.

## How others do it

| | Templates | Finding the endpoint | Two routes that could match | What an endpoint asks for | Links |
|---|---|---|---|---|---|
| ASP.NET Core | `/orders/{id:int}`, `{id?}`, `{id=1}`, `{*rest}`; constraints in the template; case ignored | A machine of states made from every template when the program starts | The more specific wins; a tie is an exception at the request, a 500 | Any parameter: inferred from its type and name (route, query, body, a service, the context), or said by an attribute; `[AsParameters]` for a struct of them | `LinkGenerator` by the name of a route and its values |
| Go 1.22, `ServeMux` | `GET /orders/{id}`, `{rest...}`, `{$}`, a host in front | A tree of segments | The more specific wins; two of which neither is more specific panic when the second is registered | The handler reads `r.PathValue("id")` | None |
| axum (Rust) | `/orders/{id}`, `{*rest}` (0.8) | `matchit`, a tree of prefixes | A panic when the second is added | Extractors, one for each parameter, up to 16, each a type that reads itself (`Path<T>`, `Query<T>`, `Json<T>`, `State<S>`) | None |
| chi (Go) | `/orders/{id}`, `{id:[0-9]+}`, `*` | A tree of prefixes | The order the routes were added in | The handler reads `chi.URLParam(r, "id")` | None |
| http.zig | `/orders/:id`, `*` | A tree | - | The action reads `req.param("id")` | None |

SG takes Go's and axum's error when the program starts for two routes that could take one request, and the most
specific wins of all three; ASP.NET Core's matching that ignores the case of a letter, for the letters of ASCII
alone; axum's types that say what an endpoint asks for, in a few shapes since SG has no functions of any number of
type parameters; ASP.NET Core's struct of parameters (`[AsParameters]`), its groups, what an endpoint says of
itself for the links before it, and its links made from a route, here from the endpoint's function so that the compiler checks them (choice 3599).

## Templates

1. **A route is a method, a template and a function.** *Decided before the part started ([choice
   3098](../../decisions/2026-12-08.md#templates-the-case-of-a-path-and-the-slash-at-its-end)).*

   ```sg
   app.routes.get("/orders/{id}", getOrder)
   app.routes.post("/orders", placeOrder)
   app.routes.get("/files/{*path}", sendFile)
   ```

   A template is segments between `/`: a word matched as written; `{name}`, one whole segment, its value; and
   `{*name}`, last, the rest of the path, slashes and all, possibly empty. A template has no types, no constraints,
   no optional segments and no defaults: the type of what the endpoint asks for reads the value
   ([proposal 7](#what-an-endpoint-asks-for)), and a segment that may be missing is two routes. So `/orders/abc`
   reaches the route `/orders/{id}`, and an `id` that does not read as a `long` is answered 400 with
   `"parameter": "id"`, where ASP.NET Core's `/orders/{id:int}` answers 404, as if no route had the path. A
   template is checked when it is added: a name twice, a `{` not closed, `{*name}` not last, a segment of a value
   and a word together (`/v{n}`) are errors at the start.

2. **A path is matched with the case of the letters of ASCII ignored, and nothing else changed.** *Decided before
   the part started ([choice
   3099](../../decisions/2026-12-08.md#templates-the-case-of-a-path-and-the-slash-at-its-end)).*
   `/Orders/7` finds the route `/orders/{id}`, as in ASP.NET Core; Go and axum tell the two apart. Only the
   letters `A` to `Z` are taken as `a` to `z`, and every other character matches itself alone, so `/ürün` and
   `/ÜRÜN` are two paths: the case of the rest of Unicode is a table that changes with its versions, and an answer
   that depends on the language (in Turkish `I` is the capital of `ı`, not of `i`), where a route matches the same
   on every machine and in every version. The value of a route is given as it was sent: `/Orders/AbC` gives the
   `id` `AbC`. Two routes that differ only in the case of their letters take the same requests, an error at the
   start ([proposal 4](#finding-the-endpoint)), and a request is answered where it is, never sent to the case its
   route is written in. The path is cut at each `/` as it came, and each value is decoded after, so a `%2F` inside
   a segment is a `/` in its value and never makes two segments of one; `.` and `..` segments are refused before
   any route is looked at (400), as a server of files must refuse them.

3. **A slash at the end counts.** *Decided before the part started ([choice
   3100](../../decisions/2026-12-08.md#templates-the-case-of-a-path-and-the-slash-at-its-end)).* `/orders` and
   `/orders/` are two paths. When a request finds no route but its path with the slash added or taken away has one,
   it is sent there with 308, the query kept, so that a link written either way works and the program has one route;
   `RouterOptions.redirectSlash` turns it off. The target of the redirect is a path of the site, never a host.

## Finding the endpoint

Until the shapes of [proposal 9](#what-an-endpoint-asks-for) come, a route is added with an endpoint of part 6,
and an endpoint reads the values of its route from the request ([choice
3726](../../decisions/2026-12-18.md#templates-and-the-tree)), as ASP.NET Core's `MapMethods` and
`RouteValues` do:

```sg
app.routes.add("GET", "/orders/{id}", new GetOrder {})

struct GetOrder : IEndpoint {
    public async Result<void, HttpError> handleAsync(read this, ref HttpContext ctx) {
        var id = ctx.request.routeValue("id") ?? return Error(HttpError.status(404))
        ...
    }
}
```

`routeValue` gives the value decoded, `%2F` a `/`, its name found whatever the case of its letters of ASCII, and
`null` when the route has none of that name. A template that does not read and two routes that tie are errors of
the start, every one named by `HttpApp.runAsync` before it listens; the shapes of the second slice keep a
function in an endpoint and give it to `add`.

4. **The most specific route wins, and two that tie are an error at the start.** *Decided on 17 December 2026 and built on 18
   December ([choice 3727](../../decisions/2026-12-18.md#templates-and-the-tree)): the method is looked at
   before the most specific, as ASP.NET Core and Go look at it.* At each segment, from the
   left, a word beats `{name}`, which beats `{*name}`. `/orders/new` and `/orders/{id}` both stand, and
   `/orders/new` goes to the first. Two routes of one method that some path matches and neither is more specific
   than the other (`/{a}/edit` and `/orders/{id}`, both matched by `/orders/edit`) are an error when the program
   starts, naming both and a path they share, as Go and axum refuse them; ASP.NET Core finds the tie only when such
   a request comes, and answers it 500. Two routes whose words differ only in the case of a letter, `/Orders` and
   `/orders`, tie the same way ([proposal 2](#templates)).

5. **The method after the path.** *Decided on 17 December 2026 and built on 18 December ([choice
   3728](../../decisions/2026-12-18.md#templates-and-the-tree)): these answers, the 308 of the slash and the 400 of
   `.` and `..` are given where the endpoint would run, after the links of `use`; `allow` names `HEAD` with `GET`
   and `OPTIONS` too; `{*name}` takes no path that ends before it, so `/files` is sent to `/files/`.* A path that
   matches a route of another method only is answered 405, with
   `allow` naming the methods it has. `HEAD` goes to the route of `GET` when it has none of its own, and the
   server sends the head alone. `OPTIONS` with no route of its own is answered 204 with `allow`, unless the link
   of CORS (part 8) has answered it. What matches nothing goes to the fallback when the program has one
   (`app.fallback(endpoint)` of part 6, for a page that a script in the browser routes itself), else 404.

6. **Matched without allocating, in time that follows the path.** *Decided on 17 December 2026 and built on 18 December
   ([choice 3729](../../decisions/2026-12-18.md#templates-and-the-tree)): the tree is made as the routes are
   added, a value is decoded when `routeValue` reads it, and the measurement on GitHub's routes waits for the
   measurements before the preview.* When the program starts, the routes are made into
   a tree of segments laid out in arrays, its words in small letters, a word matched by its length and its bytes, as
   the names of a type are found ([`fields.md`](fields.md#reading)), each letter of ASCII of the path made small as
   it is compared ([proposal 2](#templates)); a request walks it once, and its values are places in the path, lent,
   decoded into the context's room only when they hold a `%`. The tree is read by every thread and never changes
   after the start, so it takes no lock. A program with no routes pays nothing for the router.

## What an endpoint asks for

7. **An endpoint takes one struct of what the request says, the state of the program, and the context:** *Built
   on 18 December 2026 (choices 3732 and 3733).*

   ```sg
   struct OrderKey : IDecodable {
       long id
       bool withLines = false
   }

   async Result<JsonAnswer<Order>, HttpError> getOrder(OrderKey key, read Shop shop, ref HttpContext ctx) {
       var order = try await shop.db.queryFirstAsync<Order>($"select ... where id = {key.id}", ctx.aborted)
           ?? return Error(HttpError.status(404))
       return Ok(JsonAnswer { value = order })
   }
   ```

   The struct is read by [`fields.md`](fields.md) from a format of the route and the query: a field whose name is
   in the template takes the value of the route, any other a value of the query (`?withLines=true`), a field that is
   a `T?` or has a default written may be left out ([choice 3155](../../decisions/2026-12-08.md#zero-values)), a
   list takes a key written several times, and a field of a struct is not read from them. A value that does not
   read, any other field that nothing gives, a template's name that is not a field (an error at the start) and a
   check of [`IValidatable`](http-framework.md#errors) that fails are answered 400 with their places
   (`"parameter": "id"`, `"parameter": "withLines"`), as part 6 answers every error of reading ([choice
   3093](../../decisions/2026-12-08.md#checks-of-what-a-request-sent)). It is ASP.NET Core's `[AsParameters]`, by
   one rule and not by attributes: the template says which fields are the route's. An endpoint that asks for nothing
   takes `NoArgs`, a struct of `std` with no fields.

   *As built (choice 3733):* the name of a field, of the route as of the query, is found whatever the case of its
   letters of ASCII, as ASP.NET Core finds it; a field that is no list given twice is an error, `twice`; an empty
   value is a value, which a text takes and a number does not, where ASP.NET Core gives a `T?` `null`; a `bool` and
   an enum are read whatever the case of their letters; and a field of a struct, a map, a union, bytes, a value of
   any kind or a list in a list, and a value of the template that is a list, are errors of the start too. The
   start learns the fields by reading the struct once from a decoder that gives nothing.

8. **An endpoint of a method that sends a body takes it after the struct,** read by its type: *Built on 18
   December 2026 (choices 3737 to 3739).*

   ```sg
   struct NewOrder : IDecodable, IValidatable {
       string customer
       List<NewLine> lines
       public void validate(read this, ref Checks check) {
           check.count("lines", this.lines, 1, 100)
       }
   }

   async Result<Created<Order>, HttpError> placeOrder(NoArgs args, NewOrder order, read Shop shop,
                                                      ref HttpContext ctx) {
       var placed = try await shop.db.place(order, ctx.aborted)
       return Ok(Created { location = ctx.links.path(getOrder, OrderKey { id = placed.id }), value = placed })
   }
   ```

   The body is read by its `Content-Type`: JSON, or a form (`application/x-www-form-urlencoded`), each a format of
   `fields.md`, so one type takes either; another type is answered 415, and one too large 413. A body that a
   function reads in place, or as a stream, or a file of a form, is read inside the function from the context
   ([part 6, proposals 7 and 8](http-framework.md#the-context-of-a-request)): a type that borrows from the body
   cannot be given beside the context it borrows.

   *As built (choices 3737 to 3739):* the struct of the route and the query is read first, and its errors are
   answered 400 before the body is looked at. JSON is `application/json` or a type of `application` that ends in
   `+json` (`application/merge-patch+json`), as ASP.NET Core reads them, read by `readJsonAsync`: 1 MiB at most,
   values not taken 422 with their pointers. A form fills a struct the query could fill, its fields values of a
   text and lists of them, its names found whatever the case of their letters, a field given twice that is no list
   an error and a name no field has passed over; its values not taken are `HttpError.Form`, answered 422, each placed
   by a pointer, `#/count`. `NewOrder` above, which holds a list of structs, is read from JSON alone, and a form sent
   to it is answered 415: names of a field inside another (`lines[0].count`, ASP.NET Core's `[FromForm]`) wait. A
   `charset` other than UTF-8, another type and none are answered 415 with `accept-post` or `accept-patch` (RFC 5789)
   naming what the route takes, and a request with no body 400, as ASP.NET Core answers a body that is required; an
   endpoint of a method that sends none is written with `map`. A form may come from a page of another site with no
   preflight of CORS: the requests a browser marks as from another site are refused by [part 8, proposal
   10](http-middleware.md#cross-origin-requests), which `useDefaults` adds.

9. **The shapes, each a method of its own name.** *Decided before the part started ([choice
   3096](../../decisions/2026-12-08.md#the-shapes-of-an-endpoint)); `get`, `delete` and `map` built on 18 December
   2026 (choice 3732), `app.routes` a `Routes<S>` that holds the state; `post`, `put` and `patch` the same day
   (choice 3737).*

   | Method of the routes | The function | For |
   |---|---|---|
   | `get`, `delete` | `R f(T args, read S state, ref HttpContext ctx)` | Requests without a body |
   | `post`, `put`, `patch` | `R f(T args, B body, read S state, ref HttpContext ctx)` | Requests with a body, read before the call |
   | `map(methods, template, f)` | The shape of `get` | Any methods, a body read inside |

   `S` is the state of the group the route is added to, the program's when the route is in none (proposal 19).
   `R` is `Result<A, HttpError>`, the function is async or not (part 3, proposal 2), and `T`, `B`, `S` and `A`
   are found from the function given, so a route is written with its template and the function's name alone. A
   parameter the function does not use is still written: one shape for each kind of method, as Go's handlers have
   one, where axum has one for each list of extractors. The language has no overloads, and an endpoint of a
   shape of its own goes through `map` and reads what it needs from the context. No door of overloads is opened
   for endpoints: when they grow, it is by the step [deferred](../../deferred.md) with the state of a program
   (choice [3094](../../decisions/2026-12-08.md#the-state-of-a-program-and-commands-on-the-pool)), each parameter
   found by its type when the program is compiled, and these shapes are the first it takes.

10. **Kept as a value, called through one table.** Each route keeps its function in an `Endpoint<T, B, S, A>` that
    names `IEndpoint` ([`async-function-values.md`](async-function-values.md#routing-with-it)): it reads `T` and
    `B`, awaits the function through its record, and writes `A`. A request costs one call through the table of
    `IEndpoint` and one through the record of the function, and allocates nothing for either; the frames lie on the
    stack of the task.

16. **Filters of an endpoint.** *Choice 3587; built on 18 December 2026 (choices 3750 to 3754).* A filter runs
    after the arguments of the endpoint are read and checked ([`IValidatable`](http-framework.md#errors)), around
    the call, which a link of the pipeline cannot, since a link runs before they are read:

    ```sg
    public interface IEndpointFilter : ISendable {
        async Result<void, HttpError> invokeAsync(read this, ref HttpContext ctx, ref EndpointCall call)
    }

    struct SameTenant : IEndpointFilter {
        public async Result<void, HttpError> invokeAsync(read this, ref HttpContext ctx, ref EndpointCall call) {
            var key = call.args<TenantKey>()
            var user = read ctx.user
            if key is not null && (user is null || !user.hasClaim("tenant", key.tenant)) {
                return Error(HttpError.status(403))
            }
            return await call.nextAsync(ref ctx)
        }
    }

    app.routes.filter(new SameTenant {})
    admin.filter(new SameTenant {})        // slice 3
    ```

    `call.args<T>()` lends the arguments as a `read T?`, `null` when the endpoint reads another type, `call.body<B>()`
    the body the same way, kept in an `Items` ([part 6, proposal 11](http-framework.md#the-context-of-a-request))
    for the time of the call; once the endpoint has been called they are its own, and both are `null`. A filter
    answers in place of the endpoint by not calling `nextAsync`, and after it reads `call.status()`, the status the
    answer began with as the filters of the answer left it, or that of a redirect; 0 when the endpoint gave back an
    error, which the filters see as what `nextAsync` returns and may answer themselves. A second `nextAsync` runs the
    filters after it again, and is a panic when it would call the endpoint once more. `app.routes.filter` gives
    every route a filter, those added before and after it, the routes of `add` too (ASP.NET Core's
    `RequestDelegate` endpoints run theirs); the first given runs outside the others. A value that does not read,
    405, the 204 to `OPTIONS`, 308 and the fallback run none. A group's filters run outer group first, then the
    route's, as ASP.NET Core's endpoint filters and MVC's action filters (slice 3, with `call.endpoint`, what the
    route says); each is one call through the table of `IEndpointFilter`, and an endpoint with none pays nothing.

## What an endpoint gives

11. **What an endpoint gives says the answer.** *Built on 18 December 2026 (choice 3734), each JSON written
    whole; written into the buffer of the connection as it goes waits for the measurements before the preview.
    `FileAnswer` built the same day (choices 3744 and 3745), its bytes copied in pieces of 64 KB until the
    server sends a file by the system.* `A` names `IAnswer`, an interface of `std` with one async method that writes it into the
    context, `writeAsync(ref this, ref HttpContext ctx)`; `std` has the answers a program gives most:

    | Answer | What is sent |
    |---|---|
    | `JsonAnswer<T>` | 200 and `T` as JSON, written into the buffer of the connection as it goes |
    | `Created<T>` | 201, `location`, and `T` as JSON |
    | `Accepted<T>` | 202 and `T` |
    | `NoContent` | 204 |
    | `TextAnswer` | 200 and a text, `text/plain; charset=utf-8` |
    | `BytesAnswer` | 200, a content type and bytes |
    | `FileAnswer` | A file or a range of it, with its type, its length, `etag` and `last-modified`, 304 and 412 to the conditions of a request in the order of RFC 9110, one range of a `GET` 206, to be sent by the system ([part 5, proposal 18](http-server.md#what-the-application-is-given)) |
    | `Redirect` | 301, 302, 303, 307 or 308 to a path of the site, `Redirect { to = path }`; another site only with `away = true`, `http` and `https` alone ([part 6, proposal 9](http-framework.md#the-context-of-a-request)) |
    | `Written` | Nothing more: the endpoint wrote its answer itself through `ctx.response` |

    An error is not an answer: it is the `HttpError` of the `Result`, answered as a problem of RFC 9457 (part 6).
    A plain `T` is not written by itself, as in axum: `JsonAnswer { value = order }` says the format, and a type of the program
    that names `IAnswer` writes itself, a union of two kinds of success among them.

17. **Answers of a status, of a stream and of events.** *Choice 3594; `Status` built on 18 December 2026 (choice
    3734), the stream and the events the same day (choices 3746 to 3749).* `Status { code = 202 }` is a success
    with that status and no body, from 200 to 399. `StreamAnswer<R> { type, length, reader }` copies a reader
    that may go to another task (`where R : IAsyncReader, ISendable`) out as it is read, its length when it is
    known, `chunked` when not. A stream of events is written through the context, with the writer
    `ctx.response.events()` lends:

    ```sg
    async Result<Written, HttpError> prices(NoArgs args, read Shop shop, ref HttpContext ctx) {
        var events = ctx.response.events()
        while !ctx.stopping.isCancelled() {
            try await events.sendJsonAsync("price", shop.price())    // event: price, data: its JSON
            _ = await Task.delay(1000, ctx.stopping)
        }
        return Ok(Written {})
    }
    ```

    `text/event-stream` and `cache-control: no-cache,no-store`, never compressed, the answer begun with the first
    event and each event sent as it is written; `sendTextAsync` sends a text, a `data:` line for each of its
    lines. It ends when the client goes, at the next event, or when the server stops, for an endpoint that waits
    on `ctx.stopping` (part 6, proposal 12), as .NET 10's `TypedResults.ServerSentEvents`. As there, nothing is
    sent while there is no event: a client a proxy cut off for being quiet connects again, as `EventSource` does
    by itself. A route of events says it has no timeout
    ([part 8, proposal 14](http-middleware.md#limits)): the answer of events lets go of the time of its request
    as it begins (built on 20 December 2026 with the timeouts).

## Groups and what a route says

12. **A group is a prefix with links and settings of its own.** *Built on 19 December 2026 (choices 3764 to
    3767).*

    ```sg
    var admin = app.routes.group("/admin", share shop)
    admin.use(new RequireRole { role = "admin" })
    admin.get("/users", listUsers)
    admin.delete("/users/{id}", deleteUser)

    var api = app.routes.host("api.example.com", share shop)
    ```

    A group is a `RouteGroup<S>`, lent from the routes for as long as it is used, and every group is given a state
    (proposal 19), the program's own most often: the program gives its state a name, `var shop = new shared Shop
    {...}`, and the application `share shop`. Its routes are found like any other, by the prefix and their own
    template together: `""` for the prefix itself, `/` for it and a slash. A prefix is `""` or starts with `/`,
    ends with none, and has no `{*name}`; it may have values, `/tenants/{tenant}`. Its links run after those of the
    app, once the route is found, and before the filters of its endpoints, the outer group's first, as `MapGroup`
    in ASP.NET Core and `Router::nest` in axum; its filters run after those of every route, the outer group's
    first; the answers the routes give themselves (405, 308, 204 to `OPTIONS`) and the fallback run none of them.
    A group inside a group adds its prefix after the other's and keeps its host and listener, unless it is one of
    a host or a listener. A group of a host matches the host of the request, its port aside and the case of its
    letters ignored, `*.example.com` every name below `example.com` and not itself; a route of a host is seen only
    by a request to it, as a route that is not there by the others, for 405 and its `allow`, for 308 and for the
    fallback; two groups give one tree. Of routes of one template, the one of a listener is found before one of
    none, the one of a host before one of `*.` and a name, the longer name first, before one of none; two routes a
    request could both find of which neither is more specific, by their templates or by where they are found, are
    an error of the start. A link for one route is a group of one, `app.routes.group("", share shop)`.

13. **What a route says of itself, for the links before it:**

    ```sg
    app.routes.get("/orders/{id}", getOrder, Route { policy = "staff" })
    ```

    `Route` is a struct of options, as `JsonOptions` is: `name`, in place of the one the endpoint is given
   (proposal 20), `policy` and `anonymous` for
    authorization ([part 8, proposal 12](http-middleware.md#who-asks-and-may-they)), `cors`, `rateLimit`,
    `maxBodyBytes` (this route's limit on a body, [part 5, proposal
    15](http-server.md#what-the-application-is-given)), `timeout`, `cache` and `compress` ([part 8, proposals 16
    and 18](http-middleware.md#caching-and-compression)), `crossOriginProtection` ([part 8, proposal
    10](http-middleware.md#cross-origin-requests)), `tags` and a `summary` for the description of the API; a
    group gives its own to its routes, a route's own over them. A link reads them in
    `ctx.endpoint` before the endpoint runs ([part 6, proposal 16](http-framework.md#the-pipeline)), and with them
    the template, the method and the name. A value of a type of the program, for a link of the program, is kept
    as items are, by its type (`Route { extra = ... }`,
    [part 6, proposal 11](http-framework.md#the-context-of-a-request)). *Built on 19 December 2026 with `name` and
    `maxBodyBytes` (choices 3768 to 3772): `Route` is the last parameter of `get` and the others, and of `group`,
    `host` and `listener` for their routes; `ctx.endpoint` holds `Endpoint { method, template, route }`, and a
    filter has `call.endpoint()`; a name is one endpoint's, the routes of one `map` together (since choice 3782 the
    routes of one name have one template, of any method, as ASP.NET Core's attribute routes). `versions` came with
    the versions of an API, `allowNetworks` and `denyNetworks` with the link of networks, and `cors` and
    `crossOriginProtection` with the links of requests from other origins (20 December 2026, choice 3826), and
    `rateLimit` with the limits on rate, beside `rateLimiting = false` for a route no policy counts (the same day,
    choice 3828). The other fields come with the parts that read them.*

18. **Groups of a listener.** *Choice 3592.* `app.routes.listener("admin")` is a group whose routes are found
    only for a request that came through the listener of that name
    ([part 5, proposal 4](http-server.md#listeners-and-transports)): a port of the inner network, a Unix socket.

    ```sg
    app.listen("0.0.0.0:443")                                                     // the internet
    app.listenUnix("/run/shop/admin.sock", ListenOptions { name = "admin" })      // the machine alone
    var admin = app.routes.listener("admin", share shop)
    admin.get("/health", health)
    admin.post("/cache/clear", clearCache)
    ```

    A request through another listener does not find them: it is answered 404, as a path no route has, and not
    403, which would say they are there. ASP.NET Core's `RequireHost("*:8081")`, matched by the listener and not
    by a port a proxy can rewrite. *Built on 19 December 2026 (choice 3765); `health` waits for part 8.*

19. **A group has a state of its own.** *Choice 3600.* A group is given a `share` of a value the program holds
    `shared`, most often a field of its state, and the endpoints of the group are given it in place of the whole:

    ```sg
    struct Shop {
        ShopSettings settings
        shared Tenants tenants
        shared Orders orders
    }

    var group = app.routes.group("/api/tenants", share shop.tenants)
    group.get("/{id}", getTenant)      // async Result<JsonAnswer<Tenant>, HttpError> getTenant(TenantKey key, read Tenants state, ref HttpContext ctx)
    ```

    A feature sees what it needs, as a controller sees what its constructor is given, and a package adds its routes
    to a group of a state of its own type without knowing the program's ([proposal 22](#groups-and-what-a-route-says)).
    Every group is given its state, a group inside another too: one name, `group(prefix, share state)`, and
    `host` and `listener` take it the same way. axum's `Router::with_state` for a part of the router. *Built on 19
    December 2026 (choice 3764).*

20. **An endpoint is named by its module and its function.** *Choice 3598.* `tenants.getTenant`: the name of the
    module, from the root of the program, and of the function, as the record of the function holds it
    ([part 3](async-function-values.md#routing-with-it)), with nothing written. The name is the endpoint's in
    the log of requests ([part 8, proposal 20](http-middleware.md#the-log-of-requests)), in `ctx.endpoint`, and
    the `operationId` of OpenAPI; the tag of OpenAPI is the module's last name, `tenants`, unless the group gives
    one (`Route { tags = [...] }`). A function given to two routes, or two names that would be one, are an error at
    the start, unless one says `Route { name = "..." }`; a route of several versions of an API is one route
    (proposal 21). What .NET takes from a controller and an action comes from the module and the function.
    *Built on 19 December 2026 as `Endpoint.name`, the method and the template of a route of an `IEndpoint`, which
    has no function (choices 3774 and 3775, [the record](../../decisions/2026-12-19.md#links-made-from-a-route)),
    and taken back the same day (choice 3783) as ASP.NET Core took it back in .NET 6 RC 2, one name set for
    different endpoints: `Endpoint.name` is the one `Route` gives, else the method and the template, and the
    function names the links alone, so a function given to two routes is no error. The routes of one name have
    one template, of any method (choice 3782). The `operationId` is the name `Route` gives, as ASP.NET Core's
    `WithName`, and the tag waits for slice 6.*

22. **A feature is a folder.** *Choices 3596 and 3602.* A folder is a module, so the endpoints of a feature that
    .NET keeps in a controller are the functions of a folder, and the folder gives a public function that adds
    them to a group it is handed:

    ```sg
    // tenants/routes.sg
    public void addRoutes(ref RouteGroup<Tenants> group) {
        group.get("/{id}", getTenant)
        group.get("/", listTenants)
        group.post("/", createTenant)
    }

    // main.sg, in start
    var group = app.routes.group("/api/tenants", share shop.tenants)
    tenants.addRoutes(ref group)
    ```

    The group is kept in a variable: a value made by a call is lent `read` alone, never `ref`. *The function
    that adds routes to a group it is handed built on 19 December 2026 (choice 3764).*

    A package gives its routes the same way, its group of a state of its own type (proposal 19). The site says this
    on a page of its own, a program of many endpoints, with the names (proposal 20), the links (proposal 14), and
    the tests of an endpoint without a server ([part 6, proposal 39](http-framework.md#what-changes-for-a-program-today)).
    *The page built on 19 December 2026 with what slice 3 built: a shop of two features, each a folder, the links
    and `Route` of a group, `ctx.endpoint` and a group of a listener
    ([the record](../../decisions/2026-12-19.md#a-program-of-many-endpoints)); the names and the links came to it
    with slice 4, on the same day; the tests come with the server in memory.*

## Links made from a route

14. **A link is made from the endpoint's function and a struct of its values.** *Changed by choice 3599.*

    ```sg
    var path = ctx.links.path(getOrder, OrderKey { id = 7, withLines = true })   // "/orders/7?withLines=true"
    ```

    `path<T, ...>` takes the function, whose type says the `T` it reads, so a struct of another type is an error of
    the compiler, not of the request. The route is found by the record of the function (part 3).

    The context lends the links of the app, `ctx.links`. The struct is written by `fields.md` into the template:
    the fields named in it fill its segments, the others the query, a field at the default written for it, or a `T?`
    that is `null`, left out, so that the link reads back as the same value. Each value is escaped for where it
    goes, so a `/` in a value is `%2F` in a segment and an `&` is `%26` in a query, and a link never leads elsewhere
    than its route. A function that no route has is a panic, a mistake of the program, shown with its name; a test
    that makes each link once finds them all. A program behind a path taken off in front (`pathBase`) gets it in
    front of every link, and a link made in a request of a version of the API is of that version (proposal 21).

    *Built on 19 December 2026 (choices 3776 to 3783, [the record](../../decisions/2026-12-19.md#links-made-from-a-route)):
    the struct names `IEncodable`; the bytes other than the unreserved ones of RFC 3986 are escaped; a value of a
    segment that is `null`, empty, `.` or `..` is a panic as well, since no request finds the route by it (a `.`
    is a `.` once decoded, choice 3099); a field at its default is written, and leaving it out waits for the
    description of a type (slice 6); a function of routes of several templates links to the one `Route` gives no
    name, of them none or more than one a panic (choice 3783), and one of a template of several methods, `get` and
    `delete` of `/orders/{id}`, to it (choice 3782); a route
    that takes a body has no link yet; `app.routes.links()` makes the links outside a request, as ASP.NET Core's
    `LinkGenerator`. A value of a segment that is a word of a route at the same place, `new` beside `/orders/new`,
    leads to that route, as in ASP.NET Core, and is not checked (choice 3781). `pathBase` and the versions come
    with the parts that bring them.*

## Versions of an API

21. **Versions, as `Asp.Versioning` gives them.** *Choice 3603; the shape gone over when the part started, on
    19 December 2026 (choices 3787 to 3790, [the record](../../decisions/2026-12-19.md#versions-of-an-api)); its
    routes, readers and problems built the same day, and what an answer says and the policies after them
    (choices 3791 to 3793, [the record](../../decisions/2026-12-19.md#what-an-answer-says-of-its-versions)).*

    ```sg
    app.routes.versioning = ApiVersioning { header = "x-api-version" }
    var tenants = app.routes.group("/api/{version}/tenants", share shop.tenants, Route { versions = List<string> { "1.0", "2.0" } })
    tenants.get("", listTenants)                                                     // 1.0 and 2.0: one route
    tenants.get("/{id}", tenantsV1.getTenant, Route { versions = List<string> { "1.0" } })
    tenants.get("/{id}", getTenant, Route { versions = List<string> { "2.0" } })
    ```

    - **A version** is `ApiVersion`: a major and a minor, a major alone (`1` is `1.0`), a date (`2026-12-16`),
      a date before numbers, and a status after `-`, as `Asp.Versioning`'s parser reads them.
    - **The versions of a route** are given in `Route`, as text read at the start (choice 3787): a group's for
      each of its routes, `HasApiVersion`, and a route's among its group's, `MapToApiVersion`. A route of several
      versions is one route and one endpoint, so its name and its links are one (proposals 14 and 20); a route of
      none (health, files) takes a request whatever it asks for. Routes of one template and method that serve
      versions apart are two routes.
    - **Where it is read:** the segment `{version}` of the template, a `v` and the version, `/api/v2/tenants`
      (choice 3788: a template has whole segments, where `Asp.Versioning` writes `v{version:apiVersion}`); and as
      `app.routes.versioning`, an `ApiVersioning`, says: the query `api-version` by default, a header and a
      parameter of the media type when it names them, and readers of the program's own, `IApiVersionReader`.
      Two places that say versions that are not the same are answered 400.
    - **A request of no version** is answered 400, unless `ApiVersioning.assumed` names one. A request of a version
      no route of the path serves, of one that is not a version, or of two, is answered 400 with a problem whose
      `type` is a page of `sg-lang.org` and which says the versions the path is served in; a version no route
      serves that only the path says, and one that is not a version when only the path is read, are a path no
      route has, 404, as in `Asp.Versioning`. The tree of routes finds the path first and the version after, in
      the short list of the routes of a node.
    - `ctx.apiVersion` is the version of the request, and a link made in it is of that version, unless its struct
      has a field `version`.
    - **What an answer says,** when `ApiVersioning.report` says so (choice 3789, off by default as
      `ReportApiVersions`): `api-supported-versions` and `api-deprecated-versions`, and for a version of a policy
      `deprecation` (RFC 9745), `sunset` (RFC 8594) and a `link` to its page with `rel="deprecation"` and
      `rel="sunset"`. The policies are the application's, one for each version, in `ApiVersioning.policies`
      (choice 3790), as `options.Policies`; their moments are text read at the start, a date or a moment of
      RFC 3339 (choice 3791), and a deprecation after the sunset (choice 3792) and a policy of a version no route
      serves (choice 3793) are errors of the start. The answer of the endpoint says them, and the 400 of a version
      the path is not served in says the two lists, as `Asp.Versioning`'s; a version is deprecated from the moment
      of its policy on, by the application's clock.
    - **A document of OpenAPI for each version** (proposal 15), the operations of a deprecated version marked
      `deprecated`.

## A description of the API

15. **An OpenAPI document made from the routes,** as ASP.NET Core makes one since .NET 9. *Decided before the
    part started ([choices 3102 and
    3103](../../decisions/2026-12-08.md#a-description-of-a-type-for-openapi)).* Each route's method, template,
    values of the route and the query, body, answers and errors, from the types of its function, and from
    `Route`'s `tags` and `summary`; served at a path the program names, or written to a file when the program is
    built, for the clients made from it. It needs the language to describe a type, its fields, their types and
    names outside and which have a default, without a value: `describe`, a third member the compiler makes from
    the fields, beside `encode` and `decode` ([`fields.md`, proposal 14](fields.md#a-description-of-a-type)). It
    is the last slice of this part, built without waiting for a program that asks. *Choices 3596 and 3603:* the doc
    comments of a type, of a field and of the endpoint's function are the descriptions of the schema, the field
    and the operation, as .NET 10 takes them from its comments; a document is made for each version of the API
    (proposal 21); and a package changes the document through transformers, interfaces of a document, of an
    operation and of a schema, run in the order given, as .NET 9's. The checks of
    [`IValidatable`](http-framework.md#errors) are code, so they are not in the schema; a check written as a word
    on a field ([deferred by choice 3084](../../decisions/2026-12-07.md#two-words-on-a-field-again)) would be.
    *Put off on 19 December 2026, as the slice began (choice 3798, [the record](../../decisions/2026-12-19.md#the-description-of-the-api-put-off)):
    the choices asked then, 3794 to 3797, are in the record and are looked at again when it is taken up; the
    function of the type in an interface built for it was taken back.*

## Not taken

- **Types and constraints in a template** (`{id:int}`, `{id:[0-9]+}`): the type of what the endpoint asks for reads
  the value, so a template says nothing a type says again; two routes told apart only by a constraint are a door
  to the ties ASP.NET Core finds at a request.
- **Optional segments and defaults in a template** (`{id?}`, `{id=1}`): two routes.
- **The case of every letter of Unicode ignored** (`/ÜRÜN` as `/ürün`): a table that changes with the versions of
  Unicode, and an answer that depends on the language; only the letters of ASCII are matched in either case
  (proposal 2).
- **A request sent to the case its route is written in** (a redirect from `/Orders` to `/orders`): it is
  answered where it is, as in ASP.NET Core.
- **A function of any signature** (ASP.NET Core's, axum's extractors): the language has no overloads and no
  functions of any number of type parameters, and a few shapes, each a method of its own, say the same.
- **Reading a body into a parameter by its kind** (ASP.NET Core's inference of a complex type from the body): the
  shape of the method says where the body is.
- **Regular expressions in routes:** a match that can take time that does not follow the path, for something a
  check of the value does.
- **Routes added while the program serves:** the tree is made once and read by every thread without a lock.
- **Attributes on functions to say their route** (`[HttpGet("/orders/{id}")]`): a route is added where the app is
  built, in one place.

## What the language gains

- **A description of a type** (proposal 15, choices 3102 and 3103): `describe`, a member the compiler makes from
  the fields beside `encode` and `decode`, written into a describer that a format of schemas implements (OpenAPI,
  JSON Schema), for every type that names `IEncodable` or `IDecodable`, and left out of a program that never calls
  it; [`fields.md`, proposal 14](fields.md#a-description-of-a-type) sets it out. For the last slice, put off with it
  (choice 3798).
- **The name of a function in its record, and two records told apart** (proposals 14 and 20), which
  [part 3](async-function-values.md#routing-with-it) gives. *Built on 19 December 2026 as `handler.name()` of an
  async function value, two told apart by their names ([choice
  3773](../../decisions/2026-12-19.md#the-name-of-a-function-value)).*
- Nothing else: the router is code of `std` over an async function kept as a value (part 3), the code made from
  fields (part 2) and the framework (part 6).

## What it costs, and how it is measured

- **Finding the endpoint:** the routes of GitHub's API (about 200, the set the Go routers are compared on), each
  path of them matched; time and allocations against ASP.NET Core's machine of states, Go's `ServeMux`, `matchit`
  (axum), chi and httprouter. Nothing allocated; the time to follow the length of the path, not the number of
  routes.
- **An endpoint:** a request that reads a struct from its route and query, calls the function and writes JSON,
  against the same done by hand in an `IHttpApplication`: at most 3% of an answer.
- **The start:** the time to make the tree of 1,000 routes, and its memory.
- **At the end,** in [`benchmarks.md`](benchmarks.md): a program of a hundred endpoints against
  ASP.NET Core's minimal APIs, axum, Go's `ServeMux` and chi, with the allocations of a request counted.

## The slices

*Out of `std` ([choice 3838](../../decisions/2026-12-20.md#what-std-gives-and-what-leaves-it)): what was built of routing is kept at the tag `archive/http-framework`, from which a package takes it, and no more of it is built in `std`; `std` has no router ([choice 3841](../../decisions/2026-12-20.md#what-std-gives-and-what-leaves-it)).*

1. **Templates and the tree:** *Built on 18 December 2026 (choices 3726 to 3729); the measurement on GitHub's
   routes waits for the measurements before the preview.* Templates checked, the tree, the most specific, ties refused at the start, 405,
   `HEAD`, `OPTIONS`, the slash, the fallback; endpoints that read from the context; the measurement on GitHub's
   routes.
2. **What an endpoint asks for and gives:** the shapes, the format of a route and a query, the body by its type,
   the answers of `std` with a status, a stream and events, the filters of an endpoint. *Its first part built on 18
   December 2026 (choices 3732 to 3735): `get`, `delete` and `map`, the struct of the route and the query, and the
   answers but the file, the stream and the events; its second on the same day (choices 3737 to 3739): the body by
   its type (`post`, `put`, `patch`); its third on the same day (choices 3744 to 3749): the file, the stream and
   the events; its fourth on the same day (choices 3750 to 3754): the filters of an endpoint, `app.routes.filter`
   for every route, the filters of a group waiting for slice 3.*
3. **Groups and what a route says:** groups of a prefix, of a host and of a listener, a state for each group,
   their links and filters (a filter of one route as a group of one), `call.endpoint`, the name of an endpoint
   given in `Route`, `Route`, `ctx.endpoint`; the page of the site on a program of many endpoints. *Its groups
   built on 19 December 2026 (choices 3764 to 3767), and its second part on the same day (choices 3768 to 3772):
   `Route` with `name` and `maxBodyBytes`, `ctx.endpoint` and `call.endpoint`; and the page of the site on a program
   of many endpoints on the same day, which ends it. The timeout of a route, and a route of events that has none, came
   on 20 December 2026 with the timeouts of part 8, its fourth slice ([limits](http-middleware.md#the-slices)),
   and `compressedBodies` with them; `compress` the same day, with the link of compression of its fifth.*
4. **Links made from a route,** from the function, and the name an endpoint is given by its module and its
   function (proposal 20), with the record of a function that tells two apart, one feature of the language; the
   page of a program of many endpoints shows both. *Built on 19 December 2026: `handler.name()` (choice 3773),
   then `Endpoint.name`, `ctx.links.path` and `app.routes.links()` (choices 3774 to 3783; the name of the
   function went back to the links alone, 3783).*
5. **Versions of an API.** *Built on 19 December 2026: its routes, readers and problems (choices 3787 and 3788),
   then what an answer says and the policies (choices 3789 to 3793).*
6. **A description of the API,** with the description of a type, the doc comments, a document for each version and
   the transformers, the last slice of the part. *Put off on 19 December 2026 (choice 3798).*

Each slice is tested interpreted and compiled, under the sanitizers; the reading of a path, a route and a query is
fuzzed, and so is the making of a tree from templates; each is measured before and after, the two taken in turns.
