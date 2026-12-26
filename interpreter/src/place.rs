//! What kind of place a name is written in (choice 4406): where a value goes, where a type does,
//! where a statement starts, and so on, so that the editor offers there what may stand there and
//! nothing else.
//!
//! It is told from the words in front of the place alone, so also in a line that does not read
//! yet, and is a set: `(` after an operator opens a value or a cast, and both are offered. A place
//! this does not know is `ANYWHERE`, where everything is offered: a name that is hidden where it
//! may be written is worse than one too many.

use crate::diag::Span;
use crate::lexer::{self, Part, Tok, Token};

/// A value: after a `=`, an operator or `return`, in the arguments of a call.
pub(crate) const VALUE: u32 = 1;
/// A type: of a parameter, between `<` and `>`, in the parentheses of a cast.
pub(crate) const TYPE: u32 = 1 << 1;
/// The start of a statement.
pub(crate) const STATEMENT: u32 = 1 << 2;
/// The start of a declaration of the file.
pub(crate) const TOP: u32 = 1 << 3;
/// The start of a field or a method, in the body of a type.
pub(crate) const MEMBER: u32 = 1 << 4;
/// A pattern: of an arm of a `match`, after `is`.
pub(crate) const PATTERN: u32 = 1 << 5;
/// The start of an arm of a `select`.
pub(crate) const SELECT: u32 = 1 << 6;
/// After a value, where only a word that goes on from it is written: `is`, `with`.
pub(crate) const OPERAND: u32 = 1 << 7;
/// What leaves the block may stand in place of a value: after `??`, `=>` or `:`.
pub(crate) const LEAVE: u32 = 1 << 8;
/// After `await`: a statement that waits, `await lock`.
pub(crate) const AWAITED: u32 = 1 << 9;
/// After `shared`, `weak` or `static`: `locked`, `checked`.
pub(crate) const KEPT: u32 = 1 << 10;
/// Right after `is`: `not`.
pub(crate) const NOT: u32 = 1 << 11;
/// Right after `else`: `if`.
pub(crate) const ELSE: u32 = 1 << 12;
/// Right after `const`: `assert`.
pub(crate) const CONST: u32 = 1 << 13;
/// In the first parameter of a method: `this`.
pub(crate) const THIS: u32 = 1 << 15;
/// After the names of a `for`: `in`.
pub(crate) const IN: u32 = 1 << 16;
/// After what a `lock` or an arm of a `select` takes, what a `read` opens, and the name of a field: `as`.
pub(crate) const AS: u32 = 1 << 17;
/// After the same, and after a pattern: `when`.
pub(crate) const WHEN: u32 = 1 << 18;
/// After a pattern: `or`.
pub(crate) const JOINED: u32 = 1 << 19;
/// After the head of a declaration: `where`, `from`.
pub(crate) const HEAD: u32 = 1 << 20;
/// After the `}` of an `if` or a `lock`: `else`, `cancelled`.
pub(crate) const CLOSED: u32 = 1 << 21;
/// First among the type parameters of a struct: `from`.
pub(crate) const SOURCE: u32 = 1 << 22;
/// A place this does not know.
pub(crate) const ANYWHERE: u32 = u32::MAX;

/// Where a type is written by its name: in front of a value too, `Point {`, `int.parse`.
pub(crate) const OF_TYPES: u32 = VALUE | TYPE | STATEMENT | TOP | MEMBER | SELECT;
/// Where an interface is: where only a value is written, none is.
pub(crate) const OF_INTERFACES: u32 = TYPE | STATEMENT | TOP | MEMBER;
/// Where a variable or a function is.
pub(crate) const OF_VALUES: u32 = VALUE | STATEMENT | SELECT;

/// A place: what may stand there, and in a pattern, where what it is matched against ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Place {
    pub(crate) may: u32,
    pub(crate) matched: Option<usize>,
    /// Whether it is in the body of a type, where `Self` names it.
    pub(crate) in_type: bool,
}

