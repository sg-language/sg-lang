# std: a database

`sql`, how a program reaches a database, in SG, Go and Rust, over SQLite (choice 4503) and over one connection to PostgreSQL (choice 4505). The pool of connections and servers with a database behind them come next, each with a trial of its own.
The modules of [text and data](README.md), those of [bytes](bytes.md), those of [the system](system.md), [cryptography and TLS](crypto.md) and [the network](network.md) have pages of their own, and how anything here is measured is in
[How it is measured](../../benchmarks/method.md).

## Why SQLite, and why these

- **Most programs keep what they know in a database**, and most of their time goes into asking it. What a language adds to each row and to each command is added a million times a day.
- **SQLite is the plainest way to see it.** There is no network and no server: the database is a library of C inside the program, so whatever two programs differ by is what their language does around it.
- **The tables, the operations and the first sizes are those of a benchmark people know**, [go-sqlite-bench](https://github.com/cvilsmeier/go-sqlite-bench) (commit `81205009`, in the public domain): users, articles and comments, six cases that its author took from programs of his own. The programs are ours,
  the same in each language.
- **Each operation has a second input that we made**, of another shape, which is not run while SG is mended (choice 4057): rows of every kind instead of four plain columns, texts that differ, bytes too large to be held twice, a writer beside the readers.
- They are in [`measure.py`](../measure.py), `std/sql`, with their inputs.

**What had been seen before.** On 6 December 2026 a million rows of a text and a number were put into a database in memory and read back, in SG and in C, and [the library](../../benchmarks/library.md#sql) has the numbers. The contract of `std.sql` has changed since. `simple` is of the same shape, so of it
something was known; of Go, of Rust and of the other operations nothing. `run.sh`, `c`, `contract` and `direct` beside the programs are that older stand.

## sql

`DbConnection`, `DbReader` and `DbTransaction` of `std.sql`, over the driver of SQLite in [`interpreter/examples/sql`](../../interpreter/examples/sql/sqlite/sqlite.sg); `database/sql` of Go's library over `mattn/go-sqlite3`, which nearly every Go program with a file of SQLite takes; `rusqlite` in Rust, which has the same place there.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `simple`, in | Rows put in with one command each, in one transaction | A file imported. What one command costs when it is prepared already: its values handed over, one step, made ready again | 1,000,000 users, four columns | 200,000 rows of 12 columns: numbers, texts past ASCII, fractions, a `bool`, 64 bytes, moments, a day, a UUID, half of what may be null is |
| `simple`, out | All of them read | An export, a cache filled when a program starts | The users into a list, 5 times | The 12 columns, each read as its type, 5 times, **no row kept**: the memory may not grow with the rows |
| `real`, in | A transaction for each user, with all that is the user's | What a program with a file does all day: small transactions | 2,000 users with 20 articles of 20 comments each | 5,000 users with 5 articles of 20 comments, in Turkish, Japanese and Russian |
| `real`, out | Each user looked up by its email, joined with its articles and comments | A page of a site: one command, some hundred rows | 100 users, 40,000 comments, 20 times | 1,000 users, 100,000 comments past ASCII, 10 times |
| `complex` | Users, articles and comments put in, and read by one large join | A report. The same user comes back in 2,000 rows | 200 users, 20,000 articles, 400,000 comments, read 5 times into three lists | The same join, each row into one struct with 12 fields, which SG finds by the names of the columns |
| `many` | One command run again and again | A program that mostly reads. What a **command** costs, beside its rows | 10 users 200,000 times, 100 users 20,000 times, 1,000 users 2,000 times: 2,000,000 rows each | One user 1,000,000 times; and 300 texts that differ, in turn, 1,000 times: more than any of the three keeps prepared |
| `large` | Rows that hold much | Documents, pictures. How often the bytes are copied, and **what is held at once** | 10,000 users with an address of 50, 100 and 200 KB, 4 GB each | 100 runs of 10 MB, 4 times, no row kept |
| `concurrent` | Several tasks, each with a connection of its own | A service that stands on one file | 2, 4 and 8 tasks, each reading 1,000,000 users into a list | 8 tasks reading 200,000 users 5 times each, while one more writes 5,000 small transactions |

**What was changed of the benchmark, and why.**

- **No write waits for the disk** (`synchronous` is off; there it is `FULL`). In `real` the wait is nearly all of the time, it is the same for every language and it differs from run to run, so the driver could not be seen behind it.
- **What is over in milliseconds is asked more often**: there `many` reads 10 users 1,000 times, which takes 20 ms, and `real` puts in 100 users.
- **There the rows of a join are told apart by a map for each kind; here by the last one seen**, since they come in order. A map would be measured with the database.
- **There every column is read as one that may be null.** None of these can be, and the columns are read as what they are. The rows of 12 columns have those that may.
- **What is read is made before the run**, by Python's own SQLite, so that putting in and reading are measured apart. What is put in is read back by Python after the check and held to a database it made itself: tables, indexes and every row.

**One SQLite for all three.** Each library can bring an SQLite of its own, of its own version and built in its own way, and then that would be measured. So one is built, from the source that comes with `rusqlite`'s crate, whose checksum is in the [lock file](sql/rust/Cargo.lock), with what SQLite's authors set when nothing is said, and
all three are linked with it: `-L` for SG, the tag `libsqlite3` for Go, no `bundled` for Rust. The first case of the check has each print the version, the source and the options of the SQLite it found, and they must be the same.

**Whom it favours, and what to know.**

- **SG's driver is an example of the repository, and not a package.** `std.sql` holds contracts and no driver, so what is measured is the contract with the driver people would copy. It is not counted among the lines of the program, as the packages of the others are not.
- **A row of SG is read twice.** The driver takes every column into a value of its own, and `get` reads that as the type asked for; `database/sql` does the same. `rusqlite` reads a column when it is asked for it, straight from SQLite.
- **SG holds every text to be UTF-8**, and so does `rusqlite`; Go takes the bytes as they are. A text past ASCII shows what it costs.
- **SG sets its clock at each command and at each row**: a command ends within `commandTimeout`, 30 s unless it is told otherwise. The others have no limit unless one is asked for. That is left as it comes, and is against SG.
- **How a command is kept prepared differs.** SG keeps 256 by their text and finds one by it each time, so its programs prepare nothing. `rusqlite` keeps 16 (`prepare_cached`). `mattn/go-sqlite3` keeps none unless told, and is told to keep 256 here. Where one command runs many times, Go and Rust prepare it once and hold it,
  as their documentation says, so SG alone looks it up each time. The case of 300 texts goes past all three.
- **Go is told to open its connection without SQLite's lock** (`_mutex=no`), as SG's driver and `rusqlite` do by themselves. `database/sql` gives a connection to one goroutine at a time, so nothing is lost by it.
- **How long a connection waits for a file another one writes** is 5 s in all three, what each library begins with (SG's driver since [choice 4504](../../design/decisions/2026-12-27.md#a-connection-of-sqlite-waits-for-a-lock)).
- **A call of SQLite holds its thread, in every language**, and it never waits in the sense of `async`. In SG a task called without `await` runs on its caller until it first waits, so the readers would run one after the other. The program starts each with `Task.run`, which has a thread for it, as Rust's has with `thread::spawn`.
- **Each goes to large bytes without a copy where its library lets it**: `getBytes`, `get_ref`, `sql.RawBytes`. SG's driver and Go's have made a copy by then. The addresses of `large` go into a list and are the program's own, one copy more in SG.
- **The moments that are read are written as SQLite's own functions write them**, `2026-12-20 10:30:00.250`, which is not what any of the three writes. Each writes its own form when it puts them in, and the check holds them to be the same moment. Go has no type for a day, and it writes the text of one; `rusqlite` and Go have none for
  a UUID that SQLite would keep as a text, and their programs write and read that text.
- **`concurrent` reads into lists**, so 8 tasks hold 8,000,000 users at once and the memory is what the lists take. Allocating from many threads at once is a part of what is measured there.
- **Each reading beside the writer sees the file at one moment**, and the programs hold the library to it: a whole number of transactions, never fewer than before. The writer has its own thread and most often ends first.
- **The memory is SQLite's too.** It keeps up to 2 MB of the file for each connection, in every language. Two cases say how much is enough, `within N MB`, and a build that takes more fails the check.

**Left out:** `Sql.trusted` texts, functions of one's own called from SQL, the search of texts and JSON inside SQLite, all of which are SQLite's own work; the batch, which saves trips to a server and has none to save here; and the pool, which has a trial of its own.

## postgres

`DbConnection`, `DbReader` and `DbTransaction` again, now with a server at the other end: the driver of [`interpreter/examples/postgres`](../../interpreter/examples/postgres/postgres/postgres.sg), which stands on libpq, PostgreSQL's own library.

**Why it is here.** Most services ask PostgreSQL, or a database like it. A command is a trip to another process and back, so what is seen is what SQLite cannot show: how a task waits for an answer, how many trips the same work takes, and whether a connection is still good after a command was given up.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `one` | A row by its key, the key drawn | The commonest command there is; the first test of [TechEmpower](https://github.com/TechEmpower/FrameworkBenchmarks) with a database, on its table of 10,000 rows | 100,000 times | 300 texts that differ, in turn, and 600: more than a library keeps prepared (below) |
| `rows` | Rows read one after another, **none kept** | An export. The memory may not grow with the rows | 1,000,000 rows of a number, a smaller one, a fraction, a text and a moment, 10 times | 10 columns: a UUID, a decimal, a day, a time of day, a moment, a `jsonb`, an array, a text past ASCII, a `bool`; half of what may be null is; 3 times |
| `typed` | Rows into structs | What every service does with what it reads | 100 rows of 8 columns into a list, 20,000 times | One row of 40 columns, 100,000 times: a table that grew for years |
| `insert` | A row a command | What a program does that saves what comes in | 100,000 in one transaction | Each in a transaction of its own, the server giving its number (`returning id`) |
| `batch` | Many commands in one trip | An import. The way to a server is what costs most, and a batch takes it once | 1,000,000 rows, 1,000 commands in a trip | 20,000 trips of ten commands of six kinds |
| `transfer` | The transaction of `pgbench`: three updates, a `select`, an `insert`, each waiting for the one before | The measure everyone who runs PostgreSQL knows, on its own tables, ten branches of them. The money must add up in the end | 20,000 of them | 8 tasks, 2,000 each, `serializable`: those that meet are ended by the server and tried again, and what is written waits for its log |
| `large` | Values that hold much | Documents | 10,000 texts of 1 MB | A `jsonb` of 20 KB, an order with 150 lines, read into structs, 50,000 times |
| `limit` | Commands that may take so long and no longer | No service waits for ever | `one` again, each command with five seconds, which none needs | 200 commands that would take 30 s, cut after 20 ms, each followed by a question whose answer must be its own |

**The builds.** Go has two: `pgx` with its own calls, and Go's `database/sql` over `pgx`. Rust has two, and each [tuned](../../benchmarks/method.md): `tokio-postgres`, with `deadpool-postgres` where commands are kept by their text, and `sqlx`. All count. `database/sql` and `sqlx` have no call for commands sent together and take no part in `batch`, and `sqlx` has none that stops a command, so it is not in the second input of `limit`.

**`COPY` is shown beside `batch`, and SG is not held to it.** It is how PostgreSQL itself takes many rows, `pgx` and `tokio-postgres` have calls for it, and `std.sql` has none. The two programs that use it have columns of their own in the tables, so that anyone can see what it saves; they are not in the last table.

**The server** is made for the run by [`trials/postgres.py`](../postgres.py) and gone after it: the PostgreSQL that `pg_config` names, 17 or later, **and 18 for numbers that are published**. It is reached over the loopback, without TLS. It waits for no disk, collects no garbage while it is asked and uses one process for a command, so that two runs differ by the programs alone.
On Linux it has one half of the cores and the program the other, and the time of the processor it took has a table of its own: a program that sends more messages for the same work makes the server work more, which is no time of the program's and still somebody's. macOS does not tell it.

**What the server makes, the programs are held to.** The databases are made by SQL alone. After a program has changed one, the server sums up each table, every row of it, and the sums must be the same for every build; rows that a program puts in must be those the server makes itself; and after `transfer` the four sums of `pgbench` must be one.

**Whom it favours, and what to know.**

- **SG speaks through libpq, a library of C; the other two speak PostgreSQL's protocol in their own language.** Much of SG's time in `rows` is C's.
- **SG gets every value as text, `pgx`, `tokio-postgres` and `sqlx` as PostgreSQL's own bytes.** SG reads a number, a moment or a UUID from its letters, and the server has to write them. That is against SG, and most of all where there are many columns.
- **SG has no array and no type for `jsonb`.** Both come as the text the server writes, with the name of their kind. The program gives the `jsonb` to `Json.decode`, as Go gives it to `encoding/json` and Rust to `serde_json`; an array, `{52,452,8452}`, it splits by hand, where the libraries of the others give a list.
- **How a command is kept prepared differs.** SG keeps 256 by their text, `pgx` 512, `sqlx` 100, `deadpool-postgres` all of them, and `tokio-postgres` by itself none: where one command runs many times Rust prepares it once and holds it, as its documentation says. So 300 texts are too many for SG and `sqlx`, 600 for `pgx` as well, and never for `deadpool`.
- **Rust sends a batch as its documentation says to**, every command begun at once with the transaction around them. Each has an end of its own in the protocol (`Sync`), where SG and `pgx` send one for all. Its connection is a task beside the program's, so on the runtime of several threads, which `#[tokio::main]` makes, a command may go from thread to thread twice.
- **SG alone has a limit without asking for one**: 30 s for each command, with a clock set at each command and at each row. In `limit` the others get one too: a context of Go around each command, Tokio's `timeout`, and in SG one number set on the connection.
- **What happens when a command is cut is each library's own.** SG asks the server to stop it, reads its answer and keeps the connection. `tokio-postgres` leaves the asking to the program. `pgx` closes the connection unless it is told to ask, which it is told here, and then sleeps for 100 ms after each, which is on its clock.
- **Only SG tries a transaction again by itself** (`transactionAsync`: five tries, with a pause drawn before each). The programs of the others have a loop with the same pauses. How often two meet differs from run to run, and so does the time on the clock; the processor and the memory are what is to be read.
- **The texts of `rows` are looked at where they lie**, in all three (`getText`, `DriverBytes`, `&str`); those of `typed` and `large` are the program's own.
- **Go's decimals are those of `shopspring/decimal`**, which has no end to its digits; `rust_decimal` and SG's `decimal` have 96 bits.

**What was changed of the benchmarks, and why.** `pgbench` is a program of C that sends texts; here its transaction is the same and each language prepares the commands. Its tables have ten branches, since with one every transaction waits for the same row. TechEmpower asks through a server of HTTP, which comes later, and here there is none in between.

**What had been seen before.** The first inputs ran once for each build on a Mac, on 28 December 2026, to see that all of them end and say the same, and the clock was in view. Of the second ones nothing was seen but their small forms in the check.

**Left out:** the pool, servers with a database behind them, and what goes wrong with a server, each of which has a trial of its own to come; TLS to the database, which is OpenSSL's work inside libpq; MySQL, for which there is no driver; and libraries that write the SQL themselves.

## Running

```sh
python3 trials/measure.py std/sql            # checked, then measured
python3 trials/measure.py std/sql --closing  # the second inputs
python3 trials/measure.py std/sql --check    # only that every build says the same
python3 trials/measure.py std/postgres       # the same three ways; `--check --short` leaves the large inputs out
```

`std/postgres` needs `initdb`, `postgres`, `psql` and libpq of one PostgreSQL, 17 or later: `brew install postgresql@18` on macOS, `postgresql-18` and `libpq-dev` of [PostgreSQL's repository](https://www.postgresql.org/download/) on Linux. The one that `pg_config` names is taken, or the `pg_config` that `SG_PG_CONFIG` names. The container has 18.
Its databases take 3 GB with the second inputs, in memory where Linux has 8 GB free for them, and are deleted when the run ends.

`std/sql` needs a compiler of C, which Go's driver needs too. Its databases lie in `trials/target/sql`, 5 GB of them with the second inputs, and may be deleted. In the container (`--linux`) its Go is left out: that driver is half C, and Go does not build that for another system.
