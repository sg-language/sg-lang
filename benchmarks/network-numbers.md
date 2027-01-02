# The network against Go and Rust: every number

The runs [the page of the network](network.md) sums up, which says when, on what and how they were taken, and where SG is past the line and why. The run of 1 January had inputs nothing had been mended for; between it and that of 2 January [some things were mended](network.md#what-was-mended).

For connections, datagrams and the clients a cell is **seconds · seconds of the processor · MB at most**, medians of ten rounds, of the build of each language that was quickest, with what it was built with in brackets where that is more than the library as it comes. The last three columns are SG divided by the best build of Go or Rust in that
measure, whichever it is: below 1 SG is better, in bold it is past the line. How often a case is repeated differs between the two inputs, so their seconds are not to be compared. Each server has a table of its own, with every build; nginx stands beside the servers of files and is not one of those SG is held to.
"Of its cores, what asks used" says how much of its own two processors' time the program that asks had taken: near 100% the server may have done more than was asked of it.

## Connections and datagrams, the first input

### x86-64, 1 January

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| echo, 64 bytes, async | 0.971 · 3.646 · 3.1 | 1.050 · 3.734 · 4.6 | 1.135 · 4.051 · 3.3 (tuned) | 0.92 | 0.98 | 0.94 |
| echo, 64 bytes, blocking | 1.154 · 4.341 · 3.1 | 1.085 · 3.711 · 4.7 | 1.105 · 4.326 · 3.0 (tuned) | **1.06** | **1.17** | 1.03 |
| echo, 4 KB, async | 1.078 · 4.090 · 3.2 | 1.240 · 4.146 · 4.7 | 1.251 · 4.524 · 3.3 (tuned) | 0.87 | 0.99 | 0.97 |
| echo, 4 KB, blocking | 1.239 · 4.692 · 3.1 | 1.226 · 4.117 · 4.8 | 1.197 · 4.675 · 3.1 | 1.04 | **1.14** | 1.01 |
| echo, 64 KB, async | 2.939 · 10.986 · 4.7 | 2.994 · 11.626 · 6.1 | 3.006 · 11.612 · 4.5 (tuned) | 0.98 | 0.95 | 1.04 |
| echo, 64 KB, blocking | 3.070 · 12.033 · 4.6 | 2.995 · 11.445 · 6.1 | 3.044 · 12.000 · 4.5 (tuned) | 1.02 | 1.05 | 1.03 |
| 1,000 connections at once, async | 0.605 · 2.152 · 4.7 | 0.738 · 2.676 · 12.0 | 0.645 · 2.297 · 4.8 (tuned) | 0.94 | 0.94 | 0.98 |
| 50,000 connections one after another, async | 5.879 · 7.516 · 3.0 | 8.446 · 12.242 · 10.2 | 6.799 · 8.605 · 3.2 (tuned) | 0.86 | 0.87 | 0.94 |
| 50,000 connections one after another, blocking | 6.242 · 8.185 · 2.7 | 8.418 · 12.210 · 10.3 | 7.894 · 10.683 · 3.0 (tuned) | 0.79 | 0.77 | 0.93 |
| 1 GB in pieces of 4 KB, async | 1.457 · 2.454 · 3.0 | 2.026 · 3.799 · 4.4 | 0.696 · 1.240 · 3.4 | **2.09** | **1.99** | 0.91 |
| 1 GB in pieces of 4 KB, blocking | 1.829 · 3.284 · 2.7 | 2.025 · 3.808 · 4.5 | 0.519 · 0.909 · 2.9 (tuned) | **3.53** | **3.61** | 0.92 |
| 1 GB in pieces of 64 KB, async | 0.329 · 0.535 · 3.1 | 0.343 · 0.582 · 4.5 | 0.265 · 0.412 · 3.2 (tuned) | **1.24** | **1.30** | 0.98 |
| 1 GB in pieces of 64 KB, blocking | 0.346 · 0.540 · 2.7 | 0.356 · 0.597 · 4.6 | 0.328 · 0.525 · 2.9 (tuned) | 1.05 | 1.03 | 0.93 |
| 1 GB each way at once, async | 0.773 · 1.148 · 3.2 | 0.920 · 1.607 · 4.7 | 0.894 · 1.473 · 3.5 (tuned) | 0.87 | 0.78 | 0.93 |
| 1 GB each way at once, blocking | 1.009 · 1.706 · 3.0 | 0.928 · 1.550 · 4.7 | 1.044 · 1.769 · 3.0 (tuned) | **1.09** | **1.10** | 1.00 |
| 100 MB in lines, async | 0.120 · 0.138 · 99.0 | 0.095 · 0.119 · 100.1 | 0.170 · 0.190 · 98.5 (tuned) | **1.27** | **1.17** | 1.00 |
| 100 MB in lines, blocking | 0.086 · 0.103 · 98.6 | 0.094 · 0.117 · 100.3 | 0.176 · 0.194 · 98.1 (tuned) | 0.92 | 0.88 | 1.01 |
| datagrams of 64 bytes, async | 2.441 · 5.071 · 2.9 | 1.698 · 4.639 · 4.5 | 1.761 · 4.691 · 3.3 (tuned) | **1.44** | **1.09** | 0.89 |
| datagrams of 64 bytes, blocking | 2.467 · 5.081 · 2.8 | 1.709 · 4.654 · 4.6 | 2.387 · 4.951 · 3.0 (tuned) | **1.44** | **1.09** | 0.93 |
| datagrams of 1 KB, async | 2.427 · 5.204 · 2.9 | 1.765 · 4.837 · 4.6 | 1.815 · 4.801 · 3.2 (tuned) | **1.37** | **1.08** | 0.91 |
| datagrams of 1 KB, blocking | 2.531 · 5.225 · 2.8 | 1.775 · 4.846 · 4.6 | 2.453 · 5.098 · 3.0 (tuned) | **1.43** | **1.08** | 0.93 |
| datagrams of 8 KB, async | 2.956 · 6.026 · 3.1 | 2.300 · 6.224 · 4.6 | 2.270 · 5.745 · 3.2 (tuned) | **1.30** | 1.05 | 0.95 |
| datagrams of 8 KB, blocking | 2.990 · 6.129 · 2.8 | 2.295 · 6.202 · 4.6 | 2.885 · 5.973 · 3.0 (tuned) | **1.30** | 1.03 | 0.95 |
| echo, 64 bytes, each read within 30 s | 0.972 · 3.678 · 3.2 | 1.087 · 3.903 · 4.7 | 1.190 · 4.251 · 3.3 (tuned) | 0.89 | 0.94 | 0.96 |
| 2 connections, 300,000 steps computed for each message | 1.214 · 2.462 · 3.1 | 1.171 · 2.342 · 4.5 | 1.163 · 2.324 · 3.2 (tuned) | 1.04 | **1.06** | 0.97 |
| 10,000 silent connections | 0.923 · 1.668 · 13.1 | 0.965 · 2.118 · 67.9 | 1.060 · 1.680 · 15.9 (tuned) | 0.96 | 0.99 | 0.82 |
| 10,000,000 addresses, read and written | 2.091 · 2.090 · 2.7 | 2.820 · 2.881 · 10.0 | 3.289 · 3.289 · 2.9 (tuned) | 0.74 | 0.73 | 0.93 |

### x86-64, 2 January

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| echo, 64 bytes, async | 0.715 · 2.722 · 3.0 | 0.922 · 3.015 · 4.8 | 0.830 · 3.063 · 3.3 (tuned) | 0.86 | 0.90 | 0.90 |
| echo, 64 bytes, blocking | 0.861 · 3.283 · 3.1 | 0.924 · 3.007 · 4.8 | 0.844 · 3.262 · 3.0 (tuned) | 1.02 | **1.09** | 1.01 |
| echo, 4 KB, async | 0.806 · 3.040 · 3.2 | 1.020 · 3.337 · 4.9 | 0.916 · 3.408 · 3.3 (tuned) | 0.88 | 0.91 | 0.95 |
| echo, 4 KB, blocking | 0.943 · 3.570 · 3.2 | 1.029 · 3.380 · 5.0 | 0.915 · 3.608 · 3.3 | 1.03 | **1.06** | 0.99 |
| echo, 64 KB, async | 2.140 · 8.043 · 4.6 | 2.390 · 8.564 · 6.3 | 2.212 · 8.646 · 4.5 (tuned) | 0.97 | 0.94 | 1.02 |
| echo, 64 KB, blocking | 2.191 · 8.531 · 4.6 | 2.375 · 8.504 · 6.3 | 2.180 · 8.532 · 4.6 (tuned) | 1.01 | 1.00 | 0.99 |
| 1,000 connections at once, async | 0.454 · 1.604 · 4.7 | 0.587 · 2.124 · 12.1 | 0.516 · 1.835 · 4.9 (tuned) | 0.88 | 0.87 | 0.96 |
| 50,000 connections one after another, async | 3.751 · 4.982 · 3.1 | 5.824 · 8.717 · 10.4 | 4.535 · 5.853 · 3.3 (tuned) | 0.83 | 0.85 | 0.94 |
| 50,000 connections one after another, blocking | 4.065 · 5.348 · 2.8 | 5.814 · 8.681 · 10.3 | 5.353 · 7.264 · 3.1 (tuned) | 0.76 | 0.74 | 0.88 |
| 1 GB in pieces of 4 KB, async | 1.127 · 1.760 · 3.0 | 1.746 · 3.287 · 4.6 | 0.621 · 1.227 · 3.5 | **1.82** | **1.46** | 0.91 |
| 1 GB in pieces of 4 KB, blocking | 1.598 · 2.884 · 2.7 | 1.749 · 3.290 · 4.6 | 0.539 · 0.907 · 3.1 (tuned) | **2.96** | **3.18** | 0.88 |
| 1 GB in pieces of 64 KB, async | 0.339 · 0.535 · 3.1 | 0.349 · 0.555 · 4.6 | 0.324 · 0.489 · 3.3 (tuned) | 1.05 | **1.09** | 0.93 |
| 1 GB in pieces of 64 KB, blocking | 0.341 · 0.493 · 2.7 | 0.352 · 0.539 · 4.8 | 0.335 · 0.495 · 3.1 (tuned) | 1.02 | 1.00 | 0.89 |
| 1 GB each way at once, async | 0.680 · 0.955 · 3.2 | 0.789 · 1.274 · 4.8 | 0.747 · 1.209 · 3.8 | 0.91 | 0.79 | 0.91 |
| 1 GB each way at once, blocking | 0.847 · 1.379 · 3.0 | 0.810 · 1.281 · 4.9 | 0.885 · 1.431 · 3.2 | 1.05 | **1.08** | 0.98 |
| 100 MB in lines, async | 0.098 · 0.113 · 99.0 | 0.087 · 0.114 · 100.4 | 0.124 · 0.139 · 98.6 (tuned) | **1.13** | 0.99 | 1.00 |
| 100 MB in lines, blocking | 0.077 · 0.092 · 98.7 | 0.088 · 0.119 · 100.4 | 0.128 · 0.144 · 98.3 (tuned) | 0.87 | 0.78 | 1.00 |
| datagrams of 64 bytes, async | 1.897 · 3.815 · 2.9 | 1.483 · 4.091 · 4.6 | 1.264 · 3.532 · 3.5 | **1.50** | **1.08** | 0.88 |
| datagrams of 64 bytes, blocking | 1.834 · 3.793 · 2.7 | 1.476 · 4.074 · 4.7 | 1.766 · 3.696 · 3.1 (tuned) | **1.24** | 1.03 | 0.88 |
| datagrams of 1 KB, async | 1.938 · 3.901 · 2.9 | 1.507 · 4.142 · 4.6 | 1.282 · 3.590 · 3.5 | **1.51** | **1.09** | 0.88 |
| datagrams of 1 KB, blocking | 1.854 · 3.851 · 2.7 | 1.497 · 4.139 · 4.6 | 1.800 · 3.762 · 3.1 (tuned) | **1.24** | 1.02 | 0.86 |
| datagrams of 8 KB, async | 2.313 · 4.834 · 3.1 | 1.946 · 5.162 · 4.9 | 1.834 · 4.810 · 3.3 (tuned) | **1.26** | 1.01 | 0.93 |
| datagrams of 8 KB, blocking | 2.240 · 4.596 · 2.9 | 1.934 · 5.115 · 4.8 | 2.145 · 4.443 · 3.1 (tuned) | **1.16** | 1.03 | 0.93 |
| echo, 64 bytes, each read within 30 s | 0.737 · 2.803 · 3.1 | 0.897 · 3.188 · 4.9 | 0.880 · 3.244 · 3.3 (tuned) | 0.84 | 0.88 | 0.93 |
| 2 connections, 300,000 steps computed for each message | 1.053 · 2.132 · 3.0 | 1.025 · 2.049 · 4.6 | 1.020 · 2.038 · 3.3 (tuned) | 1.03 | 1.05 | 0.90 |
| 10,000 silent connections | 0.650 · 1.175 · 13.1 | 0.752 · 1.569 · 68.6 | 0.737 · 1.174 · 16.1 (tuned) | 0.88 | 1.00 | 0.82 |
| 10,000,000 addresses, read and written | 1.707 · 1.706 · 2.7 | 2.199 · 2.239 · 10.2 | 2.630 · 2.629 · 2.9 (tuned) | 0.78 | 0.76 | 0.91 |

### Arm, 1 January

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| echo, 64 bytes, async | 0.322 · 1.172 · 2.7 | 0.577 · 1.556 · 4.4 | 0.640 · 1.827 · 2.5 (tuned) | 0.56 | 0.75 | **1.11** |
| echo, 64 bytes, blocking | 0.300 · 1.011 · 2.8 | 0.576 · 1.562 · 4.4 | 0.276 · 1.009 · 2.2 (tuned) | **1.09** | 1.00 | **1.28** |
| echo, 4 KB, async | 0.385 · 1.353 · 2.8 | 0.609 · 1.699 · 4.4 | 0.666 · 1.995 · 2.3 (tuned) | 0.63 | 0.80 | **1.20** |
| echo, 4 KB, blocking | 0.321 · 1.097 · 2.9 | 0.609 · 1.694 · 4.4 | 0.306 · 1.120 · 2.5 | 1.05 | 0.98 | **1.35** |
| echo, 64 KB, async | 0.991 · 3.512 · 4.2 | 1.316 · 4.305 · 5.9 | 1.151 · 4.412 · 3.6 (tuned) | 0.86 | 0.82 | **1.17** |
| echo, 64 KB, blocking | 0.815 · 3.101 · 4.3 | 1.318 · 4.307 · 5.8 | 0.799 · 3.092 · 3.7 (tuned) | 1.02 | 1.00 | **1.17** |
| 1,000 connections at once, async | 0.228 · 0.758 · 4.3 | 0.316 · 1.048 · 11.5 | 0.289 · 0.932 · 4.1 (tuned) | 0.79 | 0.81 | 1.04 |
| 50,000 connections one after another, async | 1.819 · 2.126 · 2.7 | 2.840 · 3.992 · 9.9 | 2.649 · 3.298 · 2.6 | 0.69 | 0.65 | **1.08** |
| 50,000 connections one after another, blocking | 2.053 · 2.597 · 2.4 | 2.823 · 3.949 · 9.9 | 2.830 · 3.528 · 2.4 | 0.73 | 0.74 | **1.11** |
| 1 GB in pieces of 4 KB, async | 0.622 · 1.055 · 2.6 | 0.907 · 1.748 · 4.0 | 0.264 · 0.413 · 2.3 (tuned) | **2.36** | **2.55** | **1.12** |
| 1 GB in pieces of 4 KB, blocking | 0.837 · 1.438 · 2.2 | 0.895 · 1.736 · 4.0 | 0.212 · 0.382 · 2.2 (tuned) | **3.95** | **3.76** | 1.03 |
| 1 GB in pieces of 64 KB, async | 0.134 · 0.258 · 2.7 | 0.139 · 0.260 · 4.2 | 0.112 · 0.234 · 2.6 | **1.20** | **1.10** | **1.15** |
| 1 GB in pieces of 64 KB, blocking | 0.137 · 0.243 · 2.4 | 0.140 · 0.261 · 4.2 | 0.130 · 0.237 · 2.4 | **1.06** | 1.02 | **1.09** |
| 1 GB each way at once, async | 0.318 · 0.484 · 2.9 | 0.321 · 0.594 · 4.3 | 0.291 · 0.550 · 2.8 | **1.09** | 0.88 | 1.05 |
| 1 GB each way at once, blocking | 0.323 · 0.622 · 2.6 | 0.321 · 0.595 · 4.3 | 0.330 · 0.630 · 2.2 (tuned) | 1.01 | 1.05 | **1.18** |
| 100 MB in lines, async | 0.085 · 0.095 · 98.6 | 0.079 · 0.109 · 99.9 | 0.116 · 0.128 · 97.7 (tuned) | **1.08** | 0.87 | 1.01 |
| 100 MB in lines, blocking | 0.067 · 0.077 · 98.3 | 0.082 · 0.111 · 99.9 | 0.094 · 0.130 · 97.5 (tuned) | 0.81 | 0.69 | 1.01 |
| datagrams of 64 bytes, async | 0.878 · 1.885 · 2.6 | 0.759 · 2.016 · 4.1 | 0.696 · 2.061 · 2.3 (tuned) | **1.26** | 0.93 | **1.12** |
| datagrams of 64 bytes, blocking | 0.958 · 1.793 · 2.5 | 0.760 · 2.012 · 4.2 | 0.931 · 1.774 · 2.3 | **1.26** | 1.01 | **1.12** |
| datagrams of 1 KB, async | 0.947 · 2.003 · 2.6 | 0.811 · 2.091 · 4.2 | 0.760 · 2.212 · 2.5 (tuned) | **1.24** | 0.96 | 1.04 |
| datagrams of 1 KB, blocking | 1.044 · 1.910 · 2.4 | 0.820 · 2.105 · 4.2 | 1.017 · 1.884 · 2.4 | **1.27** | 1.01 | 1.04 |
| datagrams of 8 KB, async | 1.231 · 2.456 · 2.8 | 1.021 · 2.749 · 4.3 | 0.976 · 2.667 · 2.4 (tuned) | **1.26** | 0.92 | **1.14** |
| datagrams of 8 KB, blocking | 1.252 · 2.325 · 2.5 | 1.027 · 2.731 · 4.2 | 1.223 · 2.286 · 2.2 (tuned) | **1.22** | 1.02 | **1.16** |
| echo, 64 bytes, each read within 30 s | 0.343 · 1.243 · 2.7 | 0.611 · 1.658 · 4.3 | 0.687 · 2.052 · 2.6 | 0.56 | 0.75 | **1.16** |
| 2 connections, 300,000 steps computed for each message | 0.592 · 1.190 · 2.6 | 0.579 · 1.157 · 4.2 | 0.579 · 1.157 · 2.3 (tuned) | 1.02 | 1.03 | **1.13** |
| 10,000 silent connections | 0.423 · 0.623 · 12.8 | 0.474 · 0.872 · 69.4 | 0.548 · 0.681 · 15.2 (tuned) | 0.89 | 0.92 | 0.84 |
| 10,000,000 addresses, read and written | 1.369 · 1.369 · 2.3 | 1.778 · 1.812 · 9.7 | 2.053 · 2.052 · 2.3 (tuned) | 0.77 | 0.76 | 1.03 |

### Arm, 2 January

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| echo, 64 bytes, async | 0.386 · 1.411 · 2.7 | 0.735 · 2.004 · 4.4 | 0.841 · 2.551 · 2.3 (tuned) | 0.52 | 0.70 | **1.13** |
| echo, 64 bytes, blocking | 0.393 · 1.319 · 2.8 | 0.741 · 1.997 · 4.4 | 0.375 · 1.317 · 2.4 | 1.05 | 1.00 | **1.28** |
| echo, 4 KB, async | 0.439 · 1.588 · 2.9 | 0.834 · 2.304 · 4.5 | 0.922 · 2.877 · 2.4 (tuned) | 0.53 | 0.69 | **1.18** |
| echo, 4 KB, blocking | 0.419 · 1.476 · 2.8 | 0.842 · 2.320 · 4.5 | 0.389 · 1.459 · 2.4 | **1.08** | 1.01 | **1.29** |
| echo, 64 KB, async | 1.385 · 5.043 · 4.3 | 1.983 · 6.536 · 5.9 | 1.936 · 7.107 · 3.7 (tuned) | 0.72 | 0.77 | **1.14** |
| echo, 64 KB, blocking | 1.216 · 4.622 · 4.4 | 1.994 · 6.583 · 5.8 | 1.167 · 4.534 · 3.6 (tuned) | 1.04 | 1.02 | **1.21** |
| 1,000 connections at once, async | 0.348 · 1.150 · 4.2 | 0.483 · 1.592 · 11.6 | 0.404 · 1.364 · 4.0 (tuned) | 0.86 | 0.84 | **1.07** |
| 50,000 connections one after another, async | 3.566 · 4.357 · 2.7 | 7.040 · 9.601 · 9.8 | 5.050 · 6.176 · 2.5 (tuned) | 0.71 | 0.71 | **1.09** |
| 50,000 connections one after another, blocking | 3.897 · 4.741 · 2.4 | 7.156 · 9.759 · 9.8 | 6.641 · 8.483 · 2.4 | 0.59 | 0.56 | **1.09** |
| 1 GB in pieces of 4 KB, async | 0.912 · 1.691 · 2.6 | 1.133 · 2.192 · 4.0 | 0.397 · 0.651 · 2.6 | **2.30** | **2.60** | **1.11** |
| 1 GB in pieces of 4 KB, blocking | 1.283 · 2.076 · 2.2 | 1.122 · 2.164 · 3.9 | 0.316 · 0.569 · 2.2 (tuned) | **4.06** | **3.65** | 1.00 |
| 1 GB in pieces of 64 KB, async | 0.179 · 0.335 · 2.7 | 0.179 · 0.334 · 4.2 | 0.250 · 0.294 · 2.3 (tuned) | 1.00 | **1.14** | **1.17** |
| 1 GB in pieces of 64 KB, blocking | 0.189 · 0.321 · 2.3 | 0.177 · 0.330 · 4.2 | 0.186 · 0.315 · 2.2 (tuned) | **1.07** | 1.02 | **1.07** |
| 1 GB each way at once, async | 0.487 · 0.712 · 2.9 | 0.424 · 0.778 · 4.3 | 0.436 · 0.784 · 2.8 | **1.15** | 0.92 | 1.05 |
| 1 GB each way at once, blocking | 0.441 · 0.832 · 2.6 | 0.418 · 0.768 · 4.4 | 0.465 · 0.820 · 2.2 (tuned) | 1.05 | **1.08** | **1.18** |
| 100 MB in lines, async | 0.095 · 0.110 · 98.6 | 0.073 · 0.099 · 99.9 | 0.123 · 0.135 · 97.7 (tuned) | **1.29** | **1.11** | 1.01 |
| 100 MB in lines, blocking | 0.077 · 0.091 · 98.3 | 0.075 · 0.098 · 99.9 | 0.110 · 0.132 · 97.5 (tuned) | 1.03 | 0.92 | 1.01 |
| datagrams of 64 bytes, async | 1.259 · 2.870 · 2.6 | 0.961 · 2.595 · 4.2 | 0.963 · 2.906 · 2.5 (tuned) | **1.31** | **1.11** | 1.04 |
| datagrams of 64 bytes, blocking | 1.578 · 3.205 · 2.4 | 0.951 · 2.567 · 4.2 | 1.597 · 3.237 · 2.4 | **1.66** | **1.25** | **1.12** |
| datagrams of 1 KB, async | 1.309 · 3.017 · 2.6 | 1.007 · 2.727 · 4.2 | 0.990 · 3.011 · 2.4 (tuned) | **1.32** | **1.11** | **1.09** |
| datagrams of 1 KB, blocking | 1.650 · 3.278 · 2.4 | 0.996 · 2.690 · 4.2 | 1.623 · 3.255 · 2.2 (tuned) | **1.66** | **1.22** | **1.09** |
| datagrams of 8 KB, async | 1.656 · 3.579 · 2.8 | 1.241 · 3.449 · 4.4 | 1.182 · 3.696 · 2.4 (tuned) | **1.40** | 1.04 | **1.18** |
| datagrams of 8 KB, blocking | 1.906 · 3.883 · 2.5 | 1.239 · 3.448 · 4.3 | 1.872 · 3.908 · 2.2 (tuned) | **1.54** | **1.13** | **1.15** |
| echo, 64 bytes, each read within 30 s | 0.392 · 1.448 · 2.8 | 0.790 · 2.153 · 4.4 | 0.912 · 2.831 · 2.5 (tuned) | 0.50 | 0.67 | **1.11** |
| 2 connections, 300,000 steps computed for each message | 0.583 · 1.173 · 2.7 | 0.555 · 1.108 · 4.2 | 0.555 · 1.109 · 2.3 (tuned) | 1.05 | **1.06** | **1.16** |
| 10,000 silent connections | 0.623 · 0.963 · 12.7 | 0.636 · 1.234 · 68.1 | 0.838 · 1.112 · 15.2 (tuned) | 0.98 | 0.87 | 0.84 |
| 10,000,000 addresses, read and written | 1.706 · 1.706 · 2.4 | 2.259 · 2.311 · 9.9 | 2.529 · 2.529 · 2.3 (tuned) | 0.76 | 0.74 | 1.03 |

## A client of HTTP, the first input

### x86-64, 1 January

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| calls one after another | 2.927 · 1.865 · 4.3 | 4.445 · 4.690 · 13.8 | 3.202 · 2.044 · 5.9 (tuned) | 0.91 | 0.91 | 0.72 |
| 1,000 tasks over 100 connections | 1.485 · 2.919 · 10.3 | 2.843 · 5.615 · 29.0 | 1.912 · 3.799 · 11.6 (tuned) | 0.78 | 0.77 | 0.89 |
| orders of 1 KB read and sent on by 16 tasks | 1.040 · 2.020 · 4.8 | 1.870 · 3.653 · 14.6 | 1.487 · 2.942 · 7.2 (tuned) | 0.70 | 0.69 | 0.66 |
| 1 GB received | 0.190 · 0.191 · 4.4 | 0.176 · 0.182 · 7.9 | 0.169 · 0.193 · 6.5 (tuned) | **1.13** | 1.05 | 0.68 |
| a file of 1 GB sent | 0.282 · 0.280 · 6.5 | 0.145 · 0.077 · 8.4 | 0.330 · 0.498 · 6.3 (tuned) | **1.94** | **3.63** | 1.04 |
| 100 tasks on one connection of HTTP/2 | 2.726 · 4.100 · 6.1 | 3.885 · 5.914 · 15.5 | 2.905 · 4.740 · 7.7 (tuned) | 0.94 | 0.87 | 0.79 |
| 64 tasks, each call within 30 s | 1.433 · 2.811 · 5.3 | 2.720 · 5.239 · 15.5 | 1.875 · 3.710 · 9.1 (tuned) | 0.76 | 0.76 | 0.58 |
| 5,000 calls a second | 4.004 · 0.534 · 5.4 | 4.004 · 0.688 · 14.8 | 4.006 · 0.580 · 8.4 | 1.00 | 0.95 | 0.77 |

### x86-64, 2 January

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| calls one after another | 3.087 · 1.987 · 4.3 | 4.618 · 4.968 · 13.8 | 3.300 · 2.107 · 5.9 (tuned) | 0.94 | 0.94 | 0.73 |
| 1,000 tasks over 100 connections | 1.640 · 3.221 · 10.4 | 3.637 · 7.204 · 29.0 | 2.008 · 3.981 · 11.4 (tuned) | 0.82 | 0.81 | 0.92 |
| orders of 1 KB read and sent on by 16 tasks | 1.060 · 2.045 · 4.8 | 1.915 · 3.738 · 14.7 | 1.487 · 2.942 · 7.3 (tuned) | 0.71 | 0.70 | 0.66 |
| 1 GB received | 0.184 · 0.184 · 4.3 | 0.169 · 0.174 · 7.9 | 0.155 · 0.175 · 7.8 | **1.19** | **1.06** | 0.66 |
| a file of 1 GB sent | 0.154 · 0.073 · 4.4 | 0.145 · 0.077 · 8.3 | 0.324 · 0.489 · 6.3 (tuned) | **1.06** | 0.94 | 0.71 |
| 100 tasks on one connection of HTTP/2 | 2.725 · 4.100 · 6.3 | 3.995 · 5.870 · 15.6 | 2.918 · 4.761 · 7.5 (tuned) | 0.93 | 0.86 | 0.83 |
| 64 tasks, each call within 30 s | 1.505 · 2.908 · 5.3 | 2.719 · 5.198 · 15.5 | 1.856 · 3.683 · 9.1 (tuned) | 0.81 | 0.79 | 0.58 |
| 5,000 calls a second | 4.004 · 0.552 · 5.4 | 4.005 · 0.720 · 14.8 | 4.006 · 0.578 · 8.4 | 1.00 | 0.98 | 0.76 |

### Arm, 1 January

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| calls one after another | 3.794 · 2.198 · 3.7 | 7.106 · 6.801 · 12.7 | 4.803 · 3.097 · 4.6 (tuned) | 0.79 | 0.71 | 0.81 |
| 1,000 tasks over 100 connections | 1.671 · 3.298 · 9.8 | 3.675 · 7.210 · 28.2 | 2.619 · 5.189 · 11.2 | 0.64 | 0.64 | 0.96 |
| orders of 1 KB read and sent on by 16 tasks | 1.229 · 2.329 · 4.3 | 2.711 · 5.001 · 13.8 | 2.320 · 4.472 · 5.8 (tuned) | 0.53 | 0.52 | 0.74 |
| 1 GB received | 0.185 · 0.184 · 3.8 | 0.171 · 0.172 · 7.2 | 0.252 · 0.263 · 5.6 (tuned) | **1.08** | **1.07** | 0.68 |
| a file of 1 GB sent | 0.375 · 0.356 · 5.9 | 0.220 · 0.052 · 7.5 | 0.385 · 0.569 · 4.9 (tuned) | **1.70** | **6.87** | **1.21** |
| 100 tasks on one connection of HTTP/2 | 2.762 · 4.522 · 5.6 | 5.234 · 7.770 · 14.7 | 2.644 · 4.669 · 6.5 (tuned) | 1.04 | 0.97 | 0.86 |
| 64 tasks, each call within 30 s | 1.346 · 2.656 · 4.8 | 3.679 · 6.979 · 14.7 | 2.514 · 4.940 · 7.5 (tuned) | 0.54 | 0.54 | 0.64 |
| 5,000 calls a second | 4.004 · 0.695 · 5.0 | 4.005 · 0.994 · 13.6 | 4.006 · 0.834 · 5.7 (tuned) | 1.00 | 0.83 | 0.87 |

### Arm, 2 January

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| calls one after another | 2.524 · 1.319 · 3.8 | 4.087 · 3.752 · 12.9 | 2.973 · 1.677 · 4.6 (tuned) | 0.85 | 0.79 | 0.83 |
| 1,000 tasks over 100 connections | 1.132 · 2.220 · 9.8 | 2.534 · 4.983 · 27.7 | 1.821 · 3.593 · 10.1 (tuned) | 0.62 | 0.62 | 0.97 |
| orders of 1 KB read and sent on by 16 tasks | 0.768 · 1.491 · 4.3 | 1.755 · 3.318 · 13.9 | 1.686 · 3.240 · 5.8 (tuned) | 0.46 | 0.46 | 0.74 |
| 1 GB received | 0.143 · 0.142 · 3.8 | 0.130 · 0.130 · 7.3 | 0.203 · 0.203 · 5.0 (tuned) | **1.11** | **1.09** | 0.77 |
| a file of 1 GB sent | 0.178 · 0.037 · 3.9 | 0.176 · 0.041 · 7.6 | 0.273 · 0.417 · 6.0 | 1.01 | 0.91 | 0.77 |
| 100 tasks on one connection of HTTP/2 | 1.855 · 3.092 · 7.0 | 3.556 · 5.327 · 14.9 | 2.313 · 4.127 · 6.6 (tuned) | 0.80 | 0.75 | **1.06** |
| 64 tasks, each call within 30 s | 0.924 · 1.798 · 4.8 | 2.662 · 5.082 · 14.6 | 1.759 · 3.463 · 7.7 (tuned) | 0.53 | 0.52 | 0.62 |
| 5,000 calls a second | 4.003 · 0.369 · 6.4 | 4.004 · 0.559 · 13.7 | 4.005 · 0.482 · 5.7 (tuned) | 1.00 | 0.76 | **1.12** |

## A server and its clients in one program, the first input

### x86-64, 1 January

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 3000 calls | 0.172 · 0.383 · 59.1 | 0.280 · 0.903 · 137.3 (fasthttp) | 0.244 · 0.717 · 70.5 (warp tuned) | 0.70 | 1.02 | 0.99 |

### x86-64, 2 January

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 3000 calls | 0.198 · 0.464 · 53.1 | 0.331 · 1.121 · 134.6 (fasthttp) | 0.285 · 0.510 · 60.5 | 0.69 | 0.97 | 0.88 |

### Arm, 1 January

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 3000 calls | 0.143 · 0.305 · 53.0 | 0.275 · 0.863 · 134.7 (fasthttp) | 0.270 · 0.713 · 61.1 (warp) | 0.53 | 0.77 | 0.90 |

### Arm, 2 January

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 3000 calls | 0.101 · 0.188 · 56.4 | 0.190 · 0.527 · 135.9 (fasthttp) | 0.176 · 0.411 · 74.0 (warp) | 0.57 | 0.89 | 0.93 |

## A server of HTTP, the first input

### `ping-50`: 4 bytes back, 50 clients

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 138,662 | 67,040 | 133,629 | 135,467 | 139,492 | 1.01 (Rust actix-web) |
|  | Processor for an answer, µs | 14.34 | 29.27 | 14.66 | 13.91 | 14.26 | 1.03 (Rust hyper) |
|  | The most memory, MB | 6.1 | 14.9 | 9.8 | 5.8 | 17.1 | **1.06** (Rust hyper) |
|  | Of its cores, what asks used | 98% | 62% | 97% | 98% | 98% | — |
| x86-64, 2 January | Answers a second | 139,819 | 66,054 | 133,848 | 137,014 | 139,587 | 1.00 (Rust actix-web) |
|  | Processor for an answer, µs | 14.22 | 29.72 | 14.74 | 13.90 | 14.18 | 1.02 (Rust hyper) |
|  | The most memory, MB | 6.1 | 14.8 | 9.7 | 5.9 | 17.2 | 1.03 (Rust hyper) |
|  | Of its cores, what asks used | 98% | 60% | 97% | 98% | 97% | — |
| Arm, 1 January | Answers a second | 289,133 | 112,852 | 225,808 | 282,370 | 288,957 | 1.00 (Rust actix-web) |
|  | Processor for an answer, µs | 6.88 | 16.99 | 7.99 | 6.74 | 6.83 | 1.02 (Rust hyper) |
|  | The most memory, MB | 5.5 | 14.2 | 9.0 | 4.6 | 16.5 | **1.19** (Rust hyper) |
|  | Of its cores, what asks used | 98% | 60% | 90% | 98% | 98% | — |
| Arm, 2 January | Answers a second | 287,570 | 108,555 | 237,242 | 291,418 | 290,935 | 1.01 (Rust hyper) |
|  | Processor for an answer, µs | 6.93 | 17.85 | 7.83 | 6.58 | 6.85 | 1.05 (Rust hyper) |
|  | The most memory, MB | 5.6 | 14.6 | 8.8 | 4.6 | 16.5 | **1.21** (Rust hyper) |
|  | Of its cores, what asks used | 98% | 57% | 91% | 98% | 98% | — |

### `ping-1000`: 4 bytes back, 1,000 clients

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 131,103 | 62,596 | 132,287 | 137,096 | 137,946 | 1.05 (Rust actix-web) |
|  | Processor for an answer, µs | 14.80 | 31.66 | 14.68 | 13.22 | 14.34 | **1.12** (Rust hyper) |
|  | The most memory, MB | 13.4 | 41.4 | 26.3 | 26.0 | 33.2 | 0.52 (Rust hyper) |
|  | Of its cores, what asks used | 98% | 60% | 97% | 98% | 98% | — |
| x86-64, 2 January | Answers a second | 132,912 | 58,476 | 126,081 | 135,774 | 137,244 | 1.03 (Rust actix-web) |
|  | Processor for an answer, µs | 14.72 | 33.88 | 15.53 | 13.76 | 14.43 | **1.07** (Rust hyper) |
|  | The most memory, MB | 13.4 | 41.6 | 26.2 | 25.9 | 33.3 | 0.52 (Rust hyper) |
|  | Of its cores, what asks used | 98% | 57% | 96% | 98% | 98% | — |
| Arm, 1 January | Answers a second | 220,395 | 92,285 | 183,904 | 222,809 | 218,911 | 1.01 (Rust hyper) |
|  | Processor for an answer, µs | 9.05 | 19.87 | 9.61 | 7.77 | 8.03 | **1.17** (Rust hyper) |
|  | The most memory, MB | 12.4 | 41.3 | 25.8 | 24.6 | 32.6 | 0.50 (Rust hyper) |
|  | Of its cores, what asks used | 98% | 58% | 86% | 98% | 98% | — |
| Arm, 2 January | Answers a second | 254,028 | 101,240 | 211,418 | 252,338 | 251,635 | 0.99 (Rust hyper) |
|  | Processor for an answer, µs | 7.85 | 18.48 | 8.25 | 7.13 | 7.53 | **1.10** (Rust hyper) |
|  | The most memory, MB | 12.4 | 41.5 | 25.5 | 24.7 | 32.6 | 0.50 (Rust hyper) |
|  | Of its cores, what asks used | 97% | 56% | 88% | 98% | 98% | — |

### `rate-10`: 10% of what the slowest answers, 100 clients

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Middle answer, ms | 0.117 | 0.191 | 0.137 | 0.112 | 0.117 | 1.05 (Rust hyper) |
|  | 99% within, ms | 0.200 | 0.453 | 0.245 | 0.194 | 0.196 | 1.04 (Rust hyper) |
|  | 99.9% within, ms | 0.494 | 0.818 | 0.450 | 0.627 | 0.613 | **1.10** (Go fasthttp) |
|  | Processor for an answer, µs | 22.12 | 50.86 | 27.23 | 18.96 | 21.97 | **1.17** (Rust hyper) |
|  | The most memory, MB | 6.4 | 15.2 | 10.6 | 6.8 | 17.2 | 0.93 (Rust hyper) |
|  | Of its cores, what asks used | 12% | 15% | 13% | 12% | 12% | — |
| x86-64, 2 January | Middle answer, ms | 0.120 | 0.194 | 0.141 | 0.114 | 0.118 | 1.05 (Rust hyper) |
|  | 99% within, ms | 0.202 | 0.456 | 0.263 | 0.217 | 0.212 | 0.95 (Rust actix-web) |
|  | 99.9% within, ms | 0.551 | 0.800 | 0.540 | 0.659 | 0.807 | 1.02 (Go fasthttp) |
|  | Processor for an answer, µs | 23.52 | 51.12 | 28.65 | 19.75 | 21.87 | **1.19** (Rust hyper) |
|  | The most memory, MB | 6.4 | 15.0 | 10.5 | 6.9 | 17.1 | 0.93 (Rust hyper) |
|  | Of its cores, what asks used | 12% | 15% | 13% | 12% | 12% | — |
| Arm, 1 January | Middle answer, ms | 0.139 | 0.183 | 0.141 | 0.137 | 0.139 | 1.02 (Rust hyper) |
|  | 99% within, ms | 0.303 | 0.531 | 0.369 | 0.343 | 0.381 | 0.88 (Rust hyper) |
|  | 99.9% within, ms | 1.304 | 2.449 | 1.771 | 1.451 | 2.154 | 0.90 (Rust hyper) |
|  | Processor for an answer, µs | 14.11 | 27.55 | 15.31 | 12.06 | 12.83 | **1.17** (Rust hyper) |
|  | The most memory, MB | 5.9 | 14.6 | 9.8 | 5.7 | 16.6 | 1.03 (Rust hyper) |
|  | Of its cores, what asks used | 15% | 17% | 15% | 15% | 15% | — |
| Arm, 2 January | Middle answer, ms | 0.113 | 0.152 | 0.114 | 0.111 | 0.117 | 1.02 (Rust hyper) |
|  | 99% within, ms | 0.219 | 0.385 | 0.219 | 0.224 | 0.225 | 1.00 (Go fasthttp) |
|  | 99.9% within, ms | 0.394 | 0.854 | 0.346 | 0.413 | 0.418 | **1.14** (Go fasthttp) |
|  | Processor for an answer, µs | 12.39 | 25.14 | 13.29 | 10.31 | 11.21 | **1.20** (Rust hyper) |
|  | The most memory, MB | 5.8 | 14.7 | 9.7 | 5.7 | 16.6 | 1.02 (Rust hyper) |
|  | Of its cores, what asks used | 13% | 15% | 13% | 13% | 13% | — |

### `rate-40`: 40% of what the slowest answers, 100 clients

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Middle answer, ms | 0.301 | 0.468 | 0.306 | 0.290 | 0.292 | 1.04 (Rust hyper) |
|  | 99% within, ms | 0.541 | 1.502 | 0.611 | 0.536 | 0.546 | 1.01 (Rust hyper) |
|  | 99.9% within, ms | 1.046 | 2.458 | 1.028 | 1.142 | 1.385 | 1.02 (Go fasthttp) |
|  | Processor for an answer, µs | 16.66 | 34.98 | 19.00 | 15.08 | 16.33 | **1.10** (Rust hyper) |
|  | The most memory, MB | 6.3 | 15.2 | 10.6 | 6.8 | 17.2 | 0.93 (Rust hyper) |
|  | Of its cores, what asks used | 29% | 41% | 31% | 29% | 29% | — |
| x86-64, 2 January | Middle answer, ms | 0.273 | 0.473 | 0.301 | 0.276 | 0.267 | 1.02 (Rust actix-web) |
|  | 99% within, ms | 0.510 | 1.576 | 0.611 | 0.520 | 0.517 | 0.99 (Rust actix-web) |
|  | 99.9% within, ms | 1.291 | 2.911 | 1.023 | 1.142 | 1.311 | **1.26** (Go fasthttp) |
|  | Processor for an answer, µs | 16.70 | 35.51 | 18.89 | 15.23 | 16.21 | **1.10** (Rust hyper) |
|  | The most memory, MB | 6.4 | 15.2 | 10.5 | 7.0 | 17.2 | 0.92 (Rust hyper) |
|  | Of its cores, what asks used | 29% | 41% | 31% | 29% | 29% | — |
| Arm, 1 January | Middle answer, ms | 0.395 | 0.470 | 0.379 | 0.388 | 0.391 | 1.04 (Go fasthttp) |
|  | 99% within, ms | 0.781 | 1.773 | 0.757 | 0.796 | 0.806 | 1.03 (Go fasthttp) |
|  | 99.9% within, ms | 2.076 | 3.173 | 1.648 | 2.719 | 1.931 | **1.26** (Go fasthttp) |
|  | Processor for an answer, µs | 10.86 | 18.71 | 10.61 | 9.56 | 10.03 | **1.14** (Rust hyper) |
|  | The most memory, MB | 5.6 | 14.7 | 9.9 | 5.7 | 16.7 | 0.98 (Rust hyper) |
|  | Of its cores, what asks used | 40% | 43% | 39% | 40% | 40% | — |
| Arm, 2 January | Middle answer, ms | 0.360 | 0.421 | 0.360 | 0.369 | 0.376 | 1.00 (Go fasthttp) |
|  | 99% within, ms | 0.685 | 1.481 | 0.692 | 0.715 | 0.724 | 0.99 (Go fasthttp) |
|  | 99.9% within, ms | 1.173 | 2.505 | 1.056 | 1.269 | 1.289 | **1.11** (Go fasthttp) |
|  | Processor for an answer, µs | 10.60 | 18.33 | 10.40 | 9.27 | 10.08 | **1.14** (Rust hyper) |
|  | The most memory, MB | 6.0 | 14.9 | 9.7 | 5.7 | 16.6 | 1.04 (Rust hyper) |
|  | Of its cores, what asks used | 37% | 41% | 37% | 38% | 39% | — |

### `rate-70`: 70% of what the slowest answers, 100 clients

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Middle answer, ms | 0.535 | 0.802 | 0.547 | 0.535 | 0.530 | 1.01 (Rust actix-web) |
|  | 99% within, ms | 0.902 | 3.182 | 1.152 | 0.918 | 0.897 | 1.01 (Rust actix-web) |
|  | 99.9% within, ms | 2.846 | 5.091 | 2.707 | 3.314 | 3.445 | 1.05 (Go fasthttp) |
|  | Processor for an answer, µs | 16.08 | 32.18 | 17.18 | 14.70 | 16.08 | **1.09** (Rust hyper) |
|  | The most memory, MB | 6.3 | 15.3 | 10.6 | 6.9 | 17.2 | 0.91 (Rust hyper) |
|  | Of its cores, what asks used | 47% | 64% | 48% | 47% | 47% | — |
| x86-64, 2 January | Middle answer, ms | 0.544 | 0.790 | 0.541 | 0.537 | 0.517 | 1.05 (Rust actix-web) |
|  | 99% within, ms | 0.892 | 3.221 | 1.031 | 0.906 | 0.890 | 1.00 (Rust actix-web) |
|  | 99.9% within, ms | 2.932 | 5.969 | 2.656 | 2.547 | 2.871 | **1.15** (Rust hyper) |
|  | Processor for an answer, µs | 16.22 | 32.01 | 17.21 | 14.67 | 16.13 | **1.11** (Rust hyper) |
|  | The most memory, MB | 6.3 | 15.2 | 10.5 | 7.0 | 17.2 | 0.89 (Rust hyper) |
|  | Of its cores, what asks used | 47% | 63% | 47% | 47% | 47% | — |
| Arm, 1 January | Middle answer, ms | 0.644 | 0.804 | 0.633 | 0.650 | 0.649 | 1.02 (Go fasthttp) |
|  | 99% within, ms | 1.521 | 3.509 | 1.578 | 1.738 | 1.631 | 0.96 (Go fasthttp) |
|  | 99.9% within, ms | 4.509 | 5.574 | 4.334 | 5.063 | 4.602 | 1.04 (Go fasthttp) |
|  | Processor for an answer, µs | 10.11 | 17.05 | 9.81 | 9.20 | 9.57 | **1.10** (Rust hyper) |
|  | The most memory, MB | 6.0 | 14.8 | 9.9 | 5.7 | 16.6 | 1.04 (Rust hyper) |
|  | Of its cores, what asks used | 59% | 67% | 60% | 60% | 60% | — |
| Arm, 2 January | Middle answer, ms | 0.632 | 0.718 | 0.622 | 0.659 | 0.657 | 1.02 (Go fasthttp) |
|  | 99% within, ms | 1.428 | 2.975 | 1.412 | 1.536 | 1.576 | 1.01 (Go fasthttp) |
|  | 99.9% within, ms | 4.637 | 4.649 | 2.772 | 4.936 | 4.888 | **1.67** (Go fasthttp) |
|  | Processor for an answer, µs | 10.44 | 17.37 | 9.89 | 9.47 | 10.26 | **1.10** (Rust hyper) |
|  | The most memory, MB | 5.9 | 15.0 | 9.8 | 5.8 | 16.6 | 1.03 (Rust hyper) |
|  | Of its cores, what asks used | 59% | 64% | 58% | 61% | 61% | — |

### `close`: a connection for each request, 50 at a time

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 25,612 | 24,456 | 25,260 | 24,703 | 24,949 | 0.99 (Go fasthttp) |
|  | Processor for an answer, µs | 50.21 | 76.09 | 56.37 | 52.54 | 55.26 | 0.96 (Rust hyper) |
|  | The most memory, MB | 6.8 | 15.0 | 14.6 | 6.0 | 19.2 | **1.13** (Rust hyper) |
|  | Of its cores, what asks used | 100% | 99% | 100% | 100% | 100% | — |
| x86-64, 2 January | Answers a second | 25,627 | 24,481 | 25,341 | 24,434 | 24,929 | 0.99 (Go fasthttp) |
|  | Processor for an answer, µs | 50.47 | 76.67 | 56.82 | 52.55 | 55.60 | 0.96 (Rust hyper) |
|  | The most memory, MB | 6.7 | 14.7 | 14.3 | 6.1 | 19.1 | **1.10** (Rust hyper) |
|  | Of its cores, what asks used | 99% | 99% | 100% | 100% | 100% | — |
| Arm, 1 January | Answers a second | 58,728 | 50,983 | 59,158 | 58,930 | 57,593 | 1.01 (Go fasthttp) |
|  | Processor for an answer, µs | 29.16 | 37.50 | 28.27 | 26.51 | 28.04 | **1.10** (Rust hyper) |
|  | The most memory, MB | 6.3 | 14.4 | 13.8 | 4.8 | 18.5 | **1.31** (Rust hyper) |
|  | Of its cores, what asks used | 99% | 91% | 97% | 99% | 99% | — |
| Arm, 2 January | Answers a second | 62,612 | 50,238 | 62,316 | 62,380 | 61,837 | 1.00 (Rust hyper) |
|  | Processor for an answer, µs | 28.27 | 38.37 | 27.06 | 25.68 | 27.30 | **1.10** (Rust hyper) |
|  | The most memory, MB | 6.3 | 14.3 | 13.6 | 4.8 | 18.5 | **1.32** (Rust hyper) |
|  | Of its cores, what asks used | 99% | 86% | 97% | 99% | 99% | — |

### `json`: orders of 1 KB, a receipt back, 50 clients

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 74,263 | 28,849 | 35,282 | 66,680 | 64,044 | 0.90 (Rust hyper) |
|  | Processor for an answer, µs | 26.93 | 68.70 | 55.92 | 29.98 | 31.24 | 0.90 (Rust hyper) |
|  | The most memory, MB | 7.2 | 15.2 | 15.4 | 5.9 | 17.2 | **1.23** (Rust hyper) |
|  | Of its cores, what asks used | 49% | 23% | 28% | 50% | 49% | — |
| x86-64, 2 January | Answers a second | 75,074 | 28,577 | 35,221 | 65,941 | 64,791 | 0.88 (Rust hyper) |
|  | Processor for an answer, µs | 26.64 | 69.39 | 56.01 | 30.31 | 30.85 | 0.88 (Rust hyper) |
|  | The most memory, MB | 7.3 | 15.2 | 15.5 | 6.1 | 17.3 | **1.20** (Rust hyper) |
|  | Of its cores, what asks used | 48% | 23% | 28% | 50% | 48% | — |
| Arm, 1 January | Answers a second | 119,701 | 51,284 | 58,147 | 130,958 | 126,913 | **1.09** (Rust hyper) |
|  | Processor for an answer, µs | 16.71 | 38.12 | 33.17 | 15.27 | 15.73 | **1.09** (Rust hyper) |
|  | The most memory, MB | 6.7 | 14.5 | 15.1 | 4.8 | 16.5 | **1.40** (Rust hyper) |
|  | Of its cores, what asks used | 44% | 27% | 30% | 55% | 54% | — |
| Arm, 2 January | Answers a second | 122,284 | 49,189 | 57,460 | 128,953 | 126,230 | 1.05 (Rust hyper) |
|  | Processor for an answer, µs | 16.34 | 39.91 | 33.83 | 15.52 | 15.84 | 1.05 (Rust hyper) |
|  | The most memory, MB | 6.8 | 14.8 | 15.0 | 4.8 | 16.6 | **1.40** (Rust hyper) |
|  | Of its cores, what asks used | 43% | 27% | 30% | 51% | 52% | — |

### `upload`: 10 MB sent, its SHA-256 back, 8 clients

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 216 | 213 | 213 | 248 | 227 | **1.15** (Rust hyper) |
|  | Processor for an answer, µs | 9558.01 | 9472.44 | 9488.98 | 8108.65 | 8937.39 | **1.18** (Rust hyper) |
|  | The most memory, MB | 7.1 | 13.7 | 13.7 | 10.0 | 45.2 | 0.71 (Rust hyper) |
|  | Of its cores, what asks used | 18% | 17% | 17% | 29% | 23% | — |
| x86-64, 2 January | Answers a second | 214 | 213 | 213 | 247 | 226 | **1.15** (Rust hyper) |
|  | Processor for an answer, µs | 9727.57 | 9476.88 | 9458.20 | 8203.88 | 8981.40 | **1.19** (Rust hyper) |
|  | The most memory, MB | 6.9 | 13.6 | 13.6 | 10.1 | 43.2 | 0.68 (Rust hyper) |
|  | Of its cores, what asks used | 18% | 19% | 18% | 30% | 22% | — |
| Arm, 1 January | Answers a second | 274 | 300 | 304 | 274 | 265 | **1.11** (Go fasthttp) |
|  | Processor for an answer, µs | 7348.43 | 6664.45 | 6598.68 | 7390.36 | 7659.33 | **1.11** (Go fasthttp) |
|  | The most memory, MB | 6.3 | 13.1 | 12.9 | 8.9 | 42.5 | 0.71 (Rust hyper) |
|  | Of its cores, what asks used | 31% | 34% | 33% | 31% | 30% | — |
| Arm, 2 January | Answers a second | 282 | 318 | 311 | 288 | 285 | **1.12** (Go net/http) |
|  | Processor for an answer, µs | 7122.12 | 6326.72 | 6478.15 | 7009.74 | 7116.26 | **1.13** (Go net/http) |
|  | The most memory, MB | 6.7 | 13.3 | 12.9 | 8.8 | 42.5 | 0.75 (Rust hyper) |
|  | Of its cores, what asks used | 21% | 24% | 28% | 24% | 23% | — |

### `form`: 10 fields and a file of 1 MB, in turn, 50 clients

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 13,256 | 3,825 | 4,208 | 5,145 | 10,456 | 0.79 (Rust actix-web) |
|  | Processor for an answer, µs | 149.89 | 523.63 | 476.25 | 389.90 | 191.46 | 0.78 (Rust actix-web) |
|  | The most memory, MB | 13.3 | 14.7 | 14.8 | 69.7 | 99.2 | 0.90 (Go net/http) |
|  | Of its cores, what asks used | 84% | 20% | 23% | 38% | 69% | — |
| x86-64, 2 January | Answers a second | 12,168 | 3,812 | 4,204 | 4,783 | 9,710 | 0.80 (Rust actix-web) |
|  | Processor for an answer, µs | 164.03 | 525.20 | 476.22 | 419.16 | 206.27 | 0.80 (Rust actix-web) |
|  | The most memory, MB | 13.8 | 14.6 | 14.9 | 68.4 | 93.1 | 0.94 (Go net/http) |
|  | Of its cores, what asks used | 76% | 22% | 24% | 37% | 68% | — |
| Arm, 1 January | Answers a second | 13,009 | 8,052 | 9,204 | 7,238 | 12,452 | 0.96 (Rust actix-web) |
|  | Processor for an answer, µs | 153.97 | 246.17 | 215.66 | 276.75 | 160.93 | 0.96 (Rust actix-web) |
|  | The most memory, MB | 13.2 | 14.2 | 14.2 | 67.8 | 98.6 | 0.93 (Go net/http) |
|  | Of its cores, what asks used | 60% | 39% | 43% | 39% | 61% | — |
| Arm, 2 January | Answers a second | 13,384 | 8,337 | 9,369 | 8,310 | 13,567 | 1.01 (Rust actix-web) |
|  | Processor for an answer, µs | 149.51 | 237.75 | 212.20 | 241.04 | 147.64 | 1.01 (Rust actix-web) |
|  | The most memory, MB | 13.0 | 14.4 | 14.1 | 68.3 | 98.5 | 0.92 (Go fasthttp) |
|  | Of its cores, what asks used | 53% | 34% | 39% | 38% | 59% | — |

### `download`: 10 MB back, written 64 KB at a time, 8 clients

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 476 | 489 | 395 | 479 | 483 | 1.03 (Go net/http) |
|  | Processor for an answer, µs | 4170.70 | 4006.13 | 5069.60 | 4198.87 | 4020.26 | 1.04 (Go net/http) |
|  | The most memory, MB | 7.1 | 14.2 | 13.7 | 94.1 | 19.2 | 0.52 (Go fasthttp) |
|  | Of its cores, what asks used | 93% | 92% | 72% | 53% | 94% | — |
| x86-64, 2 January | Answers a second | 476 | 494 | 394 | 460 | 492 | 1.04 (Go net/http) |
|  | Processor for an answer, µs | 4174.37 | 3962.15 | 5080.05 | 4369.16 | 3963.76 | 1.05 (Go net/http) |
|  | The most memory, MB | 7.1 | 14.2 | 13.7 | 94.1 | 19.3 | 0.52 (Go fasthttp) |
|  | Of its cores, what asks used | 92% | 93% | 71% | 51% | 94% | — |
| Arm, 1 January | Answers a second | 1,082 | 1,115 | 860 | 931 | 1,192 | **1.10** (Rust actix-web) |
|  | Processor for an answer, µs | 1848.36 | 1791.61 | 2310.47 | 2155.37 | 1676.17 | **1.10** (Rust actix-web) |
|  | The most memory, MB | 6.6 | 13.6 | 13.1 | 92.7 | 18.7 | 0.50 (Go fasthttp) |
|  | Of its cores, what asks used | 80% | 82% | 74% | 69% | 88% | — |
| Arm, 2 January | Answers a second | 1,088 | 1,131 | 863 | 971 | 1,182 | **1.09** (Rust actix-web) |
|  | Processor for an answer, µs | 1839.74 | 1764.81 | 2306.62 | 2061.19 | 1690.92 | **1.09** (Rust actix-web) |
|  | The most memory, MB | 6.5 | 13.8 | 12.9 | 92.8 | 18.7 | 0.51 (Go fasthttp) |
|  | Of its cores, what asks used | 78% | 80% | 72% | 69% | 82% | — |

### `events`: an event each 100 ms, 1,000 clients

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Middle answer, ms | 0.920 | 0.598 | 0.590 | 1.237 | 1.180 | **1.56** (Go fasthttp) |
|  | 99% within, ms | 1.610 | 1.126 | 1.565 | 1.991 | 1.970 | **1.43** (Go net/http) |
|  | 99.9% within, ms | 1.810 | 1.389 | 2.384 | 2.073 | 2.060 | **1.30** (Go net/http) |
|  | Processor for an answer, µs | 14.40 | 17.00 | 17.10 | 11.00 | 10.30 | **1.40** (Rust actix-web) |
|  | The most memory, MB | 12.9 | 36.3 | 38.7 | 20.6 | 33.3 | 0.62 (Rust hyper) |
|  | Of its cores, what asks used | 4% | 6% | 6% | 6% | 4% | — |
| x86-64, 2 January | Middle answer, ms | 0.924 | 0.606 | 0.569 | 1.245 | 1.184 | **1.62** (Go fasthttp) |
|  | 99% within, ms | 1.618 | 1.139 | 1.704 | 1.999 | 1.982 | **1.42** (Go net/http) |
|  | 99.9% within, ms | 2.048 | 1.503 | 2.294 | 2.196 | 2.064 | **1.36** (Go net/http) |
|  | Processor for an answer, µs | 14.90 | 19.20 | 18.90 | 11.30 | 10.60 | **1.41** (Rust actix-web) |
|  | The most memory, MB | 12.9 | 36.3 | 38.7 | 20.9 | 33.2 | 0.62 (Rust hyper) |
|  | Of its cores, what asks used | 4% | 6% | 6% | 6% | 4% | — |
| Arm, 1 January | Middle answer, ms | 1.024 | 0.602 | 0.547 | 1.266 | 1.253 | **1.87** (Go fasthttp) |
|  | 99% within, ms | 2.220 | 1.216 | 2.105 | 2.073 | 2.060 | **1.82** (Go net/http) |
|  | 99.9% within, ms | 3.228 | 4.571 | 4.440 | 3.785 | 3.580 | 0.90 (Rust actix-web) |
|  | Processor for an answer, µs | 10.70 | 11.30 | 11.70 | 8.60 | 7.90 | **1.35** (Rust actix-web) |
|  | The most memory, MB | 12.3 | 35.8 | 38.0 | 19.6 | 32.7 | 0.63 (Rust hyper) |
|  | Of its cores, what asks used | 3% | 3% | 3% | 3% | 3% | — |
| Arm, 2 January | Middle answer, ms | 1.061 | 0.592 | 0.539 | 1.249 | 1.262 | **1.97** (Go fasthttp) |
|  | 99% within, ms | 2.294 | 1.131 | 1.614 | 2.048 | 2.003 | **2.03** (Go net/http) |
|  | 99.9% within, ms | 2.875 | 1.262 | 2.228 | 2.515 | 2.138 | **2.28** (Go net/http) |
|  | Processor for an answer, µs | 10.00 | 11.60 | 11.70 | 8.90 | 7.50 | **1.33** (Rust actix-web) |
|  | The most memory, MB | 12.4 | 35.9 | 37.9 | 19.6 | 32.6 | 0.63 (Rust hyper) |
|  | Of its cores, what asks used | 3% | 3% | 3% | 3% | 3% | — |

### `https`: 4 bytes back over TLS, connections kept, 50 clients

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 83,061 | 61,886 | 86,414 | 82,025 | 83,815 | 1.04 (Go fasthttp) |
|  | Processor for an answer, µs | 20.71 | 31.90 | 16.07 | 18.91 | 20.84 | **1.29** (Go fasthttp) |
|  | The most memory, MB | 6.8 | 16.1 | 15.3 | 8.0 | 21.7 | 0.85 (Rust hyper) |
|  | Of its cores, what asks used | 99% | 84% | 98% | 99% | 98% | — |
| x86-64, 2 January | Answers a second | 84,366 | 61,598 | 87,027 | 83,851 | 84,747 | 1.03 (Go fasthttp) |
|  | Processor for an answer, µs | 20.68 | 32.04 | 15.70 | 19.05 | 20.63 | **1.32** (Go fasthttp) |
|  | The most memory, MB | 6.9 | 16.1 | 15.3 | 7.9 | 21.7 | 0.87 (Rust hyper) |
|  | Of its cores, what asks used | 98% | 82% | 98% | 98% | 98% | — |
| Arm, 1 January | Answers a second | 178,316 | 107,360 | 134,874 | 179,986 | 170,325 | 1.01 (Rust hyper) |
|  | Processor for an answer, µs | 10.31 | 17.71 | 9.58 | 9.18 | 10.13 | **1.12** (Rust hyper) |
|  | The most memory, MB | 6.2 | 15.4 | 14.5 | 6.7 | 20.9 | 0.92 (Rust hyper) |
|  | Of its cores, what asks used | 98% | 76% | 86% | 98% | 98% | — |
| Arm, 2 January | Answers a second | 160,182 | 108,017 | 137,991 | 146,990 | 164,533 | 1.03 (Rust actix-web) |
|  | Processor for an answer, µs | 10.76 | 17.79 | 9.26 | 10.06 | 10.44 | **1.16** (Go fasthttp) |
|  | The most memory, MB | 6.2 | 15.6 | 14.4 | 6.7 | 18.8 | 0.93 (Rust hyper) |
|  | Of its cores, what asks used | 98% | 79% | 88% | 98% | 98% | — |

### `log-file`: a line of the log for each answer, to a file, 50 clients

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 127,107 | 49,236 | 89,400 | 108,118 | 95,981 | 0.85 (Rust hyper) |
|  | Processor for an answer, µs | 15.65 | 40.38 | 22.18 | 18.44 | 20.73 | 0.85 (Rust hyper) |
|  | The most memory, MB | 6.4 | 14.9 | 14.5 | 10.0 | 21.2 | 0.64 (Rust hyper) |
|  | Of its cores, what asks used | 95% | 50% | 81% | 89% | 84% | — |
| x86-64, 2 January | Answers a second | 124,842 | 48,924 | 88,940 | 107,381 | 97,296 | 0.86 (Rust hyper) |
|  | Processor for an answer, µs | 15.91 | 40.63 | 22.32 | 18.53 | 20.42 | 0.86 (Rust hyper) |
|  | The most memory, MB | 6.4 | 14.8 | 14.4 | 10.0 | 21.3 | 0.64 (Rust hyper) |
|  | Of its cores, what asks used | 93% | 48% | 80% | 88% | 84% | — |
| Arm, 1 January | Answers a second | 214,432 | 85,666 | 152,406 | 211,466 | 198,464 | 0.99 (Rust hyper) |
|  | Processor for an answer, µs | 9.22 | 22.79 | 12.74 | 9.41 | 10.00 | 0.98 (Rust hyper) |
|  | The most memory, MB | 5.8 | 14.5 | 13.9 | 8.9 | 20.5 | 0.66 (Rust hyper) |
|  | Of its cores, what asks used | 83% | 50% | 74% | 86% | 84% | — |
| Arm, 2 January | Answers a second | 202,913 | 81,864 | 147,195 | 210,476 | 186,026 | 1.04 (Rust hyper) |
|  | Processor for an answer, µs | 9.76 | 23.99 | 13.25 | 9.42 | 10.70 | 1.04 (Rust hyper) |
|  | The most memory, MB | 5.9 | 14.5 | 13.8 | 8.9 | 20.5 | 0.66 (Rust hyper) |
|  | Of its cores, what asks used | 81% | 47% | 71% | 90% | 81% | — |

### `log-network`: a line of the log for each answer over a connection, 10,000 requests a second

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Middle answer, ms | 0.142 | 0.276 | 0.199 | 0.152 | 0.161 | 0.94 (Rust hyper) |
|  | 99% within, ms | 0.265 | 0.717 | 0.407 | 0.307 | 0.315 | 0.86 (Rust hyper) |
|  | 99.9% within, ms | 0.655 | 1.476 | 0.715 | 0.780 | 0.815 | 0.92 (Go fasthttp) |
|  | Processor for an answer, µs | 24.10 | 59.31 | 37.71 | 27.30 | 29.30 | 0.88 (Rust hyper) |
|  | The most memory, MB | 7.6 | 15.2 | 13.9 | 10.8 | 23.3 | 0.71 (Rust hyper) |
|  | Of its cores, what asks used | 15% | 19% | 17% | 16% | 16% | — |
| x86-64, 2 January | Middle answer, ms | 0.145 | 0.280 | 0.203 | 0.154 | 0.160 | 0.94 (Rust hyper) |
|  | 99% within, ms | 0.276 | 0.769 | 0.421 | 0.331 | 0.347 | 0.83 (Rust hyper) |
|  | 99.9% within, ms | 0.837 | 1.653 | 0.899 | 1.085 | 0.975 | 0.93 (Go fasthttp) |
|  | Processor for an answer, µs | 24.60 | 61.40 | 37.80 | 27.70 | 29.60 | 0.89 (Rust hyper) |
|  | The most memory, MB | 7.8 | 15.3 | 13.7 | 10.9 | 23.3 | 0.71 (Rust hyper) |
|  | Of its cores, what asks used | 15% | 20% | 17% | 16% | 16% | — |
| Arm, 1 January | Middle answer, ms | 0.130 | 0.217 | 0.179 | 0.141 | 0.140 | 0.93 (Rust actix-web) |
|  | 99% within, ms | 0.325 | 0.643 | 0.415 | 0.365 | 0.328 | 0.99 (Rust actix-web) |
|  | 99.9% within, ms | 1.918 | 2.105 | 1.164 | 1.226 | 1.009 | **1.90** (Rust actix-web) |
|  | Processor for an answer, µs | 18.60 | 39.51 | 26.50 | 18.80 | 18.70 | 0.99 (Rust actix-web) |
|  | The most memory, MB | 7.2 | 14.5 | 13.2 | 9.7 | 22.7 | 0.74 (Rust hyper) |
|  | Of its cores, what asks used | 14% | 17% | 15% | 14% | 15% | — |
| Arm, 2 January | Middle answer, ms | 0.109 | 0.183 | 0.148 | 0.115 | 0.113 | 0.96 (Rust actix-web) |
|  | 99% within, ms | 0.206 | 0.397 | 0.274 | 0.231 | 0.224 | 0.92 (Rust actix-web) |
|  | 99.9% within, ms | 0.501 | 0.963 | 0.409 | 0.503 | 0.443 | **1.23** (Go fasthttp) |
|  | Processor for an answer, µs | 16.50 | 35.00 | 23.30 | 15.80 | 16.10 | 1.04 (Rust hyper) |
|  | The most memory, MB | 7.2 | 14.7 | 12.9 | 9.7 | 22.5 | 0.74 (Rust hyper) |
|  | Of its cores, what asks used | 12% | 14% | 13% | 12% | 12% | — |

### `ramp`: more and more asked for, 4 bytes back

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answered in time at the most, a second | 124,135 | 65,034 | 111,002 | 130,704 | 124,135 | 1.05 (Rust hyper) |
|  | The rate at which one in a thousand is late | 131,340 | 72,237 | 118,206 | 137,907 | 131,340 | 1.05 (Rust hyper) |
|  | The most memory, MB | 25.3 | 58.3 | 52.1 | 54.1 | 69.1 | 0.49 (Go fasthttp) |
|  | Of its cores, what asks used | 91% | 86% | 90% | 91% | 91% | — |
| x86-64, 2 January | Answered in time at the most, a second | 117,925 | 65,228 | 111,338 | 131,103 | 124,511 | **1.11** (Rust hyper) |
|  | The rate at which one in a thousand is late | 125,153 | 72,457 | 118,566 | 138,327 | 131,740 | **1.11** (Rust hyper) |
|  | The most memory, MB | 24.5 | 58.1 | 50.0 | 54.3 | 69.2 | 0.49 (Go fasthttp) |
|  | Of its cores, what asks used | 86% | 78% | 85% | 87% | 86% | — |
| Arm, 1 January | Answered in time at the most, a second | 169,693 | 89,989 | 158,307 | 192,466 | 203,168 | **1.20** (Rust actix-web) |
|  | The rate at which one in a thousand is late | 182,192 | 102,483 | 170,805 | 204,966 | 204,966 | **1.12** (Rust hyper) |
|  | The most memory, MB | 33.0 | 85.4 | 68.0 | 77.8 | 96.6 | 0.49 (Go fasthttp) |
|  | Of its cores, what asks used | 97% | 94% | 96% | 97% | 97% | — |
| Arm, 2 January | Answered in time at the most, a second | 218,112 | 108,522 | 196,185 | 228,535 | 250,985 | **1.15** (Rust actix-web) |
|  | The rate at which one in a thousand is late | 197,262 | 120,549 | 186,303 | 230,139 | 230,139 | **1.17** (Rust hyper) |
|  | The most memory, MB | 39.6 | 89.3 | 83.0 | 89.3 | 118.5 | 0.48 (Go fasthttp) |
|  | Of its cores, what asks used | 96% | 91% | 94% | 96% | 96% | — |

### `idle-1000`: 1,000 silent clients

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | The most memory, MB | 12.2 | 29.4 | 25.7 | 20.4 | 33.2 | 0.60 (Rust hyper) |
|  | Memory for each client, KB | 6.9 | 18.5 | 17.1 | 16.0 | 18.4 | 0.43 (Rust hyper) |
|  | Of its cores, what asks used | 0% | 0% | 0% | 0% | 0% | — |
| x86-64, 2 January | The most memory, MB | 12.1 | 29.3 | 25.6 | 20.5 | 33.2 | 0.59 (Rust hyper) |
|  | Memory for each client, KB | 6.9 | 17.5 | 17.0 | 16.0 | 18.4 | 0.43 (Rust hyper) |
|  | Of its cores, what asks used | 0% | 0% | 0% | 0% | 0% | — |
| Arm, 1 January | The most memory, MB | 11.5 | 28.5 | 25.0 | 19.2 | 32.6 | 0.60 (Rust hyper) |
|  | Memory for each client, KB | 6.9 | 16.7 | 17.2 | 16.0 | 18.4 | 0.43 (Rust hyper) |
|  | Of its cores, what asks used | 0% | 0% | 0% | 0% | 0% | — |
| Arm, 2 January | The most memory, MB | 11.6 | 28.9 | 24.7 | 19.2 | 32.6 | 0.60 (Rust hyper) |
|  | Memory for each client, KB | 6.9 | 16.6 | 17.0 | 16.0 | 18.4 | 0.43 (Rust hyper) |
|  | Of its cores, what asks used | 0% | 0% | 0% | 0% | 0% | — |

### `idle-10000`: 10,000 silent clients

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | The most memory, MB | 72.5 | 199.2 | 168.7 | 161.0 | 193.2 | 0.45 (Rust hyper) |
|  | Memory for each client, KB | 6.9 | 19.1 | 16.2 | 16.0 | 18.2 | 0.43 (Rust hyper) |
|  | Of its cores, what asks used | 3% | 3% | 3% | 3% | 3% | — |
| x86-64, 2 January | The most memory, MB | 72.4 | 199.0 | 168.8 | 161.1 | 193.2 | 0.45 (Rust hyper) |
|  | Memory for each client, KB | 6.9 | 19.2 | 16.2 | 16.0 | 18.2 | 0.43 (Rust hyper) |
|  | Of its cores, what asks used | 3% | 3% | 3% | 3% | 3% | — |
| Arm, 1 January | The most memory, MB | 71.9 | 202.5 | 168.1 | 159.9 | 192.6 | 0.45 (Rust hyper) |
|  | Memory for each client, KB | 6.9 | 19.5 | 16.2 | 16.0 | 18.2 | 0.43 (Rust hyper) |
|  | Of its cores, what asks used | 2% | 2% | 2% | 2% | 2% | — |
| Arm, 2 January | The most memory, MB | 72.0 | 198.8 | 167.7 | 159.9 | 192.6 | 0.45 (Rust hyper) |
|  | Memory for each client, KB | 6.9 | 19.1 | 16.3 | 16.0 | 18.2 | 0.43 (Rust hyper) |
|  | Of its cores, what asks used | 1% | 2% | 1% | 1% | 2% | — |

### `idle-100000`: 100,000 silent clients

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | The most memory, MB | 672.5 | 1935.5 | 1597.1 | 1568.1 | 1787.5 | 0.43 (Rust hyper) |
|  | Memory for each client, KB | 6.8 | 19.7 | 16.0 | 16.0 | 18.1 | 0.43 (Rust hyper) |
|  | Of its cores, what asks used | 68% | 69% | 67% | 69% | 68% | — |
| x86-64, 2 January | The most memory, MB | 672.4 | 1948.4 | 1597.3 | 1568.0 | 1787.4 | 0.43 (Rust hyper) |
|  | Memory for each client, KB | 6.8 | 19.8 | 16.0 | 16.0 | 18.1 | 0.43 (Rust hyper) |
|  | Of its cores, what asks used | 69% | 72% | 67% | 67% | 68% | — |
| Arm, 1 January | The most memory, MB | 671.7 | 1925.5 | 1596.5 | 1566.6 | 1786.9 | 0.43 (Rust hyper) |
|  | Memory for each client, KB | 6.8 | 19.6 | 16.0 | 16.0 | 18.1 | 0.43 (Rust hyper) |
|  | Of its cores, what asks used | 86% | 85% | 86% | 87% | 86% | — |
| Arm, 2 January | The most memory, MB | 671.7 | 1938.7 | 1596.5 | 1566.6 | 1786.9 | 0.43 (Rust hyper) |
|  | Memory for each client, KB | 6.8 | 19.7 | 16.0 | 16.0 | 18.1 | 0.43 (Rust hyper) |
|  | Of its cores, what asks used | 80% | 74% | 83% | 80% | 79% | — |

## A server of HTTP/2, the first input

### `http2-ping-10`: 4 bytes back over HTTP/2, 10 clients with 100 requests at once

| | | SG | Go net/http | Rust hyper | SG and the best |
|---|---|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 495,377 | 66,875 | 463,446 | 0.94 (Rust hyper) |
|  | Processor for an answer, µs | 4.04 | 29.74 | 4.31 | 0.94 (Rust hyper) |
|  | The most memory, MB | 10.3 | 31.5 | 9.2 | **1.11** (Rust hyper) |
|  | Of its cores, what asks used | 42% | 25% | 40% | — |
| x86-64, 2 January | Answers a second | 433,779 | 56,238 | 401,485 | 0.93 (Rust hyper) |
|  | Processor for an answer, µs | 4.61 | 35.39 | 4.98 | 0.93 (Rust hyper) |
|  | The most memory, MB | 10.0 | 30.8 | 9.5 | **1.06** (Rust hyper) |
|  | Of its cores, what asks used | 43% | 30% | 40% | — |
| Arm, 1 January | Answers a second | 662,414 | 89,102 | 641,674 | 0.97 (Rust hyper) |
|  | Processor for an answer, µs | 3.02 | 22.20 | 3.12 | 0.97 (Rust hyper) |
|  | The most memory, MB | 9.5 | 31.2 | 7.9 | **1.20** (Rust hyper) |
|  | Of its cores, what asks used | 38% | 26% | 38% | — |
| Arm, 2 January | Answers a second | 465,024 | 61,468 | 402,753 | 0.87 (Rust hyper) |
|  | Processor for an answer, µs | 4.30 | 32.16 | 4.96 | 0.87 (Rust hyper) |
|  | The most memory, MB | 9.6 | 31.3 | 7.9 | **1.21** (Rust hyper) |
|  | Of its cores, what asks used | 40% | 26% | 38% | — |

### `http2-rate-10`: 10% of what the slowest answers over HTTP/2, 10 clients with 10 requests at once

| | | SG | Go net/http | Rust hyper | SG and the best |
|---|---|---:|---:|---:|---:|
| x86-64, 1 January | Middle answer, ms | 0.120 | 0.160 | 0.121 | 0.99 (Rust hyper) |
|  | 99% within, ms | 0.179 | 0.376 | 0.174 | 1.03 (Rust hyper) |
|  | 99.9% within, ms | 0.219 | 0.896 | 0.231 | 0.95 (Rust hyper) |
|  | Processor for an answer, µs | 13.18 | 34.43 | 12.36 | **1.07** (Rust hyper) |
|  | The most memory, MB | 6.1 | 14.7 | 5.5 | **1.10** (Rust hyper) |
|  | Of its cores, what asks used | 7% | 9% | 7% | — |
| x86-64, 2 January | Middle answer, ms | 0.110 | 0.178 | 0.104 | **1.06** (Rust hyper) |
|  | 99% within, ms | 0.165 | 0.405 | 0.160 | 1.04 (Rust hyper) |
|  | 99.9% within, ms | 0.230 | 0.834 | 0.381 | 0.60 (Rust hyper) |
|  | Processor for an answer, µs | 16.76 | 49.84 | 14.35 | **1.17** (Rust hyper) |
|  | The most memory, MB | 6.1 | 14.5 | 5.6 | **1.10** (Rust hyper) |
|  | Of its cores, what asks used | 8% | 11% | 8% | — |
| Arm, 1 January | Middle answer, ms | 0.076 | 0.137 | 0.071 | **1.06** (Rust hyper) |
|  | 99% within, ms | 0.128 | 0.394 | 0.122 | 1.05 (Rust hyper) |
|  | 99.9% within, ms | 0.146 | 0.653 | 0.143 | 1.02 (Rust hyper) |
|  | Processor for an answer, µs | 8.19 | 27.65 | 6.51 | **1.26** (Rust hyper) |
|  | The most memory, MB | 5.5 | 13.9 | 4.3 | **1.30** (Rust hyper) |
|  | Of its cores, what asks used | 7% | 9% | 7% | — |
| Arm, 2 January | Middle answer, ms | 0.157 | 0.225 | 0.150 | 1.05 (Rust hyper) |
|  | 99% within, ms | 0.238 | 0.481 | 0.232 | 1.02 (Rust hyper) |
|  | 99.9% within, ms | 0.294 | 1.028 | 0.317 | 0.93 (Rust hyper) |
|  | Processor for an answer, µs | 20.30 | 49.23 | 16.92 | **1.20** (Rust hyper) |
|  | The most memory, MB | 5.6 | 13.9 | 4.3 | **1.29** (Rust hyper) |
|  | Of its cores, what asks used | 12% | 15% | 12% | — |

### `http2-rate-40`: 40% of what the slowest answers over HTTP/2, 10 clients with 10 requests at once

| | | SG | Go net/http | Rust hyper | SG and the best |
|---|---|---:|---:|---:|---:|
| x86-64, 1 January | Middle answer, ms | 0.197 | 0.450 | 0.197 | 1.00 (Rust hyper) |
|  | 99% within, ms | 0.313 | 1.432 | 0.317 | 0.99 (Rust hyper) |
|  | 99.9% within, ms | 0.463 | 2.048 | 0.439 | 1.05 (Rust hyper) |
|  | Processor for an answer, µs | 6.82 | 29.17 | 5.69 | **1.20** (Rust hyper) |
|  | The most memory, MB | 6.4 | 15.0 | 5.7 | **1.11** (Rust hyper) |
|  | Of its cores, what asks used | 15% | 26% | 15% | — |
| x86-64, 2 January | Middle answer, ms | 0.187 | 0.577 | 0.174 | **1.07** (Rust hyper) |
|  | 99% within, ms | 0.308 | 1.536 | 0.301 | 1.02 (Rust hyper) |
|  | 99.9% within, ms | 0.492 | 2.252 | 0.416 | **1.18** (Rust hyper) |
|  | Processor for an answer, µs | 9.52 | 40.76 | 8.00 | **1.19** (Rust hyper) |
|  | The most memory, MB | 6.4 | 14.7 | 5.8 | **1.11** (Rust hyper) |
|  | Of its cores, what asks used | 17% | 31% | 16% | — |
| Arm, 1 January | Middle answer, ms | 0.159 | 0.503 | 0.154 | 1.03 (Rust hyper) |
|  | 99% within, ms | 0.314 | 1.440 | 0.304 | 1.03 (Rust hyper) |
|  | 99.9% within, ms | 0.348 | 2.207 | 0.357 | 0.98 (Rust hyper) |
|  | Processor for an answer, µs | 5.36 | 24.51 | 4.15 | **1.29** (Rust hyper) |
|  | The most memory, MB | 6.0 | 14.5 | 4.5 | **1.34** (Rust hyper) |
|  | Of its cores, what asks used | 18% | 29% | 18% | — |
| Arm, 2 January | Middle answer, ms | 0.262 | 0.484 | 0.245 | **1.07** (Rust hyper) |
|  | 99% within, ms | 0.461 | 1.548 | 0.419 | **1.10** (Rust hyper) |
|  | 99.9% within, ms | 0.552 | 2.321 | 0.544 | 1.02 (Rust hyper) |
|  | Processor for an answer, µs | 11.04 | 34.13 | 8.58 | **1.29** (Rust hyper) |
|  | The most memory, MB | 5.9 | 14.2 | 4.5 | **1.32** (Rust hyper) |
|  | Of its cores, what asks used | 25% | 36% | 24% | — |

### `http2-rate-70`: 70% of what the slowest answers over HTTP/2, 10 clients with 10 requests at once

| | | SG | Go net/http | Rust hyper | SG and the best |
|---|---|---:|---:|---:|---:|
| x86-64, 1 January | Middle answer, ms | 0.245 | 1.045 | 0.236 | 1.04 (Rust hyper) |
|  | 99% within, ms | 0.441 | 3.107 | 0.429 | 1.03 (Rust hyper) |
|  | 99.9% within, ms | 0.687 | 4.452 | 0.676 | 1.02 (Rust hyper) |
|  | Processor for an answer, µs | 6.06 | 31.38 | 5.16 | **1.18** (Rust hyper) |
|  | The most memory, MB | 6.6 | 15.4 | 5.8 | **1.15** (Rust hyper) |
|  | Of its cores, what asks used | 23% | 43% | 22% | — |
| x86-64, 2 January | Middle answer, ms | 0.251 | 1.182 | 0.248 | 1.01 (Rust hyper) |
|  | 99% within, ms | 0.452 | 3.717 | 0.441 | 1.03 (Rust hyper) |
|  | 99.9% within, ms | 0.649 | 5.293 | 0.699 | 0.93 (Rust hyper) |
|  | Processor for an answer, µs | 7.51 | 41.39 | 6.41 | **1.17** (Rust hyper) |
|  | The most memory, MB | 6.7 | 15.1 | 5.8 | **1.16** (Rust hyper) |
|  | Of its cores, what asks used | 24% | 50% | 22% | — |
| Arm, 1 January | Middle answer, ms | 0.231 | 1.131 | 0.228 | 1.01 (Rust hyper) |
|  | 99% within, ms | 0.433 | 3.787 | 0.451 | 0.96 (Rust hyper) |
|  | 99.9% within, ms | 0.516 | 5.822 | 0.531 | 0.97 (Rust hyper) |
|  | Processor for an answer, µs | 4.85 | 24.89 | 3.80 | **1.28** (Rust hyper) |
|  | The most memory, MB | 6.1 | 14.7 | 4.6 | **1.34** (Rust hyper) |
|  | Of its cores, what asks used | 28% | 48% | 27% | — |
| Arm, 2 January | Middle answer, ms | 0.367 | 1.063 | 0.346 | **1.06** (Rust hyper) |
|  | 99% within, ms | 0.604 | 3.822 | 0.572 | 1.05 (Rust hyper) |
|  | 99.9% within, ms | 0.782 | 5.579 | 0.748 | 1.05 (Rust hyper) |
|  | Processor for an answer, µs | 8.07 | 33.15 | 6.57 | **1.23** (Rust hyper) |
|  | The most memory, MB | 6.2 | 14.7 | 4.5 | **1.38** (Rust hyper) |
|  | Of its cores, what asks used | 33% | 54% | 32% | — |

### `http2-page`: the 48 parts of a page at once over HTTP/2, 8 of them of 100 KB, one browser

| | | SG | Go net/http | Rust hyper | SG and the best |
|---|---|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 76,570 | 23,725 | 59,789 | 0.78 (Rust hyper) |
|  | Middle page, its small answers there, ms | 0.468 | 1.464 | 0.507 | 0.92 (Rust hyper) |
|  | 99% of pages, their small answers there, ms | 0.551 | 2.408 | 0.571 | 0.96 (Rust hyper) |
|  | Middle page, all of it there, ms | 0.607 | 1.946 | 0.787 | 0.77 (Rust hyper) |
|  | 99% of pages, all of them there, ms | 0.690 | 2.650 | 0.875 | 0.79 (Rust hyper) |
|  | Processor for an answer, µs | 17.07 | 56.40 | 15.25 | **1.12** (Rust hyper) |
|  | The most memory, MB | 14.4 | 15.1 | 6.7 | **2.15** (Rust hyper) |
|  | Of its cores, what asks used | 24% | 15% | 27% | — |
| x86-64, 2 January | Answers a second | 61,116 | 18,505 | 39,346 | 0.64 (Rust hyper) |
|  | Middle page, its small answers there, ms | 0.557 | 2.245 | 0.688 | 0.81 (Rust hyper) |
|  | 99% of pages, their small answers there, ms | 0.643 | 3.088 | 0.731 | 0.88 (Rust hyper) |
|  | Middle page, all of it there, ms | 0.762 | 2.494 | 1.198 | 0.64 (Rust hyper) |
|  | 99% of pages, all of them there, ms | 0.835 | 3.248 | 1.258 | 0.66 (Rust hyper) |
|  | Processor for an answer, µs | 22.12 | 77.09 | 24.12 | 0.92 (Rust hyper) |
|  | The most memory, MB | 11.6 | 14.8 | 6.7 | **1.72** (Rust hyper) |
|  | Of its cores, what asks used | 22% | 15% | 27% | — |
| Arm, 1 January | Answers a second | 87,900 | 29,528 | 70,260 | 0.80 (Rust hyper) |
|  | Middle page, its small answers there, ms | 0.394 | 1.081 | 0.452 | 0.87 (Rust hyper) |
|  | 99% of pages, their small answers there, ms | 0.433 | 1.937 | 0.480 | 0.90 (Rust hyper) |
|  | Middle page, all of it there, ms | 0.533 | 1.548 | 0.672 | 0.79 (Rust hyper) |
|  | 99% of pages, all of them there, ms | 0.574 | 2.114 | 0.704 | 0.82 (Rust hyper) |
|  | Processor for an answer, µs | 15.67 | 43.47 | 13.07 | **1.20** (Rust hyper) |
|  | The most memory, MB | 12.7 | 14.2 | 5.4 | **2.37** (Rust hyper) |
|  | Of its cores, what asks used | 21% | 13% | 26% | — |
| Arm, 2 January | Answers a second | 49,253 | 16,889 | 37,442 | 0.76 (Rust hyper) |
|  | Middle page, its small answers there, ms | 0.665 | 1.952 | 0.840 | 0.79 (Rust hyper) |
|  | 99% of pages, their small answers there, ms | 0.759 | 3.350 | 0.946 | 0.80 (Rust hyper) |
|  | Middle page, all of it there, ms | 0.929 | 2.724 | 1.235 | 0.75 (Rust hyper) |
|  | 99% of pages, all of them there, ms | 1.036 | 3.654 | 1.475 | 0.70 (Rust hyper) |
|  | Processor for an answer, µs | 26.55 | 76.09 | 25.24 | 1.05 (Rust hyper) |
|  | The most memory, MB | 12.3 | 14.3 | 5.4 | **2.29** (Rust hyper) |
|  | Of its cores, what asks used | 23% | 13% | 26% | — |

### `http2-large`: 1 MB back over HTTP/2, 8 clients with 10 requests at once

| | | SG | Go net/http | Rust hyper | SG and the best |
|---|---|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 4,753 | 3,109 | 4,597 | 0.97 (Rust hyper) |
|  | Processor for an answer, µs | 420.04 | 638.99 | 434.96 | 0.97 (Rust hyper) |
|  | The most memory, MB | 11.8 | 16.6 | 6.7 | **1.76** (Rust hyper) |
|  | Of its cores, what asks used | 59% | 57% | 69% | — |
| x86-64, 2 January | Answers a second | 3,292 | 2,014 | 2,496 | 0.76 (Rust hyper) |
|  | Processor for an answer, µs | 606.03 | 987.27 | 801.22 | 0.76 (Rust hyper) |
|  | The most memory, MB | 13.4 | 15.8 | 6.7 | **2.00** (Rust hyper) |
|  | Of its cores, what asks used | 53% | 61% | 64% | — |
| Arm, 1 January | Answers a second | 9,648 | 4,887 | 7,533 | 0.78 (Rust hyper) |
|  | Processor for an answer, µs | 206.56 | 400.06 | 265.35 | 0.78 (Rust hyper) |
|  | The most memory, MB | 12.4 | 15.8 | 5.4 | **2.30** (Rust hyper) |
|  | Of its cores, what asks used | 81% | 59% | 71% | — |
| Arm, 2 January | Answers a second | 4,307 | 3,234 | 5,534 | **1.28** (Rust hyper) |
|  | Processor for an answer, µs | 462.88 | 609.50 | 361.16 | **1.28** (Rust hyper) |
|  | The most memory, MB | 10.7 | 15.5 | 5.4 | **1.97** (Rust hyper) |
|  | Of its cores, what asks used | 50% | 54% | 69% | — |

### `http2-headers`: 30 headers over HTTP/2, the same in each request, 10 clients with 100 at once

| | | SG | Go net/http | Rust hyper | SG and the best |
|---|---|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 193,545 | 39,212 | 213,586 | **1.10** (Rust hyper) |
|  | Processor for an answer, µs | 10.32 | 50.67 | 9.36 | **1.10** (Rust hyper) |
|  | The most memory, MB | 6.1 | 39.9 | 15.5 | 0.40 (Rust hyper) |
|  | Of its cores, what asks used | 80% | 18% | 43% | — |
| x86-64, 2 January | Answers a second | 157,575 | 34,939 | 207,185 | **1.31** (Rust hyper) |
|  | Processor for an answer, µs | 12.67 | 56.89 | 9.61 | **1.32** (Rust hyper) |
|  | The most memory, MB | 6.2 | 39.5 | 15.0 | 0.41 (Rust hyper) |
|  | Of its cores, what asks used | 88% | 21% | 46% | — |
| Arm, 1 January | Answers a second | 261,894 | 53,615 | 306,312 | **1.17** (Rust hyper) |
|  | Processor for an answer, µs | 7.63 | 36.77 | 6.48 | **1.18** (Rust hyper) |
|  | The most memory, MB | 5.6 | 40.1 | 13.4 | 0.42 (Rust hyper) |
|  | Of its cores, what asks used | 75% | 18% | 44% | — |
| Arm, 2 January | Answers a second | 174,858 | 37,993 | 196,373 | **1.12** (Rust hyper) |
|  | Processor for an answer, µs | 11.43 | 51.85 | 10.18 | **1.12** (Rust hyper) |
|  | The most memory, MB | 5.6 | 39.2 | 13.9 | 0.41 (Rust hyper) |
|  | Of its cores, what asks used | 73% | 19% | 43% | — |

## A server of files, the first input

### `small-50`: 1,000 files of 1 KB, 50 clients

| | | SG | Go net/http | Rust ServeDir | Rust hyper | nginx | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 193,382 | 85,651 | 35,468 | 42,889 | 225,568 | 0.44 (Go net/http) |
|  | Processor for an answer, µs | 10.34 | 22.93 | 53.80 | 43.88 | 8.86 | 0.45 (Go net/http) |
|  | The most memory, MB | 4.2 | 14.7 | 86.9 | 8.1 | 6.4 | 0.52 (Rust hyper) |
|  | Of its cores, what asks used | 49% | 40% | 18% | 22% | 67% | — |
| x86-64, 2 January | Answers a second | 67,020 | 26,461 | 13,376 | 15,635 | 63,708 | 0.39 (Go net/http) |
|  | Processor for an answer, µs | 29.84 | 74.99 | 140.25 | 120.37 | 31.38 | 0.40 (Go net/http) |
|  | The most memory, MB | 4.2 | 14.5 | 67.1 | 6.5 | 6.4 | 0.65 (Rust hyper) |
|  | Of its cores, what asks used | 39% | 32% | 17% | 20% | 51% | — |
| Arm, 1 January | Answers a second | 119,646 | 47,504 | 22,724 | 29,219 | 154,952 | 0.40 (Go net/http) |
|  | Processor for an answer, µs | 16.71 | 41.05 | 83.96 | 65.51 | 12.89 | 0.41 (Go net/http) |
|  | The most memory, MB | 3.8 | 14.0 | 68.0 | 6.2 | 6.0 | 0.62 (Rust hyper) |
|  | Of its cores, what asks used | 36% | 27% | 14% | 17% | 57% | — |
| Arm, 2 January | Answers a second | 117,617 | 46,074 | 22,590 | 28,178 | 154,286 | 0.39 (Go net/http) |
|  | Processor for an answer, µs | 17.00 | 42.36 | 83.93 | 67.78 | 12.96 | 0.40 (Go net/http) |
|  | The most memory, MB | 3.8 | 14.0 | 64.9 | 6.0 | 6.0 | 0.63 (Rust hyper) |
|  | Of its cores, what asks used | 37% | 28% | 16% | 19% | 58% | — |

### `small-1000`: 1,000 files of 1 KB, 1,000 clients

| | | SG | Go net/http | Rust ServeDir | Rust hyper | nginx | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 183,524 | 76,840 | 33,653 | 40,431 | 210,030 | 0.42 (Go net/http) |
|  | Processor for an answer, µs | 10.89 | 23.84 | 56.28 | 47.09 | 9.52 | 0.46 (Go net/http) |
|  | The most memory, MB | 19.8 | 56.4 | 168.1 | 42.8 | 6.9 | 0.46 (Rust hyper) |
|  | Of its cores, what asks used | 48% | 37% | 18% | 22% | 66% | — |
| x86-64, 2 January | Answers a second | 61,785 | 24,743 | 12,005 | 14,518 | 63,391 | 0.40 (Go net/http) |
|  | Processor for an answer, µs | 32.40 | 80.99 | 156.19 | 131.29 | 31.55 | 0.40 (Go net/http) |
|  | The most memory, MB | 19.0 | 57.0 | 137.7 | 35.4 | 6.9 | 0.54 (Rust hyper) |
|  | Of its cores, what asks used | 45% | 32% | 16% | 19% | 51% | — |
| Arm, 1 January | Answers a second | 110,943 | 40,696 | 20,014 | 25,602 | 138,490 | 0.37 (Go net/http) |
|  | Processor for an answer, µs | 18.03 | 46.71 | 95.08 | 74.88 | 14.43 | 0.39 (Go net/http) |
|  | The most memory, MB | 21.1 | 56.3 | 100.7 | 36.0 | 6.5 | 0.58 (Rust hyper) |
|  | Of its cores, what asks used | 40% | 26% | 15% | 18% | 60% | — |
| Arm, 2 January | Answers a second | 108,407 | 39,582 | 20,319 | 23,971 | 141,525 | 0.37 (Go net/http) |
|  | Processor for an answer, µs | 18.45 | 47.98 | 93.90 | 80.06 | 14.12 | 0.38 (Go net/http) |
|  | The most memory, MB | 21.6 | 56.2 | 154.2 | 35.2 | 6.5 | 0.61 (Rust hyper) |
|  | Of its cores, what asks used | 41% | 27% | 17% | 19% | 61% | — |

### `middle-50`: 100 files of 64 KB, 50 clients

| | | SG | Go net/http | Rust ServeDir | Rust hyper | nginx | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 120,745 | 77,130 | 26,186 | 28,505 | 143,356 | 0.64 (Go net/http) |
|  | Processor for an answer, µs | 16.55 | 25.04 | 74.50 | 68.44 | 13.19 | 0.66 (Go net/http) |
|  | The most memory, MB | 3.7 | 14.8 | 98.0 | 16.1 | 6.4 | 0.25 (Go net/http) |
|  | Of its cores, what asks used | 77% | 55% | 23% | 25% | 89% | — |
| x86-64, 2 January | Answers a second | 42,216 | 24,716 | 11,336 | 12,207 | 51,435 | 0.59 (Go net/http) |
|  | Processor for an answer, µs | 47.35 | 80.01 | 167.87 | 157.54 | 38.64 | 0.59 (Go net/http) |
|  | The most memory, MB | 3.8 | 14.5 | 64.2 | 13.0 | 6.4 | 0.29 (Rust hyper) |
|  | Of its cores, what asks used | 64% | 42% | 21% | 22% | 77% | — |
| Arm, 1 January | Answers a second | 105,403 | 49,093 | 17,650 | 19,386 | 118,468 | 0.47 (Go net/http) |
|  | Processor for an answer, µs | 18.93 | 39.50 | 109.46 | 100.07 | 15.43 | 0.48 (Go net/http) |
|  | The most memory, MB | 3.4 | 14.0 | 66.5 | 13.3 | 6.0 | 0.25 (Rust hyper) |
|  | Of its cores, what asks used | 89% | 50% | 20% | 22% | 96% | — |
| Arm, 2 January | Answers a second | 99,510 | 47,213 | 17,992 | 19,125 | 117,254 | 0.47 (Go net/http) |
|  | Processor for an answer, µs | 20.06 | 41.05 | 107.71 | 101.86 | 15.75 | 0.49 (Go net/http) |
|  | The most memory, MB | 3.4 | 14.1 | 67.0 | 12.7 | 6.0 | 0.27 (Rust hyper) |
|  | Of its cores, what asks used | 88% | 48% | 21% | 23% | 96% | — |

### `middle-1000`: 100 files of 64 KB, 1,000 clients

| | | SG | Go net/http | Rust ServeDir | Rust hyper | nginx | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 120,872 | 68,624 | 24,492 | 27,893 | 147,182 | 0.57 (Go net/http) |
|  | Processor for an answer, µs | 16.53 | 26.70 | 80.15 | 70.16 | 13.55 | 0.62 (Go net/http) |
|  | The most memory, MB | 10.0 | 56.8 | 195.6 | 97.4 | 6.9 | 0.18 (Go net/http) |
|  | Of its cores, what asks used | 75% | 50% | 24% | 26% | 94% | — |
| x86-64, 2 January | Answers a second | 40,271 | 23,293 | 9,846 | 11,100 | 49,962 | 0.58 (Go net/http) |
|  | Processor for an answer, µs | 49.72 | 85.99 | 194.40 | 175.23 | 40.05 | 0.58 (Go net/http) |
|  | The most memory, MB | 9.8 | 56.6 | 137.2 | 71.9 | 6.9 | 0.17 (Go net/http) |
|  | Of its cores, what asks used | 62% | 42% | 19% | 22% | 76% | — |
| Arm, 1 January | Answers a second | 88,474 | 41,781 | 15,650 | 17,004 | 104,757 | 0.47 (Go net/http) |
|  | Processor for an answer, µs | 22.61 | 45.95 | 124.02 | 115.51 | 17.21 | 0.49 (Go net/http) |
|  | The most memory, MB | 9.7 | 56.5 | 150.9 | 75.5 | 6.5 | 0.17 (Go net/http) |
|  | Of its cores, what asks used | 80% | 47% | 19% | 21% | 97% | — |
| Arm, 2 January | Answers a second | 83,939 | 39,787 | 15,183 | 16,519 | 111,562 | 0.47 (Go net/http) |
|  | Processor for an answer, µs | 23.83 | 47.95 | 127.91 | 118.65 | 16.94 | 0.50 (Go net/http) |
|  | The most memory, MB | 9.7 | 56.3 | 145.8 | 74.1 | 6.5 | 0.17 (Go net/http) |
|  | Of its cores, what asks used | 79% | 46% | 21% | 23% | 97% | — |

### `large-50`: 20 files of 1 MB, 50 clients

| | | SG | Go net/http | Rust ServeDir | Rust hyper | nginx | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 16,669 | 19,198 | 3,780 | 3,727 | 18,004 | **1.15** (Go net/http) |
|  | Processor for an answer, µs | 60.08 | 99.98 | 519.28 | 528.36 | 60.48 | 0.60 (Go net/http) |
|  | The most memory, MB | 3.7 | 14.6 | 90.5 | 18.2 | 6.4 | 0.25 (Go net/http) |
|  | Of its cores, what asks used | 98% | 94% | 35% | 34% | 98% | — |
| x86-64, 2 January | Answers a second | 8,498 | 7,796 | 1,794 | 1,773 | 9,060 | 0.92 (Go net/http) |
|  | Processor for an answer, µs | 160.39 | 254.36 | 1078.45 | 1094.45 | 152.60 | 0.63 (Go net/http) |
|  | The most memory, MB | 3.8 | 14.7 | 53.6 | 14.4 | 6.4 | 0.26 (Rust hyper) |
|  | Of its cores, what asks used | 98% | 85% | 34% | 33% | 97% | — |
| Arm, 1 January | Answers a second | 10,582 | 12,155 | 2,670 | 2,534 | 10,689 | **1.15** (Go net/http) |
|  | Processor for an answer, µs | 66.37 | 103.66 | 727.37 | 768.71 | 56.53 | 0.64 (Go net/http) |
|  | The most memory, MB | 3.4 | 14.0 | 56.0 | 14.7 | 6.0 | 0.24 (Go net/http) |
|  | Of its cores, what asks used | 98% | 98% | 29% | 27% | 98% | — |
| Arm, 2 January | Answers a second | 10,547 | 12,376 | 2,591 | 2,574 | 10,773 | **1.17** (Go net/http) |
|  | Processor for an answer, µs | 68.81 | 99.71 | 747.26 | 756.92 | 63.61 | 0.69 (Go net/http) |
|  | The most memory, MB | 3.4 | 14.1 | 51.4 | 14.6 | 6.0 | 0.24 (Go net/http) |
|  | Of its cores, what asks used | 98% | 98% | 30% | 28% | 98% | — |

### `large-1000`: 20 files of 1 MB, 1,000 clients

| | | SG | Go net/http | Rust ServeDir | Rust hyper | nginx | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 16,899 | 19,084 | 3,324 | 3,454 | 17,212 | **1.13** (Go net/http) |
|  | Processor for an answer, µs | 58.74 | 103.58 | 600.18 | 579.65 | 52.52 | 0.57 (Go net/http) |
|  | The most memory, MB | 9.7 | 97.7 | 219.1 | 156.4 | 6.9 | 0.10 (Go net/http) |
|  | Of its cores, what asks used | 98% | 97% | 33% | 34% | 98% | — |
| x86-64, 2 January | Answers a second | 7,209 | 7,780 | 1,656 | 1,669 | 9,572 | **1.08** (Go net/http) |
|  | Processor for an answer, µs | 145.43 | 253.60 | 1194.16 | 1186.82 | 197.34 | 0.57 (Go net/http) |
|  | The most memory, MB | 9.6 | 75.9 | 181.3 | 142.7 | 9.7 | 0.13 (Go net/http) |
|  | Of its cores, what asks used | 98% | 90% | 39% | 40% | 98% | — |
| Arm, 1 January | Answers a second | 9,711 | 11,953 | 2,501 | 2,467 | 10,541 | **1.23** (Go net/http) |
|  | Processor for an answer, µs | 66.01 | 128.59 | 792.48 | 805.06 | 62.62 | 0.51 (Go net/http) |
|  | The most memory, MB | 9.7 | 102.1 | 183.5 | 140.4 | 6.5 | 0.09 (Go net/http) |
|  | Of its cores, what asks used | 98% | 98% | 28% | 28% | 98% | — |
| Arm, 2 January | Answers a second | 9,545 | 11,896 | 2,404 | 2,346 | 9,961 | **1.25** (Go net/http) |
|  | Processor for an answer, µs | 68.83 | 133.09 | 824.56 | 845.77 | 65.55 | 0.52 (Go net/http) |
|  | The most memory, MB | 9.5 | 98.4 | 183.7 | 133.5 | 6.5 | 0.10 (Go net/http) |
|  | Of its cores, what asks used | 98% | 98% | 29% | 28% | 98% | — |

### `huge`: a file of 1 GB, one client

| | | SG | Go net/http | Rust ServeDir | Rust hyper | nginx | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Megabytes a second | 6,779 | 6,813 | 3,359 | 3,247 | 6,743 | 1.01 (Go net/http) |
|  | Processor for a megabyte, µs | 32.9 | 39.0 | 452.9 | 460.9 | 29.6 | 0.84 (Go net/http) |
|  | The most memory, MB | 3.4 | 8.6 | 14.4 | 4.3 | 6.3 | 0.80 (Rust hyper) |
|  | Of its cores, what asks used | 99% | 98% | 40% | 39% | 98% | — |
| x86-64, 2 January | Megabytes a second | 2,559 | 3,117 | 1,465 | 1,430 | 5,572 | **1.22** (Go net/http) |
|  | Processor for a megabyte, µs | 63.6 | 83.8 | 947.6 | 972.2 | 61.3 | 0.76 (Go net/http) |
|  | The most memory, MB | 3.4 | 8.3 | 13.4 | 4.1 | 6.3 | 0.83 (Rust hyper) |
|  | Of its cores, what asks used | 99% | 99% | 76% | 77% | 98% | — |
| Arm, 1 January | Megabytes a second | 5,628 | 5,721 | 2,785 | 2,897 | 5,691 | 1.02 (Go net/http) |
|  | Processor for a megabyte, µs | 35.5 | 34.3 | 510.1 | 495.0 | 26.5 | 1.03 (Go net/http) |
|  | The most memory, MB | 3.0 | 7.8 | 13.2 | 3.3 | 6.0 | 0.91 (Rust hyper) |
|  | Of its cores, what asks used | 99% | 98% | 54% | 52% | 99% | — |
| Arm, 2 January | Megabytes a second | 5,514 | 5,638 | 2,927 | 2,491 | 5,629 | 1.02 (Go net/http) |
|  | Processor for a megabyte, µs | 36.2 | 35.2 | 489.7 | 554.0 | 27.8 | 1.03 (Go net/http) |
|  | The most memory, MB | 3.1 | 7.9 | 13.3 | 3.3 | 6.0 | 0.92 (Rust hyper) |
|  | Of its cores, what asks used | 98% | 99% | 52% | 49% | 99% | — |

### `range`: 4 KB at random places of a file of 1 GB, 50 clients

| | | SG | Go net/http | Rust ServeDir | Rust hyper | nginx | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 164,498 | 77,584 | 28,717 | 34,404 | 202,019 | 0.47 (Go net/http) |
|  | Processor for an answer, µs | 12.14 | 25.25 | 66.27 | 55.02 | 9.90 | 0.48 (Go net/http) |
|  | The most memory, MB | 8.0 | 14.8 | 35.1 | 9.1 | 6.4 | 0.88 (Rust hyper) |
|  | Of its cores, what asks used | 48% | 40% | 17% | 19% | 72% | — |
| x86-64, 2 January | Answers a second | 60,150 | 24,051 | 11,228 | 12,746 | 59,987 | 0.40 (Go net/http) |
|  | Processor for an answer, µs | 33.23 | 82.49 | 163.71 | 145.77 | 33.34 | 0.40 (Go net/http) |
|  | The most memory, MB | 6.8 | 14.6 | 29.3 | 7.9 | 6.4 | 0.87 (Rust hyper) |
|  | Of its cores, what asks used | 39% | 31% | 15% | 17% | 53% | — |
| Arm, 1 January | Answers a second | 101,591 | 44,568 | 19,249 | 22,670 | 157,651 | 0.44 (Go net/http) |
|  | Processor for an answer, µs | 19.68 | 43.75 | 98.40 | 83.72 | 12.68 | 0.45 (Go net/http) |
|  | The most memory, MB | 7.0 | 14.1 | 26.9 | 7.4 | 6.0 | 0.95 (Rust hyper) |
|  | Of its cores, what asks used | 35% | 28% | 13% | 16% | 67% | — |
| Arm, 2 January | Answers a second | 102,068 | 42,665 | 19,154 | 22,362 | 151,233 | 0.42 (Go net/http) |
|  | Processor for an answer, µs | 19.59 | 45.70 | 98.72 | 85.23 | 13.18 | 0.43 (Go net/http) |
|  | The most memory, MB | 7.6 | 14.1 | 28.0 | 7.3 | 6.0 | 1.05 (Rust hyper) |
|  | Of its cores, what asks used | 37% | 28% | 15% | 16% | 67% | — |

### `fresh`: files the client has already, 50 clients

| | | SG | Go net/http | Rust ServeDir | Rust hyper | nginx | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 216,966 | 112,796 | 48,186 | 65,104 | 259,799 | 0.52 (Go net/http) |
|  | Processor for an answer, µs | 9.21 | 17.27 | 39.22 | 29.19 | 7.69 | 0.53 (Go net/http) |
|  | The most memory, MB | 3.9 | 14.3 | 25.6 | 7.0 | 6.4 | 0.56 (Rust hyper) |
|  | Of its cores, what asks used | 50% | 35% | 16% | 20% | 72% | — |
| x86-64, 2 January | Answers a second | 73,938 | 35,843 | 19,007 | 25,827 | 86,361 | 0.48 (Go net/http) |
|  | Processor for an answer, µs | 27.05 | 55.13 | 98.89 | 73.62 | 23.16 | 0.49 (Go net/http) |
|  | The most memory, MB | 3.9 | 13.9 | 25.0 | 6.5 | 6.4 | 0.60 (Rust hyper) |
|  | Of its cores, what asks used | 43% | 29% | 15% | 20% | 62% | — |
| Arm, 1 January | Answers a second | 142,641 | 64,169 | 32,055 | 44,808 | 186,854 | 0.45 (Go net/http) |
|  | Processor for an answer, µs | 14.02 | 30.31 | 59.40 | 43.02 | 10.70 | 0.46 (Go net/http) |
|  | The most memory, MB | 3.6 | 13.6 | 23.3 | 6.4 | 6.0 | 0.56 (Rust hyper) |
|  | Of its cores, what asks used | 40% | 26% | 13% | 17% | 60% | — |
| Arm, 2 January | Answers a second | 136,187 | 62,270 | 32,163 | 43,758 | 179,483 | 0.46 (Go net/http) |
|  | Processor for an answer, µs | 14.68 | 31.22 | 59.27 | 43.90 | 11.13 | 0.47 (Go net/http) |
|  | The most memory, MB | 3.6 | 13.6 | 25.2 | 6.1 | 6.0 | 0.58 (Rust hyper) |
|  | Of its cores, what asks used | 41% | 28% | 15% | 19% | 61% | — |

### `many`: 10,000 files of 4 KB, 50 clients

| | | SG | Go net/http | Rust ServeDir | Rust hyper | nginx | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 174,064 | 83,280 | 34,711 | 40,969 | 206,309 | 0.48 (Go net/http) |
|  | Processor for an answer, µs | 11.48 | 23.41 | 55.23 | 46.13 | 9.69 | 0.49 (Go net/http) |
|  | The most memory, MB | 5.3 | 14.8 | 90.9 | 10.2 | 6.4 | 0.52 (Rust hyper) |
|  | Of its cores, what asks used | 49% | 40% | 19% | 22% | 69% | — |
| x86-64, 2 January | Answers a second | 60,626 | 25,969 | 13,284 | 15,444 | 61,369 | 0.43 (Go net/http) |
|  | Processor for an answer, µs | 32.96 | 76.24 | 141.45 | 122.16 | 32.59 | 0.43 (Go net/http) |
|  | The most memory, MB | 5.4 | 14.6 | 65.2 | 8.0 | 6.4 | 0.68 (Rust hyper) |
|  | Of its cores, what asks used | 39% | 33% | 18% | 20% | 52% | — |
| Arm, 1 January | Answers a second | 101,548 | 47,304 | 22,854 | 28,364 | 154,740 | 0.47 (Go net/http) |
|  | Processor for an answer, µs | 19.70 | 41.24 | 83.66 | 67.66 | 12.90 | 0.48 (Go net/http) |
|  | The most memory, MB | 4.9 | 14.1 | 62.8 | 7.6 | 6.0 | 0.64 (Rust hyper) |
|  | Of its cores, what asks used | 35% | 28% | 15% | 18% | 65% | — |
| Arm, 2 January | Answers a second | 100,748 | 45,326 | 22,135 | 26,482 | 152,852 | 0.45 (Go net/http) |
|  | Processor for an answer, µs | 19.85 | 42.96 | 86.15 | 72.35 | 13.07 | 0.46 (Go net/http) |
|  | The most memory, MB | 5.1 | 14.1 | 66.6 | 7.5 | 6.0 | 0.68 (Rust hyper) |
|  | Of its cores, what asks used | 35% | 29% | 15% | 18% | 66% | — |

### `missing`: files that are not there, 50 clients

| | | SG | Go net/http | Rust ServeDir | Rust hyper | nginx | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 328,236 | 139,809 | 66,612 | 108,128 | 288,398 | 0.43 (Go net/http) |
|  | Processor for an answer, µs | 6.09 | 13.93 | 28.52 | 17.65 | 6.93 | 0.44 (Go net/http) |
|  | The most memory, MB | 3.7 | 14.2 | 21.3 | 6.3 | 6.4 | 0.58 (Rust hyper) |
|  | Of its cores, what asks used | 72% | 41% | 19% | 29% | 79% | — |
| x86-64, 2 January | Answers a second | 122,024 | 48,008 | 27,768 | 43,791 | 101,165 | 0.39 (Go net/http) |
|  | Processor for an answer, µs | 16.39 | 41.12 | 67.88 | 42.82 | 19.77 | 0.40 (Go net/http) |
|  | The most memory, MB | 3.6 | 13.9 | 23.0 | 5.9 | 6.4 | 0.61 (Rust hyper) |
|  | Of its cores, what asks used | 69% | 36% | 20% | 30% | 68% | — |
| Arm, 1 January | Answers a second | 239,487 | 84,909 | 47,544 | 76,512 | 231,673 | 0.35 (Go net/http) |
|  | Processor for an answer, µs | 8.32 | 22.61 | 39.98 | 25.02 | 8.63 | 0.37 (Go net/http) |
|  | The most memory, MB | 3.3 | 13.6 | 20.8 | 5.2 | 6.0 | 0.63 (Rust hyper) |
|  | Of its cores, what asks used | 64% | 31% | 17% | 26% | 70% | — |
| Arm, 2 January | Answers a second | 226,948 | 81,224 | 44,851 | 73,626 | 222,971 | 0.36 (Go net/http) |
|  | Processor for an answer, µs | 8.78 | 23.61 | 42.16 | 25.89 | 8.96 | 0.37 (Go net/http) |
|  | The most memory, MB | 3.3 | 13.5 | 20.8 | 5.4 | 6.0 | 0.61 (Rust hyper) |
|  | Of its cores, what asks used | 63% | 31% | 18% | 26% | 69% | — |

## A store, the first input

### `store-1`: values of 64 bytes, one in ten written anew, 1 client

| | | SG | Go | Rust | SG and the best |
|---|---|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 33,347 | 30,178 | 33,269 | 1.00 (Rust) |
|  | Middle answer, ms | 0.029 | 0.032 | 0.029 | 1.00 (Rust) |
|  | 99% within, ms | 0.044 | 0.054 | 0.043 | 1.02 (Rust) |
|  | Processor for an answer, µs | 12.62 | 18.95 | 12.08 | 1.04 (Rust) |
|  | The most memory, MB | 5.5 | 6.9 | 5.0 | **1.10** (Rust) |
|  | Of its cores, what asks used | 38% | 34% | 37% | — |
| x86-64, 2 January | Answers a second | 34,554 | 31,188 | 34,053 | 0.99 (Rust) |
|  | Middle answer, ms | 0.028 | 0.032 | 0.028 | 0.98 (Rust) |
|  | 99% within, ms | 0.043 | 0.052 | 0.042 | 1.02 (Rust) |
|  | Processor for an answer, µs | 11.84 | 18.11 | 11.40 | 1.04 (Rust) |
|  | The most memory, MB | 5.3 | 6.8 | 5.0 | **1.06** (Rust) |
|  | Of its cores, what asks used | 37% | 33% | 36% | — |
| Arm, 1 January | Answers a second | 50,217 | 49,428 | 50,121 | 1.00 (Rust) |
|  | Middle answer, ms | 0.020 | 0.020 | 0.020 | 1.00 (Go) |
|  | 99% within, ms | 0.022 | 0.024 | 0.024 | 0.95 (Go) |
|  | Processor for an answer, µs | 8.62 | 10.13 | 7.92 | **1.09** (Rust) |
|  | The most memory, MB | 5.0 | 6.3 | 4.2 | **1.20** (Rust) |
|  | Of its cores, what asks used | 41% | 38% | 41% | — |
| Arm, 2 January | Answers a second | 35,990 | 35,167 | 35,335 | 0.98 (Rust) |
|  | Middle answer, ms | 0.028 | 0.028 | 0.028 | 1.00 (Go) |
|  | 99% within, ms | 0.032 | 0.034 | 0.033 | 0.97 (Rust) |
|  | Processor for an answer, µs | 13.67 | 15.30 | 13.19 | 1.04 (Rust) |
|  | The most memory, MB | 5.1 | 6.2 | 4.2 | **1.22** (Rust) |
|  | Of its cores, what asks used | 45% | 44% | 43% | — |

### `store-50`: values of 64 bytes, one in ten written anew, 50 clients

| | | SG | Go | Rust | SG and the best |
|---|---|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 290,146 | 231,219 | 257,337 | 0.89 (Rust) |
|  | Middle answer, ms | 0.170 | 0.186 | 0.193 | 0.91 (Go) |
|  | 99% within, ms | 0.223 | 0.557 | 0.291 | 0.77 (Rust) |
|  | Processor for an answer, µs | 6.86 | 8.38 | 7.45 | 0.92 (Rust) |
|  | The most memory, MB | 6.1 | 7.7 | 5.3 | **1.15** (Rust) |
|  | Of its cores, what asks used | 97% | 87% | 93% | — |
| x86-64, 2 January | Answers a second | 302,695 | 244,510 | 270,969 | 0.90 (Rust) |
|  | Middle answer, ms | 0.164 | 0.177 | 0.184 | 0.92 (Go) |
|  | 99% within, ms | 0.207 | 0.520 | 0.276 | 0.75 (Rust) |
|  | Processor for an answer, µs | 6.58 | 7.96 | 7.05 | 0.93 (Rust) |
|  | The most memory, MB | 5.6 | 7.6 | 5.3 | **1.06** (Rust) |
|  | Of its cores, what asks used | 98% | 89% | 94% | — |
| Arm, 1 January | Answers a second | 495,508 | 367,066 | 402,830 | 0.81 (Rust) |
|  | Middle answer, ms | 0.100 | 0.116 | 0.123 | 0.87 (Go) |
|  | 99% within, ms | 0.133 | 0.355 | 0.188 | 0.70 (Rust) |
|  | Processor for an answer, µs | 4.03 | 5.24 | 4.67 | 0.86 (Rust) |
|  | The most memory, MB | 5.6 | 7.1 | 4.4 | **1.27** (Rust) |
|  | Of its cores, what asks used | 96% | 82% | 86% | — |
| Arm, 2 January | Answers a second | 371,128 | 264,530 | 292,136 | 0.79 (Rust) |
|  | Middle answer, ms | 0.132 | 0.159 | 0.170 | 0.83 (Go) |
|  | 99% within, ms | 0.194 | 0.507 | 0.262 | 0.74 (Rust) |
|  | Processor for an answer, µs | 5.37 | 7.18 | 6.46 | 0.83 (Rust) |
|  | The most memory, MB | 5.5 | 7.1 | 4.4 | **1.24** (Rust) |
|  | Of its cores, what asks used | 95% | 82% | 85% | — |

### `store-1000`: values of 64 bytes, one in ten written anew, 1,000 clients

| | | SG | Go | Rust | SG and the best |
|---|---|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 274,374 | 193,668 | 259,340 | 0.95 (Rust) |
|  | Middle answer, ms | 3.621 | 5.128 | 1.442 | **2.51** (Rust) |
|  | 99% within, ms | 4.211 | 6.963 | 38.273 | 0.60 (Go) |
|  | Processor for an answer, µs | 7.27 | 9.90 | 7.69 | 0.95 (Rust) |
|  | The most memory, MB | 10.8 | 19.1 | 10.1 | **1.07** (Rust) |
|  | Of its cores, what asks used | 95% | 82% | 97% | — |
| x86-64, 2 January | Answers a second | 307,736 | 239,694 | 295,423 | 0.96 (Rust) |
|  | Middle answer, ms | 3.252 | 4.112 | 1.982 | **1.64** (Rust) |
|  | 99% within, ms | 3.891 | 5.734 | 25.035 | 0.68 (Go) |
|  | Processor for an answer, µs | 6.47 | 8.06 | 6.75 | 0.96 (Rust) |
|  | The most memory, MB | 10.5 | 19.2 | 10.1 | 1.04 (Rust) |
|  | Of its cores, what asks used | 97% | 90% | 97% | — |
| Arm, 1 January | Answers a second | 502,748 | 310,580 | 417,970 | 0.83 (Rust) |
|  | Middle answer, ms | 2.044 | 2.892 | 0.842 | **2.43** (Rust) |
|  | 99% within, ms | 2.515 | 6.816 | 15.368 | 0.37 (Go) |
|  | Processor for an answer, µs | 3.97 | 5.64 | 4.78 | 0.83 (Rust) |
|  | The most memory, MB | 10.3 | 18.6 | 9.3 | **1.11** (Rust) |
|  | Of its cores, what asks used | 96% | 75% | 93% | — |
| Arm, 2 January | Answers a second | 346,665 | 228,411 | 315,488 | 0.91 (Rust) |
|  | Middle answer, ms | 2.875 | 4.063 | 1.192 | **2.41** (Rust) |
|  | 99% within, ms | 3.711 | 8.094 | 36.569 | 0.46 (Go) |
|  | Processor for an answer, µs | 5.76 | 7.83 | 6.29 | 0.92 (Rust) |
|  | The most memory, MB | 10.2 | 18.7 | 9.4 | **1.09** (Rust) |
|  | Of its cores, what asks used | 94% | 79% | 97% | — |

### `store-pipeline`: the same, 50 clients with 16 commands on their way on each

| | | SG | Go | Rust | SG and the best |
|---|---|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 337,134 | 316,356 | 331,086 | 0.98 (Rust) |
|  | Middle answer, ms | 2.368 | 2.548 | 2.417 | 0.98 (Rust) |
|  | 99% within, ms | 2.507 | 2.646 | 2.507 | 1.00 (Rust) |
|  | Processor for an answer, µs | 4.44 | 5.91 | 5.51 | 0.81 (Rust) |
|  | The most memory, MB | 5.7 | 8.0 | 5.4 | **1.07** (Rust) |
|  | Of its cores, what asks used | 98% | 98% | 98% | — |
| x86-64, 2 January | Answers a second | 345,112 | 326,252 | 340,362 | 0.99 (Rust) |
|  | Middle answer, ms | 2.310 | 2.466 | 2.343 | 0.99 (Rust) |
|  | 99% within, ms | 2.449 | 2.580 | 2.458 | 1.00 (Rust) |
|  | Processor for an answer, µs | 4.24 | 5.72 | 5.30 | 0.80 (Rust) |
|  | The most memory, MB | 5.7 | 8.0 | 5.4 | 1.05 (Rust) |
|  | Of its cores, what asks used | 98% | 98% | 98% | — |
| Arm, 1 January | Answers a second | 661,859 | 629,509 | 642,501 | 0.97 (Rust) |
|  | Middle answer, ms | 1.204 | 1.368 | 1.245 | 0.97 (Rust) |
|  | 99% within, ms | 1.311 | 2.163 | 1.302 | 1.01 (Rust) |
|  | Processor for an answer, µs | 2.34 | 2.68 | 2.83 | 0.87 (Go) |
|  | The most memory, MB | 5.4 | 7.6 | 4.5 | **1.20** (Rust) |
|  | Of its cores, what asks used | 98% | 98% | 98% | — |
| Arm, 2 January | Answers a second | 536,081 | 508,735 | 534,014 | 1.00 (Rust) |
|  | Middle answer, ms | 1.491 | 1.655 | 1.499 | 0.99 (Rust) |
|  | 99% within, ms | 1.626 | 2.744 | 1.565 | 1.04 (Rust) |
|  | Processor for an answer, µs | 2.99 | 3.38 | 3.45 | 0.88 (Go) |
|  | The most memory, MB | 5.8 | 7.6 | 4.6 | **1.27** (Rust) |
|  | Of its cores, what asks used | 98% | 98% | 98% | — |

### `store-4k`: values of 4 KB, 50 clients

| | | SG | Go | Rust | SG and the best |
|---|---|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 132,658 | 137,862 | 133,762 | 1.04 (Go) |
|  | Middle answer, ms | 0.361 | 0.331 | 0.359 | **1.09** (Go) |
|  | 99% within, ms | 0.737 | 0.717 | 0.733 | 1.03 (Go) |
|  | Processor for an answer, µs | 11.12 | 9.72 | 11.25 | **1.14** (Go) |
|  | The most memory, MB | 50.3 | 48.7 | 44.4 | **1.13** (Rust) |
|  | Of its cores, what asks used | 98% | 98% | 98% | — |
| x86-64, 2 January | Answers a second | 136,600 | 142,089 | 137,316 | 1.04 (Go) |
|  | Middle answer, ms | 0.351 | 0.324 | 0.350 | **1.09** (Go) |
|  | 99% within, ms | 0.717 | 0.688 | 0.713 | 1.04 (Go) |
|  | Processor for an answer, µs | 10.48 | 9.14 | 10.66 | **1.15** (Go) |
|  | The most memory, MB | 49.3 | 48.7 | 44.4 | **1.11** (Rust) |
|  | Of its cores, what asks used | 98% | 98% | 98% | — |
| Arm, 1 January | Answers a second | 262,008 | 179,866 | 276,050 | 1.05 (Rust) |
|  | Middle answer, ms | 0.180 | 0.182 | 0.169 | **1.07** (Rust) |
|  | 99% within, ms | 0.370 | 3.179 | 0.347 | **1.07** (Rust) |
|  | Processor for an answer, µs | 6.27 | 6.36 | 6.41 | 0.99 (Go) |
|  | The most memory, MB | 48.9 | 48.2 | 43.6 | **1.12** (Rust) |
|  | Of its cores, what asks used | 98% | 70% | 98% | — |
| Arm, 2 January | Answers a second | 203,374 | 146,858 | 209,392 | 1.03 (Rust) |
|  | Middle answer, ms | 0.226 | 0.236 | 0.199 | **1.13** (Rust) |
|  | 99% within, ms | 0.469 | 2.867 | 0.427 | **1.10** (Rust) |
|  | Processor for an answer, µs | 8.70 | 8.94 | 8.72 | 1.00 (Rust) |
|  | The most memory, MB | 49.2 | 48.2 | 43.5 | **1.13** (Rust) |
|  | Of its cores, what asks used | 98% | 78% | 98% | — |

### `store-64k`: values of 64 KB, 50 clients

| | | SG | Go | Rust | SG and the best |
|---|---|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 14,120 | 13,990 | 13,983 | 0.99 (Go) |
|  | Middle answer, ms | 3.416 | 3.457 | 3.457 | 0.99 (Go) |
|  | 99% within, ms | 7.029 | 7.078 | 7.094 | 0.99 (Go) |
|  | Processor for an answer, µs | 38.45 | 46.28 | 38.77 | 0.99 (Rust) |
|  | The most memory, MB | 89.9 | 105.3 | 75.7 | **1.19** (Rust) |
|  | Of its cores, what asks used | 98% | 98% | 98% | — |
| x86-64, 2 January | Answers a second | 14,682 | 14,518 | 14,552 | 0.99 (Rust) |
|  | Middle answer, ms | 3.293 | 3.342 | 3.334 | 0.99 (Rust) |
|  | 99% within, ms | 6.750 | 6.832 | 6.816 | 0.99 (Rust) |
|  | Processor for an answer, µs | 34.05 | 42.04 | 34.81 | 0.98 (Rust) |
|  | The most memory, MB | 88.3 | 100.8 | 75.9 | **1.16** (Rust) |
|  | Of its cores, what asks used | 98% | 98% | 98% | — |
| Arm, 1 January | Answers a second | 37,104 | 37,271 | 37,190 | 1.00 (Go) |
|  | Middle answer, ms | 1.307 | 1.302 | 1.302 | 1.00 (Go) |
|  | 99% within, ms | 2.662 | 2.654 | 2.662 | 1.00 (Go) |
|  | Processor for an answer, µs | 16.97 | 19.12 | 16.80 | 1.01 (Rust) |
|  | The most memory, MB | 88.1 | 106.5 | 75.3 | **1.17** (Rust) |
|  | Of its cores, what asks used | 98% | 98% | 98% | — |
| Arm, 2 January | Answers a second | 26,723 | 26,826 | 26,976 | 1.01 (Rust) |
|  | Middle answer, ms | 1.810 | 1.806 | 1.794 | 1.01 (Rust) |
|  | 99% within, ms | 3.695 | 3.695 | 3.670 | 1.01 (Rust) |
|  | Processor for an answer, µs | 28.43 | 32.10 | 27.97 | 1.02 (Rust) |
|  | The most memory, MB | 98.1 | 103.5 | 75.0 | **1.31** (Rust) |
|  | Of its cores, what asks used | 98% | 98% | 98% | — |

### `store-idle`: 10,000 silent clients

| | | SG | Go | Rust | SG and the best |
|---|---|---:|---:|---:|---:|
| x86-64, 1 January | The most memory, MB | 53.0 | 79.8 | 52.0 | 1.02 (Rust) |
|  | Memory for each client, KB | 5.1 | 7.7 | 5.0 | 1.02 (Rust) |
| x86-64, 2 January | The most memory, MB | 53.1 | 79.9 | 52.0 | 1.02 (Rust) |
|  | Memory for each client, KB | 5.1 | 7.7 | 5.0 | 1.02 (Rust) |
| Arm, 1 January | The most memory, MB | 52.7 | 80.4 | 51.2 | 1.03 (Rust) |
|  | Memory for each client, KB | 5.1 | 7.8 | 5.0 | 1.02 (Rust) |
| Arm, 2 January | The most memory, MB | 52.7 | 79.9 | 51.2 | 1.03 (Rust) |
|  | Memory for each client, KB | 5.1 | 7.8 | 5.0 | 1.02 (Rust) |

## A gateway, the first input

### `gateway-small`: 1 KB back, 50 clients

| | | SG | Go | Rust | SG and the best |
|---|---|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 36,488 | 17,570 | 30,346 | 0.83 (Rust) |
|  | Processor for an answer, µs | 27.35 | 56.97 | 32.95 | 0.83 (Rust) |
|  | The most memory, MB | 7.4 | 14.6 | 7.5 | 0.98 (Rust) |
|  | Of its cores, what asks used | 42% | 21% | 37% | — |
| x86-64, 2 January | Answers a second | 37,800 | 18,992 | 30,952 | 0.82 (Rust) |
|  | Processor for an answer, µs | 26.45 | 52.65 | 32.28 | 0.82 (Rust) |
|  | The most memory, MB | 7.3 | 14.6 | 7.4 | 0.99 (Rust) |
|  | Of its cores, what asks used | 42% | 22% | 37% | — |
| Arm, 1 January | Answers a second | 57,150 | 28,896 | 54,771 | 0.96 (Rust) |
|  | Processor for an answer, µs | 17.50 | 34.61 | 18.24 | 0.96 (Rust) |
|  | The most memory, MB | 6.8 | 13.8 | 6.6 | 1.03 (Rust) |
|  | Of its cores, what asks used | 36% | 23% | 42% | — |
| Arm, 2 January | Answers a second | 32,816 | 17,207 | 31,448 | 0.96 (Rust) |
|  | Processor for an answer, µs | 30.47 | 58.12 | 31.80 | 0.96 (Rust) |
|  | The most memory, MB | 6.8 | 13.8 | 6.4 | **1.06** (Rust) |
|  | Of its cores, what asks used | 34% | 27% | 41% | — |

### `gateway-rate`: 1 KB back, 40% of what the slowest answers, 100 clients

| | | SG | Go | Rust | SG and the best |
|---|---|---:|---:|---:|---:|
| x86-64, 1 January | Middle answer, ms | 0.246 | 0.407 | 0.243 | 1.01 (Rust) |
|  | 99% within, ms | 0.464 | 1.649 | 0.518 | 0.90 (Rust) |
|  | 99.9% within, ms | 1.087 | 2.332 | 1.387 | 0.78 (Rust) |
|  | Processor for an answer, µs | 34.33 | 61.65 | 34.92 | 0.98 (Rust) |
|  | The most memory, MB | 7.3 | 14.4 | 6.6 | **1.12** (Rust) |
|  | Of its cores, what asks used | 15% | 16% | 17% | — |
| x86-64, 2 January | Middle answer, ms | 0.240 | 0.389 | 0.243 | 0.99 (Rust) |
|  | 99% within, ms | 0.449 | 1.514 | 0.504 | 0.89 (Rust) |
|  | 99.9% within, ms | 1.068 | 2.047 | 1.028 | 1.04 (Rust) |
|  | Processor for an answer, µs | 31.12 | 54.59 | 32.46 | 0.96 (Rust) |
|  | The most memory, MB | 7.3 | 14.4 | 6.4 | **1.14** (Rust) |
|  | Of its cores, what asks used | 14% | 15% | 15% | — |
| Arm, 1 January | Middle answer, ms | 0.226 | 0.367 | 0.210 | **1.07** (Rust) |
|  | 99% within, ms | 0.444 | 1.369 | 0.457 | 0.97 (Rust) |
|  | 99.9% within, ms | 0.718 | 1.751 | 0.718 | 1.00 (Rust) |
|  | Processor for an answer, µs | 19.69 | 36.30 | 19.69 | 1.00 (Rust) |
|  | The most memory, MB | 6.9 | 13.8 | 6.0 | **1.15** (Rust) |
|  | Of its cores, what asks used | 10% | 11% | 11% | — |
| Arm, 2 January | Middle answer, ms | 0.287 | 0.397 | 0.259 | **1.11** (Rust) |
|  | 99% within, ms | 0.504 | 1.351 | 0.519 | 0.97 (Rust) |
|  | 99.9% within, ms | 1.232 | 1.870 | 0.933 | **1.32** (Rust) |
|  | Processor for an answer, µs | 39.99 | 61.47 | 35.84 | **1.12** (Rust) |
|  | The most memory, MB | 6.8 | 13.5 | 5.5 | **1.24** (Rust) |
|  | Of its cores, what asks used | 13% | 14% | 16% | — |

### `gateway-upload`: 1 MB sent, 8 clients

| | | SG | Go | Rust | SG and the best |
|---|---|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 2,511 | 1,996 | 3,065 | **1.22** (Rust) |
|  | Processor for an answer, µs | 398.66 | 501.58 | 326.29 | **1.22** (Rust) |
|  | The most memory, MB | 10.6 | 13.4 | 11.4 | 0.93 (Rust) |
|  | Of its cores, what asks used | 59% | 43% | 73% | — |
| x86-64, 2 January | Answers a second | 2,776 | 2,170 | 3,281 | **1.18** (Rust) |
|  | Processor for an answer, µs | 360.53 | 461.23 | 304.81 | **1.18** (Rust) |
|  | The most memory, MB | 10.4 | 13.4 | 11.5 | 0.91 (Rust) |
|  | Of its cores, what asks used | 62% | 43% | 73% | — |
| Arm, 1 January | Answers a second | 5,181 | 3,584 | 5,767 | **1.11** (Rust) |
|  | Processor for an answer, µs | 193.01 | 279.22 | 172.89 | **1.12** (Rust) |
|  | The most memory, MB | 10.0 | 12.4 | 10.4 | 0.97 (Rust) |
|  | Of its cores, what asks used | 82% | 56% | 93% | — |
| Arm, 2 January | Answers a second | 2,486 | 2,183 | 3,108 | **1.25** (Rust) |
|  | Processor for an answer, µs | 402.20 | 458.00 | 321.77 | **1.25** (Rust) |
|  | The most memory, MB | 10.0 | 12.5 | 10.9 | 0.92 (Rust) |
|  | Of its cores, what asks used | 40% | 31% | 49% | — |

## Rooms, the first input

### `live`: 5,000 listeners in 50 rooms, a message in each every 200 ms

| | | SG | Go | Rust | SG and the best |
|---|---|---:|---:|---:|---:|
| x86-64, 1 January | The most memory, MB | 53.6 | 146.0 | 72.9 | 0.74 (Rust) |
|  | A message is heard after, the middle, ms | 0.443 | 0.488 | 0.406 | **1.09** (Rust) |
|  | 99% heard within, ms | 0.790 | 0.860 | 0.649 | **1.22** (Rust) |
|  | 99.9% heard within, ms | 0.987 | 1.122 | 0.991 | 1.00 (Rust) |
|  | Processor for a message to one listener, µs | 11.28 | 12.88 | 10.36 | **1.09** (Rust) |
|  | Of its cores, what asks used | 9% | 10% | 9% | — |
| x86-64, 2 January | The most memory, MB | 53.7 | 146.4 | 72.9 | 0.74 (Rust) |
|  | A message is heard after, the middle, ms | 0.416 | 0.458 | 0.379 | **1.10** (Rust) |
|  | 99% heard within, ms | 0.748 | 0.809 | 0.612 | **1.22** (Rust) |
|  | 99.9% heard within, ms | 0.913 | 1.102 | 0.926 | 0.99 (Rust) |
|  | Processor for a message to one listener, µs | 10.68 | 12.32 | 9.92 | **1.08** (Rust) |
|  | Of its cores, what asks used | 9% | 9% | 8% | — |
| Arm, 1 January | The most memory, MB | 53.0 | 145.3 | 72.1 | 0.74 (Rust) |
|  | A message is heard after, the middle, ms | 0.297 | 0.316 | 0.273 | **1.09** (Rust) |
|  | 99% heard within, ms | 0.555 | 0.539 | 0.441 | **1.26** (Rust) |
|  | 99.9% heard within, ms | 0.797 | 0.735 | 0.524 | **1.52** (Rust) |
|  | Processor for a message to one listener, µs | 7.84 | 8.44 | 7.08 | **1.11** (Rust) |
|  | Of its cores, what asks used | 5% | 5% | 5% | — |
| Arm, 2 January | The most memory, MB | 53.1 | 145.3 | 71.9 | 0.74 (Rust) |
|  | A message is heard after, the middle, ms | 0.417 | 0.454 | 0.385 | **1.08** (Rust) |
|  | 99% heard within, ms | 0.737 | 0.760 | 0.602 | **1.22** (Rust) |
|  | 99.9% heard within, ms | 0.977 | 1.036 | 0.795 | **1.23** (Rust) |
|  | Processor for a message to one listener, µs | 11.12 | 11.84 | 9.64 | **1.15** (Rust) |
|  | Of its cores, what asks used | 7% | 8% | 7% | — |

## Connections and datagrams, the second input

### x86-64, 1 January

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| echo, 1 byte, async | 0.963 · 3.645 · 3.1 | 1.027 · 3.713 · 4.6 | 1.132 · 4.049 · 3.3 (tuned) | 0.94 | 0.98 | 0.95 |
| echo, 1 byte, blocking | 1.157 · 4.375 · 3.0 | 1.042 · 3.703 · 4.6 | 1.116 · 4.314 · 3.0 (tuned) | **1.11** | **1.18** | 0.99 |
| echo, 100 KB, async | 1.820 · 6.741 · 7.5 | 1.796 · 6.898 · 7.0 | 1.804 · 7.041 · 5.3 (tuned) | 1.01 | 0.98 | **1.41** |
| echo, 100 KB, blocking | 1.903 · 7.411 · 6.9 | 1.787 · 6.904 · 7.0 | 1.883 · 7.401 · 5.1 (tuned) | **1.06** | **1.07** | **1.33** |
| 4,000 connections at once, async | 0.918 · 2.850 · 8.9 | 1.196 · 3.939 · 33.1 | 1.012 · 3.262 · 10.1 (tuned) | 0.91 | 0.87 | 0.88 |
| 50,000 connections of 16 clients, 4 KB on each, async | 1.718 · 6.433 · 3.8 | 2.233 · 8.195 · 11.2 | 1.637 · 6.397 · 3.7 (tuned) | 1.05 | 1.01 | 1.03 |
| 50,000 connections of 16 clients, 4 KB on each, blocking | 1.690 · 6.516 · 3.5 | 2.194 · 8.241 · 11.2 | 3.798 · 13.304 · 3.9 (tuned) | 0.77 | 0.79 | 0.90 |
| 1 GB in pieces of 1,000 bytes, async | 2.608 · 3.270 · 3.0 | 7.550 · 14.320 · 4.5 | 1.552 · 3.115 · 3.3 (tuned) | **1.68** | 1.05 | 0.91 |
| 1 GB in pieces of 1,000 bytes, blocking | 6.791 · 12.455 · 2.6 | 7.584 · 14.371 · 4.5 | 1.292 · 2.338 · 3.0 (tuned) | **5.26** | **5.33** | 0.89 |
| 2 MB each way in pieces of 1,000 bytes on each of 64 connections, async | 0.675 · 2.600 · 3.5 | 0.253 · 0.974 · 5.0 | 0.209 · 0.805 · 3.4 (tuned) | **3.23** | **3.23** | 1.03 |
| 2 MB each way in pieces of 1,000 bytes on each of 64 connections, blocking | 0.329 · 1.097 · 10.8 | 0.253 · 0.975 · 4.9 | 0.204 · 0.780 · 4.2 | **1.61** | **1.41** | **2.62** |
| 100 MB in lines of 10 bytes, async | 0.157 · 0.175 · 97.0 | 0.102 · 0.123 · 98.1 | 0.184 · 0.201 · 96.5 (tuned) | **1.54** | **1.43** | 1.01 |
| 100 MB in lines of 10 bytes, blocking | 0.096 · 0.113 · 96.7 | 0.105 · 0.128 · 98.1 | 0.170 · 0.188 · 96.1 (tuned) | 0.92 | 0.88 | 1.01 |
| datagrams of 1,400 bytes from 64 sockets, async | 1.845 · 4.424 · 3.2 | 1.660 · 4.512 · 5.1 | 1.731 · 4.613 · 3.2 (tuned) | **1.11** | 0.98 | 0.99 |
| datagrams of 1,400 bytes from 64 sockets, blocking | 2.442 · 5.024 · 3.0 | 1.658 · 4.528 · 5.1 | 2.366 · 4.898 · 3.5 (tuned) | **1.47** | **1.11** | 0.86 |
| 1,000 connections, every other read past its limit | 1.754 · 4.915 · 5.6 | 1.359 · 4.950 · 17.3 | 1.332 · 4.115 · 5.1 (tuned) | **1.32** | **1.19** | **1.09** |
| 64 connections, 30,000 steps computed for each message | 0.644 · 2.466 · 3.2 | 0.656 · 2.560 · 5.0 | 0.643 · 2.506 · 3.3 (tuned) | 1.00 | 0.98 | 0.98 |
| 1,000 connections silent after 1 MB | 0.287 · 0.822 · 4.8 | 0.286 · 0.891 · 12.3 | 0.270 · 0.764 · 4.6 (tuned) | **1.06** | **1.08** | 1.05 |
| 10,000,000 lines, one in four no address | 1.749 · 1.748 · 2.7 | 2.620 · 2.694 · 10.1 | 2.779 · 2.779 · 2.8 (tuned) | 0.67 | 0.65 | 0.97 |

### x86-64, 2 January

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| echo, 1 byte, async | 0.741 · 2.782 · 3.1 | 0.829 · 3.064 · 4.8 | 0.845 · 3.116 · 3.3 (tuned) | 0.89 | 0.91 | 0.93 |
| echo, 1 byte, blocking | 0.891 · 3.352 · 3.1 | 0.836 · 3.059 · 4.8 | 0.860 · 3.364 · 3.3 | **1.07** | **1.10** | 0.99 |
| echo, 100 KB, async | 1.344 · 5.017 · 7.5 | 1.418 · 5.187 · 7.1 | 1.343 · 5.269 · 5.5 (tuned) | 1.00 | 0.97 | **1.37** |
| echo, 100 KB, blocking | 1.386 · 5.395 · 6.8 | 1.413 · 5.170 · 7.1 | 1.380 · 5.434 · 5.4 | 1.00 | 1.04 | **1.28** |
| 4,000 connections at once, async | 0.646 · 2.011 · 8.9 | 0.923 · 3.064 · 33.3 | 0.739 · 2.364 · 10.3 (tuned) | 0.87 | 0.85 | 0.87 |
| 50,000 connections of 16 clients, 4 KB on each, async | 1.206 · 4.519 · 3.8 | 1.606 · 5.809 · 11.2 | 1.187 · 4.627 · 3.9 (tuned) | 1.02 | 0.98 | 0.99 |
| 50,000 connections of 16 clients, 4 KB on each, blocking | 1.202 · 4.567 · 3.5 | 1.582 · 5.852 · 11.4 | 2.672 · 9.070 · 4.0 (tuned) | 0.76 | 0.78 | 0.87 |
| 1 GB in pieces of 1,000 bytes, async | 2.344 · 3.022 · 3.0 | 6.321 · 12.284 · 4.6 | 1.428 · 2.763 · 3.4 (tuned) | **1.64** | **1.09** | 0.88 |
| 1 GB in pieces of 1,000 bytes, blocking | 5.708 · 10.588 · 2.7 | 6.330 · 12.262 · 4.6 | 1.303 · 2.377 · 3.1 (tuned) | **4.38** | **4.45** | 0.88 |
| 2 MB each way in pieces of 1,000 bytes on each of 64 connections, async | 0.495 · 1.913 · 3.5 | 0.227 · 0.872 · 5.0 | 0.183 · 0.711 · 3.4 (tuned) | **2.70** | **2.69** | 1.03 |
| 2 MB each way in pieces of 1,000 bytes on each of 64 connections, blocking | 0.284 · 0.935 · 10.4 | 0.221 · 0.860 · 5.0 | 0.178 · 0.675 · 4.2 (tuned) | **1.59** | **1.39** | **2.49** |
| 100 MB in lines of 10 bytes, async | 0.129 · 0.146 · 97.0 | 0.083 · 0.108 · 98.3 | 0.128 · 0.146 · 96.6 (tuned) | **1.56** | **1.35** | 1.00 |
| 100 MB in lines of 10 bytes, blocking | 0.092 · 0.107 · 96.7 | 0.089 · 0.120 · 98.4 | 0.119 · 0.136 · 96.3 (tuned) | 1.03 | 0.89 | 1.00 |
| datagrams of 1,400 bytes from 64 sockets, async | 1.456 · 3.402 · 3.1 | 1.425 · 3.895 · 5.3 | 1.231 · 3.446 · 3.6 | **1.18** | 0.99 | 0.92 |
| datagrams of 1,400 bytes from 64 sockets, blocking | 1.787 · 3.716 · 3.0 | 1.425 · 3.908 · 5.2 | 1.765 · 3.694 · 3.6 (tuned) | **1.25** | 1.01 | 0.82 |
| 1,000 connections, every other read past its limit | 1.441 · 3.826 · 5.6 | 1.244 · 4.000 · 17.6 | 1.291 · 3.467 · 5.4 | **1.16** | **1.15** | **1.07** |
| 64 connections, 30,000 steps computed for each message | 0.542 · 2.078 · 3.2 | 0.567 · 2.206 · 5.1 | 0.547 · 2.130 · 3.4 (tuned) | 0.99 | 0.98 | 0.94 |
| 1,000 connections silent after 1 MB | 0.226 · 0.638 · 4.8 | 0.232 · 0.719 · 12.4 | 0.212 · 0.595 · 4.8 (tuned) | **1.07** | **1.07** | 1.01 |
| 10,000,000 lines, one in four no address | 1.401 · 1.401 · 2.7 | 2.029 · 2.082 · 10.2 | 2.239 · 2.239 · 3.0 (tuned) | 0.69 | 0.67 | 0.90 |

### Arm, 1 January

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| echo, 1 byte, async | 0.336 · 1.224 · 2.7 | 0.575 · 1.546 · 4.3 | 0.635 · 1.816 · 2.5 (tuned) | 0.59 | 0.79 | **1.07** |
| echo, 1 byte, blocking | 0.342 · 1.042 · 2.7 | 0.571 · 1.546 · 4.3 | 0.259 · 0.993 · 2.4 | **1.32** | 1.05 | **1.26** |
| echo, 100 KB, async | 0.619 · 2.218 · 7.0 | 0.847 · 2.879 · 6.7 | 0.752 · 2.920 · 4.5 (tuned) | 0.82 | 0.77 | **1.57** |
| echo, 100 KB, blocking | 0.526 · 1.978 · 6.5 | 0.846 · 2.881 · 6.7 | 0.511 · 1.988 · 4.3 (tuned) | 1.03 | 0.99 | **1.50** |
| 4,000 connections at once, async | 0.347 · 0.969 · 8.6 | 0.523 · 1.525 · 32.7 | 0.413 · 1.197 · 9.3 (tuned) | 0.84 | 0.81 | 0.92 |
| 50,000 connections of 16 clients, 4 KB on each, async | 0.555 · 2.054 · 3.6 | 0.789 · 2.815 · 10.9 | 0.645 · 2.361 · 3.0 (tuned) | 0.86 | 0.87 | **1.21** |
| 50,000 connections of 16 clients, 4 KB on each, blocking | 0.520 · 1.884 · 3.2 | 0.794 · 2.833 · 11.1 | 1.378 · 4.266 · 3.3 | 0.65 | 0.66 | **1.07** |
| 1 GB in pieces of 1,000 bytes, async | 0.932 · 1.155 · 2.6 | 3.513 · 6.832 · 4.0 | 0.524 · 0.950 · 2.3 (tuned) | **1.78** | **1.22** | **1.11** |
| 1 GB in pieces of 1,000 bytes, blocking | 3.226 · 5.338 · 2.2 | 3.545 · 6.911 · 4.0 | 0.458 · 0.848 · 2.4 | **7.04** | **6.29** | 1.03 |
| 2 MB each way in pieces of 1,000 bytes on each of 64 connections, async | 0.183 · 0.683 · 3.2 | 0.074 · 0.263 · 4.5 | 0.059 · 0.227 · 2.6 (tuned) | **3.08** | **3.01** | **1.21** |
| 2 MB each way in pieces of 1,000 bytes on each of 64 connections, blocking | 0.114 · 0.293 · 11.1 | 0.071 · 0.262 · 4.5 | 0.065 · 0.229 · 3.5 | **1.76** | **1.28** | **3.44** |
| 100 MB in lines of 10 bytes, async | 0.107 · 0.118 · 96.7 | 0.073 · 0.105 · 97.7 | 0.116 · 0.131 · 95.7 (tuned) | **1.47** | **1.12** | 1.01 |
| 100 MB in lines of 10 bytes, blocking | 0.063 · 0.072 · 96.3 | 0.073 · 0.104 · 97.8 | 0.091 · 0.121 · 95.5 (tuned) | 0.86 | 0.69 | 1.01 |
| datagrams of 1,400 bytes from 64 sockets, async | 0.809 · 1.811 · 2.9 | 0.736 · 1.867 · 4.7 | 0.697 · 2.072 · 2.5 (tuned) | **1.16** | 0.97 | **1.15** |
| datagrams of 1,400 bytes from 64 sockets, blocking | 1.007 · 1.859 · 2.6 | 0.729 · 1.846 · 4.7 | 0.951 · 1.793 · 2.7 (tuned) | **1.38** | 1.04 | 0.94 |
| 1,000 connections, every other read past its limit | 1.203 · 2.156 · 5.2 | 1.194 · 2.115 · 20.7 | 1.269 · 1.859 · 4.2 (tuned) | 1.01 | **1.16** | **1.24** |
| 64 connections, 30,000 steps computed for each message | 0.303 · 1.139 · 2.8 | 0.319 · 1.203 · 4.7 | 0.320 · 1.192 · 2.5 (tuned) | 0.95 | 0.95 | **1.15** |
| 1,000 connections silent after 1 MB | 0.154 · 0.388 · 4.5 | 0.122 · 0.289 · 12.1 | 0.137 · 0.285 · 4.0 | **1.27** | **1.37** | **1.17** |
| 10,000,000 lines, one in four no address | 1.141 · 1.141 · 2.4 | 1.707 · 1.754 · 9.8 | 1.727 · 1.727 · 2.3 (tuned) | 0.67 | 0.66 | 1.03 |

### Arm, 2 January

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| echo, 1 byte, async | 0.393 · 1.396 · 2.7 | 0.751 · 2.020 · 4.4 | 0.835 · 2.533 · 2.3 (tuned) | 0.52 | 0.69 | **1.14** |
| echo, 1 byte, blocking | 0.396 · 1.334 · 2.7 | 0.745 · 2.010 · 4.3 | 0.361 · 1.316 · 2.4 | **1.10** | 1.01 | **1.26** |
| echo, 100 KB, async | 0.950 · 3.517 · 7.1 | 1.312 · 4.476 · 6.7 | 1.220 · 4.593 · 4.5 (tuned) | 0.78 | 0.79 | **1.58** |
| echo, 100 KB, blocking | 0.867 · 3.278 · 6.5 | 1.335 · 4.528 · 6.7 | 0.852 · 3.276 · 4.3 (tuned) | 1.02 | 1.00 | **1.51** |
| 4,000 connections at once, async | 0.564 · 1.557 · 8.6 | 0.897 · 2.551 · 32.8 | 0.643 · 1.889 · 9.3 (tuned) | 0.88 | 0.82 | 0.92 |
| 50,000 connections of 16 clients, 4 KB on each, async | 0.875 · 3.253 · 3.5 | 1.320 · 4.568 · 10.8 | 1.077 · 3.925 · 3.0 (tuned) | 0.81 | 0.83 | **1.16** |
| 50,000 connections of 16 clients, 4 KB on each, blocking | 0.849 · 3.087 · 3.2 | 1.311 · 4.584 · 10.9 | 2.676 · 8.410 · 3.3 | 0.65 | 0.67 | **1.07** |
| 1 GB in pieces of 1,000 bytes, async | 1.173 · 1.712 · 2.6 | 4.223 · 8.294 · 4.0 | 0.756 · 1.476 · 2.4 (tuned) | **1.55** | **1.16** | **1.09** |
| 1 GB in pieces of 1,000 bytes, blocking | 4.944 · 8.073 · 2.2 | 4.208 · 8.302 · 4.0 | 0.696 · 1.273 · 2.2 (tuned) | **7.10** | **6.34** | 1.04 |
| 2 MB each way in pieces of 1,000 bytes on each of 64 connections, async | 0.266 · 0.997 · 3.1 | 0.105 · 0.392 · 4.5 | 0.094 · 0.361 · 2.6 (tuned) | **2.81** | **2.76** | **1.18** |
| 2 MB each way in pieces of 1,000 bytes on each of 64 connections, blocking | 0.155 · 0.453 · 11.0 | 0.104 · 0.392 · 4.5 | 0.099 · 0.362 · 3.4 | **1.57** | **1.25** | **3.30** |
| 100 MB in lines of 10 bytes, async | 0.115 · 0.132 · 96.6 | 0.085 · 0.109 · 97.8 | 0.133 · 0.153 · 96.0 | **1.36** | **1.21** | 1.01 |
| 100 MB in lines of 10 bytes, blocking | 0.080 · 0.093 · 96.3 | 0.085 · 0.109 · 97.7 | 0.106 · 0.128 · 95.5 (tuned) | 0.94 | 0.85 | 1.01 |
| datagrams of 1,400 bytes from 64 sockets, async | 1.027 · 2.571 · 2.9 | 0.911 · 2.446 · 4.7 | 0.863 · 2.750 · 2.5 (tuned) | **1.19** | 1.05 | **1.16** |
| datagrams of 1,400 bytes from 64 sockets, blocking | 1.548 · 3.111 · 2.5 | 0.909 · 2.452 · 4.7 | 1.535 · 3.232 · 2.8 | **1.70** | **1.27** | 0.92 |
| 1,000 connections, every other read past its limit | 1.348 · 3.086 · 5.3 | 1.264 · 2.986 · 20.6 | 1.293 · 2.602 · 4.3 (tuned) | **1.07** | **1.19** | **1.21** |
| 64 connections, 30,000 steps computed for each message | 0.315 · 1.173 · 2.8 | 0.342 · 1.284 · 4.7 | 0.350 · 1.277 · 2.3 (tuned) | 0.92 | 0.92 | **1.20** |
| 1,000 connections silent after 1 MB | 0.194 · 0.467 · 4.4 | 0.178 · 0.459 · 12.2 | 0.205 · 0.464 · 3.8 (tuned) | **1.09** | 1.02 | **1.13** |
| 10,000,000 lines, one in four no address | 1.408 · 1.408 · 2.4 | 2.075 · 2.142 · 9.9 | 2.103 · 2.103 · 2.3 (tuned) | 0.68 | 0.67 | 1.05 |

## A client of HTTP, the second input

### x86-64, 1 January

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| calls, each with a new connection | 1.417 · 1.400 · 4.5 | 2.212 · 2.508 · 13.9 | 1.691 · 1.601 · 6.0 (tuned) | 0.84 | 0.87 | 0.74 |
| 64 tasks over as many connections as they need | 1.443 · 2.813 · 5.3 | 2.548 · 4.884 · 15.2 | 1.863 · 3.692 · 8.9 (tuned) | 0.77 | 0.76 | 0.60 |
| orders of 20 KB read and sent on by 16 tasks, one in four refused | 1.477 · 2.926 · 6.1 | 3.904 · 7.642 · 14.8 | 2.187 · 4.309 · 8.7 (tuned) | 0.68 | 0.68 | 0.70 |
| 200 MB of a log received compressed | 0.158 · 0.158 · 4.9 | 0.191 · 0.192 · 8.5 (klauspost) | 0.188 · 0.203 · 7.5 (zlib-rs) | 0.84 | 0.83 | 0.79 |
| 20 files sent as a form, 10 times | 0.102 · 0.032 · 4.4 | 0.383 · 0.433 · 12.6 | 0.172 · 0.235 · 7.3 (tuned) | 0.59 | 0.14 | 0.61 |
| answers of 1 MB to 10 tasks over HTTP/2 | 0.681 · 0.686 · 24.8 | 1.069 · 1.643 · 32.8 | 0.524 · 0.591 · 16.7 | **1.30** | **1.23** | **1.64** |
| 64 tasks, every other call cut off after 100 ms | 2.026 · 0.101 · 5.6 | 2.037 · 0.157 · 15.2 | 2.053 · 0.116 · 8.9 (tuned) | 0.99 | 0.87 | 0.63 |
| 5,000 calls a second over TLS | 4.005 · 0.497 · 5.8 | 4.009 · 0.720 · 15.4 | 4.026 · 0.456 · 8.5 (tuned) | 1.00 | **1.09** | 0.68 |

### x86-64, 2 January

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| calls, each with a new connection | 2.146 · 2.125 · 4.5 | 3.763 · 4.455 · 14.0 | 2.829 · 2.752 · 6.0 (tuned) | 0.76 | 0.77 | 0.76 |
| 64 tasks over as many connections as they need | 1.833 · 3.535 · 5.2 | 3.480 · 6.786 · 15.2 | 2.544 · 5.048 · 9.0 (tuned) | 0.72 | 0.70 | 0.58 |
| orders of 20 KB read and sent on by 16 tasks, one in four refused | 2.033 · 4.045 · 5.7 | 5.379 · 10.559 · 14.7 | 3.016 · 5.908 · 8.7 (tuned) | 0.67 | 0.68 | 0.66 |
| 200 MB of a log received compressed | 0.206 · 0.208 · 5.0 | 0.238 · 0.240 · 8.6 (klauspost) | 0.239 · 0.256 · 6.2 (zlib-rs tuned) | 0.86 | 0.87 | 0.80 |
| 20 files sent as a form, 10 times | 0.155 · 0.033 · 4.4 | 0.524 · 0.606 · 12.8 | 0.274 · 0.367 · 7.4 (tuned) | 0.56 | 0.09 | 0.60 |
| answers of 1 MB to 10 tasks over HTTP/2 | 0.599 · 0.364 · 19.7 | 1.750 · 2.663 · 28.0 | 0.779 · 1.003 · 14.8 (tuned) | 0.77 | 0.36 | **1.34** |
| 64 tasks, every other call cut off after 100 ms | 2.036 · 0.138 · 5.5 | 2.047 · 0.241 · 15.4 | 2.060 · 0.187 · 8.9 (tuned) | 0.99 | 0.74 | 0.62 |
| 5,000 calls a second over TLS | 4.005 · 0.732 · 6.6 | 4.011 · 1.117 · 15.6 | 4.038 · 0.797 · 8.4 (tuned) | 1.00 | 0.92 | 0.79 |

### Arm, 1 January

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| calls, each with a new connection | 2.619 · 2.350 · 3.9 | 4.574 · 4.952 · 12.9 | 3.247 · 2.923 · 4.6 (tuned) | 0.81 | 0.80 | 0.86 |
| 64 tasks over as many connections as they need | 1.275 · 2.495 · 4.8 | 3.157 · 6.011 · 14.3 | 2.398 · 4.709 · 7.8 (tuned) | 0.53 | 0.53 | 0.62 |
| orders of 20 KB read and sent on by 16 tasks, one in four refused | 1.945 · 3.863 · 5.6 | 4.367 · 8.322 · 14.0 | 3.126 · 5.901 · 7.3 (tuned) | 0.62 | 0.65 | 0.76 |
| 200 MB of a log received compressed | 0.182 · 0.182 · 4.3 | 0.201 · 0.202 · 8.1 (klauspost) | 0.218 · 0.232 · 5.0 (zlib-rs tuned) | 0.90 | 0.90 | 0.91 |
| 20 files sent as a form, 10 times | 0.143 · 0.023 · 4.0 | 0.552 · 0.661 · 11.9 | 0.201 · 0.270 · 5.9 (tuned) | 0.71 | 0.08 | 0.67 |
| answers of 1 MB to 10 tasks over HTTP/2 | 0.866 · 0.877 · 25.7 | 1.073 · 1.556 · 38.8 | 0.579 · 0.765 · 13.1 (tuned) | **1.49** | **1.15** | **1.95** |
| 64 tasks, every other call cut off after 100 ms | 2.031 · 0.123 · 5.1 | 2.051 · 0.236 · 14.5 | 2.059 · 0.177 · 7.5 (tuned) | 0.99 | 0.69 | 0.68 |
| 5,000 calls a second over TLS | 4.005 · 0.741 · 5.2 | 4.011 · 1.192 · 14.9 | 4.040 · 1.121 · 7.7 | 1.00 | 0.79 | 0.77 |

### Arm, 2 January

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| calls, each with a new connection | 0.967 · 0.822 · 4.0 | 1.798 · 1.970 · 13.1 | 1.320 · 1.093 · 5.6 | 0.73 | 0.75 | 0.87 |
| 64 tasks over as many connections as they need | 0.909 · 1.746 · 4.8 | 2.327 · 4.446 · 14.2 | 1.711 · 3.364 · 7.7 (tuned) | 0.53 | 0.52 | 0.63 |
| orders of 20 KB read and sent on by 16 tasks, one in four refused | 1.161 · 2.310 · 5.2 | 2.669 · 5.149 · 13.9 | 2.416 · 4.637 · 7.2 (tuned) | 0.48 | 0.50 | 0.72 |
| 200 MB of a log received compressed | 0.162 · 0.163 · 4.4 | 0.185 · 0.186 · 8.1 (klauspost) | 0.210 · 0.219 · 5.1 (zlib-rs tuned) | 0.88 | 0.88 | 0.86 |
| 20 files sent as a form, 10 times | 0.110 · 0.017 · 3.9 | 0.332 · 0.379 · 12.1 | 0.120 · 0.168 · 6.0 (tuned) | 0.92 | 0.10 | 0.65 |
| answers of 1 MB to 10 tasks over HTTP/2 | 0.288 · 0.178 · 18.3 | 0.653 · 0.980 · 35.6 | 0.379 · 0.528 · 13.2 (tuned) | 0.76 | 0.34 | **1.38** |
| 64 tasks, every other call cut off after 100 ms | 2.019 · 0.069 · 5.0 | 2.036 · 0.120 · 14.5 | 2.046 · 0.092 · 7.7 (tuned) | 0.99 | 0.74 | 0.65 |
| 5,000 calls a second over TLS | 4.003 · 0.410 · 5.3 | 4.008 · 0.636 · 14.7 | 4.030 · 0.607 · 6.7 (tuned) | 1.00 | 0.68 | 0.79 |

## A server and its clients in one program, the second input

### x86-64, 1 January

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 500 calls | 0.046 · 0.065 · 14.7 | 0.052 · 0.132 · 31.3 (fasthttp) | 0.029 · 0.047 · 11.2 | **1.56** | **1.40** | **1.30** |

### x86-64, 2 January

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 500 calls | 0.052 · 0.088 · 14.6 | 0.070 · 0.187 · 30.6 (fasthttp) | 0.038 · 0.067 · 11.9 (tuned) | **1.38** | **1.30** | **1.22** |

### Arm, 1 January

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 500 calls | 0.045 · 0.055 · 13.8 | 0.057 · 0.121 · 29.6 (fasthttp) | 0.036 · 0.049 · 11.2 | **1.24** | **1.21** | **1.33** |

### Arm, 2 January

| Case | SG | Go | Rust | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|
| 500 calls | 0.035 · 0.036 · 13.9 | 0.042 · 0.079 · 29.3 (fasthttp) | 0.034 · 0.030 · 11.2 | 1.03 | **1.20** | **1.25** |

## A server of HTTP, the second input

### `ping-browser`: the head of a browser (700 bytes), 1 KB back, 200 clients

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 127,387 | 44,962 | 116,292 | 131,844 | 124,577 | 1.03 (Rust hyper) |
|  | Processor for an answer, µs | 15.65 | 44.13 | 17.04 | 15.07 | 16.01 | 1.04 (Rust hyper) |
|  | The most memory, MB | 9.6 | 19.1 | 14.1 | 10.2 | 25.2 | 0.94 (Rust hyper) |
|  | Of its cores, what asks used | 94% | 47% | 95% | 98% | 97% | — |
| x86-64, 2 January | Answers a second | 174,126 | 69,061 | 167,294 | 191,365 | 185,458 | **1.10** (Rust hyper) |
|  | Processor for an answer, µs | 11.47 | 28.59 | 11.75 | 10.42 | 10.76 | **1.10** (Rust hyper) |
|  | The most memory, MB | 9.1 | 19.5 | 14.1 | 10.4 | 25.2 | 0.87 (Rust hyper) |
|  | Of its cores, what asks used | 83% | 41% | 90% | 97% | 95% | — |
| Arm, 1 January | Answers a second | 215,475 | 78,920 | 183,775 | 239,497 | 233,799 | **1.11** (Rust hyper) |
|  | Processor for an answer, µs | 9.26 | 24.34 | 10.15 | 8.32 | 8.52 | **1.11** (Rust hyper) |
|  | The most memory, MB | 8.8 | 19.1 | 13.2 | 9.1 | 24.6 | 0.97 (Rust hyper) |
|  | Of its cores, what asks used | 86% | 47% | 85% | 98% | 98% | — |
| Arm, 2 January | Answers a second | 212,470 | 73,096 | 183,103 | 224,665 | 226,360 | **1.07** (Rust actix-web) |
|  | Processor for an answer, µs | 9.40 | 26.24 | 10.24 | 8.87 | 8.80 | **1.07** (Rust actix-web) |
|  | The most memory, MB | 8.9 | 19.1 | 12.9 | 9.1 | 24.7 | 0.98 (Rust hyper) |
|  | Of its cores, what asks used | 87% | 47% | 86% | 97% | 98% | — |

### `rate-25`: 25% of what the slowest answers, 400 clients

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Middle answer, ms | 0.191 | 0.331 | 0.212 | 0.191 | 0.191 | 1.00 (Rust actix-web) |
|  | 99% within, ms | 0.385 | 1.234 | 0.466 | 0.388 | 0.386 | 0.99 (Rust actix-web) |
|  | 99.9% within, ms | 1.491 | 2.558 | 1.500 | 1.783 | 1.940 | 0.99 (Go fasthttp) |
|  | Processor for an answer, µs | 18.68 | 41.73 | 22.81 | 16.86 | 17.77 | **1.11** (Rust hyper) |
|  | The most memory, MB | 8.6 | 22.8 | 16.2 | 12.9 | 23.2 | 0.66 (Rust hyper) |
|  | Of its cores, what asks used | 21% | 29% | 24% | 21% | 21% | — |
| x86-64, 2 January | Middle answer, ms | 0.198 | 0.284 | 0.200 | 0.192 | 0.197 | 1.03 (Rust hyper) |
|  | 99% within, ms | 0.402 | 1.364 | 0.429 | 0.403 | 0.401 | 1.00 (Rust actix-web) |
|  | 99.9% within, ms | 0.941 | 2.303 | 0.936 | 0.932 | 1.084 | 1.01 (Rust hyper) |
|  | Processor for an answer, µs | 11.50 | 22.74 | 11.57 | 10.11 | 10.80 | **1.14** (Rust hyper) |
|  | The most memory, MB | 8.5 | 22.9 | 16.3 | 13.3 | 23.1 | 0.64 (Rust hyper) |
|  | Of its cores, what asks used | 22% | 28% | 23% | 22% | 22% | — |
| Arm, 1 January | Middle answer, ms | 0.232 | 0.305 | 0.237 | 0.237 | 0.235 | 0.99 (Rust actix-web) |
|  | 99% within, ms | 0.456 | 1.303 | 0.477 | 0.461 | 0.452 | 1.01 (Rust actix-web) |
|  | 99.9% within, ms | 0.952 | 2.375 | 1.043 | 1.021 | 1.199 | 0.93 (Rust hyper) |
|  | Processor for an answer, µs | 10.59 | 20.91 | 11.12 | 9.61 | 9.92 | **1.10** (Rust hyper) |
|  | The most memory, MB | 8.2 | 22.5 | 15.7 | 11.7 | 22.7 | 0.70 (Rust hyper) |
|  | Of its cores, what asks used | 25% | 30% | 26% | 26% | 25% | — |
| Arm, 2 January | Middle answer, ms | 0.291 | 0.323 | 0.288 | 0.287 | 0.290 | 1.01 (Rust hyper) |
|  | 99% within, ms | 0.559 | 1.341 | 0.549 | 0.558 | 0.556 | 1.02 (Go fasthttp) |
|  | 99.9% within, ms | 1.180 | 2.619 | 1.124 | 1.254 | 1.455 | 1.05 (Go fasthttp) |
|  | Processor for an answer, µs | 12.72 | 21.67 | 12.46 | 11.13 | 11.85 | **1.14** (Rust hyper) |
|  | The most memory, MB | 8.0 | 22.4 | 15.2 | 11.9 | 22.6 | 0.67 (Rust hyper) |
|  | Of its cores, what asks used | 30% | 33% | 29% | 29% | 29% | — |

### `rate-55`: 55% of what the slowest answers, 400 clients

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Middle answer, ms | 0.379 | 0.660 | 0.392 | 0.383 | 0.382 | 0.99 (Rust actix-web) |
|  | 99% within, ms | 0.782 | 3.682 | 0.856 | 0.809 | 0.781 | 1.00 (Rust actix-web) |
|  | 99.9% within, ms | 9.797 | 10.809 | 9.197 | 12.402 | 9.802 | **1.07** (Go fasthttp) |
|  | Processor for an answer, µs | 17.04 | 35.89 | 18.55 | 15.19 | 16.57 | **1.12** (Rust hyper) |
|  | The most memory, MB | 8.7 | 22.8 | 16.3 | 13.2 | 23.2 | 0.66 (Rust hyper) |
|  | Of its cores, what asks used | 39% | 54% | 41% | 39% | 39% | — |
| x86-64, 2 January | Middle answer, ms | 0.402 | 0.604 | 0.401 | 0.392 | 0.397 | 1.02 (Rust hyper) |
|  | 99% within, ms | 0.914 | 3.153 | 0.918 | 0.933 | 1.059 | 1.00 (Go fasthttp) |
|  | 99.9% within, ms | 3.050 | 5.000 | 2.775 | 3.538 | 3.274 | **1.10** (Go fasthttp) |
|  | Processor for an answer, µs | 10.67 | 20.90 | 10.50 | 9.52 | 10.04 | **1.12** (Rust hyper) |
|  | The most memory, MB | 8.8 | 23.0 | 16.4 | 13.5 | 23.2 | 0.66 (Rust hyper) |
|  | Of its cores, what asks used | 42% | 52% | 42% | 42% | 42% | — |
| Arm, 1 January | Middle answer, ms | 0.538 | 0.635 | 0.533 | 0.543 | 0.540 | 1.01 (Go fasthttp) |
|  | 99% within, ms | 0.932 | 3.460 | 1.210 | 0.940 | 1.038 | 0.99 (Rust hyper) |
|  | 99.9% within, ms | 3.671 | 5.420 | 2.567 | 3.362 | 4.240 | **1.43** (Go fasthttp) |
|  | Processor for an answer, µs | 10.35 | 18.09 | 10.22 | 9.36 | 9.65 | **1.11** (Rust hyper) |
|  | The most memory, MB | 8.0 | 22.7 | 15.9 | 12.0 | 22.7 | 0.67 (Rust hyper) |
|  | Of its cores, what asks used | 48% | 54% | 48% | 49% | 48% | — |
| Arm, 2 January | Middle answer, ms | 0.585 | 0.683 | 0.567 | 0.599 | 0.588 | 1.03 (Go fasthttp) |
|  | 99% within, ms | 1.157 | 3.573 | 1.152 | 1.223 | 1.302 | 1.00 (Go fasthttp) |
|  | 99.9% within, ms | 5.957 | 6.462 | 4.823 | 7.988 | 6.220 | **1.23** (Go fasthttp) |
|  | Processor for an answer, µs | 11.46 | 18.83 | 10.77 | 10.44 | 10.95 | **1.10** (Rust hyper) |
|  | The most memory, MB | 8.2 | 22.7 | 15.3 | 12.0 | 22.6 | 0.69 (Rust hyper) |
|  | Of its cores, what asks used | 55% | 58% | 53% | 56% | 56% | — |

### `rate-85`: 85% of what the slowest answers, 400 clients

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Middle answer, ms | 0.619 | 1.370 | 0.658 | 0.606 | 0.619 | 1.02 (Rust hyper) |
|  | 99% within, ms | 5.658 | 8.651 | 3.876 | 5.325 | 4.648 | **1.46** (Go fasthttp) |
|  | 99.9% within, ms | 20.497 | 17.229 | 17.385 | 17.952 | 17.850 | **1.19** (Go net/http) |
|  | Processor for an answer, µs | 16.29 | 30.38 | 17.48 | 14.93 | 16.07 | **1.09** (Rust hyper) |
|  | The most memory, MB | 8.8 | 23.0 | 16.5 | 13.1 | 23.2 | 0.67 (Rust hyper) |
|  | Of its cores, what asks used | 57% | 74% | 58% | 58% | 57% | — |
| x86-64, 2 January | Middle answer, ms | 0.659 | 1.391 | 0.660 | 0.644 | 0.641 | 1.03 (Rust actix-web) |
|  | 99% within, ms | 5.098 | 7.636 | 3.924 | 4.823 | 4.819 | **1.30** (Go fasthttp) |
|  | 99.9% within, ms | 16.986 | 11.748 | 13.279 | 16.136 | 15.929 | **1.45** (Go net/http) |
|  | Processor for an answer, µs | 10.42 | 19.09 | 10.18 | 9.51 | 9.97 | **1.10** (Rust hyper) |
|  | The most memory, MB | 8.9 | 23.2 | 16.5 | 13.3 | 23.2 | 0.67 (Rust hyper) |
|  | Of its cores, what asks used | 63% | 74% | 62% | 62% | 62% | — |
| Arm, 1 January | Middle answer, ms | 0.747 | 1.494 | 0.736 | 0.770 | 0.756 | 1.02 (Go fasthttp) |
|  | 99% within, ms | 2.039 | 8.259 | 1.694 | 2.307 | 1.944 | **1.20** (Go fasthttp) |
|  | 99.9% within, ms | 8.494 | 12.765 | 6.666 | 9.562 | 9.026 | **1.27** (Go fasthttp) |
|  | Processor for an answer, µs | 10.05 | 16.91 | 9.51 | 9.31 | 9.67 | **1.08** (Rust hyper) |
|  | The most memory, MB | 8.3 | 22.7 | 15.6 | 12.1 | 22.7 | 0.69 (Rust hyper) |
|  | Of its cores, what asks used | 68% | 77% | 68% | 70% | 69% | — |
| Arm, 2 January | Middle answer, ms | 0.961 | 1.575 | 0.868 | 1.006 | 0.942 | **1.11** (Go fasthttp) |
|  | 99% within, ms | 4.987 | 8.370 | 3.878 | 6.872 | 5.861 | **1.29** (Go fasthttp) |
|  | 99.9% within, ms | 12.936 | 13.606 | 11.091 | 15.503 | 12.271 | **1.17** (Go fasthttp) |
|  | Processor for an answer, µs | 11.60 | 17.52 | 10.24 | 10.49 | 11.02 | **1.13** (Go fasthttp) |
|  | The most memory, MB | 8.2 | 22.9 | 15.3 | 11.9 | 22.6 | 0.69 (Rust hyper) |
|  | Of its cores, what asks used | 83% | 82% | 76% | 86% | 82% | — |

### `ramp`: more and more asked for, 1 KB back

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answered in time at the most, a second | 118,087 | 65,319 | 111,490 | 124,683 | 124,683 | **1.06** (Rust hyper) |
|  | The rate at which one in a thousand is late | 125,324 | 72,556 | 118,728 | 131,920 | 131,920 | 1.05 (Rust hyper) |
|  | The most memory, MB | 27.6 | 60.1 | 52.9 | 55.9 | 71.0 | 0.52 (Go fasthttp) |
|  | Of its cores, what asks used | 93% | 88% | 92% | 93% | 93% | — |
| x86-64, 2 January | Answered in time at the most, a second | 163,348 | 86,620 | 152,382 | 196,230 | 185,270 | **1.20** (Rust hyper) |
|  | The rate at which one in a thousand is late | 175,376 | 98,649 | 164,415 | 208,259 | 197,298 | **1.19** (Rust hyper) |
|  | The most memory, MB | 39.8 | 83.7 | 73.8 | 81.8 | 96.8 | 0.54 (Go fasthttp) |
|  | Of its cores, what asks used | 98% | 95% | 97% | 98% | 98% | — |
| Arm, 1 January | Answered in time at the most, a second | 203,495 | 101,192 | 180,611 | 216,806 | 237,595 | **1.17** (Rust actix-web) |
|  | The rate at which one in a thousand is late | 215,973 | 113,670 | 193,239 | 204,606 | 238,707 | **1.11** (Rust actix-web) |
|  | The most memory, MB | 45.1 | 94.1 | 79.3 | 90.5 | 116.4 | 0.57 (Go fasthttp) |
|  | Of its cores, what asks used | 95% | 89% | 93% | 95% | 95% | — |
| Arm, 2 January | Answered in time at the most, a second | 175,562 | 98,282 | 175,562 | 197,643 | 197,643 | **1.13** (Rust hyper) |
|  | The rate at which one in a thousand is late | 187,680 | 110,400 | 176,640 | 209,760 | 209,760 | **1.12** (Rust hyper) |
|  | The most memory, MB | 39.5 | 85.1 | 77.0 | 84.2 | 100.4 | 0.51 (Go fasthttp) |
|  | Of its cores, what asks used | 95% | 90% | 95% | 95% | 96% | — |

### `close`: 16 requests on each connection, 50 at a time

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 123,335 | 57,468 | 110,370 | 123,808 | 109,100 | 1.00 (Rust hyper) |
|  | Processor for an answer, µs | 15.89 | 34.52 | 17.92 | 15.86 | 18.15 | 1.00 (Rust hyper) |
|  | The most memory, MB | 6.3 | 14.8 | 14.5 | 7.3 | 17.2 | 0.86 (Rust hyper) |
|  | Of its cores, what asks used | 95% | 56% | 92% | 97% | 92% | — |
| x86-64, 2 January | Answers a second | 199,766 | 100,881 | 189,015 | 208,242 | 190,481 | 1.04 (Rust hyper) |
|  | Processor for an answer, µs | 9.84 | 19.62 | 10.28 | 9.43 | 10.45 | 1.04 (Rust hyper) |
|  | The most memory, MB | 6.4 | 15.0 | 14.6 | 7.6 | 17.2 | 0.84 (Rust hyper) |
|  | Of its cores, what asks used | 91% | 51% | 90% | 96% | 92% | — |
| Arm, 1 January | Answers a second | 215,719 | 95,316 | 187,164 | 240,983 | 208,427 | **1.12** (Rust hyper) |
|  | Processor for an answer, µs | 9.05 | 20.46 | 10.22 | 8.11 | 9.37 | **1.12** (Rust hyper) |
|  | The most memory, MB | 5.8 | 14.5 | 13.8 | 6.3 | 16.5 | 0.93 (Rust hyper) |
|  | Of its cores, what asks used | 83% | 50% | 80% | 94% | 88% | — |
| Arm, 2 January | Answers a second | 204,535 | 88,842 | 182,777 | 230,232 | 204,865 | **1.13** (Rust hyper) |
|  | Processor for an answer, µs | 9.62 | 21.98 | 10.33 | 8.47 | 9.52 | **1.14** (Rust hyper) |
|  | The most memory, MB | 5.9 | 14.6 | 13.7 | 6.1 | 16.5 | 0.96 (Rust hyper) |
|  | Of its cores, what asks used | 84% | 52% | 83% | 95% | 90% | — |

### `json`: orders of 20 KB, a quarter of them broken, 50 clients

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 8,788 | 4,235 | 4,717 | 10,299 | 12,677 | **1.44** (Rust actix-web) |
|  | Processor for an answer, µs | 227.93 | 470.47 | 421.02 | 194.39 | 157.86 | **1.44** (Rust actix-web) |
|  | The most memory, MB | 10.9 | 15.0 | 19.5 | 9.1 | 27.2 | **1.19** (Rust hyper) |
|  | Of its cores, what asks used | 9% | 6% | 5% | 11% | 13% | — |
| x86-64, 2 January | Answers a second | 10,889 | 5,086 | 5,460 | 12,130 | 15,336 | **1.41** (Rust actix-web) |
|  | Processor for an answer, µs | 183.85 | 391.47 | 364.08 | 165.04 | 130.54 | **1.41** (Rust actix-web) |
|  | The most memory, MB | 8.6 | 15.3 | 19.8 | 9.2 | 28.8 | 0.93 (Rust hyper) |
|  | Of its cores, what asks used | 8% | 4% | 4% | 9% | 12% | — |
| Arm, 1 January | Answers a second | 13,638 | 8,091 | 8,528 | 20,294 | 24,271 | **1.78** (Rust actix-web) |
|  | Processor for an answer, µs | 146.80 | 240.64 | 225.60 | 98.60 | 82.53 | **1.78** (Rust actix-web) |
|  | The most memory, MB | 10.3 | 14.7 | 19.1 | 8.0 | 26.5 | **1.28** (Rust hyper) |
|  | Of its cores, what asks used | 10% | 8% | 7% | 15% | 17% | — |
| Arm, 2 January | Answers a second | 14,353 | 7,833 | 8,314 | 20,035 | 22,487 | **1.57** (Rust actix-web) |
|  | Processor for an answer, µs | 139.55 | 248.55 | 231.41 | 99.92 | 88.69 | **1.57** (Rust actix-web) |
|  | The most memory, MB | 8.1 | 14.8 | 19.2 | 8.1 | 26.5 | 0.99 (Rust hyper) |
|  | Of its cores, what asks used | 13% | 9% | 8% | 17% | 19% | — |

### `upload`: 64 KB in chunks, its length not told, 64 clients

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 17,209 | 11,828 | 13,898 | 26,030 | 23,912 | **1.51** (Rust hyper) |
|  | Processor for an answer, µs | 116.22 | 156.92 | 133.49 | 76.91 | 83.72 | **1.51** (Rust hyper) |
|  | The most memory, MB | 12.3 | 14.8 | 15.2 | 17.6 | 54.6 | 0.83 (Go net/http) |
|  | Of its cores, what asks used | 22% | 18% | 21% | 38% | 35% | — |
| x86-64, 2 January | Answers a second | 19,632 | 13,954 | 15,011 | 22,047 | 19,294 | **1.12** (Rust hyper) |
|  | Processor for an answer, µs | 101.98 | 136.80 | 125.99 | 90.81 | 103.71 | **1.12** (Rust hyper) |
|  | The most memory, MB | 16.4 | 14.9 | 14.9 | 18.0 | 55.4 | **1.10** (Go fasthttp) |
|  | Of its cores, what asks used | 20% | 16% | 17% | 24% | 23% | — |
| Arm, 1 January | Answers a second | 21,939 | 16,123 | 19,022 | 33,556 | 33,812 | **1.54** (Rust actix-web) |
|  | Processor for an answer, µs | 91.16 | 109.66 | 93.18 | 59.63 | 59.15 | **1.54** (Rust actix-web) |
|  | The most memory, MB | 12.1 | 15.3 | 16.3 | 16.3 | 53.7 | 0.79 (Go net/http) |
|  | Of its cores, what asks used | 20% | 17% | 19% | 29% | 31% | — |
| Arm, 2 January | Answers a second | 27,804 | 15,070 | 18,214 | 32,465 | 31,666 | **1.17** (Rust hyper) |
|  | Processor for an answer, µs | 71.97 | 116.39 | 96.61 | 61.67 | 63.22 | **1.17** (Rust hyper) |
|  | The most memory, MB | 15.6 | 15.3 | 15.7 | 16.4 | 55.1 | 1.02 (Go net/http) |
|  | Of its cores, what asks used | 27% | 18% | 22% | 33% | 36% | — |

### `form`: 200 fields beyond ASCII and 20 small files, in turn, 50 clients

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 14,783 | 6,350 | 13,013 | 12,066 | 12,968 | 0.88 (Go fasthttp) |
|  | Processor for an answer, µs | 135.36 | 306.46 | 152.77 | 166.00 | 154.30 | 0.89 (Go fasthttp) |
|  | The most memory, MB | 15.5 | 15.5 | 20.6 | 11.6 | 33.4 | **1.34** (Rust hyper) |
|  | Of its cores, what asks used | 16% | 7% | 14% | 12% | 14% | — |
| x86-64, 2 January | Answers a second | 15,395 | 7,316 | 16,939 | 11,679 | 13,380 | **1.10** (Go fasthttp) |
|  | Processor for an answer, µs | 129.98 | 266.19 | 117.42 | 171.42 | 149.63 | **1.11** (Go fasthttp) |
|  | The most memory, MB | 15.3 | 15.9 | 20.5 | 11.9 | 33.3 | **1.29** (Rust hyper) |
|  | Of its cores, what asks used | 13% | 5% | 12% | 9% | 11% | — |
| Arm, 1 January | Answers a second | 25,551 | 9,202 | 25,182 | 21,878 | 24,646 | 0.99 (Go fasthttp) |
|  | Processor for an answer, µs | 78.31 | 199.03 | 77.50 | 91.49 | 81.19 | 1.01 (Go fasthttp) |
|  | The most memory, MB | 15.4 | 16.7 | 20.2 | 10.4 | 32.6 | **1.48** (Rust hyper) |
|  | Of its cores, what asks used | 15% | 7% | 17% | 14% | 16% | — |
| Arm, 2 January | Answers a second | 24,717 | 8,866 | 24,548 | 21,212 | 23,691 | 0.99 (Go fasthttp) |
|  | Processor for an answer, µs | 80.96 | 206.74 | 79.36 | 94.33 | 84.42 | 1.02 (Go fasthttp) |
|  | The most memory, MB | 15.4 | 16.4 | 19.8 | 10.4 | 32.5 | **1.48** (Rust hyper) |
|  | Of its cores, what asks used | 16% | 8% | 19% | 16% | 18% | — |

### `download`: 100 pieces of 1 KB, each sent at once, 50 clients

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 1,705 | 1,598 | 3,064 | 37,302 | 26,174 | **21.88** (Rust hyper) |
|  | Processor for an answer, µs | 1176.82 | 1259.62 | 653.98 | 53.64 | 76.49 | **21.94** (Rust hyper) |
|  | The most memory, MB | 7.5 | 14.5 | 14.6 | 12.0 | 25.2 | 0.63 (Rust hyper) |
|  | Of its cores, what asks used | 54% | 46% | 48% | 65% | 56% | — |
| x86-64, 2 January | Answers a second | 2,671 | 2,985 | 5,216 | 43,058 | 33,649 | **16.12** (Rust hyper) |
|  | Processor for an answer, µs | 750.17 | 671.09 | 383.66 | 46.47 | 59.44 | **16.14** (Rust hyper) |
|  | The most memory, MB | 7.6 | 14.7 | 14.5 | 12.2 | 25.1 | 0.62 (Rust hyper) |
|  | Of its cores, what asks used | 46% | 49% | 48% | 57% | 55% | — |
| Arm, 1 January | Answers a second | 3,293 | 4,512 | 7,139 | 49,793 | 50,037 | **15.20** (Rust actix-web) |
|  | Processor for an answer, µs | 608.64 | 443.52 | 279.74 | 40.18 | 39.99 | **15.22** (Rust actix-web) |
|  | The most memory, MB | 7.0 | 14.2 | 13.8 | 10.8 | 24.5 | 0.65 (Rust hyper) |
|  | Of its cores, what asks used | 47% | 55% | 55% | 62% | 71% | — |
| Arm, 2 January | Answers a second | 3,212 | 4,216 | 6,776 | 47,596 | 40,097 | **14.82** (Rust hyper) |
|  | Processor for an answer, µs | 624.18 | 474.59 | 294.71 | 42.04 | 49.89 | **14.85** (Rust hyper) |
|  | The most memory, MB | 7.0 | 14.2 | 13.8 | 10.7 | 24.5 | 0.65 (Rust hyper) |
|  | Of its cores, what asks used | 46% | 56% | 55% | 66% | 68% | — |

### `events`: an event of 1 KB each 100 ms, 5,000 clients

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Middle answer, ms | 1.188 | 0.649 | 0.078 | 1.307 | 1.311 | **15.27** (Go fasthttp) |
|  | 99% within, ms | 2.236 | 1.323 | 2.097 | 2.171 | 2.171 | **1.69** (Go net/http) |
|  | 99.9% within, ms | 3.088 | 9.863 | 3.064 | 2.736 | 2.556 | **1.21** (Rust actix-web) |
|  | Processor for an answer, µs | 15.32 | 17.40 | 18.34 | 11.28 | 11.42 | **1.36** (Rust hyper) |
|  | The most memory, MB | 61.1 | 157.4 | 170.6 | 90.0 | 107.2 | 0.68 (Rust hyper) |
|  | Of its cores, what asks used | 25% | 27% | 27% | 28% | 26% | — |
| x86-64, 2 January | Middle answer, ms | 1.049 | 0.639 | 0.067 | 1.241 | 1.216 | **15.70** (Go fasthttp) |
|  | 99% within, ms | 1.819 | 1.262 | 2.392 | 2.052 | 2.015 | **1.44** (Go net/http) |
|  | 99.9% within, ms | 2.171 | 7.832 | 3.015 | 2.376 | 2.294 | 0.95 (Rust actix-web) |
|  | Processor for an answer, µs | 12.54 | 13.58 | 14.74 | 9.38 | 8.64 | **1.45** (Rust actix-web) |
|  | The most memory, MB | 61.3 | 154.3 | 170.6 | 90.1 | 107.2 | 0.68 (Rust hyper) |
|  | Of its cores, what asks used | 16% | 20% | 19% | 20% | 15% | — |
| Arm, 1 January | Middle answer, ms | 1.233 | 0.625 | 0.072 | 1.282 | 1.233 | **17.15** (Go fasthttp) |
|  | 99% within, ms | 2.605 | 1.200 | 3.203 | 2.019 | 2.007 | **2.17** (Go net/http) |
|  | 99.9% within, ms | 3.326 | 1.470 | 6.013 | 2.105 | 2.093 | **2.26** (Go net/http) |
|  | Processor for an answer, µs | 11.54 | 11.18 | 12.84 | 8.92 | 7.18 | **1.61** (Rust actix-web) |
|  | The most memory, MB | 60.9 | 159.1 | 170.2 | 88.8 | 106.5 | 0.69 (Rust hyper) |
|  | Of its cores, what asks used | 13% | 15% | 15% | 15% | 14% | — |
| Arm, 2 January | Middle answer, ms | 1.237 | 0.633 | 0.039 | 1.278 | 1.241 | **31.80** (Go fasthttp) |
|  | 99% within, ms | 2.966 | 1.212 | 3.498 | 2.027 | 2.019 | **2.45** (Go net/http) |
|  | 99.9% within, ms | 4.162 | 2.015 | 6.390 | 2.261 | 2.114 | **2.07** (Go net/http) |
|  | Processor for an answer, µs | 11.94 | 12.14 | 13.62 | 9.66 | 7.70 | **1.55** (Rust actix-web) |
|  | The most memory, MB | 61.0 | 159.0 | 170.0 | 88.8 | 106.7 | 0.69 (Rust hyper) |
|  | Of its cores, what asks used | 15% | 16% | 16% | 17% | 14% | — |

### `https`: 100 KB over TLS, a new handshake after 20 requests, 50 clients

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 11,831 | 10,024 | 11,269 | 13,097 | 13,131 | **1.11** (Rust actix-web) |
|  | Processor for an answer, µs | 137.70 | 197.92 | 176.33 | 109.49 | 108.60 | **1.27** (Rust actix-web) |
|  | The most memory, MB | 9.3 | 16.1 | 29.3 | 16.1 | 23.6 | 0.58 (Rust hyper) |
|  | Of its cores, what asks used | 100% | 78% | 92% | 100% | 100% | — |
| x86-64, 2 January | Answers a second | 18,495 | 14,745 | 15,998 | 23,311 | 23,323 | **1.26** (Rust actix-web) |
|  | Processor for an answer, µs | 62.21 | 134.34 | 124.39 | 70.59 | 63.21 | 0.98 (Rust actix-web) |
|  | The most memory, MB | 13.5 | 16.3 | 28.8 | 17.1 | 23.5 | 0.83 (Go net/http) |
|  | Of its cores, what asks used | 100% | 70% | 83% | 99% | 100% | — |
| Arm, 1 January | Answers a second | 19,073 | 19,520 | 19,765 | 23,831 | 23,578 | **1.25** (Rust hyper) |
|  | Processor for an answer, µs | 92.17 | 99.64 | 94.30 | 76.03 | 72.36 | **1.27** (Rust actix-web) |
|  | The most memory, MB | 8.9 | 15.6 | 28.5 | 16.3 | 20.9 | 0.57 (Go net/http) |
|  | Of its cores, what asks used | 99% | 87% | 95% | 99% | 99% | — |
| Arm, 2 January | Answers a second | 17,754 | 18,881 | 18,304 | 20,926 | 20,988 | **1.18** (Rust actix-web) |
|  | Processor for an answer, µs | 75.14 | 103.17 | 99.43 | 81.48 | 76.40 | 0.98 (Rust actix-web) |
|  | The most memory, MB | 12.9 | 15.7 | 28.4 | 15.3 | 21.0 | 0.84 (Rust hyper) |
|  | Of its cores, what asks used | 99% | 91% | 96% | 99% | 100% | — |

### `idle-uploads`: 1,000 silent clients that each sent 1 MB before

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | The most memory, MB | 83.2 | 38.1 | 56.0 | 420.0 | 461.2 | **2.18** (Go net/http) |
|  | Memory for each client, KB | 11.0 | 25.9 | 43.6 | 424.4 | 434.2 | 0.42 (Go net/http) |
|  | Of its cores, what asks used | 1% | 1% | 1% | 1% | 1% | — |
| x86-64, 2 January | The most memory, MB | 82.6 | 38.9 | 48.4 | 458.1 | 459.2 | **2.12** (Go net/http) |
|  | Memory for each client, KB | 11.0 | 26.4 | 35.6 | 449.5 | 421.9 | 0.41 (Go net/http) |
|  | Of its cores, what asks used | 2% | 2% | 2% | 2% | 2% | — |
| Arm, 1 January | The most memory, MB | 82.3 | 37.4 | 51.0 | 420.1 | 458.6 | **2.20** (Go net/http) |
|  | Memory for each client, KB | 11.0 | 25.4 | 39.2 | 399.1 | 436.3 | 0.43 (Go net/http) |
|  | Of its cores, what asks used | 1% | 1% | 1% | 1% | 1% | — |
| Arm, 2 January | The most memory, MB | 82.1 | 38.4 | 51.8 | 421.4 | 450.6 | **2.14** (Go net/http) |
|  | Memory for each client, KB | 11.0 | 26.3 | 40.2 | 417.7 | 428.1 | 0.42 (Go net/http) |
|  | Of its cores, what asks used | 1% | 1% | 1% | 1% | 1% | — |

### `idle-slow`: 10,000 silent clients that each sent 700 bytes in four seconds before

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | The most memory, MB | 114.2 | 247.4 | 199.0 | 239.7 | 193.2 | 0.59 (Rust actix-web) |
|  | Memory for each client, KB | 10.9 | 24.0 | 19.2 | 24.1 | 18.0 | 0.60 (Rust actix-web) |
|  | Of its cores, what asks used | 20% | 19% | 19% | 20% | 20% | — |
| x86-64, 2 January | The most memory, MB | 114.1 | 247.2 | 198.1 | 244.2 | 193.2 | 0.59 (Rust actix-web) |
|  | Memory for each client, KB | 10.9 | 23.9 | 19.1 | 24.5 | 18.0 | 0.60 (Rust actix-web) |
|  | Of its cores, what asks used | 14% | 13% | 13% | 13% | 14% | — |
| Arm, 1 January | The most memory, MB | 115.4 | 245.0 | 197.2 | 262.7 | 192.6 | 0.60 (Rust actix-web) |
|  | Memory for each client, KB | 11.0 | 23.7 | 19.1 | 26.6 | 18.0 | 0.61 (Rust actix-web) |
|  | Of its cores, what asks used | 10% | 9% | 9% | 10% | 10% | — |
| Arm, 2 January | The most memory, MB | 115.3 | 240.8 | 196.5 | 257.0 | 192.6 | 0.60 (Rust actix-web) |
|  | Memory for each client, KB | 11.0 | 23.3 | 19.1 | 26.0 | 18.0 | 0.61 (Rust actix-web) |
|  | Of its cores, what asks used | 11% | 10% | 10% | 12% | 12% | — |

### `log-file`: a line of the log for each answer, 1 KB of text in it, to a file, 50 clients

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 91,510 | 39,895 | 69,302 | 84,967 | 79,638 | 0.93 (Rust hyper) |
|  | Processor for an answer, µs | 21.67 | 49.74 | 28.52 | 23.37 | 24.96 | 0.93 (Rust hyper) |
|  | The most memory, MB | 6.4 | 15.0 | 15.0 | 10.3 | 23.2 | 0.62 (Rust hyper) |
|  | Of its cores, what asks used | 75% | 41% | 66% | 77% | 73% | — |
| x86-64, 2 January | Answers a second | 128,900 | 67,390 | 117,720 | 128,147 | 121,580 | 0.99 (Rust hyper) |
|  | Processor for an answer, µs | 15.39 | 29.46 | 16.74 | 15.48 | 16.41 | 0.99 (Rust hyper) |
|  | The most memory, MB | 6.4 | 15.1 | 15.2 | 10.9 | 25.2 | 0.59 (Rust hyper) |
|  | Of its cores, what asks used | 67% | 39% | 66% | 71% | 68% | — |
| Arm, 1 January | Answers a second | 147,566 | 68,677 | 110,499 | 152,524 | 157,578 | **1.07** (Rust actix-web) |
|  | Processor for an answer, µs | 13.40 | 28.54 | 17.09 | 12.45 | 12.60 | **1.08** (Rust hyper) |
|  | The most memory, MB | 5.9 | 14.5 | 14.3 | 9.7 | 24.3 | 0.61 (Rust hyper) |
|  | Of its cores, what asks used | 61% | 42% | 59% | 71% | 74% | — |
| Arm, 2 January | Answers a second | 141,025 | 63,411 | 111,795 | 157,277 | 154,559 | **1.12** (Rust hyper) |
|  | Processor for an answer, µs | 14.00 | 30.95 | 17.27 | 12.19 | 12.77 | **1.15** (Rust hyper) |
|  | The most memory, MB | 5.9 | 14.5 | 14.3 | 9.7 | 24.5 | 0.61 (Rust hyper) |
|  | Of its cores, what asks used | 63% | 41% | 60% | 76% | 82% | — |

### `log-network`: the same over a connection, 10,000 requests a second

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Middle answer, ms | 0.161 | 0.304 | 0.215 | 0.166 | 0.179 | 0.97 (Rust hyper) |
|  | 99% within, ms | 0.320 | 0.907 | 0.460 | 0.350 | 0.358 | 0.91 (Rust hyper) |
|  | 99.9% within, ms | 0.895 | 1.777 | 1.018 | 0.802 | 0.884 | **1.12** (Rust hyper) |
|  | Processor for an answer, µs | 28.40 | 66.71 | 44.90 | 30.20 | 32.60 | 0.94 (Rust hyper) |
|  | The most memory, MB | 11.0 | 15.3 | 15.2 | 10.9 | 25.2 | 1.00 (Rust hyper) |
|  | Of its cores, what asks used | 16% | 20% | 18% | 17% | 17% | — |
| x86-64, 2 January | Middle answer, ms | 0.113 | 0.186 | 0.136 | 0.106 | 0.111 | **1.07** (Rust hyper) |
|  | 99% within, ms | 0.239 | 0.537 | 0.291 | 0.238 | 0.230 | 1.04 (Rust actix-web) |
|  | 99.9% within, ms | 0.931 | 1.158 | 0.621 | 0.437 | 0.478 | **2.13** (Rust hyper) |
|  | Processor for an answer, µs | 20.30 | 41.01 | 26.30 | 18.80 | 19.90 | **1.08** (Rust hyper) |
|  | The most memory, MB | 10.7 | 15.3 | 15.4 | 11.1 | 25.2 | 0.97 (Rust hyper) |
|  | Of its cores, what asks used | 11% | 13% | 11% | 11% | 12% | — |
| Arm, 1 January | Middle answer, ms | 0.122 | 0.214 | 0.165 | 0.116 | 0.116 | **1.06** (Rust actix-web) |
|  | 99% within, ms | 0.228 | 0.518 | 0.320 | 0.223 | 0.229 | 1.02 (Rust hyper) |
|  | 99.9% within, ms | 0.768 | 1.156 | 0.610 | 0.419 | 0.520 | **1.83** (Rust hyper) |
|  | Processor for an answer, µs | 19.20 | 42.51 | 27.90 | 16.80 | 17.30 | **1.14** (Rust hyper) |
|  | The most memory, MB | 10.4 | 14.7 | 14.5 | 9.7 | 24.5 | **1.07** (Rust hyper) |
|  | Of its cores, what asks used | 12% | 15% | 14% | 13% | 13% | — |
| Arm, 2 January | Middle answer, ms | 0.144 | 0.235 | 0.192 | 0.137 | 0.138 | 1.05 (Rust hyper) |
|  | 99% within, ms | 0.278 | 0.580 | 0.357 | 0.275 | 0.273 | 1.02 (Rust actix-web) |
|  | 99.9% within, ms | 0.822 | 1.203 | 0.736 | 0.574 | 0.479 | **1.72** (Rust actix-web) |
|  | Processor for an answer, µs | 21.50 | 45.70 | 29.60 | 18.70 | 19.20 | **1.15** (Rust hyper) |
|  | The most memory, MB | 10.1 | 14.7 | 14.4 | 9.8 | 24.6 | 1.04 (Rust hyper) |
|  | Of its cores, what asks used | 15% | 17% | 15% | 15% | 15% | — |

## A server of HTTP/2, the second input

### `http2-ping-100`: 4 bytes back over HTTP/2, 100 clients with one request at a time

| | | SG | Go net/http | Rust hyper | SG and the best |
|---|---|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 188,969 | 54,126 | 188,704 | 1.00 (Rust hyper) |
|  | Processor for an answer, µs | 10.56 | 36.58 | 10.58 | 1.00 (Rust hyper) |
|  | The most memory, MB | 7.9 | 19.1 | 9.4 | 0.85 (Rust hyper) |
|  | Of its cores, what asks used | 82% | 45% | 86% | — |
| x86-64, 2 January | Answers a second | 150,095 | 47,050 | 137,139 | 0.91 (Rust hyper) |
|  | Processor for an answer, µs | 13.27 | 42.14 | 14.54 | 0.91 (Rust hyper) |
|  | The most memory, MB | 8.0 | 18.8 | 9.4 | 0.85 (Rust hyper) |
|  | Of its cores, what asks used | 98% | 59% | 92% | — |
| Arm, 1 January | Answers a second | 251,587 | 70,357 | 266,045 | **1.06** (Rust hyper) |
|  | Processor for an answer, µs | 7.91 | 27.53 | 7.51 | 1.05 (Rust hyper) |
|  | The most memory, MB | 7.3 | 18.8 | 8.0 | 0.91 (Rust hyper) |
|  | Of its cores, what asks used | 79% | 42% | 84% | — |
| Arm, 2 January | Answers a second | 166,816 | 46,970 | 170,335 | 1.02 (Rust hyper) |
|  | Processor for an answer, µs | 11.97 | 41.81 | 11.69 | 1.02 (Rust hyper) |
|  | The most memory, MB | 7.6 | 18.5 | 8.2 | 0.92 (Rust hyper) |
|  | Of its cores, what asks used | 77% | 43% | 84% | — |

### `http2-rate-25`: 25% of what the slowest answers over HTTP/2, over TLS, 40 clients with 10 requests at once

| | | SG | Go net/http | Rust hyper | SG and the best |
|---|---|---:|---:|---:|---:|
| x86-64, 1 January | Middle answer, ms | 0.176 | 0.330 | 0.178 | 0.99 (Rust hyper) |
|  | 99% within, ms | 0.292 | 1.746 | 0.301 | 0.97 (Rust hyper) |
|  | 99.9% within, ms | 7.052 | 15.890 | 4.356 | **1.62** (Rust hyper) |
|  | Processor for an answer, µs | 10.70 | 33.24 | 9.27 | **1.15** (Rust hyper) |
|  | The most memory, MB | 8.1 | 20.2 | 9.7 | 0.83 (Rust hyper) |
|  | Of its cores, what asks used | 15% | 22% | 15% | — |
| x86-64, 2 January | Middle answer, ms | 0.169 | 0.383 | 0.165 | 1.02 (Rust hyper) |
|  | 99% within, ms | 0.306 | 1.650 | 0.304 | 1.01 (Rust hyper) |
|  | 99.9% within, ms | 6.905 | 17.932 | 4.962 | **1.39** (Rust hyper) |
|  | Processor for an answer, µs | 14.74 | 45.52 | 13.89 | **1.06** (Rust hyper) |
|  | The most memory, MB | 7.9 | 20.3 | 9.7 | 0.82 (Rust hyper) |
|  | Of its cores, what asks used | 17% | 26% | 16% | — |
| Arm, 1 January | Middle answer, ms | 0.136 | 0.326 | 0.122 | **1.11** (Rust hyper) |
|  | 99% within, ms | 0.250 | 1.390 | 0.241 | 1.04 (Rust hyper) |
|  | 99.9% within, ms | 2.276 | 12.623 | 3.523 | 0.65 (Rust hyper) |
|  | Processor for an answer, µs | 7.36 | 26.62 | 6.42 | **1.15** (Rust hyper) |
|  | The most memory, MB | 7.4 | 19.7 | 7.9 | 0.93 (Rust hyper) |
|  | Of its cores, what asks used | 15% | 21% | 14% | — |
| Arm, 2 January | Middle answer, ms | 0.258 | 0.443 | 0.247 | 1.04 (Rust hyper) |
|  | 99% within, ms | 0.472 | 2.203 | 0.456 | 1.04 (Rust hyper) |
|  | 99.9% within, ms | 7.297 | 16.111 | 5.522 | **1.32** (Rust hyper) |
|  | Processor for an answer, µs | 17.11 | 44.14 | 15.12 | **1.13** (Rust hyper) |
|  | The most memory, MB | 7.4 | 19.3 | 7.8 | 0.94 (Rust hyper) |
|  | Of its cores, what asks used | 25% | 33% | 25% | — |

### `http2-rate-55`: 55% of what the slowest answers over HTTP/2, over TLS, 40 clients with 10 requests at once

| | | SG | Go net/http | Rust hyper | SG and the best |
|---|---|---:|---:|---:|---:|
| x86-64, 1 January | Middle answer, ms | 0.248 | 0.778 | 0.239 | 1.04 (Rust hyper) |
|  | 99% within, ms | 0.461 | 3.995 | 0.476 | 0.97 (Rust hyper) |
|  | 99.9% within, ms | 5.278 | 24.036 | 5.454 | 0.97 (Rust hyper) |
|  | Processor for an answer, µs | 8.48 | 32.61 | 7.28 | **1.16** (Rust hyper) |
|  | The most memory, MB | 8.3 | 21.3 | 9.9 | 0.84 (Rust hyper) |
|  | Of its cores, what asks used | 25% | 40% | 24% | — |
| x86-64, 2 January | Middle answer, ms | 0.277 | 0.853 | 0.279 | 0.99 (Rust hyper) |
|  | 99% within, ms | 0.530 | 12.173 | 0.515 | 1.03 (Rust hyper) |
|  | 99.9% within, ms | 5.526 | 29.921 | 5.490 | 1.01 (Rust hyper) |
|  | Processor for an answer, µs | 12.01 | 41.54 | 11.88 | 1.01 (Rust hyper) |
|  | The most memory, MB | 8.5 | 20.9 | 9.9 | 0.86 (Rust hyper) |
|  | Of its cores, what asks used | 28% | 46% | 28% | — |
| Arm, 1 January | Middle answer, ms | 0.236 | 0.810 | 0.225 | 1.05 (Rust hyper) |
|  | 99% within, ms | 0.475 | 4.141 | 0.446 | **1.07** (Rust hyper) |
|  | 99.9% within, ms | 3.576 | 20.282 | 2.677 | **1.34** (Rust hyper) |
|  | Processor for an answer, µs | 6.41 | 25.65 | 5.28 | **1.21** (Rust hyper) |
|  | The most memory, MB | 7.9 | 20.8 | 8.2 | 0.96 (Rust hyper) |
|  | Of its cores, what asks used | 27% | 41% | 25% | — |
| Arm, 2 January | Middle answer, ms | 0.403 | 0.878 | 0.388 | 1.04 (Rust hyper) |
|  | 99% within, ms | 0.719 | 5.572 | 0.720 | 1.00 (Rust hyper) |
|  | 99.9% within, ms | 6.573 | 27.273 | 5.239 | **1.25** (Rust hyper) |
|  | Processor for an answer, µs | 12.00 | 36.43 | 10.63 | **1.13** (Rust hyper) |
|  | The most memory, MB | 7.8 | 20.9 | 8.1 | 0.96 (Rust hyper) |
|  | Of its cores, what asks used | 38% | 54% | 37% | — |

### `http2-rate-85`: 85% of what the slowest answers over HTTP/2, over TLS, 40 clients with 10 requests at once

| | | SG | Go net/http | Rust hyper | SG and the best |
|---|---|---:|---:|---:|---:|
| x86-64, 1 January | Middle answer, ms | 0.354 | 250.653 | 0.335 | **1.06** (Rust hyper) |
|  | 99% within, ms | 0.789 | 540.995 | 0.760 | 1.04 (Rust hyper) |
|  | 99.9% within, ms | 4.486 | 551.068 | 4.442 | 1.01 (Rust hyper) |
|  | Processor for an answer, µs | 7.65 | 36.82 | 6.79 | **1.13** (Rust hyper) |
|  | The most memory, MB | 8.6 | 23.8 | 9.9 | 0.86 (Rust hyper) |
|  | Of its cores, what asks used | 34% | 58% | 32% | — |
| x86-64, 2 January | Middle answer, ms | 0.359 | 135.270 | 0.341 | 1.05 (Rust hyper) |
|  | 99% within, ms | 0.650 | 178.706 | 0.626 | 1.04 (Rust hyper) |
|  | 99.9% within, ms | 7.289 | 184.681 | 7.518 | 0.97 (Rust hyper) |
|  | Processor for an answer, µs | 9.51 | 42.13 | 8.53 | **1.12** (Rust hyper) |
|  | The most memory, MB | 8.6 | 23.8 | 9.9 | 0.87 (Rust hyper) |
|  | Of its cores, what asks used | 34% | 65% | 32% | — |
| Arm, 1 January | Middle answer, ms | 0.362 | 96.897 | 0.331 | **1.09** (Rust hyper) |
|  | 99% within, ms | 0.670 | 162.862 | 0.630 | **1.06** (Rust hyper) |
|  | 99.9% within, ms | 3.364 | 168.736 | 2.968 | **1.13** (Rust hyper) |
|  | Processor for an answer, µs | 5.60 | 26.14 | 4.77 | **1.17** (Rust hyper) |
|  | The most memory, MB | 7.9 | 23.2 | 8.1 | 0.98 (Rust hyper) |
|  | Of its cores, what asks used | 36% | 59% | 35% | — |
| Arm, 2 January | Middle answer, ms | 0.629 | 1.941 | 0.622 | 1.01 (Rust hyper) |
|  | 99% within, ms | 1.125 | 36.276 | 1.111 | 1.01 (Rust hyper) |
|  | 99.9% within, ms | 7.513 | 43.204 | 6.986 | **1.08** (Rust hyper) |
|  | Processor for an answer, µs | 10.29 | 33.26 | 9.38 | **1.10** (Rust hyper) |
|  | The most memory, MB | 7.9 | 22.2 | 8.1 | 0.97 (Rust hyper) |
|  | Of its cores, what asks used | 47% | 68% | 47% | — |

### `http2-page`: the 48 parts of a page at once over HTTP/2, 8 of them of 100 KB, 200 browsers

| | | SG | Go net/http | Rust hyper | SG and the best |
|---|---|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 82,494 | 28,974 | 89,739 | **1.09** (Rust hyper) |
|  | Middle page, its small answers there, ms | 77.595 | 273.678 | 108.528 | 0.71 (Rust hyper) |
|  | 99% of pages, their small answers there, ms | 170.918 | 947.913 | 217.579 | 0.79 (Rust hyper) |
|  | Middle page, all of it there, ms | 111.411 | 281.018 | 108.790 | 1.02 (Rust hyper) |
|  | 99% of pages, all of them there, ms | 225.968 | 975.176 | 217.579 | 1.04 (Rust hyper) |
|  | Processor for an answer, µs | 24.85 | 77.06 | 21.42 | **1.16** (Rust hyper) |
|  | The most memory, MB | 119.8 | 142.7 | 105.0 | **1.14** (Rust hyper) |
|  | Of its cores, what asks used | 37% | 24% | 46% | — |
| x86-64, 2 January | Answers a second | 88,864 | 25,563 | 64,992 | 0.73 (Rust hyper) |
|  | Middle page, its small answers there, ms | 71.303 | 314.573 | 146.801 | 0.49 (Rust hyper) |
|  | 99% of pages, their small answers there, ms | 163.054 | 1069.547 | 250.610 | 0.65 (Rust hyper) |
|  | Middle page, all of it there, ms | 101.974 | 320.864 | 147.325 | 0.69 (Rust hyper) |
|  | 99% of pages, all of them there, ms | 214.958 | 1115.685 | 251.134 | 0.86 (Rust hyper) |
|  | Processor for an answer, µs | 23.14 | 88.76 | 31.24 | 0.74 (Rust hyper) |
|  | The most memory, MB | 139.2 | 144.2 | 90.4 | **1.54** (Rust hyper) |
|  | Of its cores, what asks used | 41% | 25% | 49% | — |
| Arm, 1 January | Answers a second | 167,555 | 47,436 | 153,575 | 0.92 (Rust hyper) |
|  | Middle page, its small answers there, ms | 37.749 | 169.345 | 57.410 | 0.66 (Rust hyper) |
|  | 99% of pages, their small answers there, ms | 83.886 | 559.940 | 126.878 | 0.66 (Rust hyper) |
|  | Middle page, all of it there, ms | 54.526 | 174.064 | 57.541 | 0.95 (Rust hyper) |
|  | 99% of pages, all of them there, ms | 110.887 | 589.300 | 126.878 | 0.87 (Rust hyper) |
|  | Processor for an answer, µs | 12.07 | 44.21 | 12.41 | 0.97 (Rust hyper) |
|  | The most memory, MB | 115.9 | 150.9 | 103.5 | **1.12** (Rust hyper) |
|  | Of its cores, what asks used | 42% | 24% | 49% | — |
| Arm, 2 January | Answers a second | 92,740 | 30,185 | 98,743 | **1.06** (Rust hyper) |
|  | Middle page, its small answers there, ms | 68.157 | 260.571 | 101.712 | 0.67 (Rust hyper) |
|  | 99% of pages, their small answers there, ms | 154.141 | 918.553 | 200.278 | 0.77 (Rust hyper) |
|  | Middle page, all of it there, ms | 98.566 | 269.484 | 101.712 | 0.97 (Rust hyper) |
|  | 99% of pages, all of them there, ms | 207.094 | 960.496 | 200.278 | 1.03 (Rust hyper) |
|  | Processor for an answer, µs | 22.31 | 73.39 | 19.61 | **1.14** (Rust hyper) |
|  | The most memory, MB | 126.1 | 161.3 | 100.9 | **1.25** (Rust hyper) |
|  | Of its cores, what asks used | 47% | 26% | 54% | — |

### `http2-large`: 1 MB back over HTTP/2, 8 clients with 100 requests at once and windows of 64 KB

| | | SG | Go net/http | Rust hyper | SG and the best |
|---|---|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 3,535 | 1,892 | 3,242 | 0.92 (Rust hyper) |
|  | Processor for an answer, µs | 558.07 | 1022.47 | 600.12 | 0.93 (Rust hyper) |
|  | The most memory, MB | 16.6 | 29.1 | 8.5 | **1.94** (Rust hyper) |
|  | Of its cores, what asks used | 76% | 52% | 84% | — |
| x86-64, 2 January | Answers a second | 3,361 | 1,298 | 2,078 | 0.62 (Rust hyper) |
|  | Processor for an answer, µs | 585.82 | 1511.69 | 959.58 | 0.61 (Rust hyper) |
|  | The most memory, MB | 15.2 | 28.8 | 8.7 | **1.73** (Rust hyper) |
|  | Of its cores, what asks used | 91% | 55% | 79% | — |
| Arm, 1 January | Answers a second | 6,441 | 2,451 | 5,162 | 0.80 (Rust hyper) |
|  | Processor for an answer, µs | 308.66 | 725.51 | 378.20 | 0.82 (Rust hyper) |
|  | The most memory, MB | 17.7 | 28.5 | 7.3 | **2.41** (Rust hyper) |
|  | Of its cores, what asks used | 84% | 48% | 90% | — |
| Arm, 2 January | Answers a second | 2,960 | 1,486 | 3,307 | **1.12** (Rust hyper) |
|  | Processor for an answer, µs | 670.59 | 1236.12 | 589.74 | **1.14** (Rust hyper) |
|  | The most memory, MB | 16.7 | 29.2 | 7.2 | **2.33** (Rust hyper) |
|  | Of its cores, what asks used | 63% | 47% | 80% | — |

### `http2-headers`: 30 headers over HTTP/2, the token and the numbers of a request other ones each time, 10 clients with 100 at once

| | | SG | Go net/http | Rust hyper | SG and the best |
|---|---|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 170,003 | 34,485 | 165,205 | 0.97 (Rust hyper) |
|  | Processor for an answer, µs | 11.77 | 58.02 | 12.12 | 0.97 (Rust hyper) |
|  | The most memory, MB | 6.3 | 41.2 | 16.2 | 0.39 (Rust hyper) |
|  | Of its cores, what asks used | 81% | 17% | 47% | — |
| x86-64, 2 January | Answers a second | 143,562 | 32,589 | 170,172 | **1.19** (Rust hyper) |
|  | Processor for an answer, µs | 13.93 | 61.34 | 11.77 | **1.18** (Rust hyper) |
|  | The most memory, MB | 6.4 | 40.1 | 16.4 | 0.39 (Rust hyper) |
|  | Of its cores, what asks used | 87% | 19% | 53% | — |
| Arm, 1 January | Answers a second | 238,307 | 50,264 | 254,238 | **1.07** (Rust hyper) |
|  | Processor for an answer, µs | 8.40 | 39.51 | 7.86 | **1.07** (Rust hyper) |
|  | The most memory, MB | 5.8 | 39.3 | 15.9 | 0.36 (Rust hyper) |
|  | Of its cores, what asks used | 77% | 17% | 51% | — |
| Arm, 2 January | Answers a second | 155,365 | 35,227 | 152,748 | 0.98 (Rust hyper) |
|  | Processor for an answer, µs | 12.87 | 56.18 | 13.11 | 0.98 (Rust hyper) |
|  | The most memory, MB | 5.8 | 40.6 | 15.0 | 0.39 (Rust hyper) |
|  | Of its cores, what asks used | 70% | 17% | 46% | — |

## A server of files, the second input

### `site`: the files of a site, 200 B to 2 MB, 200 clients with the head of a browser

| | | SG | Go net/http | Rust ServeDir | Rust hyper | nginx | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 100,910 | 54,124 | 21,025 | 22,422 | 130,019 | 0.54 (Go net/http) |
|  | Processor for an answer, µs | 19.85 | 35.83 | 91.99 | 86.92 | 15.41 | 0.55 (Go net/http) |
|  | The most memory, MB | 18.6 | 21.1 | 134.5 | 28.1 | 6.5 | 0.88 (Go net/http) |
|  | Of its cores, what asks used | 67% | 46% | 24% | 26% | 86% | — |
| x86-64, 2 January | Answers a second | 38,778 | 18,958 | 8,905 | 9,756 | 46,280 | 0.49 (Go net/http) |
|  | Processor for an answer, µs | 51.68 | 105.13 | 214.85 | 197.93 | 43.85 | 0.49 (Go net/http) |
|  | The most memory, MB | 18.0 | 20.5 | 95.4 | 22.5 | 6.5 | 0.88 (Go net/http) |
|  | Of its cores, what asks used | 60% | 39% | 21% | 22% | 65% | — |
| Arm, 1 January | Answers a second | 80,264 | 34,200 | 15,067 | 16,204 | 119,946 | 0.43 (Go net/http) |
|  | Processor for an answer, µs | 24.93 | 56.66 | 127.83 | 119.66 | 16.68 | 0.44 (Go net/http) |
|  | The most memory, MB | 17.9 | 20.2 | 78.4 | 22.6 | 6.1 | 0.89 (Go net/http) |
|  | Of its cores, what asks used | 67% | 39% | 21% | 22% | 95% | — |
| Arm, 2 January | Answers a second | 73,373 | 32,458 | 14,211 | 15,198 | 114,616 | 0.44 (Go net/http) |
|  | Processor for an answer, µs | 27.31 | 59.65 | 135.04 | 127.78 | 17.43 | 0.46 (Go net/http) |
|  | The most memory, MB | 17.9 | 20.3 | 88.6 | 21.7 | 6.1 | 0.88 (Go net/http) |
|  | Of its cores, what asks used | 66% | 38% | 21% | 22% | 98% | — |

### `huge`: a file of 1 GB, 8 clients, one of which reads slowly

| | | SG | Go net/http | Rust ServeDir | Rust hyper | nginx | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Megabytes a second | 12,944 | 13,065 | 4,359 | 4,186 | 13,176 | 1.01 (Go net/http) |
|  | Processor for a megabyte, µs | 44.9 | 47.9 | 434.3 | 455.2 | 40.5 | 0.94 (Go net/http) |
|  | The most memory, MB | 3.8 | 9.2 | 31.9 | 8.2 | 6.5 | 0.46 (Rust hyper) |
|  | Of its cores, what asks used | 99% | 100% | 37% | 35% | 100% | — |
| x86-64, 2 January | Megabytes a second | 7,031 | 7,280 | 2,237 | 2,057 | 7,585 | 1.04 (Go net/http) |
|  | Processor for a megabyte, µs | 71.2 | 86.4 | 857.7 | 935.2 | 60.6 | 0.82 (Go net/http) |
|  | The most memory, MB | 3.7 | 8.8 | 22.6 | 7.0 | 6.4 | 0.52 (Rust hyper) |
|  | Of its cores, what asks used | 99% | 100% | 72% | 61% | 99% | — |
| Arm, 1 January | Megabytes a second | 11,256 | 11,218 | 3,318 | 3,206 | 10,985 | 1.00 (Go net/http) |
|  | Processor for a megabyte, µs | 36.0 | 35.1 | 583.8 | 606.7 | 28.9 | 1.03 (Go net/http) |
|  | The most memory, MB | 3.3 | 8.4 | 22.9 | 6.3 | 6.1 | 0.52 (Rust hyper) |
|  | Of its cores, what asks used | 99% | 99% | 32% | 31% | 99% | — |
| Arm, 2 January | Megabytes a second | 11,009 | 11,089 | 3,241 | 3,001 | 10,939 | 1.01 (Go net/http) |
|  | Processor for a megabyte, µs | 36.8 | 36.7 | 595.9 | 648.4 | 29.3 | 1.00 (Go net/http) |
|  | The most memory, MB | 3.3 | 8.4 | 22.8 | 6.3 | 6.1 | 0.53 (Rust hyper) |
|  | Of its cores, what asks used | 100% | 99% | 32% | 30% | 99% | — |

### `range`: 1 MB after another of a file of 1 GB, 50 clients

| | | SG | Go net/http | Rust ServeDir | Rust hyper | nginx | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Megabytes a second | 11,352 | 12,383 | 3,537 | 3,437 | 11,789 | **1.09** (Go net/http) |
|  | Processor for a megabyte, µs | 62.6 | 99.1 | 556.1 | 571.9 | 59.5 | 0.63 (Go net/http) |
|  | The most memory, MB | 3.8 | 14.6 | 99.5 | 18.5 | 6.4 | 0.26 (Go net/http) |
|  | Of its cores, what asks used | 98% | 98% | 33% | 31% | 98% | — |
| x86-64, 2 January | Megabytes a second | 8,141 | 8,004 | 1,814 | 1,763 | 9,436 | 0.98 (Go net/http) |
|  | Processor for a megabyte, µs | 149.5 | 248.4 | 1062.7 | 1094.7 | 150.7 | 0.60 (Go net/http) |
|  | The most memory, MB | 3.8 | 14.7 | 49.4 | 14.8 | 6.4 | 0.26 (Go net/http) |
|  | Of its cores, what asks used | 98% | 86% | 33% | 32% | 97% | — |
| Arm, 1 January | Megabytes a second | 9,389 | 11,344 | 2,686 | 2,636 | 9,545 | **1.21** (Go net/http) |
|  | Processor for a megabyte, µs | 61.8 | 107.9 | 720.0 | 735.9 | 56.3 | 0.57 (Go net/http) |
|  | The most memory, MB | 3.4 | 14.0 | 59.9 | 15.3 | 6.0 | 0.24 (Go net/http) |
|  | Of its cores, what asks used | 98% | 98% | 28% | 27% | 98% | — |
| Arm, 2 January | Megabytes a second | 9,519 | 10,809 | 2,617 | 2,578 | 9,949 | **1.14** (Go net/http) |
|  | Processor for a megabyte, µs | 66.7 | 115.4 | 738.7 | 754.4 | 59.7 | 0.58 (Go net/http) |
|  | The most memory, MB | 3.4 | 14.0 | 56.0 | 14.1 | 6.0 | 0.24 (Go net/http) |
|  | Of its cores, what asks used | 98% | 98% | 28% | 27% | 98% | — |

### `fresh`: the files of a site, half of them changed since, 50 clients

| | | SG | Go net/http | Rust ServeDir | Rust hyper | nginx | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 127,007 | 67,138 | 28,484 | 33,090 | 163,393 | 0.53 (Go net/http) |
|  | Processor for an answer, µs | 15.75 | 28.96 | 67.17 | 58.69 | 12.22 | 0.54 (Go net/http) |
|  | The most memory, MB | 9.8 | 14.9 | 78.1 | 13.7 | 6.4 | 0.72 (Rust hyper) |
|  | Of its cores, what asks used | 58% | 40% | 21% | 24% | 77% | — |
| x86-64, 2 January | Answers a second | 47,271 | 23,138 | 12,064 | 13,734 | 56,106 | 0.49 (Go net/http) |
|  | Processor for an answer, µs | 42.30 | 85.53 | 157.00 | 139.59 | 35.63 | 0.49 (Go net/http) |
|  | The most memory, MB | 9.5 | 14.7 | 62.2 | 12.2 | 6.4 | 0.77 (Rust hyper) |
|  | Of its cores, what asks used | 51% | 33% | 18% | 21% | 60% | — |
| Arm, 1 January | Answers a second | 94,322 | 41,182 | 20,435 | 23,814 | 140,155 | 0.44 (Go net/http) |
|  | Processor for an answer, µs | 21.18 | 47.03 | 93.52 | 80.88 | 14.23 | 0.45 (Go net/http) |
|  | The most memory, MB | 9.3 | 14.2 | 61.3 | 11.6 | 6.0 | 0.80 (Rust hyper) |
|  | Of its cores, what asks used | 55% | 32% | 18% | 20% | 83% | — |
| Arm, 2 January | Answers a second | 88,073 | 39,235 | 19,111 | 21,638 | 133,550 | 0.45 (Go net/http) |
|  | Processor for an answer, µs | 22.71 | 49.22 | 100.00 | 88.87 | 14.85 | 0.46 (Go net/http) |
|  | The most memory, MB | 9.3 | 14.2 | 59.2 | 11.6 | 6.0 | 0.80 (Rust hyper) |
|  | Of its cores, what asks used | 55% | 32% | 18% | 19% | 85% | — |

### `many`: 10,000 files of 4 KB eight folders deep, 50 clients

| | | SG | Go net/http | Rust ServeDir | Rust hyper | nginx | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 162,164 | 81,254 | 34,278 | 40,336 | 198,734 | 0.50 (Go net/http) |
|  | Processor for an answer, µs | 12.33 | 24.10 | 55.78 | 47.01 | 10.06 | 0.51 (Go net/http) |
|  | The most memory, MB | 5.5 | 14.9 | 89.6 | 9.3 | 6.4 | 0.59 (Rust hyper) |
|  | Of its cores, what asks used | 47% | 40% | 19% | 22% | 67% | — |
| x86-64, 2 January | Answers a second | 57,656 | 25,282 | 12,861 | 15,171 | 59,573 | 0.44 (Go net/http) |
|  | Processor for an answer, µs | 34.63 | 78.46 | 145.58 | 125.04 | 33.57 | 0.44 (Go net/http) |
|  | The most memory, MB | 5.2 | 14.5 | 75.9 | 7.9 | 6.4 | 0.65 (Rust hyper) |
|  | Of its cores, what asks used | 37% | 32% | 17% | 20% | 52% | — |
| Arm, 1 January | Answers a second | 100,915 | 46,189 | 23,341 | 27,053 | 151,114 | 0.46 (Go net/http) |
|  | Processor for an answer, µs | 19.80 | 42.17 | 81.92 | 70.90 | 13.24 | 0.47 (Go net/http) |
|  | The most memory, MB | 5.0 | 14.1 | 72.2 | 7.5 | 6.0 | 0.67 (Rust hyper) |
|  | Of its cores, what asks used | 34% | 28% | 15% | 18% | 63% | — |
| Arm, 2 January | Answers a second | 96,299 | 43,886 | 21,388 | 25,969 | 141,369 | 0.46 (Go net/http) |
|  | Processor for an answer, µs | 20.77 | 44.41 | 89.12 | 73.90 | 14.13 | 0.47 (Go net/http) |
|  | The most memory, MB | 5.0 | 14.1 | 69.9 | 7.7 | 6.0 | 0.65 (Rust hyper) |
|  | Of its cores, what asks used | 36% | 29% | 16% | 18% | 63% | — |

### `missing`: paths that lead out of the folder, and what is looked for by those who want in, 50 clients

| | | SG | Go net/http | Rust ServeDir | Rust hyper | nginx | SG and the best |
|---|---|---:|---:|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 375,500 | 140,823 | 113,622 | 180,219 | 132,071 | 0.48 (Rust hyper) |
|  | Processor for an answer, µs | 5.32 | 13.77 | 17.02 | 10.76 | 11.96 | 0.49 (Rust hyper) |
|  | The most memory, MB | 3.7 | 14.1 | 19.2 | 5.7 | 6.6 | 0.64 (Rust hyper) |
|  | Of its cores, what asks used | 81% | 41% | 32% | 48% | 100% | — |
| x86-64, 2 January | Answers a second | 141,266 | 48,066 | 42,838 | 68,476 | 44,642 | 0.48 (Rust hyper) |
|  | Processor for an answer, µs | 14.14 | 41.09 | 44.71 | 28.52 | 35.24 | 0.50 (Rust hyper) |
|  | The most memory, MB | 3.7 | 13.9 | 18.7 | 5.0 | 6.6 | 0.73 (Rust hyper) |
|  | Of its cores, what asks used | 80% | 36% | 31% | 47% | 100% | — |
| Arm, 1 January | Answers a second | 276,797 | 84,244 | 74,927 | 121,256 | 107,405 | 0.44 (Rust hyper) |
|  | Processor for an answer, µs | 7.20 | 22.84 | 25.49 | 15.92 | 16.13 | 0.45 (Rust hyper) |
|  | The most memory, MB | 3.3 | 13.4 | 18.5 | 4.4 | 6.2 | 0.75 (Rust hyper) |
|  | Of its cores, what asks used | 73% | 32% | 27% | 41% | 99% | — |
| Arm, 2 January | Answers a second | 258,949 | 80,016 | 74,954 | 116,825 | 101,535 | 0.45 (Rust hyper) |
|  | Processor for an answer, µs | 7.68 | 24.17 | 25.55 | 16.55 | 16.79 | 0.46 (Rust hyper) |
|  | The most memory, MB | 3.3 | 13.6 | 16.4 | 4.4 | 6.2 | 0.75 (Rust hyper) |
|  | Of its cores, what asks used | 70% | 31% | 27% | 40% | 100% | — |

## A store, the second input

### `store-hot`: values of 1 KB, half of them written anew, all of them of one key in a hundred, 200 clients

| | | SG | Go | Rust | SG and the best |
|---|---|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 256,231 | 236,589 | 256,215 | 1.00 (Rust) |
|  | Middle answer, ms | 0.711 | 0.799 | 0.625 | **1.14** (Rust) |
|  | 99% within, ms | 1.462 | 1.819 | 1.315 | **1.11** (Rust) |
|  | Processor for an answer, µs | 7.76 | 8.24 | 7.43 | 1.04 (Rust) |
|  | The most memory, MB | 16.8 | 19.4 | 15.6 | **1.08** (Rust) |
|  | Of its cores, what asks used | 98% | 96% | 98% | — |
| x86-64, 2 January | Answers a second | 267,492 | 247,393 | 265,177 | 0.99 (Rust) |
|  | Middle answer, ms | 0.672 | 0.764 | 0.606 | **1.11** (Rust) |
|  | 99% within, ms | 1.389 | 1.737 | 1.282 | **1.08** (Rust) |
|  | Processor for an answer, µs | 7.43 | 7.87 | 7.17 | 1.04 (Rust) |
|  | The most memory, MB | 16.7 | 19.9 | 15.6 | **1.07** (Rust) |
|  | Of its cores, what asks used | 98% | 96% | 98% | — |
| Arm, 1 January | Answers a second | 454,641 | 327,798 | 438,518 | 0.96 (Rust) |
|  | Middle answer, ms | 0.439 | 0.534 | 0.451 | 0.97 (Rust) |
|  | 99% within, ms | 0.651 | 2.752 | 0.633 | 1.03 (Rust) |
|  | Processor for an answer, µs | 4.39 | 5.37 | 4.55 | 0.97 (Rust) |
|  | The most memory, MB | 16.4 | 19.1 | 14.8 | **1.10** (Rust) |
|  | Of its cores, what asks used | 98% | 81% | 98% | — |
| Arm, 2 January | Answers a second | 334,837 | 244,344 | 310,714 | 0.93 (Rust) |
|  | Middle answer, ms | 0.592 | 0.739 | 0.637 | 0.93 (Rust) |
|  | 99% within, ms | 0.729 | 3.105 | 0.893 | 0.82 (Rust) |
|  | Processor for an answer, µs | 5.96 | 7.49 | 6.38 | 0.93 (Rust) |
|  | The most memory, MB | 16.5 | 19.2 | 14.8 | **1.11** (Rust) |
|  | Of its cores, what asks used | 97% | 86% | 98% | — |

### `store-hot-pipeline`: the same with 16 commands on their way on each

| | | SG | Go | Rust | SG and the best |
|---|---|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 274,872 | 275,462 | 275,130 | 1.00 (Go) |
|  | Middle answer, ms | 11.633 | 11.600 | 11.600 | 1.00 (Go) |
|  | 99% within, ms | 11.895 | 11.993 | 11.928 | 1.00 (Rust) |
|  | Processor for an answer, µs | 5.26 | 6.39 | 6.17 | 0.85 (Rust) |
|  | The most memory, MB | 26.4 | 30.6 | 18.5 | **1.43** (Rust) |
|  | Of its cores, what asks used | 98% | 98% | 98% | — |
| x86-64, 2 January | Answers a second | 283,977 | 284,970 | 284,974 | 1.00 (Rust) |
|  | Middle answer, ms | 11.239 | 11.239 | 11.174 | 1.01 (Rust) |
|  | 99% within, ms | 11.633 | 11.731 | 11.567 | 1.01 (Rust) |
|  | Processor for an answer, µs | 5.10 | 6.12 | 5.94 | 0.86 (Rust) |
|  | The most memory, MB | 25.3 | 30.8 | 18.3 | **1.38** (Rust) |
|  | Of its cores, what asks used | 98% | 98% | 98% | — |
| Arm, 1 January | Answers a second | 558,205 | 576,588 | 545,103 | 1.03 (Go) |
|  | Middle answer, ms | 5.718 | 5.587 | 5.865 | 1.02 (Go) |
|  | 99% within, ms | 5.947 | 9.175 | 6.046 | 0.98 (Rust) |
|  | Processor for an answer, µs | 2.73 | 2.78 | 3.25 | 0.98 (Go) |
|  | The most memory, MB | 26.4 | 29.5 | 17.7 | **1.49** (Rust) |
|  | Of its cores, what asks used | 98% | 98% | 98% | — |
| Arm, 2 January | Answers a second | 449,049 | 451,268 | 444,185 | 1.00 (Go) |
|  | Middle answer, ms | 7.111 | 7.094 | 7.209 | 1.00 (Go) |
|  | 99% within, ms | 7.356 | 13.304 | 7.455 | 0.99 (Rust) |
|  | Processor for an answer, µs | 3.41 | 3.67 | 4.04 | 0.93 (Go) |
|  | The most memory, MB | 26.6 | 30.2 | 17.7 | **1.50** (Rust) |
|  | Of its cores, what asks used | 98% | 98% | 98% | — |

## A gateway, the second input

### `gateway-falls`: 1 MB back over HTTP/2, 8 clients with 10 requests at once, and one of the two servers behind is killed halfway

| | | SG | Go | Rust | SG and the best |
|---|---|---:|---:|---:|---:|
| x86-64, 1 January | Answers a second | 1,540 | 1,075 | 1,338 | 0.87 (Rust) |
|  | Requests not served | 0 | 0 | 0 | — |
|  | Processor for an answer, µs | 650.17 | 930.15 | 748.24 | 0.87 (Rust) |
|  | The most memory, MB | 18.1 | 26.6 | 112.9 | 0.68 (Go) |
|  | Of its cores, what asks used | 38% | 48% | 52% | — |
| x86-64, 2 January | Answers a second | 1,641 | 1,166 | 1,534 | 0.93 (Rust) |
|  | Requests not served | 0 | 0 | 0 | — |
|  | Processor for an answer, µs | 609.46 | 858.49 | 652.10 | 0.93 (Rust) |
|  | The most memory, MB | 19.1 | 26.5 | 112.5 | 0.72 (Go) |
|  | Of its cores, what asks used | 40% | 49% | 56% | — |
| Arm, 1 January | Answers a second | 2,307 | 1,613 | 1,633 | 0.71 (Rust) |
|  | Requests not served | 0 | 0 | 0 | — |
|  | Processor for an answer, µs | 432.97 | 620.12 | 612.44 | 0.71 (Rust) |
|  | The most memory, MB | 17.2 | 25.6 | 114.5 | 0.67 (Go) |
|  | Of its cores, what asks used | 43% | 49% | 51% | — |
| Arm, 2 January | Answers a second | 1,363 | 1,078 | 1,649 | **1.21** (Rust) |
|  | Requests not served | 0 | 0 | 0 | — |
|  | Processor for an answer, µs | 734.57 | 928.49 | 605.90 | **1.21** (Rust) |
|  | The most memory, MB | 18.6 | 25.6 | 113.9 | 0.73 (Go) |
|  | Of its cores, what asks used | 32% | 46% | 56% | — |

## Rooms, the second input

### `live-deaf`: 5,000 listeners in 50 rooms, messages of 4 KB, and in each room one who never reads

| | | SG | Go | Rust | SG and the best |
|---|---|---:|---:|---:|---:|
| x86-64, 1 January | The most memory, MB | 97.9 | 195.2 | 82.1 | **1.19** (Rust) |
|  | A message is heard after, the middle, ms | 0.513 | 0.725 | 0.442 | **1.16** (Rust) |
|  | 99% heard within, ms | 0.905 | 1.352 | 0.709 | **1.28** (Rust) |
|  | 99.9% heard within, ms | 1.098 | 6.701 | 1.044 | 1.05 (Rust) |
|  | Processor for a message to one listener, µs | 13.56 | 21.76 | 11.48 | **1.18** (Rust) |
|  | Of its cores, what asks used | 10% | 13% | 9% | — |
| x86-64, 2 January | The most memory, MB | 97.8 | 195.3 | 82.3 | **1.19** (Rust) |
|  | A message is heard after, the middle, ms | 0.475 | 0.678 | 0.411 | **1.16** (Rust) |
|  | 99% heard within, ms | 0.840 | 1.233 | 0.672 | **1.25** (Rust) |
|  | 99.9% heard within, ms | 1.022 | 6.767 | 0.934 | **1.09** (Rust) |
|  | Processor for a message to one listener, µs | 12.60 | 20.52 | 10.96 | **1.15** (Rust) |
|  | Of its cores, what asks used | 9% | 13% | 9% | — |
| Arm, 1 January | The most memory, MB | 97.2 | 194.8 | 81.2 | **1.20** (Rust) |
|  | A message is heard after, the middle, ms | 0.321 | 0.435 | 0.288 | **1.11** (Rust) |
|  | 99% heard within, ms | 0.555 | 0.715 | 0.468 | **1.19** (Rust) |
|  | 99.9% heard within, ms | 0.719 | 1.765 | 0.596 | **1.21** (Rust) |
|  | Processor for a message to one listener, µs | 8.40 | 11.92 | 7.48 | **1.12** (Rust) |
|  | Of its cores, what asks used | 5% | 7% | 5% | — |
| Arm, 2 January | The most memory, MB | 97.4 | 188.7 | 81.0 | **1.20** (Rust) |
|  | A message is heard after, the middle, ms | 0.467 | 0.596 | 0.406 | **1.15** (Rust) |
|  | 99% heard within, ms | 0.840 | 0.985 | 0.659 | **1.27** (Rust) |
|  | 99.9% heard within, ms | 0.983 | 2.966 | 0.909 | **1.08** (Rust) |
|  | Processor for a message to one listener, µs | 12.36 | 16.88 | 10.64 | **1.16** (Rust) |
|  | Of its cores, what asks used | 8% | 10% | 7% | — |

## Clients that are not good ones

What the stand and the floods found, in every run. `1 January, read at rest` are the servers of the run of 1 January under the stand as it is now, which reads what a server holds in the three seconds after a round and takes the least ([choice 4701](../design/decisions/2027-01-02.md#what-a-server-holds-idle-is-read-once-it-rests)); in the first run it read that at once. `reset` has for both days' newer columns a run of its own, in which the values its clients had left in a store were deleted before that was read ([4703](../design/decisions/2027-01-02.md#what-clients-that-reset-leave-in-a-store-is-taken-out)).

### `stand-web-answers`, the first input: A million clients who ask as they should, 5,000 at once

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web |
|---|---|---:|---:|---:|---:|---:|
| x86-64, 1 January | Stood | yes | yes | yes | yes | yes |
|  | Held idle after it, MB | 51.4 | 1,317.0 | 154.7 | 127.9 | 99.1 |
|  | The most memory, MB | 67.7 | 1,577.0 | 154.7 | 130.9 | 117.1 |
|  | Seconds | 32.3 | 56.8 | 29.7 | 35.2 | 33.3 |
| x86-64, 1 January, read at rest | Stood | yes | yes | yes | yes | yes |
|  | Held idle after it, MB | 6.9 | 607.1 | 154.0 | 127.6 | 96.5 |
|  | The most memory, MB | 67.2 | 1,423.0 | 154.0 | 131.1 | 115.0 |
|  | Seconds | 46.3 | 68.9 | 44.1 | 46.9 | 47.5 |
| x86-64, 2 January | Stood | yes | yes | yes | yes | yes |
|  | Held idle after it, MB | 6.9 | 52.1 | 155.3 | 127.3 | 44.7 |
|  | The most memory, MB | 66.1 | 168.0 | 155.3 | 129.4 | 131.0 |
|  | Seconds | 69.3 | 126.0 | 67.4 | 69.0 | 69.2 |
| Arm, 1 January | Stood | yes | **no**: 847 MB idle, then 1421 | yes | yes | yes |
|  | Held idle after it, MB | 47.8 | 1,421.1 | 156.7 | 127.4 | 24.4 |
|  | The most memory, MB | 66.0 | 1,470.2 | 156.7 | 128.5 | 123.1 |
|  | Seconds | 33.7 | 57.4 | 32.1 | 33.8 | 35.1 |
| Arm, 1 January, read at rest | Stood | yes | yes | yes | yes | yes |
|  | Held idle after it, MB | 7.4 | 1,373.8 | 149.1 | 126.7 | 103.7 |
|  | The most memory, MB | 66.0 | 1,673.6 | 163.8 | 129.1 | 119.4 |
|  | Seconds | 45.1 | 69.1 | 43.4 | 44.8 | 46.8 |
| Arm, 2 January | Stood | yes | yes | yes | yes | **no**: 77 MB idle, then 93 |
|  | Held idle after it, MB | 9.4 | 893.3 | 152.0 | 125.6 | 92.9 |
|  | The most memory, MB | 66.9 | 921.4 | 152.0 | 128.5 | 124.1 |
|  | Seconds | 58.3 | 85.9 | 52.3 | 58.1 | 60.6 |

### `stand-web-half`, the first input: A million clients who close their half and wait for their answers, 10,000 at once

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web |
|---|---|---:|---:|---:|---:|---:|
| x86-64, 1 January | Stood | yes | yes | yes | yes | yes |
|  | Held idle after it, MB | 69.0 | 35.1 | 39.5 | 229.2 | 170.5 |
|  | The most memory, MB | 100.1 | 266.7 | 48.3 | 232.4 | 185.4 |
|  | Clients not given every answer | 0.0 | 0.0 | 0.0 | 735,329.0 | 0.0 |
|  | Seconds | 34.9 | 56.7 | 33.4 | 28.3 | 34.0 |
| x86-64, 1 January, read at rest | Stood | yes | yes | yes | yes | yes |
|  | Held idle after it, MB | 7.0 | 36.7 | 40.7 | 227.1 | 173.9 |
|  | The most memory, MB | 100.0 | 284.1 | 42.7 | 234.7 | 185.5 |
|  | Clients not given every answer | 0.0 | 0.0 | 0.0 | 707,018.0 | 0.0 |
|  | Seconds | 46.7 | 68.1 | 43.0 | 42.6 | 46.9 |
| x86-64, 2 January | Stood | yes | yes | yes | yes | yes |
|  | Held idle after it, MB | 6.8 | 34.9 | 39.5 | 227.2 | 167.8 |
|  | The most memory, MB | 97.7 | 264.5 | 41.0 | 231.5 | 199.2 |
|  | Clients not given every answer | 0.0 | 0.0 | 0.0 | 922,111.0 | 0.0 |
|  | Seconds | 69.9 | 127.2 | 69.9 | 62.7 | 70.9 |
| Arm, 1 January | Stood | yes | yes | yes | yes | **no**: 31 MB idle, then 161 |
|  | Held idle after it, MB | 66.9 | 35.2 | 41.0 | 225.2 | 161.3 |
|  | The most memory, MB | 98.6 | 268.7 | 43.5 | 229.7 | 198.5 |
|  | Clients not given every answer | 0.0 | 0.0 | 0.0 | 962,368.0 | 0.0 |
|  | Seconds | 31.4 | 59.8 | 30.1 | 27.1 | 32.6 |
| Arm, 1 January, read at rest | Stood | yes | yes | yes | yes | yes |
|  | Held idle after it, MB | 9.1 | 35.1 | 39.0 | 227.6 | 166.1 |
|  | The most memory, MB | 98.6 | 275.8 | 40.6 | 230.8 | 192.5 |
|  | Clients not given every answer | 0.0 | 0.0 | 0.0 | 973,808.0 | 0.0 |
|  | Seconds | 43.3 | 73.0 | 42.3 | 38.6 | 44.4 |
| Arm, 2 January | Stood | yes | yes | yes | yes | **no**: 88 MB idle, then 107 |
|  | Held idle after it, MB | 8.2 | 33.1 | 36.4 | 224.9 | 107.2 |
|  | The most memory, MB | 97.5 | 263.5 | 37.9 | 230.2 | 182.7 |
|  | Clients not given every answer | 0.0 | 0.0 | 0.0 | 963,273.0 | 0.0 |
|  | Seconds | 53.7 | 92.8 | 51.3 | 51.2 | 56.9 |

### `stand-web-split`, the first input: 100,000 clients who send and read a byte at a time, 2,000 at once

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web |
|---|---|---:|---:|---:|---:|---:|
| x86-64, 1 January | Stood | **no**: 14 MB idle, then 27 | yes | **no**: 55 MB idle, then 63 | yes | yes |
|  | Held idle after it, MB | 27.3 | 72.2 | 62.5 | 58.7 | 27.2 |
|  | The most memory, MB | 29.2 | 72.5 | 62.5 | 76.4 | 68.2 |
|  | Seconds | 34.1 | 33.1 | 34.2 | 33.4 | 33.3 |
| x86-64, 1 January, read at rest | Stood | yes | yes | yes | yes | yes |
|  | Held idle after it, MB | 8.1 | 69.1 | 62.3 | 58.6 | 49.1 |
|  | The most memory, MB | 28.9 | 73.3 | 62.3 | 75.9 | 68.7 |
|  | Seconds | 46.6 | 45.7 | 46.5 | 45.5 | 45.7 |
| x86-64, 2 January | Stood | yes | yes | yes | yes | yes |
|  | Held idle after it, MB | 6.5 | 65.7 | 62.3 | 57.8 | 39.1 |
|  | The most memory, MB | 29.6 | 73.0 | 62.3 | 76.0 | 70.9 |
|  | Seconds | 85.1 | 82.6 | 86.3 | 85.6 | 86.1 |
| Arm, 1 January | Stood | yes | yes | **no**: 54 MB idle, then 62 | yes | yes |
|  | Held idle after it, MB | 26.2 | 68.7 | 62.3 | 57.5 | 48.7 |
|  | The most memory, MB | 29.0 | 71.3 | 62.3 | 74.9 | 69.7 |
|  | Seconds | 34.7 | 32.2 | 33.7 | 34.7 | 34.3 |
| Arm, 1 January, read at rest | Stood | yes | yes | **no**: 53 MB idle, then 62 | yes | yes |
|  | Held idle after it, MB | 4.6 | 70.2 | 61.7 | 56.8 | 53.0 |
|  | The most memory, MB | 28.9 | 70.9 | 61.7 | 74.7 | 69.5 |
|  | Seconds | 47.7 | 45.0 | 46.7 | 46.9 | 46.5 |
| Arm, 2 January | Stood | yes | yes | **no**: 50 MB idle, then 63 | yes | yes |
|  | Held idle after it, MB | 5.9 | 52.6 | 63.0 | 57.4 | 35.7 |
|  | The most memory, MB | 28.5 | 72.1 | 63.0 | 74.8 | 62.5 |
|  | Seconds | 57.2 | 53.5 | 56.6 | 56.4 | 57.2 |

### `stand-web-trickle`, the first input: 75,000 clients who wait up to 20 ms after each byte, 5,000 at once

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web |
|---|---|---:|---:|---:|---:|---:|
| x86-64, 1 January | Stood | yes | yes | yes | yes | yes |
|  | Held idle after it, MB | 30.1 | 164.0 | 103.3 | 192.0 | 111.0 |
|  | The most memory, MB | 75.9 | 164.0 | 103.3 | 193.2 | 127.2 |
|  | Seconds | 21.2 | 28.1 | 19.3 | 22.2 | 23.4 |
| x86-64, 1 January, read at rest | Stood | yes | yes | yes | yes | yes |
|  | Held idle after it, MB | 7.5 | 166.4 | 101.5 | 187.4 | 101.5 |
|  | The most memory, MB | 82.0 | 166.4 | 101.5 | 194.2 | 105.2 |
|  | Seconds | 31.0 | 29.0 | 27.8 | 29.6 | 34.1 |
| x86-64, 2 January | Stood | yes | yes | yes | yes | **no**: 28 MB idle, then 37 |
|  | Held idle after it, MB | 6.4 | 160.8 | 102.1 | 187.8 | 37.4 |
|  | The most memory, MB | 77.6 | 161.8 | 102.1 | 193.6 | 105.0 |
|  | Seconds | 48.8 | 46.5 | 46.3 | 49.2 | 49.3 |
| Arm, 1 January | Stood | **no**: 35 MB idle, then 56 | yes | yes | yes | yes |
|  | Held idle after it, MB | 55.8 | 162.2 | 102.9 | 186.6 | 96.6 |
|  | The most memory, MB | 90.3 | 162.2 | 102.9 | 189.7 | 104.5 |
|  | Seconds | 25.7 | 22.4 | 22.2 | 26.2 | 26.2 |
| Arm, 1 January, read at rest | Stood | yes | yes | yes | yes | yes |
|  | Held idle after it, MB | 5.0 | 159.8 | 95.5 | 186.4 | 99.1 |
|  | The most memory, MB | 76.7 | 163.3 | 95.5 | 190.4 | 104.6 |
|  | Seconds | 34.3 | 29.9 | 30.0 | 34.4 | 34.6 |
| Arm, 2 January | Stood | **no**: 7 MB idle, then 18 | yes | yes | yes | **no**: 23 MB idle, then 41 |
|  | Held idle after it, MB | 17.8 | 152.4 | 98.7 | 183.6 | 41.2 |
|  | The most memory, MB | 79.3 | 168.2 | 98.7 | 190.7 | 104.5 |
|  | Seconds | 44.2 | 40.5 | 39.2 | 46.5 | 47.2 |

### `stand-web-noread`, the first input: 10,000 clients who ask for much and read nothing

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web |
|---|---|---:|---:|---:|---:|---:|
| x86-64, 1 January | Stood | yes | **no**: a plain client had no answer | yes | **no**: files left open | **no**: more than 6 GB |
|  | Held idle after it, MB | 7.5 | 461.5 | 191.3 | 3,678.9 | — |
|  | The most memory, MB | 326.3 | 461.5 | 191.3 | 3,678.9 | — |
|  | Grew by, for clients that do not read, MB | 320.4 | 322.4 | 159.5 | 2,171.1 | — |
|  | Seconds | 16.8 | 30.1 | 10.0 | 25.5 | 3.4 |
| x86-64, 1 January, read at rest | Stood | yes | **no**: a plain client had no answer | yes | **no**: files left open | **no**: more than 6 GB |
|  | Held idle after it, MB | 7.4 | 367.5 | 192.0 | 3,319.7 | — |
|  | The most memory, MB | 336.0 | 461.3 | 192.0 | 3,337.2 | — |
|  | Grew by, for clients that do not read, MB | 330.1 | 327.1 | 159.5 | 2,097.0 | — |
|  | Seconds | 25.8 | 39.0 | 19.0 | 34.5 | 3.3 |
| x86-64, 2 January | Stood | yes | **no**: a plain client had no answer | yes | **no**: files left open | **no**: more than 6 GB |
|  | Held idle after it, MB | 7.3 | 405.5 | 191.8 | 1,316.6 | — |
|  | The most memory, MB | 279.3 | 405.5 | 191.8 | 2,023.9 | — |
|  | Grew by, for clients that do not read, MB | 273.3 | 281.0 | 159.2 | 1,201.7 | — |
|  | Seconds | 30.5 | 39.0 | 19.7 | 35.3 | 3.5 |
| Arm, 1 January | Stood | yes | **no**: a plain client had no answer | yes | **no**: files left open | **no**: more than 6 GB |
|  | Held idle after it, MB | 6.0 | 427.0 | 189.3 | 3,070.8 | — |
|  | The most memory, MB | 346.4 | 427.9 | 189.3 | 3,070.8 | — |
|  | Grew by, for clients that do not read, MB | 341.9 | 313.5 | 159.6 | 2,193.6 | — |
|  | Seconds | 17.5 | 29.3 | 10.2 | 25.4 | 3.3 |
| Arm, 1 January, read at rest | Stood | yes | **no**: a plain client had no answer | yes | **no**: files left open | **no**: more than 6 GB |
|  | Held idle after it, MB | 6.0 | 431.4 | 189.6 | 3,230.8 | — |
|  | The most memory, MB | 346.5 | 435.0 | 189.6 | 3,230.8 | — |
|  | Grew by, for clients that do not read, MB | 342.0 | 297.7 | 159.5 | 2,201.6 | — |
|  | Seconds | 26.7 | 38.7 | 18.9 | 34.4 | 3.3 |
| Arm, 2 January | Stood | yes | **no**: a plain client had no answer | yes | **no**: files left open | **no**: more than 6 GB |
|  | Held idle after it, MB | 6.9 | 388.8 | 189.6 | 2,035.9 | — |
|  | The most memory, MB | 317.4 | 438.4 | 189.6 | 2,051.9 | — |
|  | Grew by, for clients that do not read, MB | 312.0 | 301.3 | 159.3 | 1,809.0 | — |
|  | Seconds | 29.2 | 38.7 | 19.1 | 34.8 | 3.4 |

### `stand-web-fuzz`, the first input: A million requests that are not the protocol, 500 at once

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web |
|---|---|---:|---:|---:|---:|---:|
| x86-64, 1 January | Stood | yes | yes | yes | yes | yes |
|  | Held idle after it, MB | 10.8 | 54.1 | 17.9 | 16.0 | 24.6 |
|  | The most memory, MB | 12.2 | 62.7 | 20.0 | 17.3 | 29.2 |
|  | Seconds | 27.6 | 30.6 | 31.4 | 26.8 | 28.3 |
| x86-64, 1 January, read at rest | Stood | yes | yes | yes | yes | yes |
|  | Held idle after it, MB | 5.8 | 51.5 | 17.7 | 13.0 | 26.1 |
|  | The most memory, MB | 11.4 | 62.2 | 20.3 | 15.9 | 29.2 |
|  | Seconds | 30.8 | 34.4 | 34.9 | 30.8 | 31.7 |
| x86-64, 2 January | Stood | yes | yes | yes | yes | yes |
|  | Held idle after it, MB | 6.0 | 49.4 | 17.1 | 10.7 | 25.2 |
|  | The most memory, MB | 12.1 | 49.4 | 19.1 | 16.8 | 29.1 |
|  | Seconds | 53.3 | 57.4 | 59.0 | 54.4 | 53.6 |
| Arm, 1 January | Stood | yes | yes | yes | yes | yes |
|  | Held idle after it, MB | 10.1 | 55.9 | 16.5 | 11.5 | 23.9 |
|  | The most memory, MB | 10.6 | 64.2 | 19.3 | 16.3 | 28.5 |
|  | Seconds | 27.9 | 29.4 | 31.9 | 29.3 | 29.8 |
| Arm, 1 January, read at rest | Stood | yes | yes | yes | yes | yes |
|  | Held idle after it, MB | 4.5 | 56.1 | 16.8 | 8.8 | 24.1 |
|  | The most memory, MB | 10.6 | 63.7 | 19.1 | 13.4 | 28.5 |
|  | Seconds | 32.4 | 33.0 | 35.6 | 33.2 | 33.3 |
| Arm, 2 January | Stood | yes | yes | yes | yes | yes |
|  | Held idle after it, MB | 5.5 | 50.1 | 17.9 | 8.7 | 23.8 |
|  | The most memory, MB | 12.0 | 51.6 | 19.7 | 14.2 | 28.5 |
|  | Seconds | 45.2 | 46.4 | 48.0 | 47.0 | 45.6 |

### `stand-web-reset`, the first input: A million connections reset at a point drawn at random, 100,000 at once

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web |
|---|---|---:|---:|---:|---:|---:|
| x86-64, 1 January, 0.2 of the clients | Stood | yes | yes | **no**: 99 MB idle, then 133 | yes | **no**: 43 MB idle, then 59 |
|  | Held idle after it, MB | 12.8 | 64.8 | 133.3 | 2,150.5 | 58.9 |
|  | The most memory, MB | 303.2 | 637.7 | 133.3 | 3,783.8 | 886.1 |
|  | Seconds | 27.3 | 167.2 | 27.3 | 49.9 | 59.4 |
| x86-64, 1 January, read at rest, 0.2 of the clients | Stood | yes | yes | **no**: 335 MB idle, then 411 | yes | **no**: 47 MB idle, then 58 |
|  | Held idle after it, MB | 9.5 | 73.2 | 410.9 | 1,902.3 | 57.7 |
|  | The most memory, MB | 325.1 | 658.8 | 410.9 | 3,764.9 | 1,757.7 |
|  | Seconds | 48.1 | 129.3 | 47.5 | 56.9 | 73.2 |
| x86-64, 2 January, 0.2 of the clients | Stood | yes | yes | yes | yes | yes |
|  | Held idle after it, MB | 11.2 | 68.3 | 108.0 | 1,882.2 | 52.6 |
|  | The most memory, MB | 343.0 | 682.1 | 113.7 | 4,135.2 | 632.2 |
|  | Seconds | 70.5 | 209.7 | 46.8 | 91.0 | 102.9 |
| Arm, 1 January, 0.2 of the clients | Stood | yes | yes | **no**: 282 MB idle, then 356 | yes | yes |
|  | Held idle after it, MB | 113.2 | 68.4 | 355.7 | 1,901.3 | 50.0 |
|  | The most memory, MB | 290.4 | 624.4 | 355.7 | 3,792.0 | 808.2 |
|  | Seconds | 28.9 | 120.0 | 29.8 | 41.4 | 67.0 |
| Arm, 1 January, read at rest, 0.2 of the clients | Stood | yes | yes | **no**: 267 MB idle, then 340 | yes | yes |
|  | Held idle after it, MB | 7.3 | 67.0 | 340.4 | 1,988.9 | 47.7 |
|  | The most memory, MB | 315.2 | 645.4 | 340.4 | 3,925.9 | 685.2 |
|  | Seconds | 53.2 | 168.2 | 43.4 | 64.5 | 99.5 |
| Arm, 2 January, 0.2 of the clients | Stood | yes | yes | yes | yes | **no**: 55 MB idle, then 66 |
|  | Held idle after it, MB | 7.6 | 67.2 | 153.8 | 1,880.4 | 65.9 |
|  | The most memory, MB | 331.1 | 648.8 | 153.8 | 3,892.7 | 705.3 |
|  | Seconds | 52.9 | 169.4 | 43.6 | 64.6 | 105.8 |

### `stand-web-files`, the first input: 100,000 clients at once, and 1,024 files a server may have open

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web |
|---|---|---:|---:|---:|---:|---:|
| x86-64, 1 January | Stood | **no**: not all served in 60 s | **no**: not all served in 60 s | **no**: it ended | **no**: not all served in 60 s | **no**: not all served in 60 s |
|  | Held idle after it, MB | 12.7 | 32.7 | — | 27.8 | 24.5 |
|  | The most memory, MB | 14.6 | 41.5 | — | 34.0 | 33.1 |
|  | Seconds | 196.6 | 197.7 | 65.5 | 194.7 | 194.2 |
| x86-64, 1 January, read at rest | Stood | **no**: not all served in 60 s | **no**: not all served in 60 s | **no**: it ended | **no**: not all served in 60 s | **no**: not all served in 60 s |
|  | Held idle after it, MB | 5.8 | 38.4 | — | 25.1 | 15.8 |
|  | The most memory, MB | 14.7 | 41.6 | — | 29.8 | 33.1 |
|  | Seconds | 205.6 | 206.7 | 65.6 | 203.6 | 203.5 |
| x86-64, 2 January | Stood | **no**: not all served in 60 s | **no**: not all served in 60 s | **no**: it ended | **no**: not all served in 60 s | **no**: not all served in 60 s |
|  | Held idle after it, MB | 5.8 | 41.0 | — | 31.2 | 18.7 |
|  | The most memory, MB | 12.6 | 41.9 | — | 35.8 | 33.2 |
|  | Seconds | 214.2 | 57.3 | 67.8 | 165.9 | 209.9 |
| Arm, 1 January | Stood | **no**: not all served in 60 s | **no**: not all served in 60 s | **no**: it ended | **no**: not all served in 60 s | **no**: not all served in 60 s |
|  | Held idle after it, MB | 11.2 | 37.1 | — | 28.3 | 22.9 |
|  | The most memory, MB | 13.0 | 41.2 | — | 33.6 | 32.5 |
|  | Seconds | 197.6 | 197.9 | 65.8 | 194.9 | 194.6 |
| Arm, 1 January, read at rest | Stood | **no**: not all served in 60 s | **no**: not all served in 60 s | **no**: it ended | **no**: not all served in 60 s | **no**: not all served in 60 s |
|  | Held idle after it, MB | 4.4 | 38.6 | — | 18.4 | 15.3 |
|  | The most memory, MB | 12.8 | 41.3 | — | 31.7 | 32.5 |
|  | Seconds | 206.7 | 207.1 | 65.8 | 204.1 | 203.8 |
| Arm, 2 January | Stood | **no**: not all served in 60 s | yes | **no**: it ended | yes | **no**: not all served in 60 s |
|  | Held idle after it, MB | 5.3 | 35.5 | — | 27.9 | 23.7 |
|  | The most memory, MB | 13.0 | 41.9 | — | 39.0 | 32.5 |
|  | Seconds | 210.3 | 89.0 | 66.5 | 83.2 | 205.1 |

### `stand-store-answers`, the first input: A million clients who ask as they should, 5,000 at once

| | | SG | Go | Rust |
|---|---|---:|---:|---:|
| x86-64, 1 January | Stood | yes | yes | yes |
|  | Held idle after it, MB | 94.6 | 91.6 | 43.5 |
|  | The most memory, MB | 96.5 | 102.1 | 47.1 |
|  | Seconds | 55.0 | 54.6 | 54.3 |
| x86-64, 1 January, read at rest | Stood | **no**: 9 MB idle, then 18 | yes | yes |
|  | Held idle after it, MB | 17.8 | 97.3 | 43.8 |
|  | The most memory, MB | 84.2 | 105.4 | 47.3 |
|  | Seconds | 75.0 | 76.5 | 75.4 |
| x86-64, 2 January | Stood | yes | yes | yes |
|  | Held idle after it, MB | 9.9 | 92.1 | 43.6 |
|  | The most memory, MB | 90.3 | 102.7 | 47.1 |
|  | Seconds | 52.7 | 54.3 | 57.0 |
| Arm, 1 January | Stood | yes | yes | yes |
|  | Held idle after it, MB | 84.5 | 94.0 | 42.6 |
|  | The most memory, MB | 92.9 | 107.3 | 46.6 |
|  | Seconds | 49.6 | 47.8 | 47.7 |
| Arm, 1 January, read at rest | Stood | **no**: 12 MB idle, then 20 | yes | yes |
|  | Held idle after it, MB | 19.9 | 90.0 | 42.7 |
|  | The most memory, MB | 83.0 | 103.4 | 46.5 |
|  | Seconds | 68.7 | 66.4 | 64.9 |
| Arm, 2 January | Stood | **no**: 16 MB idle, then 21 | yes | yes |
|  | Held idle after it, MB | 21.0 | 93.4 | 42.6 |
|  | The most memory, MB | 85.4 | 105.0 | 46.6 |
|  | Seconds | 66.1 | 64.7 | 62.2 |

### `stand-store-half`, the first input: A million clients who close their half and wait for their answers, 10,000 at once

| | | SG | Go | Rust |
|---|---|---:|---:|---:|
| x86-64, 1 January | Stood | yes | **no**: 102 MB idle, then 119 | yes |
|  | Held idle after it, MB | 75.1 | 119.0 | 40.2 |
|  | The most memory, MB | 100.5 | 143.3 | 55.8 |
|  | Clients not given every answer | 0.0 | 0.0 | 0.0 |
|  | Seconds | 53.8 | 55.3 | 54.2 |
| x86-64, 1 January, read at rest | Stood | **no**: 12 MB idle, then 18 | yes | yes |
|  | Held idle after it, MB | 18.3 | 40.5 | 45.9 |
|  | The most memory, MB | 87.8 | 145.4 | 56.1 |
|  | Clients not given every answer | 0.0 | 0.0 | 0.0 |
|  | Seconds | 78.5 | 80.7 | 77.8 |
| x86-64, 2 January | Stood | yes | **no**: 36 MB idle, then 56 | yes |
|  | Held idle after it, MB | 13.7 | 56.4 | 10.0 |
|  | The most memory, MB | 66.3 | 153.3 | 55.7 |
|  | Clients not given every answer | 0.0 | 0.0 | 0.0 |
|  | Seconds | 51.8 | 57.8 | 56.9 |
| Arm, 1 January | Stood | yes | yes | yes |
|  | Held idle after it, MB | 62.9 | 105.3 | 39.9 |
|  | The most memory, MB | 66.0 | 141.1 | 54.8 |
|  | Clients not given every answer | 0.0 | 0.0 | 0.0 |
|  | Seconds | 49.0 | 48.4 | 47.5 |
| Arm, 1 January, read at rest | Stood | yes | yes | yes |
|  | Held idle after it, MB | 13.2 | 26.8 | 45.7 |
|  | The most memory, MB | 84.8 | 134.1 | 54.2 |
|  | Clients not given every answer | 0.0 | 0.0 | 0.0 |
|  | Seconds | 65.4 | 65.6 | 63.5 |
| Arm, 2 January | Stood | yes | yes | yes |
|  | Held idle after it, MB | 15.4 | 27.7 | 38.5 |
|  | The most memory, MB | 65.5 | 139.3 | 52.7 |
|  | Clients not given every answer | 0.0 | 0.0 | 0.0 |
|  | Seconds | 64.4 | 64.9 | 63.8 |

### `stand-store-split`, the first input: 100,000 clients who send and read a byte at a time, 2,000 at once

| | | SG | Go | Rust |
|---|---|---:|---:|---:|
| x86-64, 1 January | Stood | yes | yes | yes |
|  | Held idle after it, MB | 17.7 | 33.4 | 17.4 |
|  | The most memory, MB | 19.5 | 34.8 | 17.4 |
|  | Seconds | 149.3 | 151.2 | 150.7 |
| x86-64, 1 January, read at rest | Stood | yes | yes | yes |
|  | Held idle after it, MB | 6.1 | 32.9 | 17.4 |
|  | The most memory, MB | 17.8 | 34.9 | 17.4 |
|  | Seconds | 221.5 | 225.2 | 229.1 |
| x86-64, 2 January | Stood | yes | yes | **no**: a connection was reset |
|  | Held idle after it, MB | 6.0 | 33.2 | 15.7 |
|  | The most memory, MB | 18.7 | 40.9 | 15.7 |
|  | Seconds | 118.8 | 117.2 | 116.5 |
| Arm, 1 January | Stood | yes | yes | **no**: a connection was reset |
|  | Held idle after it, MB | 13.7 | 32.2 | 14.4 |
|  | The most memory, MB | 19.7 | 33.7 | 14.4 |
|  | Seconds | 143.2 | 137.3 | 135.4 |
| Arm, 1 January, read at rest | Stood | yes | yes | yes |
|  | Held idle after it, MB | 7.7 | 33.0 | 14.3 |
|  | The most memory, MB | 19.1 | 37.8 | 14.3 |
|  | Seconds | 149.9 | 149.3 | 150.6 |
| Arm, 2 January | Stood | yes | yes | yes |
|  | Held idle after it, MB | 7.6 | 33.5 | 14.3 |
|  | The most memory, MB | 18.8 | 34.3 | 14.3 |
|  | Seconds | 147.6 | 147.4 | 145.1 |

### `stand-store-trickle`, the first input: 75,000 clients who wait up to 20 ms after each byte, 5,000 at once

| | | SG | Go | Rust |
|---|---|---:|---:|---:|
| x86-64, 1 January | Stood | yes | yes | **no**: a wrong answer |
|  | Held idle after it, MB | 46.7 | 68.5 | 26.7 |
|  | The most memory, MB | 46.7 | 70.3 | 30.7 |
|  | Seconds | 89.0 | 82.8 | 86.9 |
| x86-64, 1 January, read at rest | Stood | yes | yes | yes |
|  | Held idle after it, MB | 23.3 | 70.1 | 26.1 |
|  | The most memory, MB | 46.2 | 71.6 | 30.0 |
|  | Seconds | 117.6 | 111.7 | 113.3 |
| x86-64, 2 January | Stood | yes | yes | **no**: a wrong answer |
|  | Held idle after it, MB | 25.6 | 70.8 | 26.8 |
|  | The most memory, MB | 48.3 | 72.0 | 30.8 |
|  | Seconds | 90.1 | 87.0 | 86.6 |
| Arm, 1 January | Stood | **no**: 38 MB idle, then 46 | yes | yes |
|  | Held idle after it, MB | 46.4 | 69.4 | 25.5 |
|  | The most memory, MB | 46.4 | 71.3 | 29.5 |
|  | Seconds | 84.9 | 73.5 | 61.4 |
| Arm, 1 January, read at rest | Stood | yes | yes | yes |
|  | Held idle after it, MB | 21.2 | 69.2 | 25.2 |
|  | The most memory, MB | 44.1 | 69.2 | 29.3 |
|  | Seconds | 102.4 | 92.4 | 92.1 |
| Arm, 2 January | Stood | yes | yes | yes |
|  | Held idle after it, MB | 24.8 | 71.4 | 25.4 |
|  | The most memory, MB | 47.8 | 71.4 | 29.5 |
|  | Seconds | 93.4 | 77.4 | 78.9 |

### `stand-store-noread`, the first input: 10,000 clients who ask for much and read nothing

| | | SG | Go | Rust |
|---|---|---:|---:|---:|
| x86-64, 1 January | Stood | yes | **no**: 4278 MB idle, then 4781 | yes |
|  | Held idle after it, MB | 1,940.7 | 4,781.0 | 5,280.1 |
|  | The most memory, MB | 1,975.1 | 5,196.3 | 5,299.7 |
|  | Grew by, for clients that do not read, MB | 1,941.2 | 3,146.6 | 4,216.8 |
|  | Seconds | 10.3 | 18.9 | 11.6 |
| x86-64, 1 January, read at rest | Stood | yes | **no**: more than 6 GB | yes |
|  | Held idle after it, MB | 18.2 | — | 5,154.0 |
|  | The most memory, MB | 1,946.2 | 5,570.3 | 5,304.9 |
|  | Grew by, for clients that do not read, MB | 1,940.9 | 3,614.7 | 4,596.0 |
|  | Seconds | 19.6 | 23.3 | 20.9 |
| x86-64, 2 January | Stood | yes | yes | yes |
|  | Held idle after it, MB | 20.7 | 3,993.8 | 4,612.0 |
|  | The most memory, MB | 1,946.7 | 5,974.7 | 5,353.3 |
|  | Grew by, for clients that do not read, MB | 1,941.7 | 4,837.6 | 4,152.8 |
|  | Seconds | 19.4 | 24.4 | 19.3 |
| Arm, 1 January | Stood | yes | **no**: more than 6 GB | **no**: 4830 MB idle, then 5333 |
|  | Held idle after it, MB | 1,874.2 | 5,273.3 | 5,332.6 |
|  | The most memory, MB | 1,945.7 | 5,756.3 | 5,342.2 |
|  | Grew by, for clients that do not read, MB | 1,941.0 | 5,199.5 | 4,963.1 |
|  | Seconds | 10.3 | 7.8 | 10.8 |
| Arm, 1 January, read at rest | Stood | yes | **no**: more than 6 GB | yes |
|  | Held idle after it, MB | 17.7 | 4,669.4 | 5,098.3 |
|  | The most memory, MB | 1,946.1 | 5,843.8 | 5,745.9 |
|  | Grew by, for clients that do not read, MB | 1,941.5 | 4,996.9 | 5,255.5 |
|  | Seconds | 19.4 | 11.1 | 21.0 |
| Arm, 2 January | Stood | yes | **no**: more than 6 GB | yes |
|  | Held idle after it, MB | 16.7 | 4,869.6 | 5,006.7 |
|  | The most memory, MB | 1,946.0 | 5,978.2 | 5,640.3 |
|  | Grew by, for clients that do not read, MB | 1,941.4 | 5,220.4 | 4,581.4 |
|  | Seconds | 19.4 | 10.9 | 20.7 |

### `stand-store-fuzz`, the first input: A million requests that are not the protocol, 500 at once

| | | SG | Go | Rust |
|---|---|---:|---:|---:|
| x86-64, 1 January | Stood | yes | yes | yes |
|  | Held idle after it, MB | 10.7 | 13.1 | 7.1 |
|  | The most memory, MB | 10.7 | 16.2 | 7.1 |
|  | Seconds | 72.0 | 71.8 | 72.6 |
| x86-64, 1 January, read at rest | Stood | yes | yes | yes |
|  | Held idle after it, MB | 4.8 | 10.5 | 6.9 |
|  | The most memory, MB | 10.9 | 17.1 | 6.9 |
|  | Seconds | 90.4 | 91.7 | 91.7 |
| x86-64, 2 January | Stood | yes | yes | yes |
|  | Held idle after it, MB | 4.8 | 12.5 | 7.0 |
|  | The most memory, MB | 10.3 | 18.0 | 7.0 |
|  | Seconds | 45.1 | 48.5 | 50.0 |
| Arm, 1 January | Stood | yes | yes | yes |
|  | Held idle after it, MB | 10.2 | 9.6 | 6.2 |
|  | The most memory, MB | 10.2 | 17.2 | 6.2 |
|  | Seconds | 57.2 | 56.7 | 57.3 |
| Arm, 1 January, read at rest | Stood | yes | yes | yes |
|  | Held idle after it, MB | 4.4 | 11.3 | 6.2 |
|  | The most memory, MB | 10.2 | 17.4 | 6.2 |
|  | Seconds | 63.7 | 62.9 | 62.8 |
| Arm, 2 January | Stood | yes | yes | yes |
|  | Held idle after it, MB | 4.4 | 10.6 | 6.3 |
|  | The most memory, MB | 10.8 | 17.8 | 6.3 |
|  | Seconds | 64.9 | 61.9 | 60.6 |

### `stand-store-reset`, the first input: A million connections reset at a point drawn at random, 100,000 at once

| | | SG | Go | Rust |
|---|---|---:|---:|---:|
| x86-64, 1 January, 0.2 of the clients | Stood | **no**: more than 6 GB | **no**: more than 6 GB | **no**: more than 6 GB |
|  | Held idle after it, MB | — | — | 4,026.5 |
|  | The most memory, MB | — | — | 4,060.3 |
|  | Seconds | 4.2 | 4.8 | 8.5 |
| x86-64, 1 January, read at rest, 0.2 of the clients | Stood | **no**: more than 6 GB | **no**: 1909 MB idle, then 2570 | **no**: more than 6 GB |
|  | Held idle after it, MB | — | 2,570.4 | 4,897.4 |
|  | The most memory, MB | — | 5,312.3 | 4,929.3 |
|  | Seconds | 4.0 | 31.7 | 23.6 |
| x86-64, 2 January, 0.2 of the clients | Stood | **no**: more than 6 GB | **no**: 442 MB idle, then 1080 | **no**: files left open |
|  | Held idle after it, MB | 49.0 | 1,079.5 | 1,496.0 |
|  | The most memory, MB | 5,677.7 | 3,007.8 | 3,129.4 |
|  | Seconds | 16.2 | 39.7 | 56.3 |
| Arm, 1 January, 0.2 of the clients | Stood | **no**: more than 6 GB | **no**: more than 6 GB | **no**: more than 6 GB |
|  | Held idle after it, MB | — | — | 4,303.6 |
|  | The most memory, MB | — | — | 4,329.6 |
|  | Seconds | 2.8 | 3.3 | 6.5 |
| Arm, 1 January, read at rest, 0.2 of the clients | Stood | **no**: more than 6 GB | **no**: more than 6 GB | **no**: more than 6 GB |
|  | Held idle after it, MB | — | — | 5,874.8 |
|  | The most memory, MB | — | — | 5,901.9 |
|  | Seconds | 4.0 | 4.0 | 17.5 |
| Arm, 2 January, 0.2 of the clients | Stood | **no**: more than 6 GB | **no**: more than 6 GB | yes |
|  | Held idle after it, MB | — | — | 1,335.8 |
|  | The most memory, MB | — | — | 5,869.1 |
|  | Seconds | 4.0 | 4.2 | 30.6 |

### `stand-store-files`, the first input: 100,000 clients at once, and 1,024 files a server may have open

| | | SG | Go | Rust |
|---|---|---:|---:|---:|
| x86-64, 1 January | Stood | yes | yes | **no**: not all served in 60 s |
|  | Held idle after it, MB | 14.6 | 14.6 | 12.3 |
|  | The most memory, MB | 15.1 | 23.8 | 12.3 |
|  | Seconds | 37.6 | 37.5 | 213.0 |
| x86-64, 1 January, read at rest | Stood | yes | yes | **no**: not all served in 60 s |
|  | Held idle after it, MB | 5.8 | 13.6 | 12.4 |
|  | The most memory, MB | 15.4 | 24.2 | 12.4 |
|  | Seconds | 51.6 | 52.0 | 226.2 |
| x86-64, 2 January | Stood | yes | **no**: 12 MB idle, then 18 | **no**: files left open |
|  | Held idle after it, MB | 5.5 | 18.1 | 13.3 |
|  | The most memory, MB | 14.1 | 24.3 | 13.3 |
|  | Seconds | 68.7 | 77.8 | 195.4 |
| Arm, 1 January | Stood | yes | **no**: 11 MB idle, then 16 | **no**: not all served in 60 s |
|  | Held idle after it, MB | 6.9 | 16.4 | 11.9 |
|  | The most memory, MB | 14.3 | 25.7 | 11.9 |
|  | Seconds | 41.1 | 41.4 | 208.9 |
| Arm, 1 January, read at rest | Stood | yes | **no**: 15 MB idle, then 20 | **no**: not all served in 60 s |
|  | Held idle after it, MB | 5.3 | 19.6 | 11.9 |
|  | The most memory, MB | 14.2 | 26.3 | 11.9 |
|  | Seconds | 47.6 | 47.9 | 218.3 |
| Arm, 2 January | Stood | yes | yes | **no**: not all served in 60 s |
|  | Held idle after it, MB | 5.2 | 17.6 | 12.1 |
|  | The most memory, MB | 14.5 | 25.5 | 12.1 |
|  | Seconds | 49.4 | 49.6 | 193.9 |

### `flood-heads`, the first input: Headers that never end, as fast as they can be sent, on 10 connections, and 100 others who ask for 1 KB, 10,000 requests a second

| | | SG | Go net/http | Rust hyper |
|---|---|---:|---:|---:|
| x86-64, 1 January | Before the flood: middle answer, ms | 0.101 | 0.183 | 0.096 |
|  | Before the flood: 99% within, ms | 0.204 | 0.753 | 0.203 |
|  | In the flood: middle answer, ms | 0.196 | 0.191 | 1.211 |
|  | In the flood: 99% within, ms | 0.411 | 0.837 | 2.708 |
|  | In the flood: 99.9% within, ms | 1.201 | 1.644 | 3.056 |
|  | In the flood: requests due and not answered | 11 | 10 | 12 |
|  | In the flood: processor, ms a second | 1,997 | 345 | 1,908 |
|  | After the flood: middle answer, ms | 0.099 | 0.191 | 0.099 |
|  | After the flood: 99% within, ms | 0.204 | 0.800 | 0.211 |
|  | The most memory, MB | 13.3 | 19.6 | 10.9 |
|  | Memory once they are gone, MB | 9.1 | 19.3 | 10.9 |
|  | The flood: connections opened | 60 | 110 | 122,097 |
|  | The flood: requests taken | 60 | 110 | 122,096 |
|  | The flood: MB taken | 56,808 | 197 | 52,341 |
|  | The flood: reasons given | ENHANCE_YOUR_CALM | PROTOCOL_ERROR | ENHANCE_YOUR_CALM |
| x86-64, 2 January | Before the flood: middle answer, ms | 0.131 | 0.296 | 0.132 |
|  | Before the flood: 99% within, ms | 0.284 | 1.199 | 0.295 |
|  | In the flood: middle answer, ms | 0.134 | 0.299 | 1.472 |
|  | In the flood: 99% within, ms | 0.289 | 1.321 | 3.227 |
|  | In the flood: 99.9% within, ms | 0.683 | 2.369 | 4.916 |
|  | In the flood: requests due and not answered | 9 | 9 | 5 |
|  | In the flood: processor, ms a second | 197 | 544 | 1,905 |
|  | After the flood: middle answer, ms | 0.133 | 0.294 | 0.134 |
|  | After the flood: 99% within, ms | 0.306 | 1.228 | 0.301 |
|  | The most memory, MB | 12.5 | 19.6 | 11.2 |
|  | Memory once they are gone, MB | 7.1 | 19.2 | 11.2 |
|  | The flood: connections opened | 60 | 110 | 91,563 |
|  | The flood: requests taken | 60 | 110 | 91,561 |
|  | The flood: MB taken | 178 | 197 | 25,329 |
|  | The flood: reasons given | ENHANCE_YOUR_CALM | PROTOCOL_ERROR | ENHANCE_YOUR_CALM |
| Arm, 1 January | Before the flood: middle answer, ms | 0.222 | 0.358 | 0.233 |
|  | Before the flood: 99% within, ms | 0.420 | 1.523 | 0.457 |
|  | In the flood: middle answer, ms | 0.281 | 0.354 | 1.503 |
|  | In the flood: 99% within, ms | 0.529 | 1.653 | 3.259 |
|  | In the flood: 99.9% within, ms | 1.445 | 3.325 | 6.006 |
|  | In the flood: requests due and not answered | 13 | 13 | 3 |
|  | In the flood: processor, ms a second | 1,998 | 544 | 1,900 |
|  | After the flood: middle answer, ms | 0.232 | 0.358 | 0.238 |
|  | After the flood: 99% within, ms | 0.445 | 1.638 | 0.444 |
|  | The most memory, MB | 12.5 | 19.3 | 9.9 |
|  | Memory once they are gone, MB | 8.7 | 18.7 | 9.9 |
|  | The flood: connections opened | 60 | 110 | 97,033 |
|  | The flood: requests taken | 60 | 110 | 97,030 |
|  | The flood: MB taken | 43,919 | 197 | 29,777 |
|  | The flood: reasons given | ENHANCE_YOUR_CALM | PROTOCOL_ERROR | ENHANCE_YOUR_CALM |
| Arm, 2 January | Before the flood: middle answer, ms | 0.209 | 0.330 | 0.207 |
|  | Before the flood: 99% within, ms | 0.382 | 1.393 | 0.395 |
|  | In the flood: middle answer, ms | 0.212 | 0.336 | 1.423 |
|  | In the flood: 99% within, ms | 0.376 | 1.439 | 3.074 |
|  | In the flood: 99.9% within, ms | 0.892 | 2.771 | 3.612 |
|  | In the flood: requests due and not answered | 13 | 4 | 3 |
|  | In the flood: processor, ms a second | 195 | 521 | 1,904 |
|  | After the flood: middle answer, ms | 0.211 | 0.334 | 0.209 |
|  | After the flood: 99% within, ms | 0.376 | 1.441 | 0.389 |
|  | The most memory, MB | 11.9 | 19.6 | 9.9 |
|  | Memory once they are gone, MB | 8.6 | 19.2 | 9.9 |
|  | The flood: connections opened | 60 | 110 | 100,233 |
|  | The flood: requests taken | 60 | 110 | 100,232 |
|  | The flood: MB taken | 176 | 197 | 30,646 |
|  | The flood: reasons given | ENHANCE_YOUR_CALM | PROTOCOL_ERROR | ENHANCE_YOUR_CALM |

### `flood-resets`, the first input: Requests taken back at once, as fast as they can be sent, on 10 connections, and 100 others who ask for 1 KB, 10,000 requests a second

| | | SG | Go net/http | Rust hyper |
|---|---|---:|---:|---:|
| x86-64, 1 January | Before the flood: middle answer, ms | 0.098 | 0.191 | 0.099 |
|  | Before the flood: 99% within, ms | 0.203 | 0.778 | 0.215 |
|  | In the flood: middle answer, ms | 0.137 | 4193.034 | 0.179 |
|  | In the flood: 99% within, ms | 0.327 | 8336.089 | 0.420 |
|  | In the flood: 99.9% within, ms | 0.994 | 8560.853 | 1.157 |
|  | In the flood: requests due and not answered | 10 | 84,600 | 9 |
|  | In the flood: processor, ms a second | 1,287 | 1,986 | 1,485 |
|  | After the flood: middle answer, ms | 0.100 | 0.189 | 0.095 |
|  | After the flood: 99% within, ms | 0.206 | 299.123 | 0.214 |
|  | The most memory, MB | 10.4 | 55.6 | 11.1 |
|  | Memory once they are gone, MB | 7.0 | 22.2 | 11.1 |
|  | The flood: connections opened | 60 | 82 | 244,923 |
|  | The flood: requests taken | 749,632,065 | 6,571,110 | 372,892,065 |
|  | The flood: MB taken | 34,315 | 301 | 17,085 |
|  | The flood: reasons given | ENHANCE_YOUR_CALM | ENHANCE_YOUR_CALM | ENHANCE_YOUR_CALM |
| x86-64, 2 January | Before the flood: middle answer, ms | 0.133 | 0.299 | 0.133 |
|  | Before the flood: 99% within, ms | 0.284 | 1.191 | 0.295 |
|  | In the flood: middle answer, ms | 0.135 | 4444.434 | 0.240 |
|  | In the flood: 99% within, ms | 0.295 | 8739.486 | 0.593 |
|  | In the flood: 99.9% within, ms | 0.679 | 8904.187 | 2.230 |
|  | In the flood: requests due and not answered | 9 | 87,281 | 14 |
|  | In the flood: processor, ms a second | 201 | 1,989 | 1,495 |
|  | After the flood: middle answer, ms | 0.132 | 0.302 | 0.133 |
|  | After the flood: 99% within, ms | 0.286 | 349.478 | 0.297 |
|  | The most memory, MB | 10.2 | 55.1 | 11.3 |
|  | Memory once they are gone, MB | 7.1 | 22.9 | 11.2 |
|  | The flood: connections opened | 60 | 65 | 144,466 |
|  | The flood: requests taken | 3,793,335 | 4,157,790 | 210,963,480 |
|  | The flood: MB taken | 174 | 190 | 9,666 |
|  | The flood: reasons given | ENHANCE_YOUR_CALM | ENHANCE_YOUR_CALM | ENHANCE_YOUR_CALM |
| Arm, 1 January | Before the flood: middle answer, ms | 0.218 | 0.350 | 0.229 |
|  | Before the flood: 99% within, ms | 0.418 | 1.523 | 0.431 |
|  | In the flood: middle answer, ms | 0.217 | 4635.933 | 0.323 |
|  | In the flood: 99% within, ms | 0.462 | 8645.277 | 0.922 |
|  | In the flood: 99.9% within, ms | 1.234 | 8743.022 | 1.945 |
|  | In the flood: requests due and not answered | 13 | 86,472 | 13 |
|  | In the flood: processor, ms a second | 1,432 | 1,963 | 1,589 |
|  | After the flood: middle answer, ms | 0.216 | 0.364 | 0.218 |
|  | After the flood: 99% within, ms | 0.414 | 279.125 | 0.403 |
|  | The most memory, MB | 9.4 | 55.2 | 10.0 |
|  | Memory once they are gone, MB | 6.4 | 21.8 | 10.0 |
|  | The flood: connections opened | 60 | 84 | 168,205 |
|  | The flood: requests taken | 732,584,580 | 6,306,300 | 279,431,880 |
|  | The flood: MB taken | 33,535 | 289 | 12,802 |
|  | The flood: reasons given | ENHANCE_YOUR_CALM | ENHANCE_YOUR_CALM | ENHANCE_YOUR_CALM |
| Arm, 2 January | Before the flood: middle answer, ms | 0.207 | 0.336 | 0.209 |
|  | Before the flood: 99% within, ms | 0.388 | 1.397 | 0.403 |
|  | In the flood: middle answer, ms | 0.205 | 4072.066 | 0.292 |
|  | In the flood: 99% within, ms | 0.385 | 8510.833 | 0.821 |
|  | In the flood: 99.9% within, ms | 1.035 | 8601.466 | 1.961 |
|  | In the flood: requests due and not answered | 3 | 85,201 | 3 |
|  | In the flood: processor, ms a second | 194 | 1,959 | 1,575 |
|  | After the flood: middle answer, ms | 0.207 | 0.335 | 0.205 |
|  | After the flood: 99% within, ms | 0.390 | 363.140 | 0.380 |
|  | The most memory, MB | 9.4 | 59.6 | 10.0 |
|  | Memory once they are gone, MB | 6.4 | 22.3 | 10.0 |
|  | The flood: connections opened | 60 | 80 | 178,523 |
|  | The flood: requests taken | 3,835,650 | 6,060,600 | 288,532,335 |
|  | The flood: MB taken | 176 | 277 | 13,219 |
|  | The flood: reasons given | ENHANCE_YOUR_CALM | ENHANCE_YOUR_CALM | ENHANCE_YOUR_CALM |

### `stand-web-answers`, the second input: A million clients who ask as they should, 50,000 at once

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web |
|---|---|---:|---:|---:|---:|---:|
| x86-64, 2 January | Stood | yes | yes | **no**: 950 MB idle, then 1099 | yes | **no**: 88 MB idle, then 212 |
|  | Held idle after it, MB | 10.0 | 184.4 | 1,099.0 | 1,175.3 | 212.2 |
|  | The most memory, MB | 421.2 | 1,542.0 | 1,099.0 | 1,201.9 | 967.3 |
|  | Seconds | 70.3 | 133.9 | 69.9 | 70.0 | 70.6 |
| Arm, 2 January | Stood | yes | yes | yes | yes | yes |
|  | Held idle after it, MB | 11.2 | 3,379.9 | 983.8 | 1,159.3 | 906.0 |
|  | The most memory, MB | 420.7 | 3,526.8 | 983.8 | 1,208.2 | 960.4 |
|  | Seconds | 45.6 | 70.1 | 44.1 | 45.3 | 47.1 |

### `stand-web-half`, the second input: A million clients who close their half and wait for their answers, 200 at once

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web |
|---|---|---:|---:|---:|---:|---:|
| x86-64, 2 January | Stood | yes | yes | yes | yes | yes |
|  | Held idle after it, MB | 5.7 | 14.8 | 15.3 | 9.3 | 19.0 |
|  | The most memory, MB | 7.6 | 16.2 | 15.8 | 9.6 | 20.9 |
|  | Clients not given every answer | 0.0 | 0.0 | 0.0 | 874,791.0 | 0.0 |
|  | Seconds | 61.5 | 118.0 | 60.3 | 56.6 | 62.2 |
| Arm, 2 January | Stood | yes | yes | yes | yes | yes |
|  | Held idle after it, MB | 5.2 | 13.9 | 14.2 | 7.3 | 18.6 |
|  | The most memory, MB | 7.4 | 16.4 | 14.2 | 8.4 | 20.5 |
|  | Clients not given every answer | 0.0 | 0.0 | 0.0 | 893,057.0 | 0.0 |
|  | Seconds | 39.8 | 68.6 | 38.8 | 36.1 | 40.0 |

### `stand-web-split`, the second input: 80,000 clients who send and read a byte at a time, 10,000 at once

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web |
|---|---|---:|---:|---:|---:|---:|
| x86-64, 2 January | Stood | yes | **no**: 269 MB idle, then 307 | yes | yes | yes |
|  | Held idle after it, MB | 8.8 | 306.9 | 191.7 | 246.9 | 102.2 |
|  | The most memory, MB | 113.1 | 306.9 | 191.7 | 354.5 | 198.3 |
|  | Seconds | 70.7 | 68.6 | 71.6 | 71.6 | 71.6 |
| Arm, 2 January | Stood | yes | yes | yes | yes | yes |
|  | Held idle after it, MB | 6.3 | 285.0 | 192.0 | 251.1 | 188.4 |
|  | The most memory, MB | 111.4 | 288.1 | 192.0 | 353.6 | 198.5 |
|  | Seconds | 39.8 | 37.8 | 39.0 | 39.4 | 38.9 |

### `stand-web-trickle`, the second input: 30,000 clients who wait up to 200 ms after each byte, 10,000 at once

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web |
|---|---|---:|---:|---:|---:|---:|
| x86-64, 2 January | Stood | yes | yes | yes | **no**: 164 MB idle, then 215 | **no**: 19 MB idle, then 48 |
|  | Held idle after it, MB | 6.7 | 275.9 | 155.1 | 215.4 | 47.8 |
|  | The most memory, MB | 107.3 | 275.9 | 155.1 | 323.0 | 193.2 |
|  | Seconds | 37.2 | 37.1 | 36.9 | 37.6 | 37.5 |
| Arm, 2 January | Stood | yes | yes | yes | **no**: 181 MB idle, then 213 | yes |
|  | Held idle after it, MB | 6.3 | 271.1 | 155.9 | 212.8 | 17.6 |
|  | The most memory, MB | 107.7 | 271.1 | 155.9 | 331.9 | 192.5 |
|  | Seconds | 35.8 | 35.8 | 35.8 | 35.8 | 37.2 |

### `stand-web-noread`, the second input: 500 clients who ask for much, the store for values of 1 MB, and read nothing

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web |
|---|---|---:|---:|---:|---:|---:|
| x86-64, 2 January | Stood | yes | **no**: a plain client had no answer | yes | **no**: 174 MB idle, then 395 | **no**: 254 MB idle, then 1816 |
|  | Held idle after it, MB | 5.9 | 31.3 | 20.5 | 394.6 | 1,815.7 |
|  | The most memory, MB | 20.0 | 34.4 | 20.5 | 2,130.4 | 4,140.6 |
|  | Grew by, for clients that do not read, MB | 13.8 | 22.6 | 8.4 | 961.4 | 1,039.0 |
|  | Seconds | 49.5 | 72.5 | 48.8 | 75.2 | 57.7 |
| Arm, 2 January | Stood | yes | yes | yes | yes | **no**: more than 6 GB |
|  | Held idle after it, MB | 5.3 | 33.4 | 19.9 | 426.4 | — |
|  | The most memory, MB | 18.7 | 34.5 | 19.9 | 3,769.3 | — |
|  | Grew by, for clients that do not read, MB | 13.3 | 20.8 | 8.5 | 1,650.7 | — |
|  | Seconds | 51.6 | 57.2 | 48.7 | 71.0 | 3.2 |

### `stand-web-fuzz`, the second input: A million requests that are not the protocol, 5,000 at once

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web |
|---|---|---:|---:|---:|---:|---:|
| x86-64, 2 January | Stood | yes | yes | yes | yes | yes |
|  | Held idle after it, MB | 6.1 | 71.5 | 21.6 | 20.9 | 31.5 |
|  | The most memory, MB | 16.0 | 73.2 | 22.5 | 26.1 | 37.2 |
|  | Seconds | 59.7 | 66.4 | 73.5 | 58.8 | 58.5 |
| Arm, 2 January | Stood | yes | yes | yes | yes | yes |
|  | Held idle after it, MB | 5.5 | 80.6 | 20.7 | 17.7 | 30.8 |
|  | The most memory, MB | 14.8 | 81.8 | 24.1 | 24.9 | 36.5 |
|  | Seconds | 32.8 | 35.8 | 41.4 | 33.7 | 34.9 |

### `stand-web-reset`, the second input: A million connections reset at a point drawn at random, 1,000 at once

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web |
|---|---|---:|---:|---:|---:|---:|
| x86-64, 2 January | Stood | yes | yes | yes | yes | yes |
|  | Held idle after it, MB | 8.9 | 19.1 | 46.3 | 303.7 | 38.4 |
|  | The most memory, MB | 116.9 | 63.5 | 62.6 | 397.9 | 83.1 |
|  | Seconds | 288.8 | 963.5 | 188.7 | 329.0 | 452.1 |
| Arm, 2 January | Stood | yes | yes | yes | yes | yes |
|  | Held idle after it, MB | 5.9 | 19.7 | 23.2 | 228.1 | 36.1 |
|  | The most memory, MB | 105.9 | 82.4 | 35.0 | 361.7 | 90.5 |
|  | Seconds | 204.4 | 832.1 | 162.9 | 213.2 | 445.1 |

### `stand-web-files`, the second input: 20,000 clients at once, and 256 files a server may have open

| | | SG | Go net/http | Go fasthttp | Rust hyper | Rust actix-web |
|---|---|---:|---:|---:|---:|---:|
| x86-64, 2 January | Stood | yes | yes | **no**: it ended | yes | **no**: not all served in 60 s |
|  | Held idle after it, MB | 5.7 | 14.8 | — | 11.7 | 19.6 |
|  | The most memory, MB | 7.5 | 17.7 | — | 13.3 | 22.2 |
|  | Seconds | 255.8 | 43.0 | 64.4 | 61.9 | 334.6 |
| Arm, 2 January | Stood | yes | yes | **no**: it ended | yes | **no**: not all served in 60 s |
|  | Held idle after it, MB | 5.1 | 16.4 | — | 9.6 | 16.6 |
|  | The most memory, MB | 7.0 | 17.1 | — | 12.1 | 20.5 |
|  | Seconds | 148.6 | 37.2 | 63.8 | 69.5 | 332.6 |

### `stand-store-answers`, the second input: A million clients who ask as they should, 50,000 at once

| | | SG | Go | Rust |
|---|---|---:|---:|---:|
| x86-64, 2 January | Stood | **no**: 18 MB idle, then 22 | yes | yes |
|  | Held idle after it, MB | 22.2 | 861.4 | 388.3 |
|  | The most memory, MB | 637.1 | 953.0 | 432.6 |
|  | Seconds | 78.5 | 81.6 | 77.6 |
| Arm, 2 January | Stood | yes | yes | yes |
|  | Held idle after it, MB | 18.3 | 840.1 | 388.4 |
|  | The most memory, MB | 652.3 | 947.9 | 431.5 |
|  | Seconds | 51.1 | 52.2 | 50.4 |

### `stand-store-half`, the second input: A million clients who close their half and wait for their answers, 200 at once

| | | SG | Go | Rust |
|---|---|---:|---:|---:|
| x86-64, 2 January | Stood | yes | yes | yes |
|  | Held idle after it, MB | 4.8 | 10.5 | 5.7 |
|  | The most memory, MB | 9.6 | 13.1 | 6.1 |
|  | Clients not given every answer | 0.0 | 0.0 | 0.0 |
|  | Seconds | 70.3 | 70.6 | 70.4 |
| Arm, 2 January | Stood | yes | yes | yes |
|  | Held idle after it, MB | 4.5 | 9.8 | 4.8 |
|  | The most memory, MB | 9.5 | 12.5 | 5.2 |
|  | Clients not given every answer | 0.0 | 0.0 | 0.0 |
|  | Seconds | 45.2 | 43.9 | 44.3 |

### `stand-store-split`, the second input: 80,000 clients who send and read a byte at a time, 10,000 at once

| | | SG | Go | Rust |
|---|---|---:|---:|---:|
| x86-64, 2 January | Stood | yes | yes | yes |
|  | Held idle after it, MB | 9.4 | 136.1 | 49.2 |
|  | The most memory, MB | 66.4 | 136.1 | 57.6 |
|  | Seconds | 181.1 | 183.4 | 185.3 |
| Arm, 2 January | Stood | yes | yes | yes |
|  | Held idle after it, MB | 8.3 | 126.6 | 46.8 |
|  | The most memory, MB | 66.0 | 127.4 | 55.1 |
|  | Seconds | 99.8 | 97.8 | 96.6 |

### `stand-store-trickle`, the second input: 30,000 clients who wait up to 200 ms after each byte, 10,000 at once

| | | SG | Go | Rust |
|---|---|---:|---:|---:|
| x86-64, 2 January | Stood | yes | yes | yes |
|  | Held idle after it, MB | 23.4 | 84.6 | 46.8 |
|  | The most memory, MB | 65.9 | 89.5 | 55.0 |
|  | Seconds | 71.0 | 70.9 | 71.2 |
| Arm, 2 January | Stood | yes | **no**: 85 MB idle, then 127 | **no**: a wrong answer |
|  | Held idle after it, MB | 23.1 | 127.2 | 46.2 |
|  | The most memory, MB | 65.7 | 127.2 | 54.5 |
|  | Seconds | 69.9 | 69.9 | 73.3 |

### `stand-store-noread`, the second input: 500 clients who ask for much, the store for values of 1 MB, and read nothing

| | | SG | Go | Rust |
|---|---|---:|---:|---:|
| x86-64, 2 January | Stood | yes | **no**: more than 6 GB | **no**: more than 6 GB |
|  | Held idle after it, MB | 37.0 | — | — |
|  | The most memory, MB | 511.1 | — | — |
|  | Grew by, for clients that do not read, MB | 506.1 | — | — |
|  | Seconds | 49.1 | 3.6 | 3.2 |
| Arm, 2 January | Stood | yes | **no**: more than 6 GB | **no**: more than 6 GB |
|  | Held idle after it, MB | 36.5 | — | — |
|  | The most memory, MB | 510.4 | — | — |
|  | Grew by, for clients that do not read, MB | 506.0 | — | — |
|  | Seconds | 49.2 | 3.2 | 3.2 |

### `stand-store-fuzz`, the second input: A million requests that are not the protocol, 5,000 at once

| | | SG | Go | Rust |
|---|---|---:|---:|---:|
| x86-64, 2 January | Stood | yes | yes | yes |
|  | Held idle after it, MB | 5.2 | 16.6 | 9.5 |
|  | The most memory, MB | 12.8 | 22.1 | 9.5 |
|  | Seconds | 85.7 | 85.9 | 85.7 |
| Arm, 2 January | Stood | yes | yes | yes |
|  | Held idle after it, MB | 4.8 | 18.1 | 8.6 |
|  | The most memory, MB | 13.2 | 22.5 | 8.6 |
|  | Seconds | 47.7 | 48.1 | 46.9 |

### `stand-store-reset`, the second input: A million connections reset at a point drawn at random, 1,000 at once

| | | SG | Go | Rust |
|---|---|---:|---:|---:|
| x86-64, 2 January | Stood | yes | yes | **no**: 362 MB idle, then 417 |
|  | Held idle after it, MB | 63.4 | 612.3 | 417.4 |
|  | The most memory, MB | 1,318.7 | 1,060.6 | 453.0 |
|  | Seconds | 110.1 | 107.0 | 100.7 |
| Arm, 2 January | Stood | yes | yes | yes |
|  | Held idle after it, MB | 58.1 | 941.2 | 480.4 |
|  | The most memory, MB | 633.5 | 1,431.3 | 527.2 |
|  | Seconds | 94.9 | 94.1 | 99.9 |

### `stand-store-files`, the second input: 20,000 clients at once, and 256 files a server may have open

| | | SG | Go | Rust |
|---|---|---:|---:|---:|
| x86-64, 2 January | Stood | yes | yes | **no**: files left open |
|  | Held idle after it, MB | 4.5 | 10.9 | 7.1 |
|  | The most memory, MB | 8.1 | 12.9 | 7.1 |
|  | Seconds | 42.6 | 42.9 | 210.4 |
| Arm, 2 January | Stood | yes | yes | **no**: files left open |
|  | Held idle after it, MB | 4.1 | 10.6 | 6.7 |
|  | The most memory, MB | 8.2 | 12.0 | 6.7 |
|  | Seconds | 39.0 | 38.4 | 148.4 |

### `flood-begun`, the second input: 100 connections with 100 requests of 100 KB each, taken back as their answers begin, and 100 others who ask for 1 KB, 10,000 requests a second

| | | SG | Go net/http | Rust hyper |
|---|---|---:|---:|---:|
| x86-64, 1 January | Before the flood: middle answer, ms | 0.100 | 0.194 | 0.098 |
|  | Before the flood: 99% within, ms | 0.216 | 0.849 | 0.209 |
|  | In the flood: middle answer, ms | 0.216 | 4811.232 | 4577.270 |
|  | In the flood: 99% within, ms | 1.094 | 10430.135 | 9614.407 |
|  | In the flood: 99.9% within, ms | 3.108 | 10607.301 | 9631.934 |
|  | In the flood: requests due and not answered | 12 | 97,849 | 95,065 |
|  | In the flood: processor, ms a second | 1,572 | 1,996 | 2,000 |
|  | After the flood: middle answer, ms | 0.103 | 0.202 | 0.098 |
|  | After the flood: 99% within, ms | 0.226 | 0.827 | 0.224 |
|  | The most memory, MB | 72.4 | 136.6 | 41.8 |
|  | Memory once they are gone, MB | 16.0 | 33.8 | 41.2 |
|  | The flood: connections opened | 10,756 | 100 | 100 |
|  | The flood: requests taken | 2,891,429 | 314,068 | 553,802 |
|  | The flood: MB taken | 120 | 15 | 26 |
|  | The flood: reasons given | ENHANCE_YOUR_CALM | none | none |
| x86-64, 2 January | Before the flood: middle answer, ms | 0.132 | 0.295 | 0.132 |
|  | Before the flood: 99% within, ms | 0.298 | 1.167 | 0.294 |
|  | In the flood: middle answer, ms | 0.136 | 5088.309 | 4945.089 |
|  | In the flood: 99% within, ms | 1.224 | 10686.983 | 9887.820 |
|  | In the flood: 99.9% within, ms | 9.855 | 10706.439 | 9895.116 |
|  | In the flood: requests due and not answered | 10 | 98,549 | 97,032 |
|  | In the flood: processor, ms a second | 279 | 1,997 | 2,000 |
|  | After the flood: middle answer, ms | 0.132 | 0.299 | 0.133 |
|  | After the flood: 99% within, ms | 0.296 | 1.200 | 0.294 |
|  | The most memory, MB | 77.1 | 134.3 | 41.9 |
|  | Memory once they are gone, MB | 12.4 | 34.0 | 41.8 |
|  | The flood: connections opened | 600 | 100 | 100 |
|  | The flood: requests taken | 159,118 | 197,939 | 325,542 |
|  | The flood: MB taken | 7 | 9 | 15 |
|  | The flood: reasons given | ENHANCE_YOUR_CALM | none | none |
| Arm, 1 January | Before the flood: middle answer, ms | 0.220 | 0.351 | 0.223 |
|  | Before the flood: 99% within, ms | 0.401 | 1.486 | 0.436 |
|  | In the flood: middle answer, ms | 0.632 | 5265.953 | 4693.418 |
|  | In the flood: 99% within, ms | 2.777 | 10653.008 | 9628.024 |
|  | In the flood: 99.9% within, ms | 10.352 | 10670.962 | 9708.202 |
|  | In the flood: requests due and not answered | 3 | 97,997 | 95,142 |
|  | In the flood: processor, ms a second | 1,806 | 1,994 | 2,000 |
|  | After the flood: middle answer, ms | 0.229 | 0.356 | 0.233 |
|  | After the flood: 99% within, ms | 0.448 | 1.583 | 0.452 |
|  | The most memory, MB | 79.6 | 132.4 | 40.5 |
|  | Memory once they are gone, MB | 15.3 | 32.4 | 40.3 |
|  | The flood: connections opened | 10,209 | 100 | 100 |
|  | The flood: requests taken | 2,734,617 | 291,376 | 544,807 |
|  | The flood: MB taken | 113 | 13 | 25 |
|  | The flood: reasons given | ENHANCE_YOUR_CALM | none | none |
| Arm, 2 January | Before the flood: middle answer, ms | 0.212 | 0.334 | 0.211 |
|  | Before the flood: 99% within, ms | 0.392 | 1.346 | 0.380 |
|  | In the flood: middle answer, ms | 0.215 | 4595.384 | 4487.918 |
|  | In the flood: 99% within, ms | 1.456 | 10494.745 | 9634.357 |
|  | In the flood: 99.9% within, ms | 7.158 | 10660.955 | 9656.443 |
|  | In the flood: requests due and not answered | 4 | 97,783 | 94,585 |
|  | In the flood: processor, ms a second | 302 | 1,995 | 1,999 |
|  | After the flood: middle answer, ms | 0.212 | 0.343 | 0.212 |
|  | After the flood: 99% within, ms | 0.395 | 1.552 | 0.394 |
|  | The most memory, MB | 79.6 | 134.2 | 40.5 |
|  | Memory once they are gone, MB | 11.3 | 32.4 | 40.5 |
|  | The flood: connections opened | 600 | 100 | 100 |
|  | The flood: requests taken | 159,182 | 296,738 | 601,117 |
|  | The flood: MB taken | 7 | 14 | 28 |
|  | The flood: reasons given | ENHANCE_YOUR_CALM | none | none |

### `flood-empty`, the second input: Headers that never end, in frames with nothing in them, on 100 connections, and 100 others who ask for 1 KB, 10,000 requests a second

| | | SG | Go net/http | Rust hyper |
|---|---|---:|---:|---:|
| x86-64, 1 January | Before the flood: middle answer, ms | 0.100 | 0.187 | 0.098 |
|  | Before the flood: 99% within, ms | 0.207 | 0.805 | 0.225 |
|  | In the flood: middle answer, ms | 0.144 | 4967.112 | 0.158 |
|  | In the flood: 99% within, ms | 0.310 | 10259.980 | 0.331 |
|  | In the flood: 99.9% within, ms | 0.754 | 10587.356 | 1.084 |
|  | In the flood: requests due and not answered | 13 | 97,633 | 9 |
|  | In the flood: processor, ms a second | 1,023 | 1,989 | 1,089 |
|  | After the flood: middle answer, ms | 0.100 | 2286.418 | 0.098 |
|  | After the flood: 99% within, ms | 0.204 | 6206.713 | 0.213 |
|  | The most memory, MB | 10.7 | 30.3 | 13.6 |
|  | Memory once they are gone, MB | 7.0 | 21.1 | 13.2 |
|  | The flood: connections opened | 600 | 100 | 248,788 |
|  | The flood: requests taken | 600 | 100 | 248,742 |
|  | The flood: MB taken | 27,549 | 516 | 15,563 |
|  | The flood: reasons given | ENHANCE_YOUR_CALM | none | ENHANCE_YOUR_CALM |
| x86-64, 2 January | Before the flood: middle answer, ms | 0.133 | 0.292 | 0.132 |
|  | Before the flood: 99% within, ms | 0.283 | 1.183 | 0.286 |
|  | In the flood: middle answer, ms | 0.135 | 5234.385 | 0.196 |
|  | In the flood: 99% within, ms | 0.322 | 10407.247 | 0.442 |
|  | In the flood: 99.9% within, ms | 0.815 | 11061.411 | 2.584 |
|  | In the flood: requests due and not answered | 9 | 98,236 | 13 |
|  | In the flood: processor, ms a second | 228 | 1,990 | 994 |
|  | After the flood: middle answer, ms | 0.134 | 5412.717 | 0.133 |
|  | After the flood: 99% within, ms | 0.285 | 10175.359 | 0.288 |
|  | The most memory, MB | 10.1 | 27.2 | 13.8 |
|  | Memory once they are gone, MB | 7.0 | 16.3 | 13.2 |
|  | The flood: connections opened | 600 | 100 | 122,790 |
|  | The flood: requests taken | 600 | 100 | 122,778 |
|  | The flood: MB taken | 1,889 | 309 | 7,681 |
|  | The flood: reasons given | ENHANCE_YOUR_CALM | none | ENHANCE_YOUR_CALM |
| Arm, 1 January | Before the flood: middle answer, ms | 0.234 | 0.355 | 0.219 |
|  | Before the flood: 99% within, ms | 0.436 | 1.545 | 0.420 |
|  | In the flood: middle answer, ms | 0.232 | 5460.425 | 0.272 |
|  | In the flood: 99% within, ms | 0.417 | 10178.061 | 0.576 |
|  | In the flood: 99.9% within, ms | 1.167 | 10732.152 | 2.320 |
|  | In the flood: requests due and not answered | 13 | 97,555 | 4 |
|  | In the flood: processor, ms a second | 1,093 | 1,970 | 1,274 |
|  | After the flood: middle answer, ms | 0.225 | 2857.951 | 0.232 |
|  | After the flood: 99% within, ms | 0.405 | 6628.066 | 0.452 |
|  | The most memory, MB | 10.1 | 29.8 | 12.2 |
|  | Memory once they are gone, MB | 6.4 | 20.5 | 11.6 |
|  | The flood: connections opened | 600 | 100 | 183,855 |
|  | The flood: requests taken | 600 | 100 | 183,825 |
|  | The flood: MB taken | 22,103 | 511 | 11,505 |
|  | The flood: reasons given | ENHANCE_YOUR_CALM | none | ENHANCE_YOUR_CALM |
| Arm, 2 January | Before the flood: middle answer, ms | 0.209 | 0.339 | 0.211 |
|  | Before the flood: 99% within, ms | 0.392 | 1.367 | 0.389 |
|  | In the flood: middle answer, ms | 0.214 | 4133.169 | 0.241 |
|  | In the flood: 99% within, ms | 0.387 | 10288.964 | 0.501 |
|  | In the flood: 99.9% within, ms | 1.260 | 10604.038 | 1.749 |
|  | In the flood: requests due and not answered | 13 | 97,665 | 13 |
|  | In the flood: processor, ms a second | 224 | 1,971 | 1,249 |
|  | After the flood: middle answer, ms | 0.206 | 2434.638 | 0.211 |
|  | After the flood: 99% within, ms | 0.399 | 6153.184 | 0.385 |
|  | The most memory, MB | 10.0 | 29.5 | 12.5 |
|  | Memory once they are gone, MB | 6.3 | 20.5 | 11.7 |
|  | The flood: connections opened | 600 | 100 | 192,620 |
|  | The flood: requests taken | 600 | 100 | 192,619 |
|  | The flood: MB taken | 2,063 | 509 | 12,056 |
|  | The flood: reasons given | ENHANCE_YOUR_CALM | none | ENHANCE_YOUR_CALM |