/// Where a word of the language may stand: a keyword, a name of a type of its own that is written
/// in lower case, or a function of the language.
pub(crate) fn of_word(word: &str) -> u32 {
    match word {
        "alias" | "distinct" | "enum" | "struct" | "union" | "interface" | "flags" | "open" | "packed" | "export" | "extern" | "use" | "test" => TOP,
        "public" | "align" => TOP | MEMBER,
        "readonly" | "skip" => MEMBER,
        "async" => TOP | MEMBER | VALUE | TYPE,
        "static" | "const" | "yield" => TOP | MEMBER | STATEMENT,
        "assert" => STATEMENT | CONST,
        "is" | "with" => OPERAND,
        "in" => IN,
        "as" => AS,
        "when" => WHEN,
        "or" => JOINED,
        "where" => HEAD,
        "from" => HEAD | SOURCE,
        "else" => CLOSED,
        "cancelled" => CLOSED | SELECT,
        "ended" => SELECT,
        "not" => NOT,
        "return" | "break" | "continue" | "panic" | "exit" | "notImplemented" => STATEMENT | LEAVE,
        "while" | "swap" | "print" | "printError" => STATEMENT,
        "var" => STATEMENT | PATTERN,
        "if" => STATEMENT | ELSE,
        "for" | "lock" => STATEMENT | AWAITED,
        "match" | "select" | "try" | "await" | "unsafe" => STATEMENT | VALUE,
        "new" | "same" | "share" | "embed" => VALUE,
        "true" | "false" | "null" | "Ok" | "Error" => VALUE | PATTERN,
        "Stdin" | "Stdout" | "Stderr" => OF_TYPES,
        "read" | "ref" => VALUE | TYPE | STATEMENT | MEMBER | TOP,
        "weak" | "atomic" | "vector" => VALUE | TYPE | STATEMENT | MEMBER | TOP,
        "raw" => TYPE | STATEMENT | MEMBER | TOP,
        // `shared Node[2] { ... }`: an array of owners.
        "shared" => VALUE | TYPE | STATEMENT | MEMBER | TOP,
        "locked" | "checked" => KEPT,
        "void" => TYPE | MEMBER | TOP,
        _ => OF_TYPES,
    }
}

/// What a `(`, a `[`, a `{` or a `<` opened, and what is around all of them.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Opened {
    /// The file itself.
    File,
    /// The code of a `{...}` of a text.
    Code,
    /// The parameters of a declaration, `void draw(`, or the values of a variant.
    Parameters { first_of_method: bool },
    /// The arguments of a call, the place of an item, a count, the items of a value.
    Values,
    /// The parentheses of a value, a cast or the parameters of a lambda.
    Group,
    /// What a variant carries, in a pattern.
    Pattern,
    /// The types of a type, `HashMap<`; of a name that may be a value, `make<`, either.
    Types { surely: bool },
    /// The type parameters of a struct, `struct Cursor<from source, T>`.
    Declared,
    /// A block of statements; one that gives a value ends with it, `Ok(n) => { ... n }`.
    Block { gives: bool },
    /// The body of a type.
    Body,
    /// What an `extern` declares.
    Extern,
    /// The arms of a `match`, and where what is matched ends.
    Match(usize),
    Select,
}

/// What is open where the reading has come to.
#[derive(Clone, Copy)]
struct Open {
    what: Opened,
    /// Where the statement or the item it has come to starts, by the number of its token.
    start: usize,
    /// Whether an `=`, a `=>` or a `when` is written since: what follows is a value.
    valued: bool,
}

/// The place of `hole`, a name written in `text`.
pub(crate) fn at(text: &str, hole: usize) -> Place {
    let (tokens, _) = lexer::lex_all(text, Span::new(0, text.len()), None);
    match around(text, tokens, hole) {
        Some((tokens, what)) => read(&tokens, hole, what, text),
        None => Place { may: ANYWHERE, matched: None, in_type: true },
    }
}

