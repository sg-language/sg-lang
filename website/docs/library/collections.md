---
title: Collections
description: Arrays, slices, List, HashMap, HashSet and Items, with all their methods.
sidebar_position: 3
---

# Collections

Six kinds of collection are built into the language. An array `T[N]` has a fixed number of items, kept where
the value is. A slice, `read T[]` or `ref T[]`, looks at items that something else owns. A `List<T>` grows on
the heap. A `HashMap<K, V>` keeps a value under each key, and a `HashSet<T>` keeps each item once. An
[`Items`](#items) keeps values of any types, each under a key.

Places and lengths are `nint`. An index outside the items panics with the index and the length
(`index 3 is out of range: the length is 1`), and an index that is known when the program is compiled is a
compile error instead. `get` gives `null` where an index would panic.

In the signatures, `read T` is how a method that only looks takes an item or a key: a text as a `read
string`, a number or a `bool` by value. `read T?` is what such a method gives: an `int?` for numbers, a
`read string?` for text. An item that can be `null` already is given as it is, by `get`, `first`, `last`, `find`,
`removeLast` and a map's `get` and `remove`: an `int?` item as an `int?`, a raw pointer as itself. `null` is then an item that
is `null` or no item, and `contains` or `length()` tells them apart.

A collection is `IEquatable` when its items are (`==`), and printed when its items can be: `[1, 2, 3]`,
`{"ada": 36}`, `{1, 2}`. A `HashMap` and a `HashSet` promise no order: go over a map's keys in order by
putting them in a list and sorting it.

## Owning and borrowing

A collection owns its items. `for x in xs` hands the collection over and `x` owns each item; `for x in read
xs` and `for x in ref xs` lend them. A collection given to a `read` parameter is lent as it is written, and one
given to a `ref` parameter says `ref`; through `read` nothing changes:

```sg error
void grow(read List<int> xs) {
    xs.add(1)
}

void main() {
    var xs = List<int>()
    grow(xs)
}
```

```text
error: `add` changes the list, but it is reached through a `read` borrow
  --> example.sg:2:5
 2 |     xs.add(1)
   |     ^^
  hint: take the value as `ref` instead of `read`
```

An item reached by its index is lent, not moved out: `names[0]` on a `List<string>` is a `read string`, and
`.clone()` makes a copy that owns its text. While that borrow is used, the list cannot change:

```sg error
void main() {
    var names = List<string> { "ada", "grace" }
    var first = names[0]
    names.clear()
    print(first)
}
```

```text
error: `names` cannot be changed here: `first` borrows from it and is used again later
  --> example.sg:4:5
 4 |     names.clear()
   |     ^^^^^
  `first` borrowed it here:
  --> example.sg:3:17
 3 |     var first = names[0]
   |                 ^^^^^^^^
  hint: finish with `first` before this line: a borrow ends at its last use
```

For the same reason a collection that a `for` goes over by borrowing cannot be changed inside the loop.

## `List<T>`

| Signature | What it does |
|---|---|
| `List<T>()`, `List<T> { a, b }` | An empty list, or one with these items |
| `List<T> List<T>.repeat(T item, nint count)` | `count` copies of an `ICopyable` item, in one block: `List<byte>.repeat(0, 65536)` is a buffer of a size known when the program runs. Zeros come from fresh zeroed memory, nothing written; fewer than 0 items is a panic |
| `List<T> List<T>.withCapacity(nint count)` | An empty list with room for `count` items, taken at once, so that adding that many never moves it; fewer than 0 is a panic |
| `void add(ref this, T item)` | Adds the item at the end |
| `void addAll(ref this, read T[] items) where T : ICopyable` | Of `ICopyable` items: copies those of a list, an array or a part of one to the end, and what is given keeps them |
| `void addAll(ref this, List<T> items)`, `void addAll(ref this, T[N] items)` | Of any other items: moves them to the end, as `add` moves one, so the list or the array given is used up; `items.clone()` gives a copy |
| `nint length(read this)` | The number of items |
| `List<T> clone(read this)` | A copy that owns its items: each one cloned, for items that can be |
| `xs[i]`, `xs[i] = v`, `xs[i] += 1`, `ref xs[i]` | Reads, writes or lends one item; a panic outside the list |
| `xs[^n]` | The item `n` from the end: `xs[^1]` is the last, `xs[^n]` is `xs[xs.length() - n]`; read, written and lent as `xs[i]` is |
| `read T? get(read this, nint i)` | The item, or `null` outside the list |
| `read T? first(read this)`, `read T? last(read this)` | The first or the last item, lent as `get` lends it, or `null` when the list is empty |
| `bool isEmpty(read this)` | Whether the list has no items: `length() == 0` |
| `void insert(ref this, nint i, T item)` | Puts the item in at place `i`, and those from `i` on one place further; `i` is from 0 to the length, which puts it last, and any other place is a panic |
| `T removeAt(ref this, nint i)` | Takes the item at `i` out and gives it, and those after it come one place nearer; a place outside the list is a panic |
| `T? removeLast(ref this)` | Takes the last item out, or gives `null` when the list is empty |
| `void clear(ref this)` | Removes every item, and keeps the memory |
| `void reverse(ref this)` | Puts the items in the other order |
| `nint? indexOf(read this, read T item)`, `bool contains(read this, read T item)` | Where the first equal item is; for `IEquatable` items |
| `nint? indexOf(read this, read byte[] run)` | Of bytes: where the run of bytes first lies, as `indexOf` of a text finds a text: `data.indexOf("\r\n".asBytes())` |
| `void sort(ref this)` | Puts `IComparable` items in order (numbers and text are) |
| `void copyFrom(ref this, read T[] items)` | Copies `ICopyable` items over as many; a panic if the lengths differ. The two may look at one place, as `memmove` |
| `nint? binarySearch(read this, read T item)` | On items in order: the place of the first equal one, or `null`, found by halving |
| `nint lowerBound(read this, read T item)`, `nint upperBound(read this, read T item)` | On items in order: the first place whose item is not less than `item`, or is greater than it |
| `read T? min(read this)`, `read T? max(read this)` | The least or the greatest of `IComparable` items, lent as `get` lends one, or `null` when the list is empty; of equal items the first. Fractional numbers as `a.min(b)` has them: a `NaN` among them is the answer, and `-0` is less than `0` |
| `T sum(read this)` | The items added up, in their order, in the type of an item; `0` for an empty list. On the integer types, `float` and `double`; an integer overflows as `+` does |
| `void sortBy(ref this, read Func<read T, read T, int> f)` | Puts any items in the order of a function, a lambda or a named one: `f(a, b)` is below zero when `a` comes first, zero when the two are equal, above zero when `b` does. Equal items keep their order. An `ICopyable` item is given as it is: `Func<int, int, int>` for a `List<int>` |
| `bool any(read this, read Func<read T, bool> f)`, `bool all(...)` | Whether `f` says yes to some item, or to every one; it stops at the first item that answers. An empty list has none, and all of its items say yes |
| `nint count(read this, read Func<read T, bool> f)` | How many items `f` says yes to; `length()` counts them all |
| `T? find(read this, read Func<read T, bool> f)` | The first item `f` says yes to, or `null`: a copy of an `ICopyable` item, a look at any other (`read T?`), which borrows from the list |
| `nint? findIndex(read this, read Func<read T, bool> f)` | Where the first item `f` says yes to is, or `null` |
| `List<T> filter(read this, read Func<read T, bool> f)` | A new list of copies of the items `f` says yes to, each cloned as `clone` would: for items that can be |
| `void removeAll(ref this, read Func<read T, bool> f)` | Takes out the items `f` says yes to, where they are: those that stay keep their order and the list keeps its memory |
| `List<U> map(read this, read Func<read T, U> f)` | A new list, as long as this one, of what `f` makes of each item, in their order. `U` is the type `f` returns, found from a lambda's body: `people.map(p => p.age)` is a `List<int>`. It is a value the list keeps, so a text taken from an item is copied where the lambda says so: `p => p.name.clone()` |
| `void sortByKey(ref this, read Func<read T, K> key)` | Puts the items in the order of the key `key` gives for each, compared as `sort` compares items: numbers, `char`, `string` and `IComparable` types. Equal keys keep their order. The key is computed each time two items are compared, so it costs nothing to keep; a lambda may give a part of the item lent, `p => read p.name`, which compares the text where it is, with no copy. A key that is costly to make is better made once, into a list of pairs, or compared in `sortBy` |
| `read T? minByKey(read this, read Func<read T, K> key)`, `read T? maxByKey(...)` | The item of the least or the greatest key, or `null` when the list is empty; of equal keys the first. The key is made once for each item and compared as `sortByKey` compares keys: `people.maxByKey(p => p.age)` |
| `nint? binarySearchBy(read this, K key, Func<read T, K, int> f)` | On items in the order of `f`: the place of the first one for which `f(item, key)` is zero, or `null`. The key may be of any type, copied or `read`; a lambda takes the key as the type of the key given: `people.binarySearchBy(36, (p, age) => p.age.compare(age))` |
| `nint lowerBoundBy(read this, K key, Func<read T, K, int> f)`, `nint upperBoundBy(...)` | The first place where `f(item, key)` is not below zero, or is above it |

`upperBound(b) - lowerBound(a)` counts the items from `a` up to `b`.

The function `any`, `all`, `count`, `find`, `findIndex`, `filter`, `removeAll`, `map`, `sortBy`, `sortByKey`,
`minByKey`, `maxByKey` and the searches by a function take is [lent to the call](../../words/lambda.md): a lambda written there, a
function of the program named there, or a `read Func` parameter given on. Each item is given to it as `sortBy`
gives one, an `ICopyable` item as it is, any other as `read T`.

```sg
void main() {
    var xs = List<int> { 5, 3, 8 }
    xs.add(1)
    print($"{xs} {xs.length()} {xs[0]}")
    xs[1] += 10
    print(xs.get(9) ?? -1)
    print(xs.removeLast() ?? -1)
    xs.insert(0, 7)
    print($"{xs.removeAt(1)} {xs.first() ?? -1} {xs.last() ?? -1} {xs.isEmpty()}")
    xs.sort()
    print(xs)
    xs.addAll(List<int> { 2, 2 })
    xs.sort()
    print(xs)
    print($"{xs.indexOf(13) ?? -1} {xs.contains(4)} {xs.binarySearch(8) ?? -1}")
    print($"{xs.lowerBound(2)} {xs.upperBound(2)}")
    print($"{xs.min() ?? -1} {xs.max() ?? -1} {xs.sum()}")
    var bytes = List<byte>()
    bytes.addAll("hi".asBytes())
    print(bytes)
    var buffer = List<byte>.repeat(0, 4)
    buffer[1] = 9
    var names = List<string>.withCapacity(2)
    names.add("ada")
    print($"{buffer} {names}")
}
```

It prints:

```text
[5, 3, 8, 1] 4 5
-1
1
5 7 8 false
[7, 8, 13]
[2, 2, 7, 8, 13]
4 false 3
0 2
2 13 32
[104, 105]
[0, 9, 0, 0] ["ada"]
```

`addAll` puts each item in as `add` does. Numbers are copied, so the list they come from stays as it was. A
`string` is not copied silently, so it moves, and the list it was in is used up:

```sg
void main() {
    var names = List<string> { "ada" }
    names.addAll(List<string> { "grace", "alan" })
    names.addAll(string[2] { "edsger", "barbara" })
    var more = List<string> { "tony" }
    names.addAll(more.clone())
    print(more)
    names.addAll(more)
    print(names)
}
```

It prints:

```text
["tony"]
["ada", "grace", "alan", "edsger", "barbara", "tony", "tony"]
```

After the last `addAll` the program can no longer use `more`. What is only lent keeps its items: of a `read
List<string>` a copy goes in, `names.addAll(more.clone())`, and of a part of a list each item is cloned,
`for item in more[1..] { names.add(item.clone()) }`.

### Asking the items

```sg
void main() {
    var xs = List<int> { 5, 3, 8, 1 }
    print(xs.any(x => x > 7))
    print(xs.count(x => x % 2 == 1))
    var odd = xs.filter(x => x % 2 == 1)
    xs.removeAll(x => x < 4)
    print($"{odd} {xs}")
    var words = List<string> { "pear", "fig", "banana" }
    var long = words.find(w => w.length() > 4)
    print(long ?? "none")
    print(words.findIndex(w => w == "fig") ?? -1)
}
```

It prints:

```text
true
3
[5, 3, 1] [5, 8]
banana
1
```

Compiled, each of these calls is the loop written by hand: the lambda's body is put in its place, and what it
reaches it reaches through addresses on the stack, with nothing taken from the heap. `filter` takes memory for
the new list, and copies each item it keeps: a text is cloned, as `clone` would. `removeAll` takes the items out
where they are, frees what they own, and keeps the memory of the list; it gives nothing, and `count` beforehand
says how many it will take. `find` gives a copy of a number and a look at a text, `read string?`, which borrows
from the list like `get`.

### A new list of each item, and an order by a key

`map` makes a new list of what a function makes of each item, and `sortByKey` puts the items in the order of a
key the function gives. The type of the new list's items and of the key is what the lambda returns, found from
its body.

```sg
struct Person {
    string name
    int age
}

void main() {
    var people = List<Person> {
        Person { name = "Grace", age = 45 },
        Person { name = "Ada", age = 36 },
        Person { name = "Edsger", age = 45 },
        Person { name = "Linus", age = 21 },
    }
    var ages = people.map(p => p.age)
    var names = people.map(p => p.name.clone())
    print($"{ages} {names}")
    people.sortByKey(p => p.age)
    print(people.map(p => $"{p.name} {p.age}".toString()))
    people.sortByKey(p => read p.name)
    print(people.map(p => p.name.length()))
    var oldest = people.maxByKey(p => p.age)
    if oldest is not null {
        print(oldest.name)
    }
    print(people.binarySearchBy("Ada", (p, name) => p.name.compare(name)) ?? -1)
}
```

It prints:

```text
[45, 36, 45, 21] ["Grace", "Ada", "Edsger", "Linus"]
["Linus 21", "Ada 36", "Grace 45", "Edsger 45"]
[3, 6, 5, 5]
Edsger
0
```

`map` takes memory for the new list once, as long as the list it is called on, and keeps what the lambda
returns: a text of an item is copied where the lambda says `.clone()`, and `p => read p.name` is refused there,
as the list would hold a borrow. `sortByKey` computes the key each time two items are compared and takes no
memory for keys: `p => read p.name` lends the text of the item, compared where it is. A key that costs
something to make, `p => p.name.toLower()`, is made twice for each comparison; made once into a list of its
own, or compared in `sortBy`, it costs less. Grace and Edsger keep the order they had, as with `sortBy`. A search
given a lambda takes the key as the type of the key given.

### An order of your own

`sort` takes the order of the items' own `compare`. Any other order is a function: a lambda written in the call,
`people.sortBy((a, b) => a.age.compare(b.age))`, or a function of the program given by its name, so that one type
can have as many orders as it has functions.

```sg
struct Person {
    string name
    int age
}

// Younger first.
int byAge(read Person a, read Person b) {
    return a.age.compare(b.age)
}

// Longer names first.
int longerName(read Person a, read Person b) {
    return b.name.length().compare(a.name.length())
}

// An item against an age, in the order of `byAge`.
int ageVs(read Person p, int age) {
    return p.age.compare(age)
}

void main() {
    var people = List<Person> {
        Person { name = "Grace", age = 45 },
        Person { name = "Ada", age = 36 },
        Person { name = "Edsger", age = 45 },
        Person { name = "Linus", age = 21 },
    }
    people.sortBy(byAge)
    for p in read people {
        print($"{p.name} {p.age}")
    }
    print(people.binarySearchBy(45, ageVs) ?? -1)
    print(people.upperBoundBy(36, ageVs) - people.lowerBoundBy(30, ageVs))
    people.sortBy(longerName)
    print(people[0].name)
}
```

It prints:

```text
Linus 21
Ada 36
Grace 45
Edsger 45
2
1
Edsger
```

Grace and Edsger are both 45 and keep the order they had. The search finds the first of them; between 30 and 36
there is one person. A function that takes the items by value, `int byAge(Person a, Person b)`, is refused with
the form it needs, and so is a key that the search would give away at its first step: a `string` key is taken as
`read string`.

### A list of borrows

A `List<read T>` holds borrows and copies nothing. Each value it borrowed from is followed on its own: changing
one, or letting it end, while the list is used later is a compile error. The borrows count until the list is
cleared, and `clear()` reads none of them: a list made outside a loop is filled again in each round, with no
memory taken for it, when it is cleared before it is used again, also after what it borrowed from has changed or
ended. A list made inside the loop needs no `clear` at all. `get`, `first`, `last` and `removeLast` give a `read T?`,
`removeAt` a `read T`, and what `removeLast` and `removeAt` take out borrows what the list borrowed, not the list. The searches take a borrow too: `numbers.indexOf(9)`.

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

    var out = List<byte>()
    var pieces = List<read byte[]>()
    var tail = "\n".clone()
    for i in 0..2 {
        pieces.clear()
        out.clear()
        out.add((byte)('a' + i))
        pieces.add(out[0..1])
        pieces.add(tail.asBytes())
        print(pieces)
    }
}
```

It prints:

```text
2 ada 300
[[97], [10]]
[[98], [10]]
```

In C the items are pointers, and a `read string` or a window is a start and a length, so a `List<read byte[]>`
is laid out as the array of pieces the system's `writev` takes, and `conn.writePieces(pieces)` gives it to
the system as it is. There is no `List<ref T>`. A list of windows gives a slice that may be missing,
`read T[]?`, from `get` and `removeLast`.

A `HashSet` and a `HashMap` keep values, not borrows: `HashMap<int, read string>` is a compile error. A borrow
goes into a map inside a struct that says what it borrows from, `struct Word<from source> { read string text }`
kept as a `HashMap<int, Word>`, and is followed as a list's borrows are. Such a struct is a key, and an item of a
set, when it is `IEquatable` and `IHashable`; `ICopyable`, which costs nothing for a borrow, lets a key be given
and looked up as a copy. A key that is not `ICopyable` is lent, `counts.getOrAdd(word, 0)`, and the map
keeps a copy of it, which borrows what `word` borrowed: `word` may end with its block. What it borrows is compared
and hashed, not where that lies, so a piece of a text and a literal with the same letters are one key. A borrow
of a number is kept as the number, and a window as a `List`, since a window is not `IHashable`; a fractional
number, a `T?` and a value of an interface are no key, borrowed or not. A `Task`, a `Channel` and a `Sender` never
hold a borrow: what they carry goes to another task.

```sg
struct Word<from source> : ICopyable, IEquatable, IHashable {
    read string text
}

