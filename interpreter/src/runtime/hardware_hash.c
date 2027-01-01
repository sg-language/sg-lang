#if !SG_FREESTANDING && (defined(__aarch64__) || defined(_M_ARM64))
#include <arm_acle.h>
#include <arm_neon.h>
#if defined(__APPLE__)
#include <sys/sysctl.h>
#elif defined(__linux__)
#include <sys/auxv.h>
#endif
#if defined(__clang__)
#define SG_HW_CRC __attribute__((target("crc")))
#define SG_HW_PMULL __attribute__((target("crc,aes")))
#define SG_HW_SHA __attribute__((target("sha2")))
#define SG_HW_SHA512 __attribute__((target("sha3")))
#else
#define SG_HW_CRC __attribute__((target("+crc")))
#define SG_HW_PMULL __attribute__((target("+crc+crypto")))
#define SG_HW_SHA __attribute__((target("+crypto")))
/* Before GCC 13 its header has these instructions for a processor of ARMv8.2 alone; none without that has them. */
#if __GNUC__ < 13
#define SG_HW_SHA512 __attribute__((target("arch=armv8.2-a+sha3")))
#else
#define SG_HW_SHA512 __attribute__((target("+sha3")))
#endif
#endif
#define SG_HW_ARM 1
#elif !SG_FREESTANDING && (defined(__x86_64__) || defined(_M_X64))
#include <cpuid.h>
#include <immintrin.h>
#define SG_HW_CRC __attribute__((target("pclmul,sse4.1")))
#define SG_HW_WIDE __attribute__((target("avx2")))
#define SG_HW_CRC_WIDE __attribute__((target("avx2,vpclmulqdq,pclmul,sse4.1")))
#define SG_HW_SHA __attribute__((target("sha,sse4.1")))
#define SG_HW_SHA512 __attribute__((target("avx2,bmi2")))
#define SG_HW_X86 1
#endif

#if defined(SG_HW_ARM) || defined(SG_HW_X86)
/* What the processor has: 2 the instructions of CRC-32 (on x86-64 PCLMULQDQ), 4 those of
   SHA-256, 8 on ARM the carry-less product (PMULL), 16 on ARM those of SHA-512 and on x86-64 what
   the code of SHA-512 asks for (AVX2, and the rotations of BMI2), 32 on ARM those of AES, 64 on
   x86-64 all that the proven assembly of AES-GCM asks for, 128 on x86-64 the registers of 32
   bytes (AVX2), 256 there the carry-less product over them (VPCLMULQDQ); 1 that it was asked.
   A program built with `SG_NO_HARDWARE` finds none: the tests of the code that does
   without the instructions run it on a processor that has them. */
static int sg_hw_features = 0;
static int sg_hw_ask(void) {
    int found = 1;
#if defined(SG_NO_HARDWARE)
#elif defined(SG_HW_ARM) && defined(__APPLE__)
    int has = 0;
    size_t size = sizeof has;
    if (sysctlbyname("hw.optional.armv8_crc32", &has, &size, NULL, 0) == 0 && has) found |= 2;
    has = 0;
    size = sizeof has;
    if (sysctlbyname("hw.optional.arm.FEAT_SHA256", &has, &size, NULL, 0) == 0 && has) found |= 4;
    has = 0;
    size = sizeof has;
    if (sysctlbyname("hw.optional.arm.FEAT_PMULL", &has, &size, NULL, 0) == 0 && has) found |= 8;
    has = 0;
    size = sizeof has;
    if (sysctlbyname("hw.optional.arm.FEAT_SHA512", &has, &size, NULL, 0) == 0 && has) found |= 16;
    has = 0;
    size = sizeof has;
    if (sysctlbyname("hw.optional.arm.FEAT_AES", &has, &size, NULL, 0) == 0 && has) found |= 32;
#elif defined(SG_HW_ARM) && defined(__linux__)
    unsigned long caps = getauxval(AT_HWCAP);
    if (caps & (1UL << 7)) found |= 2;  /* HWCAP_CRC32 */
    if (caps & (1UL << 6)) found |= 4;  /* HWCAP_SHA2 */
    if (caps & (1UL << 4)) found |= 8;  /* HWCAP_PMULL */
    if (caps & (1UL << 21)) found |= 16;  /* HWCAP_SHA512 */
    if (caps & (1UL << 3)) found |= 32;  /* HWCAP_AES */
#elif defined(SG_HW_ARM) && defined(_WIN32)
    if (IsProcessorFeaturePresent(31)) found |= 2;  /* PF_ARM_V8_CRC32_INSTRUCTIONS_AVAILABLE */
    if (IsProcessorFeaturePresent(30)) found |= 4 | 8 | 32;  /* PF_ARM_V8_CRYPTO_INSTRUCTIONS_AVAILABLE */
    if (IsProcessorFeaturePresent(65)) found |= 16;  /* PF_ARM_SHA512_INSTRUCTIONS_AVAILABLE */
#elif defined(SG_HW_X86)
    unsigned a, b, c, d;
    if (__get_cpuid(1, &a, &b, &c, &d)) {
        bool sse41 = (c >> 19) & 1;
        if (sse41 && ((c >> 1) & 1)) found |= 2;  /* PCLMULQDQ */
        /* An OSXSAVE by which the system says that it keeps the registers of AVX. */
        bool avx = false;
        if (((c >> 27) & 1) && ((c >> 28) & 1)) {
            unsigned kept, above;
            __asm__("xgetbv" : "=a"(kept), "=d"(above) : "c"(0));
            (void)above;
            avx = (kept & 6) == 6;
        }
        /* AES-NI, PCLMULQDQ, SSE, MOVBE and AVX: what `EverCrypt_AutoConfig2_init` looks at
           (choice 3331). */
        if (avx && ((c >> 25) & 1) && ((c >> 1) & 1) && ((d >> 25) & 1) && ((c >> 22) & 1)) found |= 64;
        if (sse41 && __get_cpuid_count(7, 0, &a, &b, &c, &d)) {
            if ((b >> 29) & 1) found |= 4;  /* SHA */
            if (avx && ((b >> 5) & 1)) {
                found |= 128;  /* AVX2 */
                if ((b >> 8) & 1) found |= 16;  /* BMI2 */
                if ((found & 2) && ((c >> 10) & 1)) found |= 256;  /* VPCLMULQDQ */
            }
        }
    }
#endif
    __atomic_store_n(&sg_hw_features, found, __ATOMIC_RELAXED);
    return found;
}
static inline int sg_hw_has(int bit) {
    int found = __atomic_load_n(&sg_hw_features, __ATOMIC_RELAXED);
    if (!found) found = sg_hw_ask();
    return found & bit;
}
#endif