/// The tokens `hole` is among: those of the file, or of the code of a `{...}` of a text.
fn around(text: &str, mut tokens: Vec<Token>, hole: usize) -> Option<(Vec<Token>, Opened)> {
    let mut what = Opened::File;
    loop {
        let token = tokens.iter().find(|token| token.span.start <= hole && hole < token.span.end)?;
        let Tok::Interp(parts) = &token.tok else { return Some((tokens, what)) };
        let code = parts.iter().find_map(|part| match part {
            Part::Code(span, _) if span.start <= hole && hole < span.end => Some(*span),
            _ => None,
        })?;
        tokens = lexer::lex_all(text, code, None).0;
        what = Opened::Code;
    }
}

/// Reads the tokens up to `hole`, keeping what is open, and says what the place is.
fn read(tokens: &[Token], hole: usize, what: Opened, text: &str) -> Place {
    let mut open = vec![Open { what, start: 0, valued: false }];
    let end = tokens.partition_point(|token| token.span.start < hole);
    // A `<` that opened types is closed by its `>`, or was an operator after all.
    let leave_types = |open: &mut Vec<Open>| {
        while matches!(open.last(), Some(Open { what: Opened::Types { .. } | Opened::Declared, .. })) {
            open.pop();
        }
    };
    // `alias Tags = HashSet<string>`, `alias Box = int*`: a declaration whose line ends with the
    // sign of a type ends there, and the lexer takes such a sign for an operator.
    let ends_line = |open: &Open, at: usize| {
        let Some(last) = at.checked_sub(1).map(|last| &tokens[last]) else { return false };
        matches!(last.tok, Tok::Gt | Tok::Star | Tok::Question)
            && matches!(open.what, Opened::File | Opened::Body | Opened::Extern)
            && (!open.valued || names_a_type(&tokens[open.start..at]))
            && text[last.span.end..tokens.get(at).map_or(text.len(), |next| next.span.start)].contains('\n')
    };
    for at in 0..=end {
        let last = open.len() - 1;
        if ends_line(&open[last], at) {
            open[last] = Open { start: at, valued: false, ..open[last] };
        }
        if at == end {
            break;
        }
        let token = &tokens[at];
        let here = open[last];
        let opened = match &token.tok {
            Tok::LParen => Some(parenthesis(&tokens[here.start..at], here, token.span.start)),
            Tok::LBracket => Some(Opened::Values),
            Tok::LBrace => Some(brace(&tokens[here.start..at], here)),
            Tok::Lt => types(&tokens[here.start..at], here, token.span.start),
            Tok::RParen | Tok::RBracket | Tok::RBrace => {
                leave_types(&mut open);
                if open.len() > 1 {
                    open.pop();
                }
                None
            }
            Tok::Gt => {
                if matches!(here.what, Opened::Types { .. } | Opened::Declared) {
                    open.pop();
                }
                None
            }
            // The `where` of a head goes on from the line above it.
            Tok::Newline if tokens.get(at + 1).and_then(word) == Some("where") => None,
            Tok::Newline => {
                leave_types(&mut open);
                let last = open.len() - 1;
                if !matches!(open[last].what, Opened::Group | Opened::Parameters { .. } | Opened::Pattern) {
                    open[last] = Open { start: at + 1, valued: false, ..open[last] };
                }
                None
            }
            Tok::Comma => {
                let what = match here.what {
                    Opened::Parameters { .. } => Opened::Parameters { first_of_method: false },
                    what => what,
                };
                if !matches!(what, Opened::File | Opened::Code | Opened::Block { .. } | Opened::Body | Opened::Extern | Opened::Match(_) | Opened::Select) {
                    open[last] = Open { what, start: at + 1, valued: false };
                }
                None
            }
            Tok::Assign | Tok::FatArrow => {
                open[last].valued = true;
                None
            }
            Tok::Ident(name) if name == "when" => {
                open[last].valued = true;
                None
            }
            _ => None,
        };
        if let Some(what) = opened {
            open.push(Open { what, start: at + 1, valued: false });
        }
    }
    let here = open[open.len() - 1];
    let (mut may, of_is) = before(&tokens[here.start..end], here);
    // At the margin a declaration starts, also below a block that is not closed yet.
    if here.start == end && (hole == 0 || text[..hole].ends_with('\n')) {
        may |= TOP;
    }
    // Below a head whose body is still to come, `where T : IShape` on a line of its own.
    if here.start == end && matches!(here.what, Opened::File | Opened::Body) && !text[..hole].ends_with('\n') && end > 0 && tokens[end - 1].tok == Tok::Newline && line_declares(&tokens[..end - 1], text) {
        may |= HEAD;
    }
    let of_match = match here.what {
        Opened::Match(end) => Some(end),
        _ => None,
    };
    let in_type = open.iter().any(|open| open.what == Opened::Body);
    Place { may, in_type, matched: of_is.or(of_match).filter(|_| may != ANYWHERE && may & PATTERN != 0) }
}

