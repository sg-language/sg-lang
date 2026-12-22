# The log, metrics and traces

*Part 17 of [the foundation](README.md). Written on 8 December 2026, before any of it is built. Nothing here is
decided until the part starts and this page is gone over together (choice
[3069](../../decisions/2026-12-07.md#the-tagline-and-the-foundation)); the proposals are numbered on this page, and
get the numbers of choices then. Some were decided before the part started, on 8 December 2026, each marked
where it stands: the template of a line (proposal 1, choice 3137), what is never written (proposal 4, choice 3144),
metrics as fields of the state, counted without a lock (proposals 8 and 9, choice 3138), OTLP in Protocol Buffers
(proposal 11, choice 3140), and baggage not passed on (proposal 12, choice 3139). The log was gone over on 21
December 2026, as the door of the module `log` comes before the preview ([choices 3973 to
3985](../../decisions/2026-12-21.md#the-door-of-the-log), [3986 to
3987](../../decisions/2026-12-21.md#the-order-of-the-console-and-the-end-of-an-output) and [4001 to
4010](../../decisions/2026-12-21.md#the-rings-of-the-log-and-the-console-fed-by-them)): a line given only as a
`$"..."` whose values are fields (3974), a logger of a category and its fields (3976), a ring of each thread that
the caller writes without a lock (3978), the console fed by the rings, in the order of what the program writes
(3979, 3986), and the door of an output, fed by a value that ends it (3977, 3987), which change what choices
[3008, 3009 and 3012](../../decisions/2026-12-06.md#the-log-into-a-file) decided (3980, 3981); 3010, a full disk
that does not stop a server, stands. Proposals 1 to 7 are marked where they stand. The rest of the part comes
after the preview (3984).*

**On this page:** [What it is for](#what-it-is-for) · [Where SG stands](#where-sg-stands) ·
[How others do it](#how-others-do-it) · [The log](#the-log) · [Metrics](#metrics) · [Traces](#traces) ·
[The runtime's own](#the-runtimes-own) · [Not taken](#not-taken) ·
[What the language gains](#what-the-language-gains) · [What it costs](#what-it-costs-and-how-it-is-measured) ·
[The slices](#the-slices)

## What it is for

A server under load is known by three things: its log, which says what happened to one request; its metrics, which
say how all of them go (how many, how slow, how many failed, how full each pool is); and its traces, which follow
one request through the services and the database it called. Each is read by tools that are not the program's
(a collector of logs, Prometheus, a system of traces), so each speaks a format of theirs.

The aim: lines with fields, as text for a person and as JSON for a collector; metrics named as OpenTelemetry names
them, counted without a lock; traces after W3C, sent without making a request wait; nothing of a user's (an
address, an email, a token) written unless the program says so; and all of it, when on, costing a server a
little, and when off, nothing.

## Where SG stands

- `Log` writes lines of text at five levels to the standard error or a file (choices 3008 to 3012); a line that is
  off costs half a nanosecond.
- The server of part 5 keeps counts named as Kestrel's ([part 5, proposal 23](http-server.md#what-it-counts)); the
  context of a request has W3C's trace identifier ([part 6, proposal 13](http-framework.md#the-context-of-a-request));
  the line of part 8 for each request ([part 8, proposal 20](http-middleware.md#the-log-of-requests)) left `std`
  with the middleware (3838); a pool of
  connections, a client and a database count what they do (parts 10, 13, 14). None of it is sent anywhere yet.

## How others do it

| | The log | Metrics | Traces |
|---|---|---|---|
| .NET | `ILogger` with templates whose values become fields (`"Order {Id} placed"`), scopes, providers | `System.Diagnostics.Metrics`, names after OpenTelemetry since .NET 8 | `Activity`, W3C's context; OpenTelemetry's SDK sends them |
| Go | `log/slog`: fields as pairs, text or JSON | None in `std`; Prometheus's client, OpenTelemetry's SDK | None in `std`; OpenTelemetry's SDK |
| Rust | `tracing`: events and spans with fields, one model for both | `metrics`, Prometheus's client | `tracing` with OpenTelemetry's layer |

SG takes .NET's templates whose values become fields, slog's two formats, OpenTelemetry's names and its protocol
(OTLP), and W3C's context.

## The log

1. **A line's values become its fields.** *Decided before the part started ([choice
   3137](../../decisions/2026-12-08.md#a-template-one-feature-for-texts-kept-apart)), and when the log was gone over
   ([choices 3973 and 3974](../../decisions/2026-12-21.md#the-door-of-the-log)).*

   ```sg
   static Logger Orders = Log.of("shop.orders")

   var log = Orders.with("traceId", ctx.traceId)
   log.info($"order {order.id} placed for {customer.id}, total {total:F2}")
   ```

   written as text, or, after `Log.setFormat(LogFormat.Json)`, as one line of JSON with the template and each
   value apart:

   ```json
   {"time":"2026-12-08T09:14:03.120Z","level":"info","category":"shop.orders","message":"order 7 placed for 42, total 99.50","template":"order {order.id} placed for {customer.id}, total {total:F2}","fields":{"order.id":7,"customer.id":42,"total":99.5,"traceId":"4bf92f35..."}}
   ```

   The fields are under `fields`, those of the template first, so none meets a name of the line itself ([choice
   3994](../../decisions/2026-12-21.md#lines-with-fields-loggers-and-json)). A line of text writes the category
   before the message and the fields of the logger after it, `shop.orders: order 7 placed for 42, total 99.50
   traceId=4bf92f35...` (3995).

   It is the template of [`Message`](localization.md#a-message), [`SqlText`](sql.md#commands) and
   [`Url`](http-client.md#addresses) a fourth time: `alias LogText = Template<LogLine>`, a template lent to the
   function ([`template.md`, proposal 7](template.md#a-template-lent-to-a-function)). Each value is a field named
   by the text it is written by (`order.id`): a whole number, a fraction and a `bool` as their kinds, any other
   value as its text. A format shapes the message, and the field keeps the value. A collector counts the lines of
   one template whatever their values. A line is given only as a `$"..."`, `Log.info($"started")`; a `string` is
   a compile error whose hint is `Log.info($"{message}")`, so no text made while the program runs becomes a
   template, as no text becomes a command of a database. A line whose level is off reads none of its values,
   since its function never calls `into`: a call inside the template does not run.

2. **A logger and its fields.** *Decided when the log was gone over ([choice
   3976](../../decisions/2026-12-21.md#the-door-of-the-log)).* `Log.of("shop.orders")` gives a `Logger` of a
   category, kept in a static or given on; `logger.with("job", job.id)` gives one whose lines all carry the field,
   encoded once when it is made. No context of a task carries fields: the language has no globals and nothing
   local to a thread, so a logger is a value given on, as in Go. A framework gives each request one with its trace,
   its route and its user's identifier (never a name or an email); `ctx.log` left `std` with the framework (3838).

3. **Levels for each part of a program.** *Decided when the log was gone over ([choice
   3976](../../decisions/2026-12-21.md#the-door-of-the-log)).* `Log.setLevel(LogLevel.Info)` sets the program's
   level and `Log.setLevelOf("std.http", LogLevel.Warn)` a category's, the longest name that matches deciding, as
   Serilog does; either may be called at any time, and a framework calls them from its settings. `SG_LOG` takes
   the same, `SG_LOG=info,shop.orders=debug,std.http=warn`, as Rust's `RUST_LOG` ([choice
   3996](../../decisions/2026-12-21.md#lines-with-fields-loggers-and-json)). An output may
   raise the level for itself, never lower it. The lines of `std` have the categories `std.http`, `std.sql` and
   `std.tls`.

4. **What is never written.** *Decided before the part started ([choice
   3144](../../decisions/2026-12-08.md#what-the-log-writes-of-a-value-and-of-a-request)).* A line writes the values
   its template names, each one field, by its text (`IFormattable`), as `print` writes it: a struct or a union
   written whole is one field, its text, and no struct is opened field by field. What must never be written is held
   by its type, on every path and not by the log alone: a value of the type `Secret` ([part
   6](http-framework.md#settings)) is `***` wherever it is written, and a field with
   [`skip`](fields.md#words-on-a-field) is in no text, the one the compiler makes for `IFormattable` included. The
   lines of `std` write the shape of a request and not its values ([choice
   3145](../../decisions/2026-12-08.md#what-the-log-writes-of-a-value-and-of-a-request)): the template of a route
   and not its path ([part 8, proposal 20](http-middleware.md#the-log-of-requests)), the template of a `Url` ([part
   14, proposal 13](http-client.md#limits)), and no address of a client, no query, no header and no body, as parts
   5, 8, 10 and 14 say.

5. **The same line in a storm.** *After the preview ([choice
   3984](../../decisions/2026-12-21.md#the-door-of-the-log)), as an option of an output.* A template written more
   than 100 times a second has the rest counted, and a line says how many were left out (`... and 4,812 more like
   it in the last second`), so that a loop that fails cannot fill a disk or a collector. The first lines of every
   second are always written.

6. **Where lines go.** *Decided when the log was gone over ([choices 3975 and 3977 to
   3981](../../decisions/2026-12-21.md#the-door-of-the-log), [3986 and
   3987](../../decisions/2026-12-21.md#the-order-of-the-console-and-the-end-of-an-output), [4001 to
   4010](../../decisions/2026-12-21.md#the-rings-of-the-log-and-the-console-fed-by-them), [4011 to
   4017](../../decisions/2026-12-21.md#the-outputs-of-the-log)), and built.* The console, the
   standard error unless `Log.toFile` names a file ([3009](../../decisions/2026-12-06.md#the-log-into-a-file)),
   takes every line, as text or as JSON, or those from the level `Log.setConsoleLevel` gives it. Any other place is an output of the program's or of a package, through
   one door:

   ```sg
   public interface ILogOutput : ISendable {
       async Result<void, LogOutputError> writeAsync(ref this, read LogBatch batch, read CancellationToken token)
   }

   async Result<void, string> main() {
       var options = LogOutputOptions { level = LogLevel.Warn }
       var toTable = Log.sendTo(TableOutput { db = db }, options)   // ends where `main` does, at a `try` too
       try await serveAsync()                                         // the program's work
       return Ok()                                                    // what is left is written, then it ends
   }
   ```

   An output takes the lines a batch at a time, and writes them as it can: a table of a database with
   `executeBatchAsync`, one trip for each batch; a collector over a socket. One that holds what must be closed is
   `IDisposable` ([3947](../../decisions/2026-12-21.md#an-end-that-waits-disposeasync)), and the interface grows
   by methods with bodies. `LogOutputError` is an open union of `Io(IoError)` and `Other(string)`, after which the
   batch is given again, and `Refused(string)`, after which it is left out. Each line of a
   batch is a `LogRecord`, a view lent from it and never kept past it: the time in UTC, the level, the category,
   the message, the template with its file and its line, and the fields, each a `LogValue` (`Text`, `Whole`,
   `Fraction`, `Truth`, open). `writeText` and `writeJson` write one at the end of a text the output keeps, as the
   console does.

   **The path of a line.** The caller writes the level, the time, the address of the template and its values as
   they are into a ring of its thread, about 64 KiB, made at its first line: no lock, no allocation, no format and
   no call of the system, so `Log.info` waits for nothing, in a `lock` block and in an async function as anywhere.
   A thread of the runtime puts the lines of the threads in order by a monotonic stamp, formats each batch once,
   writes it to the console with one `write`, and gives it to each output. A value's text is cut at 16 KiB, at the
   start of a character, and says how many bytes it had (`…(1048576 bytes, cut)`), so a line, about 60 KiB at
   most, fits in an empty ring. `Log.sendTo` gives an output a task of the runtime, at any time and one call for
   each output; each reads from a place of its own, so one that falls behind drops its own lines alone, counted,
   and its next batch says how many in a `Warn` of the category `std.log` (`412 lines were left out`). An output
   is given a batch a second after its first line or at 512 lines; a batch it did not take is given again each
   second, the lines after it kept within its `capacity` of 2048 lines and its `capacityBytes` of 8 MiB, the newest
   left out past either, and the console is told once when it fails and once when it takes lines again. A thread that finds its ring full writes the rings out itself, then puts its line
   in, so the console loses no line; a line too large, or made while eight lines are being made on its thread,
   has `1 line was left out` in its place.
   `Log.sendTo` gives back a `LogFeed`, which ends with `disposeAsync`:
   where it ends, at the end of its block, at a `return` or at a `try` that leaves it, what is left is written
   within `closeTime`, 5 s unless the options say otherwise, then the output is ended, and only then does the
   function go on. So no way out of a
   program forgets to empty an output, and the lines that tell why it failed reach it; the tasks the function
   lets go that were made after the feed have gone out before it ends, and their last lines with them. A feed
   with no name does not compile, and one ends only in an async function. A line an output writes while it
   writes goes to the console alone, and an output that fails is told on the console once, as a file that fails
   is ([3010](../../decisions/2026-12-06.md#the-log-into-a-file)). On a panic, at a normal end and on a signal
   that ends the program, the rings are written out to the console first: only `SIGKILL` or a loss of power loses
   a line; a signal (SIGINT, SIGTERM, SIGHUP, SIGQUIT, Ctrl-C on Windows) that no program listens for waits half
   a second at most for them. A panic ends no feed, so an output is given nothing more after it. A `print`, a
   `printError` and a write to `Stdout` or `Stderr` first have the lines of the log before them written out, so
   what a program writes to its two streams comes out in the order it was written, on a terminal, in a pipe or in
   one file; a write that finds no line waiting reads the counts of the rings. `Log.toFile`, `Log.toFileAsync`
   and `Log.toStandardError` write out the lines before them where they went, then change where the next go, so
   a program reads the file it logs to after one of them. Interpreted, a line is written where it ends, the order
   the rings give, and the outputs read one queue behind a lock, with the same behaviour.

   The journal of systemd, syslog and the event log of Windows are outputs of packages through this door, after
   the preview ([3984](../../decisions/2026-12-21.md#the-door-of-the-log)).

7. **Lines kept for a test.** *Not taken ([choices 3982](../../decisions/2026-12-21.md#the-door-of-the-log) and
   [3987](../../decisions/2026-12-21.md#the-order-of-the-console-and-the-end-of-an-output)).* A test gives the
   lines to an output of its own that keeps them in memory, and reads them after its feed has ended, in an async
   function it waits for with `.wait()`; a function only a test calls would be an addition for tests (3711).

## Metrics

8. **Counters, gauges and histograms are fields of a program's state,** shared and atomic, as a source of a database
   is. *Decided before the part started ([choice
   3138](../../decisions/2026-12-08.md#metrics-baggage-and-the-format-of-otlp)).* SG has no globals, so there is no
   registry every module adds to: the server, the pools, the client and the database of `std` keep theirs, and the
   program gives the exporter its own beside them, and those of a package it uses when it wants them sent.

9. **Counted without a lock.** *Decided before the part started ([choice
   3138](../../decisions/2026-12-08.md#metrics-baggage-and-the-format-of-otlp)).* An increment adds to the slot of
   its worker, the slots added when they are read; a histogram's buckets are OpenTelemetry's exponential ones, kept
   the same way, so that a time is counted with no lock and no allocation.

10. **Named as OpenTelemetry names them:** `http.server.request.duration` in seconds, `http.server.active_requests`,
    `db.client.connection.count`, `http.client.request.duration`, with the route's template, never its path, as an
    attribute. A metric keeps at most 2,000 sets of attributes, OpenTelemetry's default, and counts the rest under
    one set that says they overflowed.

11. **Read or sent:** Prometheus's format of text at `/metrics`, on a listener of its own that the settings name
    (not the public one); or OTLP over HTTP, sent every 60 s by a task of its own through the client of part 14.
    *OTLP's format was decided before the part started ([choice
    3140](../../decisions/2026-12-08.md#metrics-baggage-and-the-format-of-otlp)).* OTLP goes in Protocol Buffers
    (`http/protobuf`): its messages are few and fixed, so `std` writes them by hand, with no coder of Protocol
    Buffers in general and no code made from `.proto` files.

## Traces

12. **W3C's trace context everywhere.** *Decided before the part started ([choice
    3139](../../decisions/2026-12-08.md#metrics-baggage-and-the-format-of-otlp)).* `traceparent` read from a request
    (part 6), sent on every call of the client (a handler of [part 14](http-client.md#the-chain-of-handlers)), and
    the trace written in every line of the log; `tracestate` passed on as it came. Baggage is not passed on: it
    carries what a program put in it to every service it calls, a third party's included, where OpenTelemetry's SDKs
    pass it on by default (their propagators are `tracecontext,baggage` unless told).

13. **Spans made by `std`:** one for a request, one for each call of the client, one for each command of a
    database (its text, never its values, [`sql.md`, proposal 17](sql.md#errors)); a program makes its own with
    `ctx.span("charge")`, ended where its owner ends. What the span of a request writes of its path, which
    OpenTelemetry names `url.path`, is decided with this part; the lines write the template of the route and not the
    path ([choice 3145](../../decisions/2026-12-08.md#what-the-log-writes-of-a-value-and-of-a-request)).

14. **Sampled by the parent:** a request that comes with a sampled trace is sampled, one without is sampled at the
    ratio of the settings (1 in 100 by default when traces are on). A span that is not sampled costs its
    identifiers and nothing else.

15. **Sent without waiting:** spans are put in a queue of 2,048 and sent in batches of 512 every 5 s by OTLP over
    HTTP, OpenTelemetry's defaults; a full queue drops the newest and counts them, and a request never waits for
    an exporter.

## The runtime's own

16. **What only the runtime knows,** as metrics: the memory of the process and what `std`'s pools hold; tasks
    running and waiting; and the delay of each worker's loop, the time between a task being ready and its running,
    which is the first sign of a server that is behind.

## Not taken

- **A writer of the log called on the caller's thread,** as Go's `slog.Handler`, .NET's `ILoggerProvider` and
  Rust's `log::Log` are: an output that waits would make the caller wait (3977).
- **A context of a task that carries fields** (.NET's scopes over `AsyncLocal`, Java's MDC): the language has no
  globals and nothing local to a thread (3976).
- **A plain text as a line:** 3974.
- **`trySend` on a channel, to queue the lines in SG:** a full queue cannot wait, and the rings of the runtime take
  no lock (3978); 1283 stands.
- **`Log.capture`:** 3982.
- **A global registry of metrics, or a global tracer:** SG has no globals; each is a value of the state.
- **OpenTelemetry's whole SDK and API:** its views, its exemplars, its logs sent by OTLP; a collector reads the lines
  of proposal 1 from the standard error.
- **OTLP in JSON:** proposal 11. OpenTelemetry's specification of exporters says an SDK should send `grpc` and
  `http/protobuf`, must send one of them, and may send `http/json`; Grafana Cloud takes JSON ideally only for
  testing with little traffic.
- **Baggage:** proposal 12.
- **A word on a field for the log alone** (`[sensitive]`, proposed first): the same field would still be written by
  `print`, by the message of an error and in an answer. *Decided before the part started ([choice
  3144](../../decisions/2026-12-08.md#what-the-log-writes-of-a-value-and-of-a-request)).*
- **A classification of data, with a redactor for each class** (.NET's `Microsoft.Extensions.Compliance`):
  attributes that the logs alone read, so a value of a classified type logged whole is written in clear, through its
  `ToString()`; here a type holds what is never written, on every path (proposal 4). *Decided before the part
  started ([choice 3144](../../decisions/2026-12-08.md#what-the-log-writes-of-a-value-and-of-a-request)).*
- **A pseudonym of a value** (.NET's `HmacRedactor`): [deferred](../../deferred.md) until a program needs one.

## What the language gains

`Template<R>`, the second slice of [the template](template.md#the-slices), a template lent to a function, built
first as a feature any program can use ([choice 3973](../../decisions/2026-12-21.md#the-door-of-the-log); built,
[3988 to 3993](../../decisions/2026-12-21.md#a-template-lent)):
`LogText` takes it, as `Message` will, and the rule of the compiler of 1447 that kept a line that is off from
building anything goes. Nothing else: the rings are the runtime's, as its scheduler is.

## What it costs, and how it is measured

- **A line:** text and JSON, a million lines from one task and from eight, to the console and to an output,
  against .NET's `ILogger` with its JSON console, Go's `slog`, Rust's `tracing` and `Log` before the rings; a line
  that is off, as today. Measured with the modules
  ([3310](../../decisions/2026-12-11.md#the-start-of-the-part-of-cryptography)).
- **A count and a time in a histogram,** from one thread and from all of them at once, against .NET's `Meter`, Go's
  Prometheus client and Rust's `metrics`.
- **The server of part 5 with all of it on** (a line for each request in JSON, the metrics, traces sampled at 1 in
  100) against all of it off: answers a second, and the time of each.

## The slices

1. **The log, before the preview** ([choice 3985](../../decisions/2026-12-21.md#the-door-of-the-log)), in four
   pull requests: `Template<R>` (built); then `LogText`, the records, `Logger`, the categories, the levels and JSON (built, [3994 to 3997](../../decisions/2026-12-21.md#lines-with-fields-loggers-and-json)); then
   the rings and the console fed by them in the order of what the program writes (built, [4001 to
   4010](../../decisions/2026-12-21.md#the-rings-of-the-log-and-the-console-fed-by-them)); then the door, `sendTo`
   and its `LogFeed`, and the proof outside `std`, an output into a table of SQLite and one over TCP (built, [4011 to
   4017](../../decisions/2026-12-21.md#the-outputs-of-the-log)).
2. **Metrics:** counters, gauges and histograms by worker, `/metrics`, the names of `std`'s parts.
3. **Traces:** spans of `std`, sampling, the queue, OTLP's messages in Protocol Buffers over HTTP for traces and
   metrics.
4. **The same line in a storm, and the journal of systemd, syslog and the event log of Windows,** outputs of
   packages through the door (3984), and the runtime's own metrics.

Each slice is tested interpreted and compiled, under the sanitizers; what is sent is read back by OpenTelemetry's
collector and by Prometheus in the tests; each is measured before and after, the two taken in turns, the first
with the modules (3310).
