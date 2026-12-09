//! What holds the signature help of the language server true (`src/signature.rs`, choice 2532):
//! over the programs of the repository, at a call written in a program, right after its `(` and
//! right after the last of its own commas, what is shown is what the call calls, and the parameter
//! being written is the one the commas count: once with the rest of the line still there, and once
//! with the line cut at the cursor. A call where it is not is a place the signature help does not
//! know of, and none is allowed: the line being written is closed the way completion closes it
//! (choice 2793).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use sg::diag::Span;
use sg::index::{Index, Origin, SymbolKind, Target};
use sg::lexer::{self, Tok};

/// The programs of the repository: each `ok_` case of the tests, each folder with a `main.sg`
/// and each file that is a program of its own among the examples, the trials and the tests of the modules inside `std`.
fn programs() -> Vec<PathBuf> {
    let interpreter = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut found: Vec<PathBuf> = std::fs::read_dir(interpreter.join("tests").join("cases")).unwrap().flatten().map(|entry| entry.path()).filter(|path| path.extension().is_some_and(|ext| ext == "sg") && path.file_name().is_some_and(|name| name.to_string_lossy().starts_with("ok_"))).collect();
    let mut folders = vec![interpreter.join("examples"), interpreter.join("..").join("trials"), interpreter.join("tests").join("std")];
    while let Some(folder) = folders.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else { continue };
        let entries: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
        if entries.iter().any(|path| path.file_name().is_some_and(|name| name == "main.sg")) {
            found.push(folder.clone());
        } else {
            found.extend(entries.iter().filter(|path| path.is_file() && path.extension().is_some_and(|ext| ext == "sg")).cloned());
        }
        folders.extend(entries.into_iter().filter(|path| path.is_dir() && path.file_name().is_some_and(|name| name != "target" && name != "rust" && name != "c" && name != "zig")));
    }
    found.sort();
    found
}

/// How many calls of each program are asked about: spread over what it writes, so that a large
/// program costs no more than a few small ones.
const PER_PROGRAM: usize = 6;

/// Where the cursor is put in the call whose `(` starts at `paren`: right after the `(`, and
/// right after the last comma of the call itself, with the number of commas before each.
fn places_in_call(text: &str, paren: usize) -> Vec<(usize, usize)> {
    let (tokens, _) = lexer::lex_all(text, Span::new(0, text.len()), None);
    let Some(first) = tokens.iter().position(|token| token.span.start == paren && token.tok == Tok::LParen) else { return Vec::new() };
    let mut places = vec![(paren + 1, 0)];
    let mut depth = 0;
    let mut commas = 0;
    // How deep in the types a type holds, `HashMap<string, int>()`: their commas are not the call's.
    let mut types = 0;
    for (number, token) in tokens.iter().enumerate().skip(first) {
        match token.tok {
            Tok::Lt if sg::signature::opens_types(&tokens, number) => types += 1,
            Tok::Gt if types > 0 => types -= 1,
            _ if types > 0 => {}
            Tok::LParen | Tok::LBracket | Tok::LBrace => depth += 1,
            Tok::RParen | Tok::RBracket | Tok::RBrace => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            Tok::Comma if depth == 1 => {
                commas += 1;
                if places.len() == 1 {
                    places.push((token.span.end, commas));
                } else {
                    places[1] = (token.span.end, commas);
                }
            }
            _ => {}
        }
    }
    places
}

/// The lines `SG_SIGNATURE_AT` names, if it is set: a file with a `path:line` in each of its
/// lines, as a run writes a miss, so that what a run of every call missed is asked again alone,
/// in seconds. The line is the one the name of the call is written on.
fn places_named() -> Option<std::collections::HashSet<(String, usize)>> {
    let listed = std::fs::read_to_string(std::env::var_os("SG_SIGNATURE_AT")?).expect("the file `SG_SIGNATURE_AT` names is read");
    let place = |word: &str| {
        let (path, line) = word.rsplit_once(':')?;
        Some((path.to_string(), line.parse().ok()?))
    };
    Some(listed.lines().filter_map(|line| line.split('\t').find_map(place)).collect())
}