/// What a new statement or item in what is open may be.
fn starts(what: Opened) -> u32 {
    match what {
        Opened::File | Opened::Extern => TOP,
        Opened::Code | Opened::Values => VALUE,
        Opened::Parameters { first_of_method } => TYPE | if first_of_method { THIS } else { 0 },
        Opened::Group => VALUE | TYPE,
        Opened::Pattern | Opened::Match(_) => PATTERN,
        Opened::Types { surely } => TYPE | if surely { 0 } else { VALUE },
        Opened::Declared => SOURCE,
        Opened::Block { gives } => STATEMENT | if gives { VALUE } else { 0 },
        Opened::Body => MEMBER,
        Opened::Select => SELECT,
    }
}

/// Whether these words of a declaration give a type a name: `alias Box = int*`.
fn names_a_type(words: &[Token]) -> bool {
    words.iter().take(2).any(|token| matches!(word(token), Some("alias" | "distinct")))
}

/// Whether the line the last of these tokens is in is the head of a function or a type, or the
/// `where` below one, whose body does not start in it.
fn line_declares(tokens: &[Token], text: &str) -> bool {
    let Some(last) = tokens.last() else { return false };
    let line_start = text[..last.span.start].rfind('\n').map_or(0, |found| found + 1);
    let line = &tokens[tokens.partition_point(|token| token.span.start < line_start)..];
    last.tok == Tok::RParen || last.tok != Tok::RBrace && line.iter().take(3).any(|token| matches!(token.tok, Tok::Struct | Tok::Enum) || matches!(word(token), Some("union" | "interface" | "where")))
}

fn word(token: &Token) -> Option<&str> {
    match &token.tok {
        Tok::Ident(name) => Some(name),
        _ => None,
    }
}

