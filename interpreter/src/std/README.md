# The library

What comes with the compiler, written in SG. The files at the top of this folder (`list.sg`, `file.sg`,
`net.sg` and the others) are the language's own module `std`. Each folder is a module of the library: code of
the same kind, kept apart because it has no privilege of `std` and a program pays for it only when it names
one of its types.

The nine modules were packages a program took with a `require` line (choices 2266-2295, 2317-2329,
2955-2960); they come with the compiler since choice 2964
([decisions of 6 December 2026](../../../design/decisions/2026-12-06.md#the-library-comes-with-the-compiler)).

| Folder | What it gives | Types | Page of the site |
|---|---|---|---|
| [`json/`](json/README.md) | JSON read strictly, looked into, built and written back; a reader of tokens | `Json`, `JsonValue`, `JsonObject`, `JsonOptions`, `JsonError`, `JsonErrorKind`, `JsonReader`, `JsonToken` | [JSON](https://sg-lang.org/library/json) |
| [`regex/`](regex/README.md) | Regular expressions matched in a time that grows with the text and no more | `Regex`, `RegexMatch`, `RegexCaptures`, `RegexError`, `RegexErrorKind` | [Regular expressions](https://sg-lang.org/library/regex) |
| [`compression/`](compression/README.md) | DEFLATE, zlib and gzip, and zip archives over them | `Deflate`, `Zlib`, `Gzip`, `Compressor`, `Decompressor`, `GzipReader`, `CompressError`, `ZipReader`, `ZipWriter`, `ZipEntry`, `ZipMethod`, `ZipError` | [Compression](https://sg-lang.org/library/compression), [Zip archives](https://sg-lang.org/library/zip) |
| [`http/`](http/README.md) | The server's side of HTTP/1.1 | `HttpConnection`, `HttpRequest`, `HttpOptions` | [HTTP](https://sg-lang.org/library/http) |
| [`encoding/`](encoding/README.md) | Hex, Base64 and percent-encoding, read back strictly | `Hex`, `Base64`, `Percent`, `DecodeError` | [Hex, Base64 and percent](https://sg-lang.org/library/encoding) |
| [`commandline/`](commandline/README.md) | The command line, declared and read the GNU way | `CommandLine`, `CommandLineArguments`, `CommandLineError` | [The command line](https://sg-lang.org/library/commandline) |
| [`unicode/`](unicode/README.md) | The normal forms of Unicode (NFC, NFD, NFKC, NFKD) | `Unicode`, `NormalizationForm` | [Normal forms of Unicode](https://sg-lang.org/library/unicode) |
| [`netoptions/`](netoptions/README.md) | Broadcast, the time to live, the buffers, a shared port and multicast of a datagram socket | `UdpOptions`, `Multicast` | [Socket options](https://sg-lang.org/library/netoptions) |
| [`sql/`](sql/README.md) | The contracts of a database: the interfaces a driver implements, and `Sql.open` by an address | `Sql`, `DbValue`, `DbError`, `IDriver`, `IConnection`, `IRows` | [Databases](https://sg-lang.org/library/sql) |

## Naming a type

A program writes the name and nothing else: no `require` line, no `use` line (choice 2965).

```sg
void main() {
    var value = Json.parse("[1, 2]") ?? JsonValue.Null
    print(value)
}
```

A name is looked for in the file's own module first, then in the modules it names with `use`, then in `std`,
then in the library. So a program with a `Json` of its own keeps it, and reaches the library's with
`std.Json`. The modules themselves have no name a program can write: `use json` and `use std.json` are errors
that say the types need no line.

What a module gives is its public types, and nothing but types: a function at the top of a module would have
no name a program could write, so the way into `sql` is `Sql.open`.

A project that still takes one as a package (`require json sg-lang.org/json 0.1.0`, or `sg add
sg-lang.org/json`) is told to take the line away (choice 2967).

## What a program pays

The files of a module are read only for a program that names one of its types: a program that names none
is compiled as if the folder were not there. The compiler holds the text of every file
(`include_str!` in `LIBRARY`, `interpreter/src/source.rs`), so nothing is fetched and there is no version or
`sg.lock` line: a module is the version of the compiler that brought it.

## No privilege of `std`

A module of the library reaches the system only through the public types of `std`, and writes no `unsafe`.
One exception: `netoptions` sets the options of a socket with the system's own functions on the socket's
handle, inside `unsafe` (choice 2323); a program that names `UdpOptions` allows nothing for it.

A module names the types of another as a program does: `compression` names `Unicode` (two names in a zip
archive are one when they differ only in their normal form).

## Tests

- `interpreter/tests/std/<name>/` holds the tests of each module: programs of one file, each with the `.out`
  file of what it prints, as `interpreter/tests/cases` does. `cargo test` in `interpreter/` runs every one
  interpreted and compiled, under the sanitizers (`golden` and `compiled` in `tests/golden.rs`); `sg
  tests/std/json/ok_json.sg` runs one, and `UPDATE_GOLDEN=1 cargo test --release --test golden` writes the
  `.out` files again.
- The larger suites lie there too: `json/json-suite`, `regex/regex-suite` (and its differential test
  `differ/`), `compression/zip-suite` and `unicode/normalization-suite`, run by `tests/cli.rs`.
- `the_library_is_as_the_compiler_says` (`tests/golden.rs`) holds `LIBRARY` to this folder: every folder and
  file is listed, the types listed are exactly the public types, no two modules give one name, and none
  writes `unsafe` but `netoptions`.
- The trials (`trials/jq/sg`, `trials/grep/sg`, `trials/hashsum/sg`, `trials/giftool/sg`, `trials/std/json/sg`,
  `trials/server/http/sg` and the others), `interpreter/examples/zlib`, the fuzz targets `regex`, `inflate`
  and `zip`, and the programs on the pages of the site name the types as any program does.

Each module is measured against Rust and Zig in [the library's benchmarks](../../../benchmarks/library.md),
and `every_module_of_std_is_measured` (`tests/cli.rs`) keeps a new file from being left out.

## Adding a module

A folder here with its files and a `README.md`; its line in `LIBRARY` with the public types; its tests in
`interpreter/tests/std/<name>/`; its part of `benchmarks/library.md`; its page under
`website/docs/library/` and its row above. A type's name is seen from every file of every program, so it says
what it is on its own (`RegexMatch`, not `Match`).

Licence: as the repository, MIT or Apache 2.0.
