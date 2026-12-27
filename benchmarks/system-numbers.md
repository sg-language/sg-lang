# Files and the system against Go and Rust: every number

The runs [the page of files and the system](system.md) sums up, which says when, on what and how they were taken, and where SG is past the line and why.

Each cell is **seconds · seconds of the processor · MB at most**, medians of ten rounds. Under Go and Rust stands the build that was quickest, with what it was built with in brackets where that is more than the library or the crate as it comes:
`lexopt` for Rust's command line, where the other is `clap`; [the page of the trials](../trials/std/system.md) says what each is. Each of Rust's is the quicker of
`cargo build --release` and the same tuned. The last three columns are SG divided by the best build of Go or Rust in that measure, whichever it is: below 1 SG is better, in bold it is past the line. How often a case is
repeated differs between the two inputs, so their seconds are not to be compared. For the command line the memory is the mean of the starts.

## x86-64 1, the first input


### files, on EPYC 9V45

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 50,000 files of 1 to 16 KB, read whole | 0.242 · 0.242 · 8.8 | 0.457 · 0.652 · 12.4 | 0.271 · 0.270 · 10.0 | 0.90 | 0.90 | 0.88 |
| 10,000 files of 4 KB, written whole | 0.184 · 0.184 · 2.5 | 0.215 · 0.221 · 7.5 | 0.182 · 0.181 · 2.7 | 1.01 | 1.01 | 0.91 |
| 1 GB of a log, read by its lines | 0.263 · 0.263 · 2.6 | 0.171 · 0.173 · 2.3 | 0.566 · 0.566 · 2.6 | **1.54** | **1.52** | **1.14** |
| 10,000,000 lines written | 0.217 · 0.216 · 2.7 | 0.269 · 0.271 · 2.8 | 0.395 · 0.395 · 2.6 | 0.80 | 0.80 | 1.03 |
| 1 GB of a log, its errors printed | 0.419 · 0.419 · 2.5 | 0.375 · 0.377 · 2.3 | 0.643 · 0.643 · 2.7 | **1.12** | **1.11** | **1.08** |
| 100,000 places of 4 KB in 1 GB | 0.102 · 0.102 · 2.4 | 0.104 · 0.106 · 2.3 | 0.094 · 0.094 · 2.8 | **1.08** | **1.09** | **1.07** |
| 20 files of 10 MB, copied | 0.052 · 0.052 · 2.6 | 0.050 · 0.051 · 2.3 | 0.049 · 0.049 · 2.8 | **1.07** | **1.07** | **1.14** |
| one folder of 100,000 names, 8 times | 0.256 · 0.256 · 15.0 | 0.429 · 0.489 · 25.8 | 0.311 · 0.311 · 11.7 | 0.82 | 0.82 | **1.28** |
| 10,000 folders and 100,000 files, walked | 0.289 · 0.289 · 2.7 | 0.339 · 0.348 · 7.6 | 0.284 · 0.283 · 2.8 | 1.02 | 1.02 | 0.99 |
| the sizes of 50,000 files, 4 times | 0.298 · 0.298 · 8.8 | 0.327 · 0.343 · 10.3 | 0.295 · 0.295 · 10.0 | 1.01 | 1.01 | 0.88 |
| 1,000 folders three deep, made and deleted | 0.179 · 0.178 · 2.6 | 0.180 · 0.182 · 4.5 | 0.170 · 0.169 · 2.7 | 1.05 | 1.05 | 0.96 |
| a file of 1 KB saved 4,000 times | 0.599 · 0.176 · 2.4 | 0.618 · 0.216 · 6.4 | 0.588 · 0.174 · 2.6 | 1.02 | 1.01 | 0.89 |
| 50,000 files, opened inside a root | 0.252 · 0.252 · 5.2 | 0.634 · 0.948 · 12.1 | 0.258 · 0.258 · 5.7 | 0.98 | 0.98 | 0.91 |
| 50,000 files, read by 64 tasks | 0.250 · 0.250 · 10.3 | 0.252 · 0.792 · 28.1 | 0.277 · 0.994 · 18.7 | 0.99 | 0.32 | 0.56 |

### path, on Xeon 6975P

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 5,000,000 paths built and taken apart | 0.393 · 0.392 · 2.4 | 1.044 · 1.063 · 7.5 | 0.682 · 0.682 · 2.1 | 0.58 | 0.58 | **1.11** |
| the same, each part joined into a new text | 0.498 · 0.498 · 2.5 | 1.539 · 1.569 · 7.8 | 0.872 · 0.871 · 2.1 | 0.57 | 0.57 | **1.17** |
| 10,000,000 names from outside | 0.781 · 0.781 · 2.5 | 1.218 · 1.255 · 7.6 | 0.756 · 0.756 · 2.2 | 1.03 | 1.03 | **1.15** |

### environment, on Xeon 6975P

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| a variable read 5,000,000 times | 0.607 · 0.607 · 2.3 | 0.115 · 0.116 · 2.0 | 0.564 · 0.564 · 1.9 | **5.27** | **5.24** | **1.20** |

### command_line, on Xeon 6975P

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| a usual command line, 1,000 starts | 0.597 · 0.540 · 2.0 | 1.287 · 1.518 · 4.0 | 0.477 · 0.429 · 2.1 (lexopt) | **1.25** | **1.26** | 0.95 |
| 10,000 words, 300 starts | 0.735 · 0.680 · 3.1 | 0.781 · 0.863 · 4.7 | 0.655 · 0.641 · 3.1 (lexopt) | **1.12** | **1.06** | 1.01 |

### process, on EPYC 9V74

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 2,000 runs one after another | 0.865 · 0.886 · 2.7 | 0.956 · 0.998 · 7.7 | 0.851 · 0.871 · 2.7 | 1.02 | 1.02 | 0.99 |
| 2,000 outputs one after another | 1.334 · 1.386 · 2.8 | 1.495 · 1.659 · 8.2 | 1.322 · 1.359 · 3.0 | 1.01 | 1.02 | 0.95 |
| 8,000 outputs of 8 tasks | 1.947 · 7.289 · 3.3 | 2.132 · 8.014 · 8.6 | 1.852 · 7.122 · 3.4 | 1.05 | 1.02 | 0.97 |
| 8 GB read from a pipe | 3.753 · 5.941 · 2.5 | 2.450 · 4.900 · 2.5 | 3.605 · 5.796 · 2.7 | **1.53** | **1.21** | 1.01 |
| 4 GB through a pipe and back | 1.208 · 3.119 · 2.6 | 2.135 · 3.193 · 2.6 | 1.215 · 3.071 · 3.0 | 0.99 | 1.02 | 1.01 |
| 1,000 pipelines of three programs | 1.092 · 2.369 · 2.7 | 1.260 · 2.693 · 8.4 | 1.070 · 2.337 · 3.0 | 1.02 | 1.01 | 0.94 |
| 2,000 runs with a limit none of them meets | 1.444 · 1.372 · 2.9 | 1.575 · 1.611 · 8.3 | 1.471 · 1.411 · 3.2 | 0.98 | 0.97 | 0.95 |

### The program `mirror`, on Xeon 6975P

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| a site of 49,500 files, two versions | 0.835 · 0.810 · 26.2 | 1.059 · 1.092 · 41.1 | 0.842 · 0.818 · 26.9 | 0.99 | 0.99 | 0.98 |

### The program `runner`, on Xeon 6975P

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 2,000 jobs of a build, 8 at once | 0.375 · 1.360 · 4.6 | 0.418 · 1.563 · 10.7 | 0.388 · 1.463 · 5.4 | 0.97 | 0.93 | 0.86 |

## x86-64 2, the first input


