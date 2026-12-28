"""The server of PostgreSQL that `std/postgres` (choice 4505), `std/pool` (choice 4507), `std/load` and `std/report` (choice 4510), the servers of
`web_sql.py` (choice 4509) and the service of `outage.py` (choice 4511) ask: one of its own, made anew when `measure.py` begins such a trial and gone when it ends. It runs beside the programs and not in them, and is the same for every language; the time of the processor and the
memory measured are the program's alone, and what the server took is shown in a table of its own, on Linux.

A case names the database it asks by a word, which becomes its address:

    {pg/NAME}      the database NAME, made at its first use and only read; NAME says what it holds, see `DATABASES`
    {pg/changed}   a database the program changes: a copy, made anew before each run, of the one its case names, `changes NAME`

It listens at this machine's loopback alone, at a port the system gives, and asks for a password drawn when it is made: the programs
have it from `PGPASSWORD`, as PostgreSQL's own tools do, so that it is on no command line. What it holds lies in `trials/target/postgres`,
or in memory where Linux has room for it there, and none of it waits for a disk.

It takes the server that `pg_config` names, `SG_PG_CONFIG` where that is set, 17 or later: libpq, which SG's driver stands on, comes from
there too. The numbers that are published are taken with 18, and every run says what it had.
"""

import atexit
import os
import re
import secrets
import shutil
import signal
import subprocess
import sys
import time
from pathlib import Path

from peers import free_port

USED_BY = {"std/postgres", "std/pool", "std/load", "std/report"}
OLDEST = 17
CHANGED = "changed"

# A server whose work is what the programs ask of it: nothing waits for a disk, nothing of its own runs in the background, and one
# command is one process. What it answers with is not changed by any of it.
SETTINGS = {
    "listen_addresses": "'127.0.0.1'", "unix_socket_directories": "''", "max_connections": "200", "shared_buffers": "'1GB'",
    "fsync": "off", "synchronous_commit": "off", "full_page_writes": "off", "autovacuum": "off", "jit": "off",
    "max_parallel_workers_per_gather": "0", "wal_level": "minimal", "max_wal_senders": "0", "max_wal_size": "'2GB'", "checkpoint_timeout": "'1h'", "timezone": "'UTC'",
    "lc_messages": "'C'", "log_min_messages": "warning", "password_encryption": "'scram-sha-256'",
}

# What a row that is counted from 1 holds comes from a number that looks drawn, as in `std/sql` (choice 4503); the programs make the same.
DRAWN = "(i - 1) * 2654435761 % 4294967296"
MOMENT = "timestamptz '2023-11-14 22:13:20+00'"
EVENTS = """create table events (id bigint primary key, customer integer not null, amount double precision not null, note text not null,
                                 created timestamptz not null);"""
ACCOUNTS = """create table pgbench_branches (bid integer primary key, bbalance integer not null, filler char(88)) with (fillfactor = 100);
              create table pgbench_tellers (tid integer primary key, bid integer not null, tbalance integer not null, filler char(84)) with (fillfactor = 100);
              create table pgbench_accounts (aid integer primary key, bid integer not null, abalance integer not null, filler char(84)) with (fillfactor = 100);
              create table pgbench_history (tid integer not null, bid integer not null, aid integer not null, delta integer not null,
                                            mtime timestamp not null, filler char(22));
              insert into pgbench_branches select i, 0, null from generate_series(1, {0}) i;
              insert into pgbench_tellers select i, (i - 1) / 10 + 1, 0, null from generate_series(1, {0} * 10) i;
              insert into pgbench_accounts select i, (i - 1) / 100000 + 1, 0, '' from generate_series(1, {0} * 100000) i;"""
NUMBERS = f"""create table numbers (id integer primary key, number integer not null);
              insert into numbers select i, {DRAWN} % 10000 + 1 from generate_series(1::bigint, {{0}}) i;"""
COUNTRIES = ("TR", "DE", "GB", "FR", "PL", "ES", "US", "VN")
ITEM_NAMES = ("Prime Gear", "Nano Gadget", "Alpha Widget", "Swift Switch", "Core Relay", "Flex Module", "Edge Link", "Ultra Driver", "Pro Valve")
ITEM_KINDS = ("home", "books", "office", "toys", "sports", "auto", "electronics", "garden")
ITEM_LABELS = ("heavy-duty", "wireless", "fast", "compact", "eco", "premium", "limited", "new", "popular", "sale")


