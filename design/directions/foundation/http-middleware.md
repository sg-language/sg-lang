# Middleware ready to use

*Part 8 of [the foundation](README.md). Written on 8 December 2026, before any of it is built, and gone over
with the user on 19 December 2026 (choice [3069](../../decisions/2026-12-07.md#the-tagline-and-the-foundation);
[choices 3799 to 3806](../../decisions/2026-12-19.md#the-middleware-gone-over)): the order of the links as the
inventory writes it (3799), HTTPS and HSTS in the first slice (3800), the networks of a route read once the
endpoint is found (3801), the scheme of a client's certificate after the preview (3802), the passwords after it
as before (3803), SHA-1 and JWK with the eighth slice (3804), nothing measured while it is built (3805), and the
rest as written (3806). Some were decided before, on 8 December 2026, each marked where it stands:
the order checked at the start (proposal 1, choice 3106), authorization open until a fallback closes it (proposal
12, choice 3104), compression over HTTPS asked for by a route (proposal 18, choice 3105), and the template of a
route in the log of requests, not its path (proposal 20, choice 3145). It sets out the links of the pipeline that
`std` gives, written on the contracts of [the framework](http-framework.md) (part 6) and of
[routing](http-routing.md) (part 7). The answers of errors are part 6's own; TLS is part 12, compression beyond gzip
and deflate part 16, the log's format part 17. [The inventory of ASP.NET Core](aspnetcore-inventory.md) added proposals 22 to 25 on 16 December 2026 and changed the places of proposal 1 (choices 3586 and 3588 to 3592, [the record](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core)). The links in front were built on 19 December 2026 ([choices 3807 to 3810](../../decisions/2026-12-19.md#the-links-in-front)): each link of `std` added by a method of its own (3807), the path base in the first slice (3808), no port for HTTPS an error at the start (3809), and the forwarded headers a proxy writes taken alone (3810). HTTPS and the networks were built the same day ([choice 3811](../../decisions/2026-12-19.md#https-and-the-networks)): HSTS, the redirect to HTTPS, the headers of security and the networks taken, and the peer of a unix socket a proxy without a name (3811). The files were built on 20 December 2026 ([choices 3818 to 3820](../../decisions/2026-12-20.md#the-files)): the system's sending of a file with the measurements (3818), how long a client keeps them said by the program (3819), and the page of an application of one page sent for the paths it reads itself (3820). The requests from other origins were built the same day ([choices 3823 to 3826](../../decisions/2026-12-20.md#requests-from-other-origins)): a policy of CORS takes `null` when it names it (3823), the protection takes the origins the policy of a route takes (3824), `useDefaults` adds the protection (3825), and a route gets out of it with `Route { crossOriginProtection = false }` (3826). The limits on rate were built the same day ([choices 3827 to 3829](../../decisions/2026-12-20.md#limits-on-rate)): a policy one struct of its kind (3827), a route out of every policy with `Route { rateLimiting = false }` (3828), and bodies sent compressed taken by a route with no link of their own (3829). The timeouts and the bodies sent compressed were built the same day, as ASP.NET Core's ([choice 3830](../../decisions/2026-12-20.md#timeouts-and-bodies-sent-compressed)): what comes of a body sent compressed is held to the limit of the body, as what it opens to is. That ends the fourth slice. The conditions of a request and the compression of answers were built the same day ([choices 3831 and 3832](../../decisions/2026-12-20.md#conditional-requests-and-compression-of-answers)): the server holds every answer that has a tag or a date to the conditions of its request, with no link, and an endpoint holds a change to them (3831); the answers of an application are compressed by its link alone (3832). The cache of answers was built the same day ([choice 3833](../../decisions/2026-12-20.md#the-cache-of-answers)), as ASP.NET Core's output caching, the link of compression before it, as ASP.NET Core's documentation orders them, so that an answer the cache gives is compressed too (3833). That ends the fifth slice. Authentication was built the same day, as ASP.NET Core's, with the scheme of a key of an API ([choices 3834 to 3836](../../decisions/2026-12-20.md#who-sends-a-request)): the user of a request is of one identity (3834), an endpoint asks a policy about a resource by giving it the value and taking it back (3835), and the fallback of authorization names a policy (3836).*

**On this page:** [What it is for](#what-it-is-for) · [Where SG stands](#where-sg-stands) ·
[How others do it](#how-others-do-it) · [The order](#the-order) · [In front](#in-front) · [Files](#files) ·
[Cross-origin requests](#cross-origin-requests) · [Who asks, and may they](#who-asks-and-may-they) ·
[Limits](#limits) · [Caching and compression](#caching-and-compression) · [Health](#health) ·
[The log of requests](#the-log-of-requests) · [Sessions](#sessions) · [Not taken](#not-taken) ·
[What the language gains](#what-the-language-gains) · [What it costs](#what-it-costs-and-how-it-is-measured) ·
[The slices](#the-slices)

## What it is for

Every server on the internet needs the same links around its endpoints: what a proxy in front says of the client,
the files of the site, the rules of the browser for requests from other sites, who the user is and what they may
do, a limit on how often, answers kept for the next client, compression, a probe for the platform that runs it, a
line in the log. Each is easy to write and easy to write wrong, and the wrong ones are the flaws of web
applications: a client that says it is a proxy, a path that leads out of the folder of files, a CORS that lets any
site read with the user's cookies, a token that is never checked for its algorithm, a limit that an attacker
spreads over a thousand addresses of IPv6.

The aim: each written once in `std`, safe by default, each default said and its reason; each costs almost nothing
on a request it does not touch, and its cost is written here; and the order they run in is checked when the
program starts, so that authorization never runs before authentication.

## Where SG stands

- The pipeline of part 6 and the router of part 7 are built: `IMiddleware` and `Next`, the links before routing
  and after it, the filter of an answer, `ctx.endpoint` with what its `Route` says, groups of a prefix, a host and
  a listener. The first slice is built (19 December 2026): `useForwardedHeaders`, `useHostFiltering` and
  `usePathBase`, `useHsts`, `useHttpsRedirection`, `useSecurityHeaders` and `useNetworkFiltering`, each in its
  place, the order checked at the start, `IpNetwork` in `std.net`, the log of requests around them, the probes of
  health and `useDefaults`; then the files (20 December 2026), `useCors` and `useCrossOriginProtection`, and
  `useRateLimiter` (the same day), `useRequestTimeouts` and the bodies sent compressed; the conditions of
  requests, which the server answers itself, and `useResponseCompression` (the same day). The rest of the slices
  after them are not, and a program writes those links by hand.
- `std` has what the links are made of: `Gzip`, `Deflate` and `Zlib` that read with a limit on what comes out
  ([compression](../../../website/docs/library/compression.md)), and the server's compression of answers
  (`HttpServerOptions.compressAnswers`); `Directory.openRoot`, a folder that no path from outside leads out of,
  through `..` or a link (choices 2066 to 2077); an endpoint's answer of a file, with its tag, its time, the
  conditions of a request and a range; hashes, HMAC and HKDF ([hash](../../../website/docs/library/hash.md));
  the ciphers and the signatures of [part 11](crypto.md), its four slices; the server of TLS (part 12) and the
  client of HTTP (part 14). Nothing of the page waits for another part but the certificates of clients (TLS's
  slice 5) and the passwords (part 11's slice 5), both after the preview.

## How others do it

| | What comes with it | Order |
|---|---|---|
| ASP.NET Core | Errors, status pages, HSTS, HTTPS redirection, static files, CORS, authentication (cookies, JWT bearer, OpenID Connect), authorization, sessions, compression of answers and of requests, response and output caching, rate limiting, request timeouts, health checks, forwarded headers, host filtering, HTTP logging, localization, antiforgery, rewrite | The program's, with an order the documentation gives; a wrong order fails quietly or at a request |
| Go, `net/http` | `FileServer`, `StripPrefix`, `TimeoutHandler`, `MaxBytesHandler`, and since 1.25 `CrossOriginProtection`; the rest from packages (rs/cors, gorilla) | The program's |
| axum with tower-http | CORS, compression and decompression, a trace, timeouts, a limit on bodies, `ServeDir`, headers set, an identifier of the request, a caught panic; rate limits and logins from other crates | The program's, types nested |
| nginx | Files, gzip, `limit_req` and `limit_conn`, a cache of a proxy, `auth_basic`, `auth_request`, the real address from a proxy (`real_ip`) | Fixed phases of a request |

SG takes ASP.NET Core's list, as the measure of what a framework gives; nginx's phases, so that the order is the
server's to check and not the program's to remember; and Go 1.25's protection against requests from other sites,
which needs no token.

## The order

1. **Each link of `std` has its place, and a program that adds one out of it is told at the start.** *Decided
   before the part started ([choice
   3106](../../decisions/2026-12-08.md#authorization-compression-and-the-order-of-the-links)).* The places,
   in order, as [the inventory](aspnetcore-inventory.md#the-order-of-the-middleware) writes them beside ASP.NET
   Core's ([choice 3799](../../decisions/2026-12-19.md#the-middleware-gone-over)): the log of requests around
   everything ([choice 3813](../../decisions/2026-12-19.md#the-log-health-and-the-defaults)); before the endpoint
   is found (`useBeforeRouting`), the forwarded headers and the host; after it, HTTPS and HSTS with the headers of
   security, the networks taken (choice 3801), cross-origin rules, authentication, the
   language of the request ([`localization.md`](localization.md#the-language-of-a-request), after the preview),
   protection against other sites, authorization, sessions, limits on rate, timeouts, compression, caching, the
   program's links, and then the groups' links, the filters and the endpoint. *Choice 3586:* files are a route
   and have no place, sessions take theirs after authorization ([part 6, proposal
   35](http-framework.md#the-pipeline)). *Choice 3833 ([the record](../../decisions/2026-12-20.md#the-cache-of-answers)):*
   compression before caching, where caching was first: the link of compression only turns on the server's
   compression for the request, so with the cache in front an answer it gives would go uncompressed. *Choice 3807:* each link of `std` is added by a method of its own, as ASP.NET Core's `UseX`, which knows its place;
   `app.use` cannot ask a value its type. `app.useAuthorization(...)` before `app.useAuthentication(...)` is an error when the program
   starts, which names the two links and writes the whole order of the links of `std`, so that the program is
   mended at once; the links are never put in order quietly, since a program then runs in an order it does not
   say. ASP.NET Core gives an order in its documentation and finds a wrong one at a request, or never. A link of
   the program's own runs where it is written.

2. **`app.useDefaults()` adds the links a server on the internet should have, in their places:** forwarded headers
   when the settings name proxies, the host when they name hosts, the headers of security, the log of requests,
   and the protection against requests from other sites ([choice
   3825](../../decisions/2026-12-20.md#requests-from-other-origins)). Nothing is added without it but part 6's
   answers of errors, so a program pays only for what it asks for.
   *Built on 19 December 2026 ([choices 3815 and 3816](../../decisions/2026-12-19.md#the-log-health-and-the-defaults)):*
   the links are added when the run starts, each after the link of `std` before it in the order, as ASP.NET
   Core's `WebApplication` adds its own; one the program adds with options of its own is taken in place of the
   default, written before `useDefaults()` or after it; the forwarded headers are added too when the program
   listens at a unix socket, whose peer is a proxy (choice 3811).

## In front

3. **Forwarded headers, from the proxies the program names only.** *Built on 19 December 2026
   (`app.useForwardedHeaders()`, [choice 3810](../../decisions/2026-12-19.md#the-links-in-front)).*
   `X-Forwarded-For` and `X-Forwarded-Proto` set the client's address and the scheme of the request ([part 6,
   proposal 6](http-framework.md#the-context-of-a-request)) when the connection comes from an address or a network
   listed in `ForwardedHeaders.proxies` or the settings' `server.proxies`; from anyone else they are passed over,
   since a header that anyone sends would let a client say it is anyone, and a link that names no proxy is an
   error at the start when the program listens for TCP. The peer of a unix socket is a proxy without being named
   ([choice 3811](../../decisions/2026-12-19.md#https-and-the-networks)), as ASP.NET Core takes a connection with no
   address: who may reach the socket the rights of its file say. `X-Forwarded-Host` and `X-Forwarded-Prefix` are taken only when the program says its proxy
   writes them, and RFC 7239's `Forwarded` only in place of `X-Forwarded-*`: a proxy writes over the headers it sets
   and passes the others on as the client sent them. One hop by default, the last, as ASP.NET Core's
   `ForwardLimit`; the proxy is kept beside, `ctx.connection.proxy()`, and the headers as they came. It runs before
   the endpoint is found, so that the host and the scheme it sets are those the routes see. A balancer of TCP uses
   the PROXY protocol of [part 5](http-server.md#middleware-of-a-connection) instead.

4. **The host is one of the program's, and the client of a network it takes.** *Built on 19 December 2026
   (`app.useHostFiltering()`, `app.useNetworkFiltering()`).* With `server.hosts` set
   (`shop.example`, `*.shop.example`), a request for another host is answered 400 before anything else runs, so
   that a name pointed at the server by someone else (DNS rebinding) reaches nothing; without it, every host is
   taken, and in production the log says so at the start. A list of networks taken or refused
   (`server.allowNetworks`, `server.denyNetworks`), looked at once the forwarded headers have set the client's
   address, answers 403 to the rest: a group of routes for administration reached from an office alone names its
   own in its `Route`, over the server's. *Choice 3801:* one link, after the endpoint is found, so that a group's
   lists can be read; a request no route takes is looked at by the server's. Each list of a route is in place of
   the server's, an empty one restricts nothing, a client refused is refused even when a list takes it, and a
   route that names networks with no link of them is an error at the start.

5. **HTTPS, and HSTS,** in the first slice ([choice 3800](../../decisions/2026-12-19.md#the-middleware-gone-over)). *Built on 19 December 2026 (`app.useHsts()`, `app.useHttpsRedirection()`).* A request over HTTP is sent to HTTPS with 308, its path and query kept, at the port of `httpsPort`, else of the one listener of HTTPS, and with neither the program does not start ([choice 3809](../../decisions/2026-12-19.md#the-links-in-front)); an answer
   over HTTPS says `strict-transport-security: max-age=31536000`, a year, never on `localhost`; `includeSubDomains`
   and `preload` when the program asks, since they bind other names than the program's. The scheme is the
   connection's ([part 12](tls.md)), or a proxy's through the forwarded headers. The port is
   `HttpsRedirection.httpsPort`, else the settings' `server.httpsPort`, as ASP.NET Core's `https_port`.

6. **Headers of security on every answer** (*built on 19 December 2026, `app.useSecurityHeaders()`*): `x-content-type-options: nosniff`, `referrer-policy:
   strict-origin-when-cross-origin`, `cross-origin-opener-policy: same-origin`, `x-frame-options: DENY` and its
   newer form in a `content-security-policy: frame-ancestors 'none'`; each set otherwise or left out by the
   program, a whole `content-security-policy` when it writes one. ASP.NET Core sets none of them by itself;
   helmet does for Node, and as helmet they are set before the rest runs, so an answer that sets one writes over
   it.

## Files

7. **Files are a route.** `app.routes.files("/assets", "public/assets")` adds `GET` and `HEAD` of
   `/assets/{*path}`, served from a folder opened with `Directory.openRoot` as the run starts, so no `..`, no link
   out and no name of the system's leads outside it, as tested by choices 2066 to 2077; a folder that does not open
   ends the run before it listens. Being a route, it is found like any other and passes every link, authorization
   and limits among them (choice 3586), as `MapStaticAssets` does since .NET 9, an endpoint of the program wins
   over it by the rule of the most specific, and `routes.files("/", "public")` is the site whose missing pages go
   on to the fallback. The route takes a path only when the folder has a file there, as `MapStaticAssets` has a
   route of each file: a request for one it does not have goes on as if the route were not there, so a `POST` of a
   path no file has is 404 and not 405. The links before it run for it too: a folder of files behind
   authorization is a group with a policy. *Built on 20 December 2026.*

8. **A file is sent as a server of files sends it:** its type by its extension (a table of the common ones,
   without a charset as ASP.NET Core's; `application/octet-stream` otherwise, never guessed from the bytes),
   always with `nosniff`; `etag` and `last-modified`, answered 304 to `if-none-match` and `if-modified-since`; a
   range of it (`range`, 206, 416), as `FileAnswer` sends one (choices 3744 and 3745), taken from the file with
   `writeFromAsync`, which the system sends by itself ([part 5, proposal 18](http-server.md#what-the-application-is-given),
   [choice 4675](../../decisions/2027-01-01.md#a-writer-takes-what-a-reader-has)); `index.html` for a folder, a path to it without its slash sent there with 308, and no
   list of a folder ever; names starting with `.` hidden; a file compressed beforehand beside it (`app.js.br`,
   `app.js.gz`) sent when the client takes it, which costs nothing while serving, and not when it is older than
   the file; `cache-control` from the route's options, `StaticFiles { cacheControl = ... }`, `no-cache` unless
   said, the program's and never guessed from a name (choice 3819): a folder of hashed names is a route with
   `public, max-age=31536000, immutable`. `StaticFiles { fallback = "index.html" }` sends that file to a `GET` of
   a path with no file whose last segment has no `.`, for an application of one page, as `MapFallbackToFile`
   (choice 3820). *Built on 20 December 2026.*

## Cross-origin requests

9. **CORS by policies, read from the endpoint.** *Built on 20 December 2026, `app.useCors(Cors { policies = ...,
   defaultPolicy = ... })` ([choice 3823](../../decisions/2026-12-20.md#requests-from-other-origins)).* A policy
   names the origins (exact, `https://*.shop.example`, `null` taken only when named, or any), the methods, the
   headers asked for and shown, credentials, and how long a browser keeps a preflight (`max-age`); a route names its
   policy (`Route { cors = "app" }`, [part 7](http-routing.md#groups-and-what-a-route-says)), one that names none
   takes the default policy, and a preflight is answered 204 for the route a request of the method it asks for would
   reach, whose endpoint never runs. An origin is checked by its scheme, host and port, never as a text inside
   another; any origin together with credentials is an error when the policy is made, since a browser would then
   send the user's cookies to any site that asks; an answer of a policy that does not take any origin says
   `vary: origin`, a request with no `Origin` too, so that a cache in front does not give a page the answer kept
   for it. A request with no `Origin` is otherwise untouched.

10. **Requests from other sites, refused without a token.** *Built on 20 December 2026,
    `app.useCrossOriginProtection()` ([choices 3824 to
    3826](../../decisions/2026-12-20.md#requests-from-other-origins)).* A request of a method that changes
    something (any but `GET`, `HEAD` and `OPTIONS`) that a browser marks as from another origin (`sec-fetch-site`
    neither `same-origin` nor `none`, `same-site` among them), or, without that header, whose `Origin` names another
    host than the request's, is answered 403 unless its origin is trusted, by `trustedOrigins` or by the policy of
    CORS of its route (3824), or its route is let through, `Route { crossOriginProtection = false }` (3826): Go
    1.25's `CrossOriginProtection`. Every browser has sent `Sec-Fetch-Site` since 2023, so the hidden tokens of
    forms (ASP.NET Core's antiforgery) are not needed; a request with neither header comes from no browser and
    passes. `useDefaults` adds it (3825), so a program that writes its own cookies is protected before the scheme
    of cookies comes.

## Who asks, and may they

11. **Authentication sets `ctx.user`, by schemes.** A scheme is a type that names `IAuthenticationScheme`: it reads
    the request and gives a user, none, or a failure; and it says how to ask for credentials (401 with
    `www-authenticate`, or a redirect to a page of login) and how to refuse (403). *Built on 20 December 2026
    ([the record](../../decisions/2026-12-20.md#who-sends-a-request)), with the key of an API:* `ctx.user` is a
    `User { scheme, id, name, roles, claims }` of one identity (choice 3834), and the scheme's name its
    `schemeName()`. The schemes of `std`:
    - **A cookie of a session of login:** the user and when it was made, sealed with ChaCha20-Poly1305
      ([`crypto.md`](crypto.md#encryption)) by a ring of keys that turns (a new key every 90 days, the old ones
      kept to read), as ASP.NET Core's Data Protection; an
      absolute life (14 days) besides the sliding one (a day); `HttpOnly`, `Secure`, `SameSite=Lax`. A cookie
      cannot be taken back, so every 5 minutes it is checked against a stamp the program keeps for each user
      (ASP.NET Core Identity's security stamp), and a change of password or a log out everywhere changes the stamp.
    - **A bearer token (JWT):** its algorithm fixed by the key that checks it, never taken from the token (`none`
      and a key of one kind read as another are refused); the issuer, the audience, the time it is valid with a
      minute of skew; the keys of an issuer fetched from its JWKS and kept, refreshed when a token names a key not
      known, read as JWK (choice 3804).
    - **A key of an API:** a header, its value looked up in the program's store by its hash, compared in time that
      does not depend on where it differs.
    - **OpenID Connect,** a login through another site, with PKCE and the checks of its token; it gives the user's
      email only with the provider's word that it is verified (`email_verified`), and a program that links such a
      login to an account of its own links only on that, through [the client of HTTP](http-client.md).

12. **Authorization by policies, read from the endpoint.** *Decided before the part started ([choice
    3104](../../decisions/2026-12-08.md#authorization-compression-and-the-order-of-the-links)).* A policy is a
    list of requirements: a user, roles, claims, or a requirement of the program's own, an async check given the
    user and the endpoint; a route or a group names its policy (`Route { policy = "staff" }`). Without a user the
    scheme asks for credentials (401), with one that does not meet it the answer is 403. A route with no policy
    is open, as in ASP.NET Core, until the program sets a fallback:

    ```sg
    app.useAuthorization(Authorization { policies = List<AuthorizationPolicy> { AuthorizationPolicy { name = "user" } }, fallback = "user" })
    app.routes.post("/login", logIn, Route { anonymous = true })
    ```

    *Choice 3836 ([the record](../../decisions/2026-12-20.md#who-sends-a-request)):* the fallback names a policy,
    as `RateLimiter.global` does, and a policy of no requirement is one of a user.

    With a fallback, every route that names no policy takes it, ASP.NET Core's `FallbackPolicy`, so that an
    endpoint added without a thought is closed; `Route { anonymous = true }` opens a route or a group under it,
    ASP.NET Core's `[AllowAnonymous]`. One `Route` that names a policy and `anonymous` both is an error at the
    start, since one of the two would be passed over.

22. **Several schemes, and signing in.** *Choice 3588.* `Authentication` names a default scheme, and may name a
    function of the program that chooses one by the request, ASP.NET Core's `ForwardDefaultSelector`: cookies for
    the pages and a bearer token for `/api` in one program.

    ```sg
    app.useAuthentication(Authentication {
        schemes = List<IAuthenticationScheme*> { new CookieScheme { ... }, new JwtScheme { ... } },
        default = "cookies",
        choose = byPath,          // a function: "/api/..." gives "bearer"
    })
    ```

    `ctx.signInAsync(user)` sets the user and has the scheme that keeps it write it (the cookie of a login, its
    identifier made anew, [proposal 21](#sessions)); `ctx.signOutAsync()` takes it away. An endpoint that needs a
    user it does not have gives `HttpError.Challenge`, one whose user may not gives `HttpError.Forbid`, and
    the scheme answers each its own way (401 with `www-authenticate`, a redirect to the page of login, 403).
    *Built on 20 December 2026 ([the record](../../decisions/2026-12-20.md#who-sends-a-request)):* the default is
    the scheme when there is one; a name `choose` gives that no scheme has is answered 500 and written in the log;
    signing in or out through a scheme that keeps no login, the key of an API, is a panic; with no link of
    authentication a challenge is 401 and a refusal 403.
    The schemes of `std` gain two:
    - **OAuth 2.0 of a provider that is not OpenID Connect** (GitHub's login): the code with PKCE and a `state`
      checked, the token taken from the provider, the user read from the provider's own address of the user, which
      the program names, an email taken only when the provider says it is the primary one and verified.
    - **The certificate of a client:** the certificate TLS checked against the roots the listener names
      ([part 12, proposal 11](tls.md)) gives the user: its subject, its names, the hash of its key. *After the
      preview, with TLS's slice 5, which brings the certificates of clients ([choice
      3802](../../decisions/2026-12-19.md#the-middleware-gone-over)).*

23. **Authorization of a resource.** *Choice 3589.* An endpoint asks a policy about the value it read:

    ```sg
    var found = try await state.db.orderAsync(key.id, ctx.aborted) ?? return Error(HttpError.status(404))
    var order = try await ctx.authorizeAsync("owner", found)
    ```

    A requirement of the program's own is given the user, the endpoint and the resource, a `read` of an item by its
    type as items are read ([part 6, proposal 11](http-framework.md#the-context-of-a-request)); without a user
    the answer is the scheme's challenge, refused it is 403. ASP.NET Core's
    `IAuthorizationService.AuthorizeAsync(user, resource, policy)`. *Choice 3835 ([the
    record](../../decisions/2026-12-20.md#who-sends-a-request)):* the value is given and taken back, since a
    requirement is an interface and the language keeps no `read` of a type it does not know; the requirement reads
    it with `resource.get<Order>()`, and a value refused is not given back.

24. **The parts of an account.** *Choice 3590.* No store of users, no tables and no pages, which are a product
    of their own; the parts every program with logins needs, each in `std`:
    - **A token of a purpose that runs out:** `protector.seal(purpose, value, life)`, through proposal 25, for a
      reset of a password, an email to confirm, a link to unsubscribe; opened only for its purpose and within its
      life, and bound to the user's stamp, so that a change of password takes back every reset sent before it.
    - **TOTP** (RFC 6238), over HMAC with SHA-1, the default every app of authentication reads (choice 3804): a secret made, its address for an app of authentication (`otpauth://`), a code checked
      within one step either way, a code used once not taken again.
    - **Failures counted for the account,** a partition of the limits of proposal 13 keyed by the account the
      request names, with a lock after them that ends by itself, and the same answer and the same time for an
      account that does not exist, so that no one learns which do.
    - **The stamp,** a value the program keeps for each user and changes at a change of password or a log out
      everywhere, which the scheme of cookies checks (proposal 11) and the tokens above are bound to.

    The hash of a password is [part 11](crypto.md#passwords)'s fifth slice, after the preview ([choice
    3803](../../decisions/2026-12-19.md#the-middleware-gone-over)); until then a program keeps its passwords as it
    chooses, and a login through another site or a key of an API needs none.

25. **Data protection.** *Choice 3591.* A protector seals a value for a purpose and opens it, with a time, by a
    ring of keys, as ASP.NET Core's Data Protection: ChaCha20-Poly1305 ([`crypto.md`](crypto.md#encryption)), a
    key for each purpose derived from the key of the ring, a new key every 90 days, the old ones kept to open. The
    ring is kept in a folder, or in a store of the program's that names `IKeyStore` (a database, a vault), so that
    several servers behind a balancer open what each other sealed; its keys are written sealed by a key the program
    gives, never in plain text. The scheme of cookies, sessions and the tokens of proposal 24 use it, and a program
    seals its own values with it.

## Limits

13. **Limits on rate, by partitions.** A limiter is a fixed window, a sliding window, a bucket of tokens, or a
    count of requests at once (ASP.NET Core's four); a policy names one and how a request is put in a partition:
    by the user, by the client's address (an IPv6 address by its `/64`, since one machine holds 2^64 of them), or
    by a function of the program (the account a login names, so that its failures are counted for the account and
    not only for each address). Past it, 429 with `retry-after`, at once: no queue in the server's memory
    ([part 5](http-server.md#not-taken)). The partitions are kept in a table of a size the program sets (100,000
    by default), the least used let go of, so that a flood of new addresses cannot grow it; counts are atomic, and
    exact across threads.
    *Built on 20 December 2026 ([choices 3827 and 3828](../../decisions/2026-12-20.md#limits-on-rate)):*
    `app.useRateLimiter(RateLimiter { policies, global, maxPartitions })`, after the protection against other
    sites; a policy is one struct, `RateLimitPolicy { name, kind, permits, window, segments, tokensPerWindow,
    partition, key }`, a field its kind does not read an error of the start (3827); `RatePartition.All`,
    `Address` (the default) or `Key`, with an `IRateKey` of the program, which counts none of a request it gives
    `null` for; the policy `global` names counts every request before `Route.rateLimit`, as ASP.NET Core's
    `GlobalLimiter`, and `Route { rateLimiting = false }` takes a route out of both (3828). The table is in 64
    parts, each with a lock and its share of the size, and lets go of the partition of its part used least lately,
    never one of a concurrency still serving. A partition by the user comes with authentication (slice 6).

14. **A time for each request.** A route's `timeout` ([part 7](http-routing.md#groups-and-what-a-route-says))
    cancels the request's token when it runs out, as the client going does, and a request whose answer has not
    begun is answered 504; ASP.NET Core's `RequestTimeouts`. A route of a stream of events says it has none.
    *Built on 20 December 2026 ([the record](../../decisions/2026-12-20.md#timeouts-and-bodies-sent-compressed)):*
    `app.useRequestTimeouts(RequestTimeouts { defaultTimeout })`, after the limits on rate; `Route.timeout`, a
    group's for its routes, `Duration.fromSeconds(0)` for none. While the link runs, `ctx.aborted` is the token of a
    source linked to the request's that cancels itself when the time runs out; an endpoint that gives back the
    error of a wait it ended, `HttpError.Cancelled` or `IoError.Cancelled`, before its answer has begun, is answered
    504, its client still there; an answer begun is cut. An answer of events lets go of the time as it begins.

15. **Bodies sent compressed** (`content-encoding: gzip`, `deflate`) are read through the decompressor of `std`,
    and what comes out counts against the limit on the body, as what came in does ([choice
    3830](../../decisions/2026-12-20.md#timeouts-and-bodies-sent-compressed)): a megabyte that decompresses to a
    gigabyte stops at the limit. Off unless a route takes them: `Route { compressedBodies = true }`, read when
    the route is found, as its `maxBodyBytes`, with no link of their own ([choice
    3829](../../decisions/2026-12-20.md#limits-on-rate)).
    *Built on 20 December 2026 ([the record](../../decisions/2026-12-20.md#timeouts-and-bodies-sent-compressed)):*
    gzip, `x-gzip` and deflate, of zlib's format or bare, alone and in one header, opened by every read of the
    body, as a stream, JSON, a form or parts, over HTTP/1.1 and HTTP/2; past the limit 413, a body that does not
    open 400, each closing the connection; another coding, or several, as it came, the headers as the client wrote
    them.

## Caching and compression

16. **Answers kept for the next client** (ASP.NET Core's output caching), by a route that asks
    (`Route { cache = "products" }`): only `GET` and `HEAD`, a 200, no `set-cookie`, no user unless the policy says
    the answer is the same for all; the key is the method, the path, the query in a fixed order, and the headers
    the policy names; a time to live; tags, so that a write evicts what it changed (`cache.evict("products")`);
    one request fills a key while the others wait for it, so that a key that expires under load is computed once;
    and a ceiling of memory, 100 MB by default, the least used let go of. A store of the program's own (a cache
    shared by several servers) names an interface.
    *Built on 20 December 2026 ([choice 3833](../../decisions/2026-12-20.md#the-cache-of-answers)):*
    `app.useOutputCache(OutputCache { policies, store, maxBodyBytes })` after compression, `CachePolicy { name,
    expiry, tags, varyByQuery, varyByHeader }`, `Route { cache = "products" }`, `IOutputCacheStore` with
    `getAsync`, `setAsync` and `evictAsync(tag)`, and `MemoryOutputCache`, kept in the state to evict. The key holds
    the method, the scheme, the host, the path in any case, the query (all of it unless the policy names values) in
    any order, and the headers named; an answer given says its `age` and has a weak `etag` of its body's SHA-256
    when it had none, taken once as the cache fills. Not kept: a cookie set, another status, a body the program
    compressed, events, trailers, a body past 64 MB, a request with `authorization`; the client's `cache-control` is
    not looked at. The headers the links before the cache set, CORS's among them, are set for each request anew.
    With authentication (slice 6), a request of a user it found is neither given an answer kept nor keeps one, as
    ASP.NET Core's default policy has it; until then the request with `authorization` alone.

17. **Conditional requests for any endpoint.** An answer that has an `etag` (one the endpoint gives, or a hash of a
    body the link has whole) is answered 304 to an `if-none-match` that names it, with no body, and a `PUT` with an
    `if-match` that does not is answered 412; what a cache in the browser or a client that writes needs.
    *Built on 20 December 2026 ([choice 3831](../../decisions/2026-12-20.md#conditional-requests-and-compression-of-answers)),
    with no link:* the server holds every answer of 200 to a `GET` or a `HEAD` that has an `etag` or a
    `last-modified` to the conditions of its request, 304 or 412 with no body, as nginx holds every answer; a
    request that changes a resource is held to them by its endpoint, `ctx.request.preconditionFails(etag,
    modified)`, answered 412, as a link cannot know the tag of the resource before it changes; a hash of a body
    is taken for a tag only by the cache of answers, which keeps the body whole, once as it fills.

18. **Answers compressed,** gzip and deflate here, brotli and zstd with [part 16](compression.md), by the filter of
    an answer ([part 6, proposal 18](http-framework.md#the-pipeline)), as it is written, never gathered whole: for
    types of text (HTML, CSS, JavaScript, JSON, XML, SVG, plain text), from 1 KB, at a level that costs little,
    with `vary: accept-encoding`. *Decided before the part started ([choice
    3105](../../decisions/2026-12-08.md#authorization-compression-and-the-order-of-the-links)).* Over HTTPS
    it is off, and on only for the routes and groups that say `Route { compress = true }`: an answer that holds a
    secret beside text a client sent lets an attacker who sends text read the secret from the sizes (BREACH), so
    ASP.NET Core leaves it off for HTTPS by default too; files compressed beforehand (proposal 8) are always
    sent. *Before the part, the server compressed by these rules for the whole of it, when
    `HttpServerOptions.compressAnswers` says so, off by default ([choice
    3491](../../decisions/2026-12-14.md#a-compressed-body-and-compression-a-piece-at-a-time)).* *Built on 20
    December 2026 ([choice 3832](../../decisions/2026-12-20.md#conditional-requests-and-compression-of-answers)):*
    `app.useResponseCompression(ResponseCompression { types })`, after the timeouts, turns that compression on for
    each request; `Route { compress = true }` over HTTPS, `false` for none; `types` in place of those of text, as
    ASP.NET Core's `MimeTypes`. `compressAnswers` stays for a server without `HttpApp`, and beside one ends the run
    before it serves.

## Health

19. **Two probes, for the platform.** *Built on 19 December 2026 ([choice
    3814](../../decisions/2026-12-19.md#the-log-health-and-the-defaults)): `routes.health("/health", health)`, a check
    an `IHealthCheck` of two states, `async Result<void, string> checkAsync(read this, read CancellationToken token)`,
    added to `Health()` by name; why it failed goes to the log. The link of hosts takes the address the client
    reached ([choice 3817](../../decisions/2026-12-19.md#the-log-health-and-the-defaults)), which a platform's probe
    asks for.* `routes.health("/health")` adds `/health/live`, which answers 200 while the
    process can answer at all, and `/health/ready`, which answers 200 when the program is ready: not while it
    starts, not once it begins to stop (the `drainDelay` of [part 5](http-server.md#stopping-gracefully)), and
    not while a check of the program fails. A check names `IHealthCheck`, an async method with a token; the checks
    run together, each within 5 s, their result kept for a second so that probes cannot drive a database; the
    answer says `ok` or `failing` and nothing more unless the route asks for each check by name, since a probe
    that answers anyone tells them what the program depends on.

    A program that serves the probes only to the platform puts them on a listener of its own
    ([part 7, proposal 18](http-routing.md#groups-and-what-a-route-says)).

## The log of requests

20. **A line for each request, after its answer:** *Built on 19 December 2026, `app.useHttpLogging(HttpLogging
    {...})` ([choices 3812 and 3813](../../decisions/2026-12-19.md#the-log-health-and-the-defaults)): what it
    writes of a request's values named in `HttpLogging`, its body not yet; the first of the links of `std`, so a
    request the links in front answer is written too.* The method, the template of the route and not its path, the
    status, the bytes each way, the time, the trace ([part 6, proposal
    13](http-framework.md#the-context-of-a-request)), and the endpoint's name: `GET /customers/{email} 200`. *Its
    path was decided before the part started ([choice
    3145](../../decisions/2026-12-08.md#what-the-log-writes-of-a-value-and-of-a-request)):* a path holds values, an
    email or the token of a link that resets a password, so a value of the route is written only when the program
    names it, and a request that matched no route is written `(no route)`, its path only when the program asks for
    it. No header, no address of the client, no body, unless the program names them, each a choice of what it keeps
    of its users ([part 5, proposal 23](http-server.md#what-it-counts)). A 5xx is written as an error, the rest as
    information. The format and where it goes are [`observability.md`](observability.md)'s.

## Sessions

21. **A session is read when it is first asked for.** `ctx.items.get<Session>()` after the link: its values are
    read into types of the program by `fields.md`, kept in a store that names `ISessionStore` (in memory with a
    ceiling, or the program's: a database, another service), and written back at the end of the request only if
    they changed. Its cookie holds an identifier of 128 random bits and nothing else; a session ends after 20
    minutes unused, as ASP.NET Core's. When the user changes, at a login, the identifier is made anew and the old
    one dropped, so that a session someone planted before the login is not the user's after it.

## Not taken

- **Tokens hidden in forms against requests from other sites** (ASP.NET Core's antiforgery): `Sec-Fetch-Site`
  and `Origin` say it (proposal 10).
- **The cache of HTTP for answers** (ASP.NET Core's response caching, which follows `cache-control` and the
  client's): the cache of proposal 16 is the program's, by its rules; caches in front of a server are proxies.
- **Rewriting by regular expressions** (`mod_rewrite`, ASP.NET Core's rewrite): a link of the program before
  routing does what it needs, in code.
- **A method changed by a header** (`X-HTTP-Method-Override`): a door around the checks on methods.
- **Basic authentication** as a scheme: a password in every request; a key of an API is the same for a client of
  a program, and a login is a page.
- **Pages of errors of their own for each status** (`UseStatusCodePages`): the answers of errors are part 6's.
- **A list of the files of a folder.**

## What the language gains

Nothing. The links are code of `std` over the pipeline (part 6), the router and its `Route` (part 7), the types
of a request read by `fields.md`, the compression and the folders of `std`, and the ciphers and signatures of
part 11.

## What it costs, and how it is measured

*Nothing is measured while it is built ([choice 3805](../../decisions/2026-12-19.md#the-middleware-gone-over),
as [3622](../../decisions/2026-12-16.md#the-framework-gone-over)): this is what the measurements of the modules
take up before the preview. That a link allocates nothing on a request it does not touch is a test.*

- **A link on a request it does not touch** costs its call through the table of the pipeline (6.8 ns, [part 6,
  proposal 17](http-framework.md#the-pipeline)) and its test: the forwarded headers on a connection from no
  proxy, CORS without `Origin`, the protection on a `GET`, a limiter's partition found and counted. Each is
  measured on the table of HTTP, alone and with `useDefaults()`; the defaults together at most 2% of an answer.
- **Files** against nginx and the server of files of the trials, by size, sent by the system itself
  ([choice 4675](../../decisions/2027-01-01.md#a-writer-takes-what-a-reader-has)).
- **Limits on rate** at a million partitions: the memory, the time to find one, and counts that stay exact with
  every thread counting.
- **The cache** filled by one request while a thousand wait, and its ceiling of memory held.
- **Compression** at each level against the same written by hand, as it goes.
- **At the end,** in [`benchmarks.md`](benchmarks.md): a program with the defaults, CORS,
  authentication and a limit on rate, against ASP.NET Core, axum with tower-http, and Go with its packages.

## The slices

*Out of `std` ([choice 3838](../../decisions/2026-12-20.md#what-std-gives-and-what-leaves-it)): what was built of the middleware is kept at the tag `archive/http-framework`, from which a package takes it, and no more of it is built in `std`; what a middleware outside `std` needs is public ([choice 3840](../../decisions/2026-12-20.md#what-std-gives-and-what-leaves-it)).*

1. **The order and the front:** the places of the links and their check, `useDefaults`, forwarded headers, the
   host and the networks, the path base (choice 3808), HTTPS and HSTS (choice 3800), the headers of security, the
   log of requests, health. *The places and their check, the forwarded headers, the host, the path base, the
   networks, HTTPS and HSTS, the headers of security, the log of requests, health and `useDefaults` built on 19
   December 2026: the slice is done.*
2. **Files.** *Built on 20 December 2026: the slice is done, `sendfile` with the measurements (choice 3818, built as 4675); the
   fuzzers take the folders of `files` with the library of tests, as they serve a connection without the start of
   a run that opens them (choice 3822).*
3. **Cross-origin:** CORS, and the protection against requests from other sites. *Built on 20 December 2026: the
   slice is done (choices 3823 to 3826); the fuzzer of the links in front takes both.*
4. **Limits:** limits on rate, timeouts, compressed bodies. *Built on 20 December 2026: the slice is done, limits
   on rate (choices 3827 and 3828), the timeouts and the bodies sent compressed (choices 3829 and 3830); the fuzzer
   of the links in front takes the limits on rate and the bodies sent compressed.*
5. **Caching and compression:** the cache of answers, conditional requests, compression of answers. *Built on 20
   December 2026: the slice is done, the conditional requests and the compression of answers (choices 3831 and
   3832), and the cache of answers after compression (choice 3833); the fuzzer of the links in front takes all
   three.*
6. **Authorization,** of a route and of a resource, and authentication by a key of an API, with several schemes,
   signing in and out, the challenge and the refusal; the cache of answers then passes over a request of a user
   found, as it passes over one with `authorization` now. *Authentication built on 20 December 2026 (choices 3834
   to 3836): the schemes, the key of an API, signing in and out, the challenge and the refusal, the cache passing
   over a user and the limits on rate by user; the fuzzer of the links in front takes the key of an API.*
7. **Sessions.**
8. **What signs and seals:** data protection and its ring, cookies of a login, bearer tokens with keys of the
   program and keys fetched from an issuer (JWK), OpenID Connect, OAuth 2.0, and the parts of an account, TOTP
   with SHA-1 among them (choice 3804). **After the preview,** with TLS's slice 5: the scheme of a client's
   certificate.

Each slice is tested interpreted and compiled, under the sanitizers, with a test for every way a client can
misbehave against it (a forged forwarded header, a path out of the folder, an origin inside another, a token with
`none`, a flood from one `/64`, a body that decompresses past its limit); what reads input from outside is fuzzed.
Nothing is measured while it is built (choice 3805).
