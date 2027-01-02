# TLS

*Part 12 of [the foundation](README.md). Written on 8 December 2026, before any of it is built. Nothing here is
decided until the part starts and this page is gone over together (choice
[3069](../../decisions/2026-12-07.md#the-tagline-and-the-foundation)); the proposals are numbered on this page, and
get the numbers of choices then. Choice [3066](../../decisions/2026-12-07.md#the-tagline-and-the-foundation) has
TLS written for HTTP. Its arithmetic is that of [`crypto.md`](crypto.md); the protocol, the certificates and every
check of what the other side sends are SG. Some were decided before the part started, on 8 December 2026, each
marked where it stands: TLS 1.2 kept beside 1.3 (proposal 1, choice 3120), how a server's certificate is checked
(proposals 12 to 14, choice 3119), and no checking turned off (proposal 15, choice 3121). The part started on 12
December 2026 with its client ([choices 3372 to 3378](../../decisions/2026-12-12.md#tls-the-client-and-certificates)):
four pieces, a module of its own, its errors, and certificates; the first piece, certificates and SG's own check,
is built, and the second, the client of TLS 1.3 and `TlsStream`
([choices 3379 to 3382](../../decisions/2026-12-12.md#tls-the-client-of-tls-13)), the same day. The server of TLS 1.3
and the listener of HTTPS were built on 15 December 2026 ([choices 3496 to 3504](../../decisions/2026-12-15.md#tls-the-server-of-tls-13)). Each is marked where
it stands.*

**On this page:** [What it is for](#what-it-is-for) · [Where SG stands](#where-sg-stands) ·
[How others do it](#how-others-do-it) · [What it speaks](#what-it-speaks) · [The stream](#the-stream) ·
[A server's certificates](#a-servers-certificates) · [Checking the other side](#checking-the-other-side) ·
[Resuming](#resuming) · [Limits](#limits) · [Errors](#errors) · [Not taken](#not-taken) ·
[What the language gains](#what-the-language-gains) · [What it costs](#what-it-costs-and-how-it-is-measured) ·
[The slices](#the-slices)

## What it is for

A server on the internet answers over HTTPS, or is not used: browsers mark plain HTTP, HTTP/2 is spoken by browsers
only over TLS, and HSTS of [part 8](http-middleware.md#in-front) needs it. A client of HTTP
([part 14](http-client.md)) reaches nearly every API over it, PostgreSQL
is reached over it outside one machine (through libpq's own TLS in [part 13](postgres.md)), and a service behind a mesh
proves who it is with a certificate of its own.

The aim: TLS 1.3 and 1.2 and nothing older; a stream that wraps any stream; a server that takes its certificates
from files and takes new ones without stopping; a client that checks the other side as the machine it runs on
would; no read of what the other side sends that is not bounded; an idle connection that holds its keys and no
buffer; and handshakes and bytes as fast as the fastest library of the rivals.

## Where SG stands

- No TLS. A program reaches HTTPS through a C library wrapped by a module (`examples/curl`). Certificates are read
  and checked against the roots a program names (`std.tls`, proposal 13).
- A listener's options of [part 5](http-server.md#listeners-and-transports) name the stream that wraps a
  connection, a type of its own and not a link, so that its methods stay calls of its type.
- `IoError.InvalidData` is what a wrapper gives for data that broke its rules
  ([interfaces](../interfaces.md#invalid-data)); the rich error of a wrapper waits for an interface of errors.
- [`crypto.md`](crypto.md) brings the ciphers, the key exchange, the signatures and the reader of DER.

## How others do it

| | Where it is written | Versions | Checking a server's certificate |
|---|---|---|---|
| rustls (Rust) | Rust, with the arithmetic of aws-lc-rs or ring | 1.3 and 1.2 | webpki with roots given; `rustls-platform-verifier` asks the system on macOS, Windows and Android |
| Go, `crypto/tls` | Go | 1.0 to 1.3, 1.2 the least by default | Go's own on Linux, with the roots of the system; the system's on macOS and Windows |
| .NET, `SslStream` (Kestrel) | The system's: SChannel, OpenSSL, Apple's | What the system speaks | The system's |
| OpenSSL (nginx) | C | 1.0 to 1.3 as built | OpenSSL's own, with roots in files |
| Zig | `std.crypto.tls`, a client only | | Its own, with the roots of the system |

SG takes rustls's ground (1.3 and 1.2, no renegotiation, no compression, nothing kept for old servers) and Go's and
rustls's way of checking a server: the system's own check where the system has one, SG's own with the system's
roots where it has not.

## What it speaks

1. **TLS 1.3 and TLS 1.2, nothing older** (RFC 8996 retired 1.0 and 1.1). *Decided before the part started ([choice
   3120](../../decisions/2026-12-08.md#the-check-of-a-certificate-and-tls-12)).* 1.3 is preferred; 1.2 is kept
   because clients and servers that speak nothing newer are still met, and a program may ask for 1.3 alone. 1.2 is
   spoken only with ECDHE and an AEAD (the suites of ECDSA and RSA with AES-GCM and ChaCha20-Poly1305), always with
   the extended master secret (RFC 7627), never renegotiated, never compressed.

2. **The key exchange:** X25519MLKEM768 first, then X25519, then P-256. **The ciphers:** AES-128-GCM, AES-256-GCM
   and ChaCha20-Poly1305, AES first when the server has the processor's AES instructions and the client puts AES
   first, else ChaCha20, as Go orders them. **The signatures:** ECDSA over P-256 and P-384, Ed25519,
   RSA-PSS, and RSA PKCS #1 v1.5 for certificates and 1.2. A program does not choose among them: the list is
   `std`'s, changed by its releases.

3. **ALPN and SNI.** A client always sends the name it reaches (SNI) and the protocols it speaks; a server chooses
   one of its own, `h2` and `http/1.1` from [part 15](http2.md) on, `postgresql` for a database
   reached with TLS from its first byte. A client that offers protocols the server speaks none of is refused, as
   RFC 7301 says.

4. **No early data (0-RTT):** a server never accepts it, a client never sends it. What is sent before the handshake
   ends can be sent again by anyone who saw it, and the gain is one trip, once.

## The stream

5. **`TlsStream` wraps any async stream,** a server's side or a client's, and is one:

   ```sg
   var tcp = try await TcpStream.connectAsync(address, token)
   var tls = try await TlsStream.connectAsync(tcp, "db.example.com", options, token)
   ```

   Wrapping a stream that is already open is how PostgreSQL asks for TLS (a message, then the handshake on the same
   socket) and how SMTP's `STARTTLS` does. A server's listener names its `TlsServerOptions`
   ([part 5](http-server.md#listeners-and-transports)), and every connection there is wrapped before the server
   reads its first byte.

   *Decided as the part started ([choice 3373](../../decisions/2026-12-12.md#tls-the-client-and-certificates)):* the
   types are in a module of their own, `std.tls`, and the stream is `TlsStream<S> where S : IStream`, generic as
   `HttpConnection<S>` is and an `IStream` itself; the protocol chosen by ALPN is `tls.protocol()`. Options that
   name no roots check by the system once proposal 12 is built.

   *Built with the second piece ([choices 3379 and 3381](../../decisions/2026-12-12.md#tls-the-client-of-tls-13)),
   the client's side:* `TlsClientOptions` names `roots`, a `pinnedKey`, or both, and the `protocols` of ALPN; until
   proposal 12 is built, options that name neither are refused before anything is sent. `tls.protocol()` is a
   `string?`. A ticket was passed over until [16](#resuming) was built, a key update is answered, and the records are each of 16 KB of text at most;
   proposals 6 to 8 come with the server.

   *Built with the server ([choices 3497 and 3501](../../decisions/2026-12-15.md#tls-the-server-of-tls-13)):* `TlsStream.acceptAsync(stream, options, token)`
   answers a client with the same type; `tls.serverName()` is the name the client asked for, and `tls.info()` a
   `TlsInfo` of what was agreed, which a request of HTTPS reads as `ctx.connection.tls()`. The listener of part 5
   takes `ListenOptions.tls`, and the handshake runs in the connection's own task, the time of the head counted after
   it.

6. **An idle connection holds its keys and no buffer.** A record is read into a block of the pool of
   [part 5](http-server.md#the-memory-of-a-connection) when its bytes come, and the block goes back when the record
   is read; only a record that came in part keeps it. An idle connection of TLS then holds its keys and the state of
   its records, a few hundred bytes, beside what part 5 aims at for an idle connection.

   *Built on 28 December 2026 ([choice 4421](../../decisions/2026-12-28.md#a-silent-connection-of-tls)) with 2 KB kept
   to read into, as a read of any stream needs a place: a side takes the room for a record when a part of one has
   come and lets it go when its text is read. A read that follows a record longer than 2 KB has the room of a whole
   one while it waits. The pool is one of TLS's own, of 64 rooms at most. Since 2 January 2027 what is sent may have the
   room of several records ([choice 4698](../../decisions/2027-01-02.md#records-of-tls-go-out-together)).*

7. **Records sized for latency:** the first records of a connection fit in one packet, so that a browser can read a
   page before its last byte comes, and they grow to 16 KB once 128 KB have gone, as Go sizes them; they fall back
   after a second of quiet, so that the next answer starts as fast.

   *Proposals 6 and 7 went to the tests of performance before the preview ([choice 3503](../../decisions/2026-12-15.md#tls-the-server-of-tls-13)); 6 is
   built, and records are of 16 KB until 7 is looked at.*

8. **The kernel's TLS on Linux.** After the handshake, the keys of AES-GCM and ChaCha20-Poly1305 may be handed to
   the kernel (`TCP_ULP` `tls`), which then seals what is written; a file is then sent by `sendfile` over HTTPS
   ([part 5, proposal 18](http-server.md#what-the-application-is-given)), with no copy into the program. Used where
   the kernel has it, and kept only if it is measured to pay; a key update or an alert is still the program's.

## A server's certificates

9. **From files, and taken again without stopping:** a chain and its key in PEM, named in the settings
   ([part 6](http-framework.md#settings)). When the files change (a certificate renewed every sixty days), the new
   ones are read, checked (the key matches, the chain is whole, the name is there) and taken for new handshakes;
   connections already open keep theirs. A pair that does not check is an error in the log and the old pair stays.

   *Built in part ([choice 3498](../../decisions/2026-12-15.md#tls-the-server-of-tls-13)):* `TlsCertificate.fromPemFiles(chain, key)`, its twin that waits
   `fromPemFilesAsync`, and `TlsCertificate.create(chain, key)` check that the key is that of the first certificate
   and that the chain reads, else a `TlsError`.

   *Taken again ([choices 4034 to 4036](../../decisions/2026-12-22.md#certificates-in-files-taken-again)):*
   `TlsCertificateFiles`, an `ICertificateSource` of `std`, looks at its files as a client comes, once a minute at most.
   What is checked is what `fromPemFiles` checks; that a name of the old certificate is in the new one is not.

10. **A certificate for each name:** the server chooses by SNI, an exact name before a wildcard; a name it has none
    for gets the default certificate when one is named, else the handshake ends. `ISigner` of
    [`crypto.md`](crypto.md#signatures-and-key-exchange) signs, so that a key may stay in a key service.

    *Built ([choice 3499](../../decisions/2026-12-15.md#tls-the-server-of-tls-13)):* the exact name, then a wildcard or an address; a name none holds, or no
    name, gets the first certificate of the list, as Go gives it, so no handshake ends for its name alone. Among
    the certificates for a name, the first whose key signs by a scheme the client offers.

    *The program's own ([choices 4030 to 4033](../../decisions/2026-12-22.md#a-certificate-and-a-key-from-elsewhere)):* an `ICertificateSource` in
    `TlsServerOptions.source` is asked for the certificate of a name as its client asks for it, before the list is
    looked in, and `TlsCertificate.signedBy(chain, signer)` takes a key held elsewhere. Both are waited for within the
    time of the handshake.

11. **Certificates of clients** (mutual TLS): asked for or required by a listener, checked against the roots the
    program names, never the system's. The certificate checked is given to the request as part of its connection,
    and an authentication scheme of [part 8](http-middleware.md#who-asks-and-may-they) takes it.

## Checking the other side

12. **A server's certificate is checked as the machine would check it.** *Decided before the part started ([choice
    3119](../../decisions/2026-12-08.md#the-check-of-a-certificate-and-tls-12)).* On macOS and Windows, the system
    checks the chain (`SecTrustEvaluateWithError`, `CertGetCertificateChain`), so that the roots an administrator
    added, the constraints the system puts on a root, and what the system knows of revoked certificates count, as Go
    and `rustls-platform-verifier` do. On Linux, SG's own check, with the roots in the system's file of certificates
    (each distribution's place, as Go looks for them), read once and read again when it changes. The name is checked
    by SG on every system, against the names of the certificate alone (never its common name), as RFC 9525 says.

    This leaves one answer on every system, knowingly. The roots a company adds (its own authority, or a proxy
    that reads its traffic, such as Zscaler's), what a management of devices sets, and what the system knows of
    revoked certificates reach a program only through the system's check. The cost: a certificate a Mac accepts
    can be refused on Linux.

    *Built with the fourth piece of the client ([choices 3388 to
    3391](../../decisions/2026-12-12.md#tls-the-systems-check-and-mozillas-roots)):* options with no roots and no key
    have the system check the chain, `System.trustAsync` on a thread of input and output, the system's reasons given
    as `CertificateError`, `Revoked` and `RefusedBySystem(message)` among them. On Linux the roots of `SSL_CERT_FILE`
    or the distribution's file, and of `SSL_CERT_DIR` or `/etc/ssl/certs`, read again when one changes; none found is
    `Io(IoError.NotFound)`.

13. **SG's own check,** on Linux and wherever a program names its roots. *Decided before the part started ([choice
    3119](../../decisions/2026-12-08.md#the-check-of-a-certificate-and-tls-12)).* The certificate is read by the
    reader of DER of [`crypto.md`](crypto.md#keys-in-files); a path to a root is built with a bound on the
    certificates tried and on its length (8), each certificate checked for its time, its use (`serverAuth`), the
    constraints of names and of the path, and a signature by an algorithm of proposal 2 (never SHA-1); RSA keys of
    2,048 bits or more.

    *Built with the first piece of the client ([choices 3376 to
    3378](../../decisions/2026-12-12.md#tls-the-client-and-certificates)):* `Certificate.fromPem(pem)` gives every
    certificate of a text, `Certificate.fromDer(der)` one, `Roots.fromPem(pem)` the roots, and `roots.check(chain,
    name, at)` the check; a certificate gives its key, its names, its two times and its bytes, and nothing else. A
    path is built by the names of issuers, roots first, with 100 certificates looked at and 8 in a path at most;
    each CA, a root too, is held to its time, its uses, its constraints and its key's use, and the constraints of
    names reach names of DNS and addresses, with 250,000 comparisons at most. Held to x509-limbo: its 9,807 cases
    answered as it expects but 39 not asked and 39 answered as Go and rustls answer them, each with its reason in
    `tools/limbo.py`.

14. **Roots a program names.** *Decided before the part started ([choice
    3119](../../decisions/2026-12-08.md#the-check-of-a-certificate-and-tls-12)).* A private CA (`sslrootcert` of
    PostgreSQL, a mesh) is given as a PEM file, and only it is trusted, by SG's check on every system.
    `Roots.mozilla()` gives Mozilla's set, built into the program, for a container that has no file of roots
    (`scratch`, distroless), as Rust's `webpki-roots`. *Built with the fourth piece ([choice
    3390](../../decisions/2026-12-12.md#tls-the-systems-check-and-mozillas-roots)):* the roots of CCADB with the bit
    for web sites, less those Mozilla trusts only until a date or for some names, written by
    `tools/mozilla_roots.py` and checked against CCADB each week.

15. **No checking turned off.** *Decided before the part started ([choice
    3121](../../decisions/2026-12-08.md#the-check-of-a-certificate-and-tls-12)).* There is no option that accepts
    any certificate: nothing like Go's `InsecureSkipVerify`, .NET's `DangerousAcceptAnyServerCertificateValidator`
    or curl's `-k`. A test reaches a server of its own by giving its certificate as the root; a program that must
    reach a server whose certificate cannot be checked names its key (`pinnedKey`), which is a check and not the
    lack of one.

## Resuming

16. **Tickets of TLS 1.3, sealed by the server:** a returning client skips the signature and the exchange of
    certificates. The key that seals tickets turns every day, the one before kept to read; the master of
    [several processes](http-server.md#several-processes) makes it and gives it to its workers, so a client that
    reaches another worker still resumes; several machines share one through the settings. A client keeps its
    tickets in the pool of its connections ([part 14](http-client.md#connections)), for each server.

    *Built on 2 January 2027 ([choices 4711 to 4719](../../decisions/2027-01-02.md#a-client-comes-back-by-a-ticket)), on both sides and by default:*
    `tickets` on the options of each side turns them off, and `tls.resumed()` says whether a connection came back by one.
    Several machines are given one `ticketSecret`, from which each makes the key of the day by its own clock, so that
    nobody has to turn it; the workers of one machine will take the same. A client keeps its tickets in `std.tls` and not
    in the pool of `HttpClient`, by the name of the server and by what checks it, so that a program that speaks another
    protocol over TLS comes back as well. The certificate is checked again a day after it was, however often a client comes back.

## Limits

17. **Nothing the other side sends is read without a bound:**

    | Limit | Default | Against |
    |---|---|---|
    | The handshake | 10 s, as Kestrel's | A client that opens and stays silent |
    | A message of the handshake | 64 KB | A chain of certificates without end |
    | Certificates in a chain | 10 | Work to check them |
    | Handshakes at once, for each worker | 4 × the processors | Signatures of RSA as a weapon: a server signs, a client only sends |
    | Records with nothing in them, in a row | 16, as Go's | A connection kept busy for nothing |
    | Requests to renegotiate, with no text between | 4 | An answer made for each, which is longer than the request |
    | Key updates | 32 for each gigabyte read | A peer that asks for nothing else |

    A handshake past its time or its limit ends with its alert, is counted for
    [`observability.md`](observability.md), and the listener's log names the reason, not the bytes.

    *Built on the client's side with the second piece
    ([3379 to 3382](../../decisions/2026-12-12.md#tls-the-client-of-tls-13)):* all but the handshakes at once,
    which are a server's; the time is 10 s when the token given cannot be cancelled.

    *Built on the server's side ([choices 3500 and 3501](../../decisions/2026-12-15.md#tls-the-server-of-tls-13)):* the same limits, the client's hello whole
    within 64 KB; a listener of HTTPS gives each handshake 10 s, cancelled with the connection. No limit of
    handshakes at once yet: it is measured before the preview.

## Errors

18. **`TlsError`:** the alert sent or received (its name from RFC 8446), and for a certificate, why it was refused
    (expired, not for this name, no path to a root, a constraint broken, a signature wrong). A stream of TLS gives
    `IoError.InvalidData` to a reader, as a wrapper does, and the connection's context holds the `TlsError`, until the
    rich error of a wrapper comes ([interfaces](../interfaces.md#invalid-data)).

    *Decided as the part started ([choices 3374 and
    3377](../../decisions/2026-12-12.md#tls-the-client-and-certificates)):* `connectAsync` gives `Result<TlsStream<S>,
    TlsError>`, and `TlsError` is an `open` union of `Io(IoError)`, `AlertSent(TlsAlert)`, `AlertReceived(TlsAlert)`
    and `Certificate(CertificateError)`; after the handshake, `tls.error()` gives it. `CertificateError` is an
    `open` union too, built with the first piece: `Unreadable(string)`, `Expired`, `NotYetValid`, `NotForName`,
    `NoPathToRoot`, `NotForServers`, `ConstraintBroken`, `BadSignature`, `AlgorithmRefused` and
    `UnknownCriticalExtension`. *Built with the second piece
    ([3380 and 3381](../../decisions/2026-12-12.md#tls-the-client-of-tls-13)):* `TlsAlert` is an `open enum` of
    RFC 8446's alerts and `Unknown`, and a stream that ends without `CloseNotify` is `Io(IoError.InvalidData)`.

## Not taken

- **SSL 3.0, TLS 1.0 and 1.1, renegotiation, compression,** suites without ECDHE or without AEAD, RSA's key
  exchange.
- **Turning the check of a certificate off:** proposal 15.
- **A check of the server's certificate by the program,** as Go's `VerifyPeerCertificate`: `roots` and `pinnedKey`
  serve what it is needed for ([choice
  4041](../../decisions/2026-12-22.md#no-check-of-a-certificate-by-the-program)).
- **OCSP and its stapling:** Let's Encrypt stopped answering OCSP in 2025, and browsers learn of revoked
  certificates in their own ways; the system's check counts what the system knows.
- **Encrypted Client Hello:** few servers offer it yet; waits for a program that asks.
- **Getting certificates from an ACME authority** (Caddy's, Go's `autocert`): a tool beside the program renews the
  files, and proposal 9 takes them ([built](../../decisions/2026-12-22.md#certificates-in-files-taken-again)); a package may get them as clients ask, by an `ICertificateSource`
  ([choice 4030](../../decisions/2026-12-22.md#a-certificate-and-a-key-from-elsewhere)).
- **Compressed certificates** (RFC 8879): after [part 16](compression.md), measured.
- **QUIC and HTTP/3.**

## What the language gains

Nothing. The protocol and the check are code of `std`; the calls to the system's check on macOS and Windows, and to
the kernel's TLS on Linux, are calls of C that only `std` makes, as its other calls of the system are.

## What it costs, and how it is measured

- **Handshakes a second** on one core and on eight, full (a certificate of ECDSA over P-256, and one of RSA-2048)
  and resumed; **bytes a second** through records of 16 KB; **the memory of an idle connection of TLS**; against Go's
  `crypto/tls`, rustls with aws-lc-rs, nginx with OpenSSL, and Kestrel on Linux.
- **The cost of HTTPS to the server of part 5:** the answers a second of the same case over HTTP and over HTTPS on
  kept connections, which should differ by the sealing alone.
- **Interop and correctness:** BoringSSL's test suite of TLS (BoGo), which rustls and Go run, and tlsfuzzer; the
  readers of records, of the handshake and of certificates fuzzed; the limits of proposal 17 each tested by a peer
  that breaks it.

## The slices

*Before the preview ([choices 3304 and 3305](../../decisions/2026-12-11.md#what-is-built-before-the-preview)): slices 1, 3 and 4 on the client's side first, then, once the server of [part 5](http-server.md) stands, slice 2 and the server's side of slice 3. Slices 5 and 6 come after it.*

*The client's side in four pieces, in order ([choice 3372](../../decisions/2026-12-12.md#tls-the-client-and-certificates)):
(a) certificates and SG's check with given roots, held to x509-limbo, built on 12 December 2026; (b) the client of TLS
1.3 and `TlsStream`, held to a server the test plays and to servers of OpenSSL and Go (each week on Linux in CI, with
the whole of x509-limbo), built the same day; (c) TLS 1.2 and BoGo, on
Linux in CI ([choice 3375](../../decisions/2026-12-12.md#tls-the-client-and-certificates)), with ECDH over P-384 and
what a program reads of a connection, built the same day
([choices 3383 to 3387](../../decisions/2026-12-12.md#tls-the-client-of-tls-12-and-bogo)); (d) the system's check,
the roots of Linux and `Roots.mozilla()`, with the test's root in the system's trust on GitHub's macOS and Windows
each week, built the same day ([choices 3388 to 3391](../../decisions/2026-12-12.md#tls-the-systems-check-and-mozillas-roots)).*

*The server's side in two pull requests ([choice 3496](../../decisions/2026-12-15.md#tls-the-server-of-tls-13)): slice 2, the server of TLS 1.3 and the
listener of HTTPS, held to a client the test plays, to the client of `std`, and each week to Go, `openssl s_client`
and curl, built on 15 December 2026; then the server's side of TLS 1.2 and BoGo as a server, built the same day
([choices 3505 to 3508](../../decisions/2026-12-15.md#tls-the-server-of-tls-12-and-bogo)). Slices 2 and 3 are
built on both sides.*

1. **The client of TLS 1.3,** SG's check with given roots, against servers of OpenSSL and Go.
2. **The server of TLS 1.3,** certificates from files, SNI, ALPN, the limits; the listener of part 5 speaks HTTPS.
3. **TLS 1.2** on both sides.
4. **The system's check** on macOS and Windows, the roots of Linux, `Roots.mozilla()`.
5. **Resuming,** certificates taken again without stopping, certificates of clients.
6. **The kernel's TLS** on Linux, measured.

Each slice is tested interpreted and compiled, under the sanitizers, on the three systems; each is measured before
and after, the two taken in turns.
