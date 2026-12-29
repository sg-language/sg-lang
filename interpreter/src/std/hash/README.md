# hash

The module `std.hash`, inside the language's own module (see [`std`](../README.md)). SHA-256, SHA-384 and
SHA-512 (FIPS 180-4), HMAC (RFC 2104) and HKDF (RFC 5869) over the three, and a comparison of bytes whose time
does not tell where they differ; CRC-32 as zlib, gzip, PNG and ZIP compute it, and Adler-32. A compiled program
hands the blocks to the processor's own instructions where it has them (ARMv8 SHA2, SHA512, CRC32 and NEON, x86-64
SHA-NI, PCLMUL and AVX2, in whose registers SHA-384 and SHA-512 are worked out there), and works them out in SG where it has not. The ciphers are in [`crypto`](../crypto/README.md); the
signatures and the key exchange are the next slices of
[the part of cryptography](../../../../design/directions/foundation/crypto.md).

Types: `Sha256`, `Sha384`, `Sha512`, `Hmac`, `HmacSha256`, `HmacSha384`, `HmacSha512`,
`Hkdf`, `Bytes`, `Crc32`, `Adler32`. Every function, with programs
that run: [SHA-2, HMAC and HKDF](https://sg-lang.org/library/hash) and
[CRC-32 and Adler-32](https://sg-lang.org/library/checksum) on the site.

## Naming its types

The types are seen from every file of a program, with no `require` line and no `use` line
(see [`std`](../README.md#naming-a-type)).

The processor's instructions are reached through `System.sha256Hardware`, `System.sha256EndHardware` (all that is
left of a hash and its 32 bytes in one call, choice 4388), `System.sha512Hardware`, `System.crc32Hardware` and
`System.adler32Hardware`. They ask nothing of an operating system, so a freestanding
program may call the hashes, `Hmac`, `Hkdf`, `Crc32` and `Adler32` too; there the work is done in SG (choice 2971).

A program that is interpreted has the three calls of SHA answered by the interpreter itself, in Rust and by no
instruction of the processor (`src/sha256.rs` and `src/sha512.rs`, choice 4431): the rounds written here, interpreted,
take in a few hundred KB a second. With `SG_HARDWARE=none` the three answer `false` and the rounds here are run, which the
second pass of the golden tests asks for. The two checksums are worked out here whenever a program is interpreted.

## Secrets

`Hmac` and `Hkdf` wipe what they make from a key before they return, with `Memory.zeroSecurely` (choice 3321):
the key padded to a block, the words of the hashes that took it in, the inner hash, the key of HKDF's first
step inside the one call, and the blocks of its second step. `HmacSha256` and its two siblings keep the words
of the hashes after the key in memory of their own, which `dispose` wipes, as `Aes128Gcm` keeps its key. The words a hash works with while it runs are not
wiped: a hash does not know whether what it hashes is a secret.

`Bytes.equalInConstantTime` gives its answer through `System.barrier` (choice 3316), a call only `std` makes: the
value it is given, as one the C compiler knows nothing of, so the loop over the bytes is not ended at the first
that differs. It, `Hmac` and `Hkdf` set the bit of ARM64 for time that does not depend on data while they work
(`System.timingBegin`, choice 3363), as `std.crypto` does.

## What is here

Each file is read for a program that names one of its types.

- `hash.sg`: `Sha256`, `Sha384`, `Sha512`, `Bytes`. The three hashes are in one file: a file of a module is read
  when one of its types is named, so `hmac.sg` reaches the blocks of a hash through the type beside them.
- `hmac.sg`: `Hmac`, `HmacSha256`, `HmacSha384`, `HmacSha512` (a key kept for many texts, choice 4360) and
  `Hkdf`, each written once over SHA-256 and once over SHA-384 and SHA-512, which share
  everything but their first words and how many bytes are kept.
- `checksum.sg`: `Crc32`, `Adler32`; its tables are made by `interpreter/tools/std_tables.py` (do not edit
  them; run the tool).
- The tests are in `interpreter/tests/cases`, where they were while these were files at the top of `std`
  (until choice 2974): `ok_sha256`, `ok_sha512`, `ok_hmac`, `ok_hmac_sha512`, `ok_hkdf`, `panic_hkdf_length`, `ok_crc32`, `ok_checksum_hardware`, `error_sha256_fields`, `error_sha512_fields`,
  `error_crc32_fields`; and `interpreter/tests/freestanding/ok_core_types`. `cargo test` in `interpreter/` runs
  each interpreted and compiled, under the sanitizers.

The decisions are in [`design/rules/library.md`](../../../../design/rules/library.md).

## Licence

MIT or Apache 2.0, as the repository.
