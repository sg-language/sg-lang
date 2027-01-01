#if !defined(_WIN32)
#include <poll.h>
#include <signal.h>
#endif
/* The categories of `Log.of`, each with the level the names given to `Log.setLevelOf` give it, or
   -1 where none matches it and the program's level decides (choice 3996). A category is never let
   go: its number is in every `Logger` made of it, which reads its level with no lock, one atomic
   load, so the table grows by blocks that never move. A category is found by its name behind the
   lock, as `Log.of` is called once for each static or each part of a program, not for each line. */
#define SG_LOG_BLOCK 256
#define SG_LOG_BLOCKS 8192
typedef struct { uint8_t* name; int64_t len; int level; } sg_log_level;
static sg_log_level* sg_log_blocks[SG_LOG_BLOCKS];
static int32_t sg_log_categories = 0;
static sg_log_level* sg_log_given = NULL;
static int64_t sg_log_given_len = 0, sg_log_given_cap = 0;
static sg_mtx sg_log_levels_lock = SG_MTX_INIT;
static inline bool sg_log_same(const uint8_t* a, const uint8_t* b, int64_t len) { return len == 0 || memcmp(a, b, (size_t)len) == 0; }
/* The level the longest name given that is `name`, or that `name` is under (it and a dot start
   `name`), gives it; -1 where none does. Under the lock. */
static int sg_log_found(const uint8_t* name, int64_t len) {
    int level = -1;
    int64_t longest = -1;
    for (int64_t i = 0; i < sg_log_given_len; i++) {
        sg_log_level* given = &sg_log_given[i];
        bool under = given->len == len ? sg_log_same(given->name, name, len) : given->len < len && name[given->len] == '.' && sg_log_same(given->name, name, given->len);
        if (under && given->len > longest) {
            longest = given->len;
            level = given->level;
        }
    }
    return level;
}
static uint8_t* sg_log_kept(sg_str name) {
    uint8_t* kept = malloc(name.len > 0 ? (size_t)name.len : 1);
    if (!kept) abort();
    SG_KEPT(1);
    if (name.len > 0) memcpy(kept, name.ptr, (size_t)name.len);
    return kept;
}
static int32_t sg_log_category(sg_str name) {
    sg_mtx_lock(&sg_log_levels_lock);
    int32_t count = sg_log_categories;
    for (int32_t i = 0; i < count; i++) {
        sg_log_level* known = &sg_log_blocks[i / SG_LOG_BLOCK][i % SG_LOG_BLOCK];
        if (known->len == name.len && sg_log_same(known->name, name.ptr, name.len)) {
            sg_mtx_unlock(&sg_log_levels_lock);
            return i;
        }
    }
    if (count == SG_LOG_BLOCK * SG_LOG_BLOCKS) abort();
    sg_log_level* block = sg_log_blocks[count / SG_LOG_BLOCK];
    if (!block) {
        block = calloc(SG_LOG_BLOCK, sizeof *block);
        if (!block) abort();
        SG_KEPT(1);
        __atomic_store_n(&sg_log_blocks[count / SG_LOG_BLOCK], block, __ATOMIC_RELEASE);
    }
    sg_log_level* made = &block[count % SG_LOG_BLOCK];
    made->name = sg_log_kept(name);
    made->len = name.len;
    __atomic_store_n(&made->level, sg_log_found(name.ptr, name.len), __ATOMIC_RELAXED);
    __atomic_store_n(&sg_log_categories, count + 1, __ATOMIC_RELEASE);
    sg_mtx_unlock(&sg_log_levels_lock);
    return count;
}
static int32_t sg_log_level_of(int32_t category) {
    if (category < 0 || category >= __atomic_load_n(&sg_log_categories, __ATOMIC_ACQUIRE)) return -1;
    sg_log_level* block = __atomic_load_n(&sg_log_blocks[category / SG_LOG_BLOCK], __ATOMIC_ACQUIRE);
    return __atomic_load_n(&block[category % SG_LOG_BLOCK].level, __ATOMIC_RELAXED);
}
static void sg_log_set_level_of(sg_str name, int32_t level) {
    sg_mtx_lock(&sg_log_levels_lock);
    int64_t at = 0;
    while (at < sg_log_given_len && !(sg_log_given[at].len == name.len && sg_log_same(sg_log_given[at].name, name.ptr, name.len))) at++;
    if (at < sg_log_given_len && level < 0) {
        SG_KEPT(-1);
        free(sg_log_given[at].name);
        sg_log_given[at] = sg_log_given[--sg_log_given_len];
    } else if (at < sg_log_given_len) {
        sg_log_given[at].level = level;
    } else if (level >= 0) {
        if (sg_log_given_len == sg_log_given_cap) {
            int64_t cap = sg_log_given_cap ? sg_log_given_cap * 2 : 8;
            sg_log_level* grown = realloc(sg_log_given, (size_t)cap * sizeof *grown);
            if (!grown) abort();
            if (!sg_log_given) SG_KEPT(1);
            sg_log_given = grown;
            sg_log_given_cap = cap;
        }
        sg_log_given[sg_log_given_len++] = (sg_log_level){ sg_log_kept(name), name.len, level };
    }
    int32_t count = sg_log_categories;
    for (int32_t i = 0; i < count; i++) {
        sg_log_level* known = &sg_log_blocks[i / SG_LOG_BLOCK][i % SG_LOG_BLOCK];
        __atomic_store_n(&known->level, sg_log_found(known->name, known->len), __ATOMIC_RELAXED);
    }
    sg_mtx_unlock(&sg_log_levels_lock);
}
/* The name of category `category` (`sg_log_category`), which is never let go. */
static sg_str sg_log_category_name(int32_t category) {
    sg_log_level* block = __atomic_load_n(&sg_log_blocks[category / SG_LOG_BLOCK], __ATOMIC_ACQUIRE);
    sg_log_level* known = &block[category % SG_LOG_BLOCK];
    return (sg_str){ known->name, known->len };
}

/* The rings (choices 3978, 3979, 3986, 4005 to 4009). The caller makes a line in a block of its
   thread (`sg_log_made`): the level, the category, the address of the template, and each value as
   it is, a number as its bytes and a text as its bytes, a type of the program as the text it made
   of itself; at its end it takes the time, copies the line into the ring of its thread with one
   `memcpy` and makes it seen with one store. No lock, no format and no call of the system: a thread
   of the runtime (`sg_log_main`) puts the lines of all the rings in the order of their stamps,
   formats them and writes them, a batch with one `write`.

   A ring is 64 KiB, made at the thread's first line and given to the next thread that writes once
   its thread has ended and its lines are out; rings are never let go, so a thread reads the list
   without a lock. Three counts of bytes, which only grow: `head`, what the thread put in;
   `tail`, what the writer took and formatted, behind which the thread may write again; `out`,
   what is written. A line never wraps: where the end of the ring has no room, it is skipped. A
   thread that finds its ring full writes the rings out itself, then puts its line in (choice
   4010); one that cannot, as it is writing them already or a panic has ended the program, drops
   the line and counts it (`dropped`), and the writer says how many in a line of its own after
   the lines it writes (4006). A value's text is cut at
   16 KiB, and a line holds about 60 KiB in all, so that it always fits in an empty ring (4005); a
   line past that, or made inside more lines than `SG_LOG_DEPTH`, has a line in its place that says
   it was left out. */
#define SG_LOG_RING ((int64_t)1 << 16)
#define SG_LOG_CUT ((int64_t)16 << 10)
#define SG_LOG_MOST (SG_LOG_RING - ((int64_t)4 << 10))
/* Room kept in a line for what follows a text cut to fit it. */
#define SG_LOG_AFTER ((int64_t)1 << 10)
/* Lines made inside the making of a line (a type of the program that logs as it writes itself). */
#define SG_LOG_DEPTH 8
/* A batch is written once it holds this much. */
#define SG_LOG_BATCH ((int64_t)64 << 10)
typedef struct sg_log_ring {
    /* The thread's: what it put in, and the lines it dropped. */
    int64_t head, dropped;
    char apart[48];
    /* The writer's. `upto` and `seen` are the heads it read in a round (`sg_log_round`). */
    int64_t tail, out, upto, seen;
    /* Its thread has ended: the ring goes to the next thread that writes, once its lines are out. */
    int ended;
    uint8_t* bytes;
    struct sg_log_ring* next;
} sg_log_ring;
/* What starts each line in a ring and in the block it is made in. */
typedef struct {
    uint32_t size;
    uint8_t kind;
    uint8_t level;
    uint8_t shape;
    uint8_t unused;
    int32_t category;
    /* Its bytes but those that pad it to 8. */
    int32_t used;
    const sg_template* of;
    int64_t stamp, time;
} sg_log_head;
#define SG_LOG_SKIP 0
#define SG_LOG_LINE 1
/* The shape of a line: JSON, and the level coloured where it goes to the standard error. */
#define SG_LOG_JSON 1
#define SG_LOG_COLOUR 2
/* Written by an output while it writes (choice 3978): for the console alone. */
#define SG_LOG_QUIET 4
/* Tells of an output: on the console whatever its level (choice 4013). */
#define SG_LOG_ALWAYS 8
/* What follows the head: the pieces of the template, its values, each with its place, and the
   fields of the logger (`SG_LOG_FIELD` or-ed in), each with its name. */
