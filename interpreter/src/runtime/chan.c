typedef struct sg_chan_wait sg_chan_wait;
/* The lock is in one line of the processor's cache, with what never changes, and what changes under
   it is in the next: those that wait for the lock look at its line again and again, and would take
   the other one from the thread that holds the lock (choice 4108). */
#define SG_CHAN_LINE 64
typedef struct sg_chan {
    sg_mtx m;
    int64_t cap;
    size_t size;
    void (*drop)(void*);
    unsigned char* items;
    _Alignas(SG_CHAN_LINE) int64_t head;
    int64_t len;
    /* Who waits to send and who waits to receive, first come first woken. */
    sg_chan_wait* to_send;
    sg_chan_wait* to_send_last;
    sg_chan_wait* to_receive;
    sg_chan_wait* to_receive_last;
    int64_t senders;
    int64_t receivers;
} sg_chan;
/* One that waits on a channel: a thread (`thread`) or the async task of `d.job`. `d` is what a
   token's cancel ends, on the list of the token while `d.token` is set. `item` is what is sent,
   or where what is received goes; `gave` says how it went: 1 the item went in or came out, 0
   no end of the other kind was left. */
struct sg_chan_wait {
    sg_delay d;
    sg_chan_wait* prev;
    sg_chan_wait* next;
    sg_sleeper* thread;
    sg_chan* chan;
    sg_cancel* token;
    void* item;
    void* dropped;
    bool sends;
    bool listed;
    /* Given a token, so the wait can say it was cancelled: a task let go by an exit with an
       error ends it (1692). */
    bool told;
    /* Put on the token's list once; `d.token` is read only under the clock's lock, since a
       cancel takes it off there. */
    bool linked;
    /* Of a `select` (`SELECT_RUNTIME`): put in the list of its channel in this round, and
       taken out of it by a waker. */
    bool parked;
    bool woke;
    /* What was waited for was done by one of the other kind (`sg_chan_hand`). */
    bool handed;
    /* Put in its list by the first look, and not looked at since (`sg_chan_first`). */
    bool fresh;
    int cut;
    int state;
    int gave;
    union {
        /* Where an async task waits: the place of the panic when every task waits (`sg_awake`). */
        const char* loc;
        /* Of a `select`, which keeps that place itself: whether an arm may still be handed to, one
           word for all its arms. Beside `loc`, since a `select` clears a wait for each arm. */
        int* open;
    };
};
SG_COLD static _Noreturn void sg_chan_huge(int64_t cap, size_t size, const char* loc) {
    sg_panicf(loc, "a channel with room for %lld items of %llu bytes does not fit in memory", (long long)cap, (unsigned long long)size);
}
/* `Channel<T>(cap)`: one block, the header and the ring after it. */
static sg_chan* sg_chan_new(int64_t cap, size_t size, size_t align, void (*drop)(void*), const char* loc) {
    if (cap < 1) sg_panicf(loc, "a channel has room for at least one item, and this is %lld", (long long)cap);
    if (size == 0) size = 1;
    if (align < SG_CHAN_LINE) align = SG_CHAN_LINE;
    size_t front = (sizeof(sg_chan) + align - 1) & ~(align - 1);
    if ((uint64_t)cap > (PTRDIFF_MAX - front) / size) sg_chan_huge(cap, size, loc);
    sg_chan* c = sg_alloc(front + (size_t)cap * size, align);
    if (!c) abort();
    memset(c, 0, sizeof *c);
    sg_mtx_init(&c->m);
    c->receivers = 1;
    c->cap = cap;
    c->size = size;
    c->drop = drop;
    c->items = (unsigned char*)c + front;
    return c;
}
/* (No division: it takes as long as a lock on many processors of x86-64.) */
static inline unsigned char* sg_chan_slot(sg_chan* c, int64_t i) {
    int64_t at = c->head + i;
    return c->items + (size_t)(at < c->cap ? at : at - c->cap) * c->size;
}
/* An item goes in or comes out. Most are one word, which is copied here and not by a call. Where this is put inline for an item of
   four bytes, GCC warns that a word does not fit into it, though none is copied then: it is not shown whose the two addresses are. */
