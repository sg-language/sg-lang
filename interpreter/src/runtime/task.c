#include <stddef.h>
/* `memset` to zero, of a size known as the program is compiled: what a task waits by, and its frame. GCC
   writes a hundred bytes and more on x86-64 with `rep stos`, which takes some thirty cycles before it
   begins: a third of all the time an item took through a channel (choice 4130). So there they are
   written sixteen at a time; the empty `asm` keeps GCC from making `rep stos` of the loop again. That it
   is written in place is not left to the compiler, for a `memset` either: with GCC 13 on arm64 the
   call of an async function then took 2.5 times as long. */
#if defined(__x86_64__) && defined(__GNUC__) && !defined(__clang__)
typedef long long sg_sixteen __attribute__((vector_size(16), aligned(1), may_alias));
__attribute__((always_inline)) static inline void sg_zero(void* at, size_t size) {
    if (size < 64 || size > 2048) {
        memset(at, 0, size);
        return;
    }
    unsigned char* to = at;
    for (size_t i = 0; i + 32 <= size; i += 32) {
        *(sg_sixteen*)(to + i) = *(sg_sixteen*)(to + i + 16) = (sg_sixteen){ 0 };
        __asm__ volatile("");
    }
    *(sg_sixteen*)(to + size - 32) = *(sg_sixteen*)(to + size - 16) = (sg_sixteen){ 0 };
}
#else
__attribute__((always_inline)) static inline void sg_zero(void* at, size_t size) { memset(at, 0, size); }
#endif
enum { SG_THREAD, SG_ASYNC, SG_DELAY };
/* What an async task is doing (`sg_task.state`): waiting for something, waiting for a thread of
   the pool, running, running and woken meanwhile (it runs once more), ended. */
enum { SG_IDLE, SG_QUEUED, SG_RUNNING, SG_WOKEN, SG_FINISHED };
/* What a task of `Task.run` has (`sg_task.state` too, written under `sg_spares_lock` once it is started):
   a core; the core of the thread that sleeps until it ends, which has it again then; none, so that it
   waits in the line of those started, or in that of those asked for; and without one it runs ahead of
   its turn, or in the place of a thread that sleeps until it ends and has none itself, or as the
   newest of those that wait, beside tasks that each take long. */
enum { SG_CORE, SG_LENT, SG_IN_LINE, SG_ASKED, SG_AHEAD, SG_INSTEAD, SG_NEWEST };
static inline bool sg_state_core(int state) { return state == SG_CORE || state == SG_LENT; }
#define SG_ENDED ((void*)(uintptr_t)2)
/* The task has ended, and the thread that saw it end is waking the task that awaits it: the
   one that awaits waits for `SG_ENDED`, which is that thread's last touch of either task. */
#define SG_ENDING ((void*)(uintptr_t)6)
/* Only in the tests (`-DSG_PAUSE_WAKES`): the thread that ends a wait pauses between telling it
   and waking the task, and a task that has just begun to wait looks once more after a pause,
   as threads taken off the processor there would. A task that went on before its waker had let
   it go would be freed under the waker, which the sanitizers then see. */
#ifdef SG_PAUSE_WAKES
static void sg_wake_pause(void) {
#if defined(_WIN32)
    /* `Sleep(2)` waits for the next tick of the system's timer, 15.6 ms, which made the tests of
       small pools take four minutes there: a timer of high resolution for each thread, as the
       clock's, waits 2 ms as Linux and macOS do. */
    static _Thread_local HANDLE timer = NULL;
    if (timer == NULL) {
        timer = CreateWaitableTimerExW(NULL, NULL, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS);
    }
    LARGE_INTEGER due;
    due.QuadPart = -20000;
    if (timer != NULL && SetWaitableTimer(timer, &due, 0, NULL, NULL, FALSE)) {
        WaitForSingleObject(timer, INFINITE);
    } else {
        Sleep(2);
    }
#else
    struct timespec t = { 0, 2000000 };
    nanosleep(&t, NULL);
#endif
}
#define SG_WAKE_PAUSE() sg_wake_pause()
#define SG_LINGER() sg_wake_pause()
#else
#define SG_WAKE_PAUSE() ((void)0)
#define SG_LINGER() ((void)0)
#endif
/* Where a task is started: the name of its function (`NULL` for a function value, whose name is
   found by its address, see `sg_func_name`), the line, and whether the code that starts an async
   task waits for it in the same expression (`f(x).wait()`, the entry of the program), so that it
   runs on that thread at once (choice 4547). Where a panic unwinds also whether it is started as
   it is given to a `TaskGroup` (`group.add(f(x))`), so that it is under the group from its first
   line, and whether it is kept beyond the task that starts it (`System.taskKeep(f(x))`), so that
   it keeps no look at that one (`sg_task_alone`). */
#if SG_UNWIND
typedef struct { const char* name; const char* at; bool here; bool grouped; bool alone; } sg_site;
#define SG_GROUPED_PARAM , bool grouped
#else
typedef struct { const char* name; const char* at; bool here; } sg_site;
#define SG_GROUPED_PARAM
#endif
/* The async task whose machine this thread is running. */
static _Thread_local sg_task* sg_job_now = NULL;
/* The frames of the async methods a task awaits through an interface (choice 2940). Only the
   type behind the value knows how large the frame of its method is, so it cannot lie in the
   frame of the caller, as the frame of a call by name does. It lies on a stack the task keeps,
   made of blocks of the heap, each twice the one below. An async function that awaits through
   an interface takes one room there (`sg_islot`) for all of its calls, since one waits at a
   time: the first call takes it, a call that needs more takes it anew, and every other call
   uses it again; the function gives it back when it ends. Functions end in the order opposite
   to the one they start in, since each such call is awaited where it is written, so the rooms
   are taken and given back at the top. After its first calls a task allocates nothing for
   them, however deep one is inside another. The blocks are freed when the task ends
   (`sg_job_run`), and one of more than `SG_FRAME_MOST` bytes once nothing lies in it. A frame never moves: what it lends stays where it is. */
#ifndef SG_FRAME_MOST
#define SG_FRAME_MOST 16384 /* bytes a task may hold for a call it does not make now (choice 4601) */
#endif
typedef struct sg_ichunk {
    struct sg_ichunk* below;
    struct sg_ichunk* above;
    char* top;
    char* end;
} sg_ichunk;
/* The room of one async function: the stack of its task (found when the first call is made, or
   handed down by the caller when the function was called through an interface itself), the
   block the room lies in, where it starts and how large it is, and the table of the value the
   call that waits was made on, which finds the method again when the function resumes. */
typedef struct { sg_ichunk** stack; sg_ichunk* chunk; char* at; size_t room; const void* table; } sg_islot;
SG_COLD static void sg_iframe_room(sg_islot* room, size_t size, size_t align) {
    if (!room->stack) room->stack = (sg_ichunk**)&sg_job_now->frames;
    sg_ichunk* c = *room->stack;
    /* A room that is too small is given back first: every call made in it has ended, so it is
       at the top. */
    if (room->at) {
        c = room->chunk;
        c->top = room->at;
    }
    char* at = NULL;
    while (c) {
        at = (char*)(((uintptr_t)c->top + align - 1) & ~(uintptr_t)(align - 1));
        if (at <= c->end && (size_t)(c->end - at) >= size) break;
        at = NULL;
        sg_ichunk* up = c->above;
        if (!up) break;
        /* A block kept above holds nothing; one too small is freed with those above it. */
        up->top = (char*)(up + 1);
        if ((size_t)(up->end - up->top) < size + align) {
            c->above = NULL;
            while (up) {
                sg_ichunk* next = up->above;
                free(up);
                up = next;
            }
            break;
        }
        c = up;
    }
    if (!at) {
        size_t bytes = c ? (size_t)(c->end - (char*)(c + 1)) * 2 : 192;
        if (bytes < size + align) bytes = size + align;
        sg_ichunk* made = malloc(sizeof(sg_ichunk) + bytes);
        if (!made) abort();
        made->below = c;
        made->above = NULL;
        made->end = (char*)(made + 1) + bytes;
        if (c) c->above = made;
        c = made;
        at = (char*)(((uintptr_t)(c + 1) + align - 1) & ~(uintptr_t)(align - 1));
    }
    c->top = at + size;
    *room->stack = c;
    room->chunk = c;
    room->at = at;
    room->room = size;
}
/* The frame of a call an async function makes through an interface: its room, when the frame
   fits there, which is every call after the first unless the type behind the value changes. */
static inline void* sg_iframe_take(sg_islot* room, size_t size, size_t align) {
    if (__builtin_expect(room->room >= size && ((uintptr_t)room->at & (align - 1)) == 0, 1)) return room->at;
    /* The first call of a function that was itself called through an interface, which is every
       call of a method that wraps another: the top of the block moves, when the frame fits. */
    if (!room->at && room->stack) {
        sg_ichunk* c = *room->stack;
        if (c) {
            char* at = (char*)(((uintptr_t)c->top + align - 1) & ~(uintptr_t)(align - 1));
            if (at <= c->end && (size_t)(c->end - at) >= size) {
                c->top = at + size;
                room->chunk = c;
                room->room = size;
                return room->at = at;
            }
        }
    }
    sg_iframe_room(room, size, align);
    return room->at;
}
/* A large block that holds nothing any more is given back, with those above it, which hold nothing
   either: a task that waits long would keep it for a call it made once (choice 4601). */
SG_COLD static void sg_iframe_less(sg_islot* room) {
    sg_ichunk* c = room->chunk;
    *room->stack = c->below;
    if (c->below) c->below->above = NULL;
    while (c) {
        sg_ichunk* above = c->above;
        free(c);
        c = above;
    }
}
/* An async function that ends gives its room back. */
static inline void sg_iframe_give(sg_islot* room) {
    if (room->at) {
        sg_ichunk* c = room->chunk;
        c->top = room->at;
        *room->stack = c;
        if (__builtin_expect(c->top == (char*)(c + 1) && (size_t)(c->end - c->top) > SG_FRAME_MOST, 0)) sg_iframe_less(room);
    }
}
/* The frame of a function that is awaited by its name lies in the frame of its caller, in the room
   its calls share (`sg_u`): nothing is allocated for it. A task would then hold the room of its
   largest way through the program from its first step to its end, so a connection that waits for a
   request would hold the buffers of every handler. So a frame above `SG_FRAME_MOST` bytes has a
   block of its own, from its call to its end, and its address lies where the frame would
   (choice 4601). The C compiler knows which one that is as it compiles: the other way costs
   nothing. `sg_apart` tells whether there is one now, for a panic that unwinds. */
#define SG_APART(T) (sizeof(T) > SG_FRAME_MOST)
#define SG_FRAME_OF(T) __typeof__(*__builtin_choose_expr(SG_APART(T), (T**)0, (T*)0))
/* In front of the frame there is room for what a block of the stack starts with, so that the stack
   can hold it, and the last word of it is where the block starts: `malloc` aligns to 16, and a
   frame may ask for more. */
static inline void* sg_frame_take(size_t size, size_t align) {
    size_t more = align > 16 ? align : 0;
    void* block = malloc(sizeof(sg_ichunk) + more + size);
    if (!block) abort();
    char* at = (char*)block + sizeof(sg_ichunk);
    if (more) at += align - ((uintptr_t)at & (align - 1));
    ((void**)at)[-1] = block;
    return at;
}
static inline void sg_frame_give(void* at) { free(((void**)at)[-1]); }
/* Functions and not macros: what they do is told to the C compiler once, and not at each `await`. */
#define SG_FRAME_AT(T) (*(T*)sg_apart_at(&sg_f->sg_u, sizeof(T)))
#define SG_FRAME_TAKE(T) sg_apart_take(&sg_f->sg_u, &sg_f->sg_apart, sizeof(T), _Alignof(T))
#define SG_FRAME_GIVE(T) sg_apart_give(&sg_f->sg_u, &sg_f->sg_apart, sizeof(T))
SG_INLINE void* sg_apart_at(void* room, size_t size) { return size > SG_FRAME_MOST ? *(void**)room : room; }
SG_INLINE void sg_apart_take(void* room, bool* apart, size_t size, size_t align) {
    if (size <= SG_FRAME_MOST) return;
    *(void**)room = sg_frame_take(size, align);
    *apart = true;
}
SG_INLINE void sg_apart_give(void* room, bool* apart, size_t size) {
    if (size <= SG_FRAME_MOST) return;
    *apart = false;
    sg_frame_give(*(void**)room);
}
#if SG_UNWIND
/* The block of a call a panic went out of. The tasks that call held are waited for where they lie
   in its frame (`sg_left_put`), so the block goes below the stack of the frames, full: it is freed
   with them, when this task ends. */
SG_COLD static void sg_frame_left(void* at) {
    sg_ichunk* c = ((void**)at)[-1];
    c->below = c->above = NULL;
    c->top = c->end = (char*)(c + 1);
    sg_ichunk* bottom = sg_job_now->frames;
    if (!bottom) {
        sg_job_now->frames = c;
        return;
    }
    while (bottom->below) bottom = bottom->below;
    bottom->below = c;
    c->above = bottom;
}
#endif
static void sg_iframes_free(sg_task* job) {
    sg_ichunk* c = job->frames;
    job->frames = NULL;
    while (c && c->above) c = c->above;
    while (c) {
        sg_ichunk* below = c->below;
        free(c);
        c = below;
    }
}
#if SG_CLOSING
static void sg_closing_left(sg_task* job);
#endif
static void sg_wake(sg_task* job);
/* Whether the async task running now was let go by an exit with an error (1691, 1692). */
static inline bool sg_job_cut(void) { return sg_job_now && __atomic_load_n(&sg_job_now->cut, __ATOMIC_ACQUIRE); }
/* An exit with an error lets task `t` go: it is marked, and an async one is woken, so that the
   wait it is in looks at the mark and ends, and the tasks it waits for are let go in turn. The
   task stays with its owner, who waits for it next; waking one that is running, queued or ended
   does nothing more. */
static void sg_task_cut(sg_task* t) {
    if (!t || __atomic_exchange_n(&t->cut, 1, __ATOMIC_SEQ_CST)) return;
    if (t->kind == SG_ASYNC) sg_wake(t);
}
/* The same for each task of a list (`List<Task<R>>`, whose items begin with their task). */
static void sg_cut_tasks(void* const* tasks, int64_t n) {
    for (int64_t i = 0; i < n; i++) sg_task_cut((sg_task*)tasks[i]);
}
SG_COLD static _Noreturn void sg_refused(int code, const char* what, const char* at) {
    SG_PANIC_START();
    fprintf(stderr, "panic: the system refused a thread for %s: %s (os error %d)\n", what, strerror(code), code);
    sg_die(at);
}

/* The group of a list of tasks (`List<Task<R>>`): each task in the list tells it when it ends,
   and the group keeps them in the order they ended until `Task.whenAny` takes one out, or
   `Task.whenAll` all of them. Whoever waits there is woken: an async task (`job`), or threads
   asleep on `c`. A task tells its group last thing, under the lock, so a group is freed only
   after every task in it has told it. */
typedef struct sg_group {
    sg_mtx m;
    sg_cnd c;
    sg_task* first;
    sg_task* last;
    int64_t ended;
    sg_task* job;
    sg_sleepers sleepers;
    /* For `sg_group_ask`: how many at the front of the list need no look any more, and the task that
       `Task.whenAny` asked for, until it ends. */
    int64_t seen;
    sg_task* ahead;
} sg_group;
#define SG_GROUP 2
#define SG_TGROUP 3
static void sg_group_told(sg_group* g, sg_task* t) {
    sg_mtx_lock(&g->m);
    t->later = NULL;
    if (g->ahead == t) g->ahead = NULL;
    if (g->last) g->last->later = t;
    else g->first = t;
    g->last = t;
    g->ended++;
    if (g->job) sg_wake(g->job);
    sg_sleepers_tell(&g->sleepers, &g->c);
    sg_mtx_unlock(&g->m);
}
/* The task has ended: whoever waits for it goes on. The task may be freed once `SG_ENDED` is
   in it, so nothing of it is touched after that (a group takes it out only once it is told). An
   async task that awaits it is woken while `SG_ENDING` holds it back: until then it may not go
   on, end and be freed under this thread. */
struct sg_tgroup;
static void sg_tgroup_told(struct sg_tgroup* g, sg_task* t);
static void sg_task_ended(sg_task* t) {
    void* w = __atomic_exchange_n(&t->waiter, SG_ENDING, __ATOMIC_ACQ_REL);
    if (!w || ((uintptr_t)w & 3) == SG_GROUP || ((uintptr_t)w & 1)) {
        __atomic_store_n(&t->waiter, SG_ENDED, __ATOMIC_RELEASE);
    }
    if (!w) return;
    if (((uintptr_t)w & 3) == SG_TGROUP) {
        /* The group lets go of it: nothing of it is touched after this. */
        sg_tgroup_told((struct sg_tgroup*)((uintptr_t)w - SG_TGROUP), t);
    } else if (((uintptr_t)w & 3) == SG_GROUP) {
        sg_group_told((sg_group*)((uintptr_t)w - SG_GROUP), t);
    } else if ((uintptr_t)w & 1) {
        sg_sleeper_tell((sg_sleeper*)((uintptr_t)w - 1));
    } else {
        SG_WAKE_PAUSE();
        sg_wake((sg_task*)w);
        __atomic_store_n(&t->waiter, SG_ENDED, __ATOMIC_RELEASE);
    }
}
/* What waits for a task when it is seen ending: the moment until `SG_ENDED`. */
static inline void* sg_ended_settle(sg_task* t, void* w) {
    while (w == SG_ENDING) {
        sg_yield();
        w = __atomic_load_n(&t->waiter, __ATOMIC_ACQUIRE);
    }
    return w;
}
static bool sg_task_ask(sg_task* task, int as);
/* What the thread that is to sleep gives a task it waits for: its core, or its place beside those that
   have one. */
static inline int sg_me_gives(void) { return __atomic_load_n(&sg_me.counts, __ATOMIC_RELAXED) > 1 ? SG_LENT : SG_INSTEAD; }
/* A task that this thread started and still holds in its slot is run here, by the code that waits for it. */
static bool sg_take_back(sg_task* t);
/* This thread of the pool is to sleep with tasks in its slot or its ring: another is woken for them. */
static void sg_pool_hand_over(void);
/* Code that is not async waits for an async task or a delay: its thread sleeps until it ends. */
static void sg_park(sg_task* t, const char* loc) {
    if (sg_ended_settle(t, __atomic_load_n(&t->waiter, __ATOMIC_ACQUIRE)) == SG_ENDED) return;
    if (t->kind == SG_ASYNC && sg_take_back(t) && sg_ended_settle(t, __atomic_load_n(&t->waiter, __ATOMIC_ACQUIRE)) == SG_ENDED) return;
    if (t->kind == SG_THREAD) {
        __atomic_store_n(&t->waited, true, __ATOMIC_RELAXED);
        if (sg_tasks_crowd()) (void)sg_task_ask(t, sg_me_gives());
    }
    sg_sleeper p;
    sg_sleeper_init(&p);
    void* none = NULL;
    if (__atomic_compare_exchange_n(&t->waiter, &none, (void*)((uintptr_t)&p + 1), false, __ATOMIC_ACQ_REL, __ATOMIC_ACQUIRE)) {
        /* What this thread started and did not run (`sg_job_start`) is not held until the watch looks. */
        sg_pool_hand_over();
        sg_sleeper_sleep(&p, false, loc);
    } else {
        (void)sg_ended_settle(t, none);
    }
    sg_sleeper_end(&p);
}
/* Whether this thread would have nothing to do if the task it runs waited now. */
static bool sg_pool_idle(void);
/* `await t`: whether the task has ended. If not, the async task running now is woken when it
   does; it is the only one that can wait for it, since a task is waited for once. */
static bool sg_ready(sg_task* t, const char* loc) {
    /* A task let go by an exit with an error lets go the task it waits for (1691). */
    if (sg_job_cut()) sg_task_cut(t);
    if (t->kind == SG_THREAD) {
        __atomic_store_n(&t->waited, true, __ATOMIC_RELAXED);
        if (sg_tasks_crowd()) (void)sg_task_ask(t, SG_AHEAD);
    }
    void* w = __atomic_load_n(&t->waiter, __ATOMIC_ACQUIRE);
    if (!w && t->kind == SG_ASYNC && sg_take_back(t)) w = __atomic_load_n(&t->waiter, __ATOMIC_ACQUIRE);
    /* One of `Task.run` is at work on another core. A thread with nothing else to do looks for its
       end for some microseconds, awake, as a `sg_sleeper` does, before it goes to sleep. */
    if (!w && t->kind == SG_THREAD) {
        for (int look = 0, most = sg_looks() - 2; look < most && !w && sg_pool_idle(); look++) {
            sg_pause_for(look);
            w = __atomic_load_n(&t->waiter, __ATOMIC_ACQUIRE);
        }
    }
    if (!w) {
        void* none = NULL;
        if (__atomic_compare_exchange_n(&t->waiter, &none, (void*)sg_job_now, false, __ATOMIC_ACQ_REL, __ATOMIC_ACQUIRE)) {
            /* It may end at once: looked at again, as when this task runs again before it is woken. */
            SG_LINGER();
            w = __atomic_load_n(&t->waiter, __ATOMIC_ACQUIRE);
        } else {
            w = none;
        }
    }
    if (sg_ended_settle(t, w) == SG_ENDED) return true;
    sg_job_at(sg_job_now, loc);
    return false;
}

#if SG_UNWIND
/* The bound of a thread of `Task.run` (see `sg_bound`): a panic under a group ends it here. */
__attribute__((noinline)) static void sg_bounded_run(sg_task* task) {
    sg_bound b;
    b.outer = sg_bound_now;
    b.task = task;
#if defined(_WIN32)
    sg_bound_now = &b;
    __try {
        task->run(task);
    } __except (GetExceptionCode() == SG_PANIC_CODE ? EXCEPTION_EXECUTE_HANDLER : EXCEPTION_CONTINUE_SEARCH) {
        sg_panic_now = 0;
        task->panicked = true;
    }
    sg_bound_now = b.outer;
#else
    b.cfa = __builtin_frame_address(0);
    if (_setjmp(b.at)) {
        sg_bound_now = b.outer;
        sg_panic_now = 0;
        task->panicked = true;
        return;
    }
    sg_bound_now = &b;
    task->run(task);
    sg_bound_now = b.outer;
#endif
}
#endif
/* As many tasks of `Task.run` compute at once as there are cores (choice 4100). One that is started
   while each of them has a core waits for one, in the order they were started (`sg_line_all`), and a
   thread whose task has ended takes the first: a thousand that compute then need sixteen threads and
   not a thousand. `main` has a core too, from its start (choice 4102), so that no more threads compute than
   there are cores: one too many had each wait for a turn of the system's, 10 ms on macOS, and a hundred
   short tasks one after another more than once. Once it has slept it has the core it lent to a task, or one
   that is free, and else goes on beside the others. The cores taken are counted in `sg_awake`. A
   task that waits must not stop those it waits for, so a core is given on, and a thread with it, in two
   ways. A thread that sleeps until another task tells it gives its core back as it falls asleep
   (`sg_live_sleep`), and has one again as it is told, whether one is free or not. And while a task waits
   for a core, the clock's thread looks every 10 ms at those that have one (`sg_tasks_look`): one that is
   still in the task it was in, or only waited since, lets go of its core, and goes on beside the others as the
   system lets it.
   It may wait for something the runtime does not see (a file, a call of C), or have no end.
   A task that somebody waits for does not stand behind the others (choice 4101): it starts at once, in the
   place of the one that waits for it, which has nothing to do until it ends. So no more compute than
   before, and a short task takes what it takes, however many long ones were started before it. A
   thread that sleeps in `wait` gives the task its core, and has it again after, or, where it has none,
   lets it run without one (`sg_task_ask`). A thread of the pool goes on with other async tasks while one of them awaits,
   so as many of those run ahead of their turn as there are cores, and the rest are next (`sg_line_asked`). But none does
   while somebody waits for every task that has a core (choice 4133): to share the cores with those would have all of
   them end later, and nobody sooner (`sg_core_unasked`).
   One that waits for many (`whenAll`, `whenAny`, a `TaskGroup`) gives its place to one of them after another, and
   one that waits for something else (a channel, `lock ... when`, an atomic value) to the tasks it
   started itself, the last one first, since one of those mostly is what will tell it (`sg_tasks_own`).
   The threads of `Task.run` that have no task now are kept (choice 4099). A thread whose task has ended
   stays for the next one: it looks for a task awake for some microseconds, then sleeps, and ends when
   none came for `SG_SPARE_NS`. To start a thread takes the system four times as long as to wake one, and
   fifty times as long as one that is awake takes to see its task (M3 Max). The one that came last is
   taken first: its stack and its memory are in the cache, and those below it, which are too many,
   end. As many sleep as there are cores, and another ends in place of sleeping. */
#ifndef SG_SPARE_NS
#define SG_SPARE_NS ((int64_t)10 * 1000000000)
#endif
/* The time of the processor a thread has used, read by another: nanoseconds, and on Windows, where
   that time moves on every 15.6 ms, cycles. `SG_USED_LITTLE` is less than a thread that computes
   uses in 10 ms, also where it has the core for a tenth of the time. One that used less may still
   compute, and have had no core meanwhile: macOS gives a thread that has computed for long none for half a second
   where enough others want one. So whether it is ready to run is asked too (`sg_used_ready`). Windows does
   not tell, and there it counts as ready for the first `SG_USED_LOOKS` looks. */
