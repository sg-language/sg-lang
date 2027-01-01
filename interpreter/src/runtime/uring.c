#if defined(__linux__)
/* A ring of io_uring, as the kernel has it: work is asked for in one ring and answered in another,
   both in memory the kernel shares, so one call of the system hands over all that was asked and
   takes all that was answered. What it is asked for and who waits is `net_async.c`'s; this file
   knows neither tasks nor sockets.
   The names and numbers of the kernel are written here, not taken from <linux/io_uring.h>: Alpine
   has no such file without a package of its own, and those of many systems are older than what is
   used. They are part of what Linux promises programs and never change.
   Asked for with `COOP_TASKRUN` (an answer does not interrupt a thread that computes) and
   `TASKRUN_FLAG` (a flag says that answers wait for a call of the system). Not with
   `SINGLE_ISSUER`: another thread hands over what a busy thread asked for (see `sg_ring_round`).
   Not with `DEFER_TASKRUN`: only the thread itself could then bring its answers in, and a connection
   beside a long computation waited 62.9 ms for one, against 0.8 (choice 4419). */
#include <sys/mman.h>
#include <sys/syscall.h>
typedef struct {
    uint8_t op;
    uint8_t flags;
    uint16_t how;
    int32_t fd;
    uint64_t off;
    uint64_t at;
    uint32_t len;
    uint32_t what;
    uint64_t tag;
    uint64_t rest[3];
} sg_uring_ask;
typedef struct { uint64_t tag; int32_t res; uint32_t flags; } sg_uring_answer;
typedef struct {
    uint32_t asks, answers, flags, cpu, idle, features, wq, none[3];
    struct { uint32_t head, tail, mask, entries, flags, dropped, array, none; uint64_t at; } sq;
    struct { uint32_t head, tail, mask, entries, overflow, answers, flags, none; uint64_t at; } cq;
} sg_uring_given;
typedef struct { uint64_t tag; int32_t fd; uint32_t flags; int64_t wait[2]; uint8_t op; uint8_t none[7]; uint64_t more[3]; } sg_uring_cancel;
_Static_assert(sizeof(sg_uring_ask) == 64 && sizeof(sg_uring_answer) == 16 && sizeof(sg_uring_given) == 120 && sizeof(sg_uring_cancel) == 64, "io_uring");
#define SG_URING_SETUP 425
#define SG_URING_ENTER 426
#define SG_URING_REGISTER 427
#define SG_URING_WATCH 6
#define SG_URING_SEND 26
#define SG_URING_RECEIVE 27
/* How many may be asked for before the kernel is told, and answered before they are read: what is
   more, the kernel keeps until there is room. */
#define SG_URING_ASKS 256u
#define SG_URING_ANSWERS 4096u
typedef struct {
    int fd;
    /* The number its own thread enters it by: registered, which saves the kernel the look at the file. */
    int own_fd;
    uint32_t own_flags;
    /* Written by the thread of the ring alone; `asked_to` by the kernel. */
    uint32_t tail;
    uint32_t *asked_to, *asked, *flags;
    uint32_t *read_to, *answered;
    sg_uring_ask* asks;
    sg_uring_answer* answers;
    void* rings;
    size_t rings_len;
} sg_uring;
static void sg_uring_close(sg_uring* r) {
    if (r->rings) munmap(r->rings, r->rings_len);
    if (r->asks) munmap(r->asks, SG_URING_ASKS * sizeof *r->asks);
    close(r->fd);
    memset(r, 0, sizeof *r);
}
/* Calls off what was asked for under `tag`, from any thread: its answer comes all the same, that it
   was called off or that it was done before. 0, or the code of the system (`ENOENT`: nothing by that
   name is out). */
static int sg_uring_call_off(sg_uring* r, uint64_t tag) {
    sg_uring_cancel c;
    memset(&c, 0, sizeof c);
    c.tag = tag;
    c.fd = -1;
    return syscall(SG_URING_REGISTER, r->fd, 24 /* SYNC_CANCEL */, &c, 1) < 0 ? errno : 0;
}
/* A ring for this thread. False where the system has none to give: a kernel before 6.0, a container
   or a system where io_uring is not allowed, no memory. */
