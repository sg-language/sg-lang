//! What the fuzz targets run on each input, a function for each: a target of `fuzz_targets/` gives
//! it what libFuzzer makes. `interpreter/tests/fuzz.rs` runs them on a few inputs with the other
//! tests, so that a change of what they call is seen before a night is (choice 4655).

use std::fs::File;
use std::io::{Cursor, Seek as _, Write as _};
use std::path::Path;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Mutex, OnceLock};

/// The path a fuzzed program is said to have: a folder that is not there, so that what it
/// takes in from beside it (`embed`, `extern "./x.c"`) is never found, and each input gives the
/// same on every run.
pub const PATH: &str = "/sg-fuzz-nowhere/fuzz.sg";

/// Runs `target` on `input`, which is first written to a file of this process in the folder that
/// `SG_FUZZ_TRIED` names, if it names one. libFuzzer keeps an input that ends the process, but not
/// one that runs its stack out in a build without the sanitizer of addresses, where the kernel ends
/// the process at once: `run.sh` runs what each process tried last again, and keeps what ends it.
pub fn tried(input: &[u8], target: fn(&[u8])) {
    static KEPT_IN: OnceLock<Option<File>> = OnceLock::new();
    let file = KEPT_IN.get_or_init(|| {
        let folder = std::env::var_os("SG_FUZZ_TRIED")?;
        let path = Path::new(&folder).join(std::process::id().to_string());
        Some(File::create(path).expect("the file of what is tried cannot be written"))
    });
    if let Some(mut file) = file.as_ref() {
        let written = file.set_len(0).and_then(|()| file.rewind()).and_then(|()| file.write_all(input));
        written.expect("what is tried cannot be written");
    }
    target(input);
}

/// The lexer and the parser, and the message of an error.
pub fn parse(data: &[u8]) {
    on_large_stack(data, |data| {
        // `sg` does not read a file that is not UTF-8.
        let Ok(text) = std::str::from_utf8(data) else { return };
        if let Err(diag) = sg::parser::parse(text) {
            let _ = diag.render(text, "fuzz.sg");
        }
    });
}

/// All `sg build` does before the C compiler runs, and the message of an error.
pub fn check(data: &[u8]) {
    let Ok(text) = std::str::from_utf8(data) else { return };
    // A debug build (overflow panics) for an even length, a release build (it wraps) for an odd.
    let checked = data.len().is_multiple_of(2);
    let sources = sg::Sources::single(text, PATH);
    if let Err(found) = sg::emit_c_sources(&sources, checked) {
        let _ = found.render_in(&sources);
    }
}

/// What the language server does with a file being written, and the message of each mistake.
pub fn examine(data: &[u8]) {
    let Ok(text) = std::str::from_utf8(data) else { return };
    let sources = sg::Sources::single(text, PATH);
    let examined = sg::examine_reached(&sources, |prog, decls| sg::index::Index::build(prog, decls, &sources, &[]).symbols.len());
    for diag in &examined.wrong {
        let _ = diag.render_in(&sources);
    }
}

/// `programs/regex.sg` in the interpreter.
pub fn regex(data: &[u8]) {
    if std::str::from_utf8(data).is_ok() {
        static KEPT: OnceLock<Kept> = OnceLock::new();
        KEPT.get_or_init(|| interpreted(include_str!("../programs/regex.sg"))).run(data);
    }
}

/// `programs/inflate.sg` in the interpreter.
pub fn inflate(data: &[u8]) {
    static KEPT: OnceLock<Kept> = OnceLock::new();
    KEPT.get_or_init(|| interpreted(include_str!("../programs/inflate.sg"))).run(data);
}

/// `programs/zip.sg` in the interpreter.
pub fn zip(data: &[u8]) {
    static KEPT: OnceLock<Kept> = OnceLock::new();
    KEPT.get_or_init(|| interpreted(include_str!("../programs/zip.sg"))).run(data);
}

/// The language server on what an editor could send: as it is after an even first byte, a message
/// a line, each given its `Content-Length`, after an odd one.
pub fn lsp(data: &[u8]) {
    let Some((&first, rest)) = data.split_first() else { return };
    let input = match first % 2 {
        0 => rest.to_vec(),
        _ => {
            let mut framed = Vec::with_capacity(rest.len() + 32);
            for message in rest.split(|&b| b == b'\n') {
                let _ = write!(framed, "Content-Length: {}\r\n\r\n", message.len());
                framed.extend_from_slice(message);
            }
            framed
        }
    };
    let code = sg::lsp::serve(Cursor::new(input), std::io::sink(), || {});
    assert!(code == 0 || code == 1, "the server ended with {code}");
}

