//! What compiled code leaves out because nothing calls it: the functions and methods no call
//! reaches from where the program starts. A program that uses one function of a package, or of
//! the language's own module, is given that function and what it calls, not the whole package;
//! the C is smaller and compiles sooner, and what only an unused function needs of the runtime
//! (threads, the watcher of folders, the network) is not in the program at all.
//!
//! The program starts at `main`, at each `export` function (which C calls) and, in the program
//! of tests, at each `test` block; without an operating system also at the functions its runtime
//! calls (`FREESTANDING_HOOKS`). A call by name, a function whose address is taken and the
//! function that gives a static its value (see `freestanding::calls`) reach a function. The
//! methods the runtime calls on its own (`RUNTIME_METHODS`, and `clone`, which a copy made by
//! the language calls for a field) are kept for every type that has them. A value made one of
//! an interface (`ref circle` where a `ref IShape` goes) reaches the methods of its type that
//! the interface declares: the table made there holds their addresses.
//!
//! A type of the language's own module that is disposed of and that nothing the program runs names
//! has no value, so its `dispose` never runs: that is left out too, and the type is written with
//! none of its fields (`nowhere`). The file of `std` it is in is read for another of its types: a
//! program that logs holds nothing of the tasks that `Log.sendTo` starts.

use std::collections::{BTreeSet, HashMap, HashSet};

use crate::ast::*;
use crate::types::Ty;
use crate::waits::{walk_block, walk_here};

/// The methods compiled code calls without a call written in the program: those the runtime
/// calls, and `clone`, which a copy of an `IClonable` value made by the language calls for a field
/// whose type has its own.
fn called_by_runtime(name: &str) -> bool {
    crate::emit_c::RUNTIME_METHODS.contains(&name) || name == "clone"
}

/// The functions the runtime of a program without an operating system calls: `onPanic` with the
/// message of a panic, and `allocate` and `release` for the memory of its values.
const FREESTANDING_HOOKS: [&str; 3] = ["onPanic", "allocate", "release"];

/// The functions and methods (`Owner.name`) of the program that compiled code leaves out:
/// those `left_out` already names, and those nothing reaches. `tests`: the program runs the
/// `test` blocks in place of `main`.
pub fn left_out(prog: &Program, tests: bool) -> BTreeSet<String> {
    walked(prog, tests).0
}

/// What `left_out` gives, and the types that nothing the program runs names (see the top).
pub fn nowhere(prog: &Program, tests: bool) -> (BTreeSet<String>, BTreeSet<String>) {
    walked(prog, tests)
}

/// The name of a type without its module: what types are told apart by here, so that a name
/// written with its module and one written without are one. Two types of one name are met together.
fn last(name: &str) -> &str {
    name.rsplit('.').next().unwrap_or(name)
}

/// Whether a type is left out when nothing names it: one of the language's own module, which no
/// program makes by itself, that has an end.
fn left_when_nowhere(decl: &StructDecl) -> bool {
    decl.name.starts_with("std.") && decl.generics.is_empty() && decl.made_of.is_none() && decl.disposable()
}

