/* The lock and the condition of the runtime, `sg_mtx` and `sg_cnd`, on their own. `compiled_locks_alone` puts this after the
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
            sg_mtx_unlock(&b->lock);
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
        sg_mtx_unlock(&uneven_lock);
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
#endif

    sg_mtx_lock(&queue_lock);
    int64_t from = sg_monotonic();
    /* Windows may wake one that nobody told. */
    while (sg_cnd_wait_ns(&has_room, &queue_lock, 3000000)) { }
    if (sg_monotonic() - from < 2000000) hurt("a wait ended before its time");
    sg_mtx_unlock(&queue_lock);
    sg_cnd_destroy(&has_room);
    sg_cnd_destroy(&has_some);
#if !defined(_WIN32)
    if (queue_lock.word || uneven_lock.word || has_room.first || has_some.first) hurt("a lock is left taken");
#endif
    puts("ok");
    return 0;
}