static inline void sg_chan_copy(void* to, const void* from, size_t size) {
#if defined(__GNUC__) && !defined(__clang__)
    __asm__("" : "+r"(to), "+r"(from));
#endif
    if (__builtin_expect(size == 8, 1)) memcpy(to, from, 8);
    else memcpy(to, from, size);
}
/* The mutex is held: the wait goes last in its list. */
static void sg_chan_list(sg_chan* c, sg_chan_wait* w) {
    sg_chan_wait** first = w->sends ? &c->to_send : &c->to_receive;
    sg_chan_wait** last = w->sends ? &c->to_send_last : &c->to_receive_last;
    w->next = NULL;
    w->prev = *last;
    if (*last) (*last)->next = w;
    else *first = w;
    *last = w;
    w->listed = true;
}
static void sg_chan_unlist(sg_chan* c, sg_chan_wait* w) {
    sg_chan_wait** first = w->sends ? &c->to_send : &c->to_receive;
    sg_chan_wait** last = w->sends ? &c->to_send_last : &c->to_receive_last;
    if (w->prev) w->prev->next = w->next;
    else *first = w->next;
    if (w->next) w->next->prev = w->prev;
    else *last = w->prev;
    w->prev = w->next = NULL;
    w->listed = false;
}
/* The mutex is held: the first that waits to send (`sends`) or to receive is taken out of its
   list and woken, or every one of them with `all`. One woken looks at the channel again. */
static void sg_chan_wake(sg_chan* c, bool sends, bool all) {
    for (;;) {
        sg_chan_wait* w = sends ? c->to_send : c->to_receive;
        if (!w) return;
        sg_chan_unlist(c, w);
        if (w->thread) {
            sg_sleeper_tell(w->thread);
        } else {
            SG_WAKE_PAUSE();
            sg_wake(w->d.job);
        }
        if (!all) return;
    }
}
/* The mutex is held: whether the work of a wait may be done for it. Of the arms of a `select` one
   alone may be, and only while all of them wait: the one that closes `open` has that right. */
static inline bool sg_chan_may_hand(sg_chan_wait* w) {
    if (!w->parked) return true;
#ifdef SG_PAUSE_WAKES
    /* Two times of three as if the `select` were still putting its arms in their lists, where it is
       woken in place of being handed to: a moment too short for a test to meet. */
    static uint32_t asked = 0;
    if (__atomic_fetch_add(&asked, 1, __ATOMIC_RELAXED) % 3) return false;
#endif
    int open = 1;
    return __atomic_load_n(w->open, __ATOMIC_RELAXED)
        && __atomic_compare_exchange_n(w->open, &open, 0, false, __ATOMIC_ACQ_REL, __ATOMIC_RELAXED);
}
/* The mutex is held, and the item is where it goes: the wait is over, and the one woken has nothing
   left to do here (choice 4121). `handed` is the last that is touched of the wait: a task that sees
   it goes on without the mutex, and its frame may be gone. */
static void sg_chan_hand(sg_chan* c, sg_chan_wait* w) {
    sg_chan_unlist(c, w);
    w->gave = 1;
    if (w->thread) {
        sg_sleeper_tell(w->thread);
    } else {
        SG_WAKE_PAUSE();
        sg_wake(w->d.job);
    }
    __atomic_store_n(&w->handed, 1, __ATOMIC_RELEASE);
}
/* The mutex is held, and the ring is empty: the item goes to the one that waits for it, if that is
   alone. Of many that wait each would be given one, and the sender would never wait for room: a
   thousand would run at once on every core, in place of a few after each other where they are.
   The item takes no room, so where its sender was woken for room, the next one is told of it. */
static __attribute__((noinline)) bool sg_chan_give(sg_chan* c, void* item) {
    sg_chan_wait* w = c->to_receive;
    if (w->next || !sg_chan_may_hand(w)) return false;
    memcpy(w->item, item, c->size);
    sg_chan_hand(c, w);
    sg_chan_wake(c, true, false);
    return true;
}
/* The mutex is held, and an item was taken out of the ring: that of the first that waits to send
   goes in at the end. Not where another waits to receive: that one would have to be woken as well,
   for the item that went in, and the two would part to two cores. There the one that sends is woken
   alone, and wakes the other as it puts its item in. */
