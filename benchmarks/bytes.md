# Bytes against Go and Rust

What makes other bytes of bytes, whatever they mean, and what hands them on: compression and zip archives, hashes and checksums, streams, random numbers and the
log. These are the 34 ordinary operations and the two programs of [`trials/std`](../trials/std/bytes.md), in SG, Go and Rust. That page says of each case why it is there,
what it calls in each language and whom that favours; [How it is measured](method.md) has the rules, and [every number of these runs](bytes-numbers.md) has a page of its own.

| On the line, first input / second, of 36 | Time | Processor | Memory |
|---|---:|---:|---:|
| x86-64 1 | 19 / 16 | 16 / 12 | 8 / 5 |
| x86-64 2 | 18 / 16 | 14 / 16 | 8 / 5 |
| Arm 1 | 21 / 13 | 19 / 13 | 6 / 4 |
| Arm 2 | 24 / 15 | 22 / 14 | 5 / 4 |
| Mac, M3 Max | 25 / 20 | 25 / 20 | 7 / 3 |

A case is on [the line](method.md#the-rival-and-the-yardstick) where SG is within 5% of the best build of Go or Rust, or better; each cell says it for the first input
and for the second. **The first input is the one SG was mended by**, so it says what that work came to, and the second, which nothing was mended for, how much of it
holds for an input SG had not been held to. In memory most of these programs hold 2 to 5 MB, and what SG holds more than the others is mostly
0.1 to 1 MB; [where it is 2 MB and more](#two-megabytes-more-on-linux) mostly has one cause.

Beside one of the two languages alone, the first input / the second. The mean is the geometric one of SG's time over that of the best build, over all the cases;
it hides what the tables show:

| In time | On the line beside Go, of 36 | Mean | On the line beside Rust, of 36 | Mean |
|---|---:|---:|---:|---:|
| x86-64 1 | 29 / 27 | 0.73 / 0.73 | 24 / 21 | 0.89 / 1.07 |
| x86-64 2 | 29 / 25 | 0.75 / 0.72 | 24 / 21 | 0.89 / 1.00 |
| Arm 1 | 29 / 27 | 0.62 / 0.70 | 26 / 19 | 0.83 / 0.98 |
| Arm 2 | 31 / 29 | 0.61 / 0.70 | 27 / 18 | 0.82 / 0.98 |
| Mac, M3 Max | 31 / 32 | 0.62 / 0.67 | 28 / 23 | 0.79 / 0.98 |

**Taken** on 26 December 2026 on the servers and 27 December 2026 on the Mac, SG at `47cf73de`. The first four columns are servers GitHub runs its jobs on, of 4 processors and 16 GB each, virtual and shared with
others: Ubuntu 24.04, glibc 2.39, GCC 13.3.0; Linux counts first ([4126](../design/decisions/2026-12-24.md#measured-on-linux)). The Mac is an Apple M3 Max with 48 GB, macOS 27.2.1, on mains power: Apple clang 21.0.0. Go is 1.27.4 and Rust
1.99.1 on all. One round to warm up and ten that count, the builds in an order drawn anew for each round; the median is taken. Every build was held to the same output before anything was timed. The ten runs of SG lay further apart than 10% of their
median in 18 and 22 of the 36 cases on x86-64 with the first input and in 16 and 19 with the second, in 5 to 8 on Arm, and in 12 and 11 on the Mac. Windows is not measured yet.

A run on the servers was made in parts, and each part got a server of its own, so **a column is not one machine**, and the first input and the second of a trial are mostly from different ones. The processor of each part, the first input / the second:

| Part | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 |
|---|---|---|---|---|
| `compression` | EPYC 9V74 / Xeon 6975P | Xeon 6973P / Xeon Platinum 8573C | Neoverse V3 for both | Neoverse N2 for both |
| `zip` | Xeon Platinum 8573C / Xeon 6975P | Xeon Platinum 8573C / EPYC 9V74 | Neoverse N2 for both | Neoverse N2 for both |
| `hash`, `checksum` | EPYC 7763 / EPYC 9V74 | Xeon 6975P for both | Neoverse V3 for both | Neoverse N2 / Neoverse V3 |
| `streams`, `random` | Xeon Platinum 8573C / EPYC 9V45 | Xeon 6975P / EPYC 9V74 | Neoverse N2 for both | Neoverse N2 for both |
| `log` | Xeon 6975P / EPYC 9V45 | EPYC 9V74 / Xeon Platinum 8573C | Neoverse N2 for both | Neoverse N2 / Neoverse V3 |
| `backup`, `upload` | EPYC 9V45 for both | EPYC 7763 / Xeon 6973P | Neoverse N2 for both | Neoverse N2 / Neoverse V3 |

Each cell of the tables is SG divided by the best build of Go or Rust, in **time · time of the processor · memory**: below 1 SG is
better, in bold it is past the line. The best is looked for in each measure by itself, so a row can hold SG to three
different builds.

## The first input

### compression

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 100 MB of a log, compressed | **1.33** · **1.31** · **2.12** | **1.31** · **1.33** · **2.07** | **1.33** · **1.33** · **2.37** | **1.23** · **1.23** · **2.35** | **1.19** · **1.19** · **1.24** |
| 100 MB of a log, compressed at level 1 | **1.24** · **1.64** · **2.02** | **1.12** · **1.60** · **2.11** | **1.29** · **1.23** · **2.34** | **1.26** · **1.28** · **2.33** | **1.07** · **1.06** · **1.26** |
| 100 MB of a log, opened | **1.13** · **1.13** · **1.40** | **1.15** · **1.14** · **1.38** | 0.88 · 0.88 · **1.53** | 0.93 · 0.93 · **1.51** | 0.83 · 0.82 · **1.46** |
| 99,640 records, each compressed and opened | 1.02 · 1.02 · **1.96** | **1.07** · **1.07** · **1.94** | **1.09** · **1.09** · **2.13** | 1.04 · 1.04 · **2.14** | **1.14** · **1.14** · **1.17** |
| 100 MB that do not compress, compressed | **1.21** · **1.51** · **1.31** | **1.25** · **1.18** · **1.30** | **1.22** · **1.44** · **1.41** | **1.07** · **1.20** · **1.42** | 1.05 · 1.02 · **1.27** |

### zip

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 100 MB in 10,001 entries, written | **1.13** · **1.12** · 1.04 | **1.13** · **1.11** · 1.04 | 1.03 · 1.01 · 1.05 | 1.02 · 1.00 · 1.05 | 0.98 · 0.98 · 1.01 |
| 10,001 entries, read | 0.80 · 0.68 · **1.59** | 0.79 · 0.67 · **1.58** | 0.78 · 0.64 · **1.78** | 0.78 · 0.65 · **1.77** | 0.75 · 0.64 · 1.02 |
| 100,000 entries, listed | 0.79 · 0.57 · 0.88 | 0.77 · 0.55 · 0.88 | 0.54 · 0.42 · 0.90 | 0.55 · 0.42 · 0.90 | 0.65 · 0.41 · 0.89 |
| 17,000 documents of 20 entries, each opened for one | 0.98 · 0.98 · 0.88 | 0.98 · 0.98 · 0.85 | 0.91 · 0.91 · 0.93 | 0.91 · 0.91 · 0.93 | 0.91 · 0.91 · 0.98 |
| 100 MB of a log, copied out | 0.94 · 0.86 · **1.31** | 0.98 · 0.85 · **1.34** | 0.95 · 0.87 · **1.15** | 0.92 · 0.86 · **1.18** | 0.77 · 0.76 · **1.22** |

### hash

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 100 MB of a log, SHA-256 | 1.03 · 1.03 · **1.18** | 1.04 · 1.04 · **1.09** | 1.03 · 1.03 · **1.23** | 1.02 · 1.01 · **1.22** | 0.97 · 0.97 · **1.13** |
| 100 MB of a log, SHA-512 | 0.99 · 0.98 · **1.18** | 0.91 · 0.91 · **1.08** | **1.07** · **1.07** · **1.27** | 1.05 · 1.04 · **1.22** | 1.00 · 1.00 · **1.13** |
| 10,000,000 hashes, chained | **1.12** · **1.12** · **1.24** | **1.09** · **1.09** · **1.16** | **1.10** · **1.10** · **1.25** | **1.14** · **1.14** · **1.30** | 0.98 · 0.98 · **1.15** |
| 921,952 lines, each signed | 0.94 · 0.94 · **1.18** | 0.90 · 0.90 · **1.08** | 1.05 · 1.05 · **1.22** | 1.00 · 1.00 · **1.27** | **1.45** · **1.45** · **1.12** |

### checksum

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 100 MB of a log, CRC-32 | **1.22** · **1.20** · 1.04 | **1.18** · **1.17** · **1.09** | **1.09** · **1.09** · **1.16** | **1.13** · **1.13** · **1.14** | **1.11** · **1.13** · **1.15** |
| 100 MB of a log, Adler-32 | **1.27** · **1.27** · 1.03 | **1.18** · **1.18** · 1.02 | **1.06** · **1.07** · **1.15** | 1.04 · 1.04 · **1.16** | 1.03 · 1.03 · **1.15** |
| 921,952 lines, each a CRC-32 | **1.19** · **1.19** · **1.23** | **1.19** · **1.19** · **1.22** | **1.44** · **1.44** · **1.31** | **1.39** · **1.37** · **1.32** | **1.26** · **1.27** · **1.16** |

### streams

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 100 MB, copied 64 KB at a time | 1.00 · 1.05 · **1.06** | 1.00 · **1.09** · **1.10** | 1.00 · 1.03 · 1.04 | 1.00 · 1.02 · **1.09** | 1.00 · 1.01 · **1.09** |
| 100 MB, copied 16 bytes at a time | 1.00 · 0.99 · **1.18** | 1.00 · **1.10** · **1.19** | **1.07** · **1.29** · **1.12** | **1.06** · **1.29** · **1.15** | 0.91 · 0.89 · **1.20** |
| 100 MB, through a reader that wraps one | 1.02 · **1.09** · **1.14** | 1.00 · **1.10** · **1.19** | 1.00 · 0.99 · **1.12** | 1.01 · 0.99 · **1.15** | 1.01 · 1.01 · **1.15** |
| 100 MB of memory, 64 bytes at a time | 0.88 · 0.88 · 1.01 | 0.83 · 0.81 · 1.01 | 0.99 · 0.99 · 1.01 | 0.98 · 0.98 · 1.01 | **1.19** · **1.21** · 1.00 |
| 100 MB of memory, awaited 4 KB at a time | **1.26** · **1.25** · 1.01 | 0.96 · 0.95 · 1.01 | 0.96 · 0.95 · 1.01 | 0.92 · 0.92 · 1.01 | **1.07** · 1.01 · 1.00 |

### random

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 100,000,000 numbers of 64 bits | 1.04 · 1.04 · **1.13** | 1.03 · 1.03 · **1.10** | 0.98 · 0.98 · **1.31** | 0.98 · 0.98 · **1.34** | 1.00 · 1.00 · **1.13** |
| 100,000,000 numbers up to 1,000 | 1.04 · 1.04 · **1.13** | **1.07** · **1.07** · **1.08** | **1.27** · **1.27** · **1.34** | **1.27** · **1.27** · **1.40** | **1.10** · **1.10** · **1.13** |
| 100 MB of bytes, 64 KB at a time | **1.17** · **1.17** · **1.07** | **1.08** · **1.08** · 1.05 | 0.88 · 0.88 · **1.14** | 0.88 · 0.88 · **1.15** | 1.04 · 1.04 · **1.13** |
| 100,000,000 numbers from 0 to 1 | **1.06** · **1.06** · **1.09** | 0.98 · 0.97 · **1.11** | 0.86 · 0.86 · **1.33** | 0.86 · 0.86 · **1.34** | 1.00 · 1.00 · **1.13** |
| 10,000,000 numbers, shuffled | 0.78 · 0.78 · **1.06** | 0.86 · 0.86 · **1.06** | 0.56 · 0.56 · **1.06** | 0.56 · 0.56 · **1.06** | 1.02 · 1.02 · 1.01 |
| 1,000,000 tokens of 32 bytes | **5.03** · **5.04** · **1.13** | **4.97** · **4.98** · **1.13** | **2.50** · **2.50** · **1.34** | **2.49** · **2.49** · **1.39** | **4.28** · **4.38** · **1.14** |
| 1,000,000 codes of six digits | **7.18** · **7.29** · 1.00 | **7.21** · **7.24** · 1.00 | **6.11** · **6.17** · **1.33** | **6.11** · **6.19** · **1.34** | **5.48** · **6.41** · **1.13** |

### log

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 1,000,000 lines | 0.45 · 0.86 · **1.39** | 0.53 · 0.57 · **1.46** | 0.46 · 0.62 · **1.56** | 0.43 · 0.59 · **1.49** | 0.34 · 0.37 · **1.22** |
| 100,000,000 lines that are off | **1.29** · **1.29** · **1.26** | **1.33** · **1.33** · **1.35** | **1.25** · **1.25** · **1.49** | **1.25** · **1.25** · **1.49** | 1.01 · 0.99 · **1.09** |
| 1,000,000 lines from four tasks | 0.75 · 0.38 · **1.27** | 1.02 · 0.51 · **1.50** | 0.86 · 0.49 · **1.73** | 0.83 · 0.48 · **1.73** | 0.84 · 0.31 · **1.43** |
| 500,000 lines of JSON with ten fields | 0.89 · **1.12** · **1.36** | 0.90 · **1.17** · **1.47** | 0.52 · 0.94 · **1.53** | 0.51 · 0.95 · **1.53** | 0.78 · 1.02 · **1.20** |
| 500,000 lines of JSON of a logger with ten fields | **1.16** · **1.67** · **1.37** | **1.27** · **1.89** · **1.43** | 0.42 · **1.38** · **1.49** | 0.43 · **1.37** · **1.49** | 0.97 · **1.58** · **1.20** |

### The program `backup`

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 1 GB of orders in 15 parts of 64 MB | **1.14** · **1.14** · **2.96** | **1.10** · **1.10** · **3.03** | **1.10** · **1.10** · **3.30** | **1.10** · **1.10** · **3.31** | 1.03 · 1.03 · **1.45** |

### The program `upload`

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 5,000 documents of 50 KB received and answered | 1.05 · **1.12** · **2.08** | **1.10** · **1.17** · **2.14** | 1.04 · **1.08** · **2.37** | 1.04 · **1.08** · **2.36** | 0.88 · 0.91 · **1.08** |

## The second input

### compression

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| the 211 MB of Silesia, compressed | **1.20** · **1.19** · **2.13** | **1.18** · **1.19** · **2.16** | **1.21** · **1.22** · **2.48** | **1.09** · **1.11** · **2.50** | **1.06** · **1.06** · **1.34** |
| 100 MB of records in JSON, compressed at level 1 | **1.63** · **1.62** · **2.01** | **1.47** · **1.65** · **2.07** | **1.29** · **1.37** · **2.35** | **1.26** · **1.32** · **2.36** | 1.05 · 1.05 · **1.25** |
| the 211 MB of Silesia, opened | **1.07** · **1.07** · **1.35** | 1.05 · 1.05 · **1.38** | 0.94 · 0.93 · **1.51** | 0.97 · 0.97 · **1.53** | 0.88 · 0.87 · **1.47** |
| 6,153 answers of 16 KB, each compressed and opened | **1.13** · **1.13** · **1.92** | **1.13** · **1.12** · **1.94** | **1.09** · **1.09** · **2.18** | 1.04 · 1.03 · **2.18** | 1.01 · 1.01 · **1.11** |
| 100 MB of zeros, compressed | **3.60** · **3.61** · **1.96** | **3.68** · **3.70** · **2.00** | **3.79** · **3.80** · **2.30** | **3.16** · **3.16** · **2.32** | **2.52** · **2.61** · **1.24** |

### zip

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 100 MB in 4 entries, written | **1.13** · **1.12** · **1.06** | **1.07** · 1.01 · **1.06** | **1.06** · 1.04 · **1.06** | 1.04 · 1.04 · **1.06** | 1.03 · 1.03 · **1.08** |
| 1,000 entries of many sizes, half of them stored, read | 0.85 · 0.85 · **2.58** | 0.86 · 0.86 · **2.60** | 0.86 · 0.86 · **2.98** | 0.86 · 0.86 · **2.98** | 0.81 · 0.79 · **2.78** |
| 100,000 entries deep in folders, listed | **1.86** · **1.37** · 0.89 | **1.56** · **1.24** · 0.89 | **1.66** · **1.29** · 0.91 | **1.67** · **1.30** · 0.91 | **2.04** · **1.78** · 0.88 |
| 80 workbooks, each opened for a sheet of 6,000 rows | 0.98 · 0.94 · **1.68** | 0.90 · 0.90 · **1.70** | 0.92 · 0.92 · **1.88** | 0.93 · 0.92 · **1.88** | 0.84 · 0.83 · **1.88** |
| 100 MB stored, copied out | 1.00 · **1.09** · **1.13** | 1.04 · **1.16** · **1.13** | 1.01 · **1.10** · 1.05 | 1.01 · **1.07** · 1.03 | **1.18** · **1.16** · **1.06** |

### hash

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 100 MB given 1,000 bytes at a time, SHA-256 | 1.01 · 1.01 · **1.08** | 1.02 · 1.02 · **1.07** | 1.02 · 1.02 · **1.18** | 1.02 · 1.02 · **1.22** | 0.98 · 0.97 · **1.13** |
| 100 MB given 1,000 bytes at a time, SHA-384 | 1.00 · 1.00 · **1.08** | 0.93 · 0.93 · **1.09** | **1.06** · **1.06** · **1.22** | **1.06** · **1.06** · **1.22** | 1.02 · 1.02 · **1.13** |
| 10,000,000 nodes of a tree, each of two hashes | 0.91 · 0.91 · **1.16** | 0.89 · 0.89 · **1.14** | 0.81 · 0.81 · **1.33** | 0.81 · 0.81 · **1.34** | 0.89 · 0.89 · **1.15** |
| 24,312 bodies of 4 KB, each signed | **1.20** · **1.18** · **1.08** | **1.15** · **1.14** · **1.08** | **1.21** · **1.21** · **1.22** | **1.21** · **1.20** · **1.26** | **1.16** · **1.17** · **1.11** |

### checksum

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 100 MB given 1,000 bytes at a time, CRC-32 | **1.16** · **1.14** · **1.09** | **1.13** · **1.13** · **1.09** | **1.08** · **1.08** · **1.16** | **1.09** · **1.06** · **1.14** | **1.18** · **1.20** · **1.15** |
| 100 MB of the largest byte, Adler-32 | **1.23** · **1.22** · 1.00 | **1.18** · **1.18** · 1.04 | 1.04 · 1.05 · **1.16** | 1.05 · 1.05 · **1.16** | 1.01 · 1.02 · **1.15** |
| 10,000,000 keys of a cache, each a CRC-32 | **1.14** · **1.14** · **1.22** | **1.08** · **1.07** · **1.22** | **1.47** · **1.47** · **1.32** | **1.47** · **1.47** · **1.31** | **1.31** · **1.32** · **1.15** |

### streams

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 100 MB, copied 1 MB at a time | 1.00 · 1.03 · **1.07** | 1.00 · 1.05 · **1.08** | 1.00 · 1.02 · **1.14** | 1.01 · 1.04 · **1.15** | 1.01 · 0.98 · **1.06** |
| 100 MB, copied a byte at a time | **1.24** · **1.45** · **1.16** | **1.30** · **1.47** · **1.19** | **1.37** · **1.53** · **1.15** | **1.37** · **1.51** · **1.13** | **1.45** · **1.46** · **1.20** |
| 100 MB, through four readers in one another | 1.01 · **1.10** · **1.16** | **1.13** · **1.27** · **1.16** | **1.17** · **1.38** · **1.15** | **1.19** · **1.41** · **1.09** | 1.01 · 1.00 · **1.15** |
| 100 MB of memory, 7 bytes at a time | 1.02 · 1.02 · 1.01 | 0.98 · 0.98 · 1.01 | 0.84 · 0.84 · 1.01 | 0.84 · 0.84 · 1.01 | 0.98 · 0.98 · 1.00 |
| 100 MB of memory, awaited 64 bytes at a time | 1.01 · 0.99 · 1.01 | 0.98 · 0.97 · 1.01 | **1.12** · **1.12** · 1.01 | **1.15** · **1.14** · 1.01 | **1.27** · **1.23** · 1.00 |

### random

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 50,000,000 rounds of a die, a chance and a coin | **3.48** · **3.48** · **1.11** | **2.24** · **2.25** · **1.09** | **1.43** · **1.43** · **1.32** | **1.43** · **1.43** · **1.34** | 0.98 · 0.98 · **1.13** |
| 100,000,000 numbers in a range past 2^62 | **2.53** · **2.53** · **1.13** | **2.04** · **2.04** · **1.13** | **1.55** · **1.55** · **1.33** | **1.55** · **1.55** · **1.33** | **2.23** · **2.24** · **1.13** |
| 100 MB of bytes, 16 at a time | **1.76** · **1.76** · 1.00 | **1.38** · **1.38** · 1.00 | **1.41** · **1.42** · **1.16** | **1.41** · **1.42** · **1.17** | **1.24** · **1.25** · **1.14** |
| 50,000,000 points in a square | 0.93 · 0.93 · **1.13** | 0.84 · 0.84 · **1.13** | **2.04** · **2.04** · **1.34** | **2.03** · **2.04** · **1.39** | 1.00 · 1.00 · **1.13** |
| 1,000,000 decks of cards, shuffled | 0.90 · 0.90 · **1.13** | 0.86 · 0.86 · **1.10** | **1.26** · **1.27** · **1.34** | **1.26** · **1.26** · **1.34** | **1.69** · **1.70** · **1.14** |
| 1,000,000 tokens of 16 bytes | **6.60** · **6.61** · **1.08** | **4.64** · **4.65** · **1.13** | **3.93** · **3.94** · **1.33** | **3.92** · **3.92** · **1.27** | **7.12** · **7.43** · **1.14** |
| 1,000,000 codes of twelve digits | **6.67** · **6.77** · **1.12** | **5.59** · **5.65** · **1.12** | **4.93** · **4.97** · **1.31** | **4.91** · **4.95** · **1.34** | **4.80** · **5.47** · **1.13** |

### log

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 1,000,000 lines with the name of a browser | 0.37 · 0.52 · **1.38** | 0.34 · 0.56 · **1.41** | 0.22 · 0.42 · **1.53** | 0.22 · 0.50 · **1.53** | 0.30 · 0.45 · **1.23** |
| 100,000,000 lines of a category that is off | **1.45** · **1.45** · **1.27** | **1.55** · **1.55** · **1.26** | **1.39** · **1.39** · **1.49** | **1.49** · **1.49** · **1.49** | **1.12** · **1.13** · **1.11** |
| 1,000,000 lines from 64 tasks | 1.00 · 0.45 · **2.52** | 0.96 · 0.43 · **2.54** | 0.94 · 0.46 · **3.94** | 0.92 · 0.48 · **2.46** | **2.19** · 0.24 · **3.37** |
| 250,000 lines of JSON with ten fields, two of them long | 0.90 · **1.23** · **1.36** | 0.66 · 1.04 · **1.41** | 0.72 · 0.98 · **1.56** | 0.61 · 1.04 · **1.59** | 0.79 · **1.06** · **1.20** |
| 1,000,000 lines of JSON of a logger with two fields | 0.32 · **1.07** · **1.31** | 0.36 · 1.05 · **1.34** | 0.25 · 0.80 · **1.43** | 0.31 · 1.05 · **1.43** | 0.40 · 0.69 · **1.15** |

### The program `backup`

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 1 GB that does not compress in 954 parts of 1 MB | **1.12** · **1.11** · **3.03** | **1.11** · **1.11** · **2.97** | **1.13** · **1.13** · **3.35** | **1.16** · **1.16** · **3.34** | 0.89 · 0.85 · **1.78** |

### The program `upload`

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 160 documents of 2 MB, one in four refused | **1.20** · **1.20** · **1.34** | **1.20** · **1.19** · **1.34** | **1.24** · **1.24** · **1.35** | **1.19** · **1.18** · **1.35** | 0.89 · 0.90 · **1.08** |

## What each wrote

A compressor that takes less time and writes more has not won, and a line of the log that says more is longer. Millions of bytes, the same on every machine:

| Case | SG | Go | Rust |
|---|---:|---:|---:|
| `compression`: 100 MB of a log, compressed | 19.80 | 20.42 | 18.37, 19.28 (zlib-rs) |
| `compression`: 100 MB of a log, compressed at level 1 | 23.23 | 25.03 | 28.05, 31.75 (zlib-rs) |
| `compression`: 100 MB that do not compress, compressed | 100.02 | 100.01 | 100.02, 100.03 (zlib-rs) |
| `compression`: the 211 MB of Silesia, compressed | 69.64 | 70.20 | 67.92, 68.71 (zlib-rs) |
| `compression`: 100 MB of records in JSON, compressed at level 1 | 23.42 | 25.08 | 28.99, 33.96 (zlib-rs) |
| `compression`: 100 MB of zeros, compressed | 0.10 | 0.20 | 0.10 |
| `zip`: 100 MB in 10,001 entries, written | 26.15 | 26.63 | 25.93 |
| `zip`: 100 MB in 4 entries, written | 13.65 | 14.39, 14.38 (klauspost) | 13.91 |
| `log`: 1,000,000 lines | 57.78 | 86.78, 77.78 (zap) | 57.78, 65.78 (appender) |
| `log`: 1,000,000 lines from four tasks | 64.45 | 93.45, 88.45 (zap) | 64.45, 72.45 (appender) |
| `log`: 500,000 lines of JSON with ten fields | 258.84 | 129.11, 124.67 (zap) | 142.67 |
| `log`: 500,000 lines of JSON of a logger with ten fields | 188.17 | 145.78, 141.33 (zap) | 173.33 |
| `log`: 1,000,000 lines with the name of a browser | 237.14 | 276.14, 267.14 (zap) | 236.14, 244.14 (appender) |
| `log`: 1,000,000 lines from 64 tasks | 64.02 | 93.02, 88.02 (zap) | 64.02, 72.02 (appender) |
| `log`: 250,000 lines of JSON with ten fields, two of them long | 315.54 | 157.62, 155.40 (zap) | 164.40 |
| `log`: 1,000,000 lines of JSON of a logger with two fields | 162.00 | 114.89, 106.00 (zap) | 170.00 |
| `backup`: 1 GB of orders in 15 parts of 64 MB | 212.83 | 215.19, 215.18 (fast) | 209.96, 212.02 (fast) |
| `backup`: 1 GB that does not compress in 954 parts of 1 MB | 1000.29 | 1000.21 | 1000.29, 1000.43 (fast) |
| `upload`: 5,000 documents of 50 KB received and answered | 2.22 | 1.14, 1.10 (fast) | 1.29 |
| `upload`: 160 documents of 2 MB, one in four refused | 0.07 | 0.04 | 0.04 |

SG's line of JSON has the message with the values in it, the template and the values again as fields, where Go's and Rust's have a message that is always the same and the fields
([3974](../design/decisions/2026-12-21.md#lines-with-fields-loggers-and-json)). What stands for `upload` is its log alone, and SG's is longer for the same reason.

## Where SG is past the line

In time, or in the time of the processor where that is said. "Not looked into" means just that; a second input is not a reason to mend anything for this page.

| Case | What is seen | Why | What is done about it |
|---|---|---|---|
| Compressed at level 6 | 1.33 and 1.31 times `klauspost/compress` on x86-64 with the log, 1.33 and 1.23 on the Neoverses, 1.19 on the Mac; with Silesia 1.20 and 1.18, then 1.21 and 1.09, and 1.06. Beside `zlib-rs`, on the servers, 0.46 to 0.52 with the log and 0.71 to 0.75 with Silesia | SG looks at 8 places where a match may begin and writes 3% less of the log, 1% less of Silesia. With 3 places it took 1.13 to 1.24 times as long as Go's and wrote as much ([4393](../design/decisions/2026-12-26.md#a-compressor-of-sgs-own)) | Kept |
| At level 1 | 1.24 and 1.12 on x86-64 with the log, 1.29 and 1.26 on the Neoverses, 1.07 on the Mac; with JSON 1.63 and 1.47, then 1.29 and 1.26, and 1.05. On x86-64 `zlib-rs` is mostly the quickest and writes 37 and 45% more than SG, elsewhere it is `klauspost/compress`, which writes 7 to 8% more | SG looks at two places for each match. What one alone would take was not measured | Open |
| Short texts, each compressed and opened | Records of 370 bytes 1.02 to 1.09 on the servers, 1.14 on the Mac; answers of 16 KB 1.04 to 1.13 and 1.01 | The search of level 6, as above, and what opens each, which SG makes anew and Go and Rust keep. How much each of them is was not measured | Left |
| Zeros, compressed | 3.16 to 3.79 times `zlib-rs` on the servers, 1.22 to 1.58 times `klauspost/compress`, 0.96 to 1.17 times `miniz_oxide`; 2.52 on the Mac | SG puts every place inside a match into its two tables, however long the match is | Open: a long match that leaves out some of its places |
| Noise, compressed | 1.07 to 1.25 on the servers, for 11 to 33 ms more of the processor for 100 MB; 1.05 on the Mac. Beside `zlib-rs` 0.17 to 0.22 on the servers | Not looked into since [4393](../design/decisions/2026-12-26.md#a-compressor-of-sgs-own), which stores what looks like noise and took a twentieth of the time there was | Open |
| Opened, on x86-64 | 1.13 and 1.15 with the log, 1.07 and 1.05 with Silesia. On the Neoverses 0.88 and 0.93, then 0.94 and 0.97; on the Mac 0.83 with the log, 0.88 with Silesia | Each index is checked, where `zlib-rs` copies in `unsafe` code. A document built without its checks took 1.09 and 1.11 times Rust's time where it took 1.32 and 1.39 with them ([4391](../design/decisions/2026-12-26.md#opening-deflate)), and both are quicker since | Open: one check for the slices of a whole loop |
| An archive written | With 10,001 entries 1.13 on x86-64, 1.03 and 1.02 on the Neoverses, 0.98 on the Mac; with 4 of them 1.13 and 1.07, then 1.06 and 1.04, and 1.03 | The compressor of level 6, as above | Kept |
| Names deep in folders, listed | 1.86 and 1.56 times Go on x86-64, 1.66 and 1.67 on the Neoverses, 2.04 on the Mac; 0.26 to 0.39 times Rust on the servers | SG holds every name against the others and refuses one that leads out of the folder or stands there twice; Go opens such an archive ([the trial](../trials/std/bytes.md#zip)) | Kept: the check is why the reader can be trusted |
| Hashes of 32 bytes, chained | 1.09 to 1.14 on the servers, 4 to 6 ns a hash, 0.98 on the Mac; with 64 bytes, two blocks, 0.81 to 0.91 on the servers and 0.89 on the Mac | What one call costs around its only block, of which [4388](../design/decisions/2026-12-26.md#the-end-of-a-hash-in-one-call) took a part | Left |
| SHA-512 and SHA-384 on the Neoverses | SHA-512 1.07 and 1.05, SHA-384 1.06, 4 to 7 ms for 100 MB. On x86-64 SHA-512 0.99 and 0.91, SHA-384 1.00 and 0.93, on the Mac 1.00 and 1.02 | Not looked into | Open |
| Texts signed (HMAC) | Bodies of 4 KB 1.15 to 1.21 times Go on the servers, 1.16 on the Mac; lines 0.90 to 1.05, and 1.45 on the Mac | SG's program reads its file as text and checks that it is UTF-8 ([below](#what-was-mended)), which for 100 MB of lines took 13 to 14 ms, about as much as SG is behind here. On the Mac also the bit that keeps the time of the processor's instructions from what they work on ([3363](../design/decisions/2026-12-26.md#the-end-of-a-hash-in-one-call)): the lines of a shorter log took 0.112 s with it and 0.081 without | Kept |
| CRC-32 and Adler-32 of 100 MB | CRC-32 1.09 to 1.22 on the servers and 1.11 on the Mac, given 1,000 bytes at a time 1.08 to 1.16 and 1.18; Adler-32 1.04 to 1.27 and 1.03, of the largest byte 1.04 to 1.23 and 1.01. 1 to 3 ms on the servers | From 4 KB on `crc32fast` folds sixteen streams at once, which in SG's C took twice the time. The rest was not looked into | Open |
| CRC-32 of short values | Lines 1.19 on x86-64, 1.44 and 1.39 on the Neoverses, 1.26 on the Mac; keys of a cache 1.14 and 1.08, then 1.47, and 1.31 | They are read as text. Reading the lines and nothing else took 51 ms as text and 37 as bytes on a Neoverse N2, 41 and 28 on a Xeon 6975P | Kept, [below](#what-was-mended) |
| A few bytes at a time | A byte 1.24 to 1.37 times Rust on the servers and 0.90 to 0.95 times Go, 2 to 3 ns a byte, 1.45 on the Mac; 16 bytes 1.07 and 1.06 on the Neoverses for 1.29 times the processor, 1.00 on x86-64 for 0.99 and 1.10. From memory 64 bytes at a time 1.19 on the Mac, 0.83 to 0.99 on the servers | What is left after [4389](../design/decisions/2026-12-26.md#a-few-bytes-at-a-time) was not looked into | Open |
| Four readers in one another | 1.17 and 1.19 on the Neoverses for 1.38 and 1.41 times the processor, 1.01 and 1.13 on x86-64 for 1.10 and 1.27, 1.01 on the Mac. One reader is on the line in time, for 0.99 to 1.10 times the processor | Not looked into | Open |
| Awaited, with nothing to wait for | 4 KB at a time 1.26 and 0.96 on x86-64, the first of them a Xeon 8573C, 0.96 and 0.92 on the Neoverses, 1.07 on the Mac; 64 bytes at a time 1.01 and 0.98, then 1.12 and 1.15, and 1.27 | Not looked into | Open |
| Numbers of a range up to 1,000 | 1.27 on the Neoverses, 1.04 and 1.07 on x86-64, 1.10 on the Mac | Rust draws them in another way | Open: the numbers a seed gives would change ([4366](../design/decisions/2026-12-26.md#draws-in-fewer-steps)) |
| Numbers of a range just past 2^62 | 2.53 and 2.04 on x86-64, 1.55 on the Neoverses, 2.23 on the Mac; 0.65 to 0.98 times Go on the servers | SG takes the bits the range needs and draws again until they fall inside, which here is every second time. Go multiplies, and Rust draws at most twice | Open, at the same price |
| A die, a chance and a coin; points in a circle | The first 3.48 and 2.24 on x86-64, 1.43 on the Neoverses, 0.98 on the Mac; the points 2.04 and 2.03 on the Neoverses, 0.93 and 0.84 on x86-64, 1.00 on the Mac | `if x < 0.25 { hits += 1 }` is a jump in what GCC 13 makes of SG's C, and no processor can foresee which way it goes: two such jumps a round on x86-64, for the chance and the coin, one on Arm, and one for each point on Arm alone. GCC 15 makes none of them on x86-64. It was read in the instructions; what the jumps cost was not measured apart | Mended since, on 31 December 2026 ([4604](../design/decisions/2026-12-31.md#an-if-that-only-counts-leaves-no-branch)): one added or none, without a jump. Beside Rust the first takes 1.02 to 1.09 on three servers of x86-64 and 0.80 and 0.93 on two of Arm, the points 1.05 and 1.22 on those of Arm |
| Bytes filled in, 16 at a time | 1.76 and 1.38 on x86-64, 1.41 on the Neoverses, 1.24 on the Mac: about 1 ns a call. 64 KB at a time 0.88 to 1.17 on the servers, at most 3 ms for 100 MB, and even with ten times as much ([4366](../design/decisions/2026-12-26.md#draws-in-fewer-steps)) | Not looked into | Open |
| Decks of cards, shuffled | 1.26 on the Neoverses, 0.90 and 0.86 on x86-64, 1.69 on the Mac | Rust takes several places out of one number, SG draws one for each | Kept: the order a seed gives is part of what `shuffle` promises |
| Tokens and codes | Beside Rust with `rand::rng()`, on the servers and the Mac: tokens of 32 bytes 2.49 to 5.03 and 4.28, of 16 3.92 to 6.60 and 7.12, codes of six digits 6.11 to 7.21 and 5.48, of twelve 4.91 to 6.67 and 4.80. Beside Rust that asks the system, as SG does, on the servers: 0.52 to 0.96, 0.35 to 0.68, 0.08 to 0.11 and 0.05 to 0.13 | SG asks the system each time, `rand::rng()` a generator in the program, which has to see a `fork` and keep its key out of a dump of the memory | Kept on purpose ([the trial](../trials/std/bytes.md#random)) |
| Lines that are off | 1.25 to 1.33 on the servers and 1.01 on the Mac, 0.2 to 0.5 ns a line; of a category that is off 1.39 to 1.55 and 1.12, 0.4 to 0.8 ns, 0.60 to 0.70 beside the same library of Rust as it is built by default | Not looked into | Open |
| Lines of JSON | Of a logger with ten fields 1.16 and 1.27 on x86-64 for 1.67 and 1.89 times the processor of `zap`, 0.42 and 0.43 on the Neoverses for 1.38 and 1.37, 0.97 on the Mac for 1.58. The others are on the line in time on the servers, for 0.94 to 1.17 times the processor with ten fields in each line, 0.98 to 1.23 where two of them are long, and 0.80 to 1.07 of a logger with two | `zap` makes the text of a logger's fields once, SG in each line ([4363](../design/decisions/2026-12-26.md#lines-of-the-log-in-fewer-steps)). And SG's line says the values twice, as [above](#what-each-wrote) | Open: a logger that keeps its fields as text |
| Lines from 64 tasks, on the Mac | 2.19 times Rust with `tracing-appender`, for 0.24 times the processor of `zap`, which takes the least of the others; the ten runs lay between 0.27 and 0.64 s. On the servers 0.92 to 1.00, and from four tasks 0.84 on the Mac | SG's program had 0.61 s of processor in 0.53 s, so little more than one core was at work. What the threads waited for was not looked into | Open |
| `backup` | 1.10 to 1.14 times Go with `klauspost/compress` on the servers, 0.76 to 0.79 times Rust with `zlib-rs`; with what does not compress 1.11 to 1.16 times Go and 0.11 to 0.12 times Rust. On the Mac 1.03 with orders and 0.89 with the other | The compressor, for orders its level 6, for the rest noise, as above. What else there is was not looked into | Left |
| `upload` | 1.04 to 1.10 on the servers with documents of 50 KB, for 1.08 to 1.17 times the processor, 1.19 to 1.24 with those of 2 MB; 0.88 and 0.89 on the Mac | Not looked into | Open |
| The processor alone | 100 MB copied out of an archive that stores them 1.07 to 1.16 on the servers, 3 to 6 ms, for 1.00 to 1.04 of the time, and 1.18 in time on the Mac, 5 ms; a file copied 64 KB at a time 1.05 and 1.09 on x86-64 | Not looked into | Left |

In memory, where it is 2 MB or more and not [the page of 2 MB](#two-megabytes-more-on-linux) alone:

| Case | What is seen | Why |
|---|---|---|
| Lines from 64 tasks | 6.4 to 10.7 MB on the servers against 2.6 to 3.0 for Rust, which asks the system for each line and takes 5 to 10 times as long; `zap` holds 12.5 to 13.1 and `tracing-appender`, which is as quick as SG there, 31 to 36. On the Mac 11.6 against 3.4 | Each thread that logs has 64 KB of its own to write into; how much of it that is was not measured |
| Entries of 100 bytes to 1 MB, read | 12.9 to 13.3 MB against 4.3 to 5.1 for Rust and 8.6 to 9.1 for Go. On the Mac 12.2 against 4.4 | Not looked into |
| Workbooks, opened | 9.6 to 10.0 MB against 5.1 to 5.9 for Rust and 10.8 to 12.4 for Go. On the Mac 10.1 against 5.4 | SG's reader is given a copy of the archive, and what it opens is a list of its own; how much of it that is was not measured |
| Documents of 2 MB in `upload` | 46.3 to 46.8 MB against 34.3 to 34.9 for Rust as it comes, 49.3 to 50.0 for Rust with `mimalloc` and 72.8 to 77.5 for Go. On the Mac 40.0 against 37.0 | Not looked into; Rust's own two builds lie as far apart |
| A log put into an archive, a list shuffled | The archive of 4 entries 104.2 to 104.6 MB against 98.3 to 98.9, 95 MB of it the log that all three hold; the list 42.0 to 42.3 against 39.6 to 39.9, 38 MB of it the numbers | Not looked into |

## Two megabytes more on Linux

On Linux the programs that compress, and the one that reads every entry of an archive, hold 2 to 6 MB more than Rust's, in MB: a log at level 6 4.6 to 5.0 against 2.0 to 2.4, 10,001 entries 7.9 to 8.3 against 4.5 to 5.3,
`backup` 7.8 to 8.0 and 8.7 to 9.0 against 2.3 to 2.7 and 2.6 to 3.0, `upload` 8.4 to 8.9 against 3.6 to 4.3. On the Mac these are 3.1 against 2.5, 4.8 against 4.7,
4.7 and 6.5 against 3.2 and 3.7, and 4.9 against 4.5. Rust with `zlib-rs` holds 6.5 to 7.4 in `backup`, and with `mimalloc` 15.3 to 16.0 in `upload`.

Most of it is one page. A compressor has a table of 196 KB, and SG's allocator, mimalloc, gives a block of more than 80 KB pages of its own. Where such a block begins a place of 2 MB past the first 4 MB of what mimalloc reserves, SG asks Linux for the place as one huge page
([4436](../design/decisions/2026-12-29.md#huge-pages-where-a-program-fills-them)). So the first such block holds a page of 2 MB, however little of it is used: with those pages turned off for the program, `compress` holds 2 MB less.

**It stays as it is**, since the pages pay elsewhere. With the first 8 MB in small pages in place of 4, these programs hold 1.9 to 3.5 MB less and take the same time, and a map of 50,000 to 100,000 entries takes 1.04 to 1.31 times as long to look things up in. Small pages up to
8 MB and large ones from the first large block on gave the maps 1.02 to 1.29. The table cut into three of 64 KB held as much as before, and short records took 1.19 to 1.22 times as long on x86-64. All of it was measured on 26 December 2026 on servers of GitHub.

## What was mended

Between two runs of the first inputs on 26 December 2026, for every program and not for a case, each with its numbers in [the decisions of that day](../design/decisions/2026-12-26.md): checksums in wide registers (4387), the end of a hash in one call (4388),
a few bytes read at a time (4389), the end of an archive and the names in it (4390), lines of the log (4363), DEFLATE opened (4391, 4368, 4369), SHA-512 on x86-64 (4365), draws (4366), SHA-256 on Arm (4367) and
a compressor of SG's own (4393). Before them 9 of the 36 cases were on the line in time with the first input on each of the two servers of x86-64, 12 on those of Arm and 13 on the Mac. What is open is in [Slower than C](slower-than-c.md#bytes-against-go-and-rust).

**Three things to know of these inputs.** The second input of `zip open` is not the one that was planned: that one was run by mistake before an archive was made quicker to open, and [another took its place](../trials/std/bytes.md#changed-since).
SHA-384 of pieces of 1,000 bytes and the chain of 64 bytes were timed on 26 December while [4365](../design/decisions/2026-12-26.md#sha-512-in-wide-registers) and [4388](../design/decisions/2026-12-26.md#the-end-of-a-hash-in-one-call) were made,
over other bytes or fewer rounds than here, so those two second inputs were not unseen. And `checksum lines` and `hash hmac` read their file as text in SG, which checks that it is UTF-8, and as bytes in Go and Rust: it is how each language reads a line, and it was left so.

**Bytes are closed** with these cases past the line, on 27 December 2026
([choice 4395](../design/decisions/2026-12-27.md#bytes-are-closed)): no more is mended for this page alone, and every case is run again, with both
inputs, when the last module has been through.

## Running it again

```sh
python3 trials/measure.py std/compression std/zip std/hash std/checksum std/streams std/random std/log std/backup std/upload
```

That takes 35 minutes on the Mac, and with `--closing`, for the second inputs, 37 minutes. Silesia, 211 MB, is fetched the first time it is needed.
