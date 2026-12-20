---
title: Time
description: Duration, Instant, DateTime, DateTimeOffset, Date and TimeOfDay, and the clocks under them.
sidebar_position: 5
---

# Time

A `Duration` is a span of time. An `Instant` is a reading of the monotonic clock, which never goes back, for
measuring how long something took. A `DateTime` is a moment of the calendar in UTC, and a `DateTimeOffset` the
same moment as the clocks of a place show it. A `Date` is a day of the calendar, with no time and no place, and a
`TimeOfDay` a time a clock shows, with no day and no place. All six are `ICopyable`, `IEquatable`, `IHashable` and
`IComparable`, and all but `Instant` are printed. They are written in SG, in the language's own module `std`, which
a program gets by naming one of them.

A method that compares (`compare`) takes the other value as `read`: `a.compare(b)`. `<`, `==` and the
others need nothing written.

## `Duration`

A count of nanoseconds in a `long`; it may be negative. Its arithmetic follows the rule of the numbers: an
overflow panics in a debug build and in a test, and wraps in a release build.

| Signature | What it does |
|---|---|
| `Duration Duration.fromNanoseconds(long count)`, `fromMicroseconds`, `fromMilliseconds`, `fromSeconds` | A span of so many units |
| `long nanoseconds(read this)`, `microseconds`, `milliseconds`, `seconds` | The whole units in the span, cut toward zero |
| `double totalSeconds(read this)` | The span in seconds, with the fraction |
| `Duration plus(read this, Duration other)`, `minus(read this, Duration other)` | The sum, the difference |
| `Duration times(read this, long factor)` | The span `factor` times |
| `int compare(read this, read Duration other)` | Negative, 0 or positive |
| `Result<Duration, NumberError> Duration.parse(read string text)` | The span of a text as `print` writes it: a whole number, as many digits after the point as its unit holds, and the unit, `ns`, `µs` (or `us`), `ms` or `s`; `Invalid` at the byte where the text stops being one, `OutOfRange` for a span longer than a `Duration` holds |

