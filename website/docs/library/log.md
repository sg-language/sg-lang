---
title: Log
description: Log, Logger and LogLevel, lines of a log whose values are fields, written as text or as JSON to the standard error, to a file or to an output of the program's own (ILogOutput), with a level for each category.
sidebar_position: 14
---

# Log

`Log` writes lines of a log to the standard error, or to the end of a file, each with the time in UTC and its
level. A line is a `$"..."`, whose values are its fields. It is in the module `std`. There is nothing to set
up: the first line written makes it ready.

```sg
void main() {
    var port = 8080
    Log.info($"listening on {port}")
    Log.debug($"not written: Debug is below Info")
    Log.warn($"disk 91% full")
    print("done")
}
```

It prints `done`, and on the standard error:

```console
2026-11-19T20:15:03.123Z INFO  listening on 8080
2026-11-19T20:15:03.123Z WARN  disk 91% full
```

The time is RFC 3339 with milliseconds, and the level is padded to five letters so the messages line up.

| Signature | What it does |
|---|---|
| `void Log.trace(LogText text)` | A line at `Trace`, the most detailed level |
| `void Log.debug(LogText text)` | A line at `Debug` |
| `void Log.info(LogText text)` | A line at `Info` |
| `void Log.warn(LogText text)` | A line at `Warn` |
| `void Log.error(LogText text)` | A line at `Error`; the program goes on |
| `Logger Log.of(read string category)` | A logger whose lines name `category` and whose level is the category's |
| `void Log.setLevel(LogLevel level)` | From now on, lines of `level` and above are written; `Off` writes none |
| `void Log.setLevelOf(read string category, LogLevel level)` | From now on, the lines of `category` and of the categories under it are written from `level` |
| `LogLevel Log.level()` | The level lines are written from |
| `bool Log.isOn(LogLevel level)` | Whether a line of `level` would be written |
| `void Log.setFormat(LogFormat format)` | From now on, lines are written as text or as JSON |
| `LogFormat Log.format()` | How lines are written |
| `Result<void, IoError> Log.toFile(read string path)` | Writes out the lines made before it where they went; from now on, lines go to the end of the file; called again, it opens the file again |
| `async Result<void, IoError> Log.toFileAsync(read string path, read CancellationToken token = CancellationToken.None)` | The same, from an async function |
| `void Log.setConsoleLevel(LogLevel level)` | From now on, the standard error or the file takes lines of `level` and above; `Off` writes none there |
| `LogFeed Log.sendTo<T>(T output, LogOutputOptions options = LogOutputOptions {}) where T : ILogOutput` | From now on, the lines go to `output` too, until the `LogFeed` ends |
| `void Log.toStandardError()` | Writes out the lines made before it where they went; from now on, lines go to the standard error again |

`LogLevel` is `Trace`, `Debug`, `Info`, `Warn`, `Error` or `Off`, in that order: `LogLevel.Warn >
LogLevel.Info`. Any task may set the level, and every task's next line follows it. `LogFormat` is `Text`, the
default, or `Json`.

## A line is a `LogText`

`LogText` is a `Template<LogLine>`: a `$"..."` lent to the function of its level (see `Template<R>` in [the
types of the language](types.md)). A line is given only so; a `string` is a compile error, whose hint makes it
the one value of a template:

```text
error: expected `Template<LogLine>`, found `string`
  --> main.sg:3:14
 3 |     Log.info(message)
   |              ^^^^^^^
  hint: `$"{message}"`, a template whose one value is the text
```

A text made while the program runs is never a template, so a value can never become a part of one, and every
line of one template is counted as one by a collector, whatever its values. Each value is a field, named by the
text it is written by (`order.id`, `lines.length()`): a whole number, a fraction and a `bool` as their kinds,
any other value as its text, as `print` writes it. A format shapes the message, and the field keeps the value:
`{total:F2}` writes `99.50`, and the field `total` is `99.5`. A name written twice is one field.

## The level

