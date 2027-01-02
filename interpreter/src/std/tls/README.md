# tls

The module `std.tls`, inside the language's own module (see [`std`](../README.md)): TLS, built in four pieces on
the client's side ([choice 3372](../../../../design/decisions/2026-12-12.md#tls-the-client-and-certificates)). The first: certificates of X.509 (RFC 5280) read from PEM and DER, and SG's own check of a chain of them
against the roots a program names ([choices 3376 to 3378](../../../../design/decisions/2026-12-12.md#tls-the-client-and-certificates)).
The second: the client of TLS 1.3 (RFC 8446) and `TlsStream`, which wraps any stream and is one
([choices 3379 to 3382](../../../../design/decisions/2026-12-12.md#tls-the-client-of-tls-13)). The third: TLS 1.2
(RFC 5246) with ECDHE, an AEAD and the extended master secret alone, and what a program reads of a connection
([choices 3383 to 3387](../../../../design/decisions/2026-12-12.md#tls-the-client-of-tls-12-and-bogo)). The
fourth: the system's check, when a program names no roots and no key, and Mozilla's roots held in SG
([choices 3388 to 3391](../../../../design/decisions/2026-12-12.md#tls-the-systems-check-and-mozillas-roots)).
Then the server of TLS 1.3, which `HttpServer` speaks over as a listener of HTTPS
([choices 3496 to 3504](../../../../design/decisions/2026-12-15.md#tls-the-server-of-tls-13)), and of TLS 1.2
([choices 3505 to 3508](../../../../design/decisions/2026-12-15.md#tls-the-server-of-tls-12-and-bogo)).
A connection is split in two by `TlsStream.split()`, for a task that reads and one that writes
([choices 4336 to 4339](../../../../design/decisions/2026-12-25.md#a-connection-split-in-two)).
A client of TLS 1.3 that comes back shows a ticket in place of the whole handshake, on both sides
([choices 4711 to 4719](../../../../design/decisions/2027-01-02.md#a-client-comes-back-by-a-ticket)).
One that only wrote waits at its close until the server has closed
([choice 4725](../../../../design/decisions/2027-01-02.md#a-client-that-only-writes-loses-nothing)).

Types: `Certificate`, `CertificateError`, `Roots`, `TlsStream`, `TlsClientOptions`, `TlsServerOptions`,
`TlsCertificate`, `TlsCertificateFiles`, `ICertificateSource`, `TlsHello`, `TlsInfo`, `TlsVersion`, `TlsCipher`, `TlsGroup`, `TlsError`, `TlsAlert`. Every
function, with a program that runs: [Certificates](https://sg-lang.org/library/certificates) and
[TLS](https://sg-lang.org/library/tls) on the site.

## Naming its types

The types are seen from every file of a program, with no `require` line and no `use` line
(see [`std`](../README.md#naming-a-type)).

## The files

- `certificate.sg`: `Certificate` and `CertificateError`. A certificate is read by the reader of DER of
  [`std.internal`](../internal/README.md) and kept as its bytes, with the places in them of what is signed, the
  signature, the issuer, the subject and the key; what a check asks of it (its times as seconds since 1970, to
  the year 9999; whether it is a CA, the length of path it allows, whether its key may sign certificates, its
  uses, its alternative names, the constraints of names it puts below it, an extension marked critical it does
  not know) is read once, as it is read. Bytes that RFC 5280 or DER does not write are not read.
- `roots.sg`: `Roots` and the check. A path is built from the first certificate of a chain to a root by the names
  of issuers, byte for byte, roots tried first, a search of 100 certificates and a path of 8 at most; each
  certificate is held to its time, its uses and what it does not know, each CA to being one whose key signs
  certificates, to the length of path it allows and to the constraints of names it puts below it (250,000
  comparisons at most), and each signature to its issuer's key, ECDSA's hash with either curve. The name is checked
  against the alternative names alone, a wildcard standing for one label. `Roots.mozilla()` keeps its roots
  unread, as their bytes and subjects, and reads one only when a path reaches its subject.
- `mozilla.sg`: Mozilla's roots for the web as one text of PEM, written by `tools/mozilla_roots.py` from CCADB,
  never by hand; the roots Mozilla trusts only until a date or only for some names are left out, and named at its
  head.
- `system.sg`: the system's check, when a program names no roots and no key. On macOS and Windows,
  `System.trustAsync` (`src/trust.rs` in the interpreter, `src/runtime/trust.c` when built) hands the chain to
  `SecTrustEvaluateWithError` or `CertGetCertificateChain` on a thread of input and output, Security.framework and
  crypt32 taken by name the first time; the answer becomes a `CertificateError`, and the name is checked by SG.
  On Linux, the roots of `SSL_CERT_FILE` or the distribution's file and of `SSL_CERT_DIR` or `/etc/ssl/certs`,
  kept in a `static locked` value with each file's time and size, read again when one changes.

- `alert.sg`: `TlsAlert`, the alerts of RFC 8446 and TLS 1.2's `NoRenegotiation` by their codes, and `TlsError`.
- `records.sg`: the records and their keys. The hash of the handshake (SHA-256 and SHA-384 both, until the
  server's hello names its suite), the schedule of secrets by HKDF-Expand-Label, TLS 1.2's PRF, and a
  direction's protection: its key of AES-GCM or ChaCha20-Poly1305, its nonce made of the sequence number (and in
  TLS 1.2 the explicit nonce of GCM, RFC 5288), and the next secret of a key update. A record is sealed where it waits to be sent and opened where it was read, by
  the ciphers of [`std.internal`](../internal/README.md)
  ([choice 4425](../../../../design/decisions/2026-12-28.md#a-record-of-tls-in-one-place)); every secret is wiped where
  it ends.
- `client.sg`: a side of a connection without its stream, `TlsSide`, the client's and the server's: the records
  and what both read the same. The client without its stream. It writes its hello (X25519's share, P-256 or P-384 when the server
  asks again; TLS 1.2's suites and extensions unless `lowest` is `Tls13`), takes the bytes the stream read, and
  reads each record and each message of the handshake as it comes: the server's hello, which chooses the
  version, its extensions, its certificates, checked by `Roots.check`, the key pinned or the system (the client
  stops there, and the stream has the system check them), a key its key usage does not let sign refused, its signature (in
  TLS 1.2 over its share of ECDHE), its Finished, then its own Finished. After the handshake: application data,
  alerts (four warnings of TLS 1.2 in a row at most), tickets, given to `tickets.sg` to keep, key updates in TLS 1.3, a request to
  renegotiate answered with the warning `NoRenegotiation` in TLS 1.2. Every vector is read by `Wire`, which gives 0 past its end and remembers it; the
  limits (64 KB a message, 10 certificates, 16 empty records, key updates for each gigabyte) are its constants.
  What it is to send waits in room of its own until the stream has sent it. A side has 2 KB to read into while
  nothing of a record is here, room for a whole record once a part of one is or when the last one was longer than
  2 KB, and none once all that came is read (choice 4421), so a silent connection holds its keys and at most the room
  of the read that waits. Up to 64 rooms that are let go wait for the next record of any connection (`SpareRooms`). After the other side's `CloseNotify` a side
  reads nothing more, and writes on until it sends its own (RFC 8446, section 6.1).
- `server.sg`: `TlsServerOptions`, `ICertificateSource` and `TlsHello`, `TlsCertificate` and the server of TLS 1.3 and 1.2 without its stream. A
  certificate is a chain and its key, loaded once: the key checked against the first certificate, the chain
  written once as the server sends it. The client's hello is read whole (64 KB at most), each extension once and
  `pre_shared_key` last, and says the version: 1.3 when `supported_versions` offers it, else 1.2 (unless `lowest`
  is `Tls13`), a client that signals a fallback refused. A hello of 1.3 is held to RFC 8446: no compression, no
  early data, the groups, the shares and the signatures named; the suite, the group (X25519, then P-256, then
  P-384, asking the client to try again when it sent no share of one) and the certificate are chosen, the
  certificate by the name asked for (exact, then a wildcard or an address, then the first), and the protocol by
  the server's order of ALPN. The server's hello, its extensions, its certificates, its signature and its Finished
  go in one write; the client's Finished is checked in constant time. A hello of 1.2 is held to null compression,
  the extended master secret, an empty `renegotiation_info`, whole points, a group and `signature_algorithms`; the
  suite is the client's first that the certificate fits, a key of ECDSA of a curve among the client's groups. The
  server's hello (its random saying 1.3 was not taken), its certificates, its share of ECDHE signed and the end of
  its hellos go in one write; the client's share, its change of cipher spec and its Finished are read, then the
  server's change of cipher spec and Finished are sent. A request to renegotiate is answered with the warning
  `NoRenegotiation`. A client of 1.3 that shows a ticket good for the name and the certificate chosen has the certificate
  and the signature left out; the tickets a server gives go in the same write as the rest, the client's Finished
  computed before it comes. The handshake waits in two places: for the source of certificates, asked once by the name of the
  first hello (a second hello for another name is refused), and for the signer of the certificate, a `PrivateKey`
  or a type of the program's own.
- `tickets.sg`: the tickets of TLS 1.3 on both sides. The server's: the key of a day, its own or made from
  `ticketSecret`, that of the day before kept to read by; a ticket sealed under a key made from the day's and its own
  salt, so that no nonce is ever used twice under one key; its state, 75 bytes with a hash of 32 (what it was shown for, when, the suite and
  the secret), and the check of a binder in constant time. The client's: what came with a ticket, kept under the name of
  the server and what checks it, in a `static locked` value of 256 servers and eight tickets each, taken out as it is
  shown; the secrets are wiped as they leave.
- `files.sg`: `TlsCertificateFiles`, an `ICertificateSource` over pairs of files, each a chain and its key. A client
  that comes `lookEvery` after the last look or later compares each file's time and size with those it was last read
  at, on the loop, and reads what changed; the clients beside it go on with what there is. The time of the look is
  set before it, so one given up with its handshake holds up nothing. Files that do not fit leave the certificate
  before them, with one line in the log (`std.tls`).
- `stream.sg`: `TlsClientOptions` and `TlsStream<S>`, which moves the bytes between the stream and the client:
  the handshake within 10 seconds when no token is given, then `IStream`'s calls. It holds its side by address, so
  that the frame of a task that has a connection does not hold the 2 KB of its state at each step (choice 4421); `closeSending` sends the
  `CloseNotify` and reads on until the server's (choice 3463). `TlsStream.acceptAsync` answers a client over a
  stream a listener took, within the same 10 seconds; in a task called without `await` it is made beside
  the caller, as all of such a task is (choice 4547), so that the signature does not hold the loop that takes
  the connections; `info()` gives the `TlsInfo` an application reads of it. `closeAsync` and `close` of a client of
  TLS 1.3 that wrote and never asked for a read (`TlsSide.waitsToClose`) read on until the server closes, for 2 seconds at most
  (`hearOutAsync`, choice 4725), and keep the tickets that come. `HttpClient` marks its connections as read from
  (`side.asked`), so that none of them waits.

## How it is tested

- `tests/std/tls/ok_limbo`: x509-limbo's cases (C2SP, under the Apache licence 2.0) that `tools/limbo.py` keeps,
  675 of the 9,807; each that SG answers otherwise than limbo expects is listed with its reason in
  `tools/limbo.py`. `python3 tools/limbo.py --fetch --all limbo.json all.in` writes all of them, from the pinned
  commit, and the same program runs them: built with `sg build --release`, in about ten seconds, where the
  interpreter and a debug build take minutes.
- `tests/std/tls/ok_certificate`: each reason a chain is refused, met once, with certificates
  `certificates.sh` makes with OpenSSL.
- `tests/std/tls/ok_certificate_refused`: the ways a certificate is not written, made by `refused.py` from one
  that is.
- `tests/std/tls/ok_tls_client`: the client against a server of TLS 1.3 the test plays, written with the hashes,
  HKDF, ciphers and signatures of `std`: the handshake with each suite, asked again for P-256 or with a cookie,
  servers of P-256, RSA-2048 and Ed25519, and the server breaking the protocol in each place a client checks.
  Its certificates and keys are those `server.sh` makes.
- `tests/std/tls/ok_tls12_client`: the same for TLS 1.2, with a PRF of its own: each of the six suites, X25519,
  P-256 and P-384, servers of P-256, RSA (PKCS #1 v1.5 and PSS) and Ed25519, warnings, a request to renegotiate,
  and the server breaking the protocol in each place.
- `tests/std/tls/ok_tls_server`: the server against a client of TLS 1.3 the test plays, breaking the protocol
  in each place a server checks and each limit, and against the client of `std.tls`: each group, each suite,
  a request to try again, the certificate each name chooses, ALPN, and `TlsCertificate` refusing keys that do
  not fit. Its certificates are those `server.sh` and `names.sh` make.
- `tests/std/tls/ok_tls12_server`: the server against a client of TLS 1.2 the test plays, with a PRF of its own:
  each of the six suites, each group, certificates of P-256, P-384, RSA and Ed25519 chosen by the suites, the
  groups and the name, a request to renegotiate, and the client breaking the protocol in each place a server of
  1.2 checks. Its certificates are those of `ok_tls_server` and the one of P-384 that `p384.sh` makes.
- `tests/std/tls/ok_tls_sources`: a source of certificates and signers of the program's own against the client of
  `std`, which wait, refuse, fail and sleep past the time of the handshake; the two servers above meet them too.
- `tests/std/tls/ok_tls_certificate_files`: files that change under a server: a chain before its key, a file gone or
  not PEM, both written, pairs chosen by name, a change within `lookEvery`, and clients at once while they change.
- `tests/std/tls/ok_tls_tickets`: both sides of `std` against each other: who comes back and who does not, with each
  way a ticket is not good any more (another name, certificate, root, pinned key or secret, tickets off on either
  side), two connections at once, machines with one `ticketSecret`, and 257 servers.
- `tests/std/tls/ok_tls_tickets_raw`: each side against the other played by the test: tickets the test seals itself
  for the server, too old, from tomorrow, cut, of another layout or suite, six of them at once, binders that do not
  check; and for the client, servers that take a ticket it did not show, take it with another hash, or give tickets
  that are wrong, too long or for no time.
- `tests/std/tls/ok_tls_only_writes`: what a client does to the stream under it as it closes, call by call: one that
  only wrote, in an async function and on the thread, to a server that closes, does not close, resets, refuses a
  record or ends without a `CloseNotify`; and who does not wait: one that read, wrote nothing or had a write cut
  short, a server, and `HttpClient`. `ok_tls12_client` has the one of TLS 1.2, which does not wait, and
  `ok_tls_tickets_raw` the tickets one keeps that only wrote.
- `tests/std/tls/ok_tls_room`: the room a side reads into, seen by a stream of the test's own that gives what came in
  pieces, so that records are cut in their header and around the 2,048th byte, and long and short ones follow each
  other; what is written comes back the same.
  `silent_connections_of_tls_hold_no_room_for_a_record` of `tests/cli.rs` holds 400 silent connections to 32 MB.
- `tests/std/tls/ok_mozilla_roots`: `Roots.mozilla()` checking the chain of www.mozilla.org at a fixed time.
- `tools/https_live/run.sh`: `HttpClient` of `std.http` over this client, against Go's net/http on the machine.
- `tools/tls_server_live/run.sh`: the server, as the listener of HTTPS of `HttpServer`, interpreted and built,
  against Go's `crypto/tls` and net/http, OpenSSL's `s_client` and curl on the machine, in TLS 1.3 and 1.2; run on
  Linux each week by the workflow `tls`.
- `tools/tls_live/run.sh`: the client against servers of OpenSSL and Go on the machine, in TLS 1.3 and 1.2,
  interpreted and built, the system's roots too (on Linux `SSL_CERT_FILE` and `SSL_CERT_DIR`, read again when
  they change); run on Linux each week by the workflow `tls`, with all of x509-limbo, BoGo and
  `tools/mozilla_roots.py --check`. With `--system`, on macOS and Windows, the system's own check with the
  root of the test put in its trust, which the workflow runs on GitHub's macOS and Windows.
- `tools/bogo/run.sh`: BoGo, BoringSSL's tests of TLS, at a pinned commit, with `tools/bogo/shim.sg` as its
  shim, a client or a server as the test asks; `tools/bogo/config.json` names each test SG answers otherwise on purpose, with its reason.
- The fuzz targets `tls`, `tlsclient` and `tlsserver` ([`fuzz/README.md`](../../../../fuzz/README.md)).
