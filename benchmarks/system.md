# Files and the system against Go and Rust

What a program asks the system for, and what it has the system run: files and folders, paths, the variables of the environment, the command line and other programs. These are the 27 ordinary
operations and the two programs of [`trials/std`](../trials/std/system.md), in SG, Go and Rust. That page says of each case why it is there, what it calls in each language and whom that favours;
[How it is measured](method.md) has the rules, and [every number of these runs](system-numbers.md) has a page of its own.

| On the line, first input / second, of 29 | Time | Processor | Memory |
|---|---:|---:|---:|
| x86-64 1 | 21 / 18 | 21 / 19 | 20 / 17 |
| x86-64 2 | 20 / 18 | 20 / 20 | 21 / 16 |
| Arm 1 | 24 / 17 | 25 / 18 | 9 / 7 |
| Arm 2 | 23 / 17 | 25 / 18 | 9 / 7 |
| Mac, M3 Max | 24 / 21 | 25 / 21 | 4 / 11 |

A case is on [the line](method.md#the-rival-and-the-yardstick) where SG is within 5% of the best build of Go or Rust, or better; each cell says it for the first input
and for the second. **The first input is the one SG was mended by**, so it says what that work came to, and the second, which nothing was mended for, how much of it
holds for an input SG had not been held to. In memory most of these programs hold 2 to 5 MB, and what SG holds more than the others is mostly 0.1 to 0.6 MB;
[where it is 1.5 MB and more](#where-sg-is-past-the-line) has a table of its own.

Beside one of the two languages alone, the first input / the second. The mean is the geometric one of SG's time over that of the best build, over all the cases;
it hides what the tables show, and one case, [a variable among a thousand](#where-sg-is-past-the-line), weighs much in it beside Go:

| In time | On the line beside Go, of 29 | Mean | On the line beside Rust, of 29 | Mean |
|---|---:|---:|---:|---:|
| x86-64 1 | 25 / 23 | 0.84 / 0.72 | 24 / 22 | 0.92 / 0.76 |
| x86-64 2 | 26 / 24 | 0.80 / 0.72 | 22 / 21 | 0.90 / 0.77 |
| Arm 1 | 26 / 23 | 0.77 / 0.72 | 26 / 21 | 0.92 / 0.84 |
| Arm 2 | 26 / 22 | 0.77 / 0.73 | 25 / 22 | 0.92 / 0.82 |
| Mac, M3 Max | 26 / 23 | 0.70 / 0.71 | 25 / 26 | 0.87 / 0.75 |

**Taken** on 27 December 2026, SG at `b4387377`. The first four columns are servers GitHub runs its jobs on, of 4 processors and 16 GB each, virtual and shared with
others: Ubuntu 24.04, glibc 2.39, GCC 13.3.0; Linux counts first ([4126](../design/decisions/2026-12-24.md#measured-on-linux)). The Mac is an Apple M3 Max with 48 GB, macOS 27.2.1, on mains power: Apple clang 21.0.0. Go is 1.27.4 and Rust
1.99.1 on all. One round to warm up and ten that count, the builds in an order drawn anew for each round; the median is taken. Every build was held to the same output, and to have written the same files, before anything was timed. The ten runs of SG lay further apart than 10% of their
median in 6 and 7 of the 29 cases on x86-64 with the first input and in 5 and 8 with the second, in 1 to 5 on Arm, and in 9 and 10 on the Mac. Windows is not measured yet.

A run on the servers was made in parts, and each part got a server of its own, so **a column is not one machine**, and the first input and the second of a trial are mostly from different ones. The processor of each part, the first input / the second:

| Part | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 |
|---|---|---|---|---|
| `files` | EPYC 9V45 for both | EPYC 7763 / EPYC 9V45 | Neoverse N2 / Neoverse V3 | Neoverse N2 for both |
| `path`, `environment`, `command_line` | Xeon 6975P / EPYC 9V45 | EPYC 9V74 / EPYC 7763 | Neoverse N2 for both | Neoverse N2 for both |
| `process` | EPYC 9V74 for both | Xeon 6973P / EPYC 9V74 | Neoverse N2 for both | Neoverse N2 for both |
| `mirror`, `runner` | Xeon 6975P for both | EPYC 9V45 for both | Neoverse N2 for both | Neoverse N2 for both |

Each cell of the tables is SG divided by the best build of Go or Rust, in **time · time of the processor · memory**: below 1 SG is
better, in bold it is past the line. The best is looked for in each measure by itself, so a row can hold SG to three
different builds. In `process` and `runner` the programs that are started are in the numbers, the same for each language ([the trial](../trials/std/system.md#process)).

## The first input

### files

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 50,000 files of 1 to 16 KB, read whole | 0.90 · 0.90 · 0.88 | 0.90 · 0.90 · 0.87 | 0.92 · 0.92 · 0.90 | 0.93 · 0.93 · 0.90 | 1.00 · 1.00 · 0.68 |
| 10,000 files of 4 KB, written whole | 1.01 · 1.01 · 0.91 | 1.01 · 1.01 · 0.91 | 0.99 · 0.99 · 1.00 | 1.00 · 1.00 · 0.98 | 1.00 · 1.00 · **1.06** |
| 1 GB of a log, read by its lines | **1.54** · **1.52** · **1.14** | **1.48** · **1.47** · **1.11** | **1.62** · **1.62** · **1.06** | **1.64** · **1.63** · **1.06** | **1.50** · **1.50** · **1.10** |
| 10,000,000 lines written | 0.80 · 0.80 · 1.03 | 0.78 · 0.77 · 1.05 | 0.74 · 0.73 · **1.14** | 0.74 · 0.74 · **1.12** | 0.89 · 0.88 · **1.24** |
| 1 GB of a log, its errors printed | **1.12** · **1.11** · **1.08** | **1.07** · **1.07** · **1.08** | **1.36** · **1.35** · 1.00 | **1.36** · **1.35** · 1.03 | 1.02 · 1.02 · **1.09** |
| 100,000 places of 4 KB in 1 GB | **1.08** · **1.09** · **1.07** | **1.09** · **1.09** · 1.05 | 1.02 · 1.02 · 0.95 | 1.03 · 1.04 · 0.96 | 1.03 · 1.03 · **1.12** |
| 20 files of 10 MB, copied | **1.07** · **1.07** · **1.14** | **1.06** · **1.06** · **1.11** | 0.99 · 0.99 · **1.06** | 1.00 · 0.99 · **1.09** | **1.11** · **1.11** · **1.09** |
| one folder of 100,000 names, 8 times | 0.82 · 0.82 · **1.28** | 0.79 · 0.79 · **1.29** | 0.74 · 0.74 · **1.31** | 0.72 · 0.72 · **1.32** | 0.90 · 0.90 · **1.18** |
| 10,000 folders and 100,000 files, walked | 1.02 · 1.02 · 0.99 | 0.99 · 0.99 · 1.00 | 1.00 · 1.00 · **1.14** | 1.00 · 1.00 · **1.14** | 1.02 · 1.02 · **1.14** |
| the sizes of 50,000 files, 4 times | 1.01 · 1.01 · 0.88 | 0.98 · 0.98 · 0.87 | 0.94 · 0.94 · 0.90 | 0.94 · 0.94 · 0.90 | 0.99 · 0.99 · 0.69 |
| 1,000 folders three deep, made and deleted | 1.05 · 1.05 · 0.96 | **1.07** · **1.07** · 0.98 | 1.03 · 1.03 · **1.06** | 1.03 · 1.03 · **1.06** | 1.00 · 1.00 · 1.04 |
| a file of 1 KB saved 4,000 times | 1.02 · 1.01 · 0.89 | 1.04 · 1.02 · 0.96 | 1.02 · 1.04 · **1.09** | 1.02 · 1.01 · **1.09** | 1.00 · 1.00 · **1.08** |
| 50,000 files, opened inside a root | 0.98 · 0.98 · 0.91 | 0.99 · 0.99 · 0.92 | 1.00 · 1.00 · 0.96 | 1.00 · 1.00 · 0.96 | 0.66 · 0.66 · **1.26** |
| 50,000 files, read by 64 tasks | 0.99 · 0.32 · 0.56 | 0.76 · 0.24 · 0.54 | 0.90 · 0.27 · 0.57 | 0.91 · 0.27 · 0.57 | **1.24** · **1.11** · **6.25** |

### path

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 5,000,000 paths built and taken apart | 0.58 · 0.58 · **1.11** | 0.50 · 0.50 · **1.12** | 0.50 · 0.50 · **1.23** | 0.50 · 0.50 · **1.23** | 0.58 · 0.58 · **1.11** |
| the same, each part joined into a new text | 0.57 · 0.57 · **1.17** | 0.52 · 0.52 · **1.18** | 0.45 · 0.45 · **1.42** | 0.45 · 0.45 · **1.39** | 0.44 · 0.44 · **1.08** |
| 10,000,000 names from outside | 1.03 · 1.03 · **1.15** | 0.91 · 0.91 · **1.13** | 0.99 · 0.99 · **1.26** | 0.99 · 0.99 · **1.26** | 0.50 · 0.50 · **1.11** |

### environment

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| a variable read 5,000,000 times | **5.27** · **5.24** · **1.20** | **4.34** · **4.31** · **1.22** | **2.91** · **2.91** · **1.23** | **2.94** · **2.93** · **1.24** | **7.12** · **7.25** · **1.11** |

### command_line

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| a usual command line, 1,000 starts | **1.25** · **1.26** · 0.95 | **1.30** · **1.25** · 0.96 | **1.20** · **1.14** · **1.17** | **1.23** · **1.17** · **1.17** | **1.06** · 1.05 · **1.21** |
| 10,000 words, 300 starts | **1.12** · **1.06** · 1.01 | **1.17** · **1.11** · 1.01 | 1.05 · 0.94 · **1.06** | **1.07** · 0.97 · **1.06** | 0.99 · 0.98 · **1.15** |

### process

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 2,000 runs one after another | 1.02 · 1.02 · 0.99 | 1.02 · 1.02 · 0.99 | 1.04 · 1.04 · **1.10** | 1.03 · 1.03 · **1.12** | 1.02 · 1.02 · **1.13** |
| 2,000 outputs one after another | 1.01 · 1.02 · 0.95 | 1.01 · 1.02 · 0.95 | 1.02 · 1.03 · **1.18** | 1.03 · 1.04 · **1.20** | 0.96 · 0.96 · **1.18** |
| 8,000 outputs of 8 tasks | 1.05 · 1.02 · 0.97 | **1.06** · 1.01 · 0.98 | **1.07** · 1.04 · **1.15** | **1.07** · 1.05 · **1.15** | 0.97 · 0.97 · **1.92** |
| 8 GB read from a pipe | **1.53** · **1.21** · 1.01 | 0.99 · 1.00 · 0.99 | 1.01 · 1.01 · **1.13** | 1.01 · 1.00 · **1.13** | 0.78 · 0.84 · **1.14** |
| 4 GB through a pipe and back | 0.99 · 1.02 · 1.01 | 1.00 · **1.31** · 0.99 | 1.02 · 1.03 · **1.21** | 1.02 · 1.02 · **1.19** | 0.98 · 1.00 · **1.20** |
| 1,000 pipelines of three programs | 1.02 · 1.01 · 0.94 | 1.03 · 1.02 · 0.94 | 1.03 · 1.02 · **1.17** | 1.04 · 1.02 · **1.18** | 1.00 · 0.99 · **1.14** |
| 2,000 runs with a limit none of them meets | 0.98 · 0.97 · 0.95 | 0.96 · 0.96 · 0.96 | 1.00 · 1.00 · **1.13** | 0.99 · 0.99 · **1.12** | 0.96 · 0.95 · **1.19** |

### The program `mirror`

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| a site of 49,500 files, two versions | 0.99 · 0.99 · 0.98 | 0.98 · 0.97 · 0.98 | 0.97 · 0.96 · 0.98 | 0.97 · 0.96 · 0.98 | 0.95 · 0.96 · 0.87 |

### The program `runner`

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 2,000 jobs of a build, 8 at once | 0.97 · 0.93 · 0.86 | 1.01 · 0.97 · 0.87 | 1.01 · 0.98 · 1.03 | 1.01 · 0.99 · 1.00 | 1.00 · 0.92 · **1.12** |

## The second input

### files

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 4 files of 50 MB in many writings, read whole | 0.78 · 0.51 · 1.00 | 0.76 · 0.51 · 1.00 | **1.75** · **1.25** · 1.01 | **1.75** · **1.25** · 1.01 | **1.41** · **1.21** · 0.40 |
| 10 files of 10 MB, written whole | 1.02 · 1.02 · **1.14** | 1.03 · 1.03 · **1.15** | 0.76 · 0.76 · **1.15** | 0.90 · 0.90 · **1.15** | **1.13** · 0.90 · 1.01 |
| 50 MB of short lines, read | **1.45** · **1.44** · **1.08** | **1.48** · **1.48** · **1.08** | **1.23** · **1.23** · **1.06** | **1.29** · **1.28** · **1.06** | **1.36** · **1.36** · **1.08** |
| 300,000 lines of 1 KB written | **1.29** · **1.26** · 1.05 | **1.30** · **1.28** · 1.03 | **1.18** · **1.16** · **1.13** | **1.17** · **1.15** · **1.16** | 1.00 · 0.91 · **1.21** |
| 50 MB of short lines, every one printed | **1.54** · **1.53** · **1.08** | **1.53** · **1.52** · **1.11** | **1.64** · **1.63** · 1.03 | **1.75** · **1.75** · 1.03 | **1.39** · **1.40** · **1.09** |
| 1,000,000 places of 64 bytes, one behind the other | 0.09 · 0.09 · **1.20** | 0.09 · 0.09 · **1.20** | 0.17 · 0.17 · **1.06** | 0.15 · 0.15 · **1.06** | 0.12 · 0.11 · **1.14** |
| 5,000 files from deep folders, copied | 0.98 · 0.97 · 0.94 | 0.99 · 0.99 · 0.93 | 0.95 · 0.95 · 1.01 | 0.95 · 0.95 · 1.01 | **1.07** · 1.04 · 1.02 |
| 5,000 folders of 20 names | 0.96 · 0.96 · **1.76** | 0.96 · 0.96 · **1.70** | 0.88 · 0.88 · **2.10** | 0.91 · 0.91 · **2.03** | 0.96 · 0.96 · **1.10** |
| 8,000 files in folders ten deep, walked | **1.12** · **1.12** · 0.94 | **1.11** · **1.11** · 0.93 | **1.10** · **1.10** · **1.06** | **1.06** · **1.06** · **1.07** | 1.02 · 1.02 · **1.07** |
| the sizes of 50,000 files, half of them not there | 1.01 · 1.01 · 0.88 | 1.03 · 1.03 · 0.89 | 1.02 · 1.02 · 0.90 | 0.98 · 0.98 · 0.91 | 1.04 · 1.04 · 0.63 |
| 60 folders a hundred deep, made and deleted | **1.10** · **1.12** · 0.96 | **1.10** · **1.12** · 0.96 | **1.11** · **1.16** · **1.08** | **1.15** · **1.21** · **1.08** | 1.00 · 1.00 · **1.09** |
| a file of 1 MB saved 200 times | 1.00 · 1.02 · 1.00 | 1.00 · 1.03 · 1.00 | 1.00 · 1.02 · **1.16** | 1.00 · 1.02 · **1.16** | 0.91 · 0.97 · 1.05 |
| 5,000 files eight deep, opened inside a root | 0.99 · 0.99 · **1.69** | 1.00 · 1.00 · **1.70** | 1.05 · 1.05 · **2.03** | 1.01 · 1.01 · **2.01** | 0.17 · 0.17 · 1.03 |
| 200 files of 1 MB, read by 8 tasks | 0.77 · 0.53 · 0.37 | 0.68 · 0.52 · 0.36 | 1.04 · 0.82 · 0.32 | 0.91 · 0.75 · 0.32 | 1.02 · 0.98 · 0.76 |

### path

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 1,000,000 deep paths past ASCII, built and taken apart | 0.67 · 0.67 · **1.19** | 0.75 · 0.75 · **1.27** | 0.71 · 0.71 · **1.31** | 0.72 · 0.72 · **1.31** | 0.65 · 0.65 · 0.94 |
| the same, each part joined into a new text | 0.34 · 0.34 · **1.12** | 0.36 · 0.36 · **1.19** | 0.32 · 0.32 · **1.22** | 0.31 · 0.31 · **1.22** | 0.36 · 0.36 · 0.85 |
| 2,000,000 deep names from outside | **1.84** · **1.84** · **1.21** | **2.14** · **2.14** · **1.28** | **2.36** · **2.36** · **1.28** | **2.36** · **2.36** · **1.28** | **1.91** · **1.91** · 1.01 |

### environment

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| a variable of 4 KB among a thousand, read 1,000,000 times | **20.73** · **20.31** · **1.21** | **27.58** · **27.11** · **1.27** | **19.87** · **19.77** · **1.22** | **20.09** · **19.93** · **1.22** | **37.51** · **42.28** · **1.13** |

### command_line

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| the usual command line with an option misspelled, 1,000 starts | **1.18** · **1.14** · 0.96 | **1.25** · **1.23** · 0.95 | **1.18** · **1.12** · 1.05 | **1.18** · **1.13** · 1.05 | 1.05 · 1.04 · **1.18** |
| 10,000 patterns given one by one, 300 starts | **1.10** · **1.07** · **1.54** | **1.08** · 1.05 · **1.56** | 0.90 · 0.83 · **1.62** | 0.86 · 0.81 · **1.62** | 0.94 · 0.89 · **1.09** |

### process

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 2,000 runs by a program that holds 1 GB | 0.69 · 0.70 · 1.00 | 0.70 · 0.70 · 1.00 | 0.78 · 0.78 · 1.00 | 0.78 · 0.79 · 1.00 | 1.01 · 1.01 · 1.00 |
| 1,000 outputs of 1 MB in many writings | 0.55 · 0.42 · 1.01 | 0.47 · 0.43 · 1.02 | 0.77 · 0.54 · **1.17** | 0.73 · 0.54 · **1.16** | 0.51 · 0.51 · **1.54** |
| 8,000 outputs of 64 tasks | 1.01 · 1.01 · 1.01 | 1.01 · 1.02 · **1.06** | 1.03 · 1.05 · **1.19** | 1.03 · 1.04 · **1.18** | 1.00 · **1.12** · **2.70** |
| 1 GB of a log, read by its lines from a pipe | 0.96 · 0.95 · 1.01 | 0.93 · 0.91 · 0.99 | **1.08** · **1.21** · **1.10** | **1.08** · **1.21** · **1.13** | **1.58** · **1.39** · **1.15** |
| 4 GB through a pipe and back, 4 KB at a time | **1.37** · **1.30** · **1.06** | **1.35** · **1.25** · **1.09** | **1.15** · **1.18** · **1.20** | **1.18** · **1.17** · **1.19** | 1.04 · **1.09** · **1.23** |
| 4 times 1 GB through three programs | 1.01 · 1.00 · 0.94 | 1.00 · 1.00 · 0.93 | 1.01 · 1.00 · **1.13** | 1.01 · 1.00 · **1.13** | 1.00 · 1.00 · **1.19** |
| 300 runs stopped by a limit of 10 ms | 0.99 · 0.97 · 0.91 | 0.99 · 0.98 · 0.91 | 0.99 · 1.00 · **1.11** | 0.98 · 1.00 · **1.13** | 0.95 · 1.01 · **1.19** |

### The program `mirror`

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 40 films of 12.5 MB, one of them another, two versions | 1.00 · 1.00 · 1.02 | 1.00 · 1.00 · 1.03 | 1.01 · 1.02 · **1.15** | 1.02 · 1.02 · **1.11** | 0.96 · 0.97 · **1.09** |

### The program `runner`

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 400 suites that write 1 MB, one in four failing, 8 at once | **1.13** · 0.96 · 0.86 | **1.12** · 0.99 · 0.88 | **1.12** · 0.99 · **1.08** | **1.14** · 0.99 · **1.08** | 0.98 · 0.90 · **1.15** |

## A server with nothing beside the program

On the servers of GitHub's CI an agent of the host watches what runs there. It takes 40 to 90 ms of a processor in each run of an SG program that starts programs, and next to none beside Rust or C
([how that was seen, and what was tried](../design/decisions/2026-12-27.md#what-the-servers-of-the-ci-add)). It was left alone, and the tables above are as they came. So the cases that start programs were run once more where no
such agent is to be seen: a virtual server of four processors (an AMD EPYC 7763, a codespace of GitHub), the second inputs, ten rounds, on 27 December 2026, seconds · seconds of the processor · MB:

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| `process`: 2,000 runs by a program that holds 1 GB | 1.340 · 1.372 · 1026.1 | 2.463 · 3.476 · 1045.8 | 1.876 · 1.905 · 1026.6 | 0.71 | 0.72 | 1.00 |
| `process`: 1,000 outputs of 1 MB in many writings | 1.786 · 1.988 · 3.4 | 4.123 · 6.942 · 13.9 | 3.928 · 4.146 · 3.8 | 0.45 | 0.48 | 0.93 |
| `process`: 8,000 outputs of 64 tasks | 3.153 · 11.370 · 3.2 | 3.545 · 12.697 · 8.9 | 3.109 · 11.219 · 3.4 | 1.01 | 1.01 | 0.96 |
| `process`: 1 GB of a log, read by its lines from a pipe | 0.568 · 0.852 · 2.0 | 0.650 · 0.991 · 2.4 | 0.974 · 1.314 · 2.4 | 0.87 | 0.86 | 0.84 |
| `process`: 4 GB through a pipe and back, 4 KB at a time | 2.838 · 6.551 · 2.2 | 3.257 · 4.943 · 2.4 | 3.724 · 8.449 · 2.6 | 0.87 | **1.33** | 0.92 |
| `process`: 4 times 1 GB through three programs | 2.616 · 6.930 · 2.0 | 3.596 · 11.393 · 2.6 | 2.616 · 6.903 · 2.6 | 1.00 | 1.00 | 0.84 |
| `process`: 300 runs stopped by a limit of 10 ms | 3.073 · 0.348 · 2.4 | 3.109 · 0.479 · 5.5 | 3.428 · 0.358 · 2.9 | 0.99 | 0.97 | 0.83 |
| `runner`: 400 suites that write 1 MB, one in four failing, 8 at once | 0.184 · 0.661 · 3.1 | 0.202 · 0.729 · 9.1 | 0.184 · 0.667 · 3.8 | 1.00 | 0.99 | 0.83 |

With the first inputs, `many` with 1,000 programs and `runner` were timed there while [4416](../design/decisions/2026-12-27.md#a-program-starts-beside-the-caller-of-its-task) was made: 0.98 and 0.96 of Rust's time.

## Where SG is past the line

In time, or in the time of the processor where that is said. "Not looked into" means just that; a second input is not a reason to mend anything for this page.

| Case | What is seen | Why | What is done about it |
|---|---|---|---|
| A variable of the environment read | 2.91 to 5.27 times Go on the servers and 7.12 on the Mac; one of 4 KB among a thousand 19.87 to 27.58 and 37.51. Beside Rust, which also looks through them all, 1.06 to 1.12 and 1.00 to 1.16 on the servers, 1.08 and 1.13 on the Mac. A read takes SG 0.50 to 1.13 µs in that worst case | Go puts all variables into a map at the first read and lends a value from where it lies. SG asks the C library, which looks from the first on, then checks that the value is UTF-8 and copies it into a text of the program's own | Open, and among the first of the last mending: an index made at the first read, which is safe since no program can set a variable |
| Names from outside, past ASCII and eight and more folders deep, held inside a folder | 1.84 to 2.36 times Rust on the servers and 1.91 on the Mac, for 0.78 to 1.29 s for two million; 0.77 to 0.89 times Go. Usual names 0.91 to 1.03 and 0.50 | The name is gone over several times: for a `\`, for a `:`, for each `/`, for the characters of each part and for the names of Windows. It was read in the code; what each costs was not measured. SG refuses more than the others do ([the trial](../trials/std/system.md#path)) | Open, and among the first of the last mending: one pass over the bytes, and characters only where a byte is past ASCII |
| Lines read | A log 1.48 to 1.64 times Go on the servers and 1.50 on the Mac, short lines 1.23 to 1.48 and 1.36. Beside Rust 0.46 to 0.75 and 0.52 to 0.82 on the servers | Go looks at no byte of a line. SG checks that each is UTF-8 and copies it into the text of the program ([4413](../design/decisions/2026-12-27.md#files-in-fewer-steps)) | Kept: a text that is not UTF-8 is not let in |
| Lines that hold a word, printed | A log 1.07 to 1.36 times Go on the servers and 1.02 on the Mac, short lines, all of them printed, 1.53 to 1.75 and 1.39. Beside Rust 0.65 to 0.99 and 0.79 to 1.09 on the servers | The check and the copy, as above, are part of it. What else there is was not looked into | Open |
| Files of 50 MB read whole | 1.75 times Go on the Neoverses and 1.41 on the Mac, 0.78 and 0.76 on x86-64. Beside Rust 0.07 to 0.18 on the servers | Most likely the check of UTF-8, which takes thirty-two bytes at a time on x86-64 since 4413 and sixteen on Arm; it was not measured apart | Kept |
| Lines of 1 KB written | 1.17 to 1.30 times Go on the servers, 9 to 22 ms for 300 MB, 0.90 to 0.96 times Rust; 1.00 on the Mac. Short lines 0.74 to 0.80 | Not looked into | Open |
| A program started for its command line | A usual one 1.20 to 1.30 times Rust with `lexopt` on the servers, 120 to 196 µs a start, and 1.06 on the Mac; with an option misspelled 1.18 to 1.25 and 1.05; 10,000 words 1.05 to 1.17 and 0.99, 10,000 patterns 0.86 to 1.10 and 0.94. Beside `clap` 1.11 to 1.20 and 0.51 to 0.70 on the servers, beside Go 0.46 to 0.47 and 0.80 to 1.00 | The start of SG's allocator, mimalloc: with that of the C library 1,000 starts took 0.78 s in the place of 1.04 ([the decision](../design/decisions/2026-12-27.md#files-in-fewer-steps)). What it asks the system about its memory is 0.06 ms of a start; the rest was not looked into | Kept: programs that work with values are quicker by it ([4077](../design/decisions/2026-12-22.md#the-allocator-of-a-release-build-on-linux)) |
| Bytes through a pipe and back, 4 KB at a time | 1.15 to 1.37 times Rust on the servers and 1.04 on the Mac; on the [virtual server](#a-server-with-nothing-beside-the-program) SG is ahead of both, at 0.87 of Go's time for 1.33 times its processor. 64 KB at a time 0.99 to 1.02 on the servers, for 1.02 to 1.31 times the processor | Not looked into | Open |
| 8 GB read from a pipe, on AMD | 1.53 times Go on AMD, 1.04 of Rust; 0.99 to 1.01 on the other servers, 0.78 on the Mac | Go's reader does not sleep while the pipe is empty, it asks again and again: 384 changes of a thread in a run where SG and Rust have 82,000. To wake a thread costs much on these virtual processors | Kept: a program that waits should leave the processor to others |
| Lines from a pipe | 1.08 times Go on the Neoverses, 0.96 and 0.93 on x86-64, 1.58 on the Mac; 0.61 to 0.83 times Rust on the servers | The check and the copy of a line, as above, as far as is known | Kept |
| Folders in folders | 8,000 files ten deep walked 1.06 to 1.12 times Rust on the servers, 1.02 on the Mac; 60 folders a hundred deep made and deleted 1.10 to 1.15 and 1.00. As the packages of a project lie 0.99 to 1.02, three deep 1.03 to 1.07 | The first asks for each file by its whole path in all three, and SG puts each folder in order, which `walkdir` does not. How much that is, and the second, were not looked into | Open |
| Programs that many tasks start | 8,000 from 8 tasks 1.05 to 1.07 times Rust on the servers and 0.97 on the Mac; `runner` with jobs that write 1 MB 1.12 to 1.14 on the servers, 10 to 12 ms, and 0.98 on the Mac | What the servers of the CI add, as far as is known: on the [virtual server](#a-server-with-nothing-beside-the-program) `runner` is even with Rust | Left |
| Files read by 64 tasks, on the Mac | 1.24 times Go for 1.11 times the processor; 0.76 to 0.99 on the servers for 0.24 to 0.32 | Each file goes to a thread and back. Linux says whether a file can be read without waiting (4397), and macOS has no such question | Kept |
| By a little | `files`: 100,000 places of 4 KB in 1 GB 1.08 on x86-64 1 (8 ms), 1.09 on x86-64 2 (10 ms); `files`: 20 files of 10 MB, copied 1.07 on x86-64 1 (3 ms), 1.06 on x86-64 2 (4 ms), 1.11 on the Mac (1 ms); `files`: 10 files of 10 MB, written whole 1.13 on the Mac (3 ms); `files`: 5,000 files from deep folders, copied 1.07 on the Mac (35 ms) | Not looked into | Left |

In memory, where it is 1.5 MB or more:

| Case | What is seen | Why |
|---|---|---|
| Files read by 64 tasks, on the Mac | 179.9 MB against 28.8; 9.9 to 10.3 against 17.4 to 18.6 on the servers | Threads for the files, as above, each with memory of its own. It was measured on Linux, before 4397, and not on the Mac |
| Folders listed | One of 100,000 names 14.6 to 15.0 MB against 11.1 to 11.7 on the servers and 12.3 against 10.4 on the Mac; 5,000 of 20 names 5.1 to 5.5 against 2.5 to 3.2 and 3.7 against 3.4 | Not looked into |
| Files eight deep, opened inside a root | 5.0 to 5.5 MB against 2.5 to 3.2 on the servers and 3.3 against 3.2 on the Mac | Not looked into |
| Patterns given one by one | 5.2 to 5.5 MB against 3.2 to 3.6 on the servers and 4.0 against 3.6 on the Mac | Not looked into |
| Files of 10 MB written whole | 13.1 to 13.8 MB against 11.3 to 12.1 on the servers, about 10 MB of it the text that all three hold, and 11.8 against 11.6 on the Mac | Not looked into |
| Programs whose output is taken, on the Mac | From 64 tasks 7.2 MB against 2.7, from 8 4.9 against 2.6, 1 MB each one after another 5.5 against 3.6 | Not looked into |

## What was mended

Between two runs of the first inputs, both on 27 December 2026, for every program and not for a case, each with its numbers in [the decisions of 27 December](../design/decisions/2026-12-27.md):
files read by tasks without a thread where Linux has them at hand (4397), pieces read from here and there (4398), a file copied by the system on Linux (4399) and shared on macOS (4415), a file read whole with fewer questions (4410),
the names of a folder put in order (4411), the start of a program on Linux (4412), the check of UTF-8 on x86-64 (4413), programs that many tasks start at once (4416) and the memory of what starts them (4417, which [4436](../design/decisions/2026-12-29.md#huge-pages-where-a-program-fills-them) does for every program since).
Before them 18 and 20 of the 29 cases were on the line in time with the first input on the two servers of x86-64, and 18 on each of those of Arm. A block that was stale, which 4398 brought to light, [was a mistake of ours](../design/decisions/2026-12-27.md#a-block-that-was-stale)
and is mended too. What is open is in [Slower than C](slower-than-c.md#files-and-the-system-against-go-and-rust).

**Things to know of these runs.**

- **Two of the second inputs were not unseen.** The form of the second input of `async`, 8 tasks and files of 1 MB, and that of `random`, 64 bytes, each behind the one before, were run by mistake on 27 December while 4397 and 4398 were held to the compiler before them. Nothing was changed for what they told.
- **On the Mac `process` and `runner` were run with the folders macOS gives by itself first in `PATH`**, `/usr/bin:/bin:/usr/sbin:/sbin`. Rust has macOS try to start the program in each folder of `PATH` in turn, and SG and Go look for the file first. With `echo` in the 18th folder of a longer one, 15 of 16 runs of Rust's `many` ended because macOS
  refused a start, also with [the four threads](../trials/std/system.md#process) it is given, and the one that did not took 2.0 seconds in the place of 1.1; with the short `PATH` all 16 ended well. So Rust is measured here at its best.
- **The disk is not in these numbers**: what is read has been read before, and nobody waits until what is written lies there.

**Files and the system are closed** with these cases past the line, on 27 December 2026
([choice 4418](../design/decisions/2026-12-27.md#files-and-the-system-are-closed)): no more is mended for this page alone, and every case is run again, with both
inputs, when the last module has been through.

## Running it again

```sh
python3 trials/measure.py std/files std/path std/environment std/command_line std/process std/mirror std/runner
```

That takes 34 minutes on the Mac, and with `--closing`, for the second inputs, 29 minutes. For `std/process` and `std/runner` put the folders of the system first in `PATH`, as above.
