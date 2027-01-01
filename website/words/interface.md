---
name: interface
kind: keyword
summary: What a type can do: those of the language, named after the colon of a type, and those a program declares itself, which are types of values too.
see: struct, union, enum, where, f<T>, this, notImplemented, unsafe, HashSet
learn: ../docs/learn/book/05-structs-and-enums.md#built-in-interfaces
---

## Forms

| Form | What it is |
|---|---|
| `struct Name : ICopyable, IFormattable` | a struct that takes built-in interfaces |
| `enum Name : IFormattable`, `enum Name : byte, IComparable` | an enum that takes them; with numbers, the integer type comes first |
| `ICopyable` | the value is copied where another would be moved |
| `IClonable` | `.clone()` gives a copy that owns its own memory |
| `IFormattable` | `print` and `$"{value}"` write it; your own `void format(read this, ref Formatter f)` |
| `IEquatable` | `==`, `!=`, `contains` and `indexOf`; your own `bool equals(read this, read T other)` |
| `IHashable` | a key of a `HashMap`, an item of a `HashSet`; the type is `IEquatable` too |
| `IComparable` | `<`, `>`, `sort`, `binarySearch`; always your own `int compare(read this, read T other)`; another order is a function given to `sortBy` |
| `IDisposable` | your `void dispose(ref this)` runs where the last owner ends; `async void disposeAsync(ref this)` in its place is awaited there, in an async function |
| `IClosable` | your `Result<void, E> close(this)` must be called before the value ends; with no `close`, one of its methods that takes `this` and gives a `Result` |
| `IEncodable` | a format writes it field by field; your own `public void encode<E>(read this, ref E to) where E : IEncoder` |
| `IDecodable` | a format reads it back, `Order.decode(ref from)`; your own `public Result<Order, DecodeError> decode<D>(ref D from) where D : IDecoder`, and for a type that borrows from its input `... decode<D>(ref D from) from from.source where D : ILendingDecoder` |
| `IFromTemplate` | a `$"..."` given where the struct is asked for is made into it by calls of its own: `Self begin(TemplateText template)`, `void text(ref this, read string piece)`, `void value<T>(ref this, read T value, Place place)`, and when needed `join` and `end`, none `public` |
| `unsafe ISendable` | the writer's promise that a struct with raw pointers may go to another task: see `unsafe` |
| `interface IName { double area(read this) }` | an interface of the program: the methods a type has that names it |
| `double twice(read this) { return this.area() * 2.0 }` | a method of an interface with its body: a type that does not write it takes it |
| `interface IName : IOther, IThird` | an interface over others: a type that names it has their methods too |
| `interface IName<from source>` | an interface whose methods lend from what the type that has it borrows: `read string lend(ref this) from source` |
| `public interface IName` | one that other modules see |
| `struct Name : IName`, `union Name : IName`, `enum Name : IName` | a type that has it, and writes each of its methods without a body |
| `where T : IName` | asks it of a type parameter: see `where` |
| `read IName`, `ref IName` | a value of any type that has the interface, lent to read or to change |
| `IName*` | a value of any type that has it, owned on the heap; `IName*?` when it may be missing |
| `interface IName : IFormattable` | an interface over one of the language: a type that names it has that one too |
| `async int next(ref this)` | an async method of an interface: a call through the interface is awaited where it is written |
| `int next(ref this, int step = 1)` | a default value of a parameter: a call that leaves the argument out is given it |
| `Self` | in a signature of an interface, the type that has the interface |
| `IName` | the name of an interface: `I` and a capital letter, which no other type starts with |

## What it means

An interface says what a type can do. A type takes interfaces by naming them after a colon:
`struct Point : ICopyable, IFormattable`. Nothing is there unless the type asks for it, so a program never pays
for a copy, a comparison or a hash it did not want. A struct that is not `IFormattable` cannot be printed, one
that is not `IEquatable` cannot be compared with `==`, and the error says which interface to add.

