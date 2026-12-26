"""Runs the soak of depot over and over for so many minutes, with so many busy processes beside it, and shows what the
runtime wrote of each connect that waited over a second (`SG_HUNT`)."""
import multiprocessing, os, pathlib, subprocess, sys, time

def burn():
    while True:
        pass

if __name__ == "__main__":
    minutes, busy, seed = float(sys.argv[1]), int(sys.argv[2]), int(sys.argv[3])
    here = pathlib.Path(__file__).resolve().parent
    log = pathlib.Path(os.environ["SG_HUNT"])
    for _ in range(busy):
        multiprocessing.Process(target=burn, daemon=True).start()
    until, runs, bad = time.monotonic() + minutes * 60, 0, 0
    while time.monotonic() < until:
        done = subprocess.run([sys.executable, str(here.parent / "trials" / "depot" / "check.py"), "--soak", "1", "--no-sanitizers",
                               "--servers", "sg", "--clients", "sg", "--seed", str(seed + runs * 100)], capture_output=True, text=True)
        runs += 1
        lines = [l for l in done.stdout.splitlines() if "rounds" in l or "round " in l or "/stats" in l]
        print(f"run {runs}: exit {done.returncode}: " + " | ".join(lines)[:900], done.stderr[-600:], flush=True)
        if log.exists():
            print(log.read_text(errors="replace")[:20000], flush=True)
            log.unlink()
        bad += done.returncode != 0
    print(f"{runs} runs, {bad} failed", flush=True)
    sys.exit(1 if bad else 0)
