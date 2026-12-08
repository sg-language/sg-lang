---
name: CFunc
title: CFunc<A, R>
kind: library-type
summary: A pointer to a function as C calls it: an export function of SG or a function of C, called inside unsafe, and null where C has none.
see: export, extern, unsafe, raw, Func, packed
learn: ../docs/learn/book/11-c.md#being-called-by-c
---

## Forms

| Form | What it is |
|---|---|
| `CFunc<raw void, raw void, int>` | a function C calls with two pointers, which returns an `int`: the parameters, then what it returns |
| `CFunc<int, int> f = twice`, `f = abs` | the name of an `export` function, or of a function of C, as a `CFunc` |
| `unsafe f(3)` | a call through it |
| `CFunc<int, int> none = null`, `f == null` | one that points at nothing, C's `NULL` |
| `f == g` | the same function, or not |
| `(raw void)f`, `unsafe (CFunc<int, int>)p` | its address as a `raw void`, and back |
| `void qsort(..., CFunc<raw void, raw void, int> compare)` in `extern` | a function of C that takes one |

## What it means

A `CFunc` is what C calls a pointer to a function, `int32_t (*)(int32_t)` for a `CFunc<int, int>`. It points at
a function C can call: one of SG written with [`export`](export.md), or one of C declared in an
[`extern`](extern.md) block. The name of either is a `CFunc` where one is expected, and a function of C may give
one back. Its types are written as those of a [`Func`](func.md), the parameters and then what it returns, with
the values C has: numbers, `bool`, raw pointers, other `CFunc` values and structs of plain data. A borrow is
refused, since C takes and gives values.

It is plain data, as a raw pointer is: it is copied, compared with `==`, and kept in a struct C reads, a
`packed` struct or a union of C. It may be `null` as a pointer of C may, so `CFunc<...>?` is not written, and
it is compared with `null` before it is called, with `==` or `!=`, as a raw pointer is: it is not a `T?`, so
`is null` and `??` are not written on it, and a channel, whose `receive` gives `null` at its end, holds none. Every
call through it is inside `unsafe`, since what it points at may be any function of C, and the checker cannot see
what that does. A call through a `null` one stops the program, in the interpreter and in compiled code alike. `null`
is its zero value, and a default of a field or a parameter of one, `CFunc<int, int> callback = null`.

A `Func` is not a `CFunc`, nor the other way: a `Func` holds a function of SG, which SG calls with no `unsafe`,
and a `CFunc` one that C can call. A function of C that takes `...` (`printf`) is no `CFunc`: C calls such a
function by a type that says so. How C calls SG back, with the state of a callback through C's `void*`, is told
on the page of [`export`](export.md).

## Examples

### A table of functions of C

```sg
extern {
    int abs(int value)
    long labs(long value)
}

struct Table {
    CFunc<int, int> small
    CFunc<long, long> large
}

void main() {
    var t = Table { small = abs, large = labs }
    print(unsafe t.small(-7))
    print(unsafe t.large(-9000000000))
    CFunc<int, int> f = abs
    print(f == t.small)
    print(Memory.sizeOf<CFunc<int, int>>())
}
```

```text
7
9000000000
true
8
```

The names of `abs` and `labs` are the addresses C has for them. Two of them are equal when they point at the
same function, and one takes the room of a pointer.

### Given by C, and given back

```c title="ops/ops.c"
#include <stddef.h>
#include <stdint.h>

typedef int32_t (*op_fn)(int32_t);

static int32_t negate(int32_t x) {
    return -x;
}

static int32_t square(int32_t x) {
    return x * x;
}

// The operation of a name, or NULL for a name it does not know.
op_fn op_named(const char *name) {
    if (name[0] == 'n') return negate;
    if (name[0] == 's') return square;
    return NULL;
}

// Calls f on x twice.
int32_t apply_twice(op_fn f, int32_t x) {
    return f(f(x));
}
```

