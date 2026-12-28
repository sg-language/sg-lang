/* The curve P-256 (choice 4420): what `std/crypto/p256.sg` calls of its field, its scalars and
   its points. On ARM64 and x86-64 the arithmetic is s2n-bignum's (`src/runtime/s2n/`), machine
   code proven to give the right number in a time that does not depend on the numbers; on any
   other processor it is HACL*'s C (`src/runtime/hacl/`), proven to do the same.

   s2n-bignum: Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
   SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0

   An element of the field, modulo the prime p, and one of the scalars, modulo the order n of the
   curve, is four words of 64 bits, the lowest first, in the domain of Montgomery (times 2^256). A
   point is twelve: X, Y and Z of the field, Z = 0 for the point at infinity. The machine code has
   x = X/Z^2 and y = Y/Z^3, HACL* x = X/Z and y = Y/Z, so nothing outside this file reads one. A
   number outside is 32 bytes, big-endian, as SEC 1 writes it. */

#include <stdbool.h>
#include <stdint.h>
#include <string.h>

/* `SG_NO_ASSEMBLY` builds a program without the machine code, for the tests of what the other
   processors run. */
#if (defined(__aarch64__) && !defined(__AARCH64EB__) || defined(__x86_64__)) && !defined(SG_NO_ASSEMBLY)
#define SG_P256_MACHINE_CODE 1
#else
#define SG_P256_MACHINE_CODE 0
#endif

#include "p256_table.h"

static void sg_p256_words(uint64_t out[4], const uint8_t bytes[32]) {
    for (int i = 0; i < 4; i++) {
        uint64_t word = 0;
        for (int j = 0; j < 8; j++) {
            word = word << 8 | bytes[8 * (3 - i) + j];
        }
        out[i] = word;
    }
}

static void sg_p256_bytes(uint8_t bytes[32], const uint64_t a[4]) {
    for (int i = 0; i < 32; i++) {
        bytes[31 - i] = (uint8_t)(a[i / 8] >> (8 * (i % 8)));
    }
}

#if SG_P256_MACHINE_CODE
#if defined(__aarch64__)
/* Of each function s2n-bignum has two forms for ARM64, and this is the one that asks more of the
   processor's multiplier: it is the faster one on Apple's and on Arm's newer processors, and the
   smaller one. */
#include "s2n/arm/p256/p256_scalarmulbase_alt.S"
#include "s2n/arm/p256/p256_montjscalarmul_alt.S"
#include "s2n/arm/p256/p256_montjadd_alt.S"
#include "s2n/arm/p256/p256_montjmixadd_alt.S"
#include "s2n/arm/p256/p256_montjdouble_alt.S"
#include "s2n/arm/p256/bignum_montmul_p256_alt.S"
#include "s2n/arm/p256/bignum_montinv_p256.S"
#include "s2n/arm/p256/bignum_add_p256.S"
#include "s2n/arm/p256/bignum_sub_p256.S"
#include "s2n/arm/generic/bignum_modinv.S"
#include "s2n/arm/generic/bignum_montmul.S"
#include "s2n/arm/generic/bignum_modadd.S"
#else
/* On x86-64 one form asks for the instructions of BMI2 and ADX, which processors have had since
   2014 or so, and `_alt` for nothing. */