#[test]
fn a_call_written_shows_what_it_calls() {
    sg::fetch::fetch_nothing();
    let programs = programs();
    let only = places_named();
    let next = AtomicUsize::new(0);
    let (asked, passed_over, arms) = (AtomicUsize::new(0), AtomicUsize::new(0), AtomicUsize::new(0));
    let missed: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let no_row: Mutex<std::collections::BTreeSet<String>> = Mutex::new(Default::default());
    let threads = std::thread::available_parallelism().map_or(4, |count| count.get());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| loop {
                let Some(program) = programs.get(next.fetch_add(1, Ordering::Relaxed)) else { return };
                let Ok(sources) = sg::load_over(program, true, &HashMap::new()) else { continue };
                let found = sg::examine(&sources, |prog, decls| Index::build(prog, decls, &sources, &[]));
                let Some(index) = found.seen.filter(|_| found.wrong.is_empty()) else { continue };
                let mut calls: Vec<(usize, usize, usize, Target)> = Vec::new();
                for (file, known) in index.files.iter().enumerate() {
                    if !matches!(known.origin, Origin::Program | Origin::LocalPackage) {
                        continue;
                    }
                    let read = &sources.files[file];
                    let text = &sources.text[read.start..read.end];
                    let declared: std::collections::HashSet<(usize, usize)> = index.symbols.iter().filter(|symbol| symbol.file == file).map(|symbol| (symbol.name_span.start, symbol.name_span.end)).collect();
                    for each in known.refs.iter().filter(|each| !each.declares && !declared.contains(&(each.span.start, each.span.end)) && text[each.span.end..].starts_with('(')) {
                        calls.push((file, each.span.start, each.span.end, each.target.clone()));
                    }
                }
                // `SG_SIGNATURE_ALL` asks about every call, as a slower look for holes; so does
                // `SG_SIGNATURE_AT`, on the lines it names alone.
                let step = if std::env::var_os("SG_SIGNATURE_ALL").is_some() || only.is_some() { 1 } else { calls.len().div_ceil(PER_PROGRAM).max(1) };
                for (file, start, end, target) in calls.into_iter().step_by(step) {
                    let read = &sources.files[file];
                    let text = &sources.text[read.start..read.end];
                    let name = &text[start..end];
                    if only.as_ref().is_some_and(|only| !only.contains(&(read.path.clone(), text[..start].matches('\n').count() + 1))) {
                        continue;
                    }
                    // What is looked for: the line that declares it, or a row of its page.
                    let expected = match &target {
                        Target::Symbol(id) if matches!(index.symbols[*id].kind, SymbolKind::Function | SymbolKind::Method | SymbolKind::Variant) => Some(index.symbols[*id].shown.replace("std.", "")),
                        // `print` and the others of the language are rows of no type (choice 2544).
                        Target::Language(full) => {
                            let (owner, member) = full.rsplit_once('.').unwrap_or(("", full));
                            if sg::help::member(owner, member).is_empty() {
                                no_row.lock().unwrap().insert(full.clone());
                                continue;
                            }
                            None
                        }
                        // A value of a function.
                        _ => {
                            passed_over.fetch_add(1, Ordering::Relaxed);
                            continue;
                        }
                    };
                    let path = PathBuf::from(&read.path);
                    for (at, commas) in places_in_call(text, end) {
                        let line_end = text[at..].find('\n').map_or(text.len(), |found| at + found);
                        for (way, written) in [("whole line", text.to_string()), ("line cut", format!("{}{}", &text[..at], &text[line_end..]))] {
                            asked.fetch_add(1, Ordering::Relaxed);
                            let texts = HashMap::from([(path.clone(), written.clone())]);
                            // Read as the index was, with every module and its tests.
                            let found = sg::signature::at_cursor(program, true, texts, &path, &path, at, &[]);
                            let right = found.as_ref().is_some_and(|help| {
                                help.active_parameter == commas
                                    && match &expected {
                                        Some(label) => help.signatures.iter().any(|each| &each.label == label),
                                        None => !help.signatures.is_empty(),
                                    }
                            });
                            // An arm of a `match` cut before its `=>`: a variant in a pattern, as
                            // completion does not read it either (`tests/complete.rs`).
                            if !right && way == "line cut" && text[at..line_end].contains("=>") {
                                arms.fetch_add(1, Ordering::Relaxed);
                            } else if !right {
                                let line = text[..at].matches('\n').count() + 1;
                                let shown: String = text[text[..start].rfind('\n').map_or(0, |found| found + 1)..line_end].trim().chars().take(90).collect();
                                let got = found.map_or("nothing".to_string(), |help| format!("{:?} at {}", help.signatures.iter().map(|each| each.label.as_str()).collect::<Vec<_>>(), help.active_parameter));
                                missed.lock().unwrap().push(format!("{way}\t{}:{line}\t`{name}` comma {commas}\t{got}\t{shown}", read.path));
                            }
                        }
                    }
                }
            });
        }
    });
    let missed = missed.into_inner().unwrap();
    let no_row = no_row.into_inner().unwrap();
    eprintln!("{} places asked, {} calls passed over, {} in arms cut before `=>`, {} missed, {} members of the language with no row", asked.load(Ordering::Relaxed), passed_over.load(Ordering::Relaxed), arms.load(Ordering::Relaxed), missed.len(), no_row.len());
    if std::env::var_os("SG_SIGNATURE_SHOW").is_some() {
        for each in &no_row {
            eprintln!("  no row: {each}");
        }
    }
    for each in missed.iter().take(if std::env::var_os("SG_SIGNATURE_SHOW").is_some() { usize::MAX } else { 400 }) {
        eprintln!("  {each}");
    }
    assert!(missed.is_empty(), "{} calls did not show what they call", missed.len());
    // A member of the language shows the row of its page: one with no row is a gap of the pages
    // (website/docs/library/), as where completion offers it (`tests/complete.rs`).
    assert!(no_row.is_empty(), "members of the language with no row in the pages of the library: {no_row:?}");
}