### files, on EPYC 7763

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 50,000 files of 1 to 16 KB, read whole | 0.292 · 0.291 · 8.6 | 0.610 · 0.911 · 14.3 | 0.324 · 0.324 · 10.0 | 0.90 | 0.90 | 0.87 |
| 10,000 files of 4 KB, written whole | 0.237 · 0.237 · 2.4 | 0.295 · 0.308 · 7.5 | 0.234 · 0.234 · 2.7 | 1.01 | 1.01 | 0.91 |
| 1 GB of a log, read by its lines | 0.386 · 0.386 · 2.5 | 0.260 · 0.263 · 2.3 | 0.789 · 0.789 · 2.5 | **1.48** | **1.47** | **1.11** |
| 10,000,000 lines written | 0.351 · 0.350 · 2.7 | 0.449 · 0.452 · 2.7 | 0.709 · 0.708 · 2.7 | 0.78 | 0.77 | 1.05 |
| 1 GB of a log, its errors printed | 0.624 · 0.624 · 2.5 | 0.582 · 0.585 · 2.3 | 0.950 · 0.950 · 2.8 | **1.07** | **1.07** | **1.08** |
| 100,000 places of 4 KB in 1 GB | 0.117 · 0.117 · 2.4 | 0.124 · 0.127 · 2.3 | 0.107 · 0.107 · 2.6 | **1.09** | **1.09** | 1.05 |
| 20 files of 10 MB, copied | 0.066 · 0.066 · 2.6 | 0.064 · 0.065 · 2.3 | 0.062 · 0.062 · 2.7 | **1.06** | **1.06** | **1.11** |
| one folder of 100,000 names, 8 times | 0.365 · 0.365 · 14.9 | 0.679 · 0.831 · 26.2 | 0.460 · 0.460 · 11.6 | 0.79 | 0.79 | **1.29** |
| 10,000 folders and 100,000 files, walked | 0.352 · 0.352 · 2.7 | 0.448 · 0.465 · 7.7 | 0.354 · 0.354 · 2.7 | 0.99 | 0.99 | 1.00 |
| the sizes of 50,000 files, 4 times | 0.384 · 0.384 · 8.6 | 0.442 · 0.473 · 10.2 | 0.393 · 0.393 · 10.0 | 0.98 | 0.98 | 0.87 |
| 1,000 folders three deep, made and deleted | 0.236 · 0.234 · 2.6 | 0.246 · 0.252 · 4.4 | 0.220 · 0.219 · 2.6 | **1.07** | **1.07** | 0.98 |
| a file of 1 KB saved 4,000 times | 0.593 · 0.363 · 2.4 | 0.644 · 0.434 · 6.5 | 0.571 · 0.356 · 2.5 | 1.04 | 1.02 | 0.96 |
| 50,000 files, opened inside a root | 0.319 · 0.319 · 5.2 | 0.979 · 1.500 · 12.7 | 0.321 · 0.321 · 5.6 | 0.99 | 0.99 | 0.92 |
| 50,000 files, read by 64 tasks | 0.308 · 0.308 · 10.1 | 0.404 · 1.279 · 22.9 | 0.432 · 1.556 · 18.6 | 0.76 | 0.24 | 0.54 |

### path, on EPYC 9V74

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 5,000,000 paths built and taken apart | 0.378 · 0.378 · 2.4 | 1.048 · 1.077 · 7.7 | 0.757 · 0.757 · 2.1 | 0.50 | 0.50 | **1.12** |
| the same, each part joined into a new text | 0.498 · 0.498 · 2.5 | 1.630 · 1.672 · 7.9 | 0.966 · 0.966 · 2.1 | 0.52 | 0.52 | **1.18** |
| 10,000,000 names from outside | 0.563 · 0.562 · 2.5 | 1.174 · 1.214 · 7.7 | 0.620 · 0.620 · 2.2 | 0.91 | 0.91 | **1.13** |

### environment, on EPYC 9V74

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| a variable read 5,000,000 times | 0.694 · 0.694 · 2.3 | 0.160 · 0.161 · 2.0 | 0.622 · 0.622 · 1.9 | **4.34** | **4.31** | **1.22** |

### command_line, on EPYC 9V74

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| a usual command line, 1,000 starts | 0.847 · 0.752 · 2.0 | 1.798 · 2.100 · 4.1 | 0.652 · 0.600 · 2.1 (lexopt) | **1.30** | **1.25** | 0.96 |
| 10,000 words, 300 starts | 1.245 · 1.165 · 3.1 | 1.248 · 1.349 · 4.8 | 1.066 · 1.045 · 3.1 (lexopt) | **1.17** | **1.11** | 1.01 |

### process, on Xeon 6973P

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 2,000 runs one after another | 0.628 · 0.633 · 2.7 | 0.684 · 0.699 · 7.7 | 0.616 · 0.619 · 3.1 | 1.02 | 1.02 | 0.99 |
| 2,000 outputs one after another | 0.894 · 0.919 · 2.7 | 1.016 · 1.122 · 8.2 | 0.887 · 0.900 · 2.9 | 1.01 | 1.02 | 0.95 |
| 8,000 outputs of 8 tasks | 1.365 · 4.965 · 3.3 | 1.492 · 5.607 · 8.7 | 1.290 · 4.897 · 3.6 | **1.06** | 1.01 | 0.98 |
| 8 GB read from a pipe | 3.371 · 6.655 · 2.5 | 3.455 · 6.892 · 2.5 | 3.402 · 6.663 · 2.7 | 0.99 | 1.00 | 0.99 |
| 4 GB through a pipe and back | 1.592 · 3.223 · 2.5 | 1.806 · 2.466 · 2.5 | 1.596 · 3.314 · 3.1 | 1.00 | **1.31** | 0.99 |
| 1,000 pipelines of three programs | 0.817 · 1.721 · 2.7 | 0.924 · 1.971 · 8.5 | 0.794 · 1.685 · 2.9 | 1.03 | 1.02 | 0.94 |
| 2,000 runs with a limit none of them meets | 1.081 · 0.982 · 2.9 | 1.235 · 1.216 · 8.1 | 1.124 · 1.024 · 3.1 | 0.96 | 0.96 | 0.96 |

### The program `mirror`, on EPYC 9V45

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| a site of 49,500 files, two versions | 1.696 · 1.115 · 26.2 | 2.033 · 1.472 · 41.9 | 1.729 · 1.145 · 27.1 | 0.98 | 0.97 | 0.98 |

### The program `runner`, on EPYC 9V45

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 2,000 jobs of a build, 8 at once | 0.452 · 1.651 · 4.6 | 0.488 · 1.815 · 10.7 | 0.449 · 1.697 · 5.3 | 1.01 | 0.97 | 0.87 |

## Arm 1, the first input


### files, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 50,000 files of 1 to 16 KB, read whole | 0.233 · 0.233 · 8.5 | 0.536 · 0.730 · 12.9 | 0.253 · 0.253 · 9.4 | 0.92 | 0.92 | 0.90 |
| 10,000 files of 4 KB, written whole | 0.103 · 0.103 · 2.0 | 0.141 · 0.146 · 7.4 | 0.104 · 0.104 · 2.2 | 0.99 | 0.99 | 1.00 |
| 1 GB of a log, read by its lines | 0.476 · 0.476 · 2.2 | 0.293 · 0.295 · 2.2 | 0.639 · 0.639 · 2.0 | **1.62** | **1.62** | **1.06** |
| 10,000,000 lines written | 0.262 · 0.262 · 2.3 | 0.356 · 0.357 · 2.6 | 0.515 · 0.515 · 2.0 | 0.74 | 0.73 | **1.14** |
| 1 GB of a log, its errors printed | 0.762 · 0.762 · 2.2 | 0.561 · 0.563 · 2.2 | 0.770 · 0.770 · 2.1 | **1.36** | **1.35** | 1.00 |
| 100,000 places of 4 KB in 1 GB | 0.138 · 0.138 · 2.0 | 0.146 · 0.147 · 2.2 | 0.135 · 0.135 · 2.1 | 1.02 | 1.02 | 0.95 |
| 20 files of 10 MB, copied | 0.046 · 0.046 · 2.2 | 0.047 · 0.047 · 2.2 | 0.047 · 0.047 · 2.2 | 0.99 | 0.99 | **1.06** |
| one folder of 100,000 names, 8 times | 0.233 · 0.233 · 14.6 | 0.521 · 0.598 · 24.9 | 0.314 · 0.313 · 11.1 | 0.74 | 0.74 | **1.31** |
| 10,000 folders and 100,000 files, walked | 0.233 · 0.233 · 2.3 | 0.313 · 0.322 · 7.7 | 0.234 · 0.234 · 2.0 | 1.00 | 1.00 | **1.14** |
| the sizes of 50,000 files, 4 times | 0.211 · 0.211 · 8.5 | 0.252 · 0.268 · 10.2 | 0.225 · 0.225 · 9.5 | 0.94 | 0.94 | 0.90 |
| 1,000 folders three deep, made and deleted | 0.147 · 0.145 · 2.2 | 0.179 · 0.179 · 4.3 | 0.143 · 0.141 · 2.2 | 1.03 | 1.03 | **1.06** |
| a file of 1 KB saved 4,000 times | 0.313 · 0.168 · 2.2 | 0.364 · 0.233 · 6.3 | 0.305 · 0.162 · 2.0 | 1.02 | 1.04 | **1.09** |
| 50,000 files, opened inside a root | 0.251 · 0.251 · 4.9 | 0.757 · 1.036 · 13.0 | 0.251 · 0.250 · 5.1 | 1.00 | 1.00 | 0.96 |
| 50,000 files, read by 64 tasks | 0.274 · 0.274 · 9.9 | 0.336 · 1.022 · 28.6 | 0.305 · 1.075 · 17.4 | 0.90 | 0.27 | 0.57 |

