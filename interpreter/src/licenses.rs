//! The texts after the page of `sg help licenses` (choice 4592): the licence of every piece of code
//! `sg` puts into a program, SG's own first, for the file that goes with a program given to others.
//!
//! A piece taken in from another project has its licence beside its files, in `src/runtime/`; what is
//! written in SG after another's code has the notice in the comment at its top, and it is read from
//! there. The page itself is `website/words/sg-help-licenses.md`, whose table says which programs
//! carry which piece: a new one needs its row there and its place here, and the tests below fail
//! where a notice of the sources is not among these.

/// The file of the page these go after, in `src/help/`.
pub const PAGE: &str = "sg-help-licenses";

/// The licence of the runtime and of `std`, MIT of the two they are under: that of the repository.
const SG: &str = include_str!("runtime/LICENSE-MIT");

/// The licences in the order of the page, each under a line that starts with `== `.
pub fn text() -> String {
    let mut out = String::new();
    let mut piece = |name: &str, texts: &[&str]| {
        out.push_str(&format!("\n\n== {name}\n"));
        for text in texts {
            out.push('\n');
            out.push_str(&uncommented(text));
        }
    };
    piece("SG: the runtime and the library", &[SG]);
    piece("mimalloc", &["Copyright (c) 2018-2026, Microsoft Research, Daan Leijen", crate::mimalloc::LICENSE]);
    piece("musl", &[include_str!("runtime/musl/COPYRIGHT"), include_str!("runtime/musl/NOTICES")]);
    piece("Unicode: the tables of characters", &[noted("unicode/tables.sg", "UNICODE LICENSE V3", "authorization of the copyright holder.")]);
    piece("zlib", &[noted("compression/compression.sg", "Copyright (C) 1995", "from any source distribution.")]);
    piece("HACL*", &["Copyright (c) INRIA and Microsoft Corporation. All rights reserved.", crate::std_c::HACL_LICENSE]);
    piece("s2n-bignum", &[crate::std_c::S2N_NOTICE, "Copyright (c) 2020-2022 The OpenSSL Project Authors", crate::std_c::S2N_LICENSE]);
    piece("BoringSSL", &["Copyright 2024 The BoringSSL Authors", crate::std_c::BORING_LICENSE]);
    piece("BearSSL", &[noted("internal/aes.sg", "Copyright (c) 2016", "DEALINGS IN THE SOFTWARE.")]);
    piece("fiat-crypto", &[crate::std_c::FIAT_LICENSE, crate::std_c::FIAT_AUTHORS]);
    out
}

/// The notice in the comment at the top of a file of `std`, from its first words to its last.
fn noted(file: &str, first: &str, last: &str) -> &'static str {
    let text = crate::source::std_files().into_iter().find(|(name, _)| *name == file).expect("a file of std").1;
    let start = text.find(first).expect("the first words of the notice");
    let end = start + text[start..].find(last).expect("the last words of the notice") + last.len();
    &text[start..end]
}

/// A text without the marks of the comment it stands in, if it stands in one, and without empty
/// lines around it: its lines as they are, each ended.
fn uncommented(text: &str) -> String {
    let lines = text.trim_matches('\n').lines().map(|line| {
        let line = line.trim_end();
        let line = line.strip_prefix("//").map_or(line, |rest| rest.strip_prefix("   ").or(rest.strip_prefix(' ')).unwrap_or(rest));
        let line = line.strip_prefix("/* ").or(line.strip_prefix(" * ")).unwrap_or(line);
        if matches!(line, " *" | " */") { "" } else { line }
    });
    let text = lines.collect::<Vec<_>>().join("\n");
    format!("{}\n", text.trim_matches('\n'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    fn files(folder: &Path, into: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                files(&path, into);
            } else {
                into.push(path);
            }
        }
    }

    /// Whom a line of a source names after `Copyright`, without the years and the marks.
    fn holder(line: &str) -> Option<String> {
        let at = line.find("Copyright ")? + "Copyright ".len();
        let name = line[at..].split(['.', ';']).next().unwrap();
        let words = name.split_whitespace().filter(|word| !matches!(*word, "(c)" | "(C)" | "©") && !word.starts_with(|c: char| c.is_ascii_digit()));
        let name = words.collect::<Vec<_>>().join(" ");
        (!name.is_empty()).then_some(name)
    }

    /// Whoever a file that goes into a program names as the holder of a copyright is named in the
    /// texts too, and every licence and notice that lies beside such files is in them whole.
    #[test]
    fn every_notice_of_the_sources_is_told() {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut all = vec![src.join("unicode_tables.rs")];
        files(&src.join("runtime"), &mut all);
        files(&src.join("std"), &mut all);
        let told = text();
        let mut holders = std::collections::BTreeSet::new();
        for path in &all {
            let source = std::fs::read_to_string(path).unwrap();
            let name = path.file_name().unwrap().to_str().unwrap();
            if ["LICENSE", "NOTICE", "AUTHORS"].iter().any(|start| name.starts_with(start)) {
                assert!(told.contains(&uncommented(&source)), "{}: `sg help licenses` does not print it", path.display());
            }
            if !name.ends_with(".md") {
                holders.extend(source.lines().filter_map(holder).map(|who| (who, path)));
            }
        }
        assert!(holders.len() >= 12, "{holders:?}");
        let named: std::collections::BTreeSet<String> = told.lines().filter_map(holder).collect();
        for (who, path) in holders {
            assert!(named.contains(&who), "{}: `sg help licenses` does not name `{who}`", path.display());
        }
    }

    /// The licence that lies beside the runtime is that of the repository.
    #[test]
    fn the_licence_of_sg_is_that_of_the_repository() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../LICENSE-MIT");
        assert_eq!(SG, std::fs::read_to_string(root).unwrap());
    }

    /// Each text stands under its name with no mark of a comment left on it.
    #[test]
    fn the_texts_are_plain() {
        let told = text();
        for line in told.lines() {
            assert!(!line.starts_with("//") && !line.starts_with("/*") && !line.starts_with(" *") && !line.contains('\r') && line.trim_end() == line, "{line:?}");
        }
        let names: Vec<&str> = told.lines().filter_map(|line| line.strip_prefix("== ")).collect();
        assert_eq!(names.len(), 10);
        // Every piece has its row in the table of the page, and the page no row more.
        let page = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../website/words/sg-help-licenses.md")).unwrap();
        let table: Vec<&str> = page.lines().skip_while(|line| !line.starts_with("| The code |")).skip(2).take_while(|line| line.starts_with('|')).collect();
        assert_eq!(table.len(), names.len(), "{table:?}");
        for (row, name) in table.iter().zip(&names) {
            let name = name.split(':').next().unwrap();
            assert!(row.replace("\\*", "*").contains(name), "{name}: {row}");
        }
    }
}