/// What may be written after these words of a statement or an item in `here`, and where the
/// value an `is` in front of the place tests ends.
fn before(words: &[Token], here: Open) -> (u32, Option<usize>) {
    let new = starts(here.what);
    let Some((last, front)) = words.split_last() else { return (new, None) };
    let ends = |front: &[Token]| front.last().map(|token| token.span.end);
    // What the words in front of a word may be written in say what may follow it: `static` starts
    // a declaration or a field, `shared` a type.
    let modified = |may: u32| match before(front, here).0 {
        ANYWHERE => 0,
        found => found & may,
    };
    let declared = TOP | MEMBER;
    let may = match &last.tok {
        Tok::Newline => new,
        Tok::Assign if new & TOP != 0 && names_a_type(words) => TYPE,
        Tok::Colon if front.len() == 1 && new & STATEMENT != 0 => STATEMENT,
        Tok::Colon if new & declared != 0 && !here.valued => ANYWHERE,
        Tok::Colon | Tok::Question | Tok::QuestionQuestion => VALUE | LEAVE,
        Tok::FatArrow => VALUE | STATEMENT | LEAVE,
        // `align(64) struct Position`.
        Tok::RParen if new & declared != 0 && words.iter().take(2).any(|token| matches!(word(token), Some("align" | "packed"))) => new | TYPE,
        // The end of a type or of a cast, or of what is in parentheses.
        Tok::Gt | Tok::RParen => VALUE | after(words, here),
        Tok::Is => return (PATTERN | NOT, ends(front)),
        // Of the arm of a `match`, or of the `is` in front of it, `x is Red or Blue`.
        Tok::Or => return (PATTERN, front.iter().rposition(|token| token.tok == Tok::Is).and_then(|is| ends(&front[..is]))),
        Tok::Else => ELSE,
        Tok::Public | Tok::Readonly => modified(declared) | TYPE,
        Tok::Read | Tok::Ref => match before(front, here).0 {
            ANYWHERE => ANYWHERE,
            // `read tag as value {`, or the type of a variable that borrows.
            may if may & STATEMENT != 0 => TYPE | VALUE,
            may if may & declared != 0 => TYPE | may & VALUE,
            may => may & (VALUE | TYPE | THIS),
        },
        Tok::Ident(name) => match name.as_str() {
            "not" if front.last().is_some_and(|token| token.tok == Tok::Is) => return (PATTERN, ends(&front[..front.len() - 1])),
            "when" if !front.is_empty() => VALUE,
            // What the function lends from: a parameter, or the value a method is of.
            "from" if new & declared != 0 && !here.valued => VALUE | if here.what == Opened::Body { THIS } else { 0 },
            "where" if new & declared != 0 || !front.is_empty() => TYPE,
            "await" => VALUE | AWAITED,
            "share" if modified(VALUE | STATEMENT) != 0 => VALUE,
            "unsafe" => VALUE | modified(STATEMENT),
            "yield" | "async" => match modified(declared) {
                0 => VALUE | TYPE,
                may => may | TYPE,
            },
            "flags" if modified(TOP) != 0 => TOP,
            "static" | "extern" | "export" | "open" | "packed" if modified(declared | STATEMENT) != 0 => modified(declared) | TYPE | KEPT,
            "const" if modified(declared | STATEMENT) != 0 => TYPE | CONST,
            "raw" | "vector" | "skip" | "locked" | "checked" | "shared" | "weak" | "atomic" if modified(OF_TYPES | KEPT) != 0 => modified(VALUE) | TYPE | KEPT,
            "lock" if front.is_empty() || front.last().and_then(word) == Some("await") => VALUE,
            _ => after(words, here),
        },
        // After a value: a word that goes on from it.
        Tok::Int(_) | Tok::Float(_) | Tok::Str(_) | Tok::Char(_) | Tok::Interp(_) | Tok::True | Tok::False | Tok::Null | Tok::RBracket | Tok::RBrace => after(words, here),
        // Only the name of a loop is written there.
        Tok::Break | Tok::Continue => 0,
        Tok::Comma | Tok::Broken(_) | Tok::Dot | Tok::Var | Tok::For | Tok::Use | Tok::Struct | Tok::Enum => ANYWHERE,
        // An operator, or a word in front of a value: `return`, `if`, `in`.
        _ => VALUE,
    };
    (may, None)
}

/// The words that go on from a value, a pattern or a head these words end with.
fn after(words: &[Token], here: Open) -> u32 {
    let waits = |token: &Token| word(token) == Some("lock");
    if words.last().is_some_and(|last| last.tok == Tok::RBrace) && words.iter().take(2).any(|token| token.tok == Tok::If || waits(token)) {
        return CLOSED;
    }
    if !here.valued {
        match here.what {
            // `nint hits as "hit-count"`, `Circle(int radius) as "circle"`: the name it is written
            // under outside, of a field or a variant and not of a method.
            Opened::Body if words.last().and_then(word).is_some() || words.get(1).is_some_and(|token| token.tok == Tok::LParen) => return HEAD | AS,
            Opened::File | Opened::Body | Opened::Extern => return HEAD,
            Opened::Match(_) | Opened::Pattern => return JOINED | WHEN,
            Opened::Select => return AS | WHEN | OPERAND,
            // `drop(CounterRef this)`: the type is written, and `this` is its name.
            Opened::Parameters { first_of_method } => return if first_of_method { THIS } else { 0 },
            Opened::Types { .. } | Opened::Declared => return 0,
            _ => {}
        }
    }
    // After the `when` of a `lock` is a value as any other: `lock shelf as s when s.slot is Full(v) {`.
    if !here.valued && words.iter().take(2).any(waits) {
        return AS | WHEN;
    }
    let written = |wanted: Tok| outside(words).any(|(_, token)| token.tok == wanted);
    if written(Tok::For) && !written(Tok::In) {
        return IN;
    }
    // `read tag as value {`, `Red => ref list[0] as first {`: the value opened is given a name.
    let opens = matches!(here.what, Opened::Block { .. } | Opened::Match(_)) && outside(words).any(|(at, token)| matches!(token.tok, Tok::Read | Tok::Ref) && (at == 0 || words[at - 1].tok == Tok::FatArrow));
    OPERAND | if written(Tok::Is) { JOINED } else { 0 } | if opens { AS } else { 0 }
}

