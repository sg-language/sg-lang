/* The pages mimalloc asks Linux for, in front of the part of it that asks (`prim/`), whose files stay as they are (choice 4436).

   mimalloc asks for huge pages, of 2 MB, for all of the 1 GB it reserves at first. With them, large maps and
   sorts are quicker, since the processor finds a page in its table more often. But it gives each thread a page of its own for
   each size of block, of 64 KB for blocks up to 10 KB and of 512 KB for blocks up to 80 KB, one after another from the start of what it
   reserves. A program that holds little, on several threads or in blocks of several sizes, so touches a few KB in each of many places of 2 MB,
   and with huge pages held 2 MB for each: up to two and a half times what it holds in pages of the usual size.

   So the first gigabyte is left in pages of the usual size, and a place of 2 MB in it becomes a huge page only where the program is known to
   fill it. mimalloc is told to take what it reserved piece by piece (`MI_DEFAULT_ARENA_EAGER_COMMIT=0`), as it does on Windows,
   so each piece is asked of the system once, by `mprotect`, and is seen here:

   - The first 4 MB stay in pages of the usual size: a program that needs little stays in them.
   - A block of more than 80 KB has pages to itself: the program asked for it alone, and it is the table of a map or the room of a list,
     which is filled. A place that such a block begins is a huge page at once.
   - A place that one of mimalloc's own pages begins is a huge page only once the program has shown that it fills such places. A place whose
     32 pieces of 64 KB are all taken is looked at once two more places have been begun: whether the program touched every one of its 512
     pages of 4 KB (`mincore`). After two places in a row that it did, every place begun is asked for as a huge page, until a place that
     is looked at was not filled.
   - Pages of 512 KB never fill a place: an end of each is left. Where one thread alone takes them, as one that makes a table whose rows
     are lists does, two places in a row that are filled but for such ends are enough for the places that such pages begin (choice 4723).

   What mimalloc reserves after the first gigabyte it takes whole and in huge pages, by its own rule: a program that came so far is not one
   that holds little. */
#include <stddef.h>
#include <stdint.h>
#include <stdbool.h>
#include <sys/mman.h>
#include <mimalloc.h>
/* A thread of a program with little to do gives back what it holds (`sg_pool_park` in `task.c`): the pages of its own without a block, and
   all that lies free by then, in pieces of 64 KB. By itself mimalloc gives back whole places of 2 MB alone, so as not to part a huge page. */
void sg_give_back(void) {
    mi_option_set(mi_option_arena_purge_min_size, 64);
    mi_collect(true);
    mi_option_set(mi_option_arena_purge_min_size, 0);
}
#if defined(MADV_HUGEPAGE) && defined(MADV_NOHUGEPAGE)
/* What it reserves for blocks starts at a multiple of this (`MI_ARENA_ALIGNMENT`). Where the system gives it another place it asks once more,
   for so much more, and gives back what lies before the multiple. */
#define SG_RESERVED_AT ((uintptr_t)256 << 20)
#define SG_WATCHED ((uintptr_t)1 << 30)
#define SG_PLACE ((uintptr_t)2 << 20)
#define SG_PLACES ((size_t)(SG_WATCHED / SG_PLACE))
#define SG_PIECE ((uintptr_t)64 << 10)
#define SG_PIECES_ALL 0xffffffffu
/* mimalloc's own pages, each taken whole and filled block by block: of 64 KB and of 512 KB. A piece of another size is a block that has
   pages to itself. (A block whose pages come to 512 KB is taken for one of mimalloc's.) */
#define SG_PAGE_OF_SMALL ((size_t)64 << 10)
#define SG_PAGE_OF_MEDIUM ((size_t)512 << 10)
/* The places at the start that stay in pages of the usual size, whatever begins them. */
#define SG_PLACES_KEPT 2
/* A place is full where the program touched every one of its 512 pages. One that many threads fill, each in pages of its own for
   several sizes, has some 290 to 500 of them touched when it is looked at, and is not: as huge pages such places made a server of many
   connections hold 6% to 9% more and take 2% to 5% less time, and the memory was chosen. Where the system's own pages are larger
   than 4 KB a place has fewer than 512 of them, and none is full, nor dense. */
