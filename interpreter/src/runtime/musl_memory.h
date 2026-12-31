/* Memory where the C library is not glibc: musl, which a program with nothing outside it is linked with. In front of the part of
   mimalloc that takes and gives back blocks (`mimalloc.rs`), so a program has it where it has mimalloc, and only on Linux without glibc.

   Two things of musl are slow, and SG's lists, maps and texts stand on both (choice 4595):

   - Its functions for memory are the shortest that are right. `memmove` goes backwards a word at a time, `memcmp` goes a byte
     at a time, and on x86-64 `memcpy` starts each copy with `rep movsq`: an `insert` in the middle of a long list took 25 times as
     long as with glibc, a comparison of two texts four times. The first part has these functions, and the linker takes them in place
     of musl's.
   - Its `malloc` maps each large block when it is asked for and gives it back to the system when it is let go of, so each page
     of it is taken from the system anew: `add` on a list took ten times as long. The second part has the blocks that `sg_grown`
     in `core.c` asks glibc for where there is one (choice 4079). */
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>

/* ---------------------------------------------------- the functions for memory */
#if defined(__x86_64__) || defined(__aarch64__)
/* Sixteen bytes at a time, which both processors have, and on x86-64 thirty-two for long ones where the processor has AVX2. A
   piece whose length is between two of these is read as two that overlap, so nothing goes byte by byte, and all that is
   written has been read before, so that `memcpy` and `memmove` are one.

   `SG_KEEP(p)` in a loop stops the C compiler from finding out that it copies or fills, and calling the function it is in for it. */
typedef uint8_t sg_b16 __attribute__((vector_size(16), aligned(1), may_alias));
typedef uint64_t sg_b8 __attribute__((aligned(1), may_alias));
typedef uint32_t sg_b4 __attribute__((aligned(1), may_alias));
typedef uint16_t sg_b2 __attribute__((aligned(1), may_alias));
#define SG_GET(T, p) (*(const T*)(const void*)(p))
#define SG_PUT(T, p, v) (*(T*)(void*)(p) = (v))
#define SG_KEEP(p) __asm__("" : "+r"(p))
/* Each has a name of SG's own for the C compiler and C's for the linker: a function that the compiler takes for C's
   `memcmp` is one it knows better than its body, and it made two of these into calls of each other. `tests/musl_memory.c` leaves C's
   names out. */
#ifdef SG_MEMORY_APART
#define SG_MEMORY(type, name, takes) type sg_own_##name takes
#else
#define SG_MEMORY(type, name, takes) type sg_own_##name takes __asm__(#name); type sg_own_##name takes
#endif
#if defined(__x86_64__)
#include <immintrin.h>
typedef uint8_t sg_b32 __attribute__((vector_size(32), aligned(1), may_alias));
#define SG_WIDE __attribute__((target("avx2"), noinline))
static int sg_wide_known;
__attribute__((noinline, cold)) static int sg_wide_ask(void) {
    __builtin_cpu_init();
    int known = __builtin_cpu_supports("avx2") ? 2 : 1;
    __atomic_store_n(&sg_wide_known, known, __ATOMIC_RELAXED);
    return known;
}
static inline int sg_wide(void) {
    int known = __atomic_load_n(&sg_wide_known, __ATOMIC_RELAXED);
    return (known ? known : sg_wide_ask()) == 2;
}
/* Which of sixteen bytes are equal: a bit for each. */
typedef __m128i sg_v16;
typedef uint32_t sg_mask;
#define SG_LOAD(p) _mm_loadu_si128((const __m128i*)(const void*)(p))
#define SG_SAME(a, b) _mm_cmpeq_epi8(a, b)
#define SG_ANY(a, b) _mm_or_si128(a, b)
#define SG_MASK(a) ((uint32_t)_mm_movemask_epi8(a))
#define SG_ALL(byte) _mm_set1_epi8((char)(byte))
#define SG_OTHERS(mask) ((mask) ^ 0xffffu)
#define SG_FIRST(mask) ((size_t)__builtin_ctz(mask))
#define SG_BITS 1
#else
#include <arm_neon.h>
/* The same with four bits for each, which is what the processor makes at once. */
typedef uint8x16_t sg_v16;
typedef uint64_t sg_mask;
#define SG_LOAD(p) vld1q_u8(p)
#define SG_SAME(a, b) vceqq_u8(a, b)
#define SG_ANY(a, b) vorrq_u8(a, b)
#define SG_MASK(a) vget_lane_u64(vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(a), 4)), 0)
#define SG_ALL(byte) vdupq_n_u8((uint8_t)(byte))
#define SG_OTHERS(mask) (~(mask))
#define SG_FIRST(mask) ((size_t)__builtin_ctzll(mask) >> 2)
#define SG_BITS 4
#endif