`print` writes it in the unit its size calls for, with the fewest digits after the point: `1.5s`, `250ms`, `3µs`,
`-2ms`, `0s`. Seconds stay seconds: `90s`. `Duration.parse` reads that text back, so a span written into a format
people read comes back as it was ([Reading a value from a format](encoding.md#reading-a-value-from-a-format)); a
text of several units, `1m30s`, is not one.

```sg
void main() {
    var step = Duration.fromMilliseconds(1500)
    print(step)
    print($"{step.seconds()} {step.milliseconds()} {step.totalSeconds()}")
    print(Duration.fromSeconds(90))
    print(Duration.fromMicroseconds(3))
    print(Duration.fromNanoseconds(-2000000))
    var total = step.plus(Duration.fromMilliseconds(250)).times(2)
    print(total)
    print(total.minus(Duration.fromSeconds(4)))
    print($"{step < total} {step.compare(total)}")
    print(Duration.parse("-1.25s") ?? Duration.fromSeconds(0))
    match Duration.parse("1m30s") {
        Ok(span) => print(span)
        Error(e) => print($"not a span: {e}")
    }
}
```

It prints:

```text
1.5s
1 1500 1.5
90s
3µs
-2ms
3.5s
-500ms
true -1
-1.25s
not a span: Invalid(1)
```

## `Instant`

| Signature | What it does |
|---|---|
| `Instant Instant.now()` | Reads the monotonic clock; on Linux and macOS it stops while the machine sleeps, as Rust's `Instant`. Delays and sources that cancel themselves count on it |
| `Duration elapsed(read this)` | The time gone by since this moment |
| `Duration since(read this, Instant earlier)` | The time from `earlier` to this; negative when `earlier` is later |
| `Instant plus(read this, Duration span)`, `minus(read this, Duration span)` | A moment a span later, or earlier |

Only the time between two instants means something, so an `Instant` is not printed, and is not written into a
format or read from one:

```sg error
void main() {
    var start = Instant.now()
    print(start)
}
```

```text
error: `Instant` cannot be written as text: it is not `IFormattable`
  an `Instant` means something only next to another one
  --> example.sg:3:11
 3 |     print(start)
   |           ^^^^^
  hint: the time between two is a `Duration`, which is written: `start.elapsed()`, `later.since(earlier)`
```

```sg
long work() {
    long total = 0
    for i in 0..1000000 {
        total += i
    }
    return total
}

void main() {
    var start = Instant.now()
    print(work())
    var took = start.elapsed()
    print(took >= Duration.fromSeconds(0))
    var later = start.plus(Duration.fromSeconds(2))
    print(later.since(start))
}
```

It prints:

```text
499999500000
true
2s
```

Mixing the two clocks is an error: `i.since(t)` with `t` a `DateTime` says that the time between two readings
is taken on one clock, since the clock of the system can be set and go back.

## `DateTime`

The nanoseconds since 1970-01-01T00:00:00Z in a `long`, without leap seconds, in the Gregorian calendar: from
1677-09-21T00:12:43.145224192Z to 2262-04-11T23:47:16.854775807Z.

| Signature | What it does |
|---|---|
| `DateTime DateTime.now()` | Reads the clock of the system, in UTC; it can be set, and can go back |
| `Result<DateTime, DateError> DateTime.utc(int year, int month, int day, int hour, int minute, int second)` | A moment from its parts, each checked |
| `DateTime DateTime.fromUnixSeconds(long seconds)`, `fromUnixMilliseconds(long milliseconds)` | A moment from a count since 1970 |
| `Result<DateTime, DateError> DateTime.parse(read string text)` | A moment in RFC 3339, taken to UTC |
| `Result<DateTime, DateError> DateTime.parseHttpDate(read string text)` | A moment as HTTP writes it, in any of the three forms of RFC 9110 |
| `string toHttpDate(read this)` | The moment as HTTP writes it in `Date` and `Last-Modified`: `Sun, 06 Nov 1994 08:49:37 GMT` |
| `int year(read this)`, `month`, `day`, `hour`, `minute`, `second`, `nanosecond` | The parts, in UTC |
| `DayOfWeek dayOfWeek(read this)` | `Monday` to `Sunday` |
| `Date date(read this)` | The day of the moment, in UTC |
| `TimeOfDay timeOfDay(read this)` | The time of day of the moment, in UTC |
| `long unixSeconds(read this)`, `unixMilliseconds` | The count since 1970, rounded down |
| `Duration since(read this, DateTime earlier)` | The time from `earlier` to this |
| `DateTime plus(read this, Duration span)`, `minus` | A moment a span later, or earlier |
| `DateTimeOffset toLocal(read this)` | The moment at the offset of the system's time zone then |
| `Result<DateTimeOffset, DateError> withOffset(read this, Duration offset)` | The moment at an offset of your own |

`print` writes ISO 8601: `2026-11-15T09:30:00Z`, with the fraction of the second in 3, 6 or 9 digits when
there is one. Another format is written with the parts: `$"{t.day():D2}.{t.month():D2}.{t.year()}"`.

A `DateTime` is made by its functions only; `DateTime { ... }` is an error whose hint names them.

The dates of HTTP: `toHttpDate` writes RFC 9110's IMF-fixdate, always in GMT, the part of a
second left out. `parseHttpDate` reads it and the two older forms a recipient must take: RFC 850's `Sunday,
06-Nov-94 08:49:37 GMT`, whose year 00 to 69 is 2000 to 2069 and 70 to 99 is 1970 to 1999, and C's asctime,
`Sun Nov  6 08:49:37 1994`. It reads the names as RFC 9110 writes them, in that case only, and the day of the
week must be the date's: `InvalidText` at the first byte that does not fit, at 0 for a day of the week that is
not the date's.

```sg
void main() {
    var t = DateTime.fromUnixSeconds(784111777)
    print(t.toHttpDate())
    print(DateTime.parseHttpDate("Sunday, 06-Nov-94 08:49:37 GMT") ?? DateTime.fromUnixSeconds(0))
    print(DateTime.parseHttpDate("Sun Nov  6 08:49:37 1994") ?? DateTime.fromUnixSeconds(0))
    print(DateTime.parseHttpDate("Mon, 06 Nov 1994 08:49:37 GMT") is Error(InvalidText(0)))
}
```

It prints:

```text
Sun, 06 Nov 1994 08:49:37 GMT
1994-11-06T08:49:37Z
1994-11-06T08:49:37Z
true
```

```sg
Result<void, DateError> main() {
    var launch = try DateTime.utc(2026, 11, 15, 9, 30, 0)
    print(launch)
    print($"{launch.hour()}:{launch.minute():D2} {launch.dayOfWeek()} {launch.unixSeconds()}")
    print($"{launch.day():D2}.{launch.month():D2}.{launch.year()}")
    print(DateTime.fromUnixMilliseconds(1500))
    var later = launch.plus(Duration.fromSeconds(36 * 3600))
    print(later)
    print(later.since(launch))
    print(try DateTime.parse("2026-11-18T12:30:05.5+03:00"))
    print(DateTime.utc(2026, 2, 30, 0, 0, 0) is Error(InvalidDay))
    return Ok()
}
```

It prints:

```text
2026-11-15T09:30:00Z
9:30 Sunday 1794735000
15.11.2026
1970-01-01T00:00:01.500Z
2026-11-16T21:30:00Z
129600s
2026-11-18T09:30:05.500Z
true
```

## `DateTimeOffset`

A moment and the offset from UTC at which it is seen: `2026-11-18T12:30:05+03:00`. The offset is kept as it
was: `plus` of a day after the clocks of the place changed gives the old offset, and
`t.toUtc().plus(span).toLocal()` the new one. Two are equal when both the moment and the offset are;
`a.toUtc() == b.toUtc()` asks only for the moment.

| Signature | What it does |
|---|---|
| `Result<DateTimeOffset, DateError> DateTimeOffset.local(int year, int month, int day, int hour, int minute, int second)` | The moment the clocks of the system's time zone show that at; `SkippedLocalTime` in the hour summer time skips, the earlier of two in the hour it repeats |
| `Result<DateTimeOffset, DateError> DateTimeOffset.parse(read string text)` | RFC 3339: the offset `Z`, `+hh:mm` or `-hh:mm` |
| `DateTime toUtc(read this)` | The moment in UTC |
| `Duration offset(read this)` | How far the place is ahead of UTC; negative west of it |
| `year`, `month`, `day`, `hour`, `minute`, `second`, `nanosecond`, `dayOfWeek`, `date`, `timeOfDay` | The parts, the day and the time of day, as the clocks of the place show them |
| `since`, `plus`, `minus`, `compare` | As on `DateTime`; `plus` keeps the offset |

The time zone of the system is `TZ` and `/etc/localtime` on Linux and macOS, and the zone set in Windows.

```sg
Result<void, DateError> main() {
    var moment = try DateTime.utc(2026, 11, 15, 9, 30, 0)
    var istanbul = try moment.withOffset(Duration.fromSeconds(3 * 3600))
    print(istanbul)
    print($"{istanbul.hour()} {istanbul.offset()} {istanbul.toUtc()}")
    var parsed = try DateTimeOffset.parse("2026-11-18T12:30:05-05:00")
    print($"{parsed} {parsed.toUtc()}")
    match DateTime.parse("2026-11-18 12:30") {
        Ok(t) => print(t)
        Error(e) => print(e)
    }
    print(moment.withOffset(Duration.fromSeconds(86400)) is Error(InvalidOffset))
    var now = DateTime.now()
    print(now.toLocal().toUtc() == now)
    return Ok()
}
```

It prints:

```text
2026-11-15T12:30:00+03:00
12 10800s 2026-11-15T09:30:00Z
2026-11-18T12:30:05-05:00 2026-11-18T17:30:05Z
InvalidText(10)
true
true
```

## `Date`

A day of the calendar with no time and no place: a birthday, the day an invoice falls due, the nights of a
booking. It names the same day wherever it is read, where the moments of that day do not: 20 December starts
eleven hours later in Los Angeles than in Istanbul. It is the days since 1970-01-01 in an `int`, for the years 1
to 9999 of the Gregorian calendar, also before it was in use.

| Signature | What it does |
|---|---|
| `Result<Date, DateError> Date.of(int year, int month, int day)` | A day from its parts: `InvalidMonth`, `InvalidDay` for a day its month has not, `OutOfRange` outside the years 1 to 9999 |
| `Result<Date, DateError> Date.parse(read string text)` | A day written `2026-12-20`, RFC 3339's `full-date`, and in no other form |
| `int year(read this)`, `month`, `day` | The parts |
| `DayOfWeek dayOfWeek(read this)` | `Monday` to `Sunday` |
| `Date plusDays(read this, int count)` | The day `count` days later, earlier for a negative count |
| `Date plusMonths(read this, int count)` | The day `count` months later, on the last day of a month too short for the day: 31 January and a month is 28 February |
| `int daysSince(read this, Date earlier)` | The days from `earlier` to this; negative when `earlier` is later |
| `Result<DateTime, DateError> atUtc(read this, TimeOfDay time)` | The moment of the day at `time` in UTC; `OutOfRange` outside the years a `DateTime` holds |
| `Result<DateTimeOffset, DateError> atLocal(read this, TimeOfDay time)` | The moment the clocks of the system's time zone show the day and `time` at, as `DateTimeOffset.local` gives it |
| `int compare(read this, read Date other)` | Negative, 0 or positive |

`print` writes `2026-12-20`, and `Date.parse` reads that back; a form of a country, `20.12.2026`, is written
with the parts. A year is `plusMonths(12)`, which takes 29 February to the 28th. A day outside the years 1 to
9999 from `plusDays` or `plusMonths` is a panic, in every build.

A moment gives its day: `date()` of a `DateTime` in UTC, that of a `DateTimeOffset` as the clocks of its place
show it. Today where the program runs is `DateTime.now().toLocal().date()`, and in a test
`clock.utcNow().toLocal().date()`. There is no `Date.today()`: which day it is depends on the place, and a server
in UTC is still at yesterday for a user in Istanbul until 03:00 there.

A `Date` is made by its functions only; `Date { ... }` is an error whose hint names them. JSON writes it as the
string of its text, a database as its own `date` or as that text ([Databases](sql.md#reading-a-value-as-a-type)).

```sg
Result<void, DateError> main() {
    var due = try Date.of(2027, 1, 31)
    print($"{due} {due.dayOfWeek()}")
    print(due.plusMonths(1))
    print(due.plusDays(30).daysSince(due))
    var moment = try DateTime.utc(2026, 12, 20, 22, 30, 0)
    print(moment.date())
    print((try moment.withOffset(Duration.fromSeconds(3 * 3600))).date())
    print(try Date.parse("2024-02-29"))
    print(Date.parse("2023-02-29") is Error(InvalidDay))
    print(Date.parse("20.12.2026") is Error(InvalidText(2)))
    return Ok()
}
```

It prints:

```text
2027-01-31 Sunday
2027-02-28
30
2026-12-20
2026-12-21
2024-02-29
true
true
```

## `TimeOfDay`

A time a clock shows, with no day and no place: a shop opens at 09:00, an alarm rings at 07:30, a job runs at
02:00 each night. It is the nanoseconds since midnight in a `long`, from `00:00:00` to `23:59:59.999999999`; there
is no `24:00:00`, which is the next day's `00:00:00`.

| Signature | What it does |
|---|---|
| `Result<TimeOfDay, DateError> TimeOfDay.of(int hour, int minute, int second)` | A time from its parts: `InvalidHour`, `InvalidMinute`, `InvalidSecond` |
| `TimeOfDay TimeOfDay.midnight()` | `00:00:00`, where the moments of a day start |
| `Result<TimeOfDay, DateError> TimeOfDay.parse(read string text)` | A time written `09:30:05`, with 1 to 9 digits of a part of a second after a point, or `09:30` with no seconds; no offset |
| `int hour(read this)`, `minute`, `second`, `nanosecond` | The parts |
| `TimeOfDay plus(read this, Duration span)`, `minus` | The time the clock shows a span later, or earlier, going round midnight: 23:30 and an hour is 00:30 |
| `Duration since(read this, TimeOfDay earlier)` | The time from `earlier` to this; negative when `earlier` is later: 01:00 since 03:00 is minus 2 hours |
| `int compare(read this, read TimeOfDay other)` | Negative, 0 or positive |

`print` writes `09:30:05`, the seconds always, and a part of a second in 3, 6 or 9 digits when there is one,
`09:30:05.120`; `TimeOfDay.parse` reads that back, and `09:30` as HTML's `<input type="time">` sends it. `plus` and
`minus` do not count the day they cross: a span added to a moment counts it. `since` does not go round the clock,
so two times taken in the wrong order are told from a night shift, which adds a day to its negative span.

A moment gives its time of day: `timeOfDay()` of a `DateTime` in UTC, that of a `DateTimeOffset` as the clocks of
its place show it. A day and a time give a moment by the place they are at: `day.atUtc(time)` in UTC, and
`day.atLocal(time)` by the clocks of the system's time zone, `SkippedLocalTime` for a time they skip and the
earlier of two for a time they show twice.

A `TimeOfDay` is made by its functions only; `TimeOfDay { ... }` is an error whose hint names them. JSON writes it
as the string of its text, a database as its own `time` or as that text ([Databases](sql.md#reading-a-value-as-a-type)).

```sg
Result<void, DateError> main() {
    var opens = try TimeOfDay.of(9, 30, 0)
    print($"{opens} {opens.hour()} {opens.minute()}")
    var late = try TimeOfDay.parse("23:30")
    print(late.plus(Duration.fromSeconds(3600)))
    print(opens.since(late))
    print(late.since(opens))
    var moment = try DateTime.utc(2026, 12, 20, 22, 30, 15)
    print(moment.timeOfDay())
    print((try moment.withOffset(Duration.fromSeconds(3 * 3600))).timeOfDay())
    print(try moment.date().atUtc(opens))
    print(TimeOfDay.parse("24:00:00") is Error(InvalidHour))
    print(TimeOfDay.parse("9:30") is Error(InvalidText(1)))
    return Ok()
}
```

It prints:

```text
09:30:00 9 30
00:30:00
-50400s
50400s
22:30:15
01:30:15
2026-12-20T09:30:00Z
true
true
```

## `DateError`

`InvalidMonth`, `InvalidDay`, `InvalidHour` (`24:00:00` too: a day ends at the next one's midnight),
`InvalidMinute`, `InvalidSecond` (a second of 60 too: leap seconds are not counted), `OutOfRange` (outside the
years a `DateTime` holds, or 1 to 9999 for a `Date`), `InvalidOffset` (a day or more either way, or a part of a
second), `SkippedLocalTime`, and `InvalidText(nint position)`, the place where a text stops being one `parse`
reads. The parts are checked in order, the month before the day, so that the day is checked against its month,
and the hour before the minute and the second.

## `Clock`

The time a program reads where its rules follow time: the life of a cookie or a token, a limit on rate, the time
of a request. It is the system's, or a test's, which stands still until the test moves it, so a cookie that runs
out in 14 days is tested in a moment, as with .NET's `FakeTimeProvider`. A clone is the same clock: a test's
clock moved is moved for every clone of it, so a part of a program given a clone reads the time the test set.

| Signature | What it does |
|---|---|
| `Clock Clock.system()` | The clock of the system |
| `Clock Clock.manual(DateTime start)` | A clock that reads `start`, and moves only when `advance` moves it |
| `DateTime utcNow(read this)` | The moment of the calendar: `DateTime.now()` for the system's clock |
| `Instant instant(read this)` | The moment of the monotonic clock: `Instant.now()` for the system's clock |
| `void advance(read this, Duration span)` | Moves a test's clock on by `span`, for every clone of it; a panic for the system's clock, and for a span that is negative |
| `Clock clone(read this)` | The same clock: a test's clock moved by one is moved for the other |

```sg
bool expired(read Clock clock, DateTime issued) {
    return clock.utcNow().since(issued) > Duration.fromSeconds(14 * 86400)
}

void main() {
    var clock = Clock.manual(DateTime.utc(2026, 12, 16, 9, 0, 0) ?? DateTime.now())
    var issued = clock.utcNow()
    var held = clock.clone()
    print(expired(clock, issued))
    held.advance(Duration.fromSeconds(15 * 86400))
    print(clock.utcNow())
    print(expired(clock, issued))
}
```

It prints:

```text
false
2026-12-31T09:00:00Z
true
```

Under these types lie the readings of the system's clock and time zone, which only the module `std` can call. A
program uses the types, so a reading always comes with its meaning.

To wait, an async function awaits `Task.delay(ms)`, and a deadline is `CancellationSource.after(ms)`: see
[Tasks](./tasks.md). Neither a `const` nor the condition of `lock ... when` may read the clock.

## How fast

On an Apple M3 Max, ten million moments are written in ISO 8601 in 0.49 seconds, the time of Rust's `chrono`.
A moment seen in a time zone costs more, since the C library is asked each time: a million take 0.20 seconds
([the tables](../benchmarks/library.md#time)).
