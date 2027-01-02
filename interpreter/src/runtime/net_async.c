/* The most events a round of a loop takes. A test takes one, so that something is left on the loop at every chance. */
#ifndef SG_LOOP_EVENTS
#define SG_LOOP_EVENTS 64
#endif
/* How many tasks a round may wake: what brings the ring of its thread to half, and some where that holds more, of tasks
   that wake each other without end. What is ready beyond that waits in the system for the next round, in the order it
   came. A full ring gives its first half to the shared queue, behind all that is ready later: where a round woke all that
   was ready, of 400 connections on a thread, each asked again once it was answered, 249 waited there and had less than a
   quarter of the answers of the first, some of them none (choice 4656). The other half
   of the ring is for the tasks that the woken ones wake, and for those that yield. */
#define SG_ROOM_LEAST 32
static uint32_t sg_loop_room(void) {
    sg_worker* me = sg_worker_now;
    if (!me) return UINT32_MAX;
    uint32_t has = sg_ring_len(me);
    return has + SG_ROOM_LEAST < SG_RING / 2 ? SG_RING / 2 - has : SG_ROOM_LEAST;
}
static int sg_loop_most(void) {
    uint32_t room = sg_loop_room();
    return room < SG_LOOP_EVENTS ? (int)room : SG_LOOP_EVENTS;
}
#if defined(_WIN32)
/* Windows: what is ready is asked of the driver under every socket, AFD, as mio and Tokio ask it
   (`IOCTL_AFD_POLL` on a handle of `\Device\Afd`), and its answer comes to an I/O completion port,
   the loop. The functions of the driver are Windows' own (ntdll), taken by name when the loop
   opens. */
typedef struct { union { LONG status; void* pointer; } u; ULONG_PTR information; } sg_iosb;
typedef struct { USHORT length; USHORT most; wchar_t* text; } sg_nt_name;
typedef struct { ULONG length; HANDLE root; sg_nt_name* name; ULONG attributes; void* security; void* quality; } sg_nt_object;
typedef LONG (NTAPI* sg_nt_create_file)(HANDLE*, ACCESS_MASK, sg_nt_object*, sg_iosb*, LARGE_INTEGER*, ULONG, ULONG, ULONG, ULONG, void*, ULONG);
typedef LONG (NTAPI* sg_nt_control)(HANDLE, HANDLE, void*, void*, sg_iosb*, ULONG, void*, ULONG, void*, ULONG);
typedef LONG (NTAPI* sg_nt_cancel)(HANDLE, sg_iosb*, sg_iosb*);
typedef ULONG (NTAPI* sg_nt_error)(LONG);
static sg_nt_create_file sg_NtCreateFile;
static sg_nt_control sg_NtDeviceIoControlFile;
static sg_nt_cancel sg_NtCancelIoFileEx;
static sg_nt_error sg_RtlNtStatusToDosError;
#define SG_STATUS_PENDING 0x00000103L
#define SG_STATUS_CANCELLED ((LONG)0xC0000120L)
#define SG_IOCTL_AFD_POLL 0x00012024
#define SG_FILE_OPEN 1
#define SG_AFD_RECEIVE 0x0001
#define SG_AFD_SEND 0x0004
#define SG_AFD_DISCONNECT 0x0008
#define SG_AFD_ABORT 0x0010
#define SG_AFD_LOCAL_CLOSE 0x0020
#define SG_AFD_ACCEPT 0x0080
#define SG_AFD_CONNECT_FAIL 0x0100
#ifndef SIO_BASE_HANDLE
#define SIO_BASE_HANDLE _WSAIOR(IOC_WS2, 34)
#endif
typedef struct { HANDLE handle; ULONG events; LONG status; } sg_afd_handle;
typedef struct { LARGE_INTEGER timeout; ULONG count; ULONG exclusive; sg_afd_handle handles[1]; } sg_afd_info;
/* One question to the driver, until its answer comes: for socket `fd` while its number had `gen`,
   whether it can be read (bit 1) or written (2). The answer is written here, so it is a block of
   its own, let go of when the answer has come, even when the socket was closed before. */
typedef struct sg_afd_poll {
    sg_iosb io;
    sg_afd_info info;
    int fd;
    uint32_t gen;
    uint8_t bits;
} sg_afd_poll;
static sg_mtx sg_loop_lock = SG_MTX_INIT;
static int sg_loop_open_now = 0;
/* The loops, an I/O completion port for each thread of the pool (1708, 1713). */
static HANDLE* sg_loops = NULL;
#else
#if defined(__linux__)
#include <sys/epoll.h>
#include <sys/eventfd.h>
#else
#include <sys/event.h>
#endif
static sg_mtx sg_loop_lock = SG_MTX_INIT;
static int sg_loop_open_now = 0;
/* The loops, one for each thread of the pool (1708): epoll or kqueue, and on Linux the `eventfd`
   that wakes the thread waiting in it (on macOS an `EVFILT_USER` of the kqueue itself). The ends
   of programs wait on the first. */
typedef struct { int fd; int kick; } sg_loop_of;
static sg_loop_of* sg_loops = NULL;
#endif
#if !defined(_WIN32)
/* The waits for the end of a program that a cancel ended (see `sg_proc_cut`). */
static sg_wait* sg_loop_cut = NULL;
#endif
/* The sockets on the loop, by their number. A socket goes on the loop once, for reading and
   writing, edge-triggered (`EPOLLET`, kqueue's `EV_CLEAR`), the first time a task waits for it,
   and stays on until it is closed. The loop writes what is ready into its slot (`ready`, and
   `tick` one up) and wakes the tasks that wait there; a task that finds the socket not ready
   waits in the slot, with no call of the system. `gen` goes up when the socket is closed, and an
   event names the number and `gen`, so one that comes after is let go of. The slots are in blocks
   that never move, and a slot is looked at under the lock of its number (`sg_slot_locks`).
   On Windows the driver answers a question once: `on` is what the question out asks (`poll`),
   and it is asked again, of what tasks still wait for, when its answer has come. A socket is
   asked through its base handle (`base`), under any layer put over it, and through a handle of
   the driver that 32 numbers share on the loop of each thread (`afds`, kept in the first slot of
   the 32), as mio shares one. A handle of Windows is a multiple of 4: its slot is its number over 4.
   `owner` is the thread of the pool whose loop the socket is on, one up (0: none yet, see
   `sg_pool_place`). `hang` is the source the loop cancels when it sees the other side close
   (`System.hangUpCancels`, choice 3433), held by the slot, NULL when none is given. */
#define SG_SLOT_BLOCK 1024
#define SG_SLOT_BLOCKS 16384
#define SG_SLOT_LOCKS 256
/* The socket became ready while the task tried it: the call is tried again. */
#define SG_AGAIN (-7)
typedef struct {
    uint32_t gen;
    uint32_t tick;
    uint8_t on;
    uint8_t ready;
    /* A datagram socket that no longer blocks (see `sg_udp_nonblock`). */
    uint8_t nb;
    int32_t owner;
    sg_wait* waits[2];
    sg_cancel* hang;
#if defined(_WIN32)
    sg_afd_poll* poll;
    HANDLE base;
    HANDLE* afds;
    /* The waits of `SystemSocket.waitAsync` for either way (see `SOCKET_WAIT_RUNTIME`). */
    sg_wait* either;
    /* Put on a loop by such a wait, not by a type of `std`: let go of when no one waits. */
    uint8_t foreign;
#endif
} sg_slot;
#if defined(_WIN32)
#define SG_SLOT_INDEX(fd) ((uint32_t)(fd) >> 2)
#else
#define SG_SLOT_INDEX(fd) ((uint32_t)(fd))
#endif
static sg_slot* sg_slots[SG_SLOT_BLOCKS];
static sg_mtx sg_slot_locks[SG_SLOT_LOCKS];
static inline sg_mtx* sg_slot_lock(int fd) { return &sg_slot_locks[SG_SLOT_INDEX(fd) & (SG_SLOT_LOCKS - 1)]; }
/* The slot of socket `fd`, NULL when its block is not made yet. */
static inline sg_slot* sg_slot_at(int fd) {
    if (fd < 0 || SG_SLOT_INDEX(fd) >= SG_SLOT_BLOCK * SG_SLOT_BLOCKS) return NULL;
    uint32_t i = SG_SLOT_INDEX(fd);
    sg_slot* block = __atomic_load_n(&sg_slots[i / SG_SLOT_BLOCK], __ATOMIC_ACQUIRE);
    return block ? &block[i % SG_SLOT_BLOCK] : NULL;
}
/* How many times the loop has seen socket `fd` ready: read before a call of the system tries
   the socket, and given to `sg_wait_start` when the call finds it not ready. */
static inline uint32_t sg_slot_tick(int fd) {
    sg_slot* s = sg_slot_at(fd);
    return s ? __atomic_load_n(&s->tick, __ATOMIC_ACQUIRE) : 0;
}
static sg_slot* sg_slot_make(int fd) {
    sg_slot* s = sg_slot_at(fd);
    if (s || fd < 0 || SG_SLOT_INDEX(fd) >= SG_SLOT_BLOCK * SG_SLOT_BLOCKS) return s;
    uint32_t i = SG_SLOT_INDEX(fd);
    sg_mtx_lock(&sg_loop_lock);
    sg_slot* block = __atomic_load_n(&sg_slots[i / SG_SLOT_BLOCK], __ATOMIC_RELAXED);
    if (!block) {
        block = calloc(SG_SLOT_BLOCK, sizeof *block);
        if (!block) abort();
        SG_KEPT(1);
        __atomic_store_n(&sg_slots[i / SG_SLOT_BLOCK], block, __ATOMIC_RELEASE);
    }
    sg_mtx_unlock(&sg_loop_lock);
    return &block[i % SG_SLOT_BLOCK];
}
#if defined(_WIN32)
/* The handle of the driver that the group of 32 numbers of `fd` shares on the loop of its owner,
   NULL until it is opened. */
static inline HANDLE sg_afd_of(int fd, sg_slot* s) {
    HANDLE* afds = __atomic_load_n(&(s - (SG_SLOT_INDEX(fd) & 31))->afds, __ATOMIC_ACQUIRE);
    return afds && s->owner ? __atomic_load_n(&afds[s->owner - 1], __ATOMIC_ACQUIRE) : NULL;
}
#endif
/* Socket `fd` is closed (see `sg_net_close`): its slot is let go of first, so a socket that then
   gets its number goes on the loop afresh. No task waits for it: its owner is closing it. */
