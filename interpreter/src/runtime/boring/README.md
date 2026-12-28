# The machine code of BoringSSL

Two files of [BoringSSL](https://github.com/google/boringssl), Google's library of cryptography, that `std`
carries for AES-GCM on x86-64 ([choice
4423](../../../../design/decisions/2026-12-28.md#aes-gcm-on-x86-64-in-wide-registers)): the whole blocks of a text
encrypted or decrypted and taken into its tag at once, by the instructions of AES and the product without carries
over registers of 32 bytes (`VAES` and `VPCLMULQDQ`, in processors since 2019 or so) and of 64 (`AVX-512`).

**This code is not proven**, and it is the only cryptography of `std` taken from elsewhere that is not: no proven
code for those registers is known. So the proven code of [HACL\*](../hacl/README.md) stays beside it. It makes every
key and does every message on a processor without these registers, every message under 128 bytes on any, and all of
them on macOS. The tests hold the two to the same answers.

**The commit:** `f24cd3cd5e22fcfda0080cfe2da127db5b26e8d3`. Every file here is the file of that commit, byte for
byte, from its `gen/bcm/`, where BoringSSL keeps what its scripts write (`crypto/fipsmodule/aes/asm/` has those):

- `aes-gcm-avx2-x86_64-linux.S`: the code over registers of 32 bytes.
- `aes-gcm-avx512-x86_64-linux.S`: the code over registers of 64.
- `LICENSE`: Apache-2.0, with what the file says of BoringSSL's tests, none of which is here.
- `SHA256SUMS`: the SHA-256 of each file, as `shasum -a 256` writes it, in the order of the bytes of the names. A
  test of `src/boring.rs` holds the files to it.

## How they get into a program

[`std/internal/hacl/aesgcm.c`](../../std/internal/hacl/aesgcm.c) names both files with an `#include`, asks the processor
once which of them it runs, and has the rest of GCM around them: what goes beside a text, the bytes after its last
whole block, the lengths, and the tag. `src/hacl.rs` writes them into the one file of C of a program as assembly at
the level of the file (choice 3312), through `src/boring.rs`, which changes what is about the file and leaves the
instructions: every name starts with `sg_boring_`, so a program linked with BoringSSL has none twice; the labels of
the two files, which are alike, are told apart; and what only ELF knows stands under a condition, since Windows takes
the same file. A test (`the_instructions_are_those_of_the_files`) reads the two again and compares them line by line.

The functions take what they are given as C does on Linux, on Windows too: `aesgcm.c` declares them so
(`sysv_abi`), and the C compiler keeps the registers a call of Windows may not change.

## Taking in another commit

A change here is a change of its own, which says what moved. Take the files from `gen/bcm/`, write `SHA256SUMS`
again in this folder (`shasum -a 256 LICENSE *.S > SHA256SUMS`), change the line of the commit above, and look in
`crypto/fipsmodule/aes/gcm.cc.inc` and `crypto/cpu_intel.cc` of that commit at what the functions are given and at
the processors the registers of 64 bytes are left alone on, which `aesgcm.c` follows.
