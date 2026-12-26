/* The threads of `Task.run`, `sg_spare`, on their own: those that wait for the next task, and the tasks that wait for a
   core. `compiled_spare_threads` puts this after the C of a small program, whose `main` it renames. Built with a short
   `SG_SPARE_NS` (`ENDS_SOON`) the threads end all the time, just as a task is given to them; built without it none ends, so
   how many there are is known. With `NO_LOOK` the clock's thread never looks at the tasks that keep a core, so all that
   lets others on is a sleep the runtime sees; with a very short `SG_TASKS_LOOK` it takes cores away all the time. */
#undef main
enum { MANY = 40, ROUNDS = 25 };
#ifndef NO_LOOK
#define NO_LOOK 0
#endif
static _Noreturn void hurt(const char* what) {
    fprintf(stderr, "%s\n", what);
    exit(1);
}
static void rest(int64_t ns) {
#if defined(_WIN32)
    Sleep((DWORD)((ns + 999999) / 1000000));
#else
    struct timespec t = { (time_t)(ns / 1000000000), (long)(ns % 1000000000) };
    nanosleep(&t, NULL);
#endif
}
/* The spare threads now, and how many of them are asleep. */
static int spares(int* asleep) {
    int n = 0, sleeping = 0;
    sg_core_mtx_lock(&sg_spares_lock);
    for (sg_spare* s = sg_spares; s; s = s->below) {
        if ((s->below && s->below->above != s) || !s->listed || s->task) hurt("the list is broken");
        n++;
        if (s->asleep) sleeping++;
    }
    sg_core_mtx_unlock(&sg_spares_lock);
    if (asleep) *asleep = sleeping;
    return n;
}
/* Until so many are left, each asleep: for ten seconds at most. (At most one for each core sleeps.) */
static void settles(int count, const char* what) {
    for (int i = 0; i < 10000; i++) {
        int asleep;
        if (spares(&asleep) == count && asleep == count) return;
        rest(1000000);
    }
    hurt(what);
}

/* Once every task has ended only `main` is awake (its core may have been taken from it), none waits for one, and the count of what is awake is what it was. */
static void balanced(const char* what) {
    for (int i = 0; i < 10000; i++) {
        if (__atomic_load_n(&sg_awake, __ATOMIC_SEQ_CST) == __atomic_load_n(&sg_me.counts, __ATOMIC_SEQ_CST) && !__atomic_load_n(&sg_tasks_waiting, __ATOMIC_SEQ_CST)) return;
        rest(1000000);
    }
    fprintf(stderr, "%lld cores, %lld awake\n", (long long)(sg_awake >> 32), (long long)(uint32_t)sg_awake);
    hurt(what);
}

/* A task that counts the threads there were: each says once that it is new. */
typedef struct { sg_task head; int64_t from; int64_t gives; } work;
static int64_t threads_met;
static _Thread_local bool met;
static void counted(void) {
    if (met) return;
    met = true;
    __atomic_add_fetch(&threads_met, 1, __ATOMIC_RELAXED);
}
static void adds_one(sg_task* t) {
    counted();
    ((work*)t)->gives = ((work*)t)->from + 1;
}
static void starts(work* w, void (*run)(sg_task*), int64_t from) {
    w->from = from;
    w->gives = -1;
    sg_task_start(&w->head, run, "work", "spare.c\n");
}
static int64_t ends(work* w) {
    sg_task_join(&w->head, NULL);
    int64_t gave = w->gives;
    /* The block is the waiter's now: the thread that ran the task touches nothing of it any more. */
    memset(w, 0xff, sizeof *w);
    return gave;
}

/* Tasks that go on only once all of them run, so each needs a thread of its own at once. The runtime sees the sleep of
   `sees_all`, and that of `waits_for_all` only by the time of the processor its thread does not use. */
