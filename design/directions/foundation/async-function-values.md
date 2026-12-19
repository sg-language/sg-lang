# An async function kept as a value

*Part 3 of [the foundation](README.md). Written on 7 December 2026, gone over and decided on 16 December 2026: the
proposals numbered 1 to 9 here are [choices 3604 to 3612](../../decisions/2026-12-16.md#an-async-function-kept-as-a-value),
in their order, and 3613 and 3614 say how it is measured and in what slices it is built. Both slices are
built; the rules are [Async function value](../../rules/types.md#async-function-value).*

**On this page:** [What it is for](#what-it-is-for) · [Where SG stands](#where-sg-stands) ·
[How others do it](#how-others-do-it) · [The value](#the-value) · [Awaiting it](#awaiting-it) ·
[The rules that follow calls](#the-rules-that-follow-calls) · [Routing with it](#routing-with-it) ·
[What it does not do](#what-it-does-not-do) · [What the language gains](#what-the-language-gains) ·
[What it costs](#what-it-costs-and-how-it-is-measured) · [The slices](#the-slices)

## What it is for

Routing keeps, for each endpoint, the function that answers it, and runs the one a request picks:
`app.MapGet("/orders/{id}", GetOrder)` in ASP.NET Core, `Router::new().route("/orders/{id}", get(get_order))`
in axum, `mux.HandleFunc("GET /orders/{id}", getOrder)` in Go. The function waits (for a database, a file,
another service), so in SG it is an async function, and SG cannot keep one: an async function is not a value
([choices 392 to 394](../../rules/concurrency.md#async-and-locks-async-and-itself)).

The same need comes back wherever work is picked while the program runs: the handler of each kind of message
read from a queue, the commands of a program that wait, the steps of a pipeline put together when the program
starts. In each the functions are named and written at the top level, and only which one runs is not known
where the program is compiled.

The aim: an async function of the program kept in a variable, a field or a list, and awaited through it,
for what an async method of an interface costs, with nothing allocated for a call after a task's first calls.

## Where SG stands

- **A function value** ([`Func`](../../rules/types.md#function-value)) is the address of a named top-level
  function and nothing more: `ICopyable`, no heap, nothing captured. It is kept, put in a list, given to
  `Task.run` and to another task. A function that waits is not one.
- **An async function is not a value** (392 to 394). Awaited by its name, its frame lies in its caller's frame
  ([an async function in C](../../rules/concurrency.md#an-async-function-in-c)), so the size of the caller is
  known where it is compiled; through a value it would not be. For the same reason an async function that
  awaits itself, directly or through others, is an error.
- **An async method of an interface** ([choices 2936 to
  2942](../../decisions/2026-12-06.md#async-methods-of-an-interface)) already solved the frame whose size is
  known only while the program runs. The table of the interface holds, for each async method, the size and the
  alignment of the frame of the type's method, what puts `this` and the arguments in a frame, and what runs it.
  The frame lies on a stack the task keeps, blocks of the heap each twice the one below; a function that awaits
  through an interface takes one room there for all such calls and gives it back when it ends, so after its
  first calls a task allocates nothing for them. The call is awaited where it is written, and a method may
  await itself through the interface (2938), since its frame does not lie in its caller's. Measured: an
  `await` in place 1.4 ns, through an interface 2.1 ns, a wrapper through an interface 6.8 ns.
- **A lent async function** ([`read Func<A, async R>`](../../rules/types.md#lent-async-function), choices
  3039 to 3042) is a parameter of an async function and nothing else. It takes a lambda that awaits, a named
  async function, or a named function that does not wait, and is awaited where it is called or given on. It
  is compiled as a copy of the function for each function given, so it calls by name; it is never kept.
- **A lambda lives only as long as the call it is written in**
  ([lambda](../../rules/types.md#lambda), choices 3013 to 3022), and is never kept.

So an endpoint kept for later is written today as a struct with an async method of an interface:

```sg
interface IEndpoint {
    async Result<void, HttpError> handle(ref this, ref HttpContext ctx)
}

struct GetOrder : IEndpoint {
    async Result<void, HttpError> handle(ref this, ref HttpContext ctx) {
        OrderKey key = try ctx.readRoute<OrderKey>()
        Order order = try await findOrder(key, ref ctx)
        return await ctx.writeJson(order)
    }
}
```

It works, and costs what a call through an interface costs. What it costs is lines: a type and the signature
of the interface again for each endpoint, and in each the reading of what it asks for and the writing of what
it gives, by hand, since the interface fixes one signature for all of them. A hundred endpoints are a hundred
types. ASP.NET Core, axum and Go take a function, and the reading and the writing are done once, around it.

## How others do it

| | The value | What a call through it allocates |
|---|---|---|
| C# | A delegate (`Func<HttpContext, Task>`, `RequestDelegate`): an object on the heap holding a method and its target; a lambda that captures adds an object for what it captures. ASP.NET Core's minimal APIs wrap a handler of any signature in a `RequestDelegate` when the program starts, by code made at run time or, for native AOT, by a source generator | The state machine of the method is moved to the heap the first time it really waits; a `Task` too, unless it ends without waiting or a pooled `ValueTask` is used |
| Rust | Each `async fn` is a type of its own, of size zero. Kept beside others, it is boxed twice: `Box<dyn Fn(Req) -> Pin<Box<dyn Future<Output = Resp> + Send>>>`. axum's `Handler` is implemented for functions of up to sixteen arguments; `async fn` in a trait (1.75) goes through `dyn` only boxed | The future of every call, on the heap |
| Go | `func(w, r)`, a pointer to a function and what it captures; there is no async | Nothing for the call; each goroutine has a stack of its own that starts small and is copied when it grows |
| Kotlin | `suspend (A) -> R`, an object | The object of the state machine of each call of a function that can suspend |
| Swift | `(A) async -> R`; the pointer of an async function leads to a small record of the function and the size of its first frame; a closure that captures holds them on the heap | The frame is taken from the task's own allocator, a stack of slabs, and given back when the call ends: nothing from the heap after the first slabs |
| Zig, up to 0.10 | A pointer to a function; `@frameSize` gave the size of its frame even for a pointer known only at run time, and `@asyncCall` started it in a block the caller gave. Async was taken out in 0.11 and is being made again around an interface of input and output | What the caller gives |

There are three ways among them.

1. **A box for each call** (Rust, Kotlin, C# when the call waits). Simple, and an allocation on every
   request. The async methods of an interface were first built with a block of the heap taken at each call
   of a wrapper, on 6 December: 13.3 ns for a wrapper and 28 ns two deep, where the stack of the task gives
   6.8 and 11.4 ns.
2. **A stack for each task that grows** (Go). No frame has a size to know, since a call is a call on the stack.
   SG's tasks are machines with frames, not stacks, and stay so
   ([an async function in C](../../rules/concurrency.md#an-async-function-in-c)).
3. **The value carries the size of the frame, and the caller takes room for it where the task keeps its
   frames** (Swift, and Zig before 0.11). No allocation after the first calls. SG already does this for an
   async method of an interface (2940), and takes it here.

## The value

1. **`Func<A, async R>` is a type of value.** It is the notation of the lent one (3039) without `read`, with
   `async` in front of what the function gives, where an async function writes it (3616), and holds a named top-level async function, by the rules of [a function
   value](../../rules/types.md#function-value-details): not a method, not a function inside a struct, not
   `main`, not a function of the language, not a generic function.

   ```sg
   async Result<Order, HttpError> getOrder(OrderKey key, ref HttpContext ctx) {
       ...
   }

   Func<OrderKey, ref HttpContext, async Result<Order, HttpError>> handler = getOrder
   ```

   It is `ICopyable`, owns nothing and captures nothing. It goes where a `Func` goes: a variable, a field, a
   list, a map, a by-value parameter, what a function gives back, with `?` after it. It is not written as
   text and not compared with `==`, as a `Func` is not. `var f = getOrder` gives it its type. A lambda is not
   one, since it lives only as long as its call.

2. **A named function that does not wait goes in too,** as it goes to a lent one (3039): a handler that
   answers at once (a health check, a constant) is written without `async`. Awaited, it is called and has
   ended.

3. **Compiled, a value is one pointer** to a record the compiler writes once, in the read-only data of the
   program, for each function a program takes as a value: the size and the alignment of its frame, what puts
   the arguments in a frame, and what runs the frame until it waits or ends. They are the entries the table
   of an interface holds for an async method (2940), so a value is the table of an interface with one method,
   and the code that awaits it is the code that awaits through an interface. For a function that does not
   wait, the frame holds its arguments and what it gives, and running it calls the function. The value is
   the size of a `Func`, and copied as one.

   The other way, the four entries in the value itself, saves one read at each call and makes each value four
   times as large in a list or a field. The record is proposed, as the table of an interface is one pointer.

## Awaiting it

4. **A value is awaited where it is called,** `await handler(key, ref ctx)`, through the forms an `await`
   takes ([`await` in compiled code](../../rules/concurrency.md#await-in-compiled-code)), `try await`
   included. Its frame lies on the stack of the task, in the room the calling function takes once for all
   such calls (2940), shared with its awaits through interfaces; after its first calls a task allocates
   nothing for them. The arguments are given as to any awaited call, so a borrow goes in (`ref ctx`), as
   ["What an async call is given"](../../rules/concurrency.md#what-an-async-call-is-given) allows.

   Called without `await`, to keep a task of it, is an error, as it is for an async method of an
   interface (2937). Its hint writes a function that awaits the value and starts that one as a task, which
   takes its own block as every task does:

   ```sg
   async R run<A, R>(Func<A, async R> f, A arg) {
       return await f(arg)
   }

   var task = run(work, input)
   ```

   One rule for every call whose function is known only while the program runs. A task started from the
   value itself could come later, a block of the size the record gives, without changing the value.

5. **An async function may await itself through a value,** as an async method may through an interface
   (2938): its frame does not lie in its caller's, so no circle of sizes is made. Only calls by name make the
   circle, and the error stays for them.

6. **A value is lent on** to a `read Func<..., async R>` parameter as a `Func` in a variable is, by its name, `handler`; the
   copy made for that call awaits through the record.

## The rules that follow calls

7. **An `await` through a value counts as an `await` of every async function taken as a value with the same
   type,** where the calls of a program are followed: a function that holds its thread, a `lock` block, the
   value of a static ([what waits](../../rules/concurrency.md#what-waits-found-on-the-whole-program)). A call
   through a `Func` counts so for every function whose address is taken with as many parameters and the same
   return type, and a call through an interface for every type that has it. An `await` in a `lock` block is an
   error before that.

8. **The thread rule:** a value is an address and holds nothing, so it goes to another task, is given back
   by one and is held in a `locked` value, as a `Func` is. A router put together when the program starts is
   read by every task of the server.

9. **The interpreter** keeps the name of the function and runs it, when it is awaited, in the fiber of the
   task that awaits, as it runs an async function awaited by its name.

## Routing with it

The endpoints of a router ask for different things (the values of a route, a body, the state of the
program), so their functions have different types. The router keeps each in a generic struct that has an
interface: the struct reads what the function asks for ([fields.md](fields.md#what-uses-it)), awaits the
function, and writes what it gives. A sketch; the names and what an endpoint may ask for are
[`http-routing.md`](http-routing.md#what-an-endpoint-asks-for)'s:

```sg
interface IEndpoint {
    async Result<void, HttpError> handle(ref this, ref HttpContext ctx)
}

struct Endpoint<T, R> : IEndpoint where T : IDecodable, R : IEncodable {
    Func<T, ref HttpContext, async Result<R, HttpError>> handler

    async Result<void, HttpError> handle(ref this, ref HttpContext ctx) {
        T args = try ctx.readRoute<T>()
        R answer = try await this.handler(args, ref ctx)
        return await ctx.writeJson(answer)
    }
}
```

`routes.get("/orders/{id}", getOrder)` makes one `Endpoint<OrderKey, Order>` for it when the program starts,
and the program writes only `getOrder`. A request then costs one `await` through the table of `IEndpoint`
and one through the record of `getOrder`, and allocates nothing for either.

*Since [the inventory of ASP.NET Core](../../decisions/2026-12-16.md#the-inventory-of-aspnet-core) (choices 3598 and 3599):* the record holds the whole name of
the function, its module in front (`tenants.getTenant`), which the router reads to name an endpoint in the log and
in OpenAPI; and a name is one function's in a program, so `std` tells two values apart by their names, and a link
made from a function finds its route. A program still does not compare two values with `==`. *The name built on 19
December 2026 as `handler.name()`, a `string` of the program, for every program
([choice 3773](../../decisions/2026-12-19.md#the-name-of-a-function-value)).*

Middleware does not need the value: a link of the chain is an async method of an interface that awaits the
next link through the interface (2938). It is set out in [`http-framework.md`](http-framework.md#the-pipeline),
with a measurement of a chain through tables against one made by generics.

## What it does not do

- **Capture.** A value holds no data, as a `Func` holds none; what a handler needs is in what it is given
  (the context of the request, the state of the program), or the handler is a struct with an interface and
  its state is its fields. A function kept with what it captures needs an owner for what it captures and a
  block for each, the rules taken out on 12 November with the closures.
- **A method, a generic function.** A method bound to a value is an interface; a generic function is made a
  copy of by a generic struct that keeps a value, as `Endpoint<T, R>` does above.
- **A task of a value** (proposal 4), until a program needs one.

## What the language gains

- The type `Func<..., async R>` by value, and its values: named async functions and named functions that do not
  wait (proposals 1, 2).
- A record for each function taken as a value (proposal 3), the entries of an async method's table.
  The record holds the function's whole name, which `handler.name()` gives, and two values are told apart by it
  (choices 3598, 3599; built as choice 3773).
- `await` through a value, on the stack of the task (proposal 4): the stack and the rooms of 2940, used once
  more.
- An async function that awaits itself through a value (proposal 5), and the rules that follow calls taught
  the value (proposal 7).

## What it costs, and how it is measured

*Choice 3613: nothing here is measured while the part is built; the call, the memory and the router are measured
with [the modules before the preview](../../decisions/2026-12-11.md#the-start-of-the-part-of-cryptography). The
third point is a test.*

- **A call.** Measured as the async methods of an interface were, on the same program of 100,000,000 calls
  that do almost nothing: an `await` through a value beside one in place (1.4 ns) and one through an
  interface (2.1 ns), and a wrapper that awaits through a value beside one through an interface (6.8 ns).
  Through a value it is to cost no more than through an interface; more is a fault of the compiler.
- **Memory.** Four words in the read-only data for each function taken as a value; the size of a pointer for
  each value; nothing for a call after the first calls of a task.
- **A program that takes no async function as a value** is compiled to the same C as before, compared on the
  tests of tasks and async.
- **At the end** ([`benchmarks.md`](benchmarks.md)): a router of a hundred endpoints against
  ASP.NET Core's minimal APIs, axum and Go's `ServeMux`, with the allocations of a request counted.

## The slices

*Before the preview ([choice 3582](../../decisions/2026-12-16.md#the-last-large-work-before-the-preview)): every slice, before [routing](http-routing.md). The slices are choice 3614.*

1. **The value and its `await`** (proposals 1, 3, 4, 5, 7, 8, 9). The type, the value of a named async function,
   the record, `await` through it on the stack of the task, interpreted and compiled; the errors of a call kept as
   a task, of a lambda, a method or a generic function given, each with its hint; an async function that awaits
   itself through a value; the rules that follow calls. The page of `Func` on the site, and the page from Rust to
   SG, gain the value. *Built.*
2. **The rest** (proposals 2, 6). A function that does not wait as a value, and a value lent on to
   `read Func<..., async R>` in compiled code. *Built.*

Each slice is tested interpreted and compiled, under the sanitizers; then routing is built on it, in the seventh
part.
