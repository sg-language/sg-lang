# Interfaces of your own, the direction

*Set out and decided on 5 December 2026, before any of it was built: the rows, a measurement of what an async call
through an interface costs, and a trial of the renaming, taken back after it. Each slice that builds a part gives
its choices their numbers, as for [async](async.md), and moves its rows to
[the decisions by topic](../rules/types.md#interface).*

**Where it goes in the order of work:** before the preview, after the generic structs, unions and methods, which
are merged. Its first step, [the renaming](#the-renaming), is built (5 December 2026, choices
[2898 to 2903](../decisions/2026-12-05.md#the-interfaces-take-their-i)); the row of the names is in
[the decisions by topic](../rules/types.md#names-of-interfaces). The first step of [the pilot](#the-pilot),
declaring an interface and asking for it after `where`, is built too (choices
[2904 to 2913](../decisions/2026-12-05.md#an-interface-of-the-programs-own), the row
["An interface of your own"](../rules/types.md#an-interface-of-your-own)), and so is its second step, the
three forms `read I`, `ref I` and `I*` with the tables in compiled code (choices
[2915 to 2930](../decisions/2026-12-05.md#an-interface-as-the-type-of-a-value), the row
["An interface as a type"](../rules/types.md#an-interface-as-a-type)), and its third, async methods and
the default values of parameters (choices
[2936 to 2941](../decisions/2026-12-06.md#async-methods-of-an-interface), the row
["Async methods of an interface, and default values"](../rules/types.md#async-methods-of-an-interface));
the contracts of `std` are built, with their first program: `IReader`, `IWriter`, `IAsyncReader` and
`IAsyncWriter`, on `StreamReader`, `StreamWriter`, the standard streams, `TcpStream` and `UnixStream`, and a
`GzipReader` over any reader (choices
[2943 to 2946](../decisions/2026-12-06.md#the-contracts-of-a-stream-on-the-streams-of-the-language),
[2947 to 2951](../decisions/2026-12-06.md#a-connection-is-a-reader-and-a-writer) and
[2952 to 2954](../decisions/2026-12-06.md#the-gzip-of-a-connection-written-to-a-file), the row
["The contracts of a stream"](../rules/input-output.md#the-contracts-of-a-stream)), and so is the database.
The library is behind the contracts where it reads or writes a stream: bytes in memory are a `MemoryReader`
and a `MemoryWriter`, a reader that moves is an `ISeekableReader`, and compression and zip take any stream,
the `GzipReader` of the first program becoming the `Decompressor` of `Gzip.reader` (choices
[2994 to 3004](../decisions/2026-12-06.md#the-library-behind-the-contracts-of-a-stream)), and the server of
HTTP serves any `IStream`, generic in its type, since a call through a table showed in its loop (choices
[2997, 3005 and 3006](../decisions/2026-12-06.md#http-over-any-stream)). The log takes no writer behind an
interface, which the rules of statics and locks leave nothing to do; it writes to a file of its own instead
(choices [3008 to 3012](../decisions/2026-12-06.md#the-log-into-a-file)). Its door came later, as an output that
takes the lines in batches from rings of the runtime, neither a static nor a lock, on a task held by a `LogFeed`
of the program, which ends the output where it ends (choices [3977 to
3981](../decisions/2026-12-21.md#the-door-of-the-log) and
[3987](../decisions/2026-12-21.md#the-order-of-the-console-and-the-end-of-an-output)).

Decided on 5 December 2026:

1. An interface of your own comes before the preview, and it can be used as a type (`read IReader`, `ref IWriter`,
   `IWriter*`), not only after `where`.
2. An interface can have async methods. A call through the interface keeps the callee's frame at the place of its
   `await`, which costs what a call in place costs ([measured](#what-an-async-call-through-an-interface-costs)).
3. The sync and the async side are two interfaces (`IReader` and `IAsyncReader`). A type that has both implements
   both, so nobody writes a method no one needs (the interface segregation principle).
4. Every interface is named with `I`, the language's own too: `IReader`, `IAsyncReader`, `IComparable`
   ([names](#names)), done by [the renaming](#the-renaming).
5. An interface can be over other interfaces, also over two ([interfaces over interfaces](#interfaces-over-interfaces));
   `std` keeps its own one level deep.
6. The editor writes the methods of an interface into a type in one action, with a body that fails until it is
   written; its name is `notImplemented()` ([below](#not-implemented)).
7. Not a goal: to follow C#. The aim is a notation that reads well, means one thing and is the same everywhere.

## Why

A language grows through its packages only if the packages can be plugged into one another. .NET did it with
`IDbConnection`, `IDbCommand` and `IDataReader` in its own library and the drivers outside it (SqlClient, Npgsql,
MySqlConnector); Go with `io.Reader`, `io.Writer` and `database/sql/driver`. **The language holds the contracts, the
community writes what fulfils them.** That is how one person can keep the core small.

Today SG has eight interfaces of the language, and an interface is not a type: `read IFormattable value` is an error.
A `StreamReader` is one concrete type, a `TcpStream` gives one through `conn.reader()`, and the compression package
works on lists in memory. So "open the gzip that comes over a socket and write it to a file" cannot be written once
for every source and target; each pair needs its own code.

## What it looks like

An interface is written as in C#. Each method states how it takes `this`, as every method of SG does:

```
public interface IReader {
    Result<nint, IoError> readBytes(ref this, ref byte[] buffer)    // 0: the end
}

public interface IWriter : IClosable {
    Result<void, IoError> writeBytes(ref this, read byte[] bytes)
    Result<void, IoError> flush(ref this)
    Result<void, IoError> close(this)
}

public interface IAsyncReader {
    async Result<nint, IoError> readBytesAsync(ref this, ref byte[] buffer,
        read CancellationToken token = CancellationToken.None)
}

public interface IAsyncWriter : IClosable {
    async Result<void, IoError> writeBytesAsync(ref this, read byte[] bytes,
        read CancellationToken token = CancellationToken.None)
    async Result<void, IoError> flushAsync(ref this, read CancellationToken token = CancellationToken.None)
    async Result<void, IoError> closeAsync(this)                    // closing is not cancelled
}
```

A type says what it implements after its name, as it says `IComparable` today. `StreamReader` already has these
methods with these signatures, so it only gains the names:

```
public struct StreamReader : IReader, IAsyncReader { ... }          // in std
public struct StreamWriter : IWriter, IAsyncWriter { ... }
```

An interface is used in three forms, the three forms every value has. No new kind of ownership comes with it:

```
Result<long, IoError> copy(ref IReader source, ref IWriter target) {   // lent: any reader, any writer
    var buffer = byte[65536]
    long total = 0
    while true {
        var got = try source.readBytes(ref buffer)
        if got == 0 {
            return Ok(total)
        }
        try target.writeBytes(buffer[0..got])
        total += (long)got
    }
}

var input = try File.open("data.gz")
var output = try File.create("data")
_ = try copy(ref input, ref output)                 // a StreamReader goes where a ref IReader goes
try output.close()

var targets = List<IWriter*>()                       // owned, on the heap, each of its own type
var log = try File.create("a.log")
targets.add(new log)                                // a StreamWriter* goes where a IWriter* goes
targets.add(new MemoryWriter())
```

A wrapper owns what it wraps through the interface, so it works over any reader:

```
public struct GzipReader : IReader {
    IReader* inner
    Decompressor state

    public GzipReader create(IReader* inner) {
        return GzipReader { inner = inner, state = Decompressor.gzip() }
    }

    public Result<nint, IoError> readBytes(ref this, ref byte[] buffer) { ... this.inner.readBytes(...) ... }
}

var conn = try TcpStream.connect("example.com:9000")
var unpacked = GzipReader(new conn)                 // a TcpStream is an IReader ([settled](#settled-on-5-december))
```

*Built so on 6 December 2026, and the same day taken into the library: the `Decompressor` that
`Gzip.reader(new conn, limit)` gives is such a wrapper, an `IReader` over any `IReader*`, so there is no
`GzipReader` of its own (choice [2995](../decisions/2026-12-06.md#the-library-behind-the-contracts-of-a-stream)).*

The same contracts make a database work the way `IDataReader` does; the [pilot](#the-pilot) writes it out.

## The rows

| Topic | Direction | Reason |
|---|---|---|
| <a id="declaring"></a>Declaring | `public interface IName { ... }` at the top level of a module, in PascalCase, holding only signatures of methods. Each method writes its receiver: `read this`, `ref this` or `this` (one that takes the value). `Self` names the type that implements it | C#'s notation, which [the syntax draft](../02-syntax-draft.md#generics-and-interfaces) gave the interfaces of the language on 12 November |
| <a id="names"></a>Names | Decided on 5 December 2026. The name of an interface is `I` and a name in PascalCase: `IReader`, `IComparable`; the async side of a contract puts `Async` after the `I`: `IAsyncReader`, `IAsyncWriter`. Any other name is an error whose hint is the name with its `I`. A struct, a union, an enum, an alias or a type parameter is never named `I` and a capital letter (`IoError` is a name like any other). The interfaces of the language take their `I` as well: `ICopyable`, `IClonable`, `IFormattable`, `IEquatable`, `IHashable`, `IComparable`, `IDisposable`, `IClosable`, `ISendable`, made by [a script](../../interpreter/tools/rename_interfaces.py) that can run again on a newer base | `ref IReader` beside `ref StreamReader` shows where a call goes through a table and where it does not, as `new` shows where memory is taken. One rule for every interface, the language's and the program's, and a rule of the compiler, not of `sg fmt` alone: only then is a reader sure that an `I` is an interface and that a name without it is not. Holding it by the naming rule, as C# does, was weighed on 5 December 2026 and not taken: a rule the compiler holds can be let go later without breaking a program, and one it does not hold cannot be brought in later without breaking some. `IAsyncReader` is C#'s order (`IAsyncDisposable`); an editor that matches by parts shows it for `IReader` too. The aim is not to follow C# but a name that reads well and means one thing |
| <a id="implementing"></a>Implementing | A struct, a union or an enum names the interface after `:` with the interfaces of the language, and writes every method with the same signature; a missing or a different one is an error that shows the signature to write. Nothing is implemented outside the type (`extend` stays deferred). The editor offers the fix as one action, "implement `IReader`": it writes each missing method with its signature and the body `notImplemented()` ([below](#not-implemented)). *Built on 6 December 2026 (choice [2935](../decisions/2026-12-06.md#notimplemented-and-the-methods-an-editor-writes)): the methods go at the end of the type's body* |  Named, not found by shape as in Go: a type does not implement an interface by accident, and the message can say what is missing. It follows that the contracts the packages share must be in `std` from the preview on, since a type of `std` cannot take an interface of a package later. The action is C#'s "Implement interface" |
| <a id="not-implemented"></a>`notImplemented()` | A function of the language that gives no value, as `exit` gives none, so it stands where any value is needed. Reached while the program runs, it is a panic that names what is not written: `not implemented: GzipReader.readBytes of IReader`. The editor marks each `notImplemented()` as a warning; `sg run`, `sg test` and a build for debugging take the program; `sg build --release` refuses it, and its error lists every `notImplemented()` with its line. *Built on 6 December 2026 (choices [2931 to 2934](../decisions/2026-12-06.md#notimplemented-and-the-methods-an-editor-writes)): a method no interface asks for says its type alone, a function its name; every one of the program counts, in a function nothing calls too* | A body that fails until it is written keeps a method from being forgotten, as C#'s `throw new NotImplementedException()` does. `todo` says too little; `notImplemented` says what C#'s exception says, as a function of SG, in camelCase like `exit` and `panic`. C#'s and Rust's (`todo!()`) fail only when the program reaches them, which can be in production. The safe default of SG moves the failure to the build that is shipped: a method can be left unwritten while one works, never in what is released |
| <a id="what-an-interface-does-not-hold"></a>What an interface does not hold | No fields, no functions of the type (no `create`), no associated types, no method with type parameters, no operators. A method may come with its body, which a type that does not write it takes ([choices 3855 to 3861](../decisions/2026-12-20.md#methods-of-an-interface-with-a-body), [the row](../rules/types.md#a-method-of-an-interface-with-a-body)) | Each is a second concept. A body lets a published interface gain a method without breaking the types that name it, which nothing else does |
| <a id="interfaces-over-interfaces"></a>Interfaces over interfaces | With `std` one level deep. `interface IWriter : IClosable`, `interface IStream : IReader, IWriter`: an implementing type implements every one named, and names only `IStream`. A value of `IStream` goes where an `IReader` goes, with nothing written. Two interfaces named that have a method of one name and one signature are met by one method; of one name and two signatures, it is an error where the interface is declared (there is no `IReader.readBytes` written apart, as C# has; it is a door left open, [choice 2908](../decisions/2026-12-05.md#an-interface-of-the-programs-own)). An interface over one of the language (`interface IShape : IFormattable`) gives it to the type that names `IShape` the same way, with nothing more written (decided on 5 December 2026, built with the three forms). A published interface does not gain an interface over it, as it does not gain a method ([growing a contract](#growing-a-contract)) | Small interfaces put together, as Go's `io.ReadWriter` and C#'s `IList<T> : ICollection<T>`. It costs nothing at a call ([in compiled code](#in-compiled-code)): an interface has no fields and no bodies, so there is no state to share and no diamond to settle, which is what makes it hard in C++. Its cost is in design: a tree of interfaces many levels deep (Java's streams) is the trap, so `std` keeps its own one level deep |
| <a id="three-forms"></a>Three forms | `read I` and `ref I` lend any value whose type implements `I`; `I*` owns one on the heap. A value goes into these forms where it is given, with nothing written: a `ref StreamReader` where a `ref IReader` is asked for, a `StreamReader*` where an `IReader*` is. The borrow rules are those of `read T`, `ref T` and `T*` | The forms SG has. Rust writes `&dyn`, `&mut dyn` and `Box<dyn>` |
| <a id="an-owner-holds-no-borrow"></a>An owner holds no borrow | A type that carries a borrow (`StreamReader<from conn>`) goes into `read I` and `ref I`, never into `I*` | An `I*` hides its type, so it cannot say what it borrows from. Rust needs `Box<dyn Trait + 'a>` for it |
| <a id="self-and-the-forms"></a>`Self` and the forms | An interface that names `Self` outside `this` (`IComparable`'s `read Self other`) is asked for only after `where`. Written as a type, it is an error whose note says why and points to `where` | Through an `I` the type behind it is not known, so two values cannot be checked to be of one type. Rust's rule of "dyn compatible" traits, cut to one sentence |
| <a id="which-form"></a>Which form | A parameter takes the interface as a type (`ref IReader`). `where T : IReader` is for code that has to keep the type: give back the same type, hold a `List<T>`, or a loop so hot that one call through a table shows | One way is the plain one, and the other is there for a reason that can be named. Rust leaves the choice open, and libraries are written both ways |
| <a id="leaving"></a>Leaving | When an `I*` ends, the `dispose` of the type behind it runs and its memory is freed. An interface that names `IClosable` makes the [closing check](../rules/input-output.md#closing-a-writer-checked) hold for a local `I*` as for a local `StreamWriter`; `close(this)` is called on an `I*` that is owned, never on a `ref I` | The rules a value of the type has, through the interface |
| <a id="another-task"></a>Another task | `interface IConnection : ISendable` asks every type that implements it to be `ISendable`, so an `IConnection*` can go to another task. An `I*` whose interface does not name `ISendable` stays in its task | The compiler cannot see the type behind an `I*`, so the interface promises it |
| <a id="async-methods"></a>Async methods | An interface can have `async` methods, and each of them lends `this` (`read this` or `ref this`): an async method that takes `this` is an error in an interface. So a call through the interface is always awaited where it is written, as [an async method that lends `this`](../rules/concurrency.md#async-methods) is today. *Built on 6 December 2026 (choices [2936 to 2938](../decisions/2026-12-06.md#async-methods-of-an-interface)), with the default values of parameters (2939). The example above declares `closeAsync(this, ...)`, which this row refused: since every such call is awaited where it is written by a rule of its own (2938), an async method of an interface takes `this` too ([choice 2942](../decisions/2026-12-06.md#an-async-method-of-an-interface-may-take-this))* | It is what makes the call cheap: [below](#what-an-async-call-through-an-interface-costs) |
| <a id="sync-and-async-apart"></a>Sync and async apart | The sync and the async side of a contract are two interfaces, `IReader` and `IAsyncReader`. A type that has both implements both. A function that needs either is written once for each (`copy`, `copyAsync`) | One interface with both would make every implementer write a side it may not need; C# took that road with its class `Stream` and gives sync-over-async in its place. The cost, two helpers instead of one, is what `readLine` and `readLineAsync` cost already |
| <a id="growing-a-contract"></a>Growing a contract | Within one major version of a package, a published interface does not gain methods or interfaces over it, since each would be a method every type that implements it lacks; a new major version may. What comes later comes as a new small interface beside it (`ISeekable`), and code asks for it where it needs it | `IDbCommand` froze in .NET 1.0 and never had an async method; async came through the base class `DbCommand`, since an interface could not grow. Go does the same with `io.WriterTo` |
| <a id="generic-interfaces"></a>Generic interfaces | `interface ISource<T>`: deferred until a program needs one, with the [`for` pattern](../deferred.md#for-pattern) | No program of the pilot needs one |
| <a id="asking-for-another-interface"></a>Asking for another interface | `if w is ISeekable s` on a `ref IWriter`: deferred until after the pilot, but the table of each type keeps its identity from the start so that it can come without a change | Go's type assertion. It is how a small interface that comes later is found ([growing a contract](#growing-a-contract)) |

## In compiled code

- `read I` and `ref I` are two words, the address of the value and the address of the table of its type for `I`;
  `I*` is the same two words and owns the value. Passed by value, as a slice is.
- The table of a type for an interface is one static block: the size and the alignment of the type, its `dispose`
  (or none), its identity, then one address for each method in the order the interface declares them, then the
  addresses of the tables of the same type for the interfaces it names. Nothing is allocated for it.
- An interface over others repeats their methods in its own table, so a call of `readBytes` through an `IStream` is
  the same one call through a table as through an `IReader`. An `IStream` given where an `IReader` is asked for takes
  the address of the type's `IReader` table from its own: one load, no allocation. The cost of a tree of interfaces
  is a few more static tables, made only for the pairs of a type and an interface the program uses.
- A call through `I` loads the address from the table and calls it: one call the CPU cannot see through.
- An async method has in the table the size of its frame and the address of its start. Its frame cannot lie in the
  caller's frame, since the caller does not know how large it is. So each `await` of a call through an interface
  keeps a place in the caller's frame: an address and a size. The first call allocates the frame there, a larger one
  later grows it, and every other call uses it again; it is freed when the caller's frame ends. Since such a call is
  always awaited where it is written, one frame is enough for each place.
  *As built (choice [2940](../decisions/2026-12-06.md#async-methods-of-an-interface)): the place is one room for
  the whole calling function, and it lies on a stack the task keeps, not in a block of the heap of its own. A
  block for each caller is allocated again at every call of a method that itself awaits through an interface,
  which is what a wrapper does; on the stack of the task nothing is allocated after the first calls, however
  deep one is inside another ([measured](#measured-on-the-c-that-sg-writes)).*
- In the interpreter a value of an interface is the value and its type, and a call is found by name.

As built (choice [2928](../decisions/2026-12-05.md#an-interface-as-the-type-of-a-value)), with what the
building added: the table holds what drops a value twice, at once and as a step of the list that drops deep
values, so that a chain owned through an interface is let go of on a small stack; its identity is the name of
the type; it holds the tables of the same type for every interface under its own, near and far; and the
address it holds for a method is of a function made for the method of the type, which takes the value where
it lies, so that every call is of a type of C that matches. An `I*?` is the two words and a flag for now.
A table has a place only for a method the program calls through the interface
([choice 4678](../decisions/2027-01-01.md#a-table-holds-what-is-called-through-it)), so a method added to a
contract of `std` costs nothing to the programs that do not call it.

## What an async call through an interface costs

Measured on 5 December 2026 on a Mac with Apple silicon, the release build of `main` at 1dc62398, the median of
seven runs. A call that does almost nothing is the worst case, since the cost of the call is all there is:

| How the call is made | One call |
|---|---|
| `await` in place (what `where T : IAsyncReader` gives) | 1.2 ns |
| A task started and awaited, today's SG (the most a call through the interface could cost) | 1.2 + 14.4 ns |
| The same, when the function does about 37 ns of work | 36.6 + 17.8 ns (1.49 times) |
| A model in C: the frame allocated with `malloc` and freed at each call, called through a table | 10.8 to 12.1 ns |
| A model in C: the frame kept in the caller and used again, called through a table | 0.9 to 1.0 ns |
| One `read` of 4 KB from `/dev/zero`, for scale | 370 ns |

With a frame allocated at each call, a call through the interface costs about 11 ns more, which is 3% of the
smallest call of the system. With the frame kept at the place of the `await`, it costs what a call in place costs.
The direction takes the second, and the pilot measures it again on the C that SG writes.

### Measured on the C that SG writes

Measured on 6 December 2026 with the third step of the pilot, on the same machine, `sg build --release`, the
median of seven runs of 100,000,000 calls of a method that does almost nothing:

| How the call is made | One call |
|---|---|
| A call that is not async, on a type that is known | 0.3 ns |
| `await` in place, on a type that is known | 1.4 ns |
| `await` through an interface | 2.1 ns |
| `await` through an interface of a method that awaits another in place (a wrapper of a type that is known) | 2.9 ns |
| `await` through an interface of a method that awaits another through an interface (a wrapper of any type) | 6.8 ns |
| The same, two wrappers deep | 11.4 ns |

A call through an interface costs 0.7 ns more than one in place: two calls through the table, one that starts
the method and one that runs it. A wrapper costs about 4 ns more for each level through an interface: its
frame takes its own room from the stack of the task at each call and gives it back. Built first as the
direction wrote it, a block of the heap for each calling function, the same three lines were 2.0, 13.3 and
28 ns (one run each): the block of a wrapper was allocated and freed at every call, the 11 ns the direction
had measured for an allocation.

The program has an interface with one async method, three types that have it (the method that does almost
nothing, a wrapper that holds a value of the type that is known, a wrapper that owns a value of the
interface) and a loop of 100,000,000 calls in an async function; which type is behind the value is chosen by
the arguments of the program, so the C compiler cannot see the call.

## The renaming

*Done on 5 December 2026 (choices [2898 to 2903](../decisions/2026-12-05.md#the-interfaces-take-their-i)):
3,548 names in 827 files, the two hints mended as below, and with it the rule that keeps the `I` for interfaces.
What follows is the plan as it was written before.*

The first step, alone in its own pull request on a quiet `main`: the nine interfaces of the language take their `I`
(`ICopyable`, `IClonable`, `IFormattable`, `IEquatable`, `IHashable`, `IComparable`, `IDisposable`, `IClosable`,
`ISendable`). [`interpreter/tools/rename_interfaces.py`](../../interpreter/tools/rename_interfaces.py) does it in every
file git tracks, whole words only, and leaves the records of each day (`design/decisions/`) as they were written.
`--check` counts without changing. It can run again on any newer base.

Tried on 5 December 2026 on a copy of `main` at 1dc62398, then taken back: 3,095 names in 724 files, the
compiler built, and `cargo test --release` failed only in the golden outputs, as expected. What the trial taught,
for the pull request:

1. **Regenerate the golden outputs** with `UPDATE_GOLDEN=1 cargo test --release --test golden`. 130 `.out` files
   change. Every change was checked: a caret one longer under a name (27 lines), a column moved by one (7), and
   "a" made "an" by the compiler's own article (``an `IDisposable` ``). Nothing else.
2. **Two hints break, and the script cannot mend them.** The name nearest to a misspelt interface is found by the
   distance of letters, and the `I` adds one: `Copyabel` no longer found `ICopyable`. And the hint for a type
   parameter named after an interface said `TIComparable`. Both are mended by comparing names without the `I`; in
   `diag.rs`, beside `nearest`:

   ```rust
   /// The closest interface, for "did you mean": names are compared without the `I` every
   /// interface starts with, so `Copyable`, written as it was before the `I`, and `Copyabel` both
   /// find `ICopyable`.
   pub fn nearest_interface<'a>(name: &str, candidates: impl Iterator<Item = &'a str>) -> Option<&'a str> {
       let wanted = without_interface_i(name);
       let limit = (wanted.chars().count() / 3).max(1);
       candidates
           .map(|c| (distance(wanted, without_interface_i(c)), c))
           .filter(|(d, _)| *d <= limit)
           .min()
           .map(|(_, c)| c)
   }

   /// A name without the `I` an interface starts with: `IComparable` is `Comparable`, `IoError` is
   /// itself.
   pub fn without_interface_i(name: &str) -> &str {
       let mut chars = name.chars();
       match (chars.next(), chars.next()) {
           (Some('I'), Some(second)) if second.is_ascii_uppercase() => &name[1..],
           _ => name,
       }
   }
   ```

   and in `check.rs` the two calls of `nearest` that look for an interface (in the `where` of a function and after
   the `:` of a type) call `nearest_interface`, and the hint of a type parameter is
   ``format!("another name, as `T` or `T{}`", without_interface_i(&param.name))``. With them,
   `error_interface_unknown.out` keeps its hint `ICopyable` and `error_generic_name_of_interface.out` says
   `TComparable`.
3. **A new test** for a program written with the old name: `tests/cases/error_interface_without_i.sg`

   ```
   struct Point : Copyable {
       int x
       int y
   }

   void main() {
       print(1)
   }
   ```

   prints

   ```
   error: there is no interface named `Copyable`
     --> error_interface_without_i.sg:1:16
    1 | struct Point : Copyable {
      |                ^^^^^^^^
     hint: `ICopyable`
   ```

4. **Not the renaming:** `panic_async.sg` under the thread sanitizer once lost its line `waiting` (the panic held
   the output first). The program has none of the names, and it passed in the run before; it was a race in the test,
   whose task could panic before `main` printed, and since 26 December 2026 the line is printed before the task starts.
5. Still to do in the same pull request: the rule that a name of `I` and a capital is kept for interfaces, the
   decision rows and pages that name the interfaces in prose (the script changes their words, not their sentences),
   the site, and the grammars of the editors, which the script covers as text but which should be tried in VS Code
   and Zed.

## The pilot

Built on a branch of its own, after the generic structs of the slice that is open there are merged, since
both change `check.rs` and the meaning of `where`. Its order:

1. **Declaring, and `where`.** `interface`, `: IName` on a type, the check of the signatures, interfaces over
   interfaces; an interface of your own after `where`, compiled as the interfaces of the language are.
   *Built on 5 December 2026 (choices
   [2904 to 2913](../decisions/2026-12-05.md#an-interface-of-the-programs-own)). Left for the steps after
   it: an interface over an interface of the language, where the type that names it has that one too, by
   naming it alone (built with step 2); async methods and the default values of their parameters (step 3).*
2. **The three forms.** `read I`, `ref I`, `I*`, the value given into them, the tables in C, `dispose` through the
   table, `IClosable` and `ISendable` on an interface.
   *Built on 5 December 2026 (choices
   [2915 to 2930](../decisions/2026-12-05.md#an-interface-as-the-type-of-a-value)), with an interface over
   interfaces of the language. Left for later, each told by its message: a value written as text, compared
   or copied through an interface, `shared I`, and asking a value of an interface for another interface.*
   *The action of the editor that writes the methods a type lacks, and `notImplemented()`, were built after
   it on 6 December 2026 (choices
   [2931 to 2935](../decisions/2026-12-06.md#notimplemented-and-the-methods-an-editor-writes)).*
3. **Async methods.** The frame kept at the place of the `await`; measured against the table above.
   *Built on 6 December 2026 (choices
   [2936 to 2941](../decisions/2026-12-06.md#async-methods-of-an-interface)), with the default values of
   parameters. The frame lies on a stack the task keeps, which the measurement led to. An async method takes
   `this` too (choice [2942](../decisions/2026-12-06.md#an-async-method-of-an-interface-may-take-this)). Left
   for later: an iterator function in an interface.*
4. **The contracts of `std`.** `IReader`, `IWriter`, `IAsyncReader`, `IAsyncWriter` on `StreamReader`, `StreamWriter`,
   the standard streams and the reader of a connection. The first program: the gzip of a socket written to a file,
   over any reader and any writer.
   *Its first part was built on 6 December 2026 (choices
   [2943 to 2946](../decisions/2026-12-06.md#the-contracts-of-a-stream-on-the-streams-of-the-language)):
   `IReader`, `IWriter` and `IAsyncReader` in the language, on its streams, and a call through an interface
   that reaches a method of a library. Its second part the same day (choices
   [2947 to 2951](../decisions/2026-12-06.md#a-connection-is-a-reader-and-a-writer)): `IAsyncWriter`, closed
   with `closeAsync`; `TcpStream` and `UnixStream` behind the four contracts, a local connection still ending
   by itself; and their `receive`, `send` and `sendPieces` named `readBytes`, `writeBytes` and `writePieces`.
   Its last part the same day (choices
   [2952 to 2954](../decisions/2026-12-06.md#the-gzip-of-a-connection-written-to-a-file)):
   `IoError.InvalidData`, a `GzipReader` over any reader, and the first program, which reads as it was
   written here before the compiler could take it, but for the limit a `GzipReader` is given. The contracts
   are measured against Rust's `dyn Read` and Zig's `Io.Reader` in
   [the library against Rust and Zig](../../benchmarks/library.md#streams).*
   *After the database, the same day, the library took the contracts where it reads or writes a stream
   (choices [2994 to 3004](../decisions/2026-12-06.md#the-library-behind-the-contracts-of-a-stream)): the
   `GzipReader` became the `Decompressor` of `Gzip.reader`, and the first program now writes
   `Gzip.reader(new conn, limit)`.*
5. **A database.** A package `sql` that holds only contracts, and two drivers: SQLite through C, and one in memory.
   The second program runs the same code on both, chosen by the address it is given.
   *Built on 6 December 2026 (choices
   [2955 to 2960](../decisions/2026-12-06.md#a-database-behind-three-interfaces)): the package `sql`, and the
   two drivers as modules of `interpreter/examples/sql`. The values of a statement became a slice with the
   default value `{}`, which a slice parameter may have since then, so the program writes a statement
   without values with its text alone; the program as it runs is with the choices. The same day the package
   became the module `std.sql`, named with no `use sql`, and its `open` is `Sql.open`
   ([the modules inside `std`](../decisions/2026-12-06.md#the-modules-inside-std)); the
   sketch below keeps the lines it was written with.*

If either program reads worse than it would in Rust or C#, the direction is wrong, and it is changed before
anything goes into `main`.

### The second program, written before the compiler

```
// The package sg-lang.org/sql: contracts only. There are no globals in SG, so there is no list of drivers that
// registers itself (Go's sql.Register); the program gives its drivers.

public union DbValue : IFormattable {
    Null
    Integer(long value)
    Real(double value)
    Text(string value)
    Bytes(List<byte> value)
}

public union DbError : IFormattable {
    NoDriver(string address)
    CannotConnect(string message)
    Statement(string message)
    Constraint(string message)
    Io(IoError cause)
}

public interface IDriver : ISendable {
    read string scheme(read this)                                  // "sqlite", "memory"
    Result<IConnection*, DbError> open(read this, read string address)
}

public interface IConnection : ISendable {
    Result<long, DbError> execute(ref this, read string text, read List<DbValue> args)   // rows changed
    Result<IRows*, DbError> query(ref this, read string text, read List<DbValue> args)
}

public interface IRows {
    Result<bool, DbError> next(ref this)                          // false after the last row
    nint columns(read this)
    read string name(read this, nint column)
    read DbValue value(read this, nint column)                    // a panic past the last column
}

public Result<IConnection*, DbError> open(read List<IDriver*> drivers, read string address) {
    for driver in read drivers {
        if address.startsWith($"{driver.scheme()}:") {
            return driver.open(address)
        }
    }
    return Error(DbError.NoDriver(address))
}
```

```
// A program. sqlite and memory are two packages of the community, each with a type that implements IDriver.
use sql
use sqlite
use memory

Result<void, DbError> main(List<string> args) {
    var drivers = List<IDriver*> { new SqliteDriver(), new MemoryDriver() }
    var db = try sql.open(drivers, args[0])                // "sqlite:app.db" or "memory:"

    _ = try db.execute("create table jobs (title text, salary integer)", List<DbValue>())
    _ = try db.execute("insert into jobs values (?, ?)",
        List<DbValue> { DbValue.Text("backend"), DbValue.Integer(90000) })

    var rows = try db.query("select title, salary from jobs", List<DbValue>())
    while try rows.next() {
        print($"{rows.value(0)}: {rows.value(1)}")
    }
    return Ok()
}
```

## The library behind the contracts

*Decided on 6 December 2026 (choices 2994 to 3000), after the contracts and the database were built: where the
library reads or writes a stream of bytes, it takes the contract, not a type of its own.*

| Module | What it takes | Built |
|---|---|---|
| Streams in memory | `MemoryReader(List<byte>)`, an `IReader`, an `IAsyncReader` and an `ISeekableReader`; `MemoryWriter()`, an `IWriter` and an `IAsyncWriter`, whose `take(this)` gives its bytes and so closes it (2994) | 6 December 2026 |
| A writer takes what a reader has | `writeFromAsync(ref source, length)` of every `IAsyncWriter` and `remainingBytes()` of every `IAsyncReader`, both written with a body, so that no type that has the contract changes; a file goes to a connection by the system itself (4675). What a program does not call of them it does not carry (4678) | 1 January 2027 |
| A reader that is lent is put back | `seek(to)` of every `IAsyncReader`, written with a body that gives `NotSeekable`: who is lent a reader puts it back where it stood, so that the body of a request is sent again whole (4674) | 1 January 2027 |
| Compression | `Deflate`, `Zlib` and `Gzip` read an `IReader*` and write an `IWriter*`. The `Decompressor` is an `IReader` and keeps `readSome` with its `CompressError`; the `Compressor` is an `IWriter`, and its `flush` is zlib's `Z_SYNC_FLUSH`. `GzipReader` goes (2995). The decompressor opens what has come before it reads more, and gives the bytes opened before an error first (3001, 3002). Behind `IReader` a reader gives what is there: a `StreamReader` as its `readSome` does, the `Decompressor` what it has opened (3003). A gzip or a zip written into memory waits (3004) | 6 December 2026 |
| Zip | `ZipReader.of(ISeekableReader*)`, `copyTo(ref IWriter)`, `ZipWriter.create(IWriter*)`, `addFrom(ref IReader)`. `ISeekableReader : IReader { seek }` is new, on a `StreamReader` of a file and on a `MemoryReader`, so an archive in memory is read (2996) | 6 December 2026 |
| HTTP | `IStream : IReader, IWriter, IAsyncReader, IAsyncWriter`, with `writePieces` and `writePiecesAsync` (2997), `closeSending` and `closeSendingAsync` (3463), and `ISendable`, so a connection and what holds it go to another task (3005). `HttpConnection` owns its stream, so it is `IClosable` and closed with `closeAsync`. Measured A/B against the server as it was, a connection over an `IStream*` cost 1.5% of the processor's time for each answer, so it is generic, `HttpConnection<S> where S : IStream`, and costs nothing that shows; a stream chosen at run time goes through a struct of the program's own (3006) | 6 December 2026 |
| A handler of HTTP | `IHttpHandler` waits for TLS and a client of HTTP, and comes with a program that routes (2998) | later |
| Log | No `ILogWriter` (2999, 3008): a writer behind an interface lives in a static, so it could own no file, could take no lock of its own, and would have made every line a `lock` that a `lock` block may not take. `Log.toFile(path)` and `Log.toFileAsync` send the lines to the end of a file the runtime holds, one write a line, and `Log.toStandardError()` back (3009, 3012); a line the file does not take goes to the standard error, the first of them told there (3010). JSON lines, lines kept for a test and the logs of the system wait (3011). *Changed on 21 December 2026:* an output of the program's, `ILogOutput`, given the lines in batches on a task that a `LogFeed` holds and ends (3977, 3980, 3987), and the lines written a batch at a time, in their order among what the program writes (3981, 3986) | 6 December 2026 |
| The rest | `hash`, `random`, `time`, `files` (no `IFileSystem`), `json`, `encoding`, `os`, `net`, `regex`, `unicode` and `commandline` stay as they are (3000) | |

## How it was measured

Each program built with `sg build --release` from `main` at 1dc62398, run seven times, the median kept. `tiny`
loops 100,000,000 times over `return (long)(i % 1000) + 1`; `medium` 10,000,000 times over a loop of 256 steps
(`s += (long)((k ^ i) & 7)`). Three forms of the same call:

```
long work(int i) { ... }                    // sync: total += work(i)
async long work(int i) { ... }              // in place: total += await work(i)
async long work(int i) { ... }              // a task: var t = work(i); total += await t
```

| Program | sync | in place | a task |
|---|---|---|---|
| tiny | 0.029 s | 0.124 s | 1.565 s |
| medium | 0.378 s | 0.366 s | 0.544 s |

The model in C (`cc -O2`, three runs of 100,000,000 calls): a frame of 64 bytes in the caller and a direct call;
a frame of the size a table gives, taken with `malloc`, called through the table and freed; and the same frame kept
by the caller and used again when large enough. The table is read through a `volatile` pointer so that the C
compiler cannot see the call. One `read` of 4 KB from `/dev/zero`, two million times, gave 369 and 373 ns.

## Settled on 5 December

Four questions the first draft left open, decided on 5 December 2026:

| Topic | Decision | Reason |
|---|---|---|
| <a id="rows-own-what-they-need"></a>Rows own what they need | `query` gives an `IRows*` that owns what it needs: a driver keeps the inside of its connection `shared`, and the rows hold one more owner of it | The contract stays plain and an `IRows*` can be passed on, as a `DbDataReader` in .NET and `Rows` in Go. Rows that borrow their connection would let the compiler enforce one result read at a time on a connection, which MySQL's and Postgres's protocols ask for, but they need an interface given back as a borrow, a rule of its own; it can come later without breaking this |
| <a id="a-stream-socket-is-a-reader-and-a-writer"></a>A stream socket is a reader and a writer | `TcpStream` and `UnixStream` implement `IReader`, `IWriter`, `IAsyncReader` and `IAsyncWriter` themselves, so `new conn` goes where an `IReader*` is asked for. Their `receive` and `send` are named `readBytes` and `writeBytes` (and the async forms), so there is one way; `UdpSocket` keeps `receive` and `send`. `conn.reader()` stays, for lines | Rust's `TcpStream` is `Read` and `Write`, Go's `net.Conn` is an `io.Reader`, C#'s `NetworkStream` is a `Stream`. The names now mean something: a stream is read and written, a datagram, a message that comes whole, is received and sent |
| <a id="invalid-data"></a>`IoError.InvalidData` | One more variant of `IoError`, carrying nothing: data that broke the rules of its format, as a wrapper meets it (a broken gzip, a TLS record that is not one) | Rust's `ErrorKind::InvalidData`. A wrapper that implements `IReader` can say only what an `IoError` says |
| <a id="iclosable-stays-a-marker"></a>`IClosable` stays a marker | `IClosable` holds no method: it says that a value is closed before it ends, which the compiler checks, and that it has a `close(this)` that gives a `Result`. An interface that needs `close` with one signature writes it, as `IWriter` does | `close` gives what its type gives: `Result<void, IoError>` for a writer, `Result<List<byte>, ZlibError>` for a `Deflater`, so one signature cannot hold them all |

## After the review

Noted on 5 December 2026, to be talked over after the preview:

- **The rich error of a wrapper.** With `IoError.InvalidData` a wrapper says only that the data was wrong: what a TLS
  handshake met, or which rule of gzip broke, is lost. Interfaces can carry it: a variant `IoError.Wrapped(IError*)`
  that holds an error of any type implementing an interface of errors (its text, and the error under it), as Rust's
  `io::Error::other` and Go's wrapped errors do. It needs an `IError` of the language first, and a look at what
  `match` on an `IoError` then means.
