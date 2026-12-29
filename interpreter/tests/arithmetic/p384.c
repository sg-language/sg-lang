/* The arithmetic of P-384 (`src/std/crypto/s2n/p384.c`), held to itself (choice 4433). The test
   `the_forms_of_p384_agree` of `src/s2n.rs` builds this file with that C before it, once for each form a
   processor may run: the machine code for one with the newer instructions, the machine code for one
   without them (`SG_NO_HARDWARE`), and fiat-crypto's C under the points of `std` (`SG_NO_ASSEMBLY`). It
   prints a sum of all that each function gave over the same numbers, which the forms have to agree on,
   and by itself holds what the three that multiply give to each other and to the curve. The first word
   of its command line is how many rounds. */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static uint64_t state;
static int wrong;

static uint64_t draw(void) {
    uint64_t z = (state += 0x9e3779b97f4a7c15);
    z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9;
    z = (z ^ (z >> 27)) * 0x94d049bb133111eb;
    return z ^ (z >> 31);
}

static void check(bool right, const char *what, int at) {
    if (!right) {
        printf("wrong: %s, %d\n", what, at);
        wrong++;
    }
}

/* FNV-1a over what the functions gave, a sum for each. */
typedef struct { const char *name; uint64_t sum; } sum;

static void put(sum *to, const uint8_t *bytes, int count) {
    for (int i = 0; i < count; i++) {
        to->sum = (to->sum ^ bytes[i]) * 0x100000001b3;
    }
}

static const uint64_t prime[6] = { 0x00000000ffffffff, 0xffffffff00000000, 0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff };
static const uint64_t order[6] = { 0xecec196accc52973, 0x581a0db248b0a77a, 0xc7634d81f4372ddf, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff };
static const uint64_t all[6] = { ~0ull, ~0ull, ~0ull, ~0ull, ~0ull, ~0ull };
static const uint8_t generator[96] = {
    0xaa, 0x87, 0xca, 0x22, 0xbe, 0x8b, 0x05, 0x37, 0x8e, 0xb1, 0xc7, 0x1e, 0xf3, 0x20, 0xad, 0x74, 0x6e, 0x1d, 0x3b, 0x62, 0x8b, 0xa7, 0x9b, 0x98,
    0x59, 0xf7, 0x41, 0xe0, 0x82, 0x54, 0x2a, 0x38, 0x55, 0x02, 0xf2, 0x5d, 0xbf, 0x55, 0x29, 0x6c, 0x3a, 0x54, 0x5e, 0x38, 0x72, 0x76, 0x0a, 0xb7,
    0x36, 0x17, 0xde, 0x4a, 0x96, 0x26, 0x2c, 0x6f, 0x5d, 0x9e, 0x98, 0xbf, 0x92, 0x92, 0xdc, 0x29, 0xf8, 0xf4, 0x1d, 0xbd, 0x28, 0x9a, 0x14, 0x7c,
    0xe9, 0xda, 0x31, 0x13, 0xb5, 0xf0, 0xb8, 0xc0, 0x0a, 0x60, 0xb1, 0xce, 0x1d, 0x7e, 0x81, 0x9d, 0x7a, 0x43, 0x1d, 0x7c, 0x90, 0xea, 0x0e, 0x5f,
};
/* b of the curve y^2 = x^3 - 3x + b. */
static const uint8_t coefficient[48] = {
    0xb3, 0x31, 0x2f, 0xa7, 0xe2, 0x3e, 0xe7, 0xe4, 0x98, 0x8e, 0x05, 0x6b, 0xe3, 0xf8, 0x2d, 0x19, 0x18, 0x1d, 0x9c, 0x6e, 0xfe, 0x81, 0x41, 0x12,
    0x03, 0x14, 0x08, 0x8f, 0x50, 0x13, 0x87, 0x5a, 0xc6, 0x56, 0x39, 0x8d, 0x8a, 0x2e, 0xd1, 0x9d, 0x2a, 0x85, 0xc8, 0xed, 0xd3, 0xec, 0x2a, 0xef,
};

static void to_bytes(uint8_t bytes[48], const uint64_t a[6]) {
    for (int i = 0; i < 48; i++) {
        bytes[47 - i] = (uint8_t)(a[i / 8] >> (8 * (i % 8)));
    }
}

static void to_words(uint64_t a[6], const uint8_t bytes[48]) {
    memset(a, 0, 6 * sizeof(uint64_t));
    for (int i = 0; i < 48; i++) {
        a[i / 8] |= (uint64_t)bytes[47 - i] << (8 * (i % 8));
    }
}

static bool below(const uint64_t a[6], const uint64_t b[6]) {
    for (int i = 5; i >= 0; i--) {
        if (a[i] != b[i]) {
            return a[i] < b[i];
        }
    }
    return false;
}