void main() {
    var input = "the cat saw the dog".clone()
    var counts = HashMap<Word, int>()
    nint start = 0
    for i in 0..input.length() + 1 {
        if i == input.length() || input[i] == ' ' {
            var n = counts.getOrAdd(Word { text = input[start..i] }, 0)
            n += 1
            start = i + 1
        }
    }
    print($"{counts.length()} {counts[Word { text = "the" }]} {counts.get(Word { text = "a" }) ?? 0}")
}
```

It prints:

```text
4 2 0
```

## `T[N]`

An array has its length in its type and lies where it is kept: in a variable, or inside a struct.

| Signature | What it does |
|---|---|
| `int[3] { 1, 2, 3 }` | The items, every one of them |
| `byte[16](255)` | One value in every item |
| `byte[16]` | Every item at the zero value of its type: `0`, `false`, `null`, `""`, an empty collection, a struct of its defaults and zeros; a type with no zero value (an enum, a union, a `char`) needs the items written |
| `xs[i]`, `xs[i] = v` | Reads or writes one item; `xs[^1]` is the last |
| `length`, `isEmpty`, `get`, `first`, `last`, `min`, `max`, `sum`, `indexOf`, `contains`, `binarySearch`, `lowerBound`, `upperBound`, `sort`, `sortBy`, `sortByKey`, `binarySearchBy`, `lowerBoundBy`, `upperBoundBy`, `reverse`, `copyFrom`, `any`, `all`, `count`, `find`, `findIndex`, `filter`, `map`, `minByKey`, `maxByKey` | As on a `List`; `filter` and `map` give a `List` |
| `int[2][3] { {1, 2, 3}, {4, 5, 6} }` | An array of arrays: two rows, each an `int[3]`, every row in braces |
| `int[2][3](7)`, `int[2][3]` | 7 in every item of every row; zeros |
| `m[i][j]`, `m[i]` | An item; a row, an `int[3]` |
| `m[..]` | Every row, lent as a `read int[][3]` |

An array of items that can be copied is copied like a number; any other is moved. An array of arrays is one block,
row after row, as in C; `m.length()` is the number of rows and `m[0].length()` the length of one.

```sg
void main() {
    var primes = int[4] { 7, 2, 5, 3 }
    var ones = byte[3](1)
    var zeros = int[2]
    print($"{primes} {ones} {zeros} {primes.length()}")
    primes.sort()
    var copy = primes
    copy[0] = 100
    print($"{primes} {copy[0]} {primes == copy}")
    print(primes.get(9) ?? -1)
}
```

It prints:

```text
[7, 2, 5, 3] [1, 1, 1] [0, 0] 4
[2, 3, 5, 7] 100 false
-1
```

## Slices

A slice is a window on the items of a list, an array or another slice. A list or an array given where a `read
T[]` is declared is lent as one, `ref xs` gives one to write through, and so does a range: `xs[a..b]`,
`xs[..b]`, `xs[a..]`, `xs[..]`, and `ref xs[a..b]` to write through. An end counted from the end is written
`^n`: `xs[..^1]` is every item but the last, `xs[^3..]` the last three. A function that takes `read T[]` takes a
list and an array alike.

Two windows of one place go together when they share no item, one of them written through or both, as Rust's
`split_at_mut` gives them: `var left = ref xs[..k]` beside `var right = ref xs[k..]`, or `merge(ref xs[..mid],
ref xs[mid..])`. An item is a window of one, so `f(ref xs[i], ref xs[j])` works too. That the two share no item
is checked when the second is taken, and the program stops with a panic if they do (the built-in
`swap` leaves the same item as it is instead), as with an index out of range;
where the ends are numbers it is checked when the program is compiled. The variable that holds the first is the
one declared with it: a window taken from that window is not told apart from the list beside it.

| Signature | What it does |
|---|---|
| `s[i]`, `for x in s`, `length`, `isEmpty`, `get`, `first`, `last`, `min`, `max`, `sum` | As on a list; a slice lends its items |
| `indexOf`, `contains`, `binarySearch`, `lowerBound`, `upperBound`, `binarySearchBy`, `lowerBoundBy`, `upperBoundBy`, `findIndex` | As on a list, the places counted from the start of the slice |
| `any`, `all`, `count`, `find`, `filter`, `map`, `minByKey`, `maxByKey` | As on a list; `filter` and `map` give a `List` |
| `sort`, `sortBy`, `sortByKey`, `reverse`, `copyFrom`, `s[i] = v` | Only through a `ref T[]`; `xs[2..5].sort()` sorts those items where they are, `buf[0..n].copyFrom(buf[k..k + n])` copies inside one list |

```sg
int sum(read int[] items) {
    var total = 0
    for item in items {
        total += item
    }
    return total
}

