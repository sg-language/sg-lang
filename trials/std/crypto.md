# std: cryptography and TLS

The modules of `std` that keep a secret and that speak with a stranger, each alone, in SG, Go and Rust: `crypto`, with its keys and its chains of
certificates (choices 4042, 4333), and `tls` (choices 4042, 4334). [Two programs](#two-programs) have them at once with what stands beside them: `identity`, with JSON and Base64 (choice 4335), and `tunnel`, with the network (choice 4350).
The modules of [text and data](README.md), those of [bytes](bytes.md) and those of [the system](system.md) have pages of their own, and how anything here is measured is in
[How it is measured](../../benchmarks/method.md).

## Why these

- **Nearly everything that goes over a network is under TLS**, and a service pays for it twice: once for each connection, in signatures and agreements, and once for each byte, in a cipher. The two have nothing to do with one another, so
  each stands here for itself.
- **Few programs call a cipher or a signature themselves, and those that do call the same few**: a token signed and checked, a file sealed, a key read from a file. These are the calls here.
- **The parts are measured, and then the whole.** A handshake is an agreement, a signature, two checks of a chain and some hashes. Whoever sees it slow can find here which of them it is.
- **Only what stands today**: TLS 1.3 with AES-GCM or ChaCha20-Poly1305, X25519 and the curves of NIST, Ed25519, ECDSA and RSA. What is old is spoken by `std` where a stranger needs it, and is not what anybody waits for.
- **What goes wrong is part of the work.** A port that is open to the world is spoken to by programs that want something else, all day long, and a server that is slow to turn them away is slow for the others.
- They are in [`measure.py`](../measure.py), `std/crypto`, `std/tls`, `std/identity` and `std/tunnel`, with their inputs.

**What had been seen before.** Twelve of the first inputs of `crypto` and six of those of `tls` were run in all three languages on 22 December 2026, and SG was behind in most of them. What was seen of the case of 1,000 connections then is of no use: the first of them had done all their rounds before the last was open,
and no more than sixty were ever open at once. Those of P-384, `keys` and `chain`, those of `streams`, `idle`
and `refused`, and the two programs are new, and nothing of them had been measured but how long SG takes, by which their sizes were chosen. **The second inputs** are not run while SG is mended (choice 4057). Two of `tls` were, on the Mac: `idle` after 1 MB, which led to a mend, and a shorter form of the echo of 100 KB, which led to none. So `idle` has a second one more, written after that mend and not run before the last measurement (choice 4421).

## crypto

`Aes128Gcm`, `Aes256Gcm`, `ChaCha20Poly1305`, `KeyAgreement`, `PrivateKey` and `PublicKey` of `std.crypto`, `Certificate` and `Roots` of `std.tls`; `crypto/*` of Go's library, with `x/crypto` for ChaCha20-Poly1305; in Rust `ring` and `aws-lc-rs`, with `rustls-webpki` for the chains.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `aead`, AES-128 | Bytes sealed, and opened again | The cipher nearly every connection of today has | 4 GB in pieces of 16 KB, a record of TLS | Pieces of 1,400 bytes, a packet of a network, as QUIC and a VPN seal them: no whole number of the cipher's blocks, and its beginning and its end come more often |
| `aead`, AES-256 | The same with the longer key | What rules of banks and of states ask for, and what a file is sealed with | 4 GB in pieces of 16 KB | Pieces of 1,400 bytes |
| `aead`, ChaCha20 | The same with the cipher that needs nothing of the processor | Telephones and small machines, which have no instructions for AES | 512 MB in pieces of 16 KB | Pieces of 1,400 bytes |
| `aead`, small | Little texts sealed one by one | A message of a chat, a cookie, a field of a database: the call and what it makes ready are left | 256 MB in pieces of 64 bytes, by AES-128 | Pieces of 100 bytes, by ChaCha20 |
| `agree`, X25519 | Two keys made, and the secret both sides come to | Once in each connection of today, on either side | 10,000 | P-384, 500: the curve large companies ask for, and one few libraries have been tuned for |
| `agree`, P-256 | The same over the older curve | What an older server and a machine of a bank choose | 2,000 | None of its own: P-384 is the second of both |
| `sign`, Ed25519 | A message signed | A key of SSH, a package, a commit | 64 bytes, 50,000 times | 1,000 bytes: the message is hashed twice |
| `sign`, P-256 | The same by ECDSA | What the server does once in each handshake, and what a token is signed with | 64 bytes, 10,000 times | 1,000 bytes |
| `sign`, P-384 **new** | The same over the larger curve | An authority that signs certificates | 64 bytes, 2,000 times | 1,000 bytes |
| `sign`, RSA | The same by RSA | The certificates and tokens of what is older, which is most of what there is | A key of 2,048 bits, PSS, 1,000 times | A key of 4,096 bits and PKCS #1 v1.5: the numbers are twice as long, and the padding is the one of JWT's `RS256` |
| `verify`, Ed25519, P-256, P-384 **new**, RSA | A signature checked | What a client does with each server, a service with each token, and an installer with each package | As they were signed | As they were signed |
| `keys` **new** | A private key read from the text of its file, and its public key written | A service that is started, a tool that is run once for each deployment, a store with a key for each customer | A key of P-256, 5,000 times | RSA in the newer and the older form, Ed25519 and P-384 in turn: a key of RSA is looked at before it is used |
| `chain` **new** | The certificates a server sent, held to a name, to the time and to the roots | What a client does before it says a word: a request to a service costs this, whatever is asked | Chains as most sites have them, P-256 under P-384, held to 140 roots, as many as a system trusts | Chains of RSA, two between the server's and the root, for a hundred names; one of ten that ask wants a name that is not there, and one is shown a root nobody trusts |

The keys and the certificates are made by `openssl` the first time they are needed ([`make_keys`](../measure.py)), and are the same for the three languages. A message has its number in its first bytes, so that no two are the same.

**The builds.** Go has one. Rust has two, `ring` and [`aws-lc-rs`](https://github.com/aws/aws-lc-rs), each once more [tuned](../../benchmarks/method.md): both have the same calls, both are what `rustls` is used with, and the better of the two counts.

**Whom it favours, and what to know.**

- **It favours Go and Rust, on purpose of SG's.** Theirs is assembly written by hand for each processor: Go's own, and in Rust that of BoringSSL and of AWS. SG's is code that was proven to be right, but for long texts of AES-GCM on newer processors of x86-64, which BoringSSL's does here too: for P-256, P-384, RSA, Ed25519 and X25519, and on ARM64 for AES-GCM, machine code, `s2n-bignum`, of whose files for P-256, Ed25519 and X25519 AWS's library has the same, and
  for the rest C, `HACL*`, whose wide registers a small file of `std`'s own makes on ARM64 for ChaCha20-Poly1305, with SG code over it where there is none ([why](../../design/directions/foundation/crypto.md)). What that costs is what stands here.
- **A signature of RSA is held to its message before it is given** in SG, in Go and in both crates, since one that was made wrong gives the key away.
- **The signatures of ECDSA and of PSS differ from run to run**, so what is held to be the same is their number, and that the last is good and one of another message is not.
- **`keys` ends in the public key as DER in all three.** `ring` gives the bytes of the key alone, and its program puts before them what says which kind they are, a few bytes that are the same for each kind. `aws-lc-rs` has a call for it.
- **`keys` favours nobody who does not look.** SG and Go hold a key of RSA to what it must be. The crates do so too, and `ring` takes none below 2,048 bits.
- **The roots are read once, and before the time that counts**: a program trusts the same ones as long as it runs. `chain` reads the certificates that were sent each time, as a connection does.
- **SG and Go read each certificate whole**, its names and its dates too, which a program may ask for. `rustls-webpki` reads what the check needs, where it lies.

**Left out:** the hash of a password (Argon2id, bcrypt), which `std` does not have yet; HKDF, which is a few rounds of HMAC, measured in [the bytes](bytes.md); a file sealed as a whole, which is `aead` and the reading of
[`backup`](bytes.md); and the agreements that hold against a quantum computer (ML-KEM), which Go and `rustls` have and SG has not.

## tls

`TlsStream` of `std.tls`; `crypto/tls` in Go; `rustls` with `tokio` in Rust. The server and its clients are one program, over the loopback, and speak TLS 1.3 with AES-128-GCM and X25519, which each run says at its end.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `handshakes`, one client | Connections opened, one after another, a byte each way, and closed | How long a client waits before it can ask | 1,500 | 1,000 with a certificate of RSA: the server's signature is what is left |
| `handshakes`, many | The same by many clients at once | How many visitors a server can take in a second, which its cores decide | 4,000 by 16 clients | 2,500 by 64 clients, with a certificate of RSA |
| `echo`, small | A message there and back on a connection that stays | A call of a service, a query, a chat | 64 bytes, 8 connections | 1 byte: a record has 22 bytes around it, and the calls are all there is |
| `echo`, large | The same with a page | The answer of most services | 16 KB, a record filled, 8 connections | 100 KB, seven records that must be put together again |
| `connections` | The same on many connections in turn | A server of a site: many are open, and few speak | 1,000, with 64 bytes. **The memory is worth a look** | 4,000 |
| `stream` | Bytes sent one way | A file, a film, a backup | 2 GB in pieces of 16 KB | 1 GB in pieces of 1,000 bytes, as a program writes that puts nothing before the connection |
| `streams` **new** | The same on several connections at once | A server that sends many files, and a cipher on every core | 512 MB on each of 8 connections | 64 MB on each of 64, in pieces of 64 KB |
| `idle` **new** | Connections opened that then say nothing, all of them open at once | A browser holds its connection for minutes after a page. **It is here for its memory**: what a connection keeps that does nothing | 5,000, each after one byte | 1,000, each after 1 MB: whether what was made for the bytes is given back. And 2,000, each after it asked with 8 KB and was answered with 64 bytes: the server then waits in a read after long records, as one does after an upload |
| `refused` **new** | Connections that come to nothing | What a port gets that is open to the world | 10,000 requests of HTTP with no TLS, as a wrong address and a scanner send them | 5,000 clients that speak none of the server's protocols (ALPN): a hello is read whole, and answered with an alert |

**The builds.** Go has one. Rust has one, `rustls` with `aws-lc-rs`, which it comes with, and the same [tuned](../../benchmarks/method.md). Both count.

**Whom it favours, and what to know.**

- **Both sides are measured at once**, the client's and the server's, in one program of the same language. A server alone, with one client for all languages, is among [the servers](../server).
- **It favours SG that nobody resumes.** A client that comes back to a server of Go or of `rustls` shows a ticket, and saves the signature and the chain. `std.tls` has none yet, so a visitor who comes back pays for a whole handshake. Here it is
  turned off in the other two, with the tickets themselves, so that all three do the same work. Whoever has many short connections from the same clients should know it.
- **It favours SG, too, that the agreement is X25519 alone.** Go and `rustls` would by themselves add ML-KEM to it, which holds against a quantum computer and costs more bytes and some time.
- **The server closes first**, so that the ports of the clients are free again. The clients of `refused` are turned away by the server for the same reason: one that broke off by itself would leave its port waiting, and a system has only
  so many.
- **5,000 connections are 10,000 open files here**, since both sides are one program, and many a system allows 1,024. Go raises that by itself; `measure.py` raises it for the others.
- **The connections of `echo` and `connections` are all open before the first of them says a word**, opened by sixteen tasks at once.
- **`idle` gives back its own buffer** before a connection is silent, in all three. What is measured is what the library keeps, together with what a waiting task or goroutine does.

**Left out:** the difference between HTTPS and HTTP, which belongs to the server of HTTP; TLS 1.2, which SG speaks only with a stranger who has nothing newer, so that no run of SG with itself can show it; the certificate of a client, which
`std.tls` does not ask for; and a source of certificates (`ICertificateSource`), which is asked once in a handshake.

## Two programs

### identity

`identity` is what a service of identities does, on one thread and with no network: it writes the claims of an account as JSON, signs them as a token (JWT), and holds each token that comes back to its key, its signature, its time and whom it is for. A
token is made once and comes back with each request, so each is checked many times.

| | First input | Second input, and why |
|---|---|---|
| `identity` **new** | 500 tokens signed by ES256 with two keys in turn, each checked 10 times, all of them good | 500 signed by RS256, with up to 60 roles, each checked 20 times. One in four is not good: its signature was changed, its time is over, its key is one nobody holds, or it is for another service |

| Module | What `identity` asks of it |
|---|---|
| `crypto` | Four keys read, a signature for each token, a check for each that comes back |
| `json` | The header and the claims written, and read back into a type |
| `encoding` | Base64 of URLs, three times for each token, both ways |
| `time` | The clock, for each token and each check |

**The builds.** Go has [`golang-jwt`](https://github.com/golang-jwt/jwt) and Rust [`jsonwebtoken`](https://github.com/Keats/jsonwebtoken) with `aws-lc-rs`, once more tuned: the packages most programs take. All of them count.

**Whom it favours, and what to know.**

- **SG has no package for JWT**, so its program has the token written out: about sixty lines, which look at the header, the signature, the time and the audience, and at nothing else. The two packages do more: they have other algorithms to choose from and
  claims to be asked for, and `golang-jwt` reads a header into a map.
- **JWT writes a signature of ECDSA as two numbers side by side, and `std.crypto` gives DER**, as certificates have it. The program puts one into the other, both ways. Go's package does the same, and `aws-lc-rs` has a call that gives it as JWT wants it.
- **What a check finds first is what it says.** All three look at the key before the signature, and at the signature before the claims. No token of the inputs has two things wrong.

**Left out:** the list of keys fetched from its address (JWKS), which is JSON and a request; tokens that are sealed (JWE), which few use; and those signed with a secret both sides know (`HS256`), which is HMAC, measured in [the bytes](bytes.md).

### tunnel

`tunnel` is what stands before most services: a proxy that takes TLS off at the door, and carries the bytes to a service that speaks none, and those of the service back, without looking at them. It cannot know who speaks next, so it reads both sides at
once. The service behind it, in the same program, gives each connection to the pool as it is taken: a goroutine, a task of `tokio::spawn`, and in SG a function that
awaits `Task.yield()` first.

| | First input | Second input, and why |
|---|---|---|
| `tunnel` **new** | 100 visitors at once, each asking 400 times with 200 bytes for a page of 16 KB: the bytes carried | 2,000 visits of 8 visitors, each with one request and gone: a handshake, a connection to the service and two ends for each page |

| Module | What `tunnel` asks of it |
|---|---|
| `tls` | A handshake for each visit, and each byte opened or sealed once by the visitor and once by the tunnel |
| `net` | Two connections for each visit, each read and written at once, and the end of each side passed on to the other |
| tasks | Two for each visit in the tunnel, and one each for the visitor and the service |

**The builds.** Those of `tls`. All of them count.

**Whom it favours, and what to know.**

- **Each carries as its own people would.** SG splits both connections (`split()`, [choice 4336](../../design/decisions/2026-12-25.md#a-connection-split-in-two)) and gives each way a task; Go runs `io.Copy` twice, with a goroutine for one of them; Rust has
  `copy_bidirectional` of Tokio, which does both ways in one task.
- **The room each way is 16 KB in SG and Rust**, a record of TLS, and 32 KB in Go, which `io.Copy` takes by itself. Tokio's would be 8 KB with nothing said, and would cut each page in two.
- **The visitors and the service are measured with the tunnel**, in one program of the same language. Half of the work of TLS is the visitors'.
- **The service ends each connection**, the tunnel passes the end on, and the visitor closes last, so that the ports of the visitors are free again.
- What favours SG in `tls` does so here: nobody resumes, and the agreement is X25519 alone.

**Left out:** a tunnel that passes the bytes on as they are (by the name in the hello), which seals nothing; the headers a proxy of HTTP adds, which belong to the server of HTTP; and connections to the service kept for the next visitor, which are a pool.

## Running

```sh
python3 trials/measure.py std/crypto            # checked, then measured
python3 trials/measure.py std/crypto --closing  # the second inputs
python3 trials/measure.py std/crypto --check    # only that every build says the same
```

`std/tls`, `std/identity` and `std/tunnel` in the place of `std/crypto` do the same.