static void sg_slot_forget(int fd) {
    sg_slot* s = sg_slot_at(fd);
    if (!s) return;
    sg_mtx* m = sg_slot_lock(fd);
    sg_mtx_lock(m);
    s->gen++;
    __atomic_store_n(&s->on, 0, __ATOMIC_RELAXED);
    s->ready = 0;
    __atomic_store_n(&s->nb, 0, __ATOMIC_RELAXED);
#if defined(_WIN32)
    /* The question out is called back; its answer, which may come still, is let go of by the
       loop, as one for a socket no longer there. */
    if (s->poll) {
        sg_iosb io;
        sg_NtCancelIoFileEx(sg_afd_of(fd, s), &s->poll->io, &io);
        s->poll = NULL;
    }
    s->base = NULL;
    s->foreign = 0;
#endif
    if (s->owner) {
        sg_pool_unplace(s->owner - 1);
        s->owner = 0;
    }
    sg_cancel* hang = s->hang;
    s->hang = NULL;
    sg_mtx_unlock(m);
    /* After the slot's lock: letting a source go may take the clock's. */
    sg_cancel_less(hang);
}
/* A datagram socket stops blocking the first time an async call uses it, as a connection does,
   and the async calls try it without `MSG_DONTWAIT`: macOS gives `EAGAIN` to that flag while
   another thread is receiving from the socket or sending through it, though a datagram is
   there, and the edge that told of it has been taken already. Without the flag the call waits
   for the other thread, and `EAGAIN` means the socket is not ready. */
static inline void sg_udp_nonblock(int fd) {
    sg_slot* s = sg_slot_make(fd);
    if (s && !__atomic_load_n(&s->nb, __ATOMIC_ACQUIRE)) {
        sg_net_nonblock(fd);
        __atomic_store_n(&s->nb, 1, __ATOMIC_RELEASE);
    }
}
/* The socket is ready, and the wait was taken out of its slot: the task goes on. A cancel that
   came after found it out of the slot and left it to be woken here, cancelled. */
static void sg_wait_ready(sg_wait* w) {
    sg_task* job = w->d.job;
    if (w->told) {
        /* The lock of its token, as a cancel of it holds (1874); the clock's for a wait that is
           told without a token. */
        sg_mtx* m = w->told_by ? &w->told_by->lock : &sg_clock_lock;
        sg_mtx_lock(m);
        if (w->d.state == SG_WAITING) {
            sg_wait_unlink_listed(w);
            __atomic_store_n(&w->d.state, SG_OVER, __ATOMIC_RELEASE);
        }
        sg_mtx_unlock(m);
    } else {
        __atomic_store_n(&w->d.state, SG_OVER, __ATOMIC_RELEASE);
    }
    __atomic_store_n(&w->settled, 2, __ATOMIC_RELEASE);
    SG_WAKE_PAUSE();
    sg_wake(job);
    sg_wait_end(w);
}
/* Under the lock of its slot: socket `fd` is ready (`bits`: 1 it can be read, 2 written), which
   goes into its slot, and the tasks that wait for it there are taken out, onto `woken`. */
static sg_wait* sg_slot_ready(sg_slot* s, int bits, sg_wait* woken) {
    s->ready |= (uint8_t)bits;
    __atomic_store_n(&s->tick, s->tick + 1, __ATOMIC_RELEASE);
#if defined(_WIN32)
    int lists = 3;
#else
    int lists = 2;
#endif
    for (int i = 0; i < lists; i++) {
        if (!(bits & (i == 2 ? 3 : 1 << i))) continue;
#if defined(_WIN32)
        sg_wait** at = i == 2 ? &s->either : &s->waits[i];
#else
        sg_wait** at = &s->waits[i];
#endif
        sg_wait* w = *at;
        *at = NULL;
        while (w) {
            sg_wait* next = w->after;
            w->listed = false;
            /* What is ready, for a wait of `SystemSocket.waitAsync`. */
            w->got = (uint8_t)(bits & 3);
            w->after = woken;
            woken = w;
            w = next;
        }
    }
    return woken;
}
/* The tasks taken out of a slot go on. A task woken may end its wait at once: the next is read
   first. */
static void sg_slot_wake(sg_wait* woken) {
    while (woken) {
        sg_wait* next = woken->after;
        sg_wait_ready(woken);
        woken = next;
    }
}
/* Under the lock of its slot, when the loop has seen the other side close (`ready` 4): the source
   to cancel, taken out of the slot, which is cancelled once. */
static inline sg_cancel* sg_slot_hung(sg_slot* s) {
    sg_cancel* hang = NULL;
    if ((s->ready & 4) && s->hang) {
        hang = s->hang;
        s->hang = NULL;
    }
    return hang;
}
/* The source `sg_slot_hung` took, cancelled and let go of after the slot's lock: a cancel takes
   the clock's lock and the token's, which come before a slot's. */
static void sg_slot_hang_up(sg_cancel* hang) {
    if (!hang) return;
    sg_cancel_now(hang);
    sg_cancel_less(hang);
}
#if !defined(_WIN32)
/* An event of the loop for socket `fd` (`bits`: 1 it can be read, 2 written): what is ready goes
   into its slot, and the tasks that wait for it there are woken. */
static void sg_slot_event(uint64_t tag, int bits) {
    int fd = (int)((uint32_t)tag >> 1);
    sg_slot* s = sg_slot_at(fd);
    if (!s || !bits) return;
    sg_mtx* m = sg_slot_lock(fd);
    sg_mtx_lock(m);
    sg_wait* woken = NULL;
    sg_cancel* hang = NULL;
    if (s->gen == (uint32_t)(tag >> 32)) {
        woken = sg_slot_ready(s, bits, NULL);
        hang = sg_slot_hung(s);
    }
    sg_mtx_unlock(m);
    sg_slot_hang_up(hang);
    sg_slot_wake(woken);
}
/* The end of a program is ready: the task goes on, unless a cancel ended the wait first. */
static void sg_proc_ready(sg_wait* w) {
    (void)__atomic_load_n(&w->posted, __ATOMIC_ACQUIRE);
    sg_task* job = w->d.job;
    if (w->told) {
        sg_mtx_lock(&sg_clock_lock);
        bool mine = w->d.state == SG_WAITING;
        if (mine) {
            sg_wait_unlink(w);
            __atomic_store_n(&w->d.state, SG_OVER, __ATOMIC_RELEASE);
            __atomic_store_n(&w->settled, 2, __ATOMIC_RELEASE);
        }
        sg_mtx_unlock(&sg_clock_lock);
        if (mine) {
            SG_WAKE_PAUSE();
            sg_wake(job);
            sg_wait_end(w);
        }
        return;
    }
    __atomic_store_n(&w->d.state, SG_OVER, __ATOMIC_RELEASE);
    __atomic_store_n(&w->settled, 2, __ATOMIC_RELEASE);
    SG_WAKE_PAUSE();
    sg_wake(job);
    sg_wait_end(w);
}
#endif
#if defined(_WIN32)
static int sg_slot_arm(int fd, sg_slot* s, int bit);
/* The answer of the driver to a question, on the thread that waits on the loop: under the lock of
   its slot, if it is the question out for the socket, what is ready goes into the slot and the
   tasks that wait for it are woken; it is asked again of what tasks still wait for. An answer of
   a socket closed since, or of a question called back, is only let go of. When the question cannot
   be asked again, the tasks that wait are woken, and meet the error as they try their calls. */
static void sg_afd_done(sg_afd_poll* p) {
    int fd = p->fd;
    sg_slot* s = sg_slot_at(fd);
    sg_wait* woken = NULL;
    sg_cancel* hang = NULL;
    sg_mtx* m = sg_slot_lock(fd);
    sg_mtx_lock(m);
    if (s && s->poll == p) {
        s->poll = NULL;
        s->on = 0;
        LONG status = p->io.u.status;
        ULONG events = p->info.count > 0 ? p->info.handles[0].events : 0;
        int bits = 0;
        if (status < 0 && status != SG_STATUS_CANCELLED) bits = 3;
        if (events & (SG_AFD_RECEIVE | SG_AFD_ACCEPT | SG_AFD_DISCONNECT | SG_AFD_ABORT | SG_AFD_CONNECT_FAIL)) bits |= 1;
        if (events & (SG_AFD_SEND | SG_AFD_ABORT | SG_AFD_CONNECT_FAIL)) bits |= 2;
        /* The other side closed or broke the connection off: 4, which stays, as on the other
           systems. The driver answers a closed socket at once, so it is asked no more. */
        if (events & (SG_AFD_DISCONNECT | SG_AFD_ABORT)) bits |= 4;
        if (bits) woken = sg_slot_ready(s, bits, NULL);
        hang = sg_slot_hung(s);
        int still = (s->waits[0] ? 1 : 0) | (s->waits[1] ? 2 : 0) | (s->either ? 3 : 0) | (s->hang ? 4 : 0);
        /* A socket that cannot be asked again has failed: its waits meet the error as they try
           their calls, and its source is cancelled. */
        if (still && sg_slot_arm(fd, s, still)) {
            woken = sg_slot_ready(s, still | 4, woken);
            if (!hang) hang = sg_slot_hung(s);
        }
    }
    sg_mtx_unlock(m);
    (free)(p);
    sg_slot_hang_up(hang);
    sg_slot_wake(woken);
}
/* One round of loop `i`, on a thread of the pool or the clock's thread (see `TASK_RUNTIME`): it
   sleeps until the driver answers or the loop is woken (with `wait`; without it, every 61 tasks of
   a busy thread or for the watch, it only looks), and wakes the tasks. A packet without a question
   is a wake (`sg_loop_kick`). */
