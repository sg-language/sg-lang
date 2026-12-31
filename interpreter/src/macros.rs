//! The macros of C taken out of the C that is made for a program (choice 4612), as the preprocessor of a C compiler takes them out.
//!
//! That C is the greatest part of what a build gives the C compiler, and all it needs of a preprocessor is the macros of the runtime
//! before it, those it defines itself (`v_count` of a function that waits, which is `sg_f->v_count`) and a few `#if`s. The runtime
//! with the headers of the system goes through the C compiler's own preprocessor, once for all the builds that have the same one
//! (`units.rs`); what is made for the program changes with every edit, and is read here in a tenth of the time.
//!
//! What is read here means what the standard says (C11 6.10.3), and the tokens that come out are those a C compiler gives. A text
//! that needs more than that, an `#include`, `__LINE__` or a macro of a compiler's own kind, is not read at all (`None`): it goes
//! through the C compiler's own preprocessor with all the rest.

use std::borrow::Cow;
use std::collections::HashMap;
use std::rc::Rc;

/// The names a preprocessor answers for by itself, which no list of macros has.
const ITS_OWN: [&[u8]; 23] = [
    b"__LINE__", b"__FILE__", b"__COUNTER__", b"__DATE__", b"__TIME__", b"__TIMESTAMP__", b"__INCLUDE_LEVEL__", b"__BASE_FILE__", b"__FILE_NAME__", b"__pragma", b"__VA_ARGS__",
    b"__VA_OPT__", b"__has_include", b"__has_include_next", b"__has_embed", b"__has_attribute", b"__has_c_attribute", b"__has_declspec_attribute", b"__has_builtin", b"__has_feature",
    b"__has_extension", b"__has_warning", b"__is_identifier",
];

/// `text` without its macros and directives but those that go on to the C compiler, `#pragma` and the marks of lines. `macros`: those
/// there are where it begins, as `-dM` lists them. With `lines`, the number of its first line and the file that is in, every token
/// stays in its line. None where a C compiler's own preprocessor has to read it.
pub fn taken_out<'t>(text: &'t [u8], macros: &'t [u8], lines: Option<(usize, &'t str)>) -> Option<Vec<u8>> {
    let mut known = Known::of(macros);
    let mut out = Vec::with_capacity(text.len() + text.len() / 4);
    let mark = lines.map_or((0, &b""[..], 0), |(number, file)| (number, file.as_bytes(), 0));
    Reading { bytes: text, at: 0, lines: lines.is_some(), out: &mut out, open: Vec::new(), mark }.all(&mut known)?;
    Some(out)
}

/// A word, a number, a literal or a sign of C. A sign is one character of it: what stood together comes out together.
#[derive(Clone)]
struct Token<'t> {
    text: Cow<'t, [u8]>,
    /// There is a blank before it.
    apart: bool,
    /// What is before it came from somewhere else, and must not grow together with it.
    cut: bool,
    /// It may be the name of a macro.
    name: bool,
}

/// What stands for the name of a macro.
struct Macro<'t> {
    /// The names of what it is given, for one that is called; the last of them is all that is left where it takes `...`.
    params: Option<Vec<&'t [u8]>>,
    rest: bool,
    body: Vec<Token<'t>>,
}

/// The macros there are at a place of a text.
struct Known<'t> {
    numbers: HashMap<&'t [u8], u32, std::hash::BuildHasherDefault<crate::units::Quick>>,
    written: Vec<Written<'t>>,
    /// How often one was defined or taken back so far.
    turn: u32,
}

struct Written<'t> {
    /// What follows `#define` in its line.
    line: &'t [u8],
    /// What that says, once it was asked for.
    said: Option<Rc<Macro<'t>>>,
    /// The text that stands for one that is not called and has no other macro in it, with the turn it was found in; empty for another.
    plain: Option<(u32, Vec<u8>)>,
}

/// The number of a name in `ITS_OWN`, and that of `_Pragma`, which says a line of its own where it stands.
const ASKED_ELSEWHERE: u32 = u32::MAX;
const A_LINE: u32 = u32::MAX - 2;

impl<'t> Known<'t> {
    fn of(macros: &'t [u8]) -> Self {
        let count = macros.len() / 40;
        let mut known = Known { numbers: HashMap::with_capacity_and_hasher(count, Default::default()), written: Vec::with_capacity(count), turn: 0 };
        for line in macros.split(|b| *b == b'\n') {
            if let Some(rest) = line.strip_prefix(b"#define ") {
                known.define(rest.strip_suffix(b"\r").unwrap_or(rest));
            }
        }
        for name in ITS_OWN {
            known.numbers.insert(name, ASKED_ELSEWHERE);
        }
        known.numbers.insert(b"_Pragma", A_LINE);
        known
    }

    /// Takes in what follows `#define` in a line.
    fn define(&mut self, rest: &'t [u8]) {
        let name = &rest[..name_length(rest)];
        self.numbers.insert(name, self.written.len() as u32);
        self.written.push(Written { line: rest, said: None, plain: None });
        self.turn += 1;
    }

    fn take_back(&mut self, name: &[u8]) {
        self.numbers.remove(name);
        self.turn += 1;
    }

