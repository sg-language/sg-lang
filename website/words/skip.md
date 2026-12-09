---
name: skip
kind: keyword
summary: Leaves a field out of what the compiler writes from the fields: no format writes or reads it, and its text leaves it out.
see: as, struct, readonly, interface, print
learn: ../docs/library/encoding.md#words-on-a-field
---

## Forms

| Form | What it is |
|---|---|
| `skip T field = value` | a field no format writes or reads; read, it takes `value` |
| `skip T field` | the same, taking the zero value of its type |
| `public readonly skip T field` | with the other words of a field, in this order |

## What it means

`skip` in front of a field of a struct leaves the field out of the members the compiler writes from the fields.
In a struct that names `IEncodable`, the `encode` the compiler writes does not write it; in one that names
`IDecodable`, the `decode` it writes does not read it, and the value read has the field's default, written or the
zero value of its type, as a literal that leaves the field out has. In one that names `IFormattable`, the text the
compiler makes leaves it out, so `print` and `$"..."` do not show it. It is for what must never leave the program
through a format or a line of the log, the hash of a password or a token, and for what the value keeps for itself, a
cache or a counter.

A field with `skip` is still a field: a literal gives it a value, it is read and written as any other, and `==` and
a copy see it. Its type need not be one a format takes, since no format sees it: an `atomic` counter or a list of
values of another type may be `skip`.

The words of a field come in one order, `public readonly skip align(16) Type name as "name" : 4 = value`, each only
when it is needed. `skip` is a word only in front of a field; anywhere else it is a name, so a variable or a method
may be named `skip`. A field with `skip` needs a default written when its type has no zero value, a union for one.
A `skip` that nothing reads is an error: on a struct that names none of `IEncodable`, `IDecodable` and
`IFormattable`, or writes the members it would be read by itself. A variant of a union is built with every value it
carries, so what a variant carries is never `skip`.

## Examples

### A hash left out of the text

```sg
struct User : IFormattable {
    string name
    skip string passwordHash = ""
}

void main() {
    var user = User { name = "ada", passwordHash = "5e884898" }
    print(user)
    print($"{user.name}: a hash of {user.passwordHash.length()} characters")
}
```

```text
User { name = "ada" }
ada: a hash of 8 characters
```

`print(user)` writes the text the compiler makes for `User`, which leaves `passwordHash` out. The field is there
all the same, and read by name.

### A counter that no format takes

```sg
struct Page : IEncodable, IFormattable {
    string path
    skip atomic long views
}

void main() {
    var page = Page { path = "/home" }
    _ = page.views.fetchAdd(1)
    _ = page.views.fetchAdd(1)
    print(page)
    print(page.views.load())
}
```

```text
Page { path = "/home" }
2
```

An `atomic long` is neither written into a format nor written as text, so without `skip` `Page` could not be
`IEncodable` or `IFormattable`. The literal leaves `views` out, and it starts at its zero. A struct written into a
format and read back, with a field `skip`, is on the page of [`std.encoding`](../docs/library/encoding.md#words-on-a-field).

## What the compiler refuses

### A field with no value to take

```sg error
union Shape : IFormattable {
    Circle(double radius)
    Dot
}

struct Drawing : IEncodable {
    string name
    skip Shape last
}

void main() {
}
```

```text
error: `last` is `skip`, so it takes its default where a value is read, and it has none
  `Shape`, a union, has no zero value
  --> example.sg:8:5
 8 |     skip Shape last
   |     ^^^^
  hint: give it one: `skip Shape last = ...`
```

### A `skip` that nothing reads

```sg error
struct User {
    string name
    skip string hash = ""
}

void main() {
}
```

```text
error: nothing reads the `skip` of `hash`: `User` is none of `IEncodable`, `IDecodable` and `IFormattable`
  `skip` leaves a field out of the `encode` and the `decode` the compiler writes, and of the text it makes for `IFormattable`
  --> example.sg:3:5
 3 |     skip string hash = ""
   |     ^^^^
```

### The words out of their order

```sg error
struct User : IEncodable {
    string name
    skip readonly string hash = ""
}

void main() {
}
```

```text
error: `readonly` is written before `skip`
  a field is written `public readonly skip align(16) Type name as "name" : 4 = value`, each but the type and the name when it is needed
  --> example.sg:3:10
 3 |     skip readonly string hash = ""
   |          ^^^^^^^^
```

### What a variant carries

```sg error
union Shape : IEncodable {
    Circle(skip double radius)
    Dot
}

void main() {
}
```

```text
error: `skip` is written on a field of a struct, not on what a variant carries
  a variant is built with every value it carries, so a format writes and reads them all
  --> example.sg:2:12
 2 |     Circle(skip double radius)
   |            ^^^^
```
