//! The `encode` and the `decode` the compiler writes for a type that names `IEncodable` or
//! `IDecodable` and writes none of its own (choices 3187, 3190, 3191, 3203 to 3205, 3207, 3212):
//! methods with a type parameter of their own, checked as bodies written by hand are, so that
//! each format is given the calls a program would write for it. `encode` is made as a tree
//! before the types are read. What `decode` does with a field depends on the field's type, which
//! is known only when the types are read: a `T?` the input leaves out is `null`, through an alias
//! too, and in a copy of a generic type a field of the type `T` is one when the copy's `T` is
//! (`Holder<int?>`). So `decode` is declared with the other methods, and its body is made each
//! time it is read, from the types the checker found (`decode_body`). The names of the type are
//! a static of its module, `Order#names`, a `TypeNames` made the first time it is read (choice
//! 3192), one for both methods.

use crate::ast::{short_name, static_init, Arm, BinOp, Block, Callee, EnumDecl, Expr, ExprKind, FieldDecl, FieldInit, FromItem, Func, Item, Mode, Param, Pattern, PatternKind, Program, StaticDecl, Stmt, StmtKind, This, TryKind, TypeExpr, TypeParam, UnOp};
use crate::check::DECODE_ERROR;
use crate::diag::Span;
use crate::source::STD_MODULE;
use crate::types::{IntTy, Ty};
use std::collections::HashSet;

/// How the name of the static that holds the names of a type ends: no name a program writes
/// has `#`.
pub const NAMES: &str = "#names";

/// The member that names the variant of a union in a format of text, as written: a format writes
/// it in the case it writes the names in (choices 3088 and 3258), so no field a variant carries
/// has its name in any case.
pub(crate) const TAG: &str = "type";

/// The name of the encoder `encode` is lent.
const TO: &str = "to";

/// The name of the decoder `decode` is lent.
const FROM: &str = "from";

/// An interface whose method the compiler writes, and the name of the method.
const ENCODES: (&str, &str) = ("IEncodable", "encode");
const DECODES: (&str, &str) = ("IDecodable", "decode");

/// The interface the `decode` of a type that borrows from its input asks of its decoder (choice
/// 3214), and the name of its source (choice 3222), which the value read borrows from.
const LENDS: (&str, &str) = ("std.ILendingDecoder", "source");

/// The names of the locals of a `decode` the compiler makes: none a program writes, since each
/// starts with `(`, so they hide no name of the program (`Checker::not_hiding`).
const KEPT: &str = "(kept)";
const ENDED: &str = "(ended)";
const INDEX: &str = "(index)";
const VARIANT: &str = "(variant)";
const VALUE: &str = "(value)";
const FLAG: &str = "(flag)";
const CODE: &str = "(code)";
const CHECKED: &str = "(checked)";
const CHECKS: &str = "(checks)";

/// The local of a `decode` the compiler makes that holds the field `index`, or tells whether
/// the input named it.
fn local(what: &str, index: usize) -> String {
    format!("({what} {index})")
}

/// A static the compiler made, by its full name, and where it stands: the name of its type.
pub(crate) struct MadeStatic {
    pub name: String,
    pub span: Span,
}

/// Makes `encode` and `decode`, and the table of names they share, for each struct and enum of
/// `prog` that names `IEncodable` or `IDecodable` and writes no such method of its own, each
/// `flags enum` among them (choice 3207). Gives the statics it made, which the checker declares
/// with the others.
pub(crate) fn make(prog: &mut Program) -> Vec<MadeStatic> {
    let mut made = Vec::new();
    let mut statics = Vec::new();
    let mut inits = Vec::new();
    // The names of the types of the program, which the type parameter of what is made does not
    // take (choice 2815): a program may have a type `E`.
    let names = prog.structs.iter().map(|decl| &decl.name).chain(prog.enums.iter().map(|decl| &decl.name));
    let types: HashSet<String> = names.chain(prog.aliases.iter().map(|decl| &decl.name)).chain(prog.interfaces.iter().map(|decl| &decl.name)).map(|name| short_name(name).to_string()).collect();
    for decl in prog.structs.iter_mut() {
        let (encodes, decodes) = (asks(&decl.interfaces, &decl.methods, ENCODES), asks(&decl.interfaces, &decl.methods, DECODES));
        if !encodes && !decodes {
            continue;
        }
        let at = Made { span: decl.name_span };
        let table = format!("{}{NAMES}", decl.name);
        let written = format!("{}{NAMES}", short_name(&decl.name));
        // A field with `skip` is no member of the type outside (choice 3083).
        let kept: Vec<&FieldDecl> = decl.fields.iter().filter(|field| field.words.skip.is_none()).collect();
        let fields: Vec<&str> = kept.iter().map(|field| field.name.as_str()).collect();
        let members: Vec<(&str, Option<&str>)> = kept.iter().map(|field| (field.name.as_str(), field.words.outside.as_ref().map(|(name, _)| name.as_str()))).collect();
        let value = at.call(at.type_names(), "of", vec![at.text(short_name(&decl.name)), at.text(&names_text(&members))]);
        let (stat, init) = at.table(&table, value);
        statics.push(stat);
        inits.push(init);
        if encodes {
            decl.methods.push(at.method(&decl.generics, param_name("E", &decl.generics, &types), at.struct_body(&written, &fields)));
        }
        if decodes {
            decl.methods.push(at.decode_method(&decl.name, &decl.generics, param_name("D", &decl.generics, &types), !decl.sources.is_empty()));
        }
        made.push(MadeStatic { name: table, span: decl.name_span });
    }
    for decl in prog.enums.iter_mut() {
        let (encodes, decodes) = (asks(&decl.interfaces, &decl.methods, ENCODES), asks(&decl.interfaces, &decl.methods, DECODES));
        if !encodes && !decodes {
            continue;
        }
        let at = Made { span: decl.name_span };
        let table = format!("{}{NAMES}", decl.name);
        let written = format!("{}{NAMES}", short_name(&decl.name));
        let (stat, init) = at.table(&table, at.enum_names(decl));
        statics.push(stat);
        inits.push(init);
        if encodes {
            let body = match (decl.flags.is_some(), decl.word()) {
                (true, _) => at.flags_body(decl, &written),
                (false, "union") => at.union_body(decl, &written),
                (false, _) => vec![at.enum_body(decl, &written)],
            };
            decl.methods.push(at.method(&decl.generics, param_name("E", &decl.generics, &types), body));
        }
        if decodes {
            decl.methods.push(at.decode_method(&decl.name, &decl.generics, param_name("D", &decl.generics, &types), !decl.sources.is_empty()));
        }
        made.push(MadeStatic { name: table, span: decl.name_span });
    }
    prog.statics.extend(statics);
    prog.funcs.extend(inits);
    made
}