static bool nothing(const uint8_t *bytes, int count) {
    for (int i = 0; i < count; i++) {
        if (bytes[i] != 0) {
            return false;
        }
    }
    return true;
}

/* A number below `bound`, or of any six words where `bound` is null: one in four near an end of the
   range, near a power of two, or of words all zeros and all ones; the others random. */
static void number(uint8_t out[48], const uint64_t *bound) {
    const uint64_t *most = bound ? bound : all;
    uint64_t a[6];
    do {
        uint64_t kind = draw() % 16;
        for (int i = 0; i < 6; i++) {
            a[i] = kind == 0 ? 0 : kind == 1 ? most[i] : kind == 2 ? (draw() & 1 ? ~0ull : 0) : draw();
        }
        if (kind == 0) {
            a[0] = draw() % 40;
        } else if (kind == 1) {
            a[0] -= 1 + draw() % 40;
        } else if (kind == 3) {
            int bit = (int)(draw() % 384);
            for (int i = 0; i < 6; i++) {
                a[i] = i == bit / 64 ? 1ull << (bit % 64) : 0;
            }
        }
    } while (bound && !below(a, bound));
    to_bytes(out, a);
}

/* The point of x and y, as `p384.sg` makes one. */
static void point_of(uint64_t point[18], const uint8_t pair[96]) {
    static const uint8_t one[48] = { [47] = 1 };
    sg_p384_from_bytes(point, pair);
    sg_p384_from_bytes(point + 6, pair + 48);
    sg_p384_from_bytes(point + 12, one);
}

/* Whether x and y are on the curve: y^2 + 3x = x^3 + b. */
static bool on_the_curve(const uint8_t pair[96]) {
    uint64_t x[6], y[6], b[6], left[6], right[6], thrice[6];
    uint8_t one[48], other[48];
    sg_p384_from_bytes(x, pair);
    sg_p384_from_bytes(y, pair + 48);
    sg_p384_from_bytes(b, coefficient);
    sg_p384_mul(left, y, y);
    sg_p384_add(thrice, x, x);
    sg_p384_add(thrice, thrice, x);
    sg_p384_add(left, left, thrice);
    sg_p384_mul(right, x, x);
    sg_p384_mul(right, right, x);
    sg_p384_add(right, right, b);
    sg_p384_to_bytes(one, left);
    sg_p384_to_bytes(other, right);
    return memcmp(one, other, 48) == 0;
}

/* a b + c modulo the order, of numbers below it. */
static void combined(uint8_t out[48], const uint8_t a[48], const uint8_t b[48], const uint8_t c[48]) {
    uint64_t one[6], other[6], product[6], more[6], total[6];
    sg_p384_scalar_from_bytes(one, a);
    sg_p384_scalar_from_bytes(other, b);
    sg_p384_scalar_from_bytes(more, c);
    sg_p384_scalar_mul(product, one, other);
    sg_p384_scalar_add(total, product, more);
    sg_p384_scalar_to_bytes(out, total);
}

/* `number` modulo the order, of any six words: the order is taken away once, 2^384 being below
   twice it. */
static void reduced(uint8_t out[48], const uint8_t number[48]) {
    uint64_t a[6];
    to_words(a, number);
    if (!below(a, order)) {
        uint64_t borrow = 0;
        for (int i = 0; i < 6; i++) {
            uint64_t taken = a[i] - order[i] - borrow;
            borrow = a[i] < order[i] || (a[i] == order[i] && borrow) ? 1 : 0;
            a[i] = taken;
        }
    }
    to_bytes(out, a);
}

