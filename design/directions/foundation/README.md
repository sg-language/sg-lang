# The foundation, the direction

*Set out on 7 December 2026, before any of it is built (choices
[3065 to 3073](../../decisions/2026-12-07.md#the-tagline-and-the-foundation)). Each part below gets a page of its
own before it is built; the page is gone over when the part starts, and what it proposes is decided then, with
numbers of its own.*

## Where SG stands

SG is a small, memory-safe programming language. On 6 December 2026 it stopped calling itself a systems
programming language: it stands between Rust and Go, nearer Go, a small language with a wide library that comes
with the compiler ([choices 2964 to 2968](../../decisions/2026-12-06.md#the-modules-inside-std)).
What makes it SG stays as it was: one owner for every value, every borrow checked by the compiler, no collector,
a program compiled through C into one file.

The tagline is **Simple code that runs fast and stays safe.**, and the one sentence of SG is **SG is a small,
memory-safe programming language.** (3065).

## The aim

The modules of the language are a foundation. A program does most of its work with them, and what they do not
hold, people build on the same contracts, behind the same interfaces, without changing the language.

Every module, and the language as a whole, is held to four things at once (3067):

- **Safe in every case.** No input, however it is made, reads or writes memory it should not, and a limit stops
  what is too large, too deep or too slow.
- **Faster than every rival** on the work it does.
- **Low in memory and in processor time**, idle and busy.
- **Answering under load.** The slowest answers stay close to the rest, and what a server cannot take it refuses
  at once rather than late.

The areas looked at first (6 December 2026, 3066): steady work under load, HTTP, the command line, streams, low
latency, and low use of memory and of the processor.

## Where it takes from

- **An HTTP server from Kestrel and ASP.NET Core** (3072). Kestrel for the speed of its loop and for its limits.
  ASP.NET Core for what a program is given: a token on every request that is cancelled when the client goes, a
  context of the request that holds what a program asks of it, middleware that wraps the rest of the pipeline,
  routing that picks the endpoint first so that what runs before it can read what the endpoint asks for, and
  middleware ready to use.
- **Databases from ADO.NET** (3072). A source of connections with a pool; a connection opened and closed;
  commands with parameters, prepared; transactions with savepoints; readers that read a column as its type;
  async and cancellation all the way through. Not an ORM.
- **Elsewhere, from whichever language does the thing best**, as the measurement shows.
- **Not a goal: to write .NET again.** The behaviour is taken; the notation, the names and the costs are SG's.

## How the work is done

1. **Each part is built properly, in its module** (3068). No simple version is written to get past a problem
   and be replaced later. When the right way needs the language to gain something, the language gains it, by
   a page and choices of its own: JSON that reads into a struct and writes one needs code made from the fields
   of a struct, and routing needs an async function kept as a value.
2. **Contracts where others plug in.** The language holds the interfaces and one good implementation of what
   most programs need; the rest is written by others behind the same interfaces.
3. **What a program does not use costs it nothing.** A part of a request is read when it is asked for, what is
   read is lent from the buffer of the connection, and the common path allocates nothing for each request. The
   cost of each layer is measured and written on its page.
4. **Rich, without what makes it heavy.** Left out: an ORM, a container that finds a program's services while it
   runs, reflection, a layer of models, views and controllers. What they solve is solved where the program is
   compiled.
5. **Safety is shown, not claimed.** Every limit and every way a client can misbehave is a test that CI runs,
   and every parser of input from outside is fuzzed.
6. **A page first** (3069). The page of a part is written before the part is built and gone over together when
   it starts; its proposals get their numbers then.
7. **Grown without breaking** ([choices 3146 to 3152](../../decisions/2026-12-08.md#growing-without-breaking)).
   Every part, and every mend, looks first at what other languages had to take back after their programs were
   written, and is made so that what comes next is added without breaking what programs wrote and without changing
   the language more than it must. Options are a struct, and a new option a new field, which takes the zero value of
   its type unless its default is written (3147, [3154](../../decisions/2026-12-08.md#zero-values)). A type that
   will grow is `open`, matched with `_` outside its package (3148,
   [3153](../../decisions/2026-12-08.md#open-unions), built with
   [3181 to 3183](../../decisions/2026-12-08.md#open-unions-and-enums-as-built)), and a variant that may carry more
   carries a struct (3149).
   Others plug in through interfaces (3150), and a published interface of `std` gains a method only with its body,
   which a type that does not write the method takes (3151, read again by
   [3861](../../decisions/2026-12-20.md#methods-of-an-interface-with-a-body)). The page of each part says, when the part starts, what grows without breaking
   (3152).

## The parts, in order

The order follows what each part needs (3070; the translation of messages added, 3081). Every part has its page
since 8 December 2026. The page of part 2 was gone over when the part started, on 9 December 2026, and is decided
(choices [3187 to 3202](../../decisions/2026-12-09.md#the-start-of-the-part-of-the-fields)); its first slice,
writing, is built ([3203 to 3210](../../decisions/2026-12-09.md#the-first-slice-of-the-fields)), and so is its
second, reading ([3212 to 3220](../../decisions/2026-12-09.md#the-second-slice-of-the-fields)), with the reading of
a value that borrows from its input in a slice of its own ([3221 to
3225](../../decisions/2026-12-09.md#reading-a-value-that-borrows-from-its-input)), and its third, the words on a
field ([3226 to 3229](../../decisions/2026-12-09.md#the-words-on-a-field)). The page of part 4, JSON, was gone over
the same day and is decided ([3232 to 3247](../../decisions/2026-12-09.md#the-start-of-the-part-of-json)); it starts
before part 3, which nothing needs before routing, since JSON is what the first slices of the fields were built for.
Its five slices are built: the reader of bytes that lends its tokens ([3248 to
3251](../../decisions/2026-12-09.md#the-first-slice-of-json)), the writer of tokens ([3252 to
3256](../../decisions/2026-12-10.md#the-second-slice-of-json)), a type written, a type read and a `JsonValue` read
as a type is ([3257 to 3260](../../decisions/2026-12-10.md#a-type-written-as-json), [3263 to
3267](../../decisions/2026-12-10.md#a-type-read-from-json), [3268 to
3272](../../decisions/2026-12-10.md#a-jsonvalue-read-through-decode)), the streams ([3289 to
3293](../../decisions/2026-12-10.md#json-from-a-stream)), and a value read in place ([3297 to
3303](../../decisions/2026-12-11.md#a-value-of-json-read-in-place)).
The page of part 11, cryptography, was gone over on 11 December 2026 ([3308 to
3311](../../decisions/2026-12-11.md#the-start-of-the-part-of-cryptography)), and its first slice is built:
SHA-384 and SHA-512, HMAC and HKDF over the three hashes, and the barrier for constant time ([3312 to
3321](../../decisions/2026-12-11.md#the-ground-of-cryptography)).
Its second slice is built too: the files of HACL\* taken in and ChaCha20-Poly1305 in `std.crypto` ([3322 to
3329](../../decisions/2026-12-11.md#encryption-chacha20-poly1305)), then AES-GCM and the test of time that does
not depend on a secret ([3330 to 3334](../../decisions/2026-12-11.md#encryption-aes-gcm)).
The first half of its third is built: X25519 and the exchange over P-256, and Ed25519 and ECDSA over P-256 ([3335
to 3342](../../decisions/2026-12-11.md#signatures-and-key-exchange-x25519-p-256-ed25519-and-ecdsa)), and so is
its other half, ECDSA over P-384, over fiat-crypto with points of SG's own ([3343 to
3346](../../decisions/2026-12-11.md#signatures-ecdsa-over-p-384)); RSA moved to the fourth slice, with the files
of keys. The first half of the fourth is built, the files of keys of the kinds already there, read and written
([3347 to 3353](../../decisions/2026-12-11.md#keys-in-files-pem-pkcs-8-sec-1-and-spki)). Before the other half,
`std` sets the bit of ARM64 for time that does not depend on data around each operation on a secret ([3363 to
3366](../../decisions/2026-12-12.md#the-bit-of-time-that-does-not-depend-on-data)), and the other half is built:
RSA's signatures, PKCS #1 v1.5 and PSS, over HACL\*'s arithmetic, and its own files of keys ([3368 to
3371](../../decisions/2026-12-12.md#signatures-rsa)). The four slices before the preview are built.
The page of part 12, TLS, was gone over for its client on 12 December 2026 ([3372 to
3378](../../decisions/2026-12-12.md#tls-the-client-and-certificates)): the client in four pieces, in a module of its
own, `std.tls`; the first is built, certificates and SG's own check of a chain against the roots a program names.
No other part is decided yet; some of their proposals were decided before their parts start, on 8 December 2026
(choices [3092 to 3158](../../decisions/2026-12-08.md)) and on 9 December 2026 (choice
[3186](../../decisions/2026-12-09.md#a-decimal-number-of-the-language)), each marked where it stands on its page.

### Before the preview

The parts are no longer built in the order of the table. Since 11 December 2026 ([choices 3304 to
3307](../../decisions/2026-12-11.md#what-is-built-before-the-preview)) what comes before the preview is what a
program cannot do without, to reach a service over HTTPS and to be reached over it, in this order:

1. [Cryptography](crypto.md), slices 1 to 4.
2. The client of [TLS](tls.md): TLS 1.3 (slice 1), the client's side of TLS 1.2 (slice 3), the system's check
   (slice 4).
3. The [client of HTTP](http-client.md), slices 1 and 2.
4. The [server](http-server.md), slice 1: `HttpServer`.
5. The server of TLS: slice 2, and the server's side of slice 3.
6. An index of every integer type ([choice 3288](../../decisions/2026-12-10.md#a-cast-that-changes-nothing)), built
   ([choices 3520 to 3523](../../decisions/2026-12-16.md#an-index-of-every-integer-type)).

The server and the client of HTTP are held together, and to Go's and Rust's, by the trial of
[`depot`](../../../trials/depot) ([choices 3444 to 3450](../../decisions/2026-12-13.md#the-trial-of-a-depot)): the
model, the client that attacks, the server that attacks with the pairs over HTTPS, the run of hours, what `/stats`
counts and the stop are built ([choices 3466 to 3471](../../decisions/2026-12-14.md#the-server-that-attacks-the-clients),
[3475](../../decisions/2026-12-14.md#what-a-server-counts-a-run-of-hours-and-the-stop)).

After the trial come, in this order ([choice 3476](../../decisions/2026-12-14.md#the-redirects-of-the-client)): the
client's redirects, built ([choices 3477 to 3482](../../decisions/2026-12-14.md#the-redirects-of-the-client)); a form
and parts sent by the client, built ([choices 3483 to 3485](../../decisions/2026-12-14.md#the-forms-a-client-sends));
compression over HTTP, built: the client opens and the server compresses ([choices 3487 to
3494](../../decisions/2026-12-14.md#a-compressed-body-and-compression-a-piece-at-a-time)); the server of TLS, built:
TLS 1.3 and the listener of HTTPS, then TLS 1.2 and BoGo against the server ([choices 3496 to
3508](../../decisions/2026-12-15.md#tls-the-server-of-tls-13)); HTTP/2, in three pull requests, the frames and HPACK,
the server and the client, built ([choices 3509 to 3518](../../decisions/2026-12-15.md#http2)).

The last large work before the preview came after them ([choices 3581 to
3585](../../decisions/2026-12-16.md#the-last-large-work-before-the-preview)), taken whole and held to ASP.NET Core:

1. An [inventory of the whole surface of ASP.NET Core](aspnetcore-inventory.md), on a page of its own, which says for each piece what SG
   takes, leaves or does otherwise; the pages of parts 6 to 8, written on 7 December 2026, are written again from
   it where they fall short (3585). Written, with the choices it led to ([3586 to 3603](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core)):
   filters of an endpoint, several schemes and signing in, the parts of an account, data protection, groups of a
   listener, a clock, an endpoint named by its module and function, links made from the function, a state for
   each group, endpoints tested without a server, and the versions of an API, each carried by the page of its part.
2. [The async function kept as a value](async-function-values.md), part 3, which routing needs (3582). Decided
   ([3604 to 3614](../../decisions/2026-12-16.md#an-async-function-kept-as-a-value), [3616](../../decisions/2026-12-16.md#where-the-word-of-an-async-function-value-goes)); both its slices are built.
3. [The framework](http-framework.md), part 6, every slice, and the middleware of a connection and the PROXY
   protocol of [the server](http-server.md), its slice 4 without the counts (3583). Gone over and decided
   ([3618 to 3634](../../decisions/2026-12-16.md#the-framework-gone-over)): brought to the server as built, nothing
   measured while it is built, and the rivals of every comparison taken from a source their own people wrote. The
   plan of the first slice and of the server's fourth decided ([3635 to 3647](../../decisions/2026-12-16.md#the-first-slices-of-the-framework-and-the-server));
   the server's fourth slice built: the PROXY protocol, the links of a connection and the log of its bytes. The
   first slice built: the context's parts ([3648 to 3653](../../decisions/2026-12-16.md#the-context-of-a-request-built)),
   then the host, the application and its endpoint ([3654 to 3659](../../decisions/2026-12-16.md#the-application-of-the-framework-built)).
   The second slice built: the pipeline, its links and the filter of an answer ([3660 to 3664](../../decisions/2026-12-16.md#the-pipeline-of-the-framework-built)).
   The third slice decided ([3665 to 3676](../../decisions/2026-12-16.md#the-errors-of-the-framework)) and built:
   `IValidatable`, its checks and the JSON Pointer of an error, then the answers of RFC 9457, the shaper of
   problems and development's 500 ([3677](../../decisions/2026-12-17.md#the-answers-of-the-framework-as-problems)).
4. [Routing](http-routing.md), part 7, every slice but the last, the description of the API, put off on 19 December
   2026 ([3798](../../decisions/2026-12-19.md#the-description-of-the-api-put-off)).
5. [The middleware](http-middleware.md), part 8, every slice but the scheme of a client's certificate, which
   waits for TLS's slice 5. Gone over ([3799 to 3806](../../decisions/2026-12-19.md#the-middleware-gone-over)):
   the order of the inventory, HTTPS in the first slice, and nothing measured while it is built. The links in
   front built ([3807 to 3810](../../decisions/2026-12-19.md#the-links-in-front)): forwarded headers, the hosts
   and the path base, each added by a method of its own in a place the start checks; then HSTS, HTTPS, the
   headers of security and the networks ([3811](../../decisions/2026-12-19.md#https-and-the-networks)); then
   the log of requests around them all, the probes of health and `useDefaults`
   ([3812 to 3817](../../decisions/2026-12-19.md#the-log-health-and-the-defaults)), which ends the first slice.
   The files, its second slice ([3818 to 3820](../../decisions/2026-12-20.md#the-files)): a route of a folder
   that takes a path only when the folder has a file there, how long a client keeps them said by the program, and
   the page of an application of one page; the system's sending of a file comes with the measurements. The
   requests from other origins, its third ([3823 to 3826](../../decisions/2026-12-20.md#requests-from-other-origins)):
   CORS by policies a route names, and the protection against requests from other sites, which trusts the origins
   a route's policy takes and which `useDefaults` adds. The limits on rate, the first of its fourth
   ([3827 to 3829](../../decisions/2026-12-20.md#limits-on-rate)): policies of ASP.NET Core's four kinds, by the
   client, its `/64` for v6, by a key of the program or all in one, a global one before the route's. The rest of
   the fourth ([timeouts and bodies sent compressed](../../decisions/2026-12-20.md#timeouts-and-bodies-sent-compressed)):
   a time for each request, past which its token is cancelled and it is answered 504, and bodies in gzip or
   deflate a route takes, opened as they are read and held to the limit of the body. The first part of the fifth
   ([3831 and 3832](../../decisions/2026-12-20.md#conditional-requests-and-compression-of-answers)): the server
   answers 304 and 412 for every answer that has a tag or a date, with no link, and the answers of an application
   are compressed by a link, over HTTPS for the routes that say so.

The direction of the library was then gone over ([choices 3837 to
3848](../../decisions/2026-12-20.md#what-std-gives-and-what-leaves-it)): each module of `std` gives the places where
a package puts its own kind of a thing as public interfaces, which `std`'s own goes through too (3837). What was
built of the framework, routing and the middleware leaves `std` for packages, kept at the tag
`archive/http-framework`; `std.http` keeps the protocol and one contract of a handler, `IHttpApplication` (3838,
3839). Before the preview come, in this order (3848, [3849 and
3850](../../decisions/2026-12-20.md#the-framework-taken-out), [3851 to
3854](../../decisions/2026-12-20.md#the-doors-of-a-request), [3855 to
3861](../../decisions/2026-12-20.md#methods-of-an-interface-with-a-body)):

1. The framework, routing, the middleware, the files and `std.app` out of `std`, with the conditions and the
   compression the server answered of its own (3841, 3842, 3844, 3845); HTTP/2 stays (3843), and so does `Secret`,
   at the top of `std` (3850). Done on 20 December 2026.
2. The doors the middleware needs, and `useForwardedHeaders` built from the archive against them as a package
   outside `std` (3840): the client, the scheme, the host, the path base and the path a link writes, and the
   filters it gives an answer (3851 to 3853), proven by `tests/packages/lib/forwarded` (3854). Done on 20 December
   2026.
3. A method of an interface with a body (3847), checked once where it is written and compiled for each type that
   takes it ([3855 to 3861](../../decisions/2026-12-20.md#methods-of-an-interface-with-a-body)). Done on 20
   December 2026.
4. The doors of the modules, each proven by a kind outside `std`: `sql`, built again async first (3846), `log`,
   `net`, `tls`, `crypto`, `hash`, `compression` and `time`. `sql` was gone over on 20 December 2026 ([3862 to
   3870](../../decisions/2026-12-20.md#the-doors-of-a-database)): async alone, `std`'s types over a driver's
   `IDriver` and `IConnection`, the rows read on the connection, a reader and a transaction that lend it, a
   `SqlText` for every command, in four pull requests, proven by a driver of the tests over a socket. The first is
   built ([3871 to 3875](../../decisions/2026-12-20.md#the-first-pull-request-of-a-database)): the contract async,
   `SqlText`, the reader on the connection, closing, the errors and the driver over a socket. So is the second
   ([3876 to 3890](../../decisions/2026-12-20.md#reading-the-rows-of-a-database)): a column read as its type, rows
   into structs, several results, and the kinds of a database of its own; `decimal` and `Uuid` are built
   ([3891 to 3903](../../decisions/2026-12-20.md#a-decimal-number),
   [3904 to 3915](../../decisions/2026-12-20.md#a-uuid-an-identifier-made-anywhere)), and so are a day, `Date`,
   and a time of day, `TimeOfDay` ([3918 to 3929](../../decisions/2026-12-20.md#a-day-and-a-time-of-day), [their
   page](date-and-time-of-day.md)). Transactions are built ([3931 to
   3937](../../decisions/2026-12-21.md#transactions-of-a-database)), with an end of a value that waits,
   `disposeAsync` ([3947 to 3952](../../decisions/2026-12-21.md#an-end-that-waits-disposeasync)), and so is the
   pool, `DbSource`, with the time of a command ([3953 to
   3962](../../decisions/2026-12-21.md#a-pool-of-a-database-and-the-time-of-a-command)); so is the sixth slice of
   [`sql.md`](sql.md#the-slices), batches ([3963 to 3967](../../decisions/2026-12-21.md#batches-of-a-database))
   and statements the driver prepares by itself ([3968 to
   3972](../../decisions/2026-12-21.md#statements-prepared-by-the-driver)). `log` was gone over on 21 December
   2026 ([3973 to 3985](../../decisions/2026-12-21.md#the-door-of-the-log), [3986 and
   3987](../../decisions/2026-12-21.md#the-order-of-the-console-and-the-end-of-an-output)): a template lent to a
   function, `Template<R>`, first, and built ([3988 to 3993](../../decisions/2026-12-21.md#a-template-lent)); a line
   given only as a `$"..."` whose values are fields; a `Logger` of a
   category and its fields (built, [3994 to 3997](../../decisions/2026-12-21.md#lines-with-fields-loggers-and-json));
   a ring of each thread that the caller writes without a lock, and the console fed by the rings in the order of
   what the program writes (built, [4001 to
   4010](../../decisions/2026-12-21.md#the-rings-of-the-log-and-the-console-fed-by-them)); and `ILogOutput`, an
   output given the lines in batches on a task of its own, ended by the `LogFeed` that `Log.sendTo` gives, at a
   `try` too (built, [4011 to 4017](../../decisions/2026-12-21.md#the-outputs-of-the-log)); in four pull requests,
   proven by an output into a table of SQLite and one over TCP.
   The rest were gone over on 22 December 2026 and are built: `tls` and `crypto`, the certificate of a name and a key
   held elsewhere ([4030 to 4033](../../decisions/2026-12-22.md#a-certificate-and-a-key-from-elsewhere)), and
   certificates read again from their files ([4034 to
   4036](../../decisions/2026-12-22.md#certificates-in-files-taken-again)); for `compression`, an answer over a stream,
   with which a handler of the client opens any coding; `net`, `hash` and `time` get none ([4037 to
   4040](../../decisions/2026-12-22.md#an-answer-over-a-stream-and-the-doors-not-opened)), and `tls` no check of a
   certificate by the program ([4041](../../decisions/2026-12-22.md#no-check-of-a-certificate-by-the-program)).

Then each module of the library is measured ([choice
3310](../../decisions/2026-12-11.md#the-start-of-the-part-of-cryptography)), the server's memory of a connection,
slowest answers and speed (its slices 2, 3 and 6) with it, and then comes the preview.

The other parts, and the other slices of the parts above, come after the preview in the order of the table:
WebSocket, the translation of messages, and the metrics, the traces and what of the log is not its door among
them (3584, 3984), several
processes of the server (3583), and a certificate of development, a cache of the program's values and passkeys
(3597). Until the preview the language gains a feature only when any program can use it;
one that would serve `std` alone is done without (3306, as
[3392](../../decisions/2026-12-12.md#a-template-made-at-once) reads it). Of [what the pages ask of the
language](#what-the-pages-ask-of-the-language), that leaves the barrier of cryptography, which only `std` calls
and which is built (3316), the template that `Url` takes, whose first slice is built (3392) and whose second, a template lent to a
function, is built first with the log (3973, [3988 to 3993](../../decisions/2026-12-21.md#a-template-lent)), the async function
kept as a value (3582), and what the framework and routing ask (a record of a type, built under `Items` (3724),
`IValidatable`, a description of a type, put off with the description of the API (3798), the name of a function
in its record), as the inventory left them;
a `test` that awaits and a context that only a test makes were taken back (3711). The wipe was there already (`Memory.zeroSecurely`, 1240).

| | Page | What it sets out |
|---|---|---|
| 1 | This page | Where SG stands, the aim, where it takes from, how the work is done, the order |
| 2 | [`fields.md`](fields.md) | The language: code the compiler makes from the fields of a struct, which JSON, settings and the rows of a database read into and write from |
| 3 | [`async-function-values.md`](async-function-values.md) | The language: an async function of the program kept as a value, which routing keeps for each endpoint |
| 4 | [`json.md`](json.md) | Reading into a struct and writing one, a reader and a writer over a stream, limits for input from outside, speed |
| 5 | [`http-server.md`](http-server.md) | The layer of Kestrel: listeners and transports, the limits, middleware of a connection, several processes, stopping gracefully, the memory of an idle connection, the slowest answers |
| 6 | [`http-framework.md`](http-framework.md) | The layer of ASP.NET Core: the context of a request, the pipeline, errors answered in one format, settings, the state and the services of a program, its start and its end, and, after the preview, a server in memory for tests |
| 7 | [`http-routing.md`](http-routing.md) | Templates, finding the endpoint, what an endpoint asks for and gives, groups, links made from a route, a description of the API |
| 8 | [`http-middleware.md`](http-middleware.md) | Middleware ready to use, in an order checked at the start: what a proxy says, the host, headers of security, files, CORS, requests from other sites, authentication, authorization, limits on rate, timeouts, compression, caching, health, the log of requests, sessions |
| 9 | [`localization.md`](localization.md) | Messages in the language of the reader: a catalog for each language in gettext's `.po` (3108), the language chosen from `Accept-Language`, plural rules after CLDR; the text of a message is its key (3081) |
| 10 | [`sql.md`](sql.md) | The contracts of a database after ADO.NET: a source with a pool, a connection, a command whose text cannot hold a value, a transaction, a reader, rows into structs |
| 11 | [`crypto.md`](crypto.md) | Hashes, HMAC, AES-GCM, ChaCha20, Ed25519, ECDSA, RSA, the key exchange of TLS, keys in files, a hash of a password; arithmetic on secrets from code proven correct, the rest in SG |
| 12 | [`tls.md`](tls.md) | TLS 1.3 and 1.2, a stream that wraps any stream, certificates taken again without stopping, SNI, ALPN, a certificate checked as the machine checks it (the system's check on macOS and Windows, SG's on Linux), resuming, limits |
| 13 | [`postgres.md`](postgres.md) | No driver in SG (3938): `examples/postgres`, a driver of the example over libpq, tests the contracts of [`sql.md`](sql.md) against servers of PostgreSQL 15 and 19 in the Linux workflow; its sockets waited for by `SystemSocket.waitAsync` (3939). Built on 21 December 2026 |
| 14 | [`http-client.md`](http-client.md) | A client shared by the program, a chain of handlers, a pool for each origin with a bound and a life, trying again only what may be repeated, an address whose values cannot change its shape, what a client may reach |
| 15 | [`http2.md`](http2.md), [`websockets.md`](websockets.md) | HTTP/2 behind the same context, windows that follow the reading, a bound on every attack of recent years; WebSocket from an endpoint through the same middleware, only the site's own pages, bounded messages, no token in the address |
| 16 | [`compression.md`](compression.md) | Brotli and zstd in SG at every level beside gzip and deflate, an async side for every codec, the coding chosen for HTTP, decompression bounded by what it gives and what it holds, zip written as a stream |
| 17 | [`observability.md`](observability.md) | Lines whose values become fields, as text or JSON; metrics named as OpenTelemetry names them, counted without a lock; traces after W3C sent without making a request wait; nothing of a user's written unless the program says so |
| 18 | [`benchmarks.md`](benchmarks.md) | The measurement at the end, on three machines of a cloud: the rivals and their fastest frameworks, TechEmpower's six cases and a service as people write one, a load at a fixed rate, past the breaking point, idle, long and under attack, every loss published |

## What the pages ask of the language

Most parts are code of `std`. What the pages ask of the language itself, gathered here so that each is decided
once, with a page and choices of its own (3068):

| What | Asked by | What it is |
|---|---|---|
| Code made from the fields of a struct | [`fields.md`](fields.md#what-the-language-gains), for [JSON](json.md), settings, rows | Two interfaces whose bodies the compiler writes, a table of names, two words on a field; `skip` leaves a field out of the text of `IFormattable` too (3144). Decided when its part started (3187 to 3202); writing built (3203 to 3210), reading (3212 to 3220) and reading without a copy (3221 to 3225), and the two words on a field, `as "name"` and `skip` (3226 to 3229) |
| An async function kept as a value | [`async-function-values.md`](async-function-values.md#what-the-language-gains), for [routing](http-routing.md) | `Func<..., async R>` by value, awaited on the stack of the task |
| A template | [`localization.md`](localization.md#what-the-language-gains) (`Message`), [`sql.md`](sql.md#what-the-language-gains) (`SqlText`), [`http-client.md`](http-client.md#addresses) (`Url`), [`observability.md`](observability.md#the-log) (`LogText`), [`benchmarks.md`](benchmarks.md#the-cases) (`HtmlText`) | A `$"..."` given to a type that names `IFromTemplate` becomes calls of that type, its template and its values apart, each value with its type, the text it was written by and its format: a message translated, a command whose values cannot become SQL, an address whose values cannot change its shape, a line whose values become fields, a page whose values are escaped for their place. One feature with [a page of its own](template.md), written before the first slice that takes it, which programs can name too (3137); `Message` (3107), `SqlText` (3110, 3111), `Url` (3126) and `HtmlText` (3143) are decided |
| `Items`, and a record of a type | [`http-framework.md`](http-framework.md#what-the-language-gains), for the items of a request | A collection any program makes, which keeps values of any type under the keys it is given (3718); under it the record of a type, its size, its alignment and how a value of it ends; not reflection. Built on 17 December 2026 ([3719 to 3724](../../decisions/2026-12-17.md#items)) |
| `IValidatable` | [`http-framework.md`](http-framework.md#what-the-language-gains) | A check the decoding the compiler makes calls, once every field has read (3092) |
| A description of a type | [`fields.md`](fields.md#a-description-of-a-type), for OpenAPI, the last slice of [routing](http-routing.md#a-description-of-the-api) | `describe`, a third member made from the fields of every type that names `IEncodable` or `IDecodable`, written into a describer, and left out of a program that never calls it (3102, 3103); put off with the description of the API (3798) |
| A barrier for constant time | [`crypto.md`](crypto.md#what-the-language-gains) | `System.barrier`, a call only `std` makes, which the C compiler cannot turn into a branch; built (3316). `System.timingBegin` and `System.timingEnd`, calls only `std` makes, set the bit of ARM64 for time that does not depend on data around an operation on a secret; built (3363). The wipe the page asked for is `Memory.zeroSecurely`, there since choice 1240 |
| A union or an enum that will grow | [This page](#how-the-work-is-done), for the errors of `std`, [`HttpError`](http-framework.md#errors), [`DbError` and `DbValue`](sql.md#errors) | `open union`: a `match` outside the package of the type ends with `_`, so a variant a new version adds breaks no program, while inside it every variant is checked as today (3153). Built on 8 December 2026, and on the errors of `std` and its lists that grow ([3181 to 3183](../../decisions/2026-12-08.md#open-unions-and-enums-as-built)) |
| The zero value of a type | [This page](#how-the-work-is-done), for options; [`fields.md`](fields.md#reading) | A field a literal leaves out takes the zero value of its type, `0`, `false`, `null`, `""`, an empty collection, unless its default is written; input from outside never makes one up (3154, 3155). Built for a literal and for `T[N]` alone on 8 December 2026, with the zero of each type ([3164 to 3171](../../decisions/2026-12-08.md#the-zero-value-of-each-type)); the reading of input comes with its part |
| A decimal number | [`postgres.md`](postgres.md#what-the-language-gains), for `numeric`, and money everywhere | `decimal`, a number type held as C#'s is, 16 bytes that hold 28 or 29 digits: a number written where one is expected kept exactly, the whole numbers widening into it, operators that panic past its range, the scale kept for writing alone, rounding asked for by its way; its arithmetic written once in `std`. Decided to be a number type of the language before [its page](decimal.md) was written ([3186](../../decisions/2026-12-09.md#a-decimal-number-of-the-language)) |

The pages of the server, middleware, TLS, HTTP/2, WebSocket and compression ask nothing of the language.
[`postgres.md`](postgres.md#what-the-language-gains) asks for two types SG lacks, which come before its slice of
values, each with a page of its own (3122): [`Uuid`](uuid.md), a type of `std`, and [`decimal`](decimal.md), a
number type of the language (3186). [Reading the rows](sql.md) asked for two more before transactions (3889), a day
and a time of day, types of `std` [set out on a page of their own](date-and-time-of-day.md).

## Measured at the end

When the parts are built, each is measured against ASP.NET Core with Kestrel, Rust, Go and Zig, on Linux, with C
beside them where it marks the ceiling (3071). Until then every change is measured before and after it, the two
taken in turns, as every change of the language is. A case SG loses is published with the others and counted as a
fault to mend ([how SG is measured](../../../benchmarks/README.md)); [`benchmarks.md`](benchmarks.md) says how the
end is measured.
