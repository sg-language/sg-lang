// The other side of a client of HTTP that is measured, for what nginx has no answer to (choice 4402): a body that is held to
// what was sent, and an answer that comes late. It is the same program whatever language the client is in, and it is in C and
// small, so that it is never what a client waits for but where it is told to wait.
//
//     peer            listens on a port of 127.0.0.1 that the system chooses, writes the port on a line, and serves until it is killed
//
//     POST /orders    reads the body and answers in JSON how many bytes came and a check of them: {"bytes":1024,"check":123456789}
//     POST /sink      the same, for a body of any size, with a length or in chunks
//     POST /parts     the same of `multipart/form-data`, over what the files hold, with how many parts there were:
//                     {"bytes":1024,"check":123456789,"parts":20}; what each client writes between the parts is not counted, since
//                     each library chooses its own words there
//     GET /quick      an answer of 1,024 bytes at once
//     GET /slow?ms=N  the same after N milliseconds, or nothing where the client has gone by then
//     GET /accepted   how many connections came so far, this one not counted; those that ask this are never counted
//
// A connection has a thread of its own and is kept until the client closes it. `expect: 100-continue` is answered as it should be.
// The check is Fletcher's sum over words of eight bytes, cut to 31 bits: it changes with a byte changed, moved or left out,
// and is far quicker than the network. What is not HTTP as these clients write it ends the connection.
#define _GNU_SOURCE
#include <arpa/inet.h>
#include <errno.h>
#include <netinet/in.h>
#include <netinet/tcp.h>
#include <poll.h>
#include <pthread.h>
#include <signal.h>
#include <stdatomic.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <sys/socket.h>
#include <unistd.h>

enum { BLOCK = 262144, MOST_BOUNDARY = 200 };

static atomic_long accepted;

// ---- the check

struct check {
    uint64_t a, b, word;
    unsigned held;
    long bytes;
};

static void check_add(struct check *c, const unsigned char *p, size_t n) {
    c->bytes += (long)n;
    while (c->held > 0 && n > 0) {
        c->word |= (uint64_t)*p++ << (8 * c->held);
        n--;
        if (++c->held == 8) {
            c->a += c->word;
            c->b += c->a;
            c->word = 0;
            c->held = 0;
        }
    }
    uint64_t a = c->a, b = c->b;
    for (; n >= 8; p += 8, n -= 8) {
        uint64_t word;
        memcpy(&word, p, 8);
        a += word;
        b += a;
    }
    c->a = a;
    c->b = b;
    for (; n > 0; n--) c->word |= (uint64_t)*p++ << (8 * c->held++);
}

static long check_end(struct check *c) {
    uint64_t a = c->a + c->word + (uint64_t)c->bytes, b = c->b + a;
    uint64_t mixed = (a ^ (b << 1 | b >> 63)) * 0x9E3779B97F4A7C15u;
    return (long)(mixed >> 33);
}

// ---- a connection

struct conn {
    int fd;
    size_t at, end;
    // Of the body at hand: bytes left of it, or of its chunk; whether it is in chunks, and whether one of them was read.
    long left;
    bool chunked, begun, over;
    unsigned char block[BLOCK];
};

static bool fill(struct conn *c) {
    if (c->at == c->end) c->at = c->end = 0;
    if (c->end == BLOCK) {
        if (c->at == 0) return false;
        memmove(c->block, c->block + c->at, c->end - c->at);
        c->end -= c->at;
        c->at = 0;
    }
    ssize_t n;
    do n = recv(c->fd, c->block + c->end, BLOCK - c->end, 0);
    while (n < 0 && errno == EINTR);
    if (n <= 0) return false;
    c->end += (size_t)n;
    return true;
}

static bool give(int fd, const char *text, size_t n) {
    while (n > 0) {
        ssize_t sent = send(fd, text, n, 0);
        if (sent < 0 && errno == EINTR) continue;
        if (sent <= 0) return false;
        text += sent;
        n -= (size_t)sent;
    }
    return true;
}

// The next line, without its end, which is made a zero; null when the connection ended or the line is longer than the block.
static char *line_of(struct conn *c) {
    size_t seen = 0;
    while (true) {
        unsigned char *end = memchr(c->block + c->at + seen, '\n', c->end - c->at - seen);
        if (end != NULL) {
            char *line = (char *)c->block + c->at;
            c->at = (size_t)(end - c->block) + 1;
            if ((char *)end > line && end[-1] == '\r') end--;
            *end = 0;
            return line;
        }
        seen = c->end - c->at;
        if (!fill(c)) return NULL;
    }
}

