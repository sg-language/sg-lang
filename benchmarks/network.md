# The network against Go and Rust

What a program has the network do: connections and datagrams, a client of HTTP, servers of HTTP/1.1 and of HTTP/2, a server of files, a store that speaks the protocol of Redis, a gateway, and rooms where
all hear what one says; then the same servers while their clients are not good ones. All of it in SG, Go and Rust. The pages of the trials say of each case why it is there, what it calls in each language and whom that favours:
[connections, datagrams and the client](../trials/std/network.md), [HTTP](../trials/server/web/README.md), [files](../trials/server/files/README.md), [the store](../trials/server/resp/README.md), [the gateway](../trials/server/gateway/README.md),
[the rooms](../trials/server/live/README.md) and [clients that are not good ones](../trials/server/trouble.md). [How it is measured](method.md) has the rules, and [every number of these runs](network-numbers.md) has a page of its own.

| On the line, first input / second | Time | Processor | Memory |
|---|---:|---:|---:|
| x86-64, 1 January | 55 of 79 / 31 of 59 | 50 of 78 / 33 of 58 | 67 of 83 / 47 of 61 |
| x86-64 | 54 of 79 / 33 of 59 | 55 of 78 / 35 of 58 | 70 of 83 / 47 of 61 |
| Arm, 1 January | 48 of 79 / 29 of 59 | 55 of 78 / 32 of 58 | 48 of 83 / 37 of 61 |
| Arm | 47 of 79 / 29 of 59 | 49 of 78 / 32 of 58 | 44 of 83 / 39 of 61 |

