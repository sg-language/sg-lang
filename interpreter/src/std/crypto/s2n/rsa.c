/* The arithmetic of RSA (choice 4427): what `std/crypto/rsa.sg` calls of numbers modulo an odd
   one. On ARM64 and x86-64 every product, sum and comparison is s2n-bignum's (`src/runtime/s2n/`),
   machine code proven to give the right number in a time that does not depend on the numbers; on
   any other processor the arithmetic is HACL*'s C (`src/runtime/hacl/`), proven to do the same.

   s2n-bignum: Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
   SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0

   A number is its words of 64 bits, the lowest first. `words`, those of a modulus, are a multiple
   of 8, 16 or more, and the top ones may be zeros. Of a modulus the arithmetic needs some numbers
   that are found once, when a key is read (`sg_rsa_prepare`): they are `kept` with it, in
   `2 words + 8` words. What a function finds on its way it writes to `room`, as many words as
   `sg_rsa_room` says, so that the caller can wipe it. No number a function is given may lie where
   it writes. */

#include <stdbool.h>
#include <stdint.h>
#include <string.h>

/* The words of `room`: those of the 32 powers of a number come on top for `sg_rsa_power` alone. */
uint64_t sg_rsa_room(uint64_t words, bool power) {
    return (power ? 40 : 8) * words + 160;
}

/* `SG_NO_ASSEMBLY` builds a program without the machine code, for the tests of what the other
   processors run. */
#if (defined(__aarch64__) && !defined(__AARCH64EB__) || defined(__x86_64__)) && !defined(SG_NO_ASSEMBLY)

/* A product of Montgomery is a product of `words` words by `words`, and its reduction: the one
   number below 2^(64 words) that is the product divided by 2^(64 words), modulo the modulus. Both
   are made of products of whole blocks, in one of two ways:

   - Large blocks: of 32 words, 16 or 8, by functions that make few multiplications and many sums
     (Karatsuba's way), and a reduction of s2n-bignum's own. On x86-64 they ask for the instructions
     of BMI2 and ADX, which processors have had since 2014 or so, and are the faster way on each that
     has them. On ARM64 they are the faster way where a multiplication takes the processor several
     cycles, as on Arm's Neoverse N1.
   - Small blocks: of 8 words, by the functions named `_alt`, which multiply each word by each and ask
     for nothing, and the reduction made of the same products. They are the faster way on Apple's
     processors and on Arm's newer ones, which begin a multiplication or two in every cycle.

   Apple's processors, and those Windows runs on, are all of the newer kind, so a program for them
   has the small blocks alone. */
#if defined(__x86_64__) || defined(__linux__) || defined(SG_NO_HARDWARE)
#define SG_RSA_LARGE_BLOCKS 1
#else
#define SG_RSA_LARGE_BLOCKS 0
#endif

#if defined(__aarch64__)
#include "s2n/arm/fastmul/bignum_mul_8_16_alt.S"
#include "s2n/arm/fastmul/bignum_sqr_8_16_alt.S"
#include "s2n/arm/generic/bignum_add.S"
#include "s2n/arm/generic/bignum_copy_row_from_table_16.S"
#include "s2n/arm/generic/bignum_copy_row_from_table_32.S"
#include "s2n/arm/generic/bignum_copy_row_from_table_8n.S"
#include "s2n/arm/generic/bignum_eq.S"
#include "s2n/arm/generic/bignum_ge.S"
#include "s2n/arm/generic/bignum_modadd.S"
#include "s2n/arm/generic/bignum_modsub.S"
#include "s2n/arm/generic/bignum_montifier.S"
#include "s2n/arm/generic/bignum_negmodinv.S"
#include "s2n/arm/generic/bignum_optsub.S"
#if SG_RSA_LARGE_BLOCKS
#include "s2n/arm/fastmul/bignum_emontredc_8n.S"
#include "s2n/arm/fastmul/bignum_kmul_16_32.S"
#include "s2n/arm/fastmul/bignum_kmul_32_64.S"
#include "s2n/arm/fastmul/bignum_ksqr_16_32.S"
#include "s2n/arm/fastmul/bignum_ksqr_32_64.S"
#include "s2n/arm/fastmul/bignum_mul_8_16.S"
#include "s2n/arm/fastmul/bignum_sqr_8_16.S"
#endif
#if defined(__linux__)
#include <sys/auxv.h>
#endif
#else
#include <cpuid.h>
#include <emmintrin.h>
#include "s2n/x86_att/fastmul/bignum_emontredc_8n.S"
#include "s2n/x86_att/fastmul/bignum_kmul_16_32.S"
#include "s2n/x86_att/fastmul/bignum_kmul_32_64.S"
#include "s2n/x86_att/fastmul/bignum_ksqr_16_32.S"
#include "s2n/x86_att/fastmul/bignum_ksqr_32_64.S"
#include "s2n/x86_att/fastmul/bignum_mul_8_16.S"
#include "s2n/x86_att/fastmul/bignum_mul_8_16_alt.S"
#include "s2n/x86_att/fastmul/bignum_sqr_8_16.S"
#include "s2n/x86_att/fastmul/bignum_sqr_8_16_alt.S"
#include "s2n/x86_att/generic/bignum_add.S"
#include "s2n/x86_att/generic/bignum_eq.S"
#include "s2n/x86_att/generic/bignum_ge.S"
#include "s2n/x86_att/generic/bignum_modadd.S"
#include "s2n/x86_att/generic/bignum_modsub.S"
#include "s2n/x86_att/generic/bignum_montifier.S"
#include "s2n/x86_att/generic/bignum_negmodinv.S"
#include "s2n/x86_att/generic/bignum_optsub.S"
#endif

