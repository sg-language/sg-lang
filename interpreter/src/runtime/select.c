typedef struct {
    sg_chan_wait* waits;
    int* order;
    int n;
    /* On a thread: its sleeper, made when a wait first goes in a list. */
    sg_sleeper* sleeper;
    bool slept;
    /* An arm has been in the list of its channel. Most often none has, as the first one tried goes on. */
    bool listed;
    /* In the frame of an async function: as `fresh` of a wait. */
    bool fresh;
    /* The wait of the arm chosen; -1: every channel has ended; -2: the token was cancelled. */
    int chosen;
    int state;
    /* 1 while every arm waits and none has been handed to: who hands to an arm makes it 0. */
    int open;
    /* Where it waits: the place of the panic when every task waits (`sg_awake`). */
    const char* loc;
} sg_sel;
enum { SG_SEL_ENDED = -1, SG_SEL_CANCELLED = -2, SG_SEL_WAIT = -3 };
static _Thread_local uint64_t sg_sel_seed = 0;
static inline uint64_t sg_sel_next(void) {
    uint64_t x = sg_sel_seed;
    if (x == 0) x = ((uint64_t)(uintptr_t)&sg_sel_seed * 0x9E3779B97F4A7C15ull) | 1;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    sg_sel_seed = x;
    return x;
}
/* The wait of an arm: its channel, whether it sends, and the item sent or the room for the
   item received. */
static inline void sg_sel_arm(sg_chan_wait* w, sg_chan* c, bool sends, void* item) {
    sg_zero(w, sizeof *w);
    w->d.over = sg_chan_cut;
    w->d.at = -1;
    w->chan = c;
    w->sends = sends;
    w->item = item;
    w->state = SG_WAITING;
}
static inline void sg_sel_start(sg_sel* s, sg_chan_wait* waits, int* order, int n, bool told, sg_cancel* token, const char* loc) {
    s->loc = loc;
    s->waits = waits;
    s->order = order;
    s->n = n;
    s->chosen = SG_SEL_WAIT;
    s->state = SG_WAITING;
    s->sleeper = NULL;
    s->slept = false;
    s->listed = false;
    s->open = 0;
    waits[0].token = token;
    waits[0].told = told;
}
/* The mutex is held: 1 the arm's work is done, 0 it cannot go on now, -1 it never will. */
static int sg_sel_try(sg_chan* c, sg_chan_wait* w) {
    if (w->sends) {
        if (c->receivers == 0) return -1;
        return sg_chan_put(c, w->item);
    }
    if (sg_chan_take(c, w->item)) return 1;
    return c->senders == 0 ? -1 : 0;
}
/* Every wait leaves the list it is in; one a waker took out first is marked. */
static void sg_sel_unpark(sg_sel* s) {
    for (int i = 0; i < s->n; i++) {
        sg_chan_wait* w = &s->waits[i];
        if (!w->parked) continue;
        sg_mtx_lock(&w->chan->m);
        if (w->listed) sg_chan_unlist(w->chan, w);
        else w->woke = true;
        sg_mtx_unlock(&w->chan->m);
        w->parked = false;
    }
}
/* The select is over with arm `chosen` (or none): a wake another arm got goes to the next that
   waits on its channel. */
static void sg_sel_pass(sg_sel* s, int chosen) {
    for (int i = 0; i < s->n; i++) {
        sg_chan_wait* w = &s->waits[i];
        if (!w->woke) continue;
        w->woke = false;
        if (i == chosen) continue;
        sg_mtx_lock(&w->chan->m);
        sg_chan_wake(w->chan, w->sends, false);
        sg_mtx_unlock(&w->chan->m);
    }
}
/* After a wait: the arm that was handed to, or -1, and from here on none is. That its item is there
   is said by the mutex of its channel, which `sg_sel_unpark` takes. */
static int sg_sel_handed(sg_sel* s) {
    if (__atomic_exchange_n(&s->open, 0, __ATOMIC_ACQ_REL)) return -1;
    sg_sel_unpark(s);
    int chosen = 0;
    while (!s->waits[chosen].handed) chosen++;
    sg_sel_pass(s, chosen);
    return chosen;
}
/* Whether the token of the select is cancelled, or its task let go (1692); the first wait goes
   on the token's list once. */