/// The name of the type parameter of a method the compiler writes for a type with the type
/// parameters `generics`: `first`, or as many of it as make a name that is neither theirs, which
/// its methods see, nor that of a type of the program.
fn param_name(first: &str, generics: &[TypeParam], types: &HashSet<String>) -> String {
    let mut name = first.to_string();
    while generics.iter().any(|generic| generic.name == name) || types.contains(&name) {
        name.push_str(first);
    }
    name
}

/// Whether the compiler writes the method of an interface for a type: the type names the
/// interface and writes no method of that name. A type made by its own `create` reads its values
/// with a `decode` of its own (choice 3215), which the checker asks of it.
fn asks(interfaces: &[(String, Span)], methods: &[Func], (interface, method): (&str, &str)) -> bool {
    let creates = method == DECODES.1 && methods.iter().any(|written| written.name == "create");
    interfaces.iter().any(|(name, _)| name == interface) && !methods.iter().any(|written| written.name == method) && !creates
}

/// The names of the members of a type as `TypeNames` takes them: each in every case of
/// `NameCase`, in its order, each followed by a line feed. A member with a name outside (`as
/// "access_token"`) has it in every case (choice 3083).
fn names_text(members: &[(&str, Option<&str>)]) -> String {
    let mut text = String::new();
    for (member, outside) in members {
        for case in member_cases(member, *outside) {
            text.push_str(&case);
            text.push('\n');
        }
    }
    text
}

/// The names of a member in each case of `NameCase`: its name outside in every one when it has
/// one, which no case changes.
pub(crate) fn member_cases(name: &str, outside: Option<&str>) -> [String; 5] {
    match outside {
        Some(outside) => std::array::from_fn(|_| outside.to_string()),
        None => cases(name),
    }
}

/// A name in each case of `NameCase`, in its order: as written, `snake_case`, `kebab-case`,
/// `PascalCase` and `UPPER_SNAKE_CASE`.
pub(crate) fn cases(name: &str) -> [String; 5] {
    let words = words(name);
    let lower: Vec<String> = words.iter().map(|word| word.to_lowercase()).collect();
    let pascal: String = lower
        .iter()
        .map(|word| {
            let mut letters = word.chars();
            letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
        })
        .collect();
    [name.to_string(), lower.join("_"), lower.join("-"), pascal, words.iter().map(|word| word.to_uppercase()).collect::<Vec<_>>().join("_")]
}

/// The words of a name as a program writes it: a capital letter starts one (`accessToken`,
/// `PaidLate`), and so does `_`; in a run of capitals the last starts the next word when a small
/// letter follows it (`HTTPServer`), and a digit stays with the word before it (`ipv4Address`).
fn words(name: &str) -> Vec<String> {
    let letters: Vec<char> = name.chars().collect();
    let mut words: Vec<String> = Vec::new();
    let mut word = String::new();
    for (at, &letter) in letters.iter().enumerate() {
        if letter == '_' {
            if !word.is_empty() {
                words.push(std::mem::take(&mut word));
            }
            continue;
        }
        let before = at.checked_sub(1).map(|before| letters[before]);
        let after = letters.get(at + 1).copied();
        let starts = letter.is_uppercase()
            && !word.is_empty()
            && (before.is_some_and(|before| before.is_lowercase() || before.is_ascii_digit()) || after.is_some_and(char::is_lowercase));
        if starts {
            words.push(std::mem::take(&mut word));
        }
        word.push(letter);
    }
    if !word.is_empty() {
        words.push(word);
    }
    words
}

/// Builds the tree of what is made, each part where the name of its type is written.
#[derive(Clone, Copy)]
struct Made {
    span: Span,
}

impl Made {
    fn expr(&self, kind: ExprKind) -> Expr {
        Expr { kind, span: self.span, ty: Ty::Void, moved: false }
    }

    fn var(&self, name: &str) -> Expr {
        self.expr(ExprKind::Var(name.to_string()))
    }

    fn field(&self, recv: Expr, name: &str) -> Expr {
        self.expr(ExprKind::Field { recv: Box::new(recv), name: name.to_string(), name_span: self.span, index: 0 })
    }

    fn call(&self, recv: Expr, name: &str, args: Vec<Expr>) -> Expr {
        self.expr(ExprKind::Method { recv: Box::new(recv), name: name.to_string(), name_span: self.span, args, callee: Callee::Plain })
    }

    fn lend(&self, mutable: bool, expr: Expr) -> Expr {
        self.expr(ExprKind::Borrow { mutable, expr: Box::new(expr) })
    }

    fn int(&self, value: usize) -> Expr {
        self.expr(ExprKind::Int(value as i128, IntTy::Int))
    }

    fn text(&self, value: &str) -> Expr {
        self.expr(ExprKind::Str(value.to_string()))
    }

    fn stmt(&self, kind: StmtKind) -> Stmt {
        Stmt { kind, span: self.span }
    }

    fn ty(&self, name: &str, args: Vec<TypeExpr>, mode: Option<Mode>) -> TypeExpr {
        TypeExpr { mode, holder: None, checked: false, locked: false, atomic: None, raw: 0, vector: false, is_async: false, name: name.to_string(), args, suffixes: Vec::new(), span: self.span }
    }

    /// `to.name(args)`, a call of the encoder.
    fn to(&self, name: &str, args: Vec<Expr>) -> Stmt {
        self.stmt(StmtKind::Expr(self.call(self.var(TO), name, args)))
    }

    /// `read Order#names`, the table of the type.
    fn names(&self, written: &str) -> Expr {
        self.lend(false, self.var(written))
    }