static const uint32_t sg_sha256_k[64] = {
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
};

#if defined(SG_HW_ARM) || defined(SG_HW_X86)
static const uint64_t sg_sha512_k[80] = {
    0x428a2f98d728ae22ULL, 0x7137449123ef65cdULL, 0xb5c0fbcfec4d3b2fULL, 0xe9b5dba58189dbbcULL,
    0x3956c25bf348b538ULL, 0x59f111f1b605d019ULL, 0x923f82a4af194f9bULL, 0xab1c5ed5da6d8118ULL,
    0xd807aa98a3030242ULL, 0x12835b0145706fbeULL, 0x243185be4ee4b28cULL, 0x550c7dc3d5ffb4e2ULL,
    0x72be5d74f27b896fULL, 0x80deb1fe3b1696b1ULL, 0x9bdc06a725c71235ULL, 0xc19bf174cf692694ULL,
    0xe49b69c19ef14ad2ULL, 0xefbe4786384f25e3ULL, 0x0fc19dc68b8cd5b5ULL, 0x240ca1cc77ac9c65ULL,
    0x2de92c6f592b0275ULL, 0x4a7484aa6ea6e483ULL, 0x5cb0a9dcbd41fbd4ULL, 0x76f988da831153b5ULL,
    0x983e5152ee66dfabULL, 0xa831c66d2db43210ULL, 0xb00327c898fb213fULL, 0xbf597fc7beef0ee4ULL,
    0xc6e00bf33da88fc2ULL, 0xd5a79147930aa725ULL, 0x06ca6351e003826fULL, 0x142929670a0e6e70ULL,
    0x27b70a8546d22ffcULL, 0x2e1b21385c26c926ULL, 0x4d2c6dfc5ac42aedULL, 0x53380d139d95b3dfULL,
    0x650a73548baf63deULL, 0x766a0abb3c77b2a8ULL, 0x81c2c92e47edaee6ULL, 0x92722c851482353bULL,
    0xa2bfe8a14cf10364ULL, 0xa81a664bbc423001ULL, 0xc24b8b70d0f89791ULL, 0xc76c51a30654be30ULL,
    0xd192e819d6ef5218ULL, 0xd69906245565a910ULL, 0xf40e35855771202aULL, 0x106aa07032bbd1b8ULL,
    0x19a4c116b8d2d0c8ULL, 0x1e376c085141ab53ULL, 0x2748774cdf8eeb99ULL, 0x34b0bcb5e19b48a8ULL,
    0x391c0cb3c5c95a63ULL, 0x4ed8aa4ae3418acbULL, 0x5b9cca4f7763e373ULL, 0x682e6ff3d6b2b8a3ULL,
    0x748f82ee5defb2fcULL, 0x78a5636f43172f60ULL, 0x84c87814a1f0ab72ULL, 0x8cc702081a6439ecULL,
    0x90befffa23631e28ULL, 0xa4506cebde82bde9ULL, 0xbef9a3f7b2c67915ULL, 0xc67178f2e372532bULL,
    0xca273eceea26619cULL, 0xd186b8c721c0c207ULL, 0xeada7dd6cde0eb1eULL, 0xf57d4f7fee6ed178ULL,
    0x06f067aa72176fbaULL, 0x0a637dc5a2c898a6ULL, 0x113f9804bef90daeULL, 0x1b710b35131c471bULL,
    0x28db77f523047d84ULL, 0x32caab7b40c72493ULL, 0x3c9ebe0a15c9bebcULL, 0x431d67c49c100d4cULL,
    0x4cc5d4becb3e42b6ULL, 0x597f299cfc657e2aULL, 0x5fcb6fab3ad6faecULL, 0x6c44198c4a475817ULL
};

/* What a SHA-256 of `length` bytes takes in after the whole blocks of its last `n` at `p`: the bytes
   left, a one bit, zeros and the length in bits, in one block of `last` or two. With `n` 0, `p` may
   be null, to which C adds nothing. */
static inline int64_t sg_sha256_last(uint8_t* last, const uint8_t* p, int64_t n, uint64_t length) {
    int64_t left = n % 64, blocks = left < 56 ? 1 : 2;
    uint64_t bits = __builtin_bswap64(length * 8);
    memset(last, 0, 64);
    if (blocks == 2) memset(last + 64, 0, 64);
    if (left > 0) memcpy(last, p + n - left, (size_t)left);
    last[left] = 0x80;
    memcpy(last + 64 * blocks - 8, &bits, 8);
    return blocks;
}
#endif

/* CRC-32 by carry-less products (Intel, "Fast CRC Computation for Generic Polynomials Using
   PCLMULQDQ", 2009): eight streams of 16 bytes, each folded forward over the next 128 bytes (four
   over the next 64 when there are fewer), then folded into one 16 bytes apart, then the rest 16
   bytes at a time. The keys, low then high, are those of the reflected polynomial of zlib for those
   distances, as `crc32fast` and zlib-ng use. On ARM what is left is 16 bytes whose CRC-32 from a
   zero register, carried on over the last bytes, is that of the whole. On x86-64 the last bytes,
   fewer than 16, are folded in too (choice 4387), and a Barrett reduction brings what is left to 32
   bits. */
#define SG_CRC32_FOLD_1024 0x1e88ef372, 0x14a7fe880
#define SG_CRC32_FOLD_512 0x154442bd4, 0x1c6e41596
#define SG_CRC32_FOLD_128 0x1751997d0, 0x0ccaa009e