void zero(ref int[] items) {
    for i in 0..items.length() {
        items[i] = 0
    }
}

void main() {
    var xs = List<int> { 1, 2, 3, 4, 5 }
    var fixed = int[3] { 10, 20, 30 }
    print($"{sum(xs)} {sum(xs[1..3])} {sum(fixed)}")
    zero(ref xs[3..])
    xs[..3].reverse()
    print(xs)
    var window = xs[1..]
    print($"{window.length()} {window[0]} {window.contains(0)}")
}
```

It prints:

```text
15 5 60
[3, 2, 1, 0, 0]
4 2 true
```

`byte[]` alone is not a type: it is `List<byte>` for an owner and `read byte[]` for a window, and the compiler
says so.

## `HashMap<K, V>`

A key is an integer, a `bool`, a `string`, a `List` of keys, or a type of your own written `: IEquatable,
IHashable`. A method that only looks a key up takes text as `read string`, so a literal or a part of a text goes
in as it is, and a list as a `read T[]` of what it holds, so a part of a buffer finds its key without being
copied into a list. An index looks its key up the same way: `ages[name]` lends `name`, which is yours after it. `getOrAdd` keeps a copy of its own when the key is new: a list made of the items of a window,
and a key that owns text or a list copied as `clone` copies it. A `T?` is no key: `null` would be one, and every
missing value would land under it without a word, so a program says what a missing value means before it goes in;
a field of a struct or an item of a tuple may be a `T?`. Nor is a `T*`: the map keeps its keys in a block of its
own.

| Signature | What it does |
|---|---|
| `HashMap<K, V>()`, `HashMap<K, V> { {k, v} }` | An empty map, or one with these entries |
| `void add(ref this, K key, V value)` | Puts in a new key; a panic when the key is there already |
| `map[key]`, `map[key] = v`, `map[key] += 1` | Reads or writes what is under a key that is there; a panic for a missing one |
| `read V? get(read this, read K key)` | What is under the key, or `null` |
| `ref V getOrAdd(ref this, read K key, V initial)` | What is under the key, put in with `initial` first when it is missing |
| `bool contains(read this, read K key)` | Whether the key is there |
| `V? remove(ref this, read K key)` | Takes the entry out and gives its value, or `null` |
| `void removeAll(ref this, read Func<read entry, bool> f)` | Takes out the entries `f` says yes to: a lambda, which reads the `key` and the `value` of the entry it is lent, `ages.removeAll(entry => entry.value < 18)`. It is asked about every entry before the first is taken out. The map keeps its memory |
| `nint length(read this)`, `bool isEmpty(read this)`, `void clear(ref this)` | The number of entries; whether there are none; removes them all |
| `HashMap<K, V> clone(read this)` | A copy that owns its entries: each key and value cloned |

Neither a silent overwrite nor a key that appears by itself: `add` refuses a key that is there, and `map[key] =
v` one that is not. "Put or overwrite" is `getOrAdd`. Over a map, the variable of a `for` has a `key` and a
`value`, as the entry a lambda of `removeAll` is lent does; a map is not changed while a `for` goes over it, so the
entries that are old, or done, are let go of with `removeAll`.

```sg
void main() {
    var ages = HashMap<string, int> { {"ada", 36} }
    ages.add("grace", 85)
    ages["ada"] += 1
    print(ages["ada"])
    print(ages.get("alan") ?? 0)
    print($"{ages.contains("grace")} {ages.remove("grace") ?? 0} {ages.length()}")
    print(ages)

    var counts = HashMap<string, int>()
    for word in "to be or not to be".splitWhitespace() {
        var slot = counts.getOrAdd(word, 0)
        slot += 1
    }
    var words = List<string>()
    for entry in read counts {
        words.add($"{entry.key}={entry.value}".toString())
    }
    words.sort()
    print(words)
    counts.removeAll(entry => entry.value > 1)
    print(counts.length())
}
```

It prints:

```text
37
0
true 85 1
{"ada": 37}
["be=2", "not=1", "or=1", "to=2"]
2
```

## `HashSet<T>`

An item is what a key of a `HashMap` can be.

| Signature | What it does |
|---|---|
| `HashSet<T>()`, `HashSet<T> { a, b }` | An empty set, or one with these items |
| `bool add(ref this, T item)` | Puts the item in: `true` if it was not there |
| `bool remove(ref this, read T item)` | Takes it out: `true` if it was there |
| `void removeAll(ref this, read Func<read T, bool> f)` | Takes out the items `f` says yes to: a lambda or a function of the program, given each item as `sortBy` of a list gives one. The set keeps its memory |
| `bool contains(read this, read T item)` | Whether it is there |
| `nint length(read this)`, `bool isEmpty(read this)`, `void clear(ref this)` | The number of items; whether there are none; removes them all |
| `HashSet<T> clone(read this)` | A copy that owns its items, each one cloned |
| `void unionWith(ref this, read HashSet<T> other)` | Puts in a copy of each item of `other` that is not here |
| `void intersectWith(ref this, read HashSet<T> other)` | Keeps only the items `other` has |
| `void exceptWith(ref this, read HashSet<T> other)` | Takes out the items `other` has |

Adding what is already in a set is ordinary use, so `add` does not panic: `if !seen.add(id) { continue }`.

```sg
void main() {
    var seen = HashSet<int> { 1, 2 }
    print(seen.add(2))
    print(seen.add(3))
    print(seen.remove(1))
    print($"{seen.contains(1)} {seen.length()}")
    var more = HashSet<int> { 3, 4 }
    seen.unionWith(more)
    print(seen.length())
    seen.exceptWith(more)
    print(seen)
    var words = HashSet<string>()
    for word in "a b a c a".splitWhitespace() {
        if !words.add(word.clone()) {
            print($"again: {word}")
        }
    }
}
```

It prints:

```text
false
true
true
false 2
3
{2}
again: a
again: a
```

A list is `IHashable` when what it holds is, and is a key: the bytes of a key-value store, a path
as a `List<string>`. A set and a map are not keys, and no collection is `IComparable`: `xs < ys` is an error.

```sg
void main() {
    var seen = HashMap<List<byte>, int>()
    var buffer = "GET /a GET /b GET /a".asBytes()
    // Each request counted where it lies in the buffer: no list is made to look it up.
    for at in 0..3 {
        var slot = seen.getOrAdd(buffer[at * 7..at * 7 + 6], 0)
        slot += 1
    }
    print(seen.get("GET /a".asBytes()) ?? 0)
    print(seen.length())
}
```

It prints:

```text
2
2
```

## `Items`

Values of any types, each under a key of text: what the parts of a program that do not know each other hand to
one another. A value is read back by its key and its type.

| Signature | What it does |
|---|---|
| `Items()` | An `Items` with nothing in it |
| `void set<T>(ref this, read string key, T value)` | Keeps the value under the key. What was under the key, of whatever type, is let go once the new value is there |
| `read T? get<T>(read this, read string key)` | A look at the value under the key; `null` when nothing is there, and when what is there is of another type |
| `T? take<T>(ref this, read string key)` | The same, moved out: the key is free afterwards |
| `nint length(read this)`, `bool isEmpty(read this)`, `void clear(ref this)` | The number of values; whether there are none; lets them all go, in the order they were kept |

`set` takes the type from its value, `items.set("count", 3)`, and `get` and `take` are told theirs:
`items.get<int>("count")`. The type is told exactly. An `int` is not read as a `long`, a `distinct` type is not
read as the number it is, and a `Tenant?` is not a `Tenant`; the names of the items of a tuple are not looked
at. `set<long>("count", 3)` keeps the value as the type written.

```sg
struct Tenant {
    long id
    string name
}

