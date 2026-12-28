/* AES-GCM on x86-64: what `std/internal/aes.sg` calls to make a key and to seal and open a message
   (choices 3331, 4423 and 4425). Two pieces of code do it. HACL*'s assembly behind the C of EverCrypt is
   proven to give the right bytes, to keep to its memory and to take a time that does not depend on
   a secret; it does every message on a processor with AES-NI, PCLMULQDQ, AVX and MOVBE, and the
   short ones on any. BoringSSL's assembly does a longer message where the processor has the same
   instructions over registers of 32 or 64 bytes (VAES and VPCLMULQDQ), for which no proven code is
   known: it is held to the proven code by the tests.

   BoringSSL: Copyright 2024 The BoringSSL Authors. Licensed under the Apache License, Version 2.0
   (https://www.apache.org/licenses/LICENSE-2.0). SPDX-License-Identifier: Apache-2.0 */

#include "config.h"
#if HACL_CAN_COMPILE_VALE
#if defined(__APPLE__)
#include "aesgcm-x86_64-darwin.S"
#include "cpuid-x86_64-darwin.S"
#elif defined(_WIN32)
#include "aesgcm-x86_64-mingw.S"
#include "cpuid-x86_64-mingw.S"
#else
#include "aesgcm-x86_64-linux.S"
#include "cpuid-x86_64-linux.S"
#endif
#endif
#include "Hacl_Chacha20.c"
#include "Hacl_MAC_Poly1305.c"
#include "Hacl_AEAD_Chacha20Poly1305.c"
#include "EverCrypt_Chacha20Poly1305.c"
#include "EverCrypt_AutoConfig2.c"
#include "EverCrypt_AEAD.c"

/* The wide registers are left alone on macOS, whose last computers with an x86-64 processor had
   them for a year, and where `SG_NO_VAES` says so: for the tests of the proven code alone.
   `SG_NO_AVX512` leaves out those of 64 bytes only. */
#if HACL_CAN_COMPILE_VALE && !defined(__APPLE__) && !defined(SG_NO_VAES)
#define SG_AES_WIDE 1
#include <cpuid.h>
#include <immintrin.h>
#include "boring/aes-gcm-avx2-x86_64-linux.S"
#include "boring/aes-gcm-avx512-x86_64-linux.S"
#else
#define SG_AES_WIDE 0
#endif

/* A text of fewer bytes goes through the proven code on every processor: it takes no longer there.
   The tests give the other code every text. */
#ifndef SG_AES_WIDE_FROM
#define SG_AES_WIDE_FROM 128
#endif
#if SG_AES_WIDE_FROM > 0
#define SG_AES_LONG(length) ((length) >= SG_AES_WIDE_FROM)
#else
#define SG_AES_LONG(length) true
#endif

/* What runs on a processor: nothing here, the proven code alone, or beside it that of registers of
   32 bytes or of 64. The first two values are of a program that has not asked yet. */
enum { SG_AES_ASKING = 1, SG_AES_NONE, SG_AES_PROVEN, SG_AES_32, SG_AES_64 };

/* A key, as `aes.sg` holds it, is these places: the round keys, 176 bytes of them or 240, with the
   count of the rounds but one after the 240, where BoringSSL's code reads it; the powers of the key
   of GHASH for the proven code; and for BoringSSL's its own table of them, 192 bytes of it for
   registers of 32 bytes and 256 for those of 64. */
enum { SG_AES_ROUNDS = 240, SG_AES_POWERS = 256, SG_AES_TABLE = 384 };

#if SG_AES_WIDE
/* The code of BoringSSL takes what it is given as C does on Linux, on Windows too: there the
   compiler keeps what a call of Windows would find unchanged. */
