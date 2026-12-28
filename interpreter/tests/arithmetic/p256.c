/* The arithmetic of P-256 (`src/std/crypto/s2n/p256.c`), held to itself (choice 4420). The test
   `the_forms_of_p256_agree` of `src/s2n.rs` builds this file with that C before it, once for each form a
   processor may run: the machine code for one with the newer instructions, the machine code for one
   without them (`SG_NO_HARDWARE`), and HACL*'s C (`SG_NO_ASSEMBLY`). It prints a sum of all that
   each function gave over the same numbers, which the forms have to agree on, and by itself holds the
   tables to points it adds up without them. The first word of its command line is how many rounds. */

#include <stdio.h>
#include <stdlib.h>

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

static const uint64_t prime[4] = { 0xffffffffffffffff, 0x00000000ffffffff, 0x0000000000000000, 0xffffffff00000001 };
static const uint64_t order[4] = { 0xf3b9cac2fc632551, 0xbce6faada7179e84, 0xffffffffffffffff, 0xffffffff00000000 };
static const uint8_t generator[64] = {
    0x6b, 0x17, 0xd1, 0xf2, 0xe1, 0x2c, 0x42, 0x47, 0xf8, 0xbc, 0xe6, 0xe5, 0x63, 0xa4, 0x40, 0xf2, 0x77, 0x03, 0x7d, 0x81, 0x2d, 0xeb, 0x33, 0xa0, 0xf4, 0xa1, 0x39, 0x45, 0xd8, 0x98, 0xc2, 0x96,
    0x4f, 0xe3, 0x42, 0xe2, 0xfe, 0x1a, 0x7f, 0x9b, 0x8e, 0xe7, 0xeb, 0x4a, 0x7c, 0x0f, 0x9e, 0x16, 0x2b, 0xce, 0x33, 0x57, 0x6b, 0x31, 0x5e, 0xce, 0xcb, 0xb6, 0x40, 0x68, 0x37, 0xbf, 0x51, 0xf5,
};

static bool below(const uint64_t a[4], const uint64_t b[4]) {
    for (int i = 3; i >= 0; i--) {
        if (a[i] != b[i]) {
            return a[i] < b[i];
        }
    }
    return false;
}

/* A number below `bound`: one in four near an end of the range, near a power of two, or of words all
   zeros and all ones; the others random. */
static void number(uint8_t out[32], const uint64_t bound[4]) {
    uint64_t a[4];
    do {
        uint64_t kind = draw() % 16;
        for (int i = 0; i < 4; i++) {
            a[i] = kind == 0 ? 0 : kind == 1 ? bound[i] : kind == 2 ? (draw() & 1 ? ~0ull : 0) : draw();
        }
        if (kind == 0) {
            a[0] = draw() % 40;
        } else if (kind == 1) {
            a[0] -= 1 + draw() % 40;
        } else if (kind == 3) {
            int bit = (int)(draw() % 256);
            for (int i = 0; i < 4; i++) {
                a[i] = i == bit / 64 ? 1ull << (bit % 64) : 0;
            }
        }
    } while (!below(a, bound));
    sg_p256_bytes(out, a);
}

static bool nothing(const uint8_t *bytes, int count) {
    uint8_t any = 0;
    for (int i = 0; i < count; i++) {
        any |= bytes[i];
    }
    return any == 0;
}

/* The point of x and y, and infinity for zeros. */
static void point_of(uint64_t out[12], const uint8_t pair[64]) {
    static const uint8_t one[32] = { [31] = 1 };
    memset(out, 0, 12 * sizeof(uint64_t));
    if (nothing(pair, 64)) {
        sg_p256_from_bytes(out + 4, one);
        return;
    }
    sg_p256_from_bytes(out, pair);
    sg_p256_from_bytes(out + 4, pair + 32);
    sg_p256_from_bytes(out + 8, one);
}