static __attribute__((noinline)) void sg_chan_fill(sg_chan* c) {
    sg_chan_wait* w = c->to_send;
    if (c->to_receive || !sg_chan_may_hand(w)) {
        sg_chan_wake(c, true, false);
        return;
    }
    memcpy(sg_chan_slot(c, c->len), w->item, c->size);
    c->len++;
    sg_chan_hand(c, w);
}
/* Each of the two below stands in two places. GCC makes calls of them, which costs a channel with room
   for many up to 9 in 100; Clang chooses well by itself, and forced it is the slower by 6. */
#if defined(__GNUC__) && !defined(__clang__)
#define SG_CHAN_PART __attribute__((always_inline)) static inline
#else
#define SG_CHAN_PART static inline
#endif
/* The mutex is held: the item goes in, to one that waits or in the ring; false when it is full. */
SG_CHAN_PART bool sg_chan_put(sg_chan* c, void* item) {
    if (c->to_receive && c->len == 0 && sg_chan_give(c, item)) return true;
    if (c->len == c->cap) return false;
    sg_chan_copy(sg_chan_slot(c, c->len), item, c->size);
    c->len++;
    sg_chan_wake(c, false, false);
    return true;
}
/* The mutex is held: the first item comes out; false when there is none. */
SG_CHAN_PART bool sg_chan_take(sg_chan* c, void* item) {
    if (c->len == 0) return false;
    sg_chan_copy(item, sg_chan_slot(c, 0), c->size);
    c->head = c->head + 1 == c->cap ? 0 : c->head + 1;
    c->len--;
    if (c->to_send) sg_chan_fill(c);
    return true;
}
/* A send or a receive the channel lets go on at once, as it does most of them, is done here, before anything is
   made to wait by (choice 4130): whether it was. If not, the mutex stays held. The one that asks has an
   end of the channel, which is there until after the unlock. */
static bool sg_chan_now(sg_chan* c, bool sends, void* item) {
    sg_mtx_lock(&c->m);
    if (!(sends ? c->receivers != 0 && sg_chan_put(c, item) : sg_chan_take(c, item))) return false;
    sg_mtx_unlock_kept(&c->m);
    return true;
}
/* One more end: a `Sender` (`sends`) or one more `Channel`. */
static sg_chan* sg_chan_more(sg_chan* c, bool sends) {
    sg_mtx_lock(&c->m);
    if (sends) c->senders++;
    else c->receivers++;
    sg_mtx_unlock(&c->m);
    return c;
}
/* What is left where the last end is gone, from the item `at` on. */
typedef struct { sg_chan* c; int64_t at; } sg_chan_left;
static inline void sg_chan_items(sg_chan_left* left) {
    sg_chan* c = left->c;
    while (left->at < c->len) c->drop(sg_chan_slot(c, left->at++));
}
/* The block, after the items left by one whose `dispose` panicked (choice 4082). */
static void sg_chan_free(sg_chan_left* left) {
    sg_chan* c = left->c;
#if SG_UNWIND
    sg_chan_items(left);
#endif
    sg_mtx_destroy(&c->m);
    sg_aligned_free(c);
}
/* An end lets go. The last of its kind wakes every one that waits on the other side, which now
   goes on alone; the last of all frees the block and drops what is left in it. */
static void sg_chan_less(sg_chan* c, bool sends) {
    sg_mtx_lock(&c->m);
    int64_t left = sends ? --c->senders : --c->receivers;
    if (left == 0) sg_chan_wake(c, !sends, true);
    bool last = c->senders == 0 && c->receivers == 0;
    sg_mtx_unlock(&c->m);
    if (!last) return;
    sg_chan_left rest __attribute__((cleanup(sg_chan_free))) = { c, c->drop ? 0 : c->len };
    sg_chan_items(&rest);
}
static inline void sg_chan_drop_receiver(sg_chan** p) { sg_chan* c = *p; *p = NULL; if (c) sg_chan_less(c, false); }
static inline void sg_chan_drop_sender(sg_chan** p) { sg_chan* c = *p; *p = NULL; if (c) sg_chan_less(c, true); }
static inline sg_chan* sg_chan_move(sg_chan** p) { sg_chan* c = *p; *p = NULL; return c; }
/* The mutex is held: the send or the receive is done if the channel lets it, and `gave` says how.
   An item no end receives is handed back in `dropped`, to be dropped once the mutex is let go. */