#if defined(SG_HW_ARM)
/* The register after `n` bytes with `crc32x` eight at a time, then `crc32w`, `crc32h`, `crc32b`. */
SG_HW_CRC static uint32_t sg_crc32_arm(uint32_t c, const uint8_t* p, int64_t n) {
    while (n >= 8) {
        uint64_t word;
        memcpy(&word, p, 8);
        c = __crc32d(c, word);
        p += 8;
        n -= 8;
    }
    if (n >= 4) {
        uint32_t word;
        memcpy(&word, p, 4);
        c = __crc32w(c, word);
        p += 4;
        n -= 4;
    }
    if (n >= 2) {
        uint16_t word;
        memcpy(&word, p, 2);
        c = __crc32h(c, word);
        p += 2;
        n -= 2;
    }
    if (n > 0) c = __crc32b(c, *p);
    return c;
}
SG_HW_PMULL static inline uint64x2_t sg_crc32_fold(uint64x2_t a, uint64x2_t b, uint64x2_t keys) {
    poly128_t low = vmull_p64((poly64_t)vgetq_lane_u64(a, 0), (poly64_t)vgetq_lane_u64(keys, 0));
    poly128_t high = vmull_high_p64(vreinterpretq_p64_u64(a), vreinterpretq_p64_u64(keys));
    return veorq_u64(b, veorq_u64(vreinterpretq_u64_p128(low), vreinterpretq_u64_p128(high)));
}
/* At least `16 * streams` bytes, `streams` 8 or 4. */
SG_HW_PMULL static inline uint32_t sg_crc32_arm_fold(uint32_t c, const uint8_t* p, int64_t n, int streams) {
    /* Not `near` and `far`, which the headers of Windows make words of nothing. */
    static const uint64_t keys1024[2] = { SG_CRC32_FOLD_1024 }, keys512[2] = { SG_CRC32_FOLD_512 }, keys128[2] = { SG_CRC32_FOLD_128 };
    uint64x2_t v[8];
    for (int i = 0; i < streams; i++) v[i] = vreinterpretq_u64_u8(vld1q_u8(p + 16 * i));
    v[0] = veorq_u64(v[0], vsetq_lane_u64((uint64_t)c, vdupq_n_u64(0), 0));
    p += 16 * streams;
    n -= 16 * streams;
    uint64x2_t keys = vld1q_u64(streams == 8 ? keys1024 : keys512);
    while (n >= 16 * streams) {
        for (int i = 0; i < streams; i++) v[i] = sg_crc32_fold(v[i], vreinterpretq_u64_u8(vld1q_u8(p + 16 * i)), keys);
        p += 16 * streams;
        n -= 16 * streams;
    }
    keys = vld1q_u64(keys128);
    uint64x2_t x = v[0];
    for (int i = 1; i < streams; i++) x = sg_crc32_fold(x, v[i], keys);
    while (n >= 16) {
        x = sg_crc32_fold(x, vreinterpretq_u64_u8(vld1q_u8(p)), keys);
        p += 16;
        n -= 16;
    }
    c = __crc32d(0, vgetq_lane_u64(x, 0));
    c = __crc32d(c, vgetq_lane_u64(x, 1));
    return sg_crc32_arm(c, p, n);
}
SG_HW_PMULL static uint32_t sg_crc32_arm_fold8(uint32_t c, const uint8_t* p, int64_t n) { return sg_crc32_arm_fold(c, p, n, 8); }
SG_HW_PMULL static uint32_t sg_crc32_arm_fold4(uint32_t c, const uint8_t* p, int64_t n) { return sg_crc32_arm_fold(c, p, n, 4); }
/* The rounds of SHA-256 four at a time, and the words of the message made four at a time, written
   out: as a loop the four words of the message do not stay in registers. ARM keeps the state as it
   is written, a b c d and e f g h. `sha256h` writes over the a b c d it reads, so one of the two has
   to be a copy: the empty `asm` makes it `before`, which only `sha256h2` reads. GCC and Clang alike
   copy the other one, and every four rounds then wait for a copy too (choice 4367). */
#define SG_SHA_ARM_ROUNDS(m, i) do { \
        uint32x4_t wk = vaddq_u32(m, vld1q_u32(sg_sha256_k + 4 * (i))), before = abcd; \
        __asm__("" : "+w"(before)); \
        abcd = vsha256hq_u32(abcd, efgh, wk); \
        efgh = vsha256h2q_u32(efgh, before, wk); \
    } while (0)
#define SG_SHA_ARM_NEXT(m0, m1, m2, m3) m0 = vsha256su1q_u32(vsha256su0q_u32(m0, m1), m2, m3)
SG_HW_SHA static inline uint32x4x2_t sg_sha256_arm_blocks(uint32x4x2_t state, const uint8_t* p, int64_t blocks) {
    uint32x4_t abcd = state.val[0], efgh = state.val[1];
    while (blocks-- > 0) {
        uint32x4_t m0 = vreinterpretq_u32_u8(vrev32q_u8(vld1q_u8(p)));
        uint32x4_t m1 = vreinterpretq_u32_u8(vrev32q_u8(vld1q_u8(p + 16)));
        uint32x4_t m2 = vreinterpretq_u32_u8(vrev32q_u8(vld1q_u8(p + 32)));
        uint32x4_t m3 = vreinterpretq_u32_u8(vrev32q_u8(vld1q_u8(p + 48)));
        uint32x4_t abcd0 = abcd, efgh0 = efgh;
        for (int i = 0; i < 12; i += 4) {
            SG_SHA_ARM_ROUNDS(m0, i);
            SG_SHA_ARM_NEXT(m0, m1, m2, m3);
            SG_SHA_ARM_ROUNDS(m1, i + 1);
            SG_SHA_ARM_NEXT(m1, m2, m3, m0);
            SG_SHA_ARM_ROUNDS(m2, i + 2);
            SG_SHA_ARM_NEXT(m2, m3, m0, m1);
            SG_SHA_ARM_ROUNDS(m3, i + 3);
            SG_SHA_ARM_NEXT(m3, m0, m1, m2);
        }
        SG_SHA_ARM_ROUNDS(m0, 12);
        SG_SHA_ARM_ROUNDS(m1, 13);
        SG_SHA_ARM_ROUNDS(m2, 14);
        SG_SHA_ARM_ROUNDS(m3, 15);
        abcd = vaddq_u32(abcd, abcd0);
        efgh = vaddq_u32(efgh, efgh0);
        p += 64;
    }
    return (uint32x4x2_t){ { abcd, efgh } };
}
SG_HW_SHA static void sg_sha256_arm(uint32_t* state, const uint8_t* p, int64_t blocks) {
    uint32x4x2_t s = sg_sha256_arm_blocks((uint32x4x2_t){ { vld1q_u32(state), vld1q_u32(state + 4) } }, p, blocks);
    vst1q_u32(state, s.val[0]);
    vst1q_u32(state + 4, s.val[1]);
}
/* The hash of `n` bytes from the words `start`, `length` bytes in all with those before them. */
SG_HW_SHA static void sg_sha256_arm_end(const uint32_t* start, const uint8_t* p, int64_t n, uint64_t length, uint8_t* hash) {
    uint32x4x2_t s = { { vld1q_u32(start), vld1q_u32(start + 4) } };
    if (n >= 64) s = sg_sha256_arm_blocks(s, p, n / 64);
    uint8_t last[128];
    int64_t blocks = sg_sha256_last(last, p, n, length);
    s = sg_sha256_arm_blocks(s, last, blocks);
    vst1q_u8(hash, vrev32q_u8(vreinterpretq_u8_u32(s.val[0])));
    vst1q_u8(hash + 16, vrev32q_u8(vreinterpretq_u8_u32(s.val[1])));
}

