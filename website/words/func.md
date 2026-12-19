---
name: Func
title: Func<A, R>
kind: library-type
summary: The type of a function as a value: Func<int, bool> holds the address of a named function that takes an int and returns a bool.
see: x => ..., CFunc, f<T>, async, yield, Task, lock, List
learn: ../docs/learn/book/04-functions.md#functions-as-values
---

## Forms

| Form | What it is |
|---|---|
| `Func<int, bool>` | a function that takes an `int` and returns a `bool`: the parameters, then what it returns |
| `Func<void>`, `Func<int, void>` | one that takes nothing, and one that returns nothing |
| `Func<read string, nint>`, `Func<ref List<int>, void>` | one that is lent its arguments |
| `Func<int, bool> keep = isEven`, `count(xs, isEven)` | the name of a function at the top level, as a value |
| `count(xs, x => x > limit)`, `fold(xs, 0, (a, b) => a + b)` | a lambda, written where a `read Func<...>` parameter takes it |
| `int count(read List<int> xs, read Func<read int, bool> keep)` | a parameter lent a function for the call: a lambda or a named one |
| `async int retry(int times, read Func<int, async int?> attempt)` | a parameter of an async function lent one that may wait, called as `await attempt(i)` |
| `Func<int, async int> step = twice`, `await step(4)` | a function kept as a value that may wait, awaited where it is called |
| `step.name()` | the whole name of the function one that may wait holds, its module in front: `orders.getOrder` |
| `Func<int, async int> pick(bool fast)` | a function that gives one that may wait |
| `async Func<int, async int> pickLater()` | an async function that waits, then gives one that may wait |
| `keep(4)`, `rule.check(x)` | a call through the variable or the field that holds it |
| `List<Func<int, int>>`, `Func<read string, void>?` | kept in a collection, or missing |
| `Task.run(work, 1000)` | a task that runs the function it holds |

## What it means

A `Func` is the address of a function written at the top level of a file, and nothing more. No data is kept
with it, so it is `ICopyable` and needs no heap: it is copied, kept in a field, a list or a `static`, and given
to another task as freely as a number. It is made by naming the function where a `Func` is expected
(`Func<int, bool> keep = isEven`, `count(xs, isEven)`), and called as the function is, by the name of the
variable or the field that holds it. One given by another expression, `steps[0]`, is kept in a variable first.

Its types are written in the order of the function's parameters, and the last one is what it returns, `void`
for nothing. They match exactly: a function of `long` is no `Func<int, int>`, and a parameter taken with `read`
or `ref` is written so in the `Func` too. A call through it gives every argument, since it does not know the
default values of the function it holds. What it returns is a value, not a borrow.

Only a function at the top level is a value. A method, a function of the language (`print`) and `main` are not;
nor is a generic function, which is many functions, one for each list of types; nor an iterator function, which
is called at the head of a `for`. An `async` function is held by a `Func<..., async R>`, below. A function of C is a
[`CFunc`](cfunc.md), a type of its own. A `Func` holds no hidden state, and is not compared with `==` and not
written as text.

A lambda, `x => x > limit`, is a function written where a call gives it to a `read Func<...>` parameter, and
nowhere else: not in a variable, a field or a list, not returned, not given to a `Func` the function may keep or
to a task. Its parameters and their types come from the `Func`; its body is one expression (an assignment or a
call where the `Func` returns nothing, `o => total += o.amount`) or a block that returns. It reaches the
variables around it, and `this`, for as long as the call runs: a variable it only reads is lent to the call as
`read`, one it changes as `ref`, as if it were one more argument, so nothing else changes them meanwhile and the
lambda moves none of them out. `return` and `try` leave the lambda, `break` and `continue` only a loop of its
own, and it does not `await` (one given to a `read Func<..., async R>` may, below). A named function goes to such a
parameter by its name, `count(xs, isOdd)`; a `Func` in a variable goes by its name too, `count(xs, f)`, and is
lent. The function given one calls it, or gives it on as it is to another `read Func` parameter, and does
nothing else with it, since it cannot tell a lambda from a named function.