#define SG_USED_LOOKS 9
#if defined(_WIN32)
#define SG_USED_LITTLE 1000000
typedef HANDLE sg_used_of;
static void sg_used_begin(sg_used_of* of) { *of = OpenThread(THREAD_QUERY_LIMITED_INFORMATION, FALSE, GetCurrentThreadId()); }
static void sg_used_end(sg_used_of* of) { if (*of) CloseHandle(*of); }
static int64_t sg_used(sg_used_of of) {
    ULONG64 cycles = 0;
    return of && QueryThreadCycleTime(of, &cycles) ? (int64_t)cycles : 0;
}
static bool sg_used_ready(sg_used_of of, int looks) { (void)of; return looks < SG_USED_LOOKS; }
#elif defined(__APPLE__)
#define SG_USED_LITTLE 500000
/* As `mach/thread_act.h` and `mach/thread_info.h` declare them, whose other names a program may use. */
extern int sg_thread_info(unsigned thread, unsigned what, int* out, unsigned* count) __asm__("_thread_info");
extern int sg_thread_policy(unsigned thread, unsigned what, int* in, unsigned count) __asm__("_thread_policy_set");
typedef unsigned sg_used_of;
static void sg_used_begin(sg_used_of* of) { *of = pthread_mach_thread_np(pthread_self()); }
static void sg_used_end(sg_used_of* of) { (void)of; }
static bool sg_used_info(sg_used_of of, int out[10]) {
    unsigned count = 10;
    return sg_thread_info(of, 3 /* THREAD_BASIC_INFO */, out, &count) == 0;
}
static int64_t sg_used(sg_used_of of) {
    /* Seconds and microseconds in the program, and in the system. */
    int out[10];
    return sg_used_info(of, out) ? ((int64_t)out[0] + out[2]) * 1000000000 + ((int64_t)out[1] + out[3]) * 1000 : 0;
}
static bool sg_used_ready(sg_used_of of, int looks) {
    int out[10];
    (void)looks;
    return sg_used_info(of, out) && out[6] == 1 /* TH_STATE_RUNNING */;
}
#else
#define SG_USED_LITTLE 500000
typedef struct { clockid_t clock; bool there; int id; } sg_used_of;
static void sg_used_begin(sg_used_of* of) {
    of->there = pthread_getcpuclockid(pthread_self(), &of->clock) == 0;
#if defined(__linux__)
    of->id = (int)sg_syscall(SYS_gettid);
#endif
}
static void sg_used_end(sg_used_of* of) { (void)of; }
static int64_t sg_used(sg_used_of of) {
    struct timespec t;
    return of.there && clock_gettime(of.clock, &t) == 0 ? (int64_t)t.tv_sec * 1000000000 + t.tv_nsec : 0;
}
static bool sg_used_ready(sg_used_of of, int looks) {
#if defined(__linux__)
    /* `12345 (name) R ...`: the name is the program's, and may hold anything. */
    char path[48], line[128];
    (void)looks;
    snprintf(path, sizeof path, "/proc/self/task/%d/stat", of.id);
    int fd = open(path, O_RDONLY | O_CLOEXEC);
    if (fd < 0) return false;
    ssize_t n = read(fd, line, sizeof line - 1);
    close(fd);
    line[n > 0 ? n : 0] = 0;
    const char* end = strrchr(line, ')');
    return end && end[1] == ' ' && end[2] == 'R';
#else
    (void)of;
    return looks < SG_USED_LOOKS;
#endif
}
#endif
typedef struct sg_spare {
    struct sg_spare* above;
    struct sg_spare* below;
    /* The task it runs, or is about to: under `sg_spares_lock`. */
    sg_task* now;
    /* The task it is given: written once it is out of the list. */
    sg_task* task;
    /* Under `sg_spares_lock`: it is in the list of the spare ones, and not in that of those that have a
       task; it is asleep, or about to be, on `c`. */
    bool listed;
    bool asleep;
    /* Its task runs ahead of its turn, and is counted in `sg_tasks_ahead`; it has a core that goes back to the
       thread which waits. */
    bool ahead;
    bool lent;
    /* As it got its task, others that somebody waits for had none. */
    bool others;
    /* For the look at those that keep a core for long: the thread, and what was seen last (its turn,
       whether that was the turn before too, whether it only waited since, whether it was ready to run, whether it
       computed since in that one task, and the time of the processor it had used); whether it computes beside those that
       have a core, since the look took its own; and whether it takes the newest of the tasks that wait, one after
       another (`sg_tasks_look`). */
    bool stays;
    bool waits;
    bool ready;
    bool computes;
    bool beside;
    bool newest;
    /* It runs before those that compute (`sg_spare_keen`); and it has begun the task it was given: until then
       the look takes it neither for one that computes nor for one that waits, and leaves it its core. */
    bool keen;
    bool begun;
    sg_me_t* me;
    sg_used_of of;
    uint32_t turn;
    /* How many looks after another found that it had used little. */
    int idle;
    /* Which look saw it last. */
    uint32_t looked;
    int64_t used;
    sg_mtx m;
    sg_cnd c;
} sg_spare;
static sg_core_mtx sg_spares_lock = SG_CORE_MTX_INIT;
/* The one that came last; read without the lock too, to see whether there is any. */
static sg_spare* sg_spares = NULL;
/* How many of them are asleep: one for each core at most. More of them, woken at once by as many
   tasks, ran in each other's way: a hundred that each made 2 MB of texts took 1.28 s on eight cores of
   Linux, and 0.93 s with eight asleep and the rest started. */
static int sg_spares_asleep = 0;
/* The threads that have a task; the tasks that wait for a core, in the order they were started, those that
   are asked for in a line of their own; how many run ahead of their turn; and whether the clock's
   thread looks after them. All under `sg_spares_lock`. */
typedef struct { sg_task* first; sg_task* last; } sg_line;
static sg_spare* sg_runners = NULL;
static sg_line sg_line_all, sg_line_asked;
static int sg_tasks_ahead = 0;
static bool sg_tasks_watched = false;
/* How many tasks that had a core were seen to wait since the line last was empty (choice 4361, `sg_tasks_look`): under
   `sg_spares_lock` too. */
static int sg_tasks_seen = 0;
static int sg_cores_there(void) {
    static int found = 0;
    int cores = __atomic_load_n(&found, __ATOMIC_RELAXED);
    if (!cores) {
        cores = sg_cores();
        __atomic_store_n(&found, cores, __ATOMIC_RELAXED);
    }
    return cores;
}
static inline int sg_cores_taken(void) { return (int)(__atomic_load_n(&sg_awake, __ATOMIC_SEQ_CST) >> 32); }
/* What the last tasks of a thread left in the allocator goes to the threads that run while it is
   asleep; before its next task it is a thread of the allocator again. */
#if defined(SG_MIMALLOC)
void mi_thread_done(void);
void mi_thread_init(void);
#define SG_SPARE_SLEEPS() mi_thread_done()
#define SG_SPARE_WAKES() mi_thread_init()
#else
#define SG_SPARE_SLEEPS() ((void)0)
#define SG_SPARE_WAKES() ((void)0)
#endif
static bool sg_core_if_free(void) {
    if (sg_cores_taken() >= sg_cores_there()) return false;
    __atomic_add_fetch(&sg_awake, SG_A_CORE, __ATOMIC_SEQ_CST);
    return true;
}
/* `main` among the threads that the clock's thread looks at. */
static sg_spare sg_main_spare;
static void sg_main_runs(void) {
    sg_main_spare.me = &sg_me;
    sg_me.spare = &sg_main_spare;
    sg_main_spare.begun = true;
    sg_used_begin(&sg_main_spare.of);
    sg_main_spare.above = NULL;
    sg_main_spare.below = sg_runners;
    if (sg_runners) sg_runners->above = &sg_main_spare;
    __atomic_store_n(&sg_runners, &sg_main_spare, __ATOMIC_RELAXED);
}
__attribute__((unused)) static void sg_main_joins(void) {
    sg_me_join(-1, SG_A_CORE + 1);
    __atomic_add_fetch(&sg_awake, SG_A_CORE, __ATOMIC_SEQ_CST);
    sg_core_mtx_lock(&sg_spares_lock);
    sg_main_runs();
    sg_core_mtx_unlock(&sg_spares_lock);
}
#if !defined(_WIN32)
static void sg_clock_forked(void);
/* A child of `fork` has the thread that called it and no other: the others are not there, nor what lay
   on their stacks, nor is there anyone to wait for the tasks that waited for a core. */
static void sg_tasks_forked(void) {
    sg_spares_lock = (sg_core_mtx)SG_CORE_MTX_INIT;
    sg_spares = sg_runners = NULL;
    sg_spares_asleep = 0;
    sg_line_all = sg_line_asked = (sg_line){ NULL, NULL };
    sg_tasks_waiting = sg_tasks_ahead = sg_tasks_beside = 0;
    sg_tasks_seen = 0;
    sg_me.last = NULL;
    sg_tasks_watched = false;
    sg_awake = (int64_t)(uint32_t)sg_awake + (sg_me.counts > 1 ? SG_A_CORE : 0);
    /* (The system gives the thread the priority of any other.) */
    if (sg_me.spare) sg_me.spare->keen = sg_me.spare->beside = false;
    if (sg_me.order < 0) sg_main_runs();
    sg_mes_lock = (sg_core_mtx)SG_CORE_MTX_INIT;
    sg_mes.next = sg_mes.prev = sg_me.counts ? &sg_me : &sg_mes;
    sg_me.next = sg_me.prev = &sg_mes;
    sg_clock_forked();
}
#endif
static void sg_spare_put(sg_spare** list, sg_spare* s) {
    s->above = NULL;
    s->below = *list;
    if (s->below) s->below->above = s;
    __atomic_store_n(list, s, __ATOMIC_RELAXED);
}
static void sg_spare_out(sg_spare** list, sg_spare* s) {
    if (s->above) s->above->below = s->below;
    else __atomic_store_n(list, s->below, __ATOMIC_RELAXED);
    if (s->below) s->below->above = s->above;
}
/* On macOS a thread is keen (`sg_thread_start_keen`) while there are more threads that want to compute than
   cores (`sg_tasks_crowd`), so that nobody pays for the calls otherwise: that of a task which somebody waits
   for; one that slept until it was told, as it wakes; and one of the pool that sleeps (`sg_pool_keen`). What they
   do next mostly takes some microseconds, and those they would wait behind take as long as they like. The look
   of the clock's thread ends it for one that computes for long, and for all of them, ten looks long, when together they
   took more than half of the processor (choice 4107): a thread that computes runs only where no keen one wants to.
   Under `sg_spares_lock`, so that whoever gives a thread its task finds it as it is. */
#if defined(__APPLE__)
static int sg_keen_off = 0;
static void sg_keen_set(sg_used_of of, bool keen) {
    /* With a priority that does not sink as the thread uses its core: one that has computed for long
       would still be behind the others. */
    int shares = !keen, step = sg_place_above(keen);
    (void)sg_thread_policy(of, 1 /* THREAD_EXTENDED_POLICY */, &shares, 1);
    (void)sg_thread_policy(of, 3 /* THREAD_PRECEDENCE_POLICY */, &step, 1);
}
static void sg_spare_keen(sg_spare* s, bool keen) {
    if (s->keen == keen || (keen && sg_keen_off)) return;
    __atomic_store_n(&s->keen, keen, __ATOMIC_RELAXED);
    sg_keen_set(s->of, keen);
}
__attribute__((noinline)) static void sg_me_keen(sg_me_t* me) {
    if (!me->spare || __atomic_load_n(&me->spare->keen, __ATOMIC_RELAXED)) return;
    sg_core_mtx_lock(&sg_spares_lock);
    sg_spare_keen(me->spare, true);
    sg_core_mtx_unlock(&sg_spares_lock);
}
static int64_t sg_pool_keen(bool may);
/* A look at the keen ones, `elapsed` after the last, or 0 for the first: `spent` is what those of `Task.run` and `main` used. */
static void sg_keen_look(int64_t spent, int64_t elapsed) {
    spent += sg_pool_keen(!sg_keen_off);
    if (sg_keen_off) sg_keen_off--;
    if (!elapsed || spent * 2 <= elapsed * sg_cores_there()) return;
    sg_keen_off = 10;
    for (sg_spare* s = sg_runners; s; s = s->below) sg_spare_keen(s, false);
    (void)sg_pool_keen(false);
}
#else
static inline void sg_spare_keen(sg_spare* s, bool keen) {
    (void)s;
    (void)keen;
}
#endif
static inline void sg_task_on(sg_task* task, sg_spare* s) {
    task->on = s;
    s->now = task;
    s->others = sg_line_asked.first != NULL;
    s->begun = false;
}
/* A thread is no more spare: it has a task, or ends. */
static void sg_spare_taken(sg_spare* s) {
    sg_spare_out(&sg_spares, s);
    if (s->asleep) sg_spares_asleep--;
    s->listed = false;
}
static void sg_line_put(sg_line* line, sg_task* task, int state) {
    __atomic_store_n(&task->state, state, __ATOMIC_RELAXED);
    task->next = NULL;
    task->prior = line->last;
    if (line->last) line->last->next = task;
    else line->first = task;
    line->last = task;
}
static void sg_line_out(sg_task* task) {
    sg_line* line = task->state == SG_ASKED ? &sg_line_asked : &sg_line_all;
    if (task->prior) task->prior->next = task->next;
    else line->first = task->next;
    if (task->next) task->next->prior = task->prior;
    else line->last = task->prior;
}
/* A task that waits for its turn is among those asked for now. */
static void sg_line_ask(sg_task* task) {
    sg_line_out(task);
    sg_line_put(&sg_line_asked, task, SG_ASKED);
}
/* The task of the thread has ended: those it started that wait for a core are its own no more. */
static void sg_me_forget(sg_me_t* me) {
    for (sg_task* t = me->last; t; t = t->own_prior) t->by = NULL;
    me->last = NULL;
}
/* A task waits no more, and starts with what `state` says. */
static sg_task* sg_line_take(sg_task* task, int state) {
    sg_line_out(task);
    if (task->by) {
        if (task->own_next) task->own_next->own_prior = task->own_prior;
        else task->by->last = task->own_prior;
        if (task->own_prior) task->own_prior->own_next = task->own_next;
    }
    task->on = NULL;
    __atomic_store_n(&task->state, state, __ATOMIC_RELAXED);
    __atomic_sub_fetch(&sg_tasks_waiting, 1, __ATOMIC_SEQ_CST);
    if (state == SG_AHEAD) sg_tasks_ahead++;
    return task;
}
/* Whether somebody is known to wait for the task. */
static inline bool sg_task_waited(sg_task* task) { return __atomic_load_n(&task->waited, __ATOMIC_RELAXED) || __atomic_load_n(&task->wanted, __ATOMIC_RELAXED); }
/* Whether a core has a task that nobody waits for, or `main` (choice 4133). It ends once it has seen as many threads as
   cores are taken: below them may be thousands that sleep in a call of C. One that begins is not among them until it has
   its task, and lets those that were asked for before go then (`sg_spare.others`). */
static bool sg_core_unasked(void) {
    int cores = sg_cores_taken();
    for (sg_spare* s = sg_runners; s && cores > 0; s = s->below) {
        if (__atomic_load_n(&s->me->counts, __ATOMIC_RELAXED) <= 1) continue;
        if (s == &sg_main_spare || (s->now && !sg_task_waited(s->now))) return true;
        cores--;
    }
    return false;
}
/* Whether one more task that is asked for may run ahead of its turn. */
static inline bool sg_ahead_may(void) { return sg_tasks_ahead < sg_cores_there() && sg_core_unasked(); }
/* The next of the tasks that wait, or NULL: with a core the one started first, where fewer than `most`
   are taken; and else the first of those asked for, where one more may run ahead of its turn. */
static sg_task* sg_line_next(int most) {
    sg_task* first = sg_line_all.first;
    sg_task* asked = sg_line_asked.first;
    if ((first || asked) && sg_cores_taken() < most) {
        return sg_line_take(!first || (asked && asked->order < first->order) ? asked : first, SG_CORE);
    }
    return asked && sg_ahead_may() ? sg_line_take(asked, SG_AHEAD) : NULL;
}
/* The task of this thread has ended: the next one that waits, or NULL, and then the thread is spare. It
   keeps its core for one that has its turn. One that let go of its core, or was told while every core
   was taken, takes none where that would be one too many. */
static sg_task* sg_task_after(sg_spare* s, sg_task* ended) {
    sg_core_mtx_lock(&sg_spares_lock);
    ended->on = NULL;
    s->now = NULL;
    if (s->beside) __atomic_store_n(&sg_tasks_beside, sg_tasks_beside > 0 ? sg_tasks_beside - 1 : 0, __ATOMIC_RELAXED);
    if (s->ahead) {
        s->ahead = false;
        /* (None is counted in a child of `fork`.) */
        if (sg_tasks_ahead > 0) sg_tasks_ahead--;
    }
    sg_me_forget(s->me);
    bool has = __atomic_load_n(&s->me->counts, __ATOMIC_RELAXED) > 1;
    sg_task* task = sg_line_next(sg_cores_there() + (has ? 1 : 0) - (s->lent ? 1 : 0));
    if (!task && s->newest && sg_line_all.last) task = sg_line_take(sg_line_all.last, SG_NEWEST);
    s->newest = task && task->state == SG_NEWEST;
    s->lent = s->beside = false;
    if (task) {
        sg_task_on(task, s);
        /* (It is keen no more only after it has told the end of the last one: see `sg_task_run_all`.) */
        if (task->wanted) sg_spare_keen(s, true);
    }
    if (!task) {
        s->task = NULL;
        s->asleep = false;
        s->listed = true;
        sg_spare_out(&sg_runners, s);
        sg_spare_put(&sg_spares, s);
    } else if (task->state == SG_CORE && !has) {
        __atomic_add_fetch(&sg_awake, SG_A_CORE, __ATOMIC_SEQ_CST);
        __atomic_store_n(&s->me->counts, SG_A_CORE + 1, __ATOMIC_RELAXED);
    } else if (task->state == SG_AHEAD) {
        s->ahead = true;
        if (has) {
            __atomic_store_n(&s->me->counts, 1, __ATOMIC_RELAXED);
            (void)__atomic_sub_fetch(&sg_awake, SG_A_CORE, __ATOMIC_SEQ_CST);
        }
    }
    sg_core_mtx_unlock(&sg_spares_lock);
    return task;
}
/* Whether a thread was there for the task. */
static bool sg_spare_take(sg_task* task) {
    if (!__atomic_load_n(&sg_spares, __ATOMIC_RELAXED)) return false;
    sg_core_mtx_lock(&sg_spares_lock);
    sg_spare* s = sg_spares;
    bool asleep = s && s->asleep;
    if (s) {
        sg_spare_taken(s);
        sg_spare_put(&sg_runners, s);
        s->ahead = task->state == SG_AHEAD;
        s->lent = task->state == SG_LENT;
        s->newest = task->state == SG_NEWEST;
        sg_task_on(task, s);
        sg_spare_keen(s, task->wanted);
        /* One that is awake goes on as it sees the task, and is not touched after. */
        if (!asleep) __atomic_store_n(&s->task, task, __ATOMIC_RELEASE);
    }
    sg_core_mtx_unlock(&sg_spares_lock);
    if (asleep) {
        sg_mtx_lock(&s->m);
        s->task = task;
        sg_cnd_signal(&s->c);
        sg_mtx_unlock(&s->m);
    }
    return s != NULL;
}
/* Whether the stack of this thread was used to 4 MB and more: the system has those pages back only
   when the thread ends. (Not less: Linux may give a stack its first 2 MB as one page.) */
#define SG_SPARE_STACK ((size_t)4 << 20)
static bool sg_spare_deep(void) {
#if defined(_WIN32)
    ULONG_PTR low, high;
    GetCurrentThreadStackLimits(&low, &high);
    MEMORY_BASIC_INFORMATION left;
    return VirtualQuery((void*)low, &left, sizeof left) != 0 && left.State == MEM_RESERVE && high - low - left.RegionSize > SG_SPARE_STACK;
#else
    uintptr_t at = ((uintptr_t)__builtin_frame_address(0) - SG_SPARE_STACK) & ~(uintptr_t)0xffff;
#if defined(__APPLE__)
    char there = 0;
#else
    unsigned char there = 0;
#endif
    return at > sg_stack_low && mincore((void*)at, 1, &there) == 0 && (there & 1);
#endif
}
/* The next task of this thread, which is in the list, or NULL when it is to end. */
static sg_task* sg_spare_next(sg_spare* s) {
    sg_task* task;
    for (int look = 0, most = sg_looks() - 2; look < most; look++) {
        if ((task = __atomic_load_n(&s->task, __ATOMIC_ACQUIRE))) return task;
        sg_pause_for(look);
    }
    bool deep = sg_spare_deep();
    sg_core_mtx_lock(&sg_spares_lock);
    if (!s->listed) {
        /* Given one meanwhile. */
        sg_core_mtx_unlock(&sg_spares_lock);
        return __atomic_load_n(&s->task, __ATOMIC_ACQUIRE);
    }
    bool ends = deep || sg_spares_asleep >= sg_cores_there();
    if (ends) {
        sg_spare_taken(s);
    } else {
        s->asleep = true;
        sg_spares_asleep++;
    }
    sg_core_mtx_unlock(&sg_spares_lock);
    if (ends) return NULL;
    SG_SPARE_SLEEPS();
    sg_mtx_lock(&s->m);
    int64_t ns = SG_SPARE_NS;
    while (!(task = s->task)) {
        if (ns < 0) {
            sg_cnd_wait(&s->c, &s->m);
        } else if (!sg_cnd_wait_ns(&s->c, &s->m, ns)) {
            sg_mtx_unlock(&s->m);
            sg_core_mtx_lock(&sg_spares_lock);
            ends = s->listed;
            if (ends) sg_spare_taken(s);
            sg_core_mtx_unlock(&sg_spares_lock);
            if (ends) return NULL;
            /* Taken out of the list as its time ended: the task is on its way. */
            ns = -1;
            sg_mtx_lock(&s->m);
        }
    }
    sg_mtx_unlock(&s->m);
    SG_SPARE_WAKES();
    return task;
}
static void sg_tasks_go_to(int most);
static void sg_task_run_all(sg_task* task, bool keen) {
    sg_me_join(task->order, sg_state_core(task->state) ? SG_A_CORE + 1 : 1);
    sg_spare me;
    me.me = &sg_me;
    sg_me.spare = &me;
    me.turn = 0;
    me.used = 0;
    me.idle = 0;
    me.looked = 0;
    me.keen = keen;
    me.listed = me.stays = me.waits = me.ready = me.computes = me.beside = false;
    me.ahead = task->state == SG_AHEAD;
    me.lent = task->state == SG_LENT;
    me.newest = task->state == SG_NEWEST;
    sg_mtx_init(&me.m);
    sg_cnd_init(&me.c);
    sg_used_begin(&me.of);
    sg_core_mtx_lock(&sg_spares_lock);
#if !defined(_WIN32)
    static bool asked = false;
    if (!asked) {
        asked = true;
        (void)pthread_atfork(NULL, NULL, sg_tasks_forked);
    }
#endif
    sg_spare_put(&sg_runners, &me);
    sg_task_on(task, &me);
    sg_spare_keen(&me, task->wanted);
    sg_core_mtx_unlock(&sg_spares_lock);
    while (task) {
        /* (Written by whoever gave it the task, which it has seen since.) */
        if (me.others && !sg_task_waited(task)) sg_tasks_go_to(sg_cores_there());
        sg_task_now = task;
        __atomic_store_n(&me.begun, true, __ATOMIC_RELAXED);
        __atomic_store_n(&me.me->turns, me.me->turns + 1, __ATOMIC_RELAXED);
#if SG_UNWIND
        /* A thread starts at once, and may be given to a group after: whether its panic ends it alone
           is asked when it panics (`sg_isolates`). */
        sg_bounded_run(task);
#else
        task->run(task);
#endif
        /* Before its end is told: then the program may end, and its blocks be counted. */
        sg_thread_let_go();
        sg_task_now = NULL;
        me.me->at = NULL;
        /* It is spare before its end is told, so that a program which starts a task, waits for it and
           starts another needs one thread: that one waits until the end is told, a few steps. */
        sg_task* next = sg_task_after(&me, task);
        sg_task_ended(task);
#if defined(__APPLE__)
        if (next && __atomic_load_n(&me.keen, __ATOMIC_RELAXED)) {
            sg_core_mtx_lock(&sg_spares_lock);
            sg_spare_keen(&me, next->wanted);
            sg_core_mtx_unlock(&sg_spares_lock);
        }
#endif
        /* After whoever waits for it was told, and counted awake. */
        if (next) {
            sg_live_down(NULL);
        } else {
            sg_live_off(__atomic_exchange_n(&me.me->counts, 1, __ATOMIC_RELAXED), NULL);
            next = sg_spare_next(&me);
            if (next && sg_state_core(next->state)) __atomic_store_n(&me.me->counts, SG_A_CORE + 1, __ATOMIC_RELEASE);
        }
        task = next;
        if (task) me.me->order = task->order;
    }
    sg_me_leave();
    sg_used_end(&me.of);
    sg_cnd_destroy(&me.c);
    sg_mtx_destroy(&me.m);
}
static SG_THREAD_MAIN(sg_task_main, task) {
    sg_task_run_all(task, false);
    return SG_THREAD_END;
}
#if defined(__APPLE__)
/* One that was started keen, or may be: a thread that a keen one starts has its priority. */
static SG_THREAD_MAIN(sg_task_main_keen, task) {
    sg_task_run_all(task, true);
    return SG_THREAD_END;
}
#endif
/* The task starts now, and is given a thread. */
static void sg_task_give(sg_task* task) {
    if (sg_spare_take(task)) return;
    const char* at = task->at;
    bool core = sg_state_core(task->state);
    sg_thread thread;
#if defined(__APPLE__)
    /* The newest one may be asked for before its thread has begun, which nobody could make keen then. */
    bool keen = task->state == SG_NEWEST || __atomic_load_n(&task->wanted, __ATOMIC_RELAXED);
    int code = keen ? sg_thread_start_keen(&thread, sg_task_main_keen, task) : sg_thread_start(&thread, sg_tasks_crowd() ? sg_task_main_keen : sg_task_main, task, true);
#else
    int code = sg_thread_start(&thread, sg_task_main, task, true);
#endif
    if (code == 0) return;
    if (core) (void)__atomic_sub_fetch(&sg_awake, SG_A_CORE, __ATOMIC_SEQ_CST);
    sg_refused(code, "this task", at);
}
/* A task that another thread started. A system that refuses the thread ends the process. */
static void sg_task_give_other(sg_task* task) {
    SG_HELD(1);
    sg_task_give(task);
    SG_HELD(-1);
}
/* The tasks that may start now do: until `most` cores are taken. Whoever gives a core back looks for a task
   after, and whoever makes a task wait looks for a core after, so one of the two sees the other. */