    /// `value.encode(ref to)`: the value writes itself.
    fn encode(&self, value: Expr) -> Stmt {
        self.stmt(StmtKind::Expr(self.call(value, "encode", vec![self.lend(true, self.var(TO))])))
    }

    /// `std.TypeNames`, the one of `std` also beside a type of the program with its name.
    fn type_names(&self) -> Expr {
        self.field(self.var(STD_MODULE), "TypeNames")
    }

    /// The static that holds the names of a type, and the function that gives its value.
    fn table(&self, name: &str, value: Expr) -> (StaticDecl, Func) {
        let ty = self.ty("std.TypeNames", Vec::new(), None);
        let init = Func {
            public: false,
            is_async: false,
            yields: false,
            export: false,
            ret: ty.clone(),
            name: static_init(name),
            name_span: self.span,
            this: None,
            this_ty: None,
            params: Vec::new(),
            from: Vec::new(),
            body: vec![self.stmt(StmtKind::Return(Some(value)))],
            foreign: None,
            variadic: false,
            generics: Vec::new(),
            owner_generics: Vec::new(),
            made_of: None,
            made: true,
        };
        let decl = StaticDecl { public: false, name: name.to_string(), name_span: self.span, locked: false, ty, init: init.name.clone(), local: None, consts: Vec::new(), statics: Vec::new(), value: None };
        (decl, init)
    }

    /// `public void encode<E>(read this, ref E to) where E : IEncoder { body }`, in a type with
    /// the type parameters `generics`; `param` is the name of its own (`param_name`).
    fn method(&self, generics: &[TypeParam], param: String, body: Block) -> Func {
        let encoder = TypeParam { name: param.clone(), span: self.span, bounds: vec![("std.IEncoder".to_string(), self.span)], clause: Some(self.span), asked: Some(self.span) };
        Func {
            public: true,
            is_async: false,
            yields: false,
            export: false,
            ret: self.ty("void", Vec::new(), None),
            name: "encode".to_string(),
            name_span: self.span,
            this: Some(This::Read),
            this_ty: None,
            params: vec![Param { ty: self.ty(&param, Vec::new(), Some(Mode::Ref)), name: TO.to_string(), span: self.span, default: None }],
            from: Vec::new(),
            body,
            foreign: None,
            variadic: false,
            generics: vec![encoder],
            owner_generics: generics.iter().map(|generic| TypeParam { asked: None, ..generic.clone() }).collect(),
            made_of: None,
            made: true,
        }
    }

    /// `public Result<Order, DecodeError> decode<D>(ref D from) where D : IDecoder`, of the type
    /// `name` with the type parameters `generics` (choice 3191). Its body is made when it is
    /// read (`decode_body`).
    /// `public Result<Order, DecodeError> decode<D>(ref D from) where D : IDecoder`; for a type that
    /// borrows from its input, `lends`, read from a decoder that lends and borrowing what it reads
    /// from: `decode<D>(ref D from) from from.source where D : ILendingDecoder` (choice 3214).
    fn decode_method(&self, name: &str, generics: &[TypeParam], param: String, lends: bool) -> Func {
        let interface = if lends { LENDS.0 } else { "std.IDecoder" };
        let decoder = TypeParam { name: param.clone(), span: self.span, bounds: vec![(interface.to_string(), self.span)], clause: Some(self.span), asked: Some(self.span) };
        let from = match lends {
            true => vec![FromItem { name: FROM.to_string(), source: Some(LENDS.1.to_string()), span: self.span }],
            false => Vec::new(),
        };
        let this = self.ty(short_name(name), generics.iter().map(|generic| self.ty(&generic.name, Vec::new(), None)).collect(), None);
        Func {
            public: true,
            is_async: false,
            yields: false,
            export: false,
            ret: self.ty("Result", vec![this, self.ty("std.DecodeError", Vec::new(), None)], None),
            name: DECODES.1.to_string(),
            name_span: self.span,
            this: None,
            this_ty: None,
            params: vec![Param { ty: self.ty(&param, Vec::new(), Some(Mode::Ref)), name: FROM.to_string(), span: self.span, default: None }],
            from,
            body: Vec::new(),
            foreign: None,
            variadic: false,
            generics: vec![decoder],
            owner_generics: generics.iter().map(|generic| TypeParam { asked: None, ..generic.clone() }).collect(),
            made_of: None,
            made: true,
        }
    }

    /// `if to.stopped() { return }`: an encoder that keeps an error is told nothing more (choice
    /// 3259), which is what ends the writing of a value that holds itself.
    fn unless_stopped(&self) -> Stmt {
        let stopped = self.call(self.var(TO), "stopped", Vec::new());
        self.when(stopped, vec![self.stmt(StmtKind::Return(None))])
    }

    /// A struct: unless the encoder has stopped, where it begins, each field by its place among
    /// the names and its value, and where it ends (choice 3190).
    fn struct_body(&self, written: &str, fields: &[&str]) -> Block {
        let mut body = vec![self.unless_stopped(), self.to("beginStruct", vec![self.names(written)])];
        for (at, field) in fields.iter().enumerate() {
            body.push(self.to("field", vec![self.names(written), self.int(at)]));
            body.push(self.encode(self.field(self.var("this"), field)));
        }
        body.push(self.to("endStruct", Vec::new()));
        body
    }

    /// An enum: its variant, by its place among the names.
    fn enum_body(&self, decl: &EnumDecl, written: &str) -> Stmt {
        let arms = decl.variants.iter().enumerate().map(|(at, variant)| self.arm(&variant.name, None, vec![self.to("writeVariant", vec![self.names(written), self.int(at)])])).collect();
        self.stmt(StmtKind::Expr(self.expr(ExprKind::Match { subject: Box::new(self.var("this")), arms, borrowed: false })))
    }

