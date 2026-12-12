---
title: Certificates
description: Certificate, Roots and CertificateError, certificates of X.509 read from PEM and DER, and a chain of them checked against the roots a program trusts or Mozilla's.
sidebar_position: 11.8
---

# Certificates

A server proves who it is with a certificate: its public key and its names, signed by a certificate authority,
whose own certificate is signed by another, up to a root that the client trusts. `Certificate` reads one,
and `Roots` checks a chain of them: that it leads to a root, that each certificate in it is within its time and
its uses, and that the first is for the name the program reaches. They are in `std.tls`, inside the module `std`,
and the client of [TLS](./tls.md) checks a server with the same check.

| Signature | What it does |
|---|---|
| `Result<List<Certificate>, CertificateError> Certificate.fromPem(read string pem)` | Every block `CERTIFICATE` of the text, in order, the blocks of other labels passed over; `Unreadable`, with what is wrong, when there is none or one is not a certificate |
| `Result<Certificate, CertificateError> Certificate.fromDer(read byte[] der)` | One certificate, from its DER |
| `Result<PublicKey, CertificateError> c.publicKey()` | The public key of its subject; `AlgorithmRefused` for a key SG does not read |
| `List<string> c.names()` | Its alternative names: names of DNS as written, in small letters, and addresses as text (`192.0.2.1`, `2001:db8::1`) |
| `DateTime c.notBefore()`, `DateTime c.notAfter()` | When it starts to be valid and when it stops; a time past what a `DateTime` holds, as the year 9999, is the nearest it holds |
| `List<byte> c.toDer()`, `string c.toPem()` | The bytes it was read from, as DER or as PEM |
| `Result<Roots, CertificateError> Roots.fromPem(read string pem)` | The roots a program trusts, every certificate of the text |
| `Roots Roots.mozilla()` | The roots Mozilla trusts for the web, held in the program (see below) |
| `Result<void, CertificateError> roots.check(read List<Certificate> chain, read string name, DateTime at)` | `Ok` when the chain leads to one of the roots at `at` and its first certificate is for `name`, a name of DNS or an address; else why not |

`CertificateError` is an `open` union, so a `match` on it ends in `_`:

