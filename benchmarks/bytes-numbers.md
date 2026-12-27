# Bytes against Go and Rust: every number

The runs [the page of bytes](bytes.md) sums up, which says when, on what and how they were taken, and where SG is past the line and why.

Each cell is **seconds · seconds of the processor · MB at most**, medians of ten rounds. Under Go and Rust stands the build that was quickest, with what it was built with in brackets where that is more than the library or the crate as it comes:
`klauspost`, `zap` and `fast` for Go, `zlib-rs`, `simd-adler32`, `thread-rng`, `appender` and `fast` for Rust; [the page of the trials](../trials/std/bytes.md) says what each is. Each of Rust's is the quicker of
`cargo build --release` and the same tuned. The last three columns are SG divided by the best build of Go or Rust in that measure, whichever it is: below 1 SG is better, in bold it is past the line. How often a case is
repeated differs between the two inputs, so their seconds are not to be compared.

## x86-64 1, the first input


### compression, on EPYC 9V74

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB of a log, compressed | 0.826 · 0.760 · 5.0 | 0.623 · 0.579 · 3.3 (klauspost) | 1.812 · 1.738 · 2.4 (zlib-rs) | **1.33** | **1.31** | **2.12** |
| 100 MB of a log, compressed at level 1 | 0.429 · 0.389 · 4.9 | 0.346 · 0.310 · 3.2 (klauspost) | 0.362 · 0.237 · 2.5 (zlib-rs) | **1.24** | **1.64** | **2.02** |
| 100 MB of a log, opened | 0.095 · 0.095 · 3.2 | 0.104 · 0.105 · 2.5 (klauspost) | 0.085 · 0.085 · 2.4 (zlib-rs) | **1.13** | **1.13** | **1.40** |
| 99,640 records, each compressed and opened | 1.014 · 1.014 · 4.8 | 0.995 · 0.998 · 2.8 (klauspost) | 1.414 · 1.413 · 2.5 (zlib-rs) | 1.02 | 1.02 | **1.96** |
| 100 MB that do not compress, compressed | 0.447 · 0.097 · 3.0 | 0.370 · 0.064 · 3.6 (klauspost) | 2.123 · 1.770 · 2.3 (zlib-rs) | **1.21** | **1.51** | **1.31** |

### zip, on Xeon Platinum 8573C

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB in 10,001 entries, written | 0.928 · 0.856 · 105.2 | 0.823 · 0.766 · 104.1 (klauspost) | 1.146 · 1.112 · 100.9 | **1.13** | **1.12** | 1.04 |
| 10,001 entries, read | 0.182 · 0.182 · 8.3 | 0.226 · 0.268 · 9.4 (klauspost) | 0.269 · 0.269 · 5.4 | 0.80 | 0.68 | **1.59** |
| 100,000 entries, listed | 0.032 · 0.031 · 20.5 | 0.040 · 0.055 · 29.2 (klauspost) | 0.280 · 0.279 · 23.3 | 0.79 | 0.57 | 0.88 |
| 17,000 documents of 20 entries, each opened for one | 0.452 · 0.451 · 3.0 | 0.565 · 0.651 · 8.4 (klauspost) | 0.461 · 0.461 · 3.6 | 0.98 | 0.98 | 0.88 |
| 100 MB of a log, copied out | 0.467 · 0.140 · 3.4 | 0.497 · 0.164 · 2.6 (klauspost) | 0.517 · 0.187 · 3.7 | 0.94 | 0.86 | **1.31** |

### hash, on EPYC 7763

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB of a log, SHA-256 | 0.075 · 0.074 · 2.4 | 0.074 · 0.075 · 2.4 | 0.072 · 0.072 · 2.1 | 1.03 | 1.03 | **1.18** |
| 100 MB of a log, SHA-512 | 0.157 · 0.157 · 2.4 | 0.159 · 0.160 · 2.5 | 0.184 · 0.184 · 2.1 | 0.99 | 0.98 | **1.18** |
| 10,000,000 hashes, chained | 0.613 · 0.613 · 2.3 | 0.876 · 0.880 · 2.4 | 0.550 · 0.550 · 1.8 | **1.12** | **1.12** | **1.24** |
| 921,952 lines, each signed | 0.196 · 0.196 · 2.4 | 0.257 · 0.259 · 2.5 | 0.208 · 0.208 · 2.1 | 0.94 | 0.94 | **1.18** |

### checksum, on EPYC 7763

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB of a log, CRC-32 | 0.016 · 0.016 · 2.0 | 0.019 · 0.020 · 1.9 | 0.013 · 0.013 · 1.9 (simd-adler32) | **1.22** | **1.20** | 1.04 |
| 100 MB of a log, Adler-32 | 0.015 · 0.015 · 2.0 | 0.043 · 0.044 · 2.1 | 0.012 · 0.011 · 2.0 (simd-adler32) | **1.27** | **1.27** | 1.03 |
| 921,952 lines, each a CRC-32 | 0.066 · 0.066 · 2.4 | 0.063 · 0.064 · 1.9 | 0.056 · 0.056 · 1.9 (simd-adler32) | **1.19** | **1.19** | **1.23** |

### streams, on Xeon Platinum 8573C

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB, copied 64 KB at a time | 0.379 · 0.041 · 2.4 | 0.384 · 0.045 · 2.3 | 0.379 · 0.040 · 2.9 | 1.00 | 1.05 | **1.06** |
| 100 MB, copied 16 bytes at a time | 0.427 · 0.087 · 2.5 | 0.443 · 0.106 · 2.1 | 0.429 · 0.087 · 2.9 | 1.00 | 0.99 | **1.18** |
| 100 MB, through a reader that wraps one | 0.508 · 0.169 · 2.5 | 0.505 · 0.165 · 2.2 | 0.497 · 0.155 · 2.7 | 1.02 | **1.09** | **1.14** |
| 100 MB of memory, 64 bytes at a time | 0.063 · 0.062 · 98.4 | 0.083 · 0.085 · 97.6 | 0.071 · 0.071 · 97.8 | 0.88 | 0.88 | 1.01 |
| 100 MB of memory, awaited 4 KB at a time | 0.088 · 0.088 · 98.4 | 0.081 · 0.082 · 97.6 | 0.070 · 0.070 · 98.2 | **1.26** | **1.25** | 1.01 |

### random, on Xeon Platinum 8573C

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100,000,000 numbers of 64 bits | 0.187 · 0.187 · 2.2 | 0.233 · 0.234 · 2.2 | 0.180 · 0.180 · 2.1 (thread-rng) | 1.04 | 1.04 | **1.13** |
| 100,000,000 numbers up to 1,000 | 0.130 · 0.129 · 2.2 | 0.313 · 0.314 · 2.2 | 0.125 · 0.125 · 2.1 (thread-rng) | 1.04 | 1.04 | **1.13** |
| 100 MB of bytes, 64 KB at a time | 0.018 · 0.018 · 2.1 | 0.067 · 0.068 · 2.2 | 0.015 · 0.015 · 2.1 (thread-rng) | **1.17** | **1.17** | **1.07** |
| 100,000,000 numbers from 0 to 1 | 0.129 · 0.129 · 2.2 | 0.248 · 0.248 · 2.2 | 0.122 · 0.122 · 2.0 | **1.06** | **1.06** | **1.09** |
| 10,000,000 numbers, shuffled | 0.062 · 0.062 · 42.3 | 0.132 · 0.133 · 40.6 | 0.079 · 0.079 · 39.9 | 0.78 | 0.78 | **1.06** |
| 1,000,000 tokens of 32 bytes | 0.353 · 0.353 · 2.2 | 0.390 · 0.404 · 7.8 | 0.070 · 0.070 · 2.2 (thread-rng) | **5.03** | **5.04** | **1.13** |
| 1,000,000 codes of six digits | 0.026 · 0.026 · 2.0 | 0.091 · 0.097 · 7.7 | 0.004 · 0.004 · 2.1 (thread-rng) | **7.18** | **7.29** | 1.00 |

### log, on Xeon 6975P

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 1,000,000 lines | 0.244 · 0.464 · 3.1 | 0.602 · 0.623 · 12.4 (zap) | 0.539 · 0.539 · 2.3 | 0.45 | 0.86 | **1.39** |
| 100,000,000 lines that are off | 0.104 · 0.104 · 2.9 | 1.092 · 1.095 · 2.7 | 0.081 · 0.081 · 6.3 (appender) | **1.29** | **1.29** | **1.26** |
| 1,000,000 lines from four tasks | 0.236 · 0.430 · 3.2 | 0.536 · 1.465 · 12.8 (zap) | 0.316 · 1.117 · 8.3 (appender) | 0.75 | 0.38 | **1.27** |
| 500,000 lines of JSON with ten fields | 0.425 · 0.572 · 3.2 | 0.476 · 0.513 · 12.4 (zap) | 0.889 · 1.773 · 6.5 (appender) | 0.89 | **1.12** | **1.36** |
| 500,000 lines of JSON of a logger with ten fields | 0.361 · 0.520 · 3.3 | 0.311 · 0.311 · 12.1 (zap) | 1.416 · 1.415 · 2.4 | **1.16** | **1.67** | **1.37** |

### The program `backup`, on EPYC 9V45

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 1 GB of orders in 15 parts of 64 MB | 10.096 · 10.095 · 8.0 | 8.833 · 8.862 · 8.2 (fast) | 12.929 · 12.928 · 7.2 (fast) | **1.14** | **1.14** | **2.96** |

### The program `upload`, on EPYC 9V45

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 5,000 documents of 50 KB received and answered | 0.557 · 0.595 · 8.9 | 0.583 · 0.673 · 13.6 (fast) | 0.532 · 0.532 · 4.3 | 1.05 | **1.12** | **2.08** |

## x86-64 2, the first input


### compression, on Xeon 6973P

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB of a log, compressed | 0.732 · 0.665 · 5.0 | 0.558 · 0.500 · 3.3 (klauspost) | 1.552 · 1.458 · 2.4 (zlib-rs) | **1.31** | **1.33** | **2.07** |
| 100 MB of a log, compressed at level 1 | 0.382 · 0.347 · 4.9 | 0.364 · 0.284 · 3.2 (klauspost) | 0.340 · 0.218 · 2.3 (zlib-rs) | **1.12** | **1.60** | **2.11** |
| 100 MB of a log, opened | 0.094 · 0.093 · 3.2 | 0.100 · 0.101 · 2.5 (klauspost) | 0.082 · 0.082 · 2.4 (zlib-rs) | **1.15** | **1.14** | **1.38** |
| 99,640 records, each compressed and opened | 0.955 · 0.955 · 4.8 | 0.891 · 0.893 · 2.9 (klauspost) | 1.453 · 1.453 · 2.5 (zlib-rs) | **1.07** | **1.07** | **1.94** |
| 100 MB that do not compress, compressed | 0.433 · 0.075 · 3.1 | 0.348 · 0.065 · 3.5 | 1.976 · 1.618 · 2.4 (zlib-rs) | **1.25** | **1.18** | **1.30** |

