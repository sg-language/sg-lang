---
name: select
kind: keyword
summary: Waits on several channels at once, and runs the arm of one that can go on.
see: Channel, Sender, await, match, break, lock, Task
learn: ../docs/learn/book/10-concurrency.md#waiting-on-several-channels
library: ../docs/library/tasks.md#select
---

## Forms

| Form | What it is |
|---|---|
| `select { ... }` | waits until one of its arms can go on, and runs that arm |
| `jobs.receive() as job => ...` | an arm that receives: chosen when an item is there, which `job` names |
| `jobs.receive() as _ => ...` | the same, with the item dropped |
| `results.send(value) => ...` | an arm that sends: chosen when the item went in |
| `ended => ...` | the arm that runs once every channel of the `select` has ended; every `select` has it |
| `select (read token) { ... cancelled => ... }` | gives up once the token is cancelled, and runs `cancelled` |
| `await select { ... }` | the same in an `async` function |
| `var first = select { ... }` | a `select` gives a value, as a `match` does |

## What it means

`select` waits on several channels at once. Each arm is a `receive` from a channel or a `send` into one, then
`=>` and what to do. The `select` waits until one arm can go on, runs that arm alone, and the program goes on
after its `}`. When several arms can go on together, one of them is chosen at random, so no channel waits for
ever behind another. The arms stand each on a line of its own, with no commas, and what an arm does is one line
or a block in `{ }`.

An arm that receives names its item: `jobs.receive() as job`. The arm is chosen only when an item is there, so
`job` is the item itself, a `T` and not the `T?` a `receive` written alone gives. `as _` drops the item. An arm
that sends has no name: it is chosen only when the item went in. An arm is a `receive` or a `send` and nothing
else: a task is waited for with `Task.whenAny`, and a time limit is a token. One channel may stand in several
arms.

An arm whose channel has ended is never chosen: a receive with no sender left and nothing in the channel, a send
with no receiver left. Once every channel of the `select` has ended, the arm `ended` runs, and every `select`
has one. A loop over several channels therefore ends by itself, at `ended => break`. `break` and `continue` in
an arm are those of the loop around the `select`.

The token, the channels and the items to send are computed in the order they are written, as the `select`
starts. An item that is a local variable goes into the channel only when its arm is chosen: in the other arms
the variable still holds it. After the `select` it may have been moved, so it is given a value again before it
is read. Any other item, a call or a field, is computed as the `select` starts, and is dropped when its arm is
not the one chosen.

A `select` gives a value as a `match` does: the value of an arm is its last line, and the arms have one type.

A token written after the word, `select (read token)`, lets the wait give up: once the token is cancelled
before an arm can go on, the arm `cancelled` runs. A time limit is a token of `CancellationSource.after(ms)`.
There is no arm that runs when nothing is ready: a loop that asks again and again without waiting would hold
its thread.

In an `async` function it is written `await select`, with the same arms: the task waits, and its thread goes on
with other tasks. A `select` is not written in a `lock` block, which waits for no channel.

`select` is a word only where a `select` starts: in front of `{`, or of a token in brackets and `{`, where a
value may stand. Everywhere else it is a name, so `var select = 0` is a variable. At the head of an `if`, a
`while`, a `for` or a `match`, where `{` opens the block, it is a name too, and a `select` there is written in
brackets: `while (select { ... }) { ... }`.

In the interpreter one task runs at a time and the choice among ready arms is drawn from a seed of its own, so
a run goes the same way every time. Compiled code runs the tasks at the same time: each arm waits in the list
of its channel, and a program with no `select` carries none of this.

## Examples

### Two channels, one loop

```sg
void numbers(Sender<int> out) {
    for i in 1..6 {
        _ = out.send(i)
    }
}

void words(Sender<string> out) {
    _ = out.send("stone")
    _ = out.send("river")
}

void main() {
    var counts = Channel<int>(2)
    var names = Channel<string>(2)
    var a = Task.run(numbers, counts.sender())
    var b = Task.run(words, names.sender())
    var sum = 0
    nint letters = 0
    while true {
        select {
            counts.receive() as n => sum += n
            names.receive() as name => letters += name.length()
            ended => break
        }
    }
    a.wait()
    b.wait()
    print($"sum {sum}, {letters} letters")
}
```

```text
sum 15, 10 letters
```

The loop takes whatever comes, from either channel. When `numbers` and `words` have returned, both channels
have lost their sender; once what was left in them is taken, both have ended and `ended` leaves the loop.

### The first of two answers

```sg
void answer(Sender<string> out, int after, string text) {
    Task.delay(after).wait()
    _ = out.send(text)
}

void main() {
    var near = Channel<string>(1)
    var far = Channel<string>(1)
    var a = Task.run(answer, near.sender(), 5, "from the near server")
    var b = Task.run(answer, far.sender(), 100, "from the far server")
    var first = select {
        near.receive() as text => text
        far.receive() as text => text
        ended => "no answer"
    }
    print(first)
    a.wait()
    b.wait()
}
```

