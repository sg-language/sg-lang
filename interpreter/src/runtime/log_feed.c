/* The outputs of the log (choices 3977, 3987, 4002, 4003, 4011 to 4013). `Log.sendTo` opens a feed:
   the thread that takes the lines out of the rings (`sg_log_round`) copies each into the feed of
   every output that takes its level, as it lies in the ring, and the task of the output takes them
   from there a batch at a time. What a feed holds is bounded in lines and in bytes, the batch the
   output has not taken yet among them; past that the newest lines are left out and counted, and a
   line that says how many stands where they would have.

   `sg_log_feeds_lock` is held for the copy of a line or of a batch, never while something is
   written: the task of an output does not wait for the console. It is taken inside `sg_log_lock`,
   and the clock's lock, which guards who waits, inside it. */
typedef struct { uint8_t* bytes; int64_t len, cap; int64_t lines; } sg_log_lines;
struct sg_log_wait;
typedef struct sg_log_feed {
    struct sg_log_feed* next;
    int level;
    int64_t capacity, most_bytes;
    /* The templates of the lines that say how many were left out, as `std.log` writes them: the same
       in compiled code and interpreted. */
    const sg_template* one;
    const sg_template* many;
    /* The lines that wait, and those of the batch the output was given last. */
    sg_log_lines waiting, given;
    /* The lines left out that nothing says yet. */
    int64_t left;
    /* Its `LogFeed` ends: the lines made from now on are not its. */
    bool stopped;
    /* Its task has ended. The feed is let go by the later of the two: a panic under a `TaskGroup`
       cancels the task, which may end before the feed is stopped (choice 3951). */
    bool closed;
    /* The task that waits for lines, under the clock's lock, and for how many. */
    struct sg_log_wait* waiter;
    int64_t wants;
} sg_log_feed;
static sg_log_feed* sg_log_feeds = NULL;
static sg_mtx sg_log_feeds_lock = SG_MTX_INIT;
typedef struct sg_log_wait { sg_wait w; sg_log_feed* feed; int state; } sg_log_wait;

static void sg_log_lines_add(sg_log_lines* to, const uint8_t* bytes, int64_t len, int64_t lines) {
    if (to->len + len > to->cap) {
        int64_t cap = to->cap ? to->cap : 4096;
        while (cap < to->len + len) cap *= 2;
        uint8_t* grown = realloc(to->bytes, (size_t)cap);
        if (!grown) abort();
        if (!to->bytes) SG_KEPT(1);
        to->bytes = grown;
        to->cap = cap;
    }
    if (len) memcpy(to->bytes + to->len, bytes, (size_t)len);
    to->len += len;
    to->lines += lines;
}
static void sg_log_lines_free(sg_log_lines* of) {
    if (of->bytes) {
        SG_KEPT(-1);
        free(of->bytes);
    }
    memset(of, 0, sizeof *of);
}
static uint32_t sg_log_size_at(const uint8_t* line) {
    uint32_t size;
    memcpy(&size, line, 4);
    return size;
}
/* `sg_log_feeds_lock` is held: the lines left out are said where they would have stood. */
static void sg_log_feed_left(sg_log_feed* f) {
    if (f->left == 0) return;
    sg_log_block b = { NULL, 0, 0, { 0 }, 0, 0, NULL };
    sg_log_left_make(&b, f->left, 0);
    sg_log_own_made(&b);
    sg_log_lines_add(&f->waiting, b.bytes, b.len, 1);
    SG_KEPT(-1);
    free(b.bytes);
    f->left = 0;
}
/* `sg_log_feeds_lock` is held: the task that waits goes on if what it waits for is there. */
static void sg_log_feed_tell(sg_log_feed* f) {
    sg_mtx_lock(&sg_clock_lock);
    sg_log_wait* x = f->waiter;
    sg_task* job = NULL;
    if (x && (f->stopped || f->waiting.lines >= f->wants)) {
        f->waiter = NULL;
        sg_wait_unlink(&x->w);
        __atomic_store_n(&x->w.d.state, SG_OVER, __ATOMIC_RELEASE);
        job = x->w.d.job;
        __atomic_store_n(&x->w.settled, 2, __ATOMIC_RELEASE);
    }
    sg_mtx_unlock(&sg_clock_lock);
    if (job) {
        SG_WAKE_PAUSE();
        sg_wake(job);
        sg_wait_end(&x->w);
    }
}
/* `sg_log_lock` is held: a line taken out of a ring, or made by the runtime, goes to every output
   that takes its level. */
