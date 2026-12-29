//! The parameters of the call the cursor is in (`textDocument/signatureHelp`, choice 2532).
//!
//! The `(` the cursor is in is found by the tokens before it, and the commas of the call itself
//! are counted: the one after the last of them is the parameter being written. What is called is
//! found the way completion finds what is seen (choice 2527): the text is checked with
//! `check::HOLE` in place of the word at the cursor, and the name in front of the `(` is looked up
//! in the index of that check. A function, a method or a variant of the program shows the line
//! that declares it, and a type made by its name, `Size(3, 4)`, its `create`; a member of the
//! language's own, every row its page has for it (2480). Each is shown as the call writes it
//! (4405): without the `this`, and with the types of what it is called on in the place of `T`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::check::HOLE;
use crate::complete::{holed, word_around, Holed};
use crate::diag::Span;
use crate::help;
use crate::index::{FileIndex, Index, Symbol, SymbolKind, Target};
use crate::lexer::{self, Tok};
use crate::source::Sources;
use crate::types::Ty;

/// One way the call may be written.
#[derive(Debug, PartialEq)]
pub struct Signature {
    /// As SG writes it: `int add(int a, int b)`.
    pub label: String,
    /// Where each parameter is written in the label, from its first byte to past its last; a
    /// `this` is not one, the call does not write it in the parentheses.
    pub parameters: Vec<(usize, usize)>,
    /// What its comment, or its row of the library, tells of it, as markdown.
    pub doc: String,
}

/// What is shown at the cursor.
#[derive(Debug, PartialEq)]
pub struct Help {
    pub signatures: Vec<Signature>,
    /// The signature shown first: the first with a parameter at the cursor.
    pub active_signature: usize,
    /// The number of the parameter being written: the commas of the call before the cursor.
    pub active_parameter: usize,
}

/// The `(` of a call the cursor at `at` is in, and before it: where the name called is written,
/// and how many commas of the call itself stand between the `(` and the cursor. `None` when the
/// innermost of what is open there is not the `(` of a call: a `[`, a `{`, or a `(` with no name in
/// front of it.
pub fn open_call(text: &str, at: usize) -> Option<(Span, usize)> {
    let at = at.min(text.len());
    let (tokens, _) = lexer::lex_all(&text[..at], Span::new(0, at), None);
    // What is open, the innermost last: the number of its token, and the commas in it.
    let mut open: Vec<(usize, usize)> = Vec::new();
    for (number, token) in tokens.iter().enumerate() {
        match token.tok {
            Tok::LParen | Tok::LBracket | Tok::LBrace => open.push((number, 0)),
            // `HashMap<string, int>()` as an argument: the commas between the types it holds
            // are not those of the call. A `<` that touches the name of a type opens them.
            Tok::Lt if opens_types(&tokens, number) => open.push((number, 0)),
            Tok::Gt if open.last().is_some_and(|(opened, _)| tokens[*opened].tok == Tok::Lt) => {
                open.pop();
            }
            Tok::RParen | Tok::RBracket | Tok::RBrace => {
                // The types of a type still being written end where what they are in does.
                while open.last().is_some_and(|(opened, _)| tokens[*opened].tok == Tok::Lt) {
                    open.pop();
                }
                open.pop();
            }
            Tok::Comma => {
                if let Some((_, commas)) = open.last_mut() {
                    *commas += 1;
                }
            }
            _ => {}
        }
    }
    // A text not closed before the cursor is one being written as an argument: the lexer passes
    // over the rest of its line, and what is open is what is open before it. Inside the types of
    // a type, `put(HashMap<string, `, the call is the one the type is written in.
    let (paren, commas) = *open.iter().rev().find(|(opened, _)| tokens[*opened].tok != Tok::Lt)?;
    let before = paren.checked_sub(1)?;
    // `larger<int>(`: the types of a call of a generic function stand between its name and
    // the `(`, which touch them (choice 2823).
    if tokens[before].tok == Tok::Gt && tokens[before].span.end == tokens[paren].span.start {
        let mut depth = 0usize;
        let opened = (0..=before).rev().find(|at| {
            match tokens[*at].tok {
                Tok::Gt => depth += 1,
                Tok::Lt => depth -= 1,
                _ => {}
            }
            depth == 0
        })?;
        let at = opened.checked_sub(1)?;
        let name = tokens.get(at)?;
        return (named(&tokens, at) && tokens[paren].tok == Tok::LParen && name.span.end == tokens[opened].span.start).then_some((name.span, commas));
    }
    let name = tokens.get(before)?;
    (named(&tokens, before) && tokens[paren].tok == Tok::LParen && name.span.end == tokens[paren].span.start).then_some((name.span, commas))
}

