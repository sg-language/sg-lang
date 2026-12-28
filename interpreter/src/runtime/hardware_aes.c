/* AES-GCM by the processor's own instructions on ARM64 (choice 3333): the round keys of a key,
   blocks in counter mode, and the blocks of a GHASH. `std` writes the rest of AES-GCM over these
   three, and over its own code where they answer false; the whole blocks of a text go through the
   machine code of s2n-bignum (choice 4422), so these see a key made, a block alone and the end of
   a text. Nothing here is proven, as that and HACL*'s assembly for x86-64 are: it is held to the vectors
   of NIST and of Wycheproof, and to the answers of the proven code on the same input. The
   instructions take the same time whatever they are given, and nothing here branches on, or reads
   memory by, a byte of a key or of a text. */
#if defined(SG_HW_ARM)
#if defined(__clang__)
#define SG_HW_AES __attribute__((target("aes")))
#else
#define SG_HW_AES __attribute__((target("+crypto")))
#endif

/* The four bytes of a word through the S-box. `AESE` adds a key (none here), moves the rows and
   takes each byte through the S-box: with the four columns alike, moving the rows changes
   nothing. */
SG_HW_AES static inline uint32_t sg_aes_sub_word(uint32_t word) {
    uint8x16_t block = vaeseq_u8(vreinterpretq_u8_u32(vdupq_n_u32(word)), vdupq_n_u8(0));
    return vgetq_lane_u32(vreinterpretq_u32_u8(block), 0);
}

/* The round keys of a key of 16 or 32 bytes (FIPS 197, section 5.2), written where they are
   kept: no word of them lies anywhere else. A word is its four bytes, the first the lowest. */
SG_HW_AES static void sg_aes_key_arm(const uint8_t* key, int64_t n, uint8_t* rounds) {
    static const uint8_t rcon[10] = {0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1B, 0x36};
    int in_key = (int)(n / 4);
    int words = n == 16 ? 44 : 60;
    memcpy(rounds, key, (size_t)n);
    for (int i = in_key; i < words; i++) {
        uint32_t before, back;
        memcpy(&before, rounds + 4 * (i - 1), 4);
        memcpy(&back, rounds + 4 * (i - in_key), 4);
        if (i % in_key == 0) {
            before = sg_aes_sub_word((before >> 8) | (before << 24)) ^ rcon[i / in_key - 1];
        } else if (in_key > 6 && i % in_key == 4) {
            before = sg_aes_sub_word(before);
        }
        before ^= back;
        memcpy(rounds + 4 * i, &before, 4);
    }
}

/* One block through the cipher, with `count` rounds (10 or 14) after the first key. `AESE` adds
   a key, moves the rows and takes the S-box; `AESMC` mixes the columns. */
SG_HW_AES static inline uint8x16_t sg_aes_block_arm(const uint8_t* rounds, int count, uint8x16_t block) {
    for (int r = 0; r < count - 1; r++) {
        block = vaesmcq_u8(vaeseq_u8(block, vld1q_u8(rounds + 16 * r)));
    }
    block = vaeseq_u8(block, vld1q_u8(rounds + 16 * (count - 1)));
    return veorq_u8(block, vld1q_u8(rounds + 16 * count));
}

/* The counter block: twelve bytes that stay and a count of 32 bits, its highest byte first. */
SG_HW_AES static inline uint8x16_t sg_aes_counted(uint8x16_t block, uint32_t count) {
    return vreinterpretq_u8_u32(vsetq_lane_u32(__builtin_bswap32(count), vreinterpretq_u32_u8(block), 3));
}

/* `n` bytes of `in` to `out`, each block of 16 added to the cipher of the counter block, whose
   count goes up by one a block (a part of a block at the end takes one too); four blocks go
   through the rounds together. */
