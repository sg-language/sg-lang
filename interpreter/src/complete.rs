//! What may be written at the cursor (`textDocument/completion`, choices 2527-2535).
//!
//! The text is checked once more with a made-up name, `check::HOLE`, in place of the word the
//! cursor is in: the line being written reads as far as it can, and what the checker finds on the
//! way is what is offered. After a dot, the members of what stands in front of it, by its type
//! (2528): the fields and methods of a value, the variants and the functions of a type named there,
//! the public names of a module. Where a name stands alone, what may stand in that place and nothing
//! else (4406, `src/place.rs`): what has the type the place asks for first (4407), then the variables
//! seen there, the innermost first, then the names of the program the file sees, then the language's
//! own (2529). In the braces of a value of a struct, its fields that are not written there yet, and
//! nothing else (4403). After `use`, the modules (2531). In a comment, a text or a number, nothing.
//!
//! Only the name is written in (2530); what it is and what its comment says go with it (2533).

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::ast::short_name;
use crate::check::{language_type, BUILTINS, HOLE};
use crate::help;
use crate::index::{Index, Symbol, SymbolKind, Target};
use crate::lexer::{self, Part, Tok};
use crate::place;
use crate::types::Ty;
use crate::diag::Span;

/// Where the cursor is, as what may be written there.
#[derive(Debug, PartialEq)]
pub enum Context {
    /// After a dot: what stands in front of it ends here, in the file.
    Member(usize),
    /// A name standing alone.
    Name,
    /// The name of the declaration a test is the example of, after `test` at the start of a line
    /// (choice 2807): of the file, or a method of the type of the file written before a dot.
    Example(Option<String>),
    /// A module, after `use`.
    Module,
}

/// One thing offered, in the protocol's words.
#[derive(Debug)]
pub struct Item {
    pub label: String,
    /// The protocol's `CompletionItemKind`.
    pub kind: u32,
    /// What it is, in a line: as it is declared.
    pub detail: String,
    /// What its comment, or its page, tells of it, as markdown.
    pub doc: String,
    /// How it is ordered among the others.
    pub sort: String,
}

const METHOD: u32 = 2;
const FUNCTION: u32 = 3;
const FIELD: u32 = 5;
const VARIABLE: u32 = 6;
const CLASS: u32 = 7;
const MODULE: u32 = 9;
const ENUM: u32 = 13;
const KEYWORD: u32 = 14;
const VARIANT: u32 = 20;
const CONSTANT: u32 = 21;
const STRUCT: u32 = 22;
const TYPE_PARAMETER: u32 = 25;
const INTERFACE: u32 = 8;

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The word the cursor at `at` is in or right after: where it starts and where it ends.
pub fn word_around(text: &str, at: usize) -> (usize, usize) {
    let at = at.min(text.len());
    let start = text[..at].char_indices().rev().take_while(|(_, c)| is_word(*c)).last().map_or(at, |(start, _)| start);
    let end = text[at..].char_indices().find(|(_, c)| !is_word(*c)).map_or(text.len(), |(end, _)| at + end);
    (start, end)
}

/// Whether the place is inside a comment, a text or a character, outside the code of a `{...}`
/// of an interpolated text.
fn in_words(text: &str, at: usize) -> bool {
    let (tokens, _) = lexer::lex_all(text, Span::new(0, text.len()), None);
    let next = tokens.partition_point(|token| token.span.start < at);
    if let Some(token) = next.checked_sub(1).map(|before| &tokens[before]) {
        if at < token.span.end || (at == token.span.end && matches!(token.tok, Tok::Str(_) | Tok::Char(_) | Tok::Interp(_)) && !text[..at].ends_with(['"', '\''])) {
            return match &token.tok {
                Tok::Str(_) | Tok::Char(_) => true,
                Tok::Interp(parts) => !parts.iter().any(|part| matches!(part, Part::Code(span, _) if span.start <= at && at <= span.end)),
                _ => false,
            };
        }
    }
    // Not in a token the lexer read whole: a comment, or a text or a character not closed yet,
    // as the line reads up to the place.
    let line_start = text[..at].rfind('\n').map_or(0, |end| end + 1);
    let (open, comment) = line_state(&text[line_start..at]);
    comment || matches!(open.last(), Some(Open::Text | Open::Interpolated | Open::Char | Open::Raw(_) | Open::RawInterpolated(_)))
}

/// What may be written at the word from `start` to the cursor at `at`; `None` where nothing is
/// offered.
pub fn context(text: &str, start: usize, at: usize) -> Option<Context> {
    if in_words(text, at) {
        return None;
    }
    let word = &text[start..at];
    // A number is being written.
    if word.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let line_start = text[..start].rfind('\n').map_or(0, |end| end + 1);
    let before = &text[line_start..start];
    if let Some(rest) = before.trim_start().strip_prefix("use ") {
        return rest.chars().all(|c| is_word(c) || c == '.' || c == ' ').then_some(Context::Module);
    }
    // `test half`, `test Path.join`: a test of the top of the file, not `test "name"`.
    if let Some(rest) = before.strip_prefix("test ") {
        let rest = rest.trim_start();
        if rest.is_empty() {
            return Some(Context::Example(None));
        }
        if let Some(owner) = rest.strip_suffix('.').filter(|owner| !owner.is_empty() && owner.chars().all(is_word)) {
            return Some(Context::Example(Some(owner.to_string())));
        }
    }
    let Some(front) = before.strip_suffix('.') else { return Some(Context::Name) };
    // `none?.items`: the `?` is the dot's.
    let front = front.strip_suffix('?').unwrap_or(front);
    // `0..` is a range, and `1.` a number.
    if front.ends_with('.') {
        return Some(Context::Name);
    }
    let front = front.trim_end();
    // `.next()` at the start of a line: what it is called on ends on a line above.
    if front.is_empty() {
        let above = text[..line_start].trim_end();
        return (!above.is_empty()).then_some(Context::Member(above.len()));
    }
    // After a number with nothing written yet, a fraction is being written, `1.5`; once a letter
    // is, a member: `3.equals`.
    let number = front.rsplit(|c: char| !is_word(c)).next().is_some_and(|last| last.starts_with(|c: char| c.is_ascii_digit()));
    if number && word.is_empty() {
        return None;
    }
    Some(Context::Member(line_start + front.len()))
}

fn symbol_kind(kind: SymbolKind) -> u32 {
    match kind {
        SymbolKind::Function => FUNCTION,
        SymbolKind::Method => METHOD,
        SymbolKind::Struct => STRUCT,
        SymbolKind::Enum => ENUM,
        SymbolKind::Variant => VARIANT,
        SymbolKind::Field => FIELD,
        SymbolKind::Alias => CLASS,
        SymbolKind::Interface => INTERFACE,
        SymbolKind::Const => CONSTANT,
        SymbolKind::Static | SymbolKind::CVariable | SymbolKind::Parameter | SymbolKind::Local => VARIABLE,
        SymbolKind::TypeParameter => TYPE_PARAMETER,
    }
}

/// Where a name of a program may be written (choice 4406).
fn where_written(symbol: &Symbol) -> u32 {
    match symbol.kind {
        _ if symbol.origin == crate::index::Origin::Std => where_type_written(&symbol.name),
        SymbolKind::Interface => place::OF_INTERFACES,
        SymbolKind::Struct | SymbolKind::Enum | SymbolKind::Alias | SymbolKind::TypeParameter => place::OF_TYPES,
        SymbolKind::Const => place::OF_VALUES | place::PATTERN,
        _ => place::OF_VALUES,
    }
}

/// Where a type of the language's own may be written: an interface is named `IReader`, and one no
/// value starts with is written where a type is, or a value with one in front, `new`.
fn where_type_written(name: &str) -> u32 {
    let mut first = name.chars();
    match (first.next(), first.next()) {
        (Some('I'), Some(second)) if second.is_uppercase() => place::OF_INTERFACES,
        _ if given_only().contains(name) => place::OF_INTERFACES,
        _ => place::OF_TYPES,
    }
}

/// The types of the language's own no value starts with: a struct with a field that is not
/// public, which braces do not build, and with no function of its own that gives one. A function
/// of another type does, `Gzip.compressor()`.
pub fn given_only() -> &'static HashSet<&'static str> {
    static FOUND: std::sync::OnceLock<HashSet<&'static str>> = std::sync::OnceLock::new();
    FOUND.get_or_init(|| {
        let mut found = HashSet::new();
        for (_, text) in crate::source::std_files() {
            let mut lines = text.lines();
            while let Some(line) = lines.next() {
                let Some(name) = line.strip_prefix("public struct ").and_then(|rest| rest.split(|c: char| !is_word(c)).next()) else { continue };
                let (mut kept, mut made) = (false, false);
                // The members, each written four in, up to the `}` at the margin.
                for member in lines.by_ref().take_while(|line| *line != "}") {
                    let Some(member) = member.strip_prefix("    ").filter(|member| member.starts_with(|c: char| c.is_alphabetic())) else { continue };
                    let head = member.split_once('=').map_or(member, |(head, _)| head);
                    match (head.split_once('('), member.starts_with("public ")) {
                        // A field, `align(16) float[4] lanes` among them.
                        (None, public) => kept |= !public,
                        (Some((_, params)), true) => made |= !["this", "read this", "ref this"].iter().any(|this| params.strip_prefix(this).is_some_and(|rest| rest.starts_with([',', ')']))),
                        _ => {}
                    }
                }
                if kept && !made {
                    found.insert(name);
                }
            }
        }
        found
    })
}

/// A word of the language as it is offered: first, where nothing else says its place.
fn word_offered(name: &str) -> Item {
    let summary = help::words().find(|(word, ..)| *word == name).map_or(String::new(), |(_, _, summary, _)| crate::lsp::markdown_text(summary));
    Item { label: name.to_string(), kind: KEYWORD, detail: "keyword".to_string(), doc: summary, sort: "0".to_string() }
}

/// What the place of a value asks for (choice 4407).
struct Asked<'a> {
    index: &'a Index,
    /// The type, without a `read` or a `ref`, and without its `?`.
    ty: Ty,
    /// Whether `null` is a value of it.
    nullable: bool,
    /// The type as it is written, for the functions that give one.
    written: String,
    /// The name of its type, without what it holds: `List`.
    name: Option<String>,
}

impl<'a> Asked<'a> {
    fn new(index: &'a Index, ty: &Ty) -> Self {
        let bare = ty.strip_borrow();
        let (ty, nullable) = match bare {
            Ty::Nullable(inner) => ((**inner).clone(), true),
            _ => (bare.clone(), false),
        };
        let name = language_type(&ty).map(|name| short_name(&name).to_string());
        Asked { index, written: crate::source::plain(&ty.to_string()), nullable, name, ty }
    }

    /// Whether a value of this type goes there as it is.
    fn takes(&self, ty: &Ty) -> bool {
        match ty.strip_borrow() {
            Ty::Nullable(inner) => self.nullable && **inner == self.ty,
            ty => match (ty, &self.ty) {
                (Ty::Int(from), Ty::Int(to)) => from == to || from.widens_to(*to),
                (ty, asked) => ty == asked,
            },
        }
    }

    /// Whether this is the type that is asked for, a value of it, or a function that gives one.
    fn takes_symbol(&self, id: usize) -> bool {
        let symbol = &self.index.symbols[id];
        match symbol.kind {
            SymbolKind::Struct | SymbolKind::Enum => self.index.owner_symbol(&self.ty) == Some(id),
            SymbolKind::Function => symbol.shown.strip_prefix(self.written.as_str()).and_then(|rest| rest.strip_prefix(' ')).is_some_and(|rest| rest.starts_with(symbol.name.as_str())),
            _ => symbol.ty.as_ref().is_some_and(|ty| self.takes(ty)),
        }
    }

    /// Whether a type of the language's own of this name is the one asked for.
    fn named(&self, name: &str) -> bool {
        self.name.as_deref() == Some(name)
    }

    /// Whether this word of the language is a value of it.
    fn word(&self, word: &str) -> bool {
        match word {
            "true" | "false" => self.ty == Ty::Bool,
            "null" => self.nullable,
            "Ok" | "Error" => matches!(self.ty, Ty::Result(..)),
            _ => false,
        }
    }
}

/// What is offered, and the names already in it.
struct Offer<'a> {
    index: &'a Index,
    /// The module of the file the cursor is in.
    module: &'a str,
    items: Vec<Item>,
    taken: HashSet<String>,
}