static bool sg_sel_cut(sg_chan_wait* w) {
    if (__atomic_load_n(&w->cut, __ATOMIC_ACQUIRE)) return true;
    if (w->told && !w->thread && sg_job_cut()) return true;
    return w->token && !w->linked && sg_chan_link(w);
}
/* One round: the arms in a random order, but one whose channel is locked by another just now goes
   behind those not looked at yet, once (choice 4109). Each is taken out of the list it was put in
   the round before, tried, and, when it cannot go on, put back, all under one lock of its channel.
   The arm whose work is done, -1 when every channel has ended, -2 when the token is cancelled
   (looked at once no arm could go on), otherwise -3 with every wait in its list, open to be handed to. */
static int sg_sel_round(sg_sel* s) {
    int n = s->n;
    for (int i = 0; i < n; i++) s->order[i] = i;
    for (int i = n - 1; i > 0; i--) {
        int j = (int)(sg_sel_next() % (uint64_t)(i + 1));
        int t = s->order[i];
        s->order[i] = s->order[j];
        s->order[j] = t;
    }
    int ended = 0;
    /* From here on in the order are those whose lock is waited for. */
    int busy = n - 1;
    for (int k = 0; k < n; k++) {
        int i = s->order[k];
        while (k < busy && !sg_mtx_trylock(&s->waits[i].chan->m)) {
            s->order[k] = s->order[busy];
            s->order[busy--] = i;
            i = s->order[k];
        }
        sg_chan_wait* w = &s->waits[i];
        if (k >= busy) sg_mtx_lock(&w->chan->m);
        /* Out of the list of the round before, under the same lock as the try. */
        if (w->parked) {
            if (w->listed) sg_chan_unlist(w->chan, w);
            else w->woke = true;
            w->parked = false;
        }
        int r = sg_sel_try(w->chan, w);
        if (r == 0) {
            if (s->sleeper && !s->slept) {
                sg_sleeper_init(s->sleeper);
                for (int j = 0; j < n; j++) s->waits[j].thread = s->sleeper;
                s->slept = true;
            }
            w->open = &s->open;
            sg_chan_list(w->chan, w);
            w->parked = true;
            s->listed = true;
        }
        sg_mtx_unlock_kept(&w->chan->m);
        if (r == 1) {
            if (s->listed) {
                sg_sel_unpark(s);
                sg_sel_pass(s, i);
            }
            return i;
        }
        ended += r < 0;
    }
    if (ended == n) {
        sg_sel_pass(s, SG_SEL_ENDED);
        return SG_SEL_ENDED;
    }
    if (sg_sel_cut(&s->waits[0])) {
        sg_sel_unpark(s);
        sg_sel_pass(s, SG_SEL_CANCELLED);
        return SG_SEL_CANCELLED;
    }
    for (int i = 0; i < n; i++) s->waits[i].woke = false;
    __atomic_store_n(&s->open, 1, __ATOMIC_RELEASE);
    return SG_SEL_WAIT;
}
/* `select` on a thread: the arm chosen, -1 or -2. The thread's sleeper is told it was not woken
   before a round puts the waits in their lists, under its own lock, since a cancel may wake it
   at any time. */
static int sg_select(sg_sel* s) {
    sg_sleeper z;
    s->sleeper = &z;
    s->slept = false;
    int r;
    for (;;) {
        r = sg_sel_round(s);
        if (r != SG_SEL_WAIT) break;
        sg_sleeper_wait(&z, s->loc);
        r = sg_sel_handed(s);
        if (r >= 0) break;
    }
    sg_chan_done(&s->waits[0]);
    if (s->slept) {
        sg_sleeper_end(&z);
    }
    return r;
}
/* `await select` in the frame of an async function: looked at where it starts (`sg_sel_look`) and
   each time the task is woken (`sg_sel_ready`), until an arm is chosen (`chosen`). */
static bool sg_sel_look(sg_sel* s, int r) {
    if (r < 0) r = sg_sel_round(s);
    if (r == SG_SEL_WAIT) {
        sg_job_waits(s->waits[0].d.job, s->loc);
        return false;
    }
    s->chosen = r;
    s->state = SG_OVER;
    sg_chan_done(&s->waits[0]);
    return true;
}
static bool sg_sel_ready(sg_sel* s) {
    if (s->state != SG_WAITING) return true;
    if (sg_chan_first(&s->fresh, s->waits[0].d.job)) return false;
    return sg_sel_look(s, sg_sel_handed(s));
}
static inline void sg_sel_begin(sg_sel* s) {
    for (int i = 0; i < s->n; i++) s->waits[i].d.job = sg_job_now;
    s->fresh = !sg_sel_look(s, -1);
}
