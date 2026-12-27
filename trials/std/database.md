# std: a database

`sql`, how a program reaches a database, in SG, Go and Rust, over SQLite (choice 4503). PostgreSQL, the pool of connections and servers with a database behind them come next, each with a trial of its own.
The modules of [text and data](README.md), those of [bytes](bytes.md), those of [the system](system.md), [cryptography and TLS](crypto.md) and [the network](network.md) have pages of their own, and how anything here is measured is in
[How it is measured](../../benchmarks/method.md).

## Why these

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
- **How long a connection waits for a file another one writes** is 5 s in all three. Go's and Rust's libraries begin with that; SG's driver waits for nothing until `pragma busy_timeout` is run, so its program runs it before anything that reads the file.
- **A call of SQLite holds its thread, in every language**, and it never waits in the sense of `async`. In SG a task called without `await` runs on its caller until it first waits, so the readers would run one after the other. The program starts each with `Task.run`, which has a thread for it, as Rust's has with `thread::spawn`.
- **Each goes to large bytes without a copy where its library lets it**: `getBytes`, `get_ref`, `sql.RawBytes`. SG's driver and Go's have made a copy by then. The addresses of `large` go into a list and are the program's own, one copy more in SG.
- **The moments that are read are written as SQLite's own functions write them**, `2026-12-20 10:30:00.250`, which is not what any of the three writes. Each writes its own form when it puts them in, and the check holds them to be the same moment. Go has no type for a day, and it writes the text of one; `rusqlite` and Go have none for
  a UUID that SQLite would keep as a text, and their programs write and read that text.
- **`concurrent` reads into lists**, so 8 tasks hold 8,000,000 users at once and the memory is what the lists take. Allocating from many threads at once is a part of what is measured there.
- **Each reading beside the writer sees the file at one moment**, and the programs hold the library to it: a whole number of transactions, never fewer than before. The writer has its own thread and most often ends first.
- **The memory is SQLite's too.** It keeps up to 2 MB of the file for each connection, in every language. Two cases say how much is enough, `within N MB`, and a build that takes more fails the check.

**Left out:** `Sql.trusted` texts, functions of one's own called from SQL, the search of texts and JSON inside SQLite, all of which are SQLite's own work; the batch, which saves trips to a server and has none to save here; and the pool, which has a trial of its own.

## Running

```sh
python3 trials/measure.py std/sql            # checked, then measured
python3 trials/measure.py std/sql --closing  # the second inputs
python3 trials/measure.py std/sql --check    # only that every build says the same
```

It needs a compiler of C, which Go's driver needs too. The databases lie in `trials/target/sql`, 5 GB of them with the second inputs, and may be deleted. In the container (`--linux`) Go is left out: its driver is half C, and Go does not build that for another system.
