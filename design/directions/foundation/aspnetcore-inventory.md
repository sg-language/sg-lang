# The surface of ASP.NET Core, item by item

*Written on 16 December 2026, as [choice 3585](../../decisions/2026-12-16.md#the-last-large-work-before-the-preview)
asks, before parts 6 to 8 are built. The measure is ASP.NET Core 10 (November 2025), its minimal APIs and what of
MVC is worth having, with the libraries Microsoft ships beside it. Each item says what SG does with it, and where:
the pages of [the framework](http-framework.md) (part 6), [routing](http-routing.md) (part 7), [the
middleware](http-middleware.md) (part 8) and [the server](http-server.md) (part 5). Where the pages have nothing yet,
or where the inventory finds a reason to change them, the item points to [a question](#the-questions); the
questions get the numbers of choices once they are answered, and the pages are written again from the answers.*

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
[What was decided on 8 December](#what-was-decided-on-8-december) · [The questions](#the-questions)

## How to read it

| Word | What SG does |
|---|---|
| **Takes** | What ASP.NET Core does, in SG's own words |
| **Otherwise** | The same need, met another way; the reason is given |
| **Leaves** | Not taken; the reason is given |
| **Later** | After the preview ([choice 3584](../../decisions/2026-12-16.md#the-last-large-work-before-the-preview) and [question 12](#the-questions)) |
| **Asks** | Not on the pages yet, or on them in a way the inventory would change: a question below |

## The host

| ASP.NET Core | SG | Where |
|---|---|---|
| `WebApplication.CreateBuilder`, `builder.Build()`, `app.Run()` | **Otherwise:** a function that builds the app, given to `HttpApp.runAsync`, because three callers run it (one process, each worker, a test) | Part 6, proposal 1 |
| `WebApplication.CreateSlimBuilder`, native AOT | **Otherwise:** a program is compiled; nothing is found at run time | - |
| The generic host without HTTP (`Host.CreateApplicationBuilder`) | **Takes:** `AppHost.runAsync`, settings, work in the background and the end, no server | Part 6, proposal 31 |
| `IHostedService`, `BackgroundService` | **Takes:** `IBackgroundService`; one that fails stops the program, as .NET 6 and later do | Part 6, proposal 30 |
| `IHostedLifecycleService` (`StartingAsync`, `StartedAsync`, `StoppingAsync` ...) | **Leaves:** the order of the start and the end is the host's, and `start` runs before anything listens | Part 6, proposals 29 and 31 |
| `IHostApplicationLifetime.ApplicationStarted` | **Asks:** a token a background work waits on until the server takes connections | [Question 10](#the-questions) |
| `IHostApplicationLifetime.ApplicationStopping` | **Takes:** `ctx.stopping`, and the token of each background work | Part 6, proposals 12 and 30 |
| `IHostApplicationLifetime.StopApplication()` | **Asks:** the program stops itself, gracefully, from an endpoint or a background work | [Question 10](#the-questions) |
| `HostOptions.ShutdownTimeout` (30 s) | **Takes:** the times to stop of the server, in its settings | Part 5, proposal 20 |
| Environments: `Development`, `Staging`, `Production` | **Otherwise:** `development`, `test` and `production`, the default; a staging is production with other settings | Part 6, proposal 27 |
| Content root and web root | **Otherwise:** the working folder; files are a route with a folder of their own | Part 6, proposal 23; part 8, proposal 7 |
| Hosting startup assemblies, `IStartupFilter` | **Otherwise:** a package gives a function the program calls in `start`; nothing is added that the program does not call | [Question 11](#the-questions) |
| Hot reload, browser refresh | **Leaves:** tools of an editor, not of a program | - |
| A certificate of development (`dotnet dev-certs https`) | **Later:** a tool of `sg` that makes a root for `localhost` and asks the system to trust it | [Question 12](#the-questions) |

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
| Binding to a class (`Bind`, `Get<T>`) | **Takes:** `host.settings<T>()`, through the code made from fields | Part 6, proposal 23 |
| `IOptions<T>`, named options | **Otherwise:** a struct, held in the state; a section is a field | Part 6, proposal 3 |
| `ValidateDataAnnotations`, `ValidateOnStart`, `IValidateOptions` | **Takes:** `IValidatable`, always at the start; a missing setting is an error, never a zero (choice 3155) | Part 6, proposals 21 and 25 |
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
| `TimeProvider` | **Asks:** a clock the host gives, which the links read and a test moves | [Question 8](#the-questions) |

## The pipeline

| ASP.NET Core | SG | Where |
|---|---|---|
| `app.Use`, a middleware class, `IMiddleware` | **Takes:** `IMiddleware` with `next`, a struct for each link, built at the start | Part 6, proposals 14 and 15 |
| A middleware written as a lambda | **Otherwise:** a lambda lives only for its call; a link is a struct | Part 6, "Where SG stands" |
| `app.Run` (a terminal link) | **Takes:** a link that answers and does not call `next` | Part 6, proposal 14 |
| `UseRouting`, `UseEndpoints` | **Otherwise:** the endpoint is found before the pipeline, always; `useBeforeRouting` for what changes the path | Part 6, proposals 15 and 16 |
| `Map`, `MapWhen`, `UseWhen` | **Otherwise:** groups of a prefix, of a host and of a listener; a condition of the program is an `if` inside its link | Part 7, proposal 12; [question 7](#the-questions) |
| `ShortCircuit()` on an endpoint | **Leaves:** a route that should pass the links is `anonymous`, and the links in front (the host, forwarded headers) must run for every route | - |
| `OnStarting`, `OnCompleted` | **Otherwise:** a filter of the answer lent for the time of `next`; what comes after is written after `next` | Part 6, proposal 18 |
| A body wrapped (compression of an answer) | **Takes,** through the same filter | Part 6, proposal 18 |
| The order of the middleware | **Takes, and checks it:** [below](#the-order-of-the-middleware) | Part 8, proposal 1 |

## The order of the middleware

ASP.NET Core writes the order of its middleware in its documentation, and a program that puts them otherwise
runs as written. SG writes the order here and on the page of the framework, and a link of `std` put out of its
place is an error at the start, which names the two links and writes the order (choice 3106). The order proposed,
with [question 1](#the-questions)'s changes and ASP.NET Core's place beside each:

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
([question 1](#the-questions)): they pass every link, as `MapStaticAssets` makes them since .NET 9, where
`UseStaticFiles` before authorization served them to anyone.

## The context of a request

| ASP.NET Core | SG | Where |
|---|---|---|
| `HttpContext` with `Request`, `Response`, `Connection`, `User`, `Items` | **Takes,** its parts lent apart | Part 6, proposal 5 |
| `Features` (by type) | **Otherwise:** what `std` adds has a part or a field; what a program adds is an item, by its type | Part 6, proposal 11 |
| `Items` (by any key) | **Otherwise:** one value for each type | Part 6, proposal 11 |
| `RequestAborted`, `TraceIdentifier` | **Takes:** `ctx.aborted`, `ctx.traceId` (W3C) | Part 6, proposals 12 and 13 |
| `HttpContext.Abort()` | **Asks:** a link or an endpoint that cuts the connection on purpose (a client that sends garbage on a stream) | [Question 10](#the-questions) |
| `IHttpContextAccessor` | **Leaves:** a function that uses the context says so in its signature | Part 6, "Not taken" |
| `Request.Path`, `PathBase`, `Query`, `Headers`, `Cookies`, `Scheme`, `Host`, `Protocol` | **Takes,** lent where they lie; the protocol is `majorVersion()` of [HTTP/2](http2.md) | Part 6, proposal 6 |
| Typed headers (`GetTypedHeaders`: `Accept` with its weights, `If-None-Match`, `Range`) | **Asks:** a reader of the lists of RFC 9110 and their weights, which the answers of errors, files and compression need already | [Question 10](#the-questions) |
| `Body`, `BodyReader`, `ReadFromJsonAsync`, `ReadFormAsync` | **Takes:** whole, as a stream, as JSON, in place, forms and parts | Part 6, proposals 7 and 8 |
| `EnableBuffering` (the body read twice) | **Leaves:** a link that needs the bytes and the JSON (the signature of a webhook) reads the body whole and reads JSON from those bytes | - |
| `Response.StatusCode`, `Headers`, `Cookies.Append`, `WriteAsync`, `SendFileAsync`, `HasStarted`, `Redirect` | **Takes,** cookies safe by default, a redirect to the site's own paths unless said | Part 6, proposal 9 |
| `Cookies.Delete` | **Asks:** a cookie taken away with the same path and domain it was set with | [Question 10](#the-questions) |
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
| `MapGroup`, `RequireHost` | **Takes:** groups of a prefix and of a host | Part 7, proposal 12 |
| `RequireHost("*:8081")`, an endpoint on one port only | **Asks:** a group of a listener, for routes of administration that only an inner port or a Unix socket reaches | [Question 7](#the-questions) |
| Metadata: `WithName`, `WithTags`, `RequireAuthorization`, `RequireCors`, `RequireRateLimiting`, `CacheOutput`, `WithRequestTimeout`, `DisableAntiforgery` | **Takes:** `Route { ... }`, one struct of options, a group's under a route's own | Part 7, proposal 13 |
| `LinkGenerator`, `CreatedAtRoute` | **Takes:** `ctx.links.path(name, values)` | Part 7, proposal 14 |
| Routes added while serving (`EndpointDataSource`) | **Leaves:** the tree is made once and read without a lock | Part 7, "Not taken" |
| Attribute routing (`[HttpGet("...")]`) | **Leaves:** routes are added in one place | Part 7, "Not taken" |
| API versioning (`Asp.Versioning`) | **Otherwise:** a group of a prefix (`/v2`) | Part 7, proposal 12 |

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
| Validation (.NET 10 `AddValidation`, data annotations, `IValidatableObject`) | **Takes:** `IValidatable`, called by the `decode` the compiler makes (choice 3092) | Part 6, proposal 21 |
| A 400 with `ValidationProblemDetails` | **Otherwise:** a problem of RFC 9457 with `errors` as its example writes them; a body that reads but fails is 422 (choice 3093) | Part 6, proposal 20 |
| JSON read with the case of names ignored (the defaults of the web) | **Otherwise:** names are read as written; `NameCase` names another case | [`json.md`](json.md) |

## Filters

| ASP.NET Core | SG | Where |
|---|---|---|
| Endpoint filters (`IEndpointFilter`, `AddEndpointFilter`) that see the arguments | **Asks:** a filter that runs after the arguments are read and checked, lent them by their type, and may answer in place of the endpoint | [Question 2](#the-questions) |
| MVC's filters of authorization, resources, actions, exceptions and results | **Otherwise:** authorization is a link; a filter of [question 2](#the-questions) does what an action filter does; an error is a value, so there is no filter of exceptions; the answer is a type that writes itself | - |
| A filter on a group | **Takes,** with the group's links | Part 7, proposal 12 |

## Results

| ASP.NET Core | SG | Where |
|---|---|---|
| `Ok`, `Json`, `Created`, `Accepted`, `NoContent`, `Text`, `Content`, `Bytes`, `File`, `PhysicalFile` | **Takes:** `Json<T>`, `Created<T>`, `Accepted<T>`, `NoContent`, `Text`, `Bytes`, `FileAnswer` | Part 7, proposal 11 |
| `Redirect`, `LocalRedirect`, `RedirectToRoute` | **Takes:** `Redirect` to a path of the site; `Redirect.away` for another site | Part 7, proposal 11 |
| `NotFound`, `BadRequest`, `Conflict`, `Problem`, `ValidationProblem`, `Unauthorized` | **Otherwise:** an error is an `HttpError`, answered as a problem | Part 6, proposal 19 |
| `StatusCode(n)`, `Empty` | **Asks:** a success of a status and no body | [Question 9](#the-questions) |
| `Stream` | **Asks:** an answer copied from a reader, with its type and length | [Question 9](#the-questions) |
| `ServerSentEvents` (.NET 10) | **Asks:** a writer of events over `text/event-stream` | [Question 9](#the-questions) |
| `IAsyncEnumerable<T>` written as a JSON array as it comes | **Later:** an [iterator function](../../decisions/2026-12-05.md#an-iterator-function) is not async; until one is, the endpoint writes through `ctx.response` | - |
| `Results<Ok<T>, NotFound>` | **Otherwise:** a union of the program that names `IAnswer` | Part 7, proposal 11 |
| `IResult` of the program | **Takes:** `IAnswer` | Part 7, proposal 11 |
| `Challenge`, `Forbid`, `SignIn`, `SignOut` | **Asks,** with the schemes of authentication | [Question 3](#the-questions) |
| Content negotiation, formatters of XML | **Leaves:** JSON, and a line of text for an error to a client that takes no JSON | Part 6, proposal 20 |

## Errors

| ASP.NET Core | SG | Where |
|---|---|---|
| `UseExceptionHandler`, `IExceptionHandler` | **Otherwise:** an error is a value of `HttpError`; the program turns its own errors into it | Part 6, proposal 19 |
| `AddProblemDetails`, `IProblemDetailsService` | **Takes:** every error answered as a problem of RFC 9457 (choice 3093) | Part 6, proposal 20 |
| `CustomizeProblemDetails` | **Asks:** a value the app is given that adds members to every problem, or turns an error of the program into one | [Question 11](#the-questions) |
| `UseDeveloperExceptionPage` | **Takes,** in `development` alone | Part 6, proposal 22 |
| `UseStatusCodePages` | **Leaves:** the answers of errors are the problems | Part 8, "Not taken" |
| An unhandled exception answered 500 | **Otherwise:** a panic ends the task of the connection (choices 2619 to 2634) | Part 6, proposal 19 |

## Authentication

| ASP.NET Core | SG | Where |
|---|---|---|
| `AuthenticationHandler<T>`, schemes | **Takes:** `IAuthenticationScheme` | Part 8, proposal 11 |
| A default scheme, several schemes, a scheme chosen by the request (`ForwardDefaultSelector`) | **Asks:** cookies for the pages and a bearer for `/api` in one program | [Question 3](#the-questions) |
| `SignInAsync`, `SignOutAsync`, `ChallengeAsync`, `ForbidAsync` | **Asks** | [Question 3](#the-questions) |
| Cookies | **Takes,** sealed by a ring of keys, an absolute life beside the sliding one, a stamp checked every 5 minutes | Part 8, proposal 11 |
| JWT bearer | **Takes,** the algorithm fixed by the key | Part 8, proposal 11 |
| A key of an API | **Takes** (ASP.NET Core has none of its own) | Part 8, proposal 11 |
| OpenID Connect | **Takes,** with PKCE, and `email_verified` | Part 8, proposal 11 |
| OAuth 2.0 of a provider that is not OpenID Connect (GitHub, and the `AspNet.Security.OAuth.Providers` beside it) | **Asks:** a login through such a site, its user read from its own address | [Question 3](#the-questions) |
| A certificate of a client (`Certificate`) | **Asks:** the scheme that takes the certificate TLS checked ([part 12, proposal 11](tls.md)) | [Question 3](#the-questions) |
| `Negotiate` (Kerberos, NTLM), WS-Federation | **Leaves:** a domain of Windows and a protocol of the past | - |
| `BearerToken` of .NET 8 (opaque tokens of Identity) | **Leaves:** a cookie for a browser, JWT or a key of an API for a program | - |
| Passkeys (WebAuthn, Identity of .NET 10) | **Later** | [Question 12](#the-questions) |

## Authorization

| ASP.NET Core | SG | Where |
|---|---|---|
| Policies, requirements, roles, claims | **Takes** | Part 8, proposal 12 |
| `FallbackPolicy`, `[AllowAnonymous]` | **Takes** (choice 3104) | Part 8, proposal 12 |
| `IAuthorizationHandler` of the program | **Takes:** a requirement of the program's own, an async check | Part 8, proposal 12 |
| Authorization of a resource (`IAuthorizationService.AuthorizeAsync(user, order, "owner")`) | **Asks:** the same policies, called by an endpoint with the value it read | [Question 4](#the-questions) |
| `IAuthorizationMiddlewareResultHandler` | **Otherwise:** a scheme says how it asks for credentials and how it refuses | Part 8, proposal 11 |

## Accounts, data protection and secrets

| ASP.NET Core | SG | Where |
|---|---|---|
| ASP.NET Core Identity: a store of users, its tables, its pages, `MapIdentityApi` | **Asks:** the parts an account is made of, without the store, the tables or the pages | [Question 5](#the-questions) |
| The hash of a password (PBKDF2 in Identity) | **Takes:** [part 11](crypto.md#passwords) (choice 3116) | Part 11 |
| Lockout after failures | **Asks:** counted for the account, as limits on rate partition by it | [Question 5](#the-questions) |
| Tokens of a purpose that run out (a reset of a password, a confirmed email) | **Asks** | [Question 5](#the-questions) |
| Two factors by TOTP | **Asks** | [Question 5](#the-questions) |
| The security stamp | **Takes,** in the scheme of cookies | Part 8, proposal 11 |
| Data Protection: purposes, a ring of keys, keys that run out, keys kept in a folder or a store, keys encrypted at rest | **Asks:** as an API of its own, not only inside the scheme of cookies, with keys shared by several servers | [Question 6](#the-questions) |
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
| `IHttpMaxRequestBodySizeFeature`, `[RequestSizeLimit]` | **Takes:** the route's `maxBodyBytes` | Part 7, proposal 13 |
| `FormOptions` | **Takes** (built, choices 3438 to 3443) | Part 6, proposal 8 |
| Rate limiting: fixed and sliding windows, tokens, concurrency, partitions | **Takes;** an address of IPv6 by its `/64`; no queue | Part 8, proposal 13 |
| `UseRequestTimeouts` | **Takes** | Part 8, proposal 14 |
| `UseRequestDecompression` | **Takes,** bounded by what comes out; off unless a route takes it | Part 8, proposal 15 |

## Caching and compression

| ASP.NET Core | SG | Where |
|---|---|---|
| Output caching: policies, tags, eviction, one request fills a key, a store of the program's | **Takes** | Part 8, proposal 16 |
| Response caching (the cache of HTTP, by `cache-control`) | **Leaves:** a cache that follows the client's headers belongs in a proxy | Part 8, "Not taken" |
| `IMemoryCache`, `IDistributedCache`, `HybridCache` | **Later:** a cache of the program's own values, with one fill for each key | [Question 12](#the-questions) |
| Conditional requests (`ETag`, 304, 412) | **Takes,** for any endpoint | Part 8, proposal 17 |
| Response compression: gzip, brotli, off over HTTPS | **Takes;** zstd too, with [part 16](compression.md) (choice 3105) | Part 8, proposal 18 |

## Files

| ASP.NET Core | SG | Where |
|---|---|---|
| `UseStaticFiles`, `UseDefaultFiles` | **Otherwise:** a route of files, under every link ([question 1](#the-questions)) | Part 8, proposal 7 |
| `MapStaticAssets` (.NET 9): compressed beforehand, `ETag`, `immutable` | **Takes,** without the build step: files compressed beside it, `immutable` for names with a hash | Part 8, proposal 8 |
| `UseDirectoryBrowser` | **Leaves** | Part 8, "Not taken" |
| `FileExtensionContentTypeProvider`, `ServeUnknownFileTypes` | **Takes:** a table of types; an unknown one is `application/octet-stream`, never guessed | Part 8, proposal 8 |
| `PhysicalFileProvider` | **Takes:** `Directory.openRoot`, which no path leads out of | Part 8, proposal 7 |

## Health

| ASP.NET Core | SG | Where |
|---|---|---|
| `AddHealthChecks`, `MapHealthChecks`, tags for live and ready | **Takes:** `/health/live` and `/health/ready`, checks run together within 5 s, the result kept a second | Part 8, proposal 19 |
| `IHealthCheckPublisher` | **Leaves:** the platform asks | - |
| A probe only on an inner port | **Asks,** with groups of a listener | [Question 7](#the-questions) |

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
| `AddOpenApi`, `MapOpenApi` (.NET 9), OpenAPI 3.1 (.NET 10) | **Takes,** from the routes and a description of each type (choices 3102 and 3103) | Part 7, proposal 15 |
| Transformers of the document, of an operation, of a schema | **Asks,** as interfaces for a library | [Question 11](#the-questions) |
| Descriptions from the comments of the code (.NET 10) | **Asks:** the doc comment of a type, a field and an endpoint goes into the description | [Question 11](#the-questions) |
| Swagger UI | **Leaves:** a page served by a package | - |
| The document written when the program is built | **Takes** | Part 7, proposal 15 |

## Tests

| ASP.NET Core | SG | Where |
|---|---|---|
| `WebApplicationFactory`, `TestServer` | **Otherwise:** the program's own start against the real server, over a stream in memory | Part 6, proposal 32 |
| A client that keeps cookies | **Takes** | Part 6, proposal 32 |
| A scheme of authentication only for tests | **Leaves:** a scheme turned on by the environment would let any user in if production were started as `test`; a test signs in as a client does, or makes a token with a key of its settings | - |
| `FakeTimeProvider` | **Asks,** with the clock | [Question 8](#the-questions) |

## MVC, pages and the rest

| ASP.NET Core | SG | Where |
|---|---|---|
| Controllers | **Leaves:** functions and routes in one place | Part 7, "Not taken" |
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
| An endpoint | `IEndpointFilter` ([question 2](#the-questions)) | A check around endpoints |
| Errors | The shaper of problems ([question 11](#the-questions)) | Members of every problem |
| Who asks | `IAuthenticationScheme`, a requirement of a policy | A login through another site |
| Accounts | The store of keys ([question 6](#the-questions)) | Keys in a database or a vault |
| Limits | A partition of the program's | A limit by tenant |
| Caching | The store of answers | A cache shared by several servers |
| Sessions | `ISessionStore` | Sessions in a database |
| Health | `IHealthCheck` | A check of a queue |
| Work in the background | `IBackgroundService` | A reader of a queue |
| OpenAPI | Transformers ([question 11](#the-questions)) | Examples, security schemes |
| Routes | A group, passed to a function of the package ([question 11](#the-questions)) | The routes of a feature |

## What was decided on 8 December

The inventory finds no reason against what was decided before the parts started, so each stands: the checks of
what was read (3092), the answers as problems (3093), the state and items (3094), the shapes of an endpoint
(3096), a `test` that awaits (3097), templates, the case of a path and the slash (3098 to 3100), the names in the
environment (3101), the description of a type (3102, 3103), authorization's fallback, compression over HTTPS and
the order checked (3104 to 3106), the log's path (3145), `HttpError` open (3148) and a setting left unset (3155).
[Question 1](#the-questions) changes the list of places that the page of middleware proposes, not choice 3106,
which checks whatever list is decided.

## The questions

1. **The order of the links.** Files are a route, under every link, and have no place of their own; sessions get
   their place after authorization; the order is written on the page of the framework as [above](#the-order-of-the-middleware).
2. **Filters of an endpoint.** An `IEndpointFilter` runs after the arguments are read and checked, around the
   call; it is lent the arguments by their type, `call.args<OrderKey>()` a `read OrderKey?`, through the record of
   a type that items use, and may answer in place of the endpoint. Or: no filters, the links of a group alone.
3. **Several schemes, and signing in.** A default scheme and one chosen by the request; `ctx.signInAsync(user)`,
   `signOutAsync()`; a challenge and a refusal as errors; the schemes of `std` gain OAuth 2.0 of a provider that is
   not OpenID Connect, and the certificate of a client.
4. **Authorization of a resource.** An endpoint asks a policy about the value it read:
   `try await ctx.authorizeAsync("owner", order)`, 403 when refused.
5. **The parts of an account.** Tokens of a purpose that run out, TOTP, failures counted for the account and a
   lock after them, the stamp; no store of users, no tables, no pages.
6. **Data protection, an API of its own.** A protector of a purpose that seals and opens, with a time; the ring
   of keys in a folder or a store of the program's, shared by several servers; the scheme of cookies, sessions and
   the tokens of question 5 use it.
7. **Groups of a listener.** `app.routes.listener("admin")`: routes reached only through a named listener, a port
   of the inner network or a Unix socket, for health and administration.
8. **A clock.** `AppHost` gives a clock that the links of time read (limits, sessions, cookies, the cache, tokens)
   and a test moves.
9. **Answers.** `Status(202)`, a success with no body; `StreamAnswer`, copied from a reader; a writer of
   events over `text/event-stream`, which ends when the client goes or the server stops.
10. **Small parts of the host and the context.** `host.stop()` from inside; `host.started`, a token a background
    work waits on; `ctx.abort()`; `ctx.response.deleteCookie(name)`; a reader of the lists of RFC 9110 and their
    weights (`Accept`, `Accept-Encoding`, `If-None-Match`).
11. **Interfaces for a library, and OpenAPI's words.** A shaper of problems given to the app; transformers of
    OpenAPI; a group of routes passed to a function of a package; the doc comments of types, fields and endpoints
    in the description.
12. **What comes after the preview.** A certificate of development, a cache of the program's values, passkeys,
    besides what choice 3584 put there.
