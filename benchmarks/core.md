# The core against Go and Rust

Lists, maps, sets, texts, sorting and values with one owner or several: the 36 ordinary operations and two programs of
[`trials/core`](../trials/core/README.md), and nine programs of [a public benchmark](../trials/public/README.md) whose Go
and Rust are not ours; and what [a service that lives long](#a-service-that-lives-long) holds of memory. Those two pages say of each case why it is there, what it calls in each language and whom that
favours; [How it is measured](method.md) has the rules.

| Cases on [the line](method.md#the-rival-and-the-yardstick), of 47 | Time | Processor | Memory |
|---|---:|---:|---:|
| Four servers with Linux, first input: 1,000,000 items | 30 to 32 | 31 to 33 | 16 or 17 |
| Four servers with Linux, second input: 1,000 items, not run while SG was mended | 28 or 29 | 29 | 3 or 4 |
| Mac, first input | 34 | 37 | 24 |
| Mac, second input | 31 | 32 | 6 |

A case is on the line where SG is within 5% of the best build of Go or Rust, or better. On the Mac, of the 23 cases past it in memory
with the first input, 12 are less than 1.5 MB away; with the second, the 41 are 0.3 MB away in the median and 1.7 MB at
most: programs of 2 MB, of which SG's allocator takes a few hundred KB more.

The servers have [a part of this page](#on-servers-with-linux) of their own; what follows here is the Mac.

**Taken** on 22 December 2026 on an Apple M3 Max with 48 GB, macOS 27.2.1, on mains power, an editor and an idle virtual machine
open and nothing heavy at work: Apple clang version 21.0.0, Go 1.27.4, Rust 1.99.1, SG at `87d5ee9c`. One round to warm up and ten that count, the builds in an order drawn anew for each round;
the median is shown. Every build printed the same, byte for byte, before anything was timed. The ten runs of SG lay
further apart than 10% of their median in 7 cases with the first input and in 4 with the second. Windows is not measured yet.

Each cell is **seconds · seconds of the processor · MB at most**. `Rust` is the quicker of `cargo build --release` and the
same tuned, `Rust fast` the quicker of the two with `foldhash` and `mimalloc`; the programs of the public benchmark have no
`fast`. The last three columns are SG divided by the best build of Go or Rust in that measure: below 1 SG is better, in
bold it is past the line. How often a case is repeated differs between the two inputs, so their seconds are not to be compared.

## The first input

| Case | SG | Go | Rust | Rust fast | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|---:|
| `list-add` | 0.201 · 0.199 · 18.2 | 1.817 · 3.335 · 38.0 | 0.494 · 0.491 · 501.8 | 0.683 · 0.681 · 19.3 | 0.41 | 0.41 | 0.94 |
| `list-remove-last` | 0.239 · 0.237 · 18.2 | 1.951 · 3.536 · 40.8 | 0.538 · 0.534 · 501.8 | 0.580 · 0.579 · 18.2 | 0.45 | 0.44 | 1.00 |
| `list-insert` | 0.391 · 0.389 · 2.8 | 0.373 · 0.373 · 9.8 | 0.390 · 0.389 · 2.5 | 0.391 · 0.389 · 2.9 | 1.05 | 1.04 | **1.19** |
| `list-remove-at` | 0.385 · 0.383 · 2.8 | 0.374 · 0.377 · 10.4 | 0.386 · 0.384 · 2.5 | 0.386 · 0.384 · 3.0 | 1.03 | 1.02 | **1.19** |
| `list-index` | 0.373 · 0.371 · 18.2 | 0.383 · 0.384 · 30.8 | 0.373 · 0.371 · 15.6 | 0.373 · 0.371 · 18.3 | 1.00 | 1.00 | **1.16** |
| `list-loop` | 0.387 · 0.385 · 18.2 | 1.481 · 1.491 · 29.8 | 0.386 · 0.384 · 11.7 | 0.386 · 0.384 · 18.3 | 1.00 | 1.00 | **1.55** |
| `list-index-of` | 0.406 · 0.404 · 18.2 | 0.409 · 0.414 · 32.4 | 0.407 · 0.405 · 11.8 | 0.408 · 0.406 · 18.3 | 1.00 | 1.00 | **1.55** |
| `list-clone` | 0.255 · 0.253 · 18.4 | 0.491 · 0.773 · 51.8 | 0.283 · 0.282 · 19.4 | 0.277 · 0.276 · 25.9 | 0.92 | 0.92 | 0.95 |
| `list-clone-texts` | 0.856 · 0.853 · 120.6 | 0.270 · 0.511 · 143.2 | 1.433 · 1.430 · 110.7 | 0.948 · 0.945 · 109.3 | **3.17** | **1.67** | **1.10** |
| `sort-numbers` | 0.053 · 0.052 · 18.4 | 0.364 · 0.377 · 35.2 | 0.071 · 0.069 · 50.2 | 0.071 · 0.069 · 18.2 | 0.75 | 0.75 | 1.01 |
| `sort-sorted` | 0.412 · 0.410 · 18.2 | 0.834 · 0.835 · 24.3 | 0.406 · 0.404 · 11.8 | 0.406 · 0.404 · 18.3 | 1.02 | 1.02 | **1.56** |
| `sort-texts` | 0.769 · 0.766 · 87.9 | 1.870 · 2.155 · 179.7 | 0.740 · 0.738 · 241.1 | 0.689 · 0.687 · 87.2 | **1.12** | **1.12** | 1.01 |
| `sort-records` | 0.138 · 0.136 · 51.2 | 0.532 · 0.555 · 92.5 | 0.129 · 0.127 · 118.3 | 0.128 · 0.126 · 49.6 | **1.08** | **1.08** | 1.04 |
| `sort-nearly-sorted` | 0.378 · 0.376 · 51.3 | 1.659 · 1.771 · 95.4 | 0.552 · 0.546 · 576.5 | 0.531 · 0.529 · 49.6 | 0.71 | 0.71 | 1.04 |
| `map-add` | 0.356 · 0.354 · 52.9 | 1.579 · 1.644 · 77.1 | 1.751 · 1.749 · 70.5 | 0.661 · 0.658 · 70.8 | 0.54 | 0.54 | 0.75 |
| `map-find` | 0.346 · 0.344 · 42.9 | 1.322 · 1.323 · 48.4 | 1.231 · 1.229 · 70.3 | 0.472 · 0.470 · 70.9 | 0.73 | 0.73 | 0.89 |
| `map-miss` | 0.358 · 0.356 · 42.9 | 1.447 · 1.448 · 48.4 | 0.900 · 0.898 · 70.3 | 0.329 · 0.326 · 70.8 | **1.09** | **1.09** | 0.89 |
| `map-remove` | 0.352 · 0.350 · 52.9 | 1.539 · 1.573 · 75.9 | 1.345 · 1.342 · 70.4 | 0.492 · 0.490 · 70.8 | 0.72 | 0.71 | 0.75 |
| `map-loop` | 0.361 · 0.359 · 42.9 | 13.337 · 13.350 · 48.0 | 4.301 · 4.298 · 70.3 | 4.283 · 4.281 · 70.9 | 0.08 | 0.08 | 0.89 |
| `map-count` | 0.356 · 0.353 · 42.9 | 0.537 · 0.537 · 48.3 | 1.165 · 1.162 · 70.4 | 0.244 · 0.242 · 70.8 | **1.46** | **1.46** | 0.89 |
| `map-add-texts` | 0.777 · 0.775 · 144.0 | 1.379 · 2.121 · 193.8 | 1.841 · 1.839 · 252.4 | 0.801 · 0.798 · 202.0 | 0.97 | 0.97 | 0.74 |
| `map-find-texts` | 0.884 · 0.882 · 134.7 | 1.470 · 1.552 · 140.4 | 2.054 · 2.052 · 218.5 | 1.166 · 1.163 · 202.0 | 0.76 | 0.76 | 0.96 |
| `set-add` | 0.425 · 0.424 · 12.8 | 0.970 · 0.999 · 24.6 | 0.846 · 0.844 · 11.3 | 0.472 · 0.470 · 11.7 | 0.90 | 0.90 | **1.13** |
| `text-write` | 0.375 · 0.373 · 14.8 | 0.378 · 0.642 · 27.1 | 0.361 · 0.358 · 284.5 | 0.349 · 0.347 · 15.0 | **1.08** | **1.08** | 1.00 |
| `text-join` | 0.841 · 0.838 · 56.1 | 1.420 · 1.949 · 96.9 | 3.905 · 3.902 · 57.1 | 2.444 · 2.441 · 55.8 | 0.59 | 0.43 | 1.00 |
| `text-find` | 0.354 · 0.352 · 16.1 | 1.695 · 1.698 · 27.2 | 3.762 · 3.760 · 9.7 | 3.732 · 3.729 · 16.2 | 0.21 | 0.21 | **1.69** |
| `text-split` | 0.241 · 0.239 · 16.1 | 0.581 · 0.585 · 22.3 | 0.335 · 0.333 · 9.6 | 0.334 · 0.332 · 16.0 | 0.72 | 0.72 | **1.68** |
| `text-replace` | 0.428 · 0.426 · 16.2 | 0.403 · 0.410 · 39.0 | 0.436 · 0.432 · 390.5 | 0.420 · 0.418 · 22.1 | **1.06** | 1.04 | 0.74 |
| `text-upper` | 0.412 · 0.410 · 16.3 | 1.314 · 1.327 · 32.0 | 1.184 · 1.182 · 15.0 | 1.202 · 1.200 · 30.8 | 0.35 | 0.35 | **1.08** |
| `text-characters` | 0.387 · 0.386 · 16.1 | 0.356 · 0.372 · 21.8 | 0.422 · 0.421 · 9.7 | 0.424 · 0.422 · 16.2 | **1.09** | 1.04 | **1.68** |
| `text-to-number` | 0.563 · 0.559 · 51.7 | 1.879 · 1.908 · 76.3 | 0.974 · 0.971 · 57.3 | 0.959 · 0.956 · 56.0 | 0.59 | 0.59 | 0.92 |
| `text-from-number` | 0.320 · 0.318 · 2.2 | 0.468 · 0.467 · 4.5 | 0.507 · 0.505 · 2.0 | 0.506 · 0.504 · 2.4 | 0.68 | 0.68 | **1.13** |
| `text-compare` | 0.798 · 0.795 · 109.7 | 2.234 · 2.287 · 131.6 | 1.020 · 1.017 · 110.6 | 0.987 · 0.984 · 109.4 | 0.81 | 0.81 | 1.00 |
| `owner-new` | 0.121 · 0.120 · 2.4 | 0.187 · 0.219 · 11.5 | 0.408 · 0.406 · 2.0 | 0.154 · 0.152 · 2.4 | 0.79 | 0.79 | **1.18** |
| `shared-new` | 0.143 · 0.142 · 2.4 | 0.164 · 0.190 · 11.4 | 0.405 · 0.403 · 2.0 | 0.155 · 0.154 · 2.5 | 0.92 | 0.92 | **1.18** |
| `shared-share` | 0.217 · 0.216 · 2.3 | 0.124 · 0.123 · 4.6 | 0.173 · 0.172 · 1.9 | 0.174 · 0.172 · 2.5 | **1.75** | **1.76** | **1.20** |
| A log of 1 GB summed up | 1.347 · 1.345 · 79.5 | 1.928 · 1.969 · 83.5 | 1.328 · 1.326 · 104.4 | 1.146 · 1.143 · 77.0 | **1.18** | **1.18** | 1.03 |
| 6,000,000 rows of CSV into HTML | 1.239 · 1.237 · 2.5 | 1.455 · 1.480 · 11.3 | 1.443 · 1.442 · 2.5 | 1.482 · 1.480 · 3.0 | 0.86 | 0.86 | 0.99 |
| `binarytrees` | 0.462 · 0.460 · 18.4 | 0.583 · 1.501 · 40.2 | 0.867 · 0.866 · 18.0 | - | 0.79 | 0.53 | 1.02 |
| `fannkuch-redux` | 0.113 · 0.112 · 2.1 | 0.031 · 0.108 · 4.8 | 0.125 · 0.124 · 2.0 | - | **3.61** | 1.04 | **1.12** |
| `fasta` | 0.066 · 0.065 · 2.3 | 0.114 · 0.274 · 15.4 | 0.077 · 0.076 · 1.9 | - | 0.86 | 0.85 | **1.24** |
| `knucleotide` | 0.225 · 0.224 · 39.4 | 0.112 · 0.864 · 41.0 | 0.184 · 0.182 · 22.6 | - | **2.01** | **1.23** | **1.75** |
| `lru` | 0.108 · 0.107 · 2.4 | 0.222 · 0.221 · 4.5 | 0.121 · 0.119 · 2.1 | - | 0.89 | 0.90 | **1.15** |
| `mandelbrot` | 0.263 · 0.261 · 8.4 | 1.907 · 1.906 · 7.8 | 0.237 · 0.235 · 5.0 | - | **1.11** | **1.11** | **1.69** |
| `nbody` | 0.113 · 0.112 · 2.1 | 0.287 · 0.286 · 4.5 | 0.130 · 0.129 · 2.0 | - | 0.87 | 0.87 | **1.11** |
| `nsieve` | 0.195 · 0.193 · 41.2 | 0.198 · 0.197 · 73.6 | 0.203 · 0.201 · 70.3 | - | 0.98 | 0.98 | 0.59 |
| `spectral-norm` | 0.271 · 0.269 · 2.2 | 0.409 · 0.408 · 5.3 | 0.354 · 0.352 · 2.1 | - | 0.77 | 0.76 | **1.11** |

## The second input

| Case | SG | Go | Rust | Rust fast | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|---:|
| `list-add` | 0.251 · 0.250 · 2.3 | 1.024 · 1.729 · 13.3 | 0.358 · 0.357 · 2.2 | 0.268 · 0.266 · 2.5 | 0.94 | 0.94 | 1.05 |
| `list-remove-last` | 0.285 · 0.283 · 2.3 | 1.139 · 1.830 · 13.0 | 0.392 · 0.391 · 2.2 | 0.302 · 0.300 · 2.5 | 0.94 | 0.94 | 1.05 |
| `list-insert` | 0.356 · 0.354 · 2.3 | 0.430 · 0.445 · 11.3 | 0.361 · 0.359 · 2.1 | 0.357 · 0.355 · 2.5 | 1.00 | 1.00 | **1.09** |
| `list-remove-at` | 0.363 · 0.362 · 2.3 | 0.417 · 0.431 · 10.7 | 0.363 · 0.361 · 2.3 | 0.358 · 0.356 · 2.5 | 1.01 | 1.01 | **1.08** |
| `list-index` | 0.334 · 0.332 · 2.3 | 0.370 · 0.369 · 4.7 | 0.343 · 0.341 · 2.1 | 0.342 · 0.340 · 2.6 | 0.98 | 0.98 | **1.16** |
| `list-loop` | 0.364 · 0.362 · 2.3 | 1.506 · 1.505 · 4.6 | 0.360 · 0.358 · 2.1 | 0.363 · 0.361 · 2.7 | 1.01 | 1.01 | **1.17** |
| `list-index-of` | 0.387 · 0.385 · 2.3 | 0.395 · 0.394 · 4.6 | 0.391 · 0.389 · 2.0 | 0.394 · 0.392 · 2.5 | 0.99 | 0.99 | **1.17** |
| `list-clone` | 0.249 · 0.247 · 2.3 | 1.792 · 3.443 · 13.9 | 0.289 · 0.287 · 2.1 | 0.255 · 0.253 · 2.5 | 0.98 | 0.98 | **1.16** |
| `list-clone-texts` | 0.169 · 0.167 · 2.5 | 0.033 · 0.056 · 10.9 | 0.394 · 0.392 · 2.2 | 0.195 · 0.193 · 2.6 | **5.13** | **2.97** | **1.11** |
| `sort-numbers` | 0.127 · 0.126 · 2.4 | 0.466 · 0.481 · 10.9 | 0.104 · 0.102 · 2.3 | 0.100 · 0.099 · 2.7 | **1.27** | **1.27** | **1.11** |
| `sort-sorted` | 0.327 · 0.324 · 2.4 | 0.583 · 0.581 · 4.6 | 0.287 · 0.285 · 2.1 | 0.289 · 0.287 · 2.5 | **1.14** | **1.14** | **1.20** |
| `sort-texts` | 0.080 · 0.078 · 2.6 | 0.158 · 0.165 · 10.7 | 0.118 · 0.116 · 2.2 | 0.116 · 0.114 · 2.7 | 0.69 | 0.69 | **1.16** |
| `sort-records` | 0.157 · 0.155 · 2.4 | 0.650 · 0.686 · 10.9 | 0.166 · 0.164 · 2.3 | 0.165 · 0.163 · 2.7 | 0.95 | 0.95 | **1.12** |
| `sort-nearly-sorted` | 0.583 · 0.581 · 2.4 | 1.663 · 1.971 · 12.0 | 0.855 · 0.853 · 2.3 | 0.831 · 0.828 · 2.7 | 0.70 | 0.70 | **1.10** |
| `map-add` | 0.352 · 0.350 · 2.5 | 2.070 · 2.257 · 11.4 | 2.984 · 2.981 · 2.3 | 0.971 · 0.968 · 2.6 | 0.36 | 0.36 | **1.07** |
| `map-find` | 0.331 · 0.329 · 2.5 | 0.846 · 0.844 · 4.7 | 0.970 · 0.968 · 2.1 | 0.292 · 0.289 · 2.6 | **1.13** | **1.14** | **1.17** |
| `map-miss` | 0.325 · 0.323 · 2.5 | 0.886 · 0.885 · 4.7 | 0.926 · 0.923 · 2.1 | 0.305 · 0.302 · 2.6 | **1.07** | **1.07** | **1.18** |
| `map-remove` | 0.327 · 0.325 · 2.5 | 1.496 · 1.590 · 11.3 | 1.659 · 1.656 · 2.3 | 0.553 · 0.551 · 2.6 | 0.59 | 0.59 | **1.07** |
| `map-loop` | 0.352 · 0.349 · 2.5 | 12.628 · 12.633 · 4.7 | 1.156 · 1.153 · 2.2 | 1.177 · 1.174 · 2.6 | 0.30 | 0.30 | **1.17** |
| `map-count` | 0.353 · 0.349 · 2.5 | 0.713 · 0.711 · 4.7 | 1.122 · 1.119 · 2.2 | 0.275 · 0.273 · 2.7 | **1.28** | **1.28** | **1.18** |
| `map-add-texts` | 0.266 · 0.265 · 2.7 | 0.432 · 0.480 · 11.0 | 0.692 · 0.690 · 2.5 | 0.305 · 0.303 · 2.9 | 0.87 | 0.87 | **1.08** |
| `map-find-texts` | 0.357 · 0.356 · 2.7 | 0.257 · 0.255 · 4.8 | 0.340 · 0.338 · 2.4 | 0.169 · 0.167 · 2.9 | **2.12** | **2.13** | **1.14** |
| `set-add` | 0.417 · 0.414 · 2.4 | 0.856 · 0.891 · 11.4 | 0.994 · 0.992 · 2.2 | 0.496 · 0.494 · 2.6 | 0.84 | 0.84 | **1.12** |
| `text-write` | 0.388 · 0.386 · 2.3 | 0.347 · 0.437 · 11.7 | 0.386 · 0.384 · 2.2 | 0.367 · 0.366 · 2.5 | **1.12** | **1.06** | 1.05 |
| `text-join` | 0.176 · 0.174 · 2.4 | 0.412 · 0.420 · 11.1 | 1.334 · 1.332 · 2.1 | 0.826 · 0.823 · 2.6 | 0.43 | 0.41 | **1.13** |
| `text-find` | 0.181 · 0.179 · 2.4 | 1.434 · 1.433 · 4.7 | 1.219 · 1.216 · 2.0 | 1.218 · 1.215 · 2.5 | 0.15 | 0.15 | **1.20** |
| `text-split` | 0.255 · 0.253 · 2.4 | 0.623 · 0.621 · 4.7 | 0.223 · 0.221 · 2.0 | 0.228 · 0.226 · 2.5 | **1.15** | **1.15** | **1.19** |
| `text-replace` | 0.404 · 0.402 · 2.4 | 0.523 · 0.566 · 10.7 | 0.405 · 0.403 · 2.2 | 0.392 · 0.390 · 2.7 | 1.03 | 1.03 | **1.17** |
| `text-upper` | 0.398 · 0.395 · 2.4 | 1.448 · 1.476 · 10.6 | 1.250 · 1.247 · 2.0 | 1.270 · 1.267 · 2.7 | 0.32 | 0.32 | **1.18** |
| `text-characters` | 0.433 · 0.432 · 2.4 | 0.289 · 0.287 · 4.7 | 0.408 · 0.405 · 2.0 | 0.409 · 0.407 · 2.7 | **1.50** | **1.50** | **1.20** |
| `text-to-number` | 0.072 · 0.070 · 2.4 | 0.374 · 0.373 · 4.7 | 0.128 · 0.127 · 2.1 | 0.131 · 0.129 · 2.7 | 0.56 | 0.55 | **1.15** |
| `text-from-number` | 0.324 · 0.322 · 2.2 | 0.532 · 0.530 · 4.6 | 0.601 · 0.599 · 2.0 | 0.601 · 0.599 · 2.4 | 0.61 | 0.61 | **1.13** |
| `text-compare` | 0.216 · 0.214 · 2.5 | 0.357 · 0.356 · 4.8 | 0.351 · 0.350 · 2.3 | 0.353 · 0.351 · 2.8 | 0.61 | 0.61 | **1.11** |
| `owner-new` | 0.173 · 0.172 · 2.3 | 0.230 · 0.269 · 11.5 | 0.375 · 0.373 · 2.0 | 0.211 · 0.209 · 2.4 | 0.82 | 0.82 | **1.17** |
| `shared-new` | 0.157 · 0.155 · 2.3 | 0.185 · 0.216 · 11.3 | 0.402 · 0.400 · 2.0 | 0.192 · 0.191 · 2.5 | 0.85 | 0.81 | **1.17** |
| `shared-share` | 0.193 · 0.191 · 2.3 | 0.111 · 0.109 · 4.6 | 0.154 · 0.152 · 1.9 | 0.154 · 0.153 · 2.5 | **1.74** | **1.75** | **1.20** |
| A log of 1 GB with 2,000,000 long paths | 2.515 · 2.511 · 502.5 | 4.258 · 4.678 · 567.0 | 3.171 · 3.167 · 662.9 | 2.193 · 2.188 · 565.6 | **1.15** | **1.15** | 0.89 |
| 250,000 rows of long notes into HTML | 1.151 · 1.149 · 2.5 | 0.755 · 0.769 · 11.9 | 0.770 · 0.768 · 2.5 | 0.768 · 0.766 · 3.2 | **1.52** | **1.50** | 1.00 |
| `binarytrees` | 0.044 · 0.043 · 4.2 | 0.060 · 0.107 · 11.9 | 0.081 · 0.080 · 4.0 | - | 0.74 | 0.54 | **1.06** |
| `fannkuch-redux` | 1.300 · 1.298 · 2.1 | 0.320 · 1.258 · 4.8 | 1.472 · 1.470 · 1.9 | - | **4.06** | 1.03 | **1.12** |
| `fasta` | 0.009 · 0.008 · 2.3 | 0.016 · 0.032 · 14.5 | 0.010 · 0.009 · 1.9 | - | 0.90 | 0.88 | **1.24** |
| `knucleotide` | 0.027 · 0.025 · 13.6 | 0.043 · 0.186 · 26.9 | 0.024 · 0.023 · 12.0 | - | **1.10** | **1.10** | **1.14** |
| `lru` | 0.020 · 0.019 · 2.3 | 0.034 · 0.033 · 4.4 | 0.021 · 0.020 · 1.9 | - | 0.94 | 0.93 | **1.20** |
| `mandelbrot` | 0.013 · 0.012 · 2.5 | 0.083 · 0.082 · 4.8 | 0.012 · 0.011 · 2.0 | - | **1.10** | **1.10** | **1.21** |
| `nbody` | 0.013 · 0.012 · 2.1 | 0.031 · 0.030 · 4.5 | 0.015 · 0.014 · 1.9 | - | 0.89 | 0.88 | **1.11** |
| `nsieve` | 0.038 · 0.036 · 11.9 | 0.039 · 0.038 · 22.2 | 0.040 · 0.038 · 14.1 | - | 0.96 | 0.95 | 0.84 |
| `spectral-norm` | 0.070 · 0.069 · 2.2 | 0.105 · 0.103 · 4.9 | 0.091 · 0.089 · 1.9 | - | 0.77 | 0.77 | **1.11** |

### Measured again: the table of HTML

The second input showed a mistake in SG's program for the notes, not in SG: a record whose quotes hold an end of a line was
taken apart from its beginning again at each of its lines, nine on average. It now goes on where the line before ended, as the
CSV readers of Go and Rust do. Since that was changed after the numbers had been seen, the table above and the count at the
top keep the program as it was, and both inputs were measured again beside them:

| Case | SG | Go | Rust | Rust fast | Time | Processor | Memory |
|---|---:|---:|---:|---:|---:|---:|---:|
| 6,000,000 rows of CSV into HTML | 1.237 · 1.236 · 2.5 | 1.479 · 1.505 · 11.5 | 1.447 · 1.445 · 2.5 | 1.482 · 1.481 · 3.0 | 0.86 | 0.85 | 0.99 |
| 250,000 rows of long notes into HTML | 0.744 · 0.742 · 2.6 | 0.770 · 0.785 · 11.9 | 0.772 · 0.770 · 2.7 | 0.770 · 0.768 · 3.2 | 0.97 | 0.97 | 1.01 |

## On servers with Linux

The same cases on four servers GitHub runs its jobs on, of 4 processors and 16 GB each, virtual and shared with others. Each cell is SG divided by the best build of Go or Rust, in **time · time of the processor · memory**; the
best is looked for in each measure by itself. [Every number](core-numbers.md) has a page of its own.

| Cases on [the line](method.md#the-rival-and-the-yardstick), of 47, the first input / the second | Time | Processor | Memory |
|---|---:|---:|---:|
| x86-64 1, EPYC 7763 | 30 / 28 | 31 / 29 | 16 / 3 |
| x86-64 2, Xeon Platinum 8573C | 32 / 29 | 33 / 29 | 17 / 4 |
| Arm 1, Neoverse N2 | 30 / 29 | 31 / 29 | 16 / 4 |
| Arm 2, Neoverse N2 | 32 / 29 | 33 / 29 | 16 / 3 |

Beside one of the two languages alone. The mean is the geometric one of SG's time over that of the best build, over all the cases; it hides what the tables show:

| In time, the first input / the second | On the line beside Go, of 47 | Mean | On the line beside Rust, of 47 | Mean |
|---|---:|---:|---:|---:|
| x86-64 1 | 42 / 42 | 0.39 / 0.48 | 32 / 30 | 0.83 / 0.92 |
| x86-64 2 | 43 / 43 | 0.46 / 0.46 | 33 / 30 | 0.85 / 0.91 |
| Arm 1 | 42 / 43 | 0.44 / 0.47 | 31 / 30 | 0.84 / 0.86 |
| Arm 2 | 42 / 43 | 0.43 / 0.47 | 33 / 30 | 0.82 / 0.86 |

Of the 30 or 31 cases past the line in memory with the first input, 20 or 21 are less than 1.5 MB away; with the second, all but one of the 43 or 44, in the median 0.5 MB.

**Taken** on 30 December 2026, SG at `366fd025`: Ubuntu 24.04, glibc 2.39, GCC 13.3.0, Go 1.27.4, Rust 1.99.1. One round to warm up and ten that count, the builds in an order drawn anew for each round; the median is taken. Every build was held to
the same output before anything was timed. The ten runs of SG lay further apart than 10% of their median in 9, 9, 14 and 6 cases with the first input and in 17, 14, 4 and 3 with the second. Both inputs and all the cases of a column are from one machine.

### Linux, the first input

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 |
|---|---:|---:|---:|---:|
| `list-add` | 0.52 · 0.52 · **1.10** | 0.37 · 0.37 · **1.08** | 0.73 · 0.73 · **1.09** | 0.73 · 0.73 · **1.08** |
| `list-remove-last` | 0.87 · 0.87 · **1.09** | 0.57 · 0.57 · **1.08** | 0.97 · 0.97 · **1.08** | 0.97 · 0.97 · **1.08** |
| `list-insert` | 1.01 · 1.01 · **1.38** | 1.01 · 1.01 · **1.33** | 1.00 · 1.00 · **1.33** | 1.00 · 1.00 · **1.32** |
| `list-remove-at` | **1.12** · **1.09** · **1.43** | 1.01 · 1.01 · **1.34** | 1.00 · 1.00 · **1.35** | 1.00 · 1.00 · **1.33** |
| `list-index` | 0.98 · 0.98 · **1.08** | 1.01 · 1.01 · **1.07** | **1.08** · **1.08** · **1.06** | **1.06** · **1.06** · **1.06** |
| `list-loop` | **1.14** · **1.14** · **1.10** | 1.02 · 1.02 · **1.08** | 1.01 · 1.01 · **1.08** | 1.01 · 1.01 · **1.09** |
| `list-index-of` | 1.01 · 1.01 · **1.10** | 1.00 · 1.00 · **1.08** | 1.05 · 1.05 · **1.08** | 1.05 · 1.05 · **1.08** |
| `list-clone` | **1.62** · **1.62** · **1.14** | 1.00 · 1.00 · **1.13** | **1.07** · **1.07** · **1.12** | 1.05 · 1.05 · **1.12** |
| `list-clone-texts` | **1.09** · 0.95 · **1.06** | **1.14** · 0.96 · **1.06** | **1.71** · 1.02 · **1.06** | **1.66** · 1.01 · **1.06** |
| `sort-numbers` | **1.76** · **1.76** · **2.02** | **1.60** · **1.60** · **2.00** | **1.09** · **1.09** · **2.05** | **1.08** · **1.08** · **2.05** |
| `sort-sorted` | **2.01** · **2.01** · **1.32** | **1.87** · **1.87** · **1.29** | 0.99 · 0.99 · **1.30** | 0.99 · 0.99 · **1.30** |
| `sort-texts` | 0.98 · 0.98 · 0.89 | **1.16** · **1.16** · 0.88 | **1.17** · **1.17** · 0.88 | **1.16** · **1.16** · 0.88 |
| `sort-records` | **1.52** · **1.52** · **2.04** | **1.71** · **1.71** · **2.03** | **1.30** · **1.30** · **2.05** | **1.29** · **1.29** · **2.05** |
| `sort-nearly-sorted` | 0.78 · 0.77 · **2.04** | 0.99 · 0.99 · **2.03** | 0.69 · 0.68 · **2.04** | 0.64 · 0.64 · **2.04** |
| `map-add` | 0.58 · 0.58 · 0.43 | 0.62 · 0.62 · 0.43 | 0.88 · 0.88 · 0.43 | 0.83 · 0.83 · 0.43 |
| `map-find` | 0.37 · 0.37 · 0.68 | 0.97 · 0.97 · 0.68 | 0.51 · 0.51 · 0.67 | 0.42 · 0.42 · 0.66 |
| `map-miss` | **1.06** · **1.06** · 0.68 | **1.40** · **1.40** · 0.67 | **1.16** · **1.16** · 0.67 | **1.17** · **1.17** · 0.67 |
| `map-remove` | 0.80 · 0.80 · 0.43 | 0.92 · 0.92 · 0.43 | 0.94 · 0.94 · 0.43 | 0.88 · 0.88 · 0.43 |
| `map-loop` | 0.15 · 0.15 · 0.68 | 0.23 · 0.23 · 0.68 | 0.13 · 0.13 · 0.67 | 0.13 · 0.13 · 0.67 |
| `map-count` | **1.42** · **1.42** · 0.68 | **1.42** · **1.42** · 0.68 | **1.68** · **1.68** · 0.67 | **1.40** · **1.40** · 0.67 |
| `map-add-texts` | 0.43 · 0.43 · 0.72 | 0.41 · 0.41 · 0.70 | 0.53 · 0.53 · 0.70 | 0.55 · 0.55 · 0.71 |
| `map-find-texts` | 0.39 · 0.39 · 1.00 | 0.59 · 0.59 · 0.99 | 0.69 · 0.69 · 1.02 | 0.43 · 0.43 · 1.02 |
| `set-add` | 0.99 · 0.99 · 0.95 | **1.11** · **1.11** · 0.94 | **1.20** · **1.20** · 0.94 | **1.21** · **1.21** · 0.94 |
| `text-write` | 0.45 · 0.45 · **1.15** | 0.56 · 0.56 · **1.13** | 0.69 · 0.69 · **1.11** | 0.69 · 0.69 · **1.11** |
| `text-join` | 0.30 · 0.25 · 0.93 | 0.30 · 0.29 · 0.93 | 0.33 · 0.31 · 0.93 | 0.33 · 0.31 · 0.93 |
| `text-find` | 0.16 · 0.16 · **1.13** | 0.19 · 0.19 · **1.12** | 0.29 · 0.29 · **1.11** | 0.29 · 0.29 · **1.11** |
| `text-split` | 0.51 · 0.49 · **1.15** | 0.61 · 0.59 · **1.12** | 0.64 · 0.63 · **1.11** | 0.63 · 0.63 · **1.10** |
| `text-replace` | 0.76 · 0.76 · **1.16** | 0.66 · 0.63 · **1.14** | 0.84 · 0.84 · **1.14** | 0.84 · 0.84 · **1.14** |
| `text-upper` | 0.22 · 0.22 · **1.41** | 0.21 · 0.21 · **1.39** | 0.20 · 0.20 · **1.38** | 0.20 · 0.20 · **1.39** |
| `text-characters` | 0.97 · 0.97 · **1.15** | 0.98 · 0.98 · **1.12** | 0.88 · 0.85 · **1.11** | 0.89 · 0.85 · **1.11** |
| `text-to-number` | 0.99 · 0.99 · 0.74 | 0.99 · 0.99 · 0.74 | 0.79 · 0.79 · 0.73 | 0.79 · 0.79 · 0.73 |
| `text-from-number` | 0.61 · 0.61 · **1.27** | 0.54 · 0.54 · **1.20** | 0.59 · 0.59 · **1.32** | 0.59 · 0.59 · **1.33** |
| `text-compare` | 0.75 · 0.75 · 0.98 | 0.98 · 0.98 · 0.98 | **1.06** · **1.06** · 0.98 | 1.05 · 1.05 · 0.98 |
| `owner-new` | 0.66 · 0.66 · **1.31** | 0.69 · 0.69 · **1.21** | 0.87 · 0.87 · **1.29** | 0.87 · 0.87 · **1.28** |
| `shared-new` | 0.80 · 0.80 · **1.29** | 0.76 · 0.76 · **1.22** | 0.80 · 0.80 · **1.31** | 0.80 · 0.80 · **1.30** |
| `shared-share` | **2.03** · **2.02** · **1.34** | **1.75** · **1.74** · **1.27** | **1.95** · **1.95** · **1.40** | **1.95** · **1.94** · **1.41** |
| A log of 1 GB summed up | 1.01 · 1.01 · **1.26** | 1.01 · 1.01 · **1.26** | **1.22** · **1.22** · **1.26** | **1.17** · **1.17** · **1.26** |
| 6,000,000 rows of CSV into HTML | 0.77 · 0.77 · **1.12** | 0.80 · 0.80 · 1.00 | 0.90 · 0.90 · **1.14** | 0.91 · 0.91 · **1.13** |
| `binarytrees` | 0.37 · 0.37 · 0.58 | 0.44 · 0.44 · 0.58 | 0.38 · 0.38 · 0.58 | 0.38 · 0.38 · 0.58 |
| `fannkuch-redux` | **11.04** · **3.75** · **1.28** | **8.80** · **3.46** · **1.20** | **5.74** · **3.02** · **1.23** | **5.74** · **3.03** · **1.24** |
| `fasta` | **4.68** · **4.69** · **1.22** | **4.32** · **4.33** · **1.13** | **2.75** · **2.75** · **1.46** | **2.75** · **2.75** · **1.40** |
| `knucleotide` | **1.39** · **1.39** · 0.97 | **1.34** · **1.34** · 0.97 | **1.54** · **1.50** · 0.97 | **1.56** · **1.56** · 0.97 |
| `lru` | **1.09** · **1.09** · **1.24** | 0.99 · 0.99 · **1.21** | 0.98 · 0.98 · **1.22** | 0.99 · 0.99 · **1.14** |
| `mandelbrot` | **1.64** · **1.64** · **1.97** | **1.55** · **1.55** · **1.89** | **2.03** · **2.03** · **1.98** | **2.03** · **2.03** · **1.94** |
| `nbody` | **1.30** · **1.30** · **1.59** | **1.17** · **1.17** · **1.45** | **1.10** · **1.10** · **1.63** | **1.10** · **1.10** · **1.63** |
| `nsieve` | 0.89 · 0.88 · 1.04 | 0.90 · 0.90 · 1.04 | 0.83 · 0.82 · 1.04 | 0.78 · 0.78 · 1.04 |
| `spectral-norm` | **1.58** · **1.58** · **1.63** | **1.52** · **1.52** · **1.51** | 1.00 · 1.00 · **1.59** | 1.00 · 1.00 · **1.65** |

### Linux, the second input

| Case | x86-64 1 | x86-64 2 | Arm 1 | Arm 2 |
|---|---:|---:|---:|---:|
| `list-add` | 0.86 · 0.86 · **1.34** | 0.80 · 0.80 · **1.21** | 0.93 · 0.93 · **1.31** | 0.94 · 0.94 · **1.30** |
| `list-remove-last` | **1.21** · **1.21** · **1.33** | **1.10** · **1.10** · **1.21** | **1.11** · **1.11** · **1.39** | **1.11** · **1.11** · **1.40** |
| `list-insert` | 1.00 · 1.00 · **1.26** | 1.03 · 1.03 · **1.25** | 1.03 · 1.03 · **1.38** | 1.03 · 1.03 · **1.41** |
| `list-remove-at` | **1.10** · 1.01 · **1.34** | 0.99 · 0.99 · **1.24** | 1.01 · 1.01 · **1.40** | 1.01 · 1.01 · **1.40** |
| `list-index` | 1.04 · 1.04 · **1.29** | 0.85 · 0.85 · **1.22** | 0.82 · 0.82 · **1.39** | 0.82 · 0.82 · **1.40** |
| `list-loop` | 0.95 · 0.95 · **1.31** | 0.95 · 0.95 · **1.24** | 1.00 · 1.00 · **1.40** | 1.00 · 1.00 · **1.39** |
| `list-index-of` | 1.00 · 1.00 · **1.33** | 1.03 · 1.03 · **1.21** | 1.02 · 1.02 · **1.39** | 1.02 · 1.02 · **1.40** |
| `list-clone` | **2.95** · **2.95** · **1.27** | **5.56** · **5.56** · **1.22** | **1.39** · **1.39** · **1.30** | **1.40** · **1.40** · **1.27** |
| `list-clone-texts` | **3.97** · **2.22** · **1.26** | **2.89** · **1.76** · **1.19** | **2.87** · **1.90** · **1.35** | **3.12** · **2.04** · **1.34** |
| `sort-numbers` | **2.78** · **2.78** · **1.29** | **1.58** · **1.58** · **1.19** | **1.58** · **1.58** · **1.41** | **1.58** · **1.58** · **1.40** |
| `sort-sorted` | **2.08** · **2.08** · **1.28** | **2.00** · **2.00** · **1.22** | **1.37** · **1.37** · **1.30** | **1.37** · **1.37** · **1.39** |
| `sort-texts` | 0.67 · 0.67 · **1.30** | 0.76 · 0.76 · **1.20** | 0.84 · 0.84 · **1.37** | 0.84 · 0.84 · **1.32** |
| `sort-records` | **1.37** · **1.37** · **1.28** | **1.45** · **1.46** · **1.22** | **1.24** · **1.24** · **1.29** | **1.24** · **1.24** · **1.30** |
| `sort-nearly-sorted` | 0.54 · 0.54 · **1.32** | 0.58 · 0.58 · **1.25** | 0.54 · 0.54 · **1.29** | 0.54 · 0.54 · **1.29** |
| `map-add` | 0.44 · 0.44 · **1.32** | 0.43 · 0.43 · **1.24** | 0.43 · 0.43 · **1.28** | 0.43 · 0.43 · **1.28** |
| `map-find` | **1.29** · **1.29** · **1.28** | **1.15** · **1.15** · **1.24** | **1.14** · **1.14** · **1.29** | **1.14** · **1.14** · **1.30** |
| `map-miss` | **1.08** · **1.08** · **1.29** | 1.03 · 1.03 · **1.21** | 1.02 · 1.02 · **1.22** | 0.99 · 0.99 · **1.28** |
| `map-remove` | 0.93 · 0.93 · **1.28** | 0.85 · 0.85 · **1.25** | 0.91 · 0.91 · **1.25** | 0.91 · 0.91 · **1.30** |
| `map-loop` | 0.22 · 0.22 · **1.33** | 0.21 · 0.21 · **1.23** | 0.27 · 0.27 · **1.30** | 0.27 · 0.27 · **1.30** |
| `map-count` | **1.29** · **1.29** · **1.34** | **1.27** · **1.27** · **1.22** | **1.16** · **1.16** · **1.29** | **1.19** · **1.19** · **1.30** |
| `map-add-texts` | 0.59 · 0.59 · **1.30** | 0.54 · 0.54 · **1.19** | 0.53 · 0.53 · **1.34** | 0.53 · 0.53 · **1.35** |
| `map-find-texts` | 1.05 · 1.05 · **1.27** | **1.09** · **1.09** · **1.27** | **1.06** · **1.06** · **1.34** | **1.06** · **1.06** · **1.32** |
| `set-add` | 0.89 · 0.89 · **1.25** | 0.97 · 0.97 · **1.24** | 0.82 · 0.82 · **1.29** | 0.82 · 0.82 · **1.29** |
| `text-write` | 0.52 · 0.52 · **1.29** | 0.60 · 0.60 · **1.22** | 0.78 · 0.78 · **1.39** | 0.78 · 0.78 · **1.40** |
| `text-join` | 0.28 · 0.27 · **1.23** | 0.25 · 0.24 · **1.12** | 0.36 · 0.34 · **1.27** | 0.36 · 0.35 · **1.31** |
| `text-find` | 0.17 · 0.17 · **1.33** | 0.16 · 0.16 · **1.23** | 0.27 · 0.27 · **1.38** | 0.27 · 0.27 · **1.30** |
| `text-split` | 0.76 · 0.76 · **1.32** | 1.04 · 1.04 · **1.24** | 1.03 · 1.03 · **1.39** | 1.02 · 1.02 · **1.32** |
| `text-replace` | 0.89 · 0.89 · **1.28** | 0.85 · 0.85 · **1.22** | **1.31** · **1.31** · **1.30** | **1.30** · **1.30** · **1.28** |
| `text-upper` | 0.13 · 0.13 · **1.35** | 0.10 · 0.10 · **1.23** | 0.11 · 0.11 · **1.30** | 0.11 · 0.11 · **1.30** |
| `text-characters` | 0.91 · 0.91 · **1.33** | 1.01 · 1.01 · **1.22** | 0.99 · 0.98 · **1.28** | 0.99 · 0.98 · **1.40** |
| `text-to-number` | 0.97 · 0.97 · **1.26** | 0.90 · 0.90 · **1.22** | 0.70 · 0.70 · **1.30** | 0.70 · 0.70 · **1.22** |
| `text-from-number` | 0.83 · 0.83 · **1.29** | 0.86 · 0.86 · **1.20** | 0.66 · 0.66 · **1.27** | 0.66 · 0.66 · **1.23** |
| `text-compare` | 0.79 · 0.79 · **1.28** | 0.87 · 0.87 · **1.22** | 0.91 · 0.91 · **1.36** | 0.91 · 0.91 · **1.37** |
| `owner-new` | 0.65 · 0.65 · **1.28** | 0.74 · 0.74 · **1.22** | 0.85 · 0.85 · **1.29** | 0.80 · 0.79 · **1.26** |
| `shared-new` | 0.78 · 0.78 · **1.34** | 0.81 · 0.81 · **1.21** | 0.83 · 0.83 · **1.30** | 0.81 · 0.81 · **1.30** |
| `shared-share` | **2.25** · **2.24** · **1.31** | **1.95** · **1.94** · **1.27** | **1.89** · **1.88** · **1.41** | **1.89** · **1.88** · **1.30** |
| A log of 1 GB with 2,000,000 long paths | 0.97 · 0.97 · 0.91 | 1.05 · 1.05 · 0.90 | **1.13** · **1.13** · 0.90 | **1.13** · **1.13** · 0.91 |
| 250,000 rows of long notes into HTML | **1.06** · **1.06** · **1.09** | **1.13** · **1.13** · 0.99 | **1.09** · **1.09** · 1.04 | **1.10** · **1.10** · **1.07** |
| `binarytrees` | 0.40 · 0.40 · 0.76 | 0.48 · 0.48 · 0.75 | 0.38 · 0.38 · 0.75 | 0.38 · 0.38 · 0.75 |
| `fannkuch-redux` | **14.18** · **3.88** · **1.27** | **10.50** · **3.63** · **1.20** | **12.38** · **3.22** · **1.23** | **12.38** · **3.22** · **1.24** |
| `fasta` | **4.68** · **4.69** · **1.22** | **4.23** · **4.25** · **1.15** | **2.65** · **2.66** · **1.41** | **2.63** · **2.65** · **1.41** |
| `knucleotide` | **1.20** · **1.20** · 0.95 | **1.21** · **1.21** · 0.94 | **1.31** · **1.31** · 0.94 | **1.30** · **1.30** · 0.94 |
| `lru` | **1.27** · **1.27** · **1.29** | **1.25** · **1.24** · **1.22** | 1.04 · 1.04 · **1.33** | 1.05 · 1.05 · **1.33** |
| `mandelbrot` | **2.14** · **2.15** · **1.62** | **1.60** · **1.60** · **1.58** | **1.98** · **1.98** · **1.74** | **1.98** · **1.98** · **1.81** |
| `nbody` | **1.33** · **1.33** · **1.56** | **1.22** · **1.22** · **1.48** | **1.11** · **1.11** · **1.77** | **1.11** · **1.11** · **1.64** |
| `nsieve` | 1.00 · 0.98 · **1.18** | 0.97 · 0.97 · **1.17** | 0.87 · 0.86 · **1.18** | 0.88 · 0.87 · **1.18** |
| `spectral-norm` | **1.58** · **1.58** · **1.63** | **1.52** · **1.52** · **1.46** | 1.00 · 1.00 · **1.65** | 1.00 · 1.00 · **1.65** |

### What Linux shows and the Mac does not

**GCC, for the programs of the public benchmark.** On Linux `sg build` compiles with the `cc` of the system, which is GCC; on macOS that is Clang, on which Rust stands too. The same C of SG compiled by Clang 18.1.3 on the same machine is as quick as
Rust in three of the five programs that are furthest behind. Time of the processor, Rust = 1.00, on four other servers, medians of seven runs:

| Program | Xeon 6975P-C, GCC / Clang | EPYC 9V74, GCC / Clang | Neoverse V3, GCC / Clang | Neoverse N2, GCC / Clang |
|---|---:|---:|---:|---:|
| `fannkuch-redux` | 3.63 / 1.06 | 4.01 / 1.25 | 1.88 / 1.07 | 1.98 / 0.96 |
| `fasta` | 4.05 / 0.89 | 3.58 / 0.66 | 3.97 / 0.90 | 2.72 / 0.85 |
| `mandelbrot` | 1.60 / 1.01 | 1.61 / 1.03 | 2.01 / 0.98 | 2.03 / 0.99 |
| `nbody` | 1.15 / 1.14 | 1.33 / 1.34 | 1.15 / 1.09 | 1.10 / 1.03 |
| `spectral-norm` | 1.53 / 1.54 | 1.69 / 1.66 | 0.59 / 0.48 | 0.91 / 0.91 |

SG as it was on 22 December 2026, when this module began, takes the same time in all five. `CC=clang sg build --release` is the way to Clang for who has it.

- **`fasta`** counts in a loop how many of a few fractions are not above another. GCC keeps the jump over the addition, which goes either way at random and which the processor guesses wrong; Clang counts with no jump. SG now writes such a count as an addition of 1 or 0 ([4604](../design/decisions/2026-12-31.md#an-if-that-only-counts-leaves-no-branch)): 60 ms on an EPYC 9V45, as Rust, and 80 on a Neoverse N2, where Rust takes 100.
- **`fannkuch-redux`** moves the 16 items of an array to where another array says. Not found yet what of it GCC does worse.

**A short list copied** (`list-clone` with 1,000 numbers, 1.39 to 5.56 times the best): SG copied the items one after another in a loop GCC does not make into one copy of the whole. *Since 31 December 2026 it copies them [at once](../design/decisions/2026-12-31.md#a-list-of-plain-items-is-cloned-at-once), in 0.33 to 0.70 of the time; the tables are from before.* With a million the memory takes most of the time: 1.00 to
1.07 on three servers, 1.62 on the EPYC 7763.

**`sort-sorted` on x86-64** (1.87 to 2.08): in builds of SG that differ elsewhere it took 0.52 to 0.58 of that time on an EPYC 7763, an EPYC 9V74 and a Xeon Platinum 8573C, so where its loop comes to lie in the program is a good part of it. That is
chance, and Go and Rust have it as well.

**`list-remove-at` on a Xeon 6975P-C**, a processor GitHub gives as well and none of these four: there Rust takes 20 times as long as Go, 2,793 ms where Go takes 140. It calls `memmove` of glibc, which on that processor moves a byte at a time
where the two places lie less than 64 bytes apart and more than 8 KB are to be moved. SG calls it as well, and took as long; there it now moves in pieces of 8,000 bytes and takes 129 ms ([4598](../design/decisions/2026-12-31.md#the-rest-of-a-list-moved-in-pieces)). Go has a `memmove` of its own.

## A service that lives long

What a service holds of memory after a rush, and whether it grows with every rush, told in
[why it is measured](../trials/core/README.md#a-service-that-lives-long): sessions begin, a million requests are answered,
nine of ten sessions are let go of, nothing is asked for ten seconds; three times over.

SG holds the least memory of all at the height of every turn, but for one case where Rust holds as much, and none of its
turns holds more than 5% above the one before. It takes less than half the time of the best Rust. What is past the line is
the start: 0.2 MB more than Rust on both systems, before there is a session.

### macOS, the first input: 1,000,000 sessions, those that stay lie anywhere

| | SG | Go | Rust | Rust tuned | Rust fast | Rust fast tuned | SG / best |
|---|---:|---:|---:|---:|---:|---:|---:|
| At the start, MB | 1.5 | 3.1 | 1.3 | 1.3 | 1.7 | 1.7 | **1.17** |
| Most while turn 1 works, MB | 148 | 343 | 327 | 325 | 291 | 291 | 0.51 |
| Most while turn 2 works, MB | 148 | 400 | 327 | 327 | 210 | 210 | 0.70 |
| Most while turn 3 works, MB | 146 | 400 | 327 | 327 | 210 | 210 | 0.69 |
| Ten seconds after turn 3, MB | 146 | 396 | 268 | 268 | 210 | 210 | 0.69 |
| Three turns, seconds | 3.07 | 9.61 | 11.64 | 10.97 | 8.61 | 8.16 | 0.38 |
| Three turns, seconds of the processor | 3.07 | 39.84 | 11.64 | 10.97 | 8.60 | 8.16 | 0.38 |

### macOS, the second input: 2,000,000 sessions, those that stay lie side by side

| | SG | Go | Rust | Rust tuned | Rust fast | Rust fast tuned | SG / best |
|---|---:|---:|---:|---:|---:|---:|---:|
| At the start, MB | 1.5 | 3.1 | 1.3 | 1.3 | 1.7 | 1.7 | **1.17** |
| Most while turn 1 works, MB | 308 | 647 | 648 | 648 | 582 | 582 | 0.53 |
| Most while turn 2 works, MB | 311 | 652 | 340 | 340 | 402 | 402 | 0.92 |
| Most while turn 3 works, MB | 300 | 665 | 300 | 300 | 407 | 407 | 1.00 |
| Ten seconds after turn 3, MB | 300 | 659 | 300 | 300 | 402 | 402 | 1.00 |
| Three turns, seconds | 3.39 | 10.55 | 12.06 | 11.47 | 8.83 | 8.43 | 0.40 |
| Three turns, seconds of the processor | 3.39 | 40.59 | 12.06 | 11.47 | 8.83 | 8.43 | 0.40 |

### Linux, the first input

| | SG | Go | Rust | Rust tuned | Rust fast | Rust fast tuned | SG / best |
|---|---:|---:|---:|---:|---:|---:|---:|
| At the start, MB | 1.8 | 2.3 | 1.7 | 1.7 | 6.0 | 5.8 | **1.12** |
| Most while turn 1 works, MB | 140 | 411 | 281 | 281 | 293 | 295 | 0.50 |
| Most while turn 2 works, MB | 142 | 496 | 227 | 227 | 205 | 208 | 0.70 |
| Most while turn 3 works, MB | 141 | 499 | 227 | 227 | 205 | 208 | 0.69 |
| Ten seconds after turn 3, MB | 141 | 493 | 227 | 227 | 202 | 208 | 0.70 |
| Three turns, seconds | 3.29 | 10.83 | 9.62 | 8.78 | 7.32 | 6.98 | 0.47 |
| Three turns, seconds of the processor | 3.27 | 34.83 | 9.60 | 8.75 | 7.30 | 6.96 | 0.47 |

### Linux, the second input

| | SG | Go | Rust | Rust tuned | Rust fast | Rust fast tuned | SG / best |
|---|---:|---:|---:|---:|---:|---:|---:|
| At the start, MB | 1.8 | 2.3 | 1.7 | 1.7 | 5.9 | 5.8 | **1.12** |
| Most while turn 1 works, MB | 300 | 815 | 560 | 560 | 584 | 585 | 0.54 |
| Most while turn 2 works, MB | 314 | 820 | 449 | 448 | 395 | 398 | 0.80 |
| Most while turn 3 works, MB | 298 | 824 | 449 | 448 | 399 | 402 | 0.75 |
| Ten seconds after turn 3, MB | 297 | 824 | 449 | 448 | 394 | 398 | 0.75 |
| Three turns, seconds | 3.73 | 12.15 | 11.38 | 10.40 | 8.51 | 7.79 | 0.48 |
| Three turns, seconds of the processor | 3.72 | 37.31 | 11.35 | 10.37 | 8.48 | 7.78 | 0.48 |

- **Go** works on several cores while it collects, so its time of the processor is some four times that on the clock, and
  it is let hold about twice what lives.
- **While nothing is asked** no program took time of the processor, and SG and Rust gave no memory back: an allocator does
  so only when it is called. Go gave some back after one of the turns on Linux.

**Taken** on the Mac of the tables above, five rounds, medians: macOS on 23 December 2026 with SG at `1c46f031`, Linux on the 24th
with SG at `a17a6154` and choice 4128, in a virtual machine, Fedora's kernel 7.1.3 for 64-bit Arm, Debian's GCC 14.2.0. The builds live side by side and work
one at a time.

### What the first run of it showed

In the first numbers, taken on the morning of 23 December with both inputs, SG was 7% and 6% behind the best Rust in time on
Linux: about half of its time went into lines such as
`$"item {id} of {user}".toString()`, whose format was read anew each time while the program ran. The compiler takes such a line apart now
([choice 4087](../design/decisions/2026-12-23.md)), for every program and not only for this one. So the second input is not
one that SG had never seen, as it is for the operations above. SG held 3.8 MB at the start on Linux, where its allocator took huge
pages for the first few KB; it takes small ones for those now ([choice
4128](../design/decisions/2026-12-24.md#a-small-program-takes-small-pages), whose rule
[4436](../design/decisions/2026-12-29.md#huge-pages-where-a-program-fills-them) widened), and Linux was measured again.

| Three turns, seconds of the processor, on 23 December | SG before | SG after | The best Rust beside it, before | after |
|---|---:|---:|---:|---:|
| macOS, first input | 6.73 | 3.07 | 8.12 | 8.16 |
| macOS, second input | 7.24 | 3.39 | 8.42 | 8.43 |
| Linux, first input | 7.21 | 3.01 | 6.75 | 6.68 |
| Linux, second input | 8.12 | 3.50 | 7.67 | 7.58 |

## Where SG is past the line

| Case | Why | What is done about it |
|---|---|---|
| `list-clone-texts` | Go's texts never change, so a copy of the list shares them; SG and Rust copy each text into a block of its own | The price of a text one can write to. SG is quicker than Rust |
| `shared-share` | Go counts no owners, its collector finds what is left; SG and Rust count | SG's count is a plain number in a program of one thread, as in Rust's `Rc`; Rust is still 1.25 times as quick |
| `map-count`, the log summed up, `knucleotide` | SG's maps keep the order in which keys were added, so a key is found by way of its place in a list | The same order makes going over a map 12 times as quick as in Rust and 37 times as in Go |
| `map-find-texts`, `map-find`, `map-miss` with 1,000 keys | The hash is keyed, so that nobody can choose keys that fall into one place; `foldhash` promises less and is quicker | Kept. Rust with its own keyed hash takes as long as SG for texts and three times as long for numbers. *Since 24 December 2026 texts begin with a quick hash too ([4135](../design/decisions/2026-12-24.md#a-table-begins-with-a-quick-hash)); the numbers above are from before* |
| `sort-texts`, `sort-records` with a million | Not looked into further: SG's `sort` keeps equal items in order, Rust's program asks for the sort that does not | SG has no other `sort`. *Since 25 December 2026 texts are put in order [where they are](../design/decisions/2026-12-25.md#a-sort-with-no-room-beside-the-list), as Rust's are; the tables are from before* |
| `sort-numbers`, `sort-sorted` with a thousand | Not found. Sorting so few by comparing, and not byte by byte, was tried and is slower | Open |
| `text-characters` | Go steps over a character of one byte in less. Written that way, SG went from 0.43 s to 0.32 s here, but took 1.6 times as long for Turkish and 2.2 times for Chinese | Left as it is, for every text. *Since 30 December 2026 the step stands [in the branch of each length](../design/decisions/2026-12-30.md#a-character-of-a-text-steps-on-in-the-branch-of-its-length): the same time on this Mac, and on Linux 0.62 to 1.00 of it for English, 0.78 to 0.96 for Turkish and 0.86 to 0.89 for Chinese* |
| `text-write`, `text-replace`, `text-split` | Small: 6 to 15% | Left. *Since 30 December 2026 a short piece is written into a text [with no call](../design/decisions/2026-12-30.md#a-short-piece-is-written-into-a-text-with-no-call): `text-write` takes 0.27 to 0.31 of its time on this Mac, `text-join` 0.69 to 0.82 and `text-replace` 0.74 to 0.85; the tables are from before. So does `text-upper` 0.28 to 0.51, since a text changes case [eight bytes at a time](../design/decisions/2026-12-30.md#a-text-changes-case-eight-bytes-at-a-time)* |
| `mandelbrot` | Not found; 10% | Open |
| `fannkuch-redux`, `knucleotide` in time | Go's programs work on several cores, as the site has them; the time of the processor is the one to compare | Tasks are a module of their own |
| Memory of lists that grow and texts put together (18 MB for 12, 16 for 9.5) | The allocator keeps the blocks a list left as it grew | Left: in [a service that lives long](#a-service-that-lives-long), where such blocks are used again, SG holds the least |

What was slow and could be mended was mended before these runs, and is told with its numbers in
[the decisions of that day](../design/decisions/2026-12-22.md), 4064 to 4074. The cases still open are in
[Slower than C](slower-than-c.md#the-core).

**The core is closed** with these cases past the line, on 23 December 2026
([choice 4090](../design/decisions/2026-12-23.md#the-core-is-closed)): no more is mended for this page alone, the cases marked
open stay open, and every case is run again, with both inputs, when the last module has been through.

## Running it again

```sh
python3 trials/measure.py public core            # some 50 minutes
python3 trials/measure.py --closing public core  # the second inputs, some 40
python3 trials/memory.py                         # the service that lives long, some 6; --linux, --closing
```