    /// A union: unless the encoder has stopped, its variant, and what it carries as the fields of
    /// a struct, named by the table of the variant (choice 3203).
    fn union_body(&self, decl: &EnumDecl, written: &str) -> Block {
        let mut arms = Vec::new();
        for (at, variant) in decl.variants.iter().enumerate() {
            let mut body = vec![self.to("beginVariant", vec![self.names(written), self.int(at)])];
            let bound: Vec<String> = (0..variant.fields.len()).map(|item| format!("item{item}")).collect();
            for (item, name) in bound.iter().enumerate() {
                let carried = self.call(self.var(written), "carried", vec![self.int(at)]);
                body.push(self.to("field", vec![carried, self.int(item)]));
                body.push(self.encode(self.var(name)));
            }
            body.push(self.to("endVariant", Vec::new()));
            let args = (!variant.fields.is_empty()).then(|| bound.iter().map(|name| Pattern { kind: PatternKind::Bind(name.clone()), span: self.span }).collect());
            arms.push(self.arm(&variant.name, args, body));
        }
        vec![self.unless_stopped(), self.stmt(StmtKind::Expr(self.expr(ExprKind::Match { subject: Box::new(self.var("this")), arms, borrowed: false })))]
    }

    fn arm(&self, variant: &str, args: Option<Vec<Pattern>>, body: Block) -> Arm {
        Arm { pattern: Pattern { kind: PatternKind::Variant { name: variant.to_string(), args, index: 0 }, span: self.span }, guard: None, body, value: None, span: self.span }
    }

    /// A `flags enum`: the list of the flags it has, each a variant by its place among the
    /// names (choice 3207), in the order they are declared.
    fn flags_body(&self, decl: &EnumDecl, written: &str) -> Block {
        let count = "count";
        let let_count = self.stmt(StmtKind::Let { ty: Some(self.ty("nint", Vec::new(), None)), name: count.to_string(), name_span: self.span, init: self.int(0), unpack: None });
        let counted = self.stmt(StmtKind::Assign { target: self.var(count), op: Some(BinOp::Add), value: self.int(1), through: false });
        let count_loop = self.stmt(StmtKind::ForEach { var: "_".to_string(), var_span: self.span, iter: self.var("this"), body: vec![counted], by: None, label: None, over: None, awaited: false });
        // `if flag == Access.Read { ... } else if ...`: a variant of several bits is never a flag
        // the loop gives, so its arm is never taken.
        let mut chain: Option<Block> = None;
        for (at, variant) in decl.variants.iter().enumerate().rev() {
            let flag = self.field(self.var(short_name(&decl.name)), &variant.name);
            let cond = self.expr(ExprKind::Binary(BinOp::Eq, Box::new(self.var("flag")), Box::new(flag)));
            let then = vec![self.to("writeVariant", vec![self.names(written), self.int(at)])];
            chain = Some(vec![self.stmt(StmtKind::If { cond, then, els: chain, after: Vec::new() })]);
        }
        let each = self.stmt(StmtKind::ForEach { var: "flag".to_string(), var_span: self.span, iter: self.var("this"), body: chain.unwrap_or_default(), by: None, label: None, over: None, awaited: false });
        vec![let_count, count_loop, self.to("beginList", vec![self.var(count)]), each, self.to("endList", Vec::new())]
    }

    /// The value of the table of an enum or a union: `TypeNames.ofEnum` with the number of each
    /// variant, or `TypeNames.ofUnion` with the table of the fields each variant carries.
    fn enum_names(&self, decl: &EnumDecl) -> Expr {
        let short = short_name(&decl.name);
        let variants: Vec<(&str, Option<&str>)> = decl.variants.iter().map(|variant| (variant.name.as_str(), None)).collect();
        let text = self.text(&names_text(&variants));
        if decl.word() == "union" {
            let carried = decl
                .variants
                .iter()
                .map(|variant| {
                    let fields: Vec<(&str, Option<&str>)> = variant.fields.iter().map(|field| (field.name.as_str(), None)).collect();
                    let value = self.call(self.type_names(), "of", vec![self.text(&variant.name), self.text(&names_text(&fields))]);
                    Item { values: vec![value], braced: false, span: self.span }
                })
                .collect();
            let list = self.ty("List", vec![self.ty("std.TypeNames", Vec::new(), None)], None);
            let carried = self.expr(ExprKind::Collection { ty: list, args: Vec::new(), items: Some(carried) });
            return self.call(self.type_names(), "ofUnion", vec![self.text(short), text, carried]);
        }
        // The number of a variant of an enum with numbers or of flags is its value as a `long`,
        // of an unsigned one its 64 bits (choice 3210); of another enum, its place.
        let numbered = decl.numbers.is_some() || decl.flags.is_some();
        let unsigned = decl.numbers.is_some_and(|(int, _)| !int.signed());
        let numbers = decl
            .variants
            .iter()
            .enumerate()
            .map(|(at, variant)| {
                let variant = self.field(self.var(short), &variant.name);
                let value = match (numbered, unsigned) {
                    (true, false) => self.expr(ExprKind::Cast { ty: Ty::Int(IntTy::Long), expr: Box::new(variant) }),
                    (true, true) => self.call(self.expr(ExprKind::Cast { ty: Ty::Int(IntTy::Ulong), expr: Box::new(variant) }), "wrappingToLong", Vec::new()),
                    (false, _) => self.expr(ExprKind::Int(at as i128, IntTy::Long)),
                };
                Item { values: vec![value], braced: false, span: self.span }
            })
            .collect();
        let list = self.ty("List", vec![self.ty("long", Vec::new(), None)], None);
        let numbers = self.lend(false, self.expr(ExprKind::Collection { ty: list, args: Vec::new(), items: Some(numbers) }));
        self.call(self.type_names(), "ofEnum", vec![self.text(short), text, numbers, self.expr(ExprKind::Bool(unsigned))])
    }

    fn null(&self) -> Expr {
        self.expr(ExprKind::Null)
    }

    fn boolean(&self, value: bool) -> Expr {
        self.expr(ExprKind::Bool(value))
    }

    fn not(&self, value: Expr) -> Expr {
        self.expr(ExprKind::Unary(UnOp::Not, Box::new(value)))
    }

    /// `try value`: the checker finds what it is tried on.
    fn attempt(&self, value: Expr) -> Expr {
        self.expr(ExprKind::Try { expr: Box::new(value), kind: TryKind::Null })
    }

    /// `Ok(value)` or `Error(value)`.
    fn result(&self, variant: &str, value: Expr) -> Expr {
        self.expr(ExprKind::Call { name: variant.to_string(), name_span: self.span, args: vec![value], callee: Callee::Plain })
    }