SG_HW_AES static void sg_aes_ctr_arm(const uint8_t* rounds, int count, uint8_t* counter, const uint8_t* in, uint8_t* out, int64_t n) {
    uint8x16_t start = vld1q_u8(counter);
    uint32_t at = __builtin_bswap32(vgetq_lane_u32(vreinterpretq_u32_u8(start), 3));
    while (n >= 64) {
        uint8x16_t b0 = sg_aes_counted(start, at), b1 = sg_aes_counted(start, at + 1);
        uint8x16_t b2 = sg_aes_counted(start, at + 2), b3 = sg_aes_counted(start, at + 3);
        for (int r = 0; r < count - 1; r++) {
            uint8x16_t key = vld1q_u8(rounds + 16 * r);
            b0 = vaesmcq_u8(vaeseq_u8(b0, key));
            b1 = vaesmcq_u8(vaeseq_u8(b1, key));
            b2 = vaesmcq_u8(vaeseq_u8(b2, key));
            b3 = vaesmcq_u8(vaeseq_u8(b3, key));
        }
        uint8x16_t key = vld1q_u8(rounds + 16 * (count - 1));
        uint8x16_t last = vld1q_u8(rounds + 16 * count);
        vst1q_u8(out, veorq_u8(vld1q_u8(in), veorq_u8(vaeseq_u8(b0, key), last)));
        vst1q_u8(out + 16, veorq_u8(vld1q_u8(in + 16), veorq_u8(vaeseq_u8(b1, key), last)));
        vst1q_u8(out + 32, veorq_u8(vld1q_u8(in + 32), veorq_u8(vaeseq_u8(b2, key), last)));
        vst1q_u8(out + 48, veorq_u8(vld1q_u8(in + 48), veorq_u8(vaeseq_u8(b3, key), last)));
        in += 64;
        out += 64;
        n -= 64;
        at += 4;
    }
    while (n >= 16) {
        vst1q_u8(out, veorq_u8(vld1q_u8(in), sg_aes_block_arm(rounds, count, sg_aes_counted(start, at))));
        in += 16;
        out += 16;
        n -= 16;
        at += 1;
    }
    if (n > 0) {
        uint8_t part[16] = {0};
        memcpy(part, in, (size_t)n);
        vst1q_u8(part, veorq_u8(vld1q_u8(part), sg_aes_block_arm(rounds, count, sg_aes_counted(start, at))));
        memcpy(out, part, (size_t)n);
        at += 1;
    }
    vst1q_u8(counter, sg_aes_counted(start, at));
}

static inline uint64_t sg_aes_be64(const uint8_t* p) {
    uint64_t v;
    memcpy(&v, p, 8);
    return __builtin_bswap64(v);
}

/* Each block of 16 bytes of `p` taken into `y`: `y` plus the block, times `h`, in the field of
   GCM (NIST SP 800-38D, section 6.4). The three products without carries are `PMULL`'s; the rest
   is the arithmetic `std` does itself where there is no such instruction: the 255 bits of the
   product moved up by one (the field counts its bits from the other end), then taken modulo
   x^128 + x^7 + x^2 + x + 1. */
