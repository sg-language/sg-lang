/* The load of the servers of HTTP/2 that no tool gives (choice 4500): the parts of a page asked for at once, the
   small and the large of them timed apart; and requests whose headers are other ones each time. Each answer is held
   to its bytes. What a tool does, `oha` and `h2load` do. The frames and the compression of the headers are those of
   the library of nghttp2, on which `h2load` stands as well; it is built with this program from its source.

       streams HOST:PORT --ask REQUEST:ANSWER [--ask ...] [options]

   REQUEST and ANSWER are the files `asks.c` takes: a request as HTTP/1.1 writes it, which is sent as HTTP/2 has it,
   and what it is answered with. Each run of `#` in a header is written anew for each request, in digits of base 16;
   an answer to one that has an `x-request-id` must bring it back. HTTP/2 is begun without TLS and without asking.

   The default is a closed loop: each connection has --streams requests on their way and sends the next of the list
   when one is answered.

   Options:
     --conns N        connections (10)
     --streams M      requests on their way on each (100)
     --threads T      threads of this program, each with connections of its own (4)
     --duration S     seconds measured (10), after --warmup S seconds that are not (2); both begin when
                      every connection has had its first answer, or its first page
     --page           each connection asks for the whole list at once, and when all of it is there it is closed and
                      another is opened in its place, as a new visitor's. The time of a page is counted from when its
                      connection is begun to the last of its answers, and to the last of those of 4 KB or less
     --sources K      the connections come from 127.0.0.1 to 127.0.0.K, for more than one range of ports

   The windows are those of Chrome: 6 MB for an answer and 15 MB for a connection, and no server may push.
   It writes `ready` and one line of JSON as `asks.c` does, and has its exit codes. Linux and macOS. */

#define _GNU_SOURCE
#define PROGRAM "streams"
#include <inttypes.h>
#include <pthread.h>
#include <signal.h>
#include <nghttp2/nghttp2.h>
#include "client.h"

#define MOST_HEADERS 64
#define MOST_VALUE 4096
#define SMALL_BYTES 4096
#define OUT_BYTES 65536
#define IN_BYTES (256 * 1024)
#define STREAM_WINDOW 6291456
#define CONNECTION_WINDOW 15728640

/* A request as HTTP/2 has it. The names and the values lie in the bytes of its file. */
typedef struct {
    nghttp2_nv headers[MOST_HEADERS];
    size_t headers_n;
    int id_at; /* which of them is `x-request-id`, -1 for none */
    const uint8_t* body;
    size_t body_size;
} request;

static request requests[MOST_ASKS];
static int conns_n = 10, streams_n = 100, threads_n = 4;
static double duration = 10, warmup = 2;
static bool page;

struct conn;

/* A request on its way. */
typedef struct stream {
    struct conn* conn;
    struct stream* next; /* the free ones of a connection */
    int ask, status;
    size_t sent, at; /* how far into the body of the request, and into that of the answer */
    bool bad, held_id;
    int64_t sent_at;
    size_t id_size;
    char id[64];
} stream;

typedef struct conn {
    int fd, index, ask;
    bool connecting, wants_out, answered_once, leaving;
    nghttp2_session* session;
    stream* all;
    stream* free;
    int open; /* streams on their way */
    int64_t begun_at, small_at;
    char* out;
    size_t out_from, out_to;
    struct worker* worker;
} conn;

typedef struct worker {
    int poll, n, opening;
    conn* all;
    conn** again; /* those to be opened */
    int again_n;
    histogram *h, *small;
    uint64_t answers, pages, wrong, errors, random;
    uint8_t* in;
    char values[MOST_HEADERS][MOST_VALUE];
} worker;

static atomic_int answered_n, errors_all;
/* the measured time, known once every connection has had an answer */
static _Atomic int64_t from_ns = INT64_MAX, to_ns = INT64_MAX;
static nghttp2_session_callbacks* callbacks;

static void usage(const char* why) {
    fprintf(stderr, "streams: %s\nusage: streams HOST:PORT --ask REQUEST:ANSWER [--ask ...] [--conns N] [--streams M] [--threads T]\n"
                    "  [--duration S] [--warmup S] [--page] [--sources K]\n", why);
    exit(2);
}

/* ---- the requests of the files, as HTTP/2 has them */

static void add_header(request* r, const char* name, size_t name_n, const char* value, size_t value_n) {
    if (r->headers_n == MOST_HEADERS || value_n >= MOST_VALUE) usage("a request with too many headers, or one too long");
    r->headers[r->headers_n++] = (nghttp2_nv){(uint8_t*)name, (uint8_t*)value, name_n, value_n, NGHTTP2_NV_FLAG_NONE};
}

