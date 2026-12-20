# Fuzzing the front end of `sg`

The lexer, the parser, the checker, the consts it finds and the C written from a program must end
with a result or a message on any text, never with a panic, a hang, a stack run out or memory run
out (choices [1323](../design/decisions/2026-11-18.md#slice-115) and [1349-1355](../design/decisions/2026-11-19.md#slice-118)). This crate holds the targets that
try them with libFuzzer. It is a crate of its own, so that `sg` keeps no dependencies, and it is
not part of `cargo test`.

| Target  | What it runs on each input                                                                       |
|---------|--------------------------------------------------------------------------------------------------|
| `parse` | the lexer and the parser (`sg::parser::parse`), which read a file to its end whatever is wrong in it, and the message of an error |
| `check` | all `sg build` does before the C compiler runs (`sg::emit_c_sources`), and the message of an error |
| `examine` | what the language server does with a file being written (`sg::examine`, choices 2516-2520): the parser reads it to its end whatever is wrong in it, the checker reads the tree of what could be read, and the index of the names is built; the message of each mistake |
| `regex` | `Regex` of the language's own module (choice 1468): the input up to its first line break is a pattern compiled when the program runs, the rest a text it is matched against every way (`isMatch`, `find`, `findAll`, `captures`, `replaceAll`, `split`), in the interpreter |
| `inflate` | the decompressors of the language's own module (choice 1492): the first byte chooses DEFLATE, zlib or gzip, the rest is opened with a limit of a megabyte; an input of up to 2 KB is also compressed at the level its second byte chooses and must open into itself, in the interpreter |
| `zip` | the reader of zip archives of the language's own module (choice 1512): the input is written to a file and opened by `ZipReader`, each entry read with a limit of a megabyte; an input of up to 2 KB is also written by `ZipWriter` as an entry stored and one deflated, and must read back as itself, in the interpreter |
| `lsp` | the language server (`sg::lsp::serve`, choice 2678) on what an editor could send: the headers of each message, its `Content-Length`, the JSON of its body and the request it makes; an input whose first byte is odd is a message a line, each given its `Content-Length`. It ends with 0 or 1, never a panic on any of its threads |
| `project` | `sg.project` and `sg.lock` (`sg::project::parse`, `sg::fetch::parse_lock`, choice 2678): a lock read is written again as `sg lock` writes it, and must read back as the same lines |
| `fmt` | `sg fmt` (`sg::fmt::format`, choice 2678): the input up to its first NUL byte is an `sg.format`, the rest the file; what is laid out keeps its tokens and lays out again as itself, and the names against the naming rule are found |

An input that is not UTF-8 is passed over: `sg` does not read such a file. An input of even
length is built as a debug build, one of odd length as a release build. A program is given a path
in a folder that is not there, so `embed` and `extern "./x.c"` find nothing and each input gives
the same on every run.

What counts as a finding: a panic of Rust (the targets are built with debug assertions, so an
overflow that a release build of `sg` would wrap is one), a stack run out, more than 2 GB of
memory, or an input that takes more than 10 seconds. A message of `sg` about the program is the
answer expected. For `fmt` a file laid out that changes when laid out again, or a message that `sg fmt` made a mistake, is a finding too, and for `project` a lock that does not read back as it was. For `regex` a panic of the SG program is a finding as well: a pattern and a text
end with a match or a `RegexError`; for `inflate` too: any bytes end with what they open into or a
`CompressError`; and for `zip`: any bytes end with the entries or a `ZipError`. While the targets are built (`cfg(fuzzing)`), the check of a pattern of `Regex` when
the program is compiled, the one place the compiler runs code (the `std` module's own, choice 1607), may
take 1 000 000 steps instead of 100 000 000 (choice 1352); `sg` itself is built as before.

## Running

It runs in a Linux container with Rust nightly and cargo-fuzz, as a user of its own, not as root.
The image is built once, with the network, and again when `Cargo.lock` changes:

    podman build -t sg-fuzz -f fuzz/Containerfile fuzz

Then, from the folder of the repository, without the network:

    fuzz/run.sh check 10800      # the target and how many seconds; JOBS=6 by default

A volume made when the fuzzing ran as root is given to that user once, as `run.sh` says at its top.
The corpus and what is found are kept in the podman volume `sg-fuzz-data`, not in the repository:
`/data/corpus/<target>` and `/data/artifacts/<target>`. The first run starts the corpus from the
programs of `interpreter/tests/cases` and `interpreter/examples` (for `inflate`, the small programs of
`tests/cases` compressed by gzip; for `zip`, the archives of `interpreter/tests/std/compression/zip-suite`; for `lsp`, those programs each opened in a session of an editor, written by `lsp-seeds.pl`; for `project`, the `sg.project` files of the repository and a lock; for `fmt`, the cases of `interpreter/tests/fmt` after their `sg.format` and a NUL byte, and the programs); `sg.dict` gives the fuzzer the
words and marks of the language.

An input that fails is made smaller with `cargo fuzz tmin` and becomes a test in
`interpreter/tests/cases` before it is fixed (choice 1321).

Every target, those of `compiled.sh` below too, runs in turn at night (choice 2682):

    fuzz/night.sh 28800              # the seconds for all of them, shared out evenly
    fuzz/night.sh 3600 fmt json      # only the targets named
    PART=2/4 fuzz/night.sh 2100      # the second of every four targets

Each run is stopped, with a line that says so, half an hour past its share, and the end says how many
inputs that fail each target holds and how many are new. libFuzzer's `slow-unit-` files are not
counted: a machine that stalls a while writes them for inputs that are not slow.

Each night GitHub runs a quarter of the targets, by the day of the year, for 35 minutes (choice 3760):
`PART=k/4 fuzz/night.sh 2100` of `main`, in the image of `Containerfile`, from a scheduled workflow of
a private repository of the organisation, not of this one: this repository is public, and so would be
the inputs that fail, and the logs that print them, before they are fixed. The corpus is kept there
from night to night, and what fails, with the logs of the night, is a file of that run for 30 days; it
fails the run, which GitHub tells by mail. That workflow runs `night.sh` as it is written here, with
`PART`, `JOBS`, `TMPDIR` for the logs, the image `localhost/sg-fuzz` and the volume `sg-fuzz-data`; a
change of those is made there too. A whole night, with the attack on `depot`, runs on a machine of a
person, by hand.

A change of a target, or of a harness of `compiled/` or the `seeds.sh` beside it, is fuzzed two
minutes before its merge (choice 3761), on a machine of a person:

    fuzz/run.sh fmt 120
    fuzz/compiled.sh json 120

## Fuzzing `std` compiled

`compiled/` holds, for each module inside `std` fuzzed so (choice 2679), a program `harness.sg` that
`export`s `sgFuzz(length)`, and a
`seeds.sh` that writes its first corpus. `sg` builds it as a library (`sg build --library`), a debug
build, whose overflow is a panic, with libFuzzer's counters and the address and undefined-behaviour
sanitizers added to its C flags; `driver.c` is libFuzzer's way into it and gives it the input, which
the program takes with a function of an `extern` block given `bytes.pointer()`. What guides the
fuzzer is the branches of the module's own C, and an input takes microseconds, where the targets
above check the program again in the interpreter for each input.

| Module | What it runs on each input |
|---------|----------------------------|
| `json` | any bytes by a `JsonReader` to their end or its first error, each token asked for what it lends, and, when they are a text, by `Json.parse` with the default depth and a depth of 4; a value read is written by `$"{value}"`, by `Json.encode` on one line, indented and with each option of writing, by `Json.encodeTo` and through a `JsonWriter` given the tokens of the text, and each reads back as the same value; it is written too among the fields of a type, in a list and under the keys of a map, to a text and to a stream, and read back; the two readers are held to each other, bytes that are not a text are never read to their end, and each number among the tokens is the `long` or the `double` that `long.parse` and `double.parse` make of its text; any bytes are read into a type too, by `Json.decodeBytes`, one with a field of every kind, maps, a union and itself inside, with three sets of options: a value read is written and reads back as the same text, the errors of a value have each a path and a place and are no more than `maxErrors`, a text is read as its bytes are, and the decoder passes over what the tokens take as one value and nothing else; the type holds a `JsonValue?`, a list and a map of `JsonValue` too, and is read with a limit of memory of twice the bytes and of none; a text is read into a `JsonValue` with as much memory as it has bytes and with four times as much, and gives the value or the error it gives without a limit, or `TooLarge` with that limit, which a type gets only with the limit the options or the length of the text set; any bytes are read as a stream too, given all at once, a byte at a read and a few at a read: `JsonValues<T>` gives the same values and the same errors the three ways, nothing after an error that is not of a value, and of bytes that start with `[` the items and the errors of the list `Json.decodeBytes` reads of the whole, and `Json.decodeFrom` gives what `Json.decodeBytes` does, or `TooLong` for a value longer than `maxBytes` and for no other, with a limit of the bytes between the spaces, of one less and of half of them (`TooLarge` with no `maxMemory` is not held to the other: a stream measures the memory by the bytes of the value); any bytes are read in place too (`Json.inPlace`), with each set of options, into the type with a field of every kind, and give the value or the error `Json.decodeBytes` gives of them; into a type that borrows its texts and bytes, held to its twin that owns them, value and error; and as a text and as bytes lent at the top |
| `encoding` | the bytes written in hex, Base64 (both alphabets) and percent, each read back as the same bytes; as a text, each decoder, what it reads written and read again, and a `decodeInto` that fails leaving the list as it was |
| `unicode` | each of the four normal forms: what is written is in that form and is written again as itself, a text in a form is written as itself, NFC of NFD is NFC and NFKC of NFKD is NFKC |
| `commandline` | a command line, a word a line, read by a declaration with a flag, an option, a word in its place, the words left and `--version`, and the help |
| `http` | through a stream in memory (choice 3007, in place of the connection on 127.0.0.1 of 2680): an `HttpConnection` reads the input after its first byte as the requests of a client, looks at the method, target, host, version and headers of each, reads its body as a stream, 4096, 1 or 7 bytes at a time, or leaves it to be let go of, and answers it, until the input ends or a write fails. The first byte chooses the default limits or limits small enough to be reached; how many bytes a read gives at most (all there is room for, 1, 7 or 64); the calls that wait on the thread or the async ones; the form of the first answer, each request after taking the next (a body of a known length, 17,000 bytes begun with their length and written as one part, a body in two parts begun without a length, and one begun with a length of 10 and ended after 4 bytes); and whether the writes fail as if the client had gone, at once or past 50 or 300 bytes |
| `http2` | the server of HTTP/2 of `HttpServer` (choices 3509 to 3518) through a stream in memory that `serveConnectionAsync` serves: the input after its first byte is what a client sends, the preface and its frames, until it ends, each read of the stream letting the tasks of the streams run first so that requests are answered; a connection ends, never with a panic, and what the server sends is whole frames, `SETTINGS` first, `SETTINGS`, `PING` and `GOAWAY` on stream 0, `HEADERS` and `DATA` on a stream a client opens and `RST_STREAM` on one that is not 0, a `PING` of 8 bytes and a `RST_STREAM` of 4. The first byte chooses the default limits or limits small enough to be reached (2 streams, windows of 64 KB and 16 bytes, heads of 1 KB); how many bytes a read gives at most (all there is room for, 1, 9 or 64); whether a body is read by 4096 bytes, by 1 byte, whole as a form or not at all; an answer of 20 bytes or of 100,000, past the client's first window; trailers after it; and HTTP/2 alone or HTTP/1.1 beside it, told apart by the first bytes. Its first corpus is made by `seeds.sh`: a GET, a POST of a form and a second stream, `SETTINGS` with values and `WINDOW_UPDATE`s and a `PING`, a head continued by `CONTINUATION`s then reset, streams opened and reset, and a body padded followed by trailers that HPACK cannot read, each after six first bytes, and requests of HTTP/1.1 |
| `http2client` | the client of HTTP/2 of `HttpClient` (choice 3517) through a stream in memory a connector gives for `http` spoken by prior knowledge: the input after its first byte is what a server sends, its frames, until it ends, each read of the stream letting the requests run first; requests are sent at once and each ends with its answer read or with an `HttpClientError`, never with a panic, and what the client sends is its preface and whole frames, `SETTINGS` first, `SETTINGS`, `PING` and `GOAWAY` on stream 0, `HEADERS`, `DATA` and `RST_STREAM` on a stream the client opens, a `PING` of 8 bytes and a `RST_STREAM` of 4; a connection made again, after a `GOAWAY` or a stream refused, is given the same input. The first byte chooses the default limits or limits small enough to be reached (heads of 1 KB, 8 headers, bodies of 4 KB); how many bytes a read gives at most (all there is room for, 1, 9 or 64); how many requests go at once (1, 2, 3 or 5: a `GET` read whole, a `POST` of a body read 5 bytes at a time, a `HEAD`, a `PUT` of a streamed body let go of unread); bodies asked for compressed; and whether the first request waits on the thread. Its first corpus is made by `seeds.sh`: answers of a length on the client's five streams, answers without a body, a head continued by `CONTINUATION`, the first stream refused, a `GOAWAY` above the first, 100 before 200, trailers, a body in gzip, and settings of one stream and a window of 16 bytes with a `PING` and windows opened |
| `httpclient` | the client of `std.http` (`HttpClientConnection`, choices 3410 to 3413) through a stream in memory: the connection sends requests and reads the input after its first byte as the remote's answers, looking at the status, reason, version and headers of each and reading its body whole, by parts of 5 bytes, or not at all (let go of before the next request), until a request is not sent, a call fails, or eight are sent; an `HttpClientError` is an answer, a panic a finding. The first byte chooses the default limits or limits small enough to be reached; how many bytes a read gives at most (all there is room for, 1, 7 or 64); the calls that wait on the thread or the async ones; the form of the first request (`GET`, `HEAD`, `POST` of a body, `PUT` of a body in chunks), each after taking the next; and whether the writes fail as if the remote had gone, at once or past 50 or 300 bytes |
| `form` | the forms and the parts of `HttpServer` (choices 3438 to 3443) through a stream in memory that `serveConnectionAsync` serves: the input after its first byte is the requests of a client, each read as a form of `application/x-www-form-urlencoded` (`/form`) or as `multipart/form-data`; the query and the cookies of each are read, the first value of a name the first of all of them, and `/rest` sets cookies and redirects with what its query says (choices 3713 to 3717), a redirect taken never leaving the site; a request ends read or refused, never with a panic; what is read holds to the limits (values, parts, the bytes of names and values, the text), and every name of a file made safe has at most 255 bytes, no `/`, `\` or `:`, no `.` first, and is taken by `Path.joinInside`. The first byte chooses the default limits or limits small enough to be reached; how many bytes a read gives at most (all there is room for, 1, 7 or 64); whether a part is read whole as text, by 1 byte, by 4096 bytes or not at all; and a body of 64 bytes at most or of 1 MB |
| `proxy` | the PROXY protocol of `HttpServer` (choices 3583, 3638 and 3646) through a stream in memory that `serveConnectionAsync` serves as a listener with `proxyProtocol`: the input after its first byte is a header of version 1 or 2 and the requests after it; a connection ends answered or closed, never with a panic, and the application sees both addresses or neither, each reading back as itself. The first byte chooses how many bytes a read gives at most (all there is room for, 1, 7 or 64), HTTP/1.1 alone or HTTP/2 beside it, and a link of the connection in front. Its first corpus is made by `seeds.sh`: headers of version 1 (TCP4, TCP6, `UNKNOWN`) and of version 2 (IPv4, IPv6, TLVs, `LOCAL`, `UNSPEC`), each before two requests |
| `front` | the links in front of `HttpApp` (choices 3807 to 3817) through a stream in memory that `serveConnectionAsync` serves as a listener with `proxyProtocol`, whose header names the address the connection comes from, a proxy of `10.0.0.0/8` or `2001:db8::/32` or not: the input after its first two bytes is that header and the requests after it, with their forwarded headers, through `useForwardedHeaders`, `useHostFiltering` and `usePathBase("/shop")`; a connection ends answered or closed, never with a panic, and what the endpoint sees holds to a reading of the harness written apart from the links: the scheme `http` or `https`, a proxy one of those named and the client it named reading back as itself, a host of the bytes RFC 3986 gives a host, and one the hosts take, the path base empty or segments, the path starting with `/`; and once the endpoint is found, through `useHsts`, `useHttpsRedirection`, `useSecurityHeaders` and `useNetworkFiltering`, HSTS over HTTPS alone, a redirect to a host of the request at its port with a path, no request over HTTP past the redirect and no client of a network refused at the endpoint. The first byte chooses the link of hosts; how many bytes a read gives at most (all there is room for, 1, 7 or 64); HTTP/2 beside HTTP/1.1; the forwarded host, the prefix, RFC 7239's `Forwarded` in place of `X-Forwarded-*`; and a limit of 3; the second byte the links once the endpoint is found, the log of requests with every option, routes of values (`/items/{id}`, `/files/{*path}`) and the probes of health, CORS and the protection against other sites (choices 3823 to 3826), whose answers let a page read them only for an origin the policy takes and whose protection lets through no request that changes something from another origin unless its origin is trusted or its route says so, with the link of authentication by a key of an API between them (slice 6), whose user a request has only when it sends one header of a key the store has, that key's user, and whose route that needs a user is reached only so, and the limits on rate (choices 3827 and 3828), a global policy of two requests an hour for each client, past which no client, as the harness puts it in a partition apart from the link, reaches an endpoint; and a route that takes bodies sent compressed (choice 3829), whose endpoint never reads past its limit of 1000 bytes; and the link of compression with a route of tags (choices 3831 and 3832), whose answer, whole, in parts of a length or in chunks, compressed or not, the conditions of a request turn to 304 or 412 without a panic, kept and given again by the cache of answers (choice 3833), its key holding `accept-language`; the steps of the start of `HttpApp.runAsync`, the links of `useDefaults` and the folders of `files`, are not taken by `serveConnectionAsync`, and come with the library of tests (choice 3822); a host taken is also the address the connection reached (3817), and the log writes to nowhere. Its first corpus is made by `seeds.sh`: requests of good and bad values of each header after headers from two proxies and from a client that is none, requests of the routes of values, the probes and headers of quotes and bytes of control, requests from origins taken and not with preflights, bodies in gzip and deflate, of two codings and one that opens past the limit, requests of the conditions of a tag and a date for the route of tags, asked again for the same key and for others, and requests of keys of an API taken, not known, two, empty and none, each after five first bytes and seven second ones |
| `url` | `Url`, `HttpHeaders` and `HttpMethod` of `std.http` (choices 3405 to 3409): the input as a text is read by `Url.parse`, never with a panic; an address read reads back as itself, and resolved from a base it is an address, itself when it is absolute; as a value it is put on an address by `segment`, `query` and a template, and the address reads back with the segment, the parameter and the fragment it had; as a header's name and value it is taken or refused, a value taken with no line break; as a method, a token or `null` |
| `routing` | the routes of `HttpApp` (choices 3098 to 3100, 3726 to 3729): the input is routes and requests, one on each line, served through a stream in memory that `serveConnectionAsync` serves; adding a route and answering a request never panic, and each answer agrees with a matcher of the harness written apart from the router: the route found takes the path, is of the method (`GET` for a `HEAD` with none of its own) and is more specific than every other of the method that takes it, and its values are what the segments hold; 405 and 204 come with an `allow` that names every method of the routes that take the path, and only when none of the method does; 308 only to the path whose slash at the end is added or taken away, the query kept, never off the site; a segment `.` or `..` is 400; the fallback only when nothing else holds. Which routes stand, a tie refused, is found by the harness too, by trying the paths that tell two templates apart; a template it does not read is added to an application that serves nothing. The first byte chooses whether the slash at the end is redirected |
| `endpoints` | the struct an endpoint of the shapes asks for, read from the route and the query (choices 3732 and 3733) and from a form (choice 3737): the input is targets, one on each line, each asked as `GET /s/<line>` of an application whose route `/s/{id}` gives a struct of eleven fields (whole numbers, a `byte`, a `double?`, a `bool`, an enum, a `char`, texts, a list) to its endpoint, and as `POST /p` with the form `id=<the path>&<the query>`, which gives the same struct as the body, each on a connection in memory that `serveConnectionAsync` serves; reading never panics, and agrees with a reading of the harness written apart from the decoder: the endpoint is called with what that reading found, or not called and given an `HttpError.Values`, or of the form an `HttpError.Form`, whose parameters are those the reading found wrong, a value not of its type, a field given twice that is not a list, one left out that has no default; a filter of the endpoints (choices 3750 to 3754) is lent what the endpoint is then called with, runs for no request whose values do not read, and is lent none of them once the endpoint has been called; each target is asked as `GET /l/<line>` too, of a group whose endpoint makes the link of the struct it is given to the route of `/s/{id}` with `app.routes.links()` (choices 3776 to 3780), and each link, asked for once all are served, gives that endpoint the same struct |
| `answers` | the answer of a file to a `range` and to an `if-none-match` (choices 3744 and 3745): the first byte of the input is the length of a file, which holds byte `i % 251` at `i`, and the rest is lines, each the value of a `range` of `GET /f`, or, after a `#`, of an `if-none-match`, asked on a connection in memory that `serveConnectionAsync` serves, whose route gives a `FileAnswer` of the file; answering never panics, and a filter of the answer holds its status, its length, its `content-range` and every byte of its body to a reading of the harness written apart from the server's: one range 206 with its bytes, one past the end or a last part of 0 bytes 416 with `bytes */length`, any other value, several ranges and an empty file the whole file; a list of tags that holds the file's own, weak or strong, or `*`, before a tag that does not read, 304 |
| `crypto` | any bytes read as the DER of a private key and of a public key, and as a text of PEM of each; what is refused is `CryptoError.Key` with a message, and what is read is written back by `toDer` and `toPem` and read again as the same key; the bytes, in a block of PEM written with their Base64 under `PRIVATE KEY`, `EC PRIVATE KEY` and `RSA PRIVATE KEY`, give the key or the refusal `fromDer` gives, and a public key `fromDer` gives is given by one of `PUBLIC KEY` and `RSA PUBLIC KEY` (choices 3347 to 3353, and 3371 for RSA). Its first corpus is the public keys of Wycheproof, the keys of RSA read and refused by `ok_rsa_keys_refused`, and the keys of `ok_key_files` and `ok_rsa` |
| `tls` | any bytes read as the DER of a certificate and as a block of PEM `CERTIFICATE`; what is refused is `CertificateError.Unreadable` with a message, and what is read gives back its bytes by `toDer` and `toPem`, its names, its times and its key; it is checked as a chain of itself under itself as the root, for its first name, a name it does not have and an address, at the start of its time, a second later and past its end; the input cut before each byte `0x30` is read as two certificates, the first checked under the second as its root (choices 3376 to 3378). Its first corpus is the certificates of `ok_limbo`, each alone and with the next, those of `ok_certificate` and those `ok_certificate_refused` refuses |
| `tlsclient` | any bytes given as a server's to a handshake of `TlsStream.connectAsync` over a stream of memory, in records cut at the places the first byte chooses (all at once, one byte, five, 300), with or without ALPN, to a name or an address, checked by a key of Ed25519 pinned; a handshake that ends is a failure of the target, since no server's key is known, and every other ends with a `TlsError` and nothing kept (choices 3379 to 3382). Its first corpus is made by `seeds.sh`: a server's hello with a share of X25519, a request to try again with P-256 and one with a cookie, an alert, a hello without the version of TLS 1.3, and the first flight of a server of TLS 1.2, which is in the clear: its hello, a certificate that holds the pinned key, its share signed and the end of its hellos. Past the server's hello of TLS 1.3, and past its share in TLS 1.2, whose signature the fuzzer cannot make, what follows is held by `ok_tls_client` and `ok_tls12_client`, and by BoGo |
| `tlsserver` | any bytes given as a client's to a handshake of `TlsStream.acceptAsync` over a stream of memory, in records cut at the places the first byte chooses (all at once, one byte, five, 300), with or without protocols of ALPN, with a certificate of P-256 alone or one of Ed25519 beside it; a handshake that ends is a failure of the target, since no client's key is known, and every other ends with a `TlsError` and nothing kept (choices 3496 to 3508). Its first corpus is made by `seeds.sh`: a client's hello with a share of X25519, one with a share of P-256, one with no share followed by a second hello, one that names a server, offers protocols and passes a value of GREASE, one with early data, one of TLS 1.2 by `supported_versions` alone, and an alert; and hellos of TLS 1.2 without `supported_versions` followed by a client's share and its change of cipher spec: one with the extended master secret, one that also names a server and offers protocols, one with the signal of safe renegotiation, one with the signal of a fallback. The server's flight is made and signed for each hello it takes; past it, what follows is held by `ok_tls_server` and `ok_tls12_server` |
| `compression` | `Decompression` and `Compression` of `std.compression` (choice 3494): the input after its first byte, given a piece at a time (or read through a `Decompressor` over a reader in memory), opens into what opening it all at once gives, the same bytes, or an error, `TooLarge` where the other says it; and, compressed a piece at a time with a flush after every third piece, opens back into itself. The first byte chooses the format (DEFLATE, zlib, gzip), the bytes of a piece (1, 7, 64 or all), the bytes a read asks for (1, 7, 64 or 4096), a limit of 4 KB or 1 MB, and the pieces by hand or the reader |

What counts as a finding: a panic of the program (the modules give a `Result`, never a panic, for
what they are given), a report of a sanitizer, a leak, more than 2 GB or more than 10 seconds.

    fuzz/compiled.sh json 3600      # json, encoding, unicode, commandline, http, http2, http2client, httpclient, form, proxy, front, url, routing, endpoints, answers, crypto, tls, tlsclient, tlsserver or compression, and how many seconds; JOBS=6 by default

It runs in the image of `Containerfile`, which has Clang with libFuzzer, builds `sg` in the volume
(`/data/target-sg`), and keeps the corpus and what is found in `/data/corpus/compiled-<module>`
and `/data/artifacts/compiled-<module>`. The program is linked with the built-ins of compiler-rt,
which the check of a product of two `long`s calls, and `lsan.supp` keeps LeakSanitizer from telling
of what the process that hands out the jobs keeps to its end, in libstdc++, which no program of SG
uses.

A run is killed ten minutes past the seconds asked. When a machine stalls, an input passes the 10
seconds without being slow, and the handler that reports it can hang in the lock of the allocator if
the alarm came inside `malloc`; the process that hands out the jobs waits for its merges, and would
wait for ever. A timeout is a finding when the input is slow again alone, with `./fuzz <input>` in
the image or the program built with `sg build`.

## Fuzzing for differences

`difference/` is a crate of its own, with no dependencies, on stable Rust (choices 1324 and
1361-1368). Its generator makes, from a seed, a program of SG that the checker takes, that ends and
whose only output is `print`; the same seed gives the same program on every machine. Each program
is run by the interpreter (the `sg` program, in a process of its own) and compiled as a debug build
under the address and undefined-behaviour sanitizers, and the two must print the same, a panic's
message and its code included; when it does not panic, its release build (`-O2`, under the
undefined-behaviour sanitizer) must print what the debug build printed.

    cargo run --release -- gen 42           # the program of a seed
    cargo run --release -- once 42          # runs it both ways and says what it found
    cargo run --release -- run out 600 4    # seeds one after another, 4 at once, for 600 seconds
    cargo run --release -- reduce 42 small.sg

`SG` names the `sg` program and `CC` the C compiler. In the container, without the network:

    fuzz/difference/run.sh 7200 6

builds `sg` and the generator in the image of the tests and keeps what it finds, with its seed, in
the volume `sg-fuzz-data` (`/data/difference/<date>/found`). A program the checker refuses is kept
in `rejected` and read: the generator wrote what it should not, or the checker is stricter than it
should be. Before it starts, the run builds a small C program with the sanitizers, so that a C
compiler without them stops it at once instead of making every program a finding.

What it writes (stages 1 and 2 of choice 1365): the integer types, `bool`, arithmetic, the bit
operators, conversions, comparisons, `if`, `?:`, `match`, `for` and `while`, functions, recursion, arrays,
consts (made of operators and casts, masked so that none overflows, since a const calls no function),
`print` with a format, `ICopyable` structs, enums and `match` on them, `T?` (with `??` and with `x is not null ? x : n`), lists, text,
functions that give a `Result`, and `select` (choice 1987), written so that what is printed does not hang on which of the arms ready
together runs, which is random in compiled code: two channels summed until both have ended, a value from the one arm that can go on,
an arm that sends, and a token cancelled while nothing can go on, the arms in any order; and waits nothing could end (a
receive, a send into a full channel, a `select`), whose panic of a deadlock must be the same in both, rarely since it ends the
program, and the same waits ended by the clock of a token (choice 2009).

With `--borrow` first (`BORROW=1` for `run.sh`), the programs borrow (stage 3, choice 1593,
`src/borrow.rs`): `read` and `ref` borrows of texts and lists kept in variables, in struct fields, in
lists and arrays of structs and in `IDisposable` values; given to functions as they are and lent again,
and a range of a list lent as `ref` beside a range that may be of the same list (1610), with ends that
are numbers or found when the program runs, in one call or in two variables (2011-2015);
taken out of what a call returns and beside a call that changes what they borrow in the parts of one
value; and the texts and lists they borrow from changed, replaced and moved, in `if`, `match`, `for`
over a range, a list or a `shared` list, and `while` whose condition changes a list, with `break` and
`continue`. These programs are not written to be right: while the checker refuses one, the statement
its first error names is taken away, so what is run keeps the borrows and changes nearest the rules.
Every text is long enough for the heap and every change frees what it replaced, so a borrow the
checker let live past a change reads freed memory, and the address sanitizer says so.

    cargo run --release -- --borrow once 42      # fitted, then run both ways
    cargo run --release -- --borrow gen 42       # the program as fitted (with SG), or as written

The first refusal of a program for anything but borrowing or a value never read is the generator's
mistake, kept in `rejected`. Moves of other values than lists, and tasks, come later.