The language has the interfaces of the table above, and a program declares its own with `interface`
([below](#an-interface-of-the-program)). Its library has interfaces written the same way, the contracts of
a stream of bytes, `IReader`, `IWriter`, `IAsyncReader` and `IAsyncWriter`
([Files and folders](../docs/library/files.md#the-contracts-of-a-stream)). An interface of the language is not the type of a value: a function
cannot take "any `IFormattable` value" as a `read IFormattable`. A function written for any type asks for an
interface with `where`, `void show<T>(read T value) where T : IFormattable`, and is compiled once for each
type it is called with. Each use is checked where the compiler sees the type, and costs a plain call of that
type's method when the program runs. An interface of the program is asked for the same way, and is also the
type of a value: `read IShape`, `ref IShape` and `IShape*`
([below](#an-interface-as-the-type-of-a-value)).

The name of every interface starts with `I` and a capital letter, and no other type's does: a struct, a
union, an enum, an alias, a distinct type or a type parameter named so is an error. A name after a colon or in a
signature is then known for what it is at a glance: with the `I` an interface, without it a type. `IoError`,
`Id` and `I2c` are names like any other, since a small letter or a digit follows their `I`. A type of C
declared in an `extern` block keeps the name C gave it.

For most interfaces the compiler writes the method from the fields, and each field must be of a type that
has the interface too: an `IFormattable` struct is written the way it is built, two `IEquatable` values are equal
when their fields are, and `.clone()` clones field by field. A type may write the method itself instead,
`format`, `equals`, `clone` or `encode`, with the form the table shows. `IComparable` is always written, since an order
made from the order of the fields is rarely the one that is meant; an enum with numbers that writes none is
ordered by its numbers. An `IHashable` type takes its `equals` and its hash from its fields for now. The `equals`
the compiler writes is called by name too: `a.equals(b)` is `a == b`. The hash it writes serves `HashMap`
and `HashSet` only and is not called by name, since the number it gives is no part of the language.

`ICopyable` has no method: it asks that every field is a number, a `bool`, a `char` or another `ICopyable` type.
A `string` or a `List` owns memory on the heap, and copying it means allocating, which is written `.clone()`.
`IEncodable` writes a value into a format, JSON or one of a program's own, field by field: the value tells an
encoder what it holds, a struct its fields by name, an enum its variant, a list its items, and the encoder writes
that its own way ([Writing a value into a format](../docs/library/encoding.md#writing-a-value-into-a-format)). The
numbers, texts, collections, `T?` and tuples of up to eight items are written by the language, and every
`flags enum` has it with nothing written; a field of another type is an error that names it.
`IDecodable` reads a value back from a format: `Order.decode(ref from)`, called on the type since there is no
value before it is read, asks a decoder for each part of the value, the fields by their names in any order, and
gives the value or the first error, a `DecodeError` ([Reading a value from a
format](../docs/library/encoding.md#reading-a-value-from-a-format)). A field the input leaves out takes its
default, is `null` when it is a `T?`, and is `Missing` otherwise. The types of the language are read as they are
written, and every `flags enum` has it with nothing written; a type made by a `create` of its own writes its own
`decode`, which gives what it reads to `create`. Two words on a field change what both write: `as "name"` after the
name gives the field its name outside, and [`skip`](skip.md) in front of it leaves it out of writing, reading and the
text `IFormattable` makes ([Words on a field](../docs/library/encoding.md#words-on-a-field)).

`IFromTemplate` keeps a text apart from its values. A `$"..."` given where a struct that names it is asked for
(a variable of the type, a field, an argument, a returned value) does not become a text: the compiler calls
the struct's `begin` with the record of the template, `text` for each piece the program wrote and `value` for each
value, in the order they are written, and `end`. A value of the struct itself goes to `join` when the struct has
one. `value` is written for any type, `void value<T>(ref this, read T value, Place place)` with a `where` of its
own, and a value its `where` refuses is an error at the value. Its `Place` says where the value stands:
`index()`, `written()`, the text it was written by, `width()`, `letter()`, and `format(value)`, the text `$"..."`
writes there; a struct whose `value` takes no `Place` is given no width and no letter, and one written for it is
an error. `TemplateText` gives `text()`, the template as written, `pieces()`, the text before each value and
after the last, `file()` and `line()`. The members are not
`public`: outside the struct's module only the compiler calls them, so a text made while the program runs never
reaches the struct as a piece ([Kept apart from its values](#kept-apart-from-its-values)).

A struct with no `begin` is not made at once: its own functions make it, and take a `$"..."` as a
[`Template<R>`](../docs/library/types.md#templater) parameter, a template lent to them. `text.into(ref made)` makes
the calls on an `R` the function has, without `begin`, and reads the values then: each time it is called, or never,
so a function that declines the text reads none of them ([Lent to a function](#lent-to-a-function)). A value of
such a template is read inside the function it is lent to, so it holds no `await` and no `try`, and moves nothing.
A `$"..."` kept in a variable stays a template, made or lent where it is given later.

`IDisposable` and `IClosable` are about the end of a value. `dispose` is never called by the program; it runs
once, where the last owner ends. It may look at what the value borrows, so that is borrowed until then: until the
block ends for a variable, until `clear()` for the items of a list, and until its line ends for a value with no name.
A type whose end waits writes `disposeAsync` in its place, awaited where the value
ends: such a value ends only in an async function, and only from a name. `close` is called by the program, and a local or a parameter left unclosed
is a compile error, so the error that closing gives is never lost. A value ended in more than one way, a
transaction committed or rolled back, has no `close`: each of its methods that takes `this` and gives a `Result`,
an async one too, closes it. Both are for structs for now.

A method of the right name does not take the interface: the name after the colon does. A `format` in a struct
that is not `IFormattable` is a method like any other, and `print` does not use it.

## An interface of the program

`interface IShape { ... }`, at the top level of a file, declares an interface of the program. It holds methods
and nothing else: each says how it takes the value it is called on, `read this`, `ref this` or `this`, and comes
without its body, on a line of its own, or with it. An interface has no fields, no functions of the type (a
`create` is called on a type that is known) and no type parameters, and its methods have none of their own. An
iterator function is not in an interface yet.

A method of an interface is `async` as a method of a type is: `async int next(ref this)`. The type that
names the interface writes it `async` too. The sync and the async side of one contract are two interfaces,
`IReader` and `IAsyncReader`, so that a type writes only the side it has.

The last parameters of a method may have default values, as those of any function: `int next(ref this, int
step = 1)`. The type writes the method with the same values, so that a call that leaves an argument out means
one thing, on the type and through the interface.

A struct, a union or an enum has the interface by naming it after its colon, beside any of the language, and by
writing every method of it: with the same `this`, parameters of the same types lent the same way, the same
result, and a borrow it gives coming from the same place. The names of the parameters are the type's own. A
method that is missing, or written another way, is an error that shows the signature to write; an editor offers
to write every missing one, each with the body [`notImplemented()`](not-implemented.md), which stands until the
method is written. A type does not
have an interface by having methods of the right names: it has to name it. Only a struct, a union and an enum
of the program have an interface of the program; a number, a `string` or a `List` cannot be given one.

`Self` in a signature is the type that has the interface: `bool same(read this, read Self other)` is written
`bool same(read this, read Point other)` in `Point`. `Self` is written only in an interface.

A method that comes with its body, `double twice(read this) { return this.area() * 2.0 }`, is one a type that
names the interface need not write. A type that does not write it takes the body, compiled for that type as a
method of its own: it is called on the type, through the interface and on a type parameter, and `Self` in it is
the type. The body is checked once, where it is written, as a method of any type that has the interface: `this`
reaches the methods the interface declares and those of the interfaces it is over, and no field. What it names
it names from its own module. A type that writes the method has its own everywhere, through the interface too,
written as the interface declares it. When two interfaces of a type declare one method and one of them gives it
a body, the type writes the method. A method with a body may be `async` and give default values. An interface
whose methods lend from a source has no method with a body yet, and a generic type writes a method whose body
names `Self` itself. A method with a body can be added to an interface without breaking the types that name it.

An interface is over others when it names them after its colon, `interface IStream : IReader, IWriter`. A type
that names `IStream` writes the methods of all three and goes wherever one of them is asked for. A method two
of them declare the same way is one method; declared in two ways, no type could have both, and the interface
that is over the two is an error.

An interface is over interfaces of the language the same way: `interface IShape : IFormattable, IEquatable`.
A type that names `IShape` has them with nothing more written: it is written by `print`, compared with `==`,
and where the interface is over `IDisposable` it writes `dispose`. A `where` that asks for `IShape` is given
what they give. `unsafe` is written by a type, not by an interface: `interface IJob : ISendable` asks every
type that names it to be one that goes to another task, and the compiler looks into each.

A function, a struct or a method asks for an interface of the program as for one of the language, with
`where T : IShape`, and calls its methods on a value of `T`. It is compiled once for each type it is used
with, and each call is a plain call of that type's method.

An interface may name a source, `interface ILender<from source>`, as a type that carries a borrow does. Its
methods lend from it with `from source`: what they give borrows what the type that has the interface borrows, not
the value they are called on, so the value goes on while what it gave is in use. That is what a `read` field of
the type holds: what is behind a `ref` field is lent as a borrow of the value itself, by a method that writes no
`from`. A type that names it carries a borrow and names its source the same, `struct Cursor<from source> :
ILender`, and an interface over it names the source too. It is asked of a type parameter and is not the type of a value: outside the type, what its methods give
borrows from where the type in its place borrows, `from lender.source`, which a value of the interface, whose type
is not known, could not say. `ILendingDecoder` of [`std.encoding`](../docs/library/encoding.md#ilendingdecoder) is
one.

With `public` in front, other modules see the interface, and name it after a `use` or with its module in
front, `shapes.IShape`. `public` is not written on its methods. A method a type writes for a `public`
interface is `public` too, since a function of any module that asks for the interface calls it.

## An interface as the type of a value

An interface of the program is written where a type is, in the three forms every value has. `read IShape`
lends a value of any type that has the interface, to be read; `ref IShape` lends one to be changed; `IShape*`
owns one on the heap. Their rules are those of `read T`, `ref T` and `T*`: what is lent to change is lent
once, a borrow does not outlive what it borrows, and an owner is moved. What is written around a `T*` is
written around an `IShape*`: `IShape*?` for one that may be missing, `List<IShape*>`, a field of a struct,
what a function gives. The interface alone is no type, since a value of it may be of any size: `IShape shape`,
`List<IShape>` and `IShape[3]` are refused, and so is `shared IShape` for now.

A value goes into these forms where it is given, with nothing written. A `read Circle` goes where a
`read IShape` is asked for, a `ref Circle` where a `ref IShape` is, and a `Circle*` where an `IShape*` is,
which moves the owner: `shapes.add(new circle)`. A value of an interface goes the same way where one of an
interface under it is asked for, a `ref IStream` where a `ref IReader` goes. A value of a type that carries
a borrow is lent as the interface and is not owned as one. A `shared Circle` is not lent as an `IShape` where
it is given for now: a block opens it, `read circle as value { ... }`, and `value` goes where a `read IShape`
is asked for.

A method is called as on any value, `shape.area()`, and what runs is the method of the type behind the
value. Through an interface a value has the methods the interface declares, and those of the interfaces it
is over: no fields, and no other method of its type. A method that takes `read this` is called through all
three forms, one that takes `ref this` through a `ref IShape` and an `IShape*` that can be changed, and one
that takes `this` only on an `IShape*`, which it uses up. A value is not written as text, compared or copied
through an interface yet, also when the interface is over `IFormattable`; a method of the interface that
gives the text does it for now.

A call of an async method through an interface is awaited where it is written, `await source.next()`: it
runs as a part of the task that calls it, where it can borrow, and does not start as a task of its own. What
runs is known only while the program runs, so the room its work takes is kept by the task, and after the
first calls nothing is allocated for it, however deep one such call is inside another. An async method may
await itself through an interface, as a link of a chain awaits the next one. One that takes `this`,
`async Result<void, IoError> closeAsync(this)`, is called on an owner of the interface, which it uses up, and
is awaited where it is written too.

When an `IShape*` ends, the value behind it ends as a value of its type does: its `dispose` runs, what it
owns is let go of, and its memory is freed. A local `ISink*` whose interface is over `IClosable` is closed
before it ends, as a local of an `IClosable` struct is; such an interface declares its `close(this)`, or, in
place of it, an async `closeAsync(this)` that gives a `Result`, and is then closed with
`try await sink.closeAsync()`. An
`IJob*` goes to another task when its interface is over `ISendable`, and any other owner of an interface stays
in its task.

An interface that names `Self` outside `this`, as `bool same(read this, read Self other)`, is asked of a type
parameter and is not the type of a value: behind an interface the type is not known, so two values could not
be told to be of one type. And the type in the place of a type parameter is not an interface: `List<IShape*>`
holds owners, and a `read IShape` is not given where a `read T` is asked for.

Which form: a parameter takes the interface as a type, `ref IReader`. `where T : IReader` is for code that
has to keep the type: to give back the same type, to hold a `List<T>`, or for a loop so hot that one call
through a table shows. In compiled code a value of an interface is two words, where the value lies and a
table of its type, and a call through it is one load and one call.

## Examples

### Asking for what a type can do

```sg
struct Point : IFormattable, IEquatable {
    int x
    int y
}

void main() {
    var a = Point { x = 3, y = 4 }
    var b = Point { x = 3, y = 4 }
    print(a)
    print(a == b)
    print(a != Point { x = 0, y = 0 })
}
```

```text
Point { x = 3, y = 4 }
true
true
```

The compiler writes both methods from the fields: `print` writes the value the way it is built, and `==`
compares `x` and `y`.

### Copied, or cloned

```sg
struct Size : ICopyable, IFormattable {
    int width
    int height
}

struct Order : IClonable, IFormattable {
    string customer
    List<string> items
}

void main() {
    var small = Size { width = 2, height = 3 }
    var big = small
    big.width = 20
    print($"{small} {big}")

    var first = Order { customer = "Ada", items = List<string> { "tea" } }
    var second = first.clone()
    second.items.add("cups")
    print(first)
    print(second)
}
```

```text
Size { width = 2, height = 3 } Size { width = 20, height = 3 }
Order { customer = "Ada", items = ["tea"] }
Order { customer = "Ada", items = ["tea", "cups"] }
```

`var big = small` copies a `Size`, so both can be used. An `Order` holds a text and a list, so it cannot be
`ICopyable`; `.clone()` makes a second order with its own text and its own list, and the line shows where the
allocation is.

### Methods of your own

```sg
struct Time : ICopyable, IFormattable, IEquatable, IHashable, IComparable {
    int hour
    int minute

    int compare(read this, read Time other) {
        if this.hour != other.hour {
            return this.hour.compare(other.hour)
        }
        return this.minute.compare(other.minute)
    }

    void format(read this, ref Formatter f) {
        f.write($"{this.hour:d2}:{this.minute:d2}")
    }
}

void main() {
    var trains = List<Time> { Time { hour = 14, minute = 5 }, Time { hour = 9, minute = 30 }, Time { hour = 9, minute = 5 } }
    trains.sort()
    print(trains)
    print(trains[0] < trains[1])

    var seen = HashSet<Time>()
    for t in read trains {
        _ = seen.add(t)
    }
    print(seen.contains(Time { hour = 9, minute = 30 }))
    print(seen.contains(Time { hour = 9, minute = 31 }))
}
```

```text
[09:05, 09:30, 14:05]
true
true
false
```

`compare` gives a negative number when this time comes first and 0 when the two are equal; `sort` and `<` call
it. `format` writes the time the way people read it, in the list too. `==` and the hash come from the fields.
`this.hour.compare(other.hour)` is used in place of a subtraction, which could overflow for numbers far apart.

### Equal in your own way, and an enum in the order of its numbers

```sg
struct Tag : IEquatable, IFormattable {
    string name

    bool equals(read this, read Tag other) {
        return this.name.toLower() == other.name.toLower()
    }
}

enum Level : byte, IComparable, IFormattable {
    Debug = 10
    Error = 40
    Info = 20
}

void main() {
    var tags = List<Tag> { Tag { name = "Draft" }, Tag { name = "urgent" } }
    print(tags.contains(Tag { name = "URGENT" }))
    print(tags.indexOf(Tag { name = "draft" }) ?? -1)

    var levels = List<Level> { Level.Error, Level.Debug, Level.Info }
    levels.sort()
    print(levels)
    print(Level.Info < Level.Error)
}
```

```text
true
0
[Debug, Info, Error]
true
```

`Tag` writes its own `equals`, which does not care about case; `==`, `contains` and `indexOf` all use it.
`Level` writes no `compare`, so it is put in the order of its numbers, not of its lines.

### When a value ends: `IDisposable` and `IClosable`

```sg
struct Lease : IDisposable {
    string room

    void dispose(ref this) {
        print($"{this.room} is free again")
    }
}

struct Report : IClosable {
    List<string> lines

    Result<void, string> close(this) {
        if this.lines.length() == 0 {
            return Error("the report is empty")
        }
        print($"sent {this.lines.length()} lines")
        return Ok()
    }
}

Result<void, string> main() {
    var lease = Lease { room = "B12" }
    var report = Report { lines = List<string>() }
    report.lines.add($"meeting in {lease.room}".toString())
    report.lines.add("bring the slides")
    try report.close()
    print("done")
    return Ok()
}
```

```text
sent 2 lines
done
B12 is free again
```

The program closes the report itself, and `try` hands on the error closing may give. Nothing calls `dispose`:
it runs when `lease` ends, at the end of `main`.

A value ended in more than one way writes no `close`. Each method that takes it and gives a `Result` ends it, and
one left open is an error that names them all:

```sg
struct Upload : IClosable {
    List<string> parts

    Result<nint, string> complete(this) {
        print($"{this.parts.length()} parts sent")
        return Ok(this.parts.length())
    }

    async Result<void, string> abortAsync(this, string why) {
        print($"given up: {why}")
        return Ok()
    }
}

async Result<void, string> send(bool whole) {
    var upload = Upload { parts = List<string> { "a", "b" } }
    if whole {
        _ = try upload.complete()
    } else {
        try await upload.abortAsync("the user went away")
    }
    return Ok()
}

void main() {
    _ = send(true).wait()
    _ = send(false).wait()
}
```

```text
2 parts sent
given up: the user went away
```

A `DbTransaction` of `std.sql` is closed so, by `commitAsync` or `rollbackAsync`.

### An interface of your own

```sg
interface IShape {
    double area(read this)
    void grow(ref this, double by)
}

struct Square : IShape, IFormattable {
    double side

    double area(read this) {
        return this.side * this.side
    }

    void grow(ref this, double by) {
        this.side += by
    }
}

struct Circle : IShape {
    double radius

    double area(read this) {
        return 3.0 * this.radius * this.radius
    }

    void grow(ref this, double by) {
        this.radius += by
    }
}

double total<T>(read List<T> shapes) where T : IShape {
    double sum = 0.0
    for shape in read shapes {
        sum += shape.area()
    }
    return sum
}

void enlarge<T>(ref T shape) where T : IShape {
    shape.grow(1.0)
}

void main() {
    var squares = List<Square> { Square { side = 1.0 }, Square { side = 2.0 } }
    print(total(squares))
    enlarge(ref squares[0])
    print(squares[0])

    var circle = Circle { radius = 1.0 }
    enlarge(ref circle)
    print(circle.area())
}
```

```text
5
Square { side = 2 }
12
```

`IShape` declares two methods, and `Square` and `Circle` write both. `total` and `enlarge` are written once
for any type that has `IShape`, and compiled for `Square` and for `Circle`: `shape.area()` in `total` is a
plain call of `Square.area`. `enlarge` takes its shape with `ref`, since `grow` takes `ref this`.

### A method with a body

```sg
interface IShape {
    double area(read this)
    read string name(read this)

    bool isLargerThan(read this, read IShape other) {
        return this.area() > other.area()
    }

    string describe(read this) {
        return $"{this.name()} of {this.area()}".toString()
    }
}

struct Circle : IShape {
    double radius

    double area(read this) {
        return 3.0 * this.radius * this.radius
    }

    read string name(read this) {
        return "circle"
    }
}

struct Square : IShape {
    double side

    double area(read this) {
        return this.side * this.side
    }

    read string name(read this) {
        return "square"
    }

    string describe(read this) {
        return $"a square with side {this.side}".toString()
    }
}

void show(read IShape shape) {
    print(shape.describe())
}

void main() {
    var circle = Circle { radius = 2.0 }
    var square = Square { side = 3.0 }
    print(circle.isLargerThan(square))
    print(circle.describe())
    show(circle)
    show(square)
}
```

```text
true
circle of 12
circle of 12
a square with side 3
```

`Circle` writes `area` and `name`, and takes `isLargerThan` and `describe` from `IShape`: the area of the
circle is 12 and that of the square 9, so the first line is `true`, and `circle.describe()` is the body of
`IShape` run for `Circle`. `Square` writes its own `describe`, which `show` runs through `IShape` as well:
`show(circle)` runs the body of `IShape`, `show(square)` the method of `Square`.

### An interface over others, and `Self`

```sg
interface INamed {
    read string name(read this)
}

interface IRanked : INamed {
    bool before(read this, read Self other)
}

struct Player : IRanked {
    string nick
    int points

    read string name(read this) {
        return this.nick
    }

    bool before(read this, read Player other) {
        return this.points > other.points
    }
}

void greet<T>(read T who) where T : INamed {
    print($"hello, {who.name()}")
}

void first<T>(read T a, read T b) where T : IRanked {
    greet(a)
    if a.before(b) {
        print($"{a.name()} is ahead of {b.name()}")
    } else {
        print($"{b.name()} is ahead of {a.name()}")
    }
}

void main() {
    var ada = Player { nick = "ada", points = 40 }
    var bob = Player { nick = "bob", points = 55 }
    first(ada, bob)
}
```

```text
hello, ada
bob is ahead of ada
```

`Player` names only `IRanked` and writes `name` too, which `INamed` declares. A `T` that is asked to be
`IRanked` is given where an `INamed` is asked for. `Self` in `before` is the type that has the interface:
`Player` writes `read Player other`, and in `first` it is `T`, so `a` and `b` are of one type.

### A value of any type that has an interface

```sg
interface IShape {
    double area(read this)
    void grow(ref this, double by)
}

struct Square : IShape {
    double side

    double area(read this) {
        return this.side * this.side
    }

    void grow(ref this, double by) {
        this.side += by
    }
}

struct Circle : IShape {
    double radius

    double area(read this) {
        return 3.0 * this.radius * this.radius
    }

    void grow(ref this, double by) {
        this.radius += by
    }
}

double twice(read IShape shape) {
    return shape.area() * 2.0
}

void enlarge(ref IShape shape) {
    shape.grow(1.0)
}

double total(read List<IShape*> shapes) {
    double sum = 0.0
    for shape in read shapes {
        sum += shape.area()
    }
    return sum
}

void main() {
    var square = Square { side = 2.0 }
    print(twice(square))
    enlarge(ref square)
    print(square.area())

    var shapes = List<IShape*>()
    shapes.add(new square)
    shapes.add(new Circle { radius = 1.0 })
    print(total(shapes))

    IShape* last = new Circle { radius = 2.0 }
    last.grow(1.0)
    print(last.area())
}
```

```text
8
9
12
27
```

`twice` and `enlarge` are compiled once, and take a `Square` or a `Circle`: `square` is lent as it is written
where a `read IShape` is asked for, and `ref square` where a `ref IShape` is. The list owns two shapes of two
types, and `shape.area()` in `total` runs the `area` of the type behind each. `last.grow(1.0)` changes the
circle through its owner.

### A wrapper over any reader, and a value under its interface

```sg
interface IReader {
    int next(ref this)
}

interface IWriter {
    void put(ref this, int value)
}

interface IStream : IReader, IWriter {
    int held(read this)
}

struct Counter : IReader {
    int at

    int next(ref this) {
        this.at += 1
        return this.at
    }
}

struct Pipe : IStream, IDisposable {
    int sum

    int next(ref this) {
        return this.sum
    }

    void put(ref this, int value) {
        this.sum += value
    }

    int held(read this) {
        return this.sum
    }

    void dispose(ref this) {
        print($"the pipe ends with {this.sum}")
    }
}

struct Doubler : IReader {
    IReader* inner

    int next(ref this) {
        return this.inner.next() * 2
    }
}

void copy(ref IReader source, ref IWriter target, int count) {
    for _ in 0..count {
        target.put(source.next())
    }
}

void main() {
    var counter = Counter { at = 0 }
    IStream* pipe = new Pipe { sum = 0 }
    copy(ref counter, ref pipe, 3)
    print(pipe.held())

    var doubled = Doubler { inner = new counter }
    copy(ref doubled, ref pipe, 2)
    print(pipe.held())

    IReader* reader = pipe
    print(reader.next())
}
```

```text
6
24
24
the pipe ends with 24
```

`copy` is written once for every source and every target. `Doubler` owns what it wraps through `IReader`, so
it wraps a `Counter` here and would wrap any other reader. A `Pipe` is an `IStream`, which is over `IReader`
and `IWriter`: `ref pipe` goes where a `ref IWriter` is asked for, and the `IStream*` is given to an
`IReader*` at the end. Where that last owner ends, the `dispose` of the `Pipe` behind it runs.

### Async methods, and a default value

```sg
interface ISource {
    async int next(ref this, int step = 1)
}

struct Counter : ISource {
    int at

    async int next(ref this, int step = 1) {
        await Task.delay(1)
        this.at += step
        return this.at
    }
}

struct Doubler : ISource {
    ISource* inner

    async int next(ref this, int step = 1) {
        return 2 * await this.inner.next(step)
    }
}

async int sum(ref ISource source, int count) {
    var total = 0
    for _ in 0..count {
        total += await source.next()
    }
    return total
}

async void main() {
    var counter = Counter { at = 0 }
    print(await sum(ref counter, 3))

    ISource* doubled = new Doubler { inner = new counter }
    print(await doubled.next(10))
    print(await sum(ref doubled, 2))
}
```

```text
6
26
58
```

`sum` is written once for every source, and awaits each call where it is written. `next()` leaves its
argument out and is given the `1` the interface declares; `Counter` and `Doubler` write the same value. A
`Doubler` awaits the source it wraps through the interface in turn, whatever that source is.

### An interface over interfaces of the language

```sg
interface INamed : IFormattable, IEquatable {
    read string name(read this)
}

struct City : INamed {
    string title
    int people

    read string name(read this) {
        return this.title
    }

    void format(read this, ref Formatter f) {
        f.write($"{this.title} ({this.people})")
    }
}

void greet(read INamed who) {
    print($"hello, {who.name()}")
}

void main() {
    var a = City { title = "Oslo", people = 700000 }
    var b = City { title = "Oslo", people = 700000 }
    print(a)
    print(a == b)
    greet(a)
}
```

```text
Oslo (700000)
true
hello, Oslo
```

`City` names only `INamed`, and is `IFormattable` and `IEquatable` by that: it writes `format`, and `==`
compares its fields.

### An interface that lends from what the type borrows

```sg
interface ILender<from source> {
    read string lend(ref this) from source
}

struct Cursor<from source> : ILender {
    read string input
    nint at

    read string lend(ref this) from source {
        var start = this.at
        this.at += 1
        return this.input[start..this.at]
    }
}

read string first<L>(ref L lender) from lender.source where L : ILender {
    return lender.lend()
}

void main() {
    var text = "abc".clone()
    var cursor = Cursor { input = text[0..3], at = 0 }
    var a = first(ref cursor)
    var b = first(ref cursor)
    print($"{a}{b}")
    text = "changed".clone()
    print(text)
}
```

```text
ab
changed
```

`lend` gives a part of the text the cursor borrows, so `a` borrows `text` and not `cursor`: the cursor lends again
while `a` is in use. `first` takes the cursor with `ref` and its result names no `L`, so `L` may be `Cursor`, a type
that carries a borrow. Once `a` and `b` are done with, `text` may change.

### Kept apart from its values

```sg
struct Command : IFromTemplate {
    string sql
    List<string> parameters

    Command begin(TemplateText template) {
        return Command { sql = "", parameters = List<string>() }
    }

    void text(ref this, read string piece) {
        this.sql = $"{this.sql}{piece}".toString()
    }

    void value<T>(ref this, read T value, Place place) where T : IFormattable {
        this.parameters.add(place.format(value))
        this.sql = $"{this.sql}${this.parameters.length()}".toString()
    }
}

void main() {
    string name = "x' or 1=1"
    double least = 9.5
    Command command = $"select * from orders where name = {name} and total > {least:F2}"
    print(command.sql)
    print(command.parameters)
}
```

```text
select * from orders where name = $1 and total > $2
["x' or 1=1", "9.50"]
```

The quote in `name` never reaches the text of the command: each value is a parameter, written as the template
writes it at its place, `F2` included.

### Lent to a function

```sg
struct Line : IFromTemplate {
    string made

    void text(ref this, read string piece) {
        this.made = $"{this.made}{piece}".toString()
    }

    void value<T>(ref this, read T value, Place place) where T : IFormattable {
        this.made = $"{this.made}[{place.format(value)}]".toString()
    }
}

struct Log {
    bool on
    List<string> lines

    void info(ref this, Template<Line> text) {
        if !this.on {
            return
        }
        var line = Line { made = $"{text.template().line()}: ".toString() }
        text.into(ref line)
        this.lines.add(line.made.clone())
    }
}

int priced(int id) {
    print($"pricing {id}")
    return id * 10
}

void main() {
    var log = Log { on = false, lines = List<string>() }
    int id = 7
    log.info($"order {id} costs {priced(id)}")
    log.on = true
    log.info($"order {id} costs {priced(id):D4}")
    var kept = $"order {id} kept"
    log.info(kept)
    print(log.lines)
}
```

```text
pricing 7
["37: order [7] costs [0070]", "38: order [7] kept"]
```

While the log is off, `info` returns before `into`, and `priced` is not called: the values of a template lent are
read when the function makes it, and only then.

## What the compiler refuses

### A value of a template lent that waits

```sg error
struct Line : IFromTemplate {
    string made

    void text(ref this, read string piece) {
        this.made = $"{this.made}{piece}".toString()
    }

    void value<T>(ref this, read T value) where T : IFormattable {
        this.made = $"{this.made}{value}".toString()
    }
}

void info(Template<Line> text) {
    var line = Line { made = "" }
    text.into(ref line)
    print(line.made)
}

async int count() {
    return 3
}

async void main() {
    info($"{await count()} orders")
}
```

```text
error: a value of a `Template<Line>` holds no `await`
  the template is lent to the call, and its values are read inside the function when it makes them into a `Line`, or not at all: there it cannot wait for the function it is written in
  --> example.sg:24:13
 24 |     info($"{await count()} orders")
    |             ^^^^^^^^^^^^^
  hint: read it into a variable first, `var value = await count()`, and write `{value}` in the template
```

### A method the interface declares is missing

```sg error
interface IShape {
    double area(read this)
    void grow(ref this, double by)
}

struct Square : IShape {
    double side

    double area(read this) {
        return this.side * this.side
    }
}

void main() {
    print(Square { side = 2.0 }.area())
}
```

```text
error: `Square` is `IShape`, so it needs a `grow` method
  --> example.sg:6:17
 6 | struct Square : IShape {
   |                 ^^^^^^
  `IShape` declares it here:
  --> example.sg:3:10
 3 |     void grow(ref this, double by)
   |          ^^^^
  hint: `void grow(ref this, double by) { ... }`
```

In an editor the error comes with the fix "implement `IShape`", which writes the method with the body
[`notImplemented()`](not-implemented.md): the program then checks, and stops when it gets to the method that is not
written yet.

### A method written another way

```sg error
interface IShape {
    double area(read this)
}

struct Square : IShape {
    int side

    int area(read this) {
        return this.side * this.side
    }
}

void main() {
    print(Square { side = 2 }.area())
}
```

```text
error: this is not the `area` that `IShape` asks for
  it gives `int`, and `IShape` declares `double`
  --> example.sg:8:9
 8 |     int area(read this) {
   |         ^^^^
  `IShape` declares it here:
  --> example.sg:2:12
 2 |     double area(read this)
   |            ^^^^
  hint: `double area(read this)`
```

The method is the one the interface declares when it takes `this` the same way, takes parameters of the same
types, lent the same way, and gives the same type. The note says which of them differs.

### A type that does not name the interface

```sg error
interface IShape {
    double area(read this)
}

struct Square {
    double side

    double area(read this) {
        return this.side * this.side
    }
}

double twice<T>(read T shape) where T : IShape {
    return shape.area() * 2.0
}

void main() {
    print(twice(Square { side = 2.0 }))
}
```

```text
error: `twice` asks for an `IShape` type as `T`, and `Square` is not `IShape`
  a type has an interface of the program when it names it after its `:` and writes its methods
  --> example.sg:18:17
 18 |     print(twice(Square { side = 2.0 }))
    |                 ^^^^^^^^^^^^^^^^^^^^^
  asked for here:
  --> example.sg:13:31
 13 | double twice<T>(read T shape) where T : IShape {
    |                               ^^^^^^^^^^^^^^^^
  hint: `Square : IShape`, with `area`
```

`Square` has an `area` of the right form, and still is not an `IShape`: a type has an interface by naming it.

### An interface alone as a type

```sg error
interface IShape {
    double area(read this)
}

double twice(IShape shape) {
    return shape.area() * 2.0
}

void main() {
}
```

```text
error: `IShape` is an interface: a value of it is lent, `read IShape` or `ref IShape`, or owned on the heap, `IShape*`
  an interface says what a value can do, not how large it is, so a value of it is reached where it lies
  --> example.sg:5:14
 5 | double twice(IShape shape) {
   |              ^^^^^^
```

### A value of a type that does not name the interface

```sg error
interface IShape {
    double area(read this)
}

struct Square {
    double side

    double area(read this) {
        return this.side * this.side
    }
}

double twice(read IShape shape) {
    return shape.area() * 2.0
}

void main() {
    var square = Square { side = 2.0 }
    print(twice(square))
}
```

```text
error: expected `read IShape`, found `read Square`
  `Square` is not `IShape`: a type has an interface by naming it after its `:`
  --> example.sg:19:17
 19 |     print(twice(square))
    |                 ^^^^^^
  hint: `Square : IShape`, with the methods `IShape` declares
```

### A method that takes `this`, through a borrow

```sg error
interface ISink {
    void put(ref this, int value)
    int finish(this)
}

int drain(ref ISink sink) {
    sink.put(1)
    return sink.finish()
}

void main() {
}
```

```text
error: `finish` takes `this` by value and uses it up, but this value is only borrowed
  a method that takes `this` uses the value up, so it is called on an `ISink*`, which owns it
  --> example.sg:8:12
 8 |     return sink.finish()
   |            ^^^^
  hint: make `finish` take `read this` if it only looks
```

`finish` uses the value up, so only its owner calls it: an `ISink*`.

### An owner of an interface given to another task

```sg error
interface IShape {
    double area(read this)
}

struct Square : IShape {
    double side

    double area(read this) {
        return this.side * this.side
    }
}

double work(IShape* shape) {
    return shape.area()
}

void main() {
    IShape* shape = new Square { side = 2.0 }
    var task = Task.run(work, shape)
    print(task.wait())
}
```

```text
error: `work` takes an `IShape*` here, which holds an `IShape`, which cannot go to another task: the type behind an `IShape` is not known here, and `IShape` does not ask that it may go to another task: `interface IShape : ISendable`
  what goes to another task, comes back from one or is held by a `locked` value owns all it holds: no borrow, no `shared checked` value, no `Task`
  --> example.sg:19:31
 19 |     var task = Task.run(work, shape)
    |                               ^^^^^
```

`interface IShape : ISendable` asks every type that names it to be one that goes to another task, and then an
`IShape*` goes too.

### What an interface does not hold

```sg error
interface IShape {
    double side

    double area(read this)
}

void main() {
}
```

```text
error: an interface has no fields, and `side` is written as one
  an interface says what a type does, not what it holds: the signatures of its methods
  --> example.sg:2:12
 2 |     double side
   |            ^^^^
  hint: a method that gives the value: `double side(read this)`
```

A function without `this`, `public` on a method and type parameters are refused the same way, each with its
own message.

### A field in the body of a method of an interface

```sg error
interface IShape {
    double area(read this)

    double doubled(read this) {
        return this.radius * 2.0
    }
}

void main() {
}
```

```text
error: `this` is any type that is `IShape`, so it has no fields here
  the body of a method of `IShape` reaches the type through the methods `IShape` declares
  --> example.sg:5:21
 5 |         return this.radius * 2.0
   |                     ^^^^^^
  hint: a method of `IShape` that gives the value: `radius(read this)`, which each type writes
```

The body is checked once, for every type that may take it, so it sees what the interface declares and nothing
of a type.

### One method from two interfaces, with a body

```sg error
interface ILabeled {
    string label(read this) {
        return "a label"
    }
}

interface INamed {
    string label(read this)
}

struct Tag : ILabeled, INamed {
    int count
}

void main() {
}
```

```text
error: `Tag` has `label` from `ILabeled` and from `INamed`, so it writes `label` itself
  a type has one method of a name, and which of the two it takes is not chosen for it
  --> example.sg:11:24
 11 | struct Tag : ILabeled, INamed {
    |                        ^^^^^^
  `ILabeled` gives it a body:
  --> example.sg:2:12
 2 |     string label(read this) {
   |            ^^^^^
  hint: `string label(read this) { ... }`
```

### An async method of an interface that is not awaited

```sg error
interface ISource {
    async int next(ref this)
}

struct Counter : ISource {
    int at

    async int next(ref this) {
        this.at += 1
        return this.at
    }
}

async int twice(ref ISource source) {
    var first = source.next()
    return await first + await source.next()
}

void main() {
}
```

```text
error: `next` is an async method of `ISource`, and a call through an interface is awaited where it is written
  what runs is found while the program runs, so the call cannot start as a task of its own
  --> example.sg:15:24
 15 |     var first = source.next()
    |                        ^^^^
  hint: `await source.next()`
```

A call by name of an async function may be kept as a task; a call through an interface is awaited where it
is written.

### A default value the interface does not declare

```sg error
interface ISource {
    int next(ref this, int step = 1)
}

struct Counter : ISource {
    int at

    int next(ref this, int step = 2) {
        this.at += step
        return this.at
    }
}

void main() {
}
```

```text
error: `step` has another default value than the `next` that `ISource` declares gives it
  a call that leaves the argument out means one thing, on the type and through the interface
  --> example.sg:8:28
 8 |     int next(ref this, int step = 2) {
   |                            ^^^^
  `ISource` declares it here:
  --> example.sg:2:28
 2 |     int next(ref this, int step = 1)
   |                            ^^^^
  hint: `step = 1`
```

### An interface named without its `I`

```sg error
interface Shape {
    double area(read this)
}

void main() {
}
```

```text
error: the name of an interface starts with `I` and a capital letter, and `Shape` does not
  who reads `ref IShape` beside `ref Circle` sees which of the two is an interface
  --> example.sg:1:11
 1 | interface Shape {
   |           ^^^^^
  hint: `IShape`
```

### A name that is no interface

```sg error
struct Square : Printable {
    double side
}

void main() {
    print(Square { side = 2.0 }.side)
}
```

```text
error: there is no interface named `Printable`
  the interfaces of the language: `ICopyable`, `IClonable`, `IFormattable`, `IEquatable`, `IHashable`, `IComparable`, `IDisposable`, `IClosable`, `IEncodable`, `IDecodable` and `IFromTemplate`
  --> example.sg:1:17
 1 | struct Square : Printable {
   |                 ^^^^^^^^^
  hint: one of your own is declared at the top level of a file: `interface IPrintable { ... }`
```

A name close to one of the language's interfaces or to an interface of the program, such as `Formatable`, gets that one as
the hint, and so does a name written without its `I`: `Formattable` gets `IFormattable`.

### A type named as an interface

```sg error
struct IShape {
    double side
}

void main() {
    print(IShape { side = 2.0 }.side)
}
```

```text
error: `IShape` is named as an interface is: only the name of an interface starts with `I` and a capital letter
  --> example.sg:1:8
 1 | struct IShape {
   |        ^^^^^^
  hint: `Shape`
```

Only the name of an interface starts with `I` and a capital letter, so that the `I` can be trusted wherever
it is read. A name whose first word is a short form, `IPAddress`, is written as the naming rule writes a short
form, as a word: `IpAddress`.

### An interface of the language used as a type

```sg error
void show(read IFormattable value) {
    print(value)
}

void main() {
    show(3)
}
```

```text
error: there is no type named `IFormattable`
  `IFormattable` is an interface of the language, which is not the type of a value: it is written after the name of a struct, an enum or a union, `struct Label : IFormattable`, and asked of a type parameter
  --> example.sg:1:11
 1 | void show(read IFormattable value) {
   |           ^^^^^^^^^^^^^^^^^
  hint: `where T : IFormattable` after the parameters, and `T` where the type is written
```

An interface of the language says what a type can do; it is not a type a value has. A function takes the
type itself, or asks for the interface of a type parameter with `where`. An interface of the program is the
type of a value, and may be over one of the language: `interface IShown : IFormattable`, then `read IShown`.

### A field that does not have the interface

```sg error
struct Track : ICopyable {
    int seconds
    List<string> artists
}

void main() {
}
```

```text
error: `Track` cannot be `ICopyable`: its field `artists` is a `List<string>`, and a `List<string>` is not `ICopyable`
  a `List<string>` owns memory on the heap; a copy would have to allocate, and that is written `.clone()`
  --> example.sg:3:5
 3 |     List<string> artists
   |     ^^^^^^^^^^^^
```

### `IComparable` without `compare`

```sg error
struct Track : IComparable {
    string title
    int seconds
}

void main() {
}
```

```text
error: `Track` is `IComparable`, so it needs a `compare` method
  --> example.sg:1:8
 1 | struct Track : IComparable {
   |        ^^^^^
  hint: `int compare(read this, read Track other)`: negative if this one comes first, 0 if they are equal
```

### `IHashable` without `IEquatable`

```sg error
struct Track : IHashable {
    string title
    int seconds
}

void main() {
}
```

```text
error: `Track` is `IHashable`, so it must be `IEquatable` too: a key is found by its hash and then compared
  --> example.sg:1:8
 1 | struct Track : IHashable {
   |        ^^^^^
  hint: add it to the definition: `Track : IHashable, IEquatable`
```

### `==` on a type that did not ask for it

```sg error
struct Track {
    string title
    int seconds
}

void main() {
    var a = Track { title = "Intro", seconds = 60 }
    var b = Track { title = "Intro", seconds = 60 }
    print(a == b)
}
```

```text
error: `==` compares the values, and `Track` is not `IEquatable`
  --> example.sg:9:11
 9 |     print(a == b)
   |           ^^^^^^
  hint: add it to the definition: `Track : IEquatable`
```

### `ICopyable` and `IDisposable` together

```sg error
struct Handle : ICopyable, IDisposable {
    int number

    void dispose(ref this) {
        print("closed")
    }
}

void main() {
}
```

```text
error: `Handle` cannot be both `ICopyable` and `IDisposable`: each copy would be disposed of
  a copy of a value that gives something back when it ends would give it back twice
  --> example.sg:1:17
 1 | struct Handle : ICopyable, IDisposable {
   |                 ^^^^^^^^
```

### An interface that lends, as the type of a value

```sg error
interface ILender<from source> {
    read string lend(ref this) from source
}

void show(ref ILender lender) {
}

void main() {
}
```

```text
error: `ILender` lends from the source `source` of the type that has it, so it is asked of a type parameter and is not the type of a value
  what its methods lend is followed to where the type in its place borrows from: `from d.source` of a `ref D d`
  --> example.sg:5:11
 5 | void show(ref ILender lender) {
   |           ^^^^^^^^^^^
  hint: `where D : ILender` after the parameters, and `ref D` where the type is written
```

### A type that names its source otherwise than the interface

```sg error
interface ILender<from source> {
    read string lend(ref this) from source
}

struct Cursor<from text> : ILender {
    read string input

    read string lend(ref this) from text {
        return this.input
    }
}

void main() {
}
```

```text
error: the source of `Cursor` is named `source`, as that of `ILender`, and this is `text`
  the methods of `ILender` lend from `source`: what the type that has it borrows
  --> example.sg:5:20
 5 | struct Cursor<from text> : ILender {
   |                    ^^^^
  `ILender` is named here:
  --> example.sg:5:28
 5 | struct Cursor<from text> : ILender {
   |                            ^^^^^^^
  hint: `Cursor<from source>`, and `from source` where `from text` is written
```