static void sg_tasks_go_to(int most) {
    while (__atomic_load_n(&sg_tasks_waiting, __ATOMIC_SEQ_CST)) {
        sg_core_mtx_lock(&sg_spares_lock);
        sg_task* task = sg_line_next(most);
        if (task && task->state == SG_CORE) __atomic_add_fetch(&sg_awake, SG_A_CORE, __ATOMIC_SEQ_CST);
        sg_core_mtx_unlock(&sg_spares_lock);
        if (!task) return;
        sg_task_give_other(task);
    }
}
static void sg_tasks_go(void) {
    if (sg_cores_taken() < sg_cores_there()) sg_tasks_go_to(sg_cores_there());
}
/* A task that is asked for, if it still waits for a core: whether it did. It starts now, as `as` says: with
   the core of the one that waits for it (SG_LENT); or with one that is free, and else in the place of the one that
   waits (SG_INSTEAD), or ahead of its turn (SG_AHEAD), and if that may not be (`sg_ahead_may`) it is among the next. One that
   has a thread already runs on as one that somebody waits for (`sg_spare_keen`). */
__attribute__((noinline)) static bool sg_task_ask(sg_task* task, int as) {
    int state = __atomic_load_n(&task->state, __ATOMIC_RELAXED);
    if (state != SG_IN_LINE && state != SG_ASKED && __atomic_load_n(&task->wanted, __ATOMIC_RELAXED)) return false;
    sg_core_mtx_lock(&sg_spares_lock);
    state = task->state;
    bool waits = state == SG_IN_LINE || state == SG_ASKED, starts = waits;
    __atomic_store_n(&task->wanted, true, __ATOMIC_RELAXED);
    if (!waits && task->on) sg_spare_keen(task->on, true);
    if (waits) {
        if (as == SG_LENT) sg_me.lent = true;
        else if (sg_cores_taken() < sg_cores_there()) as = SG_CORE;
        if (as != SG_AHEAD || sg_ahead_may()) {
            sg_line_take(task, as);
            if (sg_state_core(as)) __atomic_add_fetch(&sg_awake, SG_A_CORE, __ATOMIC_SEQ_CST);
        } else {
            starts = false;
            if (state == SG_IN_LINE) sg_line_ask(task);
        }
    }
    sg_core_mtx_unlock(&sg_spares_lock);
    if (starts) sg_task_give_other(task);
    return waits;
}
/* Of the tasks this thread started, the last that waits for a core starts now: with the core of the thread,
   which is to sleep, for good, or with one that is free, and else ahead of its turn. Whoever collects what a
   thousand tasks send sleeps a thousand times, so only one runs ahead this way: while one does, the
   next is asked for, and the thread of the one that ends takes it. */
__attribute__((noinline)) static void sg_tasks_own(void) {
    sg_me_t* me = &sg_me;
    sg_core_mtx_lock(&sg_spares_lock);
    sg_task* task = me->last;
    if (task) {
        __atomic_store_n(&task->wanted, true, __ATOMIC_RELAXED);
        if (sg_cores_taken() < sg_cores_there() + (__atomic_load_n(&me->counts, __ATOMIC_RELAXED) > 1 ? 1 : 0)) {
            sg_line_take(task, SG_CORE);
            __atomic_add_fetch(&sg_awake, SG_A_CORE, __ATOMIC_SEQ_CST);
        } else if (!sg_tasks_ahead) {
            sg_line_take(task, SG_AHEAD);
        } else {
            if (task->state == SG_IN_LINE) sg_line_ask(task);
            task = NULL;
        }
    }
    sg_core_mtx_unlock(&sg_spares_lock);
    if (task) sg_task_give_other(task);
}
static void sg_tasks_watch(void);
/* Every core has a task: this one waits. */
__attribute__((noinline)) static void sg_task_wait(sg_task* task) {
    sg_me_t* me = &sg_me;
    sg_core_mtx_lock(&sg_spares_lock);
    /* Those of the line before may have waited, and these compute: so what was seen of them says nothing here. */
    if (!__atomic_load_n(&sg_tasks_waiting, __ATOMIC_RELAXED)) sg_tasks_seen = 0;
    sg_line_put(&sg_line_all, task, SG_IN_LINE);
    __atomic_add_fetch(&sg_tasks_waiting, 1, __ATOMIC_SEQ_CST);
    /* (A thread of C may end, and nobody tells the task.) */
    task->by = me->counts ? me : NULL;
    if (task->by) {
        task->own_next = NULL;
        task->own_prior = me->last;
        if (me->last) me->last->own_next = task;
        me->last = task;
    }
    bool watched = sg_tasks_watched;
    sg_tasks_watched = true;
    sg_core_mtx_unlock(&sg_spares_lock);
    if (!watched) sg_tasks_watch();
    sg_tasks_go();
}
/* The look at the tasks that run while others wait for a core, on the clock's thread: how long until the
   next, 0 for none. One that was in the same task at the look before lets go of its core, or of its place
   ahead of its turn, and so does one that only waited since, whatever task it is in by now (choice 4362): calls
   of C that sleep for 5 ms are never seen twice, and a thousand of them ran a few at a time. Those that come in the
   place of tasks that wait mostly do the same. So the first two looks come after a millisecond each, and as long as
   some wait and fewer compute than there are cores the next do too, and as many start as were seen to wait since
   the line last was empty, twice as many each time: a thousand calls that sleep for 5 ms are all over after some
   0.1 s on four cores. As many that compute as there are cores end that, and nothing of one that computes is taken
   before 10 ms.
   Those that compute go on beside the ones that come in their place, and the more there are, the longer
   the system lets a short task wait for its turn: behind a thousand of a second each, a request waited
   up to 1.5 s on eight cores of Linux where ten more came at each look, and 0.05 s this way. So as
   many as there are cores go beside, and past that one more at a time, ever more seldom. Half of the
   places go to the newest of the tasks that wait, one after another as they end: a short one that nobody
   is seen to wait for comes to its turn too.
   A thread that wants a core and had none since the last look computes too (choice 4105). Taken for one that
   sleeps, it had another start in its place, which then had less of a core still: of a thousand tasks
   that compute 940 ran at once on sixteen cores, and 35 this way. So tasks that wait awake, in a loop, for
   one that has not started have it start at this pace, and no sooner. Seen so once, one that has a core counts
   as neither: a thread that sleeps again and again is seen now and then just as it wakes.
   One that was given its task and has had no core since is in no task yet, so it keeps its place (choice 4340).
   Where other programs keep the cores busy that takes a while, and with its place given to another, which had
   to wait as long, twice as many tasks computed at once. */
#ifndef SG_TASKS_LOOK
#define SG_TASKS_LOOK 10000000
#endif
#define SG_TASKS_SOON 2
static int64_t sg_tasks_look(void) {
    static int soon = SG_TASKS_SOON;
    static uint32_t look = 0;
    look++;
#if defined(__APPLE__)
    static int64_t looked_at = 0;
    int64_t now = sg_monotonic(), spent = 0;
#endif
    int64_t back = 0, little = soon ? SG_USED_LITTLE / 10 : SG_USED_LITTLE;
    bool computes = false;
    sg_core_mtx_lock(&sg_spares_lock);
    if (!sg_tasks_waiting && !sg_tasks_beside) {
        sg_tasks_watched = false;
#if defined(__APPLE__)
        looked_at = 0;
        sg_keen_off = 0;
        for (sg_spare* s = sg_runners; s; s = s->below) sg_spare_keen(s, false);
        (void)sg_pool_keen(false);
#endif
        sg_tasks_seen = 0;
        sg_core_mtx_unlock(&sg_spares_lock);
        soon = SG_TASKS_SOON;
        return 0;
    }
    int beside = 0, computing = 0, waiting = 0;
    for (sg_spare* s = sg_runners; s; s = s->below) {
        bool has = __atomic_load_n(&s->me->counts, __ATOMIC_ACQUIRE) > 1 || s->ahead;
        s->stays = s->waits = false;
        if (!has && !s->beside && !s->newest && !s->keen) continue;
        uint32_t turn = __atomic_load_n(&s->me->turns, __ATOMIC_RELAXED);
        int64_t used = sg_used(s->of);
        bool begun = __atomic_load_n(&s->begun, __ATOMIC_RELAXED), same = turn == s->turn, seen = s->looked + 1 == look;
#if defined(__APPLE__)
        if (s->keen && seen) spent += used - s->used;
#endif
        s->looked = look;
        /* What it did since the look before is known where that saw it too, or it is in the same task still. */
        bool known = begun && (same || seen);
        s->idle = known && used - s->used < little ? s->idle + 1 : 0;
        /* (On Linux the answer is read from a file: asked for once, once more if it was ready, and then at every eighth look.) */
        if (s->idle && (!same || s->idle % 8 == 1 || (s->idle == 2 && s->ready))) s->ready = sg_used_ready(s->of, s->idle);
        bool unsure = has && s->idle == 1 && s->ready, computes_now = known && !unsure && (!s->idle || s->ready);
        s->computes = same && computes_now;
        s->turn = turn;
        s->used = used;
        if (s->computes) sg_spare_keen(s, false);
        if (has) {
            s->stays = same && begun;
            s->waits = known && !computes_now && !unsure;
            s->beside = false;
            if (computes_now) computing++;
            if (s->computes) computes = true;
        } else {
            if (s->newest || s->computes) beside++;
            if (same && begun) s->newest = false;
            s->beside = s->computes;
        }
    }
#if defined(__APPLE__)
    sg_keen_look(spent, looked_at ? now - looked_at : 0);
    looked_at = now;
#endif
    int newest = 0, cores = sg_cores_there();
    bool crowded = computing + beside >= cores;
    if (sg_tasks_waiting) {
        static int full = 0;
        int room = 0, times = beside / cores + 1;
        if (!computes) {
            full = 0;
        } else if (!soon) {
            room = cores - beside;
            if (room > 0) full = 0;
            else room = ++full >= times * times ? (full = 0, 1) : 0;
            newest = (room + 1) / 2;
            room -= newest;
        }
        for (sg_spare* s = sg_runners; s; s = s->below) {
            if (!s->waits && !(s->computes && s->stays && room > 0)) continue;
            if (s->waits) waiting += __atomic_load_n(&s->me->counts, __ATOMIC_RELAXED) > 1;
            else room--;
            s->beside = s->computes;
            back += __atomic_exchange_n(&s->me->counts, 1, __ATOMIC_RELAXED) - 1;
            if (s->ahead) sg_tasks_ahead--;
            s->ahead = false;
        }
    }
    beside = 0;
    for (sg_spare* s = sg_runners; s; s = s->below) beside += s->beside;
    __atomic_store_n(&sg_tasks_beside, beside, __ATOMIC_RELAXED);
    if (crowded) soon = sg_tasks_seen = 0;
    else if (waiting) soon = SG_TASKS_SOON, sg_tasks_seen += waiting;
    else if (soon) soon--;
    int waited = sg_tasks_seen;
    sg_core_mtx_unlock(&sg_spares_lock);
    if (back) (void)__atomic_sub_fetch(&sg_awake, back, __ATOMIC_SEQ_CST);
    sg_tasks_go_to(waited > cores ? waited : cores);
    for (; newest > 0; newest--) {
        sg_core_mtx_lock(&sg_spares_lock);
        sg_task* task = sg_line_all.last ? sg_line_take(sg_line_all.last, SG_NEWEST) : NULL;
        sg_core_mtx_unlock(&sg_spares_lock);
        if (!task) break;
        sg_task_give_other(task);
    }
    return soon ? SG_TASKS_LOOK / 10 : SG_TASKS_LOOK;
}
#if SG_UNWIND
/* What a task started now is to a group (choice 2632): given to one as it starts, or started by a
   task that was; one given later is found through `starter` (see `sg_under_group`). */
static inline void sg_task_under(sg_task* task, bool grouped) {
    task->bounded = grouped || (sg_task_now && __atomic_load_n(&sg_task_now->bounded, __ATOMIC_RELAXED));
    task->starter = sg_task_now;
    task->panicked = false;
    task->left = NULL;
}
/* A task kept beyond the one that starts it (`System.taskKeep(f(x))`, as the one that opens a
   connection for the pool of a `DbSource`) keeps no look at that one, which may have ended when
   this one runs: it is under a group if that one is now (choice 4086). Settled at the call, before
   any thread can run the task (choice 4547). */
static inline void sg_task_alone(sg_task* task) {
    if (!task->bounded) task->bounded = sg_task_now && sg_under_group(sg_task_now);
    task->starter = NULL;
}
#endif
static void sg_task_start(sg_task* task, void (*run)(sg_task*), const char* name, const char* at SG_GROUPED_PARAM) {
    task->name = name;
    task->at = at;
    task->run = run;
    task->kind = SG_THREAD;
    task->cut = 0;
    task->holds_in = false;
    task->wanted = task->waited = false;
    task->on = NULL;
#if SG_LOG_FEEDS
    task->quiet = sg_task_now && sg_task_now->quiet;
#endif
#if SG_UNWIND
    sg_task_under(task, grouped);
#endif
    task->waiter = NULL;
    task->state = SG_CORE;
    task->order = __atomic_add_fetch(&sg_mes_started, 1, __ATOMIC_RELAXED);
    if (sg_cores_taken() >= sg_cores_there() || __atomic_load_n(&sg_tasks_waiting, __ATOMIC_RELAXED)) {
        sg_live_up();
        sg_task_wait(task);
        return;
    }
    __atomic_add_fetch(&sg_awake, SG_A_CORE + 1, __ATOMIC_SEQ_CST);
    sg_task_give(task);
}
/* The block of a task given back, as it was taken (`sg_task_block`, after the pool). */
static inline void sg_task_free(void* p);
#if SG_UNWIND
/* The block of a task that is dropped, freed once what it gave has ended, as a panic of a
   `dispose` goes through the drop too (see `SG_PART`). */
static inline void sg_task_ending(sg_task** t) { sg_task_free(*t); }
#define SG_TASK_ENDING __attribute__((cleanup(sg_task_ending), unused)) sg_task*
#endif
/* `wait`, and the drop of a task on a way out with an error: this thread sleeps until it ends, and
   the count sees it (`sg_awake`). After `await` it is quick: the task has ended. */
static inline void sg_task_join(sg_task* task, const char* loc) { sg_park(task, loc); }

/* `tasks.add(task)`: the task tells the group of the list when it ends, or now, if it has. */
static void sg_group_add(sg_group** slot, sg_task* t) {
    sg_group* g = *slot;
    if (!g) {
        g = malloc(sizeof(sg_group));
        if (!g) abort();
        sg_mtx_init(&g->m);
        sg_cnd_init(&g->c);
        g->first = g->last = NULL;
        g->ended = 0;
        g->job = NULL;
        g->sleepers = (sg_sleepers){ 0, 0 };
        g->seen = 0;
        g->ahead = NULL;
        *slot = g;
    }
    void* none = NULL;
    if (!__atomic_compare_exchange_n(&t->waiter, &none, (void*)((uintptr_t)g + SG_GROUP), false, __ATOMIC_ACQ_REL, __ATOMIC_ACQUIRE)) {
        (void)sg_ended_settle(t, none);
        sg_group_told(g, t);
    }
}
static void sg_group_free(sg_group* g) {
    if (!g) return;
    sg_mtx_destroy(&g->m);
    sg_cnd_destroy(&g->c);
    free(g);
}
/* The first task of the group that ended, taken out of it; NULL if none has. */
static sg_task* sg_group_pop(sg_group* g) {
    sg_task* t = g->first;
    if (t) {
        g->first = t->later;
        if (!g->first) g->last = NULL;
        g->ended--;
        /* It leaves the list, and those after it move up. */
        if (g->seen > 0) g->seen--;
    }
    return t;
}
/* Whether the task waits for a core. */
static inline bool sg_task_in_line(sg_task* t) {
    if (t->kind != SG_THREAD) return false;
    int state = __atomic_load_n(&t->state, __ATOMIC_RELAXED);
    return state == SG_IN_LINE || state == SG_ASKED;
}
/* Whoever waits for the `n` tasks of a list waits on, under the group's lock, and gives its place to one of them
   after another. For the end of all: to the first that has not ended, if that waits for a core; while
   it runs, the tasks of the list have their turn, and one more would only be in their way. For the
   end of any: to the first that waits for a core, when the one before has ended. */
static void sg_group_ask(sg_group* g, void* const* tasks, int64_t n, bool any, int as) {
    if (!sg_tasks_crowd() || (any && g->ahead)) return;
    for (; g->seen < n; g->seen++) {
        sg_task* t = tasks[g->seen];
        if (sg_task_in_line(t)) {
            if (sg_task_ask(t, as) && any) g->ahead = t;
            return;
        }
        if (!any && __atomic_load_n(&t->waiter, __ATOMIC_ACQUIRE) != SG_ENDED) {
            /* (One that the look took out of its turn has no place before the others yet. One that has its turn needs
               none: it is as long as the rest of the list, mostly.) */
            if (t->kind == SG_THREAD && __atomic_load_n(&t->state, __ATOMIC_RELAXED) == SG_NEWEST) (void)sg_task_ask(t, as);
            return;
        }
    }
}
/* `await Task.whenAll(tasks)`: whether all `n` tasks of the list have ended; if not, the async
   task running now is woken when one does. */
static bool sg_group_all(sg_group* g, void* const* tasks, int64_t n, const char* loc) {
    if (n == 0) return true;
    sg_mtx_lock(&g->m);
    bool all = g->ended == n;
    g->job = all ? NULL : sg_job_now;
    if (!all) sg_group_ask(g, tasks, n, false, SG_AHEAD);
    sg_mtx_unlock(&g->m);
    if (!all) sg_job_at(sg_job_now, loc);
    return all;
}
/* `await Task.whenAny(ref tasks)`: the first task to end, taken out of the group, or NULL; then
   the async task running now is woken when one ends. */
static sg_task* sg_group_any(sg_group* g, void* const* tasks, int64_t n, const char* loc) {
    sg_mtx_lock(&g->m);
    sg_task* t = sg_group_pop(g);
    g->job = t ? NULL : sg_job_now;
    if (!t) sg_group_ask(g, tasks, n, true, SG_AHEAD);
    sg_mtx_unlock(&g->m);
    if (!t) sg_job_at(sg_job_now, loc);
    return t;
}
/* The same for code that is not async, and for the drop of a list that still holds tasks (on a
   way out with an error): the thread sleeps. */
static void sg_group_park_all(sg_group* g, void* const* tasks, int64_t n, const char* loc) {
    if (n == 0) return;
    sg_mtx_lock(&g->m);
    while (g->ended < n) {
        sg_group_ask(g, tasks, n, false, sg_me_gives());
        sg_sleepers_wait(&g->sleepers, &g->c, &g->m, loc);
    }
    sg_mtx_unlock(&g->m);
}
static sg_task* sg_group_park_any(sg_group* g, void* const* tasks, int64_t n, const char* loc) {
    sg_mtx_lock(&g->m);
    sg_task* t;
    while (!(t = sg_group_pop(g))) {
        sg_group_ask(g, tasks, n, true, sg_me_gives());
        sg_sleepers_wait(&g->sleepers, &g->c, &g->m, loc);
    }
    sg_mtx_unlock(&g->m);
    return t;
}
SG_COLD static _Noreturn void sg_when_any_empty(const char* loc) {
    SG_PANIC_START();
    fprintf(stderr, "panic: `Task.whenAny` is given an empty list, so no task could end\n");
    sg_die(loc);
}


/* The pool: the threads that run async tasks, as many as there are cores, started as they are
   needed. As in Tokio, each thread has a queue of its own, a ring of 256 tasks that it takes from
   first in first out and that the others take half of when they have nothing (they steal), and a
   slot for the task that the task it runs woke: that one runs next, while what the two share is
   still in the cache. Three in a row at most come from the slot, so that two tasks that wake each
   other leave the rest a turn; and a thread that looks for work takes it too, so that it need not
   wait for the end of a long task (in Tokio the slot is the thread's own). A task woken outside
   the pool (the main thread, a thread of `Task.run`, the clock, the threads of input and output)
   goes on the queue the threads share, under a lock, and so does half a ring that is full. Every
   61 tasks a thread looks there first, and at its loop of the network. The task woken last from
   outside goes first there (choice 4116): where the clock wakes many at once and each computes, one
   that starts others at every turn would else come after all it started at the turn before, late,
   and so start more at once, which wait the longer.
   A program on the network has a loop of the network for each thread of the pool (1708, see
   `NET_ASYNC_RUNTIME`), and every thread is started when the loops open. A socket goes on the loop
   of the thread that holds the fewest the first time a task waits for it, and stays there (1710),
   so the task of a connection runs where its socket is read, as C's thread on each core does it
   with a listener of its own. A thread with nothing to do waits on its own loop, not on a
   condition, and is woken there (1709: an `eventfd` on Linux, `EVFILT_USER` on macOS, a packet on
   Windows). The tasks a loop wakes go on the ring of the thread in its round, and another thread is
   woken to take some only when more than `SG_SHARE_AT` wait there. A thread busy with one long task
   does not look at its loop: the clock's thread looks at the loops (`sg_pool_watch`), and takes
   what is ready on one that nobody has looked at for a while; another thread then runs it (1711).
   It looks at the slots and the rings the same way, in a program without the network too (4091): a
   task put in the slot wakes nobody, since the task that woke it mostly waits a moment later and
   its thread goes on with it, but one that computes on would keep it waiting to its end, however
   many threads sleep. What a thread still holds when it has been in one task from one look to the
   next goes to another thread. Told of each task put in a slot, as Go does, a thread was woken
   for nothing nearly every time: a sieve of 2,000 tasks in a chain took over three times as long.
   On the network a thread that has not slept from one look to the next and still holds a task has one more
   woken too, however short its tasks are (4426): both ends of a stream had come to one thread, whose ring
   gave them their answers, and stayed there while the others slept. And where the tasks are long the threads
   with nothing to do sleep on all the loops together (`sg_pool_long`).
   Threads are woken by Tokio's rule: while there is work, one thread at most is woken to look for
   it (it searches), the one that finds it wakes the next, and half the threads at most search at
   once. One that finds nothing while the tasks are very short rests for a moment before it goes to
   sleep (`sg_pool_rest`). With one queue under one lock for every thread, an echo over eight
   connections made a million calls of the system's lock (`futex`) on Linux; with one loop for every thread, 50
   connections got 0.64 times the answers of Zig's thread for each connection on four cores. */
#define SG_RING 256
#define SG_LIFO_MOST 3
#define SG_POOL_EVERY 61
#define SG_SHARE_AT 1
#define SG_LOOK_SKIP 4
/* How long the tasks of a program on the network take where they are long, for each turn; by how much more than that the
   threads must have been in them before they are taken to be; and what a thread found in one by a look of the watch counts
   for, the time between two looks (`sg_pool_lengths`; nanoseconds). A test gives the first two. */
#ifndef SG_LONG_TASK
#define SG_LONG_TASK 40000
#define SG_LONG_SURE 8000000
#endif
#define SG_LONG_LOOK 1000000
/* For how many nanoseconds a thread rests (`sg_pool_rest`; Linux makes it some 50,000 more), and how
   long the tasks take where it does. A test gives its own; 0 is a pool where none rests. */
#ifndef SG_POOL_REST
#if defined(_WIN32)
#define SG_POOL_REST 0
#else
#define SG_POOL_REST 500000
#endif
#endif
#define SG_POOL_BRIEF 3000
#define SG_POOL_LOOK 100000
/* The blocks of tasks that ended, kept for the next ones (choice 4142). The task that starts others goes from thread to
   thread, and those end on any of them. The allocator gives a block back to the thread it came from, so each thread
   that had once started some held pages for as many: 8.6 MB for a thousand tasks at once on 16 cores, and 3.5 so. A thread
   of the pool keeps up to twice SG_BLOCK_RUN blocks of each size and hands on as many as that in one step, to
   any thread that has none. There are at most SG_BLOCKS_MOST bytes on their way; what is more goes back to the allocator.
   Only where the allocator is the one of a release build: a debug build counts its blocks, and a sanitizer looks
   for one used after it was given back. */
