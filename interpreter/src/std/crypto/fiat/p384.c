/* The C files of fiat-crypto taken in here carry no notice of their own; this is their licence
   (`src/runtime/fiat/LICENSE-MIT`, choice 3345), so that the C a program is made of carries it:

   The MIT License (MIT)

   Copyright (c) 2015-2020 the fiat-crypto authors (see the AUTHORS file).

   Permission is hereby granted, free of charge, to any person obtaining a copy
   of this software and associated documentation files (the "Software"), to deal
   in the Software without restriction, including without limitation the rights
   to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
   copies of the Software, and to permit persons to whom the Software is
   furnished to do so, subject to the following conditions:

   The above copyright notice and this permission notice shall be included in all
   copies or substantial portions of the Software.

   THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
   IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
   FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
   AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
   LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
   OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
   SOFTWARE.

   The authors its AUTHORS file names (`src/runtime/fiat/AUTHORS`): Andres Erbsen, Google Inc.,
   Jade Philipoom, Massachusetts Institute of Technology, Zoe Paraskevopoulou.
*/

#include "fiat/p384_64.c"
#include "fiat/p384_scalar_64.c"

/* The arithmetic of P-384 from fiat-crypto (choices 3344 and 3345): its field, modulo the prime
   p, and its scalars, modulo the order n of the curve, each an element of six words of 64 bits in
   the domain of Montgomery. fiat-crypto gives its functions to the file they are in (`static`),
   so these are the names `std/crypto/p384.sg` calls them by, which the interpreter reaches too.
   They add nothing to the arithmetic but the order of the bytes: an element is read from 48 bytes
   big-endian, as SEC 1 writes a number, and written back to them; fiat-crypto's bytes are
   little-endian. What is read is below the modulus: `std` checks that first. */

void sg_p384_mul(uint64_t out[6], const uint64_t a[6], const uint64_t b[6]) {
    fiat_p384_mul(out, a, b);
}

void sg_p384_square(uint64_t out[6], const uint64_t a[6]) {
    fiat_p384_square(out, a);
}

void sg_p384_add(uint64_t out[6], const uint64_t a[6], const uint64_t b[6]) {
    fiat_p384_add(out, a, b);
}

void sg_p384_sub(uint64_t out[6], const uint64_t a[6], const uint64_t b[6]) {
    fiat_p384_sub(out, a, b);
}

/* `out` is `nonzero` where `condition` is 1 and `zero` where it is 0, in time that does not
   depend on it. */
void sg_p384_select(uint64_t out[6], uint64_t condition, const uint64_t zero[6], const uint64_t nonzero[6]) {
    fiat_p384_selectznz(out, (fiat_p384_uint1)(condition & 1), zero, nonzero);
}

void sg_p384_from_bytes(uint64_t out[6], const uint8_t bytes[48]) {
    uint8_t little[48];
    uint64_t plain[6];
    for (int i = 0; i < 48; i++) {
        little[i] = bytes[47 - i];
    }
    fiat_p384_from_bytes(plain, little);
    fiat_p384_to_montgomery(out, plain);
}

void sg_p384_to_bytes(uint8_t bytes[48], const uint64_t a[6]) {
    uint8_t little[48];
    uint64_t plain[6];
    fiat_p384_from_montgomery(plain, a);
    fiat_p384_to_bytes(little, plain);
    for (int i = 0; i < 48; i++) {
        bytes[i] = little[47 - i];
    }
}

void sg_p384_scalar_mul(uint64_t out[6], const uint64_t a[6], const uint64_t b[6]) {
    fiat_p384_scalar_mul(out, a, b);
}

void sg_p384_scalar_square(uint64_t out[6], const uint64_t a[6]) {
    fiat_p384_scalar_square(out, a);
}

void sg_p384_scalar_add(uint64_t out[6], const uint64_t a[6], const uint64_t b[6]) {
    fiat_p384_scalar_add(out, a, b);
}

void sg_p384_scalar_from_bytes(uint64_t out[6], const uint8_t bytes[48]) {
    uint8_t little[48];
    uint64_t plain[6];
    for (int i = 0; i < 48; i++) {
        little[i] = bytes[47 - i];
    }
    fiat_p384_scalar_from_bytes(plain, little);
    fiat_p384_scalar_to_montgomery(out, plain);
}

void sg_p384_scalar_to_bytes(uint8_t bytes[48], const uint64_t a[6]) {
    uint8_t little[48];
    uint64_t plain[6];
    fiat_p384_scalar_from_montgomery(plain, a);
    fiat_p384_scalar_to_bytes(little, plain);
    for (int i = 0; i < 48; i++) {
        bytes[i] = little[47 - i];
    }
}