/* Two rounds of SHA-512 from two words of the message. The state is four pairs, a b, c d, e f and
   g h; after the two rounds the pairs stand two places on, so the next two rounds name them turned
   by one pair, and the fourth call leaves them as the first found them. */
#define SG_SHA512_ARM_ROUNDS(m, i, ab, cd, ef, gh) do { \
        uint64x2_t wk = vaddq_u64(m, vld1q_u64(sg_sha512_k + 2 * (i))); \
        uint64x2_t sum = vaddq_u64(vextq_u64(wk, wk, 1), gh); \
        uint64x2_t mid = vsha512hq_u64(sum, vextq_u64(ef, gh, 1), vextq_u64(cd, ef, 1)); \
        gh = vsha512h2q_u64(mid, cd, ab); \
        cd = vaddq_u64(cd, mid); \
    } while (0)
#define SG_SHA512_ARM_NEXT(m0, m1, m4, m5, m7) m0 = vsha512su1q_u64(vsha512su0q_u64(m0, m1), m7, vextq_u64(m4, m5, 1))
#define SG_SHA512_ARM_SIXTEEN(i) do { \
        SG_SHA512_ARM_ROUNDS(m0, (i), ab, cd, ef, gh); \
        SG_SHA512_ARM_ROUNDS(m1, (i) + 1, gh, ab, cd, ef); \
        SG_SHA512_ARM_ROUNDS(m2, (i) + 2, ef, gh, ab, cd); \
        SG_SHA512_ARM_ROUNDS(m3, (i) + 3, cd, ef, gh, ab); \
        SG_SHA512_ARM_ROUNDS(m4, (i) + 4, ab, cd, ef, gh); \
        SG_SHA512_ARM_ROUNDS(m5, (i) + 5, gh, ab, cd, ef); \
        SG_SHA512_ARM_ROUNDS(m6, (i) + 6, ef, gh, ab, cd); \
        SG_SHA512_ARM_ROUNDS(m7, (i) + 7, cd, ef, gh, ab); \
    } while (0)
SG_HW_SHA512 static void sg_sha512_arm(uint64_t* state, const uint8_t* p, int64_t blocks) {
    uint64x2_t ab = vld1q_u64(state), cd = vld1q_u64(state + 2), ef = vld1q_u64(state + 4), gh = vld1q_u64(state + 6);
    while (blocks-- > 0) {
        uint64x2_t m0 = vreinterpretq_u64_u8(vrev64q_u8(vld1q_u8(p)));
        uint64x2_t m1 = vreinterpretq_u64_u8(vrev64q_u8(vld1q_u8(p + 16)));
        uint64x2_t m2 = vreinterpretq_u64_u8(vrev64q_u8(vld1q_u8(p + 32)));
        uint64x2_t m3 = vreinterpretq_u64_u8(vrev64q_u8(vld1q_u8(p + 48)));
        uint64x2_t m4 = vreinterpretq_u64_u8(vrev64q_u8(vld1q_u8(p + 64)));
        uint64x2_t m5 = vreinterpretq_u64_u8(vrev64q_u8(vld1q_u8(p + 80)));
        uint64x2_t m6 = vreinterpretq_u64_u8(vrev64q_u8(vld1q_u8(p + 96)));
        uint64x2_t m7 = vreinterpretq_u64_u8(vrev64q_u8(vld1q_u8(p + 112)));
        uint64x2_t ab0 = ab, cd0 = cd, ef0 = ef, gh0 = gh;
        SG_SHA512_ARM_SIXTEEN(0);
        for (int i = 8; i < 40; i += 8) {
            SG_SHA512_ARM_NEXT(m0, m1, m4, m5, m7);
            SG_SHA512_ARM_NEXT(m1, m2, m5, m6, m0);
            SG_SHA512_ARM_NEXT(m2, m3, m6, m7, m1);
            SG_SHA512_ARM_NEXT(m3, m4, m7, m0, m2);
            SG_SHA512_ARM_NEXT(m4, m5, m0, m1, m3);
            SG_SHA512_ARM_NEXT(m5, m6, m1, m2, m4);
            SG_SHA512_ARM_NEXT(m6, m7, m2, m3, m5);
            SG_SHA512_ARM_NEXT(m7, m0, m3, m4, m6);
            SG_SHA512_ARM_SIXTEEN(i);
        }
        ab = vaddq_u64(ab, ab0);
        cd = vaddq_u64(cd, cd0);
        ef = vaddq_u64(ef, ef0);
        gh = vaddq_u64(gh, gh0);
        p += 128;
    }
    vst1q_u64(state, ab);
    vst1q_u64(state + 2, cd);
    vst1q_u64(state + 4, ef);
    vst1q_u64(state + 6, gh);
}
#endif

#if defined(SG_HW_X86)
SG_HW_CRC static inline __m128i sg_crc32_fold(__m128i a, __m128i b, __m128i keys) {
    return _mm_xor_si128(_mm_xor_si128(b, _mm_clmulepi64_si128(a, keys, 0x00)), _mm_clmulepi64_si128(a, keys, 0x11));
}
#define SG_CRC32_KEYS_128 _mm_set_epi64x(0x0ccaa009e, 0x1751997d0)
/* What is left after the streams, `x` standing for all the bytes before `p`, at least 16 of them:
   16 bytes at a time, then the last `n`, 1 to 15, which push as many bytes out of `x`. Those are
   folded over the 16 bytes that end with the last one. Then 128 bits to 32. */
