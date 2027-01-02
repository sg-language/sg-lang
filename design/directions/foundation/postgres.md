# A driver of PostgreSQL

*Part 13 of [the foundation](README.md). Written on 8 December 2026 as a driver of PostgreSQL in SG. On 21 December
2026 it was decided otherwise ([choices 3938 to
3946](../../decisions/2026-12-21.md#postgresql-through-libpq-and-a-socket-of-c)): no driver of PostgreSQL is written
in SG for the foundation, and the part is `interpreter/examples/postgres`, a driver of the example over libpq, there
to test the contracts of [`sql.md`](sql.md) against servers of PostgreSQL. [What it is](#the-driver-of-the-example)
comes first; the rest of the page, never gone over, is kept as notes for whoever writes a driver behind the
contracts. Decided before, on 8 December 2026: a password in an address (proposal 3, choice 3123), TLS checked by
default (proposal 4, choice 3124), a UUID and a decimal for `uuid` and `numeric` (proposal 6, choice 3122), and one
connection not shared among tasks ([not taken](#not-taken), choice 3125). The decimal is a number type of the
language, `decimal` (choice 3186), and the two have their pages, [`uuid.md`](uuid.md) and
[`decimal.md`](decimal.md); both are built.*

**On this page:** [The driver of the example](#the-driver-of-the-example) · [What it is for](#what-it-is-for) ·
[Where SG stands](#where-sg-stands) · [How others do it](#how-others-do-it) · [The protocol](#the-protocol) ·
[Reaching the server](#reaching-the-server) · [Signing in](#signing-in) · [Values](#values) ·
[Commands](#commands) · [What only PostgreSQL has](#what-only-postgresql-has) · [Errors](#errors) ·
[Not taken](#not-taken) · [What the language gains](#what-the-language-gains) ·
[What it costs](#what-it-costs-and-how-it-is-measured) · [The slices](#the-slices)

## The driver of the example

`interpreter/examples/postgres` is a module, `postgres`, with `PostgresDriver`, a program that uses it, and its
tests; no package. It asks for libpq 17 or later, whose cancel does not block and whose rows come in parts, and
takes libpq's own address, `postgres://ada@db:5432/shop`, which libpq reads (3940). libpq keeps its socket and says
which way it waits; the driver waits on it with
[`SystemSocket.waitAsync`](../../../website/docs/library/network.md#systemsocket) (3939), so no call holds a thread
while the server works.

- **Commands.** One with values goes as one statement and its values apart, each with the kind of its `DbValue`; one
  without may hold several, a result each. The rows come in parts of 1,000. The server runs a command before it
  says whether it gives rows: `executeAsync` lets go of the rows of one that gives them and counts them, and a
  reader of one that gives none has none (3945), as pgx and Npgsql do.
- **Batches.** A batch goes in libpq's pipeline mode (3966): each command one statement with its values apart, its
  rows in parts, and one sync after the last, so that out of a transaction the server runs it in one of its own,
  all or none, and an error of its commit is the batch's. A `COPY`, which libpq takes in no pipeline, is refused
  before any command goes. A kind to be named is asked once the rest of the batch is read, and the connection
  leaves pipeline mode at the sync.
- **Statements prepared.** A command with values, a `select` without any ([4682](../../decisions/2027-01-01.md#a-select-without-values-is-kept-prepared)),
  and each of a batch, goes in pipeline mode by a statement the connection keeps (3968): prepared before it in the
  same trip the first time, and for a reader in the trip before, under a name of the driver's, by its text and the
  kinds of its values, and run by its name after. A connection keeps `statements` of them, 256 unless the driver is
  made with another number, `0` for none (3970), and closes the one used least long ago at the start of the next
  pipeline. The error of a statement the server refuses is its command's; one the server says changed or is gone is
  prepared again, and out of a transaction its command sent again, once (3972), but not for an error of its own of
  the same code (4690). Any other command without values goes as it is, a text that may hold several statements,
  and so does a `select` with a `;` before its end, which may be two.
- **The form of the rows.** The first rows of a statement kept come as texts, and say the kinds of its columns.
  Where the driver reads each of them from PostgreSQL's own bytes to the value it reads from its text, the rows
  come as bytes from the second run on ([4681](../../decisions/2027-01-01.md#rows-of-postgresql-come-as-its-own-bytes)):
  the server writes no number and no moment out, and the driver reads none back, but for a `numeric` of more digits
  than a `long` holds ([4693](../../decisions/2027-01-01.md#a-numeric-is-a-decimal-with-no-text-between)). libpq
  asks for all the columns of an answer in one form, so a `float4`, a `"char"` or a kind of `Other` among them, but
  for JSON ([4686](../../decisions/2027-01-01.md#json-of-postgresql-comes-as-its-own-bytes-too)), keeps it in texts.
  The statement of a reader, whose rows may be millions in one run, is prepared and asked what its columns are in a
  trip of its own before it first runs on a connection, and its rows come as bytes from the start
  ([4690](../../decisions/2027-01-01.md#the-rows-of-a-reader-come-as-bytes-from-the-start)).
- **Values.** `int2`, `int4` and `int8` are an `Integer`, `float4` and `float8` a `Real`, `numeric` a `Decimal`,
  `bool`, the texts, `bytea` bytes, `timestamptz` a moment, `timestamp` a moment in UTC, `date`, `time` and `uuid`
  their own; an infinity, a moment BC or a `numeric` a `decimal` does not hold is `OutOfRange` (3940). Every other
  kind is `DbValue.Other` with the name the server gives it, `inet`, `jsonb`, `integer[]` or an enum of the
  program. The driver has the names of the server's own kinds
  ([4680](../../decisions/2027-01-01.md#the-driver-of-postgresql-has-the-names-of-the-servers-own-kinds)). The name
  of any other, an enum of the program or a kind of an extension, it asks for once on each connection: before the
  command of a reader runs (4690), and otherwise once the first command a connection meets one in is read to its
  end, all its rows in memory, since nothing can be asked while it runs (3946). A value of `Other` goes as the kind
  its name is, asked once for each connection as well and kept from one owner of it to the next, so a program that
  changes `search_path` names the schema too.
- **The session.** The connection's text is UTF-8, its moments are written in ISO, and its zone is UTC, set as it
  opens when the server says otherwise (3944): so a moment written into a `timestamp` keeps its time in UTC, and the
  server's casts between its two kinds of moment agree with how the driver reads them.
- **Errors.** The SQLSTATE is the code of the `DbFailure`, with the rule, the table and the column the server names;
  `23...` is `Constraint`, `40001` and `40P01` are `Conflict`, a broken connection is `Lost`. A `COMMIT` the
  server answers with `ROLLBACK` is an error (3940). A `COPY` with the program is refused, and the connection goes
  on; a notice of the server is let go of.
- **Cancelling.** A wait a token cancels asks the server to stop the command, on a connection of its own as the
  protocol has it, and waits only until the request has gone; the command's answer is read before the next command
  (3940). A server that does not take the request in half a second hangs, and the connection is let go of
  ([4515](../../decisions/2026-12-28.md#a-server-that-hangs)); so is one that says nothing for half a second while
  that answer is waited for ([4708](../../decisions/2027-01-02.md#the-driver-of-postgresql-lets-go-sooner)). A
  command still on its way goes whole to a server that goes on taking it; one that takes nothing of it for half a
  second once the token is cancelled is asked to stop, and the connection is let go of
  ([4720](../../decisions/2027-01-02.md#a-command-half-sent-has-a-limit-too)).
- **What it keeps.** The values of a row are written over those of the row before it, and let go of when the rows of
  their result have ended ([4707](../../decisions/2027-01-02.md#the-driver-of-postgresql-lets-go-sooner)): a connection
  that waits in its pool holds libpq's buffer, as large as the largest row it read, and no row.
- **A connection lost.** What waits for an answer ends with `Lost`, a rollback too
  ([4512](../../decisions/2026-12-28.md#a-connection-to-postgresql-that-is-lost)), and a source looks at the socket
  of an idle connection before it gives it again (4513).

Its tests (3941) run against a server whose address is in `SG_TEST_POSTGRES`: every kind of value there and back
and at its limits, `Other`, rows into a struct, rows in parts, the codes of the errors, transactions with inner
ones and one an error ended, the levels of isolation, `transactionAsync` tried again on a real `40001` and `40P01`,
a cancel of a command that sleeps, batches in pipeline mode, a connection cut in a transaction and one cut while it
is idle, a server that hangs, one that takes a part of a command and no more, and a connection that falls silent
while its command is stopped. The Linux workflow runs them against PostgreSQL 15 and 19 in containers, interpreted
and compiled (3942); on macOS they are run by hand:
`SG_TEST_POSTGRES=postgres:///postgres sg test -L <the folder of libpq> examples/postgres`.

## What it is for

PostgreSQL is the database most servers are written against, and the cases of TechEmpower that measure a framework
with a database run on it. A server's time with a database is mostly trips: a driver that sends commands without
waiting for each answer, prepares what it runs often, reads values without turning them into text and back, and
cancels what the client no longer waits for, saves more than any speed of its own code.

The aim: a driver in SG, as Npgsql is in C# and pgx in Go, with no C library under it; TLS checked by default; a
password never written out, even inside an address; every message from the server read within a bound; and the speed
of the fastest driver of the rivals.

## Where SG stands

- No driver of PostgreSQL in SG; [the driver of the example](#the-driver-of-the-example) is over libpq. The
  contracts of [`sql.md`](sql.md) are written for one: async sides, `SqlText` whose values become parameters,
  cancellation, transactions, `DbFailure` with SQLSTATE, a pool, batches, and statements a driver prepares by
  itself.
- `std` has `DateTime`, `Date`, `TimeOfDay` and [`Uuid`](uuid.md), and the language has [`decimal`](decimal.md), for
  PostgreSQL's `timestamptz`, `date`, `time`, `uuid` and `numeric` ([choices
  3122](../../decisions/2026-12-08.md#uuid-decimal-and-reaching-postgresql) and
  [3186](../../decisions/2026-12-09.md#a-decimal-number-of-the-language)).

## How others do it

| | Written in | Values | Prepared | Several commands in one trip | TLS by default |
|---|---|---|---|---|---|
| Npgsql (.NET) | C# | Binary | By itself, for the texts run often | `NpgsqlBatch` | Prefer |
| pgx (Go) | Go | Binary | A cache of statements for each connection | `SendBatch` | Prefer |
| tokio-postgres (Rust) | Rust | Binary | When asked | Every command sent without waiting | When given a library of TLS |
| libpq (C) | C | Text unless asked | When asked | Pipeline mode, since PostgreSQL 14 | Prefer |

"Prefer" is libpq's `sslmode=prefer`, which the others follow: TLS when the server offers it, plain text when it
does not, and a certificate not checked. SG takes the binary values and the preparation of Npgsql and pgx,
tokio-postgres's commands sent without waiting, and not their default of TLS.

## The protocol

1. **The protocol of PostgreSQL in SG,** version 3.2 where the server speaks it (PostgreSQL 18, whose key for
   cancelling is longer) and 3.0 before it. Every command goes by the extended protocol (parse, bind, execute,
   sync): a text is one statement, as [choice 2960](../../decisions/2026-12-06.md#a-database-behind-three-interfaces)
   holds every driver to, and its values never pass through its text.

2. **Every message is read within a bound.** Its length is checked before it is read: a message other than a row
   up to 1 MB, a row up to the limit of the connection (64 MB by default); a value over 1 MB is read as a stream
   when the program asks for one (`getStream(i)`) and never held whole. A length past a bound ends the connection
   with `DbError.Lost`, as a server that breaks the protocol does.

## Reaching the server

3. **An address holds no password, unless it is a `Secret`.** *Decided before the part started ([choice
   3123](../../decisions/2026-12-08.md#uuid-decimal-and-reaching-postgresql)).*

   ```json
   "database": {
     "address": "postgres://shop@db.internal:5432/shop?application_name=shop",
     "password": "...",               // a Secret of part 6, or SHOP__DATABASE__PASSWORD_FILE
     "tls": "verify"
   }
   ```

   An address with a password in it is an error when it is read, so an address can be written in a log, as the
   settings of [part 6](http-framework.md#settings) are. Hosts hand a database's address over with its password in
   it, Heroku, Render, Railway and Supabase among them, most often as `DATABASE_URL`: such an address is read into a
   `Secret` of [part 6](http-framework.md#settings), which may hold the password, and it is written as `***`, whole,
   wherever it is written. A socket of the machine is `postgres:///shop?host=/run/postgresql`. Several hosts may be
   named, and `target=primary` takes the first that answers and accepts writes, for a database that fails over.

4. **TLS is checked unless the program says otherwise.** *Decided before the part started ([choice
   3124](../../decisions/2026-12-08.md#uuid-decimal-and-reaching-postgresql)).* `verify` by default: TLS, the
   certificate checked as [`tls.md`](tls.md#checking-the-other-side) checks it, with the roots of the system or the
   program's (`roots = "ca.pem"`). A socket of the machine and the loopback (`localhost`, `127.0.0.1`, `::1`) are
   `none` by default, since nothing stands between the two ends there, and the image of PostgreSQL for Docker speaks
   no TLS until it is given a certificate. Elsewhere `none` is written by a program that means it, for a network of
   its own; there is no `prefer`, which turns to plain text when someone between the two drops the offer of TLS.
   `direct` begins TLS at the first byte, with ALPN `postgresql` (PostgreSQL 17), and saves a trip.

## Signing in

5. **SCRAM-SHA-256, and its channel binding over TLS:** with TLS, the driver binds the sign-in to the server's
   certificate (`SCRAM-SHA-256-PLUS`, `tls-server-end-point`) whenever the server offers it, so that a server in the
   middle cannot pass a sign-in on. A server that asks for a password in clear is answered only over TLS; MD5,
   which PostgreSQL 18 deprecates, is refused unless the settings name it. A certificate of the client
   ([`tls.md`](tls.md#a-servers-certificates)) signs in where the server asks for one.

## Values

6. **Binary both ways,** for the types of `std`:

   | PostgreSQL | SG |
   |---|---|
   | `int2`, `int4`, `int8` | `short`, `int`, `long` |
   | `float4`, `float8` | `float`, `double` |
   | `bool` | `bool` |
   | `text`, `varchar`, `char(n)`, `name` | `string`, lent from the row |
   | `bytea` | bytes, lent from the row |
   | `timestamptz` | `DateTime`, in UTC |
   | `date` | [`Date`](date-and-time-of-day.md), a type of `std` (choice 3889) |
   | `time` | [`TimeOfDay`](date-and-time-of-day.md), a type of `std` (choice 3889); `24:00:00` is `OutOfRange` |
   | `timestamp`, `interval` | Their own types of the driver, since neither is an instant |
   | `json`, `jsonb` | A text, or a struct read by [`json.md`](json.md) |
   | An array of any of these | `List<T>` |
   | An `enum` of PostgreSQL | An `enum` of the program, by the names of its values |
   | `uuid` | [`Uuid`](uuid.md) of `std`, its 16 bytes |
   | `numeric` | [`decimal`](decimal.md); a value past what a `decimal` holds is an error when it is read, never rounded |

   `Uuid` and `decimal` come before the slice of values, each with a page of its own ([choice
   3122](../../decisions/2026-12-08.md#uuid-decimal-and-reaching-postgresql)), `decimal` as a number type of the
   language ([choice 3186](../../decisions/2026-12-09.md#a-decimal-number-of-the-language)): a `numeric` read into
   it keeps every digit, and its zeros past the 28th after the point are left out ([`decimal.md`, proposal
   10](decimal.md#read-from-outside)). A column read as a type it is not is an error ([`sql.md`, proposal
   11](sql.md#reading-rows)), never a value turned; a `numeric` read as a `double` is asked for by name
   (`getDoubleOf(i)`), since it loses digits.

## Commands

7. **Prepared by itself:** a text run on a connection is prepared under a name of the driver's, kept up to 256 for
   each connection and the least used closed past that ([`sql.md`, proposal 8](sql.md#commands)). With PgBouncer
   in front, which keeps prepared statements since its version 1.21, it works; `prepare = false` turns it off for
   a proxy that does not. *Built in the driver of the example ([choices 3968 to
   3972](../../decisions/2026-12-21.md#statements-prepared-by-the-driver)): a command with values, a `select`
   without any ([4682](../../decisions/2027-01-01.md#a-select-without-values-is-kept-prepared)), and each of a
   batch, is prepared in the trip of its first run, in libpq's pipeline mode, by its text and the kinds of its
   values; the driver is made with `statements = 0` in place of `prepare = false`, which libpq would refuse in
   the address. One the server says changed with its table (`0A000`) or is gone (`26000`) is prepared again, and
   out of a transaction its command sent again, once.*

8. **Commands sent without waiting:** a batch ([`sql.md`, proposal 10](sql.md#commands)) is written in one go and
   its answers read in order, and a command sent while the one before it is read waits for no trip. A connection's
   commands come from the one task that holds it. *The batch is built in the driver of the example ([choices 3963
   to 3967](../../decisions/2026-12-21.md#batches-of-a-database)), in libpq's pipeline mode with one sync.*

9. **Cancelling:** when a command's token or time ends, the driver opens a second connection and sends the key the
   server gave at the start, over TLS when the first was; the command then ends with `Cancelled` or `Timeout`
   ([`sql.md`, proposal 9](sql.md#commands)).

10. **A connection given back** ([`sql.md`, proposal 4](sql.md#a-source-with-a-pool)) is rolled back if it is in a
    transaction, which the server says after every command; its prepared statements stay, since they are the
    driver's. A setting of the session a program changed with `set` stays with it too: `set local`, inside a
    transaction, is what a program writes, and the page of the driver says so. *Added when transactions were built
    ([choices 3931 to 3937](../../decisions/2026-12-21.md#transactions-of-a-database)):* its `beginAsync` writes
    `begin isolation level ...`, `read only` and, when the options gain it, `deferrable`; a `commit` the server
    answers with the tag `ROLLBACK`, of a transaction a failed command left aborted, is an error of `commitAsync`,
    as pgx gives `ErrTxCommitRollback`, never an `Ok` that kept nothing. *Changed when the pool was built ([choice
    3958](../../decisions/2026-12-21.md#a-pool-of-a-database-and-the-time-of-a-command)):* a setting changed with
    `set` does not stay. `std` gives a connection back only with no transaction, and the driver's `resetAsync`, before
    the first command of one taken again, lets go of the cursors, the role, the settings, what it listens to, the
    locks, the temporary tables and the sequences of the session, as `discard all` does but for its statements
    prepared, which stay ([choice 3971](../../decisions/2026-12-21.md#statements-prepared-by-the-driver)), and sends
    again what it set as it opened, UTF-8, ISO and UTC where the server's differ (3944): `set
    role` of one request must not reach the next. It goes in the trip of that first command, a transaction of its
    own before it in the pipeline, by statements prepared once ([choice
    4665](../../decisions/2027-01-01.md#the-session-is-put-back-in-the-trip-of-the-first-command)). `isValid()` is `false` once libpq says the connection is bad,
    after a look at its socket, without a trip
    ([choice 4513](../../decisions/2026-12-28.md#a-connection-to-postgresql-that-is-lost)), and `isAtRest()` is `true` once the whole answer of the last command was read and the server says that no
    transaction is open ([choice 4024](../../decisions/2026-12-22.md#what-a-connection-leaves-in-its-pool)).

## What only PostgreSQL has

11. **`COPY`, in and out,** binary: `conn.copyInAsync<T>("orders", rows)` writes structs as rows by the names
    of their fields, and `copyOutAsync` reads them, the fastest way to move many rows in or out.

12. **`LISTEN` and `NOTIFY`:** `db.listenAsync("orders")` gives a stream of notifications on a connection of its
    own, outside the pool, opened again when it breaks.

## Errors

13. **The server's error is a `DbFailure`** ([`sql.md`, proposal 16](sql.md#errors)): its SQLSTATE, message, the
    constraint, table and column it names, and whether trying again may work (`40001`, `40P01`). Its *detail*
    often holds the values of a row (`Key (email)=(...) already exists`): it is kept for the program that asks,
    and never written into a log or a problem of [part 6](http-framework.md#errors). A notice of the server is
    written to the log at the level of debug.

## Not taken

- **libpq under the driver:** a library of C, its text values, and a connection it blocks on.
- **`sslmode=prefer`,** and a password in an address written as plain text.
- **The simple query protocol** for a command: it takes several statements in one text.
- **Sharing one connection among tasks** (Npgsql's multiplexing): commands without waiting and a pool give most of
  it, and its order of commands is hard to reason about. *Decided before the part started ([choice
  3125](../../decisions/2026-12-08.md#uuid-decimal-and-reaching-postgresql)).* ASP.NET Core's entries of TechEmpower
  turn it on (`Multiplexing=true`); if the last measurement loses to them for it, it is looked at again.
- **Composite types and ranges:** wait for a program that asks.
- **Logical replication:** a library of its own.

## What the language gains

`decimal`, a number type for `numeric` and for money, held as C#'s `decimal` is, 128 bits that hold 28 or 29 digits,
with [a page of its own](decimal.md) ([choice
3186](../../decisions/2026-12-09.md#a-decimal-number-of-the-language)). `std` gains `Uuid`, 16 bytes made by the
versions 4 and 7 of RFC 9562, which many APIs pass, also with [a page of its own](uuid.md). Both come before the
slice of values ([choice 3122](../../decisions/2026-12-08.md#uuid-decimal-and-reaching-postgresql)).

## What it costs, and how it is measured

- **A query of one row on a connection that is open:** the time and what is allocated, against Npgsql, pgx and
  tokio-postgres, on the same server and machine.
- **Twenty queries,** waited for one by one and sent without waiting; **a million rows** in by `COPY` and by a
  batch of inserts.
- **At the end,** in [`benchmarks.md`](benchmarks.md): the cases of TechEmpower with a database
  (one query, twenty, updates, fortunes), the server of part 5 and a driver against ASP.NET Core with Npgsql, Go
  with pgx, and Rust with tokio-postgres; with the driver of the example, SG is measured over libpq, as the
  fastest entries in C are (3938).

## The slices

*Not taken (3938): the slices of a driver in SG, kept as notes.*

1. **Connecting:** the protocol, TLS, SCRAM with channel binding, the extended protocol, the bounds of messages.
2. **Values:** binary for the types of proposal 6, arrays, enums, JSON, after `Uuid` and `decimal` are built.
3. **Speed:** preparation by itself, batches and commands without waiting, cancelling.
4. **`COPY`, `LISTEN` and `NOTIFY`,** several hosts.

Each slice runs the tests of every driver of [`sql.md`](sql.md) against PostgreSQL 14 to 18 in a container on Linux,
and its own against a server in memory that speaks the protocol on the three systems; the reader of messages is
fuzzed against that server; each is measured before and after, the two taken in turns.