/// Whether the token at `at` is the name of what is called: a name, or a word of the language
/// after a dot, the name of a method there (choice 3647), `options.use(`.
fn named(tokens: &[lexer::Token], at: usize) -> bool {
    match &tokens[at].tok {
        Tok::Ident(_) => true,
        word => word.is_word() && at.checked_sub(1).is_some_and(|dot| tokens[dot].tok == Tok::Dot),
    }
}

/// Whether the `<` at `number` among the tokens opens the types a type holds, `List<`: it
/// touches a name that starts with a capital letter, as the name of a type does (a comparison is
/// written with spaces around it).
pub fn opens_types(tokens: &[lexer::Token], number: usize) -> bool {
    number.checked_sub(1).map(|before| &tokens[before]).is_some_and(|before| before.span.end == tokens[number].span.start && matches!(&before.tok, Tok::Ident(name) if name.starts_with(char::is_uppercase)))
}

/// Where each parameter is written in `label`, the declaration of `name` in it: what stands
/// between the `(` after the name and its `)`, apart at the commas of the parentheses themselves,
/// with a `this` left out. `None` when the label has no `(` after the name.
fn parameters(label: &str, name: &str) -> Option<Vec<(usize, usize)>> {
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    // The name, then the type parameters of a generic function (`larger<T>(`), then the `(`.
    let after_types = |at: usize| match label[at..].strip_prefix('<') {
        Some(rest) => rest.find('>').filter(|end| rest[..*end].chars().all(|c| is_word(c) || c == ',' || c == ' ')).map(|end| at + end + 2),
        None => Some(at),
    };
    let open = label.match_indices(name).map(|(at, _)| at).filter(|at| !label[..*at].ends_with(is_word)).filter_map(|at| after_types(at + name.len())).find(|at| label[*at..].starts_with('('))?;
    let mut found = Vec::new();
    let mut depth = 0;
    let mut from = open + 1;
    // The quote that closes the text the place is in, and whether it is in a default, where a `<`
    // opens no types.
    let mut quote = None;
    let mut default = false;
    let mut escaped = false;
    for (at, c) in label[open..].char_indices().map(|(at, c)| (open + at, c)) {
        if let Some(end) = quote {
            if c == end && !escaped {
                quote = None;
            }
            escaped = c == '\\' && !escaped;
            continue;
        }
        if depth == 1 && c == '=' {
            default = true;
        } else if depth == 1 && c == ',' {
            default = false;
        }
        match c {
            '"' | '\'' => quote = Some(c),
            '<' | '>' if default => {}
            '(' | '<' | '[' | '{' => depth += 1,
            ')' | '>' | ']' | '}' if depth > 1 => depth -= 1,
            ')' | ',' if depth == 1 => {
                let part = &label[from..at];
                let first = from + (part.len() - part.trim_start().len());
                let last = from + part.trim_end().len();
                let written = &label[first..last];
                if first < last && written != "this" && !written.ends_with(" this") && written != "..." {
                    found.push((first, last));
                }
                from = at + 1;
                if c == ')' {
                    return Some(found);
                }
            }
            _ => {}
        }
    }
    Some(found)
}

/// The ways a row of a page writes the member `name`: a row that lists several names, `nint?
/// indexOf(read this, read T item), bool contains(read this, read T item)`, gives the one of the
/// name.
fn ways_of_row(signature: &str, name: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut depth = 0;
    let mut from = 0;
    for (at, c) in signature.char_indices() {
        match c {
            '(' | '<' | '[' => depth += 1,
            ')' | '>' | ']' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(signature[from..at].trim());
                from = at + 1;
            }
            _ => {}
        }
    }
    parts.push(signature[from..].trim());
    let named: Vec<String> = parts.iter().filter(|part| parameters(part, name).is_some()).map(|part| part.to_string()).collect();
    if !named.is_empty() {
        return named;
    }
    // `T? tryAdd(T other), trySubtract`: a name alone is written as the one before it is.
    if let Some(alone) = parts.iter().position(|part| part.split(' ').next() == Some(name)) {
        let before = parts[..alone].iter().rev().find_map(|part| {
            let open = part.find('(')?;
            let start = part[..open].rfind([' ', '.']).map_or(0, |at| at + 1);
            Some(format!("{}{name}{}", &part[..start], &part[open..]))
        });
        if let Some(way) = before {
            return vec![way];
        }
    }
    // `U? tryToU()` of `tryToInt`: the type is in the name.
    if let ([part], Some((verb, to))) = (&parts[..], name.split_once("To")) {
        if let Some(gives) = part.strip_suffix(&format!(" {verb}ToU()")).and_then(|gives| gives.strip_prefix('U')) {
            let to = to.strip_prefix('C').map_or(to.to_lowercase(), |of_c| format!("C.{}", of_c.to_lowercase()));
            return vec![format!("{to}{gives} {name}()")];
        }
    }
    parts.into_iter().map(str::to_string).collect()
}