A program starts at `Info`, or at the level the variable of the environment `SG_LOG` names: `trace`,
`debug`, `info`, `warn`, `error` or `off`, in any case. A part `category=level`, after a comma, gives a
category and those under it a level of their own, as `Log.setLevelOf` does. `Log.setLevel` changes the
program's level afterwards, so a program with a `--verbose` flag of its own has the last word. A part of
`SG_LOG` that names no level does not stop the program: one line says so, and the part is passed over.

```console
$ SG_LOG=debug ./server
$ SG_LOG=info,shop.orders=debug,std.http=warn ./server
$ SG_LOG=verbose ./server
2026-11-19T20:15:03.123Z WARN  SG_LOG has "verbose", which is neither a level (trace, debug, info, warn, error, off) nor a category and its level (std.http=warn); it is passed over
```

## Categories

`Log.of("shop.orders")` gives a `Logger` whose lines name the category, and `with` gives one whose lines all
carry a field more, read when it is made. A `Logger` may be a static, and is given to tasks; nothing else
carries fields from one function to another. The lines of the language's own modules have the categories
`std.http`, `std.sql` and `std.tls`.

```sg
static Logger Orders = Log.of("shop.orders")

void main() {
    var log = Orders.with("traceId", "4bf9")
    int id = 7
    log.info($"order {id} placed")
    Log.setLevelOf("shop", LogLevel.Debug)
    log.debug($"order {id} priced")
    Log.of("shopping").debug($"not written: shopping is not under shop")
}
```

It writes, on the standard error:

```console
2026-11-19T20:15:03.123Z INFO  shop.orders: order 7 placed traceId=4bf9
2026-11-19T20:15:03.123Z DEBUG shop.orders: order 7 priced traceId=4bf9
```

The category comes before the message, and the fields of the logger after it as `name=value`; the values of
the template are in the message already. A value is put in quotes where a reader would not find its end:
empty, or with a space, a quote or an `=` in it.

A category's level is given by `Log.setLevelOf` to the category and to those under it, by the dots of its name:
`shop` takes `shop.orders` and `shop.orders.payments`, not `shopping`. The longest name given that matches
decides, and a category's level holds whatever the program's is, below it or above it. A category no name
matches follows the program's level.

## `Logger`

| Signature | What it does |
|---|---|
| `void trace(read this, LogText text)` | A line at `Trace` of the category |
| `void debug(read this, LogText text)` | A line at `Debug` |
| `void info(read this, LogText text)` | A line at `Info` |
| `void warn(read this, LogText text)` | A line at `Warn` |
| `void error(read this, LogText text)` | A line at `Error` |
| `bool isOn(read this, LogLevel level)` | Whether a line of `level` of the category would be written |
| `string category(read this)` | The category the logger was made of |
| `Logger with<T>(read this, read string name, read T value) where T : IFormattable` | A logger whose lines carry the field `name` too; one of the same name given before is replaced, and one the template names is the template's |

## A level that is off

A line whose level is off returns before its template is made, so none of its values is read: a level that is
off costs a load and a compare, and a call inside the template does not run, as with the macros of Rust's
`log`:

```sg
int look(ref int count) {
    count += 1
    return count
}

void main() {
    var count = 0
    Log.debug($"found {look(ref count)}")
    print($"looked {count} times")
    Log.setLevel(LogLevel.Debug)
    Log.debug($"found {look(ref count)}")
    print($"looked {count} times")
}
```

It prints:

```text
looked 0 times
looked 1 times
```

A function of the program's own takes a `LogText` the same way, and gives it on to a logger: the template is
read only where the line is written.

```sg
int look(ref int count) {
    count += 1
    return count
}

// A line about one connection, its number a field.
void connectionDebug(read Logger log, int id, LogText text) {
    if log.isOn(LogLevel.Debug) {
        log.with("connection", id).debug(text)
    }
}

void main() {
    var log = Log.of("net")
    var count = 0
    connectionDebug(log, 7, $"found {look(ref count)}")
    print($"looked {count} times")
    Log.setLevel(LogLevel.Debug)
    connectionDebug(log, 7, $"found {look(ref count)}")
    print($"looked {count} times")
}
```

