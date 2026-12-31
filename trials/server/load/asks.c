/* The load of the servers of HTTP that no tool gives (choice 4409): requests of several shapes in turn, each
   answer held to its bytes; clients that ask once and then say nothing; events held to the moment they were
   due; and clients that send a few bytes at a time. What a tool does, `oha` and `h2load` do.

       asks HOST:PORT --ask REQUEST:ANSWER [--ask ...] [options]

   REQUEST is a file with the bytes of a request, head and body, sent as they are. ANSWER is a file whose first
   line is the status it is answered with and whose rest is the body, held to byte for byte; `ANSWER` with the
   status alone holds the answer to that and no more.

   The default is a closed loop: each connection sends the next request of the list when the last is answered,
   the first connection from the first request, the second from the second, and so on. The time of an answer is
   counted from the first byte of its request to the last of the answer.

   Options:
     --conns N        connections (50)
     --threads T      threads of this program, each with connections of its own (4)
     --duration S     seconds measured (10), after --warmup S seconds that are not (2); both begin when
                      every connection has had its first answer
     --silent         each connection asks once and then says nothing until the end. One the server closes
                      is counted as cut, not as failed
     --slow MS,BYTES  a request goes BYTES at a time, one piece each MS milliseconds. One the server closes
                      before it is whole is counted as cut, and is not opened again
     --events MS      each answer is a stream that does not end, of events `data: DUE` with what the file of
                      the answer holds after them, DUE in microseconds since 1970 and MS milliseconds after the
                      one before. The time of an event is from DUE to when it came. One that is due in the
                      measured time and has not come half a second after it is counted as missing
     --tell           with --events: the events are not the server's own but what one client says to others. For
                      each request of the list a connection more sends POST to its path, an event each MS
                      milliseconds, the requests in turn: DUE and what the file of the answer holds after it, without
                      the two ends of lines. It goes when it is due, whether the one before was answered or not, and
                      is to be answered with 204 (choice 4634)
     --sources K      the connections come from 127.0.0.1 to 127.0.0.K, for more than one range of ports

   It writes `ready` on a line of its own when every connection has had its first answer (its first event with
   --events), and one line of JSON when it ends. Exit code 0, or 1 when an answer was wrong or missing or a
   connection failed (the line says how many, the standard error says what the first were), or 2 for a wrong use.
   Linux (epoll) and macOS (kqueue). */

#define _GNU_SOURCE
#define PROGRAM "asks"
#include <inttypes.h>
#include <pthread.h>
#include <signal.h>
#include <strings.h>
#include "client.h"

#define MOST_LINE 16384

static int conns_n = 50, threads_n = 4, slow_bytes;
static double duration = 10, warmup = 2, slow_ms;
static int64_t events_us;
static bool silent, tell;

/* where in an answer a connection is */
enum { HEAD, BODY, CHUNK_SIZE, CHUNK, CHUNK_END, TRAILER, TO_CLOSE };

typedef struct {
    int fd;
    int index;
    int ask;
    bool connecting, asking, wants_out, answered_once;
    size_t out_at, allowed; /* --slow: how much of the request may be sent by now */
    int64_t sent_at;
    int state;
    char* line; /* what came of a line that is not whole yet */
    size_t line_len;
    int status;
    bool chunked, sized, closes, bad;
    int64_t left;
    size_t at; /* how far into the body */
    /* --events: how far into an event, its number, and the one before */
    int prefix_at;
    size_t tail_at;
    int64_t due, last_due;
} conn;

typedef struct {
    int id, poll, n, opening;
    conn* all;
    conn** again; /* those to be opened */
    int again_n;
    histogram* h;
    uint64_t answers, wrong, errors, cut, missing, bytes, reopened;
    int64_t start, ticks;
    char* in;
} worker;

static atomic_int answered_n;
static atomic_int errors_all;
/* the measured time, known once every connection has had an answer: by the clock that does not jump, and by the
   one the servers write in their events */
