# The C of HACL\*

The files of [HACL\*](https://github.com/hacl-star/hacl-star) that `std` carries for the arithmetic of secrets
([choices 3115](../../../../design/decisions/2026-12-08.md#where-the-arithmetic-of-secrets-comes-from),
[3311](../../../../design/decisions/2026-12-11.md#the-start-of-the-part-of-cryptography) and
[3314](../../../../design/decisions/2026-12-11.md#the-ground-of-cryptography)): C generated from code proven
memory safe, correct against its specification, and free of branches and of reads of memory that depend on a
secret.

**The commit:** `f557259007db9933442dde10aa995c1b00bd3446` (29 October 2026). Every file here is the file of
that commit, byte for byte, at the path it has under `dist/` there:

- `gcc-compatible/`: the C of the algorithms and its headers.
- `karamel/include/` and `karamel/krmllib/dist/minimal/`: the headers of KaRaMeL the C is written over.
- `LICENSE.txt`: `dist/LICENSE.txt`, the MIT licence the files are under. Each file carries its notice too
  (the headers of KaRaMeL say "Apache 2.0 and MIT"), so the C of a program that takes them in carries it.
- `SHA256SUMS`: the SHA-256 of each file, as `shasum -a 256` writes it, in the order of the bytes of the paths.

Nothing here is edited. A test of `src/hacl.rs` holds every file to its line of `SHA256SUMS`, and fails for a
file that is not listed, a line with no file, or a file no C file of `std` takes in.

## What uses them

A file of `std` names a C file beside it (`extern "./hacl/chacha20poly1305.c"` in
[`std/crypto/`](../../std/crypto/README.md)), a few `#include` lines that say which files of HACL\* it is made
of. `src/hacl.rs` writes that C file out whole: each `#include "..."` replaced by the text of its file, found
as the C compiler finds it (beside the file that names it, then in the three folders above). A header with a
guard is written once where it is read for certain; one named inside a condition is written there each time,
since only the C compiler knows whether it is read. The headers of the system stay `#include <...>`.

`build.rs` lists the files for `src/hacl.rs`, so a file added here needs no line of Rust.

| Files | Algorithm | Who uses it |
|---|---|---|
| `Hacl_Chacha20.c`, `Hacl_MAC_Poly1305.c`, `Hacl_AEAD_Chacha20Poly1305.c`, and the headers they include | ChaCha20-Poly1305 (RFC 8439), the portable code of 32 bits ([choice 3328](../../../../design/decisions/2026-12-11.md#encryption-chacha20-poly1305)) | `ChaCha20Poly1305` |

## Taking in a file, or another commit

A change here is a change of its own, which says what moved.

1. Take the files from a checkout of the commit, with every file they include, also inside a condition
   (`fstar_uint128_msvc.h` is read only by one compiler, and is here for it).
2. Write `SHA256SUMS` again: `find . -type f ! -name SHA256SUMS ! -name README.md | sed 's|^\./||' | LC_ALL=C sort | xargs shasum -a 256 > SHA256SUMS`.
3. For another commit, change the line of the commit above, and say in the change which files differ.
4. Add the C file of `std` that names the new files to `UNITS` in `src/hacl.rs`, and a row to the table above.
