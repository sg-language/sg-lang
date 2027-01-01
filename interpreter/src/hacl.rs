//! The C of HACL\* that `std` carries (choices 3115, 3311 and 3314).
//!
//! The files of `src/runtime/hacl/` are those of one commit of HACL\*, byte for byte, in the
//! folders its `dist/` has them in; `SHA256SUMS` there holds the hash of each, and the tests of
//! this file hold them to it. A file of `std` reaches them as a program reaches a C file of its
//! own: `extern "./hacl/chacha20poly1305.c" { ... }` names a C file beside it (`UNITS`), a few
//! `#include` lines that say which files of HACL\* it is made of.
//!
//! A program is one file of C, and the interpreter builds one for the functions of C a program
//! calls, so no file of HACL\* is given to the C compiler by its path: `whole` writes a C file of
//! `std` out whole, each `#include "..."` in it replaced by the text of the file it names, found
//! as the C compiler finds it (beside the file that names it, then in the three folders HACL\*
//! is compiled with). Every such line is replaced where it stands, inside a condition too, so the
//! C compiler takes what it would have taken from the files; the headers of the system stay as
//! `#include <...>`. A file of assembly (`.S`) is written as assembly at the level of the file
//! (choice 3312), and a C file inside a guard, so that two C files of `std` made of it give it
//! once.
//!
//! Two things of the text are changed on the way: a mask made of a secret is hidden from the
//! optimizer (`hidden`), which would otherwise be free to branch on it, and what its files show
//! each other is given `sg_` before its own name (`ours`), as that of s2n-bignum is.
//!
//! The files of fiat-crypto in `src/runtime/fiat/` (choice 3345) are taken in the same way, named
//! `fiat/p384_64.c` from a C file of `std`. Their names carry the name of the file they are in, so
//! none of them is given another, and a C file of `std` calls them by their own. Those of
//! s2n-bignum in `src/runtime/s2n/` (choices 4420, 4422, 4427, 4428, 4433 and 4434) are named `s2n/...` and written by `src/s2n.rs`;
//! those of BoringSSL in `src/runtime/boring/` (choice 4423) are named `boring/...` and written by
//! `src/boring.rs`.
//!
//! This is done once, where `sg` itself is built (choice 4590): this file and those two are part of
//! `build.rs`, which keeps what `whole` gives for `src/std_c.rs`, and of the tests. `sg` has none of
//! them in it.

use std::path::Path;
use std::sync::LazyLock;

/// The files of HACL\* `std` carries, by their paths in `src/runtime/hacl/`. `README.md`, `SHA256SUMS`
/// and `LICENSE.txt` at the top are not C.
pub(crate) static FILES: LazyLock<Files> = LazyLock::new(|| files("hacl", "").into_iter().filter(|(path, _)| path.contains('/')).collect());

/// The files of fiat-crypto `std` carries, by `fiat/` and their names in `src/runtime/fiat/`.
pub(crate) static FIAT: LazyLock<Files> = LazyLock::new(|| files("fiat", "fiat/").into_iter().filter(|(path, _)| path.ends_with(".c")).collect());

/// Files by their paths, in the order of the bytes of those, and the text of each.
pub(crate) type Files = Vec<(&'static str, &'static str)>;

/// The files in the folder `folder` of `src/runtime/` and in the folders inside it, each by `prefix`
/// and its path from there: a file taken in needs no line of Rust. They are read where `sg` is
/// built, and kept until that ends.
pub(crate) fn files(folder: &str, prefix: &str) -> Files {
    fn read(folder: &Path, prefix: &str, found: &mut Files) {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let name = format!("{prefix}{}", path.file_name().unwrap().to_str().unwrap());
            if path.is_dir() {
                read(&path, &format!("{name}/"), found);
            } else {
                let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
                found.push((name.leak(), text.leak()));
            }
        }
    }
    let mut found = Vec::new();
    read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("runtime").join(folder), prefix, &mut found);
    found.sort();
    found
}