typedef void __attribute__((sysv_abi)) sg_boring_init(uint8_t *table, const uint64_t hash_key[2]);
typedef void __attribute__((sysv_abi)) sg_boring_ghash(uint8_t sum[16], const uint8_t *table, const uint8_t *in, size_t length);
typedef void __attribute__((sysv_abi)) sg_boring_blocks(const uint8_t *in, uint8_t *out, size_t length, const uint8_t *rounds, const uint8_t counter[16], const uint8_t *table, uint8_t sum[16]);
extern sg_boring_init sg_boring_gcm_init_vpclmulqdq_avx2, sg_boring_gcm_init_vpclmulqdq_avx512;
extern sg_boring_ghash sg_boring_gcm_ghash_vpclmulqdq_avx2, sg_boring_gcm_ghash_vpclmulqdq_avx512;
extern sg_boring_blocks sg_boring_aes_gcm_enc_update_vaes_avx2, sg_boring_aes_gcm_dec_update_vaes_avx2;
extern sg_boring_blocks sg_boring_aes_gcm_enc_update_vaes_avx512, sg_boring_aes_gcm_dec_update_vaes_avx512;

/* Which of the two wide forms the processor has, if any, as BoringSSL chooses it: that of 64 bytes
   not on those of Intel before Sapphire Rapids, which run all else slower while such registers are
   in use. */
static int sg_aes_wide_form(void) {
    unsigned a, b, c, d, kept, above;
    if (!__get_cpuid(1, &a, &b, &c, &d) || !((c >> 27) & 1)) {
        return SG_AES_PROVEN;
    }
    unsigned family = ((a >> 8) & 15) == 15 ? 15 + ((a >> 20) & 255) : (a >> 8) & 15;
    unsigned model = ((a >> 12) & 0xF0) | ((a >> 4) & 15);
    __asm__("xgetbv" : "=a"(kept), "=d"(above) : "c"(0));
    (void)above;
    if ((kept & 0x06) != 0x06 || !__get_cpuid_count(7, 0, &a, &b, &c, &d)) {
        return SG_AES_PROVEN;
    }
    /* AVX2, VAES and VPCLMULQDQ. */
    if (!((b >> 5) & 1) || !((c >> 9) & 1) || !((c >> 10) & 1)) {
        return SG_AES_PROVEN;
    }
#if defined(SG_NO_AVX512)
    (void)family; (void)model;
    return SG_AES_32;
#else
    /* BMI2, and F, BW and VL of AVX-512, whose registers the system keeps. */
    bool has = ((b >> 8) & 1) && ((b >> 16) & 1) && ((b >> 30) & 1) && ((b >> 31) & 1) && (kept & 0xE6) == 0xE6;
    static const unsigned char slower[7] = {85, 106, 108, 125, 126, 140, 141};
    unsigned highest;
    if (has && __get_cpuid(0, &highest, &b, &c, &d) && b == signature_INTEL_ebx && family == 6) {
        for (int i = 0; i < 7; i++) {
            has = has && model != slower[i];
        }
    }
    return has ? SG_AES_64 : SG_AES_32;
#endif
}

/* One block through the cipher, under round keys of `keys` bytes. */
__attribute__((target("aes,sse2"))) static void sg_aes_one(const uint8_t *held, int keys, const uint8_t *in, uint8_t *out) {
    __m128i block = _mm_xor_si128(_mm_loadu_si128((const __m128i *)in), _mm_loadu_si128((const __m128i *)held));
    int at = 16;
    for (; at < keys - 16; at += 16) {
        block = _mm_aesenc_si128(block, _mm_loadu_si128((const __m128i *)(held + at)));
    }
    _mm_storeu_si128((__m128i *)out, _mm_aesenclast_si128(block, _mm_loadu_si128((const __m128i *)(held + at))));
}
#endif

/* What runs on this processor. EverCrypt asks for AES-NI, PCLMULQDQ, AVX, SSE and MOVBE before each
   use; it asks the processor when it is told to (`EverCrypt_AutoConfig2_init`) and keeps the answers
   in plain variables, so it is told once, by one thread. A thread that finds it being asked waits
   the few instructions it takes. */
