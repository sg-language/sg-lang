/* What `asks.c` and `streams.c` share: the files of what is asked and answered, the poller of a thread, and
   how each says what went wrong. PROGRAM and `usage` are the program's own. */

#include <arpa/inet.h>
#include <errno.h>
#include <fcntl.h>
#include <netinet/in.h>
#include <netinet/tcp.h>
#include <stdatomic.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/resource.h>
#include <sys/socket.h>
#include <unistd.h>
#ifdef __linux__
#include <sys/epoll.h>
#else
#include <sys/event.h>
#endif
#include "histogram.h"

#define MOST_ASKS 1024
/* so many connections of a thread open at a time, that the queue of the server does not overflow */
#define MOST_OPENING 64
#define MOST_ERRORS 1000
#define SECOND 1000000000ll

static void usage(const char* why);

static void die(const char* what) {
    fprintf(stderr, PROGRAM ": %s: %s\n", what, strerror(errno));
    exit(1);
}

static atomic_int said;
/* The first few of what went wrong, in words. */
#define SAY(...) do { if (atomic_fetch_add(&said, 1) < 5) fprintf(stderr, PROGRAM ": " __VA_ARGS__); } while (0)

/* ---- what is asked: a file with the bytes of a request of HTTP/1.1, and one whose first line is the status it is
   answered with and whose rest is the body, held to byte for byte; the status alone holds the answer to that */

typedef struct {
    const char* name;
    char* bytes;
    size_t size;
    int status;
    char* body;
    size_t body_size;
    bool held; /* to its body too */
} ask;

static ask asks[MOST_ASKS];
static int asks_n;

static char* read_file(const char* path, size_t* size) {
    FILE* f = fopen(path, "rb");
    if (!f) die(path);
    fseek(f, 0, SEEK_END);
    long n = ftell(f);
    rewind(f);
    char* bytes = malloc((size_t)n + 1);
    if (n < 0 || !bytes || fread(bytes, 1, (size_t)n, f) != (size_t)n) die(path);
    fclose(f);
    bytes[n] = 0;
    *size = (size_t)n;
    return bytes;
}

static void add_ask(char* pair) {
    char* colon = strrchr(pair, ':');
    if (!colon) usage("--ask REQUEST:ANSWER");
    if (asks_n == MOST_ASKS) usage("too many requests");
    *colon = 0;
    ask* a = &asks[asks_n++];
    const char* slash = strrchr(pair, '/');
    a->name = slash ? slash + 1 : pair;
    a->bytes = read_file(pair, &a->size);
    size_t size;
    char* answer = read_file(colon + 1, &size);
    a->status = atoi(answer);
    char* line = memchr(answer, '\n', size);
    a->held = line != NULL;
    a->body = line ? line + 1 : answer + size;
    a->body_size = size - (size_t)(a->body - answer);
    if (a->size == 0 || a->status < 200) usage("a request with no bytes, or an answer with no status");
}

static double number(const char* s, const char* name) {
    char* end;
    double v = s ? strtod(s, &end) : -1;
    if (!s || end == s || v < 0) usage(name);
    return v;
}

/* ---- the server */

static struct sockaddr_in target;
static int sources = 1;

static void find_target(char* address) {
    char* colon = strrchr(address, ':');
    if (!colon) usage("HOST:PORT");
    *colon = 0;
    target.sin_family = AF_INET;
    target.sin_port = htons((uint16_t)atoi(colon + 1));
    if (inet_pton(AF_INET, address, &target.sin_addr) != 1) usage("the host is an address of IPv4");
}

/* A socket that does not wait, on its way to the server from one of the `sources`; `errno` is that of `connect`, 0 when it
   goes well. */
