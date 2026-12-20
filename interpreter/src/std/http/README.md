# http

The module `std.http`, inside the language's own module (see [`std`](../README.md)). The server (choices 3423 to 3429): `HttpServer` serves an `IHttpApplication` of the program, takes the connections of its listeners, each handed to a thread with nothing to do while the listener takes the next (choice 3465), gives each request with its answer in an `HttpContext`, and stops in order; it keeps as many connections as the process may open files, less 64, and holds each to the limits and rates of `HttpOptions` (choices 3430 to 3432); a request's `ctx.aborted` is cancelled when its client goes, which the loop of the network tells for a listener's connection, and the request is then not answered (choices 3433 to 3437); a request's body is read as a stream alone, as Kestrel reads it, 30,000,000 bytes at most unless the request sets its own limit (choices 3434, 3435, 3460 and 3461), JSON through it by `readJsonAsync<T>()`, or as a form of `application/x-www-form-urlencoded` read into a block of its own and decoded there, or as `multipart/form-data`, a stream of parts whose files pass through and whose names are made safe to join to a folder (choices 3438 to 3443). Beneath it, the server's side of HTTP/1.1 (RFC 9112) on any `IStream` (a `TcpStream`, a `UnixStream`, a stream of a program's own, choice 2997), generic in its type (choice 3006), which the connection owns and closes with `closeAsync`: the program pulls a request, looks at it, reads its body as a stream (`bodyReader()`) and answers it, in an ordinary task; what is malformed or too large is refused by the module. Its twin on the client's side (choices 3410 to 3413): one connection over an `IStream`, with no pool, that sends a request and reads its answer strictly. The client over a pool of connections (choices 3414 to 3418): `HttpClient`, made once and shared, which keeps the connections of each origin, connects by Happy Eyeballs to the addresses its policy lets it reach, and sends through the handlers a program gives it, a body held whole or read from a stream as it is sent (choices 3451 and 3452), and lets go of a connection its server closed while it was idle (choice 3453); an address of `https` is reached over the TLS of `std` (choices 3419 to 3422), opened over the stream connected and checking the server on every path; redirects are followed at the end of the chain, each address checked, the headers of who the caller is dropped when the origin changes (choices 3477 to 3482). It asks for a body in gzip or deflate and opens it, within its limit (choices 3489 and 3490). The server speaks HTTP/2 too (choices 3509 to 3518): over HTTPS by ALPN, and without TLS by prior knowledge when a listener says so, each stream a request with the same context, within windows that follow the reading and the bounds against the attacks of 2023 and 2024. So does the client (choice 3517): over HTTPS by ALPN, and over HTTP by prior knowledge when its options say so, an origin's requests sent on one connection at once.

