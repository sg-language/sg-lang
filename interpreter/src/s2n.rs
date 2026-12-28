//! The machine code of s2n-bignum that `std` carries (choices 3115 and 4420).
//!
//! The files of `src/runtime/s2n/` are those of one commit of s2n-bignum, byte for byte: assembly
//! for ARM64 and for x86-64 (its AT&T form, which every C compiler SG builds with reads), each a
//! function that is proven to give the number it says, and, but where its name says otherwise, in
//! a time that does not depend on the numbers it is given. A C file of `std` takes one in as it
//! does a file of HACL\* (`#include "s2n/arm/p256/p256_montjadd.S"`), and `src/hacl.rs` writes it
//! into the one file of C of a program as assembly at the level of the file (choice 3312).
//!
//! The files are written for the preprocessor of C, which does not read the strings such assembly
//! is made of. So it is done here (`written`): the macros of a file, and those of the header all
//! of them name, are written out. What depends on the system is left to the C compiler, so that
//! the C of a program is the same on each: a line of `#if` stands between the strings, and a name
//! is given by a macro, with the underscore macOS puts before it. A test holds the machine code
//! that comes of it to the machine code the C compiler makes of the file itself.

include!(concat!(env!("OUT_DIR"), "/s2n_files.rs"));

/// Its licence, of whose three (Apache-2.0, ISC and MIT-0) each may be taken, which goes with the
/// compiler as HACL\*'s does.
pub const LICENSE: &str = include_str!("runtime/s2n/LICENSE");

/// What stands before the assembly: how a name of C is written in it. Each name is given
/// `sg_s2n_` before its own, so that a program linked with s2n-bignum itself, or with a library
/// made of it, has no name twice.
pub const NAMES: &str = "#ifndef SG_S2N\n#if defined(__APPLE__)\n#define SG_S2N \"_sg_s2n_\"\n#else\n#define SG_S2N \"sg_s2n_\"\n#endif\n#endif\n";

/// What stands for `SG_S2N` in a line until it is written as strings.
const NAME: char = '\u{1}';

/// A macro: its parameters, if it is written with parentheses, and what it stands for.
struct Macro {
    parameters: Option<Vec<String>>,
    body: String,
}

/// The text at `path` (`s2n/arm/p256/p256_montjadd.S`), if it is one of these files.
pub fn find(path: &str) -> Option<&'static (&'static str, &'static str)> {
    FILES.iter().find(|(name, _)| *name == path)
}

/// The macros all files of a processor share, from the header they include: those that stand
/// outside its conditions. The others name the system, and are done in `written` or here: a line
/// that ends (`__LF`), and the instruction an indirect jump may land on, which is written always,
/// as the header does by itself.
fn shared(path: &str) -> Vec<(String, Macro)> {
    let header = if path.starts_with("s2n/arm/") { "s2n/include/_internal_s2n_bignum_arm.h" } else { "s2n/include/_internal_s2n_bignum_x86_att.h" };
    let (_, text) = find(header).expect("the header of the files of s2n-bignum");
    let mut macros = Vec::new();
    let mut depth = 0;
    for line in lines(text) {
        match directive(&line) {
            Some(("if" | "ifdef" | "ifndef", _)) => depth += 1,
            Some(("endif", _)) => depth -= 1,
            Some(("define", rest)) if depth == 0 => macros.push(define(rest)),
            _ => {}
        }
    }
    let own = [("__LF", "\n"), ("AARCH64_VALID_CALL_TARGET", "hint #34"), ("_CET_ENDBR", ".byte 0xf3,0x0f,0x1e,0xfa")];
    macros.extend(own.map(|(name, body)| (name.to_string(), Macro { parameters: None, body: body.to_string() })));
    macros.push(("S2N_BN_SYMBOL".to_string(), Macro { parameters: Some(vec!["name".to_string()]), body: format!("{NAME}name") }));
    macros
}

/// The lines of `text` with those a backslash joins made one, and without comments.
fn lines(text: &str) -> Vec<String> {
    let joined = text.replace("\\\n", " ");
    let mut bare = String::new();
    let mut rest = joined.as_str();
    while let Some(at) = rest.find("/*") {
        bare.push_str(&rest[..at]);
        bare.push(' ');
        rest = rest[at..].find("*/").map_or("", |end| &rest[at + end + 2..]);
    }
    bare.push_str(rest);
    bare.lines().map(|line| line.split("//").next().unwrap_or("").trim_end().to_string()).filter(|line| !line.trim().is_empty()).collect()
}

/// The word of a line of the preprocessor, and what follows it.
fn directive(line: &str) -> Option<(&str, &str)> {
    let rest = line.trim_start().strip_prefix('#')?.trim_start();
    let end = rest.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(rest.len());
    ["define", "undef", "include", "if", "ifdef", "ifndef", "elif", "else", "endif", "error"].contains(&&rest[..end]).then(|| (&rest[..end], rest[end..].trim()))
}

/// The macro of a `#define`, after that word. Its parameters follow its name with no blank.
fn define(rest: &str) -> (String, Macro) {
    let end = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(rest.len());
    let (name, after) = rest.split_at(end);
    let (parameters, body) = match after.strip_prefix('(') {
        Some(inner) => {
            let (names, body) = inner.split_once(')').expect("the parameters of a macro end");
            (Some(names.split(',').map(|name| name.trim().to_string()).collect()), body)
        }
        None => (None, after),
    };
    (name.to_string(), Macro { parameters, body: body.trim().to_string() })
}

