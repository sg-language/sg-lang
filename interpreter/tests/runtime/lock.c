/* The lock and the condition of the runtime, `sg_mtx` and `sg_cnd`, one thread that waits to be told
   (`sg_sleeper`), and when the clock of delays is woken, on their own. `compiled_locks_alone` puts this after the
   C of a small program, whose `main` it renames, so what runs here is the text every program has. */
#undef main
enum { THREADS = 9, BLOCKS = 1500, ROUNDS = 3000 };
static _Noreturn void hurt(const char* what) {
    fprintf(stderr, "%s\n", what);
    exit(1);
}
static void run_all(sg_thread_body first, int count, sg_thread_body second, int more) {
    sg_thread threads[4 * THREADS];
    for (int i = 0; i < count + more; i++) {
        if (sg_thread_start(&threads[i], i < count ? first : second, (void*)(intptr_t)(i + 1), false) != 0) hurt("no thread");
    }
    for (int i = 0; i < count + more; i++) sg_thread_join(threads[i]);
}

/* A block with its lock, freed by the thread that lets go of it last, right after that gave the lock back: whoever gave it
   back before touches nothing of it any more. */
typedef struct { sg_mtx lock; int left; int sum; } block;
static block* blocks[BLOCKS];
static SG_THREAD_MAIN(lets_go, unused) {
    (void)unused;
    for (int i = 0; i < BLOCKS; i++) {
        block* b = blocks[i];
        for (int k = 0; k < 3; k++) {
            sg_mtx_lock(&b->lock);
            b->sum++;
            /* This thread is still counted among those that have the block. */
            if (k % 2) sg_mtx_unlock(&b->lock);
            else sg_mtx_unlock_kept(&b->lock);
        }
        sg_mtx_lock(&b->lock);
        bool last = --b->left == 0;
        if (last && b->sum != 3 * THREADS) hurt("two had a lock at once");
        sg_mtx_unlock(&b->lock);
        if (last) {
            sg_mtx_destroy(&b->lock);
            memset(b, 0xff, sizeof *b);
            free(b);
        }
    }
    return SG_THREAD_END;
}

/* A queue with room for four, and two conditions; some of the waits have an end. The variables are static and of this file
   alone, which a compiler keeps in registers over a call it holds to leave them as they are: a lock is no such call. */
static sg_mtx queue_lock = SG_MTX_INIT;
static sg_cnd has_room, has_some;
static int queue[4], waiting, giving;
static int64_t given, taken;
static SG_THREAD_MAIN(gives, unused) {
    (void)unused;
    for (int i = 1; i <= ROUNDS; i++) {
        sg_mtx_lock(&queue_lock);
        while (waiting == 4) {
            if (i % 7) sg_cnd_wait(&has_room, &queue_lock);
            else (void)sg_cnd_wait_ns(&has_room, &queue_lock, 20000);
        }
        queue[waiting++] = i;
        given += i;
        sg_cnd_signal(&has_some);
        sg_mtx_unlock(&queue_lock);
    }
    sg_mtx_lock(&queue_lock);
    if (--giving == 0) sg_cnd_broadcast(&has_some);
    sg_mtx_unlock(&queue_lock);
    return SG_THREAD_END;
}
static SG_THREAD_MAIN(takes, unused) {
    (void)unused;
    sg_mtx_lock(&queue_lock);
    for (int i = 0;; i++) {
        while (waiting == 0 && giving) {
            if (i % 5) sg_cnd_wait(&has_some, &queue_lock);
            else (void)sg_cnd_wait_ns(&has_some, &queue_lock, 5000);
        }
        if (waiting == 0) break;
        taken += queue[--waiting];
        sg_cnd_signal(&has_room);
        if (i % 3) {
            sg_mtx_unlock(&queue_lock);
            sg_mtx_lock(&queue_lock);
        }
    }
    sg_mtx_unlock(&queue_lock);
    return SG_THREAD_END;
}

/* A lock held for a moment, and now and then for so long that those that wait sleep; some only try. */
static sg_mtx uneven_lock = SG_MTX_INIT;
static int64_t times;
static SG_THREAD_MAIN(uneven, which) {
    uint32_t x = (uint32_t)(intptr_t)which * 2654435761u;
    for (int i = 0; i < ROUNDS; i++) {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        if (x % 3 == 0) {
            while (!sg_mtx_trylock(&uneven_lock)) sg_yield();
        } else {
            sg_mtx_lock(&uneven_lock);
        }
        times++;
        if (x % 100 == 0) {
            for (int k = 0; k < 4; k++) sg_pause_for(SG_LOOKS);
        }
        if (i % 2) sg_mtx_unlock(&uneven_lock);
        else sg_mtx_unlock_kept(&uneven_lock);
    }
    return SG_THREAD_END;
}