enum { SG_LOG_PIECE = 1, SG_LOG_SIGNED, SG_LOG_UNSIGNED, SG_LOG_FRACTION, SG_LOG_TRUTH, SG_LOG_TEXT, SG_LOG_SHOWN };
#define SG_LOG_FIELD 0x80
/* The block a thread makes its lines in. `marks` are where the lines being made start, one inside
   another; a bit of `over` says a line has no more room, and is dropped at its end. */
typedef struct {
    uint8_t* bytes;
    int64_t len, cap;
    int64_t marks[SG_LOG_DEPTH];
    int depth;
    unsigned over;
    sg_log_ring* ring;
} sg_log_block;
static _Thread_local sg_log_block sg_log_made;
static sg_log_ring* sg_log_rings = NULL;
/* Held while lines are taken, formatted and written, and while the file of the log changes. */
static sg_mtx sg_log_lock = SG_MTX_INIT;
/* Under `sg_log_lock`: the writer is started; it could not be, and each line is written by the
   thread that made it; a run of batches the file did not take (3010). */
static bool sg_log_started = false;
static bool sg_log_alone = false;
static bool sg_log_failing = false;
/* Under `sg_log_lock` too, what changes with every line that is written: the batch, and the shape of the last
   line, which the runtime's own lines take. They have lines of the cache of their own, since a thread that puts a
   line in reads the variables around them each time (`sg_log_asleep`), and waited for the writer's processor with
   every line where they shared one: a third of the time of a line. */
static struct { _Alignas(128) sg_string batch; int shape; } sg_log_writing;
/* A panic ends the program: what was made before it is written, and nothing after it. */
static bool sg_log_ended = false;
/* The thread holds `sg_log_lock`: what it writes to the output and the standard error does not wait
   for the lines of the log, which it is writing. */
static _Thread_local bool sg_log_inside = false;
/* The writer waits for lines: a thread that puts one in wakes it, or with `SG_LOG_RESTS` the one whose ring
   holds a quarter of what it may (`sg_log_sleep`). */
static int sg_log_asleep = 0;
#define SG_LOG_RESTS 2
/* The level the console's lines are written from (`Log.setConsoleLevel`, choice 4013), under
   `sg_log_lock`. */
static int sg_log_console = 0;
/* The outputs of the log (`log_feed.c`): a line is given to each, under `sg_log_lock`. */
#if SG_LOG_FEEDS
static void sg_log_feed_line(const uint8_t* line);
#endif
/* `IoError`'s sentence for an error of the system, from the table of `check.rs` (the glue). */
static void sg_log_cause(sg_string* out, int code);
static int64_t sg_log_flush(void);
static void sg_log_flush_held(void);

/* Where the lines go (choices 3009 and 3981): the standard error, or the file `Log.toFile` opened,
   which the runtime holds as it holds the standard error, a batch at a time with nothing kept back,
   so the file needs no closing. Its path is kept for the error of a batch it does not take (3010).
   They change under `sg_log_lock`, between two lines: those made before the change are written out
   first (choice 4009). */
static bool sg_log_to_file = false;
static int sg_log_fd = 0;
static uint8_t* sg_log_path = NULL;
static int64_t sg_log_path_len = 0;
/* The lines go into `fd`, whose path is `path` (a block of `malloc` the log keeps while the file
   is its, `SG_KEPT`), or with -1 to the standard error again; the file before is closed once no
   line can go to it any more. */
static void sg_log_to(int fd, uint8_t* path, int64_t len) {
    if (path) SG_KEPT(1);
    sg_mtx_lock(&sg_log_lock);
    bool inside = sg_log_inside;
    sg_log_inside = true;
    sg_log_flush_held();
    bool had = sg_log_to_file;
    int before = sg_log_fd;
    uint8_t* before_path = sg_log_path;
    sg_log_fd = fd;
    sg_log_path = path;
    sg_log_path_len = len;
    __atomic_store_n(&sg_log_to_file, fd != -1, __ATOMIC_RELAXED);
    sg_log_failing = false;
    sg_log_inside = inside;
    sg_mtx_unlock(&sg_log_lock);
    if (had) sg_sys_close(before);
    if (before_path) {
        SG_KEPT(-1);
        free(before_path);
    }
}
/* `Log.toFile(path)`: the file opened to be written at its end, made if it is not there, only for
   its owner to read and write (0600, less the mask of the process; on Windows with the rights of
   its folder). Others may read, rename and delete it meanwhile, so that it can be moved away and
   opened again. Never the terminal that controls the program; a pipe whose reader is gone gives
   its batch an error, not the signal. A path that does not open leaves the lines where they went. */
static int sg_log_open(sg_str path) {
    int fd = 0;
#if defined(_WIN32)
    int code = sg_sys_open(path, 2, &fd);
    if (code) return code;
#else
    int code = 0;
    char* name = sg_path(path, &code);
    if (!name) return code;
    do { fd = open(name, O_WRONLY | O_APPEND | O_CREAT | O_CLOEXEC | O_NOCTTY, 0600); } while (fd < 0 && errno == EINTR);
    if (fd < 0) code = sg_os_error();
    free(name);
    if (fd < 0) return code;
#if defined(F_SETNOSIGPIPE)
    (void)fcntl(fd, F_SETNOSIGPIPE, 1);
#endif
#endif
    uint8_t* kept = malloc(path.len > 0 ? (size_t)path.len : 1);
    if (!kept) abort();
    if (path.len > 0) memcpy(kept, path.ptr, (size_t)path.len);
    sg_log_to(fd, kept, path.len);
    return 0;
}

/* Making a line, in the block of the thread. */
static uint8_t* sg_log_room(sg_log_block* b, int64_t n) {
    if (b->len + n > b->cap) {
        int64_t cap = b->cap ? b->cap : 1024;
        while (cap < b->len + n) cap *= 2;
        uint8_t* grown = realloc(b->bytes, (size_t)cap);
        if (!grown) abort();
        if (!b->bytes) SG_KEPT(1);
        b->bytes = grown;
        b->cap = cap;
    }
    uint8_t* at = b->bytes + b->len;
    b->len += n;
    return at;
}
/* The line being made takes `n` bytes more: false where there is none being made, or where it has
   no more room, which drops it. */
static bool sg_log_fits(sg_log_block* b, int64_t n) {
    if (b->depth == 0 || b->depth > SG_LOG_DEPTH) return false;
    unsigned bit = 1u << (b->depth - 1);
    if (b->over & bit) return false;
    if (b->len - b->marks[b->depth - 1] + n > SG_LOG_MOST) {
        b->over |= bit;
        return false;
    }
    return true;
}
/* Where a text of `len` bytes is cut to hold no more than `most`, at the start of a character. */
static int64_t sg_log_cut_at(const uint8_t* p, int64_t len, int64_t most) {
    if (len <= most) return len;
    if (most <= 0) return 0;
    int64_t at = most;
    while (at > 0 && (p[at] & 0xC0) == 0x80) at--;
    return at;
}
static void sg_log_put_text(sg_log_block* b, sg_str text) {
    int64_t room = SG_LOG_MOST - (b->len - b->marks[b->depth - 1]) - SG_LOG_AFTER;
    int64_t len = sg_log_cut_at(text.ptr, text.len, room < SG_LOG_CUT ? room : SG_LOG_CUT);
    uint8_t* at = sg_log_room(b, 12 + len);
    uint64_t full = (uint64_t)text.len;
    uint32_t kept = (uint32_t)len;
    memcpy(at, &full, 8);
    memcpy(at + 8, &kept, 4);
    if (len) memcpy(at + 12, text.ptr, (size_t)len);
}
/* An item: its kind and its place, or with `name` the kind of a field of the logger and its name. */
static bool sg_log_item(sg_log_block* b, int kind, const sg_place* place, const sg_str* name, int64_t after) {
    if (!sg_log_fits(b, 1 + 8 + (name ? 12 + (name->len < 256 ? name->len : 256) : 0) + after)) return false;
    *sg_log_room(b, 1) = (uint8_t)(kind | (name ? SG_LOG_FIELD : 0));
    if (name) {
        sg_str short_name = { name->ptr, sg_log_cut_at(name->ptr, name->len, 256) };
        sg_log_put_text(b, short_name);
    } else {
        memcpy(sg_log_room(b, 8), &place, 8);
    }
    return true;
}
static void sg_log_begin_in(sg_log_block* b, int32_t level, int32_t category, int32_t shape, const sg_template* of) {
    if (b->depth++ >= SG_LOG_DEPTH) return;
    b->marks[b->depth - 1] = b->len;
    b->over &= ~(1u << (b->depth - 1));
    sg_log_head h;
    memset(&h, 0, sizeof h);
    h.kind = SG_LOG_LINE;
    h.level = (uint8_t)level;
    h.shape = (uint8_t)shape;
    h.category = category;
    h.of = of;
    memcpy(sg_log_room(b, sizeof h), &h, sizeof h);
}
static void sg_log_piece_in(sg_log_block* b, sg_str piece) {
    if (!sg_log_fits(b, 5 + piece.len)) return;
    uint8_t* at = sg_log_room(b, 5 + piece.len);
    uint32_t len = (uint32_t)piece.len;
    at[0] = SG_LOG_PIECE;
    memcpy(at + 1, &len, 4);
    if (piece.len) memcpy(at + 5, piece.ptr, (size_t)piece.len);
}
static void sg_log_whole_in(sg_log_block* b, int kind, uint64_t bits, const sg_place* place, const sg_str* name, int32_t bytes) {
    if (!sg_log_item(b, kind, place, name, 9)) return;
    uint8_t* at = sg_log_room(b, 9);
    at[0] = (uint8_t)bytes;
    memcpy(at + 1, &bits, 8);
}
static void sg_log_fraction_in(sg_log_block* b, double value, const sg_place* place, const sg_str* name, bool single) {
    if (!sg_log_item(b, SG_LOG_FRACTION, place, name, 9)) return;
    uint8_t* at = sg_log_room(b, 9);
    at[0] = single;
    memcpy(at + 1, &value, 8);
}
static void sg_log_truth_in(sg_log_block* b, bool value, const sg_place* place, const sg_str* name) {
    if (!sg_log_item(b, SG_LOG_TRUTH, place, name, 1)) return;
    *sg_log_room(b, 1) = value;
}
static void sg_log_text_in(sg_log_block* b, sg_str value, const sg_place* place, const sg_str* name) {
    if (!sg_log_item(b, SG_LOG_TEXT, place, name, 12)) return;
    sg_log_put_text(b, value);
}

