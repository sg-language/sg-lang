# tls

The module `std.tls`, inside the language's own module (see [`std`](../README.md)): TLS, built in four pieces on
the client's side ([choice 3372](../../../../design/decisions/2026-12-12.md#tls-the-client-and-certificates)). The
first is here: certificates of X.509 (RFC 5280) read from PEM and DER, and SG's own check of a chain of them
against the roots a program names ([choices 3376 to 3378](../../../../design/decisions/2026-12-12.md#tls-the-client-and-certificates)).
The client of TLS 1.3 and `TlsStream`, TLS 1.2, and the check of the system on macOS and Windows come next, as
the [page of TLS](../../../../design/directions/foundation/tls.md#the-slices) says.

Types: `Certificate`, `CertificateError`, `Roots`. Every function, with a program that runs:
[Certificates](https://sg-lang.org/library/certificates) on the site.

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
  comparisons at most), and each signature to its issuer's key, by an algorithm of TLS 1.3. The name is checked
  against the alternative names alone, a wildcard standing for one label.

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
- The fuzz target `tls` ([`fuzz/README.md`](../../../../fuzz/README.md)).