impl Offer<'_> {
    fn push(&mut self, item: Item) {
        if !item.label.starts_with("sgCompletion") && self.taken.insert(item.label.clone()) {
            self.items.push(item);
        }
    }

    /// The fields of a struct that may be named at the cursor, in the order they are given, each
    /// with its type and its default; those the file sees.
    fn fields(&mut self, fields: &[usize], sources: &crate::source::Sources) {
        for (at, id) in fields.iter().enumerate() {
            let symbol = &self.index.symbols[*id];
            if self.sees(symbol) {
                let detail = format!("{} {}", symbol.shown, default_written(symbol, sources)).trim_end().to_string();
                self.push(Item { label: symbol.name.clone(), kind: FIELD, detail, doc: self.index.told(*id), sort: format!("0{at:05}") });
            }
        }
    }

    fn symbol(&mut self, id: usize, sort: &str) {
        let symbol = &self.index.symbols[id];
        let item = Item { label: symbol.name.clone(), kind: symbol_kind(symbol.kind), detail: symbol.shown.clone(), doc: self.index.told(id), sort: format!("{sort}{}", symbol.name) };
        self.push(item);
    }

    fn module_of(&self, symbol: &Symbol) -> &str {
        self.index.files.get(symbol.file).map_or("", |file| file.module.as_str())
    }

    /// A member or a name of another module is seen from here when it is public, or of this
    /// module.
    fn sees(&self, symbol: &Symbol) -> bool {
        symbol.public || self.module_of(symbol) == self.module
    }

    /// The members of a type of the language's own, as its page lists them (choice 2480): of a
    /// value, or the functions of the type itself.
    fn language(&mut self, owner: &str, of_type: bool) {
        let mut names: Vec<&str> = help::members().filter(|member| member.owner == owner && member.is_static == of_type && !member.is_constant).map(|member| member.name).collect();
        names.dedup();
        for name in names {
            let Some((signatures, told)) = crate::lsp::language_member(&format!("{owner}.{name}")) else { continue };
            self.push(Item { label: name.to_string(), kind: METHOD, detail: signatures, doc: told, sort: format!("1{name}") });
        }
    }

    /// The constants of a type of the language's own, `int.MaxValue`: those the checker takes from
    /// this type, for the pages have one row for all the number types (choice 4051).
    fn constants(&mut self, ty: &Ty) {
        let Some(owner) = language_type(ty) else { return };
        for name in crate::check::constants(ty) {
            if let Some((signatures, told)) = crate::lsp::language_member(&format!("{owner}.{name}")) {
                self.push(Item { label: name.to_string(), kind: CONSTANT, detail: signatures, doc: told, sort: format!("0{name}") });
            }
        }
    }

    /// What the language makes for a struct or an enum of the program (choice 2543), as the
    /// rows of every struct and every enum write it: of a value, or the functions of the type.
    fn made(&mut self, owner: usize, of_type: bool) {
        let symbol = &self.index.symbols[owner];
        let every = if symbol.kind == SymbolKind::Enum { "enum" } else { "struct" };
        for &name in &symbol.made {
            if help::member(every, name).first().is_some_and(|row| row.is_static == of_type) {
                if let Some((signatures, told)) = crate::lsp::language_member(&format!("{every}.{name}")) {
                    self.push(Item { label: name.to_string(), kind: METHOD, detail: signatures, doc: told, sort: format!("1{name}") });
                }
            }
        }
    }

    /// The methods of the interfaces of the program a type parameter is asked for, with those of
    /// the interfaces they are over.
    fn asked_for(&mut self, bounds: &crate::types::Bounds) {
        let index = self.index;
        let mut interfaces: Vec<usize> = Vec::new();
        for asked in bounds.own().iter().filter_map(|full| index.globals.get(full)) {
            for id in std::iter::once(asked).chain(index.own_interfaces.get(asked).into_iter().flatten()) {
                if !interfaces.contains(id) {
                    interfaces.push(*id);
                }
            }
        }
        for (id, symbol) in index.symbols.iter().enumerate() {
            if symbol.kind == SymbolKind::Method && symbol.container.is_some_and(|owner| interfaces.contains(&owner)) {
                self.symbol(id, "0");
            }
        }
    }

    /// What is written after a dot behind a value of this type.
    fn of_value(&mut self, ty: &Ty) {
        let whole = ty;
        let ty = peeled(ty);
        let index = self.index;
        if let Some(owner) = index.owner_symbol(ty) {
            for (id, symbol) in index.symbols.iter().enumerate().filter(|(_, symbol)| symbol.container == Some(owner)) {
                let fits = match symbol.kind {
                    SymbolKind::Field => true,
                    SymbolKind::Method => !symbol.is_static,
                    _ => false,
                };
                if fits && self.sees(symbol) {
                    self.symbol(id, "0");
                }
            }
            // The methods an interface of the program writes with a body, which the type has as its
            // own (choice 3847); those it writes itself are here already.
            for &interface in index.own_interfaces.get(&owner).into_iter().flatten() {
                for (id, _) in index.symbols.iter().enumerate().filter(|(_, symbol)| symbol.kind == SymbolKind::Method && symbol.container == Some(interface) && !symbol.is_static) {
                    self.symbol(id, "0");
                }
            }
            self.made(owner, false);
            // A box of an `ICopyable` type is cloned into a box of its own.
            let symbol = &index.symbols[owner];
            if matches!(ty, Ty::Ptr(_)) && !symbol.made.contains(&"clone") && symbol.interfaces.iter().any(|(name, _)| name == "ICopyable") {
                let every = if symbol.kind == SymbolKind::Enum { "enum" } else { "struct" };
                if let Some((signatures, told)) = crate::lsp::language_member(&format!("{every}.clone")) {
                    self.push(Item { label: "clone".to_string(), kind: METHOD, detail: signatures, doc: told, sort: "1clone".to_string() });
                }
            }
        }
        // The items of a tuple: by their names when they have them, else by their places
        // (choice 2756).
        if let Ty::Tuple(items, labels) = ty {
            for (place, item) in items.iter().enumerate() {
                let label = labels.get(place).cloned().unwrap_or_else(|| place.to_string());
                let detail = format!("{item} {label}");
                self.push(Item { label, kind: FIELD, detail, doc: String::new(), sort: format!("0{place:03}") });
            }
        }
        // A value of a type parameter has by name what its `where` asks for (choices 2820, 2842,
        // 3190), and so has a box of one, `T*`, through which they are called (choice 3230).
        let mut behind = ty;
        while let Ty::Ptr(inner) = behind {
            behind = inner;
        }
        if let Ty::Param(_, bounds) = behind {
            let asked = [("clone", bounds.has("IClonable") || bounds.has("ICopyable")), ("equals", bounds.has("IEquatable")), ("compare", bounds.has("IComparable")), ("encode", bounds.has("IEncodable"))];
            for (name, _) in asked.into_iter().filter(|(_, asked)| *asked) {
                if let Some((signatures, told)) = crate::lsp::language_member(&format!("type parameter.{name}")) {
                    self.push(Item { label: name.to_string(), kind: METHOD, detail: signatures, doc: told, sort: format!("1{name}") });
                }
            }
            // And the methods of the interfaces of the program it is asked for, with those of
            // the interfaces they are over (choice 2909).
            self.asked_for(bounds);
        } else if let Some(full) = ty.interface().or(match ty {
            Ty::Interface(full) => Some(full.as_str()),
            _ => None,
        }) {
            // A value of an interface has the methods the interface declares, with those of
            // the interfaces it is over (choice 2920).
            let mut interfaces: Vec<usize> = Vec::new();
            if let Some(asked) = index.globals.get(full) {
                interfaces.push(*asked);
                interfaces.extend(index.own_interfaces.get(asked).into_iter().flatten().filter(|id| *id != asked));
            }
            for (id, symbol) in index.symbols.iter().enumerate() {
                if symbol.kind == SymbolKind::Method && symbol.container.is_some_and(|owner| interfaces.contains(&owner)) {
                    self.symbol(id, "0");
                }
            }
        } else if let Some(owner) = language_type(ty) {
            self.language(&owner, false);
        }
        // `makeUnique` of a `shared T`, beside the members of what it points to; `take` of a
        // `T?`, and `replace` of every place (choice 2537).
        if matches!(ty, Ty::Shared(..)) {
            self.language("shared", false);
        }
        if matches!(whole.strip_borrow(), Ty::Nullable(_)) {
            self.language("T?", false);
        }
        self.language("T", false);
    }

    /// The variants of an enum or a union, in the order it declares them, with `front` before
    /// the name of each.
    fn variants(&mut self, ty: &Ty, front: &str) {
        let index = self.index;
        let Some(owner) = index.owner_symbol(ty).filter(|_| matches!(ty, Ty::Enum(_))) else { return };
        for (at, (id, symbol)) in index.symbols.iter().enumerate().filter(|(_, symbol)| symbol.container == Some(owner) && symbol.kind == SymbolKind::Variant).enumerate() {
            self.push(Item { label: format!("{front}{}", symbol.name), kind: VARIANT, detail: symbol.shown.clone(), doc: index.told(id), sort: format!("0{at:05}") });
        }
    }

    /// The values of the enum or the union a place asks for that have a name: `Color.Red`.
    fn named_values(&mut self, asked: &Asked) {
        let index = self.index;
        if let Some(owner) = index.owner_symbol(&asked.ty).filter(|_| matches!(asked.ty, Ty::Enum(_))) {
            let first = self.items.len();
            self.variants(&asked.ty, &format!("{}.", index.symbols[owner].name));
            // After the variables of its type.
            for item in &mut self.items[first..] {
                item.sort = format!("00{:05}", 60_000 + item.sort.parse::<usize>().unwrap_or(0));
            }
        }
    }

    /// What a pattern matched against a value of this type may be: a variant, `null`, `true`, a
    /// const; and `not`, right after `is`. `alone`: outside every parentheses of the pattern,
    /// with whether `is` is in front of it and the names the file sees; inside, a name that is
    /// written takes the value, and only what is no such name is offered beside it.
    fn patterns(&mut self, ty: &Ty, alone: Option<(bool, &[usize])>) {
        let index = self.index;
        let ty = ty.strip_borrow();
        let (inner, nullable) = match ty {
            Ty::Nullable(inner) => (&**inner, true),
            _ => (ty, false),
        };
        let behind = peeled(inner);
        self.variants(behind, "");
        let mut words: Vec<&str> = match behind {
            Ty::Result(..) => vec!["Ok", "Error"],
            Ty::Bool => vec!["true", "false"],
            _ => Vec::new(),
        };
        words.extend(nullable.then_some("null"));
        if let Some((after_is, _)) = alone {
            words.push("var");
            words.extend(after_is.then_some("not"));
        }
        for (at, name) in words.into_iter().enumerate() {
            self.push(Item { sort: format!("1{at:05}"), ..word_offered(name) });
        }
        let Some((_, visible)) = alone else { return };
        if matches!(behind, Ty::Int(_) | Ty::Char | Ty::Str) {
            for id in visible.iter().copied().chain(index.hole_globals.iter().copied()).filter(|id| index.symbols[*id].kind == SymbolKind::Const) {
                self.symbol(id, "2");
            }
        }
    }

    /// What is written after a dot behind the name of a type.
    fn of_type(&mut self, id: usize) {
        let index = self.index;
        let symbol = &index.symbols[id];
        if symbol.kind == SymbolKind::Alias {
            if let Some(ty) = &symbol.ty {
                match index.owner_symbol(ty) {
                    Some(owner) if owner != id => self.of_type(owner),
                    _ => {
                        if let Some(owner) = language_type(ty) {
                            self.constants(ty);
                            self.language(&owner, true);
                        }
                    }
                }
            }
            return;
        }
        for (member, symbol) in index.symbols.iter().enumerate().filter(|(_, member)| member.container == Some(id)) {
            let fits = match symbol.kind {
                SymbolKind::Variant => true,
                SymbolKind::Method => symbol.is_static,
                _ => false,
            };
            if fits && self.sees(symbol) {
                self.symbol(member, "0");
            }
        }
        // A type of the language's own module has its functions on its page too.
        self.constants(&Ty::Struct(symbol.full.clone()));
        self.language(&symbol.name, true);
        self.made(id, true);
    }

    /// What is written after a dot behind a type parameter: the functions of the type that its
    /// `where` asks for, `decode` of an `IDecodable` one (choice 3212).
    fn of_param(&mut self, id: usize) {
        for &name in &self.index.symbols[id].made {
            if let Some((signatures, told)) = crate::lsp::language_member(&format!("type parameter.{name}")) {
                self.push(Item { label: name.to_string(), kind: METHOD, detail: signatures, doc: told, sort: format!("1{name}") });
            }
        }
    }

    /// What is written after the name of a module. After `std.`, also the types of the modules
    /// inside `std`, `std.Json` (choice 2965): such a module is no name a program writes.
    fn of_module(&mut self, module: &str) {
        let of_std = module == crate::source::STD_MODULE;
        let mut found: Vec<usize> = self.index.globals.values().copied().filter(|id| {
            let symbol = &self.index.symbols[*id];
            let inside = of_std && symbol.public && crate::source::std_module_of_type(&symbol.name) == Some(self.module_of(symbol));
            symbol.container.is_none() && !symbol.full.contains('#') && (self.module_of(symbol) == module || inside) && self.sees(symbol)
        }).collect();
        found.sort_unstable();
        for id in found {
            self.symbol(id, "0");
        }
        if of_std {
            // Also those of the files the program does not read yet, as where a name stands alone.
            for name in crate::source::std_types().chain(crate::source::std_module_types()) {
                self.push(Item { label: name.to_string(), kind: CLASS, detail: format!("type {name}"), doc: String::new(), sort: format!("3{name}") });
            }
        }
        let inner = format!("{module}.");
        let mut modules: Vec<&str> = self.index.files.iter().filter(|file| crate::source::std_module(&file.module).is_none()).filter_map(|file| file.module.strip_prefix(inner.as_str())).map(|rest| rest.split('.').next().unwrap_or(rest)).collect();
        modules.sort_unstable();
        modules.dedup();
        for name in modules {
            self.push(Item { label: name.to_string(), kind: MODULE, detail: format!("module {inner}{name}"), doc: String::new(), sort: format!("1{name}") });
        }
    }
}

/// The type of the language's own written at the end of `text` with what it holds, `List` of
/// `List<List<int>>`, as its page names it.
fn generic_owner(text: &str) -> Option<&str> {
    let before = &text[..types_start(text)?];
    let start = before.char_indices().rev().take_while(|(_, c)| is_word(*c)).last().map(|(start, _)| start)?;
    let name = &before[start..];
    match name {
        "List" | "HashMap" | "HashSet" | "Channel" | "Atomic" | "Task" => Some(name),
        _ => None,
    }
}

/// Where the `<` is that opens the types `text` ends with, `Stack<List<int>>`: where the name
/// they are written after ends.
pub(crate) fn types_start(text: &str) -> Option<usize> {
    let mut depth = 0;
    for (at, c) in text.char_indices().rev() {
        match c {
            '>' => depth += 1,
            '<' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return Some(at);
        }
    }
    None
}