#if !defined(SG_BLOCKS_KEPT)
#if defined(SG_MIMALLOC)
#define SG_BLOCKS_KEPT 1
#else
#define SG_BLOCKS_KEPT 0
#endif
#endif
#define SG_BLOCK_ALIGNED 255
/* As fine as mimalloc's own sizes: a task takes no more than it did. */
#define SG_BLOCK_UNIT 32
#define SG_BLOCK_SIZES 32
#define SG_BLOCK_RUN 16
#ifndef SG_BLOCKS_MOST
#define SG_BLOCKS_MOST ((size_t)512 << 10)
#endif
#if SG_BLOCKS_KEPT
/* The next one kept of its size, and in the first of a run on its way the next run. */
typedef struct sg_kept_block { struct sg_kept_block* next; struct sg_kept_block* run; } sg_kept_block;
static struct { sg_mtx lock; size_t bytes; sg_kept_block* runs[SG_BLOCK_SIZES + 1]; } sg_blocks_on_way = { .lock = SG_MTX_INIT };
#endif
typedef struct sg_worker {
    /* The ring: this thread alone puts at `tail`; it and the threads that steal take at `head`,
       by exchange; every entry is read and written atomically. */
    _Alignas(64) uint32_t head;
    _Alignas(64) uint32_t tail;
    sg_task* slot;
    sg_task* ring[SG_RING];
    /* Under `sg_pool.lock`: the thread is asleep (on `sg_pool.asleep`), waiting on its loop of the
       network, or on all the loops together, and woken to search. The watch reads them atomically. */
    _Alignas(64) sg_cnd wake;
    struct sg_worker* next_asleep;
    bool asleep;
    bool driving;
    bool together;
    bool notified;
    uint32_t rand;
    /* Its loop of the network: whether a thread is in a round of it (one at a time; 2: it may sleep in
       it), the rounds it has had, those the watch saw last (the clock's thread alone), and its sockets. */
    _Alignas(64) int polling;
    uint32_t rounds;
    uint32_t watched;
    int64_t sockets;
    /* Where the last task this thread ran began to wait (see `sg_me_t`); this thread's alone. */
    const char* wait_at;
    /* The tasks it has run, and how many it had when the watch looked last. */
    uint32_t ran;
    uint32_t ran_seen;
    /* How often it went to sleep, and how often it had when the watch looked last (the clock's thread alone). */
    uint32_t slept;
    uint32_t slept_seen;
#if SG_POOL_REST
    /* How long this thread has run tasks; while it runs them less the time they began, so below zero. In
       one number, for the others to read: from two they counted a time twice. */
    int64_t busy;
    /* When it last looked how long the tasks of the pool take, the time all its threads had run them by
       then, how many, and whether they were brief. */
    int64_t looked;
    int64_t busy_then;
    uint32_t ran_then;
    bool brief;
#endif
#if defined(__APPLE__)
    /* For `sg_pool_keen`: the thread, 0 until it runs; the rest is that of the clock's thread alone. */
    sg_used_of of;
    bool keen;
    uint32_t ran_looked;
    int64_t used;
#endif
    /* It is asked to give back what it holds (`sg_pool_calm`), under `sg_pool.lock`. The rest is the clock's thread's alone: the
       tasks it had run when they were last counted, and the most it ran in a second since it was last asked. */
    bool tidy;
    uint32_t ran_counted;
    uint32_t ran_most;
#if SG_BLOCKS_KEPT
    /* The blocks it keeps of each size, and how many: this thread's alone, away from what others read. */
    _Alignas(64) sg_kept_block* blocks[SG_BLOCK_SIZES + 1];
    uint8_t kept[SG_BLOCK_SIZES + 1];
#endif
} sg_worker;
/* What the threads of the pool share, in three parts, each in lines of the cache of its own (choice
   4117): with the one next to the other, how fast tasks woke each other hung on where the compiler had
   put them. */
static struct {
    /* The lock, and the threads that sleep, under it. The state is the threads that search (the
       high half) and the threads that are not asleep (the low half), in one word, so that both are
       seen at once. */
    _Alignas(128) sg_mtx lock;
    uint64_t state;
    sg_worker* asleep;
    /* The thread that gives back what it holds, one at a time: written under the lock, and read by the watch. */
    sg_worker* gives;
#if SG_POOL_REST
    /* Where the thread that rests is told of a task from outside the pool, while one does. */
    sg_nap* resting;
#endif
    /* The queue the threads share, under the lock: the task woken last from outside the pool, which
       goes first, and the others in order; how many went first in a row while others waited; and
       its length, read without the lock. */
    _Alignas(128) sg_task* newest;
    sg_task* first;
    sg_task* last;
    int64_t shared;
    int ahead;
    /* The threads, those that were started and as many as there may be: written as the pool begins. */
    _Alignas(128) sg_worker* workers;
    int threads;
    int most;
    /* What opened the loops of the network, for whom all the threads are started (`sg_pool_more`), and whether one of them does that. */
    const char* driven;
    bool filled;
} sg_pool = { .lock = SG_MTX_INIT };
#define SG_SEARCHING ((uint64_t)1 << 32)
/* A thread of the pool asleep in a round of its loop of the network (`sg_pool_park`) is counted
   awake (`sg_awake`) once the loop answers, before it wakes the tasks that waited for a socket,
   since a wait lets go of what it holds as it wakes its task, which goes on this thread's ring. */
static _Thread_local bool sg_drive_up = false;
/* This thread has asked its ring of io_uring for something the kernel was not told of yet (see
   `sg_ring_wait`): with no task left to run, the next round of its loop is not left out. */
static _Thread_local bool sg_pool_owes = false;
static inline void sg_drive_woke(bool wait, unsigned long n) {
    if (wait && n > 0 && !sg_drive_up) {
        sg_drive_up = true;
        sg_live_up();
    }
}
/* The loops of the network, once a program opens them: one round of the loop of thread `i`
   (waiting or not), and the call that wakes the thread waiting in it. */
static void (*sg_pool_poll)(int i, bool wait) = NULL;
static void (*sg_pool_kick)(int i) = NULL;
/* The loops together (`net_async.c`; NULL where the system does not have it): put so, false if they cannot be; a sleep on
   all of them, until one has something: which, or -1 where the sleep was cut short; and that one is to be told of again if
   something is left on it, which it is not by itself. */
static bool (*sg_pool_join)(void) = NULL;
static int (*sg_pool_sleep)(void) = NULL;
static void (*sg_pool_again)(int i) = NULL;
/* Whether the tasks of a program on the network are long (choice 4426), so that a thread with nothing to do sleeps on
   all the loops together, and nothing is asked of the rings of io_uring. A socket is on the loop of one thread, and what
   came for it waited while that one computed, up to a millisecond, however many others slept: a server that computed for
   half a millisecond for each question took twice the time of Go's and Tokio's for two connections on four cores. Now one of
   those takes it. But where the tasks are short a thread is through with its own before another has woken, and an echo over
   one or two connections took up to three times as long when its ends no longer met on one thread; so it is only for tasks of
   `SG_LONG_TASK` and more. */
static bool sg_pool_long = false;
/* The thread of the pool this is, whether a task it wakes goes in its slot, and whether it is in
   a round of a loop (the tasks it wakes go on its ring, and nobody is woken meanwhile). */
static _Thread_local sg_worker* sg_worker_now = NULL;
static _Thread_local bool sg_lifo_on = true;
static _Thread_local bool sg_driving_now = false;
/* How many calls of the network the task on this thread has had done without a wait since it went on,
   when its first look at the clock was, and whether it has made way for the others (`sg_at_once`). */
static _Thread_local uint32_t sg_at_once_now = 0;
static _Thread_local int64_t sg_at_once_since = 0;
static _Thread_local bool sg_made_way_now = false;
#if SG_BLOCKS_KEPT
/* A block of `units` for a thread of the pool that keeps none: the first of a run on its way, whose others it keeps, or a new one. */
SG_COLD static void* sg_block_more(sg_worker* w, uint8_t units) {
    if (__atomic_load_n(&sg_blocks_on_way.runs[units], __ATOMIC_RELAXED)) {
        sg_mtx_lock(&sg_blocks_on_way.lock);
        sg_kept_block* b = sg_blocks_on_way.runs[units];
        if (b) {
            __atomic_store_n(&sg_blocks_on_way.runs[units], b->run, __ATOMIC_RELAXED);
            sg_blocks_on_way.bytes -= (size_t)units * SG_BLOCK_UNIT * SG_BLOCK_RUN;
        }
        sg_mtx_unlock(&sg_blocks_on_way.lock);
        if (b) {
            w->blocks[units] = b->next;
            w->kept[units] = SG_BLOCK_RUN - 1;
            return b;
        }
    }
    return malloc((size_t)units * SG_BLOCK_UNIT);
}
/* A thread that keeps two runs hands one on, or back to the allocator where enough are on their way. */
SG_COLD static void sg_blocks_hand_on(sg_worker* w, uint8_t units) {
    const size_t bytes = (size_t)units * SG_BLOCK_UNIT * SG_BLOCK_RUN;
    sg_kept_block* b = w->blocks[units];
    sg_kept_block* last = b;
    for (int i = 1; i < SG_BLOCK_RUN; i++) last = last->next;
    w->blocks[units] = last->next;
    w->kept[units] -= SG_BLOCK_RUN;
    last->next = NULL;
    sg_mtx_lock(&sg_blocks_on_way.lock);
    bool room = sg_blocks_on_way.bytes + bytes <= SG_BLOCKS_MOST;
    if (room) {
        b->run = sg_blocks_on_way.runs[units];
        __atomic_store_n(&sg_blocks_on_way.runs[units], b, __ATOMIC_RELAXED);
        sg_blocks_on_way.bytes += bytes;
    }
    sg_mtx_unlock(&sg_blocks_on_way.lock);
    while (!room && b) {
        sg_kept_block* next = b->next;
        free(b);
        b = next;
    }
}
#endif
/* The block of a new task, of the size and the alignment of what it holds. */
static inline void* sg_task_block(size_t size, size_t align) {
    uint8_t units = align > 16 ? SG_BLOCK_ALIGNED : 0;
#if SG_BLOCKS_KEPT
    if (!units && size <= SG_BLOCK_UNIT * SG_BLOCK_SIZES) units = (uint8_t)((size + SG_BLOCK_UNIT - 1) / SG_BLOCK_UNIT);
    void* p;
    if (units && units != SG_BLOCK_ALIGNED) {
        sg_worker* w = sg_worker_now;
        if (!w) {
            /* As large as all of its size: a thread of the pool may end the task, and keep the block. */
            p = malloc((size_t)units * SG_BLOCK_UNIT);
        } else if (w->blocks[units]) {
            sg_kept_block* b = w->blocks[units];
            w->blocks[units] = b->next;
            w->kept[units]--;
            p = b;
        } else {
            p = sg_block_more(w, units);
        }
    } else {
        p = sg_alloc(size, align);
    }
#else
    void* p = sg_alloc(size, align);
#endif
    if (!p) abort();
    ((sg_task*)p)->block = units;
    return p;
}
static inline void sg_task_free(void* p) {
    uint8_t units = ((sg_task*)p)->block;
    if (units == SG_BLOCK_ALIGNED) {
        /* On Windows it goes back through `_aligned_free`. */
        sg_aligned_free(p);
        return;
    }
#if SG_BLOCKS_KEPT
    sg_worker* w = units ? sg_worker_now : NULL;
    if (w) {
        sg_kept_block* b = p;
        b->next = w->blocks[units];
        w->blocks[units] = b;
        if (++w->kept[units] == 2 * SG_BLOCK_RUN) sg_blocks_hand_on(w, units);
        return;
    }
#endif
    free(p);
}
static const char* sg_job_run(sg_task* job);
static SG_THREAD_MAIN(sg_worker_main, self);
static void sg_watch_wake(void);
static inline void sg_watch_slot(sg_worker* w);
/* Under the lock: the threads the pool may have, the number of cores. */
static void sg_pool_size(void) {
    if (sg_pool.workers) return;
#ifdef SG_POOL_MOST
    /* For the tests alone: a pool of one or two threads is soon busy everywhere. */
    int most = SG_POOL_MOST;
#else
    int most = sg_cores_there();
#endif
    sg_worker* all = sg_alloc((size_t)most * sizeof(sg_worker), 64);
    if (!all) abort();
    SG_KEPT(1);
    memset(all, 0, (size_t)most * sizeof(sg_worker));
    for (int i = 0; i < most; i++) {
        sg_cnd_init(&all[i].wake);
        all[i].rand = 0x9e3779b9u * (uint32_t)(i + 1);
    }
    sg_pool.workers = all;
    __atomic_store_n(&sg_pool.most, most, __ATOMIC_RELEASE);
}
static uint32_t sg_ring_len(sg_worker* w) {
    uint32_t head = __atomic_load_n(&w->head, __ATOMIC_ACQUIRE);
    return __atomic_load_n(&w->tail, __ATOMIC_SEQ_CST) - head;
}
static bool sg_worker_has(sg_worker* w) {
    return sg_ring_len(w) > 0 || __atomic_load_n(&w->slot, __ATOMIC_SEQ_CST) != NULL;
}
static bool sg_pool_idle(void) {
    return __atomic_load_n(&sg_pool.shared, __ATOMIC_RELAXED) == 0 && !(sg_worker_now && sg_worker_has(sg_worker_now));
}
/* This thread puts a task on the back of its ring, which has room. The store is in the one order of
   all such operations (`SEQ_CST`), for `sg_pool_notify`. */
static void sg_ring_put(sg_worker* w, uint32_t tail, sg_task* job) {
    __atomic_store_n(&w->ring[tail % SG_RING], job, __ATOMIC_RELAXED);
    __atomic_store_n(&w->tail, tail + 1, __ATOMIC_SEQ_CST);
}
/* The same when the ring may be full: then its first half and the task go on the shared queue. */
static void sg_ring_push(sg_worker* w, sg_task* job) {
    for (;;) {
        uint32_t head = __atomic_load_n(&w->head, __ATOMIC_ACQUIRE);
        uint32_t tail = __atomic_load_n(&w->tail, __ATOMIC_RELAXED);
        if (tail - head < SG_RING) {
            sg_ring_put(w, tail, job);
            return;
        }
        if (!__atomic_compare_exchange_n(&w->head, &head, head + SG_RING / 2, false, __ATOMIC_ACQ_REL, __ATOMIC_ACQUIRE)) continue;
        sg_task* first = NULL;
        sg_task* last = NULL;
        for (uint32_t i = 0; i <= SG_RING / 2; i++) {
            sg_task* t = i < SG_RING / 2 ? __atomic_load_n(&w->ring[(head + i) % SG_RING], __ATOMIC_RELAXED) : job;
            t->next = NULL;
            if (last) last->next = t;
            else first = t;
            last = t;
        }
        sg_mtx_lock(&sg_pool.lock);
        if (sg_pool.last) sg_pool.last->next = first;
        else sg_pool.first = first;
        sg_pool.last = last;
        __atomic_add_fetch(&sg_pool.shared, SG_RING / 2 + 1, __ATOMIC_SEQ_CST);
        sg_mtx_unlock(&sg_pool.lock);
        return;
    }
}
/* This thread takes the first task of its ring. */
static sg_task* sg_ring_pop(sg_worker* w) {
    uint32_t head = __atomic_load_n(&w->head, __ATOMIC_ACQUIRE);
    for (;;) {
        if (head == __atomic_load_n(&w->tail, __ATOMIC_RELAXED)) return NULL;
        sg_task* job = __atomic_load_n(&w->ring[head % SG_RING], __ATOMIC_RELAXED);
        if (__atomic_compare_exchange_n(&w->head, &head, head + 1, false, __ATOMIC_ACQ_REL, __ATOMIC_ACQUIRE)) return job;
    }
}
/* This thread, whose ring is empty, takes half the ring of `from` (the odd one more): the last
   it runs now, the others go on its ring. The entries are copied before they are taken; if
   anyone took from `from` meanwhile, the exchange fails and they are copied again. */
static sg_task* sg_ring_steal(sg_worker* w, sg_worker* from) {
    uint32_t tail = __atomic_load_n(&w->tail, __ATOMIC_RELAXED);
    uint32_t head = __atomic_load_n(&from->head, __ATOMIC_ACQUIRE);
    for (;;) {
        uint32_t n = __atomic_load_n(&from->tail, __ATOMIC_ACQUIRE) - head;
        if (n == 0) return NULL;
        /* `head` was read before the others took more and put more: read again. */
        if (n > SG_RING) {
            head = __atomic_load_n(&from->head, __ATOMIC_ACQUIRE);
            continue;
        }
        n -= n / 2;
        for (uint32_t i = 0; i < n; i++) {
            sg_task* t = __atomic_load_n(&from->ring[(head + i) % SG_RING], __ATOMIC_RELAXED);
            __atomic_store_n(&w->ring[(tail + i) % SG_RING], t, __ATOMIC_RELAXED);
        }
        if (__atomic_compare_exchange_n(&from->head, &head, head + n, false, __ATOMIC_ACQ_REL, __ATOMIC_ACQUIRE)) {
            sg_task* job = __atomic_load_n(&w->ring[(tail + n - 1) % SG_RING], __ATOMIC_RELAXED);
            if (n > 1) __atomic_store_n(&w->tail, tail + n - 1, __ATOMIC_RELEASE);
            return job;
        }
    }
}
/* The next task of the shared queue; this thread's share of the rest (the queue over the threads) goes on its ring as
   well, until that is half full, as a round of the loop fills it (`sg_loop_room`). The task woken last goes first
   (choice 4116), as the one in a thread's slot does, and three in a row at most. The look every 61 tasks (`oldest`) is for
   those that wait long. It takes its share where the program has the network, whose rounds keep the rings filled: with one
   task at each look those here waited on. What was ready on the loop of a thread that one task held for 20 ms is put here
   by the clock's thread, and of 400 connections about 60 had less than a quarter of the answers of the first (choice 4670).
   Without the network a ring empties by itself, and one is taken: with shares of the oldest a tree of a million tasks held
   a fifth more memory. */
static sg_task* sg_pool_take_shared(sg_worker* w, bool oldest) {
    if (__atomic_load_n(&sg_pool.shared, __ATOMIC_ACQUIRE) == 0) return NULL;
    sg_mtx_lock(&sg_pool.lock);
    sg_task* job = sg_pool.newest;
    if (job && (!sg_pool.first || (!oldest && sg_pool.ahead < SG_LIFO_MOST))) {
        sg_pool.newest = NULL;
        sg_pool.ahead = sg_pool.first ? sg_pool.ahead + 1 : 0;
    } else {
        job = sg_pool.first;
        if (job) sg_pool.first = job->next;
        sg_pool.ahead = 0;
    }
    if (job) {
        int64_t n = __atomic_load_n(&sg_pool.shared, __ATOMIC_ACQUIRE) / __atomic_load_n(&sg_pool.threads, __ATOMIC_ACQUIRE) + 1;
        int64_t room = SG_RING / 2 - (int64_t)sg_ring_len(w);
        if (oldest && !__atomic_load_n(&sg_pool_poll, __ATOMIC_ACQUIRE)) n = 1;
        if (n > room) n = room;
        uint32_t tail = __atomic_load_n(&w->tail, __ATOMIC_RELAXED);
        for (int64_t i = 1; i < n && sg_pool.first; i++) {
            sg_task* t = sg_pool.first;
            sg_pool.first = t->next;
            sg_ring_put(w, tail++, t);
            __atomic_sub_fetch(&sg_pool.shared, 1, __ATOMIC_RELEASE);
        }
        if (!sg_pool.first) sg_pool.last = NULL;
        __atomic_sub_fetch(&sg_pool.shared, 1, __ATOMIC_RELEASE);
    }
    sg_mtx_unlock(&sg_pool.lock);
    return job;
}
/* Under the lock: thread `i` of the pool starts, searching. */
#if defined(__APPLE__)
/* The threads of the pool at a look of the clock's thread, where they may be keen (`sg_spare_keen`): one that
   sleeps is, and stays so as it wakes, until it has been in one task from one look to the next. What the keen
   ones used of the processor since the last look. */
static int64_t sg_pool_keen(bool may) {
    int64_t spent = 0;
    int n = __atomic_load_n(&sg_pool.threads, __ATOMIC_ACQUIRE);
    for (int i = 0; i < n; i++) {
        sg_worker* w = &sg_pool.workers[i];
        sg_used_of of = __atomic_load_n(&w->of, __ATOMIC_ACQUIRE);
        if (!of) continue;
        uint32_t ran = __atomic_load_n(&w->ran, __ATOMIC_RELAXED);
        int64_t used = sg_used(of);
        bool keen = may && (__atomic_load_n(&w->asleep, __ATOMIC_RELAXED) || (w->keen && ran != w->ran_looked));
        if (w->keen) spent += used - w->used;
        if (keen != w->keen) sg_keen_set(of, keen);
        w->keen = keen;
        w->used = used;
        w->ran_looked = ran;
    }
    return spent;
}
#endif
#if defined(SG_MIMALLOC) && !defined(_WIN32)
void* mi_theap_get_default(void);
void _mi_theap_collect_retired(void* heap, bool force);
#define SG_POOL_ROOM() _mi_theap_collect_retired(mi_theap_get_default(), true)
#else
/* On Windows mimalloc is compiled as C++, whose names for its inner functions are others. */
#define SG_POOL_ROOM() ((void)0)
#endif
/* Thread `i`, whose place was taken under the lock (`sg_pool.threads`), is made without it: that takes as long as twenty
   tasks, and the threads that have just begun would wait for the lock meanwhile. */
static void sg_pool_start(int i, const char* at) {
    /* What the program has done until now ran on one thread, and the places of the sizes it no longer
       uses are given back for those of the pool's threads: mimalloc would keep each for a while, and a list
       that grew has left half a megabyte for every size it had. */
    if (i == 0) SG_POOL_ROOM();
    sg_thread thread;
#if defined(__APPLE__)
    bool keen = sg_tasks_crowd();
    sg_pool.workers[i].keen = keen;
    int code = keen ? sg_thread_start_keen(&thread, sg_worker_main, &sg_pool.workers[i]) : sg_thread_start(&thread, sg_worker_main, &sg_pool.workers[i], true);
#else
    int code = sg_thread_start_keen(&thread, sg_worker_main, &sg_pool.workers[i]);
#endif
    if (code != 0) sg_refused(code, "the pool of async tasks", at ? at : "");
}
/* Once the network has loops: one more of the threads that are still missing is started, or none is missing. */
static bool sg_pool_more(void) {
    sg_mtx_lock(&sg_pool.lock);
    int i = sg_pool.threads;
    bool missing = i < sg_pool.most;
    const char* at = sg_pool.driven;
    if (missing) {
        __atomic_store_n(&sg_pool.threads, i + 1, __ATOMIC_RELEASE);
        __atomic_add_fetch(&sg_pool.state, SG_SEARCHING + 1, __ATOMIC_SEQ_CST);
        sg_live_up();
    }
    sg_mtx_unlock(&sg_pool.lock);
    if (missing) sg_pool_start(i, at);
    return missing;
}
/* Work is there: one more thread searches, unless one does or none is asleep. The thread asleep
   last is woken (in its loop of the network, or on its condition), or a new one started.
   The state is only read where nobody is to be woken (choice 4114): each task put on a ring comes
   here, and written each time, as in Tokio, the word went from core to core for nothing. No wake is
   lost. The task is put, and then the state is read here; the last thread that searches stops
   (`sg_pool_park`, `sg_worker_main`) by writing the state, and then looks at the rings and the
   shared queue, as one does that goes to sleep while nobody searches; and all four are `SEQ_CST`. So
   either this thread sees that nobody searches and one sleeps, or that one sees the task. */
static void sg_pool_notify(const char* at) {
    int most = __atomic_load_n(&sg_pool.most, __ATOMIC_ACQUIRE);
    uint64_t state = __atomic_load_n(&sg_pool.state, __ATOMIC_SEQ_CST);
    if (state >= SG_SEARCHING || (uint32_t)state >= (uint32_t)most) return;
    /* It will be written: the line is taken for that at once. */
    state = __atomic_fetch_add(&sg_pool.state, 0, __ATOMIC_SEQ_CST);
    if (state >= SG_SEARCHING || (uint32_t)state >= (uint32_t)most) return;
    sg_mtx_lock(&sg_pool.lock);
    state = __atomic_load_n(&sg_pool.state, __ATOMIC_SEQ_CST);
    if (state >= SG_SEARCHING || (uint32_t)state >= (uint32_t)most) {
        sg_mtx_unlock(&sg_pool.lock);
        return;
    }
    sg_worker* w = sg_pool.asleep;
    __atomic_add_fetch(&sg_pool.state, SG_SEARCHING + 1, __ATOMIC_SEQ_CST);
    sg_live_up();
    if (w) {
        sg_pool.asleep = w->next_asleep;
        __atomic_store_n(&w->asleep, false, __ATOMIC_SEQ_CST);
        __atomic_store_n(&w->notified, true, __ATOMIC_RELEASE);
        bool driving = __atomic_load_n(&w->driving, __ATOMIC_RELAXED);
        if (!driving) sg_cnd_signal(&w->wake);
        sg_mtx_unlock(&sg_pool.lock);
        if (driving) sg_pool_kick((int)(w - sg_pool.workers));
        return;
    }
    int i = sg_pool.threads;
    if (i >= most) {
        __atomic_sub_fetch(&sg_pool.state, SG_SEARCHING + 1, __ATOMIC_SEQ_CST);
        sg_mtx_unlock(&sg_pool.lock);
        sg_live_down(NULL);
        return;
    }
    __atomic_store_n(&sg_pool.threads, i + 1, __ATOMIC_RELEASE);
    sg_mtx_unlock(&sg_pool.lock);
    sg_pool_start(i, at);
}
/* Whether any task waits for a thread: the last thread to stop searching looks once more before
   it sleeps, since a task put meanwhile woke nobody. */
static bool sg_pool_any_work(void) {
    if (__atomic_load_n(&sg_pool.shared, __ATOMIC_SEQ_CST) > 0) return true;
    int n = __atomic_load_n(&sg_pool.threads, __ATOMIC_ACQUIRE);
    for (int i = 0; i < n; i++) {
        if (sg_worker_has(&sg_pool.workers[i])) return true;
    }
    return false;
}
/* A thread with nothing in its ring looks for work in the others (from one chosen at random, as
   it may: half the threads search at most), then on the shared queue. */
static sg_task* sg_pool_steal(sg_worker* w, bool* searching) {
    if (!*searching) {
        uint64_t state = __atomic_load_n(&sg_pool.state, __ATOMIC_SEQ_CST);
        if (2 * (state >> 32) >= (uint64_t)__atomic_load_n(&sg_pool.most, __ATOMIC_ACQUIRE)) return NULL;
        __atomic_add_fetch(&sg_pool.state, SG_SEARCHING, __ATOMIC_SEQ_CST);
        *searching = true;
    }
    int n = __atomic_load_n(&sg_pool.threads, __ATOMIC_ACQUIRE);
    w->rand ^= w->rand << 13;
    w->rand ^= w->rand >> 17;
    w->rand ^= w->rand << 5;
    uint32_t start = w->rand % (uint32_t)n;
    for (int i = 0; i < n; i++) {
        sg_worker* from = &sg_pool.workers[(start + (uint32_t)i) % (uint32_t)n];
        if (from == w) continue;
        sg_task* job = sg_ring_steal(w, from);
        if (!job && __atomic_load_n(&from->slot, __ATOMIC_ACQUIRE)) job = __atomic_exchange_n(&from->slot, NULL, __ATOMIC_ACQ_REL);
        if (job) return job;
    }
    return sg_pool_take_shared(w, false);
}
/* A round of the loop of the network of thread `l` on this thread, unless another thread is in
   one: whether it was. The tasks it wakes go on this thread's ring, or from the clock's thread on
   the shared queue. */
