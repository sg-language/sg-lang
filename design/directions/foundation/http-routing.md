# HTTP routing

*Part 7 of [the foundation](README.md). Written on 7 December 2026, before any of it is built. Nothing here is
decided until the part starts and this page is gone over together (choice
[3069](../../decisions/2026-12-07.md#the-tagline-and-the-foundation)); the proposals are numbered on this page,
and get the numbers of choices then. Some were decided before, on 8 December 2026, each marked where it stands:
the template, the case of a path and the slash at its end (proposals 1 to 3, choices 3098 to 3100), the shapes of
an endpoint (proposal 9, choice 3096), a description of the API as the last slice (proposal 15, choices 3102 and
3103), and what a query and a link may leave out (proposals 7 and 14, choice 3155). It sets out how a request finds
its endpoint, what an endpoint asks for and gives, and the links made from a route, inside [the
framework](http-framework.md) of part 6; middleware ready to use is part 8.*

**On this page:** [What it is for](#what-it-is-for) · [Where SG stands](#where-sg-stands) ·
[How others do it](#how-others-do-it) · [Templates](#templates) · [Finding the endpoint](#finding-the-endpoint) ·
[What an endpoint asks for](#what-an-endpoint-asks-for) · [What an endpoint gives](#what-an-endpoint-gives) ·
[Groups and what a route says](#groups-and-what-a-route-says) ·
[Links made from a route](#links-made-from-a-route) · [A description of the API](#a-description-of-the-api) ·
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
itself for the links before it, and its links made from a route by its name.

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

4. **The most specific route wins, and two that tie are an error at the start.** At each segment, from the
   left, a word beats `{name}`, which beats `{*name}`. `/orders/new` and `/orders/{id}` both stand, and
   `/orders/new` goes to the first. Two routes of one method that some path matches and neither is more specific
   than the other (`/{a}/edit` and `/orders/{id}`, both matched by `/orders/edit`) are an error when the program
   starts, naming both and a path they share, as Go and axum refuse them; ASP.NET Core finds the tie only when such
   a request comes, and answers it 500. Two routes whose words differ only in the case of a letter, `/Orders` and
   `/orders`, tie the same way ([proposal 2](#templates)).

5. **The method after the path.** A path that matches a route of another method only is answered 405, with
   `allow` naming the methods it has. `HEAD` goes to the route of `GET` when it has none of its own, and the
   server sends the head alone. `OPTIONS` with no route of its own is answered 204 with `allow`, unless the link
   of CORS (part 8) has answered it. What matches nothing goes to the fallback when the program has one
   (`routes.fallback(f)`, for a page that a script in the browser routes itself), else 404.

6. **Matched without allocating, in time that follows the path.** When the program starts, the routes are made into
   a tree of segments laid out in arrays, its words in small letters, a word matched by its length and its bytes, as
   the names of a type are found ([`fields.md`](fields.md#reading)), each letter of ASCII of the path made small as
   it is compared ([proposal 2](#templates)); a request walks it once, and its values are places in the path, lent,
   decoded into the context's room only when they hold a `%`. The tree is read by every thread and never changes
   after the start, so it takes no lock. A program with no routes pays nothing for the router.

## What an endpoint asks for

7. **An endpoint takes one struct of what the request says, the state of the program, and the context:**

   ```sg
   struct OrderKey : IDecodable {
       long id
       bool withLines = false
   }

   async Result<Json<Order>, HttpError> getOrder(OrderKey key, read Shop shop, ref HttpContext ctx) {
       var order = try await shop.db.queryFirstAsync<Order>($"select ... where id = {key.id}", ctx.aborted)
           ?? return Error(HttpError.status(404))
       return Ok(Json(order))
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

8. **An endpoint of a method that sends a body takes it after the struct,** read by its type:

   ```sg
   struct NewOrder : IDecodable, IValidatable {
       string customer
       List<NewLine> lines
       void validate(read this, ref Checks check) {
           check.count("lines", this.lines, 1, 100)
       }
   }

   async Result<Created<Order>, HttpError> placeOrder(NoArgs args, NewOrder order, read Shop shop,
                                                      ref HttpContext ctx) {
       var placed = try await shop.db.place(order, ctx.aborted)
       return Ok(Created(ctx.links.path("order", OrderKey { id = placed.id }), placed))
   }
   ```

   The body is read by its `Content-Type`: JSON, or a form (`application/x-www-form-urlencoded`), each a format of
   `fields.md`, so one type takes either; another type is answered 415, and one too large 413. A body that a
   function reads in place, or as a stream, or a file of a form, is read inside the function from the context
   ([part 6, proposals 7 and 8](http-framework.md#the-context-of-a-request)): a type that borrows from the body
   cannot be given beside the context it borrows.

9. **The shapes, each a method of its own name.** *Decided before the part started ([choice
   3096](../../decisions/2026-12-08.md#the-shapes-of-an-endpoint)).*

   | Method of the routes | The function | For |
   |---|---|---|
   | `get`, `delete` | `R f(T args, read S state, ref HttpContext ctx)` | Requests without a body |
   | `post`, `put`, `patch` | `R f(T args, B body, read S state, ref HttpContext ctx)` | Requests with a body, read before the call |
   | `map(methods, template, f)` | The shape of `get` | Any methods, a body read inside |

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

## What an endpoint gives

11. **What an endpoint gives says the answer.** `A` names `IAnswer`, an interface of `std` with one async method
    that writes it into the context; `std` has the answers a program gives most:

    | Answer | What is sent |
    |---|---|
    | `Json<T>` | 200 and `T` as JSON, written into the buffer of the connection as it goes |
    | `Created<T>` | 201, `location`, and `T` as JSON |
    | `Accepted<T>` | 202 and `T` |
    | `NoContent` | 204 |
    | `Text` | 200 and a text, `text/plain; charset=utf-8` |
    | `Bytes` | 200, a content type and bytes |
    | `FileAnswer` | A file or a range of it, with its type, its length, `etag` and `last-modified`, sent by the system ([part 5, proposal 18](http-server.md#what-the-application-is-given)) |
    | `Redirect` | 302, 303, 307 or 308 to a path of the site; another site only through `Redirect.away`, `http` and `https` alone ([part 6, proposal 9](http-framework.md#the-context-of-a-request)) |
    | `Written` | Nothing more: the endpoint wrote its answer itself through `ctx.response` |

    An error is not an answer: it is the `HttpError` of the `Result`, answered as a problem of RFC 9457 (part 6).
    A plain `T` is not written by itself, as in axum: `Json(order)` says the format, and a type of the program
    that names `IAnswer` writes itself, a union of two kinds of success among them.

## Groups and what a route says

12. **A group is a prefix with links and settings of its own:**

    ```sg
    var admin = app.routes.group("/admin")
    admin.use(RequireRole { role = "admin" })
    admin.get("/users", listUsers)
    admin.delete("/users/{id}", deleteUser)

    var api = app.routes.host("api.example.com")
    ```

    Its routes are found like any other; its links run after those of the app and before its endpoints, in the
    order a group inside a group is written, as `MapGroup` in ASP.NET Core and `Router::nest` in axum. A group of
    a host matches the host of the request, its port aside; two groups give one tree. A link for one route is a
    group of one.

13. **What a route says of itself, for the links before it:**

    ```sg
    app.routes.get("/orders/{id}", getOrder, Route { name = "order", policy = "staff" })
    ```

    `Route` is a struct of options, as `JsonOptions` is: `name` for links, `policy` and `anonymous` for
    authorization ([part 8, proposal 12](http-middleware.md#who-asks-and-may-they)), `cors`, `rateLimit`,
    `maxBodyBytes` (this route's limit on a body, [part 5, proposal
    15](http-server.md#what-the-application-is-given)), `timeout`, `cache` and `compress` ([part 8, proposals 16
    and 18](http-middleware.md#caching-and-compression)), `tags` and a `summary` for the description of the API; a
    group gives its own to its routes, a route's own over them. A link reads them in
    `ctx.endpoint` before the endpoint runs ([part 6, proposal 16](http-framework.md#the-pipeline)), and with them
    the template, the method and the name. A value of a type of the program, for a link of the program, is kept
    as items are, by its type (`Route { extra = ... }`,
    [part 6, proposal 11](http-framework.md#the-context-of-a-request)).

## Links made from a route

14. **A link is made from a route's name and a struct of its values:**

    ```sg
    var path = ctx.links.path("order", OrderKey { id = 7, withLines = true })   // "/orders/7?withLines=true"
    ```

    The context lends the links of the app, `ctx.links`. The struct is written by `fields.md` into the template:
    the fields named in it fill its segments, the others the query, a field at the default written for it, or a `T?`
    that is `null`, left out, so that the link reads back as the same value. Each value is escaped for where it
    goes, so a `/` in a value is `%2F` in a segment and an `&` is `%26` in a query, and a link never leads elsewhere
    than its route. A name that no route has, or a struct of another type than its route reads, is a panic, a
    mistake of the program, shown with the name and both types; a test that makes each link once finds them all. A
    program behind a path taken off in front (`pathBase`) gets it in front of every link.

## A description of the API

15. **An OpenAPI document made from the routes,** as ASP.NET Core makes one since .NET 9. *Decided before the
    part started ([choices 3102 and
    3103](../../decisions/2026-12-08.md#a-description-of-a-type-for-openapi)).* Each route's method, template,
    values of the route and the query, body, answers and errors, from the types of its function, and from
    `Route`'s `tags` and `summary`; served at a path the program names, or written to a file when the program is
    built, for the clients made from it. It needs the language to describe a type, its fields, their types and
    names outside and which have a default, without a value: `describe`, a third member the compiler makes from
    the fields, beside `encode` and `decode` ([`fields.md`, proposal 14](fields.md#a-description-of-a-type)). It
    is the last slice of this part, built without waiting for a program that asks. The checks of
    [`IValidatable`](http-framework.md#errors) are code, so they are not in the schema; a check written as a word
    on a field ([deferred by choice 3084](../../decisions/2026-12-07.md#two-words-on-a-field-again)) would be.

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
  it; [`fields.md`, proposal 14](fields.md#a-description-of-a-type) sets it out. For the last slice.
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

*Before the preview ([choices 3581, 3582 and 3585](../../decisions/2026-12-16.md#the-last-large-work-before-the-preview)): every slice, after the inventory of ASP.NET Core, which may write this page again, and after [the async function kept as a value](async-function-values.md).*

1. **Templates and the tree:** templates checked, the tree, the most specific, ties refused at the start, 405,
   `HEAD`, `OPTIONS`, the slash, the fallback; endpoints that read from the context; the measurement on GitHub's
   routes.
2. **What an endpoint asks for and gives:** the shapes, the format of a route and a query, the body by its type,
   the answers of `std`.
3. **Groups and what a route says:** groups of a prefix and of a host, their links, `Route`, `ctx.endpoint`.
4. **Links made from a route.**
5. **A description of the API,** with the description of a type, the last slice of the part.

Each slice is tested interpreted and compiled, under the sanitizers; the reading of a path, a route and a query is
fuzzed, and so is the making of a tree from templates; each is measured before and after, the two taken in turns.