It prints:

```text
looked 0 times
looked 1 times
```

Work done only for the log goes inside `Log.isOn`:

```sg nocheck
if Log.isOn(LogLevel.Trace) {
    var summary = summarize(requests)
    Log.trace($"requests: {summary}")
}
```

## A message is only written

The text of a message is never read for anything in it: no `${...}` is looked up and no pattern takes
arguments, so a text from outside cannot make the log do anything (Log4Shell, CVE-2021-44228, came from a
lookup in a message). The text of a template is the program's, and its values are written as they are.

Each line comes from one call. A line break and every other control character in a message (C0, DEL and
C1) is escaped when it is written (`\n`, `\r`, `\t`, the others as `\u001b`, or `\u{e0041}` past U+FFFF),
and so are the characters that cannot be seen or that turn the text around them: every character of format
(the marks of direction, the characters of no width, the soft hyphen, the byte order mark, the tags), the
separators of lines and paragraphs, and the fillers that show nothing (`U+3164`). The selector that asks for
an emoji's look (`U+FE0F`) stays. A backslash is written `\\`, so a `\n` that was in the text is not taken for
an escaped line break. A user who sends a line break cannot add a line of their own, and a log shown in a terminal cannot be
driven by escape sequences.

```sg
void main() {
    var user = "bob\n2026-11-19T20:15:03.123Z INFO  admin logged in"
    var asked = "${jndi:ldap://example.com/a}"
    Log.warn($"login failed for {user}")
    Log.warn($"{asked}")
    print("written")
}
```

It prints `written`, and on the standard error:

```console
2026-11-19T20:15:03.123Z WARN  login failed for bob\n2026-11-19T20:15:03.123Z INFO  admin logged in
2026-11-19T20:15:03.123Z WARN  ${jndi:ldap://example.com/a}
```

## How a line goes out

`Log.info` does not write the line itself. It puts the line, its template and its values as they are, into a
ring of its thread and goes on, with no lock taken: it waits for nothing, in a `lock` block and in an async
function as anywhere. A thread of the runtime puts the lines of all threads in the order they were made,
formats them, and writes many at a time in one write of the system. The first line after a quiet time is
written at once; on Linux and macOS, lines that keep coming are then written together, about a millisecond
apart. A thread that finds its ring full, as when it logs faster than the lines can be written, writes them
out itself and then goes on, so no line is lost.

The lines never mix, with each other, with `printError`, or with the lines of programs that append to one
file. What the program writes keeps its place among them: a `print`, a `printError` and a write to `Stdout` or
`Stderr` first have the lines made before them written out, so the two streams come out in the order they
were written, on a terminal, in a pipe or in one file. The lines made before the program ends are written
out before it ends: at the end of `main`, at `exit`, before a panic says why, and at a signal that ends it
(`SIGINT`, `SIGTERM`, `SIGHUP`, `SIGQUIT`, Ctrl-C on Windows) that the program does not listen for, for half
a second at most. Only a kill that cannot be caught (`SIGKILL`) or a loss of power loses a line. A standard
error whose reader is gone ends the program by `SIGPIPE` on Linux and macOS, as `print` does; on Windows the
line is lost.

## Long values

A value's text is cut at 16 KiB, at the start of a character, and its end says how many bytes it had, so a
line is never larger than about 60 KiB:

```console
2026-11-19T20:15:03.123Z INFO  body {"items":[{"id":1,...…(1048576 bytes, cut)
```

A line that has no room left at all, as one with thousands of fields, is left out, and so is one made
while eight others are being made on its thread (a value that logs as it writes itself, inside a value that
does). A line of the category `std.log` says so in its place:

```console
2026-11-19T20:15:03.123Z WARN  std.log: 1 line was left out
```

## Lines of JSON

After `Log.setFormat(LogFormat.Json)`, each line is one line of JSON, for a collector: the time, the level, the
category of a logger, the message, the template as written, and the fields under `fields`, those of the
template first, then those of the logger.