static void sg_log_feed_line(const uint8_t* line) {
    if (!__atomic_load_n(&sg_log_feeds, __ATOMIC_ACQUIRE)) return;
    sg_log_head h;
    memcpy(&h, line, sizeof h);
    sg_mtx_lock(&sg_log_feeds_lock);
    for (sg_log_feed* f = sg_log_feeds; f; f = f->next) {
        if (f->stopped || h.level < f->level) continue;
        if (f->waiting.lines + f->given.lines >= f->capacity || f->waiting.len + f->given.len + h.size > f->most_bytes) {
            f->left++;
            continue;
        }
        sg_log_feed_left(f);
        sg_log_lines_add(&f->waiting, line, h.size, 1);
        sg_log_feed_tell(f);
    }
    sg_mtx_unlock(&sg_log_feeds_lock);
}
/* `System.logFeedOpen(level, capacity, bytes, one, many)`: the lines made before the call are not the
   output's, so they are taken out of the rings first. */
static int64_t sg_log_feed_open(int32_t level, int32_t capacity, int64_t bytes, const sg_template* one, const sg_template* many) {
    sg_log_feed* f = calloc(1, sizeof *f);
    if (!f) abort();
    SG_KEPT(1);
    f->level = level;
    f->capacity = capacity;
    f->most_bytes = bytes;
    f->one = one;
    f->many = many;
    sg_log_flush();
    sg_mtx_lock(&sg_log_feeds_lock);
    f->next = sg_log_feeds;
    __atomic_store_n(&sg_log_feeds, f, __ATOMIC_RELEASE);
    sg_mtx_unlock(&sg_log_feeds_lock);
    return (int64_t)(intptr_t)f;
}
static void sg_log_feed_free(sg_log_feed* f) {
    SG_KEPT(-1);
    free(f);
}
/* `System.logFeedStop(id)`: every line made before the call is the output's, and none after it. */
static void sg_log_feed_stop(int64_t id) {
    sg_log_feed* f = (sg_log_feed*)(intptr_t)id;
    sg_log_flush();
    sg_mtx_lock(&sg_log_feeds_lock);
    bool last = f->closed;
    f->stopped = true;
    if (!last) sg_log_feed_tell(f);
    sg_mtx_unlock(&sg_log_feeds_lock);
    if (last) sg_log_feed_free(f);
}
static bool sg_log_feed_stopped(int64_t id) {
    sg_log_feed* f = (sg_log_feed*)(intptr_t)id;
    sg_mtx_lock(&sg_log_feeds_lock);
    bool stopped = f->stopped;
    sg_mtx_unlock(&sg_log_feeds_lock);
    return stopped;
}
/* `System.logFeedTake(id, most, ref texts, ref numbers)`: up to `most` lines that wait become the
   batch, read into `texts` and `numbers` as `LogBatch` reads them (`std/log.sg`). The numbers are
   first where each line starts among them, then for each line its time, its level, its category (its
   place and its length in `texts`, -1 for none), its message, its template and how many fields it
   has, then for each field its name, its kind and its value in two. */