static sg_mtx gate = SG_MTX_INIT;
static sg_cnd open_ = SG_CND_INIT;
static sg_sleepers sleepers;
static int inside, awaited = MANY;
static void waits_for_all(sg_task* t) {
    counted();
    sg_mtx_lock(&gate);
    if (++inside == awaited) sg_cnd_broadcast(&open_);
    while (inside < awaited) sg_cnd_wait(&open_, &gate);
    sg_mtx_unlock(&gate);
    ((work*)t)->gives = ((work*)t)->from + 1;
}
static void sees_all(sg_task* t) {
    counted();
    sg_mtx_lock(&gate);
    if (++inside == awaited) sg_sleepers_tell(&sleepers, &open_);
    while (inside < awaited) sg_sleepers_wait(&sleepers, &open_, &gate, "spare.c\n");
    sg_mtx_unlock(&gate);
    ((work*)t)->gives = ((work*)t)->from + 1;
}

/* Tasks that compute, and count how many of them do at once. */
static int at_once, most_at_once;
static void computes(sg_task* t) {
    counted();
    int now = __atomic_add_fetch(&at_once, 1, __ATOMIC_SEQ_CST), most = __atomic_load_n(&most_at_once, __ATOMIC_SEQ_CST);
    while (now > most && !__atomic_compare_exchange_n(&most_at_once, &most, now, false, __ATOMIC_SEQ_CST, __ATOMIC_SEQ_CST)) {}
    uint64_t x = (uint64_t)((work*)t)->from;
    for (int i = 0; i < 20000; i++) x = x * 6364136223846793005u + 1442695040888963407u;
    __atomic_sub_fetch(&at_once, 1, __ATOMIC_SEQ_CST);
    ((work*)t)->gives = ((work*)t)->from + 1 + (int64_t)(x == 1);
}
/* Tasks that compute for 40 ms of the processor (some 25 on Windows), however many threads want it. */
static void computes_long(sg_task* t) {
    int now = __atomic_add_fetch(&at_once, 1, __ATOMIC_SEQ_CST), most = __atomic_load_n(&most_at_once, __ATOMIC_SEQ_CST);
    while (now > most && !__atomic_compare_exchange_n(&most_at_once, &most, now, false, __ATOMIC_SEQ_CST, __ATOMIC_SEQ_CST)) {}
    sg_used_of of;
    sg_used_begin(&of);
    int64_t from = sg_used(of);
    uint64_t x = (uint64_t)((work*)t)->from;
    while (sg_used(of) - from < 80 * (int64_t)SG_USED_LITTLE) {
        for (int i = 0; i < 20000; i++) x = x * 6364136223846793005u + 1442695040888963407u;
    }
    sg_used_end(&of);
    __atomic_sub_fetch(&at_once, 1, __ATOMIC_SEQ_CST);
    ((work*)t)->gives = ((work*)t)->from + 1 + (int64_t)(x == 1);
}
#if defined(__APPLE__)
/* The priority the system gives this thread, before it takes off what the thread has used. */
static int place(void) {
    int out[28];
    unsigned count = 28;
    return sg_thread_info(pthread_mach_thread_np(pthread_self()), 5 /* THREAD_EXTENDED_INFO */, out, &count) == 0 ? out[10] : -1;
}
static int usual_place;
static void has_place(sg_task* t) { ((work*)t)->gives = place(); }
#endif
/* Tasks that turn round and round until `said`, which the last one started sets. */
static int said;
static void turns_round(sg_task* t) {
    while (!__atomic_load_n(&said, __ATOMIC_RELAXED)) sg_pause();
    ((work*)t)->gives = ((work*)t)->from + 1;
}
static void says(sg_task* t) {
    __atomic_store_n(&said, 1, __ATOMIC_RELAXED);
    ((work*)t)->gives = ((work*)t)->from + 1;
}

/* A task that starts others, itself on a thread that was used before. */
static void starts_more(sg_task* t) {
    counted();
    int64_t from = ((work*)t)->from, sum = 0;
    work own[3];
    for (int i = 0; i < 3; i++) starts(&own[i], from > 0 ? starts_more : adds_one, from - 1);
    for (int i = 0; i < 3; i++) sum += ends(&own[i]);
    ((work*)t)->gives = sum;
}

/* Tasks that come about when the threads that wait for them give up. */
static void one_after_another(sg_task* t) {
    counted();
    int64_t seed = ((work*)t)->from, sum = 0;
    for (int i = 0; i < 300; i++) {
        work own;
        starts(&own, adds_one, i);
        sum += ends(&own) - i;
        seed = (seed * 1103515245 + 12345) & 0x7fffffff;
        rest(seed % (2 * (SG_SPARE_NS < 1000000 ? SG_SPARE_NS : 1000)));
    }
    ((work*)t)->gives = sum;
}