/// `sg.project` and `sg.lock`: a lock read is written again as `sg lock` writes it, and reads back.
pub fn project(data: &[u8]) {
    let Ok(text) = std::str::from_utf8(data) else { return };
    let _ = sg::project::parse(text, Path::new("/sg-fuzz-nowhere/sg.project"));
    let path = Path::new("/sg-fuzz-nowhere/sg.lock");
    if let Ok(mut lock) = sg::fetch::parse_lock(text, path) {
        let written = sg::fetch::lock_text(&lock);
        let mut back = sg::fetch::parse_lock(&written, path).unwrap_or_else(|why| panic!("the lock written does not read back: {why}\n{written}"));
        let order = |entry: &sg::fetch::Locked| (entry.address.clone(), entry.version.major);
        lock.sort_by_key(order);
        back.sort_by_key(order);
        assert_eq!(lock, back, "the lock written reads back as other lines:\n{written}");
    }
}

/// `sg fmt`: what is before the first NUL is an `sg.format`, the rest the file, laid out twice.
pub fn fmt(data: &[u8]) {
    let Ok(text) = std::str::from_utf8(data) else { return };
    let (settings, src) = match text.split_once('\0') {
        Some((format, src)) => (sg::fmt::parse_settings(format).0, src),
        None => (sg::fmt::Settings::default(), text),
    };
    match sg::fmt::format(src, &settings, &[]) {
        Ok(out) => match sg::fmt::format(&out, &settings, &[]) {
            Ok(again) => assert!(again == out, "laid out again, it changes ({settings:?}):\n--- once\n{out}\n--- twice\n{again}"),
            Err(diag) => panic!("laid out again: {} ({settings:?})", diag.msg),
        },
        Err(diag) => assert!(!diag.msg.contains("mistake in sg fmt"), "{} ({settings:?})", diag.msg),
    }
    let _ = sg::fmt::misnamed(src);
}

/// A thread that is kept from one input to the next, as long as the process lives: what gives it
/// an input, and what tells that it is done with it.
struct Kept(Mutex<(Sender<Vec<u8>>, Receiver<()>)>);

impl Kept {
    /// Starts the thread, on a stack as large as the one `sg` runs the front end on
    /// (`sg::STACK_BYTES` is not public; this is its size), for `work`, which takes inputs until
    /// there are no more.
    fn start(work: impl FnOnce(Receiver<Vec<u8>>, Sender<()>) + Send + 'static) -> Kept {
        let (give, given) = channel();
        let (done, told) = channel();
        std::thread::Builder::new().stack_size(1 << 30).spawn(move || work(given, done)).expect("could not start a thread");
        Kept(Mutex::new((give, told)))
    }

    /// Has the thread work on `input`, and waits for it. A panic there ends the process, as one
    /// here does, and is the finding.
    fn run(&self, input: &[u8]) {
        let line = self.0.lock().expect("the line of the thread");
        line.0.send(input.to_vec()).expect("the thread is there");
        line.1.recv().expect("the thread is done with the input");
    }
}

/// Runs `work` on `input`, on a stack as large as the one `sg` runs the front end on. The thread is
/// kept: one started for each input takes longer than most inputs do.
fn on_large_stack(input: &[u8], work: fn(&[u8])) {
    static KEPT: OnceLock<Kept> = OnceLock::new();
    KEPT.get_or_init(|| {
        Kept::start(move |given, done| {
            for input in given {
                work(&input);
                let _ = done.send(());
            }
        })
    })
    .run(input);
}

/// A thread that runs `program` in the interpreter, each input its standard input. The program is
/// checked once, with the modules of `std` it names, which takes longer than a run does.
fn interpreted(program: &'static str) -> Kept {
    Kept::start(move |given, done| {
        let sources = sg::Sources::single(program, "main.sg");
        let examined = sg::examine(&sources, |prog, _| {
            for input in given {
                run_once(prog, &sources, input);
                let _ = done.send(());
            }
        });
        if let Some(wrong) = examined.wrong.first() {
            panic!("{}", wrong.render_in(&sources));
        }
    })
}

fn run_once(prog: &sg::ast::Program, sources: &sg::Sources, input: Vec<u8>) {
    // What a panic says goes to the log of the run.
    let (mut out, mut err) = (std::io::sink(), std::io::stderr());
    let world = sg::World {
        args: Vec::new(),
        input: Box::new(Cursor::new(input)),
        input_is_terminal: false,
        input_waits: false,
        err_colour: false,
        output_is_terminal: false,
        err_is_terminal: false,
        own_streams: false,
        err: &mut err,
    };
    match sg::interp::run_program(prog, sources, &mut out, world) {
        Ok(()) => {}
        Err(sg::Stop::Diag(diag)) => panic!("{}", diag.render_in(sources)),
        Err(sg::Stop::Errors(found)) => panic!("{}", found.render_in(sources)),
        Err(_) => panic!("the program stopped"),
    }
}