typedef struct { int64_t** ptr; int64_t* len; int64_t* cap; } sg_log_numbers;
static void sg_log_number(sg_log_numbers* to, int64_t number) {
    if (*to->len + 1 > *to->cap) *to->ptr = sg_reserve(*to->ptr, to->cap, *to->len + 1, sizeof(int64_t), _Alignof(int64_t));
    (*to->ptr)[(*to->len)++] = number;
}
static void sg_log_read_field(const sg_log_value* v, sg_str name, sg_string* texts, sg_log_numbers* numbers) {
    sg_log_number(numbers, texts->len);
    sg_log_number(numbers, name.len);
    sg_put(texts, name.ptr, name.len);
    int64_t kind = 0, first = texts->len, second = 0;
    switch (v->kind) {
    case SG_LOG_SIGNED:
        kind = 1;
        first = (int64_t)v->bits;
        break;
    case SG_LOG_UNSIGNED:
        if (v->bits <= (uint64_t)INT64_MAX) {
            kind = 1;
            first = (int64_t)v->bits;
        } else {
            sg_put_uint(texts, (unsigned long long)v->bits);
            second = texts->len - first;
        }
        break;
    case SG_LOG_FRACTION:
        kind = 2;
        memcpy(&first, &v->fraction, 8);
        break;
    case SG_LOG_TRUTH:
        kind = 3;
        first = v->truth;
        break;
    default:
        sg_log_text_whole(texts, v->same ? &v->text : &v->plain);
        second = texts->len - first;
    }
    sg_log_number(numbers, kind);
    sg_log_number(numbers, first);
    sg_log_number(numbers, second);
}
static void sg_log_read_line(const sg_log_feed* f, const uint8_t* line, sg_string* texts, sg_log_numbers* numbers, sg_string* scratch, sg_string* names) {
    sg_log_head h;
    memcpy(&h, line, sizeof h);
    const uint8_t* items = line + sizeof h;
    const uint8_t* end = line + h.used;
    sg_log_number(numbers, h.time);
    sg_log_number(numbers, h.level);
    sg_log_number(numbers, texts->len);
    if (h.category >= 0) {
        sg_str name = sg_log_category_name(h.category);
        sg_log_number(numbers, name.len);
        sg_put(texts, name.ptr, name.len);
    } else sg_log_number(numbers, -1);
    int64_t message = texts->len;
    names->len = 0;
    sg_log_reader r = { items };
    sg_log_value v;
    while (sg_log_next(&r, end, &v)) {
        if (v.kind == SG_LOG_PIECE) sg_put(texts, v.text.ptr, v.text.len);
        else if (!v.field) {
            sg_log_name_add(names, &v);
            sg_log_shown_text(scratch, &v);
            sg_put(texts, scratch->ptr, scratch->len);
        }
    }
    sg_log_number(numbers, message);
    sg_log_number(numbers, texts->len - message);
    const sg_template* of = h.of == &sg_log_left_one ? f->one : h.of == &sg_log_left_many ? f->many : h.of;
    sg_log_number(numbers, (int64_t)(intptr_t)of);
    int64_t count_at = *numbers->len, count = 0;
    sg_log_number(numbers, 0);
    /* The fields as a line of JSON has them (`sg_log_format`). */
    for (int pass = 0; pass < 2; pass++) {
        r.at = items;
        for (int64_t index = 0; sg_log_next(&r, end, &v);) {
            if (v.kind == SG_LOG_PIECE || v.field != (pass == 1)) continue;
            sg_str name = sg_log_name_of(&v);
            if (sg_log_named(names, pass == 0 ? index++ : -1, name)) continue;
            sg_log_read_field(&v, name, texts, numbers);
            count++;
        }
    }
    (*numbers->ptr)[count_at] = count;
}
static int32_t sg_log_feed_take(int64_t id, int32_t most, sg_string* texts, int64_t** ptr, int64_t* len, int64_t* cap) {
    sg_log_feed* f = (sg_log_feed*)(intptr_t)id;
    texts->len = 0;
    *len = 0;
    sg_mtx_lock(&sg_log_feeds_lock);
    if (f->waiting.lines < most) sg_log_feed_left(f);
    f->given.len = f->given.lines = 0;
    if (f->waiting.lines <= most) {
        sg_log_lines taken = f->waiting;
        f->waiting = f->given;
        f->given = taken;
    } else {
        int64_t upto = 0;
        for (int32_t i = 0; i < most; i++) upto += sg_log_size_at(f->waiting.bytes + upto);
        sg_log_lines_add(&f->given, f->waiting.bytes, upto, most);
        memmove(f->waiting.bytes, f->waiting.bytes + upto, (size_t)(f->waiting.len - upto));
        f->waiting.len -= upto;
        f->waiting.lines -= most;
    }
    int64_t lines = f->given.lines;
    sg_mtx_unlock(&sg_log_feeds_lock);
    /* The batch is the task's alone until it takes the next one. */
    sg_log_numbers numbers = { ptr, len, cap };
    sg_string scratch = { NULL, 0, 0 }, names = { NULL, 0, 0 };
    for (int64_t i = 0; i < lines; i++) sg_log_number(&numbers, 0);
    const uint8_t* at = f->given.bytes;
    for (int64_t i = 0; i < lines; i++) {
        (*ptr)[i] = *len;
        sg_log_read_line(f, at, texts, &numbers, &scratch, &names);
        at += sg_log_size_at(at);
    }
    if (scratch.cap > 0) free(scratch.ptr);
    if (names.cap > 0) free(names.ptr);
    return (int32_t)lines;
}
/* `System.logFeedWrite(id, index, json, ref out)`: that line of the batch as the console writes it,
   without the end of the line. */
static void sg_log_feed_write(int64_t id, int64_t index, bool json, sg_string* out) {
    sg_log_feed* f = (sg_log_feed*)(intptr_t)id;
    const uint8_t* at = f->given.bytes;
    for (int64_t i = 0; i < index; i++) at += sg_log_size_at(at);
    sg_string scratch = { NULL, 0, 0 };
    sg_log_format(out, at, json, false, &scratch);
    out->len--;
    if (scratch.cap > 0) free(scratch.ptr);
}
/* How many lines `of` stands for: one that says how many were left out stands for those. */
static int64_t sg_log_lines_said(const sg_log_lines* of) {
    int64_t said = 0;
    const uint8_t* at = of->bytes;
    for (int64_t i = 0; i < of->lines; i++) {
        sg_log_head h;
        memcpy(&h, at, sizeof h);
        sg_log_reader r = { at + sizeof h };
        sg_log_value v;
        int64_t count = 1;
        if (h.of == &sg_log_left_one || h.of == &sg_log_left_many) {
            while (sg_log_next(&r, at + h.used, &v)) if (v.kind == SG_LOG_SIGNED) count = (int64_t)v.bits;
        }
        said += count;
        at += h.size;
    }
    return said;
}
/* `System.logFeedDone(id, refused)`: the output has done with its batch; one it refused is left out
   and counted, where it stood. */