/* A task that needs `from` blocks of 256 KB of its stack. (With the address kept nowhere a compiler makes a few single
   bytes of the block, and the stack stays shallow.) */
static volatile uintptr_t lowest;
__attribute__((noinline)) static int64_t deeper(int64_t left) {
    volatile char room[256 << 10];
    lowest = (uintptr_t)room;
    for (size_t i = 0; i < sizeof room; i += 4096) room[i] = (char)left;
    return left <= 1 ? 1 : deeper(left - 1) + (room[4096] == (char)left);
}
static void goes_deep(sg_task* t) { ((work*)t)->gives = deeper(((work*)t)->from); }

/* A task that somebody waits for starts at once, also while every core has a task without an end and the clock's
   thread takes none away (`NO_LOOK`), and nothing that nobody waits for starts with it. */
#if NO_LOOK
enum { FEW = 10 };
static int64_t told_of;
static sg_sleeper listener;
static void tells(sg_task* t) {
    ((work*)t)->gives = ((work*)t)->from + 1;
    __atomic_add_fetch(&told_of, 1, __ATOMIC_SEQ_CST);
    sg_sleeper_tell(&listener);
}
static void adds_up(sg_task* t) { __atomic_add_fetch(&told_of, ((work*)t)->from, __ATOMIC_SEQ_CST); }
/* A task that waits for others in each of the ways, on a thread of `Task.run`. */
static void waits_every_way(sg_task* t);
static void every_way(void) {
    work own[FEW];
    for (int i = 0; i < 100; i++) {
        starts(&own[0], adds_one, i);
        if (ends(&own[0]) != i + 1) hurt("a task asked for gave something else");
    }
    /* The first of several, while the others wait in the line. */
    for (int i = 0; i < FEW; i++) starts(&own[i], adds_one, i);
    for (int i = 0; i < FEW; i++) {
        if (ends(&own[i]) != i + 1) hurt("a task asked for before others gave something else");
    }
    /* `Task.whenAll` and `Task.whenAny`. */
    for (int any = 0; any < 2; any++) {
        sg_group* group = NULL;
        void* list[FEW];
        int64_t sum = 0;
        for (int i = 0; i < FEW; i++) {
            starts(&own[i], adds_one, i);
            list[i] = &own[i].head;
            sg_group_add(&group, &own[i].head);
        }
        if (!any) sg_group_park_all(group, list, FEW, "spare.c\n");
        for (int left = FEW; any && left > 0; left--) {
            sg_task* ended = sg_group_park_any(group, list, left, "spare.c\n");
            int at = 0;
            while (list[at] != ended) at++;
            memmove(&list[at], &list[at + 1], (size_t)(left - at - 1) * sizeof list[0]);
        }
        for (int i = 0; i < FEW; i++) sum += ends(&own[i]);
        if (sum != FEW * (FEW + 1) / 2) hurt("the tasks of a list gave something else");
        sg_group_free(group);
    }
}
static void waits_every_way(sg_task* t) {
    every_way();
    ((work*)t)->gives = ((work*)t)->from + 1;
}
static void asked_for(void) {
    int cores = sg_cores();
    work* holds = calloc((size_t)cores, sizeof *holds);
    work* behind = calloc(MANY, sizeof *behind);
    if (!holds || !behind) hurt("no memory");
    __atomic_store_n(&said, 0, __ATOMIC_RELAXED);
    for (int i = 0; i < cores; i++) starts(&holds[i], turns_round, i);
    for (int i = 0; i < MANY; i++) starts(&behind[i], adds_one, i);
#if defined(__APPLE__)
    /* Its thread runs before those that hold the cores. */
    work before;
    starts(&before, has_place, 0);
    if (ends(&before) != usual_place + 1) hurt("a task asked for while every core was held had no place before the others");
#endif
    every_way();
    work own[FEW];
    starts(&own[0], waits_every_way, 1);
    if (ends(&own[0]) != 2) hurt("a task that waits in every way gave something else");
    /* A `TaskGroup`, which frees its tasks. */
    told_of = 0;
    sg_tgroup* group = sg_tgroup_new(false, 0, "spare.c\n");
    for (int i = 0; i < FEW; i++) {
        work* w = malloc(sizeof *w);
        if (!w) hurt("no memory");
        w->head.block = 0;
        starts(w, adds_up, i);
        sg_tgroup_add(group, &w->head);
    }
    (void)sg_tgroup_block(group, true, false, NULL, "spare.c\n");
    if (told_of != FEW * (FEW - 1) / 2) hurt("the tasks of a group did something else");
    sg_tgroup_free(group);
    sg_core_mtx_lock(&sg_spares_lock);
    int still = 0;
    for (sg_task* t = sg_line_all.first; t; t = t->next) still += t->run == adds_one;
    if (still != MANY || sg_line_asked.first) hurt("tasks nobody waited for did not wait their turn");
    sg_core_mtx_unlock(&sg_spares_lock);
    /* Whoever waits for something other than a task gives its place to those it started, the last one first; it may sleep
       once more while the last of these ends, and ask for one of the others too. */
    told_of = 0;
    sg_sleeper_init(&listener);
    for (int i = 0; i < FEW; i++) starts(&own[i], tells, i);
    while (__atomic_load_n(&told_of, __ATOMIC_SEQ_CST) < FEW) sg_sleeper_wait(&listener, "spare.c\n");
    for (int i = 0; i < FEW; i++) {
        if (ends(&own[i]) != i + 1) hurt("a task that tells gave something else");
    }
    sg_sleeper_end(&listener);
    __atomic_store_n(&said, 1, __ATOMIC_RELAXED);
    for (int i = 0; i < cores; i++) {
        if (ends(&holds[i]) != i + 1) hurt("a task that held a core gave something else");
    }
    for (int i = 0; i < MANY; i++) {
        if (ends(&behind[i]) != i + 1) hurt("a task that waited its turn gave something else");
    }
    free(holds);
    free(behind);
    balanced("the count is off after tasks asked for");
    if (sg_tasks_ahead) hurt("a task still counts as ahead of its turn");
}
/* One that is asked for runs ahead of its turn while a core has a task nobody waits for, and has its turn once somebody
   waits for all of them (choice 4133), or as soon as one that nobody waits for has a core again. */
