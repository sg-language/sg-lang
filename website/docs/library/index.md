---
title: Library
description: The types that come with SG, each with its methods, their signatures and programs that run.
sidebar_position: 0
---

# Library

SG's library comes with the compiler, in two parts. A program names a type of either with nothing written
before it: no `use` line, and nothing in `sg.project`.

**Built into the language** are the types the compiler knows by themselves: the numbers, `bool`, `char` and
`string`; `T?` and `Result<T, E>`; arrays, slices, `List<T>`, `HashMap<K, V>`, `HashSet<T>` and `Items`; `File`,
`StreamReader`, `StreamWriter` and the standard streams; `Task<R>`, `Channel<T>`, `shared locked T`, `atomic T`
and cancellation; `Memory` and the types of C. Their methods are checked by the compiler itself, which is how
it can say, for example, that `name.trim()` alone does nothing.

**The module `std`** is the part written in SG. At its top are the clock (`Duration`, `Instant`, `DateTime`,
`DateTimeOffset`, `Date`, `TimeOfDay`), random numbers (`Random`, `SecureRandom`), UUIDs (`Uuid`), a text kept hidden (`Secret`), a log (`Log`),
`MemoryOrder` and the contracts of a stream (`IReader`, `IWriter`). The rest is kept by subject in modules inside it:

| Module | What it holds |
|---|---|
| `std.files` | Folders and paths: `Directory`, `DirectoryWalk`, `DirectoryWatcher`, `Path`, `FileInfo`, `MappedFile` |
| `std.os` | Other programs (`Command`, `Process`, `Pipeline`), `Terminal`, `Environment`, `Signals` |
| `std.net` | The network beyond a TCP connection: `SocketAddress`, `UdpSocket`, `UdpOptions`, `Multicast` |
| `std.hash` | SHA-2, HMAC and HKDF (`Sha256`, `Sha384`, `Sha512`, `Hmac`, `HmacSha256`, `HmacSha384`, `HmacSha512`, `Hkdf`), CRC-32 and Adler-32 (`Crc32`, `Adler32`) |
| `std.crypto` | A message sealed under a key (`ChaCha20Poly1305`, `Aes128Gcm`, `Aes256Gcm`, `CryptoError`), signed and checked (`PrivateKey`, `PublicKey`, `Signature`, `ISigner`), and a secret two sides come to (`X25519`, `P256`, `P384`) |
| `std.unicode` | The general category of a character (`UnicodeCategory`) and the normal forms (`Unicode`) |
| `std.json` | JSON: `Json`, `JsonValue`, `JsonObject`, `JsonReader` |
| `std.regex` | Regular expressions: `Regex`, `RegexMatch`, `RegexCaptures` |
| `std.compression` | DEFLATE, zlib, gzip and zip archives: `Gzip`, `Zlib`, `ZipReader`, `ZipWriter` |
| `std.http` | The server: `HttpServer`, `IHttpApplication`, `HttpContext`, `IAnswerFilter`; the server's side of one connection: `HttpConnection`, `HttpRequest`; the client: `HttpClient` over a pool, `HttpRequestMessage`, `HttpAnswer`, `AddressPolicy`, `IHttpClientHandler`, `IHttpBodyStream`, `IConnector`, and the client's side of a connection: `HttpClientConnection`, `HttpAnswerHead`, `HttpClientError`; and what both sides share: `Url`, `HttpHeaders`, `HttpMethod` |
| `std.encoding` | Hex, Base64 and percent: `Hex`, `Base64`, `Percent`; the model every format implements: `IEncoder`, `IDecoder`, `ILendingDecoder`; the checks of what was read: `IValidatable`, `Checks` |
| `std.commandline` | The command line: `CommandLine`, `CommandLineArguments` |
| `std.sql` | A database: `Sql`, `SqlText`, `DbConnection`, `DbSource`, `DbReader`, `DbTransaction`, and `IDriver`, `IConnection` for a driver |