### path, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 5,000,000 paths built and taken apart | 0.373 · 0.373 · 2.0 | 1.040 · 1.064 · 7.7 | 0.741 · 0.741 · 1.6 | 0.50 | 0.50 | **1.23** |
| the same, each part joined into a new text | 0.474 · 0.474 · 2.1 | 1.696 · 1.731 · 8.0 | 1.059 · 1.059 · 1.5 | 0.45 | 0.45 | **1.42** |
| 10,000,000 names from outside | 0.859 · 0.859 · 2.1 | 1.430 · 1.475 · 7.8 | 0.865 · 0.865 · 1.6 | 0.99 | 0.99 | **1.26** |

### environment, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| a variable read 5,000,000 times | 0.568 · 0.568 · 1.9 | 0.195 · 0.195 · 1.8 | 0.533 · 0.533 · 1.5 | **2.91** | **2.91** | **1.23** |

### command_line, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| a usual command line, 1,000 starts | 0.890 · 0.790 · 1.7 | 1.894 · 2.199 · 3.4 | 0.740 · 0.690 · 1.5 (lexopt) | **1.20** | **1.14** | **1.17** |
| 10,000 words, 300 starts | 0.662 · 0.581 · 2.7 | 0.817 · 0.914 · 4.1 | 0.633 · 0.615 · 2.6 (lexopt) | 1.05 | 0.94 | **1.06** |

### process, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 2,000 runs one after another | 1.031 · 1.045 · 2.3 | 1.113 · 1.143 · 7.7 | 0.992 · 1.007 · 2.1 | 1.04 | 1.04 | **1.10** |
| 2,000 outputs one after another | 1.538 · 1.595 · 2.5 | 1.639 · 1.834 · 8.0 | 1.512 · 1.548 · 2.2 | 1.02 | 1.03 | **1.18** |
| 8,000 outputs of 8 tasks | 1.858 · 6.715 · 3.0 | 2.048 · 7.302 · 8.6 | 1.737 · 6.443 · 2.6 | **1.07** | 1.04 | **1.15** |
| 8 GB read from a pipe | 3.748 · 7.228 · 2.2 | 3.741 · 7.477 · 2.4 | 3.710 · 7.167 · 2.1 | 1.01 | 1.01 | **1.13** |
| 4 GB through a pipe and back | 1.500 · 3.344 · 2.4 | 2.396 · 3.303 · 2.4 | 1.467 · 3.238 · 2.1 | 1.02 | 1.03 | **1.21** |
| 1,000 pipelines of three programs | 1.136 · 2.251 · 2.4 | 1.285 · 2.513 · 8.2 | 1.103 · 2.200 · 2.1 | 1.03 | 1.02 | **1.17** |
| 2,000 runs with a limit none of them meets | 1.610 · 1.533 · 2.6 | 1.675 · 1.697 · 8.1 | 1.610 · 1.537 · 2.3 | 1.00 | 1.00 | **1.13** |

### The program `mirror`, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| a site of 49,500 files, two versions | 1.408 · 1.125 · 25.8 | 1.852 · 1.592 · 40.4 | 1.456 · 1.169 · 26.2 | 0.97 | 0.96 | 0.98 |

### The program `runner`, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 2,000 jobs of a build, 8 at once | 0.501 · 1.775 · 4.4 | 0.538 · 1.945 · 10.4 | 0.495 · 1.813 · 4.2 | 1.01 | 0.98 | 1.03 |

## Arm 2, the first input


### files, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 50,000 files of 1 to 16 KB, read whole | 0.233 · 0.233 · 8.5 | 0.535 · 0.737 · 12.6 | 0.251 · 0.251 · 9.4 | 0.93 | 0.93 | 0.90 |
| 10,000 files of 4 KB, written whole | 0.105 · 0.104 · 2.0 | 0.143 · 0.148 · 7.4 | 0.105 · 0.105 · 2.1 | 1.00 | 1.00 | 0.98 |
| 1 GB of a log, read by its lines | 0.477 · 0.477 · 2.2 | 0.292 · 0.293 · 2.2 | 0.637 · 0.637 · 2.0 | **1.64** | **1.63** | **1.06** |
| 10,000,000 lines written | 0.264 · 0.264 · 2.3 | 0.356 · 0.358 · 2.7 | 0.515 · 0.515 · 2.0 | 0.74 | 0.74 | **1.12** |
| 1 GB of a log, its errors printed | 0.760 · 0.760 · 2.2 | 0.559 · 0.561 · 2.2 | 0.766 · 0.766 · 2.1 | **1.36** | **1.35** | 1.03 |
| 100,000 places of 4 KB in 1 GB | 0.138 · 0.138 · 2.0 | 0.146 · 0.147 · 2.2 | 0.133 · 0.133 · 2.1 | 1.03 | 1.04 | 0.96 |
| 20 files of 10 MB, copied | 0.046 · 0.046 · 2.2 | 0.047 · 0.047 · 2.2 | 0.046 · 0.046 · 2.0 | 1.00 | 0.99 | **1.09** |
| one folder of 100,000 names, 8 times | 0.226 · 0.226 · 14.6 | 0.513 · 0.587 · 24.4 | 0.313 · 0.312 · 11.1 | 0.72 | 0.72 | **1.32** |
| 10,000 folders and 100,000 files, walked | 0.232 · 0.232 · 2.3 | 0.312 · 0.321 · 7.7 | 0.231 · 0.231 · 2.0 | 1.00 | 1.00 | **1.14** |
| the sizes of 50,000 files, 4 times | 0.211 · 0.210 · 8.5 | 0.252 · 0.268 · 10.0 | 0.225 · 0.225 · 9.4 | 0.94 | 0.94 | 0.90 |
| 1,000 folders three deep, made and deleted | 0.148 · 0.146 · 2.2 | 0.170 · 0.170 · 4.3 | 0.143 · 0.142 · 2.1 | 1.03 | 1.03 | **1.06** |
| a file of 1 KB saved 4,000 times | 0.376 · 0.172 · 2.1 | 0.434 · 0.238 · 6.3 | 0.368 · 0.171 · 2.0 | 1.02 | 1.01 | **1.09** |
| 50,000 files, opened inside a root | 0.250 · 0.250 · 4.9 | 0.751 · 1.032 · 12.8 | 0.251 · 0.250 · 5.1 | 1.00 | 1.00 | 0.96 |
| 50,000 files, read by 64 tasks | 0.274 · 0.274 · 10.0 | 0.336 · 1.020 · 32.5 | 0.301 · 1.081 · 17.5 | 0.91 | 0.27 | 0.57 |

### path, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 5,000,000 paths built and taken apart | 0.373 · 0.373 · 2.0 | 1.029 · 1.053 · 7.7 | 0.742 · 0.741 · 1.6 | 0.50 | 0.50 | **1.23** |
| the same, each part joined into a new text | 0.471 · 0.471 · 2.0 | 1.684 · 1.721 · 8.0 | 1.058 · 1.058 · 1.5 | 0.45 | 0.45 | **1.39** |
| 10,000,000 names from outside | 0.859 · 0.858 · 2.1 | 1.424 · 1.468 · 7.9 | 0.868 · 0.867 · 1.7 | 0.99 | 0.99 | **1.26** |

### environment, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| a variable read 5,000,000 times | 0.567 · 0.567 · 1.9 | 0.193 · 0.193 · 1.9 | 0.532 · 0.532 · 1.5 | **2.94** | **2.93** | **1.24** |

### command_line, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| a usual command line, 1,000 starts | 0.962 · 0.850 · 1.7 | 2.044 · 2.358 · 3.4 | 0.782 · 0.728 · 1.5 (lexopt) | **1.23** | **1.17** | **1.17** |
| 10,000 words, 300 starts | 0.735 · 0.646 · 2.7 | 0.914 · 1.013 · 4.1 | 0.686 · 0.666 · 2.6 (lexopt) | **1.07** | 0.97 | **1.06** |

