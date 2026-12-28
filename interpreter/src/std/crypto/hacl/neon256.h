/* The vector of 256 bits that HACL*'s C asks for, on ARM64 (choice 4424). HACL* gives it on x86-64
   alone, in `libintvector.h`, as a register of AVX2; here it is two registers of NEON, the lower 16
   bytes in `low`. Each operation gives what the instruction of AVX2 that HACL* names there gives,
   which is what its proofs take each to do: the proofs are HACL*'s, and this file is not proven. A
   test holds every operation to that meaning written out in plain C (`tests/arithmetic/vec256.c`).
   Only what the files of ChaCha20 and Poly1305 use is here. */
#ifndef SG_HACL_NEON256_H
#define SG_HACL_NEON256_H
#include <arm_neon.h>
#include <stdint.h>

typedef struct {
    uint32x4_t low, high;
} Lib_IntVector_Intrinsics_vec256;

#define SG_VEC256 static inline __attribute__((always_inline, unused)) Lib_IntVector_Intrinsics_vec256
/* A register as four numbers of 32 bits, as it is held, and as two of 64. */
#define SG_VEC256_64(x) vreinterpretq_u64_u32(x)
#define SG_VEC256_32(x) vreinterpretq_u32_u64(x)

/* An operation that does the same to each half: on numbers of 32 bits, and on numbers of 64. */
#define SG_VEC256_EACH32(name, each) \
    SG_VEC256 Lib_IntVector_Intrinsics_vec256_##name(Lib_IntVector_Intrinsics_vec256 x, Lib_IntVector_Intrinsics_vec256 y) { \
        return (Lib_IntVector_Intrinsics_vec256){each(x.low, y.low), each(x.high, y.high)}; \
    }
#define SG_VEC256_EACH64(name, each) \
    SG_VEC256 Lib_IntVector_Intrinsics_vec256_##name(Lib_IntVector_Intrinsics_vec256 x, Lib_IntVector_Intrinsics_vec256 y) { \
        return (Lib_IntVector_Intrinsics_vec256){SG_VEC256_32(each(SG_VEC256_64(x.low), SG_VEC256_64(y.low))), SG_VEC256_32(each(SG_VEC256_64(x.high), SG_VEC256_64(y.high)))}; \
    }
SG_VEC256_EACH32(and, vandq_u32)
SG_VEC256_EACH32(or, vorrq_u32)
SG_VEC256_EACH32(xor, veorq_u32)
SG_VEC256_EACH32(add32, vaddq_u32)
SG_VEC256_EACH64(add64, vaddq_u64)
SG_VEC256_EACH64(sub64, vsubq_u64)
SG_VEC256_EACH64(eq64, vceqq_u64)
/* AVX2 compares numbers with a sign. */
#define SG_VEC256_ABOVE(x, y) vcgtq_s64(vreinterpretq_s64_u64(x), vreinterpretq_s64_u64(y))
SG_VEC256_EACH64(gt64, SG_VEC256_ABOVE)
/* The instructions of AVX2 that lace two vectors together do so in each half alone. */
SG_VEC256_EACH32(interleave_low32, vzip1q_u32)
SG_VEC256_EACH32(interleave_high32, vzip2q_u32)
SG_VEC256_EACH64(interleave_low64, vzip1q_u64)
SG_VEC256_EACH64(interleave_high64, vzip2q_u64)
#undef SG_VEC256_EACH32
#undef SG_VEC256_EACH64

SG_VEC256 Lib_IntVector_Intrinsics_vec256_interleave_low128(Lib_IntVector_Intrinsics_vec256 x, Lib_IntVector_Intrinsics_vec256 y) {
    return (Lib_IntVector_Intrinsics_vec256){x.low, y.low};
}
SG_VEC256 Lib_IntVector_Intrinsics_vec256_interleave_high128(Lib_IntVector_Intrinsics_vec256 x, Lib_IntVector_Intrinsics_vec256 y) {
    return (Lib_IntVector_Intrinsics_vec256){x.high, y.high};
}
SG_VEC256 Lib_IntVector_Intrinsics_vec256_lognot(Lib_IntVector_Intrinsics_vec256 x) {
    return (Lib_IntVector_Intrinsics_vec256){vmvnq_u32(x.low), vmvnq_u32(x.high)};
}
/* The product of the lower 32 bits of each two numbers of 64: those of both halves are brought
   into one register, which each of the two products then reads half of. */
SG_VEC256 Lib_IntVector_Intrinsics_vec256_mul64(Lib_IntVector_Intrinsics_vec256 x, Lib_IntVector_Intrinsics_vec256 y) {
    uint32x4_t of_x = vuzp1q_u32(x.low, x.high), of_y = vuzp1q_u32(y.low, y.high);
    return (Lib_IntVector_Intrinsics_vec256){SG_VEC256_32(vmull_u32(vget_low_u32(of_x), vget_low_u32(of_y))), SG_VEC256_32(vmull_high_u32(of_x, of_y))};
}

