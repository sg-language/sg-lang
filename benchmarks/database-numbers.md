# A database against Go and Rust: every number

The runs [the page of the database](database.md) sums up, which says when, on what and how they were taken, and where SG is past the line and why.

Each cell is **seconds · seconds of the processor · MB at most**, and where PostgreSQL is asked **· seconds of PostgreSQL's own processors**, medians of ten rounds. Under Go and Rust stands the build that was quickest, with what it was built with in brackets where that is not the first choice of its people:
`database/sql` for Go, where the other is `pgx` itself, and `sqlx` for Rust, where the other is `tokio-postgres`; [the page of the trials](../trials/std/database.md) says what each is. Each of Rust's is the quicker of `cargo build --release` and the same tuned.
The last columns are SG divided by the best build of Go or Rust in that measure, whichever it is: below 1 SG is better, in bold it is past the line. How often a case is repeated differs between the two inputs, so their seconds are not to be compared.
At a steady rate the seconds only say how long was asked, and the column of the time holds the middle answers to each other. For the servers and the services stand the tables their own trials make, with the builds side by side.

## x86-64, the first input

### SQLite, on EPYC 9V74

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 1,000,000 users put in | 1.003 · 1.003 · 6.5 | 1.532 · 1.576 · 14.4 | 0.676 · 0.676 · 6.0 | **1.48** | **1.48** | **1.12** |
| 1,000,000 users read into a list, 5 times | 1.251 · 1.250 · 82.6 | 3.116 · 4.021 · 271.3 | 1.101 · 1.101 · 81.6 | **1.14** | **1.14** | 1.01 |
| 2,000 users put in one by one, each with 20 articles of 20 comments | 1.629 · 1.628 · 6.2 | 2.052 · 2.173 · 14.5 | 1.286 · 1.286 · 5.7 | **1.27** | **1.27** | **1.12** |
| 100 users looked up with all that is theirs, 20 times | 0.657 · 0.657 · 10.8 | 1.376 · 1.752 · 27.7 | 0.599 · 0.599 · 11.2 | **1.10** | **1.10** | 0.96 |
| 200 users, 20,000 articles and 400,000 comments put in | 0.575 · 0.575 · 6.4 | 0.747 · 0.769 · 14.1 | 0.422 · 0.422 · 5.8 | **1.36** | **1.36** | **1.12** |
| all of them read by one join, 5 times | 1.449 · 1.448 · 37.8 | 2.959 · 3.673 · 129.9 | 1.382 · 1.382 · 63.7 | 1.05 | 1.05 | 0.59 |
| 10 users read 200,000 times | 2.068 · 2.067 · 4.0 | 2.858 · 2.948 · 12.1 | 1.908 · 1.908 · 3.4 | **1.08** | **1.08** | **1.16** |
| 100 users read 20,000 times | 0.588 · 0.587 · 4.0 | 1.105 · 1.160 · 12.1 | 0.493 · 0.493 · 3.4 | **1.19** | **1.19** | **1.16** |
| 1,000 users read 2,000 times | 0.430 · 0.430 · 4.1 | 0.925 · 0.971 · 12.1 | 0.343 · 0.343 · 3.6 | **1.25** | **1.25** | **1.15** |
| 10,000 users with addresses of 50 KB, 8 times | 1.618 · 1.618 · 539.7 | 1.860 · 1.930 · 1041.4 | 2.822 · 2.821 · 483.2 | 0.87 | 0.84 | **1.12** |
| 10,000 users with addresses of 100 KB, 4 times | 1.298 · 1.297 · 1260.9 | 1.870 · 1.922 · 1587.1 | 2.893 · 2.893 · 960.2 | 0.69 | 0.67 | **1.31** |
| 10,000 users with addresses of 200 KB, twice | 1.325 · 1.325 · 2513.3 | 2.415 · 2.446 · 3171.8 | 2.946 · 2.946 · 1914.0 | 0.55 | 0.54 | **1.31** |
| 1,000,000 users read by each of 2 tasks | 0.274 · 0.535 · 161.7 | 0.923 · 2.110 · 378.6 | 0.255 · 0.500 · 159.8 | **1.07** | **1.07** | 1.01 |
| 1,000,000 users read by each of 4 tasks | 0.431 · 1.566 · 313.1 | 1.550 · 5.506 · 745.3 | 0.390 · 1.492 · 316.6 | **1.11** | 1.05 | 0.99 |
| 1,000,000 users read by each of 8 tasks | 0.840 · 3.143 · 489.5 | 2.836 · 10.518 · 1391.2 | 0.782 · 2.981 · 546.4 | **1.07** | 1.05 | 0.93 |

### PostgreSQL, over one connection, on Xeon 6975P

| Case | SG | Go | Rust | Time | Processor | Memory | PostgreSQL |
|---|---:|---:|---:|---:|---:|---:|---:|
| one row by its key, 100,000 times | 2.415 · 1.148 · 14.9 · 1.33 | 3.294 · 2.977 · 15.6 · 1.42 | 4.169 · 2.410 · 4.3 · 1.57 (sqlx) | 0.73 | 0.48 | **3.68** | 0.94 |
| 1,000,000 rows of 5 columns, 10 times, none kept | 2.064 · 2.073 · 15.3 · 1.74 | 2.330 · 2.123 · 16.5 · 2.34 | 2.281 · 2.579 · 4.1 · 2.28 | 0.90 | 0.98 | **3.72** | 1.05 |
| 100 rows into a list of structs, 20,000 times | 1.827 · 1.046 · 15.1 · 1.00 | 2.839 · 2.732 · 16.3 · 0.93 | 2.547 · 1.752 · 4.3 · 0.94 (sqlx) | 0.72 | 0.60 | **3.55** | **1.09** |
| 100,000 rows put in, a command each | 2.509 · 1.148 · 14.9 · 1.43 | 3.466 · 3.112 · 15.4 · 1.49 | 4.260 · 2.462 · 4.3 · 1.64 (sqlx) | 0.72 | 0.47 | **3.64** | 0.96 |
| 1,000,000 rows put in, 1,000 commands in a trip | 4.843 · 1.409 · 17.1 · 4.20 | 4.202 · 1.050 · 16.1 · 3.71 | 9.050 · 10.321 · 6.3 · 8.84 | **1.15** | **1.34** | **2.70** | **1.13** |
| 20,000 transactions of pgbench | 3.787 · 1.603 · 14.9 · 2.25 | 4.960 · 4.327 · 16.0 · 2.38 (database/sql) | 6.220 · 3.462 · 4.3 · 2.54 (sqlx) | 0.76 | 0.46 | **3.61** | 0.95 |
| 10,000 texts of 1 MB | 14.058 · 4.094 · 22.4 · 12.37 | 12.943 · 4.058 · 20.6 · 12.37 | 13.532 · 3.276 · 8.9 · 11.99 (sqlx) | **1.09** | **1.25** | **2.77** | 1.03 |
| one row 100,000 times, each command with a limit | 2.448 · 1.161 · 14.9 · 1.34 | 3.292 · 3.147 · 16.2 · 1.35 (database/sql) | 4.206 · 2.507 · 4.3 · 1.58 (sqlx) | 0.74 | 0.46 | **3.59** | 0.99 |

With PostgreSQL's `COPY`, which `std.sql` has no call for, 1,000,000 rows put in, 1,000 commands in a trip: Rust 0.881 · 0.275 · 5.0 · 0.89, Go 0.919 · 0.459 · 16.3 · 0.92.

### PostgreSQL, through a pool, on Xeon Platinum 8573C

| Case | SG | Go | Rust | Time | Processor | Memory | PostgreSQL |
|---|---:|---:|---:|---:|---:|---:|---:|
| one task, a row by its key 100,000 times | 5.888 · 2.112 · 14.7 · 3.24 | 4.609 · 2.816 · 15.7 · 1.89 | 7.635 · 5.375 · 3.8 · 1.95 | **1.28** | 0.75 | **3.83** | **1.71** |
| 1,000 tasks, 20 connections, 200,000 rows | 5.743 · 5.390 · 18.3 · 11.39 | 2.632 · 3.528 · 23.8 · 5.13 | 2.654 · 3.258 · 6.5 · 5.35 | **2.18** | **1.70** | **3.00** | **2.27** |
| 10,000 tasks at once, 20 connections, a second to wait | 1.171 · 0.262 · 36.9 · 0.36 | 1.158 · 0.285 · 68.5 · 0.24 | 1.098 · 0.154 · 25.4 · 0.24 | **1.07** | **1.70** | **1.45** | **1.50** |
| a steady rate, 40% of what the slowest does: 13,900 a second | 5.154 · 2.179 · 22.0 · 3.51 | 5.078 · 2.045 · 31.3 · 1.83 (database/sql) | 5.081 · 1.384 · 11.7 · 2.03 | **1.37** | **1.66** | **1.97** | **1.92** |
| a steady rate, 70% of what the slowest does: 24,300 a second | 5.154 · 3.355 · 21.4 · 6.11 | 5.080 · 4.001 · 26.5 · 2.87 | 5.083 · 2.203 · 12.1 · 3.26 | **3.74** | **1.60** | **1.84** | **2.13** |
| 100 connections given back | 0.682 · 0.428 · 17.0 · 0.47 | 0.363 · 0.137 · 18.5 · 0.46 (database/sql) | 0.334 · 0.088 · 6.0 · 0.47 (sqlx) | **2.04** | **4.87** | **3.26** | 1.02 |

### The programs `load` and `report`, on Xeon Platinum 8370C CPU @ 2.80GHz

| Case | SG | Go | Rust | Time | Processor | Memory | PostgreSQL |
|---|---:|---:|---:|---:|---:|---:|---:|
| `load`: 250 MB of orders read, checked and put in | 22.526 · 5.368 · 18.5 · 19.18 | 27.297 · 14.994 · 17.3 · 17.11 | 30.563 · 21.137 · 12.4 · 29.26 (fast) | 0.83 | 0.36 | **2.83** | **1.12** |
| `report`: 5,000,000 sales of 20,000 customers | 2.183 · 2.200 · 21.9 · 1.66 | 13.560 · 18.734 · 27.0 · 1.78 (klauspost) | 2.558 · 3.051 · 20.5 · 1.69 (fast) | 0.85 | 0.72 | **1.83** | 1.00 |

## Arm, the first input

