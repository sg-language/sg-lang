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
//! program may take (choice 2636), and the names in each file that bring other files of it into a
//! program (choice 4624), found with the lexer of `sg` itself.
//!
//! It writes `c_system_names.bin` from `src/c_system_names.txt`, the names of the system no
//! `export` function may take (choice 2794), each with the bytes it shares with the one before
//! it given as a count (choice 2800): 1.1 MB of names in half of it.
//!
//! It writes the C files of `std` out whole, with what `src/hacl.rs`, `src/s2n.rs` and `src/boring.rs`
//! do, which are part of this program and not of `sg` (choice 4590).
//!
//! It compiles the allocator a program built for release brings, with the C compiler that is here (`src/allocator.rs`), so that
//! the first program `sg` builds does not wait for it (choice 4620), and gives it to `sg` itself too (choice 4621).

#[path = "src/allocator.rs"]
mod allocator;
/// What `lexer.rs` and `brought.rs` name of `sg`.
mod ast {
    pub use crate::spec::{Letter, Spec};
}
#[path = "src/boring.rs"]
mod boring;
#[path = "src/brought.rs"]
#[allow(dead_code)]
mod brought;
/// A mistake `lexer.rs` finds, of which nothing is said: `sg` checks the files of `std` itself.
#[allow(dead_code)]
mod diag {
    pub use crate::span::Span;

    pub struct Diag {
        pub span: Span,
    }

    impl Diag {
        pub fn error(span: Span, _: impl Into<String>) -> Diag {
            Diag { span }
        }
        pub fn hint(self, _: impl Into<String>) -> Diag {
            self
        }
        pub fn note(self, _: impl Into<String>) -> Diag {
            self
        }
        pub fn fix(self, _: Span, _: impl Into<String>) -> Diag {
            self
        }
        pub fn hint_fix(self, _: Span, _: impl Into<String>) -> Diag {
            self
        }
    }
}
#[path = "src/hacl.rs"]
mod hacl;
#[path = "src/lexer.rs"]
#[allow(dead_code)]
mod lexer;
#[path = "src/s2n.rs"]
mod s2n;
#[path = "src/sha256.rs"]
#[allow(dead_code)]
mod sha256;
#[path = "src/span.rs"]
#[allow(dead_code)]
mod span;
#[path = "src/spec.rs"]
#[allow(dead_code)]
mod spec;

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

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
    std_c_files();
    mimalloc_files(&root);
}

/// The C files of mimalloc in `src/runtime/mimalloc/` (choice 4067), each by its path from there
/// and its text, for `src/mimalloc.rs`, in the order of the bytes of the paths.
fn mimalloc_files(root: &str) {
    println!("cargo:rerun-if-changed=src/runtime/mimalloc");
    println!("cargo:rerun-if-changed=src/own_memory.rs");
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
    let texts: Vec<(&str, String)> = files.iter().map(|(name, path)| (&**name, std::fs::read_to_string(path).unwrap())).collect();
    let texts: Vec<(&str, &str)> = texts.iter().map(|(name, text)| (*name, &**text)).collect();
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let made = match std::env::var("HOST") == std::env::var("TARGET") {
        true => ready(&texts, &out),
        false => Err("`sg` is built for another machine than this one".to_string()),
    };
    code.push_str("/// The library of them that the C compiler made that was there when `sg` was built.\npub(crate) static READY: &[Ready] = &[\n");
    match made {
        Ok((place, sum, library)) => {
            code.push_str(&format!("    Ready {{ place: {place:?}, sum: {sum:?}, library: include_bytes!({library:?}) }},\n"));
            match own_memory(root, &place, &library) {
                Ok(words) => words.iter().for_each(|word| println!("cargo:{word}")),
                Err(why) => println!("cargo:warning=`sg` takes its own memory from the system: {}", why.lines().collect::<Vec<_>>().join(" | ")),
            }
        }
        Err(why) => println!("cargo:warning=`sg` brings no allocator that is ready, so the first program it builds waits a second for one: {}", why.lines().collect::<Vec<_>>().join(" | ")),
    }
    code.push_str("];\n");
    std::fs::write(out.join("mimalloc_files.rs"), code).unwrap();
}

/// Whether an object that goes to `place` goes into `sg` itself too: the C compiler may be one for another C library than the one Rust
/// links `sg` with, or for another processor.
fn for_sg(place: &str) -> bool {
    let target = |name: &str| std::env::var(format!("CARGO_CFG_TARGET_{name}")).unwrap_or_default();
    let has = |name: &str| place.split(' ').any(|told| told.split('=').next() == Some(name));
    let processor = match &*target("ARCH") {
        "x86_64" => has("__x86_64__"),
        "aarch64" => has("__aarch64__"),
        _ => false,
    };
    let system = match (&*target("OS"), &*target("ENV")) {
        ("linux", "gnu") => has("__linux__") && has("__GLIBC__"),
        ("linux", "musl") => has("__linux__") && !["__GLIBC__", "__UCLIBC__", "__ANDROID__"].iter().any(|other| has(other)),
        ("macos", _) => has("__APPLE__"),
        ("windows", "msvc") => has("_WIN32") && !has("__MINGW32__"),
        _ => false,
    };
    processor && system && place.contains("__SIZEOF_POINTER__=8") && !place.contains("__SANITIZE_")
}