    /// What the macro of a number says. None where it has something that is not read here.
    fn said(&mut self, number: u32) -> Option<Rc<Macro<'t>>> {
        let written = self.written.get_mut(number as usize)?;
        if written.said.is_none() {
            written.said = Some(Rc::new(Macro::of(written.line)?));
        }
        written.said.clone()
    }

    /// Writes what stands for the macro of a number where that is the same wherever it is named, as most of them are: it is not
    /// called, and none of its words is another macro. False for one that has to be read.
    fn say(&mut self, number: u32, out: &mut Vec<u8>) -> bool {
        let Some(written) = self.written.get(number as usize) else { return false };
        if written.plain.as_ref().is_none_or(|(turn, _)| *turn != self.turn) {
            let mut text = Vec::new();
            let Some(one) = self.said(number) else { return false };
            let stays = |token: &Token| *token.text != *b"##" && (!token.name || self.numbers.get(&*token.text).is_none_or(|other| *other == number));
            if one.params.is_none() && one.body.iter().all(stays) {
                text.push(b' ');
                write(&one.body, &mut text, b"");
                text.push(b' ');
            }
            self.written[number as usize].plain = Some((self.turn, text));
        }
        let Some((_, text)) = self.written[number as usize].plain.as_ref().filter(|(_, text)| !text.is_empty()) else { return false };
        out.extend_from_slice(text);
        true
    }
}

impl<'t> Macro<'t> {
    /// The macro of which `rest` follows `#define`.
    fn of(rest: &'t [u8]) -> Option<Self> {
        let length = name_length(rest);
        let mut tokens = tokens_of(&rest[length..])?;
        // One is called where the parenthesis touches its name.
        if rest.get(length) != Some(&b'(') {
            if let Some(first) = tokens.first_mut() {
                first.apart = false;
            }
            return Some(Macro { params: None, rest: false, body: tokens });
        }
        let close = tokens.iter().position(|token| *token.text == *b")")?;
        let mut body = tokens.split_off(close + 1);
        let mut params = Vec::new();
        let mut takes_rest = false;
        for part in tokens[1..close].split(|token| *token.text == *b",") {
            match part {
                [] if params.is_empty() => {}
                [one] if one.name && !takes_rest => params.push(match one.text {
                    Cow::Borrowed(name) => name,
                    Cow::Owned(_) => return None,
                }),
                // `...` alone: a name before it is a word of GCC's own.
                [a, b, c] if !takes_rest && [a, b, c].iter().all(|dot| *dot.text == *b".") => {
                    params.push(b"__VA_ARGS__");
                    takes_rest = true;
                }
                _ => return None,
            }
        }
        if let Some(first) = body.first_mut() {
            first.apart = false;
        }
        // `, ## __VA_ARGS__` takes the comma away, or leaves it, as the compiler and its flags have it.
        let joins = |at: usize| body.get(at).is_some_and(|token| *token.text == *b"##");
        let special = body.iter().enumerate().any(|(at, token)| *token.text == *b"__VA_OPT__" || *token.text == *b"__VA_ARGS__" && at >= 2 && joins(at - 1) && *body[at - 2].text == *b",");
        (!special).then_some(Macro { params: Some(params), rest: takes_rest, body })
    }
}

/// Whether each byte goes on a name.
static IN_NAME: [bool; 256] = {
    let mut is = [false; 256];
    let mut byte = 0;
    while byte < 256 {
        is[byte] = crate::units::in_name(byte as u8);
        byte += 1;
    }
    is
};

/// How many bytes of a text are a name it begins with.
#[inline]
fn name_length(text: &[u8]) -> usize {
    text.iter().position(|b| !IN_NAME[usize::from(*b)]).unwrap_or(text.len())
}

/// Where the token ends that begins at `at`, which is no blank, and whether it is a name. None for a literal without an end, and for
/// one with a word before it that is a part of it (`L'c'`, `u8"..."`, `R"x(...)x"`), which nothing `sg` writes has.
#[inline]
fn token_end(bytes: &[u8], at: usize) -> Option<(usize, bool)> {
    let next = |byte: fn(&u8) -> bool| bytes.get(at + 1).is_some_and(byte);
    Some(match bytes[at] {
        b'0'..=b'9' => (number_end(bytes, at), false),
        b'.' if next(u8::is_ascii_digit) => (number_end(bytes, at), false),
        b'"' | b'\'' => (literal_end(bytes, at)?, false),
        b'#' if next(|byte| *byte == b'#') => (at + 2, false),
        byte if IN_NAME[usize::from(byte)] => {
            let end = at + name_length(&bytes[at..]);
            if matches!(bytes.get(end), Some(b'"' | b'\'')) && matches!(bytes[at..end], [b'L' | b'u' | b'U' | b'R'] | [b'u', b'8'] | [b'L' | b'u' | b'U', b'R'] | [b'u', b'8', b'R']) {
                return None;
            }
            (end, true)
        }
        _ => (at + 1, false),
    })
}

/// Where a number ends, as the preprocessor reads one: `0x1.8p-3`, and also `1.e+x`.
fn number_end(bytes: &[u8], mut at: usize) -> usize {
    while let Some(&byte) = bytes.get(at) {
        let signed = matches!(byte, b'e' | b'E' | b'p' | b'P') && matches!(bytes.get(at + 1), Some(b'+' | b'-'));
        if !(IN_NAME[usize::from(byte)] || byte == b'.') {
            break;
        }
        at += 1 + usize::from(signed);
    }
    at
}

/// Where a text or a character written in C ends, which stands in one line.
fn literal_end(bytes: &[u8], from: usize) -> Option<usize> {
    let mut at = from + 1;
    loop {
        match bytes.get(at)? {
            b'\\' => at += 2,
            b'\n' => return None,
            byte if *byte == bytes[from] => return Some(at + 1),
            _ => at += 1,
        }
    }
}

