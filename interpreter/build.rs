//! The interpreter on Windows carries the manifest compiled programs carry (`src/sg.manifest`,
//! see `cc::MANIFEST`): the functions of C it calls through `extern` take and give text as UTF-8,
//! as they do in compiled code, and a path may be longer than 260 characters.
//!
//! `sg help` (choice 2082) carries the pages in `src/help/`, which `website/plain/build.mjs` writes:
//! this lists them for `src/help.rs`, so that a new page needs no line of Rust. It writes `members.tsv`
//! there too, the members of the language's own types the language server shows (choice 2480).
//!
//! It writes `std_names.rs` from the sources of the language's own module (`src/std/`): every
//! name they declare at the top that starts with a capital, which no package and no folder of a
//! program may take (choice 2636).
//!
//! It writes `c_system_names.bin` from `src/c_system_names.txt`, the names of the system no
//! `export` function may take (choice 2794), each with the bytes it shares with the one before
//! it given as a count (choice 2800): 1.1 MB of names in half of it.

use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=src/sg.manifest");
    println!("cargo:rerun-if-changed=src/help");
    let root = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let windows = std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows");
    let msvc = std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    if windows && msvc {
        let manifest = Path::new(&root).join("src").join("sg.manifest");
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg=/MANIFESTINPUT:{}", manifest.display());
        println!("cargo:rustc-link-arg=/MANIFESTUAC:NO");
    }
    let help = Path::new(&root).join("src").join("help");
    let mut pages: Vec<(String, String)> = std::fs::read_dir(&help)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "txt"))
        .map(|path| (path.file_stem().unwrap().to_str().unwrap().to_string(), path.to_str().unwrap().to_string()))
        .collect();
    pages.sort();
    let mut code = String::from("/// The text of each word's page, by the name of its file.\npub(crate) static PAGES: &[(&str, &str)] = &[\n");
    for (name, path) in &pages {
        code.push_str(&format!("    ({name:?}, include_str!({path:?})),\n"));
    }
    code.push_str("];\n");
    let names = help.join("names.tsv");
    code.push_str(&format!("/// A line for every name of the index.\npub(crate) static NAMES: &str = include_str!({:?});\n", names.to_str().unwrap()));
    let members = help.join("members.tsv");
    code.push_str(&format!("/// A line for every member of the language's own types, for the language server.\npub(crate) static MEMBERS: &str = include_str!({:?});\n", members.to_str().unwrap()));
    std::fs::write(Path::new(&std::env::var("OUT_DIR").unwrap()).join("help.rs"), code).unwrap();
    std_names(&root);
    system_names(&root);
    hacl_files(&root);
    s2n_files(&root);
    boring_files(&root);
    mimalloc_files(&root);
}

/// The C files of mimalloc in `src/runtime/mimalloc/` (choice 4067), each by its path from there
/// and its text, for `src/mimalloc.rs`, in the order of the bytes of the paths.
fn mimalloc_files(root: &str) {
    println!("cargo:rerun-if-changed=src/runtime/mimalloc");
    let top = Path::new(root).join("src").join("runtime").join("mimalloc");
    let mut files: Vec<(String, String)> = Vec::new();
    let mut folders = vec![(top, String::new())];
    while let Some((folder, prefix)) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            let name = format!("{prefix}{}", path.file_name().unwrap().to_str().unwrap());
            if path.is_dir() {
                folders.push((path, format!("{name}/")));
            } else if name.ends_with(".c") || name.ends_with(".h") {
                files.push((name, path.to_str().unwrap().to_string()));
            }
        }
    }
    files.sort();
    let mut code = String::from("/// The C files of mimalloc, by their paths in `src/runtime/mimalloc/`.\npub(crate) static FILES: &[(&str, &str)] = &[\n");
    for (name, path) in &files {
        code.push_str(&format!("    ({name:?}, include_str!({path:?})),\n"));
    }
    code.push_str("];\n");
    std::fs::write(Path::new(&std::env::var("OUT_DIR").unwrap()).join("mimalloc_files.rs"), code).unwrap();
}

