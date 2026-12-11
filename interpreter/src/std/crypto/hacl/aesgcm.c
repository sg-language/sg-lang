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

/* Whether the proven code of AES-GCM runs on this processor: it is compiled for x86-64, and
   asks for AES-NI, PCLMULQDQ, AVX, SSE and MOVBE, as `EverCrypt_AEAD.c` does before each use.
   EverCrypt asks the processor when it is told to (`EverCrypt_AutoConfig2_init`) and keeps the
   answers in plain variables, so it is told once, by one thread: 0 not asked, 1 being asked,
   2 asked. A thread that finds it being asked waits the few instructions it takes. */
int sg_evercrypt_ready(void) {
    static int asked = 0;
    if (__atomic_load_n(&asked, __ATOMIC_ACQUIRE) != 2) {
        int none = 0;
        if (__atomic_compare_exchange_n(&asked, &none, 1, 0, __ATOMIC_ACQUIRE, __ATOMIC_ACQUIRE)) {
            EverCrypt_AutoConfig2_init();
            __atomic_store_n(&asked, 2, __ATOMIC_RELEASE);
        } else {
            while (__atomic_load_n(&asked, __ATOMIC_ACQUIRE) != 2) {
            }
        }
    }
    return EverCrypt_AutoConfig2_has_aesni() && EverCrypt_AutoConfig2_has_pclmulqdq() && EverCrypt_AutoConfig2_has_avx() && EverCrypt_AutoConfig2_has_sse() && EverCrypt_AutoConfig2_has_movbe();
}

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

/* `EverCrypt_AEAD_encrypt_expand` with a nonce of 12 bytes, every place given an address. */
uint8_t sg_evercrypt_seal(uint8_t algorithm, uint8_t *key, uint8_t *nonce, uint8_t *extra, uint32_t extra_length, uint8_t *plain, uint32_t plain_length, uint8_t *sealed, uint8_t *tag) {
    return EverCrypt_AEAD_encrypt_expand(algorithm, key, nonce, 12, sg_evercrypt_place(extra), extra_length, sg_evercrypt_place(plain), plain_length, sg_evercrypt_place(sealed), tag);
}

/* `EverCrypt_AEAD_decrypt_expand` with a nonce of 12 bytes, every place given an address. */
uint8_t sg_evercrypt_open(uint8_t algorithm, uint8_t *key, uint8_t *nonce, uint8_t *extra, uint32_t extra_length, uint8_t *sealed, uint32_t sealed_length, uint8_t *tag, uint8_t *plain) {
    return EverCrypt_AEAD_decrypt_expand(algorithm, key, nonce, 12, sg_evercrypt_place(extra), extra_length, sg_evercrypt_place(sealed), sealed_length, tag, sg_evercrypt_place(plain));
}
