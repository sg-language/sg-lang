---
name: decimal
kind: type
summary: A number that keeps the digits written after its point, up to 28 of them; for money and every count that must add up exactly.
see: double, long, distinct
learn: ../docs/learn/book/02-values.md#decimal
library: ../docs/library/numbers.md#decimal
---

## Forms

| Form | What it is |
|---|---|
| `decimal price = 12.50` | a number written where a `decimal` goes: that number exactly, with its two places; there is no suffix |
| `decimal total = count` | any whole number, which becomes a `decimal` on its own |
| `(decimal)x`, `x.tryToDecimal()` | a `double` or a `float` by its shortest digits: `(decimal)0.1` is 0.1 |
| `(double)d`, `(long)d`, `d.tryToLong()` | back to a fraction, the nearest one, or to a whole number, the places dropped |
| `+ - * / %` | exact while the result fits; past the largest, a panic in every build |
| `d.tryAdd(other)`, `trySubtract`, `tryMultiply`, `tryDivide` | `null` where the operator would panic |
| `d.round(2, Rounding.HalfEven)` | rounded to two places, the way named |
| `d.scale()`, `d.abs()` | the count of its places, and its size |
| `decimal.MaxValue`, `decimal.MinValue` | 79228162514264337593543950335, and its negative |
| `{d:F2}` | printed with two places |
| `decimal.parse(text)` | the number a text writes, as a `Result<decimal, NumberError>` |

## What it means

A `decimal` holds a number as the digits written and the place of its point: 96 bits of digits, a sign and from 0 to
28 places after the point, in 16 bytes, as C#'s `decimal` does. So `0.1` is one tenth and not the nearest binary
fraction a [`double`](double.md) holds, and a sum of cents is a sum of cents. It holds every number of 28 digits, up to
`decimal.MaxValue`, 79228162514264337593543950335; its smallest step is 0.0000000000000000000000000001.

A number written where a `decimal` goes is that decimal exactly, places and all: `12.50` keeps its two. One with more
digits than a `decimal` holds is an error where it is written, never rounded. Where nothing asks for a `decimal`, a
number with a point is a `double`, so `var rate = 0.18` is a `double`, and `decimal rate = 0.18` is a decimal. A
const of `decimal` holds a number written in the program, or another const, and does no arithmetic.

Every whole number type becomes a `decimal` on its own, so `price * count` with an `int` count is a `decimal`. A
`double` or a `float` does not: beside a `decimal` it is an error, whose hint is the cast. `(decimal)x` takes the
fewest digits that read back as `x`, the digits `print` writes; `NaN`, an infinity and a number past a `decimal`
panic, and `x.tryToDecimal()` gives `null` for them. Back, `(double)d` is the nearest `double`, and `(long)d` drops
the places and panics past its type, with `d.tryToLong()` beside it, as for the other integer types.

`+`, `-` and `*` are exact: 12.50 times 3 is 37.50, the places of a product being those of the two together. A result
with more than 28 places is rounded, a tie to the even digit. `/` keeps the places of the left side less those of the
right and adds digits while there is a rest, as C# does: `4.00 / 2` is 2.00, `1 / 4` is 0.25, and `1 / 3` stops at
the 28th three. `%` is the rest with the sign of the left side. A result past the largest panics in every build, a
release build too, as a division by zero does: a sum of money that wrapped would be a wrong sum with no error.

Two decimals are equal, in order and hashed by their value, so 1.5 and 1.50 are one key of a `HashMap`; the places
change only how one is written, `12.50`, never with an exponent. `round` names its way, one of the six of
`Rounding`, since a law of one country rounds half away from zero and a bank rounds half to even; there is no default.
`{d:F2}` rounds a tie to the even digit, and no other letter is taken.

