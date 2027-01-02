---
title: TLS
description: TlsStream, TlsClientOptions and TlsServerOptions, a client's connection of TLS 1.3 or 1.2 over any stream, the server checked by the system, by the roots a program trusts or by a key it pins, a server of TLS 1.3 or 1.2 with a certificate for each name, taken again when its files change, tickets by which a client comes back with no certificate checked again, and TlsError and TlsAlert.
sidebar_position: 11.9
---

# TLS

`TlsStream` speaks TLS 1.3, and TLS 1.2 with a server that speaks no newer, on the client's side over a stream that is open, a `TcpStream` as a rule, and the same on the server's side, TLS 1.2 for a client that speaks no newer ([below](#the-servers-side)). It
checks the server's certificates as the system does, or the way [`Roots`](./certificates.md) checks a chain, and the stream it gives
is an `IStream` itself. What is written goes out sealed, and what is read was opened and checked. It is in
`std.tls`, inside the module `std`, and written in SG over the hashes, ciphers and signatures of `std`.

| Signature | What it does |
|---|---|
| `async Result<TlsStream<S>, TlsError> TlsStream.connectAsync(S stream, read string host, read TlsClientOptions options, read CancellationToken token)` | Opens TLS over the stream to `host`, a name of DNS or an address, and checks the server as the options say; within 10 seconds when no token is given. A handshake that fails closes the stream and says why |
| `read string? tls.protocol()` | The protocol the server chose by ALPN, or `null` |
| `TlsVersion tls.version()` | The version spoken: `Tls13` or `Tls12` |
| `TlsCipher tls.cipher()` | The cipher the records are sealed with: `Aes128Gcm`, `Aes256Gcm` or `ChaCha20Poly1305` |
| `TlsGroup tls.group()` | The group the keys were agreed in: `X25519`, `P256` or `P384` |
| `Signature tls.signature()` | The algorithm of [`crypto`](./crypto.md) the server signed the handshake with, as `EcdsaP256Sha256` or `RsaPssSha256` |
| `read List<Certificate> tls.peerCertificates()` | The certificates the server sent, its own first, as it sent them |
| `bool tls.resumed()` | Whether the client [came back by a ticket](#coming-back-by-a-ticket), and no certificate was sent on this connection |
| `read TlsError? tls.error()` | Why the connection broke, once a read or a write gave `IoError.InvalidData` |
| `readBytesAsync`, `writeBytesAsync`, `writePiecesAsync`, `flushAsync`, `closeAsync` | Those of [`IStream`](./files.md#the-contracts-of-a-stream), and the same without `Async`, on the thread |
| `writeFromAsync` | Writes what a reader has, as [every writer does](./files.md#from-one-stream-to-another); a file is read and sealed on its way |
| `closeSendingAsync`, `closeSending` | Sends the `CloseNotify` of this side and closes the sending side of the stream under it; what the other side sends is still read, until its own `CloseNotify`, and a write after it is `ConnectionReset` |
| `StreamHalves split()` | Gives the connection up as [its two halves](#both-ways-at-once), so that one task reads while another writes |

The stream wrapped is any `IStream`, and is the `S` of `TlsStream<S>`: a `TcpStream`, a `UnixStream`, or a
stream a program wrote, as one that sends a message first and then the handshake on the same connection.

`TlsClientOptions` is built field by field:

| Field | What it says |
|---|---|
| `Roots? roots` | The roots the server's chain must lead to, its first certificate being for `host`, at this time; [`Roots.mozilla()`](./certificates.md#mozillas-roots) for those of the web, whatever the system |
| `PublicKey? pinnedKey` | The key the server's first certificate must hold. Alone, it is the whole check, with no time, name or path, for a server whose certificate cannot be checked otherwise; with `roots`, both are checked |
| `List<string> protocols` | The protocols offered by ALPN (RFC 7301), the one preferred first: `h2`, `http/1.1`. Each is 1 to 255 bytes |
| `TlsVersion lowest` | The oldest version spoken: `Tls12`, by default, or `Tls13` for TLS 1.3 alone. TLS 1.3 is chosen whenever the server speaks it |
| `bool tickets` | Whether the tickets a server gives are kept, and shown when the program [comes back to it](#coming-back-by-a-ticket): `true` by default |

Options with neither `roots` nor `pinnedKey`, as `TlsClientOptions {}`, have the server checked the way the
system checks one (see below). There is no option that takes any certificate: a test reaches a server of its
own by naming its certificate as the root.

### The system's check

With neither `roots` nor `pinnedKey`, the chain is checked by the system's roots, so a certificate the
browsers of that machine take is taken, and one its administrator added too:

- **macOS** checks it with `SecTrustEvaluateWithError`, as a server of TLS, with the system's roots, those
  added to its keychains, and what it knows of certificates revoked.
- **Windows** checks it with `CertGetCertificateChain`, for serving TLS, with the system's stores, revocation
  asked for each certificate but the root; an answer about revocation the system cannot get is passed over.
- **Linux** has no check of its own, so SG checks the chain, as `Roots.check` does, with the roots of the file
  `SSL_CERT_FILE` names, else the first of the files the distributions keep (`/etc/ssl/certs/ca-certificates.crt`,
  `/etc/pki/tls/certs/ca-bundle.crt` and the others Go looks for), and the folders of `SSL_CERT_DIR`, split
  by `:`, else `/etc/ssl/certs` when no file holds a root. They are read once and read again when a file
  changes. With no root found, the connection is `Io(IoError.NotFound)`, before anything is sent.

On every system the name is SG's to check, the same way as with `roots`. A refusal is a `CertificateError`:
`Expired`, `NoPathToRoot`, `Revoked` and the others the system gives a reason for, and
`RefusedBySystem(message)`, in the system's own words, for a reason SG has no name for. The check may wait for
the network (an intermediate the server did not send, revocation); it runs on a thread of input and output,
within the handshake's time.

`TlsVersion`, `TlsCipher` and `TlsGroup` are `open` enums, so a `match` on one ends in `_`; each writes its
name, as `Tls13`. `TlsError` is an `open` union too:

| Variant | What it says |
|---|---|
| `Io(IoError error)` | The stream failed; a token was cancelled or the handshake took 10 seconds (`Cancelled`); the options or the name cannot be used (`InvalidInput`); on Linux, the system has no roots (`NotFound`); the stream ended without the server's `CloseNotify` (`InvalidData`) |
| `AlertSent(TlsAlert alert)` | The server broke the protocol, and the client ended the connection with this alert |
| `AlertReceived(TlsAlert alert)` | The server ended the connection with this alert |
| `Certificate(CertificateError error)` | The server's certificate is refused, as `roots.check` or the system says; a pinned key it does not hold is `NoPathToRoot`; a key the certificate's key usage does not let sign is `NotForServers` |

`TlsAlert` is an `open` enum of the alerts of RFC 8446 by their names, `CloseNotify`, `UnexpectedMessage`,
`BadRecordMac`, `HandshakeFailure`, `BadCertificate`, `DecodeError`, `DecryptError`, `ProtocolVersion`,
`NoApplicationProtocol` and the others, with TLS 1.2's `NoRenegotiation`, their codes their numbers; a code
neither names is `Unknown`.

### Both ways at once

`split()` gives a connection of TLS up as an `IReadHalf*` and an `IWriteHalf*`, as [that of a
`TcpStream`](./network.md#both-ways-at-once) does; it is there when the stream under it can be split, as a
`TcpStream` and a `UnixStream` can. Closing the writing half sends the `CloseNotify` of this side and closes the
sending side of the stream under it, and the reading half still reads until the other side's. A client reads its reading half to the
end even when nothing is to come: closing it over bytes nobody read can cost it [the end of what it wrote](#the-end-of-a-connection).

The reading half sends nothing. What a read finds that the other side has to be told, an alert or the answer to a
request for a key update, the writing half sends before what it writes next, or as it closes. Once a read has given
`IoError.InvalidData`, a write gives it too. What the connection agreed on (`version()`, `protocol()`, `info()`) is
asked before `split()`, and `error()` is not there after it.

## Opening a connection

The program asks a server for its page and prints the first line of the answer. Given a name
(`sg example.sg example.com`), it reaches that server on the internet and has the system check it, as a client
of HTTP would. Without them it reaches a server of its own that answers in plain text, as one that does not speak TLS,
and the handshake ends there.

```sg
// The first line of the answer to `GET /` over HTTPS.
async Result<string, IoError> firstLine(string address, string host, read TlsClientOptions options) {
    var tcp = try await TcpStream.connectAsync(address)
    var tls = match await TlsStream.connectAsync(tcp, host, options) {
        Ok(opened) => opened
        Error(e) => return Ok($"refused: {e}".toString())
    }
    try await tls.writeBytesAsync($"GET / HTTP/1.1\r\nhost: {host}\r\nconnection: close\r\n\r\n".toString().asBytes())
    var answer = List<byte>()
    var buffer = byte[4096]
    while true {
        var n = try await tls.readBytesAsync(ref buffer)
        if n == 0 {
            break
        }
        answer.addAll(buffer[..n])
    }
    try await tls.closeAsync()
    var end = answer.indexOf("\r\n".asBytes()) ?? answer.length()
    return Ok((string.fromUtf8(answer[..end]) ?? "not text").clone())
}

// A server here that answers in plain text, as one that does not speak TLS: it reads the client's
// hello, answers, and waits for the client to go.
async Result<void, IoError> plainServer(TcpListener listener) {
    var conn = try await listener.acceptAsync()
    var buffer = byte[1024]
    _ = try await conn.readBytesAsync(ref buffer)
    try await conn.writeBytesAsync("HTTP/1.1 400 Bad Request\r\n\r\n".asBytes())
    while try await conn.readBytesAsync(ref buffer) > 0 {
    }
    return Ok()
}

async Result<void, IoError> main(List<string> args) {
    // `sg example.sg example.com` reaches a server of the internet, checked by the system.
    if args.length() == 1 {
        var options = TlsClientOptions { protocols = List<string> { "http/1.1" } }
        print(try await firstLine($"{args[0]}:443".toString(), args[0].clone(), options))
        return Ok()
    }
    // Without them, a server here that does not speak TLS.
    var listener = try TcpListener.bind("127.0.0.1:0")
    var address = $"127.0.0.1:{listener.port()}".toString()
    var server = plainServer(listener)
    var options = TlsClientOptions {}
    match PublicKey.ed25519(byte[32](1)) {
        Ok(key) => options.pinnedKey = key
        Error(e) => print(e)
    }
    print(try await firstLine(address, "localhost", options))
    try await server
    return Ok()
}
```

It prints:

```text
refused: this side sent the alert UnexpectedMessage
```

and, given `example.com`, `HTTP/1.1 200 OK`.
The options are made once and lent to each connection.

## What the client speaks

- **TLS 1.3 and TLS 1.2.** The hello offers both, unless `lowest` is `Tls13`; a server of TLS 1.3 that
  answers with 1.2 (its random says so, RFC 8446 section 4.1.3) is refused. Nothing older is ever spoken.
- **The suites of TLS 1.3** TLS_AES_128_GCM_SHA256, TLS_AES_256_GCM_SHA384 and TLS_CHACHA20_POLY1305_SHA256,
  AES first where the processor has its instructions, ChaCha20 first where it has not; the server chooses.
- **The suites of TLS 1.2** ECDHE with ECDSA or RSA and AES-128-GCM, AES-256-GCM or ChaCha20-Poly1305, six in
  all, in the same order, ECDSA before RSA. No exchange by RSA, no CBC, no SHA-1.
- **The key exchange** X25519, its share in the first hello, then P-256 and P-384 when the server asks for one.
- **The signatures** of a server, ECDSA over P-256 and P-384, Ed25519, and RSA-PSS; RSA with PKCS #1 v1.5 for
  the certificates alone in TLS 1.3, and for the handshake too in TLS 1.2, as TLS 1.2 allows. In TLS 1.2 a
  scheme of ECDSA names its hash alone, so SHA-256 goes with a key of P-384 as well (`EcdsaP384Sha256`).
- **What TLS 1.2 needs to be safe.** The extended master secret (RFC 7627) is required, and a server without
  it refused; the secure renegotiation of RFC 5746 is offered, and renegotiation itself never done: a server
  that asks for it once the connection is open is answered with the warning `NoRenegotiation`, and the
  connection goes on, four times at most with no text between.
- **SNI and ALPN.** The name reached goes in the hello, unless it is an address. A protocol the server chooses
  that was not offered ends the handshake.
- **Tickets** of TLS 1.3, kept and shown once each ([below](#coming-back-by-a-ticket)), and in TLS 1.2 none. No early
  data: nothing is sent before the server has answered.
- **Key updates.** The client takes the server's, and updates its own when asked and after 2^24 records
  under one key.
- **A certificate asked of the client.** The client has none to give, and says so with an empty one, as
  TLS 1.3 allows; the server then goes on or ends the connection.

## The limits

Nothing the server sends is read without a bound:

| What | Most |
|---|---|
| The handshake, when no token is given | 10 seconds |
| A message of the handshake | 64 KB |
| Certificates in a chain | 10 |
| A record | 16 KB of text, as TLS says |
| Records with nothing in them, in a row | 16 |
| Warnings of TLS 1.2, in a row | 4 |
| Requests of TLS 1.2 to renegotiate, with no text between | 4 |
| Key updates from the server | 32 for each gigabyte read |

A server past one is sent its alert, and the connection ends.

A connection that says nothing holds its keys and 2 KB to read into, so a program can keep many of them open. It has
room for a whole record, 16 KB, only while one comes or goes, and in a read that waits after a record longer than 2 KB.
A long write goes to the stream several records at once, 80 KB at most. No more than 64 connections of a program have
that much room at a time; the others, and those whose other side reads slowly, send one record after the other.
`writePieces` fills records across its pieces, so the head of an answer shares the first record of its body.

## The end of a connection

`closeAsync` sends this side's `CloseNotify`, for 5 seconds at most when the other side has stopped reading, and
closes the stream under it. A write the stream took only a part of ends what this side sends: a write after it is
`ConnectionReset`, and no `CloseNotify` follows it.

A client that only writes, one that sends its log for example, closes once its server has: over TLS 1.3, `closeAsync` and `close` of a client
that wrote and never asked for a read wait for the server to close too, for 2 seconds at most, and let go of what it
sends meanwhile. Most servers send [tickets](#coming-back-by-a-ticket) after the handshake, and a system resets a connection that is
closed over bytes nobody read: what was written last would not arrive, with `Ok` from the write and from the close. The wait is as
long as the server takes to read the rest and to close. When the server breaks the connection off in that time, the close gives
`IoError.ConnectionReset`, since some of it may not have been read. A connection that was read from, as each one of an
[`HttpClient`](./http.md#httpclient) is, closes at once, and so does a server's.

After the other side's `CloseNotify` a read gives 0 and a write
still goes out, until this side sends its own. A stream that ends without it gives `IoError.InvalidData`, with
`TlsError.Io(IoError.InvalidData)` from `error()`: what came may have been cut short by someone between, and a
client cannot tell. Some servers close that way after an answer (Google's front ends, as OpenSSL reports
too). A client of HTTP reads an answer by its length or its chunks, so it stops at the answer's end and never
reads to the close.

## The server's side

`TlsStream.acceptAsync` answers a client of TLS 1.3 or 1.2 over a stream a listener took, with a certificate the
options hold. The stream it gives is the same `TlsStream`, and a server of HTTP speaks over it when its listener
names `tls` ([HTTPS](./http.md#https)).

A handshake costs the server a signature, and the client's first message is mostly there by the time its
connection is taken. A task called without `await` runs beside the code that called it, so a loop that takes
connections and calls a task for each goes on taking them, while the handshakes are made side by side.

| Signature | What it does |
|---|---|
| `async Result<TlsStream<S>, TlsError> TlsStream.acceptAsync(S stream, read TlsServerOptions options, read CancellationToken token)` | Answers the client over the stream with the certificate for the name it asks for; within 10 seconds when no token is given. Options with no certificate and no source of them are `Io(InvalidInput)`. A handshake that fails closes the stream and says why |
| `read string? tls.serverName()` | The name the client asked for (SNI), in small letters, or `null` when it sent none; `null` on the client's side |
| `TlsInfo tls.info()` | What was agreed, kept apart from the stream: `version()`, `cipher()`, `protocol()`, `serverName()` and `resumed()` |
| `Result<TlsCertificate, TlsError> TlsCertificate.fromPemFiles(read string chainPath, read string keyPath)` | Reads a chain from the PEM file `chainPath`, the server's certificate first, and its key from `keyPath` (PKCS #8, SEC 1 or PKCS #1), and checks that the key is the first certificate's |
| `async Result<TlsCertificate, TlsError> TlsCertificate.fromPemFilesAsync(read string chainPath, read string keyPath, read CancellationToken token)` | The same, waiting on the loop and not the thread |
| `Result<TlsCertificate, TlsError> TlsCertificate.create(List<Certificate> chain, PrivateKey key)` | The same, from a chain and a key a program has |
| `Result<TlsCertificate, TlsError> TlsCertificate.signedBy(List<Certificate> chain, ISigner* signer)` | The same, for a key the program does not hold: [`signer`](./signatures.md#a-key-that-is-not-in-the-program) signs each handshake |
| `read List<Certificate> certificate.chain()` | The chain, its first certificate the server's |

`TlsInfo` is what a request of HTTPS reads of its connection:

| Signature | What it does |
|---|---|
| `TlsVersion info.version()` | The version spoken |
| `TlsCipher info.cipher()` | The cipher the records are sealed with |
| `read string? info.protocol()` | The protocol chosen by ALPN, or `null` |
| `read string? info.serverName()` | The name the client asked for, or `null` |
| `bool info.resumed()` | Whether the client [came back by a ticket](#coming-back-by-a-ticket) |

A key is of P-256, P-384, Ed25519 or RSA; any other, one that is not the first certificate's, or an empty chain is
`TlsError.Key`, and a file that is not there or not PEM is `Io` or `Certificate`, when the program starts and not at
its first client. On the server's side `peerCertificates()` is empty and `signature()` the scheme the server signed
with.

`TlsServerOptions` is built field by field:

| Field | What it says |
|---|---|
| `List<TlsCertificate> certificates` | The certificates the server answers with. The one for the name the client asks for: its exact name, then a wildcard or an address; a name none holds, or no name, gets the first. Among those for a name, the first whose key signs by a scheme the client offers |
| `ICertificateSource*? source` | Gives the certificate of a name as its client asks for it, before `certificates` is looked in: [files that are read again](#certificates-that-are-renewed), or [a type of the program's own](#a-certificate-as-its-name-is-asked-for); `null` by default |
| `List<string> protocols` | The protocols spoken by ALPN, the one preferred first. A client that offers some, none of them these, is refused with the alert `NoApplicationProtocol`; with none here, ALPN is passed over |
| `TlsVersion lowest` | The oldest version spoken: `Tls12`, by default, or `Tls13` for TLS 1.3 alone. TLS 1.3 is chosen whenever the client offers it |
| `bool tickets` | Whether clients of TLS 1.3 are given tickets to [come back by](#coming-back-by-a-ticket), and those they show are taken: `true` by default |
| `Secret? ticketSecret` | What the keys of the tickets are made from, the same on [every machine that answers for a name](#several-machines-with-one-name): 32 bytes or more. `null`, by default, for a key of this program's own |

The program answers each client with what it sends, in capitals. It is given the files of a certificate and its
key; without them it says so.

```sg nocheck
// Answers a client over TLS with the bytes it sends, in capitals, until it closes.
async Result<void, IoError> answer(TcpStream tcp, read TlsServerOptions options) {
    var tls = match await TlsStream.acceptAsync(tcp, options) {
        Ok(opened) => opened
        Error(e) => {
            print($"a handshake failed: {e}")
            return Ok()
        }
    }
    print($"{tls.version()}, the name {tls.serverName() ?? "none"}")
    var buffer = byte[4096]
    while true {
        var n = try await tls.readBytesAsync(ref buffer)
        if n == 0 {
            break
        }
        for i in 0..n {
            buffer[i] = buffer[i].toAsciiUpper()
        }
        try await tls.writeBytesAsync(buffer[..n])
    }
    try await tls.closeAsync()
    return Ok()
}

async Result<void, IoError> main(List<string> args) {
    if args.length() != 2 {
        print("sg example.sg chain.pem key.pem")
        return Ok()
    }
    var certificate = match await TlsCertificate.fromPemFilesAsync(args[0], args[1]) {
        Ok(loaded) => loaded
        Error(e) => {
            print($"the certificate: {e}")
            return Ok()
        }
    }
    var options = TlsServerOptions { certificates = List<TlsCertificate> { certificate } }
    var listener = try TcpListener.bind("127.0.0.1:8443")
    while true {
        var tcp = try await listener.acceptAsync()
        if (await answer(tcp, options)) is Error(e) {
            print($"the connection broke: {e}")
        }
    }
}
```

Run as `sg example.sg chain.pem key.pem`, with a certificate for `localhost`, `openssl s_client -connect
127.0.0.1:8443 -servername localhost` sent `hello` reads `HELLO`, and the server prints:

```text
Tls13, the name localhost
```

The options are made once and lent to each connection.

## Coming back by a ticket

A whole handshake costs the server a signature, and the client the check of a chain. In TLS 1.3 a server gives its
client tickets for the connections to come. A client that shows one is answered without a certificate, and both sides still
make new keys for the connection with the key exchange of every handshake. The client and the server here do so by themselves,
with each other and with those of others; `tls.resumed()` says whether a connection came back.

```sg nocheck
// The first connection checks the server's certificates, and the second comes back by a ticket.
for _ in 0..2 {
    var tcp = try await TcpStream.connectAsync("example.com:443")
    var tls = try await TlsStream.connectAsync(tcp, "example.com", options)
    try await tls.writeBytesAsync("HEAD / HTTP/1.1\r\nhost: example.com\r\nconnection: close\r\n\r\n".asBytes())
    var buffer = byte[4096]
    while try await tls.readBytesAsync(ref buffer) > 0 {
    }
    print($"{tls.version()}, back by a ticket: {tls.resumed()}")
    try await tls.closeAsync()
}
```

A ticket comes with what the server sends after the handshake: a client keeps those that come as it reads, or as one that only
wrote [waits for its server to close](#the-end-of-a-connection). An
[`HttpClient`](./http.md#httpclient) keeps those of the servers it reaches when it makes a new connection to one.

- **For a day at most.** A ticket is shown for no longer than the server says, a day at most, and never past the end of the server's
  certificate. However often a client comes back, it checks the server's certificates again once a day.
- **For one server, checked one way.** A ticket is shown to the name it was given for, over options that check that name by
  the same roots and the same `pinnedKey`. A server takes it only for the name and the certificate it was given for: once a certificate is
  renewed, each client checks the new one.
- **Once.** Each ticket is shown on one connection, so that nobody on the way can tell by it that two connections are one client's.
  The server that gave it can. With `tickets = false` a client keeps none and shows none, and no connection tells of another.
- **What is told of the server** on such a connection, `peerCertificates()` and `signature()`, is what the connection told that checked them.
- **What is kept.** The tickets of a program lie in its memory and nowhere else, those of 256 servers and eight for each at most; those of the
  server that gave none for the longest time go first. A server keeps nothing: what it has to know is in the ticket, sealed.

A ticket a server does not take, one too old or sealed by another key, costs the client nothing: the handshake goes on as a whole one.

### Several machines with one name

A server seals its tickets with a key it makes itself, anew each day, so a client has to come back to the same program, and one
that was started again takes none from before. Where several machines answer for one name, each is given the same
`ticketSecret`:

```sg nocheck
var secret = Environment.get("TICKET_SECRET") ?? panic("TICKET_SECRET is not set")
var options = TlsServerOptions { source = new files, ticketSecret = Secret(secret) }
```

It is 32 bytes at least, drawn at random, as `openssl rand -base64 32` writes them, and one that is shorter is
`InvalidInput` from `listen` and from `acceptAsync`. Every machine makes the key of the day from it by its own clock, and takes the tickets of the day before too, so nothing has to be
changed from day to day. Given another secret, the machines take none of the tickets from before, and the clients that show them make a whole handshake.

It is kept as the private key is. Whoever has it can answer in the server's place to a client that comes back; what was
sent on connections they only recorded stays closed to them.

### Certificates that are renewed

A certificate lasts some weeks, and the tool that renews it writes its files anew. `TlsCertificateFiles` reads them
again when they change, so the server goes on running:

```sg nocheck
var files = try await TlsCertificateFiles.openAsync("chain.pem", "key.pem")
try await files.addAsync("shop.pem", "shop.key")
var options = TlsServerOptions { source = new files }
```

| Signature | What it does |
|---|---|
| `async Result<TlsCertificateFiles, TlsError> TlsCertificateFiles.openAsync(read string chainPath, read string keyPath, read CancellationToken token)` | Reads a chain and its key and checks them, as `TlsCertificate.fromPemFilesAsync` does |
| `async Result<void, TlsError> files.addAsync(read string chainPath, read string keyPath, read CancellationToken token)` | Adds another chain and its key, for the names of its first certificate |
| `int files.lookEvery` | The least time between two looks at the files, in milliseconds: 60,000 by default. With 0 they are looked at for every client |

- **When.** The files are looked at as a client comes, once in `lookEvery` at most: when they were written, and their
  size. A link is followed, so a link that is given another file is a change too. New files are taken for that client
  and those after it, and connections that are open keep the certificate they began with.
- **Files that do not fit** are never served. A chain written before its key, a file that is gone or one that is
  not PEM leaves the certificate before it in its place, writes one line of the level `Error` in the
  [log](./log.md#categories) under `std.tls`, and is tried again at each look. A line of the level `Info` says that new
  files were taken.
- **Which.** The pair whose certificate holds the name the client asks for, then one whose wildcard or address stands
  for it, then the first, also for a client that names none. Every client gets one, so `certificates` is not looked
  in. Two pairs for one name, a key of ECDSA and one of RSA, are for `certificates`: a source gives a name one
  certificate.

A type of the program's own that gives some names another way can hold a `TlsCertificateFiles` and ask its
`certificateAsync` for the rest.

### A certificate as its name is asked for

An `ICertificateSource` finds a certificate while its client waits: in a table of a database with a name for each
customer, or from an authority at the first client of a name. The server asks it once in each handshake, with what
the client asks for:

| Signature | What it does |
|---|---|
| `async Result<shared TlsCertificate?, TlsError> source.certificateAsync(read this, read TlsHello hello, read CancellationToken token)` | The certificate for the client of `hello`. `null` for a name it has none for: the server looks in `certificates`, and with none there the client is refused with the alert `UnrecognizedName`. An error ends the handshake. `token` is cancelled when the time of the handshake is over |
| `string? hello.name` | The name the client asks for (SNI), in small letters, or `null` when it sent none |
| `bool hello.offers(read string protocol)` | Whether the client offers `protocol` by ALPN: `acme-tls/1`, by which an authority sees that a name is the server's, is one the server lists in `protocols` too |

It is one value for every client, lent `read`, so what it keeps between them is `locked`. This one reads the files of
a name the first time a client asks for it:

```sg nocheck
struct Kept {
    HashMap<string, shared TlsCertificate> certificates = HashMap<string, shared TlsCertificate>()
}

struct Customers : ICertificateSource {
    HashSet<string> names
    shared locked Kept kept

    public async Result<shared TlsCertificate?, TlsError> certificateAsync(read this, read TlsHello hello, read CancellationToken token) {
        var name = read hello.name
        if name is null || !this.names.contains(name) {
            return Ok(null)
        }
        lock this.kept as kept {
            var had = read kept.certificates.get(name)
            if had is not null {
                return Ok(share had)
            }
        }
        var chain = $"certificates/{name}.pem".toString()
        var key = $"certificates/{name}.key".toString()
        var made = new shared try await TlsCertificate.fromPemFilesAsync(chain, key, token)
        lock this.kept as kept {
            // Another client may have asked for the name meanwhile.
            if !kept.certificates.contains(name) {
                kept.certificates.add(name.clone(), share made)
            }
        }
        return Ok(made)
    }
}
```

Anybody can ask a server for any name: a source looks whether a name is one of its own before it opens a file, asks
a database or goes out to an authority for it.

What a source or a signer fails with is told to the server and not to the client, which hears `InternalError`:
`acceptAsync` gives `TlsError.Other` with its words, and an `HttpServer` writes them in the log.

### What the server speaks

- **TLS 1.3 and TLS 1.2.** TLS 1.3 whenever the client offers it. A client of TLS 1.2 is answered, unless
  `lowest` is `Tls13`, which sends it the alert `ProtocolVersion`, as it sends any older client. A client that
  says it fell back from a newer version is sent `InappropriateFallback`.
- **The suites** of TLS 1.3, the client's first that the server has. In TLS 1.2, ECDHE with ECDSA or RSA and
  AES-128-GCM, AES-256-GCM or ChaCha20-Poly1305, the client's first that the certificate's key fits, always with
  the extended master secret: a client that offers no such suite, or not the extended master secret, is sent
  `HandshakeFailure`.
- **The key exchange** X25519, then P-256, then P-384 among the shares the client sent; a client that sent none
  of them is asked to try again with one it named. In TLS 1.2, the first of them the client names.
- **The signatures** ECDSA over P-256 and P-384, Ed25519, and RSA-PSS for a key of RSA; in TLS 1.2 also RSA with
  PKCS #1 v1.5, the client's first scheme the key signs by, and a certificate of ECDSA only of a curve the client
  names. A client of TLS 1.2 that names no schemes would take SHA-1, and is sent `HandshakeFailure`.
- **The name** a client asks for is acknowledged, whatever certificate answers it.
- **No early data, no certificate asked of the client, no renegotiation.** A client that offers early
  data is sent the alert `UnsupportedExtension`, as Go's server does; a client of TLS 1.2 that asks to renegotiate
  is sent the warning `NoRenegotiation`, and the connection goes on; one that asks a fifth time with no text
  between is sent `UnexpectedMessage`.

The limits are the client's, the hello of the client whole within 64 KB.
