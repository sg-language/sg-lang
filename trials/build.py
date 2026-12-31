#!/usr/bin/env python3
"""What it costs to build a program and to have it answer, in SG, Go and Rust (choice 4560). `build.md` says of
each case why it is there. Run from the repository's root:

    python3 trials/build.py                      every program, every case
    python3 trials/build.py web shop             only these programs
    python3 trials/build.py large                a program of 146,000 lines, which `large.py` writes (choice 4563), for `clean`, `edit`, `dev` and `size`
    python3 trials/build.py --cases clean,edit   only these cases
    python3 trials/build.py --rounds 5           five rounds of each build in place of three
    python3 trials/build.py --quick              one round of everything, to see that it runs
    python3 trials/build.py --every              every program of the trials there is in the three languages, how long each takes to build and how large it is
    python3 trials/build.py --every --part 2/5   the second fifth of them, for a machine of five
    python3 trials/build.py --sg "lto=,,-flto=4" --sg "clang=,CC=clang"
                                                 more builds of SG: NAME=COMPILER[,VARIABLE=VALUE...][,,FLAG...], the compiler of the tree where none is
                                                 named, and the flags of C after the two commas

What the programs need is fetched before anything is timed. The builds are taken in turn, in an order that moves on each round, and the
median is shown. Everything is done in `trials/target/build`, on a copy of each source.
"""
import argparse, contextlib, json, os, pathlib, platform, re, shutil, signal, socket, statistics, subprocess, sys, tempfile, threading, time

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import large, measure  # noqa: E401, E402
ROOT = HERE.parent
OUT = HERE / "target" / "build"
SG = os.environ.get("SG_COMPILER") or str(ROOT / "interpreter" / "target" / "release" / "sg")
LINUX = sys.platform.startswith("linux")
# What Rust calls this machine where a program has musl in it.
MUSL = f"{platform.machine()}-unknown-linux-musl"
CASES = ["clean", "edit", "dev", "run", "size", "start", "cold", "idle", "image"]
# A base for each language as its people take one: a program of Go needs nothing beside it, one of Rust or SG the library of C, unless it was built with musl in it.
IMAGES = {"go": "scratch", "rust": "gcr.io/distroless/cc-debian13", "sg": "gcr.io/distroless/cc-debian13"}