### SQLite, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 1,000,000 users put in | 1.055 · 1.054 · 6.4 | 1.652 · 1.694 · 14.0 | 0.684 · 0.684 · 5.5 | **1.54** | **1.54** | **1.16** |
| 1,000,000 users read into a list, 5 times | 1.546 · 1.546 · 82.5 | 3.412 · 4.054 · 265.1 | 1.143 · 1.143 · 81.1 | **1.35** | **1.35** | 1.02 |
| 2,000 users put in one by one, each with 20 articles of 20 comments | 1.613 · 1.612 · 6.1 | 2.138 · 2.225 · 13.9 | 1.225 · 1.225 · 5.2 | **1.32** | **1.32** | **1.17** |
| 100 users looked up with all that is theirs, 20 times | 0.786 · 0.785 · 10.6 | 1.525 · 1.783 · 27.2 | 0.645 · 0.645 · 10.6 | **1.22** | **1.22** | 1.00 |
| 200 users, 20,000 articles and 400,000 comments put in | 0.597 · 0.597 · 6.2 | 0.811 · 0.829 · 13.7 | 0.439 · 0.438 · 5.3 | **1.36** | **1.36** | **1.16** |
| all of them read by one join, 5 times | 1.784 · 1.783 · 37.7 | 3.338 · 3.862 · 134.7 | 1.496 · 1.495 · 63.4 | **1.19** | **1.19** | 0.60 |
| 10 users read 200,000 times | 1.475 · 1.475 · 3.7 | 2.464 · 2.545 · 11.4 | 1.211 · 1.211 · 2.8 | **1.22** | **1.22** | **1.31** |
| 100 users read 20,000 times | 0.636 · 0.636 · 3.8 | 1.322 · 1.380 · 11.4 | 0.436 · 0.436 · 2.8 | **1.46** | **1.46** | **1.33** |
| 1,000 users read 2,000 times | 0.551 · 0.550 · 3.9 | 1.207 · 1.253 · 11.2 | 0.361 · 0.360 · 3.0 | **1.53** | **1.53** | **1.32** |
| 10,000 users with addresses of 50 KB, 8 times | 1.533 · 1.533 · 539.5 | 1.650 · 1.707 · 1035.6 | 2.298 · 2.298 · 482.6 | 0.93 | 0.90 | **1.12** |
| 10,000 users with addresses of 100 KB, 4 times | 1.229 · 1.229 · 1260.7 | 1.614 · 1.656 · 1662.2 | 2.214 · 2.213 · 959.6 | 0.76 | 0.74 | **1.31** |
| 10,000 users with addresses of 200 KB, twice | 1.223 · 1.222 · 2513.1 | 2.095 · 2.112 · 3271.6 | 2.247 · 2.247 · 1913.5 | 0.58 | 0.58 | **1.31** |
| 1,000,000 users read by each of 2 tasks | 0.323 · 0.635 · 161.6 | 0.854 · 1.836 · 353.2 | 0.261 · 0.509 · 159.5 | **1.24** | **1.25** | 1.01 |
| 1,000,000 users read by each of 4 tasks | 0.363 · 1.281 · 312.1 | 1.045 · 3.657 · 740.9 | 0.273 · 1.015 · 316.2 | **1.33** | **1.26** | 0.99 |
| 1,000,000 users read by each of 8 tasks | 0.684 · 2.536 · 511.7 | 1.950 · 7.059 · 1416.1 | 0.546 · 2.036 · 542.5 | **1.25** | **1.25** | 0.94 |

### PostgreSQL, over one connection, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory | PostgreSQL |
|---|---:|---:|---:|---:|---:|---:|---:|
| one row by its key, 100,000 times | 5.026 · 2.024 · 15.8 · 2.91 | 5.456 · 3.063 · 14.8 · 2.91 | 5.267 · 1.911 · 3.3 · 2.88 (sqlx) | 0.95 | **1.06** | **5.23** | 1.02 |
| 1,000,000 rows of 5 columns, 10 times, none kept | 2.944 · 2.915 · 16.3 · 2.89 | 3.503 · 2.236 · 15.7 · 3.51 | 3.656 · 3.302 · 3.6 · 3.66 | 0.84 | **1.30** | **5.37** | **1.25** |
| 100 rows into a list of structs, 20,000 times | 3.312 · 1.750 · 15.9 · 1.99 | 4.947 · 4.099 · 15.9 · 1.84 (database/sql) | 3.455 · 2.148 · 3.1 · 1.96 | 0.96 | 0.81 | **5.13** | **1.08** |
| 100,000 rows put in, a command each | 5.301 · 2.009 · 15.9 · 3.27 | 5.655 · 3.145 · 14.6 · 3.05 | 5.423 · 1.986 · 3.3 · 2.98 (sqlx) | 0.98 | 1.01 | **5.24** | **1.10** |
| 1,000,000 rows put in, 1,000 commands in a trip | 6.855 · 2.085 · 17.9 · 5.86 | 6.005 · 1.357 · 15.1 · 5.25 | 17.894 · 13.546 · 5.8 · 17.50 | **1.14** | **1.54** | **3.46** | **1.12** |
| 20,000 transactions of pgbench | 8.239 · 2.681 · 15.8 · 5.48 | 8.886 · 4.329 · 14.7 · 5.36 | 8.683 · 2.725 · 3.3 · 5.32 (sqlx) | 0.95 | 0.98 | **5.31** | 1.03 |
| 10,000 texts of 1 MB | 16.659 · 3.659 · 21.0 · 15.00 | 16.586 · 5.494 · 19.1 · 15.47 | 16.389 · 3.669 · 13.0 · 14.97 | 1.02 | 1.00 | **2.95** | 1.00 |
| one row 100,000 times, each command with a limit | 5.068 · 2.024 · 15.8 · 2.96 | 6.227 · 3.830 · 14.9 · 3.01 | 5.369 · 2.011 · 3.3 · 2.93 (sqlx) | 0.94 | 1.01 | **5.28** | 1.02 |

With PostgreSQL's `COPY`, which `std.sql` has no call for, 1,000,000 rows put in, 1,000 commands in a trip: Rust 1.133 · 0.269 · 3.6 · 1.15, Go 1.124 · 0.496 · 15.6 · 1.13.

### PostgreSQL, through a pool, on Neoverse V3

| Case | SG | Go | Rust | Time | Processor | Memory | PostgreSQL |
|---|---:|---:|---:|---:|---:|---:|---:|
| one task, a row by its key 100,000 times | 3.972 · 1.514 · 15.6 · 2.18 | 3.080 · 1.969 · 14.7 · 1.23 | 4.621 · 2.816 · 2.9 · 1.23 | **1.29** | 0.77 | **5.36** | **1.77** |
| 1,000 tasks, 20 connections, 200,000 rows | 4.216 · 3.319 · 19.3 · 8.32 | 2.687 · 2.758 · 23.0 · 5.31 | 2.653 · 2.196 · 5.1 · 5.33 | **1.59** | **1.51** | **3.79** | **1.58** |
| 10,000 tasks at once, 20 connections, a second to wait | 1.125 · 0.179 · 37.5 · 0.24 | 1.096 · 0.178 · 67.6 · 0.18 | 1.066 · 0.096 · 24.5 · 0.18 | **1.06** | **1.86** | **1.53** | **1.37** |
| a steady rate, 40% of what the slowest does: 15,300 a second | 5.113 · 1.435 · 23.0 · 2.83 | 5.053 · 1.331 · 32.0 · 1.87 (database/sql) | 5.055 · 0.995 · 10.8 · 2.11 | **1.08** | **1.48** | **2.22** | **1.51** |
| a steady rate, 70% of what the slowest does: 26,700 a second | 5.116 · 2.281 · 26.1 · 5.23 | 5.053 · 2.405 · 32.3 · 3.12 (database/sql) | 5.053 · 1.610 · 15.0 · 3.51 | **1.07** | **1.42** | **1.74** | **1.67** |
| 100 connections given back | 0.525 · 0.364 · 18.0 · 0.29 | 0.232 · 0.084 · 17.9 · 0.29 (database/sql) | 0.221 · 0.062 · 5.0 · 0.29 (sqlx) | **2.38** | **5.87** | **4.20** | 1.00 |

### The programs `load` and `report`, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory | PostgreSQL |
|---|---:|---:|---:|---:|---:|---:|---:|
| `load`: 250 MB of orders read, checked and put in | 22.029 · 5.653 · 19.6 · 18.42 | 24.682 · 10.928 · 16.6 · 16.92 | 38.655 · 20.652 · 11.9 · 37.38 (fast) | 0.89 | 0.52 | **3.49** | **1.09** |
| `report`: 5,000,000 sales of 20,000 customers | 2.746 · 2.749 · 22.6 · 1.63 | 12.481 · 16.172 · 27.2 · 1.64 (klauspost) | 2.179 · 2.533 · 19.9 · 1.63 (fast) | **1.26** | **1.09** | **2.05** | 1.01 |

## x86-64, the second input

### SQLite, on EPYC 9V74

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 200,000 rows of 12 columns put in, half of what may be null | 0.517 · 0.517 · 5.9 | 0.833 · 0.870 · 13.8 | 0.369 · 0.368 · 5.2 | **1.40** | **1.40** | **1.12** |
| those rows read one after another, 5 times | 1.090 · 1.090 · 5.8 | 3.043 · 3.190 · 13.9 | 1.187 · 1.187 · 5.0 | 0.92 | 0.92 | **1.16** |
| 5,000 users put in one by one, each with 5 articles of 20 comments, past ASCII | 2.109 · 2.108 · 6.1 | 2.656 · 2.920 · 14.4 | 1.803 · 1.803 · 5.6 | **1.17** | **1.17** | **1.12** |
| 1,000 users looked up with all that is theirs, 10 times | 1.931 · 1.930 · 21.0 | 3.266 · 4.105 · 59.1 | 1.887 · 1.886 · 23.9 | 1.02 | 1.02 | 0.88 |
| the join of 400,000 rows, each into one struct, 5 times | 2.211 · 2.210 · 85.9 | 3.931 · 4.840 · 261.7 | 2.050 · 2.049 · 96.9 | **1.08** | **1.08** | 0.89 |
| one user read 1,000,000 times | 10.806 · 10.804 · 3.9 | 12.748 · 13.078 · 11.9 | 10.119 · 10.118 · 3.3 | **1.07** | **1.07** | **1.15** |
| 300 texts that differ, 1,000 times | 5.117 · 5.116 · 4.7 | 6.041 · 6.199 · 12.9 | 4.273 · 4.273 · 3.5 | **1.20** | **1.20** | **1.36** |
| 100 runs of 10 MB, 4 times, none kept | 1.293 · 1.293 · 42.1 | 1.572 · 1.956 · 121.9 | 1.066 · 1.065 · 13.3 | **1.21** | **1.21** | **3.17** |
| 8 tasks read 200,000 users 5 times beside one that writes 5,000 times | 1.176 · 4.395 · 26.1 | 2.761 · 10.542 · 40.1 | 0.895 · 3.400 · 24.3 | **1.31** | **1.29** | **1.08** |

### PostgreSQL, over one connection, on EPYC 9V74