### zip, on Xeon Platinum 8573C

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB in 10,001 entries, written | 1.037 · 0.987 · 105.3 | 0.914 · 0.891 · 104.1 (klauspost) | 1.355 · 1.296 · 101.0 | **1.13** | **1.11** | 1.04 |
| 10,001 entries, read | 0.211 · 0.211 · 8.3 | 0.266 · 0.316 · 9.4 (klauspost) | 0.314 · 0.314 · 5.4 | 0.79 | 0.67 | **1.58** |
| 100,000 entries, listed | 0.036 · 0.036 · 20.6 | 0.047 · 0.065 · 29.4 (klauspost) | 0.327 · 0.327 · 23.3 | 0.77 | 0.55 | 0.88 |
| 17,000 documents of 20 entries, each opened for one | 0.528 · 0.528 · 2.9 | 0.668 · 0.765 · 8.4 (klauspost) | 0.540 · 0.540 · 3.6 | 0.98 | 0.98 | 0.85 |
| 100 MB of a log, copied out | 0.546 · 0.163 · 3.4 | 0.559 · 0.193 · 2.6 (klauspost) | 0.584 · 0.218 · 3.7 | 0.98 | 0.85 | **1.34** |

### hash, on Xeon 6975P

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB of a log, SHA-256 | 0.066 · 0.066 · 2.4 | 0.064 · 0.065 · 2.3 | 0.064 · 0.064 · 2.2 | 1.04 | 1.04 | **1.09** |
| 100 MB of a log, SHA-512 | 0.135 · 0.135 · 2.4 | 0.149 · 0.149 · 2.3 | 0.148 · 0.148 · 2.2 | 0.91 | 0.91 | **1.08** |
| 10,000,000 hashes, chained | 0.522 · 0.522 · 2.3 | 0.705 · 0.706 · 2.3 | 0.477 · 0.477 · 2.1 | **1.09** | **1.09** | **1.16** |
| 921,952 lines, each signed | 0.169 · 0.169 · 2.4 | 0.203 · 0.204 · 2.3 | 0.187 · 0.187 · 2.2 | 0.90 | 0.90 | **1.08** |

### checksum, on Xeon 6975P

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB of a log, CRC-32 | 0.011 · 0.011 · 2.1 | 0.011 · 0.012 · 1.9 | 0.010 · 0.010 · 2.1 | **1.18** | **1.17** | **1.09** |
| 100 MB of a log, Adler-32 | 0.014 · 0.014 · 2.1 | 0.039 · 0.040 · 2.1 | 0.012 · 0.011 · 2.1 (simd-adler32) | **1.18** | **1.18** | 1.02 |
| 921,952 lines, each a CRC-32 | 0.051 · 0.051 · 2.4 | 0.044 · 0.045 · 1.9 | 0.043 · 0.043 · 2.0 | **1.19** | **1.19** | **1.22** |

### streams, on Xeon 6975P

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB, copied 64 KB at a time | 0.441 · 0.049 · 2.4 | 0.442 · 0.050 · 2.2 | 0.442 · 0.045 · 2.7 | 1.00 | **1.09** | **1.10** |
| 100 MB, copied 16 bytes at a time | 0.441 · 0.089 · 2.5 | 0.444 · 0.102 · 2.1 | 0.442 · 0.081 · 2.8 | 1.00 | **1.10** | **1.19** |
| 100 MB, through a reader that wraps one | 0.442 · 0.166 · 2.5 | 0.444 · 0.163 · 2.1 | 0.441 · 0.150 · 2.7 | 1.00 | **1.10** | **1.19** |
| 100 MB of memory, 64 bytes at a time | 0.079 · 0.078 · 98.4 | 0.095 · 0.096 · 97.6 | 0.116 · 0.116 · 97.8 | 0.83 | 0.81 | 1.01 |
| 100 MB of memory, awaited 4 KB at a time | 0.059 · 0.059 · 98.4 | 0.069 · 0.070 · 97.7 | 0.062 · 0.062 · 98.0 | 0.96 | 0.95 | 1.01 |

### random, on Xeon 6975P

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100,000,000 numbers of 64 bits | 0.169 · 0.169 · 2.2 | 0.224 · 0.225 · 2.2 | 0.164 · 0.164 · 2.0 | 1.03 | 1.03 | **1.10** |
| 100,000,000 numbers up to 1,000 | 0.119 · 0.119 · 2.2 | 0.289 · 0.290 · 2.2 | 0.111 · 0.111 · 2.1 (thread-rng) | **1.07** | **1.07** | **1.08** |
| 100 MB of bytes, 64 KB at a time | 0.015 · 0.015 · 2.1 | 0.059 · 0.060 · 2.3 | 0.014 · 0.014 · 2.1 (thread-rng) | **1.08** | **1.08** | 1.05 |
| 100,000,000 numbers from 0 to 1 | 0.118 · 0.118 · 2.2 | 0.232 · 0.233 · 2.1 | 0.121 · 0.121 · 2.1 | 0.98 | 0.97 | **1.11** |
| 10,000,000 numbers, shuffled | 0.063 · 0.063 · 42.3 | 0.120 · 0.121 · 40.6 | 0.073 · 0.073 · 39.9 (thread-rng) | 0.86 | 0.86 | **1.06** |
| 1,000,000 tokens of 32 bytes | 0.323 · 0.323 · 2.2 | 0.357 · 0.368 · 7.5 | 0.065 · 0.065 · 2.1 (thread-rng) | **4.97** | **4.98** | **1.13** |
| 1,000,000 codes of six digits | 0.024 · 0.024 · 2.0 | 0.080 · 0.085 · 7.7 | 0.003 · 0.003 · 2.0 (thread-rng) | **7.21** | **7.24** | 1.00 |

### log, on EPYC 9V74

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 1,000,000 lines | 0.283 · 0.511 · 3.1 | 0.874 · 0.897 · 12.2 (zap) | 0.538 · 1.072 · 6.3 (appender) | 0.53 | 0.57 | **1.46** |
| 100,000,000 lines that are off | 0.194 · 0.194 · 2.9 | 1.492 · 1.497 · 2.7 | 0.145 · 0.145 · 2.1 | **1.33** | **1.33** | **1.35** |
| 1,000,000 lines from four tasks | 0.321 · 0.568 · 3.6 | 0.574 · 1.943 · 12.7 (zap) | 0.314 · 1.121 · 7.6 (appender) | 1.02 | 0.51 | **1.50** |
| 500,000 lines of JSON with ten fields | 0.604 · 0.821 · 3.2 | 0.672 · 0.702 · 12.3 (zap) | 1.096 · 2.188 · 6.4 (appender) | 0.90 | **1.17** | **1.47** |
| 500,000 lines of JSON of a logger with ten fields | 0.512 · 0.746 · 3.3 | 0.402 · 0.395 · 12.1 (zap) | 1.945 · 3.885 · 6.2 (appender) | **1.27** | **1.89** | **1.43** |

### The program `backup`, on EPYC 7763

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 1 GB of orders in 15 parts of 64 MB | 11.670 · 11.670 · 8.0 | 10.603 · 10.636 · 8.0 (fast) | 14.859 · 14.858 · 7.0 (fast) | **1.10** | **1.10** | **3.03** |

### The program `upload`, on EPYC 7763

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 5,000 documents of 50 KB received and answered | 0.751 · 0.801 · 8.8 | 0.726 · 0.855 · 13.5 (fast) | 0.682 · 0.682 · 4.1 | **1.10** | **1.17** | **2.14** |

## Arm 1, the first input


### compression, on Neoverse V3

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB of a log, compressed | 0.671 · 0.628 · 4.7 | 0.506 · 0.474 · 3.2 (klauspost) | 1.409 · 1.366 · 2.1 (zlib-rs) | **1.33** | **1.33** | **2.37** |
| 100 MB of a log, compressed at level 1 | 0.385 · 0.322 · 4.6 | 0.299 · 0.262 · 3.0 (klauspost) | 0.388 · 0.306 · 2.1 (zlib-rs) | **1.29** | **1.23** | **2.34** |
| 100 MB of a log, opened | 0.077 · 0.077 · 2.9 | 0.089 · 0.089 · 2.6 (klauspost) | 0.087 · 0.087 · 2.0 (zlib-rs) | 0.88 | 0.88 | **1.53** |
| 99,640 records, each compressed and opened | 0.854 · 0.854 · 4.5 | 0.784 · 0.785 · 2.8 (klauspost) | 1.139 · 1.139 · 2.2 (zlib-rs) | **1.09** | **1.09** | **2.13** |
| 100 MB that do not compress, compressed | 0.329 · 0.075 · 2.8 | 0.269 · 0.053 · 3.4 | 1.807 · 1.532 · 2.1 (zlib-rs) | **1.22** | **1.44** | **1.41** |

### zip, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB in 10,001 entries, written | 0.792 · 0.757 · 104.9 | 0.770 · 0.753 · 104.1 (klauspost) | 1.007 · 0.989 · 100.2 | 1.03 | 1.01 | 1.05 |
| 10,001 entries, read | 0.148 · 0.148 · 7.9 | 0.190 · 0.230 · 9.6 (klauspost) | 0.235 · 0.235 · 4.5 | 0.78 | 0.64 | **1.78** |
| 100,000 entries, listed | 0.025 · 0.025 · 20.1 | 0.047 · 0.060 · 29.0 | 0.401 · 0.401 · 22.5 | 0.54 | 0.42 | 0.90 |
| 17,000 documents of 20 entries, each opened for one | 0.474 · 0.474 · 2.5 | 0.599 · 0.677 · 8.5 (klauspost) | 0.522 · 0.522 · 2.7 | 0.91 | 0.91 | 0.93 |
| 100 MB of a log, copied out | 0.380 · 0.131 · 3.0 | 0.403 · 0.154 · 2.7 (klauspost) | 0.402 · 0.151 · 2.8 | 0.95 | 0.87 | **1.15** |

### hash, on Neoverse V3

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB of a log, SHA-256 | 0.064 · 0.064 · 2.1 | 0.062 · 0.062 · 2.2 | 0.067 · 0.067 · 1.7 | 1.03 | 1.03 | **1.23** |
| 100 MB of a log, SHA-512 | 0.103 · 0.103 · 2.1 | 0.096 · 0.097 · 2.3 | 0.097 · 0.097 · 1.7 | **1.07** | **1.07** | **1.27** |
| 10,000,000 hashes, chained | 0.490 · 0.489 · 2.0 | 0.649 · 0.649 · 2.1 | 0.445 · 0.445 · 1.6 | **1.10** | **1.10** | **1.25** |
| 921,952 lines, each signed | 0.164 · 0.164 · 2.1 | 0.202 · 0.203 · 2.3 | 0.156 · 0.156 · 1.8 | 1.05 | 1.05 | **1.22** |

### checksum, on Neoverse V3

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB of a log, CRC-32 | 0.015 · 0.015 · 1.9 | 0.015 · 0.015 · 2.0 | 0.014 · 0.014 · 1.7 (simd-adler32) | **1.09** | **1.09** | **1.16** |
| 100 MB of a log, Adler-32 | 0.015 · 0.015 · 1.8 | 0.043 · 0.043 · 2.0 | 0.014 · 0.014 · 1.6 (simd-adler32) | **1.06** | **1.07** | **1.15** |
| 921,952 lines, each a CRC-32 | 0.059 · 0.059 · 2.1 | 0.042 · 0.042 · 2.0 | 0.041 · 0.041 · 1.6 | **1.44** | **1.44** | **1.31** |

