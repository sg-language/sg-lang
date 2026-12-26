# Text and data against Go and Rust

What stands between a program and everybody else: JSON, regular expressions, Unicode, hex and Base64, addresses, ids, amounts of money and
moments. These are the 54 ordinary operations and the two programs of [`trials/std`](../trials/std/README.md), in SG, Go and Rust, and `json-serde`
and `regex-redux` of [a public benchmark](../trials/public/README.md), whose Go and Rust are not ours. Those pages say of each case why it is there,
what it calls in each language and whom that favours; [How it is measured](method.md) has the rules, and
[every number of these runs](data-numbers.md) has a page of its own.

| On the line, first input / second, of 58 | Time | Processor | Memory |
|---|---:|---:|---:|
| x86-64 1 | 51 / 44 | 50 / 41 | 20 / 15 |
| x86-64 2 | 54 / 44 | 53 / 42 | 20 / 13 |
| Arm 1 | 48 / 45 | 47 / 43 | 16 / 12 |
| Arm 2 | 49 / 45 | 47 / 42 | 16 / 12 |
| Mac, M3 Max | 47 / 43 | 46 / 44 | 32 / 30 |

A case is on [the line](method.md#the-rival-and-the-yardstick) where SG is within 5% of the best build of Go or Rust, or better; each cell says it for the first input
and for the second. **The first input is the one SG was mended by**, so it says what that work came to, and the second, which nothing was mended for, how much of it
holds for an input SG had not been held to. Most cases past the line in memory are programs of 2 to 4 MB that hold 0.2 to 1 MB more; the others are [below](#where-sg-is-past-the-line).

Beside one of the two languages alone, the first input / the second. The mean is the geometric one of SG's time over that of the best build, over all the cases;
it hides what the tables show:

| In time | On the line beside Go, of 57 | Mean | On the line beside Rust, of 58 | Mean |
|---|---:|---:|---:|---:|
| x86-64 1 | 56 / 56 | 0.28 / 0.32 | 52 / 45 | 0.61 / 0.71 |
| x86-64 2 | 56 / 56 | 0.28 / 0.31 | 55 / 45 | 0.59 / 0.69 |
| Arm 1 | 57 / 57 | 0.26 / 0.28 | 48 / 45 | 0.65 / 0.71 |
| Arm 2 | 57 / 57 | 0.25 / 0.28 | 49 / 45 | 0.65 / 0.71 |
| Mac, M3 Max | 54 / 55 | 0.29 / 0.31 | 49 / 44 | 0.69 / 0.75 |

**Taken** on 25 December 2026, SG at `fce025f5`. The first inputs were taken on the servers two changes before, at `8af7c79c`, and those of `decimal` again after them: what lies between is a quicker sum of two `decimal`s
([4383](../design/decisions/2026-12-25.md#the-long-way-of-a-sum)), which `import` and `requests` have in them too and were not taken again for. The first four columns are servers GitHub runs its jobs on, of 4 processors and 16 GB each, virtual and shared with
others: Ubuntu 24.04, glibc 2.39, GCC 13.3.0; Linux counts first ([4126](../design/decisions/2026-12-24.md#measured-on-linux)). The Mac is an Apple M3 Max with 48 GB, macOS 27.2.1, on mains power, an editor and other programs open: Apple clang 21.0.0. Go is 1.27.4 and Rust
1.99.1 on all. One round to warm up and ten that count, the builds in an order drawn anew for each round; the median is taken. Every build was held to the same output before anything was timed. The ten runs of SG lay further apart than 10% of their
median in 5 and 12 of the 58 cases on x86-64 with the first input and in 10 and 16 with the second, in 3 to 5 on Arm, and in 2 and 3 on the Mac. Windows is not measured yet.

A run on the servers was made in parts, and each part got a server of its own, so **a column is not one machine**, and the first input and the second of a trial are mostly from different ones. The processor of each part, the first input / the second:

| Part | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 |
|---|---|---|---|---|
| `json`, `json` into types, `json-serde`, `regex-redux` | Xeon 6975P / Xeon Platinum 8573C | EPYC 9V45 / EPYC 7763 | Neoverse N2 for both | Neoverse N2 for both |
| `regex`, `requests` | EPYC 9V74 / Xeon 6975P | EPYC 9V45 for both | Neoverse N2 for both | Neoverse N2 for both |
| `unicode` | Xeon 6975P / Xeon Platinum 8573C | EPYC 9V45 / EPYC 9V74 | Neoverse V3 for both | Neoverse N2 for both |
| `encoding`, `url` | Xeon 6975P / EPYC 9V45 | Xeon Platinum 8573C / EPYC 9V74 | Neoverse V3 / Neoverse N2 | Neoverse N2 for both |
| `uuid`, `time` | EPYC 9V45 / EPYC 9V74 | Xeon 6975P / EPYC 9V74 | Neoverse V3 / Neoverse N2 | Neoverse N2 for both |
| `decimal` | Xeon 6975P / EPYC 9V45 | Xeon Platinum 8573C / EPYC 9V74 | Neoverse N2 for both | Neoverse V3 / Neoverse N2 |
| `date`, `import` | Xeon 6975P / EPYC 9V74 | EPYC 9V74 for both | Neoverse N2 for both | Neoverse N2 / Neoverse V3 |

Each cell of the tables is SG divided by the best build of Go or Rust, in **time · time of the processor · memory**: below 1 SG is
better, in bold it is past the line. The best is looked for in each measure by itself, so a row can hold SG to three
different builds.

## The first input

### json

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| records, read and summed | 0.41 · 0.34 · 1.03 | 0.29 · 0.22 · 1.03 | 0.38 · 0.36 · 1.03 | 0.37 · 0.35 · 1.03 | 0.55 · 0.55 · 1.02 |
| records, read and written back | 0.39 · 0.37 · 1.03 | 0.31 · 0.26 · 1.03 | 0.40 · 0.40 · 1.03 | 0.39 · 0.39 · 1.03 | 0.65 · 0.65 · 1.02 |
| a document a line, each read and summed | 0.69 · 0.69 · **1.19** | 0.66 · 0.66 · **1.18** | 0.66 · 0.66 · **1.32** | 0.67 · 0.67 · **1.32** | 0.60 · 0.59 · 0.92 |
| coordinates, read and summed | 0.48 · 0.48 · **1.38** | 0.35 · 0.31 · **1.38** | 0.46 · 0.46 · **1.38** | 0.44 · 0.44 · **1.38** | 0.68 · 0.68 · **1.35** |
| members of 10 looked up by name | 0.81 · 0.81 · 0.99 | 0.78 · 0.77 · 0.94 | 0.84 · 0.83 · 0.98 | 0.84 · 0.84 · 0.99 | 0.85 · 0.85 · 0.89 |

### json, into types

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 100 MB of records, read | 0.75 · 0.75 · 0.85 | 0.63 · 0.63 · 0.85 | 0.84 · 0.84 · 0.85 | 0.82 · 0.82 · 0.85 | 0.83 · 0.83 · **1.20** |
| 10 MB of records, written ten times | **1.11** · **1.10** · 0.98 | 0.96 · 0.96 · 0.98 | **1.10** · **1.10** · 0.98 | **1.10** · **1.10** · 0.98 | 1.03 · 1.03 · 0.68 |
| 100 MB, a record a line, each read | 0.85 · 0.85 · **1.43** | 0.81 · 0.81 · **1.43** | **1.13** · **1.13** · **1.61** | **1.13** · **1.13** · **1.66** | 0.77 · 0.77 · 0.97 |
| 100 MB, six fields of a record a line | **1.22** · **1.22** · **1.39** | 1.05 · 1.05 · **1.37** | **1.28** · **1.28** · **1.62** | **1.28** · **1.28** · **1.66** | 0.98 · 0.98 · 0.95 |
| a stream of 100 MB of records | 0.71 · 0.71 · **1.43** | 0.75 · 0.75 · **1.42** | 0.77 · 0.77 · **1.65** | 0.77 · 0.77 · **1.66** | 0.62 · 0.62 · **1.12** |
| orders of 300 bytes read and answered | 0.96 · 0.96 · **1.35** | 0.89 · 0.89 · **1.38** | **1.15** · **1.15** · **1.55** | **1.15** · **1.15** · **1.57** | 0.76 · 0.76 · **1.07** |

### regex

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| addresses found in 100 MB | 0.67 · 0.67 · 0.89 | 0.68 · 0.68 · 0.89 | 0.67 · 0.67 · 0.89 | 0.68 · 0.68 · 0.89 | 1.05 · 1.05 · 1.00 |
| one of three words found in 100 MB | 0.71 · 0.71 · 0.96 | 0.65 · 0.65 · 0.96 | 0.75 · 0.75 · 0.96 | 0.77 · 0.77 · 0.96 | 1.02 · 1.02 · 1.01 |
| the words of 100 MB in many writings | 0.87 · 0.87 · 0.62 | 0.82 · 0.82 · 0.62 | **1.16** · **1.16** · 0.62 | **1.17** · **1.17** · 0.62 | **1.20** · **1.20** · **1.22** |
| the fields of 921,952 lines | 0.65 · 0.65 · 0.78 | 0.60 · 0.60 · 0.79 | 0.66 · 0.66 · 0.86 | 0.66 · 0.66 · 0.86 | 0.68 · 0.68 · 0.87 |
| 921,952 lines with the numbers taken away | 0.64 · 0.64 · 0.82 | 0.63 · 0.63 · 0.83 | 0.77 · 0.76 · 0.95 | 0.76 · 0.76 · 0.95 | 0.70 · 0.70 · 0.91 |
| 921,952 lines cut at their spaces | 0.75 · 0.75 · 0.83 | 0.69 · 0.69 · 0.83 | 0.88 · 0.88 · 0.93 | 0.88 · 0.88 · 0.92 | **1.15** · **1.15** · 0.95 |
| 20,000,000 texts held to a pattern | **1.13** · **1.13** · 1.04 | **1.28** · **1.29** · 0.99 | 1.04 · 1.04 · 0.95 | 1.04 · 1.04 · 0.95 | **1.41** · **1.41** · 1.00 |
| 80,000 patterns compiled | 0.42 · 0.34 · 0.60 | 0.45 · 0.35 · 0.60 | 0.38 · 0.32 · 0.65 | 0.39 · 0.33 · 0.65 | 0.43 · 0.35 · 0.45 |
| a hostile text of 10,000,000 letters | 0.61 · 0.61 · **1.82** | 0.56 · 0.56 · **1.81** | 0.59 · 0.59 · **1.88** | 0.59 · 0.58 · **1.88** | **1.61** · **1.72** · **1.87** |

### unicode

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 100 MB, the category of each character | 0.73 · 0.73 · **1.14** | 0.77 · 0.77 · **1.11** | 0.72 · 0.72 · **1.29** | 0.73 · 0.73 · **1.26** | 0.73 · 0.73 · **1.15** |
| 121 MB in NFD, each line into NFC | 0.76 · 0.76 · **1.18** | 0.77 · 0.75 · **1.18** | 0.82 · 0.74 · **1.39** | 0.82 · 0.79 · **1.31** | 0.72 · 0.71 · **1.32** |
| 100 MB in NFC, each line into NFD | 0.83 · 0.83 · **1.17** | 0.90 · 0.83 · **1.17** | 0.88 · 0.86 · **1.34** | 0.92 · 0.95 · **1.39** | 0.86 · 0.85 · **1.33** |
| 950,206 lines, each checked to be NFC | 0.55 · 0.55 · **1.14** | 0.56 · 0.56 · **1.10** | 0.57 · 0.57 · **1.21** | 0.61 · 0.61 · **1.18** | 0.57 · 0.56 · **1.16** |
| 100 MB, the capitals, small letters, numbers and spaces | 0.52 · 0.52 · **1.12** | 0.56 · 0.56 · **1.12** | 0.51 · 0.51 · **1.25** | 0.47 · 0.47 · **1.24** | 0.52 · 0.52 · **1.15** |
| 100 MB of bytes looked at 40 times, whether they are UTF-8 | 0.10 · 0.10 · 1.01 | 0.07 · 0.07 · 1.01 | 0.14 · 0.14 · 1.01 | 0.13 · 0.13 · 1.01 | 0.05 · 0.05 · 1.00 |

### encoding

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 100 MB, written in Base64 | 1.00 · **1.29** · **1.12** | 1.02 · **1.22** · **1.16** | 1.05 · **1.28** · **1.31** | 1.05 · **1.27** · **1.23** | 1.00 · 0.99 · **1.14** |
| 133 MB of Base64, read back | 1.00 · **1.12** · **1.13** | 1.00 · **1.07** · **1.19** | **1.07** · **1.26** · **1.22** | 1.04 · **1.17** · **1.27** | 1.04 · 1.04 · **1.20** |
| 10,000,000 values of 32 bytes, in hex and back | 0.86 · 0.86 · **1.15** | 0.93 · 0.93 · **1.16** | 0.80 · 0.80 · **1.26** | 0.68 · 0.68 · **1.36** | 0.59 · 0.59 · **1.16** |
| 10,000,000 tokens, in Base64 for URLs and back | 1.01 · 1.01 · **1.19** | 1.01 · 1.01 · **1.17** | 0.97 · 0.97 · **1.35** | 1.01 · 1.01 · **1.36** | 1.00 · 0.99 · **1.16** |
| 5,000,000 values of a form, percent-encoded and back | 0.61 · 0.61 · **1.14** | 0.61 · 0.61 · **1.16** | 0.63 · 0.63 · **1.33** | 0.61 · 0.59 · **1.29** | 0.70 · 0.68 · 1.05 |

### url

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 1,000,000 addresses read | 0.33 · 0.33 · **1.08** | 0.33 · 0.33 · **1.08** | 0.44 · 0.44 · **1.14** | 0.40 · 0.40 · **1.16** | 0.35 · 0.34 · 1.01 |
| 5,000,000 links put on a page | 0.55 · 0.55 · 1.05 | 0.56 · 0.56 · 1.03 | 0.93 · 0.93 · **1.16** | 0.76 · 0.76 · **1.16** | 0.50 · 0.50 · 1.05 |
| 5,000,000 made from values | **1.12** · 1.03 · 0.98 | **1.13** · 1.03 · 1.00 | 0.93 · 0.86 · **1.09** | 0.96 · 0.90 · **1.11** | **1.26** · **1.19** · 1.04 |

### uuid

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 10,000,000 of version 4 | **6.80** · **6.81** · **1.15** | **4.99** · **5.00** · **1.15** | **5.49** · **5.50** · **1.36** | **4.78** · **4.79** · **1.27** | **19.65** · **20.06** · **1.13** |
| 10,000,000 of version 7 | 1.04 · 1.04 · **1.12** | 0.86 · 0.86 · **1.16** | 0.91 · 0.91 · **1.36** | 0.91 · 0.91 · **1.36** | **1.14** · **1.14** · **1.12** |
| 50,000,000 written | **2.46** · **2.46** · **1.17** | **1.59** · **1.59** · **1.16** | 0.58 · 0.58 · **1.26** | 0.84 · 0.84 · **1.34** | **1.24** · **1.25** · **1.15** |
| 50,000,000 read | 0.76 · 0.76 · **1.16** | 0.86 · 0.86 · **1.15** | 0.49 · 0.49 · **1.33** | 0.69 · 0.69 · **1.28** | 0.43 · 0.42 · **1.14** |
| 5,000,000 in order | 0.93 · 0.93 · 1.03 | 0.91 · 0.91 · 1.03 | 0.86 · 0.86 · 1.03 | 0.89 · 0.89 · 1.03 | 0.96 · 0.96 · 1.00 |

### decimal

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 10,000,000 amounts read and added | 0.92 · 0.92 · **1.10** | 0.89 · 0.89 · **1.11** | **1.19** · **1.19** · **1.23** | **1.18** · **1.18** · **1.28** | 0.97 · 0.97 · **1.12** |
| 100,000,000 additions | 0.17 · 0.17 · **1.09** | 0.19 · 0.18 · **1.16** | 0.33 · 0.33 · **1.36** | 0.37 · 0.37 · **1.30** | 0.28 · 0.27 · **1.15** |
| 20,000,000 lines of an invoice | 0.36 · 0.36 · **1.12** | 0.37 · 0.37 · **1.14** | 0.53 · 0.53 · **1.36** | 0.55 · 0.55 · **1.26** | 0.47 · 0.46 · **1.15** |
| 10,000,000 divisions | 0.58 · 0.58 · **1.08** | 0.58 · 0.58 · **1.16** | 0.66 · 0.66 · **1.36** | 0.63 · 0.63 · **1.36** | 0.59 · 0.59 · **1.15** |
| 20,000,000 written | 0.22 · 0.22 · **1.13** | 0.23 · 0.23 · **1.15** | 0.31 · 0.31 · **1.36** | 0.26 · 0.26 · **1.36** | 0.29 · 0.29 · **1.15** |

### time

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 10,000,000 moments, written in ISO 8601 | 0.96 · 0.95 · **1.09** | 1.02 · 1.01 · **1.11** | 0.94 · 0.94 · **1.34** | 0.83 · 0.83 · **1.35** | **1.13** · **1.13** · 0.48 |
| 3,407,285 moments in RFC 3339, read | 0.84 · 0.84 · 1.05 | 0.76 · 0.76 · 1.05 | 0.95 · 0.95 · **1.19** | 0.95 · 0.95 · **1.27** | 0.73 · 0.73 · 0.43 |
| 1,000,000 moments, in the time zone | 0.78 · 0.78 · 1.05 | 0.67 · 0.67 · 1.05 | 0.62 · 0.62 · **1.25** | 0.55 · 0.55 · **1.24** | **4.02** · **4.09** · 0.49 |
| the clock, read 10,000,000 times | 1.02 · 1.02 · **1.10** | 1.01 · 1.01 · **1.11** | 1.01 · 1.01 · **1.34** | 1.02 · 1.02 · **1.28** | 0.76 · 0.75 · 0.48 |
| 5,000,000 dates of HTTP, written and read | 0.80 · 0.80 · **1.14** | 0.97 · 0.97 · **1.15** | 0.79 · 0.78 · **1.20** | 0.90 · 0.90 · **1.17** | 0.81 · 0.81 · 0.42 |

### date

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 50,000,000 days read | 0.17 · 0.17 · **1.17** | 0.21 · 0.21 · **1.14** | 0.15 · 0.15 · **1.29** | 0.15 · 0.15 · **1.31** | 0.15 · 0.15 · 0.49 |
| 50,000,000 days written | 0.27 · 0.27 · **1.14** | 0.29 · 0.29 · **1.13** | 0.50 · 0.50 · **1.34** | 0.50 · 0.50 · **1.34** | 0.77 · 0.77 · 0.48 |
| 50,000,000 steps of days | 0.46 · 0.46 · **1.14** | 0.51 · 0.51 · **1.11** | 0.52 · 0.52 · **1.29** | 0.52 · 0.52 · **1.34** | 0.61 · 0.61 · 0.48 |
| 50,000,000 steps of months | **1.10** · **1.10** · **1.14** | 1.05 · 1.05 · **1.11** | **1.13** · **1.13** · **1.33** | **1.12** · **1.12** · **1.33** | **1.77** · **1.77** · 0.47 |
| 50,000,000 times of day read and moved on | 0.24 · 0.24 · **1.11** | 0.30 · 0.30 · **1.09** | 0.24 · 0.24 · **1.31** | 0.24 · 0.24 · **1.31** | 0.17 · 0.17 · 0.48 |

### The program `import`

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 1 GB of orders read, checked and summed | 0.71 · 0.71 · **1.35** | 0.67 · 0.67 · **1.38** | 0.93 · 0.93 · **1.52** | 0.93 · 0.93 · **1.52** | 0.65 · 0.65 · 0.46 |

### The program `requests`

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 150,000 orders of 300 bytes answered | 0.70 · 0.70 · 0.83 | 0.71 · 0.71 · 0.83 | 0.85 · 0.85 · 0.89 | 0.85 · 0.85 · 0.88 | 0.71 · 0.71 · 0.44 |

### `json-serde`, public

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| canada 15 | 0.95 · 0.95 · **1.13** | 0.97 · 0.97 · **1.13** | **1.10** · **1.10** · **1.13** | **1.10** · **1.10** · **1.13** | 1.04 · 1.04 · **1.56** |

### `regex-redux`, public

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| dna-2500000 | 0.71 · 0.88 · **1.39** | 0.67 · 0.91 · **1.39** | 0.67 · 0.82 · **1.40** | 0.66 · 0.81 · **1.40** | 0.97 · **1.13** · **1.47** |

## The second input

### json

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| long texts with escapes, read and summed | 0.68 · 0.68 · 0.97 | 0.58 · 0.58 · 0.97 | 0.64 · 0.64 · 0.97 | 0.62 · 0.62 · 0.97 | 0.89 · 0.89 · 0.95 |
| long texts with escapes, read and written back | 0.75 · 0.75 · 0.97 | 0.67 · 0.67 · 0.98 | 0.71 · 0.71 · 0.97 | 0.70 · 0.70 · 0.97 | 0.97 · 0.97 · 0.95 |
| three members a line, each read and summed | **1.21** · **1.21** · **1.12** | **1.15** · **1.15** · **1.19** | **1.06** · **1.06** · **1.23** | **1.06** · **1.06** · **1.23** | 0.79 · 0.79 · **1.09** |
| short numbers, read and summed | 0.65 · 0.65 · **1.10** | 0.51 · 0.51 · **1.10** | 0.60 · 0.60 · **1.10** | 0.60 · 0.60 · **1.10** | 0.76 · 0.75 · **1.07** |
| members of 1,000 looked up by name | 0.79 · 0.73 · **1.12** | 0.83 · 0.76 · **1.07** | 0.84 · 0.81 · **1.13** | 0.85 · 0.81 · **1.10** | 0.88 · 0.82 · 1.00 |

### json, into types

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 100 MB of records in an order of their own, read | 0.95 · 0.95 · 0.87 | 0.89 · 0.89 · 0.87 | **1.07** · **1.07** · 0.87 | **1.06** · **1.06** · 0.87 | **1.08** · **1.08** · 1.02 |
| 10 MB of long texts with escapes, written ten times | **1.26** · **1.26** · **1.22** | **1.24** · **1.24** · **1.22** | **1.22** · **1.23** · **1.22** | **1.23** · **1.23** · **1.22** | **1.18** · **1.19** · 0.64 |
| 100 MB in an order of their own, a record a line, each read | 1.05 · 1.05 · **1.44** | **1.12** · **1.12** · **1.50** | **1.35** · **1.35** · **1.64** | **1.35** · **1.35** · **1.63** | 0.99 · 0.99 · 0.99 |
| 100 MB, six fields at the end of 20 KB a line | **1.35** · **1.35** · **1.42** | **1.45** · **1.45** · **1.51** | **1.18** · **1.18** · **1.66** | **1.18** · **1.18** · **1.63** | 1.00 · 1.00 · 1.02 |
| a stream of 100 MB, a megabyte a record | 1.03 · 1.03 · **1.97** | 0.82 · 0.82 · **2.03** | 1.03 · 1.03 · **2.14** | 1.03 · 1.03 · **2.11** | 0.96 · 0.96 · **1.83** |
| orders of 20 KB read and answered | 0.67 · 0.67 · **2.70** | 0.64 · 0.64 · **2.83** | 0.80 · 0.80 · **2.97** | 0.81 · 0.81 · **2.97** | 0.79 · 0.78 · 1.05 |

### regex

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| dates found in 100 MB of an access log | 0.79 · 0.79 · 0.93 | 0.67 · 0.67 · 0.93 | 0.76 · 0.76 · 0.93 | 0.76 · 0.76 · 0.93 | **1.09** · **1.10** · 1.05 |
| a word that is not in 100 MB | 0.79 · 0.77 · 1.01 | 0.38 · 0.37 · 1.00 | 0.49 · 0.49 · 1.00 | 0.48 · 0.48 · 1.00 | **1.10** · **1.11** · 1.00 |
| three words in any case in 100 MB | **1.36** · **1.36** · 0.85 | **1.26** · **1.27** · 0.85 | **1.78** · **1.78** · 0.86 | **1.76** · **1.76** · 0.86 | **1.82** · **1.82** · **1.07** |
| the ten fields of the lines of an access log | 0.56 · 0.56 · 0.76 | 0.53 · 0.53 · 0.75 | 0.62 · 0.62 · 0.86 | 0.62 · 0.62 · 0.86 | 0.59 · 0.59 · 0.87 |
| lines with nothing to replace | 0.74 · 0.74 · 0.82 | 0.84 · 0.84 · 0.82 | 0.87 · 0.87 · 0.95 | 0.87 · 0.88 · 0.95 | 0.79 · 0.79 · 0.96 |
| lines cut at their few commas | 0.60 · 0.60 · 0.82 | 0.58 · 0.58 · 0.84 | 0.61 · 0.61 · 0.94 | 0.62 · 0.62 · 0.95 | 0.71 · 0.70 · 0.95 |
| 8,000,000 texts that fail at their last letter | **1.60** · **1.60** · 1.04 | **1.58** · **1.58** · **1.06** | **1.11** · **1.11** · 0.95 | **1.11** · **1.11** · 0.95 | **1.75** · **1.76** · 1.01 |
| a pattern of 200 words compiled 10,000 times | 0.85 · 0.72 · 1.02 | 0.87 · 0.73 · 1.03 | 0.63 · 0.55 · **1.11** | 0.63 · 0.55 · **1.11** | 0.61 · 0.52 · 0.52 |
| another hostile text of 10,000,000 letters | 0.63 · 0.63 · **1.80** | 0.51 · 0.50 · **1.80** | 0.59 · 0.59 · **1.85** | 0.60 · 0.59 · **1.85** | **1.61** · **1.72** · **1.81** |

### unicode

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 100 MB of Korean and Vietnamese, the category of each character | 0.71 · 0.71 · **1.16** | 0.76 · 0.76 · **1.20** | 0.67 · 0.67 · **1.29** | 0.68 · 0.68 · **1.29** | 0.68 · 0.68 · **1.15** |
| Korean and Vietnamese in NFD, each line into NFC | 0.91 · 0.90 · **1.19** | 0.88 · 0.88 · **1.23** | 0.81 · 0.79 · **1.39** | 0.85 · 0.85 · **1.33** | 0.82 · 0.82 · **1.32** |
| 100 MB of Korean and Vietnamese in NFC, each line into NFD | 1.01 · 1.02 · **1.19** | 1.03 · 1.03 · **1.25** | 0.98 · 0.96 · **1.37** | 0.97 · **1.07** · **1.32** | 0.90 · 0.90 · **1.35** |
| lines of Korean and Vietnamese, each checked to be NFC | 0.54 · 0.54 · **1.12** | 0.55 · 0.55 · **1.18** | 0.57 · 0.56 · **1.14** | 0.60 · 0.60 · **1.16** | 0.56 · 0.56 · **1.16** |
| 100 MB of ASCII, the capitals, small letters, numbers and spaces | **1.20** · **1.20** · **1.14** | **1.36** · **1.36** · **1.22** | **1.17** · **1.17** · **1.29** | **1.21** · **1.21** · **1.26** | 0.89 · 0.89 · **1.16** |
| 100 MB in texts of 40 bytes, each looked at 20 times, whether it is UTF-8 | 0.15 · 0.15 · 1.01 | 0.17 · 0.17 · 1.01 | 0.20 · 0.20 · 1.01 | 0.23 · 0.23 · 1.01 | 0.13 · 0.13 · **1.26** |

### encoding

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| each 1 KB of 100 MB, written in a Base64 of its own | 1.02 · **1.17** · **1.19** | 0.96 · **1.08** · **1.20** | 1.05 · **1.21** · **1.41** | 1.05 · **1.21** · **1.35** | **1.06** · 1.00 · **1.18** |
| 97,657 lines of Base64, each read back | 1.02 · **1.13** · **1.16** | 1.02 · **1.11** · **1.16** | 1.03 · **1.12** · **1.35** | 1.03 · **1.12** · **1.31** | 1.01 · 1.01 · **1.19** |
| 200 values of 1 MB, in hex and back | 1.05 · 1.04 · **1.27** | 0.97 · 0.97 · **1.28** | 0.69 · 0.68 · **1.28** | 0.69 · 0.68 · **1.28** | 0.66 · 0.65 · 1.05 |
| 500,000 tokens of about 1 KB, in Base64 for URLs and back | **1.26** · **1.26** · **1.18** | 0.98 · 0.98 · **1.10** | **1.31** · **1.31** · **1.34** | **1.31** · **1.31** · **1.33** | 0.85 · 0.85 · **1.16** |
| 5,000,000 values past ASCII, percent-encoded and back | 0.61 · 0.56 · **1.16** | 0.61 · 0.57 · **1.14** | 0.61 · 0.58 · **1.33** | 0.60 · 0.57 · **1.33** | 0.83 · 0.79 · **1.09** |

### url

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 100,000 addresses of 1 to 2 KB read | 0.86 · 0.76 · **1.08** | 0.96 · 0.86 · **1.07** | 0.88 · 0.80 · **1.16** | 0.88 · 0.80 · **1.16** | 0.87 · 0.80 · **1.10** |
| 2,500,000 links put on a page deep in folders | 0.57 · 0.57 · **1.10** | 0.57 · 0.57 · **1.12** | 0.72 · 0.72 · **1.24** | 0.72 · 0.72 · **1.22** | 0.62 · 0.62 · **1.08** |
| 1,000,000 made from long values | 0.69 · 0.61 · 1.03 | 0.64 · 0.57 · 1.04 | 0.62 · 0.62 · **1.17** | 0.62 · 0.62 · **1.19** | 0.77 · 0.71 · 1.01 |

### uuid

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 2,500,000 of version 4 in lists of 1,000 | **4.33** · **4.34** · **1.14** | **4.24** · **4.26** · **1.11** | **4.36** · **4.37** · **1.26** | **4.37** · **4.38** · **1.32** | **16.56** · **17.44** · **1.14** |
| 10,000,000 of version 7 in lists of 1,000 | 0.88 · 0.88 · **1.11** | 0.88 · 0.88 · **1.11** | 0.93 · 0.93 · **1.40** | 0.93 · 0.93 · **1.42** | **1.16** · **1.16** · **1.13** |
| 20,000,000 written, 1,000 in one text | **2.00** · **2.00** · **1.08** | **1.98** · **1.98** · **1.18** | 0.70 · 0.70 · **1.31** | 0.71 · 0.71 · **1.28** | **1.08** · **1.08** · **1.13** |
| 10,000,000 read, half of them wrong in their last character | 0.61 · 0.61 · **1.18** | 0.61 · 0.61 · **1.17** | 0.29 · 0.29 · **1.25** | 0.29 · 0.29 · **1.33** | 0.16 · 0.15 · **1.13** |
| 10,000,000 ids of 1,000 owners in order | 0.82 · 0.82 · 1.01 | 0.81 · 0.81 · 1.01 | 0.78 · 0.78 · 1.01 | 0.76 · 0.76 · 1.01 | 0.90 · 0.90 · 1.00 |

### decimal

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 5,000,000 long amounts read and added | 0.69 · 0.69 · **1.09** | 0.64 · 0.64 · **1.09** | 0.77 · 0.77 · **1.20** | 0.77 · 0.77 · **1.23** | 0.68 · 0.68 · **1.12** |
| 100,000,000 additions of mixed numbers | 0.96 · 0.96 · **1.14** | 0.77 · 0.77 · **1.14** | **1.25** · **1.25** · **1.36** | **1.25** · **1.25** · **1.36** | 0.94 · 0.94 · **1.15** |
| 20,000,000 lines of an invoice in mixed numbers | 0.54 · 0.54 · **1.14** | 0.48 · 0.48 · **1.15** | 0.78 · 0.78 · **1.39** | 0.78 · 0.78 · **1.38** | 0.70 · 0.70 · **1.15** |
| 3,000,000 divisions of long numbers | 0.73 · 0.73 · **1.14** | 0.69 · 0.69 · **1.15** | 0.74 · 0.74 · **1.31** | 0.74 · 0.74 · **1.31** | 0.70 · 0.70 · **1.15** |
| 8,000,000 long numbers written | 0.47 · 0.47 · **1.15** | 0.38 · 0.38 · **1.15** | 0.48 · 0.48 · **1.36** | 0.48 · 0.48 · **1.31** | 0.39 · 0.39 · **1.15** |

### time

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 10,000,000 whole seconds, written in ISO 8601 | **1.06** · **1.06** · **1.11** | **1.06** · 1.05 · **1.11** | 0.95 · 0.95 · **1.34** | 0.95 · 0.95 · **1.34** | **1.23** · **1.23** · 0.48 |
| 100 MB of the moments of a log, read | 0.72 · 0.72 · **1.11** | 0.75 · 0.75 · **1.13** | 0.86 · 0.86 · **1.17** | 0.86 · 0.86 · **1.22** | 0.62 · 0.61 · 0.49 |
| 2,000,000 moments of ten years, in New York | 0.85 · 0.85 · 1.05 | 0.85 · 0.85 · **1.11** | 0.77 · 0.77 · **1.25** | 0.77 · 0.77 · **1.24** | **3.56** · **3.60** · 0.49 |
| the clock of the calendar, read 20,000,000 times | **1.08** · **1.08** · **1.11** | **1.08** · **1.08** · **1.14** | 1.01 · 1.01 · **1.29** | 1.01 · 1.01 · **1.34** | 0.94 · 0.94 · 0.48 |
| 7,000,000 dates others may send, one in four none | **1.13** · **1.13** · **1.15** | **1.11** · **1.11** · **1.14** | 0.92 · 0.92 · **1.18** | 0.92 · 0.92 · **1.19** | 0.83 · 0.83 · 0.42 |

### date

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 25,000,000 days of 2024 to 2028 read | 0.21 · 0.21 · **1.27** | 0.21 · 0.21 · **1.19** | 0.15 · 0.15 · **1.22** | 0.18 · 0.18 · **1.31** | 0.16 · 0.16 · 0.49 |
| 20,000,000 days of 2024 to 2028 written | 0.30 · 0.30 · **1.16** | 0.30 · 0.30 · **1.07** | 0.50 · 0.50 · **1.34** | 0.34 · 0.34 · **1.28** | 0.76 · 0.76 · 0.48 |
| 50,000,000 steps of days in 2024 to 2028 | 0.51 · 0.51 · **1.20** | 0.51 · 0.51 · **1.13** | 0.52 · 0.52 · **1.33** | 0.51 · 0.51 · **1.33** | 0.61 · 0.60 · 0.47 |
| 20,000,000 steps of months in 2024 to 2028 | **1.06** · **1.06** · **1.17** | **1.07** · **1.07** · **1.12** | **1.12** · **1.12** · **1.33** | **1.21** · **1.21** · **1.34** | **1.74** · **1.75** · 0.47 |
| 50,000,000 times of day in whole seconds read and moved on | 0.29 · 0.29 · **1.20** | 0.29 · 0.29 · **1.13** | 0.22 · 0.22 · **1.23** | 0.20 · 0.20 · **1.23** | 0.12 · 0.12 · 0.48 |

### The program `import`

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 1 GB of orders with long notes, three in ten wrong | 0.81 · 0.81 · **1.35** | 0.83 · 0.83 · **1.30** | 0.97 · 0.97 · **1.46** | 0.99 · 0.99 · **1.47** | 0.80 · 0.80 · 0.42 |

### The program `requests`

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| 7,000 orders of 20 KB, one in four refused | 0.73 · 0.73 · **1.57** | 0.73 · 0.73 · **1.55** | 0.93 · 0.93 · **1.70** | 0.94 · 0.94 · **1.70** | 0.90 · 0.90 · 0.58 |

### `json-serde`, public

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| sample 5000 | **1.23** · **1.22** · **1.31** | **1.44** · **1.44** · **1.35** | **1.22** · **1.21** · **1.30** | **1.22** · **1.22** · **1.34** | **1.21** · **1.23** · **1.20** |

### `regex-redux`, public

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 | Mac, M3 Max |
|---|---:|---:|---:|---:|---:|
| dna-250000 | 0.96 · **1.22** · **1.55** | 0.94 · **1.24** · **1.55** | 0.71 · 0.84 · **1.62** | 0.73 · 0.84 · **1.62** | 0.95 · 1.05 · **1.27** |

Every second input was run at its size for the first time when these numbers were taken, after the last change to SG. Five of them are not the ones planned, which had been run by mistake while SG was mended:
those of `uuid` read and put in order, of `url` made from values, and of `decimal` added and of an invoice; [each is named](../trials/std/README.md#changed-since), with the day and with what took its place.
Nothing was mended after them.

## Where SG is past the line

In time, or in the time of the processor where that is said. "Not looked into" means just that; a second input is not a reason to mend anything for this page.

| Case | What is seen | Why | What is done about it |
|---|---|---|---|
| Ids of version 4 | 4.8 to 6.8 times Rust with `fast-rng` on the servers with the first input, 4.2 to 4.4 with the second, 20 and 17 on the Mac | SG asks the system for the random bytes of each id, `fast-rng` a generator in the program | Kept on purpose, [below](#ids-of-random-bits) |
| Ids written as text | On x86-64 2.46 and 1.59 times Rust tuned with the first input, 2.00 and 1.98 with the second, 1.15 to 1.22 times Rust as it is built by default: 6 to 15 ns an id. 1.24 and 1.08 on the Mac. Ahead on the Neoverses, 0.58 to 0.84 | Not found. On an EPYC 7763 a flag of GCC that keeps it from reading two fields as one took a quarter off it, and nothing off the mean of 31 cases ([Tried and left](../design/decisions/2026-12-25.md#an-address-checked-as-it-is-made)) | Open: the source could read the two fields apart |
| Three words in any case, past ASCII | 1.26 to 1.36 times Rust on x86-64, 1.76 and 1.78 on the Neoverses, 1.82 on the Mac, with the second input. Three words of ASCII as they are written, the first input, 0.65 to 0.77, and 1.02 on the Mac | A search that knows the few ways a match can start goes past many places at once ([4348](../design/decisions/2026-12-25.md#a-few-ways-to-start)). It has none for a letter past ASCII in any case, nor for `s` and `k`, which have a third form there, and where one of the ways starts so, all of the text goes through the DFA | Open: ways to start for such letters |
| Short texts held to a pattern | 1.13 and 1.28 on the EPYCs, 1.04 on the Neoverses, 1.41 on the Mac; with the second input, texts that fail at their last letter, 1.58 and 1.60, 1.11, and 1.75: 2 to 10 ns a text with the first, 7 to 23 with the second | Not looked into | Open |
| Words of many writings, `\p{L}+` | 1.16 and 1.17 on the Neoverses and 1.20 on the Mac; 0.82 and 0.87 on x86-64 | The loop in which a DFA that stays where it is reads on. Without it this case is a tenth quicker on a Neoverse N2, and short texts, `split` and the search for an address are 3 to 12% slower | Kept |
| `split`, `find` and `hostile` on the Mac | `split` 1.15 with the first input; two searches 1.09 and 1.10 with the second, 8 ms and 1 ms for 100 MB; `hostile` 1.61 with both, 15 ms for 9. All ahead on the servers | SG gives each piece of `split` as a text of its own, where Rust lends it from the line. How much of it that is was not measured, and the others were not looked into | Open |
| JSON into types, on the Neoverses | A record a line 1.13, 1.35 with the members in an order of their own; six fields of a record 1.28 and 1.18; a request 1.15 with 300 bytes, 0.80 with 20 KB. On x86-64 a record a line is 0.81 and 0.85, and 1.05 and 1.12 in an order of their own, and six fields are 1.05 and 1.22, and 1.35 and 1.45 from 20 KB. All within 3% or ahead on the Mac, but 1.08 for 100 MB in an order of their own, which is 1.06 and 1.07 on the Neoverses | A profile of the six fields has no single place: 18% in the step from token to token, 16% in going over texts, 8% in what is set up for each document, 6% in numbers. The name of the next member is found at once only where members come in the order the type has them ([4345](../design/decisions/2026-12-25.md#the-name-a-type-expects-next)) | What was tried last gained nothing ([Tried and left out](../design/decisions/2026-12-25.md#numbers-written-with-one-multiplication)) |
| JSON written | Records 1.11 on the Xeon, 1.10 on the Neoverses, 0.96 on the EPYC, 1.03 on the Mac; long texts with escapes 1.22 to 1.26 on the servers and 1.18 on the Mac | Not looked into for the escapes | Open |
| Small documents of JSON into a tree | Three members a line, 45 bytes: 1.15 and 1.21 on x86-64, 1.06 on the Neoverses, 0.79 on the Mac. With 340 bytes a line, the first input, 0.60 to 0.69 | What one call costs; where in it was not looked into | Open |
| `json-serde` | 1.10 on the Neoverses, 0.95 to 1.04 on the others; with the second input, runs of 0.02 to 0.05 s, 1.21 to 1.44 everywhere | These are against a Rust program without the tree the published one makes; against that one SG takes 0.57 to 0.81 of the time with the first input and 0.64 to 0.92 with the second. On a Neoverse V3 a third of the first input is the MD5 of the output, 80 lines of the program, since `std` has none | Left |
| Characters of ASCII told apart | Capitals, small letters, numbers and spaces in an access log: 1.17 to 1.36 on the servers, 0.89 on the Mac. In text of many writings, the first input, 0.47 to 0.56 | Not looked into | Open |
| Base64 | Tokens of 1 KB 1.31 on the Neoverses, 1.26 on one EPYC and 0.98 on another, 0.85 on the Mac; those of 16 to 48 bytes, the first input, 0.97 to 1.01. A file read back 1.07 on the Neoverse V3, and 1.06 in pieces of 1 KB written on the Mac. A file written or read is on the line in time elsewhere, for 1.07 to 1.29 times the processor, 0.01 to 0.02 s for 100 MB | Many digits read are 1.17 times Rust's time by themselves ([4377](../design/decisions/2026-12-25.md#hex-and-base64-eight-digits-at-a-time)): six bytes go into a list with two stores, where Rust stores eight in a buffer it is given. Whether that is all of it was not looked into | Open: eight bytes stored and six counted |
| An address made from values | 1.12 and 1.13 times Go on x86-64 and 1.26 on the Mac, for 1.03 and 1.19 times its processor; 0.93 and 0.96 on the Neoverses, and 0.62 to 0.77 everywhere with long values | Go puts the text together and does not look whether it is an address; SG checks each piece as it writes it. Rust makes the address from its parts, and SG takes 0.49 to 0.59 of its time with the first input | Kept: the check is what `Url` is for |
| Steps of months | 1.05 to 1.13 on the servers, 1.06 to 1.21 with the second input, 1.77 and 1.74 on the Mac: 1 to 4 ns a step | A `Date` of SG is a count of days, so a step of months finds the year and the month and counts back. `chrono` keeps the year and pays in steps of days, where SG takes 0.46 to 0.61 of its time ([4370](../design/decisions/2026-12-25.md#the-calendar-with-fewer-divisions)) | Kept |
| `decimal` on the Neoverses | Amounts read and added 1.18 and 1.19, 0.89 and 0.92 on x86-64; numbers of mixed places and signs added 1.25, 0.77 and 0.96 on x86-64 | Two numbers of one sign and as many places have a short way to their sum, and the others go the long one. The reading was not looked into | Open |
| Time in the zone of the Mac | 4.0 times Go with the first input and 3.6 times `chrono` with the second; 0.55 to 0.85 on the servers | On macOS each moment asks the C library, which follows a zone that is set while a program runs, as on a laptop that travels ([4371](../design/decisions/2026-12-25.md#the-time-zone-read-once)). `chrono` and Go read the zone once, as SG does on Linux | Kept |
| The clock and dates, with the second input | Dates of HTTP of which one in four is none 1.11 and 1.13 on the EPYC 9V74, 0.83 to 0.92 on the others; the clock of the calendar 1.08 there, 0.94 to 1.01 on the others; whole seconds in ISO 8601 1.06 times Go there and 1.23 on the Mac, where the first input is 1.13 | Not looked into | Open |
| Ids of version 7 on the Mac | 1.14 and 1.16 times Rust with `fast-rng`; 0.86 to 1.04 on the servers | The random bytes, as for version 4 | [Below](#ids-of-random-bits) |
| The processor alone | `regex-redux` 1.13 on the Mac with the first input, 1.22 and 1.24 on x86-64 with the second, for 0.94 to 0.97 of the time; Korean and Vietnamese into NFD 1.07 on the Neoverse N2, for 0.97 | Nine of the patterns are only counted, where Rust's vector code compares with a table of the processor's own ([4348](../design/decisions/2026-12-25.md#a-few-ways-to-start)). How much of it that is was not measured, and NFD was not looked into | Left |

In memory, where it is more than a megabyte:

| Case | What is seen | Why |
|---|---|---|
| Orders of 20 KB, read and answered | `json` 10.3 to 10.7 MB on the servers against 3.5 to 3.9, and the program `requests` 7.7 to 8.1 against 4.5 to 5.2; on the Mac 5.1 against 4.9 and 5.2 against 9.0 | Not looked into |
| A stream of records of a megabyte | 7.0 to 7.4 MB against 3.3 to 3.8, on the Mac 6.3 against 3.4. With small records, in a stream or a line at a time, 2.9 to 3.4 against 1.8 to 2.4 | Not looked into. It does not grow with the file |
| A document of numbers in a tree | 528 MB against 383 for Go with `json/v2`, and 1042 for Rust; with short numbers 743, 676 and 1284 | Not looked into |
| Objects of 1,000 members | 150 MB against 133 to 140 on the servers, as much as Go on the Mac | Not looked into |
| `regex-redux`, `hostile` | 107 MB against 77, and 17 against 11 with the second input; a text of 10 MB held to a pattern 22 to 23 against 12 to 13 | Not looked into |
| `json-serde` | 59 MB against 52 on the servers and 86 against 55 on the Mac; 12 to 14 against 10 to 12 with the second input | Not looked into |
| Long texts written as JSON; 1 MB in hex | 36 to 37 MB against 30; 6.8 to 7.1 against 5.3 to 5.6. On the line on the Mac | Not looked into |
| The program `import` | 4.8 to 5.2 MB against 3.2 to 4.0 for a file of 1 GB, on the Mac 3.3 against 7 to 8 | Not looked into |
| On the Mac alone | Words of many writings 516 MB against 424, where the servers have 260 against 422; 100 MB of records read into a list 327 against 273, there 264 against 312; short texts looked at for UTF-8 149 against 119; three words in any case 150 against 141 | Not looked into |

## Ids of random bits

`Uuid.newV4()` takes its bytes from the generator of the system, and so does `SecureRandom`. On Linux that is the kernel's, which sees a `fork` and a machine that goes on from a copy of its memory, and seeds
it anew. SG asks it without a call into the kernel ([4346](../design/decisions/2026-12-25.md#random-bytes-without-a-call-into-the-kernel)), and on every machine here it is ahead of Go, at 0.64 to 0.86 of
its time, and of Rust's `uuid` as it comes, which asks the system too, at 0.08 to 0.28 on the servers and 0.84 to 0.86 on the Mac.

Rust's feature `fast-rng` keeps a generator in each thread of the program, seeded by the system now and then. What that would bring SG was measured in C on 25 December 2026, on six servers of GitHub; nanoseconds for the 16 bytes of one id:

| | EPYC 9V45 | EPYC 7763 | Xeon 6973P | Neoverse N2, three of them |
|---|---:|---:|---:|---:|
| From the system, for each id, as SG does | 52 | 50 | 35 | 70 |
| From the system, 1 KB at a time | 38 | 37 | 28 | 50 to 51 |
| A generator in the program, ChaCha12 | 8 | 12 | 9 | 16 to 17 |
| The same with ChaCha20 and its key wiped as it goes | 15 | 21 | 18 | 27 to 28 |

So a program that makes a million ids would gain 0.02 to 0.05 s. It would pay with some 300 bytes for each thread, and with this: a virtual machine started twice from one snapshot would make the same ids in both, and the program
could not see it. **It stays as it is** ([4386](../design/decisions/2026-12-26.md#text-and-data-are-closed)).

On the Mac the system itself is slow at this size: `arc4random_buf` takes 165 ns for 16 bytes and 29 ns for 8, measured in C on the same M3 Max. That is most of the 178 ns an id takes there, and why version 7, which asks for 8, takes 52.
Asked twice for 8 it would take 59 ns, from the same generator; that is open.

## What was mended

Before these runs, for every program and not for a case, each with its numbers in the decisions of [25 December](../design/decisions/2026-12-25.md): hex digits and ids (4341), the digits of a `double` (4343, 4380), members of an object
found by name (4344) and of a type (4345), random bytes (4346), the groups of a match (4347) and the search for a few ways to start (4348), `decimal` (4349, 4383), the calendar (4370), the time zone (4371), addresses made
from a template (4372), hex and Base64 (4375 to 4377), lists sorted where they are (4378), lists of numbers compared (4381) and UTF-8 checked once a document (4382). Before them, 26 to 30 of the 58 cases were on the line in time with the first input on four such servers. What is
open is in [Slower than C](slower-than-c.md#text-and-data-against-go-and-rust).

**Text and data are closed** with these cases past the line, on 26 December 2026
([choice 4385](../design/decisions/2026-12-26.md#text-and-data-are-closed)): no more is mended for this page alone, and every case is run again, with both
inputs, when the last module has been through.

## Running it again

```sh
python3 trials/measure.py std/json std/json_typed std/regex std/unicode std/encoding std/url std/uuid std/decimal std/time std/date std/import std/requests public/json-serde public/regex-redux
```

That takes an hour on the Mac, and with `--closing`, for the second inputs, three quarters of one.