#define SG_FULL 512
/* A page of 512 KB has up to 64 KB left at its end, where no further block of its size fits. A place is dense where no more than that was
   left in a row, and no more than a sixteenth in all. Blocks of 64 KB leave an eighth and so make none: with them, a store of such values
   that one connection had filled held 10% to 14% more and was no quicker. Threads that fill pages of their own side by side leave dense
   places too, by chance, so these count only once one thread has taken more than `SG_TAKEN_ALONE` pages of 512 KB in a row. */
#define SG_DENSE 480
#define SG_END 16
#define SG_TAKEN_ALONE 16
enum { SG_UNTOUCHED, SG_SMALL, SG_LOOKED_AT, SG_HUGE };
static struct {
    /* Where the watched gigabyte starts, and whether a piece of it has been taken: until then a later reservation takes its place. */
    uintptr_t first;
    uint32_t begun;
    /* For each place: its pieces that were taken, and what it is. */
    uint32_t pieces[SG_PLACES];
    uint8_t state[SG_PLACES];
    /* No place below `low` is still to be looked at; `top` is one past the highest place begun; `full` counts the full places in a row. */
    uint32_t low;
    uint32_t top;
    uint32_t full;
    /* The dense places in a row; the thread that took the last page of 512 KB, and how many it took in a row. */
    uint32_t dense;
    uint32_t taken;
    uintptr_t taker;
} sg_pages;
#define SG_LOAD(place) __atomic_load_n(&(place), __ATOMIC_RELAXED)
#define SG_STORE(place, value) __atomic_store_n(&(place), value, __ATOMIC_RELAXED)

static inline int sg_mimalloc_advise(void* start, size_t size, int advice) {
    if (advice != MADV_HUGEPAGE) return (madvise)(start, size, advice);
    uintptr_t first = ((uintptr_t)start + SG_RESERVED_AT - 1) & ~(SG_RESERVED_AT - 1), end = (uintptr_t)start + size;
    /* Its own table, of 4 MB, of which a small program touches 8 KB. */
    if (first > end || end - first < SG_RESERVED_AT) return (madvise)(start, size, MADV_NOHUGEPAGE);
    if (!SG_LOAD(sg_pages.begun) && end - first >= SG_WATCHED) {
        /* The first gigabyte, or the one asked for again in its place. What mimalloc reserves after it, it takes whole where the system
           lets a program reserve more than there is, as it does without this file. */
        SG_STORE(sg_pages.first, first);
        mi_option_set(mi_option_arena_eager_commit, 2);
        int result = (madvise)(start, first + SG_WATCHED - (uintptr_t)start, MADV_NOHUGEPAGE);
        /* A first block of more than a gigabyte made it reserve more at once. */
        if (end > first + SG_WATCHED) (void)(madvise)((void*)(first + SG_WATCHED), end - first - SG_WATCHED, MADV_HUGEPAGE);
        return result;
    }
    return (madvise)(start, size, MADV_HUGEPAGE);
}

/* How many of the 512 pages of a place the program has touched, and the most in a row that it has not. */
static inline uint32_t sg_place_touched(uintptr_t at, uint32_t* gap) {
    unsigned char held[SG_PLACE / 4096] = { 0 };
    if (mincore((void*)at, SG_PLACE, held) != 0) return 0;
    uint32_t count = 0, row = 0;
    for (size_t i = 0; i < sizeof held; i++) {
        count += held[i] & 1;
        row = held[i] & 1 ? 0 : row + 1;
        if (row > *gap) *gap = row;
    }
    return count;
}

