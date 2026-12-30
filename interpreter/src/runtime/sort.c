/* `sg_sort` and its parts are written once, for items of any size and any order. A release build
   puts them in place in the function that sorts a type, where the C compiler knows the size and
   `before`, so each type is sorted by code of its own; a debug build calls them.

   A sort asks one thing of two items, whether the first goes before the second, and `before` tells
   that alone. Of two integers it is `x < y`, one comparison; of two other items it is whether
   their `compare` gives a number below zero, and `before` runs that `compare` once.

   Two things hold whatever `compare` gives, also one that puts its values in no order (choice
   1337): every item is there once at the end, and the interpreter calls `compare` for the same
   items one after another (`sorted_by` in interp.rs is this file, step for step). And whenever
   `compare` runs, `from` of `sg_sort_held` holds every item once, so that one that panics leaves
   the items whole. */
#if SG_COUNT
#define SG_SORT_PART __attribute__((unused)) static
#else
#define SG_SORT_PART __attribute__((unused, always_inline)) static inline
#endif
typedef bool (*sg_before)(const void*, const void*, const void*);
/* So many items are put in order by insertion alone. */
#define SG_SORT_FEW 20
/* So many the quicksort leaves to `sg_sort_small`, which works in room for 40 and for 32 items. */
#define SG_SORT_SMALL 32
#define SG_SORT_ROOM (SG_SORT_SMALL + 8 + SG_SORT_SMALL)
#define SG_AT(p, i) ((p) + (int64_t)(i) * (int64_t)size)
#define SG_LESS(a, b) before(a, b, by)
/* The builtin and not `memcpy`: Ubuntu's GCC turns `_FORTIFY_SOURCE` on by itself, and a copy of one
   item into the room on the stack then stays a call, a fifth of the time of a sort. */
#define SG_COPY __builtin_memcpy
typedef struct {
    uint8_t* items;
    uint8_t** from;
    uint8_t* room;
    void* parts;
    int64_t count;
    size_t size, align;
} sg_sort_held;
typedef struct { int64_t start, count; int32_t limit, above; } sg_sort_part;
static void sg_sort_end(sg_sort_held* held) {
    if (*held->from != held->items) SG_COPY(held->items, *held->from, (size_t)held->count * held->size);
    free(held->parts);
    if (held->align > 16) sg_aligned_free(held->room);
    else free(held->room);
}
/* The two halves of `from`, each in order, merged from the front alone into `to`: what the merge
   from both ends leaves to it when `compare` puts the items in no one order. */
SG_COLD static void sg_sort_merge_again(const uint8_t* from, int64_t middle, int64_t count, uint8_t* to, size_t size, sg_before before, const void* by) {
    int64_t i = 0, j = middle;
    for (int64_t k = 0; k < count; k++) {
        bool right = i == middle || (j < count && SG_LESS(SG_AT(from, j), SG_AT(from, i)));
        SG_COPY(SG_AT(to, k), SG_AT(from, right ? j++ : i++), size);
    }
}
/* The same from both ends at once, half of the items from each, so that neither side can run out
   and nothing but the count is asked in the loop. */