/* More than eight times `L` bytes, four pieces of `L` at a time, the pieces at multiples of `L` where it matters more. That is
   where they are written, but for a copy forward on 64-bit Arm, where it is where they are read: items of a list that go
   down by one were copied 1.1 times and texts 1.7 times as long the other way on a Neoverse N2, and 1.5 to 1.8 times on
   x86-64 this way. The ends are read before anything is written. */
#if defined(__x86_64__)
#define SG_LEADS(d, s) (d)
#else
#define SG_LEADS(d, s) (s)
#endif
#define SG_FORWARD(V, L)                                                                                               \
    V last0 = SG_GET(V, s + n - L), last1 = SG_GET(V, s + n - 2 * L), last2 = SG_GET(V, s + n - 3 * L);                \
    V last3 = SG_GET(V, s + n - 4 * L), head = SG_GET(V, s);                                                           \
    uint8_t *first = d, *end = d + n;                                                                                  \
    size_t skip = L - ((uintptr_t)SG_LEADS(d, s) & (L - 1));                                                           \
    d += skip, s += skip, n -= skip;                                                                                   \
    for (; n > 4 * L; n -= 4 * L, d += 4 * L, s += 4 * L) {                                                            \
        V a = SG_GET(V, s), b = SG_GET(V, s + L), c = SG_GET(V, s + 2 * L), e = SG_GET(V, s + 3 * L);                  \
        SG_PUT(V, d, a), SG_PUT(V, d + L, b), SG_PUT(V, d + 2 * L, c), SG_PUT(V, d + 3 * L, e);                        \
        SG_KEEP(d);                                                                                                    \
    }                                                                                                                  \
    SG_PUT(V, end - 4 * L, last3), SG_PUT(V, end - 3 * L, last2), SG_PUT(V, end - 2 * L, last1);                       \
    SG_PUT(V, end - L, last0), SG_PUT(V, first, head)
/* Backward each piece is written before the next below it is read, and the compiler may not put them in another order: with the
   writes going up inside each turn an item put into a list took 1.2 times as long on a Xeon and a Neoverse V3. */
#define SG_STEP(V, at) SG_PUT(V, d + (at), SG_GET(V, s + (at))); __asm__("" : : : "memory")
#define SG_BACKWARD(V, L)                                                                                              \
    V head0 = SG_GET(V, s), head1 = SG_GET(V, s + L), head2 = SG_GET(V, s + 2 * L), head3 = SG_GET(V, s + 3 * L);      \
    V tail = SG_GET(V, s + n - L);                                                                                     \
    uint8_t *first = d, *end = d + n;                                                                                  \
    size_t skip = (uintptr_t)end & (L - 1);                                                                            \
    d = end - skip, s += n - skip, n -= skip;                                                                          \
    for (; n > 4 * L; n -= 4 * L) {                                                                                    \
        d -= 4 * L, s -= 4 * L;                                                                                        \
        SG_STEP(V, 3 * L); SG_STEP(V, 2 * L); SG_STEP(V, L); SG_STEP(V, 0);                                            \
    }                                                                                                                  \
    SG_PUT(V, first + 3 * L, head3), SG_PUT(V, first + 2 * L, head2), SG_PUT(V, first + L, head1);                     \
    SG_PUT(V, first, head0), SG_PUT(V, end - L, tail)