`async` in front of what a `Func` gives, `Func<int, async int>`, makes it a function that may wait, as `async int
count()` is written. A `read Func<int, async int>` is a parameter of an async function, and nothing else: a function
lent to the call that may wait. The function awaits it where it calls it, `await attempt(i)`, or gives it on as it
is to another such parameter; it is given a lambda that awaits, a named async function, or a named function that does not
wait, by its name. A method of an interface takes none.

A `Func<..., async R>`, without `read`, is a value that holds a named function at the top level, an async one or
one that does not wait, which awaited is called and has ended by then: kept, copied, put in a field, a list or a
map and given to another task as a `Func` is, and awaited where it is called, `await step(x)`, or
`await this.step(x)` through a field. It is lent on to a `read Func<..., async R>` parameter by its name,
`await retry(3, step)`. A call through it without `await` is refused, since a task is started from a function
named where the call is written; a function that awaits the value is started instead. An async function may
await itself through one. A `Func` does not hold an async function, and `Task.run` does not start one. A function
gives one as it gives any value, `Func<int, async int> pick(bool fast)`. `async` in front of a function makes the
function async, and the word inside the `Func` is the value's own: `async Func<int, async int> pick(int id)` waits and
gives a function that may wait, `async Func<int, int> pick(int id)` waits and gives one that does not. `async` in
front of the type, `async Func<int, int> step`, is refused, and so is `async` in front of any other type.

Such a value keeps the whole name of the function it holds, and `step.name()` gives it: its module from the root
of the program in front, `orders.getOrder`, and a function of the root folder by its own name, `getOrder`, a text
of the program with nothing allocated. A name is one function's in a program, so two values are told apart by
their names: a table of handlers, the routes of a server among them, is kept by them. A `Func` that does not wait
has no name, since it is the address of its function alone, and neither has a lent `read Func<..., async R>`,
which may hold a lambda.

Compiled, a call given a lambda runs a copy of the function it calls, made for that call: the copy calls the
lambda's body by its name, and the body reaches the variables around it by their addresses, kept on the stack,
or by a copy of a number it only reads that nothing changes while the call runs. There is no heap and no call
through a pointer, and the C compiler puts the body in its place, so the loop runs as the one written by hand. A
call through an interface or through a `Func` is not given a lambda, since the function it runs is found only
when the program runs. A lambda that waits is an async function of its own, whose frame lies in the frame of the
copy that awaits it. An async function value is one pointer to a record the compiler writes once for each function
taken as one, in the read-only data: the size and the alignment of its frame, what starts it, what runs it, and
its name. Its frame lies on a stack the task keeps, in a room the awaiting function takes once for all such calls,
so after the first calls of a task an `await` through a value allocates nothing. The frame of a function that does
not wait holds only what it gives: it is called as it starts. A value lent on runs one copy of the function it is
given to for every value of its type, which awaits through the record.

The checker follows the calls through a `Func` as it follows calls by name: in a `lock` block, a call through
one is refused when it could be a function that waits. An `await` through a `Func<..., async R>` could be any function
taken as one, async or not, with as many parameters and the same return type. `Task.run` takes a `Func` where it takes
the name of a function.

A call through a `Func` costs what a call through a pointer to a function costs in C. The C compiler can put
the body of a function in place of a call by name, and mostly cannot through a pointer: `List.sortBy` given the
name of a function, or a lambda, calls it by name in compiled code, and one given in a variable through its address.

## Examples

### A test given to a function

```sg
bool isEven(int x) {
    return x % 2 == 0
}

bool isLarge(int x) {
    return x > 100
}

int countWhere(read List<int> items, Func<int, bool> keep) {
    int count = 0
    for item in read items {
        if keep(item) {
            count += 1
        }
    }
    return count
}

void main() {
    var numbers = List<int> { 4, 7, 120, 99, 256, 3 }
    print(countWhere(numbers, isEven))
    print(countWhere(numbers, isLarge))
    Func<int, bool> test = isEven
    print(test(10))
    test = isLarge
    print(test(10))
}
```

```text
3
2
true
false
```