static bool sg_chan_try(sg_chan* c, sg_chan_wait* w) {
    if (w->sends) {
        if (c->receivers == 0) {
            w->gave = 0;
            w->dropped = w->item;
            return true;
        }
        if (!sg_chan_put(c, w->item)) return false;
        w->gave = 1;
        return true;
    }
    if (sg_chan_take(c, w->item)) {
        w->gave = 1;
        return true;
    }
    if (c->senders == 0) {
        w->gave = 0;
        return true;
    }
    return false;
}
/* A cancel, under the clock's lock: the token has taken the wait off its list already. */
static void sg_chan_cut(sg_delay* d) {
    sg_chan_wait* w = (sg_chan_wait*)d;
    d->token = NULL;
    __atomic_store_n(&w->cut, 1, __ATOMIC_RELEASE);
    if (w->thread) {
        sg_sleeper_tell(w->thread);
    } else {
        SG_WAKE_PAUSE();
        sg_wake(d->job);
    }
}
static void sg_chan_wait_init(sg_chan_wait* w, sg_chan* c, bool sends, void* item, sg_cancel* token, sg_sleeper* thread) {
    sg_zero(w, sizeof *w);
    w->d.job = thread ? NULL : sg_job_now;
    w->d.over = sg_chan_cut;
    w->d.at = -1;
    w->thread = thread;
    w->chan = c;
    w->token = token;
    w->item = item;
    w->sends = sends;
    w->state = SG_WAITING;
}
/* The mutex is held, and the channel cannot let the wait go on: true when the token is
   cancelled, otherwise the wait is on the token's list (once) and in the channel's. */
/* The wait goes on the list of its token, once: true when the token is cancelled already. */
static bool sg_chan_link(sg_chan_wait* w) {
    w->linked = true;
    sg_mtx_lock(&sg_clock_lock);
    bool cancelled = w->token->cancelled;
    if (!cancelled) {
        sg_mtx_lock(&w->token->lock);
        w->d.token = w->token;
        w->d.prev = NULL;
        w->d.next = w->token->first;
        if (w->token->first) w->token->first->prev = &w->d;
        w->token->first = &w->d;
        sg_mtx_unlock(&w->token->lock);
    }
    sg_mtx_unlock(&sg_clock_lock);
    return cancelled;
}
static bool sg_chan_park(sg_chan* c, sg_chan_wait* w) {
    if (__atomic_load_n(&w->cut, __ATOMIC_ACQUIRE)) return true;
    if (w->told && !w->thread && sg_job_cut()) return true;
    if (w->token && !w->linked && sg_chan_link(w)) return true;
    sg_chan_list(c, w);
    return false;
}
/* The wait is over: it leaves its token's list, and an item that no end received is dropped. */
static void sg_chan_done(sg_chan_wait* w) {
    if (w->linked) {
        sg_mtx_lock(&sg_clock_lock);
        sg_delay* d = &w->d;
        if (d->token) {
            sg_mtx_lock(&d->token->lock);
            if (d->prev) d->prev->next = d->next;
            else d->token->first = d->next;
            if (d->next) d->next->prev = d->prev;
            sg_mtx_unlock(&d->token->lock);
            d->token = NULL;
        }
        sg_mtx_unlock(&sg_clock_lock);
    }
    if (w->dropped && w->chan->drop) w->chan->drop(w->dropped);
}
/* `send` and `receive` on a thread: 1 or 0 as `gave` says, -1 when the token is cancelled
   first. A channel that lets the wait go on is not left for a cancel. A sent item the channel
   does not take is dropped. */