| Case | SG | Go | Rust | Time | Processor | Memory | PostgreSQL |
|---|---:|---:|---:|---:|---:|---:|---:|
| 300 texts that differ, 300 times | 6.530 · 1.806 · 15.2 · 4.88 | 4.316 · 3.614 · 15.6 · 1.85 | 5.476 · 4.050 · 4.4 · 1.86 | **1.51** | 0.50 | **3.47** | **2.64** |
| 600 texts that differ, 150 times | 6.564 · 1.827 · 15.2 · 4.87 | 14.999 · 10.638 · 15.5 · 7.61 | 5.635 · 4.079 · 4.6 · 1.97 | **1.16** | 0.45 | **3.43** | **2.48** |
| 1,000,000 rows of 10 kinds, half of what may be null, 3 times | 2.821 · 2.849 · 15.3 · 1.83 | 3.802 · 4.047 · 16.5 · 1.40 | 1.791 · 2.220 · 4.2 · 1.75 | **1.58** | **1.28** | **3.66** | **1.31** |
| one row of 40 columns into a struct, 100,000 times | 4.531 · 2.485 · 15.1 · 2.22 | 5.444 · 4.663 · 16.0 · 2.16 | 4.681 · 2.544 · 4.3 · 2.10 (sqlx) | 0.97 | 0.98 | **3.70** | 1.05 |
| 100,000 rows put in, each in a transaction, its number given back | 4.479 · 1.871 · 14.9 · 2.80 | 5.278 · 3.974 · 15.5 · 2.57 | 4.857 · 2.338 · 4.3 · 2.53 (sqlx) | 0.92 | 0.80 | **3.64** | **1.11** |
| 20,000 trips of ten commands of six kinds | 48.684 · 0.848 · 14.9 · 47.97 | 48.803 · 1.514 · 15.6 · 47.79 | 50.159 · 4.290 · 4.2 · 49.27 | 1.00 | 0.56 | **3.58** | 1.00 |
| 8 tasks with 2,000 transactions each, serializable | 5.353 · 2.561 · 15.3 · 3.99 | 5.771 · 3.529 · 15.8 · 3.83 | 4.971 · 1.840 · 4.4 · 3.82 | **1.08** | **1.39** | **3.48** | 1.05 |
| 50,000 documents of 20 KB into structs | 8.517 · 4.054 · 15.2 · 5.37 | 13.654 · 10.945 · 16.2 · 5.39 | 9.089 · 4.753 · 4.4 · 5.41 (sqlx) | 0.94 | 0.85 | **3.52** | 1.00 |
| 200 commands cut after 20 ms, and what is asked after | 4.418 · 0.069 · 14.9 · 0.40 | 24.441 · 0.198 · 12.0 · 0.54 | 4.385 · 0.056 · 4.1 · 0.42 | 1.01 | **1.23** | **3.67** | 0.98 |

### PostgreSQL, through a pool, on EPYC 9V74

| Case | SG | Go | Rust | Time | Processor | Memory | PostgreSQL |
|---|---:|---:|---:|---:|---:|---:|---:|
| one task, 50,000 owners that change a setting | 4.499 · 2.076 · 14.7 · 2.59 | 7.359 · 5.664 · 15.6 · 3.56 | 9.622 · 6.792 · 3.9 · 3.57 | 0.61 | 0.37 | **3.79** | 0.73 |
| 1,000 tasks, 5 connections, 50,000 transactions of three commands | 4.427 · 5.483 · 18.4 · 8.74 | 3.674 · 4.903 · 20.5 · 7.00 | 3.510 · 3.679 · 5.9 · 6.92 | **1.26** | **1.49** | **3.14** | **1.26** |
| 10,000 tasks at once, 20 connections, one in ten gives up after 50 ms | 1.144 · 0.249 · 36.0 · 0.36 | 1.147 · 0.287 · 68.8 · 0.25 | 1.094 · 0.162 · 25.4 · 0.25 | 1.05 | **1.54** | **1.41** | **1.44** |
| 1,000 rows a second, one command in ten taking 100 ms | 5.225 · 0.355 · 19.1 · 0.37 | 5.173 · 0.303 · 20.1 · 0.29 | 5.169 · 0.176 · 6.5 · 0.34 | **1.32** | **2.02** | **3.02** | **1.28** |
| 100 connections that each read a text of 10 MB | 2.928 · 1.071 · 2018.5 · 2.37 | 2.371 · 0.695 · 207.3 · 2.37 (database/sql) | 2.690 · 0.778 · 980.7 · 2.52 | **1.23** | **1.54** | **9.74** | 1.00 |

### The programs `load` and `report`, on EPYC 9V45

| Case | SG | Go | Rust | Time | Processor | Memory | PostgreSQL |
|---|---:|---:|---:|---:|---:|---:|---:|
| `load`: 250 MB of orders with long notes, one in ten wrong | 7.880 · 2.359 · 18.6 · 6.49 | 9.805 · 5.377 · 18.0 · 6.04 | 11.876 · 9.484 · 14.5 · 11.17 (fast) | 0.80 | 0.44 | **2.61** | **1.08** |
| `report`: 5,000,000 sales of 500,000 customers | 3.402 · 3.403 · 145.8 · 1.09 | 15.618 · 23.009 · 435.4 · 1.11 | 3.345 · 3.856 · 266.5 · 1.07 (fast) | 1.02 | 0.88 | 0.65 | 1.03 |

## Arm, the second input

### SQLite, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 200,000 rows of 12 columns put in, half of what may be null | 0.398 · 0.398 · 5.7 | 0.689 · 0.716 · 13.3 | 0.279 · 0.279 · 5.0 | **1.43** | **1.43** | **1.15** |
| those rows read one after another, 5 times | 0.952 · 0.951 · 5.6 | 2.792 · 2.914 · 13.5 | 0.931 · 0.931 · 4.8 | 1.02 | 1.02 | **1.19** |
| 5,000 users put in one by one, each with 5 articles of 20 comments, past ASCII | 1.437 · 1.437 · 6.0 | 1.974 · 2.106 · 14.1 | 1.159 · 1.159 · 5.1 | **1.24** | **1.24** | **1.17** |
| 1,000 users looked up with all that is theirs, 10 times | 1.716 · 1.716 · 20.8 | 2.615 · 2.944 · 58.8 | 1.565 · 1.565 · 23.5 | **1.10** | **1.10** | 0.89 |
| the join of 400,000 rows, each into one struct, 5 times | 1.948 · 1.948 · 85.8 | 3.318 · 3.830 · 257.5 | 1.646 · 1.646 · 96.6 | **1.18** | **1.18** | 0.89 |
| one user read 1,000,000 times | 4.848 · 4.848 · 3.6 | 6.560 · 6.671 · 11.4 | 4.246 · 4.247 · 2.8 | **1.14** | **1.14** | **1.28** |
| 300 texts that differ, 1,000 times | 3.269 · 3.268 · 4.5 | 4.225 · 4.299 · 12.5 | 2.322 · 2.322 · 3.0 | **1.41** | **1.41** | **1.51** |
| 100 runs of 10 MB, 4 times, none kept | 0.978 · 0.978 · 41.8 | 1.095 · 1.223 · 126.4 | 0.804 · 0.804 · 12.8 | **1.22** | **1.22** | **3.27** |
| 8 tasks read 200,000 users 5 times beside one that writes 5,000 times | 0.727 · 2.638 · 25.8 | 1.785 · 6.509 · 38.3 | 0.488 · 1.816 · 24.2 | **1.49** | **1.46** | **1.07** |

### PostgreSQL, over one connection, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory | PostgreSQL |
|---|---:|---:|---:|---:|---:|---:|---:|
| 300 texts that differ, 300 times | 10.738 · 2.168 · 16.1 · 8.57 | 5.692 · 3.390 · 15.0 · 3.02 | 7.440 · 4.133 · 3.8 · 3.00 | **1.89** | 0.64 | **4.99** | **2.86** |
| 600 texts that differ, 150 times | 10.743 · 2.155 · 16.2 · 8.61 | 19.497 · 9.531 · 15.0 · 11.92 | 7.528 · 4.094 · 3.5 · 3.12 | **1.43** | 0.53 | **4.83** | **2.79** |
| 1,000,000 rows of 10 kinds, half of what may be null, 3 times | 2.874 · 2.878 · 16.2 · 1.91 | 3.994 · 4.221 · 16.1 · 1.64 | 2.351 · 2.140 · 3.6 · 2.36 | **1.22** | **1.59** | **5.44** | **1.16** |
| one row of 40 columns into a struct, 100,000 times | 7.039 · 2.971 · 15.9 · 3.97 | 8.083 · 5.283 · 15.2 · 3.70 | 6.473 · 2.370 · 3.3 · 3.63 (sqlx) | **1.09** | **1.25** | **5.36** | **1.12** |
| 100,000 rows put in, each in a transaction, its number given back | 6.835 · 2.125 · 15.8 · 4.65 | 7.376 · 3.788 · 14.7 · 4.29 | 6.667 · 2.033 · 3.3 · 4.14 (sqlx) | 1.03 | 1.05 | **5.22** | **1.12** |
| 20,000 trips of ten commands of six kinds | 62.357 · 1.100 · 15.9 · 61.43 | 62.245 · 1.437 · 15.0 · 61.20 | 66.882 · 4.494 · 3.0 · 65.82 | 1.00 | 0.77 | **5.36** | 1.00 |
| 8 tasks with 2,000 transactions each, serializable | 8.015 · 2.949 · 16.3 · 6.76 | 8.001 · 3.335 · 15.2 · 6.41 | 7.570 · 2.164 · 3.7 · 6.57 (sqlx) | **1.06** | **1.36** | **4.97** | **1.06** |
| 50,000 documents of 20 KB into structs | 12.466 · 6.142 · 16.2 · 7.25 | 16.496 · 11.705 · 15.4 · 7.24 | 11.123 · 4.783 · 3.4 · 7.27 (sqlx) | **1.12** | **1.28** | **5.04** | 1.02 |
| 200 commands cut after 20 ms, and what is asked after | 4.649 · 0.092 · 15.9 · 0.62 | 24.543 · 0.208 · 11.3 · 0.71 | 4.484 · 0.067 · 3.5 · 0.61 | 1.04 | **1.43** | **5.23** | 1.02 |

### PostgreSQL, through a pool, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory | PostgreSQL |
|---|---:|---:|---:|---:|---:|---:|---:|
| one task, 50,000 owners that change a setting | 7.629 · 2.485 · 15.5 · 5.06 | 11.307 · 5.582 · 14.9 · 6.85 | 14.029 · 6.654 · 2.8 · 6.93 | 0.67 | 0.45 | **5.43** | 0.74 |
| 1,000 tasks, 5 connections, 50,000 transactions of three commands | 7.446 · 5.939 · 19.3 · 14.80 | 6.102 · 6.208 · 23.6 · 11.99 | 5.991 · 4.095 · 4.8 · 11.94 | **1.24** | **1.45** | **3.98** | **1.24** |
| 10,000 tasks at once, 20 connections, one in ten gives up after 50 ms | 1.187 · 0.306 · 37.1 · 0.58 | 1.152 · 0.319 · 67.6 · 0.40 | 1.103 · 0.164 · 24.5 · 0.41 | **1.08** | **1.87** | **1.52** | **1.45** |
| 1,000 rows a second, one command in ten taking 100 ms | 5.266 · 0.364 · 20.0 · 0.62 | 5.190 · 0.368 · 19.0 · 0.46 | 5.185 · 0.217 · 6.0 · 0.64 | **1.30** | **1.76** | **3.74** | **1.34** |
| 100 connections that each read a text of 10 MB | 2.989 · 1.178 · 2018.8 · 2.42 | 2.306 · 0.483 · 240.6 · 2.38 | 2.409 · 0.705 · 983.7 · 2.30 | **1.30** | **2.50** | **8.65** | **1.07** |

### The programs `load` and `report`, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory | PostgreSQL |
|---|---:|---:|---:|---:|---:|---:|---:|
| `load`: 250 MB of orders with long notes, one in ten wrong | 13.302 · 3.609 · 19.4 · 11.02 | 15.096 · 6.722 · 17.2 · 10.14 | 26.675 · 13.731 · 14.4 · 25.40 (fast) | 0.88 | 0.54 | **3.15** | **1.09** |
| `report`: 5,000,000 sales of 500,000 customers | 4.016 · 4.017 · 146.3 · 1.68 | 16.366 · 23.273 · 438.5 · 1.70 (klauspost) | 3.312 · 3.703 · 265.9 · 1.68 (fast) | **1.21** | **1.08** | 0.66 | 1.00 |

