# A server with a database behind it

What a server of HTTP answers in a second when each answer comes from PostgreSQL, how long it lets its clients wait, and what that costs, in SG, Go and Rust (choice 4509). [`web_sql.py`](../../web_sql.py) starts each program of this folder, asks it and makes the tables. How anything here is
measured is in [How it is measured](../../../benchmarks/method.md).

**The numbers are in [A database against Go and Rust](../../../benchmarks/database.md#servers-with-a-database-behind-them).** The cases and both of their inputs were chosen before a number was seen, and the second inputs were first run once SG had been mended by the first (choice 4057).

The [server](../web/README.md), the [connection](../../std/database.md#postgres) and the [pool](../../std/database.md#pool) each have a trial of their own. This is the three together, which is what most services are: a request comes, a connection is taken, a command or twenty go to the database, and the rows leave as JSON.

| Folder | What it stands on | How the server and its pool are made |
|---|---|---|
| [`sg`](sg) | `HttpServer` of `std.http`, `DbSource` of `std.sql`, and the driver of [the examples](../../../interpreter/examples/postgres), over libpq | Ours; one pool |
| [`go`](go) | `net/http` of Go's library and `pgxpool` | `frameworks/go-stdlib` of [HttpArena](https://github.com/http-arena/HttpArena): one pool |
| [`go-fasthttp`](go-fasthttp) | [`fasthttp`](https://github.com/valyala/fasthttp) and `pgxpool` | `frameworks/go-fasthttp`: a server and a listener for each processor, one pool for all |
| [`rust-axum`](rust-axum) | [axum](https://github.com/tokio-rs/axum) and `deadpool-postgres` around `tokio-postgres` | As the entry `axum [postgresql - deadpool]` of [TechEmpower's benchmarks](https://github.com/TechEmpower/FrameworkBenchmarks): one pool for all threads |
| [`rust-actix`](rust-actix) | [actix-web](https://actix.rs) and the same pool | `frameworks/actix` of HttpArena: a worker for each processor, each with a pool of its own that has its share of the connections |

HttpArena is taken at its commit 3ac680cc ([MIT](../web/LICENSE-HttpArena)), TechEmpower's benchmarks at 57d92fbe, the last before they were put away. What each path answers is written here, the same work in each. Both programs in Rust ask through [one file](rows.rs). SG is held to the best of the four, case by case.

## What they answer

`sql PORT DB CONNECTIONS` starts each of them; the password is in `PGPASSWORD`.

| Path | Answer |
|---|---|
| `GET /query` | `{"id":3217,"number":2149}`: a row of `numbers` by its key, which the server draws, or the one `?id=` names; 404 where there is none |
| `GET /queries?count=20` | A list of so many rows, 1 to 500, each drawn and read with a command of its own, on one connection, one after another |
| `GET /updates?count=20` | The same rows with new numbers, which are written back before the answer, in one transaction |
| `GET /page?min=10&max=50&limit=50` | `{"items":[...],"count":50}`: up to 50 rows of `items` whose price lies between the two, nine columns each, one of them a list in a `jsonb` |

`numbers` has 10,000 rows of two numbers, `items` 100,000, and its price has no index: the server of the database reads some six hundred rows to find the fifty.

## The cases

| Case | What is asked | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `query` | One row by its key | The commonest thing a service does. It is TechEmpower's *single database query*, whose numbers people know | The server draws the key | The request names the key, and one in four is not there, as with a link that has gone old. **Each answer is held to its bytes** |
| `queries` | 20 rows, each with a command of its own | A list, and then something for each of its lines: what a program does that asks inside a loop, and what a library that maps rows to objects does unseen. Twenty trips to the database, so what is around a trip counts most. TechEmpower's *multiple queries* | 20 for each request | 1, 5, 10, 15 and 20 in turn, TechEmpower's own counts: short requests between long ones |
| `updates` | 20 rows read, changed and written back | What a basket or a stock does. The rows are written together, in the order of their keys, so that no two requests wait for each other. TechEmpower's *updates* | 20 for each request | 1, 5, 10, 15 and 20 in turn |
| `page` | 50 rows of nine columns, as JSON | The page of a shop, a list in an admin tool. Here reading rows and writing JSON count most, not the trip. HttpArena's *async-db* | 50 items | 5, 10, 20, 35 and 50 in turn, as HttpArena's own requests ask, each answer held to its bytes |

Each of the four is asked in three ways, since a server may do well in one and not in another:

| | What is asked | What it tells | First input | Second input |
|---|---|---|---|---|
| `-50` | As much as the server answers, 50 clients | How much work an answer is, with a few more clients than connections | 50 clients | 200 clients, with the requests of the table above |
| `-1000` | The same, 1,000 clients | What becomes of it when 980 wait for a connection | 1,000 clients | |
| `-rate` | Requests at a steady rate, each answer timed from when its request was due | How long a user waits on an ordinary day, and one in a thousand of them | 40% of what the slowest of the five answers with 50 clients, 100 clients | 70%, 400 clients |

## How they are asked

- **By the tools of [`web`](../web/README.md#how-they-are-asked), and in its way**: `h2load` for the most a server answers, `oha` for a steady rate, [`asks.c`](../load/asks.c) where the answer is held to its bytes. A server is started anew for each case, and has two seconds of the same load before the ten that count; three rounds, in an order drawn anew.
- **Everybody may have 20 connections**, as in the trial of the pool. HttpArena gives 256 and TechEmpower's entries take up to 512; a service of a few processors has some tens, since each is a process of PostgreSQL.
- **PostgreSQL has half of the processors, the server a quarter and what asks it the last quarter.** The server is to be what falls behind first. Where PostgreSQL had no time left (more than nine tenths of its cores), the table says so: the server may do more. On a machine of eight processors that is two for the server, on one of four it is one.
- **What PostgreSQL took for an answer stands in the table too.** A server that makes the database work more leaves less of it for everybody else.
- **The database is made for the run**, by [`postgres.py`](../../postgres.py), which says how, and waits for no disk. `updates` has a copy of its own for each run.
- **PostgreSQL counts how often its tables are read and how many rows are changed, and each case is held to that**: a row for each answer that says so. A server that kept rows in its memory would be found out.
- **What the servers draw cannot be known beforehand**, so `--check` holds it to the rows in the database: every row that was read must be there with that number, and after `updates` the table must hold what was answered and nothing else. No server may have more than its 20 connections at once.

## Whom it favours, and what to know

- **SG puts the session back each time a connection is taken again**, in the trip of its first command; the others leave it as its last owner did ([the pool](../../std/database.md#pool) has more). The database runs nine more commands for it, once for each answer. That is against SG, and is what its promise costs.
- **SG speaks to PostgreSQL through libpq**, a library of C. `pgx` and `tokio-postgres` speak its protocol themselves, in its binary form. SG's driver sends numbers and dates as texts, and has the rows in the binary form from the second run of a command on a connection.
- **The twenty commands of `queries` wait for one another, in every language.** `tokio-postgres` can have them on their way at once over one connection, and TechEmpower's axum does so; `pgx` and `DbSource` can send them as one batch, which TechEmpower does not allow for reading. What sending together saves is seen in `updates`, whose writing does so, and in
  [`batch`](../../std/database.md#postgres).
- **The writing of `updates` is each library's own way to send many commands in one trip**: `executeBatchAsync` in SG, `SendBatch` in `pgx`, and commands that are not waited for one by one, between `begin` and `commit`, in `tokio-postgres`. TechEmpower's Rust writes all rows with one command that has a list of the numbers (`unnest`); a list cannot be given as a value in SG.
- **actix-web gives each worker its own connections.** A command never changes its thread, which is quicker; but a worker whose connections are all taken waits while another has some to spare.
- **The label list of an item is read from its `jsonb` into a list and written again**, in every language, as HttpArena's programs do; passing its text on as it is would be quicker.
- **`net/http` and SG end a command whose client has gone**, axum drops it, and `fasthttp` does not notice.
- **Rust's programs have mimalloc**, as the entries they are made after.
- **Every library is left as it comes** but for how many connections it may have. How long a request may wait for one is 15 seconds in SG and has no limit in the others.

**What was changed, and why.** TechEmpower's column `randomNumber` is `number` here, `queries=` is `count=`, and its header `Server` is not asked for. The rows of `items` are made by PostgreSQL itself, in HttpArena's table with as many of each price, in the place of a file of 8 MB. TechEmpower asks with 16 to 512 clients, HttpArena with 1,024: 50 and 1,000 are those of [`web`](../web/README.md).

**What had been seen before.** One round of `query-rate`, at 200 a second, and of `updates-50`, with SG and `net/http` alone, in a container on a Mac on 28 December 2026, to see that a run ends and makes its tables. Of the other cases nothing was seen but their small forms in the check.

**Left out:** TechEmpower's *fortunes*, a page of HTML whose texts must be made harmless: `std` has nothing for that yet, and a few lines written for this trial would do less than the libraries they were held to. TLS to the database, and SQLite. What becomes of a service whose database goes away has [a trial of its own](../outage/README.md).

## Running

```sh
podman build -t sg-server -f trials/server/Containerfile trials/server   # once
python3 trials/web_sql.py --linux             # measured, in the image
python3 trials/web_sql.py                     # measured, on Linux itself, with four processors or more
python3 trials/web_sql.py --linux query       # only the cases of one operation
python3 trials/web_sql.py --list              # the cases
python3 trials/web_sql.py --check             # only that every server answers what it must, on macOS too; `--short` without the cases
```

It needs `initdb`, `postgres`, `psql` and libpq of one PostgreSQL, 17 or later, as [`std/postgres`](../../std/database.md#running) does, and on Linux the two tools of [`web`](../web/README.md#running), which are built at the first run.