static int sg_aes_form(void) {
    static int form = 0;
    int found = __atomic_load_n(&form, __ATOMIC_ACQUIRE);
    if (found > SG_AES_ASKING) {
        return found;
    }
    int none = 0;
    if (!__atomic_compare_exchange_n(&form, &none, SG_AES_ASKING, 0, __ATOMIC_ACQUIRE, __ATOMIC_ACQUIRE)) {
        while ((found = __atomic_load_n(&form, __ATOMIC_ACQUIRE)) == SG_AES_ASKING) {
        }
        return found;
    }
    EverCrypt_AutoConfig2_init();
    found = SG_AES_NONE;
    if (EverCrypt_AutoConfig2_has_aesni() && EverCrypt_AutoConfig2_has_pclmulqdq() && EverCrypt_AutoConfig2_has_avx() && EverCrypt_AutoConfig2_has_sse() && EverCrypt_AutoConfig2_has_movbe()) {
        found = SG_AES_PROVEN;
#if SG_AES_WIDE
        found = sg_aes_wide_form();
#endif
    }
    __atomic_store_n(&form, found, __ATOMIC_RELEASE);
    return found;
}

/* Writes zeros over a secret on the stack, which the compiler may not leave out. */
static inline void sg_aes_wipe(void *place, size_t length) {
    memset(place, 0, length);
    __asm__ __volatile__("" : : "r"(place) : "memory");
}

/* How many bytes a key takes as the code of this processor holds it, or 0 where there is none here. */
int sg_evercrypt_room(void) {
    switch (sg_aes_form()) {
        case SG_AES_PROVEN: return SG_AES_TABLE;
        case SG_AES_32: return SG_AES_TABLE + 192;
        case SG_AES_64: return SG_AES_TABLE + 256;
        default: return 0;
    }
}

/* The key of 16 or 32 bytes in `secret`, whose round keys are `keys` bytes (176 or 240), into the
   `sg_evercrypt_room` bytes of `held`, which are zeros: by the proven code, as EverCrypt makes one,
   and BoringSSL's table after it. */
void sg_evercrypt_key(int keys, uint8_t *secret, uint8_t *held) {
#if HACL_CAN_COMPILE_VALE
    if (keys == 176) {
        aes128_key_expansion(secret, held);
        aes128_keyhash_init(held, held + SG_AES_POWERS);
    } else {
        aes256_key_expansion(secret, held);
        aes256_keyhash_init(held, held + SG_AES_POWERS);
    }
#if SG_AES_WIDE
    int form = sg_aes_form();
    if (form >= SG_AES_32) {
        uint32_t rounds = (uint32_t)keys / 16 - 2;
        memcpy(held + SG_AES_ROUNDS, &rounds, 4);
        uint8_t hash_key[16] = {0};
        uint64_t halves[2];
        sg_aes_one(held, keys, hash_key, hash_key);
        memcpy(halves, hash_key, 16);
        halves[0] = __builtin_bswap64(halves[0]);
        halves[1] = __builtin_bswap64(halves[1]);
        (form == SG_AES_64 ? sg_boring_gcm_init_vpclmulqdq_avx512 : sg_boring_gcm_init_vpclmulqdq_avx2)(held + SG_AES_TABLE, halves);
        sg_aes_wipe(hash_key, 16);
        sg_aes_wipe(halves, 16);
    }
#endif
#else
    (void)keys; (void)secret; (void)held;
#endif
}

#if SG_AES_WIDE
/* A message of GCM by BoringSSL's code: its whole blocks encrypted (`sealing`) or decrypted from
   `in` to `out` and taken into the sum of GHASH at once, and here the rest: what goes beside the
   text, the bytes after its last whole block, the two lengths in bits, and the cipher of the first
   counter block, which the sum is added to for the tag. */