static _Atomic int64_t from_ns = INT64_MAX, to_ns = INT64_MAX, from_us = INT64_MAX, to_us = INT64_MAX;

static void usage(const char* why) {
    fprintf(stderr, "asks: %s\nusage: asks HOST:PORT --ask REQUEST:ANSWER [--ask ...] [--conns N] [--threads T] [--duration S]\n"
                    "  [--warmup S] [--silent] [--slow MS,BYTES] [--events MS [--tell]] [--sources K]\n", why);
    exit(2);
}

static int64_t wall_us(void) {
    struct timespec t;
    clock_gettime(CLOCK_REALTIME, &t);
    return (int64_t)t.tv_sec * 1000000 + t.tv_nsec / 1000;
}

static void poll_out(int p, conn* c, bool want) {
    if (c->wants_out == want) return;
    c->wants_out = want;
    poll_room(p, c->fd, c, want);
}

/* ---- a connection opened and closed. One that is to be opened again is, once what the poller gave has been
   gone through, so that nothing of it is taken for the new one's. */

static void shut(worker* w, conn* c, bool again) {
    if (c->connecting) w->opening--;
    close(c->fd);
    c->fd = -1;
    c->connecting = c->asking = false;
    free(c->line);
    c->line = NULL;
    c->line_len = 0;
    if (again) w->again[w->again_n++] = c;
}

static void failed(worker* w, conn* c, const char* why, int error) {
    SAY("connection %d, %s: %s%s%s\n", c->index, asks[c->ask].name, why, error ? ": " : "", error ? strerror(error) : "");
    w->errors++;
    atomic_fetch_add(&errors_all, 1);
    shut(w, c, true);
}

static void wrong(worker* w, conn* c, const char* why) {
    const ask* a = &asks[c->ask];
    SAY("connection %d, %s: %s (status %d, %zu bytes of body; %d and %zu expected)\n", c->index, a->name, why, c->status, c->at,
        a->status, a->body_size);
    w->wrong++;
    atomic_fetch_add(&errors_all, 1);
}

static void open_one(worker* w, conn* c) {
    c->fd = start_connecting(c->index);
    c->connecting = true;
    w->opening++;
    if (errno) {
        failed(w, c, "connect", errno);
        return;
    }
    poll_add(w->poll, c->fd, c);
    c->wants_out = true;
}

/* A connection has had its first answer, or never will; with the last of them the measured time is known. */
static void first(conn* c) {
    if (c->answered_once) return;
    c->answered_once = true;
    if (atomic_fetch_add(&answered_n, 1) + 1 < conns_n) return;
    int64_t from = now_ns() + (int64_t)(warmup * 1e9);
    int64_t from_wall = wall_us() + (int64_t)(warmup * 1e6);
    atomic_store(&from_us, from_wall);
    atomic_store(&to_us, from_wall + (int64_t)(duration * 1e6));
    atomic_store(&from_ns, from);
    atomic_store(&to_ns, from + (int64_t)(duration * 1e9));
    puts("ready");
    fflush(stdout);
}

/* A connection the server closed though it might have stayed: one that says nothing, or is slow. */
static void cut(worker* w, conn* c) {
    w->cut++;
    first(c);
    shut(w, c, false);
}

/* ---- requests */

/* As much of the request as goes now. False when the connection is gone. */
static bool push(worker* w, conn* c) {
    const ask* a = &asks[c->ask];
    size_t until = slow_ms > 0 && c->allowed < a->size ? c->allowed : a->size;
    while (c->out_at < until) {
        ssize_t n = send(c->fd, a->bytes + c->out_at, until - c->out_at, 0);
        if (n > 0) {
            c->out_at += (size_t)n;
        } else if (errno == EAGAIN || errno == EWOULDBLOCK) {
            poll_out(w->poll, c, true);
            return true;
        } else if (errno != EINTR) {
            if (slow_ms > 0) {
                cut(w, c);
            } else {
                failed(w, c, "a request not taken", errno);
            }
            return false;
        }
    }
    poll_out(w->poll, c, false);
    return true;
}