def drawn_word(number, words):
    """One of `words`, as SQL, by a number that is drawn."""
    return f"(array[{', '.join(repr(word) for word in words)}])[({number}) % {len(words)} + 1]"


PLAIN_BROAD = [("text", "'text ' || {0} || ' of the one row'"), ("whole", "{0}::bigint * 1000003"), ("part", "{0}::double precision / 8")]
LETTERS = "abcdefghij"

DATABASES = {
    # `World` of TechEmpower: 10,000 rows of two numbers.
    "numbers": NUMBERS,
    "events": f"""{EVENTS}
                  insert into events select i, d % 100000, (d % 1000000)::double precision / 100, 'order ' || i || ' of a customer',
                                            {MOMENT} + d * interval '1 millisecond'
                  from (select i, {DRAWN} as d from generate_series(1::bigint, {{0}}) i) as drawn;""",
    # Ten kinds of column, each but the first null in half of the rows.
    "entries": f"""create table entries (id bigint primary key, token uuid, amount numeric(20, 4), day date, at time, created timestamptz, details jsonb,
                                         marks integer[], note text, paid boolean);
                   insert into entries
                   select i, case when d >> 2 & 1 = 0 then md5(i::text)::uuid end, case when d >> 3 & 1 = 0 then (d % 1000000000)::numeric / 10000 end,
                          case when d >> 4 & 1 = 0 then date '2022-01-08' + (d % 3000)::int end,
                          case when d >> 5 & 1 = 0 then time '00:00' + d % 86400000 * interval '1 millisecond' end,
                          case when d >> 6 & 1 = 0 then {MOMENT} + d * interval '1 millisecond' end,
                          case when d >> 7 & 1 = 0 then jsonb_build_object('kind', 'kind ' || d % 10, 'size', d % 1000, 'ready', d % 3 = 0) end,
                          case when d >> 8 & 1 = 0 then array[d % 100, d % 1000, d % 10000]::integer[] end,
                          case when d >> 9 & 1 = 0 then 'Çağrı ' || i || ': ödeme bekliyor, 注文 ' || d % 1000 end,
                          case when d >> 10 & 1 = 0 then d % 3 = 0 end
                   from (select i, {DRAWN} as d from generate_series(1::bigint, {{0}}) i) as drawn;""",
    # What a page of a shop lists, and one row of forty columns, as a table that grew for years has.
    "products": f"""create table products (id bigint primary key, name text not null, category text, price numeric(10, 2) not null, stock integer not null,
                                           weight double precision not null, active boolean not null, created timestamptz not null);
                    insert into products
                    select i, 'Product number ' || i, case when i % 4 <> 0 then 'category ' || i % 7 end, (d % 1000000)::numeric / 100, d % 500,
                           (d % 10000)::double precision / 8, i % 3 <> 0, {MOMENT} + d * interval '1 millisecond'
                    from (select i, {DRAWN} as d from generate_series(1::bigint, {{0}}) i) as drawn;
                    create table broad as select 1::bigint as id, {", ".join(
                        f"{value.format(at + 1)} as {kind}_{letter}" for kind, value in PLAIN_BROAD for at, letter in enumerate(LETTERS))},
                        {", ".join(f"{at % 2 == 0} as flag_{letter}" for at, letter in enumerate(LETTERS[:5]))},
                        {", ".join(f"{MOMENT} + interval '{at + 1} day' as moment_{letter}" for at, letter in enumerate(LETTERS[:4]))};""",
    # What a server of HTTP has behind it: `numbers`, and `items`, the table of HttpArena's `async-db` (commit 3ac680cc), with rows made here.
    # Its price has no index there either, so a page is found by reading from the first row on.
    "service": f"""{NUMBERS}
                   create table items (id integer primary key, name text not null, category text not null, price integer not null, quantity integer not null,
                                       active boolean not null, tags jsonb not null, rating_score integer not null, rating_count integer not null);
                   insert into items
                   select i, {drawn_word("d >> 4", ITEM_NAMES)} || ' ' || i, {drawn_word("d >> 7", ITEM_KINDS)}, (d >> 3) % 500 + 1, (d >> 5) % 1000 + 1, d >> 9 & 1 = 0,
                          (select jsonb_agg({drawn_word("d >> k * 5", ITEM_LABELS)} order by k) from generate_series(1, (d >> 11)::int % 4 + 1) k), (d >> 6) % 50 + 1, (d >> 8) % 500 + 1
                   from (select i, {DRAWN} as d from generate_series(1::bigint, {{1}}) i) as drawn;""",
    # What the service of `outage.py` keeps: so many accounts with 1,000 each, and every transfer between them, by the key its request gave it.
    "bank": """create table accounts (id bigint primary key, balance bigint not null);
               create table ledger (key bigint primary key, source bigint not null, target bigint not null, amount bigint not null);
               insert into accounts select i, 1000 from generate_series(1::bigint, {0}) i;
               grant select, insert, update on accounts, ledger to service;""",
    # Where rows are put in: `events`, and `orders`, whose numbers the server gives.
    "empty": f"""{EVENTS}
                 create table orders (id bigint generated always as identity primary key, customer integer not null, amount double precision not null,
                                      note text not null, created timestamptz not null);""",
    # The four tables of `pgbench`, of so many branches, filled as it fills them; with `events` beside them for the batches of mixed commands.
    "accounts": f"{ACCOUNTS}\n{EVENTS}",
    # COUNT texts of so many letters, kept as they are: a text the server packed would be unpacked for each reading.
    "texts": """create table texts (id bigint primary key, body text not null);
                alter table texts alter column body set storage external;
                insert into texts select i, repeat(chr(96 + i::int % 26 + 1), {1}) from generate_series(1::bigint, {0}) i;""",
    # Where `std/load` puts the orders of a file, and the rows of it that it refuses.
    "intake": """create table orders (id uuid primary key, ordered_at timestamptz not null, customer text not null, email text not null, address text not null,
                                      sku text not null, quantity integer not null, price numeric(12, 2) not null, amount numeric(12, 2) not null,
                                      currency text not null, note text);
                 create table refused (number bigint primary key, id text not null, reason text not null);""",
    # The sales of November 2026 that `std/report` adds up, so many of them, and the customers they are of. One customer in five has a comma in the
    # name, and one a quote. The sales have no index, as a table read whole needs none.
    "ledger": f"""create table customers (id integer primary key, name text not null, country text not null);
                  insert into customers
                  select i, case i % 5 when 0 then 'Yılmaz, Ayşe ' || i when 1 then 'The "Old" Shop ' || i else 'Customer ' || i end, {drawn_word("i", COUNTRIES)}
                  from generate_series(1, {{1}}) i;
                  create table sales (id bigint not null, customer integer not null, quantity integer not null, price numeric(10, 2) not null,
                                      rate numeric(4, 2) not null, sold_at timestamptz not null);
                  insert into sales
                  select i, (d >> 3) % {{1}} + 1, (d >> 5) % 9 + 1, ((d >> 7) % 20000 + 50)::numeric / 100, (array[0, 5.5, 10, 20])[(d >> 9) % 4 + 1],
                         timestamptz '2026-11-01 00:00:00+00' + d % 2592000000 * interval '1 millisecond'
                  from (select i, {DRAWN} as d from generate_series(1::bigint, {{0}}) i) as drawn;""",
    # Orders of 150 lines, about 20 KB each.
    "documents": f"""create table documents (id bigint primary key, body jsonb not null);
                     alter table documents alter column body set storage external;
                     insert into documents
                     select i, jsonb_build_object('number', i, 'customer', jsonb_build_object('name', 'Müşteri ' || i, 'city', 'İstanbul', 'since', 2000 + i % 25),
                                                  'paid', i % 2 = 0, 'lines',
                                                  (select jsonb_agg(jsonb_build_object('sku', 'sku-' || lpad((d % 1000000)::text, 8, '0'), 'title', 'a line of the order, number ' || k,
                                                                                       'quantity', d % 9 + 1, 'price', (d % 100000)::double precision / 8,
                                                                                       'gift', d % 5 = 0, 'note', case when k % 3 = 0 then 'handle "with" care' end)
                                                                    order by k)
                                                   from (select k, (i * 1000 + k) * 2654435761 % 4294967296 as d from generate_series(1, 150) k) as line))
                     from generate_series(1::bigint, {{0}}) i;""",
}