static int64_t let_go;
static int held;
static void stays(sg_task* t) {
    __atomic_add_fetch(&held, 1, __ATOMIC_SEQ_CST);
    while (__atomic_load_n(&let_go, __ATOMIC_SEQ_CST) <= ((work*)t)->from) rest(100000);
    ((work*)t)->gives = ((work*)t)->from + 1;
}
static void in_turn(void) {
    int cores = sg_cores();
    work* holds = calloc((size_t)cores, sizeof *holds);
    if (!holds) hurt("no memory");
    let_go = held = 0;
    /* `main` lets go of its core, as at a look: nobody waits for `main`. */
    __atomic_sub_fetch(&sg_awake, __atomic_exchange_n(&sg_me.counts, 1, __ATOMIC_SEQ_CST) - 1, __ATOMIC_SEQ_CST);
    for (int i = 0; i < cores; i++) starts(&holds[i], stays, i);
    while (__atomic_load_n(&held, __ATOMIC_SEQ_CST) < cores) rest(100000);
    for (int i = 0; i < cores - 1; i++) __atomic_store_n(&holds[i].head.waited, true, __ATOMIC_RELAXED);
    work own;
    starts(&own, adds_one, 1);
    if (!sg_task_ask(&own.head, SG_AHEAD) || own.head.state != SG_AHEAD) hurt("a task asked for did not go before one that nobody waits for");
    if (ends(&own) != 2) hurt("a task ahead of its turn gave something else");
    __atomic_store_n(&holds[cores - 1].head.waited, true, __ATOMIC_RELAXED);
    starts(&own, adds_one, 2);
    if (!sg_task_ask(&own.head, SG_AHEAD) || __atomic_load_n(&own.head.state, __ATOMIC_SEQ_CST) != SG_ASKED) hurt("a task went before others that somebody waits for too");
    /* The first core that is free is its own. */
    __atomic_store_n(&let_go, 1, __ATOMIC_SEQ_CST);
    while (__atomic_load_n(&own.head.waiter, __ATOMIC_ACQUIRE) != SG_ENDED) rest(100000);
    if (own.head.state != SG_CORE || ends(&own) != 3) hurt("a task in its turn gave something else");
    /* The free core goes to `alone`, that nobody waits for, and the next to one asked for; then one more core goes to
       `older`, which nobody waits for either and was started before `own`: that need not wait for its end. */
    work alone, older;
    starts(&alone, stays, cores);
    while (__atomic_load_n(&held, __ATOMIC_SEQ_CST) < cores + 1) rest(100000);
    __atomic_store_n(&alone.head.waited, true, __ATOMIC_RELAXED);
    starts(&older, stays, cores);
    starts(&own, adds_one, 3);
    if (!sg_task_ask(&own.head, SG_AHEAD) || __atomic_load_n(&own.head.state, __ATOMIC_SEQ_CST) != SG_ASKED) hurt("a task went before others that somebody waits for, with one behind it that nobody does");
    __atomic_store_n(&let_go, 2, __ATOMIC_SEQ_CST);
    if (cores == 1) __atomic_store_n(&let_go, cores + 1, __ATOMIC_SEQ_CST);
    while (__atomic_load_n(&own.head.waiter, __ATOMIC_ACQUIRE) != SG_ENDED) rest(100000);
    if (cores > 1 && own.head.state != SG_AHEAD) hurt("a task asked for waited for the end of one that nobody waits for");
    if (ends(&own) != 4) hurt("a task that went as another began gave something else");
    __atomic_store_n(&let_go, cores + 1, __ATOMIC_SEQ_CST);
    if (ends(&alone) != cores + 1 || ends(&older) != cores + 1) hurt("a task that nobody waited for gave something else");
    for (int i = 0; i < cores; i++) {
        if (ends(&holds[i]) != i + 1) hurt("a task that somebody waited for gave something else");
    }
    free(holds);
    balanced("the count is off after tasks in their turn");
}
/* A thread that was given its task and has had no core since keeps its place at a look (choice 4340), which takes that of the
   others, whose tasks only wait. */