static bool same(const char* p, size_t n, const char* word) { return n == strlen(word) && memcmp(p, word, n) == 0; }

static void read_request(const ask* a, request* r) {
    char* at = a->bytes;
    char* end = a->bytes + a->size;
    char* line_end = memchr(at, '\r', a->size);
    char* path = memchr(at, ' ', a->size);
    char* after = path ? memchr(path + 1, ' ', (size_t)(end - path - 1)) : NULL;
    if (!line_end || !after || after > line_end) usage("a request without its first line");
    r->id_at = -1;
    add_header(r, ":method", 7, at, (size_t)(path - at));
    add_header(r, ":scheme", 7, "http", 4);
    add_header(r, ":path", 5, path + 1, (size_t)(after - path - 1));
    /* `:authority` comes before every other header, wherever `Host` was. */
    size_t authority = r->headers_n;
    add_header(r, ":authority", 10, "localhost", 9);
    for (at = line_end + 2;; at = line_end + 2) {
        line_end = at < end ? memchr(at, '\r', (size_t)(end - at)) : NULL;
        if (!line_end) usage("a request whose head does not end");
        if (line_end == at) break;
        char* colon = memchr(at, ':', (size_t)(line_end - at));
        if (!colon) usage("a header without a colon");
        size_t name_n = (size_t)(colon - at);
        for (char* p = at; p < colon; p++)
            if (*p >= 'A' && *p <= 'Z') *p += 'a' - 'A';
        char* value = colon + 1;
        while (value < line_end && *value == ' ') value++;
        size_t value_n = (size_t)(line_end - value);
        if (same(at, name_n, "host")) {
            r->headers[authority].value = (uint8_t*)value;
            r->headers[authority].valuelen = value_n;
            continue;
        }
        if (same(at, name_n, "connection") || same(at, name_n, "transfer-encoding")) usage("a header HTTP/2 does not have");
        if (same(at, name_n, "x-request-id")) {
            r->id_at = (int)r->headers_n;
            if (value_n > sizeof((stream*)0)->id) usage("an x-request-id too long");
        }
        add_header(r, at, name_n, value, value_n);
    }
    r->body = (const uint8_t*)line_end + 2;
    r->body_size = (size_t)(end - line_end - 2);
}

/* ---- a connection opened and closed; one that is opened again is, once what the poller gave has been gone through */

static void poll_out(conn* c, bool want) {
    if (c->wants_out == want) return;
    c->wants_out = want;
    poll_room(c->worker->poll, c->fd, c, want);
}

static void shut(conn* c) {
    worker* w = c->worker;
    if (c->connecting) w->opening--;
    close(c->fd);
    c->fd = -1;
    c->connecting = false;
    nghttp2_session_del(c->session);
    c->session = NULL;
    w->again[w->again_n++] = c;
}

static void failed(conn* c, const char* why, const char* more) {
    SAY("connection %d, %d requests on their way: %s%s%s\n", c->index, c->open, why, more ? ": " : "", more ? more : "");
    c->worker->errors++;
    atomic_fetch_add(&errors_all, 1);
    shut(c);
}

static void wrong(stream* s, const char* why) {
    const ask* a = &asks[s->ask];
    SAY("connection %d, %s: %s (status %d, %zu bytes of body; %d and %zu expected)\n", s->conn->index, a->name, why, s->status, s->at, a->status,
        a->body_size);
    s->conn->worker->wrong++;
    atomic_fetch_add(&errors_all, 1);
}

/* A connection has had its first answer, or its first page; with the last of them the measured time is known. */
static void first(conn* c) {
    if (c->answered_once) return;
    c->answered_once = true;
    if (atomic_fetch_add(&answered_n, 1) + 1 < conns_n) return;
    int64_t from = now_ns() + (int64_t)(warmup * 1e9);
    atomic_store(&from_ns, from);
    atomic_store(&to_ns, from + (int64_t)(duration * 1e9));
    puts("ready");
    fflush(stdout);
}

static bool counts(int64_t now) { return now >= atomic_load(&from_ns) && now < atomic_load(&to_ns); }

/* ---- requests */

static nghttp2_ssize body_of(nghttp2_session* session, int32_t id, uint8_t* to, size_t room, uint32_t* flags, nghttp2_data_source* source, void* user) {
    (void)session, (void)id, (void)user;
    stream* s = source->ptr;
    const request* r = &requests[s->ask];
    size_t n = r->body_size - s->sent < room ? r->body_size - s->sent : room;
    memcpy(to, r->body + s->sent, n);
    s->sent += n;
    if (s->sent == r->body_size) *flags |= NGHTTP2_DATA_FLAG_EOF;
    return (nghttp2_ssize)n;
}