/// The files of HACL\* in `src/runtime/hacl/` (choice 3311), each by its path from there and its
/// text, for `src/hacl.rs`: a file taken in needs no line of Rust. `README.md`, `SHA256SUMS` and
/// `LICENSE.txt` at the top are not C. Then those of fiat-crypto in `src/runtime/fiat/`.
fn hacl_files(root: &str) {
    println!("cargo:rerun-if-changed=src/runtime/hacl");
    let top = Path::new(root).join("src").join("runtime").join("hacl");
    let mut files: Vec<(String, String)> = Vec::new();
    let mut folders = vec![(top.clone(), String::new())];
    while let Some((folder, prefix)) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            let name = format!("{prefix}{}", path.file_name().unwrap().to_str().unwrap());
            if path.is_dir() {
                folders.push((path, format!("{name}/")));
            } else if !prefix.is_empty() {
                files.push((name, path.to_str().unwrap().to_string()));
            }
        }
    }
    files.sort();
    let mut code = String::from("/// The files of HACL* `std` carries, by their paths in `src/runtime/hacl/`.\npub(crate) static FILES: &[(&str, &str)] = &[\n");
    for (name, path) in &files {
        code.push_str(&format!("    ({name:?}, include_str!({path:?})),\n"));
    }
    code.push_str("];\n");
    // The C files of fiat-crypto in `src/runtime/fiat/` (choice 3345), by `fiat/` and their
    // names: the folder is flat, and its other files are not C.
    println!("cargo:rerun-if-changed=src/runtime/fiat");
    let fiat = Path::new(root).join("src").join("runtime").join("fiat");
    let mut taken: Vec<(String, String)> = Vec::new();
    for entry in std::fs::read_dir(&fiat).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap().to_string();
        if name.ends_with(".c") {
            taken.push((format!("fiat/{name}"), path.to_str().unwrap().to_string()));
        }
    }
    taken.sort();
    code.push_str("/// The files of fiat-crypto `std` carries, by `fiat/` and their names in `src/runtime/fiat/`.\npub(crate) static FIAT: &[(&str, &str)] = &[\n");
    for (name, path) in &taken {
        code.push_str(&format!("    ({name:?}, include_str!({path:?})),\n"));
    }
    code.push_str("];\n");
    std::fs::write(Path::new(&std::env::var("OUT_DIR").unwrap()).join("hacl_files.rs"), code).unwrap();
}

/// The files of s2n-bignum in `src/runtime/s2n/` (choice 4420), each by `s2n/` and its path from
/// there, and its text, for `src/s2n.rs`. `README.md`, `SHA256SUMS` and `LICENSE` at the top are
/// not assembly.
fn s2n_files(root: &str) {
    println!("cargo:rerun-if-changed=src/runtime/s2n");
    let top = Path::new(root).join("src").join("runtime").join("s2n");
    let mut files: Vec<(String, String)> = Vec::new();
    let mut folders = vec![(top, String::from("s2n/"))];
    while let Some((folder, prefix)) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            let name = format!("{prefix}{}", path.file_name().unwrap().to_str().unwrap());
            if path.is_dir() {
                folders.push((path, format!("{name}/")));
            } else if prefix != "s2n/" {
                files.push((name, path.to_str().unwrap().to_string()));
            }
        }
    }
    files.sort();
    let mut code = String::from("/// The files of s2n-bignum `std` carries, by `s2n/` and their paths in `src/runtime/s2n/`.\npub(crate) static FILES: &[(&str, &str)] = &[\n");
    for (name, path) in &files {
        code.push_str(&format!("    ({name:?}, include_str!({path:?})),\n"));
    }
    code.push_str("];\n");
    std::fs::write(Path::new(&std::env::var("OUT_DIR").unwrap()).join("s2n_files.rs"), code).unwrap();
}

/// The files of BoringSSL in `src/runtime/boring/` (choice 4423), each by `boring/` and its name, and
/// its text, for `src/boring.rs`. `README.md`, `SHA256SUMS` and `LICENSE` are not assembly.
fn boring_files(root: &str) {
    println!("cargo:rerun-if-changed=src/runtime/boring");
    let folder = Path::new(root).join("src").join("runtime").join("boring");
    let mut files: Vec<(String, String)> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "S"))
        .map(|path| (format!("boring/{}", path.file_name().unwrap().to_str().unwrap()), path.to_str().unwrap().to_string()))
        .collect();
    files.sort();
    let mut code = String::from("/// The files of BoringSSL `std` carries, by `boring/` and their names in `src/runtime/boring/`.\npub(crate) static FILES: &[(&str, &str)] = &[\n");
    for (name, path) in &files {
        code.push_str(&format!("    ({name:?}, include_str!({path:?})),\n"));
    }
    code.push_str("];\n");
    std::fs::write(Path::new(&std::env::var("OUT_DIR").unwrap()).join("boring_files.rs"), code).unwrap();
}

