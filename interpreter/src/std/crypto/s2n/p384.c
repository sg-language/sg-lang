/* The curve P-384 (choice 4433): what `std/crypto/p384.sg` calls of its field, its scalars and
   its points. On ARM64 and x86-64 the arithmetic is s2n-bignum's (`src/runtime/s2n/`), machine
   code proven to give the right number, and in a time that does not depend on the numbers where
   one of them is a secret; on any other processor it is fiat-crypto's C for the field and the
   scalars (`src/runtime/fiat/`), proven to do the same, under points this file adds itself.

   s2n-bignum: Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
   SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0

   An element of the field, modulo the prime p, and one of the scalars, modulo the order n of the
   curve, is six words of 64 bits, the lowest first, in the domain of Montgomery (times 2^384). A
   point is eighteen: X, Y and Z of the field, Z = 0 for the point at infinity. The machine code has
   x = X/Z^2 and y = Y/Z^3, the C below x = X/Z and y = Y/Z, so nothing outside this file reads one
   but to ask whether its Z is zero; a point of x, y and 1 is the same point in both. A number
   outside is 48 bytes, big-endian, as SEC 1 writes it.

   Nothing here is taken from C's library, so a program without an operating system has the curve
   too. */

#include <stdbool.h>
#include <stdint.h>

/* `SG_NO_ASSEMBLY` builds a program without the machine code, for the tests of what the other
   processors run. */
#if (defined(__aarch64__) && !defined(__AARCH64EB__) || defined(__x86_64__)) && !defined(SG_NO_ASSEMBLY)
#define SG_P384_MACHINE_CODE 1
#else
#define SG_P384_MACHINE_CODE 0
#endif

#if SG_P384_MACHINE_CODE

static void sg_p384_words(uint64_t out[6], const uint8_t bytes[48]) {
    for (int i = 0; i < 6; i++) {
        uint64_t word = 0;
        for (int j = 0; j < 8; j++) {
            word = word << 8 | bytes[8 * (5 - i) + j];
        }
        out[i] = word;
    }
}

static void sg_p384_bytes(uint8_t bytes[48], const uint64_t a[6]) {
    for (int i = 0; i < 48; i++) {
        bytes[47 - i] = (uint8_t)(a[i / 8] >> (8 * (i % 8)));
    }
}

#if defined(__aarch64__)
/* Of each function s2n-bignum has two forms for ARM64, and this is the one that asks more of the
   processor's multiplier: it is the faster one on Apple's and on Arm's newer processors, and the
   smaller one. */
#include "s2n/arm/p384/p384_montjscalarmul_alt.S"
#include "s2n/arm/p384/p384_montjscalarmulbase_alt.S"
#include "s2n/arm/p384/p384_montjscalarmuldouble_VARIABLE_TIME_alt.S"
#include "s2n/arm/p384/bignum_montmul_p384_alt.S"
#include "s2n/arm/p384/bignum_montinv_p384.S"
#include "s2n/arm/p384/bignum_add_p384.S"
#include "s2n/arm/generic/bignum_modinv.S"
#include "s2n/arm/generic/bignum_montmul.S"
#include "s2n/arm/generic/bignum_modadd.S"
#else
/* On x86-64 one form asks for the instructions of BMI2 and ADX, which processors have had since
   2014 or so, and `_alt` for nothing. */
#include <cpuid.h>
#include "s2n/x86_att/p384/p384_montjscalarmul.S"
#include "s2n/x86_att/p384/p384_montjscalarmul_alt.S"
#include "s2n/x86_att/p384/p384_montjscalarmulbase.S"
#include "s2n/x86_att/p384/p384_montjscalarmulbase_alt.S"
#include "s2n/x86_att/p384/p384_montjscalarmuldouble_VARIABLE_TIME.S"
#include "s2n/x86_att/p384/p384_montjscalarmuldouble_VARIABLE_TIME_alt.S"
#include "s2n/x86_att/p384/bignum_montmul_p384.S"
#include "s2n/x86_att/p384/bignum_montmul_p384_alt.S"
#include "s2n/x86_att/p384/bignum_montinv_p384.S"
#include "s2n/x86_att/p384/bignum_add_p384.S"
#include "s2n/x86_att/generic/bignum_modinv.S"
#include "s2n/x86_att/generic/bignum_montmul.S"
#include "s2n/x86_att/generic/bignum_modadd.S"
#endif

