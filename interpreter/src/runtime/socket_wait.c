/* `SystemSocket.waitAsync` (choice 3939): a task waits, without holding its thread, until a socket
   that a function of C made and keeps can be read (`wanted` 1), written (2) or either (3). It is
   asked as it is now, never since an edge: the library reads and writes the socket past what the
   loop sees. A socket ready now is not put on the loop. Each wait stands alone and keeps nothing of
   the socket after it, so a socket a type of `std` owns, whose number may be the one given, is not
   touched: on Linux and macOS a copy of the number (`dup`) goes on the first loop once, named by the
   wait itself, as the end of a program is (`PROCESS_ASYNC_RUNTIME`), and comes off and is closed
   when the wait ends; on Windows the driver under the sockets is asked once, through a handle of
   the driver kept for these waits on the first loop. `state`: SG_WAITING, SG_OVER (with `code`, or
   what is ready in `w.got`) or SG_CANCELLED. */
#if defined(_WIN32)
typedef struct { sg_wait w; int state; int code; int wanted; } sg_io_ready;
/* The handle of the driver for these waits, on the first loop; NULL until the first is asked. */
static HANDLE sg_ready_afd = NULL;
/* A cancel, under the clock's lock: the question is called back, and its answer, which still comes,
   lets the block go (`sg_ready_answer`); the task goes on. */
