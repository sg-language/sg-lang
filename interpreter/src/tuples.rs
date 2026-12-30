//! A tuple in compiled code.
//!
//! The C back end takes each tuple type of the program as a struct of C with a name no program
//! can write, `#tuple0`, `#tuple1`, whose fields are the items, `0`, `1`, in their order: what
//! a struct has (drop, copy, `==`, hash, clone) it has with nothing more written. The checker
//! lists the tuple types (`Program::tuples`), a tuple inside another before it; here a struct
//! is declared for each, and every type on the tree that is or holds a tuple is changed into
//! the one that holds the struct (`erase::lower`). Names of items are gone by then (choice
//! 2761), so two tuples whose items have the same types are one struct. The interpreter keeps
//! a tuple as a struct with no name and needs none of this.

use crate::ast::*;
use crate::diag::Span;
use crate::types::Ty;

/// The struct made of each tuple type: the types of its items, and its name.
pub(crate) type Structs = Vec<(Vec<Ty>, String)>;

/// What the name of each struct made of a tuple starts with.
pub const PREFIX: &str = "#tuple";

/// Where the sum of FNV-1a starts, and what it is multiplied by at each byte.
const FNV_START: u32 = 0x811c_9dc5;
const FNV_PRIME: u32 = 0x0100_0193;

/// Declares a struct for each tuple type of the program and puts it in the place of the tuple
/// everywhere on the tree. Its fields are written as `#tuple3#1`, which `field` reads back.
pub(crate) fn lower(prog: &mut Program) {
    if prog.tuples.is_empty() {
        return;
    }
    // In an order of their own, a tuple inside another before it: the one they were met in
    // follows every line of the program.
    prog.tuples.sort_by_cached_key(|items| {
        let written = format!("{items:?}");
        (written.matches("Tuple(").count(), written)
    });
    let mut structs: Structs = Vec::new();
    for items in &prog.tuples {
        // Named by its items, so that a tuple the program writes renames none of `std`.
        let mut number = items.iter().fold(FNV_START, |hash, item| format!("{item:?},").bytes().fold(hash, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(FNV_PRIME)));
        while structs.iter().any(|(_, name)| name[PREFIX.len()..] == number.to_string()) {
            number = number.wrapping_add(1);
        }
        let items: Vec<Ty> = items.iter().map(|item| lowered(item, &structs)).collect();
        let name = format!("{PREFIX}{number}");
        let nowhere = Span::new(0, 0);
        let fields = (0..items.len())
            .map(|place| FieldDecl {
                public: true,
                readonly: false,
                ty: TypeExpr { mode: None, holder: None, checked: false, locked: false, atomic: None, raw: 0, vector: false, is_async: false, name: format!("{name}#{place}"), args: Vec::new(), suffixes: Vec::new(), span: nowhere },
                name: place.to_string(),
                span: nowhere,
                bits: None,
                align: None,
                default: None,
                words: FieldWords::default(),
            })
            .collect();
        prog.structs.push(StructDecl { public: true, name: name.clone(), name_span: nowhere, sources: Vec::new(), generics: Vec::new(), made_of: None, interfaces: Vec::new(), fields, methods: Vec::new(), generic_methods: Vec::new(), opaque: false, layout: LayoutDecl::default() });
        structs.push((items, name));
    }
    // A const, a default value: found when the program was checked, with the type it had then.
    for (ty, _) in prog.const_values.values_mut() {
        if holds_tuple(ty) {
            *ty = lowered(ty, &structs);
        }
    }
    prog.tuple_structs = structs.clone();
    crate::erase::lower(prog, structs);
}

/// The type of a field of a struct made of a tuple, written `#tuple3#1`.
pub(crate) fn field<'p>(written: &str, structs: &'p [(Vec<Ty>, String)]) -> Option<&'p Ty> {
    let (name, place) = written.strip_prefix(PREFIX).and_then(|_| written.rsplit_once('#'))?;
    items(name, structs)?.get(place.parse::<usize>().ok()?)
}