/// The name of the call whose arguments end where `text` ends, its `)` left out: `whenAll` of
/// `Task.whenAll(tasks`.
fn called(text: &str) -> Option<&str> {
    let mut depth = 1;
    for (at, c) in text.char_indices().rev() {
        match c {
            ')' => depth += 1,
            '(' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            let before = &text[..at];
            let name_start = before.char_indices().rev().take_while(|(_, c)| is_word(*c)).last().map_or(at, |(start, _)| start);
            return Some(&before[name_start..]);
        }
    }
    None
}

/// The type behind `read`, `ref` and `?`: what a member is looked for in.
fn peeled(ty: &Ty) -> &Ty {
    match ty {
        Ty::Nullable(inner) | Ty::Read(inner) | Ty::Ref(inner) => peeled(inner),
        _ => ty,
    }
}

/// What is offered at the cursor at `at` in the file `path` of the program at `root` (`every`:
/// a program of a folder, read with all its modules): where the word there starts, and the
/// items. `texts`: what the editor holds, `path` among them; `read`: the name the check gives the
/// file; `cache`: the folders of the cache of packages. `None` where nothing is offered.
pub fn offered(root: &Path, every: bool, texts: HashMap<PathBuf, String>, path: &Path, read: &Path, at: usize, cache: &[PathBuf]) -> Option<(usize, Vec<Item>)> {
    let text = texts.get(path)?;
    let at = at.min(text.len());
    let (start, end) = word_around(text, at);
    let context = context(text, start, at)?;
    let Holed { index, file, text: checked, visible, mut modules, sources } = holed(root, every, texts, path, read, (start, end, HOLE), cache)?;
    if context == Context::Module {
        // A module inside `std` is among those a file reaches, and no `use` line names it (2965).
        modules.extend(sources.files[file].map.packages.iter().map(|(written, _)| written.clone()).filter(|written| crate::source::std_module(written).is_none()));
        if sources.files[file].map.prefix.is_empty() {
            let folder = if root.is_dir() { root.to_path_buf() } else { root.parent().map(Path::to_path_buf).unwrap_or_default() };
            folders(&folder, "", 0, &mut modules);
        }
        modules.sort_unstable();
        modules.dedup();
    }
    Some((start, items(&index, file, &context, &visible, &modules, &checked, &sources)))
}

/// What is offered when a `{` or a space was typed at `at` (choice 4404): the fields of the struct
/// whose value is being written, right after its `{` or after a `,` between its fields. `None`
/// anywhere else, told without a check from the words around the place.
pub fn offered_as_typed(root: &Path, every: bool, texts: HashMap<PathBuf, String>, path: &Path, read: &Path, at: usize, cache: &[PathBuf]) -> Option<(usize, Vec<Item>)> {
    let text = texts.get(path)?;
    let at = at.min(text.len());
    if !text[..at].trim_end().ends_with(['{', ',']) || in_words(text, at) {
        return None;
    }
    braces_of_value(text, at)?;
    offered(root, every, texts, path, read, at, cache).filter(|(_, items)| items.iter().all(|item| item.kind == FIELD))
}

/// The braces of a value of a struct, `Point { x = 1, y = 2 }`.
struct Braces {
    /// The name of the struct; none after `p with`.
    name: Option<Span>,
    /// The fields written between them.
    written: Vec<String>,
}

/// The tokens of the code the byte `at` of `text` is in: those of the file, or those of the code
/// of a `{...}` of a text when it is in one.
pub(crate) fn tokens_about(text: &str, at: usize) -> Vec<lexer::Token> {
    let (mut tokens, _) = lexer::lex_all(text, Span::new(0, text.len()), None);
    let code = |tokens: &[lexer::Token]| {
        let token = tokens[..tokens.partition_point(|token| token.span.start < at)].last()?;
        let Tok::Interp(parts) = &token.tok else { return None };
        parts.iter().find_map(|part| match part {
            Part::Code(span, _) if span.start <= at && at <= span.end => Some(*span),
            _ => None,
        })
    };
    while let Some(inside) = code(&tokens) {
        tokens = lexer::lex_all(text, inside, None).0;
    }
    tokens
}

/// Whether the name at `named` of `tokens` is the one a declaration gives its body: `struct Point
/// {`, `test Point {`, whose braces hold no value.
pub(crate) fn names_a_body(text: &str, tokens: &[lexer::Token], named: usize) -> bool {
    let line_start = text[..tokens[named].span.start].rfind('\n').map_or(0, |end| end + 1);
    let line = tokens.partition_point(|token| token.span.start < line_start);
    (line..named).any(|at| match &tokens[at].tok {
        Tok::Struct | Tok::Enum => true,
        Tok::Ident(word) => ["union", "interface", "test"].contains(&word.as_str()) && matches!(tokens[at + 1].tok, Tok::Ident(_)),
        _ => false,
    })
}

/// The braces of a value of a struct the word at `at` is in, where the name of a field is written:
/// after the `{` or after a `,`. Told from the words alone, so also where the check does not
/// come: in a function whose head is wrong, in the block of a condition that is.
fn braces_of_value(text: &str, at: usize) -> Option<Braces> {
    let tokens = tokens_about(text, at);
    let next = tokens.partition_point(|token| token.span.start < at);
    if !tokens[..next].iter().rev().find(|token| token.tok != Tok::Newline).is_some_and(|token| matches!(token.tok, Tok::LBrace | Tok::Comma)) {
        return None;
    }
    let mut written = Vec::new();
    // The name of a field may be a word of the language: `read = true`.
    let mut field = |at: usize| {
        if let (Tok::Assign, Some(before)) = (&tokens[at].tok, at.checked_sub(1)) {
            written.push(text[tokens[before].span.start..tokens[before].span.end].to_string());
        }
    };
    let mut depth = 0;
    let mut types = 0;
    let mut open = None;
    for (place, token) in tokens[..next].iter().enumerate().rev() {
        match token.tok {
            // `named = HashMap<string, |`: a `,` between the types of a type.
            Tok::Gt if depth == 0 => types += 1,
            Tok::Lt if depth == 0 && types > 0 => types -= 1,
            Tok::Lt if depth == 0 && matches!(place.checked_sub(1).map(|before| &tokens[before].tok), Some(Tok::Ident(name)) if name.starts_with(char::is_uppercase)) => return None,
            Tok::RBrace | Tok::RParen | Tok::RBracket => depth += 1,
            Tok::LBrace | Tok::LParen | Tok::LBracket if depth > 0 => depth -= 1,
            Tok::LBrace => {
                open = Some(place);
                break;
            }
            Tok::LParen | Tok::LBracket => return None,
            _ if depth == 0 => field(place),
            _ => {}
        }
    }
    for (place, token) in tokens.iter().enumerate().skip(next) {
        match token.tok {
            Tok::LBrace | Tok::LParen | Tok::LBracket => depth += 1,
            Tok::RBrace | Tok::RParen | Tok::RBracket if depth > 0 => depth -= 1,
            Tok::RBrace | Tok::RParen | Tok::RBracket => break,
            _ if depth == 0 => field(place),
            _ => {}
        }
    }
    // The name in front of the `{`, or of the types written after it, `Pair<int, string> {`.
    let mut named = open?.checked_sub(1)?;
    if tokens[named].tok == Tok::Gt {
        let mut depth = 0;
        while depth > 0 || tokens[named].tok == Tok::Gt {
            match tokens[named].tok {
                Tok::Gt => depth += 1,
                Tok::Lt => depth -= 1,
                _ => {}
            }
            named = named.checked_sub(1)?;
        }
    }
    let Tok::Ident(name) = &tokens[named].tok else { return None };
    if name == "with" {
        return Some(Braces { name: None, written });
    }
    // A type may be named with a small letter, `skip`, as the value of a condition is, `if ready {`:
    // it is one where a value is written, which no block follows.
    let in_value = || matches!(named.checked_sub(1).map(|before| &tokens[before].tok), Some(Tok::Assign | Tok::FatArrow | Tok::LParen | Tok::LBracket | Tok::Comma | Tok::New | Tok::Return));
    // The body of a type, `struct Point {`, and of an example, `test Point {`, are no value.
    ((name.starts_with(char::is_uppercase) || in_value()) && !names_a_body(text, &tokens, named)).then(|| Braces { name: Some(tokens[named].span), written })
}

/// The fields not written yet of the value the hole is in the braces of, by the name of its struct:
/// where the check did not come to it, and noted neither fields nor a name read there. After
/// `with` the type is not known then, and there are none.
fn fields_by_name(index: &Index, visible: &[usize], text: &str) -> Option<Vec<usize>> {
    if index.hole_scope.is_some() {
        return None;
    }
    let braces = braces_of_value(text, text.find(HOLE)?)?;
    let Some(name) = braces.name else { return Some(Vec::new()) };
    if text[..name.start].ends_with('.') {
        return None;
    }
    // A variable may have the name of the type too: `int skip = 3`.
    let owner = visible.iter().filter(|id| index.symbols[**id].name == text[name.start..name.end]).find_map(|id| match (&index.symbols[*id].kind, &index.symbols[*id].ty) {
        (SymbolKind::Struct, _) => Some(*id),
        (SymbolKind::Alias, Some(ty)) => index.owner_symbol(ty),
        _ => None,
    })?;
    let left = |symbol: &Symbol| symbol.kind == SymbolKind::Field && symbol.container == Some(owner) && !braces.written.contains(&symbol.name);
    Some(index.symbols.iter().enumerate().filter(|(_, symbol)| left(symbol)).map(|(id, _)| id).collect())
}

/// The default of a field as it is written after its name, from the `=`: `= 80`; nothing without
/// one. Of one that takes more than a line, its first.
fn default_written(symbol: &Symbol, sources: &crate::source::Sources) -> String {
    let start = sources.files[symbol.file].start;
    let whole = Span::new(start + symbol.name_span.end, start + symbol.range.end.max(symbol.name_span.end));
    let (tokens, _) = lexer::lex_all(&sources.text, whole, None);
    let Some(from) = tokens.iter().find(|token| token.tok == Tok::Assign) else { return String::new() };
    let written = &sources.text[from.span.start..whole.end];
    match written.split_once('\n') {
        Some((first, _)) => format!("{} ...", first.trim_end()),
        None => written.to_string(),
    }
}

/// What the check of the text with `HOLE` in place of a word found.
pub(crate) struct Holed {
    pub(crate) index: Index,
    /// The file the cursor is in, as the check counts the files.
    pub(crate) file: usize,
    /// That file as it was checked.
    pub(crate) text: String,
    /// The symbols the file sees by a name alone.
    pub(crate) visible: Vec<usize>,
    /// The modules of the program.
    pub(crate) modules: Vec<String>,
    pub(crate) sources: crate::source::Sources,
}

/// Checks the program with `put` in place of the word from `start` to `end` of the file `path`,
/// `HOLE` or nothing, and what is open on its line closed (choice 2527). `None` when the program
/// cannot be read.
pub(crate) fn holed(root: &Path, every: bool, mut texts: HashMap<PathBuf, String>, path: &Path, read: &Path, (start, end, put): (usize, usize, &str), cache: &[PathBuf]) -> Option<Holed> {
    let text = texts.get(path)?.clone();
    let line_end = text[end..].find('\n').map_or(text.len(), |at| end + at);
    let (closed, left_out) = closers(&text, start, end, line_end);
    texts.insert(path.to_path_buf(), format!("{}{put}{}{closed}{}", &text[..start], &text[end..line_end], &text[line_end + left_out..]));
    let sources = std::panic::catch_unwind(|| match crate::source::is_std_source_folder(root) {
        true => crate::source::load_std_over(root, &texts),
        false => crate::load_over(root, every, &texts),
    })
    .ok()?
    .ok()?;
    let file = sources.files.iter().position(|each| Path::new(&each.path) == read)?;
    let hole = sources.files[file].start + start;
    let seen = |prog: &crate::ast::Program, decls: &crate::check::Decls| {
        let index = Index::build(prog, decls, &sources, cache);
        // The names the file sees alone, as the checker finds them from there.
        let mut visible: Vec<usize> = index
            .globals
            .iter()
            .filter(|(full, id)| {
                let symbol = &index.symbols[**id];
                symbol.container.is_none() && !full.contains('#') && decls.sees(&symbol.name, hole).as_deref() == Some(full.as_str())
            })
            .map(|(_, id)| *id)
            .collect();
        visible.sort_unstable();
        let mut modules: Vec<String> = decls.modules().map(str::to_string).collect();
        modules.sort_unstable();
        (index, visible, modules)
    };
    let found = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| crate::examine_names(&sources, seen))).ok()?;
    let (index, visible, modules) = found.seen?;
    let text = sources.text[sources.files[file].start..sources.files[file].end].to_string();
    Some(Holed { index, file, text, visible, modules, sources })
}

/// The modules of the folders in `folder`, each a folder with a `.sg` file in it, by the name
/// `use` gives them, as deep as a few folders.
fn folders(folder: &Path, prefix: &str, depth: usize, found: &mut Vec<String>) {
    if depth > 4 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|name| name.to_str()).filter(|name| !name.starts_with('.') && name.chars().all(is_word)) else { continue };
        if !path.is_dir() {
            continue;
        }
        let module = format!("{prefix}{name}");
        let has_code = std::fs::read_dir(&path).is_ok_and(|inside| inside.flatten().any(|each| each.path().extension().is_some_and(|ext| ext == "sg")));
        if has_code {
            found.push(module.clone());
        }
        folders(&path, &format!("{module}."), depth + 1, found);
    }
}