/* The next digits of xorshift64. */
static char digit(worker* w) {
    w->random ^= w->random << 13;
    w->random ^= w->random >> 7;
    w->random ^= w->random << 17;
    return "0123456789abcdef"[w->random >> 60];
}

/* The next request of the list, given to the library, which takes the headers over. */
static void submit(conn* c) {
    worker* w = c->worker;
    stream* s = c->free;
    c->free = s->next;
    c->open++;
    *s = (stream){.conn = c, .ask = c->ask, .sent_at = now_ns()};
    c->ask = (c->ask + 1) % asks_n;
    const request* r = &requests[s->ask];
    nghttp2_nv headers[MOST_HEADERS];
    memcpy(headers, r->headers, r->headers_n * sizeof *headers);
    for (size_t i = 0; i < r->headers_n; i++) {
        if (!memchr(headers[i].value, '#', headers[i].valuelen)) continue;
        for (size_t k = 0; k < headers[i].valuelen; k++) w->values[i][k] = headers[i].value[k] == '#' ? digit(w) : (char)headers[i].value[k];
        headers[i].value = (uint8_t*)w->values[i];
    }
    if (r->id_at >= 0) {
        s->id_size = headers[r->id_at].valuelen;
        memcpy(s->id, headers[r->id_at].value, s->id_size);
    }
    nghttp2_data_provider2 body = {.source.ptr = s, .read_callback = body_of};
    int32_t id = nghttp2_submit_request2(c->session, NULL, headers, r->headers_n, r->body_size ? &body : NULL, s);
    if (id < 0) die(nghttp2_strerror(id));
}

/* As much of what the library has to send as goes now. False when the connection is gone. */
static bool push(conn* c) {
    for (;;) {
        /* Many frames are small: they are gathered and go in one call. */
        while (c->out_to < OUT_BYTES) {
            const uint8_t* bytes;
            nghttp2_ssize n = nghttp2_session_mem_send2(c->session, &bytes);
            if (n < 0) die(nghttp2_strerror((int)n));
            if (n == 0) break;
            /* A frame is of 16 KB at the most, and its head. */
            memcpy(c->out + c->out_to, bytes, (size_t)n);
            c->out_to += (size_t)n;
        }
        if (c->out_from == c->out_to) {
            poll_out(c, false);
            return true;
        }
        ssize_t n = send(c->fd, c->out + c->out_from, c->out_to - c->out_from, 0);
        if (n > 0) {
            c->out_from += (size_t)n;
            if (c->out_from == c->out_to) c->out_from = c->out_to = 0;
        } else if (errno == EAGAIN || errno == EWOULDBLOCK) {
            poll_out(c, true);
            return true;
        } else if (errno != EINTR) {
            failed(c, "a request not taken", strerror(errno));
            return false;
        }
    }
}

/* ---- answers */

static int on_header(nghttp2_session* session, const nghttp2_frame* frame, const uint8_t* name, size_t name_n, const uint8_t* value, size_t value_n,
                     uint8_t flags, void* user) {
    (void)flags, (void)user;
    stream* s = nghttp2_session_get_stream_user_data(session, frame->hd.stream_id);
    if (!s) return 0;
    if (same((const char*)name, name_n, ":status")) {
        s->status = 0;
        for (size_t i = 0; i < value_n; i++) s->status = s->status * 10 + (value[i] - '0');
    } else if (same((const char*)name, name_n, "x-request-id")) {
        s->held_id = value_n == s->id_size && memcmp(value, s->id, value_n) == 0;
    }
    return 0;
}

static int on_data(nghttp2_session* session, uint8_t flags, int32_t id, const uint8_t* p, size_t n, void* user) {
    (void)flags, (void)user;
    stream* s = nghttp2_session_get_stream_user_data(session, id);
    if (!s) return 0;
    const ask* a = &asks[s->ask];
    if (a->held && !s->bad && (s->at + n > a->body_size || memcmp(p, a->body + s->at, n) != 0)) s->bad = true;
    s->at += n;
    return 0;
}

