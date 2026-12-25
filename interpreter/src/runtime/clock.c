/* Only in the tests (`-DSG_TEST_SLEEPS=ms`): a sleep of the machine, made up. The monotonic clock
   stands still for `ms` milliseconds from 100 ms after it is first read, as it does on Linux and
   macOS while the machine sleeps, and goes on that much behind after (`tests/clock/asleep.sg`). */
#ifdef SG_TEST_SLEEPS
static int64_t sg_asleep_from = 0;
static inline int64_t sg_asleep(int64_t t) {
    int64_t from = __atomic_load_n(&sg_asleep_from, __ATOMIC_ACQUIRE);
    if (from == 0) {
        int64_t none = 0;
        from = t + 100000000;
        if (!__atomic_compare_exchange_n(&sg_asleep_from, &none, from, false, __ATOMIC_ACQ_REL, __ATOMIC_ACQUIRE)) from = none;
    }
    int64_t slept = t < from ? 0 : t - from;
    int64_t most = (int64_t)(SG_TEST_SLEEPS) * 1000000;
    return t - (slept < most ? slept : most);
}
#define SG_ASLEEP(t) sg_asleep(t)
#else
#define SG_ASLEEP(t) (t)
#endif
#if defined(_WIN32)
/* Windows: `QueryPerformanceCounter`, and `GetSystemTimePreciseAsFileTime` in units of 100 ns
   since 1601. */
#define CLOCK_MONOTONIC 1
#define CLOCK_REALTIME 0
static inline int64_t sg_clock(int id) {
    if (id == CLOCK_REALTIME) {
        FILETIME t;
        GetSystemTimePreciseAsFileTime(&t);
        int64_t units = (int64_t)(((uint64_t)t.dwHighDateTime << 32) | t.dwLowDateTime);
        return (units - INT64_C(116444736000000000)) * 100;
    }
    static int64_t frequency = 0;
    if (!frequency) {
        LARGE_INTEGER f;
        QueryPerformanceFrequency(&f);
        __atomic_store_n(&frequency, f.QuadPart, __ATOMIC_RELAXED);
    }
    LARGE_INTEGER count;
    QueryPerformanceCounter(&count);
    int64_t hz = __atomic_load_n(&frequency, __ATOMIC_RELAXED);
    int64_t whole = count.QuadPart / hz, part = count.QuadPart % hz;
    return whole * 1000000000 + part * 1000000000 / hz;
}
static inline int64_t sg_monotonic(void) { return SG_ASLEEP(sg_clock(CLOCK_MONOTONIC)); }
/* `System.wallSeconds()`: `GetSystemTimeAsFileTime` keeps the time of the last tick of the
   system's clock, read for nothing. */
static inline int64_t sg_wall_seconds(void) {
    FILETIME t;
    GetSystemTimeAsFileTime(&t);
    int64_t units = (int64_t)(((uint64_t)t.dwHighDateTime << 32) | t.dwLowDateTime);
    return (units - INT64_C(116444736000000000)) / 10000000;
}
#else
#include <time.h>
static inline int64_t sg_clock(clockid_t id) {
    struct timespec t;
    clock_gettime(id, &t);
    return (int64_t)t.tv_sec * 1000000000 + t.tv_nsec;
}
/* `System.monotonic()`: on macOS `CLOCK_UPTIME_RAW`, which stops while the machine sleeps, as
   Linux's `CLOCK_MONOTONIC` and Rust's `Instant`, read in nanoseconds without a `timespec`: 0.105 s
   for 10,000,000 reads where `CLOCK_MONOTONIC` took 0.184 (choice 1674). */
#if defined(__APPLE__)
static inline int64_t sg_monotonic(void) { return SG_ASLEEP((int64_t)clock_gettime_nsec_np(CLOCK_UPTIME_RAW)); }
#else
static inline int64_t sg_monotonic(void) { return SG_ASLEEP(sg_clock(CLOCK_MONOTONIC)); }
#endif
/* `System.wallSeconds()`: on Linux the clock the kernel keeps at its last tick, read without the
   counter of the processor, which costs much in a virtual machine (an HTTP server reads it for
   the `Date` of each answer: 2% of its time, choice 1786); `time` elsewhere. */
#if defined(__linux__)
#ifndef CLOCK_REALTIME_COARSE
#define CLOCK_REALTIME_COARSE 5
#endif
static inline int64_t sg_wall_seconds(void) { return sg_clock(CLOCK_REALTIME_COARSE) / 1000000000; }
#else
static inline int64_t sg_wall_seconds(void) { return (int64_t)time(NULL); }
#endif
#endif