/* Calls `name`, a function of s2n-bignum of two forms, in the one this processor runs best. */
#if defined(__aarch64__)
#define SG_P384_FORMS(name, parameters) extern void sg_s2n_##name##_alt parameters;
#define SG_P384_CALL(name, arguments) sg_s2n_##name##_alt arguments
#else
#define SG_P384_FORMS(name, parameters) \
    extern void sg_s2n_##name parameters; \
    extern void sg_s2n_##name##_alt parameters;
#define SG_P384_CALL(name, arguments) (sg_p384_newer() ? sg_s2n_##name arguments : sg_s2n_##name##_alt arguments)

/* Whether the processor has BMI2 and ADX: it is asked once, and any thread may ask and keep the
   same answer. `SG_NO_HARDWARE` builds a program that finds neither, for the tests. */
static bool sg_p384_newer(void) {
    static int answer = 0;
    int known = __atomic_load_n(&answer, __ATOMIC_RELAXED);
    if (known == 0) {
        known = 1;
#if !defined(SG_NO_HARDWARE)
        unsigned a, b, c, d;
        if (__get_cpuid_count(7, 0, &a, &b, &c, &d) && ((b >> 8) & 1) && ((b >> 19) & 1)) {
            known = 2;
        }
#endif
        __atomic_store_n(&answer, known, __ATOMIC_RELAXED);
    }
    return known == 2;
}
#endif

/* The three that multiply take a scalar of any six words, and a point of the curve: whether a
   point is on it is asked in `p384.sg`, before it comes here. */
SG_P384_FORMS(p384_montjscalarmul, (uint64_t *out, const uint64_t *scalar, const uint64_t *point))
SG_P384_FORMS(p384_montjscalarmulbase, (uint64_t *out, const uint64_t *scalar))
SG_P384_FORMS(p384_montjscalarmuldouble_VARIABLE_TIME, (uint64_t *out, const uint64_t *scalar, const uint64_t *point, const uint64_t *of_generator))
SG_P384_FORMS(bignum_montmul_p384, (uint64_t *out, const uint64_t *a, const uint64_t *b))
extern void sg_s2n_bignum_montinv_p384(uint64_t *out, const uint64_t *a);
extern void sg_s2n_bignum_add_p384(uint64_t *out, const uint64_t *a, const uint64_t *b);
/* These take a modulus of any length (`words`), and what they give may not lie where a number they
   read does. */
extern void sg_s2n_bignum_modinv(uint64_t words, uint64_t *out, const uint64_t *a, const uint64_t *modulus, uint64_t *room);
extern void sg_s2n_bignum_montmul(uint64_t words, uint64_t *out, const uint64_t *a, const uint64_t *b, const uint64_t *modulus);
extern void sg_s2n_bignum_modadd(uint64_t words, uint64_t *out, const uint64_t *a, const uint64_t *b, const uint64_t *modulus);

/* The order n, and 2^768 modulo p and modulo n, which bring a number into the domain. */
static const uint64_t sg_p384_order[6] = { 0xecec196accc52973, 0x581a0db248b0a77a, 0xc7634d81f4372ddf, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff };
static const uint64_t sg_p384_square[6] = { 0xfffffffe00000001, 0x0000000200000000, 0xfffffffe00000000, 0x0000000200000000, 0x0000000000000001, 0x0000000000000000 };
static const uint64_t sg_p384_scalar_square[6] = { 0x2d319b2419b409a9, 0xff3d81e5df1aa419, 0xbc3e483afcb82947, 0xd40d49174aab1cc5, 0x3fb05b7a28266895, 0x0c84ee012b39bf21 };

void sg_p384_mul(uint64_t out[6], const uint64_t a[6], const uint64_t b[6]) {
    SG_P384_CALL(bignum_montmul_p384, (out, a, b));
}

