//! The `encode` the compiler writes for a type that names `IEncodable` and writes none (choices
//! 3187, 3190, 3203 to 3205, 3207): a method with a type parameter of its own, made as a tree
//! before the types are read, and checked as a body written by hand is, so that each format is
//! given the calls a program would write for it. The names of the type are a static of its
//! module, `Order#names`, a `TypeNames` made the first time it is read (choice 3192).

use crate::ast::{short_name, static_init, Arm, BinOp, Block, Callee, EnumDecl, Expr, ExprKind, Func, Item, Mode, Param, Pattern, PatternKind, Program, StaticDecl, Stmt, StmtKind, This, TypeExpr, TypeParam};
use crate::diag::Span;
use crate::source::STD_MODULE;
use crate::types::{IntTy, Ty};

/// How the name of the static that holds the names of a type ends: no name a program writes
/// has `#`.
pub const NAMES: &str = "#names";

/// The name of the encoder `encode` is lent.
const TO: &str = "to";

/// A static the compiler made, by its full name, and where it stands: the name of its type.
pub(crate) struct MadeStatic {
    pub name: String,
    pub span: Span,
}

/// Makes `encode` and its table of names for each struct and enum of `prog` that names
/// `IEncodable` and writes no `encode` of its own, each `flags enum` among them (choice 3207).
/// Gives the statics it made, which the checker declares with the others.
pub(crate) fn make(prog: &mut Program) -> Vec<MadeStatic> {
    let mut made = Vec::new();
    let mut statics = Vec::new();
    let mut inits = Vec::new();
    for decl in prog.structs.iter_mut().filter(|decl| asks(&decl.interfaces, &decl.methods)) {
        let at = Made { span: decl.name_span };
        let table = format!("{}{NAMES}", decl.name);
        let written = format!("{}{NAMES}", short_name(&decl.name));
        let fields: Vec<&str> = decl.fields.iter().map(|field| field.name.as_str()).collect();
        let value = at.call(at.type_names(), "of", vec![at.text(short_name(&decl.name)), at.text(&names_text(&fields))]);
        let (stat, init) = at.table(&table, value);
        statics.push(stat);
        inits.push(init);
        decl.methods.push(at.method(&decl.generics, at.struct_body(&written, &fields)));
        made.push(MadeStatic { name: table, span: decl.name_span });
    }
    for decl in prog.enums.iter_mut().filter(|decl| asks(&decl.interfaces, &decl.methods)) {
        let at = Made { span: decl.name_span };
        let table = format!("{}{NAMES}", decl.name);
        let written = format!("{}{NAMES}", short_name(&decl.name));
        let (stat, init) = at.table(&table, at.enum_names(decl));
        statics.push(stat);
        inits.push(init);
        let body = match (decl.flags.is_some(), decl.word()) {
            (true, _) => at.flags_body(decl, &written),
            (false, "union") => vec![at.union_body(decl, &written)],
            (false, _) => vec![at.enum_body(decl, &written)],
        };
        decl.methods.push(at.method(&decl.generics, body));
        made.push(MadeStatic { name: table, span: decl.name_span });
    }
    prog.statics.extend(statics);
    prog.funcs.extend(inits);
    made
}

/// Whether the compiler writes `encode` for a type: it names `IEncodable` and writes none.
fn asks(interfaces: &[(String, Span)], methods: &[Func]) -> bool {
    interfaces.iter().any(|(name, _)| name == "IEncodable") && !methods.iter().any(|method| method.name == "encode")
}

/// The names of the members of a type as `TypeNames` takes them: each in every case of
/// `NameCase`, in its order, each followed by a line feed.
fn names_text(members: &[&str]) -> String {
    let mut text = String::new();
    for member in members {
        for case in cases(member) {
            text.push_str(&case);
            text.push('\n');
        }
    }
    text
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
    /// the type parameters `generics`.
    fn method(&self, generics: &[TypeParam], body: Block) -> Func {
        // A type parameter of the type is seen in its methods, so the encoder's has another name.
        let mut param = "E".to_string();
        while generics.iter().any(|generic| generic.name == param) {
            param.push('E');
        }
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

    /// A struct: where it begins, each field by its place among the names and its value, and
    /// where it ends (choice 3190).
    fn struct_body(&self, written: &str, fields: &[&str]) -> Block {
        let mut body = vec![self.to("beginStruct", vec![self.names(written)])];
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

    /// A union: its variant, and what it carries as the fields of a struct, named by the table
    /// of the variant (choice 3203).
    fn union_body(&self, decl: &EnumDecl, written: &str) -> Stmt {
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
        self.stmt(StmtKind::Expr(self.expr(ExprKind::Match { subject: Box::new(self.var("this")), arms, borrowed: false })))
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
        let variants: Vec<&str> = decl.variants.iter().map(|variant| variant.name.as_str()).collect();
        let text = self.text(&names_text(&variants));
        if decl.word() == "union" {
            let carried = decl
                .variants
                .iter()
                .map(|variant| {
                    let fields: Vec<&str> = variant.fields.iter().map(|field| field.name.as_str()).collect();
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
