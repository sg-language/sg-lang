# kv

A store of keys and values held in memory, every change written first to a log, so that what it answered
`OK` is there again when it starts after a crash: written in SG, in Go, in Rust and in Zig, the same algorithm each
time (choices 1844-1853, 4523, 4534). Redis's append-only file is the same idea. The four write the same log, byte for
byte, and each reads the others'.

```
kv [--sync always|batch|never] DIR
```

`DIR` is made when it is not there (the folder above it must be). The commands come on the standard input,
one a line:

| Command | Answer |
|---|---|
| `SET key value` | `OK`. The key ends at the next space; the value is the rest of the line, spaces and all |
| `GET key` | The value, or `(nil)` |
| `DEL key` | `1` if the key was there, `0` if not |
| `COMPACT` | `OK`, once the log is written again with only what the store holds |

A key and a value are bytes, UTF-8 or not; a key holds no space, and neither holds a line's end. A line ends
at `\n` alone: a `\r` before it is part of the value, and a last line without its `\n` is read too. A line that
is not one of these (`set`, `SET k` without a value, an empty line) is told on the standard error, nothing is
answered for it, and the store ends with 1 once the input is done.

## The log

`DIR/log` is records one after another, each

```
crc u32 | op u8 | key length u32 | value length u32 | key | value
```