/// What is open in a line of code at its end, the outer first.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Open {
    Paren,
    Bracket,
    Block,
    Text,
    Interpolated,
    /// The `{...}` of an interpolated text.
    Code,
    Char,
    /// The value after the `?` of `?:`, before its `:`.
    Cond,
    /// A raw text, `"""..."""`, and one with values, `$"""..."""`.
    /// The `<` of the types a type of the language holds, `List<`.
    Angle,
    /// With how many quotes open and close it.
    Raw(usize),
    RawInterpolated(usize),
}

/// What is open at the end of `line`, and whether a comment was reached on it, where the reading
/// stops.
fn line_state(line: &str) -> (Vec<Open>, bool) {
    line_state_in(line, Vec::new())
}

/// The same, for a line that starts inside what `open` holds: a raw text over several lines.
fn line_state_in(line: &str, mut open: Vec<Open>) -> (Vec<Open>, bool) {
    let mut chars = line.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        let next = chars.peek().map(|(_, c)| *c);
        // A run of three quotes or more opens a raw text, and the same run closes it.
        let quotes = line[at..].chars().take_while(|each| *each == '"').count();
        match (open.last().copied(), c) {
            // A raw text has no escapes; `{{` in one with values is a brace.
            (Some(Open::Raw(run) | Open::RawInterpolated(run)), '"') if quotes >= run => {
                open.pop();
                for _ in 1..quotes {
                    chars.next();
                }
            }
            (Some(Open::Raw(_) | Open::RawInterpolated(_)), '"') => {
                for _ in 1..quotes {
                    chars.next();
                }
            }
            (Some(Open::RawInterpolated(_)), '{') if next == Some('{') => {
                chars.next();
            }
            (Some(Open::RawInterpolated(_)), '{') => open.push(Open::Code),
            (Some(Open::Raw(_) | Open::RawInterpolated(_)), _) => {}
            (Some(Open::Text | Open::Interpolated | Open::Char), '\\') => {
                chars.next();
            }
            (Some(Open::Text | Open::Interpolated), '"') | (Some(Open::Char), '\'') => {
                open.pop();
            }
            (Some(Open::Interpolated), '{') if next == Some('{') => {
                chars.next();
            }
            (Some(Open::Interpolated), '{') => open.push(Open::Code),
            (Some(Open::Text | Open::Interpolated | Open::Char), _) => {}
            (_, '/') if next == Some('/') => return (open, true),
            (_, '$') if line[at + 1..].starts_with("\"\"\"") => {
                let run = line[at + 1..].chars().take_while(|each| *each == '"').count();
                for _ in 0..run {
                    chars.next();
                }
                open.push(Open::RawInterpolated(run));
            }
            (_, '"') if quotes >= 3 => {
                for _ in 1..quotes {
                    chars.next();
                }
                open.push(Open::Raw(quotes));
            }
            (_, '$') if next == Some('"') => {
                chars.next();
                open.push(Open::Interpolated);
            }
            (_, '"') => open.push(Open::Text),
            (_, '\'') => open.push(Open::Char),
            // `List<Tree>`: a `<` right after the name of a type.
            (_, '<') if line[..at].rsplit(|each: char| !is_word(each)).next().is_some_and(|word| word.starts_with(char::is_uppercase)) => open.push(Open::Angle),
            (Some(Open::Angle), '>') => {
                open.pop();
            }
            (_, '(') => open.push(Open::Paren),
            (_, '[') => open.push(Open::Bracket),
            // A `{` the line goes on after holds a value, or a block of one line; one that ends
            // the line opens a block of the lines below, but not inside a text, `$"{Point {`.
            (_, '{') if line[at + 1..].trim().is_empty() && !open.iter().any(|each| matches!(each, Open::Interpolated | Open::RawInterpolated(_))) => open.push(Open::Block),
            (_, '{') => open.push(Open::Code),
            // `a ? b : c`: a `?` with a space on each side; `string?` and `?.` are not.
            (_, '?') if line[..at].ends_with(' ') && next.is_some_and(char::is_whitespace) => open.push(Open::Cond),
            (Some(Open::Cond), ':') => {
                open.pop();
            }
            (Some(Open::Cond), ')' | ']' | '}' | ',') => {
                while open.last() == Some(&Open::Cond) {
                    open.pop();
                }
                match (open.last(), c) {
                    (Some(Open::Paren), ')') | (Some(Open::Bracket), ']') | (Some(Open::Block | Open::Code), '}') => {
                        open.pop();
                    }
                    _ => {}
                }
            }
            (Some(Open::Paren), ')') | (Some(Open::Bracket), ']') | (Some(Open::Block | Open::Code), '}') => {
                open.pop();
            }
            _ => {}
        }
    }
    (open, false)
}

/// The quotes that close a raw text, as many as opened it.
const QUOTES: &str = "\"\"\"\"\"\"\"\"\"\"\"\"\"\"\"\"";

/// The raw text that the lines of `above` leave open, if one does.
fn raw_above(above: &str) -> Option<Open> {
    let mut raw = None;
    for line in above.lines() {
        let (open, _) = line_state_in(line, raw.into_iter().collect());
        raw = open.last().copied().filter(|last| matches!(last, Open::Raw(_) | Open::RawInterpolated(_)));
    }
    raw
}

/// What is still open where the line of the cursor ends, the way an editor that closes what is
/// opened would have closed it: a text, a `{...}` of a text, a `(` or a `[` of the line; so that
/// a line being written reads, and what is seen at the cursor is found (choice 2527). A `{` of
/// code is a block, which goes on in the lines after. A `(` or a `[` is left open when the next
/// line is written further in: the line goes on there. Gives also how much of what follows the
/// line is left out of what is read, the lines below that went on from what the line no longer
/// writes.
fn closers(text: &str, start: usize, end: usize, line_end: usize) -> (String, usize) {
    let closed = closers_in(text, start, end, line_end);
    let line_start = text[..start].rfind('\n').map_or(0, |at| at + 1);
    if raw_above(&text[..line_start]).is_some() {
        return (closed, 0);
    }
    // What the line leaves open once closed so, read from the first line it goes on from.
    let (_, first) = open_above(text, line_start);
    let written = format!("{}{}{closed}", &text[first..start], &text[end..line_end]);
    let (tokens, wrong) = lexer::lex_all(&written, Span::new(0, written.len()), None);
    let indent = text[first..].lines().next().map_or(0, |line| line.len() - line.trim_start().len());
    let (Some((closing, below_end)), true) = (closing_below(text, line_end, indent), wrong.is_empty()) else { return (closed, 0) };
    let mut left: Vec<char> = Vec::new();
    for token in tokens {
        match token.tok {
            Tok::LParen => left.push(')'),
            Tok::LBracket => left.push(']'),
            Tok::LBrace => left.push('}'),
            Tok::RParen | Tok::RBracket | Tok::RBrace => {
                left.pop();
            }
            _ => {}
        }
    }
    // The lines below close what the line leaves open, the inner first; what they leave open
    // is a block still being written.
    if closing.len() <= left.len() && closing.iter().zip(left.iter().rev()).all(|(below, open)| below == open) {
        return (closed, 0);
    }
    // They close what the line does not open: they went on from a part of it that is not
    // written now, `print(` cut before `match kind {` with the arms below. The line is closed
    // alone, and they are left out.
    let alone = format!("{}{}", &text[..line_end], &text[below_end..]);
    (closers_in(&alone, start, end, line_end), below_end - line_end)
}

