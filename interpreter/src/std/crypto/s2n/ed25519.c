/* Ed25519 (choice 4428): what `std/crypto/signature.sg` calls of the curve edwards25519 and of the
   numbers modulo the order of its base point. On ARM64 and x86-64 the arithmetic is s2n-bignum's
   (`src/runtime/s2n/`), machine code proven to give the right point or number in a time that does
   not depend on what it is given; on any other processor it is HACL*'s C (`src/runtime/hacl/`),
   proven to do the same.

   s2n-bignum: Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
   SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0

   A number is 32 bytes, the lowest first, and a point the 32 bytes RFC 8032 writes it as: its y,
   and the lowest bit of its x in the highest bit. The hash of a signature (SHA-512) and the steps
   around these functions are SG's own. */

#include <stdbool.h>
#include <stdint.h>
#include <string.h>

/* `SG_NO_ASSEMBLY` builds a program without the machine code, for the tests of what the other
   processors run. */
#if (defined(__aarch64__) && !defined(__AARCH64EB__) || defined(__x86_64__)) && !defined(SG_NO_ASSEMBLY)
#define SG_ED25519_MACHINE_CODE 1
#else
#define SG_ED25519_MACHINE_CODE 0
#endif

#if SG_ED25519_MACHINE_CODE
#if defined(__aarch64__)
/* Of each function s2n-bignum has two forms for ARM64, and this is the one that asks more of the
   processor's multiplier: it is the faster one on Apple's and on Arm's newer processors. */
#include "s2n/arm/curve25519/edwards25519_scalarmulbase_alt.S"
#include "s2n/arm/curve25519/edwards25519_scalarmuldouble_alt.S"
#include "s2n/arm/curve25519/edwards25519_decode_alt.S"
#include "s2n/arm/curve25519/edwards25519_encode.S"
#include "s2n/arm/curve25519/bignum_mod_n25519.S"
#include "s2n/arm/curve25519/bignum_madd_n25519_alt.S"
#include "s2n/arm/curve25519/bignum_neg_p25519.S"
#else
/* On x86-64 one form asks for the instructions of BMI2 and ADX, which processors have had since
   2014 or so, and `_alt` for nothing. */
#include <cpuid.h>
#include "s2n/x86_att/curve25519/edwards25519_scalarmulbase.S"
#include "s2n/x86_att/curve25519/edwards25519_scalarmulbase_alt.S"
#include "s2n/x86_att/curve25519/edwards25519_scalarmuldouble.S"
#include "s2n/x86_att/curve25519/edwards25519_scalarmuldouble_alt.S"
#include "s2n/x86_att/curve25519/edwards25519_decode.S"
#include "s2n/x86_att/curve25519/edwards25519_decode_alt.S"
#include "s2n/x86_att/curve25519/edwards25519_encode.S"
#include "s2n/x86_att/curve25519/bignum_mod_n25519.S"
#include "s2n/x86_att/curve25519/bignum_madd_n25519.S"
#include "s2n/x86_att/curve25519/bignum_madd_n25519_alt.S"
#include "s2n/x86_att/curve25519/bignum_neg_p25519.S"
#endif

/* Calls `name`, a function of s2n-bignum of two forms, in the one this processor runs best. */
#if defined(__aarch64__)
#define SG_ED25519_FORMS(result, name, parameters) extern result sg_s2n_##name##_alt parameters;
#define SG_ED25519_CALL(name, arguments) sg_s2n_##name##_alt arguments
#else
#define SG_ED25519_FORMS(result, name, parameters) \
    extern result sg_s2n_##name parameters; \
    extern result sg_s2n_##name##_alt parameters;
#define SG_ED25519_CALL(name, arguments) (sg_ed25519_newer() ? sg_s2n_##name arguments : sg_s2n_##name##_alt arguments)

/* Whether the processor has BMI2 and ADX: it is asked once, and any thread may ask and keep the
   same answer. `SG_NO_HARDWARE` builds a program that finds neither, for the tests. */
