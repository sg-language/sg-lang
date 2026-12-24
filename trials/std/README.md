# std: text and data

The modules of `std` that read, check, change and write text and data, each alone, in SG, Go and Rust: `json` so far, and
`regex`, `unicode`, `encoding`, `url`, `uuid`, `decimal` and `time` after it (choice 4302). How anything here is measured is in
[How it is measured](../../benchmarks/method.md); the core stands in [`core`](../core/README.md), tasks in
[`tasks`](../tasks/README.md).

## Why these

- **They are what stands between a program and everybody else**: a request, a file, a log, a line of an invoice come as
  text and leave as text. A service that answers in a millisecond often spends most of it here.
- **Each is the call people know**: that of Go's library, or of the crate nearly every program of Rust takes for it, written as its
  documentation shows it, with nothing tuned.
- **Each runs alone**, in a process of its own, so that a slow one cannot hide behind the others.
- They are in [`measure.py`](../measure.py), `std/json` and the others, with their inputs.

**What had been seen before.** Most of these trials are older than the module's turn, and were run once or twice between 21
November and 23 December 2026, some with Zig; what they told is in [the library](../../benchmarks/library.md). So their first inputs are
not new to us. New are the operations marked so below and **all of the second inputs**, which are not run while SG is
mended (choice 4057).

**Zig** is measured no more (choice 4301). Its programs stay in the folders of the older trials, beside the dated tables they
are of.

## json

`std/json` reads a document nobody knows beforehand, into a tree: `JsonValue` in SG, `any` in Go, `serde_json::Value` in Rust.
`std/json_typed` reads one into the types of the program and writes it from them, as nearly every program does:
`Json.decode`, `json.Unmarshal`, `serde`.

| Operation | What it does | Why it is here | First input | Second input, and why |
|---|---|---|---|---|
| `json sum`, records | Reads a document whole and walks all of it | A document whose shape is not known: a tool, a store, a proxy | 100 MB of records of ten members | 100 MB of long notes, one word in four with an escape (`\n`, `\"`, `\u015f`): a reader that is quick over plain text meets what it has to change |
| `json sum`, numbers | The same | Reading a number is work of its own | 100 MB of coordinates of 17 digits, as `canada.json` | Whole numbers and those of one or two places, as nearly all numbers are |
| `json copy` | Reads and writes back | A proxy, a store | The records | The long notes: escapes read and written |
| `json lines` | A document on each line | Logs and exports (NDJSON) | A record a line, 340 bytes | Three members a line, 45 bytes: what one call costs, whatever it reads |
| `json get` **new** | Looks members up by their name in 1,000 objects | What a program does with a tree once it has it | Objects of 10 members | Of 1,000 members, where looking at one after another would show |
| `json_typed read` | An array read whole | The answer of another service | The records | Members in an order of their own in each record, five of fifteen unknown to the type: what a service gives that has grown since the program was written |
| `json_typed write` | Records written | Every answer in JSON | 10 MB, ten times | 10 MB of long notes, ten times: the escapes |
| `json_typed lines` | A record a line | An event at a time | The records | The order of their own, as above |
| `json_typed part` | Six members of a record read, the others passed over | A little out of a large document | The records | The six at the end of a line of 20 KB: passing over is all there is to do |
| `json_typed stream` | A record after another from a file, with the memory of one | An input larger than the memory. **The memory is the number to look at** | The records | Records of a megabyte: what is kept from one to the next |
| `json_typed request` **new** | The text of an order read and its answer written, in memory | A service's day. A large file hides what a call costs before it reads its first byte; this shows it | Orders of 300 bytes, answers of 700 | Orders of 20 KB |

The inputs come from [`inputs/json.sg`](../inputs/json.sg), the first from the seed 1 and the second from the seed 2; the orders and the
objects of `get` are made by each program, the same in all. How often those two are done is such that SG took about 0.4 s on the day they
were written, and 0.8 s for the objects of 1,000 members, whose making takes a tenth of it; the work is the same for all three, and is
never changed for a result.

**The builds.** Go has two: `encoding/json`, and `encoding/json/v2`, the new one people move to for its speed (choice 4047).
Rust has `serde_json`, each also [tuned](../../benchmarks/method.md). All of them count.

**Whom it favours, and what to know.**

- **A tree in Go is a map**, and maps have no order. So what `copy` writes in Go is held by what it says and not by its
  bytes, and the numbers with a fraction are added up by their bits, which gives the same in any order. SG keeps the
  order of the members, and so does Rust with `preserve_order`, which people turn on when they want their document back as it was.
- **A number in Go's tree is a `float64`**, also a whole one, and 2^53 + 1 is not the number it was. SG and Rust keep
  whole numbers whole. That favours Go a little, which has less to tell apart. The inputs hold no whole number past 2^53.
- **Rust reads numbers to the nearest** (`float_roundtrip`), as SG and Go always do. Without it `serde_json` is quicker, and now
  and then one off in the last place (choice 1634).
- **`part` favours SG and Rust**, whose types can lend a text from the line. Go copies each.
- **`request`**: Go shares the texts of the order with its answer and Rust lends them. SG, which does not write a value that borrows, moves
  them: none of the three copies one.

**Left out:** readers of JSON for one kind of processor's instructions or in `unsafe` code (`simd-json`, `sonic`), and generators of code
for Go (`easyjson`), which people turn to when the plain way was too slow for them, and not first.

## Running

```sh
python3 trials/measure.py std/json std/json_typed            # checked, then measured
python3 trials/measure.py std/json std/json_typed --closing  # the second inputs
python3 trials/measure.py std/json std/json_typed --check    # only that every build says the same
```

## Changed since

- **`json`** printed the sum of its numbers with a fraction, added in the order they came, until 24 December 2026. It prints the sum
  of their bits since then, for Go's sake (above). The work is that of an addition for each number, as before.