static bool sg_pool_round(sg_worker* l, bool wait) {
    int none = 0;
    if (!__atomic_compare_exchange_n(&l->polling, &none, wait ? 2 : 1, false, __ATOMIC_ACQ_REL, __ATOMIC_RELAXED)) return false;
    /* A thread that waits on its own loop looks, once it holds the loop, whether it was woken:
       the clock's short round, which held the loop a moment ago, may have taken the wake that
       `sg_pool_notify` sent after it set the flag, and nothing else would come. Once the loop is
       held, no other round can take a wake. */
    if (wait && __atomic_load_n(&l->notified, __ATOMIC_ACQUIRE)) wait = false;
    bool was = sg_driving_now;
    sg_driving_now = true;
    sg_pool_poll((int)(l - sg_pool.workers), wait);
    /* In the tests a pause here gives more time to come to the loop while this thread is still in its round (see
       `sg_pool_wait_any`). */
    if (wait) SG_LINGER();
    sg_driving_now = was;
    __atomic_add_fetch(&l->rounds, 1, __ATOMIC_RELEASE);
    __atomic_store_n(&l->polling, 0, __ATOMIC_RELEASE);
    return true;
}
#if SG_POOL_REST
/* A thread that found nothing to run: whether the tasks of the pool are brief, so that one it was woken for
   would be over before it came. That is the time its threads ran tasks since this one last looked, over
   how many they ran. What it saw holds for a tenth of a millisecond: in less, the few short tasks at the
   end of a wave of long ones passed for all of it. Its first look says nothing: many tasks only begin
   then, and wait. */
static bool sg_pool_brief(sg_worker* w) {
    int64_t now = sg_monotonic();
    if (w->busy < 0) __atomic_store_n(&w->busy, w->busy + now, __ATOMIC_RELAXED);
    if (now - w->looked < SG_POOL_LOOK) return w->brief;
    uint32_t ran = 0;
    int64_t busy = 0;
    for (int i = 0, n = __atomic_load_n(&sg_pool.threads, __ATOMIC_ACQUIRE); i < n; i++) {
        sg_worker* of = &sg_pool.workers[i];
        int64_t its = __atomic_load_n(&of->busy, __ATOMIC_RELAXED);
        busy += its < 0 ? its + now : its;
        ran += __atomic_load_n(&of->ran, __ATOMIC_RELAXED);
    }
    w->brief = w->looked && ran != w->ran_then && busy - w->busy_then < (int64_t)(uint32_t)(ran - w->ran_then) * SG_POOL_BRIEF;
    w->looked = now;
    w->busy_then = busy;
    w->ran_then = ran;
    return w->brief;
}
/* Where the tasks are brief a thread with nothing to do rests for a moment, still counted among those
   that search, and looks once more before it goes to sleep (choice 4129). Two tasks that answer each
   other put one on the ring every fourth time, and each woke a thread that found it gone, slept, and
   was woken for the next: on a server a call of the system for one answer in four, and the tasks went
   from core to core. Go's threads rest too, whatever the tasks take. But where each computes for ten
   microseconds the others are needed at once, and waves of sixteen of them took 1.4 to 2.5 times as
   long, by how long the rest was; so there nobody rests. One rests at a time, and only while another
   runs a task: nobody else would put one on a ring. A task from outside the pool ends the rest: it
   lies where nobody may come by. Not where the program is on the network: its threads wait on their
   loops. */
__attribute__((noinline)) static sg_task* sg_pool_rest(sg_worker* w, bool* searching) {
    uint64_t state = __atomic_load_n(&sg_pool.state, __ATOMIC_RELAXED);
    if ((uint32_t)state <= state >> 32) return NULL;
    sg_nap nap;
    sg_nap_init(&nap);
    sg_nap* none = NULL;
    bool rests = __atomic_compare_exchange_n(&sg_pool.resting, &none, &nap, false, __ATOMIC_SEQ_CST, __ATOMIC_RELAXED);
    if (rests) {
        /* A task put before this thread could be told is seen here: both sides write first and
           then look, in the one order of `SEQ_CST`. */
        bool told = __atomic_load_n(&sg_pool.shared, __ATOMIC_SEQ_CST) == 0 && sg_nap_sleep(&nap, SG_POOL_REST);
        sg_nap* mine = &nap;
        /* Taken by one that is about to tell it: the place is that one's until it has. */
        if (!told && !__atomic_compare_exchange_n(&sg_pool.resting, &mine, NULL, false, __ATOMIC_SEQ_CST, __ATOMIC_RELAXED)) (void)sg_nap_sleep(&nap, -1);
    }
    sg_nap_end(&nap);
    return rests ? sg_pool_steal(w, searching) : NULL;
}
#endif
/* Thread `w` sleeps on all the loops together (`sg_pool_long`), and has a round of the one that has something: which that
   is, or its own. One whose own thread may sleep in it is left to that one. */
static sg_worker* sg_pool_wait_any(sg_worker* w) {
    if (__atomic_load_n(&w->notified, __ATOMIC_ACQUIRE)) return w;
    /* In the tests a pause here gives the clock's watch time to take the wake meant for this thread (see `sg_pool_watch`). */
    SG_LINGER();
    int i = sg_pool_sleep();
    if (i < 0) return w;
    sg_drive_woke(true, 1);
    sg_worker* l = &sg_pool.workers[i];
    while (!sg_pool_round(l, false) && __atomic_load_n(&l->polling, __ATOMIC_RELAXED) != 2) sg_pause();
    /* It was told of once. What is left on it, more than a round takes, or what came while its thread was still in a round
       of its own, would be heard of by nobody if that thread now slept here too. */
    sg_pool_again(i);
    return l;
}
/* Under the lock: what thread `w` took on loop `l` may be the wake of the thread of that loop, which sleeps on all of them
   too, and sleeps on. `w` is awake, so it goes in its place; or, woken itself, it passes the wake on. */
static void sg_pool_swap(sg_worker* w, sg_worker* l) {
    if (l == w || !l->notified || !l->driving) return;
    if (w->notified) {
        sg_pool_kick((int)(l - sg_pool.workers));
        return;
    }
    __atomic_store_n(&l->notified, false, __ATOMIC_RELEASE);
    __atomic_store_n(&l->asleep, true, __ATOMIC_SEQ_CST);
    sg_worker** p = &sg_pool.asleep;
    while (*p != w) p = &(*p)->next_asleep;
    *p = l;
    l->next_asleep = w->next_asleep;
    __atomic_store_n(&w->asleep, false, __ATOMIC_SEQ_CST);
    __atomic_store_n(&w->notified, true, __ATOMIC_RELEASE);
}
/* What a busy time leaves behind goes back to the system (choice 4615). The allocator gives an empty page back some seconds after it
   was let go of, but only as it is asked for more, and the pages a thread has of each size are that thread's own to give: a server
   that 10,000 connections had left held 134 MB for as long as few or none came, and 4 MB once each thread had given back its own. So
   the clock's thread counts what each thread of the pool runs in a second (`sg_pool_calm`), and one that ran less than an eighth of
   the most since it was last asked, or none, gives back what it holds before it sleeps next. They do so one at a time, since the
   allocator passes over what a second one gives meanwhile, and one that is done wakes the next that sleeps. A hundred megabytes take
   a thread ten milliseconds and more: it is awake for them, as in a long task, so the watch looks at its loop. In a debug build nothing
   is given back, since the memory is the C library's. */
#if defined(SG_MIMALLOC) && defined(__linux__)
void sg_give_back(void);
#elif defined(SG_MIMALLOC)
void mi_collect(bool force);
#define sg_give_back() mi_collect(true)
#else
#define sg_give_back() ((void)0)
#endif
/* Under the lock: a thread that was asked and sleeps is woken for it, unless one gives back what it holds now. */
static void sg_tidy_next(void) {
    for (int i = 0; i < sg_pool.threads && !sg_pool.gives; i++) {
        sg_worker* w = &sg_pool.workers[i];
        if (!w->tidy || !w->asleep || w->notified) continue;
        if (w->driving) sg_pool_kick(i);
        else sg_cnd_signal(&w->wake);
        return;
    }
}
/* Under the lock: thread `w`, on all the loops together, took what was to wake the thread of loop `l` for that. */
static bool sg_tidy_other(sg_worker* w, sg_worker* l) {
    if (l == w || !l->tidy || !l->asleep || l->notified) return false;
    sg_pool_kick((int)(l - sg_pool.workers));
    return true;
}
/* A thread with nothing to do waits on its loop of the network, or on all of them together, or sleeps on
   its condition in a program without one, until it is woken to search or a loop wakes tasks for it. It says
   whether it searches. */
static bool sg_pool_park(sg_worker* w, bool searching) {
    __atomic_store_n(&w->slept, w->slept + 1, __ATOMIC_RELAXED);
    sg_mtx_lock(&sg_pool.lock);
    uint64_t before = __atomic_fetch_sub(&sg_pool.state, (searching ? SG_SEARCHING : 0) + 1, __ATOMIC_SEQ_CST);
    __atomic_store_n(&w->asleep, true, __ATOMIC_RELAXED);
    __atomic_store_n(&w->notified, false, __ATOMIC_RELEASE);
    w->next_asleep = sg_pool.asleep;
    sg_pool.asleep = w;
    sg_mtx_unlock(&sg_pool.lock);
    /* A last look where no thread searches now, whether this one did or not (choice 4118). One that
       did not, as enough others did when it had nothing left, was still counted awake when they
       stopped: a task put since then found every thread awake and nobody searching, and woke none. */
    if (before >> 32 == (searching ? 1 : 0) && sg_pool_any_work()) sg_pool_notify(NULL);
    /* Counted asleep only after that look: a task put while this thread searched woke nobody,
       and the thread that put it may be asleep by now. */
    sg_live_idle();
    /* It passed on to another thread what was to wake that one (`sg_tidy_other`): it sleeps on its own loop, where it takes nobody
       else's wake (`sg_pool_watch` has them sleep together again). */
    bool alone = false;
    sg_mtx_lock(&sg_pool.lock);
    for (;;) {
        if (w->notified) {
            sg_mtx_unlock(&sg_pool.lock);
            /* Without the lock: another thread may be opening the loops. One it does not see yet is asked to be watched
               by that thread, after they are open (`sg_watch_start`). */
            if (__atomic_load_n(&sg_pool_poll, __ATOMIC_ACQUIRE)) sg_watch_wake();
            return true;
        }
        if (__atomic_load_n(&sg_pool_poll, __ATOMIC_ACQUIRE)) {
            /* Asked to give back what it holds, and the only one to do so now, it looks at its loop and does not sleep. */
            bool tidy = w->tidy && !sg_pool.gives;
            /* What it asked its ring for is given to the kernel in a round of its own loop alone. */
            bool together = __atomic_load_n(&sg_pool_long, __ATOMIC_ACQUIRE) && !sg_pool_owes && !alone && !tidy;
            sg_worker* l = w;
            __atomic_store_n(&w->together, together, __ATOMIC_RELAXED);
            __atomic_store_n(&w->driving, true, __ATOMIC_RELEASE);
            sg_mtx_unlock(&sg_pool.lock);
            /* In the tests a pause here gives the clock's watch time to be in a round of this
               loop when the thread is woken (see `sg_pool_round`). */
            SG_LINGER();
            /* The clock's thread may be in a short round of this loop (it read the thread awake
               before it slept): it is soon done. */
            if (together) l = sg_pool_wait_any(w);
            else {
                /* A round that does not wait is made by one that is counted awake: the waits it ends let go of what they hold. */
                if (tidy) {
                    sg_drive_up = true;
                    sg_live_up();
                }
                while (!sg_pool_round(w, !tidy)) sg_pause();
            }
            bool up = sg_drive_up;
            sg_drive_up = false;
            sg_mtx_lock(&sg_pool.lock);
            __atomic_store_n(&w->driving, false, __ATOMIC_RELAXED);
            __atomic_store_n(&w->together, false, __ATOMIC_RELAXED);
            sg_pool_swap(w, l);
            if (sg_tidy_other(w, l)) alone = true;
            bool has = sg_worker_has(w);
            if (w->notified || (!has && (!w->tidy || sg_pool.gives))) {
                /* Counted by whoever told it, or asleep again: the count the answer of the loop
                   gave is let go. */
                if (up) sg_live_idle();
                continue;
            }
            /* The loop woke tasks for this thread, or it was asked to give back what it holds: it is awake again, not searching. */
            for (sg_worker** p = &sg_pool.asleep; *p; p = &(*p)->next_asleep) {
                if (*p == w) {
                    *p = w->next_asleep;
                    break;
                }
            }
            __atomic_store_n(&w->asleep, false, __ATOMIC_SEQ_CST);
            __atomic_add_fetch(&sg_pool.state, 1, __ATOMIC_SEQ_CST);
            if (!up) sg_live_up();
            if (!has) {
                w->tidy = false;
                __atomic_store_n(&sg_pool.gives, w, __ATOMIC_RELAXED);
            }
            sg_mtx_unlock(&sg_pool.lock);
            sg_watch_wake();
            if (!has) {
                sg_give_back();
                sg_mtx_lock(&sg_pool.lock);
                __atomic_store_n(&sg_pool.gives, NULL, __ATOMIC_RELAXED);
                sg_tidy_next();
                sg_mtx_unlock(&sg_pool.lock);
            }
            if (sg_ring_len(w) > SG_SHARE_AT) sg_pool_notify(NULL);
            return false;
        }
        sg_cnd_wait(&w->wake, &sg_pool.lock);
    }
}
/* The next task of this thread: its slot, its ring, the shared queue; the shared queue first
   every 61 tasks. */
static sg_task* sg_pool_next(sg_worker* w, uint32_t tick) {
    sg_task* job = NULL;
    if (tick % SG_POOL_EVERY == 0) job = sg_pool_take_shared(w, true);
    if (!job && __atomic_load_n(&w->slot, __ATOMIC_ACQUIRE)) job = __atomic_exchange_n(&w->slot, NULL, __ATOMIC_ACQ_REL);
    if (!job) job = sg_ring_pop(w);
    if (!job) job = sg_pool_take_shared(w, false);
    return job;
}
#if SG_TURNS
/* The tasks called without `await` that start a program before they first wait do so two at a time (`await
   System.startInTurnAsync()`, choices 4416 and 4547); a task that has waited before goes on and asks nothing.
   A task in its first run leaves its thread (`sg_turn_in_turn`): with a turn free it goes on the ring of that
   thread, and a thread is woken for it, so that the one that calls such tasks goes on calling while others
   start the programs; it holds the turn until its next run ends (`sg_job_run`: it waits, has ended, or a panic
   under a group ended it). With none free it waits here, and the thread on which one gets through takes the
   next. The turn is the task's, not the thread's: a task that is run in place by the one that waits for it
   (`sg_take_back`) has its own. Each thread that starts
   programs holds pages of the allocator for every size it asks for, and with one more thread for each program
   started a program held half as much again; two are as quick as one for each processor, since the system starts
   the programs of one process nearly one after the other. One may be held up (a named pipe that nobody has opened
   yet): if none has got through for a look of the watch (`sg_pool_watch`), one more goes on. */
#define SG_TURNS_MOST 2
/* What a task is to the turns: nothing once its first run is over, in its first run, leaving its thread to
   wait for a turn, or with a turn. */
enum { SG_TURN_NONE, SG_TURN_FIRST, SG_TURN_WAITS, SG_TURN_HELD };
static struct {
    sg_mtx lock;
    sg_task* first;
    sg_task* last;
    /* Those that go on now, and how often one has got through: ever, and at the last look of the watch. */
    int going;
    uint32_t through, seen;
} sg_turns = { .lock = SG_MTX_INIT };
/* Under the lock: the one that has waited longest, if any waits. */
static sg_task* sg_turns_take(void) {
    sg_task* job = sg_turns.first;
    if (job) sg_turns.first = job->next;
    return job;
}
/* The task has left its thread (`sg_pool_queue`): whether a turn is free; if not it waits in the line, and
   belongs to whoever takes it. Either way the turn is its own when it runs next. */
static bool sg_turn_goes(sg_task* job) {
    job->turn = SG_TURN_HELD;
    sg_mtx_lock(&sg_turns.lock);
    bool goes = sg_turns.going < SG_TURNS_MOST;
    if (goes) {
        sg_turns.going++;
    } else {
        job->next = NULL;
        if (sg_turns.first) sg_turns.last->next = job;
        else sg_turns.first = job;
        sg_turns.last = job;
    }
    sg_mtx_unlock(&sg_turns.lock);
    if (!goes) sg_watch_wake();
    return goes;
}
static void sg_pool_put(sg_task* job);
/* One is through, on this thread: it takes the next on its ring (the shared queue has it from outside the
   pool), or the watch has another thread take it. */
static void sg_turn_through(void) {
    sg_mtx_lock(&sg_turns.lock);
    sg_turns.through++;
    sg_task* next = sg_turns.going > SG_TURNS_MOST ? NULL : sg_turns_take();
    if (!next) sg_turns.going--;
    sg_mtx_unlock(&sg_turns.lock);
    if (!next) return;
    sg_worker* w = sg_worker_now;
    if (!w) {
        sg_pool_put(next);
        return;
    }
    sg_ring_push(w, next);
    sg_watch_slot(w);
}
/* A run of the task is over, and it is still this thread's: its first is behind it, and a turn it held is
   another's. One that leaves its thread to wait for a turn keeps its place (`sg_pool_queue`). */
static void sg_turn_ran(sg_task* job) {
    int turn = job->turn;
    if (turn == SG_TURN_WAITS) return;
    job->turn = SG_TURN_NONE;
    if (turn == SG_TURN_HELD) sg_turn_through();
}
/* A look of the watch: whether any waits. */
static bool sg_turns_watch(void) {
    sg_mtx_lock(&sg_turns.lock);
    bool waits = sg_turns.first != NULL;
    sg_task* next = waits && sg_turns.through == sg_turns.seen ? sg_turns_take() : NULL;
    if (next) sg_turns.going++;
    sg_turns.seen = sg_turns.through;
    sg_mtx_unlock(&sg_turns.lock);
    if (next) sg_pool_put(next);
    return waits;
}
#ifdef SG_TURNS_HELD
/* Whether a turn to start a program is still held, or a task still waits for one, when the program ends: no
   way out of a task leaves one (`sg_turn_ran`), and one turn that was kept shows in nothing a program writes,
   which goes on with the other. A test builds with `SG_TURNS_HELD` to be told (`compiled_with`); no
   other build has this. Looked at for a tenth of a second: a thread may still stand between the end of a
   task and the turn it gives up. */
static bool sg_turns_left(void) {
    int going = 0;
    bool waits = false;
    for (int looks = 0; looks < 500; looks++) {
        sg_mtx_lock(&sg_turns.lock);
        going = sg_turns.going;
        waits = sg_turns.first != NULL;
        sg_mtx_unlock(&sg_turns.lock);
        if (!going && !waits) return false;
#if defined(_WIN32)
        Sleep(1);
#else
        struct timespec t = { 0, 200000 };
        nanosleep(&t, NULL);
#endif
    }
    sg_out_flush();
    fprintf(stderr, "turns: the program ended with %d of the turns to start a program still held%s\n", going, waits ? ", and a task that waits for one" : "");
    return true;
}
#endif
#endif
/* Runs a task, and after it the tasks it woke into the slot, three in a row at most. */
static void sg_pool_run(sg_worker* w, sg_task* job) {
    for (int polls = 0;;) {
        __atomic_store_n(&job->state, SG_RUNNING, __ATOMIC_SEQ_CST);
        __atomic_store_n(&w->ran, w->ran + 1, __ATOMIC_RELAXED);
        const char* waits = sg_job_run(job);
        if (waits) w->wait_at = waits;
        job = __atomic_load_n(&w->slot, __ATOMIC_ACQUIRE) ? __atomic_exchange_n(&w->slot, NULL, __ATOMIC_ACQ_REL) : NULL;
        if (!job) break;
        if (++polls == SG_LIFO_MOST) sg_lifo_on = false;
    }
    sg_lifo_on = true;
}
/* A thread of the pool, started to search. */
static SG_THREAD_MAIN(sg_worker_main, self) {
    sg_worker* w = self;
    sg_worker_now = w;
    sg_me_join(0, 1);
    sg_me.also = &w->wait_at;
#if defined(__APPLE__)
    sg_used_of of;
    sg_used_begin(&of);
    __atomic_store_n(&w->of, of, __ATOMIC_RELEASE);
#endif
    /* The thread that opened the loops starts one, and that one all the others, before anything else (choice 4594): so a
       server accepts and answers while they are still to come. A socket may go on the loop of a thread that is not there
       yet, whose first round finds what came for it. */
    if (__atomic_load_n(&sg_pool_poll, __ATOMIC_ACQUIRE) && !__atomic_exchange_n(&sg_pool.filled, true, __ATOMIC_ACQ_REL)) {
        while (sg_pool_more()) {}
    }
    bool searching = true;
    int skip = 0;
    for (uint32_t tick = 1;; tick++) {
        /* After a task that made way, the look at the shared queue and the sockets of every 61 tasks. */
        if (sg_made_way_now) {
            sg_made_way_now = false;
            tick += SG_POOL_EVERY - tick % SG_POOL_EVERY;
        }
        sg_task* job = sg_pool_next(w, tick);
        /* Its own sockets before another thread's tasks, which run better where they are; after a
           look that found nothing, the next SG_LOOK_SKIP are left out, the call wasted. */
        if (!job && __atomic_load_n(&sg_pool_poll, __ATOMIC_ACQUIRE)) {
            if (skip > 0 && !sg_pool_owes) {
                skip--;
            } else if (sg_pool_round(w, false)) {
                job = sg_pool_next(w, 1);
                if (!job) skip = SG_LOOK_SKIP;
            }
        }
        if (!job) job = sg_pool_steal(w, &searching);
#if SG_POOL_REST
        if (!job && !__atomic_load_n(&sg_pool_poll, __ATOMIC_RELAXED) && sg_pool_brief(w) && searching) job = sg_pool_rest(w, &searching);
#endif
        if (!job) {
            searching = sg_pool_park(w, searching);
            continue;
        }
#if SG_POOL_REST
        if (w->busy >= 0 && !__atomic_load_n(&sg_pool_poll, __ATOMIC_RELAXED)) __atomic_store_n(&w->busy, w->busy - sg_monotonic(), __ATOMIC_RELAXED);
#endif
        /* The last thread to stop searching wakes the next if work is left anywhere. Tokio wakes
           it whatever is left: a task woken from a thread of input and output then woke a
           second thread for nothing each time, half as many calls of `futex` again. */
        bool wake = false;
        if (searching) {
            searching = false;
            wake = __atomic_fetch_sub(&sg_pool.state, SG_SEARCHING, __ATOMIC_SEQ_CST) >> 32 == 1 && sg_pool_any_work();
        }
        /* Nobody waits on this thread's loop while it runs the task, which may be long: it looks
           every 61 tasks, and the clock's thread looks when it does not (`sg_pool_watch`). */
        if (tick % SG_POOL_EVERY == 0 && __atomic_load_n(&sg_pool_poll, __ATOMIC_ACQUIRE) && sg_pool_round(w, false) && sg_ring_len(w) > SG_SHARE_AT) wake = true;
        if (wake) sg_pool_notify(job->at);
        sg_pool_run(w, job);
    }
    return SG_THREAD_END;
}
/* A task can run: on this thread's slot (the one there before goes on its ring) or ring, or on
   the shared queue from outside the pool. Nothing of a task is read once it is there: another
   thread may take it, run it to its end and free it. */
static void sg_pool_put(sg_task* job) {
    sg_worker* w = sg_worker_now;
    if (w) {
        if (!sg_driving_now) {
            if (sg_lifo_on) {
                job = __atomic_exchange_n(&w->slot, job, __ATOMIC_SEQ_CST);
                if (!job) {
                    sg_watch_slot(w);
                    return;
                }
            }
            const char* at = job->at;
            sg_ring_push(w, job);
            sg_pool_notify(at);
        } else {
            sg_ring_push(w, job);
        }
        return;
    }
    const char* at = job->at;
    sg_mtx_lock(&sg_pool.lock);
    sg_pool_size();
    sg_task* before = sg_pool.newest;
    sg_pool.newest = job;
    if (before) {
        before->next = NULL;
        if (sg_pool.last) sg_pool.last->next = before;
        else sg_pool.first = before;
        sg_pool.last = before;
    }
    __atomic_add_fetch(&sg_pool.shared, 1, __ATOMIC_SEQ_CST);
    sg_mtx_unlock(&sg_pool.lock);
#if SG_POOL_REST
    sg_nap* nap = __atomic_load_n(&sg_pool.resting, __ATOMIC_SEQ_CST);
    if (nap && (nap = __atomic_exchange_n(&sg_pool.resting, NULL, __ATOMIC_SEQ_CST))) {
        sg_nap_tell(nap);
        return;
    }
#endif
    sg_pool_notify(at);
}
/* The threads the pool has, a loop of the network for each (see `NET_ASYNC_RUNTIME`). */
static int sg_pool_count(void) {
    sg_mtx_lock(&sg_pool.lock);
    sg_pool_size();
    int most = sg_pool.most;
    sg_mtx_unlock(&sg_pool.lock);
    return most;
}
/* The loops of the network are open (`poll` and `kick`): every thread of the pool starts (`sg_pool_more`), since a
   socket may go on the loop of any, and those asleep on their condition go to wait on their loop. */