static inline int sg_mimalloc_protect(void* start, size_t size, int how) {
    uintptr_t first = SG_LOAD(sg_pages.first), from = (uintptr_t)start;
    if (how != (PROT_READ | PROT_WRITE) || !first || from < first || from >= first + SG_WATCHED || size == 0) return (mprotect)(start, size, how);
    SG_STORE(sg_pages.begun, 1);
    bool medium = size == SG_PAGE_OF_MEDIUM;
    if (medium) {
        static _Thread_local char mine;
        if (SG_LOAD(sg_pages.taker) != (uintptr_t)&mine) {
            SG_STORE(sg_pages.taker, (uintptr_t)&mine);
            SG_STORE(sg_pages.taken, 0);
        }
        (void)__atomic_fetch_add(&sg_pages.taken, 1, __ATOMIC_RELAXED);
    }
    uintptr_t starts = from - first, ends = starts + size > SG_WATCHED ? SG_WATCHED : starts + size;
    /* First the places that are whole and have two begun above them, the ones this call begins among those: what the program made of them. */
    uint32_t top = SG_LOAD(sg_pages.top), low = SG_LOAD(sg_pages.low), last = (uint32_t)((ends - 1) / SG_PLACE);
    if (top < last + 1) top = last + 1;
    bool leading = true;
    for (uint32_t place = low; place + 2 < top; place++) {
        uint8_t state = SG_LOAD(sg_pages.state[place]);
        if (state == SG_SMALL && SG_LOAD(sg_pages.pieces[place]) == SG_PIECES_ALL) {
            uint8_t small = SG_SMALL;
            if (__atomic_compare_exchange_n(&sg_pages.state[place], &small, SG_LOOKED_AT, false, __ATOMIC_RELAXED, __ATOMIC_RELAXED)) {
                uint32_t gap = 0, touched = sg_place_touched(first + (uintptr_t)place * SG_PLACE, &gap);
                if (touched >= SG_FULL) (void)__atomic_fetch_add(&sg_pages.full, 1, __ATOMIC_RELAXED);
                else SG_STORE(sg_pages.full, 0);
                if (touched >= SG_DENSE && gap <= SG_END) (void)__atomic_fetch_add(&sg_pages.dense, 1, __ATOMIC_RELAXED);
                else SG_STORE(sg_pages.dense, 0);
            }
            state = SG_LOOKED_AT;
        }
        if (state == SG_SMALL || state == SG_UNTOUCHED) leading = false;
        else if (leading) SG_STORE(sg_pages.low, place + 1);
    }
    bool alone = size != SG_PAGE_OF_SMALL && !medium;
    bool filling = SG_LOAD(sg_pages.full) >= 2 || (medium && SG_LOAD(sg_pages.dense) >= 2 && SG_LOAD(sg_pages.taken) > SG_TAKEN_ALONE);
    for (uintptr_t place = starts / SG_PLACE; place <= last; place++) {
        uintptr_t base = place * SG_PLACE, inside_from = starts > base ? starts : base, inside_to = ends < base + SG_PLACE ? ends : base + SG_PLACE;
        uint32_t from_piece = (uint32_t)((inside_from - base) / SG_PIECE), to_piece = (uint32_t)((inside_to - base + SG_PIECE - 1) / SG_PIECE);
        uint32_t taken = (to_piece - from_piece >= 32 ? SG_PIECES_ALL : ((1u << (to_piece - from_piece)) - 1) << from_piece);
        uint8_t untouched = SG_UNTOUCHED;
        if (SG_LOAD(sg_pages.state[place]) == SG_UNTOUCHED) {
            uint8_t becomes = place >= SG_PLACES_KEPT && (filling || alone) ? SG_HUGE : SG_SMALL;
            if (__atomic_compare_exchange_n(&sg_pages.state[place], &untouched, becomes, false, __ATOMIC_RELAXED, __ATOMIC_RELAXED)) {
                /* Before the program writes there, and the place whole: the system gives a huge page only where one mapping holds all of it,
                   and the first page the program touches is then the huge one. */
                if (becomes == SG_HUGE) {
                    (void)(mprotect)((void*)(first + base), SG_PLACE, PROT_READ | PROT_WRITE);
                    (void)(madvise)((void*)(first + base), SG_PLACE, MADV_HUGEPAGE);
                }
                uint32_t begun = SG_LOAD(sg_pages.top);
                while (begun < place + 1 && !__atomic_compare_exchange_n(&sg_pages.top, &begun, (uint32_t)place + 1, true, __ATOMIC_RELAXED, __ATOMIC_RELAXED)) {}
            }
        }
        (void)__atomic_fetch_or(&sg_pages.pieces[place], taken, __ATOMIC_RELAXED);
    }
    return (mprotect)(start, size, how);
}
#define madvise(start, size, advice) sg_mimalloc_advise(start, size, advice)
#define mprotect(start, size, how) sg_mimalloc_protect(start, size, how)
#endif