/// The words of `head` outside every bracket in it, the last first, each with its number; a
/// bracket is the sign that closes it.
fn outside(head: &[Token]) -> impl Iterator<Item = (usize, &Token)> {
    let mut depth = 0usize;
    head.iter().enumerate().rev().filter(move |(_, token)| match token.tok {
        Tok::RParen | Tok::RBracket | Tok::RBrace => {
            depth += 1;
            depth == 1
        }
        Tok::LParen | Tok::LBracket | Tok::LBrace => {
            depth = depth.saturating_sub(1);
            false
        }
        _ => depth == 0,
    })
}

/// What a `(` at `at` opens after `head`: after a name at the head of a declaration, its
/// parameters; after any other name, the arguments of a call; else the parentheses of a value.
fn parenthesis(head: &[Token], here: Open, at: usize) -> Opened {
    let in_pattern = matches!(here.what, Opened::Match(_) | Opened::Pattern) && !here.valued;
    let Some(last) = head.last() else { return if in_pattern { Opened::Pattern } else { Opened::Group } };
    // `x is Circle(`, `x is Circle(_) or Square(`: nothing but patterns since the `is`.
    let of_is = || outside(head).map(|(_, token)| token).find(|token| !matches!(token.tok, Tok::Ident(_) | Tok::Or | Tok::RParen)).is_some_and(|token| token.tok == Tok::Is);
    if in_pattern || of_is() {
        return Opened::Pattern;
    }
    let named = match &last.tok {
        Tok::Ident(name) => !["await", "share", "weak", "atomic", "unsafe", "lock", "when", "yield", "async", "vector", "raw"].contains(&name.as_str()),
        Tok::Gt => last.span.end == at,
        _ => false,
    };
    if named && !here.valued && matches!(here.what, Opened::File | Opened::Body | Opened::Extern) && !matches!(word(last), Some("align" | "packed" | "skip" | "assert")) {
        // A name alone is a variant with what it carries, `Circle(int radius)`.
        return Opened::Parameters { first_of_method: here.what == Opened::Body && head.len() > 1 };
    }
    if named { Opened::Values } else { Opened::Group }
}

/// What a `<` at `at` opens after `head`, when it is no operator: the types after the name it is
/// written against.
fn types(head: &[Token], here: Open, at: usize) -> Option<Opened> {
    let (last, front) = head.split_last()?;
    let surely = word(last)?.starts_with(char::is_uppercase);
    if last.span.end != at {
        return None;
    }
    let declares = here.what == Opened::File && front.last().is_some_and(|token| token.tok == Tok::Struct || matches!(word(token), Some("union" | "interface")));
    Some(if declares { Opened::Declared } else { Opened::Types { surely } })
}