distinct UserId = long

void main() {
    var items = Items()
    items.set("tenant", Tenant { id = 7, name = "north" })
    items.set("user", (UserId)42)
    items.set("count", 3)

    var tenant = items.get<Tenant>("tenant")
    if tenant is not null {
        print($"{tenant.id} {tenant.name}")
    }
    print(items.get<int>("count") ?? -1)
    print(items.get<long>("count") is null)
    print(items.get<long>("user") is null)
    print(items.get<Tenant>("missing") is null)

    var taken = items.take<Tenant>("tenant")
    print(taken?.name ?? "none")
    print(items.length())
}
```

It prints:

```text
7 north
3
true
true
true
north
2
```

What `get` lends is read, and the items are not changed while the look is used, as with a list. A value is
changed by moving it out and keeping it again, or by keeping a `shared checked` value, which every owner
changes:

```sg nocheck
var tenant = items.take<Tenant>("tenant")
if tenant is not null {
    tenant.name.write(" (closed)")
    items.set("tenant", tenant)
}
```

An `Items` owns what it keeps, so it keeps only what owns itself: a value that borrows (`read T`, a slice, a
struct `<from source>`) is refused, and so is `$"..."` before `.toString()`. A value that ends with
`disposeAsync`, or that holds one, is refused too: only an async function awaits its end, and the type `Items` does not say
that there is one. Keep it under a name, in a field or in a `HashMap<string, Session>`. An `Items` has one owner: it is moved, not
copied, and is not compared, printed or gone over with `for`. It stays in the task that made it, since what
it keeps may be of a type that does; neither a `static` nor a `locked` value holds one. A field of the type
that a literal leaves out starts with nothing in it.
