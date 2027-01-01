//! The names in a file that may bring a file of `std` into the program (`Sources::add_std`).
//!
//! `build.rs` takes this file, `lexer.rs` and what they need as its own modules, and finds these names in the files of
//! `std` themselves when `sg` is built: a program reads dozens of those files, and their text is part of `sg` (choice 4624).

use std::collections::HashSet;

use crate::diag::Span;
use crate::lexer::{lex, Part, Tok, Token, MAX_NESTING};

/// What brings the file of the model that writes and reads a `SocketAddress`: a name no program
/// writes, given when a program has both (`add_std`).
pub const ADDRESS_TEXT: &str = "#SocketAddress";

/// The functions of the built-in `File` that the language's own module does the work of
/// (`File.info(path)` and `File.createTempPath()` are `FileInfo`'s, and their async versions): a program
/// that names `File` and one of them gets the file of `FileInfo`.
pub const STD_FILE_CALLS: &[&str] = &["info", "exists", "createTempPath", "infoAsync", "existsAsync", "createTempPathAsync", "linkInfo", "linkInfoAsync", "mapRead", "mapReadAsync", "openTemp", "openTempAsync"];

/// `reader.info()` gives a `FileInfo` (1873), and `stream.lockAsync()` is done by `FileLock` (1983): a
/// program that names one and a stream (`File`, which opens one, or `StreamReader` and `StreamWriter`,
/// the types of one it is given) gets the file of `FileInfo`.
pub const STD_READER_CALLS: &[&str] = &["info", "lockAsync", "lockSharedAsync"];

/// The methods of the built-in `TcpStream` that the language's own module does the work of
/// (`stream.remoteAddress()` gives a `SocketAddress`, `stream.setNoDelay(true)` is a call of the
/// system there): a program that names one gets the file of `SocketAddress`.
pub const STD_STREAM_CALLS: &[&str] = &["remoteAddress", "localAddress", "closeSending", "setNoDelay", "setKeepAlive"];

/// The types of the language that are a connection or give one: a program that names one and `split`
/// gets the file of the contracts of a stream, whose code splits a connection.
pub const STD_CONNECTIONS: &[&str] = &["TcpStream", "TcpListener", "UnixStream", "UnixListener"];

/// The methods a stream of the language has from its contract, which the language's own module does
/// (choice 4675): a program that names one, and a file or a connection, gets the file of the contracts.
pub const STD_CONTRACT_CALLS: &[&str] = &["remainingBytes", "writeFromAsync"];

/// The methods of `char` that the language's own module does the work of (`c.category()` gives a
/// `UnicodeCategory`): a program that names one gets its file.
pub const STD_CHAR_CALLS: &[&str] = &["category"];

/// What a line that names a module as another language does is told beside its mistake (choices
/// 2697, 2698, 2702, 2703).
pub const STD_NEEDS_NO_LINE: &str = "`std`, the language's own module, needs no line: its types are seen from every module";

/// The names `add_std` asks for that start with a small letter or are no type of `std`.
const STD_ASKED: &[&str] = &["File", "StreamReader", "StreamWriter", "split", "decimal", "tryToDecimal", "IEncodable", "IDecodable", ADDRESS_TEXT];

/// Whether `add_std` asks for a name; `types`: those `std` declares, in the order of their bytes.
pub fn may_bring(name: &str, types: &[&str]) -> bool {
    types.binary_search(&name).is_ok() || [STD_FILE_CALLS, STD_READER_CALLS, STD_STREAM_CALLS, STD_CONTRACT_CALLS, STD_CHAR_CALLS, STD_CONNECTIONS, STD_ASKED].iter().any(|names| names.contains(&name))
}