static void sg_pool_drive(void (*poll)(int i, bool wait), void (*kick)(int i), const char* at) {
    sg_mtx_lock(&sg_pool.lock);
    sg_pool_size();
    __atomic_store_n(&sg_pool_kick, kick, __ATOMIC_RELEASE);
    __atomic_store_n(&sg_pool_poll, poll, __ATOMIC_SEQ_CST);
    for (sg_worker* w = sg_pool.asleep; w; w = w->next_asleep) sg_cnd_signal(&w->wake);
    sg_pool.driven = at;
    sg_mtx_unlock(&sg_pool.lock);
    (void)sg_pool_more();
}
/* The socket that goes on a loop now goes on that of the thread with the fewest, this thread's
   when it has no more than the others (1710); the count is its owner's until it is closed. */
static int sg_pool_place(void) {
    int n = __atomic_load_n(&sg_pool.most, __ATOMIC_ACQUIRE);
    int start = sg_worker_now ? (int)(sg_worker_now - sg_pool.workers) : 0;
    int best = start;
    int64_t fewest = INT64_MAX;
    for (int k = 0; k < n; k++) {
        int i = (start + k) % n;
        int64_t c = __atomic_load_n(&sg_pool.workers[i].sockets, __ATOMIC_RELAXED);
        if (c < fewest) {
            fewest = c;
            best = i;
        }
    }
    __atomic_add_fetch(&sg_pool.workers[best].sockets, 1, __ATOMIC_RELAXED);
    return best;
}
static void sg_pool_unplace(int i) { __atomic_sub_fetch(&sg_pool.workers[i].sockets, 1, __ATOMIC_RELAXED); }
/* A look of the watch at how long the tasks of a program on the network take (`sg_pool_long`): `running` threads are in one
   now, and `begun` were begun since the last look. The time in them, less what as many of `SG_LONG_TASK` take, is added up,
   never below nothing: with `SG_LONG_SURE` of it the tasks are long, until none is left. So a thread found by chance in a
   short task does not count, and no task pays for a look at the clock. */
static void sg_pool_lengths(int running, uint32_t begun) {
    static int64_t over = 0;
    over += (int64_t)running * SG_LONG_LOOK - (int64_t)begun * SG_LONG_TASK;
    if (over > 2 * (int64_t)SG_LONG_SURE) over = 2 * (int64_t)SG_LONG_SURE;
    if (over < 0) over = 0;
    bool was = sg_pool_long;
    bool is = over >= (was ? 1 : SG_LONG_SURE);
    if (is == was) return;
    /* Tried once: where they cannot be put together each thread goes on with its own. */
    if (is && !sg_pool_join()) sg_pool_join = NULL;
    else __atomic_store_n(&sg_pool_long, is, __ATOMIC_RELEASE);
}
/* The watch, on the clock's thread (1711, 4091, 4426): a thread that has begun no task since the watch
   looked last, or on the network has not slept since, and holds others in its slot or its ring, has one
   more thread woken to take them; and the loop of one that is awake and has had no round since is looked at without waiting, and
   the tasks it wakes go on the shared queue, for another thread. Whether any thread was awake, or
   in a program without the network whether any held a task that waits: the clock's thread looks
   again soon if so, later and later if not. It also counts the sockets on the loops, for `sg_pool_calm`: how many there are, and the most
   there were at a look since the threads last gave back for them. */
static int64_t sg_sockets_now = 0, sg_sockets_most = 0;
static bool sg_pool_watch(void) {
    bool driven = __atomic_load_n(&sg_pool_poll, __ATOMIC_SEQ_CST) != NULL;
    int n = __atomic_load_n(&sg_pool.threads, __ATOMIC_ACQUIRE);
#if SG_TURNS
    bool awake = sg_turns_watch();
#else
    bool awake = false;
#endif
    int running = 0, asleep = 0, together = 0;
    uint32_t begun = 0;
    int64_t sockets = 0;
    for (int i = 0; i < n; i++) {
        sg_worker* w = &sg_pool.workers[i];
        uint32_t ran = __atomic_load_n(&w->ran, __ATOMIC_RELAXED), ran_seen = __atomic_load_n(&w->ran_seen, __ATOMIC_RELAXED);
        uint32_t slept = __atomic_load_n(&w->slept, __ATOMIC_RELAXED);
        if (sg_worker_has(w)) {
            awake = true;
            if (ran == ran_seen || (driven && slept == w->slept_seen)) sg_pool_notify(NULL);
        }
        __atomic_store_n(&w->ran_seen, ran, __ATOMIC_RELAXED);
        w->slept_seen = slept;
        if (!driven) continue;
        sockets += __atomic_load_n(&w->sockets, __ATOMIC_RELAXED);
        begun += ran - ran_seen;
        uint32_t rounds = __atomic_load_n(&w->rounds, __ATOMIC_ACQUIRE);
        if (!__atomic_load_n(&w->asleep, __ATOMIC_SEQ_CST)) {
            awake = true;
            /* One that gives back what it holds is in no task, and nobody else looks at its loop. */
            bool gives = __atomic_load_n(&sg_pool.gives, __ATOMIC_RELAXED) == w;
            if (__atomic_load_n(&w->polling, __ATOMIC_RELAXED) == 0 && !gives) running++;
            /* It may have gone to sleep on all the loops meanwhile, and been woken: this round may have taken that wake,
               which is given again. */
            if ((rounds == w->watched || gives) && sg_pool_round(w, false) && __atomic_load_n(&w->together, __ATOMIC_ACQUIRE) && __atomic_load_n(&w->notified, __ATOMIC_ACQUIRE)) sg_pool_kick(i);
        } else {
            asleep++;
            if (__atomic_load_n(&w->together, __ATOMIC_RELAXED)) together++;
        }
        w->watched = __atomic_load_n(&w->rounds, __ATOMIC_ACQUIRE);
    }
    sg_sockets_now = sockets;
    if (sockets > sg_sockets_most) sg_sockets_most = sockets;
    if (driven && sg_pool_join) {
        sg_pool_lengths(running, begun);
        /* All that sleep do so on their own loops: one is woken, and goes to sleep on all of them. */
        if (sg_pool_long && asleep > 0 && together == 0) sg_pool_notify(NULL);
    }
    return awake;
}
/* Whatever an async task waited for is there: it runs again, now if it is waiting, or once
   more after the round it is in. */
static void sg_wake(sg_task* job) {
    int state = __atomic_load_n(&job->state, __ATOMIC_SEQ_CST);
    for (;;) {
        int next;
        if (state == SG_IDLE) next = SG_QUEUED;
        else if (state == SG_RUNNING) next = SG_WOKEN;
        else return;
        if (__atomic_compare_exchange_n(&job->state, &state, next, false, __ATOMIC_SEQ_CST, __ATOMIC_SEQ_CST)) {
            if (next == SG_QUEUED) sg_pool_put(job);
            return;
        }
    }
}
#if SG_UNWIND
/* What an async task that panicked still held of other tasks, in its frame (choice 2633): each is
   let go, then waited for the async way, by `done`, which says whether it has ended and been
   dropped, and has the task woken when it ends if not. */
typedef struct sg_left {
    struct sg_left* next;
    void* place;
    bool (*done)(void* place);
} sg_left;
/* Put on the list of the async task running now as its frame is unwound; that is not the task
   of a thread, whose frames drop what they hold where they are. */
static void sg_left_put(void* place, void (*cut)(void* place), bool (*done)(void* place)) {
    cut(place);
    sg_left* l = (malloc)(sizeof *l);
    if (!l) abort();
    l->place = place;
    l->done = done;
    l->next = sg_job_now->left;
    sg_job_now->left = l;
}
/* The machine of an async task that panicked while it held tasks: it ends once they all have. */
static bool sg_left_poll(sg_task* job) {
    while (job->left) {
        sg_left* l = job->left;
        if (!l->done(l->place)) return false;
        job->left = l->next;
        (free)(l);
    }
    return true;
}
/* The bound of an async task (see `sg_bound`): a panic under a group ends the machine here. */
__attribute__((noinline)) static bool sg_bounded_poll(sg_task* job) {
    sg_bound b;
    b.outer = sg_bound_now;
    b.task = job;
#if defined(_WIN32)
    bool ended = false, caught = false;
    sg_bound_now = &b;
    __try {
        ended = job->poll(job);
    } __except (GetExceptionCode() == SG_PANIC_CODE ? EXCEPTION_EXECUTE_HANDLER : EXCEPTION_CONTINUE_SEARCH) {
        caught = true;
    }
    sg_bound_now = b.outer;
    if (!caught) return ended;
    sg_panic_now = 0;
    job->panicked = true;
#else
    b.cfa = __builtin_frame_address(0);
    if (!_setjmp(b.at)) {
        sg_bound_now = &b;
        bool ended = job->poll(job);
        sg_bound_now = b.outer;
        return ended;
    }
    sg_bound_now = b.outer;
    sg_panic_now = 0;
    job->panicked = true;
#endif
    job->poll = sg_left_poll;
    return sg_left_poll(job);
}
/* A task taken from whoever waited for it (`wait`, `await`) that panicked: freed, and the panic
   goes on where it was waited for. */
SG_COLD static _Noreturn void sg_took_panicked(sg_task* t) {
    sg_task_free(t);
    sg_repanic();
}
#define SG_TOOK(t) do { if (__builtin_expect((t)->panicked, 0)) sg_took_panicked(t); } while (0)
#else
#define SG_TOOK(t) ((void)0)
#endif
/* `await System.yieldAsync()` (choice 3465): the machine says it waits, and the task goes on the
   back of its thread's ring, not in the slot, so that a thread with nothing to do takes it while
   this one goes on with what started it, as `go` does in Go. */
typedef struct {
    bool gone;
} sg_turn;
static _Thread_local bool sg_turn_now = false;
static inline void sg_turn_start(sg_turn* y) { y->gone = false; }
static inline bool sg_turn_ready(sg_turn* y) {
    if (y->gone) return true;
    y->gone = true;
    sg_turn_now = true;
    return false;
}
/* Whether the task makes way for the others of its thread before one more call of the network (choice 4705).
   Bytes can come as fast as they are read, and a task that never waits for them keeps its thread for as long
   as they do: whoever had that thread waited for the end of somebody's upload. Once its calls have been done
   without a wait for `SG_AT_ONCE_MOST` nanoseconds it goes behind them, as one that yields does. Only every
   fourth call asks for the time: a task that makes a call or two and waits pays nothing. Some keep their
   thread for `times` as long (`sg_net_times`). */
#ifndef SG_AT_ONCE_MOST
#define SG_AT_ONCE_MOST 100000
#endif
#ifndef SG_AT_ONCE_EVERY
#define SG_AT_ONCE_EVERY 4
#endif
static bool sg_at_once(int times) {
    if (++sg_at_once_now % SG_AT_ONCE_EVERY != 0) return false;
    int64_t now = sg_monotonic();
    if (sg_at_once_now == SG_AT_ONCE_EVERY) sg_at_once_since = now;
    if (now - sg_at_once_since < (int64_t)times * SG_AT_ONCE_MOST) return false;
    sg_made_way_now = true;
    return true;
}
#if SG_TURNS
/* `await System.startInTurnAsync()` (choices 4416 and 4547): a task in its first run leaves its thread, as one
   that yields does, and goes on with a turn of `sg_turns` or waits for one (`sg_pool_queue`); one that has a
   turn, or has waited before, goes on. */
static inline void sg_turn_in_turn(sg_turn* y) {
    sg_task* job = sg_job_now;
    y->gone = job->turn != SG_TURN_FIRST;
    if (!y->gone) job->turn = SG_TURN_WAITS;
}
#endif
static void sg_pool_queue(sg_task* job) {
#if SG_TURNS
    if (job->turn == SG_TURN_WAITS && !sg_turn_goes(job)) return;
#endif
    sg_worker* w = sg_worker_now;
    if (w && !sg_driving_now) {
        const char* at = job->at;
        /* One that made way goes on here where nobody waits, and no thread is woken to take it; not one in
           its first run, beside which the task that started it goes on. */
        bool alone = sg_made_way_now && !sg_job_now && sg_pool_idle();
        sg_ring_push(w, job);
        if (!alone) sg_pool_notify(at);
        return;
    }
    if (w) {
        sg_ring_push(w, job);
        return;
    }
    sg_pool_put(job);
}
/* Runs the machine of an async task until it ends or has to wait: where it waits (NULL once it
   ended, or for a wait with no place), read while the task is still this thread's. */
static const char* sg_job_run(sg_task* job) {
    sg_task* outer_job = sg_job_now;
    sg_task* outer_task = sg_task_now;
    /* Of the task that starts this one: a call it has begun may be waiting for its turn (`sg_wait_turn`). */
    bool outer_turn = sg_turn_now;
    for (;;) {
        sg_job_now = job;
        sg_task_now = job;
        sg_at_once_now = 0;
        sg_turn_now = false;
#if SG_UNWIND
        /* It may be given to a group while it runs: asked when it panics (`sg_isolates`). */
        bool ended = sg_bounded_poll(job);
#else
        bool ended = job->poll(job);
#endif
        sg_job_now = outer_job;
        sg_task_now = outer_task;
        bool yields = sg_turn_now;
        sg_turn_now = outer_turn;
#if SG_TURNS
        if (__builtin_expect(job->turn != SG_TURN_NONE, 0)) sg_turn_ran(job);
#endif
        if (ended) {
#if SG_CLOSING
            if (job->closing) sg_closing_left(job);
#endif
            if (job->frames) sg_iframes_free(job);
            __atomic_store_n(&job->state, SG_FINISHED, __ATOMIC_SEQ_CST);
            sg_task_ended(job);
            return NULL;
        }
        const char* at = job->wait_at;
        /* Nothing else wakes a task that yields; one woken meanwhile (a cut) runs once queued. */
        if (__builtin_expect(yields, 0)) {
            __atomic_store_n(&job->state, SG_QUEUED, __ATOMIC_SEQ_CST);
            sg_pool_queue(job);
            return at;
        }
        int running = SG_RUNNING;
        if (__atomic_compare_exchange_n(&job->state, &running, SG_IDLE, false, __ATOMIC_SEQ_CST, __ATOMIC_SEQ_CST)) return at;
        __atomic_store_n(&job->state, SG_RUNNING, __ATOMIC_SEQ_CST);
    }
}
/* Runs an async task on the thread of the code that waits for it, until it ends or first has to
   wait. A `dispose` that a panic runs as it unwinds this thread may wait for a task, as the pool
   of a `DbSource` does. The task does not unwind: where it waits, its frame is not dropped
   (`a_unwind_...`), and a panic of its own is its own. */
static void sg_job_run_here(sg_task* job) {
    __atomic_store_n(&job->state, SG_RUNNING, __ATOMIC_SEQ_CST);
#if SG_UNWIND
    int unwinds = sg_panic_now;
    sg_panic_now = 0;
#endif
    const char* waits = sg_job_run(job);
#if SG_UNWIND
    sg_panic_now = unwinds;
#endif
    if (waits) sg_me.at = waits;
}
/* An async function called without `await` (choice 4547): its task goes in this thread's slot (on
   the shared queue from outside the pool) and the caller goes on, as after `go` in Go. Whoever
   takes it first runs it: this thread once the caller waits, the caller itself where it waits for
   the task (`sg_take_back`), or a thread with nothing to do; so nothing of the task is read here
   once it is put. Where the code waits for it in the same expression (`site->here`: `f(x).wait()`,
   the entry of the program) it runs on this thread now, until it first has to wait. */
static void sg_job_start(sg_task* job, bool (*poll)(sg_task*), const sg_site* site) {
    job->name = site->name;
    job->at = site->at;
    job->poll = poll;
    job->kind = SG_ASYNC;
    job->cut = 0;
    job->holds_in = false;
#if SG_LOG_FEEDS
    job->quiet = sg_task_now && sg_task_now->quiet;
#endif
#if SG_UNWIND
    sg_task_under(job, site->grouped);
    if (site->alone) sg_task_alone(job);
#endif
    job->waiter = NULL;
    job->closing = NULL;
    job->next = NULL;
    job->wait_at = NULL;
    job->frames = NULL;
#if SG_TURNS
    job->turn = SG_TURN_FIRST;
#endif
    if (site->here) {
        sg_job_run_here(job);
        return;
    }
    job->state = SG_QUEUED;
    sg_pool_put(job);
}
/* `await t` and `t.wait()` of a task that this thread put in its slot and that no other has taken:
   it runs here, as it does when it is awaited where it is called, and the thread does not sleep
   for a task that it alone would run. */
static bool sg_take_back(sg_task* t) {
    sg_worker* w = sg_worker_now;
    if (!w || __atomic_load_n(&w->slot, __ATOMIC_RELAXED) != t) return false;
    sg_task* held = t;
    if (!__atomic_compare_exchange_n(&w->slot, &held, NULL, false, __ATOMIC_ACQ_REL, __ATOMIC_RELAXED)) return false;
    sg_job_run_here(t);
    return true;
}
static void sg_pool_hand_over(void) {
    sg_worker* w = sg_worker_now;
    if (w && sg_worker_has(w)) sg_pool_notify(NULL);
}

/* A delay, in the frame of the async function that awaits it, in a task of its own
   (`Task.delay(ms)` kept in a variable), or in a source that cancels itself. `over` is what is
   done when it is over or cancelled; without it the async task that awaits it is woken. The
   delays that look at a token are on a list in its source. */
typedef struct sg_delay {
    int64_t due;
    int64_t order;
    int64_t at;
    int state;
    sg_task* job;
    void (*over)(struct sg_delay*);
    struct sg_cancel* token;
    struct sg_delay* prev;
    struct sg_delay* next;
} sg_delay;
enum { SG_WAITING, SG_OVER, SG_CANCELLED };
/* `armed`: when the source's own delay (`clock`) is due on the clock, 0 while it is not there;
   `want`: when it is to cancel itself, as `after` or the last `cancelAfter` said. A `want` later
   than `armed` is only written down, and the clock puts the delay back for it when `armed`
   comes (1720). `want` is `SG_WANT_OVER` once the clock has begun to cancel the source, for good: that
   and a new time are written in one step each, so that of a clock and a `cancelAfter` which meet one
   comes first, and a source whose time was moved is never cancelled by the time before (4640). */
enum { SG_WANT_OVER = -1 };
typedef struct sg_cancel {
    int64_t refs;
    int cancelled;
    sg_delay* first;
    sg_delay clock;
    int64_t armed;
    int64_t want;
    /* Where its own delay goes on the clock: written as it goes there first, and the same from then on. */
    struct sg_limits* limits;
    /* A source made by `CancellationSource.linked` (1775): the source of the token it was
       given, which it holds, and `link`, its place on that source's list, which cancels it with
       that source. NULL for any other source, which pays nothing for it. */
    struct sg_cancel* parent;
    sg_delay link;
    /* Made linked: its `parent` is read and let go only under the clock's lock. */
    bool linked;
    /* The lock of `first`, the list of what looks at the source, and of `cancelled` becoming 1.
       A cancel holds the clock's lock and then this one; a wait for a socket, linked to the
       token before each read or send of a server, takes this one alone (1874), and so does one
       for a channel, a group or a value (4137), so that waits on different tokens do not take
       one lock of the whole program in turn. A linked source's
       lock is taken after its parent's, and the lock of a socket's slot after both. */
    sg_mtx lock;
} sg_cancel;

static sg_mtx sg_clock_lock = SG_MTX_INIT;
#if defined(_WIN32)
static HANDLE sg_clock_timer;
static HANDLE sg_clock_told;
SG_COLD static _Noreturn void sg_refused_timer(const char* at) {
    SG_PANIC_START();
    fprintf(stderr, "panic: the system refused a timer for the clock of delays (os error %lu)\n", (unsigned long)GetLastError());
    sg_die(at);
}
#else
static sg_cnd sg_clock_wait;
/* Whether the clock was told to look, under `sg_clock_door`. */
static bool sg_clock_told = false;
#endif
static bool sg_clock_started = false;
/* The lock the clock's thread sleeps under and is started under: taken last, and nothing is taken
   while it is held, so the clock can be told whatever lock a thread holds. A task is woken with the
   clock's lock held (a cancel) or a channel's, and may then have to tell it (`sg_watch_slot`). */
static sg_mtx sg_clock_door = SG_MTX_INIT;
/* Delays on the clock, the one that ends first at the top. */
typedef struct { sg_delay** all; int64_t len; int64_t cap; int64_t order; } sg_heap;
/* Every delay but those of the sources that cancel themselves, under the clock's lock. */
static sg_heap sg_delays = { NULL, 0, 0, 0 };
/* The delays of the sources that cancel themselves (choice 4136). Nearly every limit of time is taken
   back before it comes, so a program sets and takes back one for each request, on every thread: under
   the clock's lock the threads waited for each other most of the time. So a thread puts its limits in a
   heap that has its own lock, which another wants only where a source is let go on another thread or its
   time has come. `soonest` is when the first of them is due, 0 while there is none, for the clock to read
   without the lock. The lock is taken after any other, and none is taken under it. A limit is not in the
   count of what could end a wait (`sg_awake`), which every thread would write to for each: they are asked
   for where that count comes to none (`sg_limits_left`). */
#define SG_LIMITS 64
typedef struct sg_limits { _Alignas(128) sg_mtx lock; int64_t soonest; sg_heap heap; } sg_limits;
static sg_limits sg_limits_all[SG_LIMITS];
/* The threads that were given a heap: the first 64 have one each, the others share them. */
static int sg_limits_given = 0;
static _Thread_local sg_limits* sg_limits_mine = NULL;
/* When the clock's thread looks at the heaps next by itself: 0 while it is awake, which looks before
   it sleeps. Only a delay due before that wakes it (choice 4110). */
static int64_t sg_clock_until = 0;
/* The clock of delays is the clock of `Instant` (`sg_monotonic`): on macOS `CLOCK_UPTIME_RAW`,
   which stops while the machine sleeps, as Linux's `CLOCK_MONOTONIC` and the interpreter's clock
   do. Read on macOS's `CLOCK_MONOTONIC`, which goes on, every delay due while the machine slept
   ended at once when it woke, and a source set to cancel after 5 seconds could cut a task whose
   delay of 3 had ended (choice 3211). */
static int64_t sg_now(void) { return sg_monotonic(); }
/* The time `cancelAfter` counts from (1786): on Linux the monotonic clock of the kernel's last
   tick and the length of a tick, read without the counter of the processor, which costs much in a
   virtual machine (a server that sets its source before each read and each send spent 3% of its
   time there). It is at most a tick (1 to 4 ms) late, and may be early (3731): a kernel without a
   tick while idle, or a virtual machine whose tick comes late, moves that clock on later than a tick,
   and in a virtual machine of Linux the sum was behind `sg_now()` in about a third of its reads, by
   1.7 ms at most, so a source cancels as much early. Elsewhere `sg_now()`, and in the tests whose
   machine sleeps (`SG_TEST_SLEEPS`), where only the clock of `sg_now()` stands still. */
#if defined(__linux__) && !defined(SG_TEST_SLEEPS)
#ifndef CLOCK_MONOTONIC_COARSE
#define CLOCK_MONOTONIC_COARSE 6
#endif
static int64_t sg_tick_ns = 0;
static int64_t sg_now_late(void) {
    int64_t tick = __atomic_load_n(&sg_tick_ns, __ATOMIC_RELAXED);
    if (tick == 0) {
        struct timespec r;
        tick = clock_getres(CLOCK_MONOTONIC_COARSE, &r) == 0 && r.tv_sec == 0 ? r.tv_nsec : -1;
        __atomic_store_n(&sg_tick_ns, tick, __ATOMIC_RELAXED);
    }
    return tick < 0 ? sg_now() : sg_clock(CLOCK_MONOTONIC_COARSE) + tick;
}
#else
static inline int64_t sg_now_late(void) { return sg_now(); }
#endif
static inline bool sg_sooner(const sg_delay* a, const sg_delay* b) { return a->due < b->due || (a->due == b->due && a->order < b->order); }
static inline void sg_heap_set(sg_heap* h, int64_t i, sg_delay* d) { h->all[i] = d; d->at = i; }
static void sg_heap_up(sg_heap* h, int64_t i) {
    sg_delay* d = h->all[i];
    while (i > 0) {
        int64_t parent = (i - 1) / 2;
        if (!sg_sooner(d, h->all[parent])) break;
        sg_heap_set(h, i, h->all[parent]);
        i = parent;
    }
    sg_heap_set(h, i, d);
}
static void sg_heap_down(sg_heap* h, int64_t i) {
    sg_delay* d = h->all[i];
    for (;;) {
        int64_t child = 2 * i + 1;
        if (child >= h->len) break;
        if (child + 1 < h->len && sg_sooner(h->all[child + 1], h->all[child])) child++;
        if (!sg_sooner(h->all[child], d)) break;
        sg_heap_set(h, i, h->all[child]);
        i = child;
    }
    sg_heap_set(h, i, d);
}
/* Puts a delay, whose `due` is written, in the heap: whether it is the first to end. The heap begins with
   room for 16: every thread has one, and grown from 4 each left a page in every size of block it went
   through, which held a service of eight cores 2 MB more. */
static bool sg_heap_put(sg_heap* h, sg_delay* d) {
    d->order = h->order++;
    if (!h->all) SG_KEPT(1);
    if (h->len == h->cap) h->all = sg_reserve(h->all, &h->cap, 16, sizeof *h->all, _Alignof(__typeof__(*h->all)));
    sg_heap_set(h, h->len, d);
    h->len++;
    sg_heap_up(h, h->len - 1);
    return d->at == 0;
}
/* A delay on the clock holds one of the count of what could end a wait (`sg_awake`), but a limit of a
   source does not (`sg_limits`). The clock takes the first off (`sg_heap_take`: whether it was there),
   ends it and only then lets go of its count; any other thread that takes one off is counted itself, or
   is the clock ending another delay. */
