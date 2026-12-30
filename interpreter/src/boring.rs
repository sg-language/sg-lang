//! The machine code of BoringSSL that `std` carries for AES-GCM on x86-64 (choice 4423).
//!
//! The files of `src/runtime/boring/` are those of one commit of BoringSSL, byte for byte: assembly
//! in its AT&T form, as its scripts write it for Linux. It encrypts and takes a text into its tag
//! over registers of 32 or 64 bytes, for which no proven code is known; so it is the one
//! cryptography of `std` that is not proven, and `std/internal/hacl/aesgcm.c`, which takes it in
//! (`#include "boring/..."`), has the proven code beside it for every message.
//!
//! `src/hacl.rs` has `written` write a file into the one file of C of a program, as assembly at the
//! level of the file (choice 3312). Its instructions stay as they are. What is about the file and
//! not the instructions is changed: each name is given `sg_boring_` before its own, so that a
//! program linked with BoringSSL has none twice; a label of a file has the name of the file in it,
//! since both files name theirs alike; and what only ELF knows stands under a condition, since
//! Windows takes the same instructions in a file of another kind.

use crate::hacl::{files, Files};
use std::sync::LazyLock;

/// The files of BoringSSL `std` carries, by `boring/` and their names in `src/runtime/boring/`.
/// `README.md`, `SHA256SUMS` and `LICENSE` are not assembly.
pub(crate) static FILES: LazyLock<Files> = LazyLock::new(|| files("boring", "boring/").into_iter().filter(|(path, _)| path.ends_with(".S")).collect());

/// The text at `path` (`boring/aes-gcm-avx2-x86_64-linux.S`), if it is one of these files.
pub fn find(path: &str) -> Option<&'static (&'static str, &'static str)> {
    FILES.iter().find(|(name, _)| *name == path)
}

/// The lines of a file that say something to the assembler, without comments, what its own build
/// asks of the preprocessor (`<openssl/asm_base.h>`, the condition around all of it, a count its
/// tests keep) left out.
fn lines(text: &str) -> Vec<String> {
    let mut kept = Vec::new();
    // For each condition a line is in, whether what is in it is left out.
    let mut conditions: Vec<bool> = Vec::new();
    for line in text.lines() {
        let line = line.split("//").next().unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ");
        match line.as_str() {
            "" | "#include <openssl/asm_base.h>" => {}
            "#if !defined(OPENSSL_NO_ASM) && defined(OPENSSL_X86_64) && defined(__ELF__)" => conditions.push(false),
            "#ifdef BORINGSSL_DISPATCH_TEST" => conditions.push(true),
            "#endif" => _ = conditions.pop().expect("a condition ends that began"),
            _ => {
                assert!(!line.starts_with('#'), "a line for the preprocessor that `lines` does not know: {line}");
                if !conditions.contains(&true) {
                    kept.push(line);
                }
            }
        }
    }
    assert!(conditions.is_empty(), "a condition has no end");
    kept
}

/// `line` with the names of its file given the ones they have in a program; `own` is what the
/// labels of this file have in theirs.
fn named(line: &str, own: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(first) = rest.chars().next() {
        let word = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '.')).unwrap_or(rest.len());
        if word == 0 {
            out.push(first);
            rest = &rest[first.len_utf8()..];
            continue;
        }
        let (name, after) = rest.split_at(word);
        match name.strip_prefix(".L") {
            Some(label) => out.push_str(&format!(".Lsg_boring_{own}_{label}")),
            None if name.starts_with("gcm_") || name.starts_with("aes_gcm_") => out.push_str(&format!("sg_boring_{name}")),
            None => out.push_str(name),
        }
        rest = after;
    }
    out
}