#include <cpuid.h>
#include "s2n/x86_att/p256/p256_scalarmulbase.S"
#include "s2n/x86_att/p256/p256_scalarmulbase_alt.S"
#include "s2n/x86_att/p256/p256_montjscalarmul.S"
#include "s2n/x86_att/p256/p256_montjscalarmul_alt.S"
#include "s2n/x86_att/p256/p256_montjadd.S"
#include "s2n/x86_att/p256/p256_montjadd_alt.S"
#include "s2n/x86_att/p256/p256_montjmixadd.S"
#include "s2n/x86_att/p256/p256_montjmixadd_alt.S"
#include "s2n/x86_att/p256/p256_montjdouble.S"
#include "s2n/x86_att/p256/p256_montjdouble_alt.S"
#include "s2n/x86_att/p256/bignum_montmul_p256.S"
#include "s2n/x86_att/p256/bignum_montmul_p256_alt.S"
#include "s2n/x86_att/p256/bignum_montinv_p256.S"
#include "s2n/x86_att/p256/bignum_add_p256.S"
#include "s2n/x86_att/p256/bignum_sub_p256.S"
#include "s2n/x86_att/generic/bignum_modinv.S"
#include "s2n/x86_att/generic/bignum_montmul.S"
#include "s2n/x86_att/generic/bignum_modadd.S"
#endif

/* Calls `name`, a function of s2n-bignum of two forms, in the one this processor runs best. */
#if defined(__aarch64__)
#define SG_P256_FORMS(name, parameters) extern void sg_s2n_##name##_alt parameters;
#define SG_P256_CALL(name, arguments) sg_s2n_##name##_alt arguments
#else
#define SG_P256_FORMS(name, parameters) \
    extern void sg_s2n_##name parameters; \
    extern void sg_s2n_##name##_alt parameters;
#define SG_P256_CALL(name, arguments) (sg_p256_newer() ? sg_s2n_##name arguments : sg_s2n_##name##_alt arguments)

/* Whether the processor has BMI2 and ADX: it is asked once, and any thread may ask and keep the
   same answer. `SG_NO_HARDWARE` builds a program that finds neither, for the tests. */
