//! The machine code of s2n-bignum that `std` carries (choices 3115, 4420, 4422, 4427, 4428, 4433 and 4434).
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

use std::collections::HashMap;
use std::sync::LazyLock;

use crate::hacl::{files, Files};

/// The files of s2n-bignum `std` carries, by `s2n/` and their paths in `src/runtime/s2n/`. `README.md`,
/// `SHA256SUMS` and `LICENSE` at the top are not assembly.
pub(crate) static FILES: LazyLock<Files> = LazyLock::new(|| files("s2n", "s2n/").into_iter().filter(|(path, _)| path.matches('/').count() > 1).collect());

/// What stands before the assembly: how a name of C is written in it. Each name is given
/// `sg_s2n_` before its own, so that a program linked with s2n-bignum itself, or with a library
/// made of it, has no name twice.
pub const NAMES: &str = "#ifndef SG_S2N\n#if defined(__APPLE__)\n#define SG_S2N \"_sg_s2n_\"\n#else\n#define SG_S2N \"sg_s2n_\"\n#endif\n#endif\n";

/// The condition under which a file for ARM64 reaches a table of its own as ELF writes that: in the
/// files `#if defined(__ELF__)`, with the way of Mach-O for every other system.
const WITH_A_TABLE: &str = "#if defined(__ELF__) || defined(_WIN32)\n";

/// What stands for `SG_S2N` in a line until it is written as strings.
const NAME: char = NAME_BYTE as char;
const NAME_BYTE: u8 = 1;

/// A macro: its parameters, if it is written with parentheses, what it stands for, and whether that
/// joins two words (`##`).
struct Macro {
    parameters: Option<Vec<String>>,
    body: String,
    joins: bool,
}

impl Macro {
    fn new(parameters: Option<Vec<String>>, body: String) -> Macro {
        let joins = body.contains("##");
        Macro { parameters, body, joins }
    }
}

/// The macros a line is read with: those every file of its processor shares, and those of the file
/// itself, in which a name it has taken back (`#undef`) stands for none.
struct Macros {
    shared: &'static HashMap<String, Macro>,
    own: HashMap<String, Option<Macro>>,
    /// For each first letter how long the names of the macros are, a bit for each length: most words
    /// are instructions and registers, and this is all that is asked of them.
    lengths: [u32; 128],
}

impl Macros {
    fn new(shared: &'static HashMap<String, Macro>) -> Macros {
        let mut macros = Macros { shared, own: HashMap::new(), lengths: [0; 128] };
        shared.keys().for_each(|name| macros.known(name));
        macros
    }

    /// Takes the name of a macro into `lengths`; the last bit is for every name that long or longer.
    fn known(&mut self, name: &str) {
        self.lengths[usize::from(name.as_bytes()[0])] |= 1 << name.len().min(31);
    }

    fn set(&mut self, name: String, given: Option<Macro>) {
        self.known(&name);
        self.own.insert(name, given);
    }

    /// The macro of a word of ASCII letters, and its name.
    fn find(&self, word: &str) -> Option<(&str, &Macro)> {
        if self.lengths[usize::from(word.as_bytes()[0])] & (1 << word.len().min(31)) == 0 {
            return None;
        }
        match self.own.get_key_value(word) {
            Some((name, given)) => given.as_ref().map(|given| (name.as_str(), given)),
            None => self.shared.get_key_value(word).map(|(name, given)| (name.as_str(), given)),
        }
    }
}

/// The text at `path` (`s2n/arm/p256/p256_montjadd.S`), if it is one of these files.
pub fn find(path: &str) -> Option<&'static (&'static str, &'static str)> {
    FILES.iter().find(|(name, _)| *name == path)
}

