//! What holds the completion of the language server true (`src/complete.rs`, choice 2534): over
//! the programs of the repository, a name written in a program is among what is offered at its
//! place, with the name taken away as if it were being written: once with the rest of the line
//! still there, and once with the line cut where the name starts. A name that is not offered is a
//! place the completion does not know of, and none is allowed: a shape found missed is closed, and held by
//! `what_is_offered_in_the_shapes_once_missed`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use sg::index::{Index, Origin, SymbolKind, Target};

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

/// How many names of each program are looked for: spread over what it writes, so that a large
/// program costs no more than a few small ones.
const PER_PROGRAM: usize = 8;

/// What kind of place a name is written in, for what is told of a miss.
fn kind_of(index: &Index, target: &Target, after_dot: bool) -> String {
    let what = match target {
        Target::Symbol(id) => format!("{:?}", index.symbols[*id].kind),
        Target::Module(_) => "Module".to_string(),
        Target::Language(_) => "Language".to_string(),
    };
    format!("{}{what}", if after_dot { "." } else { "" })
}

/// Whether a name of this kind, standing alone, is offered: a variant is written alone in a
/// pattern, and what is the language's own is looked for after its type, not by its name. A field
/// is, in the braces of a value (choice 4403).
fn offered_alone(index: &Index, target: &Target) -> bool {
    match target {
        Target::Symbol(id) => !matches!(index.symbols[*id].kind, SymbolKind::Variant | SymbolKind::Method),
        Target::Module(_) => true,
        // `print` and the other functions of the language are offered alone (choice 2544); a
        // member, or a variant of `Result` in a pattern, after a dot or in its place.
        Target::Language(full) => !full.contains('.'),
    }
}

/// The lines `SG_COMPLETE_AT` names, if it is set: a file with a `path:line` in each of its
/// lines, as a run writes a miss, so that what a run of every name missed is asked again alone,
/// in seconds.
fn places_named() -> Option<std::collections::HashSet<(String, usize)>> {
    let listed = std::fs::read_to_string(std::env::var_os("SG_COMPLETE_AT")?).expect("the file `SG_COMPLETE_AT` names is read");
    let place = |word: &str| {
        let (path, line) = word.rsplit_once(':')?;
        Some((path.to_string(), line.parse().ok()?))
    };
    Some(listed.lines().filter_map(|line| line.split('\t').find_map(place)).collect())
}

#[test]
fn a_name_written_is_offered_where_it_is_written() {
    sg::fetch::fetch_nothing();
    let programs = programs();
    let only = places_named();
    // `SG_COMPLETE_ALL` looks for more names, as a slower look for holes that tells each miss as it is
    // found (with `--nocapture`): so many of each program, `SG_COMPLETE_ALL=30`, or every one,
    // which takes long, since one thread looks for all of a large program.
    let more = std::env::var("SG_COMPLETE_ALL").ok();
    let per_program = more.as_ref().map_or(PER_PROGRAM, |count| count.parse().ok().filter(|count| *count > 1).unwrap_or(usize::MAX));
    let next = AtomicUsize::new(0);
    let (asked, passed_over) = (AtomicUsize::new(0), AtomicUsize::new(0));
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
                let mut places: Vec<(usize, usize, usize, Target)> = Vec::new();
                for (file, known) in index.files.iter().enumerate() {
                    if !matches!(known.origin, Origin::Program | Origin::LocalPackage) {
                        continue;
                    }
                    // A name where it is declared is the program's to choose, also one the
                    // checker noted there.
                    let declared: std::collections::HashSet<(usize, usize)> = index.symbols.iter().filter(|symbol| symbol.file == file).map(|symbol| (symbol.name_span.start, symbol.name_span.end)).collect();
                    for each in known.refs.iter().filter(|each| !each.declares && !declared.contains(&(each.span.start, each.span.end))) {
                        places.push((file, each.span.start, each.span.end, each.target.clone()));
                    }
                }
                // Every name on the lines `SG_COMPLETE_AT` names.
                let step = if only.is_some() { 1 } else { places.len().div_ceil(per_program).max(1) };
                for (file, start, end, target) in places.into_iter().step_by(step) {
                    let read = &sources.files[file];
                    let text = &sources.text[read.start..read.end];
                    let name = &text[start..end];
                    if only.as_ref().is_some_and(|only| !only.contains(&(read.path.clone(), text[..start].matches('\n').count() + 1))) {
                        continue;
                    }
                    let after_dot = text[..start].trim_end_matches([' ', '\t']).ends_with('.');
                    // A field named in a text, `check.length("name", this.name, 10, 1)`: nothing is
                    // offered in a text.
                    let in_text = matches!(&target, Target::Symbol(id) if index.symbols[*id].kind == SymbolKind::Field) && text[..start].ends_with('"');
                    if in_text || !after_dot && !offered_alone(&index, &target) {
                        passed_over.fetch_add(1, Ordering::Relaxed);
                        continue;
                    }
                    // A member of the language's own is offered from the row its page has for it
                    // (choice 2480): one with no row is counted apart, as a row the pages lack.
                    let unwritten = match &target {
                        Target::Language(full) => {
                            let (owner, member) = full.rsplit_once('.').unwrap_or(("", full));
                            sg::help::member(owner, member).is_empty()
                        }
                        _ => false,
                    };
                    let path = PathBuf::from(&read.path);
                    let line_end = text[end..].find('\n').map_or(text.len(), |at| end + at);
                    // After the `.` of a number, `3.equals`, nothing is offered until a letter is
                    // written (a fraction may be): it is asked for with the first one.
                    let after_number = after_dot && text[..start].trim_end_matches([' ', '\t']).strip_suffix('.').is_some_and(|front| front.rsplit(|c: char| !(c.is_alphanumeric() || c == '_')).next().is_some_and(|last| last.starts_with(|c: char| c.is_ascii_digit())));
                    let at = start + if after_number { name.chars().next().map_or(0, char::len_utf8) } else { 0 };
                    // A type parameter written in front of its list, in the type its function gives
                    // (`T larger<T>(...)`), is offered once the list is written.
                    let list_follows = matches!(&target, Target::Symbol(id) if index.symbols[*id].kind == SymbolKind::TypeParameter && index.symbols[*id].name_span.start > start);
                    for (way, written) in [("whole line", text.to_string()), ("line cut", format!("{}{}", &text[..at], &text[line_end..]))] {
                        if list_follows && way == "line cut" {
                            passed_over.fetch_add(1, Ordering::Relaxed);
                            continue;
                        }
                        asked.fetch_add(1, Ordering::Relaxed);
                        let texts = HashMap::from([(path.clone(), written.clone())]);
                        // Read as the program was read above, with the modules beside it.
                        let found = sg::complete::offered(program, true, texts, &path, &path, at, &[]);
                        let offered = found.as_ref().is_some_and(|(_, items)| items.iter().any(|item| item.label == name));
                        if !offered && unwritten {
                            no_row.lock().unwrap().insert(match &target {
                                Target::Language(full) => full.clone(),
                                _ => unreachable!("a member of the language"),
                            });
                        } else if !offered {
                            let line = text[..start].matches('\n').count() + 1;
                            let shown: String = text[text[..start].rfind('\n').map_or(0, |at| at + 1)..line_end].trim().chars().take(90).collect();
                            let count = found.map_or("nothing".to_string(), |(_, items)| format!("{} items", items.len()));
                            let miss = format!("{}\t{way}\t{count}\t{}:{line}\t`{name}`\t{shown}", kind_of(&index, &target, after_dot), read.path);
                            if more.is_some() {
                                eprintln!("  {miss}");
                            }
                            missed.lock().unwrap().push(miss);
                        }
                    }
                }
            });
        }
    });
    let missed = missed.into_inner().unwrap();
    let no_row = no_row.into_inner().unwrap();
    eprintln!("{} places asked, {} names passed over, {} missed, {} members of the language with no row", asked.load(Ordering::Relaxed), passed_over.load(Ordering::Relaxed), missed.len(), no_row.len());
    if std::env::var_os("SG_COMPLETE_SHOW").is_some() {
        for each in &no_row {
            eprintln!("  no row: {each}");
        }
    }
    for each in missed.iter().take(if std::env::var_os("SG_COMPLETE_SHOW").is_some() { usize::MAX } else { 400 }) {
        eprintln!("  {each}");
    }
    assert!(missed.is_empty(), "{} names were not offered where they are written", missed.len());
    // A member of the language is offered from its row in the pages of the library: one with no row
    // is a gap of the pages (website/docs/library/).
    assert!(no_row.is_empty(), "members of the language with no row in the pages of the library: {no_row:?}");
}

