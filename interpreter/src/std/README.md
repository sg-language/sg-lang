# std

The language's own module, the part of it written in SG. The files at the top of this folder (`time.sg`,
`random.sg`, `secret.sg`, `atomic.sg`, `log.sg`, `streams.sg`, `decimal.sg`, `uuid.sg`) are `std` itself; the types the compiler
builds in (`List`, `string`, `File`, `TcpStream` and the others) are `std` too, and have no file here. `decimal.sg` is
the arithmetic of the number type `decimal`, which the compiler calls for each operator and number of it (choice
3901). `uuid.sg` is `Uuid`, a UUID of RFC 9562 made as a version 4 or 7, written in SG on `DateTime.now()` and
`SecureRandom` alone (choices 3904 to 3915). `time.sg` holds the clocks, the moments, `Date`, a day without its
time, and `TimeOfDay`, a time a clock shows (choices 3918 to 3929). Each folder is a module
inside `std`, `std.json` or `std.net`: the files of one subject, kept in a name space of their own so that
what one keeps to itself does not meet another's.

The folders `json` to `sql` were packages a program took with a `require` line (choices 2266-2295,
2317-2329, 2955-2960), and `files`, `os`, `net`, `hash` and the category of `unicode` were files at the top
of `std`; all are modules inside `std` since choices 2964 and 2972 to 2976
([decisions of 6 December 2026](../../../design/decisions/2026-12-06.md#the-modules-inside-std)).

| Folder | What it gives | Types | Page of the site |
|---|---|---|---|
| [`files/`](files/README.md) | Folders, what the system knows of a file, a file mapped into memory, and paths as text | `Directory`, `DirectoryEntry`, `DirectoryRoot`, `DirectoryWalk`, `DirectoryWatcher`, `FileChange`, `FileInfo`, `FileKind`, `MappedFile`, `SeekFrom`, `Path` | [Files and folders](https://sg-lang.org/library/files) |
| [`os/`](os/README.md) | Other programs, the environment, signals and the terminal | `Command`, `Process`, `Pipeline`, `ExitStatus`, `ProcessError`, `ProcessChange`, `Environment`, `VariableError`, `Signal`, `Signals`, `SignalListener`, `Terminal`, `TerminalSize`, `RawMode` | [Programs and the system](https://sg-lang.org/library/process) |
| [`net/`](net/README.md) | Addresses and datagram sockets, and the options of a datagram socket: broadcast, the time to live, the buffers, a shared port and multicast | `SocketAddress`, `UdpSocket`, `Received`, `UdpOptions`, `Multicast` | [Network](https://sg-lang.org/library/network), [Socket options](https://sg-lang.org/library/netoptions) |
| [`hash/`](hash/README.md) | SHA-256, SHA-384 and SHA-512, HMAC and HKDF over them, a comparison in constant time, CRC-32 and Adler-32 | `Sha256`, `Sha384`, `Sha512`, `Hmac`, `HmacSha256`, `HmacSha384`, `HmacSha512`, `Hkdf`, `Bytes`, `Crc32`, `Adler32` | [SHA-2, HMAC and HKDF](https://sg-lang.org/library/hash), [CRC-32 and Adler-32](https://sg-lang.org/library/checksum) |
| [`crypto/`](crypto/README.md) | A message sealed under a key both sides hold and opened only when nothing of it was changed (ChaCha20-Poly1305, AES-GCM); a message signed and checked (Ed25519, ECDSA over P-256 and P-384); a secret two sides come to (X25519, P-256, P-384); over the C and the assembly of HACL\*, the machine code of s2n-bignum and the C of fiat-crypto | `ChaCha20Poly1305`, `Aes128Gcm`, `Aes256Gcm`, `CryptoError`, `Signature`, `PrivateKey`, `PublicKey`, `ISigner`, `X25519`, `P256`, `P384` | [Encryption](https://sg-lang.org/library/crypto), [Signatures and key exchange](https://sg-lang.org/library/signatures) |
| [`tls/`](tls/README.md) | Certificates of X.509 read from PEM and DER, and a chain of them checked against the roots a program names or Mozilla's: its path, times, uses, constraints, signatures and the name it is for; the client of TLS 1.3 and 1.2 over any stream, the server checked by the system, by roots or by a key pinned | `Certificate`, `CertificateError`, `Roots`, `TlsStream`, `TlsClientOptions`, `TlsError`, `TlsAlert` | [Certificates](https://sg-lang.org/library/certificates), [TLS](https://sg-lang.org/library/tls) |
| [`unicode/`](unicode/README.md) | The general category of a character, and the normal forms of Unicode (NFC, NFD, NFKC, NFKD) | `UnicodeCategory`, `Unicode`, `NormalizationForm` | [Normal forms of Unicode](https://sg-lang.org/library/unicode) |
| [`json/`](json/README.md) | JSON read strictly, looked into, built and written back; a reader of tokens | `Json`, `JsonValue`, `JsonObject`, `JsonOptions`, `JsonError`, `JsonErrorKind`, `JsonReader`, `JsonToken`, `JsonText`, `JsonWriter` | [JSON](https://sg-lang.org/library/json) |
| [`regex/`](regex/README.md) | Regular expressions matched in a time that grows with the text and no more | `Regex`, `RegexMatch`, `RegexCaptures`, `RegexError`, `RegexErrorKind` | [Regular expressions](https://sg-lang.org/library/regex) |
| [`compression/`](compression/README.md) | DEFLATE, zlib and gzip, and zip archives over them | `Deflate`, `Zlib`, `Gzip`, `Compressor`, `Decompressor`, `AsyncCompressor`, `AsyncDecompressor`, `Compression`, `Decompression`, `CompressError`, `ZipReader`, `ZipWriter`, `ZipEntry`, `ZipMethod`, `ZipError` | [Compression](https://sg-lang.org/library/compression), [Zip archives](https://sg-lang.org/library/zip) |
| [`http/`](http/README.md) | The server's side of HTTP/1.1 | `HttpConnection`, `HttpRequest`, `HttpOptions` | [HTTP](https://sg-lang.org/library/http) |
| [`encoding/`](encoding/README.md) | Hex, Base64 and percent-encoding, read back strictly; the model every format implements | `Hex`, `Base64`, `Percent`, `EncodingError`, `IEncoder`, `IDecoder`, `DecodeError`, `ValueKind`, `TypeNames`, `NameCase`, `SpecialValue`, `SpecialKind` | [Hex, Base64 and percent](https://sg-lang.org/library/encoding) |
| [`commandline/`](commandline/README.md) | The command line, declared and read the GNU way | `CommandLine`, `CommandLineArguments`, `CommandLineError` | [The command line](https://sg-lang.org/library/commandline) |
| [`sql/`](sql/README.md) | A database: a command whose values are parameters, a connection, its reader and its transactions, rows read as the types of the program, async, over the two interfaces a driver implements, chosen by an address | `Sql`, `SqlText`, `DbConnection`, `DbReader`, `DbTransaction`, `DbTransactionOptions`, `DbIsolation`, `DbValue`, `DbOther`, `DbFailure`, `DbReadFailure`, `DbError`, `IDriver`, `IConnection` | [Databases](https://sg-lang.org/library/sql) |
| [`internal/`](internal/README.md) | Kept for the other modules of `std`: the reader of DER, and the reader and writer of PEM, that `std.crypto` reads and writes keys with and `std.tls` reads certificates with | `DerReader`, `Pem`, which no program names | None: a program reads a key with `PrivateKey.fromPem` and a certificate with `Certificate.fromPem` |

The folder `internal` follows the rule of every folder of that name (choice 1561): its types are seen from the
other modules of `std` alone, never from a program, a hint, the editor's completion or `sg help`, and `use
std.internal` is told so ([choice 3350](../../../design/decisions/2026-12-11.md#keys-in-files-pem-pkcs-8-sec-1-and-spki)).

## Naming a type

A program writes the name and nothing else: no `require` line, no `use` line (choice 2965).

```sg
void main() {
    var value = Json.parse("[1, 2]") ?? JsonValue.Null
    print(value)
}
```

A name is looked for in the file's own module first, then in the modules it names with `use`, then in `std`
and the modules inside it. So a program with a `Json` of its own keeps it, and reaches the language's with
`std.Json`. The modules inside `std` have no name a program writes: `use json` and `use std.json` are errors
that say the types need no line.

What a module gives is its public types, and nothing but types: a function at the top of a module would have
no name a program could write, so the way into `std.sql` is `Sql.openAsync`.

A project that still takes one as a package (`require json sg-lang.org/json 0.1.0`, or `sg add
sg-lang.org/json`) is told to take the line away (choice 2967).

## What a program pays

Each file of a module is read only for a program that names one of the types it brings, as each file at the top
is: a program that names no type of `std.json` is compiled as if the folder were not there, and one that names
`Path` reads `files/path.sg` and not `files/files.sg`. A file may need two names: `encoding/address.sg`, which
writes and reads the text of a `SocketAddress` in a format, is read only by a program that names both a
`SocketAddress` and the model, so neither brings the other (choice 3217). The compiler holds the text of every
file (`include_str!` in `LIBRARY`, `interpreter/src/source.rs`), so nothing is fetched and there is no version or
`sg.lock` line: a module is the version of the compiler that brought it.

## A module inside `std` is `std`

A module here has the privileges of the files at the top (choice 2970): it calls the compiler's own functions
(`System.udpBind`, `System.wall`, `Entropy.fill`), writes `unsafe` where it must (`std.net` sets the options
of a socket with the system's own functions on its handle), and is held to the rules where the program calls
it, as the rest of `std` is (choice 2969): a program that names `UdpOptions` allows nothing for it, a
freestanding program is refused at its own call of a function that needs the system, and a function of
`std` it never calls is not in what is compiled. The name space is what stays apart: what a module keeps to
itself stays in it, and is seen by the other modules of `std` alone, as `std.os` uses what `Path` keeps for
`std.files`.

A module names the types of another as a program does: `std.compression` names `Unicode` (two names in a zip
archive are one when they differ only in their normal form).

## Tests

- `interpreter/tests/std/<name>/` holds the tests of `std.json`, `std.regex`, `std.compression`, `std.http`,
  `std.encoding`, `std.commandline`, `std.unicode`, `std.net`, `std.sql` and `std.crypto`: programs of one file, each with
  the `.out` file of what it prints, as `interpreter/tests/cases` does. The tests of `std.files`, `std.os`
  and `std.hash`, and of the files at the top, are in `interpreter/tests/cases`, where they were before they
  had folders (`ok_files`, `ok_path`, `ok_process_run`, `ok_signals_next`, `ok_sha256`, `ok_crc32` and the
  others). `cargo test` in `interpreter/` runs every one interpreted and compiled, under the sanitizers
  (`golden` and `compiled` in `tests/golden.rs`); `sg tests/std/json/ok_json.sg` runs one, and
  `UPDATE_GOLDEN=1 cargo test --release --test golden` writes the `.out` files again. A test that needs
  megabytes only as filler keeps them as text, for the memory `golden` takes with a cell for each item
  ([how it is tested](../../docs/testing.md)).
- The larger suites lie there too: `json/json-suite`, `regex/regex-suite` (and its differential test
  `differ/`), `compression/zip-suite` and `unicode/normalization-suite`, run by `tests/cli.rs`.
- `the_modules_of_std_are_as_the_compiler_says` (`tests/golden.rs`) holds `STD_MODULES` of `src/source.rs` to
  this folder: every folder and file is listed, the types listed are exactly the public types, no two modules
  give one name, and each module has its folder in `tests/std/` but `files`, `os` and `hash`, tested in
  `tests/cases`, and `internal`, tested through `std.crypto`.
- `tests/freestanding` holds the rules of 2969 and 2971: `ok_core_types`, `error_core_needs_system` and
  `error_core_allocates`.
- The trials (`trials/jq/sg`, `trials/grep/sg`, `trials/hashsum/sg`, `trials/giftool/sg`, `trials/std/json/sg`,
  `trials/server/http/sg` and the others), `interpreter/examples/zlib`, the fuzz targets `regex`, `inflate`
  and `zip`, and the programs on the pages of the site name the types as any program does.

Each module is measured against Rust and Zig in [the benchmarks of `std`](../../../benchmarks/library.md),
and `every_module_of_std_is_measured` (`tests/cli.rs`) keeps a new file from being left out.

## Adding a module

A folder here with its files and a `README.md`; its line in `LIBRARY` with each file and the public types
that bring it; its tests in `interpreter/tests/std/<name>/`; its part of `benchmarks/library.md`; its page
under `website/docs/library/` and its row above. A type's name is seen from every file of every program, so
it says what it is on its own (`RegexMatch`, not `Match`).

Licence: as the repository, MIT or Apache 2.0.