`countWhere` is written once and given the test: `isEven` keeps 4, 120 and 256, `isLarge` 120 and 256. A
variable of the type holds one function and then another.

### A lambda given to a function

```sg
int countWhere(read List<int> items, read Func<read int, bool> keep) {
    int count = 0
    for item in read items {
        if keep(item) {
            count += 1
        }
    }
    return count
}

void each(read List<int> items, read Func<read int, void> does) {
    for item in read items {
        does(item)
    }
}

void main() {
    var numbers = List<int> { 4, 7, 120, 99, 256, 3 }
    var limit = 100
    print(countWhere(numbers, x => x > limit))
    int total = 0
    each(numbers, x => total += x)
    print(total)
    print(countWhere(numbers, x => {
        if x % 2 == 0 {
            return x < limit
        }
        return false
    }))
}
```

```text
2
489
1
```

The first lambda reads `limit`, the second adds to `total`: both are lent to the call while it runs. The third
is a block, which returns on every path.

### A table of operations

```sg
struct Op : ICopyable {
    char sign
    Func<long, long, long> apply
}

long plus(long a, long b) {
    return a + b
}

long times(long a, long b) {
    return a * b
}

static Op[2] ops = Op[2] { Op { sign = '+', apply = plus }, Op { sign = '*', apply = times } }

void main() {
    for op in ops {
        print($"6 {op.sign} 7 = {op.apply(6, 7)}")
    }
    var first = ops[0]
    var copy = first
    print(copy.apply(1, 2))
}
```

```text
6 + 7 = 13
6 * 7 = 42
3
```

A struct of a `char` and a `Func` is `ICopyable`, so the table is a `static` written into the program, and `copy`
is a second `Op`, not a move of the first. `op.apply(6, 7)` calls through the field.

### A function for each command

```sg
async string greet(string name) {
    await Task.delay(1)
    return $"hello, {name}".toString()
}

string shout(string name) {
    return name.toUpper()
}

struct Command {
    string name
    Func<string, async string> run
}

async void main() {
    var commands = List<Command> {
        Command { name = "greet", run = greet },
        Command { name = "shout", run = shout },
    }
    for command in read commands {
        print($"{command.name}: {await command.run("ada")}")
    }
}
```

```text
greet: hello, ada
shout: ADA
```

Each `Command` keeps the function that answers it, and `await command.run("ada")` awaits it through the field.
The frame of `greet` lies on the stack of the task of `main` while it waits for the delay; `shout` does not wait,
so it is called and has ended when the `await` gives its text.

### A function that may be missing

```sg
struct Job {
    string name
    Func<read string, void>? onDone
}

void announce(read string name) {
    print($"{name} is done")
}

void main() {
    var jobs = List<Job> {
        Job { name = "backup", onDone = announce },
        Job { name = "clean", onDone = null },
    }
    for job in read jobs {
        print($"running {job.name}")
        match job.onDone {
            null => print("  nobody waits for it")
            var done => done(job.name)
        }
    }
}
```

```text
running backup
backup is done
running clean
  nobody waits for it
```

A `Func<read string, void>?` is a function or `null`, tested as any `T?` is; below the test, `done` is the
function. A local variable or a parameter is called by its own name below `if f is not null` too; a field is
not narrowed, so it is copied to a local first.

### Checks that can fail

```sg
struct Rule {
    string name
    Func<int, Result<int, string>> check
}

Result<int, string> positive(int x) {
    if x <= 0 {
        return Error($"{x} is not above zero".toString())
    }
    return Ok(x)
}

Result<int, string> small(int x) {
    if x > 100 {
        return Error($"{x} is above 100".toString())
    }
    return Ok(x)
}

Result<int, string> checkAll(read List<Rule> rules, int x) {
    for rule in read rules {
        _ = try rule.check(x)
    }
    return Ok(x)
}

void main() {
    var rules = List<Rule> {
        Rule { name = "positive", check = positive },
        Rule { name = "small", check = small },
    }
    for x in (List<int> { 7, 700, -1 }) {
        match checkAll(rules, x) {
            Ok(v) => print($"{v} passes")
            Error(why) => print(why)
        }
    }
}
```