void sg_p384_add(uint64_t out[6], const uint64_t a[6], const uint64_t b[6]) {
    sg_s2n_bignum_add_p384(out, a, b);
}

void sg_p384_from_bytes(uint64_t out[6], const uint8_t bytes[48]) {
    uint64_t plain[6];
    sg_p384_words(plain, bytes);
    sg_p384_mul(out, plain, sg_p384_square);
}

static void sg_p384_to_bytes(uint8_t bytes[48], const uint64_t a[6]) {
    static const uint64_t one[6] = { 1 };
    uint64_t plain[6];
    sg_p384_mul(plain, a, one);
    sg_p384_bytes(bytes, plain);
}

void sg_p384_scalar_mul(uint64_t out[6], const uint64_t a[6], const uint64_t b[6]) {
    sg_s2n_bignum_montmul(6, out, a, b, sg_p384_order);
}

void sg_p384_scalar_add(uint64_t out[6], const uint64_t a[6], const uint64_t b[6]) {
    sg_s2n_bignum_modadd(6, out, a, b, sg_p384_order);
}

/* The product of Montgomery asks that its two numbers multiplied be no more than 2^384 n, so any
   48 bytes come out as a number below the order. */
void sg_p384_scalar_from_bytes(uint64_t out[6], const uint8_t bytes[48]) {
    uint64_t plain[6];
    sg_p384_words(plain, bytes);
    sg_p384_scalar_mul(out, plain, sg_p384_scalar_square);
}

void sg_p384_scalar_to_bytes(uint8_t bytes[48], const uint64_t a[6]) {
    static const uint64_t one[6] = { 1 };
    uint64_t plain[6];
    sg_p384_scalar_mul(plain, a, one);
    sg_p384_bytes(bytes, plain);
}

/* 1/a, for an `a` that is not zero. The number in the domain is 2^384 a, its inverse is
   1/(2^384 a), and each product by 2^768 takes it 2^384 up. */
void sg_p384_scalar_invert(uint64_t out[6], const uint64_t a[6]) {
    uint64_t inverse[6], up[6], room[18];
    sg_s2n_bignum_modinv(6, inverse, a, sg_p384_order, room);
    sg_p384_scalar_mul(up, inverse, sg_p384_scalar_square);
    sg_p384_scalar_mul(out, up, sg_p384_scalar_square);
}

/* The x and y of a point, and zeros for the point at infinity, whose Z has the inverse 0. */
void sg_p384_affine(uint8_t pair[96], const uint64_t point[18]) {
    uint64_t inverse[6], power[6], number[6];
    sg_s2n_bignum_montinv_p384(inverse, point + 12);
    sg_p384_mul(power, inverse, inverse);
    sg_p384_mul(number, point, power);
    sg_p384_to_bytes(pair, number);
    sg_p384_mul(power, power, inverse);
    sg_p384_mul(number, point + 6, power);
    sg_p384_to_bytes(pair + 48, number);
}

/* [scalar]P, in a time that depends on neither. */
void sg_p384_multiply(uint64_t out[18], const uint64_t point[18], const uint8_t scalar[48]) {
    uint64_t words[6];
    sg_p384_words(words, scalar);
    SG_P384_CALL(p384_montjscalarmul, (out, words, point));
}

/* The x and y of [scalar]G, and zeros for the point at infinity, in a time that does not depend on
   the scalar. The multiples of G it adds up are a table of the machine code's own, 46 KB. */
void sg_p384_multiply_generator(uint8_t pair[96], const uint8_t scalar[48]) {
    uint64_t words[6], point[18];
    sg_p384_words(words, scalar);
    SG_P384_CALL(p384_montjscalarmulbase, (point, words));
    sg_p384_affine(pair, point);
}

/* [scalar]P + [of_generator]G, for numbers that are no secret: it takes a time that depends on
   all of them. */
void sg_p384_multiply_both(uint64_t out[18], const uint64_t point[18], const uint8_t scalar[48], const uint8_t of_generator[48]) {
    uint64_t words[6], more[6];
    sg_p384_words(words, scalar);
    sg_p384_words(more, of_generator);
    SG_P384_CALL(p384_montjscalarmuldouble_VARIABLE_TIME, (out, words, point, more));
}