/// A word in a file: where it starts and where it ends.
type Written = (PathBuf, usize, usize);

/// A word of the language is offered where the programs of the repository write it (choice 4406):
/// each word after each kind of thing it stands after, some times of each, and once more in a line
/// of each word a line starts with (`as` after a name is one thing in a `lock` and another in a
/// `read`), with the word taken away, once with the rest of the line still there and once with the
/// line cut. The places are
/// told from the words around them (`src/place.rs`), and one read wrong would hide the word.
#[test]
fn a_word_written_is_offered_where_it_is_written() {
    use sg::lexer::Tok;
    /// How many times a word is asked for after the same thing; `SG_COMPLETE_ALL=20` asks for more.
    const TIMES: usize = 2;
    let times_asked = std::env::var("SG_COMPLETE_ALL").ok().map_or(TIMES, |count| count.parse().ok().filter(|count| *count > 1).unwrap_or(usize::MAX));
    sg::fetch::fetch_nothing();
    let words: std::collections::HashSet<&str> = sg::help::words().filter(|(_, kind, ..)| *kind != "library type").map(|(word, ..)| word).chain(["this"]).collect();
    let mut taken: HashMap<(String, String), usize> = HashMap::new();
    // Each program with the places to ask for in its files, by the path of the file.
    let mut chosen: Vec<(PathBuf, Vec<Written>)> = Vec::new();
    for program in programs() {
        let files: Vec<PathBuf> = match program.is_dir() {
            true => {
                let mut files: Vec<PathBuf> = std::fs::read_dir(&program).unwrap().flatten().map(|entry| entry.path()).filter(|path| path.extension().is_some_and(|ext| ext == "sg")).collect();
                files.sort();
                files
            }
            false => vec![program.clone()],
        };
        let mut places = Vec::new();
        for file in files {
            let Ok(text) = std::fs::read_to_string(&file) else { continue };
            let (tokens, _) = sg::lexer::lex_all(&text, sg::diag::Span::new(0, text.len()), None);
            for (at, token) in tokens.iter().enumerate() {
                let written = &text[token.span.start..token.span.end];
                if !(token.tok.is_word() || matches!(token.tok, Tok::Ident(_) | Tok::True | Tok::False | Tok::Null)) || !words.contains(written) {
                    continue;
                }
                // `true.encode(ref to)`: no statement starts with a value but in a test of its methods.
                if matches!(token.tok, Tok::True | Tok::False) && tokens.get(at + 1).is_some_and(|next| next.tok == Tok::Dot) {
                    continue;
                }
                let before = at.checked_sub(1).map(|before| &tokens[before]);
                let after = match before {
                    Some(token) if token.tok == Tok::Dot => continue,
                    None => "the start".to_string(),
                    // The start of a line, by how far in it is.
                    Some(token) if token.tok == Tok::Newline => {
                        let line_start = text[..tokens[at].span.start].rfind('\n').map_or(0, |found| found + 1);
                        format!("a line {} in", (tokens[at].span.start - line_start).min(8))
                    }
                    Some(token) => match &token.tok {
                        Tok::Ident(name) if !words.contains(name.as_str()) => "a name".to_string(),
                        Tok::Int(_) | Tok::Float(_) | Tok::Str(_) | Tok::Char(_) | Tok::Interp(_) => "a value".to_string(),
                        _ => text[token.span.start..token.span.end].to_string(),
                    },
                };
                let line_start = text[..token.span.start].rfind('\n').map_or(0, |found| found + 1);
                let first = tokens[..at].iter().rev().take_while(|each| each.span.start >= line_start).last().map_or("", |each| &text[each.span.start..each.span.end]);
                let mut seen = |after: String| {
                    let times = taken.entry((written.to_string(), after)).or_default();
                    *times += 1;
                    *times
                };
                let first_of_line = words.contains(first) && seen(format!("{after}, in a line of {first}")) == 1;
                if seen(after) <= times_asked || first_of_line {
                    places.push((file.clone(), token.span.start, token.span.end));
                }
            }
        }
        if !places.is_empty() {
            chosen.push((program, places));
        }
    }
    let next = AtomicUsize::new(0);
    let asked = AtomicUsize::new(0);
    let missed: Mutex<Vec<String>> = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |count| count.get()) {
            scope.spawn(|| loop {
                let Some((program, places)) = chosen.get(next.fetch_add(1, Ordering::Relaxed)) else { return };
                let Ok(sources) = sg::load_over(program, true, &HashMap::new()) else { continue };
                let found = sg::examine(&sources, |prog, decls| Index::build(prog, decls, &sources, &[]));
                let Some(index) = found.seen.filter(|_| found.wrong.is_empty()) else { continue };
                for (path, start, end) in places {
                    let Some(file) = sources.files.iter().position(|each| Path::new(&each.path) == path) else { continue };
                    // `open` and `from` are names a program gives too.
                    let known = &index.files[file];
                    let is_name = known.refs.iter().any(|each| each.span.start == *start && matches!(each.target, Target::Symbol(_))) || index.symbols.iter().any(|symbol| symbol.file == file && symbol.name_span.start == *start);
                    let read = &sources.files[file];
                    let text = &sources.text[read.start..read.end];
                    let name = &text[*start..*end];
                    if is_name && name != "this" {
                        continue;
                    }
                    let line_end = text[*end..].find('\n').map_or(text.len(), |at| end + at);
                    for (way, written) in [("whole line", text.to_string()), ("line cut", format!("{}{}", &text[..*start], &text[line_end..]))] {
                        asked.fetch_add(1, Ordering::Relaxed);
                        let texts = HashMap::from([(path.clone(), written)]);
                        let found = sg::complete::offered(program, true, texts, path, path, *start, &[]);
                        if !found.as_ref().is_some_and(|(_, items)| items.iter().any(|item| item.label == name)) {
                            let line = text[..*start].matches('\n').count() + 1;
                            let shown: String = text[text[..*start].rfind('\n').map_or(0, |at| at + 1)..line_end].trim().chars().take(90).collect();
                            missed.lock().unwrap().push(format!("{way}\t{}\t`{name}`\t{shown}\t{}:{line}", found.map_or("nothing".to_string(), |(_, items)| format!("{} items", items.len())), read.path));
                        }
                    }
                }
            });
        }
    });
    let mut missed = missed.into_inner().unwrap();
    missed.sort();
    eprintln!("{} places of words asked, {} missed", asked.load(Ordering::Relaxed), missed.len());
    assert!(missed.is_empty(), "{} words were not offered where they are written:\n{}", missed.len(), missed.join("\n"));
}

