---
name: read
kind: keyword
summary: Lends a value to be looked at, not changed.
see: ref, shared, checked, List
learn: ../docs/learn/book/07-ownership.md#borrowing-read-and-ref
---

## Forms

| Form | What it is |
|---|---|
| `T f(read T name)` | a parameter that borrows |
| `f(value)` | a call lends what such a parameter takes, with no word |
| `T m(read this)` | a method that only looks |
| `read T[]` | a slice: items something else owns |
| `var b = read value` | a borrow kept in a variable |
| `read T f(read U from)` | a borrow given back |
| `f(read a ?? read b)` | where a value is chosen, which of them are only looked at |
| `f(ok ? 1 : 2)` | a choice of values that are copied: a copy of the one chosen is lent |

## What it means

Every value in SG has one owner, and giving a value to a function moves it there. A function that only needs
to look takes a `read` borrow instead: the caller keeps the value, and nothing can be changed through the
borrow.

The word is written where the borrow is declared: at a parameter, at what a function returns, at a field. A
value given there is lent as it is written, `greet(name)`, and `read` in front of it is an error, so a call is
written one way. What a call may do to your variable is in the parameter: `read` only looks, `ref` may change it
and is written at the call too, and a parameter with neither takes the value.

What only looks at a value where it is written needs no word either, and takes none: the two sides of an
operator (`name == other`), the value `is` tests, a value shown in `$"..."`, an index, a condition, the value a
method is called on, and the key of a `HashMap` (`ages[name]`).

The word stays in front of a value where nothing declares the borrow. A variable that holds a borrow is made
with it, `var b = read value`, and a loop or a `match` that only looks says so, `for x in read xs`, `match read
x`. Where a value is chosen from several (`a ?? b`, `c ? a : b`, `match`), the word says which of them are only
looked at: `greet(read nick ?? read name)`. A choice of values that are copied, numbers among them, takes no
word: the value chosen is copied, and the copy is lent, `show(ok ? 1 : 2)`, `show(count ?? 0)`.

A borrow given to a call lasts for the call. A borrow kept in a variable lasts until the last use of that
variable. While it lasts, what it borrows from cannot be changed or moved: the compiler refuses a program that
tries. A plain borrow costs nothing while the program runs.

## Examples

### Look at a value

```sg
void greet(read string name) {
    print($"Hello, {name}")
}

void main() {
    var name = "Pasha".clone()
    greet(name)
    print(name)
}
```

```text
Hello, Pasha
Pasha
```

`main` still owns the text after the call, so it can print it.

### A method that only looks

```sg
struct Counter {
    int count

    int value(read this) {
        return this.count
    }

    void add(ref this, int amount) {
        this.count += amount
    }
}

void main() {
    var hits = Counter { count = 1 }
    hits.add(2)
    print(hits.value())
}
```

```text
3
```

`read this` says the method changes nothing; `ref this` says it does.

### A slice: a list, an array, or a part of one

```sg
int sum(read int[] numbers) {
    var total = 0
    for n in numbers {
        total += n
    }
    return total
}

void main() {
    var scores = List<int> { 3, 5, 8, 13 }
    print(sum(scores))
    print(sum(scores[1..3]))
}
```

```text
29
13
```

`read T[]` looks at items that something else owns. `sum(scores)` lends the whole list, and `scores[1..3]` lends
the items at 1 and 2.

### A borrow kept in a variable

```sg
void main() {
    var words = List<string> { "owner".clone(), "borrow".clone() }
    var first = read words[0]
    print(first)
    words.add("later".clone())
    print(words.length())
}
```

```text
owner
3
```

The borrow ends at the last use of `first`, not at the end of the block, so the list may grow after it.

### A borrow given back

```sg
read string longest(read List<string> words) {
    nint at = 0
    for i in 0..words.length() {
        if words[i].length() > words[at].length() {
            at = i
        }
    }
    return words[at]
}

void main() {
    var words = List<string> { "owner".clone(), "borrow".clone() }
    var best = longest(words)
    print(best)
}
```

```text
borrow
```

A function may return a borrow of what it was lent: `return words[at]` lends the item, as the type the function
returns says. `best` then borrows from `words`, as if `main` had taken it itself.

### One of two values

```sg
void greet(read string name) {
    print($"Hello, {name}")
}

void main() {
    var name = "Pasha".clone()
    string? nick = null
    greet(read nick ?? read name)
    print(name)
}
```

```text
Hello, Pasha
Pasha
```

`??` takes what a `string?` holds. With `read` in front of each side it only looks, and `main` keeps both.

## What the compiler refuses

### `read` written at a call

```sg error
void greet(read string name) {
    print($"Hello, {name}")
}

void main() {
    var name = "Pasha".clone()
    greet(read name)
}
```

```text
error: an argument given to a `read string` parameter is lent, so `read` is not written in front of it
  --> example.sg:7:11
 7 |     greet(read name)
   |           ^^^^^^^^^
  hint: `name`
```

The parameter says that it only looks, so the call does not say it again. An editor takes the word out with
one click.

### `read` in front of a value that is only looked at

```sg error
void main() {
    var name = "Pasha".clone()
    var other = "Pasha".clone()
    if read name == read other {
        print("the same")
    }
}
```

```text
error: `==` only looks at its sides, so `read` is not written in front of it
  --> example.sg:4:8
 4 |     if read name == read other {
   |        ^^^^^^^^^
  hint: `name`
```

An operator never takes its sides, so the word has nothing to say there: `name == other`. It is the same error
in front of the value `is` tests, a value shown in `$"..."`, an index, a condition, the value a method is called
on and the key of a `HashMap`.

### Changing a value through the borrow

```sg error
void greet(read string name) {
    name.write("!")
}

void main() {
    var name = "Pasha".clone()
    greet(name)
}
```

```text
error: `write` changes the text, but it is reached through a `read` borrow
  --> example.sg:2:5
 2 |     name.write("!")
   |     ^^^^
  hint: take the text as `ref string` instead of `read string`
```

### Changing what a borrow still in use came from

```sg error
void main() {
    var words = List<string> { "owner".clone(), "borrow".clone() }
    var first = read words[0]
    words.clear()
    print(first)
}
```

```text
error: `words` cannot be changed here: `first` borrows from it and is used again later
  --> example.sg:4:5
 4 |     words.clear()
   |     ^^^^^
  `first` borrowed it here:
  --> example.sg:3:17
 3 |     var first = read words[0]
   |                 ^^^^^^^^^^^^^
  hint: finish with `first` before this line: a borrow ends at its last use
```

`clear` would free the text that `first` points to.

### A borrow that outlives its value

```sg error
void main() {
    var name = "nobody".clone()
    var shown = read name
    if name.length() > 3 {
        var guest = "Pasha".clone()
        shown = read guest
    }
    print(shown)
}
```

```text
error: `shown` borrows from `guest` here, but `guest` is gone at the end of its block and `shown` is used after that
  --> example.sg:6:17
 6 |         shown = read guest
   |                 ^^^^^^^^^^
  hint: declare `guest` where `shown` is declared, so that it lives as long
```