SG_HW_CRC static inline uint32_t sg_crc32_x86_end(__m128i x, const uint8_t* p, int64_t n) {
    const __m128i keys = SG_CRC32_KEYS_128;
    while (n >= 16) {
        x = sg_crc32_fold(x, _mm_loadu_si128((const __m128i*)p), keys);
        p += 16;
        n -= 16;
    }
    if (n > 0) {
        /* `up` brings the first `n` bytes of `x` to the top and zeros below them; `down` the others
           to the bottom, and where it has zeros the last bytes stand. */
        __m128i up = _mm_add_epi8(_mm_setr_epi8(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15), _mm_set1_epi8((char)(n - 16)));
        __m128i down = _mm_xor_si128(up, _mm_set1_epi8(-128));
        __m128i last = _mm_blendv_epi8(_mm_shuffle_epi8(x, down), _mm_loadu_si128((const __m128i*)(p + n - 16)), down);
        x = sg_crc32_fold(_mm_shuffle_epi8(x, up), last, keys);
    }
    const __m128i low32 = _mm_set_epi32(0, 0, 0, -1), pu = _mm_set_epi64x(0x1F7011641, 0x1DB710641);
    x = _mm_xor_si128(_mm_clmulepi64_si128(x, keys, 0x10), _mm_srli_si128(x, 8));
    x = _mm_xor_si128(_mm_clmulepi64_si128(_mm_and_si128(x, low32), _mm_set_epi64x(0, 0x163cd6124), 0x00), _mm_srli_si128(x, 4));
    __m128i t = _mm_clmulepi64_si128(_mm_and_si128(x, low32), pu, 0x10);
    t = _mm_clmulepi64_si128(_mm_and_si128(t, low32), pu, 0x00);
    return (uint32_t)_mm_extract_epi32(_mm_xor_si128(x, t), 1);
}
/* At least 16 bytes: in one stream of 16 bytes, and from 128 bytes on in four. */
SG_HW_CRC static uint32_t sg_crc32_x86(uint32_t c, const uint8_t* p, int64_t n) {
    __m128i x = _mm_xor_si128(_mm_loadu_si128((const __m128i*)p), _mm_cvtsi32_si128((int)c));
    if (n < 128) return sg_crc32_x86_end(x, p + 16, n - 16);
    __m128i x1 = _mm_loadu_si128((const __m128i*)(p + 16)), x2 = _mm_loadu_si128((const __m128i*)(p + 32)), x3 = _mm_loadu_si128((const __m128i*)(p + 48));
    __m128i keys = _mm_set_epi64x(0x1c6e41596, 0x154442bd4);
    p += 64;
    n -= 64;
    while (n >= 64) {
        x = sg_crc32_fold(x, _mm_loadu_si128((const __m128i*)p), keys);
        x1 = sg_crc32_fold(x1, _mm_loadu_si128((const __m128i*)(p + 16)), keys);
        x2 = sg_crc32_fold(x2, _mm_loadu_si128((const __m128i*)(p + 32)), keys);
        x3 = sg_crc32_fold(x3, _mm_loadu_si128((const __m128i*)(p + 48)), keys);
        p += 64;
        n -= 64;
    }
    keys = SG_CRC32_KEYS_128;
    x = sg_crc32_fold(sg_crc32_fold(sg_crc32_fold(x, x1, keys), x2, keys), x3, keys);
    return sg_crc32_x86_end(x, p, n);
}
SG_HW_CRC_WIDE static inline __m256i sg_crc32_fold_wide(__m256i a, __m256i b, __m256i keys) {
    return _mm256_xor_si256(_mm256_xor_si256(b, _mm256_clmulepi64_epi128(a, keys, 0x00)), _mm256_clmulepi64_epi128(a, keys, 0x11));
}
/* At least 128 bytes, the eight streams two in a register. */
SG_HW_CRC_WIDE static uint32_t sg_crc32_x86_wide(uint32_t c, const uint8_t* p, int64_t n) {
    __m256i v0 = _mm256_xor_si256(_mm256_loadu_si256((const __m256i*)p), _mm256_inserti128_si256(_mm256_setzero_si256(), _mm_cvtsi32_si128((int)c), 0));
    __m256i v1 = _mm256_loadu_si256((const __m256i*)(p + 32)), v2 = _mm256_loadu_si256((const __m256i*)(p + 64)), v3 = _mm256_loadu_si256((const __m256i*)(p + 96));
    const __m256i wide = _mm256_set_epi64x(0x14a7fe880, 0x1e88ef372, 0x14a7fe880, 0x1e88ef372);
    p += 128;
    n -= 128;
    while (n >= 128) {
        v0 = sg_crc32_fold_wide(v0, _mm256_loadu_si256((const __m256i*)p), wide);
        v1 = sg_crc32_fold_wide(v1, _mm256_loadu_si256((const __m256i*)(p + 32)), wide);
        v2 = sg_crc32_fold_wide(v2, _mm256_loadu_si256((const __m256i*)(p + 64)), wide);
        v3 = sg_crc32_fold_wide(v3, _mm256_loadu_si256((const __m256i*)(p + 96)), wide);
        p += 128;
        n -= 128;
    }
    const __m128i keys = SG_CRC32_KEYS_128;
    __m128i x = sg_crc32_fold(_mm256_castsi256_si128(v0), _mm256_extracti128_si256(v0, 1), keys);
    x = sg_crc32_fold(sg_crc32_fold(x, _mm256_castsi256_si128(v1), keys), _mm256_extracti128_si256(v1, 1), keys);
    x = sg_crc32_fold(sg_crc32_fold(x, _mm256_castsi256_si128(v2), keys), _mm256_extracti128_si256(v2, 1), keys);
    x = sg_crc32_fold(sg_crc32_fold(x, _mm256_castsi256_si128(v3), keys), _mm256_extracti128_si256(v3, 1), keys);
    return sg_crc32_x86_end(x, p, n);
}
/* SHA-NI keeps the state as a b e f and c d g h, and does two rounds an instruction; written out
   as on ARM. */
#define SG_SHA_X86_ROUNDS(m, i) do { \
        __m128i wk = _mm_add_epi32(m, _mm_loadu_si128((const __m128i*)(sg_sha256_k + 4 * (i)))); \
        cdgh = _mm_sha256rnds2_epu32(cdgh, abef, wk); \
        abef = _mm_sha256rnds2_epu32(abef, cdgh, _mm_shuffle_epi32(wk, 0x0E)); \
    } while (0)
#define SG_SHA_X86_NEXT(m0, m1, m2, m3) \
    m0 = _mm_sha256msg2_epu32(_mm_add_epi32(_mm_sha256msg1_epu32(m0, m1), _mm_alignr_epi8(m3, m2, 4)), m3)