## Servers with a database behind them, the first input

### x86-64, EPYC 9V74

On Linux-7.0.0-1020-azure-x86_64-with-glibc2.39, x86_64, the server on 1 cores and what asks it on as many, PostgreSQL 18.7 (Ubuntu 18.7-1.pgdg24.04+5) on 2, 10 s each, medians of 5. In the last column more than 1 is SG behind.

#### query-50: one row by its key, 50 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Answers a second | 23,133 | 23,067 | 26,739 | 30,894 | 37,086 | **1.60** (Rust actix-web) |
| Processor for an answer, µs | 43.19 | 43.31 | 37.36 | 32.34 | 26.91 | **1.60** (Rust actix-web) |
| PostgreSQL's processor for an answer, µs | 51.75 | 30.61 | 35.40 | 35.07 | 27.91 | **1.85** (Rust actix-web) |
| The most memory, MB | 18.1 | 20.5 | 20.0 | 12.7 | 14.6 | **1.42** (Rust axum) |

#### query-1000: one row by its key, 1,000 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Answers a second | 17,595 | 18,351 | 20,697 | 26,541 | 33,729 | **1.92** (Rust actix-web) |
| Processor for an answer, µs | 57.40 | 54.93 | 48.65 | 37.87 | 29.77 | **1.93** (Rust actix-web) |
| PostgreSQL's processor for an answer, µs | 58.89 | 32.52 | 36.33 | 36.13 | 27.80 | **2.12** (Rust actix-web) |
| The most memory, MB | 26.4 | 64.4 | 52.4 | 34.7 | 40.6 | 0.76 (Rust axum) |

#### query-rate: one row by its key, 40% of what the slowest answers, 100 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Middle answer, ms | 0.440 | 0.542 | 0.350 | 0.321 | 0.305 | **1.44** (Rust actix-web) |
| 99% within, ms | 0.909 | 1.782 | 0.734 | 0.650 | 0.578 | **1.57** (Rust actix-web) |
| 99.9% within, ms | 2.427 | 2.845 | 1.663 | 1.823 | 1.769 | **1.46** (Go fasthttp) |
| Processor for an answer, µs | 47.06 | 55.95 | 38.50 | 34.23 | 31.26 | **1.51** (Rust actix-web) |
| PostgreSQL's processor for an answer, µs | 56.06 | 38.39 | 35.32 | 37.95 | 35.21 | **1.59** (Rust actix-web) |
| The most memory, MB | 18.1 | 21.3 | 21.7 | 12.7 | 14.6 | **1.43** (Rust axum) |

#### queries-50: 20 rows, each with a command of its own, 50 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Answers a second | 2,171 | 2,237 | 2,506 | 3,030 | 3,054 | **1.41** (Rust actix-web) |
| Processor for an answer, µs | 459.28 | 445.73 | 400.03 | 329.76 | 328.12 | **1.40** (Rust actix-web) |
| PostgreSQL's processor for an answer, µs | 609.45 | 554.06 | 540.16 | 511.31 | 499.71 | **1.22** (Rust actix-web) |
| The most memory, MB | 18.5 | 19.9 | 19.2 | 12.7 | 14.6 | **1.46** (Rust axum) |

#### queries-1000: 20 rows, each with a command of its own, 1,000 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Answers a second | 2,081 | 2,264 | 2,478 | 2,985 | 2,972 | **1.43** (Rust axum) |
| Processor for an answer, µs | 484.82 | 443.87 | 407.15 | 336.34 | 339.47 | **1.44** (Rust axum) |
| PostgreSQL's processor for an answer, µs | 637.61 | 549.86 | 545.36 | 519.80 | 514.79 | **1.24** (Rust actix-web) |
| The most memory, MB | 27.6 | 63.7 | 65.0 | 34.8 | 58.5 | 0.80 (Rust axum) |

#### queries-rate: 20 rows, each with a command of its own, 40% of what the slowest answers, 100 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Middle answer, ms | 0.941 | 0.896 | 0.847 | 0.895 | 1.029 | **1.11** (Go fasthttp) |
| 99% within, ms | 1.529 | 1.680 | 1.478 | 1.212 | 1.291 | **1.26** (Rust axum) |
| 99.9% within, ms | 2.578 | 2.871 | 3.121 | 3.122 | 3.127 | 0.90 (Go net/http) |
| Processor for an answer, µs | 497.74 | 562.71 | 510.44 | 390.95 | 417.63 | **1.27** (Rust axum) |
| PostgreSQL's processor for an answer, µs | 506.96 | 462.93 | 454.76 | 522.10 | 524.42 | **1.11** (Go fasthttp) |
| The most memory, MB | 18.5 | 19.7 | 20.7 | 12.8 | 14.6 | **1.45** (Rust axum) |

#### updates-50: 20 rows read, and written back with new numbers, 50 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Answers a second | 1,814 | 1,938 | 2,249 | 2,185 | 2,145 | **1.24** (Go fasthttp) |
| Processor for an answer, µs | 549.06 | 514.47 | 445.55 | 452.82 | 466.29 | **1.23** (Go fasthttp) |
| PostgreSQL's processor for an answer, µs | 888.64 | 829.76 | 777.27 | 911.59 | 922.78 | **1.14** (Go fasthttp) |
| The most memory, MB | 18.6 | 19.9 | 19.8 | 12.8 | 14.6 | **1.46** (Rust axum) |

PostgreSQL had no time of its cores left: Rust axum, Rust actix-web. The server may do more.

#### updates-1000: 20 rows read, and written back with new numbers, 1,000 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Answers a second | 1,780 | 1,925 | 2,121 | 2,128 | 2,037 | **1.20** (Rust axum) |
| Processor for an answer, µs | 564.61 | 522.52 | 475.27 | 466.61 | 494.75 | **1.21** (Rust axum) |
| PostgreSQL's processor for an answer, µs | 915.45 | 835.92 | 822.29 | 936.99 | 976.74 | **1.11** (Go fasthttp) |
| The most memory, MB | 29.5 | 64.3 | 74.5 | 34.8 | 60.5 | 0.85 (Rust axum) |

PostgreSQL had no time of its cores left: Rust axum, Rust actix-web. The server may do more.

#### updates-rate: 20 rows read, and written back with new numbers, 40% of what the slowest answers, 100 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Middle answer, ms | 1.655 | 1.597 | 1.357 | 1.535 | 1.634 | **1.22** (Go fasthttp) |
| 99% within, ms | 2.152 | 2.411 | 2.186 | 2.365 | 2.495 | 0.98 (Go fasthttp) |
| 99.9% within, ms | 4.017 | 4.233 | 3.418 | 4.072 | 4.169 | **1.18** (Go fasthttp) |
| Processor for an answer, µs | 617.77 | 732.17 | 631.22 | 620.46 | 675.64 | 1.00 (Rust axum) |
| PostgreSQL's processor for an answer, µs | 861.37 | 858.80 | 811.57 | 1064.60 | 1052.63 | **1.06** (Go fasthttp) |
| The most memory, MB | 18.8 | 20.0 | 21.0 | 14.8 | 14.6 | **1.29** (Rust actix-web) |

#### page-50: a page of 50 items, 50 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Answers a second | 7,234 | 5,596 | 6,006 | 11,999 | 13,435 | **1.86** (Rust actix-web) |
| Processor for an answer, µs | 138.23 | 178.69 | 166.85 | 83.34 | 74.36 | **1.86** (Rust actix-web) |
| PostgreSQL's processor for an answer, µs | 177.22 | 141.01 | 152.19 | 149.18 | 140.53 | **1.26** (Rust actix-web) |
| The most memory, MB | 19.6 | 21.8 | 22.1 | 12.7 | 14.5 | **1.54** (Rust axum) |

PostgreSQL had no time of its cores left: Rust actix-web. The server may do more.

#### page-1000: a page of 50 items, 1,000 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Answers a second | 6,436 | 5,325 | 5,541 | 10,690 | 11,944 | **1.86** (Rust actix-web) |
| Processor for an answer, µs | 157.08 | 189.49 | 182.44 | 93.92 | 84.81 | **1.85** (Rust actix-web) |
| PostgreSQL's processor for an answer, µs | 180.89 | 143.23 | 158.65 | 144.99 | 145.68 | **1.26** (Go net/http) |
| The most memory, MB | 35.6 | 70.0 | 86.0 | 34.7 | 44.5 | 1.02 (Rust axum) |

#### page-rate: a page of 50 items, 40% of what the slowest answers, 100 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Middle answer, ms | 0.435 | 0.491 | 0.419 | 0.350 | 0.322 | **1.35** (Rust actix-web) |
| 99% within, ms | 0.791 | 1.597 | 1.126 | 0.657 | 0.631 | **1.25** (Rust actix-web) |
| 99.9% within, ms | 1.695 | 2.372 | 1.863 | 2.007 | 1.947 | 0.91 (Go fasthttp) |
| Processor for an answer, µs | 130.34 | 197.40 | 156.77 | 86.77 | 82.58 | **1.58** (Rust actix-web) |
| PostgreSQL's processor for an answer, µs | 155.91 | 134.13 | 129.52 | 158.44 | 146.71 | **1.20** (Go fasthttp) |
| The most memory, MB | 19.8 | 21.5 | 23.6 | 14.8 | 14.6 | **1.36** (Rust actix-web) |

The steady rates are shares of what the slowest answers a second: page 5,966, queries 2,156, query 22,794, updates 1,858.

### Arm, Neoverse N2

On Linux-7.0.0-1020-azure-aarch64-with-glibc2.39, aarch64, the server on 1 cores and what asks it on as many, PostgreSQL 18.7 (Ubuntu 18.7-1.pgdg24.04+5) on 2, 10 s each, medians of 5. In the last column more than 1 is SG behind.

#### query-50: one row by its key, 50 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Answers a second | 25,340 | 23,199 | 33,956 | 38,568 | 41,999 | **1.66** (Rust actix-web) |
| Processor for an answer, µs | 38.43 | 43.06 | 29.39 | 25.82 | 23.67 | **1.62** (Rust actix-web) |
| PostgreSQL's processor for an answer, µs | 79.64 | 53.02 | 51.30 | 48.69 | 47.54 | **1.68** (Rust actix-web) |
| The most memory, MB | 18.5 | 19.8 | 18.9 | 12.2 | 14.4 | **1.51** (Rust axum) |

PostgreSQL had no time of its cores left: SG, Rust axum, Rust actix-web. The server may do more.

#### query-1000: one row by its key, 1,000 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Answers a second | 25,825 | 19,763 | 28,928 | 33,891 | 42,276 | **1.64** (Rust actix-web) |
| Processor for an answer, µs | 39.11 | 50.80 | 34.71 | 29.57 | 23.70 | **1.65** (Rust actix-web) |
| PostgreSQL's processor for an answer, µs | 78.45 | 54.95 | 52.92 | 51.01 | 47.28 | **1.66** (Rust actix-web) |
| The most memory, MB | 26.7 | 63.6 | 51.7 | 34.2 | 39.9 | 0.78 (Rust axum) |

PostgreSQL had no time of its cores left: SG, Rust actix-web. The server may do more.