static bool begin(worker* w, conn* c) {
    c->asking = true;
    c->out_at = c->allowed = 0;
    c->state = HEAD;
    c->status = 0;
    c->prefix_at = 0;
    c->tail_at = 0;
    c->last_due = 0;
    c->sent_at = now_ns();
    return push(w, c);
}

/* ---- answers */

/* The answer is whole. False when the connection is not to be read any further. */
static bool answered(worker* w, conn* c) {
    const ask* a = &asks[c->ask];
    int64_t now = now_ns();
    if (c->status != a->status) wrong(w, c, "the status");
    else if (a->held && (c->bad || c->at != a->body_size)) wrong(w, c, "the body");
    else if (now >= atomic_load(&from_ns) && now < atomic_load(&to_ns)) {
        w->answers++;
        record(w->h, (uint64_t)(now - c->sent_at));
    }
    c->asking = false;
    first(c);
    c->ask = (c->ask + 1) % asks_n;
    if (c->closes) {
        if (silent) {
            cut(w, c);
        } else {
            w->reopened++;
            shut(w, c, true);
        }
        return false;
    }
    if (silent) {
        poll_out(w->poll, c, false);
        return true;
    }
    return begin(w, c);
}

/* Bytes of a stream of events, each `data: `, a number and the rest that is the same for all. */
static bool events(worker* w, conn* c, const char* p, size_t n) {
    static const char prefix[] = "data: ";
    const ask* a = &asks[c->ask];
    int64_t now = wall_us();
    while (n > 0) {
        if (c->prefix_at < 6) {
            if (*p != prefix[c->prefix_at]) return false;
            c->prefix_at++;
            c->due = 0;
            p++, n--;
        } else if (c->tail_at == 0 && *p >= '0' && *p <= '9') {
            c->due = c->due * 10 + (*p - '0');
            p++, n--;
        } else {
            size_t take = a->body_size - c->tail_at < n ? a->body_size - c->tail_at : n;
            if (memcmp(p, a->body + c->tail_at, take) != 0) return false;
            c->tail_at += take;
            p += take, n -= take;
            if (c->tail_at < a->body_size) continue;
            if (c->due == 0 || (c->last_due && c->due != c->last_due + events_us)) return false;
            c->last_due = c->due;
            c->prefix_at = 0;
            c->tail_at = 0;
            first(c);
            if (c->due >= atomic_load(&from_us) && c->due < atomic_load(&to_us)) {
                w->answers++;
                record(w->h, now > c->due ? (uint64_t)(now - c->due) * 1000 : 0);
            }
        }
    }
    return true;
}

static bool body(worker* w, conn* c, const char* p, size_t n) {
    const ask* a = &asks[c->ask];
    if (events_us) {
        if (events(w, c, p, n)) return true;
        wrong(w, c, "an event");
        shut(w, c, true);
        return false;
    }
    if (a->held && !c->bad && (c->at + n > a->body_size || memcmp(p, a->body + c->at, n) != 0)) c->bad = true;
    c->at += n;
    return true;
}

static const char* header(const char* line, const char* name) {
    size_t n = strlen(name);
    if (strncasecmp(line, name, n) != 0 || line[n] != ':') return NULL;
    line += n + 1;
    while (*line == ' ' || *line == '\t') line++;
    return line;
}