static void sg_log_feed_done(int64_t id, bool refused) {
    sg_log_feed* f = (sg_log_feed*)(intptr_t)id;
    sg_mtx_lock(&sg_log_feeds_lock);
    if (refused) {
        /* Said before the lines that wait: they were made after it. */
        int64_t later = f->left;
        f->left = sg_log_lines_said(&f->given);
        sg_log_lines waiting = f->waiting;
        memset(&f->waiting, 0, sizeof f->waiting);
        sg_log_feed_left(f);
        sg_log_lines_add(&f->waiting, waiting.bytes, waiting.len, waiting.lines);
        sg_log_lines_free(&waiting);
        f->left = later;
    }
    f->given.len = f->given.lines = 0;
    sg_mtx_unlock(&sg_log_feeds_lock);
}
/* `System.logFeedClose(id)`: the task of the output ends, and what the feed holds is let go; gives
   how many lines the output never took. */
static int64_t sg_log_feed_close(int64_t id) {
    sg_log_feed* f = (sg_log_feed*)(intptr_t)id;
    sg_mtx_lock(&sg_log_feeds_lock);
    for (sg_log_feed** at = &sg_log_feeds; *at; at = &(*at)->next) {
        if (*at == f) {
            __atomic_store_n(at, f->next, __ATOMIC_RELEASE);
            break;
        }
    }
    int64_t left = f->left + sg_log_lines_said(&f->waiting) + sg_log_lines_said(&f->given);
    sg_log_lines_free(&f->waiting);
    sg_log_lines_free(&f->given);
    bool last = f->stopped;
    f->closed = true;
    sg_mtx_unlock(&sg_log_feeds_lock);
    if (last) sg_log_feed_free(f);
    return left;
}
/* `await System.logFeedNextAsync(id, atLeast, token)`, in the frame of the task: until the feed holds
   `atLeast` lines or its `LogFeed` ends. */
static void sg_log_wait_cut(sg_delay* d) {
    sg_log_wait* x = (sg_log_wait*)d;
    x->feed->waiter = NULL;
    sg_task* job = d->job;
    __atomic_store_n(&x->w.settled, 2, __ATOMIC_RELEASE);
    SG_WAKE_PAUSE();
    sg_wake(job);
    sg_wait_end(&x->w);
}
static void sg_log_wait_start(sg_log_wait* x, int64_t id, int32_t least, sg_cancel* token) {
    sg_log_feed* f = x->feed = (sg_log_feed*)(intptr_t)id;
    sg_wait_init(&x->w, sg_log_wait_cut);
    if (sg_cancelled(token) || sg_job_cut()) { x->state = SG_CANCELLED; return; }
    sg_mtx_lock(&sg_log_feeds_lock);
    if (f->stopped || f->waiting.lines >= least) {
        x->state = SG_OVER;
    } else {
        sg_mtx_lock(&sg_clock_lock);
        if (token && token->cancelled) {
            x->state = SG_CANCELLED;
        } else {
            if (token) sg_wait_link(&x->w, token);
            f->waiter = x;
            f->wants = least;
            x->state = SG_WAITING;
            sg_wait_hold(&x->w);
        }
        sg_mtx_unlock(&sg_clock_lock);
    }
    sg_mtx_unlock(&sg_log_feeds_lock);
}
static bool sg_log_wait_ready(sg_log_wait* x) {
    if (x->state == SG_WAITING) {
        if (!sg_wait_settled(&x->w)) return false;
        x->state = sg_wait_state(&x->w);
    }
    return true;
}
/* `System.logOutputTask()`: this task writes to an output, and what it logs is the console's alone.
   Its `LogFeed` may go to another task and outlive the one that started it (`System.taskKeep`), so
   it keeps no look at that one: it is under a group if that one is now (choice 4086). */
static void sg_log_output_task(void) {
    if (!sg_task_now) return;
    sg_task_now->quiet = true;
#if SG_UNWIND
    __atomic_store_n(&sg_task_now->bounded, sg_under_group(sg_task_now), __ATOMIC_RELAXED);
    sg_task_now->starter = NULL;
#endif
}