#### query-rate: one row by its key, 40% of what the slowest answers, 100 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Middle answer, ms | 0.489 | 0.483 | 0.361 | 0.355 | 0.354 | **1.38** (Rust actix-web) |
| 99% within, ms | 0.950 | 1.824 | 0.739 | 0.715 | 0.708 | **1.34** (Rust actix-web) |
| 99.9% within, ms | 1.818 | 2.654 | 1.762 | 1.494 | 1.676 | **1.22** (Rust axum) |
| Processor for an answer, µs | 42.77 | 47.89 | 34.19 | 29.80 | 28.65 | **1.49** (Rust actix-web) |
| PostgreSQL's processor for an answer, µs | 81.77 | 54.69 | 54.69 | 57.93 | 58.56 | **1.50** (Go net/http) |
| The most memory, MB | 18.6 | 20.7 | 20.7 | 12.2 | 14.4 | **1.52** (Rust axum) |

#### queries-50: 20 rows, each with a command of its own, 50 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Answers a second | 1,750 | 1,833 | 1,823 | 1,805 | 1,837 | 1.05 (Rust actix-web) |
| Processor for an answer, µs | 402.45 | 416.90 | 375.10 | 291.19 | 295.08 | **1.38** (Rust axum) |
| PostgreSQL's processor for an answer, µs | 1137.71 | 1073.80 | 1098.86 | 1108.83 | 1093.21 | **1.06** (Go net/http) |
| The most memory, MB | 18.7 | 18.9 | 18.9 | 12.2 | 14.4 | **1.53** (Rust axum) |

PostgreSQL had no time of its cores left: SG, Go net/http, Go fasthttp, Rust axum, Rust actix-web. The server may do more.

#### queries-1000: 20 rows, each with a command of its own, 1,000 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Answers a second | 1,784 | 1,854 | 1,758 | 1,858 | 1,741 | 1.04 (Rust axum) |
| Processor for an answer, µs | 408.93 | 419.74 | 390.61 | 290.41 | 321.73 | **1.41** (Rust axum) |
| PostgreSQL's processor for an answer, µs | 1121.95 | 1071.79 | 1137.41 | 1075.77 | 1153.05 | 1.05 (Go net/http) |
| The most memory, MB | 27.8 | 63.0 | 64.4 | 34.3 | 60.3 | 0.81 (Rust axum) |

PostgreSQL had no time of its cores left: SG, Go net/http, Go fasthttp, Rust axum, Rust actix-web. The server may do more.

#### queries-rate: 20 rows, each with a command of its own, 40% of what the slowest answers, 100 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Middle answer, ms | 1.320 | 1.234 | 1.137 | 1.214 | 1.260 | **1.16** (Go fasthttp) |
| 99% within, ms | 1.693 | 2.182 | 1.579 | 1.607 | 2.003 | **1.07** (Go fasthttp) |
| 99.9% within, ms | 3.125 | 5.365 | 2.606 | 3.228 | 3.811 | **1.20** (Go fasthttp) |
| Processor for an answer, µs | 479.84 | 549.51 | 461.71 | 344.49 | 361.23 | **1.39** (Rust axum) |
| PostgreSQL's processor for an answer, µs | 715.58 | 670.85 | 631.80 | 763.01 | 762.90 | **1.13** (Go fasthttp) |
| The most memory, MB | 18.6 | 19.2 | 19.6 | 12.3 | 14.4 | **1.52** (Rust axum) |

#### updates-50: 20 rows read, and written back with new numbers, 50 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Answers a second | 1,293 | 1,374 | 1,386 | 1,182 | 1,180 | **1.07** (Go fasthttp) |
| Processor for an answer, µs | 500.50 | 515.97 | 452.32 | 473.25 | 501.91 | **1.11** (Go fasthttp) |
| PostgreSQL's processor for an answer, µs | 1537.09 | 1449.25 | 1441.97 | 1694.46 | 1698.18 | **1.07** (Go fasthttp) |
| The most memory, MB | 18.9 | 19.1 | 19.3 | 12.2 | 14.4 | **1.55** (Rust axum) |

PostgreSQL had no time of its cores left: SG, Go net/http, Go fasthttp, Rust axum, Rust actix-web. The server may do more.

#### updates-1000: 20 rows read, and written back with new numbers, 1,000 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Answers a second | 1,350 | 1,401 | 1,323 | 1,206 | 1,134 | 1.04 (Go net/http) |
| Processor for an answer, µs | 498.27 | 506.62 | 484.47 | 468.23 | 542.12 | **1.06** (Rust axum) |
| PostgreSQL's processor for an answer, µs | 1484.33 | 1420.21 | 1511.83 | 1657.96 | 1772.64 | 1.05 (Go net/http) |
| The most memory, MB | 29.3 | 63.0 | 68.3 | 34.3 | 64.3 | 0.86 (Rust axum) |

PostgreSQL had no time of its cores left: SG, Go net/http, Go fasthttp, Rust axum, Rust actix-web. The server may do more.

#### updates-rate: 20 rows read, and written back with new numbers, 40% of what the slowest answers, 100 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Middle answer, ms | 1.784 | 1.677 | 1.595 | 2.001 | 2.019 | **1.12** (Go fasthttp) |
| 99% within, ms | 2.362 | 2.276 | 2.190 | 2.414 | 2.364 | **1.08** (Go fasthttp) |
| 99.9% within, ms | 3.714 | 3.239 | 3.113 | 3.748 | 4.130 | **1.19** (Go fasthttp) |
| Processor for an answer, µs | 629.94 | 650.73 | 550.94 | 553.01 | 582.12 | **1.14** (Go fasthttp) |
| PostgreSQL's processor for an answer, µs | 1097.71 | 1045.74 | 1035.34 | 1476.09 | 1496.88 | **1.06** (Go fasthttp) |
| The most memory, MB | 18.9 | 17.4 | 18.1 | 14.3 | 14.4 | **1.33** (Rust axum) |

#### page-50: a page of 50 items, 50 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Answers a second | 8,606 | 5,905 | 7,015 | 11,529 | 11,468 | **1.34** (Rust axum) |
| Processor for an answer, µs | 116.08 | 169.01 | 142.54 | 72.67 | 72.03 | **1.61** (Rust actix-web) |
| PostgreSQL's processor for an answer, µs | 213.31 | 172.70 | 188.59 | 173.65 | 174.40 | **1.24** (Go net/http) |
| The most memory, MB | 19.7 | 21.3 | 21.1 | 12.2 | 14.4 | **1.62** (Rust axum) |

PostgreSQL had no time of its cores left: Rust axum, Rust actix-web. The server may do more.

#### page-1000: a page of 50 items, 1,000 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Answers a second | 7,317 | 5,755 | 6,733 | 11,900 | 11,598 | **1.63** (Rust axum) |
| Processor for an answer, µs | 137.62 | 174.46 | 149.64 | 76.91 | 76.22 | **1.81** (Rust actix-web) |
| PostgreSQL's processor for an answer, µs | 220.30 | 172.30 | 192.57 | 168.16 | 173.48 | **1.31** (Rust axum) |
| The most memory, MB | 35.6 | 68.4 | 83.3 | 34.2 | 50.3 | 1.04 (Rust axum) |

PostgreSQL had no time of its cores left: Rust axum, Rust actix-web. The server may do more.

#### page-rate: a page of 50 items, 40% of what the slowest answers, 100 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Middle answer, ms | 0.562 | 0.571 | 0.503 | 0.412 | 0.406 | **1.38** (Rust actix-web) |
| 99% within, ms | 0.918 | 1.785 | 1.330 | 0.762 | 0.761 | **1.21** (Rust actix-web) |
| 99.9% within, ms | 1.671 | 2.321 | 1.804 | 1.471 | 1.657 | **1.14** (Rust axum) |
| Processor for an answer, µs | 146.09 | 199.70 | 160.40 | 81.84 | 80.61 | **1.81** (Rust actix-web) |
| PostgreSQL's processor for an answer, µs | 205.41 | 169.42 | 168.17 | 213.59 | 211.14 | **1.22** (Go fasthttp) |
| The most memory, MB | 20.1 | 20.6 | 22.7 | 14.3 | 14.4 | **1.41** (Rust axum) |

The steady rates are shares of what the slowest answers a second: page 6,111, queries 1,793, query 23,910, updates 1,202.

## Services whose database goes wrong, the first input

### x86-64, EPYC 7763

On Linux-7.0.0-1020-azure-x86_64-with-glibc2.39, x86_64, PostgreSQL 18.7 (Ubuntu 18.7-1.pgdg24.04+5), medians of 3. A service that did not stand one round did not stand.

#### restart

PostgreSQL falls, and is started again at once.

| | SG | Go pgxpool | Go database/sql | Rust deadpool | Rust sqlx |
|---|---:|---:|---:|---:|---:|
| It stood | yes | yes | yes | yes | yes |
| Requests, those that panic left out | 5,653 | 5,653 | 5,656 | 5,651 | 5,650 |
| Not served | 60 | 62 | 66 | 60 | 18 |
| ... refused, 503 | 60 | 62 | 66 | 60 | 18 |
| The first right answer after the trouble, ms | 77 | 28 | 21 | 35 | 18 |
| The slowest right answer, ms | 140 | 91 | 78 | 86 | 177 |
| The slowest of all to be over, ms | 140 | 91 | 78 | 86 | 177 |
| The time of the processor, s | 0.99 | 1.13 | 1.18 | 0.72 | 1.10 |
| The most memory, MB | 17.8 | 19.1 | 17.9 | 5.4 | 7.3 |

#### silent

PostgreSQL stops answering for ten seconds.

| | SG | Go pgxpool | Go database/sql | Rust deadpool | Rust sqlx |
|---|---:|---:|---:|---:|---:|
| It stood | yes | yes | yes | yes | yes |
| Requests, those that panic left out | 10,576 | 10,576 | 10,576 | 10,576 | 10,576 |
| Not served | 4,097 | 4,046 | 4,111 | 4,361 | 4,059 |
| ... refused, 503 | 4,097 | 4,046 | 4,111 | 4,361 | 4,059 |
| The first right answer after the trouble, ms | 174 | 70 | 14 | 675 | 11 |
| The slowest right answer, ms | 2,000 | 2,001 | 2,000 | 2,001 | 1,980 |
| The slowest of all to be over, ms | 2,503 | 2,018 | 2,016 | 2,014 | 2,018 |
| Done, though the client was told it was not | 0 | 0 | 0 | 0 | 0 |
| The time of the processor, s | 1.39 | 1.91 | 1.96 | 1.20 | 1.70 |
| The most memory, MB | 27.0 | 62.7 | 63.0 | 22.7 | 32.1 |

#### cut

A connection is cut every 100 ms, for ten seconds.

| | SG | Go pgxpool | Go database/sql | Rust deadpool | Rust sqlx |
|---|---:|---:|---:|---:|---:|
| It stood | yes | yes | yes | yes | yes |
| Requests, those that panic left out | 10,537 | 10,538 | 10,538 | 10,538 | 10,538 |
| Not served | 6 | 100 | 98 | 0 | 0 |
| ... refused, 503 | 6 | 100 | 98 | 0 | 0 |
| The first right answer after the trouble, ms | 1 | 1 | 1 | 1 | 1 |
| The last request not served came so long after it, ms | 0 | 206 | 71 | 0 | 0 |
| The slowest right answer, ms | 123 | 66 | 64 | 66 | 71 |
| The slowest of all to be over, ms | 123 | 66 | 64 | 66 | 71 |
| The time of the processor, s | 1.97 | 2.17 | 2.25 | 1.40 | 2.11 |
| The most memory, MB | 18.0 | 19.3 | 18.0 | 5.5 | 6.6 |

