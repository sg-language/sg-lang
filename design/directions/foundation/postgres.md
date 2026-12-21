# A driver of PostgreSQL

*Part 13 of [the foundation](README.md). Written on 8 December 2026, before any of it is built. Nothing here is
decided until the part starts and this page is gone over together (choice
[3069](../../decisions/2026-12-07.md#the-tagline-and-the-foundation)); the proposals are numbered on this page, and
get the numbers of choices then. It is a driver behind the contracts of [`sql.md`](sql.md), over the stream of
[`tls.md`](tls.md), signing in with the hashes of [`crypto.md`](crypto.md). Some were decided before the part
started, on 8 December 2026, each marked where it stands: a password in an address (proposal 3, choice 3123), TLS
checked by default (proposal 4, choice 3124), a UUID and a decimal for `uuid` and `numeric` (proposal 6, choice
3122), and one connection not shared among tasks ([not taken](#not-taken), choice 3125). On 9 December 2026 the
decimal was decided to be a number type of the language, `decimal` (choice 3186), and the two got their pages,
[`uuid.md`](uuid.md) and [`decimal.md`](decimal.md).*

**On this page:** [What it is for](#what-it-is-for) · [Where SG stands](#where-sg-stands) ·
[How others do it](#how-others-do-it) · [The protocol](#the-protocol) · [Reaching the server](#reaching-the-server)
· [Signing in](#signing-in) · [Values](#values) · [Commands](#commands) ·
[What only PostgreSQL has](#what-only-postgresql-has) · [Errors](#errors) · [Not taken](#not-taken) ·
[What the language gains](#what-the-language-gains) · [What it costs](#what-it-costs-and-how-it-is-measured) ·
[The slices](#the-slices)

## What it is for

PostgreSQL is the database most servers are written against, and the cases of TechEmpower that measure a framework
with a database run on it. A server's time with a database is mostly trips: a driver that sends commands without
waiting for each answer, prepares what it runs often, reads values without turning them into text and back, and
cancels what the client no longer waits for, saves more than any speed of its own code.

The aim: a driver in SG, as Npgsql is in C# and pgx in Go, with no C library under it; TLS checked by default; a
password never written out, even inside an address; every message from the server read within a bound; and the speed
of the fastest driver of the rivals.

## Where SG stands

- No driver of PostgreSQL. The contracts of [`sql.md`](sql.md) are written for one: async sides, a pool, `SqlText`
  whose values become parameters, prepared statements, batches, cancellation, `DbFailure` with SQLSTATE.
- `std` has `DateTime`. SG has no UUID and no decimal number, which PostgreSQL's `uuid` and `numeric` are; both come
  before the slice of values ([choice 3122](../../decisions/2026-12-08.md#uuid-decimal-and-reaching-postgresql)),
  [`Uuid`](uuid.md) as a type of `std` and [`decimal`](decimal.md) as a number type of the language ([choice
  3186](../../decisions/2026-12-09.md#a-decimal-number-of-the-language)).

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
   a proxy that does not.

8. **Commands sent without waiting:** a batch ([`sql.md`, proposal 10](sql.md#commands)) is written in one go and
   its answers read in order, and a command sent while the one before it is read waits for no trip. A connection's
   commands come from the one task that holds it.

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
    as pgx gives `ErrTxCommitRollback`, never an `Ok` that kept nothing.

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
  (one query, twenty, updates, fortunes), the server of part 5 and this driver against ASP.NET Core with Npgsql,
  Go with pgx, and Rust with tokio-postgres.

## The slices

1. **Connecting:** the protocol, TLS, SCRAM with channel binding, the extended protocol, the bounds of messages.
2. **Values:** binary for the types of proposal 6, arrays, enums, JSON, after `Uuid` and `decimal` are built.
3. **Speed:** preparation by itself, batches and commands without waiting, cancelling.
4. **`COPY`, `LISTEN` and `NOTIFY`,** several hosts.

Each slice runs the tests of every driver of [`sql.md`](sql.md) against PostgreSQL 14 to 18 in a container on Linux,
and its own against a server in memory that speaks the protocol on the three systems; the reader of messages is
fuzzed against that server; each is measured before and after, the two taken in turns.