static bool sg_ed25519_newer(void) {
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

/* The machine code reads a number as four words of 64 bits, the lowest first, which on these
   processors are its bytes; a point as eight, x and then y, both below the prime 2^255 - 19. The
   bytes of SG may lie at any address, so a number is copied to words of the function's own. */
SG_ED25519_FORMS(void, edwards25519_scalarmulbase, (uint64_t *out, const uint64_t *scalar))
SG_ED25519_FORMS(void, edwards25519_scalarmuldouble, (uint64_t *out, const uint64_t *scalar, const uint64_t *point, const uint64_t *base_scalar))
SG_ED25519_FORMS(uint64_t, edwards25519_decode, (uint64_t *out, const uint8_t *encoded))
SG_ED25519_FORMS(void, bignum_madd_n25519, (uint64_t *out, const uint64_t *a, const uint64_t *b, const uint64_t *c))
extern void sg_s2n_edwards25519_encode(uint8_t *encoded, const uint64_t *point);
extern void sg_s2n_bignum_mod_n25519(uint64_t *out, uint64_t words, const uint64_t *a);
extern void sg_s2n_bignum_neg_p25519(uint64_t *out, const uint64_t *a);

/* The point `scalar` times the base point: the public key of a scalar, and the first half of a
   signature. The scalar is any number of 256 bits. */
void sg_ed25519_multiply_base(uint8_t out[32], const uint8_t scalar[32]) {
    uint64_t number[4], point[8];
    memcpy(number, scalar, sizeof number);
    SG_ED25519_CALL(edwards25519_scalarmulbase, (point, number));
    sg_s2n_edwards25519_encode(out, point);
}

/* A hash of 64 bytes modulo the order of the base point. */
void sg_ed25519_reduce(uint8_t out[32], const uint8_t wide[64]) {
    uint64_t number[8], reduced[4];
    memcpy(number, wide, sizeof number);
    sg_s2n_bignum_mod_n25519(reduced, 8, number);
    memcpy(out, reduced, sizeof reduced);
}

/* a b + c modulo the order of the base point, the second half of a signature. `a` and `b` are any
   numbers of 256 bits, and `c` is below the order. */
void sg_ed25519_multiply_add(uint8_t out[32], const uint8_t a[32], const uint8_t b[32], const uint8_t c[32]) {
    uint64_t first[4], second[4], third[4], sum[4];
    memcpy(first, a, sizeof first);
    memcpy(second, b, sizeof second);
    memcpy(third, c, sizeof third);
    SG_ED25519_CALL(bignum_madd_n25519, (sum, first, second, third));
    memcpy(out, sum, sizeof sum);
}

/* What follows is for bytes that are no secret. */

/* Whether 32 bytes are a point of the curve, written the one way RFC 8032 writes it: a y below
   the prime that has an x, and no sign for an x of zero. */
bool sg_ed25519_is_point(const uint8_t encoded[32]) {
    uint64_t point[8];
    return SG_ED25519_CALL(edwards25519_decode, (point, encoded)) == 0;
}

/* Whether a signature (R, then S) holds under the public key A for the hash k of R, A and the
   message, which is below the order: S is below the order, A is a point, and S B - k A is written
   as R is. The sum is that of the numbers as they are for every point of the curve, also one that
   is not a multiple of the base point; and what is not written the one way a point is written is
   no R, since the bytes of the sum are compared. */
bool sg_ed25519_holds(const uint8_t key[32], const uint8_t challenge[32], const uint8_t signature[64]) {
    uint64_t point[8], scalar[4], answer[4], reduced[4], sum[8];
    uint8_t encoded[32];
    memcpy(answer, signature + 32, sizeof answer);
    /* A number below the order is the one that stays as it is modulo the order. */
    sg_s2n_bignum_mod_n25519(reduced, 4, answer);
    if (memcmp(reduced, answer, sizeof answer) != 0 || SG_ED25519_CALL(edwards25519_decode, (point, key)) != 0) {
        return false;
    }
    /* -A is A with its x negated. */
    sg_s2n_bignum_neg_p25519(point, point);
    memcpy(scalar, challenge, sizeof scalar);
    SG_ED25519_CALL(edwards25519_scalarmuldouble, (sum, scalar, point, answer));
    sg_s2n_edwards25519_encode(encoded, sum);
    return memcmp(encoded, signature, sizeof encoded) == 0;
}

#else

#include "Hacl_Curve25519_51.c"
#include "Hacl_Hash_SHA2.c"
#include "Hacl_Ed25519.c"

/* The functions HACL* keeps to its file, by the names `src/hacl.rs` gives them. HACL* writes no
   `const`, and changes nothing it only reads. A number modulo the order is five words of 56 bits
   to it, and a point twenty words. */
#define SG_ED25519_HACL(name) SG_HACL_GCC_COMPATIBLE_HACL_ED25519_C_##name
#define SG_ED25519_READ(bytes) ((uint8_t *)(uintptr_t)(bytes))

void sg_ed25519_multiply_base(uint8_t out[32], const uint8_t scalar[32]) {
    SG_ED25519_HACL(point_mul_g_compress)(out, SG_ED25519_READ(scalar));
}

void sg_ed25519_reduce(uint8_t out[32], const uint8_t wide[64]) {
    uint64_t number[10] = { 0 }, reduced[5] = { 0 };
    SG_ED25519_HACL(load_64_bytes)(number, SG_ED25519_READ(wide));
    SG_ED25519_HACL(barrett_reduction)(reduced, number);
    SG_ED25519_HACL(store_56)(out, reduced);
}

void sg_ed25519_multiply_add(uint8_t out[32], const uint8_t a[32], const uint8_t b[32], const uint8_t c[32]) {
    uint64_t first[5] = { 0 }, second[5] = { 0 }, third[5] = { 0 };
    SG_ED25519_HACL(load_32_bytes)(first, SG_ED25519_READ(a));
    SG_ED25519_HACL(load_32_bytes)(second, SG_ED25519_READ(b));
    SG_ED25519_HACL(load_32_bytes)(third, SG_ED25519_READ(c));
    SG_ED25519_HACL(mul_modq)(second, first, second);
    SG_ED25519_HACL(add_modq)(second, third, second);
    SG_ED25519_HACL(store_56)(out, second);
}

bool sg_ed25519_is_point(const uint8_t encoded[32]) {
    uint64_t point[20] = { 0 };
    return Hacl_Impl_Ed25519_PointDecompress_point_decompress(point, SG_ED25519_READ(encoded));
}

bool sg_ed25519_holds(const uint8_t key[32], const uint8_t challenge[32], const uint8_t signature[64]) {
    uint64_t point[20] = { 0 }, sum[20] = { 0 }, answer[5] = { 0 };
    uint8_t encoded[32];
    SG_ED25519_HACL(load_32_bytes)(answer, SG_ED25519_READ(signature + 32));
    if (SG_ED25519_HACL(gte_q)(answer) || !Hacl_Impl_Ed25519_PointDecompress_point_decompress(point, SG_ED25519_READ(key))) {
        return false;
    }
    SG_ED25519_HACL(point_negate_mul_double_g_vartime)(sum, SG_ED25519_READ(signature + 32), SG_ED25519_READ(challenge), point);
    Hacl_Impl_Ed25519_PointCompress_point_compress(encoded, sum);
    return memcmp(encoded, signature, sizeof encoded) == 0;
}

#endif