Go database/sql: 100 connections cut; Go pgxpool: 100 connections cut; Rust deadpool: 100 connections cut; Rust sqlx: 100 connections cut; SG: 100 connections cut.

#### full

The service may have 20 connections, and PostgreSQL has room for ten.

| | SG | Go pgxpool | Go database/sql | Rust deadpool | Rust sqlx |
|---|---:|---:|---:|---:|---:|
| It stood | yes | yes | yes | yes | yes |
| Requests, those that panic left out | 10,576 | 10,576 | 10,576 | 10,576 | 10,576 |
| Not served | 645 | 1,631 | 960 | 1,650 | 110 |
| ... refused, 503 | 645 | 1,631 | 960 | 1,650 | 110 |
| The first right answer after the trouble, ms | 0 | 1 | 1 | 0 | 0 |
| The last request not served came so long after it, ms | 7,877 | 7,896 | 7,882 | 7,899 | 6,874 |
| The slowest right answer, ms | 128 | 70 | 69 | 70 | 97 |
| The slowest of all to be over, ms | 128 | 70 | 69 | 70 | 2,007 |
| The time of the processor, s | 5.34 | 3.41 | 4.01 | 2.46 | 3.13 |
| The most memory, MB | 17.5 | 17.0 | 17.1 | 5.3 | 6.7 |

#### panic

One transfer in ten panics in the middle.

| | SG | Go pgxpool | Go database/sql | Rust deadpool | Rust sqlx |
|---|---:|---:|---:|---:|---:|
| It stood | yes | yes | yes | yes | yes |
| Requests, those that panic left out | 10,496 | 10,496 | 10,496 | 10,496 | 10,496 |
| The first right answer after the trouble, ms | 0 | 1 | 0 | 2 | 1 |
| The slowest right answer, ms | 126 | 69 | 66 | 64 | 70 |
| The slowest of all to be over, ms | 126 | 69 | 66 | 64 | 70 |
| The time of the processor, s | 1.88 | 1.99 | 2.07 | 1.27 | 1.93 |
| The most memory, MB | 17.9 | 19.0 | 17.6 | 5.8 | 7.0 |

### Arm, Neoverse N2

On Linux-7.0.0-1020-azure-aarch64-with-glibc2.39, aarch64, PostgreSQL 18.7 (Ubuntu 18.7-1.pgdg24.04+5), medians of 3. A service that did not stand one round did not stand.

#### restart

PostgreSQL falls, and is started again at once.

| | SG | Go pgxpool | Go database/sql | Rust deadpool | Rust sqlx |
|---|---:|---:|---:|---:|---:|
| It stood | yes | yes | yes | yes | yes |
| Requests, those that panic left out | 5,608 | 5,621 | 5,621 | 5,609 | 5,623 |
| Not served | 36 | 49 | 50 | 36 | 17 |
| ... refused, 503 | 36 | 49 | 50 | 36 | 17 |
| The first right answer after the trouble, ms | 17 | 15 | 19 | 14 | 34 |
| The slowest right answer, ms | 113 | 60 | 65 | 60 | 166 |
| The slowest of all to be over, ms | 113 | 60 | 65 | 60 | 166 |
| The time of the processor, s | 0.70 | 0.69 | 0.75 | 0.44 | 0.66 |
| The most memory, MB | 18.2 | 18.3 | 17.1 | 4.5 | 6.3 |

#### silent

PostgreSQL stops answering for ten seconds.

| | SG | Go pgxpool | Go database/sql | Rust deadpool | Rust sqlx |
|---|---:|---:|---:|---:|---:|
| It stood | yes | yes | yes | yes | yes |
| Requests, those that panic left out | 10,576 | 10,576 | 10,576 | 10,576 | 10,576 |
| Not served | 4,093 | 4,031 | 4,100 | 4,358 | 4,060 |
| ... refused, 503 | 4,093 | 4,031 | 4,100 | 4,358 | 4,060 |
| The first right answer after the trouble, ms | 163 | 49 | 7 | 656 | 20 |
| The slowest right answer, ms | 1,999 | 2,000 | 2,000 | 2,001 | 1,975 |
| The slowest of all to be over, ms | 2,504 | 2,012 | 2,008 | 2,017 | 2,016 |
| Done, though the client was told it was not | 0 | 0 | 0 | 0 | 0 |
| The time of the processor, s | 1.03 | 1.22 | 1.31 | 0.81 | 1.20 |
| The most memory, MB | 27.6 | 60.5 | 62.3 | 21.8 | 31.1 |

#### cut

A connection is cut every 100 ms, for ten seconds.

| | SG | Go pgxpool | Go database/sql | Rust deadpool | Rust sqlx |
|---|---:|---:|---:|---:|---:|
| It stood | yes | yes | yes | yes | yes |
| Requests, those that panic left out | 10,537 | 10,537 | 10,538 | 10,537 | 10,538 |
| Not served | 4 | 100 | 98 | 1 | 0 |
| ... refused, 503 | 4 | 100 | 98 | 1 | 0 |
| The first right answer after the trouble, ms | 1 | 1 | 1 | 1 | 1 |
| The last request not served came so long after it, ms | 0 | 208 | 207 | 0 | 0 |
| The slowest right answer, ms | 113 | 58 | 61 | 59 | 62 |
| The slowest of all to be over, ms | 113 | 58 | 61 | 59 | 62 |
| The time of the processor, s | 1.48 | 1.36 | 1.46 | 0.90 | 1.39 |
| The most memory, MB | 18.2 | 18.4 | 17.2 | 4.6 | 5.7 |

Go database/sql: 100 connections cut; Go pgxpool: 100 connections cut; Rust deadpool: 100 connections cut; Rust sqlx: 100 connections cut; SG: 100 connections cut.

#### full

The service may have 20 connections, and PostgreSQL has room for ten.

| | SG | Go pgxpool | Go database/sql | Rust deadpool | Rust sqlx |
|---|---:|---:|---:|---:|---:|
| It stood | yes | yes | yes | yes | yes |
| Requests, those that panic left out | 10,576 | 10,576 | 10,576 | 10,576 | 10,576 |
| Not served | 913 | 1,625 | 1,034 | 1,644 | 110 |
| ... refused, 503 | 913 | 1,625 | 1,034 | 1,644 | 110 |
| The first right answer after the trouble, ms | 1 | 0 | 1 | 0 | 0 |
| The last request not served came so long after it, ms | 7,873 | 7,894 | 7,886 | 7,894 | 6,874 |
| The slowest right answer, ms | 102 | 55 | 60 | 56 | 80 |
| The slowest of all to be over, ms | 102 | 55 | 60 | 56 | 2,006 |
| The time of the processor, s | 4.13 | 2.17 | 2.85 | 1.59 | 2.09 |
| The most memory, MB | 18.0 | 16.4 | 16.5 | 4.4 | 5.7 |

#### panic

One transfer in ten panics in the middle.

| | SG | Go pgxpool | Go database/sql | Rust deadpool | Rust sqlx |
|---|---:|---:|---:|---:|---:|
| It stood | yes | yes | yes | yes | yes |
| Requests, those that panic left out | 10,496 | 10,496 | 10,496 | 10,496 | 10,496 |
| The first right answer after the trouble, ms | 0 | 1 | 1 | 1 | 0 |
| The slowest right answer, ms | 113 | 57 | 59 | 59 | 60 |
| The slowest of all to be over, ms | 113 | 57 | 59 | 59 | 60 |
| The time of the processor, s | 1.40 | 1.23 | 1.30 | 0.80 | 1.21 |
| The most memory, MB | 18.2 | 18.4 | 16.8 | 4.9 | 6.2 |

## Servers with a database behind them, the second input

### x86-64, EPYC 7763

On Linux-7.0.0-1020-azure-x86_64-with-glibc2.39, x86_64, the server on 1 cores and what asks it on as many, PostgreSQL 18.7 (Ubuntu 18.7-1.pgdg24.04+5) on 2, 10 s each, medians of 5. In the last column more than 1 is SG behind.

#### query: the row the request names, one in four of which is not there, 200 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Answers a second | 14,185 | 17,268 | 18,014 | 20,211 | 29,691 | **2.09** (Rust actix-web) |
| Processor for an answer, µs | 71.10 | 58.34 | 55.68 | 49.58 | 33.75 | **2.11** (Rust actix-web) |
| PostgreSQL's processor for an answer, µs | 79.10 | 41.52 | 49.88 | 48.44 | 37.32 | **2.12** (Rust actix-web) |
| The most memory, MB | 19.6 | 27.7 | 25.1 | 14.8 | 16.6 | **1.33** (Rust axum) |

#### query-rate: one row by its key, 70% of what the slowest answers, 400 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Middle answer, ms | 0.896 | 1.131 | 0.676 | 0.582 | 0.629 | **1.54** (Rust axum) |
| 99% within, ms | 1.787 | 4.603 | 1.954 | 1.192 | 0.910 | **1.96** (Rust actix-web) |
| 99.9% within, ms | 3.506 | 6.614 | 4.191 | 2.900 | 2.454 | **1.43** (Rust actix-web) |
| Processor for an answer, µs | 59.78 | 77.22 | 53.31 | 46.47 | 40.81 | **1.46** (Rust actix-web) |
| PostgreSQL's processor for an answer, µs | 72.99 | 49.98 | 50.61 | 48.91 | 44.86 | **1.63** (Rust actix-web) |
| The most memory, MB | 20.8 | 32.2 | 31.5 | 20.8 | 22.5 | 1.00 (Rust axum) |

#### queries: 1, 5, 10, 15, 20 rows in turn, 200 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Answers a second | 2,435 | 2,716 | 3,119 | 3,721 | 4,240 | **1.74** (Rust actix-web) |
| Processor for an answer, µs | 411.47 | 368.26 | 322.26 | 269.30 | 237.49 | **1.73** (Rust actix-web) |
| PostgreSQL's processor for an answer, µs | 496.16 | 433.81 | 424.84 | 397.51 | 374.63 | **1.32** (Rust actix-web) |
| The most memory, MB | 20.0 | 27.0 | 26.5 | 16.7 | 20.5 | **1.19** (Rust axum) |

#### queries-rate: 20 rows, each with a command of its own, 70% of what the slowest answers, 400 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Middle answer, ms | 2.009 | 1.902 | 1.765 | 1.581 | 1.714 | **1.27** (Rust axum) |
| 99% within, ms | 2.558 | 3.772 | 2.662 | 1.940 | 2.049 | **1.32** (Rust axum) |
| 99.9% within, ms | 4.721 | 5.569 | 4.384 | 3.775 | 4.250 | **1.25** (Rust axum) |
| Processor for an answer, µs | 863.73 | 923.61 | 841.56 | 590.97 | 620.91 | **1.46** (Rust axum) |
| PostgreSQL's processor for an answer, µs | 943.56 | 870.29 | 855.97 | 844.88 | 852.64 | **1.12** (Rust axum) |
| The most memory, MB | 21.2 | 28.8 | 32.2 | 20.8 | 18.6 | **1.14** (Rust actix-web) |