    /// `std.DecodeError.Missing`, a code of the model.
    fn decode_error(&self, code: &str) -> Expr {
        self.field(self.field(self.var(STD_MODULE), "DecodeError"), code)
    }

    /// `from.name(args)`, a call of the decoder.
    fn from(&self, name: &str, args: Vec<Expr>) -> Expr {
        self.call(self.var(FROM), name, args)
    }

    fn declare(&self, ty: TypeExpr, name: &str, init: Expr) -> Stmt {
        self.stmt(StmtKind::Let { ty: Some(ty), name: name.to_string(), name_span: self.span, init, unpack: None })
    }

    fn when(&self, cond: Expr, then: Block) -> Stmt {
        self.stmt(StmtKind::If { cond, then, els: None, after: Vec::new() })
    }

    fn give(&self, value: Expr) -> Stmt {
        self.stmt(StmtKind::Return(Some(value)))
    }

    fn is_null(&self, name: &str, negated: bool) -> Expr {
        self.expr(ExprKind::IsNull { expr: Box::new(self.var(name)), negated, shown: false })
    }

    fn matching(&self, subject: Expr, arms: Vec<Arm>) -> Expr {
        self.expr(ExprKind::Match { subject: Box::new(subject), arms, borrowed: false })
    }

    /// An arm of a `match` on a place, or with `None` its `_`, that runs `body`, or with a
    /// `value` gives it.
    fn arm_at(&self, place: Option<usize>, body: Block, value: Option<Expr>) -> Arm {
        let kind = match place {
            Some(place) => PatternKind::Int(place as i128),
            None => PatternKind::Wildcard,
        };
        Arm { pattern: Pattern { kind, span: self.span }, guard: None, body, value, span: self.span }
    }

    /// An arm of a `match` on a `Result`: `Ok(bound) => { body }`.
    fn result_arm(&self, variant: &str, bound: &str, body: Block) -> Arm {
        let bind = Pattern { kind: PatternKind::Bind(bound.to_string()), span: self.span };
        self.arm(variant, Some(vec![bind]), body)
    }

    /// `try std.encoding.keep(ref (kept), code)`: the first error of the value is kept, and one
    /// that stops the reading is given back.
    fn keep(&self, code: Expr) -> Stmt {
        self.keep_in(KEPT, code)
    }

    /// `try std.encoding.keep(ref (ended), code)`: the same into the local `kept`.
    fn keep_in(&self, kept: &str, code: Expr) -> Stmt {
        let keep = self.expr(ExprKind::Call { name: "std.encoding.keep".to_string(), name_span: self.span, args: vec![self.lend(true, self.var(kept)), code], callee: Callee::Plain });
        self.stmt(StmtKind::Expr(self.attempt(keep)))
    }
}

/// What the `decode` the compiler makes reads (choice 3212), found when it is read.
pub(crate) enum Reads {
    /// A struct: its fields, in their order.
    Struct(Vec<ReadField>),
    /// A union: each variant, with the fields it carries.
    Union(Vec<(String, Vec<ReadField>)>),
    /// An enum: its variants.
    Enum(Vec<String>),
    /// A `flags enum`: its flags, those of several bits among them.
    Flags(Vec<String>),
}

/// A field `decode` reads.
pub(crate) struct ReadField {
    pub name: String,
    /// Its type, as the checker found it.
    pub ty: Ty,
    /// What it holds when the input leaves it out: its default, as its literal is given it.
    pub default: Option<Expr>,
    /// What it borrows from the input, and whether it is a `?` of that; `None` for a field that
    /// owns its value.
    pub lent: Option<(Lent, bool)>,
}

/// What a field of a type that borrows from its input borrows from it (choice 3224).
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Lent {
    /// A `read string`: a text the input holds, `readLentString`.
    Text,
    /// A `read byte[]`: bytes the input holds, `readLentBytes`.
    Bytes,
    /// A value of a type that borrows from its input, read by its own `decode`.
    Value,
}

/// The type whose `decode` is made: its full name, that of the generic type for a copy of one,
/// and its types: those of the copy, or the type parameters of the generic type as it is
/// written; none for any other type.
pub(crate) struct ReadType<'r> {
    pub name: &'r str,
    pub types: &'r [Ty],
    /// A struct that names `IValidatable` (choice 3092): its value is checked once every field
    /// has read.
    pub validates: bool,
}

/// The body of the `decode` of a type (choices 3191, 3212 to 3219): what a program would write
/// for it by hand. `decoder` is the type of the decoder, its type parameter where the function is
/// read as written; `write` writes a type the checker found where a type is written.
///
/// A struct is read member by member until the decoder gives `null`, each field into a local of
/// its own, which `std.encoding` fills (`decodeField`): a member named twice is `Twice`, and the
/// error of a field that does not stop the reading is kept, the first one, and the rest is read,
/// so that the decoder finds every error of the value at once (choice 3194). A `T[N]` holds its
/// items from the start, its default or each at its zero, and the list the input gives is read
/// into their places (`decodeArrayField`, choice 3220); one that is no field is made by the
/// checker (`decode_made`, choice 4314). A field the input leaves out is `null`
/// when it is a `T?`, takes its default when it has one, and is `Missing` otherwise. What a
/// variant of a union carries is read so; an enum is read as the place of its variant among its
/// names, and a `flags enum` as the list of its flags, a flag the set has already, alone or in a
/// variant of several, `Twice`.
pub(crate) fn decode_body(of: &ReadType, reads: &Reads, decoder: &Ty, span: Span, write: &mut dyn FnMut(&Ty) -> TypeExpr) -> Block {
    let decoder = write(decoder);
    let mut reader = Reader { at: Made { span }, table: format!("{}{NAMES}", short_name(of.name)), decoder, write };
    match reads {
        Reads::Struct(fields) => reader.struct_read(of, fields),
        Reads::Union(variants) => reader.union_read(of, variants),
        Reads::Enum(variants) => reader.enum_read(of, variants),
        Reads::Flags(flags) => reader.flags_read(of, flags),
    }
}

/// Builds the body of a `decode`, as `Made` builds that of an `encode`.
struct Reader<'w> {
    at: Made,
    /// The table of the names of the type, as its module writes it: `Order#names`.
    table: String,
    /// The type of the decoder, as written.
    decoder: TypeExpr,
    write: &'w mut dyn FnMut(&Ty) -> TypeExpr,
}