/// The macros all files of a processor share, from the header they include: those that stand
/// outside its conditions. The others name the system, and are done in `written` or here: a line
/// that ends (`__LF`), and the instruction an indirect jump may land on, which is written always,
/// as the header does by itself.
fn shared(path: &str) -> &'static HashMap<String, Macro> {
    fn of(header: &str) -> HashMap<String, Macro> {
        let (_, text) = find(header).expect("the header of the files of s2n-bignum");
        let mut macros = HashMap::new();
        let mut depth = 0;
        for line in lines(&bare(text)) {
            match directive(line) {
                Some(("if" | "ifdef" | "ifndef", _)) => depth += 1,
                Some(("endif", _)) => depth -= 1,
                Some(("define", rest)) if depth == 0 => macros.extend([define(rest)]),
                _ => {}
            }
        }
        let own = [("__LF", "\n"), ("AARCH64_VALID_CALL_TARGET", "hint #34"), ("_CET_ENDBR", ".byte 0xf3,0x0f,0x1e,0xfa")];
        macros.extend(own.map(|(name, body)| (name.to_string(), Macro::new(None, body.to_string()))));
        macros.insert("S2N_BN_SYMBOL".to_string(), Macro::new(Some(vec!["name".to_string()]), format!("{NAME}name")));
        macros
    }
    static ARM: LazyLock<HashMap<String, Macro>> = LazyLock::new(|| of("s2n/include/_internal_s2n_bignum_arm.h"));
    static X86: LazyLock<HashMap<String, Macro>> = LazyLock::new(|| of("s2n/include/_internal_s2n_bignum_x86_att.h"));
    if path.starts_with("s2n/arm/") { &ARM } else { &X86 }
}

/// `text` with the lines a backslash joins made one, and without the comments between `/*` and `*/`.
fn bare(text: &str) -> String {
    let joined = text.replace("\\\n", " ");
    let mut bare = String::with_capacity(joined.len());
    let mut rest = joined.as_str();
    while let Some(at) = rest.find("/*") {
        bare.push_str(&rest[..at]);
        bare.push(' ');
        rest = rest[at..].find("*/").map_or("", |end| &rest[at + end + 2..]);
    }
    bare.push_str(rest);
    bare
}

/// The lines of a text `bare` gave that hold something beside a comment.
fn lines(bare: &str) -> impl Iterator<Item = &str> {
    bare.lines().filter_map(|line| {
        let end = line.as_bytes().windows(2).position(|two| two == b"//").unwrap_or(line.len());
        Some(line[..end].trim_end()).filter(|line| !line.is_empty())
    })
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
    (name.to_string(), Macro::new(parameters, body.trim().to_string()))
}

/// How many bytes at the start of `text` are of words (`word`), or of what stands between words.
fn run(text: &str, word: bool) -> usize {
    text.bytes().position(|c| (c.is_ascii_alphanumeric() || c == b'_') != word).unwrap_or(text.len())
}

/// Writes `text` with every macro written out, and what those stand for gone over again, but for a
/// macro inside what it stands for itself (`open`), as C has it.
fn expand<'a>(text: &str, macros: &'a Macros, open: &mut Vec<&'a str>, out: &mut String) {
    let mut rest = text;
    loop {
        let between = run(rest, false);
        out.push_str(&rest[..between]);
        rest = &rest[between..];
        let Some(first) = rest.bytes().next() else { return };
        let (name, after) = rest.split_at(run(rest, true));
        rest = after;
        // A number with letters (`0x1f`, `16b`) is one word, and none of a macro's.
        let found = if first.is_ascii_digit() { None } else { macros.find(name) };
        let Some((name, found)) = found.filter(|(name, _)| !open.contains(name)) else {
            out.push_str(name);
            continue;
        };
        let start = out.len();
        match &found.parameters {
            None => {
                open.push(name);
                expand(&found.body, macros, open, out);
            }
            Some(parameters) => {
                let Some(inner) = after.trim_start().strip_prefix('(') else {
                    out.push_str(name);
                    continue;
                };
                let (given, end) = arguments(inner);
                assert_eq!(given.len(), parameters.len(), "`{name}` is given {given:?}");
                rest = &inner[end..];
                let written: Vec<String> = given
                    .iter()
                    .map(|one| {
                        let mut written = String::new();
                        expand(one, macros, open, &mut written);
                        written
                    })
                    .collect();
                let body = put(found, parameters, &given, &written);
                open.push(name);
                expand(&body, macros, open, out);
            }
        }
        open.pop();
        // Two signs that come together stay two, as the preprocessor keeps them.
        if out[..start].ends_with('-') && out[start..].starts_with('-') {
            out.insert(start, ' ');
        }
    }
}

