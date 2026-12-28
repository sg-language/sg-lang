/* The arithmetic of Ed25519 (`src/std/crypto/s2n/ed25519.c`), held to itself and to what is known of
   its curve (choice 4428). The test `the_forms_of_ed25519_agree` of `src/s2n.rs` builds this file with
   that C before it, once for each form a processor may run: the machine code for one with the newer
   instructions, the machine code for one without them (`SG_NO_HARDWARE`), and HACL*'s C
   (`SG_NO_ASSEMBLY`). It prints a sum of all that each function gave over the same numbers, which the
   forms have to agree on, and by itself holds what they give to what has to come of it: signatures it
   makes hold and spoiled ones do not, also under a key and with a point that are not multiples of the
   base point, and bytes that are not the one way a point is written are no point. The first word of
   its command line is how many rounds. */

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

static void check(bool right, const char *what, long at) {
    if (!right) {
        printf("wrong: %s, %ld\n", what, at);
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

/* The prime 2^255 - 19 and the order of the base point, 2^252 + 27742317777372353535851937790883648493,
   the lowest byte first, as every number here. */
static const uint8_t prime[32] = {
    0xed, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x7f,
};
static const uint8_t order[32] = {
    0xed, 0xd3, 0xf5, 0x5c, 0x1a, 0x63, 0x12, 0x58, 0xd6, 0x9c, 0xf7, 0xa2, 0xde, 0xf9, 0xde, 0x14, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10,
};
static const uint8_t zero[32] = { 0 };
static const uint8_t one[32] = { 1 };

/* The eight points that eight times themselves are nothing, and how many times each is nothing: the
   multiples of one of them, the eighth being the point that is nothing, (0, 1). */
static const uint8_t small_points[8][32] = {
    { 0xc7, 0x17, 0x6a, 0x70, 0x3d, 0x4d, 0xd8, 0x4f, 0xba, 0x3c, 0x0b, 0x76, 0x0d, 0x10, 0x67, 0x0f, 0x2a, 0x20, 0x53, 0xfa, 0x2c, 0x39, 0xcc, 0xc6, 0x4e, 0xc7, 0xfd, 0x77, 0x92, 0xac, 0x03, 0x7a },
    { [31] = 0x80 },
    { 0x26, 0xe8, 0x95, 0x8f, 0xc2, 0xb2, 0x27, 0xb0, 0x45, 0xc3, 0xf4, 0x89, 0xf2, 0xef, 0x98, 0xf0, 0xd5, 0xdf, 0xac, 0x05, 0xd3, 0xc6, 0x33, 0x39, 0xb1, 0x38, 0x02, 0x88, 0x6d, 0x53, 0xfc, 0x05 },
    { 0xec, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x7f },
    { 0x26, 0xe8, 0x95, 0x8f, 0xc2, 0xb2, 0x27, 0xb0, 0x45, 0xc3, 0xf4, 0x89, 0xf2, 0xef, 0x98, 0xf0, 0xd5, 0xdf, 0xac, 0x05, 0xd3, 0xc6, 0x33, 0x39, 0xb1, 0x38, 0x02, 0x88, 0x6d, 0x53, 0xfc, 0x85 },
    { 0 },
    { 0xc7, 0x17, 0x6a, 0x70, 0x3d, 0x4d, 0xd8, 0x4f, 0xba, 0x3c, 0x0b, 0x76, 0x0d, 0x10, 0x67, 0x0f, 0x2a, 0x20, 0x53, 0xfa, 0x2c, 0x39, 0xcc, 0xc6, 0x4e, 0xc7, 0xfd, 0x77, 0x92, 0xac, 0x03, 0xfa },
    { 1 },
};
static const int small_turns[8] = { 8, 4, 8, 2, 8, 4, 8, 1 };

static bool below(const uint8_t a[32], const uint8_t b[32]) {
    for (int i = 31; i >= 0; i--) {
        if (a[i] != b[i]) {
            return a[i] < b[i];
        }
    }
    return false;
}

/* a + b and a - b; what goes out at the top is lost. */
static void add(uint8_t out[32], const uint8_t a[32], const uint8_t b[32]) {
    unsigned carry = 0;
    for (int i = 0; i < 32; i++) {
        carry += (unsigned)a[i] + b[i];
        out[i] = (uint8_t)carry;
        carry >>= 8;
    }
}

static void subtract(uint8_t out[32], const uint8_t a[32], const uint8_t b[32]) {
    int borrow = 0;
    for (int i = 0; i < 32; i++) {
        int byte = a[i] - b[i] - borrow;
        out[i] = (uint8_t)byte;
        borrow = byte < 0;
    }
}

static void random_bytes(uint8_t *out, int count) {
    for (int i = 0; i < count; i++) {
        out[i] = (uint8_t)(draw() >> 32);
    }
}

/* A number of 256 bits: one in four at an edge (nothing, one, all ones, the order and its multiples
   and what is beside them, the prime, a power of two); the others random. */
static void number(uint8_t out[32]) {
    uint64_t kind = draw() % 64;
    random_bytes(out, 32);
    if (kind >= 16) {
        return;
    }
    memset(out, 0, 32);
    if (kind == 1) {
        out[0] = 1;
    } else if (kind == 2) {
        memset(out, 0xff, 32);
    } else if (kind == 3) {
        memcpy(out, prime, 32);
    } else if (kind == 4) {
        out[draw() % 32] = (uint8_t)(1 << draw() % 8);
    } else if (kind >= 5) {
        /* 1, 2, 4 or 8 times the order, and one less or one more for two in three. */
        for (uint64_t i = 0; i < (1u << (kind % 4)); i++) {
            add(out, out, order);
        }
        uint64_t beside = draw() % 3;
        if (beside == 1) {
            add(out, out, one);
        } else if (beside == 2) {
            subtract(out, out, one);
        }
    }
}

/* A number below the order: at an end of the range for one in eight, the others random. */
static void scalar(uint8_t out[32]) {
    uint64_t kind = draw() % 16;
    random_bytes(out, 32);
    out[31] &= 0x0f;
    if (kind == 0) {
        memset(out, 0, 32);
    } else if (kind == 1) {
        subtract(out, order, one);
    }
}

/* A multiple of the base point with the point of order 2 added to it, (0, -1): (x, y) becomes
   (-x, -y), which is no multiple of the base point. In bytes the y is taken from the prime and the
   sign of x is turned; the one multiple whose x is zero is the point that is nothing, (0, 1), and
   has no sign. */
static void turned(uint8_t out[32], const uint8_t point[32]) {
    uint8_t y[32];
    memcpy(y, point, 32);
    y[31] &= 0x7f;
    subtract(out, prime, y);
    if (memcmp(point, small_points[7], 32) != 0) {
        out[31] |= (uint8_t)(~point[31] & 0x80);
    }
}

/* Bytes that are not the one way a point is written: a y that is not below the prime (the prime
   and up to 18 more are below 2^255), and an x of zero with the sign of a negative one. */
static void unwritten(uint8_t out[32]) {
    uint64_t kind = draw() % 21;
    if (kind < 19) {
        memset(out, 0xff, 32);
        out[0] = (uint8_t)(0xed + kind);
        out[31] = draw() & 1 ? 0xff : 0x7f;
    } else {
        memcpy(out, small_points[kind == 19 ? 7 : 3], 32);
        out[31] |= 0x80;
    }
}

int main(int argc, char **argv) {
    long rounds = argc > 1 ? atol(argv[1]) : 100;
    state = 4428;
    sum sums[] = {
        { "the point of a scalar", 0xcbf29ce484222325 },
        { "a hash below the order", 0xcbf29ce484222325 },
        { "a product and a sum below the order", 0xcbf29ce484222325 },
        { "whether bytes are a point", 0xcbf29ce484222325 },
        { "whether a signature holds", 0xcbf29ce484222325 },
    };
    long points = 0;
    for (long i = 0; i < rounds; i++) {
        uint8_t a[32], b[32], c[32], out[32], more[32], wide[64];

        /* The point of a scalar, which is the point of the scalar with the order added, and the
           point that is nothing for the multiples of the order alone. */
        number(a);
        sg_ed25519_multiply_base(out, a);
        put(&sums[0], out, 32);
        check(sg_ed25519_is_point(out), "the point of a scalar is a point", i);
        if (a[31] < 0xe0) {
            add(b, a, order);
            sg_ed25519_multiply_base(more, b);
            check(memcmp(out, more, 32) == 0, "the point of a scalar with the order added", i);
        }
        memset(wide, 0, 64);
        memcpy(wide, a, 32);
        sg_ed25519_reduce(more, wide);
        check((memcmp(out, small_points[7], 32) == 0) == (memcmp(more, zero, 32) == 0), "the multiples of the order give nothing", i);

        /* A hash below the order: of a number below it the number, and of the order nothing. */
        random_bytes(wide, 64);
        uint64_t kind = draw() % 8;
        if (kind == 0) {
            memset(wide, draw() & 1 ? 0xff : 0, 64);
        } else if (kind == 1) {
            memset(wide + 32, 0, 32);
            number(wide);
        } else if (kind == 2) {
            number(wide);
            number(wide + 32);
        }
        sg_ed25519_reduce(out, wide);
        put(&sums[1], out, 32);
        check(below(out, order), "a hash is below the order", i);
        scalar(a);
        memset(wide, 0, 64);
        memcpy(wide, a, 32);
        sg_ed25519_reduce(out, wide);
        check(memcmp(out, a, 32) == 0, "a number below the order stays", i);
        add(wide, a, order);
        sg_ed25519_reduce(out, wide);
        check(memcmp(out, a, 32) == 0, "the order added changes nothing", i);

        /* a b + c: below the order, a for b = 1 and c = 0, and c for b = 0. */
        number(a);
        number(b);
        scalar(c);
        sg_ed25519_multiply_add(out, a, b, c);
        put(&sums[2], out, 32);
        check(below(out, order), "a product and a sum are below the order", i);
        sg_ed25519_multiply_add(out, a, zero, c);
        check(memcmp(out, c, 32) == 0, "a product with nothing", i);
        memset(wide, 0, 64);
        memcpy(wide, a, 32);
        sg_ed25519_reduce(more, wide);
        sg_ed25519_multiply_add(out, a, one, zero);
        check(memcmp(out, more, 32) == 0, "a product with one", i);
        sg_ed25519_multiply_add(out, one, a, zero);
        check(memcmp(out, more, 32) == 0, "one in a product", i);

        /* Bytes that may be a point: about half of all are, the points of small order are, and what
           is not written the one way is none. */
        random_bytes(a, 32);
        uint8_t is = sg_ed25519_is_point(a);
        points += is;
        put(&sums[3], &is, 1);
        check(sg_ed25519_is_point(small_points[i % 8]), "a point of small order is a point", i);
        unwritten(a);
        check(!sg_ed25519_is_point(a), "bytes that are not the one way a point is written", i);

        /* A signature: the key A = s B of a scalar as a key has it, R = r B, and S = k s + r for a
           k below the order, as the hash of a message is. */
        uint8_t s[32], r[32], k[32], key[32], signature[64], other[64], told[16] = { 0 };
        random_bytes(s, 32);
        s[0] &= 248;
        s[31] &= 127;
        s[31] |= 64;
        scalar(r);
        random_bytes(k, 32);
        k[31] &= 0x0f;
        k[0] |= (uint8_t)(i & 1);
        sg_ed25519_multiply_base(key, s);
        sg_ed25519_multiply_base(signature, r);
        sg_ed25519_multiply_add(signature + 32, k, s, r);
        told[0] = sg_ed25519_holds(key, k, signature);
        check(told[0], "a signature holds", i);

        /* One bit of R, of S, of k or of the key turned: it holds no more. */
        uint64_t at = draw();
        memcpy(other, signature, 64);
        other[at % 32] ^= (uint8_t)(1 << (at >> 8) % 8);
        told[1] = sg_ed25519_holds(key, k, other);
        memcpy(other, signature, 64);
        other[32 + at % 32] ^= (uint8_t)(1 << (at >> 8) % 8);
        told[2] = sg_ed25519_holds(key, k, other);
        memcpy(a, k, 32);
        a[at % 31] ^= (uint8_t)(1 << (at >> 8) % 8);
        told[3] = sg_ed25519_holds(key, a, signature);
        memcpy(a, key, 32);
        a[at % 32] ^= (uint8_t)(1 << (at >> 8) % 8);
        told[4] = sg_ed25519_holds(a, k, signature);
        /* S with the order added is the same point, and no signature. */
        memcpy(other, signature, 64);
        add(other + 32, signature + 32, order);
        told[5] = sg_ed25519_holds(key, k, other);
        check(!told[1] && !told[2] && !told[3] && !told[4] && !told[5], "a spoiled signature holds", i);

        /* S of one less than the order, which r = -k s - 1 gives, holds; the order itself does not. */
        subtract(a, order, one);
        sg_ed25519_multiply_add(b, s, a, zero);
        sg_ed25519_multiply_add(c, k, b, a);
        sg_ed25519_multiply_base(other, c);
        sg_ed25519_multiply_add(other + 32, k, s, c);
        check(memcmp(other + 32, a, 32) == 0, "an S of one less than the order", i);
        told[6] = sg_ed25519_holds(key, k, other);
        memcpy(other + 32, order, 32);
        told[7] = sg_ed25519_holds(key, k, other);
        check(told[6] && !told[7], "an S at the order", i);

        /* The key and R with the point of order 2 added. k times that key is k A, with the point of
           order 2 for an odd k: the signature holds with R as it is for an even k, and with R turned
           for an odd one. */
        uint8_t far[32];
        turned(far, key);
        memcpy(other, signature, 64);
        told[8] = sg_ed25519_holds(far, k, other);
        turned(other, signature);
        told[9] = sg_ed25519_holds(far, k, other);
        told[10] = sg_ed25519_holds(key, k, other);
        check(sg_ed25519_is_point(far) && sg_ed25519_is_point(other), "a point with the point of order 2 added is a point", i);
        check(told[8] == !(k[0] & 1) && told[9] == (k[0] & 1) && !told[10], "a key that is no multiple of the base point", i);

        /* A key of small order: R = S B holds where k times the key is nothing. */
        int which = (int)(draw() % 8);
        scalar(a);
        sg_ed25519_multiply_base(other, a);
        memcpy(other + 32, a, 32);
        told[11] = sg_ed25519_holds(small_points[which], k, other);
        check(told[11] == (k[0] % small_turns[which] == 0), "a key of small order", i);
        /* With k of nothing every key that is a point holds R = S B. */
        told[12] = sg_ed25519_holds(key, zero, other);
        check(told[12], "a hash of nothing", i);

        /* An R or a key that is not the one way a point is written holds nothing. */
        memcpy(other, signature, 64);
        unwritten(other);
        told[13] = sg_ed25519_holds(key, k, other);
        unwritten(a);
        told[14] = sg_ed25519_holds(a, k, signature);
        check(!told[13] && !told[14], "what is not written the one way holds", i);
        /* Random bytes for all three. */
        random_bytes(a, 32);
        random_bytes(other, 64);
        told[15] = sg_ed25519_holds(a, k, other);
        put(&sums[4], told, sizeof told);
    }
    check(rounds < 64 || (points > rounds / 4 && points < rounds - rounds / 4), "about half of all bytes are a point", points);
    for (size_t i = 0; i < sizeof sums / sizeof *sums; i++) {
        printf("%s: %016llx\n", sums[i].name, (unsigned long long)sums[i].sum);
    }
    return wrong ? 1 : 0;
}
