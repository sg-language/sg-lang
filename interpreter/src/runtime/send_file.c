
/* `System.sendFileAsync` (choice 4675), under `writeFromAsync`: what waits to go to a connection, and
   behind it some of a file, which the system sends from its own cache of the disk (`sendfile`), so its
   bytes never come into the program. `sent` is how many of the file went once all that waited has: as many
   as the connection took at once, so a slow other side is seen after each of them, or 0 where the file
   gave none. Less than 0 says that nothing was begun and the caller reads and writes by hand: -2 for what
   the block of the reader holds, which comes first, after which the caller may ask again; -1 for another
   reader or writer, and for so little of a file that one piece together with what waits goes sooner
   (`SG_FILE_LEAST`).
   The call would hold its thread while the disk is read, which no task may do to the others (choice
   1871). So the kernel is asked first, as for a read (1872), whether the first and the last byte lie in its
   cache; only then is the call made here. Otherwise, and on a file system that cannot say (the layers a
   container is made of, a disk in memory), or a system that cannot be asked, a thread of input and output
   makes it while the task waits: one turn of a thread for up to `SG_FILE_MOST` bytes, where reading by hand
   takes one for each 64 KB. It is given to one only when the connection has room. A hole in the cache
   between the two bytes is read here, and holds the thread for one piece at most. */
#if SG_SEND_FILE && (defined(__linux__) || defined(__APPLE__))
#if defined(__APPLE__)
#include <sys/uio.h>
#endif
#define SG_FILE_LEAST 32768
#define SG_FILE_MOST 1048576
enum { SG_FILE_HERE, SG_FILE_WAITS, SG_FILE_AWAY, SG_FILE_OVER };
typedef struct {
    sg_wait w;
    sg_io io;
    sg_socket* s;
    sg_reader* r;
    sg_cancel* token;
    const char* loc;
    /* What waits to go before the file. */
    const uint8_t* from;
    int64_t len;
    /* How much of the file this call may send, and how much it did. */
    int64_t most;
    int64_t sent;
    /* What `sg_slot_tick` gave before the connection was last tried. */
    uint32_t seen;
    int code;
    int phase;
} sg_file_send;
/* Whether the bytes lie in the cache of the system, as far as their first and their last tell. */
static bool sg_file_cached(const sg_file_send* x) {
#if defined(__linux__)
    for (int k = 0; k < 2; k++) {
        uint8_t byte;
        struct iovec v = { &byte, 1 };
        if (syscall(SYS_preadv2, x->r->fd, &v, 1, (long)(x->r->done + (k ? x->most - 1 : 0)), 0L, RWF_NOWAIT) != 1) return false;
    }
    return true;
#else
    (void)x;
    return false;
#endif
}
/* Whether the connection takes more now; one that is broken does, and the send is told how. */
static bool sg_file_room(int fd) {
    struct pollfd now = { fd, POLLOUT, 0 };
    int n;
    while ((n = poll(&now, 1, 0)) < 0 && errno == EINTR) {}
    return n != 0;
}
/* One call of `sendfile`, here or on a thread: 0, or what stopped it. What is wrong with the file alone
   ends the call with 0 sent: the caller then reads it, and is told by the read. The reader stands behind
   what went, its block, which was empty, holds nothing of where it stands now, and the system, which did
   not move its own place in the file, is told the reader's with each call from here on, as after a `seek`. */