/// Writes the file at `path` as assembly at the level of a file of C, a line a line. The note of
/// the stack is not in it: the C compiler writes one for the whole file.
pub fn written(path: &str, text: &str, out: &mut String) {
    let own = path.split('-').nth(2).expect("`aes-gcm-avx2-x86_64-linux.S` names its instructions");
    let line_of = |line: &str, out: &mut String| out.push_str(&format!("\"{}\\n\"\n", line.replace('\\', "\\\\").replace('"', "\\\"")));
    out.push_str("__asm__(\n");
    let mut elf = false;
    for line in lines(text) {
        // What says how a function is called back out of, its kind, its size and who sees it.
        let of_elf = [".cfi_", ".type ", ".size ", ".hidden "].iter().any(|start| line.starts_with(start));
        if of_elf != elf {
            out.push_str(if of_elf { "#if defined(__ELF__)\n" } else { "#endif\n" });
            elf = of_elf;
        }
        match line.split_once(' ').unwrap_or((&line, "")) {
            (".section", ".rodata") => {
                out.push_str("#if defined(_WIN32)\n");
                line_of(".section .rdata,\"dr\"", out);
                out.push_str("#else\n");
                line_of(&line, out);
                out.push_str("#endif\n");
            }
            // A count of bytes on every system, as `.align` is on ELF.
            (".align", bytes) => line_of(&format!(".balign {bytes}"), out),
            // Where an indirect call may land, written always.
            ("_CET_ENDBR", _) => line_of(".byte 0xf3,0x0f,0x1e,0xfa", out),
            _ => line_of(&named(&line, own), out),
        }
    }
    if elf {
        out.push_str("#endif\n");
    }
    line_of(".text", out);
    out.push_str(");\n");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every file is the one `SHA256SUMS` names, byte for byte, and it names no other: a file of
    /// BoringSSL changes only with its line there (choice 4423).
    #[test]
    fn the_files_are_those_of_the_commit() {
        let sums = include_str!("runtime/boring/SHA256SUMS");
        let listed: Vec<(&str, &str)> = sums.lines().map(|line| line.split_once("  ").expect("a hash, two spaces, a path")).collect();
        let mut files: Vec<(&str, &str)> = FILES.iter().map(|(path, text)| (path.strip_prefix("boring/").unwrap(), *text)).collect();
        files.push(("LICENSE", crate::std_c::BORING_LICENSE));
        files.sort();
        assert_eq!(listed.iter().map(|(_, path)| *path).collect::<Vec<_>>(), files.iter().map(|(path, _)| *path).collect::<Vec<_>>(), "`SHA256SUMS` names the files of `src/runtime/boring/`, in order");
        for ((sum, path), (_, text)) in listed.iter().zip(&files) {
            let mut hash = crate::sha256::Sha256::default();
            hash.update(text.as_bytes());
            assert_eq!(*sum, crate::sha256::hex(&hash.finish()), "{path} is not the file `SHA256SUMS` names");
            assert!(!text.contains('\r'), "{path} has a line that ends in \\r\\n");
        }
    }

    /// Every file is in a C file of `std`.
    #[test]
    fn every_file_is_used() {
        let all: String = crate::hacl::UNITS.iter().map(|(_, text)| *text).collect();
        for (path, _) in FILES.iter() {
            assert!(all.contains(&format!("#include \"{path}\"")), "{path} is in no C file of `std`: nothing uses it");
        }
    }

    /// What `written` makes of a file has each instruction of the file, in its order, with nothing
    /// changed but the names: with the names it gives taken off again, the instructions, the labels
    /// and the numbers are those of the file, read here in a way of their own.
    #[test]
    fn the_instructions_are_those_of_the_files() {
        for (path, text) in FILES.iter() {
            let own = path.split('-').nth(2).unwrap();
            let mut ours = String::new();
            written(path, text, &mut ours);
            let ours: Vec<String> = ours
                .lines()
                .filter_map(|line| line.strip_prefix('"')?.strip_suffix("\\n\""))
                .map(|line| line.replace(&format!(".Lsg_boring_{own}_"), ".L").replace("sg_boring_", "").replace(".balign", ".align").replace(".byte 0xf3,0x0f,0x1e,0xfa", "_CET_ENDBR"))
                .filter(|line| !line.starts_with(".section .rdata"))
                .collect();
            let mut theirs: Vec<String> = Vec::new();
            let mut counted = false;
            for line in text.lines() {
                counted |= line == "#ifdef BORINGSSL_DISPATCH_TEST";
                let bare = line.split("//").next().unwrap().replace('\t', " ").trim().to_string();
                if !counted && !bare.is_empty() && !bare.starts_with('#') {
                    theirs.push(bare);
                }
                counted &= line != "#endif";
            }
            theirs.push(".text".to_string());
            assert_eq!(ours, theirs, "{path}");
            assert!(theirs.len() > 800, "{path} has {} lines", theirs.len());
        }
    }
}