class Build:
    """One program in one language: a copy of its source, the number in it an edit changes, and how it is built."""

    def __init__(self, program, name, language, source, file, number, args=(), compiler=None, variables=(), flags=(), words=()):
        self.program, self.name, self.language, self.args, self.words = program, name, language, list(args), list(words)
        self.folder = OUT / program / re.sub(r"[^a-z0-9]+", "-", name.lower())
        self.source, self.made = self.folder / "source", self.folder / "program"
        self.kept, self.kept_dev = self.folder / "kept", self.folder / "kept-dev"
        shutil.rmtree(self.folder, ignore_errors=True)
        shutil.copytree(source, self.source, ignore=shutil.ignore_patterns("target"))
        self.file, self.edits = self.source / file, 0
        self.text = self.file.read_text()
        if number is not None and len(re.findall(number, self.text)) != 1:
            sys.exit(f"{program}, {name}: {number} is not in {file} once")
        self.number, self.spot = number, None
        self.env = {**os.environ, **dict(v.split("=", 1) for v in variables)}
        self.flags, self.compiler = list(flags), compiler or SG
        if language == "sg":
            self.env["SG_CACHE"] = str(self.kept)
            self.main = self.source if len(list(self.source.rglob("*.sg"))) > 1 else self.file
        elif language == "go":
            self.env |= {"GOCACHE": str(self.kept), "CGO_ENABLED": "0", "GOFLAGS": "-mod=mod" if not (self.source / "go.sum").exists() else ""}

    def edit(self):
        """The number is another one than ever before, so that nothing kept fits."""
        self.edits += 1
        if self.number is None:
            self.file.write_text(f"{self.text[:self.spot]}{self.edits}{self.text[self.spot:]}")
            return
        found = re.search(self.number, self.text)
        start, end = found.span(1)
        self.file.write_text(self.text[:start] + str(int(found[1].replace("_", "")) + self.edits) + self.text[end:])

    def find_text(self):
        """Where an edit writes in a program no number was chosen for: at the end of the first text in it, from `main` on, that can be another one and
        makes the program another one; in one that has no such text, of a number."""
        main = re.search({"sg": r"(?m)^\w.*\bmain\(", "go": r"\bfunc main\(", "rust": r"\bfn main\("}[self.language], self.text).start()
        ends = [[found.end() - quote for found in re.finditer(kind, self.text)] for kind, quote in ((r'"(?:[^"\\\n]|\\.)+"', 1), (r"(?<![\w.])[1-9][0-9]{1,4}(?![\w.])", 0))]
        before = self.take().read_bytes()
        for self.spot in [spot for kind in ends for spot in ([end for end in kind if end > main] + [end for end in kind if end < main])[:24]]:
            self.edit()
            if subprocess.run(self.release(), cwd=self.source, env=self.env, stdin=subprocess.DEVNULL, capture_output=True, check=False).returncode == 0:
                if self.take().read_bytes() != before:
                    return
        sys.exit(f"{self.program}, {self.name}: no text and no number of {self.file.name} can be changed")

    def forget(self):
        for path in (self.kept, self.kept_dev, self.made):
            if path.is_dir():
                shutil.rmtree(path)
            else:
                path.unlink(missing_ok=True)

    def fetch(self):
        if self.language == "go" and (self.source / "go.sum").exists():
            subprocess.run(["go", "mod", "download"], cwd=self.source, env=self.env, check=True)
        elif self.language == "rust":
            subprocess.run(["cargo", "fetch", "--locked", "--quiet"], cwd=self.source, env=self.env, check=True)

    def release(self):
        if self.language == "sg":
            return [self.compiler, "build", str(self.main), "--release", *self.words, "-o", str(self.made), *(["--", *self.flags] if self.flags else [])]
        if self.language == "go":
            return ["go", "build", "-o", str(self.made), "."]
        return ["cargo", "build", "--release", "--quiet", "--offline", "--locked", "--target-dir", str(self.kept), *self.words]

    def dev(self):
        if self.language == "sg":
            return [self.compiler, "build", str(self.main), *self.words, "-o", str(self.folder / "program-dev")]
        if self.language == "go":
            return self.release()
        return ["cargo", "build", "--quiet", "--offline", "--locked", "--target-dir", str(self.kept_dev), *self.words]

    def run(self, args):
        if self.language == "sg":
            return [self.compiler, str(self.main), *args]
        if self.language == "go":
            return ["go", "run", ".", *args]
        return ["cargo", "run", "--quiet", "--offline", "--locked", "--target-dir", str(self.kept_dev), *self.words, "--", *args]

    def take(self):
        """The program where the others have it."""
        if self.language == "rust":
            package = re.search(r'^name = "([^"]+)"', (self.source / "Cargo.toml").read_text(), re.M)[1]
            made = [self.kept / (MUSL if MUSL in self.words else "") / "release" / name for name in (pathlib.Path(self.program).name, package)]
            shutil.copy(next(path for path in made if path.exists()), self.made)
        return self.made


