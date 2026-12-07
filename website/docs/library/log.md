---
title: Log
description: Log and LogLevel, lines of a log written to the standard error or to a file, a level that is off costing almost nothing, and a message never read for anything in it.
sidebar_position: 14
---

# Log

`Log` writes lines of a log to the standard error, or to the end of a file, each with the time in UTC and its
level. It is written in SG in the module `std`. There is nothing to set up: the first line written makes it
ready.

```sg
void main() {
    var port = 8080
    Log.info($"listening on {port}")
    Log.debug("not written: Debug is below Info")
    Log.warn("disk 91% full")
    print("done")
}
```

It prints `done`, and on the standard error:

```console
2026-11-19T20:15:03.123Z INFO  listening on 8080
2026-11-19T20:15:03.123Z WARN  disk 91% full
```

The time is RFC 3339 with milliseconds, the level is padded to five letters so the messages line up, and
there is nothing else on the line: no file, no line number, no fields of its own.

| Signature | What it does |
|---|---|
| `void Log.trace(read string message)` | A line at `Trace`, the most detailed level |
| `void Log.debug(read string message)` | A line at `Debug` |
| `void Log.info(read string message)` | A line at `Info` |
| `void Log.warn(read string message)` | A line at `Warn` |
| `void Log.error(read string message)` | A line at `Error`; the program goes on |
| `void Log.setLevel(LogLevel level)` | From now on, lines of `level` and above are written; `Off` writes none |
| `LogLevel Log.level()` | The level lines are written from |
| `bool Log.isOn(LogLevel level)` | Whether a line of `level` would be written |
| `Result<void, IoError> Log.toFile(read string path)` | From now on, lines go to the end of the file; called again, it opens the file again |
| `async Result<void, IoError> Log.toFileAsync(read string path, read CancellationToken token = CancellationToken.None)` | The same, from an async function |
| `void Log.toStandardError()` | From now on, lines go to the standard error again |

`LogLevel` is `Trace`, `Debug`, `Info`, `Warn`, `Error` or `Off`, in that order: `LogLevel.Warn >
LogLevel.Info`. Any task may set the level, and every task's next line follows it.

## The level

A program starts at `Info`, or at the level the variable of the environment `SG_LOG` names: `trace`,
`debug`, `info`, `warn`, `error` or `off`, in any case. `Log.setLevel` changes it afterwards, so a program
with a `--verbose` flag of its own has the last word. A value of `SG_LOG` that names no level does not stop
the program: one line says so, and `Info` is used.

```console
$ SG_LOG=debug ./server
$ SG_LOG=verbose ./server
2026-11-19T20:15:03.123Z WARN  SG_LOG is "verbose", which is not a level (trace, debug, info, warn, error, off); Info is used
```

## A level that is off

The compiler writes `Log.debug($"...")` as `if Log.isOn(LogLevel.Debug) { Log.debug($"...") }`, so the text
of a line that is not written is never built: a level that is off costs a load and a compare. A call inside
the text does not run either, as with the macros of Rust's `log`:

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

A function of the program's own is lazy the same way when it takes the text as a lambda, a `read Func<string>`,
and calls it only in the line it writes:

```sg
int look(ref int count) {
    count += 1
    return count
}

// A line about one connection, its number first; `text` runs only when the line is written.
void connectionDebug(int id, read Func<string> text) {
    Log.debug($"connection {id}: {text()}")
}

void main() {
    var count = 0
    connectionDebug(7, () => $"found {look(ref count)}".toString())
    print($"looked {count} times")
    Log.setLevel(LogLevel.Debug)
    connectionDebug(7, () => $"found {look(ref count)}".toString())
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
    var summary = summarize(read requests)
    Log.trace($"requests: {summary}")
}
```

## A message is only written

The text of a message is never read for anything in it: no `${...}` is looked up and no pattern takes
arguments, so a text from outside cannot make the log do anything (Log4Shell, CVE-2021-44228, came from a
lookup in a message). It takes a finished `string`; `$"..."` is put together when the program is compiled,
and a value put into it is never read again.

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
    Log.warn($"login failed for {user}")
    Log.warn("${jndi:ldap://example.com/a}")
    print("written")
}
```

It prints `written`, and on the standard error:

```console
2026-11-19T20:15:03.123Z WARN  login failed for bob\n2026-11-19T20:15:03.123Z INFO  admin logged in
2026-11-19T20:15:03.123Z WARN  ${jndi:ldap://example.com/a}
```

Each line is made whole and written at once, in one write of the system however long it is, so the lines
of tasks never mix, with each other or with `printError`, nor do the lines of programs that append to one
file. A standard error whose reader is gone ends the program by `SIGPIPE` on Linux and macOS, as `print`
does; on Windows the line is lost. A line goes out when it is written: nothing waits in a buffer to be lost when the program
stops.

## Into a file

`Log.toFile(path)` sends the lines to the end of a file in place of the standard error, and
`Log.toStandardError()` sends them back. A file that is not there is made, and only its owner may read and
write it (on Windows it takes the rights of its folder); a file that is there keeps what it holds and its
rights.

```sg
Result<void, IoError> main() {
    try Log.toFile("server.log")
    Log.info("listening on 8080")
    print(try File.readText("server.log"))
    return Ok()
}
```

It prints:

```console
2026-11-19T20:15:03.123Z INFO  listening on 8080
```

Each line is one write, as on the standard error, and nothing waits in a buffer: the file needs no
closing, a line is in it however the program stops, and the lines of programs that append to one file do
not mix. Its lines are never coloured.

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

## How fast

On an Apple M3 Max a million lines into a file take 1.86 seconds, as Rust's `env_logger`, and a hundred
million lines that are off take 0.05 seconds ([the tables](../benchmarks/library.md#log)).

## Not here yet

Fields of a structured log (JSON lines), lines kept in memory for a test to read, the logs of the system
(syslog, the journal of systemd, the event log of Windows), a level for each module, and a way to force
colours on. A program that needs them writes its own lines with `Stderr` or a `StreamWriter`.