#define SG_SHA_X86_ORDER _mm_set_epi64x(0x0c0d0e0f08090a0bLL, 0x0405060700010203LL)
SG_HW_SHA static inline void sg_sha256_x86_blocks(__m128i* state, const uint8_t* p, int64_t blocks) {
    const __m128i order = SG_SHA_X86_ORDER;
    __m128i t = _mm_shuffle_epi32(state[0], 0xB1);
    __m128i cdgh = _mm_shuffle_epi32(state[1], 0x1B);
    __m128i abef = _mm_alignr_epi8(t, cdgh, 8);
    cdgh = _mm_blend_epi16(cdgh, t, 0xF0);
    while (blocks-- > 0) {
        __m128i m0 = _mm_shuffle_epi8(_mm_loadu_si128((const __m128i*)p), order);
        __m128i m1 = _mm_shuffle_epi8(_mm_loadu_si128((const __m128i*)(p + 16)), order);
        __m128i m2 = _mm_shuffle_epi8(_mm_loadu_si128((const __m128i*)(p + 32)), order);
        __m128i m3 = _mm_shuffle_epi8(_mm_loadu_si128((const __m128i*)(p + 48)), order);
        __m128i abef0 = abef, cdgh0 = cdgh;
        for (int i = 0; i < 12; i += 4) {
            SG_SHA_X86_ROUNDS(m0, i);
            SG_SHA_X86_NEXT(m0, m1, m2, m3);
            SG_SHA_X86_ROUNDS(m1, i + 1);
            SG_SHA_X86_NEXT(m1, m2, m3, m0);
            SG_SHA_X86_ROUNDS(m2, i + 2);
            SG_SHA_X86_NEXT(m2, m3, m0, m1);
            SG_SHA_X86_ROUNDS(m3, i + 3);
            SG_SHA_X86_NEXT(m3, m0, m1, m2);
        }
        SG_SHA_X86_ROUNDS(m0, 12);
        SG_SHA_X86_ROUNDS(m1, 13);
        SG_SHA_X86_ROUNDS(m2, 14);
        SG_SHA_X86_ROUNDS(m3, 15);
        abef = _mm_add_epi32(abef, abef0);
        cdgh = _mm_add_epi32(cdgh, cdgh0);
        p += 64;
    }
    t = _mm_shuffle_epi32(abef, 0x1B);
    cdgh = _mm_shuffle_epi32(cdgh, 0xB1);
    state[0] = _mm_blend_epi16(t, cdgh, 0xF0);
    state[1] = _mm_alignr_epi8(cdgh, t, 8);
}
SG_HW_SHA static void sg_sha256_x86(uint32_t* state, const uint8_t* p, int64_t blocks) {
    __m128i s[2] = { _mm_loadu_si128((const __m128i*)state), _mm_loadu_si128((const __m128i*)(state + 4)) };
    sg_sha256_x86_blocks(s, p, blocks);
    _mm_storeu_si128((__m128i*)state, s[0]);
    _mm_storeu_si128((__m128i*)(state + 4), s[1]);
}
/* As `sg_sha256_arm_end`. */
SG_HW_SHA static void sg_sha256_x86_end(const uint32_t* start, const uint8_t* p, int64_t n, uint64_t length, uint8_t* hash) {
    __m128i s[2] = { _mm_loadu_si128((const __m128i*)start), _mm_loadu_si128((const __m128i*)(start + 4)) };
    if (n >= 64) sg_sha256_x86_blocks(s, p, n / 64);
    uint8_t last[128];
    int64_t blocks = sg_sha256_last(last, p, n, length);
    sg_sha256_x86_blocks(s, last, blocks);
    _mm_storeu_si128((__m128i*)hash, _mm_shuffle_epi8(s[0], SG_SHA_X86_ORDER));
    _mm_storeu_si128((__m128i*)(hash + 16), _mm_shuffle_epi8(s[1], SG_SHA_X86_ORDER));
}

/* SHA-512 on x86-64, whose servers have no instructions for it: the words of the message are worked
   out two at a time in the registers of 32 bytes (AVX2), those of one block in the low half and
   those of the next in the high one, beside the rounds of the first block, which leave those
   registers idle; the rounds of the second read what was kept for them. Worked out before the
   rounds and not beside them, the same words cost about as much as they saved (choice 4365). A
   block that no other follows stands in both halves. */
#define SG_SHA512_ROR(x, n) ((x) >> (n) | (x) << (64 - (n)))
/* Added to `to` here and now: a C compiler would add the terms of a round in an order of its own,
   by which the next round, which waits for `e`, waits longer. */
#define SG_SHA512_ADD(to, term) do { to += (term); __asm__("" : "+r"(to)); } while (0)
/* A round. `kept` is `b ^ c`, which is the `a ^ b` of the round before. */
#define SG_SHA512_X86_ROUND(a, b, c, d, e, f, g, h, word) do { \
        uint64_t differ = a ^ b; \
        SG_SHA512_ADD(h, word); \
        SG_SHA512_ADD(h, ((f ^ g) & e) ^ g); \
        SG_SHA512_ADD(h, SG_SHA512_ROR(e, 14) ^ SG_SHA512_ROR(e, 18) ^ SG_SHA512_ROR(e, 41)); \
        SG_SHA512_ADD(d, h); \
        SG_SHA512_ADD(h, (differ & kept) ^ b); \
        SG_SHA512_ADD(h, SG_SHA512_ROR(a, 28) ^ SG_SHA512_ROR(a, 34) ^ SG_SHA512_ROR(a, 39)); \
        kept = differ; \
    } while (0)
/* Sixteen rounds, after which the eight words stand where they stood. `NEXT(j)` comes before each
   two, and `words` has two words of one block, then two of the other. */
#define SG_SHA512_X86_SIXTEEN(words, NEXT) do { \
        NEXT(0); SG_SHA512_X86_ROUND(a, b, c, d, e, f, g, h, (words)[0]); SG_SHA512_X86_ROUND(h, a, b, c, d, e, f, g, (words)[1]); \
        NEXT(1); SG_SHA512_X86_ROUND(g, h, a, b, c, d, e, f, (words)[4]); SG_SHA512_X86_ROUND(f, g, h, a, b, c, d, e, (words)[5]); \
        NEXT(2); SG_SHA512_X86_ROUND(e, f, g, h, a, b, c, d, (words)[8]); SG_SHA512_X86_ROUND(d, e, f, g, h, a, b, c, (words)[9]); \
        NEXT(3); SG_SHA512_X86_ROUND(c, d, e, f, g, h, a, b, (words)[12]); SG_SHA512_X86_ROUND(b, c, d, e, f, g, h, a, (words)[13]); \
        NEXT(4); SG_SHA512_X86_ROUND(a, b, c, d, e, f, g, h, (words)[16]); SG_SHA512_X86_ROUND(h, a, b, c, d, e, f, g, (words)[17]); \
        NEXT(5); SG_SHA512_X86_ROUND(g, h, a, b, c, d, e, f, (words)[20]); SG_SHA512_X86_ROUND(f, g, h, a, b, c, d, e, (words)[21]); \
        NEXT(6); SG_SHA512_X86_ROUND(e, f, g, h, a, b, c, d, (words)[24]); SG_SHA512_X86_ROUND(d, e, f, g, h, a, b, c, (words)[25]); \
        NEXT(7); SG_SHA512_X86_ROUND(c, d, e, f, g, h, a, b, (words)[28]); SG_SHA512_X86_ROUND(b, c, d, e, f, g, h, a, (words)[29]); \
    } while (0)
