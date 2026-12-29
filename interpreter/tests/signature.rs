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

/// The name of a parameter as a signature writes it, `int port = 80`: the last word before its
/// default.
fn name_of(parameter: &str) -> &str {
    parameter.split(" = ").next().unwrap_or("").rsplit(' ').next().unwrap_or("")
}

/// The names of the parameters `shown` declares for `name`, without its `this`.
fn names_of(shown: &str, name: &str) -> Vec<String> {
    let text = format!("{shown} {{\n}}");
    let (tokens, _) = lexer::lex_all(&text, Span::new(0, text.len()), None);
    let mut open = tokens.iter().position(|token| text[token.span.start..token.span.end] == *name).expect("the name is in its declaration") + 1;
    while tokens[open].tok != Tok::LParen {
        open += 1;
    }
    let (mut depth, mut names, mut default) = (0, Vec::new(), false);
    for (at, token) in tokens.iter().enumerate().skip(open) {
        match token.tok {
            Tok::LParen | Tok::LBracket | Tok::LBrace => depth += 1,
            Tok::Lt if !default => depth += 1,
            Tok::Gt if !default => depth -= 1,
            _ => {}
        }
        // The last word before a `,`, a `=` or the `)` of the list itself.
        if depth == 1 && !default && matches!(token.tok, Tok::Comma | Tok::Assign | Tok::RParen) && at > open + 1 {
            let last = &text[tokens[at - 1].span.start..tokens[at - 1].span.end];
            if last != "this" {
                names.push(last.to_string());
            }
        }
        match token.tok {
            Tok::Assign if depth == 1 => default = true,
            Tok::Comma if depth == 1 => default = false,
            Tok::RParen | Tok::RBracket | Tok::RBrace => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            break;
        }
    }
    names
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
    // `SG_SIGNATURE_ALL` asks about more calls, as a slower look for holes that tells each miss as it
    // is found (with `--nocapture`): so many of each program, `SG_SIGNATURE_ALL=20`, or every one,
    // which takes long, since one thread asks about all of a large program.
    let more = std::env::var("SG_SIGNATURE_ALL").ok();
    let per_program = more.as_ref().map_or(PER_PROGRAM, |count| count.parse().ok().filter(|count| *count > 1).unwrap_or(usize::MAX));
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
                // Every call on the lines `SG_SIGNATURE_AT` names.
                let step = if only.is_some() { 1 } else { calls.len().div_ceil(per_program).max(1) };
                for (file, start, end, target) in calls.into_iter().step_by(step) {
                    let read = &sources.files[file];
                    let text = &sources.text[read.start..read.end];
                    let name = &text[start..end];
                    if only.as_ref().is_some_and(|only| !only.contains(&(read.path.clone(), text[..start].matches('\n').count() + 1))) {
                        continue;
                    }
                    // What is looked for: the parameters of the line that declares it, or a row of its
                    // page.
                    let expected = match &target {
                        Target::Symbol(id) if matches!(index.symbols[*id].kind, SymbolKind::Function | SymbolKind::Method | SymbolKind::Variant) => Some(names_of(&index.symbols[*id].shown, &index.symbols[*id].name)),
                        // A type made by its name shows its `create` (choice 4405).
                        Target::Symbol(id) if matches!(index.symbols[*id].kind, SymbolKind::Struct | SymbolKind::Alias) => {
                            let owner = match &index.symbols[*id].ty {
                                Some(ty) if index.symbols[*id].kind == SymbolKind::Alias => index.owner_symbol(ty),
                                _ => Some(*id),
                            };
                            let create = owner.and_then(|owner| index.symbols.iter().find(|symbol| symbol.container == Some(owner) && symbol.kind == SymbolKind::Method && symbol.name == "create"));
                            let Some(create) = create else {
                                passed_over.fetch_add(1, Ordering::Relaxed);
                                continue;
                            };
                            Some(names_of(&create.shown, "create"))
                        }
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
                                        Some(names) => help.signatures.iter().any(|each| each.label.contains(name) && each.parameters.iter().map(|(from, to)| name_of(&each.label[*from..*to])).eq(names.iter().map(String::as_str))),
                                        // A row of the page, its own name in it.
                                        None => !help.signatures.is_empty() && help.signatures.iter().all(|each| !each.label.contains(" this") && [format!("{name}("), format!("{name}<")].iter().any(|called| each.label.contains(called))),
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
                                let miss = format!("{way}\t{}:{line}\t`{name}` comma {commas}\t{got}\t{shown}", read.path);
                                if more.is_some() {
                                    eprintln!("  {miss}");
                                }
                                missed.lock().unwrap().push(miss);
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
    let text = "struct Pair {\n    string left\n    string right\n}\n\nunion Wrong {\n    Statement(string text)\n    Other\n}\n\nint best(read List<int> xs, read Func<read int, bool> keep, read Func<read int, int> score) {\n    var most = 0\n    for x in xs {\n        if keep(x) && score(x) > most {\n            most = score(x)\n        }\n    }\n    return most\n}\n\nint sum(read int[] values) {\n    var total = 0\n    for value in values {\n        total += value\n    }\n    return total\n}\n\nint put(HashMap<string, int> seen, int more) {\n    return (int)seen.length() + more\n}\n\nbool isDigit(byte b) {\n    return b >= '0' && b <= '9'\n}\n\nResult<int, Wrong> counted(read string name, read List<int> values) {\n    if values.length() == 0 {\n        return Error(Wrong.Statement(\n            $\"table {name} has {values.length()} values\".toString()))\n    }\n    return Ok((int)values.length())\n}\n\nint digits(read string text) {\n    var bytes = text.asBytes()\n    var at = 0\n    while at < bytes.length() && (isDigit(bytes[at])\n            || bytes[at] == '.' && at > 0) {\n        at += 1\n    }\n    return at\n}\n\nstring pairOf(int k) {\n    var p = Pair { left = \"L\".clone(), right = match k {\n        0 => \"R\".clone()\n        _ => return \"no pair\".clone()\n    } }\n    return $\"{p.left}{p.right}\".toString()\n}\n\nvoid main() {\n    var xs = List<int> { 1, 2, 3 }\n    print(put(HashMap<string, int>(), 1))\n    match counted(\"t\", xs) {\n        Ok(count) => print(count)\n        Error(_) => print(\"none\")\n    }\n    print(digits(\"12.5\"))\n    print(pairOf(0))\n    print(sum(int[3] {\n        xs[0], best(xs, x => x > 0, x => x), 3 }))\n}\n";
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
        ("        xs[0], best(xs, ", "best", 1),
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

/// A call is shown as it is written (choice 4405): without its `this` and `public`, with the types
/// known at the call in the place of `T`, with the defaults of its parameters, and a type made by
/// its name with the parameters of its `create`.
#[test]
fn a_call_is_shown_as_it_is_written() {
    sg::fetch::fetch_nothing();
    let head = "struct Size {\n    int width\n    int height\n\n    // A size of these sides.\n    public Size create(int width, int height = 1 + 2) {\n        return Size { width = width, height = height }\n    }\n\n    public bool fits(read this, int width, string by = \"a, b)\", bool turned = false) {\n        return turned || width <= this.width && by.length() > 0\n    }\n}\n\nstruct Options : ICopyable {\n    int depth = 3\n    bool strict = true\n}\n\nstruct Stack<T> {\n    List<T> items\n\n    Stack<T> create(nint room) {\n        return Stack<T> { items = List<T>.withCapacity(room) }\n    }\n\n    void push(ref this, T item) {\n        this.items.add(item)\n    }\n}\n\nunion Maybe<T> {\n    Some(T value)\n    None\n}\n\ninterface ISame {\n    int key(read this)\n\n    bool same(read this, read Self other) {\n        return this.key() == other.key()\n    }\n}\n\nenum Level : int, ISame {\n    Low = 1\n\n    int key(read this) {\n        return 1\n    }\n}\n\nalias Dims = Size\nalias Ints = Stack<int>\n\nvoid open(string path, Options options = Options { depth = 2, strict = false }, int times = 3) {\n    print(path)\n}\n\nT larger<T>(T a, T b) where T : IComparable {\n    return a.compare(b) > 0 ? a : b\n}\n\nvoid main() {\n    var names = List<string> { \"a\" }\n    var counts = HashMap<string, int>()\n    var size = Size(3, 4)\n    var stack = Stack<int>(1)\n    var level = Level.Low\n    int? maybe = 1\n    var some = List<int?>()\n    var four = int[4] { 1, 2, 3, 4 }\n    var boxed = new List<double>()\n    var kept = List<Options>()\n    var sizes = List<Size>()\n    var pairs = List<Maybe<int>>()\n";
    let path = std::env::temp_dir().join(format!("sg-signature-written-{}.sg", std::process::id()));
    std::fs::write(&path, format!("{head}}}\n")).unwrap();
    // The call with the cursor in it, what is shown, and the parameter being written.
    let calls: &[(&str, &[&str], Option<&str>)] = &[
        // Of the program: its `this` and `public` left out, its defaults written, a `,` in one of
        // them that of no parameter.
        ("size.fits(|)", &["bool fits(int width, string by = \"a, b)\", bool turned = false)"], Some("int width")),
        ("size.fits(1, \"a\", |)", &["bool fits(int width, string by = \"a, b)\", bool turned = false)"], Some("bool turned = false")),
        ("open(\"a\", |)", &["void open(string path, Options options = Options { depth = 2, strict = false }, int times = 3)"], Some("Options options = Options { depth = 2, strict = false }")),
        ("open(\"a\", Options {}, |)", &["void open(string path, Options options = Options { depth = 2, strict = false }, int times = 3)"], Some("int times = 3")),
        // A type made by its name, by an alias, with its types, and by `new`.
        ("Size(|)", &["Size(int width, int height = 1 + 2)"], Some("int width")),
        ("Size(1, |)", &["Size(int width, int height = 1 + 2)"], Some("int height = 1 + 2")),
        ("new Size(|)", &["Size(int width, int height = 1 + 2)"], Some("int width")),
        ("Dims(1, |)", &["Dims(int width, int height = 1 + 2)"], Some("int height = 1 + 2")),
        ("Stack<int>(|)", &["Stack<int>(nint room)"], Some("nint room")),
        ("Ints(|)", &["Ints(nint room)"], Some("nint room")),
        ("Stack<int>.create(|)", &["Stack<int> create(nint room)"], Some("nint room")),
        // The types known at the call.
        ("names.add(|)", &["void add(string item)"], Some("string item")),
        // A way that asks for `ICopyable` items is one of a list of such items only (choice 4541).
        ("names.addAll(|)", &["void addAll(List<string> items)", "void addAll(string[N] items)"], Some("List<string> items")),
        ("sizes.addAll(|)", &["void addAll(List<Size> items)", "void addAll(Size[N] items)"], Some("List<Size> items")),
        ("pairs.addAll(|)", &["void addAll(List<Maybe<int>> items)", "void addAll(Maybe<int>[N] items)"], Some("List<Maybe<int>> items")),
        ("boxed.addAll(|)", &["void addAll(read double[] items)", "void addAll(List<double> items)", "void addAll(double[N] items)"], Some("read double[] items")),
        ("kept.addAll(|)", &["void addAll(read Options[] items)", "void addAll(List<Options> items)", "void addAll(Options[N] items)"], Some("read Options[] items")),
        ("some.addAll(|)", &["void addAll(read int?[] items)", "void addAll(List<int?> items)", "void addAll(int?[N] items)"], Some("read int?[] items")),
        ("some.add(|)", &["void add(int? item)"], Some("int? item")),
        ("boxed.add(|)", &["void add(double item)"], Some("double item")),
        ("counts.get(|)", &["read int? get(read string key)"], Some("read string key")),
        // An array and a slice have what a list has.
        ("four.contains(|)", &["bool contains(read int item)"], Some("read int item")),
        ("names[0..1].contains(|)", &["bool contains(read string item)"], Some("read string item")),
        ("stack.push(|)", &["void push(int item)"], Some("int item")),
        ("level.same(|)", &["bool same(read Level other)"], Some("read Level other")),
        ("Level.fromValue(|)", &["Level? Level.fromValue(int value)"], Some("int value")),
        ("maybe.replace(|)", &["int? replace(int? value)"], Some("int? value")),
        ("larger<int>(1, |)", &["int larger<int>(int a, int b)"], Some("int b")),
        ("larger(1, |)", &["T larger<T>(T a, T b) where T : IComparable"], Some("T b")),
        ("Maybe<int>.Some(|)", &["Maybe.Some(int value)"], Some("int value")),
        ("List<int>.repeat(1, |)", &["List<int> List<int>.repeat(int item, nint count)"], Some("nint count")),
        ("int.parse(|)", &["Result<int, NumberError> int.parse(read string text)"], Some("read string text")),
        // A row of several names is read by the one called.
        ("5.trySubtract(|)", &["int? trySubtract(int other)"], Some("int other")),
        // One written for each type it takes.
        ("\"abc\".startsWith(|)", &["bool startsWith(read string part)", "bool startsWith(char part)"], Some("read string part")),
        ("print(|)", &["void print<T>(read T value) where T : IFormattable"], Some("read T value")),
    ];
    let mut wrong = Vec::new();
    for (call, labels, parameter) in calls {
        // Whole, and cut at the cursor as it is being written.
        for line in [call.to_string(), call[..=call.find('|').unwrap()].to_string()] {
            let text = format!("{head}    _ = {line}\n}}\n");
            let at = text.find("= ").and_then(|_| text.rfind('|')).unwrap();
            let texts = HashMap::from([(path.clone(), format!("{}{}", &text[..at], &text[at + 1..]))]);
            let found = sg::signature::at_cursor(&path, false, texts, &path, &path, at, &[]);
            let shown = found.as_ref().map(|help| {
                let first = &help.signatures[help.active_signature];
                (help.signatures.iter().map(|each| each.label.as_str()).collect::<Vec<_>>(), first.parameters.get(help.active_parameter).map(|(from, to)| &first.label[*from..*to]))
            });
            if shown != Some((labels.to_vec(), *parameter)) {
                wrong.push(format!("{line}\n  {shown:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    std::fs::remove_file(&path).unwrap();
}
