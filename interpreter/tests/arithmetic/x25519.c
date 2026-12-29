/* The arithmetic of X25519 (`src/std/crypto/s2n/x25519.c`), held to itself and to what is known of
   its curve (choice 4434). The test `the_forms_of_x25519_agree` of `src/s2n.rs` builds this file with
   that C before it, once for each form a processor may run: the machine code for one with the newer
   instructions, the machine code for one without them (`SG_NO_HARDWARE`), and HACL*'s C
   (`SG_NO_ASSEMBLY`). It prints a sum of all that each function gave over the same bytes, which the
   forms have to agree on, and by itself holds what they give to what has to come of it: the vectors
   of RFC 7748; two sides come to one secret; the public value of a secret is what the secret makes
   of the value 9; the bits of a secret that the RFC sets and clears, and the highest bit of a public
   value, change nothing; a value at or above the prime gives what the one below the prime gives; and
   a value of small order gives no secret, and zeros. The first word of its command line is how many
   rounds. */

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

static void check(bool right, const char *what, long at) {
    if (!right) {
        printf("wrong: %s, %ld\n", what, at);
        wrong++;
    }
}

/* FNV-1a over what the functions gave, a sum for each. */
typedef struct { const char *name; uint64_t sum; } sum;

static void put(sum *to, const void *given, int count) {
    const uint8_t *bytes = given;
    for (int i = 0; i < count; i++) {
        to->sum = (to->sum ^ bytes[i]) * 0x100000001b3;
    }
}

static const uint8_t zero[32] = { 0 };
static const uint8_t nine[32] = { 9 };

/* The values of small order, the lowest byte first: 0, 1, the two of order 8 and p - 1, which are
   below the prime p = 2^255 - 19, and p and p + 1, which are 0 and 1 written another way. */
static const uint8_t small_values[7][32] = {
    { 0 },
    { 1 },
    { 0xe0, 0xeb, 0x7a, 0x7c, 0x3b, 0x41, 0xb8, 0xae, 0x16, 0x56, 0xe3, 0xfa, 0xf1, 0x9f, 0xc4, 0x6a, 0xda, 0x09, 0x8d, 0xeb, 0x9c, 0x32, 0xb1, 0xfd, 0x86, 0x62, 0x05, 0x16, 0x5f, 0x49, 0xb8, 0x00 },
    { 0x5f, 0x9c, 0x95, 0xbc, 0xa3, 0x50, 0x8c, 0x24, 0xb1, 0xd0, 0xb1, 0x55, 0x9c, 0x83, 0xef, 0x5b, 0x04, 0x44, 0x5c, 0xc4, 0x58, 0x1c, 0x8e, 0x86, 0xd8, 0x22, 0x4e, 0xdd, 0xd0, 0x9f, 0x11, 0x57 },
    { 0xec, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x7f },
    { 0xed, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x7f },
    { 0xee, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x7f },
};

static void random_bytes(uint8_t *out, int count) {
    for (int i = 0; i < count; i++) {
        out[i] = (uint8_t)(draw() >> 32);
    }
}

/* A secret: any 32 bytes, and one in four at an edge. */
static void secret(uint8_t out[32]) {
    uint64_t kind = draw() % 32;
    random_bytes(out, 32);
    if (kind >= 8) {
        return;
    }
    memset(out, kind == 1 ? 0xff : 0, 32);
    if (kind == 2) {
        out[0] = 1;
    } else if (kind == 3) {
        out[31] = 0x80;
    } else if (kind == 4) {
        out[31] = 0x40;
    } else if (kind >= 5) {
        out[draw() % 32] = (uint8_t)(1 << draw() % 8);
    }
}

/* 32 bytes of hexadecimal digits. */
static void hex(uint8_t out[32], const char *digits) {
    for (int i = 0; i < 32; i++) {
        unsigned byte = 0;
        sscanf(digits + 2 * i, "%2x", &byte);
        out[i] = (uint8_t)byte;
    }
}

/* The vectors of RFC 7748: the two of section 5.2, the value 9 taken through the function once and
   a thousand times, and the two sides of section 6.1. */