SG_SORT_PART void sg_sort_merge_half(const uint8_t* from, int64_t count, uint8_t* to, size_t size, sg_before before, const void* by) {
    int64_t half = count / 2;
    const uint8_t *left = from, *right = SG_AT(from, half), *left_end = SG_AT(from, half - 1), *right_end = SG_AT(from, count - 1);
    uint8_t *front = to, *back = SG_AT(to, count - 1);
    for (int64_t k = 0; k < half; k++) {
        int64_t less = SG_LESS(right, left);
        SG_COPY(front, less ? right : left, size);
        right = SG_AT(right, less);
        left = SG_AT(left, !less);
        front += size;
        less = SG_LESS(right_end, left_end);
        SG_COPY(back, less ? left_end : right_end, size);
        left_end = SG_AT(left_end, -less);
        right_end = SG_AT(right_end, -(int64_t)!less);
        back -= size;
    }
    if (count & 1) {
        int64_t some = left <= left_end;
        SG_COPY(front, some ? left : right, size);
        left = SG_AT(left, some);
        right = SG_AT(right, !some);
    }
    if (__builtin_expect(left != left_end + size || right != right_end + size, 0)) sg_sort_merge_again(from, half, count, to, size, before, by);
}
/* Four items in order, in five comparisons. */
SG_SORT_PART void sg_sort_four(const uint8_t* from, uint8_t* to, size_t size, sg_before before, const void* by) {
    int64_t c1 = SG_LESS(SG_AT(from, 1), from), c2 = SG_LESS(SG_AT(from, 3), SG_AT(from, 2));
    const uint8_t *a = SG_AT(from, c1), *b = SG_AT(from, !c1), *c = SG_AT(from, 2 + c2), *d = SG_AT(from, 2 + !c2);
    bool c3 = SG_LESS(c, a), c4 = SG_LESS(d, b);
    const uint8_t *least = c3 ? c : a, *most = c4 ? b : d;
    const uint8_t *x = c3 ? a : c4 ? c : b, *y = c4 ? d : c3 ? b : c;
    bool c5 = SG_LESS(y, x);
    SG_COPY(to, least, size);
    SG_COPY(SG_AT(to, 1), c5 ? y : x, size);
    SG_COPY(SG_AT(to, 2), c5 ? x : y, size);
    SG_COPY(SG_AT(to, 3), most, size);
}
/* `to` holds the first `done` items of `from` in order; the others are put in their places. */
SG_SORT_PART void sg_sort_insert(const uint8_t* from, int64_t done, int64_t count, uint8_t* to, size_t size, sg_before before, const void* by) {
    for (; done < count; done++) {
        const uint8_t* item = SG_AT(from, done);
        uint8_t* place = SG_AT(to, done);
        while (place > to && SG_LESS(item, place - size)) {
            SG_COPY(place, place - size, size);
            place -= size;
        }
        SG_COPY(place, item, size);
    }
}
/* At most `SG_SORT_SMALL` items: each half put in order in `room`, and the halves merged; straight to
   where they belong (`here`) when `compare` cannot panic and leave them half merged. */
SG_SORT_PART void sg_sort_small(uint8_t* items, int64_t count, uint8_t* room, const bool here, size_t size, sg_before before, const void* by) {
    if (count < 2) return;
    uint8_t *fours = SG_AT(room, SG_SORT_SMALL), *merged = here ? items : fours;
    int64_t half = count / 2, done = count >= 16 ? 8 : count >= 8 ? 4 : 1;
    for (int64_t start = 0; start <= half; start += half) {
        uint8_t* to = SG_AT(room, start);
        if (done == 1) SG_COPY(to, SG_AT(items, start), size);
        else for (int64_t four = 0; four < done; four += 4) sg_sort_four(SG_AT(items, start + four), SG_AT(done == 8 ? fours : to, four), size, before, by);
        if (done == 8) sg_sort_merge_half(fours, 8, to, size, before, by);
        sg_sort_insert(SG_AT(items, start), done, start ? count - half : half, to, size, before, by);
    }
    sg_sort_merge_half(room, count, merged, size, before, by);
    if (!here) SG_COPY(items, merged, (size_t)count * size);
}
/* The place of the item in the middle of three, or of three such, among `count` items. */
SG_SORT_PART int64_t sg_sort_pivot(const uint8_t* items, int64_t count, size_t size, sg_before before, const void* by) {
    int64_t eighth = count / 8, found[4] = { 0, eighth * 4, eighth * 7, 0 };
    int64_t apart = eighth / 8;
    for (int round = count < 128 ? 3 : 0; round < 4; round++) {
        int64_t a = round < 3 ? found[round] : found[0], b = round < 3 ? a + apart * 4 : found[1], c = round < 3 ? a + apart * 7 : found[2];
        bool x = SG_LESS(SG_AT(items, a), SG_AT(items, b)), y = SG_LESS(SG_AT(items, a), SG_AT(items, c));
        if (x == y) a = SG_LESS(SG_AT(items, b), SG_AT(items, c)) != x ? c : b;
        found[round] = a;
    }
    return found[3];
}
/* Parts the items into those before the pivot (with `equal`, those not after it) and the others, each
   in the order they had, and gives how many the first are. The first are gathered from the start
   of `room`, the others from its end; which of the two an item goes to is worked out and not chosen
   by a branch, which would be guessed wrong every other time (GCC makes one of `?:` at `-O3`). */
