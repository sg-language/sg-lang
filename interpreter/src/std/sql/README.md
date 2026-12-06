# sql

The official package `sg-lang.org/sql` (see [the official packages](../README.md)). The contracts of a database
and nothing else: three interfaces a driver implements, the value of a column, the error every driver gives, and
`open`, which chooses a driver by the address. Code written against `IConnection` runs on every driver, and a
test gives it a driver that keeps its tables in memory.

Types: `DbValue`, `DbError`, `IDriver`, `IConnection`, `IRows`. Every method, with a program that runs:
[Databases](https://sg-lang.org/library/packages/sql) on the site.

## Taking it

```text
require sql sg-lang.org/sql 0.1.0
```

and `use sql` at the top of each file that names its types. Until the preview the package is taken from this
folder with a `local` line beside it, the path from the program's `sg.project`:

```text
local sql ../sg-lang/packages/sql
```

The package holds no driver. A driver is a package or a module of its own with a type that implements `IDriver`;
SG has no globals, so none registers itself, and the program gives `open` the drivers it has.

## An example

```sg
use sql
use sqlite
use memory

Result<void, DbError> main(List<string> args) {
    var drivers = List<IDriver*> { new SqliteDriver(), new MemoryDriver() }
    var db = try sql.open(read drivers, read args[0])      // "sqlite:app.db" or "memory:"

    _ = try db.execute("create table jobs (title text, salary integer)")
    _ = try db.execute("insert into jobs values (?, ?)", read DbValue[2] { DbValue.Text("backend"), DbValue.Integer(90000) })

    var rows = try db.query("select title, salary from jobs")
    while try rows.next() {
        print($"{rows.value(0)}: {rows.value(1)}")
    }
    return Ok()
}
```

`sqlite` and `memory` are the two drivers of [`interpreter/examples/sql`](../../interpreter/examples/sql/main.sg),
each a module of that program: SQLite through its library of C, and tables kept in memory that know four
statements. They are examples of a driver, not packages; the tests there run the same checks on both.

## Writing a driver

- `IDriver.scheme()` gives what stands before the first `:` of the addresses the driver takes; `open` is given
  the whole address and gives `DbError.CannotConnect` when it cannot reach the database.
- `IConnection` and `IDriver` are `ISendable`: a connection may be given to another task. A driver that holds a
  pointer of C says that it is safe there with `: unsafe ISendable`, and makes it so.
- `execute` and `query` run one statement. `args` holds a value for each `?`, no more and no fewer, and is only
  read: a driver that keeps a value copies it (`value.clone()`).
- `query` gives rows that own what they need, so that they are read after the connection ended: a driver keeps
  the inside of its connection `shared`, and the rows hold one more owner of it, or the rows are a copy.
- `IRows.value(column)` lends a value until the next `next()`, so a driver keeps the values of the row it
  stands at; it panics when there is no row or no such column.

## Tests

`tests/ok_sql.sg` runs the contracts with a driver of thirty lines; `cargo test` in `interpreter/` runs it
interpreted and compiled. What a driver that holds a database does (every kind of value there and back, the
errors, rows that outlive their connection, a connection in another task) is tested on both drivers by
`sg test interpreter/examples/sql`.
