# The rooms

A program where what one says all the others in the room hear, at once: a chat, a game, the cursors of people who write in one document. In SG, Go and Rust (choice 4634). [`web_programs.py`](../../web_programs.py) starts it, asks it and makes the tables. How anything here is
measured is in [How it is measured](../../../benchmarks/method.md).

**The numbers are in [The network against Go and Rust](../../../benchmarks/network.md)**, of 1 and 2 January 2027. The case and its second input were chosen before a number was seen, and the second was first run once SG had been mended by the first (choice 4057).

| Folder | What it stands on | How a room is written |
|---|---|---|
| [`sg`](sg/live.sg) | `HttpServer` of `std.http` | The last 16 messages in a value behind a lock; each listener knows the number of the next and waits for it with `lock ... when` |
| [`go`](go/live.go) | `net/http` of Go's library | A channel for each listener, and a message put into each of them, as the hub of gorilla/websocket's `examples/chat` does |
| [`rust`](rust/src/main.rs) | [axum](https://github.com/tokio-rs/axum) | A `broadcast` channel of tokio, as in axum's `examples/chat` |

`live PORT` starts each of them, with 64 rooms.

## What each does

| Request | Answer |
|---|---|
| `GET /rooms/K` | A stream of events (`text/event-stream`) for as long as the client stays: each message said in room K from then on, once and in order |
| `POST /rooms/K` | 204 once the message is on its way to all who listen; 413 for one of more than 64 KB |

- A message is written as an event once, and all who listen are sent those bytes.
- **Nobody waits for a listener who does not read.** One that falls more than 16 messages behind is let go: its stream ends as a cut one, and never as a whole one with a gap in it.

Events and not WebSocket, which `std` has not.

## The case

| Case | What is asked | Why it is here |
|---|---|---|
| `live` | 5,000 listeners in 50 rooms, and in each room a message every 200 ms, in turn: 250 messages a second, each heard by 100. A message is timed from when it was due to be said to when a listener has it | Many connections, a little to do on each, and something they all share. [`web`'s `events`](../web/README.md#the-cases) has the connections, but there each stream is on its own. **How late the last of a room hears it** is what its people see |
| `live-deaf` | The same with messages of 4 KB, and in each room one more who asks to listen and never reads a byte | The second input. A phone that went into a tunnel does this. **The others must not wait for it, and what it does not take must not pile up** |

[`asks.c`](../load/asks.c) is the listeners and those who speak (`--events` with `--tell`): each message holds the moment it was due, a listener that misses one, or hears one twice or out of order, ends the run, and so does one that has it more than half a second late when the time is up. The program has one half of the processors and what asks it the
other, as in [`web`](../web/README.md#how-they-are-asked).

**How each is held to it.** `--check` joins rooms and says things in them: messages of several lines, letters beyond ASCII, one of 64 KB and one too long, rooms that are not there. Then 24 MB is said in a room where one listens and one does not read: the first must have all of it, and the second a beginning of it and an end that shows it was cut.

## Whom it favours, and what to know

- **Each is written as its people write it**, so the three are not the same work. Go puts a message into 100 channels and Rust and SG keep it once; a room in SG wakes its listeners by its lock.
- **The one who never reads is given packets of the size of a network** (1,448 bytes). On the loopback a packet is 64 KB, and the system would keep 2.5 MB for each connection before the program heard of it.
- **Who is let go when.** Go ends the write that is waiting. SG's server ends a connection that takes nothing for some seconds (`minAnswerRate`), and the room knows of it no longer. hyper has no such limit, so in Rust the connection stays until the client goes, with what hyper had taken for it, some 400 KB at the most.
- SG and axum write an event as it comes, Go when it is told to (`Flush`), which it is after each.

**Left out:** what was said before one came, for which a program has a database; and rooms spread over several machines.