def programs(wanted, more):
    """The programs, from the smallest to the largest: {name: its builds}."""
    found = {}
    sgs = [("SG", None, (), ())] + more
    # A server is what people put in an image alone, so `web` is built with musl in it as well (choice 1934), in Rust too where `rustup target add` gave its library.
    has_musl = LINUX and (shutil.which("musl-gcc") or os.path.exists("/etc/alpine-release"))
    static = [("SG --static", None, (), (), ("--static",))] if has_musl else []
    rust_musl = has_musl and (pathlib.Path(subprocess.run(["rustc", "--print", "sysroot"], capture_output=True, text=True, check=True).stdout.strip()) / "lib" / "rustlib" / MUSL).is_dir()

    def add(program, sg, others, words=()):
        if program not in wanted:
            return
        builds = [(*build, ()) for build in sgs] + (static if program == "web" else [])
        found[program] = [Build(program, name, "sg", sg[0], sg[1], sg[2], sg[3], compiler, variables, flags, [*words, *own]) for name, compiler, variables, flags, own in builds]
        found[program] += [Build(program, *rest) for rest in others]

    nsieve = HERE / "public" / "nsieve"
    add("nsieve", (nsieve / "sg", "nsieve.sg", r"\(nint\)(10000) <<", ["4"]),
        [("Go", "go", nsieve / "go", "main.go", r"nsieve\((10000) <<", ["4"]), ("Rust", "rust", nsieve / "rust", "src/main.rs", r"nsieve\((10000) <<", ["4"])])
    backup = HERE / "std" / "backup"
    make = ["make", str(OUT / "small.bin"), "65536", "{fresh}"]
    add("backup", (backup / "sg", "backup.sg", r"const nint Piece = (65536)", make),
        [("Go", "go", backup / "go", "backup.go", r"piece = (65536)", make), ("Rust", "rust", backup / "rust", "src/main.rs", r"PIECE: usize = (65536)", make)])
    web = HERE / "server" / "web"
    add("web", (web / "sg", "web.sg", r"const int EventMs = (100)", ["{port}"]),
        [("Go net/http", "go", web / "go", "web.go", r"every += (100) \* time", ["{port}"]),
         ("Go fasthttp", "go", web / "go-fasthttp", "web.go", r"every += (100) \* time", ["{port}"]),
         ("Rust hyper", "rust", web / "rust-hyper", "src/main.rs", r"EVERY: Duration = Duration::from_millis\((100)\)", ["{port}"]),
         *([("Rust hyper, musl", "rust", web / "rust-hyper", "src/main.rs", r"EVERY: Duration = Duration::from_millis\((100)\)", ["{port}"], None, (), (), ("--target", MUSL))] if rust_musl else []),
         ("Rust actix-web", "rust", web / "rust-actix", "src/main.rs", r"EVERY: Duration = Duration::from_millis\((100)\)", ["{port}"])])
    if "shop" in wanted:
        shop, words = shop_source()
        add("shop", (shop, "products.sg", r"const long MostPrice = (100000000)", []),
            [("Go", "go", HERE / "shop" / "go", "products.go", r"mostPrice += (100_000_000)", []),
             ("Rust", "rust", HERE / "shop" / "rust", "src/products.rs", r"MOST_PRICE: i64 = (100_000_000)", [])], words)
    if "large" in wanted:
        folder = large.write(OUT / "large-source")
        add("large", (folder / "sg", "part0.sg", r"number > (1002)\)", []),
            [("Go", "go", folder / "go", "part0/part0.go", r"number > (1002) ", []), ("Rust", "rust", folder / "rust", "src/part0.rs", r"number > (1002) ", [])])
    return found


def shop_source():
    """The folder of the shop in SG, with the driver it takes beside it, and the flags `sg build` finds its libraries of C by."""
    shop = measure.with_modules(HERE / "shop" / "sg", OUT / "shop-source", {"postgres": ROOT / "interpreter" / "examples" / "postgres" / "postgres" / "postgres.sg"})
    found = (subprocess.run(["pkg-config", "--variable=libdir", library], capture_output=True, text=True, check=True).stdout.strip() for library in ("libpq", "libsodium"))
    return shop, [word for folder in found for word in ("-L", folder)]


# ---- every program there is in the three languages

# What a machine has built before it builds the program for the first time (`used`): the smallest one, a tool of the command line and a small server.
BEFORE = ["public/nsieve", "std/command_line", "public/http-server"]


def every():
    """The programs of the trials that are written in SG, Go and Rust: the folder of each, as `measure.py` names it. `depot` is a server and a client
    in one folder, and is left out."""
    folders = sorted(folder.parent for folder in HERE.rglob("sg") if folder.is_dir() and "target" not in folder.parts)
    return [str(folder.relative_to(HERE)) for folder in folders if (folder / "go").is_dir() and (folder / "rust" / "src" / "main.rs").is_file()]


