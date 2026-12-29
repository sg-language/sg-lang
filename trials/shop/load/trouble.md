# The shop when something goes wrong

What [the shop](../README.md) does when a request panics, when the program is ended where it stands, when its database is started again, when the
program or a table stands still, when it may open no file more, when its disk is full, when it may take no more memory, and when its log is taken away again and again, in SG, Go and Rust (choices 4525, 4527, 4528, 4529, 4530 and 4531). [`trouble.py`](trouble.py) starts each server under [the load of its customers](README.md),
does to it what the case says, counts the money in the database afterwards and makes the tables. How anything here is measured is in
[How it is measured](../../../benchmarks/method.md).

**Nothing here has been measured yet.** The cases and both of their inputs were chosen before a number was seen, and the second inputs are not run while SG is mended (choice 4057).

**On this page:** [The cases](#the-cases) · [How they are asked](#how-they-are-asked) · [What starts the program again](#what-starts-the-program-again) ·
[When a shop stands](#when-a-shop-stands) · [Which number counts](#which-number-counts) · [Whom it favours](#whom-it-favours)

## The cases

| Case | First input | Second input | Why it is here |
|---|---|---|---|
| `panic` | One request in a thousand is asked to panic before its work begins, for thirty seconds | One order in ten, once its rows are written and before they are kept | A mistake in the program that one customer in a thousand meets. **Does anybody else notice?** That request is 500 and the server goes on. An order that panicked must leave nothing: no row, no piece of the stock, no connection to the database that never comes back |
| `kill` | The program is ended where it stands, once (`kill -9`) | Five times, three seconds apart | What the system does to a program that takes too much memory, and what a machine that fails looks like to its customers. **How long until they are served again, and what is lost: an order, a payment, lines of the log?** Five times is a program that falls again as soon as it is up, as after a bad release |
| `restart` | PostgreSQL is told to stop, with whoever is connected, and is started again at once | PostgreSQL falls and is away for ten seconds | The first is every upgrade of the database, the second its machine failing. **Does the shop answer 503 within its limit meanwhile, and does it find the database again by itself?** A pool that keeps connections that are dead shows here |
| `freeze` | The program stands still for thirty seconds (`SIGSTOP`), and goes on | The table of the orders is locked for thirty seconds | A machine that has no memory left, a container that is moved, a debugger somebody left attached: the program is there and does nothing, and then all its clocks are due at once. A migration that locks a table does the same to the database for the requests that need it. **What becomes of the requests that waited, and how long until the shop is as fast as before?** |
| `descriptors` | The program may have 256 files open (`ulimit -n`). A crowd opens as many connections to it, says nothing, stays for ten seconds and goes | The same limit, and every request comes over a connection of its own, at a tenth of the load | A limit somebody forgot to raise, and then a scanner, a balancer that checks too often or a client that leaks connections. A connection is a file of the program, and so are a picture it reads and a connection to its database. **Does it go on serving the customers it has, does it take new ones again as soon as there is room, and does it give back what a connection held when that is gone?** A program that ends, or spins, or sleeps long when `accept` fails shows in the first; one that keeps a file per connection has none left after some hundred requests of the second |
| `disk` | The pictures and the log are on a disk of 256 MB, which is full for ten seconds, to the last byte, and then has its room again | The same disk has 24 MB left, and 32 pictures of 2 MB are sent at once, slowly, three quarters of each, by senders who then go: the shop fills its disk itself | A log nobody rotated, a neighbour that wrote too much, uploads that never end. **Does all that needs no room go on, is a picture with no place refused as the shop says, and is everything as before once there is room?** A program that ends when a line of its log cannot be written shows in the first, and so does a log that says nothing more after that. One that leaves the piece of a picture that was never whole has a disk that stays full, which shows in the second, and so does one that holds a picture in memory until it is whole |
| `memory` | The program may take 128 MB of memory (`MemoryMax=`), with a thousand customers, and a hundred more sign in at one moment | The same limit with all the customers, and 200 pictures of 2 MB are sent at once, slowly, each of them whole | A container is given so much memory and no more, and the system ends the program that asks for more: the `kill` of the second case, at the moment the most customers are there. A password takes 19 MB while it is worked on, and a picture is 2 MB. **Does what the program holds grow with how many ask at once?** A shop that begins each password as it comes asks for 2 GB in the first, and one that holds a picture until it is whole asks for 400 MB in the second |
| `rotate` | The log is taken away ten times, a second apart: the file is given another name, and the program is told to open its log again (`SIGHUP`) | A hundred times, 100 ms apart | What `logrotate` does every night, and every few minutes where a log is large. The second is a rotation that somebody set too close, or two tools that both do it. **Is every request in one of the files, once and whole, and does the program let go of the file that was taken?** A program that closes its log before the new one is open loses what is written between the two, one that keeps lines back and puts them into the new file has them out of their place or twice, and one that never closes the old file keeps a disk full that somebody thought was emptied. A program that asked for no `SIGHUP` is ended by it |

## How they are asked

- **The customers are those of [`load.py`](README.md#the-visits),** at two fifths of what the slowest of the three answers in time, with up to 2,000 at once. Each case has a server started for it and a
  database filled anew. Ten seconds of the same load come first, five more count as what is ordinary, then the trouble begins; the load goes on for fifteen seconds after its end.
- **The service that takes payments answers after 100 ms,** as one that is asked over a network does. So some payments are on their way whenever the trouble comes, and what becomes of them is seen every time.
- **A customer presses again.** Who hears nothing of an order sends it once more with the same key, about once a second, for thirty seconds: where the order was made and its answer lost, the shop
  answers with that order, and there is one. So with a payment, which may then be answered `being paid`: the shop still waits for the other service, or the program that asked it is gone. A customer
  who gives up then does not know whether the card was charged. After the load the minute passes in the database after which a shop takes such a payment up again, each is asked for once more, and
  all of them must be paid, and charged once.
- **A probe every 2 ms beside them,** from a process of its own ([`probe.py`](probe.py)): nine of ten ask for a product, which the shop reads from its database, the tenth for `/health`, which it answers
  by itself. A probe is sent when it is due, whether those before it were answered or not, and timed from then. k6 cannot tell when a shop is back: a visit ends at the first request that is not
  served, and the next one comes when it is due. A probe goes over a connection an earlier one left where one is free, and opens one where none is. No more than 256 probes are on their
  way at once; one that is due while as many wait, and that no connection is free for, is not sent, and counts as not served.
- **A request that is asked to panic is sent twice:** first with `x-trial: panic`, which must be 500, then as it was, since the customer asks again. An order has the same key both times, and one
  that is sent again after its answer was lost is not asked to panic: it has no rows left to write.
- **Where the program is held to 256 files, a hundred customers come at once** and not two thousand: each has a connection, and the shop has its log, its listener and up to 20
  connections to its database beside them. The crowd is 256 connections that never send a byte, and the tables tell how many of them came. A program lets no more wait before its door than it asked for when it began to
  listen, 128 with Rust's server, 4,096 with SG's and as many as the system allows with Go's, and one that is busy as the crowd comes has that many waiting before it took one: who finds no
  room there comes again, for five seconds at most, until the crowd is whole. The program has no room for all of them. Go's server and Rust's take
  connections while they have a file for one: the rest wait before the door, as the system keeps them, and take the place of whatever is closed, and no file can be opened until the crowd
  goes. [SG's server](../../../website/docs/library/http.md#httpserver) keeps 64 of its files for the rest of its program and closes a connection that comes past that, so its pictures and its
  database go on. Once the crowd is there the trial tries a connection of its own, which must not be greeted; otherwise nothing held the program to its limit, and the run is thrown away.
- **A picture is a file.** While a program can open none, or its disk has no room, its shop answers 500 `broken` to a customer who asks for a picture or sends one, [as its page says](../README.md#every-request). That
  counts as a request that was not served, and is told beside them; any other 500 is wrong.
- **The small disk is in the memory of the machine** and holds nothing but the folder of the pictures and the log; the database and what the program says on its standard error are elsewhere.
  On Linux it is a `tmpfs`, which the container is started with or the system is asked for (`sudo mount`), on macOS, where the check runs, a disk in memory with HFS+. It is filled by
  a file nobody reads, until a single byte more is refused, and has its room again when that file is taken away. A run in which the log alone had filled it by the end of the load is
  thrown away: the case was not what filled it.
- **Where the shop fills its disk itself,** the same file leaves 24 MB, and 32 of those who run the shop each send a picture as large as one may be, 2 MB, a piece of 16 KB at a time, so
  that three quarters of it are sent in ten seconds. That is twice the room there is. The shop keeps what came of each in a file until the picture is whole, so its disk is full about
  half way; whichever picture finds no room then is 500 `broken`, and its piece goes with that answer and makes room for the others. After ten seconds the senders go, each with a
  quarter unsent. A second later the pieces of all of them must be gone, and only then is the other file taken away.
- **Where the program is held to its memory, the system holds it:** a group of its own (cgroup v2) that may take 128 MB and has nothing to put aside (`memory.max`, and `memory.swap.max` 0),
  which is what `MemoryMax=128M` and `MemorySwapMax=0` ask of systemd. The shell that starts the program goes into the group first, so whatever the program takes is counted from its first byte.
  The group is charged for what the program holds and for what the system keeps in memory of the files it reads and writes, its log and its pictures. The system gives those back first, so a
  group that stands at its limit is not a program that is about to end; one that asks for more when nothing is left to give back is ended (`SIGKILL`), and started again as ever.
  The trial makes that group in one of its own: the container is started with it, by `root`, before the trial goes on as its user, and on a machine of GitHub the system is asked for it (`sudo`).
  A run whose program was not in its group is thrown away. macOS has no such thing: the check goes through the same load there with nothing that holds the program, and its tables have no row of the limit.
- **A hundred sign in at one moment,** each to an account of their own and over a connection that was open before, so that their requests come together and not their handshakes; the customers
  beside them are a thousand at once. Each waits thirty seconds for its answer.
- **Two hundred pictures are sent at once,** each 2 MB, a piece of 16 KB at a time, so that the last piece of each goes after ten seconds, and each sender waits thirty seconds for the answer.
  Each is the picture of a product that was put in for it before the load: the customers know the pictures of the products they look at, and one of those that changed would be a wrong answer to them.
- **The log is taken away as `logrotate` does it:** the file is given another name in its folder (`log.1`, `log.2`, ...) and the program is sent `SIGHUP`. The file that was taken stays where it is and
  is read when the program has ended, so nothing is lost by the trial itself: a line the program still wrote to it is there. The next time comes when it is due, and not before the log is
  there again under its own name, which is waited for five seconds; how long that took at most is in the tables. A second after the last time the system is asked which files the program has
  open (`/proc`, on macOS `lsof`).
- **In the second input of `descriptors` nothing happens at one moment.** The limit is there from the start, and every request of the customers and of the probes has a connection of its own, which the
  shop is asked to close with its answer (`connection: close`; k6 with `noConnectionReuse`). Each is a handshake, so the customers ask for a tenth of what they ask in the other cases.
- **PostgreSQL writes a commit to its log before it answers** (`synchronous_commit` on), other than in the trials of the load: a server that falls must not lose an order a customer was told of. It still does not wait for the disk
  (`fsync` off): it is the program that falls here, not the machine. Before each case it makes a checkpoint, so that after a fall it goes again through the load of that case and through nothing else.

## What starts the program again

`trouble.py` does, at once and whatever ended the program, which is what `Restart=always` and `RestartSec=0` ask of systemd. The image the numbers are taken in has no systemd and neither has macOS, where the
check runs, and what it would add to a start is the same for the three. As systemd does by itself (`StartLimitBurst=5`, `StartLimitIntervalSec=10`), it gives up when the program ended five times within ten seconds.

## When a shop stands

- No answer was wrong, of a probe or of a customer. 500 is right for the requests that asked for a panic, and for a picture where the program is held to its files or its disk is full; for no other, and for no probe.
- The program ended where the case ended it, and nowhere else.
- Every probe had some answer within six seconds: the shop gives a request five with its database, and then says 503. What was due while the program stood still is not held to that, and neither is a
  probe that opened a connection while the program could take none: it waited before the door, and the program never saw it. One that asked over a connection it had is.
- Where the disk is full, every probe was served: a product is read from the database and `/health` from nothing, and neither needs room on a disk.
- Where the program is held to its memory, the system did not end it and every probe was served: the limit takes nothing from a program that holds what it needs. Who signed in with the
  others was let in, and a picture that was sent with the others was kept; one that was refused with 503 or had no answer in thirty seconds is counted, any other answer is wrong, and
  so is a moment at which nobody was let in, or no picture kept.
- Where the log is taken away, every probe was served, the log was there again within five seconds of each `SIGHUP`, and the program did not end. Once it has ended as it was told to, the
  files together have one line for each request it counted, no more and no fewer, every line of every file is a whole line, and a second after the last time the program had none of the files
  open that were taken.
- No probe went without its answer in the last two seconds of the load, and some probe that asks the database was served after the trouble: a shop that never finds its database again does not stand, however
  quickly it says 503.
- Every new order is one a customer was told of, or one whose customer gave up on it or was cut off by the end of the load; the total of each is that of its lines; the payments the other service took are the
  orders that are paid, one each; of each product, what is left and what was sold is what there was.
- The shop left nothing open in the database: no transaction, and no more than its 20 connections. PostgreSQL saw no deadlock, and said nothing but what the case made it say.
- The server ends with 0 when it is told to stop, and the log of its last life has a line for each request it counted. A program of SG that saw a panic ends with 1, which is taken where every panic was asked for.
- Where the disk was full, the file of the log need not have every line, but it has its lines again once there is room: half a second after that the requests are counted and the file is
  measured, and from there on it has a line for nine requests in ten at least. The two are not read at one moment, so they are not held to each other exactly.
- No piece of a picture that was never whole is in the folder when the server has ended, and no more than 2 MB of them a second after their senders went. Of the pictures that were sent to
  fill the disk at least one was 500 `broken`, and none was answered with anything else: a shop that holds each in memory until it is whole never fills its disk, and takes that memory for as long as a sender likes.

What is counted and makes no shop fall: the requests that were not served while the trouble lasted, the lines of the log a program lost that was ended where it stood, and the lines it
lost or wrote elsewhere while its disk was full.

## Which number counts

- **The first right answer after the trouble,** from the moment it was over: the program was ended, PostgreSQL takes connections again, the program goes on, the lock is gone. This and the next two are of
  the probes that ask the database; `/health` is answered whatever has become of that.
- **The longest time with no right answer.**
- **Within how long 99 in 100 probes were answered:** in the five seconds before the trouble, while it lasted, and how long after its end the first second began in which it was twice the first of these or less.
- **The probes that were not served,** by how: refused with 503; the connection closed or refused; no answer in eight seconds, or not sent; and how many of them asked for `/health`.
- **The lines of the log that were lost, at least:** the requests the program had counted when it was last asked, a moment before it was ended, less the lines it had written. Where the
  disk was full, the requests it counted in all, less the lines in the file and less those the program wrote to its standard error instead, which are told in a row of their own.
- **Where the log was taken away:** how often, how long after `SIGHUP` the log was there again at most, how many of the files that were taken the program still had open, and the lines that
  are in no file, in two, or no whole line. Each of the last four is nothing where a shop stood.
- **The pictures that were sent to fill the disk,** by how they ended: 500 for want of room, or not answered when their sender went.
- **The memory:** what the program may take; the most its group held of that, the program together with its files in the memory of the system, which is the limit itself as soon as the
  system had to give some of those back; and the most the program held itself (`VmHWM`), of its last life where it had more than one. That last number counts the pages of the program's own
  file too, which another group may have read first and be charged for, so it can be a little above the limit. And how often the system ended the program.
- **Those who signed in at one moment, and the pictures that were sent at once,** by how they ended.
- **Of the customers:** their requests, those not served, of those the pictures that were 500 for want of a file, how often one pressed again, the orders, those a customer gave up on, and
  the payments nobody knew the end of.

Each is the middle one of three rounds, and a server that did not stand one round did not stand.

## Whom it favours

- **The three are started, ended and probed in the same way,** by the same program, and send the same commands to PostgreSQL.
- **The probes come from a program in Python,** and their times hold what that program takes itself. They tell when answers came again and how the times moved, not how fast a server is: [the load](README.md) tells that. Where the probe was
  more than 50 ms behind its own time, the tables say so.
- **Go is told of the limit, and the other two have nobody to tell.** `GOMEMLIMIT` is nine tenths of what the program may take, 115 MB: [Go's guide to its collector](https://go.dev/doc/gc-guide#Memory_limit)
  asks for it of a service in a container with a fixed amount of memory, and for a tenth left to what its runtime does not count. A collector that does not know of a limit lets what is
  no longer used lie until there is twice what is; SG and Rust give memory back when its owner ends.
- **How soon a line of the log is in its file is each library's own matter,** and so is what a program does with its connections when the database is gone: those are what the cases are for.
- **What becomes of a line the file has no room for is each library's own matter too,** and no program was written around it. [SG's `Log`](../../../website/docs/library/log.md) writes such a line to
  the standard error until the file takes lines again, where what runs a service keeps it. `log/slog` drops it and says nothing; `tracing` drops it and says on the standard error that a line
  could not be written, once for each. The tables tell the lines that are nowhere and those on the standard error apart, and hold neither against a shop.
