# `decimal`, a number that keeps its digits

*A page of [the foundation](README.md) that [part 13, PostgreSQL](postgres.md#values), asks for before its slice of
values, as it asks for [`Uuid`](uuid.md). That a decimal comes before that slice, a `numeric` it cannot hold being
an error and never rounded, was decided before this page was written ([choice
3122](../../decisions/2026-12-08.md#uuid-decimal-and-reaching-postgresql)), and so was that it is a number type of
the language, not a type of `std` ([choice 3186](../../decisions/2026-12-09.md#a-decimal-number-of-the-language)).
Written on 9 December 2026, before any of it is built. The rest of it is gone over together before the slice that
builds it; the proposals are numbered on this page, and get the numbers of choices then. A proposal that says what
3122 or 3186 decided is marked where it stands. Gone over with the user on 20 December 2026: proposals 1 to 10 are
choices 3891 to 3900, in their order, with three more on how it is built, how SQLite keeps it and how it is tested
(3901 to 3903, [the record](../../decisions/2026-12-20.md#a-decimal-number)). The first slice is built; where it
says more than a proposal, the proposal is marked.*

**On this page:** [What it is for](#what-it-is-for) · [Where SG stands](#where-sg-stands) ·
[How others do it](#how-others-do-it) · [The type](#the-type) · [Arithmetic](#arithmetic) ·
[Equal, in order, and written](#equal-in-order-and-written) · [Rounding](#rounding) ·
[Read from outside](#read-from-outside) · [Not taken](#not-taken) ·
[What grows without breaking](#what-grows-without-breaking) ·
[What the language gains](#what-the-language-gains) · [What it costs](#what-it-costs-and-how-it-is-measured) ·
[The slices](#the-slices)

## What it is for

Money, and every quantity written in decimal digits: a price, a rate of tax, the weight on a receipt. A `double`
holds 0.1 as the binary fraction nearest it, 0.1000000000000000055511151231257827021181583404541015625, so
`0.1 + 0.2` is 0.30000000000000004, a sum of prices drifts from the sum on paper, and a rounding to cents can go the
wrong way at a tie. PostgreSQL's `numeric`, SQL Server's `decimal` and the numbers of JSON as they are written are
decimal; a program that reads them into a `double` has lost digits before it adds anything.

The aim: a number that holds what is written exactly, adds, subtracts and multiplies without losing a digit while
the result fits, rounds only where the program says so or where a quotient has no end, allocates nothing, and takes
as long for any value, so that no input from outside makes it slow.

## Where SG stands

- **The numbers of SG are whole numbers of 8 to 64 bits, `nint` and `nuint`, `float` and `double`**
  ([numbers](../../rules/numbers.md)). None is decimal.
- **A number written in the program takes the type that is expected where it stands:** `long big = 5`, and
  `Meters m = 2.5` for a distinct type of `double`, so a type needs no suffix of its own.
- **A struct has no operators:** their definition was deferred until after the first version
  ([deferred](../../deferred.md)), and `Duration` adds by `plus`. A type of `std` would add with methods.
- **A `distinct` type is made of a number type alone** ([distinct type](../../rules/types.md#distinct-type)).
- **The overflow of a whole number** panics in a debug build and wraps in a release build, and a division by zero
  panics in every build ([integer overflow](../../rules/numbers.md#integer-overflow)).
- **The interpreter keeps every whole number in 128 bits,** and compiled code checks with `__int128` ([unsigned
  types in compiled code](../../rules/numbers.md#unsigned-types-in-compiled-code)).
- **`F` writes the exact value of a fraction to the digits asked,** a tie to the even digit ([rounding of
  `F`](../../rules/text.md#rounding-of-f)).
- **Read from outside:** [`json.md`](json.md#a-reader-and-a-writer-of-tokens) reads a number as a `long` or a
  `double` (its proposal 10), and [`postgres.md`](postgres.md#values) reads a `numeric` as its text until there is a
  type for it.

## How others do it

| | The type | What it holds | What was taken back, or stays a trap |
|---|---|---|---|
| C# | `decimal`, a type of the language, written `12.50m` | 96 bits of digits, a sign and a scale of 0 to 28, in 16 bytes: 28 or 29 digits, up to 79,228,162,514,264,337,593,543,950,335; `1.0m` and `1.00m` are equal and written apart | A result past the range throws `OverflowException`; `decimal.Parse` rounds a text of more than 29 digits without a word; `Math.Round` rounds a tie to the even digit unless told otherwise; `1m / 3 * 3` is 0.9999999999999999999999999999 |
| Java | `BigDecimal`, a class with methods: `a.add(b)` | Any number of digits, and a scale of 32 bits | `equals` compares the scale too, so 2.0 and 2.00 are two keys of a `HashSet` while `compareTo` finds them equal; `new BigDecimal(0.1)` holds the 55 digits of the `double`; `divide` throws for a quotient with no end unless told how to round |
| Python | `decimal.Decimal`, with operators | Any number of digits; 28 in the context by default | The context of precision and rounding was the thread's, and one coroutine changed it under another; since 3.7 it is a context variable (PEP 567). `json` writes no `Decimal`, and reads one only when told (`parse_float=Decimal`) |
| Go | None in its library; `shopspring/decimal` and `cockroachdb/apd`, with methods | Any number of digits | shopspring's digits of a quotient are a variable of the package that any code may change (`DivisionPrecision`, 16); `math/big` took a text that made `Rat.SetString` allocate until the machine ran out (CVE-2022-23772) |
| Rust | None in its library; the crate `rust_decimal`, with operators by traits and `dec!(12.50)` | C#'s 96 bits and scale | Serde has no kind for it: it is written as a string unless told otherwise, and as a number only through a struct that serde_json names `$serde_json::private::Number` |
| Swift | Foundation's `Decimal`, with operators | Up to 38 digits | A number written for it goes through a `Double` first: `let price: Decimal = 3.133` is 3.132999999999999488, and a maintainer wrote that it should not have taken them before Swift could pass them exactly (SR-3317) |
| PostgreSQL | `numeric` | Up to 131,072 digits before the point and 16,383 after, kept in groups of four, with `NaN` and, since 14, the infinities | |
| SQL Server, MySQL | `decimal(p, s)` | Up to 38 digits, and up to 65 | |

What SG takes from them, by what they had to take back ([choice
3146](../../decisions/2026-12-08.md#growing-without-breaking)):

- **A number type with operators and with numbers written for it** (C#), not a class with methods (Java, Go), and
  never a number written for it that goes through a `double` first (Swift).
- **A size of its own and no context:** nothing allocated, every operation as long for any value (the numbers of any
  length of Java, Python and Go, and Go's CVE), and no precision kept in a variable any code may change (shopspring)
  or in the thread (Python before 3.7).
- **Equal by value, the scale kept for writing alone** (C#, Python), never in `==` (Java).
- **A text it cannot hold is an error, never rounded** (C#'s `Parse`; choice 3122).
- **The way of rounding named where a rounding is asked for** (.NET's `Math.Round`, which rounds a tie to the even
  digit unless told).
- **A kind of its own in the model** (serde's struct of a special name).

## The type

1. **`decimal` is a number type of the language.** *Decided before this page was written ([choice
   3186](../../decisions/2026-12-09.md#a-decimal-number-of-the-language)): a number type of the language, as
   `double` is, with its operators and its numbers written in the program, its arithmetic written once in `std`.* It
   is held as C#'s `decimal` is, in 16 bytes: 96 bits of digits, a sign, and a scale from 0 to 28, the count of the
   digits after the point. It holds every number of 28 digits, and those of 29 up to `decimal.MaxValue`,
   79,228,162,514,264,337,593,543,950,335, with `decimal.MinValue` its negative; the smallest step is
   0.0000000000000000000000000001. It goes where a number goes: a variable, a field, a const, an item of a list, a
   key of a `HashMap`, the base of a `distinct` type (`distinct Euros = decimal`); its zero is 0 ([choice
   3154](../../decisions/2026-12-08.md#zero-values)). It is not `atomic`, not an item of a `vector`, and not in a
   signature of C, where C has no such type.

2. **A number written where a `decimal` is expected is that decimal, exactly, with its digits after the point:**

   ```sg
   decimal price = 12.50          // 1250, with 2 digits after the point
   var gross = price * 1.18       // 14.7500: 1.18 is a decimal here, 118 with 2 digits after the point
   var rate = 0.18                // a double, as today: nothing here asks for a decimal

   distinct Euros = decimal
   Euros fee = 4.99
   ```

   A number with more digits than a `decimal` keeps is an error where it is written, never rounded:
   `decimal third = 0.33333333333333333333333333333`, with 29 after the point. No suffix: C#'s `12.50m` says what
   the type that is expected says here, as for every number of SG; Swift's `Decimal` took a number written for it as
   a `Double` first, and lost the digits the program wrote. A const of `decimal` holds a number written in the
   program or another such const, and no arithmetic, which the compiler would have to do with an arithmetic of its
   own beside that of `std` (proposal 4).

3. **The whole numbers widen into it, and nothing else does.** Every value of every whole number type, `nint` and
   `nuint` among them, is a `decimal`, so `price * quantity`, with an `int` quantity, is a `decimal`, by the rule
   that a type widens into one that holds all its values ([mixing integer
   types](../../rules/numbers.md#mixing-integer-types)). A `double` or a `float` goes by a cast, `(decimal)x`, which
   takes the fewest digits that read back as `x`, the digits `print` writes: `(decimal)0.1` is 0.1, not the 55
   digits of the binary fraction that Java's `new BigDecimal(0.1)` and Python's `Decimal(0.1)` give. Digits past the
   28th after the point are rounded, a tie to the even digit, since a `double` is not exact there anyway; `NaN`, an
   infinity and a number past the range panic, and `x.tryToDecimal()` gives `null` for them. Back, `(double)d` is
   the nearest `double`, and `(long)d` drops the digits after the point and panics past the range of its type, as a
   cast of a `double` does, with `d.tryToLong()` beside it.

## Arithmetic

4. **`+`, `-` and `*` are exact while the result fits.** The scale of a sum is the larger of the two, of a product
   the sum of the two: 12.50 times 3 is 37.50, and 1.5 times 1.5 is 2.25. A result with more than 28 digits after
   the point, or more digits than 96 bits hold, is rounded to the nearest it can hold, a tie to the even digit. A
   result past `decimal.MaxValue` panics in every build, as a division by zero does, and `tryAdd`, `trySubtract`,
   `tryMultiply` and `tryDivide` give `decimal?`, `null` past the range. A `decimal` does not wrap in a release
   build: a sum of money that wrapped would be a wrong sum with no error, and the check costs nothing beside an
   arithmetic of 96 bits. The arithmetic is code of `std`, written once in SG, which the compiler calls for each
   operator, interpreted and compiled, so the two cannot differ (3186).

5. **`/` gives as many digits as a `decimal` holds,** rounded, a tie to the even digit: with `decimal one = 1`,
   `one / 3` is 0.3333333333333333333333333333, and `one / 3 * 3` is 0.9999999999999999999999999999, as in C#. A
   quotient with no end stops somewhere, and the program rounds it where its money is counted (proposal 8). A
   division by zero panics in every build; `%` gives the remainder, exact, with the sign of the left side, as for
   whole numbers; `-d` changes the sign, and `d.abs()` drops it.

   *As built ([choice 3895](../../decisions/2026-12-20.md#a-decimal-number)):* `/` keeps the places of the left side
   less those of the right, none below 0, and adds digits while there is a rest, as C# does, so `4.00 / 2` is 2.00
   and `1 / 4` is 0.25; a quotient that was not exact at those places drops the zeros at its end. `%` follows C#'s
   rules for the places of the rest, and a zero is never negative.

## Equal, in order, and written

6. **Equal by value and in order by value; the scale is kept for writing alone.** With `a` holding 12.5 and `b`
   12.50, `a == b`, the two hash alike and stand at one place in an order, while `$"{a}"` writes `12.5` and `$"{b}"`
   writes `12.50`, each its digits as it holds them; `d.scale()` gives the count after the point. Java's `equals`
   tells 2.0 from 2.00 while its `compareTo` does not, and a `HashSet<BigDecimal>` holds both; C# and Python compare
   by value, as here.

7. **Its text:** `$"{d}"` writes its digits, a `-` in front of a negative one and a point before the digits of its
   scale, `12.50`, `-0.5`, `0.000`, never an exponent and never a separator of groups. `{d:F2}` writes two digits
   after the point, rounding the exact value to the nearest, a tie to the even digit, as `F` does a `double`;
   another letter is an error, `x`, `D` and `e` among them. `decimal.parse(text)` gives a
   `Result<decimal, NumberError>`, as `double.parse` does, and reads what `double.parse` reads but `NaN` and the
   infinities: a sign, digits, a point and an exponent, which moves the point (`1.5e3` is 1500). A text whose value
   a `decimal` cannot hold is `OutOfRange`, never rounded (3122), where .NET's `decimal.Parse` rounds a text of more
   than 29 digits without a word; zeros at its end past the 28th digit after the point change no value, and are left
   out.

## Rounding

8. **A rounding is asked for with its way named:**

   ```sg
   var tax = (net * 0.18).round(2, Rounding.HalfAwayFromZero)    // 1.125 gives 1.13
   var share = (total / 3).round(2, Rounding.HalfEven)            // 1.125 gives 1.12
   ```

   `Rounding` is an open enum of `std`: `HalfEven`, `HalfAwayFromZero`, `TowardZero`, `AwayFromZero`, `Floor` and
   `Ceiling`. There is no default: money is rounded one way by one law and another way by another, and a default
   would be right for one and wrong for the other without a word, as .NET's `Math.Round` is for those who expect 2.5
   to give 3. The result has at most that many digits after the point, and `{d:F2}` writes the zeros it lacks.

## Read from outside

9. **A decimal is a kind of its own in the model of `fields.md`** ([its proposal 15](fields.md#kinds-of-their-own)).
   JSON writes it as a number with its digits, `12.50`, and reads a number into it exactly, never through a
   `double`; a number a `decimal` cannot hold is an error at its place (`$.total: a decimal does not hold it`).
   PostgreSQL's `numeric` goes both ways in its binary form, and CBOR uses its tag 4; a format with no decimal of
   its own writes its text. In a template, a `decimal` in a `SqlText` is a `numeric` parameter ([`template.md`,
   proposal 12](template.md#the-five-of-std)), and in a `Message` `{total:N2}` writes it as its reader writes
   numbers ([part 9, proposal 10](localization.md#numbers-dates-and-case)). Serde has no such kind, so
   `rust_decimal` is written as a string unless told otherwise. JavaScript reads every number of JSON as a `double`,
   and keeps 15 to 17 digits of one: a field that must reach a page whole is written as a string by a word on it
   ([below](#what-grows-without-breaking)). *Since 24 December 2026 JSON reads a `decimal` from a string of a number too,
   `"12.50"`, as services that handle money write it ([choice
   4312](../../decisions/2026-12-24.md#an-amount-written-as-a-text)).*

10. **A `numeric` past what a `decimal` holds is an error when it is read, never rounded.** *Decided before this
    page was written (choice 3122).* Past the range, with a digit other than 0 past the 28th after the point, `NaN`
    or an infinity, it is the error of its column, at its row. Zeros at its end past the 28th after the point change
    no value and are left out, where Npgsql refused a `numeric` whose scale was past 28 however small it was, as the
    product of two values of `numeric(34, 18)` is. A program that needs every digit of a `numeric` asks for its text
    in the command, `total::text`.

## Not taken

- **A struct of `std` with methods** (Java's `BigDecimal`, Go's packages), and operators the compiler gives one
  struct alone: choice 3186.
- **Any number of digits** (Java, Python, PostgreSQL): an allocation for each value, and an operation as long as its
  input makes it. A `numeric` of more digits is read by its text.
- **IEEE 754's decimal128:** 34 digits and an exponent of up to 6,144, with `NaN`, the infinities and a minus zero,
  none of which money needs, and each looked at by every operation; C23's `_Decimal128` is not in every C compiler
  SG compiles with. C#'s layout is the one Npgsql, `rust_decimal` and the clients of SQL Server already meet.
- **A suffix on its numbers** (C#'s `12.50m`).
- **A context of precision or of rounding** (Python's, and shopspring's variable).
- **The scale in `==`** (Java's `equals`).
- **Wrapping in a release build.**
- **A default way of rounding** (.NET's `Math.Round`).
- **`decimal` in `atomic`, in a `vector` and in a signature of C.**

## What grows without breaking

- **More ways of rounding:** `Rounding` is open ([choice 3153](../../decisions/2026-12-08.md#open-unions)).
- **A quotient to a count of digits, by a way of rounding,** `a.divide(b, 2, Rounding.HalfEven)`, beside `/`.
- **Arithmetic in a const of `decimal`,** should the compiler come to compute it.
- **A wider decimal,** for SQL Server's 38 digits: a type of its own beside this one, never a change of its size.
- **A `decimal` in a signature of C,** as its four words, should a library ask.
- **A field written as a string in JSON,** for readers in JavaScript, by a word on the field. It is read from a string
  without one since 24 December 2026 (choice 4312).
- **More letters:** `N`, with the separators of a language, is part 9's, for messages.

## What the language gains

- **`decimal`, a number type** (3186): a number written where it is expected, the whole numbers widening into it,
  casts both ways, the operators with a panic past the range and the `try...` methods beside them, `F`, `MaxValue`
  and `MinValue`, `parse`, and the base of a `distinct` type. Its arithmetic is code of `std`, written once in SG,
  which the compiler calls for each operator.
- **A decimal in the model of `fields.md`** (its proposal 15).
- **`Rounding`,** an open enum of `std`.

## What it costs, and how it is measured

- **Arithmetic:** a sum of two values of one scale is a sum of 96 bits; of two scales, a multiplication by a power
  of ten first; a product, 96 bits by 96; a quotient, a long division, the dearest. Each is measured on 100 million
  against C#'s `decimal` on .NET 10, `rust_decimal` and Go's `shopspring/decimal`, and against `double` on the same
  machine, to say what exactness costs.
- **The calls the compiler makes:** an operator on a `decimal` is a call of `std`, measured against the same
  arithmetic written in C, which it is to equal once the C compiler has inlined it.
- **Its text:** 10 million prices written and read, with nothing allocated to write one.
- **A program with no `decimal`** compiles to the same C as before.
- **At the end** ([`benchmarks.md`](benchmarks.md)): a row with a `numeric` read by the driver, and a body of JSON
  with prices.

## The slices

1. **The number:** the type, its numbers written in the program, widening and casts, the operators, their panics and
   the `try...` methods, `/` and `%`, `round` and `Rounding`, `parse`, its text and `F`, a `distinct` type of it;
   interpreted and compiled. The rules of numbers and of text, the pages of the site and the page from Rust to SG
   (the crate `rust_decimal`) gain it. *Built on 20 December 2026 (3891 to 3898, 3901).*
2. **Read from outside:** its kind in the model, with the slice of [`fields.md`](fields.md#the-slices) that builds
   it, or after it; JSON with [`json.md`](json.md); `numeric` with [the driver's values](postgres.md#the-slices).
   *Built on 20 December 2026 (3899, 3900, 3902; [its record](../../decisions/2026-12-20.md#a-decimal-read-from-outside)):
   the kind in the model, JSON both ways, `DbValue.Decimal` and the reading of a row, SQLite's text; PostgreSQL's
   `numeric` in its binary form comes with its driver.*

Each slice is tested interpreted and compiled, under the sanitizers, its arithmetic held to C#'s on a million pairs
of random values and on the edges (`MaxValue`, the 28th digit after the point, the ties), and measured before and
after, the two taken in turns.