/// What closes the line of the cursor, with the lines below it as they are.
fn closers_in(text: &str, start: usize, end: usize, line_end: usize) -> String {
    let line_start = text[..start].rfind('\n').map_or(0, |at| at + 1);
    // A line that starts a block and has no `{` yet: the block is opened too, and closed when no
    // body follows, written further in.
    let indent = |line: &str| line.len() - line.trim_start().len();
    let next = text[line_end..].lines().skip(1).find(|line| !line.trim().is_empty());
    let body_below = next.is_some_and(|next| indent(next) > indent(&text[line_start..line_end]));
    let line = &text[line_start..line_end];
    let words = line.trim_start().trim_start_matches("} ");
    // `words: for word in list`: the label of a loop is passed over.
    let words = words.split_once(": ").filter(|(label, _)| !label.is_empty() && label.chars().all(is_word)).map_or(words, |(_, rest)| rest);
    // A `{` of a block, not one of a value (`List<int> { 1 }`) nor of a `{...}` of an
    // interpolated text; one that ends the line opens a block all the same.
    let tokens = lexer::lex_all(text, Span::new(line_start, line_end), None).0;
    let code_tokens: Vec<&lexer::Token> = tokens.iter().filter(|token| !matches!(token.tok, Tok::Newline | Tok::Eof)).collect();
    let brace = code_tokens.last().is_some_and(|token| token.tok == Tok::LBrace) || code_tokens.iter().enumerate().any(|(at, token)| token.tok == Tok::LBrace && !value_brace(&code_tokens, at));
    // An arm of a `match` or a `select` cut before its `=>`: the line it is in opens one.
    let opens = opener(text, line_start).map(str::trim).filter(|opener| opener.ends_with('{') && !tokens.iter().any(|token| token.tok == Tok::FatArrow));
    // `print((select {`, `f(match kind {`: the word may stand right behind a `(`.
    let has = |opener: &str, word: &str| opener.match_indices(word).any(|(at, _)| at == 0 || opener[..at].ends_with([' ', '(']));
    let select = opens.is_some_and(|opener| has(opener, "select {") || has(opener, "select ("));
    let arm = opens.filter(|opener| select || has(opener, "match ")).map(|_| {
        // An arm of a `select` is a call, `texts.receive()`: one whose name is being written
        // after a dot is called, and a name alone is what is received from.
        let rest = text[end..line_end].trim().is_empty();
        let call = match () {
            _ if select && rest && text[..start].ends_with('.') => "()",
            _ if select && rest && text[line_start..start].trim().is_empty() => ".receive()",
            _ => "",
        };
        // The body of the arm, below it when it is written further in.
        format!("{call} => {}", if body_below { "{" } else { "{}" })
    });
    // An item of a value written over several lines, `crc = this.crc,` in `return Entry {`: one
    // cut before its comma is given one, so that the item below it is the next.
    let value = opener(text, line_start).is_some_and(opens_value);
    let code = format!("{}{}", &text[line_start..start], &text[end..line_end]);
    let inner = [" match ", "(match ", " select (", "(select ("].iter().filter_map(|word| code.find(word).map(|at| at + 1)).min();
    let heads = ["if ", "else if ", "} else if ", "while ", "for ", "await for ", "match ", "lock ", "await lock ", "select (", "await select ("];
    // `0 => if `: an arm whose body is the head of a block, which opens it as a line of its own
    // does (choice 4542).
    let in_arms = opener(text, line_start).map(str::trim).is_some_and(|opener| opener.ends_with('{') && (has(opener, "match ") || has(opener, "select {") || has(opener, "select (")));
    let arm_head = in_arms && code.split_once(" => ").is_some_and(|(_, body)| heads.iter().any(|word| body.trim_start().starts_with(word)));
    // A line that ends with an operator goes on in the line below it, written further in.
    let goes_on = |code: &str| {
        let code = code.trim_end();
        ["&&", "||", "+", "-", "*", "/", "%", "^", "|", "&", "==", "!=", "<=", ">=", ",", "("].iter().any(|op| code.ends_with(op))
    };
    // The head of a block goes on below when the line below opens the block and what follows
    // it is not written further in than it (that would be a block inside the body).
    let head_line = heads.iter().any(|word| words.starts_with(word)) || head_of_function(words) || inner.is_some() || arm.is_some() || arm_head;
    let mut deeper = text[line_end..].lines().skip(1).filter(|below| !below.trim().is_empty());
    let (first_below, second_below) = (deeper.next(), deeper.next());
    let head_goes_on = first_below.is_some_and(|below| below.trim_end().ends_with('{')) && !second_below.zip(first_below).is_some_and(|(second, first)| indent(second) > indent(first));
    if body_below && goes_on(&code) && (!head_line || head_goes_on) {
        // What the lines below do not close is closed here, and the head of an `if` goes on
        // below after an `&&`: `if s[i + ` cut, then `s[i] == 0 {`.
        let (open, _) = line_state(&code);
        let pairs: Vec<&Open> = open.iter().filter(|each| matches!(each, Open::Paren | Open::Bracket)).collect();
        let closed = closed_below(text, line_end, indent(line));
        // Cut right after an operator, nothing after the name: the line below goes on with no
        // operator of its own.
        let cut = text[end..line_end].trim().is_empty();
        let joined = first_below.is_some_and(|below| goes_on_from(below.trim_start()));
        let and = if cut && !joined && ["if ", "else if ", "} else if ", "while "].iter().any(|word| words.starts_with(word)) { " &&" } else { "" };
        if open.iter().any(|each| !matches!(each, Open::Paren | Open::Bracket)) {
            return String::new();
        }
        if pairs.len() <= closed {
            return and.to_string();
        }
        let shut: String = pairs[closed..].iter().rev().map(|each| if **each == Open::Paren { ")" } else { "]" }).collect();
        return format!("{shut}{and}");
    }
    // The last line of the head of an `if` written over several: what opens the block is the
    // first line of the head, the lines above that end with an operator.
    let first = text[..line_start].lines().rev().filter(|above| !above.trim().is_empty()).take_while(|above| goes_on(above)).last();
    // Or the line a `(` of the head was opened on, `while at < n && (isDigit(b)` and then
    // `|| b == '.') {`: its last line, the body below written less far in than it.
    let first = first.or_else(|| {
        let (above, at) = open_above(text, line_start);
        (!above.is_empty() && next.is_none_or(|next| indent(next) < indent(line))).then(|| text[at..].lines().next().unwrap_or(""))
    });
    let continued = first.filter(|first| heads.iter().any(|word| first.trim_start().starts_with(word)) && indent(first) < indent(line));
    let body_below = match continued {
        Some(first) => next.is_some_and(|next| indent(next) > indent(first)),
        None => body_below,
    };
    let keyword = (heads.iter().any(|word| words.starts_with(word)) || inner.is_some() || continued.is_some() || arm_head) && !brace;
    // `int compare(read this, read Ver`: the head of a function, its body below; and that of a
    // type, `struct Stack<T> : IHol`.
    let of_type = {
        let words = words.trim_start_matches("public ").trim_start_matches("open ").trim_start_matches("flags ").trim_start_matches("packed ");
        ["struct ", "union ", "enum ", "interface "].iter().any(|word| words.starts_with(word))
    };
    let head = !keyword && body_below && !brace && (head_of_function(words) || of_type);
    let read = match () {
        // `print(match read answer {` with its arms below: the lines after close what is open
        // before the `match`.
        _ if keyword && body_below && inner.is_some() && !words.starts_with("match ") => code[inner.unwrap_or(0)..].to_string(),
        // `}, try parse(t)))`: what is open after the block the `}` closes was opened on the
        // line that opened that block, the first above written as far in.
        _ if words.len() < line.trim_start().len() || line.trim_start() == "}" || line.trim_start().starts_with("},") || line.trim_start().starts_with("})") => {
            let above = text[..line_start].lines().rev().find(|above| !above.trim().is_empty() && indent(above) <= indent(line));
            match above.filter(|above| indent(above) == indent(line)) {
                Some(above) => format!("{} {}", above.trim(), code.trim_start()),
                None => code.clone(),
            }
        }
        _ => code.clone(),
    };
    // A line inside a raw text that goes on below: what it opens is closed, the text is not.
    let raw = raw_above(&text[..line_start]);
    let (mut open, _) = line_state_in(&read, raw.into_iter().collect());
    if raw.is_some() && open.first() == raw.as_ref() {
        open.remove(0);
    }
    // A raw text this line opens and a line below closes, `print($"""` over several lines: the
    // line that closes it closes what is open around it too.
    if raw.is_none() && open.last().is_some_and(|last| matches!(last, Open::Raw(_) | Open::RawInterpolated(_))) {
        let mut carried = open.last().copied();
        for below in text[line_end..].lines().skip(1) {
            let (state, _) = line_state_in(below, carried.into_iter().collect());
            carried = state.first().copied().filter(|first| Some(first) == carried.as_ref());
            if carried.is_none() {
                return String::new();
            }
        }
    }
    // A `{` of a value that ends the line, with nothing written further in below it, is closed
    // on the line: `List<Version> { ` being written.
    let read_tokens = lexer::lex_all(&read, Span::new(0, read.len()), None).0;
    let read_tokens: Vec<&lexer::Token> = read_tokens.iter().filter(|token| !matches!(token.tok, Tok::Newline | Tok::Eof)).collect();
    let block_line = ["if ", "else", "} else", "while ", "for ", "match ", "lock ", "await lock ", "select ", "await select ", "unsafe "].iter().any(|word| words.starts_with(word));
    if open.last() == Some(&Open::Block) && !body_below && !block_line && read_tokens.last().is_some_and(|token| token.tok == Tok::LBrace) && value_brace(&read_tokens, read_tokens.len() - 1) {
        *open.last_mut().expect("just seen") = Open::Code;
    }
    // `lock a as x, b` waits for the name of the last one.
    let lock = keyword && ["lock ", "await lock "].iter().any(|word| words.starts_with(word)) && !words.rsplit(',').next().unwrap_or(words).contains(" as ");
    let after_block = open.iter().rposition(|each| *each == Open::Block).map_or(0, |at| at + 1);
    let open = &open[after_block..];
    let comma = value && !body_below && next.is_some_and(|next| indent(next) == indent(line) && !next.trim_start().starts_with('}')) && (!open.is_empty() || !code.trim_end().ends_with([',', '{']));
    let in_text = open.iter().any(|each| matches!(each, Open::Text | Open::Interpolated | Open::Char | Open::Raw(_) | Open::RawInterpolated(_)));
    // A word alone in the body of a type with a body below it: the type a method gives, its
    // name still to come.
    let in_type = opener(text, line_start).map(str::trim_start).is_some_and(|opener| {
        let opener = opener.trim_start_matches("public ").trim_start_matches("open ").trim_start_matches("flags ").trim_start_matches("packed ");
        ["struct ", "union ", "enum "].iter().any(|word| opener.starts_with(word))
    });
    if in_type && body_below && code.trim().is_empty() {
        return " sgCompletionName_7f3a() {".to_string();
    }
    // A `(` or a `[` is left open where the lines written further in below close it: the line
    // goes on there. Those they do not close are closed here (a value that goes on after an
    // operator, `f(a) ^` and the next line).
    let mut open = open.to_vec();
    // Those of the line its lines below close, the outer first.
    let mut kept: Vec<char> = Vec::new();
    if !in_text && !keyword && !head && arm.is_none() && body_below {
        let closed = closed_below(text, line_end, indent(line));
        let pairs = open.iter().filter(|each| matches!(each, Open::Paren | Open::Bracket)).count();
        if closed >= pairs {
            return String::new();
        }
        // The outer ones, closed below, stay open.
        let mut left = closed;
        open.retain(|each| match each {
            Open::Paren | Open::Bracket if left > 0 => {
                left -= 1;
                kept.push(if *each == Open::Paren { ')' } else { ']' });
                false
            }
            _ => true,
        });
    }
    let open = &open[..];
    // A line that goes on from the lines above it, an argument of a call written over several
    // lines: what those lines opened and the lines below do not close is closed here too,
    // `Statement(` and then `$"...".toString(` being written.
    let (mut above, first) = if raw.is_some() { (Vec::new(), line_start) } else { open_above(text, line_start) };
    let below = closing_below(text, line_end, indent(text[first..].lines().next().unwrap_or(""))).map_or(Vec::new(), |(closing, _)| closing);
    if !above.is_empty() {
        // The line closes some of them itself, with the signs that close nothing of its own.
        let mut depth = 0usize;
        for token in lexer::lex_all(text, Span::new(line_start, line_end), None).0 {
            match token.tok {
                Tok::LParen | Tok::LBracket | Tok::LBrace => depth += 1,
                Tok::RParen | Tok::RBracket | Tok::RBrace if depth > 0 => depth -= 1,
                Tok::RParen | Tok::RBracket | Tok::RBrace => {
                    above.pop();
                }
                _ => {}
            }
        }
        // Then the lines below close what the line leaves to them, and what is above after it.
        let of_above = above.len();
        above.extend(kept);
        for sign in below {
            if above.last() != Some(&sign) {
                break;
            }
            above.pop();
        }
        above.truncate(above.len().min(of_above));
    }
    let above: String = above.iter().rev().collect();
    let block = match (keyword || head, body_below) {
        (false, _) => "",
        (true, true) => " {",
        (true, false) => " {}",
    };
    // `print(HashMap<int, ` cut: a type of the language in the arguments of a call is made there,
    // `HashMap<int, bool>()`, where a parameter or a variant gives a field its type.
    let made_in_call = !in_type && !head_of_function(words);
    open.iter()
        .enumerate()
        .rev()
        .map(|(at, each)| match each {
            Open::Angle if made_in_call && at > 0 && open[at - 1] == Open::Paren => ">()",
            Open::Paren => ")",
            Open::Bracket => "]",
            Open::Text | Open::Interpolated => "\"",
            Open::Raw(run) | Open::RawInterpolated(run) => &QUOTES[..*run.min(&QUOTES.len())],
            Open::Char => "'",
            Open::Code | Open::Block => "}",
            Open::Angle => ">",
            Open::Cond => " : sgCompletionElse_7f3a",
        })
        .chain(std::iter::once(above.as_str()))
        .chain(comma.then_some(","))
        .chain(lock.then(|| {
            // `lock (token) queue as q when ...`: cut inside the token, the place locked is
            // still to come; one that waits has a `when`.
            let token = ["lock (", "await lock ("].iter().any(|word| words.starts_with(word));
            let place = if token && open.first() == Some(&Open::Paren) { " sgCompletionLocked_7f3a" } else { "" };
            let when = if token || words.starts_with("await lock ") { " when true" } else { "" };
            format!("{place} as sgCompletionAs_7f3a{when}")
        }).as_deref())
        .chain(arm.as_deref())
        .chain(std::iter::once(block))
        .collect()
}

/// Whether what is written here starts with an operator that takes what is before it: a line
/// that goes on from the one above it, `|| last == 0 {`, or the rest of a line after a value. A
/// `-` and a `!` with a value right after them start a value of their own.
pub(crate) fn goes_on_from(rest: &str) -> bool {
    if rest.starts_with("//") {
        return false;
    }
    ["&&", "||", "==", "!=", "<=", ">=", "<<", ">>", "+", "*", "/", "%", "^", "|", "&", "?", "- ", "< ", "> "].iter().any(|op| rest.starts_with(op))
}

/// How many `(` and `[` opened above the lines written further in than `indent` below the line
/// ending at `line_end` close.
fn closed_below(text: &str, line_end: usize, indent: usize) -> usize {
    let deeper = |below: &str| below.len() - below.trim_start().len() > indent;
    let below_end = text[line_end..].lines().skip(1).take_while(|below| below.trim().is_empty() || deeper(below)).map(|below| below.len() + 1).sum::<usize>();
    let below = Span::new((line_end + 1).min(text.len()), (line_end + 1 + below_end).min(text.len()));
    let (mut depth, mut closed) = (0usize, 0usize);
    for token in lexer::lex_all(text, below, None).0 {
        match token.tok {
            Tok::LParen | Tok::LBracket => depth += 1,
            Tok::RParen | Tok::RBracket if depth > 0 => depth -= 1,
            Tok::RParen | Tok::RBracket => closed += 1,
            _ => {}
        }
    }
    closed
}

/// Whether a line ends with the `{` of a value written over several lines, `return Entry {`,
/// and not with that of a block.
fn opens_value(opener: &str) -> bool {
    let Some(front) = opener.trim().strip_suffix('{').map(str::trim_end) else { return false };
    let first = front.split_whitespace().next().unwrap_or("");
    let last = front.rsplit(|c: char| !is_word(c)).next().unwrap_or("");
    !["if", "else", "for", "while", "match", "select", "await", "lock", "struct", "union", "enum", "interface", "flags", "open", "packed", "public", "test", "unsafe", "extern", "async", "yield", "}"].contains(&first)
        && !front.ends_with("=>")
        && (front.ends_with(['=', '>', ']']) || (front.ends_with(is_word) && last.starts_with(char::is_uppercase)))
}

/// What is open where `to` is reached reading from `from`, the outer first, each by the sign
/// that closes it, and where it was opened; a sign that closes what was opened before `from`
/// is passed over.
fn left_open(text: &str, from: usize, to: usize) -> Vec<(char, usize)> {
    let mut open = Vec::new();
    for token in lexer::lex_all(text, Span::new(from, to), None).0 {
        match token.tok {
            Tok::LParen => open.push((')', token.span.start)),
            Tok::LBracket => open.push((']', token.span.start)),
            Tok::LBrace => open.push(('}', token.span.start)),
            Tok::RParen | Tok::RBracket | Tok::RBrace => {
                open.pop();
            }
            _ => {}
        }
    }
    open
}

/// What the lines above the one that starts at `line_start` leave open for it, when it goes on
/// from them inside a `(`, a `[` or the `{` of a value: the signs that close them, the outer
/// first, and where the first of those lines starts. A line in a block of code goes on from
/// none, and is the first itself.
fn open_above(text: &str, line_start: usize) -> (Vec<char>, usize) {
    let indent = |line: &str| line.len() - line.trim_start().len();
    let line_at = |start: usize| text[start..].lines().next().unwrap_or("");
    let (mut first, mut here) = (line_start, line_start);
    loop {
        let within = indent(line_at(here));
        // The line that opens what this one is in: the first above it written less far in.
        let mut above = here;
        let found = loop {
            if above == 0 {
                break None;
            }
            let start = text[..above - 1].rfind('\n').map_or(0, |at| at + 1);
            let line = &text[start..above - 1];
            above = start;
            if !line.trim().is_empty() && indent(line) < within {
                break Some(start);
            }
        };
        let Some(start) = found else { break };
        let open = left_open(text, start, here);
        let goes_on = match open.last() {
            Some((')' | ']', _)) => true,
            // The `{` of a value: one that ends its line as `return Entry {` does, or one with
            // its first items after it.
            Some(('}', at)) => {
                let end = text[*at..].find('\n').map_or(text.len(), |found| at + found);
                let line_from = text[..*at].rfind('\n').map_or(0, |found| found + 1);
                match text[at + 1..end].trim().is_empty() {
                    true => opens_value(&text[line_from..end]),
                    false => {
                        let tokens = lexer::lex_all(text, Span::new(line_from, at + 1), None).0;
                        let tokens: Vec<&lexer::Token> = tokens.iter().filter(|token| !matches!(token.tok, Tok::Newline | Tok::Eof)).collect();
                        !tokens.is_empty() && value_brace(&tokens, tokens.len() - 1)
                    }
                }
            }
            _ => false,
        };
        if !goes_on {
            break;
        }
        (first, here) = (start, start);
    }
    (left_open(text, first, line_start).into_iter().map(|(sign, _)| sign).collect(), first)
}