#if defined(__x86_64__)
SG_WIDE static void sg_forward_wide(uint8_t* d, const uint8_t* s, size_t n) { SG_FORWARD(sg_b32, 32); }
SG_WIDE static void sg_backward_wide(uint8_t* d, const uint8_t* s, size_t n) { SG_BACKWARD(sg_b32, 32); }
#endif
__attribute__((noinline)) static void* sg_copy_long(void* to, const void* from, size_t n) {
    uint8_t* d = to;
    const uint8_t* s = from;
    /* Forwards but where the start of what is written lies in what is still to be read. */
    bool forward = (uintptr_t)d - (uintptr_t)s >= n;
#if defined(__x86_64__)
    if (n >= 256 && sg_wide()) {
        if (forward) sg_forward_wide(d, s, n);
        else sg_backward_wide(d, s, n);
        return to;
    }
#endif
    if (forward) {
        SG_FORWARD(sg_b16, 16);
    } else {
        SG_BACKWARD(sg_b16, 16);
    }
    return to;
}
__attribute__((always_inline)) static inline void* sg_copy(void* to, const void* from, size_t n) {
    uint8_t* d = to;
    const uint8_t* s = from;
    if (n <= 16) {
        if (n >= 8) {
            uint64_t a = SG_GET(sg_b8, s), b = SG_GET(sg_b8, s + n - 8);
            SG_PUT(sg_b8, d, a), SG_PUT(sg_b8, d + n - 8, b);
        } else if (n >= 4) {
            uint32_t a = SG_GET(sg_b4, s), b = SG_GET(sg_b4, s + n - 4);
            SG_PUT(sg_b4, d, a), SG_PUT(sg_b4, d + n - 4, b);
        } else if (n >= 2) {
            uint16_t a = SG_GET(sg_b2, s), b = SG_GET(sg_b2, s + n - 2);
            SG_PUT(sg_b2, d, a), SG_PUT(sg_b2, d + n - 2, b);
        } else if (n) {
            *d = *s;
        }
        return to;
    }
    if (n > 128) return sg_copy_long(to, from, n);
    sg_b16 a = SG_GET(sg_b16, s), z = SG_GET(sg_b16, s + n - 16);
    if (n > 32) {
        sg_b16 b = SG_GET(sg_b16, s + 16), y = SG_GET(sg_b16, s + n - 32);
        if (n > 64) {
            sg_b16 c = SG_GET(sg_b16, s + 32), e = SG_GET(sg_b16, s + 48), w = SG_GET(sg_b16, s + n - 64), x = SG_GET(sg_b16, s + n - 48);
            SG_PUT(sg_b16, d + 32, c), SG_PUT(sg_b16, d + 48, e), SG_PUT(sg_b16, d + n - 64, w), SG_PUT(sg_b16, d + n - 48, x);
        }
        SG_PUT(sg_b16, d + 16, b), SG_PUT(sg_b16, d + n - 32, y);
    }
    SG_PUT(sg_b16, d, a), SG_PUT(sg_b16, d + n - 16, z);
    return to;
}
SG_MEMORY(void*, memmove, (void* to, const void* from, size_t n)) { return sg_copy(to, from, n); }
SG_MEMORY(void*, memcpy, (void* to, const void* from, size_t n)) { return sg_copy(to, from, n); }

#define SG_FILL(V, L)                                                                                                  \
    V v = (V){0} + (uint8_t)byte;                                                                                      \
    uint8_t* end = d + n;                                                                                              \
    SG_PUT(V, d, v), SG_PUT(V, end - L, v), SG_PUT(V, end - 2 * L, v), SG_PUT(V, end - 3 * L, v), SG_PUT(V, end - 4 * L, v); \
    for (d += L - ((uintptr_t)d & (L - 1)); (size_t)(end - d) > 4 * L; d += 4 * L) {                                   \
        SG_PUT(V, d, v), SG_PUT(V, d + L, v), SG_PUT(V, d + 2 * L, v), SG_PUT(V, d + 3 * L, v);                        \
        SG_KEEP(d);                                                                                                    \
    }
#if defined(__x86_64__)
SG_WIDE static void sg_fill_wide(uint8_t* d, int byte, size_t n) { SG_FILL(sg_b32, 32) }
#endif
__attribute__((noinline)) static void* sg_fill_long(void* to, int byte, size_t n) {
    uint8_t* d = to;
#if defined(__x86_64__)
    if (n >= 256 && sg_wide()) {
        sg_fill_wide(d, byte, n);
        return to;
    }
#endif
    SG_FILL(sg_b16, 16)
    return to;
}
SG_MEMORY(void*, memset, (void* to, int byte, size_t n)) {
    uint8_t* d = to;
    if (n > 128) return sg_fill_long(to, byte, n);
    if (n >= 16) {
        sg_b16 v = (sg_b16){0} + (uint8_t)byte;
        SG_PUT(sg_b16, d, v), SG_PUT(sg_b16, d + n - 16, v);
        if (n > 32) {
            SG_PUT(sg_b16, d + 16, v), SG_PUT(sg_b16, d + n - 32, v);
            if (n > 64) SG_PUT(sg_b16, d + 32, v), SG_PUT(sg_b16, d + 48, v), SG_PUT(sg_b16, d + n - 64, v), SG_PUT(sg_b16, d + n - 48, v);
        }
        return to;
    }
    uint64_t v = (uint8_t)byte * 0x0101010101010101u;
    if (n >= 8) SG_PUT(sg_b8, d, v), SG_PUT(sg_b8, d + n - 8, v);
    else if (n >= 4) SG_PUT(sg_b4, d, (uint32_t)v), SG_PUT(sg_b4, d + n - 4, (uint32_t)v);
    else if (n >= 2) SG_PUT(sg_b2, d, (uint16_t)v), SG_PUT(sg_b2, d + n - 2, (uint16_t)v);
    else if (n) *d = (uint8_t)byte;
    return to;
}