SG_SORT_PART int64_t sg_sort_split(uint8_t* items, int64_t count, uint8_t* room, const uint8_t* pivot, const bool equal, size_t size, sg_before before, const void* by) {
    int64_t first = 0;
    uint8_t* back = SG_AT(room, count);
    const uint8_t *item = items, *end = SG_AT(items, count);
#define SG_SPLIT_ONE do { \
        back -= size; \
        int64_t less = equal ? !SG_LESS(pivot, item) : SG_LESS(item, pivot); \
        SG_COPY(SG_AT(back + ((room - back) & -less), first), item, size); \
        first += less; \
        item += size; \
    } while (0)
    if (size <= 16) for (const uint8_t* fours = SG_AT(items, count & ~(int64_t)3); item < fours;) { SG_SPLIT_ONE; SG_SPLIT_ONE; SG_SPLIT_ONE; SG_SPLIT_ONE; }
    while (item < end) SG_SPLIT_ONE;
#undef SG_SPLIT_ONE
    SG_COPY(items, room, (size_t)first * size);
    /* `restrict`: the C compiler turns the others round many at a time. */
    uint8_t* restrict to = SG_AT(items, first);
    const uint8_t* restrict other = SG_AT(room, first);
    for (int64_t i = 0, others = count - first; i < others; i++) SG_COPY(SG_AT(to, i), SG_AT(other, others - 1 - i), size);
    return first;
}
/* Integers and characters (`number` is -1 where they have a sign, 1 where not) in order with no
   comparison: spread out by one byte after another, from the least, leaving out the bytes that
   are the same in all of them. Two equal numbers cannot be told apart, so nobody sees that
   `compare` was not asked. Counting the 256 values of a byte costs as much however few the items are,
   so for each byte that differs there are to be this many of them (choice 4134). */
#define SG_SORT_NUMBERS 24
SG_SORT_PART uint64_t sg_sort_digits(const uint8_t* at, size_t size, int number) {
    uint8_t one; uint16_t two; uint32_t four; uint64_t eight;
    switch (size) {
        case 1: one = *at; eight = one; break;
        case 2: SG_COPY(&two, at, 2); eight = two; break;
        case 4: SG_COPY(&four, at, 4); eight = four; break;
        default: SG_COPY(&eight, at, 8);
    }
    return number < 0 ? eight ^ (uint64_t)1 << (size * 8 - 1) : eight;
}
SG_SORT_PART bool sg_sort_numbers(uint8_t* items, int64_t count, uint8_t* room, size_t size, int number) {
    uint64_t differ = 0, first = sg_sort_digits(items, size, number);
    for (int64_t i = 1; i < count; i++) differ |= sg_sort_digits(SG_AT(items, i), size, number) ^ first;
    int64_t bytes = 0;
    for (size_t shift = 0; shift < size * 8; shift += 8) bytes += (differ >> shift & 255) != 0;
    if (count < bytes * SG_SORT_NUMBERS) return false;
    uint8_t *from = items, *to = room;
    for (size_t shift = 0; shift < size * 8; shift += 8) {
        if ((differ >> shift & 255) == 0) continue;
        int64_t places[256] = { 0 }, place = 0;
        for (int64_t i = 0; i < count; i++) places[sg_sort_digits(SG_AT(from, i), size, number) >> shift & 255]++;
        for (int digit = 0; digit < 256; digit++) {
            int64_t many = places[digit];
            places[digit] = place;
            place += many;
        }
        for (int64_t i = 0; i < count; i++) SG_COPY(SG_AT(to, places[sg_sort_digits(SG_AT(from, i), size, number) >> shift & 255]++), SG_AT(from, i), size);
        uint8_t* swap = from; from = to; to = swap;
    }
    if (from != items) SG_COPY(items, from, (size_t)count * size);
    return true;
}
/* Items a quicksort does not come to an end with soon enough: a merge sort from single items up. */
SG_COLD static void sg_sort_slow(uint8_t* items, int64_t count, uint8_t* room, size_t size, sg_before before, const void* by) {
    for (int64_t width = 1; width < count; width *= 2) {
        for (int64_t low = 0; low < count; low += 2 * width) {
            int64_t high = count - low < 2 * width ? count - low : 2 * width;
            sg_sort_merge_again(SG_AT(items, low), high < width ? high : width, high, SG_AT(room, low), size, before, by);
        }
        SG_COPY(items, room, (size_t)count * size);
    }
}
SG_SORT_PART void sg_sort_quick(uint8_t* items, int64_t start, int64_t count, uint8_t* room, uint8_t* small, uint8_t* above, sg_sort_part* parts, int32_t limit, uint8_t* pivot, size_t size, int number, sg_before before, const void* by) {
    if (number && size <= 8 && sg_sort_numbers(SG_AT(items, start), count, room, size, number)) return;
    sg_sort_part now = { start, count, limit, -1 };
    int32_t depth = 0;
    for (;;) {
        uint8_t* at = SG_AT(items, now.start);
        if (now.count <= SG_SORT_SMALL || now.limit == 0) {
            if (now.count <= SG_SORT_SMALL) sg_sort_small(at, now.count, small, false, size, before, by);
            else sg_sort_slow(at, now.count, room, size, before, by);
            if (depth == 0) return;
            now = parts[--depth];
            continue;
        }
        now.limit--;
        SG_COPY(pivot, SG_AT(at, sg_sort_pivot(at, now.count, size, before, by)), size);
        /* The items after an earlier pivot are none less than it: a pivot that is its equal is the
           least of them, and all its equals are in their places at once. */
        int64_t first = 0;
        if (now.above < 0 || SG_LESS(SG_AT(above, now.above), pivot)) first = sg_sort_split(at, now.count, room, pivot, false, size, before, by);
        if (first == 0) {
            first = sg_sort_split(at, now.count, room, pivot, true, size, before, by);
            now.start += first;
            now.count -= first;
            now.above = -1;
            continue;
        }
        parts[depth] = (sg_sort_part){ now.start, first, now.limit, now.above };
        SG_COPY(SG_AT(above, depth), pivot, size);
        now = (sg_sort_part){ now.start + first, now.count - first, now.limit, depth++ };
    }
}
/* The sort of items that are `alike`: two of them neither of which goes before the other cannot be told
   apart, so that nobody sees that they changed places, and `compare` runs nothing that can panic. They
   are parted where they are, with no room but for a few, which a stable sort cannot do; one of them
   is held outside the list the while. It is the plan of Rust's `sort_unstable` (ipnsort). */