/// The lines below the one ending at `line_end` that belong to what a line written `indent` far
/// in starts: those written further in, then one written as far in that starts with a sign that
/// closes, `}`, and when that one opens again, `} else {`, what follows it the same way. Gives
/// the signs in them that close what was opened above them, and where the lines end; nothing
/// when a text in them is not closed.
fn closing_below(text: &str, line_end: usize, indent: usize) -> Option<(Vec<char>, usize)> {
    let within = |line: &str| line.len() - line.trim_start().len();
    let from = (line_end + 1).min(text.len());
    let mut end = from;
    let mut opened = true;
    for below in text[from..].split_inclusive('\n') {
        let deeper = below.trim().is_empty() || within(below) > indent;
        let closes = within(below) == indent && below.trim_start().starts_with([')', ']', '}']);
        if !(deeper && opened || closes) {
            break;
        }
        end += below.len();
        if closes {
            opened = below.trim_end().ends_with(['{', '(', '[']);
            if !opened {
                break;
            }
        }
    }
    // Blank lines at the end are of what comes after.
    if text[from..end].trim().is_empty() {
        return Some((Vec::new(), line_end));
    }
    end = from + text[from..end].trim_end().len();
    let (tokens, wrong) = lexer::lex_all(text, Span::new(from, end), None);
    if !wrong.is_empty() {
        return None;
    }
    let (mut depth, mut closing) = (0usize, Vec::new());
    for token in tokens {
        match token.tok {
            Tok::LParen | Tok::LBracket | Tok::LBrace => depth += 1,
            Tok::RParen | Tok::RBracket | Tok::RBrace if depth > 0 => depth -= 1,
            Tok::RParen => closing.push(')'),
            Tok::RBracket => closing.push(']'),
            Tok::RBrace => closing.push('}'),
            _ => {}
        }
    }
    Some((closing, end))
}

/// Whether the `{` at `at` among the tokens of a line holds a value: after the name of a type,
/// `List<int> {`, `byte[1] {`, or where a value goes, `= {`, `({`, `, {`.
fn value_brace(tokens: &[&lexer::Token], at: usize) -> bool {
    match at.checked_sub(1).map(|before| &tokens[before].tok) {
        Some(Tok::Ident(name)) => name.starts_with(char::is_uppercase) || name == "with",
        Some(Tok::Gt | Tok::RBracket | Tok::Assign | Tok::LParen | Tok::Comma | Tok::LBrace) => true,
        _ => false,
    }
}

/// The line that opens the block the line starting at `line_start` is in: the first one above
/// it, past blank lines, written less far in.
fn opener(text: &str, line_start: usize) -> Option<&str> {
    let indent = |line: &str| line.len() - line.trim_start().len();
    let here = indent(text[line_start..].lines().next().unwrap_or(""));
    text[..line_start].lines().rev().find(|line| !line.trim().is_empty() && indent(line) < here)
}

/// Whether the line after the one `at` is in, past blank lines, is written further in.
fn body_below(text: &str, at: usize) -> bool {
    let indent = |line: &str| line.len() - line.trim_start().len();
    let start = text[..at.min(text.len())].rfind('\n').map_or(0, |found| found + 1);
    let mut lines = text[start..].lines();
    let Some(line) = lines.next() else { return false };
    lines.find(|next| !next.trim().is_empty()).is_some_and(|next| indent(next) > indent(line))
}

/// Whether a line starts as the head of a function does: words of a type, then a name, then
/// `(`, with no `=` before it; `public`, `async` and the like are words of it too.
fn head_of_function(line: &str) -> bool {
    // The types written between `<` and `>` are left out first: `Pair<K, V> make<K, V>(`.
    let mut plain = String::new();
    let mut depth = 0usize;
    for c in line.chars() {
        match c {
            '<' if plain.ends_with(is_word) || depth > 0 => depth += 1,
            '>' if depth > 0 => depth -= 1,
            _ if depth > 0 => {}
            _ => plain.push(c),
        }
    }
    let Some((before, _)) = plain.split_once('(') else { return false };
    let words: Vec<&str> = before.split_whitespace().collect();
    let first = words.first().copied().unwrap_or("");
    words.len() >= 2 && !before.contains('=') && !["return", "yield", "var", "if", "while", "for", "match", "else", "lock", "await", "try", "_"].contains(&first) && words.last().is_some_and(|name| name.chars().all(is_word))
}

/// Whether an interface is named already right before the cursor, `: IShape `: a `,`, a `where` or
/// the `{` comes next, and no other name.
fn names_one_already(before: &str) -> bool {
    let named = before.trim_end();
    named.len() < before.len() && named.ends_with(is_word) && named.rsplit(|c: char| !is_word(c)).next() != Some("unsafe")
}

/// Whether what a line holds before the cursor asks for an interface next: `where T :`, with
/// the interfaces already written after it.
fn asks_an_interface(before: &str) -> bool {
    if names_one_already(before) {
        return false;
    }
    let Some(at) = before.rfind("where ") else { return false };
    if before[..at].ends_with(is_word) {
        return false;
    }
    let Some((param, asked)) = before[at + "where ".len()..].split_once(':') else { return false };
    let param = param.trim();
    !param.is_empty() && param.chars().all(is_word) && asked.chars().all(|c| is_word(c) || c == ',' || c == ' ')
}

/// Whether what a line holds before the cursor names an interface next: after the `:` in the
/// head of a struct, a union, an enum or an interface, with the names already written after it.
/// Gives the word the head starts with.
fn head_names_an_interface(before: &str) -> Option<&'static str> {
    if names_one_already(before) {
        return None;
    }
    let (head, said) = before.split_once(':')?;
    // After `where` a type parameter is named, `struct Stack<T> : IHolder where T`.
    if !said.chars().all(|c| is_word(c) || c == ',' || c == ' ' || c == '.') || said.split_whitespace().any(|word| word == "where") {
        return None;
    }
    // The name, then the word in front of it; its sources and type parameters, which may hold
    // spaces (`Cursor<from source>`, `Pair<K, V>`), are left out first.
    let mut head = head.trim_end();
    if head.ends_with('>') {
        let mut depth = 0;
        let mut open = None;
        for (at, c) in head.char_indices().rev() {
            match c {
                '>' => depth += 1,
                '<' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                open = Some(at);
                break;
            }
        }
        head = &head[..open?];
    }
    let mut words = head.split_whitespace().rev();
    let name = words.next()?;
    let name = name.split('<').next().unwrap_or(name);
    if name.is_empty() || !name.chars().all(is_word) || head.contains('(') && !head.contains("align(") && !head.contains("packed(") {
        return None;
    }
    ["struct", "union", "enum", "interface"].into_iter().find(|word| words.clone().next() == Some(*word))
}

/// The type parameters of the generic function the cursor at `at` is in, as its head writes
/// them between `<` and `>` after its name: read from the text, so that they are offered also
/// while the function does not parse yet.
fn type_params_around(text: &str, at: usize) -> Vec<&str> {
    let at = at.min(text.len());
    let mut line_start = text[..at].rfind('\n').map_or(0, |found| found + 1);
    // The head: the line of the cursor, or the last one above it that starts at the margin.
    let head = loop {
        let line = text[line_start..].lines().next().unwrap_or("");
        if line.starts_with(|c: char| !c.is_whitespace()) {
            break line;
        }
        if line_start == 0 {
            return Vec::new();
        }
        line_start = text[..line_start - 1].rfind('\n').map_or(0, |found| found + 1);
    };
    // A generic struct or union: its type parameters are seen in its fields and in its methods.
    // They come after the sources of what it borrows: `struct Items<from list, T>`. `public` and
    // `open` may stand in front of it: `public open union Reply<T>`.
    // An enum and an interface have none of their own, and their methods may: `T choose<T>(this, ...)`.
    let of_type = ["struct ", "union ", "enum ", "interface "].iter().find_map(|word| head.find(word).filter(|at| head[..*at].split_whitespace().all(|word| ["public", "open", "flags", "packed"].contains(&word))).map(|at| &head[at + word.len()..]));
    if let Some(after) = of_type {
        let name = after.find(|c: char| !is_word(c)).unwrap_or(after.len());
        let inside = after[name..].strip_prefix('<').and_then(|rest| rest.split('>').next()).unwrap_or("");
        let mut found: Vec<&str> = inside.split(',').map(str::trim).filter(|name| !name.is_empty() && name.chars().all(is_word) && !name.contains(HOLE)).collect();
        // And those of the method the cursor is in, `U convert<U>(...)`: its head is the last
        // line at or above the cursor that is written as far right as the first line of the
        // body of the type.
        let body = line_start + head.len();
        let indent = |line: &str| line.len() - line.trim_start().len();
        let member = text[body..].lines().skip(1).find(|line| !line.trim().is_empty()).map(indent);
        let cursor_start = text[..at].rfind('\n').map_or(0, |found| found + 1);
        let cursor_line = text[cursor_start..].lines().next().unwrap_or("");
        let mut lines = text[body..cursor_start.max(body)].lines().chain(std::iter::once(cursor_line)).rev();
        if let Some(method) = lines.find(|line| !line.trim().is_empty() && Some(indent(line)) == member) {
            found.extend(own_type_params(method));
        }
        return found;
    }
    own_type_params(head)
}

/// The type parameters a function or a method writes after its name, with the `(` right after
/// them: `T larger<T>(`.
fn own_type_params(head: &str) -> Vec<&str> {
    for (open, _) in head.match_indices('<') {
        if !head[..open].ends_with(is_word) {
            continue;
        }
        let Some(close) = head[open..].find('>').map(|close| open + close) else { continue };
        let names = &head[open + 1..close];
        if !head[close + 1..].starts_with('(') || !names.chars().all(|c| is_word(c) || c == ',' || c == ' ') {
            continue;
        }
        return names.split(',').map(str::trim).filter(|name| !name.is_empty() && !name.contains(HOLE)).collect();
    }
    Vec::new()
}

