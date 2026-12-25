static inline int sg_log2_pow10(int k) { return (k * 1741647) >> 19; }
static inline int sg_log10_pow2(int e) { return (e * 315653) >> 20; }
static inline int sg_log10_pow2_shorter(int e) { return (e * 631305 - 261663) >> 21; }

/* A `double`: `f` times 2 to the `e`. */
static void sg_dragon64(uint64_t bits, uint64_t* digits, int* exp) {
    uint64_t fraction = bits & ((1ULL << 52) - 1);
    int biased = (int)(bits >> 52 & 0x7ff);
    int e = biased ? biased - 1075 : -1074;
    if (biased > 1 && fraction == 0) {
        /* A power of two: the number below is twice as near as the one above. */
        int minus_k = sg_log10_pow2_shorter(e);
        int beta = e + sg_log2_pow10(-minus_k);
        uint64_t c = sg_tens128[-minus_k - SG_TENS128_LEAST][0];
        uint64_t xi = (c - (c >> 54)) >> (11 - beta);
        uint64_t zi = (c + (c >> 53)) >> (11 - beta);
        if (!(e >= 2 && e <= 3)) xi++;
        uint64_t q = zi / 10;
        if (q * 10 >= xi) { *digits = q; *exp = minus_k + 1; return; }
        q = ((c >> (10 - beta)) + 1) / 2;
        if ((q & 1) && e == -77) q--;
        else if (q < xi) q++;
        *digits = q; *exp = minus_k;
        return;
    }
    uint64_t f = biased ? fraction | (1ULL << 52) : fraction;
    bool even = (f & 1) == 0;
    uint64_t two_f = f << 1;
    int minus_k = sg_log10_pow2(e) - 2;
    int beta = e + sg_log2_pow10(-minus_k);
    const unsigned long long* c = sg_tens128[-minus_k - SG_TENS128_LEAST];
    uint32_t delta = (uint32_t)(c[0] >> (63 - beta));
    uint64_t u = (two_f | 1) << beta;
    unsigned __int128 z = (unsigned __int128)u * c[0] + (((unsigned __int128)u * c[1]) >> 64);
    uint64_t zi = (uint64_t)(z >> 64);
    bool z_whole = (uint64_t)z == 0;
    uint64_t q = zi / 1000;
    uint32_t r = (uint32_t)(zi - q * 1000);
    if (r < delta) {
        if (r == 0 && z_whole && !even) { q--; r = 1000; goto small; }
    } else if (r > delta) {
        goto small;
    } else {
        /* On the edge: the fraction of the left end decides. */
        uint64_t x = two_f - 1;
        unsigned __int128 low = (unsigned __int128)x * c[1];
        uint64_t high = x * c[0] + (uint64_t)(low >> 64);
        bool parity = (high >> (64 - beta)) & 1;
        bool whole = ((high << beta) | ((uint64_t)low >> (64 - beta))) == 0;
        if (!(parity | (whole & even))) goto small;
    }
    *digits = q; *exp = minus_k + 3;
    return;
small:
    q *= 10;
    {
        uint32_t dist = r - (delta / 2) + 50;
        bool approx_parity = ((dist ^ 50) & 1) != 0;
        bool divisible = dist % 100 == 0;
        q += dist / 100;
        if (divisible) {
            unsigned __int128 low = (unsigned __int128)two_f * c[1];
            uint64_t high = two_f * c[0] + (uint64_t)(low >> 64);
            bool parity = (high >> (64 - beta)) & 1;
            bool whole = ((high << beta) | ((uint64_t)low >> (64 - beta))) == 0;
            if (parity != approx_parity) q--;
            else if ((q & 1) && whole) q--;
        }
    }
    *digits = q; *exp = minus_k + 2;
}