/// The tokens of a line of the preprocessor, which may go on in the next with a `\` at its end.
fn tokens_of(line: &[u8]) -> Option<Vec<Token<'_>>> {
    let mut tokens = Vec::new();
    let (mut at, mut apart) = (0, false);
    while at < line.len() {
        match line[at..] {
            [b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c, ..] => (at, apart) = (at + 1, true),
            [b'\\', b'\n', ..] => at += 2,
            [b'\\', b'\r', b'\n', ..] => at += 3,
            [b'/', b'*', ..] => (at, apart) = (at + 4 + line[at + 2..].windows(2).position(|two| two == b"*/")?, true),
            [b'/', b'/', ..] => break,
            _ => {
                let (end, name) = token_end(line, at)?;
                tokens.push(Token { text: Cow::Borrowed(&line[at..end]), apart, cut: false, name });
                (at, apart) = (end, false);
            }
        }
    }
    Some(tokens)
}

/// A text being read, and what comes out of it.
struct Reading<'t, 'o> {
    bytes: &'t [u8],
    at: usize,
    lines: bool,
    out: &'o mut Vec<u8>,
    /// The `#if`s around, each with whether one of its parts was taken already.
    open: Vec<bool>,
    /// The last mark of lines: the number of the line after it, what it says of the file, and where that line begins.
    mark: (usize, &'t [u8], usize),
}

/// What the tokens of an expansion come from: what macros said, the innermost last, and then the text, or nothing.
struct Source<'s, 't, 'o> {
    /// What is left of each, and the number of its macro, which is not looked for in it again.
    said: Vec<(std::vec::IntoIter<Token<'t>>, u32)>,
    /// The macros around an argument that is read by itself.
    around: &'s [u32],
    text: Option<&'s mut Reading<'t, 'o>>,
    /// What a macro said has come to its end since the last token.
    left: bool,
    /// The ends of lines that were read over in the text.
    ends: usize,
}

const NO_MACRO: u32 = u32::MAX - 1;

impl<'t> Reading<'t, '_> {
    fn all(&mut self, known: &mut Known<'t>) -> Option<()> {
        let bytes = self.bytes;
        // What is copied as it stands begins here.
        let mut from = 0;
        let mut line_starts = true;
        while let Some(&byte) = bytes.get(self.at) {
            let at = self.at;
            match byte {
                b'\n' => {
                    self.at += 1;
                    line_starts = true;
                    if !self.lines {
                        // One end of a line for all the blank ones after it, and nothing for how far the next stands in.
                        self.out.extend_from_slice(&bytes[from..self.at]);
                        self.at += bytes[self.at..].iter().take_while(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n')).count();
                        from = self.at;
                    }
                }
                b' ' | b'\t' | b'\r' | 0x0b | 0x0c => self.at += 1,
                b'#' if line_starts => {
                    self.out.extend_from_slice(&bytes[from..at]);
                    self.directive(known)?;
                    from = self.at;
                }
                // In what is made for a program a line goes on in the next only where it is a macro's.
                b'\\' => return None,
                b'/' if matches!(bytes.get(at + 1), Some(b'*' | b'/')) => {
                    self.out.extend_from_slice(&bytes[from..at]);
                    self.out.push(b' ');
                    let ends = self.comment()?;
                    self.end_lines(ends);
                    from = self.at;
                }
                _ => {
                    line_starts = false;
                    let (end, name) = token_end(bytes, at)?;
                    self.at = end;
                    if !name {
                        continue;
                    }
                    let Some(&number) = known.numbers.get(&bytes[at..end]) else { continue };
                    self.out.extend_from_slice(&bytes[from..at]);
                    from = end;
                    if known.say(number, self.out) {
                        continue;
                    }
                    let token = Token { text: Cow::Borrowed(&bytes[at..end]), apart: true, cut: true, name };
                    let mut source = Source { said: vec![(vec![token].into_iter(), NO_MACRO)], around: &[], text: Some(self), left: false, ends: 0 };
                    let made = source.expanded(known)?;
                    let ends = source.ends;
                    let marked = if self.lines && made.iter().any(Token::is_line) { self.mark_at(at) } else { Vec::new() };
                    write(&made, self.out, &marked);
                    // What comes next must not grow together with it.
                    self.out.push(b' ');
                    self.end_lines(ends);
                    from = self.at;
                }
            }
        }
        self.out.extend_from_slice(&bytes[from.min(bytes.len())..]);
        self.open.is_empty().then_some(())
    }

    /// A mark that gives what follows it the line there is at a place.
    fn mark_at(&self, at: usize) -> Vec<u8> {
        let (number, file, from) = self.mark;
        let line = number + self.bytes[from..at].iter().filter(|b| **b == b'\n').count();
        [format!("# {line} ").as_bytes(), file, b"\n"].concat()
    }

    /// The ends of lines that were read over, where each token stays in its line.
    fn end_lines(&mut self, ends: usize) {
        if self.lines {
            self.out.resize(self.out.len() + ends, b'\n');
        }
    }

    /// Goes past a comment, and says how many lines end in it.
    fn comment(&mut self) -> Option<usize> {
        let rest = &self.bytes[self.at..];
        let length = match rest[1] {
            b'*' => 4 + rest[2..].windows(2).position(|two| two == b"*/")?,
            _ => rest.iter().position(|b| *b == b'\n').unwrap_or(rest.len()),
        };
        self.at += length;
        Some(rest[..length].iter().filter(|b| **b == b'\n').count())
    }

    /// The next token of the text, with the ends of lines before it. None where a directive or the end of the text comes first.
    fn next(&mut self) -> Option<(Token<'t>, usize)> {
        let bytes = self.bytes;
        let (mut ends, mut apart) = (0, false);
        loop {
            match *bytes.get(self.at)? {
                b'\n' => {
                    self.at += 1;
                    (ends, apart) = (ends + 1, true);
                    let blank = bytes[self.at..].iter().take_while(|b| matches!(b, b' ' | b'\t')).count();
                    if bytes.get(self.at + blank) == Some(&b'#') {
                        return None;
                    }
                }
                b' ' | b'\t' | b'\r' | 0x0b | 0x0c => (self.at, apart) = (self.at + 1, true),
                b'\\' => return None,
                b'/' if matches!(bytes.get(self.at + 1), Some(b'*' | b'/')) => {
                    ends += self.comment()?;
                    apart = true;
                }
                _ => {
                    let from = self.at;
                    let (end, name) = token_end(bytes, from)?;
                    self.at = end;
                    return Some((Token { text: Cow::Borrowed(&bytes[from..end]), apart, cut: false, name }, ends));
                }
            }
        }
    }

    /// Goes past a line, with those it goes on in, and says how many end: what stands in it.
    fn line(&mut self) -> (&'t [u8], usize) {
        let bytes = self.bytes;
        let from = self.at;
        let mut ends = 0;
        loop {
            let end = bytes[self.at..].iter().position(|b| *b == b'\n').map_or(bytes.len(), |length| self.at + length);
            self.at = (end + 1).min(bytes.len());
            ends += usize::from(end < bytes.len());
            let said = &bytes[from..end];
            let said = said.strip_suffix(b"\r").unwrap_or(said);
            if !said.ends_with(b"\\") || end == bytes.len() {
                return (said, ends);
            }
        }
    }

    /// Reads a line that is for the preprocessor.
    fn directive(&mut self, known: &mut Known<'t>) -> Option<()> {
        let (line, ends) = self.line();
        if ends_in_a_comment(line) {
            return None;
        }
        let rest = line[1..].trim_ascii_start();
        let word = &rest[..name_length(rest)];
        let after = rest[word.len()..].trim_ascii_start();
        match word {
            b"define" => {
                known.define(after);
                self.end_lines(ends);
            }
            b"undef" => {
                let name = &after[..name_length(after)];
                if ITS_OWN.contains(&name) {
                    return None;
                }
                known.take_back(name);
                self.end_lines(ends);
            }
            // These change what a name stands for.
            b"pragma" if [&b"push_macro"[..], b"pop_macro", b"GCC poison", b"clang poison"].iter().any(|word| after.starts_with(word)) => return None,
            b"pragma" => {
                self.out.extend_from_slice(line);
                self.out.push(b'\n');
            }
            // `#line 12 "file"`, or `# 12 "file"`, as another preprocessor left it.
            b"line" | b"" if after.first().is_some_and(u8::is_ascii_digit) => {
                self.out.extend_from_slice(b"# ");
                self.out.extend_from_slice(after);
                self.out.push(b'\n');
                let (number, file) = after.split_at(after.iter().take_while(|b| b.is_ascii_digit()).count());
                self.mark = (std::str::from_utf8(number).ok()?.parse().ok()?, file.trim_ascii_start(), self.at);
            }
            b"if" | b"ifdef" | b"ifndef" => {
                self.end_lines(ends);
                let holds = holds(word, after, known)?;
                self.open.push(holds);
                if !holds {
                    self.pass_over(known)?;
                }
            }
            // The part before it was read, so that no other is.
            b"else" | b"elif" => {
                self.end_lines(ends);
                *self.open.last_mut()? = true;
                self.pass_over(known)?;
            }
            b"endif" => {
                self.end_lines(ends);
                self.open.pop()?;
            }
            _ => return None,
        }
        Some(())
    }

    /// Goes past the lines of a part of an `#if` that does not hold, up to the part that does or the end of it.
    fn pass_over(&mut self, known: &mut Known<'t>) -> Option<()> {
        let mut inside = 0;
        while self.at < self.bytes.len() {
            let (line, ends) = self.line();
            if ends_in_a_comment(line) {
                return None;
            }
            self.end_lines(ends);
            let Some(rest) = line.trim_ascii_start().strip_prefix(b"#") else { continue };
            let rest = rest.trim_ascii_start();
            let word = &rest[..name_length(rest)];
            match word {
                b"if" | b"ifdef" | b"ifndef" => inside += 1,
                b"endif" if inside == 0 => {
                    self.open.pop()?;
                    return Some(());
                }
                b"endif" => inside -= 1,
                b"elifdef" | b"elifndef" if inside == 0 => return None,
                b"else" | b"elif" if inside == 0 && !*self.open.last()? && (word == b"else" || holds(b"if", rest[word.len()..].trim_ascii_start(), known)?) => {
                    *self.open.last_mut()? = true;
                    return Some(());
                }
                _ => {}
            }
        }
        None
    }
}

/// Whether a comment begins in a line that goes on in the next.
fn ends_in_a_comment(line: &[u8]) -> bool {
    line.windows(2).rposition(|two| two == b"/*").is_some_and(|at| !line[at + 2..].windows(2).any(|two| two == b"*/"))
}

impl Token<'_> {
    /// Whether it is a line for the C compiler, `#pragma GCC unroll 4`, which `_Pragma` said.
    fn is_line(&self) -> bool {
        self.text.starts_with(b"#pragma ")
    }
}