static void not_begun(void) {
    int cores = sg_cores();
    work* holds = calloc((size_t)cores, sizeof *holds);
    work* behind = calloc(MANY, sizeof *behind);
    if (!holds || !behind) hurt("no memory");
    let_go = held = 0;
    __atomic_sub_fetch(&sg_awake, __atomic_exchange_n(&sg_me.counts, 1, __ATOMIC_SEQ_CST) - 1, __ATOMIC_SEQ_CST);
    for (int i = 0; i < cores; i++) starts(&holds[i], stays, i);
    while (__atomic_load_n(&held, __ATOMIC_SEQ_CST) < cores) rest(100000);
    for (int i = 0; i < MANY; i++) starts(&behind[i], adds_one, i);
    sg_spare* one = NULL;
    sg_core_mtx_lock(&sg_spares_lock);
    for (sg_spare* s = sg_runners; s; s = s->below) {
        if (s != &sg_main_spare) one = s;
    }
    if (!one) hurt("no thread has a task");
    __atomic_store_n(&one->begun, false, __ATOMIC_RELAXED);
    sg_core_mtx_unlock(&sg_spares_lock);
    /* (The second look is the first that sees a thread stay where it was. One seen just as it is awake counts as one that computes, so there may be more.) */
    for (int i = 0; i < 3 || (cores > 1 && __atomic_load_n(&sg_tasks_waiting, __ATOMIC_SEQ_CST)); i++) {
        if (i == 10000) hurt("the looks left every core to tasks that only wait");
        (void)sg_tasks_look();
        if (__atomic_load_n(&one->me->counts, __ATOMIC_ACQUIRE) != SG_A_CORE + 1) hurt("a look took the core of a thread that has not begun its task");
        rest(1000000);
    }
    __atomic_store_n(&one->begun, true, __ATOMIC_RELAXED);
    __atomic_store_n(&let_go, cores, __ATOMIC_SEQ_CST);
    for (int i = 0; i < cores; i++) {
        if (ends(&holds[i]) != i + 1) hurt("a task that held a core gave something else");
    }
    for (int i = 0; i < MANY; i++) {
        if (ends(&behind[i]) != i + 1) hurt("a task behind one that has not begun gave something else");
    }
    free(holds);
    free(behind);
    balanced("the count is off after a thread that had not begun");
}
#if !defined(_WIN32)
/* Tasks that each wait in C for less than the time between two looks give their cores on, though no look finds one of them
   twice, and are counted among those that wait while a task beside them computes and has its core (choice 4362). What
   else the machine does may hide it from a look, so a round that does not show it is followed by another. */
