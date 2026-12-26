---
title: Compression
description: Deflate, Zlib and Gzip, both ways, at once, as a stream, async, or a piece at a time; ten levels, streams every tool opens, and a limit on what is opened.
sidebar_position: 18
---

# Compression

`Deflate`, `Zlib` and `Gzip` compress bytes and open them again. DEFLATE (RFC 1951) is the compression that
zip archives and PNG images hold; zlib (RFC 1950) puts two bytes before it and an Adler-32 after it, as HTTP's
`deflate` and many file formats do; gzip (RFC 1952) puts a header before it and a CRC-32 and the length after
it, as `.gz` files and HTTP's `gzip` do. They are written in SG
in `std.compression`, inside the module `std`: a program names their types with no `use` line.

The levels go from 0 (stored as it is) to 9 (smallest): each is slower than the one below it and writes less. What
SG writes is opened by `gzip`, by zlib and by every program that reads these formats, and it opens what they write.
The bytes are SG's own, not those another compressor gives: the same data gives the same bytes at a level on every
system, but a test that has to hold in years to come opens what was compressed and compares that, since another
version of SG may compress it into other bytes.

Opening always takes a limit: the most bytes the data may open into. A few kilobytes can open into gigabytes
(a "zip bomb"), so a program that opens what it was sent says how much it is ready to hold, and data that would
open into more is the error `TooLarge`, not memory run out.