/// What a macro is given, from after its `(`, and where what follows its `)` starts.
fn arguments(inner: &str) -> (Vec<&str>, usize) {
    let mut given = Vec::new();
    let (mut depth, mut start) = (0, 0);
    for (at, c) in inner.bytes().enumerate() {
        match c {
            b')' if depth == 0 => {
                given.push(inner[start..at].trim());
                return (given, at + 1);
            }
            b',' if depth == 0 => {
                given.push(inner[start..at].trim());
                start = at + 1;
            }
            b'(' => depth += 1,
            b')' => depth -= 1,
            _ => {}
        }
    }
    panic!("what a macro is given has no end: {inner}");
}

/// What `found` stands for with each of its `parameters` replaced by what is given for it, its macros
/// `written` out, but beside a `##`, which joins the two words on its sides as they were `given`.
fn put(found: &Macro, parameters: &[String], given: &[&str], written: &[String]) -> String {
    let mut out = String::with_capacity(found.body.len());
    let mut rest = found.body.as_str();
    let mut joins = false;
    while !rest.is_empty() {
        if found.joins {
            if let Some(after) = rest.trim_start().strip_prefix("##") {
                out.truncate(out.trim_end().len());
                rest = after.trim_start();
                joins = true;
                continue;
            }
        }
        let word = run(rest, true);
        if word == 0 {
            // Up to the next word, or one letter where a `##` may come first.
            let between = if found.joins { rest.chars().next().map_or(0, char::len_utf8) } else { run(rest, false) };
            out.push_str(&rest[..between]);
            rest = &rest[between..];
            joins = false;
            continue;
        }
        let (name, after) = rest.split_at(word);
        rest = after;
        match parameters.iter().position(|one| one == name) {
            None => out.push_str(name),
            Some(at) if joins || found.joins && after.trim_start().starts_with("##") => out.push_str(given[at]),
            Some(at) => out.push_str(&written[at]),
        }
        joins = false;
    }
    out
}