static void sg_ready_cut(sg_delay* d) {
    sg_wait* w = (sg_wait*)d;
    sg_afd_poll* p = (sg_afd_poll*)(void*)w->on.away;
    p->waiter = NULL;
    sg_iosb io;
    sg_NtCancelIoFileEx(sg_ready_afd, &p->io, &io);
    sg_task* job = d->job;
    __atomic_store_n(&w->settled, 2, __ATOMIC_RELEASE);
    SG_WAKE_PAUSE();
    sg_wake(job);
    sg_wait_end(w);
}
static void sg_ready_wait_start(sg_io_ready* x, int64_t handle, int wanted, sg_cancel* token, const char* loc) {
    x->code = 0;
    x->wanted = wanted & 3;
    sg_wait_init(&x->w, sg_ready_cut);
    x->state = SG_OVER;
    if (sg_cancelled(token) || sg_job_cut()) { x->state = SG_CANCELLED; return; }
    sg_wsa_start();
    SOCKET s = (SOCKET)(intptr_t)handle;
    /* Ready now, or not a socket: given at once. */
    WSAPOLLFD now = { s, (SHORT)(((wanted & 1) ? POLLRDNORM : 0) | ((wanted & 2) ? POLLWRNORM : 0)), 0 };
    if (WSAPoll(&now, 1, 0) < 0) { x->code = sg_net_error(); return; }
    if (now.revents & POLLNVAL) { x->code = WSAENOTSOCK; return; }
    int bits = ((now.revents & (POLLRDNORM | POLLHUP | POLLERR)) ? 1 : 0) | ((now.revents & (POLLWRNORM | POLLHUP | POLLERR)) ? 2 : 0);
    if (bits & x->wanted) { x->w.got = (uint8_t)(bits & x->wanted); return; }
    SOCKET base = INVALID_SOCKET;
    DWORD got = 0;
    if (WSAIoctl(s, SIO_BASE_HANDLE, NULL, 0, &base, sizeof base, &got, NULL, NULL) != 0 || base == INVALID_SOCKET) base = s;
    sg_loop_open(loc);
    if (!__atomic_load_n(&sg_ready_afd, __ATOMIC_ACQUIRE)) {
        int code = 0;
        sg_mtx_lock(&sg_loop_lock);
        if (!sg_ready_afd) {
            HANDLE h = NULL;
            code = sg_afd_open(&h, 0);
            if (!code) __atomic_store_n(&sg_ready_afd, h, __ATOMIC_RELEASE);
        }
        sg_mtx_unlock(&sg_loop_lock);
        if (code) { x->code = code; return; }
    }
    sg_afd_poll* p = (calloc)(1, sizeof *p);
    if (!p) abort();
    p->fd = -1;
    p->bits = (uint8_t)x->wanted;
    p->waiter = &x->w;
    p->info.timeout.QuadPart = INT64_MAX;
    p->info.count = 1;
    p->info.exclusive = FALSE;
    p->info.handles[0].handle = (HANDLE)base;
    p->info.handles[0].events = SG_AFD_ABORT | SG_AFD_LOCAL_CLOSE | SG_AFD_CONNECT_FAIL
        | ((wanted & 1) ? SG_AFD_RECEIVE | SG_AFD_ACCEPT | SG_AFD_DISCONNECT : 0) | ((wanted & 2) ? SG_AFD_SEND : 0);
    p->io.u.status = SG_STATUS_PENDING;
    x->w.on.away = (struct sg_far*)(void*)p;
    sg_mtx_lock(&sg_clock_lock);
    if (token && token->cancelled) {
        sg_mtx_unlock(&sg_clock_lock);
        (free)(p);
        x->state = SG_CANCELLED;
        return;
    }
    if (token) sg_wait_link(&x->w, token);
    sg_wait_hold(&x->w);
    /* Under the clock's lock, which the answer takes first: it sees the wait it ends. */
    LONG status = sg_NtDeviceIoControlFile(sg_ready_afd, NULL, NULL, &p->io, &p->io, SG_IOCTL_AFD_POLL, &p->info, sizeof p->info, &p->info, sizeof p->info);
    if (status < 0) {
        p->waiter = NULL;
        sg_wait_unlink(&x->w);
        sg_wait_unhold(&x->w);
        sg_mtx_unlock(&sg_clock_lock);
        (free)(p);
        x->code = (int)sg_RtlNtStatusToDosError(status);
        return;
    }
    sg_mtx_unlock(&sg_clock_lock);
    x->state = SG_WAITING;
}
static bool sg_ready_wait_ready(sg_io_ready* x) {
    if (x->state != SG_WAITING) return true;
    if (!sg_wait_settled(&x->w)) return false;
    x->state = sg_wait_state(&x->w);
    return true;
}
#else
/* `copy`: the copy of the number on the loop, -1 when there is none. */
typedef struct { sg_wait w; int state; int code; int wanted; int copy; } sg_io_ready;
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
static void sg_ready_wait_start(sg_io_ready* x, int64_t handle, int wanted, sg_cancel* token, const char* loc) {
    x->code = 0;
    x->copy = -1;
    x->wanted = wanted & 3;
    sg_wait_init(&x->w, sg_ready_cut);
    x->state = SG_OVER;
    if (sg_cancelled(token) || sg_job_cut()) { x->state = SG_CANCELLED; return; }
    int fd = (int)handle;
    /* Ready now, or not open: given at once. */
    struct pollfd now = { fd, (short)(((wanted & 1) ? POLLIN : 0) | ((wanted & 2) ? POLLOUT : 0)), 0 };
    int seen;
    while ((seen = poll(&now, 1, 0)) < 0 && errno == EINTR) {}
    if (seen < 0) { x->code = sg_os_error(); return; }
    if (now.revents & POLLNVAL) { x->code = EBADF; return; }
    int bits = ((now.revents & (POLLIN | POLLHUP | POLLERR)) ? 1 : 0) | ((now.revents & (POLLOUT | POLLHUP | POLLERR)) ? 2 : 0);
    if (bits & x->wanted) { x->w.got = (uint8_t)(bits & x->wanted); return; }
    x->copy = fcntl(fd, F_DUPFD_CLOEXEC, 0);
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
/* Whether the wait is over; the copy then comes off the loop, where a wait of Linux leaves it, and
   is closed. */
static bool sg_ready_wait_ready(sg_io_ready* x) {
    if (x->state != SG_WAITING) return true;
    if (!sg_wait_settled(&x->w)) return false;
    x->state = sg_wait_state(&x->w);
#if defined(__linux__)
    epoll_ctl(sg_loops[0].fd, EPOLL_CTL_DEL, x->copy, NULL);
#endif
    close(x->copy);
    x->copy = -1;
    return true;
}
#endif
/* What the wait gives `SystemSocket.waitAsync`: the ways that are ready, of those it wanted. */
static inline int sg_ready_got(sg_io_ready* x) { return x->w.got & x->wanted; }