static int naps_over;
static void naps(sg_task* t) {
    if (!__atomic_load_n(&naps_over, __ATOMIC_RELAXED)) rest(10000000);
    ((work*)t)->gives = ((work*)t)->from + 1;
}
static void computes_on(sg_task* t) {
    __atomic_add_fetch(&held, 1, __ATOMIC_SEQ_CST);
    while (!__atomic_load_n(&said, __ATOMIC_RELAXED)) sg_pause();
    ((work*)t)->gives = ((work*)t)->from + 1;
}
/* A look from a thread that has no task, as the clock's: `main` sees itself awake each time, and on macOS counts as one that
   computes beside the others for it. */
static void* looks(void* next) {
    *(int64_t*)next = sg_tasks_look();
    return NULL;
}
static int64_t look_aside(void) {
    int64_t next = 0;
    pthread_t by;
    if (pthread_create(&by, NULL, looks, &next) || pthread_join(by, NULL)) hurt("no thread to look");
    return next;
}
static void short_waits(void) {
    int cores = sg_cores(), many = 8 * cores;
    if (cores < 2) return;
    work* short_ones = calloc((size_t)many, sizeof *short_ones);
    if (!short_ones) hurt("no memory");
    bool found = false;
    for (int round = 0; !found; round++) {
        if (round == 60) hurt("calls of C that wait for a short time were not seen to wait beside a task that computes");
        held = said = naps_over = 0;
        /* (Nothing waits for a core, and nothing computes without one: the quick looks begin anew.) */
        for (int i = 0; look_aside(); i++) {
            if (i == 10000) hurt("the looks go on with no task there");
            rest(1000000);
        }
        __atomic_sub_fetch(&sg_awake, __atomic_exchange_n(&sg_me.counts, 1, __ATOMIC_SEQ_CST) - 1, __ATOMIC_SEQ_CST);
        work on;
        starts(&on, computes_on, 0);
        while (!__atomic_load_n(&held, __ATOMIC_SEQ_CST)) rest(100000);
        for (int i = 0; i < many; i++) starts(&short_ones[i], naps, i);
        for (int look = 0; look < 5 && !found; look++) {
            (void)look_aside();
            sg_core_mtx_lock(&sg_spares_lock);
            sg_spare* s = on.head.on;
            found = sg_tasks_seen > 0 && s && __atomic_load_n(&s->me->counts, __ATOMIC_ACQUIRE) == SG_A_CORE + 1;
            sg_core_mtx_unlock(&sg_spares_lock);
            if (!found) rest(12000000);
        }
        __atomic_store_n(&naps_over, 1, __ATOMIC_RELAXED);
        __atomic_store_n(&said, 1, __ATOMIC_RELAXED);
        for (int i = 0; i < many; i++) {
            if (ends(&short_ones[i]) != i + 1) hurt("a task that waits for a short time gave something else");
        }
        if (ends(&on) != 1) hurt("a task that computes beside others gave something else");
        balanced("the count is off after tasks that wait for a short time");
    }
    free(short_ones);
}
#endif
/* The first task of a line that was empty is counted anew: what was seen of those before it, which may only have waited, had as
   many of these start at once (choice 4361). The clock's thread does not look here, so nothing else clears the count. */