/* Products and squares of a block, in twice its words. `spare` is a place they write to. */
extern void sg_s2n_bignum_mul_8_16(uint64_t *out, const uint64_t *a, const uint64_t *b);
extern void sg_s2n_bignum_mul_8_16_alt(uint64_t *out, const uint64_t *a, const uint64_t *b);
extern void sg_s2n_bignum_sqr_8_16(uint64_t *out, const uint64_t *a);
extern void sg_s2n_bignum_sqr_8_16_alt(uint64_t *out, const uint64_t *a);
extern void sg_s2n_bignum_kmul_16_32(uint64_t *out, const uint64_t *a, const uint64_t *b, uint64_t *spare);
extern void sg_s2n_bignum_kmul_32_64(uint64_t *out, const uint64_t *a, const uint64_t *b, uint64_t *spare);
extern void sg_s2n_bignum_ksqr_16_32(uint64_t *out, const uint64_t *a, uint64_t *spare);
extern void sg_s2n_bignum_ksqr_32_64(uint64_t *out, const uint64_t *a, uint64_t *spare);
/* The reduction of `wide`, of twice `words`: what it gives is in the upper half of it, and a carry
   above that. `inverse` is -1 / modulus mod 2^64. */
extern uint64_t sg_s2n_bignum_emontredc_8n(uint64_t words, uint64_t *wide, const uint64_t *modulus, uint64_t inverse);
/* The sum of two numbers of any lengths, in `out_words` words, and its carry; `out` may be where
   either lies. */
extern uint64_t sg_s2n_bignum_add(uint64_t out_words, uint64_t *out, uint64_t a_words, const uint64_t *a, uint64_t b_words, const uint64_t *b);
/* a - b if `when` is not zero, else a, and the borrow; `out` may be where `a` lies. */
extern uint64_t sg_s2n_bignum_optsub(uint64_t words, uint64_t *out, const uint64_t *a, uint64_t when, const uint64_t *b);
/* 1 where it holds that a >= b, and that a = b; else 0. */
extern uint64_t sg_s2n_bignum_ge(uint64_t a_words, const uint64_t *a, uint64_t b_words, const uint64_t *b);
extern uint64_t sg_s2n_bignum_eq(uint64_t a_words, const uint64_t *a, uint64_t b_words, const uint64_t *b);
/* a + b and a - b modulo the modulus, both below it; `out` may be where either lies. */
extern void sg_s2n_bignum_modadd(uint64_t words, uint64_t *out, const uint64_t *a, const uint64_t *b, const uint64_t *modulus);
extern void sg_s2n_bignum_modsub(uint64_t words, uint64_t *out, const uint64_t *a, const uint64_t *b, const uint64_t *modulus);
/* 2^(128 words) modulo the modulus, and -1 / a mod 2^(64 words). */
extern void sg_s2n_bignum_montifier(uint64_t words, uint64_t *out, const uint64_t *modulus, uint64_t *spare);
extern void sg_s2n_bignum_negmodinv(uint64_t words, uint64_t *out, const uint64_t *a);
#if defined(__aarch64__)
extern void sg_s2n_bignum_copy_row_from_table_16(uint64_t *out, const uint64_t *table, uint64_t rows, uint64_t row);
extern void sg_s2n_bignum_copy_row_from_table_32(uint64_t *out, const uint64_t *table, uint64_t rows, uint64_t row);
extern void sg_s2n_bignum_copy_row_from_table_8n(uint64_t *out, const uint64_t *table, uint64_t rows, uint64_t words, uint64_t row);
#endif

