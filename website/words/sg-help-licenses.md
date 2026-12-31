---
name: sg help licenses
kind: command
summary: Prints the licences of the code that sg puts into a program, as a file to give with the program.
see: sg help, sg build, sg emit-c, sg add
learn: ../docs/learn/book/14-building.md#giving-a-program-to-others
---

## Forms

| Form | What it is |
|---|---|
| `sg help licenses` | this page, and after it the text of each licence |
| `sg help licenses > LICENSES.txt` | the same in a file, to go with a program |

## What it means

A program you write in SG is yours, under whatever licence you choose. What `sg build` makes of it also carries code
you did not write: SG's own runtime, the parts of its library the program uses and, by what the program does, code
sg takes from other projects. All of it may be used in a program you sell or whose source you keep to yourself.
What most of these licences ask is that their text goes with the program.

So when you give a program to others, as a download, in an image they pull or on a device they buy, put the
file `sg help licenses` prints beside it. It is one file for every program: it holds the licences of all the code
sg may put into one, and the notice of a piece your program does not carry does no harm. A program you give to
nobody, such as a service that runs on your own servers, needs no file.

The file holds the licences in the order of this table, each under a line that starts with `==`:

| The code | Its licence, and the programs that carry it |
|---|---|
| SG: its runtime and its library | MIT or Apache-2.0, as you choose: every program |
| [mimalloc](https://github.com/microsoft/mimalloc), the allocator | MIT: a release build that takes memory for its values |
| [musl](https://musl.libc.org), a library of C | MIT, and of some of its files MIT-like or BSD: a program built with `--static` on Linux |
| the tables of [Unicode](https://www.unicode.org/license.txt) | Unicode License v3: one that asks what a character is, changes the case of a text, or uses `Regex` or `Unicode` |
| [zlib](https://zlib.net), whose way of opening a stream SG's follows | zlib, which asks for no notice in a program: one that opens compressed data |
| [HACL*](https://github.com/hacl-star/hacl-star), cryptography | MIT: one that encrypts, signs, exchanges keys or speaks TLS |
| [s2n-bignum](https://github.com/awslabs/s2n-bignum), cryptography | MIT-0, which asks for nothing: one that signs, exchanges keys or speaks TLS; for AES-GCM on ARM64, Apache-2.0 |
| [BoringSSL](https://github.com/google/boringssl), cryptography | Apache-2.0: one that uses AES-GCM or speaks TLS, on x86-64 with Linux or Windows |
| [BearSSL](https://bearssl.org), whose design SG's own AES follows | MIT: one that uses AES-GCM or speaks TLS |
| [fiat-crypto](https://github.com/mit-plv/fiat-crypto), cryptography | MIT: one that uses P-384, on a processor that is neither ARM64 nor x86-64 |

Two things are not in the file, since `sg` does not put them there: the licences of the packages a program takes
in with [`sg add`](sg-add.md), which each package has in its own folder, and those of the libraries of C an
[`extern`](extern.md) block names. The C of [`sg emit-c`](sg-emit-c.md) and a library of `sg build --library` carry
the same code as a program, but for mimalloc, so the same file goes with them.

## Examples

### The file that goes with a program

```text
$ sg help licenses > LICENSES.txt
$ grep '^==' LICENSES.txt
== SG: the runtime and the library
== mimalloc
== musl
== Unicode: the tables of characters
== zlib
== HACL*
== s2n-bignum
== BoringSSL
== BearSSL
== fiat-crypto
```

It is the same file for every program built with one `sg`. A newer `sg` may carry other code, so make the file
again when you build with it, in the script that builds the program.

### One licence

```text
$ sg help licenses | sed -n '/^== mimalloc/,/^== musl/p' | head -7
== mimalloc

Copyright (c) 2018-2026, Microsoft Research, Daan Leijen

MIT License

Copyright (c) 2018-2025 Microsoft Corporation, Daan Leijen
```

It is plain text, so the tools of the shell read it.