# What a database that was changed holds, whatever the order its rows were put in: of each table how many rows, and the sum of what each
# hashes to. The moment `now()` gave a row of the history is left out.
HELD = ("select count(*), coalesce(sum(hashtextextended(t::text, 0)::numeric), 0) from {} t",
        "select count(*), coalesce(sum(hashtextextended(format('%s %s %s %s', tid, bid, aid, delta), 0)::numeric), 0) from {} t")
# What `pgbench` promises of its tables: the four sums are one.
BALANCED = """select (select sum(abalance) from pgbench_accounts) = (select sum(tbalance) from pgbench_tellers)
                 and (select sum(tbalance) from pgbench_tellers) = (select sum(bbalance) from pgbench_branches)
                 and (select sum(bbalance) from pgbench_branches) = (select coalesce(sum(delta), 0) from pgbench_history)"""


def pg_config(what):
    """What `pg_config` says of the PostgreSQL that is used, `--libdir`; the run ends where there is none."""
    command = os.environ.get("SG_PG_CONFIG") or shutil.which("pg_config") or next(iter(sorted(
        map(str, Path("/usr/lib/postgresql").glob("*/bin/pg_config")), key=lambda path: int(path.split("/")[4]), reverse=True)), None)
    if not command:
        sys.exit(f"this trial asks a server of PostgreSQL {OLDEST} or later, and there is no `pg_config` here: name one in `SG_PG_CONFIG`")
    return subprocess.run([command, what], capture_output=True, text=True, check=True).stdout.strip()


