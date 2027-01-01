/* `SystemSocket.waitAsync` (choice 3939): a task waits, without holding its thread, until a socket
   that a function of C made and keeps can be read (`wanted` 1), written (2) or either (3). It is
   asked as it is now, never since an edge: the library reads and writes the socket past what the
   loop sees. Each wait stands alone and keeps nothing of the socket after it, so a socket a type of
   `std` owns, whose number may be the one given, is not harmed. On Linux the ring of the thread
   watches it (choice 4672), told of it together with what the other tasks there ask for; the kernel
   holds the socket meanwhile. What the ring answers only wakes the task, and the socket itself is
   asked then: a byte is put into a socket before whoever waits for it is told, so one that was seen
   and read in between has its telling still to come, and that ends the next wait of a ring with
   nothing there. Without a ring, and on macOS, a socket ready now gives at once, and
   for another a copy of the number (`dup`) goes on the first loop once, named by the wait itself, as
   the end of a program is (`PROCESS_ASYNC_RUNTIME`), and comes off and is closed when the wait ends.
   On Windows the driver under the sockets answers only one question out for a socket, and one asked
   while another is out waits for ever, so the wait goes into the slot of the socket, as a wait of a
   type of `std` does (`NET_ASYNC_RUNTIME`), and all share its one question; a slot the wait put on a
   loop is let go of when no one waits in it. `state`: SG_WAITING, SG_OVER
   (with `code`, or what is ready in `w.got`) or SG_CANCELLED. */
#if defined(_WIN32)
/* `fd`: the socket whose slot the wait is in, -1 when it is in none. */
typedef struct { sg_wait w; int state; int code; int wanted; int fd; } sg_io_ready;
static void sg_ready_wait_start(sg_io_ready* x, int64_t handle, int wanted, sg_cancel* token, const char* loc) {
    x->code = 0;
    x->wanted = wanted & 3;
    x->fd = -1;
    sg_wait_init(&x->w, sg_wait_cut);
    x->state = SG_OVER;
    if (sg_cancelled(token) || sg_job_cut()) { x->state = SG_CANCELLED; return; }
    sg_wsa_start();
    SOCKET s = (SOCKET)(intptr_t)handle;
    /* A socket's slot is found by its number as an `int`, as the types of `std` keep it. */
    int fd = handle >= 0 && handle <= INT_MAX ? (int)handle : -1;
    for (;;) {
        /* As a call of a type of `std` tries its socket: what the loop has seen, read first, and if
           it sees the socket ready while the wait goes into the slot, the socket is asked again. */
        uint32_t seen = sg_slot_tick(fd);
        WSAPOLLFD now = { s, (SHORT)(((wanted & 1) ? POLLRDNORM : 0) | ((wanted & 2) ? POLLWRNORM : 0)), 0 };
        if (WSAPoll(&now, 1, 0) < 0) { x->code = sg_net_error(); return; }
        if (now.revents & POLLNVAL) { x->code = WSAENOTSOCK; return; }
        int bits = ((now.revents & (POLLRDNORM | POLLHUP | POLLERR)) ? 1 : 0) | ((now.revents & (POLLWRNORM | POLLHUP | POLLERR)) ? 2 : 0);
        if (bits & x->wanted) { x->w.got = (uint8_t)(bits & x->wanted); return; }
        if (fd < 0) { x->code = SG_E_MFILE; return; }
        int st = sg_wait_list(&x->w, fd, x->wanted, true, seen, token, loc);
        if (st == SG_AGAIN) continue;
        if (st == SG_WAITING) {
            x->fd = fd;
            x->state = SG_WAITING;
            return;
        }
        sg_slot_let_go(fd);
        if (st == SG_CANCELLED) x->state = SG_CANCELLED;
        else x->code = st;
        return;
    }
}
static bool sg_ready_wait_ready(sg_io_ready* x) {
    if (x->state != SG_WAITING) return true;
    if (!sg_wait_settled(&x->w)) return false;
    x->state = sg_wait_state(&x->w);
    sg_slot_let_go(x->fd);
    x->fd = -1;
    return true;
}
#else
/* `fd`: the socket; `copy`: the copy of its number on the loop, -1 when there is none. */
typedef struct { sg_wait w; int state; int code; int wanted; int fd; int copy; } sg_io_ready;
/* The copy goes on the first loop, once, for what is wanted. On macOS a filter for each way, added
   off and then turned on, so a filter that went on before the other was refused never fires: the
   copy closed takes it off. */