def builds_of(trial, more=()):
    """The builds of one of `every`, each as `measure.py` has it with nothing chosen beside its language's own."""
    folder = HERE / trial
    if trial == "shop":
        source, words, variables = *shop_source(), {}
    else:
        words, _, variables = measure.library_of(trial)
        modules = measure.SG_MODULES.get(trial)
        source = measure.with_modules(folder / "sg", OUT / trial / "sg-source", modules) if modules else folder / "sg"
    variables = [f"{name}={value}" for name, value in variables.items()]

    def main_of(source, pattern, main):
        return next(str(file.relative_to(source)) for file in sorted(source.glob(pattern)) if re.search(main, file.read_text(), re.M))
    sg, go = main_of(source, "*.sg", r"^\w.*\bmain\("), main_of(folder / "go", "*.go", r"^func main\(")
    return [*(Build(trial, name, "sg", source, sg, None, (), compiler, set_, flags, words) for name, compiler, set_, flags in [("SG", None, (), ()), *more]),
            Build(trial, "Go", "go", folder / "go", go, None, variables=variables),
            Build(trial, "Rust", "rust", folder / "rust", "src/main.rs", None, variables=variables)]


def lines_of(build):
    """The lines of a program that are its own, without its tests."""
    suffix = {"sg": ".sg", "go": ".go", "rust": ".rs"}[build.language]
    own = (file for file in build.source.rglob(f"*{suffix}") if not {"tests", "postgres", "sqlite"} & set(file.relative_to(build.source).parts) and not file.name.endswith("_test.go"))
    return sum(len(file.read_text(errors="replace").splitlines()) for file in own)


def all_of_them(trials, count, more):
    """How long each of TRIALS takes to build, and how large it is: a line of JSON for each, and the tables of all of them."""
    warm = {}
    for language in ("sg", "go"):
        warm[language] = OUT / "before" / language
        shutil.rmtree(warm[language], ignore_errors=True)
    for trial in BEFORE:
        for build in builds_of(trial)[:2]:
            build.fetch()
            build.env["SG_CACHE" if build.language == "sg" else "GOCACHE"] = str(warm[build.language])
            timed(build.release(), build.source, build.env)
    told = {}
    for trial in trials:
        got = told[trial] = {}
        try:
            builds = builds_of(trial, more)
            for build in builds:
                build.fetch()
            clean = rounds(builds, "clean", count)
            for build in builds:
                build.take()
                got[build.name] = {"lines": lines_of(build), "clean": clean[build.name], "size": sizes(build)}
                build.find_text()
            for how in ("edit", "same"):
                for name, runs in rounds(builds, how, count + 2).items():
                    got[name][how] = runs
            for build in builds:
                if build.language in warm and trial not in BEFORE:
                    build.forget()
                    shutil.copytree(warm[build.language], build.kept)
                    got[build.name]["used"] = [timed(build.release(), build.source, build.env)]
        except (SystemExit, Exception) as failed:  # noqa: BLE001: one that fails says so, and the others are still built
            got["failed"] = str(failed)[-1500:]
        print("RAW", json.dumps({trial: got}), flush=True)
        shutil.rmtree(OUT / trial, ignore_errors=True)
    return told


# ---- what is timed

def memory_below(pid):
    """The memory all the programs below PID hold now, in bytes."""
    parents, held = {}, {}
    page = os.sysconf("SC_PAGE_SIZE")
    for entry in os.scandir("/proc"):
        if entry.name.isdigit():
            with contextlib.suppress(OSError, ValueError, IndexError):
                stat = pathlib.Path(entry.path, "stat").read_text().rsplit(")", 1)[1].split()
                parents[int(entry.name)], held[int(entry.name)] = int(stat[1]), int(stat[21]) * page
    below, total = {pid}, held.get(pid, 0)
    grew = True
    while grew:
        more = {p for p, parent in parents.items() if parent in below and p not in below}
        below |= more
        total += sum(held[p] for p in more)
        grew = bool(more)
    return total


