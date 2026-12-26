"""No program of SG here: a client sends so many bytes on a connection the server then closes first, so that TIME_WAIT is
on the server's side, and connects again from the same port, at once or two seconds later. Whether the system answers."""
import errno, socket, select, struct, sys, threading, time

ANY = ("127.0.0.1", 0)

def whole(s, n):
    while n:
        got = s.recv(min(n, 1 << 20))
        if not got:
            raise ConnectionError("ended early")
        n -= len(got)

def answer(c):
    try:
        whole(c, struct.unpack("!q", c.recv(8, socket.MSG_WAITALL))[0])
        c.sendall(b"x")
    except (OSError, struct.error):
        pass
    c.close()

def serve(s):
    while True:
        c, _ = s.accept()
        threading.Thread(target=answer, args=(c,), daemon=True).start()

def begin(at, port, wait):
    """A connection from `port`, and the seconds it took: None and why when it was not made."""
    s = socket.socket()
    # The connection before may still be ending on this side: its port is free a moment later.
    until = time.monotonic() + 0.3
    while True:
        try:
            s.bind(("127.0.0.1", port))
            break
        except OSError as e:
            if time.monotonic() > until:
                s.close()
                return None, f"bind {e.errno}"
            time.sleep(0.002)
    s.setblocking(False)
    began = time.monotonic()
    code = s.connect_ex(at)
    if code not in (0, errno.EINPROGRESS, 10035):
        s.close()
        return None, f"connect {code}"
    _, w, x = select.select([], [s], [s], wait)
    took = time.monotonic() - began
    err = s.getsockopt(socket.SOL_SOCKET, socket.SO_ERROR)
    if x or err or not w:
        s.close()
        return None, f"silent for {took:.1f} s" + (f", then error {err}" if err or x else "")
    s.setblocking(True)
    return s, took

def tried(at, size, gap, tries, told):
    made, silent, other, longest = 0, [], [], 0.0
    body, port = bytes(size), 0
    for _ in range(tries + 1):
        s, how = begin(at, port, 25 if not silent else 3)
        if s is None:
            (silent if how.startswith("silent") else other).append(how)
            port = 0
            continue
        if port:
            made += 1
            longest = max(longest, how)
        port = s.getsockname()[1]
        s.sendall(struct.pack("!q", size) + body)
        while s.recv(16):
            pass
        s.close()
        time.sleep(gap)
    told.append((gap, size, f"{size:>9} bytes, again after {gap} s: {made} made (longest {longest * 1000:.0f} ms), {len(silent)} silent {silent[:3]}, {len(other)} other {other[:3]}"))

if __name__ == "__main__":
    s = socket.socket()
    s.bind(ANY)
    s.listen(socket.SOMAXCONN)
    threading.Thread(target=serve, args=(s,), daemon=True).start()
    told = []
    ts = [threading.Thread(target=tried, args=(s.getsockname(), size, gap, 4 if gap else 12, told)) for size in (0, 1000, 64_000, 1_000_000, 16_000_000) for gap in (0, 2)]
    [t.start() for t in ts]
    [t.join() for t in ts]
    print(sys.platform)
    for _, _, line in sorted(told):
        print(line)