static int sg_ready_arm(sg_wait* w, int wanted) {
#if defined(__linux__)
    struct epoll_event e = { .events = EPOLLONESHOT | ((wanted & 1) ? EPOLLIN | EPOLLRDHUP : 0) | ((wanted & 2) ? EPOLLOUT : 0), .data.u64 = (uint64_t)(uintptr_t)w };
    return epoll_ctl(sg_loops[0].fd, EPOLL_CTL_ADD, w->on.fd, &e) == 0 ? 0 : sg_os_error();
#else
    struct kevent k[2];
    struct kevent said[2];
    int n = 0;
    if (wanted & 1) { EV_SET(&k[n], w->on.fd, EVFILT_READ, EV_ADD | EV_DISABLE | EV_ONESHOT | EV_RECEIPT, 0, 0, w); n++; }
    if (wanted & 2) { EV_SET(&k[n], w->on.fd, EVFILT_WRITE, EV_ADD | EV_DISABLE | EV_ONESHOT | EV_RECEIPT, 0, 0, w); n++; }
    int got = kevent(sg_loops[0].fd, k, n, said, n, NULL);
    if (got < 0) return sg_os_error();
    for (int j = 0; j < got; j++) {
        if ((said[j].flags & EV_ERROR) && said[j].data) return (int)said[j].data;
    }
    /* Not undone if it fails: a filter turned on may have fired, and the wait is the loop's now. */
    for (int j = 0; j < n; j++) k[j].flags = EV_ENABLE | EV_RECEIPT;
    (void)kevent(sg_loops[0].fd, k, n, said, n, NULL);
    return 0;
#endif
}
/* A cancel, under the clock's lock: the copy comes off the loop, and the loop wakes the task once it
   is done with the events that could name the wait (see `sg_loop_round`). */
