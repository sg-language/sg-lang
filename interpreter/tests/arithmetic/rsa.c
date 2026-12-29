/* The arithmetic of RSA (`src/std/crypto/s2n/rsa.c`), held to itself (choice 4427). The test
   `the_forms_of_rsa_agree` of `src/s2n.rs` builds this file with that C before it, once for each form a
   processor may run: the machine code in the blocks this processor is given, the machine code in the
   others (`SG_NO_HARDWARE`), and HACL*'s C (`SG_NO_ASSEMBLY`). It prints a sum of all that each function
   gave over the same numbers, which the forms have to agree on. By itself it holds what is kept of a
   modulus to what it stands for, and that no function writes beside the places it is given, which the
   sanitizers do not see of machine code. The first word of its command line is how many rounds. */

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

static void check(bool right, const char *what, uint64_t words, long round) {
    if (!right) {
        printf("wrong: %s, %d words, round %ld\n", what, (int)words, round);
        wrong++;
    }
}

/* FNV-1a over what the functions gave, a sum for each. */
typedef struct { const char *name; uint64_t sum; } sum;

static void put(sum *to, const uint64_t *number, uint64_t words) {
    for (uint64_t i = 0; i < 8 * words; i++) {
        to->sum = (to->sum ^ (number[i / 8] >> (8 * (i % 8)) & 0xff)) * 0x100000001b3;
    }
}

/* A place for `words` words between two walls of 16, which nothing may write to. */
enum { WALL = 16, PLACES = 16 };
static struct { uint64_t *at; uint64_t words; } places[PLACES];
static int used;

static uint64_t *place(uint64_t words) {
    uint64_t *at = malloc(8 * (words + 2 * WALL));
    if (!at || used == PLACES) {
        exit(2);
    }
    for (uint64_t i = 0; i < words + 2 * WALL; i++) {
        at[i] = 0x5a5a5a5a5a5a5a5a ^ i;
    }
    places[used].at = at;
    places[used++].words = words;
    return at + WALL;
}

static bool walls(void) {
    bool whole = true;
    for (int i = 0; i < used; i++) {
        for (uint64_t j = 0; j < WALL; j++) {
            uint64_t after = places[i].words + WALL + j;
            whole &= places[i].at[j] == (0x5a5a5a5a5a5a5a5a ^ j) && places[i].at[after] == (0x5a5a5a5a5a5a5a5a ^ after);
        }
    }
    return whole;
}

static bool below(uint64_t words, const uint64_t *a, const uint64_t *b) {
    for (uint64_t i = words; i-- > 0;) {
        if (a[i] != b[i]) {
            return a[i] < b[i];
        }
    }
    return false;
}

/* Any number of `words` words: one in four of words all zeros and all ones, or a few low words. */
static void number(uint64_t words, uint64_t *out) {
    uint64_t kind = draw() % 12, few = draw() % words;
    for (uint64_t i = 0; i < words; i++) {
        out[i] = kind == 0 ? ~0ull : kind == 1 ? (draw() & 1 ? ~0ull : 0) : kind == 2 && i > few ? 0 : draw();
    }
}

/* An odd number of at least 3, in one case of three with zeros above it: a prime of a key may be
   much shorter than the other. */
static void odd(uint64_t words, uint64_t *out) {
    uint64_t kind = draw() % 9, bits = 64 * words - (kind < 3 ? draw() % (64 * words - 2) : 0);
    number(words, out);
    for (uint64_t i = 0; i < words; i++) {
        uint64_t from = 64 * i;
        out[i] &= bits >= from + 64 ? ~0ull : bits > from ? (1ull << (bits - from)) - 1 : 0;
    }
    out[(bits - 1) / 64] |= 1ull << ((bits - 1) % 64);
    out[0] |= 1;
}

/* A number below `bound`: one in four beside an end of the range. */
static void number_below(uint64_t words, uint64_t *out, const uint64_t *bound) {
    uint64_t kind = draw() % 8, top = words;
    while (bound[top - 1] == 0) {
        top--;
    }
    uint64_t mask = ~0ull >> __builtin_clzll(bound[top - 1]);
    memset(out, 0, 8 * words);
    if (kind == 0) {
        out[0] = draw() % 2;
    } else if (kind == 1) {
        memcpy(out, bound, 8 * words);
        out[0] -= out[0] > 1 ? 1 + draw() % 2 : 1;
    } else {
        do {
            number(top, out);
            out[top - 1] &= mask;
        } while (!below(words, out, bound));
    }
}