/* The calls of `std.log` (`System.logBegin` and the others), each on the line the thread is
   making. */
static void sg_log_begin(int32_t level, int32_t category, bool json, bool colour, const sg_template* of) {
    sg_log_begin_in(&sg_log_made, level, category, (json ? SG_LOG_JSON : 0) | (colour ? SG_LOG_COLOUR : 0), of);
}
static void sg_log_piece(sg_str piece) { sg_log_piece_in(&sg_log_made, piece); }
static void sg_log_signed(int64_t value, const sg_place* place, int32_t bytes) {
    sg_log_whole_in(&sg_log_made, SG_LOG_SIGNED, (uint64_t)value, place, NULL, bytes);
}
static void sg_log_unsigned(uint64_t value, const sg_place* place, int32_t bytes) {
    sg_log_whole_in(&sg_log_made, SG_LOG_UNSIGNED, value, place, NULL, bytes);
}
static void sg_log_fraction(double value, const sg_place* place, bool single) { sg_log_fraction_in(&sg_log_made, value, place, NULL, single); }
static void sg_log_truth(bool value, const sg_place* place) { sg_log_truth_in(&sg_log_made, value, place, NULL); }
static void sg_log_text(sg_str value, const sg_place* place) { sg_log_text_in(&sg_log_made, value, place, NULL); }
/* A value of a type of the program: the text its place makes of it, and the text it writes of
   itself where that is another (a width, or a letter its type reads). */
static void sg_log_shown(sg_str shown, sg_str plain, const sg_place* place) {
    sg_log_block* b = &sg_log_made;
    bool same = plain.len == shown.len && sg_log_same(plain.ptr, shown.ptr, plain.len);
    if (!sg_log_item(b, SG_LOG_SHOWN, place, NULL, 25)) return;
    sg_log_put_text(b, shown);
    *sg_log_room(b, 1) = same;
    if (!same) sg_log_put_text(b, plain);
}
static void sg_log_field_text(sg_str name, sg_str value) { sg_log_text_in(&sg_log_made, value, NULL, &name); }
static void sg_log_field_whole(sg_str name, int64_t value) { sg_log_whole_in(&sg_log_made, SG_LOG_SIGNED, (uint64_t)value, NULL, &name, 8); }
static void sg_log_field_fraction(sg_str name, double value) { sg_log_fraction_in(&sg_log_made, value, NULL, &name, false); }
static void sg_log_field_truth(sg_str name, bool value) { sg_log_truth_in(&sg_log_made, value, NULL, &name); }

/* The writer: started at the first line (`sg_log_start`), it sleeps until a thread puts a line
   into a ring and wakes it. On Linux and macOS it is woken through a pipe, which a handler of a
   signal may write to; on Windows by a condition. */
#if defined(_WIN32)
static sg_mtx sg_log_sleep_lock = SG_MTX_INIT;
static sg_cnd sg_log_woken = SG_CND_INIT;
#else
static int sg_log_ends[2] = { -1, -1 };
#endif
/* By the thread whose ring holds `held` bytes that the writer has not taken. */
static void sg_log_wake(int64_t held) {
    __atomic_thread_fence(__ATOMIC_SEQ_CST);
    int asleep = __atomic_load_n(&sg_log_asleep, __ATOMIC_RELAXED);
    if (!asleep || (asleep == SG_LOG_RESTS && held < SG_LOG_RING / 4)) return;
#if defined(_WIN32)
    sg_mtx_lock(&sg_log_sleep_lock);
    if (__atomic_exchange_n(&sg_log_asleep, 0, __ATOMIC_SEQ_CST)) sg_cnd_signal(&sg_log_woken);
    sg_mtx_unlock(&sg_log_sleep_lock);
#else
    if (__atomic_exchange_n(&sg_log_asleep, 0, __ATOMIC_SEQ_CST)) {
        char one = 1;
        ssize_t written = write(sg_log_ends[1], &one, 1);
        (void)written;
    }
#endif
}
/* A ring holds `bytes` or more that the writer has not taken, or a count of lines it dropped. */
static bool sg_log_waiting(int64_t bytes) {
    __atomic_thread_fence(__ATOMIC_SEQ_CST);
    for (sg_log_ring* r = __atomic_load_n(&sg_log_rings, __ATOMIC_ACQUIRE); r; r = r->next) {
        if (__atomic_load_n(&r->head, __ATOMIC_ACQUIRE) - __atomic_load_n(&r->tail, __ATOMIC_RELAXED) >= bytes || __atomic_load_n(&r->dropped, __ATOMIC_RELAXED)) return true;
    }
    return false;
}
/* The writer sleeps until there is a line. Where it `rests`, since lines keep coming, it sleeps for a millisecond, unless
   a ring fills up, and then writes what has come: in a server with a line for each answer it was woken for every fourth
   of them (choice 4671). On Windows a wait so short takes up to 16 ms: there it sleeps until the next line. */
static void sg_log_sleep(bool rests) {
#if defined(_WIN32)
    (void)rests;
    sg_mtx_lock(&sg_log_sleep_lock);
    __atomic_store_n(&sg_log_asleep, 1, __ATOMIC_SEQ_CST);
    if (!sg_log_waiting(1)) sg_cnd_wait(&sg_log_woken, &sg_log_sleep_lock);
    __atomic_store_n(&sg_log_asleep, 0, __ATOMIC_RELAXED);
    sg_mtx_unlock(&sg_log_sleep_lock);
#else
    __atomic_store_n(&sg_log_asleep, rests ? SG_LOG_RESTS : 1, __ATOMIC_SEQ_CST);
    if (!sg_log_waiting(rests ? SG_LOG_RING / 4 : 1)) {
        struct pollfd p = { sg_log_ends[0], POLLIN, 0 };
        int told;
        while ((told = poll(&p, 1, rests ? 1 : -1)) < 0 && errno == EINTR) {}
        char sink[64];
        if (told > 0) while (read(sg_log_ends[0], sink, sizeof sink) > 0) {}
    }
    __atomic_store_n(&sg_log_asleep, 0, __ATOMIC_RELAXED);
#endif
}

/* The runtime's own lines: how many lines were left out (choice 4006), and a file that does not
   take a batch (3010). Each is made as a line of the program is, from a template of its own. No
   program is given one of these records, which have no pieces (`SG_TEMPLATE_PIECES`): a feed gives
   the first two as templates of the program (`sg_log_feed_open`), and the third goes to the
   standard error alone. */
static const sg_template sg_log_left_many = { .text = { (uint8_t*)"{left} lines were left out", 26, 0 }, .file = { (uint8_t*)"", 0, 0 } };
static const sg_template sg_log_left_one = { .text = { (uint8_t*)"{left} line was left out", 24, 0 }, .file = { (uint8_t*)"", 0, 0 } };
static const sg_place sg_log_left_many_place = { &sg_log_left_many, 0, 0, { (uint8_t*)"left", 4, 0 }, { (uint8_t*)"", 0, 0 }, 0, 0 };
static const sg_place sg_log_left_one_place = { &sg_log_left_one, 0, 0, { (uint8_t*)"left", 4, 0 }, { (uint8_t*)"", 0, 0 }, 0, 0 };
#define SG_LOG_TOLD "the log cannot write to its file ({error}); its lines go to the standard error until it can"
static const sg_template sg_log_told = { .text = { (uint8_t*)SG_LOG_TOLD, sizeof SG_LOG_TOLD - 1, 0 }, .file = { (uint8_t*)"", 0, 0 } };
static const sg_place sg_log_told_place = { &sg_log_told, 0, 0, { (uint8_t*)"error", 5, 0 }, { (uint8_t*)"", 0, 0 }, 0, 0 };
/* The category of the runtime's lines about the log, `std.log`; -1 until it is asked for. */
static int32_t sg_log_own = -1;
static int32_t sg_log_own_category(void) {
    int32_t own = __atomic_load_n(&sg_log_own, __ATOMIC_RELAXED);
    if (own < 0) {
        own = sg_log_category(SG_STR("std.log", 7));
        __atomic_store_n(&sg_log_own, own, __ATOMIC_RELAXED);
    }
    return own;
}