/* A `float`, with a 64-bit power of ten. */
static void sg_dragon32(uint32_t bits, uint64_t* digits, int* exp) {
    uint32_t fraction = bits & ((1u << 23) - 1);
    int biased = (int)(bits >> 23 & 0xff);
    int e = biased ? biased - 150 : -149;
    if (biased > 1 && fraction == 0) {
        int minus_k = sg_log10_pow2_shorter(e);
        int beta = e + sg_log2_pow10(-minus_k);
        uint64_t c = sg_tens64[-minus_k - SG_TENS64_LEAST];
        uint32_t xi = (uint32_t)((c - (c >> 25)) >> (40 - beta));
        uint32_t zi = (uint32_t)((c + (c >> 24)) >> (40 - beta));
        if (!(e >= 2 && e <= 3)) xi++;
        uint32_t q = zi / 10;
        if (q * 10 >= xi) { *digits = q; *exp = minus_k + 1; return; }
        q = ((uint32_t)(c >> (39 - beta)) + 1) / 2;
        if ((q & 1) && e == -35) q--;
        else if (q < xi) q++;
        *digits = q; *exp = minus_k;
        return;
    }
    uint32_t f = biased ? fraction | (1u << 23) : fraction;
    bool even = (f & 1) == 0;
    uint32_t two_f = f << 1;
    int minus_k = sg_log10_pow2(e) - 1;
    int beta = e + sg_log2_pow10(-minus_k);
    uint64_t c = sg_tens64[-minus_k - SG_TENS64_LEAST];
    uint32_t delta = (uint32_t)(c >> (63 - beta));
    uint32_t u = (two_f | 1) << beta;
    uint64_t z = (uint64_t)(((unsigned __int128)u * c) >> 32);
    uint32_t zi = (uint32_t)(z >> 32);
    bool z_whole = (uint32_t)z == 0;
    uint32_t q = zi / 100;
    uint32_t r = zi - q * 100;
    if (r < delta) {
        if (r == 0 && z_whole && !even) { q--; r = 100; goto small; }
    } else if (r > delta) {
        goto small;
    } else {
        uint64_t p = (uint64_t)(two_f - 1) * c;
        bool parity = (p >> (64 - beta)) & 1;
        bool whole = (uint32_t)(p >> (32 - beta)) == 0;
        if (!(parity | (whole & even))) goto small;
    }
    *digits = q; *exp = minus_k + 2;
    return;
small:
    q *= 10;
    {
        uint32_t dist = r - (delta / 2) + 5;
        bool approx_parity = ((dist ^ 5) & 1) != 0;
        bool divisible = dist % 10 == 0;
        q += dist / 10;
        if (divisible) {
            uint64_t p = (uint64_t)two_f * c;
            bool parity = (p >> (64 - beta)) & 1;
            bool whole = (uint32_t)(p >> (32 - beta)) == 0;
            if (parity != approx_parity) q--;
            else if ((q & 1) && whole) q--;
        }
    }
    *digits = q; *exp = minus_k + 1;
}

static void sg_dragon(double v, bool single, uint64_t* digits, int* exp) {
    if (single) {
        float f = (float)v;
        uint32_t bits;
        memcpy(&bits, &f, 4);
        sg_dragon32(bits & 0x7fffffffu, digits, exp);
    } else {
        uint64_t bits;
        memcpy(&bits, &v, 8);
        sg_dragon64(bits & 0x7fffffffffffffffULL, digits, exp);
    }
}

#if defined(SG_NEAR_DIGITS)
/* Seventeen digits that give a `double` back, zeros at their end where fewer do, and the power of ten they are times:
   those `sg_dragon` finds, with one long multiplication and with next to no branch that the number decides (choice
   4380). The number is `x * 2^e`, and `10^-d` brings its last bit to between 1 and 10, so what may be written is a
   step of ten wide at most: the multiple of ten beside the number where it lies nearer than half its last bit, and
   the nearest whole number otherwise. `at` is how far past the multiple of ten below it the number lies and `half`
   is half its last bit, both with 60 bits of fraction. `false` for what lies too near an edge for the bits kept here
   to say, and for a power of two and a number below the least exponent, whose neighbours lie otherwise. */
static bool sg_near_digits(uint64_t bits, uint64_t* out, int* exp) {
    uint64_t fraction = bits & ((1ULL << 52) - 1);
    int biased = (int)(bits >> 52 & 0x7ff);
    if (biased == 0 || biased == 0x7ff || fraction == 0) return false;
    int e = biased - 1075;
    int d = sg_log10_pow2(e);
    int shift = e + sg_log2_pow10(-d) + 1;
    const unsigned long long* tens = sg_tens128[-d - SG_TENS128_LEAST];
    uint64_t x = (fraction | 1ULL << 52) << shift;
    unsigned __int128 z = (unsigned __int128)x * tens[0] + (((unsigned __int128)x * tens[1]) >> 64);
    uint64_t whole = (uint64_t)(z >> 64), part = (uint64_t)z;
    uint64_t last = whole % 10;
    uint64_t at = last << 60 | part >> 4;
    uint64_t half = tens[0] >> (5 - shift);
    uint64_t left = (10ULL << 60) - at;
    if ((at - half + 4 < 8) | (left - half + 4 < 8) | (part - (1ULL << 63) + 4 < 8)) return false;
    /* Seventeen digits, zeros at the end where fewer say it. */
    uint64_t digits = whole + (part >> 63);
    digits = at < half ? whole - last : digits;
    digits = left < half ? whole - last + 10 : digits;
    bool fewer = digits < 10000000000000000ULL;
    *out = fewer ? digits * 10 : digits;
    *exp = d - fewer;
    return true;
}
#endif