little-endian, the CRC-32 (zlib's) that of everything after it in the record; the op is 1 for a set and 2 for
a delete, whose value is empty. A `DEL` of a key that is not there writes nothing.

**When it is on the disk.** The input is read in blocks of up to 64 KB (one read of the system), and what a block
asks is answered once that block's records are where `--sync` says:

- `batch`, the default: the block's records are put on the disk with one sync, then its answers are written. Under
  load that is one sync for many sets (a group commit), and from a terminal one for each line;
- `always`: each record is put on the disk, and its command answered, before the next command is read from
  the block;
- `never`: the log is only handed to the system at the end of each block. A store killed keeps what it answered,
  a machine that loses its power may not.

A sync is `fdatasync` on Linux and `F_FULLFSYNC` on macOS, in each language: macOS's `fsync` leaves the bytes in
the disk's own cache. SG calls `writer.syncData()` and Rust `File::sync_data`, which are those. Go's library has
only `File.Sync`, which is `F_FULLFSYNC` on macOS and `fsync` on Linux, and Zig's only `File.sync`, `fsync`; so the Go
version asks for `fdatasync` itself, and the Zig version for both, since what reaches the disk is the algorithm
here and not a way of writing (choice 1819).

**Starting.** The log is read from its start into the map. A record cut off at the end (a crash in the middle of
a write) is cut away (`setLength`), told on the standard error, and the store starts with what came before it.
So is a last record whose CRC is wrong, which a crash leaves when the file grew before its bytes were written.
A record whose CRC is wrong, or whose op is not known, with more of the log after it is damage: the store says
where it is and ends with 1, and the log is left as it is. A `log.new` left by a compaction that did not end is
removed; the log it was to take the place of is whole.

What this cannot tell: a bit turned in a record's length can make that record seem to reach past the end of the
log, and it is then cut away as a crash would leave it, with what came after it. The record has no CRC of its
own head; the trials' format keeps one CRC a record, as Bitcask's does. And a crash that leaves more than 13 bytes
of zeros after the last whole record is damage, not a cut: the store does not start, and says where.

**Compaction.** When the log is longer than 1 MB and than twice the records of what the store holds, or on
`COMPACT`, it is written again into `DIR/log.new` with one set for each key, keys in the order of their bytes;
that file is synced, takes the place of the log (`File.replace`, a rename), and the folder is synced
(`Directory.sync`), so the new name is on the disk. Before it, the folder is synced once when the log is
first made. With `--sync never` none of these syncs is made.

## How it is written

The same in the four: the map holds a copy of each key and value; a set looks its key up once and copies the
key only when it is new (`getOrAdd` in SG, `get_mut` then `insert` in Rust, `getOrPut` in Zig; Go's map is from `string` to `string` and
is asked twice, which took less of the processor than a map of pointers asked once); the lines of a
block are read where they lie in it, and only a line that goes on into the next block is copied. The answers of
a block go into a buffer of their own, written once the block's records are on the disk, so that no `OK` leaves
before its record is there. A compaction sorts the entries by their keys: Rust sorts references to them, Zig
pointers, Go the texts, which are two words each, SG moves them out of the map into a list and back, a list of keys not being `IComparable`.

SG needed two things it did not have (choices 1852 and 1853): a writer put on the disk and cut to a length
(`syncData`, `sync`, `setLength`, `Directory.sync`), and a `List<byte>` as the key of a map, looked up by a
slice of the buffer the line lies in. Before them the store of the server lane kept text keys only.

## Opening a log of 1 GB

How long a store that fell is away is how long it reads its log, and that grows with the log. So the store is started on one of 1 GB, and what counts is the time until
its first answer, with the processor and the memory it took. [`reload.py`](reload.py) does that with the versions in SG, Go and Rust (choice 4534); it is one of the cases in
which [a whole service falls and comes back](../shop/load/trouble.md), and the only one without the shop. How anything here is measured is in
[How it is measured](../../benchmarks/method.md).

**Nothing here has been measured yet.** It has two inputs, chosen before a number was seen, and the second is not run while SG is mended (choice 4057):

- **Records that are alike:** a million keys, values of 100 bytes, a record in twenty a delete; 8.1 million records. Counters, sessions and what a user chose look so. Most of the work is
  finding a key in a large map, which waits for the memory of the machine, and a small block given and taken back for each record.
- **Records of every length:** half a million keys, values of 1 to 10,000 bytes, as many of them between 10 and 100 as between 1,000 and 10,000, a record in four a delete; 1.2 million
  records. Pages and pictures kept for a while look so. Most of the work is copying and the CRC-32, and blocks of every size come and go, so that memory is left in pieces.

**How it is asked.**

- **A question waits for the store.** A `GET` lies in its input before it is started, and the time runs from that start to the line of its answer: what somebody waits who asked
  while the store was away. The time a program takes to be started at all is in it, and is that program's own.
- **The key is that of the last record of the log,** so the answer is right only where the whole log was read. Python reads the log by itself and knows what must be said.
- **The log is in the memory of the system** when the store starts: a round that does not count comes first, and the three read the same file. That is a program that was ended
  and is started again on a machine that went on. A machine that was started again reads the log from its disk first, which is the time of that disk, and the same for the three.
- **Then the input is closed,** and the store ends as it ends when it has nothing more to do.
- **The store has the machine to itself:** no limit of memory, and every processor.
- **Ten rounds,** the three in an order drawn anew in each, and of each number the middle one counts.

**When a store is there again.** Its first answer is what the log says, and it says nothing else, on its output or on its standard error. It ends with 0 once its input is
closed. Its log is as it was and nothing lies beside it: a store that was asked one question has nothing to write. A store that has not ended 300 seconds after its start is
ended, and was not there again; neither was one that failed in one round of the ten.

**Which number counts.**

- **From its start to its first answer:** how long the store was away.
- **The time of the processor until that answer, and in all.** The first is told on Linux, where the system says it of a program that still runs, in hundredths of a second.
  It is more than the time that passed where a program works on several processors at once.
- **The most memory it held.** A store that comes back in a container that gives it less than this does not come back. On Linux it is read as the store answers (`VmHWM`):
  what the system tells at the end of a program there counts what the program that started it held.
- **From the close of its input to its end:** what a program does with a map of a million keys when it is over. It keeps nobody waiting, and explains the processor's time in all.

**Whom it favours.**

- **The three read the same log, byte for byte, with the same algorithm,** and none was written for this case: they are the programs of the other trials of the store.
- **Nobody is told anything.** Go's collector is as it comes (`GOGC` 100, no `GOMEMLIMIT`): it lets the store grow to about twice what is in use before it looks, and looks on
  other processors while the log is read. So Go's time of the processor is more than the time that passed, and its memory more than its map. SG and Rust read the log on one
  processor and give a block back when its owner ends.
- **A log in the memory of the system hides how a program reads a disk,** which is the same in the three: once, from its start to its end, through the reader of its
  library that keeps a block of the file.

## Tests

- `python3 trials/measure.py --check kv` builds the six builds and holds them to each other on the commands at
  their edges, on logs Python wrote (read back, cut in the last record, a bit turned in the middle, zeros after
  the last record, empty, a `log.new` left over), on a folder whose parent is missing and on options it does not
  know: the same output, exit code and log.
- `python3 -I trials/kv/tests/check.py [BINARY...] [--interpreted] [--quick] [--full DIR]` holds them to a model
  of the store written in Python (choice 1850): streams of commands drawn at random with keys and values of any
  bytes, each `--sync`, long enough to compact; a log cut at every byte of its last records and at places drawn;
  a bit turned at places drawn; what the format cannot tell, held as the section above says (13 zeros after the
  last record cut away, 14 and a page of them damage, a bit turned in a length cut away with what follows);
  each build's log read by each other; the output closed while it writes (it ends by SIGPIPE); and a crash: the
  store killed with SIGKILL at a moment drawn while it is given sets, in each `--sync`, then started again,
  every set it answered being there with its value. A SIGKILL leaves what was handed to the system in its
  cache, so this tests the program and not the disk: a machine that loses its power is not tested here, and
  with `--sync never` it would lose what was answered.
- With `--full DIR`, a small file system mounted at DIR (`podman run --tmpfs /full:size=4m` on Linux, a disk
  image of 4 MB from `hdiutil create -size 4m -fs HFS+` on macOS), it is filled but for a margin before the
  store is given sets, and left without room for the new log of a `COMPACT`, in each `--sync`: the store ends
  with 1 and an error, answers no set whose record did not reach the system, and once there is room every set
  it answered is there with its value; the compaction is then done. A sync that fails (`EIO`) is not tested:
  a tmpfs has nothing to sync, and a disk that fails cannot be made without the rights of root.
- `python3 trials/kv/reload.py --check` starts the versions in SG, Go and Rust on short forms of both logs of 1 GB, 4 MB each with as many records for a key, as the
  numbers are taken: the first answer must be the one Python reads from the log, the log must be left byte for byte, and then 500 keys are asked for, some never set.
  `--self-test` holds its own reading of a log and its tables.
- `interpreter/tests/cli.rs`, `the_trial_of_kv`, runs the SG version interpreted and compiled on every test run.
