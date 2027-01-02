# The store

A server that speaks a part of RESP2, the protocol of Redis: PING, GET, SET and DEL over 64 maps, each behind a lock (choices 1701, 1702). What every version does the same way is written at the top of [`c/resp.c`](c/resp.c).

It is in SG, Go, Rust, Zig and C. SG, Rust, Zig and C are measured by [`../measure.py`](../measure.py), whose numbers are in [Servers against Rust, Zig and C](../../../benchmarks/server.md). **SG, Go and Rust are measured by [`web_programs.py`](../../web_programs.py)** (choice 4634), in the way of
[`web`](../web/README.md#how-they-are-asked) and with the processor and the memory beside the time; the rest of this page is of that.

**The numbers are in [The network against Go and Rust](../../../benchmarks/network.md)**, of 1 and 2 January 2027. The second input was chosen before a number of Go was seen, and was first run once SG had been mended by the first (choice 4057). The first inputs are for the most part those of `../measure.py`, whose numbers for SG and Rust have been known since November 2026.

## The cases

The keys are 10,000 of 16 bytes, all of them put in before, and one command in ten is a SET, as in most caches; the rest are GET. Every answer is held to its bytes.

| Case | What is asked | Why it is here |
|---|---|---|
| `store-1`, `store-50`, `store-1000` | Values of 64 bytes, by 1, 50 and 1,000 clients, each with one command on its way | Nearly nothing is done for a command, so this is what reading, waking and writing cost. One client shows the way there and back, fifty a busy cache, a thousand a service with many machines before it |
| `store-pipeline` | 50 clients with 16 commands on their way each | Who has much to ask sends it at once. The network counts a sixteenth, and what is left is the program: finding the end of a command, the lock, the map |
| `store-4k`, `store-64k` | Values of 4 KB, and 1,000 of 64 KB, 50 clients | Pages and pictures in a cache. The bytes count and not the command; a value of 64 KB does not fit in the first buffer |
| `store-idle` | 10,000 clients that ask once and then say nothing | Each server of a service keeps a pool open. **What each costs in memory**, and what is given back once they are gone |
| `store-hot`, `store-hot-pipeline` | The second input: values of 1 KB, half of the commands SET, 200 clients, and all of them for 100 of the 10,000 keys; then the same with 16 commands on their way each | What is asked for is never spread evenly: a sale has one product. **The locks are fought for here**, and a value is written while others want to read it |

`load.c` asks. The server has one half of the processors and the load the other. What the store does when its clients break off, crawl or read nothing, and what it holds after half an hour, has [a page of its own](../trouble.md).

**How each is held to it.** `--check` gives each every command with every answer, keys and values with the ends of lines and zeros in them, a value of 1 MB, a command that comes a byte at a time, and what is no command, after which the connection must end with an error of the protocol. SG alone takes no key that is not UTF-8, and is not asked for one.

## Whom it favours, and what to know

- **Go's and Rust's maps are keyed by bytes and SG's by text**, so SG reads each key once more to see that it is UTF-8. Against SG.
- **Rust's and SG's maps are hashed with a key drawn at the start**, against those who would choose keys that fall together; so are Go's.
- SG stops at 64 KB of answers and sends them before it goes on, so that a client who asks for much and reads nothing does not fill its memory (the stand of choice 1751). Go and Rust as written here do not.
- A SET as long as the value before is written over it in all three.