/* Whether the large blocks are the faster way on this processor: it is asked once, and any thread
   may ask and keep the same answer. `SG_NO_HARDWARE` builds a program that takes the other way than
   most processors of its kind do, for the tests: the small blocks on x86-64, the large on ARM64. */
static bool sg_rsa_large_blocks(void) {
#if defined(SG_NO_HARDWARE)
#if defined(__aarch64__)
    return true;
#else
    return false;
#endif
#elif SG_RSA_LARGE_BLOCKS
    static int answer = 0;
    int known = __atomic_load_n(&answer, __ATOMIC_RELAXED);
    if (known == 0) {
        known = 1;
#if defined(__aarch64__)
        /* Of Arm's processors for servers, those with the products of matrices of bytes (I8MM) are the
           ones with the faster multiplier too: Neoverse V1, N2 and all after them. */
        if ((getauxval(AT_HWCAP2) & (1UL << 13)) == 0) {
            known = 2;
        }
#else
        unsigned a, b, c, d;
        if (__get_cpuid_count(7, 0, &a, &b, &c, &d) && ((b >> 8) & 1) && ((b >> 19) & 1)) {
            known = 2;
        }
#endif
        __atomic_store_n(&answer, known, __ATOMIC_RELAXED);
    }
    return known == 2;
#else
    return false;
#endif
}

/* A modulus, with what is kept of it, and the places in `room` of what is found on the way. */
typedef struct {
    uint64_t words;
    uint64_t block; /* the words of a block: 8, 16 or 32 */
    bool large;
    const uint64_t *modulus;
    const uint64_t *square;  /* 2^(128 words) modulo the modulus, which takes a number into the domain */
    const uint64_t *fold;    /* 1 / 2^512 modulo the modulus, below it: (inverse * modulus + 1) / 2^512 */
    const uint64_t *inverse; /* -1 / modulus mod 2^512, 8 words */
    uint64_t *wide;          /* 2 words: a product before its reduction */
    uint64_t *cross;         /* 2 words: the products of two different blocks of a number squared */
    uint64_t *line;          /* words + 32: a block times a number */
    uint64_t *beside;        /* words + 32: every other product of a line */
    uint64_t *spare;         /* 96 */
    uint64_t *left;          /* what is left of `room`: 2 words, or 34 for a power */
} sg_rsa;

static sg_rsa sg_rsa_of(uint64_t words, const uint64_t *modulus, const uint64_t *kept, uint64_t *room) {
    sg_rsa r = { .words = words, .block = 8, .large = sg_rsa_large_blocks(), .modulus = modulus, .square = kept };
    if (kept) {
        r.fold = kept + words;
        r.inverse = kept + 2 * words;
    }
    if (r.large) {
        r.block = words % 32 == 0 ? 32 : words % 16 == 0 ? 16 : 8;
    }
    r.wide = room;
    r.cross = r.wide + 2 * words;
    r.line = r.cross + 2 * words;
    r.beside = r.line + words + 32;
    r.spare = r.beside + words + 32;
    r.left = r.spare + 96;
    return r;
}

/* out = a * b, one block each. */
static inline void sg_rsa_block(const sg_rsa *r, uint64_t *out, const uint64_t *a, const uint64_t *b) {
#if SG_RSA_LARGE_BLOCKS
    if (r->block == 32) {
        sg_s2n_bignum_kmul_32_64(out, a, b, r->spare);
        return;
    }
    if (r->block == 16) {
        sg_s2n_bignum_kmul_16_32(out, a, b, r->spare);
        return;
    }
    if (r->large) {
        sg_s2n_bignum_mul_8_16(out, a, b);
        return;
    }
#else
    (void)r;
#endif
    sg_s2n_bignum_mul_8_16_alt(out, a, b);
}