static void sg_aes_wide(bool sealing, int form, int keys, const uint8_t *held, const uint8_t *nonce, const uint8_t *extra, uint32_t extra_length, const uint8_t *in, uint8_t *out, uint32_t length, uint8_t *tag) {
    const uint8_t *table = held + SG_AES_TABLE;
    sg_boring_ghash *ghash = form == SG_AES_64 ? sg_boring_gcm_ghash_vpclmulqdq_avx512 : sg_boring_gcm_ghash_vpclmulqdq_avx2;
    uint8_t counter[16] = {0}, mask[16], sum[16] = {0};
    memcpy(counter, nonce, 12);
    counter[15] = 1;
    sg_aes_one(held, keys, counter, mask);
    counter[15] = 2;
    uint32_t whole = extra_length / 16 * 16;
    if (whole > 0) {
        ghash(sum, table, extra, whole);
    }
    if (whole < extra_length) {
        uint8_t last[16] = {0};
        memcpy(last, extra + whole, extra_length - whole);
        ghash(sum, table, last, 16);
    }
    whole = length / 16 * 16;
    if (whole > 0) {
        sg_boring_blocks *blocks;
        if (form == SG_AES_64) {
            blocks = sealing ? sg_boring_aes_gcm_enc_update_vaes_avx512 : sg_boring_aes_gcm_dec_update_vaes_avx512;
        } else {
            blocks = sealing ? sg_boring_aes_gcm_enc_update_vaes_avx2 : sg_boring_aes_gcm_dec_update_vaes_avx2;
        }
        blocks(in, out, whole, held, counter, table, sum);
    }
    /* The encrypted bytes after the last whole block, filled with zeros, then the lengths. */
    uint8_t end[32] = {0};
    uint32_t left = length - whole;
    if (left > 0) {
        uint8_t pad[16];
        uint32_t count = __builtin_bswap32(whole / 16 + 2);
        memcpy(counter + 12, &count, 4);
        sg_aes_one(held, keys, counter, pad);
        for (uint32_t i = 0; i < left; i++) {
            uint8_t given = in[whole + i];
            uint8_t made = given ^ pad[i];
            end[i] = sealing ? made : given;
            out[whole + i] = made;
        }
        sg_aes_wipe(pad, 16);
    }
    uint64_t bits[2] = {__builtin_bswap64((uint64_t)extra_length * 8), __builtin_bswap64((uint64_t)length * 8)};
    memcpy(end + 16, bits, 16);
    ghash(sum, table, left > 0 ? end : end + 16, left > 0 ? 32 : 16);
    for (int i = 0; i < 16; i++) {
        tag[i] = sum[i] ^ mask[i];
    }
    /* The sum and the tag, which everybody sees, give the mask. */
    sg_aes_wipe(mask, 16);
    sg_aes_wipe(sum, 16);
}
#endif

/* EverCrypt copies the bytes after the last whole block of a text, and of what goes beside it,
   with `memcpy`, also where there are none, and counts from their address to get there. A
   place of SG that holds nothing may have no address (NULL), and C gives neither `memcpy` nor
   an addition a NULL, even for no bytes: glibc says so of `memcpy`, and the sanitizers stop a
   program that does it. An empty place is given the address of a byte of its own here, which
   nothing reads and nothing writes, since no byte of it is copied. */
static uint8_t sg_evercrypt_none[1];

static uint8_t *sg_evercrypt_place(uint8_t *place) {
    return place != NULL ? place : sg_evercrypt_none;
}

/* A key as EverCrypt holds it: the round keys, the powers after them, and 176 bytes its code writes
   in, so it is one of this call alone while tasks share the key it is a copy of. */
typedef struct {
    EverCrypt_AEAD_state_s state;
    uint8_t bytes[240 + 128 + 176];
} sg_evercrypt_copy;

/* How many of the bytes it takes, to be wiped. It is not a number the compiler knows: of one it knows
   GCC makes an instruction that takes four times as long as the `memset` of C's library, a fifth of
   the time of a short message. */
static size_t sg_evercrypt_taken(int keys) {
    return (size_t)keys + 128 + 176;
}

static void sg_evercrypt_take(sg_evercrypt_copy *copy, int keys, const uint8_t *held) {
    copy->state.impl = keys == 176 ? Spec_Cipher_Expansion_Vale_AES128 : Spec_Cipher_Expansion_Vale_AES256;
    copy->state.ek = copy->bytes;
    memcpy(copy->bytes, held, (size_t)keys);
    memcpy(copy->bytes + keys, held + SG_AES_POWERS, 128);
}