#### updates: 1, 5, 10, 15, 20 rows in turn, 200 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Answers a second | 2,070 | 2,258 | 2,589 | 2,838 | 2,860 | **1.38** (Rust actix-web) |
| Processor for an answer, µs | 483.21 | 442.85 | 387.73 | 348.18 | 351.35 | **1.39** (Rust axum) |
| PostgreSQL's processor for an answer, µs | 702.92 | 650.86 | 629.34 | 698.67 | 698.85 | **1.12** (Go fasthttp) |
| The most memory, MB | 20.5 | 27.5 | 27.0 | 16.8 | 20.4 | **1.22** (Rust axum) |

PostgreSQL had no time of its cores left: Rust axum, Rust actix-web. The server may do more.

#### updates-rate: 20 rows read, and written back with new numbers, 70% of what the slowest answers, 400 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Middle answer, ms | 2.659 | 2.573 | 2.374 | 2.578 | 2.706 | **1.12** (Go fasthttp) |
| 99% within, ms | 3.451 | 5.043 | 3.943 | 3.984 | 4.054 | 0.88 (Go fasthttp) |
| 99.9% within, ms | 5.273 | 6.518 | 5.582 | 5.384 | 5.731 | 0.98 (Rust axum) |
| Processor for an answer, µs | 974.19 | 1046.04 | 972.83 | 879.76 | 943.05 | **1.11** (Rust axum) |
| PostgreSQL's processor for an answer, µs | 1333.91 | 1281.80 | 1270.63 | 1559.75 | 1559.75 | 1.05 (Go fasthttp) |
| The most memory, MB | 21.8 | 29.2 | 32.3 | 20.8 | 20.6 | **1.06** (Rust actix-web) |

#### page: pages of 5, 10, 20, 35, 50 items in turn, 200 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Answers a second | 7,427 | 6,870 | 7,163 | 12,103 | 13,923 | **1.87** (Rust actix-web) |
| Processor for an answer, µs | 136.66 | 146.90 | 140.59 | 82.87 | 72.11 | **1.90** (Rust actix-web) |
| PostgreSQL's processor for an answer, µs | 165.86 | 125.33 | 133.55 | 136.06 | 131.51 | **1.32** (Go net/http) |
| The most memory, MB | 23.2 | 28.9 | 31.8 | 16.8 | 18.6 | **1.38** (Rust axum) |

PostgreSQL had no time of its cores left: Rust actix-web. The server may do more.

#### page-rate: a page of 50 items, 70% of what the slowest answers, 400 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Middle answer, ms | 0.629 | 0.829 | 0.640 | 0.440 | 0.436 | **1.44** (Rust actix-web) |
| 99% within, ms | 1.180 | 4.241 | 3.114 | 0.848 | 0.847 | **1.39** (Rust actix-web) |
| 99.9% within, ms | 3.016 | 5.893 | 4.518 | 2.170 | 2.130 | **1.42** (Rust actix-web) |
| Processor for an answer, µs | 162.44 | 237.59 | 200.34 | 112.08 | 112.42 | **1.45** (Rust axum) |
| PostgreSQL's processor for an answer, µs | 201.03 | 170.16 | 166.11 | 182.56 | 185.91 | **1.21** (Go fasthttp) |
| The most memory, MB | 24.6 | 31.4 | 39.8 | 20.8 | 20.5 | **1.20** (Rust actix-web) |

The steady rates are shares of what the slowest answers a second: page 4,257, queries 1,288, query 15,893, updates 1,151.

### Arm, Neoverse N2

On Linux-7.0.0-1020-azure-aarch64-with-glibc2.39, aarch64, the server on 1 cores and what asks it on as many, PostgreSQL 18.7 (Ubuntu 18.7-1.pgdg24.04+5) on 2, 10 s each, medians of 5. In the last column more than 1 is SG behind.

#### query: the row the request names, one in four of which is not there, 200 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Answers a second | 28,243 | 22,151 | 33,016 | 36,427 | 46,461 | **1.65** (Rust actix-web) |
| Processor for an answer, µs | 35.80 | 45.33 | 30.32 | 27.51 | 21.55 | **1.66** (Rust actix-web) |
| PostgreSQL's processor for an answer, µs | 71.31 | 48.58 | 49.01 | 46.74 | 43.05 | **1.66** (Rust actix-web) |
| The most memory, MB | 19.9 | 27.3 | 24.2 | 16.3 | 16.4 | **1.22** (Rust axum) |

PostgreSQL had no time of its cores left: SG, Rust actix-web. The server may do more.

#### query-rate: one row by its key, 70% of what the slowest answers, 400 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Middle answer, ms | 0.818 | 1.039 | 0.629 | 0.580 | 0.547 | **1.49** (Rust actix-web) |
| 99% within, ms | 1.804 | 6.187 | 2.306 | 1.200 | 1.153 | **1.57** (Rust actix-web) |
| 99.9% within, ms | 4.238 | 7.838 | 4.573 | 2.716 | 2.595 | **1.63** (Rust actix-web) |
| Processor for an answer, µs | 37.80 | 44.82 | 29.47 | 26.13 | 24.18 | **1.56** (Rust actix-web) |
| PostgreSQL's processor for an answer, µs | 75.44 | 50.88 | 47.59 | 47.92 | 48.48 | **1.59** (Go fasthttp) |
| The most memory, MB | 21.1 | 32.1 | 30.4 | 20.2 | 22.4 | 1.04 (Rust axum) |

#### queries: 1, 5, 10, 15, 20 rows in turn, 200 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Answers a second | 3,807 | 4,036 | 4,019 | 4,065 | 3,937 | **1.07** (Rust axum) |
| Processor for an answer, µs | 204.93 | 207.15 | 184.62 | 150.10 | 151.35 | **1.37** (Rust axum) |
| PostgreSQL's processor for an answer, µs | 524.57 | 487.39 | 495.29 | 491.25 | 509.54 | **1.08** (Go net/http) |
| The most memory, MB | 20.2 | 26.6 | 26.6 | 16.2 | 20.3 | **1.25** (Rust axum) |

PostgreSQL had no time of its cores left: SG, Go net/http, Go fasthttp, Rust axum, Rust actix-web. The server may do more.

#### queries-rate: 20 rows, each with a command of its own, 70% of what the slowest answers, 400 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Middle answer, ms | 1.265 | 1.098 | 1.034 | 1.123 | 1.154 | **1.22** (Go fasthttp) |
| 99% within, ms | 2.095 | 2.668 | 1.966 | 1.998 | 1.975 | **1.07** (Go fasthttp) |
| 99.9% within, ms | 3.001 | 4.128 | 3.242 | 3.312 | 2.915 | 1.03 (Rust actix-web) |
| Processor for an answer, µs | 440.83 | 428.99 | 375.00 | 316.59 | 336.59 | **1.39** (Rust axum) |
| PostgreSQL's processor for an answer, µs | 678.25 | 585.06 | 571.75 | 672.39 | 659.76 | **1.19** (Go fasthttp) |
| The most memory, MB | 21.4 | 28.4 | 31.0 | 20.3 | 19.7 | **1.09** (Rust actix-web) |

#### updates: 1, 5, 10, 15, 20 rows in turn, 200 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Answers a second | 2,580 | 2,841 | 2,844 | 2,373 | 2,385 | **1.10** (Go fasthttp) |
| Processor for an answer, µs | 262.72 | 260.50 | 231.32 | 249.96 | 263.39 | **1.14** (Go fasthttp) |
| PostgreSQL's processor for an answer, µs | 744.06 | 697.99 | 704.52 | 841.44 | 837.63 | **1.07** (Go net/http) |
| The most memory, MB | 20.8 | 26.5 | 27.2 | 16.3 | 22.2 | **1.28** (Rust axum) |

PostgreSQL had no time of its cores left: SG, Go net/http, Go fasthttp, Rust axum, Rust actix-web. The server may do more.

#### updates-rate: 20 rows read, and written back with new numbers, 70% of what the slowest answers, 400 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Middle answer, ms | 1.694 | 1.539 | 1.462 | 1.782 | 1.834 | **1.16** (Go fasthttp) |
| 99% within, ms | 2.509 | 2.609 | 2.508 | 2.875 | 3.023 | 1.00 (Go fasthttp) |
| 99.9% within, ms | 3.414 | 3.475 | 3.357 | 3.749 | 4.349 | 1.02 (Go fasthttp) |
| Processor for an answer, µs | 545.67 | 512.62 | 445.66 | 486.33 | 512.62 | **1.22** (Go fasthttp) |
| PostgreSQL's processor for an answer, µs | 999.01 | 949.61 | 946.21 | 1255.90 | 1259.19 | **1.06** (Go fasthttp) |
| The most memory, MB | 22.0 | 28.3 | 30.2 | 20.3 | 20.4 | **1.09** (Rust axum) |

#### page: pages of 5, 10, 20, 35, 50 items in turn, 200 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Answers a second | 12,595 | 9,154 | 11,694 | 16,578 | 16,322 | **1.32** (Rust axum) |
| Processor for an answer, µs | 80.43 | 109.90 | 85.94 | 51.22 | 51.25 | **1.57** (Rust axum) |
| PostgreSQL's processor for an answer, µs | 154.56 | 125.20 | 127.84 | 120.65 | 122.78 | **1.28** (Rust axum) |
| The most memory, MB | 23.5 | 28.2 | 31.8 | 16.3 | 18.4 | **1.45** (Rust axum) |

PostgreSQL had no time of its cores left: SG, Rust axum, Rust actix-web. The server may do more.

#### page-rate: a page of 50 items, 70% of what the slowest answers, 400 clients

| | SG | Go net/http | Go fasthttp | Rust axum | Rust actix-web | SG and the best of the others |
|---|---:|---:|---:|---:|---:|---:|
| Middle answer, ms | 0.758 | 0.899 | 0.713 | 0.536 | 0.525 | **1.44** (Rust actix-web) |
| 99% within, ms | 1.399 | 5.084 | 4.176 | 1.133 | 1.081 | **1.29** (Rust actix-web) |
| 99.9% within, ms | 2.009 | 6.598 | 5.552 | 2.090 | 1.897 | **1.06** (Rust actix-web) |
| Processor for an answer, µs | 130.37 | 165.94 | 139.74 | 71.62 | 70.09 | **1.86** (Rust actix-web) |
| PostgreSQL's processor for an answer, µs | 196.31 | 156.34 | 156.99 | 177.74 | 172.73 | **1.26** (Go net/http) |
| The most memory, MB | 25.0 | 31.2 | 39.4 | 20.3 | 20.4 | **1.23** (Rust axum) |

The steady rates are shares of what the slowest answers a second: page 6,543, queries 1,932, query 25,698, updates 1,301.

## Services whose database goes wrong, the second input

### x86-64, Xeon Platinum 8573C

On Linux-7.0.0-1020-azure-x86_64-with-glibc2.39, x86_64, PostgreSQL 18.7 (Ubuntu 18.7-1.pgdg24.04+5), medians of 3. A service that did not stand one round did not stand.

#### restart

PostgreSQL falls, and is away for five seconds.

| | SG | Go pgxpool | Go database/sql | Rust deadpool | Rust sqlx |
|---|---:|---:|---:|---:|---:|
| It stood | yes | yes | yes | yes | yes |
| Requests, those that panic left out | 8,112 | 8,112 | 8,118 | 8,112 | 8,117 |
| Not served | 2,540 | 2,540 | 2,546 | 2,540 | 1,613 |
| ... refused, 503 | 2,540 | 2,540 | 2,546 | 2,540 | 1,613 |
| The first right answer after the trouble, ms | 19 | 13 | 10 | 13 | 99 |
| The slowest right answer, ms | 118 | 59 | 60 | 60 | 2,000 |
| The slowest of all to be over, ms | 118 | 59 | 60 | 60 | 2,015 |
| The time of the processor, s | 0.87 | 0.82 | 0.88 | 0.57 | 0.97 |
| The most memory, MB | 17.8 | 19.2 | 17.9 | 5.6 | 32.0 |