/* One line of a head, of the sizes of the chunks or of what follows them. False when the connection is gone. */
static bool took_line(worker* w, conn* c, char* line, size_t n) {
    if (n > 0 && line[n - 1] == '\r') n--;
    line[n] = 0;
    const char* v;
    char* end;
    switch (c->state) {
        case HEAD:
            if (c->status == 0) {
                if (strncmp(line, "HTTP/1.1 ", 9) != 0 || (c->status = atoi(line + 9)) < 100) {
                    failed(w, c, "what came is not an answer", 0);
                    return false;
                }
                c->chunked = c->sized = c->closes = c->bad = false;
                c->left = 0;
                c->at = 0;
                return true;
            }
            if (n > 0) {
                if ((v = header(line, "content-length"))) c->sized = true, c->left = strtoll(v, NULL, 10);
                else if ((v = header(line, "transfer-encoding"))) c->chunked = strcasecmp(v, "chunked") == 0;
                else if ((v = header(line, "connection"))) c->closes = strcasecmp(v, "close") == 0;
                return true;
            }
            if (c->status < 200) {
                c->status = 0;
                return true;
            }
            if (c->status == 204 || c->status == 304) return answered(w, c);
            if (events_us && c->status != asks[c->ask].status) {
                failed(w, c, "the stream was refused", 0);
                return false;
            }
            if (c->chunked) c->state = CHUNK_SIZE;
            else if (!c->sized) c->state = TO_CLOSE;
            else if (c->left > 0) c->state = BODY;
            else return answered(w, c);
            return true;
        case CHUNK_SIZE:
            c->left = strtoll(line, &end, 16);
            if (end == line || c->left < 0) {
                failed(w, c, "a chunk without its size", 0);
                return false;
            }
            c->state = c->left > 0 ? CHUNK : TRAILER;
            return true;
        case CHUNK_END:
            c->state = CHUNK_SIZE;
            if (n > 0) failed(w, c, "a chunk longer than its size", 0);
            return n == 0;
        default: /* TRAILER */
            return n > 0 ? true : answered(w, c);
    }
}

/* False when the connection is gone. */
static bool feed(worker* w, conn* c, char* p, size_t n) {
    while (n > 0) {
        if (!c->asking) {
            failed(w, c, "bytes that nothing asked for", 0);
            return false;
        }
        if (c->state == BODY || c->state == CHUNK || c->state == TO_CLOSE) {
            size_t take = c->state != TO_CLOSE && c->left < (int64_t)n ? (size_t)c->left : n;
            if (!body(w, c, p, take)) return false;
            p += take, n -= take;
            if (c->state == TO_CLOSE) continue;
            c->left -= (int64_t)take;
            if (c->left > 0) continue;
            if (c->state == CHUNK) c->state = CHUNK_END;
            else if (!answered(w, c)) return false;
            continue;
        }
        char* end = memchr(p, '\n', n);
        size_t took = end ? (size_t)(end - p) + 1 : n;
        if (end && !c->line) {
            if (!took_line(w, c, p, took - 1)) return false;
        } else {
            if (c->line_len + took >= MOST_LINE) {
                failed(w, c, "a line without an end", 0);
                return false;
            }
            char* line = realloc(c->line, c->line_len + took + 1);
            if (!line) die("memory");
            memcpy(line + c->line_len, p, took);
            c->line = line;
            c->line_len += took;
            if (end) {
                size_t len = c->line_len - 1;
                c->line = NULL;
                c->line_len = 0;
                bool there = took_line(w, c, line, len);
                free(line);
                if (!there) return false;
            }
        }
        p += took, n -= took;
    }
    return true;
}

/* ---- the loop of a thread */

#define IN_BYTES (256 * 1024)

static void readable(worker* w, conn* c) {
    for (;;) {
        ssize_t n = recv(c->fd, w->in, IN_BYTES, 0);
        if (n > 0) {
            w->bytes += (uint64_t)n;
            if (!feed(w, c, w->in, (size_t)n) || n < IN_BYTES) return;
            continue;
        }
        if (n < 0 && errno == EINTR) continue;
        if (n < 0 && (errno == EAGAIN || errno == EWOULDBLOCK)) return;
        int error = n < 0 ? errno : 0;
        if (c->asking && c->state == TO_CLOSE && n == 0) {
            c->closes = true;
            answered(w, c);
        } else if ((silent && c->answered_once && !c->asking) || (slow_ms > 0 && c->asking && c->out_at < asks[c->ask].size)) {
            cut(w, c);
        } else {
            failed(w, c, "closed by the server", error);
        }
        return;
    }
}

