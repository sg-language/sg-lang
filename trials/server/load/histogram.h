/* What the programs of this folder keep of the time of an answer. */

#include <math.h>
#include <stdint.h>
#include <time.h>

/* ---- time */

static int64_t now_ns(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return (int64_t)t.tv_sec * 1000000000 + t.tv_nsec;
}

/* ---- the histogram: below 512 ns each nanosecond, above it 256 steps for each power of two, so a
   value is kept to 0.4% at worst, up to 2^40 ns. */

#define SUB 512
#define STEPS 256
#define BUCKETS (SUB + 40 * STEPS)
typedef struct {
    uint64_t counts[BUCKETS];
    uint64_t total, max;
    double sum;
} histogram;

static int bucket(uint64_t v) {
    if (v < SUB) return (int)v;
    int e = 63 - __builtin_clzll(v) - 8; /* v >> e lies in [256, 512) */
    int i = SUB + (e - 1) * STEPS + (int)(v >> e) - STEPS;
    return i < BUCKETS ? i : BUCKETS - 1;
}

static uint64_t bucket_value(int i) {
    if (i < SUB) return (uint64_t)i;
    int e = (i - SUB) / STEPS + 1;
    uint64_t m = (uint64_t)((i - SUB) % STEPS + STEPS);
    return m << e;
}

static void record(histogram* h, uint64_t ns) {
    h->counts[bucket(ns)]++;
    h->total++;
    h->sum += (double)ns;
    if (ns > h->max) h->max = ns;
}

static void add_histogram(histogram* to, const histogram* h) {
    for (int b = 0; b < BUCKETS; b++) to->counts[b] += h->counts[b];
    to->total += h->total;
    to->sum += h->sum;
    if (h->max > to->max) to->max = h->max;
}

static double percentile(const histogram* h, double p) {
    if (h->total == 0) return 0;
    uint64_t want = (uint64_t)ceil(p / 100.0 * (double)h->total);
    if (want == 0) want = 1;
    uint64_t seen = 0;
    for (int i = 0; i < BUCKETS; i++) {
        seen += h->counts[i];
        if (seen >= want) return (double)bucket_value(i) / 1000.0;
    }
    return (double)h->max / 1000.0;
}