impl Reader<'_> {
    /// A struct: where it begins, its fields, and the value made of them.
    fn struct_read(&mut self, of: &ReadType, fields: &[ReadField]) -> Block {
        let at = self.at;
        let table = self.table.clone();
        let mut body = vec![at.stmt(StmtKind::Expr(at.attempt(at.from("beginStruct", vec![at.names(&table)]))))];
        let (read, values) = self.read_fields(fields, &|at: &Made| at.names(&table), of.validates);
        body.extend(read);
        let read_names: Vec<&str> = fields.iter().map(|field| field.name.as_str()).collect();
        let fields_empty = fields.is_empty();
        let fields = fields.iter().zip(values).map(|(field, value)| FieldInit { name: field.name.clone(), span: at.span, value, index: 0 }).collect();
        let types = of.types.iter().map(|ty| (self.write)(ty)).collect();
        let made = at.expr(ExprKind::StructLit { name: of.name.to_string(), name_span: at.span, types, fields });
        if !of.validates {
            body.push(at.give(at.result("Ok", made)));
            return body;
        }
        // `var (checked) = Order { ... }`, `var (checks) = std.encoding.checksOf()`,
        // `(checked).validate(ref (checks))`, `try std.encoding.checksFound<D>(ref from, read Order#names,
        // "id\nlines\n", read (checks))` and `return Ok((checked))`: the value its `validate`
        // checked (choice 3668), with the names of the fields that are read, which a check names.
        // A check that fails is kept in the decoder, which says whether the value is given all the
        // same, to what holds it (choice 3703). An error of the call that ended the members is
        // given once the checks are made: every field had read.
        let names: String = read_names.iter().map(|name| format!("{name}\n")).collect();
        body.push(at.stmt(StmtKind::Let { ty: None, name: CHECKED.to_string(), name_span: at.span, init: made, unpack: None }));
        let start = at.expr(ExprKind::Call { name: "std.encoding.checksOf".to_string(), name_span: at.span, args: Vec::new(), callee: Callee::Plain });
        body.push(at.stmt(StmtKind::Let { ty: None, name: CHECKS.to_string(), name_span: at.span, init: start, unpack: None }));
        body.push(at.stmt(StmtKind::Expr(at.call(at.var(CHECKED), "validate", vec![at.lend(true, at.var(CHECKS))]))));
        let args = vec![at.lend(true, at.var(FROM)), at.names(&table), at.text(&names), at.lend(false, at.var(CHECKS))];
        let given = at.expr(ExprKind::Call { name: "std.encoding.checksFound".to_string(), name_span: at.span, args, callee: Callee::Typed(vec![self.decoder.clone()]) });
        body.push(at.stmt(StmtKind::Expr(at.attempt(given))));
        if !fields_empty {
            body.push(at.when(at.is_null(ENDED, true), vec![at.give(at.result("Error", at.var(ENDED)))]));
        }
        body.push(at.give(at.result("Ok", at.var(CHECKED))));
        body
    }

    /// A union: the place of its variant among its names, and what the variant carries, read as
    /// the fields of a struct with the names of the variant (choice 3203).
    fn union_read(&mut self, of: &ReadType, variants: &[(String, Vec<ReadField>)]) -> Block {
        let at = self.at;
        let table = self.table.clone();
        let begin = at.declare(at.ty("nint", Vec::new(), None), VARIANT, at.attempt(at.from("beginVariant", vec![at.names(&table)])));
        let mut arms = Vec::new();
        for (place, (variant, fields)) in variants.iter().enumerate() {
            let carried = |at: &Made| at.call(at.var(&table), "carried", vec![at.int(place)]);
            let (mut body, values) = self.read_fields(fields, &carried, false);
            let union = self.union_named(of);
            let made = match fields.is_empty() {
                true => at.field(union, variant),
                false => at.call(union, variant, values),
            };
            body.push(at.give(at.result("Ok", made)));
            arms.push(at.arm_at(Some(place), body, None));
        }
        // A place the type does not have: a decoder finds none, and tells it so.
        let unknown = at.give(at.result("Error", at.from("fail", vec![at.decode_error("UnknownVariant")])));
        arms.push(at.arm_at(None, vec![unknown], None));
        vec![begin, at.stmt(StmtKind::Expr(at.matching(at.var(VARIANT), arms)))]
    }

    /// The union as its variants are built on it: `Shape`, or with its types `Maybe<int>`.
    fn union_named(&mut self, of: &ReadType) -> Expr {
        let at = self.at;
        if of.types.is_empty() {
            return at.var(of.name);
        }
        let types = of.types.iter().map(|ty| (self.write)(ty)).collect();
        at.expr(ExprKind::Collection { ty: at.ty(of.name, types, None), args: Vec::new(), items: None })
    }

    /// An enum: the place of its variant among its names.
    fn enum_read(&mut self, of: &ReadType, variants: &[String]) -> Block {
        let at = self.at;
        let read = at.attempt(at.from("readVariant", vec![at.names(&self.table)]));
        let mut arms: Vec<Arm> = variants.iter().enumerate().map(|(place, variant)| at.arm_at(Some(place), Vec::new(), Some(at.result("Ok", at.field(at.var(of.name), variant))))).collect();
        arms.push(at.arm_at(None, Vec::new(), Some(at.result("Error", at.from("fail", vec![at.decode_error("UnknownVariant")])))));
        vec![at.give(at.matching(read, arms))]
    }

    /// A `flags enum`: the list of its flags (choice 3207), each a variant by its place among
    /// its names, put together with `|`.
    fn flags_read(&mut self, of: &ReadType, flags: &[String]) -> Block {
        let at = self.at;
        let set = (self.write)(&Ty::Enum(of.name.to_string()));
        let kept = (self.write)(&Ty::Nullable(Box::new(Ty::Enum(DECODE_ERROR.to_string()))));
        let none = || at.call(at.var(of.name), "none", Vec::new());
        let mut body = vec![at.stmt(StmtKind::Discard(at.attempt(at.from("beginList", Vec::new())))), at.declare(set.clone(), VALUE, none()), at.declare(kept, KEPT, at.null())];
        // The flag at the place the decoder gives, or none at a place the enum does not have.
        let mut arms: Vec<Arm> = flags.iter().enumerate().map(|(place, flag)| at.arm_at(Some(place), Vec::new(), Some(at.field(at.var(of.name), flag)))).collect();
        arms.push(at.arm_at(None, Vec::new(), Some(none())));
        let flag = at.declare(set, FLAG, at.matching(at.var(INDEX), arms));
        let empty = || at.call(at.var(FLAG), "isEmpty", Vec::new());
        let both = at.expr(ExprKind::Binary(BinOp::BitAnd, Box::new(at.var(VALUE)), Box::new(at.var(FLAG))));
        let refused = at.expr(ExprKind::Binary(BinOp::Or, Box::new(empty()), Box::new(at.not(at.call(both, "isEmpty", Vec::new())))));
        let code = at.expr(ExprKind::Cond { cond: Box::new(empty()), then: Box::new(at.decode_error("UnknownVariant")), els: Box::new(at.decode_error("Twice")) });
        let added = at.stmt(StmtKind::Assign { target: at.var(VALUE), op: Some(BinOp::BitOr), value: at.var(FLAG), through: false });
        let arms = vec![
            at.result_arm("Ok", INDEX, vec![flag, at.when(refused, vec![at.keep(at.from("fail", vec![code]))]), added]),
            at.result_arm("Error", CODE, vec![at.keep(at.var(CODE))]),
        ];
        let each = at.stmt(StmtKind::Expr(at.matching(at.from("readVariant", vec![at.names(&self.table)]), arms)));
        body.push(at.stmt(StmtKind::While { cond: at.attempt(at.from("nextItem", Vec::new())), body: vec![each], after: Vec::new(), label: None }));
        body.push(at.when(at.is_null(KEPT, true), vec![at.give(at.result("Error", at.var(KEPT)))]));
        body.push(at.give(at.result("Ok", at.var(VALUE))));
        body
    }

    /// Reads the fields of a struct, or those a variant of a union carries, which `table` names:
    /// each member into the local of its field until the decoder gives `null`; then the errors of
    /// the fields left out, and the defaults of those that have one. Gives the statements, and
    /// the value of each field as its struct or its variant is given it.
    ///
    /// `checked` says the struct has a `validate`, which is called when every field has read: the
    /// error of the call that ends the members, which a decoder that reads one value gives with
    /// the end of the value (choice 3302), is then kept apart, in `(ended)`, and is no error of
    /// a field.
    fn read_fields(&mut self, fields: &[ReadField], table: &dyn Fn(&Made) -> Expr, checked: bool) -> (Block, Vec<Expr>) {
        let at = self.at;
        let mut body = Vec::new();
        for (index, field) in fields.iter().enumerate() {
            let (held, first) = match (field.lent, &field.ty) {
                // A text or bytes lent from the input is held as a window that may be missing
                // until the input gives it (choice 3224).
                (Some((Lent::Text | Lent::Bytes, _)), ty) => ((self.write)(&lent_window(ty)), at.null()),
                // A `T[N]` holds its items from the start, its default or each at its zero, until
                // the input gives them in their places (choice 3220).
                (None, Ty::Array(..)) => {
                    let ty = (self.write)(&field.ty);
                    let zeros = at.expr(ExprKind::Array { ty: ty.clone(), args: Vec::new(), items: None });
                    (ty, field.default.clone().unwrap_or(zeros))
                }
                // A `T?` is held as it is: `null` until the input names it, and after that too
                // when it is what the input gives.
                (_, Ty::Nullable(_)) => ((self.write)(&field.ty), at.null()),
                (_, ty) => ((self.write)(&Ty::Nullable(Box::new(ty.clone()))), at.null()),
            };
            body.push(at.declare(held, &local("field", index), first));
            body.push(at.declare(at.ty("bool", Vec::new(), None), &local("named", index), at.boolean(false)));
        }
        if !fields.is_empty() {
            let kept = (self.write)(&Ty::Nullable(Box::new(Ty::Enum(DECODE_ERROR.to_string()))));
            body.push(at.declare(kept.clone(), KEPT, at.null()));
            if checked {
                body.push(at.declare(kept, ENDED, at.null()));
            }
        }
        // `nint? (index) = try from.nextField(Order#names)`, until it is `null`.
        let index_ty = (self.write)(&Ty::Nullable(Box::new(Ty::Int(IntTy::Nint))));
        let mut each = if fields.is_empty() {
            vec![at.declare(index_ty, INDEX, at.attempt(at.from("nextField", vec![table(&at)])))]
        } else {
            // An error that does not stop the reading ends the members: it is kept, and the
            // members left out are told as after any end (choice 3302).
            let given = at.stmt(StmtKind::Assign { target: at.var(INDEX), op: None, value: at.var(VALUE), through: false });
            let ended = if checked { ENDED } else { KEPT };
            let arms = vec![at.result_arm("Ok", VALUE, vec![given]), at.result_arm("Error", CODE, vec![at.keep_in(ended, at.var(CODE)), at.stmt(StmtKind::Break(None))])];
            vec![at.declare(index_ty, INDEX, at.null()), at.stmt(StmtKind::Expr(at.matching(at.from("nextField", vec![table(&at)]), arms)))]
        };
        each.push(at.when(at.is_null(INDEX, false), vec![at.stmt(StmtKind::Break(None))]));
        // A place the type does not have: a decoder gives none, and its value is passed over.
        let pass = at.stmt(StmtKind::Expr(at.attempt(at.from("skipValue", Vec::new()))));
        if fields.is_empty() {
            each.push(pass);
        } else {
            let mut arms = Vec::new();
            for (index, field) in fields.iter().enumerate() {
                if let Some((lent, nullable)) = field.lent {
                    let read = self.read_lent(index, &field.ty, lent, nullable);
                    arms.push(at.arm_at(Some(index), read, None));
                    continue;
                }
                let (call, item) = match &field.ty {
                    // A `byte[N]` is read as bytes, as it is written.
                    Ty::Array(item, _) if **item == Ty::Int(IntTy::Byte) => ("decodeBytesField", None),
                    Ty::Array(item, _) => ("decodeArrayField", Some(&**item)),
                    Ty::Nullable(inner) => ("decodeNullableField", Some(&**inner)),
                    ty => ("decodeField", Some(ty)),
                };
                let mut types: Vec<TypeExpr> = item.into_iter().map(|ty| (self.write)(ty)).collect();
                types.push(self.decoder.clone());
                let args = vec![at.lend(true, at.var(FROM)), at.lend(true, at.var(&local("field", index))), at.lend(true, at.var(&local("named", index))), at.lend(true, at.var(KEPT))];
                let read = at.expr(ExprKind::Call { name: format!("std.encoding.{call}"), name_span: at.span, args, callee: Callee::Typed(types) });
                arms.push(at.arm_at(Some(index), vec![at.stmt(StmtKind::Expr(at.attempt(read)))], None));
            }
            arms.push(at.arm_at(None, vec![pass], None));
            each.push(at.stmt(StmtKind::Expr(at.matching(at.var(INDEX), arms))));
        }
        body.push(at.stmt(StmtKind::While { cond: at.boolean(true), body: each, after: Vec::new(), label: None }));
        let mut values = Vec::new();
        for (index, field) in fields.iter().enumerate() {
            let held = at.var(&local("field", index));
            let left_out = || at.not(at.var(&local("named", index)));
            // Kept in the decoder with the member left out.
            let missing = || at.when(left_out(), vec![at.keep(at.from("missing", vec![table(&at), at.int(index)]))]);
            let array = field.lent.is_none() && matches!(field.ty, Ty::Array(..));
            let nullable = match field.lent {
                Some((_, nullable)) => nullable,
                None => matches!(field.ty, Ty::Nullable(_)),
            };
            values.push(match (&field.default, array, nullable) {
                // A `T[N]` holds its value from the start.
                (None, true, _) => {
                    body.push(missing());
                    held
                }
                (Some(_), true, _) => held,
                // A `T?` the input gives as `null` stays `null`: the default is for one left out.
                (Some(default), _, true) if !matches!(default.kind, ExprKind::Null) => {
                    let given = at.stmt(StmtKind::Assign { target: at.var(&local("field", index)), op: None, value: default.clone(), through: false });
                    body.push(at.when(left_out(), vec![given]));
                    held
                }
                (_, _, true) => held,
                // When no error is kept, every field left out has its value, and the `return` is
                // never reached.
                (None, _, _) => {
                    body.push(missing());
                    let missing = at.expr(ExprKind::Return(Some(Box::new(at.result("Error", at.decode_error("Missing"))))));
                    at.expr(ExprKind::Coalesce { left: Box::new(held), right: Box::new(missing), on_result: false })
                }
                (Some(default), _, _) => at.expr(ExprKind::Coalesce { left: Box::new(held), right: Box::new(default.clone()), on_result: false }),
            });
        }
        if !fields.is_empty() {
            body.push(at.when(at.is_null(KEPT, true), vec![at.give(at.result("Error", at.var(KEPT)))]));
        }
        (body, values)
    }
}