/// The C files of `std`, each by its path from `src/std/` and its text.
pub(crate) static UNITS: &[(&str, &str)] = &[("internal/hacl/chacha20poly1305.c", include_str!("std/internal/hacl/chacha20poly1305.c")), ("internal/hacl/aesgcm.c", include_str!("std/internal/hacl/aesgcm.c")), ("crypto/s2n/p256.c", include_str!("std/crypto/s2n/p256.c")), ("internal/s2n/aesgcm.c", include_str!("std/internal/s2n/aesgcm.c")), ("crypto/s2n/ed25519.c", include_str!("std/crypto/s2n/ed25519.c")), ("crypto/s2n/p384.c", include_str!("std/crypto/s2n/p384.c")), ("crypto/s2n/rsa.c", include_str!("std/crypto/s2n/rsa.c")), ("crypto/s2n/x25519.c", include_str!("std/crypto/s2n/x25519.c"))];

/// The files the C of `std` names that are `std`'s own to write: `config.h`, which HACL\*'s `configure`
/// writes for the machine it runs on, and which says here on which processors the proven assembly is
/// compiled (choice 3331); the table of P-256; and HACL\*'s vector of 256 bits on ARM64 (choice 4424).
static OURS: &[(&str, &str)] = &[("config.h", include_str!("std/internal/hacl/config.h")), ("p256_table.h", include_str!("std/crypto/s2n/p256_table.h")), ("neon256.h", include_str!("std/internal/hacl/neon256.h"))];

/// The files HACL\* names only where they are (`__has_include`), and does not have: a line that
/// names one gives nothing, so the C compiler looks for none beside the program.
const ABSENT: [&str; 1] = ["libintvector_debug.h"];

/// The folders HACL\* is compiled with (`-I`), from `src/runtime/hacl/`.
const FOLDERS: [&str; 3] = ["gcc-compatible", "karamel/include", "karamel/krmllib/dist/minimal"];

/// The C file of `std` whose text in `UNITS` is `unit`, written out whole.
pub(crate) fn whole(unit: &'static str) -> String {
    let mut out = String::from(HIDDEN);
    if unit.contains("#include \"s2n/") {
        out.push_str(crate::s2n::NAMES);
    }
    expand("", unit, &mut Written::default(), &mut out);
    out
}

/// What hides a mask from the optimizer: its value goes through an assembly of no instructions,
/// which the C compiler has to take for one that may have made any value of it.
const HIDDEN: &str = "#ifndef SG_HACL_HIDDEN\n#define SG_HACL_HIDDEN(mask) __extension__ ({ __typeof__(mask) hidden = (mask); __asm__(\"\" : \"+r\"(hidden)); hidden; })\n#endif\n";

/// A line of HACL\* with each mask it makes hidden.
///
/// HACL\* takes one of two numbers with no branch, by a mask of all ones or all zeros:
/// `(mask & a) | (~mask & b)`. That is what the C says and not what a C compiler has to do: one
/// that sees the mask is `0 - bit` knows it has two values, and may branch on the bit. Clang does,
/// on x86-64 at `-O2` and on ARM64 at `-O3`, in the last subtraction of a product of Montgomery
/// and in the products of Karatsuba, and the path of a signature of RSA is then that of its
/// secrets.
///
/// The masks are made in two shapes: `0ULL - bit` (`0U - bit`), with a name or parentheses after
/// it, and the `return x - 1ULL;` of the functions of KaRaMeL that give one
/// (`FStar_UInt64_eq_mask`), which are not inlined, but whose two values the optimizer can carry
/// to where they are called.
fn hidden(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some((at, zero)) = ["0ULL - ", "0U - "].iter().filter_map(|zero| rest.find(zero).map(|at| (at, *zero))).min() {
        let after = &rest[at + zero.len()..];
        let bit = if after.starts_with('(') {
            after.find(')').map_or(0, |end| end + 1)
        } else {
            after.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(after.len())
        };
        let end = at + zero.len() + bit;
        // `10U - n` is a count.
        let zero_alone = !rest[..at].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_');
        if zero_alone && bit > 0 {
            out.push_str(&format!("{}SG_HACL_HIDDEN({})", &rest[..at], &rest[at..end]));
        } else {
            out.push_str(&rest[..end]);
        }
        rest = &rest[end..];
    }
    let given = rest.trim_end().strip_suffix(';').filter(|given| given.ends_with(" - 1ULL") || given.ends_with(" - 1U"));
    match given.and_then(|given| given.split_once("return ")) {
        Some((before, mask)) if before.trim().is_empty() => out.push_str(&format!("{before}return SG_HACL_HIDDEN({mask});\n")),
        _ => out.push_str(rest),
    }
    out
}