The modules keep their names apart, and nothing more: a program writes none of them. It names a type, from
every module of its own, and only the files that hold the types it names are compiled with it. `use std`, like
`use std.json`, is an error whose hint is to take the line away. Only `std` itself can reach the calls of the
system under it, so a program always goes through a type that gives the call its meaning.

```sg
void main() {
    var pause = Duration.fromMilliseconds(250)
    var r = Random.fromSeed(7)
    var path = Path.join("logs", "today.txt")
    var roll = r.nextInt(1, 7)
    print($"{pause} {path} {roll}")
}
```

It prints, on Linux and macOS:

```text
250ms logs/today.txt 5
```

`Json` is named the same way:

```sg
void main() {
    match Json.parse("{\"name\": \"Ada\", \"langs\": [\"SG\", \"C\"]}") {
        Ok(value) => print(value.get("langs")?.at(0)?.asString() ?? "none")
        Error(e) => print(e)
    }
}
```

```text
SG
```

A type of the program's own comes first, so a program may have a `Json` or a `Duration` of its own; that of
`std` is then written with `std` before it:

```sg
struct Json {
    int n
}

void main() {
    var mine = Json { n = 1 }
    print(mine.n)
    print(std.Json.parse("[1]") is Ok(_))
}
```

```text
1
true
```

A project written while JSON and the others were packages, with `require json sg-lang.org/json 0.1.0` in its
`sg.project` and `use json` in its files, is told to take those lines away.

## How the pages are written

Each page takes a few types. For each type there is a paragraph on what it is for, then a table of its methods
with their signatures as SG writes them, what each one does and what it gives or panics with when it cannot do
its work, and short programs that run. Each program is checked: it runs, and prints what is shown under it, in
the interpreter and compiled.

In a signature, `read this` means the method looks at its value and `ref this` that it changes it; a method
with neither is called on the type (`Duration.fromSeconds(1)`). A `Result<T, E>` is a value or an error, and a
`T?` a value or `null`. The ideas behind them are in the [book](../learn/book/01-getting-started.md).

## The pages

- [Text](./string.md): `string`, `read string` and `char`, searching, splitting, case, building text and
  writing values into it.
- [Numbers](./numbers.md): the integer and fractional types, their constants, conversions, checked, wrapping
  and saturating arithmetic, bits, math, `parse` and bytes in either order.
- [Collections](./collections.md): `T[N]`, slices, `List<T>`, `HashMap<K, V>`, `HashSet<T>` and `Items`.
- [Files and folders](./files.md): `File`, `StreamReader` and `StreamWriter`, `Stdin`, `Stdout` and `Stderr`,
  `Directory`, `DirectoryWalk`, `DirectoryRoot` (a folder that paths from outside do not lead out of),
  `DirectoryWatcher` and `FileChange`, `Path`, `FileInfo`, `MappedFile` and `IoError`, links, permissions, the lock of a file, a file read
  and written through one opening and a file with no name.
