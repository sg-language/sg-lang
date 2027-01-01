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
3114), and `DbValue` and `DbError` open (proposals 7 and 16, choice 3148). The part started on 20 December 2026,
and the page was gone over then ([choices 3862 to 3870](../../decisions/2026-12-20.md#the-doors-of-a-database)):
async alone (3862), two layers (3863), the rows read on the connection (3864), a token on every call (3865), the
command (3866), the errors (3867), bodies of standard SQL (3868), the order (3869) and the proof (3870), each marked
where it stands. Reading was decided as it was built ([choices 3876 to
3890](../../decisions/2026-12-20.md#reading-the-rows-of-a-database)), transactions too ([choices 3931 to
3937](../../decisions/2026-12-21.md#transactions-of-a-database)), and the pool and the time of a command ([choices
3953 to 3962](../../decisions/2026-12-21.md#a-pool-of-a-database-and-the-time-of-a-command)), and batches ([choices
3963 to 3967](../../decisions/2026-12-21.md#batches-of-a-database)). [Slices 1 to 5](#the-slices) are built, and the
batches of the sixth. The
driver of PostgreSQL of the example, over libpq, tests these contracts against a server ([part 13](postgres.md)).*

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
- `IDriver` and `IConnection` keep their names; `IRows` goes, its rows read on the connection (proposal 3).

## How others do it

| | Connections | Commands and parameters | Rows | Transactions | Async |
|---|---|---|---|---|---|
| ADO.NET (.NET) | `DbDataSource` with a pool inside the driver (Npgsql: 100 at most, a wait of 15 s); `DbConnection` opened and closed, given back to the pool when closed | `DbCommand`, parameters by name (`@id`), `Prepare`, Npgsql prepares by itself the texts it runs often; a time limit of 30 s; `DbBatch` | `DbDataReader`: `GetInt64(i)`, `GetFieldValue<T>(i)`, `IsDBNull`, `NextResult`; Dapper reads rows into objects by the names of the columns | `BeginTransaction(isolation)`, savepoints since .NET 5; `TransactionScope` | Every call, with a token; the error says whether trying again may work (`IsTransient`) |
| Go, `database/sql` | `sql.DB`, a pool: most open, most idle, a life and a time idle for each connection | `?` or `$1`, as the driver takes them; `Stmt` | `Rows.Scan(&a, &b)` into variables; `NextResultSet` | `BeginTx` with isolation and read only | A `context` on every call; goroutines wait |
| sqlx (Rust) | `Pool`, with its own limits and checks | `query!` checks the text against the database while compiling; `$1` | `query_as` and `FromRow` into structs | A transaction rolled back when dropped without a commit | All async |
| JDBC (Java) | A pool from a library (HikariCP) | `PreparedStatement`, `?` | `ResultSet.getLong(i)` | On the connection | None until R2DBC |

SG takes ADO.NET's shape, as 3072 said: the source, the connection, the command, the transaction, the reader,
as types of `std` over Go's two layers (proposal 1);
Go's limits of a pool; sqlx's transaction that cannot stay open and its rows into structs, which `fields.md` makes
as Dapper reads them; and a command that cannot be written with a value inside its text, which none of them has.

## The contracts

1. **Two layers, as Go's `database/sql` over `database/sql/driver`.** *Decided when the part started ([choice
   3863](../../decisions/2026-12-20.md#the-doors-of-a-database)); the names of [3113](../../decisions/2026-12-08.md#commands-of-a-database)
   read again.* A program uses the types of `std`: `SqlText` (proposal 6), `DbConnection`, `DbReader`
   (proposal 11), `DbTransaction` (proposal 14) and `DbSource` (proposal 4). A driver writes two interfaces,
   `IDriver`, which opens, and `IConnection`, which runs commands, reads their rows and begins transactions, and a
   program reaches a driver only through the types of `std`. Two rules of the language ask it: a method of an
   interface has no type parameters of its own, so `queryAsync<Order>` is a method of `std`'s types; and an async
   function gives back no borrow, so what lends the connection is made by `std` without waiting (proposal 3). What
   is the same over every driver, the pool, the transaction and its retries, reading into structs, is written once.

   ```sg
   public interface IDriver : ISendable {
       read string scheme(read this)
       async Result<IConnection*, DbError> openAsync(read this, read string address, read CancellationToken token)
   }

   public interface IConnection : ISendable {
       async Result<long, DbError> executeAsync(ref this, read SqlText command, read CancellationToken token)
       // the rows of a command, read on the connection, one command at a time
       async Result<void, DbError> queryAsync(ref this, read SqlText command, read CancellationToken token)
       // the same for the rows of a reader, with a body that calls it (choice 4690)
       async Result<void, DbError> streamAsync(ref this, read SqlText command, read CancellationToken token)
       async Result<bool, DbError> nextAsync(ref this, read CancellationToken token)
       async Result<bool, DbError> nextResultAsync(ref this, read CancellationToken token)
       nint columns(read this)
       read string name(read this, nint column)
       read DbValue value(read this, nint column)
       // a transaction, and what a pool asks
       async Result<void, DbError> beginAsync(ref this, read DbTransactionOptions options, read CancellationToken token)
       async Result<void, DbError> commitAsync(ref this, read CancellationToken token)
       async Result<void, DbError> rollbackAsync(ref this, read CancellationToken token)
       bool isValid(read this)
       bool isAtRest(read this)
       async Result<void, DbError> resetAsync(ref this, read CancellationToken token)
       async Result<void, DbError> closeAsync(this)
   }
   ```

   A method that standard SQL writes the same way for most databases comes with a body ([choice
   3868](../../decisions/2026-12-20.md#the-doors-of-a-database), the bodies of [3855](../../decisions/2026-12-20.md#methods-of-an-interface-with-a-body)):
   `savepointAsync`, `rollbackToAsync` and `releaseAsync` send `savepoint`, `rollback to savepoint` and `release
   savepoint`, and `pingAsync` sends `select 1`; a driver whose database writes one otherwise writes its own. The
   exact methods are set by the pull requests of the slices, each with its tests on every driver.

2. **Async alone.** *Decided when the part started ([choice 3862](../../decisions/2026-12-20.md#the-doors-of-a-database));
   3113's `IAsyncConnection` and `IAsyncRows` are not made.* No contract of `std.sql` waits on the thread. With two
   sides, a package written on the side that waits, a tool of migrations or a repository, would not compile inside
   a server, since an async function holds no thread, and the compiler itself would split the packages, as JDBC and
   R2DBC are split. What it costs, each tried on the compiler:

   | | What async alone costs | What a program does |
   |---|---|---|
   | 1 | Code that is not async does not call an async method through an interface, with `.wait()` either | A tool or a script writes an async `main`, and `File.readTextAsync` where it would write `File.readText` |
   | 2 | A `test` block does not await ([3711](../../decisions/2026-12-17.md#nothing-of-the-language-for-a-test)) | A test gives its connection, owned, to an async function, and waits for it with `.wait()` |
   | 3 | An async function gives back no value that carries a borrow | A reader and a transaction are made without waiting (proposal 3) |
   | 4 | `dispose` does not await | A transaction ended by an error is rolled back later (proposal 14). *Since 21 December 2026 a struct may end with `disposeAsync`, awaited where it ends ([choices 3947 to 3952](../../decisions/2026-12-21.md#an-end-that-waits-disposeasync)): a transaction is rolled back there (3953), and ends only in an async function* |
   | 5 | No `await` in a `lock` block, in `format`, `equals`, `hash`, `compare` or `dispose`, through a function value that does not wait, in an iterator that does not wait, or in a call from C | What a lock guards is read from the database before the lock is taken |
   | 6 | A call of C holds its thread while it runs; the rule of C and async does not count it | A long statement of SQLite keeps the tasks of its thread waiting, where Go's scheduler moves them: looked at when the module is measured |
   | 7 | Each row is an async call through an interface: nothing allocated after the first ([2940](../../decisions/2026-12-06.md#async-methods-of-an-interface)), more than a call that does not wait | Looked at when the module is measured |

3. **The rows are read on the connection, one command at a time.** *Decided when the part started ([choice
   3864](../../decisions/2026-12-20.md#the-doors-of-a-database)).* `conn.reader(command)` and `conn.begin(options)`
   are made without waiting and lend the connection; the query, or the `BEGIN`, goes with the first call that
   awaits, as Npgsql sends `BEGIN` with the next command. So the compiler refuses a command run on the connection
   beside a reader or a transaction, which ADO.NET throws as a reader already open and Go's `database/sql` waits
   for. What it costs: SQLite, which reads two statements of one connection at once, does not here; PostgreSQL
   cannot. A connection is opened by `Sql.openAsync(drivers, address, token)`, which chooses the driver by the
   scheme (choice 2958), or taken from a source (proposal 4); `closeAsync` ends it and says how, and a connection
   of a pool goes back to it when its owner ends.

## A source with a pool

4. **`DbSource` gives connections from a pool,** ADO.NET's `DbDataSource` and Go's `sql.DB`, written once in
   `std` over any driver. *Decided before the part started ([choice
   3112](../../decisions/2026-12-08.md#commands-of-a-database)): one pool, in `std`, with the defaults below. Built
   on 21 December 2026 ([choices 3953 to
   3962](../../decisions/2026-12-21.md#a-pool-of-a-database-and-the-time-of-a-command)): the options are
   `DbSourceOptions`, each an `int` of milliseconds, with `commandTimeout` beside them; `openAsync` opens the first
   connection at once (3956); `connectAsync` gives the idle one given back last, and `idle` and `life` are looked at
   when one is taken or given back, with no task in the background (3957); a connection goes back only clean, and
   is closed when a rollback is owed, when its driver's `isValid()` is `false` or when it is older than `life`
   (3954); one taken again is put back by `resetAsync` before its first command (3958); the counts are
   `db.stats()` (3960). Since 22 December 2026 a connection its driver says is not at rest, by `isAtRest()`, is
   closed too ([choice 4024](../../decisions/2026-12-22.md#what-a-connection-leaves-in-its-pool)): rows left unread,
   a batch not ended, a transaction begun by the text of a command. Since 28 December 2026 the tasks that wait
   for one keep a line ([choice 4508](../../decisions/2026-12-28.md#a-line-for-the-tasks-that-wait)): what comes
   back goes to the first of it, which alone is woken; and a connection is opened by a task of the pool, which
   goes on when the one that asked gives up ([choice
   4514](../../decisions/2026-12-28.md#a-connection-being-opened-is-the-pools)); and `DbSource.create` makes a
   source that opens nothing until a task asks ([choice
   4518](../../decisions/2026-12-28.md#a-source-made-before-its-database-is-reached)).*

   ```sg
   var db = try await DbSource.openAsync(drivers, settings.database.url, DbSourceOptions { max = 50 }, token)
   var conn = try await db.connectAsync(ctx.aborted)
   var orders = try await conn.queryAsync<Order>($"select id, customer from orders where customer = {name}", ctx.aborted)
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
   back), so a program keeps one, `shared`, and gives it to every task. It runs a command itself, as Go's `sql.DB`
   and ADO.NET's `DbDataSource` do: `queryAsync`, `queryFirstAsync`, `queryValueAsync` and `executeAsync` of a
   source take a connection of the pool for that command alone and give it back when it ends, on every way out.
   Rows read one by one, a reader (proposal 11), lend a connection, so they are read on one taken for them:

   ```sg
   // one command: a connection of the pool for it alone
   Order? order = try await shop.db.queryFirstAsync<Order>($"select ... where id = {id}", ctx.aborted)

   // what must run on one connection: taken, and given back when conn ends
   var conn = try await shop.db.connectAsync(ctx.aborted)
   var tx = conn.begin(DbTransactionOptions { isolation = DbIsolation.ReadCommitted })
   ```

   So a request that runs one command at a time takes no connection, and a long query holds one connection of
   the pool, never the others: six requests on one source wait for each other only when every connection is
   busy, and then for `wait` at most. A connection is taken for what must run on one: a transaction, a reader, a
   state of the session (`set`), a temporary table. It is a value of the function that takes it, given back on
   every way out by ownership; the pool resets it, in a task of its own, as soon as it comes back ([choice
   3869](../../decisions/2026-12-20.md#the-doors-of-a-database)), so that a transaction an error left open holds
   no lock of the database while the connection waits to be taken again. *As built ([choices 3953 and
   3959](../../decisions/2026-12-21.md#a-pool-of-a-database-and-the-time-of-a-command)), no task of its own: the
   transaction an error ended is rolled back where it ends, by its `disposeAsync`, before its connection goes
   back, and a connection that still owes a rollback is closed. The source has no `transactionAsync` and no
   `reader`, which lend a connection taken with `connectAsync`.*

## Commands

6. **The text of a command cannot hold a value.** *Decided before the part started ([choices 3110 and
   3111](../../decisions/2026-12-08.md#commands-of-a-database)).* A command takes `SqlText`, a type that holds
   a text known when the program is compiled, or a `$"..."` whose values become the parameters of the command,
   never parts of its text:

   ```sg
   var rows = try await conn.queryAsync<Order>($"select * from orders where customer = {name} and total > {min}", token)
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
   var orders = try await db.queryAsync<Order>(sql, ctx.aborted)
   // sent as: select ... where true and customer = $1 and placed >= $2, with customer and since apart
   ```

   Without it, a part that holds values would reach a command only as text, through `SqlText.trusted`, which
   takes a text and no values.

   *How a driver reads it was decided when the part started ([choice 3866](../../decisions/2026-12-20.md#the-doors-of-a-database)).*
   A `SqlText` is made by the template of the language ([choice 3392](../../decisions/2026-12-12.md#a-template-made-at-once)):
   each value is taken by its kind in the model of the fields (`where T : IEncodable`), and a driver reads
   `pieces()` and `values()`, one piece more than values, and writes each place its own way: `?1` for SQLite, `$1`
   for PostgreSQL. A driver that reads pieces never takes a `?` inside a string of SQL, or PostgreSQL's operator
   `?`, for a place. The pieces of a command made from one `$"..."` are those the program holds, copied nowhere
   ([choice 4684](../../decisions/2027-01-01.md#a-command-lends-the-pieces-the-program-wrote)).

7. **Values of a parameter** are the types `std` has. *Which come first was decided when the part started ([choice
   3866](../../decisions/2026-12-20.md#the-doors-of-a-database)): a whole number, a fraction, a `bool`, a text, a
   `char`, bytes, a `T?` that holds nothing, a variant of an enum by its name, a `DbValue`, a `DateTime`, and another
   kind of its own by its text; a struct, a list, a map and a union are a panic at their line until they are opened,
   a struct as JSON and a list for `= any(...)`. `DbValue` gains `Bool` and `Time` (3867).* In the end: a whole number, a fraction, a [`decimal`](decimal.md), a
   `bool`, a text, bytes, a [`Uuid`](uuid.md), a `DateTime`, `null` through `T?`, and a list of one of them (for
   `= any({ids})`), each by its kind in the model ([`fields.md`, proposal 15](fields.md#kinds-of-their-own)); a
   value of a program's type that names `IEncodable` goes as JSON. `DbValue` gains `Bool`, `Decimal`, `Uuid` and
   `Time` for them. *Its being `open` was decided before the part started ([choice
   3148](../../decisions/2026-12-08.md#growing-without-breaking)):* a `match` on a `DbValue` outside `std` ends with
   `_` ([choice 3153](../../decisions/2026-12-08.md#open-unions)), so a kind a later version adds breaks no driver
   and no program. *Decided on 20 December 2026 ([choices 3886 and
   3889](../../decisions/2026-12-20.md#reading-the-rows-of-a-database)):* a kind that the database has of its own,
   `inet`, `int4range`, `hierarchyid`, is `DbValue.Other`, a `DbOther` of its name and its text, read and written
   by a type of the driver's package through `writeNamed` and `readNamed` of the model ([`fields.md`, proposal
   15](fields.md#kinds-of-their-own)); `decimal`, `Uuid`, a day without its time and a time of day come each in a
   pull request of its own after reading and before transactions. *`decimal` and `Uuid` were built on 20 December
   2026 ([3899 to 3902](../../decisions/2026-12-20.md#a-decimal-read-from-outside),
   [3911 to 3914](../../decisions/2026-12-20.md#a-uuid-an-identifier-made-anywhere)): `DbValue.Decimal` and
   `DbValue.Uuid`, each read by `get<T>` from its own kind and from what a database with none keeps. So was a day
   ([3928](../../decisions/2026-12-20.md#a-day-and-a-time-of-day)): `DbValue.Date`, read from its own kind and from
   its text, never from a moment, and on 21 December a time of day, `DbValue.TimeOfDay`, read so too.*

8. **Prepared by the driver, by itself.** A driver keeps the statements it has prepared on each connection, by
   their text, up to a number (256 by default), the least used let go of; a text run again skips the database's
   parsing, as Npgsql's automatic preparation does. Since a text holds no value, the same command run with other
   values is the same text, and is prepared once. *Built on 21 December 2026 ([choices 3968 to
   3972](../../decisions/2026-12-21.md#statements-prepared-by-the-driver)), with no `prepareAsync`: a driver is
   made with how many a connection keeps, `statements = 0` for none, PostgreSQL keeps one by its text and the
   kinds of its values, and a statement prepared is no state of the session, which a pool's reset keeps.*

9. **A time and a token for each command.** *Decided when the part started ([choice
   3865](../../decisions/2026-12-20.md#the-doors-of-a-database)).* Every async call takes a token, with no default,
   as the client of HTTP does ([3395](../../decisions/2026-12-12.md#a-template-made-at-once)); a command has a time
   limit, 30 s unless the source says otherwise, as ADO.NET's `CommandTimeout`, given by a token of the source
   linked to the caller's. When either ends, the driver asks the database to cancel the command (PostgreSQL's
   cancel request) where the database can, and the call gives `DbError.Cancelled`; a connection whose command could
   not be cancelled cleanly is dropped by the pool, not given again. *Built on 21 December 2026 ([choices 3955 and
   3962](../../decisions/2026-12-21.md#a-pool-of-a-database-and-the-time-of-a-command)): `DbConnection.commandTimeout`,
   a field of 30000 ms unless its source says otherwise, at least 1, bounds every call to the driver, and each
   `nextAsync` of a reader; a connection keeps the source it linked while the program gives the same token. A
   connection is dropped by the pool when its driver says it cannot be used.*

10. **Several commands in one trip.** `conn.batch()` gathers commands and sends them together, their results read
    in order, ADO.NET's `DbBatch` and PostgreSQL's pipeline: what a program saves is the time of each trip to the
    database, the largest cost of a small command. *Decided and built on 21 December 2026 ([choices 3963 to
    3967](../../decisions/2026-12-21.md#batches-of-a-database)):* a batch is a `List<SqlText>`, with no type of its
    own; `executeBatchAsync` gives how many rows each command changed, and `batchReader` reads a result for each, on
    a connection, a transaction, and for the first a source. Out of a transaction it is all or none, in one it is
    commands of it, and the first that fails ends it with its place in `DbFailure.command`. A driver sends it
    through `batchAsync` and `changed()`, whose bodies say it cannot, and `std` runs the commands one at a time
    then; its time and its token are those of one command. A list of values for `= any(...)` (proposal 7) is not
    taken with it: it waits until a program asks for it.

## Reading rows

11. **A reader, and a column read as its type, its text lent.** *Where the rows are read was decided when the
    part started ([choice 3864](../../decisions/2026-12-20.md#the-doors-of-a-database)); how a column is read, as
    it was built ([choices 3876 to 3879, 3883, 3884, 3888 and
    3890](../../decisions/2026-12-20.md#reading-the-rows-of-a-database)).* `conn.reader(command)` gives a `DbReader`
    without waiting, which lends the connection, and its first `nextAsync` sends the command:

    ```sg
    var reader = conn.reader($"select id, title, salary from jobs where salary > {min}")
    while try await reader.nextAsync(token) {
        long id = try reader.get<long>(0)
        read string title = try reader.getText(1)       // lent until the next row, no copy
        long? salary = try reader.get<long?>(2)
    }
    ```

    One `get<T>(i)` reads a column as any type of the model of the fields (`IDecodable`), a type of the program
    among them, where ADO.NET has `GetInt64` and the others beside `GetFieldValue<T>`; `getText(i)` and
    `getBytes(i)` lend; `isNull(i)`, `ordinal(name)` (the name as it is written, then in any case), `name(i)`,
    `columns()`, and `value(i)`, a `DbValue`. They are code of `std` over the `value` of the driver, which lends the
    value of the row it stands at. A value is read only by a type that holds it as it is: a whole number by a type
    of a whole number that holds it, by a `double` up to 2^53 or a `float` that holds it exactly, and, 0 or 1, by a
    `bool`, as Go's `database/sql` reads it; a fraction is never read as a whole number, nor a text as a number. An
    enum reads the name of a variant, as written or in snake_case, in any case, or its number; a `DateTimeOffset`
    reads a moment at `+00:00`. What a command writes as its text, a `Duration` or a `DateTimeOffset`, is read back
    from it, and a moment from a text in RFC 3339, with a space for the `T` as SQL writes one; a text with no offset
    is an error, since what it means is not written. What is not read is
    `DbError.Read`, a `DbReadFailure` of the column, the code of the model and words that tell both. A reader ended
    before its last row leaves its rows to the driver, which lets them go before the next command of the
    connection.

12. **Rows read into a struct,** by the names of its columns, as Dapper does. *Decided as it was built ([choices
    3880 to 3882](../../decisions/2026-12-20.md#reading-the-rows-of-a-database)).*

    ```sg
    struct Order : IDecodable {
        long id
        string customer
        DateTime placedAt
    }

    List<Order> orders = try await conn.queryAsync<Order>($"select id, customer, placed_at from orders", token)
    Order? one = try await conn.queryFirstAsync<Order>($"select ... where id = {id}", token)
    long count = try await conn.queryValueAsync<long>($"select count(*) from orders", token)
    ```

    A row is a format of [`fields.md`](fields.md#what-uses-it): the columns are matched to the fields once for
    each query, not for each row, each column to the field of its name as it is written or in snake_case, whatever
    the case of its letters, since a database gives a name written without quotes in its own case; a column with no
    field is passed over, a field with no column takes its default, is `null` when it is a `T?`, and is an error
    otherwise. A type that is not a struct reads the first column; `queryValueAsync` of a command that gives no row
    is an error. The three are async and give a `T` back, so `T` is `ISendable` too, as the language asks. A struct
    that borrows (`Order<from reader>`) is not read so: what a function gives back is a value of its own, and a type
    parameter is never one that borrows, so a text lent from the row is read with `getText`. Parameters may come from
    a struct the same way, its fields named in the text (`@customer`).

13. **Several results.** `reader.nextResultAsync(token)` moves to the next result of a command that gives several,
    ADO.NET's `NextResult`. *Decided as it was built ([choice
    3885](../../decisions/2026-12-20.md#reading-the-rows-of-a-database)):* `IConnection.nextResultAsync` has a body
    that reads the rows left and gives `false`, so a driver whose commands give one result does not write it, and
    `queryAsync<T>` reads the first result and lets go of the others.

## Transactions

14. **A transaction cannot be left open.** *How it is begun and ended was decided when the part started ([choice
    3864](../../decisions/2026-12-20.md#the-doors-of-a-database)), and the rest as it was built ([choices 3931 to
    3937](../../decisions/2026-12-21.md#transactions-of-a-database)): savepoints are inner transactions, made by
    `tx.begin()`, with no name the program writes (3932); the rollback owed is kept by `std`, not by a
    `rollbackLater` of the driver (3933); deferrable waits for a driver of PostgreSQL that asks for it (3934). Built on 21 December 2026.*

    ```sg
    var tx = conn.begin(DbTransactionOptions { isolation = DbIsolation.Serializable })   // nothing sent yet
    _ = try await tx.executeAsync($"update stock set count = count - {n} where item = {item}", token)
    _ = try await tx.executeAsync($"insert into lines (order_id, item, n) values ({id}, {item}, {n})", token)
    try await tx.commitAsync(token)
    ```

    `begin` lends the connection to the transaction without waiting, and its `BEGIN` goes with its first command,
    as Npgsql sends it: an async function gives back no borrow, so the transaction is not what an `await` gives. The
    compiler refuses a command run on the connection beside it, and a transaction left at a normal exit without
    `commitAsync` or `rollbackAsync`, since `DbTransaction` is `IClosable`. One ended by an error (a `try`, a
    `return Error(...)`) is rolled back later, since `dispose` does not await: before the next command of its
    connection, as sqlx's is when dropped, and by the pool as soon as the connection comes back to it (proposal 5);
    a connection that closes is rolled back by the database. *Since 21 December 2026 ([choice
    3953](../../decisions/2026-12-21.md#a-pool-of-a-database-and-the-time-of-a-command)) it is rolled back where
    it ends, awaited by its `disposeAsync`, with no token of the program's and within `commandTimeout`, and so is
    one whose commit failed; only a rollback that fails is sent before the next command.* Savepoints by name (`savepointAsync`,
    `rollbackToAsync`, `releaseAsync`, with bodies of standard SQL, proposal 1), the isolation levels of SQL, read
    only and deferrable where the database has them.

15. **A transaction tried again when the database says it may work.** *Decided and built on 21 December 2026
    ([choice 3935](../../decisions/2026-12-21.md#transactions-of-a-database)): `transactionAsync<R, E>(options,
    work, token)`, five tries at most, random pauses of up to 10 to 80 ms, when `work` gave an error after a
    conflict.* `db.transactionAsync(work, token)` takes a lent
    async function that does the work in a transaction, and runs it again, a few times with a pause that grows,
    when the database refuses it for a conflict that a second try may not meet (a failure of serialization, a
    deadlock), as EF Core's strategy of execution does. Only the work of the function is run again, so what it does
    besides the database must bear it.

## Errors

16. **An error says what refused, and whether to try again.** *Its variants were decided when the part started
    ([choice 3867](../../decisions/2026-12-20.md#the-doors-of-a-database)).*

    ```sg
    public open union DbError {
        NoDriver(string scheme)            // not the address, which may hold a password (choice 4026)
        CannotConnect(DbFailure* failure)
        Statement(DbFailure* failure)      // the text, a type, a value
        Constraint(DbFailure* failure)     // unique, foreign key, not null, check: the name of the rule
        Conflict(DbFailure* failure)       // serialization, deadlock: may work again
        Cancelled                          // the token, or the time of the command
        PoolTimeout
        Lost(DbFailure* failure)           // the connection broke
        Io(IoError cause)
        Read(DbReadFailure* failure)       // a value of a row, or a field of a struct with no column
    }
    ```

    *Its being `open` was decided before the part started ([choice
    3148](../../decisions/2026-12-08.md#growing-without-breaking)):* a `match` on a `DbError` outside `std` ends
    with `_`, so a variant a later version adds breaks no program, and what a variant may come to carry more of goes
    in a struct, `DbFailure` ([choice 3149](../../decisions/2026-12-08.md#growing-without-breaking)). It stands on
    the heap, made with `new`, so that the answer of each call for a row stays small ([choice
    4668](../../decisions/2027-01-01.md#what-an-error-of-a-database-carries-stands-on-the-heap)). A `DbFailure`
    holds the database's code (SQLSTATE: `23505` for a unique key), the name of the rule, the table and the column
    when the database gives them, and its message; SQLite gives its extended code. `isTransient()` says whether
    trying again may work. A program turns `Constraint` with the name of its rule into the 409 it means, and
    answers 500 for the rest with nothing of it in the answer.

17. **The log of a command** ([`observability.md`](observability.md)) writes its text, never the values of its
    parameters, and its time; the values of a command are the data of the program's users.

## Procedures and functions

18. **A procedure or a function of the database is called by the text of a command.** *Decided before the part
    started ([choice 3114](../../decisions/2026-12-08.md#commands-of-a-database)).* A function is a `select`, a
    procedure a `call`, written in `SqlText` as any command, their arguments parameters:

    ```sg
    long total = try await db.queryValueAsync<long>($"select order_total({id})", ctx.aborted)
    var lines = try await db.queryAsync<Line>($"select * from order_lines({id})", ctx.aborted)
    _ = try await db.executeAsync($"call close_day({day})", ctx.aborted)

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
- **A contract that waits on the thread** beside the async one, 3113's second side: async alone (proposal 2).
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
  template. Its first slice is built ([choice 3392](../../decisions/2026-12-12.md#a-template-made-at-once)), and
  `SqlText` asks nothing more of it.
- **A value ended in more than one way** ([choice 3931](../../decisions/2026-12-21.md#transactions-of-a-database)):
  an `IClosable` struct with no `close` is closed by each of its methods that takes `this` and gives a `Result`,
  so a transaction is closed by `commitAsync` and by `rollbackAsync`, as 3864 asked of it.
- Nothing else: the contracts, the pool and the transactions are code of `std`; rows into structs are a format of
  `fields.md`; a transaction tried again takes a lent async function, which the language has.

## What it costs, and how it is measured

- **The pool:** a connection taken and given back, by one task and by a thousand at once, against Npgsql's pool and
  Go's `sql.DB`; nothing allocated after the first.
- **A row read into a struct** against the same row read by hand, column by column: the same, a difference is a
  fault of `fields.md`.
- **A command run again:** prepared once, measured against the same text parsed each time.
- **What async alone costs** (proposal 2, 6 and 7): a long statement of SQLite and the tasks of its thread, and a
  row read through an async call against one read through a call that does not wait.
- **At the end,** with the driver of PostgreSQL of the example ([part 13](postgres.md)), in
  [`benchmarks.md`](benchmarks.md):
  the cases of TechEmpower (a query, twenty queries, updates, fortunes) against ASP.NET Core with Npgsql, Go with
  pgx, and Rust with sqlx and tokio-postgres.

## The slices

*In the order of [choice 3869](../../decisions/2026-12-20.md#the-doors-of-a-database), four pull requests before
the preview, with the types of [choice 3889](../../decisions/2026-12-20.md#reading-the-rows-of-a-database) between
the second and the third.*

1. **The contract, async, and `SqlText`:** `IDriver` and `IConnection`, the reader on the connection, closing,
   tokens, the errors of proposal 16, the values of parameters. *Built on 20 December 2026: the page
   [Databases](../../../website/docs/library/sql.md) shows it, and the driver over a socket is
   `interpreter/examples/sql/wire`.*
2. **Reading:** columns as their types, `isNull`, `ordinal`, several results, rows into structs, and the kinds of
   a database of its own. *Built on 20 December 2026: the page [Databases](../../../website/docs/library/sql.md)
   shows it.*
3. **Types, each a pull request of its own,** before transactions: `decimal` ([choice
   3186](../../decisions/2026-12-09.md#a-decimal-number-of-the-language)), `Uuid` ([`uuid.md`](uuid.md)), a day
   without its time, and a time of day ([`date-and-time-of-day.md`](date-and-time-of-day.md)). *All four are
   built.*
4. **Transactions:** isolation, read only, savepoints, the rollback later, and their retry. *Built on 21 December
   2026 ([choices 3931 to 3937](../../decisions/2026-12-21.md#transactions-of-a-database)): the page
   [Databases](../../../website/docs/library/sql.md#dbtransaction) shows it.*
5. **The pool:** `DbSource`, a connection reset in a task of its own, the time of a command. *Built on 21 December
   2026 ([choices 3953 to 3962](../../decisions/2026-12-21.md#a-pool-of-a-database-and-the-time-of-a-command)),
   with no task of its own: the page [Databases](../../../website/docs/library/sql.md#dbsource) shows it.*
6. **Prepared statements and batches,** with a driver of PostgreSQL, where they pay: part 13 is the driver of the
   example over libpq (3938), and whether the slice is built on it is decided when the slice starts. *Batches are
   built on 21 December 2026 ([choices 3963 to 3967](../../decisions/2026-12-21.md#batches-of-a-database)), the
   driver of PostgreSQL sending them in libpq's pipeline mode, and so are statements prepared ([3968 to
   3972](../../decisions/2026-12-21.md#statements-prepared-by-the-driver)), by the driver itself, in the trip of
   their first run.*

Each slice runs its tests on the drivers of the example, SQLite and the one in memory, and on a driver of the
tests that serves the tables in memory over a socket from a task of its own ([choice
3870](../../decisions/2026-12-20.md#the-doors-of-a-database)), so that a command waits on the wire, a token
cancels it there, and a transaction ended by an error is rolled back over it; interpreted and compiled, under the
sanitizers. The module is measured with the others before the preview ([choice
3310](../../decisions/2026-12-11.md#the-start-of-the-part-of-cryptography)).