```sg file title="ops/main.sg"
extern "./ops.c" {
    CFunc<int, int> op_named(read CString name)
    int apply_twice(CFunc<int, int> f, int x)
}

export int addTen(int x) {
    return x + 10
}

void main() {
    for name in (List<string> { "negate", "square", "cube" }) {
        var text = CString.from(read name) ?? panic("a zero byte inside")
        var f = unsafe op_named(read text)
        if f == null {
            print($"{name}: C has none")
            continue
        }
        print($"{name}: {unsafe f(7)}, twice {unsafe apply_twice(f, 7)}")
    }
    print(unsafe apply_twice(addTen, 7))
}
```

```text
$ cd ops
$ sg main.sg
negate: -7, twice 7
square: 49, twice 2401
cube: C has none
27
$ sg build main.sg -o ops
$ ./ops
negate: -7, twice 7
square: 49, twice 2401
cube: C has none
27
```

`op_named` gives a pointer to a function that is `static` in the C file, which SG could not name; SG calls it,
and gives it to C again. `addTen` goes to C by its name, as an `export` function.

## What stops the program

### A call through a `null` one

```sg panic
extern {
    int abs(int value)
}

void main() {
    var steps = CFunc<int, int>[2] { abs, null }
    for step in steps {
        print(unsafe step(-5))
    }
}
```

```text
5
panic: `step` is called, and it is a `CFunc` that is `null`
  --> example.sg:8:15
 8 |         print(unsafe step(-5))
   |               ^^^^^^^^^^^^^^^
```

Compiled code tests the pointer before each call too, so a `null` one stops every build with this message,
where C would read the memory at address zero.

## What the compiler refuses

### A call without `unsafe`

```sg error
extern {
    int abs(int value)
}

void main() {
    CFunc<int, int> f = abs
    print(f(-4))
}
```

```text
error: `f` points at a function of C, and the checker cannot see what it does, so it is written inside `unsafe`
  --> example.sg:7:11
 7 |     print(f(-4))
   |           ^^^^^
  hint: `unsafe f(-4)`, or `unsafe { ... }` around several statements
```

`abs(-4)` by its name is a call of C too, inside `unsafe` as well.

### A `Func` where a `CFunc` is expected

```sg error
export int twice(int value) {
    return value * 2
}

void main() {
    Func<int, int> f = twice
    CFunc<int, int> g = f
    print(unsafe g(2))
}
```

```text
error: expected `CFunc<int, int>`, found `Func<int, int>`
  --> example.sg:7:25
 7 |     CFunc<int, int> g = f
   |                         ^
```

`twice` is both: its name is a `Func` where a `Func` is expected, and a `CFunc` where a `CFunc` is. A value of
one type does not become the other.

### A `CFunc` that may be missing

```sg error
struct Hooks {
    CFunc<int, int>? onDone
}

void main() {
    var h = Hooks { onDone = null }
}
```

```text
error: a `CFunc` may be `null` as it is, as a pointer of C may be
  --> example.sg:2:5
 2 |     CFunc<int, int>? onDone
   |     ^^^^^^^^^^^^^^^^
  hint: `CFunc<int, int>`, compared with `null` before it is called
```

### A borrow

```sg error
extern {
    void each_word(raw byte text, CFunc<read string, void> visit)
}

void main() {
}
```

```text
error: a function of C takes and gives values, not borrows
  --> example.sg:2:41
 2 |     void each_word(raw byte text, CFunc<read string, void> visit)
   |                                         ^^^^^^^^^^^
  hint: a pointer C gives is a `raw T`, read inside `unsafe`
```

C gives a word as its address and length: `CFunc<raw byte, nuint, void>`, and the function of SG reads it
through `Memory.view`.

### A function that takes `...`

```sg error
extern {
    int printf(raw byte format, ...)
}

void main() {
    CFunc<raw byte, int> say = printf
}
```

```text
error: `printf` takes `...`, and a `CFunc` points at a function that takes a fixed count of arguments
  C calls a function that takes `...` by a type that says so, and SG has none
  --> example.sg:6:32
 6 |     CFunc<raw byte, int> say = printf
   |                                ^^^^^^
  hint: call `printf` from an `export` function of your own, and use that
```