- [Time](./time.md): `Duration`, `Instant`, `DateTime`, `DateTimeOffset`, `Date`, `TimeOfDay` and the clocks under them.
- [Tasks](./tasks.md): `Task<R>`, `Channel<T>` and `Sender<T>`, `shared locked T`, atomics and cancellation.
- [Random numbers](./random.md): `Random`, with a seed, and `SecureRandom`.
- [UUIDs](./uuid.md): `Uuid`, made as a version 7 that sorts by when or a version 4 of random bits, and `UuidError`.
- [Programs and the system](./process.md): `Command`, `Process`, `Pipeline`, `ExitStatus`, `Terminal`, `RawMode`, `TerminalSize`, `OperatingSystem`, `Environment` and `Signals`.
- [Shells and terminals](./shells.md): groups and sessions, a job in front at the terminal, `ProcessChange`, and a program at a pseudo terminal of its own.
- [CRC-32 and Adler-32](./checksum.md): `Crc32`, the checksum of gzip, PNG and ZIP, and `Adler32`, that of zlib.
- [SHA-2, HMAC and HKDF](./hash.md): `Sha256`, `Sha384`, `Sha512`, `Hmac`, `HmacSha256`, `HmacSha384`, `HmacSha512`, `Hkdf` and `Bytes.equalInConstantTime`.
- [Encryption](./crypto.md): `ChaCha20Poly1305`, `Aes128Gcm` and `Aes256Gcm`, a message sealed under a key and opened only when nothing of it was changed, and `CryptoError`.
- [Signatures and key exchange](./signatures.md): `PrivateKey`, `PublicKey` and `Signature`, a message signed by one key and checked by another, `ISigner`, a key that is not in the program, and `X25519`, `P256` and `P384`, a secret two sides come to over the open network.
- [Certificates](./certificates.md): `Certificate`, `Roots` and `CertificateError`, certificates of X.509 read from PEM and DER, and a chain of them checked against the roots a program trusts or Mozilla's.
- [TLS](./tls.md): `TlsStream`, `TlsClientOptions` and `TlsServerOptions`, a client's connection of TLS 1.3 or 1.2 over any stream, the server checked by the system, by the roots a program trusts or by a key it pins, a server of TLS 1.3 or 1.2 with a certificate for each name, and `TlsError` and `TlsAlert`.
- [Log](./log.md): `Log` and `LogLevel`, lines of a log to the standard error, never read for anything in them.
- [The network](./network.md): `TcpListener` and `TcpStream`, `UnixListener` and `UnixStream` for sockets of
  the machine, `UdpSocket` and `Received` for datagrams, and `SocketAddress`.
- [Memory and C](./memory.md): `Memory`, `pointer()` of the items of a list, `CString` and `string.fromCString`,
  and `C` for `errno` and the last error of the system.
- [What every type has](./types.md): what the language makes for a struct and an enum, `take` of a `T?`,
  `replace`, `makeUnique` of a `shared T`, the variants of `Result<T, E>`, and `print`, `assert`, `panic`, `exit`,
  `same` and `swap`.
- [JSON](./json.md): `Json`, `JsonValue` and `JsonObject`, JSON read strictly into values or into the
  types of a program, looked into, built and written back.
- [Regular expressions](./regex.md): `Regex`, `RegexMatch` and `RegexCaptures`, patterns matched in a
  time that grows with the text and no more.
- [Compression](./compression.md): `Deflate`, `Zlib` and `Gzip`, both ways, at once or
  as a stream; zlib's bytes at every level, and a limit on what is opened.
- [Zip archives](./zip.md): `ZipReader` and `ZipWriter`, archives checked for Zip Slip
  and bombs before anything is read.
- [HTTP](./http.md): `HttpConnection`, `HttpRequest` and `HttpOptions`, the server's side of
  HTTP/1.1, each request pulled and answered, read where it lies, and what is malformed or too large refused
  before the program sees it; `HttpClient`, shared by a program, with a pool for each origin and a policy of the
  addresses it may reach; `HttpClientConnection`, the client's side of one connection, an answer read strictly.
- [Hex, Base64 and percent](./encoding.md): `Hex`, `Base64` and `Percent`, bytes written
  as text and read back strictly; and the model every format implements, `IEncoder` and `IDecoder`, through
  which a value is written into a format and read back, and `ILendingDecoder`, which reads one without a copy;
  `IValidatable` and `Checks`, which check what was read.
- [The command line](./commandline.md): `CommandLine` and `CommandLineArguments`, flags, options
  and words read the GNU way.
- [Normal forms of Unicode](./unicode.md): `Unicode.normalize` and `Unicode.isNormalized`,
  a text in NFC, NFD, NFKC or NFKD.
- [Socket options](./netoptions.md): `UdpOptions` and `Multicast`, broadcast, the time to
  live, the buffers, a shared port and multicast of a datagram socket.
- [Databases](./sql.md): `SqlText`, `DbConnection`, `DbSource`, `DbReader`, `DbTransaction`, `DbValue`,
  `DbFailure` and `DbError`, over `IDriver` and `IConnection`, which a driver writes; a command never holds a value
  in its text, a transaction cannot be left open, every command ends within a time, a pool serves every task,
  every call is async, and code written against them runs on every driver, chosen by an address.