static void on_event(void* worker_, void* conn_, bool in, bool out) {
    worker* w = worker_;
    conn* c = conn_;
    if (c->fd < 0) return;
    if (c->connecting) {
        if (!out && !in) return;
        int error = connect_error(c->fd);
        if (error) {
            failed(w, c, "connect", error);
            return;
        }
        c->connecting = false;
        w->opening--;
        if (!begin(w, c)) return;
    } else if (out && c->wants_out && !push(w, c)) {
        return;
    }
    if (in) readable(w, c);
}

/* --slow: the connections in turn, each once in every `slow_ms`, are let send a piece more. */
static int64_t slow_due(const worker* w) {
    return w->start + (int64_t)((double)w->ticks * slow_ms * 1e6 / w->n);
}

static void slow_tick(worker* w) {
    int64_t now = now_ns();
    while (slow_due(w) <= now) {
        conn* c = &w->all[w->ticks++ % w->n];
        if (c->fd < 0 || c->connecting || !c->asking || c->out_at >= asks[c->ask].size) continue;
        c->allowed += (size_t)slow_bytes;
        push(w, c);
    }
}

static void* run(void* arg) {
    worker* w = arg;
    w->start = now_ns();
    for (;;) {
        while (w->again_n > 0 && w->opening < MOST_OPENING && atomic_load(&errors_all) < MOST_ERRORS)
            open_one(w, w->again[--w->again_n]);
        int64_t now = now_ns();
        int64_t end = atomic_load(&to_ns);
        if (end != INT64_MAX && events_us) end += SECOND / 2;
        if (now >= end || atomic_load(&errors_all) >= MOST_ERRORS) break;
        int64_t wait = SECOND / 10;
        if (end - now < wait) wait = end - now;
        if (slow_ms > 0) {
            int64_t next = slow_due(w) - now;
            if (next < wait) wait = next < 0 ? 0 : next;
        }
        poll_wait(w->poll, wait, w, on_event);
        if (slow_ms > 0) slow_tick(w);
    }
    if (events_us && atomic_load(&to_us) != INT64_MAX) {
        int64_t from = atomic_load(&from_us), to = atomic_load(&to_us);
        for (int i = 0; i < w->n; i++)
            for (int64_t due = w->all[i].last_due + events_us; w->all[i].last_due && due < to; due += events_us)
                if (due >= from) w->missing++;
    }
    return NULL;
}

/* ---- --tell: who says what the others hear */

typedef struct {
    int fd;
    char head[300]; /* to where the length of the body goes */
    char in[4096];  /* what came of an answer that is not whole yet */
    size_t in_n;
    uint64_t said, answered;
} teller;

static uint64_t tell_errors;

static void tell_wrong(const teller* t, const char* why) {
    SAY("%.*s: %s\n", (int)strcspn(t->head, "\r"), t->head, why);
    tell_errors++;
    atomic_fetch_add(&errors_all, 1);
}

/* The answers that are there, each a head alone. */
static void hear(teller* t) {
    for (;;) {
        ssize_t n = recv(t->fd, t->in + t->in_n, sizeof t->in - 1 - t->in_n, MSG_DONTWAIT);
        if (n < 0 && errno == EINTR) continue;
        if (n < 0 && (errno == EAGAIN || errno == EWOULDBLOCK)) return;
        if (n <= 0) {
            tell_wrong(t, "closed by the server");
            return;
        }
        t->in_n += (size_t)n;
        t->in[t->in_n] = 0;
        char* end;
        while ((end = strstr(t->in, "\r\n\r\n"))) {
            if (strncmp(t->in, "HTTP/1.1 204", 12) != 0) tell_wrong(t, "not answered with 204");
            t->answered++;
            t->in_n -= (size_t)(end + 4 - t->in);
            memmove(t->in, end + 4, t->in_n + 1);
        }
        if (t->in_n == sizeof t->in - 1) {
            tell_wrong(t, "an answer without an end");
            return;
        }
    }
}

