---
title: Databases
description: DbValue, DbError and the three interfaces of a database, IDriver, IConnection and IRows; code written against them runs on every driver, chosen by an address.
sidebar_position: 23
---

# Databases

The official package `sql` holds the contracts of a database and nothing else: three interfaces a driver
implements, the value of a column, the error every driver gives, and `open`, which chooses a driver by the
address. It holds no driver. Code written against `IConnection` runs on SQLite, on a server, or on tables kept
in memory by a test, and nothing in it changes.

```text
// sg.project
require sql sg-lang.org/sql 0.1.0
```

and `use sql` in the file that names its types (see [Official packages](./index.md)).

## A program

A driver is a package or a module of its own, with a type that implements `IDriver`. SG has no globals, so no
driver registers itself: the program makes the drivers it has and gives them to `open`.

```sg nocheck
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

```text
backend: 90000
```

The values of a statement are never put into its text: each `?` takes the next value given with it, so a text
from outside cannot become SQL. `sqlite` and `memory` here are the two drivers of
[`examples/sql`](https://github.com/sg-language/sg-lang/tree/main/interpreter/examples/sql) in the repository,
SQLite through its library of C and tables kept in memory; they are examples of a driver, not packages.

## `open`

| Signature | What it does |
|---|---|
| `Result<IConnection*, DbError> sql.open(read List<IDriver*> drivers, read string address)` | Opens the address with the first driver whose `scheme()` stands before its first `:` (`sqlite` for `sqlite:app.db`); `NoDriver` when none does |

## `IConnection`

A database that is open. It ends, and lets go of what it holds, when its owner ends. It is `ISendable`: a
connection may be given to another task.

| Signature | What it does |
|---|---|
| `Result<long, DbError> execute(ref this, read string text, read DbValue[] args = {})` | Runs one statement that gives no rows, and gives how many rows it changed. `args` holds a value for each `?`, in their order, no more and no fewer: a list, an array, or a part of one |
| `Result<IRows*, DbError> query(ref this, read string text, read DbValue[] args = {})` | Runs one statement that gives rows. The rows own what they need: they are read to their end also after the connection ended |

## `IRows`

| Signature | What it does |
|---|---|
| `Result<bool, DbError> next(ref this)` | Goes to the next row; `false` after the last one, at every call |
| `nint columns(read this)` | How many columns each row has |
| `read string name(read this, nint column)` | The name of a column, counted from 0 |
| `read DbValue value(read this, nint column)` | A value of the row `next` stopped at, looked at until the next call of `next`; `clone()` keeps it. A panic when there is no such row or no such column |

## `DbValue`

A union: what a column holds, and what is given for a `?`.

| Variant | What it holds |
|---|---|
| `Null` | No value |
| `Integer(long value)` | A whole number |
| `Real(double value)` | A number with a fraction |
| `Text(string value)` | A text |
| `Bytes(List<byte> value)` | Bytes as they are |

It is `IClonable`, and `IFormattable`: `print` writes `null`, the number, the text itself, and `3 bytes` for
bytes. A `match` reads what it carries:

```sg
use sql

long salary(read DbValue value) {
    match value {
        Integer(amount) => return amount
        Real(amount) => return (long)amount
        _ => return 0
    }
}

void main() {
    print(salary(read DbValue.Integer(90000)))
    print(salary(read DbValue.Null))
    print(DbValue.Bytes(List<byte> { 1, 2, 3 }))
}
```

```text
90000
0
3 bytes
```

## `DbError`

A union, the same for every driver. The message is the driver's own.

| Variant | When |
|---|---|
| `NoDriver(string address)` | No driver given to `open` takes the address |
| `CannotConnect(string message)` | The driver could not reach the database |
| `Statement(string message)` | The statement could not be run: its text, its values, or what it met while it ran |
| `Constraint(string message)` | A rule of a table refused a row: a `null` where none may be, a value that is there already |
| `Io(IoError cause)` | The system failed under the driver: a full disk, a connection that broke |

## `IDriver`, and writing a driver

| Signature | What it does |
|---|---|
| `read string scheme(read this)` | What stands before the first `:` of the addresses the driver takes |
| `Result<IConnection*, DbError> open(read this, read string address)` | Opens the database at the address, which is given whole |

A driver is three types, one for each interface. This one keeps a list of texts: `execute` adds a text, and
`query` gives them back, one to a row. Its rows are a copy, so they own what they need.

```sg
use sql

struct NotesDriver : IDriver {
    public read string scheme(read this) {
        return "notes"
    }

    public Result<IConnection*, DbError> open(read this, read string address) {
        return Ok(new Notes { lines = List<DbValue>() })
    }
}

struct Notes : IConnection {
    List<DbValue> lines

    public Result<long, DbError> execute(ref this, read string text, read DbValue[] args = {}) {
        if args.length() != 1 {
            return Error(DbError.Statement($"a note is one value, {args.length()} were given".toString()))
        }
        this.lines.add(args[0].clone())
        return Ok(1)
    }

    public Result<IRows*, DbError> query(ref this, read string text, read DbValue[] args = {}) {
        return Ok(new NoteRows { lines = this.lines.clone(), at = -1 })
    }
}

struct NoteRows : IRows {
    List<DbValue> lines
    nint at

    public Result<bool, DbError> next(ref this) {
        if this.at + 1 >= this.lines.length() {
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
        return read this.lines[this.at]
    }
}

Result<void, DbError> main() {
    var drivers = List<IDriver*> { new NotesDriver {} }
    var db = try sql.open(read drivers, "notes:mine")
    _ = try db.execute("add", read DbValue[1] { DbValue.Text("buy tea") })
    _ = try db.execute("add", read DbValue[1] { DbValue.Integer(42) })
    var rows = try db.query("all")
    while try rows.next() {
        print($"{rows.name(0)}: {rows.value(0)}")
    }
    match db.execute("add") {
        Ok(_) => print("added")
        Error(e) => print(e)
    }
    match sql.open(read drivers, "postgres://localhost/notes") {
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
no driver for postgres://localhost/notes
```

What a driver keeps to:

- `IDriver` and `IConnection` are `ISendable`. A driver that holds a pointer of C says that it is safe in
  another task with `: unsafe ISendable`, and makes it so.
- `args` is only read: a driver that keeps a value copies it with `clone()`.
- The rows of a query own what they need. A driver keeps the inside of its connection `shared` and gives the
  rows one more owner of it, or gives rows that are a copy.
- `value` lends a value until the next `next`, so a driver keeps the values of the row it stands at.