static int start_connecting(int index) {
    int fd = socket(AF_INET, SOCK_STREAM, 0);
    if (fd < 0) die("socket");
    if (fcntl(fd, F_SETFL, O_NONBLOCK) != 0) die("fcntl");
    int one = 1;
    setsockopt(fd, IPPROTO_TCP, TCP_NODELAY, &one, sizeof one);
    if (sources > 1) {
#ifdef IP_BIND_ADDRESS_NO_PORT
        setsockopt(fd, IPPROTO_IP, IP_BIND_ADDRESS_NO_PORT, &one, sizeof one);
#endif
        struct sockaddr_in from = {.sin_family = AF_INET, .sin_addr.s_addr = htonl(INADDR_LOOPBACK + (uint32_t)(index % sources))};
        if (bind(fd, (struct sockaddr*)&from, sizeof from) != 0) die("bind");
    }
    bool going = connect(fd, (struct sockaddr*)&target, sizeof target) == 0 || errno == EINPROGRESS;
    if (going) errno = 0;
    return fd;
}

static void allow_files(int wanted) {
    struct rlimit files;
    getrlimit(RLIMIT_NOFILE, &files);
    if (files.rlim_cur < (rlim_t)wanted + 64) {
        files.rlim_cur = (rlim_t)wanted + 64;
        if (files.rlim_cur > files.rlim_max || setrlimit(RLIMIT_NOFILE, &files) != 0) usage("more connections than files may be open");
    }
}

/* ---- the poller: what comes is always waited for, room to send only when it is wanted */

static int poll_new(void) {
#ifdef __linux__
    int p = epoll_create1(0);
#else
    int p = kqueue();
#endif
    if (p < 0) die("poll");
    return p;
}

static void poll_add(int p, int fd, void* c) {
#ifdef __linux__
    struct epoll_event ev = {.events = EPOLLIN | EPOLLRDHUP | EPOLLOUT, .data.ptr = c};
    if (epoll_ctl(p, EPOLL_CTL_ADD, fd, &ev) != 0) die("epoll_ctl");
#else
    struct kevent ev[2];
    EV_SET(&ev[0], fd, EVFILT_READ, EV_ADD, 0, 0, c);
    EV_SET(&ev[1], fd, EVFILT_WRITE, EV_ADD, 0, 0, c);
    if (kevent(p, ev, 2, NULL, 0, NULL) != 0) die("kevent");
#endif
}

static void poll_room(int p, int fd, void* c, bool want) {
#ifdef __linux__
    struct epoll_event ev = {.events = EPOLLIN | EPOLLRDHUP | (want ? EPOLLOUT : 0), .data.ptr = c};
    if (epoll_ctl(p, EPOLL_CTL_MOD, fd, &ev) != 0) die("epoll_ctl");
#else
    struct kevent ev;
    EV_SET(&ev, fd, EVFILT_WRITE, want ? EV_ENABLE : EV_DISABLE, 0, 0, c);
    if (kevent(p, &ev, 1, NULL, 0, NULL) != 0) die("kevent");
#endif
}

/* Waits for `wait` ns at the most and calls `happened` for each connection something came for. */
static void poll_wait(int p, int64_t wait, void* worker, void (*happened)(void* worker, void* conn, bool in, bool out)) {
#ifdef __linux__
    struct epoll_event evs[256];
    int n = epoll_wait(p, evs, 256, (int)((wait + 999999) / 1000000));
#else
    struct kevent evs[256];
    struct timespec ts = {(time_t)(wait / SECOND), (long)(wait % SECOND)};
    int n = kevent(p, NULL, 0, evs, 256, &ts);
#endif
    if (n < 0 && errno != EINTR) die("poll");
    for (int i = 0; i < n; i++) {
#ifdef __linux__
        uint32_t e = evs[i].events;
        happened(worker, evs[i].data.ptr, e & (EPOLLIN | EPOLLRDHUP | EPOLLHUP | EPOLLERR), e & (EPOLLOUT | EPOLLHUP | EPOLLERR));
#else
        happened(worker, evs[i].udata, evs[i].filter == EVFILT_READ, evs[i].filter == EVFILT_WRITE);
#endif
    }
}

/* What a socket whose connecting ended says of it: 0 when it is connected. */
static int connect_error(int fd) {
    int error = 0;
    socklen_t len = sizeof error;
    return getsockopt(fd, SOL_SOCKET, SO_ERROR, &error, &len) != 0 ? errno : error;
}
