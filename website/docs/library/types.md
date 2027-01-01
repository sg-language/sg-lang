---
title: What every type has
description: The methods the language gives a struct, a union, an enum, a T?, a bool, a shared T, a template lent, an async function value and any value, the variants of Result, and the functions of the language.
sidebar_position: 15
---

# What every type has

Some methods are not written by anyone: the language makes them for a struct, a union or an enum that asks for them, or
has them on every value of a kind. And a few functions belong to no type at all. They are here, each once.

## `struct`

What the language makes for a struct of yours, by what the struct says it is (`struct Label : IClonable,
IEquatable { ... }`):

| Signature | What it does |
|---|---|
| `T clone(read this)` | For an `IClonable` struct: a copy that owns its own memory, each field cloned, unless the struct writes its own `clone` |
| `bool equals(read this, read T other)` | For an `IEquatable` struct: field by field, what `==` is short for, unless the struct writes its own `equals` |
| `void encode<E>(read this, ref E to)` | For an `IEncodable` struct: its fields, each by its name or the name `as` gives it, given to the encoder `to`, a type that names `IEncoder`, but those with `skip` ([words on a field](encoding.md#words-on-a-field)), unless the struct writes its own `encode` |
| `Result<T, DecodeError> T.decode<D>(ref D from)` | For an `IDecodable` struct: the value read from the decoder `from`, a type that names `IDecoder`, each field by its name or the name `as` gives it and each left out, or with `skip`, taking its default, unless the struct writes its own `decode`; for one that carries a borrow, from a decoder that lends, `ILendingDecoder`, its texts and bytes lent from the input without a copy ([reading without a copy](encoding.md#reading-without-a-copy)); a struct that names `IValidatable` is checked by its `validate` once every field has read ([checking what was read](encoding.md#checking-what-was-read)) |
| `T T.fromBytes(read byte[] bytes)` | For a struct that every pattern of bits is a value of (numbers, arrays of them, such structs): the value those bytes are, with no `unsafe`; bytes of another length are a panic |

`compare` is not made for a struct: an `IComparable` struct writes its own `int compare(read this, read T
other)`, negative when this comes first.

```sg
struct Label : IClonable, IEquatable, IFormattable {
    string text
    int size
}

struct Pair : ICopyable, IFormattable {
    ushort first
    ushort second
}

void main() {
    var title = Label { text = "Ownership".clone(), size = 24 }
    var copy = title.clone()
    print($"{copy} {copy.equals(title)} {copy == title}")
    var bytes = byte[4] { 1, 0, 2, 0 }
    print(Pair.fromBytes(bytes))
}
```

It prints:

```text
Label { text = "Ownership", size = 24 } true true
Pair { first = 1, second = 2 }
```

## `union` and `enum`

| Signature | What it does |
|---|---|
| `T clone(read this)` | For an `IClonable` union: a copy that owns what its variant holds |
| `bool equals(read this, read T other)` | For an `IEquatable` union or enum: the same variant holding equal values, what `==` is short for |
| `void encode<E>(read this, ref E to)` | For an `IEncodable` union or enum, and every `flags enum`: the variant, and each value it carries by its name, given to the encoder `to`; a `flags enum` as the list of its flags |
| `Result<T, DecodeError> T.decode<D>(ref D from)` | For an `IDecodable` union or enum, and every `flags enum`: the variant read by its name from the decoder `from`, with each value it carries; a `flags enum` from the list of its flags; a union that carries a borrow from a decoder that lends, `ILendingDecoder` |
| `int compare(read this, read T other)` | For an enum with numbers (`enum Level : int, IComparable`): by the numbers, with nothing to write |
| `T? T.fromValue(N value)` | For an enum with numbers: the variant that has the number, or `null`. For a `flags enum`: the set whose bits the number is, or `null` when a bit of it is no flag |
| `bool has(this, T flags)` | For a `flags enum`: whether the set has every flag of `flags` |
| `bool isEmpty(this)` | For a `flags enum`: whether the set has no flag |
| `T T.none()` | For a `flags enum`: the set with no flag |
| `read T[] T.values()` | For an enum that is a list of names, with numbers or not: its variants in the order they are written, lent from one array for the whole run. A `flags enum` goes over its flags with `for flag in ~T.none()` |

```sg
enum Level : int, ICopyable, IComparable, IFormattable {
    Low = 1
    High = 5
}

flags enum Access : byte {
    Read
    Write
}

void main() {
    print(Level.fromValue(5) ?? Level.Low)
    print(Level.fromValue(2) is null)
    print(Level.values())
    print(Level.Low.compare(Level.High) < 0)
    var access = Access.fromValue(3) ?? Access.none()
    print($"{access}: {access.has(Access.Write)} {access.isEmpty()} {Access.fromValue(4) is null}")
}
```

It prints:

```text
High
true
[Low, High]
true
Read | Write: true false true
```

## `T?`

| Signature | What it does |
|---|---|
| `T? take(ref this)` | Gives the value and leaves `null` in its place, of a variable or a field |

## Any value

| Signature | What it does |
|---|---|
| `T replace(ref this, T value)` | Puts `value` in the place, of a variable or a field, and gives the old one |

## A value of a type parameter

What a generic function calls by name on a value of one of its type parameters, each when the `where` of the
parameter asks for its interface; `decode` it calls on the type parameter itself, `T.decode(ref from)`, as there is
no value before it is read. A copy of the function calls what its type has: a fractional number is compared in its
total order, a distinct type as its base, and a type with `==` and no `equals` of its own (a `T?`, a tuple, a
collection) with `==`. A value of a type parameter asked for an interface of the program has the methods that
interface declares as well: the reference page of `interface` has them.

| Signature | What it does |
|---|---|
| `T clone(read this)` | With `IClonable` or `ICopyable`: a copy of the whole value, made as the copy of a field of its type is |
| `bool equals(read this, read T other)` | With `IEquatable`: what `==` is short for |
| `int compare(read this, read T other)` | With `IComparable`: what `<` is short for, negative when this one comes first, 0 when they are equal |
| `void encode<E>(read this, ref E to)` | With `IEncodable`: the value given to the encoder `to`, as its type writes itself |
| `Result<T, DecodeError> T.decode<D>(ref D from)` | With `IDecodable`: a value read from the decoder `from`, as its type reads itself |

## `bool`

What the methods of `bool` are short for, as on the other values of the language.

| Signature | What it does |
|---|---|
| `string toString(read this)` | `true` or `false`, as a new `string` |
| `bool equals(read this, bool other)` | What `==` is short for |

## `shared T`

A method of what a `shared T` points to is called through it as it is: `counter.fetchAdd(1)` of a `shared
atomic int` is the `atomic`'s. One more owner is written `share x`.

| Signature | What it does |
|---|---|
| `ref T makeUnique(ref this)` | For an `IClonable` value that is only read: the value itself when this is its only owner and nothing looks at it, otherwise a copy this owns alone from then on |

## `Result<T, E>`

A value or an error, as a function that can fail gives it.

| Variant | When |
|---|---|
| `Ok(T value)` | The value; `Ok()` alone in a `Result<void, E>` |
| `Error(E cause)` | What went wrong |

## `TemplateText`

The record of a `$"..."` given where a struct that names `IFromTemplate` is asked for: the compiler writes it in the
read-only data of the program, and the struct's `begin` is given it (see `interface`). One word, copied.

| Signature | What it does |
|---|---|
| `string text(read this)` | The template as written between its quotes, the braces and what is in them included: `order {order.id} placed` |
| `read string[] pieces(read this)` | The text before each value and after the last, as the program means it, its escapes read: one piece more than the values, an empty one where two values touch |
| `string file(read this)` | The file the template is written in |
| `int line(read this)` | The line it is written at, counted from 1 |

## `Place`

Where a value of such a template stands, given to the struct's `value` and `join` with the value.

| Signature | What it does |
|---|---|
| `int index(read this)` | Its number among the values of the template, from 0 |
| `string written(read this)` | The text the value was written by: `order.id`, `lines.length()` |
| `int width(read this)` | The width written after a comma, negative to fill on the right; 0 when none is written |
| `string letter(read this)` | The letter written after a colon, with its number: `F2`, `x`; empty when none is written |
| `TemplateText template(read this)` | The template the place is in |
| `string format<T>(read this, read T value)` | The text `$"..."` writes of `value` at this place, with its width and its letter; as `print` writes it when neither is written |

## `Template<R>`

A `$"..."` lent to a function: the parameter `Template<Line> text` takes one where the call writes it, and `R` is a
struct that names `IFromTemplate`. It is a parameter and nothing else, given on as it is to another `Template<R>`;
the function cannot keep it. Two words: where its values are, and a record the compiler writes for the `$"..."`.

| Signature | What it does |
|---|---|
| `void into(read this, ref R made)` | Makes the calls of the template on `made`: `text` for each piece, `value` or `join` for each value, then `end`; no `begin`. The values are read now, in order, each time it is called |
| `TemplateText template(read this)` | The record of the template, read without reading a value |

## `Func<A, async R>`

A value of a function that may wait, [`Func<..., async R>`](../../words/func.md), keeps the whole name of the function it holds:

| Signature | What it does |
|---|---|
| `string name(read this)` | The name of the function, its module from the root of the program in front, `orders.getOrder`; a function of the root folder by its own name, `getOrder`. A text of the program: nothing is allocated |

A name is one function's in a program, so two values are told apart by their names, a table of them kept by
it. A `Func` that does not wait is the address of its function and has no name; nor has a lent `read Func<...,
async R>`, which may hold a lambda.

```sg
async int getOrder(int id) {
    return id * 10
}

int countOrders(int id) {
    return 3
}

async void main() {
    var handlers = List<Func<int, async int>>()
    handlers.add(getOrder)
    handlers.add(countOrders)
    for handler in read handlers {
        print($"{handler.name()}: {await handler(4)}")
    }
}
```

```text
getOrder: 40
countOrders: 3
```

## Functions of the language

| Signature | What it does |
|---|---|
| `void print<T>(read T value) where T : IFormattable` | Writes whatever a `$"..."` takes to the standard output, with a line end |
| `void printError<T>(read T value) where T : IFormattable` | The same to the standard error |
| `void assert(bool condition)` | Stops the program, or fails the test, when the condition is false, with the condition as its message |
| `never panic(read string message)` | Stops the program with the message, for a case the code says cannot happen |
| `never notImplemented()` | Stops the program where a function is not written yet, naming it; `sg build --release` refuses a program that has one |
| `never exit(byte code)` | Ends the program with the code, 0 for success; a writer of the function still open there is a compile error |
| `bool same(shared T a, shared T b)` | Whether two owners point to one value; `==` compares what they hold |
| `void swap(ref T a, ref T b)` | Exchanges the values of two places of one type, with nothing copied |
