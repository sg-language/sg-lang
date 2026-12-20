# sql

The module `std.sql`, inside the language's own module (see [`std`](../README.md)). What a program uses to reach a
database, and the two contracts a driver writes, in two layers as Go's `database/sql` over its `driver`: a program
runs a `SqlText` on a `DbConnection` and reads rows with a `DbReader`, and a driver writes `IDriver` and
`IConnection`. Every call that reaches the database is async and takes a token. Code written against it runs on
every driver, and a test gives it a driver that keeps its tables in memory.

Types: `Sql`, `SqlText`, `DbConnection`, `DbReader`, `DbValue`, `DbFailure`, `DbError`, `IDriver`, `IConnection`.
Every method, with a program that runs: [Databases](https://sg-lang.org/library/sql) on the site.

| File | What it holds |
|---|---|
| `sql.sg` | `DbValue`, `DbFailure`, `DbError`, the two contracts, `DbConnection`, `DbReader` and `Sql.openAsync` |
| `text.sg` | `SqlText`, a command made from a `$"..."`, and how a value of the program becomes a parameter |

## Naming its types

The types are seen from every file of a program, with no `require` line and no `use` line
(see [`std`](../README.md#naming-a-type)).

The module holds no driver. A driver is a package or a module of its own with a type that implements `IDriver`;
SG has no globals, so none registers itself, and the program gives `Sql.openAsync` the drivers it has.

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
        print($"{rows.value(0)}: {rows.value(1)}")
    }
    return Ok()
}
```

`sqlite` and `memory` are two drivers of [`interpreter/examples/sql`](../../../examples/sql/main.sg), each a module
of that program: SQLite through its library of C, and tables kept in memory that know four statements. A third,
`wire`, sends the commands of a connection over a socket to a server in a task of its own, which runs them on
another driver, so that a command waits and a token cancels it on the wire. They are examples of a driver, not
packages; the tests there run the same checks on the three.

## Writing a driver

- `IDriver.scheme()` gives what stands before the first `:` of the addresses the driver takes; its `openAsync` is
  given the whole address and gives `DbError.CannotConnect` when it cannot reach the database.
- `IConnection` and `IDriver` are `ISendable`: a connection may be given to another task, and one task uses it at a
  time. A driver that holds a pointer of C says that it is safe there with `: unsafe ISendable`, and makes it so.
- A command is a `SqlText`: the driver reads `pieces()` and `values()` and writes its own place between each two
  pieces, `?1` for SQLite, `$1` for PostgreSQL; a place written in the text itself is refused. The command is only
  read: a driver that keeps a value copies it (`value.clone()`).
- `executeAsync` runs a command that gives no rows; `queryAsync` runs one that gives rows, read by `nextAsync`,
  `columns`, `name` and `value` until the next command, which lets go of the rows left unread.
- `value(column)` lends a value until the next `nextAsync`, so a driver keeps the values of the row it stands at; it
  panics when there is no row or no such column.
- A cancelled token gives `DbError.Cancelled`, and a failure of the database a `DbFailure` with its code, `Conflict`
  and `transient` where a second try may work.

## Tests

`interpreter/tests/std/sql/ok_sql.sg` runs the module with a driver of a few dozen lines, every kind of value a
command takes and every error; the `error_sql_*` and `panic_sql_*` cases beside it are what the compiler and the
module refuse. `cargo test` in `interpreter/` runs them interpreted and compiled. What a driver that holds a
database does (every kind of value there and back, the errors with their codes, a reader left early, a connection
in another task, a token cancelled while a command waits on the wire) is tested on the three drivers by
`sg test interpreter/examples/sql`.
