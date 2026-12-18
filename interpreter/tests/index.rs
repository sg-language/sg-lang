//! What holds the index of the language server true (`src/index.rs`): over the programs of the
//! repository, every name that is written is either known to it, with the text at its place
//! being the name of what it means, or one of a few kinds of names it does not hold, each
//! counted here with its reason. A name outside those kinds is a hole in the index, and fails.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use sg::diag::Span;
use sg::index::{Index, Target};
use sg::lexer::{lex, Part, Tok, Token};
use sg::types::Ty;

/// The names written in a stretch of a text, each with the two tokens before it; the names
/// inside the braces of a `$"..."` too.
fn names_of(text: &str, span: Span, nested: bool, found: &mut Vec<(Span, String, [Option<Tok>; 2])>) {
    let Ok(tokens) = lex(text, span, nested) else { return };
    let mut before: [Option<Tok>; 2] = [None, None];
    for Token { tok, span } in tokens {
        match &tok {
            Tok::Ident(name) => found.push((span, name.clone(), before.clone())),
            Tok::Interp(parts) => {
                for part in parts {
                    if let Part::Code(code, _) = part {
                        names_of(text, *code, true, found);
                    }
                }
            }
            _ => {}
        }
        before = [before[1].take(), Some(tok)];
    }
}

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

/// `work` on each of `programs()`, on every thread of the machine: what each gave, in the order
/// of the programs.
fn over_programs<R: Send>(work: impl Fn(&Path) -> R + Sync) -> Vec<R> {
    let programs = programs();
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<Option<R>>> = Mutex::new(programs.iter().map(|_| None).collect());
    let threads = std::thread::available_parallelism().map_or(4, |count| count.get());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| loop {
                let at = next.fetch_add(1, Ordering::Relaxed);
                let Some(program) = programs.get(at) else { return };
                let gave = work(program);
                done.lock().unwrap()[at] = Some(gave);
            });
        }
    });
    done.into_inner().unwrap().into_iter().map(|gave| gave.unwrap()).collect()
}

/// The language's own names: those with a page of their own, and those the checker knows.
fn is_of_the_language(name: &str, pages: &HashSet<&str>) -> bool {
    // `_` takes any value; `System` is the door of the language's own module to the system;
    // `Formatter` and `ISendable` are written only in the head of `format` and after `unsafe`.
    pages.contains(name) || sg::check::is_language_name(name) || ["_", "System", "Entropy", "Formatter", "ISendable", "from", "not", "this", "std", "select", "ended", "cancelled"].contains(&name)
}

/// Whether `name` after a value of `ty` is the `encode` or the `decode` of a type of `std` that the
/// model writes and reads itself (`DateTime`, `Duration`, choices 3205, 3216, 3217).
fn made_by_the_model(ty: &Ty, name: &str) -> bool {
    matches!(ty.strip_borrow(), Ty::Struct(full) if sg::check::of_the_model(full)) && (name == "encode" || name == "decode")
}