static int sg_file_part(sg_file_send* x) {
    sg_reader* r = x->r;
    int64_t sent = 0;
    int code = 0;
#if defined(__linux__)
    /* A connection whose other side has gone answers with SIGPIPE, which would end the program, and the
       call has no flag that leaves it out as `send` has: the thread holds it back meanwhile, and takes
       away the one it raised. One raised behind a part that went is not told of: the call gives the part. */
    const struct timespec none = { 0, 0 };
    sigset_t gone, before;
    sigemptyset(&gone);
    sigaddset(&gone, SIGPIPE);
    pthread_sigmask(SIG_BLOCK, &gone, &before);
    off_t at = (off_t)r->done;
    long n = syscall(SYS_sendfile, x->s->fd, r->fd, &at, (size_t)x->most);
    if (n < 0) code = errno;
    else sent = n;
    if (n < x->most && !sigismember(&before, SIGPIPE)) (void)sigtimedwait(&gone, NULL, &none);
    pthread_sigmask(SIG_SETMASK, &before, NULL);
#else
    off_t n = (off_t)x->most;
    if (sendfile(r->fd, x->s->fd, (off_t)r->done, &n, NULL, 0) != 0) code = errno;
    /* What went before the connection was full, or a signal came. */
    if (n > 0 && (code == EAGAIN || code == EINTR)) code = 0;
    sent = n;
#endif
    if (code == EWOULDBLOCK) return EAGAIN;
    if (code == EIO || code == EINVAL || code == ENOSYS || code == EOPNOTSUPP || code == ENOTSUP || code == ESPIPE || code == EOVERFLOW || code == ESTALE) return 0;
    if (code) return code;
    if (sent > 0 && !r->placed) r->placed = SG_SOUGHT;
    x->sent = sent;
    r->done += sent;
    r->checked = r->done;
    r->at = r->len = 0;
    return 0;
}
static void sg_file_run(sg_io* io) {
    sg_file_send* x = (sg_file_send*)(void*)((char*)io - offsetof(sg_file_send, io));
    x->code = sg_file_part(x);
}
/* Goes on until it is done (true) or waits, for the connection or for the thread (false). */
static bool sg_file_send_go(sg_file_send* x) {
    int fd = x->s->fd;
    for (;;) {
        int code = 0;
        if (x->phase == SG_FILE_AWAY) {
            code = x->code;
            x->code = 0;
            x->phase = SG_FILE_HERE;
        } else {
            x->seen = sg_slot_tick(fd);
            while (x->len > 0) {
#if defined(__linux__)
                /* More comes at once: the two leave together. */
                ssize_t n = send(fd, x->from, sg_call_most(x->len), MSG_NOSIGNAL | MSG_MORE);
#else
                ssize_t n = send(fd, x->from, sg_call_most(x->len), 0);
#endif
                if (n < 0) {
                    code = errno == EWOULDBLOCK ? EAGAIN : sg_os_error();
                    break;
                }
                x->from += n;
                x->len -= n;
            }
            if (!code) {
                if (sg_file_cached(x)) {
                    code = sg_file_part(x);
                } else if (!sg_file_room(fd)) {
                    code = EAGAIN;
                } else {
                    x->phase = SG_FILE_AWAY;
                    sg_io_start(&x->io, sg_file_run, x->loc);
                    return false;
                }
            }
        }
        if (code == EINTR) continue;
        if (code == EAGAIN) {
            code = sg_wait_start(&x->w, fd, true, x->seen, x->token, x->loc);
            if (code == SG_AGAIN) continue;
            if (code == SG_WAITING) {
                x->phase = SG_FILE_WAITS;
                return false;
            }
            if (code == SG_CANCELLED) code = SG_CUT;
        }
        x->code = code;
        x->phase = SG_FILE_OVER;
        return true;
    }
}
static void sg_file_send_start(sg_file_send* x, sg_socket* s, const uint8_t* from, int64_t len, sg_reader* r, int64_t most, sg_cancel* token, const char* loc) {
    x->sent = -1;
    x->code = 0;
    x->phase = SG_FILE_OVER;
    if (!s || !r || r == &sg_stdin || r->sock || r->ended || most < SG_FILE_LEAST) return;
    if (r->at < r->len) {
        x->sent = -2;
        return;
    }
    if (sg_cancelled(token) || sg_job_cut()) {
        x->code = SG_CUT;
        return;
    }
    sg_socket_nonblock(s);
    x->s = s;
    x->r = r;
    x->token = token;
    x->loc = loc;
    x->from = from;
    x->len = len;
    x->most = most < SG_FILE_MOST ? most : SG_FILE_MOST;
    x->sent = 0;
    x->phase = SG_FILE_HERE;
    (void)sg_file_send_go(x);
}
static bool sg_file_send_ready(sg_file_send* x) {
    if (x->phase == SG_FILE_OVER) return true;
    if (x->phase == SG_FILE_AWAY) return sg_io_done(&x->io) && sg_file_send_go(x);
    if (!sg_wait_settled(&x->w)) return false;
    if (sg_wait_state(&x->w) == SG_CANCELLED) {
        x->code = SG_CUT;
        x->phase = SG_FILE_OVER;
        return true;
    }
    x->phase = SG_FILE_HERE;
    return sg_file_send_go(x);
}
#else
/* A program in which no file meets a connection, and Windows: every source is read and written by hand. */
typedef struct { int64_t sent; int code; } sg_file_send;
#ifndef SG_CUT
#define SG_CUT (-6)
#endif
static inline void sg_file_send_start(sg_file_send* x, void* s, const uint8_t* from, int64_t len, void* r, int64_t most, const void* token, const char* loc) {
    (void)s;
    (void)from;
    (void)len;
    (void)r;
    (void)most;
    (void)token;
    (void)loc;
    x->sent = -1;
    x->code = 0;
}
static inline bool sg_file_send_ready(const sg_file_send* x) { (void)x; return true; }
#endif