```text
from the near server
```

The `select` is the value of its chosen arm. The near answer comes first, so the far one is never received: it
ends with its channel.

### Sending to whoever has room

```sg
int work(Channel<int> jobs) {
    var done = 0
    for _ in jobs {
        done += 1
    }
    return done
}

int hand(Sender<int> toFirst, Sender<int> toSecond) {
    var handed = 0
    for job in 0..100 {
        select {
            toFirst.send(job) => handed += 1
            toSecond.send(job) => handed += 1
            ended => break
        }
    }
    return handed
}

void main() {
    var first = Channel<int>(1)
    var second = Channel<int>(1)
    var toFirst = first.sender()
    var toSecond = second.sender()
    var a = Task.run(work, first.clone())
    var b = Task.run(work, second.clone())
    var handed = hand(toFirst, toSecond)
    print($"{handed} jobs handed out, {a.wait() + b.wait()} done")
}
```

```text
100 jobs handed out, 100 done
```

Each job goes to the worker whose channel has room first. When `hand` returns, its two senders end, each
worker's `for` ends after the last job, and the two counts add up to every job handed out.

### An item that was not sent

```sg
void main() {
    var names = Channel<string>(1)
    var toNames = names.sender()
    _ = toNames.send("fills the room")
    var numbers = Channel<int>(1)
    var toNumbers = numbers.sender()
    _ = toNumbers.send(5)
    var name = "Ada".clone()
    select {
        toNames.send(name) => print("sent")
        numbers.receive() as n => print($"got {n}, and still have {name}")
        ended => print("ended")
    }
}
```

```text
got 5, and still have Ada
```

The channel of names is full, so the arm that sends cannot go on, and the arm that receives is chosen. `name`
was not sent: in that arm it still holds its text.

### Giving up after a time

```sg
void slow(Sender<string> out) {
    Task.delay(200).wait()
    _ = out.send("late")
}

void main() {
    var answers = Channel<string>(1)
    var giver = Task.run(slow, answers.sender())
    var limit = CancellationSource.after(20)
    select (read limit.token()) {
        answers.receive() as text => print(text)
        ended => print("nobody will answer")
        cancelled => print("no answer in 20 ms")
    }
    giver.wait()
}
```

```text
no answer in 20 ms
```

The answer takes 200 milliseconds, and the token is cancelled after 20: `cancelled` runs. Had the answer been
there already, its arm would have run.

### In an async function

```sg
async void ticks(Sender<int> out, int count) {
    for i in 0..count {
        await Task.delay(1)
        _ = await out.sendAsync(i)
    }
}

async void main() {
    var few = Channel<int>(1)
    var many = Channel<int>(1)
    var a = ticks(few.sender(), 3)
    var b = ticks(many.sender(), 5)
    var seen = 0
    while true {
        await select {
            few.receive() as _ => seen += 1
            many.receive() as _ => seen += 1
            ended => break
        }
    }
    await a
    await b
    print($"{seen} ticks")
}
```

```text
8 ticks
```

`await select` lets the thread go on with the two tasks that send while this one waits.

### `select` as a name

```sg
void fill(Sender<int> out) {
    _ = out.send(7)
    _ = out.send(8)
}

void main() {
    var jobs = Channel<int>(2)
    fill(jobs.sender())
    var select = 0
    while (select {
        jobs.receive() as _ => true
        ended => false
    }) {
        select += 1
    }
    print($"{select} jobs")
}
```

```text
2 jobs
```

`select` in front of `=` and `+=` is the variable. At the head of the `while` the `select` stands in brackets,
since a `{` there would open the block of the loop.

## What stops the program

### Waiting for what nobody can send

```sg panic
void main() {
    var jobs = Channel<int>(1)
    var toJobs = jobs.sender()
    select {
        jobs.receive() as job => print(job)
        ended => print("ended")
    }
    _ = toJobs.send(1)
}
```

```text
panic: every task waits, and nothing is left that could end a wait
  --> example.sg:4:5
 4 |     select {
   |     ^^^^^^
```

The channel has not ended, since `toJobs` is a sender of it, and the only task there is waits in the `select`:
nothing is left that could end the wait.

## What the compiler refuses

### No `ended` arm

```sg error
void main() {
    var jobs = Channel<int>(1)
    var toJobs = jobs.sender()
    _ = toJobs.send(7)
    select {
        jobs.receive() as job => print(job)
    }
}
```

```text
error: this `select` has no `ended` arm, which runs once every channel of it has ended
  an arm whose channel has ended is never chosen: a receive with no sender left and nothing in it, a send with no receiver left
  --> example.sg:5:5
 5 |     select {
   |     ^^^^^^
  hint: add `ended => ...`, for example `ended => break` in a loop
```