static void sg_loop_round(int i, bool wait) {
    OVERLAPPED_ENTRY events[SG_LOOP_EVENTS];
    ULONG n = 0;
    if (!GetQueuedCompletionStatusEx(sg_loops[i], events, (ULONG)sg_loop_most(), &n, wait ? INFINITE : 0, FALSE)) {
        if (GetLastError() != WAIT_TIMEOUT) abort();
        n = 0;
    }
    sg_drive_woke(wait, n);
    for (ULONG i = 0; i < n; i++) {
        if (events[i].lpOverlapped) sg_afd_done((sg_afd_poll*)events[i].lpOverlapped);
    }
}
/* The thread waiting on loop `i` is woken: it is to search (see `sg_pool_notify`). */
static void sg_loop_kick(int i) { PostQueuedCompletionStatus(sg_loops[i], 0, 0, NULL); }
SG_COLD static _Noreturn void sg_loop_refused(const char* loc) {
    SG_PANIC_START();
    fprintf(stderr, "panic: the system refused the loop of the network (os error %lu)\n", (unsigned long)GetLastError());
    sg_die(loc);
}
static void sg_loop_open(const char* loc) {
    if (__atomic_load_n(&sg_loop_open_now, __ATOMIC_ACQUIRE)) return;
    bool opened = false;
    sg_mtx_lock(&sg_loop_lock);
    if (!sg_loop_open_now) {
        HMODULE nt = GetModuleHandleW(L"ntdll.dll");
        if (nt) {
            sg_NtCreateFile = (sg_nt_create_file)(void (*)(void))GetProcAddress(nt, "NtCreateFile");
            sg_NtDeviceIoControlFile = (sg_nt_control)(void (*)(void))GetProcAddress(nt, "NtDeviceIoControlFile");
            sg_NtCancelIoFileEx = (sg_nt_cancel)(void (*)(void))GetProcAddress(nt, "NtCancelIoFileEx");
            sg_RtlNtStatusToDosError = (sg_nt_error)(void (*)(void))GetProcAddress(nt, "RtlNtStatusToDosError");
        }
        if (!sg_NtCreateFile || !sg_NtDeviceIoControlFile || !sg_NtCancelIoFileEx || !sg_RtlNtStatusToDosError) sg_loop_refused(loc);
        int most = sg_pool_count();
        sg_loops = calloc((size_t)most, sizeof *sg_loops);
        if (!sg_loops) abort();
        SG_KEPT(1);
        for (int i = 0; i < most; i++) {
            sg_loops[i] = CreateIoCompletionPort(INVALID_HANDLE_VALUE, NULL, 0, 0);
            if (!sg_loops[i]) sg_loop_refused(loc);
        }
        for (int i = 0; i < SG_SLOT_LOCKS; i++) sg_mtx_init(&sg_slot_locks[i]);
        __atomic_store_n(&sg_net_forget, sg_slot_forget, __ATOMIC_RELEASE);
        __atomic_store_n(&sg_loop_open_now, 1, __ATOMIC_RELEASE);
        opened = true;
    }
    sg_mtx_unlock(&sg_loop_lock);
    /* Outside the loops' lock, which a cancel takes under the clock's (see `sg_proc_cut`). */
    if (opened) {
        sg_pool_drive(sg_loop_round, sg_loop_kick, loc);
        sg_watch_start(loc);
    }
}
/* A handle of the driver, on loop `i`: 0, or the code of the system. Its answers do not set the
   handle as an event, which nobody waits for. */
static int sg_afd_open(HANDLE* out, int i) {
    static wchar_t name[] = L"\\Device\\Afd\\SgLang";
    sg_nt_name text = { (USHORT)(sizeof name - sizeof(wchar_t)), (USHORT)sizeof name, name };
    sg_nt_object object = { sizeof object, NULL, &text, 0, NULL, NULL };
    sg_iosb io;
    HANDLE h = NULL;
    LONG status = sg_NtCreateFile(&h, SYNCHRONIZE, &object, &io, NULL, 0, FILE_SHARE_READ | FILE_SHARE_WRITE, SG_FILE_OPEN, 0, NULL, 0);
    if (status < 0) return (int)sg_RtlNtStatusToDosError(status);
    if (!CreateIoCompletionPort(h, sg_loops[i], 0, 0)) {
        int code = sg_win_error();
        CloseHandle(h);
        return code;
    }
    SetFileCompletionNotificationModes(h, FILE_SKIP_SET_EVENT_ON_HANDLE);
    *out = h;
    return 0;
}
/* Socket `fd` is asked of, under the lock of its slot, for `bit` and what the question out asks
   already (which is called back, its answer let go of). The driver answers at once when the socket
   is ready now, so nothing that came before is missed. 0, or the code of the system. */
static int sg_slot_arm(int fd, sg_slot* s, int bit) {
    int want = s->on | bit;
    if (!s->base) {
        SOCKET base = INVALID_SOCKET;
        DWORD got = 0;
        if (WSAIoctl(SG_SOCK(fd), SIO_BASE_HANDLE, NULL, 0, &base, sizeof base, &got, NULL, NULL) != 0 || base == INVALID_SOCKET) base = SG_SOCK(fd);
        s->base = (HANDLE)base;
    }
    if (!s->owner) s->owner = sg_pool_place() + 1;
    HANDLE afd = sg_afd_of(fd, s);
    if (!afd) {
        sg_slot* lead = s - (SG_SLOT_INDEX(fd) & 31);
        int code = 0;
        sg_mtx_lock(&sg_loop_lock);
        if (!lead->afds) {
            HANDLE* afds = calloc((size_t)sg_pool.most, sizeof *afds);
            if (!afds) abort();
            SG_KEPT(1);
            __atomic_store_n(&lead->afds, afds, __ATOMIC_RELEASE);
        }
        HANDLE* at = &lead->afds[s->owner - 1];
        if (!*at) {
            HANDLE h = NULL;
            code = sg_afd_open(&h, s->owner - 1);
            if (!code) __atomic_store_n(at, h, __ATOMIC_RELEASE);
        }
        afd = *at;
        sg_mtx_unlock(&sg_loop_lock);
        if (code) return code;
    }
    sg_afd_poll* p = (calloc)(1, sizeof *p);
    if (!p) abort();
    p->fd = fd;
    p->gen = s->gen;
    p->bits = (uint8_t)want;
    p->info.timeout.QuadPart = INT64_MAX;
    p->info.count = 1;
    p->info.exclusive = FALSE;
    p->info.handles[0].handle = s->base;
    p->info.handles[0].events = SG_AFD_ABORT | SG_AFD_LOCAL_CLOSE | SG_AFD_CONNECT_FAIL
        | ((want & 5) ? SG_AFD_DISCONNECT : 0) | ((want & 1) ? SG_AFD_RECEIVE | SG_AFD_ACCEPT : 0) | ((want & 2) ? SG_AFD_SEND : 0);
    p->io.u.status = SG_STATUS_PENDING;
    if (s->poll) {
        sg_iosb io;
        sg_NtCancelIoFileEx(afd, &s->poll->io, &io);
        s->poll = NULL;
        s->on = 0;
    }
    LONG status = sg_NtDeviceIoControlFile(afd, NULL, NULL, &p->io, &p->io, SG_IOCTL_AFD_POLL, &p->info, sizeof p->info, &p->info, sizeof p->info);
    if (status < 0) {
        (free)(p);
        return (int)sg_RtlNtStatusToDosError(status);
    }
    s->poll = p;
    s->on = (uint8_t)want;
    return 0;
}
#else
/* One round of loop `i`, on a thread of the pool or the clock's thread (see `TASK_RUNTIME`): it
   sleeps until a socket is ready or the loop is woken (with `wait`; without it, every 61 tasks of
   a busy thread or for the watch, it only looks), and wakes the tasks. An event names a socket (an
   odd tag: its number and `gen`), the end of a program (the wait itself, see
   `PROCESS_ASYNC_RUNTIME`), a socket a function of C keeps (the wait itself, see
   `SOCKET_WAIT_RUNTIME`), or the wake (0). One thread at a time is in a round of a loop, so the
   waits for a program that a cancel ended are let go of after the events of the first loop that
   could name them. */