In a format it is a kind of its own: JSON writes it as a number with its digits, `12.50`, and reads a number into it
exactly, never through a `double`, and a string of one, `"12.50"`, as many services write money; a number it does not
hold is an error at its place, never rounded. A command of a database takes it as a decimal parameter, and SQLite,
which has none, as its text, so a column of SQLite that keeps one is declared `TEXT`
([Encoding](../docs/library/encoding.md#specialvalue-and-specialkind),
[SQL](../docs/library/sql.md#reading-a-value-as-a-type)).

A `decimal` is not `atomic`, not an item of a `vector`, and not in a signature of C, which has no such type: give C
`price.toString()`, `(double)price`, or `(long)(price * 100)` in cents. Its arithmetic is a struct of `std` that the
compiler calls for each operator, the same code interpreted and compiled. The methods are in
[Numbers](../docs/library/numbers.md#decimal).

## Examples

### Exact sums

```sg
void main() {
    decimal price = 12.50
    int count = 3
    var total = price * count
    print($"{total} {total.scale()}")
    print($"{price * 1.18} {(price * 1.18).round(2, Rounding.HalfEven)}")
    decimal tenth = 0.1
    print($"{tenth + 0.2 == 0.3} {0.1 + 0.2 == 0.3}")
    decimal one = 1
    decimal four = 4.00
    print(one / 3)
    print($"{one / 4} {four / 2} {one / 3 * 3}")
    print($"{-price} {(-price).abs()} {price % 5}")
}
```

```text
37.50 2
14.7500 14.75
true false
0.3333333333333333333333333333
0.25 2.00 0.9999999999999999999999999999
-12.50 12.50 2.50
```

`1.18` is a `decimal` beside one, so `price * 1.18` keeps four places. `0.1 + 0.2 == 0.3` without a `decimal` near
it is a sum of `double`s, which misses.

### Rounding

```sg
void show(Rounding way) {
    decimal half = 2.5
    decimal tax = 1.125
    print($"{way}: {half.round(0, way)} {(-half).round(0, way)} {tax.round(2, way)}")
}

void main() {
    show(Rounding.HalfEven)
    show(Rounding.HalfAwayFromZero)
    show(Rounding.TowardZero)
    show(Rounding.AwayFromZero)
    show(Rounding.Floor)
    show(Rounding.Ceiling)
    decimal price = 19.995
    print($"{price:F2} {price:F0} {price:F5} {price,10:F1}|")
}
```

```text
HalfEven: 2 -2 1.12
HalfAwayFromZero: 3 -3 1.13
TowardZero: 2 -2 1.12
AwayFromZero: 3 -3 1.13
Floor: 2 -3 1.12
Ceiling: 3 -2 1.13
20.00 20 19.99500       20.0|
```

### From a `double` and back

```sg
void main() {
    double measured = 0.1
    decimal exact = (decimal)measured
    print($"{exact} {(double)exact}")
    print(1e300.tryToDecimal() ?? -1)
    decimal big = 3_000_000_000.75
    print($"{(long)big} {big.tryToInt() ?? -1}")
    match decimal.parse("1.5e3") {
        Ok(value) => print(value)
        Error(cause) => print(cause)
    }
    print(decimal.parse("99999999999999999999999999999") is Error(OutOfRange))
    print(decimal.MaxValue.tryAdd(1) ?? 0)
}
```

```text
0.1 0.1
-1
3000000000 -1
1500
true
0
```

### A key, and a type of its own

```sg
distinct Euros = decimal

void main() {
    var seen = HashSet<decimal>()
    decimal written = 1.5
    decimal longer = 1.50
    _ = seen.add(written)
    print($"{written == longer} {seen.contains(longer)} {written} {longer}")
    Euros fee = 4.99
    Euros twice = fee * 2
    print(twice)
}
```

```text
true true 1.5 1.50
9.98
```

### A `double` beside it

```sg error
void main() {
    decimal price = 12.50
    double rate = 0.18
    print(price * rate)
}
```

```text
error: operator `*` is not defined for `decimal` and `double`
  a `decimal` holds the digits written, and a fractional number only the nearest binary fraction
  --> example.sg:4:11
 4 |     print(price * rate)
   |           ^^^^^^^^^^^^
  hint: make it a `decimal` first: `(decimal)rate`
```

### Past the largest

```sg panic
void main() {
    decimal top = decimal.MaxValue
    print(top + 1)
}
```

```text
panic: overflow: 79228162514264337593543950335 + 1 does not fit in decimal
  --> example.sg:3:11
 3 |     print(top + 1)
   |           ^^^^^^^
  hint: `top.tryAdd(1)` gives `null` instead
```