/// The types of the items of the tuple the struct `name` is made of.
pub(crate) fn items<'p>(name: &str, structs: &'p [(Vec<Ty>, String)]) -> Option<&'p [Ty]> {
    structs.iter().find(|(_, own)| own == name).map(|(items, _)| items.as_slice())
}

/// The struct made of a tuple whose items, already taken as structs where they are tuples
/// themselves, have these types.
pub(crate) fn named(items: &[Ty], structs: &[(Vec<Ty>, String)]) -> Option<Ty> {
    structs.iter().find(|(own, _)| own.as_slice() == items).map(|(_, name)| Ty::Struct(name.clone()))
}

/// Whether a tuple is anywhere in the type.
pub(crate) fn holds_tuple(ty: &Ty) -> bool {
    match ty {
        Ty::Tuple(..) => true,
        Ty::Ptr(inner) | Ty::Nullable(inner) | Ty::List(inner) | Ty::Set(inner) | Ty::Array(inner, _) | Ty::Vector(inner, _) | Ty::Slice(inner) | Ty::Shared(inner, _) | Ty::Weak(inner, _) | Ty::Locked(inner) | Ty::Task(inner) | Ty::Channel(inner) | Ty::Sender(inner) | Ty::Atomic(inner) | Ty::Raw(inner) | Ty::Read(inner) | Ty::Ref(inner) => holds_tuple(inner),
        Ty::Result(a, b) | Ty::Map(a, b) | Ty::Entry(a, b) => holds_tuple(a) || holds_tuple(b),
        Ty::Func(params, ret, _) | Ty::CFunc(params, ret) => params.iter().any(holds_tuple) || holds_tuple(ret),
        _ => false,
    }
}

/// The type with each tuple in it as the struct made of it.
pub(crate) fn lowered(ty: &Ty, structs: &[(Vec<Ty>, String)]) -> Ty {
    let on = |inner: &Ty| Box::new(lowered(inner, structs));
    match ty {
        Ty::Tuple(items, _) => {
            let items: Vec<Ty> = items.iter().map(|item| lowered(item, structs)).collect();
            named(&items, structs).expect("the checker lists every tuple type")
        }
        Ty::Ptr(inner) => Ty::Ptr(on(inner)),
        Ty::Nullable(inner) => Ty::Nullable(on(inner)),
        Ty::List(inner) => Ty::List(on(inner)),
        Ty::Set(inner) => Ty::Set(on(inner)),
        Ty::Array(inner, length) => Ty::Array(on(inner), *length),
        Ty::Vector(inner, length) => Ty::Vector(on(inner), *length),
        Ty::Slice(inner) => Ty::Slice(on(inner)),
        Ty::Shared(inner, checked) => Ty::Shared(on(inner), *checked),
        Ty::Weak(inner, checked) => Ty::Weak(on(inner), *checked),
        Ty::Locked(inner) => Ty::Locked(on(inner)),
        Ty::Task(inner) => Ty::Task(on(inner)),
        Ty::Channel(inner) => Ty::Channel(on(inner)),
        Ty::Sender(inner) => Ty::Sender(on(inner)),
        Ty::Atomic(inner) => Ty::Atomic(on(inner)),
        Ty::Raw(inner) => Ty::Raw(on(inner)),
        Ty::Read(inner) => Ty::Read(on(inner)),
        Ty::Ref(inner) => Ty::Ref(on(inner)),
        Ty::Result(a, b) => Ty::Result(on(a), on(b)),
        Ty::Map(a, b) => Ty::Map(on(a), on(b)),
        Ty::Entry(a, b) => Ty::Entry(on(a), on(b)),
        Ty::Func(params, ret, waits) => Ty::Func(params.iter().map(|param| lowered(param, structs)).collect(), on(ret), *waits),
        Ty::CFunc(params, ret) => Ty::CFunc(params.iter().map(|param| lowered(param, structs)).collect(), on(ret)),
        other => other.clone(),
    }
}