fn walked(prog: &Program, tests: bool) -> (BTreeSet<String>, BTreeSet<String>) {
    let mut bodies: HashMap<String, &Func> = HashMap::new();
    for func in prog.funcs.iter().filter(|func| func.foreign.is_none()) {
        bodies.insert(func.name.clone(), func);
    }
    let typed = prog.structs.iter().map(|decl| (&decl.name, &decl.methods)).chain(prog.enums.iter().map(|decl| (&decl.name, &decl.methods)));
    for (owner, methods) in typed {
        for method in methods {
            bodies.insert(format!("{owner}.{}", method.name), method);
        }
    }
    let waiting: Vec<&StructDecl> = prog.structs.iter().filter(|decl| left_when_nowhere(decl)).collect();
    let waits: BTreeSet<&str> = waiting.iter().map(|decl| decl.name.as_str()).collect();
    // The types a type holds, by the names without their modules.
    let mut holds: HashMap<&str, Vec<&TypeExpr>> = HashMap::new();
    if !waiting.is_empty() {
        for decl in &prog.structs {
            holds.entry(last(&decl.name)).or_default().extend(decl.fields.iter().map(|field| &field.ty));
        }
        for decl in &prog.enums {
            holds.entry(last(&decl.name)).or_default().extend(decl.variants.iter().flat_map(|variant| variant.fields.iter().map(|field| &field.ty)));
        }
    }

    let mut reached: BTreeSet<String> = BTreeSet::new();
    let mut work: Vec<String> = Vec::new();
    let reach = |name: String, reached: &mut BTreeSet<String>, work: &mut Vec<String>| {
        if bodies.contains_key(&name) && !prog.left_out.contains(&name) && reached.insert(name.clone()) {
            work.push(name);
        }
    };
    for func in &prog.funcs {
        if func.name == "main" || func.export || (prog.freestanding && FREESTANDING_HOOKS.contains(&func.name.as_str())) {
            reach(func.name.clone(), &mut reached, &mut work);
        }
    }
    for (name, func) in &bodies {
        let owner = name.rsplit_once('.').map_or("", |(owner, _)| owner);
        if func.this.is_some() && called_by_runtime(&func.name) && !waits.contains(owner) {
            reach(name.clone(), &mut reached, &mut work);
        }
    }
    let mut found: Vec<String> = Vec::new();
    // The types met, by the names without their modules, and those whose parts are not looked at yet.
    let mut met: HashSet<String> = HashSet::new();
    let mut new: Vec<String> = Vec::new();
    if tests {
        for test in &prog.tests {
            walk_body(prog, &test.body, &mut |expr| {
                calls_of(prog, expr, &mut found);
                if !waiting.is_empty() {
                    types_of(expr, &mut met, &mut new);
                }
            });
        }
    }
    loop {
        for name in found.drain(..) {
            reach(name, &mut reached, &mut work);
        }
        while let Some(name) = new.pop() {
            for ty in holds.get(name.as_str()).into_iter().flatten() {
                written_names(ty, &mut |name| meet(name, &mut met, &mut new));
            }
            for decl in waiting.iter().filter(|decl| last(&decl.name) == name) {
                for method in decl.methods.iter().filter(|method| called_by_runtime(&method.name)) {
                    reach(format!("{}.{}", decl.name, method.name), &mut reached, &mut work);
                }
            }
        }
        let Some(name) = work.pop() else { break };
        let func = bodies[&name];
        if !waiting.is_empty() {
            if let Some((owner, _)) = name.rsplit_once('.').filter(|_| func.this.is_some()) {
                meet(owner, &mut met, &mut new);
            }
            for ty in func.params.iter().map(|param| &param.ty).chain([&func.ret]) {
                written_names(ty, &mut |name| meet(name, &mut met, &mut new));
            }
        }
        walk_body(prog, &func.body, &mut |expr| {
            calls_of(prog, expr, &mut found);
            if !waiting.is_empty() {
                types_of(expr, &mut met, &mut new);
            }
        });
    }

    let mut out = prog.left_out.clone();
    out.extend(bodies.into_keys().filter(|name| !reached.contains(name)));
    let nowhere = waiting.into_iter().filter(|decl| !met.contains(last(&decl.name))).map(|decl| decl.name.clone()).collect();
    (out, nowhere)
}

fn meet(name: &str, met: &mut HashSet<String>, new: &mut Vec<String>) {
    let name = last(name);
    if !met.contains(name) {
        met.insert(name.to_string());
        new.push(name.to_string());
    }
}

/// The types the value of an expression names, and those it is written with.
fn types_of(expr: &Expr, met: &mut HashSet<String>, new: &mut Vec<String>) {
    named(&expr.ty, &mut |name| meet(name, met, new));
    if let ExprKind::SizeOf { of, .. } = &expr.kind {
        named(of, &mut |name| meet(name, met, new));
    }
}

fn written_names(ty: &TypeExpr, each: &mut dyn FnMut(&str)) {
    each(&ty.name);
    for arg in &ty.args {
        written_names(arg, each);
    }
}

/// Each struct, enum and interface a type names.
fn named(ty: &Ty, each: &mut dyn FnMut(&str)) {
    match ty {
        Ty::Struct(name) | Ty::Enum(name) | Ty::Interface(name) => each(name),
        Ty::Ptr(inner) | Ty::Nullable(inner) | Ty::List(inner) | Ty::Set(inner) | Ty::Template(inner) => named(inner, each),
        Ty::Array(inner, _) | Ty::Vector(inner, _) | Ty::Shared(inner, _) | Ty::Weak(inner, _) => named(inner, each),
        Ty::Slice(inner) | Ty::Locked(inner) | Ty::Task(inner) | Ty::Channel(inner) | Ty::Sender(inner) => named(inner, each),
        Ty::Atomic(inner) | Ty::Raw(inner) | Ty::Read(inner) | Ty::Ref(inner) => named(inner, each),
        Ty::Result(one, other) | Ty::Map(one, other) | Ty::Entry(one, other) => {
            named(one, each);
            named(other, each);
        }
        Ty::Func(params, gives, _) | Ty::CFunc(params, gives) => {
            params.iter().for_each(|param| named(param, each));
            named(gives, each);
        }
        Ty::Tuple(items, _) => items.iter().for_each(|item| named(item, each)),
        _ => {}
    }
}

/// The functions an expression calls, as `freestanding::calls` names them. A value made one of
/// an interface: the table of its type holds each method the interface declares, and a call
/// through the interface runs it.
fn calls_of(prog: &Program, expr: &Expr, found: &mut Vec<String>) {
    if let Some((name, _)) = crate::freestanding::calls(expr) {
        found.push(name);
    }
    found.extend(prog.table_targets(expr));
}

/// Each expression of a body. Of an `if` on the operating system only the branch compiled code
/// writes is walked: that of this system, or with no operating system both, which keeps more than
/// is written but never less.
fn walk_body(prog: &Program, body: &Block, each: &mut dyn FnMut(&Expr)) {
    match prog.freestanding {
        true => walk_block(body, &mut |expr| each(expr), &mut |_| {}),
        false => {
            for stmt in body {
                walk_here(stmt, &mut |expr| each(expr));
            }
        }
    }
}