/* What is kept of a modulus for the reduction in small blocks: -1 / modulus mod 2^512, and
   1 / 2^512 modulo the modulus. */
static void kept_right(uint64_t words, const uint64_t *modulus, const uint64_t *kept, uint64_t *a, uint64_t *out, uint64_t *room, long round) {
#if defined(SG_RSA_LARGE_BLOCKS)
    const uint64_t *fold = kept + words, *inverse = kept + 2 * words;
    uint64_t product[8] = { 0 };
    for (int i = 0; i < 8; i++) {
        unsigned __int128 carry = 0;
        for (int j = 0; i + j < 8; j++) {
            carry += (unsigned __int128)inverse[i] * modulus[j] + product[i + j];
            product[i + j] = (uint64_t)carry;
            carry >>= 64;
        }
    }
    bool ones = true;
    for (int i = 0; i < 8; i++) {
        ones &= product[i] == ~0ull;
    }
    check(ones, "the inverse of a modulus", words, round);
    check(below(words, fold, modulus), "the bound of 1 / 2^512", words, round);
    memset(a, 0, 16 * words);
    memcpy(a + 8, fold, 8 * words);
    sg_rsa_reduce(words, modulus, kept, a, out, room);
    bool is_one = out[0] == 1;
    for (uint64_t i = 1; i < words; i++) {
        is_one &= out[i] == 0;
    }
    check(is_one, "1 / 2^512 times 2^512", words, round);
#else
    (void)words, (void)modulus, (void)kept, (void)a, (void)out, (void)room, (void)round;
#endif
}

