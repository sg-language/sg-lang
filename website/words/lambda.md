---
name: x => ...
kind: sign
summary: A lambda: a function written where a call gives it to a read Func parameter, which reaches the variables around it while the call runs, and may wait when given to a read Func whose result is async.
see: Func, read, ref, return, f<T>, yield, lock, List, await, async
learn: ../docs/learn/book/04-functions.md#lambdas
---

## Forms

| Form | What it is |
|---|---|
| `x => x > limit` | one parameter, and the value it returns |
| `(a, b) => a + b`, `() => 42` | several parameters, and none |
| `x => { ... return ... }` | a block, which returns on every path where the `Func` returns a value |
| `o => total += o.amount`, `x => list.add(x)` | an assignment or a call, where the `Func` returns nothing |
| `void each(read List<int> xs, read Func<read int, void> does)` | the parameter that takes one: a `read Func<...>` |
| `async int retry(int times, read Func<int, async int?> attempt)` | the parameter of an async function that takes one that may wait, called as `await attempt(i)` |

## What it means

A lambda is a function written in a call, as an argument, where the parameter is a `read Func<...>`: a
function lent to the call for as long as it runs. It is written nowhere else, not in a variable, a field or a
list, not after `return`, and not given to a `Func` the function may keep or to `Task.run`, since it ends with
the call. Its parameters take their types from the `Func`, `read` or not, and are not written. Where the
`Func` returns a type parameter of the call, `read Func<read T, U>`, the lambda's body says what it is: the first
value it returns gives the type, and the values after it are held to it, so `xs.map(x => x * 2)` is a
`List<int>`. A lambda gives a borrow, `p => read p.name`, only of a part of what it is lent, never of a variable
around it.

It reaches the variables around it, and `this`, as if each were one more argument of the call: one it only
reads is lent as `read`, one it changes as `ref`. So the code around the call, and the call's other arguments,
do not change them while it runs, and the lambda moves none of them out; `clone()` or `take()` does. A lambda
written in a lambda reaches the parameters of the one around it.

`return` leaves the lambda and gives its value, and `try` leaves it with the error. `break` and `continue` work
only in a loop of the lambda's own: nothing inside a lambda leaves the code around it.

A lambda given to a `read Func` does not `await`: the function it is given to calls it as a function that does
not wait. One given to a `read Func<..., async R>` parameter of an async function may: the function awaits it where it
calls it, `await attempt(i)`, and it waits there as the function would, for a delay, a channel, a lock or a task.
Such a parameter takes a named async function too, or a named function that does not wait, by its name, and is
only awaited or given on as it is to another `read Func<..., async R>`.

A named function goes to the same parameter by its name, `countIf(xs, isOdd)`. The function given either
calls it, or gives it on as it is to another `read Func` parameter, and does nothing else with it.

Compiled, each call given a lambda runs a copy of the function it calls, made for that call, which calls the
lambda's body by its name; the body reaches what it reaches through addresses kept on the stack, or holds a copy
of a number it only reads that nothing changes while the call runs. There is no heap and no call through a
pointer, and the C compiler puts the body in place, so the loop runs as the loop written by hand. A function
that gives the lambda on as it is, to itself too, runs the same copy. A call through an interface or through a
`Func` is not given a lambda, since the function it runs is found only when the program runs.

A lambda that waits is compiled as an async function of its own: its frame lies in the frame of the copy that
awaits it, and the variables it reaches lie in the frame of the function it is written in, which waits for the
call. There is no heap there either. Its cost is that of an async function that does the same, awaited.

## Examples

### Count, add up, fold

```sg
int countIf(read List<int> xs, read Func<read int, bool> keep) {
    int n = 0
    for x in read xs {
        if keep(x) {
            n += 1
        }
    }
    return n
}

void each(read List<int> xs, read Func<read int, void> does) {
    for x in read xs {
        does(x)
    }
}

int fold(read List<int> xs, int start, read Func<int, int, int> step) {
    var value = start
    for x in read xs {
        value = step(value, x)
    }
    return value
}

void main() {
    var xs = List<int> { 3, 8, 12, 5 }
    var limit = 4
    print(countIf(xs, x => x > limit))
    long total = 0
    each(xs, x => total += x)
    print(total)
    print(fold(xs, 1, (a, b) => a * b))
}
```

```text
3
28
1440
```

The first lambda reads `limit`, the second adds to `total`, and the third takes two parameters.

### A tree walked, the lambda given on

```sg
struct Node {
    int value
    List<Node> kids
}

void walk(read Node n, read Func<read int, void> visit) {
    visit(n.value)
    for kid in read n.kids {
        walk(kid, visit)
    }
}

void main() {
    var leaf = Node { value = 3, kids = List<Node>() }
    var root = Node { value = 1, kids = List<Node> { Node { value = 2, kids = List<Node> { leaf } } } }
    int sum = 0
    int deepest = 0
    walk(root, v => {
        sum += v
        if v > deepest {
            deepest = v
        }
    })
    print(sum)
    print(deepest)
}
```

```text
6
3
```

`walk` gives `visit` on to itself as it is, so the compiled walk is one copy, made for this lambda.

### The type found from what the lambda returns