#define SG_SHA512_X86_NO_NEXT(j) (void)0
#define SG_SHA512_X86_ROR(x, n) _mm256_xor_si256(_mm256_srli_epi64(x, n), _mm256_slli_epi64(x, 64 - (n)))
/* The two words of each block sixteen places after those in `m[j]`, put there and, with what their
   rounds add to them, into `words` for the sixteen rounds after these. */
#define SG_SHA512_X86_NEXT(j) do { \
        __m256i x = _mm256_alignr_epi8(m[((j) + 1) & 7], m[j], 8), y = m[((j) + 7) & 7]; \
        __m256i seventh = _mm256_alignr_epi8(m[((j) + 5) & 7], m[((j) + 4) & 7], 8); \
        x = _mm256_xor_si256(_mm256_xor_si256(SG_SHA512_X86_ROR(x, 1), _mm256_shuffle_epi8(x, by_eight)), _mm256_srli_epi64(x, 7)); \
        y = _mm256_xor_si256(_mm256_xor_si256(SG_SHA512_X86_ROR(y, 19), SG_SHA512_X86_ROR(y, 61)), _mm256_srli_epi64(y, 6)); \
        m[j] = _mm256_add_epi64(_mm256_add_epi64(m[j], seventh), _mm256_add_epi64(x, y)); \
        SG_SHA512_X86_KEEP(words + 32 + 4 * (j), m[j], k + 16 + 2 * (j)); \
    } while (0)
#define SG_SHA512_X86_KEEP(to, two, from) \
    _mm256_store_si256((__m256i*)(to), _mm256_add_epi64(two, _mm256_broadcastsi128_si256(_mm_loadu_si128((const __m128i*)(from)))))
#define SG_SHA512_X86_BEGIN() \
    uint64_t a = state[0], b = state[1], c = state[2], d = state[3], e = state[4], f = state[5], g = state[6], h = state[7], kept = b ^ c
#define SG_SHA512_X86_END() do { \
        state[0] += a; state[1] += b; state[2] += c; state[3] += d; state[4] += e; state[5] += f; state[6] += g; state[7] += h; \
    } while (0)
SG_HW_SHA512 static void sg_sha512_x86(uint64_t* state, const uint8_t* p, int64_t blocks) {
    const __m256i order = _mm256_broadcastsi128_si256(_mm_set_epi64x(0x08090a0b0c0d0e0fLL, 0x0001020304050607LL));
    const __m256i by_eight = _mm256_broadcastsi128_si256(_mm_set_epi64x(0x080f0e0d0c0b0a09LL, 0x0007060504030201LL));
    __attribute__((aligned(32))) uint64_t all[160];
    for (; blocks > 0; blocks -= 2, p += 256) {
        const uint8_t* second = blocks > 1 ? p + 128 : p;
        __m256i m[8];
        for (int i = 0; i < 8; i++) {
            __m256i two = _mm256_castsi128_si256(_mm_loadu_si128((const __m128i*)(p + 16 * i)));
            two = _mm256_inserti128_si256(two, _mm_loadu_si128((const __m128i*)(second + 16 * i)), 1);
            m[i] = _mm256_shuffle_epi8(two, order);
            SG_SHA512_X86_KEEP(all + 4 * i, m[i], sg_sha512_k + 2 * i);
        }
        {
            SG_SHA512_X86_BEGIN();
            uint64_t* words = all;
            for (const uint64_t* k = sg_sha512_k; k < sg_sha512_k + 64; k += 16, words += 32) SG_SHA512_X86_SIXTEEN(words, SG_SHA512_X86_NEXT);
            SG_SHA512_X86_SIXTEEN(words, SG_SHA512_X86_NO_NEXT);
            SG_SHA512_X86_END();
        }
        if (blocks == 1) break;
        SG_SHA512_X86_BEGIN();
        for (const uint64_t* words = all + 2; words < all + 160; words += 32) SG_SHA512_X86_SIXTEEN(words, SG_SHA512_X86_NO_NEXT);
        SG_SHA512_X86_END();
    }
}
#endif

/* The register of a CRC-32 after `n` bytes, or -1 where `std` does it itself: no instructions,
   or on x86-64 fewer than 16 bytes, where its table is as fast. On ARM `crc32x` takes what is too
   short to fold. */
static int64_t sg_crc32_hw(uint32_t c, const uint8_t* p, int64_t n) {
#if defined(SG_HW_ARM)
    if (n >= 64 && sg_hw_has(8) && sg_hw_has(2)) return (int64_t)(n >= 128 ? sg_crc32_arm_fold8(c, p, n) : sg_crc32_arm_fold4(c, p, n));
    if (sg_hw_has(2)) return (int64_t)sg_crc32_arm(c, p, n);
#elif defined(SG_HW_X86)
    if (n >= 256 && sg_hw_has(256)) return (int64_t)sg_crc32_x86_wide(c, p, n);
    if (n >= 16 && sg_hw_has(2)) return (int64_t)sg_crc32_x86(c, p, n);
#endif
    (void)c; (void)p; (void)n;
    return -1;
}

/* The two sums of an Adler-32, the second in the higher half, after `n` bytes, or -1 where `std`
   does it itself: no instructions, or fewer than 32 bytes (choice 4387). In a run of 32 bytes the
   first sum gains the bytes; the second gains 32 times the first as it was before the run, and
   each byte times how many bytes of the run are left with it. The sums are taken modulo 65,521
   before they can pass 32 bits, after 5,536 bytes at the most. The last bytes, fewer than 32, are
   taken one by one. */