/// Writes tokens, with a blank between two that were not written together, and `marked` after what has to stand in a line of its own.
fn write(tokens: &[Token], out: &mut Vec<u8>, marked: &[u8]) {
    for token in tokens {
        if token.is_line() {
            out.push(b'\n');
            out.extend_from_slice(&token.text);
            out.push(b'\n');
            out.extend_from_slice(marked);
            continue;
        }
        if token.apart || token.cut {
            out.push(b' ');
        }
        out.extend_from_slice(&token.text);
    }
}

impl<'t> Source<'_, 't, '_> {
    /// All that comes of the tokens it has, and of what they take from the text after them.
    fn expanded(&mut self, known: &mut Known<'t>) -> Option<Vec<Token<'t>>> {
        let mut made = Vec::new();
        while let Some(mut token) = self.next_said() {
            let Some(&number) = known.numbers.get(&*token.text).filter(|_| token.name) else {
                made.push(token);
                continue;
            };
            if number == ASKED_ELSEWHERE {
                return None;
            }
            if number == A_LINE {
                let said = if self.is_called() { self.given(1, false)?.pop()? } else { return None };
                let [text] = &said[..] else { return None };
                made.push(Token { text: Cow::Owned(line_of(&text.text)?), apart: true, cut: true, name: false });
                self.left = true;
                continue;
            }
            // Inside what a macro says its own name is no macro, there or anywhere the token goes.
            if self.around.contains(&number) || self.said.iter().any(|(_, of)| *of == number) {
                token.name = false;
                made.push(token);
                continue;
            }
            let one = known.said(number)?;
            let given = match &one.params {
                None => Vec::new(),
                Some(params) => {
                    if !self.is_called() {
                        // Where it is part of what another macro is given, what comes after it there may still call it.
                        made.push(token);
                        continue;
                    }
                    self.given(params.len(), one.rest)?
                }
            };
            let mut body = self.filled(&one, given, known)?;
            if let Some(first) = body.first_mut() {
                (first.apart, first.cut) = (token.apart, true);
            }
            self.said.push((body.into_iter(), number));
        }
        Some(made)
    }

    /// The next token of what macros said; None where the text goes on.
    fn next_said(&mut self) -> Option<Token<'t>> {
        while let Some((said, _)) = self.said.last_mut() {
            if let Some(mut token) = said.next() {
                token.cut |= std::mem::take(&mut self.left);
                return Some(token);
            }
            self.left = true;
            self.said.pop();
        }
        None
    }

