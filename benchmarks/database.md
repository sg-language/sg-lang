# A database against Go and Rust

What a language adds to the work of a database: SQLite in a file, PostgreSQL over one connection and through a pool, two programs that use them with the rest of the library, servers that answer from PostgreSQL, and services whose database goes wrong. These are the operations of
[`std/sql`, `std/postgres`, `std/pool`, `load` and `report`](../trials/std/database.md), [the servers](../trials/server/sql/README.md) and [the services](../trials/server/outage/README.md), in SG, Go and Rust. Those pages say of each case why it is there, what it calls in each language and whom that
favours; [How it is measured](method.md) has the rules, and [every number of these runs](database-numbers.md) has a page of its own.

| On the line, first input / second, of 31 / 25 | Time | Processor | Memory |
|---|---:|---:|---:|
| x86-64 | 12 / 11 | 15 / 11 | 6 / 3 |
| Arm | 11 / 6 | 10 / 7 | 6 / 3 |

A case is on [the line](method.md#the-rival-and-the-yardstick) where SG is within 5% of the best build of Go or Rust, or better; each cell says it for the first input and for the second. **The first input is the one SG was mended by**, so it says what that work came to, and the second, which nothing was mended for,
how much of it holds for an input SG had not been held to. At a steady rate the middle answer stands for the time, since the clock only says how long was asked. In memory SG is past the line in all that asks PostgreSQL but the second input of `report`, by some 11 MB, which are [the libraries libpq brings along](#where-sg-is-past-the-line).
[The servers](#servers-with-a-database-behind-them) and [the services](#when-the-database-goes-wrong) are counted on their own.

Beside one of the two languages alone, the first input / the second. The mean is the geometric one of SG's time over that of the best build, over all the cases; it hides what the tables show.

| In time | On the line beside Go, of 31 / 25 | Mean | On the line beside Rust | Mean |
|---|---:|---:|---:|---:|
| x86-64 | 24 / 21 | 0.72 / 0.70 | 17 / 11 | 0.92 / 1.05 |
| Arm | 25 / 21 | 0.73 / 0.72 | 15 / 7 | 1.02 / 1.10 |

**Taken** on 1 and 2 January 2027, SG at `f0638e86`, on servers GitHub runs its jobs on, of 4 processors and 16 GB each, virtual and shared with others: Ubuntu 24.04, glibc 2.39, GCC 13.3.0; Linux counts first ([4126](../design/decisions/2026-12-24.md#measured-on-linux)). PostgreSQL is 18.7, SQLite 3.55.0, Go 1.27.5 and Rust 1.99.1;
`pgx` 5.14.1 and `go-sqlite3` 1.14.55, `tokio-postgres` 0.7.19, `deadpool-postgres` 0.15.0, `sqlx` 0.9.1 and `rusqlite` 0.44.0. One round to warm up and ten that count, five rounds of the servers and three of the services, the builds in an order drawn anew for each round; the median is taken. Every build was held to the same output, and to have left the same rows,
before anything was timed. The ten runs of SG lay further apart than 10% of their median in 5 and 1 of the 31 cases of the first input on x86-64 and on Arm, and in 2 and 0 of the 25 of the second. The Mac and Windows are not measured yet.

A run was made in parts, and each part got a server of its own, so **a column is not one machine**, and the first input and the second of a part are mostly from different ones. The processor of each part, the first input / the second:

| Part | x86-64 | Arm |
|---|---|---|
| SQLite | EPYC 9V74 for both | Neoverse N2 for both |
| PostgreSQL over one connection | Xeon 6975P / EPYC 9V74 | Neoverse N2 for both |
| the pool | Xeon Platinum 8573C / EPYC 9V74 | Neoverse V3 / Neoverse N2 |
| `load` and `report` | Xeon Platinum 8370C CPU @ 2.80GHz / EPYC 9V45 | Neoverse N2 for both |
| servers | EPYC 9V74 / EPYC 7763 | Neoverse N2 for both |
| services whose database goes wrong | EPYC 7763 / Xeon Platinum 8573C | Neoverse N2 / Neoverse V3 |

Each cell of the tables is SG divided by the best build of Go or Rust, in **time · time of the processor · memory**: below 1 SG is better, in bold it is past the line. The best is looked for in each measure by itself, so a row can hold SG to three different builds. What PostgreSQL's own processors did for the work
stands beside it: it is no time of the program's and still somebody's.

## The first input

### SQLite

| Case | x86-64 | Arm |
|---|---:|---:|
| 1,000,000 users put in | **1.48** · **1.48** · **1.12** | **1.54** · **1.54** · **1.16** |
| 1,000,000 users read into a list, 5 times | **1.14** · **1.14** · 1.01 | **1.35** · **1.35** · 1.02 |
| 2,000 users put in one by one, each with 20 articles of 20 comments | **1.27** · **1.27** · **1.12** | **1.32** · **1.32** · **1.17** |
| 100 users looked up with all that is theirs, 20 times | **1.10** · **1.10** · 0.96 | **1.22** · **1.22** · 1.00 |
| 200 users, 20,000 articles and 400,000 comments put in | **1.36** · **1.36** · **1.12** | **1.36** · **1.36** · **1.16** |
| all of them read by one join, 5 times | 1.05 · 1.05 · 0.59 | **1.19** · **1.19** · 0.60 |
| 10 users read 200,000 times | **1.08** · **1.08** · **1.16** | **1.22** · **1.22** · **1.31** |
| 100 users read 20,000 times | **1.19** · **1.19** · **1.16** | **1.46** · **1.46** · **1.33** |
| 1,000 users read 2,000 times | **1.25** · **1.25** · **1.15** | **1.53** · **1.53** · **1.32** |
| 10,000 users with addresses of 50 KB, 8 times | 0.87 · 0.84 · **1.12** | 0.93 · 0.90 · **1.12** |
| 10,000 users with addresses of 100 KB, 4 times | 0.69 · 0.67 · **1.31** | 0.76 · 0.74 · **1.31** |
| 10,000 users with addresses of 200 KB, twice | 0.55 · 0.54 · **1.31** | 0.58 · 0.58 · **1.31** |
| 1,000,000 users read by each of 2 tasks | **1.07** · **1.07** · 1.01 | **1.24** · **1.25** · 1.01 |
| 1,000,000 users read by each of 4 tasks | **1.11** · 1.05 · 0.99 | **1.33** · **1.26** · 0.99 |
| 1,000,000 users read by each of 8 tasks | **1.07** · 1.05 · 0.93 | **1.25** · **1.25** · 0.94 |

### PostgreSQL, over one connection

| Case | x86-64 | Arm | PostgreSQL's processor, x86-64 | Arm |
|---|---:|---:|---:|---:|
| one row by its key, 100,000 times | 0.73 · 0.48 · **3.68** | 0.95 · **1.06** · **5.23** | 0.94 | 1.02 |
| 1,000,000 rows of 5 columns, 10 times, none kept | 0.90 · 0.98 · **3.72** | 0.84 · **1.30** · **5.37** | 1.05 | **1.25** |
| 100 rows into a list of structs, 20,000 times | 0.72 · 0.60 · **3.55** | 0.96 · 0.81 · **5.13** | **1.09** | **1.08** |
| 100,000 rows put in, a command each | 0.72 · 0.47 · **3.64** | 0.98 · 1.01 · **5.24** | 0.96 | **1.10** |
| 1,000,000 rows put in, 1,000 commands in a trip | **1.15** · **1.34** · **2.70** | **1.14** · **1.54** · **3.46** | **1.13** | **1.12** |
| 20,000 transactions of pgbench | 0.76 · 0.46 · **3.61** | 0.95 · 0.98 · **5.31** | 0.95 | 1.03 |
| 10,000 texts of 1 MB | **1.09** · **1.25** · **2.77** | 1.02 · 1.00 · **2.95** | 1.03 | 1.00 |
| one row 100,000 times, each command with a limit | 0.74 · 0.46 · **3.59** | 0.94 · 1.01 · **5.28** | 0.99 | 1.02 |

### PostgreSQL, through a pool

| Case | x86-64 | Arm | PostgreSQL's processor, x86-64 | Arm |
|---|---:|---:|---:|---:|
| one task, a row by its key 100,000 times | **1.28** · 0.75 · **3.83** | **1.29** · 0.77 · **5.36** | **1.71** | **1.77** |
| 1,000 tasks, 20 connections, 200,000 rows | **2.18** · **1.70** · **3.00** | **1.59** · **1.51** · **3.79** | **2.27** | **1.58** |
| 10,000 tasks at once, 20 connections, a second to wait | **1.07** · **1.70** · **1.45** | **1.06** · **1.86** · **1.53** | **1.50** | **1.37** |
| a steady rate, 40% of what the slowest does | **1.37** · **1.66** · **1.97** | **1.08** · **1.48** · **2.22** | **1.92** | **1.51** |
| a steady rate, 70% of what the slowest does | **3.74** · **1.60** · **1.84** | **1.07** · **1.42** · **1.74** | **2.13** | **1.67** |
| 100 connections given back | **2.04** · **4.87** · **3.26** | **2.38** · **5.87** · **4.20** | 1.02 | 1.00 |

### The programs `load` and `report`

| Case | x86-64 | Arm | PostgreSQL's processor, x86-64 | Arm |
|---|---:|---:|---:|---:|
| `load`: 250 MB of orders read, checked and put in | 0.83 · 0.36 · **2.83** | 0.89 · 0.52 · **3.49** | **1.12** | **1.09** |
| `report`: 5,000,000 sales of 20,000 customers | 0.85 · 0.72 · **1.83** | **1.26** · **1.09** · **2.05** | 1.00 | 1.01 |

Calls at a steady rate, SG / the best of the others:

| Case | Calls a second | The middle one, ms | 99 of 100 within | 999 of 1,000 within |
|---|---:|---:|---:|---:|
| a steady rate, 40% of what the slowest does, x86-64 | 13,900 | 0.13 / 0.10 (Go database/sql) · **1.37** | 0.31 / 0.24 (Go) · **1.29** | 2.40 / 0.84 (Rust) · **2.85** |
| a steady rate, 40% of what the slowest does, Arm | 15,300 | 0.10 / 0.09 (Go database/sql) · **1.08** | 0.24 / 0.23 (Go) · 1.02 | 0.64 / 0.43 (Go) · **1.49** |
| a steady rate, 70% of what the slowest does, x86-64 | 24,300 | 0.18 / 0.05 (Go) · **3.74** | 0.45 / 0.40 (Go) · **1.12** | 4.54 / 0.79 (Rust) · **5.74** |
| a steady rate, 70% of what the slowest does, Arm | 26,700 | 0.14 / 0.13 (Go database/sql) · **1.07** | 0.36 / 0.47 (Go) · 0.75 | 1.72 / 0.73 (Rust) · **2.36** |

Ten thousand tasks that ask at once: how many of them had a connection within the second they may wait, what the middle one of those waited, and how many that had asked later went before the middle one:

| Case | SG | Go | Go database/sql | Rust | Rust sqlx |
|---|---:|---:|---:|---:|---:|
| 10,000 tasks at once, 20 connections, a second to wait, x86-64 | 3,900 · 502 ms · 0 | 3,954 · 543 ms · 0 | 3,927 · 531 ms · 663 | 3,960 · 503 ms · 0 | 3,946 · 502 ms · 0 |
| 10,000 tasks at once, 20 connections, a second to wait, Arm | 3,940 · 501 ms · 0 | 3,980 · 518 ms · 0 | 3,964 · 510 ms · 710 | 3,967 · 504 ms · 0 | 3,959 · 503 ms · 0 |

## The second input

### SQLite

| Case | x86-64 | Arm |
|---|---:|---:|
| 200,000 rows of 12 columns put in, half of what may be null | **1.40** · **1.40** · **1.12** | **1.43** · **1.43** · **1.15** |
| those rows read one after another, 5 times | 0.92 · 0.92 · **1.16** | 1.02 · 1.02 · **1.19** |
| 5,000 users put in one by one, each with 5 articles of 20 comments, past ASCII | **1.17** · **1.17** · **1.12** | **1.24** · **1.24** · **1.17** |
| 1,000 users looked up with all that is theirs, 10 times | 1.02 · 1.02 · 0.88 | **1.10** · **1.10** · 0.89 |
| the join of 400,000 rows, each into one struct, 5 times | **1.08** · **1.08** · 0.89 | **1.18** · **1.18** · 0.89 |
| one user read 1,000,000 times | **1.07** · **1.07** · **1.15** | **1.14** · **1.14** · **1.28** |
| 300 texts that differ, 1,000 times | **1.20** · **1.20** · **1.36** | **1.41** · **1.41** · **1.51** |
| 100 runs of 10 MB, 4 times, none kept | **1.21** · **1.21** · **3.17** | **1.22** · **1.22** · **3.27** |
| 8 tasks read 200,000 users 5 times beside one that writes 5,000 times | **1.31** · **1.29** · **1.08** | **1.49** · **1.46** · **1.07** |

### PostgreSQL, over one connection

| Case | x86-64 | Arm | PostgreSQL's processor, x86-64 | Arm |
|---|---:|---:|---:|---:|
| 300 texts that differ, 300 times | **1.51** · 0.50 · **3.47** | **1.89** · 0.64 · **4.99** | **2.64** | **2.86** |
| 600 texts that differ, 150 times | **1.16** · 0.45 · **3.43** | **1.43** · 0.53 · **4.83** | **2.48** | **2.79** |
| 1,000,000 rows of 10 kinds, half of what may be null, 3 times | **1.58** · **1.28** · **3.66** | **1.22** · **1.59** · **5.44** | **1.31** | **1.16** |
| one row of 40 columns into a struct, 100,000 times | 0.97 · 0.98 · **3.70** | **1.09** · **1.25** · **5.36** | 1.05 | **1.12** |
| 100,000 rows put in, each in a transaction, its number given back | 0.92 · 0.80 · **3.64** | 1.03 · 1.05 · **5.22** | **1.11** | **1.12** |
| 20,000 trips of ten commands of six kinds | 1.00 · 0.56 · **3.58** | 1.00 · 0.77 · **5.36** | 1.00 | 1.00 |
| 8 tasks with 2,000 transactions each, serializable | **1.08** · **1.39** · **3.48** | **1.06** · **1.36** · **4.97** | 1.05 | **1.06** |
| 50,000 documents of 20 KB into structs | 0.94 · 0.85 · **3.52** | **1.12** · **1.28** · **5.04** | 1.00 | 1.02 |
| 200 commands cut after 20 ms, and what is asked after | 1.01 · **1.23** · **3.67** | 1.04 · **1.43** · **5.23** | 0.98 | 1.02 |

### PostgreSQL, through a pool

| Case | x86-64 | Arm | PostgreSQL's processor, x86-64 | Arm |
|---|---:|---:|---:|---:|
| one task, 50,000 owners that change a setting | 0.61 · 0.37 · **3.79** | 0.67 · 0.45 · **5.43** | 0.73 | 0.74 |
| 1,000 tasks, 5 connections, 50,000 transactions of three commands | **1.26** · **1.49** · **3.14** | **1.24** · **1.45** · **3.98** | **1.26** | **1.24** |
| 10,000 tasks at once, 20 connections, one in ten gives up after 50 ms | 1.05 · **1.54** · **1.41** | **1.08** · **1.87** · **1.52** | **1.44** | **1.45** |
| 1,000 rows a second, one command in ten taking 100 ms | **1.32** · **2.02** · **3.02** | **1.30** · **1.76** · **3.74** | **1.28** | **1.34** |
| 100 connections that each read a text of 10 MB | **1.23** · **1.54** · **9.74** | **1.30** · **2.50** · **8.65** | 1.00 | **1.07** |

### The programs `load` and `report`

| Case | x86-64 | Arm | PostgreSQL's processor, x86-64 | Arm |
|---|---:|---:|---:|---:|
| `load`: 250 MB of orders with long notes, one in ten wrong | 0.80 · 0.44 · **2.61** | 0.88 · 0.54 · **3.15** | **1.08** | **1.09** |
| `report`: 5,000,000 sales of 500,000 customers | 1.02 · 0.88 · 0.65 | **1.21** · **1.08** · 0.66 | 1.03 | 1.00 |

| Case | Calls a second | The middle one, ms | 99 of 100 within | 999 of 1,000 within |
|---|---:|---:|---:|---:|
| 1,000 rows a second, one command in ten taking 100 ms, x86-64 | 1,000 | 0.07 / 0.05 (Go) · **1.32** | 0.14 / 0.11 (Go) · **1.31** | 0.59 / 0.56 (Go) · **1.07** |
| 1,000 rows a second, one command in ten taking 100 ms, Arm | 1,000 | 0.12 / 0.09 (Go) · **1.30** | 0.20 / 0.18 (Go) · **1.14** | 0.89 / 0.79 (Rust) · **1.13** |

| Case | SG | Go | Go database/sql | Rust | Rust sqlx |
|---|---:|---:|---:|---:|---:|
| 10,000 tasks at once, 20 connections, one in ten gives up after 50 ms, x86-64 | 3,900 · 501 ms · 0 | 3,960 · 535 ms · 0 | 3,932 · 524 ms · 668 | 3,980 · 506 ms · 0 | 4,000 · 505 ms · 0 |
| 10,000 tasks at once, 20 connections, one in ten gives up after 50 ms, Arm | 3,846 · 502 ms · 0 | 3,906 · 529 ms · 0 | 3,866 · 518 ms · 672 | 3,911 · 504 ms · 0 | 3,856 · 505 ms · 0 |

## Servers with a database behind them

One processor for the server, two for PostgreSQL and one for what asks. Each cell is **SG's number · how many times it is behind the best of the four others · how many times behind the better of Go's two**: below 1 SG is better, in bold it is past the line.

### The first input, x86-64

| As much as it answers | Answers a second | Processor for an answer, µs | PostgreSQL's processor for an answer, µs | The most memory, MB |
|---|---:|---:|---:|---:|
| `query-50` | 23,133 · **1.60** · **1.16** | 43 · **1.60** · **1.16** | 52 · **1.85** · **1.69** | 18.1 · **1.42** · 0.90 |
| `query-1000` | 17,595 · **1.92** · **1.18** | 57 · **1.93** · **1.18** | 59 · **2.12** · **1.81** | 26.4 · 0.76 · 0.50 |
| `queries-50` | 2,171 · **1.41** · **1.15** | 459 · **1.40** · **1.15** | 609 · **1.22** · **1.13** | 18.5 · **1.46** · 0.96 |
| `queries-1000` | 2,081 · **1.43** · **1.19** | 485 · **1.44** · **1.19** | 638 · **1.24** · **1.17** | 27.6 · 0.80 · 0.43 |
| `updates-50` | 1,814 · **1.24** · **1.24** | 549 · **1.23** · **1.23** | 889 · **1.14** · **1.14** | 18.6 · **1.46** · 0.94 |
| `updates-1000` | 1,780 · **1.20** · **1.19** | 565 · **1.21** · **1.19** | 915 · **1.11** · **1.11** | 29.5 · 0.85 · 0.46 |
| `page-50` | 7,234 · **1.86** · 0.83 | 138 · **1.86** · 0.83 | 177 · **1.26** · **1.26** | 19.6 · **1.54** · 0.90 |
| `page-1000` | 6,436 · **1.86** · 0.86 | 157 · **1.85** · 0.86 | 181 · **1.26** · **1.26** | 35.6 · 1.02 · 0.51 |

| At a steady rate | Middle answer, ms | 99% within, ms | 99.9% within, ms | Processor for an answer, µs | PostgreSQL's processor for an answer, µs | The most memory, MB |
|---|---:|---:|---:|---:|---:|---:|
| `query-rate` | 0.44 · **1.44** · **1.26** | 0.91 · **1.57** · **1.24** | 2.43 · **1.46** · **1.46** | 47 · **1.51** · **1.22** | 56 · **1.59** · **1.59** | 18.1 · **1.43** · 0.85 |
| `queries-rate` | 0.94 · **1.11** · **1.11** | 1.53 · **1.26** · 1.03 | 2.58 · 0.90 · 0.90 | 498 · **1.27** · 0.98 | 507 · **1.11** · **1.11** | 18.5 · **1.45** · 0.94 |
| `updates-rate` | 1.65 · **1.22** · **1.22** | 2.15 · 0.98 · 0.98 | 4.02 · **1.18** · **1.18** | 618 · 1.00 · 0.98 | 861 · **1.06** · **1.06** | 18.8 · **1.29** · 0.94 |
| `page-rate` | 0.44 · **1.35** · 1.04 | 0.79 · **1.25** · 0.70 | 1.70 · 0.91 · 0.91 | 130 · **1.58** · 0.83 | 156 · **1.20** · **1.20** | 19.8 · **1.36** · 0.92 |

### The first input, Arm

| As much as it answers | Answers a second | Processor for an answer, µs | PostgreSQL's processor for an answer, µs | The most memory, MB |
|---|---:|---:|---:|---:|
| `query-50` | 25,340 · **1.66** · **1.34** | 38 · **1.62** · **1.31** | 80 · **1.68** · **1.55** | 18.5 · **1.51** · 0.97 |
| `query-1000` | 25,825 · **1.64** · **1.12** | 39 · **1.65** · **1.13** | 78 · **1.66** · **1.48** | 26.7 · 0.78 · 0.52 |
| `queries-50` | 1,750 · 1.05 · 1.05 | 402 · **1.38** · **1.07** | 1138 · **1.06** · **1.06** | 18.7 · **1.53** · 0.99 |
| `queries-1000` | 1,784 · 1.04 · 1.04 | 409 · **1.41** · 1.05 | 1122 · 1.05 · 1.05 | 27.8 · 0.81 · 0.44 |
| `updates-50` | 1,293 · **1.07** · **1.07** | 501 · **1.11** · **1.11** | 1537 · **1.07** · **1.07** | 18.9 · **1.55** · 0.99 |
| `updates-1000` | 1,350 · 1.04 · 1.04 | 498 · **1.06** · 1.03 | 1484 · 1.05 · 1.05 | 29.3 · 0.86 · 0.47 |
| `page-50` | 8,606 · **1.34** · 0.82 | 116 · **1.61** · 0.81 | 213 · **1.24** · **1.24** | 19.7 · **1.62** · 0.93 |
| `page-1000` | 7,317 · **1.63** · 0.92 | 138 · **1.81** · 0.92 | 220 · **1.31** · **1.28** | 35.6 · 1.04 · 0.52 |

| At a steady rate | Middle answer, ms | 99% within, ms | 99.9% within, ms | Processor for an answer, µs | PostgreSQL's processor for an answer, µs | The most memory, MB |
|---|---:|---:|---:|---:|---:|---:|
| `query-rate` | 0.49 · **1.38** · **1.35** | 0.95 · **1.34** · **1.29** | 1.82 · **1.22** · 1.03 | 43 · **1.49** · **1.25** | 82 · **1.50** · **1.50** | 18.6 · **1.52** · 0.90 |
| `queries-rate` | 1.32 · **1.16** · **1.16** | 1.69 · **1.07** · **1.07** | 3.12 · **1.20** · **1.20** | 480 · **1.39** · 1.04 | 716 · **1.13** · **1.13** | 18.6 · **1.52** · 0.97 |
| `updates-rate` | 1.78 · **1.12** · **1.12** | 2.36 · **1.08** · **1.08** | 3.71 · **1.19** · **1.19** | 630 · **1.14** · **1.14** | 1098 · **1.06** · **1.06** | 18.9 · **1.33** · **1.09** |
| `page-rate` | 0.56 · **1.38** · **1.12** | 0.92 · **1.21** · 0.69 | 1.67 · **1.14** · 0.93 | 146 · **1.81** · 0.91 | 205 · **1.22** · **1.22** | 20.1 · **1.41** · 0.97 |

### The second input, x86-64

| As much as it answers | Answers a second | Processor for an answer, µs | PostgreSQL's processor for an answer, µs | The most memory, MB |
|---|---:|---:|---:|---:|
| `query` | 14,185 · **2.09** · **1.27** | 71 · **2.11** · **1.28** | 79 · **2.12** · **1.90** | 19.6 · **1.33** · 0.78 |
| `queries` | 2,435 · **1.74** · **1.28** | 411 · **1.73** · **1.28** | 496 · **1.32** · **1.17** | 20.0 · **1.19** · 0.75 |
| `updates` | 2,070 · **1.38** · **1.25** | 483 · **1.39** · **1.25** | 703 · **1.12** · **1.12** | 20.5 · **1.22** · 0.76 |
| `page` | 7,427 · **1.87** · 0.96 | 137 · **1.90** · 0.97 | 166 · **1.32** · **1.32** | 23.2 · **1.38** · 0.80 |

| At a steady rate | Middle answer, ms | 99% within, ms | 99.9% within, ms | Processor for an answer, µs | PostgreSQL's processor for an answer, µs | The most memory, MB |
|---|---:|---:|---:|---:|---:|---:|
| `query-rate` | 0.90 · **1.54** · **1.32** | 1.79 · **1.96** · 0.91 | 3.51 · **1.43** · 0.84 | 60 · **1.46** · **1.12** | 73 · **1.63** · **1.46** | 20.8 · 1.00 · 0.66 |
| `queries-rate` | 2.01 · **1.27** · **1.14** | 2.56 · **1.32** · 0.96 | 4.72 · **1.25** · **1.08** | 864 · **1.46** · 1.03 | 944 · **1.12** · **1.10** | 21.2 · **1.14** · 0.74 |
| `updates-rate` | 2.66 · **1.12** · **1.12** | 3.45 · 0.88 · 0.88 | 5.27 · 0.98 · 0.94 | 974 · **1.11** · 1.00 | 1334 · 1.05 · 1.05 | 21.8 · **1.06** · 0.74 |
| `page-rate` | 0.63 · **1.44** · 0.98 | 1.18 · **1.39** · 0.38 | 3.02 · **1.42** · 0.67 | 162 · **1.45** · 0.81 | 201 · **1.21** · **1.21** | 24.6 · **1.20** · 0.78 |

### The second input, Arm

| As much as it answers | Answers a second | Processor for an answer, µs | PostgreSQL's processor for an answer, µs | The most memory, MB |
|---|---:|---:|---:|---:|
| `query` | 28,243 · **1.65** · **1.17** | 36 · **1.66** · **1.18** | 71 · **1.66** · **1.47** | 19.9 · **1.22** · 0.82 |
| `queries` | 3,807 · **1.07** · **1.06** | 205 · **1.37** · **1.11** | 525 · **1.08** · **1.08** | 20.2 · **1.25** · 0.76 |
| `updates` | 2,580 · **1.10** · **1.10** | 263 · **1.14** · **1.14** | 744 · **1.07** · **1.07** | 20.8 · **1.28** · 0.78 |
| `page` | 12,595 · **1.32** · 0.93 | 80 · **1.57** · 0.94 | 155 · **1.28** · **1.23** | 23.5 · **1.45** · 0.83 |

| At a steady rate | Middle answer, ms | 99% within, ms | 99.9% within, ms | Processor for an answer, µs | PostgreSQL's processor for an answer, µs | The most memory, MB |
|---|---:|---:|---:|---:|---:|---:|
| `query-rate` | 0.82 · **1.49** · **1.30** | 1.80 · **1.57** · 0.78 | 4.24 · **1.63** · 0.93 | 38 · **1.56** · **1.28** | 75 · **1.59** · **1.59** | 21.1 · 1.04 · 0.69 |
| `queries-rate` | 1.27 · **1.22** · **1.22** | 2.09 · **1.07** · **1.07** | 3.00 · 1.03 · 0.93 | 441 · **1.39** · **1.18** | 678 · **1.19** · **1.19** | 21.4 · **1.09** · 0.75 |
| `updates-rate` | 1.69 · **1.16** · **1.16** | 2.51 · 1.00 · 1.00 | 3.41 · 1.02 · 1.02 | 546 · **1.22** · **1.22** | 999 · **1.06** · **1.06** | 22.0 · **1.09** · 0.78 |
| `page-rate` | 0.76 · **1.44** · **1.06** | 1.40 · **1.29** · 0.33 | 2.01 · **1.06** · 0.36 | 130 · **1.86** · 0.93 | 196 · **1.26** · **1.26** | 25.0 · **1.23** · 0.80 |

## When the database goes wrong

Every service stood the five cases of the first input on both machines: requests are served again within two seconds of the end of the trouble. With the second input all stood but in `silent`, where the connections that are open never answer again and new ones do: both of Go's services and Rust's with `sqlx` stood it, SG's did not, in which three or four transfers of each round were not over after thirty seconds ([why](slower-than-c.md#a-database-against-go-and-rust); [mended since](../design/decisions/2027-01-02.md#the-driver-of-postgresql-lets-go-sooner)), and neither did Rust's with `deadpool`, which did not serve again before the run ended, 22 seconds later. No service lost money in any case. Each cell is **requests not served · the first right answer after the trouble · the slowest right answer**, of some 5,600 to 11,000 requests; [the trial](../trials/server/outage/README.md) says what is done in each case. **The slowest right answer is SG's in most cases, and the trouble is not why**: as a run begins hardly a connection is open, and 20 reports that come at once log in 20 times, which costs SG's driver more than the others ([connections opened](slower-than-c.md#a-database-against-go-and-rust)). Tried apart on Linux on the Mac, with four processors and the case `panic`: 20 or 21 of SG's 25 slowest answers are of those first reports, whose middle one takes 78 to 80 ms where Go's and Rust's take 51.

The first input:

| Case | SG | Go pgxpool | Go database/sql | Rust deadpool | Rust sqlx |
|---|---:|---:|---:|---:|---:|
| `restart`, x86-64 | 60 · 77 ms · 140 ms | 62 · 28 ms · 91 ms | 66 · 21 ms · 78 ms | 60 · 35 ms · 86 ms | 18 · 18 ms · 177 ms |
| `restart`, Arm | 36 · 17 ms · 113 ms | 49 · 15 ms · 60 ms | 50 · 19 ms · 65 ms | 36 · 14 ms · 60 ms | 17 · 34 ms · 166 ms |
| `silent`, x86-64 | 4,097 · 174 ms · 2,000 ms | 4,046 · 70 ms · 2,001 ms | 4,111 · 14 ms · 2,000 ms | 4,361 · 675 ms · 2,001 ms | 4,059 · 11 ms · 1,980 ms |
| `silent`, Arm | 4,093 · 163 ms · 1,999 ms | 4,031 · 49 ms · 2,000 ms | 4,100 · 7 ms · 2,000 ms | 4,358 · 656 ms · 2,001 ms | 4,060 · 20 ms · 1,975 ms |
| `cut`, x86-64 | 6 · 1 ms · 123 ms | 100 · 1 ms · 66 ms | 98 · 1 ms · 64 ms | 0 · 1 ms · 66 ms | 0 · 1 ms · 71 ms |
| `cut`, Arm | 4 · 1 ms · 113 ms | 100 · 1 ms · 58 ms | 98 · 1 ms · 61 ms | 1 · 1 ms · 59 ms | 0 · 1 ms · 62 ms |
| `full`, x86-64 | 645 · 0 ms · 128 ms | 1,631 · 1 ms · 70 ms | 960 · 1 ms · 69 ms | 1,650 · 0 ms · 70 ms | 110 · 0 ms · 97 ms |
| `full`, Arm | 913 · 1 ms · 102 ms | 1,625 · 0 ms · 55 ms | 1,034 · 1 ms · 60 ms | 1,644 · 0 ms · 56 ms | 110 · 0 ms · 80 ms |
| `panic`, x86-64 | 0 · 0 ms · 126 ms | 0 · 1 ms · 69 ms | 0 · 0 ms · 66 ms | 0 · 2 ms · 64 ms | 0 · 1 ms · 70 ms |
| `panic`, Arm | 0 · 0 ms · 113 ms | 0 · 1 ms · 57 ms | 0 · 1 ms · 59 ms | 0 · 1 ms · 59 ms | 0 · 0 ms · 60 ms |

The second input:

| Case | SG | Go pgxpool | Go database/sql | Rust deadpool | Rust sqlx |
|---|---:|---:|---:|---:|---:|
| `restart`, x86-64 | 2,540 · 19 ms · 118 ms | 2,540 · 13 ms · 59 ms | 2,546 · 10 ms · 60 ms | 2,540 · 13 ms · 60 ms | 1,613 · 99 ms · 2,000 ms |
| `restart`, Arm | 2,532 · 15 ms · 95 ms | 2,531 · 8 ms · 43 ms | 2,531 · 9 ms · 44 ms | 2,530 · 9 ms · 43 ms | 1,580 · 30 ms · 1,999 ms |
| `silent`, x86-64 | 70 · 1,989 ms · 2,001 ms · **fell** | 7,498 · 16,939 ms · 1,999 ms | 90 · 1,982 ms · 1,999 ms | 11,012 · never · 60 ms · **fell** | 20 · 1,981 ms · 1,975 ms |
| `silent`, Arm | 20 · 1,964 ms · 1,987 ms · **fell** | 7,501 · 16,963 ms · 2,000 ms | 69 · 1,988 ms · 2,001 ms | 11,008 · never · 43 ms · **fell** | 20 · 1,987 ms · 1,960 ms |
| `cut`, x86-64 | 42 · 36 ms · 121 ms | 100 · 55 ms · 62 ms | 100 · 26 ms · 62 ms | 47 · 27 ms · 63 ms | 0 · 37 ms · 66 ms |
| `cut`, Arm | 43 · 20 ms · 93 ms | 100 · 52 ms · 43 ms | 100 · 17 ms · 45 ms | 47 · 19 ms · 43 ms | 2 · 20 ms · 46 ms |
| `full`, x86-64 | 892 · 6 ms · 150 ms | 880 · 1 ms · 47 ms | 604 · 1 ms · 63 ms | 1,004 · 1 ms · 55 ms | 60 · 2 ms · 233 ms |
| `full`, Arm | 806 · 5 ms · 64 ms | 849 · 1 ms · 42 ms | 691 · 0 ms · 43 ms | 933 · 2 ms · 42 ms | 60 · 1 ms · 206 ms |
| `panic`, x86-64 | 0 · 1 ms · 121 ms | 0 · 2 ms · 58 ms | 0 · 2 ms · 62 ms | 0 · 1 ms · 59 ms | 0 · 0 ms · 64 ms |
| `panic`, Arm | 0 · 1 ms · 94 ms | 0 · 2 ms · 42 ms | 0 · 0 ms · 43 ms | 0 · 2 ms · 43 ms | 0 · 1 ms · 47 ms |

## The programs themselves

How long each takes to build, and how large it is without the names a debugger reads, as [the page of builds](build.md) has it: the plain build of each language, medians of three builds from nothing and five after an edit.

| Program | Lines, SG / Go / Rust | The program, KB, x86-64 | From nothing, s, x86-64 | Arm | After an edit, s, x86-64 | Arm |
|---|---:|---:|---:|---:|---:|---:|
| `std/sql` | 740 / 1,008 / 692 | 1,900 / 2,297 / 1,757 | 3.14 / 4.39 / 3.76 | 3.00 / 4.47 / 3.98 | 0.19 / 0.22 / 1.08 | 0.22 / 0.24 / 1.29 |
| `std/postgres` | 688 / 1,475 / 1,105 | 1,113 / 9,993 / 2,741 | 5.28 / 10.40 / 23.58 | 5.04 / 9.29 / 22.13 | 0.29 / 0.45 / 5.78 | 0.31 / 0.46 / 5.49 |
| `std/pool` | 399 / 658 / 460 | 744 / 9,829 / 2,087 | 3.24 / 10.47 / 16.52 | 3.00 / 9.62 / 15.76 | 0.24 / 0.45 / 3.57 | 0.26 / 0.44 / 3.47 |
| `load` | 275 / 219 / 212 | 646 / 9,834 / 1,885 | 2.94 / 10.12 / 17.00 | 2.65 / 8.96 / 15.66 | 0.21 / 0.39 / 2.86 | 0.22 / 0.40 / 2.78 |
| `report` | 134 / 183 / 134 | 744 / 9,923 / 1,887 | 3.59 / 10.19 / 16.83 | 3.24 / 9.22 / 16.05 | 0.25 / 0.38 / 2.50 | 0.27 / 0.42 / 2.57 |
| the service of `outage` | 125 / 230 / 191 | 2,764 / 10,834 / 2,223 | 9.52 / 11.21 / 20.86 | 8.46 / 10.46 / 20.06 | 0.64 / 0.46 / 3.31 | 0.70 / 0.49 / 3.48 |
| the server of `sql` | 211 / 201 / 73 | 2,895 / 10,875 / 1,880 | 10.60 / 11.29 / 28.84 | 9.58 / 10.69 / 30.84 | 0.68 / 0.46 / 12.91 | 0.76 / 0.50 / 15.19 |

SG's programs take the least time of the three to build from nothing. After an edit they are as fast as Go's or faster, but for the two with a web server in them, where Go's are; Rust's take the longest. They are the smallest but for `std/sql` and those same two, where Rust's are. The driver of SG calls libpq, which the system has and which is not counted in its size; the drivers of Go and Rust are in theirs.

## Where SG is past the line

"Not looked into" means just that; a second input is not a reason to mend anything for this page.

| Case | What is seen | Why | What is done about it |
|---|---|---|---|
| SQLite, rows put in | 1.48 / 1.54 and 1.40 / 1.43 times Rust; Go's are slower | Our library: an insert is 9,050 instructions, 5,490 of them SQLite's own, where Rust's whole insert is 7,010 | Open, with a candidate |
| SQLite, rows read | 1.14 / 1.35 and 1.31 / 1.49 times Rust | Our library: the driver puts each column into a list of values, and the program reads it from there | Open, with a candidate |
| SQLite, long texts kept | 1.31 / 1.31 times the memory, in 0.55 / 0.58 of the time | The allocator gives a text past 80 KB a size rounded up | Open |
| SQLite, 300 texts in turn, second input | 1.20 / 1.41 times Rust | 256 statements are kept, so each is prepared anew, as Rust's are, and the oldest is looked for among them all | Open, with a candidate |
| SQLite, values of 10 MB, second input | 1.21 / 1.22 times Rust, 3.17 / 3.27 in memory | Our driver: a value is copied once, out of SQLite into the row, where Rust reads SQLite's own memory; and the bytes of the row before were let go of only after that | The memory mended since, not in these numbers ([4722](../design/decisions/2027-01-02.md#the-driver-of-sqlite-lets-go-sooner)); the copy is open |
| PostgreSQL, 300 and 600 texts in turn, second input | 1.51 / 1.89 and 1.16 / 1.43 times the best | 256 statements are kept where the others keep 512 or all | Open, with a candidate |
| PostgreSQL, rows of ten kinds, second input | 1.58 / 1.22 times the best | Rust's reads the connection in a task of its own; and our work for a row | Open, with a candidate |
| PostgreSQL, a thousand rows put in by a trip | 1.15 / 1.14 times Go, 1.34 / 1.54 in processor | Our library: values go as text | Open, with a candidate |
| The pool and the servers, a session for each owner | 2.18 / 1.59 times the best; `query` gives 1.60 / 1.66 times fewer answers | A choice of safety: what one request leaves in a session is not there for the next. Half of what lies between SG and the best server, as measured | Nothing for the choice; its price is looked at again |
| The pool, connections opened | 2.04 / 2.38 times the best, 4.87 / 5.87 in processor | The system: libpq and OpenSSL take the password anew in each of 4,096 rounds | Open: a driver of our own |
| The pool, what a connection read last, second input | 9.74 / 8.65 times the memory | Our driver kept the values of the last row for the next one to be written over them | Mended since, not in these numbers ([4707](../design/decisions/2027-01-02.md#the-driver-of-postgresql-lets-go-sooner)) |
| Everything that asks PostgreSQL but the second input of `report` | One row by its key takes 3.68 / 5.23 times the memory | The system: the libraries libpq brings along, 11 MB | Open: a driver of our own |
| The servers, `page` | 1.86 / 1.34 times fewer answers than Rust | Our library: the row and its JSON made | Not looked into further |
| A service whose connections go silent, second input | Three or four requests in a round not over after 30 s | The rollback waited for an answer on the silent connection | Mended since, not in these numbers ([4708](../design/decisions/2027-01-02.md#the-driver-of-postgresql-lets-go-sooner)) |

## What was mended

Between the first run of the first inputs, on the night to 1 January 2027, and this one, for every program and not for a case, each with its numbers in [the decisions of that day](../design/decisions/2027-01-01.md):
what puts a session back goes in the trip of the first command (4665), a reader keeps the token of its limit from row to row (4666), what an error carries stands apart, so that a result is 40 bytes and not 184 (4668), a loop that only waits for its next row is compiled as a loop (4669), a socket of C is watched
by the ring of its thread (4672) or by one call where there is none (4687), rows come as PostgreSQL's own bytes (4681, 4686, 4690) and a `numeric` becomes a `decimal` with no text between (4693), a `select` without values is kept prepared (4682), the driver of SQLite keeps what it knows of a statement (4683),
and a command lends the pieces the program wrote (4684). Before them 10 and 9 of the 31 cases were on the line in time on x86-64 and on Arm. What is open is in [Slower than C](slower-than-c.md#a-database-against-go-and-rust).

**Things to know of these runs.**

- **One of the second inputs was not unseen.** `wide`, 1,000,000 rows of ten kinds, was run once by mistake on 1 January 2027, one round of it in the place of three, while the rows of a reader were made to come as bytes (4690). What it told of the memory was not acted on for its sake.
- **SG puts a session back for each new owner of a connection, and the others do not.** It is against SG in every case of the pool but the first of the second inputs, where all of them do, and in every server.
- **Two jobs were started again.** A program of Rust's `sqlx` ended with an error in the second input of 10,000 tasks ("pool timed out while waiting for an open connection"), which it does in some three of 140 runs, and the job of the pool on x86-64 was started again with nothing changed; the tables hold only runs that ended well. Go's program of SQLite took 131 MB where the trial allowed 128 in its second input of 10 MB a value, and the job was started again on both machines with 256 for every language.

**The database is closed** with these cases past the line, on 2 January 2027 ([choice 4699](../design/decisions/2027-01-02.md#the-database-is-closed)): no more is mended for this page alone, and every case is run again, with both inputs, when the last module has been through.

## Running it again

```sh
python3 trials/measure.py std/sql std/postgres std/pool std/load std/report
python3 trials/web_sql.py --rounds 5
python3 trials/outage.py
```

On a server of GitHub each of the six parts took from 21 minutes, SQLite, to an hour and 41 minutes, PostgreSQL over one connection on Arm, and with `--closing`, for the second inputs, from 20 minutes to three hours and 8 minutes, the same two.