/// What is offered at the cursor, from the index of the text checked with `HOLE` in place of the
/// word there. `file`: the file the cursor is in; `visible`: the symbols the file sees by a name
/// alone; `modules`: the modules of the program; `text`: the file as checked; `sources`: the files.
fn items(index: &Index, file: usize, context: &Context, visible: &[usize], modules: &[String], text: &str, sources: &crate::source::Sources) -> Vec<Item> {
    let module = index.files.get(file).map_or("", |file| file.module.as_str());
    let mut offer = Offer { index, module, items: Vec::new(), taken: HashSet::new() };
    match context {
        Context::Module => {
            for name in modules.iter().filter(|name| name.as_str() != module) {
                offer.push(Item { label: name.clone(), kind: MODULE, detail: format!("module {name}"), doc: String::new(), sort: format!("0{name}") });
            }
        }
        // Behind a dot of the path `Memory.offsetOf` takes, the fields of the field in front of
        // it, and nothing a value of its type has besides (choice 4542).
        Context::Member(_) if index.hole_fields.is_some() => offer.fields(index.hole_fields.as_deref().unwrap_or_default(), sources),
        Context::Member(end) => member(&mut offer, file, *end, text),
        Context::Example(owner) => {
            let declared = |symbol: &Symbol| symbol.file == file && symbol.origin != crate::index::Origin::Std && !symbol.full.contains('#') && symbol.name != HOLE;
            match owner {
                None => {
                    let kinds = [SymbolKind::Function, SymbolKind::Struct, SymbolKind::Enum, SymbolKind::Interface, SymbolKind::Alias, SymbolKind::Const, SymbolKind::Static];
                    for (id, symbol) in index.symbols.iter().enumerate() {
                        if declared(symbol) && symbol.container.is_none() && kinds.contains(&symbol.kind) {
                            offer.symbol(id, "1");
                        }
                    }
                }
                Some(owner) => {
                    let Some(owner) = index.symbols.iter().position(|symbol| declared(symbol) && symbol.container.is_none() && symbol.name == *owner) else { return Vec::new() };
                    for (id, symbol) in index.symbols.iter().enumerate() {
                        if symbol.container == Some(owner) && symbol.kind == SymbolKind::Method {
                            offer.symbol(id, "1");
                        }
                    }
                }
            }
        }
        Context::Name => {
            // A name being declared is the program's to choose. A word alone on its line in a
            // union or an enum is read as a variant, but with a body written further in below
            // it is the type a method gives, its name still to come.
            let hole = text.find(HOLE).unwrap_or(text.len());
            let place::Place { mut may, matched, in_type } = place::at(text, hole);
            if let Some(declared) = index.symbols.iter().find(|symbol| symbol.name == HOLE && !(symbol.kind == SymbolKind::Variant && symbol.file == file && body_below(text, symbol.name_span.start))) {
                // In the parentheses of a pattern a name takes the value, and a variant is
                // written there too, `Error(NotFound)`; the first parameter of a method may be
                // `this`.
                match &declared.ty {
                    Some(ty) if may != place::ANYWHERE && may & place::PATTERN != 0 => {
                        // `(Ok(n), _)`: the first item of a tuple, which is read as the whole of it
                        // while it is written alone.
                        let of_tuple = text[..hole].trim_end().strip_suffix('(').is_some_and(|front| !front.ends_with(is_word));
                        match ty.strip_borrow() {
                            Ty::Tuple(items, _) if of_tuple => offer.patterns(&items[0], None),
                            _ => offer.patterns(ty, None),
                        }
                    }
                    _ if may == place::THIS => offer.push(word_offered("this")),
                    _ if may == place::SOURCE => offer.push(word_offered("from")),
                    _ => {}
                }
                return offer.items;
            }
            // The name of a field in the braces of a value: the fields not written there yet, in
            // the order the struct declares them, and nothing else (choice 4403).
            if let Some(fields) = index.hole_fields.clone().or_else(|| fields_by_name(index, visible, text)) {
                offer.fields(&fields, sources);
                return offer.items;
            }
            // After `where T :` an interface is written, and nothing else (choices 2816, 2834).
            if asks_an_interface(&text[text[..hole].rfind('\n').map_or(0, |at| at + 1)..hole]) {
                for (at, name) in crate::types::Bounds::NAMES.iter().enumerate() {
                    let summary = help::words().find(|(word, ..)| word == name).map_or(String::new(), |(_, _, summary, _)| summary.to_string());
                    offer.push(Item { label: name.to_string(), kind: INTERFACE, detail: format!("interface {name}"), doc: summary, sort: format!("0{at:05}") });
                }
                // And the interfaces of the program the file sees (choice 2909), its own first.
                for id in visible.iter().filter(|id| index.symbols[**id].kind == SymbolKind::Interface) {
                    let sort = if offer.module_of(&index.symbols[*id]) == module { "1" } else { "2" };
                    offer.symbol(*id, sort);
                }
                return offer.items;
            }
            // After the `:` in the head of a type or of an interface, the interfaces it names:
            // those of the language for a type, and those of the program (choices 2907, 2908).
            // An enum writes the type of its numbers there too, so it is offered the rest as well.
            let head = head_names_an_interface(&text[text[..hole].rfind('\n').map_or(0, |at| at + 1)..hole]);
            if let Some(word) = head {
                if word != "interface" {
                    // `unsafe ISendable`: what the type says of itself unchecked.
                    if !text[..hole].trim_end().ends_with("unsafe") {
                        offer.push(Item { sort: "4unsafe".to_string(), ..word_offered("unsafe") });
                    }
                    for (at, name) in crate::check::INTERFACES.iter().enumerate() {
                        let summary = help::words().find(|(word, ..)| word == name).map_or(String::new(), |(_, _, summary, _)| summary.to_string());
                        offer.push(Item { label: name.to_string(), kind: INTERFACE, detail: format!("interface {name}"), doc: summary, sort: format!("0{at:05}") });
                    }
                }
                for id in visible.iter().filter(|id| index.symbols[**id].kind == SymbolKind::Interface) {
                    let sort = if offer.module_of(&index.symbols[*id]) == module { "1" } else { "2" };
                    offer.symbol(*id, sort);
                }
                if word != "enum" {
                    return offer.items;
                }
            }
            // Only what may stand in a place of this kind (choice 4406). The checker that read a
            // value there knows better than the words around it.
            if index.hole_scope.is_some() && may & place::OF_VALUES == 0 {
                may |= place::OF_VALUES;
            }
            let fits = |where_written: u32| may & where_written != 0;
            // In a pattern, what the value it is matched against may be: its variants, alone as
            // they are written there.
            let known = index.files.get(file);
            if let Some(ty) = matched.and_then(|end| known.and_then(|known| type_before(index, known, end))) {
                offer.patterns(&ty, Some((may & place::NOT != 0, visible)));
                return offer.items;
            }
            // What the place asks for comes first, and nothing is left out for its type: a value
            // of another may have a member that fits (choice 4407).
            let asked = index.hole_asked.as_ref().filter(|_| fits(place::VALUE)).map(|ty| Asked::new(index, ty));
            if let Some(asked) = &asked {
                offer.named_values(asked);
            }
            let rank = |suits: &dyn Fn(&Asked) -> bool, sort: String| match &asked {
                None => sort,
                Some(asked) => format!("{}{sort}", if suits(asked) { '0' } else { '1' }),
            };
            if may != place::ANYWHERE && fits(place::THIS) {
                offer.push(word_offered("this"));
            }
            // The type parameters of the generic function the cursor is in.
            for (at, name) in type_params_around(text, hole).into_iter().enumerate().filter(|_| fits(place::OF_TYPES)) {
                offer.push(Item { label: name.to_string(), kind: TYPE_PARAMETER, detail: format!("type parameter {name}"), doc: String::new(), sort: rank(&|_| false, format!("0{:05}", 40_000 + at)) });
            }
            for (at, (name, ty)) in index.hole_scope.iter().flatten().enumerate().filter(|_| fits(place::OF_VALUES)) {
                let shown = crate::source::plain(&format!("{ty} {name}"));
                offer.push(Item { label: name.clone(), kind: VARIABLE, detail: shown, doc: String::new(), sort: rank(&|asked| asked.takes(ty), format!("0{at:05}")) });
            }
            let of_symbol = |id: usize, sort: String| {
                let symbol = &index.symbols[id];
                Item { label: symbol.name.clone(), kind: symbol_kind(symbol.kind), detail: symbol.shown.clone(), doc: index.told(id), sort: rank(&|asked| asked.takes_symbol(id), sort) }
            };
            for (at, id) in index.hole_globals.iter().enumerate().filter(|(_, id)| fits(where_written(&index.symbols[**id]))) {
                offer.push(of_symbol(*id, format!("0{:05}", 50_000 + at)));
            }
            for id in visible.iter().filter(|id| fits(where_written(&index.symbols[**id]))) {
                let symbol = &index.symbols[*id];
                let sort = match () {
                    _ if offer.module_of(symbol) == module => "1",
                    _ if symbol.origin == crate::index::Origin::Std => "3",
                    _ => "2",
                };
                offer.push(of_symbol(*id, format!("{sort}{}", symbol.name)));
            }
            // The types of the language's own module, seen from every module, also those of
            // its files the program does not read yet.
            // So are the types of the modules inside `std` (choice 2965).
            for name in crate::source::std_types().chain(crate::source::std_module_types()).filter(|name| fits(where_type_written(name))) {
                offer.push(Item { label: name.to_string(), kind: CLASS, detail: format!("type {name}"), doc: String::new(), sort: rank(&|asked| asked.named(name), format!("3{name}")) });
            }
            // A module, written in front of one of its names.
            let mut firsts: Vec<&str> = modules.iter().map(|name| name.split('.').next().unwrap_or(name)).chain([crate::source::STD_MODULE]).collect();
            firsts.sort_unstable();
            firsts.dedup();
            for name in firsts.into_iter().filter(|_| fits(place::OF_TYPES)) {
                offer.push(Item { label: name.to_string(), kind: MODULE, detail: format!("module {name}"), doc: String::new(), sort: rank(&|_| false, format!("2{name}")) });
            }
            for name in BUILTINS.iter().filter(|name| fits(place::of_word(name))) {
                offer.push(Item { label: name.to_string(), kind: FUNCTION, detail: format!("{name}(...)"), doc: String::new(), sort: rank(&|asked| asked.word(name), format!("3{name}")) });
            }
            for (name, kind, summary, address) in help::words() {
                if !name.chars().all(is_word) || name == "this" || (kind == "library type" && !crate::check::is_language_type(name)) {
                    continue;
                }
                if !fits(if kind == "library type" { where_type_written(name) } else { place::of_word(name) }) || name == "Self" && !in_type {
                    continue;
                }
                let (shown_kind, sort) = match kind {
                    "keyword" => (KEYWORD, "4"),
                    "value" => (CONSTANT, "3"),
                    "library type" => (CLASS, "3"),
                    _ => (KEYWORD, "3"),
                };
                let doc = match address.is_empty() {
                    true => crate::lsp::markdown_text(summary),
                    false => format!("{}\n\n[{} in the library]({address})", crate::lsp::markdown_text(summary), crate::lsp::markdown_text(&format!("`{name}`"))),
                };
                offer.push(Item { label: name.to_string(), kind: shown_kind, detail: kind.to_string(), doc, sort: rank(&|asked| asked.word(name) || kind == "library type" && asked.named(name), format!("{sort}{name}")) });
            }
        }
    }
    offer.items
}

/// The type of what ends at `end` in a file: of the widest expression that ends there, or of the
/// name.
pub(crate) fn type_before(index: &Index, known: &crate::index::FileIndex, end: usize) -> Option<Ty> {
    let typed = known.types.iter().filter(|(span, _)| span.end == end).min_by_key(|(span, _)| span.start).map(|(_, ty)| ty.clone());
    let next = known.refs.partition_point(|each| each.span.start < end);
    let named = known.refs[..next].last().filter(|each| each.span.end == end);
    typed.or_else(|| named.and_then(|named| index.symbol(&named.target)).and_then(|symbol| symbol.ty.clone()))
}