### streams, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB, copied 64 KB at a time | 0.311 · 0.045 · 2.2 | 0.314 · 0.049 · 2.1 | 0.311 · 0.044 · 2.1 | 1.00 | 1.03 | 1.04 |
| 100 MB, copied 16 bytes at a time | 0.371 · 0.105 · 2.3 | 0.371 · 0.106 · 2.1 | 0.347 · 0.081 · 2.0 | **1.07** | **1.29** | **1.12** |
| 100 MB, through a reader that wraps one | 0.415 · 0.150 · 2.3 | 0.427 · 0.162 · 2.1 | 0.417 · 0.152 · 2.0 | 1.00 | 0.99 | **1.12** |
| 100 MB of memory, 64 bytes at a time | 0.061 · 0.061 · 98.1 | 0.088 · 0.089 · 97.7 | 0.062 · 0.062 · 97.1 | 0.99 | 0.99 | 1.01 |
| 100 MB of memory, awaited 4 KB at a time | 0.056 · 0.056 · 98.1 | 0.088 · 0.089 · 97.7 | 0.058 · 0.059 · 97.4 | 0.96 | 0.95 | 1.01 |

### random, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100,000,000 numbers of 64 bits | 0.136 · 0.136 · 1.9 | 0.412 · 0.413 · 2.2 | 0.139 · 0.139 · 1.5 | 0.98 | 0.98 | **1.31** |
| 100,000,000 numbers up to 1,000 | 0.166 · 0.166 · 2.0 | 0.513 · 0.513 · 2.1 | 0.131 · 0.130 · 1.6 (thread-rng) | **1.27** | **1.27** | **1.34** |
| 100 MB of bytes, 64 KB at a time | 0.014 · 0.014 · 1.8 | 0.088 · 0.089 · 2.2 | 0.015 · 0.015 · 1.7 (thread-rng) | 0.88 | 0.88 | **1.14** |
| 100,000,000 numbers from 0 to 1 | 0.113 · 0.113 · 2.0 | 0.398 · 0.399 · 2.1 | 0.131 · 0.130 · 1.5 (thread-rng) | 0.86 | 0.86 | **1.33** |
| 10,000,000 numbers, shuffled | 0.168 · 0.168 · 42.0 | 0.627 · 0.629 · 40.6 | 0.298 · 0.298 · 39.8 | 0.56 | 0.56 | **1.06** |
| 1,000,000 tokens of 32 bytes | 0.227 · 0.227 · 2.0 | 0.412 · 0.426 · 7.9 | 0.091 · 0.091 · 1.5 (thread-rng) | **2.50** | **2.50** | **1.34** |
| 1,000,000 codes of six digits | 0.042 · 0.042 · 2.0 | 0.127 · 0.133 · 7.6 | 0.007 · 0.007 · 1.5 (thread-rng) | **6.11** | **6.17** | **1.33** |

### log, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 1,000,000 lines | 0.267 · 0.532 · 2.7 | 1.083 · 0.866 · 11.9 (zap) | 0.586 · 1.170 · 6.1 (appender) | 0.46 | 0.62 | **1.56** |
| 100,000,000 lines that are off | 0.141 · 0.141 · 2.6 | 1.175 · 1.176 · 2.7 | 0.113 · 0.113 · 5.7 (appender) | **1.25** | **1.25** | **1.49** |
| 1,000,000 lines from four tasks | 0.252 · 0.510 · 3.2 | 0.754 · 1.421 · 12.4 (zap) | 0.293 · 1.046 · 14.1 (appender) | 0.86 | 0.49 | **1.73** |
| 500,000 lines of JSON with ten fields | 0.442 · 0.643 · 2.8 | 1.068 · 0.681 · 11.8 (zap) | 0.857 · 1.710 · 5.8 (appender) | 0.52 | 0.94 | **1.53** |
| 500,000 lines of JSON of a logger with ten fields | 0.342 · 0.545 · 2.9 | 0.808 · 0.811 · 2.9 | 1.645 · 1.644 · 2.0 | 0.42 | **1.38** | **1.49** |

### The program `backup`, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 1 GB of orders in 15 parts of 64 MB | 9.442 · 9.442 · 7.8 | 8.592 · 8.607 · 7.4 (fast) | 12.402 · 12.402 · 6.5 (fast) | **1.10** | **1.10** | **3.30** |

### The program `upload`, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 5,000 documents of 50 KB received and answered | 0.595 · 0.619 · 8.5 | 0.644 · 0.725 · 12.8 (fast) | 0.572 · 0.572 · 3.6 | 1.04 | **1.08** | **2.37** |

## Arm 2, the first input


### compression, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB of a log, compressed | 0.803 · 0.760 · 4.6 | 0.654 · 0.618 · 3.2 (klauspost) | 1.534 · 1.490 · 2.1 (zlib-rs) | **1.23** | **1.23** | **2.35** |
| 100 MB of a log, compressed at level 1 | 0.439 · 0.378 · 4.6 | 0.349 · 0.296 · 2.9 (klauspost) | 0.378 · 0.319 · 2.1 (zlib-rs) | **1.26** | **1.28** | **2.33** |
| 100 MB of a log, opened | 0.088 · 0.087 · 2.9 | 0.094 · 0.094 · 2.5 (klauspost) | 0.095 · 0.095 · 2.0 (zlib-rs) | 0.93 | 0.93 | **1.51** |
| 99,640 records, each compressed and opened | 0.973 · 0.972 · 4.5 | 0.932 · 0.934 · 2.8 (klauspost) | 1.282 · 1.281 · 2.2 (zlib-rs) | 1.04 | 1.04 | **2.14** |
| 100 MB that do not compress, compressed | 0.348 · 0.099 · 2.8 | 0.325 · 0.083 · 3.5 (klauspost) | 2.045 · 1.756 · 2.1 (zlib-rs) | **1.07** | **1.20** | **1.42** |

### zip, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB in 10,001 entries, written | 0.801 · 0.760 · 104.9 | 0.783 · 0.764 · 104.3 (klauspost) | 1.023 · 1.002 · 100.2 | 1.02 | 1.00 | 1.05 |
| 10,001 entries, read | 0.149 · 0.149 · 7.9 | 0.190 · 0.230 · 9.5 (klauspost) | 0.236 · 0.235 · 4.5 | 0.78 | 0.65 | **1.77** |
| 100,000 entries, listed | 0.025 · 0.025 · 20.1 | 0.046 · 0.059 · 28.8 | 0.402 · 0.402 · 22.5 | 0.55 | 0.42 | 0.90 |
| 17,000 documents of 20 entries, each opened for one | 0.474 · 0.474 · 2.5 | 0.589 · 0.665 · 8.4 (klauspost) | 0.522 · 0.522 · 2.7 | 0.91 | 0.91 | 0.93 |
| 100 MB of a log, copied out | 0.364 · 0.131 · 3.1 | 0.393 · 0.155 · 2.6 (klauspost) | 0.407 · 0.153 · 2.8 | 0.92 | 0.86 | **1.18** |

### hash, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB of a log, SHA-256 | 0.065 · 0.065 · 2.1 | 0.064 · 0.064 · 2.2 | 0.069 · 0.069 · 1.8 | 1.02 | 1.01 | **1.22** |
| 100 MB of a log, SHA-512 | 0.096 · 0.096 · 2.1 | 0.092 · 0.093 · 2.3 | 0.092 · 0.092 · 1.8 | 1.05 | 1.04 | **1.22** |
| 10,000,000 hashes, chained | 0.468 · 0.468 · 2.0 | 0.792 · 0.794 · 2.1 | 0.410 · 0.410 · 1.6 | **1.14** | **1.14** | **1.30** |
| 921,952 lines, each signed | 0.167 · 0.167 · 2.1 | 0.222 · 0.223 · 2.2 | 0.167 · 0.167 · 1.7 | 1.00 | 1.00 | **1.27** |

### checksum, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB of a log, CRC-32 | 0.021 · 0.021 · 1.8 | 0.020 · 0.020 · 2.0 | 0.019 · 0.018 · 1.6 | **1.13** | **1.13** | **1.14** |
| 100 MB of a log, Adler-32 | 0.020 · 0.020 · 1.8 | 0.052 · 0.052 · 2.0 | 0.019 · 0.019 · 1.7 (simd-adler32) | 1.04 | 1.04 | **1.16** |
| 921,952 lines, each a CRC-32 | 0.066 · 0.066 · 2.1 | 0.048 · 0.048 · 2.0 | 0.053 · 0.053 · 1.6 (simd-adler32) | **1.39** | **1.37** | **1.32** |

### streams, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB, copied 64 KB at a time | 0.298 · 0.046 · 2.2 | 0.308 · 0.050 · 2.0 | 0.298 · 0.045 · 2.1 | 1.00 | 1.02 | **1.09** |
| 100 MB, copied 16 bytes at a time | 0.358 · 0.105 · 2.3 | 0.364 · 0.107 · 2.0 | 0.338 · 0.083 · 2.0 | **1.06** | **1.29** | **1.15** |
| 100 MB, through a reader that wraps one | 0.408 · 0.151 · 2.3 | 0.418 · 0.162 · 2.0 | 0.404 · 0.152 · 2.1 | 1.01 | 0.99 | **1.15** |
| 100 MB of memory, 64 bytes at a time | 0.060 · 0.060 · 98.1 | 0.089 · 0.090 · 97.6 | 0.061 · 0.061 · 97.1 | 0.98 | 0.98 | 1.01 |
| 100 MB of memory, awaited 4 KB at a time | 0.054 · 0.054 · 98.1 | 0.089 · 0.090 · 97.6 | 0.059 · 0.059 · 97.3 | 0.92 | 0.92 | 1.01 |

### random, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100,000,000 numbers of 64 bits | 0.136 · 0.136 · 2.0 | 0.411 · 0.413 · 2.2 | 0.139 · 0.139 · 1.5 (thread-rng) | 0.98 | 0.98 | **1.34** |
| 100,000,000 numbers up to 1,000 | 0.165 · 0.165 · 2.0 | 0.512 · 0.514 · 2.2 | 0.130 · 0.130 · 1.5 (thread-rng) | **1.27** | **1.27** | **1.40** |
| 100 MB of bytes, 64 KB at a time | 0.014 · 0.013 · 1.8 | 0.088 · 0.089 · 2.2 | 0.015 · 0.015 · 1.7 | 0.88 | 0.88 | **1.15** |
| 100,000,000 numbers from 0 to 1 | 0.112 · 0.112 · 2.0 | 0.398 · 0.399 · 2.1 | 0.130 · 0.130 · 1.5 | 0.86 | 0.86 | **1.34** |
| 10,000,000 numbers, shuffled | 0.124 · 0.124 · 42.0 | 0.507 · 0.509 · 40.6 | 0.221 · 0.221 · 39.8 | 0.56 | 0.56 | **1.06** |
| 1,000,000 tokens of 32 bytes | 0.227 · 0.227 · 2.0 | 0.418 · 0.432 · 7.8 | 0.091 · 0.091 · 1.5 (thread-rng) | **2.49** | **2.49** | **1.39** |
| 1,000,000 codes of six digits | 0.042 · 0.042 · 2.0 | 0.138 · 0.144 · 7.7 | 0.007 · 0.007 · 1.5 (thread-rng) | **6.11** | **6.19** | **1.34** |

