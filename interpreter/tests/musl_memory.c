/* The functions for memory and the large blocks of `src/runtime/musl_memory.h` (choice 4595), held to what plain loops give.
   `tests/musl.rs` compiles this with the compiler of the system, under names of their own, and runs it. Its exit code is 0 where
   all is right; else it says what was not. */
#define SG_MEMORY_APART
#include "../src/runtime/musl_memory.h"
#include <stdio.h>
#include <stdlib.h>
#include <sys/mman.h>
#include <unistd.h>

static uint32_t turns = 2463534242u;
static uint32_t any(uint32_t below) {
    turns ^= turns << 13, turns ^= turns >> 17, turns ^= turns << 5;
    return turns % below;
}
#define WRONG(...) (fprintf(stderr, "wrong: " __VA_ARGS__), fputc('\n', stderr), exit(1))
static int sign(int n) { return (n > 0) - (n < 0); }

#if defined(__x86_64__) || defined(__aarch64__)
#define ROOM ((size_t)1 << 16)
/* Memory with a page on either side that may not be touched, so that a byte read or written outside ends the program. */
static uint8_t* fenced(void) {
    size_t page = (size_t)sysconf(_SC_PAGESIZE);
    uint8_t* at = mmap(NULL, ROOM + 2 * page, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, -1, 0);
    if (at == MAP_FAILED || mprotect(at, page, PROT_NONE) != 0 || mprotect(at + page + ROOM, page, PROT_NONE) != 0) WRONG("no memory");
    return at + page;
}
/* Somewhere in the room for `n` bytes: at its start, at its end, or between. */
static size_t place(size_t n) {
    size_t left = ROOM - n, near = any(70);
    if (near > left) near = left;
    return any(3) == 0 ? near : any(2) ? left - near : any((uint32_t)left + 1);
}
static void functions(void) {
    uint8_t *one = fenced(), *two = fenced(), *held = malloc(ROOM), *was = malloc(ROOM);
    for (size_t turn = 0; turn < 60000; turn++) {
        size_t n = turn < 6000 ? turn / 10 : any(20) == 0 ? any(60000) : any(1200);
        size_t from = place(n), to = place(n);
        for (int i = 0; i < 40; i++) one[any(ROOM)] = (uint8_t)any(256);
        /* A copy, from one memory to the other. */
        memcpy(held, two, ROOM);
        for (size_t i = 0; i < n; i++) held[to + i] = one[from + i];
        if (sg_own_memcpy(two + to, one + from, n) != two + to || memcmp(two, held, ROOM) != 0) WRONG("memcpy of %zu from %zu to %zu", n, from, to);
        /* A copy onto itself, near where it was. */
        size_t near = from + any(400);
        near = near < 200 ? 0 : near - 200;
        if (near + n > ROOM) near = ROOM - n;
        memcpy(was, two, ROOM), memcpy(held, two, ROOM);
        for (size_t i = 0; i < n; i++) held[near + i] = was[from + i];
        if (sg_own_memmove(two + near, two + from, n) != two + near || memcmp(two, held, ROOM) != 0) WRONG("memmove of %zu from %zu to %zu", n, from, near);
        /* Two that are equal, and then differ in one byte, or in two. */
        sg_own_memcpy(two + to, one + from, n);
        if (sg_own_memcmp(two + to, one + from, n) != 0 || sg_own_bcmp(two + to, one + from, n) != 0) WRONG("memcmp of %zu that are equal", n);
        if (n > 0) {
            size_t at = any((uint32_t)n), after = at + any((uint32_t)(n - at));
            two[to + after] ^= 0x91, two[to + at] = (uint8_t)(one[from + at] + 1 + any(255));
            int says = sg_own_memcmp(two + to, one + from, n), is = two[to + at] - one[from + at];
            if (sign(says) != sign(is) || sg_own_bcmp(two + to, one + from, n) == 0) WRONG("memcmp of %zu that differ at %zu: %d for %d", n, at, says, is);
        }
        /* A fill. */
        int byte = (int)any(1000) - 500;
        memcpy(held, two, ROOM);
        for (size_t i = 0; i < n; i++) held[to + i] = (uint8_t)byte;
        if (sg_own_memset(two + to, byte, n) != two + to || memcmp(two, held, ROOM) != 0) WRONG("memset of %zu at %zu", n, to);
        /* The first of a byte: none, one behind the end, and one or two within. */
        uint8_t mark = (uint8_t)(byte + 1);
        if (sg_own_memchr(two + to, mark, n) != NULL) WRONG("memchr of %zu finds what is not there", n);
        if (to + n < ROOM) two[to + n] = mark;
        if (to > 0) two[to - 1] = mark;
        if (sg_own_memchr(two + to, mark, n) != NULL) WRONG("memchr of %zu finds what lies outside", n);
        if (n > 0) {
            size_t at = any((uint32_t)n);
            two[to + at] = mark, two[to + at + any((uint32_t)(n - at))] = mark;
            if (sg_own_memchr(two + to, mark + 256, n) != two + to + at) WRONG("memchr of %zu does not find %zu", n, at);
            if (sg_own_memchr(two + to, mark, SIZE_MAX) != two + to + at) WRONG("memchr with no end does not find %zu", at);
            /* A text that ends there. */
            sg_own_memset(two + to, 'a' + (int)any(20), n), two[to + at] = 0;
            if (sg_own_strlen((char*)two + to) != at) WRONG("strlen of %zu gives %zu", at, sg_own_strlen((char*)two + to));
        }
    }
    free(held), free(was);
}
#else
static void functions(void) {}
#endif