    /// Whether a parenthesis comes next, which is taken; anything else is left where it is.
    fn is_called(&mut self) -> bool {
        while let Some((said, _)) = self.said.last_mut() {
            match said.as_slice().first() {
                Some(token) if *token.text == *b"(" => {
                    said.next();
                    return true;
                }
                Some(_) => return false,
                None => {
                    self.left = true;
                    self.said.pop();
                }
            }
        }
        let Some(text) = self.text.as_deref_mut() else { return false };
        let before = text.at;
        match text.next() {
            Some((token, ends)) if *token.text == *b"(" => {
                self.ends += ends;
                true
            }
            _ => {
                text.at = before;
                false
            }
        }
    }

    /// What a macro is given, up to the parenthesis that closes: `count` parts, the last of them all that is left with `rest`.
    fn given(&mut self, count: usize, rest: bool) -> Option<Vec<Vec<Token<'t>>>> {
        let mut parts = vec![Vec::new()];
        let mut depth = 0;
        loop {
            let token = match self.next_said() {
                Some(token) => token,
                None => {
                    let (token, ends) = self.text.as_deref_mut()?.next()?;
                    self.ends += ends;
                    token
                }
            };
            match &*token.text {
                b"(" => depth += 1,
                b")" if depth == 0 => break,
                b")" => depth -= 1,
                b"," if depth == 0 && !(rest && parts.len() == count) => {
                    parts.push(Vec::new());
                    continue;
                }
                _ => {}
            }
            parts.last_mut()?.push(token);
        }
        if count == 0 && parts.len() == 1 && parts[0].is_empty() {
            parts.clear();
        }
        // `...` may be given nothing at all, not even its comma.
        if rest && parts.len() + 1 == count {
            parts.push(Vec::new());
        }
        (parts.len() == count).then_some(parts)
    }

    /// What macro `one` says, with what it was `given` in the places of its names.
    fn filled(&self, one: &Macro<'t>, given: Vec<Vec<Token<'t>>>, known: &mut Known<'t>) -> Option<Vec<Token<'t>>> {
        let params = one.params.as_deref().unwrap_or(&[]);
        let place = |token: &Token| params.iter().position(|param| token.name && **param == *token.text);
        let is = |at: usize, sign: &[u8]| one.body.get(at).is_some_and(|token| *token.text == *sign);
        let mut full: Vec<Option<Vec<Token<'t>>>> = vec![None; given.len()];
        let mut made: Vec<Token<'t>> = Vec::with_capacity(one.body.len());
        // Whether the token before stood for nothing, which `##` joins to nothing.
        let (mut nothing, mut joins, mut left) = (true, false, false);
        let mut at = 0;
        while at < one.body.len() {
            let token = &one.body[at];
            if is(at, b"##") {
                if at == 0 || at + 1 == one.body.len() {
                    return None;
                }
                (joins, at) = (true, at + 1);
                continue;
            }
            let mut part = if one.params.is_some() && is(at, b"#") {
                // The text of what it was given, as a string of C.
                let said = &given[place(one.body.get(at + 1)?)?];
                at += 1;
                vec![Token { text: Cow::Owned(in_quotes(said)), apart: token.apart, cut: false, name: false }]
            } else if let Some(param) = place(token) {
                let mut part = if joins || is(at + 1, b"##") {
                    given[param].clone()
                } else {
                    if full[param].is_none() {
                        // Not the macro itself: what it is given does not stand in what it says yet.
                        let around: Vec<u32> = self.around.iter().copied().chain(self.said.iter().map(|(_, of)| *of)).collect();
                        let mut apart = Source { said: vec![(given[param].clone().into_iter(), NO_MACRO)], around: &around, text: None, left: false, ends: 0 };
                        full[param] = Some(apart.expanded(known)?);
                    }
                    full[param].clone()?
                };
                if let Some(first) = part.first_mut() {
                    (first.apart, first.cut) = (token.apart, true);
                }
                left = true;
                part
            } else {
                let mut token = token.clone();
                token.cut |= std::mem::take(&mut left);
                vec![token]
            };
            at += 1;
            if std::mem::take(&mut joins) {
                if part.is_empty() {
                    continue;
                }
                if !nothing {
                    let first = part.remove(0);
                    let last = made.pop()?;
                    let text = [&*last.text, &*first.text].concat();
                    let (end, name) = token_end(&text, 0)?;
                    if end != text.len() {
                        return None;
                    }
                    made.push(Token { text: Cow::Owned(text), apart: last.apart, cut: last.cut, name });
                }
                nothing = false;
            } else {
                nothing = part.is_empty();
            }
            made.extend(part);
        }
        Some(made)
    }
}