### log, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 1,000,000 lines | 0.253 · 0.504 · 2.8 | 1.043 · 0.869 · 11.9 (zap) | 0.589 · 1.174 · 6.1 (appender) | 0.43 | 0.59 | **1.49** |
| 100,000,000 lines that are off | 0.141 · 0.141 · 2.6 | 1.176 · 1.178 · 2.6 | 0.113 · 0.113 · 5.7 (appender) | **1.25** | **1.25** | **1.49** |
| 1,000,000 lines from four tasks | 0.254 · 0.505 · 3.2 | 0.697 · 1.428 · 12.4 (zap) | 0.307 · 1.057 · 17.5 (appender) | 0.83 | 0.48 | **1.73** |
| 500,000 lines of JSON with ten fields | 0.446 · 0.646 · 2.8 | 0.974 · 0.684 · 11.8 (zap) | 0.870 · 1.737 · 5.8 (appender) | 0.51 | 0.95 | **1.53** |
| 500,000 lines of JSON of a logger with ten fields | 0.345 · 0.543 · 2.9 | 0.795 · 0.395 · 11.6 (zap) | 1.639 · 3.271 · 6.0 (appender) | 0.43 | **1.37** | **1.49** |

### The program `backup`, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 1 GB of orders in 15 parts of 64 MB | 9.417 · 9.418 · 7.8 | 8.560 · 8.576 · 7.6 (fast) | 12.375 · 12.375 · 6.5 (fast) | **1.10** | **1.10** | **3.31** |

### The program `upload`, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 5,000 documents of 50 KB received and answered | 0.590 · 0.613 · 8.4 | 0.632 · 0.709 · 12.8 (fast) | 0.567 · 0.566 · 3.6 | 1.04 | **1.08** | **2.36** |

## Mac, M3 Max, the first input


### compression, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB of a log, compressed | 0.488 · 0.485 · 3.1 | 0.412 · 0.409 · 5.8 (klauspost) | 0.942 · 0.940 · 2.5 (zlib-rs) | **1.19** | **1.19** | **1.24** |
| 100 MB of a log, compressed at level 1 | 0.255 · 0.252 · 3.0 | 0.240 · 0.237 · 5.6 (klauspost) | 0.253 · 0.250 · 2.6 (zlib-rs) | **1.07** | **1.06** | **1.26** |
| 100 MB of a log, opened | 0.067 · 0.065 · 3.2 | 0.090 · 0.089 · 4.8 (klauspost) | 0.081 · 0.079 · 2.2 (zlib-rs) | 0.83 | 0.82 | **1.46** |
| 99,640 records, each compressed and opened | 0.794 · 0.792 · 2.9 | 0.699 · 0.697 · 5.5 (klauspost) | 1.177 · 1.175 · 2.5 | **1.14** | **1.14** | **1.17** |
| 100 MB that do not compress, compressed | 0.046 · 0.042 · 3.1 | 0.044 · 0.041 · 6.1 (klauspost) | 1.171 · 1.164 · 2.5 (zlib-rs) | 1.05 | 1.02 | **1.27** |

### zip, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB in 10,001 entries, written | 0.483 · 0.477 · 103.2 | 0.492 · 0.486 · 107.2 (klauspost) | 0.741 · 0.736 · 101.7 | 0.98 | 0.98 | 1.01 |
| 10,001 entries, read | 0.113 · 0.109 · 4.8 | 0.151 · 0.171 · 12.8 (klauspost) | 0.179 · 0.175 · 4.7 | 0.75 | 0.64 | 1.02 |
| 100,000 entries, listed | 0.016 · 0.013 · 20.2 | 0.025 · 0.031 · 32.0 | 0.247 · 0.244 · 22.7 | 0.65 | 0.41 | 0.89 |
| 17,000 documents of 20 entries, each opened for one | 0.295 · 0.292 · 2.8 | 0.377 · 0.414 · 11.6 (klauspost) | 0.325 · 0.322 · 2.8 | 0.91 | 0.91 | 0.98 |
| 100 MB of a log, copied out | 0.081 · 0.075 · 3.2 | 0.111 · 0.105 · 5.1 (klauspost) | 0.105 · 0.099 · 2.7 | 0.77 | 0.76 | **1.22** |

### hash, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB of a log, SHA-256 | 0.041 · 0.039 · 2.2 | 0.042 · 0.041 · 4.7 | 0.045 · 0.044 · 2.1 | 0.97 | 0.97 | **1.13** |
| 100 MB of a log, SHA-512 | 0.064 · 0.063 · 2.2 | 0.067 · 0.065 · 4.7 | 0.064 · 0.063 · 2.1 | 1.00 | 1.00 | **1.13** |
| 10,000,000 hashes, chained | 0.279 · 0.277 · 2.2 | 0.440 · 0.438 · 4.7 | 0.284 · 0.282 · 1.9 | 0.98 | 0.98 | **1.15** |
| 921,952 lines, each signed | 0.148 · 0.147 · 2.3 | 0.135 · 0.133 · 4.8 | 0.102 · 0.101 · 2.0 | **1.45** | **1.45** | **1.12** |

### checksum, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB of a log, CRC-32 | 0.010 · 0.009 · 2.2 | 0.018 · 0.017 · 4.5 | 0.009 · 0.008 · 1.9 | **1.11** | **1.13** | **1.15** |
| 100 MB of a log, Adler-32 | 0.011 · 0.010 · 2.2 | 0.036 · 0.035 · 4.5 | 0.011 · 0.009 · 2.1 (simd-adler32) | 1.03 | 1.03 | **1.15** |
| 921,952 lines, each a CRC-32 | 0.043 · 0.042 · 2.3 | 0.039 · 0.038 · 4.5 | 0.034 · 0.033 · 2.0 (simd-adler32) | **1.26** | **1.27** | **1.16** |

### streams, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB, copied 64 KB at a time | 0.026 · 0.022 · 2.3 | 0.031 · 0.027 · 4.6 | 0.026 · 0.022 · 2.1 | 1.00 | 1.01 | **1.09** |
| 100 MB, copied 16 bytes at a time | 0.053 · 0.049 · 2.6 | 0.059 · 0.055 · 4.6 | 0.065 · 0.062 · 2.1 | 0.91 | 0.89 | **1.20** |
| 100 MB, through a reader that wraps one | 0.114 · 0.109 · 2.5 | 0.127 · 0.123 · 4.7 | 0.113 · 0.109 · 2.1 | 1.01 | 1.01 | **1.15** |
| 100 MB of memory, 64 bytes at a time | 0.027 · 0.025 · 97.6 | 0.046 · 0.045 · 100.7 | 0.022 · 0.020 · 97.4 | **1.19** | **1.21** | 1.00 |
| 100 MB of memory, awaited 4 KB at a time | 0.021 · 0.019 · 97.6 | 0.041 · 0.040 · 100.7 | 0.020 · 0.019 · 98.0 | **1.07** | 1.01 | 1.00 |

### random, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100,000,000 numbers of 64 bits | 0.100 · 0.099 · 2.1 | 0.408 · 0.407 · 4.7 | 0.100 · 0.098 · 2.0 (thread-rng) | 1.00 | 1.00 | **1.13** |
| 100,000,000 numbers up to 1,000 | 0.120 · 0.118 · 2.1 | 0.429 · 0.428 · 4.7 | 0.108 · 0.107 · 2.0 (thread-rng) | **1.10** | **1.10** | **1.13** |
| 100 MB of bytes, 64 KB at a time | 0.015 · 0.014 · 2.2 | 0.054 · 0.053 · 4.7 | 0.014 · 0.013 · 2.0 (thread-rng) | 1.04 | 1.04 | **1.13** |
| 100,000,000 numbers from 0 to 1 | 0.098 · 0.097 · 2.1 | 0.414 · 0.413 · 4.8 | 0.098 · 0.097 · 1.9 | 1.00 | 1.00 | **1.13** |
| 10,000,000 numbers, shuffled | 0.043 · 0.042 · 40.3 | 0.074 · 0.072 · 43.6 | 0.042 · 0.041 · 40.2 | 1.02 | 1.02 | 1.01 |
| 1,000,000 tokens of 32 bytes | 0.226 · 0.225 · 2.1 | 0.407 · 0.413 · 10.7 | 0.053 · 0.051 · 2.0 (thread-rng) | **4.28** | **4.38** | **1.14** |
| 1,000,000 codes of six digits | 0.034 · 0.033 · 2.1 | 0.096 · 0.097 · 10.2 | 0.006 · 0.005 · 1.9 (thread-rng) | **5.48** | **6.41** | **1.13** |

### log, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 1,000,000 lines | 0.088 · 0.161 · 2.6 | 0.439 · 0.435 · 16.8 (zap) | 0.260 · 0.506 · 6.7 (appender) | 0.34 | 0.37 | **1.22** |
| 100,000,000 lines that are off | 0.066 · 0.061 · 2.3 | 0.755 · 0.752 · 4.8 | 0.066 · 0.062 · 6.3 (appender) | 1.01 | 0.99 | **1.09** |
| 1,000,000 lines from four tasks | 0.114 · 0.195 · 3.1 | 0.211 · 0.697 · 19.1 (zap) | 0.135 · 0.638 · 6.7 (appender) | 0.84 | 0.31 | **1.43** |
| 500,000 lines of JSON with ten fields | 0.278 · 0.360 · 2.7 | 0.355 · 0.352 · 17.0 (zap) | 0.607 · 1.193 · 6.6 (appender) | 0.78 | 1.02 | **1.20** |
| 500,000 lines of JSON of a logger with ten fields | 0.213 · 0.319 · 2.8 | 0.219 · 0.202 · 17.0 (zap) | 1.010 · 1.992 · 6.7 (appender) | 0.97 | **1.58** | **1.20** |

### The program `backup`, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 1 GB of orders in 15 parts of 64 MB | 6.582 · 6.566 · 4.7 | 6.372 · 6.354 · 12.1 (fast) | 8.895 · 8.882 · 7.4 (fast) | 1.03 | 1.03 | **1.45** |

### The program `upload`, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 5,000 documents of 50 KB received and answered | 0.318 · 0.354 · 4.9 | 0.362 · 0.399 · 18.6 (fast) | 0.391 · 0.390 · 4.5 | 0.88 | 0.91 | **1.08** |

## x86-64 1, the second input


