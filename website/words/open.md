---
name: open
kind: keyword
summary: Marks a union or an enum that a later version may add variants to: a `match` on it outside its package ends with `_`.
see: union, enum, match, public, flags, use
learn: ../docs/learn/book/05-structs-and-enums.md#unions-and-enums-that-grow-open
---

## Forms

| Form | What it is |
|---|---|
| `public open union DbError { ... }` | a union of variants that a later version may add to |
| `public open enum Signal { ... }` | an enum that a later version may add to |
| `_ => ...`, `var other => ...` | the arm a `match` on it ends with outside its package, where what is added goes |
| `Error(_)`, `Error(other)` | the same inside a pattern |

## What it means

A `match` on a union or an enum names each variant or ends with `_`, so a variant added later makes every `match`
that misses it an error, and the compiler shows each place to look at. In one program that is what is wanted. A
package is another case: the `match` is in the programs that use it, and a variant its next version adds would
stop them from building, though nothing in them changed.

So a union or an enum that a package will grow is marked `open`. A `match` on it outside its package ends with an
arm that takes the rest, `_` or `var name`: on the type itself, and inside a pattern, `Error(_)` where a `Result`
holds it, after `null` where it is a `T?`, and in a tuple. The variants a later version adds go to that arm, and
adding one breaks no program. An arm with `when` does not take the rest, since its condition may be false.

Inside its package an open type is matched as any other, every variant named and no `_` needed, so the package is
shown each place a new variant has to be handled. Every module of a package is inside it, and so is every module
of `std`. The modules of a program are one package too, so `open` on a type of a program changes nothing.

These types of `std` are open, since a later version may add to them: `IoError`, `NumberError`, `DateError`,
`DbError`, `DbValue`, `EncodingError`, `DecodeError`, `ValueKind`, `SpecialKind`, `SpecialValue`, `NameCase`,
`FileKind`, `FileChange`, `Signal`, `ProcessError`, `VariableError`, `CommandLineError`, `CompressError`,
`ZipError`, `ZipMethod`, `JsonErrorKind` and `RegexErrorKind`. Those whose variants are settled are not:
`JsonValue` has what JSON has, and `DayOfWeek` has seven days.

`open` stands after `public` and before `union` or `enum`. It is not written on a `flags enum`, which `match`
does not take apart, nor on a struct or a union of fields. It changes nothing when the program runs: an open type
is laid out and matched as any other. `open` is a word only in front of `union` and `enum`; elsewhere it is a
name, as in `File.open`.

## Examples

### An error of `std`

```sg
string told(read IoError cause) {
    return match cause {
        NotFound => "no such file"
        PermissionDenied => "not allowed"
        _ => $"another error: {cause}".toString()
    }
}

void main() {
    print(told(read IoError.NotFound))
    print(told(read IoError.NoSpace))
}
```

```text
no such file
another error: no space left
```

`_` takes every `IoError` the arms above do not, and those a later version of `std` adds.

### Inside a pattern

```sg
void main() {
    match File.readText("/no/such/folder/notes.txt") {
        Ok(text) => print(text)
        Error(NotFound) => print("no notes yet")
        Error(other) => print($"cannot read the notes: {other}")
    }
}
```

```text
no notes yet
```

`Error(other)` is the arm that takes the rest of the errors, with a name for each.

### A package of your own

The program `shop` takes the package `faults` from the folder beside it:

```text
shop/
  sg.project
  main.sg
faults/
  sg.project
  faults.sg
```

```text title="shop/sg.project"
require faults example.com/ada/faults 1.0.0
local faults ../faults
```

```text title="faults/sg.project"
package example.com/ada/faults
```

```sg file title="faults/faults.sg"
public open union Fault : IFormattable {
    Missing(string name)
    Busy(int seconds)
}

public string describe(read Fault fault) {
    return match fault {
        Missing(name) => $"no {name}".toString()
        Busy(seconds) => $"busy for {seconds} s".toString()
    }
}
```

```sg file title="shop/main.sg"
use faults

void tell(read Fault fault) {
    match fault {
        Busy(seconds) => print($"try again in {seconds} s")
        _ => print(describe(read fault))
    }
}

void main() {
    tell(read Fault.Busy(3))
    tell(read Fault.Missing("disk"))
}
```

```text
$ cd shop
$ sg main.sg
try again in 3 s
no disk
```

`describe`, in the package, names both variants and has no `_`: a variant the package adds is an error there, at
the place that must handle it. `tell`, in the program, ends with `_`, so the next version of `faults` may add a
variant and `shop` still builds.

### Modules of one program

```text
shapes/
  main.sg
  geometry/
    shape.sg
```

```sg file title="shapes/geometry/shape.sg"
public open union Shape {
    Circle(int radius)
    Square(int side)
}
```

```sg file title="shapes/main.sg"
use geometry

int area(read Shape shape) {
    return match shape {
        Circle(r) => 3 * r * r
        Square(side) => side * side
    }
}

void main() {
    print(area(read Shape.Square(4)))
}
```

```text
$ sg shapes
16
```

`geometry` is a module of the program, not a package, so `main.sg` is inside the package of `Shape` and names
each variant with no `_`.

## What the compiler refuses

### A `match` with no `_`

```sg error
string kind(read FileKind kind) {
    return match kind {
        File => "file"
        Directory => "folder"
        Link => "link"
        Other => "other"
    }
}

void main() {
    print(kind(read FileKind.File))
}
```

```text
error: this `match` does not handle every `FileKind` value
  `FileKind` is open: a later version may add variants to it, and only `_` takes them
  --> example.sg:2:18
 2 |     return match kind {
   |                  ^^^^
  hint: add `_ => ...` for everything else
```

Every variant `FileKind` has today is named, and a later version of `std` may add one: `_` is where it goes.

### No `_` inside a pattern

```sg error
string home() {
    return match Environment.get("HOME") {
        Ok(path) => path
        Error(Missing) => "no home"
    }
}

void main() {
    print(home())
}
```

```text
error: this `match` does not handle `Error(_)`
  `VariableError` is open: a later version may add variants to it, and only `_` takes them
  --> example.sg:2:18
 2 |     return match Environment.get("HOME") {
   |                  ^^^^^^^^^^^^^^^^^^^^^^^
  hint: add an arm for it, or `_ => ...` for everything else
```

`Missing` is the one `VariableError` there is today. `Error(_) => "no home"` takes it and those to come.

### `open` on a set of flags

```sg error
open flags enum Access : uint {
    Read
    Write
}

void main() {
    print(Access.Read)
}
```

```text
error: `open` is written in front of a union or an enum, and this is a `flags enum`
  a set of flags is not taken apart by `match`, so a flag a later version adds breaks no program
  --> example.sg:1:1
 1 | open flags enum Access : uint {
   | ^^^^
  hint: leave the word out
```

A flag is asked for with `has`, which a new flag does not change. A struct and a union of fields are refused the
same way: no `match` takes them apart.

### `open` before `public`

```sg error
open public union Shape {
    Circle(int radius)
    Square(int side)
}

void main() {
    print(Shape.Square(2) is Square)
}
```

```text
error: `public` is written before `open`
  --> example.sg:1:6
 1 | open public union Shape {
   |      ^^^^^^
  hint: `public open union Name { ... }`
```