static int sg_chan_block(sg_chan* c, bool sends, void* item, sg_cancel* token, const char* loc) {
    if (sg_chan_now(c, sends, item)) return 1;
    sg_sleeper s;
    sg_chan_wait w;
    sg_chan_wait_init(&w, c, sends, item, token, &s);
    bool slept = false;
    int result;
    for (;;) {
        if (sg_chan_try(c, &w)) {
            result = w.gave;
            break;
        }
        if (!slept) {
            sg_sleeper_init(&s);
            slept = true;
        }
        /* From the second round on the wait is on its token's list: a cancel that comes before this
           thread waits again tells the sleeper, which then does not wait, and `sg_chan_park` sees it. */
        if (sg_chan_park(c, &w)) {
            result = -1;
            w.dropped = sends ? item : NULL;
            break;
        }
        sg_mtx_unlock(&c->m);
        sg_sleeper_wait(&s, loc);
        sg_mtx_lock(&c->m);
        if (w.handed) {
            result = w.gave;
            break;
        }
        if (w.listed) sg_chan_unlist(c, &w);
    }
    sg_mtx_unlock(&c->m);
    sg_chan_done(&w);
    if (slept) {
        sg_sleeper_end(&s);
    }
    return result;
}
static inline int sg_chan_send(sg_chan* c, void* item, sg_cancel* token, const char* loc) { return sg_chan_block(c, true, item, token, loc); }
static inline int sg_chan_receive(sg_chan* c, void* out, sg_cancel* token, const char* loc) { return sg_chan_block(c, false, out, token, loc); }
/* `await sender.sendAsync(item)`, `await channel.receiveAsync()`, in the frame of the async
   function: the work is looked at where it starts (`sg_chan_start`) and each time the task is woken
   (`sg_chan_ready`), until it is done (SG_OVER, with `gave`) or cancelled (SG_CANCELLED). The first of
   the two below has the mutex, and lets go of it. */
static bool sg_chan_look_held(sg_chan_wait* w) {
    sg_chan* c = w->chan;
    bool done = true;
    if (w->handed || sg_chan_try(c, w)) {
        w->state = SG_OVER;
    } else if (sg_chan_park(c, w)) {
        w->state = SG_CANCELLED;
        w->dropped = w->sends ? w->item : NULL;
    } else {
        done = false;
    }
    sg_mtx_unlock_kept(&c->m);
    if (done) sg_chan_done(w);
    else sg_job_waits(w->d.job, w->loc);
    return done;
}
static bool sg_chan_look(sg_chan_wait* w) {
    sg_chan* c = w->chan;
    sg_mtx_lock(&c->m);
    if (w->listed) sg_chan_unlist(c, w);
    return sg_chan_look_held(w);
}
/* The task asks whether its wait is over right after the look that put it in the list. Unless one woke
   it meanwhile a second look would see the same, so it waits at once; a wake that comes after this has
   the task run again (choice 4122). */
static inline bool sg_chan_first(bool* fresh, sg_task* job) {
    if (!*fresh) return false;
    *fresh = false;
    return __atomic_load_n(&job->state, __ATOMIC_ACQUIRE) == SG_RUNNING;
}
static bool sg_chan_ready(sg_chan_wait* w) {
    if (w->state != SG_WAITING) return true;
    if (sg_chan_first(&w->fresh, w->d.job)) return false;
    if (!__atomic_load_n(&w->handed, __ATOMIC_ACQUIRE)) return sg_chan_look(w);
    w->state = SG_OVER;
    sg_chan_done(w);
    return true;
}
__attribute__((noinline)) static void sg_chan_start_wait(sg_chan_wait* w, sg_chan* c, bool sends, void* item, bool told, sg_cancel* token, const char* loc) {
    sg_chan_wait_init(w, c, sends, item, token, NULL);
    w->told = told;
    w->loc = loc;
    w->fresh = !sg_chan_look_held(w);
}
/* Of a wait that is over at once only how it went is written, and nothing else is read. */
static inline void sg_chan_start(sg_chan_wait* w, sg_chan* c, bool sends, void* item, bool told, sg_cancel* token, const char* loc) {
    if (__builtin_expect(sg_chan_now(c, sends, item), 1)) {
        w->state = SG_OVER;
        w->gave = 1;
        return;
    }
    sg_chan_start_wait(w, c, sends, item, told, token, loc);
}
