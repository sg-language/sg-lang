# The contracts of a database

*Part 10 of [the foundation](README.md). Written on 8 December 2026, before any of it is built. Nothing here is
decided until the part starts and this page is gone over together (choice
[3069](../../decisions/2026-12-07.md#the-tagline-and-the-foundation)); the proposals are numbered on this page,
and get the numbers of choices then. It takes ADO.NET's way (choice
[3072](../../decisions/2026-12-07.md#the-tagline-and-the-foundation)): a source of connections with a pool, a
connection opened and closed, commands with parameters, prepared, transactions with savepoints, readers that read
a column as its type, async and cancellation all the way through, and no ORM. Some were decided before the part
started, on 8 December 2026, each marked where it stands: the names of the contracts (proposals 1 and 2, choice
3113), the pool's defaults (proposal 4, choice 3112), a command run by the source itself (proposal 5, choice
3095), the text of a command (proposal 6, choices 3110 and 3111), procedures and functions (proposal 18, choice
3114), and `DbValue` and `DbError` open (proposals 7 and 16, choice 3148). A driver of PostgreSQL on these contracts
is [part 13](postgres.md).*

**On this page:** [What it is for](#what-it-is-for) · [Where SG stands](#where-sg-stands) ·
[How others do it](#how-others-do-it) · [The contracts](#the-contracts) ·
[A source with a pool](#a-source-with-a-pool) · [Commands](#commands) · [Reading rows](#reading-rows) ·
[Transactions](#transactions) · [Errors](#errors) ·
[Procedures and functions](#procedures-and-functions) · [Not taken](#not-taken) ·
[What the language gains](#what-the-language-gains) · [What it costs](#what-it-costs-and-how-it-is-measured) ·
[The slices](#the-slices)

## What it is for

Nearly every server keeps its data in a database, and most of its time waiting is spent there. What a program needs
of the layer under its queries is the same for every database: connections kept warm and given out fast, a query
that cannot be cut by a value it was given, a wait that ends when the client goes, a transaction that cannot be
left open by a forgotten line, rows read as the types they are without a copy of each text, and errors that say
which rule refused a row, so that a duplicate becomes a 409 and not a 500.

The aim: contracts that every driver implements and every program and package writes against; a pool, the
transactions, the retries and the reading into structs written once in `std` over them; and a command that is safe
from the values put into it by the way it is written.

## Where SG stands

- `std.sql` holds three interfaces and two types ([databases](../../../website/docs/library/sql.md), choices
  [2957 to 2960](../../decisions/2026-12-06.md#a-database-behind-three-interfaces)): `IDriver` (`scheme`, `open`),
  `IConnection` (`execute`, `query`), `IRows` (`next`, `columns`, `name`, `value`), `DbValue` (null, a whole
  number, a fraction, a text, bytes) and `DbError`. Two drivers are modules of an example: SQLite, and one in
  memory.
- Missing: closing a connection, async, a token, a time limit, a pool, transactions, a statement prepared, names of
  parameters, a column read as its type, rows read into a struct, several results, batches, and an error with its
  code. Everything waits on the thread.
- The names of the three interfaces stay, as they were kept before.

## How others do it

| | Connections | Commands and parameters | Rows | Transactions | Async |
|---|---|---|---|---|---|
| ADO.NET (.NET) | `DbDataSource` with a pool inside the driver (Npgsql: 100 at most, a wait of 15 s); `DbConnection` opened and closed, given back to the pool when closed | `DbCommand`, parameters by name (`@id`), `Prepare`, Npgsql prepares by itself the texts it runs often; a time limit of 30 s; `DbBatch` | `DbDataReader`: `GetInt64(i)`, `GetFieldValue<T>(i)`, `IsDBNull`, `NextResult`; Dapper reads rows into objects by the names of the columns | `BeginTransaction(isolation)`, savepoints since .NET 5; `TransactionScope` | Every call, with a token; the error says whether trying again may work (`IsTransient`) |
| Go, `database/sql` | `sql.DB`, a pool: most open, most idle, a life and a time idle for each connection | `?` or `$1`, as the driver takes them; `Stmt` | `Rows.Scan(&a, &b)` into variables; `NextResultSet` | `BeginTx` with isolation and read only | A `context` on every call; goroutines wait |
| sqlx (Rust) | `Pool`, with its own limits and checks | `query!` checks the text against the database while compiling; `$1` | `query_as` and `FromRow` into structs | A transaction rolled back when dropped without a commit | All async |
| JDBC (Java) | A pool from a library (HikariCP) | `PreparedStatement`, `?` | `ResultSet.getLong(i)` | On the connection | None until R2DBC |

SG takes ADO.NET's shape, as 3072 said: the source, the connection, the command, the transaction, the reader;
Go's limits of a pool; sqlx's transaction that cannot stay open and its rows into structs, which `fields.md` makes
as Dapper reads them; and a command that cannot be written with a value inside its text, which none of them has.

## The contracts

1. **The three interfaces stay, and grow.** *Their names were decided before the part started ([choice
   3113](../../decisions/2026-12-08.md#commands-of-a-database)): `IDriver`, `IConnection` and `IRows`, with
   `IAsyncConnection` and `IAsyncRows` beside them (proposal 2).* `IDriver` opens, `IConnection` runs commands and
   begins transactions, `IRows` reads; each gains what ADO.NET's classes have (proposals 2 to 15). A program and a
   package write against them and never against a driver.

2. **Two sides, as every contract of SG has them:** `IConnection` and `IRows` wait on the thread, for a tool or a
   script; `IAsyncConnection` and `IAsyncRows` have the same methods, async and each with a token, for a server
   (an interface has its sync and its async side apart, choices
   [2936 to 2942](../../decisions/2026-12-06.md#async-methods-of-an-interface)). A driver writes both: SQLite's
   async side runs its calls as they are, since a file of the machine answers at once, and PostgreSQL's sync side
   waits on its socket.

3. **A connection is opened and closed.** `IConnection` is `IClosable`: `closeAsync` ends it, and a local owner is
   closed before it ends, which the compiler holds a program to; a connection of a pool is given back by its
   close. A driver's `openAsync` takes the address and a token, and `Sql.open` keeps choosing the driver by the
   scheme (choice 2958).

## A source with a pool

4. **`DbSource` gives connections from a pool,** ADO.NET's `DbDataSource` and Go's `sql.DB`, written once in
   `std` over any driver. *Decided before the part started ([choice
   3112](../../decisions/2026-12-08.md#commands-of-a-database)): one pool, in `std`, with the defaults below.*

   ```sg
   var db = try await DbSource.openAsync(read drivers, read settings.database.url, PoolOptions { max = 50 })
   var conn = try await db.connectAsync(read ctx.aborted)
   var orders = try await conn.queryAsync<Order>($"select id, customer from orders where customer = {name}")
   ```

   | Option | Default | What it is |
   |---|---|---|
   | `max` | 100 | Connections open at most, as Npgsql's |
   | `min` | 0 | Kept open while idle |
   | `wait` | 15 s | How long `connectAsync` waits for one, then `DbError.PoolTimeout` |
   | `idle` | 5 min | A connection idle that long is closed |
   | `life` | 1 h | A connection that old is closed when given back, so that a database behind a balancer or a new address is reached again |

   The wait ends at once when the token is cancelled, and a waiter never holds a thread. A connection given back is
   reset by its driver (an open transaction rolled back, the state of the session put back) before it is given
   again, and one that broke is dropped. The pool counts what it holds, waits and drops, for
   [`observability.md`](observability.md). Several processes ([part 5](http-server.md#several-processes)) have a
   pool each, and their `max` together is what the database must take.

5. **What a source is for a program's state, and a command run on it.** *Decided before the part started
   ([choice 3095](../../decisions/2026-12-08.md#the-state-of-a-program-and-commands-on-the-pool)).* A `DbSource`
   is shared by every task (its count is atomic and its list is locked only while a connection is taken or given
   back), so it is a field of the state of [part 6](http-framework.md#the-program). It runs a command itself, as
   Go's `sql.DB` and ADO.NET's `DbDataSource` do: `queryAsync`, `queryFirstAsync`, `queryValueAsync`,
   `executeAsync` and `batch()` of a source take a connection of the pool for that command alone and give it back
   when it ends, on every way out, and `rowsAsync` gives a reader that holds its connection until it ends:

   ```sg
   // one command: a connection of the pool for it alone
   Order? order = try await shop.db.queryFirstAsync<Order>($"select ... where id = {id}", read ctx.aborted)

   // what must run on one connection: taken, and given back when conn ends
   var conn = try await shop.db.connectAsync(read ctx.aborted)
   var tx = try await conn.beginAsync(Isolation.ReadCommitted)
   ```

   So an endpoint that runs one command at a time takes no connection, and a long query holds one connection of
   the pool, never the others: six endpoints on one source wait for each other only when every connection is
   busy, and then for `wait` at most. A connection is taken for what must run on one: a transaction, a state of
   the session (`set`), a temporary table. It is a value of the endpoint that takes it, given back on every way
   out by ownership.

## Commands

6. **The text of a command cannot hold a value.** *Decided before the part started ([choices 3110 and
   3111](../../decisions/2026-12-08.md#commands-of-a-database)).* A command takes `SqlText`, a type that holds
   a text known when the program is compiled, or a `$"..."` whose values become the parameters of the command,
   never parts of its text:

   ```sg
   var rows = try await conn.queryAsync<Order>($"select * from orders where customer = {name} and total > {min}")
   // sent as: select * from orders where customer = $1 and total > $2, with name and min apart
   ```

   It is the template of the language ([choice
   3137](../../decisions/2026-12-08.md#a-template-one-feature-for-texts-kept-apart)), as
   [`Message`](localization.md#a-message) is: a formatted text given to a type that keeps its template and its
   values apart. The driver writes each place in its database's way (`?`, `$1`, `@p1`). A text made while the
   program runs (a name of a table chosen from a list) goes through `SqlText.trusted(text)`, written where it is
   used, so that a review finds every one. A value put into SQL as text is the oldest flaw of programs on the web;
   here it is not a rule a program follows but one it cannot break.

   A `SqlText` written into another's `$"..."` is not a value: its text and its values join the command, the
   places numbered again, so a command is put together in parts with no builder:

   ```sg
   SqlText sql = $"select id, customer, total from orders where true"
   if customer is not null {
       sql = $"{sql} and customer = {customer}"
   }
   if since is not null {
       sql = $"{sql} and placed >= {since}"
   }
   var orders = try await db.queryAsync<Order>(sql, read ctx.aborted)
   // sent as: select ... where true and customer = $1 and placed >= $2, with customer and since apart
   ```

   Without it, a part that holds values would reach a command only as text, through `SqlText.trusted`, which
   takes a text and no values.

7. **Values of a parameter** are the types `std` has: a whole number, a fraction, a [`decimal`](decimal.md), a
   `bool`, a text, bytes, a [`Uuid`](uuid.md), a `DateTime`, `null` through `T?`, and a list of one of them (for
   `= any({ids})`), each by its kind in the model ([`fields.md`, proposal 15](fields.md#kinds-of-their-own)); a
   value of a program's type that names `IEncodable` goes as JSON. `DbValue` gains `Bool`, `Decimal`, `Uuid` and
   `Time` for them. *Its being `open` was decided before the part started ([choice
   3148](../../decisions/2026-12-08.md#growing-without-breaking)):* a `match` on a `DbValue` outside `std` ends with
   `_` ([choice 3153](../../decisions/2026-12-08.md#open-unions)), so a kind a later version adds breaks no driver
   and no program.

8. **Prepared by the driver, by itself.** A driver keeps the statements it has prepared on each connection, by
   their text, up to a number (256 by default), the least used let go of; a text run again skips the database's
   parsing, as Npgsql's automatic preparation does. `prepareAsync` prepares one explicitly. Since a text holds no
   value, the same command run with other values is the same text, and is prepared once.

9. **A time and a token for each command.** Every async call takes a token; a command has a time limit, 30 s by
   default, as ADO.NET's `CommandTimeout`. When either ends, the driver asks the database to cancel the command
   (PostgreSQL's cancel request), and the call gives `DbError.Cancelled` or `Timeout`; a connection whose command
   could not be cancelled cleanly is dropped by the pool, not given again.

10. **Several commands in one trip.** `conn.batch()` gathers commands and sends them together, their results read
    in order, ADO.NET's `DbBatch` and PostgreSQL's pipeline: what a program saves is the time of each trip to the
    database, the largest cost of a small command.

## Reading rows

11. **A column read as its type, its text lent:** `getLong(i)`, `getDouble(i)`, `getDecimal(i)`, `getBool(i)`,
    `getText(i)` (a `read string` lent until the next row, no copy), `getBytes(i)`, `getUuid(i)`, `getTime(i)`,
    `isNull(i)`, `ordinal(name)`, and `value(i)`, a `DbValue`, as today. A column of another type than asked is an
    error, never a value turned.

12. **Rows read into a struct,** by the names of its columns, as Dapper does:

    ```sg
    struct Order : IDecodable {
        long id
        string customer
        DateTime placedAt
    }

    List<Order> orders = try await conn.queryAsync<Order>($"select id, customer, placed_at from orders")
    Order? one = try await conn.queryFirstAsync<Order>($"select ... where id = {id}")
    long count = try await conn.queryValueAsync<long>($"select count(*) from orders")
    ```

    A row is a format of [`fields.md`](fields.md#what-uses-it): the columns are matched to the fields once for
    each query, not for each row, with snake_case columns matched to camelCase fields by the table of names; a
    column with no field is passed over, a field with no column takes its default or is an error. A struct that
    borrows (`Order<from rows>`) reads its texts lent from the row, read one row at a time with `rowsAsync<T>()`.
    Parameters may come from a struct the same way, its fields named in the text (`@customer`).

13. **Several results.** `nextResultAsync()` moves to the next result of a command that gives several, ADO.NET's
    `NextResult`.

## Transactions

14. **A transaction cannot be left open:**

    ```sg
    var tx = try await conn.beginAsync(Isolation.ReadCommitted)
    _ = try await tx.executeAsync($"update stock set count = count - {n} where item = {item}")
    _ = try await tx.executeAsync($"insert into lines (order_id, item, n) values ({id}, {item}, {n})")
    try await tx.commitAsync()
    ```

    `beginAsync` lends the connection to the transaction, so the compiler refuses a command run on the connection
    beside it; a transaction that ends without `commitAsync` (an error given back by `try`, a panic, a `return`) is
    rolled back, as sqlx's is when dropped. Savepoints by name (`savepointAsync`, `rollbackToAsync`,
    `releaseAsync`), the isolation levels of SQL, read only and deferrable where the database has them.

15. **A transaction tried again when the database says it may work.** `db.transactionAsync(read work)` takes a lent
    async function that does the work in a transaction, and runs it again, a few times with a pause that grows,
    when the database refuses it for a conflict that a second try may not meet (a failure of serialization, a
    deadlock), as EF Core's strategy of execution does. Only the work of the function is run again, so what it does
    besides the database must bear it.

## Errors

16. **An error says what refused, and whether to try again:**

    ```sg
    public open union DbError {
        NoDriver(string address)
        CannotConnect(string message)
        PoolTimeout
        Statement(DbFailure failure)       // the text, a type, a value
        Constraint(DbFailure failure)      // unique, foreign key, not null, check: the name of the rule
        Conflict(DbFailure failure)        // serialization, deadlock: may work again
        Cancelled
        Timeout
        Lost(string message)               // the connection broke
        Io(IoError cause)
    }
    ```

    *Its being `open` was decided before the part started ([choice
    3148](../../decisions/2026-12-08.md#growing-without-breaking)):* a `match` on a `DbError` outside `std` ends
    with `_`, so a variant a later version adds breaks no program, and what a variant may come to carry more of goes
    in a struct, `DbFailure` ([choice 3149](../../decisions/2026-12-08.md#growing-without-breaking)). A `DbFailure`
    holds the database's code (SQLSTATE: `23505` for a unique key), the name of the rule, the table and the column
    when the database gives them, and its message. `isTransient()` says whether trying again may work. Part 6's
    `HttpError` gains `Db(DbError)`: a 500 by default, with nothing of it in the answer; a program turns
    `Constraint` with the name of its rule into the 409 it means.

17. **The log of a command** ([`observability.md`](observability.md)) writes its text, never the values of its
    parameters, and its time; the values of a command are the data of the program's users.

## Procedures and functions

18. **A procedure or a function of the database is called by the text of a command.** *Decided before the part
    started ([choice 3114](../../decisions/2026-12-08.md#commands-of-a-database)).* A function is a `select`, a
    procedure a `call`, written in `SqlText` as any command, their arguments parameters:

    ```sg
    long total = try await db.queryValueAsync<long>($"select order_total({id})", read ctx.aborted)
    var lines = try await db.queryAsync<Line>($"select * from order_lines({id})", read ctx.aborted)
    _ = try await db.executeAsync($"call close_day({day})", read ctx.aborted)

    // archive_orders(before date, out archived bigint): its out parameter comes back as a row
    Archived? archived = try await db.queryFirstAsync<Archived>($"call archive_orders({before}, null)",
                                                                read ctx.aborted)
    ```

    A procedure of PostgreSQL gives its `OUT` and `INOUT` parameters back as one row, read as any row (proposal
    12), a `null` written in the place of each `OUT`; one that gives several results is read with
    `nextResultAsync` (proposal 13). A name of a procedure chosen while the program runs goes through
    `SqlText.trusted`, as any text made then (proposal 6). A function the program gives the database, SQLite's
    `create_function`, is the driver's own, added when a program asks.

    There is no kind of command and no direction of a parameter, ADO.NET's `CommandType.StoredProcedure` and
    `ParameterDirection.Output`: they serve a driver that sends the call of a procedure apart from a text, as the
    protocol of SQL Server can, and even there a text says the same, `declare @id bigint; exec place_order
    @customer = @p1, @id = @id output; select @id`. Npgsql turns a `StoredProcedure` into such a text itself.

## Not taken

- **An ORM, change tracking, queries written in the language** (Entity Framework, LINQ): a program writes SQL, and
  `std` reads its rows into structs; the README of the foundation leaves these out.
- **Migrations:** a tool of the program, or a package, over these contracts.
- **The text of a command checked against the database while compiling** (sqlx's `query!`): the build would need
  the database; a test that runs every command against it finds the same.
- **A text built with `+` or `.toString()`** given to a command: only `SqlText` (proposal 6).
- **A pool inside each driver** (ADO.NET's): one pool, in `std`, for every driver.
- **Bulk copy as a contract** (`COPY`, `SqlBulkCopy`): a driver gives it as its own; batches (proposal 10) cover
  most of what it is used for.
- **Transactions across databases** (`TransactionScope`, two-phase commit).
- **A kind of command and a direction of a parameter** (`CommandType.StoredProcedure`, `ParameterDirection`): a
  procedure is called by the text of a command (proposal 18).
- **A builder of commands:** a `SqlText` joins another's `$"..."` with its values (proposal 6).

## What the language gains

- **`SqlText`** (choices 3110 and 3111) takes `$"..."` with its template and its values apart: the template of the
  language ([choice 3137](../../decisions/2026-12-08.md#a-template-one-feature-for-texts-kept-apart)), one feature
  for [`Message`](localization.md#what-the-language-gains), `SqlText` and the others, with [a page of its
  own](template.md). A text made while the program runs reaches a command only through `SqlText.trusted`, and a
  `SqlText` written into another's `$"..."` joins it with its values, as a value of a template's own type joins any
  template.
- Nothing else: the contracts, the pool and the transactions are code of `std`; rows into structs are a format of
  `fields.md`; a transaction tried again takes a lent async function, which the language has.

## What it costs, and how it is measured

- **The pool:** a connection taken and given back, by one task and by a thousand at once, against Npgsql's pool and
  Go's `sql.DB`; nothing allocated after the first.
- **A row read into a struct** against the same row read by hand, column by column: the same, a difference is a
  fault of `fields.md`.
- **A command run again:** prepared once, measured against the same text parsed each time.
- **At the end,** with the driver of [part 13](postgres.md), in [`benchmarks.md`](benchmarks.md):
  the cases of TechEmpower (a query, twenty queries, updates, fortunes) against ASP.NET Core with Npgsql, Go with
  pgx, and Rust with sqlx and tokio-postgres.

## The slices

1. **The contracts:** async and sync sides, close, tokens and time limits, the two drivers of the example taught
   them.
2. **`SqlText`,** with `Message` of part 9 or before it, and the values of parameters.
3. **Reading:** columns as their types, rows into structs, several results.
4. **Transactions** and their retry.
5. **The pool.**
6. **Prepared statements and batches,** with the driver of part 13, where they pay.

Each slice runs its tests on every driver of `std`'s tests, interpreted and compiled, under the sanitizers; each
is measured before and after, the two taken in turns.