### process, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 2,000 runs one after another | 0.970 · 0.986 · 2.4 | 1.050 · 1.083 · 7.7 | 0.944 · 0.961 · 2.1 | 1.03 | 1.03 | **1.12** |
| 2,000 outputs one after another | 1.402 · 1.449 · 2.5 | 1.461 · 1.631 · 8.0 | 1.364 · 1.395 · 2.2 | 1.03 | 1.04 | **1.20** |
| 8,000 outputs of 8 tasks | 1.774 · 6.421 · 3.0 | 1.901 · 6.908 · 8.5 | 1.652 · 6.141 · 2.6 | **1.07** | 1.05 | **1.15** |
| 8 GB read from a pipe | 3.591 · 6.704 · 2.2 | 3.573 · 7.142 · 2.4 | 3.555 · 6.794 · 2.1 | 1.01 | 1.00 | **1.13** |
| 4 GB through a pipe and back | 1.444 · 3.222 · 2.4 | 2.316 · 3.200 · 2.4 | 1.423 · 3.150 · 2.0 | 1.02 | 1.02 | **1.19** |
| 1,000 pipelines of three programs | 1.084 · 2.179 · 2.5 | 1.213 · 2.412 · 8.2 | 1.047 · 2.132 · 2.1 | 1.04 | 1.02 | **1.18** |
| 2,000 runs with a limit none of them meets | 1.514 · 1.435 · 2.5 | 1.560 · 1.576 · 8.0 | 1.529 · 1.455 · 2.2 | 0.99 | 0.99 | **1.12** |

### The program `mirror`, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| a site of 49,500 files, two versions | 1.423 · 1.145 · 25.8 | 1.854 · 1.610 · 41.5 | 1.475 · 1.196 · 26.2 | 0.97 | 0.96 | 0.98 |

### The program `runner`, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 2,000 jobs of a build, 8 at once | 0.508 · 1.822 · 4.4 | 0.547 · 1.981 · 10.3 | 0.503 · 1.841 · 4.6 | 1.01 | 0.99 | 1.00 |

## Mac, M3 Max, the first input


### files, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 50,000 files of 1 to 16 KB, read whole | 1.131 · 1.129 · 9.5 | 1.238 · 1.324 · 19.3 | 1.128 · 1.126 · 13.9 | 1.00 | 1.00 | 0.68 |
| 10,000 files of 4 KB, written whole | 0.610 · 0.602 · 2.2 | 0.655 · 0.660 · 10.4 | 0.613 · 0.606 · 2.1 | 1.00 | 1.00 | **1.06** |
| 1 GB of a log, read by its lines | 0.314 · 0.312 · 2.3 | 0.209 · 0.207 · 4.7 | 0.511 · 0.509 · 2.1 | **1.50** | **1.50** | **1.10** |
| 10,000,000 lines written | 0.229 · 0.211 · 2.6 | 0.257 · 0.239 · 5.1 | 0.440 · 0.426 · 2.1 | 0.89 | 0.88 | **1.24** |
| 1 GB of a log, its errors printed | 0.444 · 0.442 · 2.4 | 0.436 · 0.435 · 4.6 | 0.589 · 0.587 · 2.2 | 1.02 | 1.02 | **1.09** |
| 100,000 places of 4 KB in 1 GB | 0.082 · 0.080 · 2.3 | 0.084 · 0.083 · 4.6 | 0.079 · 0.078 · 2.0 | 1.03 | 1.03 | **1.12** |
| 20 files of 10 MB, copied | 0.006 · 0.005 · 2.3 | 0.074 · 0.068 · 5.3 | 0.006 · 0.004 · 2.1 | **1.11** | **1.11** | **1.09** |
| one folder of 100,000 names, 8 times | 0.286 · 0.284 · 12.3 | 0.441 · 0.478 · 28.8 | 0.317 · 0.315 · 10.4 | 0.90 | 0.90 | **1.18** |
| 10,000 folders and 100,000 files, walked | 0.464 · 0.462 · 2.6 | 0.534 · 0.539 · 10.6 | 0.454 · 0.452 · 2.3 | 1.02 | 1.02 | **1.14** |
| the sizes of 50,000 files, 4 times | 0.349 · 0.347 · 9.4 | 0.377 · 0.384 · 18.5 | 0.354 · 0.352 · 13.6 | 0.99 | 0.99 | 0.69 |
| 1,000 folders three deep, made and deleted | 0.431 · 0.428 · 2.3 | 0.451 · 0.455 · 9.3 | 0.432 · 0.430 · 2.2 | 1.00 | 1.00 | 1.04 |
| a file of 1 KB saved 4,000 times | 0.534 · 0.530 · 2.2 | 0.586 · 0.612 · 9.3 | 0.532 · 0.530 · 2.1 | 1.00 | 1.00 | **1.08** |
| 50,000 files, opened inside a root | 1.077 · 1.075 · 6.4 | 1.759 · 2.016 · 11.4 | 1.620 · 1.618 · 5.1 | 0.66 | 0.66 | **1.26** |
| 50,000 files, read by 64 tasks | 0.906 · 10.567 · 179.9 | 0.729 · 9.516 · 30.8 | 0.791 · 10.323 · 28.8 | **1.24** | **1.11** | **6.25** |

### path, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 5,000,000 paths built and taken apart | 0.405 · 0.402 · 2.2 | 0.757 · 0.766 · 10.9 | 0.693 · 0.691 · 2.0 | 0.58 | 0.58 | **1.11** |
| the same, each part joined into a new text | 0.461 · 0.459 · 2.3 | 1.133 · 1.147 · 11.3 | 1.042 · 1.040 · 2.1 | 0.44 | 0.44 | **1.08** |
| 10,000,000 names from outside | 0.476 · 0.474 · 2.4 | 0.991 · 1.012 · 11.1 | 0.956 · 0.954 · 2.2 | 0.50 | 0.50 | **1.11** |

### environment, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| a variable read 5,000,000 times | 0.558 · 0.556 · 2.1 | 0.078 · 0.077 · 4.5 | 0.518 · 0.516 · 1.9 | **7.12** | **7.25** | **1.11** |

### command_line, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| a usual command line, 1,000 starts | 2.125 · 1.325 · 2.3 | 2.483 · 1.776 · 4.8 | 2.005 · 1.275 · 2.2 | **1.06** | 1.05 | **1.21** |
| 10,000 words, 300 starts | 0.850 · 0.538 · 3.5 | 0.930 · 0.642 · 5.5 | 0.857 · 0.551 · 3.1 (lexopt) | 0.99 | 0.98 | **1.15** |

### process, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 2,000 runs one after another | 1.550 · 1.390 · 2.4 | 3.205 · 2.443 · 10.4 | 1.515 · 1.364 · 2.2 | 1.02 | 1.02 | **1.13** |
| 2,000 outputs one after another | 1.615 · 1.452 · 2.6 | 3.327 · 2.638 · 11.0 | 1.681 · 1.516 · 2.2 | 0.96 | 0.96 | **1.18** |
| 8,000 outputs of 8 tasks | 1.112 · 7.933 · 4.9 | 5.373 · 15.684 · 13.8 | 1.142 · 8.206 · 2.6 | 0.97 | 0.97 | **1.92** |
| 8 GB read from a pipe | 1.263 · 1.756 · 2.5 | 1.660 · 2.323 · 4.8 | 1.620 · 2.081 · 2.3 | 0.78 | 0.84 | **1.14** |
| 4 GB through a pipe and back | 0.942 · 1.540 · 2.6 | 1.046 · 2.581 · 5.0 | 0.961 · 1.542 · 2.3 | 0.98 | 1.00 | **1.20** |
| 1,000 pipelines of three programs | 1.233 · 2.458 · 2.5 | 3.755 · 4.148 · 11.3 | 1.238 · 2.472 · 2.3 | 1.00 | 0.99 | **1.14** |
| 2,000 runs with a limit none of them meets | 1.655 · 1.468 · 2.9 | 3.314 · 2.588 · 11.1 | 1.729 · 1.550 · 2.5 | 0.96 | 0.95 | **1.19** |

### The program `mirror`, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| a site of 49,500 files, two versions | 4.624 · 4.562 · 26.2 | 4.868 · 4.857 · 51.8 | 4.877 · 4.758 · 30.1 | 0.95 | 0.96 | 0.87 |

### The program `runner`, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 2,000 jobs of a build, 8 at once | 0.373 · 2.414 · 5.3 | 1.393 · 4.263 · 13.5 | 0.375 · 2.630 · 4.9 | 1.00 | 0.92 | **1.12** |

## x86-64 1, the second input