// The next piece of the body where it lies in the block: 1, 0 at its end, -1 when the connection broke off within it.
static int piece_of(struct conn *c, unsigned char **piece, size_t *n) {
    if (c->over) return 0;
    if (c->left == 0 && c->chunked) {
        // The end of the chunk before, then the length of the next; after the last one the trailers, up to an empty line.
        if (c->begun && line_of(c) == NULL) return -1;
        char *line = line_of(c), *after;
        if (line == NULL) return -1;
        c->begun = true;
        c->left = strtol(line, &after, 16);
        if (after == line || c->left < 0) return -1;
        if (c->left == 0) {
            do line = line_of(c);
            while (line != NULL && *line != 0);
            c->over = true;
            return line == NULL ? -1 : 0;
        }
    }
    if (c->left == 0) {
        c->over = true;
        return 0;
    }
    if (c->at == c->end && !fill(c)) return -1;
    size_t here = c->end - c->at;
    if ((long)here > c->left) here = (size_t)c->left;
    *piece = c->block + c->at;
    *n = here;
    c->at += here;
    c->left -= (long)here;
    return 1;
}

// ---- multipart/form-data

struct parts {
    char mark[MOST_BOUNDARY + 8];
    size_t mark_length, held;
    // Before the first part, in the headers of one, in what one holds, after the last.
    enum { BEFORE, HEAD, HELD, AFTER } where;
    long count;
    struct check check;
    unsigned char window[BLOCK * 2];
};

// Goes over what `window` holds as far as can be told, and keeps the rest at its start.
static bool parts_go(struct parts *p) {
    size_t at = 0;
    while (p->where != AFTER) {
        if (p->where == HEAD) {
            // The two bytes after a boundary, then the headers and an empty line.
            if (p->held - at < 2) break;
            if (memcmp(p->window + at, "--", 2) == 0) {
                p->where = AFTER;
                break;
            }
            unsigned char *end = memmem(p->window + at, p->held - at, "\r\n\r\n", 4);
            if (end == NULL) {
                if (p->held - at > BLOCK) return false;
                break;
            }
            at = (size_t)(end - p->window) + 4;
            p->count++;
            p->where = HELD;
            continue;
        }
        size_t from = at;
        unsigned char *mark = NULL;
        while ((mark = memchr(p->window + from, '\r', p->held - from)) != NULL) {
            size_t here = (size_t)(mark - p->window), most = p->held - here;
            if (memcmp(mark, p->mark, most < p->mark_length ? most : p->mark_length) == 0) break;
            from = here + 1;
        }
        size_t until = mark == NULL ? p->held : (size_t)(mark - p->window);
        if (p->where == HELD) check_add(&p->check, p->window + at, until - at);
        at = until;
        if (mark == NULL || p->held - at < p->mark_length) break;
        at += p->mark_length;
        p->where = HEAD;
    }
    if (p->where == AFTER) at = p->held;
    memmove(p->window, p->window + at, p->held - at);
    p->held -= at;
    return true;
}

static bool parts_add(struct parts *p, const unsigned char *piece, size_t n) {
    if (n > sizeof p->window - p->held) return false;
    memcpy(p->window + p->held, piece, n);
    p->held += n;
    return parts_go(p);
}

// The boundary of the type `multipart/form-data; boundary=...`. What comes before the first one is taken to end a line.
static struct parts *parts_of(const char *type) {
    const char *at = strcasestr(type, "boundary=");
    if (at == NULL) return NULL;
    at += 9;
    bool quoted = *at == '"';
    if (quoted) at++;
    size_t n = strcspn(at, quoted ? "\"" : "; \t");
    if (n == 0 || n > MOST_BOUNDARY) return NULL;
    struct parts *p = calloc(1, sizeof *p);
    if (p == NULL) return NULL;
    p->mark_length = (size_t)snprintf(p->mark, sizeof p->mark, "\r\n--%.*s", (int)n, at);
    memcpy(p->window, "\r\n", 2);
    p->held = 2;
    return p;
}

// ---- the answers

static bool answer(struct conn *c, const char *type, const char *body, size_t n) {
    char text[2048];
    int length = snprintf(text, sizeof text, "HTTP/1.1 200 OK\r\ncontent-type: %s\r\ncontent-length: %zu\r\n\r\n", type, n);
    memcpy(text + length, body, n);
    return give(c->fd, text, (size_t)length + n);
}

static bool answer_quick(struct conn *c) {
    static const char line[] = "What a service answers that has it at hand, 64 bytes to a line.\n";
    char body[1024];
    for (size_t at = 0; at < sizeof body; at += 64) memcpy(body + at, line, 64);
    return answer(c, "text/plain", body, sizeof body);
}

// Whether the client is still there after `ms` milliseconds: what it says meanwhile, or that it went, wakes this up.
static bool wait_for(struct conn *c, int ms) {
    struct pollfd one = {.fd = c->fd, .events = POLLIN};
    int found;
    do found = poll(&one, 1, ms);
    while (found < 0 && errno == EINTR);
    return found == 0;
}

