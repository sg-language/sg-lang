# A day and a time of day

*A page of [the foundation](README.md) that [choice 3889](../../decisions/2026-12-20.md#reading-the-rows-of-a-database)
asks for: a day without its time and a time of day, each a parameter and a column of its kind, each in a pull request
of its own, after reading and before transactions. Written on 20 December 2026, before any of it is built. The
proposals are numbered on this page, and get the numbers of choices when they are gone over together.*

*Decided on 20 December 2026 as written ([choices 3918 to
3929](../../decisions/2026-12-20.md#a-day-and-a-time-of-day)): proposal 1 is choice 3918 and the others follow
it, to 11 as 3928, and what is not taken, the two slices and what is measured are 3929. The first slice, `Date`,
was built the same day, and the second, `TimeOfDay`, on 21 December: both are built.*

**On this page:** [What they are for](#what-they-are-for) · [Where SG stands](#where-sg-stands) ·
[How others do it](#how-others-do-it) · [The types](#the-types) · [Making one](#making-one) ·
[Counting days and times](#counting-days-and-times) · [Their texts](#their-texts) ·
[Read and written by the foundation](#read-and-written-by-the-foundation) · [Not taken](#not-taken) ·
[What grows without breaking](#what-grows-without-breaking) ·
[What the language gains](#what-the-language-gains) · [What it costs](#what-it-costs-and-how-it-is-measured) ·
[The slices](#the-slices)

## What they are for

A day without its time is what a person means by a date: a birthday, the day an invoice falls due, a holiday, the
nights of a booking at a hotel, the days a report covers. It names the same day wherever it is read: 20 December is
20 December in Istanbul and in Los Angeles, though the moments of that day are eleven hours apart in the two. A time
of day is what a clock shows with no day: a shop opens at 09:00, an alarm rings at 07:30, a job runs at 02:00 each
night, a lesson is on Tuesdays at 18:00. Neither is a moment: the moment of 09:00 is known only with its day and its
place.

Databases keep both: SQL's `DATE` and `TIME`, PostgreSQL's `date` and `time`, SQL Server's `date` and `time`, MySQL's
`DATE`. JSON passes them as texts, `"2026-12-20"` and `"09:30:00"`, which JSON Schema's and OpenAPI's `format: date`
name, and which HTML's `<input type="date">` and `<input type="time">` send.

## Where SG stands

- **A moment, and no day:** a `DateTime` is a moment in UTC, the nanoseconds since 1970 in a `long`, for the years
  1677 to 2262; a `DateTimeOffset` is a moment as the clocks of a place show it. A program keeps a day as a `DateTime`
  at midnight, as programs of .NET did before its sixth version: in UTC it is the right day, and seen with `toLocal()`
  west of Greenwich it is the day before. A birth date before 1677 is no `DateTime` at all. Or the program keeps
  three numbers, or a text, and checks them itself.
- **What is there to build on:** `DayOfWeek`, `DateError`, and in `time.sg` the algorithms of Howard Hinnant that
  turn a count of days into a year, a month and a day and back, private to it.
- **[The model of `fields.md`](fields.md#kinds-of-their-own)** has five kinds of their own, a `DateTime`, a
  `DateTimeOffset`, a `Duration`, a `decimal` and a `Uuid`. `DbValue` has `Time`, which is a moment. The SQLite of
  the example reads a column declared `datetime` or `timestamp` as a moment, and a column declared `date` waits for
  the type of a day ([choice 3887](../../decisions/2026-12-20.md#reading-the-rows-of-a-database)).

## How others do it

| | A day | A time of day | What was taken back, or stays |
|---|---|---|---|
| .NET | A `DateTime` at midnight until .NET 6 (2021), then `DateOnly`, the years 1 to 9999 | A `TimeSpan` until .NET 6, then `TimeOnly`, to 100 nanoseconds | A day kept as a `DateTime` moved by a day when it was taken to another zone. `DateOnly` is not `Date` because Visual Basic's `Date` is a `DateTime`, and `DateTime.Date` gives a `DateTime`. `System.Text.Json` read the two types from .NET 7; EF Core wrote them to SQL Server from its version 8, which also read `date` and `time` columns as them where it had read `DateTime` and `TimeSpan`, a breaking change. `TimeOnly - TimeOnly` goes round the clock: 01:00 less 03:00 is 22 hours, where PostgreSQL gives minus 2 |
| Java | `java.util.Date` (1996), a moment despite its name, and `java.sql.Date`, a moment at midnight in the zone of the JVM; `LocalDate` since Java 8 (2014) | `java.sql.Time`, a moment of 1 January 1970; `LocalTime` since Java 8 | "Local" means there a day or a time of no place, where everywhere else it means the zone of the machine. `LocalTime.toString()` leaves out seconds that are 0, `10:15`, so a time has two texts. `plusMonths` takes the last day of a shorter month: 31 March and a month is 30 April |
| Go | None: a `time.Time` at midnight, in UTC or the zone a driver chose | None | Asked for since 2017 ([golang/go#19700](https://github.com/golang/go/issues/19700)) and not in the library; programs take `cloud.google.com/go/civil`, with `civil.Date` and `civil.Time`, or another package with types of its own |
| Python | `date`, the years 1 to 9999 | `time`, to the microsecond, with no arithmetic | `datetime` is a subclass of `date`, so a moment passes where a day is asked for, and `date < datetime` is a `TypeError` |
| Rust | None in its library; the crate chrono's `NaiveDate`, jiff's `civil::Date` (2024), the years -9999 to 9999 | chrono's `NaiveTime`, jiff's `civil::Time` | chrono's "naive", taken from Python, names what the type lacks |
| JavaScript | `Date` (1995), a moment, copied from `java.util.Date` | None | Temporal, which comes in its place, names them `PlainDate` and `PlainTime`: the short name was a moment's |
| SQL | `DATE`: PostgreSQL's `date` runs from 4713 BC to 5874897 AD and has `infinity`; SQL Server's `date` the years 1 to 9999; MySQL's `DATE` 1000 to 9999 | `TIME`: PostgreSQL's `time`, to the microsecond, up to `24:00:00`; SQL Server's `time`, to 100 nanoseconds; MySQL's `TIME`, from -838:59:59 to 838:59:59, a span as much as a time of day | PostgreSQL's manual does not recommend its `time with time zone`, kept for old programs and for the standard |

What SG takes from them, by what they had to take back ([choice
3146](../../decisions/2026-12-08.md#growing-without-breaking)):

- **Two types of `std`, there before programs need them,** so that none keeps a day as a moment (.NET and Java
  before their new types) or takes a package of its own for one (Go).
- **The short names, `Date` and `TimeOfDay`,** and no word for what the type lacks (`Only`, `Local`, `Naive`,
  `Plain`): in SG `Date` is free, and a `DateTime` was never a day.
- **Their JSON and their columns in the pull request of the type,** not one and two versions after it (.NET).
- **One text each, written and read back** (Java's two).
- **A difference of two times that can be negative,** as PostgreSQL's (.NET's goes round the clock).

## The types

1. **`Date` is a day of the calendar, with no time and no place:** a struct of `std` of 4 bytes, the days since
   1970-01-01 in an `int`, copied; `ICopyable`, `IEquatable`, `IHashable`, `IComparable` and `IFormattable`, as
   `DateTime` is, and in order by the day. It holds the years 1 to 9999 of the Gregorian calendar, also before it was
   in use, as `DateTime` counts: the days whose text has four digits for its year, as .NET's `DateOnly`, Python's
   `date` and SQL Server's `date` hold. A birth date of 1600 and the end of a lease in 2400 are dates, though neither
   is a `DateTime`. Its field is `std`'s own, so it has no zero value ([the zero value of each
   type](../../decisions/2026-12-08.md#the-zero-value-of-each-type)): a field of type `Date` is given in every
   literal, and one that may be missing is a `Date?`.

2. **`TimeOfDay` is a time a clock shows, with no day and no place,** from `00:00:00` to `23:59:59.999999999`: a
   struct of 8 bytes, the nanoseconds since midnight in a `long`, as `DateTime` and `Duration` count them; the same
   five interfaces, in order by the time, and no zero value. `TimeOfDay`, not `Time`: `time` is the module of all of
   them, a `DbValue.Time` is a moment, and "a time" is a span too. It has no `24:00:00`, which PostgreSQL takes as
   the end of a day, the next day's `00:00:00` ([proposal 11](#read-and-written-by-the-foundation)).

## Making one

3. **`Date.of(year, month, day)` and `TimeOfDay.of(hour, minute, second)`,** each a `Result<_, DateError>`: the parts
   are checked as `DateTime.utc` checks them, the month before the day so that the day is checked against it
   (`InvalidDay` for 30 February, and for 29 February of a year that is not a leap year), and then the range
   (`OutOfRange`). A part of a second comes by `plus` or by `parse`. `TimeOfDay.midnight()`, `00:00:00`, is a
   value with no `Result`, since the moments of a day start there (proposal 5).

   ```sg
   var due = try Date.of(2027, 1, 31)
   var opens = try TimeOfDay.of(9, 0, 0)
   ```

4. **A moment gives its day and its time of day:** `date()` and `timeOfDay()` of a `DateTime` give them in UTC, and
   those of a `DateTimeOffset` as the clocks of its place show them. Today where the program runs is
   `DateTime.now().toLocal().date()`, and in a test `clock.utcNow().toLocal().date()`. There is no `Date.today()`:
   which day it is depends on the place, and a server in UTC that asks for its own day gives a user in Istanbul
   yesterday until 03:00 there (.NET's `DateTime.Today` and Java's `LocalDate.now()` take the zone of the machine).
   The place the program means is written where the day is read.

5. **A day and a time give a moment by the place they are at:** `day.atUtc(time)` is a `Result<DateTime,
   DateError>`, `OutOfRange` outside the years of a `DateTime`, and `day.atLocal(time)` gives a `DateTimeOffset` as
   `DateTimeOffset.local` gives one: `SkippedLocalTime` for a time the clocks of the place skip, the earlier of a
   time they show twice.

   ```sg
   // The moments of a day in UTC: from its midnight to the next.
   var from = try day.atUtc(TimeOfDay.midnight())
   var to = try day.plusDays(1).atUtc(TimeOfDay.midnight())
   ```

## Counting days and times

6. **A `Date` counts in days and months:** `plusDays(int count)`, `plusMonths(int count)` and `daysSince(Date
   earlier)`, a negative count going back. `plusMonths` gives the last day of a month too short for the day: 31
   January and a month is 28 February, or the 29th in a leap year, as Java, .NET, Temporal and PostgreSQL's `date +
   interval '1 month'` give it; a year is `plusMonths(12)`. `daysSince` is negative when `earlier` is later, as
   `DateTime.since` is. A day outside the years 1 to 9999 is a panic in every build, as an index outside a list is:
   the count is checked, never wrapped. `year()`, `month()` and `day()` give its parts, and `dayOfWeek()` a
   `DayOfWeek`.

7. **A `TimeOfDay` goes round midnight:** `plus(Duration span)` and `minus(Duration span)` give the time the clock
   shows then, 23:30 and an hour being 00:30, as Java's, .NET's and Temporal's do; the day it crosses is not
   counted, and a program that needs it adds the span to a moment. `since(TimeOfDay earlier)` is a `Duration`,
   negative when `earlier` is later: 01:00 since 03:00 is minus 2 hours, as PostgreSQL's `time - time` and Java's
   `Duration.between` give, where .NET's gives 22 hours. .NET's answer is the right one for a night shift from
   22:00 to 06:00, and the wrong one for two times taken in the wrong order; a negative span says which it is, and
   a night shift adds a day to it. `hour()`, `minute()`, `second()` and `nanosecond()` give its parts.

## Their texts

8. **A `Date` is written `2026-12-20`,** RFC 3339's `full-date`, and `Date.parse` reads that and nothing else:
   `InvalidText` where a text stops being one, then the parts checked as `of` checks them. The forms of a country,
   `20.12.2026` or `12/20/2026`, are not read: which is which is the culture's, as [`localization.md`, proposal
   10](localization.md#numbers-dates-and-case) writes a date in a message.

9. **A `TimeOfDay` is written `09:30:05`, its seconds always,** and the part of a second in 3, 6 or 9 digits when
   there is one, `09:30:05.120`, as `DateTime` writes it. `TimeOfDay.parse` reads that, with 1 to 9 digits after the
   point, and `09:30` with no seconds, which HTML's `<input type="time">` sends unless its step is set below a
   minute. One text is written: Java's `LocalTime` leaves out seconds that are 0, and a program that compares texts
   sees `10:15` and `10:15:00` as two times. No offset is read: RFC 3339's `full-time` and JSON Schema's `time` have
   one, which a time of day has not ([Not taken](#not-taken)).

## Read and written by the foundation

10. **Each is a kind of its own in the model** ([`fields.md`, proposal 15](fields.md#kinds-of-their-own)):
    `SpecialValue.Date` and `SpecialValue.TimeOfDay`, `SpecialKind.Date` and `SpecialKind.TimeOfDay`, new variants
    of a union and an enum that are `open`, on which no format breaks; a format that does not know them writes their
    texts. JSON writes the texts as strings, and reads them itself, as it reads a `Uuid`, so that one in another form
    says what it must be where it stands: `$.birthday: must be a date`, `$.opens: must be a time of day`. A format of
    bytes writes what it has for them: PostgreSQL its `date` and `time`.

11. **Wherever the foundation reads a value, it reads them.** A parameter of a command goes as `DbValue.Date` or
    `DbValue.TimeOfDay`, new variants of its `open` union: PostgreSQL's `date` and `time`, SQL Server's `date` and
    `time`. `get<Date>(i)` reads a `DbValue.Date` and a text `2026-12-20`; `get<TimeOfDay>(i)` a
    `DbValue.TimeOfDay` and a text `09:30:05` or `09:30`. A moment is not read as a day: the day of a `timestamptz`
    depends on the place, which the program says with `get<DateTimeOffset>(i).date()`, a value being read only by a
    type that holds it ([choice 3878](../../decisions/2026-12-20.md#reading-the-rows-of-a-database)). The SQLite of
    the example writes their texts, which SQLite's own `date()` and `time()` write and compare, and reads a column
    declared `date` as a `Date` and one declared `time` as a `TimeOfDay` for a text that is one (3887's rule). A
    PostgreSQL `time` of `24:00:00`, a `date` outside the years 1 to 9999 or at `infinity`, and a MySQL `TIME`
    outside a day are `OutOfRange`, never wrapped: `24:00:00` read as `00:00:00` would put the end of a day at its
    start.

## Not taken

- **The day or the time of the machine's place, read by itself** (`Date.today()`, `TimeOfDay.now()`): proposal 4.
- **A date and a time with no place** (Java's `LocalDateTime`, Temporal's `PlainDateTime`, PostgreSQL's
  `timestamp`): a picture of a calendar and a clock, which is a moment only with its place. The moment a program
  means is a `DateTime`, and PostgreSQL's own wiki asks programs not to keep moments in a `timestamp`; a meeting
  fixed to the clocks of a city, kept as a day, a time and the city, waits for zones by name. The driver of
  [part 13](postgres.md#the-driver-of-the-example) reads a `timestamp` as a moment in UTC, as one of SQLite with no
  offset is read, in a connection whose zone is UTC ([choices 3940 and
  3944](../../decisions/2026-12-21.md#postgresql-through-libpq-and-a-socket-of-c)).
- **A time with an offset and no day:** PostgreSQL's `time with time zone`, which its manual does not recommend,
  and RFC 3339's `full-time`, JSON Schema's `time`.
- **A year and a month, or a month and a day** (Temporal's `PlainYearMonth` and `PlainMonthDay`): the first day of
  the month, or two numbers.
- **Other texts, and those of a culture** (proposal 8).
- **`24:00:00`, and a leap second `23:59:60`.**
- **A difference that goes round the clock** (.NET's, proposal 7).
- **Calendars other than the Gregorian.**

## What grows without breaking

- **`dayOfYear`, `daysInMonth`, `isLeapYear`, the week of ISO 8601,** methods of the type, should programs ask for
  them.
- **The days since 1970 as a number,** `unixDays` and `fromUnixDays`, for a format that keeps a day so (Arrow's,
  Parquet's and Avro's `date`, CBOR's tag 100), when one comes.
- **A date and a time with no place, and zones by name,** which a meeting fixed to the clocks of a city needs.
- **Another text read by `parse`,** each one a text that was an error.

## What the language gains

Nothing: both are structs of `std`, written in SG beside `DateTime`. The model gains two kinds, and `DbValue` two
variants.

## What it costs, and how it is measured

Nothing is measured with this work; they are measured with the module `time` at the measurement before the preview:
`parse` and the text of 10 million of each, `plusMonths` and `daysSince`, against .NET's `DateOnly` and `TimeOnly`,
Go's `civil` and Rust's jiff. Neither allocates, but for a text written into a new `string`.

## The slices

1. **`Date`:** the type, `of`, `parse` and its text, `plusDays`, `plusMonths`, `daysSince`, its parts and
   `dayOfWeek`, `date()` of the two moments; its kind, JSON, the parameter and the column, and SQLite's `date`.
   Tested on the days around the ends of months and of leap years, on the ends of its range, and on every day of
   the years 1 to 9999 written and read back. The page of the library on the site, `sg help`, and the page from Rust
   to SG (chrono's `NaiveDate`, jiff's `civil::Date`).
2. **`TimeOfDay`:** the type, `of`, `midnight`, `parse` and its text, `plus`, `minus`, `since`, its parts,
   `timeOfDay()` of the two moments, and `atUtc` and `atLocal` of a `Date`; its kind, JSON, the parameter and the
   column, and SQLite's `time`. Tested on midnight crossed both ways, every second of a day written and read back,
   and a time the clocks of a place skip.

Each slice is tested interpreted and compiled, and under the sanitizers.