/// What gives `sg` itself the allocator `library`, made for `place` (`src/own_memory.rs`, choice 4621), as words for cargo: once a small
/// program of Rust was linked with it in the same way, and ran. `sg` could not be built at all where that fails.
fn own_memory(root: &str, place: &str, library: &Path) -> Result<Vec<String>, String> {
    if !for_sg(place) {
        return Err("the C compiler compiles for another place than Rust does".to_string());
    }
    let link: &[&str] = match (cfg!(windows), std::env::var("CARGO_CFG_TARGET_ENV").as_deref()) {
        // It is made for a program, which has C's library in it, and names that one to the linker; Rust links `sg` with the system's.
        (true, _) => &["/NODEFAULTLIB:libcmt"],
        // Rust brings all else that a program with musl is linked with, and not what GCC's own code calls.
        (_, Ok("musl")) => &["-lgcc"],
        _ => &[],
    };
    let folder = library.parent().ok_or("the allocator is in no folder")?;
    let tried = folder.join("tried");
    if !tried.is_file() {
        let trial = folder.join("trial");
        let (source, program) = (trial.join("trial.rs"), trial.join(if cfg!(windows) { "trial.exe" } else { "trial" }));
        let own = Path::new(root).join("src").join("own_memory.rs");
        let text = format!("#[path = {own:?}]\nmod own_memory;\nfn main() {{\n    let words: Vec<String> = (0..99_999).map(|n| n.to_string()).collect();\n    assert!(words.concat().len() == 488_885);\n    own_memory::give_back();\n}}\n");
        std::fs::create_dir_all(&trial).and_then(|()| std::fs::write(&source, text)).map_err(|error| format!("cannot write {}: {error}", source.display()))?;
        let mut rustc = std::process::Command::new(std::env::var_os("RUSTC").unwrap_or("rustc".into()));
        rustc.args(["--edition=2021", "--cap-lints=allow", "-o"]).arg(&program).arg("-L").arg(folder).arg(&source);
        rustc.args(link.iter().map(|word| format!("-Clink-arg={word}")));
        if let Some(linker) = std::env::var_os("RUSTC_LINKER") {
            let mut word = OsString::from("-Clinker=");
            word.push(linker);
            rustc.arg(word);
        }
        rustc.args(std::env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default().split('\x1f').filter(|flag| !flag.is_empty()));
        run(&mut rustc).and_then(|_| run(&mut std::process::Command::new(&program)))?;
        let _ = std::fs::remove_dir_all(&trial);
        std::fs::write(&tried, "").map_err(|error| format!("cannot write {}: {error}", tried.display()))?;
    }
    let mut words = vec!["rustc-cfg=own_memory".to_string(), format!("rustc-link-search=native={}", folder.display())];
    words.extend(link.iter().map(|word| format!("rustc-link-arg-bins={word}")));
    Ok(words)
}

/// Runs `command`, and gives what it wrote, or what it said where it did not end well.
fn run(command: &mut std::process::Command) -> Result<Vec<u8>, String> {
    match command.stdin(std::process::Stdio::null()).output() {
        Ok(output) if output.status.success() => Ok(output.stdout),
        Ok(output) => Err(format!("{}: {}", output.status, String::from_utf8_lossy(&output.stderr).lines().take(12).collect::<Vec<_>>().join("\n"))),
        Err(error) => Err(format!("{} could not be run: {error}", command.get_program().to_string_lossy())),
    }
}