/// A way to write `name` as a call of it is written (choice 4405): without `public` and without its
/// `this`, which stands in front of the dot, and with the types known at the call in the place of
/// their names, `void add(string item)` of a `List<string>`.
fn as_called(way: &str, name: &str, known: &[(String, String)], doc: String) -> Signature {
    // What a `where` asks of a type that is known is no news at the call.
    let mut parts = way.strip_prefix("public ").unwrap_or(way).split(" where ");
    let mut label = with_types(parts.next().unwrap_or(""), known);
    for asked in parts.filter(|asked| !known.iter().any(|(name, _)| asked.split(' ').next() == Some(name))) {
        label.push_str(" where ");
        label.push_str(asked);
    }
    let this = ["(ref this", "(read this", "(this"].iter().find_map(|this| label.find(this).map(|at| (at + 1, at + this.len())));
    if let Some((start, end)) = this.filter(|(_, end)| label[*end..].starts_with([',', ')'])) {
        let end = end + if label[end..].starts_with(", ") { 2 } else { 0 };
        label.replace_range(start..end, "");
    }
    // A way that does not write the name (`U? tryToU()`) is read by the name it writes.
    let parameters = parameters(&label, name).or_else(|| parameters(&label, label.split('(').next().unwrap_or("").rsplit(' ').next().unwrap_or(""))).unwrap_or_default();
    Signature { label, parameters, doc }
}

/// `label` with each name of `known` that stands in it as a word of its own replaced by the type it
/// stands for.
fn with_types(label: &str, known: &[(String, String)]) -> String {
    if known.is_empty() {
        return label.to_string();
    }
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    let mut made = String::new();
    let mut rest = label;
    while let Some(start) = rest.find(is_word) {
        let end = rest[start..].find(|c| !is_word(c)).map_or(rest.len(), |at| start + at);
        made.push_str(&rest[..start]);
        match known.iter().find(|(name, _)| *name == rest[start..end]) {
            // `read T item` with `read string` for `T`, `T?` with `int?`.
            Some((_, ty)) => {
                made.push_str(if made.ends_with("read ") { ty.strip_prefix("read ").unwrap_or(ty) } else { ty });
                rest = &rest[end..];
                if ty.ends_with('?') {
                    rest = rest.strip_prefix('?').unwrap_or(rest);
                }
            }
            None => {
                made.push_str(&rest[start..end]);
                rest = &rest[end..];
            }
        }
    }
    made + rest
}

/// The types written between the `<` that touches `text` at `from` and its `>`, each as it is
/// written; none where there is no `<`.
fn types_written(text: &str, from: usize) -> Vec<String> {
    let mut found = Vec::new();
    let Some(inside) = text[from..].strip_prefix('<') else { return found };
    let mut depth = 0;
    let mut start = 0;
    for (at, c) in inside.char_indices() {
        match c {
            '(' | '<' | '[' => depth += 1,
            ',' | '>' if depth == 0 => {
                found.push(inside[start..at].trim().to_string());
                start = at + 1;
                if c == '>' {
                    return found;
                }
            }
            ')' | '>' | ']' => depth -= 1,
            '\n' => break,
            _ => {}
        }
    }
    Vec::new()
}

/// The type parameters of a struct or a union of the program, as its head writes them: `T` of
/// `struct Cursor<from source, T>`.
fn type_params(symbol: &Symbol, sources: &Sources) -> Vec<String> {
    let at = sources.files[symbol.file].start + symbol.name_span.end;
    types_written(&sources.text, at).into_iter().filter(|name| !name.contains(' ')).collect()
}