/* `SG_SEALED_IN_PLACE` builds a program that seals and opens every message in the place it is written
   to, as TLS does: for the tests, which hold it to the same answers. */
#if defined(SG_SEALED_IN_PLACE)
#define SG_AES_FROM(from, to, length) (from = (length) > 0 ? memmove(to, from, length) : (to))
#else
#define SG_AES_FROM(from, to, length) ((void)0)
#endif

/* Seals `plain` into `sealed`, which may be the same place, with a nonce of 12 bytes under a key
   `sg_evercrypt_key` made: 0 where it is done. */
uint8_t sg_evercrypt_seal(int keys, const uint8_t *held, uint8_t *nonce, uint8_t *extra, uint32_t extra_length, uint8_t *plain, uint32_t plain_length, uint8_t *sealed, uint8_t *tag) {
    SG_AES_FROM(plain, sealed, plain_length);
#if SG_AES_WIDE
    int form = sg_aes_form();
    if (SG_AES_LONG(plain_length) && form >= SG_AES_32) {
        sg_aes_wide(true, form, keys, held, nonce, extra, extra_length, plain, sealed, plain_length, tag);
        return EverCrypt_Error_Success;
    }
#endif
    sg_evercrypt_copy copy;
    sg_evercrypt_take(&copy, keys, held);
    uint8_t answer = EverCrypt_AEAD_encrypt(&copy.state, nonce, 12, sg_evercrypt_place(extra), extra_length, sg_evercrypt_place(plain), plain_length, sg_evercrypt_place(sealed), tag);
    sg_aes_wipe(copy.bytes, sg_evercrypt_taken(keys));
    return answer;
}

/* Opens what `sg_evercrypt_seal` made into `plain`, which may be the same place: 0 where the tag is
   right, and 3 (`EverCrypt_Error_AuthenticationFailure`) where it is not, with `plain` for the caller to
   wipe. */
uint8_t sg_evercrypt_open(int keys, const uint8_t *held, uint8_t *nonce, uint8_t *extra, uint32_t extra_length, uint8_t *sealed, uint32_t sealed_length, uint8_t *tag, uint8_t *plain) {
    SG_AES_FROM(sealed, plain, sealed_length);
#if SG_AES_WIDE
    int form = sg_aes_form();
    if (SG_AES_LONG(sealed_length) && form >= SG_AES_32) {
        uint8_t expected[16];
        sg_aes_wide(false, form, keys, held, nonce, extra, extra_length, sealed, plain, sealed_length, expected);
        uint8_t other = 0;
        for (int i = 0; i < 16; i++) {
            other = SG_HACL_HIDDEN((uint8_t)(other | (expected[i] ^ tag[i])));
        }
        sg_aes_wipe(expected, 16);
        return other == 0 ? EverCrypt_Error_Success : EverCrypt_Error_AuthenticationFailure;
    }
#endif
    sg_evercrypt_copy copy;
    sg_evercrypt_take(&copy, keys, held);
    uint8_t answer = EverCrypt_AEAD_decrypt(&copy.state, nonce, 12, sg_evercrypt_place(extra), extra_length, sg_evercrypt_place(sealed), sealed_length, tag, sg_evercrypt_place(plain));
    sg_aes_wipe(copy.bytes, sg_evercrypt_taken(keys));
    return answer;
}

/* The two in the place where the text is: a function of SG gives one address of it. */
uint8_t sg_evercrypt_seal_in_place(int keys, const uint8_t *held, uint8_t *nonce, uint8_t *extra, uint32_t extra_length, uint8_t *text, uint32_t length, uint8_t *tag) {
    return sg_evercrypt_seal(keys, held, nonce, extra, extra_length, text, length, text, tag);
}

uint8_t sg_evercrypt_open_in_place(int keys, const uint8_t *held, uint8_t *nonce, uint8_t *extra, uint32_t extra_length, uint8_t *text, uint32_t length, uint8_t *tag) {
    return sg_evercrypt_open(keys, held, nonce, extra, extra_length, text, length, tag, text);
}