#if defined(__linux__)
/* Blocks that are taken, grown, made shorter and let go of on several threads, each holding what was written into it. */
#define BLOCKS 12
typedef struct {
    uint64_t* at;
    size_t length;
    uint64_t of;
} block;
static void look(block* b, const char* after) {
    for (size_t i = 0; i < b->length; i += 509) if (b->at[i] != b->of + i) WRONG("a block of %zu lost what it held after %s", b->length, after);
    if (b->length && b->at[b->length - 1] != b->of + b->length - 1) WRONG("a block of %zu lost its end after %s", b->length, after);
}
static void fill(block* b, size_t from) {
    for (size_t i = from; i < b->length; i += 1) b->at[i] = b->of + i;
}
static void* blocks(void* given) {
    uint32_t mine = (uint32_t)(uintptr_t)given * 2654435761u | 1;
    block held[BLOCKS] = { 0 };
    for (int turn = 0; turn < 1500; turn++) {
        mine ^= mine << 13, mine ^= mine >> 17, mine ^= mine << 5;
        block* b = &held[mine % BLOCKS];
        size_t length = (mine >> 8) % (turn % 50 == 0 ? 3000000 : 90000) + 1;
        if (!b->at) {
            *b = (block){ sg_large_new(length * 8), length, (uint64_t)mine << 32 };
            if (!b->at) WRONG("no memory");
            if ((uintptr_t)b->at % 16 != 0) WRONG("a block at %p", (void*)b->at);
            fill(b, 0);
        } else if (mine >> 30) {
            size_t had = b->length;
            uint64_t* at = sg_large_again(b->at, length * 8);
            if (!at) WRONG("no memory");
            b->at = at, b->length = length;
            if (had < length) fill(b, had);
            look(b, "it changed its length");
        } else {
            look(b, "the others changed");
            sg_large_free(b->at);
            b->at = NULL;
        }
    }
    for (int i = 0; i < BLOCKS; i++) if (held[i].at) look(&held[i], "all"), sg_large_free(held[i].at);
    return NULL;
}
static void large(void) {
    pthread_t threads[4];
    for (uintptr_t i = 0; i < 4; i++) if (pthread_create(&threads[i], NULL, blocks, (void*)(i + 1)) != 0) WRONG("no thread");
    for (int i = 0; i < 4; i++) pthread_join(threads[i], NULL);
    sg_large_free(NULL);
    size_t kept = 0;
    for (int i = 0; i < SG_LARGE_PLACES; i++) kept += sg_large_kept[i].length;
    if (kept != sg_large_held || kept > SG_LARGE_KEPT) WRONG("%zu bytes are kept, %zu are told", kept, sg_large_held);
    if (sg_large_new(SIZE_MAX - 100) || sg_large_new(SIZE_MAX / 2)) WRONG("a block of a length there is not");
    block b = { sg_large_new(800000), 100000, 7 };
    fill(&b, 0);
    if (sg_large_again(b.at, SIZE_MAX - 100) || sg_large_again(b.at, SIZE_MAX / 2)) WRONG("a block grew to a length there is not");
    look(&b, "it could not grow");
    sg_large_free(b.at);
}
#else
static void large(void) {}
#endif

int main(void) {
    functions();
    large();
    puts("right");
    return 0;
}