SG_SORT_PART int64_t sg_sort_part_here(uint8_t* items, int64_t count, uint8_t* held, const uint8_t* pivot, const bool equal, size_t size, sg_before before, const void* by) {
    /* Those before the pivot (with `equal`, those not after it) lie before `to`, the others from `to`
       up to `gap`, the place whose item is copied already. As in `sg_sort_split`, no branch
       chooses: an item is put at `to`, and `to` goes on or stays. */
    uint8_t *gap = items, *to = items, *item = SG_AT(items, 1), *end = SG_AT(items, count);
    SG_COPY(held, items, size);
#define SG_PART_ONE(at) do { \
        int64_t less = equal ? !SG_LESS(pivot, at) : SG_LESS(at, pivot); \
        SG_COPY(gap, to, size); \
        SG_COPY(to, at, size); \
        gap = at; \
        to = SG_AT(to, less); \
    } while (0)
    for (uint8_t* twos = SG_AT(item, (count - 1) & ~(int64_t)1); item < twos;) {
        SG_PART_ONE(item);
        item += size;
        SG_PART_ONE(item);
        item += size;
    }
    if (item < end) SG_PART_ONE(item);
    SG_PART_ONE(held);
#undef SG_PART_ONE
    return (to - items) / (int64_t)size;
}
/* What the quicksort does not come to an end with soon enough, still where the items are: a heap. */
SG_COLD static void sg_sort_heap(uint8_t* items, int64_t count, uint8_t* held, size_t size, sg_before before, const void* by) {
    for (int64_t top = count / 2, last = count; last > 1;) {
        if (top > 0) SG_COPY(held, SG_AT(items, --top), size);
        else {
            SG_COPY(held, SG_AT(items, --last), size);
            SG_COPY(SG_AT(items, last), items, size);
        }
        int64_t at = top;
        for (int64_t child; (child = 2 * at + 1) < last; at = child) {
            child += child + 1 < last && SG_LESS(SG_AT(items, child), SG_AT(items, child + 1));
            if (!SG_LESS(held, SG_AT(items, child))) break;
            SG_COPY(SG_AT(items, at), SG_AT(items, child), size);
        }
        SG_COPY(SG_AT(items, at), held, size);
    }
}
/* Where the run that begins at `start` ends: items none of which is less than the one before it, or
   (`down`) each of which is. */