/// What stands in front of the dot of a call whose name is at `name`, `names` of `names.add(` and
/// of `names?.add(`; `None` for a call with no dot.
fn called_on(text: &str, name: Span) -> Option<&str> {
    text[..name.start].trim_end().strip_suffix('.').map(|front| front.strip_suffix('?').unwrap_or(front).trim_end())
}

/// Whether the items of what a call at `name` is called on are `ICopyable`, of a list, a set, an
/// array or a part of one; `None` where what they are is not known.
fn copies_items(index: &Index, known: &FileIndex, text: &str, name: Span) -> Option<bool> {
    let front = called_on(text, name)?;
    match behind(&crate::complete::type_before(index, known, front.len())?) {
        Ty::List(item) | Ty::Set(item) | Ty::Slice(item) | Ty::Array(item, _) => Some(crate::check::is_copyable_among(&index.copyable, item)),
        _ => None,
    }
}

/// What the names of types in the declaration of `target` stand for in a call whose name is at
/// `name`: the types of what it is called on, `string` for the `T` of a `List<string>`, and those
/// the call writes itself, `larger<int>(`.
fn types_known(index: &Index, known: &FileIndex, sources: &Sources, text: &str, name: Span, target: &Target, label: &str) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = Vec::new();
    let plain = |ty: &Ty| crate::source::plain(&ty.to_string());
    if let Some(front) = called_on(text, name) {
        let (owner, names): (&str, Vec<String>) = match target {
            Target::Symbol(id) => match index.symbols[*id].container.map(|owner| &index.symbols[owner]) {
                Some(owner) => ("", type_params(owner, sources)),
                None => ("", Vec::new()),
            },
            Target::Language(full) => {
                let owner = full.rsplit_once('.').map_or("", |(owner, _)| owner);
                let names: &[&str] = match owner {
                    "HashMap" => &["K", "V"],
                    "Result" => &["T", "E"],
                    "Task" | "Template" => &["R"],
                    _ => &["T"],
                };
                (owner, names.iter().map(|name| name.to_string()).collect())
            }
            Target::Module(_) => ("", Vec::new()),
        };
        // `List<int>.repeat(`, `Stack<int>.create(`: the types are written there.
        let written = front.ends_with('>').then(|| crate::complete::types_start(front)).flatten().map(|at| types_written(text, at));
        match (written, crate::complete::type_before(index, known, front.len())) {
            (Some(types), _) => found.extend(names.into_iter().zip(types)),
            (None, Some(ty)) => {
                found.extend(names.into_iter().zip(types_held(owner, &ty)));
                // `Self` of a method an interface writes, and the type itself.
                if let ty @ (Ty::Struct(_) | Ty::Enum(_)) = behind(&ty) {
                    found.push(("Self".to_string(), plain(ty)));
                }
            }
            // `int.parse(`, `Color.fromValue(`: the type itself is in front.
            (None, None) if matches!(owner, "number" | "struct" | "enum") => found.push(("T".to_string(), front[word_around(front, front.len()).0..].to_string())),
            (None, None) => {}
        }
        // `Color.fromValue(N value)`: the type of its numbers, which its head names, `enum Color : byte`.
        if owner == "enum" {
            let next = known.refs.partition_point(|each| each.span.start < front.len());
            let named = known.refs[..next].last().filter(|each| each.span.end == front.len());
            if let Some(numbers) = named.and_then(|named| index.symbol(&named.target)).filter(|symbol| symbol.kind == SymbolKind::Enum).and_then(|symbol| numbers_of(symbol, sources)) {
                found.push(("N".to_string(), numbers));
            }
        }
    }
    // The type parameters of the function itself, which hide those around it.
    let own = label.match_indices(&text[name.start..name.end]).map(|(at, called)| types_written(label, at + called.len())).find(|own| !own.is_empty()).unwrap_or_default();
    found.retain(|(name, _)| !own.contains(name));
    found.extend(own.into_iter().zip(types_written(text, name.end)));
    found
}

/// The type of the numbers of an enum of the program, as its head writes it: `byte` of
/// `enum Color : byte`.
fn numbers_of(symbol: &Symbol, sources: &Sources) -> Option<String> {
    let at = sources.files[symbol.file].start + symbol.name_span.end;
    let named = sources.text[at..].trim_start().strip_prefix(':')?.trim_start();
    let end = named.find(|c: char| !(c.is_alphanumeric() || c == '_')).unwrap_or(named.len());
    Some(named[..end].to_string())
}