static void line_begins(void) {
    int cores = sg_cores();
    work* holds = calloc((size_t)cores, sizeof *holds);
    if (!holds) hurt("no memory");
    let_go = held = 0;
    __atomic_sub_fetch(&sg_awake, __atomic_exchange_n(&sg_me.counts, 1, __ATOMIC_SEQ_CST) - 1, __ATOMIC_SEQ_CST);
    for (int i = 0; i < cores; i++) starts(&holds[i], stays, i);
    while (__atomic_load_n(&held, __ATOMIC_SEQ_CST) < cores) rest(100000);
    sg_core_mtx_lock(&sg_spares_lock);
    if (sg_tasks_waiting) hurt("a task waits for a core that nobody started");
    sg_tasks_seen = 100;
    sg_core_mtx_unlock(&sg_spares_lock);
    work first;
    starts(&first, adds_one, 0);
    sg_core_mtx_lock(&sg_spares_lock);
    int seen = sg_tasks_seen;
    sg_core_mtx_unlock(&sg_spares_lock);
    if (seen) hurt("the first task of a line was taken for one of those before it, which only waited");
    __atomic_store_n(&let_go, cores, __ATOMIC_SEQ_CST);
    for (int i = 0; i < cores; i++) {
        if (ends(&holds[i]) != i + 1) hurt("a task that held a core gave something else");
    }
    if (ends(&first) != 1) hurt("the first task of a line gave something else");
    free(holds);
    balanced("the count is off after the first task of a line");
}
#endif