static bool alike(const uint64_t a[12], const uint64_t b[12]) {
    uint8_t of_a[64], of_b[64];
    sg_p256_affine(of_a, a);
    sg_p256_affine(of_b, b);
    return memcmp(of_a, of_b, 64) == 0;
}

/* The tables, each point of them held to the sum it stands for. */
static void tables(void) {
    uint64_t base[12], twice[12], point[12], entry[12];
    uint8_t pair[64];
    point_of(point, generator);
    memcpy(twice, point, sizeof point);
    sg_p256_double(twice);
    for (int i = 0; i < 64; i++) {
        sg_p256_to_bytes(pair, sg_p256_odd_multiples + 8 * i);
        sg_p256_to_bytes(pair + 32, sg_p256_odd_multiples + 8 * i + 4);
        point_of(entry, pair);
        check(alike(entry, point), "an odd multiple of the table", 2 * i + 1);
        sg_p256_sum(point, twice);
    }
#if SG_P256_MACHINE_CODE
    int places = 256 / SG_P256_BITS + 1, row = 1 << (SG_P256_BITS - 1);
    check(places * row * 8 == (int)(sizeof sg_p256_multiples / sizeof *sg_p256_multiples), "the length of the table", 0);
    point_of(base, generator);
    for (int i = 0; i < places; i++) {
        memset(point, 0, sizeof point);
        memcpy(point + 4, base + 4, 4 * sizeof *point);
        for (int j = 0; j < row; j++) {
            sg_p256_sum(point, base);
            const uint64_t *at = sg_p256_multiples + 8 * (i * row + j);
            sg_p256_to_bytes(pair, at);
            sg_p256_to_bytes(pair + 32, at + 4);
            point_of(entry, pair);
            check(alike(entry, point), "a multiple of the table", i * row + j);
        }
        for (int j = 0; j < SG_P256_BITS; j++) {
            sg_p256_double(base);
        }
    }
#else
    (void)base;
#endif
}