```sg
struct Person {
    string name
    int age
}

List<U> mapAll<T, U>(read List<T> xs, read Func<read T, U> f) {
    var out = List<U>()
    for x in read xs {
        out.add(f(x))
    }
    return out
}

void main() {
    var people = List<Person> {
        Person { name = "Grace", age = 45 },
        Person { name = "Ada", age = 36 },
        Person { name = "Linus", age = 21 },
    }
    var older = mapAll(people, p => p.age + 1)
    print(older)
    print(people.map(p => p.name.length()))
    people.sortByKey(p => read p.name)
    print(people[0].name)
}
```

```text
[46, 37, 22]
[5, 3, 5]
Ada
```

`T` is `Person`, from the list, and `U` is `int`, from what the lambda returns. `map` does the same for a list
of the language, and `sortByKey` compares the names where they are, lent by the lambda, with no copy.

### The methods of a list

```sg
struct Person {
    string name
    int age
}

void main() {
    var people = List<Person> {
        Person { name = "Grace", age = 45 },
        Person { name = "Ada", age = 36 },
        Person { name = "Linus", age = 21 },
    }
    var adult = 30
    print(people.count(p => p.age >= adult))
    var first = people.find(p => p.name.startsWith("A"))
    if first is not null {
        print($"{first.name} {first.age}")
    }
    people.sortBy((a, b) => a.age.compare(b.age))
    print(people[0].name)
    people.removeAll(p => p.age < adult)
    print(people.length())
}
```

```text
2
Ada 36
Linus
2
```

A list, an array and a window take a lambda in `any`, `all`, `count`, `find`, `findIndex`, `filter`,
`removeAll`, `map`, `sortBy`, `sortByKey` and the searches by a function
([Collections](../docs/library/collections.md#listt)); a `HashMap` and a `HashSet` in `removeAll`,
`ages.removeAll(entry => entry.value < adult)`. `find` gives a look at the
person where it is, which borrows from the list.

### A lambda that waits

```sg
async int? fetchPort(int i) {
    await Task.delay(1)
    if i == 2 {
        return 8000 + i
    }
    return null
}

async int retry(int times, read Func<int, async int?> attempt) {
    for i in 0..times {
        var got = await attempt(i)
        if got is not null {
            return got
        }
    }
    return -1
}

async void main() {
    var tries = 0
    var port = await retry(5, i => {
        tries += 1
        return await fetchPort(i)
    })
    print($"{port} after {tries} tries")
    print(await retry(5, fetchPort))
}
```

```text
8002 after 3 tries
8002
```

`retry` awaits the lambda where it calls it, and the lambda awaits `fetchPort` and counts the tries in a
variable around it. The second call gives `fetchPort` by its name.

## What the compiler refuses

### A lambda kept

```sg error
void main() {
    var big = x => x > 10
}
```

```text
error: a lambda is written as an argument, where a `read Func` parameter takes it
  a lambda is lent to the call it is given to and lives as long as the call: it is not kept in a variable, a field or a list, returned or given to a task
  --> example.sg:2:15
 2 |     var big = x => x > 10
   |               ^^^^
  hint: write a function at the top level and use its name
```

### A variable the call is lent, changed by the lambda

```sg error
void each(read List<int> xs, read Func<read int, void> does) {
    for x in read xs {
        does(x)
    }
}

void main() {
    var xs = List<int> { 1, 2 }
    each(xs, x => xs.add(x))
}
```

```text
error: `xs` cannot be changed here: the call this lambda is given to borrows it until it returns
  the lambda runs inside the call, while the call holds what it was given
  --> example.sg:9:19
 9 |     each(xs, x => xs.add(x))
   |                   ^^
  it is lent to the call here:
  --> example.sg:9:10
 9 |     each(xs, x => xs.add(x))
   |          ^^
  hint: keep what the lambda finds in a variable of its own, and use or change this after the call
```

### A lambda that waits, given to a function that does not

```sg error
void each(read List<int> xs, read Func<read int, void> does) {
    for x in read xs {
        does(x)
    }
}

async void main() {
    var xs = List<int> { 1, 2 }
    each(xs, x => {
        await Task.delay(1)
    })
}
```

```text
error: this lambda does not wait: `await` is not written in it
  it is given to a `read Func`, which the call calls as a function that does not wait
  --> example.sg:10:9
 10 |         await Task.delay(1)
    |         ^^^^^^^^^^^^^^^^^^^
  the lambda is written here:
  --> example.sg:9:14
 9 |     each(xs, x => {
   |              ^^^^^^
  hint: a lambda that waits is given to a `read Func<..., async R>` parameter of an async function, which awaits it
```

### A borrow kept in a new list

```sg error
struct Person {
    string name
    int age
}

void main() {
    var people = List<Person> { Person { name = "Ada", age = 36 } }
    var names = people.map(p => read p.name)
}
```

```text
error: `map` keeps what the function returns in a new list, and a `read string` is only borrowed
  --> example.sg:8:28
 8 |     var names = people.map(p => read p.name)
   |                            ^^^^^^^^^^^^^^^^
  hint: give a copy: `.clone()` at the end of what the lambda returns
```