def timed(command, cwd, env, until=None):
    """Seconds, seconds of the processor and the most memory of COMMAND with all it starts; with UNTIL, the seconds
    until that is true, and then it is stopped."""
    with tempfile.TemporaryFile() as said:
        begun = time.perf_counter()
        process = subprocess.Popen(command, cwd=cwd, env=env, stdin=subprocess.DEVNULL, stdout=said, stderr=said, start_new_session=True)
        most, over = [0], threading.Event()

        def watch():
            while LINUX and not over.wait(0.05):
                most[0] = max(most[0], memory_below(process.pid))
        watcher = threading.Thread(target=watch, daemon=True)
        if until is None:
            watcher.start()
            limit = threading.Timer(900, lambda: os.killpg(process.pid, signal.SIGKILL))
            limit.start()
            _, status, used = os.wait4(process.pid, 0)
            seconds = time.perf_counter() - begun
            limit.cancel()
            over.set()
            watcher.join()
            process.returncode = os.waitstatus_to_exitcode(status)
            if process.returncode != 0:
                said.seek(0)
                sys.exit(f"{' '.join(map(str, command))} ended with {process.returncode}:\n{said.read().decode(errors='replace')[-3000:]}")
            return seconds, used.ru_utime + used.ru_stime, most[0]
        try:
            until(process)
            return time.perf_counter() - begun, 0.0, 0
        except TimeoutError:
            said.seek(0)
            sys.exit(f"{' '.join(map(str, command))} did not answer:\n{said.read().decode(errors='replace')[-3000:]}")
        finally:
            with contextlib.suppress(ProcessLookupError):
                os.killpg(process.pid, signal.SIGKILL)
            process.wait()