class Postgres:
    """The server, running from the moment it is made until `stop`."""

    def __init__(self, out, cores=None, name="postgres"):
        """NAME is that of its folder, where several run at once. `cores` are those it runs on, and what else runs is then the caller's to place. Without them it has the second half of those there
        are on Linux, and the programs the first."""
        version = int(re.search(r"\d+", pg_config("--version")).group())
        self.bin = Path(pg_config("--bindir"))
        if version < OLDEST or not (self.bin / "initdb").exists():
            sys.exit(f"this trial asks a server of PostgreSQL {OLDEST} or later, and `pg_config` names {version} in {self.bin}")
        self.folder = self.place(out, name)
        shutil.rmtree(self.folder, ignore_errors=True)
        self.folder.mkdir(parents=True, mode=0o700)
        self.password = secrets.token_hex(16)
        word = self.folder / "password"
        word.touch(mode=0o600)
        word.write_text(self.password)
        data = self.folder / "data"
        atexit.register(self.stop)
        self.process, self.made = None, set()
        self.tool("initdb", "-D", data, "-U", "sg", "--pwfile", word, "--auth", "scram-sha-256", "--encoding", "UTF8", "--locale-provider", "builtin",
                  "--builtin-locale", "C.UTF-8", "--locale", "C", "--no-sync", "--no-instructions")
        word.unlink()
        self.port = free_port()
        with open(data / "postgresql.conf", "a") as conf:
            conf.write("".join(f"{name} = {value}\n" for name, value in {**SETTINGS, "port": self.port}.items()))
        os.environ["PGPASSWORD"] = self.password
        # macOS has no such call.
        before = os.sched_getaffinity(0) if hasattr(os, "sched_getaffinity") else None
        both = sorted(before or ())
        half = len(both) // 2
        # The cores to give back when it ends, where it is what took them.
        self.cores = None if cores else before
        # Those of the server, and those of what else runs here.
        self.placed = (cores or both[half:], before if cores else both[:half]) if cores or half else None
        self.log = self.folder / "log"
        self.start()
        self.version = self.ask("postgres", "show server_version")

    def start(self, **settings):
        """Starts the server, with SETTINGS over those it was made with, waits until it takes connections, and says when that was."""
        if self.placed:
            os.sched_setaffinity(0, self.placed[0])
        with open(self.log, "a") as log:
            self.process = subprocess.Popen([self.bin / "postgres", "-D", self.folder / "data", *(w for name, value in settings.items() for w in ("-c", f"{name}={value}"))],
                                            stdout=subprocess.DEVNULL, stderr=log)
        if self.placed:
            os.sched_setaffinity(0, self.placed[1])
        # Its first line is the process, its eighth how far that is: what `pg_ctl` waits for too.
        status, until = self.folder / "data" / "postmaster.pid", time.monotonic() + 30
        while time.monotonic() < until and self.process.poll() is None:
            lines = status.read_text().splitlines() if status.exists() else []
            if len(lines) > 7 and lines[0] == str(self.process.pid) and lines[7].strip() == "ready":
                return time.monotonic()
            time.sleep(0.002)
        sys.exit(f"PostgreSQL does not answer: {self.log.read_text(errors='replace')[-2000:]}")

    def end(self, how=signal.SIGINT):
        """Ends the server, whoever is connected; with `SIGQUIT` at once, as when its machine fails: it finds what it had from its log when it is
        started again."""
        self.process.send_signal(how)
        self.process.wait(30)

    def running(self):
        """The processes of the server, itself first."""
        here = self.process.pid
        if Path(f"/proc/{here}").is_dir():
            return [here, *map(int, Path(f"/proc/{here}/task/{here}/children").read_text().split())]
        return [here, *map(int, subprocess.run(["pgrep", "-P", str(here)], capture_output=True, text=True).stdout.split())]

    @staticmethod
    def place(out, name):
        """Memory where Linux has 8 GB of it for files, or `trials/target`."""
        memory = Path("/dev/shm")
        if memory.is_dir() and shutil.disk_usage(memory).free > 8 << 30:
            return memory / f"sg-{name}-{os.getuid()}"
        return out / name

    def tool(self, name, *words, **more):
        done = subprocess.run([self.bin / name, *map(str, words)], capture_output=True, text=True, env={**os.environ, "LC_ALL": "C"}, **more)
        if done.returncode != 0:
            sys.exit(f"{name}: {done.stderr[-2000:]}")
        return done.stdout.strip()

    def ask(self, database, text):
        """What the server answers to `text`, its rows as lines."""
        return self.tool("psql", "-X", "-q", "-A", "-t", "-v", "ON_ERROR_STOP=1", "-h", "127.0.0.1", "-p", self.port, "-U", "sg", "-d", database, input=text)

    def database(self, name):
        """Makes the database NAME where it is not there yet, `events-1000`, and gives its name at the server."""
        named = name.replace("-", "_")
        if named not in self.made:
            kind, *sizes = name.split("-")
            if kind not in DATABASES:
                sys.exit(f"no database is called {name}")
            self.ask("postgres", f"create database {named}")
            self.ask(named, f"{DATABASES[kind].format(*sizes) if sizes else DATABASES[kind]}\nvacuum (analyze, freeze);")
            # A database that is copied may have no one connected, and a page of it read is one in memory.
            self.ask("postgres", "checkpoint")
            self.made.add(named)
        return named

    def word(self, word):
        """What a word of a case stands for; a word that is none of these is given back as it is."""
        if not word.startswith("{pg/"):
            return word
        name = word[4:-1]
        return self.address(CHANGED if name == CHANGED else self.database(name))

    def address(self, database, role="sg"):
        return f"postgres://{role}@127.0.0.1:{self.port}/{database}?sslmode=disable"

    def renew(self, name, copy=CHANGED):
        """The database COPY, `changed`, made anew, a copy of NAME. PostgreSQL writes all it holds as it copies one, so each run finds an empty log."""
        source = self.database(name)
        self.quiet()
        self.ask("postgres", f"drop database if exists {copy} with (force);\ncreate database {copy} template {source} strategy file_copy;")

    def held(self, database=CHANGED):
        """What a database holds, a line for each of its tables."""
        tables = self.ask(database, "select relname from pg_class where relkind = 'r' and relnamespace = 'public'::regnamespace order by relname").split()
        lines = [f"{table} {self.ask(database, HELD[table == 'pgbench_history'].format(table))}" for table in tables]
        if "pgbench_history" in tables and self.ask(database, BALANCED) != "t":
            lines.append("the money does not add up")
        return "\n".join(lines) + "\n"

    def filled(self, database, kind, files):
        """Makes the database DATABASE with the tables of KIND, and in them the rows of FILES, table -> a file of CSV, where it is not there yet."""
        if database not in self.made:
            self.ask("postgres", f"create database {database}")
            self.ask(database, DATABASES[kind] + "".join(f"\n\\copy {table} from '{file}' (format csv)" for table, file in files.items()))
            self.made.add(database)
        return database

    def sessions(self, address):
        """How many connections the database an address names has been given since it was made; the server counts one when it ends."""
        self.quiet()
        return int(self.ask("postgres", f"select sessions from pg_stat_database where datname = '{address.rpartition('/')[2].partition('?')[0]}'"))

    def touched(self, database, table):
        """How often a table was read, by its key or from its first row on, and how many of its rows were changed, since its database was made.
        A connection may tell of what it did when it ends, so this waits until all to that database have."""
        self.quiet(database)
        read, changed = self.ask(database, f"select coalesce(idx_scan, 0) + seq_scan, n_tup_upd from pg_stat_user_tables where relname = '{table}'").split("|")
        return int(read), int(changed)

    @staticmethod
    def stat(process):
        """The fields of `/proc/PID/stat` after the name; none for a process that has just ended."""
        try:
            return [int(word) for word in Path(f"/proc/{process}/stat").read_text().rpartition(")")[2].split()[1:]]
        except OSError:
            return [0] * 15

    def connected(self, database):
        """How many connections there are to a database now."""
        return int(self.ask("postgres", f"select count(*) from pg_stat_activity where datname = '{database}'"))

    def quiet(self, database=None):
        """Waits until no one is connected, to DATABASE where one is named: a connection's process ends a little after the program that opened it."""
        there = f" and datname = '{database}'" if database else ""
        for _ in range(500):
            if self.ask("postgres", f"select count(*) from pg_stat_activity where backend_type = 'client backend' and pid <> pg_backend_pid(){there}") == "0":
                return
            time.sleep(0.02)
        sys.exit("a connection to PostgreSQL is still open ten seconds after its program ended")

    def spent(self, quiet=True):
        """Seconds of the processor the server and all it started have taken so far, those that have ended among them; None on macOS, where no
        one tells what a process that has ended took. With `quiet` no one is connected any more; without it who is goes on meanwhile."""
        here = self.process.pid
        if not Path(f"/proc/{here}").is_dir():
            return None
        if quiet:
            self.quiet()
        running = Path(f"/proc/{here}/task/{here}/children").read_text().split()
        # Its own and those of what it has waited for, and the ones that still run: each in the program and in the system for it.
        return (sum(self.stat(here)[10:14]) + sum(sum(self.stat(one)[10:12]) for one in running)) / os.sysconf("SC_CLK_TCK")

    def said(self):
        """What the server had to complain of, which is nothing when all went well: a command that was cut or met another is none of it, nor is
        a rollback after a commit the server had ended itself, which `sqlx` sends, nor a program that was ended while its command ran."""
        meant = re.compile(r"canceling statement due to user request|could not serialize access|deadlock detected|does not exist|duplicate key value|the database system is starting up|connection to client lost|there is no transaction in progress|^(?:STATEMENT|DETAIL|HINT|CONTEXT|QUERY):")
        lines = self.log.read_text(errors="replace").splitlines() if self.log.exists() else []
        return "\n".join(line for line in lines if re.search(r"(?:WARNING|ERROR|FATAL|PANIC):", line) and not meant.search(line))

    def stop(self):
        if self.process and self.process.poll() is None:
            try:
                # Not `SIGTERM`, which waits for whoever is connected.
                self.end()
            except subprocess.TimeoutExpired:
                self.process.kill()
                self.process.wait()
        self.process = None
        shutil.rmtree(self.folder, ignore_errors=True)
        os.environ.pop("PGPASSWORD", None)
        if self.cores:
            os.sched_setaffinity(0, self.cores)
