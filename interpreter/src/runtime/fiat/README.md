# The C of fiat-crypto

The files of [fiat-crypto](https://github.com/mit-plv/fiat-crypto) that `std` carries for the arithmetic of
P-384 on a processor that is neither ARM64 nor x86-64
([choices 3344 and 3345](../../../../design/decisions/2026-12-11.md#signatures-ecdsa-over-p-384) and
[4433](../../../../design/decisions/2026-12-29.md#p-384-by-proven-machine-code)): on those two the machine code of
[s2n-bignum](../s2n/README.md) does it, and HACL\* has no P-384. It is C generated from code proven correct against
its specification, with no branch and no read of memory that depends on what it computes. Go's fields of the curves
of NIST and RustCrypto's `p384` are the same code in their languages.

**The commit:** `671992864ebbda0be35224c69e03673c89092522` (9 December 2026). Every file here is the file of that
commit, byte for byte:

- `p384_64.c`: the field of P-384, modulo the prime p = 2³⁸⁴ - 2¹²⁸ - 2⁹⁶ + 2³² - 1, in words of 64 bits in the
  domain of Montgomery (`fiat-c/src/p384_64.c` there).
- `p384_scalar_64.c`: the scalars of P-384, modulo the order of the curve, the same way
  (`fiat-c/src/p384_scalar_64.c` there).
- `LICENSE-MIT`: the MIT licence, the one of the three fiat-crypto is under (MIT, Apache-2.0 or BSD-1-Clause, at
  the choice of whoever takes it) that `std` takes, the licence of HACL\* too.
- `AUTHORS`: the list of authors the licence names.
- `SHA256SUMS`: the SHA-256 of each file, as `shasum -a 256` writes it, in the order of the bytes of the names.

Only the files of 64 bits are here: SG builds for no processor of 32 bits. The C uses `__int128`, which GCC
and Clang have on every system SG builds for, Windows among them (SG compiles with Clang there).

Nothing here is edited. A test of `src/hacl.rs` holds every file to its line of `SHA256SUMS`, and fails for a
file that is not listed, a line with no file, or a C file no C file of `std` takes in.

## What uses them

[`std/crypto/s2n/p384.c`](../../std/crypto/s2n/p384.c) includes both, as `fiat/p384_64.c` and
`fiat/p384_scalar_64.c`, in the half of it a C compiler takes where the processor has no machine code of
s2n-bignum, and `src/hacl.rs` writes it out whole as it writes the C files of HACL\*. fiat-crypto keeps every
function to its file (`static`), each named after the file (`fiat_p384_mul`, `fiat_p384_scalar_mul`), so none is
given another name, and `p384.c` gives `std` what it calls under names of its own (`sg_p384_mul`), which the
interpreter reaches too: the field and the scalars are fiat-crypto's, and the points over them are C of that file,
by formulas that hold for every pair of points. The files carry no notice of their licence, so `p384.c` carries it
in that half, and with it the C of every program that signs, checks or agrees on a secret over P-384.

A program built with `-DSG_NO_ASSEMBLY` takes that half on any processor: the tests build one so, and hold what it
gives to what the machine code gives.