| Variant | What it says |
|---|---|
| `Unreadable(string message)` | The bytes are not a certificate, or the PEM holds none; what is wrong with them |
| `Expired`, `NotYetValid` | A certificate of the chain is past its time, or before it |
| `NotForName` | The first certificate is not for the name |
| `NoPathToRoot` | No certificate of the chain leads to one of the roots |
| `NotForServers` | A certificate names the uses it is for, and serving TLS is not one |
| `ConstraintBroken` | A certificate that is not a CA signs another, a chain longer than a CA allows below it, or a name outside those a CA allows below it |
| `BadSignature` | A signature its issuer's key did not make |
| `AlgorithmRefused` | A signature or a key SG does not check by: SHA-1, RSA of fewer than 2,048 bits, a curve other than P-256 and P-384 |
| `UnknownCriticalExtension` | An extension marked critical that SG does not know, and so cannot obey |
| `Revoked` | The system knows a certificate of the chain to be revoked ([TLS](./tls.md#the-systems-check)) |
| `RefusedBySystem(string message)` | The system refused the chain for a reason SG has no name for, in its words |

## Checking a chain

The chain is what a server sends: its own certificate first, then those that lead from it towards a root, in any
order. A root may be among them or not; it is taken only from `roots`.

```sg
const string RootPem = """
    -----BEGIN CERTIFICATE-----
    MIIBEjCBxaADAgECAhQNsvQh8L5q6iEF6uAlAfBO3GCOyjAFBgMrZXAwFzEVMBMG
    A1UEAwwMRXhhbXBsZSBSb290MB4XDTI2MDEwMTAwMDAwMFoXDTM2MDEwMTAwMDAw
    MFowFzEVMBMGA1UEAwwMRXhhbXBsZSBSb290MCowBQYDK2VwAyEAqtthR2ZrWHyo
    uN3F1wtQhXjInXimE4glfUjjSPFhfeGjIzAhMA8GA1UdEwEB/wQFMAMBAf8wDgYD
    VR0PAQH/BAQDAgIEMAUGAytlcANBAOTcz7AI8ub5cQ1RHznhqcLVl8UEGg5HvV3o
    ueOOxmQokOHQW59pKVgNMchxEnCCFDHYsVU+zOHGuwCrWIcXagM=
    -----END CERTIFICATE-----
    """

const string ServerPem = """
    -----BEGIN CERTIFICATE-----
    MIIBFTCByKADAgECAgEHMAUGAytlcDAXMRUwEwYDVQQDDAxFeGFtcGxlIFJvb3Qw
    HhcNMjYwMTAxMDAwMDAwWhcNMjgwMTAxMDAwMDAwWjAOMQwwCgYDVQQDDANhcGkw
    KjAFBgMrZXADIQAlngTnZNoBo0QH9erpTyD75JFwIFCszKCnKQGGNe9owqNCMEAw
    EwYDVR0lBAwwCgYIKwYBBQUHAwEwKQYDVR0RBCIwIIIPYXBpLmV4YW1wbGUuY29t
    gg0qLmV4YW1wbGUub3JnMAUGAytlcANBAOiwtjFrBBC6NPnFmNvZsS9qP4d4Oxoi
    VcSXPEquD3yQI7WbXcKg8D9cs10xHLHUNS9IqySGpIo4Yh+K0NdfrQs=
    -----END CERTIFICATE-----
    """

Result<void, CertificateError> main() {
    var roots = try Roots.fromPem(RootPem)
    var chain = try Certificate.fromPem(ServerPem)
    print(chain[0].names())
    print(chain[0].notAfter())

    // On 1 June 2027, for three names.
    var at = DateTime.fromUnixSeconds(1811808000)
    try roots.check(chain, "api.example.com", at)
    print("api.example.com: taken")
    for name in (List<string> { "www.example.org", "example.org" }) {
        match roots.check(chain, name, at) {
            Ok() => print($"{name}: taken")
            Error(e) => print($"{name}: {e}")
        }
    }

    // A year later the certificate's time has passed.
    match roots.check(chain, "api.example.com", at.plus(Duration.fromSeconds(366 * 86400))) {
        Ok() => print("taken")
        Error(e) => print(e)
    }
    return Ok()
}
```

It prints:

```text
["api.example.com", "*.example.org"]
2028-01-01T00:00:00Z
api.example.com: taken
www.example.org: taken
example.org: NotForName
Expired
```

## What a check holds a chain to

- **A path.** From the first certificate, the issuer of each is found among the roots first, then among the
  certificates of the chain, by its name, byte for byte, and its signature is checked with the issuer's key. A
  search looks at 100 certificates at most, and a path holds 8 at most before its root, so a chain made to tire a
  client ends early. When no path holds, the reason given is that of the path that came closest.
- **Times.** Each certificate of the path, the root too, is within its time at `at`.
- **Uses.** A certificate that names the uses it is for (its extended key usage) names serving TLS or any use;
  one that names none is taken for any.
- **CAs.** Each certificate that signs another, the root too, is a CA, and its key usage, when it has one,
  allows signing certificates. The length of path a CA allows below it is kept to.
- **Constraints of names.** A CA may allow only some names below it, or refuse some: each name of DNS and each
  address of the certificates below is held to them, `*.example.com` to every name it stands for. A constraint
  of a kind SG does not check (a mail, a URI, the name of a directory) refuses a path through the CA to a
  certificate it may concern.
- **Signatures.** ECDSA with SHA-256 over P-256 or with SHA-384 over P-384, Ed25519, and RSA with PKCS #1 v1.5
  or PSS and SHA-256, SHA-384 or SHA-512, as [the signatures](signatures.md) check them. SHA-1 is never taken.
- **What a certificate does not know.** An extension marked critical that SG does not know refuses the
  certificate, since what it asks cannot be done.
- **The name.** A name of DNS is compared with the names of DNS of the first certificate, in any case and without
  the dot at its end; `*.example.org` stands for `www.example.org` and not for `example.org` or
  `a.b.example.org`. An address is compared with its addresses, `::1` with v6 alone. The common name of the
  subject is never read (RFC 9525).

A certificate whose bytes RFC 5280 or DER does not write is not read at all: an extension twice, a time that is
not in UTC to the second, a flag written as DER never writes it.

## Mozilla's roots

`Roots.mozilla()` gives the roots Mozilla trusts to say who a web site is, as its program of roots
publishes them in CCADB, the same on every system: for a program that is to trust the roots of the web and
not those of the machine it runs on, as a container without the system's file of roots. They are held in the
program, about 180 KB of it in a program that calls `mozilla()` and nothing in one that does not, and each is
read only when a chain is checked through it. A root Mozilla trusts only until a date, or only for the names
below some domains, is left out, as SG cannot keep that limit. A client of [TLS](./tls.md) takes them as
`TlsClientOptions { roots = Roots.mozilla() }`.

The roots are those of the day SG was released; a newer SG brings the roots Mozilla added or took out since.