Types: `HttpApp`, `IEndpoint`, `HttpError`, `Problem`, `IAnswer` and the answers of `std`, `FileAnswer` and `StreamAnswer` among them, `HttpEvents`; `HttpServer`, `HttpServerOptions`, `ListenOptions`, `HttpProtocols`, `Http2Options`, `IHttpApplication`, `HttpContext`, `HttpServerRequest`, `HttpBodyReader`, `HttpForm`, `HttpFormOptions`, `HttpMultipartReader`, `HttpServerResponse`, `CookieOptions`, `SameSite`, `HttpConnectionInfo`, `HttpServerCounters`; `HttpConnection`, `HttpRequest`, `HttpConnectionBodyReader`, `HttpOptions`; `HttpClient`, `HttpClientOptions`, `AddressPolicy`, `HttpRequestMessage`, `HttpBody`, `HttpAnswer`, `IHttpClientHandler`, `NextHandler`, `IConnector`, `IHttpBodyStream`, `HttpFormContent`, `HttpMultipartContent`; `HttpClientConnection`, `HttpAnswerHead`, `HttpClientConnectionOptions`, `HttpClientError`; and the types both sides of HTTP share (choices 3405 to 3409): `Url` and `UrlError`, an address read strictly or made from a template with each value encoded for its place; `HttpHeaders` and `HttpHeaderError`; `HttpMethod`. Every method, with programs that run: [HTTP](https://sg-lang.org/library/http) on the site.

## Naming its types

The types are seen from every file of a program, with no `require` line and no `use` line
(see [`std`](../README.md#naming-a-type)).

## What is here

- `http.sg`: the server's side of a connection, `HttpConnection`, in two halves, what is read of a request and what
  goes to the client, its limits and rates, and the readers of lines, tokens and lengths the client reads with too.
- `server.sg`: `HttpServer`, its listeners and their limit of connections from the open files, HTTPS over the server
  of `std.tls` (choices 3501 and 3502), the context of a request, the errors and panics of an application, the
  compression of an answer, the writer of a stream of events, and the stop.
- `form.sg`: the forms and the parts of a request, their limits, and the name of a file made safe.
- `context.sg`: what the framework adds to the context of a request (choices 3648 to 3652): `TraceId` and the
  reading of `traceparent`, and the reader of the lists of RFC 9110 and their weights behind `accepts` and
  `weighed`.
- `app.sg`: the application of the framework (choices 3639 to 3645, 3654 to 3659): `HttpApp`, which a program's
  `start` builds from the host of [`std.app`](../app/README.md) and `HttpApp.runAsync` runs, `IEndpoint`, and
  `HttpError`, `Problem` and `IProblemShaper`, answered as problems of RFC 9457 (choices 3670 to 3675), or a line of
  text to a client whose `Accept` takes no JSON. `ServerSettings`, the section `server` of a program's settings
  (choices 3690 and 3698 to 3702), is here too: `runAsync` reads it before `start`, and `HttpApp(host, state)`
  begins `app.server` from it. `runAsync` runs the work in the background `start` added to the host beside the
  server (choices 3705 to 3710): started once the listeners are bound, told to end after the server has
  stopped, in what the server left of `drainDelay` and `shutdownTimeout`; the host listens for the signals, and
  the server stops by the host's token.
- `front.sg`: the links of `std` in front (part 8, choices 3807 to 3810), which `app.useForwardedHeaders()`,
  `app.useHostFiltering()` and `app.usePathBase(base)` of `app.sg` add before routing, each in its place: the
  client, scheme, host and prefix a proxy named, set in the request, the reading and the connection of
  `server.sg`; the hosts a request may be for; the base taken off the front of the path by `takeBase` of
  `server.sg`. Then the links once the endpoint is found (choice 3811), which `app.useHsts()`,
  `app.useHttpsRedirection()`, `app.useSecurityHeaders()` and `app.useNetworkFiltering()` add after the links of
  `use` before them: HSTS over HTTPS, the redirect of HTTP to the port `HttpsPortCell` holds (set by `runAsync`
  once the listeners are bound), the headers of security, and the networks of the route's `Endpoint` (read by
  `routing.sg` as the route is added) over the server's. `ForwardedHeaders`, `HostFiltering`, `Hsts`,
  `HttpsRedirection`, `SecurityHeaders` and `NetworkFiltering` are their options, and `HttpStdOrder` the order a
  link out of its place is told. Around them all the log of requests (choices 3812 and 3813), `HttpLogLink`,
  which `app.useHttpLogging()` keeps in the application and `handleAsync` runs once the request is answered, its
  options `HttpLogging`: the bytes of the body written are counted by `HttpWriting.bodyBytes` of `http.sg`, those
  read are the reading's `given`. `useDefaults()` (choices 3815 and 3816) adds its links when the run starts,
  each after the link of `std` before it in the order, by the places `app.sg` keeps beside the links.
- `health.sg`: the probes of health (part 8, choice 3814) that `routes.health(prefix, health)` of `routing.sg`
  adds: `IHealthCheck`, `Health`, and the result of the checks kept a second under a lock, a probe that comes
  while they run waiting for it with `await lock ... when`, the checks run together in a `TaskGroup`.
- `statics.sg`: the files (part 8, choices 3818 to 3820) that `routes.files(prefix, folder)` of `routing.sg` adds:
  `StaticFiles`, what a path of a folder is (`httpFilePick`: a file, a folder of an `index.html`, the fallback or
  nothing), the endpoint `HttpFilesRouted`, which sends through `httpSendFileAsync` of `answers.sg` the file or one
  compressed beforehand beside it, and the table of types. The folders are opened as the run starts
  (`openFoldersAsync`), and once a route of files is found, `settleAsync` of `routing.sg` looks at the folder and
  finds the request again without the route when the file is not there.
- `origins.sg`: the links of requests from other origins (part 8, choices 3823 to 3826), which `app.useCors(...)`
  and `app.useCrossOriginProtection()` of `app.sg` add after the networks: CORS by the policy of the route's
  `Endpoint`, else the default one, a preflight answered by the policy of the route that `preflighted` of
  `routing.sg` finds for the method it asks for, without the request's own finding changed; and the protection
  against requests from other sites, which takes the origins the policy of CORS took (`corsTaken` of the request
  in `server.sg`). `Cors`, `CorsPolicy` and `CrossOriginProtection` are their options; `HttpOrigins` reads and
  compares the origins of both.
- `authentication.sg`: the link of authentication (part 8, proposals 11 and 22, choice 3834), which
  `app.useAuthentication(...)` of `app.sg` adds after CORS, before the protection: `Authentication`, the schemes
  (`IAuthenticationScheme`, which gives an `AuthenticateResult`), `User` and `Claim`; `HttpAuthLink` gives each
  request to the scheme `HttpAuthTable.chosen` names, by the program's `choose` or the default, sets `ctx.user` on a
  success, and has the scheme answer the `HttpError.Challenge` and `Forbid` that come back through it. It leaves the
  table and the place of the scheme in the context (`authTable`, `authScheme` of `server.sg`), where
  `ctx.signInAsync` and `signOutAsync` find the scheme. The key of an API: `ApiKeyScheme`, which hashes the header
  of the key (`httpApiKeySent`) and compares the hash its store gives in constant time, `IApiKeyStore`, `ApiKey`,
  and the store of memory, `ApiKeys`, a `shared HttpApiKeyTable` of users by hash. The cache of answers of
  `caching.sg` passes over a request of a user, and `limits.sg` counts `RatePartition.User` by it.
- `limits.sg`: the link of limits on rate (part 8, choices 3827 and 3828), which `app.useRateLimiter(...)` of
  `app.sg` adds after the protection: `RateLimiter`, `RateLimitPolicy`, `RateLimitKind`, `RatePartition` and
  `IRateKey`; `HttpRateLink` counts a request by the global policy, then by its route's (`Route.rateLimit`, out of
  them with `rateLimiting = false`); each policy, `HttpRateRule`, keeps its partitions in 64 parts of a table,
  `HttpRateTable`, each `shared locked`, its slots in the order of their use so that a full part lets go of the
  one used least lately; a request of a concurrency holds an `HttpRateLease`, which lets its permit go as it is
  disposed, also when a panic unwinds it. And the link of timeouts (part 8, proposal 14), which
  `app.useRequestTimeouts(...)` adds after it: `RequestTimeouts`; `HttpTimeoutLink` gives what runs after it the
  token of a source linked to `ctx.aborted` that cancels itself at the route's time (`Route.timeout`) or the
  default, keeps the source in the answer's `timer` for an answer of events to let go of, gives the request its
  own token back, and answers 504 an error of a cancel (`HttpError.Cancelled`) before the answer has begun. The
  bodies sent compressed (proposal 15, choice 3829) are read in `server.sg`: `takeCompressed` marks the request
  when its route says `compressedBodies`, and `HttpOpening` opens what `readPartAsync` reads.
- `caching.sg`: the link of compression (part 8, proposal 18, choice 3832), which `app.useResponseCompression()` of
  `app.sg` adds after the timeouts, before the cache of answers (choice 3833): `ResponseCompression`; `HttpCompressionLink` turns on the compression of the
  server for each request (`offerCompression` of the answer), held back over HTTPS unless the route says
  `Route.compress`, with the types it names in an `HttpPackTypes` the requests share. The conditions of a request
  (proposal 17, choice 3831) need no link: the parser of `http.sg` marks a request with a header of `if-`, the
  serving loop of `server.sg` keeps an `HttpConditions` for a `GET` or a `HEAD` so marked, and the answer, as it
  begins, is turned to 304 or 412 (`conditionOf`, `answerBareAsync`) when it has a tag or a date they hold it to;
  `preconditionFails` of the request reads the same for an endpoint, and the files of `answers.sg` too. The cache
  of answers (proposal 16, choice 3833), which `app.useOutputCache(...)` adds after compression: `OutputCache`,
  `CachePolicy` (read into an `HttpCacheRule`), `IOutputCacheStore` and its store of memory, `MemoryOutputCache`, a
  `shared locked HttpCacheTable` of slots in the order of use with the keys of each tag; `HttpCacheLink` makes the
  key of a request of a route that names a policy (`httpCacheKey`), asks the store, and on a miss either fills the
  key or waits for the request that does (`HttpCacheFills`, a `shared locked HttpCacheFill` for each key filled,
  `await lock ... when over`). The request that fills it runs the rest with an `HttpCacheFilter`, which writes the
  answer as it goes into the bytes the store keeps (`HttpCacheMark`, the headers the links before the cache did not
  set, the body, a weak tag of its SHA-256), and an `HttpCacheClaim` lets those that wait go as it ends, also as a
  panic unwinds it; an answer given is read back by `httpCacheEntryOf` and written with `respondAsync`.
- `routing.sg`: the routes of `HttpApp` (choices 3726 to 3729): `Routes<S>`, `app.routes`, each a method, a template
  and what answers it, an `IHttpRouted` of `endpoints.sg`, made into a tree of segments as `add` adds them, with the ties and the templates that do not
  read kept for `runAsync` to name; a request's route found once, where the links of `useBeforeRouting` end, and
  answered after those of `use`, or 405, 204, 308 or 400 as the request asks; `RouterOptions`. The values of a
  route are kept in the request, which `routeValue` of `server.sg` reads. The filters `filter` gives (choices 3750
  and 3751) are kept with the routes and handed to the endpoint of each. The groups (choices 3764 to 3767):
  `RouteGroup<S>`, lent from the routes by `group`, `host` and `listener`, adds routes whose templates start with
  its prefix and whose endpoints are given its state; each route keeps its group, each group the chain of the groups
  it is in, and their links run through `Next` of `app.sg` and their filters through `EndpointCall`, walking the
  chain. A route of a host or a listener is looked at only by a request that sees it, once one has been added.
  What a route says of itself (choices 3768 to 3772): each route keeps a `shared Endpoint`, made at the start with
  the `Route` it was given over its group's, which `route` puts in `ctx.endpoint` once it finds it, and then sets
  its limit of a body; `Route` and `Endpoint` are in `server.sg`, beside `HttpContext`, which a program of
  `HttpServer` alone reads too. A name given to two calls is an error of the start, the calls counted in the table.
- `endpoints.sg`: the endpoints of functions (choices 3732 to 3735 and 3737 to 3739), which `get`, `delete`, `map`,
  `post`, `put` and `patch` of `Routes<S>` add: `HttpShaped` reads the struct a function asks for from the route and
  the query with `HttpArgsDecoder`, awaits the function with the state and the context, and writes the `IAnswer` it
  gives; `HttpBodied` reads the body after it, JSON with `readJsonAsync` or a form with the same decoder, by
  `httpBodyType`; `HttpArgsProbe` reads a struct once at the start to learn its fields. `NoArgs` and
  `HttpValueError`, which `HttpError.Values` and `HttpError.Form` hold. The filters of the endpoints (choices 3750
  to 3754): `IEndpointFilter`, and `EndpointCall`, which keeps what was read in an `Items` for the time of the
  call and runs the filters, then the endpoint through `IHttpRouted.callAsync`; an endpoint `add` was given is
  an `HttpPlainRouted`, so that its route runs the filters too. The status the answer began with is kept by
  `HttpWriting` of `http.sg` as its head is written.
- `answers.sg`: the answers of `std` an endpoint gives (choices 3734 and 3744 to 3746): `IAnswer`, `JsonAnswer`,
  `Created`, `Accepted`, `NoContent`, `TextAnswer`, `BytesAnswer`, `Redirect`, `Written` and `Status`;
  `FileAnswer`, a file sent with its tag and its time, the conditions of a request in the order of RFC 9110 and
  one range; `StreamAnswer<R>`, a reader copied out as it is read. The writer of a stream of events (choices 3747
  to 3749), `HttpEvents`, which `ctx.response.events()` lends, is in `server.sg` with the answer.
- `client.sg`: the client's side of a connection.
- `pool.sg`: `HttpClient`, its pool, Happy Eyeballs, the policy of addresses, the handlers, HTTPS, redirects and the opening of a compressed body.
- `url.sg`: `Url`.
- `headers.sg`: `HttpHeaders` and `HttpMethod`.
- `http2.sg`: the server of HTTP/2 (choices 3509 to 3518): a connection's task reads and writes its frames, and each
  stream is served by the server of HTTP/1.1 over a pipe of its own, whose request the connection writes from the
  headers HPACK decoded and whose answer it turns into frames; the bounds against attacks and the stop.
- `http2client.sg`: the client of HTTP/2 (choice 3517): a connection the pool holds, read and written in turn by the
  tasks that wait on it, and the pipe each request goes over through the client of HTTP/1.1, its head turned into
  `HEADERS` and its answer's frames back into HTTP/1.1.
- `http2stream.sg`: what both sides keep of a stream, its windows, and the queue of its frames.
- `frames.sg` and `hpack.sg`: the frames of HTTP/2 and HPACK (choices 3509 and 3514), which the server and the client
  speak; nothing public. `interpreter/tests/probes/http2.sg` tests them from inside the module, run by
  `cargo test --release --lib the_frames_of_http2`.
- `interpreter/tests/std/http/`: programs of one file, each with the `.out` file of what it prints. `cargo test`
  in `interpreter/` runs each interpreted and compiled, under the
  sanitizers; `sg <name>.sg` there runs one, and `UPDATE_GOLDEN=1 cargo test --release --test golden` writes the
  `.out` files again.
- `fuzz/compiled/http`, `fuzz/compiled/http2`, `fuzz/compiled/form`, `fuzz/compiled/routing`,
  `fuzz/compiled/endpoints`, `fuzz/compiled/httpclient` and `fuzz/compiled/http2client`: the server, its HTTP/2, its
  forms and parts, the routes of `HttpApp`, the struct of an endpoint read from the route, the query and a form, the
  client and its HTTP/2 fuzzed compiled.
- `interpreter/tools/https_live/run.sh`: `HttpClient` over HTTPS against Go's net/http on the machine, run each week by
  the workflow `tls`.
- `interpreter/tools/tls_server_live/run.sh`: `HttpServer` over HTTPS, interpreted and built, against Go's
  `crypto/tls` and net/http, `openssl s_client` and curl on the machine, run each week by the workflow `tls`.
- `interpreter/tools/h2_live/run.sh`: `HttpServer` over HTTP/2, interpreted and built, against Go's net/http, curl,
  nghttp, h2load and h2spec on the machine, and `HttpClient` over HTTP/2 against Go's net/http and nghttpd, run each
  week by the workflow `tls`.
- `interpreter/tools/forms_live/run.sh`: the forms and the parts of `HttpServer` against what Go's `url.Values` and
  `mime/multipart` write, interpreted and built, on the machine.
- `interpreter/tools/compression_live/run.sh`: `HttpClient`, interpreted and built, opening what Go's
  `compress/gzip`, `compress/zlib` and `compress/flate` write, and Go's client opening what `HttpServer`
  compresses, on the machine.
- The conformance test of `trials/server/http/conformance` and the stand of `trials/server` (`the_servers_stand` in `interpreter/tests/cli.rs`).

The `Date` of an answer is written from `DateTime.now()` and the wait of a lingering close counted by an `Instant`, the public clocks of `std` (choice 2281).

## Licence

MIT or Apache 2.0, as the repository.