```text
7 passes
700 is above 100
-1 is not above zero
```

A `Func` that returns a `Result` is opened with `try` as a call by name is: the first check that fails ends
`checkAll` with its error.

### Lent arguments, and a task

```sg
void addOne(ref List<int> items) {
    items.add((int)items.length() + 1)
}

nint lengthOf(read string text) {
    return text.length()
}

long sumTo(long n) {
    long total = 0
    for i in 1..n + 1 {
        total += i
    }
    return total
}

void hello() {
    print("hello")
}

void main() {
    Func<ref List<int>, void> grow = addOne
    var items = List<int>()
    grow(ref items)
    grow(ref items)
    print(items)

    Func<read string, nint> measure = lengthOf
    var name = "wildcat"
    print(measure(name))

    Func<long, long> work = sumTo
    var task = Task.run(work, 1000000)
    print(task.wait())

    Func<void> say = hello
    say()
}
```

```text
[1, 2]
7
500000500000
hello
```

`ref` and `read` are written in the `Func`, and `ref` at the call, as for the function itself. `Task.run` takes a
`Func` where it takes the name of a function, and runs it on another thread.

## What the compiler refuses

### A lambda given to a `Func` the function may keep

```sg error
int apply(Func<int, int> f, int value) {
    return f(value)
}

void main() {
    print(apply(x => x * 2, 5))
}
```

```text
error: a lambda is given to a `read Func<int, int>` parameter, and this one takes a `Func<int, int>` it may keep
  a lambda is lent to the call it is given to and lives as long as the call: it is not kept, returned or given to a task
  --> example.sg:6:17
 6 |     print(apply(x => x * 2, 5))
   |                 ^^^^^^^^^^
  hint: write the parameter `read Func<int, int>`, or give the name of a function
```

### A lent function kept

```sg error
Func<int, bool> keepIt(read Func<int, bool> keep) {
    return keep
}

bool isBig(int x) {
    return x > 1
}

void main() {
    var f = keepIt(isBig)
    print(f(2))
}
```

```text
error: `keep` is a `read Func<int, bool>`, which is called or lent on to a call, and not used otherwise
  a `read Func` parameter may be given a lambda, which lives only as long as the call it is given to: it is not kept, returned or given anywhere it could outlive the call, for a named function too, since the function cannot tell which it was given
  --> example.sg:2:12
 2 |     return keep
   |            ^^^^
  hint: call it, `keep(...)`, or give it on to a `read Func` parameter of a function of the program: `f(keep)`; a function that keeps a function takes a `Func<...>` and is given a named one
```

### Types that differ

```sg error
long twice(long x) {
    return x * 2
}

int apply(Func<int, int> f, int value) {
    return f(value)
}

void main() {
    print(apply(twice, 5))
}
```

```text
error: expected `Func<int, int>`, found `Func<long, long>`
  --> example.sg:10:17
 10 |     print(apply(twice, 5))
    |                 ^^^^^
```

`5` would become a `long` in a call of `twice` by name; through a `Func` the types are those written.

### An argument left out

```sg error
int add(int a, int b = 10) {
    return a + b
}

void main() {
    Func<int, int, int> f = add
    print(add(1))
    print(f(1))
}
```

```text
error: `f` takes 2 arguments, 1 given
  a call through a `Func` is given every argument: `f` does not know the default values of the function it holds
  --> example.sg:8:11
 8 |     print(f(1))
   |           ^^^^
```

### A function of C

```sg error
extern {
    int abs(int value)
}

void main() {
    Func<int, int> f = abs
    print(f(-3))
}
```

```text
error: `abs` is a function of C, and a `Func` holds the address of a function of SG
  --> example.sg:6:24
 6 |     Func<int, int> f = abs
   |                        ^^^
  hint: wrap the call in a function of your own and use that
```

A function of C is held by a [`CFunc`](cfunc.md), and called through it inside `unsafe`.

### A method

```sg error
struct Counter {
    int n

    int plus(read this, int by) {
        return this.n + by
    }
}

int apply(Func<read Counter, int, int> f) {
    var counter = Counter { n = 1 }
    return f(counter, 2)
}

void main() {
    print(apply(Counter.plus))
}
```