/* The thread's ring: the one of a thread that has ended whose lines are out, or a new one. */
static void sg_log_start(void);
static sg_log_ring* sg_log_take_ring(void) {
    sg_mtx_lock(&sg_log_lock);
    sg_log_ring* r = NULL;
    for (sg_log_ring* at = sg_log_rings; at; at = at->next) {
        if (__atomic_load_n(&at->ended, __ATOMIC_ACQUIRE) && at->tail == __atomic_load_n(&at->head, __ATOMIC_ACQUIRE) && at->out == at->tail) {
            r = at;
            break;
        }
    }
    if (r) {
        r->ended = 0;
    } else {
        r = calloc(1, sizeof *r);
        uint8_t* bytes = malloc((size_t)SG_LOG_RING);
        if (!r || !bytes) abort();
        SG_KEPT(2);
        r->bytes = bytes;
        r->next = sg_log_rings;
        __atomic_store_n(&sg_log_rings, r, __ATOMIC_RELEASE);
    }
    if (!sg_log_started) sg_log_start();
    sg_mtx_unlock(&sg_log_lock);
    sg_log_made.ring = r;
    return r;
}
/* The `room` bytes left before the end of the ring are passed over; gives the head after them. */
static int64_t sg_log_skip_end(sg_log_ring* r, int64_t head, int64_t room) {
    uint32_t skip[2] = { (uint32_t)room, SG_LOG_SKIP };
    memcpy(r->bytes + (head & (SG_LOG_RING - 1)), skip, 8);
    __atomic_store_n(&r->head, head + room, __ATOMIC_RELEASE);
    return head + room;
}
/* The line made into the ring of the thread, `size` bytes of it, `padded` with its end. */
static void sg_log_commit(const uint8_t* line, int64_t size, int64_t padded) {
    sg_log_ring* r = sg_log_made.ring;
    if (__builtin_expect(r == NULL, 0)) r = sg_log_take_ring();
    int64_t head = __atomic_load_n(&r->head, __ATOMIC_RELAXED), tail = __atomic_load_n(&r->tail, __ATOMIC_ACQUIRE);
    int64_t at = head & (SG_LOG_RING - 1), room = SG_LOG_RING - at;
    if (head + padded + (room < padded ? room : 0) - tail > SG_LOG_RING) {
        /* The writer falls behind: this thread writes the rings out itself, as each line was written
           before there were rings, then puts its line in (choice 4010). */
        if (!sg_log_inside) {
            sg_log_flush();
            tail = __atomic_load_n(&r->tail, __ATOMIC_ACQUIRE);
            if (room < padded && tail == head) {
                /* The ring is empty, and the line fits neither before its end nor after it with the
                   end counted: the end is skipped and let go first, and the line has the whole ring. */
                head = sg_log_skip_end(r, head, room);
                sg_log_flush();
                tail = __atomic_load_n(&r->tail, __ATOMIC_ACQUIRE);
                at = 0;
                room = SG_LOG_RING;
            }
        }
        if (head + padded + (room < padded ? room : 0) - tail > SG_LOG_RING) {
            __atomic_fetch_add(&r->dropped, 1, __ATOMIC_RELAXED);
            sg_log_wake(SG_LOG_RING);
            return;
        }
    }
    if (room < padded) {
        head = sg_log_skip_end(r, head, room);
        at = 0;
    }
    memcpy(r->bytes + at, line, (size_t)size);
    __atomic_store_n(&r->head, head + padded, __ATOMIC_RELEASE);
    if (__builtin_expect(__atomic_load_n(&sg_log_alone, __ATOMIC_RELAXED), 0)) sg_log_flush();
    else sg_log_wake(head + padded - tail);
}
/* The line made at `at` of the block, timed and put into the ring. */
static void sg_log_put_in(sg_log_block* b, int64_t at) {
    int64_t size = b->len - at;
    b->len = at;
    sg_log_head h;
    memcpy(&h, b->bytes + at, sizeof h);
    h.size = (uint32_t)((size + 7) & ~(int64_t)7);
    h.used = (int32_t)size;
    h.time = sg_clock(CLOCK_REALTIME);
    h.stamp = sg_monotonic();
#if SG_LOG_FEEDS
    if (sg_task_now && sg_task_now->quiet) h.shape |= SG_LOG_QUIET;
#endif
    memcpy(b->bytes + at, &h, sizeof h);
    sg_log_commit(b->bytes + at, size, h.size);
}
/* A line that has no room in a line, or was made inside more lines than `SG_LOG_DEPTH`: a line of
   the runtime in its place says it was left out (choice 4006), so what is read keeps its order. */
static void sg_log_left_here(int shape) {
    sg_log_block b = { NULL, 0, 0, { 0 }, 0, 0, NULL };
    sg_log_begin_in(&b, 3, sg_log_own_category(), shape, &sg_log_left_one);
    sg_log_whole_in(&b, SG_LOG_SIGNED, 1, &sg_log_left_one_place, NULL, 8);
    sg_log_piece_in(&b, SG_STR(" line was left out", 18));
    sg_log_put_in(&b, 0);
    SG_KEPT(-1);
    free(b.bytes);
}
/* `System.logEnd()`: the line made is timed and goes into the ring, or a line that says it was
   left out goes in its place. */
static void sg_log_end(void) {
    sg_log_block* b = &sg_log_made;
    if (b->depth == 0) return;
    int depth = --b->depth;
    if (depth >= SG_LOG_DEPTH || (b->over & (1u << depth))) {
        int at = depth < SG_LOG_DEPTH ? depth : SG_LOG_DEPTH - 1;
        uint8_t shape = b->bytes[b->marks[at] + offsetof(sg_log_head, shape)];
        if (depth < SG_LOG_DEPTH) {
            b->len = b->marks[depth];
            b->over &= ~(1u << depth);
        }
        sg_log_left_here(shape);
        return;
    }
    sg_log_put_in(b, b->marks[depth]);
}
/* A panic on this thread: the lines it was making are left. */
static void sg_log_dropped_made(void) {
    sg_log_made.depth = 0;
    sg_log_made.len = 0;
    sg_log_made.over = 0;
}
/* The end of a thread the runtime started, or of a task on one that goes on to the next: its block is
   let go, and its ring goes to another thread once its lines are out. */
static void sg_log_thread_end(void) {
    sg_log_block* b = &sg_log_made;
    if (b->ring) __atomic_store_n(&b->ring->ended, 1, __ATOMIC_RELEASE);
    if (b->bytes) {
        SG_KEPT(-1);
        free(b->bytes);
    }
    memset(b, 0, sizeof *b);
}

/* Formatting a line. */
typedef struct { const uint8_t* at; } sg_log_reader;
typedef struct { const uint8_t* ptr; int64_t len; uint64_t full; } sg_log_text_read;
typedef struct {
    int kind;
    bool field;
    const sg_place* place;
    sg_log_text_read name, text, plain;
    bool same;
    int bytes;
    uint64_t bits;
    double fraction;
    bool truth;
} sg_log_value;
static sg_log_text_read sg_log_read_text(sg_log_reader* r) {
    sg_log_text_read t;
    uint32_t len;
    memcpy(&t.full, r->at, 8);
    memcpy(&len, r->at + 8, 4);
    t.ptr = r->at + 12;
    t.len = len;
    r->at += 12 + len;
    return t;
}
/* The next item of a line, false at its end. */
static bool sg_log_next(sg_log_reader* r, const uint8_t* end, sg_log_value* v) {
    if (r->at >= end) return false;
    uint8_t tag = *r->at++;
    v->kind = tag & ~SG_LOG_FIELD;
    v->field = (tag & SG_LOG_FIELD) != 0;
    v->place = NULL;
    v->same = true;
    if (v->kind == SG_LOG_PIECE) {
        uint32_t len;
        memcpy(&len, r->at, 4);
        v->text = (sg_log_text_read){ r->at + 4, len, len };
        r->at += 4 + len;
        return true;
    }
    if (v->field) v->name = sg_log_read_text(r);
    else {
        memcpy(&v->place, r->at, 8);
        r->at += 8;
    }
    switch (v->kind) {
    case SG_LOG_SIGNED:
    case SG_LOG_UNSIGNED:
        v->bytes = r->at[0];
        memcpy(&v->bits, r->at + 1, 8);
        r->at += 9;
        break;
    case SG_LOG_FRACTION:
        v->bytes = r->at[0];
        memcpy(&v->fraction, r->at + 1, 8);
        r->at += 9;
        break;
    case SG_LOG_TRUTH:
        v->truth = *r->at++ != 0;
        break;
    case SG_LOG_TEXT:
        v->text = sg_log_read_text(r);
        break;
    default:
        v->text = sg_log_read_text(r);
        v->same = *r->at++ != 0;
        if (!v->same) v->plain = sg_log_read_text(r);
    }
    return true;
}
/* The character whose first byte is at `p`, into `code`; how many bytes it takes. */
static int sg_log_char(const uint8_t* p, uint32_t* code) {
    uint8_t c = p[0];
    if (c < 0x80) { *code = c; return 1; }
    if (c >= 0xF0) { *code = ((uint32_t)(c & 7) << 18) | ((uint32_t)(p[1] & 63) << 12) | ((uint32_t)(p[2] & 63) << 6) | (p[3] & 63); return 4; }
    if (c >= 0xE0) { *code = ((uint32_t)(c & 15) << 12) | ((uint32_t)(p[1] & 63) << 6) | (p[2] & 63); return 3; }
    *code = ((uint32_t)(c & 31) << 6) | (p[1] & 63);
    return 2;
}
/* Room for `n` bytes more, asked for where it is written. */
static inline void sg_log_need(sg_string* out, int64_t n) {
    if (__builtin_expect(out->cap - out->len < n, 0)) sg_room(out, n);
}
/* A few bytes the runtime writes of its own. */
static inline __attribute__((always_inline)) void sg_log_put(sg_string* out, const char* bytes, int64_t n) {
    sg_log_need(out, n);
    memcpy(out->ptr + out->len, bytes, (size_t)n);
    out->len += n;
}
/* The top bit of each byte of eight that may not be written as it is: one below the space, `"`, `\`,
   DEL, and one of a character past ASCII, which is asked about by its code. No byte carries into the
   next, so each is told of by itself. */
