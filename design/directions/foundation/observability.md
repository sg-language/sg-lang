# The log, metrics and traces

*Part 17 of [the foundation](README.md). Written on 8 December 2026, before any of it is built. Nothing here is
decided until the part starts and this page is gone over together (choice
[3069](../../decisions/2026-12-07.md#the-tagline-and-the-foundation)); the proposals are numbered on this page, and
get the numbers of choices then. The log keeps what choices
[3008 to 3012](../../decisions/2026-12-06.md#the-log-into-a-file) decided: no writer behind an interface, each line
one write, a file of its own that the log reopens, a full disk that does not stop a server; 3011 left structured
lines, lines kept for a test, and the logs of the systems, which this page takes up. Some were decided before the
part started, on 8 December 2026, each marked where it stands: the template of a line (proposal 1, choice 3137),
what is never written (proposal 4, choice 3144), metrics as fields of the state, counted without a lock (proposals 8
and 9, choice 3138), OTLP in Protocol Buffers (proposal 11, choice 3140), and baggage not passed on (proposal 12,
choice 3139).*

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
  part 8 writes a line for each request ([part 8, proposal 20](http-middleware.md#the-log-of-requests)); a pool of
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

1. **A line's values become its fields:**

   ```sg
   ctx.log.info($"order {order.id} placed for {customer.id}, total {total}")
   ```

   written as text, `info order 7 placed for 42, total 99.50`, or, when the settings say `json`, as one line of
   JSON with the template and each value apart:

   ```json
   {"time":"2026-12-08T09:14:03.120Z","level":"info","message":"order 7 placed for 42, total 99.50","template":"order {order.id} placed for {customer.id}, total {total}","order.id":7,"customer.id":42,"total":99.5,"traceId":"4bf92f35...","route":"orders.place"}
   ```

   It is the template of [`Message`](localization.md#a-message), [`SqlText`](sql.md#commands) and
   [`Url`](http-client.md#addresses) a fourth time, decided before the part started ([choice
   3137](../../decisions/2026-12-08.md#a-template-one-feature-for-texts-kept-apart)): a `$"..."` given to `LogText`
   keeps its template and its values apart, each value with the name it is written by (`order.id`), so a collector
   counts the lines of one template whatever their values. A line that is off formats nothing, as today. Each line
   is still one write (3009).

2. **The fields of a request:** `ctx.log` is a value that carries the trace, the span, the route and the user's
   identifier (never a name or an email), added to each line written through it; `Log.info` stays as it is for a
   program with no request. A program makes its own (`log.with("job", job.id)`) for work of its own.

3. **Levels for each part of a program:** `Log.of("shop.orders")` names a category, and the settings give a level
   for each (`"log": { "levels": { "std.http": "warn", "shop.orders": "debug" } }`), the longest name that
   matches deciding.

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

5. **The same line in a storm:** a template written more than 100 times a second has the rest counted, and a line
   says how many were left out (`... and 4,812 more like it in the last second`), so that a loop that fails cannot
   fill a disk or a collector. The first lines of every second are always written.

6. **Where lines go:** the standard error (the default, which a container's collector reads) or a file (3009), and
   now the journal of systemd, with each field a field of the journal, and the event log of Windows. Syslog over
   its socket is taken when a program asks; there is still no writer of the program's own (3008).

7. **Lines kept for a test:** in a `test` block, `Log.capture()` keeps the lines its task writes, to be read and
   checked; outside one it does not compile.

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

- **A writer of the log behind an interface:** 3008.
- **A global registry of metrics, or a global tracer:** SG has no globals; each is a value of the state.
- **OpenTelemetry's whole SDK and API:** its views, its exemplars, its logs sent by OTLP; a collector reads the lines
  of proposal 1 from the standard error.
- **OTLP in JSON:** proposal 11. OpenTelemetry's specification of exporters says an SDK should send `grpc` and
  `http/protobuf`, must send one of them, and may send `http/json`; Grafana Cloud takes JSON ideally only for
  testing with little traffic.
- **Baggage:** proposal 12.
- **Levels changed while the program runs:** settings are read once (part 6).
- **A word on a field for the log alone** (`[sensitive]`, proposed first): the same field would still be written by
  `print`, by the message of an error and in an answer. *Decided before the part started ([choice
  3144](../../decisions/2026-12-08.md#what-the-log-writes-of-a-value-and-of-a-request)).*
- **A classification of data, with a redactor for each class** (.NET's `Microsoft.Extensions.Compliance`):
  attributes that the logs alone read, so a value of a classified type logged whole is written in clear, through its
  `ToString()`; here a type holds what is never written, on every path (proposal 4). *Decided before the part
  started ([choice 3144](../../decisions/2026-12-08.md#what-the-log-writes-of-a-value-and-of-a-request)).*
- **A pseudonym of a value** (.NET's `HmacRedactor`): [deferred](../../deferred.md) until a program needs one.

## What the language gains

Nothing new: `LogText` takes a template ([choice
3137](../../decisions/2026-12-08.md#a-template-one-feature-for-texts-kept-apart)), a feature of the language with a
[page of its own](template.md), as `Message`, `SqlText` and `Url` do; `Log.capture` is a function only a `test`
block may call, as other functions of tests are.

## What it costs, and how it is measured

- **A line:** text and JSON, a million lines from one task and from eight, against .NET's `ILogger` with its JSON
  console, Go's `slog` and Rust's `tracing`; a line that is off, as today.
- **A count and a time in a histogram,** from one thread and from all of them at once, against .NET's `Meter`, Go's
  Prometheus client and Rust's `metrics`.
- **The server of part 5 with all of it on** (a line for each request in JSON, the metrics, traces sampled at 1 in
  100) against all of it off: answers a second, and the time of each.

## The slices

1. **The log:** `LogText`, JSON lines, `ctx.log` and its fields, categories and their levels, lines in a storm,
   `Log.capture`.
2. **Metrics:** counters, gauges and histograms by worker, `/metrics`, the names of `std`'s parts.
3. **Traces:** spans of `std`, sampling, the queue, OTLP's messages in Protocol Buffers over HTTP for traces and
   metrics.
4. **The journal of systemd and the event log of Windows,** the runtime's own metrics.

Each slice is tested interpreted and compiled, under the sanitizers; what is sent is read back by OpenTelemetry's
collector and by Prometheus in the tests; each is measured before and after, the two taken in turns.