/// The types of the library no value starts with, which are not offered where a value is (choice
/// 4406), are read from the lines of `std`: they are those the check of `std` says so of.
#[test]
fn the_types_no_value_starts_with_are_those_of_the_check() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("std");
    let sources = sg::source::load_std_over(&folder, &HashMap::new()).unwrap();
    let index = sg::examine(&sources, |prog, decls| Index::build(prog, decls, &sources, &[])).seen.expect("`std` is read");
    let mut wanted: Vec<&str> = Vec::new();
    let mut structs = 0;
    for name in sg::source::std_types().chain(sg::source::std_module_types()) {
        let Some(id) = index.symbols.iter().position(|symbol| symbol.kind == SymbolKind::Struct && symbol.public && symbol.container.is_none() && symbol.name == name) else { continue };
        structs += 1;
        let mut members = index.symbols.iter().filter(|symbol| symbol.container == Some(id));
        let kept = members.clone().any(|symbol| symbol.kind == SymbolKind::Field && !symbol.public);
        let made = members.any(|symbol| symbol.kind == SymbolKind::Method && symbol.is_static && symbol.public);
        if kept && !made {
            wanted.push(name);
        }
    }
    // One made by another type, `Gzip.compressor()`.
    assert!(structs > 100 && wanted.contains(&"Compressor"), "{structs} structs, {wanted:?}");
    let listed: std::collections::HashSet<&str> = sg::source::std_types().chain(sg::source::std_module_types()).collect();
    let mut found: Vec<&str> = sg::complete::given_only().iter().copied().filter(|name| listed.contains(name)).collect();
    found.sort_unstable();
    wanted.sort_unstable();
    assert_eq!(found, wanted);
}

/// A place, with what comes first there, some of what is offered after it, and some of what is not.
type Fits<'a> = (&'a str, &'a [&'a str], &'a [&'a str], &'a [&'a str]);