static inline uint64_t sg_log_looked(uint64_t eight) {
    uint64_t low = eight & ~SG_BYTES_HI;
    uint64_t plain = (low + 0x60 * SG_BYTES_LO) & ((low ^ '"' * SG_BYTES_LO) + 0x7F * SG_BYTES_LO)
        & ((low ^ '\\' * SG_BYTES_LO) + 0x7F * SG_BYTES_LO) & ~(low + SG_BYTES_LO);
    return (~plain | eight) & SG_BYTES_HI;
}
/* The `n` bytes at `p`, fewer than eight, and zeros after them, with none read past them. */
static inline uint64_t sg_log_last(const uint8_t* p, int64_t n) {
    if (n >= 4) {
        uint32_t first, last;
        memcpy(&first, p, 4);
        memcpy(&last, p + n - 4, 4);
        return SG_LE32(first) | (uint64_t)SG_LE32(last) << (8 * (n - 4));
    }
    return n ? p[0] | (uint64_t)p[n / 2] << (8 * (n / 2)) | (uint64_t)p[n - 1] << (8 * (n - 1)) : 0;
}
/* Whether the character at `p`, past ASCII and with the code `code`, is one `sg_hides` tells of. Most
   letters start with a byte under which none of those lies, as `sg_sink_plain` says. */
static inline bool sg_log_hidden(const uint8_t* p, uint32_t code) {
    uint8_t c = p[0];
    if ((c >= 0xC3 && c <= 0xCC) || (c >= 0xCE && c <= 0xD7) || (c >= 0xE4 && c <= 0xEC)) return false;
    return sg_hides(code);
}
static uint8_t* sg_log_at_hex(uint8_t* at, uint32_t code, int least) { return at + sg_hex_digits((char*)at, code, least, false); }
/* The text with a backslash and every character that is not seen or drives a terminal escaped
   (`sg_hides`): `\n`, `\r` and `\t` by their letter, `\\` for the backslash, the others as `\u001b`
   and, past U+FFFF, as `\u{e0041}`, which `std`'s `UnicodeCategory.escape` writes too, or with `json`
   as a pair of `\u` and four digits. With `quote`, a `"` is `\"` too. Each eight bytes are copied as
   they are looked at, and what is not to be escaped among them stays (choice 4363). */
static void sg_log_escaped(sg_string* out, const uint8_t* p, int64_t len, bool quote, bool json) {
    /* Room for what is left and for the most one character becomes (12 bytes), with a word past it. */
    sg_log_need(out, len + 24);
    uint8_t* to = out->ptr + out->len;
    int64_t at = 0;
    while (at < len) {
        int64_t left = len - at;
        uint64_t eight;
        if (left >= 8) {
            memcpy(&eight, p + at, 8);
            memcpy(to, &eight, 8);
            eight = sg_log_looked(SG_LE64(eight));
            left = 8;
        } else {
            uint64_t last = sg_log_last(p + at, left);
            eight = sg_log_looked(last) & (((uint64_t)1 << (8 * left)) - 1);
            last = SG_LE64(last);
            memcpy(to, &last, 8);
        }
        if (!eight) {
            at += left;
            to += left;
            continue;
        }
        int before = __builtin_ctzll(eight) >> 3;
        at += before;
        to += before;
        /* What stopped it, and the characters past ASCII that follow. */
        do {
            uint32_t code;
            int size = sg_log_char(p + at, &code);
            if (code >= 0x80 ? !sg_log_hidden(p + at, code) : code == '"' && !quote) {
                for (int i = 0; i < size; i++) *to++ = p[at++];
                continue;
            }
            *to++ = '\\';
            if (code == '\\' || code == '"') *to++ = (uint8_t)code;
            else if (code == '\n') *to++ = 'n';
            else if (code == '\r') *to++ = 'r';
            else if (code == '\t') *to++ = 't';
            else {
                *to++ = 'u';
                if (code <= 0xFFFF) to = sg_log_at_hex(to, code, 4);
                else if (json) {
                    to = sg_log_at_hex(to, 0xD800 + ((code - 0x10000) >> 10), 4);
                    *to++ = '\\';
                    *to++ = 'u';
                    to = sg_log_at_hex(to, 0xDC00 + ((code - 0x10000) & 0x3FF), 4);
                } else {
                    *to++ = '{';
                    to = sg_log_at_hex(to, code, 1);
                    *to++ = '}';
                }
            }
            at += size;
            out->len = to - out->ptr;
            sg_log_need(out, len - at + 24);
            to = out->ptr + out->len;
        } while (at < len && p[at] >= 0x80);
    }
    out->len = to - out->ptr;
}
/* A text of JSON, in quotes. */
static void sg_log_json_text(sg_string* out, const uint8_t* p, int64_t len) {
    sg_log_put(out, "\"", 1);
    sg_log_escaped(out, p, len, true, true);
    sg_log_put(out, "\"", 1);
}
/* A name or a text value of a field in a line of text: as it is, or in quotes where it is empty or
   holds a space, a quote, an `=` or a character `sg_log_escaped` escapes (choice 3995). */
static void sg_log_pair_text(sg_string* out, const uint8_t* p, int64_t len) {
    bool plain = len > 0;
    for (int64_t at = 0; plain && at < len;) {
        uint32_t code;
        at += sg_log_char(p + at, &code);
        if (code == ' ' || code == '"' || code == '=' || code == '\\' || sg_hides(code)) plain = false;
    }
    if (plain) {
        sg_put(out, p, len);
        return;
    }
    sg_put(out, "\"", 1);
    sg_log_escaped(out, p, len, true, false);
    sg_put(out, "\"", 1);
}
/* What a text value cut at 16 KiB ends with: how long it was (choice 4005). */
static void sg_log_cut_said(sg_string* out, const sg_log_text_read* t) {
    if (t->full <= (uint64_t)t->len) return;
    sg_put(out, "\xe2\x80\xa6(", 4);
    sg_put_uint(out, (unsigned long long)t->full);
    sg_put(out, " bytes, cut)", 12);
}
/* A text value and how it was cut, into `out` as it is. */
static void sg_log_text_whole(sg_string* out, const sg_log_text_read* t) {
    sg_put(out, t->ptr, t->len);
    sg_log_cut_said(out, t);
}
static uint64_t sg_log_bits(const sg_log_value* v) {
    return v->bytes >= 8 ? v->bits : v->bits & (((uint64_t)1 << (8 * v->bytes)) - 1);
}
/* A value of the template as `$"..."` writes it at its place, into `shown` (emptied first). A
   place with no width and no letter is written in place, as `print` writes the value. */
static void sg_log_shown_text(sg_string* shown, const sg_log_value* v) {
    shown->len = 0;
    bool plain = v->place->width == 0 && v->place->code == 0;
    sg_string made = { NULL, 0, 0 };
    switch (v->kind) {
    case SG_LOG_SIGNED:
        if (plain) {
            sg_put_int(shown, (long long)(int64_t)v->bits);
            return;
        }
        made = sg_place_int(v->place, (int64_t)v->bits, sg_log_bits(v), true);
        break;
    case SG_LOG_UNSIGNED:
        if (plain) {
            sg_put_uint(shown, (unsigned long long)v->bits);
            return;
        }
        made = sg_place_int(v->place, (int64_t)v->bits, v->bits, false);
        break;
    case SG_LOG_FRACTION:
        if (plain && v->bytes) {
            sg_put_float(shown, (float)v->fraction);
            return;
        }
        if (plain) {
            sg_put_double(shown, v->fraction);
            return;
        }
        made = sg_place_float(v->place, v->fraction, v->bytes != 0);
        break;
    case SG_LOG_TRUTH:
        made = sg_place_pad(v->place, v->truth ? SG_LIT("true", 4) : SG_LIT("false", 5));
        break;
    case SG_LOG_TEXT:
        if (v->place->width == 0) {
            sg_log_text_whole(shown, &v->text);
            return;
        }
        /* `sg_place_pad` takes the text: it gives it back, or lets it go and gives a longer one. */
        sg_log_text_whole(&made, &v->text);
        made = sg_place_pad(v->place, made);
        break;
    default:
        sg_log_text_whole(shown, &v->text);
        return;
    }
    sg_put(shown, made.ptr, made.len);
    if (made.cap > 0) free(made.ptr);
}
/* A value of the template in the message, at the end of `out`, escaped as `sg_log_escaped` escapes: a
   value with no width or letter straight there, any other through `shown`. */