#[test]
fn every_name_is_known_or_of_a_kind_the_index_does_not_hold() {
    sg::fetch::fetch_nothing();
    let pages: HashSet<&str> = include_str!("../src/help/names.tsv").lines().filter(|line| !line.starts_with('#')).filter_map(|line| line.split('\t').next()).collect();
    // Of each program, the names of each kind and the holes; `None` for one passed over.
    let read_each = over_programs(|program| {
        let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
        let mut holes: Vec<String> = Vec::new();
        let sources = sg::load_over(program, true, &HashMap::new()).ok()?;
        let found = sg::examine(&sources, |prog, decls| Index::build(prog, decls, &sources, &[]));
        // A program that does not check is not held to this: its bodies are read only as far as
        // their first mistake.
        let index = found.seen.filter(|_| found.wrong.is_empty())?;
        assert_eq!(index.files.len(), sources.files.len());
        for (at, file) in sources.files.iter().enumerate() {
            let text = &sources.text[file.start..file.end];
            let refs = &index.files[at].refs;
            // In the order they are written, no two sharing a byte, each inside the file.
            for pair in refs.windows(2) {
                assert!(pair[0].span.end <= pair[1].span.start, "{}: two names share a byte at {:?} and {:?}", file.path, pair[0].span, pair[1].span);
            }
            for named in refs {
                assert!(named.span.start < named.span.end && named.span.end <= text.len(), "{}: {:?}", file.path, named.span);
                let written = &text[named.span.start..named.span.end];
                match &named.target {
                    // The text at a name is the name of what it means, and where that is declared
                    // the same name is written (`this` is declared by the head of its method).
                    Target::Symbol(id) => {
                        let symbol = &index.symbols[*id];
                        assert_eq!(written, symbol.name, "{}: at {:?}", file.path, named.span);
                        let home = &sources.files[symbol.file];
                        let declared = &sources.text[home.start..home.end][symbol.name_span.start..symbol.name_span.end];
                        assert!(declared == symbol.name || symbol.name == "this", "{}: `{}` is declared where `{declared}` is written", home.path, symbol.name);
                    }
                    Target::Language(full) => assert!(full.ends_with(written), "{}: `{written}` for {full}", file.path),
                    Target::Module(module) => assert!(!written.is_empty() && (module.ends_with(written) || written.ends_with(module.rsplit('.').next().unwrap())), "{}: `{written}` for the module {module}", file.path),
                }
            }
            for pair in index.files[at].types.windows(2) {
                assert!(pair[0].0 != pair[1].0 && (pair[0].0.start, pair[0].0.end) < (pair[1].0.start, pair[1].0.end), "{}: the types are not in order", file.path);
            }
            let mut names = Vec::new();
            names_of(&sources.text, Span::new(file.start, file.end), false, &mut names);
            for (span, name, before) in names {
                let span = Span::new(span.start - file.start, span.end - file.start);
                let kind = if refs.binary_search_by_key(&(span.start, span.end), |each| (each.span.start, each.span.end)).is_ok() {
                    "known"
                } else if matches!(before[1], Some(Tok::Dot)) && !index.files[at].types.iter().any(|(of, ty)| of.end + 1 == span.start && index.owner_symbol(ty).is_some() && !made_by_the_model(ty, &name)) {
                    // `text.length()`, `File.open(path)`: what a type of the language has is not
                    // declared in any file. What stands before the dot is not of a type of the
                    // program, or is a type of `std` whose `encode` the model writes, which is
                    // read as what it stands for as that of a number is (`moment.encode(ref to)`).
                    "a member of a type of the language"
                } else if is_of_the_language(&name, &pages) {
                    "a word or a name of the language"
                } else if matches!(before[1], Some(Tok::Break | Tok::Continue)) || text[span.end..].starts_with(':') {
                    "the name of a loop"
                } else if matches!(&before[1], Some(Tok::Ident(word)) if word == "from") || matches!((&before[0], &before[1]), (Some(Tok::Ident(_)), Some(Tok::Colon))) {
                    // `struct Token<from source>`, `from source` in the head of a method: what a
                    // borrow comes from, when it is not a parameter. It gets a kind of its own later.
                    "the source of a borrow"
                } else {
                    let line = text[..span.start].matches('\n').count() + 1;
                    holes.push(format!("{}:{line}: `{name}`", file.path.rsplit('/').next().unwrap_or_default()));
                    "a hole"
                };
                *counts.entry(kind).or_default() += 1;
            }
        }
        Some((counts, holes))
    });
    let (mut read, mut refused) = (0, 0);
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    let mut holes: Vec<String> = Vec::new();
    for each in read_each {
        let Some((counted, found)) = each else {
            refused += 1;
            continue;
        };
        read += 1;
        for (kind, count) in counted {
            *counts.entry(kind).or_default() += count;
        }
        for hole in found {
            if holes.len() < 60 && !holes.contains(&hole) {
                holes.push(hole);
            }
        }
    }
    println!("{read} programs read, {refused} passed over; the names: {counts:?}");
    assert!(read > 450, "{read} programs read");
    assert!(holes.is_empty(), "names the index does not know and should ({} in all):\n{}", counts["a hole"], holes.join("\n"));
    // Most names are known: what the index holds is not a small part of what is written.
    let all: usize = counts.values().sum();
    assert!(counts["known"] * 10 > all * 7, "{counts:?}");
}