/// The value behind what lends it, owns it or may be `null`.
fn behind(ty: &Ty) -> &Ty {
    match ty {
        Ty::Nullable(inner) | Ty::Ptr(inner) | Ty::Shared(inner, _) | Ty::Locked(inner) => behind(inner),
        _ if ty.is_borrow() => behind(ty.strip_borrow()),
        _ => ty,
    }
}

/// The types a value of `ty` holds, in the order the page of `owner` names them: `string` of a
/// `List<string>`; the type itself where the rows are of every number, struct or value.
fn types_held(owner: &str, ty: &Ty) -> Vec<String> {
    let plain = |ty: &Ty| crate::source::plain(&ty.to_string());
    let ty = ty.strip_borrow();
    match (owner, ty) {
        ("T", _) => vec![plain(ty)],
        ("T?", Ty::Nullable(inner)) | ("shared", Ty::Shared(inner, _)) => vec![plain(inner)],
        ("number" | "struct" | "enum" | "type parameter", _) => vec![plain(behind(ty))],
        _ => match behind(ty) {
            Ty::List(item) | Ty::Set(item) | Ty::Slice(item) | Ty::Array(item, _) | Ty::Channel(item) | Ty::Sender(item) | Ty::Atomic(item) | Ty::Task(item) | Ty::Template(item) => vec![plain(item)],
            Ty::Map(key, value) | Ty::Result(key, value) => vec![plain(key), plain(value)],
            Ty::Struct(_) | Ty::Enum(_) => {
                let named = plain(behind(ty));
                types_written(&named, named.find('<').unwrap_or(named.len()))
            }
            _ => Vec::new(),
        },
    }
}

/// The signatures of the member `full` of a type of the language's own, `List.add`, from the rows
/// of its page (choice 2480), each way once. `known`: what the names of types in a way stand for.
/// `copies`: whether the items of what it is called on are `ICopyable`, where that is known; a way
/// that asks it of items that are not is no way to call it there, and is left out (choice 4541).
fn of_language(full: &str, known: impl Fn(&str) -> Vec<(String, String)>, copies: Option<bool>) -> Vec<Signature> {
    // A function of the language's own is a row of no type (choice 2544).
    let (owner, name) = full.rsplit_once('.').unwrap_or(("", full));
    let mut found: Vec<Signature> = Vec::new();
    // An array and a slice list by name alone what they have as a `List` has it, so its rows tell
    // the parameters.
    let as_list = |row: &help::Member| matches!(owner, "T[N]" | "T[]") && !row.signature.contains(&format!("{name}(")) && !help::member("List", name).is_empty();
    for row in help::member(owner, name).into_iter().flat_map(|row| if as_list(&row) { help::member("List", name) } else { vec![row] }) {
        let told = crate::lsp::markdown_text(row.summary);
        let link = crate::lsp::library_link(owner, row.address);
        for way in ways_of_row(row.signature, name) {
            if copies == Some(false) && way.split(" where ").skip(1).any(|asked| asked.strip_prefix("T : ").is_some_and(|of| of.split(", ").any(|each| each == "ICopyable"))) {
                continue;
            }
            let signature = as_called(&way, name, &known(&way), format!("{told}\n\n{link}"));
            if !found.iter().any(|each| each.label == signature.label) {
                found.push(signature);
            }
        }
    }
    found
}

/// A type made by its name, `Size(3, 4)` and `Stack<int>(10)`: the parameters of its `create`, after
/// the name as the call writes it. `None` for one that has no `create`.
fn made_by_name(index: &Index, sources: &Sources, text: &str, name: Span, id: usize) -> Option<Signature> {
    let named = &index.symbols[id];
    let ty = named.ty.as_ref().filter(|_| named.kind == SymbolKind::Alias);
    let owner = ty.map_or(Some(id), |ty| index.owner_symbol(ty))?;
    let (at, create) = index.symbols.iter().enumerate().find(|(_, symbol)| symbol.container == Some(owner) && symbol.kind == SymbolKind::Method && symbol.is_static && symbol.name == "create")?;
    let label = crate::source::plain(&create.shown);
    let from = label.find("create(")? + "create".len();
    let types = match ty {
        Some(ty) => types_held("", ty),
        None => types_written(text, name.end),
    };
    let known: Vec<(String, String)> = type_params(&index.symbols[owner], sources).into_iter().zip(types).collect();
    let called = &text[name.start..name.end];
    let after = text[name.end..].find('(').map_or("", |paren| &text[name.end..name.end + paren]);
    let told = if create.doc.is_empty() { &index.symbols[owner].doc } else { &index.symbols[at].doc };
    let mut signature = as_called(&format!("{called}{}", &label[from..]), called, &known, crate::lsp::markdown_text(told));
    signature.label.insert_str(called.len(), after);
    signature.parameters.iter_mut().for_each(|(start, end)| (*start, *end) = (*start + after.len(), *end + after.len()));
    Some(signature)
}

