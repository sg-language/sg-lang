"""times_ab.py BEFORE INTO PART : the time of every trial in SG by two compilers, `sg` of this tree and `sg` of the tree BEFORE, whose allocators ask for other pages (4723).
Every program is built by both, and the older one is run a second time under another name (`again`), so that what the machine does by itself is seen. All three run every case the trial is measured with,
by turns in an order drawn anew, ROUNDS times after one to warm up; a case whose middle lies more than 4% off in time or processor is run once more, three times as often, and both are told."""
import concurrent.futures, json, os, random, shutil, statistics as st, subprocess, sys, time
from pathlib import Path
import measure, peers, postgres
before, into, part = Path(sys.argv[1]).resolve() / "interpreter/target/release/sg", Path(sys.argv[2]).resolve(), sys.argv[3]
ROUNDS = int(os.environ.get("ROUNDS", "6")); SQL = ["std/sql", "std/postgres", "std/pool", "std/load", "std/report"]
TOOLS = ["jq", "lox", "hashsum", "wc", "grep", "giftool"]; FILES = ["std/files", "std/process", "std/mirror", "std/runner", "std/backup", "std/upload", "std/import", "std/requests", "std/command_line", "std/environment", "std/path", "std/log"]
NET = ["std/http_client", "std/net", "std/tls", "std/crypto", "std/identity", "std/tunnel", "public/http-server"]; CORE = ["core"]; TASKS = ["tasks", "kv"] + [t for t in measure.TRIALS_CASES if t.startswith("public/") and t not in NET]
named = [*SQL, *TOOLS, *FILES, *NET, *CORE, *TASKS]
PARTS = {"sql": SQL, "tools": TOOLS, "files": FILES, "net": NET, "core": CORE, "tasks": TASKS, "text": [t for t in measure.TRIALS_CASES if t not in named]}
assert sorted(t for p in PARTS.values() for t in p) == sorted(measure.TRIALS_CASES), "a trial is in no part, or in two"
writes = lambda case: any("{out}" in str(word) for word in case[1]); PARTS["out"] = [t for t, told in measure.TRIALS_CASES.items() if any(writes(c) for c in told["measure"])]  # `out`: the cases that write a file, alone
ONLY = [w for w in os.environ.get("ONLY", "").split("|") if w]  # `TRIAL: CASE|..`: these cases alone, ROUNDS times and no more
trials = sorted({w.split(": ")[0] for w in ONLY}) if ONLY else [t for t in (os.environ["TRIALS"].split(",") if os.environ.get("TRIALS") else PARTS[part])]
assert all(any(w == f"{t}: {c[0]}" for t in trials for c in measure.TRIALS_CASES[t]["measure"]) for w in ONLY), "a case of ONLY is in no trial"
os.environ["TZ"] = "Europe/Istanbul"; os.environ["SG_TRIAL_TEXT"] = "/usr/local/bin:/usr/bin:/bin:/opt/sg/bin:/home/ayşe/.local/bin"; os.environb[b"SG_TRIAL_BYTES"] = b"caf\xe9"
for name in ("SG_LOG", "RUST_LOG", "SG_TRIAL_MISSING"): os.environ.pop(name, None)
into.mkdir(parents=True, exist_ok=True); began = time.monotonic(); sgs = {"before": before, "after": measure.SG}
def source_of(trial, which):
    folder, name = measure.TRIALS / trial, Path(trial).name; source = folder / "sg" / f"{name}.sg"
    if not source.exists(): source = folder / "sg"
    return measure.with_modules(folder / "sg", into / f"{name}-{which}-source", measure.SG_MODULES[trial]) if trial in measure.SG_MODULES else source
def built_by(job):
    trial, which = job; to = into / f"{trial.replace('/', '-')}-{which}"
    done = subprocess.run([str(w) for w in (sgs[which], "build", source_of(trial, which), "--release", *measure.library_of(trial)[0], "-o", to)], capture_output=True, text=True, env=dict(os.environ, SG_CACHE=str(into / f"cache-{which}")))
    if done.returncode: sys.exit(f"{trial} by {which}: {done.stdout}{done.stderr}")
    return trial, which, to