### files, on EPYC 9V45

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 4 files of 50 MB in many writings, read whole | 0.111 · 0.111 · 50.6 | 0.143 · 0.217 · 99.0 | 1.674 · 1.674 · 50.4 | 0.78 | 0.51 | 1.00 |
| 10 files of 10 MB, written whole | 0.035 · 0.035 · 13.8 | 0.057 · 0.069 · 41.4 | 0.034 · 0.034 · 12.2 | 1.02 | 1.02 | **1.14** |
| 50 MB of short lines, read | 0.333 · 0.332 · 2.6 | 0.230 · 0.231 · 2.4 | 0.634 · 0.634 · 2.6 | **1.45** | **1.44** | **1.08** |
| 300,000 lines of 1 KB written | 0.100 · 0.100 · 2.7 | 0.078 · 0.079 · 6.4 | 0.105 · 0.105 · 2.6 | **1.29** | **1.26** | 1.05 |
| 50 MB of short lines, every one printed | 0.161 · 0.161 · 2.5 | 0.105 · 0.105 · 2.3 | 0.202 · 0.201 · 2.7 | **1.54** | **1.53** | **1.08** |
| 1,000,000 places of 64 bytes, one behind the other | 0.043 · 0.043 · 2.6 | 0.601 · 0.609 · 2.2 | 0.487 · 0.487 · 2.8 | 0.09 | 0.09 | **1.20** |
| 5,000 files from deep folders, copied | 0.205 · 0.203 · 3.7 | 0.220 · 0.224 · 6.2 | 0.210 · 0.209 · 4.0 | 0.98 | 0.97 | 0.94 |
| 5,000 folders of 20 names | 0.118 · 0.118 · 5.5 | 0.130 · 0.134 · 7.6 | 0.123 · 0.123 · 3.1 | 0.96 | 0.96 | **1.76** |
| 8,000 files in folders ten deep, walked | 0.224 · 0.224 · 2.7 | 0.264 · 0.273 · 7.9 | 0.201 · 0.201 · 2.9 | **1.12** | **1.12** | 0.94 |
| the sizes of 50,000 files, half of them not there | 0.274 · 0.273 · 9.5 | 0.311 · 0.329 · 11.9 | 0.271 · 0.271 · 10.9 | 1.01 | 1.01 | 0.88 |
| 60 folders a hundred deep, made and deleted | 0.340 · 0.310 · 3.0 | 0.322 · 0.293 · 7.0 | 0.309 · 0.276 · 3.1 | **1.10** | **1.12** | 0.96 |
| a file of 1 MB saved 200 times | 0.698 · 0.061 · 3.4 | 0.699 · 0.118 · 7.9 | 0.698 · 0.061 · 3.4 | 1.00 | 1.02 | 1.00 |
| 5,000 files eight deep, opened inside a root | 0.275 · 0.275 · 5.5 | 1.352 · 1.429 · 17.6 | 0.279 · 0.278 · 3.2 | 0.99 | 0.99 | **1.69** |
| 200 files of 1 MB, read by 8 tasks | 0.049 · 0.104 · 14.5 | 0.152 · 0.359 · 39.1 | 0.063 · 0.196 · 47.7 | 0.77 | 0.53 | 0.37 |

### path, on EPYC 9V45

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 1,000,000 deep paths past ASCII, built and taken apart | 0.133 · 0.133 · 2.5 | 0.727 · 0.758 · 8.1 | 0.198 · 0.198 · 2.1 | 0.67 | 0.67 | **1.19** |
| the same, each part joined into a new text | 0.196 · 0.196 · 2.5 | 2.606 · 2.755 · 8.4 | 0.580 · 0.580 · 2.2 | 0.34 | 0.34 | **1.12** |
| 2,000,000 deep names from outside | 0.780 · 0.780 · 3.0 | 0.873 · 0.919 · 8.1 | 0.424 · 0.424 · 2.5 | **1.84** | **1.84** | **1.21** |

### environment, on EPYC 9V45

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| a variable of 4 KB among a thousand, read 1,000,000 times | 0.505 · 0.505 · 2.5 | 0.024 · 0.025 · 2.3 | 0.504 · 0.504 · 2.0 | **20.73** | **20.31** | **1.21** |

### command_line, on EPYC 9V45

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| the usual command line with an option misspelled, 1,000 starts | 0.667 · 0.600 · 2.0 | 1.514 · 1.730 · 4.1 | 0.567 · 0.527 · 2.1 (lexopt) | **1.18** | **1.14** | 0.96 |
| 10,000 patterns given one by one, 300 starts | 1.468 · 1.412 · 5.5 | 1.682 · 1.778 · 6.3 | 1.339 · 1.322 · 3.6 (lexopt) | **1.10** | **1.07** | **1.54** |

### process, on EPYC 9V74

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 2,000 runs by a program that holds 1 GB | 0.938 · 0.959 · 1026.8 | 1.459 · 1.908 · 1070.5 | 1.359 · 1.379 · 1027.7 | 0.69 | 0.70 | 1.00 |
| 1,000 outputs of 1 MB in many writings | 1.288 · 1.361 · 4.0 | 2.349 · 3.692 · 14.1 | 3.063 · 3.209 · 4.1 | 0.55 | 0.42 | 1.01 |
| 8,000 outputs of 64 tasks | 1.846 · 7.186 · 3.7 | 2.103 · 7.986 · 9.2 | 1.819 · 7.092 · 3.6 | 1.01 | 1.01 | 1.01 |
| 1 GB of a log, read by its lines from a pipe | 0.484 · 0.710 · 2.5 | 0.503 · 0.749 · 2.5 | 0.780 · 1.045 · 2.7 | 0.96 | 0.95 | 1.01 |
| 4 GB through a pipe and back, 4 KB at a time | 1.787 · 4.353 · 2.7 | 2.247 · 3.344 · 2.6 | 1.306 · 3.476 · 2.8 | **1.37** | **1.30** | **1.06** |
| 4 times 1 GB through three programs | 1.560 · 4.120 · 2.6 | 2.334 · 7.389 · 2.8 | 1.549 · 4.103 · 2.9 | 1.01 | 1.00 | 0.94 |
| 300 runs stopped by a limit of 10 ms | 3.062 · 0.235 · 2.8 | 3.098 · 0.338 · 7.1 | 3.414 · 0.242 · 3.0 | 0.99 | 0.97 | 0.91 |

### The program `mirror`, on Xeon 6975P

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 40 films of 12.5 MB, one of them another, two versions | 0.634 · 0.633 · 2.7 | 0.635 · 0.638 · 4.8 | 0.632 · 0.632 · 2.7 | 1.00 | 1.00 | 1.02 |

### The program `runner`, on Xeon 6975P

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 400 suites that write 1 MB, one in four failing, 8 at once | 0.086 · 0.273 · 3.5 | 0.082 · 0.300 · 9.9 | 0.076 · 0.283 · 4.1 | **1.13** | 0.96 | 0.86 |

## x86-64 2, the second input


### files, on EPYC 9V45

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 4 files of 50 MB in many writings, read whole | 0.105 · 0.105 · 50.5 | 0.138 · 0.206 · 99.0 | 1.593 · 1.593 · 50.3 | 0.76 | 0.51 | 1.00 |
| 10 files of 10 MB, written whole | 0.032 · 0.032 · 13.8 | 0.053 · 0.065 · 41.2 | 0.031 · 0.031 · 12.1 | 1.03 | 1.03 | **1.15** |
| 50 MB of short lines, read | 0.326 · 0.326 · 2.6 | 0.220 · 0.221 · 2.4 | 0.614 · 0.614 · 2.7 | **1.48** | **1.48** | **1.08** |
| 300,000 lines of 1 KB written | 0.095 · 0.095 · 2.7 | 0.073 · 0.074 · 6.3 | 0.099 · 0.099 · 2.6 | **1.30** | **1.28** | 1.03 |
| 50 MB of short lines, every one printed | 0.153 · 0.153 · 2.5 | 0.100 · 0.101 · 2.2 | 0.193 · 0.192 · 2.7 | **1.53** | **1.52** | **1.11** |
| 1,000,000 places of 64 bytes, one behind the other | 0.041 · 0.041 · 2.6 | 0.568 · 0.575 · 2.2 | 0.471 · 0.471 · 2.8 | 0.09 | 0.09 | **1.20** |
| 5,000 files from deep folders, copied | 0.195 · 0.193 · 3.7 | 0.205 · 0.208 · 6.3 | 0.196 · 0.195 · 4.0 | 0.99 | 0.99 | 0.93 |
| 5,000 folders of 20 names | 0.110 · 0.110 · 5.5 | 0.117 · 0.122 · 7.5 | 0.114 · 0.114 · 3.2 | 0.96 | 0.96 | **1.70** |
| 8,000 files in folders ten deep, walked | 0.206 · 0.206 · 2.7 | 0.238 · 0.246 · 8.0 | 0.185 · 0.185 · 2.9 | **1.11** | **1.11** | 0.93 |
| the sizes of 50,000 files, half of them not there | 0.253 · 0.252 · 9.5 | 0.284 · 0.300 · 11.7 | 0.245 · 0.245 · 10.9 | 1.03 | 1.03 | 0.89 |
| 60 folders a hundred deep, made and deleted | 0.320 · 0.289 · 3.0 | 0.295 · 0.275 · 6.9 | 0.291 · 0.258 · 3.1 | **1.10** | **1.12** | 0.96 |
| a file of 1 MB saved 200 times | 0.698 · 0.058 · 3.4 | 0.696 · 0.099 · 7.9 | 0.696 · 0.057 · 3.5 | 1.00 | 1.03 | 1.00 |
| 5,000 files eight deep, opened inside a root | 0.278 · 0.277 · 5.5 | 1.327 · 1.405 · 19.1 | 0.278 · 0.278 · 3.4 | 1.00 | 1.00 | **1.70** |
| 200 files of 1 MB, read by 8 tasks | 0.047 · 0.108 · 14.4 | 0.154 · 0.369 · 39.7 | 0.069 · 0.208 · 45.6 | 0.68 | 0.52 | 0.36 |

