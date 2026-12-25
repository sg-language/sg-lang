# tasks

The ordinary operations of tasks, channels, the clock and values shared between tasks, each alone, and two programs that
use them together, in SG, Go and Rust with Tokio (choice 4093). The [sieve](../public/README.md) of the public benchmark
stands beside them. The numbers are in [Tasks against Go and Rust](../../benchmarks/tasks.md), and how anything here is measured in
[How it is measured](../../benchmarks/method.md).

## Why these

- **They are what a server, a client and a tool do with tasks**: start one, wait for some, hand numbers on through a
  channel, wait with a limit, stop what is no longer wanted, change a value several of them share. Nobody chooses a
  language by the cleverest scheduler, but everyone meets these.
- **Each is the way the language's own people write it**, as its documentation shows it, with nothing tuned: no number of
  threads set, no capacity a program would not name, no turn given away by hand.
- **Each runs alone**, in a process of its own, so that a slow one cannot hide behind the others.
- **The number of tasks is a word of the command**, and the first input and the second lie at the two ends of it: a million
  tasks and a thousand, one pair of tasks and four hundred pairs. A scheduler that is quick with one is often slow with the
  other.
- They are in [`measure.py`](../measure.py) (`TASKS_OPERATIONS`) with their sizes, and were merged before the first number
  was taken (choice 4057), all but `await-when` and `lock-work`. Those two, and what was changed after, are named [below](#changed-since).

Each program prints a number that follows from its work, which must be the same in all three; that also keeps a compiler
from taking the work away. The rounds are such that SG took about 0.4 s on the day it was written (choice 4094); the
work is the same for all three, and the rounds are never changed for a result; `await-when` has those of `lock-when`. The **time of the processor** stands
beside the time on the clock in every table, since here a program can win time by keeping many cores busy.

## The operations

`COUNT` is what the operation has many of, said in the table; `ROUNDS` how often it is done. Three have
nothing to have many of (`run`, `call`, `lock-alone`): there the two are multiplied, and the second input is the first
once more.

### Starting and waiting

| Operation | What it does | Why it is here | SG, Go, Rust, and what to know |
|---|---|---|---|
| `run` | A small function given to another thread and waited for, one after another | The price of handing over one piece of work, the smallest there is | `Task.run`; a goroutine and a channel; `tokio::spawn` |
| `run-all` | COUNT pieces of about a millisecond, all started at once | Work spread over the cores: pictures, files, records | `Task.run` for each and `Task.whenAll`; `WaitGroup.Go`; `tokio::spawn`. The time should be the work divided by the cores |
| `start-many` | COUNT tasks alive at once, each waiting for its item | A million users who mostly wait. **The memory is the number to look at** | An async function and `Task.whenAll`; a goroutine; `tokio::spawn`. Tokio's channel has one receiver, so Rust takes `async-channel` where many receive |
| `tree` | A task starts ten, each of which starts ten, down to COUNT leaves | Known as [skynet](https://github.com/atemerev/skynet), on which people have compared schedulers since 2016: tasks that start tasks | Go's function is that repository's, not a character changed; its program for Rust is of a library that is no more, so Rust's is ours |
| `call` | An async function that never waits, awaited in the task that calls it | Most calls of async functions find their answer there already. It should cost what a call costs | **Go has no such functions**: its program is a plain call, and is the floor |
| `group` | COUNT tasks, of which a thousand run at once at most | A crawler, a queue of mails: many to do, few at a time | `TaskGroup(1000)`; a channel of a thousand places and a `WaitGroup`; `JoinSet` |
| `when-any` | COUNT tasks that end one after another, the first to end taken each time | The first answer of several. Where a wait for the first looks at all of them, COUNT of them cost COUNT × COUNT | `Task.whenAny`; Go has no call for it, each goroutine hands its answer on; `JoinSet::join_next` |

### Channels

| Operation | What it does | Why it is here | SG, Go, Rust, and what to know |
|---|---|---|---|
| `ping-pong` | COUNT pairs of tasks, of which one asks and the other answers | A task woken by another, the commonest event in a program of tasks. One pair cannot use two cores; hundreds can | `Channel`; `chan`; `tokio::sync::mpsc`; room for one |
| `stream` | One task sends numbers to another, through a channel with room for COUNT | A reader and a worker. With room for 100 a task sleeps seldom, with room for three again and again | The same |
| `many-senders` | COUNT tasks send to one | Many who write one log or one connection | The same, room for 100 |
| `workers` | One task sends jobs, COUNT tasks take them from one channel | The pool of workers every service has | Rust takes `async-channel`, since Tokio's channel has one receiver |
| `select` | One task receives from two channels at once, each with room for COUNT | Work, or the word to stop, whichever comes | `select`; `select`; `tokio::select!` |

### The clock

| Operation | What it does | Why it is here | SG, Go, Rust, and what to know |
|---|---|---|---|
| `delay-many` | COUNT tasks that wait two seconds, all at the same time | A timer for each connection. The time cannot be under two seconds: **the time of the processor and the memory are the numbers to look at** | `Task.delay`; `time.Sleep`; `tokio::time::sleep`. Done once, whatever it takes |
| `delay-short` | COUNT tasks that each wait a millisecond, ROUNDS times | How much later than asked a task is woken | The same. Tokio's clock counts in milliseconds and rounds up, as its documentation says, so a wait of one takes up to two |
| `timeout` | `ping-pong`, each answer waited for a second at most, which none takes | Every request of a careful program has a limit, and nearly none is reached: a timer set and taken back each time | `CancellationSource.after`; `context.WithTimeout`; `tokio::time::timeout` |
| `cancel` | COUNT tasks that would wait an hour, cancelled together | A server that stops, a user who leaves | `CancellationSource`; `context.WithCancel`; `CancellationToken` of `tokio-util` |

### Shared values

| Operation | What it does | Why it is here | SG, Go, Rust, and what to know |
|---|---|---|---|
| `lock-alone` | A lock nobody else wants, taken and let go | What a lock costs when all is well, which is nearly always | `shared locked` and `lock`; `sync.Mutex`; `Mutex` |
| `lock-shared` | COUNT tasks add to one total under a lock | What it costs when all want it at once, for a moment each | The same |
| `lock-work` | COUNT tasks work for a moment, then take one lock and work as long on the number under it | How most locks are used: something is worked out, then put with what the others found. `lock-shared` takes its lock again at once, so it cannot tell how a lock does that is free for a moment between two takings, where one that waits looks too often or too late | The same as `lock-shared`. The work is 25 steps of `mixed`, 50 to 75 nanoseconds. Each needs the one before, so no compiler can take it out from under the lock. **Added after numbers were seen**, see [below](#changed-since) |
| `lock-map` | COUNT tasks look sessions up in one map of 100,000; every tenth time one is changed | The table every service has | **Favours Go and Rust in what they may do**: they take a lock that lets readers in together (`sync.RWMutex`, `RwLock`), as their people would; SG has one kind of lock |
| `atomic-shared` | COUNT tasks add to one atomic number | Counters | `shared atomic`; `atomic.Int64`; `AtomicI64`. **Favours Rust**, which makes everyone write an order, and for a counter people write `Relaxed`; SG's call with no order written keeps the strictest, as Go's only one does |
| `lock-when` | A list with room for COUNT under a lock; one puts numbers in and waits while it is full, the other takes them out and waits while it is empty | Waiting for a value to become something, without a channel | `lock … when`; `sync.Cond`; `Condvar`, on threads that may be held (`spawn_blocking`) |
| `await-when` | The same list between two tasks that give their threads back while they wait | The same wait in a service, where a thread held is a thread the others miss | `await lock … when` in async functions; Go's program is that of `lock-when`, since a goroutine always gives its thread back; a `Mutex` and `tokio::sync::Notify`, as Tokio's documentation makes a channel of them. **Added after numbers were seen**, see [below](#changed-since) |

`mixed`, SplitMix64 over a place, makes the numbers and the work, so they are the same in every language.

## The two programs

**`summary`** tells what [`core summary`](../core/README.md#the-two-programs) tells of the same log of 1 GB, but on
every core: one task reads pieces of 4 MB that end where a line does, a worker for each core counts the lines of the
pieces it takes, and the maps are put together at the end. It asks whether work that is worth sharing out gets quicker
by as much as there are cores, with maps, lists and texts made on all of them at once, which is hard on an allocator. SG
has workers on a channel of its own; Go has goroutines on a channel; Rust has `rayon` (`par_bridge`), which its people
take for this and not Tokio.

**`service`** is asked at a steady rate, whether the requests before have been answered or not, as users ask. A request
finds its session in a map under a lock, waits a millisecond for a store that is not there, with a limit of a second on the
wait, and answers. It has two kinds:

| Kind | Which requests compute | Why |
|---|---|---|
| `long` | each tenth, about 5 ms | One request that computes must not hold up the nine that do not. SG gives the work to another thread with `Task.run` and Rust with `spawn_blocking`, as their documentation asks; Go does it where it is, as its scheduler takes a long one off its thread by itself |
| `short` | every one, about 0.2 ms, where it runs | What most requests are: too short to hand over, long enough to be in the way |

What counts here is not how fast the program ends, which the rate decides, but **how long a user waits**: the middle
answer, the one 99 of 100 are quicker than, the one 999 of 1000 are, and the longest; and what that costs of the
processor and of memory. An answer is timed from the moment its request should have come, so a program that falls behind
cannot hide it by asking later. It is measured apart, by [`service.py`](../service.py), five seconds at each rate, five
rounds (choice 4095):

| | `long` | `short` |
|---|---|---|
| First input | 20,000 a second: ten cores' work | 40,000 a second: eight cores' work |
| Second input, a quiet hour | 3,000 a second | 4,000 a second |
| Second input, nearly full | 25,000 a second: twelve and a half cores' work | 56,000 a second: eleven cores' work |

The rates are for the Mac they are measured on, which has twelve fast cores and four slow ones. On Linux, a virtual machine of eight
processors on that Mac, they are six tenths of these (choice 4125): 12,000 and 24,000 a second first, then 1800 and 2400, 15,000 and
33,600. They were chosen before the service was measured there; while SG was being mended it was asked there at 20,000 a second in
`short`, which is none of them. The one who asks is a
task of the same program, so that no network stands between; what the network adds belongs to the module that has it.

## The builds

SG has one, `sg build --release`, and Go one, `go build`. Rust has two, each also [tuned](../../benchmarks/method.md):
as it comes, with Tokio and the locks and maps of the standard library, and `Rust fast`, with `parking_lot`, `foldhash`
and `mimalloc`, the lock, the hash and the allocator people turn on for speed. All of them count (choice 4094).

The work of the Rust programs runs in a task of Tokio's, not in `main` itself: what `main` awaits runs on a thread outside
the workers, which makes each of its waits slower, and nobody would want that measured.

## Left out

- **A number of threads set by hand**, a scheduler of one thread, `LocalSet`, `GOMAXPROCS`, and turns given away
  (`yield_now`, `runtime.Gosched`): each makes one case quicker and another slower.
- **Several receivers of every message** (`broadcast`, `watch`) and a semaphore, which SG has no call for.
- **Files and sockets**, which belong to the modules that have them.

## Running

```sh
python3 trials/measure.py tasks            # checked, then measured
python3 trials/measure.py tasks --closing  # the second inputs
python3 trials/measure.py tasks --check    # only that every build prints the same
python3 trials/service.py                  # the service asked at a steady rate; --closing, --check
python3 trials/measure.py --linux tasks    # on Linux, in a container (podman); service.py takes --linux too
```

## Changed since

**Two operations were added when numbers were known.** The first is `await-when`, on 24 December 2026 (choice
[4132](../../design/decisions/2026-12-24.md#a-list-waited-for-by-tasks)). `lock-when` holds a thread for each of its two in SG and in Rust,
while Go's goroutines give theirs back, and SG was behind Go in it on servers with Linux. The other way of SG had been timed there
against Go's program: with room for 100 it was level with Go or ahead on four servers, with room for 1000 Go was ahead. So
`lock-when` stays as it is and counts as before, and `await-when` stands beside it. It has the first input of `lock-when`, and its second is at the end where Go was
ahead, with room for 5000, which had not been run when it was chosen.

The second is `lock-work`, on 25 December 2026 (choice [4139](../../design/decisions/2026-12-25.md#a-lock-taken-between-pieces-of-work)). A change to
the lock of SG made `lock-shared` and `workers` quicker on servers with Linux, and a program written beside the trial, four tasks that
work for a moment under the lock and as long between, up to 1.45 times slower on two kinds of Xeon. No operation here showed that. The change
was not merged, and this case came in, which does show it: 1.14 to 1.25 times on three machines of one of the two kinds. What was known of its numbers is how two builds of SG did against each other; no program of Go or
Rust had been run. The first input is the case that got slower, and the second has 64 tasks, which had not been run.

The other programs and the measured inputs: nothing. Sixteen times a second input, on 24 and 25 December 2026, because the old ones were run before SG was
mended for the last time, and a second input is there to show a case nobody looked at. Those in their place had not been run when they were chosen.

| Operation | Second input before | Now | Choice |
|---|---|---|---|
| `lock-when` | room for 1 | room for 2 | [4113](../../design/decisions/2026-12-24.md#the-clock-is-left-asleep) |
| `group` | 1000 tasks | 2000 tasks | [4115](../../design/decisions/2026-12-24.md#a-word-that-is-read-not-written) |
| `stream`, `select` | room for 1 | room for 3 | [4123](../../design/decisions/2026-12-24.md#an-item-goes-to-the-one-that-waits) |
| `ping-pong`, `timeout` | 1000 pairs | 400 pairs | [4123](../../design/decisions/2026-12-24.md#an-item-goes-to-the-one-that-waits) |
| `many-senders`, `workers` | 1000 tasks | 400 tasks | [4123](../../design/decisions/2026-12-24.md#an-item-goes-to-the-one-that-waits) |
| `summary` | 2,000,000 long paths | 300 pages, 3,000,000 visitors | [4135](../../design/decisions/2026-12-24.md#a-table-begins-with-a-quick-hash) |
| `timeout` | 400 pairs | 10,000 pairs | [4138](../../design/decisions/2026-12-25.md#each-thread-keeps-its-own-limits-of-time) |
| `start-many` | 1000 tasks | 10,000 tasks | [4331](../../design/decisions/2026-12-25.md#four-second-inputs-nobody-has-run) |
| `group` | 2000 tasks | 10,000 tasks | [4331](../../design/decisions/2026-12-25.md#four-second-inputs-nobody-has-run) |
| `when-any` | 10 tasks | 3 tasks | [4331](../../design/decisions/2026-12-25.md#four-second-inputs-nobody-has-run) |
| `timeout` | 10,000 pairs | 3000 pairs | [4331](../../design/decisions/2026-12-25.md#four-second-inputs-nobody-has-run) |
| `service long`, a quiet hour | 2,000 a second | 3,000 a second | [4133](../../design/decisions/2026-12-24.md#one-that-is-waited-for-behind-others-that-are) |
| `service long`, nearly full | 24,000 a second | 25,000 a second | [4133](../../design/decisions/2026-12-24.md#one-that-is-waited-for-behind-others-that-are) |