/* How many bytes from the start are equal, as far as whole pieces of four times `L` go. */
#define SG_EQUAL(V, L, IS_ZERO)                                                                                        \
    size_t i = 0;                                                                                                      \
    for (; i + 4 * L <= n; i += 4 * L) {                                                                               \
        V x = (SG_GET(V, a + i) ^ SG_GET(V, b + i)) | (SG_GET(V, a + i + L) ^ SG_GET(V, b + i + L)) |                  \
              (SG_GET(V, a + i + 2 * L) ^ SG_GET(V, b + i + 2 * L)) | (SG_GET(V, a + i + 3 * L) ^ SG_GET(V, b + i + 3 * L)); \
        if (!IS_ZERO(x)) break;                                                                                        \
    }                                                                                                                  \
    return i;
#if defined(__x86_64__)
#define SG_NOTHING(x) _mm256_testz_si256((__m256i)(x), (__m256i)(x))
SG_WIDE static size_t sg_equal_wide(const uint8_t* a, const uint8_t* b, size_t n) { SG_EQUAL(sg_b32, 32, SG_NOTHING) }
#else
#define SG_NOTHING(x) (vmaxvq_u32(vreinterpretq_u32_u8((uint8x16_t)(x))) == 0)
__attribute__((noinline)) static size_t sg_equal_wide(const uint8_t* a, const uint8_t* b, size_t n) { SG_EQUAL(sg_b16, 16, SG_NOTHING) }
#define sg_wide() 1
#endif
static inline int sg_order(uint64_t x, uint64_t y) {
    x = __builtin_bswap64(x), y = __builtin_bswap64(y);
    return x < y ? -1 : x > y;
}
__attribute__((always_inline)) static inline int sg_compare(const void* one, const void* two, size_t n) {
    const uint8_t *a = one, *b = two;
    if (n >= 16) {
        size_t i = __builtin_expect(n >= 128, 0) && sg_wide() ? sg_equal_wide(a, b, n) : 0;
        for (;; i += 16) {
            if (i + 16 > n) {
                if (i == n) return 0;
                i = n - 16;
            }
            sg_mask others = SG_OTHERS(SG_MASK(SG_SAME(SG_LOAD(a + i), SG_LOAD(b + i))));
            if (others) {
                i += SG_FIRST(others);
                return a[i] - b[i];
            }
        }
    }
    if (n >= 8) {
        uint64_t x = SG_GET(sg_b8, a), y = SG_GET(sg_b8, b);
        return x != y ? sg_order(x, y) : sg_order(SG_GET(sg_b8, a + n - 8), SG_GET(sg_b8, b + n - 8));
    }
    if (n >= 4) {
        return sg_order((uint64_t)SG_GET(sg_b4, a) | (uint64_t)SG_GET(sg_b4, a + n - 4) << 32,
                        (uint64_t)SG_GET(sg_b4, b) | (uint64_t)SG_GET(sg_b4, b + n - 4) << 32);
    }
    for (size_t i = 0; i < n; i++) {
        if (a[i] != b[i]) return a[i] - b[i];
    }
    return 0;
}
SG_MEMORY(int, memcmp, (const void* one, const void* two, size_t n)) { return sg_compare(one, two, n); }
/* What the C compiler makes of a `memcmp` that is only asked whether it is 0. */
SG_MEMORY(int, bcmp, (const void* one, const void* two, size_t n)) { return sg_compare(one, two, n); }