static void* telling(void* arg) {
    (void)arg;
    teller* all = calloc((size_t)asks_n, sizeof *all);
    size_t most = 0;
    for (int i = 0; i < asks_n; i++) most = asks[i].body_size > most ? asks[i].body_size : most;
    char* out = malloc(sizeof all->head + 64 + most);
    if (!all || !out) die("memory");
    for (int i = 0; i < asks_n; i++) {
        const char* path = strchr(asks[i].bytes, ' ');
        size_t n = path ? strcspn(path + 1, " \r\n") : 0;
        if (n == 0 || n > 200) usage("--tell takes the path of each request");
        snprintf(all[i].head, sizeof all[i].head, "POST %.*s HTTP/1.1\r\nHost: localhost\r\nContent-Length: ", (int)n, path + 1);
        all[i].fd = socket(AF_INET, SOCK_STREAM, 0);
        int one = 1;
        struct timeval most_wait = {.tv_sec = 5};
        if (all[i].fd < 0 || connect(all[i].fd, (struct sockaddr*)&target, sizeof target) != 0) die("connect");
        setsockopt(all[i].fd, IPPROTO_TCP, TCP_NODELAY, &one, sizeof one);
        setsockopt(all[i].fd, SOL_SOCKET, SO_SNDTIMEO, &most_wait, sizeof most_wait);
    }
    int64_t began = wall_us();
    for (int64_t turn = 0; atomic_load(&errors_all) < MOST_ERRORS; turn++) {
        int i = (int)(turn % asks_n);
        teller* t = &all[i];
        int64_t due = began + turn / asks_n * events_us + i * events_us / asks_n;
        if (due >= atomic_load(&to_us)) break;
        int64_t wait = due - wall_us();
        if (wait > 0) nanosleep(&(struct timespec){wait / 1000000, wait % 1000000 * 1000}, NULL);
        /* without the two ends of lines, which the server puts after it */
        size_t tail = asks[i].body_size - 2;
        char when[24];
        int digits = snprintf(when, sizeof when, "%" PRId64, due);
        size_t n = (size_t)sprintf(out, "%s%zu\r\n\r\n%s", t->head, (size_t)digits + tail, when);
        memcpy(out + n, asks[i].body, tail);
        n += tail;
        for (size_t at = 0; at < n;) {
            ssize_t took = send(t->fd, out + at, n - at, 0);
            if (took > 0) {
                at += (size_t)took;
            } else if (errno != EINTR) {
                tell_wrong(t, "a message not taken");
                break;
            }
        }
        t->said++;
        hear(t);
    }
    for (int i = 0; i < asks_n; i++) {
        teller* t = &all[i];
        for (int tries = 0; t->answered < t->said && tries < 100 && atomic_load(&errors_all) < MOST_ERRORS; tries++) {
            hear(t);
            if (t->answered < t->said) nanosleep(&(struct timespec){0, 10000000}, NULL);
        }
        if (t->answered != t->said) tell_wrong(t, "messages without an answer");
        close(t->fd);
    }
    free(all);
    free(out);
    return NULL;
}

/* ---- the start */