static bool sg_heap_take(sg_heap* h, sg_delay* d) {
    int64_t i = d->at;
    d->at = -1;
    /* A delay from before a `fork`, in the child, is on no clock. */
    if (i >= h->len || h->all[i] != d) return false;
    h->len--;
    if (i == h->len) return true;
    sg_delay* moved = h->all[h->len];
    sg_heap_set(h, i, moved);
    sg_heap_up(h, i);
    sg_heap_down(h, moved->at);
    return true;
}
static void sg_heap_remove(sg_delay* d) {
    (void)sg_heap_take(&sg_delays, d);
    sg_outside_end();
}
/* The heap of limits that is this thread's. */
static sg_limits* sg_limits_here(void) {
    if (!sg_limits_mine) sg_limits_mine = &sg_limits_all[(unsigned)__atomic_fetch_add(&sg_limits_given, 1, __ATOMIC_SEQ_CST) % SG_LIMITS];
    return sg_limits_mine;
}
/* The heap whose first limit is due before every other's, and when; NULL if there is no limit. */
static sg_limits* sg_limits_first(int64_t* due) {
    int given = __atomic_load_n(&sg_limits_given, __ATOMIC_SEQ_CST);
    sg_limits* first = NULL;
    *due = INT64_MAX;
    for (int i = 0; i < given && i < SG_LIMITS; i++) {
        int64_t soonest = __atomic_load_n(&sg_limits_all[i].soonest, __ATOMIC_SEQ_CST);
        if (soonest == 0 || soonest >= *due) continue;
        *due = soonest;
        first = &sg_limits_all[i];
    }
    return first;
}
/* The lock of `l` is held: a limit leaves the heap. */
static void sg_limits_take(sg_limits* l, sg_delay* d) {
    bool first = d->at == 0;
    if (!sg_heap_take(&l->heap, d)) return;
    if (first) __atomic_store_n(&l->soonest, l->heap.len ? l->heap.all[0]->due : 0, __ATOMIC_RELEASE);
}
/* The clock's lock is held, and the lock of the delay's token when it has one (`sg_cancel`). The
   delay may be freed by `over`. A task that awaits the delay sees it over and then takes the
   clock's lock once (`sg_delay_over`), so it goes on only after this has woken it. */
static void sg_delay_end_listed(sg_delay* d, int how) {
    if (d->token) {
        if (d->prev) d->prev->next = d->next;
        else d->token->first = d->next;
        if (d->next) d->next->prev = d->prev;
    }
    void (*over)(sg_delay*) = d->over;
    sg_task* job = d->job;
    __atomic_store_n(&d->state, how, __ATOMIC_RELEASE);
    SG_WAKE_PAUSE();
    if (over) over(d);
    else sg_wake(job);
}
/* The clock's lock is held, not the token's: a delay on the clock, which no one else ends. */
static void sg_delay_end(sg_delay* d, int how) {
    sg_cancel* token = d->token;
    if (token) sg_mtx_lock(&token->lock);
    sg_delay_end_listed(d, how);
    if (token) sg_mtx_unlock(&token->lock);
}
/* The clock's lock is held, and let go while it sleeps: from `now` to `until`, or until it is told of a
   sooner delay (`INT64_MAX`: only that). On Windows a timer of high resolution keeps the
   time, and an event tells it; the time of a condition variable is counted there in ticks of the
   system's timer, about 16 ms. What it was told before it sleeps is not lost: it does not sleep.
   Within half a millisecond of the last delay it ended it wakes for no other: what is due by then ends together, later by
   as much at the most. With 1,000 tasks that each waited 100 ms at a time it slept, and the thread that ran them, about 2,000
   times a second (choice 4657). A delay with none so close before it is on time. */
#define SG_CLOCK_PACE 500000
static int64_t sg_clock_ended = 0;
static void sg_clock_sleep(int64_t now, int64_t until) {
    bool paced = until < sg_clock_ended + SG_CLOCK_PACE;
    if (paced) until = sg_clock_ended + SG_CLOCK_PACE;
    int64_t ns = until == INT64_MAX ? -1 : until - now;
    /* So short a sleep is nobody's to end for a sooner delay or limit: they read that the clock is awake. */
    __atomic_store_n(&sg_clock_until, paced ? 0 : until, __ATOMIC_SEQ_CST);
    /* A thread writes when its limit is due and then reads `sg_clock_until`: either it reads what was
       written here, or its limit is seen here. */
    int64_t limit;
    if (!paced && sg_limits_first(&limit) && limit < until) {
        __atomic_store_n(&sg_clock_until, 0, __ATOMIC_SEQ_CST);
        return;
    }
#if defined(_WIN32)
    HANDLE both[2] = { sg_clock_told, sg_clock_timer };
    DWORD count = 1;
    if (ns >= 0) {
        LARGE_INTEGER due;
        due.QuadPart = ns >= 100 ? -(ns / 100) : -1;
        if (SetWaitableTimer(sg_clock_timer, &due, 0, NULL, NULL, FALSE)) count = 2;
    }
    sg_mtx_unlock(&sg_clock_lock);
    WaitForMultipleObjects(count, both, FALSE, count == 2 ? INFINITE : (ns >= 0 ? (DWORD)(ns / 1000000 + 1) : INFINITE));
    sg_mtx_lock(&sg_clock_lock);
#else
    sg_mtx_unlock(&sg_clock_lock);
    sg_mtx_lock(&sg_clock_door);
    if (ns < 0) {
        while (!sg_clock_told) sg_cnd_wait(&sg_clock_wait, &sg_clock_door);
    } else if (!sg_clock_told) {
        (void)sg_cnd_wait_ns(&sg_clock_wait, &sg_clock_door, ns);
    }
    sg_clock_told = false;
    sg_mtx_unlock(&sg_clock_door);
    sg_mtx_lock(&sg_clock_lock);
#endif
    __atomic_store_n(&sg_clock_until, 0, __ATOMIC_SEQ_CST);
}
/* The clock is told to look: of a delay sooner than the one it sleeps for, or of the watch. */
static inline void sg_clock_poke(void) {
#if defined(_WIN32)
    SetEvent(sg_clock_told);
#else
    sg_mtx_lock(&sg_clock_door);
    sg_clock_told = true;
    sg_cnd_signal(&sg_clock_wait);
    sg_mtx_unlock(&sg_clock_door);
#endif
}
/* The clock is told of a delay due before the time it sleeps to. */
static inline void sg_clock_sooner(int64_t due) {
    int64_t until = __atomic_load_n(&sg_clock_until, __ATOMIC_SEQ_CST);
    while (due < until) {
        if (__atomic_compare_exchange_n(&sg_clock_until, &until, 0, true, __ATOMIC_SEQ_CST, __ATOMIC_SEQ_CST)) {
            sg_clock_poke();
            return;
        }
    }
}
/* No thread is awake: whether a limit is left, whose source could still wake one. One that is over holds
   one of the count while its source is cancelled, and whoever comes to none after that asks again. Where none
   is seen here one may have been set and taken back meanwhile: the clock's thread, which alone ends them,
   tells (`sg_clock_none`). */
static bool sg_limits_left(void) {
    int64_t due;
    if (!__atomic_load_n(&sg_limits_given, __ATOMIC_SEQ_CST) || !__atomic_load_n(&sg_clock_started, __ATOMIC_ACQUIRE)) return false;
    if (!sg_limits_first(&due)) sg_clock_poke();
    return true;
}
/* On the clock's thread: no thread is awake, so none sets a limit, and none is left. */
static void sg_clock_none(void) {
    int64_t due;
    if ((uint32_t)__atomic_load_n(&sg_awake, __ATOMIC_SEQ_CST) == 0 && !sg_limits_first(&due)) sg_deadlock(NULL);
}
/* The watch of the pool (see `sg_pool_watch`), under the clock's lock: when it looks next (-1: not
   until it is asked to, `sg_watch_idle`), how often, and how long no thread has been awake. With
   the network it looks every millisecond while a thread is awake, then every 2, 4, up to 10 ms, and
   stops after a second with no thread awake, as Go's `sysmon` slows down. Without the network it
   stops at the first look that finds no task waiting behind another; the next one put in a slot
   asks for it again, so a program whose tasks wake none pays nothing. */
#define SG_WATCH_FIRST 1000000
#define SG_WATCH_MOST 10000000
#define SG_WATCH_QUIET 1000000000
static int64_t sg_watch_at = -1;
static int64_t sg_watch_every = SG_WATCH_FIRST;
static int64_t sg_watch_quiet = 0;
static bool sg_watch_idle = true;
/* The watch is asked to look again: read by the clock's thread when it wakes. */
static bool sg_watch_asked = false;
/* The look at the tasks that wait for a core (`sg_tasks_look`), under the clock's lock: when it is due
   (-1: not until it is asked for), and whether it is. */
static int64_t sg_tasks_at = -1;
static bool sg_tasks_asked = false;
static void sg_clock_start(const char* loc);
static void sg_tasks_watch(void) {
    sg_clock_start("");
    __atomic_store_n(&sg_tasks_asked, true, __ATOMIC_SEQ_CST);
    sg_clock_poke();
}
/* On the clock's thread, in a program on the network: once a second, and as the watch stops since no thread has been awake for as long
   (`still`), each thread that has little to do now, by what it had before, is asked to give back what that left behind (`sg_pool_park`);
   and so is every thread once more than half of the sockets are gone, since a crowd may leave while others keep the threads as busy as
   they were. Whether any was asked. A test gives the time. */
#ifndef SG_CALM_LOOK
#define SG_CALM_LOOK 1000000000
#endif
#define SG_CALM_LESS 8
#define SG_CALM_GONE 64
static bool sg_pool_calm(bool still) {
    static int64_t next = 0;
    int64_t now = sg_now();
    if (!__atomic_load_n(&sg_pool_poll, __ATOMIC_ACQUIRE) || (now < next && !still)) return false;
    next = now + SG_CALM_LOOK;
    bool gone = sg_sockets_most - sg_sockets_now > SG_CALM_GONE && sg_sockets_now < sg_sockets_most / 2, asked = false;
    if (gone) sg_sockets_most = sg_sockets_now;
    sg_mtx_lock(&sg_pool.lock);
    for (int i = 0; i < sg_pool.threads; i++) {
        sg_worker* w = &sg_pool.workers[i];
        uint32_t ran = __atomic_load_n(&w->ran, __ATOMIC_RELAXED), did = ran - w->ran_counted;
        w->ran_counted = ran;
        if (did > w->ran_most) w->ran_most = did;
        if (!gone && (!w->ran_most || (!still && did && did >= w->ran_most / SG_CALM_LESS))) continue;
        w->ran_most = still ? 0 : did;
        w->tidy = asked = true;
    }
    sg_tidy_next();
    sg_mtx_unlock(&sg_pool.lock);
    return asked;
}
/* A look of the watch, the clock's lock held (and let go meanwhile). */
static void sg_watch_look(void) {
    sg_mtx_unlock(&sg_clock_lock);
    bool awake = sg_pool_watch();
    /* One that was asked is awake soon, and its loop is looked at while it gives back. */
    if (sg_pool_calm(false)) awake = true;
    sg_mtx_lock(&sg_clock_lock);
    if (awake) {
        sg_watch_every = SG_WATCH_FIRST;
        sg_watch_quiet = 0;
    } else {
        sg_watch_quiet += sg_watch_every;
        sg_watch_every = sg_watch_every * 2 > SG_WATCH_MOST ? SG_WATCH_MOST : sg_watch_every * 2;
    }
    if (!awake && (sg_watch_quiet >= SG_WATCH_QUIET || !__atomic_load_n(&sg_pool_poll, __ATOMIC_ACQUIRE))) {
        /* A thread that wakes, or puts a task in its slot, after this is seen by the look below,
           or sees the watch idle and asks for it. */
        __atomic_store_n(&sg_watch_idle, true, __ATOMIC_SEQ_CST);
        sg_mtx_unlock(&sg_clock_lock);
        awake = sg_pool_watch();
        if (!awake) (void)sg_pool_calm(true);
        sg_mtx_lock(&sg_clock_lock);
        if (!awake) {
            sg_watch_at = -1;
            return;
        }
        (void)__atomic_exchange_n(&sg_watch_idle, false, __ATOMIC_SEQ_CST);
        sg_watch_every = SG_WATCH_FIRST;
        sg_watch_quiet = 0;
    }
    sg_watch_at = sg_now() + sg_watch_every;
}
/* The watch looks again if it was idle: a thread of the pool woke, or put a task in its slot. Any
   lock may be held here. */
static void sg_watch_wake(void) {
    if (!__atomic_load_n(&sg_watch_idle, __ATOMIC_SEQ_CST) || !__atomic_exchange_n(&sg_watch_idle, false, __ATOMIC_SEQ_CST)) return;
    sg_clock_start("");
    __atomic_store_n(&sg_watch_asked, true, __ATOMIC_SEQ_CST);
    sg_clock_poke();
}
/* This thread put a task in its slot, and may go on for long with the one it runs: the watch looks
   whether it still holds it a millisecond later. Not where every thread is awake: each looks at the
   slots before it sleeps. */
static inline void sg_watch_slot(sg_worker* w) {
    if (!__atomic_load_n(&sg_watch_idle, __ATOMIC_SEQ_CST)) return;
    if ((uint32_t)__atomic_load_n(&sg_pool.state, __ATOMIC_SEQ_CST) >= (uint32_t)__atomic_load_n(&sg_pool.most, __ATOMIC_ACQUIRE)) return;
    __atomic_store_n(&w->ran_seen, w->ran, __ATOMIC_RELAXED);
    sg_watch_wake();
}
/* The clock's lock is held: the first limit of `l`, if it is due by now, cancels its source. It is
   counted from before it leaves the heap until its source is cancelled. */
static void sg_limits_over(sg_limits* l, int64_t now) {
    sg_mtx_lock(&l->lock);
    sg_delay* d = l->heap.len ? l->heap.all[0] : NULL;
    if (!d || d->due > now) {
        sg_mtx_unlock(&l->lock);
        return;
    }
    sg_outside_hold();
    sg_limits_take(l, d);
    sg_mtx_unlock(&l->lock);
    sg_delay_end(d, SG_OVER);
    sg_outside_end();
}
static SG_THREAD_MAIN(sg_clock_main, unused) {
    (void)unused;
    sg_mtx_lock(&sg_clock_lock);
    for (;;) {
        int64_t now = sg_now();
        if (__atomic_load_n(&sg_watch_asked, __ATOMIC_SEQ_CST) && __atomic_exchange_n(&sg_watch_asked, false, __ATOMIC_SEQ_CST)) {
            sg_watch_every = SG_WATCH_FIRST;
            sg_watch_quiet = 0;
            sg_watch_at = now + sg_watch_every;
        }
        if (sg_watch_at >= 0 && sg_watch_at <= now) {
            sg_watch_look();
            continue;
        }
        if (__atomic_load_n(&sg_tasks_asked, __ATOMIC_SEQ_CST) && __atomic_exchange_n(&sg_tasks_asked, false, __ATOMIC_SEQ_CST)) {
            sg_tasks_at = now + SG_TASKS_LOOK / 10;
        }
        if (sg_tasks_at >= 0 && sg_tasks_at <= now) {
            sg_mtx_unlock(&sg_clock_lock);
            int64_t next = sg_tasks_look();
            sg_mtx_lock(&sg_clock_lock);
            sg_tasks_at = next ? sg_now() + next : -1;
            continue;
        }
        int64_t look = sg_watch_at < 0 || (sg_tasks_at >= 0 && sg_tasks_at < sg_watch_at) ? sg_tasks_at : sg_watch_at;
        int64_t due;
        sg_limits* limits = sg_limits_first(&due);
        sg_delay* first = sg_delays.len ? sg_delays.all[0] : NULL;
        if (first && first->due <= due) {
            due = first->due;
            limits = NULL;
        }
        if (due > now) {
            if (!limits && __atomic_load_n(&sg_limits_given, __ATOMIC_SEQ_CST)) sg_clock_none();
            sg_clock_sleep(now, look >= 0 && look < due ? look : due);
        } else if (limits) {
            sg_limits_over(limits, now);
        } else {
            sg_clock_ended = now;
            (void)sg_heap_take(&sg_delays, first);
            sg_delay_end(first, SG_OVER);
            sg_outside_end();
        }
    }
    return SG_THREAD_END;
}
#if !defined(_WIN32)
/* A child of `fork` has no thread of the clock: it starts its own, and what the tasks of the other
   threads waited for is not on it. Its heaps are made anew: another thread may have been changing one. */
static void sg_clock_forked(void) {
    sg_delays = (sg_heap){ NULL, 0, 0, 0 };
    for (int i = 0; i < SG_LIMITS; i++) {
        sg_mtx_init(&sg_limits_all[i].lock);
        sg_limits_all[i].soonest = 0;
        sg_limits_all[i].heap = (sg_heap){ NULL, 0, 0, 0 };
    }
    sg_mtx_init(&sg_clock_lock);
    sg_mtx_init(&sg_clock_door);
    sg_clock_told = sg_clock_started = false;
    sg_clock_until = 0;
    sg_clock_ended = 0;
    sg_tasks_at = sg_watch_at = -1;
    sg_watch_idle = true;
}
#endif
/* The clock's thread starts, unless it has. */
static void sg_clock_start(const char* loc) {
    if (__atomic_load_n(&sg_clock_started, __ATOMIC_ACQUIRE)) return;
    sg_mtx_lock(&sg_clock_door);
    if (sg_clock_started) {
        sg_mtx_unlock(&sg_clock_door);
        return;
    }
#if defined(_WIN32)
    sg_clock_timer = CreateWaitableTimerExW(NULL, NULL, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS);
    sg_clock_told = CreateEventW(NULL, FALSE, FALSE, NULL);
    if (!sg_clock_timer || !sg_clock_told) sg_refused_timer(loc);
#else
    sg_cnd_init_timed(&sg_clock_wait);
#endif
    sg_thread thread;
    int code = sg_thread_start_keen(&thread, sg_clock_main, NULL);
    if (code != 0) sg_refused(code, "the clock of delays", loc);
    __atomic_store_n(&sg_clock_started, true, __ATOMIC_RELEASE);
    sg_mtx_unlock(&sg_clock_door);
}
/* The loops of the network are open (`sg_pool_drive`): the clock's thread starts, and watches them. */
static void sg_watch_start(const char* loc) {
    sg_clock_start(loc);
    sg_watch_wake();
}
/* Puts a delay on the clock for the moment `due` of `sg_now`; the clock's lock is held. */
static void sg_clock_put_at(sg_delay* d, int64_t due, const char* loc) {
    sg_clock_start(loc);
    d->due = due;
    sg_outside_hold();
    if (sg_heap_put(&sg_delays, d)) sg_clock_sooner(due);
}
static void sg_clock_put(sg_delay* d, int64_t ms, const char* loc) {
    sg_clock_put_at(d, sg_now() + ms * 1000000, loc);
}
/* `await Task.delay(ms)` and `await Task.delay(ms, token)`, in the frame of the async
   function. A delay of 0, and one whose token is cancelled, is over at once and does not wait. */
static void sg_delay_start(sg_delay* d, int32_t ms, bool told, sg_cancel* token, const char* loc) {
    if (ms < 0) sg_panicf(loc, "`Task.delay(%d%s)`: a delay is not negative", (int)ms, told ? ", token" : "");
    d->job = sg_job_now;
    d->over = NULL;
    d->token = NULL;
    d->at = -1;
    d->prev = d->next = NULL;
    if ((token && __atomic_load_n(&token->cancelled, __ATOMIC_ACQUIRE)) || (told && sg_job_cut())) { d->state = SG_CANCELLED; return; }
    if (ms == 0) { d->state = SG_OVER; return; }
    d->state = SG_WAITING;
    sg_mtx_lock(&sg_clock_lock);
    if (token && token->cancelled) {
        d->state = SG_CANCELLED;
    } else {
        if (token) {
            sg_mtx_lock(&token->lock);
            d->token = token;
            d->next = token->first;
            if (token->first) token->first->prev = d;
            token->first = d;
            sg_mtx_unlock(&token->lock);
        }
        sg_clock_put(d, ms, loc);
    }
    sg_mtx_unlock(&sg_clock_lock);
}
static inline int sg_delay_state(sg_delay* d) { return __atomic_load_n(&d->state, __ATOMIC_ACQUIRE); }
/* `await Task.delay(ms)`: whether the delay is over. Whoever ended it held the clock's lock
   until the task was woken: taking the lock once waits for that, so the task does not go on,
   end and get freed while it is being woken. */
static inline bool sg_delay_over(sg_delay* d) {
    if (sg_delay_state(d) == SG_WAITING) {
        SG_LINGER();
        if (sg_delay_state(d) == SG_WAITING) return false;
    }
    sg_mtx_lock(&sg_clock_lock);
    sg_mtx_unlock(&sg_clock_lock);
    return true;
}
/* `await Task.delay(ms, token)`, which can say it was cancelled: a task let go by an exit
   with an error ends it as a cancel of its token would (1692). One without a token runs on. */
static bool sg_delay_over_told(sg_delay* d) {
    if (sg_delay_state(d) == SG_WAITING && sg_job_cut()) {
        sg_mtx_lock(&sg_clock_lock);
        if (d->state == SG_WAITING) {
            if (d->at >= 0) sg_heap_remove(d);
            sg_delay_end(d, SG_CANCELLED);
        }
        sg_mtx_unlock(&sg_clock_lock);
    }
    return sg_delay_over(d);
}

/* `Task.delay(ms)` kept as a task: it ends when the delay is over. */
typedef struct { sg_task head; sg_delay delay; } sg_delay_task;
static void sg_delay_task_over(sg_delay* d) { sg_task_ended(&((sg_delay_task*)((char*)d - offsetof(sg_delay_task, delay)))->head); }
static sg_task* sg_delay_task_new(int32_t ms, const char* loc) {
    if (ms < 0) sg_panicf(loc, "`Task.delay(%d)`: a delay is not negative", (int)ms);
    sg_delay_task* t = malloc(sizeof *t);
    if (!t) abort();
    t->head.kind = SG_DELAY;
    t->head.cut = 0;
    t->head.block = 0;
#if SG_UNWIND
    /* A delay runs no code of the program, so it never panics (choice 2619). */
    t->head.bounded = false;
    t->head.panicked = false;
    t->head.left = NULL;
    t->head.starter = NULL;
#endif
    t->head.name = NULL;
    t->head.at = NULL;
    t->head.waiter = ms == 0 ? SG_ENDED : NULL;
    if (ms > 0) {
        t->delay.over = sg_delay_task_over;
        t->delay.token = NULL;
        t->delay.state = SG_WAITING;
        sg_mtx_lock(&sg_clock_lock);
        sg_clock_put(&t->delay, ms, loc);
        sg_mtx_unlock(&sg_clock_lock);
    }
    return &t->head;
}

/* A `CancellationSource` and its tokens point at one block; `CancellationToken.None` is `NULL`. */
static sg_cancel* sg_cancel_new(void) {
    sg_cancel* c = calloc(1, sizeof *c);
    if (!c) abort();
    c->refs = 1;
    c->clock.at = -1;
    sg_mtx_init(&c->lock);
    return c;
}
static inline sg_cancel* sg_cancel_more(sg_cancel* c) {
    if (c) __atomic_fetch_add(&c->refs, 1, __ATOMIC_RELAXED);
    return c;
}
static void sg_cancel_free(sg_cancel* c, bool held);
static void sg_cancel_last(sg_cancel* c);
static void sg_cancel_less_held(sg_cancel* c);
/* A source the clock alone still holds, set to cancel itself later, can be seen by no one: no
   variable, token or linked source is left to look at it. It leaves the clock and is freed now,
   not when its time comes (a server that sets a source of each connection to 60 seconds would
   otherwise keep every connection's source, and its place on the clock, that long).
   A reference that may be the last but the clock's is let go under the lock of the heap the source's
   delay is in (`sg_cancel_last`), and nothing of the source is read after it is let go: once it is, the
   clock may cancel the source and free it at any moment. Any other reference goes in one
   atomic step, without a lock. */
static inline void sg_cancel_less(sg_cancel* c) {
    if (!c) return;
    int64_t refs = __atomic_load_n(&c->refs, __ATOMIC_RELAXED);
    while (refs > 1) {
        if (refs == 2 && __atomic_load_n(&c->armed, __ATOMIC_SEQ_CST) != 0) {
            sg_cancel_last(c);
            return;
        }
        if (__atomic_compare_exchange_n(&c->refs, &refs, refs - 1, true, __ATOMIC_ACQ_REL, __ATOMIC_RELAXED)) return;
    }
    /* The only reference: no one else can take another. */
    if (__atomic_sub_fetch(&c->refs, 1, __ATOMIC_ACQ_REL) == 0) sg_cancel_free(c, false);
}
static inline void sg_drop_source(sg_cancel** p) { sg_cancel_less(*p); *p = NULL; }
static inline sg_cancel* sg_move_source(sg_cancel** p) { sg_cancel* c = *p; *p = NULL; return c; }
#define sg_drop_token sg_drop_source
#define sg_move_token sg_move_source
static inline bool sg_cancelled(const sg_cancel* c) { return c && __atomic_load_n(&c->cancelled, __ATOMIC_ACQUIRE); }
/* A wait goes on the list of the token it looks at: true when the token is cancelled already. It takes
   the token's lock alone, as a wait for a socket does (1874, 4137), and so does the end of the wait: a cancel
   holds that lock from before it says it is one until it has gone over the list. */
static bool sg_token_link(sg_delay* d, sg_cancel* token) {
    sg_mtx_lock(&token->lock);
    bool cancelled = token->cancelled;
    if (!cancelled) {
        d->token = token;
        d->prev = NULL;
        d->next = token->first;
        if (token->first) token->first->prev = d;
        token->first = d;
    }
    sg_mtx_unlock(&token->lock);
    return cancelled;
}
/* The wait is over: it leaves the list, unless a cancel took it off, which is done with it then. */
static void sg_token_unlink(sg_delay* d, sg_cancel* token) {
    sg_mtx_lock(&token->lock);
    if (d->token) {
        if (d->prev) d->prev->next = d->next;
        else token->first = d->next;
        if (d->next) d->next->prev = d->prev;
        d->token = NULL;
    }
    sg_mtx_unlock(&token->lock);
}
static void sg_cancel_link_over(sg_delay* d);
/* The clock's lock is held, and no source's: a linked source leaves its parent's list, if it is
   still there (under the parent's lock), and lets its parent go. A source cancelled with its
   parent was taken off the list by the parent's cancel, which holds that lock. */