#if defined(__x86_64__)
/* From `at`, a multiple of 128, on: the piece of 128 bytes that has `byte`, or the first that ends after `stop`. */
SG_WIDE static const uint8_t* sg_find_wide(const uint8_t* at, uint8_t byte, const uint8_t* stop) {
    sg_b32 all = (sg_b32){0} + byte;
    for (; !stop || at + 128 <= stop; at += 128) {
        __m256i any = (__m256i)((SG_GET(sg_b32, at) == all) | (SG_GET(sg_b32, at + 32) == all) | (SG_GET(sg_b32, at + 64) == all) | (SG_GET(sg_b32, at + 96) == all));
        if (!_mm256_testz_si256(any, any)) break;
    }
    return at;
}
#endif
/* Where the first `byte` is from `from` on, or `stop`, or what lies after it in the last piece looked at. With no `stop` it is known to
   be there. A piece of sixteen bytes at a multiple of sixteen lies in one page of memory, so one that has a byte that may be read may
   be read whole. */
static inline const uint8_t* sg_find(const uint8_t* from, uint8_t byte, const uint8_t* stop) {
    sg_v16 all = SG_ALL(byte);
    size_t before = (uintptr_t)from & 15;
    const uint8_t* at = from - before;
    sg_mask found = SG_MASK(SG_SAME(SG_LOAD(at), all)) >> (before * SG_BITS);
    if (found) return from + SG_FIRST(found);
    at += 16;
    for (int i = 0; i < 4 || ((uintptr_t)at & 127); i++, at += 16) {
        if (stop && at >= stop) return stop;
        found = SG_MASK(SG_SAME(SG_LOAD(at), all));
        if (found) return at + SG_FIRST(found);
    }
#if defined(__x86_64__)
    if (sg_wide()) at = sg_find_wide(at, byte, stop);
#endif
    for (;; at += 64) {
        if (stop && at >= stop) return stop;
        sg_v16 a = SG_SAME(SG_LOAD(at), all), b = SG_SAME(SG_LOAD(at + 16), all), c = SG_SAME(SG_LOAD(at + 32), all), d = SG_SAME(SG_LOAD(at + 48), all);
        if (!SG_MASK(SG_ANY(SG_ANY(a, b), SG_ANY(c, d)))) continue;
        if ((found = SG_MASK(a))) return at + SG_FIRST(found);
        if ((found = SG_MASK(b))) return at + 16 + SG_FIRST(found);
        if ((found = SG_MASK(c))) return at + 32 + SG_FIRST(found);
        return at + 48 + SG_FIRST(SG_MASK(d));
    }
}
SG_MEMORY(void*, memchr, (const void* from, int byte, size_t n)) {
    if (n == 0) return NULL;
    /* Some ask with a length that goes past the last address, for a byte that is known to be there. */
    uintptr_t last;
    if (__builtin_add_overflow((uintptr_t)from, n, &last)) last = UINTPTR_MAX;
    const uint8_t* stop = (const uint8_t*)last;
    const uint8_t* at = sg_find(from, (uint8_t)byte, stop);
    return at < stop ? (void*)(uintptr_t)at : NULL;
}
SG_MEMORY(size_t, strlen, (const char* text)) { return (size_t)(sg_find((const uint8_t*)text, 0, NULL) - (const uint8_t*)text); }
#endif

/* ------------------------------------------------------------ the large blocks */
#if defined(__linux__)
#include <pthread.h>
#include <sys/mman.h>
#ifndef MREMAP_MAYMOVE
/* The header shows it only to a file that asks for what is GNU's before its first header, and here others came before. */
#define MREMAP_MAYMOVE 1
void* mremap(void* at, size_t length, size_t to, int flags, ...);
#endif
/* Each is a mapping of its own, whole pages, with its length in front of it. One that is let go of is kept, up to 64 MB of them, as glibc
   keeps as much, and the next is cut from it; one that grows takes what is kept right after it, or the system moves its pages
   (`mremap`), so that nothing is copied. */
