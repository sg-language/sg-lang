# std: a database

`sql`, how a program reaches a database, in SG, Go and Rust, over SQLite (choice 4503), over one connection to PostgreSQL (choice 4505) and over a pool of them (choice 4507), and [two programs](#load-and-report) that use it with the rest of the library (choice 4510). [Servers with a database behind them](../server/sql/README.md) have a trial of their own (choice 4509).
The modules of [text and data](README.md), those of [bytes](bytes.md), those of [the system](system.md), [cryptography and TLS](crypto.md) and [the network](network.md) have pages of their own, and how anything here is measured is in
[How it is measured](../../benchmarks/method.md). The numbers are in [A database against Go and Rust](../../benchmarks/database.md).

## Why SQLite, and why these

- **Most programs keep what they know in a database**, and most of their time goes into asking it. What a language adds to each row and to each command is added a million times a day.
- **SQLite is the plainest way to see it.** There is no network and no server: the database is a library of C inside the program, so whatever two programs differ by is what their language does around it.
- **The tables, the operations and the first sizes are those of a benchmark people know**, [go-sqlite-bench](https://github.com/cvilsmeier/go-sqlite-bench) (commit `81205009`, in the public domain): users, articles and comments, six cases that its author took from programs of his own. The programs are ours,
  the same in each language.
- **Each operation has a second input that we made**, of another shape, which was first run once SG had been mended by the first (choice 4057): rows of every kind instead of four plain columns, texts that differ, bytes too large to be held twice, a writer beside the readers.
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
- **A call of SQLite holds its thread, in every language**, and it never waits in the sense of `async`. In SG a task called without `await` runs on a thread of the pool, which a call that never waits would hold from the other tasks. The program starts each with `Task.run`, which has a thread for it, as Rust's has with `thread::spawn`.
- **Each goes to large bytes without a copy where its library lets it**: `getBytes`, `get_ref`, `sql.RawBytes`. SG's driver and Go's have made a copy by then. The addresses of `large` go into a list and are the program's own, one copy more in SG.
- **The moments that are read are written as SQLite's own functions write them**, `2026-12-20 10:30:00.250`, which is not what any of the three writes. Each writes its own form when it puts them in, and the check holds them to be the same moment. Go has no type for a day, and it writes the text of one; `rusqlite` and Go have none for
  a UUID that SQLite would keep as a text, and their programs write and read that text.
- **`concurrent` reads into lists**, so 8 tasks hold 8,000,000 users at once and the memory is what the lists take. Allocating from many threads at once is a part of what is measured there.
- **Each reading beside the writer sees the file at one moment**, and the programs hold the library to it: a whole number of transactions, never fewer than before. The writer has its own thread and most often ends first.
- **The memory is SQLite's too.** It keeps up to 2 MB of the file for each connection, in every language. Five cases say how much is enough, `within N MB`, and a build that takes more fails the check: four that read rows and keep none, and `held`, which is in the check alone: 40 connections each read 10 MB and stay open, as those of a pool do that nobody asks for a while. A driver that holds on to what it read shows there ([4722](../../design/decisions/2027-01-02.md#the-driver-of-sqlite-lets-go-sooner)). Go takes no part in the one of four runs of 25 MB: its library makes each value anew, and the collector lets several gather.

**Left out:** `Sql.trusted` texts, functions of one's own called from SQL, the search of texts and JSON inside SQLite, all of which are SQLite's own work; the batch, which saves trips to a server and has none to save here; and the [pool](#pool), which has a trial of its own.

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
- **`pgx`, `tokio-postgres` and `sqlx` get each answer as PostgreSQL's own bytes, SG not all of them.** They ask the server what the columns are before a command runs for the first time, in a trip of its own. SG's driver does so for a command that is read row by row, as in `rows` and in [`report`](#load-and-report). For one that is read into a list it learns them from the first answer, which comes as text, and asks for bytes from the second run on a connection. libpq asks for all the columns of an answer in one form, so one with an array in it, as in `wide`, comes as text each time. SG reads a number, a moment or a UUID from its letters there, and the server has to write them, which is against SG, and most of all where there are many columns.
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

**Left out:** the [pool](#pool), which has a trial of its own; servers with a database behind them, which have [a trial](../server/sql/README.md); what a service does when its server goes wrong, which has [a trial](../server/outage/README.md) as well; TLS to the database, which is OpenSSL's work inside libpq; MySQL, for which there is no driver; and libraries that write the SQL themselves.

## pool

`DbSource` of `std.sql`: the connections a program keeps, which its tasks take and give back. The driver, the server and the machine's two halves are those of [`postgres`](#postgres).

**Why it is here.** A server of HTTP answers hundreds of clients at once and may have some twenty connections to its database, since each is a process of PostgreSQL. So nearly every command of a service begins with a connection taken from a pool, and when all are taken with a wait. What is seen here is what that adds to a command, who waits how long, and
what the pool does when more is asked of it than it can give.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `single` | One task: a connection taken, a row by its key, the connection given back | The bare price of the pool, to hold against `one` of `postgres`, which keeps its connection | 100,000 times | 50,000 owners that each change a setting of the session, `lock_timeout`, and **none may find what the one before it set** |
| `thousand` | 1,000 tasks share a few connections | A busy service. The lock of the pool, and how a task that waits is woken | 20 connections, 200,000 rows | 5 connections, 50,000 transactions of three commands: a connection is kept for five trips |
| `burst` | 10,000 tasks ask at the same moment, each keeps its connection for the 5 ms the server sleeps, and none waits longer than a second | What a service meets after it stood still, or when a crowd comes. 20 connections can serve about 4,000 in that second, so more than half must be told no, in time | **How many have one, how long they wait and whether those that asked first go first** | One in ten gives up after 50 ms, as a client that has gone: a place in the line must not be lost with it, nor a connection |
| `rate` | A row at moments fixed beforehand, 1,000 tasks, 20 connections | What a user feels, below what the pool can carry. A pool that is quick when it is full may still be uneven | 40% and 70% of what the slowest build did in `thousand` | 1,000 a second, one in ten a command that takes 100 ms: does a slow one hold up the others? |
| `idle` | As many connections as the pool may have, opened, each asked once and given back | What a service costs that does nothing: the memory of a connection that waits | 100 connections | 100 connections, each having read a text of 10 MB: does it keep the room for it? |

**The builds.** Go has two, `pgxpool`, the pool of `pgx`, and Go's own `database/sql` over `pgx`; Rust has two, each [tuned](../../benchmarks/method.md) as well, `deadpool-postgres` around `tokio-postgres`, and `sqlx`. All count, in every case.

**What is held to be right.** Every build must give the same rows and sums. PostgreSQL counts the connections it was asked for, and a run may not open more than the case names, whatever the tasks do. After `burst` every connection is taken once more and must answer its own question. After the transactions the server sums up the table, as it does in `postgres`.
And each owner that finds a setting of the one before it is counted.

**How `burst` is read.** Every program writes when each task asked, when it had its answer and which it was. `measure.py` makes the numbers of these, the same way for all: how many had a connection, what the middle one of them waited and what 99 of 100 stay within, how many that had asked later went before them, the middle one and 99 of 100 again, and how long it took until all had asked. All of them ask within milliseconds, so a task put aside
between writing down its moment and asking is passed by hundreds, and the 99th of a hundred says more of the scheduler than of the pool; the middle one is passed by none, or by a few, where the pool keeps a line. The time on the clock says little there, since the second is given; the processor and the memory do.

**How `rate` is read.** As in [`http_client`](network.md): a call that is due while its task still waits for the one before counts from when it was due, so that a pool that stops for a moment is not let off the calls it kept from being made. `measure.py` asks for 40% and 70% of what the slowest build did in the check, the same number for all, and the tables say how
many that was. In the second input the slow commands are not among the times, only what they do to the others.

**Whom it favours, and what to know.**

- **SG puts the session back each time a connection is taken again**, before its first command: what one owner set, locked or listens to is gone for the next. It goes in the trip of that command, and the server runs nine more commands for it, so in `single` for each row. `pgxpool`, `database/sql` and `deadpool-postgres` leave a session as it is unless they are told otherwise,
  and are left so in the first inputs, since most programs leave them so. That is against SG, and is what its promise costs.
- **In the second input of `single` all of them make that promise**, with the same commands: `deadpool-postgres` has them ready (`RecyclingMethod::Clean`), and the programs give them to `pgxpool` as its `PrepareConn`, to `database/sql` as `OptionResetSession` and to `sqlx` as `before_acquire`.
- **`sqlx` asks a connection whether it is still there** before it gives it and when it comes back, a trip each. That is its default, and is left. Where it puts the session back the first of these is turned off, as the commands say as much.
- **`database/sql` keeps two idle connections unless it is told more**, which its documentation says to; it is told as many as it may have. It gives a connection that comes back to any of those that wait, drawn, where the others keep a line.
- **The limit on the wait is each library's own way**: `wait` of `DbSourceOptions`, a context of Go around the taking alone, `wait_timeout` of `deadpool`, `acquire_timeout` of `sqlx`. In the other cases it is what each begins with: 15 s in SG, 30 s in `sqlx`, none in the others. SG sets a clock for each wait, and none of the others does where it has no limit.
- **Giving up is a token cancelled in SG, a context that ends in Go, and in Rust the waiting dropped** by Tokio's `timeout`.
- **A task is a goroutine in Go and a task of Tokio in Rust**, on as many threads as the machine gives. A task of SG called without `await` runs beside its caller, on the threads of the pool, so the 10,000 of `burst` ask side by side as well.
- **SG's `commandTimeout`** is set at each command here too, as [above](#postgres); no other has a limit unless it is asked for.

**What was changed, and why.** No benchmark of pools is known widely enough to be taken as it is, so the operations are ours; the table is TechEmpower's, as in `one`.

**What had been seen before.** The first inputs ran on a Mac, on 28 December 2026, to see that all of them end and say the same, `thousand` and `burst` a few times. Of the second ones nothing was seen but their small forms in the check.

**What was found by it.** `DbSource` woke every task that waited each time its pool changed, and `thousand` took 64 seconds on that Mac. Its tasks keep a line since ([choice 4508](../../design/decisions/2026-12-28.md#a-line-for-the-tasks-that-wait)), and it takes 6.5; in `burst` some 3,100 have a connection, as with the others. `deadpool-postgres` takes 2 seconds for `thousand`. A part of the
rest was the trip that put the session back, which SG made for each row and `deadpool-postgres` does not; it goes with the first command since ([choice
4665](../../design/decisions/2027-01-01.md#the-session-is-put-back-in-the-trip-of-the-first-command)).

**Left out:** connections closed for their age or for being idle, which happen once in minutes; a server that goes away under the pool, whose trial is to come; and a pool outside the program, PgBouncer's.

## load and report

Two programs, each whole, as a shop runs them when it is closed: [`load`](load) each night and [`report`](report) at the end of the month.

**Why they are here.** The operations above are measured one at a time, each with a program that does nothing else. A program does a dozen things for each row, and what they cost together may not be what each costs alone: texts that are made and let go, numbers read twice, a row that waits while another is written. So these are what a user of a language would see.

| Program | What it does | First input | Second input, and why |
|---|---|---|---|
| `load` | A file of orders in CSV, eleven columns, read, checked and put into PostgreSQL, 1,000 commands in a trip, each trip a transaction. Files, CSV, UUIDs, moments, decimals, the batch of `std.sql`. A row that does not hold goes into a table of its own with what it was refused for, and so does an order that is there already | 250 MB, 1,382,022 orders, one row in a hundred wrong | 250 MB, one row in ten wrong and half of those an id that was there before, long notes with quotes, commas and ends of lines: what is refused costs more than what is taken, and most of the bytes are in quotes |
| `report` | The customers read, then the sales of a month one after another, **none kept**; what each is worth and the tax on it, rounded to two digits; the sums of each customer as CSV in gzip. Rows, decimals, a map, sorting, compression | 5,000,000 sales of 20,000 customers | The same number of 500,000 customers: the map no longer fits the caches, and the file is as much work as the sales |

**The memory of `load` and of the first input of `report` may not pass 40 MB**, in any build. A program that held its file or its rows would pass every other check, and fail on the first large day.

**What is held to be right.** Python reads the same file, checks each row by code of its own and gives what it takes and what it refuses to PostgreSQL's own `COPY`; the two tables must be the same, row for row, as those a program left. The file that `report` writes is opened, and must be, byte for byte, what PostgreSQL writes as CSV of its own sums over the same sales. In the check `load` also meets
a file it has loaded before, of which every order must be refused, and an empty one; and `report` customers without a sale and a month with none, whose end is the moment of the first.

**The builds.** Go is `pgx`, with `encoding/csv` and `shopspring/decimal`; Rust is `tokio-postgres`, with `csv` and `rust_decimal`. `database/sql` and `sqlx`, which `postgres` has beside them, have no call for commands sent together, and are left out of both. Go has one build more for `report`, with the gzip of `klauspost/compress`, and Rust one for each, with Microsoft's
allocator, which SG's programs have by themselves, and in `report` the port of zlib-ng; and each [tuned](../../benchmarks/method.md). All count.

**Whom they favour, and what to know.**

- **SG has no CSV in its library**, where Go has and Rust takes the crate `csv`: its programs cut and quote the fields themselves, in some 70 lines and 20. That is against SG in the count of lines. The code is as plain as that of `core`.
- **What was said of [`postgres`](#postgres) holds here too**: SG speaks through libpq. Each of the two commands of `report` runs once, and is read row by row, so SG's driver asks the server what its columns are first, as the others do, and all three get the sales as PostgreSQL's own bytes. Rust's `begin` and `commit` are commands beside the others in a trip, where SG and `pgx` send one end for all.
- **The commands are sent, and not `COPY`**, also in Go and Rust. `COPY` cannot say which orders were there already: it ends at the first. A program that uses it needs a table in between and SQL that sorts them out, which is another program; what `COPY` saves is shown in [`batch`](#postgres).
- **Each program does one thing after another**: it does not read the next rows while a trip is on its way, though each language could. Where the time goes stays readable so. The driver of Rust has a task of its own for the connection, which works beside the program.
- **SG reads the file with `await`**: its library does not let an `async` function hold its thread for a file. Go and Rust call the system and wait, as their programs do.
- **Go's decimals have no end to their digits**, as said above, and each sum makes a new one. A program that counted in cents would be quicker in every language, and would not show what a decimal costs.
- **The taxes are rounded away from zero at a tie**, which is what PostgreSQL's `round` and `shopspring`'s `Round` do; SG and `rust_decimal` have it as one of several ways and are told.

**What was changed of the plan.** The file was to have 1 GB. It has 250 MB: that is more than a million orders already, and four times as many would say the same in four times the time.

**What had been seen before.** The first inputs ran on a Mac, on 28 December 2026, to see that all builds end and say the same. Of the second ones nothing was seen but their small forms in the check.

## Running

```sh
python3 trials/measure.py std/sql            # checked, then measured
python3 trials/measure.py std/sql --closing  # the second inputs
python3 trials/measure.py std/sql --check    # only that every build says the same
python3 trials/measure.py std/postgres       # the same three ways; `--check --short` leaves the large inputs out
python3 trials/measure.py std/pool           # as `std/postgres`
python3 trials/measure.py std/load std/report
```

`std/postgres`, `std/pool`, `std/load` and `std/report` need `initdb`, `postgres`, `psql` and libpq of one PostgreSQL, 17 or later: `brew install postgresql@18` on macOS, `postgresql-18` and `libpq-dev` of [PostgreSQL's repository](https://www.postgresql.org/download/) on Linux. The one that `pg_config` names is taken, or the `pg_config` that `SG_PG_CONFIG` names. The container has 18.
Its databases take 3 GB with the second inputs, in memory where Linux has 8 GB free for them, and are deleted when the run ends.

`std/sql` needs a compiler of C, which Go's driver needs too. Its databases lie in `trials/target/sql`, 5 GB of them with the second inputs, and may be deleted. In the container (`--linux`) its Go is left out: that driver is half C, and Go does not build that for another system.