/// The line `_Pragma` says with a string.
fn line_of(string: &[u8]) -> Option<Vec<u8>> {
    let mut line = b"#pragma ".to_vec();
    let mut rest = string.strip_prefix(b"\"")?.strip_suffix(b"\"")?.iter();
    while let Some(&byte) = rest.next() {
        line.push(if byte == b'\\' { *rest.next().filter(|b| matches!(b, b'"' | b'\\'))? } else { byte });
    }
    Some(line)
}

/// Tokens as a string of C that says them, with one blank where there was any.
fn in_quotes(tokens: &[Token]) -> Vec<u8> {
    let mut text = vec![b'"'];
    for (at, token) in tokens.iter().enumerate() {
        if token.apart && at > 0 {
            text.push(b' ');
        }
        let quoted = matches!(token.text.first(), Some(b'"' | b'\''));
        for &byte in token.text.iter() {
            if quoted && matches!(byte, b'"' | b'\\') {
                text.push(b'\\');
            }
            text.push(byte);
        }
    }
    text.push(b'"');
    text
}

/// Whether an `#if`, `#ifdef` or `#ifndef` holds that says `rest` after its `word`. None for a question that is not read here.
fn holds<'t>(word: &[u8], rest: &'t [u8], known: &mut Known<'t>) -> Option<bool> {
    let tokens = tokens_of(rest)?;
    let is_known = |token: &Token| -> Option<bool> {
        let number = known.numbers.get(&*token.text);
        (token.name && number != Some(&ASKED_ELSEWHERE)).then_some(number.is_some())
    };
    if word != b"if" {
        let [name] = &tokens[..] else { return None };
        return Some(is_known(name)? == (word == b"ifdef"));
    }
    // `defined X` and `defined(X)` ask for the name itself; every other macro says what it stands for.
    let answer = |yes: bool| Token { text: Cow::Borrowed(if yes { b"1" } else { b"0" }), apart: true, cut: false, name: false };
    let mut asked = Vec::new();
    let mut at = 0;
    while let Some(token) = tokens.get(at) {
        if *token.text != *b"defined" {
            asked.push(token.clone());
            at += 1;
            continue;
        }
        let (name, taken) = match &tokens[at + 1..] {
            [open, name, close, ..] if *open.text == *b"(" && *close.text == *b")" => (name, 4),
            [name, ..] => (name, 2),
            [] => return None,
        };
        asked.push(answer(is_known(name)?));
        at += taken;
    }
    let said = Source { said: vec![(asked.into_iter(), NO_MACRO)], around: &[], text: None, left: false, ends: 0 }.expanded(known)?;
    let mut question = Question { tokens: &said, at: 0 };
    let value = question.any()?;
    (question.at == said.len()).then_some(value != 0)
}

/// What an `#if` asks, read token by token: numbers, names, `!`, `&&`, `||`, comparisons and parentheses.
struct Question<'q, 't> {
    tokens: &'q [Token<'t>],
    at: usize,
}

impl Question<'_, '_> {
    /// Takes the characters of a sign, which stand together, if they come next.
    fn takes(&mut self, sign: &[u8]) -> bool {
        let next = self.tokens.get(self.at..self.at + sign.len());
        let is = next.is_some_and(|next| next.iter().zip(sign).enumerate().all(|(at, (token, byte))| *token.text == [*byte] && (at == 0 || !token.apart && !token.cut)));
        self.at += if is { sign.len() } else { 0 };
        is
    }

    fn any(&mut self) -> Option<i64> {
        let mut value = self.all()?;
        while self.takes(b"||") {
            let other = self.all()?;
            value = i64::from(value != 0 || other != 0);
        }
        Some(value)
    }

    fn all(&mut self) -> Option<i64> {
        let mut value = self.compared()?;
        while self.takes(b"&&") {
            let other = self.compared()?;
            value = i64::from(value != 0 && other != 0);
        }
        Some(value)
    }

    fn compared(&mut self) -> Option<i64> {
        let value = self.one()?;
        for (sign, holds) in [(&b"=="[..], i64::eq as fn(&i64, &i64) -> bool), (b"!=", i64::ne), (b">=", i64::ge), (b"<=", i64::le), (b">", i64::gt), (b"<", i64::lt)] {
            if self.takes(sign) {
                let other = self.one()?;
                return Some(i64::from(holds(&value, &other)));
            }
        }
        Some(value)
    }

