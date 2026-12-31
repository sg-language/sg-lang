# The measurement at the end

*Part 18 of [the foundation](README.md), the last. Written on 8 December 2026, before any of it is built. Nothing
here is decided until the part starts and this page is gone over together (choice
[3069](../../decisions/2026-12-07.md#the-tagline-and-the-foundation)); the proposals are numbered on this page, and
get the numbers of choices then. Choice [3071](../../decisions/2026-12-07.md#the-tagline-and-the-foundation) sets
every part against ASP.NET Core with Kestrel, Rust, Go and Zig, on Linux, with C beside them where it marks the
ceiling; [3067](../../decisions/2026-12-07.md#the-tagline-and-the-foundation) holds every module to four things:
safe in every case, faster than every rival on its work, low in memory and processor time, answering under load.
This page says how the end shows whether they hold. Some were decided before the part started, on 8 December 2026,
each marked where it stands: the rivals (proposal 1, choice 3142), the escaping of fortunes (proposal 2, choice
3143), the machines (proposal 10, choice 3141), and the services a program keeps in its state (proposal 4, choice
3158). Where the programs of the rivals and the load come from (proposals 5 and 9) was decided on 16 December 2026,
when the framework was gone over ([choice 3634](../../decisions/2026-12-16.md#the-framework-gone-over)).*

**On this page:** [What it is for](#what-it-is-for) · [Where SG stands](#where-sg-stands) ·
[The rivals](#the-rivals) · [The cases](#the-cases) · [Under load](#under-load) · [The rules](#the-rules) ·
[What is published](#what-is-published) · [Not taken](#not-taken) · [The slices](#the-slices)

## What it is for

Each part is measured before and after each of its changes, against its own rivals for its own work (a JSON
reader against .NET's and Rust's, a pool against Npgsql's). The end measures the whole: a program written as people
write a server, with its routing, its middleware, its JSON, its database, its log and its metrics, against the same
program in each rival, so that what a user of SG gets is measured, and not a part on its own.

## Where SG stands

- [`benchmarks/`](../../../benchmarks/README.md) holds the rules of fairness and of method
  ([how it is measured](../../../benchmarks/method.md)), and servers of SG against Rust, Zig and C: a store that
  speaks Redis's protocol, an HTTP server and a server of files beside nginx
  ([servers](../../../benchmarks/server.md)), and what they stand of clients that misbehave
  ([robustness](../../../benchmarks/robustness.md)).
- What SG is measured against is the best build of Go or Rust, within 5% in time, processor and memory (choices 4055 and
  4056); until 22 December 2026 it was Zig built `ReleaseFast` (choice 2389). 3067 asks for faster than every rival on its
  work, and 3071 names them, ASP.NET Core among them, whose behaviour the foundation takes.

## The rivals

1. **For each language, the framework its people use for the work, and its fastest one where that is another.**
   *Decided before the part started ([choice
   3142](../../decisions/2026-12-08.md#the-last-measurement-and-html-from-a-template)).*

   | | Used for the work | The fastest in ordinary use |
   |---|---|---|
   | .NET | ASP.NET Core with minimal APIs on Kestrel, Npgsql | The same, built with Native AOT as a second column |
   | Go | `net/http` with its router, pgx | fasthttp |
   | Rust | axum on hyper and tokio, sqlx or tokio-postgres | actix-web |
   | Zig | `std.http.Server` | http.zig |
   | C, the ceiling | | h2o, and nginx for files and TLS |

   SG is set against the best of each column on each case, and its own row says which one that was. A framework
   that is faster in ordinary use and is shown to us is added, and every case is run again.

## The cases

2. **TechEmpower's six,** written to its rules and its bytes: plain text, JSON, a query, twenty queries, twenty
   updates, and fortunes (a page of HTML from rows, its text escaped). They are the cases every rival has tuned for,
   so a number of SG's means what theirs mean. *How fortunes escapes was decided before the part started ([choice
   3143](../../decisions/2026-12-08.md#the-last-measurement-and-html-from-a-template)):* SG's fortunes writes its
   page with [`HtmlText`](template.md#htmltext), the template that escapes each value for its place in the page, as
   Go's `html/template` does, with no engine of views.

3. **A shop:** the program of [part 6](http-framework.md#the-program) grown to what a service is: 50 routes,
   authentication by a cookie, authorization, a body of JSON read and checked, two queries and a transaction on
   PostgreSQL, a call to another service through the client of part 14, a line of the log in JSON and the metrics
   for each request, over HTTPS. The same service is written in each rival by the rules of proposal 5; it measures
   what the middleware, the checks and the log cost together, which no case of TechEmpower does.

4. **The parts on their own,** each against its rivals as its page says: handshakes of TLS, HTTP/2 with h2load,
   WebSocket's echo and broadcast, compression at the levels of a server, the hash of a password, a row read into a
   struct. *Its services of the state were decided before the part started ([choice
   3158](../../decisions/2026-12-08.md#locks-and-input-and-output)):* the pool of `DbSource`, the pools of
   `HttpClient`, the table of a limiter of rate and the metrics are measured under load with one task and with
   1,000, each with its answers a second, its p99 and the time spent waiting for its lock, so that a lock every
   request takes shows what it costs.

## Under load

5. **A load at a fixed rate, not only as fast as it goes:** each case is run at rates from a tenth of the most a
   rival takes up to past the most SG takes, by a client that keeps its rate whatever the server does and counts a
   late answer from when it was due, so that a server that stalls is not measured only by the requests it let in:
   `oha` with `--latency-correction`, over HTTP/1.1 and HTTP/2, and h2load for the most a server answers, known tools and not a client of SG's own ([choice
   4401](../../decisions/2026-12-26.md#the-load-and-the-rivals-of-the-servers)). Reported at each rate: the 50th, 99th and 99.9th percentile of the time of an answer, the processor
   time a thousand answers cost, and the memory.

6. **Past the breaking point:** what each server does at twice the rate it takes: answers some in time and refuses
   the rest, or answers all of them late. A server that answers under load keeps the first.

7. **Idle and long:** 100,000 idle connections of HTTP/1.1, of HTTPS, of HTTP/2 and of WebSocket (the memory of
   each); a day at half the rate it takes, its memory at the start and at the end; the start of the program, its
   memory then, and the size of its file.

8. **Under attack, while it answers others:** the clients of [robustness](../../../benchmarks/robustness.md), and
   the attacks of [`http2.md`](http2.md#what-an-attacker-sends): the rate and the times of the others must hold
   ([`trials/web_trouble.py`](../../../trials/server/trouble.md), [choice 4636](../../decisions/2026-12-31.md#servers-whose-clients-are-not-good-ones)).

## The rules

9. **The rules of [how it is measured](../../../benchmarks/method.md#fairness) hold:** each rival written as its
   people write it, and taken from a source they wrote, so that no result can be put down to a rival written badly
   (choices 3634, 4401): the entries of HttpArena at a fixed commit, with its licence, which the people of each
   framework tune (TechEmpower's repository is archived since 24 March 2026); where there is none (the shop, a client, files), the
   library's own examples (`hyper`'s, axum's `examples/`, those of Go's documentation), the source and its
   commit written beside the program, and what is added to them kept small and marked. Each is built as they ship
   it (.NET's Release with its server's collector, Go's defaults, Rust's `--release`, Zig's `ReleaseFast`), the
   same work byte for byte, every case published, SG as it ships with every check it has.

10. **The same ground for all, in a cloud, by the hour.** *Decided before the part started ([choice
    3141](../../decisions/2026-12-08.md#the-last-measurement-and-html-from-a-template)).* Three machines of one
    type, in one group placed together, on Linux: the servers on one, the client on another, so that the client is
    never what is measured, and PostgreSQL on the third, the same for all. x86-64 is the main column; a network that
    holds 25 Gb/s, never one of "up to" that holds only in bursts. For instance AWS's `c7i.16xlarge`, 64 vCPUs on 32
    cores and 25 Gb/s, about 2.86 dollars an hour each: a whole campaign of one or two days costs about 200 to 400
    dollars, both estimates. A column on ARM64 (Graviton) may come after. The provider and the budget are asked when
    the slice of the ground starts. Each server is given the pools and the workers that are its best, found by
    trying, as TechEmpower's entrants are.

11. **Taken in turns:** each round runs every rival once, in an order that changes each round, five rounds at least,
    the median reported with its spread; never all the runs of one and then of the next, which shows differences
    that are not there.

## What is published

12. **A page of [`benchmarks/`](../../../benchmarks/README.md) for the end,** each case a table of every rival, the
    machines, the versions and the flags written beside it; the programs of the rivals in the repository, so that
    anyone can run them again. A case SG loses stays in its table, and goes into a list of where SG is behind its
    best rival, with what would mend it, as [slower than C](../../../benchmarks/slower-than-c.md) does for C; a loss
    is a fault to mend (3071), and the part it falls in is not finished until it is mended or its cause is a check
    of safety, named.

## Not taken

- **A number from one case as the headline:** the end is read as its tables.
- **Numbers taken on other machines,** HttpArena's included: SG's runs are its own, and its programs can be sent
  to HttpArena's once they hold here, beside its own runs and never in their place.
- **A rival slowed by its build or its settings:** proposal 9.

## The slices

1. **The ground:** the machines, their provider and budget asked first, `oha` and h2load, the harness that runs the
   rounds in turns and writes the tables.
2. **TechEmpower's six,** as soon as the parts they need are built (the server, JSON, routing, the driver of
   PostgreSQL, which is the driver of the example over libpq, [part 13](postgres.md): SG is measured over libpq
   there, as the fastest entries in C are); the cases of the parts with each part.
3. **The shop,** in SG and in each rival.
4. **Under load, idle and long, under attack;** the page published.

The harness gives every run a time limit and watches it, so that a server that hangs is reported as hung and does
not stop the rest.