static void sg_ready_cut(sg_delay* d) {
    sg_wait* w = (sg_wait*)d;
#if defined(__linux__)
    epoll_ctl(sg_loops[0].fd, EPOLL_CTL_DEL, w->on.fd, NULL);
#else
    struct kevent k;
    EV_SET(&k, w->on.fd, EVFILT_READ, EV_DELETE, 0, 0, NULL);
    (void)kevent(sg_loops[0].fd, &k, 1, NULL, 0, NULL);
    EV_SET(&k, w->on.fd, EVFILT_WRITE, EV_DELETE, 0, 0, NULL);
    (void)kevent(sg_loops[0].fd, &k, 1, NULL, 0, NULL);
#endif
    sg_mtx_lock(&sg_loop_lock);
    w->cut = sg_loop_cut;
    sg_loop_cut = w;
    sg_mtx_unlock(&sg_loop_lock);
    sg_loop_kick(0);
}
/* The socket is asked as it is now; one that is not ready is waited for without a ring. */
static void sg_ready_wait_copy(sg_io_ready* x, sg_cancel* token, const char* loc) {
    sg_wait_init(&x->w, sg_ready_cut);
    x->state = SG_OVER;
    if (sg_cancelled(token) || sg_job_cut()) { x->state = SG_CANCELLED; return; }
    /* Ready now, or not open: given at once. */
    struct pollfd now = { x->fd, (short)(((x->wanted & 1) ? POLLIN : 0) | ((x->wanted & 2) ? POLLOUT : 0)), 0 };
    int seen;
    while ((seen = poll(&now, 1, 0)) < 0 && errno == EINTR) {}
    if (seen < 0) { x->code = sg_os_error(); return; }
    if (now.revents & POLLNVAL) { x->code = EBADF; return; }
    int bits = ((now.revents & (POLLIN | POLLHUP | POLLERR)) ? 1 : 0) | ((now.revents & (POLLOUT | POLLHUP | POLLERR)) ? 2 : 0);
    if (bits & x->wanted) { x->w.got = (uint8_t)(bits & x->wanted); return; }
    x->copy = fcntl(x->fd, F_DUPFD_CLOEXEC, 0);
    if (x->copy < 0) { x->code = sg_os_error(); return; }
    sg_loop_open(loc);
    /* Always told, as the end of a program is: the loop and an end of the wait by its own task take
       the clock's lock in turn. */
    x->w.told = true;
    x->w.on.fd = x->copy;
    __atomic_store_n(&x->w.posted, 1, __ATOMIC_RELEASE);
    int code = 0;
    if (token) {
        sg_mtx_lock(&sg_clock_lock);
        if (token->cancelled) {
            code = -1;
        } else {
            sg_wait_link(&x->w, token);
            sg_wait_hold(&x->w);
            code = sg_ready_arm(&x->w, x->wanted);
            if (code) {
                sg_wait_unlink(&x->w);
                sg_wait_unhold(&x->w);
            }
        }
        sg_mtx_unlock(&sg_clock_lock);
    } else {
        sg_wait_hold(&x->w);
        code = sg_ready_arm(&x->w, x->wanted);
        if (code) sg_wait_unhold(&x->w);
    }
    if (code) {
        close(x->copy);
        x->copy = -1;
        if (code < 0) x->state = SG_CANCELLED;
        else x->code = code;
        return;
    }
    x->state = SG_WAITING;
}
/* In the tests with pauses (`SG_PAUSE_WAKES`) the ring is asked for room to write as well, which there is: it
   wakes a wait to read for nothing. */
#ifdef SG_PAUSE_WAKES
#define SG_READY_VAIN EPOLLOUT
#else
#define SG_READY_VAIN 0
#endif
static void sg_ready_wait_start(sg_io_ready* x, int64_t handle, int wanted, sg_cancel* token, const char* loc) {
    x->code = 0;
    x->wanted = wanted & 3;
    x->fd = (int)handle;
    x->copy = -1;
#if defined(__linux__)
    x->state = sg_ring_wait(&x->w, (sg_uring_ask){ .op = SG_URING_WATCH, .fd = x->fd, .what = ((wanted & 1) ? EPOLLIN | EPOLLRDHUP : 0) | ((wanted & 2) ? EPOLLOUT : 0) | SG_READY_VAIN }, token, loc);
    if (x->state != SG_NO_RING) return;
#endif
    sg_ready_wait_copy(x, token, loc);
}
/* Whether the wait is over; the copy then comes off the loop, where a wait of Linux leaves it, and
   is closed. Whatever a ring answers, the socket says what it is ready for, or what is wrong with it:
   the wait goes on without a ring where it is not ready after all. */
static bool sg_ready_wait_ready(sg_io_ready* x) {
    if (x->state != SG_WAITING) return true;
    if (!sg_wait_settled(&x->w)) return false;
    x->state = sg_wait_state(&x->w);
#if defined(__linux__)
    if (x->w.ringed) {
        if (x->state != SG_CANCELLED) sg_ready_wait_copy(x, x->w.told_by, "");
        return x->state != SG_WAITING;
    }
    epoll_ctl(sg_loops[0].fd, EPOLL_CTL_DEL, x->copy, NULL);
#endif
    close(x->copy);
    x->copy = -1;
    return true;
}
#endif
/* What the wait gives `SystemSocket.waitAsync`: the ways that are ready, of those it wanted. */
static inline int sg_ready_got(sg_io_ready* x) { return x->w.got & x->wanted; }