### path, on EPYC 7763

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 1,000,000 deep paths past ASCII, built and taken apart | 0.246 · 0.246 · 2.5 | 1.310 · 1.371 · 8.2 | 0.328 · 0.328 · 2.0 | 0.75 | 0.75 | **1.27** |
| the same, each part joined into a new text | 0.372 · 0.372 · 2.5 | 5.060 · 5.353 · 8.5 | 1.035 · 1.035 · 2.1 | 0.36 | 0.36 | **1.19** |
| 2,000,000 deep names from outside | 1.289 · 1.289 · 3.0 | 1.486 · 1.576 · 8.2 | 0.602 · 0.602 · 2.3 | **2.14** | **2.14** | **1.28** |

### environment, on EPYC 7763

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| a variable of 4 KB among a thousand, read 1,000,000 times | 1.127 · 1.127 · 2.5 | 0.041 · 0.042 · 2.3 | 0.986 · 0.985 · 1.9 | **27.58** | **27.11** | **1.27** |

### command_line, on EPYC 7763

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| the usual command line with an option misspelled, 1,000 starts | 0.991 · 0.893 · 1.9 | 2.256 · 2.704 · 4.0 | 0.794 · 0.725 · 2.0 (lexopt) | **1.25** | **1.23** | 0.95 |
| 10,000 patterns given one by one, 300 starts | 2.537 · 2.436 · 5.4 | 2.902 · 3.102 · 6.2 | 2.353 · 2.320 · 3.5 (lexopt) | **1.08** | 1.05 | **1.56** |

### process, on EPYC 9V74

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 2,000 runs by a program that holds 1 GB | 0.968 · 0.989 · 1026.8 | 1.494 · 1.954 · 1070.4 | 1.385 · 1.404 · 1027.7 | 0.70 | 0.70 | 1.00 |
| 1,000 outputs of 1 MB in many writings | 1.340 · 1.469 · 4.0 | 2.873 · 4.687 · 13.5 | 3.240 · 3.417 · 4.0 | 0.47 | 0.43 | 1.02 |
| 8,000 outputs of 64 tasks | 1.917 · 7.473 · 3.8 | 2.195 · 8.309 · 9.2 | 1.890 · 7.359 · 3.6 | 1.01 | 1.02 | **1.06** |
| 1 GB of a log, read by its lines from a pipe | 0.476 · 0.697 · 2.5 | 0.510 · 0.762 · 2.5 | 0.780 · 1.054 · 2.7 | 0.93 | 0.91 | 0.99 |
| 4 GB through a pipe and back, 4 KB at a time | 1.854 · 4.468 · 2.7 | 2.422 · 3.580 · 2.5 | 1.373 · 3.593 · 2.8 | **1.35** | **1.25** | **1.09** |
| 4 times 1 GB through three programs | 1.564 · 4.116 · 2.5 | 2.337 · 7.336 · 2.8 | 1.558 · 4.122 · 2.7 | 1.00 | 1.00 | 0.93 |
| 300 runs stopped by a limit of 10 ms | 3.067 · 0.274 · 2.7 | 3.110 · 0.390 · 7.0 | 3.436 · 0.281 · 3.2 | 0.99 | 0.98 | 0.91 |

### The program `mirror`, on EPYC 9V45

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 40 films of 12.5 MB, one of them another, two versions | 0.533 · 0.525 · 2.7 | 0.537 · 0.533 · 4.7 | 0.533 · 0.528 · 2.6 | 1.00 | 1.00 | 1.03 |

### The program `runner`, on EPYC 9V45

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 400 suites that write 1 MB, one in four failing, 8 at once | 0.097 · 0.311 · 3.5 | 0.093 · 0.332 · 9.9 | 0.086 · 0.316 · 4.0 | **1.12** | 0.99 | 0.88 |

## Arm 1, the second input


### files, on Neoverse V3

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 4 files of 50 MB in many writings, read whole | 0.268 · 0.267 · 50.2 | 0.153 · 0.214 · 146.5 | 1.448 · 1.448 · 49.7 | **1.75** | **1.25** | 1.01 |
| 10 files of 10 MB, written whole | 0.024 · 0.023 · 13.1 | 0.066 · 0.073 · 41.1 | 0.031 · 0.031 · 11.3 | 0.76 | 0.76 | **1.15** |
| 50 MB of short lines, read | 0.475 · 0.475 · 2.2 | 0.386 · 0.386 · 2.4 | 0.577 · 0.577 · 2.0 | **1.23** | **1.23** | **1.06** |
| 300,000 lines of 1 KB written | 0.061 · 0.061 · 2.3 | 0.052 · 0.053 · 6.7 | 0.068 · 0.068 · 2.1 | **1.18** | **1.16** | **1.13** |
| 50 MB of short lines, every one printed | 0.210 · 0.210 · 2.1 | 0.128 · 0.128 · 2.2 | 0.193 · 0.193 · 2.1 | **1.64** | **1.63** | 1.03 |
| 1,000,000 places of 64 bytes, one behind the other | 0.055 · 0.055 · 2.2 | 0.394 · 0.395 · 2.1 | 0.328 · 0.328 · 2.0 | 0.17 | 0.17 | **1.06** |
| 5,000 files from deep folders, copied | 0.086 · 0.086 · 3.3 | 0.103 · 0.104 · 6.2 | 0.090 · 0.090 · 3.2 | 0.95 | 0.95 | 1.01 |
| 5,000 folders of 20 names | 0.059 · 0.059 · 5.2 | 0.075 · 0.079 · 7.6 | 0.067 · 0.067 · 2.5 | 0.88 | 0.88 | **2.10** |
| 8,000 files in folders ten deep, walked | 0.104 · 0.104 · 2.3 | 0.171 · 0.178 · 7.9 | 0.095 · 0.095 · 2.2 | **1.10** | **1.10** | **1.06** |
| the sizes of 50,000 files, half of them not there | 0.119 · 0.119 · 9.2 | 0.154 · 0.170 · 11.6 | 0.117 · 0.117 · 10.1 | 1.02 | 1.02 | 0.90 |
| 60 folders a hundred deep, made and deleted | 0.178 · 0.144 · 2.5 | 0.172 · 0.135 · 6.6 | 0.160 · 0.124 · 2.5 | **1.11** | **1.16** | **1.08** |
| a file of 1 MB saved 200 times | 0.540 · 0.051 · 3.2 | 0.543 · 0.101 · 8.0 | 0.540 · 0.050 · 2.7 | 1.00 | 1.02 | **1.16** |
| 5,000 files eight deep, opened inside a root | 0.163 · 0.162 · 5.1 | 0.727 · 0.790 · 8.2 | 0.155 · 0.155 · 2.6 | 1.05 | 1.05 | **2.03** |
| 200 files of 1 MB, read by 8 tasks | 0.055 · 0.126 · 14.2 | 0.142 · 0.320 · 45.6 | 0.053 · 0.154 · 45.0 | 1.04 | 0.82 | 0.32 |