#if defined(__linux__)
/* The event of the ring of io_uring beside the loop: no wait is at that address. */
#define SG_LOOP_RING 2
/* The loop of the sockets of C, which is on the first loop, and what takes its events (`SOCKET_WAIT_RUNTIME`). */
#define SG_LOOP_WITHIN 4
static void (*sg_loop_within)(void) = NULL;
static void sg_epoll_round(int i, bool wait) {
#else
static void sg_loop_round(int i, bool wait) {
#endif
#if defined(__linux__)
    struct epoll_event events[SG_LOOP_EVENTS];
    int n = epoll_wait(sg_loops[i].fd, events, sg_loop_most(), wait ? -1 : 0);
#else
    struct kevent events[SG_LOOP_EVENTS];
    struct timespec now = { 0, 0 };
    int n = kevent(sg_loops[i].fd, NULL, 0, events, sg_loop_most(), wait ? NULL : &now);
#endif
    if (n < 0) {
        if (errno == EINTR) return;
        abort();
    }
    sg_drive_woke(wait, (unsigned long)n);
    for (int k = 0; k < n; k++) {
#if defined(__linux__)
        uint64_t tag = events[k].data.u64;
        uint32_t ev = events[k].events;
        int bits = ((ev & (EPOLLIN | EPOLLRDHUP | EPOLLHUP | EPOLLERR)) ? 1 : 0) | ((ev & (EPOLLOUT | EPOLLHUP | EPOLLERR)) ? 2 : 0);
        /* The other side closed, or the socket failed: 4, which stays (see `sg_slot_dry`). */
        if (ev & (EPOLLRDHUP | EPOLLHUP | EPOLLERR)) bits |= 4;
#else
        uint64_t tag = (uint64_t)(uintptr_t)events[k].udata;
        int bits = events[k].filter == EVFILT_READ ? 1 : events[k].filter == EVFILT_WRITE ? 2 : 0;
        if (events[k].filter == EVFILT_READ && (events[k].flags & (EV_EOF | EV_ERROR))) bits |= 4;
#endif
#if defined(__linux__)
        /* Answers are in the ring of the loop, whose round takes them (`sg_ring_round`). */
        if (tag == SG_LOOP_RING) continue;
        if (tag == SG_LOOP_WITHIN) {
            __atomic_load_n(&sg_loop_within, __ATOMIC_ACQUIRE)();
            continue;
        }
#endif
        if (tag & 1) {
            sg_slot_event(tag, bits);
        } else if (tag) {
            sg_wait* w = (sg_wait*)(uintptr_t)tag;
            (void)__atomic_load_n(&w->posted, __ATOMIC_ACQUIRE);
            if (!w->proc) {
#if !defined(__linux__)
                /* A wait for either way has a filter for each: the other comes off the loop, and
                   one of it in this round is taken here, as the wait may be gone once its task
                   goes on. The copy of the number it names is closed only by that task. */
                for (int j = k + 1; j < n; j++) {
                    if ((uint64_t)(uintptr_t)events[j].udata != tag) continue;
                    bits |= events[j].filter == EVFILT_READ ? 1 : events[j].filter == EVFILT_WRITE ? 2 : 0;
                    events[j].udata = NULL;
                    events[j].filter = EVFILT_USER;
                }
                struct kevent off;
                EV_SET(&off, w->on.fd, events[k].filter == EVFILT_READ ? EVFILT_WRITE : EVFILT_READ, EV_DELETE, 0, 0, NULL);
                (void)kevent(sg_loops[i].fd, &off, 1, NULL, 0, NULL);
#endif
                w->got = (uint8_t)(bits & 3);
            }
            sg_proc_ready(w);
        } else {
#if defined(__linux__)
            uint64_t count;
            while (read(sg_loops[i].kick, &count, sizeof count) < 0 && errno == EINTR) {}
#endif
        }
    }
    if (i != 0) return;
    /* The waits a cancel ended: the events above were the last that could name them. */
    sg_mtx_lock(&sg_loop_lock);
    sg_wait* w = sg_loop_cut;
    sg_loop_cut = NULL;
    sg_mtx_unlock(&sg_loop_lock);
    while (w) {
        sg_wait* next = w->cut;
        sg_task* job = w->d.job;
        __atomic_store_n(&w->settled, 2, __ATOMIC_RELEASE);
        SG_WAKE_PAUSE();
        sg_wake(job);
        sg_wait_end(w);
        w = next;
    }
}
#if defined(__linux__)
/* The rings of io_uring, one for each thread of the pool beside its loop, where the system gives them
   (choice 4419; NULL where it does not, or with `SG_IO_URING=off`). A receive goes to the ring of the
   thread its task runs on, a send too if that thread has more to do, and the answers come together:
   on a server with many connections a call of the system for several tasks, not three for each. A
   socket of C is watched there too, anew for each wait (`SOCKET_WAIT_RUNTIME`, choice 4672). All else
   waits on epoll as before: connections to be made or taken, datagrams, programs that end. The thread
   sleeps on its epoll, which the file of its ring is on. A call finds no ring on a thread that has
   none, or no room in it, and waits on epoll too.
   What the kernel was asked for reads or writes the memory of the call, in the frame of the task or
   behind a borrow it holds, until it has answered. So whatever ends such a wait asks for its answer
   (`sg_ring_cut`), and the task goes on when that has come.
   The ring could watch the epoll too, with a poll that goes on answering, and the thread sleep on the
   ring; but a ring that two threads enter (see `sg_ring_round`) is not safe with those on every kernel.
   A poll that answers once is.
   `state`: 0 until its thread opens it, 1 open, -1 none, and its thread goes on with epoll. `rounds`:
   those of its thread since it last looked at the epoll. Where the tasks are long nothing goes to the rings (`sg_pool_long`). */
typedef struct { sg_uring u; int state; uint32_t rounds; } sg_ring_of;
static void sg_loop_open(const char* loc);
static sg_ring_of* sg_rings = NULL;
#define SG_NO_RING (-8)
/* A thread that finds answers in its ring looks at its epoll every so many rounds. */
#define SG_RING_ROUNDS 8
/* The ring of thread `i`, this one, is there, or there is none for it (`open`): its loop tells of it from now on. */
static void sg_ring_begin(int i, bool open) {
    sg_ring_of* r = &sg_rings[i];
    struct epoll_event e = { .events = EPOLLIN, .data.u64 = SG_LOOP_RING };
    if (open && epoll_ctl(sg_loops[i].fd, EPOLL_CTL_ADD, r->u.fd, &e) != 0) {
        sg_uring_close(&r->u);
        open = false;
    }
    __atomic_store_n(&r->state, open ? 1 : -1, __ATOMIC_RELEASE);
}
/* The ring of this thread, opened the first time it is asked for; NULL where it has none. */
static sg_ring_of* sg_ring_mine(void) {
    sg_worker* me = sg_worker_now;
    if (!me || !sg_rings) return NULL;
    int i = (int)(me - sg_pool.workers);
    sg_ring_of* r = &sg_rings[i];
    if (__builtin_expect(r->state == 0, 0)) sg_ring_begin(i, sg_uring_open(&r->u));
    return r->state > 0 ? r : NULL;
}
/* The kernel has answered: it is through with the memory of the call, and the task goes on. A cancel
   that came first has set the state, and the answer is taken all the same: bytes may have come. */
static void sg_ring_done(sg_wait* w, int res) {
    (void)__atomic_load_n(&w->posted, __ATOMIC_ACQUIRE);
    sg_task* job = w->d.job;
    sg_cancel* token = w->told_by;
    w->res = res;
    if (token) sg_mtx_lock(&token->lock);
    int waiting = SG_WAITING;
    if (__atomic_compare_exchange_n(&w->d.state, &waiting, SG_OVER, false, __ATOMIC_ACQ_REL, __ATOMIC_ACQUIRE) && token) sg_wait_unlink_listed(w);
    if (token) sg_mtx_unlock(&token->lock);
    __atomic_store_n(&w->settled, 2, __ATOMIC_RELEASE);
    SG_WAKE_PAUSE();
    sg_wake(job);
    sg_wait_end(w);
}
/* A cancel, under the clock's lock and the token's, or the task itself, on any thread: what the wait
   asked for is called off, and its answer ends the wait. The kernel is first told of what the ring owes
   it, which this may be among; it knows all of it before it looks, one call after the other having the
   ring to itself. One that is done already is not found, and its answer is on the way. */
static void sg_ring_cut(sg_delay* d) {
    sg_wait* w = (sg_wait*)d;
    sg_uring* u = &sg_rings[w->on.ring].u;
    for (uint32_t owed; (owed = sg_uring_owed(u)) > 0; sg_yield()) {
        sg_uring_enter(u, false, owed);
        if (sg_uring_owed(u) == 0) break;
    }
    (void)sg_uring_call_off(u, (uint64_t)(uintptr_t)w);
}
/* The task running now asks the ring of its thread for `ask` and waits for the answer (SG_WAITING); or
   SG_CANCELLED, or SG_NO_RING: the call is to be done without one. The kernel is told in the next round
   of the thread's loop, once its tasks have run, with whatever they asked for: at the latest after 61
   of them, or when the clock's thread has seen no round for a millisecond. */
static int sg_ring_wait(sg_wait* w, sg_uring_ask ask, sg_cancel* token, const char* loc) {
    if (sg_cancelled(token) || sg_job_cut()) return SG_CANCELLED;
    sg_loop_open(loc);
    /* An answer in the ring of a thread that computes is seen by no other before that one is in the kernel again. */
    if (__atomic_load_n(&sg_pool_long, __ATOMIC_RELAXED)) return SG_NO_RING;
    sg_ring_of* r = sg_ring_mine();
    if (!r) return SG_NO_RING;
    sg_uring_ask* e = sg_uring_room(&r->u);
    if (!e) return SG_NO_RING;
    sg_wait_init(w, sg_ring_cut);
    w->on.ring = (int)(r - sg_rings);
    w->ringed = true;
    /* The token's lock until the wait is on its list and asked for: a cancel finds both, or neither. */
    if (token) {
        sg_mtx_lock(&token->lock);
        if (token->cancelled) {
            sg_mtx_unlock(&token->lock);
            return SG_CANCELLED;
        }
        w->told = true;
        sg_wait_link_listed(w, token);
    }
    sg_wait_hold(w);
    ask.tag = (uint64_t)(uintptr_t)w;
    *e = ask;
    __atomic_store_n(&w->posted, 1, __ATOMIC_RELEASE);
    sg_uring_put(&r->u);
    sg_pool_owes = true;
    if (token) sg_mtx_unlock(&token->lock);
    return SG_WAITING;
}
/* A socket that the ring receives from, and whose task waited for it on its loop while the tasks were long, comes off the
   loop: every byte that came would be told of there, to nobody. */
static void sg_slot_off(int fd) {
    sg_slot* s = sg_slot_at(fd);
    if (!s || !(__atomic_load_n(&s->on, __ATOMIC_RELAXED) & 1)) return;
    sg_mtx* m = sg_slot_lock(fd);
    sg_mtx_lock(m);
    if ((s->on & 1) && !s->waits[0] && !s->waits[1] && !s->hang && epoll_ctl(sg_loops[s->owner - 1].fd, EPOLL_CTL_DEL, fd, NULL) == 0) {
        __atomic_store_n(&s->on, 0, __ATOMIC_RELAXED);
        s->ready = 0;
    }
    sg_mtx_unlock(m);
}
static int sg_ring_receive(sg_wait* w, int fd, uint8_t* to, int64_t len, sg_cancel* token, const char* loc) {
    int st = sg_ring_wait(w, (sg_uring_ask){ .op = SG_URING_RECEIVE, .fd = fd, .at = (uint64_t)(uintptr_t)to, .len = (uint32_t)sg_call_most(len) }, token, loc);
    if (st == SG_WAITING) sg_slot_off(fd);
    return st;
}
/* Whether what the ring answered is no answer to the call: it was called off without a cancel (the
   thread that told the kernel of it has ended), or a signal came. */
static inline bool sg_ring_again(int res) { return res == -ECANCELED || res == -EINTR || res == -EAGAIN; }
/* The answers that are in the ring are taken, as far as there is room for their tasks (`sg_loop_room`), and those
   woken: how many. A thread with nothing to do has room, and finds none only where there is none. */
static uint32_t sg_ring_take(sg_uring* u, bool wait) {
    uint32_t head = *u->read_to, n = __atomic_load_n(u->answered, __ATOMIC_ACQUIRE) - head, room = sg_loop_room();
    if (n > room) n = room;
    uint32_t tail = head + n;
    sg_drive_woke(wait, n);
    while (head != tail) {
        sg_uring_answer a = u->answers[head & (SG_URING_ANSWERS - 1)];
        /* The kernel may write the place again before the task that waited goes on. */
        __atomic_store_n(u->read_to, ++head, __ATOMIC_RELEASE);
        sg_ring_done((sg_wait*)(uintptr_t)a.tag, a.res);
    }
    return n;
}
/* One round of loop `i`, as `sg_epoll_round`, for a thread with a ring: the kernel is told of what the
   tasks asked for, the answers are taken, and the epoll is looked at where there were none, or not for
   some rounds. The thread sleeps there, once the kernel knows of everything. Another thread than the
   ring's own, the clock's, does the same for a busy thread, without sleeping. */
static void sg_ring_round(sg_ring_of* r, int i, bool wait) {
    sg_uring* u = &r->u;
    bool mine = sg_worker_now == &sg_pool.workers[i];
    uint32_t owed = sg_uring_owed(u);
    if (owed || sg_uring_calls(u)) sg_uring_enter(u, mine, owed);
    uint32_t came = sg_ring_take(u, wait);
    owed = sg_uring_owed(u);
    if (mine) sg_pool_owes = owed > 0;
    if (came && mine && ++r->rounds < SG_RING_ROUNDS) return;
    if (mine) r->rounds = 0;
    bool sleep = wait && !came && !owed;
    /* What is found without sleeping is found awake. */
    if (!sleep) sg_drive_woke(wait, 1);
    sg_epoll_round(i, sleep);
    if (sg_uring_calls(u)) sg_uring_enter(u, mine, 0);
    (void)sg_ring_take(u, wait);
}
static void sg_loop_round(int i, bool wait) {
    sg_ring_of* r = sg_rings ? &sg_rings[i] : NULL;
    if (r && sg_worker_now == &sg_pool.workers[i]) (void)sg_ring_mine();
    if (r && __atomic_load_n(&r->state, __ATOMIC_ACQUIRE) > 0) sg_ring_round(r, i, wait);
    else sg_epoll_round(i, wait);
}
/* All the loops in one epoll, for threads that sleep on them together (choice 4426, see `sg_pool_long`): the loop of
   each is on it once, and told of at the edge, so what comes to one wakes one of them. They are put on it as they are first
   needed, and stay. It is opened with the loops, so that a server holds as many descriptors under load as before. */
static int sg_loops_all = -1;
static bool sg_loops_put(int i, int how) {
    struct epoll_event e = { .events = EPOLLIN | EPOLLET, .data.u64 = (uint64_t)i };
    return epoll_ctl(sg_loops_all, how, sg_loops[i].fd, &e) == 0;
}
static bool sg_loops_join(void) {
    static bool joined = false;
    for (int i = 0; !joined && i < sg_pool.most; i++) {
        if (!sg_loops_put(i, EPOLL_CTL_ADD)) return false;
    }
    joined = true;
    return true;
}
static int sg_loops_sleep(void) {
    struct epoll_event e;
    int n = epoll_wait(sg_loops_all, &e, 1, -1);
    return n == 1 ? (int)e.data.u64 : -1;
}
/* Loop `i`, which `sg_loops_sleep` told of, is told of again if anything is left on it. */
static void sg_loops_again(int i) { (void)sg_loops_put(i, EPOLL_CTL_MOD); }
/* Whether the loops have rings: the system gives one, and nobody said `SG_IO_URING=off`. The one it gave is `u`. */
static bool sg_rings_given(sg_uring* u) {
    const char* how = getenv("SG_IO_URING");
    if (how && strcmp(how, "off") == 0) return false;
    if (how && *how) fprintf(stderr, "SG_IO_URING is set to something other than `off`; it is passed over\n");
    return sg_uring_open(u);
}
#endif
/* The thread waiting on loop `i` is woken: it is to search (see `sg_pool_notify`), or a wait for a
   program on the first loop was cancelled. */
static void sg_loop_kick(int i) {
#if defined(__linux__)
    uint64_t one = 1;
    while (write(sg_loops[i].kick, &one, sizeof one) < 0 && errno == EINTR) {}
#else
    struct kevent k;
    EV_SET(&k, 0, EVFILT_USER, 0, NOTE_TRIGGER, 0, NULL);
    kevent(sg_loops[i].fd, &k, 1, NULL, 0, NULL);
#endif
}
static void sg_loop_open(const char* loc) {
    if (__atomic_load_n(&sg_loop_open_now, __ATOMIC_ACQUIRE)) return;
    bool opened = false;
    sg_mtx_lock(&sg_loop_lock);
    if (!sg_loop_open_now) {
        int most = sg_pool_count();
        sg_loops = calloc((size_t)most, sizeof *sg_loops);
        if (!sg_loops) abort();
        SG_KEPT(1);
        for (int i = 0; i < most; i++) {
#if defined(__linux__)
            sg_loops[i].fd = epoll_create1(EPOLL_CLOEXEC);
            sg_loops[i].kick = eventfd(0, EFD_NONBLOCK | EFD_CLOEXEC);
            if (sg_loops[i].fd < 0 || sg_loops[i].kick < 0) sg_refused(errno, "the loop of the network", loc);
            struct epoll_event e = { .events = EPOLLIN, .data.u64 = 0 };
            if (epoll_ctl(sg_loops[i].fd, EPOLL_CTL_ADD, sg_loops[i].kick, &e) != 0) sg_refused(errno, "the loop of the network", loc);
#else
            sg_loops[i].fd = kqueue();
            sg_loops[i].kick = -1;
            if (sg_loops[i].fd < 0) sg_refused(errno, "the loop of the network", loc);
            fcntl(sg_loops[i].fd, F_SETFD, FD_CLOEXEC);
            struct kevent k;
            EV_SET(&k, 0, EVFILT_USER, EV_ADD | EV_CLEAR, 0, 0, NULL);
            if (kevent(sg_loops[i].fd, &k, 1, NULL, 0, NULL) != 0) sg_refused(errno, "the loop of the network", loc);
#endif
        }
#if defined(__linux__)
        sg_uring first;
        if (sg_rings_given(&first)) {
            sg_rings = calloc((size_t)most, sizeof *sg_rings);
            if (!sg_rings) abort();
            SG_KEPT(1);
            /* A thread of the pool keeps the ring it asked for: a ring is as dear as a thread. */
            if (sg_worker_now) {
                int mine = (int)(sg_worker_now - sg_pool.workers);
                sg_rings[mine].u = first;
                sg_ring_begin(mine, true);
            } else {
                sg_uring_close(&first);
            }
        }
        sg_loops_all = most > 1 ? epoll_create1(EPOLL_CLOEXEC) : -1;
        if (sg_loops_all >= 0) {
            sg_pool_join = sg_loops_join;
            sg_pool_sleep = sg_loops_sleep;
            sg_pool_again = sg_loops_again;
        }
#endif
        for (int i = 0; i < SG_SLOT_LOCKS; i++) sg_mtx_init(&sg_slot_locks[i]);
        __atomic_store_n(&sg_net_forget, sg_slot_forget, __ATOMIC_RELEASE);
        __atomic_store_n(&sg_loop_open_now, 1, __ATOMIC_RELEASE);
        opened = true;
    }
    sg_mtx_unlock(&sg_loop_lock);
    /* Outside the loops' lock, which a cancel takes under the clock's (see `sg_proc_cut`). */
    if (opened) {
        sg_pool_drive(sg_loop_round, sg_loop_kick, loc);
        sg_watch_start(loc);
    }
}
#endif
#if !defined(_WIN32)
/* Socket `fd` goes on the loop for `bit` (1 reading, 2 writing), under the lock of its slot, next to
   what it is there for already. Only for what a task waits for: every datagram that left would be
   told as room to write, and with no one waiting for that, a round of the loop went to each (choice
   4419). On Linux also 4, only the other side's close, which every socket there is watched for. */
static int sg_slot_arm(int fd, sg_slot* s, int bit) {
    uint64_t tag = ((uint64_t)s->gen << 32) | ((uint64_t)(uint32_t)fd << 1) | 1;
    if (!s->owner) s->owner = sg_pool_place() + 1;
    int loop = sg_loops[s->owner - 1].fd;
#if defined(__linux__)
    int want = s->on | bit | 4;
    struct epoll_event e = { .events = (want & 1 ? EPOLLIN : 0) | (want & 2 ? EPOLLOUT : 0) | EPOLLRDHUP | EPOLLET, .data.u64 = tag };
    if (epoll_ctl(loop, s->on ? EPOLL_CTL_MOD : EPOLL_CTL_ADD, fd, &e) != 0 && (errno != EEXIST || epoll_ctl(loop, EPOLL_CTL_MOD, fd, &e) != 0)) return sg_os_error();
    __atomic_store_n(&s->on, (uint8_t)want, __ATOMIC_RELAXED);
#else
    struct kevent k;
    EV_SET(&k, fd, bit == 1 ? EVFILT_READ : EVFILT_WRITE, EV_ADD | EV_CLEAR, 0, 0, (void*)(uintptr_t)tag);
    if (kevent(loop, &k, 1, NULL, 0, NULL) != 0) return sg_os_error();
    s->on |= (uint8_t)bit;
#endif
    return 0;
}
#endif
/* A cancel, under the clock's lock: a task still in the slot is taken out and goes on. One the
   loop took out already is woken by the loop. */
static void sg_wait_cut(sg_delay* d) {
    sg_wait* w = (sg_wait*)d;
    sg_mtx* m = sg_slot_lock(w->on.fd);
    sg_mtx_lock(m);
    bool mine = w->listed;
    if (mine) {
        sg_slot* s = sg_slot_at(w->on.fd);
#if defined(_WIN32)
        sg_wait** at = w->either ? &s->either : &s->waits[w->write ? 1 : 0];
#else
        sg_wait** at = &s->waits[w->write ? 1 : 0];
#endif
        while (*at != w) at = &(*at)->after;
        *at = w->after;
        w->listed = false;
    }
    sg_mtx_unlock(m);
    if (mine) {
        sg_task* job = d->job;
        __atomic_store_n(&w->settled, 2, __ATOMIC_RELEASE);
        SG_WAKE_PAUSE();
        sg_wake(job);
        sg_wait_end(w);
    }
}
/* The task running now waits for socket `fd` to be ready (`write`: to take bytes), after a call
   of the system found it not ready; `seen` is what `sg_slot_tick` gave before that call. If the
   loop has seen the socket ready since, the call is tried again (SG_AGAIN); otherwise the task
   waits in the slot (SG_WAITING). Or SG_CANCELLED, or the code the system gave. Several tasks may
   wait for one socket (a `shared` listener or `UdpSocket`): all of them are woken. */
static int sg_wait_list(sg_wait* w, int fd, int bit, bool foreign, uint32_t seen, sg_cancel* token, const char* loc);
static int sg_wait_start(sg_wait* w, int fd, bool write, uint32_t seen, sg_cancel* token, const char* loc) {
    return sg_wait_list(w, fd, write ? 2 : 1, false, seen, token, loc);
}
/* As `sg_wait_start`, for `bit`: 1 to be read, 2 written, and on Windows 3 either, for a wait of
   `SystemSocket.waitAsync` (`foreign`), which marks a slot it is the first to put on a loop. */
static int sg_wait_list(sg_wait* w, int fd, int bit, bool foreign, uint32_t seen, sg_cancel* token, const char* loc) {
    sg_wait_init(w, sg_wait_cut);
    w->write = bit == 2;
    w->either = bit == 3;
    w->told = token != NULL;
    w->on.fd = fd;
    if (sg_cancelled(token) || sg_job_cut()) return SG_CANCELLED;
    sg_loop_open(loc);
    sg_slot* s = sg_slot_make(fd);
    if (!s) return SG_E_MFILE;
    int code = 0;
    /* The token's lock, not the clock's (1874): a cancel holds both, so it either finds the wait
       on the token's list or comes before and is seen here. */
    if (token) {
        sg_mtx_lock(&token->lock);
        if (token->cancelled) {
            sg_mtx_unlock(&token->lock);
            return SG_CANCELLED;
        }
    }
    sg_mtx* m = sg_slot_lock(fd);
    sg_mtx_lock(m);
#if defined(_WIN32)
    if (foreign && !s->owner) s->foreign = 1;
#else
    (void)foreign;
#endif
    if ((s->on & bit) != bit) code = sg_slot_arm(fd, s, bit);
    if (!code) {
        if ((s->ready & bit) && __atomic_load_n(&s->tick, __ATOMIC_RELAXED) != seen) {
            code = SG_AGAIN;
        } else {
            s->ready &= (uint8_t)~bit;
#if defined(_WIN32)
            sg_wait** at = bit == 3 ? &s->either : &s->waits[bit - 1];
#else
            sg_wait** at = &s->waits[bit - 1];
#endif
            w->after = *at;
            *at = w;
            w->listed = true;
            sg_wait_hold(w);
            if (token) sg_wait_link_listed(w, token);
        }
    }
    sg_mtx_unlock(m);
    if (token) sg_mtx_unlock(&token->lock);
    return code ? code : SG_WAITING;
}
#if defined(_WIN32)
/* A wait of `SystemSocket.waitAsync` is over: a slot it put on a loop (`foreign`), in which no one
   waits any more, is let go of as that of a closed socket is, its question called back, so nothing
   of the socket is kept after the call: the library may close it, and another socket get its
   number. A slot a type of `std` put on a loop is the type's, and stays. */
static void sg_slot_let_go(int fd) {
    sg_slot* s = sg_slot_at(fd);
    if (!s) return;
    sg_mtx* m = sg_slot_lock(fd);
    sg_mtx_lock(m);
    if (s->foreign && !s->waits[0] && !s->waits[1] && !s->either && !s->hang) {
        if (s->poll) {
            sg_iosb io;
            sg_NtCancelIoFileEx(sg_afd_of(fd, s), &s->poll->io, &io);
            s->poll = NULL;
        }
        s->on = 0;
        s->ready = 0;
        s->base = NULL;
        s->foreign = 0;
        if (s->owner) {
            sg_pool_unplace(s->owner - 1);
            s->owner = 0;
        }
    }
    sg_mtx_unlock(m);
}
#endif
/* `System.hangUpCancels(stream, source)` (choice 3433): the loop cancels source `c` when it sees
   the other side of socket `fd` close or break the connection off, in place of the source given
   before; NULL cancels none. The loop sees it on the registration the socket already has for its
   reads (`EPOLLRDHUP`, kqueue's `EV_EOF`, the driver's `DISCONNECT` and `ABORT` on Windows), so a
   request costs nothing; a socket the loop has seen close already cancels it at once. Bytes that
   wait to be read do not hide the close. The slot holds the source until it is cancelled, another
   is given, or the socket is closed. */
static const char sg_hang_loc[] = "\n  while watching for the end of a connection\n";
static void sg_net_hang_up(int fd, sg_cancel* c) {
    sg_loop_open(sg_hang_loc);
    sg_slot* s = sg_slot_make(fd);
    if (!s) return;
    sg_cancel* now = NULL;
    sg_mtx* m = sg_slot_lock(fd);
    sg_mtx_lock(m);
    sg_cancel* old = s->hang;
    s->hang = NULL;
    if (c && !sg_cancelled(c)) {
        s->hang = sg_cancel_more(c);
#if defined(_WIN32)
        int code = (s->ready & 4) || (s->on & 4) ? 0 : sg_slot_arm(fd, s, 4);
#elif defined(__linux__)
        int code = s->on & 5 ? 0 : sg_slot_arm(fd, s, sg_rings ? 4 : 1);
#else
        int code = s->on & 1 ? 0 : sg_slot_arm(fd, s, 1);
#endif
        if (code) s->ready |= 4;
        now = sg_slot_hung(s);
    }
    sg_mtx_unlock(m);
    sg_slot_hang_up(now);
    sg_cancel_less(old);
}

/* A name looked up on a thread of input and output. */
typedef struct { sg_far away; char host[256]; char port[6]; sg_addrinfo* list; int code; } sg_lookup;
static void sg_lookup_run(sg_far* f) {
    sg_lookup* x = (sg_lookup*)f;
    x->code = sg_net_lookup(x->host, x->port, false, &x->list);
}
static void sg_lookup_lost(sg_far* f) {
    sg_lookup* x = (sg_lookup*)f;
    if (!x->code) sg_freeaddrinfo(x->list);
}

/* An async call of the network, in the frame of the task: what it is, where it is, and what it
   gives (`code`: 0, the code of the system, SG_HOST_NOT_FOUND, or SG_CUT for a cancel; `out`:
   the socket that `acceptAsync` and `connectAsync` give, `done`: the bytes of `receiveAsync`). */
enum { SG_ACCEPT, SG_RECEIVE, SG_SEND, SG_CONNECT, SG_UDP_SEND, SG_UDP_RECEIVE, SG_UDP_PEEK, SG_SENDV, SG_FILL };
/* For how many times `SG_AT_ONCE_MOST` a task keeps its thread with calls of this kind that never wait, 0 for as
   long as they do not (`sg_at_once`). One that receives from a connection: once, so uploads beside each other go
   evenly. One that sends is ahead of the one that reads and loses some of that whenever it makes way, and a reader
   that has caught up sleeps and is woken for each piece. One with datagrams often serves everybody on one socket:
   once it has gone to another thread the pool wakes more often for the same work, however seldom it makes way, so
   it does where no other thread can take what waits. Whoever takes connections takes all there are (choice 3465). */
static inline int sg_net_times(int kind) {
    switch (kind) {
        case SG_RECEIVE: case SG_FILL: return 1;
        case SG_SEND: case SG_SENDV: return 10;
        case SG_UDP_SEND: case SG_UDP_RECEIVE: case SG_UDP_PEEK: return __atomic_load_n(&sg_pool.most, __ATOMIC_RELAXED) == 1 ? 10 : 0;
        default: return 0;
    }
}
enum { SG_NET_TRY, SG_NET_WAIT, SG_NET_LOOKUP, SG_NET_CONNECT, SG_NET_DONE, SG_NET_RING, SG_NET_TURN };
#define SG_CUT (-6)
typedef struct {
    sg_wait w;
    int kind;
    int phase;
    int fd;
    /* What `sg_slot_tick` gave before the call of the system last tried the socket. */
    uint32_t seen;
    sg_cancel* token;
    const char* loc;
    uint8_t* to;
    const uint8_t* from;
    int64_t len;
    int64_t done;
    int code;
    int out;
    union {
        /* `connect`: its host, its port and their addresses, made for the call alone, so that the
           frame of every task that receives or sends does not carry 270 bytes it never uses. */
        struct sg_net_name* name;
        /* A datagram: where it goes (`at_len` 0 for the address of `connect`), or where it came from. */
        sg_sockaddr at;
        /* `sendPiecesAsync`: the pieces (`len` of them, `done` sent whole), and the bytes of the
           next that went out. */
        struct { const struct sg_piece* pieces; int64_t off; } v;
        /* `fillAsync` of the reader of a connection: the reader, and where the bytes its block
           held ended when the call began, counted as `done` counts; `done` gives whether more came. */
        struct { sg_reader* r; int64_t base; } f;
    };
    socklen_t at_len;
    /* The ring gave no answer to it: it goes on with epoll. */
    bool plain;
} sg_net_op;
typedef struct sg_net_name {
    sg_addrinfo* list;
    sg_addrinfo* next;
    char host[256];
    char port[6];
    /* `UnixStream.connectAsync(path)`: the path, connected to when the call starts. */
    sg_str path;
} sg_net_name;
/* An async call makes the socket stop blocking, once. */
static inline sg_net_op sg_net_accept_op(sg_listener* l, sg_cancel* token, const char* loc) {
    if (!__atomic_load_n(&l->nb, __ATOMIC_ACQUIRE)) {
        sg_net_nonblock(l->fd);
        __atomic_store_n(&l->nb, 1, __ATOMIC_RELEASE);
    }
    /* `to`: the listener, for a connection of TCP to have what it gives (`sg_net_given`). */
    return (sg_net_op){ .kind = SG_ACCEPT, .fd = l->fd, .token = token, .loc = loc, .out = -1, .to = l->unix ? NULL : (uint8_t*)l };
}
/* The two halves of a connection that was split may both be used for the first time at once, so
   `nb` is atomic, as a listener's is. */
static inline void sg_socket_nonblock(sg_socket* s) {
    if (!__atomic_load_n(&s->nb, __ATOMIC_ACQUIRE)) {
        sg_net_nonblock(s->fd);
        __atomic_store_n(&s->nb, true, __ATOMIC_RELEASE);
    }
}
static inline sg_net_op sg_net_receive_op(sg_socket* s, uint8_t* to, int64_t len, sg_cancel* token, const char* loc) {
    sg_socket_nonblock(s);
    return (sg_net_op){ .kind = SG_RECEIVE, .fd = s->fd, .token = token, .loc = loc, .to = to, .len = len, .out = -1 };
}
static inline sg_net_op sg_net_send_op(sg_socket* s, const uint8_t* from, int64_t len, sg_cancel* token, const char* loc) {
    sg_socket_nonblock(s);
    return (sg_net_op){ .kind = SG_SEND, .fd = s->fd, .token = token, .loc = loc, .from = from, .len = len, .out = -1 };
}
/* `fillAsync` of the reader of a connection waits in the frame as `receiveAsync` does, with no
   room of its own beside the one every call of the network shares. */
static inline sg_net_op sg_net_fill_op(sg_reader* r, sg_cancel* token, const char* loc) {
    sg_socket_nonblock(r->sock);
    return (sg_net_op){ .kind = SG_FILL, .fd = r->fd, .token = token, .loc = loc, .out = -1, .f = { r, r->done + (r->len - r->at) } };
}
static inline sg_net_op sg_net_sendv_op(sg_socket* s, const sg_piece* pieces, int64_t count, sg_cancel* token, const char* loc) {
    sg_socket_nonblock(s);
    return (sg_net_op){ .kind = SG_SENDV, .fd = s->fd, .token = token, .loc = loc, .len = count, .out = -1, .v = { pieces, 0 } };
}
/* A datagram socket may be waited for by several tasks at once (a `shared` `UdpSocket`), as a
   listener may. */
static inline sg_net_op sg_net_udp_send_op(int64_t fd, const uint8_t* from, int64_t len, bool to, bool v6, uint64_t high, uint64_t low, int32_t port, uint32_t scope, sg_cancel* token, const char* loc) {
    sg_udp_nonblock((int)fd);
    sg_net_op op = { .kind = SG_UDP_SEND, .fd = (int)fd, .token = token, .loc = loc, .from = from, .len = len, .out = -1 };
    if (to) op.at_len = sg_udp_at(v6, high, low, port, scope, &op.at);
    return op;
}
/* `peek` leaves the datagram in the socket (`SG_UDP_PEEK`). */
static inline sg_net_op sg_net_udp_receive_op(int64_t fd, uint8_t* to, int64_t len, bool peek, sg_cancel* token, const char* loc) {
    sg_udp_nonblock((int)fd);
    return (sg_net_op){ .kind = peek ? SG_UDP_PEEK : SG_UDP_RECEIVE, .fd = (int)fd, .token = token, .loc = loc, .to = to, .len = len, .out = -1 };
}
static sg_net_op sg_net_connect_op(sg_str address, sg_cancel* token, const char* loc) {
    sg_net_op op = { .kind = SG_CONNECT, .fd = -1, .token = token, .loc = loc, .out = -1 };
    op.name = calloc(1, sizeof *op.name);
    if (!op.name) abort();
    if (!sg_net_split(address, op.name->host, op.name->port) || op.name->host[0] == 0) op.code = SG_HOST_NOT_FOUND;
    return op;
}
/* `UnixStream.connectAsync(path)`: the connection is made when the call starts, at once (see
   `sg_net_unix_dial`); the path is borrowed for the call. */
static sg_net_op sg_net_unix_connect_op(sg_str path, sg_cancel* token, const char* loc) {
    sg_net_op op = { .kind = SG_CONNECT, .fd = -1, .token = token, .loc = loc, .out = -1 };
    op.name = calloc(1, sizeof *op.name);
    if (!op.name) abort();
    op.name->path = path;
    op.name->port[0] = 'u';
    return op;
}
static bool sg_net_finish(sg_net_op* op, int code) {
    if (op->kind == SG_CONNECT && op->name) {
        if (op->name->list) sg_freeaddrinfo(op->name->list);
        free(op->name);
        op->name = NULL;
    }
    op->code = code;
    op->phase = SG_NET_DONE;
    return true;
}
/* The next address of the host is tried, until one takes the connection. */
static bool sg_net_connect_next(sg_net_op* op) {
    while (op->name->next) {
        const sg_addrinfo* a = op->name->next;
        op->name->next = a->ai_next;
        int code = sg_net_try(a, &op->fd, true);
        if (!code) { op->out = op->fd; return sg_net_finish(op, 0); }
        if (code == SG_E_PROGRESS) {
            int st = sg_wait_start(&op->w, op->fd, true, sg_slot_tick(op->fd), op->token, op->loc);
            if (st == SG_WAITING) { op->phase = SG_NET_CONNECT; return false; }
            if (st == SG_AGAIN) {
                code = sg_net_made(op->fd);
                if (!code) { op->out = op->fd; return sg_net_finish(op, 0); }
            } else if (st == SG_CANCELLED) {
                sg_net_close(op->fd);
                return sg_net_finish(op, SG_CUT);
            } else {
                code = st;
            }
            sg_net_close(op->fd);
        }
        op->code = code;
    }
    return sg_net_finish(op, op->code ? op->code : SG_E_REFUSED);
}
#if !defined(_WIN32)
/* A receive that gave fewer bytes than there was room for has emptied the connection, as Tokio
   takes it on epoll and kqueue: unless the loop has seen the socket ready since `seen`, it is
   marked not ready, and the next receive waits for the loop rather than try the socket and be
   told so. Not once the loop has seen the other side close (`ready` 4, which stays): its end may
   still be there to read after the bytes, and no edge would tell of it again, as Tokio keeps its
   READ_CLOSED. A socket closed meanwhile has its slot cleared, so its number used again starts
   ready. */
static void sg_slot_dry(int fd, int bit, uint32_t seen) {
    sg_slot* s = sg_slot_at(fd);
    if (!s) return;
    sg_mtx* m = sg_slot_lock(fd);
    sg_mtx_lock(m);
    if ((s->on & bit) && !(s->ready & 4) && __atomic_load_n(&s->tick, __ATOMIC_RELAXED) == seen) s->ready &= (uint8_t)~bit;
    sg_mtx_unlock(m);
}
/* Whether socket `fd` is on the loop for `bit` and has not been ready since it was found empty. */
static bool sg_slot_is_dry(int fd, int bit) {
    sg_slot* s = sg_slot_at(fd);
    if (!s) return false;
    sg_mtx* m = sg_slot_lock(fd);
    sg_mtx_lock(m);
    bool dry = (s->on & bit) && !(s->ready & bit) && !(s->ready & 4);
    sg_mtx_unlock(m);
    return dry;
}
#endif
#if defined(__linux__)
/* The call goes to the ring of this thread, if there is one and the call is one for it: SG_WAITING,
   SG_CANCELLED or SG_NO_RING. A receive goes there untried, since the bytes of the next question are
   seldom there yet, and the kernel looks first. A send goes there where the thread has more to do, whose
   calls it shares; alone it is done at once, so the other side has it no later (`full`: once it found the
   connection full). The kernel sends all of it before it answers. */
static int sg_net_ring(sg_net_op* op, bool full) {
    /* `sg_rings` is looked at once the loops are open, not before: the thread that opens them writes it. */
    if (__atomic_load_n(&sg_loop_open_now, __ATOMIC_ACQUIRE) && !sg_rings) return SG_NO_RING;
    if (op->plain || op->done >= op->len) return SG_NO_RING;
    int st = SG_NO_RING;
    if (op->kind == SG_RECEIVE) {
        st = sg_ring_receive(&op->w, op->fd, op->to, op->len, op->token, op->loc);
    } else if (op->kind == SG_SEND && (full || (sg_worker_now && (sg_pool_owes || sg_worker_has(sg_worker_now))))) {
        st = sg_ring_wait(&op->w, (sg_uring_ask){ .op = SG_URING_SEND, .fd = op->fd, .at = (uint64_t)(uintptr_t)(op->from + op->done), .len = (uint32_t)sg_call_most(op->len - op->done), .what = MSG_NOSIGNAL | MSG_WAITALL }, op->token, op->loc);
    }
    if (st == SG_WAITING) op->phase = SG_NET_RING;
    return st;
}
#endif
/* Goes on with the call until it is done (true) or waits (false): it waits for the socket on the
   loop, or for the name on a thread. */
static bool sg_net_go(sg_net_op* op) {
    if (op->phase == SG_NET_TRY) {
        if (sg_cancelled(op->token) || sg_job_cut()) return sg_net_finish(op, SG_CUT);
        if (op->kind == SG_CONNECT) {
            if (op->code) return sg_net_finish(op, op->code);
            if (op->name->port[0] == 'u') {
                int fd = -1;
                int code = sg_net_unix_dial(op->name->path, &fd, true);
                if (!code) op->out = fd;
                return sg_net_finish(op, code);
            }
            if (sg_net_lookup(op->name->host, op->name->port, true, &op->name->list) == 0) {
                op->name->next = op->name->list;
                return sg_net_connect_next(op);
            }
            op->name->list = NULL;
            sg_lookup* f = calloc(1, sizeof *f);
            if (!f) abort();
            f->away.run = sg_lookup_run;
            f->away.lost = sg_lookup_lost;
            f->away.keep = true;
            memcpy(f->host, op->name->host, sizeof f->host);
            memcpy(f->port, op->name->port, sizeof f->port);
            if (sg_far_start(&f->away, &op->w, op->token, op->loc) == SG_CANCELLED) return sg_net_finish(op, SG_CUT);
            op->phase = SG_NET_LOOKUP;
            return false;
        }
        op->phase = SG_NET_WAIT;
    }
#if defined(__linux__)
    int st = sg_net_ring(op, false);
    if (st == SG_WAITING) return false;
    if (st == SG_CANCELLED) return sg_net_finish(op, SG_CUT);
#endif
    int times = sg_net_times(op->kind);
    if (times > 0 && sg_at_once(times)) {
        sg_wait_turn(&op->w);
        op->phase = SG_NET_TURN;
        return false;
    }
    for (bool first = true;; first = false) {
        int code = 0;
        op->seen = sg_slot_tick(op->fd);
        if (op->kind == SG_ACCEPT) {
            code = sg_net_accept_now(op->fd, &op->out, true);
            if (!code && op->to) sg_net_given((sg_listener*)op->to, op->out);
        } else if (op->kind == SG_RECEIVE) {
#if !defined(_WIN32)
            /* The last receive emptied the connection: the task waits for the loop at once. */
            if (first && sg_slot_is_dry(op->fd, 1)) {
                code = SG_E_AGAIN;
            } else {
                code = sg_net_recv_now(op->fd, op->to, op->len, &op->done);
                if (!code && op->done > 0 && op->done < op->len) sg_slot_dry(op->fd, 1, op->seen);
            }
#else
            (void)first;
            code = sg_net_recv_now(op->fd, op->to, op->len, &op->done);
#endif
        } else if (op->kind == SG_UDP_SEND) {
            code = sg_udp_send_now(op->fd, op->from, op->len, op->at_len ? &op->at : NULL, op->at_len, 0);
        } else if (op->kind == SG_UDP_RECEIVE || op->kind == SG_UDP_PEEK) {
            code = sg_udp_recv_now(op->fd, op->to, op->len, &op->at, &op->done, op->kind == SG_UDP_PEEK ? MSG_PEEK : 0);
        } else if (op->kind == SG_FILL) {
            /* More since the call began, or the end: done. A full block is `TooLong`. A receive
               that took less than the room emptied the connection, as for `SG_RECEIVE`. */
            sg_reader* r = op->f.r;
            if (r->done + (r->len - r->at) > op->f.base || r->ended) {
                op->done = r->done + (r->len - r->at) > op->f.base;
            } else if (!(code = sg_reader_full(r))) {
#if !defined(_WIN32)
                if (sg_slot_is_dry(op->fd, 1)) {
                    code = SG_E_AGAIN;
                } else
#endif
                {
                    sg_sock_room(r);
#if defined(__linux__)
                    if (!op->plain && !r->own) {
                        st = sg_ring_receive(&op->w, op->fd, r->block + r->len, r->cap - r->len, op->token, op->loc);
                        if (st == SG_CANCELLED) return sg_net_finish(op, SG_CUT);
                        if (st == SG_WAITING) {
                            op->phase = SG_NET_RING;
                            return false;
                        }
                    }
#endif
                    int64_t got = 0, room = r->cap - r->len;
                    code = sg_net_take_now(op->fd, r->block + r->len, room, &got, r->own);
                    if (!code) {
                        if (got == 0) r->ended = true;
                        r->len += got;
                        op->done = got > 0;
#if !defined(_WIN32)
                        if (got > 0 && got < room) sg_slot_dry(op->fd, 1, op->seen);
#endif
                    }
                }
            }
            (void)first;
        } else if (op->kind == SG_SENDV) {
            for (;;) {
                while (op->done < op->len && op->v.pieces[op->done].len == op->v.off) { op->done++; op->v.off = 0; }
                if (op->done == op->len) break;
                bool short_put = false;
                if ((code = sg_net_sendv_now(op->fd, op->v.pieces, op->len, &op->done, &op->v.off, &short_put))) break;
#if !defined(_WIN32)
                /* Fewer bytes taken than given: the connection is full, as for `send`. */
                if (short_put) {
                    code = SG_E_AGAIN;
                    break;
                }
#else
                (void)short_put;
#endif
            }
        } else {
            while (op->done < op->len) {
                int64_t sent = 0;
                if ((code = sg_net_send_now(op->fd, op->from + op->done, op->len - op->done, &sent))) break;
                op->done += sent;
#if !defined(_WIN32)
                /* Fewer bytes taken than given: the connection is full, as Tokio takes it on epoll
                   and kqueue, and the task waits for the loop rather than try again and be told so. */
                if (op->done < op->len) {
                    code = SG_E_AGAIN;
                    break;
                }
#endif
            }
        }
        if (!code) return sg_net_finish(op, 0);
        if (sg_net_again(code, op->kind == SG_ACCEPT)) continue;
        if (code != SG_E_AGAIN) return sg_net_finish(op, code);
#if defined(__linux__)
        if (op->kind == SG_SEND) {
            st = sg_net_ring(op, true);
            if (st == SG_WAITING) return false;
            if (st == SG_CANCELLED) return sg_net_finish(op, SG_CUT);
        }
#else
        int st;
#endif
        st = sg_wait_start(&op->w, op->fd, op->kind == SG_SEND || op->kind == SG_SENDV || op->kind == SG_UDP_SEND, op->seen, op->token, op->loc);
        if (st == SG_WAITING) return false;
        if (st == SG_AGAIN) continue;
        return sg_net_finish(op, st == SG_CANCELLED ? SG_CUT : st);
    }
}
#if defined(__linux__)
/* What the ring brought the reader goes behind what its block holds: also after a cancel, which so loses
   nothing. An error stays in `res` for whoever asks. */
static void sg_ring_came(sg_reader* r, sg_wait* w) {
    if (!w->ringed || w->res < 0) return;
    if (w->res == 0) r->ended = true;
    r->len += w->res;
    w->ringed = false;
}
#define SG_READER_CAME(r, w) sg_ring_came(r, w)
/* The ring has answered the call: whether it is done. Bytes that came or went before a cancel count. */
static bool sg_net_answered(sg_net_op* op) {
    int res = op->w.res;
    if (res < 0) {
        /* Called off, and the token or the task says why; or no answer, and it goes on with epoll. */
        op->plain = true;
        op->phase = SG_NET_TRY;
        return sg_ring_again(res) ? sg_net_go(op) : sg_net_finish(op, -res);
    }
    if (op->kind == SG_FILL) {
        sg_ring_came(op->f.r, &op->w);
        op->done = res > 0;
        return sg_net_finish(op, 0);
    }
    op->done += res;
    if (op->kind == SG_RECEIVE || op->done == op->len) return sg_net_finish(op, 0);
    op->phase = SG_NET_TRY;
    return sg_net_go(op);
}
#else
#define SG_READER_CAME(r, w) ((void)0)
#endif
/* After the task is woken: whether the call is done. */
static bool sg_net_more(sg_net_op* op) {
    if (op->phase == SG_NET_DONE) return true;
    if (!sg_wait_settled(&op->w)) return false;
    if (op->phase == SG_NET_TURN) {
        op->phase = SG_NET_TRY;
        return sg_net_go(op);
    }
    int state = sg_wait_state(&op->w);
#if defined(__linux__)
    if (op->phase == SG_NET_RING) return sg_net_answered(op);
#endif
    if (op->phase == SG_NET_LOOKUP) {
        if (state == SG_CANCELLED) return sg_net_finish(op, SG_CUT);
        sg_lookup* f = (sg_lookup*)op->w.on.away;
        int code = f->code;
        op->name->list = code ? NULL : f->list;
        free(f);
        if (code) return sg_net_finish(op, code);
        op->name->next = op->name->list;
        return sg_net_connect_next(op);
    }
    if (op->phase == SG_NET_CONNECT) {
        if (state == SG_CANCELLED) { sg_net_close(op->fd); return sg_net_finish(op, SG_CUT); }
        int code = sg_net_made(op->fd);
        if (!code) { op->out = op->fd; return sg_net_finish(op, 0); }
        sg_net_close(op->fd);
        op->code = code;
        return sg_net_connect_next(op);
    }
    if (state == SG_CANCELLED) return sg_net_finish(op, SG_CUT);
    return sg_net_go(op);
}
/* An async read of the reader of a connection that its block cannot answer yet: what has come is
   received into the block, and when nothing has, the task waits for the connection on the loop.
   SG_WAITING; SG_CANCELLED; or SG_OVER, when the read can be done in place, or with `*code` set,
   when it fails. What comes stays in the block, so a cancel loses nothing. */
static int sg_reader_net(sg_reader* r, int need, int64_t want, sg_wait* w, sg_cancel* token, const char* loc, int* code) {
    sg_socket* s = r->sock;
    sg_socket_nonblock(s);
    *code = 0;
#if defined(__linux__)
    /* The ring's error, or none for this call, which goes on with epoll (see `sg_net_answered`). A pipe
       is not read on it: the kernel answers at once that nothing is there. */
    bool plain = r->own;
    if (w->ringed) {
        w->ringed = false;
        if (!sg_ring_again(w->res)) {
            *code = -w->res;
            return SG_OVER;
        }
        plain = true;
    }
#endif
    for (;;) {
        int64_t n = sg_sock_ready(r, need, want);
        if (n == -2) {
            r->too_long = true;
            *code = SG_LINE_TOO_LONG;
            return SG_OVER;
        }
        if (n >= 0) return SG_OVER;
        sg_sock_room(r);
#if defined(__linux__)
        if (!plain) {
            int st = sg_ring_receive(w, s->fd, r->block + r->len, r->cap - r->len, token, loc);
            if (st != SG_NO_RING) return st;
        }
#endif
        if (sg_at_once(1)) {
            sg_wait_turn(w);
            return SG_WAITING;
        }
        int64_t got = 0;
        uint32_t seen = sg_slot_tick(s->fd);
#if !defined(_WIN32)
        /* A receive that took less than the room emptied the connection: the next waits for the
           loop at once, as `receiveAsync` does, without a call of the system told there is nothing. */
        int c = SG_E_AGAIN;
        if (!sg_slot_is_dry(s->fd, 1)) {
            c = sg_net_take_now(s->fd, r->block + r->len, r->cap - r->len, &got, r->own);
            if (!c && got > 0 && got < r->cap - r->len) sg_slot_dry(s->fd, 1, seen);
        }
#else
        int c = sg_net_take_now(s->fd, r->block + r->len, r->cap - r->len, &got, r->own);
#endif
        if (!c) {
            if (got == 0) r->ended = true;
            r->len += got;
            continue;
        }
        if (sg_net_again(c, false)) continue;
        if (c != SG_E_AGAIN) { *code = c; return SG_OVER; }
        int st = sg_wait_start(w, s->fd, false, seen, token, loc);
        if (st == SG_AGAIN) continue;
        if (st == SG_WAITING || st == SG_CANCELLED) return st;
        *code = st;
        return SG_OVER;
    }
}
