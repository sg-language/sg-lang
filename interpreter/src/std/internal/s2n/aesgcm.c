/* AES-GCM over whole blocks of 16 bytes on ARM64 (choice 4422): what `std/internal/aes.sg` calls to
   encrypt or decrypt a text and take it into its tag at once. It is the machine code of s2n-bignum
   (`src/runtime/s2n/`), proven to give the right bytes, to keep to the memory it is given and to
   take a time that does not depend on the key or the text. On any other processor there is none
   here, and `aes.sg` has other code.

   s2n-bignum: Copyright (c) 2020-2022 The OpenSSL Project Authors; Copyright Amazon.com, Inc. or
   its affiliates. All Rights Reserved. SPDX-License-Identifier: Apache-2.0 */

#include <stdint.h>
#include <string.h>

/* `SG_NO_ASSEMBLY` builds a program without the machine code, and `SG_NO_HARDWARE` one that uses
   none of the processor's instructions: for the tests of the code that runs in its place. */
#if defined(__aarch64__) && !defined(__AARCH64EB__) && !defined(SG_NO_ASSEMBLY) && !defined(SG_NO_HARDWARE)
#define SG_AES_GCM_MACHINE_CODE 1
#else
#define SG_AES_GCM_MACHINE_CODE 0
#endif

#if SG_AES_GCM_MACHINE_CODE
/* One form of each function takes eight blocks together and adds three numbers in one instruction
   (`EOR3`), which came with the instructions of SHA-3: every Mac with an ARM64 processor has it,
   and Arm's Neoverse V1 and N2 and what followed them. The other takes four, on any processor with
   the instructions of AES. `SG_NO_SHA3` builds a program with the second alone, for its tests. */
#if defined(__APPLE__) && !defined(SG_NO_SHA3)
#define SG_AES_GCM_FOUR 0
#else
#define SG_AES_GCM_FOUR 1
#endif
#if defined(SG_NO_SHA3)
#define SG_AES_GCM_EIGHT 0
#else
#define SG_AES_GCM_EIGHT 1
#endif

#if SG_AES_GCM_FOUR
#include "s2n/arm/aes_gcm/aes128_gcm_enc.S"
#include "s2n/arm/aes_gcm/aes128_gcm_dec.S"
#include "s2n/arm/aes_gcm/aes256_gcm_enc.S"
#include "s2n/arm/aes_gcm/aes256_gcm_dec.S"
#endif
#if SG_AES_GCM_EIGHT
#include "s2n/arm/aes_gcm/aes128_gcm_enc_alt.S"
#include "s2n/arm/aes_gcm/aes128_gcm_dec_alt.S"
#include "s2n/arm/aes_gcm/aes256_gcm_enc_alt.S"
#include "s2n/arm/aes_gcm/aes256_gcm_dec_alt.S"
#endif

#if SG_AES_GCM_FOUR && SG_AES_GCM_EIGHT && defined(__linux__)
#include <sys/auxv.h>
#elif SG_AES_GCM_FOUR && SG_AES_GCM_EIGHT && defined(_WIN32)
__declspec(dllimport) int __stdcall IsProcessorFeaturePresent(unsigned long feature);
#endif

/* The text, its length in bits, where it goes, the sum of GHASH, the counter block, the round keys
   and the powers of the key of GHASH. What it gives is the count of the bytes. */
typedef uint64_t sg_aes_gcm_blocks(const uint8_t *in, uint64_t bits, uint8_t *out, uint8_t *sum, uint8_t *counter, const uint8_t *keys, const uint8_t *table);
extern sg_aes_gcm_blocks sg_s2n_aes128_gcm_enc, sg_s2n_aes128_gcm_dec, sg_s2n_aes256_gcm_enc, sg_s2n_aes256_gcm_dec;
extern sg_aes_gcm_blocks sg_s2n_aes128_gcm_enc_alt, sg_s2n_aes128_gcm_dec_alt, sg_s2n_aes256_gcm_enc_alt, sg_s2n_aes256_gcm_dec_alt;
#endif

/* How many powers of the key of GHASH the machine code for this processor reads, which is the
   count of the blocks it takes together: 8, 4, or 0 where there is no machine code. It asks for the
   instructions of AES and the product without carries, which the caller has looked for. */
int sg_aes_gcm_powers(void) {
#if !SG_AES_GCM_MACHINE_CODE
    return 0;
#elif !SG_AES_GCM_FOUR
    return 8;
#elif !SG_AES_GCM_EIGHT
    return 4;
#elif defined(__linux__)
    return (getauxval(AT_HWCAP) & (1UL << 17)) != 0 ? 8 : 4; /* HWCAP_SHA3 */
#elif defined(_WIN32)
    return IsProcessorFeaturePresent(64) ? 8 : 4; /* PF_ARM_SHA3_INSTRUCTIONS_AVAILABLE */
#else
    return 4;
#endif
}

/* `length` bytes of `in`, a whole number of blocks and at least one, encrypted (`sealing`) or
   decrypted into `out`, which may be the same place, from the counter block `counter` on, which is left
   where the next block takes it, and the encrypted ones taken into `sum`. `held` is a key as `aes.sg` holds it: its round keys,
   `keys` bytes of them (176 of a key of 16, 240 of one of 32), the 16 of the key of GHASH, and its
   `powers`, as many as `sg_aes_gcm_powers` said. */
void sg_aes_gcm_whole(int sealing, int powers, int keys, const uint8_t *held, uint8_t *counter, uint8_t *sum, const uint8_t *in, uint8_t *out, int64_t length) {
#if SG_AES_GCM_MACHINE_CODE
#if defined(SG_SEALED_IN_PLACE)
    /* For the tests, which hold a program that has every text in the place it is written to, as TLS
       does, to the same answers. */
    in = memmove(out, in, (size_t)length);
#endif
    const uint8_t *table = held + keys + 16;
    uint64_t bits = (uint64_t)length * 8;
#if SG_AES_GCM_EIGHT
    if (powers == 8) {
        if (keys == 176) {
            (sealing ? sg_s2n_aes128_gcm_enc_alt : sg_s2n_aes128_gcm_dec_alt)(in, bits, out, sum, counter, held, table);
        } else {
            (sealing ? sg_s2n_aes256_gcm_enc_alt : sg_s2n_aes256_gcm_dec_alt)(in, bits, out, sum, counter, held, table);
        }
        return;
    }
#endif
#if SG_AES_GCM_FOUR
    if (keys == 176) {
        (sealing ? sg_s2n_aes128_gcm_enc : sg_s2n_aes128_gcm_dec)(in, bits, out, sum, counter, held, table);
    } else {
        (sealing ? sg_s2n_aes256_gcm_enc : sg_s2n_aes256_gcm_dec)(in, bits, out, sum, counter, held, table);
    }
#endif
    (void)powers;
#else
    (void)sealing; (void)powers; (void)keys; (void)held; (void)counter; (void)sum; (void)in; (void)out; (void)length;
#endif
}

/* The same in the place where the text is: a function of SG gives one address of it. */
void sg_aes_gcm_whole_in_place(int sealing, int powers, int keys, const uint8_t *held, uint8_t *counter, uint8_t *sum, uint8_t *text, int64_t length) {
    sg_aes_gcm_whole(sealing, powers, keys, held, counter, sum, text, text, length);
}