/// What a `{` opens after `head`.
fn brace(head: &[Token], here: Open) -> Opened {
    let Some(last) = head.last() else {
        // Alone: a block, or an item of a value, `HashMap<int, string> { {`.
        return if matches!(here.what, Opened::Block { .. }) { Opened::Block { gives: false } } else { Opened::Values };
    };
    if matches!(here.what, Opened::File | Opened::Body) && !here.valued {
        let of_type = outside(head).any(|(at, token)| match &token.tok {
            Tok::Struct | Tok::Enum => true,
            Tok::Ident(word) => (word == "union" || word == "interface") && matches!(head.get(at + 1).map(|next| &next.tok), Some(Tok::Ident(_))),
            _ => false,
        });
        return match of_type {
            true => Opened::Body,
            false if word(&head[0]) == Some("extern") => Opened::Extern,
            false => Opened::Block { gives: false },
        };
    }
    if last.tok == Tok::FatArrow {
        return Opened::Block { gives: true };
    }
    // The arms of a `match` or a `select` that has none yet.
    for (at, token) in outside(head) {
        match &token.tok {
            Tok::RBrace => break,
            Tok::Match => return Opened::Match(last.span.end),
            // Not a variable or a function of that name, `if select > 3 {`, `if select(4) {`.
            Tok::Ident(word) if word == "select" && head.get(at + 1).is_none_or(|next| next.tok == Tok::LParen && next.span.start > token.span.end) => return Opened::Select,
            _ => {}
        }
    }
    let of_block = matches!(head[0].tok, Tok::If | Tok::While | Tok::For) || word(&head[0]) == Some("lock");
    // A value: after the name of a type, `List<int> {`, `byte[1] {`, or where one goes, `= {`.
    let of_value = match &last.tok {
        Tok::Ident(name) => name.starts_with(char::is_uppercase) || name == "with",
        Tok::Gt | Tok::RBracket | Tok::Assign | Tok::Comma => true,
        _ => false,
    };
    if of_value && !of_block { Opened::Values } else { Opened::Block { gives: false } }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The place of the `|` in a text.
    fn place(text: &str) -> Place {
        let hole = text.find('|').expect("the cursor");
        at(&text.replacen('|', "HOLE", 1), hole)
    }

    #[test]
    fn tells_what_may_stand_at_a_place() {
        let head = "alias Ids = List<int>\n\nstruct Point {\n    int x\n}\n\n";
        let inside = |body: &str| place(&format!("{head}void main() {{\n    {body}\n}}\n"));
        let bodies = [
            ("|", STATEMENT),
            ("var a = |", VALUE),
            ("var a = 1 + |", VALUE),
            ("a = b ? |", VALUE | LEAVE),
            ("a = b ? c : |", VALUE | LEAVE),
            ("a = b ?? |", VALUE | LEAVE),
            ("return |", VALUE),
            ("print(|", VALUE),
            ("print(a, |", VALUE),
            ("var p = (|", VALUE | TYPE),
            ("(|shared Node)?[2] maybe = null", VALUE | TYPE),
            ("var l = List<|", TYPE),
            ("var l = HashMap<string, |", TYPE),
            ("var l = make<|", TYPE | VALUE),
            ("if a < |", VALUE),
            ("var l = List<int> { 1, |", VALUE),
            ("var l = int[|", VALUE),
            ("if |", VALUE),
            ("if a |", OPERAND),
            ("if a is |", PATTERN | NOT),
            ("if a is not |", PATTERN),
            ("if a is Red or |", PATTERN),
            ("if a is Red |", OPERAND | JOINED),
            ("if a is Circle(|", PATTERN),
            ("if a is Circle(r) && f(|", VALUE),
            ("if a { b() } |", CLOSED),
            ("if a { b() } else |", ELSE),
            ("if a {\n        |", STATEMENT),
            ("if select > 3 {\n        |", STATEMENT),
            ("if select(4) {\n        |", STATEMENT),
            ("select (token) {\n        |", SELECT),
            ("for a |", IN),
            ("for from |", IN),
            ("for a in |", VALUE),
            ("for a in b {\n        |", STATEMENT),
            ("rows: |", STATEMENT),
            ("lock from |", AS | WHEN),
            ("lock (t) a as b when |", VALUE),
            ("lock a as b when b.c |", OPERAND),
            ("lock a as b when b.c is Full(v) |", OPERAND | JOINED | VALUE),
            ("await |", VALUE | AWAITED),
            ("static |", TYPE | KEPT),
            ("static int |", OPERAND),
            ("shared |", TYPE | KEPT),
            ("read |", TYPE | VALUE),
            ("read a |", OPERAND | AS),
            ("ref a.b[0] |", OPERAND | AS),
            ("read f(a) |", VALUE | OPERAND | AS),
            ("read a as b {\n        |", STATEMENT),
            ("f(read a |", OPERAND),
            ("match a {\n        Ok(n) => read n |", OPERAND | AS),
            ("f(read |", VALUE),
            ("new |", VALUE),
            ("var a = new shared |", VALUE | TYPE | KEPT),
            ("match a {\n        |", PATTERN),
            ("match a {\n        Red |", JOINED | WHEN),
            ("match a {\n        Ok(|", PATTERN),
            ("match a {\n        Ok(n) => |", VALUE | STATEMENT | LEAVE),
            ("match a {\n        Ok(n) => f(|", VALUE),
            ("match a {\n        Ok(n) => {\n            |", STATEMENT | VALUE),
            ("match a {\n        Ok(n) when f(|", VALUE),
            ("var a = match b {\n        |", PATTERN),
            ("select {\n        |", SELECT),
            ("select {\n        a.receive() |", VALUE | AS | WHEN | OPERAND),
            ("break |", 0),
            ("print($\"a {|}\")", VALUE),
            ("print($\"a {f(b, |)}\")", VALUE),
        ];
        let outside = [
            ("|", TOP),
            ("public |", TOP | TYPE),
            ("alias Box = int*\n|", TOP),
            ("alias Tags = HashSet<string>\n|", TOP),
            ("alias A = |", TYPE),
            ("const int A = |", VALUE),
            ("const |", TYPE | CONST),
            ("align(64) |", TOP | TYPE),
            ("void f(|", TYPE),
            ("void f(int a, |", TYPE),
            ("void f(int a = |", VALUE),
            ("void f(int a = g(|", VALUE),
            ("T f<T>(|", TYPE),
            ("void f(int a) |", VALUE | HEAD),
            ("read T f<T>(read T a)\n    |", TOP | HEAD),
            ("read int f(read int a) from |", VALUE),
            ("struct Line {\n    |", MEMBER),
            ("struct Line {\n    int a\n    |", MEMBER),
            ("struct Line {\n    int a\n\n    void f(|", TYPE | THIS),
            ("struct Line {\n    int a\n\n    void f(read |", TYPE | THIS),
            ("struct Line {\n    int a\n\n    void f(this, |", TYPE),
            ("struct Line {\n    int a\n\n    void f(this) {\n        |", STATEMENT),
            ("struct Line {\n    int a = |", VALUE),
            ("struct Line {\n    int a |", HEAD | AS),
            ("struct Line {\n    int a\n\n    int f(this) |", VALUE | HEAD),
            ("enum Color {\n    Red |", HEAD | AS),
            ("union Shape {\n    Circle(int radius) |", VALUE | HEAD | AS),
            ("struct Kept<T> : IFormattable\n    where T : IFormattable {\n    |", MEMBER),
            ("struct Line {\n    int a\n\n    void f(Line |", THIS),
            ("struct Line {\n    int a\n\n    read int f(read this) from |", VALUE | THIS),
            ("struct Kept<T> : IFormattable |", HEAD),
            ("struct Cursor<|", SOURCE),
            ("struct Line {\n    int a\n\n    int f(this)\n        |", MEMBER | HEAD),
            ("union Shape {\n    Circle(|", TYPE),
            ("union Shape {\n    Circle(int |", 0),
            ("extern \"C\" {\n    |", TOP),
        ];
        let mut wrong = Vec::new();
        for (body, may) in bodies {
            let found = inside(body).may;
            if found != may {
                wrong.push(format!("{body:?}: {found:b}, wanted {may:b}"));
            }
        }
        for (text, may) in outside {
            let found = place(&format!("{head}{text}\n")).may;
            if found != may {
                wrong.push(format!("{text:?}: {found:b}, wanted {may:b}"));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}