/// Writes the file at `path` as assembly at the level of a file of C, a line a line. Each function
/// it gives is hidden, as those of HACL\*'s assembly are, and the note of the stack is left out:
/// the C compiler writes one for the whole file. A macro of the assembler is forgotten where its
/// file ends, since the next file, which would be assembled by itself, may define another of that
/// name.
pub fn written(path: &str, text: &str, out: &mut String) {
    /// The strings of a line, a name among them given by `SG_S2N`, with one blank between two words.
    fn line_of(line: &str, out: &mut String) {
        for line in line.split('\n') {
            out.push('"');
            for (at, word) in line.split_ascii_whitespace().enumerate() {
                if at > 0 {
                    out.push(' ');
                }
                let mut rest = word;
                while let Some(at) = rest.bytes().position(|c| matches!(c, b'\\' | b'"' | NAME_BYTE)) {
                    out.push_str(&rest[..at]);
                    out.push_str(match rest.as_bytes()[at] {
                        b'\\' => "\\\\",
                        b'"' => "\\\"",
                        _ => "\" SG_S2N \"",
                    });
                    rest = &rest[at + 1..];
                }
                out.push_str(rest);
            }
            out.push_str("\\n\"\n");
        }
    }
    let mut macros = Macros::new(shared(path));
    let mut assembler = Vec::new();
    let mut whole = String::new();
    out.push_str("__asm__(\n");
    let bare_text = bare(text);
    let mut all = lines(&bare_text).peekable();
    while let Some(line) = all.next() {
        match directive(line) {
            Some(("include", _)) => continue,
            Some(("define", rest)) => {
                let (name, given) = define(rest);
                macros.set(name, Some(given));
                continue;
            }
            Some(("undef", name)) => {
                macros.set(name.to_string(), None);
                continue;
            }
            // The calling convention of 64-bit Windows, which the files ask for by a name of their own.
            Some(("if", "WINDOWS_ABI")) => {
                out.push_str("#if defined(_WIN64)\n");
                continue;
            }
            // A file for ARM64 reaches a table of its own as ELF writes that or as Mach-O does, and the
            // assembler of Windows reads the first of the two (choice 4428).
            Some(("if", "defined(__ELF__)")) if all.peek().is_some_and(|next| next.trim_start().starts_with("adrp ")) => {
                out.push_str(WITH_A_TABLE);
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
        // A file says for which processor it is written, and the assembler would hold what comes after it in
        // the one file of C to that; it is told of the instructions alone, beside those it knows.
        if let Some(extension) = bare.strip_prefix(".arch armv8-a+") {
            line_of(&format!(".arch_extension {extension}"), out);
            continue;
        }
        assert!(!bare.starts_with(".arch"), "a processor `written` does not know: {bare}");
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
        if let Some(rest) = bare.strip_prefix(".macro ") {
            assembler.push(rest.split([' ', '\t', ',']).find(|word| !word.is_empty()).expect("the name of a macro").to_string());
        }
        whole.clear();
        expand(bare, &macros, &mut Vec::new(), &mut whole);
        line_of(&whole, out);
    }
    for name in assembler {
        line_of(&format!(".purgem {name}"), out);
    }
    line_of(".text", out);
    out.push_str(");\n");
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    /// Every file is the one `SHA256SUMS` names, byte for byte, and it names no other: a file of
    /// s2n-bignum changes only with its line there (choice 4420).
    #[test]
    fn the_files_are_those_of_the_commit() {
        let sums = include_str!("runtime/s2n/SHA256SUMS");
        let listed: Vec<(&str, &str)> = sums.lines().map(|line| line.split_once("  ").expect("a hash, two spaces, a path")).collect();
        let mut files: Vec<(&str, &str)> = FILES.iter().map(|(path, text)| (path.strip_prefix("s2n/").unwrap(), *text)).collect();
        files.push(("LICENSE", crate::std_c::S2N_LICENSE));
        files.push(("NOTICE", crate::std_c::S2N_NOTICE));
        files.sort();
        assert_eq!(listed.iter().map(|(_, path)| *path).collect::<Vec<_>>(), files.iter().map(|(path, _)| *path).collect::<Vec<_>>(), "`SHA256SUMS` names the files of `src/runtime/s2n/`, in order");
        for ((sum, path), (_, text)) in listed.iter().zip(&files) {
            let mut hash = crate::sha256::Sha256::default();
            hash.update(text.as_bytes());
            assert_eq!(*sum, crate::sha256::hex(&hash.finish()), "{path} is not the file `SHA256SUMS` names");
            assert!(!text.contains('\r'), "{path} has a line that ends in \\r\\n");
        }
    }

    /// Every file of the two processors is in a C file of `std`.
    #[test]
    fn every_file_is_used() {
        let all: String = crate::hacl::UNITS.iter().map(|(_, text)| *text).collect();
        for (path, _) in FILES.iter().filter(|(path, _)| path.ends_with(".S")) {
            assert!(all.contains(&format!("#include \"{path}\"")), "{path} is in no C file of `std`: nothing uses it");
        }
    }

    /// What is written of a file has none of its macros left, nor two words still to be joined: the
    /// assembler would read either as a name of its own.
    #[test]
    fn every_macro_is_written_out() {
        for (path, text) in FILES.iter().filter(|(path, _)| path.ends_with(".S")) {
            let mut out = String::new();
            written(path, text, &mut out);
            for left in ["S2N_", "CFI_", "__LF", "##"] {
                let line = out.lines().find(|line| line.contains(left));
                assert!(line.is_none(), "a macro of s2n-bignum is left in {path}: {line:?}");
            }
        }
    }

    /// A folder of its own for the programs of a test, and the C compiler, or none where there is none.
    pub(crate) fn place(name: &str) -> Option<(PathBuf, String)> {
        let cc = crate::cc::compiler().ok().filter(|cc| Command::new(cc).arg("--version").output().is_ok_and(|out| out.status.success()))?;
        let dir = std::env::temp_dir().join(format!("sg-s2n-{name}-{}", std::process::id()));
        _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Some((dir, cc))
    }

    /// What a program built from `sources` prints; the C compiler and the program have to be content.
    pub(crate) fn printed(dir: &Path, cc: &str, name: &str, flags: &[&str], sources: &[PathBuf], words: &[&str]) -> String {
        let program = dir.join(crate::cc::program_file(name));
        // `_GNU_SOURCE` as every program has it on Linux: HACL\*'s C asks for what C11 alone has not there.
        let built = Command::new(cc).current_dir(dir).args(["-std=c11", "-D_GNU_SOURCE"]).args(flags).arg("-o").arg(&program).args(sources).output().unwrap();
        assert!(built.status.success(), "the C compiler did not take {name}:\n{}", String::from_utf8_lossy(&built.stderr));
        let ran = Command::new(&program).args(words).output().unwrap();
        let said = String::from_utf8_lossy(&ran.stdout).replace("\r\n", "\n");
        assert!(ran.status.success(), "{name} ended with {}:\n{said}{}", ran.status, String::from_utf8_lossy(&ran.stderr));
        said
    }

    /// What `written` makes of a file is the machine code the C compiler makes of the file itself,
    /// byte for byte: the code that is proven is the code that runs (choice 4420). Each is put
    /// between two names in one program, which compares them.
    ///
    /// A file with a table of its own (those of Ed25519, choice 4428) keeps it in another section of the
    /// program where the system has one for it, and its code holds how far away the table lies, which no
    /// two copies in one program have the same. So here the table of both copies follows their code, as it
    /// does on Windows, in the section of the code: its bytes are compared with the code's, and how far it
    /// lies is the same in both.
    #[test]
    fn the_machine_code_is_that_of_the_files() {
        let arm = cfg!(target_arch = "aarch64");
        if !arm && !cfg!(target_arch = "x86_64") {
            return;
        }
        let Some((dir, cc)) = place("code") else { return };
        let folder = if arm { "s2n/arm/" } else { "s2n/x86_att/" };
        let mut files: Vec<(&str, String)> = Vec::new();
        for (path, text) in FILES.iter() {
            let at = dir.join(path);
            std::fs::create_dir_all(at.parent().unwrap()).unwrap();
            // The header for x86-64 has the kind and the size of a function written on Windows too, whose
            // assembler knows neither; the one for ARM64 leaves them out there.
            let elf = [" .type name, %function", " .size S2N_BN_SYMBOL(name), .-S2N_BN_SYMBOL(name)"];
            let text = if cfg!(windows) { elf.iter().fold(text.to_string(), |text, line| text.replace(line, "")) } else { text.to_string() };
            let text = text.replace(".section .rodata\n", ".text\n").replace(".const_data\n", ".text\n");
            // The file itself reaches its table on Windows the way `written` makes it do there.
            let itself = if cfg!(windows) { text.replace("#if defined(__ELF__)\n        adrp ", &format!("{WITH_A_TABLE}        adrp ")) } else { text.clone() };
            std::fs::write(at, itself).unwrap();
            if path.starts_with(folder) {
                files.push((path, text));
            }
        }
        assert!(files.iter().any(|(_, text)| text.contains("_constant):")), "no file has a table, so this test holds none");
        let mut ours = String::from(NAMES);
        let (mut names, mut rows) = (String::new(), String::new());
        let mut sources = Vec::new();
        // Where a file starts is as far into a page of memory in both (`.p2align 12`), since ARM64 reaches a
        // table by the page it is in; that is further apart than any file asks for (`.balign 32`), so none
        // is given bytes to fill it up that the other has not.
        let edge = |name: &str| format!("__asm__(\".text\\n.p2align 12\\n.globl \" SG_S2N \"{name}\\n\" SG_S2N \"{name}:\\n\");\n");
        for (i, (path, text)) in files.iter().enumerate() {
            ours.push_str(&edge(&format!("ours_{i}")));
            written(path, text, &mut ours);
            ours.push_str(&edge(&format!("ours_end_{i}")));
            // The macros of a file are its own, so each is assembled by itself.
            let source = dir.join(format!("theirs_{i}.S"));
            let label = |name: &str| format!(".text\n.p2align 12\n.globl EDGE({name})\nEDGE({name}):\n");
            std::fs::write(&source, format!("#ifdef __APPLE__\n#define EDGE(name) _##name\n#else\n#define EDGE(name) name\n#endif\n{}#include \"{path}\"\n{}#if defined(__ELF__)\n.section .note.GNU-stack,\"\",%progbits\n#endif\n", label(&format!("theirs_{i}")), label(&format!("theirs_end_{i}")))).unwrap();
            sources.push(source);
            names.push_str(&format!("extern const unsigned char sg_s2n_ours_{i}[], sg_s2n_ours_end_{i}[], theirs_{i}[], theirs_end_{i}[];\n"));
            rows.push_str(&format!("    {{ \"{path}\", sg_s2n_ours_{i}, sg_s2n_ours_end_{i}, theirs_{i}, theirs_end_{i} }},\n"));
        }
        std::fs::write(dir.join("ours.c"), ours).unwrap();
        let main = "    int wrong = 0;\n    for (size_t i = 0; i < sizeof files / sizeof *files; i++) {\n        size_t length = (size_t)(files[i].end - files[i].ours), wanted = (size_t)(files[i].their_end - files[i].theirs);\n        if (length < 32 || length != wanted || memcmp(files[i].ours, files[i].theirs, length) != 0) {\n            printf(\"%s: %zu bytes, and %zu of the file itself\\n\", files[i].path, length, wanted);\n            wrong = 1;\n        }\n    }\n    printf(\"%zu files\\n\", sizeof files / sizeof *files);\n    return wrong;\n";
        std::fs::write(dir.join("main.c"), format!("#include <stdio.h>\n#include <string.h>\n{names}static const struct {{ const char *path; const unsigned char *ours, *end, *theirs, *their_end; }} files[] = {{\n{rows}}};\nint main(void) {{\n{main}}}\n")).unwrap();
        sources.extend([dir.join("ours.c"), dir.join("main.c")]);
        // GCC is free to put what stands at the level of a file in another order, but for this.
        let mut flags = vec!["-I", "s2n/include", "-I", ".", "-O0"];
        if cfg!(windows) {
            flags.push("-DWINDOWS_ABI=1");
        }
        assert_eq!(printed(&dir, &cc, "code", &flags, &sources, &[]), format!("{} files\n", files.len()));
        _ = std::fs::remove_dir_all(&dir);
    }

    /// The forms of the arithmetic in the C file of `std` at `unit` give the same for the same numbers: what
    /// this processor runs, what one without its newest instructions does (`SG_NO_HARDWARE`), and HACL\*'s C
    /// (`SG_NO_ASSEMBLY`). `program` prints a sum for each of its functions, `lines` of them, after as many
    /// rounds as it is told, more than `rounds` where the variable of the environment `longer` says so.
    fn forms_agree(name: &str, unit: &str, program: &str, lines: usize, rounds: u32, longer: &str) {
        let Some((dir, cc)) = place(name) else { return };
        let unit = crate::std_c::text(&crate::std_c::path("crypto", unit).unwrap()).unwrap();
        let source = dir.join(format!("{name}.c"));
        std::fs::write(&source, format!("{unit}\n{program}")).unwrap();
        let rounds = std::env::var(longer).unwrap_or_else(|_| rounds.to_string());
        let forms: [(&str, &[&str]); 3] = [("machine code", &["-O2"]), ("machine code of another processor", &["-O2", "-DSG_NO_HARDWARE"]), ("C", &["-O2", "-DSG_NO_ASSEMBLY"])];
        let given = std::thread::scope(|scope| {
            let running: Vec<_> = forms.iter().enumerate().map(|(i, (_, flags))| scope.spawn({
                let (dir, cc, source, rounds) = (&dir, &cc, &source, &rounds);
                move || printed(dir, cc, &format!("{name}-{i}"), flags, std::slice::from_ref(source), &[rounds])
            })).collect();
            running.into_iter().map(|one| one.join().unwrap()).collect::<Vec<_>>()
        });
        assert_eq!(given[0].lines().count(), lines, "{}", given[0]);
        for (i, (form, _)) in forms.iter().enumerate() {
            assert_eq!(given[0], given[i], "the {form} gives other numbers than the machine code");
        }
        _ = std::fs::remove_dir_all(&dir);
    }

    /// The arithmetic of P-256 (choice 4420), whose tables hold the points they stand for too.
    #[test]
    fn the_forms_of_p256_agree() {
        forms_agree("p256", "./s2n/p256.c", include_str!("../tests/arithmetic/p256.c"), 7, 400, "SG_P256_ROUNDS");
    }

    /// The arithmetic of RSA (choice 4427), whose functions write nowhere but where they are told to.
    #[test]
    fn the_forms_of_rsa_agree() {
        forms_agree("rsa", "./s2n/rsa.c", include_str!("../tests/arithmetic/rsa.c"), 10, 20, "SG_RSA_ROUNDS");
    }

    /// The arithmetic of Ed25519 (choice 4428), whose signatures hold and whose spoiled ones do not, also
    /// under a key that is no multiple of the base point.
    #[test]
    fn the_forms_of_ed25519_agree() {
        forms_agree("ed25519", "./s2n/ed25519.c", include_str!("../tests/arithmetic/ed25519.c"), 5, 300, "SG_ED25519_ROUNDS");
    }

    /// The arithmetic of P-384 (choice 4433), whose three functions that multiply hold each other: a point by a
    /// scalar and by the product of two, and a sum of two multiples, where the two are one point, a point and its
    /// negative, or at infinity too.
    #[test]
    fn the_forms_of_p384_agree() {
        forms_agree("p384", "./s2n/p384.c", include_str!("../tests/arithmetic/p384.c"), 5, 150, "SG_P384_ROUNDS");
    }

    /// The arithmetic of X25519 (choice 4434), which the vectors of RFC 7748 and the values of small order are held
    /// to. On x86-64 the form of another processor makes a public value by the function for any point, and so from
    /// no table.
    #[test]
    fn the_forms_of_x25519_agree() {
        forms_agree("x25519", "./s2n/x25519.c", include_str!("../tests/arithmetic/x25519.c"), 3, 400, "SG_X25519_ROUNDS");
    }

    /// Two C files of `std` that name one file of s2n-bignum give its function once in a program made of both.
    #[test]
    fn a_file_two_c_files_name_is_written_once() {
        let Some((dir, cc)) = place("twice") else { return };
        let units: Vec<&str> = ["./s2n/p256.c", "./s2n/rsa.c"].iter().map(|unit| crate::std_c::text(&crate::std_c::path("crypto", unit).unwrap()).unwrap()).collect();
        assert!(units.iter().all(|unit| unit.contains("bignum_modadd:")), "the two share no file, so this test holds nothing");
        let source = dir.join("twice.c");
        std::fs::write(&source, format!("{}\n#include <stdio.h>\nint main(void) {{ puts(\"once\"); return 0; }}\n", units.join("\n"))).unwrap();
        assert_eq!(printed(&dir, &cc, "twice", &["-O0"], &[source], &[]), "once\n");
        _ = std::fs::remove_dir_all(&dir);
    }
}