SG_SORT_PART int64_t sg_sort_run(const uint8_t* items, int64_t start, int64_t count, bool* down, size_t size, sg_before before, const void* by) {
    const uint8_t *at = SG_AT(items, start + 1), *stop = SG_AT(items, count);
    *down = at < stop && SG_LESS(at, at - size);
    if (at < stop) at += size;
    if (*down) while (at < stop && SG_LESS(at, at - size)) at += size;
    else while (at < stop && !SG_LESS(at, at - size)) at += size;
    return (at - items) / (int64_t)size;
}
SG_SORT_PART void sg_sort_turn(uint8_t* items, int64_t start, int64_t end, uint8_t* held, size_t size) {
    for (int64_t i = start, j = end - 1; i < j; i++, j--) {
        SG_COPY(held, SG_AT(items, i), size);
        SG_COPY(SG_AT(items, i), SG_AT(items, j), size);
        SG_COPY(SG_AT(items, j), held, size);
    }
}
/* `few` is room for `SG_SORT_ROOM` items, and `end` where the first run ends. False where half of the
   items and more lie in long runs: those are merged by `sg_sort`, in a fraction of the time. */
SG_SORT_PART bool sg_sort_here(uint8_t* items, int64_t count, int64_t end, int64_t least, int32_t limit, uint8_t* few, uint8_t* pivot, size_t size, sg_before before, const void* by) {
    bool down;
    for (int64_t start = 0, ordered = 0;;) {
        if (end - start >= least) ordered += end - start;
        else end = start + least;
        if (ordered >= count - ordered) return false;
        if (end >= count) break;
        start = end;
        end = sg_sort_run(items, start, count, &down, size, before, by);
    }
    sg_sort_part parts[128], now = { 0, count, limit, 0 };
    int32_t depth = 0;
    for (;;) {
        uint8_t* at = SG_AT(items, now.start);
        if (now.count <= SG_SORT_SMALL || now.limit == 0) {
            if (now.count <= SG_SORT_SMALL) sg_sort_small(at, now.count, few, true, size, before, by);
            else sg_sort_heap(at, now.count, few, size, before, by);
            if (depth == 0) return true;
            now = parts[--depth];
            continue;
        }
        now.limit--;
        uint8_t* middle = SG_AT(at, sg_sort_pivot(at, now.count, size, before, by));
        SG_COPY(pivot, middle, size);
        /* Before the first of these lies an earlier pivot in its place (`above`), and none here is less
           than it: a pivot that is its equal is the least, and all its equals are in place at once. */
        bool equal = now.above && !SG_LESS(at - size, pivot);
        SG_COPY(middle, at, size);
        int64_t first = sg_sort_part_here(SG_AT(at, 1), now.count - 1, few, pivot, equal, size, before, by);
        SG_COPY(at, SG_AT(at, first), size);
        SG_COPY(SG_AT(at, first), pivot, size);
        if (!equal) parts[depth++] = (sg_sort_part){ now.start, first, now.limit, now.above };
        now = (sg_sort_part){ now.start + first + 1, now.count - first - 1, now.limit, 1 };
    }
}
/* `few` is room for `SG_SORT_KEPT` items: none where so many are too large for the stack, which `size`
   tells. `pivot` is room for one; `number` is 0 but for the items `sg_sort_numbers` takes. */