/* out = a * a, one block. */
static inline void sg_rsa_block_squared(const sg_rsa *r, uint64_t *out, const uint64_t *a) {
#if SG_RSA_LARGE_BLOCKS
    if (r->block == 32) {
        sg_s2n_bignum_ksqr_32_64(out, a, r->spare);
        return;
    }
    if (r->block == 16) {
        sg_s2n_bignum_ksqr_16_32(out, a, r->spare);
        return;
    }
    if (r->large) {
        sg_s2n_bignum_sqr_8_16(out, a);
        return;
    }
#else
    (void)r;
#endif
    sg_s2n_bignum_sqr_8_16_alt(out, a);
}

/* out = a * b, `a` one block and `b` of `count` words, whole blocks, in `count` words and a block
   more. The products with the first block of b, the third and so on lie side by side in `out`, the
   others in `beside`, a block further up, and one sum puts the two together. */
static void sg_rsa_line(const sg_rsa *r, uint64_t count, uint64_t *out, const uint64_t *a, const uint64_t *b) {
    uint64_t block = r->block;
    for (uint64_t at = 0; at < count; at += 2 * block) {
        sg_rsa_block(r, out + at, a, b + at);
    }
    if (count == block) {
        return;
    }
    for (uint64_t at = block; at < count; at += 2 * block) {
        sg_rsa_block(r, r->beside + at, a, b + at);
    }
    /* The one the last block of b is in reaches a block further than the other. */
    bool even = count % (2 * block) == 0;
    sg_s2n_bignum_add(count, out + block, even ? count - block : count, out + block, even ? count : count - block, r->beside + block);
}

/* out = a * b, of `words` words each, in twice as many. */
static void sg_rsa_product(const sg_rsa *r, uint64_t *out, const uint64_t *a, const uint64_t *b) {
    uint64_t words = r->words, block = r->block;
    sg_rsa_line(r, words, out, a, b);
    for (uint64_t at = block; at < words; at += block) {
        sg_rsa_line(r, words, r->line, a + at, b);
        sg_s2n_bignum_add(words + block, out + at, words, out + at, words + block, r->line);
    }
}

/* out = a * a, of `words` words, in twice as many: the products of two different blocks once, then
   doubled, and the square of each block. */
static void sg_rsa_square(const sg_rsa *r, uint64_t *out, const uint64_t *a) {
    uint64_t words = r->words, block = r->block, *cross = r->cross;
    for (uint64_t at = 0; at < words; at += block) {
        sg_rsa_block_squared(r, out + 2 * at, a + at);
    }
    if (words == block) {
        return;
    }
    /* The products of the first block with those after it go up to `words + block`, and those of
       each later one a block further. */
    sg_rsa_line(r, words - block, cross + block, a, a + block);
    for (uint64_t at = block; at + block < words; at += block) {
        uint64_t after = words - at - block, *to = cross + 2 * at + block;
        sg_rsa_line(r, after, r->line, a + at, a + at + block);
        sg_s2n_bignum_add(after + block, to, after, to, after + block, r->line);
    }
    uint64_t count = 2 * words - 2 * block;
    cross[block + count] = sg_s2n_bignum_add(count, cross + block, count, cross + block, count, cross + block);
    sg_s2n_bignum_add(count + block, out + block, count + block, out + block, count + 1, cross + block);
}

/* The reduction of `wide`, any number of twice `words` words: `wide` / 2^(64 words) modulo the
   modulus, in the upper half of it, and what is above that, which is given back. All of it is
   below 2^(64 words) + 2 modulus, and with large blocks below 2^(64 words) + modulus.

   With small blocks the lowest 512 bits are taken off in each step but the last by adding them,
   times `fold`, to what is above them. In the last the multiple of the modulus is added that makes
   them zeros. */
