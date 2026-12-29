//! The fields a value of a struct leaves out, as an editor writes them when it is asked to
//! (choice 4540): `Point { }` becomes `Point { x = , y = }`, each field with its value still to be
//! written.

use crate::complete::{names_a_body, tokens_about};
use crate::diag::Span;
use crate::index::{Index, Symbol, SymbolKind, Target};
use crate::lexer::{Tok, Token};
use crate::source::Sources;

/// What writes the fields a value of a struct leaves out.
#[derive(Debug, PartialEq)]
pub struct Fill {
    /// The name of the struct, as the value writes it.
    pub name: String,
    /// The braces of the value, from its `{` to its `}`.
    pub braces: Span,
    /// The fields it writes, in the order the struct declares them.
    pub fields: Vec<String>,
    /// What is written in place of what, in the file: nothing but spaces is taken away.
    pub edits: Vec<(Span, String)>,
}

/// The braces of a value around the byte `at`: the place among `tokens` of the name in front of
/// them, of the `{` and of its `}`. The byte is between the braces and in no other bracket inside
/// them, or in the name.
fn braces_around(tokens: &[Token], at: usize) -> Option<(usize, usize, usize)> {
    // The name the cursor is in, with a `{` after it or after its types: `Pair<int, string> {`.
    let named_here = || {
        let here = tokens.iter().position(|token| matches!(token.tok, Tok::Ident(_)) && token.span.start <= at && at <= token.span.end)?;
        let mut next = here + 1;
        // In the name of its module: `tools.Box {`.
        while tokens.get(next)?.tok == Tok::Dot && matches!(tokens.get(next + 1)?.tok, Tok::Ident(_)) {
            next += 2;
        }
        if tokens.get(next)?.tok == Tok::Lt {
            let mut depth = 0;
            loop {
                match tokens.get(next)?.tok {
                    Tok::Lt => depth += 1,
                    Tok::Gt => depth -= 1,
                    Tok::Newline | Tok::LBrace | Tok::RBrace | Tok::Eof => return None,
                    _ => {}
                }
                next += 1;
                if depth == 0 {
                    break;
                }
            }
        }
        (tokens.get(next)?.tok == Tok::LBrace).then_some(next)
    };
    let inside = || {
        let next = tokens.partition_point(|token| token.span.start < at);
        let mut depth = 0;
        for (place, token) in tokens[..next].iter().enumerate().rev() {
            match token.tok {
                Tok::RBrace | Tok::RParen | Tok::RBracket => depth += 1,
                Tok::LBrace | Tok::LParen | Tok::LBracket if depth > 0 => depth -= 1,
                Tok::LBrace => return Some(place),
                Tok::LParen | Tok::LBracket => return None,
                _ => {}
            }
        }
        None
    };
    let open = named_here().or_else(inside)?;
    let mut depth = 0;
    let mut close = None;
    for (place, token) in tokens.iter().enumerate().skip(open + 1) {
        match token.tok {
            Tok::LBrace | Tok::LParen | Tok::LBracket => depth += 1,
            Tok::RBrace | Tok::RParen | Tok::RBracket if depth > 0 => depth -= 1,
            Tok::RBrace => {
                close = Some(place);
                break;
            }
            Tok::RParen | Tok::RBracket => return None,
            _ => {}
        }
    }
    let mut named = open.checked_sub(1)?;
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
    matches!(tokens[named].tok, Tok::Ident(_)).then_some((named, open, close?))
}

/// The white space a line starts with.
fn indent_of(text: &str, at: usize) -> &str {
    let line = &text[text[..at].rfind('\n').map_or(0, |end| end + 1)..];
    &line[..line.len() - line.trim_start_matches([' ', '\t']).len()]
}

/// The struct or alias called `name` a file of the module `module` means, told by the name alone:
/// the one of its own module, or else the one public type of that name of another; with `path`
/// written in front of it, `tools.Box`, the one of the module of that name. `None` when two are
/// meant as well.
fn type_named(index: &Index, module: &str, name: &str, path: String) -> Option<usize> {
    let of = |symbol: &Symbol| index.files.get(symbol.file).map_or("", |file| file.module.as_str());
    let types = || index.symbols.iter().enumerate().filter(|(_, symbol)| matches!(symbol.kind, SymbolKind::Struct | SymbolKind::Alias) && symbol.container.is_none() && symbol.name == name);
    let one = |found: Vec<usize>| match found.as_slice() {
        [id] => Some(*id),
        _ => None,
    };
    if !path.is_empty() {
        return one(types().filter(|(_, symbol)| symbol.public && (of(symbol) == path || of(symbol).strip_suffix(path.as_str()).is_some_and(|front| front.ends_with('.')))).map(|(id, _)| id).collect());
    }
    let own: Vec<usize> = types().filter(|(_, symbol)| of(symbol) == module).map(|(id, _)| id).collect();
    match own.is_empty() {
        true => one(types().filter(|(_, symbol)| symbol.public).map(|(id, _)| id).collect()),
        false => one(own),
    }
}

