# The surface of ASP.NET Core, item by item

*Written on 16 December 2026, as [choice 3585](../../decisions/2026-12-16.md#the-last-large-work-before-the-preview)
asks, before parts 6 to 8 are built. The measure is ASP.NET Core 10 (November 2025), its minimal APIs and what of
MVC is worth having, with the libraries Microsoft ships beside it. Each item says what SG does with it, and where:
the pages of [the framework](http-framework.md) (part 6), [routing](http-routing.md) (part 7), [the
middleware](http-middleware.md) (part 8) and [the server](http-server.md) (part 5). Where the pages had nothing,
or where the inventory found a reason to change them, the item points to the choice the user made of it ([3586 to
3603](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core)); the pages carry those choices as proposals,
gone over when each part starts.*

**On this page:** [How to read it](#how-to-read-it) · [The host](#the-host) · [Settings](#settings) ·
[Services](#services) · [The pipeline](#the-pipeline) · [The order of the middleware](#the-order-of-the-middleware) ·
[The context of a request](#the-context-of-a-request) · [Routing](#routing) · [Binding](#binding) ·
[Filters](#filters) · [Results](#results) · [Errors](#errors) · [Authentication](#authentication) ·
[Authorization](#authorization) · [Accounts, data protection and secrets](#accounts-data-protection-and-secrets) ·
[Requests from other sites](#requests-from-other-sites) · [In front](#in-front) · [Limits](#limits) ·
[Caching and compression](#caching-and-compression) · [Files](#files) · [Health](#health) ·
[Logs, metrics and traces](#logs-metrics-and-traces) · [Sessions and cookies](#sessions-and-cookies) ·
[OpenAPI](#openapi) · [Tests](#tests) · [MVC, pages and the rest](#mvc-pages-and-the-rest) ·
[Interfaces for the writer of a library](#interfaces-for-the-writer-of-a-library) ·
[A program of many endpoints](#a-program-of-many-endpoints) · [Versions of an API](#versions-of-an-api) ·
[What was decided on 8 December](#what-was-decided-on-8-december) · [The choices](#the-choices)

## How to read it

| Word | What SG does |
|---|---|
| **Takes** | What ASP.NET Core does, in SG's own words |
| **Otherwise** | The same need, met another way; the reason is given |
| **Leaves** | Not taken; the reason is given |
| **Later** | After the preview ([choices 3584](../../decisions/2026-12-16.md#the-last-large-work-before-the-preview) and [3597](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core)) |
| **Put off** | Taken, then put off with no date ([choice 3798](../../decisions/2026-12-19.md#the-description-of-the-api-put-off)) |
| **New** | Not on the pages before the inventory, or on them in a way it changed: a choice of [16 December 2026](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core), 3586 to 3603 |

## The host

| ASP.NET Core | SG | Where |
|---|---|---|
| `WebApplication.CreateBuilder`, `builder.Build()`, `app.Run()` | **Otherwise:** a function that builds the app, given to `HttpApp.runAsync`, because three callers run it (one process, each worker, a test) | Part 6, proposal 1 |
| `WebApplication.CreateSlimBuilder`, native AOT | **Otherwise:** a program is compiled; nothing is found at run time | - |
| The generic host without HTTP (`Host.CreateApplicationBuilder`) | **Takes:** `AppHost.runAsync`, settings, work in the background and the end, no server; it runs until it is stopped, also when its work has all ended, as .NET's does (choice 3707) | Part 6, proposal 31 |
| `IHostedService`, `BackgroundService` | **Takes:** `IBackgroundService`, added under a name the log calls it (choice 3710); one that fails stops the program, as .NET 6 and later do, and the program ends with 1, as .NET 11 ends with a code that is not 0 | Part 6, proposal 30 |
| `IHostedLifecycleService` (`StartingAsync`, `StartedAsync`, `StoppingAsync` ...) | **Leaves:** the order of the start and the end is the host's, and `start` runs before anything listens | Part 6, proposals 29 and 31 |
| `IHostApplicationLifetime.ApplicationStarted` | **New:** `await life.startedAsync(stopping)` of `AppLifetime`, which a background work waits on until the server takes connections (choices 3705 and 3706) | [choice 3595](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |
| `IHostApplicationLifetime.ApplicationStopping` | **Takes:** `ctx.stopping`, and the token of each background work | Part 6, proposals 12 and 30 |
| `IHostApplicationLifetime.StopApplication()` | **New:** `life.stop()` of `AppLifetime`, a copy of `host.lifetime`: the program stops itself, gracefully, from an endpoint or a background work | [choice 3595](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |
| `HostOptions.ShutdownTimeout` (30 s) | **Takes:** the times to stop of the server, in its settings; `server.shutdownTimeout` holds the whole end, the work in the background given what the requests leave of it (choice 3708) | Part 5, proposal 20 |
| The container disposes its singletons (`IAsyncDisposable`) as the host ends | **Leaves:** there is no container; the state is let go of by ownership and `dispose` runs, and an end that awaits is the tail of a work in the background (choice 3709) | Part 6, proposal 31 |
| Environments: `Development`, `Staging`, `Production` | **Otherwise:** `development`, `test` and `production`, the default; a staging is production with other settings | Part 6, proposal 27 |
| Content root and web root | **Otherwise:** the working folder; files are a route with a folder of their own | Part 6, proposal 23; part 8, proposal 7 |
| Hosting startup assemblies, `IStartupFilter` | **Otherwise:** a package gives a function the program calls in `start`; nothing is added that the program does not call | [choice 3596](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |
| Hot reload, browser refresh | **Leaves:** tools of an editor, not of a program | - |
| A certificate of development (`dotnet dev-certs https`) | **Later:** a tool of `sg` that makes a root for `localhost` and asks the system to trust it | [choice 3597](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |

## Settings

| ASP.NET Core | SG | Where |
|---|---|---|
| `appsettings.json`, `appsettings.{Environment}.json` | **Takes:** `settings.json`, `settings.{environment}.json` | Part 6, proposal 23 |
| The environment, `__` between levels | **Takes,** under the program's name: `SHOP__DATABASE__PORT` (choice 3101) | Part 6, proposal 23 |
| The command line | **Takes:** `--database.port=5432` | Part 6, proposal 23 |
| Key per file (Docker's secrets) | **Takes:** a variable that ends in `_FILE` | Part 6, proposal 26 |
| User secrets (`secrets.json` in the profile, in development) | **Leaves:** the file is plain text outside the folder, as Microsoft says of it; the environment and `_FILE` do the same, and a `settings.development.json` that holds no secret stays in the repository | - |
| Azure Key Vault, AWS and other stores | **Otherwise:** a store a package reads in `start`; `std` reads files, the environment and the command line | - |
| INI and XML files | **Leaves:** one format, JSON with comments | Part 6, proposal 24 |
| Binding to a class (`Bind`, `Get<T>`) | **Takes:** `host.settingsAsync<T>()`, through the code made from fields | Part 6, proposal 23 |
| `IOptions<T>`, named options | **Otherwise:** a struct, held in the state; a section is a field | Part 6, proposal 3 |
| `ASPNETCORE_URLS`, the section `Kestrel` (`Limits`, `Endpoints`) | **Takes:** the section `server`, `SHOP__SERVER__URLS` and `SHOP__SERVER__LIMITS__MAX_BODY_BYTES`, with what `start` sets over it; a time with its unit, `25s`, where Kestrel reads `00:00:25`. **Otherwise:** an endpoint of HTTPS is asked for in `start`, as the settings hold no certificate | Part 6, proposal 28 |
| `ValidateDataAnnotations`, `ValidateOnStart`, `IValidateOptions` | **Takes:** `IValidatable`, always at the start; a missing setting is an error, never a zero (choice 3155); every level of the settings is checked at one start (choice 3703) | Part 6, proposals 21 and 25 |
| `IOptionsSnapshot`, `IOptionsMonitor`, reload on change | **Leaves:** a program never holds two versions of its settings; a change is a restart or a reload of the workers | Part 6, proposal 27 |
| An unknown key passed over | **Otherwise:** an error at the start, so a misspelt name fails at once | Part 6, proposal 23 |

## Services

| ASP.NET Core | SG | Where |
|---|---|---|
| The container: singleton, scoped, transient | **Otherwise:** the state of the program is a struct; what lives for a request is a value of the endpoint (choice 3094) | Part 6, proposals 3 and 4 |
| Keyed services | **Otherwise:** two fields of the state | Part 6, proposal 3 |
| A service asked for by its type in an endpoint | **Later,** found when the program is compiled; the shapes of part 7 are the first it takes | Part 6, proposal 3 |
| `IHttpClientFactory`, typed clients | **Otherwise:** one `HttpClient` in the state, with its pool for each origin | [Part 14](http-client.md) |
| `ConfigureTestServices`, a service replaced in a test | **Otherwise:** the start written in two, the state made by the test | Part 6, proposal 33 |
| `TimeProvider` | **New:** a clock the host gives, which the links read and a test moves | [choice 3593](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |

## The pipeline

| ASP.NET Core | SG | Where |
|---|---|---|
| `app.Use`, a middleware class, `IMiddleware` | **Takes:** `IMiddleware` with `next`, a struct for each link, built at the start | Part 6, proposals 14 and 15 |
| A middleware written as a lambda | **Otherwise:** a lambda lives only for its call; a link is a struct | Part 6, "Where SG stands" |
| `app.Run` (a terminal link) | **Takes:** a link that answers and does not call `next` | Part 6, proposal 14 |
| `UseRouting`, `UseEndpoints` | **Otherwise:** the endpoint is found before the pipeline, always; `useBeforeRouting` for what changes the path | Part 6, proposals 15 and 16 |
| `Map`, `MapWhen`, `UseWhen` | **Otherwise:** groups of a prefix, of a host and of a listener; a condition of the program is an `if` inside its link | Part 7, proposal 12; [choice 3592](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |
| `ShortCircuit()` on an endpoint | **Leaves:** a route that should pass the links is `anonymous`, and the links in front (the host, forwarded headers) must run for every route | - |
| `OnStarting`, `OnCompleted` | **Otherwise:** a filter of the answer given for the time of `next` (choice 3660); what comes after is written after `next` | Part 6, proposal 18 |
| A body wrapped (compression of an answer) | **Takes,** through the same filter | Part 6, proposal 18 |
| The order of the middleware | **Takes, and checks it:** [below](#the-order-of-the-middleware) | Part 8, proposal 1 |

## The order of the middleware

ASP.NET Core writes the order of its middleware in its documentation, and a program that puts them otherwise
runs as written. SG writes the order here and on the page of the framework, and a link of `std` put out of its
place is an error at the start, which names the two links and writes the order (choice 3106). The order proposed,
with [choice 3586](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core)'s changes and ASP.NET Core's place beside each:

| | Place | Links of `std` | ASP.NET Core |
|---|---|---|---|
| 0 | Around everything | The answers of errors, as problems; development's page of the error | `UseExceptionHandler`, `UseDeveloperExceptionPage`, first |
| 1 | Before the endpoint is found | Forwarded headers, the host, the networks taken, the path taken off in front | `UseForwardedHeaders`, `UseHostFiltering`, `UsePathBase`, before `UseRouting` |
| | *The endpoint is found* | | `UseRouting` |
| 2 | In front | HTTPS and HSTS, the headers of security | `UseHsts`, `UseHttpsRedirection` |
| 3 | The log of requests | One line after the answer | `UseHttpLogging`, early |
| 4 | Cross-origin | CORS, answering a preflight | `UseCors`, after `UseRouting`, before authentication |
| 5 | Authentication | Sets `ctx.user` | `UseAuthentication` |
| 6 | The language of the request | After the preview ([localization](localization.md)) | `UseRequestLocalization` |
| 7 | Protection against other sites | `Sec-Fetch-Site` and `Origin` | `UseAntiforgery`, after authentication and authorization |
| 8 | Authorization | Policies read from the endpoint | `UseAuthorization` |
| 9 | Sessions | Read when first asked for | `UseSession`, after authorization |
| 10 | Limits on rate | Partitions by user, address or the program's key | `UseRateLimiter`, after `UseRouting` |
| 11 | Timeouts | The route's time | `UseRequestTimeouts`, after `UseRouting` |
| 12 | Caching | Answers kept for the next client, conditional requests | `UseOutputCache`, after CORS |
| 13 | Compression | The filter of the answer | `UseResponseCompression`, before what writes the answer |
| 14 | The program's links | Where the program writes them, after the links of `std` it names | Anywhere |
| 15 | The groups' links, then the endpoint's filters, then the endpoint | Outer group first | Endpoint filters, then the handler |

Two places differ from ASP.NET Core, each on purpose. Limits on rate run after authorization, so that a limit by
the user knows the user; a flood that should be stopped before a token is checked is stopped by a limit of the
server's ([part 5](http-server.md#limits)) or of the proxy. Files are a route and have no place of their own
([choice 3586](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core)): they pass every link, as `MapStaticAssets` makes them since .NET 9, where
`UseStaticFiles` before authorization served them to anyone.

## The context of a request

| ASP.NET Core | SG | Where |
|---|---|---|
| `HttpContext` with `Request`, `Response`, `Connection`, `User`, `Items` | **Takes,** its parts lent apart | Part 6, proposal 5 |
| `Features` (by type) | **Otherwise:** what `std` adds has a part or a field; what a program adds is an item, by its type | Part 6, proposal 11 |
| `Items` (by any key) | **Takes:** values of any type under the keys a program gives, read back by the key and the type | Part 6, proposal 11 |
| `RequestAborted`, `TraceIdentifier` | **Takes:** `ctx.aborted`, `ctx.traceId` (W3C) | Part 6, proposals 12 and 13 |
| `HttpContext.Abort()` | **New:** a link or an endpoint that cuts the connection on purpose (a client that sends garbage on a stream) | [choice 3595](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |
| `IHttpContextAccessor` | **Leaves:** a function that uses the context says so in its signature | Part 6, "Not taken" |
| `Request.Path`, `PathBase`, `Query`, `Headers`, `Cookies`, `Scheme`, `Host`, `Protocol` | **Takes,** lent where they lie; the protocol is `majorVersion()` of [HTTP/2](http2.md) | Part 6, proposal 6 |
| Typed headers (`GetTypedHeaders`: `Accept` with its weights, `If-None-Match`, `Range`) | **New:** a reader of the lists of RFC 9110 and their weights, which the answers of errors, files and compression need already | [choice 3595](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |
| `Body`, `BodyReader`, `ReadFromJsonAsync`, `ReadFormAsync` | **Takes:** whole, as a stream, as JSON, in place, forms and parts | Part 6, proposals 7 and 8 |
| `EnableBuffering` (the body read twice) | **Leaves:** a link that needs the bytes and the JSON (the signature of a webhook) reads the body whole and reads JSON from those bytes | - |
| `Response.StatusCode`, `Headers`, `Cookies.Append`, `WriteAsync`, `SendFileAsync`, `HasStarted`, `Redirect` | **Takes,** cookies safe by default, a redirect to the site's own paths unless said | Part 6, proposal 9 |
| `Cookies.Delete` | **New:** a cookie taken away with the same path and domain it was set with | [choice 3595](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |
| Trailers (`AppendTrailer`) | **Takes,** with HTTP/2, for gRPC | [HTTP/2](http2.md) |
| Synchronous input and output (`AllowSynchronousIO`) | **Leaves:** a request is read and written by awaiting | - |

## Routing

| ASP.NET Core | SG | Where |
|---|---|---|
| `MapGet`, `MapPost`, `MapPut`, `MapPatch`, `MapDelete`, `MapMethods` | **Takes:** `get`, `post`, `put`, `patch`, `delete`, `map` (choice 3096) | Part 7, proposal 9 |
| Templates: `{id}`, `{*rest}` | **Takes** (choice 3098) | Part 7, proposal 1 |
| Constraints `{id:int}`, optional `{id?}`, defaults `{id=1}`, regular expressions | **Leaves:** the type reads the value; a segment that may be missing is two routes | Part 7, proposal 1 and "Not taken" |
| Case ignored | **Takes,** for the letters of ASCII alone (choice 3099) | Part 7, proposal 2 |
| The most specific wins; a tie is a 500 at a request | **Otherwise:** a tie is an error at the start | Part 7, proposal 4 |
| 405 with `Allow`, `HEAD` from `GET` | **Takes;** `OPTIONS` with `allow` too | Part 7, proposal 5 |
| `MapFallback`, `MapFallbackToFile` | **Takes:** `routes.fallback(f)`, and the files of the site under `/` | Part 7, proposal 5; part 8, proposal 7 |
| The slash at the end | **Otherwise:** two paths, and a 308 to the one that has a route (choice 3100) | Part 7, proposal 3 |
| `MapGroup`, `RequireHost` | **Takes:** groups of a prefix and of a host, each with a state, links and filters of its own; of one template, a host before `*.` and a name before none, and the rest refused at the start (choices 3764 to 3767) | Part 7, proposal 12 |
| `RequireHost("*:8081")`, an endpoint on one port only | **New:** a group of a listener, for routes of administration that only an inner port or a Unix socket reaches; built (choice 3765) | [choice 3592](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |
| Metadata: `WithName`, `WithTags`, `RequireAuthorization`, `RequireCors`, `RequireRateLimiting`, `CacheOutput`, `WithRequestTimeout`, `DisableAntiforgery` | **Takes:** `Route { ... }`, one struct of options, a group's under a route's own; `name` and `maxBodyBytes` built (3768 to 3772), the others with what reads them; `GetEndpoint()` is `ctx.endpoint` | Part 7, proposal 13 |
| `LinkGenerator`, `CreatedAtRoute` | **Otherwise:** made from the function, its values checked by the compiler: `ctx.links.path(getTenant, TenantKey { id = 7 })` | Choice 3599 |
| Routes added while serving (`EndpointDataSource`) | **Leaves:** the tree is made once and read without a lock | Part 7, "Not taken" |
| Attribute routing (`[HttpGet("...")]`) | **Leaves:** routes are added in one place | Part 7, "Not taken" |
| API versioning (`Asp.Versioning`) | **New:** [below](#versions-of-an-api) | Choice 3603 |

## Binding

| ASP.NET Core | SG | Where |
|---|---|---|
| Any parameter, inferred from its type and name | **Otherwise:** a few shapes, each a method of its own name; the language has no overloads | Part 7, proposal 9 |
| `[FromRoute]`, `[FromQuery]`, `[AsParameters]` | **Takes:** one struct; a field named in the template is the route's, the others the query's | Part 7, proposal 7 |
| `[FromBody]`, `[FromForm]` | **Takes:** the body after the struct, read by its `Content-Type`, JSON or a form | Part 7, proposal 8 |
| `[FromHeader]` | **Leaves:** a header is read from the context; the struct of the route and the query has no third source, which would need a word on a field | Part 6, proposal 6 |
| `[FromServices]`, `[FromKeyedServices]` | **Otherwise:** `read S state` | Part 7, proposal 9 |
| `HttpContext`, `CancellationToken`, `ClaimsPrincipal`, `Stream`, `PipeReader`, `IFormFile` as parameters | **Otherwise:** all from the context, the last parameter of every shape | Part 7, proposal 9 |
| `TryParse`, `BindAsync` (a type that reads itself) | **Otherwise:** a type of the program reads itself through the code made from fields, or writes its `decode` | [`fields.md`](fields.md) |
| Validation (.NET 10 `AddValidation`, data annotations, `IValidatableObject`) | **Takes:** `IValidatable`, called by the `decode` the compiler makes (choice 3092); built, with `Checks.fail`, `length` and `range` (choices 3665 to 3669); a struct inside another is checked with what holds it, as the visitor of MVC goes down a model, and one answer lists every check that fails (choice 3703) | Part 6, proposal 21 |
| A 400 with `ValidationProblemDetails` | **Otherwise:** a problem of RFC 9457 with `errors` as its example writes them; a body that reads but fails is 422 (choice 3093); built, each error with its pointer, code and message (choices 3670 to 3675) | Part 6, proposal 20 |
| JSON read with the case of names ignored (the defaults of the web) | **Otherwise:** names are read as written; `NameCase` names another case | [`json.md`](json.md) |

## Filters

| ASP.NET Core | SG | Where |
|---|---|---|
| Endpoint filters (`IEndpointFilter`, `AddEndpointFilter`) that see the arguments | **New:** a filter that runs after the arguments are read and checked, lent them by their type, and may answer in place of the endpoint; built for every route with `app.routes.filter`, those of `add` too, the first outermost (choices 3750 to 3754), and for a group's routes with its `filter`, after those of every route (choice 3767) | [choice 3587](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |
| MVC's filters of authorization, resources, actions, exceptions and results | **Otherwise:** authorization is a link; a filter of [choice 3587](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) does what an action filter does; an error is a value, so there is no filter of exceptions; the answer is a type that writes itself | - |
| A filter on a group | **Takes,** with the group's links | Part 7, proposal 12 |

## Results

| ASP.NET Core | SG | Where |
|---|---|---|
| `Ok`, `Json`, `Created`, `Accepted`, `NoContent`, `Text`, `Content`, `Bytes`, `File`, `PhysicalFile` | **Takes:** `Json<T>`, `Created<T>`, `Accepted<T>`, `NoContent`, `Text`, `Bytes`, `FileAnswer` | Part 7, proposal 11 |
| `Redirect`, `LocalRedirect`, `RedirectToRoute` | **Takes:** `Redirect` to a path of the site; `Redirect.away` for another site | Part 7, proposal 11 |
| `NotFound`, `BadRequest`, `Conflict`, `Problem`, `ValidationProblem`, `Unauthorized` | **Otherwise:** an error is an `HttpError`, answered as a problem | Part 6, proposal 19 |
| `StatusCode(n)`, `Empty` | **New:** a success of a status and no body | [choice 3594](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |
| `Stream` | **New:** an answer copied from a reader, with its type and length | [choice 3594](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |
| `ServerSentEvents` (.NET 10) | **New:** a writer of events over `text/event-stream` | [choice 3594](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |
| `IAsyncEnumerable<T>` written as a JSON array as it comes | **Later:** an [iterator function](../../decisions/2026-12-05.md#an-iterator-function) is not async; until one is, the endpoint writes through `ctx.response` | - |
| `Results<Ok<T>, NotFound>` | **Otherwise:** a union of the program that names `IAnswer` | Part 7, proposal 11 |
| `IResult` of the program | **Takes:** `IAnswer` | Part 7, proposal 11 |
| `Challenge`, `Forbid`, `SignIn`, `SignOut` | **New,** with the schemes of authentication | [choice 3588](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |
| Content negotiation, formatters of XML | **Leaves:** JSON, and a line of text for an error to a client that takes no JSON | Part 6, proposal 20 |

## Errors

| ASP.NET Core | SG | Where |
|---|---|---|
| `UseExceptionHandler`, `IExceptionHandler` | **Otherwise:** an error is a value of `HttpError`; the program turns its own errors into it | Part 6, proposal 19 |
| `AddProblemDetails`, `IProblemDetailsService` | **Takes:** every error answered as a problem of RFC 9457 (choice 3093); built, a line of text to a client whose `Accept` takes no JSON (choices 3670 to 3674) | Part 6, proposal 20 |
| `CustomizeProblemDetails` | **New:** a value the app is given that adds members to every problem, or turns an error of the program into one; built, `app.shapeProblems(...)` with an `IProblemShaper` (choice 3675) | [choice 3596](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |
| `UseDeveloperExceptionPage` | **Takes,** in `development` alone | Part 6, proposal 22 |
| `UseStatusCodePages` | **Leaves:** the answers of errors are the problems | Part 8, "Not taken" |
| An unhandled exception answered 500 | **Otherwise:** a panic ends the task of the connection (choices 2619 to 2634) | Part 6, proposal 19 |

## Authentication

| ASP.NET Core | SG | Where |
|---|---|---|
| `AuthenticationHandler<T>`, schemes | **Takes:** `IAuthenticationScheme` | Part 8, proposal 11 |
| A default scheme, several schemes, a scheme chosen by the request (`ForwardDefaultSelector`) | **New:** cookies for the pages and a bearer for `/api` in one program | [choice 3588](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |
| `SignInAsync`, `SignOutAsync`, `ChallengeAsync`, `ForbidAsync` | **New** | [choice 3588](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |
| Cookies | **Takes,** sealed by a ring of keys, an absolute life beside the sliding one, a stamp checked every 5 minutes | Part 8, proposal 11 |
| JWT bearer | **Takes,** the algorithm fixed by the key | Part 8, proposal 11 |
| A key of an API | **Takes** (ASP.NET Core has none of its own) | Part 8, proposal 11 |
| OpenID Connect | **Takes,** with PKCE, and `email_verified` | Part 8, proposal 11 |
| OAuth 2.0 of a provider that is not OpenID Connect (GitHub, and the `AspNet.Security.OAuth.Providers` beside it) | **New:** a login through such a site, its user read from its own address | [choice 3588](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |
| A certificate of a client (`Certificate`) | **New:** the scheme that takes the certificate TLS checked ([part 12, proposal 11](tls.md)) | [choice 3588](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |
| `Negotiate` (Kerberos, NTLM), WS-Federation | **Leaves:** a domain of Windows and a protocol of the past | - |
| `BearerToken` of .NET 8 (opaque tokens of Identity) | **Leaves:** a cookie for a browser, JWT or a key of an API for a program | - |
| Passkeys (WebAuthn, Identity of .NET 10) | **Later** | [choice 3597](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |

## Authorization

| ASP.NET Core | SG | Where |
|---|---|---|
| Policies, requirements, roles, claims | **Takes** | Part 8, proposal 12 |
| `FallbackPolicy`, `[AllowAnonymous]` | **Takes** (choice 3104) | Part 8, proposal 12 |
| `IAuthorizationHandler` of the program | **Takes:** a requirement of the program's own, an async check | Part 8, proposal 12 |
| Authorization of a resource (`IAuthorizationService.AuthorizeAsync(user, order, "owner")`) | **New:** the same policies, called by an endpoint with the value it read | [choice 3589](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |
| `IAuthorizationMiddlewareResultHandler` | **Otherwise:** a scheme says how it asks for credentials and how it refuses | Part 8, proposal 11 |

## Accounts, data protection and secrets

| ASP.NET Core | SG | Where |
|---|---|---|
| ASP.NET Core Identity: a store of users, its tables, its pages, `MapIdentityApi` | **New:** the parts an account is made of, without the store, the tables or the pages | [choice 3590](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |
| The hash of a password (PBKDF2 in Identity) | **Takes:** [part 11](crypto.md#passwords) (choice 3116) | Part 11 |
| Lockout after failures | **New:** counted for the account, as limits on rate partition by it | [choice 3590](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |
| Tokens of a purpose that run out (a reset of a password, a confirmed email) | **New** | [choice 3590](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |
| Two factors by TOTP | **New** | [choice 3590](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |
| The security stamp | **Takes,** in the scheme of cookies | Part 8, proposal 11 |
| Data Protection: purposes, a ring of keys, keys that run out, keys kept in a folder or a store, keys encrypted at rest | **New:** as an API of its own, not only inside the scheme of cookies, with keys shared by several servers | [choice 3591](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |
| `Secret` values that never reach a log | **Takes** (ASP.NET Core has none) | Part 6, proposal 26 |

## Requests from other sites

| ASP.NET Core | SG | Where |
|---|---|---|
| CORS by policies | **Takes;** any origin with credentials is an error when the policy is made | Part 8, proposal 9 |
| Antiforgery (hidden tokens, required for forms of minimal APIs since .NET 8) | **Otherwise:** `Sec-Fetch-Site` and `Origin`, Go 1.25's `CrossOriginProtection`, on by default with cookies | Part 8, proposal 10 |
| `CookiePolicy` (consent, the least `SameSite`) | **Otherwise:** cookies safe by default; consent is the program's page | Part 6, proposal 9 |

## In front

| ASP.NET Core | SG | Where |
|---|---|---|
| `UseForwardedHeaders`, `KnownProxies`, `ForwardLimit` | **Takes,** only from the proxies named, one hop by default | Part 8, proposal 3 |
| The PROXY protocol | **Takes** (Kestrel has none of its own) | Part 5, slice 4 |
| `UseHostFiltering` | **Takes,** and networks taken or refused | Part 8, proposal 4 |
| `UseHttpsRedirection`, `UseHsts` | **Takes:** 308, a year, never on `localhost` | Part 8, proposal 5 |
| Headers of security | **Takes** (ASP.NET Core sets none) | Part 8, proposal 6 |
| `UsePathBase` | **Takes:** `pathBase` | Part 6, proposal 6 |
| URL rewriting | **Leaves:** a link before routing, in code | Part 8, "Not taken" |

## Limits

| ASP.NET Core | SG | Where |
|---|---|---|
| Kestrel's limits: the head, the body, the rates, keep-alive | **Takes** | Part 5, proposals 9 and 10 |
| `IHttpMaxRequestBodySizeFeature`, `[RequestSizeLimit]` | **Takes:** the route's `maxBodyBytes`, set when the route is found, as ASP.NET Core 8 sets `IRequestSizeLimitMetadata`; built (3770) | Part 7, proposal 13 |
| `FormOptions` | **Takes** (built, choices 3438 to 3443) | Part 6, proposal 8 |
| Rate limiting: fixed and sliding windows, tokens, concurrency, partitions | **Takes;** an address of IPv6 by its `/64`; no queue | Part 8, proposal 13 |
| `UseRequestTimeouts` | **Takes** | Part 8, proposal 14 |
| `UseRequestDecompression` | **Takes,** bounded by what comes out; off unless a route takes it | Part 8, proposal 15 |

## Caching and compression

| ASP.NET Core | SG | Where |
|---|---|---|
| Output caching: policies, tags, eviction, one request fills a key, a store of the program's | **Takes** | Part 8, proposal 16 |
| Response caching (the cache of HTTP, by `cache-control`) | **Leaves:** a cache that follows the client's headers belongs in a proxy | Part 8, "Not taken" |
| `IMemoryCache`, `IDistributedCache`, `HybridCache` | **Later:** a cache of the program's own values, with one fill for each key | [choice 3597](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |
| Conditional requests (`ETag`, 304, 412) | **Takes,** for any endpoint | Part 8, proposal 17 |
| Response compression: gzip, brotli, off over HTTPS | **Takes;** zstd too, with [part 16](compression.md) (choice 3105) | Part 8, proposal 18 |

## Files

| ASP.NET Core | SG | Where |
|---|---|---|
| `UseStaticFiles`, `UseDefaultFiles` | **Otherwise:** a route of files, under every link ([choice 3586](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core)) | Part 8, proposal 7 |
| `MapStaticAssets` (.NET 9): compressed beforehand, `ETag`, `immutable` | **Takes,** without the build step: files compressed beside it, `immutable` for names with a hash | Part 8, proposal 8 |
| `UseDirectoryBrowser` | **Leaves** | Part 8, "Not taken" |
| `FileExtensionContentTypeProvider`, `ServeUnknownFileTypes` | **Takes:** a table of types; an unknown one is `application/octet-stream`, never guessed | Part 8, proposal 8 |
| `PhysicalFileProvider` | **Takes:** `Directory.openRoot`, which no path leads out of | Part 8, proposal 7 |

## Health

| ASP.NET Core | SG | Where |
|---|---|---|
| `AddHealthChecks`, `MapHealthChecks`, tags for live and ready | **Takes:** `/health/live` and `/health/ready`, checks run together within 5 s, the result kept a second | Part 8, proposal 19 |
| `IHealthCheckPublisher` | **Leaves:** the platform asks | - |
| A probe only on an inner port | **New,** with groups of a listener | [choice 3592](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |

## Logs, metrics and traces

| ASP.NET Core | SG | Where |
|---|---|---|
| `ILogger`, categories, scopes, structured fields, providers | **Later** ([observability](observability.md), choice 3584); until then the framework writes through `Log` | Part 6 |
| `UseHttpLogging`, W3C's log | **Takes** the line of a request, without the values of a route unless named (choice 3145); **leaves** W3C's format | Part 8, proposal 20 |
| Metrics (`http.server.request.duration`), `ActivitySource` | **Later** (choice 3584); the `traceId` is made now | Part 6, proposal 13 |

## Sessions and cookies

| ASP.NET Core | SG | Where |
|---|---|---|
| `UseSession`, `ISession`, a store in memory or distributed | **Takes,** read when first asked for, written back only when changed, made anew at a login | Part 8, proposal 21 |
| `CookieOptions`, off but for the path | **Otherwise:** on by default (`HttpOnly`, `Secure`, `SameSite=Lax`) | Part 6, proposal 9 |

## OpenAPI

| ASP.NET Core | SG | Where |
|---|---|---|
| `AddOpenApi`, `MapOpenApi` (.NET 9), OpenAPI 3.1 (.NET 10) | **Put off** (3798): from the routes and a description of each type (choices 3102 and 3103) | Part 7, proposal 15 |
| Transformers of the document, of an operation, of a schema | **New, put off** (3798): as interfaces for a library | [choice 3596](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |
| Descriptions from the comments of the code (.NET 10) | **New, put off** (3798): the doc comment of a type, a field and an endpoint goes into the description | [choice 3596](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |
| Swagger UI | **Leaves:** a page served by a package | - |
| The document written when the program is built | **Put off** (3798) | Part 7, proposal 15 |

## Tests

| ASP.NET Core | SG | Where |
|---|---|---|
| `WebApplicationFactory`, `TestServer` | **Otherwise:** the program's own start against the real server, over a stream in memory | Part 6, proposal 32, after the preview (3711) |
| A client that keeps cookies | **Takes** | Part 6, proposal 32, after the preview (3711) |
| A scheme of authentication only for tests | **Leaves:** a scheme turned on by the environment would let any user in if production were started as `test`; a test signs in as a client does, or makes a token with a key of its settings | - |
| `FakeTimeProvider` | **New,** with the clock | [choice 3593](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) |

## MVC, pages and the rest

| ASP.NET Core | SG | Where |
|---|---|---|
| Controllers | **Otherwise:** a folder for each feature, its functions and a function that adds its routes ([below](#a-program-of-many-endpoints)) | Choices 3598 to 3602 |
| Views, Razor Pages, view components, tag helpers, Blazor | **Leaves:** HTML is a [template](template.md), written by the endpoint | Part 6, "Not taken" |
| SignalR | **Later:** WebSocket comes first, after the preview (choice 3584) | [WebSocket](websockets.md) |
| gRPC | **Later,** a package over HTTP/2 and its trailers | [HTTP/2](http2.md) |
| HTTP/3 | **Later** | [HTTP/2](http2.md) |
| Localization | **Later** (choice 3584) | [Localization](localization.md) |
| Feature flags (`Microsoft.FeatureManagement`) | **Leaves:** a setting | - |

## Interfaces for the writer of a library

Each layer is open through an interface, as .NET opens it, so a package adds what `std` does not have:

| Layer | Interface | A package writes |
|---|---|---|
| The server | `IHttpApplication`, the middleware of a connection | Another framework; a filter of connections |
| The pipeline | `IMiddleware` | A link |
| An answer | `IAnswerFilter`, `IAnswer` | A filter of the body; an answer of a format |
| An endpoint | `IEndpointFilter` ([choice 3587](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core)) | A check around endpoints |
| Errors | The shaper of problems ([choice 3596](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core)) | Members of every problem |
| Who asks | `IAuthenticationScheme`, a requirement of a policy | A login through another site |
| Accounts | The store of keys ([choice 3591](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core)) | Keys in a database or a vault |
| Limits | A partition of the program's | A limit by tenant |
| Caching | The store of answers | A cache shared by several servers |
| Sessions | `ISessionStore` | Sessions in a database |
| Health | `IHealthCheck` | A check of a queue |
| Work in the background | `IBackgroundService` | A reader of a queue |
| OpenAPI | Transformers ([choice 3596](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core)), put off with the description (3798) | Examples, security schemes |
| Routes | A group, passed to a function of the package ([choice 3596](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core)) | The routes of a feature |
| Versions | `IApiVersionReader` ([choice 3603](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core)) | A version read from where a company keeps it |

## What was decided on 8 December

The inventory finds no reason against what was decided before the parts started, so each stands: the checks of
what was read (3092), the answers as problems (3093), the state and items (3094), the shapes of an endpoint
(3096), templates, the case of a path and the slash (3098 to 3100), the names in the
environment (3101), the description of a type (3102, 3103), authorization's fallback, compression over HTTPS and
the order checked (3104 to 3106), the log's path (3145), `HttpError` open (3148) and a setting left unset (3155).
[choice 3586](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) changes the list of places that the page of middleware proposes, not choice 3106,
which checks whatever list is decided.

## A program of many endpoints

ASP.NET Core keeps the endpoints of a feature in a controller, `TenantController.cs`: the file holds the feature,
`[Route("api/[controller]")]` gives the prefix, the action's name (`GetById`) names the endpoint in the log, the
controller's name is the tag of OpenAPI, and the constructor is given what the feature needs. In SG a folder is a
module ([modules](../../rules/modules.md#module)), and the folder of a feature takes the controller's place
(choices 3598 to 3602):

```
shop/
  main.sg              // start and main
  tenants/             // the module shop.tenants, in place of TenantController.cs
    types.sg           // TenantKey, NewTenant, Tenant
    state.sg           // struct Tenants: what this feature needs, and nothing else
    endpoints.sg       // getTenant, listTenants, createTenant
    routes.sg          // public void addRoutes(ref RouteGroup<Tenants> group)
  orders/
```

```sg
// tenants/routes.sg
public void addRoutes(ref RouteGroup<Tenants> group) {
    group.get("/{id}", getTenant)
    group.get("/", listTenants)
    group.post("/", createTenant)
}

// main.sg, in start
tenants.addRoutes(ref app.routes.group("/api/tenants", share shop.tenants))
```

| What a controller gives | In SG |
|---|---|
| The file of a feature | The folder, a module (3598) |
| The prefix, `[Route("api/[controller]")]` | The group the feature's routes are added to |
| The name of an endpoint in the log and in errors | The module and the function, `tenants.getTenant`, with nothing written (3598) |
| The tag of OpenAPI | The module's last name, `tenants`, unless the group gives one (3598); put off with the description (3798) |
| `operationId` | The endpoint's name (3598); put off with the description (3798) |
| `CreatedAtAction`, `Url.Action` | A link made from the function, checked by the compiler (3599) |
| What the constructor is given | The state of the group, a `share` of a `shared` field of the program's state, `read Tenants state` (3600) |
| A test that calls the action | `TestContext`, a type of a library after the preview, the endpoint called as a function, its answer a value of its type (3601, 3711) |
| Areas | A group inside a group |

The site says this on a page of its own (3602).

## Versions of an API

ASP.NET Core's versions come from `Asp.Versioning`, a library of Microsoft's beside it. The user took them
(choice 3603), and the shape on 19 December 2026 (choices 3787 to 3790); the routes, readers and problems are
built, and so is what an answer says (choices 3789 to 3793):

| `Asp.Versioning` | SG |
|---|---|
| `ApiVersion`: a major and a minor, a date (`2026-12-16`), a status | `ApiVersion`, read by `ApiVersion.parse`: `1`, `1.0`, a date, a date before numbers, a status after `-`; equal, in order and written as there. *Built* |
| Readers: the query (`api-version`), a segment of the path, a header, a parameter of the media type; several combined | The segment `{version}`, a `v` and the version (choice 3788), and `app.routes.versioning`, an `ApiVersioning`: the query `api-version` by default, a header and a parameter of the media type by name, and readers of the program's own, `IApiVersionReader`. Two places that say versions that are not the same are answered 400. *Built* |
| `NewApiVersionSet`, `HasApiVersion`, `MapToApiVersion` | `Route.versions`, text read at the start (choice 3787): a group's for each of its routes, a route's among its group's. A route of several versions is one route and one endpoint, so its name and its links stay one (3598, 3599). *Built* |
| `IsApiVersionNeutral` | A route of no versions (health, files). *Built* |
| `AssumeDefaultVersionWhenUnspecified`, `DefaultApiVersion` | `ApiVersioning.assumed`, `null` by default, as there: a request of no version is answered 400. *Built* |
| An unknown version: 400, `UnsupportedApiVersion`; 404 when only the path says it | The same, a problem whose `type` is a page of `sg-lang.org`, which names the versions the path is served in. *Built* |
| `ReportApiVersions`: `api-supported-versions`, `api-deprecated-versions` | `ApiVersioning.report`, off by default as there (choice 3789): the versions of the routes of the path, in the answer of the endpoint, its error, and the 400 of a version. *Built* |
| Policies of deprecation and sunset, `options.Policies` | `ApiVersioning.policies`, an `ApiVersionPolicy` for each version (choice 3790), its moments a date or RFC 3339 read at the start (choice 3791): `deprecation` (RFC 9745), `sunset` (RFC 8594) and a `link` to the program's page, written when `report` is on; a deprecation after the sunset and a policy of a version no route serves are errors of the start (choices 3792, 3793). *Built* |
| The version in the request | `ctx.apiVersion`. *Built* |
| Links in the version of the request | A link made in a request of version 2 is a link of version 2, unless its struct has a field `version`. *Built* |
| A document of OpenAPI for each version | One for each, its deprecated operations marked `deprecated`; put off with the description (3798) |

## What was decided on 8 December

The inventory finds no reason against what was decided before the parts started, so each stands: the checks of
what was read (3092), the answers as problems (3093), the state and items (3094), the shapes of an endpoint
(3096), templates, the case of a path and the slash (3098 to 3100), the names in the
environment (3101), the description of a type (3102, 3103), authorization's fallback, compression over HTTPS and
the order checked (3104 to 3106), the log's path (3145), `HttpError` open (3148) and a setting left unset (3155).
[choice 3586](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) changes the list of places that the page of middleware proposes, not choice 3106,
which checks whatever list is decided.

## A program of many endpoints

ASP.NET Core keeps the endpoints of a feature in a controller, `TenantController.cs`: the file holds the feature,
`[Route("api/[controller]")]` gives the prefix, the action's name (`GetById`) names the endpoint in the log, the
controller's name is the tag of OpenAPI, and the constructor is given what the feature needs. In SG a folder is a
module ([modules](../../rules/modules.md#module)), and the folder of a feature takes the controller's place
(choices 3598 to 3602):

```
shop/
  main.sg              // start and main
  tenants/             // the module shop.tenants, in place of TenantController.cs
    types.sg           // TenantKey, NewTenant, Tenant
    state.sg           // struct Tenants: what this feature needs, and nothing else
    endpoints.sg       // getTenant, listTenants, createTenant
    routes.sg          // public void addRoutes(ref RouteGroup<Tenants> group)
  orders/
```

```sg
// tenants/routes.sg
public void addRoutes(ref RouteGroup<Tenants> group) {
    group.get("/{id}", getTenant)
    group.get("/", listTenants)
    group.post("/", createTenant)
}

// main.sg, in start
tenants.addRoutes(ref app.routes.group("/api/tenants", share shop.tenants))
```

| What a controller gives | In SG |
|---|---|
| The file of a feature | The folder, a module (3598) |
| The prefix, `[Route("api/[controller]")]` | The group the feature's routes are added to |
| The name of an endpoint in the log and in errors | The module and the function, `tenants.getTenant`, with nothing written (3598) |
| The tag of OpenAPI | The module's last name, `tenants`, unless the group gives one (3598) |
| `operationId` | The endpoint's name (3598) |
| `CreatedAtAction`, `Url.Action` | A link made from the function, checked by the compiler (3599) |
| What the constructor is given | The state of the group, a `share` of a `shared` field of the program's state, `read Tenants state` (3600) |
| A test that calls the action | `TestContext`, a type of a library after the preview, the endpoint called as a function, its answer a value of its type (3601, 3711) |
| Areas | A group inside a group |

The site says this on a page of its own (3602).

## Versions of an API

ASP.NET Core's versions come from `Asp.Versioning`, a library of Microsoft's beside it. The user took them
(choice 3603); the shape below is proposed, and gone over when part 7 starts:

| `Asp.Versioning` | Proposed for SG |
|---|---|
| `ApiVersion`: a major and a minor, or a date (`2026-12-16`) | `ApiVersion`, either; written `1`, `1.0`, `v1` or a date |
| Readers: the query (`api-version`), a segment of the path, a header, a parameter of the media type; several combined | `IApiVersionReader`; `std` has the four; by default the query `api-version` and the segment, as `Asp.Versioning` reads by default. Two readers that read two versions in one request are answered 400 |
| `NewApiVersionSet`, `HasApiVersion`, `MapToApiVersion`, `HasDeprecatedApiVersion` | `api.versions(1, 2)`, a group of the versions it serves; a route of several versions is one route and one endpoint, so its name and its links stay one (3598, 3599) |
| `IsApiVersionNeutral` | A route outside every group of versions (health, files) |
| `AssumeDefaultVersionWhenUnspecified`, `DefaultApiVersion` | Off by default, as there: a request of no version is answered 400; on, the default the program names |
| An unknown version: 400, `UnsupportedApiVersion` | 400, a problem whose `type` is a page of `sg-lang.org` |
| `ReportApiVersions`: `api-supported-versions`, `api-deprecated-versions` | Both, on every answer of a route of versions |
| Policies of deprecation and sunset | `deprecation` (RFC 9745) and `sunset` (RFC 8594), with a `link` to the program's page, for a version the program marks |
| The version in the request | `ctx.apiVersion` |
| Links in the version of the request | A link made in a request of version 2 is a link of version 2 |
| A document of OpenAPI for each version | One for each, its deprecated operations marked `deprecated` |

## What was decided on 8 December

The inventory finds no reason against what was decided before the parts started, so each stands: the checks of
what was read (3092), the answers as problems (3093), the state and items (3094), the shapes of an endpoint
(3096), templates, the case of a path and the slash (3098 to 3100), the names in the
environment (3101), the description of a type (3102, 3103), authorization's fallback, compression over HTTPS and
the order checked (3104 to 3106), the log's path (3145), `HttpError` open (3148) and a setting left unset (3155).
Choice 3586 changes the list of places that the page of middleware proposed, not choice 3106, which checks
whatever list is decided. Choice 3599 changes how routing's proposal 14 makes a link, which was not decided before.

## The choices

Approved on 16 December 2026 ([the record](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core)):

| # | What |
|---|---|
| 3586 | Files are a route under every link; sessions after authorization; the order written beside ASP.NET Core's |
| 3587 | `IEndpointFilter`, after the arguments are read and checked, lent them by their type |
| 3588 | A default scheme and one chosen by the request; signing in and out; OAuth 2.0; the certificate of a client |
| 3589 | `ctx.authorizeAsync(policy, resource)` |
| 3590 | Tokens of a purpose, TOTP, failures counted for the account, the stamp; no store, no tables, no pages |
| 3591 | Data protection as an API, its ring in a folder or an `IKeyStore`, shared by several servers |
| 3592 | `app.routes.listener(name)` |
| 3593 | A clock from `AppHost`, which a test moves |
| 3594 | `Status(n)`, `StreamAnswer`, a writer of events |
| 3595 | `host.stop()`, `host.started`, `ctx.abort()`, `deleteCookie`, a reader of the lists of RFC 9110 |
| 3596 | A shaper of problems, transformers of OpenAPI, groups passed to packages, doc comments in the description |
| 3597 | After the preview: a certificate of development, a cache of values, passkeys |
| 3598 | An endpoint named by its module and function |
| 3599 | A link made from the function |
| 3600 | A state for each group |
| 3601 | An endpoint tested without a server, through `TestContext` |
| 3602 | A page of the site on a program of many endpoints |
| 3603 | The versions of an API |