SG_VEC256 Lib_IntVector_Intrinsics_vec256_load32(uint32_t x) {
    return (Lib_IntVector_Intrinsics_vec256){vdupq_n_u32(x), vdupq_n_u32(x)};
}
SG_VEC256 Lib_IntVector_Intrinsics_vec256_load64(uint64_t x) {
    return (Lib_IntVector_Intrinsics_vec256){SG_VEC256_32(vdupq_n_u64(x)), SG_VEC256_32(vdupq_n_u64(x))};
}
SG_VEC256 Lib_IntVector_Intrinsics_vec256_load32s(uint32_t x0, uint32_t x1, uint32_t x2, uint32_t x3, uint32_t x4, uint32_t x5, uint32_t x6, uint32_t x7) {
    uint32_t low[4] = {x0, x1, x2, x3}, high[4] = {x4, x5, x6, x7};
    return (Lib_IntVector_Intrinsics_vec256){vld1q_u32(low), vld1q_u32(high)};
}
SG_VEC256 Lib_IntVector_Intrinsics_vec256_smul64(Lib_IntVector_Intrinsics_vec256 x, uint64_t y) {
    return Lib_IntVector_Intrinsics_vec256_mul64(x, Lib_IntVector_Intrinsics_vec256_load64(y));
}
#define Lib_IntVector_Intrinsics_vec256_zero (Lib_IntVector_Intrinsics_vec256_load32(0U))

/* The numbers of a register lie in memory as the processor has them, the lowest byte first. */
SG_VEC256 Lib_IntVector_Intrinsics_vec256_load32_le(const uint8_t *from) {
    return (Lib_IntVector_Intrinsics_vec256){vreinterpretq_u32_u8(vld1q_u8(from)), vreinterpretq_u32_u8(vld1q_u8(from + 16))};
}
#define Lib_IntVector_Intrinsics_vec256_load64_le(from) Lib_IntVector_Intrinsics_vec256_load32_le(from)
static inline __attribute__((always_inline, unused)) void Lib_IntVector_Intrinsics_vec256_store32_le(uint8_t *to, Lib_IntVector_Intrinsics_vec256 x) {
    vst1q_u8(to, vreinterpretq_u8_u32(x.low));
    vst1q_u8(to + 16, vreinterpretq_u8_u32(x.high));
}

/* What takes a count of bits, or a place, takes a number written in the C, as the instructions of
   both processors do, so these are macros. */
#define SG_VEC256_WITH(x, low_half, high_half) \
    __extension__({ Lib_IntVector_Intrinsics_vec256 given_ = (x); (Lib_IntVector_Intrinsics_vec256){low_half, high_half}; })
#define Lib_IntVector_Intrinsics_vec256_shift_left64(x, bits) \
    SG_VEC256_WITH(x, SG_VEC256_32(vshlq_n_u64(SG_VEC256_64(given_.low), bits)), SG_VEC256_32(vshlq_n_u64(SG_VEC256_64(given_.high), bits)))
#define Lib_IntVector_Intrinsics_vec256_shift_right64(x, bits) \
    SG_VEC256_WITH(x, SG_VEC256_32(vshrq_n_u64(SG_VEC256_64(given_.low), bits)), SG_VEC256_32(vshrq_n_u64(SG_VEC256_64(given_.high), bits)))
/* Each half moved down by whole bytes, zeros in from above. */
#define SG_VEC256_DOWN(half, bits) vreinterpretq_u32_u8(vextq_u8(vreinterpretq_u8_u32(half), vdupq_n_u8(0), (bits) / 8))
#define Lib_IntVector_Intrinsics_vec256_shift_right(x, bits) SG_VEC256_WITH(x, SG_VEC256_DOWN(given_.low, bits), SG_VEC256_DOWN(given_.high, bits))
/* Each number of 32 bits turned to the left: by 16 and by 8 its bytes change places in one
   instruction, and by any other count two do it. */
static const uint8_t sg_vec256_turned_by_8[16] = {3, 0, 1, 2, 7, 4, 5, 6, 11, 8, 9, 10, 15, 12, 13, 14};
#define SG_VEC256_TURNED(half, bits) \
    ((bits) == 16 ? vreinterpretq_u32_u16(vrev32q_u16(vreinterpretq_u16_u32(half))) : \
     (bits) == 8 ? vreinterpretq_u32_u8(vqtbl1q_u8(vreinterpretq_u8_u32(half), vld1q_u8(sg_vec256_turned_by_8))) : \
     vsriq_n_u32(vshlq_n_u32(half, bits), half, 32 - (bits)))
#define Lib_IntVector_Intrinsics_vec256_rotate_left32(x, bits) SG_VEC256_WITH(x, SG_VEC256_TURNED(given_.low, bits), SG_VEC256_TURNED(given_.high, bits))
#define Lib_IntVector_Intrinsics_vec256_extract64(x, at) \
    __extension__({ Lib_IntVector_Intrinsics_vec256 given_ = (x); (uint64_t)((at) < 2 ? vgetq_lane_u64(SG_VEC256_64(given_.low), (at) & 1) : vgetq_lane_u64(SG_VEC256_64(given_.high), (at) & 1)); })
#define Lib_IntVector_Intrinsics_vec256_insert64(x, number, at) \
    SG_VEC256_WITH(x, (at) < 2 ? SG_VEC256_32(vsetq_lane_u64(number, SG_VEC256_64(given_.low), (at) & 1)) : given_.low, \
                      (at) < 2 ? given_.high : SG_VEC256_32(vsetq_lane_u64(number, SG_VEC256_64(given_.high), (at) & 1)))
#endif