int main(int count, char **words) {
    long rounds = count > 1 ? atol(words[1]) : 200;
    state = count > 2 ? strtoull(words[2], NULL, 10) : 1;
    sum sums[] = { { "the field", 0 }, { "the scalars", 0 }, { "multiples of the generator", 0 }, { "multiples of a point", 0 }, { "sums of points", 0 }, { "sums with the generator", 0 }, { "an x that is asked for", 0 } };
    tables();
    for (long i = 0; i < rounds; i++) {
        uint8_t a[32], b[32], k[32], m[32], out[32], pair[64], other[64];
        uint64_t x[4], y[4], z[4];
        number(a, prime);
        number(b, prime);
        sg_p256_from_bytes(x, a);
        sg_p256_from_bytes(y, b);
        sg_p256_to_bytes(out, x);
        check(memcmp(out, a, 32) == 0, "an element read and written", (int)i);
        sg_p256_mul(z, x, y);
        sg_p256_to_bytes(out, z);
        put(&sums[0], out, 32);
        sg_p256_add(z, x, y);
        sg_p256_to_bytes(out, z);
        put(&sums[0], out, 32);
        sg_p256_sub(z, x, y);
        sg_p256_to_bytes(out, z);
        put(&sums[0], out, 32);
        /* What is given may lie where what is read does. */
        sg_p256_mul(x, x, x);
        sg_p256_add(x, x, x);
        sg_p256_sub(x, y, x);
        sg_p256_to_bytes(out, x);
        put(&sums[0], out, 32);

        number(k, order);
        number(m, order);
        sg_p256_scalar_from_bytes(x, k);
        sg_p256_scalar_from_bytes(y, m);
        sg_p256_scalar_to_bytes(out, x);
        check(memcmp(out, k, 32) == 0, "a scalar read and written", (int)i);
        sg_p256_scalar_mul(z, x, y);
        sg_p256_scalar_to_bytes(out, z);
        put(&sums[1], out, 32);
        sg_p256_scalar_add(z, x, y);
        sg_p256_scalar_to_bytes(out, z);
        put(&sums[1], out, 32);
        if (!nothing(k, 32)) {
            static const uint8_t one[32] = { [31] = 1 };
            sg_p256_scalar_invert(z, x);
            sg_p256_scalar_to_bytes(out, z);
            put(&sums[1], out, 32);
            sg_p256_scalar_mul(y, z, x);
            sg_p256_scalar_to_bytes(out, y);
            check(memcmp(out, one, 32) == 0, "a scalar times its inverse", (int)i);
        }
        /* A hash is any 32 bytes, and is taken modulo the order. */
        for (int j = 0; j < 32; j++) {
            out[j] = i % 8 == 0 ? 0xff : (uint8_t)draw();
        }
        sg_p256_scalar_from_bytes(z, out);
        sg_p256_scalar_to_bytes(out, z);
        put(&sums[1], out, 32);

        uint64_t point[12], more[12], both[12], base[12];
        sg_p256_multiply_generator(pair, k);
        put(&sums[2], pair, 64);
        point_of(base, generator);
        sg_p256_multiply(point, base, k);
        sg_p256_affine(other, point);
        check(memcmp(pair, other, 64) == 0, "a multiple of the generator with the table and without", (int)i);

        sg_p256_multiply_generator(pair, m);
        point_of(more, pair);
        if (!nothing(m, 32)) {
            sg_p256_multiply(both, more, k);
            sg_p256_affine(pair, both);
            put(&sums[3], pair, 64);
        }

        /* `point` is [k]G and `more` [m]G; then a point and itself, its negative, and infinity. */
        static const uint64_t zero[4] = { 0 };
        static const uint8_t none[64] = { 0 };
        uint64_t infinity[12];
        point_of(infinity, none);
        for (int j = 0; j < 6; j++) {
            uint64_t left[12], right[12];
            memcpy(left, point, sizeof left);
            memcpy(right, j == 0 ? more : point, sizeof right);
            if (j == 2) {
                sg_p256_sub(right + 4, zero, right + 4);
            } else if (j == 3) {
                memcpy(right, infinity, sizeof right);
            } else if (j == 4) {
                memcpy(left, infinity, sizeof left);
            } else if (j == 5) {
                memcpy(left, infinity, sizeof left);
                memcpy(right, infinity, sizeof right);
            }
            sg_p256_sum(left, right);
            sg_p256_affine(pair, left);
            put(&sums[4], pair, 64);
        }
        sg_p256_double(point);
        sg_p256_affine(pair, point);
        put(&sums[4], pair, 64);

        uint32_t index = (uint32_t)(draw() % 64);
        for (int j = 0; j < 6; j++) {
            uint8_t small[32] = { [31] = (uint8_t)(2 * index + 1) };
            uint64_t left[12];
            if (j < 2) {
                memcpy(left, more, sizeof left);
            } else {
                sg_p256_multiply(left, base, small);
            }
            if (j > 3) {
                memcpy(left, infinity, sizeof left);
            }
            sg_p256_sum_generator(left, index, j & 1);
            sg_p256_affine(pair, left);
            put(&sums[5], pair, 64);
        }

        if (!nothing(m, 32)) {
            sg_p256_affine(pair, more);
            sg_p256_multiply(both, more, k);
            sg_p256_affine(other, both);
            sg_p256_from_bytes(x, other);
            sg_p256_from_bytes(y, a);
            uint8_t has[2] = { nothing(k, 32) ? 1 : sg_p256_has_x(both, x), nothing(k, 32) ? 0 : sg_p256_has_x(both, y) };
            check(has[0], "the x of a point", (int)i);
            put(&sums[6], has, 2);
        }
    }
    for (size_t i = 0; i < sizeof sums / sizeof *sums; i++) {
        printf("%s: %016llx\n", sums[i].name, (unsigned long long)sums[i].sum);
    }
    return wrong ? 1 : 0;
}