static void sg_log_message_value(sg_string* out, const sg_log_value* v, sg_string* shown, bool json) {
    bool plain = v->place->width == 0 && v->place->code == 0;
    if (plain && v->kind <= SG_LOG_TRUTH) {
        sg_log_need(out, 48);
        if (v->kind == SG_LOG_SIGNED) sg_put_int(out, (long long)(int64_t)v->bits);
        else if (v->kind == SG_LOG_UNSIGNED) sg_put_uint(out, (unsigned long long)v->bits);
        else if (v->kind == SG_LOG_TRUTH) sg_puts(out, v->truth ? "true" : "false");
        else if (v->bytes) sg_put_float(out, (float)v->fraction);
        else sg_put_double(out, v->fraction);
        return;
    }
    if (v->kind == SG_LOG_SHOWN || (v->kind == SG_LOG_TEXT && v->place->width == 0)) {
        sg_log_escaped(out, v->text.ptr, v->text.len, json, json);
        sg_log_cut_said(out, &v->text);
        return;
    }
    sg_log_shown_text(shown, v);
    sg_log_escaped(out, shown->ptr, shown->len, json, json);
}
/* A field's value as it is, into `out`: a number as `$"{value}"` writes it, a text in quotes for
   JSON or as `sg_log_pair_text` writes it (choices 3974, 3975, 3995). A `ulong` past `long.MAX` is a
   text, and a fraction that is not finite is a text in JSON, which has no number for it. */
static void sg_log_field_value(sg_string* out, const sg_log_value* v, bool json, sg_string* scratch) {
    sg_log_need(out, 48);
    switch (v->kind) {
    case SG_LOG_SIGNED:
        sg_put_int(out, (long long)(int64_t)v->bits);
        return;
    case SG_LOG_UNSIGNED:
        if (v->bits > (uint64_t)INT64_MAX && json) {
            sg_put(out, "\"", 1);
            sg_put_uint(out, (unsigned long long)v->bits);
            sg_put(out, "\"", 1);
        } else sg_put_uint(out, (unsigned long long)v->bits);
        return;
    case SG_LOG_FRACTION:
        if (json && !isfinite(v->fraction)) {
            sg_put(out, "\"", 1);
            sg_put_double(out, v->fraction);
            sg_put(out, "\"", 1);
        } else sg_put_double(out, v->fraction);
        return;
    case SG_LOG_TRUTH:
        if (v->truth) sg_log_put(out, "true", 4);
        else sg_log_put(out, "false", 5);
        return;
    default: {
        const sg_log_text_read* t = v->same ? &v->text : &v->plain;
        if (json) {
            sg_log_put(out, "\"", 1);
            sg_log_escaped(out, t->ptr, t->len, true, true);
            sg_log_cut_said(out, t);
            sg_log_put(out, "\"", 1);
        } else if (t->full <= (uint64_t)t->len) sg_log_pair_text(out, t->ptr, t->len);
        else {
            scratch->len = 0;
            sg_log_text_whole(scratch, t);
            sg_log_pair_text(out, scratch->ptr, scratch->len);
        }
    }
    }
}
/* The name of a value of the template: what it is written by (choice 3974). */
static sg_str sg_log_name_of(const sg_log_value* v) {
    if (v->field) return (sg_str){ v->name.ptr, v->name.len };
    return (sg_str){ v->place->written.ptr, v->place->written.len };
}
/* The names of the values of the template, one after another in the bytes of `names`, gathered as the
   message is made, so that no value is read again for each of the others (choice 4363). */
static void sg_log_name_add(sg_string* names, const sg_log_value* v) {
    sg_str name = sg_log_name_of(v);
    sg_log_need(names, (int64_t)sizeof name);
    memcpy(names->ptr + names->len, &name, sizeof name);
    names->len += (int64_t)sizeof name;
}
/* Whether `name` is one of the first `count` of them, or of all with `count` below 0. */
static bool sg_log_named(const sg_string* names, int64_t count, sg_str name) {
    const sg_str* each = (const sg_str*)(const void*)names->ptr;
    if (count < 0) count = names->len / (int64_t)sizeof *each;
    for (int64_t i = 0; i < count; i++)
        if (each[i].len == name.len && sg_log_same(each[i].ptr, name.ptr, name.len)) return true;
    return false;
}
static inline void sg_log_two(char* at, int64_t value) {
    at[0] = (char)('0' + value / 10);
    at[1] = (char)('0' + value % 10);
}
/* The time in UTC to the millisecond: `2026-11-19T20:15:03.123Z`. */
static void sg_log_time(sg_string* out, int64_t ns) {
    int64_t seconds = ns >= 0 ? ns / 1000000000 : -((-ns + 999999999) / 1000000000);
    int64_t millis = (ns - seconds * 1000000000) / 1000000;
    int64_t days = seconds >= 0 ? seconds / 86400 : -((-seconds + 86399) / 86400);
    int64_t time = seconds - days * 86400;
    days += 719468;
    int64_t era = (days >= 0 ? days : days - 146096) / 146097;
    int64_t doe = days - era * 146097;
    int64_t yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    int64_t doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    int64_t mp = (5 * doy + 2) / 153;
    int64_t day = doy - (153 * mp + 2) / 5 + 1;
    int64_t month = mp < 10 ? mp + 3 : mp - 9;
    int64_t year = yoe + era * 400 + (month <= 2);
    sg_put_int_least(out, year, 4);
    char rest[20] = "-00-00T00:00:00.000Z";
    sg_log_two(rest + 1, month);
    sg_log_two(rest + 4, day);
    sg_log_two(rest + 7, time / 3600);
    sg_log_two(rest + 10, time / 60 % 60);
    sg_log_two(rest + 13, time % 60);
    rest[16] = (char)('0' + millis / 100);
    sg_log_two(rest + 17, millis % 100);
    sg_log_put(out, rest, 20);
}
static const char* const sg_log_names[] = { "TRACE", "DEBUG", "INFO ", "WARN ", "ERROR" };
static const char* const sg_log_json_names[] = { "trace", "debug", "info", "warn", "error", "off" };
static const char* const sg_log_colours[] = { "\x1b[90m", "\x1b[34m", "\x1b[32m", "\x1b[33m", "\x1b[1;31m" };
/* A line, as text (choice 3995) or with `json` as one line of JSON (3974, 3994), at the end of `out`; with
   `colour`, its level coloured. `scratch` is a text the writer keeps for the values. */
static void sg_log_format(sg_string* out, const uint8_t* line, bool json, bool colour, sg_string* scratch) {
    sg_log_head h;
    memcpy(&h, line, sizeof h);
    const uint8_t* items = line + sizeof h;
    const uint8_t* end = line + h.used;
    sg_string value = { NULL, 0, 0 };
    sg_log_reader r = { items };
    sg_log_value v;
    int level = h.level < 5 ? h.level : 4;
    if (json) {
        sg_log_put(out, "{\"time\":\"", 9);
        sg_log_time(out, h.time);
        sg_log_put(out, "\",\"level\":\"", 11);
        sg_puts(out, sg_log_json_names[h.level < 6 ? h.level : 5]);
        sg_log_put(out, "\"", 1);
        if (h.category >= 0) {
            sg_str name = sg_log_category_name(h.category);
            sg_log_put(out, ",\"category\":", 12);
            sg_log_json_text(out, name.ptr, name.len);
        }
        /* The message, with the names of the values of the template gathered in `scratch`, and where the
           first of them is and the last field of the logger ends (choice 4363). */
        sg_log_put(out, ",\"message\":\"", 12);
        scratch->len = 0;
        const uint8_t* at = items;
        const uint8_t* first = end;
        const uint8_t* fields_end = items;
        for (; sg_log_next(&r, end, &v); at = r.at) {
            if (v.kind == SG_LOG_PIECE) sg_log_escaped(out, v.text.ptr, v.text.len, true, true);
            else if (v.field) fields_end = r.at;
            else {
                if (first == end) first = at;
                sg_log_name_add(scratch, &v);
                sg_log_message_value(out, &v, &value, true);
            }
        }
        sg_log_put(out, "\",\"template\":", 13);
        sg_log_json_text(out, h.of->text.ptr, h.of->text.len);
        bool any = false;
        /* The values of the template, a name written twice kept once, then the fields of the
           logger the template does not name. */
        for (int pass = 0; pass < 2; pass++) {
            r.at = pass == 0 ? first : items;
            const uint8_t* stop = pass == 0 ? end : fields_end;
            for (int64_t index = 0; sg_log_next(&r, stop, &v);) {
                if (v.kind == SG_LOG_PIECE || v.field != (pass == 1)) continue;
                sg_str name = sg_log_name_of(&v);
                if (sg_log_named(scratch, pass == 0 ? index++ : -1, name)) continue;
                if (any) sg_log_put(out, ",", 1);
                else sg_log_put(out, ",\"fields\":{", 11);
                any = true;
                sg_log_json_text(out, name.ptr, name.len);
                sg_log_put(out, ":", 1);
                sg_log_field_value(out, &v, true, &value);
            }
        }
        if (any) sg_log_put(out, "}", 1);
        sg_log_put(out, "}\n", 2);
    } else {
        sg_log_time(out, h.time);
        sg_log_put(out, " ", 1);
        const char* name = sg_log_names[level];
        if (colour) {
            sg_puts(out, sg_log_colours[level]);
            sg_log_put(out, name, name[4] == ' ' ? 4 : 5);
            sg_log_put(out, "\x1b[0m", 4);
            if (name[4] == ' ') sg_log_put(out, " ", 1);
        } else sg_log_put(out, name, 5);
        sg_log_put(out, " ", 1);
        if (h.category >= 0) {
            sg_str category = sg_log_category_name(h.category);
            sg_log_escaped(out, category.ptr, category.len, false, false);
            sg_log_put(out, ": ", 2);
        }
        while (sg_log_next(&r, end, &v)) {
            if (v.kind == SG_LOG_PIECE) sg_log_escaped(out, v.text.ptr, v.text.len, false, false);
            else if (!v.field) sg_log_message_value(out, &v, &value, false);
        }
        r.at = items;
        while (sg_log_next(&r, end, &v)) {
            if (!v.field) continue;
            sg_log_put(out, " ", 1);
            sg_log_pair_text(out, v.name.ptr, v.name.len);
            sg_log_put(out, "=", 1);
            sg_log_field_value(out, &v, false, &value);
        }
        sg_log_put(out, "\n", 1);
    }
    if (value.cap > 0) free(value.ptr);
}