int main(int count, char **arguments) {
    long rounds = count > 1 ? atol(arguments[1]) : 20;
    state = count > 2 ? strtoull(arguments[2], NULL, 10) : 1;
    static const uint64_t lengths[] = { 16, 24, 32, 40, 48, 56, 64, 96, 128 };
    enum { KEPT, REDUCED, POWER, PUBLIC, EXPONENT, TIMES, PRODUCT, SUM, DIFFERENCE, COMPARED, SUMS };
    sum sums[SUMS] = { { "what is kept of a modulus", 0 }, { "numbers reduced", 0 }, { "powers of a secret", 0 }, { "powers of a public exponent", 0 }, { "exponents of a prime", 0 }, { "exponents times a public one", 0 }, { "products", 0 }, { "sums", 0 }, { "differences", 0 }, { "numbers compared", 0 } };
    for (int length = 0; length < 9; length++) {
        uint64_t words = lengths[length];
        used = 0;
        uint64_t *modulus = place(words), *kept = place(2 * words + 8), *a = place(2 * words), *b = place(words), *c = place(words);
        uint64_t *exponent = place(words + 1), *wide = place(2 * words), *out = place(words);
        uint64_t *room = place(sg_rsa_room(words, false)), *more = place(sg_rsa_room(words, true));
        uint64_t *times = place(words), *longhand = place(words);
        /* A round of the longest takes HACL* a hundred times as long as one of the shortest. */
        long most = words > 32 ? (rounds + 3) / 4 : rounds;
        for (long round = 0; round < most; round++) {
            odd(words, modulus);
            /* The two whose multiples add the most to a number that is reduced: all ones, and 1 below
               ones, for which -1 / modulus mod 2^512 is all ones too. */
            if (round < 2) {
                memset(modulus, 0xff, 8 * words);
                if (round == 1) {
                    memset(modulus, 0, 64);
                    modulus[0] = 1;
                }
            }
            sg_rsa_prepare(words, modulus, kept, room);
            put(&sums[KEPT], kept, words);
            kept_right(words, modulus, kept, a, out, room, round);

            number(2 * words, a);
            if (round < 2) {
                memset(a, 0xff, 16 * words);
            }
            sg_rsa_reduce(words, modulus, kept, a, out, room);
            check(below(words, out, modulus), "the bound of a number reduced", words, round);
            put(&sums[REDUCED], out, words);

            /* The exponent of a signature has 64 bits more than its prime. */
            uint64_t whole = 64 * words + 64, bits = words > 32 || round % 4 ? 1 + draw() % 200 : whole;
            number_below(words, b, modulus);
            number(words + 1, exponent);
            uint64_t last = (bits - 1) / 64;
            exponent[last] &= ~0ull >> (63 - (bits - 1) % 64);
            sg_rsa_power(words, modulus, kept, b, bits, exponent, out, more);
            check(below(words, out, modulus), "the bound of a power", words, round);
            put(&sums[POWER], out, words);

            uint64_t shift = 32 + draw() % 29, e = round % 4 == 0 ? 65537 : round % 4 == 1 ? 3 : draw() >> shift | 3;
            sg_rsa_power_public(words, modulus, kept, b, e, out, room);
            check(below(words, out, modulus), "the bound of a public power", words, round);
            put(&sums[PUBLIC], out, words);

            sg_rsa_exponent(words, modulus, 2 * words, a, out, room);
            put(&sums[EXPONENT], out, words);

            /* The exponent times a public one, below 2 to the 32, is what their whole product leaves,
               a word longer, taken in bit by bit. */
            uint64_t carry = 0;
            for (uint64_t i = 0; i < words; i++) {
                uint64_t low = (out[i] & 0xffffffff) * e + carry, high = (out[i] >> 32) * e + (low >> 32);
                wide[i] = high << 32 | (low & 0xffffffff);
                carry = high >> 32;
            }
            wide[words] = carry;
            sg_rsa_exponent(words, modulus, words + 1, wide, longhand, room);
            sg_rsa_exponent_times(words, modulus, e, out, times, room);
            check(memcmp(times, longhand, 8 * words) == 0, "an exponent times a public one", words, round);
            put(&sums[TIMES], times, words);

            sg_rsa_mul(words, b, out, wide, room);
            put(&sums[PRODUCT], wide, 2 * words);
            number(words, b);
            number(words, c);
            sg_rsa_mul(words, b, c, wide, room);
            put(&sums[PRODUCT], wide, 2 * words);
            sg_rsa_mul(words, b, b, wide, room);
            put(&sums[PRODUCT], wide, 2 * words);

            sg_rsa_add(words, b, c, out);
            put(&sums[SUM], out, words);

            number_below(words, b, modulus);
            number_below(words, c, modulus);
            sg_rsa_sub(words, modulus, b, c, out);
            put(&sums[DIFFERENCE], out, words);
            sg_rsa_sub(words, modulus, b, b, out);
            put(&sums[DIFFERENCE], out, words);

            uint64_t compared[1] = { 0 };
            for (int kind = 0; kind < 3; kind++) {
                compared[0] = compared[0] << 4 | (uint64_t)sg_rsa_below(words, b, c) << 3 | (uint64_t)sg_rsa_below(words, c, b) << 2 | (uint64_t)sg_rsa_same(words, b, c) << 1;
                check(sg_rsa_below(words, b, c) == below(words, b, c), "a number below another", words, round);
                check(sg_rsa_same(words, b, c) == (memcmp(b, c, 8 * words) == 0), "a number like another", words, round);
                /* The same number, and then one a bit away. */
                if (kind == 0) {
                    memcpy(c, b, 8 * words);
                } else {
                    uint64_t bit = draw() % (64 * words);
                    c[bit / 64] ^= 1ull << (bit % 64);
                }
            }
            put(&sums[COMPARED], compared, 1);

            /* What was read is what it was: a form that writes to it gives another sum. */
            put(&sums[KEPT], modulus, words);
            put(&sums[KEPT], kept, words);
            put(&sums[POWER], exponent, last + 1);
            put(&sums[REDUCED], a, 2 * words);
            check(walls(), "a place written beside", words, round);
        }
        for (int i = 0; i < used; i++) {
            free(places[i].at);
        }
    }
    for (int i = 0; i < SUMS; i++) {
        printf("%s: %016llx\n", sums[i].name, (unsigned long long)sums[i].sum);
    }
    return wrong != 0;
}