/// The code after the cursor at `at`: the rest of its line, or, when the line ends there, the
/// next line when it is written further in than the line of the call's name at `name`, as the
/// call goes on there, or is its `)`. `None` when nothing of the call follows.
fn after_cursor(text: &str, at: usize, name: usize) -> Option<&str> {
    let line_end = text[at..].find('\n').map_or(text.len(), |found| at + found);
    let rest = text[at..line_end].trim();
    if !rest.is_empty() {
        return Some(rest);
    }
    let line_start = text[..name].rfind('\n').map_or(0, |found| found + 1);
    let line = text[line_start..].lines().next().unwrap_or("");
    let indent = |line: &str| line.len() - line.trim_start().len();
    let below = text[line_end..].lines().find(|line| !line.trim().is_empty())?;
    (indent(below) > indent(line) || below.trim_start().starts_with(')')).then_some(below.trim_start())
}

/// What is shown for the call the cursor at `at` is in, in the file `path` of the program at
/// `root`; the arguments are those of `complete::offered`. `None` where the cursor is in no call,
/// or in one of something with no parameters to show.
pub fn at_cursor(root: &Path, every: bool, texts: HashMap<PathBuf, String>, path: &Path, read: &Path, at: usize, cache: &[PathBuf]) -> Option<Help> {
    let text = texts.get(path)?;
    let at = at.min(text.len());
    let (name, commas) = open_call(text, at)?;
    // The word the cursor is in is put away for `HOLE`, as for completion; one that starts at the
    // cursor is an argument written, and stays. Where there is no word, `HOLE` fills the empty
    // place of an argument, or is put as an argument of its own in front of the one written
    // there. The checker reads first the argument it is in (choice 2527), also of a call around
    // it that is refused, and notes what it calls.
    let (start, end) = word_around(text, at);
    let (start, end) = if start == at { (at, at) } else { (start, end) };
    let before_argument = format!("{HOLE}, ");
    // What follows with an operator of its own, `|| last == 0)` on the line below, goes on from
    // the argument.
    let put = match (start == end, after_cursor(text, at, name.start)) {
        (false, _) | (true, None) => HOLE,
        (true, Some(rest)) if rest.starts_with([',', ')', '/']) || crate::complete::goes_on_from(rest) => HOLE,
        (true, _) => before_argument.as_str(),
    };
    let Holed { index, file, text: checked, sources, .. } = holed(root, every, texts, path, read, (start, end, put), cache)?;
    let known = index.files.get(file)?;
    let called = known.refs.iter().find(|each| each.span == name)?;
    let signatures = match &called.target {
        Target::Symbol(id) => {
            let symbol = &index.symbols[*id];
            // The name of a function being declared is not a call.
            if symbol.file == file && symbol.name_span == name {
                return None;
            }
            match symbol.kind {
                SymbolKind::Function | SymbolKind::Method | SymbolKind::Variant => {
                    let label = crate::source::plain(&symbol.shown);
                    parameters(&label, &symbol.name)?;
                    let types = types_known(&index, known, &sources, &checked, name, &called.target, &label);
                    vec![as_called(&label, &symbol.name, &types, crate::lsp::markdown_text(&symbol.doc))]
                }
                SymbolKind::Struct | SymbolKind::Alias => vec![made_by_name(&index, &sources, &checked, name, *id)?],
                _ => return None,
            }
        }
        Target::Language(full) => of_language(full, |way| types_known(&index, known, &sources, &checked, name, &called.target, way), copies_items(&index, known, &checked, name)),
        Target::Module(_) => Vec::new(),
    };
    if signatures.is_empty() {
        return None;
    }
    let active_signature = signatures.iter().position(|each| each.parameters.len() > commas).unwrap_or(0);
    Some(Help { signatures, active_signature, active_parameter: commas })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call_at(text: &str) -> Option<(String, usize)> {
        let at = text.find('|').expect("a cursor");
        let text = text.replace('|', "");
        open_call(&text, at).map(|(span, commas)| (text[span.start..span.end].to_string(), commas))
    }

    #[test]
    fn finds_the_call_the_cursor_is_in() {
        assert_eq!(call_at("var a = add(|"), Some(("add".to_string(), 0)));
        assert_eq!(call_at("var a = add(1, |"), Some(("add".to_string(), 1)));
        assert_eq!(call_at("var a = add(1, |)"), Some(("add".to_string(), 1)));
        assert_eq!(call_at("var a = add(f(1, 2), |"), Some(("add".to_string(), 1)));
        assert_eq!(call_at("var a = add(f(1, |"), Some(("f".to_string(), 1)));
        assert_eq!(call_at("var a = add(\"a, b\", [1, 2], x|"), Some(("add".to_string(), 2)));
        assert_eq!(call_at("p.move(1,\n    2, |"), Some(("move".to_string(), 2)));
        assert_eq!(call_at("var a = add(1, 2)|"), None);
        assert_eq!(call_at("var a = xs[f(1)|"), None);
        assert_eq!(call_at("var a = (1 + |"), None);
        assert_eq!(call_at("if (a|"), None);
        assert_eq!(call_at("var p = make(Point { x = 1, |"), None);
        assert_eq!(call_at("print(\"a, (|"), Some(("print".to_string(), 0)));
        assert_eq!(call_at("print(\"a, (\", |"), Some(("print".to_string(), 1)));
        assert_eq!(call_at("add (1, |"), None);
        assert_eq!(call_at("add(1) // f(|"), None);
        // The commas between the types a type holds are not those of the call.
        assert_eq!(call_at("put(HashMap<string, |"), Some(("put".to_string(), 0)));
        assert_eq!(call_at("put(1, HashMap<string, List<int>>(), |"), Some(("put".to_string(), 2)));
        assert_eq!(call_at("put(HashMap<string, List<int>>(|"), Some(("HashMap".to_string(), 0)));
        assert_eq!(call_at("put(Limit < low, |"), Some(("put".to_string(), 1)));
        assert_eq!(call_at("var seen = HashMap<string, |"), None);
    }

    #[test]
    fn finds_the_parameters_in_a_line() {
        let shown = |label: &str, name: &str| parameters(label, name).map(|found| found.iter().map(|(start, end)| label[*start..*end].to_string()).collect::<Vec<_>>());
        assert_eq!(shown("int add(int a, int b)", "add"), Some(vec!["int a".to_string(), "int b".to_string()]));
        assert_eq!(shown("int sum(read this)", "sum"), Some(vec![]));
        assert_eq!(shown("void sortBy(ref this, Func<read T, read T, int> f)", "sortBy"), Some(vec!["Func<read T, read T, int> f".to_string()]));
        assert_eq!(shown("Shape.Circle(int radius)", "Circle"), Some(vec!["int radius".to_string()]));
        assert_eq!(shown("List<T> List<T>.repeat(T item, nint count)", "repeat"), Some(vec!["T item".to_string(), "nint count".to_string()]));
        assert_eq!(shown("void main()", "main"), Some(vec![]));
        assert_eq!(shown("int x", "x"), None);
        assert_eq!(ways_of_row("nint? indexOf(read this, read T item), bool contains(read this, read T item)", "contains"), ["bool contains(read this, read T item)"]);
        assert_eq!(ways_of_row("U? tryToU()", "tryToInt"), ["int? tryToInt()"]);
        assert_eq!(ways_of_row("U wrappingToU()", "wrappingToCULong"), ["C.ulong wrappingToCULong()"]);
        assert_eq!(ways_of_row("T? tryAdd(T other), trySubtract, tryMultiply", "tryMultiply"), ["T? tryMultiply(T other)"]);
        assert_eq!(ways_of_row("byte toAsciiUpper(), toAsciiLower on a byte", "toAsciiLower"), ["byte toAsciiLower()"]);
        // A default holds what it holds: its `,` and its `<` are not those of the parameters.
        assert_eq!(shown("void open(Size size = Size { a = 1, b = 2 }, string by = \"a, b)\", bool low = 1 < 2, List<int> xs)", "open").map(|found| found.len()), Some(4));
    }
}
