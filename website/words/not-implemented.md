---
name: notImplemented
kind: keyword
summary: notImplemented(): the body of a function that is not written yet; reached, it stops the program, and a release build refuses it.
see: panic, interface, assert, sg build, sg lsp
learn: ../docs/learn/book/05-structs-and-enums.md#interfaces-of-your-own
---

## Forms

| Form | What it is |
|---|---|
| `notImplemented()` | the body of a function or a method that is not written yet |
| `_ => notImplemented()`, `c ? a : notImplemented()` | a case that is not written yet; it gives no value, so it stands for any |

## What it means

`notImplemented()` stands where code is still to be written. A function whose body is `notImplemented()`
is checked like any other: it has its signature, it is called, a type has its interface by it. The program
runs, is tested and is built for debugging with it.

When the program gets to a `notImplemented()`, it stops as it stops at a [`panic`](panic.md): what was printed
goes out, the message goes to the standard error with the file, the line and the column, and the exit code is
1. The message says which function is not written:

| Where it stands | What it says |
|---|---|
| a function | `not implemented: price` |
| a method | `not implemented: Circle.grow` |
| a method written for an interface of the program | `not implemented: Circle.area of IShape` |
| a method of a generic struct, a generic function | `not implemented: Stack<int>.top`, `not implemented: first<int>`: the types it ran with |

It takes nothing: a text of your own goes to `panic`.

A build for release does not take it. `sg build --release` refuses a program that has a `notImplemented()`
anywhere, in a function nothing calls too, and its error names each one with its file and its line. So a
function can be left unwritten while the program is worked on, and none is left unwritten in what is released.
`sg emit-c --release` refuses it the same way.

An editor shows each `notImplemented()` as a warning. For a type that names an interface and lacks methods of
it, the editor offers one action, "implement `IShape`", which writes every missing method with its signature
and the body `notImplemented()` (see [`sg lsp`](sg-lsp.md)).

`notImplemented()` gives no value, so it may stand where a value of any type is needed, and a line after it is
a compile error, since it never runs. It is a function of the language: a function, a static or a const of the
program cannot be named `notImplemented`.

## Examples

### A type written one method at a time

```sg
interface IShape {
    double area(read this)
    void grow(ref this, double by)
    read string name(read this)
}

struct Circle : IShape {
    double radius

    double area(read this) {
        return 3.0 * this.radius * this.radius
    }

    void grow(ref this, double by) {
        notImplemented()
    }

    read string name(read this) {
        notImplemented()
    }
}

void main() {
    var circle = Circle { radius = 2.0 }
    print(circle.area())
}
```

```text
12
```

`Circle` has `IShape`: its three methods are there, two of them still to be written. The program uses the one
that is written, and runs.

### Reaching what is not written

```sg panic
interface IShape {
    double area(read this)
    read string name(read this)
}

struct Circle : IShape {
    double radius

    double area(read this) {
        return 3.0 * this.radius * this.radius
    }

    read string name(read this) {
        notImplemented()
    }
}

void describe(read IShape shape) {
    print(shape.area())
    print(shape.name())
}

void main() {
    describe(read Circle { radius = 2.0 })
}
```

```text
12
panic: not implemented: Circle.name of IShape
  --> example.sg:14:9
 14 |         notImplemented()
    |         ^^^^^^^^^^^^^^^^
```

### A case that is not written yet

```sg panic
int price(string code) {
    return match code {
        "tea" => 4
        "coffee" => 6
        _ => notImplemented()
    }
}

void main() {
    print(price("tea"))
    print(price("cocoa"))
}
```

```text
4
panic: not implemented: price
  --> example.sg:5:14
 5 |         _ => notImplemented()
   |              ^^^^^^^^^^^^^^^^
```

### A release build

```sg file title="shop/main.sg"
int price(string code) {
    return match code {
        "tea" => 4
        _ => notImplemented()
    }
}

int stock(string code) {
    notImplemented()
}

void main() {
    print(price("tea"))
}
```

```text
$ cd shop
$ sg main.sg
4
$ sg build main.sg
$ ./main
4
$ sg build main.sg --release
error: a build for release takes no `notImplemented()`, and the program has 2
  main.sg:4: price
  main.sg:9: stock
  --> main.sg:4:14
 4 |         _ => notImplemented()
   |              ^^^^^^^^^^^^^^^^
  hint: write what is not written, or build without `--release` until it is
```

`stock` is called by nothing, and is named all the same: the release build is refused until both are written.

## What the compiler refuses

### An argument

```sg error
int price(string code) {
    notImplemented("prices come later")
}

void main() {
    print(price("tea"))
}
```

```text
error: `notImplemented` takes 0 arguments, 1 given
  `notImplemented()` says which function is not written by itself
  --> example.sg:2:5
 2 |     notImplemented("prices come later")
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  hint: a text of your own goes to `panic`: `panic("...")`
```

### A line after it

```sg error
int price(string code) {
    notImplemented()
    return 4
}

void main() {
    print(price("tea"))
}
```

```text
error: this line is never run: the `notImplemented` before it stops the program
  --> example.sg:3:5
 3 |     return 4
   |     ^^^^^^^^
  hint: take it away, with the lines after it in the block
```

### A function of that name

```sg error
void notImplemented() {
    print("later")
}

void main() {
    notImplemented()
}
```

```text
error: `notImplemented` is a built-in function and cannot be redefined
  --> example.sg:1:6
 1 | void notImplemented() {
   |      ^^^^^^^^^^^^^^
```
