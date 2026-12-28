/* ChaCha20-Poly1305: what `std/internal/chacha20poly1305.sg` calls to seal and open a message (choices
   3328, 4424 and 4425). Two pieces of HACL*'s C do it, both proven: the portable one, which takes a block of the
   cipher at a time, for a short text and on any processor, and one over registers of 32 bytes, which
   takes eight blocks of the cipher and four of the tag together, for a longer text on x86-64 with
   AVX2 and on ARM64. Those registers are the processor's own on x86-64; on ARM64 `neon256.h` makes
   each of two of NEON. */

#include "Hacl_Chacha20.c"
#include "Hacl_MAC_Poly1305.c"
#include "Hacl_AEAD_Chacha20Poly1305.c"

/* `SG_NO_HARDWARE` builds a program that uses none of the processor's instructions, for the tests
   of the code that does without them. */
#if defined(__x86_64__) && !defined(SG_NO_HARDWARE)
#define SG_CHACHA20_WIDE 1
#elif defined(__aarch64__) && !defined(__AARCH64EB__) && !defined(SG_NO_HARDWARE)
#define SG_CHACHA20_WIDE 2
#else
#define SG_CHACHA20_WIDE 0
#endif

/* A text of fewer bytes goes through the portable code on every processor: the other one works out
   eight blocks of the cipher for the key of the tag and eight for each 512 bytes begun, however
   short the text is. Where it gets ahead is measured: at 192 bytes on x86-64, at 384 on a Mac's
   ARM64, and between 800 and 1,500 on Arm's Neoverse N2 and V3, by the compiler too. The tests give
   it every text. */
#ifndef SG_CHACHA20_WIDE_FROM
#if SG_CHACHA20_WIDE == 1
#define SG_CHACHA20_WIDE_FROM 192
#elif defined(__APPLE__)
#define SG_CHACHA20_WIDE_FROM 384
#else
#define SG_CHACHA20_WIDE_FROM 1024
#endif
#endif
#if SG_CHACHA20_WIDE_FROM > 0
#define SG_CHACHA20_LONG(length) ((length) >= SG_CHACHA20_WIDE_FROM)
#else
#define SG_CHACHA20_LONG(length) true
#endif

#if SG_CHACHA20_WIDE
/* What the files below include is read here, before the compiler is told to use AVX2: a function of
   a header is every other file's too. */
#include "internal/Hacl_Krmllib.h"
#include "internal/Hacl_Streaming_Types.h"
#if SG_CHACHA20_WIDE == 1
#include <cpuid.h>
#include <immintrin.h>
/* HACL*'s header of vectors gives those of 32 bytes only where it is told that they are compiled,
   and another C file of `std` may have read it without: it defines no more than a macro then. */
#undef __Vec_Intrin_H
#define HACL_CAN_COMPILE_VEC256 1
#include "libintvector.h"
#undef HACL_CAN_COMPILE_VEC256
#if defined(__clang__)
#pragma clang attribute push(__attribute__((target("avx2"))), apply_to = function)
#else
#pragma GCC push_options
#pragma GCC target("avx2")
#endif
#else
#include "neon256.h"
#endif
#include "Hacl_Chacha20_Vec256.c"
#include "Hacl_MAC_Poly1305_Simd256.c"
#include "Hacl_AEAD_Chacha20Poly1305_Simd256.c"
#if SG_CHACHA20_WIDE == 1
#if defined(__clang__)
#pragma clang attribute pop
#else
#pragma GCC pop_options
#endif
#endif
#endif

/* Whether this processor runs the code over registers of 32 bytes: every ARM64 one does, and on
   x86-64 one with AVX2 whose registers the system keeps, asked once. Two threads that ask together
   find the same. */
static bool sg_chacha20_wide(void) {
#if SG_CHACHA20_WIDE == 1
    enum { ASKED = 1, HAS = 2 };
    static int form = 0;
    int found = __atomic_load_n(&form, __ATOMIC_RELAXED);
    if (found == 0) {
        unsigned a, b, c, d, kept, above;
        found = ASKED;
        /* OSXSAVE and AVX, then the registers of 16 and 32 bytes, then AVX2. */
        if (__get_cpuid(1, &a, &b, &c, &d) && ((c >> 27) & 3) == 3) {
            __asm__("xgetbv" : "=a"(kept), "=d"(above) : "c"(0));
            (void)above;
            if ((kept & 0x06) == 0x06 && __get_cpuid_count(7, 0, &a, &b, &c, &d) && ((b >> 5) & 1)) {
                found = ASKED | HAS;
            }
        }
        __atomic_store_n(&form, found, __ATOMIC_RELAXED);
    }
    return (found & HAS) != 0;
#else
    return SG_CHACHA20_WIDE != 0;
#endif
}

/* `SG_SEALED_IN_PLACE` builds a program that seals and opens every message in the place it is written
   to, as TLS does: for the tests, which hold it to the same answers. */
#if defined(SG_SEALED_IN_PLACE)
#define SG_CHACHA20_FROM(from, to, length) (from = (length) > 0 ? memmove(to, from, length) : (to))
#else
#define SG_CHACHA20_FROM(from, to, length) ((void)0)
#endif

/* Seals `plain` into `sealed`, which has as many bytes and may be the same place, and its tag of 16
   bytes into `tag`. */
void sg_chacha20poly1305_seal(uint8_t *key, uint8_t *nonce, uint8_t *extra, uint32_t extra_length, uint8_t *plain, uint32_t length, uint8_t *sealed, uint8_t *tag) {
    SG_CHACHA20_FROM(plain, sealed, length);
#if SG_CHACHA20_WIDE
    if (SG_CHACHA20_LONG(length) && sg_chacha20_wide()) {
        Hacl_AEAD_Chacha20Poly1305_Simd256_encrypt(sealed, tag, plain, length, extra, extra_length, key, nonce);
        return;
    }
#endif
    Hacl_AEAD_Chacha20Poly1305_encrypt(sealed, tag, plain, length, extra, extra_length, key, nonce);
}

/* Opens what `sg_chacha20poly1305_seal` made into `plain`, which may be the same place: 0 where the tag
   is right, and 1 where it is not, with nothing written to `plain`. */
uint32_t sg_chacha20poly1305_open(uint8_t *key, uint8_t *nonce, uint8_t *extra, uint32_t extra_length, uint8_t *sealed, uint32_t length, uint8_t *tag, uint8_t *plain) {
    SG_CHACHA20_FROM(sealed, plain, length);
#if SG_CHACHA20_WIDE
    if (SG_CHACHA20_LONG(length) && sg_chacha20_wide()) {
        return Hacl_AEAD_Chacha20Poly1305_Simd256_decrypt(plain, sealed, length, extra, extra_length, key, nonce, tag);
    }
#endif
    return Hacl_AEAD_Chacha20Poly1305_decrypt(plain, sealed, length, extra, extra_length, key, nonce, tag);
}

/* The two in the place where the text is: a function of SG gives one address of it. */
void sg_chacha20poly1305_seal_in_place(uint8_t *key, uint8_t *nonce, uint8_t *extra, uint32_t extra_length, uint8_t *text, uint32_t length, uint8_t *tag) {
    sg_chacha20poly1305_seal(key, nonce, extra, extra_length, text, length, text, tag);
}

uint32_t sg_chacha20poly1305_open_in_place(uint8_t *key, uint8_t *nonce, uint8_t *extra, uint32_t extra_length, uint8_t *text, uint32_t length, uint8_t *tag) {
    return sg_chacha20poly1305_open(key, nonce, extra, extra_length, text, length, tag, text);
}