### path, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 1,000,000 deep paths past ASCII, built and taken apart | 0.207 · 0.207 · 2.1 | 1.265 · 1.310 · 8.1 | 0.290 · 0.290 · 1.6 | 0.71 | 0.71 | **1.31** |
| the same, each part joined into a new text | 0.318 · 0.318 · 2.1 | 4.861 · 5.079 · 8.3 | 1.007 · 1.007 · 1.7 | 0.32 | 0.32 | **1.22** |
| 2,000,000 deep names from outside | 1.175 · 1.175 · 2.6 | 1.515 · 1.586 · 8.3 | 0.499 · 0.499 · 2.0 | **2.36** | **2.36** | **1.28** |

### environment, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| a variable of 4 KB among a thousand, read 1,000,000 times | 0.832 · 0.832 · 2.0 | 0.042 · 0.042 · 2.1 | 0.719 · 0.718 · 1.8 | **19.87** | **19.77** | **1.22** |

### command_line, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| the usual command line with an option misspelled, 1,000 starts | 0.913 · 0.805 · 1.6 | 2.012 · 2.327 · 3.5 | 0.771 · 0.719 · 1.5 (lexopt) | **1.18** | **1.12** | 1.05 |
| 10,000 patterns given one by one, 300 starts | 0.953 · 0.865 · 5.2 | 1.476 · 1.589 · 5.7 | 1.064 · 1.043 · 3.2 (lexopt) | 0.90 | 0.83 | **1.62** |

### process, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 2,000 runs by a program that holds 1 GB | 0.994 · 1.006 · 1026.4 | 1.391 · 1.714 · 1061.3 | 1.274 · 1.289 · 1027.2 | 0.78 | 0.78 | 1.00 |
| 1,000 outputs of 1 MB in many writings | 1.574 · 1.699 · 3.7 | 2.057 · 3.201 · 14.8 | 2.921 · 3.126 · 3.2 | 0.77 | 0.54 | **1.17** |
| 8,000 outputs of 64 tasks | 1.664 · 6.434 · 3.4 | 1.908 · 6.999 · 9.1 | 1.612 · 6.135 · 2.8 | 1.03 | 1.05 | **1.19** |
| 1 GB of a log, read by its lines from a pipe | 0.562 · 0.828 · 2.2 | 0.520 · 0.684 · 2.4 | 0.683 · 0.948 · 2.0 | **1.08** | **1.21** | **1.10** |
| 4 GB through a pipe and back, 4 KB at a time | 1.884 · 4.164 · 2.4 | 2.550 · 3.534 · 2.4 | 1.643 · 3.798 · 2.0 | **1.15** | **1.18** | **1.20** |
| 4 times 1 GB through three programs | 1.655 · 4.292 · 2.2 | 2.073 · 6.024 · 2.5 | 1.633 · 4.293 · 2.1 | 1.01 | 1.00 | **1.13** |
| 300 runs stopped by a limit of 10 ms | 3.058 · 0.236 · 2.5 | 3.103 · 0.302 · 6.9 | 3.415 · 0.235 · 2.2 | 0.99 | 1.00 | **1.11** |

### The program `mirror`, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 40 films of 12.5 MB, one of them another, two versions | 0.655 · 0.621 · 2.3 | 0.649 · 0.609 · 4.3 | 0.695 · 0.664 · 2.1 | 1.01 | 1.02 | **1.15** |

### The program `runner`, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 400 suites that write 1 MB, one in four failing, 8 at once | 0.103 · 0.324 · 3.1 | 0.102 · 0.354 · 9.4 | 0.092 · 0.329 · 2.9 | **1.12** | 0.99 | **1.08** |

## Arm 2, the second input


### files, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 4 files of 50 MB in many writings, read whole | 0.250 · 0.250 · 50.2 | 0.143 · 0.201 · 99.0 | 1.521 · 1.521 · 49.9 | **1.75** | **1.25** | 1.01 |
| 10 files of 10 MB, written whole | 0.030 · 0.030 · 13.1 | 0.060 · 0.070 · 41.2 | 0.033 · 0.033 · 11.3 | 0.90 | 0.90 | **1.15** |
| 50 MB of short lines, read | 0.461 · 0.460 · 2.2 | 0.359 · 0.360 · 2.3 | 0.631 · 0.631 · 2.0 | **1.29** | **1.28** | **1.06** |
| 300,000 lines of 1 KB written | 0.086 · 0.085 · 2.4 | 0.073 · 0.074 · 6.3 | 0.094 · 0.094 · 2.2 | **1.17** | **1.15** | **1.16** |
| 50 MB of short lines, every one printed | 0.236 · 0.236 · 2.2 | 0.135 · 0.135 · 2.2 | 0.231 · 0.231 · 2.1 | **1.75** | **1.75** | 1.03 |
| 1,000,000 places of 64 bytes, one behind the other | 0.069 · 0.069 · 2.2 | 0.560 · 0.564 · 2.2 | 0.468 · 0.468 · 2.0 | 0.15 | 0.15 | **1.06** |
| 5,000 files from deep folders, copied | 0.121 · 0.120 · 3.3 | 0.147 · 0.148 · 6.2 | 0.126 · 0.126 · 3.4 | 0.95 | 0.95 | 1.01 |
| 5,000 folders of 20 names | 0.086 · 0.086 · 5.1 | 0.108 · 0.113 · 7.6 | 0.095 · 0.094 · 2.5 | 0.91 | 0.91 | **2.03** |
| 8,000 files in folders ten deep, walked | 0.159 · 0.159 · 2.3 | 0.228 · 0.236 · 7.8 | 0.151 · 0.150 · 2.2 | **1.06** | **1.06** | **1.07** |
| the sizes of 50,000 files, half of them not there | 0.179 · 0.179 · 9.2 | 0.224 · 0.240 · 11.6 | 0.184 · 0.183 · 10.1 | 0.98 | 0.98 | 0.91 |
| 60 folders a hundred deep, made and deleted | 0.235 · 0.190 · 2.5 | 0.215 · 0.173 · 6.6 | 0.204 · 0.157 · 2.3 | **1.15** | **1.21** | **1.08** |
| a file of 1 MB saved 200 times | 0.555 · 0.078 · 3.2 | 0.557 · 0.148 · 8.2 | 0.555 · 0.076 · 2.7 | 1.00 | 1.02 | **1.16** |
| 5,000 files eight deep, opened inside a root | 0.269 · 0.268 · 5.0 | 1.067 · 1.144 · 15.1 | 0.267 · 0.266 · 2.5 | 1.01 | 1.01 | **2.01** |
| 200 files of 1 MB, read by 8 tasks | 0.060 · 0.145 · 14.2 | 0.186 · 0.424 · 44.9 | 0.066 · 0.194 · 51.9 | 0.91 | 0.75 | 0.32 |

### path, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 1,000,000 deep paths past ASCII, built and taken apart | 0.208 · 0.207 · 2.1 | 1.271 · 1.315 · 8.0 | 0.290 · 0.290 · 1.6 | 0.72 | 0.72 | **1.31** |
| the same, each part joined into a new text | 0.318 · 0.318 · 2.1 | 4.916 · 5.128 · 8.3 | 1.013 · 1.013 · 1.7 | 0.31 | 0.31 | **1.22** |
| 2,000,000 deep names from outside | 1.175 · 1.175 · 2.6 | 1.527 · 1.595 · 8.2 | 0.498 · 0.498 · 2.0 | **2.36** | **2.36** | **1.28** |

### environment, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| a variable of 4 KB among a thousand, read 1,000,000 times | 0.834 · 0.834 · 2.0 | 0.042 · 0.042 · 2.1 | 0.721 · 0.721 · 1.8 | **20.09** | **19.93** | **1.22** |

### command_line, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| the usual command line with an option misspelled, 1,000 starts | 0.844 · 0.752 · 1.6 | 1.865 · 2.156 · 3.5 | 0.718 · 0.666 · 1.5 (lexopt) | **1.18** | **1.13** | 1.05 |
| 10,000 patterns given one by one, 300 starts | 0.887 · 0.821 · 5.2 | 1.378 · 1.483 · 5.7 | 1.030 · 1.012 · 3.2 (lexopt) | 0.86 | 0.81 | **1.62** |