/// `path` without its `.` and `..`, as the table of the files names it.
fn plain(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            _ => parts.push(part),
        }
    }
    parts.join("/")
}

/// The file an `#include "name"` in a file of `folder` names: beside that file, then in the
/// folders HACL\* is compiled with; `fiat/...` is a file of fiat-crypto, `s2n/...` one of
/// s2n-bignum, and `boring/...` one of BoringSSL.
fn find(folder: &str, name: &str) -> Option<&'static (&'static str, &'static str)> {
    let places = std::iter::once(folder).chain(FOLDERS).map(|base| plain(&format!("{base}/{name}")));
    places
        .filter_map(|place| FILES.iter().find(|(path, _)| *path == place))
        .next()
        .or_else(|| FIAT.iter().find(|(path, _)| *path == name))
        .or_else(|| crate::s2n::find(name))
        .or_else(|| crate::boring::find(name))
        .or_else(|| OURS.iter().find(|(ours, _)| *ours == name))
}

/// A file of assembly as C: assembly at the level of the file, a line a line (choice 3312). A
/// program is one file of C, so the assembly goes into it and not beside it. Each name it gives
/// is hidden (`.hidden` in an ELF file, `.private_extern` in a Mach-O one), since the C
/// compiler's own hiding does not reach assembly and a shared library would give the names out;
/// a COFF file gives out only what it is told to. The note of the stack is left out: the C
/// compiler writes one for the whole file. The assembly ends where code goes on.
fn assembly(path: &str, text: &str, out: &mut String) {
    let hide = if path.ends_with("-linux.S") {
        Some(".hidden")
    } else if path.ends_with("-darwin.S") {
        Some(".private_extern")
    } else {
        None
    };
    fn line_of(line: &str, out: &mut String) {
        out.push('"');
        for c in line.chars() {
            if c == '\\' || c == '"' {
                out.push('\\');
            }
            out.push(c);
        }
        out.push_str("\\n\"\n");
    }
    out.push_str("__asm__(\n");
    for line in text.lines() {
        if line.starts_with(".section .note.GNU-stack") {
            continue;
        }
        line_of(&ours(line), out);
        if let (Some(hide), Some(name)) = (hide, line.strip_prefix(".global ")) {
            line_of(&format!("{hide} {}", ours(name.trim())), out);
        }
    }
    line_of(".text", out);
    out.push_str(");\n");
}

/// A line of HACL\* with `sg_` before each name its files show each other, and in front of no other: a
/// program linked with HACL\* itself, or with a library made of it, has no name twice, and a library
/// of SG keeps to itself what starts so (`cc::hide`).
fn ours(line: &str) -> String {
    /// The functions of its assembly, without the underscore macOS puts before a name.
    static ASSEMBLY: LazyLock<Vec<&str>> = LazyLock::new(|| {
        let lines = FILES.iter().filter(|(path, _)| path.ends_with(".S")).flat_map(|(_, text)| text.lines());
        let mut names: Vec<&str> = lines.filter_map(|line| line.strip_prefix(".global ")).map(|name| name.trim().trim_start_matches('_')).collect();
        names.sort_unstable();
        names.dedup();
        names
    });
    let part = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut out = String::with_capacity(line.len() + 16);
    let mut rest = line;
    while let Some(start) = rest.find(part) {
        let end = rest[start..].find(|c| !part(c)).map_or(rest.len(), |length| start + length);
        let word = &rest[start..end];
        let name = word.trim_start_matches('_');
        let shown = word.starts_with("Hacl_") || word.starts_with("EverCrypt_") || ASSEMBLY.binary_search(&name).is_ok();
        out.push_str(&rest[..end - name.len()]);
        out.push_str(if shown { "sg_" } else { "" });
        out.push_str(name);
        rest = &rest[end..];
    }
    out + rest
}

/// The name a C file of HACL\* is held to one reading by: two C files of `std` that a program
/// takes in may both be made of it (the C of AES-GCM is made of that of ChaCha20-Poly1305), and a
/// C file has no guard of its own.
fn once(path: &str) -> String {
    let name: String = path.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_uppercase() } else { '_' }).collect();
    format!("SG_HACL_{name}")
}