    fn one(&mut self) -> Option<i64> {
        if self.takes(b"!") {
            return Some(i64::from(self.one()? == 0));
        }
        if self.takes(b"(") {
            let value = self.any()?;
            return self.takes(b")").then_some(value);
        }
        let token = self.tokens.get(self.at)?;
        self.at += 1;
        // A name that is no macro is 0.
        if token.name {
            return Some(0);
        }
        let digits = std::str::from_utf8(&token.text).ok()?.trim_end_matches(['u', 'U', 'l', 'L']);
        match digits.strip_prefix("0x").or_else(|| digits.strip_prefix("0X")) {
            Some(digits) => i64::from_str_radix(digits, 16).ok(),
            None if digits.len() > 1 && digits.starts_with('0') => i64::from_str_radix(digits, 8).ok(),
            None => digits.parse().ok(),
        }
    }
}

/// The tokens of a text that came out of a preprocessor, each with its line where `lines`; a `#pragma` is one of them.
#[cfg(test)]
pub(crate) fn words(text: &[u8], lines: bool) -> Vec<(String, usize)> {
    let mut words = Vec::new();
    let mut line = 1;
    for said in text.split(|b| *b == b'\n') {
        let said = said.trim_ascii();
        if let Some(rest) = said.strip_prefix(b"#") {
            let rest = rest.trim_ascii_start();
            let digits = rest.iter().take_while(|b| b.is_ascii_digit()).count();
            match std::str::from_utf8(&rest[..digits]).unwrap().parse::<usize>() {
                Ok(number) => line = number,
                Err(_) => {
                    words.push((String::from_utf8_lossy(said).into_owned(), 0));
                    line += 1;
                }
            }
            continue;
        }
        let mut at = 0;
        while at < said.len() {
            if said[at].is_ascii_whitespace() {
                at += 1;
                continue;
            }
            let (end, _) = token_end(said, at).unwrap_or((at + 1, false));
            words.push((String::from_utf8_lossy(&said[at..end]).into_owned(), if lines { line } else { 0 }));
            at = end;
        }
        line += 1;
    }
    words
}

#[cfg(test)]
mod tests {
    use super::{taken_out, words};

    /// What comes of a text, its tokens with a blank between them.
    fn read(text: &str, macros: &str) -> Option<String> {
        let made = taken_out(text.as_bytes(), macros.as_bytes(), None)?;
        Some(words(&made, false).into_iter().map(|(word, _)| word).collect::<Vec<_>>().join(" "))
    }

    fn same(text: &str, wanted: &str) {
        let wanted: Vec<String> = words(wanted.as_bytes(), false).into_iter().map(|(word, _)| word).collect();
        assert_eq!(read(text, "").as_deref(), Some(&*wanted.join(" ")), "{text}");
    }

    /// The examples of the standard (C11 6.10.3.5), but for a `\` outside a literal, which is not read here.
    #[test]
    fn macros_are_taken_out_as_the_standard_says() {
        same(
            "#define x 3\n#define f(a) f(x * (a))\n#undef x\n#define x 2\n#define g f\n#define z z[0]\n#define h g(~\n#define m(a) a(w)\n#define w 0,1\n#define t(a) a\n\
             #define p() int\n#define q(x) x\n#define r(x,y) x ## y\n#define str(x) # x\n\
             f(y+1) + f(f(z)) % t(t(g)(0) + t)(1);\ng(x+(3,4)-w) | h 5) & m\n(f)^m(m);\np() i[q()] = { q(1), r(2,3), r(4,), r(,5), r(,) };\nchar c[2][6] = { str(hello), str() };\n",
            "f(2 * (y+1)) + f(2 * (f(2 * (z[0])))) % f(2 * (0)) + t(1);\nf(2 * (2+(3,4)-0,1)) | f(2 * (~ 5)) & f(2 * (0,1))^m(0,1);\nint i[] = { 1, 23, 4, 5, };\nchar c[2][6] = { \"hello\", \"\" };\n",
        );
        same(
            "#define str(s) # s\n#define xstr(s) str(s)\n#define debug(s, t) printf(\"x\" # s \"= %d, x\" # t \"= %s\", \\\n    x ## s, x ## t)\n#define INCFILE(n) vers ## n\n\
             #define glue(a, b) a ## b\n#define xglue(a, b) glue(a, b)\n#define HIGHLOW \"hello\"\n#define LOW LOW \", world\"\n\
             debug(1, 2);\nfputs(str(strncmp(\"abc\\0d\", \"abc\", '\\4') // this goes away\n    == 0), s);\nxstr(INCFILE(2).h)\nglue(HIGH, LOW);\nxglue(HIGH, LOW)\n",
            "printf(\"x\" \"1\" \"= %d, x\" \"2\" \"= %s\", x1, x2);\nfputs(\"strncmp(\\\"abc\\\\0d\\\", \\\"abc\\\", '\\\\4') == 0\", s);\n\"vers2.h\"\n\"hello\";\n\"hello\" \", world\"\n",
        );
        same(
            "#define t(x,y,z) x ## y ## z\nint j[] = { t(1,2,3), t(,4,5), t(6,,7), t(8,9,), t(10,,), t(,11,), t(,,12), t(,,) };\n",
            "int j[] = { 123, 45, 67, 89, 10, 11, 12, };\n",
        );
        same(
            "#define debug(...) fprintf(stderr, __VA_ARGS__)\n#define showlist(...) puts(#__VA_ARGS__)\n#define report(test, ...) ((test)?puts(#test): printf(__VA_ARGS__))\n\
             debug(\"Flag\");\ndebug(\"X = %d\\n\", x);\nshowlist(The first, second, and third items.);\nreport(x>y, \"x is %d but y is %d\", x, y);\n",
            "fprintf(stderr, \"Flag\");\nfprintf(stderr, \"X = %d\\n\", x);\nputs(\"The first, second, and third items.\");\n((x>y)?puts(\"x>y\"): printf(\"x is %d but y is %d\", x, y));\n",
        );
    }

