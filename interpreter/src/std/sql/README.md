# sql

The module `std.sql`, inside the language's own module (see [`std`](../README.md)). What a program uses to reach a
database, and the two contracts a driver writes, in two layers as Go's `database/sql` over its `driver`: a program
runs a `SqlText` on a `DbConnection`, reads rows with a `DbReader`, groups commands in a `DbTransaction` and takes
its connections from a pool, a `DbSource`, and a driver writes `IDriver` and `IConnection`. Every call that reaches
the database is async, takes a token and ends within the connection's `commandTimeout`. A row
is read as the types of the program, a column by `get<T>` and a whole row into a struct, through the model of the
fields. A transaction cannot be left open, an inner one is a savepoint, one an error ended is rolled back where it
ends, by its `disposeAsync`, and `transactionAsync` runs one again that a conflict ended. A batch, a
`List<SqlText>`, goes in one trip where the driver can, all or none out of a transaction, and `std` runs its
commands one at a time for a driver that cannot. A source gives each task
a connection of its pool and takes it back when its owner ends, clean, or closes it. Code written against it runs
on every driver, and a test gives it a driver that keeps its tables in memory.

Types: `Sql`, `SqlText`, `DbConnection`, `DbSource`, `DbSourceOptions`, `DbSourceStats`, `DbReader`,
`DbTransaction`, `DbTransactionOptions`, `DbIsolation`, `DbValue`, `DbOther`, `DbFailure`, `DbReadFailure`,
`DbError`, `IDriver`, `IConnection`.
Every method, with a program that runs: [Databases](https://sg-lang.org/library/sql) on the site.

| File | What it holds |
|---|---|
| `sql.sg` | `DbValue`, `DbOther`, `DbFailure`, `DbError`, `DbReadFailure`, the two contracts, `DbConnection`, `DbTransaction` with its options and the levels of isolation, `DbReader` and `Sql.openAsync`; the connection counts the levels of a transaction open, begun and kept, and makes them the same before each command, and runs a batch through its driver or one command at a time, writing the place of the command that failed |
| `pool.sg` | `DbSource`, its options and its stats, and the pool under its lock: the idle connections, the given back last at the end, what is open, and the line of the tasks that wait, each told alone when its turn comes (choice 4508); `openAsync` opens the first connection at once and `create` none (choice 4518); a connection is opened by a task of the pool, `dbOpenAsync`, which goes on when the task that asked gives up (choice 4514); `idle`, `life` and `min` are looked at when a connection is taken or given back |
| `text.sg` | `SqlText`, a command made from a `$"..."`, and how a value of the program becomes a parameter |
| `read.sg` | The decoder of a row: a column read as the type asked for, never turned into another kind, and a row into a struct by the names of its columns |

## Naming its types

The types are seen from every file of a program, with no `require` line and no `use` line
(see [`std`](../README.md#naming-a-type)).

The module holds no driver. A driver is a package or a module of its own with a type that implements `IDriver`;
SG has no globals, so none registers itself, and the program gives `Sql.openAsync`, `DbSource.openAsync` or
`DbSource.create` the drivers it has.

## An example

```sg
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
        string job = try rows.get<string>(0)
        long? salary = try rows.get<long?>(1)
        print($"{job}: {salary ?? 0}")
    }
    List<Job> jobs = try await db.queryAsync<Job>($"select title, salary from jobs", token)
    return Ok()
}

struct Job : IDecodable {
    string title
    long? salary
}
```

`sqlite` and `memory` are two drivers of [`interpreter/examples/sql`](../../../examples/sql/main.sg), each a module
of that program: SQLite through its library of C, and tables kept in memory that know a few statements, a
transaction and its savepoints among them. A third,
`wire`, sends the commands of a connection over a socket to a server in a task of its own, which runs them on
another driver, so that a command waits and a token cancels it on the wire. They are examples of a driver, not
packages; the tests there run the same checks on the three.
[`interpreter/examples/postgres`](../../../examples/postgres/postgres/postgres.sg) is a driver of PostgreSQL through
libpq, an example too, which waits for libpq's socket with `SystemSocket.waitAsync`; its tests run against the
server whose address is in `SG_TEST_POSTGRES`, in the job `postgres` of the Linux workflow against PostgreSQL 15
and 19.

## Writing a driver

- `IDriver.scheme()` gives what stands before the first `:` of the addresses the driver takes; its `openAsync` is
  given the whole address and gives `DbError.CannotConnect` when it cannot reach the database.
- `IConnection` and `IDriver` are `ISendable`: a connection may be given to another task, and one task uses it at a
  time. A driver that holds a pointer of C says that it is safe there with `: unsafe ISendable`, and makes it so.
- A command is a `SqlText`: the driver reads `pieces()` and `values()` and writes its own place between each two
  pieces, `?1` for SQLite, `$1` for PostgreSQL; a place written in the text itself is refused. The command is only
  read: a driver that keeps a value copies it (`value.clone()`).
- `executeAsync` runs a command that gives no rows; `queryAsync` runs one that gives rows, read by `nextAsync`,
  `columns`, `name` and `value` until the next command, which lets go of the rows left unread. A command that gives
  several results moves to the next by `nextResultAsync`, which lets go of the rows left unread; its body reads them
  and gives `false`, for a driver of one result.
- `streamAsync` is `queryAsync` for a command whose rows a `DbReader` reads one after the other, of which there may be
  very many (choice 4690); its body calls `queryAsync`. The PostgreSQL of the example has the server asked there what
  the columns of a statement are before it first runs, so that all its rows come as the server's own bytes.
- `value(column)` lends a value until the next `nextAsync`, so a driver keeps the values of the row it stands at; it
  panics when there is no row or no such column.
- A cancelled token gives `DbError.Cancelled`, and a failure of the database a `new DbFailure` with its code,
  `Conflict` and `transient` where a second try may work, on which `transactionAsync` runs a transaction again. `std` gives
  the driver a token that `commandTimeout` cancels too, so a driver sets no time limit of its own.
- `isValid()` says whether a connection can still be used, which a source asks before it gives one again, so it makes
  no trip: the PostgreSQL of the example reads what has come to its socket (choice 4513). Its body gives `true`. `isAtRest()` says whether nothing of its commands goes on, no row or result left to read, no batch to
  end and no transaction open, one begun by the text of a command among them: a source closes a connection that
  comes back otherwise (choice 4024). It is `true` once `nextAsync` said that the rows of a command of one result
  ended, and after an error of the database, so a driver reads the whole answer by then; its body gives `true`.
  `queryAsync`, `queryFirstAsync` and `queryValueAsync` end their command before they return. `resetAsync` puts the session back as the connection opened it, before the first command of one a
  source gives again, so that what one owner set does not reach the next; its body does nothing. A driver may
  only note it there and send it with that command: the PostgreSQL of the example puts a transaction before it in
  the same trip (choice 4665), of what `discard all` does but for letting go of the statements prepared, and of
  what it set as it opened. A driver that does so runs the command only in a session put back, and keeps it put
  back when the command fails. A statement a driver prepared is no state of the session, and stays: a driver
  prepares each by itself the first time a connection runs it, and the contract has no method for it.
- `beginAsync` begins a transaction with what its database writes for the options, a level it has not given as a
  stronger one; `std` calls it only when no transaction is open. `commitAsync`, `rollbackAsync` and the three of a
  savepoint have bodies of standard SQL; a rollback with no transaction open does nothing, so a driver whose
  database refuses it there writes its own, as the SQLite of the example does.
- A kind the database has and `DbValue` has not is `DbValue.Other`, a `DbOther` of the kind's name and its text; the
  driver's package writes the type that reads and writes it by that name (`writeNamed`, `readNamed`). A driver does
  not turn values into other kinds: reading as the type asked for is the work of `std`.
- A `decimal` is `DbValue.Decimal` (choice 3902): a driver whose database has a decimal of its own gives it so, and
  one whose database has none, SQLite, binds its text. A row reads a `decimal` from a `Decimal`, an `Integer`, a
  `Text` that writes a number and a `Real`, never rounded (`read.sg`, `decimalOf`).
- A `Uuid` is `DbValue.Uuid` (choices 3912 to 3914): a driver whose database has a UUID of its own gives it so, and
  the SQLite of the example binds its text in small letters. A row reads a `Uuid` from a `Uuid`, a `Text` in either
  case and 16 `Bytes` in the order of the text alone, the bytes of .NET's `Guid.ToByteArray()` giving another UUID
  (`read.sg`, `uuidOf`).
- A `Date` is `DbValue.Date` (choice 3928): a driver whose database has a day of its own gives it so, and the SQLite
  of the example binds its text, `2026-12-20`, and gives a `Date` for that text in a column declared `date`. A row
  reads a `Date` from a `Date` and from that text, never from a moment, whose day depends on the place (`read.sg`,
  `dateOf`).
- A `TimeOfDay` is `DbValue.TimeOfDay` (choice 3928), as a `Date` is: the SQLite of the example binds its text,
  `09:30:05`, and gives a `TimeOfDay` for that text in a column declared `time`. A row reads one from a `TimeOfDay`
  and from its text, `09:30` too, never from a moment (`read.sg`, `timeOfDayOf`).

## Tests

`interpreter/tests/std/sql/ok_sql.sg` runs the module with a driver of a few dozen lines, every kind of value a
command takes, each read back as a type or as the error that names its column, and every error; the `error_sql_*`
and `panic_sql_*` cases beside it are what the compiler and the module refuse. `cargo test` in `interpreter/` runs them interpreted and compiled. What a driver that holds a
database does (every kind of value there and back, the errors with their codes, a reader left early, a connection
in another task, a token cancelled while a command waits on the wire, a column read as each type, rows into
structs, several results, a source and its pool) is tested on the three drivers by `sg test
interpreter/examples/sql`. `ok_sql_pool.sg` tests the pool on a driver of the test: what is taken, given back,
waited for, reset and closed, and when. `ok_sql_pool_line.sg` tests the line of the tasks that wait: its order, one
that gives up, a connection closed as it comes back, one that cannot be opened, and one given just as a wait ends.
`ok_sql_pool_opening.sg`, `ok_sql_pool_patience.sg` and `panic_task_group_sql_pool_opening.sg` test the connections it opens:
one whose task gave up, one refused, one that a connection given back overtakes, a source that ends meanwhile, one
that hangs, and a driver that panics.