/// The names a C file of HACL\* keeps to itself (`static`): its functions and tables that no
/// other file sees. Two files give the same name to functions of their own (`fmul0` and
/// `point_double` in those of P-256, Ed25519 and Curve25519), which in the one file of C of a
/// program would be one name defined twice, so each is given a name of that file's own.
/// KaRaMeL writes a declaration with `static` at the start of a line and its name before the
/// first `(`, `[`, `=` or `;`, on that line or a few lines down.
fn statics(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut names = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        if !line.starts_with("static ") && *line != "static" {
            continue;
        }
        let mut head = String::new();
        for next in &lines[at..] {
            head.push_str(next);
            head.push(' ');
            if next.contains(['(', '[', '=', ';']) {
                break;
            }
        }
        let end = head.find(['(', '[', '=', ';']).unwrap_or(head.len());
        let name = head[..end].trim_end().rsplit(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).next().unwrap_or("");
        assert!(!name.is_empty() && name != "static", "a declaration with `static` whose name is not found: {line}");
        names.push(name.to_string());
    }
    names
}

/// Whether a header keeps itself from being read twice with `#pragma once`, its first line of the
/// preprocessor. In the one file of C of a program that line keeps nothing, so the header is
/// written inside a guard of its own instead.
fn once_only(text: &str) -> bool {
    text.lines().map(str::trim).find(|line| line.starts_with('#')) == Some("#pragma once")
}

/// The name between the quotes of an `#include "..."` line.
fn included(line: &str) -> Option<&str> {
    let rest = line.trim_start().strip_prefix('#')?.trim_start().strip_prefix("include")?.trim_start();
    rest.strip_prefix('"')?.split('"').next()
}

/// Whether a header keeps itself from being read twice: its first line that is not a comment
/// asks whether a name is defined, and the next defines it.
fn guarded(text: &str) -> bool {
    let mut lines = text.lines().map(str::trim).filter(|line| line.starts_with('#'));
    match (lines.next().and_then(|line| line.strip_prefix("#ifndef ")), lines.next().and_then(|line| line.strip_prefix("#define "))) {
        (Some(asked), Some(defined)) => asked.trim() == defined.trim(),
        _ => false,
    }
}

/// Goes past a line of the preprocessor: what was read under a condition is forgotten where its
/// branch ends, since only the C compiler knows whether it was read. `branches` holds, for each
/// condition the line is in, how many headers had been read before it, and none for the guard of
/// the file itself: the first condition of a file that has one (`own`), whose headers are read
/// wherever the file is.
fn past(line: &str, own: &mut bool, branches: &mut Vec<Option<usize>>, read: &mut Vec<&'static str>) {
    let Some(word) = line.trim_start().strip_prefix('#').map(str::trim_start) else { return };
    if word.starts_with("if") {
        branches.push((!std::mem::take(own)).then_some(read.len()));
    } else if word.starts_with("el") {
        read.truncate(branches.last().copied().flatten().unwrap_or(read.len()));
    } else if word.starts_with("endif") {
        read.truncate(branches.pop().flatten().unwrap_or(read.len()));
    }
}

/// What is being written out, and what has been.
#[derive(Default)]
struct Written {
    /// The files being written out, the innermost last.
    open: Vec<&'static str>,
    /// The headers with a guard that the C compiler has read if it reads what is written now:
    /// their guards are defined.
    read: Vec<&'static str>,
}

