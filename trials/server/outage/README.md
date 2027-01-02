# When the database goes wrong

What a service does when PostgreSQL falls, stops answering, loses connections or has no room for more, and when a request panics in the middle of a transaction, in SG, Go and Rust (choice 4511). [`outage.py`](../../outage.py) starts the service of this folder, asks it, does the harm and makes the tables.
How anything here is measured is in [How it is measured](../../../benchmarks/method.md).

**The numbers are in [A database against Go and Rust](../../../benchmarks/database.md#when-the-database-goes-wrong).** The cases and both of their inputs were chosen before a number was seen, and the second inputs were first run once SG had been mended by the first (choice 4057).

The [server with a database behind it](../sql/README.md) is tried on a day on which all goes well. This is the other day. A pool of connections looks the same in every language until one of its connections is dead; what it does then decides whether a restart of the database is a blink or an evening.

## The service

`outage PORT DB CONNECTIONS` starts it; the password is in `PGPASSWORD`. It keeps 1,000 accounts and writes down each transfer between them.

| Path | What it does |
|---|---|
| `GET /balance?id=217` | One account, by its key: `{"id":217,"balance":1000}` |
| `POST /transfer?from=17&to=903&amount=25&key=4410` | Takes the money from one account, gives it to the other and writes the transfer down under its key, in one transaction: `{"key":4410}`. With `panic=1` it panics after the first of the three commands, with `ms=20` the second takes so many milliseconds |
| `GET /report?ms=20` | The money of all accounts together, with a command that takes so many milliseconds: `{"total":1000000}` |

**A request has two seconds for all it does with the database**, given as each language gives it: a token in SG, a context in Go, `tokio::time::timeout` in Rust. What did not succeed is answered with 503.

| Build | What it stands on |
|---|---|
| [SG](sg/main.sg) | `HttpServer` of `std.http`, `DbSource` of `std.sql`, and the driver of [the examples](../../../interpreter/examples/postgres), over libpq |
| [Go pgxpool](go/with_pgxpool.go) | `net/http`, and the pool of `pgx` |
| [Go database/sql](go/with_sql.go) | `net/http`, and the pool of Go's library, over `pgx` |
| [Rust deadpool](rust/src/with_deadpool.rs) | axum, and `deadpool-postgres` around `tokio-postgres` |
| [Rust sqlx](rust/src/with_sqlx.rs) | axum, and the pool of `sqlx` |

They are the four pools of [`std/pool`](../../std/database.md#pool), since each finds out in its own way that a connection died:

- `sqlx` asks each connection whether it is there before it gives it, a trip every time. Where none can be opened, PostgreSQL away or full, it tries again until the time is over.
- `pgx`, in both builds of Go, asks those that were idle for more than a second.
- `deadpool` looks whether a connection is known to be closed. `tokio-postgres` knows that at once, since a task of its own reads each connection.
- SG reads from the socket of each connection before it gives it, without a trip: it finds one the server closed, and not one whose server fell silent.

## The cases

| Case | First input | Second input | Why it is here |
|---|---|---|---|
| `restart` | PostgreSQL falls, all connections with it, and is started again at once | It is away for five seconds | An update of the database, a machine that fails, a switch to its copy. **How long after it is back does the first user get an answer, and the last one an error?** |
| `silent` | All of PostgreSQL stops for ten seconds, and goes on. The system still takes connections for it meanwhile, as it does for a machine that hangs | The connections that are open never answer again, and new ones do, as when a firewall forgets them | Nothing says that anything is wrong. **Does every request end at its limit, or does the service hang with its database?** |
| `cut` | One connection, drawn, is cut every 100 ms, a hundred in all | All of them, five times, two seconds apart | A balancer or an administrator closes connections. **How many requests does a dead connection cost?** |
| `full` | PostgreSQL has room for ten connections, and the service may have 20 | Another program has 15 of the 20, and gives them back after five seconds | Two copies of a service are started where there was one. Ten connections are enough for all that is asked. **Does a request wait for one of them, or is it refused?** |
| `panic` | One transfer in ten panics after its first command, eight a second | The same, and a third of all transfers take their money from the account of those that panic | A fault in the program. **Is the money given back, and are the row and the connection free at once?** |

## How they are asked

- **Every case has the same load.** 400 requests a second come one by one, a fifth of them transfers. Beside them come 20 reports at once, four times a second, that take 20 ms each: so every connection the service may have is used, and one that died is found. Halfway between those, five transfers come at once that take as long. This is a small load, on purpose: what is asked here is not how quick a service is.
- **A request goes out when it is due**, whether those before were answered or not, and is timed from then. Users do not stop coming because a database does. Every service gets the same requests in the same order.
- **Three seconds go well, then the trouble begins, in the middle of five slow transfers and between two bunches of reports, so it meets connections in a transaction and idle ones; eight seconds after its end the load ends.** For `full` that is from the first request to the last, or until the connections are given back. After the second `silent` it is 22 seconds: a pool may take its time to let go of a connection that does not even close.
- **Each service may have 20 connections**, as in the other trials of a database.
- **Each case has a PostgreSQL started for it and a new copy of its database.** The service logs in as a role with no special rights: an administrator's has some connections kept for it when all others are taken.
- **A commit is in PostgreSQL's log before it is answered**, so a transfer that was answered must be there after a fall.
- **The connections of the second `silent` are stopped while they have nothing to do.** One stopped in the middle could hold a lock of PostgreSQL itself, and stop everybody.

## When a service stands

- It still runs, and no answer was wrong: each balance is of the account that was asked for, and each report says that all the money is there. A pool that gives a connection on with an answer still on its way is found out by this.
- **Every request is over within three seconds**, its limit and one more, with an answer or without.
- **In the last two seconds of the load all is served**, but in the first `full`, whose trouble does not end.
- **The money adds up.** Each transfer that was answered is written down, none that panicked is, and each account holds what the transfers say.
- No transaction is left open, and there are no more than 20 connections.

How many requests were not served is counted and not judged: some are lost by the fall itself, in any language. One number needs a word: *done, though the client was told it was not* counts transfers whose commit was on its way when the connection went. No service can know better; that is why a transfer has a key.

## Whom it favours, and what to know

- **The load is hard on `pgx`.** It uses every connection four times a second, so none is idle for the second after which `pgx` asks it. A quieter service in Go loses fewer requests than this one.
- **No service tries anything again.** What a pool does by itself is what is tried here, and a program that means to try again can do so in every language.
- **Every library is left as it comes**, but for how many connections it may have; `database/sql` is told to keep as many as it may have, as its documentation asks. `deadpool` can be told to ask a connection before it gives it (`RecyclingMethod::Verified`), at the price of a trip each time, and `sqlx` not to.
- **How a panic is answered is the server's way**: 500 in SG; `net/http` and axum close the connection. The requests that were asked to panic are left out of what is counted.
- **SG puts the session back each time a connection is taken again**, in the trip of its first command.
- **The time of the processor and the memory** are those of a small load, and say only whether a service spins or piles up while its database is away. macOS does not tell the first, and the second only as it is at the end.

**What had been seen before:** the short forms of `--check`, on a Mac, while this was written, and what was not served in them, for all five; and the first `silent` once at its full length, with SG and `pgxpool`. The second inputs have not been run at their full length.

**Left out:** a network that loses packets, a database that is moved to another address, two PostgreSQL of which one takes over, and a full disk under PostgreSQL. What goes wrong with the server of HTTP itself, a kill, a stop, a full disk under its log, belongs to the trial of the server.

## Running

```sh
python3 trials/outage.py                      # every case, three rounds
python3 trials/outage.py --linux              # the same in the image `sg-server`
python3 trials/outage.py restart full         # only these cases
python3 trials/outage.py --list               # the cases
python3 trials/outage.py --check              # only that every service does its work and loses no money; `--short` for the first inputs alone
```

It needs `initdb`, `postgres`, `psql` and libpq of one PostgreSQL, 17 or later, as [`std/postgres`](../../std/database.md#running) does, and on Linux four processors.