/// What is offered after a dot, by what stands in front of it, ending at `end`.
fn member(offer: &mut Offer, file: usize, end: usize, text: &str) {
    let index = offer.index;
    let Some(known) = index.files.get(file) else { return };
    // `List<byte>.`: a type written with what it holds, whose functions are offered.
    if text[..end].ends_with('>') {
        if let Some(owner) = generic_owner(&text[..end]) {
            return offer.language(owner, true);
        }
        // `Stack<int>.`, `Option<T>.`: a generic struct or union of the program written with
        // its types, whose functions and variants are offered, as after its name alone.
        if let Some(name_end) = types_start(&text[..end]) {
            let next = known.refs.partition_point(|each| each.span.start < name_end);
            if let Some(Target::Symbol(id)) = known.refs[..next].last().filter(|each| each.span.end == name_end).map(|each| &each.target) {
                if matches!(index.symbols[*id].kind, SymbolKind::Struct | SymbolKind::Enum) {
                    return offer.of_type(*id);
                }
            }
        }
    }
    // A name in front: a type, a module, or something with a type.
    let next = known.refs.partition_point(|each| each.span.start < end);
    let named = known.refs[..next].last().filter(|each| each.span.end == end);
    if let Some(named) = named {
        match &named.target {
            Target::Module(module) => return offer.of_module(module),
            Target::Symbol(id) => {
                let symbol = &index.symbols[*id];
                match symbol.kind {
                    SymbolKind::Struct | SymbolKind::Enum | SymbolKind::Alias => return offer.of_type(*id),
                    SymbolKind::TypeParameter => return offer.of_param(*id),
                    SymbolKind::Function => return,
                    _ => {}
                }
            }
            Target::Language(_) => {}
        }
    }
    if let Some(ty) = type_before(index, known, end) {
        return offer.of_value(&ty);
    }
    // A type of the language's own, written by its name: `File.`, `int.`; the streams of the
    // program, which are values.
    let word = &text[word_around(text, end).0..end];
    // `Task.whenAll(tasks).` and `group.whenAll().`: the task is waited for where it is
    // written, and has no type before.
    if let Some(call) = text[..end].strip_suffix(')').and_then(|inner| called(inner)) {
        if matches!(call, "whenAll" | "whenAny" | "whenRoom") {
            return offer.of_value(&Ty::Task(Box::new(Ty::Void)));
        }
    }
    // A text or a character written out, in a line the check could not read: `"a".`.
    let line_start = text[..end].rfind('\n').map_or(0, |at| at + 1);
    let (tokens, _) = lexer::lex_all(text, Span::new(line_start, end), None);
    if let Some(token) = tokens.iter().rev().find(|token| !matches!(token.tok, Tok::Newline | Tok::Eof)).filter(|token| token.span.end == end) {
        match token.tok {
            Tok::Str(_) => return offer.of_value(&Ty::Str),
            Tok::Char(_) => return offer.of_value(&Ty::Char),
            Tok::Interp(_) => return offer.of_value(&Ty::Fmt),
            _ => {}
        }
    }
    // `std.HOLE { indent = 2 }`: no type of that name, so nothing says what `std` is.
    if word == crate::source::STD_MODULE {
        return offer.of_module(word);
    }
    match word {
        "Stdin" => return offer.of_value(&Ty::Reader(false)),
        "Stdout" | "Stderr" => return offer.of_value(&Ty::Writer),
        _ => {}
    }
    // A type the language's own module declares has its functions there: `decimal.` at the start of
    // a line the check could not read, where no capital letter tells the parser of a type.
    if let Some(id) = index.globals.get(&format!("{}.{word}", crate::source::STD_MODULE)) {
        return offer.of_type(*id);
    }
    if crate::check::is_language_type(word) {
        let owner = match Ty::from_name(word) {
            Some(ty) if ty.is_number() => "number".to_string(),
            _ => short_name(word).to_string(),
        };
        if let Some(ty) = Ty::from_name(word) {
            offer.constants(&ty);
        }
        offer.language(&owner, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context_at(text: &str) -> Option<Context> {
        let at = text.find('|').expect("a cursor");
        let text = text.replace('|', "");
        let (start, _) = word_around(&text, at);
        context(&text, start, at)
    }

    fn closed(text: &str) -> String {
        let at = text.find('|').expect("a cursor");
        let text = text.replace('|', "");
        let (start, end) = word_around(&text, at);
        let line_end = text[end..].find('\n').map_or(text.len(), |found| end + found);
        closers(&text, start, end, line_end).0
    }

    /// The same, with what is left out of the lines below.
    fn closed_alone(text: &str) -> (String, String) {
        let at = text.find('|').expect("a cursor");
        let text = text.replace('|', "");
        let (start, end) = word_around(&text, at);
        let line_end = text[end..].find('\n').map_or(text.len(), |found| end + found);
        let (closed, left_out) = closers(&text, start, end, line_end);
        (closed, text[line_end..line_end + left_out].to_string())
    }

    /// A line of a value or of a head written over several lines: one that goes on from the
    /// lines above it closes what they opened and no line below closes, and one whose lines below
    /// close what it does not open is closed alone, with them left out.
    #[test]
    fn closes_a_line_among_the_lines_of_one_value() {
        // An argument on a line of its own, cut and whole, and in a text with values.
        assert_eq!(closed("if bad {\n    return Error(Wrong.Statement(\n        text.toStr|\n}\n"), "))");
        assert_eq!(closed("if bad {\n    return Error(Wrong.Statement(\n        text.toStr|ing()))\n}\n"), "");
        assert_eq!(closed("if bad {\n    return Error(Wrong.Statement(\n        $\"table {na|\n}\n"), "}\"))");
        // A line below closes the call.
        assert_eq!(closed("var x = f(\n    g(a|\n)\nnext()\n"), ")");
        // The items of an array in a call, on the line below the one that opens them.
        assert_eq!(closed("print(sum(read int[3] {\n    xs[0], best(a|\nnext()\n"), ")}))");
        // The last line of a head whose first line opened a `(`.
        assert_eq!(closed("while at < n && (isDigit(b)\n        && (b|\n    at += 1\n}\n"), ")) {");
        // A head whose line below starts with its own operator is given none.
        assert_eq!(closed("while at < bytes.length(|\n        && b == 0) {\n    at += 1\n}\n"), "");
        // The lines below go on from what the line no longer writes: the items of an array
        // closed with the call, the arms of a `match` in a value.
        assert_eq!(closed_alone("print(|\n    xs[0], 3 }))\nnext()\n"), (")".to_string(), "\n    xs[0], 3 }))".to_string()));
        assert_eq!(closed_alone("var p = Pair { left = a.cl|\n    0 => b\n    _ => c\n} }\nnext()\n"), ("}".to_string(), "\n    0 => b\n    _ => c\n} }".to_string()));
        // Lines that close what the line opens stay.
        assert_eq!(closed_alone("print(match a.b|\n    0 => c\n})\nnext()\n"), (" {".to_string(), String::new()));
        // The head of a generic function and that of a type open their block.
        assert_eq!(closed("read T first<T>(read List<T> items) from it|\n    return items[0]\n}\n"), " {");
        assert_eq!(closed("Pair<K, V> make<K, V>(K key, V val|\n    return Pair { key, value }\n}\n"), ") {");
        assert_eq!(closed("struct Kept<T> : IForm|\n    T value\n}\n"), " {");
        assert_eq!(closed("interface ISource {\n    int most(read this, Level level = Level.Hi|\n    int next(ref this)\n}\n"), ")");
    }

    /// The interfaces are offered after the `:` of a head whose name has sources or type
    /// parameters with spaces between them.
    #[test]
    fn a_head_names_its_interfaces_after_its_colon() {
        assert_eq!(head_names_an_interface("struct Square : "), Some("struct"));
        assert_eq!(head_names_an_interface("struct Cursor<from source> : "), Some("struct"));
        assert_eq!(head_names_an_interface("struct Pair<K, V> : IFormattable, "), Some("struct"));
        assert_eq!(head_names_an_interface("union Token<from source> : "), Some("union"));
        assert_eq!(head_names_an_interface("interface ICounted<from source> : "), Some("interface"));
        assert_eq!(head_names_an_interface("enum Suit : byte, "), Some("enum"));
        assert_eq!(head_names_an_interface("var x = a ? b : "), None);
        assert_eq!(head_names_an_interface("struct Pair<K, V>> : "), None);
    }

    #[test]
    fn closes_what_the_line_left_open() {
        assert_eq!(closed("print(foo(a, b|"), "))");
        assert_eq!(closed("print(foo(a, b|)"), ")");
        assert_eq!(closed("print(a|)"), "");
        assert_eq!(closed("print($\"{p.|"), "}\")");
        assert_eq!(closed("print(\"x)\", y|"), ")");
        assert_eq!(closed("var c = 'a' + x|"), "");
        assert_eq!(closed("if ok(x|) {"), "");
        assert_eq!(closed("if ok(x| {"), "");
        assert_eq!(closed("var p = Point { x = a|"), "}");
        assert_eq!(closed("var p = Point {|\n"), "}");
        // Raw texts, on one line and over several.
        assert_eq!(closed("print($\"\"\"{a|"), "}\"\"\")");
        assert_eq!(closed("print($\"\"\"x {{y}} {a|"), "}\"\"\")");
        assert_eq!(closed("print(\"\"\"\"a \"\"\" b\"\"\"\")\nprint(x|"), ")");
        assert_eq!(closed("print($\"\"\"\n    name: {a|\n    \"\"\")\n"), "}");
        assert_eq!(closed("var p = Point {|\n    x = 1\n}\n"), "");
        assert_eq!(closed("var v = List<Version> { |\nprint(v)\n"), "}");
        assert_eq!(closed("return match s|\n"), " {}");
        assert_eq!(closed("call(a|\n        b)\n"), "");
        assert_eq!(closed("call(a|\nnext()\n"), ")");
        assert_eq!(closed("var x = f(s.w|\n        ^ g(t)\nnext()\n"), ")");
        assert_eq!(closed("var x = f(g(s.w|\n        , 2)\nnext()\n"), ")");
        assert_eq!(closed("var a = xs[i|"), "]");
        assert_eq!(closed("if a.b|\n        body()\n"), " {");
        assert_eq!(closed("if a.b|\nafter()\n"), " {}");
        assert_eq!(closed("int compare(read this, read Ver|\n    return 0\n"), ") {");
        assert_eq!(closed("var a = compare(x, y|\n    z)\n"), "");
        assert_eq!(closed("} else if ok(a|\n"), ") {}");
        assert_eq!(closed("for x in xs|"), " {}");
        // The body of an arm that is the head of a block.
        assert_eq!(closed("match s {\n    0 => if a.b|\n    _ => 0\n"), " {}");
        assert_eq!(closed("match s {\n    0 => if ok(a|\n"), ") {}");
        assert_eq!(closed("match s {\n    0 => while a|\n        body()\n    _ => 0\n"), " {");
        assert_eq!(closed("print(match s {\n    Rect(w, h) => for x in w|\n    _ => 0\n})\n"), " {}");
        assert_eq!(closed("var check = n => iffy(n|\n"), ")");
        assert_eq!(closed("await for x in each(read xs|"), ") {}");
        assert_eq!(closed("rows: await for x in lines(|\n    body()\n"), ") {");
        assert_eq!(closed("if x| {"), "");
        assert_eq!(closed("lock x|"), " as sgCompletionAs_7f3a {}");
        assert_eq!(closed("print(a ? read b|"), " : sgCompletionElse_7f3a)");
        assert_eq!(closed("var z = p is not null ? p.a|"), " : sgCompletionElse_7f3a");
        assert_eq!(closed("var z = a ? b : c|"), "");
        assert_eq!(closed("string? s = x|"), "");
        assert_eq!(closed("lock a as b, x|"), " as sgCompletionAs_7f3a {}");
        // A `{` of an interpolated text opens no block.
        assert_eq!(closed("if p.has($\"{a}\") || p.b|\n    body()\n"), " {");
        assert_eq!(closed("match f($\"{a|\n    Ok(_) => x\n"), "}\") {");
        // An arm cut before its `=>`; one of a `select` is a call.
        assert_eq!(closed("match s {\n    Rect(w, h) when w|\n    _ => 0\n"), " => {}");
        assert_eq!(closed("select {\n    b.send(x|\n    ended => 0\n"), ") => {}");
        assert_eq!(closed("await select {\n    texts.r|\n"), "() => {}");
        assert_eq!(closed("print((select {\n    texts.r|\n    ended => 0\n}) + 1)\n"), "() => {}");
        assert_eq!(closed("print(select {\n    b.send(x|\n    ended => 0\n})\n"), ") => {}");
        assert_eq!(closed("print(match s {\n    Rect(w, h) when w|\n    _ => 0\n})\n"), " => {}");
        assert_eq!(closed("match s {\n    One(x) => x|\n"), "");
        // A `match` inside a call, its arms below; what a `}` leaves open after its block.
        assert_eq!(closed("print(match read a|\n    _ => 0\n})\n"), " {");
        assert_eq!(closed("return f(g(1), match s {\n    _ => 0\n}, try parse(t|\n"), "))");
        assert_eq!(closed("words: for word in read l|\n    body()\n"), " {");
        assert_eq!(closed("if a &&\n    b.c|\nafter()\n"), " {}");
        assert_eq!(closed("if a &&\n        b.c|\n    body()\n"), " {");
        assert_eq!(closed("if a.b| &&\n        c {\n    body()\n"), "");
        assert_eq!(closed("if s[i + b|\n        s[i] == 0 {\n    body()\n"), "] &&");
        assert_eq!(closed("if start + s|\n    body()\n"), " {");
        assert_eq!(closed("if a == b|\n        c == d {\n    body()\n"), " &&");
        assert_eq!(closed("if a == b| &&\n        c == d {\n    body()\n"), "");
        assert_eq!(closed("var n = match int.parse(t|\n    Ok(v) => v\n}\n"), ") {");
        assert_eq!(closed("match c {\n    Made(p) or Gone(p|\n        body()\n    }\n"), ") => {");
        assert_eq!(closed("if start + s|\n    if b {\n        c()\n    }\n"), " {");
        assert_eq!(closed("union Shape {\n    Empty\n\n    Sha|\n        return 0\n    }\n"), " sgCompletionName_7f3a() {");
        assert_eq!(closed("var m = HashMap<int, string> { {t|\nnext()\n"), "}}");
        assert_eq!(closed("union Tree {\n    Node(List<Tr|\n}\n"), ">)");
        assert_eq!(closed("void walk(List<Tr|\n"), ">)");
        assert_eq!(closed("print(HashMap<int, b|"), ">())");
        assert_eq!(closed("print(a|$\"\"\"\n    x {b}\n    \"\"\")\n"), "");
        assert_eq!(closed("print(a|$\"\"\"\n    x {b}\n"), "\"\"\")");
        assert_eq!(closed("await lock j|\n    body()\n"), " as sgCompletionAs_7f3a when true {");
        assert_eq!(closed("lock (read t|\n    body()\n"), ") sgCompletionLocked_7f3a as sgCompletionAs_7f3a when true {");
        assert_eq!(closed("print($\"a {{b}} {c|"), "}\")");
        assert_eq!(closed("if await f(List<string> { \"a\" }).g|\n    body()\n"), " {");
        // An item of a value over several lines, cut before its comma.
        assert_eq!(closed("return Entry {\n    crc = this.c|\n    flags = 0\n}\n"), ",");
        assert_eq!(closed("return Entry {\n    crc = f(a|\n    flags = 0\n}\n"), "),");
        assert_eq!(closed("const Kind[2] All = {\n    Kind.A|\n    Kind.B\n}\n"), ",");
        assert_eq!(closed("return Entry {\n    crc = this.c|\n}\n"), "");
        assert_eq!(closed("if ok {\n    a.b|\n    c()\n}\n"), "");
        assert_eq!(closed("match r {\n    Ok(n) => {\n        sum += n|\n        count += 1\n    }\n"), "");
        assert_eq!(closed("select {\n    numb|\n    ended => 0\n"), ".receive() => {}");
        assert_eq!(closed("select {\n    texts.r|\n        body()\n    }\n"), "() => {");
        assert_eq!(closed("match r {\n    Ok(got) when g|\n        body()\n    }\n"), " => {");
        assert_eq!(closed("var chosen = select (read late.t|\n    ended => 0\n"), ") {");
    }

    #[test]
    fn tells_where_the_cursor_is() {
        assert_eq!(context_at("var a = p.|"), Some(Context::Member(9)));
        assert_eq!(context_at("var a = p.na|me"), Some(Context::Member(9)));
        assert_eq!(context_at("var a = p .x|"), Some(Context::Member(9)));
        assert_eq!(context_at("var a = co|"), Some(Context::Name));
        assert_eq!(context_at("|"), Some(Context::Name));
        assert_eq!(context_at("use geo|"), Some(Context::Module));
        assert_eq!(context_at("use geo.sha|"), Some(Context::Module));
        assert_eq!(context_at("for i in 0..|"), Some(Context::Name));
        assert_eq!(context_at("var a = 1.|"), None);
        assert_eq!(context_at("var a = xs[1].|"), Some(Context::Member(13)));
        assert_eq!(context_at("var a = 1.5|"), None);
        assert_eq!(context_at("var a = 3.eq|"), Some(Context::Member(9)));
        assert_eq!(context_at("var a = xs\n    .ne|"), Some(Context::Member(10)));
        assert_eq!(context_at("var a = xs\n    .|"), Some(Context::Member(10)));
        assert_eq!(context_at("var a = 12|"), None);
        assert_eq!(context_at("var a = \"p.|\""), None);
        assert_eq!(context_at("var a = \"p.|"), None);
        assert_eq!(context_at("var a = 'x|"), None);
        assert_eq!(context_at("var a = 1 // p.|"), None);
        assert_eq!(context_at("var a = $\"{p.|}\""), Some(Context::Member(12)));
        assert_eq!(context_at("var a = $\"p.|{q}\""), None);
        assert_eq!(context_at(".|"), None);
        assert_eq!(context_at("print(none?.it|)"), Some(Context::Member(10)));
    }

    /// Where a `{` or a space that was typed asks for the fields of a value (choice 4404).
    #[test]
    fn a_brace_and_a_space_ask_in_the_braces_of_a_value() {
        let asks = |text: &str| {
            let at = text.find('|').expect("the cursor");
            braces_of_value(&text.replacen('|', "", 1), at).is_some()
        };
        for text in ["var p = Point {|", "var p = Point { |", "var p = Point {| }", "show(1, geo.Point { x = f(1, 2), |", "var q = p with { |", "Pair<int, string> { |", "Notes { named = HashMap<string, List<int>>(), |", "Point { x = a < b, |", "var p = Point {\n    x = 1,\n    |\n}", "Line { from = Point { x = 1 }, |", "var test = Point { |", "struct Line {\n    Point from = Point { |", "print($\"at {here}: {f(Point { | })}\")", "var p = skip { |", "show(1, skip { |", "return skip { |", "var p = new skip { |"] {
            assert!(asks(text), "{text}");
        }
        for text in ["if ready {|", "if ready { |", "if a == ready { |", "for each in all { |", "lock pool as p { |", "match read all { |", "show(a, |", "Point { x = f(1, |", "int[2] xs = { 1, |", "var a = |", "Point { x = |", "Point { x |", "Notes { named = HashMap<string, |", "|", "Point { x = 1 } |", "else { |", "struct Point {|", "public struct Point : IEquatable { |", "union Word { |", "test Point { |"] {
            assert!(!asks(text), "{text}");
        }
    }
}