#if !defined(_WIN32)
/* One that takes the lock again as soon as it gave it back does not keep it from one that sleeps. */
static int turns;
static SG_THREAD_MAIN(keeps, unused) {
    (void)unused;
    for (bool on = true; on;) {
        sg_mtx_lock(&uneven_lock);
        for (int k = 0; k < 4; k++) sg_pause_for(SG_LOOKS);
        on = turns > 0;
        sg_mtx_unlock(&uneven_lock);
    }
    return SG_THREAD_END;
}
/* One goes to sleep just as the lock is given back by one that keeps it, after that one's look at the word (`sg_mtx_unlock_kept`):
   it is woken, by that one, for there is nobody else who would, or by another that took the lock meanwhile. */
static sg_mtx kept_lock = SG_MTX_INIT;
static int kept_times;
static SG_THREAD_MAIN(sleeps_late, unused) {
    (void)unused;
    sg_mtx_lock(&kept_lock);
    kept_times++;
    sg_mtx_unlock_kept(&kept_lock);
    return SG_THREAD_END;
}
static void gives_back_late(bool taken_meanwhile) {
    sg_thread late[2];
    int before = kept_times, count = taken_meanwhile ? 2 : 1;
    sg_mtx_lock(&kept_lock);
    for (int i = 0; i < count; i++) {
        if (sg_thread_start(&late[i], sleeps_late, NULL, false) != 0) hurt("no thread");
    }
    while (!sg_mtx_first(__atomic_load_n(&kept_lock.word, __ATOMIC_RELAXED))) sg_yield();
    if (__atomic_fetch_sub(&kept_lock.word, SG_MTX_TAKEN, __ATOMIC_RELEASE) == SG_MTX_TAKEN) hurt("nobody sleeps");
    if (taken_meanwhile) sg_mtx_lock(&kept_lock);
    sg_mtx_unlock_late(&kept_lock);
    if (taken_meanwhile) sg_mtx_unlock_kept(&kept_lock);
    for (int i = 0; i < count; i++) sg_thread_join(late[i]);
    if (kept_times != before + count) hurt("two had a lock that was given back late at once");
}
static SG_THREAD_MAIN(asks, unused) {
    (void)unused;
    for (int i = 0; i < 20; i++) {
        sg_mtx_lock(&uneven_lock);
        turns--;
        sg_mtx_unlock(&uneven_lock);
    }
    return SG_THREAD_END;
}
#endif

/* A thread that waits to be told, on its own stack, which it leaves as soon as it is: its teller touches
   nothing of it after. It is told awake, asleep and as it goes to sleep, and what its teller wrote before
   is there. Every third wait is on the sleeper of the one before, told by two threads at once, which may
   tell it once more than it waits. */
enum { TOLD = 6000 };
typedef struct { sg_sleeper sleeper; int item; int tellers; } told_place;
static told_place* told_places[2];
static void told_pause(int i) {
    for (int k = 0; k < i % 23; k++) sg_pause_for(i % 9);
    if (i % 41 == 0) sg_yield();
}
static SG_THREAD_MAIN(tells, arg) {
    int mine = (int)(intptr_t)arg - 1;
    for (int i = 0; i < TOLD; i++) {
        if (i % 3 != 2 && i % 2 != mine) continue;
        told_place* place;
        while (!(place = __atomic_exchange_n(&told_places[mine], NULL, __ATOMIC_ACQUIRE))) sg_yield();
        told_pause(i + mine);
        (void)__atomic_add_fetch(&place->item, 1, __ATOMIC_RELAXED);
        sg_sleeper_tell(&place->sleeper);
        /* It waits for both of them to be done with it, where there are two. */
        if (i % 3 == 2) (void)__atomic_sub_fetch(&place->tellers, 1, __ATOMIC_RELEASE);
    }
    return SG_THREAD_END;
}
static void told_wait(int i) {
    told_place place = { .item = 0, .tellers = 0 };
    sg_sleeper_init(&place.sleeper);
    if (i % 3 != 2) {
        __atomic_store_n(&told_places[i % 2], &place, __ATOMIC_RELEASE);
        sg_sleeper_wait(&place.sleeper, "lock.c\n");
        if (place.item != 1) hurt("what a teller wrote is not seen");
    } else {
        place.tellers = 2;
        __atomic_store_n(&told_places[0], &place, __ATOMIC_RELEASE);
        __atomic_store_n(&told_places[1], &place, __ATOMIC_RELEASE);
        while (__atomic_load_n(&place.item, __ATOMIC_RELAXED) < 2) sg_sleeper_wait(&place.sleeper, "lock.c\n");
        while (__atomic_load_n(&place.tellers, __ATOMIC_ACQUIRE)) sg_yield();
    }
    sg_sleeper_end(&place.sleeper);
}
static SG_THREAD_MAIN(is_told, unused) {
    (void)unused;
    for (int i = 0; i < TOLD; i++) told_wait(i);
    return SG_THREAD_END;
}