static uint64_t sg_rsa_divided(const sg_rsa *r) {
    uint64_t words = r->words, *wide = r->wide;
#if SG_RSA_LARGE_BLOCKS
    if (r->large) {
        return sg_s2n_bignum_emontredc_8n(words, wide, r->modulus, r->inverse[0]);
    }
#endif
    uint64_t above = 0, at = 0;
    for (; at + 8 < words; at += 8) {
        uint64_t rest = 2 * words - at - 8;
        sg_rsa_line(r, words, r->line, wide + at, r->fold);
        above += sg_s2n_bignum_add(rest, wide + at + 8, rest, wide + at + 8, words + 8, r->line);
    }
    sg_rsa_block(r, r->spare, wide + at, r->inverse);
    sg_rsa_line(r, words, r->line, r->spare, r->modulus);
    above += sg_s2n_bignum_add(words + 8, wide + at, words + 8, wide + at, words + 8, r->line);
    return above;
}

/* out = `wide` / 2^(64 words) modulo the modulus, in `words` words and not always below it: what
   every step of a power but the last asks for. */
static void sg_rsa_reduced(const sg_rsa *r, uint64_t *out) {
    uint64_t above = sg_rsa_divided(r);
    above -= sg_s2n_bignum_optsub(r->words, out, r->wide + r->words, above, r->modulus);
    if (!r->large) {
        sg_s2n_bignum_optsub(r->words, out, out, above, r->modulus);
    }
}

/* The same below the modulus, for a `wide` that is a number times one below the modulus: what comes
   is then below 3 modulus, and with large blocks below 2 modulus. */
static void sg_rsa_reduced_below(const sg_rsa *r, uint64_t *out) {
    uint64_t above = sg_rsa_divided(r);
    const uint64_t *at = r->wide + r->words;
    for (int i = 0; i < 2; i++) {
        above -= sg_s2n_bignum_optsub(r->words, out, at, above | sg_s2n_bignum_ge(r->words, at, r->words, r->modulus), r->modulus);
        at = out;
    }
}

static void sg_rsa_times(const sg_rsa *r, uint64_t *out, const uint64_t *a, const uint64_t *b) {
    sg_rsa_product(r, r->wide, a, b);
    sg_rsa_reduced(r, out);
}

static void sg_rsa_squared(const sg_rsa *r, uint64_t *out, const uint64_t *a) {
    sg_rsa_square(r, r->wide, a);
    sg_rsa_reduced(r, out);
}

/* out = the number at `index` of the 32 in `table`. Each of them is read, whichever is asked for, so
   that no place in memory tells which it was. */
static void sg_rsa_pick(uint64_t words, uint64_t *out, const uint64_t *table, uint64_t index) {
#if defined(__aarch64__)
    if (words == 16) {
        sg_s2n_bignum_copy_row_from_table_16(out, table, 32, index);
    } else if (words == 32) {
        sg_s2n_bignum_copy_row_from_table_32(out, table, 32, index);
    } else {
        sg_s2n_bignum_copy_row_from_table_8n(out, table, 32, words, index);
    }
#else
    const __m128i wanted = _mm_set1_epi32((int)index), one = _mm_set1_epi32(1);
    for (uint64_t at = 0; at < words; at += 8) {
        __m128i a = _mm_setzero_si128(), b = a, c = a, d = a, row = a;
        for (uint64_t i = 0; i < 32; i++) {
            const __m128i *from = (const __m128i *)(const void *)(table + i * words + at);
            __m128i mask = _mm_cmpeq_epi32(row, wanted);
            /* Hidden from the optimizer, which would be free to branch on a mask it knows the two
               values of (`src/hacl.rs`). */
            __asm__("" : "+x"(mask));
            row = _mm_add_epi32(row, one);
            a = _mm_or_si128(a, _mm_and_si128(mask, _mm_loadu_si128(from)));
            b = _mm_or_si128(b, _mm_and_si128(mask, _mm_loadu_si128(from + 1)));
            c = _mm_or_si128(c, _mm_and_si128(mask, _mm_loadu_si128(from + 2)));
            d = _mm_or_si128(d, _mm_and_si128(mask, _mm_loadu_si128(from + 3)));
        }
        __m128i *to = (__m128i *)(void *)(out + at);
        _mm_storeu_si128(to, a);
        _mm_storeu_si128(to + 1, b);
        _mm_storeu_si128(to + 2, c);
        _mm_storeu_si128(to + 3, d);
    }
#endif
}

/* The five bits of a number of `count` words from bit `at` on; those above it are zeros. */
static uint64_t sg_rsa_digit(const uint64_t *number, uint64_t count, uint64_t at) {
    uint64_t word = at / 64, shift = at % 64, digit = number[word] >> shift;
    if (shift > 59 && word + 1 < count) {
        digit |= number[word + 1] << (64 - shift);
    }
    return digit & 31;
}