static void vectors(void) {
    static const char *const single[2][3] = {
        { "a546e36bf0527c9d3b16154b82465edd62144c0ac1fc5a18506a2244ba449ac4", "e6db6867583030db3594c1a424b15f7c726624ec26b3353b10a903a6d0ab1c4c", "c3da55379de9c6908e94ea4df28d084f32eccf03491c71f754b4075577a28552" },
        { "4b66e9d4d1b4673c5ad22691957d6af5c11b6421e0ea01d42ca4169e7918ba0d", "e5210f12786811d3f4b7959d0538ae2c31dbe7106fc03c3efc4cd549c715a493", "95cbde9476e8907d7aade45cb4b873f88b595a68799fa152e6f8f7647aac7957" },
    };
    uint8_t k[32], u[32], right[32], out[32];
    for (int i = 0; i < 2; i++) {
        hex(k, single[i][0]);
        hex(u, single[i][1]);
        hex(right, single[i][2]);
        check(sg_x25519_agree(out, k, u) && memcmp(out, right, 32) == 0, "a vector of RFC 7748, 5.2", i);
    }
    memcpy(k, nine, 32);
    memcpy(u, nine, 32);
    for (int i = 1; i <= 1000; i++) {
        check(sg_x25519_agree(out, k, u), "the value 9 taken through again", i);
        memcpy(u, k, 32);
        memcpy(k, out, 32);
        if (i == 1) {
            hex(right, "422c8e7a6227d7bca1350b3e2bb7279f7897b87bb6854b783c60e80311ae3079");
            check(memcmp(k, right, 32) == 0, "the value 9 taken through once", i);
        }
    }
    hex(right, "684cf59ba83309552800ef566f2f4d3c1c3887c49360e3875f2eb94d99532c51");
    check(memcmp(k, right, 32) == 0, "the value 9 taken through a thousand times", 1000);

    uint8_t alice[32], bob[32], hers[32], his[32];
    hex(alice, "77076d0a7318a57d3c16c17251b26645df4c2f87ebc0992ab177fba51db92c2a");
    hex(bob, "5dab087e624a8a4b79e17f8b83800ee66f3bb1292618b6fd1c2f8b27ff88e0eb");
    sg_x25519_public_value(hers, alice);
    sg_x25519_public_value(his, bob);
    hex(right, "8520f0098930a754748b7ddcb43ef75a0dbf3a0d26381af4eba4a98eaa9b4e6a");
    check(memcmp(hers, right, 32) == 0, "the public value of RFC 7748, 6.1", 0);
    hex(right, "de9edb7d7b7dc1b4d35b61c2ece435373f8343c85b78674dadfc7e146f882b4f");
    check(memcmp(his, right, 32) == 0, "the public value of RFC 7748, 6.1", 1);
    hex(right, "4a5d9d5ba4ce2de1728e3bf480350f25e07e21c947d19e3376f09b3c1e161742");
    check(sg_x25519_agree(out, alice, his) && memcmp(out, right, 32) == 0, "the secret of RFC 7748, 6.1", 0);
    check(sg_x25519_agree(out, bob, hers) && memcmp(out, right, 32) == 0, "the secret of RFC 7748, 6.1", 1);
}

int main(int argc, char **argv) {
    long rounds = argc > 1 ? atol(argv[1]) : 100;
    state = 4434;
    sum sums[] = {
        { "the public value of a secret", 0xcbf29ce484222325 },
        { "the secret two sides share", 0xcbf29ce484222325 },
        { "whether there is a secret", 0xcbf29ce484222325 },
    };
    vectors();
    for (long i = 0; i < rounds; i++) {
        uint8_t a[32], b[32], mine[32], theirs[32], here[32], there[32], other[32], above[32], out[32], more[32];
        bool told[8];

        /* Two sides come to one secret, and the public value of each is what its secret makes of 9. */
        secret(a);
        secret(b);
        sg_x25519_public_value(mine, a);
        sg_x25519_public_value(theirs, b);
        put(&sums[0], mine, 32);
        put(&sums[0], theirs, 32);
        check(sg_x25519_agree(out, a, nine) && memcmp(out, mine, 32) == 0, "the public value of a secret is what it makes of 9", i);
        told[0] = sg_x25519_agree(here, a, theirs);
        told[1] = sg_x25519_agree(there, b, mine);
        put(&sums[1], here, 32);
        put(&sums[1], there, 32);
        check(told[0] && told[1] && memcmp(here, there, 32) == 0, "two sides come to one secret", i);

        /* The three lowest bits of a secret and its two highest are not read: the RFC clears the
           first three and the last, and sets the one before the last. */
        memcpy(other, a, 32);
        other[0] ^= (uint8_t)(draw() & 7);
        other[31] ^= (uint8_t)(draw() & 0xc0);
        told[2] = sg_x25519_agree(out, other, theirs);
        sg_x25519_public_value(more, other);
        check(told[2] && memcmp(out, here, 32) == 0 && memcmp(more, mine, 32) == 0, "the bits of a secret that the RFC sets and clears", i);

        /* Nor is the highest bit of a public value, which no value the function gives has set. */
        memcpy(other, theirs, 32);
        other[31] ^= 0x80;
        told[3] = sg_x25519_agree(out, a, other);
        check(told[3] && (theirs[31] & 0x80) == 0 && memcmp(out, here, 32) == 0, "the highest bit of a public value", i);

        /* Any bytes for a public value: one of the curve or of the other curve it shares its values
           with. Where there is no secret there are zeros, and nowhere else. */
        random_bytes(other, 32);
        told[4] = sg_x25519_agree(out, a, other);
        put(&sums[1], out, 32);
        check(told[4] == (memcmp(out, zero, 32) != 0), "no secret is zeros", i);

        /* A value at or above the prime gives what the one below the prime gives: p + k for a k
           below 19 is still below 2^255. The values 0 and 1 are of small order, the others are not. */
        int k = (int)(draw() % 19);
        memset(other, 0, 32);
        other[0] = (uint8_t)k;
        memset(above, 0xff, 32);
        above[0] = (uint8_t)(0xed + k);
        above[31] = draw() & 1 ? 0xff : 0x7f;
        told[5] = sg_x25519_agree(out, a, other);
        told[6] = sg_x25519_agree(more, a, above);
        put(&sums[1], out, 32);
        check(told[5] == told[6] && told[5] == (k > 1) && memcmp(out, more, 32) == 0, "a value at or above the prime", i);

        /* A value of small order gives no secret under any secret, and zeros where a secret would be. */
        memcpy(other, small_values[draw() % 7], 32);
        other[31] |= (uint8_t)((draw() & 1) << 7);
        memset(out, 0xa5, 32);
        told[7] = sg_x25519_agree(out, a, other);
        check(!told[7] && memcmp(out, zero, 32) == 0, "a value of small order", i);
        put(&sums[2], told, sizeof told);
    }
    for (size_t i = 0; i < sizeof sums / sizeof *sums; i++) {
        printf("%s: %016llx\n", sums[i].name, (unsigned long long)sums[i].sum);
    }
    return wrong ? 1 : 0;
}