measure.make_inputs(); [measure.library_of(t) for t in trials]; measure.once(); [(measure.OUT / t).mkdir(parents=True, exist_ok=True) for t in trials]
made = {}
with concurrent.futures.ThreadPoolExecutor(2) as pool:
    for trial, which, to in pool.map(built_by, [(t, w) for t in trials for w in sgs]): made.setdefault(trial, {})[which] = to
for trial, built in made.items(): built["again"] = into / f"{trial.replace('/', '-')}-again"; shutil.copy2(built["before"], built["again"])
print(f"# built {len(made)} trials in {time.monotonic() - began:.0f} s", flush=True)
def numbers(trial, case, rounds):
    """{what: {build: [..]}} of the rounds."""
    measured = measure.measure(trial, made[trial], [case], rounds, random.randrange(1 << 30))[0]; runs = {w: [r for r in measured["runs"] if r["build"] == w] for w in made[trial]}
    return {k: {w: [f(r) for r in runs[w]] for w in runs} for k, f in (("s", lambda r: r["seconds"]), ("p", lambda r: r["user"] + r["system"]), ("m", lambda r: r["peak"] / 2**20))} if all(runs.values()) else None
def ratio(got, what, which): return st.median(got[what][which]) / max(st.median(got[what]["before"]), 1e-9)
def told(trial, case, got, rounds, mark=""):
    row = {"trial": trial, "case": case, "rounds": rounds, "mark": mark, **{f"{k}_{w}": round(st.median(got[k][w]), 5) for k in got for w in got[k]}, **{f"least_{k}_{w}": round(min(got[k][w]), 5) for k in "sp" for w in got[k]},
           **{f"{k}": round(ratio(got, k, "after"), 4) for k in got}, **{f"{k}0": round(ratio(got, k, "again"), 4) for k in got}}
    print("ROW " + json.dumps(row, ensure_ascii=False), flush=True)
for trial in trials:
    if trial in ("std/net", "std/tls", "public/http-server"): measure.allow_open_files()
    if trial in peers.USED_BY: measure.PEERS.append(peers.Peers(measure.OUT, measure.run, measure.PEER_FILES))
    if trial in postgres.USED_BY: measure.SERVERS.append(postgres.Postgres(measure.OUT))
    since = time.monotonic()
    if any("capacity" in case[3:] for case in measure.TRIALS_CASES[trial]["measure"]): measure.check(trial, made[trial], [c for c in measure.TRIALS_CASES[trial]["measure"] if "capacity" in c[3:]], {})
    for case in measure.TRIALS_CASES[trial]["measure"]:
        if part == "out" and not writes(case) or ONLY and f"{trial}: {case[0]}" not in ONLY: continue
        try: got = numbers(trial, case, ROUNDS)
        except (SystemExit, KeyError) as why: print(f"LEFT {trial}: {case[0]}: {str(why).strip()[:300]}", flush=True); continue
        if not got: print(f"LEFT {trial}: {case[0]}: a build took no part", flush=True); continue
        told(trial, case[0], got, ROUNDS)
        if ONLY: print("EACH " + json.dumps({"trial": trial, "case": case[0], **{k: {w: [round(x, 4) for x in got[k][w]] for w in got[k]} for k in got}}, ensure_ascii=False), flush=True)
        elif "once" not in case[3:] and max(abs(ratio(got, k, "after") - 1) for k in "sp") > 0.04: told(trial, case[0], numbers(trial, case, 3 * ROUNDS), 3 * ROUNDS, "again")
    print(f"# {trial} {time.monotonic() - since:.0f} s", flush=True)
    if measure.PEERS: measure.PEERS.pop().stop()
    if measure.SERVERS: measure.SERVERS.pop().stop()
print(f"# all {time.monotonic() - began:.0f} s", flush=True)