/* The answer is whole, or the server broke it off. */
static int on_close(nghttp2_session* session, int32_t id, uint32_t code, void* user) {
    stream* s = nghttp2_session_get_stream_user_data(session, id);
    if (!s) return 0;
    conn* c = user;
    worker* w = c->worker;
    const ask* a = &asks[s->ask];
    int64_t now = now_ns();
    if (code != NGHTTP2_NO_ERROR) wrong(s, nghttp2_http2_strerror(code));
    else if (s->status != a->status) wrong(s, "the status");
    else if (a->held && (s->bad || s->at != a->body_size)) wrong(s, "the body");
    else if (s->id_size && s->status < 400 && !s->held_id) wrong(s, "its x-request-id did not come back");
    else if (counts(now)) {
        w->answers++;
        if (!page) record(w->h, (uint64_t)(now - s->sent_at));
    }
    if (a->body_size <= SMALL_BYTES) c->small_at = now;
    s->next = c->free;
    c->free = s;
    c->open--;
    if (!page) {
        first(c);
        if (!c->leaving) submit(c);
        return 0;
    }
    if (c->open > 0) return 0;
    first(c);
    if (counts(now)) {
        w->pages++;
        record(w->h, (uint64_t)(now - c->begun_at));
        record(w->small, (uint64_t)(c->small_at - c->begun_at));
    }
    c->leaving = true;
    return 0;
}

/* ---- the loop of a thread */

static void begin(conn* c) {
    c->out_from = c->out_to = 0;
    c->free = NULL;
    c->open = 0;
    c->small_at = 0;
    c->leaving = false;
    for (int i = streams_n - 1; i >= 0; i--) {
        c->all[i].next = c->free;
        c->free = &c->all[i];
    }
    if (nghttp2_session_client_new(&c->session, callbacks, c) != 0) die("memory");
    nghttp2_settings_entry settings[] = {{NGHTTP2_SETTINGS_ENABLE_PUSH, 0}, {NGHTTP2_SETTINGS_INITIAL_WINDOW_SIZE, STREAM_WINDOW}};
    if (nghttp2_submit_settings(c->session, NGHTTP2_FLAG_NONE, settings, 2) != 0) die("memory");
    if (nghttp2_session_set_local_window_size(c->session, NGHTTP2_FLAG_NONE, 0, CONNECTION_WINDOW) != 0) die("memory");
    if (page) c->ask = 0;
    for (int i = 0; i < streams_n; i++) submit(c);
}

static void open_one(worker* w, conn* c) {
    c->begun_at = now_ns();
    c->fd = start_connecting(c->index);
    int error = errno;
    c->connecting = true;
    w->opening++;
    begin(c);
    if (error) {
        failed(c, "connect", strerror(error));
        return;
    }
    poll_add(w->poll, c->fd, c);
    c->wants_out = true;
}

static void readable(conn* c) {
    worker* w = c->worker;
    for (;;) {
        ssize_t n = recv(c->fd, w->in, IN_BYTES, 0);
        if (n < 0 && errno == EINTR) continue;
        if (n < 0 && (errno == EAGAIN || errno == EWOULDBLOCK)) return;
        if (n <= 0) {
            failed(c, "closed by the server", n < 0 ? strerror(errno) : NULL);
            return;
        }
        nghttp2_ssize took = nghttp2_session_mem_recv2(c->session, w->in, (size_t)n);
        if (took < 0) {
            failed(c, "what came is not HTTP/2", nghttp2_strerror((int)took));
            return;
        }
        if (page && c->leaving) {
            /* The visitor is gone, and says so. */
            nghttp2_session_terminate_session(c->session, NGHTTP2_NO_ERROR);
            if (push(c)) shut(c);
            return;
        }
        if (!push(c) || n < IN_BYTES) return;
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
            failed(c, "connect", strerror(error));
            return;
        }
        c->connecting = false;
        w->opening--;
        if (!push(c)) return;
    } else if (out && c->wants_out && !push(c)) {
        return;
    }
    if (in) readable(c);
}

static void* run(void* arg) {
    worker* w = arg;
    for (;;) {
        while (w->again_n > 0 && w->opening < MOST_OPENING && atomic_load(&errors_all) < MOST_ERRORS) open_one(w, w->again[--w->again_n]);
        int64_t now = now_ns();
        int64_t end = atomic_load(&to_ns);
        if (now >= end || atomic_load(&errors_all) >= MOST_ERRORS) break;
        poll_wait(w->poll, end - now < SECOND / 10 ? end - now : SECOND / 10, w, on_event);
    }
    return NULL;
}

/* ---- the start */