### process, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 2,000 runs by a program that holds 1 GB | 1.015 · 1.032 · 1026.4 | 1.416 · 1.734 · 1061.4 | 1.294 · 1.308 · 1027.3 | 0.78 | 0.79 | 1.00 |
| 1,000 outputs of 1 MB in many writings | 1.612 · 1.747 · 3.7 | 2.199 · 3.381 · 14.6 | 3.016 · 3.213 · 3.2 | 0.73 | 0.54 | **1.16** |
| 8,000 outputs of 64 tasks | 1.785 · 6.903 · 3.3 | 2.035 · 7.450 · 9.0 | 1.737 · 6.638 · 2.9 | 1.03 | 1.04 | **1.18** |
| 1 GB of a log, read by its lines from a pipe | 0.564 · 0.834 · 2.2 | 0.522 · 0.688 · 2.4 | 0.682 · 0.954 · 2.0 | **1.08** | **1.21** | **1.13** |
| 4 GB through a pipe and back, 4 KB at a time | 1.849 · 4.119 · 2.4 | 2.525 · 3.507 · 2.5 | 1.572 · 3.698 · 2.0 | **1.18** | **1.17** | **1.19** |
| 4 times 1 GB through three programs | 1.590 · 4.142 · 2.2 | 1.988 · 5.798 · 2.5 | 1.570 · 4.124 · 2.0 | 1.01 | 1.00 | **1.13** |
| 300 runs stopped by a limit of 10 ms | 3.061 · 0.276 · 2.5 | 3.110 · 0.348 · 6.8 | 3.439 · 0.275 · 2.2 | 0.98 | 1.00 | **1.13** |

### The program `mirror`, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 40 films of 12.5 MB, one of them another, two versions | 0.606 · 0.605 · 2.3 | 0.592 · 0.593 · 4.3 | 0.652 · 0.650 · 2.1 | 1.02 | 1.02 | **1.11** |

### The program `runner`, on Neoverse N2

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 400 suites that write 1 MB, one in four failing, 8 at once | 0.093 · 0.287 · 3.2 | 0.089 · 0.311 · 9.5 | 0.082 · 0.291 · 2.9 | **1.14** | 0.99 | **1.08** |

## Mac, M3 Max, the second input


### files, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 4 files of 50 MB in many writings, read whole | 0.179 · 0.177 · 50.2 | 0.127 · 0.147 · 125.8 | 1.245 · 1.242 · 145.7 | **1.41** | **1.21** | 0.40 |
| 10 files of 10 MB, written whole | 0.030 · 0.018 · 11.8 | 0.044 · 0.040 · 44.0 | 0.027 · 0.020 · 11.6 | **1.13** | 0.90 | 1.01 |
| 50 MB of short lines, read | 0.462 · 0.460 · 2.3 | 0.339 · 0.337 · 4.9 | 0.547 · 0.545 · 2.1 | **1.36** | **1.36** | **1.08** |
| 300,000 lines of 1 KB written | 0.110 · 0.061 · 2.5 | 0.126 · 0.069 · 9.1 | 0.110 · 0.069 · 2.1 | 1.00 | 0.91 | **1.21** |
| 50 MB of short lines, every one printed | 0.159 · 0.157 · 2.4 | 0.114 · 0.113 · 4.7 | 0.194 · 0.192 · 2.2 | **1.39** | **1.40** | **1.09** |
| 1,000,000 places of 64 bytes, one behind the other | 0.043 · 0.041 · 2.3 | 0.399 · 0.399 · 4.6 | 0.360 · 0.358 · 2.0 | 0.12 | 0.11 | **1.14** |
| 5,000 files from deep folders, copied | 0.537 · 0.530 · 3.9 | 0.502 · 0.508 · 10.1 | 0.554 · 0.549 · 3.8 | **1.07** | 1.04 | 1.02 |
| 5,000 folders of 20 names | 0.239 · 0.237 · 3.7 | 0.286 · 0.290 · 10.4 | 0.248 · 0.246 · 3.4 | 0.96 | 0.96 | **1.10** |
| 8,000 files in folders ten deep, walked | 0.505 · 0.503 · 2.7 | 0.587 · 0.593 · 11.0 | 0.497 · 0.495 · 2.5 | 1.02 | 1.02 | **1.07** |
| the sizes of 50,000 files, half of them not there | 0.286 · 0.284 · 9.8 | 0.330 · 0.338 · 18.6 | 0.275 · 0.273 · 15.5 | 1.04 | 1.04 | 0.63 |
| 60 folders a hundred deep, made and deleted | 0.831 · 0.829 · 2.7 | 0.853 · 0.861 · 10.6 | 0.828 · 0.826 · 2.5 | 1.00 | 1.00 | **1.09** |
| a file of 1 MB saved 200 times | 0.049 · 0.047 · 3.2 | 0.067 · 0.071 · 10.8 | 0.054 · 0.048 · 3.1 | 0.91 | 0.97 | 1.05 |
| 5,000 files eight deep, opened inside a root | 0.874 · 0.872 · 3.3 | 5.427 · 5.499 · 11.2 | 5.247 · 5.245 · 3.2 | 0.17 | 0.17 | 1.03 |
| 200 files of 1 MB, read by 8 tasks | 0.024 · 0.152 · 12.0 | 0.079 · 0.374 · 37.2 | 0.024 · 0.155 · 15.9 | 1.02 | 0.98 | 0.76 |

### path, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 1,000,000 deep paths past ASCII, built and taken apart | 0.247 · 0.246 · 2.3 | 0.848 · 0.868 · 11.4 | 0.378 · 0.377 · 2.4 | 0.65 | 0.65 | 0.94 |
| the same, each part joined into a new text | 0.303 · 0.301 · 2.4 | 2.879 · 2.981 · 11.9 | 0.837 · 0.836 · 2.8 | 0.36 | 0.36 | 0.85 |
| 2,000,000 deep names from outside | 0.892 · 0.890 · 2.8 | 0.978 · 1.010 · 11.5 | 0.467 · 0.466 · 2.8 | **1.91** | **1.91** | 1.01 |

### environment, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| a variable of 4 KB among a thousand, read 1,000,000 times | 0.779 · 0.777 · 2.2 | 0.021 · 0.018 · 4.7 | 0.689 · 0.687 · 1.9 | **37.51** | **42.28** | **1.13** |

### command_line, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| the usual command line with an option misspelled, 1,000 starts | 2.044 · 1.270 · 2.2 | 2.506 · 1.795 · 4.9 | 1.950 · 1.227 · 2.0 (lexopt) | 1.05 | 1.04 | **1.18** |
| 10,000 patterns given one by one, 300 starts | 1.061 · 0.669 · 4.0 | 1.265 · 0.901 · 7.3 | 1.129 · 0.751 · 3.7 (lexopt) | 0.94 | 0.89 | **1.09** |

### process, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 2,000 runs by a program that holds 1 GB | 1.532 · 1.381 · 1026.4 | 3.246 · 2.478 · 1055.0 | 1.522 · 1.373 · 1026.1 | 1.01 | 1.01 | 1.00 |
| 1,000 outputs of 1 MB in many writings | 1.318 · 1.291 · 5.5 | 2.559 · 2.819 · 18.6 | 2.590 · 2.549 · 4.5 | 0.51 | 0.51 | **1.54** |
| 8,000 outputs of 64 tasks | 0.912 · 12.789 · 7.2 | 5.649 · 15.768 · 14.5 | 0.910 · 11.514 · 2.9 | 1.00 | **1.12** | **2.70** |
| 1 GB of a log, read by its lines from a pipe | 0.337 · 0.512 · 2.5 | 0.213 · 0.369 · 4.8 | 0.541 · 0.724 · 2.1 | **1.58** | **1.39** | **1.15** |
| 4 GB through a pipe and back, 4 KB at a time | 1.048 · 1.938 · 2.7 | 1.078 · 2.595 · 5.0 | 1.007 · 1.784 · 2.2 | 1.04 | **1.09** | **1.23** |
| 4 times 1 GB through three programs | 0.913 · 1.738 · 2.5 | 1.180 · 2.942 · 5.2 | 0.911 · 1.737 · 2.1 | 1.00 | 1.00 | **1.19** |
| 300 runs stopped by a limit of 10 ms | 3.534 · 1.025 · 2.9 | 3.705 · 1.019 · 9.4 | 4.148 · 1.136 · 2.7 | 0.95 | 1.01 | **1.19** |

### The program `mirror`, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 40 films of 12.5 MB, one of them another, two versions | 0.398 · 0.396 · 2.8 | 0.415 · 0.409 · 5.8 | 0.443 · 0.440 · 2.5 | 0.96 | 0.97 | **1.09** |

### The program `runner`, on Apple M3 Max

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 400 suites that write 1 MB, one in four failing, 8 at once | 0.069 · 0.369 · 4.4 | 0.197 · 0.561 · 12.0 | 0.070 · 0.412 · 3.8 | 0.98 | 0.90 | **1.15** |
