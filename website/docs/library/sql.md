---
title: Databases
description: SqlText, DbConnection, DbSource, DbReader, DbTransaction, DbValue, DbOther, DbFailure, DbReadFailure and DbError, over the two contracts a driver writes, IDriver and IConnection; a command never holds a value in its text, rows are read as the types of the program, a transaction cannot be left open, a batch sends commands in one trip, every command ends within a time, a pool of connections serves every task, every call waits without holding a thread, and code written against them runs on every driver, chosen by an address.
sidebar_position: 25
---

# Databases

`std.sql` holds what a program uses to reach a database, and what a driver writes, in two layers as Go's
`database/sql` over its `driver`: a program runs a `SqlText` on a `DbConnection`, reads rows with a `DbReader`,
groups commands in a `DbTransaction` and takes its connections from a pool, a `DbSource`, and a driver writes
`IDriver` and `IConnection`, which a program reaches only through them. It holds no driver.
Code written against it runs on SQLite, on a server, or on tables kept in memory by a test, and nothing in it
changes. Every call that reaches the database is async and takes a token. The types are in `std.sql`, inside the
module `std`, and a program names them with no `use` line.

## A program

A driver is a package or a module of its own, with a type that implements `IDriver`. SG has no globals, so no
driver registers itself: the program makes the drivers it has and gives them to `Sql.openAsync`.

```sg nocheck
use sqlite
use memory

async Result<void, DbError> main(List<string> args) {
    var token = CancellationToken.None
    var drivers = List<IDriver*> { new SqliteDriver(), new MemoryDriver() }
    var db = try await Sql.openAsync(drivers, args[0], token)       // "sqlite:app.db" or "memory:"

    _ = try await db.executeAsync($"create table jobs (title text, salary integer)", token)
    string title = "backend"
    _ = try await db.executeAsync($"insert into jobs values ({title}, {90000})", token)

    var rows = db.reader($"select title, salary from jobs")
    while try await rows.nextAsync(token) {
        print($"{rows.value(0)}: {rows.value(1)}")
    }
    List<Job> jobs = try await db.queryAsync<Job>($"select title, salary from jobs", token)
    print(jobs[0].salary)
    return Ok()
}

struct Job : IDecodable {
    string title
    long salary
}
```

```text
backend: 90000
90000
```