int main(int argc, char** argv) {
    if (argc < 2) usage("no server");
    find_target(argv[1]);
    for (int i = 2; i < argc; i++) {
        const char* a = argv[i];
        if (strcmp(a, "--page") == 0) {
            page = true;
            continue;
        }
        char* v = i + 1 < argc ? argv[++i] : NULL;
        if (!v) usage(a);
        if (strcmp(a, "--ask") == 0) add_ask(v);
        else if (strcmp(a, "--conns") == 0) conns_n = (int)number(v, a);
        else if (strcmp(a, "--streams") == 0) streams_n = (int)number(v, a);
        else if (strcmp(a, "--threads") == 0) threads_n = (int)number(v, a);
        else if (strcmp(a, "--duration") == 0) duration = number(v, a);
        else if (strcmp(a, "--warmup") == 0) warmup = number(v, a);
        else if (strcmp(a, "--sources") == 0) sources = (int)number(v, a);
        else usage(a);
    }
    if (asks_n == 0) usage("nothing to ask");
    if (page) streams_n = asks_n;
    if (conns_n < 1 || streams_n < 1 || threads_n < 1 || sources < 1) usage("a number of 0");
    /* So many a client may send before the server has said how many it takes. */
    if (streams_n > 100) usage("more than 100 requests at once");
    for (int i = 0; i < asks_n; i++) read_request(&asks[i], &requests[i]);
    if (threads_n > conns_n) threads_n = conns_n;
    signal(SIGPIPE, SIG_IGN);
    allow_files(conns_n);
    if (nghttp2_session_callbacks_new(&callbacks) != 0) die("memory");
    nghttp2_session_callbacks_set_on_header_callback(callbacks, on_header);
    nghttp2_session_callbacks_set_on_data_chunk_recv_callback(callbacks, on_data);
    nghttp2_session_callbacks_set_on_stream_close_callback(callbacks, on_close);

    conn* all = calloc((size_t)conns_n, sizeof *all);
    worker* ws = calloc((size_t)threads_n, sizeof *ws);
    pthread_t* ts = calloc((size_t)threads_n, sizeof *ts);
    if (!all || !ws || !ts) die("memory");
    int at = 0;
    for (int t = 0; t < threads_n; t++) {
        worker* w = &ws[t];
        w->n = conns_n / threads_n + (t < conns_n % threads_n);
        w->all = all + at;
        w->poll = poll_new();
        w->random = 0x9e3779b97f4a7c15ull * (uint64_t)(t + 1);
        w->h = calloc(1, sizeof *w->h);
        w->small = calloc(1, sizeof *w->small);
        w->in = malloc(IN_BYTES);
        w->again = calloc((size_t)w->n, sizeof *w->again);
        if (!w->h || !w->small || !w->in || !w->again) die("memory");
        for (int i = 0; i < w->n; i++, at++) {
            conn* c = &all[at];
            *c = (conn){.fd = -1, .index = at, .ask = at % asks_n, .worker = w};
            c->all = calloc((size_t)streams_n, sizeof *c->all);
            c->out = malloc(OUT_BYTES + 32768);
            if (!c->all || !c->out) die("memory");
            w->again[w->n - 1 - i] = c;
        }
        w->again_n = w->n;
    }
    for (int t = 0; t < threads_n; t++)
        if (pthread_create(&ts[t], NULL, run, &ws[t]) != 0) die("a thread");
    worker sum = {.h = calloc(1, sizeof(histogram)), .small = calloc(1, sizeof(histogram))};
    if (!sum.h || !sum.small) die("memory");
    for (int t = 0; t < threads_n; t++) {
        pthread_join(ts[t], NULL);
        const worker* w = &ws[t];
        sum.answers += w->answers;
        sum.pages += w->pages;
        sum.wrong += w->wrong;
        sum.errors += w->errors;
        add_histogram(sum.h, w->h);
        add_histogram(sum.small, w->small);
    }
    printf("{\"answers\":%" PRIu64 ",\"seconds\":%.3f,\"per_second\":%.1f,\"wrong\":%" PRIu64 ",\"errors\":%" PRIu64
           ",\"p50_us\":%.1f,\"p99_us\":%.1f,\"p999_us\":%.1f,\"max_us\":%.1f,\"pages\":%" PRIu64 ",\"small_p50_us\":%.1f,\"small_p99_us\":%.1f}\n",
           sum.answers, duration, (double)sum.answers / (duration > 0 ? duration : 1), sum.wrong, sum.errors, percentile(sum.h, 50),
           percentile(sum.h, 99), percentile(sum.h, 99.9), (double)sum.h->max / 1000.0, sum.pages, percentile(sum.small, 50), percentile(sum.small, 99));
    return sum.wrong || sum.errors;
}
