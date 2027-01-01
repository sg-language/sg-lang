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
    over(&programs(), work)
}

/// The same on other programs.
fn over<R: Send>(programs: &[PathBuf], work: impl Fn(&Path) -> R + Sync) -> Vec<R> {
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

/// What an editor can be shown of a program but for the bodies of `std`, a line for each: what is
/// wrong, each name and the type of each expression in the files of the program and of its
/// packages, what every file declares, and each name in `std` that means something of the program.
fn shown_of(index: &Index, sources: &sg::Sources) -> Vec<String> {
    use sg::index::{Origin, SymbolKind};
    let named = |id: usize| {
        let symbol = &index.symbols[id];
        format!("{} {}:{:?}", symbol.full, sources.files[symbol.file].path, symbol.name_span)
    };
    let mut lines = Vec::new();
    for (at, file) in index.files.iter().enumerate() {
        let (path, of_std) = (&sources.files[at].path, file.origin == Origin::Std);
        for each in &file.refs {
            let meaning = match &each.target {
                Target::Symbol(id) if !of_std || index.symbols[*id].origin != Origin::Std => named(*id),
                other if !of_std => format!("{other:?}"),
                _ => continue,
            };
            lines.push(format!("{path}:{:?} is {meaning}{}", each.span, if each.declares { ", declared here" } else { "" }));
        }
        lines.extend(file.types.iter().filter(|_| !of_std).map(|(span, ty)| format!("{path}:{span:?} is of {ty}")));
        lines.extend(file.outline.iter().map(|id| format!("{path} declares {}", named(*id))));
        lines.extend(file.tests.iter().map(|test| format!("{path} tests {} at {:?}", test.name, test.name_span)));
    }
    for (id, symbol) in index.symbols.iter().enumerate() {
        // What a body of `std` declares for itself, its parameters among them, is known with the body.
        if symbol.origin == Origin::Std && matches!(symbol.kind, SymbolKind::Local | SymbolKind::Parameter | SymbolKind::TypeParameter) {
            continue;
        }
        let (container, ty) = (symbol.container.map(named), symbol.ty.as_ref().map(Ty::to_string));
        lines.push(format!("{}: {:?} in {container:?}, {:?}, `{}`, {ty:?}, {:?}, {:?}, {:?}, {:?}", named(id), symbol.kind, symbol.range, symbol.shown, symbol.doc, symbol.made, symbol.interfaces, (symbol.public, symbol.c_name, symbol.is_static)));
    }
    lines.extend(index.examples.iter().map(|(id, text)| format!("{} is shown with {text:?}", named(*id))));
    lines.extend(index.own_interfaces.iter().map(|(id, all)| format!("{} has {:?}", named(*id), all.iter().map(|id| named(*id)).collect::<std::collections::BTreeSet<_>>())));
    lines.extend(index.copyable.iter().map(|name| format!("{name} is copied")));
    let of_program = |span: Span| sources.files.iter().position(|file| file.start <= span.start && span.end <= file.end).is_some_and(|at| index.files[at].origin != Origin::Std);
    lines.extend(index.idle_casts.iter().filter(|cast| of_program(cast.written)).map(|cast| format!("the cast at {:?} changes nothing", cast.written)));
    lines.sort();
    lines
}

/// An editor that shows no file of `std` passes over the bodies there that nothing the program
/// runs calls (choice 4660). What it shows is what it shows where every one of them is read: over
/// the programs of the repository and the cases that are refused, whose bodies may be read a part.
#[test]
fn what_nothing_calls_of_std_changes_nothing_that_is_shown() {
    sg::fetch::fetch_nothing();
    let cases = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("cases");
    let refused = std::fs::read_dir(cases).unwrap().flatten().map(|entry| entry.path()).filter(|path| path.extension().is_some_and(|ext| ext == "sg") && path.file_name().is_some_and(|name| name.to_string_lossy().starts_with("error_")));
    let mut all: Vec<PathBuf> = refused.collect();
    all.sort();
    all.extend(programs());
    // One in eight of them; `SG_INDEX_ALL` asks for every one, which takes a minute of fourteen cores.
    let each = if std::env::var_os("SG_INDEX_ALL").is_some() { 1 } else { 8 };
    let chosen: Vec<PathBuf> = all.into_iter().step_by(each).collect();
    let compared = over(&chosen, |program| {
        let sources = sg::load_over(program, true, &HashMap::new()).ok()?;
        let told = |found: sg::Examined<(Vec<String>, usize)>| {
            let wrong: Vec<String> = found.wrong.iter().map(|diag| diag.render_in(&sources)).collect();
            let (shown, in_std) = found.seen.unwrap_or_default();
            (wrong, found.unused_uses, shown, in_std)
        };
        let indexed = |prog: &sg::ast::Program, decls: &sg::check::Decls| {
            let index = Index::build(prog, decls, &sources, &[]);
            let in_std = index.files.iter().filter(|file| file.origin == sg::index::Origin::Std).map(|file| file.refs.len()).sum::<usize>();
            (shown_of(&index, &sources), in_std)
        };
        let (whole, reached) = (told(sg::examine(&sources, indexed)), told(sg::examine_reached(&sources, indexed)));
        let first = |one: &[String], other: &[String]| one.iter().find(|line| !other.contains(line)).cloned();
        let differs = (whole.0 != reached.0).then(|| format!("what is wrong: {:?}, and {:?}", whole.0, reached.0))
            .or_else(|| (whole.1 != reached.1).then(|| format!("the `use` lines: {:?}, and {:?}", whole.1, reached.1)))
            .or_else(|| (whole.2 != reached.2).then(|| format!("only where all is read: {:?}; only where not: {:?}", first(&whole.2, &reached.2), first(&reached.2, &whole.2))));
        Some((differs.map(|what| format!("{}: {what}", program.display())), whole.3, reached.3))
    });
    let (mut read, mut names, mut less) = (0, 0, 0);
    let mut differ: Vec<String> = Vec::new();
    for (found, whole, reached) in compared.into_iter().flatten() {
        read += 1;
        names += whole;
        less += reached;
        differ.extend(found);
    }
    println!("{read} programs read both ways; the names known in `std`: {names}, and {less}");
    assert!(read > 3000 / each, "{read} programs read");
    assert!(differ.is_empty(), "{} programs are shown in two ways:\n{}", differ.len(), differ[..differ.len().min(20)].join("\n"));
    // Most of `std` is not read twice here: the two are not the same check.
    assert!(less * 2 < names, "{names} names, and {less}");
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

/// The fields written at depth one between the braces at `open` of `text`, a `{`: each name with
/// a `=` after it.
fn fields_between(text: &str, open: usize) -> Vec<String> {
    let (tokens, _) = sg::lexer::lex_all(text, Span::new(open, text.len()), None);
    let mut written = Vec::new();
    let mut depth = 0;
    for pair in tokens.windows(2) {
        match (&pair[0].tok, &pair[1].tok) {
            (Tok::LBrace | Tok::LParen | Tok::LBracket, _) => depth += 1,
            (Tok::RBrace | Tok::RParen | Tok::RBracket, _) => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            (_, Tok::Assign) if depth == 1 => written.push(text[pair[0].span.start..pair[0].span.end].to_string()),
            _ => {}
        }
    }
    written
}

/// The action that writes the fields a value leaves out (choice 4540), asked after every `{` of
/// the programs of the repository: it is offered only in the braces of a value the check gave
/// the type of a struct, and with what it writes each field of that struct is written there
/// once, those that were there first. And a value the check read that leaves a field out is one
/// it is offered in.
#[test]
fn the_fields_left_out_are_written_in_the_braces_of_a_value_alone() {
    sg::fetch::fetch_nothing();
    let counts = over_programs(|program| {
        let sources = sg::load_over(program, true, &HashMap::new()).ok()?;
        let found = sg::examine(&sources, |prog, decls| Index::build(prog, decls, &sources, &[]));
        let index = found.seen.filter(|_| found.wrong.is_empty())?;
        let (mut asked, mut offered, mut unplaced, mut values) = (0, 0, 0, 0);
        for (at, file) in sources.files.iter().enumerate() {
            if index.files[at].origin != sg::index::Origin::Program {
                continue;
            }
            let text = &sources.text[file.start..file.end];
            let (tokens, _) = sg::lexer::lex_all(text, Span::new(0, text.len()), None);
            for inside in tokens.iter().filter(|token| token.tok == Tok::LBrace).map(|token| token.span.end) {
                asked += 1;
                let Some(fill) = sg::fill::fields_left(&index, &sources, at, inside) else { continue };
                offered += 1;
                let told = || format!("{}: at {inside}, `{}`", file.path, &text[fill.braces.start..fill.braces.end.min(fill.braces.start + 60)]);
                assert_eq!(fill.braces.start + 1, inside, "{}", told());
                // The value: what ends at the `}` and starts in front of the `{`, the smallest.
                let value = index.files[at].types.iter().filter(|(span, _)| span.end == fill.braces.end && span.start < fill.braces.start).min_by_key(|(span, _)| span.end - span.start);
                // The default of a field and the value of a const are given no type there: the
                // name in front of the `{` says the struct.
                let named = || match index.ref_at(at, text[..fill.braces.start].trim_end().len()).map(|named| &named.target) {
                    Some(Target::Symbol(id)) if !text[..fill.braces.start].trim_end().ends_with('>') => index.symbols[*id].ty.as_ref().and_then(|ty| index.owner_symbol(ty)),
                    _ => None,
                };
                unplaced += usize::from(value.is_none());
                let owner = value.and_then(|(_, ty)| index.owner_symbol(ty)).or_else(named).unwrap_or_else(|| panic!("{}: no value of a struct", told()));
                let mut declared: Vec<&str> = index.symbols.iter().filter(|symbol| symbol.kind == sg::index::SymbolKind::Field && symbol.container == Some(owner)).map(|symbol| symbol.name.as_str()).collect();
                assert!(!fill.fields.is_empty() && !fill.edits.is_empty(), "{}", told());
                let mut edits = fill.edits.clone();
                edits.sort_by_key(|(span, _)| std::cmp::Reverse(span.start));
                let mut after = text.to_string();
                for (span, written) in &edits {
                    assert!(fill.braces.start < span.start && span.end < fill.braces.end && text[span.start..span.end].trim().is_empty(), "{}: {span:?}", told());
                    after.replace_range(span.start..span.end, written);
                }
                let mut written = fields_between(&after, fill.braces.start);
                assert!(written.ends_with(&fill.fields), "{}: {written:?}", told());
                written.sort_unstable();
                declared.sort_unstable();
                assert_eq!(written, declared, "{}", told());
            }
        }
        // And the other way: a value of a struct the check read, `Name { ... }`, that leaves a
        // field out is one the action is offered in, unless it may not be built so there.
        for (at, file) in sources.files.iter().enumerate() {
            if index.files[at].origin != sg::index::Origin::Program {
                continue;
            }
            let text = &sources.text[file.start..file.end];
            for (span, ty) in &index.files[at].types {
                let value = &text[span.start..span.end];
                let (Some(owner), Some(open), true) = (index.owner_symbol(ty), value.find('{'), value.ends_with('}')) else { continue };
                let head = value[..open].trim_end();
                let head = head.strip_prefix("new ").map_or(head, |rest| rest.strip_prefix("shared ").unwrap_or(rest));
                let name = head.split('<').next().unwrap();
                if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '.') || !name.rsplit('.').next().unwrap().starts_with(char::is_uppercase) || head.contains(['(', '{']) {
                    continue;
                }
                let open = span.start + open;
                let closed = {
                    let (tokens, _) = sg::lexer::lex_all(text, Span::new(open, span.end), None);
                    let mut depth = 0;
                    tokens.iter().position(|token| {
                        match token.tok {
                            Tok::LBrace | Tok::LParen | Tok::LBracket => depth += 1,
                            Tok::RBrace | Tok::RParen | Tok::RBracket => depth -= 1,
                            _ => {}
                        }
                        depth == 0
                    }).map(|at| tokens[at].span.end)
                };
                if closed != Some(span.end) || sg::fill::fields_left(&index, &sources, at, open + 1).is_some() {
                    continue;
                }
                values += 1;
                let symbol = &index.symbols[owner];
                let home = &sources.files[symbol.file];
                let union = sources.text[home.start..][..symbol.name_span.start].trim_end().ends_with("union");
                let fields: Vec<&sg::index::Symbol> = index.symbols.iter().filter(|symbol| symbol.kind == sg::index::SymbolKind::Field && symbol.container == Some(owner)).collect();
                let hidden = fields.iter().any(|field| !field.public && index.files[field.file].module != index.files[at].module);
                let written = fields_between(text, open);
                assert!(union || hidden || fields.iter().all(|field| written.contains(&field.name)), "{}: at {open}, `{}` leaves a field out and nothing is offered", file.path, &value[..value.len().min(80)]);
            }
        }
        Some((asked, offered, unplaced, values))
    });
    let (asked, offered, unplaced, values) = counts.iter().flatten().fold((0, 0, 0, 0), |sum, each| (sum.0 + each.0, sum.1 + each.1, sum.2 + each.2, sum.3 + each.3));
    println!("{asked} braces, the action offered in {offered}, {unplaced} of them outside a body; {values} values with nothing to write");
    assert!(offered > 100 && unplaced * 10 < offered && values > 100, "{offered} of {asked}, {unplaced} outside a body, {values} values with nothing to write");
}
