/* X25519 (choice 4434): what `std/crypto/x25519.sg` calls of Curve25519, the function of RFC 7748
   that makes a public value of a secret, and the secret two sides share of the secret of one and
   the public value of the other. On ARM64 and x86-64 it is s2n-bignum's (`src/runtime/s2n/`),
   machine code proven to give what the RFC says for every 32 bytes of a secret and of a public
   value, in a time that does not depend on them; on any other processor it is HACL*'s C
   (`src/runtime/hacl/`), proven to do the same.

   s2n-bignum: Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
   SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0

   A secret and a public value are 32 bytes each, the lowest first, at any address. The function
   itself sets and clears the bits of a secret that the RFC names, does not read the highest bit of
   a public value, and takes a value that is not below the prime 2^255 - 19 for what the prime
   leaves of it. */

#include <stdbool.h>
#include <stdint.h>

/* `SG_NO_ASSEMBLY` builds a program without the machine code, for the tests of what the other
   processors run. */
#if (defined(__aarch64__) && !defined(__AARCH64EB__) || defined(__x86_64__)) && !defined(SG_NO_ASSEMBLY)
#define SG_X25519_MACHINE_CODE 1
#else
#define SG_X25519_MACHINE_CODE 0
#endif

#if SG_X25519_MACHINE_CODE
#if defined(__aarch64__)
/* Of each function s2n-bignum has two forms for ARM64, and this is the one that asks more of the
   processor's multiplier: it is the faster one on Apple's and on Arm's newer processors. Each is
   the file that reads bytes, which may lie at any address; the others read words. */
#include "s2n/arm/curve25519/curve25519_x25519_byte_alt.S"
#include "s2n/arm/curve25519/curve25519_x25519base_byte_alt.S"
extern void sg_s2n_curve25519_x25519_byte_alt(uint8_t *out, const uint8_t *secret, const uint8_t *point);
extern void sg_s2n_curve25519_x25519base_byte_alt(uint8_t *out, const uint8_t *secret);

static void sg_x25519_multiply(uint8_t out[32], const uint8_t secret[32], const uint8_t point[32]) {
    sg_s2n_curve25519_x25519_byte_alt(out, secret, point);
}

static void sg_x25519_multiply_base(uint8_t out[32], const uint8_t secret[32]) {
    sg_s2n_curve25519_x25519base_byte_alt(out, secret);
}
#else
/* On x86-64 one form asks for the instructions of BMI2 and ADX, which processors have had since
   2014 or so, and `_alt` for nothing; a file has a second name for its function, under which it
   reads bytes. The function for the base point holds a table of 48 KB in its file, so only its
   first form is here: a processor without those instructions multiplies the base point as it
   does any other point, which the RFC says is the same, and takes nearly four times as long. */
#include <cpuid.h>
#include "s2n/x86_att/curve25519/curve25519_x25519.S"
#include "s2n/x86_att/curve25519/curve25519_x25519_alt.S"
#include "s2n/x86_att/curve25519/curve25519_x25519base.S"
extern void sg_s2n_curve25519_x25519_byte(uint8_t *out, const uint8_t *secret, const uint8_t *point);
extern void sg_s2n_curve25519_x25519_byte_alt(uint8_t *out, const uint8_t *secret, const uint8_t *point);
extern void sg_s2n_curve25519_x25519base_byte(uint8_t *out, const uint8_t *secret);

/* Whether the processor has BMI2 and ADX: it is asked once, and any thread may ask and keep the
   same answer. `SG_NO_HARDWARE` builds a program that finds neither, for the tests. */
static bool sg_x25519_newer(void) {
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

static void sg_x25519_multiply(uint8_t out[32], const uint8_t secret[32], const uint8_t point[32]) {
    if (sg_x25519_newer()) {
        sg_s2n_curve25519_x25519_byte(out, secret, point);
    } else {
        sg_s2n_curve25519_x25519_byte_alt(out, secret, point);
    }
}

static void sg_x25519_multiply_base(uint8_t out[32], const uint8_t secret[32]) {
    static const uint8_t base[32] = { 9 };
    if (sg_x25519_newer()) {
        sg_s2n_curve25519_x25519base_byte(out, secret);
    } else {
        sg_s2n_curve25519_x25519_byte_alt(out, secret, base);
    }
}
#endif

/* The public value of a secret: the base point, whose value is 9, multiplied by it. */
void sg_x25519_public_value(uint8_t out[32], const uint8_t secret[32]) {
    sg_x25519_multiply_base(out, secret);
}

/* The secret two sides share, of the secret of this one and the public value of the other, and
   whether there is one. A value of small order gives zeros under every secret, which is no secret
   (RFC 7748, 6.1), and the machine code does not look for that; whether it is so depends on the
   public value alone. */
bool sg_x25519_agree(uint8_t agreed[32], const uint8_t secret[32], const uint8_t theirs[32]) {
    sg_x25519_multiply(agreed, secret, theirs);
    uint8_t any = 0;
    for (int i = 0; i < 32; i++) {
        any |= agreed[i];
    }
    return any != 0;
}

#else

#include "Hacl_Curve25519_51.c"

/* HACL* writes no `const`, and changes nothing it only reads. */
#define SG_X25519_READ(bytes) ((uint8_t *)(uintptr_t)(bytes))

void sg_x25519_public_value(uint8_t out[32], const uint8_t secret[32]) {
    Hacl_Curve25519_51_secret_to_public(out, SG_X25519_READ(secret));
}

bool sg_x25519_agree(uint8_t agreed[32], const uint8_t secret[32], const uint8_t theirs[32]) {
    return Hacl_Curve25519_51_ecdh(agreed, SG_X25519_READ(secret), SG_X25519_READ(theirs));
}

#endif
