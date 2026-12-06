# hash

The module `std.hash`, inside the language's own module (see [`std`](../README.md)). SHA-256 (FIPS 180-4),
HMAC-SHA-256 (RFC 2104) and a comparison of bytes whose time does not tell where they differ; CRC-32 as zlib,
gzip, PNG and ZIP compute it, and Adler-32. A compiled program hands the blocks to the processor's own
instructions where it has them (ARMv8 SHA2 and CRC32, x86-64 SHA-NI and PCLMUL), and works them out in SG
where it has not. No other hash and no cipher comes with the language (choice 1406).

Types: `Sha256`, `Hmac`, `Bytes`, `Crc32`, `Adler32`. Every function, with programs that run:
[SHA-256 and HMAC](https://sg-lang.org/library/hash) and [CRC-32 and Adler-32](https://sg-lang.org/library/checksum)
on the site.

## Naming its types

The types are seen from every file of a program, with no `require` line and no `use` line
(see [`std`](../README.md#naming-a-type)).

The processor's instructions are reached through `System.sha256Hardware` and `System.crc32Hardware`. They
ask nothing of an operating system, so a freestanding program may call `Crc32` and `Sha256` too; there the
work is done in SG (choice 2971).

## What is here

Each file is read for a program that names one of its types.

- `hash.sg`: `Sha256`, `Hmac`, `Bytes`.
- `checksum.sg`: `Crc32`, `Adler32`; its tables are made by `interpreter/tools/std_tables.py` (do not edit
  them; run the tool).
- The tests are in `interpreter/tests/cases`, where they were while these were files at the top of `std`
  (until choice 2974): `ok_sha256`, `ok_hmac`, `ok_crc32`, `ok_checksum_hardware`, `error_sha256_fields`,
  `error_crc32_fields`; and `interpreter/tests/freestanding/ok_core_types`. `cargo test` in `interpreter/` runs
  each interpreted and compiled, under the sanitizers.

The decisions are in [`design/rules/library.md`](../../../../design/rules/library.md).

## Licence

MIT or Apache 2.0, as the repository.
