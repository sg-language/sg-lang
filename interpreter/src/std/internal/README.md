# internal

The module `std.internal`, inside the language's own module (see [`std`](../README.md)), kept for the other
modules of `std` by the rule of a folder named `internal` (choice 1561): its types are seen from them alone. A
program does not see them, and nothing offers them to it, a hint, the editor's completion or `sg help`; `use
std.internal` is told so ([choice 3350](../../../../design/decisions/2026-12-11.md#keys-in-files-pem-pkcs-8-sec-1-and-spki)).
`src/source.rs` gives a module of this folder its types only where `crate::ast::internal_to` lets the module
of a file name it.

What is here is what more than one part of `std` reads, and what a program is not promised: a program reads a
key with `PrivateKey.fromPem`, not with a parser of its own. `std.tls` reads certificates with the same reader
(choice 3376).

## What is here

Each file is read for a file of `std` that names one of its types.

- `der.sg`: `DerReader`, the reader of DER (ITU-T X.690) that `std.crypto` reads keys with and `std.tls`
  certificates. It holds places in
  the bytes, not the bytes, so a copy of it looks ahead: an element of a tag (`next`), any element passed over
  (`skip`), an INTEGER that is not negative (`unsigned`) or a small one (`small`), a BIT STRING of whole bytes
  under its tag or an IMPLICIT one (`wholeBits`), and the contents of an OBJECT IDENTIFIER compared to the
  bytes of one (`holds`). DER is read and nothing looser: a tag of one byte, a length in the fewest bytes and
  never indefinite, fitting in what is left of the element around it, an INTEGER in the fewest bytes, at most
  32 elements deep. A call that does not read leaves the reader where it was.
- `pem.sg`: `Pem`, the blocks of PEM (RFC 7468). `Pem.next` reads the next block of a text: its label, and its
  bytes added to a list once the whole block is read, in a list of its own that is wiped; a line feed or a
  carriage return and a line feed end a line, spaces and tabs around the Base64 and text between the blocks
  are passed over. `Pem.write` writes a block as OpenSSL does, in lines of 64 characters. Base64 is read and
  written with no branch and no table that depends on the bytes, by masks behind `System.barrier`, since it
  is how the bytes of a private key are first read.

## Tests

`DerReader` and `Pem` are tested through the keys of `std.crypto`, which reach every way of them:
`tests/std/crypto/ok_key_files`, `ok_key_files_refused` (each length that is not DER's, each block of PEM
that cannot be read, with its message) and `ok_key_files_wycheproof` (the 222 forms of BER of Wycheproof
refused). `tests/cases/error_std_internal_type`, `error_std_internal_written` and `error_std_internal_use`
hold a program to not seeing them, and the target `crypto` of `fuzz/compiled/` reads any bytes through them.