/// The names in a file from `start` on that may bring a file of `std` (`Sources::add_std`), those
/// in the code of a `$"..."` too (choice 1400): the names written in it, but a type the file
/// declares (`struct Secret`), which its name means in the file unless the module is written in
/// front (`std.Random`, choice 2965), and a word where only a variant stands: after the name of
/// a type (`RootSaid.Next`), where a variant is declared, and in a pattern (`Next =>`,
/// `Created(path) =>`, `is Bytes(_)`, `Start or Scheme =>`). A variant of a file's own that has
/// the name of a type of another module (`HttpBody.Bytes`, `UrlPart.Path`) would bring that
/// module into every program that reads the file (choice 3736). Anything else is taken for a
/// use, so a word is at worst read for nothing.
pub fn names_brought(text: &str, start: usize, named: &mut HashSet<String>) {
    let span = Span::new(start, text.len());
    let toks = match lex(text, span, false) {
        Ok(toks) => toks,
        Err(_) => crate::lexer::lex_all(text, span, None).0,
    };
    let word = |at: usize, which: &str| matches!(toks.get(at), Some(tok) if matches!(&tok.tok, Tok::Ident(name) if name == which));
    let ident = |at: usize| matches!(toks.get(at), Some(Token { tok: Tok::Ident(_), .. }));
    let declares = |at: usize| matches!(toks[at].tok, Tok::Struct | Tok::Enum) || ["union", "interface", "alias", "distinct"].iter().any(|which| word(at, which));
    let own: HashSet<&str> = (0..toks.len())
        .filter(|&at| declares(at))
        .filter_map(|at| match toks.get(at + 1) {
            Some(Token { tok: Tok::Ident(name), .. }) => Some(name.as_str()),
            _ => None,
        })
        .collect();
    // The `)` of each `(`, and past each token the first that is no `)`: found once, so that a
    // program of calls nested deep is read in a time that grows as its length does.
    let mut matching = vec![usize::MAX; toks.len()];
    let mut opened = Vec::new();
    for (at, tok) in toks.iter().enumerate() {
        match tok.tok {
            Tok::LParen => opened.push(at),
            Tok::RParen => {
                if let Some(open) = opened.pop() {
                    matching[open] = at;
                }
            }
            _ => {}
        }
    }
    let mut past_closers = vec![toks.len(); toks.len() + 1];
    for at in (0..toks.len()).rev() {
        past_closers[at] = if matches!(toks[at].tok, Tok::RParen) { past_closers[at + 1] } else { at };
    }
    // The token after the parentheses that open at `open`, with the `)` of patterns around them.
    let after_parens = |open: usize| match matching[open] {
        usize::MAX => None,
        close => toks.get(past_closers[close + 1]).map(|tok| &tok.tok),
    };
    // The bodies of the enums and unions: from the `{` after their name to the `}` that closes it.
    let mut bodies = Vec::new();
    for at in (0..toks.len()).filter(|&at| matches!(toks[at].tok, Tok::Enum) || word(at, "union")) {
        let Some(open) = (at..toks.len()).find(|&next| matches!(toks[next].tok, Tok::LBrace)) else { continue };
        let mut depth = 0usize;
        for (close, tok) in toks.iter().enumerate().skip(open) {
            match tok.tok {
                Tok::LBrace => depth += 1,
                Tok::RBrace => {
                    depth -= 1;
                    if depth == 0 {
                        bodies.push((open, close));
                        break;
                    }
                }
                _ => {}
            }
        }
    }
    let mut depth_in = vec![0usize; toks.len()];
    for &(open, close) in &bodies {
        let mut depth = 0usize;
        for at in open..=close {
            match toks[at].tok {
                Tok::LBrace => depth += 1,
                Tok::RBrace => depth = depth.saturating_sub(1),
                _ => {}
            }
            if depth_in[at] == 0 {
                depth_in[at] = depth;
            }
        }
    }
    for (at, tok) in toks.iter().enumerate() {
        match &tok.tok {
            // Only a type or a variant is skipped: a method's name (`File.readText`) and a
            // function's bring what their calls need.
            Tok::Ident(name) if !name.starts_with(|c: char| c.is_ascii_uppercase()) => {
                named.insert(name.clone());
            }
            Tok::Ident(name) => {
                let before = at.checked_sub(1).map(|back| &toks[back].tok);
                let next = toks.get(at + 1).map(|tok| &tok.tok);
                // The file's own type, but not `std.Random` written beside it (choice 2965).
                if own.contains(name.as_str()) && !matches!(before, Some(Tok::Dot)) {
                    continue;
                }
                // `RootSaid.Next`: a variant after the name of its type.
                let after_type = matches!(before, Some(Tok::Dot)) && at >= 2 && matches!(&toks[at - 2].tok, Tok::Ident(type_name) if type_name.starts_with(|c: char| c.is_ascii_uppercase()));
                // `Bytes(List<byte> bytes)`, `DecodeError = 50`: a variant where its enum or union declares it.
                let declared = depth_in[at] == 1
                    && matches!(before, Some(Tok::LBrace | Tok::Comma | Tok::Newline))
                    && matches!(next, None | Some(Tok::LParen | Tok::Comma | Tok::Assign | Tok::RBrace | Tok::Newline));
                let pattern = matches!(next, Some(Tok::FatArrow | Tok::Or))
                    || (matches!(next, Some(Tok::LParen)) && matches!(after_parens(at + 1), Some(Tok::FatArrow)))
                    || (matches!(before, Some(Tok::Is | Tok::Or)) && !ident(at + 1) && !matches!(next, Some(Tok::Lt | Tok::Question | Tok::LBracket | Tok::Dot)));
                if !(after_type || declared || pattern) {
                    named.insert(name.clone());
                }
            }
            Tok::Interp(parts) => {
                for part in parts {
                    if let Part::Code(code, _) = part {
                        names_within(text, *code, 1, named);
                    }
                }
            }
            _ => {}
        }
    }
}

/// The names of the code at `span`, inside `depth` texts. Texts nested deeper than the parser
/// takes are not looked into (1596): the parser refuses them, and each level lexed again would
/// cost the time of all those inside it and a frame of the stack.
pub fn names_within(text: &str, span: Span, depth: usize, named: &mut HashSet<String>) {
    // A file that does not read gives the names of what can be read of it (choice 2516): the
    // modules it names are still loaded, for the editor to check the rest of the program.
    let toks = match lex(text, span, depth > 0) {
        Ok(toks) => toks,
        Err(_) if depth == 0 => crate::lexer::lex_all(text, span, None).0,
        Err(_) => return,
    };
    for tok in toks {
        match tok.tok {
            Tok::Ident(name) => {
                named.insert(name);
            }
            Tok::Interp(parts) if depth < MAX_NESTING => {
                for part in parts {
                    if let Part::Code(code, _) = part {
                        names_within(text, code, depth + 1, named);
                    }
                }
            }
            _ => {}
        }
    }
}