### compression, on Xeon 6975P

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| the 211 MB of Silesia, compressed | 1.935 · 1.932 · 5.2 | 1.618 · 1.620 · 3.7 (klauspost) | 2.675 · 2.673 · 2.4 (zlib-rs) | **1.20** | **1.19** | **2.13** |
| 100 MB of records in JSON, compressed at level 1 | 0.445 · 0.445 · 4.9 | 0.325 · 0.326 · 3.2 (klauspost) | 0.274 · 0.274 · 2.4 (zlib-rs) | **1.63** | **1.62** | **2.01** |
| the 211 MB of Silesia, opened | 0.342 · 0.342 · 3.2 | 0.357 · 0.359 · 2.6 (klauspost) | 0.318 · 0.318 · 2.5 (zlib-rs) | **1.07** | **1.07** | **1.35** |
| 6,153 answers of 16 KB, each compressed and opened | 0.902 · 0.902 · 4.9 | 0.797 · 0.800 · 2.9 (klauspost) | 0.968 · 0.968 · 2.6 (zlib-rs) | **1.13** | **1.13** | **1.92** |
| 100 MB of zeros, compressed | 0.129 · 0.129 · 4.8 | 0.082 · 0.083 · 2.9 (klauspost) | 0.036 · 0.036 · 2.5 (zlib-rs) | **3.60** | **3.61** | **1.96** |

### zip, on Xeon 6975P

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB in 4 entries, written | 0.553 · 0.551 · 104.5 | 0.490 · 0.491 · 99.1 (klauspost) | 0.860 · 0.858 · 99.1 | **1.13** | **1.12** | **1.06** |
| 1,000 entries of many sizes, half of them stored, read | 0.070 · 0.070 · 13.1 | 0.084 · 0.099 · 9.1 (klauspost) | 0.083 · 0.083 · 5.3 | 0.85 | 0.85 | **2.58** |
| 100,000 entries deep in folders, listed | 0.103 · 0.103 · 28.8 | 0.056 · 0.075 · 45.9 | 0.267 · 0.267 · 32.4 | **1.86** | **1.37** | 0.89 |
| 80 workbooks, each opened for a sheet of 6,000 rows | 0.218 · 0.218 · 9.9 | 0.222 · 0.235 · 10.9 (klauspost) | 0.231 · 0.230 · 6.1 | 0.98 | 0.94 | **1.68** |
| 100 MB stored, copied out | 0.441 · 0.049 · 2.7 | 0.442 · 0.051 · 2.6 (klauspost) | 0.443 · 0.045 · 3.3 | 1.00 | **1.09** | **1.13** |

### hash, on EPYC 9V74

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB given 1,000 bytes at a time, SHA-256 | 0.067 · 0.067 · 2.4 | 0.068 · 0.069 · 2.3 | 0.067 · 0.066 · 2.2 | 1.01 | 1.01 | **1.08** |
| 100 MB given 1,000 bytes at a time, SHA-384 | 0.143 · 0.143 · 2.4 | 0.142 · 0.143 · 2.4 | 0.164 · 0.164 · 2.2 | 1.00 | 1.00 | **1.08** |
| 10,000,000 nodes of a tree, each of two hashes | 0.842 · 0.842 · 2.3 | 1.179 · 1.183 · 2.2 | 0.929 · 0.929 · 2.2 | 0.91 | 0.91 | **1.16** |
| 24,312 bodies of 4 KB, each signed | 0.087 · 0.087 · 2.4 | 0.073 · 0.074 · 2.4 | 0.076 · 0.076 · 2.2 | **1.20** | **1.18** | **1.08** |

### checksum, on EPYC 9V74

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB given 1,000 bytes at a time, CRC-32 | 0.016 · 0.016 · 2.1 | 0.020 · 0.021 · 1.9 | 0.014 · 0.014 · 2.1 | **1.16** | **1.14** | **1.09** |
| 100 MB of the largest byte, Adler-32 | 0.011 · 0.011 · 2.1 | 0.037 · 0.038 · 2.1 | 0.009 · 0.009 · 2.1 (simd-adler32) | **1.23** | **1.22** | 1.00 |
| 10,000,000 keys of a cache, each a CRC-32 | 0.260 · 0.259 · 2.4 | 0.267 · 0.269 · 1.9 | 0.227 · 0.227 · 2.1 | **1.14** | **1.14** | **1.22** |

### streams, on EPYC 9V45

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB, copied 1 MB at a time | 0.368 · 0.039 · 3.3 | 0.370 · 0.039 · 3.1 | 0.369 · 0.038 · 3.4 | 1.00 | 1.03 | **1.07** |
| 100 MB, copied a byte at a time | 0.859 · 0.523 · 2.5 | 0.959 · 0.631 · 2.2 | 0.690 · 0.369 · 2.8 | **1.24** | **1.45** | **1.16** |
| 100 MB, through four readers in one another | 0.524 · 0.216 · 2.5 | 0.539 · 0.214 · 2.2 | 0.521 · 0.197 · 2.9 | 1.01 | **1.10** | **1.16** |
| 100 MB of memory, 7 bytes at a time | 0.093 · 0.093 · 98.4 | 0.118 · 0.119 · 97.7 | 0.091 · 0.091 · 97.9 | 1.02 | 1.02 | 1.01 |
| 100 MB of memory, awaited 64 bytes at a time | 0.074 · 0.074 · 98.4 | 0.074 · 0.075 · 97.7 | 0.082 · 0.082 · 98.0 | 1.01 | 0.99 | 1.01 |

### random, on EPYC 9V45

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 50,000,000 rounds of a die, a chance and a coin | 0.388 · 0.388 · 2.2 | 0.827 · 0.829 · 2.3 | 0.112 · 0.112 · 2.0 (thread-rng) | **3.48** | **3.48** | **1.11** |
| 100,000,000 numbers in a range past 2^62 | 0.725 · 0.725 · 2.2 | 0.738 · 0.740 · 2.3 | 0.286 · 0.286 · 2.0 (thread-rng) | **2.53** | **2.53** | **1.13** |
| 100 MB of bytes, 16 at a time | 0.020 · 0.020 · 2.0 | 0.069 · 0.070 · 2.3 | 0.012 · 0.011 · 2.0 (thread-rng) | **1.76** | **1.76** | 1.00 |
| 50,000,000 points in a square | 0.089 · 0.089 · 2.2 | 0.200 · 0.201 · 2.3 | 0.096 · 0.096 · 2.1 | 0.93 | 0.93 | **1.13** |
| 1,000,000 decks of cards, shuffled | 0.121 · 0.120 · 2.2 | 0.215 · 0.216 · 2.3 | 0.134 · 0.134 · 2.1 | 0.90 | 0.90 | **1.13** |
| 1,000,000 tokens of 16 bytes | 0.233 · 0.233 · 2.2 | 0.195 · 0.196 · 2.3 | 0.035 · 0.035 · 2.1 (thread-rng) | **6.60** | **6.61** | **1.08** |
| 1,000,000 codes of twelve digits | 0.038 · 0.038 · 2.2 | 0.085 · 0.090 · 7.6 | 0.006 · 0.006 · 2.1 (thread-rng) | **6.67** | **6.77** | **1.12** |

### log, on EPYC 9V45

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 1,000,000 lines with the name of a browser | 0.288 · 0.420 · 3.1 | 1.883 · 0.801 · 12.3 (zap) | 0.769 · 1.533 · 6.5 (appender) | 0.37 | 0.52 | **1.38** |
| 100,000,000 lines of a category that is off | 0.131 · 0.131 · 2.9 | 0.902 · 0.903 · 2.8 | 0.090 · 0.090 · 6.2 (appender) | **1.45** | **1.45** | **1.27** |
| 1,000,000 lines from 64 tasks | 0.196 · 0.334 · 7.6 | 0.634 · 1.085 · 13.1 (zap) | 0.197 · 0.747 · 36.4 (appender) | 1.00 | 0.45 | **2.52** |
| 250,000 lines of JSON with ten fields, two of them long | 0.324 · 0.397 · 3.1 | 0.758 · 0.769 · 8.7 | 0.359 · 0.716 · 6.5 (appender) | 0.90 | **1.23** | **1.36** |
| 1,000,000 lines of JSON of a logger with two fields | 0.212 · 0.326 · 3.2 | 0.665 · 0.306 · 6.7 (zap) | 0.935 · 1.867 · 6.4 (appender) | 0.32 | **1.07** | **1.31** |

### The program `backup`, on EPYC 9V45

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 1 GB that does not compress in 954 parts of 1 MB | 1.797 · 1.803 · 9.0 | 1.611 · 1.620 · 10.6 (fast) | 16.111 · 16.140 · 7.2 (fast) | **1.12** | **1.11** | **3.03** |

### The program `upload`, on EPYC 9V45

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 160 documents of 2 MB, one in four refused | 0.460 · 0.463 · 46.8 | 0.442 · 0.452 · 77.2 (fast) | 0.384 · 0.387 · 49.9 (fast) | **1.20** | **1.20** | **1.34** |

## x86-64 2, the second input


### compression, on Xeon Platinum 8573C

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| the 211 MB of Silesia, compressed | 2.827 · 2.567 · 5.3 | 2.405 · 2.158 · 3.6 (klauspost) | 3.777 · 3.488 · 2.4 (zlib-rs) | **1.18** | **1.19** | **2.16** |
| 100 MB of records in JSON, compressed at level 1 | 0.686 · 0.581 · 5.0 | 0.511 · 0.426 · 3.2 (klauspost) | 0.468 · 0.358 · 2.5 (zlib-rs) | **1.47** | **1.65** | **2.07** |
| the 211 MB of Silesia, opened | 0.446 · 0.446 · 3.3 | 0.470 · 0.472 · 2.7 (klauspost) | 0.424 · 0.424 · 2.4 (zlib-rs) | 1.05 | 1.05 | **1.38** |
| 6,153 answers of 16 KB, each compressed and opened | 1.197 · 1.196 · 5.0 | 1.062 · 1.067 · 3.1 (klauspost) | 1.264 · 1.264 · 2.6 (zlib-rs) | **1.13** | **1.12** | **1.94** |
| 100 MB of zeros, compressed | 0.177 · 0.176 · 4.9 | 0.112 · 0.113 · 3.0 (klauspost) | 0.048 · 0.048 · 2.5 (zlib-rs) | **3.68** | **3.70** | **2.00** |

### zip, on EPYC 9V74

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB in 4 entries, written | 0.577 · 0.549 · 104.6 | 0.540 · 0.542 · 99.2 (klauspost) | 0.939 · 0.934 · 99.1 | **1.07** | 1.01 | **1.06** |
| 1,000 entries of many sizes, half of them stored, read | 0.068 · 0.067 · 13.3 | 0.085 · 0.104 · 8.8 (klauspost) | 0.078 · 0.078 · 5.3 | 0.86 | 0.86 | **2.60** |
| 100,000 entries deep in folders, listed | 0.110 · 0.110 · 28.8 | 0.071 · 0.090 · 46.1 | 0.430 · 0.430 · 32.4 | **1.56** | **1.24** | 0.89 |
| 80 workbooks, each opened for a sheet of 6,000 rows | 0.182 · 0.182 · 10.0 | 0.210 · 0.226 · 11.0 (klauspost) | 0.201 · 0.201 · 6.1 | 0.90 | 0.90 | **1.70** |
| 100 MB stored, copied out | 0.399 · 0.046 · 2.7 | 0.393 · 0.051 · 2.4 | 0.386 · 0.040 · 3.5 | 1.04 | **1.16** | **1.13** |

