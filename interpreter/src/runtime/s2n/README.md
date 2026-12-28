# The machine code of s2n-bignum

The files of [s2n-bignum](https://github.com/awslabs/s2n-bignum) that `std` carries for the arithmetic of P-256
and for AES-GCM on ARM64 ([choices 3115](../../../../design/decisions/2026-12-08.md#where-the-arithmetic-of-secrets-comes-from),
[4420](../../../../design/decisions/2026-12-28.md#p-256-by-proven-machine-code) and
[4422](../../../../design/decisions/2026-12-28.md#aes-gcm-on-arm64-by-proven-machine-code)): functions written in assembly,
each with a proof, checked by HOL Light, that its machine code gives the number or the bytes it says and keeps to
the memory it is given. They have no branch and no read of memory that depends on them. AWS's own cryptography
(`aws-lc`) runs the same files for P-256.

**The commit:** `59d970d6` (23 December 2026). Every file here is the file of that commit, byte for byte, at the
path it has there:

- `arm/p256/`, `arm/generic/`: the functions for ARM64. Of a function with two forms only `_alt` is here, which
  asks more of the processor's multiplier: it is the faster one on Apple's processors and on Arm's Neoverse N2.
- `arm/aes_gcm/`: the whole blocks of a text encrypted or decrypted by AES-GCM and taken into its tag, for keys of
  128 and of 256 bits. Both forms are here: `_alt` takes eight blocks together and asks for the instructions of
  SHA-3, whose `EOR3` adds three numbers at once; the other takes four and asks for those of AES alone.
- `x86_att/`: the functions for x86-64, in the form of assembly every C compiler SG builds with reads. A function
  with two forms has both: one asks for BMI2 and ADX, which processors have had since 2014 or so, and `_alt` for
  nothing. The program asks its processor once.
- `include/`: the header the files of each processor share.
- `LICENSE`: Apache-2.0, ISC and MIT-0, any one of them, at the choice of whoever takes the files. Those of
  `arm/aes_gcm/` come from OpenSSL's and are under Apache-2.0 alone, as each says at its top.
- `SHA256SUMS`: the SHA-256 of each file, as `shasum -a 256` writes it, in the order of the bytes of the paths. A
  test of `src/s2n.rs` holds the files to it.

A processor of another kind runs the C of [HACL\*](../hacl/README.md) in the place of those of P-256; what AES-GCM
runs on each is in [its table](../../std/crypto/README.md#aes-gcm).

## How they get into a program

A C file of `std` ([`std/crypto/s2n/p256.c`](../../std/crypto/s2n/p256.c),
[`std/internal/s2n/aesgcm.c`](../../std/internal/s2n/aesgcm.c)) names each file with an `#include`, and
`src/hacl.rs` writes them where it writes the files of HACL\*: into the one file of C of a program, as assembly at
the level of the file (choice 3312). The files are written for the preprocessor of C, with macros that call
macros, and a string of assembly is not read by it, so `src/s2n.rs` writes the macros out. What depends on the
system stays for the C compiler to choose, so the C of a program is the same on each. Every name is given `sg_s2n_`
before its own and is hidden, so a program that is linked with s2n-bignum too has none twice.

What is proven is the machine code, so a test (`the_machine_code_is_that_of_the_files`) builds one program with
each file twice, once as `src/s2n.rs` writes it and once by the C compiler from the file itself, and compares the
bytes of the two. It runs on each system and processor the tests run on.

## Taking in a file, or another commit

A change here is a change of its own, which says what moved.

1. Take the files from a checkout of the commit, for both processors.
2. Write `SHA256SUMS` again, in this folder:
   `find . -type f ! -name SHA256SUMS ! -name README.md | sed 's|^\./||' | LC_ALL=C sort | xargs shasum -a 256 > SHA256SUMS`.
3. For another commit, change the line of the commit above, and say in the change which files differ.
4. Look in the comment of each function at what it asks: a number below the modulus, a place that is not the one
   of a number it reads, two points that differ, the powers of a key in the order it reads them. None of them is
   checked by the function.