/// What is shown in the shapes the signature help once missed, which a look at every call found:
/// a call with a type that holds types before the cursor, `put(HashMap<string, int>(), `, whose
/// comma is not the call's; a call on a line that goes on from the lines above it, with what
/// they opened to close; one in the first line of a head written over two, the second starting
/// with its operator; and one in a line whose lines below go on from what the line cut no
/// longer writes: the arms of a `match` in a value, the items of an array in a call.
#[test]
fn what_is_shown_in_the_shapes_once_missed() {
    sg::fetch::fetch_nothing();
    let text = "struct Pair {\n    string left\n    string right\n}\n\nunion Wrong {\n    Statement(string text)\n    Other\n}\n\nint best(read List<int> xs, read Func<read int, bool> keep, read Func<read int, int> score) {\n    var most = 0\n    for x in xs {\n        if keep(x) && score(x) > most {\n            most = score(x)\n        }\n    }\n    return most\n}\n\nint sum(read int[] values) {\n    var total = 0\n    for value in values {\n        total += value\n    }\n    return total\n}\n\nint put(HashMap<string, int> seen, int more) {\n    return (int)seen.length() + more\n}\n\nbool isDigit(byte b) {\n    return b >= '0' && b <= '9'\n}\n\nResult<int, Wrong> counted(read string name, read List<int> values) {\n    if values.length() == 0 {\n        return Error(Wrong.Statement(\n            $\"table {name} has {values.length()} values\".toString()))\n    }\n    return Ok((int)values.length())\n}\n\nint digits(read string text) {\n    var bytes = text.asBytes()\n    var at = 0\n    while at < bytes.length() && (isDigit(bytes[at])\n            || bytes[at] == '.' && at > 0) {\n        at += 1\n    }\n    return at\n}\n\nstring pairOf(int k) {\n    var p = Pair { left = \"L\".clone(), right = match k {\n        0 => \"R\".clone()\n        _ => return \"no pair\".clone()\n    } }\n    return $\"{p.left}{p.right}\".toString()\n}\n\nvoid main() {\n    var xs = List<int> { 1, 2, 3 }\n    print(put(HashMap<string, int>(), 1))\n    match counted(\"t\", read xs) {\n        Ok(count) => print(count)\n        Error(_) => print(\"none\")\n    }\n    print(digits(\"12.5\"))\n    print(pairOf(0))\n    print(sum(read int[3] {\n        xs[0], best(read xs, x => x > 0, x => x), 3 }))\n}\n";
    let path = std::env::temp_dir().join(format!("sg-signature-shapes-{}.sg", std::process::id()));
    std::fs::write(&path, text).unwrap();
    // `before` ends with the `(` of the call or with a comma of it, where the cursor is; the
    // line is whole, or cut there as it is being written.
    let shown = |before: &str, cut: bool| -> Option<(Vec<String>, usize)> {
        let at = text.find(before).unwrap_or_else(|| panic!("`{before}` is in the program")) + before.len();
        let line_end = text[at..].find('\n').map_or(text.len(), |end| at + end);
        let written = match cut {
            true => format!("{}{}", &text[..at], &text[line_end..]),
            false => text.to_string(),
        };
        let found = sg::signature::at_cursor(&path, false, HashMap::from([(path.clone(), written)]), &path, &path, at, &[]);
        found.map(|help| (help.signatures.into_iter().map(|each| each.label).collect(), help.active_parameter))
    };
    // What the label shown holds, and the parameter being written.
    let places = [
        ("print(put(", "put", 0),
        ("print(put(HashMap<string, int>(), ", "put", 1),
        ("return Error(Wrong.Statement(", "Statement", 0),
        ("} values\".toString(", "toString", 0),
        ("    while at < bytes.length(", "length", 0),
        ("&& (isDigit(", "isDigit", 0),
        ("var p = Pair { left = \"L\".clone(", "clone", 0),
        ("print(pairOf(0))\n    print(", "print", 0),
        ("print(pairOf(0))\n    print(sum(", "sum", 0),
        ("        xs[0], best(", "best", 0),
        ("        xs[0], best(read xs, ", "best", 1),
    ];
    for cut in [false, true] {
        for (before, name, parameter) in places {
            let found = shown(before, cut);
            let right = found.as_ref().is_some_and(|(labels, at)| *at == parameter && labels.iter().any(|label| label.contains(name)));
            assert!(right, "`{name}` after `{before}`, {}: {found:?}", if cut { "the line cut" } else { "the whole line" });
        }
    }
    std::fs::remove_file(&path).unwrap();
}
