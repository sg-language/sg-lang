/* The vector of 256 bits that HACL*'s C of ChaCha20 and Poly1305 is written over, each operation of it held
   to what it means, written out here in plain C (choice 4424). The test `the_vectors_of_32_bytes_mean_the_same`
   of `src/hacl.rs` builds this file with the header a program has before it: on ARM64 `neon256.h`, which
   is `std`'s own and not proven, and on x86-64 HACL*'s `libintvector.h`, whose operations are the
   instructions of AVX2: what is written here is what the processor does there, so the two headers mean
   the same. It prints how many operations it held, each over 20,000 pairs of vectors. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef Lib_IntVector_Intrinsics_vec256 vec256;
#define OP(name) Lib_IntVector_Intrinsics_vec256_##name

/* A vector as its bytes, as four numbers of 64 bits and as eight of 32, the lowest first. */
typedef union { uint8_t bytes[32]; uint64_t of64[4]; uint32_t of32[8]; } plain;

static uint64_t state = 4424;

static uint64_t draw(void) {
    uint64_t z = (state += 0x9e3779b97f4a7c15);
    z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9;
    z = (z ^ (z >> 27)) * 0x94d049bb133111eb;
    return z ^ (z >> 31);
}

/* A vector whose numbers are random, or near an end of what 32 or 64 bits hold. */
static plain some(void) {
    static const uint64_t ends[8] = { 0, 1, ~0ull, 0x8000000000000000, 0x7fffffffffffffff, 0xffffffff, 0x100000000, 0x8000000080000000 };
    plain x;
    for (int i = 0; i < 4; i++) {
        uint64_t kind = draw() % 4;
        x.of64[i] = kind == 0 ? ends[draw() % 8] : kind == 1 ? draw() >> (draw() % 64) : draw();
    }
    return x;
}

static int held, wrong;
static plain x, y, given, meant;

static void hold(const char *name) {
    if (memcmp(&given, &meant, 32) != 0) {
        if (wrong++ < 20) {
            printf("wrong: %s\n", name);
        }
    }
    held++;
}

/* Runs an operation (its lines name `a` and `b`, the vectors of `x` and `y`), then holds what it gave to `meant`. */
#define HOLD(name, call, each) do { \
        vec256 a = OP(load64_le)(x.bytes), b = OP(load64_le)(y.bytes); \
        (void)a; (void)b; \
        OP(store32_le)(given.bytes, call); \
        each \
        hold(name); \
    } while (0)
#define EACH64(meaning) for (int i = 0; i < 4; i++) { meant.of64[i] = (meaning); }
#define EACH32(meaning) for (int i = 0; i < 8; i++) { meant.of32[i] = (meaning); }

/* The counts of bits and the places the C of the files gives, and the places it does not. */
#define LEFT(bits) HOLD("shift_left64 " #bits, OP(shift_left64)(a, bits), EACH64(x.of64[i] << bits));
#define RIGHT(bits) HOLD("shift_right64 " #bits, OP(shift_right64)(a, bits), EACH64(x.of64[i] >> bits));
#define TURN(bits) HOLD("rotate_left32 " #bits, OP(rotate_left32)(a, bits), EACH32(x.of32[i] << bits | x.of32[i] >> (32 - bits)));
#define DOWN(bits) HOLD("shift_right " #bits, OP(shift_right)(a, bits), \
        for (int i = 0; i < 32; i++) { meant.bytes[i] = i % 16 + bits / 8 < 16 ? x.bytes[i + bits / 8] : 0; });
#define OUT(at) HOLD("extract64 " #at, OP(load64)(OP(extract64)(a, at)), EACH64(x.of64[at]));
#define IN(at) HOLD("insert64 " #at, OP(insert64)(a, y.of64[0], at), EACH64(i == at ? y.of64[0] : x.of64[i]));

int main(void) {
    for (int round = 0; round < 20000; round++) {
        x = some();
        y = round % 8 == 0 ? x : some();
        held = 0;
        HOLD("load and store", a, meant = x;);
        HOLD("load32_le", OP(load32_le)(x.bytes), meant = x;);
        HOLD("zero", OP(zero), EACH64(0));
        HOLD("and", OP(and)(a, b), EACH64(x.of64[i] & y.of64[i]));
        HOLD("or", OP(or)(a, b), EACH64(x.of64[i] | y.of64[i]));
        HOLD("xor", OP(xor)(a, b), EACH64(x.of64[i] ^ y.of64[i]));
        HOLD("lognot", OP(lognot)(a), EACH64(~x.of64[i]));
        HOLD("add32", OP(add32)(a, b), EACH32(x.of32[i] + y.of32[i]));
        HOLD("add64", OP(add64)(a, b), EACH64(x.of64[i] + y.of64[i]));
        HOLD("sub64", OP(sub64)(a, b), EACH64(x.of64[i] - y.of64[i]));
        HOLD("mul64", OP(mul64)(a, b), EACH64((x.of64[i] & 0xffffffff) * (y.of64[i] & 0xffffffff)));
        HOLD("smul64", OP(smul64)(a, y.of64[1]), EACH64((x.of64[i] & 0xffffffff) * (y.of64[1] & 0xffffffff)));
        HOLD("eq64", OP(eq64)(a, b), EACH64(x.of64[i] == y.of64[i] ? ~0ull : 0));
        HOLD("gt64", OP(gt64)(a, b), EACH64((int64_t)x.of64[i] > (int64_t)y.of64[i] ? ~0ull : 0));
        HOLD("load32", OP(load32)(x.of32[0]), EACH32(x.of32[0]));
        HOLD("load64", OP(load64)(x.of64[0]), EACH64(x.of64[0]));
        HOLD("load32s", OP(load32s)(x.of32[0], x.of32[1], x.of32[2], x.of32[3], x.of32[4], x.of32[5], x.of32[6], x.of32[7]), meant = x;);
        /* Each half of 16 bytes is laced by itself. */
        HOLD("interleave_low32", OP(interleave_low32)(a, b), EACH32((i % 2 ? y : x).of32[i / 4 * 4 + i % 4 / 2]));
        HOLD("interleave_high32", OP(interleave_high32)(a, b), EACH32((i % 2 ? y : x).of32[i / 4 * 4 + 2 + i % 4 / 2]));
        HOLD("interleave_low64", OP(interleave_low64)(a, b), EACH64((i % 2 ? y : x).of64[i / 2 * 2]));
        HOLD("interleave_high64", OP(interleave_high64)(a, b), EACH64((i % 2 ? y : x).of64[i / 2 * 2 + 1]));
        HOLD("interleave_low128", OP(interleave_low128)(a, b), EACH64((i / 2 ? y : x).of64[i % 2]));
        HOLD("interleave_high128", OP(interleave_high128)(a, b), EACH64((i / 2 ? y : x).of64[2 + i % 2]));
        LEFT(2) LEFT(12)
        RIGHT(4) RIGHT(14) RIGHT(26) RIGHT(30) RIGHT(40) RIGHT(52)
        TURN(7) TURN(8) TURN(12) TURN(16)
        DOWN(48)
        OUT(0) OUT(1) OUT(2) OUT(3)
        IN(0) IN(1) IN(2) IN(3)
    }
    if (wrong > 0) {
        printf("%d wrong\n", wrong);
        return 1;
    }
    printf("%d operations held\n", held);
    return 0;
}