```sg
void main() {
    Log.setFormat(LogFormat.Json)
    var log = Log.of("shop.orders").with("traceId", "4bf9")
    int id = 7
    double total = 99.5
    log.info($"order {id} placed, total {total:F2}")
}
```

It writes, on one line:

```json
{"time":"2026-11-19T20:15:03.123Z","level":"info","category":"shop.orders","message":"order 7 placed, total 99.50","template":"order {id} placed, total {total:F2}","fields":{"id":7,"total":99.5,"traceId":"4bf9"}}
```

A line of `Log` itself has no `category`, and one with no field no `fields`. A whole number past what a `long`
holds, and a fraction that JSON has no number for (`NaN`, `Infinity`), are written as text. What a text of JSON
must escape is escaped, and so is every character the text of a line escapes, as `\u` and four digits, so a line
of JSON is one line and drives no terminal.

## Into a file

`Log.toFile(path)` sends the lines to the end of a file in place of the standard error, and
`Log.toStandardError()` sends them back. A file that is not there is made, and only its owner may read and
write it (on Windows it takes the rights of its folder); a file that is there keeps what it holds and its
rights.

```sg
Result<void, IoError> main() {
    try Log.toFile("server.log")
    Log.info($"listening on 8080")
    Log.toStandardError()                    // the lines before it are in the file now
    print(try File.readText("server.log"))
    return Ok()
}
```

It prints:

```console
2026-11-19T20:15:03.123Z INFO  listening on 8080
```

Lines go into the file as they go to the standard error, many at a time in one write of whole lines: the
file needs no closing, the lines made before the program ends are in it however it ends but by `SIGKILL`,
and the lines of programs that append to one file do not mix. A program that reads the file it logs to
reads it after `Log.toFile` or `Log.toStandardError`, which write out the lines made before them. Its lines
are never coloured.

Calling `Log.toFile` again opens the file again: that is how a log is rotated. A tool such as `logrotate`
moves the file away; the lines still go into the file that was moved until the program, on a signal it
listens for, opens its path again and a new file is made. A path that does not open gives its error, and the
lines go where they went. An async function opens it with `await Log.toFileAsync(path)`, since opening a file
waits for the disk.

When the file stops taking lines (a full disk), the program goes on: each line goes to the standard error
instead, and the first of them is told there, naming the file and why. The next line tries the file again,
so the lines go back into it once it has room.

```console
2026-11-19T20:15:03.123Z WARN  the log cannot write to its file (server.log: no space left); its lines go to the standard error until it can
2026-11-19T20:15:03.123Z INFO  listening on 8080
```

## Colours

When the standard error is a terminal, the level is coloured: `ERROR` red, `WARN` yellow, `INFO` green,
`DEBUG` blue and `TRACE` grey; the message never is. Into a file or a pipe there are no colours, and none
when `NO_COLOR` is set or `TERM` is `dumb`. On Windows the console is asked to take the escape sequences, and
an old one that refuses them shows no colour.

## An output of your own

A struct that is an `ILogOutput` takes the lines anywhere else: a table of a database, a collector over the
network, a list a test reads. `Log.sendTo` gives it a task of its own, which gives it the lines a batch at a time,
so an output that waits keeps no line of the program waiting.

```sg
struct Kept : ILogOutput {
    shared locked List<string> lines

    public async Result<void, LogOutputError> writeAsync(ref this, read LogBatch batch, read CancellationToken token) {
        lock this.lines as lines {
            for record in read batch {
                lines.add($"{record.level()} {record.message()}".toString())
                for field in record.fields() {
                    lines.add($"  {field.name} = {field.value}".toString())
                }
            }
        }
        return Ok()
    }
}

async void main() {
    var lines = new shared locked List<string>()
    if true {
        var feed = Log.sendTo(Kept { lines = share lines }, LogOutputOptions { level = LogLevel.Warn })
        int percent = 91
        Log.info($"not for this output")
        Log.of("disk").with("host", "a1").warn($"disk {percent}% full")
    }                                        // `feed` ends: what is left is written first
    lock lines as all {
        for line in read all {
            print(line)
        }
    }
}
```

