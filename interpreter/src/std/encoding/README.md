# encoding

The module `std.encoding`, inside the language's own module (see [`std`](../README.md)). Bytes written as text and read back, strictly: hex and Base64 (RFC 4648) and the percent-encoding of URLs (RFC 3986). And the model every format implements, through which a value of a type that names `IEncodable` is written into a format, and one of a type that names `IDecodable` is read back from one.

Types: `Hex`, `Base64`, `Percent`, `EncodingError`; of the model, `IEncoder`, `IDecoder`, `DecodeError`, `ValueKind`, `TypeNames`, `NameCase`, `SpecialValue`, `SpecialKind`. Every function, with programs that run: [Hex, Base64 and percent](https://sg-lang.org/library/encoding) on the site.

## Naming its types

The types are seen from every file of a program, with no `require` line and no `use` line
(see [`std`](../README.md#naming-a-type)).

## What is here

- `encoding.sg`: hex, Base64 and percent.
- `model.sg`: the model of formats, and the functions that write and read the values of the types of the language
  (`encodeItems`, `encodeMap`, `encodeTuple2`, `decodeList`, `decodeMap`, `decodeDuration` and the others), which the
  compiler calls where a program writes `value.encode(ref to)` or `T.decode(ref from)`; a program does not name them.
- `address.sg`: the two functions that write and read a `SocketAddress` as its text, a file of its own so that a program
  that writes values does not read `std.net` (choice 3217).
- `interpreter/tests/std/encoding/`: programs of one file, each with the `.out` file of what it prints. `cargo test`
  in `interpreter/` runs each interpreted and compiled, under the
  sanitizers; `sg <name>.sg` there runs one, and `UPDATE_GOLDEN=1 cargo test --release --test golden` writes the
  `.out` files again.

## How it was decided and built

Each row is a decision with its reason, in the order it was made, moved here from `design/rules/library.md` when the
module left `std` as a package (choice 2287; it is a module inside `std` since choice 2964, and the rows
keep the names of their day); the choices are in [the records by day](../../../../design/decisions/README.md).

| Topic | Decision | Reason |
|---|---|---|
| <a id="hex-and-base64-as-built"></a>Hex and Base64, as built | `Hex.encode(read data)`, `Hex.encodeInto(ref text, read data)` and `Hex.decode(text)`; `Base64.encode` and `decode` (standard alphabet, `=` padding), `encodeUrl` and `decodeUrl` (`-` and `_`, no padding), in `std/encoding.sg`. Decoding gives `Result<List<byte>, EncodingError>`; a space, a line break, a character of another alphabet, misplaced padding or bits left beyond the last byte is `InvalidCharacter(position)`, an impossible length `InvalidLength`. Inside, a digit is read through a table of 256 values, Base64 six bytes or eight digits at a step, and what is written goes through a block of 64 bytes on the stack before the text or the list (21 November 2026, choice 1664). Approved on 19 November 2026, the hundred-and-twenty-fourth slice (choices 1406, 1407). `Percent.encode`, `encodeInto`, `decode` and `decodeInto` beside them, RFC 3986's percent-encoding: all but the unreserved as `%` and two upper-case digits, decoded into bytes that need not be UTF-8, `+` left as it is, a `%` without two hex digits `InvalidCharacter` at its place (24 November 2026, choice 1867) Since the two-hundred-and-second slice (28 November 2026, choice 2287): in the official package `encoding`, `encoding.sg`. | One text for each set of bytes, and no two readers that disagree; C#'s `FromBase64String` skips white space, Rust's `base64` does not |
| <a id="hex-and-base64-into-a-text-or-a-list-the-program-keeps"></a>Hex and Base64 into a text or a list the program keeps | `Base64.encodeInto(ref text, read data)` and `encodeUrlInto` write the digits at the end of a text, as `Hex.encodeInto` did already; `Hex.decodeInto(ref list, text)`, `Base64.decodeInto` and `decodeUrlInto` add the bytes at the end of a `List<byte>` and give `Result<void, EncodingError>`, and a text that cannot be read leaves the list as it was, also after part of it was added. `encode` and `decode` are the same with a new text or list. Approved on 21 November 2026, the hundred-and-fifty-second slice (choice 1665) | Rust's `base64` has `encode_string`, `encode_slice`, `decode_vec` and `decode_slice`, and `hex` `encode_to_slice` and `decode_to_slice`; a loop over many small values pays for a new text and list each time without them |
| <a id="the-model-of-formats-as-built"></a>The model of formats, as built | `model.sg`: `IEncoder`, 28 calls of which none gives an error and, since the writer of JSON was written against it on 10 December 2026, a twenty-ninth, `stopped()`, whether the encoder keeps an error and writes nothing more, which the `encode` the compiler writes asks where a struct and a union begin (choice 3259); `TypeNames`, the table of the names of a type made once as a static, each name held as a format of text writes it after another member, `,"id":`, which `label(index, case)` lends and `name(index, case)` lends without its marks, `NameCase`, its five cases, and `SpecialValue`, the `open` union of the kinds of their own, `DateTime` and `DateTimeOffset`; with them the functions the compiler calls for a list, a set, a map, a `T?`, a tuple of 2 to 8 items, a `T*` and a `shared T`. Built on 9 December 2026, the first slice of the fields (choices 3203 to 3210) | The model is beside `Hex` and `Base64`, in the module that already writes values as text (choice 3206); a format of a package implements it as JSON does |
| <a id="reading-a-value-as-built"></a>Reading a value, as built | `model.sg`: `IDecoder`, 30 calls of which each but `readable`, `fail` and `missing` gives a `Result`; `DecodeError`, one `open` enum of codes, whose `stops()` says which end the reading; `ValueKind`, what the next value is, and `SpecialKind`, the kind `readSpecial` is asked for; `TypeNames.find(name, case, first)`, which finds a member by its length and then its bytes, trying `first` before the others; with them the functions the compiler calls to read a list, a set, a map, a field, an array field, a `T?`, a tuple of 2 to 8 items, a `T*`, a `shared T`, a `DateTime`, a `DateTimeOffset` and a `Duration`, and in `address.sg` a `SocketAddress`. Built on 9 December 2026, the first half of the second slice of the fields (choices 3212 to 3220). Since the decoder of JSON was written against it, on 10 December 2026 (choice 3267): a `decode` reads to its end the list, the map or the struct it began, also when it gives an error; a decoder passes over a value that was given and not read, and gives an error for a list, a map or a struct left open, where choice 3212 had it pass over all that was left. Since the limit of memory of JSON, the same day (choices 3269 and 3272): `reserve(bytes)`, the thirtieth call, asks the decoder for room before an item of a list, an entry of a map or what a box owns is kept, `TooLarge` when the limit of the format has less left and `Ok()` from a format with none; the functions that read a list, a set, a map, a `T*` and a `shared T` ask it with the bytes the item is held in, `System.countedSize<T>()`, which the modules inside `std` alone may ask | One pass finds every error of an input: a code that does not stop is kept by the decoder with its path, and the reading goes on (choice 3213). A `Duration` and a `SocketAddress` are written and read by functions of the model and not by methods of their own, which would bring the model into every program that names a `Duration`, 3.8 ms more to check a small one, or `std.net` into every program that writes a value, 2.2 ms |

## Licence

MIT or Apache 2.0, as the repository.