/* The clock of delays sleeps for the first one, and is woken for a sooner one alone. */
static int64_t clock_ended[2];
static void clock_over(sg_delay* d) { (void)__atomic_add_fetch(&clock_ended[d->order % 2], 1, __ATOMIC_SEQ_CST); }
static void clock_put(sg_delay* d, int64_t due) {
    memset(d, 0, sizeof *d);
    d->over = clock_over;
    sg_clock_put_at(d, due, "lock.c\n");
}
/* The clock's lock is held, and let go until its thread sleeps for `due`. */
static void clock_sleeps_for(int64_t due) {
    while (sg_clock_until != due) {
        sg_mtx_unlock(&sg_clock_lock);
        sg_yield();
        sg_mtx_lock(&sg_clock_lock);
    }
}
static void clock_is_left(void) {
    static sg_delay first, later[200], sooner, last;
    int64_t hour = INT64_C(3600) * 1000000000, now = sg_now();
    sg_mtx_lock(&sg_clock_lock);
    clock_put(&first, now + hour);
    clock_sleeps_for(now + hour);
    for (int i = 0; i < 100; i++) {
        clock_put(&later[i], now + hour + i);
        if (sg_clock_until != now + hour) hurt("the clock is woken for a later delay");
    }
    /* The one it sleeps for is let go, and what comes then is first on the clock, but not sooner. */
    sg_heap_remove(&first);
    for (int i = 0; i < 100; i++) sg_heap_remove(&later[i]);
    for (int i = 100; i < 200; i++) {
        clock_put(&later[i], now + 2 * hour);
        if (sg_delays.all[0] != &later[i] || sg_clock_until != now + hour) hurt("the clock is woken though it wakes sooner");
        sg_heap_remove(&later[i]);
    }
    clock_put(&last, now + hour / 2);
    if (sg_clock_until != 0) hurt("the clock is not woken for a sooner delay");
    clock_sleeps_for(now + hour / 2);
    sg_heap_remove(&last);
    if (clock_ended[0] || clock_ended[1]) hurt("a delay ended before its time");
    clock_put(&sooner, sg_now() + 2000000);
    sg_mtx_unlock(&sg_clock_lock);
    while (__atomic_load_n(&clock_ended[0], __ATOMIC_SEQ_CST) + __atomic_load_n(&clock_ended[1], __ATOMIC_SEQ_CST) == 0) sg_yield();
    sg_mtx_lock(&sg_clock_lock);
    if (sg_monotonic() < sooner.due) hurt("a delay ended before its time");
    clock_sleeps_for(INT64_MAX);
    sg_mtx_unlock(&sg_clock_lock);
}

int main(void) {
    for (int i = 0; i < BLOCKS; i++) {
        blocks[i] = malloc(sizeof(block));
        if (!blocks[i]) hurt("no memory");
        sg_mtx_init(&blocks[i]->lock);
        blocks[i]->left = THREADS;
        blocks[i]->sum = 0;
    }
    run_all(lets_go, THREADS, NULL, 0);

    sg_cnd_init_timed(&has_room);
    sg_cnd_init_timed(&has_some);
    giving = THREADS;
    run_all(gives, THREADS, takes, THREADS / 2 + 1);
    if (given != taken || waiting != 0) hurt("the queue lost some");

    run_all(uneven, THREADS, NULL, 0);
    if (times != (int64_t)ROUNDS * THREADS) hurt("two had the uneven lock at once");

#if !defined(_WIN32)
    turns = 20 * 3;
    run_all(keeps, 1, asks, 3);
    for (int i = 0; i < 200; i++) gives_back_late(i % 2);
#endif

    run_all(tells, 2, is_told, 1);
    clock_is_left();

    sg_mtx_lock(&queue_lock);
    int64_t from = sg_monotonic();
    /* Windows may wake one that nobody told. */
    while (sg_cnd_wait_ns(&has_room, &queue_lock, 3000000)) { }
    if (sg_monotonic() - from < 2000000) hurt("a wait ended before its time");
    sg_mtx_unlock(&queue_lock);
    sg_cnd_destroy(&has_room);
    sg_cnd_destroy(&has_some);
#if !defined(_WIN32)
    if (queue_lock.word || uneven_lock.word || kept_lock.word || has_room.first || has_some.first) hurt("a lock is left taken");
#endif
    puts("ok");
    return 0;
}
