---
name: List
title: List<T>
kind: library-type
summary: A list of items that grows, kept in one block of memory.
see: read, ref, x => ...
learn: ../docs/learn/book/08-collections.md
library: ../docs/library/collections.md#listt
---

## Forms

| Form | What it is |
|---|---|
| `List<T>()` | an empty list |
| `List<T> { a, b }` | a list with these items |
| `xs.add(item)` | adds the item at the end |
| `xs[i]`, `xs[^1]` | the item at `i`, the last item |
| `xs.length()`, `xs.isEmpty()` | the number of items, and whether there are none |
| `xs.first()`, `xs.last()` | the first and the last item, or `null` when there is none |
| `xs.insert(i, item)`, `xs.removeAt(i)` | puts an item in at a place, takes the one at a place out |
| `xs.min()`, `xs.max()`, `xs.sum()` | the least and the greatest item, and the items added up |
| `for x in xs` | each item in turn |
| `read T[]`, `ref T[]` | a function that takes any list or array |
| `List<read T>` | a list of borrows, which copies nothing |
| `xs.sort()`, `xs.sortBy((a, b) => ...)` | puts the items in order: their own, or that of a function, a lambda or one you name |
| `xs.any(x => ...)`, `xs.all(...)`, `xs.count(...)` | asks the items: whether one says yes, whether all do, how many |
| `xs.find(x => ...)`, `xs.findIndex(...)` | the first item that says yes, or where it is; `null` when none does |
| `xs.filter(x => ...)`, `xs.removeAll(x => ...)` | a new list of copies of the items that say yes; those items taken out, where they are |
| `xs.map(x => ...)` | a new list of what the lambda makes of each item |
| `xs.sortByKey(x => ...)` | puts the items in the order of a key the lambda gives for each |
| `xs.minByKey(x => ...)`, `xs.maxByKey(...)` | the item of the least or the greatest key |

## What it means

A `List<T>` owns its items, one after another in one block of memory, and takes a bigger block when it grows.
When the list ends, its items end with it. Reading outside the list stops the program with a panic, never reads
another value's memory.

Every method is in [Collections](../docs/library/collections.md#listt). A function that only needs the items
takes `read T[]` or `ref T[]`, and then works for an array and for a part of a list as well.

## Examples

### Make one and add to it

```sg
void main() {
    var names = List<string>()
    names.add("Ada")
    names.add("Grace")
    print(names)
    print(names.length())
}
```

```text
["Ada", "Grace"]
2
```

### Read and write items

```sg
void main() {
    var xs = List<int> { 5, 3, 8 }
    print(xs[0])
    print(xs[^1])
    xs[1] += 10
    print(xs)
    print(xs.get(9) ?? -1)
}
```

```text
5
8
[5, 13, 8]
-1
```

`xs[^1]` counts from the end. `get` gives `null` outside the list instead of a panic, and `??` gives a value for
that case.

### Give it to a function that only reads

```sg
int total(read int[] values) {
    var sum = 0
    for v in values {
        sum += v
    }
    return sum
}

void main() {
    var xs = List<int> { 5, 3, 8, 1 }
    print(total(xs))
    print(total(xs[1..3]))
}
```

```text
17
11
```

### Sort and search

```sg
void main() {
    var xs = List<int> { 5, 3, 8, 1 }
    xs.sort()
    print(xs)
    print(xs.binarySearch(8) ?? -1)
    print(xs.contains(4))
    print(xs.removeLast() ?? -1)
    print(xs)
}
```

```text
[1, 3, 5, 8]
3
false
8
[1, 3, 5]
```

### Sort in an order of your own

```sg
int byLength(read string a, read string b) {
    return a.length().compare(b.length())
}

void main() {
    var words = List<string> { "pear", "fig", "banana" }
    words.sortBy(byLength)
    print(words)
    var xs = List<int> { 5, 3, 8, 1 }
    xs.sortBy((a, b) => b.compare(a))
    print(xs)
}
```

```text
["fig", "pear", "banana"]
[8, 5, 3, 1]
```

The function gives below zero when its first item comes first: a function of the program by its name, or a
[lambda](lambda.md) written in the call. An item that is copied, like an `int`, is given as it is; any other is
lent, `read string`.

### Ask the items with a lambda

```sg
void main() {
    var xs = List<int> { 3, 8, 12, 5 }
    var limit = 4
    print(xs.any(x => x > limit))
    print(xs.all(x => x > limit))
    print(xs.count(x => x > limit))
    print(xs.find(x => x > limit) ?? -1)
    print(xs.findIndex(x => x > 10) ?? -1)
    var big = xs.filter(x => x > limit)
    print(big.map(x => x * 10))
    big.sortByKey(x => x % 5)
    xs.removeAll(x => x > limit)
    print($"{big} {xs}")
}
```

```text
true
false
3
8
2
[80, 120, 50]
[5, 12, 8] [3]
```

Each lambda reads `limit`, and runs while the call does. `filter` makes a new list of copies; `map` a new list
of what the lambda returns, here a `List<int>`; `sortByKey` sorts by the key the lambda gives, and keeps the
order of items with equal keys; `removeAll` takes the items out of `xs` itself and keeps its memory. Compiled,
each call is the loop written by hand: the lambda's body is put in its place.

### A list of borrows

```sg
struct Order {
    string customer
    long amount
}

void main() {
    var orders = List<Order> {
        Order { customer = "ada", amount = 1200 },
        Order { customer = "grace", amount = 300 },
        Order { customer = "ada", amount = 80 }
    }
    var large = List<read Order>()
    for o in read orders {
        if o.amount >= 100 {
            large.add(o)
        }
    }
    print($"{large.length()} {large[0].customer} {large[1].amount}")
}
```

```text
2 ada 300
```

`large` points at orders that `orders` owns and copies none of them. While `large` is used, `orders` cannot be
changed: that would leave `large` pointing at memory that moved.

## What stops the program

### An index outside the list

```sg panic
void main() {
    var xs = List<int> { 5, 3, 8 }
    print(xs[3])
}
```

```text
panic: index 3 is out of range: the length is 3
```

## What the compiler refuses

### A list whose items went into another

```sg error
void main() {
    var names = List<string> { "Ada" }
    var more = List<string>()
    more.addAll(names)
    print(names.length())
}
```

```text
error: `names` was moved and can no longer be used
  --> example.sg:5:11
 5 |     print(names.length())
   |           ^^^^^
  it was moved here:
  --> example.sg:4:17
 4 |     more.addAll(names)
   |                 ^^^^^
  hint: to keep `names`, give `addAll` a copy of it: `names.clone()`
```

`addAll` puts each item in as `add` does. A number is copied, and the list it comes from stays as it was. A text
owns its memory, so it moves, and `names` is used up; a copy of it is asked for with `.clone()`, where you can see it.