/* Finds what is kept of a modulus. */
void sg_rsa_prepare(uint64_t words, const uint64_t *modulus, uint64_t *kept, uint64_t *room) {
    static const uint64_t one = 1;
    sg_rsa r = sg_rsa_of(words, modulus, kept, room);
    uint64_t *fold = kept + words, *inverse = kept + 2 * words;
    sg_s2n_bignum_montifier(words, kept, modulus, r.wide);
    sg_s2n_bignum_negmodinv(8, inverse, modulus);
    /* The lowest 512 bits of inverse * modulus are all ones, so the 1 that is added goes above them. */
    r.block = 8;
    sg_rsa_line(&r, words, r.line, inverse, modulus);
    sg_s2n_bignum_add(words, fold, words, r.line + 8, 1, &one);
}

/* out = a modulo the modulus, `a` of twice `words` words. */
void sg_rsa_reduce(uint64_t words, const uint64_t *modulus, const uint64_t *kept, const uint64_t *a, uint64_t *out, uint64_t *room) {
    sg_rsa r = sg_rsa_of(words, modulus, kept, room);
    memcpy(r.wide, a, 16 * words);
    sg_rsa_reduced(&r, r.left);
    sg_rsa_product(&r, r.wide, r.left, r.square);
    sg_rsa_reduced_below(&r, out);
}

/* out = a to the power of `exponent`, a secret below 2^bits, modulo the modulus, which `a` is below:
   the exponent is taken five bits at a time from its top, each time by five squares and a product
   with one of the 32 powers of `a` in a table, a product with the first of them, 1, too. */
void sg_rsa_power(uint64_t words, const uint64_t *modulus, const uint64_t *kept, const uint64_t *a, uint64_t bits, const uint64_t *exponent, uint64_t *out, uint64_t *room) {
    sg_rsa r = sg_rsa_of(words, modulus, kept, room);
    uint64_t *power = r.left, *factor = power + words, *table = factor + words;
    memcpy(r.wide, r.square, 8 * words);
    memset(r.wide + words, 0, 8 * words);
    sg_rsa_reduced(&r, table);
    sg_rsa_times(&r, table + words, a, r.square);
    for (uint64_t i = 2; i < 32; i++) {
        if (i % 2 == 0) {
            sg_rsa_squared(&r, table + i * words, table + i / 2 * words);
        } else {
            sg_rsa_times(&r, table + i * words, table + (i - 1) * words, table + words);
        }
    }
    uint64_t count = (bits + 63) / 64, at = (bits - 1) / 5 * 5;
    sg_rsa_pick(words, power, table, sg_rsa_digit(exponent, count, at));
    while (at > 0) {
        at -= 5;
        for (int i = 0; i < 5; i++) {
            sg_rsa_squared(&r, power, power);
        }
        sg_rsa_pick(words, factor, table, sg_rsa_digit(exponent, count, at));
        sg_rsa_times(&r, power, power, factor);
    }
    memcpy(r.wide, power, 8 * words);
    memset(r.wide + words, 0, 8 * words);
    sg_rsa_reduced_below(&r, out);
}

/* out = a to the power of the public `exponent`, odd and at least 3, modulo the modulus, which `a`
   is below: from its top bit a square for each bit and a product for each that is set. The last of
   them, which every odd exponent has, is with `a` itself and not with `a` in the domain of
   Montgomery, so that what comes is out of the domain. */
void sg_rsa_power_public(uint64_t words, const uint64_t *modulus, const uint64_t *kept, const uint64_t *a, uint64_t exponent, uint64_t *out, uint64_t *room) {
    sg_rsa r = sg_rsa_of(words, modulus, kept, room);
    uint64_t *power = r.left, *base = power + words;
    sg_rsa_times(&r, base, a, r.square);
    memcpy(power, base, 8 * words);
    for (int bit = 62 - __builtin_clzll(exponent); bit > 0; bit--) {
        sg_rsa_squared(&r, power, power);
        if (exponent >> bit & 1) {
            sg_rsa_times(&r, power, power, base);
        }
    }
    sg_rsa_squared(&r, power, power);
    sg_rsa_product(&r, r.wide, power, a);
    sg_rsa_reduced_below(&r, out);
}