```text
error: `Counter.plus` is a method, and a method is not a function value
  --> example.sg:15:17
 15 |     print(apply(Counter.plus))
    |                 ^^^^^^^^^^^^
  hint: a function at the top level that calls it is one: `int counterPlus(read Counter counter, int by) { return counter.plus(by) }`
```

`counter.plus`, the method bound to a value, is refused the same way; so are `print` and `main`, each with a
message of its own.

### A field that may be `null`, called

```sg error
struct Job {
    string name
    Func<read string, void>? onDone
}

void announce(read string name) {
    print($"{name} is done")
}

void main() {
    var job = Job { name = "backup", onDone = announce }
    job.onDone(job.name)
}
```

```text
error: `onDone` is a `Func<read string, void>?` and may be `null`; a call needs a function
  --> example.sg:12:9
 12 |     job.onDone(job.name)
    |         ^^^^^^
  hint: a field is not narrowed: copy it and test the copy: `var onDone = job.onDone`, then `if onDone is not null { onDone(job.name) }`
```

A `Func` field that is never `null` is called as it is: `job.onDone(job.name)`.

### An async function in a `Func`

```sg error
async int later(int x) {
    return x
}

async void main() {
    Func<int, int> f = later
    print(f(1))
}
```

```text
error: `later` is async, and a `Func<...>` holds a function that does not wait
  a function that may wait is awaited where it is called, through a `Func<..., async R>`
  --> example.sg:6:24
 6 |     Func<int, int> f = later
   |                        ^^^^^
  hint: `Func<int, async int>`, then `await f(...)`
```

### An async function returned as a `Func`

```sg error
int twice(int x) {
    return x * 2
}

async int later(int x) {
    return x
}

async Func<int, int> pick(bool fast) {
    if fast {
        return twice
    }
    return later
}

async void main() {
    var f = await pick(false)
    print(f(1))
}
```

```text
error: `later` is async, and a `Func<...>` holds a function that does not wait
  a function that may wait is awaited where it is called, through a `Func<..., async R>`
  the `async` in front of `pick` makes it an async function, which returns a `Func<int, int>`
  --> example.sg:13:12
 13 |     return later
    |            ^^^^^
  hint: an async function kept as a value is a `Func<int, async int>`: `async Func<int, async int> pick(...)`, or `Func<int, async int> pick(...)` for a function that does not wait
```

### An async function value called without `await`

```sg error
async int later(int x) {
    return x
}

async void main() {
    Func<int, async int> f = later
    var task = f(1)
    print(await task)
}
```

```text
error: `f` holds an async function, which is awaited where it is called
  a task is started from a function named where the call is written; the frame of the function behind a value is known only while the program runs
  --> example.sg:7:16
 7 |     var task = f(1)
   |                ^^^^
  hint: `await f(1)` runs it here; to keep a task of it, start a function that awaits it: `async int runAwaited(Func<int, async int> f, int arg) { return await f(arg) }`, then `var task = runAwaited(f, 1)`
```

### A call that could wait, in a `lock` block

```sg error
struct Counter {
    int n
}

void slow(int x) {
    var counter = new shared locked Counter { n = 0 }
    lock counter as c {
        c.n += x
    }
}

void run(Func<int, void> step, shared locked Counter counter) {
    lock counter as c {
        step(1)
    }
}

void main() {
    var counter = new shared locked Counter { n = 0 }
    run(slow, counter)
}
```

```text
error: this function value could be `slow`, which waits, and a `lock` block does not wait
  a task that holds a lock waits for no other lock, task or channel, so locks, tasks and channels cannot deadlock one another
  --> example.sg:14:9
 14 |         step(1)
    |         ^^^^
  `slow` takes a lock here:
  --> example.sg:7:5
 7 |     lock counter as c {
   |     ^^^^^^^^^^^^^^^^^^^
  hint: call it before the block or after it
```

The checker sees every function whose name is given as a `Func<int, void>` in the program: `slow` is one, and it
takes a lock.