def answers(port, seconds=300):
    """Waits until `GET /ping` is answered with 200 at PORT."""
    def wait(process):
        limit = time.monotonic() + seconds
        while time.monotonic() < limit:
            with contextlib.suppress(OSError), socket.create_connection(("127.0.0.1", port), timeout=5) as s:
                s.sendall(b"GET /ping HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
                if s.recv(64).startswith(b"HTTP/1.1 200"):
                    return
            if process is not None and process.poll() is not None:
                raise TimeoutError
            time.sleep(0.0002)
        raise TimeoutError
    return wait


PORT = [21_000]


def words(args):
    """The arguments of a run: a port nothing listens at, a folder that is not there yet."""
    PORT[0] += 1
    fresh = OUT / "fresh"
    shutil.rmtree(fresh, ignore_errors=True)
    return [a.replace("{port}", str(PORT[0])).replace("{fresh}", str(fresh)) for a in args], PORT[0]


def once(build, how):
    """One run of a case: its three numbers."""
    if how == "clean":
        build.forget()
        return timed(build.release(), build.source, build.env)
    if how in ("edit", "same"):
        if how == "edit":
            build.edit()
        return timed(build.release(), build.source, build.env)
    if how == "dev":
        build.edit()
        return timed(build.dev(), build.source, build.env)
    if how == "run":
        build.edit()
        args, port = words(build.args)
        return timed(build.run(args), build.source, build.env, answers(port) if "{port}" in build.args else None)
    args, port = words(build.args)
    if how == "cold":
        subprocess.run("sync; echo 3 | sudo -n tee /proc/sys/vm/drop_caches > /dev/null", shell=True, check=True)
    return timed([str(build.made), *args], build.folder, build.env, answers(port))


def rounds(builds, how, count):
    """The case for each build in turn: {name: its runs}."""
    got = {b.name: [] for b in builds}
    for r in range(count):
        for b in builds[r % len(builds):] + builds[:r % len(builds)]:
            got[b.name].append(once(b, how))
    return got


def idle(build):
    """What the program holds a second after its first answer: all of it, and what is its own alone; and its threads."""
    args, port = words(build.args)
    with subprocess.Popen([str(build.made), *args], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL) as process:
        answers(port, 30)(process)
        time.sleep(1)
        held = pathlib.Path(f"/proc/{process.pid}/smaps_rollup").read_text()
        threads = len(list(pathlib.Path(f"/proc/{process.pid}/task").iterdir()))
        process.kill()
    return {what: 1024 * int(re.search(rf"^{what}:\s+(\d+) kB", held, re.M)[1]) for what in ("Rss", "Pss", "Private_Dirty")} | {"threads": threads}


def sizes(build):
    """The bytes of the program as the build leaves it, without the names a debugger reads, and packed as an image keeps it."""
    bare = build.folder / "bare"
    subprocess.run(["strip", "-o", bare, build.made], check=True)
    packed = len(subprocess.run(["gzip", "-6", "-c", build.made], capture_output=True, check=True).stdout)
    return {"built": build.made.stat().st_size, "stripped": bare.stat().st_size, "packed": packed}


def image(build, count):
    """An image with the program alone on the base its people take: its size, and the time from `docker run` to the first answer."""
    folder = build.folder / "image"
    shutil.rmtree(folder, ignore_errors=True)
    folder.mkdir()
    shutil.copy(build.made, folder / "program")
    base = "scratch" if {"--static", MUSL} & set(build.words) else IMAGES[build.language]
    (folder / "Dockerfile").write_text(f"FROM {base}\nCOPY program /program\nUSER 65532:65532\nENTRYPOINT [\"/program\"]\n")
    tag = f"sg-build-{build.program}-{build.folder.name}"
    subprocess.run(["docker", "build", "--quiet", "--tag", tag, folder], check=True, stdout=subprocess.DEVNULL)
    size = int(subprocess.run(["docker", "image", "inspect", "--format", "{{.Size}}", tag], capture_output=True, text=True, check=True).stdout)
    with tempfile.NamedTemporaryFile() as saved:
        subprocess.run(["docker", "save", "--output", saved.name, tag], check=True)
        packed = int(subprocess.run(f"gzip -6 -c {saved.name} | wc -c", shell=True, capture_output=True, text=True, check=True).stdout)
    seconds = []
    for r in range(count + 1):
        args, port = words(build.args)
        named = f"{tag}-{r}"
        begun = time.perf_counter()
        process = subprocess.Popen(["docker", "run", "--rm", "--network", "host", "--name", named, tag, *args], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        answers(port, 60)(process)
        if r:
            seconds.append(time.perf_counter() - begun)
        subprocess.run(["docker", "kill", named], stdout=subprocess.DEVNULL, check=False)
        process.wait()
    return {"size": size, "packed": packed, "seconds": seconds}


# ---- the tables

def mb(value):
    return f"{value / 1e6:.1f}"


def table(title, builds, head, rows):
    print(f"\n### {title}\n\n| | {' | '.join(b.name for b in builds)} |\n|---|{'---:|' * len(builds)}")
    for name, cells in zip(head, rows):
        print(f"| {name} | {' | '.join(cells)} |")
    sys.stdout.flush()


def median(runs, which=0):
    return statistics.median(run[which] for run in runs)


TOLD = {"clean": "Built from nothing", "edit": "Built again after an edit", "dev": "Built again without optimising", "run": "From the edit to the first answer",
        "start": "Started, its files in memory", "cold": "Started, its files on the disk alone"}


def named(parser, asked):
    """Whether programs were named."""
    return asked.programs != parser.get_default("programs")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("programs", nargs="*", default=["nsieve", "backup", "web", "shop"])
    parser.add_argument("--cases", default=",".join(CASES))
    parser.add_argument("--rounds", type=int, default=3)
    parser.add_argument("--quick", action="store_true")
    parser.add_argument("--sg", action="append", default=[])
    parser.add_argument("--only", choices=["sg"], help="without Go and Rust")
    parser.add_argument("--every", action="store_true", help="every program there is in the three languages")
    parser.add_argument("--part", default="1/1", help="of `every`, the first of five parts: 1/5")
    asked = parser.parse_args()
    cases = asked.cases.split(",")
    more = []
    for word in asked.sg:
        name, rest = word.split("=", 1)
        before, _, flags = rest.partition(",,")
        compiler, *variables = before.split(",")
        more.append((name, compiler or None, variables, flags.split(",") if flags else []))
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "small.bin").write_bytes(bytes(range(256)) * 1024)
    if asked.every:
        part, parts = map(int, asked.part.split("/"))
        chosen = [trial for trial in every() if not named(parser, asked) or trial in asked.programs]
        all_of_them(chosen[part - 1::parts], 1 if asked.quick else asked.rounds, more)
        return
    result = {}
    for program, builds in programs(asked.programs, more).items():
        if asked.only:
            builds = [b for b in builds if b.language == "sg"]
        print(f"\n## {program}", flush=True)
        got = result[program] = {}
        for b in builds:
            b.fetch()
        few, many = (1, 1) if asked.quick else (asked.rounds, 20)
        if "clean" in cases:
            got["clean"] = rounds(builds, "clean", few)
        for b in builds:
            if not b.made.exists():
                timed(b.release(), b.source, b.env)
            b.take()
        if "size" in cases:
            got["size"] = {b.name: sizes(b) for b in builds}
        serves = "{port}" in builds[0].args
        if serves and LINUX:
            for how, count in (("start", many), ("cold", max(few, many // 2))):
                if how in cases:
                    got[how] = rounds(builds, how, count)
            if "idle" in cases:
                got["idle"] = {b.name: idle(b) for b in builds}
            if "image" in cases and shutil.which("docker"):
                got["image"] = {b.name: image(b, few * 3) for b in builds}
        if "edit" in cases:
            got["edit"] = rounds(builds, "edit", few + 2 if few > 1 else 1)
        if "dev" in cases or "run" in cases:
            for b in builds:
                timed(b.dev(), b.source, b.env)
        if "dev" in cases:
            got["dev"] = rounds(builds, "dev", few + 2 if few > 1 else 1)
        if "run" in cases and builds[0].args:
            got["run"] = rounds(builds, "run", few + 2 if few > 1 else 1)
        print("RAW", json.dumps({program: got}), flush=True)
        head, rows = [], []
        for how in ("clean", "edit", "dev"):
            if how in got:
                head += [f"{TOLD[how]}, s", "Processor, s", "Memory at most, MB"]
                rows += [[f"{median(got[how][b.name]):.2f}" for b in builds], [f"{median(got[how][b.name], 1):.2f}" for b in builds], [mb(median(got[how][b.name], 2)) for b in builds]]
        if "run" in got:
            head.append(f"{TOLD['run']}, s")
            rows.append([f"{median(got['run'][b.name]):.2f}" for b in builds])
        for how in ("start", "cold"):
            if how in got:
                head += [f"{TOLD[how]}, ms", "The slowest, ms"]
                rows += [[f"{1000 * median(got[how][b.name]):.1f}" for b in builds], [f"{1000 * max(run[0] for run in got[how][b.name]):.1f}" for b in builds]]
        if "idle" in got:
            head += ["At rest, MB", "Its own alone, MB", "Threads"]
            rows += [[mb(got["idle"][b.name]["Rss"]) for b in builds], [mb(got["idle"][b.name]["Private_Dirty"]) for b in builds], [str(got["idle"][b.name]["threads"]) for b in builds]]
        if "size" in got:
            head += ["The program, MB", "Without names, MB", "Packed, MB"]
            rows += [[mb(got["size"][b.name][what]) for b in builds] for what in ("built", "stripped", "packed")]
        if "image" in got:
            head += ["The image, MB", "The image packed, MB", "`docker run` to the first answer, ms"]
            rows += [[mb(got["image"][b.name]["size"]) for b in builds], [mb(got["image"][b.name]["packed"]) for b in builds],
                     [f"{1000 * statistics.median(got['image'][b.name]['seconds']):.0f}" for b in builds]]
        table(program, builds, head, rows)
    (OUT / "result.json").write_text(json.dumps(result))


if __name__ == "__main__":
    main()