    /// What two macros say does not grow together, nor with what stands around it; a macro says itself once, and nothing where a number
    /// has its name in it.
    #[test]
    fn what_a_macro_says_stands_by_itself() {
        let text = |text: &str, macros: &str| String::from_utf8(taken_out(text.as_bytes(), macros.as_bytes(), None).unwrap()).unwrap();
        assert_eq!(text("a = -minus;", "#define minus -1\n"), "a = - -1 ;");
        assert!(!text("one two+one one", "#define one +\n#define two one\n").contains("++"));
        same("#define v_n (sg_f->v_n)\nv_n = v_n + v_n1;\n#undef v_n\nv_n;\n", "(sg_f->v_n) = (sg_f->v_n) + v_n1;\nv_n;\n");
        same("#define e 1\nx = 0xe + 1.e + 1e+e - .5e;\n", "x = 0xe + 1.e + 1e+e - .5e;\n");
        same("#define one 1\none\"a one\" 'one' /* one */ one\n", "1 \"a one\" 'one' 1\n");
        same("#define f(x) x\nf\n(1) f f(f)(2)\n", "1 f f(2)\n");
    }

    #[test]
    fn a_part_that_does_not_hold_is_left_out() {
        let macros = "#define ONE 1\n#define NONE 0\n#define EMPTY\n#define SAID ONE\n";
        for (question, holds) in [
            ("#if ONE", true), ("#if NONE", false), ("#if NOWHERE", false), ("#ifdef EMPTY", true), ("#ifndef EMPTY", false), ("#if defined(ONE) && !defined NOWHERE", true),
            ("#if defined(NOWHERE) || NONE", false), ("#if SAID == 1 && (NONE || 0x10 > 017)", true), ("#if ONE >= 2 || ONE != 1", false), ("# if 201112L <= 201112L", true),
        ] {
            let text = format!("{question}\nyes\n#if NONE\nnever\n#elif ONE\ninside\n#else\nnever\n#endif\n#else\nno\n#endif\nafter\n");
            assert_eq!(read(&text, macros).as_deref(), Some(if holds { "yes inside after" } else { "no after" }), "{question}");
        }
        assert_eq!(read("#if NONE\na\n#elif NONE\nb\n#elif ONE\nc\n#elif ONE\nd\n#else\ne\n#endif\n", macros).as_deref(), Some("c"));
        assert_eq!(read("#if ONE\na\n#undef ONE\n#define TWO 2\n#endif\n#ifdef ONE\nb\n#endif\nTWO\n", macros).as_deref(), Some("a 2"));
        // An `#if` without its end, and an end without its `#if`.
        assert_eq!(read("#if ONE\na\n", macros), None);
        assert_eq!(read("a\n#endif\n", macros), None);
    }

    /// Every token stays in its line, for a debugger: past the lines of a call, of a comment and of what is left out, and after a
    /// `#pragma` that a macro says.
    #[test]
    fn every_token_stays_in_its_line() {
        let text = "UNROLL r\ns\n#line 7 \"a.sg\"\n#define two(a, b) a b \\\n    end\nx two(1,\n  /* a\n comment */ 2) y\n#if 0\nz\n#endif\nw UNROLL v\nu\n#line 90 \"b.sg\"\nt\n";
        let made = taken_out(text.as_bytes(), b"#define UNROLL _Pragma(\"GCC unroll 4\")\n", Some((40, "\"sg.c\""))).unwrap();
        let wanted = [("#pragma GCC unroll 4", 0), ("r", 40), ("s", 41), ("x", 9), ("1", 9), ("2", 9), ("end", 9), ("y", 11), ("w", 15), ("#pragma GCC unroll 4", 0), ("v", 15), ("u", 16), ("t", 90)];
        assert_eq!(words(&made, true), wanted.map(|(word, line)| (word.to_string(), line)));
    }

    /// What only the C compiler's own preprocessor can answer is left to it, also where a macro asks for it.
    #[test]
    fn what_is_not_read_here_is_said_so() {
        for text in [
            "#include <stdio.h>\n", "#error no\n", "int a = __LINE__;\n", "HERE\n", "#if __has_include(<stdio.h>)\n#endif\n", "#ifdef __has_builtin\n#endif\n", "#if 1 + 1\n#endif\n", "TWO(1)\n", "TWO(1, 2\n",
            "TWO(1,\n#line 3\n2)\n", "COMMA(1)\n", "NAMED(1)\n", "\"no end\n", "a \\\n b\n", "JOIN(+, x)\n", "L\"wide\"\n", "u8R\"x(a)x\"\n", "#pragma push_macro(\"TWO\")\n",
            "#define A /* a\n comment */ 1\n", "#if 0\n/* a\n#endif\n*/\n#endif\n", "#if 0\n#elifdef TWO\n#endif\n",
        ] {
            let macros = "#define HERE __FILE__\n#define TWO(a,b) a b\n#define COMMA(a,...) f(a, ## __VA_ARGS__)\n#define NAMED(rest...) rest\n#define JOIN(a,b) a ## b\n";
            assert_eq!(read(text, macros), None, "{text}");
        }
    }
}