#### silent

The connections that are open never answer again, and new ones do.

| | SG | Go pgxpool | Go database/sql | Rust deadpool | Rust sqlx |
|---|---:|---:|---:|---:|---:|
| It stood | **no**, 3 of 3 | yes | yes | **no**, 3 of 3 | yes |
| Requests, those that panic left out | 12,600 | 12,617 | 12,600 | 12,600 | 12,601 |
| Not served | 70 | 7,498 | 90 | 11,012 | 20 |
| ... refused, 503 | 66 | 7,498 | 90 | 11,012 | 20 |
| ... the connection closed, or 500 | 4 | 0 | 0 | 0 | 0 |
| The first right answer after the trouble, ms | 1,989 | 16,939 | 1,982 | never | 1,981 |
| The last request not served came so long after it, ms | 179 | 14,938 | 245 | 21,998 | 18 |
| The slowest right answer, ms | 2,001 | 1,999 | 1,999 | 60 | 1,975 |
| The slowest of all to be over, ms | 30,010 | 2,021 | 2,004 | 2,025 | 2,003 |
| Done, though the client was told it was not | 1 | 0 | 0 | 0 | 0 |
| The time of the processor, s | 1.24 | 1.22 | 1.39 | 0.73 | 1.46 |
| The most memory, MB | 26.7 | 65.0 | 52.9 | 25.0 | 29.2 |

SG: 4 requests were not over within 3 s, the slowest after 30.0 s, /transfer, due -0.03 s from the end of the trouble.

Rust deadpool: requests were still not served 22.0 s after the trouble.

Go database/sql: 20 connections fell silent; Go pgxpool: 20 connections fell silent; Rust deadpool: 20 connections fell silent; Rust sqlx: 20 connections fell silent; SG: 20 connections fell silent.

#### cut

All connections are cut at once, five times, two seconds apart.

| | SG | Go pgxpool | Go database/sql | Rust deadpool | Rust sqlx |
|---|---:|---:|---:|---:|---:|
| It stood | yes | yes | yes | yes | yes |
| Requests, those that panic left out | 9,582 | 9,583 | 9,582 | 9,583 | 9,583 |
| Not served | 42 | 100 | 100 | 47 | 0 |
| ... refused, 503 | 42 | 100 | 100 | 47 | 0 |
| The first right answer after the trouble, ms | 36 | 55 | 26 | 27 | 37 |
| The last request not served came so long after it, ms | 15 | 46 | 108 | 19 | 0 |
| The slowest right answer, ms | 121 | 62 | 62 | 63 | 66 |
| The slowest of all to be over, ms | 121 | 62 | 62 | 63 | 66 |
| The time of the processor, s | 1.30 | 1.10 | 1.17 | 0.86 | 1.22 |
| The most memory, MB | 18.1 | 19.3 | 18.3 | 5.6 | 6.7 |

Go database/sql: 100 connections cut; Go pgxpool: 100 connections cut; Rust deadpool: 100 connections cut; Rust sqlx: 100 connections cut; SG: 100 connections cut.

#### full

Another program has all but five of the 20 connections, and gives them back.

| | SG | Go pgxpool | Go database/sql | Rust deadpool | Rust sqlx |
|---|---:|---:|---:|---:|---:|
| It stood | yes | yes | yes | yes | yes |
| Requests, those that panic left out | 8,085 | 8,086 | 8,085 | 8,084 | 8,085 |
| Not served | 892 | 880 | 604 | 1,004 | 60 |
| ... refused, 503 | 892 | 880 | 604 | 1,004 | 60 |
| The first right answer after the trouble, ms | 6 | 1 | 1 | 1 | 2 |
| The slowest right answer, ms | 150 | 47 | 63 | 55 | 233 |
| The slowest of all to be over, ms | 150 | 47 | 63 | 55 | 2,005 |
| The time of the processor, s | 4.95 | 1.48 | 1.88 | 1.37 | 1.50 |
| The most memory, MB | 17.8 | 19.1 | 17.9 | 5.4 | 7.1 |

#### panic

The same, and a third of all transfers wait for the account of those that panic.

| | SG | Go pgxpool | Go database/sql | Rust deadpool | Rust sqlx |
|---|---:|---:|---:|---:|---:|
| It stood | yes | yes | yes | yes | yes |
| Requests, those that panic left out | 10,496 | 10,496 | 10,496 | 10,496 | 10,496 |
| The first right answer after the trouble, ms | 1 | 2 | 2 | 1 | 0 |
| The slowest right answer, ms | 121 | 58 | 62 | 59 | 64 |
| The slowest of all to be over, ms | 121 | 58 | 62 | 59 | 64 |
| The time of the processor, s | 1.28 | 1.04 | 1.10 | 0.78 | 1.18 |
| The most memory, MB | 18.2 | 19.1 | 17.7 | 5.9 | 7.1 |

### Arm, Neoverse V3

On Linux-7.0.0-1020-azure-aarch64-with-glibc2.39, aarch64, PostgreSQL 18.7 (Ubuntu 18.7-1.pgdg24.04+5), medians of 3. A service that did not stand one round did not stand.

#### restart

PostgreSQL falls, and is away for five seconds.

| | SG | Go pgxpool | Go database/sql | Rust deadpool | Rust sqlx |
|---|---:|---:|---:|---:|---:|
| It stood | yes | yes | yes | yes | yes |
| Requests, those that panic left out | 8,104 | 8,103 | 8,103 | 8,102 | 8,111 |
| Not served | 2,532 | 2,531 | 2,531 | 2,530 | 1,580 |
| ... refused, 503 | 2,532 | 2,531 | 2,531 | 2,530 | 1,580 |
| The first right answer after the trouble, ms | 15 | 8 | 9 | 9 | 30 |
| The slowest right answer, ms | 95 | 43 | 44 | 43 | 1,999 |
| The slowest of all to be over, ms | 95 | 43 | 44 | 43 | 2,010 |
| The time of the processor, s | 0.52 | 0.42 | 0.45 | 0.27 | 0.49 |
| The most memory, MB | 18.2 | 18.3 | 17.1 | 4.5 | 31.2 |

#### silent

The connections that are open never answer again, and new ones do.

| | SG | Go pgxpool | Go database/sql | Rust deadpool | Rust sqlx |
|---|---:|---:|---:|---:|---:|
| It stood | **no**, 3 of 3 | yes | yes | **no**, 3 of 3 | yes |
| Requests, those that panic left out | 12,605 | 12,605 | 12,593 | 12,593 | 12,593 |
| Not served | 20 | 7,501 | 69 | 11,008 | 20 |
| ... refused, 503 | 16 | 7,501 | 69 | 11,008 | 20 |
| ... the connection closed, or 500 | 4 | 0 | 0 | 0 | 0 |
| The first right answer after the trouble, ms | 1,964 | 16,963 | 1,988 | never | 1,987 |
| The last request not served came so long after it, ms | 9 | 14,961 | 195 | 21,998 | 28 |
| The slowest right answer, ms | 1,987 | 2,000 | 2,001 | 43 | 1,960 |
| The slowest of all to be over, ms | 30,008 | 2,012 | 2,002 | 2,014 | 2,003 |
| The time of the processor, s | 0.64 | 0.60 | 0.69 | 0.34 | 0.69 |
| The most memory, MB | 26.6 | 61.3 | 51.8 | 23.8 | 28.2 |

SG: 3 requests were not over within 3 s, the slowest after 30.0 s, /transfer, due -0.04 s from the end of the trouble.

SG: 4 requests were not over within 3 s, the slowest after 30.0 s, /transfer, due -0.01 s from the end of the trouble.

SG: 4 requests were not over within 3 s, the slowest after 30.0 s, /transfer, due -0.04 s from the end of the trouble.

Rust deadpool: requests were still not served 22.0 s after the trouble.

Go database/sql: 20 connections fell silent; Go pgxpool: 20 connections fell silent; Rust deadpool: 20 connections fell silent; Rust sqlx: 20 connections fell silent; SG: 20 connections fell silent.

#### cut

All connections are cut at once, five times, two seconds apart.

| | SG | Go pgxpool | Go database/sql | Rust deadpool | Rust sqlx |
|---|---:|---:|---:|---:|---:|
| It stood | yes | yes | yes | yes | yes |
| Requests, those that panic left out | 9,580 | 9,581 | 9,581 | 9,580 | 9,581 |
| Not served | 43 | 100 | 100 | 47 | 2 |
| ... refused, 503 | 43 | 100 | 100 | 47 | 2 |
| The first right answer after the trouble, ms | 20 | 52 | 17 | 19 | 20 |
| The last request not served came so long after it, ms | 11 | 47 | 112 | 14 | 0 |
| The slowest right answer, ms | 93 | 43 | 45 | 43 | 46 |
| The slowest of all to be over, ms | 93 | 43 | 45 | 43 | 46 |
| The time of the processor, s | 0.80 | 0.54 | 0.56 | 0.39 | 0.60 |
| The most memory, MB | 18.2 | 18.3 | 17.0 | 4.6 | 5.7 |

Go database/sql: 100 connections cut; Go pgxpool: 100 connections cut; Rust deadpool: 100 connections cut; Rust sqlx: 100 connections cut; SG: 100 connections cut.

#### full

Another program has all but five of the 20 connections, and gives them back.

| | SG | Go pgxpool | Go database/sql | Rust deadpool | Rust sqlx |
|---|---:|---:|---:|---:|---:|
| It stood | yes | yes | yes | yes | yes |
| Requests, those that panic left out | 8,081 | 8,081 | 8,081 | 8,081 | 8,081 |
| Not served | 806 | 849 | 691 | 933 | 60 |
| ... refused, 503 | 806 | 849 | 691 | 933 | 60 |
| The first right answer after the trouble, ms | 5 | 1 | 0 | 2 | 1 |
| The slowest right answer, ms | 64 | 42 | 43 | 42 | 206 |
| The slowest of all to be over, ms | 64 | 42 | 43 | 42 | 2,003 |
| The time of the processor, s | 2.62 | 0.69 | 1.00 | 0.64 | 0.79 |
| The most memory, MB | 18.0 | 18.0 | 16.6 | 4.5 | 6.0 |

#### panic

The same, and a third of all transfers wait for the account of those that panic.

| | SG | Go pgxpool | Go database/sql | Rust deadpool | Rust sqlx |
|---|---:|---:|---:|---:|---:|
| It stood | yes | yes | yes | yes | yes |
| Requests, those that panic left out | 10,496 | 10,496 | 10,496 | 10,496 | 10,496 |
| The first right answer after the trouble, ms | 1 | 2 | 0 | 2 | 1 |
| The slowest right answer, ms | 94 | 42 | 43 | 43 | 47 |
| The slowest of all to be over, ms | 94 | 42 | 43 | 43 | 47 |
| The time of the processor, s | 0.78 | 0.51 | 0.53 | 0.35 | 0.55 |
| The most memory, MB | 18.2 | 18.2 | 17.0 | 4.9 | 6.1 |
