# core

The ordinary operations of `List`, `HashMap`, `HashSet`, `string`, `sort` and `shared`, each alone, and two programs that
use them together, in SG, Go and Rust (choice 4059). The accepted programs of a public benchmark stand beside them in
[`public`](../public/README.md). How anything here is measured is in [How it is measured](../../benchmarks/method.md).

## Why these

- **They are what programs do all day.** Adding to a list, finding a key, sorting, splitting a text: whoever chooses a
  language meets these first, so they are measured before anything clever.
- **Each is the call the language's own library has for it**, written as its documentation shows it, with no capacity
  asked for beforehand and nothing tuned. A faster way someone could write by hand is not measured, in any of the three.
- **Each runs alone**, in a process of its own, so that a slow one cannot hide behind the others.
- They are in [`measure.py`](../measure.py) (`CORE_OPERATIONS`) with their sizes, and were merged before the first
  number was taken (choice 4057). A case changed after that is named [below](#changed-since).

## Two sizes

Measured first with **1,000,000 items**, more than the caches near a core hold, and as the second input, which is not run
while SG is mended, with **1,000 items**, which lie in the nearest cache. The two operations that move half the list each
time take 20,000 items in place of a million. Each is repeated until SG took about 0.4 s on the day it was written, or more
often, until making what it works on (the million texts, the map that is searched) took about a tenth of its time or less;
the work is the same for all three, and the rounds are never changed for a result.

Keys and numbers come from SplitMix64 over their place, so they are in no order and the same in every language. Each
program prints a number that follows from its work, which must be the same in all three; that also keeps a compiler from
taking the work away.

## The operations

| Operation | SG | Go | Rust | What to know |
|---|---|---|---|---|
| `list-add` | `add` | `append` | `push` | Growing is in it, as no capacity is asked for |
| `list-remove-last` | `removeLast` | `s[:len(s)-1]` | `pop` | The list is filled first, which is in the time |
| `list-insert`, `list-remove-at` | `insert`, `removeAt` | `slices.Insert`, `slices.Delete` | `insert`, `remove` | Mostly the moving of memory |
| `list-index` | `items[i]` | `items[i]` | `items[i]` | Places in no order, each checked against the length |
| `list-loop` | `for … in read` | `range` | `for … in &` | |
| `list-index-of` | `indexOf` | `slices.Index` | `iter().position` | Found in the last tenth |
| `list-clone` | `clone` | `slices.Clone` | `clone` | |
| `list-clone-texts` | `clone` | `slices.Clone` | `clone` | **Favours Go**, whose texts cannot change, so a copy shares them; SG and Rust copy each |
| `sort-numbers`, `sort-sorted` | `sort` | `slices.Sort` | `sort_unstable` | **Favours Go and Rust**: SG has one sort, which keeps equal items in their order; theirs need not. For numbers nobody can tell |
| `sort-texts` | `sort` | `slices.Sort` | `sort_unstable` | The same; the texts are lent, so none is copied |
| `sort-records`, `sort-nearly-sorted` | `sortByKey` | `slices.SortFunc` | `sort_unstable_by_key` | The same; records of 24 bytes, no two keys equal |
| `map-add`, `map-find`, `map-miss`, `map-remove`, `map-loop` | `add`, `get`, `contains`, `remove`, `for` | `m[k] = v`, `m[k]`, `v, ok :=`, `delete`, `range` | `insert`, `get`, `contains_key`, `remove`, `values` | Keys are numbers of 64 bits. Rust's own hash is slow for them and safe against keys made to collide; its build `fast` has the hash people take instead |
| `map-count` | `getOrAdd` | `m[k]++` | `entry` | A word count, the most common use of a map |
| `map-add-texts`, `map-find-texts` | `add`, `get` | `m[k] = v`, `m[k]` | `insert`, `get` | The map owns its keys: SG and Rust copy each text, **which favours Go**, as above |
| `set-add` | `HashSet.add` | `map[K]struct{}` | `HashSet::insert` | More than half are there already |
| `text-write` | `text.write` | `strings.Builder` | `push_str` | |
| `text-join` | `$"…".toString()` | `+` | `format!` | A text of its own on the heap each time |
| `text-find` | `indexOf` | `strings.Index` | `find` | The word stands at the end; another of eight each time, so that no compiler can search once and keep the answer |
| `text-split` | `split` | `strings.SplitSeq` | `split` | Nothing is copied in any of the three |
| `text-replace` | `replaceAll` | `strings.ReplaceAll` | `replace` | |
| `text-upper` | `toUpper` | `strings.ToUpper` | `to_uppercase` | With letters outside ASCII; `ß` is left out, whose upper case the three do not agree on |
| `text-characters` | `chars` | `range` | `chars` | Code points |
| `text-to-number` | `long.parse` | `strconv.ParseInt` | `parse` | Of 1 to 20 characters |
| `text-from-number` | `text.write` | `strconv.AppendInt` | `write!` | Into a text that is used again |
| `text-compare` | `==`, `compare` | `==`, `strings.Compare` | `==`, `cmp` | Equal texts in different memory |
| `owner-new` | `new` | `&point{}` | `Box::new` | 1,024 stay alive. Go collects its garbage on other cores, which the time of the processor shows |
| `shared-new`, `shared-share` | `new shared`, `share` | a pointer | `Rc::new`, `Rc::clone` | **Favours Go and Rust**: `Rc` counts for one thread only and Go counts nothing, while SG's `shared` may always be given to another thread |

## The two programs

| Program | What it does | Why |
|---|---|---|
| `summary` | A log of 1 GB: how often each path was asked for, its time in all and its 50th and 99th percentile, and the lines of each user | Reading lines, cutting them, maps with texts as keys, lists in a map, sorting: everything above in its true proportion. The second input has two million long paths in place of a few thousand short ones |
| `page` | 6,000,000 rows of CSV written as a table of HTML, 1 GB | Small pieces of text, looked at and written, as every server does. Go has CSV in its library and Rust takes the crate `csv`; SG has none, so its program cuts the fields itself, in 50 lines. The second input has long notes, nearly all in quotes |

`summary` reads a line in SG and Rust as text, checked to be UTF-8, and in Go as bytes, which **favours Go** a little.

## A service that lives long

`core sessions` is measured apart, by [`memory.py`](../memory.py), since what it is asked is not how fast a program ends
but what it holds while it lives (choice 4076). A service has a rush and then a quiet hour. Whether it gives the memory of
the rush back, or grows with every rush, decides how large a machine it needs, and none of the operations above, each a
process that ends, can show it.

One turn is three words on the input of the program, and there are three turns:

| Word | What happens | Why it is so |
|---|---|---|
| `fill` | Sessions begin until there are 1,000,000: a map from a token of 32 characters to a record with the name of the user, when it was last seen and how many requests it made | The commonest thing a service keeps, in the shape that is hard on an allocator: millions of small blocks that live long |
| `serve` | 1,000,000 requests: the text of a request is made and read, its session is found and marked as seen, a list of items with a text in each is made, and from it a text of JSON, which is the answer. Ten items; a thousand for each hundredth request; twenty thousand, more than a megabyte, for each ten thousandth | Blocks of every size that live for one request, between those that live long |
| `expire` | The nine of ten sessions nobody asked for in this turn are let go of | What is left decides what can be given back |

Then nothing is asked for ten seconds: the program waits for the next word, as a service waits for the next request.

- **Which tenth stays.** In the first input it stands anywhere among the others, one in every ten side by side, so that
  nearly every page still holds a session that lives: the hard case, and that of a service whose users come back as they
  like. In the second, with twice as many sessions, those that stay began side by side, as when sessions end by their age.
- **Each the plain way.** A map with no capacity asked for, and nobody is asked to give memory back: no
  `runtime/debug.FreeOSMemory` and no `GOMEMLIMIT` in Go, no `shrink_to_fit` in Rust, no call of the allocator in any.
- **The sessions let go of** are taken out by one call in each: `maps.DeleteFunc` in Go, `retain` in Rust and `removeAll` in
  SG ([which had none at first](#changed-since)).
- **Whom it favours.** Go's session is behind a pointer, as its people write a record that is changed in place. Its
  collector may work on other cores while the program answers, which the time of the processor shows, and its runtime may
  give memory back by itself while the program waits. An allocator can only do so when it is called, and a program that is
  asked for nothing calls none. Neither is evened out: it is what happens to a service at night.
- **On one thread**, as everything in this module; the same with work on several cores belongs to the module of tasks.

What is taken, and from where, is at the top of [`memory.py`](../memory.py): the memory held at the start, at most while a
turn works, the moment its work ends, one second and ten seconds later; the time and the time of the processor of the
work; and the time of the processor of the waiting. On macOS and on Linux, since each gives memory back its own way.

## The builds

SG has one, `sg build --release` (and the checked one, which is shown and not held to the line). Rust has two, each also
[tuned](../../benchmarks/method.md): as it comes, and `Rust fast`, with `foldhash` and `mimalloc`, the hash and the
allocator people turn on for speed. All of them count (choice 4061). Go has one: a build with a profile (PGO) was tried and
left out, since the profiler of Go on this Mac puts most of a program's time in the wrong place, and the build came out
within 3% of the plain one (choice 4063).

## Left out

Asking for capacity beforehand, custom hashes and allocators in SG and Go, arenas, `unsafe`, work on several cores (a module
of its own), and anything only one of the three has a call for.

## Running

```sh
python3 trials/measure.py core            # checked, then measured
python3 trials/measure.py core --closing  # the second inputs
python3 trials/measure.py core --check    # only that every build prints the same
python3 trials/memory.py                  # the service that lives long; --linux, --closing, --check
```

## Changed since

All on 22 December 2026 but the last, the first three after the first numbers had been seen and SG had been mended (choice 4069), the
next after the second inputs had been run (choice 4075), then one after the first numbers of `sessions` (choice 4080),
and the last on 23 December, after `sessions` had been measured on both systems with both inputs (choice 4087):

- **`text-find`** searched for one word in every round. At `-O3` the C compiler saw that the answer is the same each time
  and searched once, so SG took 0.012 s for no work. It now searches for eight words in turn, in all three languages, a
  thousand times in place of 2,500.
- **Seven operations on texts** are repeated more often, since between 29% and 92% of their time went into making the
  texts and not into what they are named after: `list-clone-texts` 4 to 70 times, `sort-texts` 1 to 12, `map-add-texts` 3 to
  18, `map-find-texts` 2 to 50, `text-join` 4 to 70, `text-to-number` 20 to 90, `text-compare` 3 to 300. Copying the
  list is so quick in Go, which shares the texts, that half of its time still goes into making them.
- Each of the others was run at three numbers of rounds in SG, Go and Rust: the time grows with the rounds in all of them, so
  no compiler took the work of a round away.
- **`page` in SG** took a record apart from its beginning again at every line its quotes held, nine for each record of the
  second input. It now goes on where the line before ended. The [numbers](../../benchmarks/core.md) show both.
- **`sessions` in SG** copied the tokens of the sessions to go into a list and took them out of the map one by one, since a map
  had no call for it. `HashMap.removeAll` was built then, and the program calls it: `expire` went from 75 ms to 13 ms on the
  Mac, and what the program holds from 198 MB to 150 MB.
- **`sessions` stayed as it was, and SG changed**: a line such as `$"item {id} of {user}".toString()` is taken apart by the
  compiler, where its format was read while the program ran. The work of the service went from 7.2 s to 3.0 s on Linux, and
  what it holds stayed the same. The [numbers](../../benchmarks/core.md#what-the-first-run-of-it-showed) show both.