static void sg_cancel_unlink(sg_cancel* c) {
    sg_cancel* parent = c->parent;
    if (!parent) return;
    sg_delay* d = &c->link;
    if (d->token) {
        sg_mtx_lock(&parent->lock);
        if (d->prev) d->prev->next = d->next;
        else d->token->first = d->next;
        if (d->next) d->next->prev = d->prev;
        sg_mtx_unlock(&parent->lock);
        d->token = NULL;
    }
    c->parent = NULL;
    /* This may have been the last to hold it but the clock. */
    sg_cancel_less_held(parent);
}
/* The clock's lock is held: a linked source leaves its parent (1775), which it needs no more;
   the sources linked to this one are cancelled first, then every delay that looks at it ends,
   each in the order they were started, as the interpreter does it.
   A source linked to this one that is cancelled lets this one go, which it may have been the
   last to hold: a reference is held here for as long as the list is gone over. One whose last
   reference is gone already is being freed by who let that go, who waits for the clock's lock:
   it holds nothing linked to it, and is left to them. */
static void sg_cancel_held(sg_cancel* c) {
    if (c->cancelled) return;
    int64_t refs = __atomic_load_n(&c->refs, __ATOMIC_RELAXED);
    while (refs > 0 && !__atomic_compare_exchange_n(&c->refs, &refs, refs + 1, true, __ATOMIC_ACQ_REL, __ATOMIC_RELAXED)) {}
    /* Before its own lock is taken: a parent's lock comes first. */
    sg_cancel_unlink(c);
    sg_mtx_lock(&c->lock);
    __atomic_store_n(&c->cancelled, 1, __ATOMIC_RELEASE);
    for (int linked = 1; linked >= 0; linked--) {
        sg_delay* last = c->first;
        while (last && last->next) last = last->next;
        while (last) {
            sg_delay* d = last;
            last = d->prev;
            if ((d->over == sg_cancel_link_over) != linked) continue;
            /* A wait for a socket or for a thread is not on the clock. */
            if (d->at >= 0) sg_heap_remove(d);
            sg_delay_end_listed(d, SG_CANCELLED);
        }
    }
    sg_mtx_unlock(&c->lock);
    if (refs > 0) sg_cancel_less_held(c);
}
/* The clock's lock and the parent's are held: the source of `link` is cancelled with the source
   whose list it was on, and has left that list. */
static void sg_cancel_link_over(sg_delay* d) {
    sg_cancel* c = (sg_cancel*)((char*)d - offsetof(sg_cancel, link));
    d->token = NULL;
    sg_cancel_held(c);
}
/* `CancellationSource.linked(token)` (1775): a source on the list of the token's source,
   cancelled with it, or at once when it is already; for `CancellationToken.None` a plain one. */
static sg_cancel* sg_cancel_linked(sg_cancel* parent) {
    sg_cancel* c = sg_cancel_new();
    if (!parent) return c;
    if (sg_cancelled(parent)) {
        c->cancelled = 1;
        return c;
    }
    sg_mtx_lock(&sg_clock_lock);
    if (parent->cancelled) {
        c->cancelled = 1;
    } else {
        c->linked = true;
        c->parent = sg_cancel_more(parent);
        c->link.at = -1;
        c->link.over = sg_cancel_link_over;
        c->link.token = parent;
        sg_mtx_lock(&parent->lock);
        c->link.next = parent->first;
        if (parent->first) parent->first->prev = &c->link;
        parent->first = &c->link;
        sg_mtx_unlock(&parent->lock);
    }
    sg_mtx_unlock(&sg_clock_lock);
    return c;
}
/* The last reference to a source is gone. A linked one leaves its parent first, under the
   clock's lock (`held`: the caller holds it); a source made any other way takes no lock. */
static void sg_cancel_free(sg_cancel* c, bool held) {
    if (c->linked) {
        if (!held) sg_mtx_lock(&sg_clock_lock);
        sg_cancel_unlink(c);
        if (!held) sg_mtx_unlock(&sg_clock_lock);
    }
    sg_mtx_destroy(&c->lock);
    free(c);
}
/* A reference to a source goes, if the source's delay is in its heap (else false, and nothing is
   done): there the clock holds a reference and has not begun to cancel the source, since it takes the
   delay out first. Where only the clock's is left besides, both go in one step, so that a cancel of
   the source's parent (`sg_cancel_held`) takes none of its own on a source that is being freed. */
static bool sg_cancel_less_timed(sg_cancel* c, bool held) {
    sg_limits* l = c->limits;
    sg_mtx_lock(&l->lock);
    if (c->clock.at < 0) {
        sg_mtx_unlock(&l->lock);
        return false;
    }
    int64_t refs = __atomic_load_n(&c->refs, __ATOMIC_RELAXED);
    while (!__atomic_compare_exchange_n(&c->refs, &refs, refs == 2 ? 0 : refs - 1, true, __ATOMIC_ACQ_REL, __ATOMIC_RELAXED)) {}
    if (refs == 2) sg_limits_take(l, &c->clock);
    sg_mtx_unlock(&l->lock);
    if (refs == 2) {
        SG_KEPT(-1);
        sg_cancel_free(c, held);
    }
    return true;
}
/* A reference to a source on the clock goes, which may leave the clock its only holder. Where the
   clock has taken the source's delay out it is in the middle of cancelling it, under its lock: once
   that lock is had, it has put the delay back or let the source go. The reference let go here kept
   the source alive until then. */
static void sg_cancel_last(sg_cancel* c) {
    if (sg_cancel_less_timed(c, false)) return;
    SG_WAKE_PAUSE();
    sg_mtx_lock(&sg_clock_lock);
    sg_cancel_less_held(c);
    sg_mtx_unlock(&sg_clock_lock);
}
static void sg_cancel_less_held(sg_cancel* c) {
    if (__atomic_load_n(&c->armed, __ATOMIC_SEQ_CST) != 0 && sg_cancel_less_timed(c, true)) return;
    if (__atomic_sub_fetch(&c->refs, 1, __ATOMIC_ACQ_REL) == 0) sg_cancel_free(c, true);
}
static void sg_cancel_now(sg_cancel* c) {
    sg_mtx_lock(&sg_clock_lock);
    sg_cancel_held(c);
    sg_mtx_unlock(&sg_clock_lock);
}
/* The source's own delay goes on the clock for the moment `due`. */
static void sg_limits_put(sg_cancel* c, int64_t due, const char* loc) {
    sg_clock_start(loc);
    if (!c->limits) c->limits = sg_limits_here();
    sg_limits* l = c->limits;
    sg_mtx_lock(&l->lock);
    c->clock.state = SG_WAITING;
    c->clock.due = due;
    bool first = sg_heap_put(&l->heap, &c->clock);
    if (first) __atomic_store_n(&l->soonest, due, __ATOMIC_SEQ_CST);
    sg_mtx_unlock(&l->lock);
    if (first) sg_clock_sooner(due);
}
/* The clock's lock is held: the delay is taken back, for another time. */
static void sg_cancel_disarm(sg_cancel* c) {
    sg_mtx_lock(&c->limits->lock);
    sg_limits_take(c->limits, &c->clock);
    sg_mtx_unlock(&c->limits->lock);
}
/* The clock's lock is held, and the source's own delay is not on the clock: it goes there for
   the moment `want` says, and stays there until that moment holds still (see `sg_cancel`). The caller
   has a reference of its own: once the delay is there, whoever lets the last other one go frees the source. */
static void sg_cancel_arm(sg_cancel* c, const char* loc) {
    for (;;) {
        int64_t want = __atomic_load_n(&c->want, __ATOMIC_SEQ_CST);
        sg_limits_put(c, want, loc);
        /* In the tests with pauses: a source let go now is on the clock already (`tests/clock/put_back.sg`). */
        SG_WAKE_PAUSE();
        __atomic_store_n(&c->armed, want, __ATOMIC_SEQ_CST);
        /* A `cancelAfter` that wrote a sooner time while `armed` was being changed saw the old
           `armed` and went on; it is seen here. */
        if (__atomic_load_n(&c->want, __ATOMIC_SEQ_CST) >= want) return;
        sg_cancel_disarm(c);
    }
}
static void sg_cancel_clock_over(sg_delay* d) {
    sg_cancel* c = (sg_cancel*)((char*)d - offsetof(sg_cancel, clock));
    /* In the tests with pauses: a reference to the source let go now finds the clock between
       taking the source off and cancelling it (`ok_cancel_let_go_as_it_fires`). */
    SG_WAKE_PAUSE();
    int64_t want = __atomic_load_n(&c->want, __ATOMIC_SEQ_CST);
    do {
        if (!c->cancelled && want > d->due) {
            (void)sg_cancel_more(c);
            sg_cancel_arm(c, NULL);
            sg_cancel_less_held(c);
            return;
        }
        /* And one whose time is moved now (`tests/clock/moved.sg`). */
        SG_WAKE_PAUSE();
    } while (!__atomic_compare_exchange_n(&c->want, &want, SG_WANT_OVER, false, __ATOMIC_SEQ_CST, __ATOMIC_SEQ_CST));
    __atomic_store_n(&c->armed, 0, __ATOMIC_SEQ_CST);
    sg_cancel_held(c);
    SG_KEPT(-1);
    /* The clock's lock is held: a linked source leaves its parent's list without taking it. */
    if (__atomic_sub_fetch(&c->refs, 1, __ATOMIC_ACQ_REL) == 0) sg_cancel_free(c, true);
}
/* `CancellationSource.after(ms)`: the clock holds the source until it cancels it. No one else knows
   the source yet, so it goes on the clock without the clock's lock. */
static sg_cancel* sg_cancel_after(int32_t ms, const char* loc) {
    if (ms < 0) sg_panicf(loc, "`CancellationSource.after(%d)`: a time is not negative", (int)ms);
    sg_cancel* c = sg_cancel_new();
    if (ms == 0) {
        c->cancelled = 1;
        return c;
    }
    c->refs = 2;
    SG_KEPT(1);
    c->clock.over = sg_cancel_clock_over;
    c->armed = c->want = sg_now() + (int64_t)ms * 1000000;
    sg_limits_put(c, c->want, loc);
    return c;
}
/* `source.cancelAfter(ms)` (1720): the source cancels itself `ms` from now, in place of the time
   it had, as C#'s `CancelAfter`; a cancelled source stays as it is, as does one the clock has begun to
   cancel, which is cancelled when this returns: whoever sets a source again asks after it whether the
   time before came first. A time no sooner than the one on the clock is one atomic step, which a server
   can make before each request: the clock puts the source back for it when the earlier time comes. A
   sooner time, or a source not on the clock yet, takes the clock's lock. */
static void sg_cancel_after_again(sg_cancel* c, int32_t ms, const char* loc) {
    if (ms < 0) sg_panicf(loc, "`cancelAfter(%d)`: a time is not negative", (int)ms);
    if (sg_cancelled(c)) return;
    int64_t due = sg_now_late() + (int64_t)ms * 1000000;
    int64_t want = __atomic_load_n(&c->want, __ATOMIC_SEQ_CST);
    while (want != SG_WANT_OVER && !__atomic_compare_exchange_n(&c->want, &want, due, false, __ATOMIC_SEQ_CST, __ATOMIC_SEQ_CST)) {}
    int64_t armed = __atomic_load_n(&c->armed, __ATOMIC_SEQ_CST);
    if (ms > 0 && want != SG_WANT_OVER && armed != 0 && armed <= due) return;
    sg_mtx_lock(&sg_clock_lock);
    if (ms == 0) {
        sg_cancel_held(c);
    } else if (!c->cancelled) {
        armed = __atomic_load_n(&c->armed, __ATOMIC_SEQ_CST);
        if (armed == 0) {
            (void)sg_cancel_more(c);
            SG_KEPT(1);
            c->clock.over = sg_cancel_clock_over;
            sg_cancel_arm(c, loc);
        } else if (armed > __atomic_load_n(&c->want, __ATOMIC_SEQ_CST)) {
            sg_cancel_disarm(c);
            sg_cancel_arm(c, loc);
        }
    }
    sg_mtx_unlock(&sg_clock_lock);
}

/* A `TaskGroup` (1716 to 1719): the tasks given to it that run, linked through `later` and
   `before`. A task that ends tells the group last thing, under its lock, and the group frees it
   there, before the lock is let go; so the group is freed only after every task in it has told it, and a task is touched
   only under the lock. Whoever waits in `whenRoom` or `whenAll` goes on once no more than
   `until` run: an async task (`job`), or threads asleep on `c`. */
typedef struct sg_tgroup {
    sg_mtx m;
    sg_cnd c;
    sg_task* first;
    /* The one that was given to it before the others. */
    sg_task* oldest;
    int64_t count;
    int64_t limit;
    int64_t until;
    sg_task* job;
    int sleepers;
    sg_sleepers asleep;
    /* The task that `whenRoom` asked for, until it ends (`sg_tgroup_ask`). */
    sg_task* ahead;
    /* Where it was made: the place of a wait in its drop. */
    const char* at;
} sg_tgroup;
SG_COLD static _Noreturn void sg_tgroup_limit_wrong(int32_t limit, const char* loc) {
    SG_PANIC_START();
    fprintf(stderr, "panic: `TaskGroup(%d)`: a group lets at least one task run\n", (int)limit);
    sg_die(loc);
}
/* `TaskGroup()`, `TaskGroup(limit)`. */
static sg_tgroup* sg_tgroup_new(bool limited, int32_t limit, const char* loc) {
    if (limited && limit < 1) sg_tgroup_limit_wrong(limit, loc);
    sg_tgroup* g = calloc(1, sizeof *g);
    if (!g) abort();
    sg_mtx_init(&g->m);
    sg_cnd_init(&g->c);
    g->limit = limited ? limit : 0;
    g->at = loc;
    return g;
}
/* Whoever waits for the group waits on, under its lock, and gives its place to one of its tasks after another, as
   for a list (`sg_group_ask`): for the end of all to the oldest, if that waits for a core, and for the
   end of any (`whenRoom`) to the newest that does. */
static void sg_tgroup_ask(sg_tgroup* g, int64_t until, int as) {
    if (!__atomic_load_n(&sg_tasks_waiting, __ATOMIC_RELAXED) || !g->first) return;
    if (until == 0) {
        if (sg_task_in_line(g->oldest)) (void)sg_task_ask(g->oldest, as);
        return;
    }
    for (sg_task* t = g->ahead ? NULL : g->first; t; t = t->later) {
        if (sg_task_in_line(t)) {
            if (sg_task_ask(t, as)) g->ahead = t;
            return;
        }
    }
}
static void sg_tgroup_told(sg_tgroup* g, sg_task* t) {
    sg_mtx_lock(&g->m);
    if (g->ahead == t) g->ahead = NULL;
    if (g->oldest == t) g->oldest = t->before;
    if (t->before) t->before->later = t->later;
    else g->first = t->later;
    if (t->later) t->later->before = t->before;
    g->count--;
    if (g->job && g->count <= g->until) {
        sg_task* job = g->job;
        g->job = NULL;
        sg_wake(job);
    } else if (g->job) {
        sg_tgroup_ask(g, g->until, SG_AHEAD);
    }
    if (g->sleepers) sg_sleepers_tell(&g->asleep, &g->c);
    /* Freed under the lock: once the count is down, a `whenAll` may go on and the program end,
       and a task freed after the lock would still be taken when its blocks are counted. */
    sg_task_free(t);
    sg_mtx_unlock(&g->m);
}
/* The group holds the task from now on, and frees it when it ends; one that has ended already is
   freed now. */
static void sg_tgroup_hold(sg_tgroup* g, sg_task* t) {
    sg_mtx_lock(&g->m);
    void* none = NULL;
    if (__atomic_compare_exchange_n(&t->waiter, &none, (void*)((uintptr_t)g + SG_TGROUP), false, __ATOMIC_ACQ_REL, __ATOMIC_ACQUIRE)) {
        t->before = NULL;
        t->later = g->first;
        if (g->first) g->first->before = t;
        else g->oldest = t;
        g->first = t;
        g->count++;
        sg_mtx_unlock(&g->m);
        return;
    }
    sg_mtx_unlock(&g->m);
    (void)sg_ended_settle(t, none);
    sg_task_free(t);
}
/* `group.add(task)`. */
__attribute__((unused)) static void sg_tgroup_add(sg_tgroup* g, sg_task* t) {
#if SG_UNWIND
    /* A task started before it was given is under the group from now on (choice 2632), and so is
       all it had started, which finds it through `starter` (choice 4086). */
    __atomic_store_n(&t->bounded, true, __ATOMIC_RELAXED);
#endif
    sg_tgroup_hold(g, t);
}
#if SG_TASKS_LEFT
/* `System.taskLeave(task)`: a task kept outside every function that nobody will wait for, as one that
   opens a connection for the pool of a `DbSource`, or as the `LogFeed` that kept it ended in a panic:
   it is freed when it ends, as a group frees its tasks. */
static sg_tgroup sg_tasks_left = { .m = SG_MTX_INIT, .c = SG_CND_INIT };
static void sg_task_leave(sg_task* t) { sg_tgroup_hold(&sg_tasks_left, t); }
/* A task left has been told to end by then, as the pool of a `DbSource` that ended tells those that open
   its connections. It is waited for all the same, a second at most: as a process ends, a library of C
   takes itself apart (OpenSSL's `atexit`), and a task still inside it then faults or hangs. */
#define SG_LEFT_NS ((int64_t)1000000000)
static bool sg_left_runs(void) {
    int64_t until = 0;
    for (;;) {
        sg_mtx_lock(&sg_tasks_left.m);
        bool runs = sg_tasks_left.count > 0;
        sg_mtx_unlock(&sg_tasks_left.m);
        if (!runs) return false;
        int64_t now = sg_monotonic();
        if (until == 0) until = now + SG_LEFT_NS;
        if (now >= until) return true;
#if defined(_WIN32)
        Sleep(1);
#else
        struct timespec t = { 0, 200000 };
        nanosleep(&t, NULL);
#endif
    }
}
#endif
/* `group.count()`. */
static int64_t sg_tgroup_count(sg_tgroup* g) {
    sg_mtx_lock(&g->m);
    int64_t n = g->count;
    sg_mtx_unlock(&g->m);
    return n;
}
/* Every task of the group is let go (1691): a wait in it that can say so ends. The lock is held. */
static void sg_tgroup_cut_held(sg_tgroup* g) {
    for (sg_task* t = g->first; t; t = t->later) sg_task_cut(t);
}
/* A wait in `whenRoom` or `whenAll`, in the frame of the async function or on the stack of a
   thread: on its token's list while `d.token` is set; `cut` once the token is cancelled. */
typedef struct sg_tgroup_wait {
    sg_delay d;
    sg_tgroup* g;
    sg_cancel* token;
    int64_t until;
    bool all;
    bool told;
    bool thread;
    bool linked;
    bool let_go;
    bool stopped;
    int cut;
    int state;
} sg_tgroup_wait;
/* A cancel, under the clock's lock and the token's: the token has taken the wait off its list already. */
static void sg_tgroup_cancel(sg_delay* d) {
    sg_tgroup_wait* w = (sg_tgroup_wait*)d;
    d->token = NULL;
    __atomic_store_n(&w->cut, 1, __ATOMIC_RELEASE);
    if (w->thread) {
        sg_mtx_lock(&w->g->m);
        sg_sleepers_tell(&w->g->asleep, &w->g->c);
        sg_mtx_unlock(&w->g->m);
    } else {
        SG_WAKE_PAUSE();
        sg_wake(d->job);
    }
}
static void sg_tgroup_wait_init(sg_tgroup_wait* w, sg_tgroup* g, bool all, bool told, sg_cancel* token, bool thread) {
    sg_zero(w, sizeof *w);
    w->d.job = thread ? NULL : sg_job_now;
    w->d.over = sg_tgroup_cancel;
    w->d.at = -1;
    w->g = g;
    w->token = told ? token : NULL;
    w->all = all;
    w->told = told;
    w->thread = thread;
    w->until = all ? 0 : (g->limit > 0 ? g->limit - 1 : INT64_MAX);
    w->state = SG_WAITING;
}
/* The wait goes on the token's list, once; true when the token is cancelled already. */
static bool sg_tgroup_link(sg_tgroup_wait* w) {
    if (!w->token || w->linked) return false;
    w->linked = true;
    return sg_token_link(&w->d, w->token);
}
/* The wait is over: it leaves its token's list. A cancel that is waking it is done before. */
static void sg_tgroup_unlink(sg_tgroup_wait* w) {
    if (w->linked) sg_token_unlink(&w->d, w->token);
}
/* Whether the wait is to stop: its token is cancelled, or the task waiting was let go. */
static inline bool sg_tgroup_stop(sg_tgroup_wait* w) {
    return w->told && (__atomic_load_n(&w->cut, __ATOMIC_ACQUIRE) || sg_cancelled(w->token) || sg_job_cut());
}
/* `await group.whenRoom()`, `await group.whenAll()`, looked at where the wait starts and each time
   the task is woken: SG_OVER once no more than `until` tasks run, SG_CANCELLED when `whenRoom`
   is told to stop first, or when `whenAll` was told to stop and has let its tasks go and seen
   them end (1718). A task let go lets the group's tasks go (1691). */
static bool sg_tgroup_ready(sg_tgroup_wait* w) {
    if (w->state != SG_WAITING) return true;
    sg_tgroup* g = w->g;
    for (;;) {
        bool stop = sg_tgroup_stop(w);
        sg_mtx_lock(&g->m);
        bool done = g->count <= w->until;
        if (!w->all && (done || stop)) {
            if (g->job == sg_job_now) g->job = NULL;
            sg_mtx_unlock(&g->m);
            sg_tgroup_unlink(w);
            w->state = done ? SG_OVER : SG_CANCELLED;
            return true;
        }
        if (!w->let_go && (stop || sg_job_cut())) {
            w->let_go = true;
            sg_tgroup_cut_held(g);
        }
        w->stopped |= stop;
        if (done) {
            if (g->job == sg_job_now) g->job = NULL;
            sg_mtx_unlock(&g->m);
            sg_tgroup_unlink(w);
            w->state = w->stopped ? SG_CANCELLED : SG_OVER;
            return true;
        }
        g->job = sg_job_now;
        g->until = w->until;
        sg_tgroup_ask(g, w->until, SG_AHEAD);
        sg_mtx_unlock(&g->m);
        if (!w->told || !sg_tgroup_link(w)) return false;
        __atomic_store_n(&w->cut, 1, __ATOMIC_RELEASE);
    }
}
static inline void sg_tgroup_start(sg_tgroup_wait* w, sg_tgroup* g, bool all, bool told, sg_cancel* token, const char* loc) {
    sg_tgroup_wait_init(w, g, all, told, token, false);
    if (!sg_tgroup_ready(w)) sg_job_at(w->d.job, loc);
}
/* The same for code that is not async (`group.whenAll().wait()`): the thread sleeps. Gives
   SG_OVER or SG_CANCELLED. */
static int sg_tgroup_block(sg_tgroup* g, bool all, bool told, sg_cancel* token, const char* loc) {
    sg_tgroup_wait w;
    sg_tgroup_wait_init(&w, g, all, told, token, true);
    if (told && sg_tgroup_link(&w)) w.cut = 1;
    sg_mtx_lock(&g->m);
    for (;;) {
        bool stop = told && __atomic_load_n(&w.cut, __ATOMIC_ACQUIRE);
        if (all && stop && !w.let_go) {
            w.let_go = true;
            sg_tgroup_cut_held(g);
        }
        if (g->count <= w.until) {
            w.state = all && stop ? SG_CANCELLED : SG_OVER;
            break;
        }
        if (stop && !all) {
            w.state = SG_CANCELLED;
            break;
        }
        g->sleepers++;
        sg_tgroup_ask(g, w.until, sg_me_gives());
        sg_sleepers_wait(&g->asleep, &g->c, &g->m, loc);
        g->sleepers--;
    }
    sg_mtx_unlock(&g->m);
    sg_tgroup_unlink(&w);
    return w.state;
}
/* The group is let go of: an exit with an error lets its tasks go and waits for them (an async
   function has awaited them before, see `drops`), then it is freed. */
static void sg_tgroup_free(sg_tgroup* g) {
    sg_mtx_destroy(&g->m);
    sg_cnd_destroy(&g->c);
    free(g);
}
static void sg_drop_tgroup(sg_tgroup** p) {
    sg_tgroup* g = *p;
    if (!g) return;
    *p = NULL;
    sg_mtx_lock(&g->m);
    sg_tgroup_cut_held(g);
    while (g->count > 0) {
        g->sleepers++;
        sg_tgroup_ask(g, 0, sg_me_gives());
        sg_sleepers_wait(&g->asleep, &g->c, &g->m, g->at);
        g->sleepers--;
    }
    sg_mtx_unlock(&g->m);
    sg_tgroup_free(g);
}
static inline sg_tgroup* sg_move_tgroup(sg_tgroup** p) { sg_tgroup* g = *p; *p = NULL; return g; }
/* An async function's way out with an error: the group's tasks are let go, and the task waits
   until they have ended (see `drops`). */
static bool sg_tgroup_settled(sg_tgroup* g) {
    sg_mtx_lock(&g->m);
    bool done = g->count == 0;
    g->job = done ? NULL : sg_job_now;
    g->until = 0;
    if (!done) sg_tgroup_ask(g, 0, SG_AHEAD);
    sg_mtx_unlock(&g->m);
    return done;
}
static void sg_tgroup_cut(sg_tgroup* g) {
    sg_mtx_lock(&g->m);
    sg_tgroup_cut_held(g);
    sg_mtx_unlock(&g->m);
}
