# Dropped decisions

These no longer hold and are here for the record. Apart from the data race and recoverable error items, they were dropped on 5 November
together with the generation model and the arena:

- Run-time generation checks for use-after-free (generational references).
- An 8-byte pointer whose top 16 bits are the generation. The decision on generation width (16 bits, mask, no TBI) had been made
  the same day, and it lost its subject when the model was dropped.
- Retiring a slot that overflows.
- A slab allocator and a standard arena API as part of the language.
- `ref` being a second-class parameter mode that is only passed downwards.
- Data races being out of scope in the first version. With threads present, a non-atomic counter leads to a double free,
  so the subject touched memory safety; the thread rule is in [the decisions by topic](rules/README.md).
- Settling for escape analysis and avoiding lifetime notation altogether.
- Recoverable errors being left out because they need unwinding. The reasoning was wrong: an error returned as a value
  needs no unwinding (6 November).

Removed on 11 November to make the language smaller. All of them can be added back later, and it is hard to remove something once it has been added:

| Removed | Instead | Cost |
|---|---|---|
| The heavy version of `IClosable`: tracking the value everywhere, spreading to structs, the ban on generics and `shared`, `IgnoreClose`, the deferred `try using var` | The version that looks only at local variables, ["Close error"](rules/input-output.md#close-error) | If a value moved into a field or a collection is dropped without being closed, the compiler does not see it |
| Automatic `Ok` | `return Ok(value)`, `return Ok()` | A few characters on every success return |
| The "assign back on every exit" check when moving a field through a `ref` | Always `take` or `replace` | Negligible, Rust is the same |
| A block that produces a value on its own, `var x = { ... }` | The variable is declared and assigned inside `if/else`. The block in a `match` arm stays | A few lines |
| `ThreadFunc`, `shared Func` | Thread work starts with `spawn f(args)` *(14 November: with `Task.run(f, args)`)* | A work queue that takes lambdas (a thread pool) cannot be written in user code |
| `string.fromBytes` | `string.fromUtf8(bytes)`, `.clone()` for a copy | None |

Removed on 12 November. The measure, in the author's words: performance and simplicity are not given up. Lambdas lost on both:

| Removed | Instead | Cost |
|---|---|---|
| Lambda notation (`o => ...`) and capture: borrowing without `new`, moving with `new`, the hidden `checked` on what a lambda writes to, `Func<...>*` as an owner, the rules for writing after a copy and for moving out of a lambda | A function value is the address of a named function (["Function value"](rules/types.md#function-value)). Data a rule needs is passed as a parameter or carried in an `enum` variant | A few more lines where a one-line lambda stood; in exchange no run-time check, no heap, and about ten rules fewer |
| The list methods that take a lambda: `filter`, `map`, `any`, `forEach`, `removeAll`, `sortBy` | A `for` loop; `sort` with `IComparable` | The loop is written out. The machine code is the same or better |

*Brought back in part on 7 December 2026 (choices 3013-3031):* a lambda that is only lent to a call,
`x => x > limit`, written where a `read Func` parameter takes it. It reaches the variables around it
as the other arguments of the call do, as `read` or as `ref`, for as long as the call runs, and is
never kept, so none of the rules above came back: no `new`, no hidden `checked`, no owner of a
function, no heap and no run-time check. Compiled, the call runs a copy of the function made for the
lambda, which calls its body by its name ([Lambda](rules/types.md#lambda)). What stays out: a lambda
kept in a variable, a field or a list, returned, or given to a task, so a queue of work, a callback
kept for later or a handler of events is still a struct that implements an interface. The list
methods that take a lambda come back with it, one by one.

Removed on 12 December 2026 (choices 3354 to 3360): `read` written at the call, `show(read name)`. A value
given where a `read T` is declared (a parameter, what a function returns, a field, an item) is lent as it is
written, and the word in front of it is an error that carries its fix. It stays in a declaration, in a variable
that keeps a borrow, where a value chooses between values and after the `...` of a function of C ([Lent where it
is declared](rules/ownership.md#lent-where-it-is-declared)). The cost: a call no longer shows that a variable is
only looked at; the parameter says it, and `ref` still shows what a call may change. The same day (choices 3361
and 3362) the word left the key of an index of a `HashMap`, `ages[read name]`, and became the same error in
front of a value that is only looked at where it is written, where it had been taken and said nothing:
`read a == read b`, `read kept is Error(_)`, `if read ready` ([Looked at where it is
written](decisions/2026-12-12.md#looked-at-where-it-is-written)).