static bool answer_body(struct conn *c, struct parts *parts) {
    struct check check = {0};
    unsigned char *piece;
    size_t n;
    int more;
    while ((more = piece_of(c, &piece, &n)) == 1) {
        if (parts == NULL) check_add(&check, piece, n);
        else if (!parts_add(parts, piece, n)) return false;
    }
    if (more < 0 || (parts != NULL && parts->where != AFTER)) return false;
    char body[128];
    int length = parts == NULL
        ? snprintf(body, sizeof body, "{\"bytes\":%ld,\"check\":%ld}", check.bytes, check_end(&check))
        : snprintf(body, sizeof body, "{\"bytes\":%ld,\"check\":%ld,\"parts\":%ld}", parts->check.bytes, check_end(&parts->check), parts->count);
    return answer(c, "application/json", body, (size_t)length);
}

// One request and its answer; false when the connection is over.
static bool serve_one(struct conn *c, bool *counted) {
    char *line = line_of(c), target[256], method[8], type[512] = "";
    if (line == NULL || sscanf(line, "%7s %255s HTTP/1.1", method, target) != 2) return false;
    c->left = 0;
    c->chunked = c->begun = c->over = false;
    bool asks = false;
    while ((line = line_of(c)) != NULL && *line != 0) {
        char *value = strchr(line, ':');
        if (value == NULL) return false;
        *value++ = 0;
        value += strspn(value, " \t");
        if (strcasecmp(line, "content-length") == 0) c->left = strtol(value, NULL, 10);
        else if (strcasecmp(line, "transfer-encoding") == 0) c->chunked = strcasecmp(value, "chunked") == 0;
        else if (strcasecmp(line, "content-type") == 0) snprintf(type, sizeof type, "%s", value);
        else if (strcasecmp(line, "expect") == 0) asks = strcasecmp(value, "100-continue") == 0;
    }
    if (line == NULL) return false;
    if (strcmp(target, "/accepted") == 0) {
        char body[32];
        if (*counted) atomic_fetch_sub(&accepted, 1);
        *counted = false;
        int length = snprintf(body, sizeof body, "%ld", atomic_load(&accepted));
        return answer(c, "text/plain", body, (size_t)length);
    }
    if (strcmp(method, "GET") == 0) {
        if (strcmp(target, "/quick") == 0) return answer_quick(c);
        if (strncmp(target, "/slow?ms=", 9) == 0) return wait_for(c, atoi(target + 9)) && answer_quick(c);
        return false;
    }
    if (strcmp(method, "POST") != 0) return false;
    if (asks && !give(c->fd, "HTTP/1.1 100 Continue\r\n\r\n", 25)) return false;
    if (strcmp(target, "/orders") == 0 || strcmp(target, "/sink") == 0) return answer_body(c, NULL);
    if (strcmp(target, "/parts") != 0) return false;
    struct parts *parts = parts_of(type);
    bool held = parts != NULL && answer_body(c, parts);
    free(parts);
    return held;
}

static void *serve(void *given) {
    struct conn *c = given;
    bool counted = true;
    while (serve_one(c, &counted)) {}
    close(c->fd);
    free(c);
    return NULL;
}

static void must(bool held, const char *what) {
    if (held) return;
    perror(what);
    exit(1);
}

int main(void) {
    signal(SIGPIPE, SIG_IGN);
    int listener = socket(AF_INET, SOCK_STREAM, 0), one = 1;
    must(listener >= 0, "socket");
    must(setsockopt(listener, SOL_SOCKET, SO_REUSEADDR, &one, sizeof one) == 0, "SO_REUSEADDR");
    struct sockaddr_in here = {.sin_family = AF_INET, .sin_addr.s_addr = htonl(INADDR_LOOPBACK)};
    socklen_t length = sizeof here;
    must(bind(listener, (struct sockaddr *)&here, sizeof here) == 0, "bind");
    must(listen(listener, 4096) == 0, "listen");
    must(getsockname(listener, (struct sockaddr *)&here, &length) == 0, "getsockname");
    printf("%d\n", ntohs(here.sin_port));
    fflush(stdout);
    pthread_attr_t small;
    pthread_attr_init(&small);
    pthread_attr_setstacksize(&small, 131072);
    pthread_attr_setdetachstate(&small, PTHREAD_CREATE_DETACHED);
    while (true) {
        int fd = accept(listener, NULL, NULL);
        if (fd < 0) {
            must(errno == EINTR || errno == ECONNABORTED, "accept");
            continue;
        }
        setsockopt(fd, IPPROTO_TCP, TCP_NODELAY, &one, sizeof one);
        atomic_fetch_add(&accepted, 1);
        struct conn *c = malloc(sizeof *c);
        must(c != NULL, "malloc");
        c->fd = fd;
        c->at = c->end = 0;
        pthread_t thread;
        must(pthread_create(&thread, &small, serve, c) == 0, "pthread_create");
    }
}
