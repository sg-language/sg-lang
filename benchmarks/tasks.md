# Tasks against Go and Rust

Tasks, channels, the clock and values shared between tasks: the 23 ordinary operations and the two programs of
[`trials/tasks`](../trials/tasks/README.md), in SG, Go and Rust with Tokio, and the sieve of
[a public benchmark](../trials/public/README.md), whose Go and Rust are not ours. Those pages say of each case why it is there,
what it calls in each language and whom that favours; [How it is measured](method.md) has the rules, and
[every number of these runs](tasks-numbers.md) has a page of its own.

| On the line, first input / second, of 25 | Time | Processor | Memory |
|---|---:|---:|---:|
| Xeon 6975P | 20 / 21 | 20 / 18 | 8 / 11 |
| EPYC 9V74 | 21 / 20 | 19 / 18 | 8 / 10 |
| Neoverse N2 | 20 / 20 | 19 / 19 | 9 / 11 |
| Neoverse V3 | 20 / 20 | 19 / 19 | 11 / 11 |
| Mac, M3 Max | 22 / 20 | 20 / 21 | 19 / 19 |

A case is on [the line](method.md#the-rival-and-the-yardstick) where SG is within 5% of the best build of Go or Rust, or better; each cell says it for the first input
and for the second, which nothing was mended for. Most cases past it in memory are programs of 2 to 4 MB that
hold 0.1 to 0.8 MB more; the ones with more are [below](#where-sg-is-past-the-line).

**Taken** on 25 December 2026, SG at `e4e0fefb`. The first four are servers GitHub runs its jobs on, of 4 processors and 16 GB each, virtual and shared with others:
Ubuntu 24.04, GCC 13.3.0; Linux counts first ([4126](../design/decisions/2026-12-24.md#measured-on-linux)). The Mac is an Apple M3 Max with 48 GB, macOS 27.2.1, on mains power,
an editor and an idle virtual machine open: Apple clang 21.0.0. Go is 1.27.4 and Rust 1.99.1 on all. One round to warm up and ten that count, the builds in an order drawn anew for each round;
the median is taken. Every build printed the same, byte for byte, before anything was timed. The ten runs of SG lay further apart than 10% of
their median in 4 to 8 of the 25 cases on the servers with the first input and in 8 to 12 with the second, and in 9 and 8 on the Mac. Windows is not measured yet.

**Since 30 December 2026** a task called without `await` runs beside its caller
([choice 4547](../design/decisions/2026-12-30.md#a-task-called-without-await-runs-beside-its-caller)); until then it ran on its caller until it
first waited, which is how the tables below were taken. They are taken again with the rest when the last module has been through
([4141](../design/decisions/2026-12-25.md#the-tasks-are-closed)). Six cases moved with the choice, and none of them went past the line; the others are within 5% of what they were, but `run`, a case of 4 ms
(1.00 to 1.50 of its time), `lock-work` on one of the Neoverses (1.12) and `atomic-shared` (0.92 to 0.98).
SG just before the choice (`782e9144`) and with it (`40e39481`), in turn with Go and Rust: the first input, eight rounds, the median, on four servers of
GitHub with 4 processors each (EPYC 7763, Xeon 6973P-C and two Neoverse N2, so not the four of the tables; the Mac was not run again). A cell is the lowest and the highest
of the four, in time · time of the processor · memory:

| Case | With the choice, as a part of before | SG to the best of Go or Rust, before | With the choice |
|---|---:|---:|---:|
| `start-many` | 1.70 to 1.92 · 2.06 to 2.48 · 1.00 | 0.28 to 0.51 · 0.13 to 0.32 · 1.22 to 1.33 | 0.50 to 0.93 · 0.33 to 0.63 · 1.21 to 1.33 |
| `tree` | 1.50 to 1.93 · 5.80 to 6.87 · 14.2 to 15.5 | 0.14 to 0.21 · 0.04 to 0.06 · 0.03 | 0.28 to 0.34 · 0.26 to 0.34 · 0.40 to 0.43 |
| `group` | 1.32 to 1.58 · 1.49 to 2.05 · 0.98 to 1.02 | 0.37 to 0.56 · 0.19 to 0.42 · 0.72 to 0.81 | 0.53 to 0.76 · 0.39 to 0.65 · 0.73 to 0.81 |
| `when-any` | 1.40 to 1.62 · 2.00 to 2.36 · 1.01 to 1.06 | 0.39 to 0.53 · 0.14 to 0.18 · 0.57 to 0.62 | 0.60 to 0.85 · 0.28 to 0.42 · 0.60 to 0.62 |
| `cancel` | 0.68 to 0.93 · 1.07 to 1.29 · 1.03 to 1.04 | 0.37 to 0.48 · 0.25 to 0.29 · 0.55 | 0.33 to 0.39 · 0.29 to 0.34 · 0.56 to 0.57 |
| `delay-many` | 1.00 to 1.01 · 1.26 to 1.32 · 1.00 | 1.01 to 1.03 · 0.51 to 0.57 · 1.04 | 1.02 to 1.03 · 0.66 to 0.74 · 1.04 |

A task that is started and awaited later was run at once by the thread that called it, and is now left where any thread may take it; the caller
takes it back itself if nobody has when it awaits it. That costs most in `tree`: its million tasks ran one inside the other on one thread, in 0.45 to 0.65 s
with 3 MB, and now keep all four processors at work for 0.72 to 1.16 s with 38 to 42 MB (Go 3.4 to 4.6 s and 234 to 249 MB, the better Rust 2.2 to 3.7 s and 96 to 98 MB).
In `cancel` the token is cancelled as soon as the tasks are called, in all three languages: a task of SG may now find it cancelled before it has begun to wait, as a goroutine
or a task of Tokio may, where every one had set its clock by then.

Each cell of the next two tables is SG divided by the best build of Go or Rust, in **time · time of the processor · memory**: below 1 SG is
better, in bold it is past the line. The best is looked for in each measure by itself, so a row can hold SG to three
different builds.

## The first input

| Case | Xeon 6975P | EPYC 9V74 | Neoverse N2 | Neoverse V3 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| `run` | 0.55 · 0.67 · 0.65 | **1.09** · **1.73** · 0.66 | **2.23** · **3.53** · 0.80 | **2.60** · **4.22** · 0.79 | **1.59** · **1.91** · 0.86 |
| `run-all` | 1.03 · 1.01 · 0.78 | 1.00 · 0.99 · 0.80 | 1.03 · 1.01 · 0.89 | 1.03 · 1.01 · 0.91 | 1.00 · 1.01 · **1.10** |
| `start-many` | 0.33 · 0.21 · **1.24** | 0.32 · 0.14 · **1.28** | 0.38 · 0.23 · **1.33** | 0.51 · 0.31 · **1.32** | 0.19 · 0.04 · **1.24** |
| `tree` | 0.17 · 0.04 · 0.03 | 0.19 · 0.05 · 0.03 | 0.20 · 0.05 · 0.03 | 0.21 · 0.05 · 0.03 | 0.30 · 0.03 · 0.03 |
| `call` | 1.00 · 1.00 · **1.24** | 1.00 · 1.00 · **1.15** | 1.05 · 1.04 · **1.14** | **1.17** · **1.17** · **1.06** | **1.09** · **1.09** · 0.81 |
| `group` | 0.48 · 0.33 · 0.75 | 0.38 · 0.19 · 0.74 | 0.55 · 0.42 · 0.79 | 0.60 · 0.49 · 0.79 | 0.17 · 0.09 · 0.91 |
| `when-any` | 0.41 · 0.13 · 0.90 | 0.45 · 0.16 · 0.92 | 0.51 · 0.17 · 0.98 | 0.54 · 0.18 · 1.00 | 0.24 · 0.05 · 0.94 |
| `ping-pong` | 0.50 · 0.44 · **1.30** | 0.41 · 0.36 · **1.27** | 0.57 · 0.52 · **1.09** | 0.55 · 0.51 · **1.12** | 0.45 · 0.27 · 0.88 |
| `stream` | 1.05 · 0.94 · **1.32** | 0.68 · 0.62 · **1.24** | 0.60 · 0.56 · **1.11** | 0.62 · 0.59 · **1.11** | 0.35 · 0.25 · 0.85 |
| `many-senders` | 0.96 · 0.77 · **1.27** | 0.70 · 0.58 · **1.20** | 0.47 · 0.40 · **1.09** | 0.46 · 0.37 · 1.05 | 0.15 · 0.07 · 0.90 |
| `workers` | **2.27** · **3.50** · **1.26** | 0.81 · 0.72 · **1.20** | 0.50 · 0.45 · **1.11** | 0.49 · 0.45 · **1.06** | 0.20 · 0.15 · 0.89 |
| `select` | **1.30** · **1.81** · **1.32** | 0.64 · 0.46 · **1.21** | 0.81 · 0.93 · **1.11** | 0.80 · 0.78 · **1.12** | 0.53 · 0.26 · 0.85 |
| `delay-many` | 1.04 · 0.55 · 1.04 | 1.02 · 0.60 · 1.04 | 1.02 · 0.52 · 1.04 | 1.02 · 0.58 · 1.04 | 0.94 · 0.07 · **1.06** |
| `delay-short` | 1.03 · 0.97 · **1.31** | 1.01 · **1.98** · **1.24** | 1.01 · **2.13** · **1.11** | 1.00 · **2.23** · **1.11** | 1.02 · **1.39** · 0.88 |
| `timeout` | 0.47 · 0.31 · 0.83 | 0.42 · 0.29 · 0.82 | 0.40 · 0.30 · 0.93 | 0.42 · 0.31 · 0.95 | 0.48 · 0.29 · 0.90 |
| `cancel` | 0.42 · 0.25 · 0.54 | 0.49 · 0.31 · 0.54 | 0.45 · 0.28 · 0.56 | 0.49 · 0.29 · 0.55 | 0.20 · 0.10 · **1.11** |
| `lock-alone` | **1.43** · **1.43** · **1.27** | **1.07** · **1.07** · **1.18** | **1.23** · **1.23** · **1.07** | **1.22** · **1.21** · **1.06** | 1.00 · 0.99 · 0.81 |
| `lock-shared` | 0.71 · 0.42 · **1.28** | 0.88 · 0.54 · **1.23** | 0.57 · 0.37 · **1.10** | 0.51 · 0.34 · **1.12** | **1.16** · 0.22 · 0.97 |
| `lock-work` | 0.80 · 0.76 · **1.27** | **1.18** · 1.01 · **1.20** | 0.86 · 0.55 · **1.12** | 0.89 · 0.82 · 1.05 | 0.76 · 0.48 · 0.89 |
| `lock-map` | 0.93 · **1.65** · **1.52** | 0.79 · **1.20** · **1.51** | **1.06** · **1.33** · **1.73** | 0.69 · **1.25** · **1.73** | 0.37 · 0.27 · **1.44** |
| `atomic-shared` | 1.02 · 0.93 · **1.26** | 0.82 · 0.76 · **1.17** | 1.04 · 1.03 · 0.94 | 1.00 · 0.93 · 0.93 | 0.95 · 0.93 · 0.97 |
| `lock-when` | **1.79** · **3.15** · **1.33** | 0.99 · **1.73** · **1.21** | **1.45** · **2.67** · **1.11** | **1.58** · **2.96** · **1.08** | 0.93 · **1.27** · 0.90 |
| `await-when` | **1.16** · 1.05 · **1.26** | 0.87 · 0.78 · **1.21** | 1.04 · 0.98 · **1.06** | **1.07** · 1.01 · **1.11** | 0.64 · 0.44 · 0.88 |
| The log of 1 GB | 1.01 · 1.01 · **1.16** | **1.16** · **1.18** · **1.23** | **1.20** · **1.23** · **1.15** | 1.03 · 1.05 · **1.14** | 1.00 · **1.06** · **1.08** |
| `coro-prime-sieve` | 0.84 · 0.81 · **1.20** | 0.89 · 0.86 · **1.23** | 0.52 · 0.51 · **1.40** | 0.61 · 0.60 · **1.39** | 0.31 · 0.30 · 1.04 |

## The second input

| Case | Xeon 6975P | EPYC 9V74 | Neoverse N2 | Neoverse V3 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| `run` | 0.48 · 0.58 · 0.65 | **1.10** · **1.50** · 0.67 | **2.07** · **3.20** · 0.80 | **2.71** · **4.35** · 0.77 | **1.64** · **1.86** · 0.87 |
| `run-all` | 1.03 · 1.00 · 0.90 | 1.01 · 0.99 · 0.90 | 1.03 · 1.01 · 1.00 | 1.03 · 1.00 · 1.00 | 1.01 · 1.01 · **1.10** |
| `start-many` | 0.67 · 0.46 · **1.22** | 0.48 · 0.27 · **1.20** | 0.72 · 0.50 · **1.32** | 0.84 · 0.59 · **1.32** | 0.32 · 0.14 · **1.81** |
| `tree` | 0.17 · 0.05 · 0.64 | 0.25 · 0.07 · 0.62 | 0.20 · 0.05 · 0.68 | 0.21 · 0.05 · 0.69 | 0.30 · 0.04 · 0.58 |
| `call` | 1.00 · 1.00 · **1.27** | 1.00 · 1.00 · **1.14** | 1.04 · 1.04 · **1.14** | **1.40** · **1.40** · **1.09** | **1.09** · **1.09** · 0.81 |
| `group` | 0.48 · 0.32 · 0.59 | 0.41 · 0.19 · 0.60 | 0.55 · 0.42 · 0.62 | 0.59 · 0.46 · 0.62 | 0.17 · 0.08 · 1.01 |
| `when-any` | 0.46 · 0.35 · 0.82 | 0.27 · 0.21 · 0.85 | 0.42 · 0.34 · 0.93 | 0.42 · 0.36 · 0.94 | 0.20 · 0.10 · 0.82 |
| `ping-pong` | 0.72 · 0.70 · 1.02 | 0.86 · 0.84 · 1.03 | 0.62 · 0.60 · 0.90 | 0.56 · 0.55 · 0.89 | 0.22 · 0.21 · 0.81 |
| `stream` | 0.67 · 0.60 · **1.33** | 0.51 · 0.45 · **1.28** | 0.62 · 0.58 · 1.05 | 0.59 · 0.55 · **1.12** | 0.33 · 0.22 · 0.85 |
| `many-senders` | 0.43 · 0.42 · 0.93 | 0.50 · 0.48 · 0.88 | 0.11 · 0.11 · 0.95 | 0.13 · 0.14 · 0.96 | 0.06 · 0.03 · 0.94 |
| `workers` | 0.60 · 0.61 · 0.92 | 0.66 · 0.63 · 0.91 | 0.15 · 0.15 · 0.98 | 0.23 · 0.20 · 1.00 | 0.09 · 0.06 · 0.92 |
| `select` | 0.58 · 0.46 · **1.32** | 0.48 · 0.38 · **1.21** | 0.66 · 0.54 · **1.11** | 0.63 · 0.53 · **1.12** | 0.36 · 0.17 · 0.86 |
| `delay-many` | 1.00 · 0.96 · 1.05 | 1.00 · 1.05 · **1.06** | 1.00 · 0.87 · **1.14** | 1.00 · 0.81 · **1.14** | 1.00 · 0.28 · **1.06** |
| `delay-short` | 0.92 · **2.00** · 0.86 | 1.02 · **1.60** · 0.89 | 0.87 · **2.06** · 1.00 | 0.88 · **2.06** · 1.01 | **1.24** · **1.95** · 1.05 |
| `timeout` | 0.22 · 0.18 · **1.07** | 0.31 · 0.27 · **1.15** | 0.19 · 0.17 · **1.13** | 0.19 · 0.16 · **1.12** | 0.12 · 0.12 · 0.78 |
| `cancel` | 0.29 · 0.12 · **1.48** | 0.30 · 0.12 · **1.49** | 0.30 · 0.13 · **1.87** | 0.32 · 0.14 · **1.87** | 0.15 · 0.04 · **1.20** |
| `lock-alone` | **1.43** · **1.43** · **1.27** | **1.07** · **1.07** · **1.15** | **1.23** · **1.23** · **1.13** | **1.22** · **1.21** · **1.10** | 1.00 · 0.99 · 0.82 |
| `lock-shared` | **2.01** · **2.42** · **1.31** | 1.01 · **1.07** · **1.25** | 0.88 · 0.86 · **1.12** | 0.76 · 0.91 · **1.11** | 0.56 · 0.49 · 0.87 |
| `lock-work` | 0.77 · 0.43 · **1.25** | **1.18** · 0.64 · **1.30** | 0.79 · 0.46 · **1.06** | 0.90 · 0.60 · 1.05 | 0.91 · 0.18 · **1.14** |
| `lock-map` | 0.91 · **1.49** · **1.50** | 0.59 · 0.97 · **1.51** | 0.65 · 0.66 · **1.72** | 0.45 · 0.56 · **1.72** | 0.52 · 0.52 · **1.40** |
| `atomic-shared` | 1.05 · **1.06** · **1.31** | **1.14** · **1.11** · **1.20** | **1.10** · **1.08** · **1.09** | 1.01 · 1.01 · **1.12** | 0.94 · 0.93 · 0.87 |
| `lock-when` | **1.97** · **3.37** · **1.33** | 0.92 · **1.59** · **1.20** | **2.33** · **4.26** · **1.12** | **2.53** · **4.70** · **1.12** | **1.08** · **1.40** · 0.87 |
| `await-when` | **2.29** · **2.64** · **1.30** | **1.09** · **1.17** · **1.19** | **1.15** · **1.61** · **1.14** | **1.08** · **1.50** · **1.10** | 0.31 · 0.21 · 0.90 |
| The log, 3,000,000 visitors | 0.93 · 0.78 · 0.59 | 0.91 · 0.80 · 0.62 | 0.89 · 0.84 · 0.60 | 0.94 · 0.87 · 0.60 | **1.10** · 0.78 · 0.93 |
| `coro-prime-sieve` | 0.75 · 0.74 · **1.30** | 0.82 · 0.81 · **1.30** | 0.55 · 0.55 · **1.42** | 0.58 · 0.57 · **1.43** | 0.29 · 0.29 · 0.83 |

Three cases do the same work in both, since there is nothing to have many of: `run`, `call` and `lock-alone`. Sixteen times a second input was changed while SG was
mended, because the one before had been run, and two operations were added when some numbers were known; [each is named](../trials/tasks/README.md#changed-since).
`start-many`, `group`, `when-any` and `timeout` had not been run with the second inputs they have here. The others had been once, the same morning, on four other servers, and what was
mended between was the memory of the tasks that ended ([4142](../design/decisions/2026-12-25.md#the-blocks-of-ended-tasks-go-round)), for the four that changed; those runs are not on this page.

## How long a service lets its users wait

A service asked at a steady rate, whether the requests before were answered or not, so an answer that comes late counts from the
moment it should have come ([why, and at which rates](../trials/tasks/README.md#the-two-programs)). In `long` each tenth
request computes for about 5 ms, in `short` each computes for about 0.2 ms where it runs. Each cell is **SG · Go · the best
build of Rust**, the answers in milliseconds.

| | Middle | 99% within | 99.9% within | Longest | Processor, s | Memory, MB |
|---|---:|---:|---:|---:|---:|---:|
| Linux, `long`, 12,000 a second | 2.07 · 2.68 · 3.19 | 8.89 · 9.23 · 10.46 | 10.29 · 10.90 · 12.65 | 13.86 · 14.95 · 16.36 | 32.96 · 32.85 · 32.72 | **13.4** · 15.3 · 6.7 |
| Linux, `short`, 24,000 a second | 2.17 · 3.57 · 4.25 | 2.97 · 6.66 · 7.26 | 3.15 · 7.82 · 8.6 | 4.28 · 9.73 · 10.55 | 26.79 · 26.94 · 27.41 | **14.1** · 17.3 · 7.5 |
| Linux, `long`, 1,800 a second | 2.05 · 2.04 · 3.12 | 7.61 · 7.65 · 8.46 | 7.96 · 8.01 · 8.96 | 8.41 · 8.21 · 9.48 | 4.62 · 4.68 · 4.53 | **10.5** · 11.4 · 5.5 |
| Linux, `short`, 2,400 a second | 2.63 · 3.36 · 3.98 | 3.79 · 5.75 · 7 | 5.62 · 8.82 · 8.91 | 6.83 · 12.15 · 12.04 | 7.83 · 8.31 · 8.17 | **10.6** · 12.2 · 5.5 |
| Linux, `long`, 15,000 a second | 2.85 · 68.20 · 4.52 | 63.75 · 180.93 · 87.59 | 68.41 · 251.92 · 114.33 | 75.08 · 305.44 · 157.03 | 40.29 · 40.78 · 40.12 | **13.6** · 24.3 · 9.7 |
| Linux, `short`, 33,600 a second | 2.29 · 7.72 · 7.02 | 3.36 · 16.20 · 14.12 | 4.34 · 20.08 · 16.55 | 6.63 · 27.04 · 20.75 | 36.71 · 37.00 · 36.39 | **16.4** · 19.5 · 9 |
| Mac, `long`, 20,000 a second | 2.00 · 2.02 · 3.14 | 8.02 · 7.98 · 9.25 | 8.20 · 8.47 · 9.79 | 9.31 · 10.51 · 11.02 | 56.22 · 56.17 · 55.92 | **13.7** · 23.7 · 8.2 |
| Mac, `short`, 40,000 a second | 2.08 · 2.56 · 4.43 | 2.77 · 4.24 · 7.75 | 2.94 · 5.01 · 9.08 | 3.49 · 7.17 · 10.64 | 48.05 · 49.27 · 49.17 | **17.3** · 27.5 · 11.4 |
| Mac, `long`, 3,000 a second | 1.77 · 1.76 · 3.07 | 7.50 · 7.52 · 8.95 | 7.74 · 7.73 · 9.46 | **13.12** · 8.01 · 9.71 | 8.03 · 8.20 · 7.97 | **9.1** · 16.2 · 6.5 |
| Mac, `short`, 4,000 a second | 2.21 · 2.55 · 3.73 | 5.69 · 7.80 · 9.64 | 10.40 · 12.62 · 14.85 | 12.20 · 15.70 · 17.45 | 8.25 · 8.76 · 7.9 | **10.0** · 19.0 · 6.5 |
| Mac, `long`, 25,000 a second | 2.02 · 5.01 · 3.2 | 11.44 · 29.25 · 11.91 | 18.08 · 41.04 · 57.13 | **72.79** · 52.77 · 239.85 | 73.56 · 73.52 · 73.49 | **15.1** · 26.7 · 10.8 |
| Mac, `short`, 56,000 a second | 2.29 · 3.53 · 5.57 | 3.89 · 8.54 · 10.85 | 5.17 · 11.98 · 13.38 | 14.56 · 19.47 · 16.76 | 66.82 · 67.25 · 66.46 | **27.1** · 32.2 · 12.8 |

On Linux SG's answers come within 2% of the best of the others, or sooner, at every rate and in every measure, and its time of the processor is
within 2% too. On the Mac that holds for all but the longest answer of `long`, one of many thousands: 13.1 ms against 8.0 at 3,000 a second, and 73 against 53
at 25,000. SG holds less memory than Go at every rate, and more than Rust with the allocator of the system.

## Where SG is past the line

In time, or in the time of the processor where that is said:

| Case | What is seen | Why | What is done about it |
|---|---|---|---|
| `lock-when` | 1.79 times Go on the Xeon and 1.45 and 1.58 on the Neoverses with the first input, 1.97, 2.33 and 2.53 with the second, and up to 4.7 times its processor; 0.99 and 0.92 on the EPYC, for 1.6 to 1.7 times the processor | SG holds a thread for each of the two that wait for one list, as Rust does, so what is in the list goes from core to core. The two goroutines of Go take turns on one thread | In async functions `await lock … when` takes turns too: that is `await-when`. A thread that waits already stays back a moment, so that it does not come too early ([4131](../design/decisions/2026-12-24.md#one-that-waits-stays-back)) |
| `await-when` with room for 5000 | 2.29 times Go on the Xeon, 1.08 to 1.15 on the other three; with room for 100 it is 0.87 to 1.16 | Not looked into | Open |
| `run` on the Neoverses | 0.017 to 0.020 s against 0.007 to 0.009 for 20,000 pieces handed over, and three to four times the processor; 1.09 and 1.10 times on the EPYC; on the Mac 0.010 s against 0.006. Ahead on the Xeon | A thread that wakes and one that goes to sleep read the clock, by which SG tells brief tasks from long ones ([4129](../design/decisions/2026-12-24.md#brief-tasks)): a quarter of a microsecond a piece. The rest was not looked into | Left: some 0.4 µs for each piece of work |
| `lock-alone` | 1.43 on the Xeon, 1.22 and 1.23 on the Neoverses, 1.07 on the EPYC | Not found for these processors | Open |
| `lock-shared` with two tasks | 2.01 on the Xeon, 1.01 on the EPYC, 0.76 and 0.88 on the Neoverses. With sixteen it is 0.51 to 0.88, and 1.16 on the Mac for a fifth of the processor | Two threads that take one lock again at once: the one that waits looks at it too often, and the line of the cache goes to and fro | A wait that looks later made this quicker, and `lock-work` 1.2 times slower on a Xeon, so it was left out ([4140](../design/decisions/2026-12-25.md#a-lock-taken-between-pieces-of-work)) |
| `workers` and `select` on the Xeon, first input | 2.27 and 1.30, for 3.5 and 1.8 times the processor | For `workers`, the lock of the channel, as in `lock-shared`; `select` was not looked into. On the other three servers, and with the second input on all four, both are ahead | Left with the above |
| `lock-work` on the EPYC | 1.18 times Rust with `parking_lot` with both inputs, for no more of the processor | Not looked into | Open |
| The log of 1 GB | 1.16 on the EPYC and 1.20 on the Neoverse N2, 1.01 and 1.03 on the others; 0.89 to 0.94 with the second input, and there 1.10 on the Mac, for 0.78 of the processor | SG's maps keep the order in which keys were added, so what is found is a place in a list and then the entry there, as in [the core](core.md#where-sg-is-past-the-line) | Kept. Going over a map is the quicker for it |
| `call`, `atomic-shared` | `call` 1.17 on the Neoverse V3, where the same work took 1.40 as the second input, and 1.09 on the Mac; `atomic-shared` 1.10 and 1.14 on the Neoverse N2 and the EPYC with the second | Go has no async functions, so its `call` is a plain call. What a Neoverse V3 makes of SG's was not looked into, nor `atomic-shared` | Left |
| `delay-short`, the processor | 0.97 to 2.23 times with the first input, 0.005 to 0.009 s in a run of 0.3; 1.60 to 2.06 times with the second. On the Mac a thousand tasks also take 1.24 times Go's time | Not looked into. On the servers the time on the clock is Go's within 3%, or better, and Tokio rounds a wait of one millisecond up to two | Left |
| `lock-map`, the processor | 1.20 to 1.65 times with the first input, for 0.69 to 1.06 of the time; with the second 1.49 on the Xeon and 0.56 to 0.97 on the others | Go's lock lets readers in together, SG has one kind of lock | Left |

In memory, where it is more than a few hundred KB:

| Case | What is seen | Why |
|---|---|---|
| `start-many` | A million tasks alive hold 391 MB; Rust with `mimalloc` 294 to 316, as it comes 427 to 438, Go 2636 to 2648. Ten thousand hold 9.4 to 9.9 MB against 7.1 to 8.2, and on the Mac 12.1 against 6.7 | About 410 bytes for each task that waits, against 308 to 332. What the rest of the ten thousand is was not looked into |
| `cancel` with 100 tasks | 4.7 to 5.2 MB against 2.5 to 3.5. With 100,000 SG holds half of what the others do on Linux | Not looked into |
| `timeout` with 3000 pairs | 12.6 to 13.0 MB against 11.2 to 12.2 | Each thread keeps its own limits of time ([4136](../design/decisions/2026-12-25.md#each-thread-keeps-its-own-limits-of-time)). How much of it that is was not measured |
| The log of 1 GB | 168 to 173 MB against 141 to 148; with the second input 847 to 900 against 1417 and more | The maps of each worker, which hold their entries in a list beside the table |
| `coro-prime-sieve`, `lock-map` | 1.1 to 4.0 MB more | Not looked into |
| The service | 1.4 to 2.1 times Rust with the allocator of the system, less than Go | Not looked into further. Rust with `mimalloc`, the allocator SG has in it too, holds more than SG at every rate on Linux, and on the Mac from 12% less to 37% more |

What was slow and could be mended was mended before these runs, for every program and not for a case, and is told with its numbers in the
decisions of [23](../design/decisions/2026-12-23.md), [24](../design/decisions/2026-12-24.md) and [25 December](../design/decisions/2026-12-25.md), 4091 to 4142. What is
open is in [Slower than C](slower-than-c.md#tasks-against-go-and-rust).

**The tasks are closed** with these cases past the line, on 25 December 2026
([choice 4141](../design/decisions/2026-12-25.md#the-tasks-are-closed)): no more is mended for this page alone, and every case is run again, with both
inputs, when the last module has been through.

## Running it again

```sh
python3 trials/measure.py tasks public/coro-prime-sieve            # some 35 minutes
python3 trials/measure.py --closing tasks public/coro-prime-sieve  # the second inputs, as long
python3 trials/service.py                                          # the service, some 7; --linux, --closing
```