impl Reader<'_> {
    /// A field that borrows from the input (choice 3224), read into its local as `decodeField`
    /// reads another: one given twice is `Twice`, the error of its value is kept, and a `?` of it
    /// stays `null` when the input gives `null`. A text and bytes are what the decoder lends, a
    /// value of a type that borrows is read by its own `decode`.
    fn read_lent(&mut self, index: usize, ty: &Ty, lent: Lent, nullable: bool) -> Block {
        let at = self.at;
        let read = match lent {
            Lent::Text => at.from("readLentString", Vec::new()),
            Lent::Bytes => at.from("readLentBytes", Vec::new()),
            Lent::Value => {
                let ty = match ty {
                    Ty::Nullable(inner) => &**inner,
                    other => other,
                };
                let owner = at.expr(ExprKind::Collection { ty: (self.write)(ty), args: Vec::new(), items: None });
                at.call(owner, DECODES.1, vec![at.lend(true, at.var(FROM))])
            }
        };
        let given = at.stmt(StmtKind::Assign { target: at.var(&local("field", index)), op: None, value: at.var(VALUE), through: false });
        let arms = vec![at.result_arm("Ok", VALUE, vec![given]), at.result_arm("Error", CODE, vec![at.keep(at.var(CODE))])];
        let mut body = vec![at.stmt(StmtKind::Expr(at.matching(read, arms)))];
        if nullable {
            body = vec![at.when(at.not(at.attempt(at.from("readNull", Vec::new()))), body)];
        }
        let lent = |name: &str| at.lend(true, at.var(name));
        let args = vec![lent(FROM), lent(&local("named", index)), lent(KEPT)];
        let twice = at.expr(ExprKind::Call { name: "std.encoding.twice".to_string(), name_span: at.span, args, callee: Callee::Typed(vec![self.decoder.clone()]) });
        vec![at.when(at.not(at.attempt(twice)), body)]
    }
}