#define SG_LARGE_HEAD ((size_t)64)
#define SG_LARGE_KEPT ((size_t)64 << 20)
#define SG_LARGE_PLACES 16
static struct {
    char* at;
    size_t length;
} sg_large_kept[SG_LARGE_PLACES];
static size_t sg_large_held;
static pthread_mutex_t sg_large_lock = PTHREAD_MUTEX_INITIALIZER;
static inline size_t* sg_large_length(char* at) { return (size_t*)(void*)at; }
/* The pages for `size` bytes and the head, of 64 KB where the system has those; 0 where there is no such number. */
static inline size_t sg_large_pages(size_t size) {
    size_t length = (size + SG_LARGE_HEAD + 65535) & ~(size_t)65535;
    return length < size ? 0 : length;
}
void* sg_large_new(size_t size) {
    size_t length = sg_large_pages(size);
    if (length == 0) return NULL;
    char* at = NULL;
    if (__atomic_load_n(&sg_large_held, __ATOMIC_RELAXED) >= length) {
        /* The shortest that is long enough. */
        int best = -1;
        pthread_mutex_lock(&sg_large_lock);
        for (int i = 0; i < SG_LARGE_PLACES; i++) {
            if (sg_large_kept[i].length >= length && (best < 0 || sg_large_kept[i].length < sg_large_kept[best].length)) best = i;
        }
        if (best >= 0) {
            at = sg_large_kept[best].at;
            sg_large_kept[best].at += length;
            sg_large_kept[best].length -= length;
            __atomic_store_n(&sg_large_held, sg_large_held - length, __ATOMIC_RELAXED);
        }
        pthread_mutex_unlock(&sg_large_lock);
    }
    if (!at) {
        at = mmap(NULL, length, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
        if (at == MAP_FAILED) return NULL;
    }
    *sg_large_length(at) = length;
    return at + SG_LARGE_HEAD;
}
void sg_large_free(void* block) {
    if (!block) return;
    char* at = (char*)block - SG_LARGE_HEAD;
    size_t length = *sg_large_length(at);
    pthread_mutex_lock(&sg_large_lock);
    /* One with what is kept on either side of it. */
    int place = -1;
    for (int i = 0; i < SG_LARGE_PLACES; i++) {
        if (sg_large_kept[i].length == 0) continue;
        bool before = sg_large_kept[i].at + sg_large_kept[i].length == at;
        if (!before && at + length != sg_large_kept[i].at) continue;
        if (before) at = sg_large_kept[i].at;
        length += sg_large_kept[i].length;
        __atomic_store_n(&sg_large_held, sg_large_held - sg_large_kept[i].length, __ATOMIC_RELAXED);
        sg_large_kept[i].length = 0;
    }
    for (int i = 0; i < SG_LARGE_PLACES && place < 0; i++) {
        if (sg_large_kept[i].length == 0) place = i;
    }
    bool keeps = place >= 0 && length <= SG_LARGE_KEPT - sg_large_held;
    if (keeps) {
        sg_large_kept[place].at = at;
        sg_large_kept[place].length = length;
        __atomic_store_n(&sg_large_held, sg_large_held + length, __ATOMIC_RELAXED);
    }
    pthread_mutex_unlock(&sg_large_lock);
    if (!keeps) munmap(at, length);
}
void* sg_large_again(void* block, size_t size) {
    char* at = (char*)block - SG_LARGE_HEAD;
    size_t had = *sg_large_length(at), length = sg_large_pages(size);
    if (length == 0) return NULL;
    if (length <= had && length >= had / 2) return block;
    if (length > had && __atomic_load_n(&sg_large_held, __ATOMIC_RELAXED) >= length - had) {
        size_t more = length - had;
        bool grown = false;
        pthread_mutex_lock(&sg_large_lock);
        for (int i = 0; i < SG_LARGE_PLACES && !grown; i++) {
            if (sg_large_kept[i].length < more || sg_large_kept[i].at != at + had) continue;
            sg_large_kept[i].at += more;
            sg_large_kept[i].length -= more;
            __atomic_store_n(&sg_large_held, sg_large_held - more, __ATOMIC_RELAXED);
            grown = true;
        }
        pthread_mutex_unlock(&sg_large_lock);
        if (grown) {
            *sg_large_length(at) = length;
            return block;
        }
    }
    char* moved = mremap(at, had, length, MREMAP_MAYMOVE);
    if (moved != MAP_FAILED) {
        *sg_large_length(moved) = length;
        return moved + SG_LARGE_HEAD;
    }
    /* The system moves no two mappings as one, which a block cut from two that lay side by side may be. */
    void* other = sg_large_new(size);
    if (!other) return NULL;
    memcpy(other, block, (had < length ? had : length) - SG_LARGE_HEAD);
    sg_large_free(block);
    return other;
}
#endif