#define SG_SORT_LARGE 64
#define SG_SORT_KEPT(size, alike) ((size) > SG_SORT_LARGE ? 1 : (alike) ? SG_SORT_ROOM : SG_SORT_FEW)
SG_SORT_PART void sg_sort(void* list, int64_t count, uint8_t* few, uint8_t* pivot, size_t size, int number, const bool alike, sg_before before, const void* by) {
    if (count < 2) return;
    uint8_t* items = list;
    if (count <= SG_SORT_FEW && size <= SG_SORT_LARGE) {
        SG_COPY(few, items, size);
        sg_sort_insert(items, 1, count, few, size, before, by);
        SG_COPY(items, few, (size_t)count * size);
        return;
    }
    /* A run shorter than `least` is not kept: the square root of the count, about. */
    int32_t bits = 0;
    while (count >> bits) bits++;
    int64_t root = (int64_t)1 << bits / 2, least = count > 4096 ? (root + count / root) / 2 : count < 128 ? count - count / 2 : 64;
    /* So deep the quicksort goes before it gives up. With `SG_SORT_SLOWLY`, which a test sets, it does at once,
       so that what is done then is run on any items. */
#ifdef SG_SORT_SLOWLY
    int32_t limit = 0;
#else
    int32_t limit = 2 * bits;
#endif
    int64_t known = 0;
    bool down;
    if (alike) {
        known = sg_sort_run(items, 0, count, &down, size, before, by);
        if (known == count) {
            if (down) sg_sort_turn(items, 0, count, pivot, size);
            return;
        }
    }
    if (alike && size <= SG_SORT_LARGE && sg_sort_here(items, count, known, least, limit, few, pivot, size, before, by)) return;
    /* Where 32 items from all over the list are in order but for a few, so is most of it, and what
       is merged lies side by side: then short runs are kept too. The step is odd, so that a
       pattern of 10 or 100 items is not met at the same place each time. */
    if (count > 4096) {
        int64_t ordered = 0, step = (count / 32 - 1) | 1;
        for (int64_t at = step; at < 32 * step; at += step) ordered += !SG_LESS(SG_AT(items, at), SG_AT(items, at - step));
        if (ordered >= 27) least = 32;
    }
    /* The size of an item is a multiple of its alignment. */
    size_t align = size & -size;
    if (align > 4096) align = 4096;
    uint8_t* room = sg_alloc((size_t)(count + SG_SORT_ROOM + limit) * size, align);
    sg_sort_part* parts = malloc((size_t)limit * sizeof(sg_sort_part) + (size_t)(2 * (count / least) + 3) * sizeof(int64_t));
    if (!room || !parts) abort();
    uint8_t *from = items, *to = room, *small = SG_AT(room, count), *above = SG_AT(small, SG_SORT_ROOM);
    sg_sort_held kept __attribute__((cleanup(sg_sort_end))) = { items, &from, room, parts, count, size, align };
    if (count <= SG_SORT_FEW) {
        SG_COPY(room, items, size);
        sg_sort_insert(items, 1, count, room, size, before, by);
        SG_COPY(items, room, (size_t)count * size);
        return;
    }
    int64_t* bounds = (int64_t*)(parts + limit);
    int64_t runs = 0, start = 0, loose = -1;
    while (start < count) {
        int64_t end = start || !known ? sg_sort_run(items, start, count, &down, size, before, by) : known;
        if (end - start < least) {
            /* No run: what is put in order later, with what comes before it. */
            if (loose < 0) loose = start;
            start = count - start < least ? count : start + least;
            if (start < count) continue;
            end = start;
        }
        if (loose >= 0) {
            int64_t stop = end == start ? count : start;
            sg_sort_quick(items, loose, stop - loose, room, small, above, parts, limit, pivot, size, number, before, by);
            bounds[runs++] = loose;
            loose = -1;
            if (stop == count) break;
        }
        if (down) sg_sort_turn(items, start, end, small, size);
        bounds[runs++] = start;
        start = end;
    }
    bounds[runs] = count;
    while (runs > 1) {
        int64_t merged = 0;
        for (int64_t r = 0; r < runs; r += 2) {
            int64_t low = bounds[r], middle = bounds[r + 1 < runs ? r + 1 : runs], high = bounds[r + 2 < runs ? r + 2 : runs];
            bounds[merged++] = low;
            if (middle == high || !SG_LESS(SG_AT(from, middle), SG_AT(from, middle - 1))) {
                SG_COPY(SG_AT(to, low), SG_AT(from, low), (size_t)(high - low) * size);
                continue;
            }
            /* Eight of one side at once where they all go before what is next on the other. */
            int64_t i = low, j = middle, k = low;
            while (i < middle && j < high) {
                int64_t steps = 1;
                if (middle - i >= 8 && high - j >= 8) {
                    if (!SG_LESS(SG_AT(from, j), SG_AT(from, i + 7))) {
                        SG_COPY(SG_AT(to, k), SG_AT(from, i), 8 * size);
                        i += 8, k += 8;
                        continue;
                    }
                    if (SG_LESS(SG_AT(from, j + 7), SG_AT(from, i))) {
                        SG_COPY(SG_AT(to, k), SG_AT(from, j), 8 * size);
                        j += 8, k += 8;
                        continue;
                    }
                    steps = 8;
                }
                for (; steps > 0; steps--) {
                    int64_t less = SG_LESS(SG_AT(from, j), SG_AT(from, i));
                    SG_COPY(SG_AT(to, k++), SG_AT(from, less ? j : i), size);
                    j += less;
                    i += !less;
                }
            }
            if (i < middle) SG_COPY(SG_AT(to, k), SG_AT(from, i), (size_t)(middle - i) * size);
            if (j < high) SG_COPY(SG_AT(to, k), SG_AT(from, j), (size_t)(high - j) * size);
        }
        bounds[merged] = count;
        runs = merged;
        uint8_t* swap = from; from = to; to = swap;
    }
}
#undef SG_AT
#undef SG_LESS
#undef SG_COPY