### hash, on Xeon 6975P

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB given 1,000 bytes at a time, SHA-256 | 0.063 · 0.063 · 2.4 | 0.062 · 0.063 · 2.4 | 0.061 · 0.061 · 2.2 | 1.02 | 1.02 | **1.07** |
| 100 MB given 1,000 bytes at a time, SHA-384 | 0.135 · 0.135 · 2.4 | 0.147 · 0.147 · 2.4 | 0.146 · 0.146 · 2.2 | 0.93 | 0.93 | **1.09** |
| 10,000,000 nodes of a tree, each of two hashes | 0.844 · 0.844 · 2.3 | 1.090 · 1.092 · 2.2 | 0.950 · 0.950 · 2.0 | 0.89 | 0.89 | **1.14** |
| 24,312 bodies of 4 KB, each signed | 0.077 · 0.077 · 2.4 | 0.067 · 0.067 · 2.4 | 0.068 · 0.068 · 2.2 | **1.15** | **1.14** | **1.08** |

### checksum, on Xeon 6975P

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB given 1,000 bytes at a time, CRC-32 | 0.011 · 0.011 · 2.1 | 0.012 · 0.013 · 1.9 | 0.010 · 0.010 · 2.1 | **1.13** | **1.13** | **1.09** |
| 100 MB of the largest byte, Adler-32 | 0.009 · 0.009 · 2.1 | 0.035 · 0.036 · 2.0 | 0.008 · 0.008 · 2.2 (simd-adler32) | **1.18** | **1.18** | 1.04 |
| 10,000,000 keys of a cache, each a CRC-32 | 0.247 · 0.246 · 2.4 | 0.233 · 0.234 · 1.9 | 0.229 · 0.229 · 2.1 | **1.08** | **1.07** | **1.22** |

### streams, on EPYC 9V74

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB, copied 1 MB at a time | 0.383 · 0.039 · 3.2 | 0.384 · 0.040 · 3.0 | 0.383 · 0.037 · 3.4 | 1.00 | 1.05 | **1.08** |
| 100 MB, copied a byte at a time | 1.140 · 0.789 · 2.5 | 1.235 · 0.895 · 2.1 | 0.878 · 0.537 · 2.9 | **1.30** | **1.47** | **1.19** |
| 100 MB, through four readers in one another | 0.674 · 0.328 · 2.5 | 0.598 · 0.258 · 2.2 | 0.610 · 0.265 · 2.8 | **1.13** | **1.27** | **1.16** |
| 100 MB of memory, 7 bytes at a time | 0.125 · 0.124 · 98.4 | 0.176 · 0.178 · 97.7 | 0.127 · 0.127 · 97.9 | 0.98 | 0.98 | 1.01 |
| 100 MB of memory, awaited 64 bytes at a time | 0.086 · 0.086 · 98.4 | 0.092 · 0.093 · 97.7 | 0.088 · 0.088 · 98.0 | 0.98 | 0.97 | 1.01 |

### random, on EPYC 9V74

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 50,000,000 rounds of a die, a chance and a coin | 0.393 · 0.393 · 2.2 | 0.877 · 0.880 · 2.2 | 0.175 · 0.175 · 2.0 (thread-rng) | **2.24** | **2.25** | **1.09** |
| 100,000,000 numbers in a range past 2^62 | 0.680 · 0.680 · 2.2 | 0.876 · 0.878 · 2.2 | 0.333 · 0.333 · 2.2 | **2.04** | **2.04** | **1.13** |
| 100 MB of bytes, 16 at a time | 0.023 · 0.023 · 2.0 | 0.077 · 0.078 · 2.2 | 0.017 · 0.017 · 2.0 (thread-rng) | **1.38** | **1.38** | 1.00 |
| 50,000,000 points in a square | 0.116 · 0.116 · 2.2 | 0.249 · 0.250 · 2.2 | 0.138 · 0.137 · 2.1 | 0.84 | 0.84 | **1.13** |
| 1,000,000 decks of cards, shuffled | 0.132 · 0.132 · 2.2 | 0.288 · 0.289 · 2.2 | 0.153 · 0.153 · 2.1 | 0.86 | 0.86 | **1.10** |
| 1,000,000 tokens of 16 bytes | 0.205 · 0.204 · 2.2 | 0.175 · 0.176 · 2.2 | 0.044 · 0.044 · 2.1 (thread-rng) | **4.64** | **4.65** | **1.13** |
| 1,000,000 codes of twelve digits | 0.029 · 0.029 · 2.2 | 0.103 · 0.108 · 7.6 | 0.005 · 0.005 · 2.0 (thread-rng) | **5.59** | **5.65** | **1.12** |

### log, on Xeon Platinum 8573C

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 1,000,000 lines with the name of a browser | 0.480 · 0.700 · 3.2 | 2.409 · 1.256 · 12.4 (zap) | 1.416 · 1.415 · 2.6 | 0.34 | 0.56 | **1.41** |
| 100,000,000 lines of a category that is off | 0.214 · 0.214 · 2.9 | 1.492 · 1.498 · 2.7 | 0.138 · 0.138 · 6.3 (appender) | **1.55** | **1.55** | **1.26** |
| 1,000,000 lines from 64 tasks | 0.327 · 0.568 · 7.7 | 0.919 · 2.029 · 13.1 (zap) | 0.340 · 1.332 · 31.4 (appender) | 0.96 | 0.43 | **2.54** |
| 250,000 lines of JSON with ten fields, two of them long | 0.459 · 0.548 · 3.2 | 0.831 · 0.849 · 8.6 | 0.695 · 1.384 · 6.5 (appender) | 0.66 | 1.04 | **1.41** |
| 1,000,000 lines of JSON of a logger with two fields | 0.336 · 0.550 · 3.2 | 0.929 · 0.522 · 6.7 (zap) | 2.031 · 4.047 · 6.5 (appender) | 0.36 | 1.05 | **1.34** |

### The program `backup`, on Xeon 6973P

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 1 GB that does not compress in 954 parts of 1 MB | 1.971 · 1.979 · 9.0 | 1.770 · 1.778 · 10.4 (fast) | 17.087 · 17.098 · 7.3 (fast) | **1.11** | **1.11** | **2.97** |

### The program `upload`, on Xeon 6973P

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 160 documents of 2 MB, one in four refused | 0.513 · 0.515 · 46.8 | 0.508 · 0.519 · 76.4 (fast) | 0.427 · 0.431 · 49.8 (fast) | **1.20** | **1.19** | **1.34** |

## Arm 1, the second input


### compression, on Neoverse V3

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| the 211 MB of Silesia, compressed | 1.837 · 1.662 · 4.9 | 1.516 · 1.363 · 3.4 (klauspost) | 2.549 · 2.376 · 2.1 (zlib-rs) | **1.21** | **1.22** | **2.48** |
| 100 MB of records in JSON, compressed at level 1 | 0.393 · 0.371 · 4.6 | 0.305 · 0.271 · 3.0 (klauspost) | 0.419 · 0.335 · 2.1 (zlib-rs) | **1.29** | **1.37** | **2.35** |
| the 211 MB of Silesia, opened | 0.273 · 0.273 · 2.9 | 0.304 · 0.304 · 2.4 (klauspost) | 0.292 · 0.292 · 2.0 (zlib-rs) | 0.94 | 0.93 | **1.51** |
| 6,153 answers of 16 KB, each compressed and opened | 0.743 · 0.743 · 4.6 | 0.680 · 0.680 · 2.9 (klauspost) | 0.825 · 0.825 · 2.1 (zlib-rs) | **1.09** | **1.09** | **2.18** |
| 100 MB of zeros, compressed | 0.141 · 0.140 · 4.5 | 0.115 · 0.115 · 2.7 (klauspost) | 0.037 · 0.037 · 2.1 (zlib-rs) | **3.79** | **3.80** | **2.30** |

### zip, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB in 4 entries, written | 0.575 · 0.564 · 104.2 | 0.542 · 0.543 · 99.2 (klauspost) | 0.833 · 0.832 · 98.3 | **1.06** | 1.04 | **1.06** |
| 1,000 entries of many sizes, half of them stored, read | 0.067 · 0.066 · 12.9 | 0.084 · 0.100 · 8.8 (klauspost) | 0.077 · 0.077 · 4.5 | 0.86 | 0.86 | **2.98** |
| 100,000 entries deep in folders, listed | 0.120 · 0.120 · 28.6 | 0.072 · 0.093 · 46.8 (klauspost) | 0.420 · 0.420 · 31.6 | **1.66** | **1.29** | 0.91 |
| 80 workbooks, each opened for a sheet of 6,000 rows | 0.182 · 0.182 · 9.7 | 0.200 · 0.213 · 12.4 (klauspost) | 0.198 · 0.198 · 5.2 | 0.92 | 0.92 | **1.88** |
| 100 MB stored, copied out | 0.312 · 0.048 · 2.5 | 0.314 · 0.050 · 2.4 | 0.309 · 0.044 · 2.8 | 1.01 | **1.10** | 1.05 |

### hash, on Neoverse V3

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB given 1,000 bytes at a time, SHA-256 | 0.066 · 0.066 · 2.1 | 0.065 · 0.065 · 2.2 | 0.070 · 0.070 · 1.8 | 1.02 | 1.02 | **1.18** |
| 100 MB given 1,000 bytes at a time, SHA-384 | 0.100 · 0.100 · 2.1 | 0.096 · 0.097 · 2.2 | 0.095 · 0.095 · 1.7 | **1.06** | **1.06** | **1.22** |
| 10,000,000 nodes of a tree, each of two hashes | 0.776 · 0.776 · 2.0 | 0.976 · 0.977 · 2.1 | 0.958 · 0.957 · 1.5 | 0.81 | 0.81 | **1.33** |
| 24,312 bodies of 4 KB, each signed | 0.085 · 0.085 · 2.1 | 0.070 · 0.070 · 2.4 | 0.078 · 0.078 · 1.8 | **1.21** | **1.21** | **1.22** |

### checksum, on Neoverse V3

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB given 1,000 bytes at a time, CRC-32 | 0.017 · 0.017 · 1.8 | 0.017 · 0.017 · 2.0 | 0.016 · 0.015 · 1.6 (simd-adler32) | **1.08** | **1.08** | **1.16** |
| 100 MB of the largest byte, Adler-32 | 0.016 · 0.016 · 1.8 | 0.044 · 0.044 · 2.0 | 0.015 · 0.015 · 1.6 (simd-adler32) | 1.04 | 1.05 | **1.16** |
| 10,000,000 keys of a cache, each a CRC-32 | 0.263 · 0.263 · 2.1 | 0.252 · 0.253 · 2.0 | 0.180 · 0.179 · 1.6 | **1.47** | **1.47** | **1.32** |