int main(void) {
    SG_LIVE_MAIN();
#if defined(__APPLE__)
    usual_place = place();
#endif
    static work all[MANY];
    for (int i = 0; i < 2000; i++) {
        work own;
        starts(&own, adds_one, i);
        if (ends(&own) != i + 1) hurt("a task gave something else");
    }
#ifndef ENDS_SOON
    if (threads_met != 1) hurt("one task after another took more than one thread");
#endif
    balanced("the count is off after one task after another");
    for (int round = 0; round < ROUNDS; round++) {
        inside = 0;
        for (int i = 0; i < MANY; i++) starts(&all[i], NO_LOOK || round % 2 ? sees_all : waits_for_all, i);
        for (int i = 0; i < MANY; i++) {
            if (ends(&all[i]) != i + 1) hurt("a task that waits for the others gave something else");
        }
    }
    balanced("the count is off after tasks that wait for each other");
    for (int round = 0; round < ROUNDS; round++) {
        for (int i = 0; i < MANY; i++) starts(&all[i], computes, i);
        for (int i = 0; i < MANY; i++) {
            if (ends(&all[i]) != i + 1) hurt("a task that computes gave something else");
        }
    }
    balanced("the count is off after tasks that compute");
#if NO_LOOK
    /* One more in the place of `main`, which waits. */
    if (most_at_once > sg_cores() + 1) hurt("more tasks computed at once than there are cores");
    for (int round = 0; round < 5; round++) {
        asked_for();
        in_turn();
        not_begun();
        line_begins();
#if !defined(_WIN32)
        /* (Windows does not tell which thread is ready to run.) */
        short_waits();
#endif
    }
#else
    int turning = sg_cores() + 1 < MANY ? sg_cores() + 1 : MANY;
    for (int i = 0; i < turning; i++) starts(&all[i], turns_round, i);
    work last;
    starts(&last, says, 0);
    if (ends(&last) != 1) hurt("a task behind those without an end gave something else");
    for (int i = 0; i < turning; i++) {
        if (ends(&all[i]) != i + 1) hurt("a task that turns round gave something else");
    }
    balanced("the count is off after tasks without an end");
#if SG_TASKS_LOOK >= 10000000
    /* A thread that wants a core and has none for a while still counts as one that computes: on macOS those
       that had computed much were taken for asleep, and 11 to 13 for each core were at work in the end, in place of 4.
       They come right after tasks that wait unseen, whose number must not have as many of these start at once (choice 4361):
       on four cores up to 81 computed at once that way, in place of 9; beside thirty such programs up to 27 do. */
#if defined(__APPLE__)
    int too_many = 9 * sg_cores();
#else
    int too_many = 10 * sg_cores();
#endif
    int crowd = 30 * sg_cores();
    work* many = calloc((size_t)crowd, sizeof *many);
    if (!many) hurt("no memory");
    inside = 0;
    for (int i = 0; i < MANY; i++) starts(&all[i], waits_for_all, i);
    for (int i = 0; i < MANY; i++) {
        if (ends(&all[i]) != i + 1) hurt("a task that waits for the others gave something else");
    }
    most_at_once = 0;
    for (int i = 0; i < crowd; i++) starts(&many[i], computes_long, i);
    for (int i = 0; i < crowd; i++) {
        if (ends(&many[i]) != i + 1) hurt("a task that computes for long gave something else");
    }
    free(many);
    if (most_at_once > too_many) {
        fprintf(stderr, "%d on %d cores: ", most_at_once, sg_cores());
        hurt("too many tasks computed at once");
    }
#if defined(__APPLE__)
    /* And once no more threads want a core than there are cores, nobody is ahead of another. */
    work after;
    for (int i = 0; place() != usual_place; i++) {
        if (i == 5000) hurt("`main` is still ahead of the others");
        rest(1000000);
    }
    starts(&after, has_place, 0);
    if (ends(&after) != usual_place) hurt("a task is ahead of the others where none waits");
#endif
    balanced("the count is off after tasks that compute for long");
#endif
#endif
    for (int i = 0; i < 4; i++) starts(&all[i], starts_more, 3);
    for (int i = 0; i < 4; i++) {
        if (ends(&all[i]) != 0) hurt("tasks that start tasks gave something else");
    }
    for (int i = 0; i < 8; i++) starts(&all[i], one_after_another, i);
    for (int i = 0; i < 8; i++) {
        if (ends(&all[i]) != 300) hurt("tasks one after another gave something else");
    }
    balanced("the count is off after tasks that start tasks");
#ifdef ENDS_SOON
    settles(0, "a thread with no task did not end");
#else
    /* As many as there are cores sleep. The one taken next goes 8 MB deep and ends; one that goes 1 MB deep stays. */
    int most = sg_cores(), before = MANY < most ? MANY : most;
    settles(before, "the threads that sleep are not as many as the cores");
    work own;
    starts(&own, goes_deep, 32);
    if (ends(&own) != 32) hurt("a deep task gave something else");
    settles(before - 1, "a thread whose stack was used deep did not end");
    starts(&own, goes_deep, 4);
    if (ends(&own) != 4) hurt("a task gave something else");
    settles(before > 1 ? before - 1 : 1, "a thread whose stack was not used deep ended");
#endif
#if !defined(_WIN32) && !defined(SG_NAP_BY_PTHREAD)
    /* A child of `fork` has none of the threads, and starts its own. (The thread sanitizer allows it no thread.) It is
       made while as many run as have more stack than the machine has memory, and others sleep. */
    inside = 0;
    awaited = MANY + 1;
    for (int i = 0; i < MANY; i++) starts(&all[i], NO_LOOK ? sees_all : waits_for_all, i);
    pid_t child = fork();
    if (child == 0) {
        if (sg_spares || sg_runners != &sg_main_spare || sg_main_spare.below || sg_tasks_waiting || sg_line_all.first || sg_awake >> 32 != sg_me.counts >> 32) _exit(2);
        for (int i = 0; i < 100; i++) {
            work mine;
            starts(&mine, adds_one, i);
            if (ends(&mine) != i + 1) _exit(3);
        }
        /* The clock of the child looks at those that wait, as the parent's does. */
        static work more[MANY];
        sg_mtx_init(&gate);
        sg_cnd_init(&open_);
        sleepers = (sg_sleepers){ 0, 0 };
        inside = 0;
        awaited = MANY;
        for (int i = 0; i < MANY; i++) starts(&more[i], NO_LOOK ? sees_all : waits_for_all, i);
        for (int i = 0; i < MANY; i++) {
            if (ends(&more[i]) != i + 1) _exit(4);
        }
        _exit(0);
    }
    if (child < 0) hurt(strerror(errno));
    int status = -1;
    if (waitpid(child, &status, 0) != child || status != 0) hurt("a child of `fork` did not run its tasks");
    sg_mtx_lock(&gate);
    inside++;
    sg_sleepers_tell(&sleepers, &open_);
    sg_mtx_unlock(&gate);
    for (int i = 0; i < MANY; i++) {
        if (ends(&all[i]) != i + 1) hurt("a task that ran during a `fork` gave something else");
    }
    balanced("the count is off after a `fork`");
#endif
    puts("ok");
    return 0;
}
