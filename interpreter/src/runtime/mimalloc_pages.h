/* The pages mimalloc asks Linux for, compiled in front of its files, which stay as they are (choice 4128).

   mimalloc asks for huge pages, of 2 MB, for all of the 1 GB it reserves at first. With them, large maps and
   sorts are quicker, since the processor finds a page in its table more often. But it gives each kind of size a place of its own,
   from the start of what it reserves, so a program that needs a few KB touched one or two of them and held 2 or 4 MB more than it used. The first 4 MB
   are therefore left in pages of the usual size: a program that needs little stays in them, and one that needs much has
   huge pages for all the rest.

   In a program whose tasks start other programs it is the first 12 MB (choice 4417), which the program says itself, next to its
   `main`: each thread that starts one asks for the same ten sizes, and their places went past the 4 MB. */
#include <stddef.h>
#include <stdint.h>
#include <sys/mman.h>
#if defined(MADV_HUGEPAGE) && defined(MADV_NOHUGEPAGE)
/* Not `const`: the compiler would put the 4 MB in place of it, and the program's own would do nothing. */
__attribute__((weak)) size_t sg_small_pages = (size_t)4 << 20;
/* What it reserves for blocks starts at a multiple of this (`MI_ARENA_ALIGNMENT`). Where the system gives it another place it asks once more,
   for so much more, and gives back what lies before the multiple. */
#define SG_RESERVED_AT ((uintptr_t)256 << 20)
static inline int sg_mimalloc_advise(void* start, size_t size, int advice) {
    if (advice != MADV_HUGEPAGE) return (madvise)(start, size, advice);
    uintptr_t first = ((uintptr_t)start + SG_RESERVED_AT - 1) & ~(SG_RESERVED_AT - 1), end = (uintptr_t)start + size;
    /* Its own table, of 4 MB, of which a small program touches 8 KB. */
    if (first > end || end - first < SG_RESERVED_AT) return (madvise)(start, size, MADV_NOHUGEPAGE);
    int result = (madvise)(start, size, MADV_HUGEPAGE);
    /* With huge pages there too a program holds more and works as well, so no error is looked for. */
    (void)(madvise)((void*)first, sg_small_pages, MADV_NOHUGEPAGE);
    return result;
}
#define madvise(start, size, advice) sg_mimalloc_advise(start, size, advice)
#endif
