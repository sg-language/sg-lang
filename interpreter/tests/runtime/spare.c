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
    sg_mtx_lock(&sg_spares_lock);
    for (sg_spare* s = sg_spares; s; s = s->below) {
        if ((s->below && s->below->above != s) || !s->listed || s->task) hurt("the list is broken");
        n++;
        if (s->asleep) sleeping++;
    }
    sg_mtx_unlock(&sg_spares_lock);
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

/* Once every task has ended no core is taken, none waits for one, and the count of what is awake is what it was. */
static void balanced(const char* what) {
    for (int i = 0; i < 10000; i++) {
        if (__atomic_load_n(&sg_awake, __ATOMIC_SEQ_CST) == 1 && !__atomic_load_n(&sg_tasks_first, __ATOMIC_SEQ_CST)) return;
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

int main(void) {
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
    if (most_at_once > sg_cores()) hurt("more tasks computed at once than there are cores");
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
        if (sg_spares || sg_runners || sg_tasks_first || sg_cores_taken() != 0) _exit(2);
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