static bool sg_p256_newer(void) {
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

SG_P256_FORMS(p256_scalarmulbase, (uint64_t *out, const uint64_t *scalar, uint64_t bits, const uint64_t *multiples))
SG_P256_FORMS(p256_montjscalarmul, (uint64_t *out, const uint64_t *scalar, const uint64_t *point))
SG_P256_FORMS(p256_montjadd, (uint64_t *out, const uint64_t *a, const uint64_t *b))
SG_P256_FORMS(p256_montjmixadd, (uint64_t *out, const uint64_t *a, const uint64_t *b))
SG_P256_FORMS(p256_montjdouble, (uint64_t *out, const uint64_t *a))
SG_P256_FORMS(bignum_montmul_p256, (uint64_t *out, const uint64_t *a, const uint64_t *b))
extern void sg_s2n_bignum_montinv_p256(uint64_t *out, const uint64_t *a);
extern void sg_s2n_bignum_add_p256(uint64_t *out, const uint64_t *a, const uint64_t *b);
extern void sg_s2n_bignum_sub_p256(uint64_t *out, const uint64_t *a, const uint64_t *b);
/* These take a modulus of any length (`words`), and what they give may not lie where a number they
   read does. */
extern void sg_s2n_bignum_modinv(uint64_t words, uint64_t *out, const uint64_t *a, const uint64_t *modulus, uint64_t *room);
extern void sg_s2n_bignum_montmul(uint64_t words, uint64_t *out, const uint64_t *a, const uint64_t *b, const uint64_t *modulus);
extern void sg_s2n_bignum_modadd(uint64_t words, uint64_t *out, const uint64_t *a, const uint64_t *b, const uint64_t *modulus);

/* The order n, and 2^512 modulo p and modulo n, which bring a number into the domain. */
static const uint64_t sg_p256_order[4] = { 0xf3b9cac2fc632551, 0xbce6faada7179e84, 0xffffffffffffffff, 0xffffffff00000000 };
static const uint64_t sg_p256_square[4] = { 0x0000000000000003, 0xfffffffbffffffff, 0xfffffffffffffffe, 0x00000004fffffffd };
static const uint64_t sg_p256_scalar_square[4] = { 0x83244c95be79eea2, 0x4699799c49bd6fa6, 0x2845b2392b6bec59, 0x66e12d94f3d95620 };

void sg_p256_mul(uint64_t out[4], const uint64_t a[4], const uint64_t b[4]) {
    SG_P256_CALL(bignum_montmul_p256, (out, a, b));
}

void sg_p256_add(uint64_t out[4], const uint64_t a[4], const uint64_t b[4]) {
    sg_s2n_bignum_add_p256(out, a, b);
}

void sg_p256_sub(uint64_t out[4], const uint64_t a[4], const uint64_t b[4]) {
    sg_s2n_bignum_sub_p256(out, a, b);
}

void sg_p256_from_bytes(uint64_t out[4], const uint8_t bytes[32]) {
    uint64_t plain[4];
    sg_p256_words(plain, bytes);
    sg_p256_mul(out, plain, sg_p256_square);
}

void sg_p256_to_bytes(uint8_t bytes[32], const uint64_t a[4]) {
    static const uint64_t one[4] = { 1 };
    uint64_t plain[4];
    sg_p256_mul(plain, a, one);
    sg_p256_bytes(bytes, plain);
}

void sg_p256_scalar_mul(uint64_t out[4], const uint64_t a[4], const uint64_t b[4]) {
    sg_s2n_bignum_montmul(4, out, a, b, sg_p256_order);
}

void sg_p256_scalar_add(uint64_t out[4], const uint64_t a[4], const uint64_t b[4]) {
    sg_s2n_bignum_modadd(4, out, a, b, sg_p256_order);
}

/* The product of Montgomery asks that its two numbers multiplied be no more than 2^256 n, so any
   32 bytes come out as a number below the order. */
void sg_p256_scalar_from_bytes(uint64_t out[4], const uint8_t bytes[32]) {
    uint64_t plain[4];
    sg_p256_words(plain, bytes);
    sg_p256_scalar_mul(out, plain, sg_p256_scalar_square);
}

void sg_p256_scalar_to_bytes(uint8_t bytes[32], const uint64_t a[4]) {
    static const uint64_t one[4] = { 1 };
    uint64_t plain[4];
    sg_p256_scalar_mul(plain, a, one);
    sg_p256_bytes(bytes, plain);
}

/* 1/a, for an `a` that is not zero. The number in the domain is 2^256 a, its inverse is
   1/(2^256 a), and each product by 2^512 takes it 2^256 up. */
void sg_p256_scalar_invert(uint64_t out[4], const uint64_t a[4]) {
    uint64_t inverse[4], up[4], room[12];
    sg_s2n_bignum_modinv(4, inverse, a, sg_p256_order, room);
    sg_p256_scalar_mul(up, inverse, sg_p256_scalar_square);
    sg_p256_scalar_mul(out, up, sg_p256_scalar_square);
}

void sg_p256_multiply(uint64_t out[12], const uint64_t point[12], const uint8_t scalar[32]) {
    uint64_t words[4];
    sg_p256_words(words, scalar);
    SG_P256_CALL(p256_montjscalarmul, (out, words, point));
}

/* The x and y of [scalar]G, and zeros for the point at infinity. */
void sg_p256_multiply_generator(uint8_t pair[64], const uint8_t scalar[32]) {
    uint64_t words[4], both[8];
    sg_p256_words(words, scalar);
    SG_P256_CALL(p256_scalarmulbase, (both, words, SG_P256_BITS, sg_p256_multiples));
    sg_p256_bytes(pair, both);
    sg_p256_bytes(pair + 32, both + 4);
}

/* The x and y of a point, and zeros for the point at infinity, whose Z has the inverse 0. */
void sg_p256_affine(uint8_t pair[64], const uint64_t point[12]) {
    uint64_t inverse[4], power[4], number[4];
    sg_s2n_bignum_montinv_p256(inverse, point + 8);
    sg_p256_mul(power, inverse, inverse);
    sg_p256_mul(number, point, power);
    sg_p256_to_bytes(pair, number);
    sg_p256_mul(power, power, inverse);
    sg_p256_mul(number, point + 4, power);
    sg_p256_to_bytes(pair + 32, number);
}

/* What follows is for numbers that are no secret: it takes a time that depends on them. */

static bool sg_p256_is_zero(const uint64_t a[4]) {
    return (a[0] | a[1] | a[2] | a[3]) == 0;
}

/* Whether x of `point`, which is not at infinity, is `x`: X = x Z^2. */
bool sg_p256_has_x(const uint64_t point[12], const uint64_t x[4]) {
    uint64_t square[4], wanted[4];
    sg_p256_mul(square, point + 8, point + 8);
    sg_p256_mul(wanted, x, square);
    return memcmp(wanted, point, sizeof wanted) == 0;
}

void sg_p256_double(uint64_t point[12]) {
    SG_P256_CALL(p256_montjdouble, (point, point));
}

/* The sum of two points is proven for any two but a point and itself. Of those the machine code
   makes a Z of zero, as of a point and its negative, whose sum is at infinity: so where a sum of
   two points that are not at infinity has none, whether they are one point is asked. */
static bool sg_p256_same(const uint64_t a[12], const uint64_t b[12]) {
    uint64_t of_a[4], of_b[4], left[4], right[4];
    sg_p256_mul(of_a, a + 8, a + 8);
    sg_p256_mul(of_b, b + 8, b + 8);
    sg_p256_mul(left, a, of_b);
    sg_p256_mul(right, b, of_a);
    if (memcmp(left, right, sizeof left) != 0) {
        return false;
    }
    sg_p256_mul(of_a, of_a, a + 8);
    sg_p256_mul(of_b, of_b, b + 8);
    sg_p256_mul(left, a + 4, of_b);
    sg_p256_mul(right, b + 4, of_a);
    return memcmp(left, right, sizeof left) == 0;
}

/* Adds `more` to `point`. */
void sg_p256_sum(uint64_t point[12], const uint64_t more[12]) {
    uint64_t sum[12];
    SG_P256_CALL(p256_montjadd, (sum, point, more));
    if (sg_p256_is_zero(sum + 8) && !sg_p256_is_zero(point + 8) && !sg_p256_is_zero(more + 8) && sg_p256_same(point, more)) {
        sg_p256_double(point);
        return;
    }
    memcpy(point, sum, sizeof sum);
}

/* Adds [2 index + 1]G to `point`, or takes it away. */
void sg_p256_sum_generator(uint64_t point[12], uint32_t index, bool negative) {
    static const uint64_t zero[4] = { 0 }, one[4] = { 0x0000000000000001, 0xffffffff00000000, 0xffffffffffffffff, 0x00000000fffffffe };
    uint64_t sum[12], more[12];
    memcpy(more, sg_p256_odd_multiples + 8 * index, 8 * sizeof(uint64_t));
    memcpy(more + 8, one, sizeof one);
    if (negative) {
        sg_p256_sub(more + 4, zero, more + 4);
    }
    SG_P256_CALL(p256_montjmixadd, (sum, point, more));
    if (sg_p256_is_zero(sum + 8) && !sg_p256_is_zero(point + 8) && sg_p256_same(point, more)) {
        sg_p256_double(point);
        return;
    }
    memcpy(point, sum, sizeof sum);
}

#else

#include "Hacl_Hash_SHA2.c"
#include "Hacl_P256.c"

/* The functions HACL* keeps to its file, by the names `src/hacl.rs` gives them. HACL* writes no
   `const`, and changes nothing it only reads. */
#define SG_P256_HACL(name) SG_HACL_GCC_COMPATIBLE_HACL_P256_C_##name
#define SG_P256_READ(a) ((uint64_t *)(uintptr_t)(a))

void sg_p256_mul(uint64_t out[4], const uint64_t a[4], const uint64_t b[4]) {
    SG_P256_HACL(fmul0)(out, SG_P256_READ(a), SG_P256_READ(b));
}

void sg_p256_add(uint64_t out[4], const uint64_t a[4], const uint64_t b[4]) {
    SG_P256_HACL(fadd0)(out, SG_P256_READ(a), SG_P256_READ(b));
}

void sg_p256_sub(uint64_t out[4], const uint64_t a[4], const uint64_t b[4]) {
    SG_P256_HACL(fsub0)(out, SG_P256_READ(a), SG_P256_READ(b));
}

void sg_p256_from_bytes(uint64_t out[4], const uint8_t bytes[32]) {
    uint64_t plain[4];
    sg_p256_words(plain, bytes);
    SG_P256_HACL(to_mont)(out, plain);
}

void sg_p256_to_bytes(uint8_t bytes[32], const uint64_t a[4]) {
    uint64_t plain[4];
    SG_P256_HACL(from_mont)(plain, SG_P256_READ(a));
    sg_p256_bytes(bytes, plain);
}

void sg_p256_scalar_mul(uint64_t out[4], const uint64_t a[4], const uint64_t b[4]) {
    SG_P256_HACL(qmul)(out, SG_P256_READ(a), SG_P256_READ(b));
}

void sg_p256_scalar_add(uint64_t out[4], const uint64_t a[4], const uint64_t b[4]) {
    SG_P256_HACL(qadd)(out, SG_P256_READ(a), SG_P256_READ(b));
}

void sg_p256_scalar_from_bytes(uint64_t out[4], const uint8_t bytes[32]) {
    static const uint64_t square[4] = { 0x83244c95be79eea2, 0x4699799c49bd6fa6, 0x2845b2392b6bec59, 0x66e12d94f3d95620 };
    uint64_t plain[4];
    sg_p256_words(plain, bytes);
    sg_p256_scalar_mul(out, plain, square);
}

void sg_p256_scalar_to_bytes(uint8_t bytes[32], const uint64_t a[4]) {
    uint64_t plain[4];
    SG_P256_HACL(from_qmont)(plain, SG_P256_READ(a));
    sg_p256_bytes(bytes, plain);
}

void sg_p256_scalar_invert(uint64_t out[4], const uint64_t a[4]) {
    SG_P256_HACL(qinv)(out, SG_P256_READ(a));
}

void sg_p256_multiply(uint64_t out[12], const uint64_t point[12], const uint8_t scalar[32]) {
    uint64_t words[4];
    sg_p256_words(words, scalar);
    SG_P256_HACL(point_mul)(out, words, SG_P256_READ(point));
}

void sg_p256_affine(uint8_t pair[64], const uint64_t point[12]) {
    uint64_t both[8];
    SG_P256_HACL(to_aff_point)(both, SG_P256_READ(point));
    sg_p256_bytes(pair, both);
    sg_p256_bytes(pair + 32, both + 4);
}

void sg_p256_multiply_generator(uint8_t pair[64], const uint8_t scalar[32]) {
    uint64_t words[4], point[12];
    sg_p256_words(words, scalar);
    SG_P256_HACL(point_mul_g)(point, words);
    sg_p256_affine(pair, point);
}

bool sg_p256_has_x(const uint64_t point[12], const uint64_t x[4]) {
    uint64_t wanted[4];
    sg_p256_mul(wanted, x, point + 8);
    return memcmp(wanted, point, sizeof wanted) == 0;
}

void sg_p256_double(uint64_t point[12]) {
    SG_P256_HACL(point_double)(point, point);
}

void sg_p256_sum(uint64_t point[12], const uint64_t more[12]) {
    SG_P256_HACL(point_add)(point, point, SG_P256_READ(more));
}

void sg_p256_sum_generator(uint64_t point[12], uint32_t index, bool negative) {
    uint64_t more[12];
    memcpy(more, sg_p256_odd_multiples + 8 * index, 8 * sizeof(uint64_t));
    SG_P256_HACL(make_fone)(more + 8);
    SG_P256_HACL(fnegate_conditional_vartime)(more + 4, negative);
    sg_p256_sum(point, more);
}

#endif