/// The window of a text or bytes lent from the input that may be missing: `read string?` for a
/// `read string`.
fn lent_window(ty: &Ty) -> Ty {
    match ty {
        Ty::Read(inner) if !matches!(**inner, Ty::Nullable(_)) => Ty::Read(Box::new(Ty::Nullable(inner.clone()))),
        other => other.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::cases;

    #[test]
    fn the_cases_of_a_name() {
        assert_eq!(cases("accessToken"), ["accessToken", "access_token", "access-token", "AccessToken", "ACCESS_TOKEN"].map(String::from));
        assert_eq!(cases("PaidLate"), ["PaidLate", "paid_late", "paid-late", "PaidLate", "PAID_LATE"].map(String::from));
        assert_eq!(cases("id"), ["id", "id", "id", "Id", "ID"].map(String::from));
        assert_eq!(cases("ipv4Address"), ["ipv4Address", "ipv4_address", "ipv4-address", "Ipv4Address", "IPV4_ADDRESS"].map(String::from));
        assert_eq!(cases("HTTPServer"), ["HTTPServer", "http_server", "http-server", "HttpServer", "HTTP_SERVER"].map(String::from));
        assert_eq!(cases("user_name"), ["user_name", "user_name", "user-name", "UserName", "USER_NAME"].map(String::from));
    }
}