### streams, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB, copied 1 MB at a time | 0.306 · 0.040 · 3.0 | 0.306 · 0.040 · 2.9 | 0.305 · 0.039 · 2.7 | 1.00 | 1.02 | **1.14** |
| 100 MB, copied a byte at a time | 1.166 · 0.901 · 2.3 | 1.233 · 0.970 · 2.0 | 0.853 · 0.587 · 2.0 | **1.37** | **1.53** | **1.15** |
| 100 MB, through four readers in one another | 0.574 · 0.309 · 2.3 | 0.572 · 0.308 · 2.0 | 0.489 · 0.224 · 2.0 | **1.17** | **1.38** | **1.15** |
| 100 MB of memory, 7 bytes at a time | 0.124 · 0.124 · 98.1 | 0.161 · 0.162 · 97.6 | 0.148 · 0.147 · 97.1 | 0.84 | 0.84 | 1.01 |
| 100 MB of memory, awaited 64 bytes at a time | 0.076 · 0.076 · 98.1 | 0.087 · 0.088 · 97.6 | 0.068 · 0.068 · 97.3 | **1.12** | **1.12** | 1.01 |

### random, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 50,000,000 rounds of a die, a chance and a coin | 0.281 · 0.280 · 1.9 | 1.089 · 1.091 · 2.2 | 0.197 · 0.196 · 1.5 | **1.43** | **1.43** | **1.32** |
| 100,000,000 numbers in a range past 2^62 | 0.643 · 0.643 · 2.0 | 0.984 · 0.985 · 2.2 | 0.415 · 0.415 · 1.5 | **1.55** | **1.55** | **1.33** |
| 100 MB of bytes, 16 at a time | 0.021 · 0.020 · 1.7 | 0.109 · 0.109 · 2.2 | 0.015 · 0.014 · 1.5 (thread-rng) | **1.41** | **1.42** | **1.16** |
| 50,000,000 points in a square | 0.226 · 0.226 · 2.0 | 0.397 · 0.397 · 2.1 | 0.111 · 0.111 · 1.7 (thread-rng) | **2.04** | **2.04** | **1.34** |
| 1,000,000 decks of cards, shuffled | 0.197 · 0.197 · 2.0 | 0.351 · 0.352 · 2.2 | 0.156 · 0.156 · 1.6 | **1.26** | **1.27** | **1.34** |
| 1,000,000 tokens of 16 bytes | 0.195 · 0.195 · 2.0 | 0.200 · 0.200 · 2.1 | 0.050 · 0.050 · 1.5 (thread-rng) | **3.93** | **3.94** | **1.33** |
| 1,000,000 codes of twelve digits | 0.046 · 0.046 · 1.9 | 0.152 · 0.158 · 7.8 | 0.009 · 0.009 · 1.5 (thread-rng) | **4.93** | **4.97** | **1.31** |

### log, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 1,000,000 lines with the name of a browser | 0.272 · 0.503 · 2.8 | 2.079 · 1.187 · 11.8 (zap) | 1.226 · 2.447 · 6.1 (appender) | 0.22 | 0.42 | **1.53** |
| 100,000,000 lines of a category that is off | 0.237 · 0.237 · 2.6 | 1.266 · 1.270 · 2.6 | 0.170 · 0.170 · 5.7 (appender) | **1.39** | **1.39** | **1.49** |
| 1,000,000 lines from 64 tasks | 0.264 · 0.506 · 10.7 | 0.744 · 1.528 · 12.6 (zap) | 0.282 · 1.096 · 32.9 (appender) | 0.94 | 0.46 | **3.94** |
| 250,000 lines of JSON with ten fields, two of them long | 0.360 · 0.485 · 2.9 | 0.859 · 0.870 · 8.6 | 0.502 · 1.000 · 5.8 (appender) | 0.72 | 0.98 | **1.56** |
| 1,000,000 lines of JSON of a logger with two fields | 0.222 · 0.440 · 2.8 | 0.895 · 0.548 · 6.0 (zap) | 1.569 · 3.133 · 6.0 (appender) | 0.25 | 0.80 | **1.43** |

### The program `backup`, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 1 GB that does not compress in 954 parts of 1 MB | 2.218 · 2.222 · 8.7 | 1.960 · 1.966 · 10.0 (fast) | 18.572 · 18.583 · 6.7 (fast) | **1.13** | **1.13** | **3.35** |

### The program `upload`, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 160 documents of 2 MB, one in four refused | 0.548 · 0.549 · 46.4 | 0.444 · 0.453 · 77.5 (fast) | 0.440 · 0.442 · 49.3 (fast) | **1.24** | **1.24** | **1.35** |

## Arm 2, the second input


### compression, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| the 211 MB of Silesia, compressed | 2.026 · 1.892 · 4.9 | 1.866 · 1.708 · 3.4 (klauspost) | 2.848 · 2.663 · 2.1 (zlib-rs) | **1.09** | **1.11** | **2.50** |
| 100 MB of records in JSON, compressed at level 1 | 0.467 · 0.411 · 4.6 | 0.372 · 0.311 · 3.1 (klauspost) | 0.403 · 0.348 · 2.1 (zlib-rs) | **1.26** | **1.32** | **2.36** |
| the 211 MB of Silesia, opened | 0.297 · 0.297 · 2.9 | 0.307 · 0.308 · 2.4 (klauspost) | 0.307 · 0.307 · 2.0 (zlib-rs) | 0.97 | 0.97 | **1.53** |
| 6,153 answers of 16 KB, each compressed and opened | 0.872 · 0.872 · 4.6 | 0.842 · 0.844 · 3.0 (klauspost) | 0.943 · 0.943 · 2.1 (zlib-rs) | 1.04 | 1.03 | **2.18** |
| 100 MB of zeros, compressed | 0.181 · 0.180 · 4.6 | 0.126 · 0.126 · 2.8 (klauspost) | 0.057 · 0.057 · 2.1 (zlib-rs) | **3.16** | **3.16** | **2.32** |

### zip, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB in 4 entries, written | 0.565 · 0.563 · 104.3 | 0.542 · 0.543 · 99.1 (klauspost) | 0.831 · 0.831 · 98.3 | 1.04 | 1.04 | **1.06** |
| 1,000 entries of many sizes, half of them stored, read | 0.066 · 0.066 · 12.9 | 0.083 · 0.098 · 8.8 (klauspost) | 0.077 · 0.076 · 4.5 | 0.86 | 0.86 | **2.98** |
| 100,000 entries deep in folders, listed | 0.121 · 0.120 · 28.6 | 0.072 · 0.093 · 46.6 | 0.418 · 0.418 · 31.6 | **1.67** | **1.30** | 0.91 |
| 80 workbooks, each opened for a sheet of 6,000 rows | 0.182 · 0.181 · 9.6 | 0.196 · 0.208 · 10.9 (klauspost) | 0.198 · 0.197 · 5.2 | 0.93 | 0.92 | **1.88** |
| 100 MB stored, copied out | 0.303 · 0.048 · 2.4 | 0.304 · 0.050 · 2.6 (klauspost) | 0.300 · 0.044 · 2.7 | 1.01 | **1.07** | 1.03 |

### hash, on Neoverse V3

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB given 1,000 bytes at a time, SHA-256 | 0.066 · 0.066 · 2.1 | 0.065 · 0.065 · 2.2 | 0.071 · 0.071 · 1.8 | 1.02 | 1.02 | **1.22** |
| 100 MB given 1,000 bytes at a time, SHA-384 | 0.101 · 0.101 · 2.1 | 0.097 · 0.097 · 2.2 | 0.095 · 0.095 · 1.7 | **1.06** | **1.06** | **1.22** |
| 10,000,000 nodes of a tree, each of two hashes | 0.777 · 0.777 · 2.0 | 0.978 · 0.978 · 2.1 | 0.957 · 0.956 · 1.5 | 0.81 | 0.81 | **1.34** |
| 24,312 bodies of 4 KB, each signed | 0.086 · 0.086 · 2.1 | 0.071 · 0.071 · 2.2 | 0.079 · 0.079 · 1.7 | **1.21** | **1.20** | **1.26** |

### checksum, on Neoverse V3

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB given 1,000 bytes at a time, CRC-32 | 0.019 · 0.018 · 1.8 | 0.019 · 0.019 · 2.0 | 0.017 · 0.017 · 1.7 | **1.09** | **1.06** | **1.14** |
| 100 MB of the largest byte, Adler-32 | 0.017 · 0.017 · 1.8 | 0.045 · 0.045 · 2.0 | 0.016 · 0.016 · 1.6 (simd-adler32) | 1.05 | 1.05 | **1.16** |
| 10,000,000 keys of a cache, each a CRC-32 | 0.264 · 0.264 · 2.1 | 0.253 · 0.254 · 2.0 | 0.180 · 0.180 · 1.6 | **1.47** | **1.47** | **1.31** |

### streams, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB, copied 1 MB at a time | 0.310 · 0.044 · 3.0 | 0.310 · 0.045 · 3.0 | 0.308 · 0.042 · 2.7 | 1.01 | 1.04 | **1.15** |
| 100 MB, copied a byte at a time | 1.178 · 0.909 · 2.3 | 1.245 · 0.980 · 2.1 | 0.861 · 0.603 · 2.0 | **1.37** | **1.51** | **1.13** |
| 100 MB, through four readers in one another | 0.588 · 0.323 · 2.3 | 0.583 · 0.316 · 2.1 | 0.494 · 0.230 · 2.1 | **1.19** | **1.41** | **1.09** |
| 100 MB of memory, 7 bytes at a time | 0.128 · 0.128 · 98.1 | 0.166 · 0.167 · 97.7 | 0.152 · 0.151 · 97.1 | 0.84 | 0.84 | 1.01 |
| 100 MB of memory, awaited 64 bytes at a time | 0.080 · 0.080 · 98.1 | 0.089 · 0.090 · 97.7 | 0.070 · 0.070 · 97.3 | **1.15** | **1.14** | 1.01 |

### random, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 50,000,000 rounds of a die, a chance and a coin | 0.281 · 0.280 · 2.0 | 1.090 · 1.092 · 2.2 | 0.197 · 0.197 · 1.5 | **1.43** | **1.43** | **1.34** |
| 100,000,000 numbers in a range past 2^62 | 0.644 · 0.644 · 2.0 | 0.985 · 0.987 · 2.1 | 0.415 · 0.415 · 1.5 | **1.55** | **1.55** | **1.33** |
| 100 MB of bytes, 16 at a time | 0.021 · 0.021 · 1.7 | 0.109 · 0.110 · 2.2 | 0.015 · 0.014 · 1.5 (thread-rng) | **1.41** | **1.42** | **1.17** |
| 50,000,000 points in a square | 0.226 · 0.226 · 2.0 | 0.398 · 0.398 · 2.1 | 0.111 · 0.111 · 1.4 | **2.03** | **2.04** | **1.39** |
| 1,000,000 decks of cards, shuffled | 0.197 · 0.197 · 2.0 | 0.352 · 0.353 · 2.2 | 0.156 · 0.156 · 1.6 | **1.26** | **1.26** | **1.34** |
| 1,000,000 tokens of 16 bytes | 0.196 · 0.195 · 1.9 | 0.200 · 0.201 · 2.2 | 0.050 · 0.050 · 1.5 (thread-rng) | **3.92** | **3.92** | **1.27** |
| 1,000,000 codes of twelve digits | 0.046 · 0.046 · 2.0 | 0.154 · 0.160 · 7.6 | 0.009 · 0.009 · 1.5 (thread-rng) | **4.91** | **4.95** | **1.34** |