/// `src/c_system_names.txt`, a name a line in the order of their bytes, written as a byte for
/// how many bytes the name shares with the one before it, then the rest of it and a line end.
/// `emit_c::c_name_taken` reads it back.
fn system_names(root: &str) {
    println!("cargo:rerun-if-changed=src/c_system_names.txt");
    let text = std::fs::read_to_string(Path::new(root).join("src").join("c_system_names.txt")).unwrap();
    let mut out = Vec::with_capacity(text.len() / 2);
    let mut before = "";
    for name in text.lines() {
        assert!(before < name, "src/c_system_names.txt is in the order of the bytes, each name once: `{name}` after `{before}`");
        assert!(!name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'), "`{name}` in src/c_system_names.txt is not a name of C");
        let shared = before.bytes().zip(name.bytes()).take(255).take_while(|(a, b)| a == b).count();
        out.push(shared as u8);
        out.extend_from_slice(&name.as_bytes()[shared..]);
        out.push(b'\n');
        before = name;
    }
    std::fs::write(Path::new(&std::env::var("OUT_DIR").unwrap()).join("c_system_names.bin"), out).unwrap();
}

/// The names the files of `src/std/` and of its folders, the modules inside it, declare at the top
/// that start with a capital (a module inside `std` is `std`, choice 2970): a line with
/// nothing before it declares a type (`struct`, `union`, `enum`, `interface`, `alias`, with `open` or
/// `flags` in front of the two: the word after),
/// a `const` or a `static` (the word before `=`), or a function (the word before `(`). The test
/// `std_names_are_those_declared` reads the same files with the parser.
fn std_names(root: &str) {
    println!("cargo:rerun-if-changed=src/std");
    let std = Path::new(root).join("src").join("std");
    let mut folders: Vec<_> = std::fs::read_dir(&std).unwrap().map(|entry| entry.unwrap().path()).filter(|path| path.is_dir()).collect();
    folders.push(std.clone());
    let mut files: Vec<_> = folders.iter().flat_map(|folder| std::fs::read_dir(folder).unwrap()).map(|entry| entry.unwrap().path()).filter(|path| path.extension().is_some_and(|e| e == "sg")).collect();
    files.sort();
    let mut names = std::collections::BTreeSet::new();
    let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    for path in files {
        for line in std::fs::read_to_string(&path).unwrap().lines() {
            if !line.starts_with(|c: char| c.is_ascii_alphabetic()) {
                continue;
            }
            let line = line.strip_prefix("public ").unwrap_or(line);
            // `open union DbError`, `flags enum Access`: the word in front of `union` or `enum`.
            let line = line.strip_prefix("open ").or_else(|| line.strip_prefix("flags ")).unwrap_or(line);
            let first = line.split(' ').next().unwrap_or("");
            let name = match first {
                "struct" | "union" | "enum" | "interface" | "alias" => line[first.len()..].trim_start().split(|c: char| !is_word(c)).next(),
                "const" | "static" => line.split('=').next().and_then(|head| head.trim_end().rsplit(|c: char| !is_word(c)).next()),
                _ => line.split('(').next().and_then(|head| head.trim_end().rsplit(|c: char| !is_word(c)).next()),
            };
            if let Some(name) = name.filter(|name| name.starts_with(|c: char| c.is_ascii_uppercase())) {
                names.insert(name.to_string());
            }
        }
    }
    let mut code = String::from("/// The names the language's own module declares at the top that start with a capital.\npub(crate) static STD_NAMES: &[&str] = &[\n");
    for name in &names {
        code.push_str(&format!("    {name:?},\n"));
    }
    code.push_str("];\n");
    std::fs::write(Path::new(&std::env::var("OUT_DIR").unwrap()).join("std_names.rs"), code).unwrap();
}