/* A line of the runtime made in `b`: its size and its time are put in. */
static void sg_log_own_made(sg_log_block* b) {
    sg_log_head h;
    memcpy(&h, b->bytes, sizeof h);
    h.used = (int32_t)b->len;
    h.size = (uint32_t)((b->len + 7) & ~(int64_t)7);
    (void)sg_log_room(b, h.size - b->len);
    h.time = sg_clock(CLOCK_REALTIME);
    memcpy(b->bytes, &h, sizeof h);
}
static void sg_log_own_line(sg_string* out, sg_log_block* b, bool colour) {
    sg_log_own_made(b);
    sg_log_head h;
    memcpy(&h, b->bytes, sizeof h);
    sg_string scratch = { NULL, 0, 0 };
    sg_log_format(out, b->bytes, (h.shape & SG_LOG_JSON) != 0, colour, &scratch);
    if (scratch.cap > 0) free(scratch.ptr);
}
/* The line that says `count` lines were left out, made in `b`. */
static void sg_log_left_make(sg_log_block* b, int64_t count, int shape) {
    bool one = count == 1;
    sg_log_begin_in(b, 3, sg_log_own_category(), shape, one ? &sg_log_left_one : &sg_log_left_many);
    sg_log_whole_in(b, SG_LOG_SIGNED, (uint64_t)count, one ? &sg_log_left_one_place : &sg_log_left_many_place, NULL, 8);
    sg_log_piece_in(b, one ? SG_STR(" line was left out", 18) : SG_STR(" lines were left out", 20));
}
static void sg_log_left_out(sg_string* out, int64_t count, bool colour) {
    sg_log_block b = { NULL, 0, 0, { 0 }, 0, 0, NULL };
    sg_log_left_make(&b, count, sg_log_writing.shape & SG_LOG_JSON);
    if (sg_log_console <= 3) sg_log_own_line(out, &b, colour);
    else sg_log_own_made(&b);
#if SG_LOG_FEEDS
    sg_log_feed_line(b.bytes);
#endif
    if (b.bytes) {
        SG_KEPT(-1);
        free(b.bytes);
    }
}

/* Writing a batch. Where it goes to the standard error, what was printed goes out first, and an
   output that takes nothing ends the program once the batch is written (choice 1547); a pipe
   whose reader is gone ends the program, as with `printError`. A batch the file does not take goes
   to the standard error, the first of a run after a line that tells why (choice 3010). */
/* The program is ending: its `atexit` functions run. */
static bool sg_log_exiting = false;
static void sg_log_to_standard_error(const uint8_t* bytes, int64_t len) {
    int code = sg_out_try_flush();
    sg_err_hold(stderr);
#if !defined(_WIN32)
    int kept = errno;
    errno = 0;
    size_t written = fwrite(bytes, 1, (size_t)len, stderr);
    if (written < (size_t)len && errno == EPIPE && !__atomic_load_n(&sg_out_ended, __ATOMIC_ACQUIRE)) {
        signal(SIGPIPE, SIG_DFL);
        raise(SIGPIPE);
    }
    errno = kept;
#else
    (void)fwrite(bytes, 1, (size_t)len, stderr);
#endif
    sg_err_let_go(stderr);
    if (__builtin_expect(code != 0, 0)) sg_out_failed(code, __atomic_load_n(&sg_log_exiting, __ATOMIC_ACQUIRE));
}
static void sg_log_write_batch(void) {
    if (sg_log_writing.batch.len == 0) return;
    if (sg_log_to_file) {
        int code = sg_write_pipe(sg_log_fd, sg_log_writing.batch.ptr, sg_log_writing.batch.len);
        if (code == 0) sg_log_failing = false;
        else {
            if (!sg_log_failing) {
                sg_log_failing = true;
                sg_string told = { NULL, 0, 0 }, cause = { NULL, 0, 0 };
                sg_put_plain(&cause, (const char*)sg_log_path, sg_log_path_len);
                sg_put(&cause, ": ", 2);
                sg_log_cause(&cause, code);
                sg_log_block b = { NULL, 0, 0, { 0 }, 0, 0, NULL };
                sg_log_begin_in(&b, 3, -1, sg_log_writing.shape & SG_LOG_JSON, &sg_log_told);
                sg_log_piece_in(&b, SG_STR("the log cannot write to its file (", 34));
                sg_log_text_in(&b, (sg_str){ cause.ptr, cause.len }, &sg_log_told_place, NULL);
                sg_log_piece_in(&b, SG_STR("); its lines go to the standard error until it can", 50));
                sg_log_own_line(&told, &b, false);
                sg_log_to_standard_error(told.ptr, told.len);
                if (b.bytes) {
                    SG_KEPT(-1);
                    free(b.bytes);
                }
                if (told.cap > 0) free(told.ptr);
                if (cause.cap > 0) free(cause.ptr);
            }
            sg_log_to_standard_error(sg_log_writing.batch.ptr, sg_log_writing.batch.len);
        }
    } else sg_log_to_standard_error(sg_log_writing.batch.ptr, sg_log_writing.batch.len);
    sg_log_writing.batch.len = 0;
}
/* The lines taken so far are written, and the rings say so. */
static void sg_log_put_out(void) {
    sg_log_write_batch();
    for (sg_log_ring* r = sg_log_rings; r; r = r->next) __atomic_store_n(&r->out, r->tail, __ATOMIC_RELEASE);
}
/* The skipped end of a ring, before `limit`, passed over. */
static void sg_log_skip(sg_log_ring* r, int64_t limit) {
    while (r->tail < limit) {
        uint32_t first[2];
        memcpy(first, r->bytes + (r->tail & (SG_LOG_RING - 1)), 8);
        if (first[1] != SG_LOG_SKIP) return;
        __atomic_store_n(&r->tail, r->tail + first[0], __ATOMIC_RELEASE);
    }
}
/* One round: the lines the rings hold, in the order of their stamps. The heads are read twice, and
   a line is taken only where it was seen the first time and no line seen the second has a stamp
   before it: a line made after another the writer saw (by a task that moved to another thread) is
   seen by the second reading, and so the lines of a task keep its order (choice 3978).
   `sg_log_taken`: the bytes of all lines taken out of the rings so far. */
static int64_t sg_log_taken = 0;
static bool sg_log_round(bool colour, sg_string* scratch) {
    for (sg_log_ring* r = sg_log_rings; r; r = r->next) r->upto = __atomic_load_n(&r->head, __ATOMIC_ACQUIRE);
    for (sg_log_ring* r = sg_log_rings; r; r = r->next) r->seen = __atomic_load_n(&r->head, __ATOMIC_ACQUIRE);
    bool any = false;
    for (;;) {
        sg_log_ring* first = NULL;
        int64_t stamp = 0;
        for (sg_log_ring* r = sg_log_rings; r; r = r->next) {
            sg_log_skip(r, r->seen);
            if (r->tail >= r->seen) continue;
            int64_t its;
            memcpy(&its, r->bytes + (r->tail & (SG_LOG_RING - 1)) + offsetof(sg_log_head, stamp), 8);
            if (!first || its < stamp) {
                first = r;
                stamp = its;
            }
        }
        if (!first || first->tail >= first->upto) return any;
        const uint8_t* line = first->bytes + (first->tail & (SG_LOG_RING - 1));
        sg_log_head h;
        memcpy(&h, line, sizeof h);
        sg_log_writing.shape = h.shape;
        if (h.level >= sg_log_console || (h.shape & SG_LOG_ALWAYS)) sg_log_format(&sg_log_writing.batch, line, (h.shape & SG_LOG_JSON) != 0, colour && (h.shape & SG_LOG_COLOUR) != 0, scratch);
#if SG_LOG_FEEDS
        if (!(h.shape & SG_LOG_QUIET)) sg_log_feed_line(line);
#endif
        __atomic_store_n(&first->tail, first->tail + h.size, __ATOMIC_RELEASE);
        sg_log_taken += h.size;
        any = true;
        if (sg_log_writing.batch.len >= SG_LOG_BATCH) sg_log_put_out();
    }
}
/* Every line the rings hold written out, under `sg_log_lock`. */
static void sg_log_flush_held(void) {
    if (!sg_log_rings) return;
    if (!sg_log_writing.batch.ptr) {
        sg_room(&sg_log_writing.batch, SG_LOG_BATCH);
        SG_KEPT(1);
    }
    bool colour = !sg_log_to_file;
    sg_string scratch = { NULL, 0, 0 };
    int64_t left = 0;
    do {
        while (sg_log_round(colour, &scratch)) {}
        left = 0;
        for (sg_log_ring* r = sg_log_rings; r; r = r->next) left += __atomic_exchange_n(&r->dropped, 0, __ATOMIC_RELAXED);
        if (left) sg_log_left_out(&sg_log_writing.batch, left, colour && (sg_log_writing.shape & SG_LOG_COLOUR) != 0);
    } while (left);
    sg_log_put_out();
    if (scratch.cap > 0) free(scratch.ptr);
    if (sg_log_writing.batch.cap > SG_LOG_BATCH * 4) {
        SG_KEPT(-1);
        free(sg_log_writing.batch.ptr);
        sg_log_writing.batch = (sg_string){ NULL, 0, 0 };
    }
}
/* The same; gives `sg_log_taken`. */
static int64_t sg_log_flush(void) {
    if (__atomic_load_n(&sg_log_ended, __ATOMIC_ACQUIRE)) return 0;
    sg_mtx_lock(&sg_log_lock);
    bool inside = sg_log_inside;
    sg_log_inside = true;
    sg_log_flush_held();
    int64_t taken = sg_log_taken;
    sg_log_inside = inside;
    sg_mtx_unlock(&sg_log_lock);
    return taken;
}
/* `Log.setConsoleLevel`: the lines made before the call are written by the level before it. */
static void sg_log_set_console(int32_t level) {
    sg_mtx_lock(&sg_log_lock);
    bool inside = sg_log_inside;
    sg_log_inside = true;
    sg_log_flush_held();
    sg_log_console = level;
    sg_log_inside = inside;
    sg_mtx_unlock(&sg_log_lock);
}
/* `System.logAlways()`: the line this thread is making goes to the console whatever its level. */
static void sg_log_always(void) {
    sg_log_block* b = &sg_log_made;
    if (b->depth > 0 && b->depth <= SG_LOG_DEPTH) b->bytes[b->marks[b->depth - 1] + offsetof(sg_log_head, shape)] |= SG_LOG_ALWAYS;
}
/* Before the program writes to the output or the standard error: the lines made before it are
   written out first, where the log goes to the standard error (choice 3986). Each ring is read, its
   head against what is out of it, so that a line made before is seen on whatever thread the task
   now runs (4007). */