/* out = number mod (prime - 1), for an odd prime and a number of `count` words: the bits of the
   number are taken in one by one from its top. Twice what is there, modulo an even number, is even,
   so a bit goes in with no carry, and what comes is below prime - 1 still. */
void sg_rsa_exponent(uint64_t words, const uint64_t *prime, uint64_t count, const uint64_t *number, uint64_t *out, uint64_t *room) {
    memcpy(room, prime, 8 * words);
    room[0] -= 1;
    memset(out, 0, 8 * words);
    for (uint64_t at = 64 * count; at-- > 0;) {
        sg_s2n_bignum_modadd(words, out, out, out, room);
        out[0] |= number[at / 64] >> (at % 64) & 1;
    }
}

/* out = exponent * a mod (prime - 1), for an odd prime, `a` below prime - 1 and a public exponent:
   from the top bit of the exponent, twice what is there and `a` more for each bit that is set, each
   modulo prime - 1. The time depends on the exponent, and not on `a` or the prime. */
void sg_rsa_exponent_times(uint64_t words, const uint64_t *prime, uint64_t exponent, const uint64_t *a, uint64_t *out, uint64_t *room) {
    memcpy(room, prime, 8 * words);
    room[0] -= 1;
    memset(out, 0, 8 * words);
    for (int bit = exponent ? 64 - __builtin_clzll(exponent) : 0; bit-- > 0;) {
        sg_s2n_bignum_modadd(words, out, out, out, room);
        if (exponent >> bit & 1) {
            sg_s2n_bignum_modadd(words, out, out, a, room);
        }
    }
}

/* out = a * b, of `words` words each, in twice as many. */
void sg_rsa_mul(uint64_t words, const uint64_t *a, const uint64_t *b, uint64_t *out, uint64_t *room) {
    sg_rsa r = sg_rsa_of(words, NULL, NULL, room);
    sg_rsa_product(&r, out, a, b);
}

/* out = a + b in `words` words, which the sum has room in. */
void sg_rsa_add(uint64_t words, const uint64_t *a, const uint64_t *b, uint64_t *out) {
    sg_s2n_bignum_add(words, out, words, a, words, b);
}

/* out = a - b modulo the modulus, which both are below. */
void sg_rsa_sub(uint64_t words, const uint64_t *modulus, const uint64_t *a, const uint64_t *b, uint64_t *out) {
    sg_s2n_bignum_modsub(words, out, a, b, modulus);
}

/* Whether a < b, and whether a = b. */
bool sg_rsa_below(uint64_t words, const uint64_t *a, const uint64_t *b) {
    return sg_s2n_bignum_ge(words, a, words, b) == 0;
}

bool sg_rsa_same(uint64_t words, const uint64_t *a, const uint64_t *b) {
    return sg_s2n_bignum_eq(words, a, words, b) != 0;
}

#else
#include "Hacl_Bignum.c"
#include "Hacl_Bignum64.c"

/* HACL*'s functions with `_precomp`, given the context they read from what is kept of a modulus,
   made on the stack: 2^(128 words) modulo the modulus, and -1 / modulus mod 2^64. Its functions
   take what they find on their way from the stack, and leave `room` as it is. They write to none of
   the numbers they are given, though most of them do not say so. */
#define SG_RSA_CONTEXT(words, modulus, kept) { (uint32_t)(words), (uint64_t *)(uintptr_t)(modulus), (kept)[2 * (words)], (uint64_t *)(uintptr_t)(kept) }

void sg_rsa_prepare(uint64_t words, const uint64_t *modulus, uint64_t *kept, uint64_t *room) {
    (void)room;
    uint64_t *n = (uint64_t *)(uintptr_t)modulus;
    /* The count of doublings depends on the place of the top word alone, as in HACL*'s own. */
    uint32_t bits = 64U * (uint32_t)Hacl_Bignum_Lib_bn_get_top_index_u64((uint32_t)words, n);
    Hacl_Bignum_Montgomery_bn_precomp_r2_mod_n_u64((uint32_t)words, bits, n, kept);
    memset(kept + words, 0, 8 * words + 64);
    kept[2 * words] = Hacl_Bignum_ModInvLimb_mod_inv_uint64(n[0]);
}