static bool sg_uring_open(sg_uring* r) {
#if __BYTE_ORDER__ != __ORDER_LITTLE_ENDIAN__
    (void)r;
    return false;
#else
    sg_uring_given p;
    memset(&p, 0, sizeof p);
    memset(r, 0, sizeof *r);
    p.flags = 1u << 3 /* CQSIZE */ | 1u << 8 /* COOP_TASKRUN */ | 1u << 9 /* TASKRUN_FLAG */;
    p.answers = SG_URING_ANSWERS;
    r->fd = (int)syscall(SG_URING_SETUP, SG_URING_ASKS, &p);
    if (r->fd < 0) return false;
    /* One mapping for both rings, no answer lost, and what is asked for read when it is handed over. */
    const uint32_t needs = 1u << 0 | 1u << 1 | 1u << 2;
    size_t asks = p.sq.array + p.asks * sizeof(uint32_t), answers = p.cq.answers + p.answers * sizeof(sg_uring_answer);
    r->rings_len = asks > answers ? asks : answers;
    if ((p.features & needs) == needs && p.asks == SG_URING_ASKS && p.answers == SG_URING_ANSWERS) {
        r->rings = mmap(NULL, r->rings_len, PROT_READ | PROT_WRITE, MAP_SHARED, r->fd, 0);
        r->asks = mmap(NULL, SG_URING_ASKS * sizeof *r->asks, PROT_READ | PROT_WRITE, MAP_SHARED, r->fd, 0x10000000);
        if (r->rings == MAP_FAILED) r->rings = NULL;
        if ((void*)r->asks == MAP_FAILED) r->asks = NULL;
    }
    /* A kernel or a filter of calls that does not know how another thread calls work off. */
    if (!r->rings || !r->asks || sg_uring_call_off(r, 1) != ENOENT) {
        sg_uring_close(r);
        return false;
    }
    uint8_t* m = r->rings;
    r->asked_to = (uint32_t*)(void*)(m + p.sq.head);
    r->asked = (uint32_t*)(void*)(m + p.sq.tail);
    r->flags = (uint32_t*)(void*)(m + p.sq.flags);
    r->read_to = (uint32_t*)(void*)(m + p.cq.head);
    r->answered = (uint32_t*)(void*)(m + p.cq.tail);
    r->answers = (sg_uring_answer*)(void*)(m + p.cq.answers);
    /* What is asked for is handed over in the order it was written: the way there is never changed. */
    uint32_t* order = (uint32_t*)(void*)(m + p.sq.array);
    for (uint32_t i = 0; i < SG_URING_ASKS; i++) order[i] = i;
    r->own_fd = r->fd;
    struct { uint32_t at, none; uint64_t fd; } mine = { ~0u, 0, (uint64_t)r->fd };
    if (syscall(SG_URING_REGISTER, r->fd, 20 /* RING_FDS */, &mine, 1) == 1) {
        r->own_fd = (int)mine.at;
        r->own_flags = 1u << 4 /* REGISTERED_RING */;
    }
    return true;
#endif
}
/* How much was asked for that the kernel was not told of yet. */
static inline uint32_t sg_uring_owed(sg_uring* r) {
    return __atomic_load_n(r->asked, __ATOMIC_ACQUIRE) - __atomic_load_n(r->asked_to, __ATOMIC_ACQUIRE);
}
/* The kernel is told of `owed`, and brings in what it has answered. On any thread; `mine`: on that of
   the ring. Little memory or a signal is no error: the caller goes on, and what is owed still is told of
   later. Nobody sleeps here: the kernels from 6.5 to 6.14 count a thread that does as one that waits for
   a disk, and a server with nothing to do was shown with 73% of the machine in `iowait` (choice 4419). */
static void sg_uring_enter(sg_uring* r, bool mine, uint32_t owed) {
    long n = syscall(SG_URING_ENTER, mine ? r->own_fd : r->fd, owed, 0, 1u /* GETEVENTS */ | (mine ? r->own_flags : 0), NULL, 0);
    if (n < 0 && errno != EINTR && errno != EAGAIN && errno != EBUSY && errno != ENOMEM) abort();
}
/* On the thread of the ring: room to ask for one thing more, or NULL. What is written there is asked
   for by `sg_uring_put`. */
static inline sg_uring_ask* sg_uring_room(sg_uring* r) {
    if (r->tail - __atomic_load_n(r->asked_to, __ATOMIC_ACQUIRE) >= SG_URING_ASKS) {
        sg_uring_enter(r, true, SG_URING_ASKS);
        if (r->tail - __atomic_load_n(r->asked_to, __ATOMIC_ACQUIRE) >= SG_URING_ASKS) return NULL;
    }
    return &r->asks[r->tail & (SG_URING_ASKS - 1)];
}
static inline void sg_uring_put(sg_uring* r) { __atomic_store_n(r->asked, ++r->tail, __ATOMIC_RELEASE); }
/* Whether a call of the system would bring answers in. */
static inline bool sg_uring_calls(sg_uring* r) { return __atomic_load_n(r->flags, __ATOMIC_RELAXED) & (1u << 1 /* CQ_OVERFLOW */ | 1u << 2 /* TASKRUN */); }
#endif