/// `text` with every macro written out, and what those stand for gone over again, but for a macro
/// inside what it stands for itself (`open`), as C has it.
fn expand(text: &str, macros: &[(String, Macro)], open: &mut Vec<String>) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        let word = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(rest.len());
        if word == 0 {
            out.push(first);
            rest = &rest[first.len_utf8()..];
            continue;
        }
        let (name, after) = rest.split_at(word);
        rest = after;
        // A number with letters (`0x1f`, `16b`) is one word, and none of a macro's.
        let found = macros.iter().rev().find(|(known, _)| known == name && !open.contains(known));
        let Some((_, found)) = found.filter(|_| !first.is_ascii_digit()) else {
            out.push_str(name);
            continue;
        };
        let body = match &found.parameters {
            None => found.body.clone(),
            Some(parameters) => {
                let Some(inner) = after.trim_start().strip_prefix('(') else {
                    out.push_str(name);
                    continue;
                };
                let (given, end) = arguments(inner);
                assert_eq!(given.len(), parameters.len(), "`{name}` is given {given:?}");
                rest = &inner[end..];
                let given: Vec<String> = given.iter().map(|one| expand(one, macros, open)).collect();
                put(&found.body, parameters, &given)
            }
        };
        open.push(name.to_string());
        let body = expand(&body, macros, open);
        open.pop();
        // Two signs that come together stay two, as the preprocessor keeps them.
        if out.ends_with('-') && body.starts_with('-') {
            out.push(' ');
        }
        out.push_str(&body);
    }
    out
}

/// What a macro is given, from after its `(`, and where what follows its `)` starts.
fn arguments(inner: &str) -> (Vec<String>, usize) {
    let mut given = vec![String::new()];
    let mut depth = 0;
    for (at, c) in inner.char_indices() {
        match c {
            ')' if depth == 0 => return (given.iter().map(|one| one.trim().to_string()).collect(), at + 1),
            ',' if depth == 0 => {
                given.push(String::new());
                continue;
            }
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        given.last_mut().unwrap().push(c);
    }
    panic!("what a macro is given has no end: {inner}");
}

/// `body` with each of `parameters` replaced by what is `given` for it.
fn put(body: &str, parameters: &[String], given: &[String]) -> String {
    let mut out = String::new();
    let mut rest = body;
    while let Some(first) = rest.chars().next() {
        let word = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(rest.len()).max(first.len_utf8());
        let (name, after) = rest.split_at(word);
        out.push_str(parameters.iter().position(|one| one == name).map_or(name, |at| given[at].as_str()));
        rest = after;
    }
    out
}

/// Writes the file at `path` as assembly at the level of a file of C, a line a line. Each function
/// it gives is hidden, as those of HACL\*'s assembly are, and the note of the stack is left out:
/// the C compiler writes one for the whole file.
pub fn written(path: &str, text: &str, out: &mut String) {
    /// The strings of a line, a name among them given by `SG_S2N`.
    fn line_of(line: &str, out: &mut String) {
        for line in line.split('\n') {
            let line = line.split_whitespace().collect::<Vec<_>>().join(" ");
            assert!(!["S2N_", "CFI_", "__LF"].iter().any(|macro_| line.contains(macro_)), "a macro of s2n-bignum is left: {line}");
            let parts: Vec<String> = line.split(NAME).map(|part| format!("\"{}\"", part.replace('\\', "\\\\").replace('"', "\\\""))).collect();
            let strings = parts.join(" SG_S2N ");
            out.push_str(&strings[..strings.len() - 1]);
            out.push_str("\\n\"\n");
        }
    }
    let mut macros = shared(path);
    out.push_str("__asm__(\n");
    for line in lines(text) {
        match directive(&line) {
            Some(("include", _)) => continue,
            Some(("define", rest)) => {
                let (name, given) = define(rest);
                macros.retain(|(known, _)| *known != name);
                macros.push((name, given));
                continue;
            }
            Some(("undef", name)) => {
                macros.retain(|(known, _)| known != name);
                continue;
            }
            // The calling convention of 64-bit Windows, which the files ask for by a name of their own.
            Some(("if", "WINDOWS_ABI")) => {
                out.push_str("#if defined(_WIN64)\n");
                continue;
            }
            Some((word, rest)) => {
                out.push_str(format!("#{word} {rest}").trim_end());
                out.push('\n');
                continue;
            }
            None => {}
        }
        let bare = line.trim();
        let named = |macro_: &str| bare.strip_prefix(macro_).and_then(|rest| rest.strip_prefix('(')).and_then(|rest| rest.strip_suffix(')'));
        if bare.starts_with(".section") && bare.contains(".note.GNU-stack") || named("S2N_BN_SYM_PRIVACY_DIRECTIVE").is_some() {
            continue;
        }
        if let Some(name) = named("S2N_BN_SYM_VISIBILITY_DIRECTIVE") {
            line_of(&format!(".globl {NAME}{name}"), out);
            out.push_str("#if defined(__APPLE__)\n");
            line_of(&format!(".private_extern {NAME}{name}"), out);
            out.push_str("#elif defined(__ELF__)\n");
            line_of(&format!(".hidden {NAME}{name}"), out);
            out.push_str("#endif\n");
            continue;
        }
        let (kind, size) = (named("S2N_BN_FUNCTION_TYPE_DIRECTIVE"), named("S2N_BN_SIZE_DIRECTIVE"));
        if let Some(name) = kind.or(size) {
            // A function only its own file calls has its name as it is written, with nothing before it.
            let name = if text.contains(&format!("S2N_BN_SYMBOL({name}):")) { format!("{NAME}{name}") } else { name.to_string() };
            let elf = if kind.is_some() { format!(".type {name}, %function") } else { format!(".size {name}, .-{name}") };
            out.push_str("#if defined(__ELF__)\n");
            line_of(&elf, out);
            out.push_str("#endif\n");
            continue;
        }
        line_of(&expand(bare, &macros, &mut Vec::new()), out);
    }
    line_of(".text", out);
    out.push_str(");\n");
}
