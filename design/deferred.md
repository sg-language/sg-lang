# Deliberately deferred

- **comptime:** a const given the value of a call was built in the hundred-and-fourth slice and taken out in the hundred-and-forty-fifth (["No call in a const"](rules/types.md#no-call-in-a-const), choice 1606); a value a function finds is a `static`. The rest of comptime, making types when the program is compiled (Zig's way to generics), stays out.
- **Not in the first version:** macros. Async was in this line until 14 November 2026; its direction is now decided ([Async, the direction](directions/async.md)), and it is built after threads.
- **After the preview (decided on 11 December 2026, narrowed on 16 December 2026):** the parts of [the foundation](directions/foundation/README.md#before-the-preview) that a program can do without at first, among them WebSocket, the translation of messages, the metrics, the traces and what of the log is not its door ([choice 3984](decisions/2026-12-21.md#the-door-of-the-log)), and several processes of the server, and any feature of the language that would serve `std` alone ([choices 3304 to 3306](decisions/2026-12-11.md#what-is-built-before-the-preview), [3392](decisions/2026-12-12.md#a-template-made-at-once), [3583 and 3584](decisions/2026-12-16.md#the-last-large-work-before-the-preview)). The framework, routing and the middleware of HTTP are not built in `std` at all: they leave it for packages ([choices 3838 to 3845](decisions/2026-12-20.md#what-std-gives-and-what-leaves-it)).
- **After the review (5 December 2026):** the rich error of a wrapper, `IoError.Wrapped(IError*)`, set out in [interfaces, after the review](directions/interfaces.md#after-the-review).
- **Before the preview (decided on 5 December 2026):** an `interface` of your own, used as a type too (`read IReader`, `IWriter*`): [Interfaces of your own, the direction](directions/interfaces.md). Built so far: the `I` every interface is named with ([names of interfaces](rules/types.md#names-of-interfaces)), declaring an interface, a type that has it and a `where` that asks for it ([an interface of your own](rules/types.md#an-interface-of-your-own)), and the interface as the type of a value, `read I`, `ref I` and `I*` ([an interface as a type](rules/types.md#an-interface-as-a-type)). The editor writes the methods a type lacks, each with the body `notImplemented()`, which a build for release refuses ([`notImplemented()`](rules/errors.md#not-implemented)). An interface declares async methods and default values of parameters ([async methods of an interface](rules/types.md#async-methods-of-an-interface)). The contracts of a stream are in the language, `IReader`, `IWriter`, `IAsyncReader` and `IAsyncWriter`, on its own streams and on the connections of the network ([the contracts of a stream](rules/input-output.md#the-contracts-of-a-stream)). The first program of the direction, the gzip of a connection written to a file, runs ([`Gzip.reader`](../interpreter/src/std/compression/README.md)), and so does the second, a database behind three interfaces ([`Sql`](../interpreter/src/std/sql/README.md)). Compression and zip take any stream, and bytes in memory are a stream ([the library behind the contracts](directions/interfaces.md#the-library-behind-the-contracts)).
- **After the first version:** implementing an interface outside the definition of the type (`extend`), associated types, operator definitions, constant parameters, a variable that `is not` opens into the outer scope, a `sync` that pushes the data to disk after `close` (`Flush(true)` in C#), generic type aliases (`alias Link<T> = shared checked T`), lazy list chains (like LINQ). *(11 December 2026, [choice 3307](decisions/2026-12-11.md#what-is-built-before-the-preview): none of what an interface may gain comes before the preview, `extend`, associated types, operators and constant parameters; `extend` is looked at first after it, with what the programs of the preview show. A method with a body came before it ([choice 3847](decisions/2026-12-20.md#what-std-gives-and-what-leaves-it), built with [3855 to 3861](decisions/2026-12-20.md#methods-of-an-interface-with-a-body)).)* What a method with a body may still gain waits for after the preview, each added with no program changed ([choices 3858 to 3860](decisions/2026-12-20.md#methods-of-an-interface-with-a-body)): a method of a type that calls the body it replaces (Java's `IShape.super.area()`), a body an interface gives to a method of one it is over, a body in an interface that lends from a source, and a generic type taking a body that names `Self`.
- **Not yet (21 December 2026):** what a template lent may gain, each with no program changed ([choices 3988 and 3992](decisions/2026-12-21.md#a-template-lent)): a `Template<T>` of a type parameter, a `Template<R>` given where an `R` is asked for and made there, and a template lent held by a struct that borrows (`from`).

*Decided on 15 November 2026: no overloads, for now.* Two functions or methods do not share a name; a second form takes a
name of its own (`nextUlong()` beside `nextLong(low, high)`). An overload costs nothing at run time, since the call is
chosen when the program is compiled, but it meets the rules SG already has: a number takes the type it is used as, a
`byte` widens by itself and a value goes where a `T?` goes, so `f(5)` beside `f(int)` and `f(long)` would need the
ranking of conversions that C++ and C# have; the name of a function is a value (`apply(double, 5)`) and would stop
naming one; and a message would list candidates instead of saying what is missing. Go, Rust and Zig have none. If
the need grows, the doors are overloads by the number of arguments only, with no ranking, or default values of
parameters; both cost nothing at run time. The second was taken on 21 November 2026 (choices 1620 to 1623: "Default
values of parameters"), so that `toJson` and `Json.parse` take their options without new names.

*Deferred on 15 November 2026: properties.* A struct has fields, and what does work is a method: `text.length()`,
`source.token()`. A property (C#'s `get` and `set`) would look like a field and run code, so `x.y` would no longer
tell that it is cheap (`source.token` costs an atomic count); what a getter gives, owned or lent, would be a second
contract; and a setter has no place in memory, so `ref x.y` and `x.y += 1` would need rules of their own. The common
use, read from outside and written from inside, is a `public readonly` field. Talked through again if a real need
shows up.

*Deferred on 7 December 2026: a check on a field* ([choice 3084](decisions/2026-12-07.md#two-words-on-a-field-again)).
A check is code: a `create` that checks, a distinct type or an enum. A check read by one format alone holds on one
path of a value, so when a page of HTTP asks for one it comes as a word in front of a field, `public range(13, 120)
int age`, its bounds consts of the field's type and included, `_` leaving a side open, held wherever the field
gets a value, as a subtype of Ada holds its range: a value out of range that is known when the program is
compiled is an error; one read from a format is an error of reading (the code, the path and the message of
[the errors of reading](directions/foundation/fields.md#reading)); one the program gives while it runs is a panic
that names the type, the field, the bounds and the value, as an index outside a list is; and `ref` of the field
itself is an error, since the function given it could write any number there. Only a field with the word pays:
two comparisons where a value is not known when compiled.

*Deferred on 8 December 2026: an endpoint that asks for what it needs by its type* ([choice
3094](decisions/2026-12-08.md#the-state-of-a-program-and-commands-on-the-pool)). An endpoint takes the shapes of
[routing](directions/foundation/http-routing.md#what-an-endpoint-asks-for): what the request says, a body, `read`
the state of the program, and the context. The step after it lets each parameter be found by its type when the
program is compiled, as axum's extractors and ASP.NET Core's services are: `read DbSource db` the field of the
state of that type, and `ref Orders orders` a value made for the request by a function of `Orders`, once however
many ask for it, and let go of when the request ends (ASP.NET Core's scoped service). It needs the compiler to
write the call of a function given to the routes, and it comes when programs show the need; the shapes are then
the first it takes, so no endpoint written for them changes. A container found while the program runs (ASP.NET
Core's, actix-web's `Data<T>`) is not the way: a service missing would be found at the first request.

*Deferred on 17 December 2026: an end of the state that awaits* ([choice
3709](decisions/2026-12-17.md#the-start-and-the-end-of-a-program)). When a program ends, its state is let go of
by ownership: its fields are dropped and `dispose` runs, which awaits nothing. .NET's container calls
`DisposeAsync` of its singletons there. No type of `std` has an end that awaits today, and a program that has
one writes it as the tail of a work in the background, which ends after the server. It is looked at again when
the source of connections of [`sql.md`](directions/foundation/sql.md) is built, whose pool may want a goodbye to
the database: an interface of such an end, called after the work in the background, is then the question.

*Deferred on 8 December 2026: a pseudonym in the log* ([choice
3144](decisions/2026-12-08.md#what-the-log-writes-of-a-value-and-of-a-request)). A line writes the values it names,
so a value that must not be written but must be told apart has no way into a line: the email of a login that failed,
for an account that may not exist, counted to find who is guessing passwords. .NET's `HmacRedactor` writes the
HMAC-SHA256 of such a value under a key, the same text for the same value and nothing that leads back to it without
the key. In SG it would be a function of `std` that a line names, `{Log.pseudonym(email)}`, its key a `Secret` of
the settings. It comes when a program needs it, since the identifier of the user in each line ([proposal 2 of the
log](directions/foundation/observability.md#the-log)) tells the requests of users apart already.

*Deferred on 8 December 2026: what `_` takes of an open type* ([choice
3183](decisions/2026-12-08.md#open-unions-and-enums-as-built)). A `match` on an [`open`](rules/types.md#open-union-and-enum)
type of another package ends with `_`, so the variants a new version adds go there unseen: the program builds, and
nothing says that `_` now takes a kind of error it may want to handle. Rust's lint `non_exhaustive_omitted_patterns`
asks for each variant before the `_` and is not stable; Swift's `@unknown default` takes them too and warns when a
case known when the program is compiled is not handled, and SG has no warnings.
What may come is a hint of the editor over `_`, the variants it takes today, which costs a program nothing. It
comes when programs show the need.

*Deferred on 7 December 2026: another name for the tag of a union* ([choice 3088](decisions/2026-12-07.md#four-choices-of-json-before-its-part)).
A union is written in JSON with a member `"type"` that names its variant, `{"type":"Circle","radius":3}`; a
service that names it otherwise (`"kind"`, .NET's `"$type"`) is not read into the union directly. serde writes
the name on the type (`#[serde(tag = "kind")]`), .NET too (`[JsonPolymorphic]`); SG has no attributes. When a
program needs another name, it comes as a word on the union, as `as "name"` is on a field, so that a variant
whose field has that name is still an error found when the program is compiled; an option of the format would
name the tag of every union in a value at once, and could not be checked then.

*Deferred on 9 December 2026: a value read in place by one call* ([choice
3242](decisions/2026-12-09.md#the-start-of-the-part-of-json)). A type that borrows from its input is read from a
reader of JSON that lends, `var reader = Json.inPlace(ref body)` and then `Login.decode(ref reader)`. One call,
`Json.decodeInPlace<Login>(ref body)`, cannot be written: a type parameter that the result of a function names is
not a type that carries a borrow ([generics](rules/types.md#generics)). Rust writes it with a lifetime on the trait,
`Deserialize<'de>`, and a second trait for what owns its value, `DeserializeOwned`, which programs meet in their
errors. When programs show the need, the rule is widened for a result that borrows from a parameter the signature
names, and the call comes beside the reader; no program changes.

*Deferred on 11 December 2026: what reading in place copies and keeps* ([choices 3297 to
3303](decisions/2026-12-11.md#a-value-of-json-read-in-place)). A string with escapes is read into a text of the
reader and then written over where it lay, two copies where one would do, and each string written over is kept
until the reader ends, so that an error says its place in the text as it was sent: a tenth to a quarter of the
bytes of records. A decoder of escapes that writes straight over the input, and keeping nothing for a program
that asks for no place, wait for a program that is slowed or filled by them; neither changes a call.

*Deferred on 9 December 2026: a whole number past a `long` read into a `JsonValue`* ([choice
3233](decisions/2026-12-09.md#the-start-of-the-part-of-json)). It is an error of the value, `OutOfRange` ([choice
3268](decisions/2026-12-10.md#a-jsonvalue-read-through-decode)), and no longer the nearest `double`, which changed
the number without a word. A program that needs it reads into a type (a `ulong`, a
`decimal`) or reads tokens. A document read whole into a `JsonValue` that holds such a number is refused; when a
program needs it read, it comes as an option of `JsonOptions` that asks for the nearest `double`, off unless asked.
A variant that keeps the digits cannot come: `JsonValue` is not `open`.

*Deferred on 10 December 2026: the variants of unions inside unions found in one look ahead* ([a `JsonValue` read
through `decode`](decisions/2026-12-10.md#a-jsonvalue-read-through-decode)). A union whose member that names its
variant is not the first is looked ahead for, once for each union around it: a hundred unions inside each other,
each named last, are read at 316 ns a byte where one is read at 6, as many times the text as it is deep and never
more than `maxDepth` times. Only a type that holds itself through a union can be sent such a text, and a lower
`maxDepth` bounds it. When a program shows the need, the look ahead of the outermost keeps where the member of
each union inside it is, and the text is gone over twice whatever its depth; nothing a program writes changes.

*Deferred on 12 November 2026: generics of your own.* They cost nothing at run time, but they are the largest source of
concepts in the design (type parameters, `where`, your own `interface`, associated types, conditional `ICopyable`), and
eleven slices of the interpreter ran without them. `Result<T, E>`, `T?`, `List<T>`, `HashMap<K, V>` and `HashSet<T>`
are known to the compiler and stay generic; the built-in interfaces stay as names written after `:`. A container of your
own is written for the type it holds. If a real need shows up it is talked through with that example. The rows moved
out of [the decisions by topic](rules/README.md), as they were. *(5 December 2026, choices
[2812 to 2835](decisions/2026-12-05.md#a-function-with-type-parameters): generics of your own came back in their
smallest form, a function with type parameters first and a struct and a union with them after it. The rows
["Generics"](rules/types.md#generics) and ["Form of `where`"](rules/types.md#form-of-where) are back among the
decisions by topic. What stays deferred: associated types, a number as a
parameter, a generic alias, and the `for` pattern below, which is decided with `yield`. An `interface` of your
own was taken up the same day, to come before the preview: [the direction](directions/interfaces.md), whose
first steps are built.)*

*(5 December 2026, choices [2865 to 2888](decisions/2026-12-05.md#an-iterator-function): `yield` is here, as an
[iterator function](rules/statements.md#iterator-functions) that a `for` goes over. The `for` pattern below came
with it as its second step, by the names of the row and with no interface (choices 2882 and
[2890 to 2897](decisions/2026-12-05.md#a-for-over-a-type-of-your-own)): `for x in read t` is `for x in
t.readItems()` when the type has an iterator method of that name, `ref t` is `t.refItems()`, and `for x in t` is
`t.takeItems()`. It is among the decisions by topic now, as
["A `for` over a type of your own"](rules/statements.md#a-for-over-a-type-of-your-own). What stays deferred of the
row is the value that implements `Iterator<T>`: there is no iterator as a value.)*

| Topic | Decision | Reason |
|---|---|---|
| <a id="for-pattern"></a>`for` pattern | Works by pattern, like `foreach` in C#. `takeItems()` is called for `for x in xs`, `readItems()` for `read`, `refItems()` for `ref`, and the returned value implements `Iterator<T>`. If the value is already an `Iterator` it is used directly | It could not be written with an interface, because associated types and overloading on the receiver are deferred |