The values of a command are never put into its text: each `{...}` of the `$"..."` is a parameter, sent apart,
so a text from outside cannot become SQL. `sqlite` and `memory` here are two drivers of
[`examples/sql`](https://github.com/sg-language/sg-lang/tree/main/interpreter/examples/sql) in the repository,
SQLite through its library of C and tables kept in memory; they are examples of a driver, not packages. Its tests
run on a third, `wire`, whose commands go over a socket to a server in a task of its own. A driver of PostgreSQL
through libpq is
[`examples/postgres`](https://github.com/sg-language/sg-lang/tree/main/interpreter/examples/postgres), an example
too, whose tests run against a server.

A server, whose tasks each need a connection, opens a [`DbSource`](#dbsource) in place of one connection: a pool
that gives each task one and takes it back.

Code that is not async does not call an async method through an interface, so a tool or a script that uses a
database writes an async `main`. A `test` block does not await: it gives its connection, owned, to an async
function, or opens one there, and waits for that with `wait()`.

## `Sql`

| Signature | What it does |
|---|---|
| `async Result<DbConnection, DbError> Sql.openAsync(read List<IDriver*> drivers, read string address, read CancellationToken token)` | Opens the address with the first driver whose `scheme()` stands before its first `:`; `NoDriver` when none does. One connection, with no pool: a [`DbSource`](#dbsource) keeps a pool |

## `DbSource`

A source of connections to one database, with a pool, as ADO.NET's `DbDataSource` and Go's `sql.DB`: a server
keeps one in the state its tasks share, and each task takes a connection for what must run on one, a transaction
or a reader, or lets the source run a command on a connection taken for that command alone. Every task may use
it at once, and one that waits for a connection holds no thread.

| Signature | What it does |
|---|---|
| `async Result<DbSource, DbError> DbSource.openAsync(List<IDriver*> drivers, read string address, DbSourceOptions options, read CancellationToken token)` | A source of the address, with the first driver whose `scheme()` stands before its first `:`. Its first connection is opened at once, so a wrong address or password is an error here, not at the first command |
| `Result<DbSource, DbError> DbSource.create(List<IDriver*> drivers, read string address, DbSourceOptions options)` | The same, but nothing is opened yet: the first connection is opened for the task that first asks for one |
| `async Result<DbConnection, DbError> connectAsync(read this, read CancellationToken token)` | A connection of the pool, which goes back to it when its owner ends |
| `async Result<long, DbError> executeAsync(read this, read SqlText command, read CancellationToken token)` | Runs one command that gives no rows on a connection taken for it alone |
| `async Result<List<long>, DbError> executeBatchAsync(read this, read List<SqlText> commands, read CancellationToken token)` | Runs the commands together ([a batch](#a-batch)) on a connection taken for them alone, all or none |
| `queryAsync<T>(...)`, `queryFirstAsync<T>(...)`, `queryValueAsync<T>(...)` | Read rows as a connection's do, on a connection taken for the command alone |
| `DbSourceStats stats(read this)` | What the pool holds now, and has done since the source was made |

A server that is to start, and answer what needs no database, while the database is not reached yet makes its source
with `create`. It is not async, and the only error it can give is `NoDriver`. A task that asks for a connection
meanwhile gets the error of the driver, `CannotConnect`; where nothing answers at all, it gets it after
`commandTimeout` at most, or when its own token is cancelled. Each time a task asks, a connection is tried anew, so
the source serves once the database is there, and nothing has to be made again. A wrong address or password is seen
only at the first command, so a program that cannot do anything without its database opens it with `openAsync`.

```sg nocheck
var db = try DbSource.create(drivers, args[0], DbSourceOptions { max = 20 })

// Whether the database answers now: what a server says to who asks if it is ready.
bool ready = await db.queryValueAsync<long>($"select 1", token) is Ok(_)
```

`connectAsync` gives the idle connection given back last, so that the others stay idle and are closed. With none
idle it gives the first that comes: a new one is opened while fewer than `max` are open, and one may come back
before that. When every connection is taken it waits for `wait` at most, and then gives `PoolTimeout`. Tasks that
wait are served in the order they asked. A token cancelled while it waits gives `Cancelled` at once. A connection
taken again puts its session back, with `resetAsync` of its driver, before its first command, so that what one
owner set, a role or a setting, does not reach the next.

A connection that is being opened belongs to the source, not to the task that asked. When that task gives up, a
request whose time is over, the opening goes on, and the connection is the next
task's: a database that is slow for a while is not asked to begin each one anew. Once every task that waited when it
began has given up, it has five seconds from its beginning, and another is begun if a task waits then: one that
hangs does not keep the place of one that may not. When a connection cannot be opened, the error goes to the first
task in the line, if it was waiting when that opening began; if none was, the source opens another for those that
wait now.

A connection goes back to the pool when its owner ends, when it is clean. It is closed instead when a transaction
of it is still owed a rollback, one whose rollback failed or one a panic left, when its driver says that it can no
longer be used or that something of its commands goes on, or when it is older than `life`. What goes on is a reader
left before its last row, a batch left before its last result, a command cancelled before the database answered it,
and a transaction begun by the text of a command: it would hold the locks of the database or reach the next owner.
A reader that is to stop early lets go of its rows with `nextResultAsync`, called until it gives `false`, and the
connection stays. A connection idle longer than `idle` is closed when the pool is
next used, `min` of them kept: nothing looks at the pool in the background, and nothing is opened before it is asked
for. The source ends when its owner ends: its idle connections are closed then, those taken when they come back, and
those being opened are given up.

```sg nocheck
use sqlite

async Result<void, DbError> main(List<string> args) {
    var token = CancellationToken.None
    var drivers = List<IDriver*> { new SqliteDriver() }
    var db = try await DbSource.openAsync(drivers, args[0], DbSourceOptions { max = 20 }, token)
    long jobs = try await db.queryValueAsync<long>($"select count(*) from jobs", token)   // a connection for one command
    try await raise(db, 1000, token)
    print($"{jobs} jobs; {db.stats()}")
    return Ok()
}

// A transaction runs on a connection of its own, which goes back to the pool when the function ends.
async Result<void, DbError> raise(read DbSource db, long amount, read CancellationToken token) {
    var connection = try await db.connectAsync(token)
    var tx = connection.begin()
    _ = try await tx.executeAsync($"update jobs set salary = salary + {amount}", token)
    try await tx.commitAsync(token)
    return Ok()
}
```

```text
3 jobs; open 1, idle 1, busy 0, waiting 0; given 2, waited 0, timed out 0, closed 0
```

`DbSourceOptions` says how the pool keeps its connections. Its times are in milliseconds, each at least 1, and
`min` is at most `max`: a value out of these bounds is a panic where the source is made. No value means "for ever".

| Field | Default | What it is |
|---|---|---|
| `int max` | `100` | Connections open at most, taken or idle |
| `int min` | `0` | Idle connections kept however long they stay idle |
| `int wait` | `15000` | How long `connectAsync` waits when every connection is taken, before `PoolTimeout` |
| `int idle` | `300000` | A connection idle that long is closed |
| `int life` | `3600000` | A connection that old is closed when it comes back or is next taken, so that a database behind a balancer, or at a new address, is reached again |
| `int commandTimeout` | `30000` | The [`commandTimeout`](#dbconnection) of each connection, and the longest the opening of one takes |

`DbSourceStats` is what `stats()` gives, for the logs and the metrics of a program; `print` writes it as above.

| Field | What it holds |
|---|---|
| `nint open`, `idle`, `busy`, `waiting` | Connections open, idle and taken, and tasks waiting for one |
| `long given`, `waited`, `timedOut`, `closed` | Since the source was made: connections given, those that had to wait, those that waited `wait` in vain, and those closed for being idle, old, broken or owed a rollback |

## `SqlText`

A command: its text in pieces, and a value between each two, never a part of the text. It is made from a `$"..."`
written where a `SqlText` is asked for, a parameter of a call or a variable declared `SqlText`; a text is not
one, so a text built with `+` or `toString()` does not reach a database.

| Signature | What it does |
|---|---|
| `SqlText command = $"... {value} ..."` | Each value a parameter of its kind (below); a `SqlText` written in another's `$"..."` joins it, its values with it |
| `SqlText SqlText.trusted(read string text)` | A command whose text was made while the program ran, a name of a table chosen from a list; it holds no value, and is written where it is used for a review to find |
| `read string[] pieces(read this)` | The pieces of the text, one more than the values: a value stands between each two. Those of a command made from one `$"..."` are the text the program holds, and nothing of them is copied |
| `read List<DbValue> values(read this)` | The values, in the order they stand |
| `void format(read this, ref Formatter f)` | The text with each place written `$1`, `$2`: what a log of the command writes, never its values |

A value is taken by its kind, as the encoders of the program's types take it (`where T : IEncodable`):

| A value of the program | The parameter |
|---|---|
| A whole number of any size, a `nint` | `DbValue.Integer`; a `ulong` past `long.MaxValue` is a panic at its line |
| A `double`, a `float` | `DbValue.Real` |
| A `decimal`, a distinct type of one | `DbValue.Decimal`, which SQLite, with no such kind, keeps as its text |
| A [`Uuid`](uuid.md) | `DbValue.Uuid`, which SQLite, with no such kind, keeps as its text in small letters |
| A `bool` | `DbValue.Bool` |
| A `string`, a `char` | `DbValue.Text` |
| A `List<byte>`, a `byte[]` | `DbValue.Bytes` |
| A `T?` that holds nothing | `DbValue.Null`; one that holds a value is that value |
| A variant of an enum | `DbValue.Text` of its name, as it is written |
| A `DateTime` | `DbValue.Time` |
| A [`Date`](time.md#date) | `DbValue.Date`, which SQLite, with no such kind, keeps as its text, `2026-12-20` |
| A [`TimeOfDay`](time.md#timeofday) | `DbValue.TimeOfDay`, which SQLite, with no such kind, keeps as its text, `09:30:05` |
| A `DbValue` | Itself |
| A type that writes a kind of a database by its name (`writeNamed`) | `DbValue.Other` of that kind |
| A `Duration`, a `DateTimeOffset`, a kind of its own | `DbValue.Text` of its text |
| A struct, a list, a map, a union | A panic at its line, for now |

A width or a letter written after a value (`{id,8}`, `{n:x}`) is an error: a parameter is not text.

```sg
void main() {
    string customer = "O'Brien"
    long? since = 3
    SqlText command = $"select id, total from orders where customer = {customer}"
    if since is not null {
        command = $"{command} and id > {since}"
    }
    print(command)
    print(command.values().length())
    print(command.values()[0])
    print(SqlText.trusted("select * from orders_2026"))
}
```

```text
select id, total from orders where customer = $1 and id > $2
2
O'Brien
select * from orders_2026
```

## `DbConnection`

A connection to a database, opened by `Sql.openAsync` or taken from a [`DbSource`](#dbsource) by `connectAsync`. It
runs one command at a time: a reader and a transaction lend it, so the compiler refuses a command run on it while
one of them is still used. It may be given to another task, and it ends when its owner ends; one of a source goes
back to it then.

| Signature | What it does |
|---|---|
| `async Result<long, DbError> executeAsync(ref this, read SqlText command, read CancellationToken token)` | Runs one command that gives no rows, and gives how many rows it changed |
| `async Result<List<long>, DbError> executeBatchAsync(ref this, read List<SqlText> commands, read CancellationToken token)` | Runs the commands together, in one trip where the driver can ([below](#a-batch)), and gives how many rows each changed |
| `async Result<List<T>, DbError> queryAsync<T>(ref this, read SqlText command, read CancellationToken token) where T : IDecodable, ISendable` | The rows of the command, each read into a `T` ([below](#reading-a-value-as-a-type)): a struct by the names of its columns, any other type from the first column. Of a command that gives several results, the first |
| `async Result<T?, DbError> queryFirstAsync<T>(ref this, read SqlText command, read CancellationToken token) where T : IDecodable, ISendable` | The first row read into a `T`, or `null` when the command gives none. The command ends before this returns, the rows after the first let go of; a database on the network sends them all the same, so a command that may give many says `limit 1` |
| `async Result<T, DbError> queryValueAsync<T>(ref this, read SqlText command, read CancellationToken token) where T : IDecodable, ISendable` | The first column of the first row read as a `T`, a `count(*)`; a command that gives no row is a `Read` error. The command ends before this returns, as that of `queryFirstAsync` |
| `DbReader reader(ref this, SqlText command)` | A reader of the rows of the command, made without waiting: its first `nextAsync` sends the command. It lends the connection until it is last used |
| `DbReader batchReader(ref this, List<SqlText> commands)` | A reader of the rows of the commands, a result for each, made without waiting: its first `nextAsync` sends them together ([below](#a-batch)) |
| `DbTransaction begin(ref this, DbTransactionOptions options = DbTransactionOptions {})` | A transaction ([below](#dbtransaction)), made without waiting: its `BEGIN` goes with its first command. It lends the connection until it is ended |
| `async Result<R, E> transactionAsync<R, E>(ref this, DbTransactionOptions options, read Func<DbTransaction, async Result<R, E>> work, read CancellationToken token) where R : ISendable where E : ISendable` | Runs `work` in a transaction, and runs it again when the database ended it for a conflict ([below](#a-transaction-tried-again)) |
| `async Result<void, DbError> closeAsync(this)` | Ends the connection, and says whether it ended cleanly; the database rolls back a transaction left open. One of a source goes back to it, as when its owner ends |
| `int commandTimeout` | A field: the milliseconds within which each command ends (below); 30000 unless its source says otherwise, at least 1 |

Every call that reaches the database, and each `nextAsync` of a reader, ends within `commandTimeout` milliseconds
or gives `Cancelled`, as ADO.NET's `CommandTimeout`: the driver is given a token that the program's token cancels,
and the time too, whichever comes first. A program that waits longer for one command sets the field before it, and
a value below 1 is a panic at the next command: there is no value for "for ever".

What an async function gives back goes out of its task, so the `T` of the three is `ISendable` too, as every type
is that holds no raw pointer.

```sg error
async Result<void, DbError> archive(ref DbConnection db, read CancellationToken token) {
    var rows = db.reader($"select id from orders")
    while try await rows.nextAsync(token) {
        _ = try await db.executeAsync($"delete from orders where id = {rows.value(0)}", token)
    }
    return Ok()
}

void main() {}
```

```text
error: `db` cannot be changed here: `rows` borrows from it and is used again later
```

## `DbReader`

The rows of a command, or of the commands of a [batch](#a-batch), read one after the other on the connection that
lends them. A reader left before its last row leaves its rows to the driver, which lets them go before the next
command of the connection.

| Signature | What it does |
|---|---|
| `async Result<bool, DbError> nextAsync(ref this, read CancellationToken token)` | Goes to the next row; `false` after the last one, at every call. The first call sends the command |
| `nint columns(read this)` | How many columns each row has |
| `read string name(read this, nint column)` | The name of a column, counted from 0 |
| `read DbValue value(read this, nint column)` | A value of the row `nextAsync` stopped at, lent until the next call; `clone()` keeps it. A panic when there is no such row, or no such column |
| `Result<T, DbError> get<T>(read this, nint column) where T : IDecodable` | The value of a column read as a `T` ([below](#reading-a-value-as-a-type)): `long`, `string`, `DateTime`, an enum, a `T?` for a null, a type of the program's own |
| `Result<read string, DbError> getText(read this, nint column)` | The text of a column, lent until the next row: read with no copy |
| `Result<read byte[], DbError> getBytes(read this, nint column)` | The bytes of a column, lent until the next row |
| `bool isNull(read this, nint column)` | Whether the value of a column is null |
| `nint? ordinal(read this, read string name)` | The place of the column named `name`, written as it is, or else in another case; `null` when no column has it |
| `Result<T, DbError> row<T>(read this) where T : IDecodable` | The row read into a `T`, as `queryAsync<T>` reads each |
| `async Result<bool, DbError> nextResultAsync(ref this, read CancellationToken token)` | Goes to the next result of a command that gives several, or to that of the next command of a batch, whose rows `nextAsync` reads from then on; `false` when there is none. The rows of the result before that were not read are let go of |

`columns`, `name`, `value` and the calls that read a value are known once the first `nextAsync` has sent the
command, and a call of one before it is a panic.

A command that gives several results, two selects in one text where the database runs them so, is read result
by result. `queryAsync<T>` and the two beside it read the first.

```sg nocheck
async Result<void, DbError> history(ref DbConnection db, long customer, read CancellationToken token) {
    var rows = db.reader($"select id from orders where customer = {customer}; select id from invoices where customer = {customer}")
    while try await rows.nextAsync(token) {
        long order = try rows.get<long>(0)
        print($"order {order}")
    }
    if try await rows.nextResultAsync(token) {
        while try await rows.nextAsync(token) {
            long invoice = try rows.get<long>(0)
            print($"invoice {invoice}")
        }
    }
    return Ok()
}
```

## `DbTransaction`

Commands that are kept together or not at all. `conn.begin(options)` makes one without waiting, and its `BEGIN`
goes with its first command, as Npgsql sends it, so a transaction that runs no command sends nothing. It lends
the connection until it is ended by `commitAsync` or `rollbackAsync`, and the compiler asks for one of them
before it is left at a normal exit.

| Signature | What it does |
|---|---|
| `async Result<long, DbError> executeAsync(ref this, read SqlText command, read CancellationToken token)` | Runs one command that gives no rows, as the connection does |
| `async Result<List<long>, DbError> executeBatchAsync(ref this, read List<SqlText> commands, read CancellationToken token)` | Runs the commands together, commands of the transaction |
| `async Result<List<T>, DbError> queryAsync<T>(...)`, `queryFirstAsync<T>(...)`, `queryValueAsync<T>(...)` | Read rows into the types of the program, as the connection's do |
| `DbReader reader(ref this, SqlText command)`, `batchReader(ref this, List<SqlText> commands)` | A reader of the rows of the command, or of the commands, which lends the transaction until it is last used |
| `DbTransaction begin(ref this)` | An inner transaction, a savepoint, made without waiting; it lends the transaction until it is ended |
| `async Result<void, DbError> commitAsync(this, read CancellationToken token)` | Ends it and keeps what it did; an inner one lets its savepoint go |
| `async Result<void, DbError> rollbackAsync(this, read CancellationToken token)` | Ends it and undoes what it did; an inner one goes back to its savepoint, and the transaction goes on |

```sg nocheck
async Result<void, DbError> order(ref DbConnection db, long item, long n, read CancellationToken token) {
    var tx = db.begin(DbTransactionOptions { isolation = DbIsolation.Serializable })   // nothing sent yet
    _ = try await tx.executeAsync($"update stock set count = count - {n} where item = {item}", token)
    _ = try await tx.executeAsync($"insert into lines (item, n) values ({item}, {n})", token)
    var note = tx.begin()                                                               // a savepoint
    match await note.executeAsync($"insert into notes values ({item})", token) {
        Ok(_) => try await note.commitAsync(token)
        Error(_) => try await note.rollbackAsync(token)                                 // the order goes on
    }
    try await tx.commitAsync(token)
    return Ok()
}
```

A transaction that an error ends, a `try` or a `return Error(...)`, is rolled back where it ends, an inner one back
to its savepoint: its [`disposeAsync`](../learn/book/07-ownership.md#an-end-that-waits-disposeasync) awaits the rollback before the function goes on, with
no token of the program's, within the connection's `commandTimeout`. So a transaction ends only in an async
function, and from a name. One whose commit fails while the database still holds it open, as SQLite does when
another connection reads the file, is rolled back at once. A rollback that fails is sent again before the next
command of the connection, and the database rolls back one that ends with its connection; a connection of a
source that still owes one is closed, not given back. The compiler refuses a transaction left open, and a command
run on its connection, or on a transaction an inner one lends, while it is used:

```sg error
async Result<void, DbError> pay(ref DbConnection db, long id, read CancellationToken token) {
    var tx = db.begin()
    _ = try await tx.executeAsync($"update orders set paid = true where id = {id}", token)
    return Ok()
}

void main() {}
```

```text
error: `tx` is not closed at this `return`, so the error its `commitAsync` or `rollbackAsync` gives would be lost
```

## `DbTransactionOptions` and `DbIsolation`

| Field | Default | What it is |
|---|---|---|
| `DbIsolation? isolation` | `null` | The level of isolation, or `null` for the database's own. A database that has not the level gives a stronger one, as SQL lets it: every level of SQLite is `Serializable` |
| `bool readOnly` | `false` | Whether the transaction only reads: the database refuses a command that writes |

`DbIsolation` is an open enum of the levels of SQL, from the weakest: `ReadUncommitted`, `ReadCommitted`,
`RepeatableRead` and `Serializable`. A later version may add one, so a `match` on it outside `std` ends with `_`.
It is written as SQL writes it, `repeatable read`.

## A transaction tried again

A transaction the database ends for a conflict with another, a failure of serialization or a deadlock, may work
when it is run again. `transactionAsync` runs `work` in a transaction begun with the options, and runs it again
when a command of it, or its commit, met a `Conflict` and `work` gave an error: five tries at most, with a pause
before each that grows from up to 10 ms to up to 80 ms, a random time so that two programs that met do not meet
again. `work` ends the transaction itself, as the compiler asks, and what it gives is what `transactionAsync`
gives: its value, or the error of the last try, which a cancelled token gives at once. A transaction that
committed is not run again, whatever it met before; one that an error ended is rolled back before
`transactionAsync` returns. Only what `work` does is run again, so what it does besides the database must bear
it.

```sg nocheck
Order order = try await db.transactionAsync<Order, AppError>(DbTransactionOptions { isolation = DbIsolation.Serializable }, tx => {
    long left = try await tx.queryValueAsync<long>($"select count from stock where item = {item}", token)
    if left < n {
        return Error(AppError.TooLow(left))
    }
    _ = try await tx.executeAsync($"update stock set count = count - {n} where item = {item}", token)
    try await tx.commitAsync(token)
    return Ok(Order { item = item, n = n })
}, token)
```

The error of `work` is the program's own, `AppError` here, into which `try` turns a `DbError`; the conflict is
seen by the connection, whatever error `work` turned it into. The types are written after the name of the call
when the lambda begins with a `try`, which has to know them.

## A batch

Commands sent together, in one trip to the database where the driver can, as ADO.NET's `DbBatch` and
PostgreSQL's pipeline send them: what a small command costs most is the time of its trip, and a batch pays it
once. A batch is a `List<SqlText>`, each command with its values apart as one alone has them; the same text with
other values is the same command, which a driver that prepares its statements prepares once.

`executeBatchAsync` runs the commands in their order and gives how many rows each changed. Out of a transaction
they run in one of their own, all or none, as a pipeline of PostgreSQL with one sync runs them; in a transaction
they are commands of it, which it keeps or not. The first command that fails ends the batch, those after it do
not run, and its error says which it was: `DbFailure.command` is its place in the list, counted from 0. An error
of the end of the batch, a commit the database refused, is of no command, and `command` is `null`. The batch
ends within one `commandTimeout`, as one command does, and a cancelled token stops it as it stops one; a list
with no command sends nothing.

```sg nocheck
async Result<void, DbError> hire(ref DbConnection db, read List<Job> jobs, read CancellationToken token) {
    var commands = List<SqlText>()
    for job in read jobs {
        commands.add($"insert into jobs (title, salary) values ({job.title}, {job.salary})")
    }
    commands.add($"update teams set size = size + {jobs.length()} where id = {7}")
    match await db.executeBatchAsync(commands, token) {
        Ok(changed) => print($"changed: {changed}")
        Error(Constraint(failure)) => print($"command {failure.command ?? -1} refused: {failure}")
        Error(e) => return Error(e)
    }
    return Ok()
}
```

```text
changed: [1, 1, 1]
```

`batchReader` reads the rows of the commands, a result for each, which `nextResultAsync` goes to in turn; a
command that gives no rows has a result with none. A reader left before its last result has the rest of the
batch run all the same, before the next command, as a database on the network runs it whole.

A driver that cannot send commands together, whose `batchAsync` keeps its body, has them run one at a time by
`std`: `executeBatchAsync` in a transaction of their own when none is open, and `batchReader` each when its
result is reached, alone, so a batch that changes rows runs with `executeBatchAsync`.

## Reading a value as a type

A value is read by the model of the fields (`IDecodable`), as JSON reads it, so an enum or a type of the program,
an `Email` or a `Money`, reads itself from a column with nothing written for the database. A value is read only by
a type that holds it as it is: nothing is turned into another kind, and a number its type does not hold is an
error, never one cut or rounded. What a command writes as its text, a `Duration` or a `DateTimeOffset`, is read
back from it, as a format people read gives it.

| The type asked for | What it reads |
|---|---|
| A whole number of any size | An `Integer` it holds; one it does not is `OutOfRange` |
| `double`, `float` | A `Real`, and an `Integer` it holds exactly, up to 2^53 for a `double`; a `float` reads only a value it holds exactly |
| `decimal` | A `Decimal`, an `Integer`, a `Text` that writes a number, as `decimal.parse` reads it, and a `Real` as `(decimal)x` makes one, by its shortest digits. A number a `decimal` does not hold, a digit other than 0 past the 28th after the point among them, is `OutOfRange`, never rounded; a text that writes no number is `InvalidText` |
| [`Uuid`](uuid.md) | A `Uuid`, a `Text` of RFC 9562 in either case, and 16 `Bytes` in the order of the text; other bytes are `WrongLength`, and a text that is not one `InvalidText`. The bytes of .NET's `Guid.ToByteArray()` give another UUID, with no error ([UUIDs](uuid.md#in-json-and-in-a-database)) |
| `bool` | A `Bool`, and an `Integer` 0 or 1, as a database with no `bool` of its own keeps one and as Go's `database/sql` reads it; another number is `OutOfRange` |
| `string`, `char` | A `Text`; a `char` a text of one character |
| `List<byte>` | `Bytes` |
| `DateTime`, `DateTimeOffset` | A `Time`, which a `DateTimeOffset` reads at `+00:00`, and a `Text` in RFC 3339, at its offset, a space in the place of the `T` too, as SQL writes a moment; a text with no offset from UTC is `InvalidText`, since what it means is not written |
| [`Date`](time.md#date) | A `Date`, and a `Text` written `2026-12-20`, as SQLite's `date()` writes one; another text is `InvalidText`, and a year 0 `OutOfRange`. A `Time` is not a day: which day a moment is depends on the place, which the program says with `get<DateTimeOffset>(i).date()` or `get<DateTime>(i).date()` |
| [`TimeOfDay`](time.md#timeofday) | A `TimeOfDay`, and a `Text` written `09:30:05`, with a part of a second or none, or `09:30`, as SQLite's `time()` writes one; another text, `24:00:00` too, is `InvalidText`. A `Time` is not a time of day, which depends on the place as a day does: `get<DateTimeOffset>(i).timeOfDay()` |
| `Duration` | A `Text` as a `Duration` writes itself, `1m30s`; a whole number, of no known unit, is not one |
| An enum | A `Text` of the name of a variant, as it is written or in snake_case, in any case (`OnHold`, `on_hold`, `ONHOLD`), or an `Integer` of its number |
| `T?` | `Null` as `null`, and any other value as a `T` |
| A type of a database's own kind | `Other` of the kind it names ([below](#a-kind-of-a-database-of-its-own)) |
| A struct | The whole row |

A struct is read from the whole row by `row<T>`, `queryAsync<T>` and `queryFirstAsync<T>`: each column goes to the
field of its name, as the field is written or in snake_case, whatever the case of the letters, since a database
gives a name written without quotes in its own case (`nickName` takes `nick_name`, `NICK_NAME` or `nickname`). A
column with no field is passed over; a field with no column takes its default, is `null` when it is a `T?`, and is
an error that names it otherwise. `queryAsync<T>` finds the field of each column once for the command. A struct
that borrows its texts from the row is not read so, since what a function gives back is a value of its own;
`getText` reads a text with no copy.

```sg nocheck
enum Status : IEncodable, IDecodable {
    Open
    OnHold
    Closed
}

struct Person : IDecodable {
    string email
    Status status
    long? age
    string nickName = "none"
}

async Result<void, DbError> people(ref DbConnection db, read CancellationToken token) {
    List<Person> found = try await db.queryAsync<Person>($"select email, status, age, nick_name from people", token)
    Person? ada = try await db.queryFirstAsync<Person>($"select email, status from people where email = {"ada@example.com"}", token)
    long count = try await db.queryValueAsync<long>($"select count(*) from people", token)

    var rows = db.reader($"select email, age from people")
    while try await rows.nextAsync(token) {
        var email = try rows.getText(0)
        long? age = try rows.get<long?>(1)
        print($"{email}: {age ?? -1}")
    }
    match await db.queryValueAsync<byte>($"select 300", token) {
        Ok(value) => print(value)
        Error(e) => print(e)
    }
    return Ok()
}
```

What a value could not be read as is the error `Read`, with a [`DbReadFailure`](#dbreadfailure): the last `match`
above prints `the column 300 holds 300, which a byte does not hold`, the name SQLite gives the column being its
text.

SQLite has no decimal of its own: a `decimal` goes to it as its text, `12.50`, and a column that keeps one is
declared `TEXT`. A column declared `numeric` or `decimal(10, 2)` makes of that text a `REAL`, `12.5`, or an
`INTEGER` where it is whole, and a number of more than 17 digits loses the rest; the `decimal` read back is then
that `REAL`'s.

## `DbValue`

A value of a column, or of a parameter: an open union, so a `match` on it outside `std` ends with `_`.

| Variant | What it holds |
|---|---|
| `Null` | No value |
| `Integer(long value)` | A whole number |
| `Real(double value)` | A number with a fraction |
| `Decimal(decimal value)` | A number of decimal digits: PostgreSQL's `numeric`, SQL Server's `decimal` |
| `Uuid(Uuid value)` | A [UUID](uuid.md): PostgreSQL's `uuid`, SQL Server's `uniqueidentifier` |
| `Text(string value)` | A text |
| `Bytes(List<byte> value)` | Bytes as they are |
| `Bool(bool value)` | `true` or `false` |
| `Time(DateTime value)` | A moment |
| `Date(Date value)` | A [day](time.md#date) without its time: PostgreSQL's and SQL Server's `date` |
| `TimeOfDay(TimeOfDay value)` | A [time of day](time.md#timeofday): PostgreSQL's and SQL Server's `time` |
| `Other(DbOther value)` | A value of a kind the database has of its own and no variant here is: PostgreSQL's `inet` or `int4range`, SQL Server's `hierarchyid` |

It is `IClonable`, and `IFormattable`: `print` writes `null`, the number, a decimal with its digits, a UUID as its
text, `true`, the text itself, `3 bytes` for bytes, a moment in RFC 3339, a day as `2026-12-20`, a time of day as
`09:30:05`, and the text of a kind of the database's own. It is `IEncodable` as what it carries:
written into a `$"..."` of a `SqlText` it is the parameter it holds, and JSON writes the value itself. A `match`
reads what it carries:

```sg
long salary(read DbValue value) {
    match value {
        Integer(amount) => return amount
        Real(amount) => return (long)amount
        _ => return 0
    }
}

void main() {
    print(salary(DbValue.Integer(90000)))
    print(salary(DbValue.Null))
    print(DbValue.Bytes(List<byte> { 1, 2, 3 }))
    print(DbValue.Time(DateTime.fromUnixSeconds(0)))
}
```

```text
90000
0
3 bytes
1970-01-01T00:00:00Z
```

## A kind of a database of its own

A driver gives a value of a kind its database has, and `DbValue` has not, as `Other`: a `DbOther` with the name the
database gives the kind and its text, which every database has for its kinds.

| Field | What it holds |
|---|---|
| `string type` | The name of the kind, as the database names it: `inet`, `int4range`, `hierarchyid` |
| `string text` | The value as the database writes it as a text: `10.0.0.0/24` |

A type of the driver's package reads and writes the kind by that name, with `writeNamed` and `readNamed` of the
[model of the fields](encoding.md). So a column of that kind is read by the type and by nothing else, a text is not
read as one, and the type goes into a command as a parameter of its kind. A format that has no kind of the name,
JSON, writes its text, and a database that has none, SQLite, takes it as a text.

The PostgreSQL of the example asks the server once on each connection which kind a name is, and keeps the answer as
long as the connection is open, in a pool from one owner to the next. A program that changes `search_path`, one with
a schema for each customer, names such a kind with its schema, `shop.mood`: another schema may have a `mood` too, and
the server refuses a value of the wrong one.

It asks for the name of a kind it reads too, when the program or an extension made it, as `mood` is: the server sends
only a number. Before the command of a reader it asks for the name once it knows the columns, and the rows come one
by one. Nothing can be asked while a command runs, so the first answer with such a kind in it that a list or a batch
gets on a connection is read to its end, all its rows in memory, before the program has the first row. `jsonb`,
`integer[]`, `interval` and the other kinds the server has of its own it knows by name.

```sg
// As the package of a driver of PostgreSQL writes it.
struct Inet : IEncodable, IDecodable, IFormattable {
    string text

    public void encode<E>(read this, ref E to) where E : IEncoder {
        to.writeNamed("inet", this.text)
    }

    public Result<Inet, DecodeError> decode<D>(ref D from) where D : IDecoder {
        return Ok(Inet { text = try from.readNamed("inet") })
    }

    public void format(read this, ref Formatter f) {
        f.write(this.text)
    }
}

void main() {
    var office = Inet { text = "10.0.0.0/24" }
    SqlText command = $"insert into hosts values ({office})"
    match command.values()[0] {
        Other(value) => print($"{value.type}: {value.text}")
        _ => print("a value of another kind")
    }
    print(Json.encode(office) ?? "")
}
```

```text
inet: 10.0.0.0/24
"10.0.0.0/24"
```

## `DbFailure`

What the database said when it refused. A [`DbError`](#dberror) holds it as a `DbFailure*`, and a program reads its
fields from there: `failure.code`. A driver makes one with `new DbFailure { ... }` and what its database gives, so a
field a later version adds takes its default there.

| Field | What it holds |
|---|---|
| `string message` | The database's own words |
| `string code = ""` | Its code: the SQLSTATE of PostgreSQL and of most others, `23505` for a unique key; the extended code of SQLite, `2067` |
| `string? rule = null` | The name of the rule that refused a row: a unique key, a foreign key, a check |
| `string? table = null`, `string? column = null` | The table and the column, when the database names them |
| `bool transient = false` | Whether the same command may work when it is tried again |
| `nint? command = null` | The place of the command of a [batch](#a-batch) the failure is of, counted from 0, which `std` writes; `null` for a command run alone, and for the end of a batch |

`isTransient()` gives `transient`, and `print` writes the message.

## `DbError`

An open union, the same for every driver: a `match` on it outside `std` ends with `_`.

| Variant | When |
|---|---|
| `NoDriver(string scheme)` | No driver given to `openAsync` takes the address: what stands before its first `:`, or the empty text when that is not a letter and then letters, digits, `+`, `-` and `.`. The address, which may hold a password, is in no part of the error |
| `CannotConnect(DbFailure* failure)` | The database could not be reached, or refused the connection |
| `Statement(DbFailure* failure)` | The command could not run: its text, a value, or what it met while it ran |
| `Constraint(DbFailure* failure)` | A rule of a table refused a row: a unique key, a foreign key, a `not null`, a check |
| `Conflict(DbFailure* failure)` | The database ended the command for a conflict with another, which a second try may not meet: a failure of serialization, a deadlock, a database another connection holds |
| `Cancelled` | The token was cancelled before the command ended |
| `PoolTimeout` | No connection of a pool came free in time |
| `Lost(DbFailure* failure)` | The connection broke while it was used |
| `Io(IoError cause)` | The system failed under the driver: a full disk, an error of a file |
| `Read(DbReadFailure* failure)` | A value of a row could not be read as the type asked for: a column of another kind, a null where the type is not a `T?`, a number its type does not hold, a field of a struct with no column |

A program turns a `Constraint` with the name of its rule into the answer it means, a 409 for a duplicate, and
answers 500 for the rest with nothing of it in the answer.

## `DbReadFailure`

What a value of a row could not be read as, a `DbReadFailure*` in the [`DbError`](#dberror). `print` writes the
message.

| Field | What it holds |
|---|---|
| `string column` | The name of the column, or of the field of a struct that no column is named for |
| `DecodeError code` | `WrongKind`, `Null`, `OutOfRange`, `UnknownVariant`, `Missing`, or the code a type's own `decode` gave |
| `string message` | Words that tell both: `the column salary holds a text, read as a long`, `the field email of Person has no column` |

## `IDriver` and `IConnection`, and writing a driver

| Signature | What it does |
|---|---|
| `read string scheme(read this)` | What stands before the first `:` of the addresses the driver takes |
| `async Result<IConnection*, DbError> openAsync(read this, read string address, read CancellationToken token)` | Opens the database at the address, which is given whole. A [`DbSource`](#dbsource) calls it in a task of its own, with a token that is cancelled after `commandTimeout` or when the source ends |

`IConnection` runs one command at a time, and the rows of a query are read on it:

| Signature | What it does |
|---|---|
| `async Result<long, DbError> executeAsync(ref this, read SqlText command, read CancellationToken token)` | Runs one command that gives no rows, and gives how many rows it changed |
| `async Result<void, DbError> queryAsync(ref this, read SqlText command, read CancellationToken token)` | Runs a command that gives rows, read by the calls below until the next command |
| `async Result<void, DbError> streamAsync(ref this, read SqlText command, read CancellationToken token)` | As `queryAsync`, for a command whose rows a [`DbReader`](#dbreader) reads one after the other. There may be very many, so a driver that has each of them cost less by asking the database something before the command runs does so here. Its body calls `queryAsync`, so a driver with nothing to ask does not write it |
| `async Result<bool, DbError> nextAsync(ref this, read CancellationToken token)` | Goes to the next row of the query; `false` after the last one, at every call |
| `async Result<bool, DbError> nextResultAsync(ref this, read CancellationToken token)` | Goes to the next result of a query that gives several, or of the next command of a batch; `false` when there is none, and the command has ended. The rows of the result before left unread are let go of. It has a body that reads them and gives `false`, so a driver whose commands give one result does not write it |
| `async Result<bool, DbError> batchAsync(ref this, read List<SqlText> commands, read CancellationToken token)` | Sends the commands together, never none, and stands at the result of the first. Its body gives `false`, so a driver that cannot does not write it, and `std` runs them one at a time |
| `long changed(read this)` | How many rows the command of the result read now changed, as `executeAsync` gives it, known once its rows are read. Its body gives 0 |
| `nint columns(read this)`, `read string name(read this, nint column)` | The columns of the query |
| `read DbValue value(read this, nint column)` | A value of the row `nextAsync` stopped at, lent until the next call; a panic when there is no such row |
| `async Result<void, DbError> beginAsync(ref this, read DbTransactionOptions options, read CancellationToken token)` | Begins a transaction, a level of isolation the database has not given as a stronger one; `std` calls it with the first command of a transaction, never while one is open |
| `async Result<void, DbError> commitAsync(ref this, read CancellationToken token)`, `rollbackAsync(...)` | End the transaction. Their bodies send `commit` and `rollback`; a rollback with no transaction open does nothing, so a driver whose database refuses it there writes its own |
| `async Result<void, DbError> savepointAsync(ref this, read string name, read CancellationToken token)`, `rollbackToAsync(...)`, `releaseAsync(...)` | The savepoint of an inner transaction, named by `std`; their bodies send `savepoint`, `rollback to savepoint` and `release savepoint` |
| `bool isValid(read this)` | Whether the connection can still be used: a source asks before it gives one again, and closes one that cannot. Its body gives `true`, so a driver that does not know does not write it |
| `bool isAtRest(read this)` | Whether nothing of the commands it ran goes on, known without asking the database: no row or result left to read, no batch to end, no transaction open, one begun by the text of a command among them. A source asks when a connection comes back, and closes one that is not at rest. Its body gives `true`, for a driver whose connections always are |
| `async Result<void, DbError> resetAsync(ref this, read CancellationToken token)` | Puts the session back as the connection opened it, before the first command of one a source gives again. Its body does nothing |
| `async Result<void, DbError> closeAsync(this)` | Ends the connection, and says whether it ended cleanly |

A driver is two types, one for each interface. This one keeps a list of notes: `executeAsync` adds the values of
the command, and a query gives them back, one to a row.

```sg
struct NotesDriver : IDriver {
    public read string scheme(read this) {
        return "notes"
    }

    public async Result<IConnection*, DbError> openAsync(read this, read string address, read CancellationToken token) {
        return Ok(new Notes { lines = List<DbValue>(), rows = List<DbValue>(), at = -1 })
    }
}

struct Notes : IConnection {
    List<DbValue> lines
    List<DbValue> rows
    nint at

    public async Result<long, DbError> executeAsync(ref this, read SqlText command, read CancellationToken token) {
        if token.isCancelled() {
            return Error(DbError.Cancelled)
        }
        if command.values().length() != 1 {
            return Error(DbError.Statement(new DbFailure { message = $"a note is one value, {command.values().length()} were given".toString() }))
        }
        this.lines.add(command.values()[0].clone())
        return Ok(1)
    }

    // A list of notes has no transaction: each note is kept as it is added.
    public async Result<void, DbError> beginAsync(ref this, read DbTransactionOptions options, read CancellationToken token) {
        return Ok()
    }

    public async Result<void, DbError> queryAsync(ref this, read SqlText command, read CancellationToken token) {
        this.rows = this.lines.clone()
        this.at = -1
        return Ok()
    }

    public async Result<bool, DbError> nextAsync(ref this, read CancellationToken token) {
        if this.at + 1 >= this.rows.length() {
            this.at = this.rows.length()
            return Ok(false)
        }
        this.at += 1
        return Ok(true)
    }

    public nint columns(read this) {
        return 1
    }

    public read string name(read this, nint column) {
        return "note"
    }

    public read DbValue value(read this, nint column) {
        return this.rows[this.at]
    }

    public async Result<void, DbError> closeAsync(this) {
        return Ok()
    }
}

async Result<void, DbError> main() {
    var token = CancellationToken.None
    var drivers = List<IDriver*> { new NotesDriver {} }
    var db = try await Sql.openAsync(drivers, "notes:mine", token)
    _ = try await db.executeAsync($"add {"buy tea"}", token)
    _ = try await db.executeAsync($"add {42}", token)
    var rows = db.reader($"all")
    while try await rows.nextAsync(token) {
        print($"{rows.name(0)}: {rows.value(0)}")
    }
    match await db.executeAsync($"add", token) {
        Ok(_) => print("added")
        Error(e) => print(e)
    }
    match await Sql.openAsync(drivers, "postgres://localhost/notes", token) {
        Ok(_) => print("opened")
        Error(e) => print(e)
    }
    return Ok()
}
```

```text
note: buy tea
note: 42
a note is one value, 0 were given
no driver for the scheme postgres
```

What a driver keeps to:

- `IDriver` and `IConnection` are `ISendable`. A driver that holds a pointer of C says that it is safe in
  another task with `: unsafe ISendable`, and makes it so; one task uses a connection at a time.
- It reads `pieces()` and `values()` of a command and writes a place of its own between each two pieces, `?1`
  for SQLite, `$1` for PostgreSQL, so that nothing written in the text is taken for a value; a place written in
  the text itself is refused. The command is only read: a driver that keeps a value copies it with `clone()`.
- A cancelled token gives `DbError.Cancelled`; a driver whose database can stop a command asks it to. The token
  is cancelled by the program's and by `commandTimeout`, so a driver sets no time limit of its own.
- A database that says at once that another connection holds what a command needs may be waited for a while: the
  SQLite of the example opens each connection with a wait of five seconds, which `pragma busy_timeout` changes, `0`
  for none. The wait is inside the call of C: it holds its thread, and neither the token nor `commandTimeout` ends it.
- The rows of a query left unread are let go of before the next command, and `value` lends a value until the
  next `nextAsync`, so a driver keeps the values of the row it stands at.
- A failure of the database is a `DbFailure` with its code, and `Conflict` with `transient` where a second try
  may work: `transactionAsync` runs a transaction again on it.
- A transaction is begun by `beginAsync` alone, with what its database writes for the options: the SQLite of
  the example sends `begin deferred`, as SQLite begins one, and sets `query_only` until a transaction that only
  reads ends. Its end and its savepoints are standard SQL, so a driver writes them only where its database
  writes them otherwise. A begin that fails may have begun all the same, its answer cancelled or lost, so a
  rollback goes before the next command: a rollback with no transaction open does nothing.
- A value of a kind its database has and `DbValue` has not is `Other`, named as the database names the kind;
  one given in a command that its database has not is written as its text.
- A database that keeps no `bool`, moment, day or time of day of its own has them read by the type a column was
  declared with, where the driver can: the SQLite of the example gives a `Bool` for the 1 and the 0 of a column
  declared `boolean`, a `Time` for a moment written in one declared `datetime` or `timestamp`, as mattn's driver
  of Go does, a `Date` for a day written in one declared `date`, and a `TimeOfDay` for a time written in one
  declared `time`. Any other value is given as it is.
- A batch gives a result for each command, and `false` after the last, once the batch has ended: out of a
  transaction it ran in one of its own, all or none, and an error of that end is the last call's. An error of a
  command is given by the call that reaches its result, and the commands after it do not run; a batch left
  before its last result runs whole before the next command. The memory driver of the example runs a batch as
  it is sent, the SQLite one each command when its result is reached, and the PostgreSQL one sends it in
  libpq's pipeline mode, with one sync after the last command; it refuses a `COPY` there before any goes, and
  writes its place in `DbFailure.command`, which `std` leaves as it is.
- A driver prepares a statement itself the first time a connection runs it, and runs it by its name after,
  so that its database parses it once; the contract has no method for it. A connection keeps 256, the one used
  least long ago let go of past that, and a driver made with `statements = 0` keeps none, for a proxy in front of
  the database that keeps no statement of a session: `new PostgresDriver { statements = 0 }`. The PostgreSQL of
  the example prepares each command with values, each `select` without any, and each of a batch, in the same trip
  as its first run, or for a reader in the one before, by its text and the kinds of its values. One the server says
  changed with its table, a column added to what a `select *` reads, or is gone, is prepared again: out of a
  transaction its command is sent again, once, and in one the error is the command's, as the server has ended the
  transaction. The SQLite one keeps each text of one statement.
- A driver may ask for the rows in the form that costs its database the least, where each value is the one the
  other form gives. The PostgreSQL of the example reads the first rows of a statement from the texts the server
  writes, and from the second run on from the server's own bytes, where it knows the kind of each column. A reader
  may read millions of rows in one run, so `streamAsync` has the server asked what the columns of a statement are
  before the statement first runs on a connection, in a trip of its own, and its rows come as bytes from the start.
- A connection says with `isAtRest` that nothing of its commands goes on, so that a source keeps it: once the rows
  of a command of one result were read to their end, and after an error of the database. So a driver reads the
  whole answer with the last row, and what is left of it after an error. The SQLite of the example says it when no
  statement is read, no batch goes on and SQLite is out of a transaction; the PostgreSQL one when it owes no answer
  and libpq says that no transaction is open.
- A connection whose database is gone says so with `isValid`, so that a source does not give it again. It is asked
  at every use, so it makes no trip: the PostgreSQL of the example reads from the socket what has come, which finds
  a connection the server closed. One whose database keeps a session puts it back with `resetAsync`, then or in
  the trip of the command that follows. A statement prepared is no state of the session, and stays: the PostgreSQL
  of the example lets go of what `discard all` does but for its statements, and sets again what it set as it opened,
  its zone and its formats, in a transaction that goes before the command in the same trip. The command runs only
  when that was done, and one that fails does not undo it.