### log, on Neoverse V3

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 1,000,000 lines with the name of a browser | 0.227 · 0.452 · 2.8 | 1.735 · 0.912 · 11.9 (zap) | 1.043 · 2.082 · 5.8 (appender) | 0.22 | 0.50 | **1.53** |
| 100,000,000 lines of a category that is off | 0.159 · 0.159 · 2.6 | 1.135 · 1.137 · 2.7 | 0.107 · 0.106 · 5.7 (appender) | **1.49** | **1.49** | **1.49** |
| 1,000,000 lines from 64 tasks | 0.235 · 0.478 · 6.4 | 0.635 · 1.405 · 12.5 (zap) | 0.256 · 0.991 · 32.8 (appender) | 0.92 | 0.48 | **2.46** |
| 250,000 lines of JSON with ten fields, two of them long | 0.258 · 0.368 · 2.9 | 0.647 · 0.655 · 8.6 | 0.420 · 0.838 · 5.8 (appender) | 0.61 | 1.04 | **1.59** |
| 1,000,000 lines of JSON of a logger with two fields | 0.210 · 0.419 · 2.8 | 0.674 · 0.399 · 6.1 (zap) | 1.318 · 2.634 · 6.1 (appender) | 0.31 | 1.05 | **1.43** |

### The program `backup`, on Neoverse V3

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 1 GB that does not compress in 954 parts of 1 MB | 1.964 · 1.968 · 8.7 | 1.689 · 1.693 · 9.9 (fast) | 16.515 · 16.525 · 6.7 (fast) | **1.16** | **1.16** | **3.34** |

### The program `upload`, on Neoverse V3

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 160 documents of 2 MB, one in four refused | 0.517 · 0.518 · 46.3 | 0.432 · 0.439 · 75.6 (fast) | 0.443 · 0.444 · 49.3 (fast) | **1.19** | **1.18** | **1.35** |

## Mac, M3 Max, the second input


### compression, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| the 211 MB of Silesia, compressed | 1.364 · 1.358 · 3.3 | 1.289 · 1.284 · 6.2 (klauspost) | 1.932 · 1.927 · 2.5 (zlib-rs) | **1.06** | **1.06** | **1.34** |
| 100 MB of records in JSON, compressed at level 1 | 0.253 · 0.249 · 3.0 | 0.241 · 0.237 · 5.6 (klauspost) | 0.268 · 0.265 · 2.6 (zlib-rs) | 1.05 | 1.05 | **1.25** |
| the 211 MB of Silesia, opened | 0.235 · 0.233 · 3.2 | 0.294 · 0.292 · 4.9 (klauspost) | 0.269 · 0.267 · 2.2 (zlib-rs) | 0.88 | 0.87 | **1.47** |
| 6,153 answers of 16 KB, each compressed and opened | 0.588 · 0.586 · 2.9 | 0.583 · 0.581 · 5.6 (klauspost) | 0.700 · 0.698 · 2.6 (zlib-rs) | 1.01 | 1.01 | **1.11** |
| 100 MB of zeros, compressed | 0.084 · 0.082 · 3.0 | 0.115 · 0.113 · 5.5 (klauspost) | 0.033 · 0.031 · 2.6 (zlib-rs) | **2.52** | **2.61** | **1.24** |

### zip, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB in 4 entries, written | 0.349 · 0.344 · 106.1 | 0.339 · 0.335 · 102.2 (klauspost) | 0.538 · 0.534 · 98.3 | 1.03 | 1.03 | **1.08** |
| 1,000 entries of many sizes, half of them stored, read | 0.047 · 0.044 · 12.2 | 0.066 · 0.072 · 12.2 (klauspost) | 0.059 · 0.056 · 4.4 | 0.81 | 0.79 | **2.78** |
| 100,000 entries deep in folders, listed | 0.080 · 0.077 · 26.6 | 0.039 · 0.043 · 50.9 (klauspost) | 0.260 · 0.256 · 30.4 | **2.04** | **1.78** | 0.88 |
| 80 workbooks, each opened for a sheet of 6,000 rows | 0.123 · 0.120 · 10.1 | 0.155 · 0.159 · 13.8 (klauspost) | 0.147 · 0.145 · 5.4 | 0.84 | 0.83 | **1.88** |
| 100 MB stored, copied out | 0.033 · 0.026 · 2.6 | 0.041 · 0.035 · 4.9 (klauspost) | 0.028 · 0.022 · 2.5 | **1.18** | **1.16** | **1.06** |

### hash, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB given 1,000 bytes at a time, SHA-256 | 0.042 · 0.040 · 2.2 | 0.043 · 0.041 · 4.8 | 0.046 · 0.045 · 2.1 | 0.98 | 0.97 | **1.13** |
| 100 MB given 1,000 bytes at a time, SHA-384 | 0.065 · 0.064 · 2.2 | 0.066 · 0.064 · 4.8 | 0.064 · 0.063 · 2.1 | 1.02 | 1.02 | **1.13** |
| 10,000,000 nodes of a tree, each of two hashes | 0.466 · 0.464 · 2.2 | 0.617 · 0.616 · 4.7 | 0.522 · 0.520 · 1.9 | 0.89 | 0.89 | **1.15** |
| 24,312 bodies of 4 KB, each signed | 0.054 · 0.052 · 2.2 | 0.046 · 0.045 · 4.8 | 0.053 · 0.051 · 2.0 | **1.16** | **1.17** | **1.11** |

### checksum, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB given 1,000 bytes at a time, CRC-32 | 0.013 · 0.012 · 2.2 | 0.019 · 0.018 · 4.5 | 0.011 · 0.010 · 2.1 | **1.18** | **1.20** | **1.15** |
| 100 MB of the largest byte, Adler-32 | 0.011 · 0.010 · 2.2 | 0.037 · 0.035 · 4.5 | 0.011 · 0.010 · 2.0 (simd-adler32) | 1.01 | 1.02 | **1.15** |
| 10,000,000 keys of a cache, each a CRC-32 | 0.227 · 0.225 · 2.2 | 0.261 · 0.260 · 4.5 | 0.173 · 0.171 · 2.0 | **1.31** | **1.32** | **1.15** |

### streams, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 100 MB, copied 1 MB at a time | 0.023 · 0.018 · 3.2 | 0.022 · 0.018 · 5.5 | 0.023 · 0.018 · 3.0 | 1.01 | 0.98 | **1.06** |
| 100 MB, copied a byte at a time | 0.509 · 0.504 · 2.6 | 0.698 · 0.691 · 4.6 | 0.350 · 0.345 · 2.2 | **1.45** | **1.46** | **1.20** |
| 100 MB, through four readers in one another | 0.155 · 0.150 · 2.5 | 0.216 · 0.212 · 4.7 | 0.154 · 0.151 · 2.2 | 1.01 | 1.00 | **1.15** |
| 100 MB of memory, 7 bytes at a time | 0.100 · 0.098 · 97.6 | 0.101 · 0.099 · 100.7 | 0.103 · 0.101 · 97.4 | 0.98 | 0.98 | 1.00 |
| 100 MB of memory, awaited 64 bytes at a time | 0.036 · 0.034 · 97.6 | 0.047 · 0.045 · 100.8 | 0.029 · 0.028 · 98.0 | **1.27** | **1.23** | 1.00 |

### random, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 50,000,000 rounds of a die, a chance and a coin | 0.155 · 0.154 · 2.1 | 0.665 · 0.663 · 4.6 | 0.158 · 0.156 · 2.0 | 0.98 | 0.98 | **1.13** |
| 100,000,000 numbers in a range past 2^62 | 0.652 · 0.651 · 2.1 | 0.890 · 0.888 · 4.7 | 0.292 · 0.291 · 1.9 (thread-rng) | **2.23** | **2.24** | **1.13** |
| 100 MB of bytes, 16 at a time | 0.019 · 0.018 · 2.1 | 0.072 · 0.071 · 4.6 | 0.015 · 0.014 · 1.9 | **1.24** | **1.25** | **1.14** |
| 50,000,000 points in a square | 0.098 · 0.097 · 2.1 | 0.412 · 0.410 · 4.7 | 0.098 · 0.096 · 1.9 | 1.00 | 1.00 | **1.13** |
| 1,000,000 decks of cards, shuffled | 0.166 · 0.164 · 2.1 | 0.266 · 0.265 · 4.6 | 0.098 · 0.097 · 1.9 (thread-rng) | **1.69** | **1.70** | **1.14** |
| 1,000,000 tokens of 16 bytes | 0.212 · 0.210 · 2.1 | 0.305 · 0.304 · 4.7 | 0.030 · 0.028 · 1.9 (thread-rng) | **7.12** | **7.43** | **1.14** |
| 1,000,000 codes of twelve digits | 0.039 · 0.037 · 2.1 | 0.103 · 0.104 · 10.4 | 0.008 · 0.007 · 1.9 (thread-rng) | **4.80** | **5.47** | **1.13** |

### log, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 1,000,000 lines with the name of a browser | 0.199 · 0.288 · 2.6 | 0.675 · 0.641 · 17.1 (zap) | 0.688 · 1.321 · 7.0 (appender) | 0.30 | 0.45 | **1.23** |
| 100,000,000 lines of a category that is off | 0.096 · 0.094 · 2.3 | 0.898 · 0.897 · 4.8 | 0.086 · 0.083 · 6.1 (appender) | **1.12** | **1.13** | **1.11** |
| 1,000,000 lines from 64 tasks | 0.529 · 0.610 · 11.6 | 0.436 · 2.497 · 20.9 (zap) | 0.241 · 3.600 · 8.8 (appender) | **2.19** | 0.24 | **3.37** |
| 250,000 lines of JSON with ten fields, two of them long | 0.225 · 0.291 · 2.7 | 0.285 · 0.276 · 17.0 (zap) | 0.362 · 0.706 · 6.9 (appender) | 0.79 | **1.06** | **1.20** |
| 1,000,000 lines of JSON of a logger with two fields | 0.123 · 0.200 · 2.7 | 0.304 · 0.289 · 10.3 (zap) | 0.870 · 1.727 · 6.6 (appender) | 0.40 | 0.69 | **1.15** |

### The program `backup`, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 1 GB that does not compress in 954 parts of 1 MB | 1.440 · 1.356 · 6.5 | 1.619 · 1.594 · 15.1 (fast) | 12.753 · 12.726 · 7.8 (fast) | 0.89 | 0.85 | **1.78** |

### The program `upload`, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 160 documents of 2 MB, one in four refused | 0.262 · 0.261 · 40.0 | 0.295 · 0.292 · 81.3 (fast) | 0.301 · 0.299 · 37.0 | 0.89 | 0.90 | **1.08** |