/// Writes `text`, the file at `path`, with each `#include "..."` line replaced by its file.
///
/// A header is written out once where that changes nothing for the C compiler: one with a guard
/// that was read before has its guard defined, so a later line that names it gives nothing. The
/// headers also include each other in rings, which their guards end the same way: a file named
/// again while it is being written out gives nothing. What is named under a condition is read for
/// the rest of that branch only (`past`), and written out again after it.
fn expand(path: &'static str, text: &'static str, written: &mut Written, out: &mut String) {
    let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
    let mut own = guarded(text);
    let mut branches = Vec::new();
    // A C file of HACL\* gives its own names to what it keeps to itself, from after the files it
    // includes (all at its top) to its end. One of fiat-crypto keeps its names, which carry the
    // name of its file, so that the C file of `std` that includes it calls them.
    let kept = if path.ends_with(".c") && !path.starts_with("fiat/") { statics(text) } else { Vec::new() };
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let start = lines.iter().rposition(|line| included(line).is_some()).map_or(0, |at| at + 1);
    let guard = once_only(text).then(|| once(path));
    if let Some(guard) = &guard {
        out.push_str(&format!("#ifndef {guard}\n#define {guard}\n"));
    }
    written.open.push(path);
    for (at, line) in lines.into_iter().enumerate() {
        if at == start {
            for name in &kept {
                out.push_str(&ours(&format!("#define {name} {}_{name}\n", once(path))));
            }
        }
        if guard.is_some() && line.trim() == "#pragma once" {
            continue;
        }
        let Some(name) = included(line) else {
            past(line, &mut own, &mut branches, &mut written.read);
            out.push_str(&ours(&hidden(line)));
            continue;
        };
        if ABSENT.contains(&name) {
            continue;
        }
        let (inner, file) = *find(folder, name).unwrap_or_else(|| panic!("`{name}`, which `{path}` includes, is not in `src/runtime/hacl/` or `src/runtime/fiat/`"));
        if inner.starts_with("s2n/") {
            // Two C files of `std` that a program takes in may name the same function.
            let name = once(inner);
            out.push_str(&format!("#ifndef {name}\n#define {name}\n"));
            crate::s2n::written(inner, file, out);
            out.push_str("#endif\n");
            continue;
        }
        if inner.starts_with("boring/") {
            crate::boring::written(inner, file, out);
            continue;
        }
        if inner.ends_with(".S") {
            assembly(inner, file, out);
            continue;
        }
        if inner.ends_with(".c") {
            // Read once in the one file of C of a program, whichever C file of `std` names it
            // first. Where it is not read here it was read before, and its headers with it.
            let name = once(inner);
            out.push_str(&format!("#ifndef {name}\n#define {name}\n"));
            expand(inner, file, written, out);
            if !out.ends_with('\n') {
                out.push('\n');
            }
            out.push_str("#endif\n");
            continue;
        }
        if written.read.contains(&inner) {
            continue;
        }
        if written.open.contains(&inner) {
            assert!(guarded(file) || once_only(file), "`{inner}` includes itself and has no guard");
            continue;
        }
        expand(inner, file, written, out);
        if !out.ends_with('\n') {
            out.push('\n');
        }
        if guarded(file) || once_only(file) {
            written.read.push(inner);
        }
    }
    if !out.ends_with('\n') {
        out.push('\n');
    }
    for name in &kept {
        out.push_str(&ours(&format!("#undef {name}\n")));
    }
    if guard.is_some() {
        out.push_str("#endif\n");
    }
    written.open.pop();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every file is the one `SHA256SUMS` names, byte for byte, and it names no other: a file
    /// of HACL\* changes only with its line there (choice 3311).
    #[test]
    fn the_files_are_those_of_the_commit() {
        let sums = include_str!("runtime/hacl/SHA256SUMS");
        let listed: Vec<(&str, &str)> = sums.lines().map(|line| line.split_once("  ").expect("a hash, two spaces, a path")).collect();
        let hash = |text: &str| {
            let mut sum = crate::sha256::Sha256::default();
            sum.update(text.as_bytes());
            crate::sha256::hex(&sum.finish())
        };
        let mut files = FILES.clone();
        files.push(("LICENSE.txt", crate::std_c::HACL_LICENSE));
        files.sort();
        assert_eq!(listed.iter().map(|(_, path)| *path).collect::<Vec<_>>(), files.iter().map(|(path, _)| *path).collect::<Vec<_>>(), "`SHA256SUMS` names the files of `src/runtime/hacl/`, in order");
        for ((sum, path), (_, text)) in listed.iter().zip(&files) {
            assert_eq!(*sum, hash(text), "{path} is not the file `SHA256SUMS` names");
            assert!(!text.contains('\r'), "{path} has a line that ends in \\r\\n");
        }
    }

    /// The files of fiat-crypto are those of its commit in the same way (choice 3345).
    #[test]
    fn the_files_of_fiat_are_those_of_the_commit() {
        let sums = include_str!("runtime/fiat/SHA256SUMS");
        let listed: Vec<(&str, &str)> = sums.lines().map(|line| line.split_once("  ").expect("a hash, two spaces, a path")).collect();
        let hash = |text: &str| {
            let mut sum = crate::sha256::Sha256::default();
            sum.update(text.as_bytes());
            crate::sha256::hex(&sum.finish())
        };
        let mut files: Vec<(&str, &str)> = FIAT.iter().map(|(path, text)| (path.strip_prefix("fiat/").unwrap(), *text)).collect();
        files.push(("AUTHORS", crate::std_c::FIAT_AUTHORS));
        files.push(("LICENSE-MIT", crate::std_c::FIAT_LICENSE));
        files.sort();
        assert_eq!(listed.iter().map(|(_, path)| *path).collect::<Vec<_>>(), files.iter().map(|(path, _)| *path).collect::<Vec<_>>(), "`SHA256SUMS` names the files of `src/runtime/fiat/`, in order");
        for ((sum, path), (_, text)) in listed.iter().zip(&files) {
            assert_eq!(*sum, hash(text), "{path} is not the file `SHA256SUMS` names");
            assert!(!text.contains('\r'), "{path} has a line that ends in \\r\\n");
        }
    }

    /// What the files of HACL\* show each other is written out with `sg_` before it, in C and in assembly, and nothing else is.
    #[test]
    fn every_name_shown_is_ours() {
        assert_eq!(ours("  Hacl_Chacha20_chacha20_encrypt(len, out, text);\n"), "  sg_Hacl_Chacha20_chacha20_encrypt(len, out, text);\n");
        assert_eq!(ours("#ifndef __Hacl_Chacha20_H // EverCrypt_AEAD_free\n"), "#ifndef __Hacl_Chacha20_H // sg_EverCrypt_AEAD_free\n");
        assert_eq!(ours("_gcm128_encrypt_opt:"), "_sg_gcm128_encrypt_opt:");
        assert_eq!(ours("  __m128i x = check_avx() + ___y;"), "  __m128i x = sg_check_avx() + ___y;");
        assert_eq!(ours(""), "");
    }

    /// Every mask HACL\* makes is written out hidden from the optimizer, and nothing else of its
    /// text is changed but the names it shows (`ours`): the C without what hides them is the C of the files.
    #[test]
    fn every_mask_is_hidden() {
        assert_eq!(hidden("  uint64_t c2 = 0ULL - c00;\n"), "  uint64_t c2 = SG_HACL_HIDDEN(0ULL - c00);\n");
        assert_eq!(hidden("    uint32_t odd = 0U - (us & 1U);\n"), "    uint32_t odd = SG_HACL_HIDDEN(0U - (us & 1U));\n");
        assert_eq!(hidden("    x = ((0U - c0) & t[i]) | (~(0U - c0) & u[i]);\n"), "    x = ((SG_HACL_HIDDEN(0U - c0)) & t[i]) | (~(SG_HACL_HIDDEN(0U - c0)) & u[i]);\n");
        assert_eq!(hidden("  return xnx - 1ULL;\n"), "  return SG_HACL_HIDDEN(xnx - 1ULL);\n");
        assert_eq!(hidden("  x = load(tmp + (10U - i - 1U) * 8U);\n"), "  x = load(tmp + (10U - i - 1U) * 8U);\n");
        let mut masks = 0;
        for (path, text) in FILES.iter().filter(|(path, _)| !path.ends_with(".S")) {
            let changed: String = text.split_inclusive('\n').map(hidden).collect();
            masks += changed.matches("SG_HACL_HIDDEN(").count();
            // A mask left in sight: a `0 - x`, with or without blanks, that nothing hides.
            for (line, was) in changed.lines().zip(text.lines()) {
                let bare: String = line.replace("SG_HACL_HIDDEN(0", "").split_whitespace().collect();
                let found = ["0ULL-", "0U-"].iter().any(|zero| bare.match_indices(zero).any(|(at, _)| !bare[..at].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_')));
                assert!(!found, "{path} makes a mask that is not hidden: {was}");
            }
            assert_eq!(changed.replace("SG_HACL_HIDDEN(", "").replace(')', ""), text.replace(')', ""), "{path} is changed in more than its masks");
        }
        assert_eq!(masks, 42, "the masks of the files, counted: a new file of HACL\\* may make them in another shape");
    }

    /// The vector of 32 bytes that HACL\*'s C of ChaCha20 and Poly1305 is written over means the same on
    /// ARM64, where `std` makes it of two registers of NEON (`neon256.h`), as on x86-64, where HACL\* makes
    /// it one of AVX2 (choice 4424): `tests/arithmetic/vec256.c` holds each operation to its meaning in
    /// plain C, on the one processor and on the other. Every operation the files use is among them.
    #[test]
    fn the_vectors_of_32_bytes_mean_the_same() {
        let program = include_str!("../tests/arithmetic/vec256.c");
        let start = "Lib_IntVector_Intrinsics_vec256_";
        let files = ["Hacl_Chacha20_Vec256.c", "Hacl_MAC_Poly1305_Simd256.c", "Hacl_AEAD_Chacha20Poly1305_Simd256.c", "internal/Hacl_MAC_Poly1305_Simd256.h"];
        for file in files {
            let (_, text) = find("gcc-compatible", file).unwrap();
            for (at, _) in text.match_indices(start) {
                let name: String = text[at + start.len()..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
                // The name of a type of HACL\*'s own, `option___Lib_IntVector_Intrinsics_vec256_`, is no operation.
                if text[..at].ends_with('_') {
                    continue;
                }
                assert!(program.contains(&format!("OP({name})")), "{file} uses `{name}`, which `vec256.c` does not hold");
            }
        }
        let arm = cfg!(target_arch = "aarch64");
        #[cfg(target_arch = "x86_64")]
        let avx2 = std::is_x86_feature_detected!("avx2");
        #[cfg(not(target_arch = "x86_64"))]
        let avx2 = false;
        if !arm && !avx2 {
            return;
        }
        let Some((dir, cc)) = crate::s2n::tests::place("vec256") else { return };
        let header = if arm { "neon256.h" } else { "libintvector.h" };
        for name in ["config.h", header] {
            std::fs::write(dir.join(name), find("gcc-compatible", name).unwrap().1).unwrap();
        }
        let source = dir.join("vec256.c");
        std::fs::write(&source, format!("#include \"{header}\"\n{program}")).unwrap();
        let flags: &[&str] = if arm { &["-Wall", "-Wextra", "-Werror"] } else { &["-mavx2", "-DHACL_CAN_COMPILE_VEC256"] };
        // Kept as it is written, and as a program is built.
        for level in ["-O0", "-O2"] {
            let said = crate::s2n::tests::printed(&dir, &cc, &format!("vec256{level}"), &[flags, &[level]].concat(), std::slice::from_ref(&source), &[]);
            assert_eq!(said, "44 operations held\n");
        }
        _ = std::fs::remove_dir_all(&dir);
    }

    /// Every C file of `std` is written out whole: no `#include "..."` is left for the C compiler
    /// to look for, and every file of `src/runtime/hacl/` and `src/runtime/fiat/` is in one of
    /// them.
    #[test]
    fn every_c_file_of_std_is_whole() {
        let mut all = String::new();
        for (unit, c) in UNITS {
            let (folder, name) = unit.split_once('/').unwrap();
            let path = crate::std_c::path(folder, &format!("./{name}")).expect("a C file of `std`");
            let text = crate::std_c::text(&path).unwrap();
            assert!(text == whole(c), "{unit} in `sg` is not what this file writes of it");
            assert!(text.lines().all(|line| included(line).is_none()), "{unit} still includes a file by its name");
            // `place_lines` puts it into the C of a program without reading its lines.
            assert!(text.lines().all(|line| !line.starts_with("#line ")) && text.ends_with('\n'), "{unit} has a `#line`, or no end of its last line");
            // Every program that uses it hands this to the C compiler: headers written out again and again
            // under a condition once made it 10 MB (choice 4420). The longest is that of P-384, 2.7 MB: each of
            // its three functions that multiply a point is a file of 150 to 450 KB that calls no other, in one
            // form for ARM64 and in two for x86-64, and a program is built of it in the time it took without
            // them (choice 4433). That of Ed25519 is 1.6 MB: the table of its base point, 6,072 numbers, is in
            // it three times, once in the file of each form of the machine code (choice 4428).
            assert!(text.len() < 3_000_000, "{unit} is {} bytes written out", text.len());
            all.push_str(text);
        }
        for (path, file) in FILES.iter().chain(FIAT.iter()) {
            let line = file.lines().find(|line| line.len() > 24 && !line.trim_start().starts_with(['#', '/', '*'])).unwrap_or_else(|| panic!("{path} has no line of its own"));
            assert!(all.contains(&ours(line)), "{path} is in no C file of `std`: nothing uses it");
        }
    }
}