void sg_rsa_reduce(uint64_t words, const uint64_t *modulus, const uint64_t *kept, const uint64_t *a, uint64_t *out, uint64_t *room) {
    (void)room;
    Hacl_Bignum_MontArithmetic_bn_mont_ctx_u64 context = SG_RSA_CONTEXT(words, modulus, kept);
    Hacl_Bignum64_mod_precomp(&context, (uint64_t *)(uintptr_t)a, out);
}

void sg_rsa_power(uint64_t words, const uint64_t *modulus, const uint64_t *kept, const uint64_t *a, uint64_t bits, const uint64_t *exponent, uint64_t *out, uint64_t *room) {
    (void)room;
    Hacl_Bignum_MontArithmetic_bn_mont_ctx_u64 context = SG_RSA_CONTEXT(words, modulus, kept);
    Hacl_Bignum64_mod_exp_consttime_precomp(&context, (uint64_t *)(uintptr_t)a, (uint32_t)bits, (uint64_t *)(uintptr_t)exponent, out);
}

void sg_rsa_power_public(uint64_t words, const uint64_t *modulus, const uint64_t *kept, const uint64_t *a, uint64_t exponent, uint64_t *out, uint64_t *room) {
    (void)room;
    Hacl_Bignum_MontArithmetic_bn_mont_ctx_u64 context = SG_RSA_CONTEXT(words, modulus, kept);
    Hacl_Bignum64_mod_exp_vartime_precomp(&context, (uint64_t *)(uintptr_t)a, 64U - (uint32_t)__builtin_clzll(exponent), &exponent, out);
}

void sg_rsa_exponent(uint64_t words, const uint64_t *prime, uint64_t count, const uint64_t *number, uint64_t *out, uint64_t *room) {
    memcpy(room, prime, 8 * words);
    room[0] -= 1;
    memset(out, 0, 8 * words);
    for (uint64_t at = 64 * count; at-- > 0;) {
        Hacl_Bignum64_add_mod((uint32_t)words, room, out, out, out);
        out[0] |= number[at / 64] >> (at % 64) & 1;
    }
}

void sg_rsa_exponent_times(uint64_t words, const uint64_t *prime, uint64_t exponent, const uint64_t *a, uint64_t *out, uint64_t *room) {
    memcpy(room, prime, 8 * words);
    room[0] -= 1;
    memset(out, 0, 8 * words);
    for (int bit = exponent ? 64 - __builtin_clzll(exponent) : 0; bit-- > 0;) {
        Hacl_Bignum64_add_mod((uint32_t)words, room, out, out, out);
        if (exponent >> bit & 1) {
            Hacl_Bignum64_add_mod((uint32_t)words, room, out, (uint64_t *)(uintptr_t)a, out);
        }
    }
}

void sg_rsa_mul(uint64_t words, const uint64_t *a, const uint64_t *b, uint64_t *out, uint64_t *room) {
    (void)room;
    Hacl_Bignum64_mul((uint32_t)words, (uint64_t *)(uintptr_t)a, (uint64_t *)(uintptr_t)b, out);
}

void sg_rsa_add(uint64_t words, const uint64_t *a, const uint64_t *b, uint64_t *out) {
    Hacl_Bignum64_add((uint32_t)words, (uint64_t *)(uintptr_t)a, (uint64_t *)(uintptr_t)b, out);
}

void sg_rsa_sub(uint64_t words, const uint64_t *modulus, const uint64_t *a, const uint64_t *b, uint64_t *out) {
    Hacl_Bignum64_sub_mod((uint32_t)words, (uint64_t *)(uintptr_t)modulus, (uint64_t *)(uintptr_t)a, (uint64_t *)(uintptr_t)b, out);
}

bool sg_rsa_below(uint64_t words, const uint64_t *a, const uint64_t *b) {
    return Hacl_Bignum64_lt_mask((uint32_t)words, (uint64_t *)(uintptr_t)a, (uint64_t *)(uintptr_t)b) != 0;
}

bool sg_rsa_same(uint64_t words, const uint64_t *a, const uint64_t *b) {
    return Hacl_Bignum64_eq_mask((uint32_t)words, (uint64_t *)(uintptr_t)a, (uint64_t *)(uintptr_t)b) != 0;
}
#endif