int main(int argc, char** argv) {
    if (argc < 2) usage("no server");
    find_target(argv[1]);
    for (int i = 2; i < argc; i++) {
        const char* a = argv[i];
        if (strcmp(a, "--silent") == 0) {
            silent = true;
            continue;
        }
        if (strcmp(a, "--tell") == 0) {
            tell = true;
            continue;
        }
        char* v = i + 1 < argc ? argv[++i] : NULL;
        if (!v) usage(a);
        if (strcmp(a, "--ask") == 0) add_ask(v);
        else if (strcmp(a, "--conns") == 0) conns_n = (int)number(v, a);
        else if (strcmp(a, "--threads") == 0) threads_n = (int)number(v, a);
        else if (strcmp(a, "--duration") == 0) duration = number(v, a);
        else if (strcmp(a, "--warmup") == 0) warmup = number(v, a);
        else if (strcmp(a, "--sources") == 0) sources = (int)number(v, a);
        else if (strcmp(a, "--events") == 0) events_us = (int64_t)(number(v, a) * 1000);
        else if (strcmp(a, "--slow") == 0) {
            char* comma = strchr(v, ',');
            slow_ms = number(v, a);
            slow_bytes = comma ? (int)number(comma + 1, a) : 0;
            if (slow_ms <= 0 || slow_bytes < 1) usage("--slow MS,BYTES");
        } else usage(a);
    }
    if (asks_n == 0) usage("nothing to ask");
    if (conns_n < 1 || threads_n < 1 || sources < 1) usage("a number of 0");
    if (events_us)
        for (int i = 0; i < asks_n; i++)
            if (asks[i].body_size == 0) usage("--events holds the events to the answer's body");
    if (tell && !events_us) usage("--tell is for --events");
    if (tell)
        for (int i = 0; i < asks_n; i++)
            if (asks[i].body_size < 2 || memcmp(asks[i].body + asks[i].body_size - 2, "\n\n", 2) != 0) usage("--tell takes events that end in two ends of lines");
    if (threads_n > conns_n) threads_n = conns_n;
    signal(SIGPIPE, SIG_IGN);
    allow_files(conns_n);

    conn* all = calloc((size_t)conns_n, sizeof *all);
    worker* ws = calloc((size_t)threads_n, sizeof *ws);
    pthread_t* ts = calloc((size_t)threads_n, sizeof *ts);
    if (!all || !ws || !ts) die("memory");
    int at = 0;
    for (int t = 0; t < threads_n; t++) {
        worker* w = &ws[t];
        w->id = t;
        w->n = conns_n / threads_n + (t < conns_n % threads_n);
        w->all = all + at;
        w->poll = poll_new();
        w->h = calloc(1, sizeof *w->h);
        w->in = malloc(IN_BYTES + 1);
        w->again = calloc((size_t)w->n, sizeof *w->again);
        if (!w->h || !w->in || !w->again) die("memory");
        for (int i = 0; i < w->n; i++, at++) {
            conn* c = &all[at];
            c->fd = -1;
            c->index = at;
            c->ask = at % asks_n;
            w->again[w->n - 1 - i] = c;
        }
        w->again_n = w->n;
    }
    for (int t = 0; t < threads_n; t++)
        if (pthread_create(&ts[t], NULL, run, &ws[t]) != 0) die("a thread");
    pthread_t teller_thread;
    if (tell && pthread_create(&teller_thread, NULL, telling, NULL) != 0) die("a thread");
    worker sum = {.h = calloc(1, sizeof(histogram))};
    if (!sum.h) die("memory");
    for (int t = 0; t < threads_n; t++) {
        pthread_join(ts[t], NULL);
        const worker* w = &ws[t];
        sum.answers += w->answers;
        sum.wrong += w->wrong;
        sum.errors += w->errors;
        sum.cut += w->cut;
        sum.missing += w->missing;
        sum.bytes += w->bytes;
        sum.reopened += w->reopened;
        add_histogram(sum.h, w->h);
    }
    if (tell) {
        pthread_join(teller_thread, NULL);
        sum.errors += tell_errors;
    }
    printf("{\"answers\":%" PRIu64 ",\"seconds\":%.3f,\"per_second\":%.1f,\"wrong\":%" PRIu64 ",\"errors\":%" PRIu64 ",\"cut\":%" PRIu64
           ",\"missing\":%" PRIu64 ",\"reopened\":%" PRIu64 ",\"bytes_in\":%" PRIu64
           ",\"p50_us\":%.1f,\"p99_us\":%.1f,\"p999_us\":%.1f,\"max_us\":%.1f}\n",
           sum.answers, duration, (double)sum.answers / (duration > 0 ? duration : 1), sum.wrong, sum.errors, sum.cut, sum.missing, sum.reopened,
           sum.bytes, percentile(sum.h, 50), percentile(sum.h, 99), percentile(sum.h, 99.9), (double)sum.h->max / 1000.0);
    return sum.wrong || sum.errors || sum.missing;
}