A case is on [the line](method.md#the-rival-and-the-yardstick) where SG is within 5% of the best build of Go or Rust, or better. Where a case has more than one time, as the middle answer and the slowest of a hundred, it is on the line only
when all of them are. Each cell says it for the first input and for the second.

**The columns of 1 January hold SG to inputs it had not been held to, and those of 2 January do not.** The module was to be closed with the run of 1 January. That run showed what was worth [mending](#what-was-mended), and every case was run again a day later. By then the second inputs had been seen,
and part of the mending was for what they had shown. So both runs stand beside each other: the first says how much holds for an input nothing was mended for, and the second what SG does now.

Beside one of the two languages alone, the first input / the second. The mean is the geometric one of SG's time over that of the best build, over all the cases, by the first of a case's times; it hides what the tables show:

| In time | On the line beside Go | Mean | On the line beside Rust | Mean |
|---|---:|---:|---:|---:|
| x86-64, 1 January | 63 of 79 / 46 of 59 | 0.77 / 0.72 | 67 of 79 / 37 of 59 | 0.81 / 0.96 |
| x86-64 | 64 of 79 / 47 of 59 | 0.74 / 0.71 | 63 of 79 / 39 of 59 | 0.81 / 0.94 |
| Arm, 1 January | 63 of 79 / 47 of 59 | 0.70 / 0.69 | 57 of 79 / 32 of 59 | 0.79 / 0.95 |
| Arm | 60 of 79 / 44 of 59 | 0.73 / 0.76 | 59 of 79 / 36 of 59 | 0.78 / 0.92 |

**Taken** on 1 January 2027, SG at `867f62bc`, and on 2 January, SG at `0c3fb29c`, on servers GitHub runs its jobs on, of 4 processors and 16 GB each, virtual and shared with others: Ubuntu 24.04, glibc 2.39, GCC 13.3.0, Go 1.27.5, Rust 1.99.1. A server has two of the processors and what asks it the other two; `net` has
all four, since its server and its clients are one program. `net` and the clients: one round to warm up and ten that count. The servers: five rounds, `http2-` ten for the first input, of ten seconds each after two that do not count. The builds are in an order drawn anew for each round, and the median is taken.
Every answer was held to its bytes. Neither macOS nor Windows is measured here: a server and what asks it need processors of their own, and macOS has no call for that.

A run was made in parts, and each part got a server of its own, so **a column is not one machine**. The processor of each part:

| Part | x86-64, 1 January | x86-64 | Arm, 1 January | Arm |
|---|---|---|---|---|
| `net` | EPYC 7763 | EPYC 9V74 | Neoverse V3 | Neoverse N2 |
| The client of HTTP, `http-server` | EPYC 9V45 | EPYC 9V74 | Neoverse N2 | Neoverse V3 |
| The server of HTTP, the first input | EPYC 7763 | EPYC 7763 | Neoverse N2 | Neoverse N2 |
| The server of HTTP, the second input | EPYC 7763 | Xeon Platinum 8573C | Neoverse N2 | Neoverse N2 |
| The server of HTTP/2 | Xeon 6973P | EPYC 9V74 | Neoverse V3 | Neoverse N2 |
| The server of files | Xeon 6975P | EPYC 7763 | Neoverse N2 | Neoverse N2 |
| The store, the gateway, the rooms | Xeon Platinum 8573C | Xeon Platinum 8573C | Neoverse V3 | Neoverse N2 |
| HTTP, clients that are not good ones | Xeon 6975P | EPYC 9V74 | Neoverse V3 | Neoverse N2 |
| The store, clients that are not good ones | Xeon Platinum 8573C | Xeon 6975P | Neoverse N2 | Neoverse N2 |
| Clients who reset | EPYC 9V45 | Xeon Platinum 8573C | Neoverse V3 | Neoverse V3 |
| The floods | Xeon 6973P | EPYC 9V74 | Neoverse N2 | Neoverse N2 |

Each cell of the tables is SG divided by the best build of Go or Rust, in **time · time of the processor · memory**: below 1 SG is better, in bold it is past the line. The best is looked for in each measure by itself, so a row can hold SG to three different builds.
Where a case has several times, they stand in this order with `/` between them: how many answers a second, or the middle answer; the slowest of a hundred; the slowest of a thousand. **°** marks a row in which what asks had none of its own processors' time left: SG may do more than was asked of it there.

## The first input

### Connections and datagrams

| Case | x86-64, 1 January | x86-64 | Arm, 1 January | Arm |
|---|---:|---:|---:|---:|
| echo, 64 bytes, async | 0.92 · 0.98 · 0.94 | 0.86 · 0.90 · 0.90 | 0.56 · 0.75 · **1.11** | 0.52 · 0.70 · **1.13** |
| echo, 64 bytes, blocking | **1.06** · **1.17** · 1.03 | 1.02 · **1.09** · 1.01 | **1.09** · 1.00 · **1.28** | 1.05 · 1.00 · **1.28** |
| echo, 4 KB, async | 0.87 · 0.99 · 0.97 | 0.88 · 0.91 · 0.95 | 0.63 · 0.80 · **1.20** | 0.53 · 0.69 · **1.18** |
| echo, 4 KB, blocking | 1.04 · **1.14** · 1.01 | 1.03 · **1.06** · 0.99 | 1.05 · 0.98 · **1.35** | **1.08** · 1.01 · **1.29** |
| echo, 64 KB, async | 0.98 · 0.95 · 1.04 | 0.97 · 0.94 · 1.02 | 0.86 · 0.82 · **1.17** | 0.72 · 0.77 · **1.14** |
| echo, 64 KB, blocking | 1.02 · 1.05 · 1.03 | 1.01 · 1.00 · 0.99 | 1.02 · 1.00 · **1.17** | 1.04 · 1.02 · **1.21** |
| 1,000 connections at once, async | 0.94 · 0.94 · 0.98 | 0.88 · 0.87 · 0.96 | 0.79 · 0.81 · 1.04 | 0.86 · 0.84 · **1.07** |
| 50,000 connections one after another, async | 0.86 · 0.87 · 0.94 | 0.83 · 0.85 · 0.94 | 0.69 · 0.65 · **1.08** | 0.71 · 0.71 · **1.09** |
| 50,000 connections one after another, blocking | 0.79 · 0.77 · 0.93 | 0.76 · 0.74 · 0.88 | 0.73 · 0.74 · **1.11** | 0.59 · 0.56 · **1.09** |
| 1 GB in pieces of 4 KB, async | **2.09** · **1.99** · 0.91 | **1.82** · **1.46** · 0.91 | **2.36** · **2.55** · **1.12** | **2.30** · **2.60** · **1.11** |
| 1 GB in pieces of 4 KB, blocking | **3.53** · **3.61** · 0.92 | **2.96** · **3.18** · 0.88 | **3.95** · **3.76** · 1.03 | **4.06** · **3.65** · 1.00 |
| 1 GB in pieces of 64 KB, async | **1.24** · **1.30** · 0.98 | 1.05 · **1.09** · 0.93 | **1.20** · **1.10** · **1.15** | 1.00 · **1.14** · **1.17** |
| 1 GB in pieces of 64 KB, blocking | 1.05 · 1.03 · 0.93 | 1.02 · 1.00 · 0.89 | **1.06** · 1.02 · **1.09** | **1.07** · 1.02 · **1.07** |
| 1 GB each way at once, async | 0.87 · 0.78 · 0.93 | 0.91 · 0.79 · 0.91 | **1.09** · 0.88 · 1.05 | **1.15** · 0.92 · 1.05 |
| 1 GB each way at once, blocking | **1.09** · **1.10** · 1.00 | 1.05 · **1.08** · 0.98 | 1.01 · 1.05 · **1.18** | 1.05 · **1.08** · **1.18** |
| 100 MB in lines, async | **1.27** · **1.17** · 1.00 | **1.13** · 0.99 · 1.00 | **1.08** · 0.87 · 1.01 | **1.29** · **1.11** · 1.01 |
| 100 MB in lines, blocking | 0.92 · 0.88 · 1.01 | 0.87 · 0.78 · 1.00 | 0.81 · 0.69 · 1.01 | 1.03 · 0.92 · 1.01 |
| datagrams of 64 bytes, async | **1.44** · **1.09** · 0.89 | **1.50** · **1.08** · 0.88 | **1.26** · 0.93 · **1.12** | **1.31** · **1.11** · 1.04 |
| datagrams of 64 bytes, blocking | **1.44** · **1.09** · 0.93 | **1.24** · 1.03 · 0.88 | **1.26** · 1.01 · **1.12** | **1.66** · **1.25** · **1.12** |
| datagrams of 1 KB, async | **1.37** · **1.08** · 0.91 | **1.51** · **1.09** · 0.88 | **1.24** · 0.96 · 1.04 | **1.32** · **1.11** · **1.09** |
| datagrams of 1 KB, blocking | **1.43** · **1.08** · 0.93 | **1.24** · 1.02 · 0.86 | **1.27** · 1.01 · 1.04 | **1.66** · **1.22** · **1.09** |
| datagrams of 8 KB, async | **1.30** · 1.05 · 0.95 | **1.26** · 1.01 · 0.93 | **1.26** · 0.92 · **1.14** | **1.40** · 1.04 · **1.18** |
| datagrams of 8 KB, blocking | **1.30** · 1.03 · 0.95 | **1.16** · 1.03 · 0.93 | **1.22** · 1.02 · **1.16** | **1.54** · **1.13** · **1.15** |
| echo, 64 bytes, each read within 30 s | 0.89 · 0.94 · 0.96 | 0.84 · 0.88 · 0.93 | 0.56 · 0.75 · **1.16** | 0.50 · 0.67 · **1.11** |
| 2 connections, 300,000 steps computed for each message | 1.04 · **1.06** · 0.97 | 1.03 · 1.05 · 0.90 | 1.02 · 1.03 · **1.13** | 1.05 · **1.06** · **1.16** |
| 10,000 silent connections | 0.96 · 0.99 · 0.82 | 0.88 · 1.00 · 0.82 | 0.89 · 0.92 · 0.84 | 0.98 · 0.87 · 0.84 |
| 10,000,000 addresses, read and written | 0.74 · 0.73 · 0.93 | 0.78 · 0.76 · 0.91 | 0.77 · 0.76 · 1.03 | 0.76 · 0.74 · 1.03 |

### A client of HTTP

| Case | x86-64, 1 January | x86-64 | Arm, 1 January | Arm |
|---|---:|---:|---:|---:|
| calls one after another | 0.91 · 0.91 · 0.72 | 0.94 · 0.94 · 0.73 | 0.79 · 0.71 · 0.81 | 0.85 · 0.79 · 0.83 |
| 1,000 tasks over 100 connections | 0.78 · 0.77 · 0.89 | 0.82 · 0.81 · 0.92 | 0.64 · 0.64 · 0.96 | 0.62 · 0.62 · 0.97 |
| orders of 1 KB read and sent on by 16 tasks | 0.70 · 0.69 · 0.66 | 0.71 · 0.70 · 0.66 | 0.53 · 0.52 · 0.74 | 0.46 · 0.46 · 0.74 |
| 1 GB received | **1.13** · 1.05 · 0.68 | **1.19** · **1.06** · 0.66 | **1.08** · **1.07** · 0.68 | **1.11** · **1.09** · 0.77 |
| a file of 1 GB sent | **1.94** · **3.63** · 1.04 | **1.06** · 0.94 · 0.71 | **1.70** · **6.87** · **1.21** | 1.01 · 0.91 · 0.77 |
| 100 tasks on one connection of HTTP/2 | 0.94 · 0.87 · 0.79 | 0.93 · 0.86 · 0.83 | 1.04 · 0.97 · 0.86 | 0.80 · 0.75 · **1.06** |
| 64 tasks, each call within 30 s | 0.76 · 0.76 · 0.58 | 0.81 · 0.79 · 0.58 | 0.54 · 0.54 · 0.64 | 0.53 · 0.52 · 0.62 |
| 5,000 calls a second | 1.00 · 0.95 · 0.77 | 1.00 · 0.98 · 0.76 | 1.00 · 0.83 · 0.87 | 1.00 · 0.76 · **1.12** |

### A server and its clients in one program

| Case | x86-64, 1 January | x86-64 | Arm, 1 January | Arm |
|---|---:|---:|---:|---:|
| `3000`: 3000 | 0.70 · 1.02 · 0.99 | 0.69 · 0.97 · 0.88 | 0.53 · 0.77 · 0.90 | 0.57 · 0.89 · 0.93 |

### A server of HTTP

| Case | x86-64, 1 January | x86-64 | Arm, 1 January | Arm |
|---|---:|---:|---:|---:|
| `ping-50`: 4 bytes back, 50 clients | 1.01 · 1.03 · **1.06** ° | 1.00 · 1.02 · 1.03 ° | 1.00 · 1.02 · **1.19** ° | 1.01 · 1.05 · **1.21** ° |
| `ping-1000`: 4 bytes back, 1,000 clients | 1.05 · **1.12** · 0.52 ° | 1.03 · **1.07** · 0.52 ° | 1.01 · **1.17** · 0.50 ° | 0.99 · **1.10** · 0.50 ° |
| `rate-10`: 10% of what the slowest answers, 100 clients | 1.05 / 1.04 / **1.10** · **1.17** · 0.93 | 1.05 / 0.95 / 1.02 · **1.19** · 0.93 | 1.02 / 0.88 / 0.90 · **1.17** · 1.03 | 1.02 / 1.00 / **1.14** · **1.20** · 1.02 |
| `rate-40`: 40% of what the slowest answers, 100 clients | 1.04 / 1.01 / 1.02 · **1.10** · 0.93 | 1.02 / 0.99 / **1.26** · **1.10** · 0.92 | 1.04 / 1.03 / **1.26** · **1.14** · 0.98 | 1.00 / 0.99 / **1.11** · **1.14** · 1.04 |
| `rate-70`: 70% of what the slowest answers, 100 clients | 1.01 / 1.01 / 1.05 · **1.09** · 0.91 | 1.05 / 1.00 / **1.15** · **1.11** · 0.89 | 1.02 / 0.96 / 1.04 · **1.10** · 1.04 | 1.02 / 1.01 / **1.67** · **1.10** · 1.03 |
| `close`: a connection for each request, 50 at a time | 0.99 · 0.96 · **1.13** ° | 0.99 · 0.96 · **1.10** ° | 1.01 · **1.10** · **1.31** ° | 1.00 · **1.10** · **1.32** ° |
| `json`: orders of 1 KB, a receipt back, 50 clients | 0.90 · 0.90 · **1.23** | 0.88 · 0.88 · **1.20** | **1.09** · **1.09** · **1.40** | 1.05 · 1.05 · **1.40** |
| `upload`: 10 MB sent, its SHA-256 back, 8 clients | **1.15** · **1.18** · 0.71 | **1.15** · **1.19** · 0.68 | **1.11** · **1.11** · 0.71 | **1.12** · **1.13** · 0.75 |
| `form`: 10 fields and a file of 1 MB, in turn, 50 clients | 0.79 · 0.78 · 0.90 | 0.80 · 0.80 · 0.94 | 0.96 · 0.96 · 0.93 | 1.01 · 1.01 · 0.92 |
| `download`: 10 MB back, written 64 KB at a time, 8 clients | 1.03 · 1.04 · 0.52 ° | 1.04 · 1.05 · 0.52 ° | **1.10** · **1.10** · 0.50 | **1.09** · **1.09** · 0.51 |
| `events`: an event each 100 ms, 1,000 clients | **1.56** / **1.43** / **1.30** · **1.40** · 0.62 | **1.62** / **1.42** / **1.36** · **1.41** · 0.62 | **1.87** / **1.82** / 0.90 · **1.35** · 0.63 | **1.97** / **2.03** / **2.28** · **1.33** · 0.63 |
| `https`: 4 bytes back over TLS, connections kept, 50 clients | 1.04 · **1.29** · 0.85 ° | 1.03 · **1.32** · 0.87 ° | 1.01 · **1.12** · 0.92 ° | 1.03 · **1.16** · 0.93 ° |
| `log-file`: a line of the log for each answer, to a file, 50 clients | 0.85 · 0.85 · 0.64 ° | 0.86 · 0.86 · 0.64 ° | 0.99 · 0.98 · 0.66 | 1.04 · 1.04 · 0.66 |
| `log-network`: a line of the log for each answer over a connection, 10,000 requests a second | 0.94 / 0.86 / 0.92 · 0.88 · 0.71 | 0.94 / 0.83 / 0.93 · 0.89 · 0.71 | 0.93 / 0.99 / **1.90** · 0.99 · 0.74 | 0.96 / 0.92 / **1.23** · 1.04 · 0.74 |
| `ramp`: more and more asked for, 4 bytes back | 1.05 / 1.05 · — · 0.49 ° | **1.11** / **1.11** · — · 0.49 | **1.20** / **1.12** · — · 0.49 ° | **1.15** / **1.17** · — · 0.48 ° |
| `idle-1000`: 1,000 silent clients | — · — · 0.60 | — · — · 0.59 | — · — · 0.60 | — · — · 0.60 |
| `idle-10000`: 10,000 silent clients | — · — · 0.45 | — · — · 0.45 | — · — · 0.45 | — · — · 0.45 |
| `idle-100000`: 100,000 silent clients | — · — · 0.43 | — · — · 0.43 | — · — · 0.43 | — · — · 0.43 |

### A server of HTTP/2

| Case | x86-64, 1 January | x86-64 | Arm, 1 January | Arm |
|---|---:|---:|---:|---:|
| `http2-ping-10`: 4 bytes back over HTTP/2, 10 clients with 100 requests at once | 0.94 · 0.94 · **1.11** | 0.93 · 0.93 · **1.06** | 0.97 · 0.97 · **1.20** | 0.87 · 0.87 · **1.21** |
| `http2-rate-10`: 10% of what the slowest answers over HTTP/2, 10 clients with 10 requests at once | 0.99 / 1.03 / 0.95 · **1.07** · **1.10** | **1.06** / 1.04 / 0.60 · **1.17** · **1.10** | **1.06** / 1.05 / 1.02 · **1.26** · **1.30** | 1.05 / 1.02 / 0.93 · **1.20** · **1.29** |
| `http2-rate-40`: 40% of what the slowest answers over HTTP/2, 10 clients with 10 requests at once | 1.00 / 0.99 / 1.05 · **1.20** · **1.11** | **1.07** / 1.02 / **1.18** · **1.19** · **1.11** | 1.03 / 1.03 / 0.98 · **1.29** · **1.34** | **1.07** / **1.10** / 1.02 · **1.29** · **1.32** |
| `http2-rate-70`: 70% of what the slowest answers over HTTP/2, 10 clients with 10 requests at once | 1.04 / 1.03 / 1.02 · **1.18** · **1.15** | 1.01 / 1.03 / 0.93 · **1.17** · **1.16** | 1.01 / 0.96 / 0.97 · **1.28** · **1.34** | **1.06** / 1.05 / 1.05 · **1.23** · **1.38** |
| `http2-page`: the 48 parts of a page at once over HTTP/2, 8 of them of 100 KB, one browser | 0.78 / 0.92 / 0.96 / 0.77 / 0.79 · **1.12** · **2.15** | 0.64 / 0.81 / 0.88 / 0.64 / 0.66 · 0.92 · **1.72** | 0.80 / 0.87 / 0.90 / 0.79 / 0.82 · **1.20** · **2.37** | 0.76 / 0.79 / 0.80 / 0.75 / 0.70 · 1.05 · **2.29** |
| `http2-large`: 1 MB back over HTTP/2, 8 clients with 10 requests at once | 0.97 · 0.97 · **1.76** | 0.76 · 0.76 · **2.00** | 0.78 · 0.78 · **2.30** | **1.28** · **1.28** · **1.97** |
| `http2-headers`: 30 headers over HTTP/2, the same in each request, 10 clients with 100 at once | **1.10** · **1.10** · 0.40 | **1.31** · **1.32** · 0.41 | **1.17** · **1.18** · 0.42 | **1.12** · **1.12** · 0.41 |

### A server of files

| Case | x86-64, 1 January | x86-64 | Arm, 1 January | Arm |
|---|---:|---:|---:|---:|
| `small-50`: 1,000 files of 1 KB, 50 clients | 0.44 · 0.45 · 0.52 | 0.39 · 0.40 · 0.65 | 0.40 · 0.41 · 0.62 | 0.39 · 0.40 · 0.63 |
| `small-1000`: 1,000 files of 1 KB, 1,000 clients | 0.42 · 0.46 · 0.46 | 0.40 · 0.40 · 0.54 | 0.37 · 0.39 · 0.58 | 0.37 · 0.38 · 0.61 |
| `middle-50`: 100 files of 64 KB, 50 clients | 0.64 · 0.66 · 0.25 | 0.59 · 0.59 · 0.29 | 0.47 · 0.48 · 0.25 | 0.47 · 0.49 · 0.27 |
| `middle-1000`: 100 files of 64 KB, 1,000 clients | 0.57 · 0.62 · 0.18 | 0.58 · 0.58 · 0.17 | 0.47 · 0.49 · 0.17 | 0.47 · 0.50 · 0.17 |
| `large-50`: 20 files of 1 MB, 50 clients | **1.15** · 0.60 · 0.25 ° | 0.92 · 0.63 · 0.26 ° | **1.15** · 0.64 · 0.24 ° | **1.17** · 0.69 · 0.24 ° |
| `large-1000`: 20 files of 1 MB, 1,000 clients | **1.13** · 0.57 · 0.10 ° | **1.08** · 0.57 · 0.13 ° | **1.23** · 0.51 · 0.09 ° | **1.25** · 0.52 · 0.10 ° |
| `huge`: a file of 1 GB, one client | 1.01 · 0.84 · 0.80 ° | **1.22** · 0.76 · 0.83 ° | 1.02 · 1.03 · 0.91 ° | 1.02 · 1.03 · 0.92 ° |
| `range`: 4 KB at random places of a file of 1 GB, 50 clients | 0.47 · 0.48 · 0.88 | 0.40 · 0.40 · 0.87 | 0.44 · 0.45 · 0.95 | 0.42 · 0.43 · 1.05 |
| `fresh`: files the client has already, 50 clients | 0.52 · 0.53 · 0.56 | 0.48 · 0.49 · 0.60 | 0.45 · 0.46 · 0.56 | 0.46 · 0.47 · 0.58 |
| `many`: 10,000 files of 4 KB, 50 clients | 0.48 · 0.49 · 0.52 | 0.43 · 0.43 · 0.68 | 0.47 · 0.48 · 0.64 | 0.45 · 0.46 · 0.68 |
| `missing`: files that are not there, 50 clients | 0.43 · 0.44 · 0.58 | 0.39 · 0.40 · 0.61 | 0.35 · 0.37 · 0.63 | 0.36 · 0.37 · 0.61 |

### A store

| Case | x86-64, 1 January | x86-64 | Arm, 1 January | Arm |
|---|---:|---:|---:|---:|
| `store-1`: values of 64 bytes, one in ten written anew, 1 client | 1.00 / 1.00 / 1.02 · 1.04 · **1.10** | 0.99 / 0.98 / 1.02 · 1.04 · **1.06** | 1.00 / 1.00 / 0.95 · **1.09** · **1.20** | 0.98 / 1.00 / 0.97 · 1.04 · **1.22** |
| `store-50`: values of 64 bytes, one in ten written anew, 50 clients | 0.89 / 0.91 / 0.77 · 0.92 · **1.15** ° | 0.90 / 0.92 / 0.75 · 0.93 · **1.06** ° | 0.81 / 0.87 / 0.70 · 0.86 · **1.27** ° | 0.79 / 0.83 / 0.74 · 0.83 · **1.24** ° |
| `store-1000`: values of 64 bytes, one in ten written anew, 1,000 clients | 0.95 / **2.51** / 0.60 · 0.95 · **1.07** ° | 0.96 / **1.64** / 0.68 · 0.96 · 1.04 ° | 0.83 / **2.43** / 0.37 · 0.83 · **1.11** ° | 0.91 / **2.41** / 0.46 · 0.92 · **1.09** ° |
| `store-pipeline`: the same, 50 clients with 16 commands on their way on each | 0.98 / 0.98 / 1.00 · 0.81 · **1.07** ° | 0.99 / 0.99 / 1.00 · 0.80 · 1.05 ° | 0.97 / 0.97 / 1.01 · 0.87 · **1.20** ° | 1.00 / 0.99 / 1.04 · 0.88 · **1.27** ° |
| `store-4k`: values of 4 KB, 50 clients | 1.04 / **1.09** / 1.03 · **1.14** · **1.13** ° | 1.04 / **1.09** / 1.04 · **1.15** · **1.11** ° | 1.05 / **1.07** / **1.07** · 0.99 · **1.12** ° | 1.03 / **1.13** / **1.10** · 1.00 · **1.13** ° |
| `store-64k`: values of 64 KB, 50 clients | 0.99 / 0.99 / 0.99 · 0.99 · **1.19** ° | 0.99 / 0.99 / 0.99 · 0.98 · **1.16** ° | 1.00 / 1.00 / 1.00 · 1.01 · **1.17** ° | 1.01 / 1.01 / 1.01 · 1.02 · **1.31** ° |
| `store-idle`: 10,000 silent clients | — · — · 1.02 | — · — · 1.02 | — · — · 1.03 | — · — · 1.03 |

### A gateway

| Case | x86-64, 1 January | x86-64 | Arm, 1 January | Arm |
|---|---:|---:|---:|---:|
| `gateway-small`: 1 KB back, 50 clients | 0.83 · 0.83 · 0.98 | 0.82 · 0.82 · 0.99 | 0.96 · 0.96 · 1.03 | 0.96 · 0.96 · **1.06** |
| `gateway-rate`: 1 KB back, 40% of what the slowest answers, 100 clients | 1.01 / 0.90 / 0.78 · 0.98 · **1.12** | 0.99 / 0.89 / 1.04 · 0.96 · **1.14** | **1.07** / 0.97 / 1.00 · 1.00 · **1.15** | **1.11** / 0.97 / **1.32** · **1.12** · **1.24** |
| `gateway-upload`: 1 MB sent, 8 clients | **1.22** · **1.22** · 0.93 | **1.18** · **1.18** · 0.91 | **1.11** · **1.12** · 0.97 | **1.25** · **1.25** · 0.92 |

### Rooms

| Case | x86-64, 1 January | x86-64 | Arm, 1 January | Arm |
|---|---:|---:|---:|---:|
| `live`: 5,000 listeners in 50 rooms, a message in each every 200 ms | **1.09** / **1.22** / 1.00 · **1.09** · 0.74 | **1.10** / **1.22** / 0.99 · **1.08** · 0.74 | **1.09** / **1.26** / **1.52** · **1.11** · 0.74 | **1.08** / **1.22** / **1.23** · **1.15** · 0.74 |

## The second input

### Connections and datagrams

| Case | x86-64, 1 January | x86-64 | Arm, 1 January | Arm |
|---|---:|---:|---:|---:|
| echo, 1 byte, async | 0.94 · 0.98 · 0.95 | 0.89 · 0.91 · 0.93 | 0.59 · 0.79 · **1.07** | 0.52 · 0.69 · **1.14** |
| echo, 1 byte, blocking | **1.11** · **1.18** · 0.99 | **1.07** · **1.10** · 0.99 | **1.32** · 1.05 · **1.26** | **1.10** · 1.01 · **1.26** |
| echo, 100 KB, async | 1.01 · 0.98 · **1.41** | 1.00 · 0.97 · **1.37** | 0.82 · 0.77 · **1.57** | 0.78 · 0.79 · **1.58** |
| echo, 100 KB, blocking | **1.06** · **1.07** · **1.33** | 1.00 · 1.04 · **1.28** | 1.03 · 0.99 · **1.50** | 1.02 · 1.00 · **1.51** |
| 4,000 connections at once, async | 0.91 · 0.87 · 0.88 | 0.87 · 0.85 · 0.87 | 0.84 · 0.81 · 0.92 | 0.88 · 0.82 · 0.92 |
| 50,000 connections of 16 clients, 4 KB on each, async | 1.05 · 1.01 · 1.03 | 1.02 · 0.98 · 0.99 | 0.86 · 0.87 · **1.21** | 0.81 · 0.83 · **1.16** |
| 50,000 connections of 16 clients, 4 KB on each, blocking | 0.77 · 0.79 · 0.90 | 0.76 · 0.78 · 0.87 | 0.65 · 0.66 · **1.07** | 0.65 · 0.67 · **1.07** |
| 1 GB in pieces of 1,000 bytes, async | **1.68** · 1.05 · 0.91 | **1.64** · **1.09** · 0.88 | **1.78** · **1.22** · **1.11** | **1.55** · **1.16** · **1.09** |
| 1 GB in pieces of 1,000 bytes, blocking | **5.26** · **5.33** · 0.89 | **4.38** · **4.45** · 0.88 | **7.04** · **6.29** · 1.03 | **7.10** · **6.34** · 1.04 |
| 2 MB each way in pieces of 1,000 bytes on each of 64 connections, async | **3.23** · **3.23** · 1.03 | **2.70** · **2.69** · 1.03 | **3.08** · **3.01** · **1.21** | **2.81** · **2.76** · **1.18** |
| 2 MB each way in pieces of 1,000 bytes on each of 64 connections, blocking | **1.61** · **1.41** · **2.62** | **1.59** · **1.39** · **2.49** | **1.76** · **1.28** · **3.44** | **1.57** · **1.25** · **3.30** |
| 100 MB in lines of 10 bytes, async | **1.54** · **1.43** · 1.01 | **1.56** · **1.35** · 1.00 | **1.47** · **1.12** · 1.01 | **1.36** · **1.21** · 1.01 |
| 100 MB in lines of 10 bytes, blocking | 0.92 · 0.88 · 1.01 | 1.03 · 0.89 · 1.00 | 0.86 · 0.69 · 1.01 | 0.94 · 0.85 · 1.01 |
| datagrams of 1,400 bytes from 64 sockets, async | **1.11** · 0.98 · 0.99 | **1.18** · 0.99 · 0.92 | **1.16** · 0.97 · **1.15** | **1.19** · 1.05 · **1.16** |
| datagrams of 1,400 bytes from 64 sockets, blocking | **1.47** · **1.11** · 0.86 | **1.25** · 1.01 · 0.82 | **1.38** · 1.04 · 0.94 | **1.70** · **1.27** · 0.92 |
| 1,000 connections, every other read past its limit | **1.32** · **1.19** · **1.09** | **1.16** · **1.15** · **1.07** | 1.01 · **1.16** · **1.24** | **1.07** · **1.19** · **1.21** |
| 64 connections, 30,000 steps computed for each message | 1.00 · 0.98 · 0.98 | 0.99 · 0.98 · 0.94 | 0.95 · 0.95 · **1.15** | 0.92 · 0.92 · **1.20** |
| 1,000 connections silent after 1 MB | **1.06** · **1.08** · 1.05 | **1.07** · **1.07** · 1.01 | **1.27** · **1.37** · **1.17** | **1.09** · 1.02 · **1.13** |
| 10,000,000 lines, one in four no address | 0.67 · 0.65 · 0.97 | 0.69 · 0.67 · 0.90 | 0.67 · 0.66 · 1.03 | 0.68 · 0.67 · 1.05 |

### A client of HTTP

| Case | x86-64, 1 January | x86-64 | Arm, 1 January | Arm |
|---|---:|---:|---:|---:|
| calls, each with a new connection | 0.84 · 0.87 · 0.74 | 0.76 · 0.77 · 0.76 | 0.81 · 0.80 · 0.86 | 0.73 · 0.75 · 0.87 |
| 64 tasks over as many connections as they need | 0.77 · 0.76 · 0.60 | 0.72 · 0.70 · 0.58 | 0.53 · 0.53 · 0.62 | 0.53 · 0.52 · 0.63 |
| orders of 20 KB read and sent on by 16 tasks, one in four refused | 0.68 · 0.68 · 0.70 | 0.67 · 0.68 · 0.66 | 0.62 · 0.65 · 0.76 | 0.48 · 0.50 · 0.72 |
| 200 MB of a log received compressed | 0.84 · 0.83 · 0.79 | 0.86 · 0.87 · 0.80 | 0.90 · 0.90 · 0.91 | 0.88 · 0.88 · 0.86 |
| 20 files sent as a form, 10 times | 0.59 · 0.14 · 0.61 | 0.56 · 0.09 · 0.60 | 0.71 · 0.08 · 0.67 | 0.92 · 0.10 · 0.65 |
| answers of 1 MB to 10 tasks over HTTP/2 | **1.30** · **1.23** · **1.64** | 0.77 · 0.36 · **1.34** | **1.49** · **1.15** · **1.95** | 0.76 · 0.34 · **1.38** |
| 64 tasks, every other call cut off after 100 ms | 0.99 · 0.87 · 0.63 | 0.99 · 0.74 · 0.62 | 0.99 · 0.69 · 0.68 | 0.99 · 0.74 · 0.65 |
| 5,000 calls a second over TLS | 1.00 · **1.09** · 0.68 | 1.00 · 0.92 · 0.79 | 1.00 · 0.79 · 0.77 | 1.00 · 0.68 · 0.79 |

### A server and its clients in one program

| Case | x86-64, 1 January | x86-64 | Arm, 1 January | Arm |
|---|---:|---:|---:|---:|
| `500`: 500 | **1.56** · **1.40** · **1.30** | **1.38** · **1.30** · **1.22** | **1.24** · **1.21** · **1.33** | 1.03 · **1.20** · **1.25** |

### A server of HTTP

| Case | x86-64, 1 January | x86-64 | Arm, 1 January | Arm |
|---|---:|---:|---:|---:|
| `ping-browser`: the head of a browser (700 bytes), 1 KB back, 200 clients | 1.03 · 1.04 · 0.94 ° | **1.10** · **1.10** · 0.87 | **1.11** · **1.11** · 0.97 | **1.07** · **1.07** · 0.98 |
| `rate-25`: 25% of what the slowest answers, 400 clients | 1.00 / 0.99 / 0.99 · **1.11** · 0.66 | 1.03 / 1.00 / 1.01 · **1.14** · 0.64 | 0.99 / 1.01 / 0.93 · **1.10** · 0.70 | 1.01 / 1.02 / 1.05 · **1.14** · 0.67 |
| `rate-55`: 55% of what the slowest answers, 400 clients | 0.99 / 1.00 / **1.07** · **1.12** · 0.66 | 1.02 / 1.00 / **1.10** · **1.12** · 0.66 | 1.01 / 0.99 / **1.43** · **1.11** · 0.67 | 1.03 / 1.00 / **1.23** · **1.10** · 0.69 |
| `rate-85`: 85% of what the slowest answers, 400 clients | 1.02 / **1.46** / **1.19** · **1.09** · 0.67 | 1.03 / **1.30** / **1.45** · **1.10** · 0.67 | 1.02 / **1.20** / **1.27** · **1.08** · 0.69 | **1.11** / **1.29** / **1.17** · **1.13** · 0.69 |
| `ramp`: more and more asked for, 1 KB back | **1.06** / 1.05 · — · 0.52 ° | **1.20** / **1.19** · — · 0.54 ° | **1.17** / **1.11** · — · 0.57 ° | **1.13** / **1.12** · — · 0.51 ° |
| `close`: 16 requests on each connection, 50 at a time | 1.00 · 1.00 · 0.86 ° | 1.04 · 1.04 · 0.84 ° | **1.12** · **1.12** · 0.93 | **1.13** · **1.14** · 0.96 |
| `json`: orders of 20 KB, a quarter of them broken, 50 clients | **1.44** · **1.44** · **1.19** | **1.41** · **1.41** · 0.93 | **1.78** · **1.78** · **1.28** | **1.57** · **1.57** · 0.99 |
| `upload`: 64 KB in chunks, its length not told, 64 clients | **1.51** · **1.51** · 0.83 | **1.12** · **1.12** · **1.10** | **1.54** · **1.54** · 0.79 | **1.17** · **1.17** · 1.02 |
| `form`: 200 fields beyond ASCII and 20 small files, in turn, 50 clients | 0.88 · 0.89 · **1.34** | **1.10** · **1.11** · **1.29** | 0.99 · 1.01 · **1.48** | 0.99 · 1.02 · **1.48** |
| `download`: 100 pieces of 1 KB, each sent at once, 50 clients | **21.88** · **21.94** · 0.63 | **16.12** · **16.14** · 0.62 | **15.20** · **15.22** · 0.65 | **14.82** · **14.85** · 0.65 |
| `events`: an event of 1 KB each 100 ms, 5,000 clients | **15.27** / **1.69** / **1.21** · **1.36** · 0.68 | **15.70** / **1.44** / 0.95 · **1.45** · 0.68 | **17.15** / **2.17** / **2.26** · **1.61** · 0.69 | **31.80** / **2.45** / **2.07** · **1.55** · 0.69 |
| `https`: 100 KB over TLS, a new handshake after 20 requests, 50 clients | **1.11** · **1.27** · 0.58 ° | **1.26** · 0.98 · 0.83 ° | **1.25** · **1.27** · 0.57 ° | **1.18** · 0.98 · 0.84 ° |
| `idle-uploads`: 1,000 silent clients that each sent 1 MB before | — · — · **2.18** | — · — · **2.12** | — · — · **2.20** | — · — · **2.14** |
| `idle-slow`: 10,000 silent clients that each sent 700 bytes in four seconds before | — · — · 0.59 | — · — · 0.59 | — · — · 0.60 | — · — · 0.60 |
| `log-file`: a line of the log for each answer, 1 KB of text in it, to a file, 50 clients | 0.93 · 0.93 · 0.62 | 0.99 · 0.99 · 0.59 | **1.07** · **1.08** · 0.61 | **1.12** · **1.15** · 0.61 |
| `log-network`: the same over a connection, 10,000 requests a second | 0.97 / 0.91 / **1.12** · 0.94 · 1.00 | **1.07** / 1.04 / **2.13** · **1.08** · 0.97 | **1.06** / 1.02 / **1.83** · **1.14** · **1.07** | 1.05 / 1.02 / **1.72** · **1.15** · 1.04 |

### A server of HTTP/2

| Case | x86-64, 1 January | x86-64 | Arm, 1 January | Arm |
|---|---:|---:|---:|---:|
| `http2-ping-100`: 4 bytes back over HTTP/2, 100 clients with one request at a time | 1.00 · 1.00 · 0.85 | 0.91 · 0.91 · 0.85 ° | **1.06** · 1.05 · 0.91 | 1.02 · 1.02 · 0.92 |
| `http2-rate-25`: 25% of what the slowest answers over HTTP/2, over TLS, 40 clients with 10 requests at once | 0.99 / 0.97 / **1.62** · **1.15** · 0.83 | 1.02 / 1.01 / **1.39** · **1.06** · 0.82 | **1.11** / 1.04 / 0.65 · **1.15** · 0.93 | 1.04 / 1.04 / **1.32** · **1.13** · 0.94 |
| `http2-rate-55`: 55% of what the slowest answers over HTTP/2, over TLS, 40 clients with 10 requests at once | 1.04 / 0.97 / 0.97 · **1.16** · 0.84 | 0.99 / 1.03 / 1.01 · 1.01 · 0.86 | 1.05 / **1.07** / **1.34** · **1.21** · 0.96 | 1.04 / 1.00 / **1.25** · **1.13** · 0.96 |
| `http2-rate-85`: 85% of what the slowest answers over HTTP/2, over TLS, 40 clients with 10 requests at once | **1.06** / 1.04 / 1.01 · **1.13** · 0.86 | 1.05 / 1.04 / 0.97 · **1.12** · 0.87 | **1.09** / **1.06** / **1.13** · **1.17** · 0.98 | 1.01 / 1.01 / **1.08** · **1.10** · 0.97 |
| `http2-page`: the 48 parts of a page at once over HTTP/2, 8 of them of 100 KB, 200 browsers | **1.09** / 0.71 / 0.79 / 1.02 / 1.04 · **1.16** · **1.14** | 0.73 / 0.49 / 0.65 / 0.69 / 0.86 · 0.74 · **1.54** | 0.92 / 0.66 / 0.66 / 0.95 / 0.87 · 0.97 · **1.12** | **1.06** / 0.67 / 0.77 / 0.97 / 1.03 · **1.14** · **1.25** |
| `http2-large`: 1 MB back over HTTP/2, 8 clients with 100 requests at once and windows of 64 KB | 0.92 · 0.93 · **1.94** | 0.62 · 0.61 · **1.73** ° | 0.80 · 0.82 · **2.41** | **1.12** · **1.14** · **2.33** |
| `http2-headers`: 30 headers over HTTP/2, the token and the numbers of a request other ones each time, 10 clients with 100 at once | 0.97 · 0.97 · 0.39 | **1.19** · **1.18** · 0.39 | **1.07** · **1.07** · 0.36 | 0.98 · 0.98 · 0.39 |

### A server of files

| Case | x86-64, 1 January | x86-64 | Arm, 1 January | Arm |
|---|---:|---:|---:|---:|
| `site`: the files of a site, 200 B to 2 MB, 200 clients with the head of a browser | 0.54 · 0.55 · 0.88 | 0.49 · 0.49 · 0.88 | 0.43 · 0.44 · 0.89 | 0.44 · 0.46 · 0.88 |
| `huge`: a file of 1 GB, 8 clients, one of which reads slowly | 1.01 · 0.94 · 0.46 ° | 1.04 · 0.82 · 0.52 ° | 1.00 · 1.03 · 0.52 ° | 1.01 · 1.00 · 0.53 ° |
| `range`: 1 MB after another of a file of 1 GB, 50 clients | **1.09** · 0.63 · 0.26 ° | 0.98 · 0.60 · 0.26 ° | **1.21** · 0.57 · 0.24 ° | **1.14** · 0.58 · 0.24 ° |
| `fresh`: the files of a site, half of them changed since, 50 clients | 0.53 · 0.54 · 0.72 | 0.49 · 0.49 · 0.77 | 0.44 · 0.45 · 0.80 | 0.45 · 0.46 · 0.80 |
| `many`: 10,000 files of 4 KB eight folders deep, 50 clients | 0.50 · 0.51 · 0.59 | 0.44 · 0.44 · 0.65 | 0.46 · 0.47 · 0.67 | 0.46 · 0.47 · 0.65 |
| `missing`: paths that lead out of the folder, and what is looked for by those who want in, 50 clients | 0.48 · 0.49 · 0.64 | 0.48 · 0.50 · 0.73 | 0.44 · 0.45 · 0.75 | 0.45 · 0.46 · 0.75 |

### A store

| Case | x86-64, 1 January | x86-64 | Arm, 1 January | Arm |
|---|---:|---:|---:|---:|
| `store-hot`: values of 1 KB, half of them written anew, all of them of one key in a hundred, 200 clients | 1.00 / **1.14** / **1.11** · 1.04 · **1.08** ° | 0.99 / **1.11** / **1.08** · 1.04 · **1.07** ° | 0.96 / 0.97 / 1.03 · 0.97 · **1.10** ° | 0.93 / 0.93 / 0.82 · 0.93 · **1.11** ° |
| `store-hot-pipeline`: the same with 16 commands on their way on each | 1.00 / 1.00 / 1.00 · 0.85 · **1.43** ° | 1.00 / 1.01 / 1.01 · 0.86 · **1.38** ° | 1.03 / 1.02 / 0.98 · 0.98 · **1.49** ° | 1.00 / 1.00 / 0.99 · 0.93 · **1.50** ° |

### A gateway

| Case | x86-64, 1 January | x86-64 | Arm, 1 January | Arm |
|---|---:|---:|---:|---:|
| `gateway-falls`: 1 MB back over HTTP/2, 8 clients with 10 requests at once, and one of the two servers behind is killed halfway | 0.87 · 0.87 · 0.68 | 0.93 · 0.93 · 0.72 | 0.71 · 0.71 · 0.67 | **1.21** · **1.21** · 0.73 |

### Rooms

| Case | x86-64, 1 January | x86-64 | Arm, 1 January | Arm |
|---|---:|---:|---:|---:|
| `live-deaf`: 5,000 listeners in 50 rooms, messages of 4 KB, and in each room one who never reads | **1.16** / **1.28** / 1.05 · **1.18** · **1.19** | **1.16** / **1.25** / **1.09** · **1.15** · **1.19** | **1.11** / **1.19** / **1.21** · **1.12** · **1.20** | **1.15** / **1.27** / **1.08** · **1.16** · **1.20** |

## Clients that are not good ones

What a server does while its clients break off, crawl, read nothing or send what is no request ([why each](../trials/server/trouble.md)). After every round it must still run, answer a plain client, have no more files open than before and hold no more memory than after the second round, but for a tenth and 2 MB. Each cell is the memory it
held when its clients had gone · the most it held, in MB, on x86-64 / on Arm; **no** is a server that did not stand it, and why. These are of 2 January.

**The servers of HTTP, the first input**

| What the clients do | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web |
|---|---:|---:|---:|---:|---:|
| `answers`: a million clients who ask as they should, 5,000 at once | 6.9 · 66 / 9.4 · 67 | 52.1 · 168 / 893.3 · 921 | 155.3 · 155 / 152.0 · 152 | 127.3 · 129 / 125.6 · 129 | 44.7 · 131 / **no**: 77 MB idle, then 93 |
| `half`: a million clients who close their half and wait for their answers, 10,000 at once | 6.8 · 98 / 8.2 · 97 | 34.9 · 265 / 33.1 · 263 | 39.5 · 41 / 36.4 · 38 | 227.2 · 232 / 224.9 · 230 | 167.8 · 199 / **no**: 88 MB idle, then 107 |
| `split`: 100,000 clients who send and read a byte at a time, 2,000 at once | 6.5 · 30 / 5.9 · 28 | 65.7 · 73 / 52.6 · 72 | 62.3 · 62 / **no**: 50 MB idle, then 63 | 57.8 · 76 / 57.4 · 75 | 39.1 · 71 / 35.7 · 62 |
| `trickle`: 75,000 clients who wait up to 20 ms after each byte, 5,000 at once | 6.4 · 78 / **no**: 7 MB idle, then 18 | 160.8 · 162 / 152.4 · 168 | 102.1 · 102 / 98.7 · 99 | 187.8 · 194 / 183.6 · 191 | **no**: 28 MB idle, then 37 / **no**: 23 MB idle, then 41 |
| `noread`: 10,000 clients who ask for much and read nothing | 7.3 · 279 / 6.9 · 317 | **no**: a plain client had no answer | 191.8 · 192 / 189.6 · 190 | **no**: files left open | **no**: more than 6 GB |
| `fuzz`: a million requests that are not the protocol, 500 at once | 6.0 · 12 / 5.5 · 12 | 49.4 · 49 / 50.1 · 52 | 17.1 · 19 / 17.9 · 20 | 10.7 · 17 / 8.7 · 14 | 25.2 · 29 / 23.8 · 29 |
| `reset`: a million connections reset at a point drawn at random, 100,000 at once | 11.2 · 343 / 7.6 · 331 | 68.3 · 682 / 67.2 · 649 | 108.0 · 114 / 153.8 · 154 | 1882.2 · 4135 / 1880.4 · 3893 | 52.6 · 632 / **no**: 55 MB idle, then 66 |
| `files`: 100,000 clients at once, and 1,024 files a server may have open | **no**: not all served in 60 s | **no**: not all served in 60 s / 35.5 · 42 | **no**: it ended | **no**: not all served in 60 s / 27.9 · 39 | **no**: not all served in 60 s |

**The stores, the first input**

| What the clients do | SG | Go | Rust |
|---|---:|---:|---:|
| `answers`: a million clients who ask as they should, 5,000 at once | 9.9 · 90 / **no**: 16 MB idle, then 21 | 92.1 · 103 / 93.4 · 105 | 43.6 · 47 / 42.6 · 47 |
| `half`: a million clients who close their half and wait for their answers, 10,000 at once | 13.7 · 66 / 15.4 · 65 | **no**: 36 MB idle, then 56 / 27.7 · 139 | 10.0 · 56 / 38.5 · 53 |
| `split`: 100,000 clients who send and read a byte at a time, 2,000 at once | 6.0 · 19 / 7.6 · 19 | 33.2 · 41 / 33.5 · 34 | **no**: a connection was reset / 14.3 · 14 |
| `trickle`: 75,000 clients who wait up to 20 ms after each byte, 5,000 at once | 25.6 · 48 / 24.8 · 48 | 70.8 · 72 / 71.4 · 71 | **no**: a wrong answer / 25.4 · 29 |
| `noread`: 10,000 clients who ask for much and read nothing | 20.7 · 1947 / 16.7 · 1946 | 3993.8 · 5975 / **no**: more than 6 GB | 4612.0 · 5353 / 5006.7 · 5640 |
| `fuzz`: a million requests that are not the protocol, 500 at once | 4.8 · 10 / 4.4 · 11 | 12.5 · 18 / 10.6 · 18 | 7.0 · 7 / 6.3 · 6 |
| `reset`: a million connections reset at a point drawn at random, 100,000 at once | **no**: more than 6 GB | **no**: 442 MB idle, then 1080 / **no**: more than 6 GB | **no**: files left open / 1335.8 · 5869 |
| `files`: 100,000 clients at once, and 1,024 files a server may have open | 5.5 · 14 / 5.2 · 14 | **no**: 12 MB idle, then 18 / 17.6 · 26 | **no**: files left open / **no**: not all served in 60 s |

**The servers of HTTP, the second input**

| What the clients do | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web |
|---|---:|---:|---:|---:|---:|
| `answers`: a million clients who ask as they should, 50,000 at once | 10.0 · 421 / 11.2 · 421 | 184.4 · 1542 / 3379.9 · 3527 | **no**: 950 MB idle, then 1099 / 983.8 · 984 | 1175.3 · 1202 / 1159.3 · 1208 | **no**: 88 MB idle, then 212 / 906.0 · 960 |
| `half`: a million clients who close their half and wait for their answers, 200 at once | 5.7 · 8 / 5.2 · 7 | 14.8 · 16 / 13.9 · 16 | 15.3 · 16 / 14.2 · 14 | 9.3 · 10 / 7.3 · 8 | 19.0 · 21 / 18.6 · 20 |
| `split`: 80,000 clients who send and read a byte at a time, 10,000 at once | 8.8 · 113 / 6.3 · 111 | **no**: 269 MB idle, then 307 / 285.0 · 288 | 191.7 · 192 / 192.0 · 192 | 246.9 · 355 / 251.1 · 354 | 102.2 · 198 / 188.4 · 198 |
| `trickle`: 30,000 clients who wait up to 200 ms after each byte, 10,000 at once | 6.7 · 107 / 6.3 · 108 | 275.9 · 276 / 271.1 · 271 | 155.1 · 155 / 155.9 · 156 | **no**: 164 MB idle, then 215 / **no**: 181 MB idle, then 213 | **no**: 19 MB idle, then 48 / 17.6 · 193 |
| `noread`: 500 clients who ask for much, the store for values of 1 MB, and read nothing | 5.9 · 20 / 5.3 · 19 | **no**: a plain client had no answer / 33.4 · 35 | 20.5 · 21 / 19.9 · 20 | **no**: 174 MB idle, then 395 / 426.4 · 3769 | **no**: 254 MB idle, then 1816 / **no**: more than 6 GB |
| `fuzz`: a million requests that are not the protocol, 5,000 at once | 6.1 · 16 / 5.5 · 15 | 71.5 · 73 / 80.6 · 82 | 21.6 · 23 / 20.7 · 24 | 20.9 · 26 / 17.7 · 25 | 31.5 · 37 / 30.8 · 37 |
| `reset`: a million connections reset at a point drawn at random, 1,000 at once | 8.9 · 117 / 5.9 · 106 | 19.1 · 64 / 19.7 · 82 | 46.3 · 63 / 23.2 · 35 | 303.7 · 398 / 228.1 · 362 | 38.4 · 83 / 36.1 · 90 |
| `files`: 20,000 clients at once, and 256 files a server may have open | 5.7 · 7 / 5.1 · 7 | 14.8 · 18 / 16.4 · 17 | **no**: it ended | 11.7 · 13 / 9.6 · 12 | **no**: not all served in 60 s |

**The stores, the second input**

| What the clients do | SG | Go | Rust |
|---|---:|---:|---:|
| `answers`: a million clients who ask as they should, 50,000 at once | **no**: 18 MB idle, then 22 / 18.3 · 652 | 861.4 · 953 / 840.1 · 948 | 388.3 · 433 / 388.4 · 432 |
| `half`: a million clients who close their half and wait for their answers, 200 at once | 4.8 · 10 / 4.5 · 9 | 10.5 · 13 / 9.8 · 12 | 5.7 · 6 / 4.8 · 5 |
| `split`: 80,000 clients who send and read a byte at a time, 10,000 at once | 9.4 · 66 / 8.3 · 66 | 136.1 · 136 / 126.6 · 127 | 49.2 · 58 / 46.8 · 55 |
| `trickle`: 30,000 clients who wait up to 200 ms after each byte, 10,000 at once | 23.4 · 66 / 23.1 · 66 | 84.6 · 89 / **no**: 85 MB idle, then 127 | 46.8 · 55 / **no**: a wrong answer |
| `noread`: 500 clients who ask for much, the store for values of 1 MB, and read nothing | 37.0 · 511 / 36.5 · 510 | **no**: more than 6 GB | **no**: more than 6 GB |
| `fuzz`: a million requests that are not the protocol, 5,000 at once | 5.2 · 13 / 4.8 · 13 | 16.6 · 22 / 18.1 · 23 | 9.5 · 9 / 8.6 · 9 |
| `reset`: a million connections reset at a point drawn at random, 1,000 at once | 63.4 · 1319 / 58.1 · 633 | 612.3 · 1061 / 941.2 · 1431 | **no**: 362 MB idle, then 417 / 480.4 · 527 |
| `files`: 20,000 clients at once, and 256 files a server may have open | 4.5 · 8 / 4.1 · 8 | 10.9 · 13 / 10.6 · 12 | **no**: files left open |

**What SG does not stand, and why:**

- **More clients than it may have files open** (`files`, the servers of HTTP). SG closed at once who came past its limit ([3426](../design/decisions/2026-12-13.md#the-server)), so that the client knew and a balancer asked another server. The clients of the stand come again 20 ms later and found it full again: in a container 43 of 100 had their answer within the minute the stand gives them. Go's library, hyper and SG's own store leave them in the
  queue of the listener until there is room. A trial in which SG's server left them there as well answered 97 of 100 in that time, and did not stand the case either, in the container or on GitHub's servers. With the second input, 20,000 clients and 256 files, both stand. Since these tables SG's server has them wait, for a second where nobody goes ([4709](../design/decisions/2027-01-02.md#a-full-server-has-its-clients-wait-a-second)): with the first input it stood on two of four machines, and with the second all had their answer 3.6 to 5.9 times sooner.
- **Values of 1 MB asked for by 20,000 clients at once, who reset** (`reset`, the stores). With the first input SG passes the 6 GB a server is given on both machines and Go's store does on Arm; on x86-64 Go's holds more after each round and Rust's leaves files open, and on Arm Rust's stands with 5.9 GB at most. With the second input, 1,000 clients at once, SG and Go stand on both. A value was copied for each client that asked for it, in all three. SG takes every client that waits at once and works for all of them together, so it had more of those copies ready at one time than Rust's; as the last client goes it gives them back, where the others keep theirs: 49 to 63 MB, against 612 to 1,080 in Go and 417 to 1,496 in Rust. Since these tables the three stores send a value of 128 KB or more from where it lies, to however many ask ([4721](../design/decisions/2027-01-02.md#a-large-value-of-a-store-is-shared)): with the first input all three stand on both machines and hold 150 to 153 MB at most in SG, 305 to 312 in Go and 132 to 134 in Rust, and with the second 214, 395 to 400 and 206 to 207. So do they with the second input of `noread`, 500 clients who ask for 1 MB many times and read nothing, which Go's and Rust's did not stand: 8 MB at most in SG, 14 to 15 in Go and 6 to 7 in Rust.
- **What is held idle moves from round to round** (`trickle` on Arm, 7 MB and then 18, and the store's `answers`, 16 and then 21 on Arm and with the second input 18 and then 22 on x86-64): between 5 and 20 MB for SG, and the last round came out above the second by more than the rule allows. Over 16 rounds in a container it was level from the third on. The rule was chosen before the first number and is kept; the servers that stand there hold 99 to 184 MB, 43 and 93, and 388 and 861.

**Where Rust's store gave a wrong answer or broke a connection** (`trickle` and `split`), its program is right. Its listener has a queue of 1,024, as tokio asks for, and 2,000 to 5,000 clients come at once. Linux then answers with [SYN cookies](https://man7.org/linux/man-pages/man7/tcp.7.html), and a connection that is made from one can lack the first bytes its client sent. In a container it fell so in three of three runs of `trickle`, in none of three
with cookies turned off, and in none of three with a queue as long as the system allows, which SG and Go ask for ([4644](../design/decisions/2027-01-01.md#a-listeners-queue-is-as-long-as-the-system-lets-it-be)).

### While somebody floods it

A hundred clients ask a server of HTTP/2 for 1 KB, 10,000 times a second in all, and a flood comes beside them for ten seconds. **How long the hundred wait is what counts**: in bold a tenth of a second and more.

**Floods, the first input**

| | x86-64: SG | x86-64: Go net/http | x86-64: Rust hyper | Arm: SG | Arm: Go net/http | Arm: Rust hyper |
|---|---:|---:|---:|---:|---:|---:|
| **`flood-resets`**: Requests taken back at once, as fast as they can be sent, on 10 connections | | | | | | |
| 99% of the others within, ms: before, in it, after | 0.28 · 0.29 · 0.29 | 1.19 · **8,739** · **349** | 0.29 · 0.59 · 0.30 | 0.39 · 0.39 · 0.39 | 1.40 · **8,511** · **363** | 0.40 · 0.82 · 0.38 |
| Requests due and not answered | 9 | 87,281 | 14 | 3 | 85,201 | 3 |
| Processor in it, ms a second | 201 | 1,989 | 1,495 | 194 | 1,959 | 1,575 |
| The most memory, MB | 10.2 | 55.1 | 11.3 | 9.4 | 59.6 | 10.0 |
| **`flood-heads`**: Headers that never end, as fast as they can be sent, on 10 connections | | | | | | |
| 99% of the others within, ms: before, in it, after | 0.28 · 0.29 · 0.31 | 1.20 · 1.32 · 1.23 | 0.29 · 3.23 · 0.30 | 0.38 · 0.38 · 0.38 | 1.39 · 1.44 · 1.44 | 0.40 · 3.07 · 0.39 |
| Requests due and not answered | 9 | 9 | 5 | 13 | 4 | 3 |
| Processor in it, ms a second | 197 | 544 | 1,905 | 195 | 521 | 1,904 |
| The most memory, MB | 12.5 | 19.6 | 11.2 | 11.9 | 19.6 | 9.9 |

**Floods, the second input**

| | x86-64: SG | x86-64: Go net/http | x86-64: Rust hyper | Arm: SG | Arm: Go net/http | Arm: Rust hyper |
|---|---:|---:|---:|---:|---:|---:|
| **`flood-begun`**: 100 connections with 100 requests of 100 KB each, taken back as their answers begin | | | | | | |
| 99% of the others within, ms: before, in it, after | 0.30 · 1.22 · 0.30 | 1.17 · **10,687** · 1.20 | 0.29 · **9,888** · 0.29 | 0.39 · 1.46 · 0.40 | 1.35 · **10,495** · 1.55 | 0.38 · **9,634** · 0.39 |
| Requests due and not answered | 10 | 98,549 | 97,032 | 4 | 97,783 | 94,585 |
| Processor in it, ms a second | 279 | 1,997 | 2,000 | 302 | 1,995 | 1,999 |
| The most memory, MB | 77.1 | 134.3 | 41.9 | 79.6 | 134.2 | 40.5 |
| **`flood-empty`**: Headers that never end, in frames with nothing in them, on 100 connections | | | | | | |
| 99% of the others within, ms: before, in it, after | 0.28 · 0.32 · 0.29 | 1.18 · **10,407** · **10,175** | 0.29 · 0.44 · 0.29 | 0.39 · 0.39 · 0.40 | 1.37 · **10,289** · **6,153** | 0.39 · 0.50 · 0.39 |
| Requests due and not answered | 9 | 98,236 | 13 | 13 | 97,665 | 13 |
| Processor in it, ms a second | 228 | 1,990 | 994 | 224 | 1,971 | 1,249 |
| The most memory, MB | 10.1 | 27.2 | 13.8 | 10.0 | 29.5 | 12.5 |

**SG answers the hundred within 1.5 ms in each of the four**, and the flood costs it a fifth to a third of one of its two processors. It ends such a connection with its reason (`ENHANCE_YOUR_CALM`), reads no more of what comes after that than the windows it gave its client allow, and closes within two seconds. So a flood that opens a new connection for each that ends
gets six turns in the ten seconds. On 1 January SG read on for those two seconds whatever came, up to 57 GB in a flood, for 1,023 to 1,998 ms of the processor a second ([4694 and 4695](../design/decisions/2027-01-02.md#a-client-far-away-reads-every-last-answer)). hyper closes at once, and its flood opens 92,000 to 193,000 connections in that time.

**Go's library keeps the hundred waiting for eight to eleven seconds in three of the four**, and hyper in `flood-begun`: nearly all of what was due had no answer until the flood was over. In `flood-begun` neither ends a connection of the flood, nor does Go in `flood-empty`; in `flood-resets` Go ends them as SG does and is late all the same. Where the time goes in them was not looked into.

## Where SG is past the line

In time, or in the time of the processor where that is said, of 2 January for both machines; the last rows are of cases past the line by a little, and of memory. "Not looked into" means just that.

| Case | What is seen | Why | What is done about it |
|---|---|---|---|
| Bytes one way in small pieces (`net`) | 1 GB in pieces of 4 KB 1.82 to 2.30 times Rust, and 2.96 to 4.06 with a thread for each; of 1,000 bytes 1.55 to 1.64 and 4.38 to 7.10; both ways on 64 connections 2.70 to 2.81 and 1.57 to 1.59 | Each piece is sent at once, as in Go; Rust's connection waits until a packet is full, as the system has it unless it is told not to | Kept: who asks and waits for an answer must not wait for the packet ([why](../trials/std/network.md#net)) |
| Datagrams | of 64 bytes and 1 KB 1.31 to 1.51 times the best with `await` and 1.24 to 1.66 with a thread for each; of 8 KB 1.26 to 1.40 and 1.16 to 1.54; from 64 sockets 1.18 to 1.19 and 1.25 to 1.70 | A socket stays on the loop of the thread that first waited for it, so a question and its answer wake two threads in turn: twice the changes of a thread that Go and Rust have, for the same work | Open. Three ways to bring them together were tried and made servers later, and were not taken ([1 January](../design/decisions/2027-01-01.md#a-socket-stays-on-the-loop-of-its-first-thread)) |
| Lines from a connection | those of a log 1.13 to 1.29 times Go, 8 to 22 ms for 100 MB; of 10 bytes 1.36 to 1.56 | SG checks that each line is UTF-8 and copies it into a text; Go lends its bytes ([as from a file](system.md#where-sg-is-past-the-line)) | Kept |
| A message there and back, a thread for each | 1 byte 1.07 to 1.10 times the best, 64 bytes 1.02 to 1.05, 4 KB 1.03 to 1.08 | In Go nobody holds a thread; a thread of SG and of Rust sleeps in the system for each message | Kept: who has many connections waits with `await` |
| Processor for an answer, small answers | 1.10 to 1.20 times the processor of the best at a pace that is set, 0.96 to 1.14 as fast as they can; 4 bytes over TLS 1.16 to 1.32 times fasthttp; so what a server can be asked for (`ramp`) ends 1.11 to 1.20 times sooner | Not one place: each answer takes some 25 steps that the processors settle between them, where hyper keeps a connection on one thread and needs fewer. To count the waits of each thread apart, to send before reading and to leave the ring when there are many were tried and brought nothing ([1 January](../design/decisions/2027-01-01.md)) | Left |
| Orders in JSON of 20 KB | 1.41 to 1.57 times Rust (1 January 1.44 to 1.78); of 1 KB 0.88 to 1.05 | The reading of JSON itself, 1.6 times the time of `serde`'s ([the module of data](data.md)) | Open, among the first of the last mending |
| Bodies that come in chunks | 64 KB in chunks 1.12 to 1.17 times hyper (1 January 1.51 to 1.54); 10 MB 1.12 to 1.15 | SHA-256 takes the same time in all. What is left since [larger parts are read](../design/decisions/2027-01-02.md#a-body-that-comes-fast-is-read-in-larger-parts), 10 µs for 64 KB and 0.8 to 1.5 ms for 10 MB, was not looked into | Left |
| Answers of 100 KB over TLS, a new connection after twenty | 1.18 to 1.26 times hyper, for 0.98 times its processor (1 January 1.11 to 1.25 and 1.27) | What asks has no processor left (°), and a connection made anew cost it more with SG: the other four give a client a ticket with which it takes its session up again and checks no certificate, and `std.tls` gave none. hyper that was told to give none had 0.95 to 1.00 times the answers of SG, and with its tickets 1.14 to 1.20 times; over connections that are kept SG had 1.02 to 1.07 times hyper's (two Xeon 6975P-C and a Neoverse N2) | Mended since, by [tickets](../design/decisions/2027-01-02.md#a-client-comes-back-by-a-ticket): with them SG has 0.99 to 1.03 times the answers of hyper on six servers, for 0.86 to 0.98 of its processor |
| An event for each client ten times a second | 1.33 to 1.55 times the processor of the best; half of them 1.049 and 1.237 ms late, Go's 0.639 and 0.633 | The time: SG and Tokio round a wait up to whole milliseconds, and Go does not. With 5,000 clients half of fasthttp's go out 0.067 and 0.039 ms late, hence the 15.70 and 31.80 in the table, and 99% of them within 2.392 and 3.498 ms, where SG's need 1.819 and 2.966. The processor: SG's clock is a thread of its own, which wakes the one that sends; the loop of Tokio waits for its next moment itself | The rounding is kept: nobody sees a wait of 100 ms end one later. The clock is open |
| HTTP/2 | 1.01 to 1.29 times hyper's processor at a pace that is set; 30 headers 0.98 to 1.31; 1 MB 0.62 to 1.28; the most memory 1.25 to 2.33 for large answers and whole pages | The frames of a connection go through two tasks, one that reads and one that writes, where hyper has one; the memory is the room of each stream. Answers of 1 MB depend on the processor: with the same programs 0.78 and 0.80 on a Neoverse V3, 1.12 and 1.28 on an N2, and through the gateway 0.71 and 1.21; that was not looked into | Open |
| A body of 1 MB through the gateway | 1.18 to 1.25 times Rust (1 January 1.11 to 1.22) | io_uring copies a part of 256 KB for each of the eight connections in turn before any of them goes on, and by then the processor's caches hold nothing of the first. And each body took a new room of 256 KB from the system. To ask first (`Expect: 100-continue`), which was the first guess, costs 2% | The second is mended since, [for 0.92 to 0.96 of the processor](../design/decisions/2027-01-02.md#the-room-of-a-large-body-goes-to-the-next); after it SG is at 1.05 to 1.22 times Rust on six servers. For the first, what was tried made long uploads uneven. Open: Linux can pass the bytes on by itself (`splice`) |
| The rooms | half of the messages heard after 1.08 to 1.16 times Rust's time, 99% after 1.22 to 1.27, for 1.08 to 1.16 times its processor | A message wakes its listeners by the lock of the room, one after another | Open |
| Files of 1 MB and parts of one | 0.92 to 1.25 times Go, parts of files 0.98 to 1.14, 100 MB 1.01 to 1.22 | What asks has no processor left (°). nginx, which sends as SG does, answers 9,060 and 10,773 a second where SG answers 8,498 and 10,547; 9,572 and 9,961 a second where SG answers 7,209 and 9,545; SG needs 0.52 to 0.69 of Go's processor for an answer | Nothing |
| The store with 1,000 clients, its middle answer | 1.64 to 2.41 times Rust | See [below](#what-was-mended): the mean is the better one | Nothing |
| 500 calls at once to a server in the same program (`http-server`) | 1.03 to 1.38 times Rust, 1 to 14 ms | Not looked into; with 3,000 calls it is 0.57 to 0.69 | Nothing |
| The client receives 1 GB | 1.11 to 1.19 times Go, 13 to 15 ms | The system's own time for the same bytes | Nothing |
| By a little | 1 GB in pieces of 64 KB 1.00 to 1.07, its processor 1.00 to 1.14; the same both ways at once 0.91 to 1.15; 1,000 connections of which every other read ends at its limit 1.07 to 1.16, and silent after 1 MB 1.07 to 1.09; values of 4 KB from the store, the middle answer 1.09 to 1.13; a line of the log for each answer 0.86 to 1.12; 200 fields and 20 files in a form 0.99 to 1.10; a gateway that is asked for two fifths of what it can 0.99 to 1.11 | Not looked into | Nothing |
| Memory | On Arm the small programs of `net` hold 2.7 MB where Rust's hold 2.3 to 2.5. 64 connections with a thread for each, both ways at once: 10.4 to 11.0 MB where Rust has 3.4 to 4.2. 1,000 uploads of 1 MB at once: at most 82 MB where Go has 38; once they are in and silent SG holds 6.7, Go 40, hyper 226. The store with 16 commands on their way on each connection: 25 to 27 MB where Rust has 18 | Each thread of SG keeps blocks of its own, and the code and tables of the runtime are a part of the small ones; the rest was not looked into | Nothing |

## What was mended

**Before the run of 1 January**, by the first inputs, on 31 December 2026 and the day after ([31 December](../design/decisions/2026-12-31.md), [1 January](../design/decisions/2027-01-01.md)): what a frame, a task and a connection hold (4564, 4599, 4601, 4641, 4643) and what a busy time leaves (4615), a call of the client that waits for a connection (4616) and each
call on one of HTTP/2 (4618, 4619), a server of HTTP/2 that reads while it writes (4640), the queue of a listener (4644) and the options its connections have from it (4676), what a round of a loop wakes (4656) and a busy thread's share of the work (4670), the end of a part of a form (4663) and its files (4662), files the system sends (4675), the log (4671), and what
a client has that went on sending, or that has gone (4639, 4688, 4691, 4692). In the first hours of that day, with SG at `92c32a00`, 47 of 79 cases were on the line in time on x86-64 and 43 on Arm with the first input; by the evening 55 and 48.

**Between the two runs**, each with its numbers in [the decisions of 2 January](../design/decisions/2027-01-02.md):

| No | What | By which case it was seen |
|---|---|---|
| [4694, 4695](../design/decisions/2027-01-02.md#a-client-far-away-reads-every-last-answer) | After the last `GOAWAY` of HTTP/2 a server reads what the windows of its client allow and no more | `flood-heads`: 1,997 and 1,998 ms of the processor a second on 1 January, 197 and 195 now |
| [4696](../design/decisions/2027-01-02.md#two-trial-programs-do-what-their-users-would) | Two programs of SG's in the trials were mended and not SG: the client lends its open file to the request, as the others do, and `http-server` ends with its program, as the others do | `a file of 1 GB sent`, the first input; `500 calls`, the second |
| [4697](../design/decisions/2027-01-02.md#a-body-that-comes-fast-is-read-in-larger-parts) | A body that comes faster than it is read is taken in larger parts | `upload`, the second input |
| [4698](../design/decisions/2027-01-02.md#records-of-tls-go-out-together) | Several records of TLS go out in one send | `https`, the second input |
| [4700](../design/decisions/2027-01-02.md#a-body-read-whole-over-http2-comes-at-once) | A body the client reads whole over HTTP/2 comes with one wait and one copy | `answers of 1 MB to 10 tasks over HTTP/2`, the second input |
| [4701](../design/decisions/2027-01-02.md#what-a-server-holds-idle-is-read-once-it-rests), [4703](../design/decisions/2027-01-02.md#what-clients-that-reset-leave-in-a-store-is-taken-out) | Not SG but the stand of clients that are not good ones: it reads what a server holds once it rests, and it first deletes what clients that reset had left in a store; for every server alike | SG gives memory back a second or two after its clients have gone, and the stand read it after a twentieth of one. A client that resets never deletes the value it had set, so a store held more with each round for that alone |

**After the run of 2 January**, and so in no table here: the room a large body is sent from goes to the next body ([4704](../design/decisions/2027-01-02.md#the-room-of-a-large-body-goes-to-the-next)), which `gateway-upload` led to, and a task whose calls of the network are all done at once makes way for others
([4705](../design/decisions/2027-01-02.md#a-task-whose-calls-never-wait-makes-way)), which came up on the way and is seen only where io_uring is not to be had. A large answer over TLS takes [one record less](../design/decisions/2027-01-02.md#records-of-tls-go-out-together). The stores in SG, Go and Rust [share a value of 128 KB or more](../design/decisions/2027-01-02.md#a-large-value-of-a-store-is-shared), which no row of `store-` in these tables has: their largest is 64 KB. Go's and Rust's send their answers once they are 64 KB, as SG's did, which changed none of the four cases of `store-` it was measured with.

**Things to know of these runs.**

- **What asks is the limit in the rows with °.** `h2load`, `asks.c` and `load.c` have two processors, as the server has, and a server that answers 130,000 times a second keeps them busy. The processor each answer cost the server says more there than how many there were.
- **The `download` of the second input is not the same work in all five.** Each piece of 1 KB is to be sent at once: SG and Go send a hundred times for an answer, and hyper and actix-web put pieces that are ready together. Beside Go's library SG is at 1.12 to 1.31 of its time.
- **Pieces of 1,000 bytes and of 4 KB in `net`** are sent at once by SG and by Go. Rust's connection waits until a packet is full, unless it is told not to, and its program leaves that as it comes ([why](../trials/std/network.md#net)).
- **The store's middle answer with 1,000 clients says little alone.** Each client has one command on its way, so the mean is the number of clients by the answers a second, 3.25 and 2.88 ms beside Rust's 3.38 and 3.17. SG serves them alike; in tokio some are served at once, again and again, while one in a hundred waits 25.035 and 36.569 ms, where SG's wait 3.891 and 3.711.
- **The first inputs of `stand-` with resets had a fifth of their clients**, 50,000 in each round and 20,000 at once: a hundred thousand at once with 70 KB each are more than a machine of 16 GB holds, whatever the server.
- **Only SG's store sent its answers once they were 64 KB** (`noread` with the first input, the stores), and Go's and Rust's answered first all that their buffer held: that row is for SG by its program and not by its language. Since these tables all three send them at 64 KB, and all three stand. At most SG then holds 1,948 MB, Go 1,496 to 1,611 and Rust 813 to 874, and once the clients have gone SG 19 to 20, Go 1,349 to 1,516 and Rust 763 to 860.
- **These servers give a program io_uring, and a container of Docker does not unless it is told to.** SG goes through epoll then, for [3.23 µs of the processor for a small answer in place of 2.68](../design/decisions/2026-12-28.md#the-network-on-io_uring), as measured in December. Neither Go's library nor the servers in Rust here ask for it.
- **The long runs of half an hour are not in this page.** They are run with [the shop](../trials/shop/README.md), when the last module is measured.

**The network is closed** with these cases past the line, on 2 January 2027 ([choice 4706](../design/decisions/2027-01-02.md#the-network-is-closed)): no more is mended for this page alone, and every case is run again, with both inputs, when the last module has been through.

## Running it again

```sh
python3 trials/measure.py std/net std/http_client public/http-server
python3 trials/web.py
python3 trials/web_files.py
python3 trials/web_programs.py
python3 trials/web_trouble.py stand flood
```

On Linux itself or, for the last four, in a container with `--linux`; each takes `--closing` for the second inputs. With a server for each part, as above, that is three hours; one after another about fourteen.