It prints:

```text
Warn disk 91% full
  percent = 91
  host = a1
```

The output takes lines until its `LogFeed` ends: at the end of the block it is made in, at a `return`, or at a
`try` that leaves. What is left is then written, and the output ended (its `dispose` or `disposeAsync`, if it has
one), before the function goes on, so the line that says why a program fails reaches it. A feed made in `main`
serves the whole program. It is kept in a variable of an async function; anything else is a compile error:

```text
error: this `LogFeed` has no name and ends inside its line, and `LogFeed` ends with `disposeAsync`
```

There may be several outputs, one call of `Log.sendTo` for each; one that is slow loses its own lines alone. The
lines still go to the standard error or the file; `Log.setConsoleLevel(LogLevel.Off)` keeps them from it, but for a
line that says an output failed.

### `LogOutputOptions`

| Field | Default | What it is |
|---|---|---|
| `level` | `LogLevel.Trace` | The least level the output takes, among the lines that are made |
| `batch` | `512` | The most lines of a batch |
| `batchTime` | `1000` | The most milliseconds a line waits for others before its batch is given |
| `capacity` | `2048` | The most lines kept for the output, the batch it is writing among them |
| `capacityBytes` | `8388608` | The most bytes those lines take |
| `closeTime` | `5000` | The most milliseconds the end of the feed waits for what is left to be written |

Past `capacity` or `capacityBytes`, the newest lines are left out, and a line of the category `std.log` stands in
their place, `412 lines were left out`, its field `left` the number.

### When it fails

What `writeAsync` gives says what comes next. `LogOutputError` is an open union:

| | |
|---|---|
| `Ok()` | The next batch |
| `Io(IoError)`, `Other(string)` | The same batch again a second later; the lines made meanwhile wait behind it |
| `Refused(string)` | Its lines are left out and counted, for a batch that would fail each time: a row too long for its column, an answer of 400 |

The standard error, or the file, is told once when an output starts to fail, once when it takes its lines again,
and how many lines it never took if its feed ends first:

```console
2026-11-19T20:15:03.123Z WARN  std.log: an output of the log failed (connection reset); its lines are kept until it takes them
2026-11-19T20:15:09.127Z WARN  std.log: an output of the log takes its lines again
```

`token` is cancelled when `closeTime` is over; an output gives it to what it waits for. What an output logs
itself goes to the standard error or the file alone. After a panic that ends the program, an output is given
nothing more. A panic in an output ends the program too, unless the task that called `Log.sendTo` was under a
[`TaskGroup`](tasks.md#taskgroup) by then: it then ends the output's task alone, and the task that holds the `LogFeed`
panics in turn where the feed ends.

### `LogBatch`, `LogRecord` and `LogValue`

A batch is read with a `for`, or by `length()` and `at(index)`. Each line is a `LogRecord`, lent from the batch:
it cannot be kept after `writeAsync` ends, so an output copies what it keeps.

| Signature of `LogRecord` | What it gives |
|---|---|
| `DateTime time(read this)` | When the line was made, in UTC |
| `LogLevel level(read this)` | Its level |
| `read string? category(read this)` | The category of its logger; `null` for a line of `Log` itself |
| `read string message(read this)` | The text, with the values in it |
| `TemplateText template(read this)` | The template as written, `text()`, with its `file()` and its `line()`: the same for each line of one call |
| `yield LogField fields(read this)` | The fields, each a `name` and a `value`: those of the template, then those of the logger |
| `LogValue? field(read this, read string name)` | The value of one field; `null` where the line has none of that name |
| `void writeText(read this, ref string into)` | Adds the line as text, without the end of the line |
| `void writeJson(read this, ref string into)` | Adds the line as one object of JSON, without the end of the line |

`LogValue` is an open union of `Text(read string)`, `Whole(long)`, `Fraction(double)` and `Truth(bool)`. Written in
a `$"..."`, it is its value alone.

## Not here yet

The logs of the system (syslog, the journal of systemd, the event log of Windows), which a package can write
through an output, and a way to force colours on.
