"""Whether Windows itself leaves a connect of the loopback waiting: no program of SG here. A server closes each
connection first, so that TIME_WAIT is on its side, or the client does; each connect that takes over 300 ms is told."""
import errno, multiprocessing, select, socket, sys, threading, time

def serve(port, first):
    s = socket.socket()
    s.bind(("127.0.0.1", 0))
    s.listen(socket.SOMAXCONN)
    port.value = s.getsockname()[1]
    while True:
        c, _ = s.accept()
        if first == "server":
            c.close()
        else:
            threading.Thread(target=ended, args=(c,), daemon=True).start()

def ended(c):
    try:
        c.recv(1)
    except OSError:
        pass
    c.close()

def client(port, first_closer, until, out, counts):
    count = 0
    while time.monotonic() < until:
        s = socket.socket()
        s.setblocking(False)
        began = time.monotonic()
        code = s.connect_ex(("127.0.0.1", port))
        if code not in (0, errno.EINPROGRESS, 10035):
            counts.append(0)
            refused.append(code)
            s.close()
            time.sleep(0.1)
            continue
        _, w, x = select.select([], [s], [s], 15)
        took = time.monotonic() - began
        err = s.getsockopt(socket.SOL_SOCKET, socket.SO_ERROR)
        if took > 0.3 or not w:
            out.append((round(took, 3), s.getsockname()[1] if not err else 0, err, code, bool(w), bool(x)))
        s.setblocking(True)
        if w and not err:
            try:
                s.settimeout(5)
                if first_closer == "server":
                    s.recv(1)
            except OSError:
                pass
        s.close()
        count += 1
        if first_closer == "client":
            time.sleep(0.03)
    counts.append(count)

refused = []

def phase(first_closer, seconds):
    port = multiprocessing.Value("i", 0)
    p = multiprocessing.Process(target=serve, args=(port, first_closer), daemon=True)
    p.start()
    while not port.value:
        time.sleep(0.05)
    out, counts = [], []
    until = time.monotonic() + seconds
    ts = [threading.Thread(target=client, args=(port.value, first_closer, until, out, counts)) for _ in range(6)]
    [t.start() for t in ts]
    [t.join() for t in ts]
    p.terminate()
    lines = [f"{first_closer} closes first: {sum(counts)} connects, {len(out)} over 300 ms, {len(refused)} not begun {sorted(set(refused))}"]
    lines += [f"   seconds, port, error, code, writable, excepted: {each}" for each in sorted(out, reverse=True)[:25]]
    print("\n".join(lines), flush=True)

if __name__ == "__main__":
    both = [multiprocessing.Process(target=phase, args=(who, float(sys.argv[1]))) for who in ("server", "client")]
    [p.start() for p in both]
    [p.join() for p in both]