/// What writes the fields the value of a struct around the byte `at` of the file `file` leaves
/// out, after those it writes: every one a value written there may give, which is every field of
/// the struct where it is built field by field. `None` where no such value is, where it leaves
/// none out, of a union of fields, which is built with one, and after `with`, which changes a few.
pub fn fields_left(index: &Index, sources: &Sources, file: usize, at: usize) -> Option<Fill> {
    let read = sources.files.get(file)?;
    let text = &sources.text[read.start..read.end];
    let tokens = tokens_about(text, at);
    let (named, open, close) = braces_around(&tokens, at)?;
    // `if shape is Circle {`: the braces of a block.
    let mut before = named;
    while before >= 2 && tokens[before - 1].tok == Tok::Dot && matches!(tokens[before - 2].tok, Tok::Ident(_)) {
        before -= 2;
    }
    if before.checked_sub(1).is_some_and(|before| tokens[before].tok == Tok::Is) || names_a_body(text, &tokens, named) {
        return None;
    }
    let name = tokens[named].span;
    let module = index.files.get(file)?.module.as_str();
    let id = match index.ref_at(file, name.start).filter(|named| named.span == name) {
        Some(named) => match named.target {
            Target::Symbol(id) if !named.declares => id,
            _ => return None,
        },
        // Where the check did not come, after a mistake of the body: the type of that name.
        None => type_named(index, module, &text[name.start..name.end], (before..named).step_by(2).map(|part| text[tokens[part].span.start..tokens[part].span.end].to_string()).collect::<Vec<_>>().join("."))?,
    };
    let owner = match (&index.symbols[id].kind, &index.symbols[id].ty) {
        (SymbolKind::Struct, _) => id,
        (SymbolKind::Alias, Some(ty)) => index.owner_symbol(ty).filter(|owner| index.symbols[*owner].kind == SymbolKind::Struct)?,
        _ => return None,
    };
    let declared = &sources.text[sources.files.get(index.symbols[owner].file)?.start..][..index.symbols[owner].name_span.start];
    if declared.trim_end().ends_with("union") {
        return None;
    }
    // The fields written between the braces, and the last word there.
    let mut written = Vec::new();
    let mut depth = 0;
    for place in open + 1..close {
        match tokens[place].tok {
            Tok::LBrace | Tok::LParen | Tok::LBracket => depth += 1,
            Tok::RBrace | Tok::RParen | Tok::RBracket => depth -= 1,
            // The name of a field may be a word of the language: `read = true`.
            Tok::Assign if depth == 0 => written.push(&text[tokens[place - 1].span.start..tokens[place - 1].span.end]),
            _ => {}
        }
    }
    let seen = |symbol: &Symbol| symbol.public || index.files.get(symbol.file).is_some_and(|of| of.module == module);
    let mut fields: Vec<&Symbol> = index.symbols.iter().filter(|symbol| symbol.kind == SymbolKind::Field && symbol.container == Some(owner)).collect();
    // A struct with a field that is not seen from here is not built field by field here.
    if !fields.iter().all(|field| seen(field)) {
        return None;
    }
    fields.sort_by_key(|field| field.name_span.start);
    let left: Vec<String> = fields.iter().filter(|field| !written.contains(&field.name.as_str())).map(|field| field.name.clone()).collect();
    if left.is_empty() {
        return None;
    }
    let last = (open..close).rev().find(|place| tokens[*place].tok != Tok::Newline)?;
    let (after, until) = (tokens[last].span.end, tokens[close].span.start);
    // A `,` after the last value written, unless one is there.
    let comma = last != open && tokens[last].tok != Tok::Comma;
    let trailing = tokens[last].tok == Tok::Comma;
    let mut edits = Vec::new();
    let comma = match (comma, &tokens[last].tok) {
        // `x = `, a value still to be written: the `,` stands apart from the `=`.
        (true, Tok::Assign) => " ,",
        (true, _) => ",",
        (false, _) => "",
    };
    let here = |at: usize| Span::new(at, at);
    match text[tokens[open].span.end..until].contains('\n') {
        // On one line: `Point { x = 1, y = , z = }`, with one space in front of the `}`.
        false => edits.push((Span::new(after, until), format!("{comma} {} = ", left.join(" = , ")))),
        // A field on each line, as far right as the first one written, or four spaces in.
        true => {
            let first = (open + 1..close).find(|place| tokens[*place].tok != Tok::Newline);
            let indent = match first {
                Some(first) if text[tokens[open].span.end..tokens[first].span.start].contains('\n') => indent_of(text, tokens[first].span.start).to_string(),
                _ => format!("{}    ", indent_of(text, tokens[open].span.start)),
            };
            let lines = left.iter().map(|field| format!("\n{indent}{field} =")).collect::<Vec<_>>().join(" ,");
            // The value that was the last one had a `,` after it: the one that is now has too.
            let lines = if trailing { format!("{lines} ,") } else { lines };
            match text[after..until].find('\n').map(|end| after + end) {
                // What is written after the last value on its line, a comment, stays on that line.
                Some(line_end) if !text[after..line_end].trim().is_empty() => {
                    if !comma.is_empty() {
                        edits.push((here(after), comma.to_string()));
                    }
                    edits.push((here(line_end), lines));
                }
                Some(_) => edits.push((here(after), format!("{comma}{lines}"))),
                // The `}` is on the line of the last value: one space in front of it.
                None => edits.push((Span::new(after, until), format!("{comma}{lines} "))),
            }
        }
    }
    Some(Fill { name: text[name.start..name.end].to_string(), braces: Span::new(tokens[open].span.start, tokens[close].span.end), fields: left, edits })
}