int main(int count, char **words) {
    long rounds = count > 1 ? strtol(words[1], NULL, 10) : 100;
    sum sums[5] = { { "the field", 0xcbf29ce484222325 }, { "the scalars", 0xcbf29ce484222325 }, { "of the generator", 0xcbf29ce484222325 }, { "of a point", 0xcbf29ce484222325 }, { "of both", 0xcbf29ce484222325 } };
    static const uint8_t zero[48] = { 0 }, one[48] = { [47] = 1 };
    state = 384;
    check(on_the_curve(generator), "the generator", 0);
    for (long i = 0; i < rounds; i++) {
        uint8_t a[48], b[48], k[48], l[48], m[48], any[48], bytes[48], pair[96], other[96], wanted[96];
        uint64_t fa[6], fb[6], out[6], back[6], point[18], result[18];

        /* The field. */
        number(a, prime);
        number(b, prime);
        sg_p384_from_bytes(fa, a);
        sg_p384_from_bytes(fb, b);
        sg_p384_to_bytes(bytes, fa);
        check(memcmp(bytes, a, 48) == 0, "a number of the field and back", (int)i);
        sg_p384_mul(out, fa, fb);
        sg_p384_to_bytes(bytes, out);
        put(&sums[0], bytes, 48);
        sg_p384_add(out, fa, fb);
        sg_p384_to_bytes(bytes, out);
        put(&sums[0], bytes, 48);

        /* The scalars. */
        number(a, order);
        number(b, order);
        sg_p384_scalar_from_bytes(fa, a);
        sg_p384_scalar_from_bytes(fb, b);
        sg_p384_scalar_to_bytes(bytes, fa);
        check(memcmp(bytes, a, 48) == 0, "a scalar and back", (int)i);
        sg_p384_scalar_mul(out, fa, fb);
        sg_p384_scalar_to_bytes(bytes, out);
        put(&sums[1], bytes, 48);
        sg_p384_scalar_add(out, fa, fb);
        sg_p384_scalar_to_bytes(bytes, out);
        put(&sums[1], bytes, 48);
        if (!nothing(a, 48)) {
            sg_p384_scalar_invert(out, fa);
            sg_p384_scalar_to_bytes(bytes, out);
            put(&sums[1], bytes, 48);
            sg_p384_scalar_mul(back, out, fa);
            sg_p384_scalar_to_bytes(bytes, back);
            check(memcmp(bytes, one, 48) == 0, "a scalar by its inverse", (int)i);
        }

        /* [k]G, for a k below the order and for one of any six words. */
        number(k, order);
        number(any, NULL);
        sg_p384_multiply_generator(pair, k);
        put(&sums[2], pair, 96);
        check(nothing(k, 48) ? nothing(pair, 96) : on_the_curve(pair) && !nothing(pair, 96), "a multiple of the generator", (int)i);
        sg_p384_multiply_generator(other, any);
        put(&sums[2], other, 96);
        reduced(bytes, any);
        sg_p384_multiply_generator(wanted, bytes);
        check(memcmp(other, wanted, 96) == 0, "the generator by a scalar above the order", (int)i);

        /* [l]P for P = [m]G, which is [l m]G; P is G where m is zero. */
        number(m, order);
        number(l, i % 4 == 0 ? NULL : order);
        if (nothing(m, 48)) {
            memcpy(m, one, 48);
        }
        sg_p384_multiply_generator(pair, m);
        point_of(point, pair);
        sg_p384_multiply(result, point, l);
        sg_p384_affine(other, result);
        put(&sums[3], other, 96);
        reduced(bytes, l);
        combined(bytes, bytes, m, zero);
        sg_p384_multiply_generator(wanted, bytes);
        check(memcmp(other, wanted, 96) == 0, "a multiple of a point", (int)i);
        check(nothing(wanted, 96) == ((result[12] | result[13] | result[14] | result[15] | result[16] | result[17]) == 0), "the Z of the point at infinity", (int)i);

        /* [l]P + [k]G, which is [l m + k]G: as the numbers come, an l of any six words among them, then
           where the two are one point, where they are a point and its negative, and where one of them or
           both are at infinity. */
        for (int j = 0; j < 7; j++) {
            uint8_t first[48], second[48];
            const uint8_t *given = j == 0 ? l : first;
            reduced(first, l);
            memcpy(second, k, 48);
            if (j == 1) {
                combined(second, first, m, zero);
            } else if (j == 2) {
                uint64_t product[6], negative[6], borrow = 0;
                combined(bytes, first, m, zero);
                to_words(product, bytes);
                for (int w = 0; w < 6; w++) {
                    uint64_t taken = order[w] - product[w] - borrow;
                    borrow = order[w] < product[w] || (order[w] == product[w] && borrow) ? 1 : 0;
                    negative[w] = taken;
                }
                to_bytes(second, negative);
                reduced(second, second);
            } else if (j == 3) {
                memcpy(first, zero, 48);
            } else if (j == 4) {
                memcpy(second, zero, 48);
            } else if (j == 5) {
                memcpy(first, zero, 48);
                memcpy(second, zero, 48);
            } else if (j == 6) {
                memcpy(first, one, 48);
                memcpy(second, m, 48);
            }
            sg_p384_multiply_both(result, point, given, second);
            sg_p384_affine(other, result);
            put(&sums[4], other, 96);
            combined(bytes, first, m, second);
            sg_p384_multiply_generator(wanted, bytes);
            check(memcmp(other, wanted, 96) == 0, "a sum of two multiples", (int)(10 * i + j));
            check(nothing(wanted, 96) == ((result[12] | result[13] | result[14] | result[15] | result[16] | result[17]) == 0), "the Z of a sum at infinity", (int)(10 * i + j));
            if (j == 2) {
                check(nothing(other, 96), "a point and its negative", (int)i);
            }
        }
    }
    for (size_t i = 0; i < sizeof sums / sizeof *sums; i++) {
        printf("%s: %016llx\n", sums[i].name, (unsigned long long)sums[i].sum);
    }
    return wrong ? 1 : 0;
}