/// What holds the call hierarchy true (`src/calls.rs`, choices 2558 and 2559): over the programs
/// of the repository that check, every place that writes the name of a function or a method
/// is shown under what it is in, and what a caller is shown to call from a place is what that
/// place is shown as calling into.
#[test]
fn every_call_is_shown_under_what_it_is_in() {
    use sg::calls::{self, Caller};
    sg::fetch::fetch_nothing();
    // Of each program that checks, the places of calls, those under no caller and how long it took.
    let read_each = over_programs(|program| {
        let sources = sg::load_over(program, true, &HashMap::new()).ok()?;
        let found = sg::examine(&sources, |prog, decls| Index::build(prog, decls, &sources, &[]));
        let index = found.seen.filter(|_| found.wrong.is_empty())?;
        let (mut places, mut outside) = (0, Vec::new());
        let started = std::time::Instant::now();
        let mut into: HashSet<(Caller, usize, usize, usize, usize)> = HashSet::new();
        for id in 0..index.symbols.len() {
            if calls::callable(&index, &Target::Symbol(id)).is_none() {
                continue;
            }
            let symbol = &index.symbols[id];
            let written: Vec<(usize, Span)> = index.files.iter().enumerate().flat_map(|(file, known)| known.refs.iter().filter(move |each| each.target == Target::Symbol(id) && !each.declares && !(symbol.file == file && symbol.name_span == each.span)).map(move |each| (file, each.span))).collect();
            let shown: Vec<(usize, Span)> = calls::incoming(&index, id).into_iter().flat_map(|(caller, file, spans)| {
                spans.iter().for_each(|span| {
                    into.insert((caller, id, file, span.start, span.end));
                });
                spans.into_iter().map(move |span| (file, span))
            }).collect();
            places += written.len();
            for place in written.iter().filter(|place| !shown.contains(place)) {
                let file = &sources.files[place.0];
                outside.push(format!("{}: `{}` at {:?}", file.path, symbol.name, place.1));
            }
        }
        // Each caller's calls out, from the places the calls in were shown from.
        let callers: HashSet<Caller> = into.iter().map(|(caller, ..)| *caller).collect();
        let mut out: HashSet<(Caller, usize, usize, usize, usize)> = HashSet::new();
        for caller in callers {
            let (file, _) = calls::range_of(&index, caller).unwrap();
            for (id, spans) in calls::outgoing(&index, caller) {
                out.extend(spans.into_iter().map(|span| (caller, id, file, span.start, span.end)));
            }
        }
        assert_eq!(into, out, "{}: the calls in and the calls out differ", program.display());
        Some((places, outside, started.elapsed()))
    });
    let (mut programs_read, mut places, mut slowest) = (0, 0, (std::time::Duration::ZERO, String::new()));
    let mut outside: Vec<String> = Vec::new();
    for (program, each) in programs().iter().zip(read_each) {
        let Some((placed, under_none, took)) = each else { continue };
        programs_read += 1;
        places += placed;
        outside.extend(under_none);
        if took > slowest.0 {
            slowest = (took, program.display().to_string());
        }
    }
    eprintln!("{programs_read} programs, {places} places of calls; the slowest program took {:?} for all its functions: {}", slowest.0, slowest.1);
    assert!(programs_read > 100, "{programs_read}");
    assert!(outside.is_empty(), "{} places under no caller:\n{}", outside.len(), outside.join("\n"));
}

/// A branch of `if System.typeIs<E, JsonWriter>()` (choice 3260) is no part of the function as
/// it is written, where `E` is any type, and is read for the index all the same, with `E` being
/// the type asked: the names in it are known, a field of that type among them.
#[test]
fn the_branch_of_a_type_asked_is_known() {
    sg::fetch::fetch_nothing();
    let program = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("std").join("json").join("ok_json_writer.sg");
    let Ok(sources) = sg::load_over(&program, true, &HashMap::new()) else { panic!("{} is not read", program.display()) };
    let found = sg::examine(&sources, |prog, decls| Index::build(prog, decls, &sources, &[]));
    let index = found.seen.filter(|_| found.wrong.is_empty()).expect("the program checks");
    let at = sources.files.iter().position(|file| file.path.replace('\\', "/").ends_with("std/json/json.sg")).expect("the module of JSON is read");
    let file = &sources.files[at];
    let text = &sources.text[file.start..file.end];
    for (asked, branch, field) in [("JsonWriter", "if to.sorted {", "sorted"), ("JsonStream", "if to.w.sorted {", "w")] {
        let question = text.find(&format!("if System.typeIs<E, {asked}>()")).expect("the question is written");
        let line = question + text[question..].find(branch).expect("the branch is written");
        let named = |word: &str| {
            let start = line + branch.find(word).unwrap();
            let known = index.ref_at(at, start).unwrap_or_else(|| panic!("`{word}` in the branch of `{asked}` is not known"));
            let Target::Symbol(id) = &known.target else { panic!("`{word}` in the branch of `{asked}`: {:?}", known.target) };
            &index.symbols[*id]
        };
        assert_eq!(named("to").name, "to");
        let member = named(field);
        assert_eq!(member.name, field);
        // A field of the type asked: `to` was read as that type there, not as the type parameter.
        assert_eq!(member.container.map(|owner| index.symbols[owner].name.as_str()), Some(asked));
    }
}
