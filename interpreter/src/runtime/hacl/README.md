# The C of HACL\*

The files of [HACL\*](https://github.com/hacl-star/hacl-star) that `std` carries for the arithmetic of secrets
([choices 3115](../../../../design/decisions/2026-12-08.md#where-the-arithmetic-of-secrets-comes-from),
[3311](../../../../design/decisions/2026-12-11.md#the-start-of-the-part-of-cryptography) and
[3314](../../../../design/decisions/2026-12-11.md#the-ground-of-cryptography)): C generated from code proven
memory safe, correct against its specification, and free of branches and of reads of memory that depend on a
secret.

**The commit:** `f557259007db9933442dde10aa995c1b00bd3446` (29 October 2026). Every file here is the file of
that commit, byte for byte, at the path it has under `dist/` there:

- `gcc-compatible/`: the C of the algorithms and its headers, and the assembly of AES-GCM for x86-64, a file
  for each system (`aesgcm-x86_64-linux.S`, `-darwin.S`, `-mingw.S`, and `cpuid-x86_64-*.S`, which asks the
  processor what it has).
- `karamel/include/` and `karamel/krmllib/dist/minimal/`: the headers of KaRaMeL the C is written over.
- `LICENSE.txt`: `dist/LICENSE.txt`, the MIT licence the files are under. Each file carries its notice too
  (the headers of KaRaMeL say "Apache 2.0 and MIT"), so the C of a program that takes them in carries it.
- `SHA256SUMS`: the SHA-256 of each file, as `shasum -a 256` writes it, in the order of the bytes of the paths.

Nothing here is edited. A test of `src/hacl.rs` holds every file to its line of `SHA256SUMS`, and fails for a
file that is not listed, a line with no file, or a file no C file of `std` takes in. What a program carries is
this text with its masks hidden from the optimizer ([below](#the-masks)).

Two files that the C names are not here, since HACL\* does not publish them:

- `config.h`, which its `configure` writes for the machine it runs on. `std` writes it for every machine a
  program is built for ([`std/internal/hacl/config.h`](../../std/internal/hacl/config.h), [choice
  3331](../../../../design/decisions/2026-12-11.md#encryption-aes-gcm)): the assembly is compiled on x86-64, and
  none of the code for vectors by it: the C file of `std` for ChaCha20-Poly1305 says for its own files where they are.
- `libintvector_debug.h`, named only where there is one (`__has_include`): a line that names it gives nothing.

## What uses them

A file of `std` names a C file beside it (`extern "./hacl/chacha20poly1305.c"` in
[`std/internal/`](../../std/internal/README.md)), a few `#include` lines that say which files of HACL\* it is made
of. `src/hacl.rs` writes that C file out whole: each `#include "..."` replaced by the text of its file, found
as the C compiler finds it (beside the file that names it, then in the three folders above). A header with a
guard is written once where it is read for certain; one named inside a condition is written there each time,
since only the C compiler knows whether it is read. The headers of the system stay `#include <...>`.

A file of assembly is written as assembly at the level of the file (`__asm__("...")`, a line a line), since a
program is one file of C; each name it gives is hidden (`.hidden` on Linux, `.private_extern` on macOS), and
the note of the stack is left to the C compiler ([choice
3312](../../../../design/decisions/2026-12-11.md#the-ground-of-cryptography)). A C file of HACL\* is written
inside a guard of `src/hacl.rs`'s own (`SG_HACL_...`): the C of AES-GCM is made of that of ChaCha20-Poly1305
too, and a program that takes both C files of `std` in gets each file once.

The C files of HACL\* give the same names to functions and tables each keeps to itself (`static`): `fmul0` and
`point_double` are in those of P-256, Ed25519 and Curve25519, each its own. In the one file of C of a program
they would be one name defined twice, so `src/hacl.rs` gives each such name of a C file a name of that file's
own, from after the files it includes to its end (`#define fmul0 SG_HACL_..._HACL_P256_C_fmul0`, and `#undef`
after it). A header that keeps itself from being read twice with `#pragma once` (`lib_intrinsics.h`) is written
inside a guard of its own: in one file that line keeps nothing.

What they show each other (`Hacl_...`, `EverCrypt_...`, and the functions of the assembly, `check_avx`) is written
with `sg_` before it, as the names of s2n-bignum are: a program that links HACL\* itself has no name twice, and a
library built from SG keeps every name that starts so to itself ([choice
4649](../../../../design/decisions/2027-01-01.md#a-static-library-has-all-of-std-in-it-and-keeps-it-to-itself)).

The C files of `std` stand in the C of a program between two marks, inside `#ifndef SG_STD_C_APART`. `sg build`
and the tests of the back end compile the text between the marks apart, once for the C compiler, its flags and
the text, keep the object in the cache (`SG_CACHE`, the folder `c`) and build the program with
`-DSG_STD_C_APART`, where they stand as the declarations of what the program uses of them (`src/cc.rs`,
`apart`; [choice 3519](../../../../design/decisions/2026-12-15.md#the-c-of-std-compiled-once)). The C of
`sg emit-c` still builds alone, with the files in it.

This is done once, where `sg` is built: `src/hacl.rs` is part of `build.rs`, and `sg` carries the C files of `std`
written out ([choice 4590](../../../../design/decisions/2026-12-30.md#the-c-of-std-is-written-out-where-sg-is-built)).
It reads this folder itself, so a file added here needs no line of Rust.

## The masks

HACL\* takes one of two numbers by a mask of all ones or all zeros made of a bit, `(mask & a) | (~mask & b)`, so
that the C has no branch on it. A C compiler that sees the mask is `0ULL - bit` knows it has two values, and may
compile the line to a branch: Clang does, on x86-64 at `-O2` and on ARM64 at `-O3`, in the last subtraction of a
product of Montgomery and in the products of Karatsuba. So `src/hacl.rs` writes each mask as `SG_HACL_HIDDEN(0ULL - bit)`, which passes it through
an assembly of no instructions: the optimizer has to take it for any number, and a signature costs the same. The
masks that KaRaMeL's functions give (`FStar_UInt64_eq_mask`) are hidden where they are returned. A test of
`src/hacl.rs` finds no mask of the files left in sight, holds their count, and holds the rest of the text to the
files.

| Files | Algorithm | Who uses it |
|---|---|---|
| `Hacl_Chacha20.c`, `Hacl_MAC_Poly1305.c`, `Hacl_AEAD_Chacha20Poly1305.c`, and the headers they include | ChaCha20-Poly1305 (RFC 8439), the portable code of 32 bits ([choice 3328](../../../../design/decisions/2026-12-11.md#encryption-chacha20-poly1305)) | `ChaCha20Poly1305` |
| `Hacl_Chacha20_Vec256.c`, `Hacl_MAC_Poly1305_Simd256.c`, `Hacl_AEAD_Chacha20Poly1305_Simd256.c`, `libintvector.h`, and the headers they include | The same over vectors of 32 bytes, for longer texts: compiled for AVX2 on x86-64, whether the program is or not, and run where the processor has it; on ARM64 over [`std/internal/hacl/neon256.h`](../../std/internal/hacl/neon256.h), which makes each vector of two registers of NEON ([choice 4424](../../../../design/decisions/2026-12-28.md#chacha20-poly1305-over-registers-of-32-bytes)) | `ChaCha20Poly1305` |
| `aesgcm-x86_64-*.S`, `cpuid-x86_64-*.S`, `EverCrypt_AEAD.c`, `EverCrypt_AutoConfig2.c`, `EverCrypt_Chacha20Poly1305.c`, the three files above, and the headers they include | AES-128-GCM and AES-256-GCM on x86-64 with AES-NI, PCLMULQDQ, AVX and MOVBE: the proven assembly, and the C of EverCrypt that calls it, as it is ([choice 3331](../../../../design/decisions/2026-12-11.md#encryption-aes-gcm)). `std` asks once whether the processor runs it, and seals with its own code where it does not | `Aes128Gcm`, `Aes256Gcm` |
| `Hacl_Curve25519_51.c` and the headers it includes | X25519 (RFC 7748), the portable code of 51-bit limbs ([choice 3340](../../../../design/decisions/2026-12-11.md#signatures-and-key-exchange-x25519-p-256-ed25519-and-ecdsa)), on a processor that is neither ARM64 nor x86-64, where [s2n-bignum](../s2n/README.md) has machine code ([choice 4434](../../../../design/decisions/2026-12-29.md#x25519-by-proven-machine-code)) | `X25519` |
| `Hacl_P256.c`, `Hacl_Hash_SHA2.c`, and the headers they include | The field, the scalars and the points of P-256 (FIPS 186-5, SP 800-56A) on a processor that is neither ARM64 nor x86-64, where [s2n-bignum](../s2n/README.md) has machine code ([choice 4420](../../../../design/decisions/2026-12-28.md#p-256-by-proven-machine-code)); the checks and the steps of a signature are SG's | `P256`, `PrivateKey`, `PublicKey` |
| `Hacl_Ed25519.c`, `Hacl_Curve25519_51.c`, `Hacl_Hash_SHA2.c`, and the headers they include | The points of Ed25519 (RFC 8032) and the numbers modulo the order of its base point, on a processor that is neither ARM64 nor x86-64, where [s2n-bignum](../s2n/README.md) has machine code ([choice 4428](../../../../design/decisions/2026-12-29.md#ed25519-by-proven-machine-code)): the point of a scalar, a hash and the second half of a signature modulo the order, whether bytes are a point, and the two points of a check together; the hashes and the steps of a signature are SG's | `PrivateKey`, `PublicKey` |
| `Hacl_Bignum.c`, `Hacl_Bignum64.c`, and the headers they include | The arithmetic of large numbers of 64-bit words under RSA, on a processor that is neither ARM64 nor x86-64, where [s2n-bignum](../s2n/README.md) has machine code ([choice 4427](../../../../design/decisions/2026-12-28.md#rsa-by-proven-machine-code)): a power modulo a number, in time that does not depend on the exponent (`mod_exp_consttime`) or, for a public one, faster (`mod_exp_vartime`), the reduction, product, sum and comparisons. `std/crypto/s2n/rsa.c` gives the `_precomp` functions the numbers of a modulus that a key worked out once, with `Hacl_Bignum_Montgomery_bn_precomp_r2_mod_n_u64` and `Hacl_Bignum_ModInvLimb_mod_inv_uint64` ([choice 3368](../../../../design/decisions/2026-12-12.md#signatures-rsa)); the paddings are SG's | `PrivateKey`, `PublicKey` |

## Taking in a file, or another commit

A change here is a change of its own, which says what moved.

1. Take the files from a checkout of the commit, with every file they include, also inside a condition
   (`fstar_uint128_msvc.h` is read only by one compiler, and is here for it). A file of assembly comes for
   the three systems (`-linux.S`, `-darwin.S`, `-mingw.S`).
2. Write `SHA256SUMS` again: `find . -type f ! -name SHA256SUMS ! -name README.md | sed 's|^\./||' | LC_ALL=C sort | xargs shasum -a 256 > SHA256SUMS`.
3. For another commit, change the line of the commit above, and say in the change which files differ. The test
   that counts the masks fails where their count changed: look at each new one, and at whether HACL\* makes any in
   a shape the test does not look for.
4. Add the C file of `std` that names the new files to `UNITS` in `src/hacl.rs`, and a row to the table above.