#else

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

/* The arithmetic of the field and of the scalars is fiat-crypto's (choices 3344 and 3345), proven
   correct and free of branches and of reads of memory that depend on what it computes. Each of its
   functions reads all it is given before it writes, so what it gives may lie where a number it
   reads does. fiat-crypto's bytes are little-endian; what is read from bytes is below the modulus:
   `std` checks that first. */

void sg_p384_mul(uint64_t out[6], const uint64_t a[6], const uint64_t b[6]) {
    fiat_p384_mul(out, a, b);
}

void sg_p384_add(uint64_t out[6], const uint64_t a[6], const uint64_t b[6]) {
    fiat_p384_add(out, a, b);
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

static void sg_p384_to_bytes(uint8_t bytes[48], const uint64_t a[6]) {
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

static void sg_p384_copy(uint64_t *to, const uint64_t *from, int count) {
    for (int i = 0; i < count; i++) {
        to[i] = from[i];
    }
}

/* `a` to the power n - 2, its inverse modulo the order (Fermat), and 0 for 0. The power is no
   secret, so each of its bits is a branch; `a` may be one, and is only multiplied. */
void sg_p384_scalar_invert(uint64_t out[6], const uint64_t a[6]) {
    static const uint64_t power[6] = { 0xecec196accc52971, 0x581a0db248b0a77a, 0xc7634d81f4372ddf, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff };
    uint64_t base[6], result[6];
    sg_p384_copy(base, a, 6);
    sg_p384_copy(result, a, 6);
    for (int i = 382; i >= 0; i--) {
        fiat_p384_scalar_square(result, result);
        if ((power[i / 64] >> (i % 64)) & 1) {
            fiat_p384_scalar_mul(result, result, base);
        }
    }
    sg_p384_copy(out, result, 6);
}

/* `a` to the power p - 2, its inverse in the field (Fermat), and 0 for 0. */
static void sg_p384_invert(uint64_t out[6], const uint64_t a[6]) {
    static const uint64_t power[6] = { 0x00000000fffffffd, 0xffffffff00000000, 0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff };
    uint64_t base[6], result[6];
    sg_p384_copy(base, a, 6);
    sg_p384_copy(result, a, 6);
    for (int i = 382; i >= 0; i--) {
        fiat_p384_square(result, result);
        if ((power[i / 64] >> (i % 64)) & 1) {
            fiat_p384_mul(result, result, base);
        }
    }
    sg_p384_copy(out, result, 6);
}

/* 1, b of the curve y^2 = x^3 - 3x + b, and the x and y of the generator G, in the domain. */
static const uint64_t sg_p384_one[6] = { 0xffffffff00000001, 0x00000000ffffffff, 0x0000000000000001, 0x0000000000000000, 0x0000000000000000, 0x0000000000000000 };
static const uint64_t sg_p384_coefficient[6] = { 0x081188719d412dcc, 0xf729add87a4c32ec, 0x77f2209b1920022e, 0xe3374bee94938ae2, 0xb62b21f41f022094, 0xcd08114b604fbff9 };
static const uint64_t sg_p384_generator[18] = {
    0x3dd0756649c0b528, 0x20e378e2a0d6ce38, 0x879c3afc541b4d6e, 0x6454868459a30eff, 0x812ff723614ede2b, 0x4d3aadc2299e1513,
    0x23043dad4b03a4fe, 0xa1bfa8bf7bb4a9ac, 0x8bade7562e83b050, 0xc6c3521968f4ffd9, 0xdd8002263969a840, 0x2b78abc25a15c5e9,
    0xffffffff00000001, 0x00000000ffffffff, 0x0000000000000001, 0x0000000000000000, 0x0000000000000000, 0x0000000000000000,
};

/* The points are added as Go's are: the complete formulas of Renes, Costello and Batina ("Complete
   addition formulas for prime order elliptic curves", 2015, algorithms 4 and 6, for a = -3) give
   one sum for any two points, the point at infinity (0 : 1 : 0) and a point added to itself among
   them, with no branch. */

/* p + q, by algorithm 4. */
static void sg_p384_point_add(uint64_t out[18], const uint64_t p[18], const uint64_t q[18]) {
    const uint64_t *x1 = p, *y1 = p + 6, *z1 = p + 12, *x2 = q, *y2 = q + 6, *z2 = q + 12;
    uint64_t t0[6], t1[6], t2[6], t3[6], t4[6], x3[6], y3[6], z3[6];
    fiat_p384_mul(t0, x1, x2);
    fiat_p384_mul(t1, y1, y2);
    fiat_p384_mul(t2, z1, z2);
    fiat_p384_add(t3, x1, y1);
    fiat_p384_add(t4, x2, y2);
    fiat_p384_mul(t3, t3, t4);
    fiat_p384_add(t4, t0, t1);
    fiat_p384_sub(t3, t3, t4);
    fiat_p384_add(t4, y1, z1);
    fiat_p384_add(x3, y2, z2);
    fiat_p384_mul(t4, t4, x3);
    fiat_p384_add(x3, t1, t2);
    fiat_p384_sub(t4, t4, x3);
    fiat_p384_add(x3, x1, z1);
    fiat_p384_add(y3, x2, z2);
    fiat_p384_mul(x3, x3, y3);
    fiat_p384_add(y3, t0, t2);
    fiat_p384_sub(y3, x3, y3);
    fiat_p384_mul(z3, sg_p384_coefficient, t2);
    fiat_p384_sub(x3, y3, z3);
    fiat_p384_add(z3, x3, x3);
    fiat_p384_add(x3, x3, z3);
    fiat_p384_sub(z3, t1, x3);
    fiat_p384_add(x3, t1, x3);
    fiat_p384_mul(y3, sg_p384_coefficient, y3);
    fiat_p384_add(t1, t2, t2);
    fiat_p384_add(t2, t1, t2);
    fiat_p384_sub(y3, y3, t2);
    fiat_p384_sub(y3, y3, t0);
    fiat_p384_add(t1, y3, y3);
    fiat_p384_add(y3, t1, y3);
    fiat_p384_add(t1, t0, t0);
    fiat_p384_add(t0, t1, t0);
    fiat_p384_sub(t0, t0, t2);
    fiat_p384_mul(t1, t4, y3);
    fiat_p384_mul(t2, t0, y3);
    fiat_p384_mul(y3, x3, z3);
    fiat_p384_add(y3, y3, t2);
    fiat_p384_mul(x3, t3, x3);
    fiat_p384_sub(x3, x3, t1);
    fiat_p384_mul(z3, t4, z3);
    fiat_p384_mul(t1, t3, t0);
    fiat_p384_add(z3, z3, t1);
    sg_p384_copy(out, x3, 6);
    sg_p384_copy(out + 6, y3, 6);
    sg_p384_copy(out + 12, z3, 6);
}

/* p + p, by algorithm 6. */
static void sg_p384_point_double(uint64_t out[18], const uint64_t p[18]) {
    const uint64_t *x = p, *y = p + 6, *z = p + 12;
    uint64_t t0[6], t1[6], t2[6], t3[6], x3[6], y3[6], z3[6];
    fiat_p384_square(t0, x);
    fiat_p384_square(t1, y);
    fiat_p384_square(t2, z);
    fiat_p384_mul(t3, x, y);
    fiat_p384_add(t3, t3, t3);
    fiat_p384_mul(z3, x, z);
    fiat_p384_add(z3, z3, z3);
    fiat_p384_mul(y3, sg_p384_coefficient, t2);
    fiat_p384_sub(y3, y3, z3);
    fiat_p384_add(x3, y3, y3);
    fiat_p384_add(y3, x3, y3);
    fiat_p384_sub(x3, t1, y3);
    fiat_p384_add(y3, t1, y3);
    fiat_p384_mul(y3, x3, y3);
    fiat_p384_mul(x3, x3, t3);
    fiat_p384_add(t3, t2, t2);
    fiat_p384_add(t2, t2, t3);
    fiat_p384_mul(z3, sg_p384_coefficient, z3);
    fiat_p384_sub(z3, z3, t2);
    fiat_p384_sub(z3, z3, t0);
    fiat_p384_add(t3, z3, z3);
    fiat_p384_add(z3, z3, t3);
    fiat_p384_add(t3, t0, t0);
    fiat_p384_add(t0, t3, t0);
    fiat_p384_sub(t0, t0, t2);
    fiat_p384_mul(t0, t0, z3);
    fiat_p384_add(y3, y3, t0);
    fiat_p384_mul(t0, y, z);
    fiat_p384_add(t0, t0, t0);
    fiat_p384_mul(z3, t0, z3);
    fiat_p384_sub(x3, x3, z3);
    fiat_p384_mul(z3, t0, t1);
    fiat_p384_add(z3, z3, z3);
    fiat_p384_add(z3, z3, z3);
    sg_p384_copy(out, x3, 6);
    sg_p384_copy(out + 6, y3, 6);
    sg_p384_copy(out + 12, z3, 6);
}

/* The x and y of a point, and zeros for the point at infinity, whose Z has the inverse 0. */
void sg_p384_affine(uint8_t pair[96], const uint64_t point[18]) {
    uint64_t inverse[6], number[6];
    sg_p384_invert(inverse, point + 12);
    fiat_p384_mul(number, point, inverse);
    sg_p384_to_bytes(pair, number);
    fiat_p384_mul(number, point + 6, inverse);
    sg_p384_to_bytes(pair + 48, number);
}

/* [scalar]P, four bits at a time from the highest: four doublings, then [the four bits]P from a
   table of [1]P to [15]P made here. Every entry of it is read, and the one taken is chosen by a
   mask, so the time depends on neither the scalar nor the point. */
void sg_p384_multiply(uint64_t out[18], const uint64_t point[18], const uint8_t scalar[48]) {
    uint64_t table[15][18], sum[18] = { 0 }, chosen[18];
    sg_p384_copy(table[0], point, 18);
    for (int i = 1; i < 15; i += 2) {
        sg_p384_point_double(table[i], table[i / 2]);
        sg_p384_point_add(table[i + 1], table[i], point);
    }
    sg_p384_copy(sum + 6, sg_p384_one, 6);
    for (int i = 0; i < 96; i++) {
        if (i != 0) {
            for (int j = 0; j < 4; j++) {
                sg_p384_point_double(sum, sum);
            }
        }
        uint64_t digit = (scalar[i / 2] >> (i % 2 == 0 ? 4 : 0)) & 15;
        for (int j = 0; j < 18; j++) {
            chosen[j] = j >= 6 && j < 12 ? sg_p384_one[j - 6] : 0;
        }
        for (uint64_t j = 1; j < 16; j++) {
            /* 1 where j is the digit: both are below 16. */
            fiat_p384_uint1 same = (fiat_p384_uint1)((fiat_p384_value_barrier_u64(j ^ digit) - 1) >> 63);
            fiat_p384_selectznz(chosen, same, chosen, table[j - 1]);
            fiat_p384_selectznz(chosen + 6, same, chosen + 6, table[j - 1] + 6);
            fiat_p384_selectznz(chosen + 12, same, chosen + 12, table[j - 1] + 12);
        }
        sg_p384_point_add(sum, sum, chosen);
    }
    sg_p384_copy(out, sum, 18);
}

/* The x and y of [scalar]G, and zeros for the point at infinity. */
void sg_p384_multiply_generator(uint8_t pair[96], const uint8_t scalar[48]) {
    uint64_t point[18];
    sg_p384_multiply(point, sg_p384_generator, scalar);
    sg_p384_affine(pair, point);
}

/* [scalar]P + [of_generator]G. */
void sg_p384_multiply_both(uint64_t out[18], const uint64_t point[18], const uint8_t scalar[48], const uint8_t of_generator[48]) {
    uint64_t one[18], other[18];
    sg_p384_multiply(one, point, scalar);
    sg_p384_multiply(other, sg_p384_generator, of_generator);
    sg_p384_point_add(out, one, other);
}

#endif