/// What is offered fits the place (choice 4406): in a value no statement and no interface, in a
/// type no variable, after a value only the words that go on from it, and in a pattern the
/// variants of what is matched. And what the place asks for comes first (choice 4407).
#[test]
fn what_is_offered_fits_the_place() {
    sg::fetch::fetch_nothing();
    let head = "interface IShape {\n    double area(read this)\n}\n\nstruct Point {\n    int x\n    int y\n}\n\nenum Color {\n    Red\n    Green\n}\n\nunion Shape {\n    Circle(int radius)\n    Empty\n}\n\nconst int Limit = 3\n\nint count(Color color) {\n    return 1\n}\n\nPoint start() {\n    return Point { x = 1, y = 2 }\n}\n\nvoid show(Point p, Color color) {\n    print(p.x)\n}\n\n";
    let path = std::env::temp_dir().join(format!("sg-complete-place-{}.sg", std::process::id()));
    std::fs::write(&path, format!("{head}void main() {{\n    print(1)\n}}\n")).unwrap();
    // What is offered at the `|` of a program, in the order an editor shows it.
    let offered = |text: &str| -> Vec<String> {
        let at = text.find('|').unwrap_or_else(|| panic!("the cursor is in `{text}`"));
        let texts = HashMap::from([(path.clone(), text.replacen('|', "", 1))]);
        let mut items = sg::complete::offered(&path, false, texts, &path, &path, at, &[]).map_or(Vec::new(), |(_, items)| items);
        items.sort_by(|one, other| one.sort.cmp(&other.sort));
        items.into_iter().map(|item| item.label).collect()
    };
    let locals = "var name = \"a\"\n    var origin = start()\n    var color = Color.Red\n    int size = 2\n    ";
    let main = |body: &str| format!("{head}void main() {{\n    {locals}{body}\n}}\n");
    let mut wrong = Vec::new();
    // The whole of what is offered.
    let whole: &[(&str, &[&str])] = &[
        ("if size |", &["is", "with"]),
        ("if color is |", &["Red", "Green", "var", "not"]),
        ("if color is not |", &["Red", "Green", "var"]),
        ("if color is Red or |", &["Red", "Green", "var"]),
        ("match color {\n        |\n    }", &["Red", "Green", "var"]),
        ("match color {\n        Red => print(1)\n        |", &["Red", "Green", "var"]),
        ("match Shape.Empty {\n        |", &["Circle", "Empty", "var"]),
        ("match size > 1 {\n        |", &["true", "false", "var"]),
        ("match size {\n        |", &["var", "Limit"]),
        ("match File.readText(name) {\n        Error(|", &[]),
        ("match int.parse(name) {\n        |", &["Ok", "Error", "var"]),
        ("Result<Color, string> r = Ok(color)\n    match r {\n        Ok(|", &["Red", "Green"]),
        ("if true {\n        print(1)\n    } |", &["cancelled", "else"]),
        ("for each |", &["in"]),
        ("break |", &[]),
        ("read origin |", &["as", "is", "with"]),
        ("ref origin.x |", &["as", "is", "with"]),
    ];
    for (body, wanted) in whole {
        let found = offered(&main(body));
        if found != *wanted {
            wrong.push(format!("{body}\n  wanted {wanted:?}, offered {:?}", found.iter().take(12).collect::<Vec<_>>()));
        }
    }
    let places: &[Fits] = &[
        ("int n = |", &["size", "Limit", "count"], &["name", "Point", "int", "match", "File"], &["while", "struct", "return", "print", "IShape", "IReader", "void", "var", "Self"]),
        ("show(|", &["origin", "Point", "start"], &["size", "name"], &["while", "IShape"]),
        ("show(origin, |", &["color", "Color.Red", "Color.Green", "Color"], &["size"], &["while"]),
        ("show(start(), Color.Red)\n    var ok = size > 1 && |", &[], &["size", "true"], &["return", "struct"]),
        ("if |", &["false", "true"], &["size", "count"], &["while", "return"]),
        ("|", &["size", "color", "origin", "name"], &["while", "return", "print", "var", "Point", "IShape", "count"], &["struct", "use", "public", "interface", "else", "true", "Limits"]),
        ("var l = List<|", &[], &["Point", "IShape", "string", "shared"], &["size", "count", "Limit", "while", "true"]),
        ("var c = (|", &[], &["size", "IShape", "raw"], &["while", "struct"]),
        ("int? none = null\n    var c = none ?? |", &[], &["size", "return", "panic"], &["while", "struct", "IShape"]),
    ];
    let outside: &[Fits] = &[
        ("|", &[], &["struct", "use", "const", "Point", "void", "IShape"], &["while", "return", "count", "Limit", "true", "Self"]),
        ("struct Line {\n    |\n}", &[], &["Point", "IShape", "int", "public", "Self"], &["while", "struct", "count", "Limit", "print"]),
        ("struct Line {\n    int a\n\n    void draw(|", &["this"], &["Point", "read", "Self"], &["while", "count", "Limit", "print", "true"]),
        ("void draw(|", &[], &["Point", "read", "IShape"], &["this", "Self", "while", "count", "Limit", "print", "true"]),
        ("alias Place = |", &[], &["Point", "HashMap"], &["count", "Limit", "true"]),
        ("const int Most = |", &["Limit"], &["true"], &["while", "IShape"]),
    ];
    let bodies = places.iter().map(|(body, first, with, without)| (*body, main(body), first, with, without));
    let declared = outside.iter().map(|(text, first, with, without)| (*text, format!("{head}{text}\n\nvoid main() {{\n    print(1)\n}}\n"), first, with, without));
    for (shown, text, first, with, without) in bodies.chain(declared) {
        let found = offered(&text);
        let has = |name: &&&str| found.iter().any(|each| each == *name);
        let (missing, extra): (Vec<_>, Vec<_>) = (with.iter().filter(|name| !has(name)).collect(), without.iter().filter(has).collect());
        if !found.iter().zip(*first).all(|(one, other)| one == other) || found.len() < first.len() || !missing.is_empty() || !extra.is_empty() {
            wrong.push(format!("{shown}\n  first {:?}, wanted {first:?}; missing {missing:?}, not to be there {extra:?}", found.iter().take(6).collect::<Vec<_>>()));
        }
    }
    std::fs::remove_file(&path).unwrap();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// What is offered where a declaration being written is wrong for the checker as long as the
/// name is missing: the value of a `const` and of a `const assert`, at the top and
/// in a block, and the default value of a parameter, which the checker reads before any body; and
/// a word alone on its line in a union with a body further in below, the type a method gives.
#[test]
fn what_is_offered_in_a_const_and_a_default_value() {
    sg::fetch::fetch_nothing();
    let text = "flags enum Access : uint {\n    Read\n    Write\n    Exec\n}\n\nconst int BlockSize = 64\nconst int[4] Primes = { 2, 3, 5, 7 }\nconst int Twice = BlockSize * 2\nconst assert(Primes.length() == 4)\n\nunion Shape {\n    Circle(int radius)\n    Empty\n\n    Shape square(int side) {\n        return Shape.Circle(side)\n    }\n}\n\nvoid show(int width = BlockSize, Access access = Access.Read | Access.Exec) {\n    print($\"{width} {access}\")\n}\n\nvoid main() {\n    const int Rows = 2\n    const int Cells = Rows * BlockSize\n    const assert(Cells > 0)\n    show()\n    print(Twice + Cells)\n}\n";
    let path = std::env::temp_dir().join(format!("sg-complete-const-{}.sg", std::process::id()));
    std::fs::write(&path, text).unwrap();
    // `before` is the text in front of the name; the name is cut from there to the end of the
    // line, as it is being written, and also taken away alone.
    let offered = |before: &str, name: &str, cut: bool| -> Vec<String> {
        let at = text.find(before).unwrap_or_else(|| panic!("`{before}` is in the program")) + before.len();
        assert!(text[at..].starts_with(name), "`{name}` follows `{before}`");
        let line_end = text[at..].find('\n').map_or(text.len(), |end| at + end);
        let written = match cut {
            true => format!("{}{}", &text[..at], &text[line_end..]),
            false => format!("{}{}", &text[..at], &text[at + name.len()..]),
        };
        let found = sg::complete::offered(&path, false, HashMap::from([(path.clone(), written)]), &path, &path, at, &[]);
        found.map(|(_, items)| items.into_iter().map(|item| item.label).collect()).unwrap_or_default()
    };
    for cut in [false, true] {
        // After a dot in the default of a parameter: the variants of the set of flags.
        let after_dot = offered("Access.Read | Access.", "Exec", cut);
        assert!(["Read", "Write", "Exec"].iter().all(|name| after_dot.contains(&name.to_string())), "the flags after the dot: {after_dot:?}");
        assert!(offered("void show(int width = ", "BlockSize", cut).contains(&"BlockSize".to_string()), "a const in a default");
        assert!(offered("const int Twice = ", "BlockSize", cut).contains(&"BlockSize".to_string()), "a const in a const");
        assert!(offered("const assert(Primes.", "length", cut).contains(&"length".to_string()), "a method of an array in a `const assert`");
        // A const of a block sees the consts of the block written before it, and no variable.
        let in_block = offered("const int Cells = ", "Rows", cut);
        assert!(in_block.contains(&"Rows".to_string()) && in_block.contains(&"BlockSize".to_string()), "the consts of the block: {in_block:?}");
        assert!(offered("    const assert(", "Cells", cut).contains(&"Cells".to_string()), "a const of a block in a `const assert` of the block");
        assert!(offered("\n\n    ", "Shape square", cut).contains(&"Shape".to_string()), "the type a method of a union gives");
    }
    // A variant being written, with no body below it, is a name being declared: nothing is offered.
    assert!(offered("Circle(int radius)\n    ", "Empty", true).is_empty(), "a variant being named");
    std::fs::remove_file(&path).unwrap();
}

/// The fields offered in the braces of a value (choice 4403): those not written there yet, in the
/// order the struct declares them, and nothing beside them, also while the line, or what is
/// around it, does not read yet.
#[test]
fn the_fields_of_a_value_are_offered_in_its_braces() {
    sg::fetch::fetch_nothing();
    let head = "struct Point : ICopyable {\n    int x\n    int y = 7\n}\n\nstruct Line {\n    Point from\n    Point to\n}\n\nstruct Pair<A, B> {\n    A first\n    B second\n}\n\nunion Word {\n    int whole\n    float real\n}\n\nalias Place = Point\n\nstruct skip {\n    int skip\n    int as = 2\n}\n\nstruct Door {\n    bool read\n    int size\n}\n\nvoid show(Point p, int times) {\n    print(p.x + times)\n}\n\nPoint made(read Func<int, Point> make) {\n    return make(1)\n}\n\n";
    let path = std::env::temp_dir().join(format!("sg-complete-fields-{}.sg", std::process::id()));
    std::fs::write(&path, format!("{head}void main() {{\n    print(1)\n}}\n")).unwrap();
    let offered = |text: &str, ask: Offered| -> Option<Vec<String>> {
        let at = text.find('|').unwrap_or_else(|| panic!("the cursor is in `{text}`"));
        let texts = HashMap::from([(path.clone(), text.replacen('|', "", 1))]);
        ask(&path, false, texts, &path, &path, at, &[]).map(|(_, items)| items.into_iter().map(|item| item.label).collect())
    };
    let main = |body: &str| format!("{head}void main() {{\n    {body}\n}}\n");
    let both: &[&str] = &["x", "y"];
    // The body of `main`, and what is offered in it.
    let bodies: &[(&str, &[&str])] = &[
        ("var p = Point { | }", both),
        ("var p = Point {|}", both),
        ("var p = Point { |", both),
        ("var p = Point {|", both),
        ("var p = Point { x| }", both),
        ("var p = Point { x = 1, | }", &["y"]),
        ("var p = Point { x = 1, y|", &["y"]),
        // In front of a field written already, and in place of its name.
        ("var p = Point { | y = 2 }", &["x"]),
        ("var p = Point { |, y = 2 }", &["x"]),
        ("var p = Point { x| = 1, y = 2 }", &["x"]),
        // On lines of its own, the comma of the line above still to come or not.
        ("var p = Point {\n        |\n    }", both),
        ("var p = Point {\n        x = 1,\n        |\n    }", &["y"]),
        ("var p = Point {\n        x = 1\n        |\n    }", &["y"]),
        ("var p = Point {\n        |\n    print(1)", both),
        // In what is around it.
        ("var p = new Point { | }", both),
        ("var p = new shared Point { | }", both),
        ("show(Point { |", both),
        ("show(Point { | })", both),
        ("var l = List<Point> { Point { x = 1 }, Point { | } }", both),
        ("var l = Line { from = Point { | }, to = Point { x = 1 } }", both),
        ("var l = Line { from = Point { x = 1 }, | }", &["to"]),
        ("print(made(n => Point { |", both),
        ("print($\"{Point { | }.x}\")", both),
        ("print($\"{Point { |", both),
        ("print($\"at {head} and {made(n => Point { x = n, |", &["y"]),
        // A generic struct, its types written or not; an alias; a union of C, built with one.
        ("var p = Pair<int, string> { | }", &["first", "second"]),
        ("var p = Pair<int, string> { first = 1, |", &["second"]),
        ("var p = Pair<int, string> { | first = 1 }", &["second"]),
        ("var p = Pair { | }", &["first", "second"]),
        ("var p = Place { | }", both),
        ("var w = Word { | }", &["whole", "real"]),
        ("var w = Word { whole = 1, | }", &[]),
        // The copy of a value.
        ("var p = Point { x = 1 }\n    var q = p with { | }", both),
        ("var p = Point { x = 1 }\n    if true {\n        print(p with { x = 1, |\n    }", &["y"]),
        // Where the check does not come: what is around it is wrong.
        ("if nothing {\n        var p = Point { | }\n    }", both),
        ("for each in nothing {\n        var p = Point { x = 1, |\n    }", &["y"]),
        ("var p = Point { x = , | }", &["y"]),
        ("nothing(Point { | })", both),
        ("var a = (1 +\n    var p = Point { |", both),
        // A type named with a small letter, and a variable that has its name.
        ("var s = skip { | }", &["skip", "as"]),
        ("var s = skip { |", &["skip", "as"]),
        ("int skip = 3\n    var s = skip { skip = 1, |", &["as"]),
        ("int skip = 3\n    print(skip { |", &["skip", "as"]),
        // A field named by a word of the language is written already.
        ("var d = Door { read = true, | }", &["size"]),
        ("if nothing {\n        var d = Door { read = true, | }\n    }", &["size"]),
        // The second value of a line that is not ended yet.
        ("var l = Line { from = Point { x = 1 }, to = Point { |", both),
        ("var l = Line { from = Point { x = 1 }, to = Point { x = 2, |", &["y"]),
        ("var l = Line { from = Point { }, to = Point { |", both),
        ("show(Point { x = 1 }, made(n => Point { |", both),
        // The path of fields `Memory.offsetOf` takes (choice 4542): the fields of the type, and
        // behind a dot those of the field in front of it.
        ("var at = Memory.offsetOf<Point>(|)", both),
        ("var at = Memory.offsetOf<Point>(|", both),
        ("var at = Memory.offsetOf<Point>(x|)", both),
        ("var at = Memory.offsetOf<Place>(|)", both),
        ("var at = Memory.offsetOf<Line>(|)", &["from", "to"]),
        ("var at = Memory.offsetOf<Line>(from.|)", both),
        ("var at = Memory.offsetOf<Line>(to.|", both),
        ("var at = Memory.offsetOf<Pair<int, Point>>(second.|)", both),
        ("var at = Memory.offsetOf<Word>(|)", &["whole", "real"]),
        ("print(Memory.offsetOf<Point>(x) + Memory.offsetOf<Line>(|", &["from", "to"]),
        // A field that has no fields, and a type that has none.
        ("var at = Memory.offsetOf<Point>(x.|)", &[]),
        ("var at = Memory.offsetOf<int>(|)", &[]),
        // No struct of that name: nothing may be written there.
        ("var p = Pont { | }", &[]),
    ];
    let mut wrong = Vec::new();
    for (body, fields) in bodies {
        let found = offered(&main(body), sg::complete::offered);
        if found.as_deref() != Some(&fields.iter().map(|name| name.to_string()).collect::<Vec<_>>()[..]) {
            wrong.push(format!("{body}\n  wanted {fields:?}, offered {:?}", found.map(|names| names.into_iter().take(8).collect::<Vec<_>>())));
        }
    }
    // Outside a body: a const, a static, a default, and a function whose head is wrong.
    for outside in ["const Point Origin = Point { |", "static Point origin = Point { | }", "struct Box {\n    Point at = Point { |\n}", "void put(Point at = Point { | }) {\n    print(at.x)\n}", "Pont start() {\n    return Point { | }\n}"] {
        let text = format!("{head}{outside}\n\nvoid main() {{\n    print(1)\n}}\n");
        for ask in [sg::complete::offered as Offered, sg::complete::offered_as_typed] {
            let found = offered(&text, ask);
            if found.as_deref() != Some(&["x".to_string(), "y".to_string()]) {
                wrong.push(format!("{outside}\n  offered {:?}", found.map(|names| names.into_iter().take(8).collect::<Vec<_>>())));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // In the value of a field, in the items of a collection and in a block, names as before.
    for body in ["var p = Point { x = | }", "var l = List<int> { | }", "int[2] a = { | }", "if true { | }", "var l = Line { from = Point { x = 1 }, to = | }", "var p = Point { x = HashMap<string, |"] {
        let found = offered(&main(body), sg::complete::offered).unwrap_or_default();
        assert!(found.iter().any(|name| name == "Point") && !found.iter().any(|name| name == "x"), "{body}: {found:?}");
        // And a `{` or a space that is typed there opens no list (choice 4404).
        assert_eq!(offered(&main(body), sg::complete::offered_as_typed), None, "{body}");
    }
    // In an arm of a `match` whose line is not ended yet, what the body sees.
    for body in ["var n = 1\n    match n {\n        0 => if |", "var n = 1\n    match n {\n        0 => if |\n        _ => print(2)\n    }", "var n = 1\n    match n {\n        0 => if n > 0 && |", "var n = 1\n    var m = match n {\n        0 => if |", "var n = 1\n    match n {\n        0 => while |", "var n = 1\n    match n {\n        0 => print(1)\n        _ => if |"] {
        let found = offered(&main(body), sg::complete::offered).unwrap_or_default();
        assert!(found.iter().any(|name| name == "n") && found.iter().any(|name| name == "show"), "{body}: {:?}", found.iter().take(8).collect::<Vec<_>>());
    }
    for body in ["var p = Point {|", "var p = Point { |", "var p = Point { x = 1, |"] {
        assert!(offered(&main(body), sg::complete::offered_as_typed).is_some(), "{body}");
    }
    std::fs::remove_file(&path).unwrap();
}

/// The methods an interface of the program writes with a body (choice 3847) are offered on a value
/// of a type that names it, as its own are; and after `std.` its names, also in front of a `{`.
#[test]
fn the_bodies_of_an_interface_are_offered_on_its_types() {
    sg::fetch::fetch_nothing();
    let text = "interface ICounted {\n    int count(read this)\n\n    int twice(read this) {\n        return this.count() * 2\n    }\n}\n\nstruct Tally : ICounted {\n    int total\n\n    int count(read this) {\n        return this.total\n    }\n}\n\nenum Level : ICounted {\n    Low\n\n    int count(read this) {\n        return 1\n    }\n}\n\nvoid main() {\n    var tally = Tally { total = 1 }\n    var level = Level.Low\n    print(tally.count() + level.count())\n    LINE\n}\n";
    let path = std::env::temp_dir().join(format!("sg-complete-bodies-{}.sg", std::process::id()));
    std::fs::write(&path, text.replace("    LINE\n", "")).unwrap();
    let offered = |line: &str| -> Vec<String> {
        let written = text.replace("LINE", line);
        let at = written.find('|').expect("the cursor");
        let found = sg::complete::offered(&path, false, HashMap::from([(path.clone(), written.replacen('|', "", 1))]), &path, &path, at, &[]);
        found.map(|(_, items)| items.into_iter().map(|item| item.label).collect()).unwrap_or_default()
    };
    assert_eq!(offered("tally.|"), ["total", "count", "twice", "replace"]);
    assert_eq!(offered("tally.|()"), ["total", "count", "twice", "replace"]);
    assert!(offered("level.|").starts_with(&["count".to_string(), "twice".to_string()]));
    for line in ["var options = std.|", "var options = std.| { indent = 2 }", "var options = std.J|"] {
        assert!(offered(line).iter().any(|name| name == "JsonOptions"), "{line}");
    }
    std::fs::remove_file(&path).unwrap();
}

/// `complete::offered`, or what a `{` or a space that is typed asks.
type Offered = fn(&Path, bool, HashMap<PathBuf, String>, &Path, &Path, usize, &[PathBuf]) -> Option<(usize, Vec<sg::complete::Item>)>;

/// What is offered after `test` (choice 2807): the declarations of the file an example may be
/// of, and after a type and a dot its methods; after `test "`, nothing, as in a text.
#[test]
fn what_is_offered_for_an_example() {
    sg::fetch::fetch_nothing();
    let text = "struct Point {\n    int x\n\n    int sum(read this) {\n        return this.x\n    }\n}\n\nenum Color {\n    Red\n}\n\nconst int Limit = 3\n\n// Half of the value.\nint half(int value) {\n    return value / 2\n}\n\ntest half {\n    assert(half(Limit) == 1)\n}\n\ntest Point.sum {\n    assert(Point { x = 2 }.sum() == 2)\n}\n\ntest \"named\" {\n    assert(true)\n}\n\nvoid main() {\n    print(half(4))\n}\n";
    let path = std::env::temp_dir().join(format!("sg-complete-example-{}.sg", std::process::id()));
    std::fs::write(&path, text).unwrap();
    let offered = |before: &str, name: &str| -> Vec<(String, String)> {
        let at = text.find(before).unwrap_or_else(|| panic!("`{before}` is in the program")) + before.len();
        let written = format!("{}{}", &text[..at], &text[at + name.len()..]);
        let found = sg::complete::offered(&path, true, HashMap::from([(path.clone(), written)]), &path, &path, at, &[]);
        let mut items: Vec<(String, String)> = found.map(|(_, items)| items.into_iter().map(|item| (item.label, item.doc)).collect()).unwrap_or_default();
        items.sort();
        items
    };
    let labels = |items: Vec<(String, String)>| items.into_iter().map(|(label, _)| label).collect::<Vec<_>>();
    assert_eq!(labels(offered("test ", "half")), ["Color", "Limit", "Point", "half", "main"]);
    // What is offered elsewhere shows the example under the comment.
    let called = offered("    print(", "half");
    let half = called.iter().find(|(label, _)| label == "half").unwrap();
    assert_eq!(half.1, "Half of the value\\.\n\nExample:\n\n```sg\nassert(half(Limit) == 1)\n```");
    assert_eq!(labels(offered("test Point.", "sum")), ["sum"]);
    assert!(offered("test \"", "named").is_empty());
    std::fs::remove_file(&path).unwrap();
}

/// Asks for each name of `places`, written after the text beside it in `text`, with the name
/// taken away alone and with the line cut there: each is offered.
fn offered_in(file: &str, text: &str, places: &[(&str, &str)]) {
    let path = std::env::temp_dir().join(format!("sg-complete-{file}-{}.sg", std::process::id()));
    std::fs::write(&path, text).unwrap();
    let offered = |before: &str, name: &str, cut: bool| -> bool {
        let at = text.find(before).unwrap_or_else(|| panic!("`{before}` is in the program")) + before.len();
        assert!(text[at..].starts_with(name), "`{name}` follows `{before}`");
        let line_end = text[at..].find('\n').map_or(text.len(), |end| at + end);
        let written = match cut {
            true => format!("{}{}", &text[..at], &text[line_end..]),
            false => format!("{}{}", &text[..at], &text[at + name.len()..]),
        };
        let found = sg::complete::offered(&path, false, HashMap::from([(path.clone(), written)]), &path, &path, at, &[]);
        found.is_some_and(|(_, items)| items.iter().any(|item| item.label == name))
    };
    for cut in [false, true] {
        for (before, name) in places {
            assert!(offered(before, name, cut), "`{name}` after `{before}`, {}", if cut { "the line cut" } else { "the whole line" });
        }
    }
    std::fs::remove_file(&path).unwrap();
}

/// The constants of a type are offered behind its name (choice 4051): of a number type those the
/// checker takes from that type, so no `NaN` of an `int`, though the pages have one row for all of
/// them; of a name the program gives a number type; of `decimal`, and of `CancellationToken`.
#[test]
fn the_constants_of_a_type_are_offered() {
    sg::fetch::fetch_nothing();
    let all = ["MinValue", "MaxValue", "NaN", "Infinity", "Pi", "E", "None"];
    let ends = &all[..2];
    let types = [("int", ends), ("byte", ends), ("nuint", ends), ("double", &all[..6]), ("float", &all[..6]), ("decimal", ends), ("Count", ends), ("Ratio", &all[..6]), ("CancellationToken", &all[6..]), ("string", &[]), ("File", &[]), ("Label", &[])];
    let path = std::env::temp_dir().join(format!("sg-complete-constants-{}.sg", std::process::id()));
    for (ty, constants) in types {
        // In a value, at the start of a line and in a `match`, where the check cannot read the line.
        for (before, after) in [("    var a = ", ""), ("    ", ""), ("    match ", " {\n        _ => print(1)\n    }"), ("    print(1 + ", ")")] {
            let head = format!("alias Count = int\nalias Ratio = double\n\nstruct Label {{\n    int size\n}}\n\nvoid main() {{\n{before}{ty}.");
            let text = format!("{head}{after}\n}}\n");
            std::fs::write(&path, &text).unwrap();
            let found = sg::complete::offered(&path, false, HashMap::from([(path.clone(), text)]), &path, &path, head.len(), &[]);
            let items = found.map_or(Vec::new(), |(_, items)| items);
            let mut offered: Vec<&str> = items.iter().map(|item| item.label.as_str()).filter(|label| all.contains(label)).collect();
            offered.sort_by_key(|label| all.iter().position(|name| name == label));
            assert_eq!(offered, constants, "after `{before}{ty}.`");
            assert!(items.iter().filter(|item| all.contains(&item.label.as_str())).all(|item| item.detail.contains(&item.label) && !item.doc.is_empty()), "each constant of `{ty}` with its row");
        }
    }
    std::fs::remove_file(&path).unwrap();
}

/// What is offered after the box of a value of a type parameter (choice 3230): `equals`,
/// `compare`, `clone` and `encode` where the `where` of `T` asks for the interface that has
/// them, as after a `T` itself, and none of them where it does not, since the checker refuses
/// them there; the methods of an interface of the program the parameter is asked for either way.
#[test]
fn what_a_box_of_a_type_parameter_offers() {
    sg::fetch::fetch_nothing();
    let text = "interface IShape {\n    double area(read this)\n}\n\nbool alike<T>(read T* a, read T* b) where T : IEquatable, IComparable, IClonable, IShape {\n    return a.equals(b)\n}\n\ndouble plain<T>(read T* shape, read T** deep) where T : IShape {\n    return shape.area() + deep.area()\n}\n\nvoid save<T, E>(read T* value, ref E to) where T : IEncodable where E : IEncoder {\n    value.encode(ref to)\n}\n\nvoid main() {\n}\n";
    let path = std::env::temp_dir().join(format!("sg-complete-box-{}.sg", std::process::id()));
    std::fs::write(&path, text).unwrap();
    let labels = |before: &str, name: &str| -> Vec<String> {
        let at = text.find(before).unwrap_or_else(|| panic!("`{before}` is in the program")) + before.len();
        assert!(text[at..].starts_with(name), "`{name}` follows `{before}`");
        let written = format!("{}{}", &text[..at], &text[at + name.len()..]);
        let found = sg::complete::offered(&path, false, HashMap::from([(path.clone(), written)]), &path, &path, at, &[]);
        found.map_or(Vec::new(), |(_, items)| items.into_iter().map(|item| item.label).collect())
    };
    let asked = labels("return a.", "equals");
    for name in ["equals", "compare", "clone", "area", "replace"] {
        assert!(asked.iter().any(|label| label == name), "`{name}` after a `T*` asked for it: {asked:?}");
    }
    assert!(!asked.iter().any(|label| label == "encode"), "`encode` after a `T*` not asked to be `IEncodable`: {asked:?}");
    assert!(labels("    value.", "encode").iter().any(|label| label == "encode"), "`encode` after a `T*` asked to be `IEncodable`");
    assert!(labels("value.encode(ref ", "to").iter().any(|label| label == "to"), "the encoder in `encode` through a `T*`");
    for (before, name) in [("return shape.", "area"), ("+ deep.", "area")] {
        let unasked = labels(before, name);
        assert!(unasked.iter().any(|label| label == "area"), "`area` after `{before}`: {unasked:?}");
        for name in ["equals", "compare", "clone", "encode"] {
            assert!(!unasked.iter().any(|label| label == name), "`{name}` after `{before}`, which is not asked for it: {unasked:?}");
        }
    }
    std::fs::remove_file(&path).unwrap();
}

/// What is offered in the shapes the completion once missed (choice 2793): the count of an array
/// named by a const of a block, a type in the one field of a struct that names a source, the
/// parameter after `from`, a name in a pattern of an `or` after the first, a `when` and an arm of a
/// `select` cut before their `=>`, an item of a value over several lines cut before its comma, a
/// dot after a `{...}` of an interpolated text in the head of an `if`, the `clone` of a box, a
/// function of an alias of a number, the `compare` the language makes for an enum, a raw text with
/// values, a loop with a label, a range in brackets, a `match` inside a call, a value that goes
/// on below after an operator, the token and the place of a `lock`, a type inside `<>` in a
/// variant, the type a method of a union gives, the head of an `if` over two lines, an item of a
/// `HashMap`, the `fromBytes` of a struct of structs of numbers, and the `toString` of a `bool` and the
/// `position` of a `TextError`, which had no row in the pages of the library.
///
/// And those a look at every name found since: a value in the default of a parameter of an
/// interface's method and of the method that answers it, cut so that the two no longer agree, also
/// a default no const holds, `Settings {}`; a type parameter after `where` in the head of a struct
/// that names an interface, and one of a method of an enum; a parameter after `from` in the head of
/// a generic function; a method of an interface through a box of a type parameter; the parameter of
/// a lambda in a call that lacks its last arguments; a type of a module inside `std` after `std.`;
/// and a line of a value or of a head written over several: the first line cut, with the lines
/// below it going on from what it no longer writes, and a line below, which closes what the lines
/// above it opened.
#[test]
fn what_is_offered_in_the_shapes_once_missed() {
    sg::fetch::fetch_nothing();
    let text = "alias Count = int\n\nstruct Label {\n    string text\n}\n\nstruct Point : ICopyable {\n    int x\n}\n\nstruct Cursor<from source> {\n    read Label label\n}\n\nread Label labelOf(read Cursor c) from c.source {\n    return c.label\n}\n\nenum Level : sbyte, ICopyable, IComparable {\n    High = 1\n    Low = -1\n}\n\nunion Shape {\n    Rect(int width, int height)\n    Square(int side, int same)\n    Many(List<Shape> parts)\n\n    Shape unit() {\n        return Shape.Rect(1, 1)\n    }\n}\n\nstruct Queue {\n    List<int> items\n    bool done\n}\n\nstruct Bits {\n    byte low\n    ushort high\n}\n\nstruct Header {\n    Bits bits\n    uint size\n}\n\nint? take(shared locked Queue queue, CancellationToken token) {\n    int? item = null\n    lock (token) queue as q when q.items.length() > 0 || q.done {\n        if q.items.length() > 0 {\n            item = q.items.removeLast()\n        }\n    } cancelled {\n        print(\"gave up\")\n    }\n    return item\n}\n\nstruct Pair {\n    string left\n    string right\n}\n\nint area(Shape s) {\n    return match s {\n        Rect(w, h) or Square(w, h) when w > 0 => w * h\n        Many(parts) => (int)parts.length()\n        _ => 0\n    }\n}\n\nvoid main() {\n    const int Cells = 3\n    int[Cells] grid = int[Cells](1)\n    var label = Label { text = \"a\".clone() }\n    var cursor = Cursor { label = label }\n    var p = Pair {\n        left = label.text.clone(),\n        right = \"R\".clone(),\n    }\n    var path = \"a/b\".clone()\n    if path.startsWith($\"{p.left}/\".toString()) || path.endsWith(\"b\") {\n        print(path)\n    }\n    var boxed = new Point { x = 1 }\n    var copy = boxed.clone()\n    print(copy.x + (Count.parse(\"2\") ?? 0) + Level.High.compare(Level.Low))\n    print($\"\"\"{path} done\"\"\")\n    rows: for cell in grid {\n        for again in grid {\n            if again > cell {\n                continue rows\n            }\n        }\n        print(cell)\n    }\n    for i in (0..grid.length()).reversed() {\n        print(i)\n    }\n    print(match labelOf(cursor).text.length() {\n        0 => \"empty\"\n        _ => \"full\"\n    })\n    var mixed = area(Shape.Rect(grid[0], 1)) ^\n        grid[1]\n    print(mixed)\n    if grid[0] == 1 && grid[1] == 1 &&\n        grid[2] == 1 {\n        print(\"ones\")\n    }\n    var names = HashMap<int, string> { {grid[0], \"one\"} }\n    print(names.length())\n    var packed = byte[8](0)\n    var header = Header.fromBytes(packed)\n    print(header.size)\n    print((grid[0] == 1).toString())\n    match string.fromUtf8(packed[..1]) {\n        Ok(text) => print(text.length())\n        Error(cause) => print(cause.position)\n    }\n    var numbers = Channel<int>(1)\n    var tx = numbers.sender()\n    _ = tx.send(grid[0])\n    select {\n        numbers.receive() as n => print(n)\n        ended => print(\"ended\")\n    }\n    print(area(Shape.Rect(2, 3)) + cursor.label.text.length())\n}\n";
    let places = [
        ("    int[", "Cells"),
        ("= int[", "Cells"),
        ("    read ", "Label"),
        (") from ", "c"),
        ("or Square(", "w"),
        ("Square(w, h) when ", "w"),
        ("        left = ", "label"),
        ("|| path.", "endsWith"),
        ("boxed.", "clone"),
        ("(Count.", "parse"),
        ("Level.High.", "compare"),
        ("print($\"\"\"{", "path"),
        ("rows: for cell in ", "grid"),
        ("(0..", "grid"),
        ("print(match labelOf(", "cursor"),
        ("area(Shape.Rect(", "grid"),
        ("    select {\n        ", "numbers"),
        ("        numbers.", "receive"),
        ("    lock (", "token"),
        ("(token) ", "queue"),
        ("    Many(List<", "Shape"),
        ("parts)\n\n    ", "Shape"),
        ("    if grid[0] == 1 && ", "grid"),
        ("== 1 &&\n        ", "grid"),
        ("HashMap<int, string> { {", "grid"),
        ("Header.", "fromBytes"),
        ("== 1).", "toString"),
        ("print(cause.", "position"),
    ];
    offered_in("shapes", text, &places);
    let text = "long total(read List<string> lines) {\n    long sum = 0\n    for line in lines {\n        match decimal.parse(line) {\n            Ok(price) => sum += price.scale()\n            Error(_) => sum -= 1\n        }\n        match long.parse(line) {\n            Ok(count) => sum += count\n            Error(_) => sum -= 1\n        }\n    }\n    var most = decimal.MaxValue\n    return sum + most.scale()\n}\n\nvoid main() {\n    print(total(List<string> { \"1.50\" }))\n}\n";
    let places = [("match long.", "parse"), ("match decimal.", "parse")];
    offered_in("numbers", text, &places);
    let text = "interface IShape {\n    double area(read this)\n}\n\nenum Level : ICopyable, IEquatable {\n    High\n    Low\n\n    T choose<T>(this, T one, T two) {\n        match this {\n            High => { return one }\n            Low => { return two }\n        }\n    }\n}\n\nconst int Limit = 3\n\nstruct Settings {\n    int width = 4\n}\n\ninterface ISource {\n    int most(read this, Level level = Level.High, int limit = Limit * 2, Settings settings = Settings {})\n}\n\nstruct Up : ISource {\n    int at\n\n    int most(read this, Level level = Level.High, int limit = Limit * 2, Settings settings = Settings {}) {\n        return level == Level.High ? limit + settings.width : this.at\n    }\n}\n\nstruct Kept<T> : IFormattable where T : IFormattable {\n    T value\n}\n\nstruct Square : IShape {\n    double side\n\n    double area(read this) {\n        return this.side * this.side\n    }\n}\n\nunion Wrong {\n    Statement(string text)\n    Other\n}\n\nread T pick<T>(read List<T> items) from items {\n    return items[0]\n}\n\ndouble first<T>(read List<T*> shapes) where T : IShape {\n    return shapes[0].area()\n}\n\nint best(read List<int> xs, read Func<read int, bool> keep, read Func<read int, int> score) {\n    var most = 0\n    for x in xs {\n        if keep(x) && score(x) > most {\n            most = score(x)\n        }\n    }\n    return most\n}\n\nint sum(read int[] values) {\n    var total = 0\n    for value in values {\n        total += value\n    }\n    return total\n}\n\nResult<int, Wrong> counted(read string name, read List<int> values) {\n    if values.length() == 0 {\n        return Error(Wrong.Statement(\n            $\"table {name} has {values.length()} values\".toString()))\n    }\n    return Ok((int)values.length())\n}\n\nint digits(read string text) {\n    var bytes = text.asBytes()\n    var at = 0\n    while at < bytes.length() && (bytes[at] >= '0' && bytes[at] <= '9'\n            || bytes[at] == '.' && at > 0) {\n        at += 1\n    }\n    return at\n}\n\nvoid main() {\n    var xs = List<int> { 1, 2, 3 }\n    print(best(xs, x => x != 2, x => x * 3))\n    print(std.Hex.encode(\"Hi\".asBytes()))\n    print(pick(xs))\n    print(Level.High.choose(1, 2))\n    var up = Up { at = 1 }\n    print(up.most())\n    var kept = Kept<int> { value = 4 }\n    print(kept)\n    var shapes = List<Square*>()\n    shapes.add(new Square { side = 2.0 })\n    print(first(shapes))\n    match counted(\"t\", xs) {\n        Ok(count) => print(count)\n        Error(_) => print(\"none\")\n    }\n    print(digits(\"12.5\"))\n    print(sum(int[3] {\n        xs[0], best(xs, x => x > 0, x => x), 3 }))\n}\n";
    let places = [
        ("int most(read this, Level level = Level.", "High"),
        ("Level level = Level.High, int limit = ", "Limit"),
        ("int at\n\n    int most(read this, Level level = Level.", "High"),
        ("int limit = Limit * 2, Settings settings = ", "Settings"),
        ("int at\n\n    int most(read this, Level level = Level.High, int limit = Limit * 2, Settings settings = ", "Settings"),
        ("struct Kept<T> : IFormattable where ", "T"),
        ("T choose<T>(this, ", "T"),
        ("(read List<T> items) from ", "items"),
        ("    return shapes[0].", "area"),
        ("print(best(xs, x => ", "x"),
        ("print(std.", "Hex"),
        ("return Error(Wrong.", "Statement"),
        ("            $\"table {", "name"),
        ("} values\".", "toString"),
        ("    while at < ", "bytes"),
        ("            || ", "bytes"),
        ("        xs[0], ", "best"),
        ("print(digits(\"12.5\"))\n    print(", "sum"),
    ];
    offered_in("shapes-since", text, &places);
}

/// What is offered in a program that is one file of a folder costs the same whatever else the
/// folder holds (choice 2645): the check behind a request has a hole where the name is written,
/// and for the mistake of that hole it read every other file of the folder, to say which of them
/// declares the name, a hint no request shows. With 2,000 files beside, the request takes no more
/// than a few times what it takes alone and ten listings of the folder (0.4 ms alone and 74 ms
/// among them, before). The listing is measured on the machine of the run, as the request is: a
/// runner of CI took 3.6 times as long as a Mac alone, and near 6 times as long among the files.
#[test]
fn what_is_offered_costs_the_same_among_many_files() {
    sg::fetch::fetch_nothing();
    let text = "int twice(int value) {\n    return value * 2\n}\n\nvoid main() {\n    print(twice(21))\n}\n";
    let at = text.rfind("twice").unwrap();
    let asked = |name: &str, beside: usize| {
        let dir = std::env::temp_dir().join(format!("sg-complete-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("main.sg");
        std::fs::write(&path, text).unwrap();
        for each in 0..beside {
            std::fs::write(dir.join(format!("other{each}.sg")), format!("int other{each}() {{\n    return {each}\n}}\n")).unwrap();
        }
        // The shortest of a few, so that a busy machine is not what is measured.
        let (mut shortest, mut listed) = (std::time::Duration::MAX, std::time::Duration::MAX);
        for _ in 0..7 {
            let started = std::time::Instant::now();
            let found = sg::complete::offered(&path, false, HashMap::from([(path.clone(), text.to_string())]), &path, &path, at, &[]);
            shortest = shortest.min(started.elapsed());
            assert!(found.is_some_and(|(_, items)| items.iter().any(|item| item.label == "twice")), "`twice` is offered in {name}");
            let started = std::time::Instant::now();
            let names = std::fs::read_dir(&dir).unwrap().flatten().filter(|entry| entry.path().extension().is_some_and(|ext| ext == "sg")).count();
            listed = listed.min(started.elapsed());
            assert_eq!(names, beside + 1);
        }
        std::fs::remove_dir_all(&dir).unwrap();
        (shortest, listed)
    };
    let ((alone, _), (among, listing)) = (asked("alone", 0), asked("among", 2000));
    // The folder is still listed once, for a folder named as a type: the room beside is for ten
    // listings, far under what reading the files took.
    eprintln!("alone {alone:?}, among 2,000 files {among:?}, a listing of them {listing:?}");
    assert!(among < alone * 5 + listing * 10, "alone {alone:?}, among 2,000 files {among:?}, a listing of them {listing:?}");
}