### A token without `cancelled`

```sg error
void main() {
    var jobs = Channel<int>(1)
    var toJobs = jobs.sender()
    _ = toJobs.send(7)
    var limit = CancellationSource.after(20)
    select (read limit.token()) {
        jobs.receive() as job => print(job)
        ended => print("ended")
    }
}
```

```text
error: this `select` is given a token, and has no `cancelled` arm, which runs once the token is cancelled first
  --> example.sg:6:5
 6 |     select (read limit.token()) {
   |     ^^^^^^
  hint: add `cancelled => ...`
```

A `cancelled` arm in a `select` that is given no token is an error too.

### An item received without a name

```sg error
void main() {
    var jobs = Channel<int>(1)
    var toJobs = jobs.sender()
    _ = toJobs.send(7)
    select {
        jobs.receive() => print("a job")
        ended => print("ended")
    }
}
```

```text
error: the item an arm of a `select` receives is given a name
  --> example.sg:6:9
 6 |         jobs.receive() => print("a job")
   |         ^^^^^^^^^^^^^^
  hint: `jobs.receive() as item => ...`, or `jobs.receive() as _ => ...` to drop it
```

### A name for what is sent

```sg error
void main() {
    var jobs = Channel<int>(1)
    var toJobs = jobs.sender()
    select {
        toJobs.send(7) as sent => print(sent)
        ended => print("ended")
    }
    print(jobs.receive() ?? 0)
}
```

```text
error: an arm of a `select` that sends has no name: it is chosen only when the item went in
  an arm whose channel has no receiver left is never chosen
  --> example.sg:5:9
 5 |         toJobs.send(7) as sent => print(sent)
   |         ^^^^^^^^^^^^^^
  hint: `toJobs.send(7) => ...`
```

### A condition on an arm

```sg error
void main() {
    var jobs = Channel<int>(1)
    var toJobs = jobs.sender()
    _ = toJobs.send(7)
    select {
        jobs.receive() as job when job > 0 => print(job)
        ended => print("ended")
    }
}
```

```text
error: an arm of a `select` has no condition
  an arm whose channel has ended is never chosen, so none needs to be turned off by hand
  --> example.sg:6:31
 6 |         jobs.receive() as job when job > 0 => print(job)
   |                               ^^^^
```

### Inside a `lock` block

```sg error
void main() {
    var jobs = Channel<int>(1)
    var toJobs = jobs.sender()
    _ = toJobs.send(7)
    var total = new shared locked 0
    lock total as t {
        select {
            jobs.receive() as job => t += job
            ended => t = 0
        }
    }
}
```

```text
error: `select` waits on channels, and a `lock` block does not wait
  a task that holds a lock waits for no other lock, task or channel, so locks, tasks and channels cannot deadlock one another
  --> example.sg:7:9
 7 |         select {
   |         ^^^^^^
  hint: wait on the channels before the block or after it
```

### Without `await` in an async function

```sg error
async void main() {
    var jobs = Channel<int>(1)
    var toJobs = jobs.sender()
    _ = await toJobs.sendAsync(7)
    select {
        jobs.receive() as job => print(job)
        ended => print("ended")
    }
}
```

```text
error: `select` waits, and an async function awaits what waits: its task waits, and its thread goes on
  --> example.sg:5:5
 5 |     select {
   |     ^^^^^^
  hint: write `await select { ... }`
```

### An arm that is not a channel

```sg error
int next() {
    return 7
}

void main() {
    var jobs = Channel<int>(1)
    var toJobs = jobs.sender()
    _ = toJobs.send(1)
    select {
        jobs.receive() as job => print(job)
        next() as n => print(n)
        ended => print("ended")
    }
}
```

```text
error: an arm of a `select` receives from a channel or sends into one
  a task is waited for with `Task.whenAny`, and a time limit is a token: `select (read token) { ... cancelled => ... }`
  --> example.sg:11:9
 11 |         next() as n => print(n)
    |         ^^^^^^
  hint: `jobs.receive() as job => ...`, `results.send(value) => ...`, `ended => ...`
```

### An item read after it may have been sent

```sg error
void main() {
    var names = Channel<string>(1)
    var toNames = names.sender()
    var name = "Ada".clone()
    select {
        toNames.send(name) => print("sent")
        ended => print("ended")
    }
    print(name)
    print(names.receive() ?? "")
}
```

```text
error: `name` may have been moved and can no longer be used
  --> example.sg:9:11
 9 |     print(name)
   |           ^^^^
  it is moved here, on one of the ways to this line:
  --> example.sg:6:22
 6 |         toNames.send(name) => print("sent")
   |                      ^^^^
```

The arm that sends may have been the one chosen, and then `name` is in the channel. It is given a value again
before it is read, or read in the arm that was chosen instead.