/// The allocator of a program, made of the C `files` of mimalloc by the C compiler `CC` names, else by the system's (`src/cc.rs`
/// looks for one in the same way): where it goes, its sum and its file. It is kept in `out` for as long as nothing of it changes,
/// since this program runs again for every change of `std`.
fn ready(files: &[(&str, &str)], out: &Path) -> Result<(String, String, PathBuf), String> {
    println!("cargo:rerun-if-env-changed=CC");
    let on_windows = || match std::process::Command::new("clang").arg("--version").output() {
        Ok(_) => "clang".into(),
        Err(_) => r"C:\Program Files\LLVM\bin\clang.exe".into(),
    };
    let compiler: OsString = std::env::var_os("CC").filter(|cc| !cc.is_empty()).unwrap_or_else(|| if cfg!(windows) { on_windows() } else { "cc".into() });
    let ask = |words: &[&str]| run(std::process::Command::new(&compiler).args(words)).map(|said| String::from_utf8_lossy(&said).into_owned());
    let place = allocator::place(&ask(&[allocator::OWN, allocator::NAMES].concat())?).ok_or("the C compiler does not say for which machine it compiles")?;
    let oldest = format!("-mmacosx-version-min={}.{}", allocator::OLDEST_MACOS / 10_000, allocator::OLDEST_MACOS / 100 % 100);
    let flags: Vec<OsString> = allocator::OWN.iter().copied().chain(cfg!(target_os = "macos").then_some(&*oldest)).map(OsString::from).collect();
    let parts = allocator::parts(files.iter().find(|(path, _)| *path == "src/static.c").map_or("", |(_, text)| text), cfg!(target_os = "linux"));
    let said = ask(&["--version"])?;
    let of = [compiler.as_os_str(), OsStr::new(&said), OsStr::new(&place)];
    let of = sum(of.into_iter().chain(flags.iter().map(OsString::as_os_str)).map(OsStr::as_encoded_bytes).chain(allocator::made_of(files, &parts).map(str::as_bytes)));
    // The name is the one `src/own_memory.rs` gives the linker.
    let library = out.join(format!("allocator-{of}")).join(if cfg!(windows) { "sg_allocator.lib" } else { "libsg_allocator.a" });
    if !library.is_file() {
        for old in std::fs::read_dir(out).into_iter().flatten().flatten().filter(|entry| entry.file_name().to_string_lossy().starts_with("allocator-")) {
            let _ = std::fs::remove_dir_all(old.path());
        }
        let top = out.join("mimalloc");
        let new = out.join("allocator.new");
        let _ = std::fs::remove_file(&new);
        allocator::make(&compiler, &flags, files, &parts, &top, &new, |command| run(command).map(|_| ()))?;
        let folder = library.parent().unwrap_or(out);
        std::fs::remove_dir_all(&top).and_then(|()| std::fs::create_dir_all(folder)).and_then(|()| std::fs::rename(&new, &library)).map_err(|error| format!("cannot write {}: {error}", library.display()))?;
    }
    let bytes = std::fs::read(&library).map_err(|error| format!("cannot read {}: {error}", library.display()))?;
    Ok((place, sum([of.as_bytes(), &*bytes].into_iter()), library))
}

/// The start of the SHA-256 of `words`, each with a byte after it that ends it.
fn sum<'a>(words: impl Iterator<Item = &'a [u8]>) -> String {
    let mut sum = sha256::Sha256::default();
    for word in words {
        sum.update(word);
        sum.update(&[0]);
    }
    sha256::hex(&sum.finish()[..16])
}

/// The C files of `std` (choice 3314), each written out whole by `src/hacl.rs` and kept beside the table
/// `src/std_c.rs` takes them from: 9 MB of C that is the same for every program, so `sg` writes none of
/// it when it builds one (choice 4590).
fn std_c_files() {
    for folder in ["hacl", "fiat", "s2n", "boring"] {
        println!("cargo:rerun-if-changed=src/runtime/{folder}");
    }
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let mut code = String::from("/// The C files of `std`, each by its path from `src/std/`, written out whole.\nstatic FILES: &[(&str, &str)] = &[\n");
    for (name, unit) in hacl::UNITS {
        let path = out.join(format!("std_c_{}", name.replace('/', "_")));
        std::fs::write(&path, hacl::whole(unit)).unwrap();
        code.push_str(&format!("    ({name:?}, include_str!({path:?})),\n"));
    }
    code.push_str("];\n");
    std::fs::write(out.join("std_c_files.rs"), code).unwrap();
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
    let texts: Vec<(String, String)> = files
        .iter()
        .map(|path| {
            let file: Vec<_> = path.strip_prefix(&std).unwrap().iter().map(|part| part.to_str().unwrap()).collect();
            (file.join("/"), std::fs::read_to_string(path).unwrap())
        })
        .collect();
    for (_, text) in &texts {
        for line in text.lines() {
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
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut brings: Vec<(&String, Vec<String>)> = texts
        .iter()
        .map(|(file, text)| {
            let mut named = std::collections::HashSet::new();
            brought::names_brought(text, 0, &mut named);
            let mut named: Vec<String> = named.into_iter().filter(|name| brought::may_bring(name, &names)).collect();
            named.sort();
            (file, named)
        })
        .collect();
    brings.sort();
    code.push_str("/// The names in each file of `std` that bring other files of it (`brought.rs`), by its path from `src/std/`.\nstatic STD_BRINGS: &[(&str, &[&str])] = &[\n");
    for (file, named) in brings {
        code.push_str(&format!("    ({file:?}, &{named:?}),\n"));
    }
    code.push_str("];\n");
    std::fs::write(Path::new(&std::env::var("OUT_DIR").unwrap()).join("std_names.rs"), code).unwrap();
}