#define SG_ADLER_MOD 65521u
#if defined(SG_HW_ARM) || defined(SG_HW_X86)
static inline uint32_t sg_adler32_end(uint32_t first, uint32_t second, const uint8_t* p, int64_t n) {
    while (n-- > 0) {
        first += *p++;
        second += first;
    }
    return (second % SG_ADLER_MOD) << 16 | (first % SG_ADLER_MOD);
}
#endif
#if defined(SG_HW_ARM)
/* The bytes are added up by their place in the run, 16 bits each, and multiplied at the end. */
static uint32_t sg_adler32_runs(uint32_t sums, const uint8_t* p, int64_t n) {
    static const uint16_t left[32] = {32, 31, 30, 29, 28, 27, 26, 25, 24, 23, 22, 21, 20, 19, 18, 17, 16, 15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1};
    uint32_t first = sums & 0xffff, second = sums >> 16;
    while (n >= 32) {
        int64_t runs = (n < 5552 ? n : 5552) / 32;
        n -= runs * 32;
        uint32x4_t sum = vdupq_n_u32(0), before = vsetq_lane_u32(first * (uint32_t)runs, vdupq_n_u32(0), 0);
        uint16x8_t places0 = vdupq_n_u16(0), places1 = places0, places2 = places0, places3 = places0;
        for (; runs > 0; runs--, p += 32) {
            uint8x16_t a = vld1q_u8(p), b = vld1q_u8(p + 16);
            before = vaddq_u32(before, sum);
            sum = vpadalq_u16(sum, vpadalq_u8(vpaddlq_u8(a), b));
            places0 = vaddw_u8(places0, vget_low_u8(a));
            places1 = vaddw_high_u8(places1, a);
            places2 = vaddw_u8(places2, vget_low_u8(b));
            places3 = vaddw_high_u8(places3, b);
        }
        uint32x4_t more = vshlq_n_u32(before, 5);
        uint16x8_t places[4] = {places0, places1, places2, places3};
        for (int k = 0; k < 4; k++) {
            uint16x8_t by = vld1q_u16(left + 8 * k);
            more = vmlal_u16(more, vget_low_u16(places[k]), vget_low_u16(by));
            more = vmlal_high_u16(more, places[k], by);
        }
        first = (first + vaddvq_u32(sum)) % SG_ADLER_MOD;
        second = (second + vaddvq_u32(more)) % SG_ADLER_MOD;
    }
    return sg_adler32_end(first, second, p, n);
}
#elif defined(SG_HW_X86)
SG_HW_WIDE static uint32_t sg_adler32_runs(uint32_t sums, const uint8_t* p, int64_t n) {
    uint32_t first = sums & 0xffff, second = sums >> 16;
    const __m256i zero = _mm256_setzero_si256(), ones = _mm256_set1_epi16(1);
    const __m256i left = _mm256_setr_epi8(32, 31, 30, 29, 28, 27, 26, 25, 24, 23, 22, 21, 20, 19, 18, 17, 16, 15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1);
    while (n >= 32) {
        int64_t runs = (n < 5552 ? n : 5552) / 32;
        n -= runs * 32;
        __m256i sum = zero, before = zero, more = zero;
        uint32_t start = second + 32 * (first * (uint32_t)runs);
        for (; runs > 0; runs--, p += 32) {
            __m256i a = _mm256_loadu_si256((const __m256i*)p);
            before = _mm256_add_epi32(before, sum);
            sum = _mm256_add_epi32(sum, _mm256_sad_epu8(a, zero));
            more = _mm256_add_epi32(more, _mm256_madd_epi16(_mm256_maddubs_epi16(a, left), ones));
        }
        more = _mm256_add_epi32(more, _mm256_slli_epi32(before, 5));
        __m128i s = _mm_add_epi32(_mm256_castsi256_si128(sum), _mm256_extracti128_si256(sum, 1));
        __m128i m = _mm_add_epi32(_mm256_castsi256_si128(more), _mm256_extracti128_si256(more, 1));
        s = _mm_add_epi32(s, _mm_shuffle_epi32(s, 0x4e));
        m = _mm_add_epi32(m, _mm_shuffle_epi32(m, 0x4e));
        m = _mm_add_epi32(m, _mm_shuffle_epi32(m, 0xb1));
        first = (first + (uint32_t)_mm_cvtsi128_si32(s)) % SG_ADLER_MOD;
        second = (start + (uint32_t)_mm_cvtsi128_si32(m)) % SG_ADLER_MOD;
    }
    return sg_adler32_end(first, second, p, n);
}
#endif
static int64_t sg_adler32_hw(uint32_t sums, const uint8_t* p, int64_t n) {
#if defined(SG_HW_ARM) && !defined(SG_NO_HARDWARE)
    if (n >= 32) return (int64_t)sg_adler32_runs(sums, p, n);
#elif defined(SG_HW_X86)
    if (n >= 32 && sg_hw_has(128)) return (int64_t)sg_adler32_runs(sums, p, n);
#endif
    (void)sums; (void)p; (void)n;
    return -1;
}

/* `blocks` blocks of 64 bytes taken into the state, or false where `std` does it itself. */
static bool sg_sha256_hw(uint32_t* state, const uint8_t* p, int64_t blocks) {
#if defined(SG_HW_ARM)
    if (sg_hw_has(4)) { sg_sha256_arm(state, p, blocks); return true; }
#elif defined(SG_HW_X86)
    if (sg_hw_has(4)) { sg_sha256_x86(state, p, blocks); return true; }
#endif
    (void)state; (void)p; (void)blocks; (void)sg_sha256_k;
    return false;
}

/* The hash of 32 bytes of the `n` bytes after those the words `start` stand for, `length` in all,
   or false where `std` does it itself. */
static bool sg_sha256_end_hw(const uint32_t* start, const uint8_t* p, int64_t n, uint64_t length, uint8_t* hash) {
#if defined(SG_HW_ARM)
    if (sg_hw_has(4)) { sg_sha256_arm_end(start, p, n, length, hash); return true; }
#elif defined(SG_HW_X86)
    if (sg_hw_has(4)) { sg_sha256_x86_end(start, p, n, length, hash); return true; }
#endif
    (void)start; (void)p; (void)n; (void)length; (void)hash;
    return false;
}

/* `blocks` blocks of 128 bytes taken into the state of a SHA-512 or a SHA-384, or false where `std`
   does it itself: an ARM processor without the instructions of ARMv8.2, and one of x86-64 without
   AVX2 or BMI2. */
static bool sg_sha512_hw(uint64_t* state, const uint8_t* p, int64_t blocks) {
#if defined(SG_HW_ARM)
    if (sg_hw_has(16)) { sg_sha512_arm(state, p, blocks); return true; }
#elif defined(SG_HW_X86)
    if (sg_hw_has(16)) { sg_sha512_x86(state, p, blocks); return true; }
#endif
    (void)state; (void)p; (void)blocks;
    return false;
}