SG_HW_AES static void sg_ghash_arm(const uint8_t* h, uint8_t* y, const uint8_t* p, int64_t blocks) {
    uint64_t h1 = sg_aes_be64(h), h0 = sg_aes_be64(h + 8), h2 = h0 ^ h1;
    uint64_t y1 = sg_aes_be64(y), y0 = sg_aes_be64(y + 8);
    for (; blocks > 0; blocks--, p += 16) {
        y1 ^= sg_aes_be64(p);
        y0 ^= sg_aes_be64(p + 8);
        uint64x2_t low = vreinterpretq_u64_p128(vmull_p64((poly64_t)y0, (poly64_t)h0));
        uint64x2_t high = vreinterpretq_u64_p128(vmull_p64((poly64_t)y1, (poly64_t)h1));
        uint64x2_t both = vreinterpretq_u64_p128(vmull_p64((poly64_t)(y0 ^ y1), (poly64_t)h2));
        uint64_t z0 = vgetq_lane_u64(low, 0), z0h = vgetq_lane_u64(low, 1);
        uint64_t z1 = vgetq_lane_u64(high, 0), z1h = vgetq_lane_u64(high, 1);
        uint64_t z2 = vgetq_lane_u64(both, 0) ^ z0 ^ z1, z2h = vgetq_lane_u64(both, 1) ^ z0h ^ z1h;
        uint64_t v0 = z0, v1 = z0h ^ z2, v2 = z1 ^ z2h, v3 = z1h;
        v3 = (v3 << 1) | (v2 >> 63);
        v2 = (v2 << 1) | (v1 >> 63);
        v1 = (v1 << 1) | (v0 >> 63);
        v0 = v0 << 1;
        v2 ^= v0 ^ (v0 >> 1) ^ (v0 >> 2) ^ (v0 >> 7);
        v1 ^= (v0 << 63) ^ (v0 << 62) ^ (v0 << 57);
        v3 ^= v1 ^ (v1 >> 1) ^ (v1 >> 2) ^ (v1 >> 7);
        v2 ^= (v1 << 63) ^ (v1 << 62) ^ (v1 << 57);
        y0 = v2;
        y1 = v3;
    }
    y1 = __builtin_bswap64(y1);
    y0 = __builtin_bswap64(y0);
    memcpy(y, &y1, 8);
    memcpy(y + 8, &y0, 8);
}
#endif

/* Whether AES-GCM runs by the processor's own instructions (choice 4049): these on ARM64, those of
   the proven code on x86-64. */
static bool sg_aes_hw(void) {
#if defined(SG_HW_ARM)
    return sg_hw_has(32) && sg_hw_has(8);
#elif defined(SG_HW_X86)
    return sg_hw_has(64) != 0;
#else
    return false;
#endif
}

/* The round keys of a key of AES of 16 or 32 bytes into `rounds`, 16 bytes for each of its 11 or
   15, or false where `std` works them out itself: a processor without the instructions, x86-64
   (where the proven code has its own), and a place of another length. */
static bool sg_aes_key_hw(const uint8_t* key, int64_t n, uint8_t* rounds, int64_t room) {
#if defined(SG_HW_ARM)
    if ((n == 16 || n == 32) && room == (n == 16 ? 176 : 240) && sg_hw_has(32) && sg_hw_has(8)) {
        sg_aes_key_arm(key, n, rounds);
        return true;
    }
#endif
    (void)key; (void)n; (void)rounds; (void)room;
    return false;
}

/* `n` bytes in counter mode under round keys (176 or 240 bytes of them) from `in` to `out`, the
   count in the last four bytes of the 16 of `counter` left where the next block takes it, or
   false where `std` does it itself. */
static bool sg_aes_ctr_hw(const uint8_t* rounds, int64_t room, uint8_t* counter, int64_t counter_n, const uint8_t* in, int64_t n, uint8_t* out, int64_t out_n) {
#if defined(SG_HW_ARM)
    if ((room == 176 || room == 240) && counter_n == 16 && out_n == n && sg_hw_has(32) && sg_hw_has(8)) {
        sg_aes_ctr_arm(rounds, room == 176 ? 10 : 14, counter, in, out, n);
        return true;
    }
#endif
    (void)rounds; (void)room; (void)counter; (void)counter_n; (void)in; (void)n; (void)out; (void)out_n;
    return false;
}

/* The whole blocks of 16 bytes of `p` taken into the 16 bytes of `y` under the 16 of `h`, or
   false where `std` does it itself. */
static bool sg_ghash_hw(const uint8_t* h, int64_t h_n, uint8_t* y, int64_t y_n, const uint8_t* p, int64_t n) {
#if defined(SG_HW_ARM)
    if (h_n == 16 && y_n == 16 && n % 16 == 0 && sg_hw_has(32) && sg_hw_has(8)) {
        sg_ghash_arm(h, y, p, n / 16);
        return true;
    }
#endif
    (void)h; (void)h_n; (void)y; (void)y_n; (void)p; (void)n;
    return false;
}
