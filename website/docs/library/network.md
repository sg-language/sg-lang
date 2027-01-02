---
title: The network
description: TcpListener and TcpStream, UnixListener and UnixStream for sockets of the machine, UdpSocket for datagrams, SocketAddress and IpNetwork, and the wait for a socket a library of C keeps.
sidebar_position: 12
---

# The network

`TcpListener` takes connections at a port and `TcpStream` is one connection, a stream of bytes that is read and written.
`UnixListener` and `UnixStream` are the same at a path of the machine, for a server that nothing reaches over
the network. `UdpSocket` sends and receives datagrams, each a message of its own, `SocketAddress` is where a
socket is, and `IpNetwork` a network of addresses. `SystemSocket` waits for a socket that a library of C keeps.
The four types of a connection are built into the language; `UdpSocket`, `Received`, `SocketAddress`,
`IpNetwork`, `SystemSocket` and `SocketReady` are written in SG in `std.net`, inside the module `std`.

A socket has no `close`: it is closed where it ends, as a file is. Each call gives a `Result` with an `IoError`;
those of the network are `ConnectionRefused`, `ConnectionReset`, `AddressInUse`, `AddressNotAvailable`,
`HostNotFound`, `MessageTooLong` and `LineTooLong` (see [`IoError`](./files.md#ioerror)). Nothing is kept in a
buffer of the program's: a `writeBytes` gives all its bytes to the system before it returns.

## `TcpListener`

| Signature | What it does |
|---|---|
| `Result<TcpListener, IoError> TcpListener.bind(read string address)` | Listens at `host:port`: a number (`"127.0.0.1:8080"`, `"[::1]:8080"`), `localhost`, or no host (`":8080"`) for every address of the machine; port 0 lets the system choose |
| `Result<TcpStream, IoError> accept(read this)` | Waits for the next connection and gives it |
| `int port(read this)` | The port it listens at, the one the system chose for port 0 |
| `acceptAsync(read this)` | In an async function, awaited: what `accept` gives, with a token that may come last |

A listener is reached through `read`, so several tasks take connections from one `shared` listener. `bind` looks
no name up, so it never waits and has no async version; a name, or a text that is not `host:port`, is
`HostNotFound`. `[::]:8080` takes the connections of v4 too, on every system, and gives such a peer as
`127.0.0.1:port`.

The connections that nobody has taken yet wait in a queue of the system, which is as long as the system lets it
be: 4,096 on Linux unless `net.core.somaxconn` says another number, 128 on macOS (`kern.ipc.somaxconn`). Linux
lets go of one past the end without a word, and its client asks again a second later. A server that thousands of
clients may call in the same moment needs a larger number there; nothing is set in the program.

## `TcpStream`

| Signature | What it does |
|---|---|
| `Result<TcpStream, IoError> TcpStream.connect(read string address)` | Connects to `host:port`; a name is looked up and each of its addresses tried in turn |
| `Result<nint, IoError> readBytes(ref this, ref byte[] buffer)` | What has come, at most what the buffer holds: how many bytes, 0 once the other side has closed its sending |
| `Result<void, IoError> writeBytes(read this, read byte[] bytes)` | Sends all the bytes |
| `Result<void, IoError> writePieces(read this, read List<read byte[]> pieces)` | Sends the pieces one after another, in as few calls of the system as it can (`writev`) |
| `StreamReader reader(read this)`, `reader(read this, nint limit)` | A reader of what comes, with a block of its own: `readLine`, `lines()`, `readText` and the rest of a [`StreamReader`](./files.md#streamreader) |
| `Result<void, IoError> closeSending(read this)` | Closes the side that sends: the other side reads the end, and this one still reads |
| `StreamHalves split(this)` | Gives the connection up as [its two halves](#both-ways-at-once), one that reads and one that writes, each for a task of its own |
| `Result<void, IoError> setNoDelay(read this, bool on)` | Whether a small send goes out at once (`TCP_NODELAY`), as on every connection when it is made; `false` asks for Nagle's wait |
| `Result<void, IoError> setKeepAlive(read this, Duration? idle)` | After `idle` with no byte either way, the system asks whether the other side is still there, and again as often; `null` turns it off |
| `SocketAddress localAddress(read this)` | The address of this side |
| `Result<SocketAddress, IoError> remoteAddress(read this)` | The address of the other side; once it has broken the connection off, `ConnectionReset` on macOS and Windows, which no longer know it |

In an async function, awaited, each with a token that may come last:

| Signature | What it does |
|---|---|
| `TcpStream.connectAsync(read string address)` | What `connect` gives |
| `readBytesAsync(ref this, ref byte[] buffer)`, `writeBytesAsync(read this, read byte[] bytes)`, `writePiecesAsync(read this, read List<read byte[]> pieces)` | What `readBytes`, `writeBytes` and `writePieces` give |
| `writeFromAsync(ref this, ref IAsyncReader source, long? length = null)` | Sends all that `source` has, or exactly `length` bytes of it ([From one stream to another](./files.md#from-one-stream-to-another)). A file is sent by the system itself on Linux and macOS |

A stream is read through `ref`, since what comes is taken from it, and written through `read`, so that it sends
while its reader borrows it. The reader holds that borrow, so a `readBytes` while the reader is still used is an
error of the compiler. A line or a text the reader reads that is longer than 64 KB, or than the `limit` given,
is `LineTooLong`, and so is every read after it. The block of the reader takes 4 KB, and grows to 16 KB on a
connection that much comes to at once; it grows past that only for a line or a text that needs it. Neither
`writeBytes` nor `reader()` goes through a `shared` stream or one inside a `shared` value, which several tasks
may own: [`split()`](#both-ways-at-once) gives one task the reading and another the writing, and tasks that all
have something to say send it over a `Channel` to the one that writes. A function that is lent the stream with
`read` is not told who owns it, so there the program sees to it that one task writes at a time. A write after
`closeSending()` is `ConnectionReset`, as is one after the other side has gone; a second `closeSending()` does
nothing. `setKeepAlive` rounds the time up to whole seconds, and a time of none is `InvalidInput`.
`closeSending`, `setNoDelay`, `setKeepAlive` and the two addresses wait for nothing, so an async function calls
them as they are.

A connection is a stream of bytes as a file is, so it has [the contracts of a stream](./files.md#the-contracts-of-a-stream):
it goes where a `ref IReader`, a `ref IWriter`, a `ref IAsyncReader`, a `ref IAsyncWriter` or a `ref IStream`
is asked for, and `new conn` where an owner of one is. `IStream` is all four with `writePieces` and
`closeSending`, a stream read and written both ways, and is what an [`HttpConnection`](./http.md#httpconnection) serves. Its names are those of every stream; `receive` and `send` are a datagram's
([`UdpSocket`](#udpsocket)), whose messages come whole. Through `IWriter` a connection has a `flush`, which has
nothing to send on, and a `close`, which ends it and never fails; a connection owned as an `IWriter*` is closed
before it ends, as every writer behind the contract is, and a `TcpStream` of its own still ends by itself.

```sg
Result<void, IoError> main() {
    var listener = try TcpListener.bind("127.0.0.1:0")
    var address = $"127.0.0.1:{listener.port()}".toString()
    var client = try TcpStream.connect(address)
    var server = try listener.accept()
    print(try client.remoteAddress() == server.localAddress())
    try client.writeBytes("ping\n".asBytes())
    try client.writeBytes("pong\n".asBytes())
    try client.closeSending()
    var reader = server.reader()
    var line = ""
    while try reader.readLine(ref line) {
        try server.writeBytes($"got {line}\n".toString().asBytes())
    }
    try server.closeSending()
    var buffer = byte[64](0)
    nint got = 0
    while true {
        var n = try client.readBytes(ref buffer[got..])
        if n == 0 {
            break
        }
        got += n
    }
    print(string.fromUtf8(buffer[..got]) ?? "not text")
    return Ok()
}
```

It prints:

```text
true
got ping
got pong
```

The connection is made before the listener accepts it: the system keeps it until `accept` takes it. The
client closes its side after two lines, so the server's reader reads the end; the server answers each line and
closes its own side, which the client's `readBytes` reads as 0.

The same work the async way: each wait gives the thread to another task, and `echo` runs while `run` connects.

```sg
async Result<void, IoError> echo(TcpListener listener) {
    var conn = try await listener.acceptAsync()
    var buffer = byte[64](0)
    while true {
        var n = try await conn.readBytesAsync(ref buffer)
        if n == 0 {
            return Ok()
        }
        try await conn.writeBytesAsync(buffer[..n])
    }
}

async Result<void, IoError> run() {
    var listener = try TcpListener.bind("127.0.0.1:0")
    var address = $"127.0.0.1:{listener.port()}".toString()
    var server = echo(listener)
    var conn = try await TcpStream.connectAsync(address)
    try await conn.writeBytesAsync("echo".asBytes())
    try conn.closeSending()
    var reader = conn.reader()
    print(try await reader.readTextAsync())
    try await server
    return Ok()
}

void main() {
    if run().wait() is Error(e) {
        print($"run: {e}")
    }
}
```

It prints:

```text
echo
```

### Both ways at once

One task has a connection, so it reads or it writes. A proxy, a chat and whatever answers before the question has
ended do both at once: `split()` gives the connection up as a `StreamHalves`, whose two fields go to two tasks.

| Field | What it is |
|---|---|
| `IReadHalf* reader` | The half that reads: an [`IReader`](./files.md#the-contracts-of-a-stream) and an `IAsyncReader` |
| `IWriteHalf* writer` | The half that writes: an `IWriter` and an `IAsyncWriter`, with `writePieces` and `writePiecesAsync` |

Each half has one owner, so two tasks that read the same connection are an error of the compiler. Closing the
writing half says to the other side that no more comes, as `closeSending()` does, and the reading half still reads;
the connection is closed when both have ended. A writing half in a variable or a parameter is closed before it ends,
as every writer behind a contract is. One that ends without it, because its function ended with an error, or because
it was never taken out of the `StreamHalves`, says to the other side that no more comes all the same. The halves are
not put together again: what is asked of the connection itself, its addresses and options, is asked before `split()`.

A [`TlsStream`](./tls.md) over a connection is split the same way.

```sg
// Carries what comes on one connection to another, one way.
async Result<void, IoError> carry(IReadHalf* from, IWriteHalf* to) {
    try await to.writeFromAsync(ref from)
    return await to.closeAsync()
}

// Stands between a visitor and a service, and carries both ways at once.
async Result<void, IoError> tunnel(TcpListener listener, string service) {
    var visitor = (try await listener.acceptAsync()).split()
    var other = (try await TcpStream.connectAsync(service)).split()
    var asks = carry(visitor.reader, other.writer)
    var answers = carry(other.reader, visitor.writer)
    try await asks
    return await answers
}

// The service: answers with how many bytes it was sent, once it has read them all.
async Result<void, IoError> count(TcpListener listener) {
    var conn = try await listener.acceptAsync()
    var buffer = byte[1024]
    nint total = 0
    while true {
        var n = try await conn.readBytesAsync(ref buffer)
        if n == 0 {
            break
        }
        total += n
    }
    return await conn.writeBytesAsync($"{total} bytes".toString().asBytes())
}

async Result<void, IoError> main() {
    var inside = try TcpListener.bind("127.0.0.1:0")
    var outside = try TcpListener.bind("127.0.0.1:0")
    var service = $"127.0.0.1:{inside.port()}".toString()
    var address = $"127.0.0.1:{outside.port()}".toString()
    var counting = count(inside)
    var carried = tunnel(outside, service)
    var conn = try await TcpStream.connectAsync(address)
    try await conn.writeBytesAsync("through the tunnel".asBytes())
    try conn.closeSending()
    var reader = conn.reader()
    print(try await reader.readTextAsync())
    try await counting
    return await carried
}
```

It prints:

```text
18 bytes
```

## `UnixListener`

| Signature | What it does |
|---|---|
| `Result<UnixListener, IoError> UnixListener.bind(read string path)` | Listens at a path of the machine, where it makes the file of the socket |
| `Result<UnixStream, IoError> accept(read this)` | Waits for the next connection and gives it |
| `acceptAsync(read this)` | In an async function, awaited: what `accept` gives, with a token that may come last |

The listener takes its file away where it ends, if it is still the one it made, so the path can be bound
again; a file there already is `AddressInUse`. A path longer than the system's address holds (103 bytes on
macOS, 107 on Linux and Windows) is `TooLong`. Windows has these sockets since Windows 10 1803.

## `UnixStream`

| Signature | What it does |
|---|---|
| `Result<UnixStream, IoError> UnixStream.connect(read string path)` | Connects to the path a `UnixListener` listens at |
| `Result<nint, IoError> readBytes(ref this, ref byte[] buffer)` | What has come, as for a `TcpStream` |
| `Result<void, IoError> writeBytes(read this, read byte[] bytes)` | Sends all the bytes |
| `Result<void, IoError> writePieces(read this, read List<read byte[]> pieces)` | Sends the pieces one after another |
| `StreamReader reader(read this)`, `reader(read this, nint limit)` | A reader of what comes |
| `Result<void, IoError> closeSending(read this)` | Closes the side that sends |
| `StreamHalves split(this)` | Gives the connection up as [its two halves](#both-ways-at-once), one that reads and one that writes |
| `UnixStream.connectAsync(read string path)` | In an async function, awaited: what `connect` gives |
| `readBytesAsync(ref this, ref byte[] buffer)`, `writeBytesAsync(read this, read byte[] bytes)`, `writePiecesAsync(read this, read List<read byte[]> pieces)` | In an async function, awaited: what `readBytes`, `writeBytes` and `writePieces` give |
| `writeFromAsync(ref this, ref IAsyncReader source, long? length = null)` | In an async function, awaited: sends what `source` has, as for a `TcpStream` |

A `UnixStream` is read and written as a [`TcpStream`](#tcpstream) is, and has the same contracts, but has no address of the
network and no option of TCP. A connect never waits for room: a full listener, and a file that is not a socket,
refuse at once, and a path where nothing is is `NotFound`.

```sg
Result<void, IoError> talk(read string path) {
    var listener = try UnixListener.bind(path)
    var client = try UnixStream.connect(path)
    var server = try listener.accept()
    try client.writeBytes("hello".asBytes())
    try client.closeSending()
    var reader = server.reader()
    print(try reader.readText())
    print(File.info(path) is Ok(_))
    return Ok()
}

Result<void, IoError> main() {
    var folder = try Directory.createTemp()
    var path = Path.join(folder, "app.sock")
    try talk(path)
    print(File.info(path) is Ok(_))
    try Directory.deleteAll(folder)
    return Ok()
}
```

It prints:

```text
hello
true
false
```

## `UdpSocket`

A datagram is one message: each `sendTo` sends one, which comes whole or not at all, and each `receiveFrom`
takes one. Nothing is kept in order or sent again.

| Signature | What it does |
|---|---|
| `Result<UdpSocket, IoError> UdpSocket.bind(read string address)` | A socket at `host:port`, as `TcpListener.bind` takes it |
| `Result<void, IoError> sendTo(read this, read byte[] bytes, SocketAddress to)` | Sends the datagram whole; one too long to be one message is `MessageTooLong`, and nothing of it is sent |
| `Result<Received, IoError> receiveFrom(read this, ref byte[] buffer)` | The next datagram into the buffer, with who sent it; one longer than the buffer is `MessageTooLong`, and is gone |
| `Result<void, IoError> connect(read this, SocketAddress to)` | Sends to `to` and receives only from it from now on; it never waits |
| `Result<void, IoError> send(read this, read byte[] bytes)` | `sendTo` the address of `connect` |
| `Result<nint, IoError> receive(read this, ref byte[] buffer)` | `receiveFrom` the address of `connect`: how many bytes came |
| `Result<Received, IoError> peekFrom(read this, ref byte[] buffer)`, `Result<nint, IoError> peek(read this, ref byte[] buffer)` | As `receiveFrom` and `receive`, but the datagram stays in the socket for the next receive |
| `int port(read this)` | The port it is bound to |
| `SocketAddress localAddress(read this)` | The address it is bound to: `0.0.0.0:5353` when it was bound to every address |
| `SocketAddress? remoteAddress(read this)` | The address `connect` gave it, or `null` |
| `long handle(read this)` | The socket of the system, for a function of C; the `UdpSocket` still owns it |
| `Result<UdpSocket, IoError> UdpSocket.fromHandle(long handle)` | A datagram socket a function of C made, taken as this program's own, written inside `unsafe`; one that is not a datagram socket is `InvalidInput`, and stays open |
| `sendToAsync`, `receiveFromAsync`, `sendAsync`, `receiveAsync`, `peekFromAsync`, `peekAsync` | In an async function, awaited, with a token that may come last |

`Received` has `count`, how many bytes the datagram put into the buffer, and `from`, the `SocketAddress` of
who sent it. Every method goes through `read`, so a `shared` socket serves several tasks at once. Once a socket
is connected, a `send` or a `receive` may say `ConnectionRefused` when nobody listens at the other end. A buffer
as long as the longest message the program takes keeps `MessageTooLong` away; a buffer with no room at all takes
only a datagram of no bytes. Broadcast, the time to live, the sizes of the buffers, a shared port and multicast are
in [`UdpOptions` and `Multicast`](./netoptions.md).

## `SystemSocket`

A library of C that keeps its own socket, libpq, libcurl's multi interface, c-ares, libssh2, reads and writes it
itself and says which way it waits. An async function waits for that without holding its thread, as here for
the number of a `UdpSocket` in the place of a library's:

```sg
async Result<void, IoError> main() {
    var socket = try UdpSocket.bind("127.0.0.1:0")
    var handle = socket.handle()
    print(try await SystemSocket.waitAsync(handle, SocketReady.Either))
    var sender = try UdpSocket.bind("127.0.0.1:0")
    try await sender.sendToAsync("hi".asBytes(), socket.localAddress())
    print(try await SystemSocket.waitAsync(handle, SocketReady.Read))
    print(try await SystemSocket.waitAsync(handle, SocketReady.Either))
    return Ok()
}
```

```text
Write
Read
Either
```

A driver over libpq waits so for the answer of a command, `PQsocket(conn)` its handle, and calls
`PQconsumeInput` each time the socket is ready, until `PQisBusy` says the answer has come.

| Signature | What it does |
|---|---|
| `SystemSocket.waitAsync(long handle, SocketReady wanted)` | In an async function, awaited, with a token that may come last: waits until the socket is ready the way `wanted` asks, and gives a `Result<SocketReady, IoError>`, the way it is ready |

`SocketReady` is `Read`, `Write` or `Either`. Asked, `Either` waits for the first of the two ways; given back, it
says both are ready. To be read is bytes to read, the other side's close or a failure, which the next call of the
library meets; to be written is room to write, or a failure. The socket is asked as it is now, so one ready
already gives at once, whatever came before: the library may have left bytes it did not read. The handle is a
`long`, as `handle()` gives one: a descriptor on Linux and macOS, a `SOCKET` on Windows. Nothing is held of it
after the call, and a wait for the number of a socket that `std` owns does not harm it, so the call needs no
`unsafe`. A number that is not open, or on Windows not a socket, is the error of the system; a cancel ends the
wait at once. Cancel a wait before the library closes its socket: after the close it may go on until it is
cancelled.

## `SocketAddress`

| Signature | What it does |
|---|---|
| `Result<SocketAddress, IoError> SocketAddress.parse(read string text)` | An address written as a number with its port, `1.2.3.4:53` or `[::1]:53`; anything else is `InvalidInput` |
| `Result<List<SocketAddress>, IoError> SocketAddress.lookup(read string address)` | The addresses of `host:port`, the host looked up by name, in the order the system gives them; `HostNotFound` when it has none |
| `SocketAddress.lookupAsync(read string address)` | In an async function, awaited: what `lookup` gives, with a token that may come last |
| `int port(read this)` | The port, 0 to 65535 |
| `string host(read this)` | The host alone, without the port or brackets: `1.2.3.4`, `::1`, `fe80::1%3` |
| `bool isV6(read this)` | Whether the host is a v6 address |
| `List<byte> hostBytes(read this)` | The bytes of the host, first byte first: 4 for v4, 16 for v6 |
| `uint scope(read this)` | The zone of a v6 host, the number of the interface it is reached through; 0 for none and for v4 |

A `SocketAddress` is `ICopyable`, `IEquatable` and `IHashable`, and prints as `parse` reads it, as RFC 5952 asks.
A field of one is written into every format as that text, and read back by `parse` ([Reading a value from a
format](encoding.md#reading-a-value-from-a-format)); a text that is no address is `InvalidText`. A v6 host may
name its zone, by number or by the name of an interface of the machine (`[fe80::1%en0]:53`), and is printed by
its number; two zones are two addresses. `[::ffff:1.2.3.4]:53` is not `1.2.3.4:53`, though it reaches the same
host. `lookup` holds the thread while the name is looked up; `lookupAsync` looks it up on a thread of its own.

```sg
Result<void, IoError> main() {
    var server = try UdpSocket.bind("127.0.0.1:0")
    var client = try UdpSocket.bind("127.0.0.1:0")
    try client.sendTo("hello".asBytes(), server.localAddress())
    var buffer = byte[1500](0)
    var got = try server.receiveFrom(ref buffer)
    print($"{got.count} bytes, from the client: {got.from == client.localAddress()}")
    try server.sendTo(buffer[..got.count], got.from)
    try client.connect(server.localAddress())
    var n = try client.receive(ref buffer)
    print(string.fromUtf8(buffer[..n]) ?? "not text")
    var parsed = try SocketAddress.parse("[::1]:53")
    print($"{parsed} {parsed.host()} {parsed.port()} {parsed.isV6()} {parsed.hostBytes().length()}")
    return Ok()
}
```

It prints:

```text
5 bytes, from the client: true
hello
[::1]:53 ::1 53 true 16
```

## `IpNetwork`

A network of addresses, as .NET's `IPNetwork`: an address and how many of its first bits name the network,
`10.0.0.0/8`, `2001:db8::/32`. A server that takes the client a proxy names takes it from the proxies named
so.

| Signature | What it does |
|---|---|
| `Result<IpNetwork, IoError> IpNetwork.parse(read string text)` | A network written `address/bits`, or an address alone, the network of it alone: `10.0.0.0/8`, `192.168.1.5` (`/32`), `2001:db8::/32`, `::1` (`/128`). The bits of the address past the first `bits` are 0, so `10.0.0.1/8` is not one; anything else, a port, brackets and a zone among it, is `InvalidInput` |
| `bool contains(read this, SocketAddress address)` | Whether the host of `address` is in the network; its port and zone are not looked at. A v4 address in a v6 one (`::ffff:1.2.3.4`) is the v4 address it is, as a socket gives it |
| `int prefixLength(read this)` | How many of the first bits of an address name the network |

An `IpNetwork` is `ICopyable`, `IEquatable` and `IHashable`, and prints as `parse` reads it, with its bits.

```sg
Result<void, IoError> main() {
    var office = try IpNetwork.parse("10.20.0.0/16")
    var client = try SocketAddress.parse("10.20.3.4:51000")
    print($"{office} holds {client}: {office.contains(client)}")
    print($"{try IpNetwork.parse("2001:db8::/32")} {try IpNetwork.parse("192.168.1.5")}")
    print($"{IpNetwork.parse("10.0.0.1/8") is Error(_)}")
    return Ok()
}
```

It prints:

```text
10.20.0.0/16 holds 10.20.3.4:51000: true
2001:db8::/32 192.168.1.5/32
true
```

## How it waits

In the interpreter a socket that is not ready gives the turn to another task, and when none can run the
scheduler waits for the sockets with `poll`. Compiled, a call without `Async` waits in the system, and an async
one on the loop of the network (epoll on Linux, kqueue on macOS, the driver under the sockets on an I/O
completion port on Windows), which a thread of the pool with nothing to do waits on. A task that computes keeps its
thread, and what comes for the other connections of that thread is taken by one that is free, on Linux as soon as it
comes if the program computes much, else within about a millisecond. A task that never has to wait, as one that
receives a long upload as fast as it comes, lets the others go on after about a tenth of a millisecond, and one
that sends after about a millisecond. One that takes datagrams from a socket that always has more keeps its thread,
and other threads take what waits; on a machine with one processor it lets the others go on after a millisecond.
`SystemSocket.waitAsync` asks the system for that wait alone; on Windows, where the driver answers one question
for a socket at a time, it shares the question out for the socket with every other wait for it. A cancel ends a
wait at once and loses nothing that came.

On Linux an async call on a `TcpStream` or a `UnixStream`, and `SystemSocket.waitAsync`, goes through io_uring
where the kernel is 6.0 or later and allows it: one call of the system then serves several connections, which costs
a busy server less of the processor. Elsewhere, as in a container that forbids io_uring (Docker does unless told otherwise), it goes
through epoll, and the program does the same either way. To turn io_uring off:

```console
$ SG_IO_URING=off ./server
```

Any other value is told in one line and passed over.
