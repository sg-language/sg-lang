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
//! an interface (`ref circle` where a `ref IShape` goes) reaches those methods of its type that
//! the program calls through the interface: the table made there holds their addresses. A method
//! that no code calls so has no place in a table (choice 4678), so an interface costs a program
//! what it uses of it, however many methods it declares.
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

/// What compiled code is written by.
pub struct Reached {
    /// The functions and methods (`Owner.name`) of the program it leaves out: those
    /// `Program::left_out` already names, and those nothing reaches.
    pub left_out: BTreeSet<String>,
    /// The types that nothing the program runs names (see the top).
    pub nowhere: BTreeSet<String>,
    /// The methods called through a value of an interface, each by the interface that declares it
    /// and its name: those a table has a place for.
    pub through_tables: BTreeSet<(String, String)>,
}

/// The methods of the interfaces as the walk meets them. A method of a type is reached through a
/// table once the type is made the interface and some code calls the method so, in either order.
struct Tables<'a> {
    /// The methods of the table of each interface: the interface that declares each, and its name.
    of: HashMap<&'a str, Vec<(&'a str, &'a str)>>,
    /// The interfaces each is over: a type that is made one has its table for each of them too.
    under: HashMap<&'a str, &'a [String]>,
    /// The types made an interface so far, each with the interface.
    made: HashSet<(String, String)>,
    called: BTreeSet<(&'a str, &'a str)>,
    /// The methods of the types made an interface that no code met so far calls through it.
    waiting: HashMap<(&'a str, &'a str), Vec<String>>,
}

impl<'a> Tables<'a> {
    fn new(prog: &'a Program) -> Tables<'a> {
        let decls: HashMap<&str, &InterfaceDecl> = prog.interfaces.iter().map(|decl| (decl.name.as_str(), decl)).collect();
        let method = |(of, place): &'a (String, usize)| decls.get(of.as_str()).map(|decl| (of.as_str(), decl.methods[*place].name.as_str()));
        let of = prog.interfaces.iter().map(|decl| (decl.name.as_str(), decl.table.iter().filter_map(method).collect())).collect();
        let under = prog.interfaces.iter().map(|decl| (decl.name.as_str(), decl.under.as_slice())).collect();
        Tables { of, under, made: HashSet::new(), called: BTreeSet::new(), waiting: HashMap::new() }
    }

    /// What an expression reaches through tables: a value made one of an interface, and a call
    /// through one.
    fn see(&mut self, expr: &Expr, found: &mut Vec<String>) {
        match &expr.kind {
            ExprKind::AsInterface { from, interface, .. } => {
                let Some(owner) = from.method_owner() else { return };
                if !self.made.insert((owner.to_string(), interface.clone())) {
                    return;
                }
                let under = self.under.get(interface.as_str()).copied().unwrap_or_default();
                for table in std::iter::once(interface).chain(under) {
                    for slot in self.of.get(table.as_str()).into_iter().flatten() {
                        let method = format!("{owner}.{}", slot.1);
                        match self.called.contains(slot) {
                            true => found.push(method),
                            false => self.waiting.entry(*slot).or_default().push(method),
                        }
                    }
                }
            }
            ExprKind::Method { name, callee: Callee::Interface { interface, .. }, .. } => {
                let slot = self.of.get(interface.as_str()).into_iter().flatten().find(|slot| slot.1 == name);
                if let Some(slot) = slot.copied().filter(|slot| !self.called.contains(slot)) {
                    self.called.insert(slot);
                    found.extend(self.waiting.remove(&slot).into_iter().flatten());
                }
            }
            _ => {}
        }
    }
}

/// The functions and methods compiled code leaves out, as `reached` gives them.
pub fn left_out(prog: &Program, tests: bool) -> BTreeSet<String> {
    reached(prog, tests).left_out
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

/// What is reached from where the program starts. `tests`: the program runs the `test` blocks in
/// place of `main`.
pub fn reached(prog: &Program, tests: bool) -> Reached {
    let mut tables = Tables::new(prog);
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
                calls_of(&mut tables, expr, &mut found);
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
            calls_of(&mut tables, expr, &mut found);
            if !waiting.is_empty() {
                types_of(expr, &mut met, &mut new);
            }
        });
    }

    let mut left_out = prog.left_out.clone();
    left_out.extend(bodies.into_keys().filter(|name| !reached.contains(name)));
    let nowhere = waiting.into_iter().filter(|decl| !met.contains(last(&decl.name))).map(|decl| decl.name.clone()).collect();
    let through_tables = tables.called.into_iter().map(|(of, name)| (of.to_string(), name.to_string())).collect();
    Reached { left_out, nowhere, through_tables }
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

/// The functions an expression calls, as `freestanding::calls` names them, and those it reaches
/// through the tables of interfaces.
fn calls_of(tables: &mut Tables, expr: &Expr, found: &mut Vec<String>) {
    if let Some((name, _)) = crate::freestanding::calls(expr) {
        found.push(name);
    }
    tables.see(expr, found);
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