| Signature | What it does |
|---|---|
| `List<byte> Gzip.compress(read byte[] data, int level)` | The data compressed at `level`, 0 to 9 |
| `Result<List<byte>, CompressError> Gzip.decompress(read byte[] data, nint limit)` | The data opened, at most `limit` bytes |
| `Compressor Gzip.writer(IWriter* target, int level)` | A writer that compresses what it is given into `target`, any writer it owns |
| `Decompressor Gzip.reader(IReader* source, long limit)` | A reader of what `source` holds, any reader it owns, opened as it is read |
| `AsyncCompressor Gzip.asyncWriter(IAsyncWriter* target, int level)` | The same writer over an async one: [the async sides](#the-async-sides) |
| `AsyncDecompressor Gzip.asyncReader(IAsyncReader* source, long limit)` | The same reader over an async one |
| `Compression Gzip.compression(int level)` | What compresses bytes written to it and keeps them for the program: [a piece at a time](#a-piece-at-a-time) |
| `Decompression Gzip.decompression(long limit)` | What opens bytes the program gives it |

`Zlib` and `Deflate` have the same eight. A level outside 0 to 9 is a panic, one written in the program
as well. 6 is the usual one, 1 the fastest that compresses, and 0 stores
the bytes as they are, in blocks of the format. A limit below 0 is a panic.

```sg
Result<void, CompressError> main() {
    var text = "SG compresses what it is given, and opens it again. ".repeat(50)
    var packed = Gzip.compress(text.asBytes(), 6)
    print($"{text.length()} bytes compress to {packed.length()}")
    var opened = try Gzip.decompress(packed, 1 << 20)
    print((string.fromUtf8(opened) ?? "not text") == text)

    var smallest = Zlib.compress(text.asBytes(), 9)
    var stored = Deflate.compress(text.asBytes(), 0)
    print($"zlib at 9: {smallest.length()}, DEFLATE stored: {stored.length()}")
    return Ok()
}
```

It prints:

```text
2600 bytes compress to 89
true
zlib at 9: 77, DEFLATE stored: 2605
```

A gzip header written by SG holds no name and no time, and 255 for the system that made it, so the same data
gives the same bytes on every machine. When gzip is opened, a name, a comment and extra fields in the header are
read and passed over, and a CRC of the header is checked; several members one after the other (what `cat a.gz
b.gz` makes) open as one.

## Errors

`CompressError` says why data could not be opened:

| Variant | When |
|---|---|
| `Corrupt(long position)` | The data is not what the format says; the position is the byte of the compressed data where the part that is wrong begins (a header, the codes of a block, a code) |
| `Truncated` | The data ends before its stream does |
| `ChecksumMismatch` | It opened, but its CRC-32 (gzip) or Adler-32 (zlib), or its length, is not the one written after it |
| `TooLarge` | It opens into more bytes than the limit |
| `TrailingData` | Bytes follow the end of the stream |
| `Io(IoError error)` | Reading the stream failed, or the text read is not UTF-8 (`InvalidText(position)`, counted in the opened bytes) |

Bytes after the end are an error rather than passed over: they are often a second file glued on, or the sign
of a stream cut and joined wrongly.

```sg
void show(Result<List<byte>, CompressError> result) {
    match result {
        Ok(bytes) => print($"{bytes.length()} bytes")
        Error(cause) => print($"{cause}")
    }
}

void main() {
    var zeros = List<byte>()
    for _ in 0..1000 {
        zeros.addAll(byte[1000])
    }
    var bomb = Gzip.compress(zeros, 9)
    print($"a megabyte of zeros is {bomb.length()} bytes")
    show(Gzip.decompress(bomb, 1000))
    show(Gzip.decompress(bomb, 1_000_000))

    var cut = List<byte>()
    cut.addAll(bomb[..bomb.length() - 4])
    show(Gzip.decompress(cut, 1_000_000))
    bomb[20] ^= 1
    show(Gzip.decompress(bomb, 1_000_000))
}
```

It prints:

```text
a megabyte of zeros is 1003 bytes
the data opens into more bytes than the limit
1000000 bytes
the compressed data ends before its stream does
corrupt compressed data at byte 11
```

## Streams

The writer and the reader take any stream they own: a file, a connection, bytes in memory, another compressor
([the contracts of a stream](./files.md#the-contracts-of-a-stream)). `new` hands one over, as `Gzip.writer(new
(try File.create(path)), 6)` hands over a file; the compressor closes it when it is closed, and the
decompressor lets it go when it ends.

`Compressor` compresses into its writer a piece at a time, and is a writer itself, an `IWriter`, so it goes where
any writer goes:

| Signature | What it does |
|---|---|
| `Result<void, IoError> writeBytes(ref this, read byte[] data)` | Compresses `data`; what is compressed goes to the target as it fills a block |
| `Result<void, IoError> flush(ref this)` | Writes all that was given so far, at a whole byte, and flushes the target |
| `Result<void, IoError> close(this)` | Ends the stream, writes what is left and closes the target |

Like a `StreamWriter`, a local one is closed before it ends (`IClosable`). The bytes are the same however the data is
cut into pieces.

`flush` is zlib's `Z_SYNC_FLUSH`: what was given is compressed, the block is ended, and an
empty stored block (`00 00 FF FF`) brings the stream to a whole byte, so that the reader at the other end opens
every byte given so far before any more come. A protocol of questions and answers flushes after each question.
It costs a few bytes and a little of the ratio each time; a flush with nothing given since the last one adds none.

`Decompressor` reads its reader and gives what it opens with the calls a `StreamReader` has, and is a reader
itself, an `IReader`:

| Signature | What it does |
|---|---|
| `Result<nint, CompressError> readSome(ref this, ref byte[] buffer)` | What is opened next, as much as is ready; 0 at the end |
| `Result<nint, IoError> readBytes(ref this, ref byte[] buffer)` | What is opened next, as `readSome` gives it; 0 at the end. The reading of `IReader` |
| `Result<bool, CompressError> readLine(ref this, ref string line)` | The next line into `line`, without its `\n` or `\r\n`; `false` at the end |
| `Result<string, CompressError> readText(ref this)` | All that is left, as text |

The limit counts every byte the reader opens; the bytes up to it are given, and asking for one more is
`TooLarge`. A limit of `long.MaxValue` is no limit. The end of the stream must be the end of the source too. A
line, and a character of several bytes, is given whole wherever the blocks of the stream end, and a last line
with no `\n` is a line. The reader opens all that has come before it reads more, so a source that gives its
bytes a few at a time, as a connection does, gives them as soon as they open; and when the data is wrong or cut
short, the bytes opened before the error are given first, as zlib gives them, and the error at the next
call, and at every call after it.

`readBytes` is the reading of the contract, where an error is an `IoError`, which is all a reader can say there:
data that is not what the format says, that ends early, whose checksum is not the one written after it, or that
is followed by more bytes is `IoError.InvalidData`; more than the limit is `IoError.TooLong`; and an error of the
reader it opens is that error. `readSome`, `readLine` and `readText` give a `CompressError`, which tells them apart.

```sg
Result<void, IoError> write(read string path) {
    var writer = Gzip.writer(new (try File.create(path)), 6)
    for i in 0..1000 {
        try writer.writeBytes($"event {i}\n".toString().asBytes())
    }
    return writer.close()
}

Result<nint, CompressError> count(StreamReader source) {
    var reader = Gzip.reader(new source, 1 << 20)
    var line = string.withCapacity(32)
    nint lines = 0
    while try reader.readLine(ref line) {
        if lines == 0 {
            print($"the first: {line}")
        }
        lines += 1
    }
    return Ok(lines)
}

Result<void, IoError> main() {
    var path = "events.gz"
    try write(path)
    var info = try File.info(path)
    print($"{info.size} bytes")
    match count(try File.open(path)) {
        Ok(lines) => print($"{lines} lines")
        Error(cause) => print(cause)
    }
    try File.delete(path)
    return Ok()
}
```

It prints:

```text
1983 bytes
the first: event 0
1000 lines
```

After a flush, what the writer wrote opens into all it was given, though the stream goes on; read before the
stream is ended, the bytes come first and then the error that says the stream does not end there:

```sg
void next(ref Decompressor reader, ref string line) {
    match reader.readLine(ref line) {
        Ok(more) => {
            if more {
                print(line)
            } else {
                print("the end")
            }
        }
        Error(cause) => print(cause)
    }
}

Result<void, IoError> main() {
    var path = "live.gz"
    var writer = Gzip.writer(new (try File.create(path)), 6)
    try writer.writeBytes("the first line\n".asBytes())
    try writer.flush()
    var so = try File.readBytes(path)
    var reader = Gzip.reader(new MemoryReader(so), 1 << 20)
    var line = string.withCapacity(32)
    next(ref reader, ref line)
    next(ref reader, ref line)
    try writer.writeBytes("the second line\n".asBytes())
    try writer.close()
    var all = Gzip.reader(new (try File.open(path)), 1 << 20)
    for _ in 0..3 {
        next(ref all, ref line)
    }
    try File.delete(path)
    return Ok()
}
```

It prints:

```text
the first line
the compressed data ends before its stream does
the first line
the second line
the end
```

## Over any reader and any writer

Since a `Decompressor` has [the contract `IReader`](./files.md#the-contracts-of-a-stream) and a `Compressor`
the contract `IWriter`, what reads a file reads a gzip that comes from a file, from a connection, from bytes in
memory, or from another reader that wraps one; and what writes a file writes one compressed.

The gzip of a connection, written to a file, by the `copy` that copies any reader to any writer:

```sg
// Written once for every reader and every writer.
Result<long, IoError> copy(ref IReader source, ref IWriter target) {
    var buffer = byte[4096]
    long total = 0
    while true {
        var got = try source.readBytes(ref buffer)
        if got == 0 {
            try target.flush()
            return Ok(total)
        }
        try target.writeBytes(buffer[0..got])
        total += (long)got
    }
}

// Gives the gzip of a thousand lines to the one connection it takes.
Result<void, IoError> serve(TcpListener listener) {
    var conn = try listener.accept()
    var text = string.withCapacity(16000)
    for i in 0..1000 {
        text.write($"event {i}\n")
    }
    var packed = Gzip.compress(text.asBytes(), 6)
    print($"{packed.length()} bytes sent")
    return conn.writeBytes(packed[..])
}

Result<void, IoError> main() {
    var listener = try TcpListener.bind("127.0.0.1:0")
    var address = $"127.0.0.1:{listener.port()}".toString()
    var server = Task.run(serve, listener)

    var conn = try TcpStream.connect(address)
    var unpacked = Gzip.reader(new conn, 1 << 20)
    var output = try File.create("events.txt")
    var total = try copy(ref unpacked, ref output)
    try output.close()
    try server.wait()
    print($"{total} bytes written to the file")

    var reader = try File.open("events.txt")
    var line = string.withCapacity(32)
    _ = try reader.readLine(ref line)
    print($"the first line: {line}")
    try File.delete("events.txt")
    return Ok()
}
```

It prints:

```text
1983 bytes sent
9890 bytes written to the file
the first line: event 0
```

`new conn` hands the connection to the reader, which owns it as an `IReader*` and closes it where it ends.
`copy` knows neither that its reader opens gzip nor that the bytes come over the network; given
`Gzip.reader(new (try File.open("events.gz")), limit)` it would do the same for a file, and given a
`Gzip.writer` as its target it would compress what it copies.

## The async sides

`Gzip.asyncWriter` and `Gzip.asyncReader` give an `AsyncCompressor` and an `AsyncDecompressor`, the same writer and
reader over a stream read and written without holding the thread, [`IAsyncWriter` and
`IAsyncReader`](./files.md#the-contracts-of-a-stream), which they are themselves: a connection, a file opened
async, the body of an answer of HTTP. They give the same bytes, keep the same limit and tell the same errors.

| Signature | What it does |
|---|---|
| `async Result<void, IoError> writeBytesAsync(ref this, read byte[] bytes, read CancellationToken token)` | Compresses `bytes`; what is compressed goes to the target as it fills a block |
| `async Result<void, IoError> flushAsync(ref this, read CancellationToken token)` | Writes all that was given so far, at a whole byte, and flushes the target |
| `async Result<void, IoError> closeAsync(this)` | Ends the stream, writes what is left and closes the target |
| `async Result<nint, CompressError> readSomeAsync(ref this, ref byte[] buffer, read CancellationToken token)` | What is opened next, as much as is ready; 0 at the end |
| `async Result<nint, IoError> readBytesAsync(ref this, ref byte[] buffer, read CancellationToken token)` | The same, its errors as `readBytes` gives them |

The token may be left out. A token cancelled ends a wait for the source or the target with `IoError.Cancelled`.

## A piece at a time

A program that has the compressed bytes itself, a message of a protocol or a body it reads, gives them to a
`Decompression`; one that sends them itself takes them from a `Compression`. They are zlib's `inflate` and
`deflate`, Rust's `Decompress` and `Compress`, Java's `Inflater` and `Deflater`, and the writers and readers above
are built on them.

| Signature | What it does |
|---|---|
| `void give(ref this, read byte[] bytes)` | Adds compressed bytes after those given before; a panic after `end` |
| `void end(ref this)` | Says no more come: a stream they did not end is then `Truncated` |
| `Result<nint, CompressError> readSome(ref this, ref byte[] buffer)` | What is opened next, as much as is ready; 0 when more must be given, or at the end |
| `bool isDone(read this)` | Whether the stream ended, after `end`, and all it opened into was read |

| Signature | What it does |
|---|---|
| `void write(ref this, read byte[] data)` | Compresses `data`; a panic after `finish` |
| `void flush(ref this)` | Compresses all that was written and ends the block at a whole byte, as a writer's `flush` |
| `void finish(ref this)` | Ends the stream; nothing is written after it but by a `reset` |
| `void reset(ref this)` | Begins a new stream at the same level, wherever the one before was left; what was not taken of that one is let go of |
| `List<byte> take(ref this)` | The bytes compressed since the last `take` |
| `bool isFinished(read this)` | Whether `finish` ended the stream |

A `Decompression` holds what it was given and has not opened, and the 32 KB of what it opened that the format may
reach back into; the limit counts what it opens, as the reader's does. A `Compression` keeps what it compressed
until `take`; at levels 1 to 9 its bytes are those of compressing all of it at once.

Setting a compressor up costs more than a small text does, so a program that compresses many of them keeps one
`Compression`, about 240 KB, and calls `reset` between two:

```sg
Result<void, CompressError> main() {
    var packer = Gzip.compression(6)
    for i in 1..4 {
        packer.write($"answer {i}".toString().asBytes())
        packer.finish()
        var packed = packer.take()
        packer.reset()
        print(string.fromUtf8(try Gzip.decompress(packed, 100)) ?? "not text")
    }
    return Ok()
}
```

It prints:

```text
answer 1
answer 2
answer 3
```

Both sides of a protocol, a message at a time:

```sg
Result<void, CompressError> main() {
    // Each message compressed and flushed, as a protocol sends them.
    var packing = Gzip.compression(6)
    var messages = List<List<byte>>()
    for i in 0..3 {
        packing.write($"message {i}".toString().asBytes())
        packing.flush()
        messages.add(packing.take())
    }
    packing.finish()
    messages.add(packing.take())

    // Each opened as it comes.
    var opening = Gzip.decompression(1 << 20)
    var buffer = byte[64]
    for message in messages {
        opening.give(message)
        while true {
            var n = try opening.readSome(ref buffer)
            if n == 0 {
                break
            }
            print($"{message.length()} bytes came: {string.fromUtf8(buffer[..n]) ?? "not text"}")
        }
    }
    opening.end()
    _ = try opening.readSome(ref buffer)
    print($"done: {opening.isDone()}")
    return Ok()
}
```

It prints:

```text
25 bytes came: message 0
10 bytes came: message 1
9 bytes came: message 2
done: true
```

The first message holds the header of gzip; the last piece, its end and checksum, opens into nothing.

A program that needs zlib itself calls it through C, as the [zlib example](https://github.com/sg-language/sg-lang/tree/main/interpreter/examples/zlib) does.

[Zip archives](./zip.md) are built on `Deflate`.