static void sg_log_before(void) {
    if (sg_log_inside || __atomic_load_n(&sg_log_to_file, __ATOMIC_RELAXED)) return;
    for (sg_log_ring* r = __atomic_load_n(&sg_log_rings, __ATOMIC_ACQUIRE); r; r = r->next) {
        if (__atomic_load_n(&r->head, __ATOMIC_ACQUIRE) != __atomic_load_n(&r->out, __ATOMIC_ACQUIRE)) {
            sg_log_flush();
            return;
        }
    }
}
/* A panic: what this thread was making is left, and every line made is written before the panic
   says why. */
static void sg_log_panic(void) {
    sg_log_dropped_made();
    if (!sg_log_inside && __atomic_load_n(&sg_log_rings, __ATOMIC_ACQUIRE)) sg_log_flush();
}
/* A panic that ends the program, or an output that takes nothing: nothing more is written, and the
   end of the program does not wait for the writer, which may wait for the streams this thread holds. */
static void sg_log_panic_ends(void) {
    __atomic_store_n(&sg_log_ended, true, __ATOMIC_RELEASE);
}
#if SG_COUNT
/* The blocks of the program counted at its end (`sg_blocks_left`) while the writer holds none it
   is formatting with. */
static bool sg_log_blocks_left(const char* ended, int64_t before) {
    if (!__atomic_load_n(&sg_log_rings, __ATOMIC_ACQUIRE)) return sg_blocks_left(ended, before);
    sg_log_flush();
    sg_mtx_lock(&sg_log_lock);
    sg_log_inside = true;
    bool left = sg_blocks_left(ended, before);
    sg_log_inside = false;
    sg_mtx_unlock(&sg_log_lock);
    return left;
}
#endif
/* The writer: it writes what the rings hold, then sleeps until a line comes, or rests while lines come (`sg_log_sleep`).
   It does not rest where they come faster than a byte in eight nanoseconds: a program that does little but log filled its
   ring before the writer was up again, and took twice as long with long lines. */
static SG_THREAD_MAIN(sg_log_main, arg) {
    (void)arg;
    int64_t taken = 0, at = sg_monotonic();
    for (;;) {
        int64_t more = sg_log_flush() - taken, now = sg_monotonic();
        sg_log_sleep(more > 0 && more * 8 < now - at);
        taken += more;
        at = now;
    }
    return SG_THREAD_END;
}
/* The end of the program: the lines are written out, and the block the thread that ends it made
   its lines in is let go, as the block of a thread the runtime started is at its end. */
static void sg_log_at_exit(void) {
    __atomic_store_n(&sg_log_exiting, true, __ATOMIC_RELEASE);
    sg_log_flush();
    sg_log_block* b = &sg_log_made;
    if (b->bytes && b->depth == 0) {
        SG_KEPT(-1);
        free(b->bytes);
        b->bytes = NULL;
        b->len = b->cap = 0;
    }
}
/* On a signal that ends the program (choice 4008), a fault, and on Windows Ctrl-C: nothing is
   formatted here, which a handler may not do, and no lock is taken, which the thread it stopped
   may hold; the writer is woken, and this waits for it to have written every ring out, half a
   second at most, before the program ends. A ring is read, never held. */
static void sg_log_wait_out(void) {
    if (!__atomic_load_n(&sg_log_rings, __ATOMIC_ACQUIRE) || __atomic_load_n(&sg_log_ended, __ATOMIC_ACQUIRE)) return;
#if defined(_WIN32)
    sg_log_wake(SG_LOG_RING);
#else
    if (__atomic_load_n(&sg_log_ends[1], __ATOMIC_ACQUIRE) < 0) return;
    char one = 1;
    ssize_t written = write(sg_log_ends[1], &one, 1);
    (void)written;
#endif
    for (int waited = 0; waited < 500; waited++) {
        bool out = true;
        for (sg_log_ring* r = __atomic_load_n(&sg_log_rings, __ATOMIC_ACQUIRE); r; r = r->next) {
            if (__atomic_load_n(&r->head, __ATOMIC_ACQUIRE) != __atomic_load_n(&r->out, __ATOMIC_ACQUIRE)) out = false;
        }
        if (out) return;
#if defined(_WIN32)
        Sleep(1);
#else
        struct timespec t = { 0, 1000000 };
        nanosleep(&t, NULL);
#endif
    }
}
#if defined(_WIN32)
/* Ctrl-C, Ctrl-Break, the console closed: Windows calls this on a thread of its own, before the
   handler that ends the program, which the next one is (choice 4008). */
static BOOL WINAPI sg_log_on_console(DWORD kind) {
    (void)kind;
    sg_log_wait_out();
    return FALSE;
}
#else
static const int sg_log_ending[] = { SIGINT, SIGTERM, SIGHUP, SIGQUIT };
static void sg_log_on_signal(int number) {
    int saved = errno;
    sg_log_wait_out();
    struct sigaction a;
    memset(&a, 0, sizeof a);
    a.sa_handler = SIG_DFL;
    sigemptyset(&a.sa_mask);
    sigaction(number, &a, NULL);
    raise(number);
    errno = saved;
}
#endif
/* The writer started, under `sg_log_lock`, with what ends the program writing the rings out
   first: its end, and a signal that ends it where nothing else listens for it, Ctrl-C on Windows.
   The writer does not take those signals, which a thread that waits for it does. A system that
   gives no thread has each line written by the thread that made it. */
static void sg_log_start(void) {
    sg_log_started = true;
    atexit(sg_log_at_exit);
#if !defined(_WIN32)
    int ends[2];
    if (pipe(ends) != 0) {
        __atomic_store_n(&sg_log_alone, true, __ATOMIC_RELAXED);
        return;
    }
    for (int i = 0; i < 2; i++) {
        (void)fcntl(ends[i], F_SETFD, FD_CLOEXEC);
        (void)fcntl(ends[i], F_SETFL, O_NONBLOCK);
    }
    sg_log_ends[0] = ends[0];
    __atomic_store_n(&sg_log_ends[1], ends[1], __ATOMIC_RELEASE);
    sigset_t ending, before;
    sigemptyset(&ending);
    for (size_t i = 0; i < sizeof sg_log_ending / sizeof sg_log_ending[0]; i++) sigaddset(&ending, sg_log_ending[i]);
    pthread_sigmask(SIG_BLOCK, &ending, &before);
#endif
    sg_thread thread;
    if (sg_thread_start(&thread, sg_log_main, NULL, true) != 0) __atomic_store_n(&sg_log_alone, true, __ATOMIC_RELAXED);
#if defined(_WIN32)
    if (!sg_log_alone) (void)SetConsoleCtrlHandler(sg_log_on_console, TRUE);
#else
    pthread_sigmask(SIG_SETMASK, &before, NULL);
    for (size_t i = 0; i < sizeof sg_log_ending / sizeof sg_log_ending[0]; i++) {
        struct sigaction now;
        if (sigaction(sg_log_ending[i], NULL, &now) != 0 || (now.sa_flags & SA_SIGINFO) || now.sa_handler != SIG_DFL) continue;
        struct sigaction a;
        memset(&a, 0, sizeof a);
        a.sa_handler = sg_log_on_signal;
        a.sa_flags = SA_RESTART;
        sigemptyset(&a.sa_mask);
        sigaction(sg_log_ending[i], &a, NULL);
    }
#endif
}
