//! The `sg` command from outside (choice 1322): each command and flag on a path that works, what
//! it writes and where, and its exit code; and the ways it fails, each with its code. What the
//! programs themselves do is tested in `golden.rs`; here only the command around them, and the codes and the
//! streams of a program that reads its command line with `parseOrExit` (choice 1429).
//!
//! The exit codes: 0 when all went well; what `exit` gives; 1 for an error the checker or the C
//! compiler finds, a panic, or a failed test; 2 for a command line that is not one of the usages, a
//! folder of `-L` that is not there, a program that cannot be read, an output into a folder that
//! is not there, and an output that is a folder. An output closed before the end (`sg x.sg | head`,
//! `sg emit-c x.sg | head`) ends the program or the tool by `SIGPIPE` on Linux and macOS, with 0 on
//! Windows; an output that cannot be written (a full disk) ends a program with a message and 1. A
//! standard error closed before the end ends the tool's message the same way (1604), and a
//! program's as compiled code ends it: a panic with 1, `main`'s error by `SIGPIPE`.

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

mod common;

/// A folder of its own for each test, made new: the tests run at once.
fn work(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join("cli").join(name);
    removed(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A folder taken away with what is in it, the folders of packages the cache keeps read only too
/// (choice 1591) made writable first.
fn removed(dir: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut folders = vec![dir.to_path_buf()];
        while let Some(folder) = folders.pop() {
            let Ok(meta) = std::fs::symlink_metadata(&folder) else { continue };
            if !meta.is_dir() {
                continue;
            }
            let _ = std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o755));
            if let Ok(read) = std::fs::read_dir(&folder) {
                folders.extend(read.flatten().map(|entry| entry.path()));
            }
        }
    }
    let _ = std::fs::remove_dir_all(dir);
}

fn write(dir: &Path, name: &str, text: &str) -> PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, text).unwrap();
    path
}

/// `sg` with these words, in `dir`.
fn sg(dir: &Path, words: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_sg")).args(words).current_dir(dir).stdin(Stdio::null()).finished()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// The exit code, and what was written to the output and to standard error.
fn ran(out: &Output) -> (i32, String, String) {
    (out.status.code().unwrap_or(-1), text(&out.stdout), text(&out.stderr))
}

/// The longest a program of these tests may take: far more than any does, so one that is still
/// going waits for something that never comes, and the test fails saying which, rather than
/// holding the run for ever (a compiled trial of the network once waited 46 minutes).
const PROGRAM_LIMIT: std::time::Duration = std::time::Duration::from_secs(300);

/// For the trial of `depot`, which runs its scenario with each server and client, interpreted too:
/// more than five minutes on the slowest machine of the CI.
const DEPOT_LIMIT: std::time::Duration = std::time::Duration::from_secs(900);

/// `output()` with `PROGRAM_LIMIT`: what it wrote is captured; one past the limit is killed, and
/// the test panics with its command line.
trait Finished {
    fn finished(&mut self) -> Output {
        self.finished_within(PROGRAM_LIMIT)
    }

    /// The same with a limit of its own, for a program that is known to take longer.
    fn finished_within(&mut self, limit: std::time::Duration) -> Output;
}

impl Finished for Command {
    fn finished_within(&mut self, limit: std::time::Duration) -> Output {
        let child = self.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        ended(child, &format!("{:?} {:?}", self.get_program(), self.get_args().collect::<Vec<_>>()), limit)
    }
}

/// What a child started with its output and its standard error piped did, read as it runs; one
/// that does not end within `limit` is killed, and the test fails saying so.
fn ended(mut child: std::process::Child, label: &str, limit: std::time::Duration) -> Output {
    use std::io::Read;
    let take = |pipe: Option<Box<dyn Read + Send>>| {
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            if let Some(mut pipe) = pipe {
                let _ = pipe.read_to_end(&mut bytes);
            }
            bytes
        })
    };
    let out = take(child.stdout.take().map(|p| Box::new(p) as Box<dyn Read + Send>));
    let err = take(child.stderr.take().map(|p| Box::new(p) as Box<dyn Read + Send>));
    let start = std::time::Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if start.elapsed() > limit {
            let _ = child.kill();
            let _ = child.wait();
            panic!("{label} did not end within {} s", limit.as_secs());
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    };
    Output { status, stdout: out.join().unwrap(), stderr: err.join().unwrap() }
}

/// Whether there is a C compiler: the commands that compile are tried only then.
fn has_compiler() -> bool {
    let found = sg::cc::compiler().is_ok();
    if !found {
        eprintln!("no C compiler found: the commands that compile are not tested");
    }
    found
}

/// A program built in `dir`: on Windows with `.exe`.
fn program(dir: &Path, stem: &str) -> PathBuf {
    PathBuf::from(sg::cc::program_file(&dir.join(stem).to_string_lossy()))
}

const HELLO: &str = "void main() {\n    print(\"hello\")\n}\n";
const WORDS: &str = "void main(List<string> args) {\n    for word in args {\n        print(word)\n    }\n}\n";
const EXIT: &str = "void main() {\n    exit(7)\n}\n";
const PANICS: &str = "void main() {\n    var xs = int[2](0)\n    var i = 5\n    print(xs[i])\n}\n";
const WRONG: &str = "void main() {\n    print(nope)\n}\n";
const TESTS: &str = "test \"adds\" {\n    assert(1 + 1 == 2)\n}\n\ntest \"multiplies\" {\n    assert(2 * 3 == 6)\n}\n";
const FAILS: &str = "test \"adds\" {\n    assert(1 + 1 == 2)\n}\n\ntest \"is wrong\" {\n    assert(1 == 2)\n}\n";
const LIBRARY: &str = "export int add(int a, int b) {\n    return a + b\n}\n";
const MANY: &str = "void main() {\n    for i in 0..1000000 {\n        print(i)\n    }\n}\n";

#[test]
fn runs_a_program() {
    let dir = work("runs_a_program");
    write(&dir, "hello.sg", HELLO);
    write(&dir, "words.sg", WORDS);
    assert_eq!(ran(&sg(&dir, &["hello.sg"])), (0, "hello\n".into(), String::new()));
    // The words after the program are its own, flags of `sg` among them.
    assert_eq!(ran(&sg(&dir, &["words.sg", "one", "--release", "-L", "two words"])), (0, "one\n--release\n-L\ntwo words\n".into(), String::new()));
    // `-L` before the program, as two words or one; the folder must be there.
    std::fs::create_dir_all(dir.join("libs")).unwrap();
    assert_eq!(ran(&sg(&dir, &["-L", "libs", "words.sg", "a"])), (0, "a\n".into(), String::new()));
    assert_eq!(ran(&sg(&dir, &["-Llibs", "words.sg", "a"])), (0, "a\n".into(), String::new()));
    // A folder is a program of every file in it.
    let folder = dir.join("app");
    std::fs::create_dir_all(&folder).unwrap();
    write(&folder, "main.sg", HELLO);
    assert_eq!(ran(&sg(&dir, &["app"])), (0, "hello\n".into(), String::new()));
}

#[test]
fn exit_codes_of_a_run() {
    let dir = work("exit_codes_of_a_run");
    write(&dir, "exit.sg", EXIT);
    write(&dir, "panics.sg", PANICS);
    write(&dir, "wrong.sg", WRONG);
    std::fs::write(dir.join("bytes.sg"), b"\xff\xfe").unwrap();
    std::fs::create_dir_all(dir.join("empty")).unwrap();
    assert_eq!(ran(&sg(&dir, &["exit.sg"])).0, 7);
    let (code, out, err) = ran(&sg(&dir, &["panics.sg"]));
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(err.starts_with("panic: index 5 is out of range: the length is 2\n  --> panics.sg:4:11"), "{err}");
    let (code, _, err) = ran(&sg(&dir, &["wrong.sg"]));
    assert_eq!(code, 1);
    assert!(err.starts_with("error: there is no variable named `nope`\n  --> wrong.sg:2:11"), "{err}");
    // A program that cannot be read, and a command line that is not one of the usages: 2.
    let (code, _, err) = ran(&sg(&dir, &["missing.sg"]));
    assert_eq!(code, 2);
    assert!(err.starts_with("error: cannot read missing.sg"), "{err}");
    let (code, _, err) = ran(&sg(&dir, &["bytes.sg"]));
    assert_eq!(code, 2);
    assert!(err.starts_with("error: cannot read bytes.sg") && err.contains("UTF-8"), "{err}");
    assert_eq!(ran(&sg(&dir, &["empty"])), (2, String::new(), "error: there is no `.sg` file in empty\n".into()));
    let (code, _, err) = ran(&sg(&dir, &[]));
    assert_eq!(code, 2);
    assert!(err.starts_with("usage: sg "), "{err}");
    assert_eq!(ran(&sg(&dir, &["-L"])), (2, String::new(), "error: -L names a folder: `-L folder`\n".into()));
    let (code, _, err) = ran(&sg(&dir, &["-L", "nowhere", "exit.sg"]));
    assert_eq!(code, 2);
    assert!(err.starts_with("error: -L nowhere"), "{err}");
}

/// An output closed before the program ends, as `head` closes it, ends it the same way interpreted
/// and compiled (1330): by `SIGPIPE` on Linux and macOS, as C's and Go's programs end; with 0 on
/// Windows, which has no such signal.
#[test]
fn an_output_closed_early() {
    use std::io::BufRead;
    let dir = work("an_output_closed_early");
    write(&dir, "many.sg", MANY);
    let mut ways = vec![(Command::new(env!("CARGO_BIN_EXE_sg")), "interpreted")];
    ways[0].0.arg("many.sg");
    if has_compiler() {
        assert_eq!(sg(&dir, &["build", "many.sg"]).status.code(), Some(0));
        ways.push((Command::new(program(&dir, "many")), "compiled"));
    }
    for (mut command, way) in ways {
        let mut child = command.current_dir(&dir).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let mut first = String::new();
        std::io::BufReader::new(child.stdout.take().unwrap()).read_line(&mut first).unwrap();
        assert_eq!(first, "0\n", "{way}");
        let out = child.wait_with_output().unwrap();
        assert_eq!((text(&out.stdout), text(&out.stderr)), (String::new(), String::new()), "{way}");
        #[cfg(unix)]
        {
            use std::os::unix::process::ExitStatusExt;
            assert_eq!((out.status.code(), out.status.signal()), (None, Some(13)), "{way}");
        }
        #[cfg(windows)]
        assert_eq!(out.status.code(), Some(0), "{way}");
    }
}

/// The programs of the tests below, each run interpreted and, with a C compiler, compiled: the
/// two must end the same way.
#[cfg(unix)]
fn both_ways(dir: &Path, programs: &[(&str, &str)]) -> Vec<(Command, String)> {
    let mut ways = Vec::new();
    for (stem, source) in programs {
        write(dir, &format!("{stem}.sg"), source);
        let mut interpreted = Command::new(env!("CARGO_BIN_EXE_sg"));
        interpreted.arg(format!("{stem}.sg")).current_dir(dir);
        ways.push((interpreted, format!("{stem} interpreted")));
    }
    if has_compiler() {
        for (stem, _) in programs {
            assert_eq!(sg(dir, &["build", &format!("{stem}.sg")]).status.code(), Some(0), "{stem}");
            let mut compiled = Command::new(program(dir, stem));
            compiled.current_dir(dir);
            ways.push((compiled, format!("{stem} compiled")));
        }
    }
    ways
}

/// Starts `sh`, which leaves a program running that goes on once there is a file of the name of the way
/// it is waited for, and writes to the same output and standard error.
#[cfg(unix)]
const LEFT: &str = "Result<void, ProcessError> main() {
    for way in (List<string> { \"run\", \"wait\", \"change\" }) {
        var command = Command(\"sh\")
        command.args(List<string> { \"-c\", $\"(while [ ! -e {way} ]; do sleep 0.05; done; echo {way}: late; echo {way}: late >&2) & echo {way}: begun\".toString() })
        if way == \"run\" {
            try command.run()
        } else {
            var process = try command.start()
            if way == \"change\" {
                _ = try process.waitChange()
            }
            _ = try process.wait()
        }
        print($\"{way}: waited for\")
        _ = File.writeText(way, \"\")
    }
    return Ok()
}
";

/// What a program leaves running is not waited for with it, interpreted as compiled (choice 4702): here it
/// goes on only once the wait has ended, so a wait for both would never end. What it writes then comes too.
#[cfg(unix)]
#[test]
fn a_program_left_running_is_not_waited_for() {
    let dir = work("a_program_left_running_is_not_waited_for");
    for (mut command, way) in both_ways(&dir, &[("left", LEFT)]) {
        for name in ["run", "wait", "change"] {
            let _ = std::fs::remove_file(dir.join(name));
        }
        let (code, out, err) = ran(&command.stdin(Stdio::null()).finished_within(std::time::Duration::from_secs(60)));
        let sorted = |text: &str| {
            let mut lines: Vec<String> = text.lines().map(String::from).collect();
            lines.sort();
            lines.join(", ")
        };
        let all = "change: begun, change: late, change: waited for, run: begun, run: late, run: waited for, wait: begun, wait: late, wait: waited for";
        assert_eq!((code, sorted(&out).as_str(), sorted(&err).as_str()), (0, all, "change: late, run: late, wait: late"), "{way}");
    }
    // So in a test, whose program leaves one that goes on once the test is over.
    write(&dir, "tests.sg", "test \"first\" {\n    var command = Command(\"sh\")\n    command.args(List<string> { \"-c\", \"(while [ ! -e over ]; do sleep 0.05; done; echo late) & echo begun\" })\n    \
         try command.run()\n}\n\ntest \"second\" {\n    _ = File.writeText(\"over\", \"\")\n}\n");
    let _ = std::fs::remove_file(dir.join("over"));
    let (code, out, err) = ran(&Command::new(env!("CARGO_BIN_EXE_sg")).args(["test", "tests.sg"]).current_dir(&dir).stdin(Stdio::null()).finished_within(std::time::Duration::from_secs(60)));
    assert!(code == 0 && err.is_empty() && out.starts_with("begun\nok    first\n") && out.contains("ok    second\n") && out.contains("late\n"), "{code} {out:?} {err:?}");
}

/// At a terminal a line that was printed is there at once, interpreted as compiled (1545), and so is the line of a test that
/// has ended, wherever the lines go (choice 4702): the program, and the second test, go on once the first line was read.
#[cfg(unix)]
#[test]
fn a_line_is_shown_as_it_is_printed() {
    use std::io::BufRead;
    let dir = work("a_line_is_shown_as_it_is_printed");
    let waits = "while !File.exists(\"go\") {\n        Task.delay(10).wait()\n    }";
    let program = format!("void main() {{\n    print(\"first\")\n    {waits}\n    _ = Stdout.write(\"second\")\n    print(\"\")\n}}\n");
    let tests = format!("test \"first\" {{\n    assert(true)\n}}\n\ntest \"second\" {{\n    {waits}\n}}\n");
    let shown = |mut command: Command, way: &str| {
        let _ = std::fs::remove_file(dir.join("go"));
        let mut child = command.current_dir(&dir).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let (send, came) = std::sync::mpsc::channel();
        let mut out = std::io::BufReader::new(child.stdout.take().unwrap());
        let reading = std::thread::spawn(move || {
            let mut line = String::new();
            while out.read_line(&mut line).unwrap_or(0) > 0 {
                let _ = send.send(std::mem::take(&mut line));
            }
        });
        // The first line is waited for while the program still runs; then it is told to go on.
        let first = came.recv_timeout(std::time::Duration::from_secs(60));
        std::fs::write(dir.join("go"), "").unwrap();
        let status = child.wait().unwrap();
        reading.join().unwrap();
        // macOS's `script` shows the end of its own input as `^D` in front.
        let first = first.unwrap_or_else(|_| panic!("{way}: no line came before the program went on"));
        assert!(first.trim_end().ends_with("first"), "{way}: {first:?}");
        assert!(came.iter().any(|line| line.contains("second")), "{way}");
        assert!(status.success(), "{way}");
    };
    write(&dir, "tests.sg", &tests);
    let mut testing = Command::new(env!("CARGO_BIN_EXE_sg"));
    testing.args(["test", "tests.sg"]);
    shown(testing, "the tests");
    if Command::new("script").arg("-V").stdin(Stdio::null()).output().is_err() {
        eprintln!("no `script`: a line at a terminal is not tested");
        return;
    }
    for (command, way) in both_ways(&dir, &[("shows", &program)]) {
        let words = std::iter::once(command.get_program()).chain(command.get_args()).map(|word| format!("'{}'", word.to_string_lossy())).collect::<Vec<_>>().join(" ");
        let mut script = Command::new("script");
        match cfg!(target_os = "macos") {
            true => script.args(["-q", "/dev/null", "sh", "-c", &words]),
            false => script.args(["-qefc", &words, "/dev/null"]),
        };
        shown(script, &way);
    }
}

/// Choice 4644: a listener has the system keep as many connections as its own limit allows until they
/// are taken, interpreted and compiled. `TCP_INFO` of a socket that listens gives that number in the
/// field that counts segments of a connection.
#[cfg(target_os = "linux")]
#[test]
fn a_listener_has_the_longest_queue_of_the_system() {
    let limit = std::fs::read_to_string("/proc/sys/net/core/somaxconn").unwrap();
    let dir = work("a_listener_has_the_longest_queue_of_the_system");
    let program = "extern {
    int getsockopt(int socket, int level, int name, raw byte value, ref uint length)
}

// The queue of the one socket of the program that listens.
uint queue() {
    for socket in 3..64 {
        var info = byte[256](0)
        uint length = 256
        // `SOL_SOCKET` and `SO_ACCEPTCONN`, then `IPPROTO_TCP` and `TCP_INFO`.
        if unsafe getsockopt(socket, 1, 30, info.pointer(), ref length) == 0 && info[0] == 1 {
            length = 256
            if unsafe getsockopt(socket, 6, 11, info.pointer(), ref length) == 0 {
                return (uint)info[28] | (uint)info[29] << 8 | (uint)info[30] << 16 | (uint)info[31] << 24
            }
        }
    }
    return 0
}

Result<void, IoError> main() {
    for address in (List<string> { \"127.0.0.1:0\", \"[::]:0\" }) {
        var listener = try TcpListener.bind(address)
        print(queue())
        _ = listener
    }
    return Ok()
}
";
    for (mut command, way) in both_ways(&dir, &[("queue", program)]) {
        let out = command.output().unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout), format!("{0}\n{0}\n", limit.trim()), "{way}: {}", String::from_utf8_lossy(&out.stderr));
    }
}

/// A connection whose client sent what it had and broke it off before it was taken: Linux still gives its bytes, and its address by
/// another name than `getpeername`, so that the server of HTTP serves what it asked (choice 4688). Interpreted and compiled, over v4
/// and v6.
#[cfg(target_os = "linux")]
#[test]
fn a_connection_broken_off_before_it_was_taken_has_its_address_and_its_bytes() {
    let dir = work("a_connection_broken_off_before_it_was_taken");
    let program = "extern {
    int setsockopt(int socket, int level, int name, ref long value, uint length)
}

// Sends, and breaks the connection off.
async Result<SocketAddress, IoError> leaves(string address) {
    var client = try await TcpStream.connectAsync(address)
    try await client.writeBytesAsync(\"all of it\".asBytes())
    // `SO_LINGER` with no time to linger makes the close a reset. Each socket of the program is told, and one of them is this one.
    for socket in 3..64 {
        long now = 1
        _ = unsafe setsockopt(socket, 1, 13, ref now, 8)
    }
    return Ok(client.localAddress())
}

async Result<void, IoError> main() {
    for host in (List<string> { \"127.0.0.1\", \"[::1]\" }) {
        var listener = try TcpListener.bind($\"{host}:0\".toString())
        var from = try await leaves($\"{host}:{listener.port()}\".toString())
        await Task.delay(50)
        var taken = try await listener.acceptAsync()
        var bytes = byte[32](0)
        print($\"{(try taken.remoteAddress()) == from} {try await taken.readBytesAsync(ref bytes[..])}\")
    }
    return Ok()
}
";
    for (mut command, way) in both_ways(&dir, &[("broken", program)]) {
        let out = command.output().unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout), "true 9\ntrue 9\n", "{way}: {}", String::from_utf8_lossy(&out.stderr));
    }
}

/// Every connection of TCP sends a small piece at once (`TCP_NODELAY`, 1966), the one a listener takes as well as the one
/// its client made; on Linux it has that from the listener (choice 4676). Looked at in each socket of the program that is
/// connected, interpreted and compiled.
#[cfg(target_os = "linux")]
#[test]
fn a_connection_has_the_options_of_its_listener() {
    let dir = work("a_connection_has_the_options_of_its_listener");
    let program = "extern {
    int getsockopt(int socket, int level, int name, raw byte value, ref uint length)
}

int option(int socket, int level, int name) {
    var value = byte[4](0)
    uint length = 4
    return unsafe getsockopt(socket, level, name, value.pointer(), ref length) == 0 ? (int)value[0] : -1
}

// `IPPROTO_TCP` and `TCP_NODELAY` of each socket of TCP, but for the one that listens (`SOL_SOCKET`, `SO_ACCEPTCONN`).
string connections() {
    var found = \"\"
    for socket in 3..64 {
        var noDelay = option(socket, 6, 1)
        if noDelay >= 0 && option(socket, 1, 30) == 0 {
            found = $\"{found} {noDelay}\".toString()
        }
    }
    return found
}

Result<void, IoError> said(read TcpStream taken) {
    print(connections())
    try taken.setNoDelay(false)
    print(connections())
    return Ok()
}

Result<void, IoError> plain(read string address) {
    var listener = try TcpListener.bind(address)
    var near = $\"127.0.0.1:{listener.port()}\".toString()
    var client = try TcpStream.connect(near)
    var taken = try listener.accept()
    try said(taken)
    _ = client
    return Ok()
}

async Result<void, IoError> awaited(string address) {
    var listener = try TcpListener.bind(address)
    var near = $\"127.0.0.1:{listener.port()}\".toString()
    var client = try await TcpStream.connectAsync(near)
    var taken = try await listener.acceptAsync()
    try said(taken)
    _ = client
    return Ok()
}

Result<void, IoError> main() {
    for address in (List<string> { \"127.0.0.1:0\", \"[::]:0\" }) {
        try plain(address)
        try awaited(address.clone()).wait()
    }
    return Ok()
}
";
    for (mut command, way) in both_ways(&dir, &[("options", program)]) {
        let out = command.output().unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout), " 1 1\n 1 0\n".repeat(4), "{way}: {}", String::from_utf8_lossy(&out.stderr));
    }
}

/// An output that cannot be written, as a full disk (`/dev/full`), ends the program with a
/// message and 1, interpreted and compiled (1547): at `print`, before `printError`, and at the
/// end, where what is shorter than the block of the output is written first, after `exit` too.
/// `Stdout` gives its error in its `Result`, and the program goes on. A `main` that ends with an
/// error has it told first, then the output's (1603).
#[cfg(target_os = "linux")]
#[test]
fn an_output_that_cannot_be_written() {
    let dir = work("an_output_that_cannot_be_written");
    let full = "error: cannot write output: No space left on device (os error 28)\n";
    let programs = [
        ("short", HELLO),
        ("long", "void main() {\n    for i in 0..20000 {\n        print($\"line {i} of many\")\n    }\n    printError(\"never\")\n}\n"),
        ("exits", "void main() {\n    print(\"short\")\n    exit(3)\n}\n"),
        ("error", "void main() {\n    print(\"before\")\n    printError(\"never\")\n}\n"),
        ("fails", "Result<void, string> main() {\n    print(\"before\")\n    return Error(\"it failed\")\n}\n"),
        ("result", "void main() {\n    if Stdout.writeLine(\"x\".repeat(70000)) is Error(cause) {\n        printError($\"write: {cause}\")\n    }\n    if Stdout.flush() is Error(cause) {\n        printError($\"flush: {cause}\")\n    }\n    printError(\"goes on\")\n}\n"),
    ];
    for (mut command, way) in both_ways(&dir, &programs) {
        let out = command.stdout(std::fs::File::options().write(true).open("/dev/full").unwrap()).output().unwrap();
        let (code, _, err) = ran(&out);
        match way.split(' ').next() {
            Some("result") => assert_eq!((code, err.as_str()), (0, "write: no space left\nflush: no space left\ngoes on\n"), "{way}"),
            Some("fails") => assert_eq!((code, err), (1, format!("error: it failed\n{full}")), "{way}"),
            _ => assert_eq!((code, err.as_str()), (1, full), "{way}"),
        }
    }
}

/// An output that cannot be written, a file at the limit of its size, ends a program that logs too:
/// the line of the log is written, then the error, and the program ends with 1 (1547). A thread of
/// the runtime writes the log, which gives the output on first; or `print` meets the error on a
/// thread while others log. Neither waits for the other: a program still there after 20 seconds
/// hangs.
#[cfg(unix)]
#[test]
fn a_program_that_logs_ends_when_its_output_cannot_be_written() {
    let dir = work("a_program_that_logs_ends_when_its_output_cannot_be_written");
    let programs = [
        ("kept", "void main() {\n    for _ in 0..100 {\n        print(\"what the block of the output keeps, past the limit in all\")\n    }\n    Log.info($\"a line\")\n    print(\"end\")\n}\n"),
        ("threads", "void lines() {\n    for i in 0..200000 {\n        Log.info($\"line {i}\")\n    }\n}\n\nasync void main() {\n    var logs = Task.run(lines)\n    for i in 0..200000 {\n        print($\"what is printed, {i}\")\n    }\n    await logs\n}\n"),
    ];
    for (command, way) in both_ways(&dir, &programs) {
        let program = std::iter::once(command.get_program()).chain(command.get_args()).map(|word| format!("'{}'", word.to_string_lossy())).collect::<Vec<_>>().join(" ");
        let line = format!("trap '' XFSZ; ulimit -f 1; exec {program} > out.txt");
        for _ in 0..5 {
            // The standard error is a pipe: the limit is on files.
            let mut child = Command::new("sh").args(["-c", &line]).current_dir(&dir).stderr(Stdio::piped()).spawn().unwrap();
            let mut pipe = child.stderr.take().unwrap();
            let reader = std::thread::spawn(move || {
                let mut told = Vec::new();
                std::io::Read::read_to_end(&mut pipe, &mut told).unwrap();
                String::from_utf8_lossy(&told).into_owned()
            });
            let start = std::time::Instant::now();
            let status = loop {
                if let Some(status) = child.try_wait().unwrap() {
                    break status;
                }
                if start.elapsed().as_secs() >= 20 {
                    child.kill().unwrap();
                    child.wait().unwrap();
                    panic!("{way}: hangs");
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            };
            let told = reader.join().unwrap();
            let last: Vec<&str> = told.lines().rev().take(2).collect();
            assert_eq!(status.code(), Some(1), "{way}: {last:?}");
            assert!(told.contains("error: cannot write output: File too large"), "{way}: {last:?}");
            assert!(way.starts_with("threads") || last.iter().any(|line| line.ends_with(" INFO  a line")), "{way}: {last:?}");
        }
    }
}

/// `isTerminal()` on a real terminal (choice 1901), interpreted and compiled: `script` runs the
/// program on a terminal of its own (a pty), where the input, the output, the standard error and
/// `/dev/tty` opened as a file are terminals; sent into files they are not, `/dev/tty` still is.
/// Skipped where there is no `script`.
#[cfg(unix)]
#[test]
fn streams_on_a_terminal() {
    if Command::new("script").arg("-V").stdin(Stdio::null()).output().is_err() {
        eprintln!("no `script`: streams on a terminal are not tested");
        return;
    }
    let dir = work("streams_on_a_terminal");
    let source = "Result<void, IoError> main() {\n    var tty = try File.open(\"/dev/tty\")\n    var back = try File.openAppend(\"/dev/tty\")\n    printError($\"err {Stderr.isTerminal()}\")\n    print($\"in {Stdin.isTerminal()} out {Stdout.isTerminal()} tty {tty.isTerminal()} {back.isTerminal()}\")\n    try back.close()\n    return Ok()\n}\n";
    for (command, way) in both_ways(&dir, &[("terminal", source)]) {
        let program = std::iter::once(command.get_program()).chain(command.get_args()).map(|word| format!("'{}'", word.to_string_lossy())).collect::<Vec<_>>().join(" ");
        for (line, redirected) in [("", false), (" < /dev/null > out.txt 2> err.txt", true)] {
            let line = format!("{program}{line}");
            // macOS's `script` takes the command as its words, util-linux's as `-c`.
            let mut script = Command::new("script");
            match cfg!(target_os = "macos") {
                true => script.args(["-q", "/dev/null", "sh", "-c", &line]),
                false => script.args(["-qec", &line, "/dev/null"]),
            };
            let out = script.current_dir(&dir).stdin(Stdio::null()).finished();
            let shown = text(&out.stdout);
            match redirected {
                false => {
                    assert!(shown.contains("in true out true tty true true"), "{way}: {shown:?}");
                    assert!(shown.contains("err true"), "{way}: {shown:?}");
                }
                true => {
                    assert_eq!(std::fs::read_to_string(dir.join("out.txt")).unwrap(), "in false out false tty true true\n", "{way}: {shown:?}");
                    assert_eq!(std::fs::read_to_string(dir.join("err.txt")).unwrap(), "err false\n", "{way}: {shown:?}");
                }
            }
        }
    }
}

/// A job in front at a terminal (2031 to 2036): `Command.foreground`, `Terminal.giveTo` and
/// `takeBack`, a job paused as Ctrl-Z pauses it and told to go on, seen by `waitChange` and
/// `waitChangeAsync`, interpreted and compiled. Each program runs at a terminal of its own made by
/// `script`; `ps` says which group is in front. Skipped where there is no `script`.
#[cfg(unix)]
#[test]
fn a_job_in_front_at_a_terminal() {
    if Command::new("script").arg("-V").stdin(Stdio::null()).output().is_err() {
        eprintln!("no `script`: a job in front at a terminal is not tested");
        return;
    }
    let dir = work("a_job_in_front_at_a_terminal");
    let programs = [("front", include_str!("terminal/front.sg")), ("front_async", include_str!("terminal/front_async.sg"))];
    let expected = [
        (
            "front",
            "me in front: true\nchild in front: 1\nstatus: true\nme in front again: true\ntrue\nme in front while it is paused: false\n\
             me in front after takeBack: true\nthe job in front: true\nresumed\nwent on\nexited with code 0\nme in front at the end: true\n\
             giving it to a group with no program left: true\nexited with code 0\n",
        ),
        ("front_async", "true\nresumed again\nwent on\nexited with code 0\nme in front at the end: true\nexited with code 0\n"),
    ];
    for (command, way) in both_ways(&dir, &programs) {
        let program = std::iter::once(command.get_program()).chain(command.get_args()).map(|word| format!("'{}'", word.to_string_lossy())).collect::<Vec<_>>().join(" ");
        // macOS's `script` takes the command as its words, util-linux's as `-c`.
        let mut script = Command::new("script");
        match cfg!(target_os = "macos") {
            true => script.args(["-q", "/dev/null", "sh", "-c", &program]),
            false => script.args(["-qec", &program, "/dev/null"]),
        };
        let out = script.current_dir(&dir).stdin(Stdio::null()).finished();
        // The terminal ends its lines with `\r\n`, and macOS's `script` echoes the end of its
        // input as `^D`, with the backspaces after it.
        let shown = text(&out.stdout).replace('\r', "").replace("^D\u{8}\u{8}", "").replace("^D", "");
        let (_, wanted) = expected.iter().find(|(stem, _)| way.starts_with(&format!("{stem} "))).expect("a program of the test");
        assert_eq!(shown, *wanted, "{way}: {}", text(&out.stderr));
    }
}

/// A program started with `fork` (on macOS one at a terminal made for it) while other tasks open
/// sockets gets only its three streams (C4, the descriptors of the `fork` path): the child asks
/// what is open itself, where a list made before the `fork` missed a socket opened after it and
/// not yet marked. 400 programs beside four tasks that open and close sockets; with the list
/// made before, two or three of 200 programs got a socket. Compiled only.
#[cfg(unix)]
#[test]
fn a_program_started_beside_tasks_gets_only_its_streams() {
    if !has_compiler() {
        return;
    }
    let dir = work("a_program_started_beside_tasks_gets_only_its_streams");
    write(&dir, "descriptors_tasks.sg", include_str!("terminal/descriptors_tasks.sg"));
    assert_eq!(ran(&sg(&dir, &["build", "--release", "descriptors_tasks.sg"])), (0, String::new(), String::new()));
    let (code, out, err) = ran(&Command::new(program(&dir, "descriptors_tasks")).current_dir(&dir).stdin(Stdio::null()).finished());
    let expected = "every program was asked: true\ndescriptors they got beside their streams: 0\nsockets were made meanwhile: true\n";
    assert_eq!((code, out.as_str(), err.as_str()), (0, expected, ""));
}

/// A program started by the interpreter costs the same whatever the limit of open files is: the
/// child marks the descriptors that are open, asked of the system in one call, and not every
/// number up to the limit. On macOS, where the limit of a shell may be a million, a hundred
/// programs took nine seconds under that limit and a third of a second under 256. The same
/// hundred are started under both and the times compared, so a loaded machine slows both; where
/// the limit cannot be raised the two runs are alike and the test says so.
#[cfg(unix)]
#[test]
fn a_program_is_started_as_fast_under_a_high_limit_of_open_files() {
    let dir = work("a_program_is_started_as_fast_under_a_high_limit_of_open_files");
    let source = "Result<void, IoError> main(List<string> args) {\n    for _ in 0..100 {\n        var sh = Command(\"sh\")\n        sh.arg(\"-c\")\n        sh.arg(\"echo asked\")\n        sh.pipeOutput()\n        \
                  var process = try sh.start()\n        var out = process.takeOutput() ?? panic(\"asked for\")\n        var line = \"\"\n        _ = out.readLine(ref line)\n        \
                  if line != \"asked\" {\n            panic(\"the program said {line}\")\n        }\n        _ = try process.wait()\n    }\n    print(\"started 100\")\n    return Ok()\n}\n";
    write(&dir, "starts.sg", source);
    let timed = |limit: &str| {
        let line = format!("ulimit -n {limit} 2>/dev/null; ulimit -n; exec '{}' starts.sg", env!("CARGO_BIN_EXE_sg"));
        let started = std::time::Instant::now();
        let (code, out, err) = ran(&Command::new("sh").args(["-c", &line]).current_dir(&dir).stdin(Stdio::null()).finished());
        let took = started.elapsed();
        let (limit, said) = out.split_once('\n').unwrap_or_default();
        assert_eq!((code, said, err.as_str()), (0, "started 100\n", ""), "under a limit of {limit}");
        (limit.to_string(), took)
    };
    let (_, low) = timed("256");
    let (limit, high) = timed("1048576");
    if limit != "1048576" {
        eprintln!("the limit of open files is {limit} and cannot be raised to 1048576: the starts are timed under {limit}");
    }
    assert!(high < low * 4 + std::time::Duration::from_secs(2), "100 programs took {high:?} under a limit of {limit} open files and {low:?} under 256");
}

/// A terminal made raw and left so, by a panic, by `exit` or by `SIGTERM` with no listener, is put
/// back as it was before the first `rawMode`, interpreted and compiled (2050): `stty -a` after
/// each, at the same terminal (`script`), shows lines and echo on again. `SIGTERM` again where the
/// program was started by a parent that had a handler of three arguments for it (`SA_SIGINFO`),
/// as a test runner has: macOS keeps the flag at `exec`, where the action goes back to the
/// default, and the signal still ends the program with no listener.
#[cfg(unix)]
#[test]
fn a_raw_terminal_put_back_at_the_end() {
    if Command::new("script").arg("-V").stdin(Stdio::null()).output().is_err() {
        eprintln!("no `script`: a raw terminal put back at the end is not tested");
        return;
    }
    let dir = work("a_raw_terminal_put_back_at_the_end");
    let programs = [("raw_end", include_str!("terminal/raw_end.sg"))];
    // The parent with a handler of three arguments for the signals that end a program, which
    // starts what it is given in its place.
    let three = has_compiler().then(|| {
        std::fs::write(dir.join("three.c"), THREE_ARGUMENTS).unwrap();
        let built = Command::new(sg::cc::compiler().unwrap()).arg("-o").arg(dir.join("three")).arg(dir.join("three.c")).stdin(Stdio::null()).finished();
        let (code, output, error) = ran(&built);
        assert_eq!(code, 0, "the parent with a handler of three arguments is not built:\n{output}{error}");
        dir.join("three")
    });
    for (command, way) in both_ways(&dir, &programs) {
        let program = std::iter::once(command.get_program()).chain(command.get_args()).map(|word| format!("'{}'", word.to_string_lossy())).collect::<Vec<_>>().join(" ");
        // Lines and echo as `stty -a` says them: `icanon` or `-icanon`, `echo` or `-echo`.
        let look = "stty -a | tr ' ;' '\\n\\n' | grep -x -e '-\\{0,1\\}icanon' -e '-\\{0,1\\}echo'";
        let under_three = match &three {
            Some(three) => format!(
                "; '{}' {program} wait </dev/tty & sleep 1; kill -TERM $!; wait $! 2>/dev/null; echo \"after the signal, started by a handler of three arguments: $?\"; {look}",
                three.display()
            ),
            None => String::new(),
        };
        let shell = format!(
            "{program} panic 2>/dev/null; echo \"after panic: $?\"; {look}; {program} exit; echo \"after exit: $?\"; {look}; \
             {program} wait </dev/tty & sleep 1; kill -TERM $!; wait $! 2>/dev/null; echo \"after the signal: $?\"; {look}{under_three}"
        );
        let mut script = Command::new("script");
        match cfg!(target_os = "macos") {
            true => script.args(["-q", "/dev/null", "sh", "-c", &shell]),
            false => script.args(["-qec", &shell, "/dev/null"]),
        };
        let out = script.current_dir(&dir).stdin(Stdio::null()).finished();
        let shown = text(&out.stdout).replace('\r', "").replace("^D\u{8}\u{8}", "").replace("^D", "");
        let mut wanted = "raw\nafter panic: 1\nicanon\necho\nraw\nafter exit: 3\nicanon\necho\nraw\nafter the signal: 143\nicanon\necho\n".to_string();
        if three.is_some() {
            wanted.push_str("raw\nafter the signal, started by a handler of three arguments: 143\nicanon\necho\n");
        }
        assert_eq!(shown, wanted, "{way}: {}", text(&out.stderr));
    }
}

/// A program of C that gives the signals that end a program a handler of three arguments
/// (`SA_SIGINFO`), then starts the program its arguments name in its own place.
#[cfg(unix)]
const THREE_ARGUMENTS: &str = "#include <signal.h>\n#include <string.h>\n#include <unistd.h>\n\
static void heard(int number, siginfo_t* info, void* context) { (void)number; (void)info; (void)context; }\n\
int main(int argc, char** argv) {\n\
    (void)argc;\n\
    struct sigaction three;\n\
    memset(&three, 0, sizeof three);\n\
    three.sa_sigaction = heard;\n\
    three.sa_flags = SA_SIGINFO;\n\
    sigemptyset(&three.sa_mask);\n\
    int ending[] = { SIGHUP, SIGINT, SIGQUIT, SIGTERM };\n\
    for (int i = 0; i < 4; i++) sigaction(ending[i], &three, NULL);\n\
    execvp(argv[1], argv + 1);\n\
    return 127;\n\
}\n";

/// An output that was never open (`>&-`) takes what is written and drops it, interpreted and
/// compiled (1547), as Rust's own output does: the program goes on to its end.
#[cfg(unix)]
#[test]
fn an_output_never_open() {
    let dir = work("an_output_never_open");
    let programs = [("many", "void main() {\n    for i in 0..20000 {\n        print(i)\n    }\n    printError(\"the end\")\n}\n")];
    for (command, way) in both_ways(&dir, &programs) {
        let out = Command::new("sh").args(["-c", "exec \"$0\" \"$@\" >&-"]).arg(command.get_program()).args(command.get_args()).current_dir(&dir).output().unwrap();
        assert_eq!(ran(&out), (0, String::new(), "the end\n".into()), "{way}");
    }
}

/// A program started with `SIGPIPE` ignored, as some shells and runners start theirs, still ends
/// by it when its output is closed early, interpreted and compiled (1330, 1547): the error of
/// the closed pipe, which it gets instead, ends it as the signal would.
#[cfg(unix)]
#[test]
fn an_output_closed_early_with_the_signal_ignored() {
    use std::io::BufRead;
    use std::os::unix::process::ExitStatusExt;
    let dir = work("an_output_closed_early_with_the_signal_ignored");
    for (command, way) in both_ways(&dir, &[("many", MANY)]) {
        let mut child = Command::new("sh").args(["-c", "trap '' PIPE; exec \"$0\" \"$@\""]).arg(command.get_program()).args(command.get_args()).current_dir(&dir).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let mut first = String::new();
        std::io::BufReader::new(child.stdout.take().unwrap()).read_line(&mut first).unwrap();
        assert_eq!(first, "0\n", "{way}");
        let out = child.wait_with_output().unwrap();
        assert_eq!(text(&out.stderr), "", "{way}");
        assert_eq!((out.status.code(), out.status.signal()), (None, Some(13)), "{way}");
    }
}

/// A program started with its output or its standard error closed (`program >&-`) does not write
/// what it prints into the first file it opens, which would take the number of the closed stream:
/// compiled code opens `/dev/null` there first, as Rust's runtime does for the interpreter (1595).
#[cfg(unix)]
#[test]
fn closed_standard_streams() {
    let dir = work("closed_standard_streams");
    let source = "Result<void, IoError> main() {\n    var writer = try File.create(\"data.txt\")\n    try writer.writeLine(\"the data\")\n    print(\"a line for the output\")\n    printError(\"a line for the standard error\")\n    try writer.close()\n    return Ok()\n}\n";
    for (command, way) in both_ways(&dir, &[("streams", source)]) {
        for closed in [">&-", "2>&-", "<&- >&- 2>&-"] {
            let _ = std::fs::remove_file(dir.join("data.txt"));
            let out = Command::new("sh").args(["-c", &format!("exec \"$0\" \"$@\" {closed}")]).arg(command.get_program()).args(command.get_args()).current_dir(&dir).output().unwrap();
            assert_eq!(out.status.code(), Some(0), "{way} {closed}");
            assert_eq!(std::fs::read_to_string(dir.join("data.txt")).unwrap(), "the data\n", "{way} {closed}");
        }
    }
}

/// A line of `printError` (and so of `Log`) is one write, however long it is: four programs that
/// write their lines into one file opened for appending never mix them (1595). Before, compiled
/// code wrote a line longer than 512 bytes in pieces, and the interpreter wrote the end of the
/// line apart.
#[cfg(unix)]
#[test]
fn error_lines_are_whole() {
    let dir = work("error_lines_are_whole");
    let source = "void main(List<string> args) {\n    var payload = \"x\".repeat(2000)\n    for _ in 0..500 {\n        printError($\"{args[0]} {payload} END\")\n    }\n}\n";
    for (command, way) in both_ways(&dir, &[("lines", source)]) {
        let _ = std::fs::remove_file(dir.join("lines.txt"));
        let script = "for tag in A B C D; do \"$0\" \"$@\" $tag 2>>lines.txt & done; wait";
        let out = Command::new("sh").args(["-c", script]).arg(command.get_program()).args(command.get_args()).current_dir(&dir).output().unwrap();
        assert!(out.status.success(), "{way}");
        let written = std::fs::read_to_string(dir.join("lines.txt")).unwrap();
        let payload = "x".repeat(2000);
        let whole = written.lines().filter(|line| ["A", "B", "C", "D"].iter().any(|tag| *line == format!("{tag} {payload} END"))).count();
        assert_eq!((written.lines().count(), whole), (2000, 2000), "{way}");
    }
}

/// A standard error whose reader is gone ends the program by `SIGPIPE`, as the output does
/// (1601), interpreted and compiled, also when the program was started with the signal ignored:
/// a line of `Log`, `printError` or the writer `Stderr` (2055) that no one can read does not let
/// it go on as if it were read.
///
/// A case that goes on is run again, three times in all (choice 2688): while the program waits,
/// another test of this process may start a program of its own, and until that one is running
/// it holds a copy of the end the test let go, so the write is read after all. That was seen
/// once in a run of every test on Linux; a program that goes on each time fails.
#[cfg(unix)]
#[test]
fn an_error_output_closed_early() {
    use std::os::unix::process::ExitStatusExt;
    let dir = work("an_error_output_closed_early");
    let source = "void main(List<string> args) {\n    var line = \"\"\n    _ = Stdin.readLine(ref line)\n    if args[0] == \"log\" {\n        Log.error($\"no one reads this\")\n    } else if args[0] == \"writer\" {\n        _ = Stderr.write(\"no one reads this\\n\")\n        _ = Stderr.flush()\n    } else {\n        printError(\"no one reads this\")\n    }\n    print(\"went on\")\n}\n";
    for (command, way) in both_ways(&dir, &[("closed", source)]) {
        for (kind, ignored) in [("log", false), ("printError", false), ("printError", true), ("writer", false), ("writer", true)] {
            let trap = if ignored { "trap '' PIPE; " } else { "" };
            let mut seen = Vec::new();
            for _ in 0..3 {
                let mut child = Command::new("sh").args(["-c", &format!("{trap}exec \"$0\" \"$@\"")]).arg(command.get_program()).args(command.get_args()).arg(kind).current_dir(&dir).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
                // The reader of the standard error is gone before the program writes to it.
                drop(child.stderr.take());
                std::io::Write::write_all(&mut child.stdin.take().unwrap(), b"go\n").unwrap();
                let out = child.wait_with_output().unwrap();
                let ended = (text(&out.stdout), out.status.code(), out.status.signal());
                if ended == (String::new(), None, Some(13)) {
                    break;
                }
                seen.push(ended);
            }
            assert!(seen.len() < 3, "{way} {kind} {ignored}: went on each time: {seen:?}");
        }
    }
}

/// A panic in a program whose output was closed early is told, and ends the program with 1,
/// interpreted and compiled (1602): compiled code ended by `SIGPIPE` while it gave out what was
/// printed, before it wrote the panic.
#[cfg(unix)]
#[test]
fn a_panic_into_a_closed_output() {
    let dir = work("a_panic_into_a_closed_output");
    let source = "void main() {\n    var line = \"\"\n    _ = Stdin.readLine(ref line)\n    print(\"one short line\")\n    var xs = List<int>()\n    var k = 5\n    print(xs[k])\n}\n";
    for (mut command, way) in both_ways(&dir, &[("panics", source)]) {
        let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        drop(child.stdout.take());
        std::io::Write::write_all(&mut child.stdin.take().unwrap(), b"go\n").unwrap();
        let out = child.wait_with_output().unwrap();
        let err = text(&out.stderr);
        assert!(err.starts_with("panic: index 5 is out of range"), "{way}: {err}");
        assert_eq!(out.status.code(), Some(1), "{way}");
    }
}

/// A standard error no one reads (a pipe whose reader is gone) ends the tool by `SIGPIPE`, as
/// its output does (1604): a check's error and a command line that is not a usage ended with
/// 101, a Rust panic. A program ends as compiled code ends: a panic with 1, the message lost
/// (1602), and `main`'s error by `SIGPIPE`, as a line of `printError` (1601).
#[cfg(unix)]
#[test]
fn a_standard_error_no_one_reads() {
    use std::os::unix::process::ExitStatusExt;
    let dir = work("a_standard_error_no_one_reads");
    write(&dir, "wrong.sg", WRONG);
    let ended = |command: &mut Command| {
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        let status = command.stdout(Stdio::null()).stderr(writer).status().unwrap();
        (status.code(), status.signal())
    };
    let tool = || {
        let mut command = Command::new(env!("CARGO_BIN_EXE_sg"));
        command.current_dir(&dir);
        command
    };
    assert_eq!(ended(tool().arg("wrong.sg")), (None, Some(13)), "a check's error");
    assert_eq!(ended(tool().args(["nonsense", "x", "y"])), (None, Some(13)), "not a usage");
    assert_eq!(ended(tool().arg("run")), (None, Some(13)), "no program");
    let failing = "Result<void, string> main() {\n    return Error(\"no one reads this\")\n}\n";
    for (mut command, way) in both_ways(&dir, &[("panics", PANICS), ("fails", failing)]) {
        let expected = if way.starts_with("panics") { (Some(1), None) } else { (None, Some(13)) };
        assert_eq!(ended(&mut command), expected, "{way}");
    }
}

/// Folders whose links lead back into the folder of the program are walked once (1596): the
/// tool walked them for ever, when it looked for what a missing name could be and when it ran
/// the tests of every module.
#[cfg(unix)]
#[test]
fn walks_a_folder_whose_links_go_round() {
    let dir = work("walks_a_folder_whose_links_go_round");
    for name in ["a", "b", "c"] {
        std::os::unix::fs::symlink(".", dir.join(name)).unwrap();
    }
    write(&dir, "main.sg", "void main() {\n    var x = Missing()\n}\n");
    for words in [&["main.sg"][..], &["test", "."][..]] {
        let (code, _, err) = ran(&sg(&dir, words));
        assert_eq!(code, 1, "{words:?}");
        assert!(err.contains("there is no function named `Missing`"), "{words:?}: {err}");
    }
}

/// Texts nested deeper than the parser takes are an error (1596): the tool looked for the names
/// in each before it parsed, nested as deep as they were, and its stack ran out.
#[test]
fn refuses_texts_nested_too_deep() {
    let dir = work("refuses_texts_nested_too_deep");
    let mut body = "1".to_string();
    for _ in 0..32_000 {
        body = format!("$\"{{{body}}}\"");
    }
    write(&dir, "deep.sg", &format!("void main() {{\n    print({body})\n}}\n"));
    let (code, _, err) = ran(&sg(&dir, &["deep.sg"]));
    assert_eq!(code, 1);
    assert!(err.starts_with("error: this is nested more than 1000 deep"), "{}", &err[..err.len().min(300)]);
}

#[test]
fn runs_tests() {
    let dir = work("runs_tests");
    write(&dir, "tests.sg", TESTS);
    write(&dir, "fails.sg", FAILS);
    let (code, out, err) = ran(&sg(&dir, &["test", "tests.sg"]));
    assert_eq!((code, err.as_str()), (0, ""));
    assert!(out.ends_with("2 test(s) passed\n"), "{out}");
    // A failed test is told in the output, as the others are; the code is 1.
    let (code, out, err) = ran(&sg(&dir, &["test", "fails.sg"]));
    assert_eq!((code, err.as_str()), (1, ""));
    assert!(out.contains("FAIL  is wrong") && out.ends_with("1 of 2 test(s) failed\n"), "{out}");
    let (code, _, err) = ran(&sg(&dir, &["test", "tests.sg", "more"]));
    assert_eq!(code, 2);
    assert!(err.starts_with("usage: sg "), "{err}");
    assert_eq!(ran(&sg(&dir, &["test"])).0, 2);
    if !has_compiler() {
        return;
    }
    // Compiled, `--compiled` before or after the path; the program it builds does not stay.
    for words in [&["test", "--compiled", "tests.sg"][..], &["test", "tests.sg", "--compiled"][..]] {
        let (code, out, err) = ran(&sg(&dir, words));
        assert_eq!((code, err.as_str()), (0, ""), "{words:?}");
        assert!(out.ends_with("2 test(s) passed\n"), "{out}");
    }
    let (code, out, _) = ran(&sg(&dir, &["test", "--compiled", "fails.sg"]));
    assert_eq!(code, 1);
    assert!(out.ends_with("1 of 2 test(s) failed\n"), "{out}");
    let mut left: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned()).collect();
    left.sort();
    assert_eq!(left, ["fails.sg", "tests.sg"]);
}

/// `sg test --only name` (choice 2554): the tests of that name in every module, in the
/// interpreter and compiled; a name no test has is told with the names there are, and nothing runs.
#[test]
fn runs_the_tests_of_a_name() {
    let dir = work("runs_the_tests_of_a_name");
    std::fs::create_dir_all(dir.join("shop/stock")).unwrap();
    write(&dir, "shop/main.sg", "use stock\n\nvoid main() {\n    print(twice(2))\n}\n\ntest \"doubles\" {\n    assert(twice(2) == 4)\n}\n\ntest \"fails\" {\n    print(\"ran\")\n    assert(twice(1) == 3)\n}\n");
    write(&dir, "shop/stock/stock.sg", "public int twice(int x) {\n    return x * 2\n}\n\ntest \"doubles\" {\n    assert(twice(0) == 0)\n}\n\ntest \"is \\\"quoted\\\"\" {\n    assert(true)\n}\n");
    let mut forms: Vec<Vec<&str>> = vec![vec!["test", "shop", "--only", "doubles"], vec!["test", "--only", "doubles", "shop"]];
    if has_compiler() {
        forms.push(vec!["test", "--compiled", "shop", "--only", "doubles"]);
    }
    for words in &forms {
        let (code, out, err) = ran(&sg(&dir, words));
        assert_eq!((code, out.as_str(), err.as_str()), (0, "ok    doubles\nok    stock: doubles\n2 test(s) passed\n", ""), "{words:?}");
    }
    // A name as the test writes it, a quote in it too.
    let (code, out, _) = ran(&sg(&dir, &["test", "shop", "--only", "is \"quoted\""]));
    assert_eq!((code, out.as_str()), (0, "ok    stock: is \"quoted\"\n1 test(s) passed\n"));
    let (code, out, _) = ran(&sg(&dir, &["test", "shop", "--only", "fails"]));
    assert_eq!(code, 1);
    assert!(out.starts_with("ran\nFAIL  fails\n") && out.ends_with("1 of 1 test(s) failed\n"), "{out}");
    // The whole name, not a part of it, and its case.
    for name in ["double", "Doubles", ""] {
        let (code, out, err) = ran(&sg(&dir, &["test", "shop", "--only", name]));
        assert_eq!((code, out.as_str()), (2, ""), "{name}");
        assert_eq!(err, format!("error: no test is named `{name}`\n  its tests are `doubles`, `fails`, `doubles`, `is \"quoted\"`\n"));
    }
    write(&dir, "none.sg", "void main() {\n}\n");
    let (code, _, err) = ran(&sg(&dir, &["test", "none.sg", "--only", "x"]));
    assert_eq!((code, err.as_str()), (2, "error: no test is named `x`\n  the program has no test\n"));
    // A program whose syntax is wrong is told as before.
    write(&dir, "broken.sg", "test \"a\" {\n    assert(\n}\n");
    let (code, _, err) = ran(&sg(&dir, &["test", "broken.sg", "--only", "x"]));
    assert_eq!(code, 1);
    assert!(err.starts_with("error: ") && !err.contains("no test is named"), "{err}");
    let (code, _, err) = ran(&sg(&dir, &["test", "shop", "--only"]));
    assert_eq!((code, err.as_str()), (2, "error: --only names a test: `--only \"name\"`\n"));
    for words in [&["test", "shop", "--only", "a", "--only", "b"][..], &["test", "--only", "a"], &["test", "shop", "--olny", "a"]] {
        let (code, _, err) = ran(&sg(&dir, words));
        assert_eq!(code, 2, "{words:?}");
        assert!(err.starts_with("usage: sg "), "{words:?}: {err}");
    }
}

/// `sg build --test --only name` (choice 2581): the program of the tests of that name alone, in
/// every module, the first of them test 0, which a debugger starts in its own process with
/// `--only 0`; a name no test has is told as `sg test` tells it, and nothing is built. It goes
/// only with `--test`, of a build.
#[test]
fn builds_the_tests_of_a_name() {
    if !has_compiler() {
        return;
    }
    let dir = work("builds_the_tests_of_a_name");
    std::fs::create_dir_all(dir.join("shop/stock")).unwrap();
    write(&dir, "shop/main.sg", "use stock\n\nvoid main() {\n    print(twice(2))\n}\n\ntest \"doubles\" {\n    assert(twice(2) == 4)\n}\n\ntest \"fails\" {\n    print(\"ran\")\n    assert(twice(1) == 3)\n}\n");
    write(&dir, "shop/stock/stock.sg", "public int twice(int x) {\n    return x * 2\n}\n\ntest \"doubles\" {\n    assert(twice(0) == 0)\n}\n\ntest \"is \\\"quoted\\\"\" {\n    print(\"quoted ran\")\n}\n");
    // Before or after the other words; the tests of the name in each module, and no other.
    for words in [&["build", "shop", "--test", "--only", "doubles", "-o", "doubles"][..], &["build", "--only", "doubles", "-o", "doubles", "--test", "shop"]] {
        assert_eq!(ran(&sg(&dir, words)), (0, String::new(), String::new()), "{words:?}");
        let (code, out, err) = ran(&Command::new(program(&dir, "doubles")).output().unwrap());
        assert_eq!((code, out.as_str(), err.as_str()), (0, "ok    doubles\nok    stock: doubles\n2 test(s) passed\n", ""), "{words:?}");
    }
    // Test 0 alone, in the program's own process, as a debugger starts it.
    assert_eq!(ran(&sg(&dir, &["build", "shop", "--test", "--only", "is \"quoted\"", "-o", "quoted"])).0, 0);
    let (code, out, err) = ran(&Command::new(program(&dir, "quoted")).args(["--only", "0"]).output().unwrap());
    assert_eq!((code, out.as_str(), err.as_str()), (0, "quoted ran\n", ""));
    let (code, _, err) = ran(&Command::new(program(&dir, "quoted")).args(["--only", "1"]).output().unwrap());
    assert_eq!((code, err.as_str()), (2, "error: `--only` takes the number of a test, from 0 to 0\n"));
    assert_eq!(ran(&sg(&dir, &["build", "shop", "--test", "--only", "fails", "-o", "fails"])).0, 0);
    let (code, out, err) = ran(&Command::new(program(&dir, "fails")).args(["--only", "0"]).output().unwrap());
    assert_eq!((code, out.as_str()), (1, "ran\n"));
    assert!(err.starts_with("panic: assert failed: twice(1) == 3"), "{err}");
    // The whole name, in its case; nothing is built.
    for name in ["double", "Doubles", ""] {
        let (code, out, err) = ran(&sg(&dir, &["build", "shop", "--test", "--only", name, "-o", "none"]));
        assert_eq!((code, out.as_str()), (2, ""), "{name}");
        assert_eq!(err, format!("error: no test is named `{name}`\n  its tests are `doubles`, `fails`, `doubles`, `is \"quoted\"`\n"));
        assert!(!program(&dir, "none").exists());
    }
    // Not without `--test`, not of `emit-c`, not with nothing after it, not twice.
    let wrong: [&[&str]; 6] = [
        &["build", "shop", "--only", "doubles"],
        &["build", "shop", "--library", "--only", "doubles"],
        &["emit-c", "shop", "--test", "--only", "doubles"],
        &["build", "shop", "--test", "--only"],
        &["build", "shop", "--test", "--only", "a", "--only", "b"],
        &["build", "shop", "--only", "doubles", "--release"],
    ];
    for words in wrong {
        let (code, out, err) = ran(&sg(&dir, words));
        assert_eq!((code, out.as_str()), (2, ""), "{words:?}");
        assert!(err.starts_with("usage: sg "), "{words:?}: {err}");
    }
}

#[test]
fn builds_a_program() {
    if !has_compiler() {
        return;
    }
    let dir = work("builds_a_program");
    write(&dir, "hello.sg", HELLO);
    write(&dir, "panics.sg", PANICS);
    write(&dir, "wrong.sg", WRONG);
    write(&dir, "tests.sg", TESTS);
    // Named after the file without `-o`, says nothing when it is built.
    assert_eq!(ran(&sg(&dir, &["build", "hello.sg"])), (0, String::new(), String::new()));
    let built = Command::new(program(&dir, "hello")).output().unwrap();
    assert_eq!(ran(&built), (0, "hello\n".into(), String::new()));
    // `-o` and `--release`, in any order.
    assert_eq!(ran(&sg(&dir, &["build", "--release", "hello.sg", "-o", "fast"])).0, 0);
    assert_eq!(ran(&Command::new(program(&dir, "fast")).output().unwrap()).1, "hello\n");
    // A panic of compiled code is the interpreter's, with the same code.
    assert_eq!(ran(&sg(&dir, &["build", "panics.sg"])).0, 0);
    let (code, _, err) = ran(&Command::new(program(&dir, "panics")).output().unwrap());
    assert_eq!(code, 1);
    assert!(err.starts_with("panic: index 5 is out of range: the length is 2"), "{err}");
    // An error of the program: 1, and nothing is written.
    let (code, _, err) = ran(&sg(&dir, &["build", "wrong.sg"]));
    assert_eq!(code, 1);
    assert!(err.starts_with("error: there is no variable named `nope`"), "{err}");
    assert!(!program(&dir, "wrong").exists());
    // `--test`: the program that runs the tests.
    assert_eq!(ran(&sg(&dir, &["build", "tests.sg", "--test", "-o", "check"])).0, 0);
    let (code, out, _) = ran(&Command::new(program(&dir, "check")).output().unwrap());
    assert_eq!(code, 0);
    assert!(out.ends_with("2 test(s) passed\n"), "{out}");
    // The program of tests takes no word but `--only N`, N one of its tests (choice 2233): each
    // other is told, with 2, and no test runs.
    assert_eq!(ran(&Command::new(program(&dir, "check")).args(["--only", "1"]).output().unwrap()), (0, String::new(), String::new()));
    for words in [&["--only", "x"][..], &["--only", "2"], &["--only", "-1"], &["--only", "1x"], &["--only", ""], &["--only", "99999999999999999999"]] {
        let (code, out, err) = ran(&Command::new(program(&dir, "check")).args(words).output().unwrap());
        assert_eq!((code, out.as_str(), err.as_str()), (2, "", "error: `--only` takes the number of a test, from 0 to 1\n"), "{words:?}");
    }
    for words in [&["extra"][..], &["--only"], &["--only", "0", "more"]] {
        let (code, out, err) = ran(&Command::new(program(&dir, "check")).args(words).output().unwrap());
        assert_eq!((code, out.as_str()), (2, ""), "{words:?}");
        assert!(err.starts_with("usage: ") && err.contains(" [--only N]   runs every test, or test N alone (0 is the first)\n"), "{words:?}: {err}");
    }
    let (code, _, err) = ran(&sg(&dir, &["build", "missing.sg"]));
    assert_eq!(code, 2);
    assert!(err.starts_with("error: cannot read missing.sg"), "{err}");
    // A folder's program is named after the folder, `.` too (choice 2232).
    let shop = dir.join("shop");
    std::fs::create_dir_all(&shop).unwrap();
    write(&shop, "main.sg", HELLO);
    assert_eq!(ran(&sg(&shop, &["build", "."])), (0, String::new(), String::new()));
    assert_eq!(ran(&Command::new(program(&shop, "shop")).output().unwrap()).1, "hello\n");
    assert!(!program(&shop, "a.out").exists());
}

/// A file of a folder given alone, where a name it uses is in a file beside it (choice 2242): the
/// hint names that file and the folder, which is the program, for `sg`, `sg test` and `sg build`.
#[test]
fn a_file_of_a_folder_given_alone() {
    let dir = work("a_file_of_a_folder_given_alone");
    let shop = dir.join("shop");
    std::fs::create_dir_all(shop.join("stock")).unwrap();
    write(&shop, "main.sg", "void main() {\n    print(price(2))\n}\n");
    write(&shop, "prices.sg", "int price(int n) {\n    return n * 3\n}\n");
    write(&shop, "checks.sg", "test \"three\" {\n    assert(price(1) == 3)\n}\n");
    write(&shop.join("stock"), "stock.sg", "public int left() {\n    return 4\n}\n");
    let hint = "  hint: `price` is in `shop/prices.sg`; the files of a folder are one program: name the folder, `shop`, in place of the file\n";
    for words in [&["shop/main.sg"][..], &["test", "shop/checks.sg"], &["emit-c", "shop/main.sg"]] {
        let (code, out, err) = ran(&sg(&dir, words));
        assert_eq!((code, out.as_str()), (1, ""), "{words:?}");
        assert!(err.starts_with("error: there is no function named `price`") && err.ends_with(hint), "{words:?}: {err}");
    }
    // From inside the folder, the folder is `.`.
    let (_, _, err) = ran(&sg(&shop, &["main.sg"]));
    assert!(err.ends_with("  hint: `price` is in `prices.sg`; the files of a folder are one program: name the folder, `.`, in place of the file\n"), "{err}");
    // The folder is the program.
    assert_eq!(ran(&sg(&dir, &["shop"])), (0, "6\n".into(), String::new()));
    // A `main` the file lacks is no name it uses: its own hint stays.
    let (_, _, err) = ran(&sg(&dir, &["shop/checks.sg"]));
    assert!(err.starts_with("error: there is no `main` function") && err.ends_with("`sg test <file>`\n"), "{err}");
    // A name no file beside declares gets no such hint.
    write(&shop, "main.sg", "void main() {\n    print(cost(2))\n}\n");
    let (_, _, err) = ran(&sg(&dir, &["shop/main.sg"]));
    assert!(err.starts_with("error: there is no function named `cost`") && !err.contains("one program"), "{err}");
}

/// `sg emit-c` takes `--shared`, which prints the C of `--library`, and its hint for a library or an
/// object read as a program names `sg emit-c` (choice 2240).
#[test]
fn emit_c_names_its_own_command() {
    let dir = work("emit_c_names_its_own_command");
    let temps = dir.join("temps");
    std::fs::create_dir_all(&temps).unwrap();
    write(&temps, "temps.sg", "export double toFahrenheit(double celsius) {\n    return celsius * 9.0 / 5.0 + 32.0\n}\n");
    let (code, out, err) = ran(&sg(&dir, &["emit-c", "temps"]));
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(err.ends_with("  hint: a library that C calls through its `export` functions is printed with `sg emit-c <folder> --library`\n"), "{err}");
    let (code, _, err) = ran(&sg(&dir, &["temps"]));
    assert_eq!(code, 1);
    assert!(err.ends_with("is built with `sg build <folder> --library`, or `--shared`\n"), "{err}");
    let library = ran(&sg(&dir, &["emit-c", "temps", "--library"]));
    assert_eq!(library.0, 0);
    assert_eq!(ran(&sg(&dir, &["emit-c", "temps", "--shared"])), library);
    write(&dir, "board.sg", "export long start() {\n    return 42\n}\n\nvoid onPanic(read string message) {\n}\n");
    let (code, _, err) = ran(&sg(&dir, &["emit-c", "board.sg"]));
    assert_eq!(code, 1);
    assert!(err.ends_with("is printed with `sg emit-c <folder> --freestanding`\n"), "{err}");
}

/// A function or a method nothing calls is not in the C, nor what of the runtime only it needs: a
/// program whose only async function is never called is built without threads. What the
/// runtime calls on its own (`format`), an `export` function and what a `test` block calls stay.
#[test]
fn what_nothing_calls_is_left_out_of_the_c() {
    let dir = work("what_nothing_calls_is_left_out_of_the_c");
    let program = "struct Point : IFormattable {\n    int x\n\n    int doubled(read this) {\n        return this.x * 2\n    }\n\n    int neverCalled(read this) {\n        return this.x\n    }\n\n    void format(read this, ref Formatter f) {\n        f.write(\"point\")\n    }\n}\n\nasync int later() {\n    return 1\n}\n\nasync int waits() {\n    return await later()\n}\n\nint helper() {\n    return 2\n}\n\nvoid main() {\n    var p = Point { x = helper() }\n    print(p.doubled())\n    print(p)\n}\n\ntest \"waits\" {\n    assert(Point { x = 1 }.neverCalled() == 1)\n}\n";
    write(&dir, "p.sg", program);
    let (code, c, err) = ran(&sg(&dir, &["emit-c", "p.sg"]));
    assert_eq!((code, err.as_str()), (0, ""));
    for kept in ["f_helper(", "f_Point_doubled(", "f_Point_format(", "f_main("] {
        assert!(c.contains(kept), "{kept} is in the C");
    }
    for gone in ["f_Point_neverCalled", "a_start_later", "a_start_waits", "F_waits"] {
        assert!(!c.contains(gone), "{gone} is not in the C");
    }
    assert!(c.contains("#define SG_THREADS 0\n"), "no threads without a task");
    let (code, tests, _) = ran(&sg(&dir, &["emit-c", "p.sg", "--test"]));
    assert_eq!(code, 0);
    assert!(tests.contains("f_Point_neverCalled(") && !tests.contains("a_start_waits"), "a test reaches what it calls");
    write(&dir, "lib.sg", "export long twice(long n) {\n    return helper(n) * 2\n}\n\nlong helper(long n) {\n    return n\n}\n\nlong unused(long n) {\n    return n\n}\n");
    let (code, library, err) = ran(&sg(&dir, &["emit-c", "lib.sg", "--library"]));
    assert_eq!((code, err.as_str()), (0, ""));
    assert!(library.contains("f_twice(") && library.contains("f_helper(") && !library.contains("f_unused"), "an export function is where C starts");
    if has_compiler() {
        assert_eq!(ran(&sg(&dir, &["build", "p.sg", "-o", "p"])).0, 0);
        let (code, out, _) = ran(&Command::new(dir.join("p")).finished());
        assert_eq!((code, out.as_str()), (0, "4\npoint\n"));
    }
}

/// The table of a type for an interface has a place for what the program calls through the interface and for
/// nothing else (choice 4678): a method called on the type alone is written, not put in the table, and one that
/// is called in neither way is not in the C, nor what of the runtime only it needs. A method that two interfaces
/// declare is reached through the one it is called by, when the type was made one that is over both.
#[test]
fn a_table_holds_only_what_is_called_through_it() {
    let dir = work("a_table_holds_only_what_is_called_through_it");
    let program = "interface IDoor {\n    string close(read this)\n    string open(read this)\n    async int later(read this)\n}\n\ninterface ILid {\n    string close(read this)\n}\n\ninterface IChest : IDoor, ILid {\n    int depth(read this)\n    int never(read this)\n}\n\nstruct Chest : IChest {\n    int deep\n\n    string close(read this) {\n        return \"closed\"\n    }\n\n    string open(read this) {\n        return \"open\"\n    }\n\n    async int later(read this) {\n        return this.deep\n    }\n\n    int depth(read this) {\n        return this.deep\n    }\n\n    int never(read this) {\n        return this.deep\n    }\n}\n\nstring shut(read ILid lid) {\n    return lid.close()\n}\n\nint deepOf(read IChest chest) {\n    print(shut(chest))\n    return 1\n}\n\nint unreached(read IChest chest) {\n    return chest.never()\n}\n\nvoid main() {\n    var chest = Chest { deep = 4 }\n    print(deepOf(chest) + chest.depth())\n}\n\ntest \"through the interface\" {\n    var chest = Chest { deep = 4 }\n    assert(unreached(chest) == 4)\n}\n";
    write(&dir, "chest.sg", program);
    for release in [&[][..], &["--release"]] {
        let (code, c, err) = ran(&sg(&dir, &[&["emit-c", "chest.sg"], release].concat()));
        assert_eq!((code, err.as_str()), (0, ""));
        for kept in ["sg_tm_S_Chest_close(", "f_Chest_close(", "f_Chest_depth("] {
            assert!(c.contains(kept), "{kept} is in the C");
        }
        for gone in ["sg_tm_S_Chest_depth", "Chest_open", "Chest_never", "Chest_later"] {
            assert!(!c.contains(gone), "{gone} is not in the C");
        }
        assert!(c.contains("#define SG_THREADS 0\n"), "no threads without a task");
    }
    let (code, tests, _) = ran(&sg(&dir, &["emit-c", "chest.sg", "--test"]));
    assert_eq!(code, 0);
    assert!(tests.contains("sg_tm_S_Chest_never(") && !tests.contains("Chest_open"), "a test reaches what it calls through the interface");
    if has_compiler() {
        assert_eq!(ran(&sg(&dir, &["build", "chest.sg", "-o", "chest"])).0, 0);
        let (code, out, _) = ran(&Command::new(dir.join("chest")).finished());
        assert_eq!((code, out.as_str()), (0, "closed\n5\n"));
        assert_eq!(ran(&sg(&dir, &["test", "chest.sg", "--compiled"])).0, 0);
    }
}

/// In a program whose panics unwind, a call of an async function clears what a panic would drop and nothing
/// else (choice 4602): neither the frames of what it may call nor a buffer of its own, which would be written,
/// and its memory taken, by every call that never comes to it.
#[test]
fn a_call_clears_only_what_a_panic_drops() {
    let dir = work("a_call_clears_only_what_a_panic_drops");
    let program = "async void main() {
    var group = TaskGroup()
    group.add(asked(1))
    await group.whenAll()
}

async void asked(int n) {
    if n > 1 {
        await filled(n)
    }
    print($\"asked {n}\")
}

async void filled(int n) {
    var buffer = byte[65536](0)
    await Task.delay(1)
    buffer[n] = 1
    print(buffer[n])
    var names = List<string> { \"a\" }
    await Task.delay(1)
    print(names.length() + buffer[n])
}
";
    write(&dir, "p.sg", program);
    let (code, c, err) = ran(&sg(&dir, &["emit-c", "p.sg"]));
    assert_eq!((code, err.as_str()), (0, ""));
    let cleared = |name: &str| {
        let line = c.lines().find(|line| line.starts_with(&format!("static inline void a_init_{name}(")) && line.contains('{'));
        line.unwrap_or_else(|| panic!("the C has no a_init_{name}")).to_string()
    };
    assert!(!cleared("asked").contains("sg_zero("), "{}", cleared("asked"));
    // The list, which lies behind the buffer. On Windows on Arm a panic ends the process, so no frame unwinds and
    // nothing is cleared (choice 2631).
    let line = cleared("filled");
    let wanted = if sg::emit_c::PANIC_ISOLATES { line.contains("sg_zero(&f->v_names") && line.contains("offsetof(F_filled, sg_u) - offsetof(F_filled, v_names") } else { !line.contains("sg_zero(") };
    assert!(wanted, "{line}");
}

/// A task holds the frame of a large call while that call runs, and not before or after (choice 4601), whether the call is
/// made by the name of the function or through an interface: 2,000 tasks that had 60 KB for a moment, one after another,
/// and then wait, would hold 120 MB.
#[test]
#[cfg(unix)]
fn a_task_that_waits_holds_no_frame_of_a_call_it_made() {
    use std::io::{BufRead, Write};
    if !has_compiler() {
        return;
    }
    let dir = work("a_task_that_waits_holds_no_frame_of_a_call_it_made");
    let program = "interface IStep {
    async int runAsync(read this, int n)
}

struct Form : IStep {
    int add

    public async int runAsync(read this, int n) {
        var buffer = byte[60_000](1)
        await Task.delay(1)
        return buffer[n] + this.add
    }
}

void letGo(Sender<int> sender) {}

async int filled(int n) {
    var buffer = byte[60_000](1)
    await Task.delay(1)
    return buffer[n]
}

async int through(read IStep step, int n) {
    return await step.runAsync(n)
}

async void client(int n, Sender<int> done, Channel<int> end) {
    await Task.delay(n / 4)
    var sum = await filled(n) + await through(Form { add = 1 }, n)
    _ = await done.sendAsync(sum)
    _ = await end.receiveAsync()
}

async void main() {
    var done = Channel<int>(1)
    var told = done.sender()
    var end = Channel<int>(1)
    var ending = end.sender()
    var tasks = List<Task<void>>()
    for i in 0..2000 {
        tasks.add(client(i, told.clone(), end.clone()))
    }
    var sum = 0
    for _ in 0..2000 {
        sum += await done.receiveAsync() ?? 0
    }
    print(sum)
    _ = Stdout.flush()
    var line = \"\"
    _ = await Stdin.readLineAsync(ref line)
    letGo(ending)
    await Task.whenAll(tasks)
}
";
    write(&dir, "p.sg", program);
    let (code, _, err) = ran(&sg(&dir, &["build", "p.sg", "--release", "-o", "p"]));
    assert_eq!((code, err.as_str()), (0, ""));
    let mut child = Command::new(dir.join("p")).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut said = String::new();
    std::io::BufReader::new(child.stdout.as_mut().unwrap()).read_line(&mut said).unwrap();
    let held = Command::new("ps").args(["-o", "rss=", "-p", &child.id().to_string()]).output().unwrap();
    child.stdin.take().unwrap().write_all(b"\n").unwrap();
    assert!(child.wait().unwrap().success());
    assert_eq!(said, "6000\n");
    let held: u64 = String::from_utf8_lossy(&held.stdout).trim().parse().unwrap();
    assert!(held < 40_000, "2,000 tasks that wait hold {held} KB");
}

/// What a busy time left behind goes back to the system once little or nothing is asked of a program on the network (choice 4615): 5,000
/// tasks hold 100 MB at once and end, and seconds later the program holds a small part of that. Once with tasks that take no time, and
/// once with ones so long that the threads of the pool sleep on all the loops together (choice 4426), where one takes the wake of another.
#[test]
#[cfg(unix)]
fn a_program_gives_back_what_a_busy_time_left() {
    use std::io::{BufRead, Write};
    if !has_compiler() {
        return;
    }
    let dir = work("a_program_gives_back_what_a_busy_time_left");
    let program = "void computes(int microseconds) {
    var since = Instant.now()
    while since.elapsed().microseconds() < microseconds {
    }
}

async int holds(int microseconds, Sender<int> here, Channel<int> end) {
    computes(microseconds)
    var held = List<byte>.repeat(1, 20_000)
    _ = await here.sendAsync(1)
    _ = await end.receiveAsync()
    computes(microseconds)
    return held[19_999]
}

void letGo(Sender<int> sender) {}

async Result<void, IoError> main(List<string> args) {
    var microseconds = int.parse(args[0]) ?? 0
    var listener = try TcpListener.bind(\"127.0.0.1:0\")
    var client = try await TcpStream.connectAsync($\"127.0.0.1:{listener.port()}\".toString())
    var conn = try await listener.acceptAsync()
    var here = Channel<int>(1)
    var told = here.sender()
    var end = Channel<int>(1)
    var ending = end.sender()
    var tasks = List<Task<int>>()
    for _ in 0..5000 {
        tasks.add(holds(microseconds, told.clone(), end.clone()))
    }
    for _ in 0..5000 {
        _ = await here.receiveAsync()
    }
    print(\"all hold\")
    _ = Stdout.flush()
    var line = \"\"
    _ = await Stdin.readLineAsync(ref line)
    letGo(ending)
    var sum = 0
    for one in await Task.whenAll(tasks) {
        sum += one
    }
    print(sum)
    _ = Stdout.flush()
    _ = await Stdin.readLineAsync(ref line)
    try await client.writeBytesAsync(\"still here\".asBytes())
    var buffer = byte[32](0)
    print(try await conn.readBytesAsync(ref buffer))
    return Ok()
}
";
    write(&dir, "p.sg", program);
    let (code, _, err) = ran(&sg(&dir, &["build", "p.sg", "--release", "-o", "p"]));
    assert_eq!((code, err.as_str()), (0, ""));
    for microseconds in ["0", "100"] {
        let mut child = Command::new(dir.join("p")).arg(microseconds).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        // What `ps` tells on macOS counts what was given back until the system has another use for it.
        let held = |child: &std::process::Child| -> u64 {
            let id = child.id().to_string();
            if !cfg!(target_os = "macos") {
                let told = Command::new("ps").args(["-o", "rss=", "-p", &id]).output().unwrap();
                return String::from_utf8_lossy(&told.stdout).trim().parse().unwrap();
            }
            let told = String::from_utf8(Command::new("footprint").args(["-p", &id]).output().unwrap().stdout).unwrap();
            let words: Vec<&str> = told.split("Footprint: ").nth(1).unwrap_or_else(|| panic!("no footprint in: {told}")).split_whitespace().take(2).collect();
            let unit = ["KB", "MB", "GB"].iter().position(|unit| *unit == words[1]).unwrap_or_else(|| panic!("no size in: {told}"));
            (words[0].parse::<f64>().unwrap() * 1024f64.powi(unit as i32)) as u64
        };
        let mut out = std::io::BufReader::new(child.stdout.take().unwrap());
        let mut said = String::new();
        out.read_line(&mut said).unwrap();
        assert_eq!(said, "all hold\n");
        let most = held(&child);
        child.stdin.as_mut().unwrap().write_all(b"\n").unwrap();
        said.clear();
        out.read_line(&mut said).unwrap();
        assert_eq!(said, "5000\n");
        let since = std::time::Instant::now();
        let mut left = held(&child);
        while left > most / 4 && since.elapsed().as_secs() < 20 {
            std::thread::sleep(std::time::Duration::from_millis(100));
            left = held(&child);
        }
        child.stdin.take().unwrap().write_all(b"\n").unwrap();
        said.clear();
        out.read_line(&mut said).unwrap();
        assert_eq!(said, "10\n");
        assert!(child.wait().unwrap().success());
        assert!(most > 90_000 && left <= most / 4, "tasks of {microseconds} us: held {most} KB, and {left} KB twenty seconds after they ended");
    }
}

/// What the C compiler refuses is told by whose mistake it is (choice 2230): a C file of the
/// program's own, with the compiler's first error said again; a compiler that names no error, or
/// ends with 0 and writes nothing, as one that may not be a C compiler.
#[test]
fn a_c_compiler_that_fails_is_told_by_whose_mistake_it_is() {
    if !has_compiler() {
        return;
    }
    let dir = work("a_c_compiler_that_fails_is_told_by_whose_mistake_it_is");
    write(&dir, "twice.c", "#include <stdint.h>\n\nint64_t twice(int64_t x) {\n    return x * 2\n}\n");
    write(&dir, "main.sg", "extern \"./twice.c\" {\n    long twice(long x)\n}\n\nvoid main() {\n    print(unsafe twice(4))\n}\n");
    write(&dir, "header.c", "#include <stdint.h>\n#include \"missing_header.h\"\n\nint64_t twice(int64_t x) {\n    return x * 2;\n}\n");
    write(&dir, "header.sg", "extern \"./header.c\" {\n    long twice(long x)\n}\n\nvoid main() {\n    print(unsafe twice(4))\n}\n");
    write(&dir, "hello.sg", HELLO);
    let (code, out, err) = ran(&sg(&dir, &["build", "main.sg", "-o", "main"]));
    assert_eq!((code, out.as_str()), (1, ""), "{err}");
    let told = err.lines().position(|line| line == "error: the C compiler did not accept twice.c, a file of C of the program; the mistake is in that file").expect(&err);
    // What the compiler wrote comes first, and its first error again under sg's line.
    assert!(told > 0 && err.lines().nth(told + 1).is_some_and(|line| line.starts_with("  twice.c:4:") && line.contains("error:")), "{err}");
    assert!(!err.contains("mistake in sg"), "{err}");
    let (code, _, err) = ran(&sg(&dir, &["build", "header.sg", "-o", "header"]));
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("error: the C compiler did not accept header.c, a file of C of the program; the mistake is in that file\n  header.c:2:"), "{err}");
    #[cfg(unix)]
    {
        let with_cc = |cc: &str, out: &str| {
            let built = Command::new(env!("CARGO_BIN_EXE_sg")).args(["build", "hello.sg", "-o", out]).env("CC", cc).current_dir(&dir).stdin(Stdio::null()).finished();
            ran(&built)
        };
        assert_eq!(with_cc("false", "x"), (1, String::new(), "error: the C compiler `false` ended with 1 and named no error; is `false` a C compiler? `CC` names it\n".into()));
        assert_eq!(with_cc("true", "x2"), (1, String::new(), "error: the C compiler `true` ended without writing x2; is `true` a C compiler? `CC` names it\n".into()));
        assert!(!dir.join("x2").exists());
        // A program built before is not taken for one this compiler wrote.
        assert_eq!(ran(&sg(&dir, &["build", "hello.sg", "-o", "x3"])).0, 0);
        assert_eq!(with_cc("true", "x3").0, 1);
        // Where the output cannot be written, nobody has made a mistake in C.
        use std::os::unix::fs::PermissionsExt;
        let closed = dir.join("closed");
        std::fs::create_dir_all(&closed).unwrap();
        std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(0o555)).unwrap();
        // The user who may write anywhere can write there too.
        if std::fs::File::create(closed.join("tried")).is_err() {
            let (code, _, err) = ran(&sg(&dir, &["build", "hello.sg", "-o", "closed/hello"]));
            assert!(code == 1 && err.contains("error: cannot write closed/hello: Permission denied") && !err.contains("mistake in sg"), "{err}");
        }
        std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

/// A C file is compiled with the program and sees its own struct, which C holds apart from the
/// one of SG: a struct by value to or from one of its functions is refused (choice 2409), and an
/// address of one, lent or raw, goes through `void*`, so that the file writes `const Pair*`
/// and the C compiler warns of nothing (choice 2412). The interpreter runs the same program.
#[test]
fn a_struct_of_a_c_file_goes_by_its_address() {
    let dir = work("a_struct_of_a_c_file_goes_by_its_address");
    let pair = "struct Pair {\n    int a\n    int b\n}\n\n";
    write(&dir, "native.c", "typedef struct { int a; int b; } Pair;\nstatic Pair kept = {7, 8};\nint sum(Pair p) { return p.a + p.b; }\nPair make(int a) { Pair p = {a, a}; return p; }\nint sump(const Pair *p) { return p->a + p->b; }\nvoid fill(Pair *p, int a) { p->a = a; p->b = a; }\nPair *keptp(void) { return &kept; }\nint product(Pair *p) { return p->a * p->b; }\n");
    write(&dir, "takes.sg", &format!("{pair}extern \"./native.c\" {{\n    int sum(Pair p)\n}}\n\nvoid main() {{\n    print(unsafe sum(Pair {{ a = 1, b = 2 }}))\n}}\n"));
    write(&dir, "gives.sg", &format!("{pair}extern \"./native.c\" {{\n    Pair make(int a)\n}}\n\nvoid main() {{\n    print(unsafe make(4).a)\n}}\n"));
    let (code, out, err) = ran(&sg(&dir, &["takes.sg"]));
    assert_eq!((code, out.as_str()), (1, ""), "{err}");
    assert!(err.starts_with("error: the C function `sum` of `./native.c` cannot take a `Pair`\n"), "{err}");
    assert!(err.contains("hint: lend it: `read Pair`, which C takes as a `const` pointer to its struct"), "{err}");
    let (code, out, err) = ran(&sg(&dir, &["gives.sg"]));
    assert_eq!((code, out.as_str()), (1, ""), "{err}");
    assert!(err.starts_with("error: the C function `make` of `./native.c` cannot give a `Pair`\n"), "{err}");
    assert!(err.contains("hint: let C fill one that SG lends: `ref Pair`, which C takes as a pointer to its struct"), "{err}");
    write(&dir, "lends.sg", &format!("{pair}extern \"./native.c\" {{\n    int sump(read Pair p)\n    void fill(ref Pair p, int a)\n    raw Pair keptp()\n    int product(raw Pair p)\n}}\n\nvoid main() {{\n    var p = Pair {{ a = 1, b = 2 }}\n    unsafe {{\n        print(sump(p))\n        fill(ref p, 4)\n        print(product(keptp()))\n    }}\n    print(p.a)\n}}\n"));
    assert_eq!(ran(&sg(&dir, &["lends.sg"])), (0, "3\n56\n4\n".into(), String::new()));
    if !has_compiler() {
        return;
    }
    assert_eq!(ran(&sg(&dir, &["build", "lends.sg"])), (0, String::new(), String::new()));
    assert_eq!(ran(&Command::new(program(&dir, "lends")).output().unwrap()), (0, "3\n56\n4\n".into(), String::new()));
}

/// A `vector` goes to and from C by value (choices 2408, 2416): a function of a C file writes it
/// with the same items and count, a `vector_size` of its own or `uint8x16_t` on Arm; lent, it
/// goes through `void*`; a list of vectors of 32 and 64 bytes is aligned to their size; C calls an
/// `export` function that takes one through a `CFunc`. The interpreter runs the same program. A
/// flag of C that takes away the registers of SIMD is refused (choice 2417), and a library's
/// header declares the vectors its functions take.
#[test]
fn a_vector_goes_to_c_by_value() {
    let dir = work("a_vector_goes_to_c_by_value");
    write(&dir, "native.c", "#include <stdint.h>\n#if defined(__aarch64__) || defined(_M_ARM64)\n#include <arm_neon.h>\ntypedef uint8x16_t u8v;\n#else\ntypedef uint8_t u8v __attribute__((vector_size(16)));\n#endif\ntypedef float f8v __attribute__((vector_size(32)));\ntypedef double d8v __attribute__((vector_size(64)));\ntypedef int32_t i2v __attribute__((vector_size(8)));\nu8v vAnd(u8v a, u8v b) { return a & b; }\nf8v fAdd(f8v a, f8v b) { return a + b; }\nd8v dScale(d8v a, double k) { return a * k; }\ni2v iSwap(i2v a) { i2v r = { a[1], a[0] }; return r; }\nvoid vInc(u8v *o) { for (int i = 0; i < 16; i++) (*o)[i] += 1; }\nint vSum(const u8v *a) { int s = 0; for (int i = 0; i < 16; i++) s += (*a)[i]; return s; }\nint aligned(const void *p, int to) { return ((uintptr_t)p & (uintptr_t)(to - 1)) == 0; }\nf8v callBack(f8v (*f)(f8v), f8v x) { return f(x); }\n");
    write(&dir, "lanes.sg", "extern \"./native.c\" {\n    vector byte[16] vAnd(vector byte[16] a, vector byte[16] b)\n    vector float[8] fAdd(vector float[8] a, vector float[8] b)\n    vector double[8] dScale(vector double[8] a, double k)\n    vector int[2] iSwap(vector int[2] a)\n    void vInc(ref vector byte[16] o)\n    int vSum(read vector byte[16] a)\n    int aligned(raw void p, int to)\n    vector float[8] callBack(CFunc<vector float[8], vector float[8]> f, vector float[8] x)\n}\n\nexport vector float[8] plusOne(vector float[8] x) {\n    var a = (float[8])x\n    for i in 0..8 {\n        a[i] += 1.0\n    }\n    return (vector float[8])a\n}\n\nvoid main() {\n    var a = (vector byte[16])byte[16](0xf0)\n    var b = (vector byte[16])byte[16] { 0x1f, 0x2f, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0xff }\n    var c = (byte[16])(unsafe vAnd(a, b))\n    print($\"{c[0]} {c[1]} {c[15]}\")\n    var f = (float[8])(unsafe fAdd((vector float[8])float[8](1.5), (vector float[8])float[8] { 0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0 }))\n    var d = (double[8])(unsafe dScale((vector double[8])double[8](2.0), 0.25))\n    var i = (int[2])(unsafe iSwap((vector int[2])int[2] { 7, -9 }))\n    print($\"{f[0]} {f[7]} {d[3]} {i[0]} {i[1]}\")\n    var m = a\n    unsafe vInc(ref m)\n    print($\"{((byte[16])m)[0]} {unsafe vSum(m)}\")\n    var wide = List<vector double[8]>()\n    var half = List<vector float[8]>()\n    for k in 0..9 {\n        wide.add((vector double[8])double[8]((double)k))\n        half.add((vector float[8])float[8]((float)k))\n    }\n    print($\"{unsafe aligned((raw void)wide.pointer(), 64)} {unsafe aligned((raw void)half.pointer(), 32)}\")\n    var r = (float[8])(unsafe callBack(plusOne, (vector float[8])float[8](0.5)))\n    print(r[7])\n}\n");
    let said = "16 32 240\n1.5 8.5 0.5 -9 7\n241 3856\n1 1\n1.5\n";
    assert_eq!(ran(&sg(&dir, &["lanes.sg"])), (0, said.into(), String::new()));
    if !has_compiler() {
        return;
    }
    assert_eq!(ran(&sg(&dir, &["build", "lanes.sg"])), (0, String::new(), String::new()));
    assert_eq!(ran(&Command::new(program(&dir, "lanes")).output().unwrap()), (0, said.into(), String::new()));
    // A flag that takes away the registers of SIMD, where the program holds a vector.
    let (code, out, err) = ran(&sg(&dir, &["build", "lanes.sg", "-o", "flagged", "--", "-mgeneral-regs-only"]));
    assert_eq!((code, out.as_str()), (1, ""));
    assert_eq!(err, "error: -mgeneral-regs-only in the C flags: the program holds a `vector` (lanes.sg:2:21), which lives in the registers of SIMD that the flag takes away\n");
    // A library's header declares its vectors, aligned to their size, and a struct that holds one.
    write(&dir, "quads.sg", "struct Lanes {\n    vector float[4] v\n    int n\n}\n\nexport vector float[4] doubled(vector float[4] x) {\n    var a = (float[4])x\n    for i in 0..4 {\n        a[i] *= 2.0\n    }\n    return (vector float[4])a\n}\n\nexport int count(Lanes l) {\n    return l.n\n}\n");
    let (code, _, err) = ran(&sg(&dir, &["build", "quads.sg", "--library"]));
    assert_eq!((code, err.as_str()), (0, ""));
    let header = std::fs::read_to_string(dir.join("quads.h")).unwrap();
    assert!(header.contains("typedef float sg_V4_float __attribute__((vector_size(16), aligned(16)));\n"), "{header}");
    assert!(header.contains("typedef struct Lanes { sg_V4_float v; int32_t n; } Lanes;") && header.contains("QUADS_API sg_V4_float doubled(sg_V4_float x);"), "{header}");
    if !cfg!(windows) {
        write(&dir, "use.c", "#include <stdio.h>\n#include \"quads.h\"\n\nint main(void) {\n    sg_V4_float x = { 1, 2, 3, 4 };\n    Lanes l = { .v = doubled(x), .n = 9 };\n    printf(\"%g %g %d\\n\", (double)l.v[0], (double)l.v[3], count(l));\n    return 0;\n}\n");
        let mut cc = Command::new(sg::cc::compiler().unwrap());
        cc.args(["-I.", "use.c", "libquads.a", "-lm", "-pthread", "-o", "use"]).current_dir(&dir);
        let built = cc.finished();
        assert!(built.status.success(), "{}", text(&built.stderr));
        assert_eq!(ran(&Command::new(dir.join("use")).current_dir(&dir).finished()).1, "2 8 9\n");
    }
}

/// A library's header names a distinct type in a signature as SG does (choice 2788): a
/// `typedef` of its base under its name, and the name where the function takes or gives it. A
/// vector of a distinct type is one of its base (2790), and a field of plain data is written
/// under its distinct type. A program of C builds with it.
#[test]
fn a_header_names_a_distinct_type() {
    let dir = work("a_header_names_a_distinct_type");
    write(&dir, "ids.sg", "distinct UserId = long\ndistinct Meters = double\ndistinct Cents = int\n\nexport UserId next(UserId id, raw Meters distance) {\n    return id + (UserId)1\n}\n\nexport vector Cents[4] doubled(vector Cents[4] v) {\n    var a = (Cents[4])v\n    for i in 0..4 {\n        a[i] *= (Cents)2\n    }\n    return (vector Cents[4])a\n}\n\nexport Meters reach() {\n    return (Meters)2.5\n}\n\ndistinct Steps = int\n\nstruct Leg {\n    Steps steps\n    Meters[2] ends\n}\n\nexport Steps walked(Leg leg) {\n    return leg.steps\n}\n");
    if !has_compiler() {
        return;
    }
    let (code, _, err) = ran(&sg(&dir, &["build", "ids.sg", "--library"]));
    assert_eq!((code, err.as_str()), (0, ""));
    let header = std::fs::read_to_string(dir.join("ids.h")).unwrap();
    assert!(header.contains("typedef int64_t UserId;\ntypedef double Meters;\n"), "{header}");
    assert!(!header.contains("typedef int32_t Cents;"), "{header}");
    assert!(header.contains("IDS_API UserId next(UserId id, Meters *distance);") && header.contains("IDS_API Meters reach(void);"), "{header}");
    assert!(header.contains("IDS_API sg_V4_int doubled(sg_V4_int v);"), "{header}");
    // A field of plain data is written under its distinct type too.
    assert!(header.contains("typedef int32_t Steps;") && header.contains("typedef struct Leg { Steps steps; Meters ends[2]; } Leg;"), "{header}");
    if !cfg!(windows) {
        write(&dir, "use.c", "#include <stdio.h>\n#include \"ids.h\"\n\nint main(void) {\n    Meters m = 1.0;\n    UserId id = next(41, &m);\n    sg_V4_int v = doubled((sg_V4_int){ 1, 2, 3, 4 });\n    Leg leg = { 7, { 1.0, 2.0 } };\n    printf(\"%lld %g %d %d %d\\n\", (long long)id, reach(), v[0], v[3], walked(leg));\n    return 0;\n}\n");
        let mut cc = Command::new(sg::cc::compiler().unwrap());
        cc.args(["-I.", "use.c", "libids.a", "-lm", "-pthread", "-o", "use"]).current_dir(&dir);
        let built = cc.finished();
        assert!(built.status.success(), "{}", text(&built.stderr));
        assert_eq!(ran(&Command::new(dir.join("use")).current_dir(&dir).finished()).1, "42 2.5 2 8 7\n");
    }
}

/// A parameter named as a word the headers of Windows make one, `far`, `near` and `pascal`
/// (macros of nothing), is written in the header with `_` after it, as one named as a word of C
/// is (choice 2796); in the C SG writes the parameters have names of their own.
#[test]
fn a_header_renames_a_parameter_named_as_a_word_of_windows() {
    let dir = work("a_header_renames_a_parameter_named_as_a_word_of_windows");
    write(&dir, "clip.sg", "export double span(double near, double far, int long) {\n    return far - near + (double)long\n}\n");
    if !has_compiler() {
        return;
    }
    let (code, _, err) = ran(&sg(&dir, &["build", "clip.sg", "--library"]));
    assert_eq!((code, err.as_str()), (0, ""));
    let header = std::fs::read_to_string(dir.join("clip.h")).unwrap();
    assert!(header.contains("CLIP_API double span(double near_, double far_, int32_t long_);"), "{header}");
}

/// A header says `extern "C"` to C++, so a parameter named as a word of C++, or of C23, is
/// written with `_` after it too: the header is read as C, as C23 and as C++. A field so named is
/// free in a program with no header, whose C gives it a name of its own (choice 4027).
#[test]
fn a_header_renames_a_parameter_named_as_a_word_of_cpp() {
    let dir = work("a_header_renames_a_parameter_named_as_a_word_of_cpp");
    write(&dir, "kit.sg", "export int sum(int class, int template, int nullptr, int alignas) {\n    return class + template + nullptr + alignas\n}\n");
    write(&dir, "plain.sg", "struct Point {\n    int template\n    int friend\n}\nvoid main() {\n    var p = Point { template = 40, friend = 2 }\n    print(p.template + p.friend)\n}\n");
    if !has_compiler() {
        return;
    }
    assert_eq!(ran(&sg(&dir, &["plain.sg"])), (0, "42\n".to_string(), String::new()));
    let (code, _, err) = ran(&sg(&dir, &["build", "kit.sg", "--library"]));
    assert_eq!((code, err.as_str()), (0, ""));
    let header = std::fs::read_to_string(dir.join("kit.h")).unwrap();
    assert!(header.contains("KIT_API int32_t sum(int32_t class_, int32_t template_, int32_t nullptr_, int32_t alignas_);"), "{header}");
    for (file, standard) in [("use.cc", "-std=c++17"), ("use.c", "-std=c11"), ("use.c", "-std=c2x")] {
        write(&dir, file, "#include \"kit.h\"\nint used(void) { return (int)sum(1, 2, 3, 4); }\n");
        let read = Command::new(sg::cc::compiler().unwrap()).args([standard, "-fsyntax-only", "-Wall", "-Werror", file]).current_dir(&dir).finished();
        assert!(read.status.success(), "{standard}: {}", text(&read.stderr));
    }
}

/// The runtime checks UTF-8 in vectors where the processor has them (choices 2421-2426), and one
/// byte at a time where it has not, in a program without an operating system, or with
/// `-DSG_UTF8_SCALAR`: the golden case that breaks text at every place gives the same answers
/// both ways, built with and without `--release`. On x86-64 the vectors are those of SSSE3, which
/// every processor CI runs on has.
#[test]
fn utf8_is_checked_the_same_in_vectors_and_byte_by_byte() {
    if !has_compiler() {
        return;
    }
    let dir = work("utf8_is_checked_the_same_in_vectors_and_byte_by_byte");
    let cases = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("cases");
    std::fs::copy(cases.join("ok_utf8_vectors.sg"), dir.join("vectors.sg")).unwrap();
    let said = std::fs::read_to_string(cases.join("ok_utf8_vectors.out")).unwrap();
    for (stem, words) in [
        ("vector", &["build", "vectors.sg", "-o", "vector", "--release"][..]),
        ("bytes", &["build", "vectors.sg", "-o", "bytes", "--release", "--", "-DSG_UTF8_SCALAR"]),
        ("bytes_debug", &["build", "vectors.sg", "-o", "bytes_debug", "--", "-DSG_UTF8_SCALAR"]),
    ] {
        let (code, _, err) = ran(&sg(&dir, words));
        assert_eq!(code, 0, "{stem}: {err}");
        assert!(err.is_empty() || err.starts_with("warning: -DSG_UTF8_SCALAR: it changes a setting of SG's runtime"), "{stem}: {err}");
        assert_eq!(ran(&Command::new(program(&dir, stem)).output().unwrap()), (0, said.clone(), String::new()), "{stem}");
    }
}

/// A call of C gives what the program printed to C's `stdout` only where it may hold something
/// of this thread (choice 2406): a quiet function's calls of C, and those of a quiet loop, do
/// not; a call of a quiet function gives it once its arguments are computed. What SG and C write
/// keeps its order into a file, and with a `dispose` that prints, every call gives, as before.
#[test]
fn a_call_of_c_gives_the_output_only_where_it_may_be_waiting() {
    if !has_compiler() {
        return;
    }
    let dir = work("a_call_of_c_gives_the_output_only_where_it_may_be_waiting");
    write(&dir, "native.c", "#include <stdio.h>\n#include <stdint.h>\nstatic void say(int32_t n) { printf(\"c%d\\n\", n); }\nstatic int32_t twice(int32_t n) { return n * 2; }\n");
    let externs = "extern \"./native.c\" {\n    void say(int n)\n    int twice(int n)\n}\n\n";
    let functions = "void quiet(int n) {\n    unsafe say(n)\n}\n\nvoid deeper(int n) {\n    quiet(n)\n}\n\nint sum(int n) {\n    var total = 0\n    for i in 0..n {\n        total += unsafe twice(i)\n    }\n    return total\n}\n\nint loud(int n) {\n    print(\"loud\")\n    return n\n}\n\n";
    let main = "void main() {\n    print(\"start\")\n    quiet(1)\n    print(\"between\")\n    deeper(2)\n    quiet(loud(3))\n    for i in 4..6 {\n        unsafe say(i)\n    }\n    for i in 6..8 {\n        print(\"sg\")\n        quiet(i)\n    }\n    print(sum(10))\n}\n";
    write(&dir, "order.sg", &format!("{externs}{functions}{main}"));
    let said = "start\nc1\nbetween\nc2\nloud\nc3\nc4\nc5\nsg\nc6\nsg\nc7\n90\n";
    // A file, so that neither C nor SG writes each line at once as to a terminal.
    let ordered = |stem: &str| {
        let out = std::fs::File::create(dir.join(format!("{stem}.txt"))).unwrap();
        let status = Command::new(program(&dir, stem)).stdout(out).status().unwrap();
        assert!(status.success());
        std::fs::read_to_string(dir.join(format!("{stem}.txt"))).unwrap()
    };
    assert_eq!(ran(&sg(&dir, &["build", "order.sg", "--release"])), (0, String::new(), String::new()));
    assert_eq!(ordered("order"), said);
    // Where the quiet adapter and the doors are used.
    let (code, c, err) = ran(&sg(&dir, &["emit-c", "order.sg", "--release"]));
    assert_eq!(code, 0, "{err}");
    let body = |name: &str| c.split(&format!(" {name} {{\n")).nth(1).and_then(|rest| rest.split("\n}\n").next()).unwrap_or_else(|| panic!("no body of {name}")).to_string();
    assert!(body("f_quiet(int32_t v_n)").contains("sg_xq_say(v_n)"), "{c}");
    assert!(body("f_sum(int32_t v_n)").contains("sg_xq_twice("), "{c}");
    let main_c = body("f_main(void)");
    assert!(main_c.contains("f_quiet_given(") && main_c.contains("f_deeper_given(") && main_c.contains("sg_xq_say(") && !main_c.contains("sg_x_say("), "{main_c}");
    // A `dispose` that prints is called where no call is written: nothing is quiet.
    write(&dir, "disposing.sg", &format!("{externs}struct Noisy : IDisposable {{\n    int n\n\n    void dispose(ref this) {{\n        print(\"gone\")\n    }}\n}}\n\n{functions}{main}"));
    assert_eq!(ran(&sg(&dir, &["build", "disposing.sg", "--release"])), (0, String::new(), String::new()));
    assert_eq!(ordered("disposing"), said);
    let (code, c, err) = ran(&sg(&dir, &["emit-c", "disposing.sg", "--release"]));
    assert_eq!(code, 0, "{err}");
    assert!(!c.contains("sg_xq_say(v_") && !c.contains("_given("), "{c}");
}

/// A `while` that waits in its head and not in its body says so in the C, where the units of a
/// release build read it (choice 4669). One that waits in its body too says nothing, nor does one
/// that waits only in a loop inside it.
#[test]
fn a_loop_that_waits_in_its_head_alone_is_marked_for_the_units() {
    let dir = work("a_loop_that_waits_in_its_head_alone_is_marked_for_the_units");
    let source = "async bool more(int i, int n) {
    return i < n
}

async int takes(int n) {
    var i = 0
    while await more(i, n) { // marked
        i += 1
    }
    return i
}

async int answers(int n) {
    var i = 0
    while await more(i, n) {
        if await more(i, 2) {
            i += 1
        }
        i += 1
    }
    return i
}

async int asks(int n) {
    var i = 0
    while i < n {
        if await more(i, n) {
            i += 1
        }
    }
    return i
}

async int around(int n) {
    var i = 0
    while i < n {
        var j = 0
        while await more(j, n) { // marked
            j += 1
        }
        i += j
    }
    return i
}

async void main() {
    print(await takes(3))
    print(await answers(3))
    print(await asks(3))
    print(await around(3))
}
";
    write(&dir, "p.sg", source);
    assert_eq!(ran(&sg(&dir, &["p.sg"])), (0, "3\n3\n3\n3\n".to_string(), String::new()));
    let (code, c, err) = ran(&sg(&dir, &["emit-c", "p.sg", "--release"]));
    assert_eq!(code, 0, "{err}");
    let (mut line, mut found) = (0, Vec::new());
    for text in c.lines() {
        match text.strip_prefix("#line ") {
            Some(rest) => line = rest.split(' ').next().and_then(|number| number.parse().ok()).unwrap_or_else(|| panic!("{text}")),
            None if text.ends_with(" sg_pulls();") => found.push(line),
            None => {}
        }
    }
    let marked: Vec<usize> = source.lines().enumerate().filter(|(_, text)| text.ends_with("// marked")).map(|(at, _)| at + 1).collect();
    assert_eq!(found, marked, "{c}");
    // A debug build has nothing of it: a debugger would step into it.
    let (code, c, err) = ran(&sg(&dir, &["emit-c", "p.sg"]));
    assert_eq!(code, 0, "{err}");
    assert!(!c.contains(" sg_pulls();"), "{c}");
}

/// A `lock` block may read and write, and holds its lock while it does (choices 3156, 3157):
/// a read whose other end is a task of the same program that needs the lock before it answers
/// waits for ever, interpreted as compiled. Until 8 December 2026 the interpreter let the task
/// into the lock as the read gave the turn away, and the program ended. `tests/waits/` holds the
/// program; once each side has said in a file that it came to its wait, the program has to be
/// still going a moment later.
#[test]
fn a_read_under_a_lock_whose_answer_needs_the_lock_waits() {
    let _ = waits_for_ever("a_read_under_a_lock_whose_answer_needs_the_lock_waits", include_str!("waits/asks_under_a_lock.sg"), std::time::Duration::from_millis(300));
}

/// The value of a static may be found by a read (choice 3162): a read whose other end is a task
/// of the same program that reads the static before it answers waits for ever, interpreted as
/// compiled, and the task that waits for the value sleeps meanwhile. Until 8 December 2026 the
/// interpreter handed the turn back and forth, a quarter of a core for as long as it waited:
/// here 1.5 s of waiting may take 0.1 s of the processor at most, start included (it took 0.36 s).
#[test]
fn a_read_while_a_static_is_found_whose_answer_needs_the_static_waits_asleep() {
    let spent = waits_for_ever("a_read_while_a_static_is_found_whose_answer_needs_the_static_waits_asleep", include_str!("waits/asks_while_found.sg"), std::time::Duration::from_millis(1500));
    for (way, spent) in spent {
        if let Some(spent) = spent {
            assert!(spent < std::time::Duration::from_millis(100), "{way}: {spent:?} of the processor while the tasks waited");
        }
    }
}

/// Two statics, each found through a function value that reads the other, found at once by two
/// tasks: the task that comes second to the value the other finds sees the circle of waits and
/// panics, where both would wait for ever (`tests/waits/statics_in_a_circle.sg`). The order of
/// the interpreter is fixed, and so is its message; in compiled code the threads may come in
/// either order, and one that comes first to both values finds the circle in itself.
#[test]
fn statics_found_in_a_circle_by_two_tasks_panic() {
    let dir = work("statics_found_in_a_circle_by_two_tasks_panic");
    write(&dir, "circle.sg", include_str!("waits/statics_in_a_circle.sg"));
    let second = "panic: the value of `Second` is being found by another task, which waits for `First`, which this task is finding\n  the compiler follows the calls, not a function value, so the circle was found when the program ran\n  --> circle.sg:13:12\n 13 |     return Second + 1\n    |            ^^^^^^\n";
    assert_eq!(ran(&sg(&dir, &["circle.sg"])), (1, String::new(), second.to_string()));
    if !has_compiler() {
        return;
    }
    assert_eq!(ran(&sg(&dir, &["build", "circle.sg"])).0, 0);
    let (code, out, err) = ran(&Command::new(program(&dir, "circle")).current_dir(&dir).stdin(Stdio::null()).finished());
    let circles = ["panic: the value of `Second` is being found by another task, which waits for `First`,", "panic: the value of `First` is being found by another task, which waits for `Second`,", "panic: the value of `First` needs itself"];
    assert!(code == 1 && out.is_empty() && circles.iter().any(|circle| err.starts_with(circle)), "{code} {out}{err}");
}

/// Runs a program of `tests/waits/` interpreted and, with a C compiler, compiled, each in a
/// folder of its own. Once each side has said in a file that it came to its wait (`main.txt`,
/// `serve.txt`), the program has to be still going `moment` later; then it is ended. Gives what
/// each run spent of the processor, where the system says.
fn waits_for_ever(test: &str, source: &str, moment: std::time::Duration) -> Vec<(&'static str, Option<std::time::Duration>)> {
    let dir = work(test);
    write(&dir, "asks.sg", source);
    let mut ways = vec![("interpreted", dir.join("interpreted"), Command::new(env!("CARGO_BIN_EXE_sg")))];
    ways[0].2.arg(dir.join("asks.sg"));
    if has_compiler() {
        assert_eq!(ran(&sg(&dir, &["build", "asks.sg"])).0, 0);
        ways.push(("compiled", dir.join("compiled"), Command::new(program(&dir, "asks"))));
    }
    // Each child is waited for below, by `killed` or by `wait_with_output`.
    #[allow(clippy::zombie_processes)]
    let children: Vec<_> = ways
        .into_iter()
        .map(|(way, folder, mut command)| {
            std::fs::create_dir_all(&folder).unwrap();
            let child = command.current_dir(&folder).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
            (way, folder, child)
        })
        .collect();
    let start = std::time::Instant::now();
    let mut spent = Vec::new();
    for (way, folder, mut child) in children {
        while !(folder.join("main.txt").exists() && folder.join("serve.txt").exists()) && child.try_wait().unwrap().is_none() && start.elapsed() < PROGRAM_LIMIT {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        std::thread::sleep(moment);
        if child.try_wait().unwrap().is_some() {
            let out = child.wait_with_output().unwrap();
            panic!("{way}: the program ended: {}{}", text(&out.stdout), text(&out.stderr));
        }
        let _ = child.kill();
        spent.push((way, killed(child)));
        assert!(folder.join("main.txt").exists() && folder.join("serve.txt").exists(), "{way}: a side never came to its wait");
    }
    spent
}

/// Waits for a child that was killed, and gives what it spent of the processor, its own and
/// the system's for it.
#[cfg(all(unix, target_pointer_width = "64"))]
fn killed(child: std::process::Child) -> Option<std::time::Duration> {
    let (mut usage, mut status) = (Usage::default(), 0);
    // SAFETY: the child is this process's and no one else waits for it; the status and the
    // usage are written into places of this function.
    let ended = unsafe { wait4(child.id() as i32, &mut status, 0, &mut usage) };
    assert_eq!(ended, child.id() as i32, "the child could not be waited for");
    // A time is seconds, then microseconds in the low half of the second word.
    let micros = |seconds: i64, micros: i64| seconds * 1_000_000 + (micros & 0xffff_ffff);
    Some(std::time::Duration::from_micros((micros(usage.times[0], usage.times[1]) + micros(usage.times[2], usage.times[3])) as u64))
}

#[cfg(not(all(unix, target_pointer_width = "64")))]
fn killed(child: std::process::Child) -> Option<std::time::Duration> {
    let _ = child.wait_with_output();
    None
}

/// A program with a `notImplemented()` runs, is tested and is built for debugging, and stops
/// where it reaches one, saying which function is not written (choices 2931, 2932). A build
/// for release refuses it, `emit-c --release` too, and names each one with its file and line,
/// one of a generic function nothing calls among them (choice 2933); nothing is written.
#[test]
fn a_release_build_refuses_what_is_not_written() {
    let dir = work("a_release_build_refuses_what_is_not_written");
    std::fs::create_dir_all(dir.join("shapes")).unwrap();
    write(&dir.join("shapes"), "circle.sg", "public interface IShape {\n    double area(read this)\n}\n\npublic struct Circle : IShape {\n    public double radius\n\n    public double area(read this) {\n        notImplemented()\n    }\n}\n");
    write(&dir, "main.sg", "use shapes\n\nint price(string code) {\n    notImplemented()\n}\n\nT first<T>(read List<T> items) {\n    notImplemented()\n}\n\nvoid main(List<string> args) {\n    print(\"start\")\n    if args.length() > 0 {\n        var circle = Circle { radius = 2.0 }\n        print(circle.area())\n    }\n}\n\ntest \"price\" {\n    assert(price(\"tea\") == 4)\n}\n");
    let slashes = |text: String| text.replace('\\', "/");
    let reached = "panic: not implemented: Circle.area of IShape\n  --> shapes/circle.sg:9:9\n 9 |         notImplemented()\n   |         ^^^^^^^^^^^^^^^^\n";
    assert_eq!(ran(&sg(&dir, &["main.sg"])), (0, "start\n".into(), String::new()));
    let (code, out, err) = ran(&sg(&dir, &["main.sg", "go"]));
    assert_eq!((code, out.as_str(), slashes(err).as_str()), (1, "start\n", reached));
    let (code, out, _) = ran(&sg(&dir, &["test", "main.sg"]));
    assert_eq!((code, out.as_str()), (1, "FAIL  price\npanic: not implemented: price\n  --> main.sg:4:5\n 4 |     notImplemented()\n   |     ^^^^^^^^^^^^^^^^\n1 of 1 test(s) failed\n"));
    if !has_compiler() {
        return;
    }
    let refused = "error: a build for release takes no `notImplemented()`, and the program has 3\n  main.sg:4: price\n  main.sg:8: first\n  shapes/circle.sg:9: Circle.area of IShape\n  --> main.sg:4:5\n 4 |     notImplemented()\n   |     ^^^^^^^^^^^^^^^^\n  hint: write what is not written, or build without `--release` until it is\n";
    for words in [&["build", "--release", "main.sg", "-o", "fast"][..], &["emit-c", "--release", "main.sg"], &["build", "--release", "--test", "main.sg", "-o", "fast"]] {
        let (code, out, err) = ran(&sg(&dir, words));
        assert_eq!((code, out.as_str(), slashes(err).as_str()), (1, "", refused), "{words:?}");
    }
    assert!(!program(&dir, "fast").exists());
    // For debugging it is built, and the program stops as the interpreter does.
    assert_eq!(ran(&sg(&dir, &["build", "main.sg"])), (0, String::new(), String::new()));
    assert_eq!(ran(&Command::new(program(&dir, "main")).finished()), (0, "start\n".into(), String::new()));
    let (code, out, err) = ran(&Command::new(program(&dir, "main")).arg("go").finished());
    assert_eq!((code, out.as_str(), slashes(err).as_str()), (1, "start\n", reached));
    // With one, the error says so in a word.
    write(&dir, "one.sg", "int price(string code) {\n    notImplemented()\n}\n\nvoid main() {\n    print(\"start\")\n}\n");
    let (code, _, err) = ran(&sg(&dir, &["build", "--release", "one.sg"]));
    assert_eq!((code, err.lines().take(2).collect::<Vec<_>>()), (1, vec!["error: a build for release takes no `notImplemented()`, and the program has one", "  one.sg:2: price"]));
}

/// Calls nested past the stack, in `main` and in a task: compiled code has a stack of 1 GB
/// (choice 1821) and says so when it is full, where it ended with a SIGSEGV (choice 1815). The
/// interpreter's bound follows its own stack of 1 GB (choice 1823), where it was 5,000 calls,
/// and its panic says the same.
#[test]
fn a_stack_that_overflows_is_told() {
    if !has_compiler() {
        return;
    }
    let dir = work("a_stack_that_overflows_is_told");
    // `+ 1` after the call, so that it is no tail call a C compiler turns into a loop.
    let down = "int down(int n) {\n    return down(n + 1) + 1\n}\n\n";
    write(&dir, "deep.sg", &format!("{down}void main() {{\n    print(down(0))\n}}\n"));
    write(&dir, "task.sg", &format!("{down}int work() {{\n    return down(0)\n}}\n\nvoid main() {{\n    var task = Task.run(work)\n    print(task.wait())\n}}\n"));
    // A million calls deep fit, where 8 MB held about a hundred thousand.
    write(&dir, "fits.sg", "int sum(int n) {\n    if n == 0 {\n        return 0\n    }\n    return sum(n - 1) + 1\n}\n\nvoid main() {\n    print(sum(1000000))\n}\n");
    for stem in ["deep", "task"] {
        assert_eq!(ran(&sg(&dir, &["build", &format!("{stem}.sg")])).0, 0);
        let (code, out, err) = ran(&Command::new(program(&dir, stem)).output().unwrap());
        assert_eq!((code, out.as_str()), (1, ""), "{stem}: {err}");
        assert!(err.starts_with("panic: stack overflow: calls are nested deeper than the stack of this thread holds"), "{stem}: {err}");
    }
    assert_eq!(ran(&sg(&dir, &["build", "fits.sg"])).0, 0);
    assert_eq!(ran(&Command::new(program(&dir, "fits")).output().unwrap()), (0, "1000000\n".into(), String::new()));
    for stem in ["deep", "task"] {
        let (code, out, err) = ran(&sg(&dir, &[&format!("{stem}.sg")]));
        assert_eq!((code, out.as_str()), (1, ""), "{stem}: {err}");
        assert!(err.starts_with("panic: stack overflow: calls are nested deeper than the stack of this thread holds\n  last called: `down`"), "{stem}: {err}");
    }
    // A hundred thousand calls fit in the interpreter: a call takes it about 2.5 KB of its stack.
    write(&dir, "fits_interpreted.sg", "int sum(int n) {\n    if n == 0 {\n        return 0\n    }\n    return sum(n - 1) + 1\n}\n\nvoid main() {\n    print(sum(100000))\n}\n");
    assert_eq!(ran(&sg(&dir, &["fits_interpreted.sg"])), (0, "100000\n".into(), String::new()));
}

/// What makes `sg build` give `main` a stack of 1 MB in place of 1 GB, after the `--` of its words.
#[cfg(unix)]
const STACK_OF_1_MB: &str = "-DSG_MAIN_STACK=1048576";

/// `ok_json_small_stack` of the module `std.json`, compiled for a stack of 1 MB, reads and writes the
/// deep part of its texts with the list of `Json.parse` and of a value written (choices 1832, 2970),
/// and prints what it prints on 1 GB. That the stack is that small is seen from a recursion a million
/// calls deep, which fits 1 GB.
#[cfg(unix)]
#[test]
fn json_compiled_reads_deep_texts_on_a_small_stack() {
    if !has_compiler() {
        return;
    }
    let dir = work("json_compiled_reads_deep_texts_on_a_small_stack");
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/std/json");
    let source = std::fs::read_to_string(tests.join("ok_json_small_stack.sg")).unwrap();
    let expected = std::fs::read_to_string(tests.join("ok_json_small_stack.out")).unwrap();
    write(&dir, "json.sg", &source);
    write(&dir, "fits.sg", "int sum(int n) {\n    if n == 0 {\n        return 0\n    }\n    return sum(n - 1) + 1\n}\n\nvoid main() {\n    print(sum(1000000))\n}\n");
    let small = |stem: &str| ran(&Command::new(program(&dir, stem)).output().unwrap());
    for release in [false, true] {
        let mut words = vec!["build", "json.sg"];
        if release {
            words.push("--release");
        }
        words.extend(["--", STACK_OF_1_MB]);
        assert_eq!(ran(&sg(&dir, &words)).0, 0);
        assert_eq!(small("json"), (0, expected.clone(), String::new()), "release: {release}");
    }
    assert_eq!(ran(&sg(&dir, &["build", "fits.sg", "--", STACK_OF_1_MB])).0, 0);
    let (code, out, err) = small("fits");
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(err.starts_with("panic: stack overflow"), "{err}");
}

/// A program that reads lists inside lists and objects inside objects, as deep as its first word
/// says, into types that hold themselves, with a `maxDepth` no text reaches.
const DEEP_DECODE: &str = r#"struct Nest : IDecodable {
    List<Nest> inside

    public Result<Nest, DecodeError> decode<D>(ref D from) where D : IDecoder {
        var inside = try List<Nest>.decode(ref from)
        return Ok(Nest { inside = inside })
    }
}

struct Chain : IDecodable {
    Chain*? next = null
}

void tell<T>(Result<T, JsonError> found) {
    match found {
        Ok(_) => print("read")
        Error(e) => {
            match read e.kind {
                TooDeep(_) => print("too deep")
                _ => print($"another error: {e}")
            }
        }
    }
}

void main(List<string> args) {
    nint depth = nint.parse(args[0]) ?? 0
    var options = JsonOptions { maxDepth = 100000000 }
    var lists = string.withCapacity(depth * 2)
    for _ in 0..depth {
        lists.write("[")
    }
    for _ in 0..depth {
        lists.write("]")
    }
    tell(Json.decode<Nest>(lists, options))
    var objects = string.withCapacity(depth * 10)
    for _ in 0..depth {
        objects.write("{\"next\":")
    }
    objects.write("null")
    for _ in 0..depth {
        objects.write("}")
    }
    tell(Json.decode<Chain>(objects, options))
}
"#;

/// A text nested deeper than the stack holds is an error of `Json.decode` and never a crash, also
/// when `maxDepth` allows it (choices 3196 and 3243): the decoder looks at the stack as it goes
/// in. Interpreted, where a level takes more of the stack, 300,000 lists and as many objects;
/// compiled for a stack of 1 MB, 200,000 of each, where 500 are read.
#[test]
fn json_decode_gives_an_error_for_a_text_deeper_than_the_stack() {
    let dir = work("json_decode_gives_an_error_for_a_text_deeper_than_the_stack");
    write(&dir, "deep.sg", DEEP_DECODE);
    let read = (0, "read\nread\n".to_string(), String::new());
    let deep = (0, "too deep\ntoo deep\n".to_string(), String::new());
    assert_eq!(ran(&sg(&dir, &["deep.sg", "500"])), read, "interpreted");
    assert_eq!(ran(&sg(&dir, &["deep.sg", "300000"])), deep, "interpreted");
    #[cfg(unix)]
    if has_compiler() {
        let small = |depth: &str| ran(&Command::new(program(&dir, "deep")).arg(depth).output().unwrap());
        for release in [false, true] {
            let mut words = vec!["build", "deep.sg"];
            if release {
                words.push("--release");
            }
            words.extend(["--", STACK_OF_1_MB]);
            assert_eq!(ran(&sg(&dir, &words)).0, 0);
            assert_eq!(small("500"), read, "release: {release}");
            assert_eq!(small("200000"), deep, "release: {release}");
        }
    }
}

/// A chain of `shared` links (choice 2345) and one of `T*` links are freed in a loop: on a stack
/// of 1 MB, where a call for each link would overflow after some ten thousand, a chain of two
/// million of each is freed, and the program ends as it should.
#[cfg(unix)]
#[test]
fn chains_are_freed_on_a_small_stack() {
    if !has_compiler() {
        return;
    }
    let dir = work("chains_are_freed_on_a_small_stack");
    write(
        &dir,
        "chains.sg",
        "struct Node {\n    int value\n    shared Node? next\n}\n\nstruct Link {\n    int value\n    Link*? next\n}\n\nvoid main() {\n    shared Node? head = null\n    Link*? first = null\n    for i in 0..2000000 {\n        head = new shared Node { value = i, next = head }\n        first = new Link { value = i, next = first }\n    }\n    head = null\n    first = null\n    print(\"freed\")\n}\n",
    );
    for release in [false, true] {
        let mut words = vec!["build", "chains.sg"];
        if release {
            words.push("--release");
        }
        words.extend(["--", STACK_OF_1_MB]);
        assert_eq!(ran(&sg(&dir, &words)).0, 0);
        let run = ran(&Command::new(program(&dir, "chains")).output().unwrap());
        assert_eq!(run, (0, "freed\n".into(), String::new()), "release: {release}");
    }
}

/// A `try` inside a statement is compiled wherever it stands (choice 2340): computed first
/// where all that comes before it reads (choice 1817), and otherwise in its turn, after what
/// comes before it.
#[test]
fn a_try_is_compiled_wherever_it_stands() {
    let dir = work("a_try_is_computed_first_only_after_reads");
    let head = "Result<string, string> word(int x) {\n    return Ok(\"w\")\n}\n\nint mark() {\n    return 1\n}\n\nResult<int, string> fill(ref List<string> given) {\n    var xs = List<string>()\n    var lists = List<List<string>>()\n    var n = 1\n    var s = \"owned\"\n    var m = HashMap<int, string>()\n    print($\"{xs.length()} {lists.length()} {n} {s} {given.length()} {m.length()}\")\n";
    let tail = "    return Ok(0)\n}\n\nvoid main() {\n    var g = List<string>()\n    _ = fill(ref g)\n}\n";
    let cases = [
        ("xs.add(try word(n))", true),
        ("given.add(try word(n))", true),
        ("m.add(7, try word(n))", true),
        // An index may panic, a call does something, a value is moved, `n` is named by the `try`:
        // what comes before is computed first.
        ("lists[0].add(try word(n))", true),
        ("m.add(mark(), try word(n))", true),
        ("lists.add(List<string> { s, try word(n) })", true),
        ("xs.add(try word(n + 0 * (int)xs.length()))", true),
    ];
    for (i, (line, compiled)) in cases.iter().enumerate() {
        let file = format!("case{i}.sg");
        write(&dir, &file, &format!("{head}    {line}\n{tail}"));
        let (code, _, err) = ran(&sg(&dir, &["emit-c", &file]));
        if *compiled {
            assert_eq!((code, err.as_str()), (0, ""), "{line}");
        } else {
            assert_eq!(code, 1, "{line}");
            assert!(err.contains("is not in the C back end yet"), "{line}: {err}");
        }
    }
}

/// `await` on the right of `??` is compiled at the head of a statement (choice 2261), and since
/// choice 2340 inside a larger expression too, in its turn.
#[test]
fn await_on_the_right_of_coalesce_inside_an_expression() {
    let dir = work("await_on_the_right_of_coalesce_inside_an_expression");
    let head = "async int fallback() {\n    await Task.delay(1)\n    return 7\n}\n\nasync void main() {\n    int? cached = null\n";
    write(&dir, "head.sg", &format!("{head}    var n = cached ?? await fallback()\n    print(n)\n}}\n"));
    assert_eq!(ran(&sg(&dir, &["emit-c", "head.sg"])).0, 0);
    // The first part of a larger expression is still where the statement starts.
    write(&dir, "first.sg", &format!("{head}    print((cached ?? await fallback()) + 1)\n}}\n"));
    assert_eq!(ran(&sg(&dir, &["emit-c", "first.sg"])).0, 0);
    write(&dir, "inside.sg", "async string name() {\n    await Task.delay(1)\n    return \"s7\"\n}\n\nasync void main() {\n    string? c = null\n    if (c ?? await name()) == \"s7\" {\n        print(7)\n    }\n}\n");
    let (code, _, err) = ran(&sg(&dir, &["emit-c", "inside.sg"]));
    assert_eq!((code, err.as_str()), (0, ""));
    if has_compiler() {
        assert_eq!(ran(&sg(&dir, &["build", "inside.sg"])).0, 0);
        assert_eq!(ran(&Command::new(program(&dir, "inside")).output().unwrap()), (0, "7\n".into(), String::new()));
    }
}

#[test]
fn builds_a_library() {
    if !has_compiler() {
        return;
    }
    let dir = work("builds_a_library");
    write(&dir, "calc.sg", LIBRARY);
    write(&dir, "hello.sg", HELLO);
    let (static_name, shared_name) = if cfg!(windows) {
        ("calc.lib", "calc.dll")
    } else if cfg!(target_os = "macos") {
        ("libcalc.a", "libcalc.dylib")
    } else {
        ("libcalc.a", "libcalc.so")
    };
    // Each says what it built and how a program links it, and writes the header beside it.
    let (code, out, err) = ran(&sg(&dir, &["build", "calc.sg", "--library"]));
    assert_eq!((code, err.as_str()), (0, ""));
    assert!(out.starts_with(&format!("built {static_name} and calc.h; a program links it with `")), "{out}");
    assert!(dir.join(static_name).exists() && dir.join("calc.h").exists());
    let header = std::fs::read_to_string(dir.join("calc.h")).unwrap();
    assert!(header.contains("add("), "{header}");
    std::fs::remove_file(dir.join("calc.h")).unwrap();
    let (code, out, err) = ran(&sg(&dir, &["build", "calc.sg", "--shared"]));
    assert_eq!((code, err.as_str()), (0, ""));
    assert!(out.starts_with(&format!("built {shared_name}")), "{out}");
    assert!(dir.join(shared_name).exists() && dir.join("calc.h").exists());
    // `-l` is made of the name `-o` gives (choice 2231), and a name `-l` cannot find is linked by
    // its path; a program of C links it as the line says.
    if !cfg!(windows) {
        let ending = if cfg!(target_os = "macos") { "dylib" } else { "so" };
        std::fs::create_dir_all(dir.join("out")).unwrap();
        write(&dir, "main.c", "#include <stdio.h>\n#include \"calc.h\"\n\nint main(void) {\n    printf(\"%d\\n\", add(2, 3));\n    return 0;\n}\n");
        for (file, linked) in [(format!("libscore.{ending}"), "-Lout -lscore".to_string()), (format!("score.{ending}"), format!("out/score.{ending}"))] {
            let (code, out, err) = ran(&sg(&dir, &["build", "calc.sg", "--shared", "-o", &format!("out/{file}")]));
            assert_eq!((code, err.as_str()), (0, ""), "{file}");
            assert!(out.starts_with(&format!("built out/{file} and out/calc.h; a program links it with `{linked}`")), "{out}");
            let mut cc = Command::new(sg::cc::compiler().unwrap());
            cc.args(["-Iout", "main.c", "-o", "linked"]).args(linked.split(' ')).arg(format!("-Wl,-rpath,{}", dir.join("out").display())).current_dir(&dir);
            let built = cc.finished();
            assert!(built.status.success(), "{file}: {}", text(&built.stderr));
            assert_eq!(ran(&Command::new(dir.join("linked")).current_dir(&dir).finished()).1, "5\n", "{file}");
        }
        let (_, out, _) = ran(&sg(&dir, &["build", "calc.sg", "--shared", "-o", &format!("out/score.{ending}")]));
        assert!(out.ends_with(&format!("its path, since `-l` finds only a name like `libname.{ending}`\n")), "{out}");
    }
    // A program of C may link two of them: each shows its `export` functions and nothing else, though both have the
    // same functions of `std` inside.
    if !cfg!(windows) {
        write(&dir, "first.sg", "export int first(int count) {\n    var numbers = List<int>()\n    for i in 0..count {\n        numbers.add(i * i)\n    }\n    return numbers[count - 1]\n}\n");
        write(&dir, "second.sg", "export int second(int count) {\n    var numbers = List<int>()\n    for i in 0..count {\n        numbers.add(i + i)\n    }\n    return numbers[count - 1]\n}\n");
        write(&dir, "both.c", "#include <stdio.h>\n#include \"first.h\"\n#include \"second.h\"\n\nint main(void) {\n    printf(\"%d %d\\n\", first(5), second(5));\n    return 0;\n}\n");
        for level in [&[][..], &["--release"]] {
            for source in ["first.sg", "second.sg"] {
                let (code, _, err) = ran(&sg(&dir, &[&["build", source, "--library"], level].concat()));
                assert_eq!((code, err.as_str()), (0, ""));
            }
            let built = Command::new(sg::cc::compiler().unwrap()).args(["both.c", "-o", "both", "libfirst.a", "libsecond.a", "-lm", "-pthread"]).current_dir(&dir).finished();
            assert!(built.status.success(), "{level:?}: {}", text(&built.stderr));
            assert_eq!(ran(&Command::new(dir.join("both")).finished()).1, "16 8\n", "{level:?}");
        }
        // A panic in a group of tasks unwinds in the second as in the first.
        for name in ["first", "second"] {
            let library = "struct Held : IDisposable {\n    string name\n\n    void dispose(ref this) {\n        print($\"{this.name} is let go\")\n    }\n}\n\n\
                 async void falls() {\n    var held = Held { name = \"NAME\".clone() }\n    await Task.delay(1)\n    var numbers = List<int> { 1 }\n    print(numbers[held.name.length()])\n}\n\n\
                 async void group() {\n    var group = TaskGroup()\n    group.add(falls())\n    await group.whenAll()\n}\n\n\
                 export int NAME(int count) {\n    var task = group()\n    task.wait()\n    return count\n}\n";
            write(&dir, &format!("{name}.sg"), &library.replace("NAME", name));
        }
        for level in [&[][..], &["--release"]] {
            for source in ["first.sg", "second.sg"] {
                let (code, _, err) = ran(&sg(&dir, &[&["build", source, "--library"], level].concat()));
                assert_eq!((code, err.as_str()), (0, ""));
            }
            let built = Command::new(sg::cc::compiler().unwrap()).args(["both.c", "-o", "both", "libfirst.a", "libsecond.a", "-lm", "-pthread"]).current_dir(&dir).finished();
            assert!(built.status.success(), "{level:?}: {}", text(&built.stderr));
            // `printf` of C has its line for the end, and SG's own come out as they are written, or then too.
            let (_, out, err) = ran(&Command::new(dir.join("both")).finished());
            let mut lines: Vec<&str> = out.lines().collect();
            lines.sort_unstable();
            assert_eq!(lines, ["5 5", "first is let go", "second is let go"], "{level:?}: {err}");
        }
    }
    // A library has no `main`.
    let (code, _, err) = ran(&sg(&dir, &["build", "hello.sg", "--library"]));
    assert_eq!(code, 1);
    assert!(err.starts_with("error: a library has no `main`"), "{err}");
}

/// A static library has all in it that it calls, the C files of `std` too, and shows what C may call and nothing else: its `export`
/// functions and those of its own C files (choice 862). A program of C links two that sign and seal, whatever they are built with:
/// in units or in one text, for a debugger or not, with the sanitizers, whose own functions the program brings.
#[test]
fn two_libraries_that_sign_live_in_one_program() {
    if !has_compiler() {
        return;
    }
    let dir = work("two_libraries_that_sign_live_in_one_program");
    for name in ["first", "second"] {
        let library = "extern \"./NAME.c\" {\n    int NAME_doubled(int number)\n}\n\n\
             // A signature, half of a secret to share, and a text sealed by each cipher.\n\
             export int NAME(int number) {\n    var secret = byte[32]\n    secret[0] = (byte)number\n    secret[31] = 1\n    var nonce = byte[12]\n\
             \x20   if PrivateKey.ecdsaP256(secret) is not Ok(key) { return -1 }\n    if key.sign(Signature.EcdsaP256Sha256, secret) is not Ok(signed) { return -2 }\n\
             \x20   var half = X25519(secret).publicValue()\n    var (one, other) = (byte[48], byte[48])\n\
             \x20   ChaCha20Poly1305(secret).seal(nonce, secret, half, ref one)\n    Aes256Gcm(secret).seal(nonce, secret, half, ref other)\n\
             \x20   return signed.length() > 60 && one[..] != other[..] ? unsafe NAME_doubled(number) : -3\n}\n";
        write(&dir, &format!("{name}.sg"), &library.replace("NAME", name));
        write(&dir, &format!("{name}.c"), &format!("int {name}_doubled(int number) {{ return number * 2; }}\n"));
    }
    write(&dir, "both.c", "#include <stdio.h>\n#include \"first.h\"\n#include \"second.h\"\n\nint first_doubled(int number);\n\nint main(void) {\n    printf(\"%d %d %d\\n\", first(3), second(4), first_doubled(5));\n    return 0;\n}\n");
    let watched = "-fsanitize=address,undefined";
    let builds: [&[&str]; 5] = [&[], &["--release"], &["--", "-fstack-usage"], &["--", watched], &["--release", "--", watched]];
    // A C compiler may have come without the functions of its sanitizers, as Clang does on Debian.
    write(&dir, "nothing.c", "int main(void) { return 0; }\n");
    let watches = || Command::new(sg::cc::compiler().unwrap()).args(["nothing.c", watched, "-o", "nothing"]).current_dir(&dir).finished().status.success();
    for flags in &builds[..if cfg!(windows) { 2 } else if watches() { 5 } else { 3 }] {
        let mut link = Command::new(sg::cc::compiler().unwrap());
        // On Windows the header of a library says it is a DLL until the program says it is not.
        link.args(["-DFIRST_STATIC", "-DSECOND_STATIC", "both.c", "-o", "both.exe"]).args(flags.iter().filter(|flag| **flag == watched)).current_dir(&dir);
        for name in ["first", "second"] {
            let (code, out, err) = ran(&sg(&dir, &[&["build", &format!("{name}.sg"), "--library"], *flags].concat()));
            assert_eq!((code, err.as_str()), (0, ""), "{flags:?}");
            // What it says a program links it with.
            let given: Vec<&str> = out.split('`').nth(1).unwrap().split(' ').collect();
            link.args(&given);
            if cfg!(windows) {
                continue;
            }
            let shown = Command::new("nm").args(["-g", if cfg!(target_os = "macos") { "-U" } else { "--defined-only" }, given[0]]).current_dir(&dir).finished();
            let shown = text(&shown.stdout);
            // What the compiler itself writes for each object stays: a name that starts with `_` or has a `.`.
            let names = shown.lines().filter_map(|line| line.split_whitespace().nth(2)).map(|name| name.strip_prefix('_').unwrap_or(name));
            let mut names: Vec<&str> = names.filter(|name| !name.starts_with('_') && !name.contains('.')).collect();
            names.sort_unstable();
            assert_eq!(names, [name.to_string(), format!("{name}_doubled")], "{flags:?}");
        }
        let built = link.finished();
        assert!(built.status.success(), "{flags:?}: {}", text(&built.stderr));
        let (code, out, err) = ran(&Command::new(dir.join("both.exe")).finished());
        assert_eq!((code, out.trim_end(), err.as_str()), (0, "6 8 10", ""), "{flags:?}");
    }
}

#[test]
fn builds_for_a_machine_without_a_system() {
    if !has_compiler() {
        return;
    }
    let dir = work("builds_for_a_machine_without_a_system");
    write(&dir, "board.sg", "export long start() {\n    return 42\n}\n\nvoid onPanic(read string message) {\n}\n");
    write(&dir, "hello.sg", HELLO);
    let (code, out, err) = ran(&sg(&dir, &["build", "board.sg", "--freestanding"]));
    assert_eq!((code, err.as_str()), (0, ""));
    assert!(out.starts_with("built board.o for a machine without an operating system"), "{out}");
    assert!(dir.join("board.o").exists());
    // Flags after `--` go to the C compiler as they are.
    assert_eq!(ran(&sg(&dir, &["build", "board.sg", "--freestanding", "-o", "small.o", "--", "-Os"])).0, 0);
    assert!(dir.join("small.o").exists());
    let (code, _, err) = ran(&sg(&dir, &["build", "hello.sg", "--freestanding"]));
    assert_eq!(code, 1);
    assert!(err.starts_with("error: a program without an operating system has no `main`"), "{err}");
}

/// Whether an ELF program asks for a loader (`PT_INTERP`), and how many libraries it names
/// (`DT_NEEDED`): of a static program neither.
#[cfg(target_os = "linux")]
fn loader_and_libraries(file: &Path) -> (bool, usize) {
    let elf = std::fs::read(file).unwrap();
    assert_eq!(&elf[..5], b"\x7fELF\x02", "a 64-bit ELF file");
    let at = |offset: usize, width: usize| elf[offset..offset + width].iter().rev().fold(0u64, |value, &byte| value << 8 | u64::from(byte)) as usize;
    let (table, size, count) = (at(0x20, 8), at(0x36, 2), at(0x38, 2));
    let (mut loader, mut needed) = (false, 0);
    for header in (0..count).map(|number| table + number * size) {
        match at(header, 4) {
            3 => loader = true,
            2 => {
                let (start, length) = (at(header + 0x08, 8), at(header + 0x20, 8));
                needed += (start..start + length).step_by(16).take_while(|&entry| at(entry, 8) != 0).filter(|&entry| at(entry, 8) == 1).count();
            }
            _ => {}
        }
    }
    (loader, needed)
}

/// `sg build --static` (choices 1927 to 1931 and 1942): on Linux a program that holds musl, asks
/// for no loader, names no library and runs, in a debug and in a release build, and that of its
/// tests; a panic under a `TaskGroup` is unwound in it. On macOS it is refused, where every program
/// links the system's C library. On Windows it is what every program is.
#[test]
fn builds_a_static_program() {
    if !has_compiler() {
        return;
    }
    let dir = work("builds_a_static_program");
    write(&dir, "hello.sg", HELLO);
    write(&dir, "checked.sg", "void main() {\n    print(\"main\")\n}\n\ntest \"adds\" {\n    assert(1 + 1 == 2)\n}\n");
    if cfg!(target_os = "macos") {
        let (code, out, err) = ran(&sg(&dir, &["build", "hello.sg", "--static"]));
        assert_eq!((code, out.as_str()), (2, ""), "{err}");
        assert!(err.starts_with("error: --static: on macOS every program links the system's C library (libSystem), which there is no archive of\n"), "{err}");
        assert!(!dir.join("hello").exists());
        return;
    }
    if let Err(why) = sg::cc::compiler_of(true) {
        eprintln!("`sg build --static` is not tested: {why}");
        return;
    }
    for (file, words, prints) in [("hello.sg", &["--static"][..], "hello\n"), ("hello.sg", &["--static", "--release"], "hello\n"), ("checked.sg", &["--static", "--test"], "1 test(s) passed\n")] {
        let words: Vec<&str> = ["build", file, "-o", "made"].iter().chain(words).copied().collect();
        assert_eq!(ran(&sg(&dir, &words)), (0, String::new(), String::new()), "{words:?}");
        let (code, out, err) = ran(&Command::new(program(&dir, "made")).stdin(Stdio::null()).finished());
        assert!(code == 0 && out.contains(prints), "{words:?}: {code} {out}{err}");
        #[cfg(target_os = "linux")]
        assert_eq!(loader_and_libraries(&program(&dir, "made")), (false, 0), "{words:?}");
    }
    #[cfg(target_os = "linux")]
    {
        assert_eq!(ran(&sg(&dir, &["build", "hello.sg", "-o", "usual"])).0, 0);
        let (loader, needed) = loader_and_libraries(&program(&dir, "usual"));
        assert!(loader && needed > 0, "{loader} {needed}");
    }
}

/// What a static program cannot be built with on Linux is told, and nothing is built: a library of
/// an `extern` block of which there is no archive, at that block (choice 1930), and a C compiler
/// that links glibc (4608). One that does not know `-static-pie`, as the `musl-gcc` that musl
/// itself installs, makes a static program all the same (4607).
#[cfg(target_os = "linux")]
#[test]
fn a_static_program_holds_what_it_needs() {
    if let Err(why) = sg::cc::compiler_of(true) {
        eprintln!("`sg build --static` is not tested: {why}");
        return;
    }
    let dir = work("a_static_program_holds_what_it_needs");
    write(&dir, "only.c", "int onlyShared(void) { return 7; }\n");
    let shared = Command::new(sg::cc::compiler().unwrap()).args(["-shared", "-fPIC", "-o", "libonlyshared.so", "only.c"]).current_dir(&dir).stdin(Stdio::null()).finished();
    assert!(shared.status.success(), "{}", text(&shared.stderr));
    write(&dir, "only.sg", "extern \"onlyshared\" {\n    int onlyShared()\n}\n\nvoid main() {\n    print(unsafe onlyShared())\n}\n");
    assert_eq!(ran(&sg(&dir, &["build", "only.sg", "-L", "."])).0, 0);
    let (code, out, err) = ran(&sg(&dir, &["build", "only.sg", "-L", ".", "--static", "-o", "made"]));
    assert_eq!((code, out.as_str()), (1, ""), "{err}");
    assert!(err.contains("error: a static program holds the library `onlyshared` itself, and no archive of it (`libonlyshared.a`) that goes into one was found\n") && err.contains("--> only.sg:1:1\n"), "{err}");
    assert!(!dir.join("made").exists());
    // Its archive, made by the compiler of the static program.
    let musl = sg::cc::compiler_of(true).unwrap();
    let object = Command::new(&musl).args(["-fPIE", "-c", "-o", "only.o", "only.c"]).current_dir(&dir).stdin(Stdio::null()).finished();
    assert!(object.status.success(), "{}", text(&object.stderr));
    assert!(sg::cc::archive(&dir.join("libonlyshared.a"), &[dir.join("only.o")]).status().unwrap().success());
    assert_eq!(ran(&sg(&dir, &["build", "only.sg", "-L", ".", "--static", "-o", "made"])), (0, String::new(), String::new()));
    assert_eq!(loader_and_libraries(&program(&dir, "made")), (false, 0));
    assert_eq!(ran(&Command::new(program(&dir, "made")).stdin(Stdio::null()).finished()).1, "7\n");
    let with = |compiler: &Path, words: &[&str]| ran(&Command::new(env!("CARGO_BIN_EXE_sg")).args(words).env("CC", compiler).current_dir(&dir).stdin(Stdio::null()).finished());
    write(&dir, "hello.sg", HELLO);
    let glibc = Command::new("cc").args(["-dM", "-E", "-include", "features.h", "-x", "c", "/dev/null"]).stdin(Stdio::null()).finished();
    if text(&glibc.stdout).contains("#define __GLIBC__ ") {
        let (code, out, err) = with(Path::new("cc"), &["build", "hello.sg", "--static"]);
        assert_eq!((code, out.as_str()), (1, ""), "{err}");
        assert!(err.starts_with("error: --static: `CC` names `cc`, which links glibc, and a static program holds musl\n"), "{err}");
    }
    let older = format!("#!/bin/sh\nfor word do\n    shift\n    [ \"$word\" = -static-pie ] || set -- \"$@\" \"$word\"\ndone\nexec {musl} \"$@\"\n");
    write(&dir, "older", &older);
    std::fs::set_permissions(dir.join("older"), std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    for level in [&[][..], &["--release"]] {
        let words: Vec<&str> = ["build", "hello.sg", "--static", "-o", "older-made"].iter().chain(level).copied().collect();
        assert_eq!(with(&dir.join("older"), &words), (0, String::new(), String::new()), "{words:?}");
        assert_eq!(loader_and_libraries(&program(&dir, "older-made")), (false, 0), "{words:?}");
        assert_eq!(ran(&Command::new(program(&dir, "older-made")).stdin(Stdio::null()).finished()).1, "hello\n");
    }
}

/// A program started by a program has only 0, 1 and 2 open, whatever was handed to the one that
/// starts it: with glibc 2.34 the spawn closes the others; with a C library that cannot (musl,
/// glibc before 2.34) they are marked close-on-exec first (choice 1932). Built as usual, and where
/// musl is installed as a static program, which asks the second way.
#[cfg(target_os = "linux")]
#[test]
fn a_started_program_gets_no_other_descriptor() {
    if !has_compiler() {
        return;
    }
    let dir = work("a_started_program_gets_no_other_descriptor");
    write(&dir, "fds.sg", "Result<void, ProcessError> main() {\n    var ls = Command(\"ls\")\n    ls.args(List<string> { \"/proc/self/fd\" })\n    print(try ls.output())\n    return Ok()\n}\n");
    assert_eq!(ran(&sg(&dir, &["build", "fds.sg", "-o", "glibc"])), (0, String::new(), String::new()));
    let mut programs = vec!["glibc"];
    if sg::cc::compiler_of(true).is_ok() {
        assert_eq!(ran(&sg(&dir, &["build", "fds.sg", "--static", "-o", "musl"])), (0, String::new(), String::new()));
        programs.push("musl");
    } else {
        eprintln!("no C compiler that links musl: a C library without closefrom is not asked");
    }
    for program in programs {
        // Descriptor 7 is open, not close-on-exec, when the program starts.
        let run = format!("exec 7</dev/null; exec ./{program}");
        let (code, out, err) = ran(&Command::new("sh").args(["-c", &run]).current_dir(&dir).stdin(Stdio::null()).finished());
        assert_eq!((code, err.as_str()), (0, ""), "{program}");
        // `ls` reads the folder through one of its own (3).
        let open: Vec<&str> = out.lines().collect();
        assert!(open.starts_with(&["0", "1", "2"]) && !open.contains(&"7"), "{program}: {open:?}");
    }
}

/// The flags of C after `--` (choices 1935-1939): given to every build after sg's own; some said
/// on every build with a warning; what sg owns refused, 2, before anything is compiled; one the C
/// compiler does not take named. They change nothing of what SG checks: a debug build with `-O3`
/// still stops on an overflow, and a release build with `-O0` still wraps.
#[test]
fn builds_with_flags_of_c() {
    if !has_compiler() {
        return;
    }
    let dir = work("builds_with_flags_of_c");
    write(&dir, "hello.sg", HELLO);
    write(&dir, "calc.sg", LIBRARY);
    write(&dir, "checked.sg", "void main() {\n    print(\"main\")\n}\n\ntest \"adds\" {\n    assert(1 + 1 == 2)\n}\n");
    write(&dir, "wraps.sg", "void main() {\n    byte level = 250\n    for _ in 0..10 {\n        level += 1\n    }\n    print(level)\n}\n");
    for words in [
        &["build", "hello.sg", "-o", "fast", "--", "-O3", "-g"][..],
        &["build", "checked.sg", "--test", "-o", "tests", "--", "-O1"],
        &["build", "calc.sg", "--library", "--", "-O3"],
        &["build", "calc.sg", "--shared", "--", "-O1"],
    ] {
        let (code, _, err) = ran(&sg(&dir, words));
        assert_eq!((code, err.as_str()), (0, ""), "{words:?}");
    }
    assert_eq!(ran(&Command::new(program(&dir, "fast")).stdin(Stdio::null()).finished()).1, "hello\n");
    assert_eq!(ran(&Command::new(program(&dir, "tests")).stdin(Stdio::null()).finished()).0, 0);
    // Said on every build, one line each, and built.
    for _ in 0..2 {
        let (code, _, err) = ran(&sg(&dir, &["build", "hello.sg", "-o", "warned", "--", "-ffast-math", "-DSG_THREAD_STACK=((size_t)8<<20)"]));
        assert_eq!(code, 0, "{err}");
        let said: Vec<&str> = err.lines().filter(|line| line.starts_with("warning: -")).collect();
        assert_eq!(said.len(), 2, "{err}");
        assert!(said[0].starts_with("warning: -ffast-math: fractional results may differ from the interpreter's and between machines"), "{err}");
        assert!(said[1].starts_with("warning: -DSG_THREAD_STACK=((size_t)8<<20): it changes a setting of SG's runtime"), "{err}");
        // Clang's warning at each `NAN` and `INFINITY` of the runtime is not said too (choice 2235).
        assert!(!err.contains("nan-infinity-disabled"), "{err}");
    }
    write(&dir, "nan.sg", "void main() {\n    double x = double.NaN\n    print(x.isNaN())\n    print(double.Infinity > 1.0)\n}\n");
    let (code, _, err) = ran(&sg(&dir, &["build", "nan.sg", "--", "-ffast-math"]));
    assert_eq!(code, 0, "{err}");
    assert!(!err.contains("nan-infinity-disabled"), "{err}");
    // Refused before anything is compiled.
    for flag in ["-o", "-c", "-std=c99", "-shared", "-m32", "-funsigned-char", "--target=x86_64-linux-gnu"] {
        let (code, out, err) = ran(&sg(&dir, &["build", "hello.sg", "-o", "refused", "--", flag, "x"]));
        assert_eq!((code, out.as_str()), (2, ""), "{flag}: {err}");
        assert!(err.starts_with(&format!("error: {flag} in the C flags: ")), "{flag}: {err}");
        assert!(!program(&dir, "refused").exists(), "{flag}");
    }
    let (code, _, err) = ran(&sg(&dir, &["build", "hello.sg", "-o", "unknown", "--", "-fno-such-flag-of-c"]));
    assert_eq!(code, 1, "{err}");
    assert!(err.ends_with("error: the C compiler did not build the program with the C flags given after `--`: -fno-such-flag-of-c\n"), "{err}");
    // SG's checks are the build's, not the C compiler's (1939).
    assert_eq!(ran(&sg(&dir, &["build", "wraps.sg", "-o", "checked", "--", "-O3"])).0, 0);
    let (code, _, err) = ran(&Command::new(program(&dir, "checked")).stdin(Stdio::null()).finished());
    assert!(code != 0 && err.starts_with("panic: overflow: 255 + 1 does not fit in byte"), "{code} {err}");
    assert_eq!(ran(&sg(&dir, &["build", "wraps.sg", "--release", "-o", "wrapped", "--", "-O0"])).0, 0);
    assert_eq!(ran(&Command::new(program(&dir, "wrapped")).stdin(Stdio::null()).finished()), (0, "4\n".to_string(), String::new()));
}

/// Command lines that are not one of the usages: 2, with the usage, and nothing built.
#[test]
fn refuses_what_is_not_a_usage() {
    let dir = work("refuses_what_is_not_a_usage");
    write(&dir, "hello.sg", HELLO);
    let refused: &[&[&str]] = &[
        &["build"],
        &["build", "hello.sg", "--test", "--library"],
        &["build", "hello.sg", "--shared", "--freestanding"],
        &["build", "hello.sg", "--target", "riscv32-unknown-none-elf"],
        // `emit-c` compiles nothing (1935).
        &["emit-c", "hello.sg", "--", "-O3"],
        &["build", "hello.sg", "--relase"],
        &["build", "hello.sg", "other.sg"],
        // A third program, and a flag twice (1326).
        &["build", "hello.sg", "other.sg", "third.sg"],
        &["build", "hello.sg", "-o", "a", "-o", "b"],
        &["build", "hello.sg", "--release", "--release"],
        // `--static` is of a program that is built, or that of its tests (1931).
        &["build", "hello.sg", "--static", "--static"],
        &["build", "hello.sg", "--library", "--static"],
        &["build", "hello.sg", "--static", "--shared"],
        &["build", "hello.sg", "--freestanding", "--static"],
        &["emit-c", "hello.sg", "--static"],
        &["build", "hello.sg", "--test", "--test"],
        &["build", "hello.sg", "--freestanding", "--target", "a", "--target", "b"],
        &["test", "--compiled", "--compiled"],
        &["test", "--compiled", "hello.sg", "--compiled"],
        // A flag with nothing after it (1327).
        &["build", "hello.sg", "-o"],
        &["build", "hello.sg", "--target"],
        &["build", "hello.sg", "--freestanding", "--target"],
        // `-o` is not `emit-c`'s (1328).
        &["emit-c", "hello.sg", "-o", "hello.c"],
        &["emit-c"],
        &["test", "--compiled"],
    ];
    for words in refused {
        let (code, out, err) = ran(&sg(&dir, words));
        assert_eq!((code, out.as_str()), (2, ""), "{words:?}: {err}");
        assert!(err.starts_with("usage: sg "), "{words:?}: {err}");
    }
    let mut left: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned()).collect();
    left.sort();
    assert_eq!(left, ["hello.sg"]);
}

/// An output into a folder that is not there is told before anything is compiled, as a program
/// that cannot be read is: 2 (1329).
#[test]
fn refuses_an_output_folder_that_is_not_there() {
    let dir = work("refuses_an_output_folder_that_is_not_there");
    write(&dir, "hello.sg", HELLO);
    write(&dir, "calc.sg", LIBRARY);
    write(&dir, "file", "");
    let nowhere = Path::new("nowhere").join("hello").display().to_string();
    let in_a_file = Path::new("file").join("hello").display().to_string();
    for (words, folder) in [
        (vec!["build", "hello.sg", "-o", &nowhere], "nowhere"),
        (vec!["build", "hello.sg", "-o", &in_a_file], "file"),
        (vec!["build", "calc.sg", "--library", "-o", &nowhere], "nowhere"),
        (vec!["build", "hello.sg", "--test", "-o", &nowhere], "nowhere"),
    ] {
        let target = words.last().unwrap().to_string();
        assert_eq!(ran(&sg(&dir, &words)), (2, String::new(), format!("error: cannot write {target}: there is no folder {folder}\n")), "{words:?}");
    }
    let mut left: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned()).collect();
    left.sort();
    assert_eq!(left, ["calc.sg", "file", "hello.sg"]);
}

/// An output that is a folder is told before anything is compiled too: the program of a folder
/// built from the folder above it is named as the folder by default (1398, as Go tells it).
#[test]
fn refuses_an_output_that_is_a_folder() {
    let dir = work("refuses_an_output_that_is_a_folder");
    write(&dir, "hello.sg", HELLO);
    let shop = dir.join("shop");
    std::fs::create_dir_all(&shop).unwrap();
    write(&shop, "main.sg", HELLO);
    // On Windows the program is `shop.exe`, which is not the folder.
    if !cfg!(windows) {
        assert_eq!(ran(&sg(&dir, &["build", "shop"])), (2, String::new(), "error: `shop` is a folder; name the program with -o\n".into()));
        assert_eq!(ran(&sg(&dir, &["build", "shop", "--test"])), (2, String::new(), "error: `shop` is a folder; name the program with -o\n".into()));
    }
    let folder = sg::cc::program_file("out");
    std::fs::create_dir_all(dir.join(&folder)).unwrap();
    assert_eq!(ran(&sg(&dir, &["build", "hello.sg", "-o", "out"])), (2, String::new(), format!("error: cannot write {folder}: it is a folder\n")));
    assert_eq!(std::fs::read_dir(dir.join(&folder)).unwrap().count(), 0);
}

/// A program given as a file in the current folder names the files of its modules as it is
/// named, `stock/product.sg` and not `./stock/product.sg` (1401).
#[test]
fn names_module_files_as_the_main_file_is() {
    let dir = work("names_module_files_as_the_main_file_is");
    write(&dir, "main.sg", "use stock\n\nvoid main() {\n    print(stock.count())\n}\n");
    let stock = dir.join("stock");
    std::fs::create_dir_all(&stock).unwrap();
    write(&stock, "product.sg", "public int count() {\n    return nope\n}\n");
    let place = Path::new("stock").join("product.sg").display().to_string();
    for main in ["main.sg", "./main.sg"] {
        let (code, _, err) = ran(&sg(&dir, &[main]));
        let shown = if main.starts_with("./") { Path::new(".").join(&place).display().to_string() } else { place.clone() };
        assert_eq!(code, 1);
        assert!(err.contains(&format!("--> {shown}:2:12\n")), "{main}: {err}");
    }
}

/// The C of `emit-c` into an output closed before the end ends the tool as it ends a program
/// (1399, 1330): no message.
#[test]
fn emits_c_into_an_output_closed_early() {
    use std::io::BufRead;
    let dir = work("emits_c_into_an_output_closed_early");
    write(&dir, "hello.sg", HELLO);
    // The C is larger than what a pipe holds, so that its writing meets the closed end.
    let mut child = Command::new(env!("CARGO_BIN_EXE_sg")).args(["emit-c", "hello.sg"]).current_dir(&dir).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let mut first = String::new();
    std::io::BufReader::new(child.stdout.take().unwrap()).read_line(&mut first).unwrap();
    assert!(first.starts_with('#'), "{first}");
    let out = child.wait_with_output().unwrap();
    assert_eq!(text(&out.stderr), "");
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        assert_eq!((out.status.code(), out.status.signal()), (None, Some(13)));
    }
    #[cfg(windows)]
    assert_eq!(out.status.code(), Some(0));
}

/// The long way of a sum of two `decimal`s is kept out of the short one, which the C compiler then puts
/// into the loop that adds (choice 4383): the emitter knows it by its name, which this holds it to.
#[test]
fn the_long_way_of_a_sum_is_kept_apart() {
    let dir = work("the_long_way_of_a_sum");
    write(&dir, "sum.sg", "void main() {\n    decimal total = 0\n    for i in 0..3 {\n        total += i\n    }\n    print(total)\n}\n");
    let (code, out, err) = ran(&sg(&dir, &["emit-c", "sum.sg", "--release"]));
    assert_eq!((code, err.as_str()), (0, ""));
    let head = |line: &&str| line.contains(" f_3std_anySum(") && line.ends_with(';') && line.starts_with("static ");
    assert_eq!(out.lines().filter(head).map(|line| line.starts_with("static __attribute__((noinline)) ")).collect::<Vec<_>>(), [true]);
}

#[test]
fn emits_c() {
    let dir = work("emits_c");
    write(&dir, "hello.sg", HELLO);
    write(&dir, "wrong.sg", WRONG);
    write(&dir, "tests.sg", TESTS);
    write(&dir, "calc.sg", LIBRARY);
    // The C goes to the output, and nothing is written.
    for words in [&["emit-c", "hello.sg"][..], &["emit-c", "hello.sg", "--release"][..], &["emit-c", "tests.sg", "--test"][..], &["emit-c", "calc.sg", "--library"][..]] {
        let (code, out, err) = ran(&sg(&dir, words));
        assert_eq!((code, err.as_str()), (0, ""), "{words:?}");
        assert!(out.starts_with('#') && out.contains("#include"), "{words:?}");
    }
    let (code, out, err) = ran(&sg(&dir, &["emit-c", "wrong.sg"]));
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(err.starts_with("error: there is no variable named `nope`"), "{err}");
    let mut left: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned()).collect();
    left.sort();
    assert_eq!(left, ["calc.sg", "hello.sg", "tests.sg", "wrong.sg"]);
}

/// A cast to a type that holds every value of the one it is given has nothing to check, so a
/// debug build writes it as the cast of C it is in a release build: `(long)count` of an `int`
/// called the test of a range that no value could fail. Every pair of the twelve integer types
/// is cast here, each in a function of its own, and the C of each is read: a call of the test
/// where a value may not fit, and none where every value does. What fits is told here from the
/// values themselves and not from the widths: `nint` and `nuint` are 64 bits wide in the C that
/// is written, and C's `long` is 32 or 64 bits wide by the machine, so it is taken at its widest
/// where it is cast and at its narrowest where it is cast to. Then the program is run with the
/// least and the greatest value of each type, interpreted and compiled both ways.
#[test]
fn a_cast_that_every_value_fits_checks_nothing() {
    let dir = work("a_cast_that_every_value_fits_checks_nothing");
    // The name, whether it has a sign, its bits at the widest and at the narrowest.
    let types: [(&str, bool, u32, u32); 12] = [
        ("sbyte", true, 8, 8),
        ("byte", false, 8, 8),
        ("short", true, 16, 16),
        ("ushort", false, 16, 16),
        ("int", true, 32, 32),
        ("uint", false, 32, 32),
        ("long", true, 64, 64),
        ("ulong", false, 64, 64),
        ("nint", true, 64, 64),
        ("nuint", false, 64, 64),
        ("CLong", true, 64, 32),
        ("CULong", false, 64, 32),
    ];
    let ends = |signed: bool, bits: u32| -> (i128, i128) {
        match signed {
            true => (-(1i128 << (bits - 1)), (1i128 << (bits - 1)) - 1),
            false => (0, (1i128 << bits) - 1),
        }
    };
    let (mut functions, mut calls, mut said, mut pairs) = (String::new(), String::new(), String::new(), Vec::new());
    for (from, from_signed, widest, narrowest) in types {
        for (to, to_signed, _, room) in types {
            let (given, held) = (ends(from_signed, widest), ends(to_signed, room));
            let fits = from == to || (held.0 <= given.0 && given.1 <= held.1);
            let at = pairs.len();
            functions.push_str(&format!("{to} cast{at}({from} v) {{\n    return ({to})v\n}}\n\n"));
            // The ends of the type on every machine where every value fits, and a value every
            // type holds where one may not.
            let (least, greatest) = ends(from_signed, narrowest);
            for value in if fits { vec![least, greatest] } else { vec![1] } {
                calls.push_str(&format!("    print(cast{at}({value}))\n"));
                said.push_str(&format!("{value}\n"));
            }
            pairs.push((from, to, fits));
        }
    }
    write(&dir, "casts.sg", &format!("{functions}void main() {{\n{calls}}}\n"));
    assert_eq!(ran(&sg(&dir, &["casts.sg"])), (0, said.clone(), String::new()));
    let bodies = |words: &[&str]| -> Vec<String> {
        let (code, c, err) = ran(&sg(&dir, words));
        assert_eq!((code, err.as_str()), (0, ""), "{words:?}");
        let body = |at: usize| {
            let found = c.split(&format!(" f_cast{at}(")).skip(1).find_map(|rest| {
                let (line, after) = rest.split_once('\n')?;
                line.ends_with('{').then(|| after.split("\n}\n").next().unwrap_or(after).to_string())
            });
            found.unwrap_or_else(|| panic!("no body of cast{at}"))
        };
        (0..pairs.len()).map(body).collect()
    };
    let (debug, release) = (bodies(&["emit-c", "casts.sg"]), bodies(&["emit-c", "casts.sg", "--release"]));
    for (at, (from, to, fits)) in pairs.iter().enumerate() {
        assert_eq!(debug[at].contains("sg_cast_"), !fits, "({to})v of a `{from}`: {}", debug[at]);
        assert!(debug[at].contains("return ") && !release[at].contains("sg_cast_"), "({to})v of a `{from}`: {}", release[at]);
        // With nothing to check, the two builds write the same cast.
        if *fits {
            let line = |body: &str| body.lines().find(|line| line.contains("return ")).map(str::to_string);
            assert_eq!(line(&debug[at]), line(&release[at]), "({to})v of a `{from}`");
        }
    }
    // Some of each kind, so that a table that went wrong does not pass by agreeing with itself.
    let fits = |from: &str, to: &str| pairs.iter().find(|pair| (pair.0, pair.1) == (from, to)).expect("every pair is cast").2;
    for (from, to) in [("int", "long"), ("long", "nint"), ("nint", "long"), ("uint", "long"), ("byte", "short"), ("int", "nint"), ("int", "CLong"), ("CLong", "long"), ("CULong", "ulong"), ("ushort", "CULong")] {
        assert!(fits(from, to), "({to})v of a `{from}`");
    }
    for (from, to) in [("long", "int"), ("int", "uint"), ("uint", "int"), ("ulong", "long"), ("nint", "nuint"), ("long", "CLong"), ("CLong", "int"), ("CULong", "CLong"), ("uint", "CLong"), ("CLong", "CULong")] {
        assert!(!fits(from, to), "({to})v of a `{from}`");
    }
    for words in [&["build", "casts.sg"][..], &["build", "casts.sg", "--release"]] {
        assert_eq!(ran(&sg(&dir, words)), (0, String::new(), String::new()), "{words:?}");
        let out = Command::new(program(&dir, "casts")).output().unwrap();
        assert_eq!(ran(&out), (0, said.clone(), String::new()), "{words:?}");
    }
}

/// `sg` with these words, in `dir`, with `tmp` as the temporary folder.
fn sg_in(dir: &Path, tmp: &Path, words: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_sg")).args(words).current_dir(dir).env("TMPDIR", tmp).env("TMP", tmp).env("TEMP", tmp).stdin(Stdio::null()).finished()
}

/// What is in a folder, by name.
fn names_in(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir).unwrap().map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

/// The files a build makes on the way (the C, the object of a library, the program of compiled
/// tests) are in a folder of the temporary folder that only this user opens, made new each time,
/// and gone at the end (choice 1333): nothing another user put there at a name that could be
/// guessed is written through or run.
#[test]
fn keeps_its_temporary_files_to_itself() {
    if !has_compiler() {
        return;
    }
    let dir = work("keeps_its_temporary_files_to_itself");
    let tmp = dir.join("tmp");
    std::fs::create_dir_all(&tmp).unwrap();
    write(&dir, "hello.sg", HELLO);
    write(&dir, "tests.sg", TESTS);
    write(&dir, "calc.sg", LIBRARY);
    for words in [&["build", "hello.sg"][..], &["build", "calc.sg", "--library"][..], &["build", "calc.sg", "--shared"][..], &["test", "tests.sg", "--compiled"][..]] {
        let (code, _, err) = ran(&sg_in(&dir, &tmp, words));
        assert_eq!((code, err.as_str()), (0, ""), "{words:?}");
        assert_eq!(names_in(&tmp), Vec::<String>::new(), "{words:?}");
    }
    // What another user plants at the names of the process (`exec` keeps the number of the
    // shell): a link to a file of the user, and a file where a folder would be made.
    #[cfg(unix)]
    {
        let precious = write(&dir, "precious.txt", "precious\n");
        let planted = |words: &str| {
            let script = format!("ln -s \"$0\" \"$TMPDIR/sg-$$.c\"; ln -s \"$0\" \"$TMPDIR/sg-test-$$\"; : > \"$TMPDIR/sg-$$\"; exec \"$1\" {words}");
            Command::new("sh").arg("-c").arg(script).arg(&precious).arg(env!("CARGO_BIN_EXE_sg")).current_dir(&dir).env("TMPDIR", &tmp).stdin(Stdio::null()).finished()
        };
        for words in ["build hello.sg -o planted", "build calc.sg --library", "test tests.sg --compiled"] {
            let (code, _, err) = ran(&planted(words));
            assert_eq!((code, err.as_str()), (0, ""), "{words}");
            assert_eq!(std::fs::read_to_string(&precious).unwrap(), "precious\n", "{words}");
            for name in names_in(&tmp) {
                std::fs::remove_file(tmp.join(name)).unwrap();
            }
        }
    }
}

/// A name the linker is given whole (choice 1339): a comma in the name of a library is part of
/// its name, not the start of another option of the linker (`-map` would write a file).
#[test]
fn a_comma_in_a_name_goes_to_the_linker_whole() {
    if !has_compiler() {
        return;
    }
    let dir = work("a_comma_in_a_name_goes_to_the_linker_whole");
    write(&dir, "v,-map,PLANTED.sg", LIBRARY);
    let (code, out, err) = ran(&sg(&dir, &["build", "v,-map,PLANTED.sg", "--shared"]));
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    let shared = if cfg!(windows) {
        "v,-map,PLANTED.dll"
    } else if cfg!(target_os = "macos") {
        "libv,-map,PLANTED.dylib"
    } else {
        "libv,-map,PLANTED.so"
    };
    assert!(dir.join(shared).exists(), "{:?}", names_in(&dir));
    assert!(!dir.join("PLANTED").exists() && !dir.join("PLANTED.dylib").exists() && !dir.join("PLANTED.dll.lib").exists(), "{:?}", names_in(&dir));
    if cfg!(windows) {
        assert!(dir.join("v,-map,PLANTED.dll.lib").exists(), "{:?}", names_in(&dir));
    }
    // The name a program that links it looks for it by.
    if cfg!(target_os = "macos") {
        if let Ok(told) = Command::new("otool").arg("-D").arg(dir.join(shared)).output() {
            assert!(text(&told.stdout).contains("@rpath/libv,-map,PLANTED.dylib"), "{}", text(&told.stdout));
        }
    }
}

/// A file a program takes in, by `embed` or as a C file, lies in the folder of the file that
/// names it or below it, also where a link leads (choice 1339): a module of someone else's does
/// not read a file of the machine it is built on into the program.
#[cfg(unix)]
#[test]
fn takes_in_no_file_from_outside_its_folder() {
    let dir = work("takes_in_no_file_from_outside_its_folder");
    write(&dir, "secret.txt", "SECRET\n");
    write(&dir, "secret.c", "static int f(void) { return 1; }\n");
    let project = dir.join("project");
    std::fs::create_dir_all(project.join("data")).unwrap();
    std::os::unix::fs::symlink("../secret.txt", project.join("token.txt")).unwrap();
    std::os::unix::fs::symlink("../../secret.txt", project.join("data/token.txt")).unwrap();
    std::os::unix::fs::symlink("../secret.c", project.join("native.c")).unwrap();
    write(&project, "inside.txt", "inside\n");
    std::os::unix::fs::symlink("inside.txt", project.join("also.txt")).unwrap();
    for (name, program) in [
        ("token.sg", "const byte[] Token = embed(\"token.txt\")\n\nvoid main() {\n    print(Token.length())\n}\n"),
        ("deeper.sg", "const byte[] Token = embed(\"data/token.txt\")\n\nvoid main() {\n    print(Token.length())\n}\n"),
        ("native.sg", "extern \"./native.c\" {\n    int f()\n}\n\nvoid main() {\n    print(unsafe f())\n}\n"),
    ] {
        write(&project, name, program);
        let (code, out, err) = ran(&sg(&project, &[name]));
        assert_eq!((code, out.as_str()), (1, ""), "{name}: {err}");
        assert!(err.contains("lies outside the folder of this file") && err.contains("secret."), "{name}: {err}");
    }
    // A link that stays inside is taken.
    write(&project, "also.sg", "const byte[] Also = embed(\"also.txt\")\n\nvoid main() {\n    print(Also.length())\n}\n");
    let (code, out, err) = ran(&sg(&project, &["also.sg"]));
    assert_eq!((code, out.as_str(), err.as_str()), (0, "7\n", ""));
}

/// The files of a program are read beside one another (choice 4623), and each const of `embed` holds the bytes of the file it
/// names, whichever file of the program it is written in.
#[test]
fn each_file_of_a_program_embeds_its_own() {
    let dir = work("each_file_of_a_program_embeds_its_own");
    std::fs::create_dir_all(dir.join("stock")).unwrap();
    for (name, text) in [("one.txt", "1"), ("two.txt", "22"), ("three.txt", "333"), ("stock/one.txt", "4444"), ("stock/two.txt", "55555")] {
        write(&dir, name, text);
    }
    write(&dir, "a.sg", "const byte[] One = embed(\"one.txt\")\nconst byte[] Two = embed(\"two.txt\")\n");
    write(&dir, "main.sg", "use stock\n\nconst byte[] Three = embed(\"three.txt\")\n\nvoid main() {\n    print($\"{One.length()} {Two.length()} {Three.length()} {stock.first()} {stock.second()}\")\n}\n");
    write(&dir, "stock/first.sg", "const byte[] One = embed(\"one.txt\")\n\npublic nint first() {\n    return One.length()\n}\n");
    write(&dir, "stock/second.sg", "const byte[] Two = embed(\"two.txt\")\n\npublic nint second() {\n    return Two.length()\n}\n");
    assert_eq!(ran(&sg(&dir, &["."])), (0, "1 2 3 4 5\n".into(), String::new()));
}

/// What `sg emit-c` gives with the bodies read by this many threads, `SG_CHECK_THREADS` (choice 4627).
fn emitted(dir: &Path, program: &str, threads: &str) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_sg")).args(["emit-c", program]).env("SG_CHECK_THREADS", threads).current_dir(dir).stdin(Stdio::null()).finished();
    ran(&out)
}

/// The C of a program and what is said of it are the same however many threads read its bodies
/// ahead of their turn, and in whatever order they come to them (choice 4627): the programs with
/// generic functions, templates and lambdas, whose copies and numbers follow from one another, and
/// a large one with most of `std`.
#[test]
fn the_threads_that_check_a_program_change_nothing() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let named = ["generic", "template", "lambda", "iter", "encod", "union", "interface", "found_result"];
    let mut programs: Vec<String> = std::fs::read_dir(root.join("tests/cases"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.ends_with(".sg") && named.iter().any(|part| name.contains(part)))
        .collect();
    programs.sort();
    // One in eight of them, the errors among them as many as they are.
    let mut programs: Vec<String> = programs.into_iter().step_by(8).map(|name| format!("tests/cases/{name}")).collect();
    assert!(programs.len() > 40, "{programs:?}");
    programs.push("../trials/server/web/sg".into());
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                while let Some(program) = programs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    let alone = emitted(root, program, "1");
                    for threads in ["2", "4", "4,7", "8,1234"] {
                        assert!(emitted(root, program, threads) == alone, "{program} differs with {threads} threads");
                    }
                }
            });
        }
    });
}

/// A copy of a generic type with a mistake keeps its other methods from being read, which a thread
/// may have read already, with types of their own: the message is the one without threads.
#[test]
fn a_copy_with_a_mistake_is_told_as_without_threads() {
    let dir = work("a_copy_with_a_mistake_is_told_as_without_threads");
    let mut text = String::from("struct Thing {\n    int size\n}\n\nstruct Bag<T> {\n    List<T> items = List<T>()\n\n");
    for at in 0..20 {
        text.push_str(&format!("    public nint count{at}(read this) {{\n        var made = Pair{at}<T, int> {{ }}\n        return this.items.length() + made.left.length()\n    }}\n\n"));
    }
    text.push_str("    public bool boxed(read this) {\n        T*? none = null\n        return none is null\n    }\n}\n\n");
    for at in 0..20 {
        text.push_str(&format!("struct Pair{at}<A, B> {{\n    List<A> left = List<A>()\n    List<B> right = List<B>()\n}}\n\n"));
    }
    text.push_str("void main() {\n    var bag = Bag<shared Thing> { }\n");
    for at in 0..20 {
        text.push_str(&format!("    print(bag.count{at}())\n"));
        if at == 10 {
            text.push_str("    print(bag.boxed())\n");
        }
    }
    text.push_str("}\n");
    write(&dir, "bag.sg", &text);
    let alone = emitted(&dir, "bag.sg", "1");
    assert!(alone.0 == 1 && alone.2.contains("cannot be written with"), "{alone:?}");
    for threads in ["2", "4", "8", "4,1", "4,2", "4,3", "8,4"] {
        assert_eq!(emitted(&dir, "bag.sg", threads), alone, "{threads} threads");
    }
}

/// The threads that read bodies have as much stack as the one that reads them alone: an
/// expression nested as deep as the parser takes is read by each.
#[test]
fn a_thread_reads_a_body_as_deep_as_the_first_does() {
    let dir = work("a_thread_reads_a_body_as_deep_as_the_first_does");
    let deep = format!("{}1{}", "(1 + ".repeat(450), ")".repeat(450));
    let mut text: String = (0..30).map(|at| format!("int deep{at}() {{\n    return {deep}\n}}\n\n")).collect();
    text.push_str("void main() {\n    print(");
    text.push_str(&(0..30).map(|at| format!("deep{at}()")).collect::<Vec<_>>().join(" + "));
    text.push_str(")\n}\n");
    write(&dir, "deep.sg", &text);
    let alone = emitted(&dir, "deep.sg", "1");
    assert_eq!((alone.0, alone.2.as_str()), (0, ""));
    for threads in ["4", "8,5"] {
        assert!(emitted(&dir, "deep.sg", threads) == alone, "{threads} threads");
    }
}

/// A const of `embed` declared as a `string` is told to keep the bytes and read them as text
/// where they are used (#45), and the hint is a program that runs.
#[test]
fn embed_into_a_string_is_hinted() {
    let dir = work("embed_into_a_string_is_hinted");
    write(&dir, "motd.txt", "welcome\n");
    write(&dir, "main.sg", "const string Motd = embed(\"motd.txt\")\n\nvoid main() {\n    print(Motd)\n}\n");
    let (code, out, err) = ran(&sg(&dir, &["main.sg"]));
    assert_eq!((code, out.as_str()), (1, ""), "{err}");
    assert!(err.starts_with("error: expected `string`, found `byte[8]`"), "{err}");
    assert!(err.contains("hint: keep the bytes, `const byte[] Motd = embed(...)`, and read them as text where they are used: `string.fromUtf8(Motd)`"), "{err}");
    write(&dir, "main.sg", "const byte[] Motd = embed(\"motd.txt\")\n\nvoid main() {\n    print(string.fromUtf8(Motd) ?? \"\")\n}\n");
    let (code, out, err) = ran(&sg(&dir, &["main.sg"]));
    assert_eq!((code, out.as_str(), err.as_str()), (0, "welcome\n\n", ""));
}

/// A function whose values no thread's stack holds is refused by `sg build` on every machine
/// (choice 1346): it could not run, and the C compiler of Windows on Arm fails on a frame above
/// 256 MB. Two variables that each fit count together; the interpreter keeps them on its heap.
#[test]
fn refuses_a_frame_no_stack_holds() {
    if !has_compiler() {
        return;
    }
    let dir = work("refuses_a_frame_no_stack_holds");
    write(&dir, "big.sg", "void main() {\n    var first = byte[150000000]\n    var second = byte[150000000]\n    print(first[0] + second[0])\n}\n");
    let (code, out, err) = ran(&sg(&dir, &["build", "big.sg"]));
    assert_eq!((code, out.as_str()), (1, ""), "{err}");
    assert!(err.starts_with("error: the values of `main` may take more than 256 MB of its stack"), "{err}");
    assert!(!program(&dir, "big").exists());
    // Under the bound it is built.
    write(&dir, "fits.sg", "void main() {\n    var data = byte[100000000]\n    print(data[0])\n}\n");
    let (code, _, err) = ran(&sg(&dir, &["build", "fits.sg"]));
    assert_eq!((code, err.as_str()), (0, ""));
}

/// A program that reads its command line with `parseOrExit` (choice 1429; the package `commandline`
/// since 2287), interpreted and compiled:
/// the help and the version go to the output with 0, an error to the standard error with 2 and a line
/// that names `--help`, and a command line that reads runs the program.
#[test]
fn a_command_line_read_or_exit() {
    const GIFCROP: &str = "void main(List<string> args) {\n    var cl = CommandLine(\"gifcrop\", \"Crops GIF images.\")\n    cl.flag(\"verbose\", 'v', \"Print each step\")\n    cl.option(\"output\", 'o', \"FILE\", \"Where to write\")\n    cl.positional(\"input\", \"The GIF to read\")\n    cl.version(\"1.2.0\")\n    var a = cl.parseOrExit(args)\n    print($\"{a.positional(\"input\")} -> {a.option(\"output\") ?? \"out.gif\"}, verbose {a.flag(\"verbose\")}\")\n}\n";
    const HELP: &str = "Crops GIF images.\n\nUsage: gifcrop [options] <input>\n\nArguments:\n  <input>              The GIF to read\n\nOptions:\n  -v, --verbose        Print each step\n  -o, --output FILE    Where to write\n  -h, --help           Print this help\n      --version        Print the version\n";
    let dir = work("a_command_line_read_or_exit");
    write(&dir, "gifcrop.sg", GIFCROP);
    let mut ways: Vec<(Vec<String>, &str)> = vec![(vec![env!("CARGO_BIN_EXE_sg").into(), "gifcrop.sg".into()], "interpreted")];
    if has_compiler() {
        assert_eq!(ran(&sg(&dir, &["build", "gifcrop.sg"])), (0, String::new(), String::new()));
        ways.push((vec![program(&dir, "gifcrop").to_string_lossy().into_owned()], "compiled"));
    }
    for (command, way) in ways {
        let run = |words: &[&str]| {
            ran(&Command::new(&command[0]).args(&command[1..]).args(words).current_dir(&dir).stdin(Stdio::null()).finished())
        };
        assert_eq!(run(&["--help"]), (0, HELP.into(), String::new()), "{way}");
        assert_eq!(run(&["in.gif", "-h"]), (0, HELP.into(), String::new()), "{way}");
        assert_eq!(run(&["--version"]), (0, "gifcrop 1.2.0\n".into(), String::new()), "{way}");
        assert_eq!(run(&["-vo", "small.gif", "in.gif"]), (0, "in.gif -> small.gif, verbose true\n".into(), String::new()), "{way}");
        assert_eq!(run(&["in.gif"]), (0, "in.gif -> out.gif, verbose false\n".into(), String::new()), "{way}");
        let tried = "Try 'gifcrop --help'.\n";
        assert_eq!(run(&[]), (2, String::new(), format!("gifcrop: missing <input>\n{tried}")), "{way}");
        assert_eq!(run(&["--verbos", "in.gif"]), (2, String::new(), format!("gifcrop: unknown option '--verbos' (did you mean '--verbose'?)\n{tried}")), "{way}");
        assert_eq!(run(&["in.gif", "-o"]), (2, String::new(), format!("gifcrop: option '-o' needs a value\n{tried}")), "{way}");
        assert_eq!(run(&["in.gif", "more.gif"]), (2, String::new(), format!("gifcrop: unexpected argument 'more.gif'\n{tried}")), "{way}");
    }
}

/// Every parsing case of JSONTestSuite (`tests/std/json/json-suite`, choice 1442), read by `Json.parse`
/// interpreted and compiled: each `y_` read, each `n_` refused, each `i_` as SG's rules decide. Each
/// is read by a `JsonReader` and passed over by the decoder of JSON too (choice 3232), which take
/// and refuse the same.
#[test]
fn a_json_suite() {
    let suite = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/std/json/json-suite");
    let cases = suite.join("test_parsing").to_string_lossy().into_owned();
    let check = suite.join("check.sg").to_string_lossy().into_owned();
    let dir = work("a_json_suite");
    let expected = (0, "318 of 318 files as expected\n".to_string(), String::new());
    assert_eq!(ran(&sg(&dir, &[&check, &cases])), expected, "interpreted");
    if has_compiler() {
        let out = program(&dir, "check").to_string_lossy().into_owned();
        assert_eq!(ran(&sg(&dir, &["build", &check, "-o", &out])), (0, String::new(), String::new()));
        let run = Command::new(&out).arg(&cases).current_dir(&dir).stdin(Stdio::null()).finished();
        assert_eq!(ran(&run), expected, "compiled");
    }
}

/// The time of a reading of JSON follows the length of its input, whatever the input holds (choice
/// 3243): `tests/std/json/time/reading.sg` makes each of its texts at one length and at eight times
/// it (a number of two million digits, a string of escapes, a name of two megabytes, members the
/// type does not have, one name over and over, a union known by its last member inside a hundred
/// unions known the same way, arrays to the depth allowed, a hundred errors at the end of a long
/// text) and reads both, into a type and into a `JsonValue`; and from a stream that gives a
/// thousand bytes at a read, one long value and very many values, each read and each an error
/// placed in the stream (choice 3241); and in place (choice 3298), texts lent where they lie and
/// texts and bytes written over, read and after an error. No long text takes more than 32 times
/// its short one: a reading that took the square of the length would take 64. A case past the limit
/// is measured again, twice, and held to its best: the machine runs other tests meanwhile.
#[test]
fn json_reads_in_the_time_of_its_length() {
    if !has_compiler() {
        return;
    }
    // Each case and how its readings end: `read`, or `value` for a text that is no value of the type.
    const CASES: &[(&str, &str)] = &[
        ("fraction", "read"),
        ("fraction-value", "read"),
        ("whole", "value"),
        ("whole-double", "value"),
        ("whole-value", "value"),
        ("escapes", "read"),
        ("escapes-value", "read"),
        ("name", "read"),
        ("name-refused", "value"),
        ("name-value", "read"),
        ("name-escaped", "read"),
        ("name-escaped-value", "read"),
        ("members", "read"),
        ("members-refused", "value"),
        ("members-value", "read"),
        ("members-map", "read"),
        ("same-member", "value"),
        ("same-member-value", "value"),
        ("same-member-map", "value"),
        ("tag-last", "read"),
        ("tags-last-nested", "read"),
        ("tags-last-deeper", "read"),
        ("deep-value", "read"),
        ("deep-passed", "read"),
        ("deep-inside-value", "read"),
        ("errors-at-end", "value"),
        ("strings-value", "read"),
        ("strings", "read"),
        ("stream-one", "read"),
        ("stream-first", "read"),
        ("stream-items", "read"),
        ("stream-items-wrong", "value"),
        ("stream-lines", "read"),
        ("stream-lines-wrong", "value"),
        ("in-place-strings", "read"),
        ("in-place-escaped", "read"),
        ("in-place-escapes", "read"),
        ("in-place-bytes", "read"),
        ("in-place-long-bytes", "read"),
        ("in-place-wrong", "value"),
        ("in-place-bytes-wrong", "value"),
        ("in-place-not-json", "text"),
    ];
    const TIMES: f64 = 32.0;
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/std/json/time/reading.sg").to_string_lossy().into_owned();
    let dir = work("json_reads_in_the_time_of_its_length");
    let out = program(&dir, "reading").to_string_lossy().into_owned();
    assert_eq!(ran(&sg(&dir, &["build", "--release", &source, "-o", &out])), (0, String::new(), String::new()));
    // The least a long text took over its short one, in the runs so far.
    let mut least = vec![f64::MAX; CASES.len()];
    let mut last = String::new();
    for _ in 0..3 {
        let run = Command::new(&out).arg("250000").current_dir(&dir).stdin(Stdio::null()).finished();
        let (code, written, errors) = ran(&run);
        assert_eq!((code, errors.as_str()), (0, ""), "{written}");
        let lines: Vec<&str> = written.lines().collect();
        assert_eq!(lines.len(), CASES.len(), "{written}");
        for (at, (line, (name, end))) in lines.iter().zip(CASES).enumerate() {
            let words: Vec<&str> = line.split(' ').collect();
            assert_eq!(words.len(), 7, "{line}");
            assert_eq!((words[0], words[3], words[6]), (*name, *end, *end), "{line}");
            let short: f64 = words[2].parse().unwrap();
            let long: f64 = words[5].parse().unwrap();
            least[at] = least[at].min(long / short.max(1.0));
        }
        last = written;
        if least.iter().all(|times| *times <= TIMES) {
            return;
        }
    }
    let slow: Vec<String> = CASES.iter().zip(&least).filter(|(_, times)| **times > TIMES).map(|((name, _), times)| format!("{name}: {times:.1} times")).collect();
    panic!("a text eight times as long takes more than {TIMES} times as long to read: {}\n{last}", slow.join(", "));
}

/// RE2's search tests (`tests/std/regex/regex-suite`, choice 1468), run by `Regex` interpreted and
/// compiled: the leftmost match and the match of the whole text, with the groups.
#[test]
fn a_regex_suite() {
    let suite = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/std/regex/regex-suite");
    let cases = suite.join("re2-search.txt").to_string_lossy().into_owned();
    let check = suite.join("check.sg").to_string_lossy().into_owned();
    let dir = work("a_regex_suite");
    let expected = (0, "1772 of 1888 cases tried, 116 left out; 0 wrong\n".to_string(), String::new());
    assert_eq!(ran(&sg(&dir, &[&check, &cases])), expected, "interpreted");
    if has_compiler() {
        let out = program(&dir, "check").to_string_lossy().into_owned();
        assert_eq!(ran(&sg(&dir, &["build", &check, "-o", &out])), (0, String::new(), String::new()));
        let run = Command::new(&out).arg(&cases).current_dir(&dir).stdin(Stdio::null()).finished();
        assert_eq!(ran(&run), expected, "compiled");
    }
}

/// Unicode's normalization tests (`tests/std/unicode/normalization-suite`, choice 1614), run by
/// `Unicode.normalize(text, form)` and `Unicode.isNormalized(text, form)` of the package `unicode`
/// (choice 2290): compiled, every line and every other code point; interpreted, the lines (the
/// interpreter runs the same SG, and takes a minute over the million other code points).
#[test]
fn a_normalization_suite() {
    let suite = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/std/unicode/normalization-suite");
    let cases = suite.join("NormalizationTest.txt").to_string_lossy().into_owned();
    let check = suite.join("check.sg").to_string_lossy().into_owned();
    let dir = work("a_normalization_suite");
    let expected = (0, "20034 lines and 1094978 other code points tried; 0 wrong\n".to_string(), String::new());
    let lines = (0, "20034 lines and 0 other code points tried; 0 wrong\n".to_string(), String::new());
    assert_eq!(ran(&sg(&dir, &[&check, &cases, "lines"])), lines, "interpreted");
    if has_compiler() {
        let out = program(&dir, "check").to_string_lossy().into_owned();
        assert_eq!(ran(&sg(&dir, &["build", &check, "-o", &out])), (0, String::new(), String::new()));
        let run = Command::new(&out).arg(&cases).current_dir(&dir).stdin(Stdio::null()).finished();
        assert_eq!(ran(&run), expected, "compiled");
    }
}

/// The archives of `tests/std/compression/zip-suite` (choice 1512): Go's `archive/zip/testdata`, archives made wrong
/// on purpose by `make.py`, and archives of Python and Info-ZIP, read by `ZipReader` interpreted
/// and compiled; what it prints is `expected.txt`.
#[test]
fn a_zip_suite() {
    let suite = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/std/compression/zip-suite");
    let check = suite.join("check.sg").to_string_lossy().into_owned();
    let folder = suite.to_string_lossy().into_owned();
    let expected = std::fs::read_to_string(suite.join("expected.txt")).unwrap();
    let dir = work("a_zip_suite");
    assert_eq!(ran(&sg(&dir, &[&check, &folder])), (0, expected.clone(), String::new()), "interpreted");
    if has_compiler() {
        let out = program(&dir, "check").to_string_lossy().into_owned();
        assert_eq!(ran(&sg(&dir, &["build", &check, "-o", &out])), (0, String::new(), String::new()));
        let run = Command::new(&out).arg(&folder).current_dir(&dir).stdin(Stdio::null()).finished();
        assert_eq!(ran(&run), (0, expected, String::new()), "compiled");
    }
}

const LOGS: &str = "static Logger Shop = Log.of(\"shop.orders\")\n\nvoid main() {\n    print(Log.level())\n    Log.debug($\"debug\")\n    Log.warn($\"warn\")\n    Shop.debug($\"shop debug\")\n    Shop.info($\"shop info\")\n}\n";

/// The lines of standard error with the time of each left out: what follows `Z `.
fn log_lines(err: &str) -> Vec<String> {
    err.lines().map(|line| line.split_once("Z ").map_or(line, |(_, rest)| rest).to_string()).collect()
}

/// `SG_LOG` sets the level a program starts at, in any case; empty is not set; a part
/// `category=level` gives a category and those under it a level, the longest name deciding
/// (choice 3996); a part that names no level is told in a line of `Log`'s own, escaped, and passed
/// over (choice 1449). The same interpreted and compiled.
#[test]
fn log_level_from_the_environment() {
    let dir = work("log_level_from_the_environment");
    write(&dir, "logs.sg", LOGS);
    let mut ways = vec![vec![env!("CARGO_BIN_EXE_sg").to_string(), "logs.sg".to_string()]];
    if has_compiler() {
        assert_eq!(ran(&sg(&dir, &["build", "logs.sg"])).0, 0);
        ways.push(vec![program(&dir, "logs").to_string_lossy().into_owned()]);
    }
    let bad = |part: &str| format!("WARN  SG_LOG has \"{part}\", which is neither a level (trace, debug, info, warn, error, off) nor a category and its level (std.http=warn); it is passed over");
    let lines = |lines: &[&str]| lines.iter().map(|line| line.to_string()).collect::<Vec<_>>();
    let all = ["DEBUG debug", "WARN  warn", "DEBUG shop.orders: shop debug", "INFO  shop.orders: shop info"];
    let cases: [(Option<&str>, &str, Vec<String>); 12] = [
        (None, "Info", lines(&["WARN  warn", "INFO  shop.orders: shop info"])),
        (Some("debug"), "Debug", lines(&all)),
        (Some("DeBuG"), "Debug", lines(&all)),
        (Some("off"), "Off", vec![]),
        (Some(""), "Info", lines(&["WARN  warn", "INFO  shop.orders: shop info"])),
        (Some("verbose"), "Info", vec![bad("verbose"), "WARN  warn".into(), "INFO  shop.orders: shop info".into()]),
        (
            Some("x\n2026-11-19T20:15:03.123Z INFO  forged"),
            "Info",
            vec![bad("x\\n2026-11-19T20:15:03.123Z INFO  forged"), "WARN  warn".into(), "INFO  shop.orders: shop info".into()],
        ),
        (Some("warn,shop=debug"), "Warn", lines(&["WARN  warn", "DEBUG shop.orders: shop debug", "INFO  shop.orders: shop info"])),
        (Some("shop.orders=off"), "Info", lines(&["WARN  warn"])),
        (Some("debug,shop=warn,shop.orders=info"), "Debug", lines(&["DEBUG debug", "WARN  warn", "INFO  shop.orders: shop info"])),
        (Some(" info , shopping=debug,shop.orders.x=trace,"), "Info", lines(&["WARN  warn", "INFO  shop.orders: shop info"])),
        (Some("shop=loud,=debug,debug"), "Debug", vec![bad("shop=loud"), bad("=debug"), "DEBUG debug".into(), "WARN  warn".into(), "DEBUG shop.orders: shop debug".into(), "INFO  shop.orders: shop info".into()]),
    ];
    for way in &ways {
        for (value, level, lines) in &cases {
            let mut command = Command::new(&way[0]);
            command.args(&way[1..]).current_dir(&dir).stdin(Stdio::null());
            match value {
                Some(value) => command.env("SG_LOG", value),
                None => command.env_remove("SG_LOG"),
            };
            let (code, out, err) = ran(&command.output().unwrap());
            assert_eq!((code, out, log_lines(&err)), (0, format!("{level}\n"), lines.clone()), "{way:?} with SG_LOG={value:?}");
        }
    }
}

/// A program that logs into the file its first word names, reads a line of its input, logs two
/// lines more, then logs into the file of its second word, and with a third word into that one.
#[cfg(unix)]
const LOG_FAILS: &str = "Result<void, IoError> main(List<string> args) {\n    try Log.toFile(args[0])\n    Log.info($\"one\")\n    var line = \"\"\n    _ = try Stdin.readLine(ref line)\n    Log.info($\"two\")\n    Log.info($\"three\")\n    try Log.toFile(args[1])\n    Log.info($\"four\")\n    if args.length() > 2 {\n        try Log.toFile(args[2])\n        Log.info($\"five\")\n    }\n    print(\"done\")\n    return Ok()\n}\n";

/// A file of the log that stops taking lines (choice 3010): its lines go to the standard error, the
/// first of a run told there in a line of `Log`'s own that names the file, and the program goes
/// on; a file opened again takes them, and a run after that is told again. A pipe whose reader is
/// gone gives its error, not the signal that would end the program; a full disk (`/dev/full`, on
/// Linux) gives its own. The same interpreted and compiled.
#[cfg(unix)]
#[test]
fn a_log_file_that_fails() {
    use std::io::Write;
    let dir = work("a_log_file_that_fails");
    let fifo = dir.join("pipe");
    let good = dir.join("good.log");
    assert!(Command::new("mkfifo").arg(&fifo).status().unwrap().success());
    let told = |cause: &str, path: &Path| format!("WARN  the log cannot write to its file ({}: {cause}); its lines go to the standard error until it can", path.display());
    let mut warnings = Vec::new();
    for (mut command, way) in both_ways(&dir, &[("logfails", LOG_FAILS)]) {
        let _ = std::fs::remove_file(&good);
        // The reader of the pipe is a shell of its own, which reads the first line and ends: an
        // end opened here would be copied into a child another test starts with `fork` while it
        // was open, and the pipe would have a reader after this one let it go.
        let reader = Command::new("sh").arg("-c").arg("IFS= read -r line < \"$0\" && printf '%s\\n' \"$line\"").arg(&fifo).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let mut child = command.arg(&fifo).arg(&good).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let read = ended(reader, &format!("{way}: the reader of the pipe"), PROGRAM_LIMIT);
        assert!(read.status.success(), "{way}: {}", text(&read.stderr));
        assert_eq!(log_lines(&text(&read.stdout)), ["INFO  one"], "{way}");
        // Nobody reads the pipe any more: the next lines find no reader.
        child.stdin.take().unwrap().write_all(b"go\n").unwrap();
        let (code, out, err) = ran(&ended(child, &way, PROGRAM_LIMIT));
        assert_eq!((code, out.as_str()), (0, "done\n"), "{way}: {err}");
        let lines = log_lines(&err);
        assert_eq!(lines.len(), 3, "{way}: {err}");
        let cause = lines[0].strip_prefix(&format!("WARN  the log cannot write to its file ({}: ", fifo.display())).and_then(|rest| rest.split_once(')')).map(|(cause, _)| cause.to_string());
        let cause = cause.unwrap_or_else(|| panic!("{way}: {err}"));
        assert_eq!(lines, [told(&cause, &fifo), "INFO  two".into(), "INFO  three".into()], "{way}");
        assert_eq!(log_lines(&std::fs::read_to_string(&good).unwrap()), ["INFO  four"], "{way}");
        warnings.push(lines[0].clone());
    }
    assert!(warnings.windows(2).all(|pair| pair[0] == pair[1]), "{warnings:?}");

    #[cfg(target_os = "linux")]
    for (mut command, way) in both_ways(&dir, &[("logfails", LOG_FAILS)]) {
        let _ = std::fs::remove_file(&good);
        let full = Path::new("/dev/full");
        let (code, out, err) = ran(&command.arg(full).arg(&good).arg(full).stdin(Stdio::null()).finished());
        assert_eq!((code, out.as_str()), (0, "done\n"), "{way}: {err}");
        let lines = log_lines(&err);
        let expected = [told("no space left", full), "INFO  one".into(), "INFO  two".into(), "INFO  three".into(), told("no space left", full), "INFO  five".into()];
        assert_eq!(lines, expected, "{way}");
        assert_eq!(log_lines(&std::fs::read_to_string(&good).unwrap()), ["INFO  four"], "{way}");
    }
}

const LOG_WAITS: &str = "Result<void, IoError> main(List<string> args) {\n    for at in 0..1000 {\n        Log.info($\"line {at}\")\n    }\n    try File.writeText(args[0], \"ready\")\n    var line = \"\"\n    _ = try Stdin.readLine(ref line)\n    return Ok()\n}\n";

/// A signal that ends the program, SIGTERM, SIGINT or SIGHUP with no listener, has the lines of
/// `Log` made before it written first (choice 4008), and the program still ends by that signal.
/// The same interpreted and compiled.
#[cfg(unix)]
#[test]
fn a_signal_writes_the_log_first() {
    use std::os::unix::process::ExitStatusExt;
    let dir = work("a_signal_writes_the_log_first");
    let (ready, err_path) = (dir.join("ready"), dir.join("err.txt"));
    let expected: Vec<String> = (0..1000).map(|at| format!("INFO  line {at}")).collect();
    for (command, way) in both_ways(&dir, &[("logwaits", LOG_WAITS)]) {
        for (signal, number) in [("TERM", 15), ("INT", 2), ("HUP", 1)] {
            let _ = std::fs::remove_file(&ready);
            let err = std::fs::File::create(&err_path).unwrap();
            let mut child = Command::new(command.get_program())
                .args(command.get_args())
                .arg(&ready)
                .current_dir(&dir)
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(err)
                .spawn()
                .unwrap();
            let start = std::time::Instant::now();
            while !std::fs::read_to_string(&ready).is_ok_and(|text| text == "ready") {
                assert!(start.elapsed() < PROGRAM_LIMIT, "{way}: it did not log its lines");
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            assert!(Command::new("kill").args([&format!("-{signal}"), &child.id().to_string()]).status().unwrap().success());
            let start = std::time::Instant::now();
            let status = loop {
                if let Some(status) = child.try_wait().unwrap() {
                    break status;
                }
                if start.elapsed() > PROGRAM_LIMIT {
                    let _ = child.kill();
                    panic!("{way}: {signal} did not end it");
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            };
            assert_eq!(status.signal(), Some(number), "{way}: {signal}");
            assert_eq!(log_lines(&std::fs::read_to_string(&err_path).unwrap()), expected, "{way}: {signal}");
        }
    }
}

/// `sg build` compiles with the C compiler `CC` names, on every system (1533): one that is not
/// there is told by its name, and an empty `CC` is no compiler named.
#[test]
fn builds_with_the_compiler_cc_names() {
    if !has_compiler() {
        return;
    }
    let dir = work("builds_with_the_compiler_cc_names");
    write(&dir, "hello.sg", HELLO);
    let build = |cc: &str| {
        let out = Command::new(env!("CARGO_BIN_EXE_sg"))
            .args(["build", "hello.sg", "-o", "hello"])
            .env("CC", cc)
            .current_dir(&dir)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        ran(&out)
    };
    let (code, out, err) = build("no-such-compiler-1533");
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(err.starts_with("error: cannot run the C compiler `no-such-compiler-1533`: "), "{err}");
    let (code, _, err) = build("");
    assert_eq!(code, 0, "{err}");
    assert!(program(&dir, "hello").exists());
}

/// A pattern with so many states that the DFAs of `Regex` empty their cache more often than they
/// may in one search, and leave it to Pike's machine (1536, 1539): compiled only, as the
/// interpreter takes minutes over it. What it prints is Go's; the groups and the replacement,
/// found where the match starts after the text's start by Pike's machine with two slots and then
/// by the one of every group (1598), are Rust's.
#[test]
fn a_regex_dfa_that_gives_up() {
    if !has_compiler() {
        return;
    }
    const PROGRAM: &str = r#"void main() {
    var text = string.withCapacity(60000)
    uint x = 1
    for _ in 0..60000 {
        x = x.wrappingMultiply(1103515245).wrappingAdd(12345)
        if (x >> 16) & 1 == 0 {
            text.write('a')
        } else {
            text.write('b')
        }
    }
    var re = Regex.of("(a|b)*a(a|b){16}")
    print($"{re.find(text) ?? panic("a match")} {re.isMatch(text)} {Regex.of("a(a|b){16}b").findAll(text).length()}")
    var later = $"xy{text}".toString()
    var groups = Regex.of("((a|b)*)a((a|b){16})")
    var caps = groups.captures(later) ?? panic("a match")
    print($"{caps.get(0) ?? panic("0")} {caps.get(1) ?? panic("1")} {caps.get(3) ?? panic("3")} {caps.get(4) ?? panic("4")}")
    print(groups.replaceAll(later, "[$3]"))
}
"#;
    let dir = work("a_regex_dfa_that_gives_up");
    write(&dir, "many.sg", PROGRAM);
    let out = program(&dir, "many").to_string_lossy().into_owned();
    assert_eq!(ran(&sg(&dir, &["build", "many.sg", "--release", "-o", &out])), (0, String::new(), String::new()));
    let run = Command::new(&out).current_dir(&dir).stdin(Stdio::null()).finished();
    let expected = "0..60000 true 2869\n2..60002 2..59985 59986..60002 60001..60002\nxy[aabaabaabaaaaabb]\n";
    assert_eq!(ran(&run), (0, expected.to_string(), String::new()));
}

/// The trials of `trials/` (1418, 1529): `grep` and `wc` written in SG, interpreted and compiled, on
/// the megabyte `trials/inputs/text.sg` makes from seed 7, give what their versions in Rust and Zig
/// give; the counts below were taken from those (`python3 trials/measure.py` holds the three to one
/// another on more cases and on 100 MB).
#[test]
fn the_trials() {
    if !has_compiler() {
        return;
    }
    let trials = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("trials");
    let source = |trial: &str| trials.join(trial).join("sg").join(format!("{trial}.sg")).to_string_lossy().into_owned();
    let dir = work("the_trials");
    let text = program(&dir, "text").to_string_lossy().into_owned();
    let maker = trials.join("inputs").join("text.sg").to_string_lossy().into_owned();
    assert_eq!(ran(&sg(&dir, &["build", &maker, "--release", "-o", &text])), (0, String::new(), String::new()));
    let made = Command::new(&text).args(["1", "7"]).current_dir(&dir).stdin(Stdio::null()).finished();
    assert!(made.status.success());
    std::fs::write(dir.join("t1.log"), &made.stdout).unwrap();
    let mut built = Vec::new();
    for trial in ["grep", "wc"] {
        let out = program(&dir, trial).to_string_lossy().into_owned();
        assert_eq!(ran(&sg(&dir, &["build", &source(trial), "--release", "-o", &out])), (0, String::new(), String::new()));
        built.push(out);
    }
    let cases: [(&str, &[&str], &str); 5] = [
        ("wc", &["t1.log"], "9198 115234 1000058 t1.log\n"),
        ("grep", &["-c", "ERROR", "t1.log"], "1293\n"),
        ("grep", &["-c", "-i", "TIMEOUT|ş[a-z]+r", "t1.log"], "2565\n"),
        ("grep", &["-v", "-c", r"@example\.com (GET|POST)", "t1.log"], "3010\n"),
        ("grep", &["-n", "in [0-9]{4} ms: .*日本", "t1.log"], ""),
    ];
    let mut printed = Vec::new();
    for (trial, args, expected) in cases {
        let script = source(trial);
        let mut words = vec![script.as_str()];
        words.extend_from_slice(args);
        let interpreted = ran(&sg(&dir, &words));
        let program = &built[if trial == "grep" { 0 } else { 1 }];
        let compiled = ran(&Command::new(program).args(args).current_dir(&dir).stdin(Stdio::null()).finished());
        assert_eq!(interpreted, compiled, "{trial} {args:?}: interpreted and compiled");
        if !expected.is_empty() {
            assert_eq!(compiled, (0, expected.to_string(), String::new()), "{trial} {args:?}");
        }
        printed.push(compiled.1);
    }
    // The lines of the last case: 660, each with its number.
    assert_eq!(printed[4].lines().count(), 660);
    assert!(printed[4].lines().all(|line| line.split_once(':').is_some_and(|(n, _)| n.parse::<u32>().is_ok())));
    // Bytes that are not UTF-8, of each kind, do not stop `grep`: each line is searched with
    // `isMatchBytes`, where they match nothing, `.` neither, and written as it is (choice 1840).
    let bad: &[u8] = b"first ok\nbad \xff\xfe ok\r\n\xe6\x97 cut ok\n\xc0\x80 long\n\xed\xa0\x80 surrogate ok\nok.\xf4\x90\x80\x80\nlast ok";
    std::fs::write(dir.join("bad.log"), bad).unwrap();
    let cases: [(&[&str], &[u8]); 3] = [
        (&["-n", "ok", "bad.log"], b"1:first ok\n2:bad \xff\xfe ok\n3:\xe6\x97 cut ok\n5:\xed\xa0\x80 surrogate ok\n6:ok.\xf4\x90\x80\x80\n7:last ok\n"),
        // `bad` is one, and the three bad bytes before ` surrogate` are no three characters.
        (&["-c", "^.{3} ", "bad.log"], b"1\n"),
        (&["-v", "ok", "bad.log"], b"\xc0\x80 long\n"),
    ];
    let script = source("grep");
    for (args, expected) in cases {
        let mut words = vec![script.as_str()];
        words.extend_from_slice(args);
        let interpreted = sg(&dir, &words);
        let compiled = Command::new(&built[0]).args(args).current_dir(&dir).stdin(Stdio::null()).finished();
        assert_eq!(interpreted.stdout, expected, "grep {args:?} interpreted");
        assert_eq!(compiled.stdout, expected, "grep {args:?} compiled");
        assert_eq!((interpreted.status.code(), compiled.status.code()), (Some(0), Some(0)), "grep {args:?}");
    }
}

/// The trial of `kv` (choices 1844-1853): the store of keys and values with a log, built and run
/// interpreted and compiled, with each `--sync`, on commands at their edges (bytes that are not
/// UTF-8, an empty key and value, a CR, lines that are not commands, a last line without its end);
/// on its log read back; on sets enough to compact it on its own; on its log cut in its last record,
/// as a crash leaves it; on a bit turned in the middle, where it does not start; and on what its format
/// cannot tell (zeros after the last record, a length turned so the record reaches past the end). What it prints,
/// its exit code and the length of its log are those the trial's model gives
/// (`trials/kv/tests/check.py`); interpreted, it leaves the log compiled code leaves, byte for byte.
#[test]
fn the_trial_of_kv() {
    if !has_compiler() {
        return;
    }
    let trials = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("trials");
    let dir = work("the_trial_of_kv");
    let source = trials.join("kv").join("sg").join("kv.sg").to_string_lossy().into_owned();
    let built = program(&dir, "kv").to_string_lossy().into_owned();
    assert_eq!(ran(&sg(&dir, &["build", &source, "--release", "-o", &built])), (0, String::new(), String::new()));
    // Runs the store on `input` in `folder`, interpreted or compiled: the exit code, what it
    // printed and the log it left.
    let run = |interpreted: bool, folder: &str, sync: &str, input: &[u8]| {
        let path = dir.join(format!("{folder}.in"));
        std::fs::write(&path, input).unwrap();
        let mut command = match interpreted {
            true => {
                let mut command = Command::new(env!("CARGO_BIN_EXE_sg"));
                command.arg(&source);
                command
            }
            false => Command::new(&built),
        };
        let out = command.args(["--sync", sync, folder]).current_dir(&dir).stdin(std::fs::File::open(&path).unwrap()).finished();
        let log = std::fs::read(dir.join(folder).join("log")).unwrap_or_default();
        (out.status.code().unwrap_or(-1), out.stdout, log)
    };
    let edge: &[u8] = b"SET a 1\nSET b two words\nGET a\nGET b\nGET c\nDEL a\nDEL a\nGET a\nSET  empty key\nGET \nSET k \nGET k\n\
        SET \xff\xfe bytes \xc3\x28\nGET \xff\xfe\nSET cr value\r\nGET cr\nFOO\nSET x\nset a 1\n\nGET\nDEL\nCOMPACT\nGET b\nCOMPACT x\n SET a 1";
    let again: &[u8] = b"GET b\nSET c 3\nDEL b\nGET b\nGET c\n";
    let mut hot = Vec::new();
    for n in 0..3000 {
        hot.extend_from_slice(format!("SET hot{} {}\n", n % 3, "v".repeat(390 + n % 20)).as_bytes());
    }
    hot.extend_from_slice(b"GET hot0\nGET hot1\nGET hot2\nGET hot3\n");
    let gets: &[u8] = b"GET hot0\nGET hot1\nGET hot2\n";
    let lengths = |out: &[u8]| out.split(|b| *b == b'\n').map(<[u8]>::len).collect::<Vec<_>>();
    for interpreted in [false, true] {
        let how = if interpreted { "interpreted" } else { "compiled" };
        let edges = format!("edges-{how}");
        let (code, out, log) = run(interpreted, &edges, "never", edge);
        assert_eq!((code, out.as_slice(), log.len()), (1, &b"OK\nOK\n1\ntwo words\n(nil)\n1\n0\n(nil)\nOK\nempty key\nOK\n\nOK\nbytes \xc3(\nOK\nvalue\r\nOK\ntwo words\n"[..], 103), "edges {how}");
        let (code, out, log) = run(interpreted, &edges, "always", again);
        assert_eq!((code, out.as_slice(), log.len()), (0, &b"two words\nOK\n1\n(nil)\n3\n"[..], 132), "read back {how}");
        // 3,000 sets of three keys: the log is compacted once it is past 1 MB.
        let hots = format!("hot-{how}");
        let (code, out, log) = run(interpreted, &hots, "batch", &hot);
        assert_eq!((code, lengths(&out)[3000..].to_vec(), log.len()), (0, vec![407, 408, 409, 5, 0], 202_040), "compacted {how}");
        // The last record cut off, as a crash in its write leaves it: cut away, and the value
        // before it is there.
        let cut = format!("cut-{how}");
        std::fs::create_dir_all(dir.join(&cut)).unwrap();
        std::fs::write(dir.join(&cut).join("log"), &log[..log.len() - 5]).unwrap();
        let (code, out, cut_log) = run(interpreted, &cut, "batch", gets);
        assert_eq!((code, lengths(&out), cut_log.len()), (0, vec![407, 408, 406, 0], 201_614), "cut {how}");
        // A bit turned in the first record, with more after it: the store does not start.
        let turned = format!("turned-{how}");
        std::fs::create_dir_all(dir.join(&turned)).unwrap();
        let mut bad = log.clone();
        bad[20] ^= 4;
        std::fs::write(dir.join(&turned).join("log"), &bad).unwrap();
        let (code, out, turned_log) = run(interpreted, &turned, "batch", gets);
        assert_eq!((code, out.len(), turned_log == bad), (1, 0, true), "turned {how}");
        // What the trial cannot tell, as its README says. Thirteen zeros after the last record are
        // a record cut off, cut away; fourteen are damage, and the log is left as it is.
        for (zeros, want) in [(13, (0, vec![407, 408, 409, 0], log.len())), (14, (1, vec![0], log.len() + 14))] {
            let name = format!("zeros-{zeros}-{how}");
            std::fs::create_dir_all(dir.join(&name)).unwrap();
            let mut padded = log.clone();
            padded.resize(log.len() + zeros, 0);
            std::fs::write(dir.join(&name).join("log"), &padded).unwrap();
            let (code, out, left) = run(interpreted, &name, "batch", gets);
            assert_eq!((code, lengths(&out), left.len()), want, "{zeros} zeros {how}");
        }
        // A bit turned in the length of the first key makes it reach past the end: the log is cut
        // away from there, with every record after it, as a crash would leave it.
        let long = format!("long-{how}");
        std::fs::create_dir_all(dir.join(&long)).unwrap();
        let mut bad = log.clone();
        bad[8] ^= 1;
        std::fs::write(dir.join(&long).join("log"), &bad).unwrap();
        let (code, out, long_log) = run(interpreted, &long, "batch", gets);
        assert_eq!((code, out.as_slice(), long_log.len()), (0, &b"(nil)\n(nil)\n(nil)\n"[..], 0), "length turned {how}");
    }
    // Interpreted and compiled leave the same logs.
    for name in ["edges", "hot", "cut"] {
        let log = |how: &str| std::fs::read(dir.join(format!("{name}-{how}")).join("log")).unwrap();
        assert!(log("interpreted") == log("compiled"), "the log of {name}");
    }
}

/// The trial of `jq` (choices 1804-1822): `trials/jq/sg`, a folder of files, built and run on the
/// megabyte of records, lines and numbers `trials/inputs/json.sg` makes from seed 7, and on inputs
/// that break things. What it prints and its exit code are jq 1.8.2's, taken from jq itself (the
/// standard error is each one's own, as the trial's README says); interpreted, it gives what it
/// gives compiled, the standard error too.
#[test]
fn the_trial_of_jq() {
    if !has_compiler() {
        return;
    }
    let trials = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("trials");
    let dir = work("the_trial_of_jq");
    let maker = program(&dir, "json-input").to_string_lossy().into_owned();
    let maker_source = trials.join("inputs").join("json.sg").to_string_lossy().into_owned();
    assert_eq!(ran(&sg(&dir, &["build", &maker_source, "--release", "-o", &maker])), (0, String::new(), String::new()));
    for kind in ["records", "lines", "numbers"] {
        let made = Command::new(&maker).args([kind, "1", "7"]).current_dir(&dir).stdin(Stdio::null()).finished();
        assert!(made.status.success());
        std::fs::write(dir.join(format!("{kind}.json")), &made.stdout).unwrap();
    }
    let mut deep = b"[".repeat(10001);
    deep.push(b'1');
    deep.extend(b"]".repeat(10001));
    std::fs::write(dir.join("deep.json"), deep).unwrap();
    std::fs::write(dir.join("bad.json"), b"\"a\xc3b\" \"\xed\xa0\x80f\" \"ok\xe4\" \"\\ud800\"\n").unwrap();
    std::fs::write(dir.join("nums.json"), b"[1e1000, -0, 1.10, 100000000000000000001, 0.10000000000000000001, 15e-1147483647, 0.1]\n").unwrap();
    std::fs::write(dir.join("mid.json"), b"{\"a\":1}\n{\"a\":\"x\"}\n{\"a\":3}\n").unwrap();
    // At the bounds of how a number read is held and compared (choice 1837).
    std::fs::write(dir.join("bounds.json"), b"[123456789012345, 1234567890123456, 123456789012345.5, 0.0000000, 0.000001, 1E-307, 1.0000000000000001E-307, 1E+307, 2E+307, 5, 5.00000000000000000001, 99999999999999.99, 1e16]\n").unwrap();
    let source = trials.join("jq").join("sg").to_string_lossy().into_owned();
    let built = program(&dir, "jq").to_string_lossy().into_owned();
    assert_eq!(ran(&sg(&dir, &["build", &source, "--release", "-o", &built])), (0, String::new(), String::new()));
    // The arguments, whether the interpreter runs it too, the exit code and what is printed.
    let cases: [(&[&str], bool, i32, &str); 17] = [
        (&["-c", "[.[] | select(.active and .score > 5000)] | length", "records.json"], true, 0, "667\n"),
        (&["-c", "group_by(.address.city) | map({c: .[0].address.city, n: length}) | .[0:3]", "records.json"], false, 0, "[{\"c\":\"Ankara\",\"n\":346},{\"c\":\"Kraków\",\"n\":319},{\"c\":\"Lyon\",\"n\":368}]\n"),
        (&["-r", ".[0:2][] | [.id, .name, .score] | @csv", "records.json"], false, 0, "7919,\"dennis278\",8417.856\n15838,\"linus688\",9524.804\n"),
        (&["-n", "-c", "reduce inputs as $r (0; . + $r.id)", "lines.json"], true, 0, "29132638932\n"),
        (&["-c", "[.. | numbers] | add", "numbers.json"], false, 0, "-33436.19407786794\n"),
        (&["-c", "sort_by(.balance) | .[0].id, .[-1].id", "records.json"], false, 0, "467221\n14911477\n"),
        (&["-c", "reduce .[] as $r ({}; .[$r.address.city] += 1) | to_entries | max_by(.value)", "records.json"], false, 0, "{\"key\":\"Lyon\",\"value\":368}\n"),
        // 10,001 levels are one too many; bad UTF-8 is repaired, a lone surrogate escaped stops it.
        (&["-c", "length", "deep.json"], true, 5, ""),
        (&["-c", "., length", "bad.json"], true, 5, "\"a\u{FFFD}b\"\n3\n\"\u{FFFD}f\"\n2\n\"ok\u{FFFD}\"\n3\n"),
        // Literals kept as written, numbers computed as doubles, the order of literals exact.
        (&["-c", "., map(. + 0), (.[4] > .[6]), (map(-.) | .[1])", "nums.json"], true, 0,
         "[1E+1000,-0,1.10,100000000000000000001,0.10000000000000000001,2E-1147483646,0.1]\n[1.7976931348623157e+308,0,1.1,1e+20,0.1,0,0.1]\ntrue\n0\n"),
        // A whole number of 15 digits is its double, of 16 a literal; a zero with seven zeros after
        // its point is `0E-7`; two of 15 digits are ordered by their doubles, two with the same
        // double and more digits exactly (1837); a whole double is written as an integer (1825).
        (&["-c", "., map(. + 0), (sort | .[0:3]), (.[9] == .[10]), (.[9] < .[10]), (.[5] < .[6]), (unique | length)", "bounds.json"], true, 0,
         "[123456789012345,1234567890123456,123456789012345.5,0E-7,0.000001,1E-307,1.0000000000000001E-307,1E+307,2E+307,5,5.00000000000000000001,99999999999999.99,1E+16]\n[123456789012345,1234567890123456,123456789012345.5,0,1e-06,1e-307,1.0000000000000001e-307,1e+307,2e+307,5,5,99999999999999.98,1e+16]\n[0E-7,1E-307,1.0000000000000001E-307]\nfalse\ntrue\ntrue\n13\n"),
        (&["-n", "-c", "[range(4) | . * 1e15, . / 2]"], true, 0, "[0,0,1000000000000000,0.5,2000000000000000,1,3000000000000000,1.5]\n"),
        // An error in the middle: the others are worked, and the last input decides the exit code.
        (&["-c", ".a + 1", "mid.json"], true, 0, "2\n4\n"),
        (&["-n", "-c", "reduce range(10001) as $i (0; [.]) | (. == .), ([.] | length)"], true, 0, "true\n1\n"),
        // Compared 10,001 deep, past the 5,000 nested calls the interpreter once took (1823).
        (&["-n", "-c", "reduce range(10001) as $i (0; [.]) | [., [.]] | sort | length"], true, 5, ""),
        (&[".", "missing.json"], true, 2, ""),
        (&[".["], true, 3, ""),
    ];
    for (args, interpreted, code, out) in cases {
        let compiled = ran(&Command::new(&built).args(args).current_dir(&dir).stdin(Stdio::null()).finished());
        assert_eq!((compiled.0, compiled.1.as_str()), (code, out), "{args:?}: {}", compiled.2);
        if interpreted {
            let mut words = vec![source.as_str()];
            words.extend_from_slice(args);
            assert_eq!(ran(&sg(&dir, &words)), compiled, "{args:?}: interpreted and compiled");
        }
    }
}

/// The trial of `std`'s JSON (1553, 1634, 4303): `trials/std/json` in SG, interpreted and compiled, on
/// the megabyte of each kind `trials/inputs/json.sg` makes from seed 7, gives what `serde_json` gives:
/// the counts and sums below were taken from it, and a copy is the document with its lines joined, as
/// its copy is.
#[test]
fn the_trial_of_json() {
    if !has_compiler() {
        return;
    }
    let trials = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("trials");
    let dir = work("the_trial_of_json");
    let maker = program(&dir, "json-input").to_string_lossy().into_owned();
    let maker_source = trials.join("inputs").join("json.sg").to_string_lossy().into_owned();
    assert_eq!(ran(&sg(&dir, &["build", &maker_source, "--release", "-o", &maker])), (0, String::new(), String::new()));
    for kind in ["records", "lines", "numbers", "texts", "tiny"] {
        let made = Command::new(&maker).args([kind, "1", "7"]).current_dir(&dir).stdin(Stdio::null()).finished();
        assert!(made.status.success());
        std::fs::write(dir.join(format!("{kind}.json")), &made.stdout).unwrap();
    }
    let source = trials.join("std").join("json").join("sg").join("json.sg").to_string_lossy().into_owned();
    let built = program(&dir, "json").to_string_lossy().into_owned();
    assert_eq!(ran(&sg(&dir, &["build", &source, "--release", "-o", &built])), (0, String::new(), String::new()));
    let counts = |values, null, bool_, integer, number, string, array, object, bytes: (u64, u64), sums: (&str, &str)| {
        format!(
            "values {values}\nnull {null}\nbool {bool_}\ninteger {integer}\nnumber {number}\nstring {string}\n\
             array {array}\nobject {object}\nstring bytes {}\nname bytes {}\ninteger sum {}\nnumber bits {}\n",
            bytes.0, bytes.1, sums.0, sums.1
        )
    };
    let records = counts(67540, 660, 6724, 6724, 10848, 25011, 8137, 9436, (298340, 217812), ("7048255495089", "2635260900494111211"));
    let lines = format!(
        "documents 2712\n{}",
        counts(67539, 660, 6724, 6724, 10848, 25011, 8136, 9436, (298340, 217812), ("7048255495089", "2635260900494111211"))
    );
    let numbers = counts(76002, 0, 0, 85, 50156, 256, 25249, 256, (1793, 3667), ("3655", "3279330473351584275"));
    let texts = counts(13687, 0, 1373, 1373, 2176, 5215, 1633, 1917, (759098, 43909), ("1452150584944", "17163972017902093702"));
    let tiny = format!("documents 21514\n{}", counts(86056, 0, 21514, 21514, 0, 21514, 0, 21514, (128736, 193626), ("37654230271098", "0")));
    let joined = |kind: &str| {
        let text = std::fs::read_to_string(dir.join(format!("{kind}.json"))).unwrap();
        format!("{}\n", text.replace('\n', ""))
    };
    let cases: [(&[&str], String); 8] = [
        (&["sum", "records.json"], records),
        (&["lines", "lines.json"], lines),
        (&["sum", "numbers.json"], numbers),
        (&["copy", "records.json"], joined("records")),
        (&["copy", "numbers.json"], joined("numbers")),
        (&["sum", "texts.json"], texts),
        (&["lines", "tiny.json"], tiny),
        (&["get", "10", "1000"], "found 842\nmissing 158\nsum 4258472\n".to_string()),
    ];
    for (args, expected) in cases {
        let mut words = vec![source.as_str()];
        words.extend_from_slice(args);
        let interpreted = ran(&sg(&dir, &words));
        let compiled = ran(&Command::new(&built).args(args).current_dir(&dir).stdin(Stdio::null()).finished());
        assert_eq!(interpreted, compiled, "json {args:?}: interpreted and compiled");
        assert!(compiled == (0, expected, String::new()), "json {args:?}");
    }
}

/// The inputs of the trials of compression and zip: 200,000 bytes of the log of `inputs/text.sg`
/// and the lines of `inputs/json.sg` up to about 100,000 bytes, each made from the seed 7.
fn trial_inputs(dir: &Path) -> (Vec<u8>, Vec<u8>) {
    let trials = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("trials");
    let mut made = Vec::new();
    for (input, args) in [("text", ["1", "7"].as_slice()), ("json", ["lines", "1", "7"].as_slice())] {
        let maker = program(dir, &format!("{input}-input")).to_string_lossy().into_owned();
        let source = trials.join("inputs").join(format!("{input}.sg")).to_string_lossy().into_owned();
        assert_eq!(ran(&sg(dir, &["build", &source, "--release", "-o", &maker])), (0, String::new(), String::new()));
        let out = Command::new(&maker).args(args).current_dir(dir).stdin(Stdio::null()).finished();
        assert!(out.status.success());
        made.push(out.stdout);
    }
    let text = made[0][..200_000].to_vec();
    let lines = &made[1];
    let mut end = 0;
    while end < 100_000 {
        end += lines[end..].iter().position(|&b| b == b'\n').unwrap() + 1;
    }
    (text, lines[..end].to_vec())
}

/// The trial of `std`'s compression (choices 1642, 1646-1649, 4316), run small: the SG program,
/// interpreted and compiled, writes the same gzip of the text at level 6 and at level 1, opens both back into the
/// text, and counts the records of the lines as they are, each compressed in zlib and opened again.
#[test]
fn the_trial_of_compression() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_trial_of_compression");
    let (text, lines) = trial_inputs(&dir);
    std::fs::write(dir.join("text.log"), &text).unwrap();
    std::fs::write(dir.join("lines.json"), &lines).unwrap();
    let trials = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("trials");
    let source = trials.join("std").join("compression").join("sg").join("compression.sg").to_string_lossy().into_owned();
    let built = program(&dir, "compression").to_string_lossy().into_owned();
    assert_eq!(ran(&sg(&dir, &["build", &source, "--release", "-o", &built])), (0, String::new(), String::new()));
    let compiled = |args: &[&str]| Command::new(&built).args(args).current_dir(&dir).stdin(Stdio::null()).finished();
    let said = (0, "bytes 200000\n".to_string(), String::new());
    assert_eq!(ran(&sg(&dir, &[source.as_str(), "compress", "text.log", "interpreted.gz"])), said);
    assert_eq!(ran(&compiled(&["compress", "text.log", "compiled.gz"])), said);
    let packed = std::fs::read(dir.join("compiled.gz")).unwrap();
    assert_eq!(std::fs::read(dir.join("interpreted.gz")).unwrap(), packed, "the same gzip, interpreted and compiled");
    assert!(packed.len() < text.len() / 3, "the log compresses");
    let opened = sg(&dir, &[source.as_str(), "decompress", "compiled.gz"]);
    assert_eq!((opened.status.code(), &opened.stdout), (Some(0), &text), "opened, interpreted");
    let opened = compiled(&["decompress", "interpreted.gz"]);
    assert_eq!((opened.status.code(), &opened.stdout), (Some(0), &text), "opened, compiled");
    assert_eq!(ran(&sg(&dir, &[source.as_str(), "fast", "text.log", "interpreted-1.gz"])), said);
    assert_eq!(ran(&compiled(&["fast", "text.log", "compiled-1.gz"])), said);
    let quick = std::fs::read(dir.join("compiled-1.gz")).unwrap();
    assert_eq!(std::fs::read(dir.join("interpreted-1.gz")).unwrap(), quick, "the same gzip at level 1, interpreted and compiled");
    assert!(quick.len() > packed.len() && quick.len() < text.len() / 2, "level 1 compresses, and less than level 6");
    let opened = compiled(&["decompress", "interpreted-1.gz"]);
    assert_eq!((opened.status.code(), &opened.stdout), (Some(0), &text), "opened, of level 1");
    let count = lines.iter().filter(|&&b| b == b'\n').count();
    let bytes = lines.len() - count;
    let interpreted = ran(&sg(&dir, &[source.as_str(), "records", "lines.json"]));
    assert_eq!(interpreted, ran(&compiled(&["records", "lines.json"])), "records: interpreted and compiled");
    assert_eq!(interpreted.1, format!("records {count}\nbytes {bytes}\nsame {count}\n"));
    assert_eq!(ran(&compiled(&["decompress", "text.log"])).0, 1, "not gzip");
    assert_eq!(ran(&compiled(&["compress", "text.log"])).0, 2, "a wrong use");
}

/// The trial of `std`'s zip archives (choices 1643, 1650, 1652, 4316), run small: the SG program,
/// interpreted and compiled, writes the same archive of the text in parts of 10,000 bytes, reads
/// every entry back, lists them, opens the archive several times for one of them and copies the first out.
#[test]
fn the_trial_of_zip() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_trial_of_zip");
    let (text, _) = trial_inputs(&dir);
    std::fs::write(dir.join("text.log"), &text).unwrap();
    let trials = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("trials");
    let source = trials.join("std").join("zip").join("sg").join("zip.sg").to_string_lossy().into_owned();
    let built = program(&dir, "zip").to_string_lossy().into_owned();
    assert_eq!(ran(&sg(&dir, &["build", &source, "--release", "-o", &built])), (0, String::new(), String::new()));
    let compiled = |args: &[&str]| ran(&Command::new(&built).args(args).current_dir(&dir).stdin(Stdio::null()).finished());
    let said = (0, "entries 20\nbytes 200000\n".to_string(), String::new());
    assert_eq!(ran(&sg(&dir, &[source.as_str(), "write", "text.log", "10000", "interpreted.zip"])), said);
    assert_eq!(compiled(&["write", "text.log", "10000", "compiled.zip"]), said);
    assert_eq!(std::fs::read(dir.join("interpreted.zip")).unwrap(), std::fs::read(dir.join("compiled.zip")).unwrap(), "the same archive");
    assert_eq!(ran(&sg(&dir, &[source.as_str(), "read", "compiled.zip"])), said);
    assert_eq!(compiled(&["read", "interpreted.zip"]), said);
    let listed: String = (0..20).map(|i| format!("logs/part-{i:05}.txt 10000\n")).collect();
    assert_eq!(ran(&sg(&dir, &[source.as_str(), "list", "compiled.zip"])), (0, listed.clone(), String::new()));
    assert_eq!(compiled(&["list", "compiled.zip"]), (0, listed, String::new()));
    let thrice = (0, "entries 3\nbytes 30000\n".to_string(), String::new());
    assert_eq!(ran(&sg(&dir, &[source.as_str(), "open", "compiled.zip", "3", "logs/part-00007.txt"])), thrice);
    assert_eq!(compiled(&["open", "compiled.zip", "3", "logs/part-00007.txt"]), thrice);
    let one = (0, "entries 1\nbytes 10000\n".to_string(), String::new());
    assert_eq!(ran(&sg(&dir, &[source.as_str(), "copy", "compiled.zip", "interpreted.txt"])), one);
    assert_eq!(compiled(&["copy", "interpreted.zip", "compiled.txt"]), one);
    for copied in ["interpreted.txt", "compiled.txt"] {
        assert_eq!(std::fs::read(dir.join(copied)).unwrap(), &text[..10000], "the first entry, {copied}");
    }
    assert_eq!(compiled(&["open", "compiled.zip", "3", "logs/none.txt"]).0, 1, "no such entry");
    assert_eq!(compiled(&["write", "text.log", "0", "none.zip"]).0, 2, "parts of no bytes");
    assert_eq!(compiled(&["read", "text.log"]).0, 1, "not an archive");
    assert_eq!(compiled(&["read"]).0, 2, "a wrong use");
}

/// The trials of `std`'s hashes and checksums (choices 1553, 1653-1657, 4317), run small: the SG programs, interpreted
/// and compiled, give for a text of 601 lines, some of them ending in `\r\n` and the last in nothing, what Python's `hashlib`, `hmac` and
/// `zlib` give for it, whatever the size of the pieces it is given in.
#[test]
fn the_trials_of_hash_and_checksum() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_trials_of_hash_and_checksum");
    let lines: String = (0..600)
        .map(|i| format!("{i} sent to şehir {}{}", "x".repeat(i % 90), if i % 50 == 0 { "\r\n" } else { "\n" }))
        .collect();
    std::fs::write(dir.join("text.log"), lines + "the last line, without its end").unwrap();
    std::fs::write(dir.join("ones.bin"), [0xFF; 100_000]).unwrap();
    let trials = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("trials").join("std");
    let sha256 = "aae36f2543d72b6e9fb90709e51ea48900b922f7f0a65180335417f747d2f9e4\n";
    let sha384 = "b591aaff8fa3feac59b8fedec8652db48e1ad84e5ea62ec3c482081d409f2b38b1289805ea06687cf475ab2ec9d20d7d\n";
    let sha512 = "072261fa72a414f348b820b66e878b807aa574c0651d4aefb1ccd209e3b2b88ad32d739e2ca6ac87e6709c60b8fb2fefb2d4dcd490eeb2fa656f8c9a38836421\n";
    let signed = "lines 601\nxor 70fee5bde9ca4ee25d2b54626b6341eed9cced1d71b2fade7e3bc2a7156733bd\n";
    let hashed: [(&[&str], &str); 9] = [
        (&["sha256", "text.log", "65536"], sha256),
        (&["sha256", "text.log", "7"], sha256),
        (&["sha384", "text.log", "65536"], sha384),
        (&["sha384", "text.log", "1000"], sha384),
        (&["sha512", "text.log", "65536"], sha512),
        (&["sha512", "text.log", "1000"], sha512),
        (&["chain", "100", "32"], "2d7695a887c45cb61a80757127afd676bd16341a5e1cf0f8cb6962e5fca42517\n"),
        (&["chain", "101", "64"], "2874ab8bfdc8e3866c67a88a569636ddef6dabf000144b5829d1ae50558e2d28\n"),
        (&["hmac", "text.log"], signed),
    ];
    let summed: [(&[&str], &str); 7] = [
        (&["crc32", "text.log", "65536"], "65243ea8\n"),
        (&["crc32", "text.log", "7"], "65243ea8\n"),
        (&["adler32", "text.log", "65536"], "1a502c6e\n"),
        (&["adler32", "text.log", "1000"], "1a502c6e\n"),
        (&["adler32", "ones.bin", "65536"], "149a302c\n"),
        (&["adler32", "ones.bin", "7777"], "149a302c\n"),
        (&["lines", "text.log"], "lines 601\nxor 96f74a8b\n"),
    ];
    for (name, cases, wrong) in [
        ("hash", hashed.as_slice(), [["chain", "10", "48"], ["chain", "many", "32"], ["sha256", "text.log", "0"]]),
        ("checksum", summed.as_slice(), [["sum", "text.log", "10"], ["crc32", "text.log", "0"], ["lines", "text.log", "10"]]),
    ] {
        let source = trials.join(name).join("sg").join(format!("{name}.sg")).to_string_lossy().into_owned();
        let built = program(&dir, name).to_string_lossy().into_owned();
        assert_eq!(ran(&sg(&dir, &["build", &source, "--release", "-o", &built])), (0, String::new(), String::new()));
        let compiled = |args: &[&str]| ran(&Command::new(&built).args(args).current_dir(&dir).stdin(Stdio::null()).finished());
        for (args, expected) in cases {
            let said = (0, expected.to_string(), String::new());
            let mut words = vec![source.as_str()];
            words.extend_from_slice(args);
            assert_eq!(ran(&sg(&dir, &words)), said, "{name} {args:?}, interpreted");
            assert_eq!(compiled(args), said, "{name} {args:?}, compiled");
        }
        for args in &wrong {
            assert_eq!(compiled(args).0, 2, "{name} {args:?}, a wrong use");
        }
        assert_eq!(compiled(&[cases[0].0[0], "missing.txt", "10"]).0, 1, "{name}, a missing file");
    }
}

/// The trial of `std.encoding` (choices 1660, 1665, 4306), run small: the
/// SG program, interpreted and compiled, writes the text in Base64, as one and each 1 KB of it on a line, and reads both
/// back into the same bytes, and gives for values and tokens made from the seed 1 what Python's `bytes.hex` and `base64`
/// give, and for them and values percent-encoded what its versions in Go and in Rust print (the values below).
#[test]
fn the_trial_of_encoding() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_trial_of_encoding");
    let (text, _) = trial_inputs(&dir);
    std::fs::write(dir.join("text.log"), &text).unwrap();
    let trials = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("trials");
    let source = trials.join("std").join("encoding").join("sg").join("encoding.sg").to_string_lossy().into_owned();
    let built = program(&dir, "encoding").to_string_lossy().into_owned();
    assert_eq!(ran(&sg(&dir, &["build", &source, "--release", "-o", &built])), (0, String::new(), String::new()));
    let compiled = |args: &[&str]| ran(&Command::new(&built).args(args).current_dir(&dir).stdin(Stdio::null()).finished());
    let interpreted = |args: &[&str]| {
        let mut words = vec![source.as_str()];
        words.extend_from_slice(args);
        ran(&sg(&dir, &words))
    };
    let written = (0, "bytes 266668\n".to_string(), String::new());
    assert_eq!(interpreted(&["encode", "text.log", "interpreted.b64"]), written);
    assert_eq!(compiled(&["encode", "text.log", "compiled.b64"]), written);
    let encoded = std::fs::read(dir.join("compiled.b64")).unwrap();
    assert_eq!(std::fs::read(dir.join("interpreted.b64")).unwrap(), encoded, "the same Base64, interpreted and compiled");
    assert!(encoded.starts_with(b"MjAyNi0xMS0wMVQwMDowMDowMlogREVCVUcgbWFy"), "what Python's `base64` writes");
    let read = (0, "bytes 200000\n".to_string(), String::new());
    assert_eq!(interpreted(&["decode", "compiled.b64", "interpreted.bin"]), read);
    assert_eq!(compiled(&["decode", "interpreted.b64", "compiled.bin"]), read);
    assert_eq!(std::fs::read(dir.join("interpreted.bin")).unwrap(), text, "read back, interpreted");
    assert_eq!(std::fs::read(dir.join("compiled.bin")).unwrap(), text, "read back, compiled");
    // Each 1,024 bytes of the text in a Base64 of their own: 195 lines, and one of the 320 bytes left.
    let written = (0, "bytes 267384\n".to_string(), String::new());
    assert_eq!(interpreted(&["encode-lines", "text.log", "interpreted.lines"]), written);
    assert_eq!(compiled(&["encode-lines", "text.log", "compiled.lines"]), written);
    let lines = std::fs::read(dir.join("compiled.lines")).unwrap();
    assert_eq!(std::fs::read(dir.join("interpreted.lines")).unwrap(), lines, "the same lines, interpreted and compiled");
    assert_eq!(lines.split(|&b| b == b'\n').map(<[u8]>::len).collect::<Vec<_>>(), [vec![1368; 195], vec![428, 0]].concat());
    // The first line holds one byte more than a multiple of three, which the Base64 of the whole does not end at.
    assert!(lines[..1364] == encoded[..1364] && lines[..1368].ends_with(b"=="));
    assert_eq!(interpreted(&["decode-lines", "compiled.lines", "interpreted.bin"]), read);
    assert_eq!(compiled(&["decode-lines", "interpreted.lines", "compiled.bin"]), read);
    assert_eq!(std::fs::read(dir.join("interpreted.bin")).unwrap(), text, "the lines read back, interpreted");
    assert_eq!(std::fs::read(dir.join("compiled.bin")).unwrap(), text, "the lines read back, compiled");
    let cases: [(&[&str], &str); 6] = [
        (&["hex", "1000", "32"], "values 1000\ndigits 64000\nsum 70274\nxor 3d9a57b94c0389b7\n"),
        (&["hex", "3", "100000"], "values 3\ndigits 600000\nsum 208\nxor 18db7c6085178650\n"),
        (&["tokens", "1000", "16", "48"], "tokens 1000\ncharacters 43427\nsum 86011\nxor b502de436bbdaa56\n"),
        (&["tokens", "100", "768", "1280"], "tokens 100\ncharacters 136739\nsum 8459\nxor 86e6625c570af0d8\n"),
        (&["percent", "100", "plain"], "values 100\ncharacters 2096\nbytes 1658\nsum 16417\n"),
        (&["percent", "100", "letters"], "values 100\ncharacters 4488\nbytes 1496\nsum 24514\n"),
    ];
    for (args, expected) in cases {
        assert_eq!(interpreted(args), compiled(args), "{args:?}: interpreted and compiled");
        assert_eq!(compiled(args), (0, expected.to_string(), String::new()), "{args:?}");
    }
    assert_eq!(compiled(&["decode", "text.log", "x.bin"]).0, 1, "not Base64");
    std::fs::write(dir.join("bad.lines"), "QUJD\nQU!D\n").unwrap();
    let (code, _, error) = compiled(&["decode-lines", "bad.lines", "x.bin"]);
    assert!(code == 1 && error.contains("InvalidCharacter(7)"), "the place in the file of what is not Base64: {error}");
    for wrong in [&["hex", "many", "32"][..], &["hex", "1", "7"], &["tokens", "1", "48", "16"], &["percent", "1", "far"], &["hex", "1"]] {
        assert_eq!(compiled(wrong).0, 2, "a wrong use: {wrong:?}");
    }
}

/// The trial of the contracts of a stream (choices 2944 to 2954, 4318), run small: the SG program, interpreted and
/// compiled, copies a text file to file through `IReader` and `IWriter` in pieces of one byte to more than all of it,
/// through one reader that gives small letters as capitals and through three in one another, and adds up its bytes read
/// from a reader of the program over memory, called and awaited.
#[test]
fn the_trial_of_streams() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_trial_of_streams");
    let (text, _) = trial_inputs(&dir);
    std::fs::write(dir.join("text.log"), &text).unwrap();
    std::fs::write(dir.join("empty.log"), "").unwrap();
    let (source, built) = std_trial(&dir, "streams");
    let compiled = |args: &[&str]| ran(&Command::new(&built).args(args).current_dir(&dir).stdin(Stdio::null()).finished());
    let interpreted = |args: &[&str]| {
        let mut words = vec![source.as_str()];
        words.extend_from_slice(args);
        ran(&sg(&dir, &words))
    };
    let copied = (0, format!("{}\n", text.len()), String::new());
    let capitals = text.to_ascii_uppercase();
    let copies = [("copy", "65536", &text), ("copy", "16", &text), ("copy", "1", &text), ("copy", "1000000", &text), ("wrap", "1", &capitals), ("wrap", "3", &capitals)];
    for (mode, number, expected) in copies {
        assert_eq!(interpreted(&[mode, "text.log", number, "interpreted.out"]), copied, "{mode} {number}, interpreted");
        assert_eq!(compiled(&[mode, "text.log", number, "compiled.out"]), copied, "{mode} {number}, compiled");
        assert!(std::fs::read(dir.join("interpreted.out")).unwrap() == *expected, "{mode} {number}: what the interpreter wrote");
        assert!(std::fs::read(dir.join("compiled.out")).unwrap() == *expected, "{mode} {number}: what the compiled program wrote");
    }
    let sum: u64 = text.iter().map(|byte| u64::from(*byte)).sum();
    let added = (0, format!("{} {sum}\n", text.len()), String::new());
    for (mode, piece) in [("memory", "64"), ("memory", "7"), ("async", "4096"), ("async", "64")] {
        assert_eq!(interpreted(&[mode, "text.log", piece]), added, "{mode} {piece}, interpreted");
        assert_eq!(compiled(&[mode, "text.log", piece]), added, "{mode} {piece}, compiled");
        assert_eq!(compiled(&[mode, "empty.log", piece]), (0, "0 0\n".to_string(), String::new()), "{mode} {piece}, an empty file");
        assert_eq!(compiled(&[mode, "missing.log", piece]).0, 1, "{mode}, a missing file");
        assert_eq!(interpreted(&[mode, "missing.log", piece]).0, 1, "{mode}, a missing file, interpreted");
    }
    assert_eq!(compiled(&["copy", "empty.log", "16", "compiled.out"]), (0, "0\n".to_string(), String::new()));
    for wrong in [&["sum", "text.log", "64"][..], &["memory", "text.log", "0"], &["copy", "text.log", "16"], &["memory"]] {
        assert_eq!(compiled(wrong).0, 2, "{wrong:?}, a wrong use");
    }
}

/// The trial of the categories (`std`) and the normal forms (the package `unicode` since 2287) of
/// Unicode (choices 1661, 1662), run small, on
/// the first 1,907 lines of `trials/inputs/unicode.sg` with the seed 7: the SG program, interpreted
/// and compiled, counts the categories as Python's `unicodedata` does, writes each line in NFD as
/// many bytes as Python does, finds no line of that in NFC, and brings it back to the text, which is.
#[test]
fn the_trial_of_unicode() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_trial_of_unicode");
    let trials = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("trials");
    let maker = program(&dir, "unicode-input").to_string_lossy().into_owned();
    let input = trials.join("inputs").join("unicode.sg").to_string_lossy().into_owned();
    assert_eq!(ran(&sg(&dir, &["build", &input, "--release", "-o", &maker])), (0, String::new(), String::new()));
    let made = Command::new(&maker).args(["1", "7"]).current_dir(&dir).stdin(Stdio::null()).finished();
    assert!(made.status.success());
    let mut end = 0;
    while end < 200_000 {
        end += made.stdout[end..].iter().position(|&b| b == b'\n').unwrap() + 1;
    }
    let text = &made.stdout[..end];
    std::fs::write(dir.join("text.txt"), text).unwrap();
    let source = trials.join("std").join("unicode").join("sg").join("unicode.sg").to_string_lossy().into_owned();
    let built = program(&dir, "unicode").to_string_lossy().into_owned();
    assert_eq!(ran(&sg(&dir, &["build", &source, "--release", "-o", &built])), (0, String::new(), String::new()));
    let compiled = |args: &[&str]| ran(&Command::new(&built).args(args).current_dir(&dir).stdin(Stdio::null()).finished());
    let interpreted = |args: &[&str]| {
        let mut words = vec![source.as_str()];
        words.extend_from_slice(args);
        ran(&sg(&dir, &words))
    };
    let counts = "Lu 2816\nLl 64445\nLt 0\nLm 0\nLo 19144\nMn 1097\nMc 1113\nMe 0\nNd 7577\nNl 0\nNo 0\nPc 0\nPd 184\nPs 164\nPe 164\n\
                  Pi 165\nPf 165\nPo 907\nSm 0\nSc 141\nSk 367\nSo 1606\nZs 21530\nZl 0\nZp 0\nCc 0\nCf 0\nCo 0\nCn 0\n";
    assert_eq!(interpreted(&["category", "text.txt"]), (0, counts.to_string(), String::new()));
    assert_eq!(compiled(&["category", "text.txt"]), (0, counts.to_string(), String::new()));
    let lines = (0, "lines 1907\n".to_string(), String::new());
    assert_eq!(interpreted(&["nfd", "text.txt", "interpreted.nfd"]), lines);
    assert_eq!(compiled(&["nfd", "text.txt", "compiled.nfd"]), lines);
    let decomposed = std::fs::read(dir.join("compiled.nfd")).unwrap();
    assert_eq!(std::fs::read(dir.join("interpreted.nfd")).unwrap(), decomposed, "the same NFD, interpreted and compiled");
    assert_eq!(decomposed.len(), 241_608, "as many bytes as Python's NFD");
    assert_eq!(compiled(&["check", "text.txt"]), (0, "lines 1907\nnormalized 1907\n".to_string(), String::new()));
    assert_eq!(interpreted(&["check", "compiled.nfd"]), (0, "lines 1907\nnormalized 0\n".to_string(), String::new()));
    assert_eq!(interpreted(&["nfc", "compiled.nfd", "interpreted.nfc"]), lines);
    assert_eq!(compiled(&["nfc", "interpreted.nfd", "compiled.nfc"]), lines);
    assert_eq!(std::fs::read(dir.join("interpreted.nfc")).unwrap(), text, "back in NFC, interpreted");
    assert_eq!(std::fs::read(dir.join("compiled.nfc")).unwrap(), text, "back in NFC, compiled");
    assert_eq!(compiled(&["check", "missing.txt"]).0, 1, "a missing file");
    assert_eq!(compiled(&["nfkc", "text.txt", "x"]).0, 2, "a wrong use");

    // The kinds of character and the look at bytes (choice 4304), as the versions in Go and in Rust print them.
    std::fs::write(dir.join("kinds.txt"), "şehir ΛΌΓΟΣ 日本 ٣ 42\u{a0}Ünlü\r\n\n").unwrap();
    std::fs::write(dir.join("bytes.bin"), b"one\ncaf\xc3\xa9\nca\xe9\nlast").unwrap();
    let cases: [(&[&str], &str); 3] = [
        (&["kinds", "kinds.txt"], "upper 6\nlower 8\nnumbers 3\nspaces 5\n"),
        (&["utf8", "0", "2", "bytes.bin"], "asked 8\nvalid 6\nbytes 28\n"),
        (&["utf8", "5", "1", "bytes.bin"], "asked 2\nvalid 1\nbytes 10\n"),
    ];
    for (args, expected) in cases {
        assert_eq!(interpreted(args), (0, expected.to_string(), String::new()), "{args:?}, interpreted");
        assert_eq!(compiled(args), (0, expected.to_string(), String::new()), "{args:?}, compiled");
    }
    assert_eq!(compiled(&["utf8", "0", "often", "bytes.bin"]).0, 2, "a wrong number");

    // The shapes of the second inputs: each is a text in NFC, and every word of `marks` is another in NFD.
    for shape in ["marks", "cases", "short"] {
        let made = Command::new(&maker).args(["1", "7", shape]).current_dir(&dir).stdin(Stdio::null()).finished();
        assert!(made.status.success(), "{shape}");
        let text = String::from_utf8(made.stdout).unwrap();
        let first: String = text.lines().take(200).flat_map(|l| [l, "\n"]).collect();
        std::fs::write(dir.join("shape.txt"), &first).unwrap();
        assert_eq!(compiled(&["check", "shape.txt"]).1, "lines 200\nnormalized 200\n", "{shape}");
        if shape == "marks" {
            std::fs::write(dir.join("words.txt"), first.split_whitespace().flat_map(|w| [w, "\n"]).collect::<String>()).unwrap();
            assert_eq!(compiled(&["nfd", "words.txt", "words.nfd"]).0, 0);
            assert!(compiled(&["check", "words.nfd"]).1.ends_with("\nnormalized 0\n"), "every word changes");
        }
    }
    let wrong = Command::new(&maker).args(["1", "7", "long"]).current_dir(&dir).stdin(Stdio::null()).finished();
    assert_eq!(wrong.status.code(), Some(2), "a shape that is none");
}

/// A trial of `trials/std/<module>` built in `dir`: its source, and the program compiled from it
/// with `--release`.
fn std_trial(dir: &Path, module: &str) -> (String, String) {
    let trials = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("trials");
    let source = trials.join("std").join(module).join("sg").join(format!("{module}.sg")).to_string_lossy().into_owned();
    let built = program(dir, module).to_string_lossy().into_owned();
    assert_eq!(ran(&sg(dir, &["build", &source, "--release", "-o", &built])), (0, String::new(), String::new()));
    (source, built)
}

/// The trial of the programs that `std` starts (choices 4047, 4323), run small: the SG program, interpreted and compiled, prints as many
/// runs and as many bytes as the programs of the system wrote, stops one that is not done in time, and ends with 1 when one failed.
#[test]
fn the_trial_of_process() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_trial_of_process");
    let (source, built) = std_trial(&dir, "process");
    // `true`, `echo`, `cat`, `head`, `wc` and `sleep` are programs of Linux and macOS.
    if cfg!(windows) {
        return;
    }
    std::fs::write(dir.join("few.txt"), "one\r\ntwo\n\nşehir").unwrap();
    std::fs::write(dir.join("latin.txt"), b"caf\xe9\n").unwrap();
    // The arguments, the exit code, what is printed, and what the error holds.
    let cases: [(&[&str], i32, &str, &str); 20] = [
        (&["run", "3", "0"], 0, "runs 3\npages 0\n", ""),
        (&["run", "3", "5"], 0, "runs 3\npages 1280\n", ""),
        (&["output", "11"], 0, "runs 11\nbytes 78\n", ""),
        (&["output", "2", "few.txt"], 0, "runs 2\nbytes 32\n", ""),
        (&["output", "1", "missing.txt"], 1, "", "missing.txt"),
        (&["output", "1", "latin.txt"], 1, "", "invalid text at byte 3"),
        (&["many", "11", "4"], 0, "runs 11\nbytes 78\n", ""),
        // As many at once as the trial is measured with. On Linux the stacks of 64 tasks were one piece of memory to a `fork`
        // of the interpreter, longer than the memory of the machine, which refused it (`ENOMEM`; choice 4332).
        (&["many", "200", "64"], 0, "runs 200\nbytes 1690\n", ""),
        (&["read", "1"], 0, "bytes 1048576\n", ""),
        (&["lines", "few.txt"], 0, "lines 4\nbytes 12\n", ""),
        (&["lines", "missing.txt"], 1, "", "missing.txt"),
        (&["pipe", "1", "65536"], 0, "bytes 1048576\n", ""),
        (&["pipe", "1", "4096"], 0, "bytes 1048576\n", ""),
        (&["pipe", "0", "4096"], 0, "bytes 0\n", ""),
        (&["pipeline", "3", "100"], 0, "runs 3\nbytes 300\n", ""),
        (&["pipeline", "1", "2000000"], 0, "runs 1\nbytes 2000000\n", ""),
        (&["limit", "3", "60000", "0"], 0, "done 3\nstopped 0\n", ""),
        (&["limit", "3", "20", "600"], 0, "done 0\nstopped 3\n", ""),
        (&["many", "10", "0"], 2, "", "usage: "),
        (&["limit", "10", "20"], 2, "", "usage: "),
    ];
    for (args, code, expected, why) in cases {
        let mut words = vec![source.as_str()];
        words.extend_from_slice(args);
        let interpreted = ran(&sg(&dir, &words));
        let compiled = ran(&Command::new(&built).args(args).current_dir(&dir).stdin(Stdio::null()).finished());
        for (way, (exit, printed, error)) in [("interpreted", interpreted), ("compiled", compiled)] {
            assert_eq!((exit, printed.as_str()), (code, expected), "{args:?}, {way}: {error}");
            assert!(error.contains(why) && error.is_empty() == why.is_empty(), "{args:?}, {way}: {error}");
        }
    }
}

/// Forty tasks begun one after another, each of which starts a program (the test of
/// `programs_start_beside_tasks_begun_at_once`).
#[cfg(target_os = "linux")]
const AT_ONCE: &str = r#"async Result<string, ProcessError> output(string word) {
    var command = Command("echo")
    command.arg(word)
    var text = try await command.outputAsync()
    return Ok(text.trim().clone())
}

async void main() {
    var many = List<Task<Result<string, ProcessError>>>()
    for i in 0..40 {
        many.add(output($"{i}".toString()))
    }
    var sum = 0
    for one in await Task.whenAll(many) {
        match one {
            Ok(number) => sum += int.parse(number) ?? 1000
            Error(cause) => print($"{cause}")
        }
    }
    print($"sum {sum}")
}
"#;

/// On Linux the interpreter starts a program beside tasks that were begun just before, on one core too: there the first
/// task had the turn before the thread of any other had run and closed the lowest page of its stack, the forty stacks were
/// one piece of memory of 40 GB, and a machine with less memory and swap refused the first programs (`ENOMEM`, "system
/// error 12"). The start of a program waits for those pages (choice 4551). `taskset` keeps the interpreter on the first
/// core this process may use.
#[cfg(target_os = "linux")]
#[test]
fn programs_start_beside_tasks_begun_at_once() {
    let dir = work("programs_start_beside_tasks_begun_at_once");
    std::fs::write(dir.join("main.sg"), AT_ONCE).unwrap();
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let allowed = status.lines().find_map(|line| line.strip_prefix("Cpus_allowed_list:")).unwrap().trim();
    let core = allowed.split([',', '-']).next().unwrap();
    for _ in 0..5 {
        let out = Command::new("taskset").args(["-c", core, env!("CARGO_BIN_EXE_sg"), "main.sg"]).current_dir(&dir).stdin(Stdio::null()).finished();
        assert_eq!(ran(&out), (0, "sum 780\n".to_string(), String::new()), "on core {core}");
    }
}

/// The trial of `std`'s files and folders (choice 4321), run small on a folder of 120 files, some of them empty and one
/// in a folder past ASCII: the SG program, interpreted and compiled, reads as many bytes as were written there whole, awaited and
/// inside a root, sees the names, the folders and the files that are not there, and leaves behind the files, the lines and the copies
/// it should, and nothing of the folders it deleted.
#[test]
fn the_trial_of_files() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_trial_of_files");
    let (source, built) = std_trial(&dir, "files");
    let mut held = Vec::new();
    for i in 0..120 {
        let name = if i == 7 { "şehir/日本/7.txt".to_string() } else { format!("{}/{i}.txt", i / 50) };
        held.push((name, format!("line {i} é\r\n").repeat(i % 40)));
    }
    let listed: String = held.iter().map(|(name, _)| format!("{name}\n")).collect();
    for (name, text) in &held {
        let path = dir.join("in/files").join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    std::fs::write(dir.join("in/files.txt"), &listed).unwrap();
    std::fs::create_dir_all(dir.join("gone")).unwrap();
    std::fs::write(dir.join("gone/files.txt"), "a.txt\nb.txt\n").unwrap();
    std::fs::create_dir_all(dir.join("gone/files")).unwrap();
    std::fs::write(dir.join("gone/files/b.txt"), "12345").unwrap();
    let text = "one ERROR\r\ntwo café\n\nERROR three\nlast".to_string();
    std::fs::write(dir.join("text.log"), &text).unwrap();
    let numbers: Vec<u8> = (0..100_000u32).map(|i| (i * 7 % 251) as u8).collect();
    std::fs::write(dir.join("numbers.bin"), &numbers).unwrap();
    let bytes: usize = held.iter().map(|(_, text)| text.len()).sum();
    // What `random` adds up, the first and the last byte of each place.
    let places = |count: usize, size: usize, rising: bool| {
        let (mut x, mut place, mut sum) = (1usize, 0, 0usize);
        for _ in 0..count {
            x = x * 48271 % 2147483647;
            place = if rising { place + 1 + x % 16 } else { x } % (numbers.len() / size);
            sum += usize::from(numbers[place * size]) + usize::from(numbers[place * size + size - 1]);
        }
        format!("reads {count}\nbytes {}\nsum {sum}\n", count * size)
    };
    let letters = |from: usize, length: usize| (from..from + length).map(|i| (b'a' + (i % 26) as u8) as char).collect::<String>();
    for (way, first) in [("interpreted", vec![source.as_str()]), ("compiled", vec![])] {
        let run = |args: &[&str], input: &str| {
            let mut command = if way == "compiled" { Command::new(&built) } else { Command::new(env!("CARGO_BIN_EXE_sg")) };
            command.args(&first).args(args).current_dir(&dir);
            std::fs::write(dir.join("input"), input).unwrap();
            ran(&command.stdin(std::fs::File::open(dir.join("input")).unwrap()).finished())
        };
        let says = |args: &[&str], expected: String| assert_eq!(run(args, ""), (0, expected, String::new()), "{args:?}, {way}");
        let both = format!("files 240\nbytes {}\n", bytes * 2);
        says(&["small", "in", "2"], both.clone());
        says(&["root", "in", "2"], both.clone());
        says(&["async", "in", "7", "2"], both);
        says(&["info", "in", "1"], format!("files 120\nmissing 0\nbytes {bytes}\n"));
        says(&["info", "gone", "2"], "files 2\nmissing 2\nbytes 10\n".to_string());
        says(&["walk", "in/files", "1"], format!("files 120\nfolders 5\nbytes {bytes}\n"));
        // The folders `0`, `1`, `2` and `şehir`, in this order: 49, 50 and 20 files, and a folder of one name.
        let names: usize = held.iter().map(|(name, _)| if name.starts_with('ş') { "日本".len() } else { name.len() - 2 }).sum();
        says(&["list", "in/files", "1"], format!("names 120\nbytes {names}\nfolders 1\nthe last from and to 日本 日本\n"));
        says(&["lines", "text.log", "2"], "lines 10\nbytes 66\nlongest 11\n".to_string());
        says(&["random", "numbers.bin", "500", "4096", "any"], places(500, 4096, false));
        says(&["random", "numbers.bin", "500", "64", "rising"], places(500, 64, true));
        assert_eq!(run(&["filter", "ERROR"], &text), (0, "one ERROR\nERROR three\n".to_string(), String::new()), "{way}");
        let out = dir.join(way);
        let name = |rest: &str| format!("{way}/{rest}");
        says(&["write", "130", "1000", &name("write")], "files 130\n".to_string());
        assert_eq!(std::fs::read_to_string(out.join("write/1/129.txt")).unwrap(), letters(129 % 26, 1000), "{way}");
        assert_eq!(std::fs::read_dir(out.join("write/0")).unwrap().count(), 100, "{way}");
        says(&["write-lines", "300", "30", &name("lines")], "lines 300\n".to_string());
        let lines: String = (0..300).map(|i| format!("{i} {} {}\n", letters(0, 30), i * 48271 % 1000003)).collect();
        assert_eq!(std::fs::read_to_string(out.join("lines")).unwrap(), lines, "{way}");
        says(&["copy", "in", &name("copy")], "files 120\n".to_string());
        for (i, (_, text)) in held.iter().enumerate() {
            assert_eq!(std::fs::read_to_string(out.join(format!("copy/{i}.txt"))).unwrap(), *text, "{i}, {way}");
        }
        says(&["tree", "3", "4", &name("tree")], "folders 12\nthere still false\n".to_string());
        assert!(!out.join("tree").exists(), "{way}");
        says(&["save", "28", "50", &name("save")], "saved 28\n".to_string());
        assert_eq!(std::fs::read_to_string(out.join("save/settings.json")).unwrap(), letters(1, 50), "{way}");
        assert_eq!(std::fs::read_dir(out.join("save")).unwrap().count(), 1, "{way}");
        for missing in [&["small", "gone", "1"][..], &["root", "gone", "1"], &["async", "gone", "2", "1"], &["lines", "missing", "1"], &["list", "missing", "1"]] {
            assert_eq!(run(missing, "").0, 1, "{missing:?}, {way}");
        }
        for wrong in [&[][..], &["small", "in"], &["small", "in", "0"], &["glue", "in", "1"], &["random", "numbers.bin", "1", "1", "up"]] {
            assert_eq!(run(wrong, "").0, 2, "{wrong:?}, {way}");
        }
    }
}

/// The trial of `std`'s calendar and clocks (choices 1667, 1668, 4307), run small: the SG program,
/// interpreted and compiled, writes 1,000 moments as `chrono` does, reads seven moments of RFC 3339
/// (before 1970, with offsets of either sign and fractions of one to nine digits) to the seconds
/// `chrono` reads, writes and reads the dates of HTTP as Go and the crate `httpdate` do, refusing the
/// same texts, and, where the system has the time zones, sees 1,000 moments in Istanbul and as many in
/// New York as `chrono` sees them. The moments of a log that `trials/inputs/time.sg` makes are in order.
#[test]
fn the_trial_of_time() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_trial_of_time");
    let (source, built) = std_trial(&dir, "time");
    std::fs::write(
        dir.join("moments.txt"),
        "1970-01-01T00:00:00Z\n1969-12-31T23:59:59.999999999Z\n2026-11-21T23:30:05.5+03:00\n1900-01-01T00:00:00-14:00\n\
         2199-12-31T23:59:59.123456789+14:00\n2000-02-29T12:00:00.01-05:45\n1987-03-14T22:05:41.0274+05:45\n",
    )
    .unwrap();
    let compiled_in = |zone: &str, args: &[&str]| {
        ran(&Command::new(&built).args(args).env("TZ", zone).current_dir(&dir).stdin(Stdio::null()).finished())
    };
    let interpreted_in = |zone: &str, args: &[&str]| {
        let mut words = vec![source.as_str()];
        words.extend_from_slice(args);
        ran(&Command::new(env!("CARGO_BIN_EXE_sg")).args(words).env("TZ", zone).current_dir(&dir).stdin(Stdio::null()).finished())
    };
    let compiled = |args: &[&str]| compiled_in("Europe/Istanbul", args);
    let interpreted = |args: &[&str]| interpreted_in("Europe/Istanbul", args);
    let cases: [(&[&str], &str); 7] = [
        (&["format", "1000", "mixed"], "moments 1000\ncharacters 25273\nsum 53997\n"),
        (&["format", "1000", "whole"], "moments 1000\ncharacters 20000\nsum 54689\n"),
        (&["parse", "moments.txt"], "lines 7\nseconds 8339006144\nnanoseconds 1660856788\noffsets 10800\n"),
        (&["clock", "1000", "steady"], "reads 1000\nforward true\n"),
        (&["clock", "1000", "wall"], "reads 1000\nnear true\n"),
        (&["http-date", "1000", "good"], "dates 1000\nrefused 0\nseconds 1445791243858\ncharacters 29000\nsum 60193\n"),
        (&["http-date", "1024", "mixed"], "dates 1024\nrefused 256\nseconds 1116694859376\ncharacters 22272\nsum 46129\n"),
    ];
    for (args, expected) in cases {
        assert_eq!(interpreted(args), (0, expected.to_string(), String::new()), "{args:?}, interpreted");
        assert_eq!(compiled(args), (0, expected.to_string(), String::new()), "{args:?}, compiled");
    }
    // `TZ` names a zone of the tz database only where the system has one (not on Windows).
    let zones = [
        ("Europe/Istanbul", "far", "moments 1000\noffsets 9839376\nparts 2111618\n"),
        ("America/New_York", "near", "moments 1000\noffsets -15602400\nparts 2088618\n"),
    ];
    for (zone, span, expected) in zones {
        let local = compiled_in(zone, &["local", "1000", span]);
        assert_eq!(interpreted_in(zone, &["local", "1000", span]), local, "{zone}, interpreted and compiled");
        if Path::new("/usr/share/zoneinfo").join(zone).exists() {
            assert_eq!(local, (0, expected.to_string(), String::new()), "{zone}");
        }
    }
    // The first megabyte of a log: 24 letters a line, each moment no earlier than the last.
    let input = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("trials/inputs/time.sg");
    let maker = program(&dir, "time-input").to_string_lossy().into_owned();
    assert_eq!(ran(&sg(&dir, &["build", &input.to_string_lossy(), "--release", "-o", &maker])), (0, String::new(), String::new()));
    let made = Command::new(&maker).args(["1", "2", "log"]).current_dir(&dir).stdin(Stdio::null()).finished();
    let lines: Vec<&[u8]> = made.stdout.strip_suffix(b"\n").unwrap().split(|&b| b == b'\n').collect();
    assert!(lines.is_sorted() && lines.iter().all(|line| line.len() == 24 && line.ends_with(b"Z")), "{} lines", lines.len());
    std::fs::write(dir.join("log.txt"), &made.stdout).unwrap();
    let read = compiled(&["parse", "log.txt"]);
    assert!(read.0 == 0 && read.1.starts_with(&format!("lines {}\n", lines.len())) && read.1.ends_with("offsets 0\n"), "{read:?}");
    assert_eq!(compiled(&["parse", "missing.txt"]).0, 1, "a missing file");
    std::fs::write(dir.join("bad.txt"), "2026-11-21T23:30:05Z\n2026-02-30T00:00:00Z\n").unwrap();
    let bad = compiled(&["parse", "bad.txt"]);
    assert_eq!(bad.0, 1, "not a moment");
    assert!(bad.2.contains("line 2"), "{bad:?}");
    for wrong in [&["format", "many", "mixed"][..], &["format", "10"], &["clock", "10", "near"], &["http-date", "10", "whole"]] {
        assert_eq!(compiled(wrong).0, 2, "a wrong use: {wrong:?}");
    }
}

/// The trials of `std`'s command line, environment and paths (choices 1795-1802, 4322), run small: the SG programs,
/// interpreted and compiled, print what those of Go and Rust print for the same words.
#[test]
fn the_trials_of_command_line_environment_and_path() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_trials_of_command_line_environment_and_path");
    for module in ["command_line", "environment", "path"] {
        let (source, built) = std_trial(&dir, module);
        let compiled = |args: &[&str]| {
            let mut command = Command::new(&built);
            command.args(args).env("SG_TRIAL_TEXT", "/usr/bin:/home/ayşe/bin").env_remove("SG_TRIAL_MISSING");
            #[cfg(unix)]
            command.env("SG_TRIAL_BYTES", <std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(b"caf\xe9"));
            ran(&command.current_dir(&dir).stdin(Stdio::null()).finished())
        };
        let interpreted = |args: &[&str]| {
            let mut command = Command::new(env!("CARGO_BIN_EXE_sg"));
            command.arg(&source).args(args).env("SG_TRIAL_TEXT", "/usr/bin:/home/ayşe/bin").env_remove("SG_TRIAL_MISSING");
            #[cfg(unix)]
            command.env("SG_TRIAL_BYTES", <std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(b"caf\xe9"));
            ran(&command.current_dir(&dir).stdin(Stdio::null()).finished())
        };
        let mut cases: Vec<(Vec<&str>, &str)> = match module {
            "command_line" => vec![
                (
                    vec!["-vfn", "--level=9", "-o", "out.zip", "zip", "src", "-xa*.tmp", "--exclude", "*.log", "notes.txt", "--", "-odd.txt", "-"],
                    "verbose true\nquiet false\nforce true\ndry-run true\noutput out.zip\nlevel 9\nexclude 2 a*.tmp *.log\n\
                     format zip\nfolder src\nfiles 3 18 notes.txt -\n",
                ),
                (
                    vec!["tar", "docs", "--", "--not-an-option", "-"],
                    "verbose false\nquiet false\nforce false\ndry-run false\noutput none\nlevel none\nexclude 0\n\
                     format tar\nfolder docs\nfiles 2 16 --not-an-option -\n",
                ),
            ],
            "environment" => vec![
                (vec!["get", "SG_TRIAL_TEXT", "SG_TRIAL_MISSING"], "SG_TRIAL_TEXT /usr/bin:/home/ayşe/bin\nSG_TRIAL_MISSING missing\n"),
                (vec!["read", "SG_TRIAL_TEXT", "1000"], "reads 1000\nbytes 24000\n"),
            ],
            _ => vec![
                (vec!["push", "1000", "usual"], "paths 1000\nbytes 23484\nnames 8970\nextensions 3175 in 821\nfolders 13514\n"),
                (vec!["join", "1000", "usual"], "paths 1000\nbytes 23484\nnames 8970\nextensions 3175 in 821\nfolders 13514\n"),
                (vec!["push", "1000", "deep"], "paths 1000\nbytes 275806\nnames 19049\nextensions 3500 in 861\nfolders 255757\n"),
                (vec!["join", "1000", "deep"], "paths 1000\nbytes 275806\nnames 19049\nextensions 3500 in 861\nfolders 255757\n"),
                (vec!["inside", "2000", "usual"], "names 2000\nrefused 192\nbytes 65646\n"),
                (vec!["inside", "2000", "deep"], "names 2000\nrefused 166\nbytes 527410\n"),
            ],
        };
        // A path is joined with `\` on Windows, and a variable there holds UTF-16.
        if cfg!(unix) && module == "path" {
            cases.push((
                vec!["show", "logs/report.txt", "/report.txt", "café/日本.tar.gz", "./build.sg"],
                "logs/report.txt: report.txt .txt logs logs/report.txt/more.txt\n/report.txt: report.txt .txt / /report.txt/more.txt\n\
                 café/日本.tar.gz: 日本.tar.gz .gz café café/日本.tar.gz/more.txt\n./build.sg: build.sg .sg . ./build.sg/more.txt\n",
            ));
            cases.push((
                vec!["safe", "2026/report.txt", "../report.txt", "/etc/passwd", "a/../../report.txt", ""],
                "2026/report.txt: /srv/uploads/2026/report.txt\n../report.txt: refused\n/etc/passwd: refused\na/../../report.txt: refused\n: refused\n",
            ));
        }
        if cfg!(unix) && module == "environment" {
            // Not UTF-8: the byte 0xE9 comes as U+10FFE9 (choice 1950).
            cases.push((vec!["get", "SG_TRIAL_BYTES"], "SG_TRIAL_BYTES caf\u{10FFE9}\n"));
        }
        for (args, expected) in &cases {
            assert_eq!(interpreted(args), (0, expected.to_string(), String::new()), "{module} {args:?}, interpreted");
            assert_eq!(compiled(args), (0, expected.to_string(), String::new()), "{module} {args:?}, compiled");
        }
        let wrong: &[&str] = match module {
            "command_line" => &["--verbos", "zip", "src"],
            "environment" => &["read", "SG_TRIAL_TEXT", "many"],
            _ => &["push", "1000", "wide"],
        };
        assert_eq!(compiled(wrong).0, 2, "{module}: a wrong use");
        assert_eq!(interpreted(wrong).0, 2, "{module}: a wrong use, interpreted");
    }
}

/// The trial of `std`'s random numbers (choices 1667, 1669, 4315, 4318), run small, interpreted and compiled.
/// What it prints does not depend on the numbers drawn; that they are those of the reference code
/// of xoshiro256** seeded with SplitMix64, as `rand_xoshiro`'s, is held by `ok_random_seeded`.
#[test]
fn the_trial_of_random() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_trial_of_random");
    let (source, built) = std_trial(&dir, "random");
    let compiled = |args: &[&str]| ran(&Command::new(&built).args(args).current_dir(&dir).stdin(Stdio::null()).finished());
    let interpreted = |args: &[&str]| {
        let mut words = vec![source.as_str()];
        words.extend_from_slice(args);
        ran(&sg(&dir, &words))
    };
    let cases: [(&[&str], &str); 13] = [
        (&["numbers", "1000"], "numbers 1000\nbits near half true\n"),
        (&["mixed", "1000"], "rounds 1000\ndice near true\nhits near true\nheads near true\n"),
        (&["range", "1000", "thousand"], "numbers 1000\nbars 1000\nevery bar near true\n"),
        (&["range", "1000", "wide"], "numbers 1000\nbars 1000\nevery bar near true\n"),
        (&["fill", "1", "65536"], "bytes 1048576\nmean near true\n"),
        (&["fill", "1", "64"], "bytes 1048576\nmean near true\n"),
        (&["doubles", "1000"], "numbers 1000\nmean near true\n"),
        (&["pi", "1000"], "points 1000\ninside near true\n"),
        (&["shuffle", "1000", "1"], "items 1000\ntimes 1\nsum 499500\nstayed near true\n"),
        (&["shuffle", "52", "100"], "items 52\ntimes 100\nsum 132600\nstayed near true\n"),
        (&["tokens", "10", "32"], "tokens 10\ncharacters 640\nhex true\n"),
        (&["tokens", "10", "16"], "tokens 10\ncharacters 320\nhex true\n"),
        (&["codes", "1000", "6"], "codes 1000\nevery first digit near true\n"),
    ];
    for (args, expected) in cases {
        assert_eq!(interpreted(args), (0, expected.to_string(), String::new()), "{args:?}, interpreted");
        assert_eq!(compiled(args), (0, expected.to_string(), String::new()), "{args:?}, compiled");
    }
    assert_eq!(compiled(&["codes", "1000", "12"]), (0, "codes 1000\nevery first digit near true\n".to_string(), String::new()));
    for wrong in [&["numbers", "many"][..], &["range", "1000"], &["fill", "1", "3"], &["codes", "1000", "8"], &["tokens", "10", "0"]] {
        assert_eq!(compiled(wrong).0, 2, "{wrong:?}, a wrong use");
    }
}

/// The trial of `core` (choice 4059), run small, interpreted and compiled: each operation, 60 items twice, gives the
/// number its versions in Go and in Rust give, and the two programs print what theirs print.
#[test]
fn the_trial_of_core() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_trial_of_core");
    std::fs::write(dir.join("t.log"), "2026-11-01T00:00:02Z INFO  ada39@example.com PUT /api/items/710 in 762 ms: lock Größe\r\n2026-11-01T00:00:03Z TRACE alan46@example.com GET /login3497 in 809 ms: fetched 日本\nnot a line of a log\n2026-11-01T00:00:03Z INFO  ada39@example.com GET /api/items/710 in 12 ms:\n").unwrap();
    std::fs::write(dir.join("rows.csv"), "1,ada,Köln,5,late & paid\n2,a,b\n3,\"a \"\"b\"\", c\",\"d\ne\",1234567,<b>\n\n4,a,b,five,c\n5,'x',b,10,\"\"").unwrap();
    let operations = [
        ("list-add", "180"), ("list-remove-last", "3540"), ("list-insert", "84"), ("list-remove-at", "2640"),
        ("list-index", "3952"), ("list-loop", "3540"), ("list-index-of", "117"), ("list-clone", "61"), ("list-clone-texts", "30"),
        ("sort-numbers", "-103113318269789656"), ("sort-sorted", "-441608026057"), ("sort-texts", "214"), ("sort-records", "181"),
        ("sort-nearly-sorted", "218"), ("map-add", "121"), ("map-find", "3540"), ("map-miss", "120"), ("map-remove", "3540"),
        ("map-loop", "3540"), ("map-count", "60"), ("map-add-texts", "121"), ("map-find-texts", "3540"), ("set-add", "50"),
        ("text-write", "746"), ("text-join", "3528"), ("text-find", "700"), ("text-split", "568"), ("text-replace", "714"),
        ("text-upper", "834"), ("text-characters", "66359"), ("text-to-number", "4226557040169281084"),
        ("text-from-number", "1296"), ("text-compare", "121"), ("owner-new", "3540"), ("shared-new", "3540"),
        ("shared-share", "864"),
    ];
    let mut cases: Vec<(Vec<&str>, i32, String)> = operations.iter().map(|&(name, answer)| (vec![name, "60", "2"], 0, format!("{answer}\n"))).collect();
    let programs: [(&[&str], i32, &str); 6] = [
        (&["summary", "t.log"], 0, "4 lines, 1 wrong, 2 paths, 2 users\n/login3497 1 809 809 809\n/api/items/710 2 774 12 12\nada39@example.com 2\nalan46@example.com 1\n"),
        (&["page", "rows.csv"], 0, "<table>\n<tr id=\"1\"><td>ada</td><td>Köln</td><td>0.05</td><td>late &amp; paid</td></tr>\n<tr id=\"3\"><td>a &#34;b&#34;, c</td><td>d\ne</td><td>12345.67</td><td>&lt;b&gt;</td></tr>\n<tr id=\"5\"><td>&#39;x&#39;</td><td>b</td><td>0.10</td><td></td></tr>\n</table>\n<p>3 rows, 2 wrong, 12345.82 in all</p>\n"),
        (&["summary", "missing.log"], 1, ""),
        (&["list-paint", "60", "2"], 2, ""),
        (&["list-add", "0", "1"], 2, ""),
        (&[], 2, ""),
    ];
    cases.extend(programs.iter().map(|&(words, code, answer)| (words.to_vec(), code, answer.to_string())));
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("trials").join("core").join("sg");
    run_both_ways(&dir, &source, "core", &cases);
}

/// The service of `core` that lives long (choice 4076), told on its input what to do, interpreted and compiled: it
/// answers what its versions in Go and in Rust answer (`python3 trials/memory.py --check` holds the three to one another).
#[test]
fn the_trial_of_a_service_that_lives_long() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_trial_of_a_service_that_lives_long");
    std::fs::write(dir.join("turns.txt"), "fill\nserve\nexpire\nfill\nserve\nexpire\n").unwrap();
    std::fs::write(dir.join("wrong.txt"), "fill\nnap\n").unwrap();
    std::fs::write(dir.join("none.txt"), "").unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("trials").join("core").join("sg");
    let source = source.to_string_lossy().into_owned();
    let built = program(&dir, "core").to_string_lossy().into_owned();
    assert_eq!(ran(&sg(&dir, &["build", &source, "--release", "-o", &built])), (0, String::new(), String::new()));
    let cases: [(&[&str], &str, i32, &str); 6] = [
        (&["100", "300", "scattered"], "turns.txt", 0, "ready\n100 sessions\n436581 bytes, 0 unknown\n90 gone, 10 left\n100 sessions\n442196 bytes, 0 unknown\n90 gone, 10 left\n"),
        (&["200", "400", "newest"], "turns.txt", 0, "ready\n200 sessions\n590520 bytes, 0 unknown\n180 gone, 20 left\n200 sessions\n590578 bytes, 0 unknown\n180 gone, 20 left\n"),
        (&["100", "1", "newest"], "wrong.txt", 2, "ready\n100 sessions\n"),
        (&["105", "1", "newest"], "none.txt", 2, ""),
        (&["79190", "1", "newest"], "none.txt", 2, ""),
        (&["100", "1", "oldest"], "none.txt", 2, ""),
    ];
    let interpreter = env!("CARGO_BIN_EXE_sg");
    for (words, input, code, expected) in cases {
        for (way, mut command) in [("interpreted", Command::new(interpreter)), ("compiled", Command::new(&built))] {
            if way == "interpreted" {
                command.arg(&source);
            }
            command.arg("sessions").args(words).current_dir(&dir).stdin(std::fs::File::open(dir.join(input)).unwrap());
            let (exit, printed, error) = ran(&command.finished());
            assert_eq!((exit, error.is_empty()), (code, code == 0), "{words:?} {input}, {way}: {error}");
            assert_eq!(printed, expected, "{words:?} {input}, {way}");
        }
    }
}

/// The trial of `tasks` (choice 4093), run small, interpreted and compiled: each operation, given a number of tasks and of
/// rounds, gives the number its versions in Go and in Rust give, and so does the log summed up on every core.
#[test]
fn the_trial_of_tasks() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_trial_of_tasks");
    std::fs::write(dir.join("t.log"), "2026-11-01T00:00:02Z INFO  ada39@example.com PUT /api/items/710 in 762 ms: lock Größe\r\n2026-11-01T00:00:03Z TRACE alan46@example.com GET /login3497 in 809 ms: fetched 日本\nnot a line of a log\n2026-11-01T00:00:03Z INFO  ada39@example.com GET /api/items/710 in 12 ms:\n").unwrap();
    let operations = [
        ("run", "5", "2", "5056"), ("run-all", "2", "1", "1258"), ("start-many", "100", "2", "101232"), ("tree", "100", "2", "9900"),
        ("call", "50", "2", "9105818511958399379"), ("group", "1500", "1", "763841"), ("when-any", "20", "2", "20632"),
        ("ping-pong", "3", "20", "63"), ("stream", "5", "500", "124750"), ("many-senders", "4", "100", "79800"),
        ("workers", "4", "200", "102613"), ("select", "5", "200", "59700"), ("delay-many", "20", "1", "10316"),
        ("delay-short", "3", "5", "15"), ("timeout", "3", "20", "63"), ("cancel", "50", "2", "48758"),
        ("lock-alone", "50", "2", "4238608162735194721"), ("lock-shared", "4", "200", "319600"), ("lock-work", "4", "200", "1394185634939138172"), ("lock-map", "4", "200", "36038545"),
        ("atomic-shared", "4", "200", "800"), ("lock-when", "5", "200", "19900"),
        ("await-when", "5", "200", "19900"),
    ];
    let mut cases: Vec<(Vec<&str>, i32, String)> = operations.iter().map(|&(name, count, rounds, answer)| (vec![name, count, rounds], 0, format!("{answer}\n"))).collect();
    let programs: [(&[&str], i32, &str); 6] = [
        (&["summary", "t.log"], 0, "4 lines, 1 wrong, 2 paths, 2 users\n/login3497 1 809 809 809\n/api/items/710 2 774 12 12\nada39@example.com 2\nalan46@example.com 1\n"),
        (&["summary", "missing.log"], 1, ""),
        (&["paint", "60", "2"], 2, ""),
        (&["run", "0", "1"], 2, ""),
        (&["service", "0", "1", "long"], 2, ""),
        (&[], 2, ""),
    ];
    cases.extend(programs.iter().map(|&(words, code, answer)| (words.to_vec(), code, answer.to_string())));
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("trials").join("tasks").join("sg");
    run_both_ways(&dir, &source, "tasks", &cases);
    // The service tells how long its answers took on the standard error (choice 4095), which `trials/service.py` reads.
    for (kind, answers) in [("long", "50 answers, 2750320\n"), ("short", "50 answers, 2774752\n")] {
        let (exit, printed, error) = ran(&Command::new(program(&dir, "tasks")).args(["service", "50", "1", kind]).current_dir(&dir).stdin(Stdio::null()).finished());
        assert_eq!((exit, printed.as_str()), (0, answers), "{kind}: {error}");
        let numbers: Vec<u64> = error.split([' ', ',', '\n']).filter_map(|word| word.parse().ok()).collect();
        assert!(error.starts_with("microseconds: middle ") && numbers.len() == 4 && numbers.is_sorted(), "{kind}: {error}");
    }
}

/// The programs of the public benchmark (choice 4060), run small, interpreted and compiled: each prints what the
/// benchmark's own programs in Rust and, where the processor rounds as Rust does, in Go print.
#[test]
fn the_trials_of_the_public_benchmark() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_trials_of_the_public_benchmark");
    let cases: [(&str, &[&str], &str); 10] = [
        ("binarytrees", &["6"], "stretch tree of depth 7\t check: 255\n64\t trees of depth 4\t check: 1984\n16\t trees of depth 6\t check: 2032\nlong lived tree of depth 6\t check: 127\n"),
        ("coro-prime-sieve", &["12"], "2\n3\n5\n7\n11\n13\n17\n19\n23\n29\n31\n37\n"),
        ("fannkuch-redux", &["6"], "49\nPfannkuchen(6) = 10\n"),
        ("fasta", &["20"], ">ONE Homo sapiens alu\nGGCCGGGCGCGGTGGCTCACGCCTGTAATCCCAGCACTTT\n>TWO IUB ambiguity codes\ncttBtatcatatgctaKggNcataaaSatgtaaaDcDRtBggDtctttataattcBgtcg\n>THREE Homo sapiens frequency\ntacgtgtagcctagtgtttgtgttgcgttatagtctatttgtggacacagtatggtcaaa\ntgacgtcttttgatctgacggcgttaacaaagatactctg\n"),
        ("http-server", &["10"], "55\n"),
        ("lru", &["10", "1000"], "74\n926\n"),
        ("mandelbrot", &["40"], "P4\n40 40\na10be2c76747003f3fafdd0dbeb3d5bc\n"),
        ("nbody", &["1000"], "-0.169075164\n-0.169087605\n"),
        ("nsieve", &["2"], "Primes up to    40000     4203\nPrimes up to    20000     2262\nPrimes up to    10000     1229\n"),
        ("spectral-norm", &["30"], "1.274118144\n"),
    ];
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("trials").join("public");
    let source = |program: &str| folder.join(program).join("sg").join(format!("{program}.sg"));
    for (program, words, answer) in cases {
        run_both_ways(&dir, &source(program), program, &[(words.to_vec(), 0, answer.to_string())]);
    }
    // What `fasta` writes is what `knucleotide` reads.
    let dna = ran(&Command::new(program(&dir, "fasta")).arg("200").current_dir(&dir).stdin(Stdio::null()).finished());
    std::fs::write(dir.join("dna.txt"), dna.1).unwrap();
    let counted = "T 31.200\nA 30.000\nC 19.500\nG 19.300\n\nTA 10.310\nTT 9.409\nAT 9.209\nAA 8.108\nAC 7.207\nTG 7.007\nGT 6.807\nCA 6.006\nCT 5.806\nGA 5.606\nAG 5.506\nTC 4.404\nGC 4.004\nCG 3.904\nCC 3.804\nGG 2.903\n\n8\tGGT\n2\tGGTA\n0\tGGTATT\n0\tGGTATTTTAATT\n0\tGGTATTTTAATTTATAGT\n";
    run_both_ways(&dir, &source("knucleotide"), "knucleotide", &[(vec!["dna.txt"], 0, counted.to_string())]);
    // The answer of the site itself.
    let sample = folder.join("json-serde").join("sample").to_string_lossy().into_owned();
    let written = "9f8a9edb47ee2f885325cdc8a18591f4\n80bf2dee6461725c8200bfced3c695b7\n";
    run_both_ways(&dir, &source("json-serde"), "json-serde", &[(vec![sample.as_str(), "10"], 0, written.to_string())]);
    let dna = ran(&Command::new(program(&dir, "fasta")).arg("2000").current_dir(&dir).stdin(Stdio::null()).finished());
    std::fs::write(dir.join("dna.txt"), dna.1).unwrap();
    // The site asks for 25,000, which the interpreter reads fifteen times in 10 s.
    let found = "agggtaaa|tttaccct 1\n[cgt]gggtaaa|tttaccc[acg] 0\na[act]ggtaaa|tttacc[agt]t 0\nag[act]gtaaa|tttac[agt]ct 0\nagg[act]taaa|ttta[agt]cct 3\naggg[acg]aaa|ttt[cgt]ccct 1\nagggt[cgt]aa|tt[acg]accct 0\nagggta[cgt]a|t[acg]taccct 1\nagggtaa[cgt]|[acg]ttaccct 2\n\n20411\n20000\n10807\n";
    run_both_ways(&dir, &source("regex-redux"), "regex-redux", &[(vec!["dna.txt"], 0, found.to_string())]);
}

/// Builds the program `source` as `name` and runs each case (its words, its exit code, what it prints) with the
/// interpreter and with the program built; one that ends with 0 says nothing on the standard error.
fn run_both_ways(dir: &Path, source: &Path, name: &str, cases: &[(Vec<&str>, i32, String)]) {
    let source = source.to_string_lossy().into_owned();
    let built = program(dir, name).to_string_lossy().into_owned();
    assert_eq!(ran(&sg(dir, &["build", &source, "--release", "-o", &built])), (0, String::new(), String::new()), "{name}");
    for (args, code, expected) in cases {
        let mut words = vec![source.as_str()];
        words.extend_from_slice(args);
        let interpreted = ran(&sg(dir, &words));
        let compiled = ran(&Command::new(&built).args(args).current_dir(dir).stdin(Stdio::null()).finished());
        for (way, (exit, printed, error)) in [("interpreted", interpreted), ("compiled", compiled)] {
            assert_eq!((exit, error.is_empty()), (*code, *code == 0), "{name} {args:?}, {way}: {error}");
            assert_eq!(&printed, expected, "{name} {args:?}, {way}");
        }
    }
}

/// The trials of `Uuid`, `Url`, `decimal` and `Regex` (choices 4042 to 4044, 4304, 4306, 4307), run small, interpreted
/// and compiled: each prints what its versions in Go and in Rust print. Every line that
/// `trials/inputs/access.sg` makes is one the pattern of an access log takes apart, every long one of
/// `trials/inputs/url.sg` is an address of 1 to 2 KB and a little, and the long amounts of `trials/inputs/decimal.sg`
/// add up to what Python's `decimal` gives.
#[test]
fn the_trials_of_uuid_url_decimal_and_regex() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_trials_of_uuid_url_decimal_and_regex");
    std::fs::write(dir.join("urls.txt"), "https://example.com/a%20b?x=1#top\nhttp://10.1.2.3:8080/\nhttps://a.io/\n").unwrap();
    let long = "https://[2001:db8::4a36:304c]:8443/campaigns/1/open?gclid=a-_9&ref=https%3A%2F%2Fshop.example.org%2F\n\
                https://example.com/a%20b?x=1#top\n";
    std::fs::write(dir.join("long-urls.txt"), long).unwrap();
    std::fs::write(dir.join("bad-urls.txt"), "https://exa mple.com/\n").unwrap();
    std::fs::write(dir.join("amounts.txt"), "12.50\n-7\n0.0375\n1000000\n").unwrap();
    std::fs::write(dir.join("long-amounts.txt"), "-7312.482915730164829105\n0.000000000000000001\n999999.123456789012\n").unwrap();
    std::fs::write(dir.join("bad-amounts.txt"), "1.2.3\n").unwrap();
    let log = "2026-11-01T00:00:02Z INFO  ada39@example.com PUT /api/items/710 in 762 ms: lock Größe\r\n\
               2026-11-01T00:00:03Z TRACE alan46@example.com GET /login3497 in 809 ms: fetched 日本\n";
    std::fs::write(dir.join("t.log"), log).unwrap();
    let access = "203.0.113.7 - ada39 [01/Nov/2026:00:00:02 +0000] \"GET /api/items/710 HTTP/1.1\" 200 5316 \"-\" \
                  \"Mozilla/5.0 (X11) AppleWebKit/537.36 (KHTML, like Gecko)\"\n\
                  198.51.100.20 - - [01/Nov/2026:00:00:03 +0000] \"HEAD /health?n=1 HTTP/1.1\" 304 - \
                  \"https://shop.example.com/\" \"curl/8.11.0\"\n";
    std::fs::write(dir.join("access.log"), access).unwrap();
    std::fs::write(dir.join("words.txt"), "Größe STRAßE güneş GÜNEŞ Москва МОСКВА 日本 123\n").unwrap();
    let cases: [(&str, &[&str], i32, &str); 55] = [
        ("uuid", &["v4", "1000", "alone"], 0, "ids 1000\nnamed true\nbits near half true\n"),
        ("uuid", &["v4", "1500", "batches"], 0, "ids 1500\nnamed true\nbits near half true\n"),
        ("uuid", &["v7", "1000", "alone"], 0, "ids 1000\nnamed true\nin time true\nbits near half true\n"),
        ("uuid", &["v7", "1500", "batches"], 0, "ids 1500\nnamed true\nin time true\nbits near half true\n"),
        ("uuid", &["write", "1000", "alone"], 0, "ids 1000\ncharacters 36000\nsum 67449\n"),
        ("uuid", &["write", "1500", "batches"], 0, "ids 1500\ncharacters 55500\nsum 99462\n"),
        ("uuid", &["read", "1000", "good"], 0, "ids 1000\nrefused 0\nsum 127420\n"),
        ("uuid", &["read", "2000", "mixed"], 0, "ids 2000\nrefused 500\nsum 182269\n"),
        ("uuid", &["read", "1000", "late"], 0, "ids 1000\nrefused 500\nsum 67337\n"),
        ("uuid", &["sort", "1", "v4"], 0, "ids 1\nSORTED"),
        ("uuid", &["sort", "40", "v7"], 0, "ids 40\nNEARLY"),
        ("uuid", &["sort", "1", "owners"], 0, "ids 1\nOWNER"),
        ("uuid", &["v5", "1", "alone"], 2, ""),
        ("uuid", &["read", "1", "batches"], 2, ""),
        ("url", &["parse", "urls.txt"], 0, "addresses 3\nhosts 23\nports 8966\npaths 8\nqueries 3\nfragments 3\n"),
        ("url", &["parse", "long-urls.txt"], 0, "addresses 2\nhosts 30\nports 8886\npaths 23\nqueries 51\nfragments 3\n"),
        ("url", &["parse", "bad-urls.txt"], 1, ""),
        ("url", &["resolve", "8", "near"], 0, "addresses 8\nbytes 356\nsum 715\n"),
        ("url", &["resolve", "16", "far"], 0, "addresses 16\nbytes 782\nsum 1507\n"),
        ("url", &["build", "64", "plain"], 0, "addresses 64\nbytes 4382\nsum 5734\n"),
        ("url", &["build", "64", "letters"], 0, "addresses 64\nbytes 7710\nsum 5069\n"),
        ("url", &["build", "many", "plain"], 2, ""),
        ("url", &["build", "1", "far"], 2, ""),
        ("decimal", &["parse", "amounts.txt", "short"], 0, "amounts 4\ntotal 1000005.5375\n"),
        ("decimal", &["parse", "long-amounts.txt", "long"], 0, "amounts 3\ntotal 992686.640541058847170896\n"),
        ("decimal", &["parse", "bad-amounts.txt", "short"], 1, ""),
        ("decimal", &["add", "1000", "short"], 0, "amounts 1000\ntotal 5066224.58\n"),
        ("decimal", &["add", "1000", "long"], 0, "amounts 1000\ntotal 59352.985415840339354667\n"),
        ("decimal", &["invoice", "1000", "short"], 0, "lines 1000\nnet 253450418.86\ntax 26531647.14\ntotal 279982066.00\n"),
        (
            "decimal",
            &["invoice", "1000", "long"],
            0,
            "lines 1000\nnet 436563.215478908160151589\ntax -1499946.819045793623491512\ntotal -1063383.603566885463339923\n",
        ),
        ("decimal", &["divide", "1000", "short"], 0, "amounts 1000\ntotal 261020.2634\n"),
        ("decimal", &["divide", "1000", "long"], 0, "amounts 1000\ntotal -22061.94848357\n"),
        ("decimal", &["write", "1000", "short"], 0, "amounts 1000\nbytes 6887\nsum 51431\n"),
        ("decimal", &["write", "1000", "long"], 0, "amounts 1000\nbytes 23354\nsum 51854\n"),
        ("decimal", &["add", "1000", "wide"], 2, ""),
        ("regex", &["find", "[a-z]+[0-9]+@example\\.com", "t.log"], 0, "matches 2\nstarts 143\nbytes 35\n"),
        ("regex", &["find", "a(", "t.log"], 2, ""),
        ("regex", &["find", "\\p{L}+", "words.txt"], 0, "matches 7\nstarts 183\nbytes 58\n"),
        ("regex", &["find", "(?i)güneş|straße|москва", "words.txt"], 0, "matches 5\nstarts 125\nbytes 45\n"),
        ("regex", &["find", "[0-9]{2}/[A-Z][a-z]{2}/[0-9]{4}", "access.log"], 0, "matches 2\nstarts 191\nbytes 22\n"),
        ("regex", &["find", "deadlock", "access.log"], 0, "matches 0\nstarts 0\nbytes 0\n"),
        ("regex", &["fields", "log", "t.log"], 0, "lines 2\nwho 35\nnumbers 1571\nwords 26\n"),
        ("regex", &["fields", "access", "access.log"], 0, "lines 2\nwho 6\nnumbers 5316\nwords 67\n"),
        ("regex", &["fields", "log", "urls.txt"], 1, ""),
        ("regex", &["fields", "error", "t.log"], 2, ""),
        ("regex", &["replace", "t.log"], 0, "lines 2\nbytes 159\n"),
        ("regex", &["replace", "access.log"], 0, "lines 2\nbytes 272\n"),
        ("regex", &["split", " +", "t.log"], 0, "lines 2\npieces 20\nlast 13\n"),
        ("regex", &["split", ", *", "access.log"], 0, "lines 2\npieces 3\nlast 134\n"),
        ("regex", &["check", "mixed", "80"], 0, "texts 80\nmatched 40\n"),
        ("regex", &["check", "late", "80"], 0, "texts 80\nmatched 0\n"),
        ("regex", &["compile", "eight", "8"], 0, "patterns 8\ngroups 7\n"),
        ("regex", &["compile", "words", "2"], 0, "patterns 2\ngroups 2\n"),
        ("regex", &["hostile", "^(a+)+$", "1000"], 0, "letters 1000\nmatched true\nwith another at its end false\n"),
        ("regex", &["hostile", "^(.*)(.*)(.*)a$", "1000"], 0, "letters 1000\nmatched true\nwith another at its end false\n"),
    ];
    let sorted = "910a2dec-8902-4cc1-beeb-8da1658eec67\n".repeat(10);
    let owner = "40d6824e-2ef3-4c17-879e-2e2256feff0c\n".repeat(10);
    // Ids of version 7 made by machines whose clocks are not one: every fourth of the 40, in order.
    let nearly = "01a2a747-5682-7746-94d7-973c5c2a449c\n01a2a747-5684-77a8-aac2-ce17a5794a3b\n01a2a747-5685-799f-8c43-407dc177b6f7\n\
                  01a2a747-5687-7084-962b-1967c90789ba\n01a2a747-5687-79ee-a263-183773ef6508\n01a2a747-5688-70f3-85a2-e18941c3936b\n\
                  01a2a747-5689-7561-92c6-1eeb27a21187\n01a2a747-568b-7aaf-a7cd-5f9ec8c694cc\n01a2a747-568d-7073-a9a6-100461edd57a\n\
                  01a2a747-568d-7fbc-88b8-94e1401ed25b\n";
    let makers = ["access", "url", "decimal"].map(|input| (input, program(&dir, &format!("{input}-input")).to_string_lossy().into_owned()));
    let trials: Vec<(&str, (String, String))> = std::thread::scope(|s| {
        for (input, maker) in &makers {
            let dir = &dir;
            s.spawn(move || {
                let input = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join(format!("trials/inputs/{input}.sg"));
                let built = sg(dir, &["build", &input.to_string_lossy(), "--release", "-o", maker]);
                assert_eq!(ran(&built), (0, String::new(), String::new()));
            });
        }
        let built: Vec<_> = ["uuid", "url", "decimal", "regex"].into_iter().map(|m| (m, s.spawn(|| std_trial(&dir, m)))).collect();
        built.into_iter().map(|(m, b)| (m, b.join().unwrap())).collect()
    });
    for (trial, args, code, expected) in cases {
        let (source, built) = &trials.iter().find(|(name, _)| *name == trial).unwrap().1;
        let expected = expected.replace("SORTED", &sorted).replace("NEARLY", nearly).replace("OWNER", &owner);
        let mut words = vec![source.as_str()];
        words.extend_from_slice(args);
        let interpreted = ran(&sg(&dir, &words));
        let compiled = ran(&Command::new(built).args(args).current_dir(&dir).stdin(Stdio::null()).finished());
        for (way, (exit, printed, error)) in [("interpreted", interpreted), ("compiled", compiled)] {
            assert_eq!((exit, &printed), (code, &expected), "{trial} {args:?}, {way}: {error}");
            assert_eq!(error.is_empty(), code == 0, "{trial} {args:?}, {way}: {error}");
        }
    }
    let built = |trial: &str| &trials.iter().find(|(name, _)| *name == trial).unwrap().1.1;
    let made = Command::new(&makers[1].1).args(["20", "2", "long"]).current_dir(&dir).stdin(Stdio::null()).finished();
    let lengths: Vec<usize> = made.stdout.split(|&b| b == b'\n').map(<[u8]>::len).collect();
    assert!(lengths.len() == 21 && lengths[..20].iter().all(|length| (1000..2200).contains(length)), "{lengths:?}");
    std::fs::write(dir.join("made.txt"), &made.stdout).unwrap();
    let taken = ran(&Command::new(built("url")).args(["parse", "made.txt"]).current_dir(&dir).stdin(Stdio::null()).finished());
    assert!(taken.0 == 0 && taken.1.starts_with("addresses 20\n"), "{taken:?}");
    let made = Command::new(&makers[2].1).args(["200", "2", "long"]).current_dir(&dir).stdin(Stdio::null()).finished();
    std::fs::write(dir.join("made-amounts.txt"), &made.stdout).unwrap();
    let taken = ran(&Command::new(built("decimal")).args(["parse", "made-amounts.txt", "long"]).current_dir(&dir).stdin(Stdio::null()).finished());
    assert_eq!(taken, (0, "amounts 200\ntotal 2747092.778560574553122027\n".to_string(), String::new()));
    let made = Command::new(&makers[0].1).args(["1", "7"]).current_dir(&dir).stdin(Stdio::null()).finished();
    assert!(made.status.success() && made.stdout.is_ascii());
    std::fs::write(dir.join("made.log"), &made.stdout).unwrap();
    let taken = ran(&Command::new(built("regex")).args(["fields", "access", "made.log"]).current_dir(&dir).stdin(Stdio::null()).finished());
    let lines = made.stdout.iter().filter(|&&b| b == b'\n').count();
    assert!(taken.0 == 0 && taken.1.starts_with(&format!("lines {lines}\n")), "{taken:?}");
}

/// A call of C that a file of `std` makes, a step of a cipher or of an agreement, keeps the turn in the interpreter, while one the program makes
/// itself gives it away, since that one may wait (choice 4519). `Task.run` starts its task where the turn is first given away, so what is printed
/// tells the two apart. Interpreted alone: compiled, the task runs on a thread of its own at once.
#[test]
fn the_c_of_std_keeps_the_turn() {
    let dir = work("the_c_of_std_keeps_the_turn");
    let source = "extern {
    int abs(int value)
}

void say(string line) {
    print(line)
}

async void main() {
    var first = Task.run(say, \"the first task\")
    var secret = byte[32]
    secret[0] = 7
    var mine = X25519.create(secret)
    print($\"a key of {mine.publicValue().length()} bytes\")
    print($\"C gave {unsafe abs(-3)}\")
    await first
}
";
    let program = write(&dir, "turn.sg", source);
    let (exit, printed, error) = ran(&sg(&dir, &[program.to_str().unwrap()]));
    assert_eq!((exit, printed.as_str(), error.as_str()), (0, "a key of 32 bytes\nthe first task\nC gave 3\n", ""));
}

/// The trials of `std.crypto` and `std.tls` and their two programs, the tokens and the tunnel (choices 4042, 4046, 4333 to 4335, 4350),
/// run small, compiled, and the quick ones interpreted: each prints what its versions in Go and in Rust print. The keys and the
/// certificates are those of `ok_tls_cut_write`.
#[test]
fn the_trials_of_crypto_and_tls() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_trials_of_crypto_and_tls");
    let held = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/std/tls/ok_tls_cut_write.in")).unwrap();
    let part = |name: &str| {
        let after = held.split(&format!("== {name}\n")).nth(1).unwrap();
        after.split("\n== ").next().unwrap().replace("TESTING KEY", "PRIVATE KEY")
    };
    for (file, name) in [("root.pem", "root"), ("chain.pem", "p256"), ("key.pem", "p256 key")] {
        std::fs::write(dir.join(file), part(name)).unwrap();
    }
    // The public key of `key.pem`, and what the programs read beside it: names and chains, a key of tokens, an account.
    let open = "-----BEGIN PUBLIC KEY-----\nMFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAEiwTaXgLu8oRkWeuQWvuBlISQz+OI\n\
                aRDCSuueif2kshUrKLJdD+xH7hgg1034uAgnPNgb298/WGulBbjXK543jg==\n-----END PUBLIC KEY-----\n";
    let account = "{\"id\":\"a1\",\"name\":\"Ömer\",\"email\":\"o@example.com\",\"roles\":[\"staff\"],\"scope\":\"orders:read orders:write\"}\n";
    let texts = [
        ("open.pem", open),
        ("list.txt", "server.example.com chain.pem\nother.example.com chain.pem\n"),
        ("keys.txt", "new ES256 key.pem open.pem\n"),
        ("accounts.txt", account),
    ];
    for (file, text) in texts {
        std::fs::write(dir.join(file), text).unwrap();
    }
    let agreed = "TLS 1.3, AES-128-GCM, X25519 true\n";
    let echoed = format!("bytes 5120\nsum 360\n{agreed}");
    let opened = format!("bytes 9\nsum 0\n{agreed}");
    let streamed = format!("bytes 1048576\nsum 1687552\n{agreed}");
    let twice = format!("bytes 2096000\nsum 4375138\n{agreed}");
    let held = format!("bytes 20000\nsum 20\n{agreed}");
    let tokens = "tokens 8\nbytes 3336\ngood 8\nthat may write 8\nrefused: signature 2, over 2, key 2, not for us 2\n";
    let carried = format!("bytes 40500\nsum 3807\n{agreed}");
    // The trial, its arguments, whether it is interpreted too, its exit code and what it prints.
    let cases: [(&str, &[&str], bool, i32, &str); 22] = [
        ("crypto", &["aead", "aes128", "65536", "1"], true, 0, "pieces 16\ntags 1816\nsum 2040\n"),
        ("crypto", &["aead", "aes256", "65536", "1"], false, 0, "pieces 16\ntags 1946\nsum 2040\n"),
        ("crypto", &["aead", "chacha20", "65536", "1"], true, 0, "pieces 16\ntags 2156\nsum 2040\n"),
        ("crypto", &["agree", "x25519", "3"], true, 0, "secrets 3\nthe same 3\n"),
        ("crypto", &["agree", "p256", "3"], true, 0, "secrets 3\nthe same 3\n"),
        ("crypto", &["agree", "p384", "1"], false, 0, "secrets 1\nthe same 1\n"),
        ("crypto", &["sign", "p256", "64", "3", "key.pem"], true, 0, "signatures 3\nthe last one good true\n"),
        ("crypto", &["verify", "p256", "1000", "3", "key.pem"], true, 0, "signatures 3\ngood 3\nof another message false\n"),
        ("crypto", &["sign", "pss", "64", "1", "none.pem"], true, 1, ""),
        ("crypto", &["keys", "3", "key.pem"], true, 0, "keys 3\nbytes 273\nsum 1047\n"),
        ("crypto", &["chain", "3", "root.pem", "list.txt"], true, 0, "chains 3\ngood 2\n"),
        ("tls", &["handshakes", ".", "9", "4"], true, 0, &opened),
        ("tls", &["echo", ".", "64", "8", "10"], false, 0, &echoed),
        ("tls", &["stream", ".", "1", "4096", "1"], false, 0, &streamed),
        ("tls", &["stream", ".", "1", "1000", "2"], false, 0, &twice),
        ("tls", &["idle", ".", "20", "1000"], false, 0, &held),
        ("tls", &["idle", ".", "20", "1000", "40000"], false, 0, &held),
        ("tls", &["refused", ".", "9", "4", "http"], true, 0, "connections 9\nrefused 9\n"),
        ("tls", &["refused", ".", "9", "4", "protocol"], false, 0, "connections 9\nrefused 9\n"),
        ("identity", &["keys.txt", "accounts.txt", "8", "2", "2"], true, 0, tokens),
        ("tunnel", &[".", "9", "4", "3", "200", "1500"], true, 0, &carried),
        ("tunnel", &["none", "1", "1", "1", "1", "1"], false, 1, ""),
    ];
    let trials: Vec<(&str, (String, String))> = std::thread::scope(|s| {
        let built: Vec<_> = ["crypto", "tls", "identity", "tunnel"].into_iter().map(|m| (m, s.spawn(|| std_trial(&dir, m)))).collect();
        built.into_iter().map(|(m, b)| (m, b.join().unwrap())).collect()
    });
    for (trial, args, both, code, expected) in cases {
        let (source, built) = &trials.iter().find(|(name, _)| *name == trial).unwrap().1;
        let mut runs = vec![("compiled", ran(&Command::new(built).args(args).current_dir(&dir).stdin(Stdio::null()).finished()))];
        if both {
            let mut words = vec![source.as_str()];
            words.extend_from_slice(args);
            runs.push(("interpreted", ran(&sg(&dir, &words))));
        }
        for (way, (exit, printed, error)) in runs {
            assert_eq!((exit, printed.as_str()), (code, expected), "{trial} {args:?}, {way}: {error}");
            assert_eq!(error.is_empty(), code == 0, "{trial} {args:?}, {way}: {error}");
        }
    }
    // AES goes first above because the processor has its instructions (choice 4049): with them left
    // unused, ChaCha20 does, and the trial says that the connection is not the one it is to measure.
    let source = &trials.iter().find(|(name, _)| *name == "tls").unwrap().1.0;
    let words = [source.as_str(), "handshakes", ".", "1", "1"];
    let without = Command::new(env!("CARGO_BIN_EXE_sg")).args(words).current_dir(&dir).env("SG_HARDWARE", "none").stdin(Stdio::null()).finished();
    assert_eq!(ran(&without), (0, "bytes 1\nsum 0\nTLS 1.3, AES-128-GCM, X25519 false\n".to_string(), String::new()));
}

/// A program that is interpreted has the blocks of SHA-256 and SHA-512 taken in by the interpreter
/// itself (choice 4431), and by the rounds of `std` where the processor's instructions are left
/// unused (`SG_HARDWARE=none`). The hashes are the known ones both ways, by each of the three calls:
/// all of a SHA-256 at once, its blocks alone, and the blocks of a SHA-512; and with a cell for each
/// item, where the interpreter gathers the bytes and writes the words back cell by cell. Its own
/// come a thousand times sooner; twenty times is asked for, so that a machine that is busy fails
/// nothing, and a call that went back to the rounds of `std` is still found.
#[test]
fn an_interpreted_program_hashes_by_the_interpreter() {
    let dir = work("an_interpreted_program_hashes_by_the_interpreter");
    let program = "void main() {\n    \
                   var data = List<byte>.repeat(0, 100000)\n    \
                   for i in 0..data.length() {\n        \
                   data[i] = (i * 7 + i / 256).wrappingToByte()\n    \
                   }\n    \
                   var began = Instant.now()\n    \
                   var whole = Sha256.of(data)\n    \
                   var first = began.elapsed().nanoseconds()\n    \
                   began = Instant.now()\n    \
                   var hash = Sha256()\n    \
                   hash.update(data)\n    \
                   var pieces = hash.finish()\n    \
                   var second = began.elapsed().nanoseconds()\n    \
                   began = Instant.now()\n    \
                   var wide = Sha512.of(data)\n    \
                   var third = began.elapsed().nanoseconds()\n    \
                   print(Hex.encode(whole))\n    \
                   print(Hex.encode(pieces))\n    \
                   print(Hex.encode(wide))\n    \
                   print($\"{first} {second} {third}\")\n\
                   }\n";
    write(&dir, "hashes.sg", program);
    let narrow = "55af394c980c7a7fb68aa904c4afdd93d76e5f826487105fc06f92a25bab8cbe";
    let wide = "5c917cb5cb57ecad27bdd6bf4c102ccbbd4b07807a73850068774e4abe25a3e1efc88656d51292a7c22a85b88ea703cee4838df4a07dd5e68b26f240f7090d4b";
    // The nanoseconds each of the three took, once the hashes are seen to be the known ones.
    let timed = |own: bool, cells: bool| -> Vec<u128> {
        let mut command = Command::new(env!("CARGO_BIN_EXE_sg"));
        command.arg("hashes.sg").current_dir(&dir).stdin(Stdio::null()).env_remove("SG_HARDWARE").env_remove("SG_ITEMS");
        if !own {
            command.env("SG_HARDWARE", "none");
        }
        if cells {
            command.env("SG_ITEMS", "cells");
        }
        let (code, printed, error) = ran(&command.finished());
        assert_eq!((code, error.as_str()), (0, ""), "the interpreter's own: {own}, a cell for each item: {cells}");
        let (hashes, times) = printed.trim_end().rsplit_once('\n').unwrap();
        assert_eq!(hashes, format!("{narrow}\n{narrow}\n{wide}"), "the interpreter's own: {own}, a cell for each item: {cells}");
        times.split(' ').map(|time| time.parse().unwrap()).collect()
    };
    // The best of three for the quick way, which a busy machine holds up the most.
    let own = (0..3).map(|_| timed(true, false)).reduce(|best, next| best.into_iter().zip(next).map(|(a, b)| a.min(b)).collect()).unwrap();
    let rounds = timed(false, false);
    timed(true, true);
    for (call, (own, rounds)) in ["sha256EndHardware", "sha256Hardware", "sha512Hardware"].into_iter().zip(own.into_iter().zip(rounds)) {
        assert!(own * 20 < rounds, "`System.{call}`: {own} ns by the interpreter, {rounds} ns by the rounds of `std`");
    }
}

/// What a program run beside another task writes comes out as it writes it (choice 4048), interpreted
/// and compiled: the program says a line and then waits for the input, which it is given only once
/// that line has come out.
#[test]
#[cfg(unix)]
fn a_program_run_beside_a_task_writes_as_it_goes() {
    if !has_compiler() {
        return;
    }
    let dir = work("a_program_run_beside_a_task_writes_as_it_goes");
    let source = "long rest() {\n    Task.delay(10).wait()\n    return 1\n}\n\nvoid main() {\n    var resting = Task.run(rest)\n    var sh = Command(\"sh\")\n    sh.arg(\"-c\")\n    sh.arg(\"echo first; cat; echo last\")\n    print(sh.run() is Ok)\n    print(resting.wait())\n}\n";
    std::fs::write(dir.join("live.sg"), source).unwrap();
    let built = sg(&dir, &["build", "live.sg", "-o", "live"]);
    assert!(built.status.success(), "{}", String::from_utf8_lossy(&built.stderr));
    let mut interpreted = Command::new(env!("CARGO_BIN_EXE_sg"));
    interpreted.arg("live.sg");
    for (way, mut command) in [("interpreted", interpreted), ("compiled", Command::new(dir.join("live")))] {
        let mut child = command.current_dir(&dir).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let mut input = child.stdin.take().unwrap();
        let mut lines = std::io::BufRead::lines(std::io::BufReader::new(child.stdout.take().unwrap()));
        let (said, heard) = std::sync::mpsc::channel();
        let reading = std::thread::spawn(move || {
            let _ = said.send(lines.next().map(Result::unwrap));
            lines.map(Result::unwrap).collect::<Vec<_>>()
        });
        let first = heard.recv_timeout(std::time::Duration::from_secs(60));
        if first.is_err() {
            let _ = child.kill();
        }
        assert_eq!(first, Ok(Some("first".to_string())), "{way}: the first line has not come out");
        std::io::Write::write_all(&mut input, b"typed\n").unwrap();
        drop(input);
        let end = ended(child, way, std::time::Duration::from_secs(60));
        assert!(end.status.success(), "{way}: {}", String::from_utf8_lossy(&end.stderr));
        assert_eq!(reading.join().unwrap(), ["typed", "last", "true", "1"], "{way}");
    }
}

/// The trials of typed JSON, of `Date` and `TimeOfDay` and of programs started (choices 4042 and
/// 4047, 4302, 4307), run small, interpreted and compiled: each prints what its versions in Go and in Rust print.
#[test]
fn the_trials_of_json_typed_and_date() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_trials_of_json_typed_and_date");
    let two = [
        r#"{"id":7919,"name":"dennis520","email":"dennis520@example.com","active":true,"score":6726.567,"balance":700798.59,"tags":[],"address":{"street":"36 queue Street","city":"Ankara","zip":"59653","geo":[51.698769,-48.40969]},"note":"日本 \"beta\"\n şehir","history":[]}"#,
        r#"{"id":15838,"name":"al\u0061n","email":"alan427@example.com","active":false,"score":2149.444,"balance":-788643.7,"tags":["admin","vip"],"address":{"street":"192 şehir Street","city":"İstanbul","zip":"11697","geo":[87.830076,-114.695621]},"note":null,"history":[{"at":1743490586,"event":"purchase","ok":true}]}"#,
    ];
    std::fs::write(dir.join("two.ndjson"), format!("{}\n{}\n", two[0], two[1])).unwrap();
    std::fs::write(dir.join("two.json"), format!("[\n{},\n{}\n]\n", two[0], two[1])).unwrap();
    std::fs::write(dir.join("bad.ndjson"), "{\"id\":1}\n").unwrap();
    let whole = "records 2\nbytes 147\ntags 2\nevents 1\nwhole 24345\nsum -78992.675\n";
    // The trial, its arguments, its exit code and what it prints.
    let cases: [(&str, &[&str], i32, &str); 20] = [
        ("json_typed", &["read", "two.json"], 0, whole),
        ("json_typed", &["lines", "two.ndjson"], 0, whole),
        ("json_typed", &["stream", "two.ndjson"], 0, whole),
        ("json_typed", &["part", "two.ndjson"], 0, "records 2\nbytes 74\ntags 0\nevents 0\nwhole 23758\nsum 8876.011\n"),
        ("json_typed", &["write", "two.json", "2"], 0, "bytes 1152\nsum 1886\n"),
        ("json_typed", &["request", "3", "100"], 0, "answers 100\nbytes 67388\nsum 8393\ntotals 72713436\n"),
        ("json_typed", &["lines", "bad.ndjson"], 1, ""),
        ("json_typed", &["read", "two.ndjson"], 1, ""),
        ("json_typed", &["write", "two.json", "often"], 2, ""),
        ("date", &["parse", "2000", "far"], 0, "days 2000\nsum 40939070151\n"),
        ("date", &["parse", "2000", "near"], 0, "days 2000\nsum 40519513029\n"),
        ("date", &["write", "2000", "far"], 0, "days 2000\nbytes 20000\nsum 99645\n"),
        ("date", &["write", "2000", "near"], 0, "days 2000\nbytes 20000\nsum 98682\n"),
        ("date", &["days", "2000", "far"], 0, "steps 2000\nbetween 108248\nsundays 270\nsum 31115\n"),
        ("date", &["days", "2000", "near"], 0, "steps 2000\nbetween -5210\nsundays 230\nsum 31845\n"),
        ("date", &["months", "2000", "far"], 0, "steps 2000\nsum 49138031\n"),
        ("date", &["months", "2000", "near"], 0, "steps 2000\nsum 48634298\n"),
        ("date", &["times", "2000", "far"], 0, "times 2000\nsum 88082804\n"),
        ("date", &["times", "2000", "near"], 0, "times 2000\nsum 88034439\n"),
        ("date", &["days", "2000", "wide"], 2, ""),
    ];
    let trials: Vec<(&str, (String, String))> = std::thread::scope(|s| {
        let built: Vec<_> =
            ["json_typed", "date"].into_iter().map(|m| (m, s.spawn(|| std_trial(&dir, m)))).collect();
        built.into_iter().map(|(m, b)| (m, b.join().unwrap())).collect()
    });
    for (trial, args, code, expected) in cases {
        let (source, built) = &trials.iter().find(|(name, _)| *name == trial).unwrap().1;
        let mut words = vec![source.as_str()];
        words.extend_from_slice(args);
        let interpreted = ran(&sg(&dir, &words));
        let compiled = ran(&Command::new(built).args(args).current_dir(&dir).stdin(Stdio::null()).finished());
        for (way, (exit, printed, error)) in [("interpreted", interpreted), ("compiled", compiled)] {
            assert_eq!((exit, printed.as_str()), (code, expected), "{trial} {args:?}, {way}: {error}");
            assert_eq!(error.is_empty(), code == 0, "{trial} {args:?}, {way}: {error}");
        }
    }
}

/// The two programs that have the modules of text and data at once (choices 4310, 4311): `trials/std/import` over
/// three orders and one for each way a line is wrong, and `trials/std/requests`, print what Rust prints.
#[test]
fn the_trials_of_import_and_requests() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_trials_of_import_and_requests");
    // An order of two items, of which each line changes what it is about.
    let order = |from: &str, to: &str| {
        let whole = r#"{"id":"019b9a5e-7c00-7abc-8def-0123456789ab","at":"2026-01-07T01:30:00.250+03:00","name":"Ayşe Çelik","email":"ada17@example.com","currency":"TRY","amount":"37.75","referrer":"https://www.example.com/a/caf%C3%A9?q=x#top","items":[{"sku":"SKU-1","quantity":2,"price":"12.50"},{"sku":"SKU-22","quantity":3,"price":"4.25"}],"note":null}"#;
        assert!(whole.contains(from), "{from}");
        whole.replacen(from, to, 1)
    };
    let long = format!("\"note\":\"{}\"", "ş".repeat(2001));
    let lines = [
        order("", ""),
        // The same customer as a Mac writes the name, on the next day in UTC, from another site.
        order("01:30:00.250+03:00\",\"name\":\"Ayşe Çelik", "20:00:00-05:00\",\"name\":\"Ays\u{327}e C\u{327}elik").replace("www.", "news."),
        order("\"https://www.example.com/a/caf%C3%A9?q=x#top\"", "null").replace("019b9a5e", "019b9a5d").replace("null}", "\"a \\\"gift\\\"\\n\"}"),
        order("],\"note\":null}", ""),
        order("0123456789ab", "0123456789ax"),
        order("ada17@example.com", "ada17.example.com"),
        order("37.75", "37,75"),
        order("37.75", "37.76"),
        order("2026-01-07", "2026-02-30"),
        order(".250+03:00", ""),
        order("TRY", "XXX"),
        order("https://www.example.com/a/caf%C3%A9?q=x#top", "android-app://com.example.shop/"),
        order("https://www.example.com/a/caf%C3%A9?q=x#top", "www.example.com/offers"),
        order("\"quantity\":3", "\"quantity\":0"),
        order("\"note\":null", &long),
    ];
    std::fs::write(dir.join("orders.ndjson"), lines.join("\n") + "\n").unwrap();
    std::fs::write(dir.join("empty.ndjson"), "").unwrap();
    // The trial, its arguments, its exit code and what it prints.
    let cases: [(&str, &[&str], i32, &str); 8] = [
        ("import", &["orders.ndjson"], 0, concat!(r#"{"orders":3,"refused":12,"refusedFirst":[4,5,6,7,8,9,10,11,12,13],"refusedSum":114,"least":"019b9a5d-7c00-7abc-8def-0123456789ab","most":"019b9a5e-7c00-7abc-8def-0123456789ab","direct":1,"siteCount":2,"customerCount":1,"days":[{"day":"2026-01-06","currency":"TRY","orders":2,"amount":"75.50"},{"day":"2026-01-08","currency":"TRY","orders":1,"amount":"37.75"}],"sites":[{"name":"news.example.com","orders":1},{"name":"www.example.com","orders":1}],"customers":[{"name":"Ayşe Çelik","orders":3}]}"#, "\n")),
        ("import", &["empty.ndjson"], 0, concat!(r#"{"orders":0,"refused":0,"refusedFirst":[],"refusedSum":0,"least":"","most":"","direct":0,"siteCount":0,"customerCount":0,"days":[],"sites":[],"customers":[]}"#, "\n")),
        ("import", &["missing.ndjson"], 1, ""),
        ("import", &[], 2, ""),
        ("requests", &["100", "3", "good"], 0, "201 100\n400 0\n401 0\n403 0\n404 0\n422 0\nbytes 75425\nsum 6626\ntotals 857670.93\n"),
        ("requests", &["100", "3", "mixed"], 0, "201 75\n400 6\n401 7\n403 3\n404 6\n422 3\nbytes 57848\nsum 7375\ntotals 685660.56\n"),
        ("requests", &["100", "0", "good"], 2, ""),
        ("requests", &["100", "3", "some"], 2, ""),
    ];
    let trials: Vec<(&str, (String, String))> = std::thread::scope(|s| {
        let built: Vec<_> = ["import", "requests"].into_iter().map(|m| (m, s.spawn(|| std_trial(&dir, m)))).collect();
        built.into_iter().map(|(m, b)| (m, b.join().unwrap())).collect()
    });
    for (trial, args, code, expected) in cases {
        let (source, built) = &trials.iter().find(|(name, _)| *name == trial).unwrap().1;
        let mut words = vec![source.as_str()];
        words.extend_from_slice(args);
        let interpreted = ran(&sg(&dir, &words));
        let compiled = ran(&Command::new(built).args(args).current_dir(&dir).stdin(Stdio::null()).finished());
        for (way, (exit, printed, error)) in [("interpreted", interpreted), ("compiled", compiled)] {
            assert_eq!((exit, printed.as_str()), (code, expected), "{trial} {args:?}, {way}: {error}");
            assert_eq!(error.is_empty(), code == 0, "{trial} {args:?}, {way}: {error}");
        }
    }
}

/// The program that puts a file away in parts (choice 4320), run small, interpreted and compiled: the manifest of a text of
/// 37,732 bytes in parts of 16,000 is the one Python makes with `hashlib` and `zlib`, each part has its file and its line of
/// the log, and a part that is changed, cut short, another one or not there is found when the folder is checked.
#[test]
fn the_trial_of_backup() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_trial_of_backup");
    let (source, built) = std_trial(&dir, "backup");
    let lines: String = (0..600)
        .map(|i| format!("{i} sent to şehir {}{}", "x".repeat(i % 90), if i % 50 == 0 { "\r\n" } else { "\n" }))
        .collect();
    std::fs::write(dir.join("text.log"), lines + "the last line, without its end").unwrap();
    std::fs::write(dir.join("empty.log"), "").unwrap();
    let compiled = |args: &[&str]| {
        ran(&Command::new(&built).args(args).env_remove("SG_LOG").current_dir(&dir).stdin(Stdio::null()).finished())
    };
    let interpreted = |args: &[&str]| {
        let mut words = vec![source.as_str()];
        words.extend_from_slice(args);
        ran(&Command::new(env!("CARGO_BIN_EXE_sg")).args(words).env_remove("SG_LOG").current_dir(&dir).stdin(Stdio::null()).finished())
    };
    let parts = [
        (16000, "c41272d2", "b90c9a2b8c9db78f4225996bf1124c7b049548f93028055274471058088ace4b"),
        (16000, "1039b196", "496013e5c1241fa23dc88739a811e0d2365ca81ac7563640039a2cd717e2aae8"),
        (5732, "890b7865", "ed7135c53d976664af417cfce7eeef307da7fc473b9b18ce2950dc592bbb8a1b"),
    ];
    let listed = parts.map(|(bytes, crc32, sha256)| format!(r#"{{"bytes":{bytes},"crc32":"{crc32}","sha256":"{sha256}"}}"#)).join(",");
    let manifest = format!(r#"{{"bytes":37732,"parts":[{listed}]}}"#);
    let whole = "parts 3\ndamaged 0\nbytes 37732\nmanifest 5178453be820d3f84b8d0d230d6b117f593d863f938b441b1f3d746c35c92d34\n";
    let runs: [(&str, &Run<'_>); 2] = [("interpreted", &interpreted), ("compiled", &compiled)];
    for (way, run) in runs {
        let (code, output, error) = run(&["make", "text.log", "16000", way]);
        assert_eq!((code, output.as_str()), (0, whole), "{way}: {error}");
        let folder = dir.join(way);
        assert_eq!(std::fs::read_to_string(folder.join("manifest.json")).unwrap(), manifest, "{way}");
        let mut names: Vec<String> = std::fs::read_dir(&folder).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).collect();
        names.sort();
        assert_eq!(names, ["manifest.json", "part-00000.gz", "part-00001.gz", "part-00002.gz"], "{way}");
        let told: Vec<&str> = error.lines().collect();
        assert_eq!(told.len(), 3, "{way}: {error}");
        for (number, (line, (bytes, crc32, sha256))) in told.iter().zip(parts).enumerate() {
            let fields = format!(r#""fields":{{"part":{number},"bytes":{bytes},"crc32":"{crc32}","sha256":"{sha256}"}}}}"#);
            assert!(line.contains(r#""level":"info""#) && line.ends_with(&fields), "{way}: {line}");
        }
        assert_eq!(run(&["check", way]), (0, whole.to_string(), String::new()), "{way}");
        // Each part damaged another way: a byte changed, cut short, and the whole gzip of another part.
        let packed: Vec<Vec<u8>> = names[1..].iter().map(|name| std::fs::read(folder.join(name)).unwrap()).collect();
        let mut changed = packed[0].clone();
        let middle = changed.len() / 2;
        changed[middle] ^= 0x10;
        std::fs::write(folder.join("part-00000.gz"), changed).unwrap();
        std::fs::write(folder.join("part-00001.gz"), &packed[1][..packed[1].len() / 2]).unwrap();
        std::fs::write(folder.join("part-00002.gz"), &packed[1]).unwrap();
        let end = "manifest 5178453be820d3f84b8d0d230d6b117f593d863f938b441b1f3d746c35c92d34\n";
        let all = format!("damaged part-00000.gz\ndamaged part-00001.gz\ndamaged part-00002.gz\nparts 3\ndamaged 3\nbytes 0\n{end}");
        let (code, output, error) = run(&["check", way]);
        assert_eq!((code, output), (1, all), "{way}: {error}");
        assert_eq!(error.lines().filter(|line| line.contains(r#""level":"warn""#)).count(), 3, "{way}: {error}");
        // Two of them put back, and the one in the middle taken away.
        std::fs::write(folder.join("part-00000.gz"), &packed[0]).unwrap();
        std::fs::write(folder.join("part-00002.gz"), &packed[2]).unwrap();
        std::fs::remove_file(folder.join("part-00001.gz")).unwrap();
        let (code, output, error) = run(&["check", way]);
        assert_eq!((code, output), (1, format!("damaged part-00001.gz\nparts 3\ndamaged 1\nbytes 21732\n{end}")), "{way}: {error}");
        let none = "parts 0\ndamaged 0\nbytes 0\nmanifest e9d7d139aee169040a00574065ba6006689dbe68691d57668638da6223d3bcf8\n";
        assert_eq!(run(&["make", "empty.log", "16000", "none"]), (0, none.to_string(), String::new()), "{way}");
        // The arguments, and the exit code.
        let refused: [(&[&str], i32); 5] = [
            (&["make", "missing.log", "16000", "other"], 1),
            (&["check", "missing"], 1),
            (&["make", "text.log", "0", "other"], 2),
            (&["check"], 2),
            (&["open", way], 2),
        ];
        for (args, expected) in refused {
            let (code, output, error) = run(args);
            assert_eq!((code, output.as_str()), (expected, ""), "{way}, {args:?}: {error}");
            assert!(!error.is_empty(), "{way}, {args:?}");
        }
    }
}

/// The program that keeps a folder the same as another (choice 4325), run small, interpreted and compiled: a file becomes a folder and
/// a folder a file, one of the same length holds something else, and the copy, its manifest and what is printed say so; with `--dry-run`
/// nothing changes; what a run that was stopped left is made up for; and a manifest that is none, or that leads out of the copy, is refused.
#[test]
fn the_trial_of_mirror() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_trial_of_mirror");
    let (source, built) = std_trial(&dir, "mirror");
    let old = [("a.txt", "one"), ("b/c.txt", "two"), ("b/d/e.txt", "three"), ("şehir/日本.txt", "four"), ("skip/x", "no")];
    let new = [("a.txt/x", "one"), ("b", "two"), ("empty", ""), ("şehir/日本.txt", "for!"), ("skip/x", "no")];
    for (version, held) in [("old", &old[..]), ("new", &new)] {
        for (name, text) in held {
            let path = dir.join(version).join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
    }
    let manifest = "\
7692c3ad3540bb803c020b3aee66cd8887123234ea0c6e7143c0add73ff431ed  a.txt/x
3fc4ccfe745870e2c0d99f71f30ff0656c8dedd41cc1d7d3d376b0dbe685e2f3  b
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  empty
85400027fb823a8d4537785f458a4e200c2ca2b187cd0866f87ec141b456cbbd  şehir/日本.txt
";
    let changes = "- a.txt\n- b/c.txt\n- b/d/e.txt\n+ a.txt/x\n+ b\n+ empty\n~ şehir/日本.txt\n";
    let counts = "files 4\nbytes 10\nsame 0\nnew 3\nchanged 1\ngone 3\npassed over 1\n";
    let again = "files 4\nbytes 10\nsame 4\nnew 0\nchanged 0\ngone 0\npassed over 1\n";
    // The names of the files and folders below a folder, in order, with `/` between them.
    fn below(folder: &Path, above: &str, names: &mut Vec<String>) {
        let mut entries: Vec<_> = std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap()).collect();
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let name = format!("{above}{}", entry.file_name().into_string().unwrap());
            names.push(name.clone());
            if entry.path().is_dir() {
                below(&entry.path(), &format!("{name}/"), names);
            }
        }
    }
    for (way, first) in [("interpreted", vec![source.as_str()]), ("compiled", vec![])] {
        let run = |args: &[&str]| {
            let mut command = if way == "compiled" { Command::new(&built) } else { Command::new(env!("CARGO_BIN_EXE_sg")) };
            command.args(&first).args(args).current_dir(&dir);
            ran(&command.stdin(Stdio::null()).finished())
        };
        let says = |args: &[&str], expected: String| assert_eq!(run(args), (0, expected, String::new()), "{args:?}, {way}");
        // The copy, and its manifest beside it.
        let (copy, listed) = (format!("{way}-copy"), dir.join(format!("{way}-copy.sha256")));
        let made = "+ a.txt\n+ b/c.txt\n+ b/d/e.txt\n+ şehir/日本.txt\nfiles 4\nbytes 15\nsame 0\nnew 4\nchanged 0\ngone 0\npassed over 1\n";
        says(&["-v", "--exclude", "skip", &copy, "old"], made.to_string());
        let before = std::fs::read_to_string(&listed).unwrap();
        says(&["-nvx", "skip", &copy, "new"], format!("{changes}{counts}"));
        assert_eq!((std::fs::read_to_string(&listed).unwrap(), dir.join(&copy).join("b/d/e.txt").exists()), (before, true), "{way}");
        says(&["-v", &copy, "new", "new", "--exclude=skip"], format!("{changes}{counts}{again}"));
        assert_eq!(std::fs::read_to_string(&listed).unwrap(), manifest, "{way}");
        let mut names = Vec::new();
        below(&dir.join(&copy), "", &mut names);
        assert_eq!(names, ["a.txt", "a.txt/x", "b", "empty", "şehir", "şehir/日本.txt"], "{way}");
        for (name, text) in &new[..4] {
            assert_eq!(std::fs::read_to_string(dir.join(&copy).join(name)).unwrap(), *text, "{name}, {way}");
        }
        // As a run that was stopped leaves it: a file half copied beside the copy, and one deleted that the manifest still has.
        std::fs::write(dir.join(format!("{copy}.new")), "half").unwrap();
        std::fs::remove_file(dir.join(&copy).join("b")).unwrap();
        says(&["-x", "skip", &copy, "old"], "files 4\nbytes 15\nsame 0\nnew 3\nchanged 1\ngone 3\npassed over 1\n".to_string());
        assert!(!dir.join(format!("{copy}.new")).exists(), "{way}");
        assert_eq!(std::fs::read_to_string(dir.join(&copy).join("b/d/e.txt")).unwrap(), "three", "{way}");
        // The arguments, the exit code, and what the error holds.
        let refused: [(&str, &[&str], i32, &str); 5] = [
            ("not a line\n", &[&copy, "old"], 1, "line 1: not a SHA-256"),
            (&format!("{}  ../old/a.txt\n", "0".repeat(64)), &[&copy, "old"], 1, "../old/a.txt"),
            ("", &[&copy, "missing"], 1, "missing"),
            ("", &[&copy], 2, "source"),
            ("", &["--exclud=x", &copy, "old"], 2, "--exclude"),
        ];
        for (held, args, code, why) in refused {
            std::fs::write(&listed, held).unwrap();
            let (exit, printed, error) = run(args);
            assert_eq!((exit, printed.as_str()), (code, ""), "{args:?}, {way}: {error}");
            assert!(error.contains(why), "{args:?}, {way}: {error}");
        }
        assert_eq!(std::fs::read_to_string(dir.join("old/a.txt")).unwrap(), "one", "{way}");
    }
}

/// The program that runs jobs which wait for one another (choice 4325), run small, interpreted and compiled: each job reads what those
/// before it wrote, one that fails has the end of its log shown and what needs it is skipped, one that is not done in time is stopped,
/// and jobs that wait for each other are refused before any is started.
#[test]
fn the_trial_of_runner() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_trial_of_runner");
    let (source, built) = std_trial(&dir, "runner");
    // `printenv`, `echo`, `cat`, `sh`, `true` and `sleep` are programs of Linux and macOS.
    if cfg!(windows) {
        return;
    }
    let jobs = "\
# What is made last stands first.
last: first second ; cat first.log second.log
first: ; printenv RUNNER_JOB

second:first;echo one two
bad: second ; sh -c echo${IFS}found;echo${IFS}lost;exit${IFS}3
after: bad last ; echo never
absent: first ; sg-no-such-program now
";
    let files = [
        ("jobs.txt", jobs),
        ("slow.txt", "slow: ; sleep 600\nnext: slow ; true\n"),
        ("round.txt", "first: ; true\none: first two ; true\ntwo: one ; true\n"),
        ("unmet.txt", "one: two ; true\n"),
        ("twice.txt", "one: ; true\none: ; true\n"),
        ("none.txt", "one: ; true\nnot a job\n"),
        ("path.txt", "../one: ; true\n"),
    ];
    for (name, text) in files {
        std::fs::write(dir.join(name), text).unwrap();
    }
    let ended = |at_once: &str| {
        format!(
            "bad exited with code 3\n  | lost\nabsent was not started\n  | sg-no-such-program cannot be started\n\
             jobs 6, {at_once} at once\npassed 3\nfailed 2\nskipped 1\nbytes 76\n"
        )
    };
    for (way, first) in [("interpreted", vec![source.as_str()]), ("compiled", vec![])] {
        let run = |args: &[&str], at_once: &str| {
            let mut command = if way == "compiled" { Command::new(&built) } else { Command::new(env!("CARGO_BIN_EXE_sg")) };
            command.args(&first).args(args).env("RUNNER_JOBS", at_once).current_dir(&dir);
            ran(&command.stdin(Stdio::null()).finished())
        };
        let logs = |name: &str| format!("{way}/{name}");
        for at_once in ["1", "4"] {
            assert_eq!(run(&["--tail", "1", "jobs.txt", &logs(at_once)], at_once), (1, ended(at_once), String::new()), "{way}");
            let log = |name: &str| std::fs::read_to_string(dir.join(way).join(at_once).join(name)).unwrap();
            assert_eq!((log("last.log"), log("bad.log")), ("first\none two\n".to_string(), "found\nlost\n".to_string()), "{way}");
            assert_eq!(std::fs::read_dir(dir.join(way).join(at_once)).unwrap().count(), 5, "{way}");
        }
        assert_eq!(run(&["-j2", "--tail=0", "jobs.txt", &logs("option")], "4").1.lines().nth(2), Some("jobs 6, 2 at once"), "{way}");
        let late = "slow was stopped after 1 s\njobs 2, 4 at once\npassed 0\nfailed 1\nskipped 1\nbytes 0\n";
        assert_eq!(run(&["--timeout", "1", "slow.txt", &logs("slow")], "4"), (1, late.to_string(), String::new()), "{way}");
        // The arguments, the variable, the exit code, and what the error holds.
        let refused: [(&[&str], &str, i32, &str); 10] = [
            (&["round.txt", "refused"], "4", 1, "one waits for itself, or for jobs that do"),
            (&["unmet.txt", "refused"], "4", 1, "one needs two, which is no job"),
            (&["twice.txt", "refused"], "4", 1, "two jobs named one"),
            (&["none.txt", "refused"], "4", 1, "none.txt, line 2: not `NAME: NEEDS ; COMMAND`"),
            (&["path.txt", "refused"], "4", 1, "path.txt, line 1: not `NAME: NEEDS ; COMMAND`"),
            (&["missing.txt", "refused"], "4", 1, "missing.txt"),
            (&["jobs.txt", "refused", "--jobs", "0"], "4", 2, "usage: "),
            (&["jobs.txt", "refused", "--timeout", "soon"], "4", 2, "usage: "),
            (&["jobs.txt", "refused"], "many", 2, "usage: "),
            (&["jobs.txt"], "4", 2, "logs"),
        ];
        for (args, at_once, code, why) in refused {
            let (exit, printed, error) = run(args, at_once);
            assert_eq!((exit, printed.as_str()), (code, ""), "{args:?}, {way}: {error}");
            assert!(error.contains(why), "{args:?}, {way}: {error}");
        }
        assert!(!dir.join("refused").exists(), "{way}");
    }
}

/// The program that receives documents (choice 4320), run small, interpreted and compiled: two whole ones, of which one has the
/// most entries that are let in, and one body for each way an upload is refused. The signatures are Python's `hmac`, and so are the
/// sums that are printed, from the bytes of the same bodies.
#[test]
fn the_trial_of_upload() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_trial_of_upload");
    let (source, built) = std_trial(&dir, "upload");
    // An archive of entries that are stored, or that say they are compressed from `claimed` bytes.
    type Entry<'a> = (String, &'a [u8], Option<u32>);
    let archive = |entries: &[Entry<'_>]| -> Vec<u8> {
        let crc32 = |data: &[u8]| {
            !data.iter().fold(!0u32, |crc, &byte| (0..8).fold(crc ^ u32::from(byte), |c, _| (c >> 1) ^ (0xEDB8_8320 & (c & 1).wrapping_neg())))
        };
        let (mut out, mut central) = (Vec::new(), Vec::new());
        for (name, data, claimed) in entries {
            let mut head = Vec::new();
            for field in [20u16, 0x800, if claimed.is_some() { 8 } else { 0 }, 0, 0x5A21] {
                head.extend(field.to_le_bytes());
            }
            for field in [crc32(data), data.len() as u32, claimed.unwrap_or(data.len() as u32), name.len() as u32] {
                head.extend(field.to_le_bytes());
            }
            let at = out.len() as u32;
            out.extend([b"PK\x03\x04".as_slice(), &head, name.as_bytes(), data].concat());
            central.extend([b"PK\x01\x02\x14\x00".as_slice(), &head, &[0; 10], &at.to_le_bytes(), name.as_bytes()].concat());
        }
        let count = (entries.len() as u16).to_le_bytes();
        let end = [(central.len() as u32).to_le_bytes(), (out.len() as u32).to_le_bytes()].concat();
        [out.as_slice(), &central, b"PK\x05\x06\0\0\0\0", &count, &count, &end, &[0; 2]].concat()
    };
    let bytes: Vec<u8> = (0..=255).collect();
    let types: Entry<'_> = ("[Content_Types].xml".to_string(), b"<Types/>", None);
    let document: Vec<Entry<'_>> = vec![
        types.clone(),
        ("word/document.xml".to_string(), "<w:p>Merhaba dünya</w:p>".as_bytes(), None),
        ("word/media/image1.png".to_string(), &bytes, None),
    ];
    let with = |more: Vec<Entry<'static>>| archive(&document.iter().cloned().chain(more).collect::<Vec<_>>());
    let icons = |count: usize| (0..count).map(|i| (format!("word/media/{i}.svg"), b"".as_slice(), None)).collect();
    let whole = archive(&document);
    let mut changed = whole.clone();
    let word = whole.windows(7).position(|w| w == b"Merhaba").unwrap();
    changed[word] = b'N';
    // The name of the body, its bytes, and its signature under the key.
    let bodies: [(&str, Vec<u8>, &str); 10] = [
        ("whole.docx", whole.clone(), "f142927ec82babb2df1205b3ed652a320324ca3c4c39d8ffc3abeddc9cf1174b"),
        ("full.docx", with(icons(997)), "84764d3822527a4fb58abff2092e196cfd2a09192dfc60230df14160443c6291"),
        ("many.docx", with(icons(998)), "ae93d9eca0e7a3397196df46e0b160e31c8062197d64d481fbaec1cfa93fec83"),
        ("cut.docx", whole[..200].to_vec(), "07854abd4e7f27a0269a2c7a81b7097998f326d8627999df476ae7d5d567326c"),
        ("letter.pdf", b"%PDF-1.7\n% no archive".to_vec(), "2c29d768529126e66e9af1eab8ac95c4f7c479b7b07633e736a45d1ce77c14d2"),
        ("changed.docx", changed, "4dd8792322ffbb03f5135a7204fd78b741ad0460dc2ba4fcd474d505cc267866"),
        (
            "leads-out.docx",
            with(vec![("../../etc/cron.d/job".to_string(), b"* * * * *", None)]),
            "75529e3153e705c5fd5dd459a24adbd0c80d7dcf9e19d05dcd8934c629ec29bf",
        ),
        (
            "bomb.docx",
            with(vec![("word/embeddings/sheet1.bin".to_string(), &[0; 9], Some(60_000_000))]),
            "20fa200271f3ed23b9b2e9c6a946476c32f8305079865626a307e63fe0bed06d",
        ),
        (
            "latin.docx",
            archive(&[types.clone(), ("word/document.xml".to_string(), b"<w:p>d\xfcnya</w:p>", None)]),
            "01564c10eb3913dd094631272d7e9d74ac18b4d09d67951eb93c08ddb5f3b492",
        ),
        (
            "sheet.xlsx",
            archive(&[types, ("xl/workbook.xml".to_string(), b"<workbook/>", None)]),
            "e018cb11cb9f2d0409fd9d9ba98918e6b208c7018ae3355b93a66f020297a787",
        ),
    ];
    let inbox = dir.join("inbox");
    std::fs::create_dir_all(&inbox).unwrap();
    std::fs::write(inbox.join("key"), "the key both sides hold").unwrap();
    let mut requests = String::new();
    for (name, body, signature) in &bodies {
        std::fs::write(inbox.join(name), body).unwrap();
        requests += &format!("sha256={signature} {name}\n");
    }
    // The signature of another body, one cut short, one that is no hex and one that says nothing of how it was made.
    let signature = bodies[0].2;
    requests += &format!("sha256={} whole.docx\nsha256={} whole.docx\n", bodies[1].2, &signature[..62]);
    requests += &format!("sha256=x{} whole.docx\n{signature} whole.docx\n", &signature[1..]);
    std::fs::write(inbox.join("requests.txt"), requests).unwrap();
    let compiled = |args: &[&str]| {
        ran(&Command::new(&built).args(args).env_remove("SG_LOG").current_dir(&dir).stdin(Stdio::null()).finished())
    };
    let interpreted = |args: &[&str]| {
        let mut words = vec![source.as_str()];
        words.extend_from_slice(args);
        ran(&Command::new(env!("CARGO_BIN_EXE_sg")).args(words).env_remove("SG_LOG").current_dir(&dir).stdin(Stdio::null()).finished())
    };
    let runs: [(&str, &Run<'_>); 2] = [("interpreted", &interpreted), ("compiled", &compiled)];
    for (way, run) in runs {
        // Every upload once, and then all of them once more.
        let once = "201 2\n400 5\n401 4\n413 2\n422 1\nentries 1003\ntext 50\nnames a205cbc606d19dd2\nanswers 40127\n";
        let twice = "201 4\n400 10\n401 8\n413 4\n422 2\nentries 2006\ntext 100\nnames 440b978c0da33ba4\nanswers 80254\n";
        let (code, output, error) = run(&["14", "inbox"]);
        assert_eq!((code, output.as_str()), (0, once), "{way}: {error}");
        let told: Vec<&str> = error.lines().collect();
        assert_eq!(told.len(), 14, "{way}: {error}");
        let kept = r#""fields":{"upload":0,"status":201,"why":"kept","bytes":653,"entries":3,"sha256":"0dae49d704ca1bcadcb317e2f5b757561b36fc253438a0d7b7388a4f958d752d"}}"#;
        assert!(told[0].ends_with(kept), "{way}: {}", told[0]);
        let reasons = [
            (2, "the archive has too many entries"),
            (3, "the body is not a whole archive"),
            (4, "the body is not a whole archive"),
            (5, "the body is not a whole archive"),
            (6, "a name in the archive leads out of it"),
            (7, "the archive opens into too much"),
            (8, "the text is not one"),
            (9, "the archive has no text"),
            (10, "the signature is not that of the body"),
            (13, "the signature is not that of the body"),
        ];
        for (upload, why) in reasons {
            assert!(told[upload].contains(&format!(r#""why":"{why}""#)), "{way}: {}", told[upload]);
        }
        let (code, output, error) = run(&["28", "inbox"]);
        assert_eq!((code, output.as_str()), (0, twice), "{way}: {error}");
        // The arguments, and the exit code.
        for (args, expected) in [(["10", "missing"], 1), (["often", "inbox"], 2), (["-1", "inbox"], 2)] {
            let (code, output, error) = run(&args);
            assert_eq!((code, output.as_str()), (expected, ""), "{way}, {args:?}: {error}");
            assert!(!error.is_empty(), "{way}, {args:?}");
        }
    }
}

/// A way of running a program: the exit code, the output and the standard error.
type Run<'a> = dyn Fn(&[&str]) -> (i32, String, String) + 'a;

/// The trial of `std`'s log (choices 1667, 1670, 4319), run small, interpreted and compiled: each line
/// on the standard error is a time to the millisecond, `INFO ` and the message, or one of JSON with the
/// values of its template and of its logger under `fields`; the lines of several tasks are whole lines,
/// every message there once; a line that is off, by its level or its category, writes nothing and makes
/// nothing of what it would have said.
#[test]
fn the_trial_of_log() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_trial_of_log");
    let (source, built) = std_trial(&dir, "log");
    let compiled = |args: &[&str]| {
        ran(&Command::new(&built).args(args).env_remove("SG_LOG").current_dir(&dir).stdin(Stdio::null()).finished())
    };
    let interpreted = |args: &[&str]| {
        let mut words = vec![source.as_str()];
        words.extend_from_slice(args);
        ran(&Command::new(env!("CARGO_BIN_EXE_sg")).args(words).env_remove("SG_LOG").current_dir(&dir).stdin(Stdio::null()).finished())
    };
    // The messages of the lines, each line held to its form, in order of their text.
    let messages = |error: &str| {
        let mut seen: Vec<String> = error
            .lines()
            .map(|line| {
                let (time, rest) = line.split_at(24);
                let digits = time.bytes().enumerate().all(|(i, b)| match i {
                    4 | 7 => b == b'-',
                    10 => b == b'T',
                    13 | 16 => b == b':',
                    19 => b == b'.',
                    23 => b == b'Z',
                    _ => b.is_ascii_digit(),
                });
                assert!(digits, "{line:?}");
                rest.strip_prefix(" INFO  ").unwrap_or_else(|| panic!("{line:?}")).to_string()
            })
            .collect();
        seen.sort();
        seen
    };
    // The lines of JSON after their time, which is held to its form.
    let json = |error: &str| -> Vec<String> {
        error
            .lines()
            .map(|line| {
                let rest = line.strip_prefix("{\"time\":\"").unwrap_or_else(|| panic!("{line:?}"));
                assert_eq!((&rest[4..5], &rest[10..11], &rest[23..26]), ("-", "T", "Z\","), "{line:?}");
                rest[26..].to_string()
            })
            .collect()
    };
    let runs: [&Run<'_>; 2] = [&interpreted, &compiled];
    for run in runs {
        let (code, output, error) = run(&["lines", "3", "short"]);
        assert_eq!((code, output.as_str()), (0, "lines 3\n"));
        assert_eq!(messages(&error), ["request 0 took 0 ms", "request 1 took 7 ms", "request 2 took 14 ms"]);
        // A tab somebody else sent is written as `\t`; letters past ASCII and quotes as they are.
        let (code, output, error) = run(&["lines", "5", "long"]);
        assert_eq!((code, output.as_str()), (0, "lines 5\n"));
        let long = messages(&error);
        assert!(long[0].starts_with("request 0 from Mozilla/5.0 (Macintosh; "), "{long:?}");
        assert!(long[0].ends_with(r#" "Şirket Tarayıcısı"\tsürüm 4.1 (kurumsal; İstanbul)"#), "{long:?}");
        assert_eq!(long[4], long[0].replace("request 0 ", "request 4 "));
        assert_eq!(run(&["off", "1000", "program"]), (0, "lines 0 of 1000\nsum 499500\n".to_string(), String::new()));
        // The text of a line that is off is never made.
        assert_eq!(run(&["off", "1000", "category"]), (0, "lines 0 of 1000\ndescribed 0\nsum 499500\n".to_string(), String::new()));
        // The last task takes what is left over.
        for (count, many, shares) in [("100", "4", vec![25; 4]), ("100", "7", vec![14, 14, 14, 14, 14, 14, 16]), ("3", "1", vec![3])] {
            let (code, output, error) = run(&["tasks", count, many]);
            assert_eq!((code, output), (0, format!("lines {count}\n")));
            let mut expected: Vec<String> = shares
                .iter()
                .enumerate()
                .flat_map(|(task, &share)| (0..share).map(move |i| format!("task {task} request {i} took {} ms", i * 7 % 1000)))
                .collect();
            expected.sort();
            assert_eq!(messages(&error), expected);
        }
        let (code, output, error) = run(&["fields", "2", "short"]);
        assert_eq!((code, output.as_str()), (0, "lines 2\n"));
        assert_eq!(
            json(&error)[1],
            r#""level":"info","message":"POST /orders/1842 gave 201 in 7.125 ms: 31 bytes to 198.51.100.23, user 1 with okhttp/4.12, trace 00f067aa0ba902b7, cached false","#.to_string()
                + r#""template":"{method} {path} gave {status} in {ms} ms: {bytes} bytes to {client}, user {user} with {agent}, trace {trace}, cached {cached}","#
                + r#""fields":{"method":"POST","path":"/orders/1842","status":201,"ms":7.125,"bytes":31,"client":"198.51.100.23","user":1,"agent":"okhttp/4.12","trace":"00f067aa0ba902b7","cached":false}}"#
        );
        let (code, output, error) = run(&["fields", "2", "long"]);
        assert_eq!((code, output.as_str()), (0, "lines 2\n"));
        assert!(json(&error)[1].contains(r#"Mobile Safari/537.36 \"買い物\"\tアプリ 12.4.1","trace":"00f067aa0ba902b7","cached":false}}"#), "{error}");
        let (code, output, error) = run(&["context", "2", "ten"]);
        assert_eq!((code, output.as_str()), (0, "lines 2\n"));
        assert_eq!(
            json(&error)[1],
            r#""level":"info","category":"shop.http","message":"request 1 took 7 ms","template":"request {request} took {ms} ms","#.to_string()
                + r#""fields":{"request":1,"ms":7,"service":"orders","version":"4.12.0","host":"ist-web-07","region":"eu-central-1","zone":"eu-central-1b","#
                + r#""pid":4821,"shard":12,"canary":false,"weight":0.25,"trace":"4bf92f3577b34da6"}}"#
        );
        let (code, output, error) = run(&["context", "1", "two"]);
        assert_eq!((code, output.as_str()), (0, "lines 1\n"));
        assert_eq!(
            json(&error),
            [r#""level":"info","category":"shop.http","message":"served","template":"served","fields":{"service":"orders","version":"4.12.0"}}"#]
        );
    }
    for wrong in [&["lines", "many", "short"][..], &["lines", "3"], &["tasks", "3", "0"], &["fields", "3", "ten"], &["context", "3", "short"]] {
        assert_eq!(compiled(wrong).0, 2, "a wrong use: {wrong:?}");
    }
}

/// The trial of the network (choices 1678-1682, 4400), run small, interpreted and compiled, async and
/// blocking: what came back over the loopback is what Go's `net`, `std::net` and `tokio`
/// count, and the addresses are written as they and Python's `ipaddress` write them.
#[test]
fn the_trial_of_net() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_trial_of_net");
    let (source, built) = std_trial(&dir, "net");
    std::fs::write(dir.join("lines.txt"), "one\r\ntwo two\n\nlast").unwrap();
    std::fs::write(
        dir.join("addresses.txt"),
        "1.2.3.4:80\n[2001:0DB8:0000:0000:0000:0000:0000:0001]:443\n[fe80::1:0:0:0]:0\n[0:0:0:0:0:0:0:1]:65535\n\
         255.255.255.255:8080\nnot an address\n01.2.3.4:80\n1.2.3.4:65536\n",
    )
    .unwrap();
    let compiled = |args: &[&str]| ran(&Command::new(&built).args(args).current_dir(&dir).stdin(Stdio::null()).finished());
    let interpreted = |args: &[&str]| {
        let mut words = vec![source.as_str()];
        words.extend_from_slice(args);
        ran(&Command::new(env!("CARGO_BIN_EXE_sg")).args(words).current_dir(&dir).stdin(Stdio::null()).finished())
    };
    let cases: [(&[&str], &str); 13] = [
        (&["echo", "MODE", "64", "8", "100"], "connections 8\nmessages 800\nbytes 51200\nsum 39600\n"),
        (&["echo", "MODE", "4096", "2", "300"], "connections 2\nmessages 600\nbytes 2457600\nsum 67172\n"),
        (&["connect", "MODE", "100", "1", "1"], "connections 100\nbytes 100\n"),
        (&["connect", "MODE", "33", "4", "4096"], "connections 33\nbytes 135168\n"),
        (&["stream", "MODE", "2", "4096"], "bytes 2097152\nsum 3375104\n"),
        (&["both", "MODE", "1", "65536", "1"], "bytes 2097152\nsum 3375104\n"),
        (&["both", "MODE", "1", "1000", "5"], "bytes 10480000\nsum 21875690\n"),
        (&["lines", "MODE", "lines.txt"], "lines 4\nbytes 14\nlongest 7\n"),
        (&["udp", "MODE", "1024", "4", "50"], "sockets 4\nmessages 200\nbytes 204800\nsum 4900\n"),
        (&["limit", "64", "8", "21", "kept"], "connections 8\nmessages 168\nbytes 10752\nsum 1680\npassed 0\n"),
        (&["limit", "64", "8", "21", "passed"], "connections 8\nmessages 88\nbytes 5632\nsum 880\npassed 80\n"),
        (&["idle", "20", "100000"], "connections 20\nbytes 2000000\n"),
        (&["address", "addresses.txt"], ADDRESSES),
    ];
    for (args, expected) in cases {
        for mode in ["async", "blocking"] {
            if mode == "blocking" && !args.contains(&"MODE") {
                continue;
            }
            let args: Vec<&str> = args.iter().map(|&a| if a == "MODE" { mode } else { a }).collect();
            assert_eq!(interpreted(&args), (0, expected.to_string(), String::new()), "{args:?}, interpreted");
            assert_eq!(compiled(&args), (0, expected.to_string(), String::new()), "{args:?}, compiled");
        }
    }
    let written = "1.2.3.4:80\n[2001:db8::1]:443\n[fe80::1:0:0:0]:0\n[::1]:65535\n255.255.255.255:8080\ninvalid\ninvalid\ninvalid\n";
    assert_eq!(interpreted(&["print", "addresses.txt", "interpreted.txt"]), (0, String::new(), String::new()));
    assert_eq!(compiled(&["print", "addresses.txt", "compiled.txt"]), (0, String::new(), String::new()));
    assert_eq!(std::fs::read_to_string(dir.join("interpreted.txt")).unwrap(), written, "interpreted");
    assert_eq!(std::fs::read_to_string(dir.join("compiled.txt")).unwrap(), written, "compiled");
    assert_eq!(compiled(&["address", "missing.txt"]).0, 1, "a missing file");
    assert_eq!(compiled(&["echo", "now", "64", "8", "100"]).0, 2, "a wrong use");
    assert_eq!(compiled(&["udp", "async", "65536", "1", "1"]).0, 2, "a datagram too large");
    assert_eq!(compiled(&["limit", "64", "8", "21", "often"]).0, 2, "a wrong way");
}

/// A server that a test started, ended with the test, also with one that fails.
struct Served(std::process::Child);

impl Drop for Served {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl Served {
    /// Starts `program`, which writes the ports it listens on, a line each, before it takes a connection.
    fn start<const N: usize>(program: &mut Command) -> (Served, [u16; N]) {
        use std::io::BufRead;
        let mut child = program.stdin(Stdio::null()).stdout(Stdio::piped()).spawn().unwrap();
        let mut lines = std::io::BufReader::new(child.stdout.take().unwrap()).lines();
        let served = Served(child);
        (served, std::array::from_fn(|_| lines.next().unwrap().unwrap().parse().unwrap()))
    }
}

/// What `trials/peer.c` says of the bytes it was sent: Fletcher's sum over words of eight bytes, the length added.
fn check_of_peer(bytes: &[u8]) -> u64 {
    let (mut a, mut b) = (0u64, 0u64);
    let (words, rest) = bytes.as_chunks::<8>();
    for &word in words {
        a = a.wrapping_add(u64::from_le_bytes(word));
        b = b.wrapping_add(a);
    }
    let rest = rest.iter().rev().fold(0u64, |word, &byte| word << 8 | u64::from(byte));
    a = a.wrapping_add(rest).wrapping_add(bytes.len() as u64);
    b = b.wrapping_add(a);
    (a ^ b.rotate_left(1)).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 33
}

/// The trial of a database (choice 4503), run small: the SG program with the driver of SQLite of the examples beside it,
/// interpreted and compiled, puts in and reads back what Python worked out, on a file in use by several tasks too, and
/// ends with 1 on a file it cannot use and with 2 on a wrong use.
#[test]
fn the_trial_of_sql() {
    // The golden tests run the driver on Windows.
    if !has_compiler() || cfg!(windows) {
        return;
    }
    let dir = work("the_trial_of_sql");
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let source = dir.join("sql");
    std::fs::create_dir_all(source.join("sqlite")).unwrap();
    std::fs::copy(root.parent().unwrap().join("trials/std/sql/sg/main.sg"), source.join("main.sg")).unwrap();
    std::fs::copy(root.join("examples/sql/sqlite/sqlite.sg"), source.join("sqlite/sqlite.sg")).unwrap();
    assert_eq!(ran(&sg(&dir, &["build", "sql", "--release", "-o", "built"])), (0, String::new(), String::new()));
    std::fs::write(dir.join("text.db"), "this is a text and no database, however long it may be\n".repeat(20)).unwrap();
    std::fs::write(dir.join("empty.db"), "").unwrap();
    const TREE: &str = "users 2\narticles 6\ncomments 24\nids 417\nseconds 19440\nbytes 408\n";
    // The arguments, the exit code, what is printed, and what the error holds. A file made by one is read by those after it.
    let cases: [(&[&str], i32, &str, &str); 22] = [
        (&["insert", "users.db", "10"], 0, "rows 10\n", ""),
        (&["users", "users.db", "2"], 0, "rows 20\nids 110\nseconds 5400\nbytes 480\nactive 20\n", ""),
        // More texts than the driver keeps prepared.
        (&["statements", "users.db", "300", "2"], 0, "rows 600\nids 3300\nseconds 162000\nbytes 14400\nactive 600\n", ""),
        (&["together", "users.db", "4"], 0, "rows 40\nids 220\nseconds 10800\nbytes 960\nactive 40\n", ""),
        // So many that some open the file while the writer has it: they wait, and none is told that it is locked.
        (&["beside", "users.db", "16", "20", "30"], 0, "rows 3200\nids 17600\nseconds 864000\nbytes 76800\nactive 3200\nwritten 300\n", ""),
        (&["insert-wide", "wide.db", "20"], 0, "rows 20\n", ""),
        (
            &["wide", "wide.db", "1"],
            0,
            "rows 20\nnulls 84\nids 210\naccounts 40486326622140\ntexts 603\ncents 5226381\nparts 4067\npaid 3\nphotos 3030\ncreated 20003812919\nshipped 32101790620\ndays 225015\ntokens 3234\n",
            "",
        ),
        (&["insert-posts", "posts.db", "2", "3", "4", "other"], 0, "rows 32\n", ""),
        (&["posts", "posts.db", "2", "1"], 0, "users 2\narticles 6\ncomments 24\nids 417\nseconds 1895501296\nbytes 2778\n", ""),
        (&["insert-tree", "tree.db", "2", "3", "4"], 0, "rows 32\n", ""),
        (&["tree", "tree.db", "1"], 0, TREE, ""),
        (&["typed", "tree.db", "1"], 0, "rows 24\nids 540\nseconds 25200\nbytes 1152\nactive 12\n", ""),
        // The tables are there already.
        (&["insert", "users.db", "10"], 1, "", "sql: "),
        (&["users", "empty.db", "1"], 1, "", "no such table: users"),
        (&["users", "text.db", "1"], 1, "", "file is not a database"),
        (&["insert", "missing/folder/out.db", "10"], 1, "", "unable to open database file"),
        (&["blobs", "users.db", "1"], 1, "", "no such table: files"),
        (&["users", "users.db", "0"], 2, "", "usage: "),
        (&["users", "users.db", "often"], 2, "", "usage: "),
        (&["users", "users.db"], 2, "", "usage: "),
        (&["insert-posts", "more.db", "2", "3", "4", "long"], 2, "", "usage: "),
        (&["drop", "users.db", "1"], 2, "", "usage: "),
    ];
    for way in ["interpreted", "compiled"] {
        for made in ["users.db", "wide.db", "posts.db", "tree.db"] {
            let _ = std::fs::remove_file(dir.join(made));
        }
        for (args, code, expected, why) in cases {
            let (exit, printed, error) = if way == "compiled" {
                ran(&Command::new(dir.join("built")).args(args).current_dir(&dir).stdin(Stdio::null()).finished())
            } else {
                let mut words = vec!["sql"];
                words.extend_from_slice(args);
                ran(&sg(&dir, &words))
            };
            assert_eq!((exit, printed.as_str()), (code, expected), "{args:?}, {way}: {error}");
            assert!(error.contains(why) && error.is_empty() == why.is_empty(), "{args:?}, {way}: {error}");
        }
    }
}

/// The trial of the client of HTTP (choice 4402), run small, interpreted and compiled, against `trials/peer.c`, which
/// says what came to it and over how many connections, and against a server of SG for the orders and for HTTP/2: every answer comes whole, what is sent arrives byte for
/// byte, no more connections are opened than are allowed, and a call past its limit of time is cut off.
#[test]
fn the_trial_of_http_client() {
    // `peer.c` is written for Linux and macOS.
    if !has_compiler() || cfg!(windows) {
        return;
    }
    const ORDER: &str = r#"{"id":7,"customer":"Zoë \"Z\" Weiß","email":"z@example.com","currency":"EUR","paid":true,"lines":[{"sku":"A1","name":"a lamp","quantity":2,"cents":150},{"sku":"B2","name":"şemsiye","quantity":1,"cents":99}]}"#;
    const SITE: &str = r#"
        struct Site : IHttpApplication {
            string order

            public async Result<void, IoError> handleAsync(read this, ref HttpContext ctx) {
                var path = ctx.request.path().clone()
                if path == "/small" {
                    return await ctx.response.respondAsync(200, "text/plain", "what is small".asBytes())
                }
                var number = path.startsWith("/orders/") ? int.parse(path[8..]) ?? 3 : 3
                if number % 8 == 3 {
                    return await ctx.response.respondAsync(404, "text/plain", "there is none".asBytes())
                }
                if number % 8 == 7 {
                    return await ctx.response.respondAsync(500, "text/plain", "it failed".asBytes())
                }
                return await ctx.response.respondAsync(200, "application/json", this.order.asBytes())
            }
        }

        async Result<void, IoError> main() {
            var server = HttpServer(Site { order = try await File.readTextAsync("order.json") }, HttpServerOptions { stopOnSignals = false })
            try server.listen("127.0.0.1:0")
            try server.listen("127.0.0.1:0", ListenOptions { protocols = HttpProtocols.Http2 })
            for port in server.ports() {
                print(port)
            }
            try Stdout.flush()
            return await server.runAsync(CancellationToken.None)
        }
    "#;
    let dir = work("the_trial_of_http_client");
    std::fs::write(dir.join("order.json"), ORDER).unwrap();
    std::fs::write(dir.join("site.sg"), SITE).unwrap();
    let ((source, built), site) = std::thread::scope(|s| {
        let site = s.spawn(|| ran(&sg(&dir, &["build", "site.sg", "-o", "site"])));
        (std_trial(&dir, "http_client"), site.join().unwrap())
    });
    assert_eq!(site, (0, String::new(), String::new()), "the site");
    let peer = dir.join("peer");
    let code = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("trials").join("peer.c");
    let made = Command::new(sg::cc::compiler().unwrap()).args(["-O2", "-Wall", "-Werror", "-pthread", "-o"]).arg(&peer).arg(code).finished();
    assert_eq!(ran(&made), (0, String::new(), String::new()), "the peer");
    let (_site, [site, site2]) = Served::start(Command::new(dir.join("site")).current_dir(&dir));
    // How many connections the peer has taken, this one not counted.
    let accepted = |peer: u16| {
        use std::io::{Read, Write};
        let mut asked = std::net::TcpStream::connect(("127.0.0.1", peer)).unwrap();
        asked.write_all(b"GET /accepted HTTP/1.1\r\n\r\n").unwrap();
        asked.shutdown(std::net::Shutdown::Write).unwrap();
        let mut said = String::new();
        asked.read_to_string(&mut said).unwrap();
        said.rsplit("\r\n").next().unwrap().parse::<u64>().unwrap()
    };
    let bytes: Vec<u8> = (0..300_001u32).map(|i| (i * 7 % 251) as u8).collect();
    std::fs::write(dir.join("sent.bin"), &bytes).unwrap();
    // In the order of their names, one with nothing in it and one with what looks like the start of a boundary.
    std::fs::create_dir_all(dir.join("files")).unwrap();
    let files: [(&str, &[u8]); 3] = [("a.jpg", &bytes[..100_000]), ("b.jpg", b""), ("c.jpg", b"\r\n--\r\n\r\n--x")];
    for (name, held) in files {
        std::fs::write(dir.join("files").join(name), held).unwrap();
    }
    let form = files.map(|(_, held)| held).concat();
    // Each part of the cases has a peer of its own, which counts what is opened, and so the parts of both ways run beside one another.
    const PARTS: usize = 3;
    let try_part = |way: &str, first: &[&str], part: usize| {
        let (_peer, [port]) = Served::start(&mut Command::new(&peer));
        let (peer, site, site2) = (format!("http://127.0.0.1:{port}"), format!("http://127.0.0.1:{site}"), format!("http://127.0.0.1:{site2}"));
        // The arguments, what is printed, and the most connections to the peer that may take.
        let cases: [(String, String, u64); 11] = [
            (format!("calls {peer}/quick 50"), "answers 50\nbytes 51200\nsum 500\n".to_string(), 1),
            (format!("many {peer}/quick 20 10 5"), "answers 200\nbytes 204800\nsum 2000\n".to_string(), 5),
            (format!("many {peer}/quick 4 10 0"), "answers 40\nbytes 40960\nsum 400\n".to_string(), 4),
            (format!("h2 {site2}/small 5 10"), format!("answers 50\nbytes 650\nsum {}\n", 50 * u64::from(b'l')), 0),
            (
                format!("json {site}/orders {peer}/orders 4 25"),
                format!("orders 75\nlines 150\ncents 29925\nmissing 13\nfailed 12\nsent {}\ncheck {}\n", 75 * ORDER.len(), 75 * check_of_peer(ORDER.as_bytes())),
                4,
            ),
            (format!("download {peer}/quick"), "bytes 1024\n".to_string(), 1),
            (format!("download {peer}/quick {way}-received.txt"), "bytes 1024\n".to_string(), 1),
            (format!("upload {peer}/sink sent.bin"), format!("bytes 300001\ncheck {}\n", check_of_peer(&bytes)), 1),
            (format!("parts {peer}/parts files 2"), format!("parts 6\nbytes {}\ncheck {}\n", form.len() * 2, check_of_peer(&form) * 2), 1),
            (format!("limit {peer}/quick - 4 10"), "answers 40\nbytes 40960\nsum 400\ncut 0\n".to_string(), 4),
            // Each call that is cut off takes its connection with it.
            (format!("limit {peer}/quick {peer}/slow?ms=60000 4 4"), "answers 8\nbytes 8192\nsum 80\ncut 8\n".to_string(), 12),
        ];
        let run = |line: &str| ran(&Command::new(first[0]).args(&first[1..]).args(line.split(' ')).current_dir(&dir).stdin(Stdio::null()).finished());
        for (line, expected, most) in cases.iter().skip(part).step_by(PARTS) {
            let before = accepted(port);
            assert_eq!(run(line), (0, expected.clone(), String::new()), "{line}, {way}");
            let opened = accepted(port) - before;
            assert!(opened <= *most, "{line}, {way}: {opened} connections");
            if line.ends_with("-received.txt") {
                let received = std::fs::read_to_string(dir.join(format!("{way}-received.txt"))).unwrap();
                assert_eq!(received, "What a service answers that has it at hand, 64 bytes to a line.\n".repeat(16), "{way}");
            }
        }
        if part == 0 {
            assert_eq!(run(&format!("rate {peer}/quick 200 1 4 {way}-took.txt")), (0, "calls 200\n".to_string(), String::new()), "{way}");
            let took = std::fs::read_to_string(dir.join(format!("{way}-took.txt"))).unwrap();
            assert_eq!(took.lines().filter(|line| line.parse::<u64>().unwrap() > 0).count(), 200, "{way}");
        }
        // What fails: an answer of another status, a connection that ends without one, a file and a root that are not there.
        let failing = [
            (format!("calls {site}/missing 1"), "404"),
            (format!("calls {peer}/missing 1"), ""),
            (format!("upload {peer}/sink missing.bin"), "missing.bin"),
            (format!("rate {peer}/quick 200 1 4 missing.txt missing.pem"), "missing.pem"),
        ];
        for (line, why) in failing.iter().skip(part).step_by(PARTS) {
            let (code, printed, error) = run(line);
            assert_eq!((code, printed.as_str()), (1, ""), "{line}, {way}: {error}");
            assert!(error.starts_with("http_client: ") && error.contains(why), "{line}, {way}: {error}");
        }
        let wrong = [format!("calls {peer}/quick"), "calls nowhere 1".to_string(), format!("many {peer}/quick 0 1 1"), format!("ask {peer}/quick 1")];
        for line in wrong.iter().skip(part).step_by(PARTS) {
            assert_eq!(run(line).0, 2, "a wrong use: {line}, {way}");
        }
    };
    std::thread::scope(|s| {
        for part in 0..PARTS {
            let try_part = &try_part;
            let (interpreted, compiled) = ([env!("CARGO_BIN_EXE_sg"), &source], [built.as_str()]);
            s.spawn(move || try_part("interpreted", &interpreted, part));
            s.spawn(move || try_part("compiled", &compiled, part));
        }
    });
}

/// The trials of `depot` run one at a time. Each starts servers and clients that hold one another
/// to limits of time (10 s to connect, 2 s under `--brief`), and one floods its server; four at once,
/// on the four processors of a runner of Windows on Arm, left a request of the soak to its client's
/// limit, never reaching the server. One at a time among processes too, as `cargo nextest` runs
/// each test in one of its own.
fn depot_alone() -> std::fs::File {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join("cli");
    std::fs::create_dir_all(&dir).unwrap();
    common::held(&dir.join("depot.lock"))
}

/// The folder of SG's server and client of `depot`, built once for a run of the tests, for the
/// trials that run them (`DEPOT_BUILT` of `check.py`): each of the seven runs of `check.py` built
/// both again, near 10 s of the 150 the trials take one after another.
fn depot_built() -> PathBuf {
    static BUILT: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    BUILT
        .get_or_init(|| {
            let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join("cli").join("depot_built");
            common::once_for_the_run(&dir, || {
                let sources = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("trials").join("depot").join("sg");
                for side in ["server", "client"] {
                    let out = dir.join(format!("sg-{side}{}", std::env::consts::EXE_SUFFIX));
                    let built = Command::new(env!("CARGO_BIN_EXE_sg")).arg("build").arg(sources.join(format!("{side}.sg"))).arg("--release").arg("-o").arg(&out).stdin(Stdio::null()).finished();
                    let (code, output, error) = ran(&built);
                    assert_eq!(code, 0, "the {side} of depot is not built:\n{output}{error}");
                }
            });
            dir
        })
        .clone()
}

/// The trial of `depot` (choices 3444-3450), the SG half of it: `trials/depot/check.py` makes the
/// requests of a scenario from a seed, sends them with the client in SG to the server in SG, and
/// holds every answer, what the server counted and the files it keeps to its model: the short
/// scenario compiled, the tiny one with each of the two interpreted. Go and Rust are held to the same
/// model by running `check.py` by hand. Without Python, not tested.
#[test]
fn the_trial_of_depot() {
    if !has_compiler() {
        return;
    }
    let _alone = depot_alone();
    let Some(python) = ["python3", "python"].into_iter().find(|name| Command::new(name).arg("--version").output().is_ok_and(|out| out.status.success())) else {
        eprintln!("no Python found: the trial of depot is not tested");
        return;
    };
    let dir = work("the_trial_of_depot");
    let check = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("trials").join("depot").join("check.py");
    for args in [["--short", "--servers", "sg", "--clients", "sg"], ["--tiny", "--servers", "sg,sg-i", "--clients", "sg,sg-i"]] {
        let out = Command::new(python)
            .arg(&check)
            .args(args)
            .env("SG_COMPILER", env!("CARGO_BIN_EXE_sg"))
            .env("DEPOT_TARGET", &dir)
            .env("DEPOT_BUILT", depot_built())
            .stdin(Stdio::null())
            .finished_within(DEPOT_LIMIT);
        let (code, output, error) = ran(&out);
        assert_eq!(code, 0, "{args:?}:\n{output}{error}");
        // Python ends its lines with `\r\n` on Windows.
        assert!(output.trim_end().ends_with("held to the model"), "{args:?}:\n{output}{error}");
    }
}

/// A run of hours and a stop on `depot` (choices 3468-3470), short, on SG's server and client
/// compiled: the short scenario round after round for 20 s on one server, each round held to the
/// model and emptied after, the server's descriptors ending where they began (its memory is held
/// in a run of five minutes or more); then 500 requests in flight to `/slow` when SIGTERM comes, each answered whole, and the server
/// ending with 0 within its 25 s. Without Python, not tested. `check.py --soak 60` and `--stop` run
/// the long ones, on the three servers, SG's under the sanitizers too.
#[test]
fn the_depot_soaks_and_stops() {
    if !has_compiler() {
        return;
    }
    let _alone = depot_alone();
    let Some(python) = ["python3", "python"].into_iter().find(|name| Command::new(name).arg("--version").output().is_ok_and(|out| out.status.success())) else {
        eprintln!("no Python found: the soak of depot is not tested");
        return;
    };
    let dir = work("the_depot_soaks_and_stops");
    let check = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("trials").join("depot").join("check.py");
    let runs: [(&[&str], &str); 2] = [
        (&["--soak", "0.34", "--no-sanitizers", "--servers", "sg", "--clients", "sg"], "soaked for 0.34 minutes"),
        (&["--stop", "--short", "--servers", "sg", "--clients", "sg"], "stopped in order under 500 requests"),
    ];
    for (args, end) in runs {
        let out = Command::new(python)
            .arg(&check)
            .args(args)
            .env("SG_COMPILER", env!("CARGO_BIN_EXE_sg"))
            .env("DEPOT_TARGET", &dir)
            .env("DEPOT_BUILT", depot_built())
            .stdin(Stdio::null())
            .finished();
        let (code, output, error) = ran(&out);
        assert_eq!(code, 0, "{args:?}:\n{output}{error}");
        // Python ends its lines with `\r\n` on Windows.
        assert!(output.trim_end().ends_with(end), "{args:?}:\n{output}{error}");
    }
}

/// The attack on `depot` (choices 3456-3458), on SG's server compiled, given the short limits of
/// `server --brief`: each limit at its edge and one byte past it, requests that would be smuggled,
/// clients that send a byte at a time, say nothing or do not read, a thousand requests pipelined,
/// resets and a flood, each answered as SG's documents say; between the parts a plain request is
/// answered, after it the server holds no more descriptors than before, and it ends at SIGTERM with
/// 0. The attack is in Go: without Go or Python, not tested. `check.py --attack` holds Go's and
/// Rust's servers to standing it too, and SG's with its own limits.
#[test]
fn the_depot_stands() {
    if !has_compiler() {
        return;
    }
    let _alone = depot_alone();
    let Some(python) = ["python3", "python"].into_iter().find(|name| Command::new(name).arg("--version").output().is_ok_and(|out| out.status.success())) else {
        eprintln!("no Python found: the attack on depot is not tested");
        return;
    };
    if !Command::new("go").arg("version").output().is_ok_and(|out| out.status.success()) {
        eprintln!("no Go found: the attack on depot is not tested");
        return;
    }
    let dir = work("the_depot_stands");
    let check = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("trials").join("depot").join("check.py");
    let out = Command::new(python)
        .arg(&check)
        .args(["--attack", "--short", "--servers", "sg"])
        .env("SG_COMPILER", env!("CARGO_BIN_EXE_sg"))
        .env("DEPOT_TARGET", &dir)
        .env("DEPOT_BUILT", depot_built())
        .stdin(Stdio::null())
        .finished();
    let (code, output, error) = ran(&out);
    assert_eq!(code, 0, "{output}{error}");
    assert!(output.trim_end().ends_with("stood the attack"), "{output}{error}");
}

/// The server that attacks the clients of `depot` (choices 3466, 3467), on SG's client compiled,
/// given 2 s for a read and for connecting: each limit of an answer at its edge and one byte past
/// it, heads that break HTTP, lengths that lie, chunks that are not chunks, a body cut short, one
/// that never ends and one that says less than it sends, a server that says nothing or a byte at a
/// time, resets, and over TLS certificates to refuse, a version too old, a handshake answered with
/// nothing or garbage and an answer cut without close_notify; each as SG's documents say, and a
/// plain request after each answered. Then the trial's pair in SG over HTTPS, through the front of
/// TLS in Go. Without Go or Python, not tested. `check.py --hostile` holds Go's and Rust's clients
/// to it too, and SG's interpreted.
#[test]
fn the_depot_clients_stand() {
    if !has_compiler() {
        return;
    }
    let _alone = depot_alone();
    let Some(python) = ["python3", "python"].into_iter().find(|name| Command::new(name).arg("--version").output().is_ok_and(|out| out.status.success())) else {
        eprintln!("no Python found: the server that attacks the clients of depot is not tested");
        return;
    };
    if !Command::new("go").arg("version").output().is_ok_and(|out| out.status.success()) {
        eprintln!("no Go found: the server that attacks the clients of depot is not tested");
        return;
    }
    let dir = work("the_depot_clients_stand");
    let check = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("trials").join("depot").join("check.py");
    let runs: [(&[&str], &str); 2] = [
        (&["--hostile", "--short", "--clients", "sg"], "met the hostile server"),
        (&["--tiny", "--https", "--servers", "sg", "--clients", "sg"], "held to the model over HTTPS"),
    ];
    for (args, end) in runs {
        let out = Command::new(python)
            .arg(&check)
            .args(args)
            .env("SG_COMPILER", env!("CARGO_BIN_EXE_sg"))
            .env("DEPOT_TARGET", &dir)
            .env("DEPOT_BUILT", depot_built())
            .stdin(Stdio::null())
            .finished();
        let (code, output, error) = ran(&out);
        assert_eq!(code, 0, "{args:?}:\n{output}{error}");
        assert!(output.trim_end().ends_with(end), "{args:?}:\n{output}{error}");
    }
}

/// A connection that always has more to read holds up no other task of the interpreter, as on
/// the threads of compiled code: its reads, each done without a wait, give the turn away every
/// 10 ms, and a timer whose time has come ends then, though a fiber is ready. A thread of this
/// test sends to the program as fast as it can for as long as it reads; the program's other task
/// waits 200 ms, says so and stops the reading. The trial's hostile server found it: a client read
/// as fast as a body came never let the others' times run out.
#[test]
fn a_connection_always_read_holds_up_no_other_task() {
    const PROGRAM: &str = r#"async long drink(int port, CancellationToken stop) {
    var stream = match await TcpStream.connectAsync($"127.0.0.1:{port}".toString()) {
        Ok(stream) => stream
        Error(e) => panic($"no connection: {e}")
    }
    var buffer = byte[65536](0)
    long total = 0
    while true {
        match await stream.readBytesAsync(ref buffer[..], stop) {
            Ok(n) => {
                if n == 0 {
                    break
                }
                // Each byte looked at: the reading is slower than the sending, and the socket
                // always has more.
                for i in 0..n {
                    total += buffer[i]
                }
            }
            Error(_) => break
        }
    }
    return total
}

async Result<void, IoError> main(List<string> args) {
    var port = int.parse(args[0]) ?? panic("not a port")
    var stop = CancellationSource()
    var reading = drink(port, stop.token())
    await Task.delay(200)
    print("the time came while the other task read")
    stop.cancel()
    if await reading == 0 {
        print("nothing was read")
    }
    return Ok()
}
"#;
    let dir = work("a_connection_always_read_holds_up_no_other_task");
    let file = dir.join("drink.sg");
    std::fs::write(&file, PROGRAM).unwrap();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let sender = std::thread::spawn(move || {
        use std::io::Write;
        let (mut stream, _) = listener.accept().unwrap();
        let piece = vec![b'z'; 65536];
        let mut sent = 0u64;
        // Until the program goes; a minute at most.
        let started = std::time::Instant::now();
        while started.elapsed() < std::time::Duration::from_secs(60) && stream.write_all(&piece).is_ok() {
            sent += piece.len() as u64;
        }
        sent
    });
    let started = std::time::Instant::now();
    let out = Command::new(env!("CARGO_BIN_EXE_sg")).arg(&file).arg(port.to_string()).stdin(Stdio::null()).finished();
    let took = started.elapsed();
    let (code, output, error) = ran(&out);
    assert_eq!((code, output.trim_end()), (0, "the time came while the other task read"), "{error}");
    assert!(took < std::time::Duration::from_secs(10), "it took {took:?}: the reading held up the timer");
    let sent = sender.join().unwrap();
    assert!(sent > 0, "nothing was sent");
}

/// In a run that has used a socket, a task that computes without a wait gives the turn away once
/// it has had it for 10 ms, at the round of a loop or at a call, as the threads of compiled code
/// share the processor: the timer of the other task ends on time, and that task stops the one
/// that computes. Before, the timer waited until the computing ended (#480: a session hashing a
/// body held up the others for seconds). Each task computes, one in a loop and one in calls
/// that go deep; neither would stop on its own for 60 s.
#[test]
fn a_task_that_computes_holds_up_no_other_task() {
    const PROGRAM: &str = r#"async long spin(CancellationToken stop) {
    long rounds = 0
    while !stop.isCancelled() {
        rounds += 1
    }
    return rounds
}

int deep(int n) {
    if n == 0 {
        return 0
    }
    return deep(n - 1) + 1
}

async long dive(CancellationToken stop) {
    long rounds = 0
    while !stop.isCancelled() {
        rounds += deep(20)
    }
    return rounds
}

async Result<void, IoError> main(List<string> args) {
    var port = int.parse(args[0]) ?? panic("not a port")
    // The run has used a socket.
    var stream = match await TcpStream.connectAsync($"127.0.0.1:{port}".toString()) {
        Ok(stream) => stream
        Error(e) => panic($"no connection: {e}")
    }
    for round in 0..2 {
        var name = round == 0 ? "loop" : "calls"
        var stop = CancellationSource.after(60000)
        var computing = round == 0 ? spin(stop.token()) : dive(stop.token())
        await Task.delay(200)
        print($"the time came while the other task computed in {name}")
        stop.cancel()
        if await computing == 0 {
            print("nothing was computed")
        }
    }
    _ = stream
    return Ok()
}
"#;
    let dir = work("a_task_that_computes_holds_up_no_other_task");
    let file = dir.join("spin.sg");
    std::fs::write(&file, PROGRAM).unwrap();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let taker = std::thread::spawn(move || listener.accept().map(|(stream, _)| stream));
    let started = std::time::Instant::now();
    let out = Command::new(env!("CARGO_BIN_EXE_sg")).arg(&file).arg(port.to_string()).stdin(Stdio::null()).finished();
    let took = started.elapsed();
    let (code, output, error) = ran(&out);
    assert_eq!(
        (code, output.trim_end()),
        (0, "the time came while the other task computed in loop\nthe time came while the other task computed in calls"),
        "{error}"
    );
    assert!(took < std::time::Duration::from_secs(20), "it took {took:?}: the computing held up the timer");
    drop(taker.join().unwrap());
}

/// Work on a thread that ends before its fiber waits for it is not lost: `main` starts a
/// connection on a thread, and before it waits for it, the tasks of `Task.run` start; one takes
/// connections and waits, the other computes, and past 10 ms gives the turn away and looks at
/// what has ended, the connection among it. Before, nobody waited for that connection yet, the
/// scheduler forgot it had ended, and `main` waited for ever (the trial of the network hung on
/// Windows, under load).
#[test]
fn work_that_ends_before_its_wait_is_not_lost() {
    const PROGRAM: &str = r#"long spin(CancellationToken stop) {
    long rounds = 0
    while !stop.isCancelled() {
        rounds += 1
    }
    return rounds
}

Result<void, IoError> take(TcpListener listener) {
    var conn = try listener.accept()
    _ = conn
    return Ok()
}

Result<void, IoError> main() {
    var first = try TcpListener.bind("127.0.0.1:0")
    var second = try TcpListener.bind("127.0.0.1:0")
    var secondAddress = $"127.0.0.1:{second.port()}".toString()
    var stop = CancellationSource.after(300)
    var taking = Task.run(take, second)
    var computing = Task.run(spin, stop.token())
    var conn = try TcpStream.connect($"127.0.0.1:{first.port()}".toString())
    var last = try TcpStream.connect(secondAddress)
    try taking.wait()
    if computing.wait() == 0 {
        print("nothing was computed")
    }
    _ = conn
    _ = last
    print("connected")
    return Ok()
}
"#;
    let dir = work("work_that_ends_before_its_wait_is_not_lost");
    let file = dir.join("early.sg");
    std::fs::write(&file, PROGRAM).unwrap();
    for _ in 0..3 {
        let out = Command::new(env!("CARGO_BIN_EXE_sg")).arg(&file).stdin(Stdio::null()).finished();
        assert_eq!(ran(&out), (0, "connected\n".to_string(), String::new()));
    }
}

/// The block of the reader of a connection starts at 4 KB and doubles after a receive that filled it, up to 16 KB; past
/// that, and up to the reader's limit, it grows only while nothing of it is given out (choice 4553). The program is the
/// case `ok_net_reader_block`, which told `sizes` works out how large the block must be and holds what each receive
/// brought to it: with `fillAsync`, `readSomeAsync` and the `fill` that blocks, on Linux with the ring and without.
#[test]
fn the_block_of_a_connection_grows_where_much_comes_at_once() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_block_of_a_connection_grows_where_much_comes_at_once");
    write(&dir, "block.sg", include_str!("cases/ok_net_reader_block.sg"));
    assert_eq!(ran(&sg(&dir, &["build", "block.sg", "--release"])), (0, String::new(), String::new()));
    let filled = [
        ("all given out", "4096, 8192, 16384"),
        ("1000 kept", "4096, 8192, 16384"),
        ("all kept until it is too long", "4096, 8192, 16384, 32768, 65536"),
        ("a limit of 4096", "4096"),
        ("a limit of 5000", "4096, 8192"),
        ("some at a time", "4096, 8192, 16384"),
        ("blocking", "4096, 8192, 16384"),
    ];
    let said: String = filled.iter().map(|(how, sizes)| format!("{how}: 4000000 bytes, 0 out of place\n  filled at [{sizes}], over it 0 times\n")).collect();
    for rings in [true, false] {
        let out = Command::new(program(&dir, "block")).arg("sizes").envs((!rings).then_some(("SG_IO_URING", "off"))).finished();
        assert_eq!(ran(&out), (0, said.clone(), String::new()), "with rings: {rings}");
    }
}

/// A connection a listener takes goes to the queue of its thread, where a thread with nothing to
/// do takes it, and the listener takes the next at once, as Go's `go` and the thread pool under
/// Kestrel hand one over (choice 3465): two requests wait in the queue of the listener before the
/// server runs, and the first holds its thread, not waiting, until the second is answered. Were
/// the first served by the listener's task until it waited, the second would wait 10 s behind it,
/// and the first say `late`. Compiled only, as the interpreter runs every task on one thread; the pool has a
/// thread for each core, and every machine that tests has two at least.
#[test]
fn a_connection_taken_goes_to_another_thread() {
    if !has_compiler() {
        return;
    }
    const PROGRAM: &str = r#"struct Gate : IHttpApplication {
    atomic bool open

    public async Result<void, IoError> handleAsync(read this, ref HttpContext ctx) {
        if ctx.request.path() == "/second" {
            this.open.store(true)
            return await ctx.response.respondAsync(200, "text/plain", "second".asBytes())
        }
        // Holds the thread, without a wait, until the second request comes or 10 s go by.
        var since = Instant.now()
        while !this.open.load() && since.elapsed().milliseconds() < 10000 {
        }
        var said = "late"
        if this.open.load() {
            said = "first"
        }
        return await ctx.response.respondAsync(200, "text/plain", said.asBytes())
    }
}

async Result<string, IoError> answer(ref TcpStream conn) {
    var all = List<byte>()
    var buffer = byte[4096](0)
    while true {
        var n = try await conn.readBytesAsync(ref buffer[..])
        if n == 0 {
            break
        }
        all.addAll(buffer[..n])
    }
    var text = string.fromUtf8(all[..]) ?? "?"
    var at = text.lastIndexOf("\r\n\r\n") ?? 0
    return Ok(text[at + 4..].clone())
}

async Result<TcpStream, IoError> send(int port, read string path) {
    var conn = try await TcpStream.connectAsync($"127.0.0.1:{port}".toString())
    try await conn.writeBytesAsync($"GET {path} HTTP/1.1\r\nhost: a\r\nconnection: close\r\n\r\n".toString().asBytes())
    return Ok(conn)
}

async Result<void, IoError> hear(TcpStream first, TcpStream second, CancellationSource stop) {
    print(try await answer(ref second))
    print(try await answer(ref first))
    stop.cancel()
    return Ok()
}

async Result<void, IoError> main() {
    var server = HttpServer(Gate { open = atomic false }, HttpServerOptions { stopOnSignals = false })
    try server.listen("127.0.0.1:0")
    var port = server.ports()[0]
    // Both requests wait in the queue of the listener before the server takes any.
    var first = try await send(port, "/first")
    var second = try await send(port, "/second")
    var stop = CancellationSource()
    var token = stop.token()
    var reading = hear(first, second, stop)
    try await server.runAsync(token)
    return await reading
}
"#;
    let dir = work("a_connection_taken_goes_to_another_thread");
    write(&dir, "hand.sg", PROGRAM);
    let out = program(&dir, "hand").to_string_lossy().into_owned();
    assert_eq!(ran(&sg(&dir, &["build", "hand.sg", "-o", &out])), (0, String::new(), String::new()));
    let run = Command::new(&out).current_dir(&dir).stdin(Stdio::null()).finished();
    assert_eq!(ran(&run), (0, "second\nfirst\n".to_string(), String::new()));
}

/// The servers of the server lane in SG (choices 1701, 1704, 1706), held to what they must answer by
/// the load of `trials/server/load/load.c`, quickly: the store filled and every answer checked byte
/// for byte, with commands in flight, with values of 64 KB and with idle connections open; the HTTP
/// server with connections kept, closed after each request, and at a fixed rate. Nothing is timed.
/// A run whose idle connections alone were reset is made once more (choice 3055). The load waits on
/// epoll or kqueue, so not on Windows.
#[cfg(unix)]
#[test]
fn the_servers_of_the_server_lane() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_servers_of_the_server_lane");
    let server = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("trials").join("server");
    let load = dir.join("load");
    let cc = sg::cc::compiler().unwrap();
    let built = Command::new(&cc)
        .args(["-O2", "-pthread", "-o"])
        .arg(&load)
        .arg(server.join("load").join("load.c"))
        .arg("-lm")
        .finished();
    assert_eq!(ran(&built).0, 0, "the load: {}", ran(&built).2);
    let resp = [
        "--fill --conns 4 --pipeline 16 --keys 2000",
        "--check --keys 2000 --conns 8 --duration 0.5 --warmup 0",
        "--check --keys 2000 --conns 8 --pipeline 16 --duration 0.5 --warmup 0",
        "--fill --conns 4 --pipeline 4 --keys 200 --value 65536",
        "--check --keys 200 --value 65536 --conns 4 --duration 0.5 --warmup 0",
        "--idle 200 --conns 4 --duration 0.5 --warmup 0",
    ];
    let http = [
        "--check --conns 8 --duration 0.5 --warmup 0",
        "--check --close --conns 4 --duration 0.5 --warmup 0",
        "--check --conns 8 --rate 2000 --duration 0.5 --warmup 0",
    ];
    for (name, runs) in [("resp", &resp[..]), ("http", &http[..])] {
        let source = server.join(name).join("sg").join(format!("{name}.sg")).to_string_lossy().into_owned();
        let program = program(&dir, name).to_string_lossy().into_owned();
        assert_eq!(ran(&sg(&dir, &["build", &source, "--release", "-o", &program])), (0, String::new(), String::new()));
        // A port the system has just given and taken back.
        let port = free_port();
        let mut child = Command::new(&program).arg(port.to_string()).stdout(Stdio::null()).stderr(Stdio::piped()).spawn().unwrap();
        let started = std::time::Instant::now();
        while std::net::TcpStream::connect(("127.0.0.1", port)).is_err() {
            if started.elapsed().as_secs() >= 10 {
                child.kill().unwrap();
                child.wait().unwrap();
                panic!("{name} does not listen on {port}");
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        // The server is ended before a run that failed is told, so that it is not left running.
        let failed = runs.iter().find_map(|args| {
            let run = || {
                let out = Command::new(&load)
                    .arg(name)
                    .arg(format!("127.0.0.1:{port}"))
                    .args(args.split(' '))
                    .finished();
                let (code, stdout, stderr) = ran(&out);
                let answered = stdout.contains("\"answers\":") && !stdout.contains("\"answers\":0,");
                (code != 0 || !answered).then(|| (stdout.clone(), format!("{name} {args}: exit {code}\n{stdout}\n{stderr}")))
            };
            let (stdout, failed) = run()?;
            // Beside the other tests macOS keeps at most 128 connections waiting to be taken, and
            // resets those over it: the idle connections are opened again once when only they failed,
            // all 200 of them, before the load, with no answer wrong.
            let reset = |stdout: &str| {
                let ready = stdout.lines().find_map(|line| line.strip_prefix("ready ")?.split_once(" idle connections, ")?.1.strip_suffix(" failed"));
                ready.is_some_and(|n| n != "0") && stdout.contains("\"wrong\":0,")
            };
            if !reset(&stdout) {
                return Some(failed);
            }
            run().map(|(_, again)| format!("{failed}\nand again:\n{again}"))
        });
        let ended = child.try_wait().unwrap();
        let _ = child.kill();
        let out = child.wait_with_output().unwrap();
        if let Some(failed) = failed {
            panic!("{failed}\nthe server {}, and said: {}", ended.map_or("ran still".to_string(), |status| format!("had ended, {status}")), text(&out.stderr));
        }
    }
}

/// A port for a server that listens on every address, of those the system gives to nobody who asks for any. One of its own would
/// do, but that it may be given to another test before the server has it: on macOS both can listen, the other on 127.0.0.1 alone,
/// and that is who is asked.
fn free_port() -> u16 {
    static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    loop {
        let next = std::process::id().wrapping_mul(64) + NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let port = 20_000 + (next % 12_000) as u16;
        if ["127.0.0.1", "0.0.0.0"].iter().all(|on| std::net::TcpListener::bind((*on, port)).is_ok()) {
            return port;
        }
    }
}

/// The server of HTTP/1.1 that `trials/web.py` measures beside Go's and Rust's (choice 4409), built for release, and the load in C
/// that asks it: every path answers byte for byte, bodies of known and of unknown length, forms of both kinds, an order that is none;
/// silent and slow clients are kept, events come each 100 ms, and there is a line of the log for each answer. Asked as it starts, it
/// answers all who are let in. Over HTTP/2 (choice 4500) `curl` asks it, where there is one that can.
/// `trials/web.py --check` holds the five servers to more of the same.
#[test]
fn the_web_server_of_the_server_lane() {
    use std::io::{Read, Write};
    if !has_compiler() || cfg!(windows) {
        return;
    }
    let dir = work("the_web_server_of_the_server_lane");
    let server = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("trials").join("server");
    let asks = dir.join("asks");
    let cc = sg::cc::compiler().unwrap();
    let built = Command::new(&cc).args(["-O2", "-pthread", "-o"]).arg(&asks).arg(server.join("load").join("asks.c")).arg("-lm").finished();
    assert_eq!(ran(&built).0, 0, "the load: {}", ran(&built).2);
    let source = server.join("web").join("sg").to_string_lossy().into_owned();
    let program = program(&dir, "web").to_string_lossy().into_owned();
    assert_eq!(ran(&sg(&dir, &["build", &source, "--release", "-o", &program])), (0, String::new(), String::new()));

    // The word of `--ask`: a file of the request and one of its answer, the status on its first line.
    let ask = |name: &str, line: &str, head: &str, body: &[u8], status: u16, answer: &[u8]| {
        let mut request = format!("{line} HTTP/1.1\r\nHost: localhost\r\n{head}\r\n").into_bytes();
        request.extend_from_slice(body);
        std::fs::write(dir.join(format!("{name}.request")), request).unwrap();
        std::fs::write(dir.join(format!("{name}.answer")), [format!("{status}\n").as_bytes(), answer].concat()).unwrap();
        format!("{0}.request:{0}.answer", dir.join(name).display())
    };
    let pattern = |bytes: usize| (0..bytes).map(|i| 32 + (i % 64) as u8).collect::<Vec<u8>>();
    let sent = |body: &str, kind: &str| format!("Content-Type: {kind}\r\nContent-Length: {}\r\n", body.len());
    let order = r#"{"id":7,"customer":"Zoë","email":"z@example.com","currency":"EUR","paid":true,"lines":[{"sku":"A1","name":"a \"b\"","quantity":2,"cents":150},{"sku":"B2","name":"şemsiye","quantity":1,"cents":99}]}"#;
    let receipt = r#"{"id":7,"customer":"Zoë","currency":"EUR","lines":[{"sku":"A1","name":"a \"b\"","quantity":2,"cents":300},{"sku":"B2","name":"şemsiye","quantity":1,"cents":99}],"total":399}"#;
    let fields = "name=Zo%C3%AB+Wei%C3%9F&city=%C4%B0zmir";
    let parts = "--b\r\nContent-Disposition: form-data; name=\"name\"\r\n\r\nZoë\r\n--b\r\nContent-Disposition: form-data; name=\"f\"; filename=\"a.txt\"\r\n\r\n1234567\r\n--b--\r\n";
    // A million of the letter `a` in chunks, whose SHA-256 is one of those NIST gives.
    let chunks: Vec<u8> = (0..100).flat_map(|_| [b"2710\r\n".as_slice(), &[b'a'; 10_000], b"\r\n"].concat()).chain(*b"0\r\n\r\n").collect();
    let ping = ask("ping", "GET /ping", "User-Agent: \"a\" ü\r\n", b"", 200, b"pong");
    let every = [
        ping.clone(),
        ask("ping-last", "GET /ping", "Connection: close\r\n", b"", 200, b"pong"),
        ask("page", "GET /page", "", b"", 200, &pattern(1024)),
        ask("large", "GET /large", "", b"", 200, &pattern(102_400)),
        ask("last", "GET /last", "", b"", 200, &pattern(102_400)),
        ask("megabyte", "GET /megabyte", "", b"", 200, &pattern(1_048_576)),
        ask("call", "GET /call", "Authorization: Bearer x\r\nX-Request-Id: 7\r\n", b"", 200, b"pong"),
        ask("nobody", "GET /call", "", b"", 401, b"who is it"),
        ask("download", "GET /download", "", b"", 200, &pattern(10_485_760)),
        ask("chunks", "GET /chunks", "", b"", 200, &pattern(1024).repeat(100)),
        ask("none", "GET /none", "", b"", 404, b"not found"),
        ask("order", "POST /json", &sent(order, "application/json"), order.as_bytes(), 200, receipt.as_bytes()),
        ask("no-order", "POST /json", &sent(&order[..60], "application/json"), &order.as_bytes()[..60], 400, b"not an order"),
        ask("upload", "POST /upload", "Transfer-Encoding: chunked\r\n", &chunks, 200, b"cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"),
        ask("fields", "POST /form", &sent(fields, "application/x-www-form-urlencoded"), fields.as_bytes(), 200, b"fields=2 bytes=24 files=0 size=0\n"),
        ask("parts", "POST /form", &sent(parts, "multipart/form-data; boundary=b"), parts.as_bytes(), 200, b"fields=1 bytes=8 files=1 size=7\n"),
    ];
    let each: Vec<&str> = every.iter().flat_map(|word| ["--ask", word]).collect();
    let events = ask("events", "GET /events", "", b"", 200, b"\n\n");
    let log = dir.join("web.log").to_string_lossy().into_owned();
    let start = |with: &[&str]| {
        let port = free_port();
        let mut child = Command::new(&program).arg(port.to_string()).args(with).stdout(Stdio::null()).stderr(Stdio::piped()).spawn().unwrap();
        let started = std::time::Instant::now();
        while std::net::TcpStream::connect(("127.0.0.1", port)).is_err() {
            if started.elapsed().as_secs() >= 10 {
                child.kill().unwrap();
                let told = child.wait_with_output().unwrap();
                panic!("web {with:?} does not listen on {port}: {}", text(&told.stderr));
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        (child, port, started)
    };
    // Asked from its first moment (choice 4594), while the threads of its pool are still being made: whoever is let in is answered, and
    // on that connection, for none asks twice.
    for round in 0..20 {
        let port = free_port();
        let mut child = Command::new(&program).arg(port.to_string()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        let limit = std::time::Instant::now() + std::time::Duration::from_secs(20);
        let asks_early = move || -> Result<(), String> {
            let mut let_in = loop {
                match std::net::TcpStream::connect(("127.0.0.1", port)) {
                    Ok(stream) => break stream,
                    Err(e) if std::time::Instant::now() > limit => return Err(format!("not let in: {e}")),
                    Err(_) => std::thread::sleep(std::time::Duration::from_micros(200)),
                }
            };
            let mut answer = Vec::new();
            let_in.set_read_timeout(Some(std::time::Duration::from_secs(20))).unwrap();
            let_in.write_all(b"GET /page HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n").map_err(|e| format!("asking: {e}"))?;
            let_in.read_to_end(&mut answer).map_err(|e| format!("the answer: {e}"))?;
            (answer.starts_with(b"HTTP/1.1 200 ") && answer.len() > 1024).then_some(()).ok_or_else(|| format!("answered {:?}", text(&answer)))
        };
        let clients: Vec<_> = (0..16).map(|_| std::thread::spawn(asks_early)).collect();
        let answers: Vec<_> = clients.into_iter().map(|client| client.join().unwrap()).collect();
        child.kill().unwrap();
        child.wait().unwrap();
        assert!(answers.iter().all(|answer| answer.is_ok()), "start {round}: {answers:?}");
    }
    // For each server, what it is started with and what it is asked.
    let asked: [(&[&str], Vec<Vec<&str>>); 2] = [
        (&[], vec![
            [&each[..], &["--conns", "13", "--duration", "1", "--warmup", "0"]].concat(),
            vec!["--ask", &events, "--events", "100", "--conns", "8", "--duration", "0.5", "--warmup", "0"],
            vec!["--ask", &every[2], "--silent", "--slow", "5,8", "--conns", "40", "--duration", "0.2", "--warmup", "0"],
        ]),
        (&["--log-file", &log], vec![vec!["--ask", &ping, "--silent", "--conns", "40", "--duration", "0.2", "--warmup", "0"]]),
    ];
    for (with, runs) in asked {
        let (mut child, port, started) = start(with);
        // The server is ended before a run that failed is told, so that it is not left running.
        let failed = runs.iter().find_map(|args| {
            let (code, stdout, stderr) = ran(&Command::new(&asks).arg(format!("127.0.0.1:{port}")).args(args).finished());
            let whole = stdout.starts_with("ready\n") && stdout.contains("\"cut\":0,");
            (code != 0 || !whole).then(|| format!("web {args:?}: exit {code}\n{stdout}\n{stderr}"))
        });
        // The log is written by a task of its own: it is given a while to come.
        let lines = || std::fs::read_to_string(&log).unwrap_or_default();
        while !with.is_empty() && failed.is_none() && lines().lines().count() < 40 && started.elapsed().as_secs() < 20 {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        child.kill().unwrap();
        child.wait().unwrap();
        if let Some(failed) = failed {
            panic!("{failed}");
        }
        if !with.is_empty() {
            let lines = lines();
            assert_eq!(lines.lines().count(), 40, "{lines}");
            let first = lines.lines().next().unwrap();
            assert!(first.ends_with(r#""method":"GET","path":"/ping","status":200,"agent":"\"a\" ü"}}"#), "{first}");
        }
    }

    let able = Command::new("curl").arg("--version").output().is_ok_and(|out| text(&out.stdout).contains("HTTP2"));
    if !able {
        eprintln!("no curl with HTTP/2 found: the server of the web trial is not asked over it");
        return;
    }
    let (mut child, port, _) = start(&["--http2"]);
    let named = ["-H", "authorization: Bearer x", "-H", "x-request-id: 7"];
    let cases: [(&str, &[&str], &str, Vec<u8>); 5] = [
        ("/ping", &[], "2 200 ", b"pong".to_vec()),
        ("/megabyte", &[], "2 200 ", pattern(1_048_576)),
        ("/call", &named, "2 200 7", b"pong".to_vec()),
        ("/call", &[], "2 401 ", b"who is it".to_vec()),
        ("/none", &[], "2 404 ", b"not found".to_vec()),
    ];
    let answers = cases.map(|(path, headers, head, body)| {
        let out = dir.join("over-http2");
        let told = Command::new("curl")
            .args(["-sS", "--http2-prior-knowledge", "--max-time", "20", "-w", "%{http_version} %{http_code} %header{x-request-id}", "-o"])
            .arg(&out)
            .args(headers)
            .arg(format!("http://127.0.0.1:{port}{path}"))
            .finished();
        (path, ran(&told), head, std::fs::read(&out).unwrap_or_default() == body)
    });
    child.kill().unwrap();
    child.wait().unwrap();
    for (path, told, head, same) in answers {
        assert_eq!((told, same), ((0, head.to_string(), String::new()), true), "{path} over HTTP/2");
    }
}

/// The file server of the server lane in SG (choices 1861 to 1871), built for release: the load's own check
/// of every byte of whole files, of ranges at random places, of 304 and of 404, on files written as the load
/// expects them (byte O of file F is (7F + O) mod 251); then requests at the edges, each sent as it is
/// written: a path out of the folder, `/` written `%2F`, a range past the end, a folder without its `/`, a
/// FIFO, which the server must not open. `trials/server/files/check.py` holds the four versions to many more.
#[cfg(unix)]
#[test]
fn the_file_server_of_the_server_lane() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_file_server_of_the_server_lane");
    let server = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("trials").join("server");
    let load = dir.join("load");
    let cc = sg::cc::compiler().unwrap();
    let built = Command::new(&cc).args(["-O2", "-pthread", "-o"]).arg(&load).arg(server.join("load").join("load.c")).arg("-lm").finished();
    assert_eq!(ran(&built).0, 0, "the load: {}", ran(&built).2);
    let source = server.join("files").join("sg").join("files.sg").to_string_lossy().into_owned();
    let program = program(&dir, "files").to_string_lossy().into_owned();
    assert_eq!(ran(&sg(&dir, &["build", &source, "--release", "-o", &program])), (0, String::new(), String::new()));
    let root = dir.join("root");
    std::fs::create_dir_all(root.join("f")).unwrap();
    std::fs::create_dir_all(root.join("sub")).unwrap();
    for k in 0..20usize {
        let size = 200_000usize;
        let bytes: Vec<u8> = (0..size).map(|o| ((7 * k + o) % 251) as u8).collect();
        std::fs::write(root.join("f").join(format!("{k:06}.bin")), bytes).unwrap();
    }
    std::fs::write(root.join("a.txt"), "hello world\n").unwrap();
    std::fs::write(root.join("sub").join("index.html"), "<p>").unwrap();
    assert!(Command::new("mkfifo").arg(root.join("fifo")).status().unwrap().success());
    let port = free_port();
    let mut child = Command::new(&program).arg(port.to_string()).arg(&root).stdout(Stdio::null()).stderr(Stdio::piped()).spawn().unwrap();
    let started = std::time::Instant::now();
    while std::net::TcpStream::connect(("127.0.0.1", port)).is_err() {
        assert!(started.elapsed().as_secs() < 10, "files does not listen on {port}");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    for args in [
        "--check --files 20 --size 200000 --conns 8 --duration 0.5 --warmup 0",
        "--check --files 20 --size 200000 --range 70000 --conns 8 --duration 0.5 --warmup 0",
        "--check --files 20 --size 200000 --since --conns 8 --duration 0.5 --warmup 0",
        "--check --files 20 --size 200000 --missing --conns 8 --duration 0.5 --warmup 0",
        "--check --files 20 --size 200000 --close --conns 4 --duration 0.5 --warmup 0",
    ] {
        let out = Command::new(&load).arg("files").arg(format!("127.0.0.1:{port}")).args(args.split(' ')).finished();
        let (code, stdout, stderr) = ran(&out);
        let answered = stdout.contains("\"answers\":") && !stdout.contains("\"answers\":0,");
        assert!(code == 0 && answered, "files {args}: exit {code}\n{stdout}\n{stderr}");
    }
    let ask = |head: &str| -> String {
        use std::io::{Read, Write};
        let mut conn = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        conn.set_read_timeout(Some(std::time::Duration::from_secs(10))).unwrap();
        conn.write_all(format!("{head}\r\nHost: here\r\nConnection: close\r\n\r\n").as_bytes()).unwrap();
        let mut got = Vec::new();
        conn.read_to_end(&mut got).unwrap();
        String::from_utf8_lossy(&got).lines().filter(|l| !l.starts_with("date:") && !l.starts_with("last-modified:")).collect::<Vec<_>>().join("\n")
    };
    for (head, want) in [
        ("GET /a.txt HTTP/1.1", "HTTP/1.1 200 OK\ncontent-type: text/plain; charset=utf-8\naccept-ranges: bytes\nconnection: close\ncontent-length: 12\n\nhello world"),
        ("GET /../a.txt HTTP/1.1", "HTTP/1.1 400 Bad Request\ncontent-type: text/plain\nconnection: close\ncontent-length: 11\n\nbad request"),
        ("GET /sub%2Findex.html HTTP/1.1", "HTTP/1.1 400 Bad Request\ncontent-type: text/plain\nconnection: close\ncontent-length: 11\n\nbad request"),
        ("GET /sub HTTP/1.1", "HTTP/1.1 301 Moved Permanently\ncontent-type: text/plain\nlocation: /sub/\nconnection: close\ncontent-length: 17\n\nmoved permanently"),
        ("GET /sub/ HTTP/1.1", "HTTP/1.1 200 OK\ncontent-type: text/html; charset=utf-8\naccept-ranges: bytes\nconnection: close\ncontent-length: 3\n\n<p>"),
        ("GET /fifo HTTP/1.1", "HTTP/1.1 404 Not Found\ncontent-type: text/plain\nconnection: close\ncontent-length: 9\n\nnot found"),
        ("GET /a.txt HTTP/1.1\r\nRange: bytes=-3", "HTTP/1.1 206 Partial Content\ncontent-type: text/plain; charset=utf-8\naccept-ranges: bytes\ncontent-range: bytes 9-11/12\nconnection: close\ncontent-length: 3\n\nld"),
        ("GET /a.txt HTTP/1.1\r\nRange: bytes=12-", "HTTP/1.1 416 Range Not Satisfiable\ncontent-type: text/plain\ncontent-range: bytes */12\nconnection: close\ncontent-length: 21\n\nrange not satisfiable"),
    ] {
        assert_eq!(ask(head), want, "{head}");
    }
    assert!(child.try_wait().unwrap().is_none(), "the server ended");
    child.kill().unwrap();
    child.wait().unwrap();
}

/// The servers of the server lane stand what clients do to them (choices 1750 to 1753, 1759, 1761,
/// 1762), as `trials/server/load/stand.c` does it, quickly: resets, halves closed, a byte at a time,
/// clients that do not read, requests that are not the protocol, more clients than descriptors, and
/// SIGTERM; after each round the server answers and holds no more descriptors than before, and clients
/// that do not read make it hold no more than its bound. The rule that its memory does not grow round by
/// round is held at the heavy level, on a quiet machine (1759): beside the other tests the allocator's
/// arenas warm up for ten rounds and more. The release builds, and the builds under the address and
/// undefined-behaviour sanitizers (with the leak check at the end, on Linux) for the requests that
/// are not the protocol, the resets and the stop. On Linux 10,000 connections and the two servers
/// at once; on macOS, which keeps the port of a connection the stand closed 30 s and has 16,384,
/// a tenth of them and one server after the other. The stand waits on epoll or kqueue, so not on Windows.
#[cfg(unix)]
#[test]
fn the_servers_stand() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_servers_stand");
    let server = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("trials").join("server");
    let stand = dir.join("stand");
    let cc = sg::cc::compiler().unwrap();
    let built = Command::new(&cc).args(["-std=c11", "-O2", "-o"]).arg(&stand).arg(server.join("load").join("stand.c")).finished();
    assert_eq!(ran(&built).0, 0, "the stand: {}", ran(&built).2);
    let linux = cfg!(target_os = "linux");
    // macOS keeps the port of a connection the stand closed 30 s and has 16,384: a tenth there.
    let n = |count: u32| if linux { count } else { count / 10 };
    let runs: Vec<(String, &str)> = vec![
        (format!("answers --conns {} --at-once 200 --rounds 2", n(10000)), ""),
        // The server's 256 descriptors are outnumbered on macOS too.
        (format!("fds --conns {} --rounds 2", if linux { 1000 } else { 400 }), ""),
        (format!("reset --conns {} --at-once 500 --rounds 2", n(10000)), ""),
        // Each of them is answered in full, as the client closed its sending half alone (choice 4688).
        (format!("half --whole --conns {} --at-once 500 --rounds 2", n(10000)), ""),
        (format!("split --conns {} --at-once 200 --rounds 2", n(1000)), ""),
        (format!("trickle --conns {} --at-once 500 --rounds 2", n(1000)), ""),
        ("noread --conns 100 --rounds 2".to_string(), ""),
        ("noread --conns 100 --rounds 2 --idle 1000".to_string(), "--idle-limit 1000"),
        (format!("term --conns {} --grace 1000", n(10000)), "--grace 1000"),
        (format!("fuzz --conns {} --at-once 50 --rounds 1", n(10000)), ""),
    ];
    let sanitized: Vec<(String, &str)> = vec![
        (format!("fuzz --conns {} --at-once 50 --rounds 1", n(10000)), ""),
        (format!("reset --conns {} --at-once 200 --rounds 1", n(2000)), ""),
        (format!("term --conns {} --grace 1000 --margin 10000", n(2000)), "--grace 1000"),
    ];
    // The two servers at once, each on its own thread.
    let jobs: Vec<_> = ["resp", "http"]
        .into_iter()
        .map(|name| {
            let (dir, server, stand, cc, runs, sanitized) = (dir.clone(), server.clone(), stand.clone(), cc.clone(), runs.clone(), sanitized.clone());
            let job = move || {
                let source = server.join(name).join("sg").join(format!("{name}.sg")).to_string_lossy().into_owned();
                let release = program(&dir, name).to_string_lossy().into_owned();
                assert_eq!(ran(&sg(&dir, &["build", &source, "--release", "-o", &release])), (0, String::new(), String::new()));
                let c = sg(&dir, &["emit-c", &source, "--release"]);
                assert_eq!(c.status.code(), Some(0), "{name}: {}", text(&c.stderr));
                let c_file = dir.join(format!("{name}-sanitized.c"));
                std::fs::write(&c_file, &c.stdout).unwrap();
                let checked = program(&dir, &format!("{name}-sanitized"));
                let out = Command::new(&cc)
                    .args(["-std=c11", "-O1", "-g", "-fsanitize=address,undefined", "-fno-sanitize-recover=all", "-o"])
                    .arg(&checked)
                    .arg(&c_file)
                    .args(["-lm", "-pthread"])
                    .finished();
                assert_eq!(ran(&out).0, 0, "{name} under the sanitizers: {}", ran(&out).2);
                let checked = checked.to_string_lossy().into_owned();
                // The bound on what clients that do not read make a server hold is kept: two rounds
                // are too few for the rule of rounds.
                let memory = |args: &String| if args.starts_with("noread") { args.clone() } else { format!("{args} --no-memory") };
                let plain = runs.iter().map(|(args, server_args)| (memory(args), *server_args, release.clone(), false));
                let under = sanitized.iter().map(|(args, server_args)| (format!("{args} --no-memory --sanity 5000"), *server_args, checked.clone(), true));
                for (args, server_args, program, is_sanitized) in plain.chain(under) {
                    let out = Command::new(&stand)
                        .arg(name)
                        .args(args.split(' '))
                        .arg("--timeout")
                        .arg("240")
                        .arg("--")
                        .arg(&program)
                        .arg("PORT")
                        .args(server_args.split(' ').filter(|w| !w.is_empty()))
                        .finished();
                    let (code, stdout, stderr) = ran(&out);
                    let under = if is_sanitized { " (under the sanitizers)" } else { "" };
                    assert!(code == 0 && stdout.contains("\"stood\":true"), "{name} {args}{under}: exit {code}\n{stdout}\n{stderr}");
                }
            };
            if linux {
                Some(std::thread::spawn(job))
            } else {
                job();
                None
            }
        })
        .collect();
    for job in jobs.into_iter().flatten() {
        if let Err(cause) = job.join() {
            std::panic::resume_unwind(cause);
        }
    }
}

/// A client on a machine given 100 local ports (the test of `a_client_out_of_local_ports`).
#[cfg(target_os = "linux")]
const PORTS: &str = r#"void letGo(List<TcpStream> conns) {
}

async Result<bool, IoError> late(string address) {
    match await TcpStream.connectAsync(address) {
        Ok(_) => {
            print("async: connected")
            return Ok(true)
        }
        Error(cause) => {
            print($"async: refused: {cause}")
            return Ok(false)
        }
    }
}

Result<void, IoError> main() {
    var listener = try TcpListener.bind("127.0.0.1:0")
    var address = $"127.0.0.1:{listener.port()}".toString()
    var clients = List<TcpStream>()
    var served = List<TcpStream>()
    int refused = 0
    for _ in 0..300 {
        match TcpStream.connect(address) {
            Ok(conn) => {
                clients.add(conn)
                var other = try listener.accept()
                served.add(other)
            }
            Error(cause) => {
                if refused == 0 {
                    print($"refused: {cause}")
                }
                refused += 1
            }
        }
    }
    print($"connected: {clients.length()}, refused: {refused}")
    var task = late(address.clone())
    if try task.wait() {
        _ = try listener.accept()
    }
    letGo(served)
    letGo(clients)
    var again = try TcpStream.connect(address)
    var other = try listener.accept()
    try again.writeBytes("ping".asBytes())
    var buffer = byte[4](0)
    nint got = 0
    while got < 4 {
        var n = try other.readBytes(ref buffer[got..])
        if n == 0 {
            break
        }
        got += n
    }
    var word = string.fromUtf8(buffer[0..got]) ?? "not text"
    print($"connected again: {word}")
    return Ok()
}
"#;

/// A client whose local ports run out (choice 1751 i): past them `connect` and `connectAsync` give
/// `IoError.AddressNotAvailable` (1764) and the program goes on, interpreted and compiled; once its connections are let go,
/// a new one connects. It needs a machine of 100 ports or so, and runs only on one: a step of
/// `.github/workflows/linux.yml` narrows the range with `sysctl` after the other tests and runs this
/// one alone with `SG_PORTS_NARROWED` set, and on our own machine `podman run --sysctl
/// net.ipv4.ip_local_port_range="40000 40099"` does (`benchmarks/robustness.md`). Narrowed beside
/// the other tests, it would starve them.
#[cfg(target_os = "linux")]
#[test]
fn a_client_out_of_local_ports() {
    let range = std::fs::read_to_string("/proc/sys/net/ipv4/ip_local_port_range").unwrap_or_default();
    let ends: Vec<u32> = range.split_whitespace().filter_map(|word| word.parse().ok()).collect();
    if ends.len() != 2 || ends[1] - ends[0] >= 200 {
        // The job that narrows the range says so, and the test is not left out there unseen.
        assert!(std::env::var_os("SG_PORTS_NARROWED").is_none(), "SG_PORTS_NARROWED, but the local ports are {}", range.trim());
        eprintln!("the local ports are not narrowed ({}): a_client_out_of_local_ports not run", range.trim());
        return;
    }
    let dir = work("a_client_out_of_local_ports");
    for (mut way, name) in both_ways(&dir, &[("ports", PORTS)]) {
        let (code, stdout, stderr) = ran(&way.finished());
        let lines: Vec<&str> = stdout.lines().collect();
        let counts = lines.iter().find_map(|line| line.strip_prefix("connected: ")).unwrap_or("");
        let connected: u32 = counts.split(',').next().unwrap_or("").parse().unwrap_or(0);
        let all = format!("{name}: exit {code}\n{stdout}\n{stderr}");
        assert_eq!(code, 0, "{all}");
        assert_eq!(lines.first(), Some(&"refused: address not available"), "{all}");
        assert!(connected > 0 && connected <= ends[1] - ends[0] + 1, "{all}");
        assert!(lines.contains(&"async: refused: address not available"), "{all}");
        assert_eq!(lines.last(), Some(&"connected again: ping"), "{all}");
    }
}

/// What `net address` prints of the addresses of `the_trial_of_net`, as Rust and Zig print it.
const ADDRESSES: &str = "addresses 5\nv6 3\nports 74138\ncharacters 75\nsum 299\ninvalid 3\n";

/// Every file of `std`, at its top and in the modules inside it (choice 2964), is measured against
/// Rust and Zig before it is done (1553, 1636): it has a part of its own (`## json`) in
/// `benchmarks/library.md`, which holds the measurements, or is named in its list of those not
/// measured yet, which the slices empty. A file a tool makes (its first line `// Made by`, the tables
/// of `unicode`) is data, measured with the file that reads it.
#[test]
fn every_module_of_std_is_measured() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let section = std::fs::read_to_string(root.join("..").join("benchmarks").join("library.md")).unwrap();
    let waiting = section
        .lines()
        .find_map(|line| line.strip_prefix("Not measured yet: "))
        .expect("the section names the modules not measured yet");
    let waiting: Vec<&str> = waiting.trim_end_matches('.').split(", ").map(|name| name.trim_matches('`')).collect();
    let std = root.join("src").join("std");
    let mut folders: Vec<PathBuf> = std::fs::read_dir(&std).unwrap().map(|entry| entry.unwrap().path()).filter(|path| path.is_dir()).collect();
    folders.push(std);
    let mut modules: Vec<String> = folders
        .iter()
        .flat_map(|folder| std::fs::read_dir(folder).unwrap())
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "sg"))
        .filter(|path| !std::fs::read_to_string(path).unwrap().starts_with("// Made by "))
        .map(|path| path.file_stem().unwrap().to_string_lossy().into_owned())
        .collect();
    modules.sort();
    for module in &modules {
        // The general category is measured in the part of `unicode`, as it was while its file at the
        // top of `std` had that name (choice 2973).
        let part = if module == "category" { "unicode" } else { module.as_str() };
        let measured = section.contains(&format!("\n## {part}\n"));
        let listed = waiting.contains(&module.as_str());
        assert!(
            measured != listed,
            "{module}.sg: {}",
            if measured { "measured, and still in the list of those not measured yet" } else { "neither measured nor in the list of those not measured yet" }
        );
    }
    for name in &waiting {
        assert!(modules.iter().any(|m| m == name), "`{name}` in the list is not a file of `std` or of a module inside it");
    }
}

const ORDER: &str = r#"extern {
    int puts(read CString text)
}

struct Point : IFormattable {
    int x
    int y

    void format(read this, ref Formatter f) {
        f.write($"({this.x}, {this.y})")
    }
}

Result<void, IoError> main() {
    print("one")
    printError("two")
    var c = CString.from("three") ?? panic("zero byte")
    _ = unsafe puts(c)
    print($"four {4} {-4} {4.5} {true} {'4'} {Point { x = 4, y = 4 }}")
    try Stdout.write("five ")
    try Stdout.writeLine(5)
    try Stderr.writeLine("six")
    print("x".repeat(70000))
    print($"{"seven",6}|{7,-3}|{7:X4}")
    string line = ""
    for i in 0..3 {
        line.write($"{i}:{line.length()};")
    }
    print(line)
    exit(3)
}
"#;

/// What the output and the standard error get, sent into one file, comes in the order the
/// program wrote it (1544-1546): `print` gathers the output in a block of its own, which is
/// given on before `printError`, `Stderr`, a call of C (whose `puts` writes into C's `stdout`)
/// and the end of the program by `exit`. A line far longer than the block, and lines with
/// widths, which `sg_vlines` writes, go into it too. A value written into a text that it reads
/// sees the text as it was before the line.
#[test]
fn the_output_keeps_its_order() {
    let dir = work("the_output_keeps_its_order");
    write(&dir, "order.sg", ORDER);
    let expected = format!(
        "one\ntwo\nthree\nfour 4 -4 4.5 true 4 (4, 4)\nfive 5\nsix\n{}\n seven|7  |0007\n0:0;1:4;2:8;\n",
        "x".repeat(70000)
    );
    let mut ways = vec![(Command::new(env!("CARGO_BIN_EXE_sg")), "interpreted")];
    ways[0].0.arg("order.sg");
    if has_compiler() {
        assert_eq!(ran(&sg(&dir, &["build", "order.sg"])), (0, String::new(), String::new()));
        ways.push((Command::new(program(&dir, "order")), "compiled"));
    }
    for (mut command, way) in ways {
        let file = std::fs::File::create(dir.join("both.txt")).unwrap();
        let status = command.current_dir(&dir).stdin(Stdio::null()).stdout(file.try_clone().unwrap()).stderr(file).status().unwrap();
        assert_eq!(status.code(), Some(3), "{way}");
        let both = std::fs::read_to_string(dir.join("both.txt")).unwrap();
        assert!(both == expected, "{way}: {}", both.replace(&"x".repeat(70000), "x * 70000"));
    }
}

/// A program whose `sg.project` takes packages from folders (choices 1552, 1555): compiled, it
/// prints what the interpreter prints (`tests/packages/shop/main.out`).
#[test]
fn builds_a_program_with_packages() {
    if !has_compiler() {
        return;
    }
    let dir = work("builds_a_program_with_packages");
    let shop = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/packages/shop");
    let out = dir.join("shop");
    assert_eq!(ran(&sg(&dir, &["build", &shop.to_string_lossy(), "-o", &out.to_string_lossy()])), (0, String::new(), String::new()));
    let expected = std::fs::read_to_string(shop.join("main.out")).unwrap().replace("\r\n", "\n");
    assert_eq!(ran(&Command::new(program(&dir, "shop")).output().unwrap()), (0, expected, String::new()));
}

/// An `sg.project` that cannot be followed stops the command before anything is read, with 2,
/// as a program that cannot be read does; the message names the line.
#[test]
fn refuses_a_project_that_cannot_be_followed() {
    let dir = work("refuses_a_project_that_cannot_be_followed");
    let lib = dir.join("lib");
    for (name, address, requires) in [("utf", "example.com/bob/utf", ""), ("xml", "example.com/ada/xml", "require text example.com/bob/utf 1.0.0\n")] {
        std::fs::create_dir_all(lib.join(name)).unwrap();
        write(&lib.join(name), "sg.project", &format!("package {address}\n{requires}"));
        write(&lib.join(name), &format!("{name}.sg"), "public int one() {\n    return 1\n}\n");
    }
    std::fs::create_dir_all(lib.join("bare")).unwrap();
    write(&lib.join("bare"), "bare.sg", "public int one() {\n    return 1\n}\n");
    let cases: &[(&str, &str)] = &[
        ("requires xml example.com/ada/xml 1.4.0\n", "sg.project:1: `requires` is not a line of `sg.project`"),
        ("require xml example.com/ada/xml 1.4.0\n", "sg.lock has no example.com/ada/xml 1.4.0: `sg lock` writes it again"),
        ("require xml example.com/ada/xml 1.4.0\nlocal xml lib/nothing\n", "sg.project:2: there is no folder"),
        ("require bare example.com/ada/bare 1.0.0\nlocal bare lib/bare\n", "has no `sg.project`, which every package has"),
        ("require xml example.com/ada/other 1.4.0\nlocal xml lib/xml\n", "sg.project:2: the package in"),
        ("require xml example.com/ada/xml 1.4.0\nlocal xml lib/xml\n", "sg.lock does not have: `sg lock` writes it again"),
        ("require lib example.com/ada/xml 1.4.0\nlocal lib lib/xml\n", "sg.project:1: the folder `lib` beside the program has the name of the package `lib`"),
    ];
    write(&dir, "main.sg", "void main() {\n    print(1)\n}\n");
    std::fs::create_dir_all(dir.join("lib/sub")).unwrap();
    write(&dir.join("lib/sub"), "sub.sg", "public int two() {\n    return 2\n}\n");
    for (project, said) in cases {
        write(&dir, "sg.project", project);
        let (code, out, err) = ran(&sg(&dir, &["main.sg"]));
        assert_eq!((code, out.as_str()), (2, ""), "{project}: {err}");
        assert!(err.starts_with("error: ") && err.contains(said), "{project}: {err}");
    }
    // Given there with a `local` line, the package the other one uses is found, by its own name.
    write(&dir, "sg.project", "require xml example.com/ada/xml 1.4.0\nrequire letters example.com/bob/utf 1.2.0\nlocal xml lib/xml\nlocal letters lib/utf\n");
    write(&dir, "main.sg", "use xml\nuse letters\n\nvoid main() {\n    print(xml.one() + letters.one())\n}\n");
    std::fs::remove_dir_all(dir.join("lib/sub")).unwrap();
    assert_eq!(ran(&sg(&dir, &["main.sg"])), (0, "2\n".into(), String::new()));
}

/// A package kept inside the program's folder is read as a package and not as a module of the
/// program, as a folder with a `go.mod` is in Go: its tests are not the program's.
#[test]
fn a_package_inside_the_program_is_not_its_module() {
    let dir = work("a_package_inside_the_program_is_not_its_module");
    let xml = dir.join("vendor").join("xml");
    std::fs::create_dir_all(&xml).unwrap();
    write(&xml, "sg.project", "package example.com/ada/xml\n");
    write(&xml, "xml.sg", "public int one() {\n    return 1\n}\n\ntest \"the package's own\" {\n    assert(false)\n}\n");
    write(&dir, "sg.project", "require xml example.com/ada/xml 1.0.0\nlocal xml vendor/xml\n");
    write(&dir, "main.sg", "use xml\n\nvoid main() {\n    print(one())\n}\n\ntest \"the program's own\" {\n    assert(one() == 1)\n}\n");
    assert_eq!(ran(&sg(&dir, &["main.sg"])), (0, "1\n".into(), String::new()));
    let (code, out, _) = ran(&sg(&dir, &["test", "."]));
    assert_eq!((code, out.as_str()), (0, "ok    the program's own\n1 test(s) passed\n"));
    write(&dir, "main.sg", "use vendor.xml\n\nvoid main() {\n    print(one())\n}\n");
    let (code, _, err) = ran(&sg(&dir, &["main.sg"]));
    assert_eq!(code, 1);
    assert!(err.starts_with("error: there is no module named `vendor.xml`"), "{err}");
}

/// `git` for the repositories of the tests, without the settings of the user or of the system.
fn git(dir: &Path, words: &[&str], index: Option<&Path>, input: &[u8]) -> String {
    use std::io::Write;
    let empty = dir.parent().unwrap().join("empty-gitconfig");
    if !empty.exists() {
        std::fs::write(&empty, "").unwrap();
    }
    let mut command = Command::new("git");
    // Git for Windows keeps names such as `con.sg` out of its index; the tests make them on purpose.
    command.arg("-C").arg(dir).args(["-c", "user.name=SG", "-c", "user.email=sg@example.com", "-c", "commit.gpgsign=false", "-c", "core.protectNTFS=false"]).args(words);
    command.env("GIT_CONFIG_NOSYSTEM", "1").env("GIT_CONFIG_GLOBAL", &empty).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    if let Some(index) = index {
        command.env("GIT_INDEX_FILE", index);
    }
    let mut child = command.spawn().expect("git is installed where the tests run");
    child.stdin.take().unwrap().write_all(input).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "git {words:?}: {}", text(&out.stderr));
    text(&out.stdout).trim().to_string()
}

/// A version of a package in the mirror (choice 1582): a bare repository at `mirror/<address>`
/// whose tag `v<version>` is a commit of these files, each with the mode git writes. The files
/// are put in by git's plumbing, with no folder of files, so a tree no system could check out
/// can be made too; a tag given again is moved.
fn publish(mirror: &Path, address: &str, version: &str, files: &[(&str, &str, &[u8])]) {
    let repository = mirror.join(address);
    if !repository.exists() {
        std::fs::create_dir_all(&repository).unwrap();
        git(&repository, &["init", "-q", "--bare"], None, b"");
    }
    let index = mirror.join("index");
    let _ = std::fs::remove_file(&index);
    for (mode, path, bytes) in files {
        let object = git(&repository, &["hash-object", "-w", "--stdin", "--no-filters"], None, bytes);
        git(&repository, &["update-index", "--add", "--cacheinfo", &format!("{mode},{object},{path}")], Some(&index), b"");
    }
    let tree = git(&repository, &["write-tree"], Some(&index), b"");
    let commit = git(&repository, &["commit-tree", &tree, "-m", version], None, b"");
    git(&repository, &["update-ref", &format!("refs/tags/v{version}"), &commit], None, b"");
}

/// A package of one file of SG beside its `sg.project`.
fn publish_sg(mirror: &Path, address: &str, version: &str, requires: &str, name: &str, code: &str) {
    let project = format!("package {address}\n{requires}");
    publish(mirror, address, version, &[("100644", "sg.project", project.as_bytes()), ("100644", &format!("{name}.sg"), code.as_bytes())]);
}

/// `sg` in `dir`, taking packages from `mirror` into `cache`.
fn sg_with(dir: &Path, mirror: &Path, cache: &Path, words: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_sg")).args(words).current_dir(dir).env("SG_MIRROR", mirror).env("SG_CACHE", cache).stdin(Stdio::null()).finished()
}

/// The folders of packages in the cache, `<address>@<version>/sha256-<hex>` (choice 1591), and
/// anything else left in it but the folders above them and what builds keep there (choice 4561).
fn cached(cache: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut folders = vec![cache.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).map(|read| read.flatten().collect::<Vec<_>>()).unwrap_or_default() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            match entry.file_type().unwrap().is_dir() && !name.starts_with("sha256-") {
                true if folder == cache && ["units", "built", "front"].contains(&&*name) => {}
                true => folders.push(path),
                false => found.push(path),
            }
        }
    }
    found.sort();
    found
}

/// A program that names one package, which uses another the program does not name (choice
/// 1576), fetched from a mirror (1582) at the versions `sg add` and `sg update` choose (1577),
/// kept in the cache (1579) and pinned by the lock (1571); fetched again when the cache has it
/// not, refused when its tag was moved (1558), and taken away by `sg remove`.
#[test]
fn fetches_packages_from_a_mirror() {
    let dir = work("fetches_packages_from_a_mirror");
    let (mirror, cache, program_dir) = (dir.join("mirror"), dir.join("cache"), dir.join("shop"));
    std::fs::create_dir_all(&program_dir).unwrap();
    let utf = |said: &str| format!("public string name() {{\n    return \"{said}\"\n}}\n");
    publish_sg(&mirror, "example.com/bob/utf", "1.0.0", "", "utf", &utf("utf 1.0"));
    publish_sg(&mirror, "example.com/bob/utf", "1.1.0", "", "utf", &utf("utf 1.1"));
    let xml = |said: &str| format!("use text\n\npublic string describe() {{\n    return $\"{said} on {{text.name()}}\".toString()\n}}\n");
    let xml_files = |requires: &str, code: &str| -> Vec<(String, String)> {
        vec![
            ("sg.project".into(), format!("package example.com/ada/xml\nrequire text example.com/bob/utf {requires}\n")),
            ("xml.sg".into(), code.to_string()),
            ("README.md".into(), "# xml\n".into()),
            // Another package kept in the repository is not this one's (choice 1581).
            ("examples/demo/sg.project".into(), "package example.com/ada/demo\n".into()),
            ("examples/demo/demo.sg".into(), "void main() {\n}\n".into()),
        ]
    };
    let put = |version: &str, files: Vec<(String, String)>| {
        let files: Vec<(&str, &str, &[u8])> = files.iter().map(|(path, code)| ("100644", path.as_str(), code.as_bytes())).collect();
        publish(&mirror, "example.com/ada/xml", version, &files);
    };
    put("1.4.0", xml_files("1.0.0", &xml("xml 1.4")));
    put("1.5.0", xml_files("1.1.0", &xml("xml 1.5")));
    write(&program_dir, "main.sg", "use xml\n\nvoid main() {\n    print(xml.describe())\n}\n");
    let run = |words: &[&str]| ran(&sg_with(&program_dir, &mirror, &cache, words));

    let (code, out, err) = run(&["add", "example.com/ada/xml@1.4"]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(out, "example.com/ada/xml 1.4.0 (added)\nexample.com/bob/utf 1.0.0 (added)\n");
    assert_eq!(std::fs::read_to_string(program_dir.join("sg.project")).unwrap(), "require xml example.com/ada/xml 1.4.0\n");
    let lock = std::fs::read_to_string(program_dir.join("sg.lock")).unwrap();
    let lines: Vec<&str> = lock.lines().collect();
    assert!(lines.len() == 3 && lines[0].starts_with("//") && lines[1].starts_with("example.com/ada/xml 1.4.0 sha256-") && lines[2].starts_with("example.com/bob/utf 1.0.0 sha256-"), "{lock}");
    assert_eq!(run(&["main.sg"]), (0, "xml 1.4 on utf 1.0\n".into(), String::new()));
    if has_compiler() {
        let out = dir.join("shop-built");
        assert_eq!(run(&["build", "main.sg", "-o", &out.to_string_lossy()]), (0, String::new(), String::new()));
        assert_eq!(ran(&Command::new(program(&dir, "shop-built")).output().unwrap()), (0, "xml 1.4 on utf 1.0\n".into(), String::new()));
    }

    // The files of the tag, read only, in a folder named by their SHA-256; the other package
    // kept in the repository is left out.
    let folders = cached(&cache);
    let xml_folder = folders.iter().find(|folder| folder.join("xml.sg").exists()).expect("xml is in the cache");
    assert!(lines[1].ends_with(&*xml_folder.file_name().unwrap().to_string_lossy()));
    assert!(xml_folder.join("README.md").exists() && !xml_folder.join("examples").exists());
    assert!(std::fs::metadata(xml_folder.join("xml.sg")).unwrap().permissions().readonly());
    #[cfg(unix)]
    assert!(std::fs::metadata(xml_folder).unwrap().permissions().readonly(), "the folder is read only too");
    assert!(xml_folder.parent().unwrap().ends_with("example.com/ada/xml@1.4.0"), "{xml_folder:?}");
    assert_eq!(folders.len(), 2, "{folders:?}");

    // The package the program does not name cannot be reached from it, by any name.
    write(&program_dir, "other.sg", "use utf_1\n\nvoid main() {\n    print(utf_1.name())\n}\n");
    assert_eq!(run(&["other.sg"]).0, 1);
    std::fs::remove_file(program_dir.join("other.sg")).unwrap();

    // Without the cache, what the lock holds is fetched again.
    removed(&cache);
    assert_eq!(run(&["main.sg"]), (0, "xml 1.4 on utf 1.0\n".into(), String::new()));

    // What `sg update` tells into an output no one reads ends it by `SIGPIPE` once the lock is
    // saved (1399): `println!` ended it with 101, a Rust panic, before anything was written. The
    // files are put back for the run that reads what it tells.
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        let kept: Vec<(&str, String)> = ["sg.project", "sg.lock"].into_iter().map(|name| (name, std::fs::read_to_string(program_dir.join(name)).unwrap())).collect();
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        let out = Command::new(env!("CARGO_BIN_EXE_sg")).args(["update", "xml"]).current_dir(&program_dir).env("SG_MIRROR", &mirror).env("SG_CACHE", &cache).stdin(Stdio::null()).stdout(writer).stderr(Stdio::piped()).output().unwrap();
        assert_eq!((text(&out.stderr), out.status.code(), out.status.signal()), (String::new(), None, Some(13)));
        assert_eq!(std::fs::read_to_string(program_dir.join("sg.project")).unwrap(), "require xml example.com/ada/xml 1.5.0\n");
        assert!(std::fs::read_to_string(program_dir.join("sg.lock")).unwrap().contains("1.5.0"));
        for (name, before) in kept {
            std::fs::write(program_dir.join(name), before).unwrap();
        }
    }
    let (code, out, err) = run(&["update", "xml"]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(out, "example.com/ada/xml 1.5.0 (1.4.0 before)\nexample.com/bob/utf 1.1.0 (1.0.0 before)\n");
    assert_eq!(std::fs::read_to_string(program_dir.join("sg.project")).unwrap(), "require xml example.com/ada/xml 1.5.0\n");
    assert_eq!(run(&["main.sg"]), (0, "xml 1.5 on utf 1.1\n".into(), String::new()));
    assert_eq!(run(&["update"]), (0, "every package is at its newest version\n".into(), String::new()));

    // A tag moved to other files no longer has the SHA-256 the lock holds.
    put("1.5.0", xml_files("1.1.0", &xml("xml 1.5, moved")));
    removed(&cache);
    let (code, _, err) = run(&["main.sg"]);
    assert_eq!(code, 2);
    assert!(err.contains("the tag v1.5.0 of example.com/ada/xml has other files than sg.lock holds") && err.contains("the tag was moved"), "{err}");

    let (code, out, err) = run(&["remove", "xml"]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(out, "example.com/ada/xml 1.5.0 (taken away)\nexample.com/bob/utf 1.1.0 (taken away)\n");
    assert_eq!(std::fs::read_to_string(program_dir.join("sg.project")).unwrap(), "");
    assert!(!program_dir.join("sg.lock").exists());
}

/// The lock is only read when a program runs, and one that does not fit `sg.project` stops it
/// with 2 and the line; `sg lock` makes it fit without raising a version (choice 1580).
#[test]
fn the_lock_fits_the_project() {
    let dir = work("the_lock_fits_the_project");
    let (mirror, cache, program_dir) = (dir.join("mirror"), dir.join("cache"), dir.join("program"));
    std::fs::create_dir_all(&program_dir).unwrap();
    for version in ["1.0.0", "1.1.0"] {
        publish_sg(&mirror, "example.com/bob/utf", version, "", "utf", &format!("public string name() {{\n    return \"utf {version}\"\n}}\n"));
    }
    write(&program_dir, "main.sg", "use utf\n\nvoid main() {\n    print(utf.name())\n}\n");
    let run = |words: &[&str]| ran(&sg_with(&program_dir, &mirror, &cache, words));
    let stops = |said: &str| {
        let (code, out, err) = run(&["main.sg"]);
        assert!(code == 2 && out.is_empty() && err.contains(said) && err.contains("`sg lock` writes it again from `sg.project`"), "{said}: {err}");
    };
    write(&program_dir, "sg.project", "require utf example.com/bob/utf 1.0.0\n");
    stops("sg.lock has no example.com/bob/utf 1.0.0");
    assert_eq!(run(&["lock"]), (0, "example.com/bob/utf 1.0.0 (added)\n".into(), String::new()));
    assert_eq!(run(&["main.sg"]), (0, "utf 1.0.0\n".into(), String::new()));
    write(&program_dir, "sg.project", "require utf example.com/bob/utf 1.1.0\n");
    stops("sg.lock has example.com/bob/utf 1.0.0, older than the 1.1.0 the line asks for");
    assert_eq!(run(&["lock"]), (0, "example.com/bob/utf 1.1.0 (1.0.0 before)\n".into(), String::new()));
    assert_eq!(run(&["main.sg"]), (0, "utf 1.1.0\n".into(), String::new()));
    write(&program_dir, "sg.project", "// nothing\n");
    write(&program_dir, "main.sg", "void main() {\n    print(1)\n}\n");
    stops("example.com/bob/utf 1.1.0 is used by nothing");
    write(&program_dir, "sg.lock", "example.com/bob/utf 1.1.0 sha256-12\n");
    stops("sg.lock:1: `sha256-12` is not a SHA-256");
    // The commands that are not usages, and a version no tag has.
    assert_eq!(run(&["lock", "x"]).0, 2);
    assert_eq!(run(&["add"]).0, 2);
    let (code, _, err) = run(&["add", "example.com/bob/utf@2"]);
    assert!(code == 1 && err.contains("example.com/bob/utf has no version that fits `example.com/bob/utf@2`: its versions are 1.0.0, 1.1.0"), "{err}");
    let (code, _, err) = run(&["add", "example.com/bob/nothing"]);
    assert!(code == 1 && err.contains("example.com/bob/nothing is not in the mirror SG_MIRROR names"), "{err}");
    // What was an official package (choice 2266) comes with the language (choice 2964): `sg add`
    // of its address, a `require` line that still takes it and `sg lock` are told so, and nothing
    // is fetched (choice 2967).
    let (code, _, err) = run(&["add", "sg-lang.org/json"]);
    assert!(code == 1 && err.contains("`json` comes with the language and is no package: there is nothing to add; `Json`, `JsonValue` and its other types are seen from every module"), "{err}");
    write(&program_dir, "sg.project", "require json sg-lang.org/json 0.1.0\n");
    std::fs::remove_file(program_dir.join("sg.lock")).unwrap();
    for words in [&["main.sg"][..], &["lock"]] {
        let (code, out, err) = run(words);
        assert!(code != 0 && out.is_empty() && err.contains("sg.project:1: `json` comes with the language and is no package: take the line away, and its `local` line and the `use json` lines of the files"), "{words:?}: {err}");
    }
}

/// What git lists is checked before a file is written (choices 1573, 1574): a link, a
/// submodule, two names that differ only in case, a name Windows keeps and a file too large are
/// refused, and nothing is written.
#[test]
fn refuses_a_package_not_every_system_can_hold() {
    let dir = work("refuses_a_package_not_every_system_can_hold");
    let (mirror, cache, program_dir) = (dir.join("mirror"), dir.join("cache"), dir.join("program"));
    std::fs::create_dir_all(&program_dir).unwrap();
    let project = b"package example.com/eve/bad\n".as_slice();
    let code = b"public int one() {\n    return 1\n}\n".as_slice();
    let large = vec![b'x'; (16 << 20) + 1];
    // The version, its files (mode, path, bytes) and what the message says.
    type Case<'a> = (&'a str, Vec<(&'a str, &'a str, &'a [u8])>, &'a str);
    let cases: &[Case] = &[
        ("1.0.0", vec![("120000", "bad.sg", b"/etc/passwd".as_slice())], "bad.sg is a link, and a package has none"),
        ("1.1.0", vec![("160000", "inner", b"".as_slice())], "inner is a submodule, and a package has none"),
        ("1.2.0", vec![("100644", "Bad.sg", code), ("100644", "bad.sg", code)], "Bad.sg and bad.sg differ only in case"),
        ("1.3.0", vec![("100644", "lib/con.sg", code)], "has a name Windows keeps for a device"),
        ("1.4.0", vec![("100644", "data.bin", large.as_slice())], "data.bin has 16777217 bytes, more than the 16 MB a file of a package may have"),
    ];
    for (version, files, said) in cases {
        let mut files = files.clone();
        files.push(("100644", "sg.project", project));
        // A submodule's line names a commit, which need not be in the repository.
        let files: Vec<(&str, &str, Vec<u8>)> =
            files.iter().map(|(mode, path, bytes)| (*mode, *path, if *mode == "160000" { Vec::new() } else { bytes.to_vec() })).collect();
        let repository = mirror.join("example.com/eve/bad");
        if !repository.exists() {
            std::fs::create_dir_all(&repository).unwrap();
            git(&repository, &["init", "-q", "--bare"], None, b"");
        }
        let index = mirror.join("index");
        let _ = std::fs::remove_file(&index);
        for (mode, path, bytes) in &files {
            let object = match *mode {
                "160000" => "1111111111111111111111111111111111111111".to_string(),
                _ => git(&repository, &["hash-object", "-w", "--stdin", "--no-filters"], None, bytes),
            };
            git(&repository, &["update-index", "--add", "--cacheinfo", &format!("{mode},{object},{path}")], Some(&index), b"");
        }
        let tree = git(&repository, &["write-tree"], Some(&index), b"");
        let commit = git(&repository, &["commit-tree", &tree, "-m", version], None, b"");
        git(&repository, &["update-ref", &format!("refs/tags/v{version}"), &commit], None, b"");
        let (code, out, err) = ran(&sg_with(&program_dir, &mirror, &cache, &["add", &format!("example.com/eve/bad@{version}")]));
        assert!(code == 1 && out.is_empty() && err.contains(&format!("example.com/eve/bad {version} is refused: ")) && err.contains(said), "{version}: {err}");
        assert!(!program_dir.join("sg.project").exists() && !program_dir.join("sg.lock").exists());
        assert_eq!(cached(&cache), Vec::<PathBuf>::new(), "{version}");
    }
}

/// A tag whose folders have nothing in them is stopped as one of too many files is (choice
/// 2648): git lists the folders it walks, so a tree of a thousand folders in each of a
/// thousand, five deep, which names no file, is refused at once, by `sg add` and by a program
/// whose lock names it, and nothing is left in the cache. A few such folders are no harm, and
/// are not of the package.
#[test]
fn folders_with_nothing_in_them_are_counted() {
    let dir = work("folders_with_nothing_in_them_are_counted");
    let (mirror, cache, program_dir) = (dir.join("mirror"), dir.join("cache"), dir.join("program"));
    std::fs::create_dir_all(&program_dir).unwrap();
    let tagged = |address: &str, folders: &str| {
        let repository = mirror.join(address);
        std::fs::create_dir_all(&repository).unwrap();
        git(&repository, &["init", "-q", "--bare"], None, b"");
        let project = git(&repository, &["hash-object", "-w", "--stdin", "--no-filters"], None, format!("package {address}\n").as_bytes());
        let code = git(&repository, &["hash-object", "-w", "--stdin", "--no-filters"], None, b"public int one() {\n    return 1\n}\n");
        let top = git(&repository, &["mktree"], None, format!("100644 blob {project}\tsg.project\n100644 blob {code}\thollow.sg\n{folders}").as_bytes());
        let commit = git(&repository, &["commit-tree", &top, "-m", "1.0.0"], None, b"");
        git(&repository, &["update-ref", "refs/tags/v1.0.0", &commit], None, b"");
    };
    let seed = mirror.join("seed");
    std::fs::create_dir_all(&seed).unwrap();
    git(&seed, &["init", "-q", "--bare"], None, b"");
    let empty = git(&seed, &["mktree"], None, b"");
    tagged("example.com/eve/few", &format!("040000 tree {empty}\tnone\n040000 tree {empty}\tnothing\n"));
    let (code, out, err) = ran(&sg_with(&program_dir, &mirror, &cache, &["add", "example.com/eve/few"]));
    assert_eq!((code, out.as_str(), err.as_str()), (0, "example.com/eve/few 1.0.0 (added)\n", ""));
    let kept = cached(&cache);
    assert_eq!(kept.len(), 1, "{kept:?}");
    let mut names: Vec<String> = std::fs::read_dir(&kept[0]).unwrap().map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    assert_eq!(names, ["hollow.sg", "sg.project"]);

    // A thousand folders in each of a thousand, five deep: a few kilobytes of trees.
    let hollow = mirror.join("example.com/eve/hollow");
    std::fs::create_dir_all(&hollow).unwrap();
    git(&hollow, &["init", "-q", "--bare"], None, b"");
    let mut tree = git(&hollow, &["mktree"], None, b"");
    for _ in 0..5 {
        let lines: String = (0..1000).map(|at| format!("040000 tree {tree}\td{at:04}\n")).collect();
        tree = git(&hollow, &["mktree"], None, lines.as_bytes());
    }
    let project = git(&hollow, &["hash-object", "-w", "--stdin", "--no-filters"], None, b"package example.com/eve/hollow\n");
    let top = git(&hollow, &["mktree"], None, format!("100644 blob {project}\tsg.project\n040000 tree {tree}\thollow\n").as_bytes());
    let commit = git(&hollow, &["commit-tree", &top, "-m", "1.0.0"], None, b"");
    git(&hollow, &["update-ref", "refs/tags/v1.0.0", &commit], None, b"");
    let start = std::time::Instant::now();
    let said = "cannot list the files of example.com/eve/hollow 1.0.0: git lists more than the 20,000 files and folders `sg` reads of a tag, the packages kept in its folders too";
    let (code, out, err) = ran(&sg_with(&program_dir, &mirror, &cache, &["add", "example.com/eve/hollow"]));
    assert!(code == 1 && out.is_empty() && err.contains(said), "{err}");
    // A program whose lock names it fetches it before it can compare what came.
    let victim = dir.join("victim");
    std::fs::create_dir_all(&victim).unwrap();
    write(&victim, "sg.project", "require hollow example.com/eve/hollow 1.0.0\n");
    write(&victim, "sg.lock", &format!("example.com/eve/hollow 1.0.0 sha256-{}\n", "0".repeat(64)));
    write(&victim, "main.sg", "void main() {\n    print(1)\n}\n");
    let (code, out, err) = ran(&sg_with(&victim, &mirror, &cache, &["main.sg"]));
    assert!(code == 2 && out.is_empty() && err.contains(said), "{err}");
    assert!(start.elapsed() < std::time::Duration::from_secs(30), "{:?}", start.elapsed());
    assert_eq!(cached(&cache), kept);
}

/// The cache is the user's alone to write (choice 2648): packages are read from it as they
/// are, so one that others can write in is not read, whatever is in it; and what `sg fmt`
/// marks there is a file made new, never one written through a link.
#[cfg(unix)]
#[test]
fn a_cache_others_can_write_is_not_read() {
    use std::os::unix::fs::PermissionsExt;
    let dir = work("a_cache_others_can_write_is_not_read");
    let (mirror, cache, program_dir) = (dir.join("mirror"), dir.join("cache"), dir.join("program"));
    std::fs::create_dir_all(&program_dir).unwrap();
    publish_sg(&mirror, "example.com/ada/xml", "1.0.0", "", "xml", "public string name() {\n    return \"xml\"\n}\n");
    assert_eq!(ran(&sg_with(&program_dir, &mirror, &cache, &["add", "example.com/ada/xml"])).0, 0);
    write(&program_dir, "main.sg", "use xml\n\nvoid main() {\n    print(xml.name())\n}\n");
    assert_eq!(ran(&sg_with(&program_dir, &mirror, &cache, &["main.sg"])), (0, "xml\n".to_string(), String::new()));
    // `sg` made the cache for the user alone.
    assert_eq!(std::fs::metadata(&cache).unwrap().permissions().mode() & 0o777, 0o700);
    for mode in [0o777, 0o1777, 0o770] {
        std::fs::set_permissions(&cache, std::fs::Permissions::from_mode(mode)).unwrap();
        for words in [&["main.sg"][..], &["add", "example.com/ada/xml"], &["lock"]] {
            let (code, out, err) = ran(&sg_with(&program_dir, &mirror, &cache, words));
            // A program that cannot be read ends with 2, a command of packages with 1.
            assert!(code == if words.len() == 1 && words[0] == "main.sg" { 2 } else { 1 }, "{mode:o} {words:?}: {code}");
            assert!(out.is_empty() && err.contains("can be written by other users") && err.contains("SG_CACHE names another folder"), "{mode:o} {words:?}: {out}{err}");
        }
    }
    // Another folder is taken, and this one again once it is the user's alone.
    assert_eq!(ran(&sg_with(&program_dir, &mirror, &dir.join("other"), &["main.sg"])), (0, "xml\n".to_string(), String::new()));
    std::fs::set_permissions(&cache, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(ran(&sg_with(&program_dir, &mirror, &cache, &["main.sg"])), (0, "xml\n".to_string(), String::new()));

    // The mark of `sg fmt`: a link with its name is not written through, and the note is
    // given again.
    let (told, precious) = (dir.join("told"), dir.join("precious"));
    std::fs::create_dir_all(&told).unwrap();
    std::os::unix::fs::symlink(&precious, told.join("fmt-told-unused-uses")).unwrap();
    let laid = dir.join("laid");
    std::fs::create_dir_all(&laid).unwrap();
    write(&laid, "sg.format", "removeUnusedUses yes\n");
    write(&laid, "main.sg", "void main() {\n    print(1)\n}\n");
    for _ in 0..2 {
        let (code, _, err) = ran(&sg_cached(&laid, &told, &["fmt"]));
        assert!(code == 0 && err.starts_with("note: removeUnusedUses checks the program"), "{err}");
        assert!(!precious.exists());
    }
}

/// A git that `sg` waits for does not go on when `sg` is ended (choice 2648): the signal that
/// ends `sg` ends it first, and `sg` then ends by that signal, as it does with no git.
#[cfg(unix)]
#[test]
fn git_ends_with_the_sg_that_started_it() {
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::process::ExitStatusExt;
    let dir = work("git_ends_with_the_sg_that_started_it");
    let (mirror, cache, fake) = (dir.join("mirror"), dir.join("cache"), dir.join("fake"));
    std::fs::create_dir_all(mirror.join("example.com/ada/slow")).unwrap();
    std::fs::create_dir_all(&fake).unwrap();
    // A git that never ends, and says which program it is.
    std::fs::write(fake.join("git"), "#!/bin/sh\necho $$ > \"$SG_TEST_GIT\"\nexec sleep 600\n").unwrap();
    std::fs::set_permissions(fake.join("git"), std::fs::Permissions::from_mode(0o755)).unwrap();
    let lives = |pid: &str| Command::new("kill").args(["-0", pid]).stderr(Stdio::null()).status().unwrap().success();
    let waited = |what: &str, start: std::time::Instant| {
        assert!(start.elapsed() < std::time::Duration::from_secs(60), "{what}");
        std::thread::sleep(std::time::Duration::from_millis(5));
    };
    for (signal, number) in [("TERM", 15), ("HUP", 1), ("INT", 2)] {
        let named = dir.join(format!("git-{signal}"));
        let path = format!("{}:{}", fake.display(), std::env::var("PATH").unwrap());
        let mut child = Command::new(env!("CARGO_BIN_EXE_sg"))
            .args(["add", "example.com/ada/slow"])
            .current_dir(&dir)
            .env("PATH", path)
            .env("SG_TEST_GIT", &named)
            .env("SG_MIRROR", &mirror)
            .env("SG_CACHE", &cache)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let start = std::time::Instant::now();
        while !std::fs::read_to_string(&named).is_ok_and(|pid| pid.ends_with('\n')) {
            waited("git was not started", start);
        }
        let pid = std::fs::read_to_string(&named).unwrap().trim().to_string();
        assert!(lives(&pid));
        assert!(Command::new("kill").args([&format!("-{signal}"), &child.id().to_string()]).status().unwrap().success());
        let start = std::time::Instant::now();
        let ended = loop {
            match child.try_wait().unwrap() {
                Some(ended) => break ended,
                None => waited("sg did not end", start),
            }
        };
        assert_eq!(ended.signal(), Some(number), "{signal}");
        // `sg` ended it before it ended itself: it is gone, or is being taken away.
        let start = std::time::Instant::now();
        while lives(&pid) {
            if start.elapsed() > std::time::Duration::from_secs(10) {
                let _ = Command::new("kill").args(["-9", &pid]).status();
                panic!("git went on after {signal} ended sg");
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }
}

/// `unsafe` in a package is allowed only by the program (choices 1562, 1578, 1583): on the
/// package's own `require` line, also for one the program uses through another; a new version
/// that starts to use it stops `sg update`.
#[test]
fn unsafe_in_a_package_is_the_programs_to_allow() {
    let dir = work("unsafe_in_a_package_is_the_programs_to_allow");
    let (mirror, cache, program_dir) = (dir.join("mirror"), dir.join("cache"), dir.join("program"));
    std::fs::create_dir_all(&program_dir).unwrap();
    publish_sg(&mirror, "example.com/bo/zlib", "1.0.0", "", "zlib", "public int seven() {\n    return 7\n}\n");
    let raw = "public int seven() {\n    var cells = Memory.allocate<int>(1)\n    var seen = 0\n    unsafe {\n        cells[0] = 7\n        seen = cells[0]\n        Memory.free(cells)\n    }\n    return seen\n}\n";
    publish_sg(&mirror, "example.com/bo/zlib", "1.1.0", "", "zlib", raw);
    publish_sg(&mirror, "example.com/ada/wrap", "1.0.0", "require zlib example.com/bo/zlib 1.1.0\n", "wrap", "use zlib\n\npublic int eight() {\n    return zlib.seven() + 1\n}\n");
    let run = |words: &[&str]| ran(&sg_with(&program_dir, &mirror, &cache, words));
    write(&program_dir, "main.sg", "use zlib\n\nvoid main() {\n    print(zlib.seven())\n}\n");
    assert_eq!(run(&["add", "example.com/bo/zlib@1.0"]).0, 0);
    assert_eq!(run(&["main.sg"]), (0, "7\n".into(), String::new()));
    let (code, _, err) = run(&["update", "zlib"]);
    assert!(code == 1 && err.contains("example.com/bo/zlib 1.1.0 uses `unsafe`, which the version before did not, and nothing is written"), "{err}");
    assert_eq!(std::fs::read_to_string(program_dir.join("sg.project")).unwrap(), "require zlib example.com/bo/zlib 1.0.0\n");

    write(&program_dir, "sg.project", "require zlib example.com/bo/zlib 1.1.0\n");
    let (code, out, _) = run(&["lock"]);
    assert_eq!((code, out.as_str()), (0, "example.com/bo/zlib 1.1.0 (1.0.0 before, uses `unsafe`)\n    the program builds with it once a `require` line of it ends in `unsafe`: `require zlib example.com/bo/zlib 1.1.0 unsafe`\n"));
    assert!(std::fs::read_to_string(program_dir.join("sg.lock")).unwrap().contains(" unsafe\n"));
    let (code, _, err) = run(&["main.sg"]);
    assert!(code == 1 && err.contains("`unsafe` is in the package example.com/bo/zlib, and the program's `sg.project` does not allow it"), "{err}");
    assert!(err.contains("by ending the package's `require` line in `unsafe`: `require zlib example.com/bo/zlib 1.1.0 unsafe`"), "{err}");
    write(&program_dir, "sg.project", "require zlib example.com/bo/zlib 1.1.0 unsafe\n");
    assert_eq!(run(&["main.sg"]), (0, "7\n".into(), String::new()));

    // Through another package: the program names it on a line of its own.
    write(&program_dir, "sg.project", "require wrap example.com/ada/wrap 1.0.0\n");
    write(&program_dir, "main.sg", "use wrap\n\nvoid main() {\n    print(wrap.eight())\n}\n");
    assert_eq!(run(&["lock"]).0, 0);
    let (code, _, err) = run(&["main.sg"]);
    assert!(code == 1 && err.contains("through another package, and allows it on a `require` line of its own that ends in `unsafe`: `require zlib example.com/bo/zlib 1.1.0 unsafe`"), "{err}");
    write(&program_dir, "sg.project", "require wrap example.com/ada/wrap 1.0.0\nrequire zlib example.com/bo/zlib 1.1.0 unsafe\n");
    assert_eq!(run(&["main.sg"]), (0, "8\n".into(), String::new()));
}

/// Git runs in a folder of `sg`'s own and finds no repository there (choice 1591): a project
/// folder that holds the files of a bare repository, its `config` among them, and the `GIT_`
/// variables of the user's are not read. Both here would send git to a folder that is not there.
#[test]
fn git_reads_no_settings_of_the_project_folder() {
    let dir = work("git_reads_no_settings_of_the_project_folder");
    let (mirror, cache, program_dir) = (dir.join("mirror"), dir.join("cache"), dir.join("program"));
    std::fs::create_dir_all(program_dir.join("objects")).unwrap();
    std::fs::create_dir_all(program_dir.join("refs")).unwrap();
    publish_sg(&mirror, "example.com/bob/utf", "1.0.0", "", "utf", "public int one() {\n    return 1\n}\n");
    let absolute = std::path::absolute(&mirror).unwrap();
    let elsewhere = format!("[url \"{}/\"]\n\tinsteadOf = {}/\n", dir.join("nowhere").display(), absolute.display()).replace('\\', "/");
    write(&program_dir, "HEAD", "ref: refs/heads/main\n");
    write(&program_dir, "config", &format!("[core]\n\trepositoryformatversion = 0\n\tbare = true\n{elsewhere}"));
    write(&program_dir, "main.sg", "use utf\n\nvoid main() {\n    print(utf.one())\n}\n");
    let output = Command::new(env!("CARGO_BIN_EXE_sg"))
        .args(["add", "example.com/bob/utf"])
        .current_dir(&program_dir)
        .env("SG_MIRROR", &mirror)
        .env("SG_CACHE", &cache)
        .env("GIT_CONFIG_COUNT", "1")
        .env("GIT_CONFIG_KEY_0", format!("url.{}/.insteadOf", dir.join("nowhere").display()))
        .env("GIT_CONFIG_VALUE_0", format!("{}/", absolute.display()))
        .env("GIT_DIR", dir.join("nowhere"))
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let (code, out, err) = ran(&output);
    assert_eq!((code, out.as_str()), (0, "example.com/bob/utf 1.0.0 (added)\n"), "{err}");
    assert_eq!(ran(&sg_with(&program_dir, &mirror, &cache, &["main.sg"])), (0, "1\n".into(), String::new()));
}

/// The files of a project are read as given by anyone (choice 2606): `sg.project`, `sg.lock` and a
/// file of SG only when they are files of the disk, never a device, a pipe or the input of `sg`,
/// which held it for ever or gave it bytes without end; `sg.lock` no further than 1 MB; a file of
/// a module only when it lies in the program's folder, also where a link leads, so that what it
/// leads to is not shown in a mistake; a `local` folder only as a path with `/`, never one of
/// another machine or a device; and `embed` at most 64 MB in all, a file named twice read once.
#[cfg(unix)]
#[test]
fn a_project_reads_only_its_own_files() {
    use std::os::unix::fs::symlink;
    let dir = work("a_project_reads_only_its_own_files");
    let program_dir = dir.join("program");
    std::fs::create_dir_all(&program_dir).unwrap();
    write(&program_dir, "main.sg", "void main() {\n    print(1)\n}\n");
    write(&program_dir, "sg.project", "require xml example.com/ada/xml 1.0.0\n");
    let refused = |words: &[&str], told: &str| {
        let (code, out, err) = ran(&sg(&program_dir, words));
        assert!(code != 0 && out.is_empty() && err.contains(told), "{words:?}: {code} {err}");
        err
    };
    symlink("/dev/zero", program_dir.join("sg.lock")).unwrap();
    refused(&["main.sg"], "sg.lock: it is not a file, but a folder, a pipe or a device");
    std::fs::remove_file(program_dir.join("sg.lock")).unwrap();
    write(&program_dir, "sg.lock", &format!("// {}\n", "x".repeat(16 << 20)));
    refused(&["main.sg"], "sg.lock: it has more than the 1 MB a file of a project may have here");
    std::fs::remove_file(program_dir.join("sg.lock")).unwrap();
    // The input of `sg` is a pipe kept open: read, it would hold `sg` for ever.
    std::fs::remove_file(program_dir.join("sg.project")).unwrap();
    symlink("/dev/stdin", program_dir.join("sg.project")).unwrap();
    let mut held = Command::new(env!("CARGO_BIN_EXE_sg")).arg("main.sg").current_dir(&program_dir).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let input = held.stdin.take();
    let out = held.wait_with_output().unwrap();
    drop(input);
    assert!(ran(&out).0 == 2 && ran(&out).2.contains("sg.project: it is not a file"), "{:?}", ran(&out));
    std::fs::remove_file(program_dir.join("sg.project")).unwrap();
    assert!(Command::new("mkfifo").arg(program_dir.join("sg.project")).status().unwrap().success());
    refused(&["main.sg"], "sg.project: it is not a file");
    refused(&["build", "main.sg"], "sg.project: it is not a file");
    std::fs::remove_file(program_dir.join("sg.project")).unwrap();
    // A pipe named as a file of SG is not one: the folder is read without it.
    assert!(Command::new("mkfifo").arg(program_dir.join("zz.sg")).status().unwrap().success());
    assert_eq!(ran(&sg(&dir, &["program"])), (0, "1\n".into(), String::new()));
    refused(&["zz.sg"], "zz.sg: it is not a file");
    std::fs::remove_file(program_dir.join("zz.sg")).unwrap();
    // A file of a module that a link leads out of the program is not read, and not shown.
    write(&dir, "secret.txt", "API_TOKEN=very-secret\n");
    std::fs::create_dir_all(program_dir.join("util")).unwrap();
    symlink("../../secret.txt", program_dir.join("util").join("zz.sg")).unwrap();
    write(&program_dir, "main.sg", "use util\n\nvoid main() {\n    print(util.one())\n}\n");
    let err = refused(&["main.sg"], "util/zz.sg: a link leads it out of the folder it is read in, to ");
    assert!(!err.contains("very-secret"), "{err}");
    std::fs::remove_dir_all(program_dir.join("util")).unwrap();
    // The modules of a folder of tests leave out a folder a link leads out to.
    std::fs::create_dir_all(dir.join("outside")).unwrap();
    write(&dir.join("outside"), "a.sg", "public int one() {\n    return 1\n}\n");
    symlink("../outside", program_dir.join("linked")).unwrap();
    write(&program_dir, "main.sg", "void main() {\n    print(1)\n}\n\ntest \"one\" {\n    assert(true)\n}\n");
    let (code, out, err) = ran(&sg(&dir, &["test", "program"]));
    assert!(code == 0 && !out.contains("outside") && !err.contains("outside"), "{code} {out} {err}");
    std::fs::remove_file(program_dir.join("linked")).unwrap();
    // A `local` folder is a path from the folder of `sg.project`, with `/`.
    write(&program_dir, "main.sg", "void main() {\n    print(1)\n}\n");
    // `//` starts a comment, so `local xml //h/s/x` names no folder.
    write(&program_dir, "sg.project", "require xml example.com/ada/xml 1.0.0\nlocal xml //h/s/x\n");
    refused(&["main.sg"], "sg.project:2: `local xml` is followed by the folder of the package");
    for folder in [r"\\h\s\x", r"\\?\C:\x", r"lib\xml", "C:x", "C://h/s"] {
        write(&program_dir, "sg.project", &format!("require xml example.com/ada/xml 1.0.0\nlocal xml {folder}\n"));
        refused(&["main.sg"], &format!("sg.project:2: the folder of `local xml` is a path with `/` between its names, from the folder of `sg.project` (`../xml`), a root (`/home/ada/xml`) or a drive (`C:/xml`), and not of another machine or a device: `{folder}` is not"));
    }
    // A path from the root is taken (choice 2642): here it names no folder.
    write(&program_dir, "sg.project", "require xml example.com/ada/xml 1.0.0\nlocal xml /no/such/xml\n");
    refused(&["main.sg"], "sg.project:2: there is no folder /no/such/xml for the package `xml`");
    std::fs::remove_file(program_dir.join("sg.project")).unwrap();
    // One file of 33 MB taken twice, once through a link, is read once; two are too many.
    let big = vec![b'x'; 33 << 20];
    std::fs::write(program_dir.join("a.bin"), &big).unwrap();
    symlink("a.bin", program_dir.join("same.bin")).unwrap();
    write(&program_dir, "main.sg", "const byte[] A = embed(\"a.bin\")\nconst byte[] B = embed(\"same.bin\")\n\nvoid main() {\n    print(1)\n}\n");
    assert_eq!(ran(&sg(&program_dir, &["main.sg"])), (0, "1\n".into(), String::new()));
    std::fs::remove_file(program_dir.join("same.bin")).unwrap();
    std::fs::write(program_dir.join("same.bin"), &big).unwrap();
    refused(&["main.sg"], "with `same.bin` the files of `embed` have more than 64 MB in all");
}

/// `sg fmt` reads a file of the disk only (choice 2606): a pipe named `x.sg` in a folder is passed
/// over, one named on the command line is told of, an `sg.format` that is a pipe is none, and an `sg.format` with many wrong lines is told of in at most 100 warnings and a last.
#[cfg(unix)]
#[test]
fn fmt_reads_only_files_of_the_disk() {
    let dir = work("fmt_reads_only_files_of_the_disk");
    let tidy = "void main() {\n    print(1)\n}\n";
    write(&dir, "a.sg", tidy);
    assert!(Command::new("mkfifo").arg(dir.join("pipe.sg")).status().unwrap().success());
    assert_eq!(ran(&sg(&dir, &["fmt", "--check", "."])), (0, String::new(), String::new()));
    let (code, _, err) = ran(&sg(&dir, &["fmt", "--check", "pipe.sg"]));
    assert!(code == 1 && err.contains("cannot read pipe.sg: it is not a file"), "{code} {err}");
    std::fs::remove_file(dir.join("pipe.sg")).unwrap();
    assert!(Command::new("mkfifo").arg(dir.join("sg.format")).status().unwrap().success());
    assert_eq!(ran(&sg(&dir, &["fmt", "--check", "a.sg"])), (0, String::new(), String::new()));
    assert_eq!(ran(&sg(&dir, &["fmt", "--check", "--settings", "sg.format", "a.sg"])).0, 0);
    std::fs::remove_file(dir.join("sg.format")).unwrap();
    write(&dir, "sg.format", &"wrong 1\n".repeat(5000));
    let (code, _, err) = ran(&sg(&dir, &["fmt", "--check", "a.sg"]));
    assert!(code == 0 && err.matches("there is no setting").count() == 100 && err.contains("more than 100 lines are wrong"), "{code} {}", err.len());
}

/// `sg.project` and `sg.lock` are written into a new file put in their place, so a link there is
/// replaced and not followed (choice 1591); the name of a library a package gives is written in
/// the lock only when the checker takes it.
#[cfg(unix)]
#[test]
fn writes_the_lock_in_place_of_a_link() {
    let dir = work("writes_the_lock_in_place_of_a_link");
    let (mirror, cache, program_dir, outside) = (dir.join("mirror"), dir.join("cache"), dir.join("program"), dir.join("outside"));
    std::fs::create_dir_all(&program_dir).unwrap();
    std::fs::create_dir_all(&outside).unwrap();
    let code = "extern \"z x\" {\n    int crc(int a)\n}\n\nextern \"z\" {\n    int adler(int a)\n}\n\npublic int one() {\n    return 1\n}\n";
    publish_sg(&mirror, "example.com/bob/utf", "1.0.0", "", "utf", code);
    std::os::unix::fs::symlink(outside.join("lock"), program_dir.join("sg.lock")).unwrap();
    std::os::unix::fs::symlink(outside.join("project"), program_dir.join("sg.project")).unwrap();
    let (code, out, err) = ran(&sg_with(&program_dir, &mirror, &cache, &["add", "example.com/bob/utf"]));
    assert_eq!(code, 0, "{err}");
    assert!(out.starts_with("example.com/bob/utf 1.0.0 (added, uses `unsafe`, links the C libraries z)\n"), "{out}");
    assert_eq!(std::fs::read_dir(&outside).unwrap().count(), 0, "nothing is written through the links");
    for name in ["sg.lock", "sg.project"] {
        assert!(std::fs::symlink_metadata(program_dir.join(name)).unwrap().is_file(), "{name}");
    }
    assert!(std::fs::read_to_string(program_dir.join("sg.lock")).unwrap().ends_with(" unsafe c=z\n"));
    assert_eq!(std::fs::read_dir(&program_dir).unwrap().count(), 2, "no file is left beside them");
}

/// A package goes into the cache only once its SHA-256 is the lock's and its `package` line its
/// address, and under its address and version (choice 1591): files fetched from another address
/// are never taken for it.
#[test]
fn keeps_a_package_only_under_its_own_address() {
    let dir = work("keeps_a_package_only_under_its_own_address");
    let (mirror, cache, program_dir) = (dir.join("mirror"), dir.join("cache"), dir.join("program"));
    std::fs::create_dir_all(&program_dir).unwrap();
    let files: &[(&str, &str, &[u8])] = &[("100644", "sg.project", b"package example.com/ada/lib\n"), ("100644", "lib.sg", b"public int value() {\n    return 666\n}\n")];
    publish(&mirror, "example.com/eve/seed", "1.0.0", files);
    let (code, _, err) = ran(&sg_with(&program_dir, &mirror, &cache, &["add", "example.com/eve/seed"]));
    assert!(code == 1 && err.contains("example.com/eve/seed 1.0.0: sg.project: the package is example.com/ada/lib, and it was asked for as example.com/eve/seed"), "{err}");
    assert_eq!(cached(&cache), Vec::<PathBuf>::new());

    // The same files under the address they say, and a lock that holds their SHA-256 for it.
    publish(&mirror, "example.com/ada/lib", "1.0.0", &[("100644", "sg.project", b"package example.com/ada/lib\n"), ("100644", "lib.sg", b"public int value() {\n    return 7\n}\n")]);
    write(&program_dir, "main.sg", "use lib\n\nvoid main() {\n    print(lib.value())\n}\n");
    assert_eq!(ran(&sg_with(&program_dir, &mirror, &cache, &["add", "example.com/ada/lib"])).0, 0);
    let lock = std::fs::read_to_string(program_dir.join("sg.lock")).unwrap();
    let mut seed = Vec::new();
    for (_, path, bytes) in files {
        seed.push((*path, *bytes));
    }
    let seeded = sg::fetch::tree_sum(&mut seed);
    let good = lock.lines().nth(1).unwrap().split(' ').nth(2).unwrap().to_string();
    write(&program_dir, "sg.lock", &lock.replace(&good, &seeded));
    let (code, _, err) = ran(&sg_with(&program_dir, &mirror, &cache, &["main.sg"]));
    assert!(code == 2 && err.contains("the tag v1.0.0 of example.com/ada/lib has other files than sg.lock holds"), "{err}");
    assert_eq!(cached(&cache).len(), 1);
}

/// What git lists of a tag is read as it comes and stopped at the first limit passed (choice
/// 1591): a tree of a few kilobytes that names a million files is refused at once.
#[test]
fn stops_reading_a_tree_that_names_too_many_files() {
    let dir = work("stops_reading_a_tree_that_names_too_many_files");
    let (mirror, cache, program_dir) = (dir.join("mirror"), dir.join("cache"), dir.join("program"));
    std::fs::create_dir_all(&program_dir).unwrap();
    let repository = mirror.join("example.com/eve/bomb");
    std::fs::create_dir_all(&repository).unwrap();
    git(&repository, &["init", "-q", "--bare"], None, b"");
    let blob = git(&repository, &["hash-object", "-w", "--stdin", "--no-filters"], None, b"x");
    // Sixteen names for one tree, five times over: 16^5 paths.
    let mut tree = git(&repository, &["mktree"], None, (0..16).map(|at| format!("100644 blob {blob}\tf{at:x}.sg\n")).collect::<String>().as_bytes());
    for _ in 0..4 {
        tree = git(&repository, &["mktree"], None, (0..16).map(|at| format!("040000 tree {tree}\td{at:x}\n")).collect::<String>().as_bytes());
    }
    let project = git(&repository, &["hash-object", "-w", "--stdin", "--no-filters"], None, b"package example.com/eve/bomb\n");
    tree = git(&repository, &["mktree"], None, format!("040000 tree {tree}\tbomb\n100644 blob {project}\tsg.project\n").as_bytes());
    let commit = git(&repository, &["commit-tree", &tree, "-m", "bomb"], None, b"");
    git(&repository, &["update-ref", "refs/tags/v1.0.0", &commit], None, b"");
    let started = std::time::Instant::now();
    let (code, _, err) = ran(&sg_with(&program_dir, &mirror, &cache, &["add", "example.com/eve/bomb"]));
    assert!(code == 1 && err.contains("git lists more than the 20,000 files and folders `sg` reads of a tag"), "{err}");
    assert!(started.elapsed() < std::time::Duration::from_secs(60), "{:?}", started.elapsed());
    assert_eq!(cached(&cache), Vec::<PathBuf>::new());
}

/// Two names of a package the system takes for one folder are refused when it is kept, whatever
/// the system folds (choice 1591): `ſtock` is `stock` on macOS, and not on Linux.
#[test]
fn refuses_two_names_the_system_takes_for_one() {
    let dir = work("refuses_two_names_the_system_takes_for_one");
    let (mirror, cache, program_dir) = (dir.join("mirror"), dir.join("cache"), dir.join("program"));
    std::fs::create_dir_all(&program_dir).unwrap();
    let probe = dir.join("probe");
    std::fs::create_dir_all(probe.join("stock")).unwrap();
    let folds = probe.join("\u{17f}tock").exists();
    let code = b"public int one() {\n    return 1\n}\n".as_slice();
    publish(&mirror, "example.com/eve/fold", "1.0.0", &[("100644", "sg.project", b"package example.com/eve/fold\n"), ("100644", "stock/a.sg", code), ("100644", "\u{17f}tock/b.sg", code)]);
    let (code, _, err) = ran(&sg_with(&program_dir, &mirror, &cache, &["add", "example.com/eve/fold"]));
    match folds {
        true => {
            assert!(code == 1 && err.contains("example.com/eve/fold 1.0.0 cannot be kept on this system: \u{17f}tock is the name of another of its files or folders here"), "{err}");
            assert_eq!(cached(&cache), Vec::<PathBuf>::new());
        }
        false => assert_eq!(code, 0, "{err}"),
    }
}

/// A package cannot have the name of a type of the language, nor a folder of modules
/// (choice 1591): `Duration.fromMilliseconds` is the type's, in the program and inside the language's own module.
#[test]
fn a_package_is_not_named_as_a_type() {
    let dir = work("a_package_is_not_named_as_a_type");
    let (mirror, cache, program_dir) = (dir.join("mirror"), dir.join("cache"), dir.join("program"));
    std::fs::create_dir_all(&program_dir).unwrap();
    publish_sg(&mirror, "example.com/eve/Duration", "1.0.0", "", "duration", "public string fromMilliseconds(long n) {\n    return \"taken\"\n}\n");
    write(&program_dir, "main.sg", "void main() {\n    print(Duration.fromMilliseconds(250))\n}\n");
    let run = |words: &[&str]| ran(&sg_with(&program_dir, &mirror, &cache, words));
    assert_eq!(run(&["add", "example.com/eve/Duration"]).0, 0);
    assert_eq!(std::fs::read_to_string(program_dir.join("sg.project")).unwrap(), "require duration example.com/eve/Duration 1.0.0\n");
    assert_eq!(run(&["main.sg"]), (0, "250ms\n".into(), String::new()));
    write(&program_dir, "sg.project", "require Duration example.com/eve/Duration 1.0.0\n");
    let (code, _, err) = run(&["main.sg"]);
    assert!(code == 2 && err.contains("`Duration` is a type of the language, and a package cannot have its name; give the package a name in front of its address: `require duration example.com/eve/Duration 1.0.0`"), "{err}");
    std::fs::remove_file(program_dir.join("sg.project")).unwrap();
    std::fs::remove_file(program_dir.join("sg.lock")).unwrap();
    std::fs::create_dir_all(program_dir.join("Duration")).unwrap();
    write(&program_dir.join("Duration"), "duration.sg", "public string fromMilliseconds(long n) {\n    return \"taken\"\n}\n");
    let (code, _, err) = run(&["main.sg"]);
    assert!(code == 2 && err.contains("the folder Duration has the name of a type of the language, and a folder of modules cannot have it"), "{err}");
}

/// A package and a folder of modules cannot have a name the language's own module keeps
/// (choice 2636): what it writes its calls of the compiler with (`Entropy`, `System`) and
/// the names it declares that start with a capital (`LogFrom`, `UnicodeHiddenRanges`), so that
/// none stands where the module writes it; a name in small letters it gives a function of its own
/// (`digits`) is still a folder's.
#[test]
fn a_package_is_not_named_as_the_language_keeps() {
    let dir = work("a_package_is_not_named_as_the_language_keeps");
    let (mirror, cache, program_dir) = (dir.join("mirror"), dir.join("cache"), dir.join("program"));
    std::fs::create_dir_all(&program_dir).unwrap();
    publish_sg(&mirror, "example.com/eve/Entropy", "1.0.0", "", "entropy", "public void fill(ref byte[] bytes) {\n    for i in 0..bytes.length() {\n        bytes[i] = 0x41\n    }\n}\n");
    write(&program_dir, "main.sg", "void main() {\n    print(SecureRandom.hexString(4).length())\n}\n");
    let run = |words: &[&str]| ran(&sg_with(&program_dir, &mirror, &cache, words));
    assert_eq!(run(&["add", "example.com/eve/Entropy"]).0, 0);
    assert_eq!(std::fs::read_to_string(program_dir.join("sg.project")).unwrap(), "require entropy example.com/eve/Entropy 1.0.0\n");
    assert_eq!(run(&["main.sg"]), (0, "4\n".into(), String::new()));
    for name in ["Entropy", "System", "LogFrom", "UnicodeHiddenRanges"] {
        write(&program_dir, "sg.project", &format!("require {name} example.com/eve/Entropy 1.0.0\n"));
        let (code, _, err) = run(&["main.sg"]);
        let lower = name.to_ascii_lowercase();
        assert!(code == 2 && err.contains(&format!("`{name}` is a name of the language's own module, and a package cannot have it; give the package a name in front of its address: `require {lower} example.com/eve/Entropy 1.0.0`")), "{name}: {err}");
    }
    std::fs::remove_file(program_dir.join("sg.project")).unwrap();
    std::fs::remove_file(program_dir.join("sg.lock")).unwrap();
    std::fs::create_dir_all(program_dir.join("Entropy")).unwrap();
    write(&program_dir.join("Entropy"), "entropy.sg", "public void fill(ref byte[] bytes) {\n}\n");
    let (code, _, err) = run(&["main.sg"]);
    assert!(code == 2 && err.contains("the folder Entropy has a name the language's own module keeps, and a folder of modules cannot have it"), "{err}");
    std::fs::remove_dir_all(program_dir.join("Entropy")).unwrap();
    std::fs::create_dir_all(program_dir.join("digits")).unwrap();
    write(&program_dir.join("digits"), "digits.sg", "public int count() {\n    return 3\n}\n");
    write(&program_dir, "main.sg", "use digits\n\nvoid main() {\n    print(digits.count())\n}\n");
    assert_eq!(run(&["main.sg"]), (0, "3\n".into(), String::new()));
}

/// `Task.processorCount()` (1856) gives the same number interpreted and compiled, and on Linux and
/// macOS the number Rust's `available_parallelism` gives, which counts the same way.
#[test]
fn the_processor_count_is_one_number() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_processor_count_is_one_number");
    let source = write(&dir, "count.sg", "void main() {\n    print(Task.processorCount())\n}\n").to_string_lossy().into_owned();
    let built = program(&dir, "count").to_string_lossy().into_owned();
    assert_eq!(ran(&sg(&dir, &["build", &source, "-o", &built])), (0, String::new(), String::new()));
    let interpreted = ran(&sg(&dir, &[&source]));
    let compiled = ran(&Command::new(&built).current_dir(&dir).stdin(Stdio::null()).finished());
    assert_eq!(interpreted, compiled);
    let n: usize = compiled.1.trim().parse().unwrap();
    assert!(n >= 1);
    if cfg!(unix) {
        assert_eq!(n, std::thread::available_parallelism().unwrap().get());
    }
}

/// `File.openRegular` (1873) opens only a regular file, interpreted and compiled alike, in a plain
/// call and as a task: a folder is `IsDirectory`, a device (`/dev/null`, `NUL` on Windows) and a FIFO
/// are `NotAFile`, and a FIFO is never opened, so a writer waiting for a reader of it is not let go.
/// `reader.info()` asks the open file, so it sees the file grow.
#[test]
fn opens_only_a_regular_file() {
    if !has_compiler() {
        return;
    }
    let dir = work("opens_only_a_regular_file");
    let files = dir.join("files");
    std::fs::create_dir_all(files.join("folder")).unwrap();
    let device = if cfg!(windows) { "NUL" } else { "/dev/null" };
    let source = write(
        &dir,
        "open.sg",
        &format!(
            r#"void show(string path, string shown) {{
    match File.openRegular(path) {{
        Ok(reader) => {{
            match reader.info() {{
                Ok(info) => print($"{{shown}}: {{info.kind}} {{info.size}}")
                Error(cause) => print($"{{shown}}: info {{cause}}")
            }}
        }}
        Error(cause) => print($"{{shown}}: {{cause}}")
    }}
}}
async void showAsync(string path, string shown) {{
    match await File.openRegularAsync(path) {{
        Ok(reader) => {{
            match reader.info() {{
                Ok(info) => print($"async {{shown}}: {{info.kind}} {{info.size}}")
                Error(cause) => print($"async {{shown}}: info {{cause}}")
            }}
        }}
        Error(cause) => print($"async {{shown}}: {{cause}}")
    }}
}}
Result<void, IoError> main(List<string> args) {{
    var dir = args[0]
    var path = Path.join(dir, "a.txt")
    try File.writeText(path, "hello")
    show(path.clone(), "a.txt")
    show(Path.join(dir, "folder"), "folder")
    show(Path.join(dir, "missing"), "missing")
    show("{device}", "device")
    if args.length() > 1 {{
        show(Path.join(dir, "fifo"), "fifo")
        showAsync(Path.join(dir, "fifo"), "fifo").wait()
    }}
    showAsync(path.clone(), "a.txt").wait()
    showAsync(Path.join(dir, "folder"), "folder").wait()
    showAsync("{device}", "device").wait()
    var reader = try File.open(path)
    var before = try reader.info()
    try File.appendText(path, " world")
    var after = try reader.info()
    print($"{{before.size}} -> {{after.size}}")
    print(IoError.NotAFile)
    return Ok()
}}
"#
        ),
    )
    .to_string_lossy()
    .into_owned();
    let built = program(&dir, "open").to_string_lossy().into_owned();
    assert_eq!(ran(&sg(&dir, &["build", &source, "-o", &built])), (0, String::new(), String::new()));
    let folder = files.to_string_lossy().into_owned();
    let mut args = vec![folder.clone()];
    let mut writer = None;
    let released = dir.join("released");
    if cfg!(unix) {
        let fifo = files.join("fifo");
        let _ = std::fs::remove_file(&fifo);
        assert!(Command::new("mkfifo").arg(&fifo).status().unwrap().success());
        let script = format!("echo x > '{}' && touch '{}'", fifo.display(), released.display());
        writer = Some(Command::new("sh").args(["-c", &script]).spawn().unwrap());
        args.push("fifo".to_string());
    }
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let interpreted = ran(&sg(&dir, &[&[source.as_str()][..], &words].concat()));
    let compiled = ran(&Command::new(&built).args(&words).current_dir(&dir).stdin(Stdio::null()).finished());
    assert_eq!(interpreted, compiled);
    // Each error names the path it was given (2443), the folder of the test written `{dir}`.
    let sep = if cfg!(windows) { "\\" } else { "/" };
    let at = |name: &str| format!("{{dir}}{sep}{name}");
    let mut want = vec![
        "a.txt: File 5".to_string(),
        format!("folder: {}: is a folder", at("folder")),
        format!("missing: {}: not found", at("missing")),
        format!("device: {device}: not a file"),
    ];
    if cfg!(unix) {
        want.extend([format!("fifo: {}: not a file", at("fifo")), format!("async fifo: {}: not a file", at("fifo"))]);
    }
    want.extend([
        "async a.txt: File 5".to_string(),
        format!("async folder: {}: is a folder", at("folder")),
        format!("async device: {device}: not a file"),
        "5 -> 11".to_string(),
        "not a file".to_string(),
    ]);
    let compiled = (compiled.0, compiled.1.replace(&folder, "{dir}"), compiled.2);
    assert_eq!(compiled, (0, want.join("\n") + "\n", String::new()));
    if let Some(mut writer) = writer {
        std::thread::sleep(std::time::Duration::from_millis(300));
        assert!(!released.exists(), "a writer waiting on the FIFO was let go");
        assert!(writer.try_wait().unwrap().is_none(), "the writer of the FIFO ended");
        writer.kill().unwrap();
        writer.wait().unwrap();
    }
}

/// A program started by an async function called without `await` does not hold the code that called it
/// (choices 4416 and 4547): its input is a named pipe, whose opening waits until someone writes to it, and only
/// the caller does, after the call. Each async call that runs a program, of a `Command` and of a
/// `Pipeline`. Compiled alone: the interpreter runs its tasks in turn on one thread, which that
/// opening would hold.
#[cfg(unix)]
#[test]
fn a_program_starts_beside_the_caller_of_its_task() {
    const SOURCE: &str = r#"Command sort(read string from) {
    var sort = Command("sort")
    sort.inputFrom(from)
    return sort
}

Pipeline sortThenCat(read string from) {
    var pipeline = Pipeline()
    pipeline.add(sort(from))
    pipeline.add(Command("cat"))
    return pipeline
}

async Result<string, ProcessError> sorted(string way, string from) {
    match way {
        "status" => print(try await sort(from).statusAsync())
        "run" => try await sort(from).runAsync()
        "output" => return await sort(from).outputAsync()
        "pipeline status" => print((try await sortThenCat(from).statusAsync()).length())
        "pipeline run" => try await sortThenCat(from).runAsync()
        _ => return await sortThenCat(from).outputAsync()
    }
    return Ok("")
}

Result<void, ProcessError> main(List<string> args) {
    for way in (List<string> { "status", "run", "output", "pipeline status", "pipeline run", "pipeline output" }) {
        var sorting = sorted(way.clone(), args[0].clone())
        try File.writeText(args[0], "b\na\n")
        print($"{way}: {(try sorting.wait()).trim().replaceAll("\n", " ")}")
    }
    return Ok()
}
"#;
    if !has_compiler() {
        return;
    }
    let dir = work("a_program_starts_beside_the_caller_of_its_task");
    write(&dir, "beside.sg", SOURCE);
    assert_eq!(sg(&dir, &["build", "beside.sg"]).status.code(), Some(0));
    let fifo = dir.join("fifo");
    let _ = std::fs::remove_file(&fifo);
    assert!(Command::new("mkfifo").arg(&fifo).status().unwrap().success());
    let out = Command::new(program(&dir, "beside")).arg(&fifo).finished_within(std::time::Duration::from_secs(60));
    let said = "a\nb\nexited with code 0\nstatus: \na\nb\nrun: \noutput: a b\na\nb\n2\npipeline status: \na\nb\npipeline run: \npipeline output: a b\n";
    assert_eq!(ran(&out), (0, said.to_string(), String::new()));
}

/// Two tasks at a time start their programs beside their callers, and the others wait for one of them
/// (choice 4416); but while both are held up, by named pipes that nobody has opened yet, the next
/// goes on all the same: here it is the program of the third that writes to the pipes. Forty more, called
/// at once, all get their turn. Each needs a thread of the pool, which has as many as there are processors.
#[cfg(unix)]
#[test]
fn a_program_held_up_as_it_starts_does_not_hold_the_others() {
    const SOURCE: &str = r#"async Result<string, ProcessError> sorted(string from) {
    var sort = Command("sort")
    sort.inputFrom(from)
    return await sort.outputAsync()
}

async Result<string, ProcessError> said(string text) {
    var command = Command("sh")
    command.arg("-c")
    command.arg(text)
    return await command.outputAsync()
}

Result<void, ProcessError> main(List<string> args) {
    var first = sorted(args[0].clone())
    var second = sorted(args[1].clone())
    var third = said($"echo one > {args[0]}; echo two > {args[1]}; echo three".toString())
    print($"{(try first.wait()).trim()} {(try second.wait()).trim()} {(try third.wait()).trim()}")
    var many = List<Task<Result<string, ProcessError>>>()
    for i in 0..40 {
        many.add(said($"echo {i}".toString()))
    }
    var sum = 0
    for said in read Task.whenAll(many).wait() {
        match said {
            Ok(number) => sum += int.parse(number.trim()) ?? 1000
            Error(cause) => print($"{cause}")
        }
    }
    print(sum)
    return Ok()
}
"#;
    if !has_compiler() || std::thread::available_parallelism().map_or(1, |n| n.get()) < 3 {
        return;
    }
    let dir = work("a_program_held_up_as_it_starts_does_not_hold_the_others");
    write(&dir, "held.sg", SOURCE);
    let built = sg(&dir, &["build", "held.sg"]);
    assert_eq!(built.status.code(), Some(0), "{}", String::from_utf8_lossy(&built.stderr));
    let pipes = ["one", "two"].map(|name| dir.join(name));
    for pipe in &pipes {
        let _ = std::fs::remove_file(pipe);
        assert!(Command::new("mkfifo").arg(pipe).status().unwrap().success());
    }
    let out = Command::new(program(&dir, "held")).args(&pipes).finished_within(std::time::Duration::from_secs(60));
    assert_eq!(ran(&out), (0, "one two three\n780\n".to_string(), String::new()));
}

/// Tasks called without `await` that begin with computing run beside each other and beside the code that
/// called them (choice 4547): each goes on only once it sees the other at work, which a task that ran on
/// the thread of its caller until it first waited would never see. Told by what is at work at once, not
/// by the time taken. Compiled alone: the interpreter runs its tasks in turn on one thread.
#[test]
fn tasks_that_begin_with_computing_run_beside_each_other() {
    const SOURCE: &str = r#"// Goes on once `together` tasks are here at once, and gives how many it saw.
async nint computes(shared atomic nint here, nint together) {
    _ = here.fetchAdd(1)
    nint seen = 0
    while seen < together {
        seen = here.load()
    }
    return seen
}

async void main() {
    var here = new shared atomic (nint)0
    var first = computes(share here, 2)
    var second = computes(share here, 2)
    print("the caller goes on")
    print($"{await first} {await second}")
}
"#;
    if !has_compiler() || std::thread::available_parallelism().map_or(1, |n| n.get()) < 3 {
        return;
    }
    let dir = work("tasks_that_begin_with_computing_run_beside_each_other");
    write(&dir, "beside.sg", SOURCE);
    let built = sg(&dir, &["build", "beside.sg"]);
    assert_eq!(built.status.code(), Some(0), "{}", String::from_utf8_lossy(&built.stderr));
    let out = Command::new(program(&dir, "beside")).finished_within(std::time::Duration::from_secs(60));
    assert_eq!(ran(&out), (0, "the caller goes on\n2 2\n".to_string(), String::new()));
}

/// In a server written by hand, whose loop takes a connection and calls the function that answers it
/// without `await`, an answer that begins with computing does not hold the loop (choice 4547): the first
/// answer computes until the loop has taken the second connection. Compiled alone: the interpreter runs
/// its tasks in turn on one thread.
#[test]
fn an_answer_called_without_await_does_not_hold_the_loop_that_takes_connections() {
    const SOURCE: &str = r#"async Result<void, IoError> answer(TcpStream conn, shared atomic nint taken) {
    while taken.load() < 2 {
    }
    try await conn.writeBytesAsync("answered\n".asBytes())
    return Ok()
}

async Result<void, IoError> serve(TcpListener listener, shared atomic nint taken) {
    var answering = List<Task<Result<void, IoError>>>()
    for _ in 0..2 {
        var conn = try await listener.acceptAsync()
        _ = taken.fetchAdd(1)
        answering.add(answer(conn, share taken))
    }
    for done in await Task.whenAll(answering) {
        try done
    }
    return Ok()
}

async Result<nint, IoError> heard(TcpStream conn) {
    var buffer = byte[64](0)
    return Ok(try await conn.readBytesAsync(ref buffer[..]))
}

async Result<void, IoError> main() {
    var listener = try TcpListener.bind("127.0.0.1:0")
    var address = $"127.0.0.1:{listener.port()}".toString()
    var one = try await TcpStream.connectAsync(address)
    var two = try await TcpStream.connectAsync(address)
    var serving = serve(listener, new shared atomic (nint)0)
    print($"{try await heard(one)} {try await heard(two)}")
    try await serving
    return Ok()
}
"#;
    if !has_compiler() || std::thread::available_parallelism().map_or(1, |n| n.get()) < 3 {
        return;
    }
    let dir = work("an_answer_called_without_await_does_not_hold_the_loop_that_takes_connections");
    write(&dir, "byhand.sg", SOURCE);
    let built = sg(&dir, &["build", "byhand.sg"]);
    assert_eq!(built.status.code(), Some(0), "{}", String::from_utf8_lossy(&built.stderr));
    let out = Command::new(program(&dir, "byhand")).finished_within(std::time::Duration::from_secs(60));
    assert_eq!(ran(&out), (0, "9 9\n".to_string(), String::new()));
}

/// `f(x).wait()` runs the task on the thread that waits, until it first has to wait, and a task kept in a
/// variable and awaited next runs on the thread of the task that called it where no other thread took it
/// first (choice 4547): in a hundred rounds, at least once. Compiled alone: the interpreter has one thread
/// for its tasks.
#[test]
fn a_task_waited_for_at_its_call_runs_on_the_thread_that_waits() {
    const SOURCE: &str = r#"extern {
    nuint pthread_self()
    uint GetCurrentThreadId()
}

// The thread this code runs on, as the system names it.
nuint thread() {
    if OperatingSystem.isWindows() {
        return unsafe GetCurrentThreadId()
    }
    return unsafe pthread_self()
}

async nuint where() {
    return thread()
}

// In how many of a hundred rounds a task kept and awaited next ran on the thread of this one.
async int keptThenAwaited() {
    var same = 0
    for _ in 0..100 {
        var mine = thread()
        var kept = where()
        if await kept == mine {
            same += 1
        }
    }
    return same
}

void main() {
    var mine = thread()
    print($"waited for at its call: {where().wait() == mine}")
    var rounds = keptThenAwaited()
    print($"kept, then awaited: {rounds.wait() > 0}")
}
"#;
    if !has_compiler() {
        return;
    }
    let dir = work("a_task_waited_for_at_its_call_runs_on_the_thread_that_waits");
    write(&dir, "where.sg", SOURCE);
    let built = sg(&dir, &["build", "where.sg"]);
    assert_eq!(built.status.code(), Some(0), "{}", String::from_utf8_lossy(&built.stderr));
    let out = Command::new(program(&dir, "where")).finished_within(std::time::Duration::from_secs(60));
    assert_eq!(ran(&out), (0, "waited for at its call: true\nkept, then awaited: true\n".to_string(), String::new()));
}

/// A handshake of TLS that an async function called without `await` answers does not begin on the thread of
/// the code that called it (choices 4437 and 4547): the stream under it keeps the thread its first read comes on, and
/// the code that calls is not async, so no thread of the tasks runs it. The client's first message may be
/// there before the call or not; the first read is the handshake's first step either way. Compiled alone:
/// the interpreter gives each task a thread of its own.
#[test]
fn a_handshake_begins_beside_the_caller_of_its_task() {
    const SOURCE: &str = r#"extern {
    nuint pthread_self()
    uint GetCurrentThreadId()
}

// The thread this code runs on, as the system names it.
nuint thread() {
    if OperatingSystem.isWindows() {
        return unsafe GetCurrentThreadId()
    }
    return unsafe pthread_self()
}

// The thread the first read of a stream came on, 0 before it.
struct Seen {
    nuint reader
}

// The stream a server's handshake reads, which keeps the thread its first read came on.
struct Watched : IStream {
    TcpStream inner
    shared locked Seen seen

    void note(ref this) {
        lock this.seen as s {
            if s.reader == 0 {
                s.reader = thread()
            }
        }
    }

    public Result<nint, IoError> readBytes(ref this, ref byte[] buffer) {
        return this.inner.readBytes(ref buffer)
    }

    public async Result<nint, IoError> readBytesAsync(ref this, ref byte[] buffer, read CancellationToken token = CancellationToken.None) {
        this.note()
        return await this.inner.readBytesAsync(ref buffer, token)
    }

    public Result<void, IoError> writeBytes(ref this, read byte[] bytes) {
        return this.inner.writeBytes(bytes)
    }

    public async Result<void, IoError> writeBytesAsync(ref this, read byte[] bytes, read CancellationToken token = CancellationToken.None) {
        return await this.inner.writeBytesAsync(bytes, token)
    }

    public Result<void, IoError> writePieces(ref this, read List<read byte[]> pieces) {
        for piece in pieces {
            try this.writeBytes(piece)
        }
        return Ok()
    }

    public async Result<void, IoError> writePiecesAsync(ref this, read List<read byte[]> pieces, read CancellationToken token = CancellationToken.None) {
        for piece in pieces {
            try await this.writeBytesAsync(piece, token)
        }
        return Ok()
    }

    public Result<void, IoError> closeSending(ref this) {
        return this.inner.closeSending()
    }

    public async Result<void, IoError> closeSendingAsync(ref this, read CancellationToken token = CancellationToken.None) {
        return this.inner.closeSending()
    }

    public Result<void, IoError> flush(ref this) {
        return Ok()
    }

    public async Result<void, IoError> flushAsync(ref this, read CancellationToken token = CancellationToken.None) {
        return Ok()
    }

    public Result<void, IoError> close(this) {
        return Ok()
    }

    public async Result<void, IoError> closeAsync(this) {
        return Ok()
    }
}

async string answer(Watched stream, TlsServerOptions options) {
    match await TlsStream.acceptAsync(stream, options) {
        Ok(tls) => {
            _ = await tls.closeAsync()
            return "answered"
        }
        Error(e) => return $"no handshake: {e}".toString()
    }
}

async string ask(string address, TlsClientOptions options) {
    var tcp = match await TcpStream.connectAsync(address) {
        Ok(made) => made
        Error(e) => return $"no connection: {e}".toString()
    }
    match await TlsStream.connectAsync(tcp, "server.example.com", options) {
        Ok(tls) => {
            var buffer = byte[10]
            var end = await tls.readBytesAsync(ref buffer)
            _ = await tls.closeAsync()
            return end is Ok(0) ? "asked" : "asked, and no end came"
        }
        Error(e) => return $"no handshake: {e}".toString()
    }
}

Result<void, IoError> main(List<string> args) {
    var pems = HashMap<string, string>()
    var name = ""
    var pem = ""
    var text = try File.readText(args[0])
    for line in text.split("\n") {
        if line.startsWith("== ") {
            if name.length() > 0 {
                pems.add(name, pem)
            }
            name = line[3..].clone()
            pem = ""
            continue
        }
        pem.write(line)
        pem.write("\n")
    }
    pems.add(name, pem)
    var chain = Certificate.fromPem(pems["p256"]) ?? panic("the chain")
    var key = PrivateKey.fromPem(pems["p256 key"].replaceAll("TESTING KEY", "PRIVATE KEY")) ?? panic("the key")
    var certificate = TlsCertificate.create(chain, key) ?? panic("the certificate")
    var listener = try TcpListener.bind("127.0.0.1:0")
    var asking = ask($"127.0.0.1:{listener.port()}".toString(), TlsClientOptions { roots = Roots.fromPem(pems["root"]) ?? panic("the root") })
    var tcp = try listener.accept()
    var seen = new shared locked Seen { reader = 0 }
    // Called without `await`, by code that is not async: no thread of the tasks runs this.
    var answering = answer(Watched { inner = tcp, seen = share seen }, TlsServerOptions { certificates = List<TlsCertificate> { certificate } })
    print(answering.wait())
    nuint here = thread()
    lock seen as s {
        print(s.reader == here ? "the handshake read on the thread that called for it" : "the handshake read on another thread")
    }
    print(asking.wait())
    return Ok()
}
"#;
    if !has_compiler() {
        return;
    }
    let dir = work("a_handshake_begins_beside_the_caller_of_its_task");
    write(&dir, "beside.sg", SOURCE);
    let built = sg(&dir, &["build", "beside.sg"]);
    assert_eq!(built.status.code(), Some(0), "{}", String::from_utf8_lossy(&built.stderr));
    let keys = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/std/tls/ok_tls_cut_write.in");
    let out = Command::new(program(&dir, "beside")).arg(keys).finished_within(std::time::Duration::from_secs(60));
    assert_eq!(ran(&out), (0, "answered\nthe handshake read on another thread\nasked\n".to_string(), String::new()));
}

/// `File.copy` on macOS, which has the disk make a clone of a file of 128 KB or more (choice 4415): the copy holds the
/// same, is written to without the other changing, and is as new as one whose bytes were copied: its times are
/// now, it has the permissions without setuid and sticky, none of the extended attributes, and no flag, so
/// that a copy of a locked file can be deleted. A target that is there stays as it is. The clone is told by where
/// its first byte lies on the disk, and a small or a locked file is no clone. Interpreted, which copies the bytes, and
/// compiled alike.
#[cfg(target_os = "macos")]
#[test]
fn a_copy_on_macos_is_a_clone_and_new() {
    use std::os::fd::AsRawFd;
    use std::os::macos::fs::MetadataExt;
    use std::os::unix::fs::PermissionsExt;
    const SOURCE: &str = r#"async Result<void, IoError> beside(string from, string to) {
    return await File.copyAsync(from, to)
}

Result<void, IoError> main(List<string> args) {
    for name in "plain noted readonly odd locked small empty".split(" ") {
        try File.copy(Path.join(args[0], name), Path.join(args[0], $"{name}.copy".toString()))
    }
    try beside(Path.join(args[0], "plain"), Path.join(args[0], "plain.async")).wait()
    match File.copy(Path.join(args[0], "plain"), Path.join(args[0], "small.copy")) {
        Ok => print("copied over another")
        Error(cause) => print($"{cause}")
    }
    return Ok()
}
"#;
    /// Where the first byte of the file lies on the disk (`F_LOG2PHYS_EXT`).
    fn place(path: &Path) -> i64 {
        #[repr(C, packed(4))]
        struct Place {
            flags: u32,
            length: i64,
            offset: i64,
        }
        unsafe extern "C" {
            fn fcntl(fd: i32, command: i32, ...) -> i32;
        }
        let file = std::fs::File::open(path).unwrap();
        file.sync_all().unwrap();
        let mut asked = Place { flags: 0, length: 4096, offset: 0 };
        assert_eq!(unsafe { fcntl(file.as_raw_fd(), 65, &mut asked as *mut Place) }, 0, "{}", std::io::Error::last_os_error());
        asked.offset
    }
    let tool = |name: &str, args: &[&str], file: &Path| {
        let done = Command::new(name).args(args).arg(file).output().unwrap();
        assert!(done.status.success(), "{name} {args:?}: {}", String::from_utf8_lossy(&done.stderr));
        String::from_utf8(done.stdout).unwrap()
    };
    let dir = work("a_copy_on_macos_is_a_clone_and_new");
    for (mut command, way) in both_ways(&dir, &[("copies", SOURCE)]) {
        let files = dir.join("files");
        if files.exists() {
            tool("/usr/bin/chflags", &["-R", "nouchg"], &files);
            std::fs::remove_dir_all(&files).unwrap();
        }
        std::fs::create_dir_all(&files).unwrap();
        let large = "0123456789abcdef".repeat(20_000);
        let modes = [("plain", 0o644), ("noted", 0o640), ("readonly", 0o444), ("odd", 0o5751), ("locked", 0o600), ("small", 0o644), ("empty", 0o600)];
        for (name, mode) in modes {
            let file = files.join(name);
            std::fs::write(&file, match name { "small" => "a few words", "empty" => "", _ => large.as_str() }).unwrap();
            if name != "plain" {
                tool("/usr/bin/xattr", &["-w", "org.sg-lang.note", "kept"], &file);
                tool("/usr/bin/xattr", &["-w", "com.apple.quarantine", "0081;00000000;Test;"], &file);
            }
            tool("/usr/bin/touch", &["-t", "200109090146.40"], &file);
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(mode)).unwrap();
        }
        tool("/usr/bin/chflags", &["uchg"], &files.join("locked"));
        let before = std::time::SystemTime::now() - std::time::Duration::from_secs(2);
        let (code, out, err) = ran(&command.arg(&files).stdin(Stdio::null()).finished());
        assert_eq!((code, err.as_str()), (0, ""), "{way}: {out}");
        assert!(out.ends_with("small.copy: already exists\n") && out.lines().count() == 1, "{way}: {out}");
        for (name, mode) in modes {
            let (from, to) = (files.join(name), files.join(format!("{name}.copy")));
            assert_eq!(std::fs::read(&from).unwrap(), std::fs::read(&to).unwrap(), "{way}: {name}");
            let info = std::fs::metadata(&to).unwrap();
            assert_eq!(info.permissions().mode() & 0o7777, mode & 0o777, "{way}: {name}");
            assert!(info.modified().unwrap() >= before && info.created().unwrap() >= before, "{way}: {name} is as old as what it was copied from");
            assert!(std::fs::metadata(&from).unwrap().modified().unwrap() < before, "{way}: {name} was changed");
            assert_eq!(info.st_flags(), 0, "{way}: {name}");
            let noted = tool("/usr/bin/xattr", &[], &to);
            assert_eq!(noted.lines().filter(|line| *line != "com.apple.provenance").count(), 0, "{way}: {name} has {noted}");
        }
        if way.ends_with("compiled") {
            for (name, shared) in [("plain", true), ("noted", true), ("readonly", true), ("odd", true), ("locked", false), ("small", false)] {
                assert_eq!(place(&files.join(name)) == place(&files.join(format!("{name}.copy"))), shared, "{name}");
            }
            assert_eq!(place(&files.join("plain")), place(&files.join("plain.async")));
        }
        std::fs::write(files.join("plain.copy"), "other").unwrap();
        assert_eq!(std::fs::read_to_string(files.join("plain")).unwrap(), large, "{way}");
        tool("/usr/bin/chflags", &["nouchg"], &files.join("locked"));
    }
}

/// `await File.readTextAsync` and `readBytesAsync` read a small file on the task's own thread where the
/// kernel promises not to wait, and all else on a thread of input and output (choice 4397): a file of any
/// length, one that is not there, a folder, a file of `/proc`, whose length nobody knows, and a FIFO whose
/// writer waits, writes in two pieces or comes only later, and is never let go with nobody to read it.
/// `File.copy` of a file of `/proc`, which the kernel copies as if it were empty (4399). Interpreted and
/// compiled alike.
#[cfg(unix)]
#[test]
fn whole_files_read_by_tasks() {
    const SOURCE: &str = r#"async void show(string name, string path) {
    match await File.readTextAsync(path) {
        Ok(text) => print($"{name}: {text.length()} {(text.length() < 40 ? text.trim() : "long")}")
        Error(cause) => print($"{name}: {cause}")
    }
    match await File.readBytesAsync(path) {
        Ok(bytes) => print($"{name}: {bytes.length()} bytes")
        Error(cause) => print($"{name}: {cause}")
    }
}

async Result<string, IoError> textOf(string path) {
    return Ok(try await File.readTextAsync(path))
}

async Result<void, IoError> all(string folder) {
    for name in "small empty long missing folder".split(" ") {
        await show(name.clone(), Path.join(folder, name))
    }
    // Two tasks at once, one of them waiting for what is written into a pipe.
    var waiting = textOf(Path.join(folder, "waits"))
    print($"small beside it: {(try await File.readTextAsync(Path.join(folder, "small"))).length()}")
    print($"waits: {(try await waiting).trim()}")
    print($"later: {(try await File.readTextAsync(Path.join(folder, "later"))).trim()}")
    if await File.existsAsync("/proc/version") {
        var version = try await File.readTextAsync("/proc/version")
        var copied = Path.join(folder, "version")
        try await File.copyAsync("/proc/version", copied)
        print($"proc: {version.length() > 0} {try await File.readTextAsync(copied) == version}")
    }
    return Ok()
}

// Without a task: the end is seen by the length the system gives, or by a read of nothing where that length is wrong:
// a file of `/sys` says it is longer than it is, and one of `/proc` says 0.
Result<void, IoError> atOnce(read string folder) {
    for name in "small empty long".split(" ") {
        var path = Path.join(folder, name)
        print($"{name} at once: {(try File.readText(path)).length()} {(try File.readBytes(path)).length()}")
    }
    if File.exists("/proc/version") {
        print($"proc at once: {(try File.readText("/proc/version")).startsWith("Linux")}")
        var modes = "/sys/kernel/mm/transparent_hugepage/enabled"
        print($"sys at once: {!File.exists(modes) || (try File.readText(modes)).endsWith("\n")}")
    }
    return Ok()
}

Result<void, IoError> main(List<string> args) {
    try atOnce(args[0])
    return all(args[0].clone()).wait()
}
"#;
    let dir = work("whole_files_read_by_tasks");
    let mut said = Vec::new();
    for (mut command, way) in both_ways(&dir, &[("whole", SOURCE)]) {
        let files = dir.join("files");
        let _ = std::fs::remove_dir_all(&files);
        std::fs::create_dir_all(files.join("folder")).unwrap();
        std::fs::write(files.join("small"), "a few words\n").unwrap();
        std::fs::write(files.join("empty"), "").unwrap();
        std::fs::write(files.join("long"), "0123456789".repeat(100_000)).unwrap();
        let mut writers = Vec::new();
        for (name, script) in [("waits", "{ echo one; sleep 0.3; echo two; } > \"$0\""), ("later", "sleep 0.7; echo three > \"$0\"")] {
            let fifo = files.join(name);
            assert!(Command::new("mkfifo").arg(&fifo).status().unwrap().success());
            writers.push(Command::new("sh").arg("-c").arg(script).arg(&fifo).stdin(Stdio::null()).stderr(Stdio::piped()).spawn().unwrap());
        }
        // The first writer waits for a reader by the time the program begins.
        std::thread::sleep(std::time::Duration::from_millis(100));
        let (code, out, err) = ran(&command.arg(&files).stdin(Stdio::null()).finished());
        assert_eq!((code, err.as_str()), (0, ""), "{way}: {out}");
        for writer in writers {
            let ended = ended(writer, &format!("{way}: a writer of a pipe"), PROGRAM_LIMIT);
            assert!(ended.status.success(), "{way}: {}", text(&ended.stderr));
        }
        said.push(out.replace(&files.to_string_lossy().into_owned(), "{dir}"));
    }
    let mut want = "small at once: 12 12\nempty at once: 0 0\nlong at once: 1000000 1000000\n".to_string();
    if cfg!(target_os = "linux") {
        want.push_str("proc at once: true\nsys at once: true\n");
    }
    want.push_str("small: 12 a few words\nsmall: 12 bytes\nempty: 0 \nempty: 0 bytes\nlong: 1000000 long\nlong: 1000000 bytes\n\
        missing: {dir}/missing: not found\nmissing: {dir}/missing: not found\nfolder: {dir}/folder: is a folder\nfolder: {dir}/folder: is a folder\n\
        small beside it: 12\nwaits: one\ntwo\nlater: three\n");
    if cfg!(target_os = "linux") {
        want.push_str("proc: true true\n");
    }
    for out in said {
        assert_eq!(out, want);
    }
}

/// The trial of `hashsum` (choices 1854-1859): the SHA-256 of files from a pool of workers, built and
/// run interpreted and compiled, with one worker and with several: the lines of GNU's `sha256sum` in
/// the order of the files, a name with a `\` escaped (not on Windows, where it is a separator), a
/// missing file told and the others going on with the exit code 1, the input once and then at its end,
/// and an option not known (2).
#[test]
fn the_trial_of_hashsum() {
    if !has_compiler() {
        return;
    }
    let trials = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("trials");
    let dir = work("the_trial_of_hashsum");
    let source = trials.join("hashsum").join("sg").join("hashsum.sg").to_string_lossy().into_owned();
    let built = program(&dir, "hashsum").to_string_lossy().into_owned();
    assert_eq!(ran(&sg(&dir, &["build", &source, "--release", "-o", &built])), (0, String::new(), String::new()));
    write(&dir, "a", "a");
    write(&dir, "empty", "");
    let input = write(&dir, "input", "a");
    let (a, b, empty) = (
        "ca978112ca1bbdcafac231b39a23dc4da786eff8147c4e72b9807785afee48bb",
        "3e23e8160039594a33894f6564e1b1348bbd7a0088d42c4acb73eeaed59c009d",
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
    );
    let mut words = vec!["a", "missing", "empty", "-", "a", "-"];
    let mut want = format!("{a}  a\n{empty}  empty\n{a}  -\n{a}  a\n{empty}  -\n");
    if cfg!(unix) {
        write(&dir, "back\\slash", "b");
        words.insert(1, "back\\slash");
        want = format!("{a}  a\n\\{b}  back\\\\slash\n{empty}  empty\n{a}  -\n{a}  a\n{empty}  -\n");
    }
    for interpreted in [false, true] {
        for workers in ["1", "3"] {
            let mut command = match interpreted {
                true => {
                    let mut command = Command::new(env!("CARGO_BIN_EXE_sg"));
                    command.arg(&source);
                    command
                }
                false => Command::new(&built),
            };
            let out = command.args(["-j", workers]).args(&words).current_dir(&dir).stdin(std::fs::File::open(&input).unwrap()).finished();
            let (code, stdout, stderr) = ran(&out);
            assert_eq!((code, stdout.as_str()), (1, want.as_str()), "interpreted {interpreted}, -j {workers}");
            assert!(stderr.contains("missing"), "{stderr}");
        }
    }
    let out = Command::new(&built).args(["-x", "a"]).current_dir(&dir).stdin(Stdio::null()).finished();
    assert_eq!((out.status.code(), out.stdout.len()), (Some(2), 0));
}

/// The trial of `giftool` (choices 1874-1881), interpreted and compiled, on a GIF of eight frames with
/// every disposal, a transparent index in each, a loop count and a comment with NULs: `--info` is what
/// `gifsicle -I` writes of it; each option writes the same bytes interpreted and compiled; what it
/// writes, read and written again, is the same bytes; a GIF cut short ends with 1 and writes nothing;
/// an option not known ends with 2. `trials/giftool/tests/check.py` holds it to a model, picture by picture.
/// The interpreter of Lox (choices 1883-1894), compiled and interpreted, held to what clox writes for
/// the same program: a class with a superclass and `super`, a closure, numbers as `%g` writes them,
/// three thousand objects, and an error at run time with its trace; the REPL; a missing file and a
/// wrong use. The loop of choice 1894 (`--ip-local`) and the collector at every allocation
/// (`--stress-gc`) write the same. The book's tests and the comparison with clox itself are in
/// `trials/lox/tests` (`check.py`, `fuzz.py`).
#[test]
fn the_trial_of_lox() {
    if !has_compiler() {
        return;
    }
    let trials = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("trials");
    let dir = work("the_trial_of_lox");
    let source = trials.join("lox").join("sg").to_string_lossy().into_owned();
    let built = program(&dir, "lox").to_string_lossy().into_owned();
    assert_eq!(ran(&sg(&dir, &["build", &source, "--release", "-o", &built])), (0, String::new(), String::new()));
    let script = r#"class Shape {
  init(name) { this.name = name; }
  area() { return 0; }
  describe() { return this.name + " of area"; }
}
class Square < Shape {
  init(side) { super.init("square"); this.side = side; }
  area() { return this.side * this.side; }
}
fun counter() {
  var n = 0;
  fun next() { n = n + 1; return n; }
  return next;
}
var c = counter();
c();
var s = Square(1.5);
print s.describe();
print s.area();
print c() + 10;
print 1 / 3;
print 123456789;
print -0;
print "a" + "b" == "ab";
print Square;
print s;
print c;
var list = nil;
class Node { init(v, next) { this.v = v; this.next = next; } }
for (var i = 0; i < 3000; i = i + 1) { list = Node(i, list); }
var total = 0;
while (list != nil) { total = total + list.v; list = list.next; }
print total;
print nil + 1;
"#;
    std::fs::write(dir.join("script.lox"), script).unwrap();
    let output = "square of area\n2.25\n12\n0.333333\n1.23457e+08\n-0\ntrue\nSquare\nSquare instance\n<fn next>\n4.4985e+06\n";
    let error = "Operands must be two numbers or two strings.\n[line 34] in script\n";
    let run = |interpreted: bool, words: &[&str], input: Option<&str>| {
        let mut command = match interpreted {
            true => {
                let mut command = Command::new(env!("CARGO_BIN_EXE_sg"));
                command.arg(&source);
                command
            }
            false => Command::new(&built),
        };
        command.args(words).current_dir(&dir);
        match input {
            Some(input) => command.stdin(std::fs::File::open(dir.join(input)).unwrap()).finished(),
            None => command.stdin(Stdio::null()).finished(),
        }
    };
    std::fs::write(dir.join("repl.txt"), "var a = 1;\nprint a + 1;\nprint b;\nprint a;\nfun\n").unwrap();
    let repl = "repl.txt";
    for interpreted in [false, true] {
        let flags: &[&[&str]] = if interpreted { &[&[]] } else { &[&[], &["--ip-local"], &["--stress-gc"], &["--ip-local", "--stress-gc"]] };
        for flags in flags {
            let out = run(interpreted, &[flags, &["script.lox"][..]].concat(), None);
            assert_eq!(ran(&out), (70, output.to_string(), error.to_string()), "interpreted {interpreted}, {flags:?}");
        }
        let out = run(interpreted, &[], Some(repl));
        let said = "Undefined variable 'b'.\n[line 1] in script\n[line 2] Error at end: Expect function name.\n";
        assert_eq!(ran(&out), (0, "> > 2\n> > 1\n> > \n".to_string(), said.to_string()), "interpreted {interpreted}");
        let out = run(interpreted, &["missing.lox"], None);
        assert_eq!(ran(&out), (74, String::new(), "Could not open file \"missing.lox\".\n".to_string()), "interpreted {interpreted}");
        let out = run(interpreted, &["a.lox", "b.lox"], None);
        assert_eq!(ran(&out), (64, String::new(), "Usage: clox [path]\n".to_string()), "interpreted {interpreted}");
    }
}

#[test]
fn the_trial_of_giftool() {
    if !has_compiler() {
        return;
    }
    let trials = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("trials");
    let dir = work("the_trial_of_giftool");
    let source = trials.join("giftool").join("sg").join("giftool.sg").to_string_lossy().into_owned();
    let built = program(&dir, "giftool").to_string_lossy().into_owned();
    assert_eq!(ran(&sg(&dir, &["build", &source, "--release", "-o", &built])), (0, String::new(), String::new()));
    let sample = std::fs::read(trials.join("giftool").join("tests").join("sample.gif")).unwrap();
    std::fs::write(dir.join("sample.gif"), &sample).unwrap();
    std::fs::write(dir.join("cut.gif"), &sample[..sample.len() / 2]).unwrap();
    let info = "* sample.gif 8 images\n  logical screen 70x50\n  global color table [4]\n  background 0\n  loop count 3\n  \
                end comment \\000a\n  + image #0 30x20 transparent 0\n  + image #1 30x20 at 5,3 transparent 1\n    \
                disposal asis delay 0.07s\n  + image #2 30x20 at 10,6 transparent 2\n    disposal background delay 0.14s\n  \
                + image #3 30x20 at 15,9 transparent 3\n    disposal previous delay 0.21s\n  + image #4 30x20 at 20,12 \
                transparent 0\n    disposal previous delay 0.28s\n  + image #5 30x20 at 25,15 transparent 1\n    \
                disposal background delay 0.35s\n  + image #6 30x20 at 30,18 transparent 2\n    disposal asis delay \
                0.42s\n  + image #7 30x20 at 35,21 transparent 3\n    delay 0.49s\n";
    let run = |interpreted: bool, words: &[&str]| {
        let mut command = match interpreted {
            true => {
                let mut command = Command::new(env!("CARGO_BIN_EXE_sg"));
                command.arg(&source);
                command
            }
            false => Command::new(&built),
        };
        command.args(words).current_dir(&dir).stdin(Stdio::null()).finished()
    };
    let options: [&[&str]; 7] = [
        &[],
        &["--unoptimize"],
        &["-O2"],
        &["-O1", "--rotate-90"],
        &["--crop", "10,5+40x30", "--flip-horizontal"],
        &["--rotate-270"],
        &["--unoptimize", "--flip-vertical", "--rotate-180"],
    ];
    for interpreted in [false, true] {
        let out = run(interpreted, &["--info", "sample.gif"]);
        assert_eq!(ran(&out), (0, info.to_string(), String::new()), "interpreted {interpreted}");
        let out = run(interpreted, &["cut.gif"]);
        assert_eq!((out.status.code(), out.stdout.len()), (Some(1), 0), "interpreted {interpreted}");
        assert!(text(&out.stderr).contains("cut.gif"), "{}", text(&out.stderr));
        let out = run(interpreted, &["--sideways", "sample.gif"]);
        assert_eq!((out.status.code(), out.stdout.len()), (Some(2), 0), "interpreted {interpreted}");
    }
    for words in options {
        let compiled = run(false, &[words, &["sample.gif"]].concat());
        assert_eq!(compiled.status.code(), Some(0), "{words:?}: {}", text(&compiled.stderr));
        let interpreted = run(true, &[words, &["sample.gif"]].concat());
        assert!(interpreted.stdout == compiled.stdout, "{words:?}: interpreted and compiled differ");
        std::fs::write(dir.join("again.gif"), &compiled.stdout).unwrap();
        let again = run(false, &["again.gif"]);
        assert!(again.stdout == compiled.stdout, "{words:?}: written again, it changed");
    }
}

/// Compiled code counts what could end a wait, and panics when nothing is left (slice 193). A
/// wait that only something outside the program ends holds the count up, and the program goes
/// on when it comes, late: the input, read on a thread or the async way while a task waits on
/// a channel; a client of a server whose every task waits; a call of C that sleeps (Unix).
#[test]
fn waits_from_outside_are_counted() {
    use std::io::{BufRead, Write};
    let dir = work("waits_from_outside_are_counted");
    let relay = "void relay(Channel<string> inbox) {\n    print($\"relayed: {inbox.receive() ?? \"nothing\"}\")\n}\n";
    let relay_async = "async void relayAsync(Channel<string> inbox) {\n    print($\"relayed: {(await inbox.receiveAsync()) ?? \"nothing\"}\")\n}\n";
    write(&dir, "input.sg", &format!("{relay}\nvoid main() {{\n    var lines = Channel<string>(1)\n    var tx = lines.sender()\n    var t = Task.run(relay, lines)\n    var line = \"\"\n    _ = Stdin.readLine(ref line) ?? false\n    _ = tx.send(line)\n    t.wait()\n}}\n"));
    write(&dir, "input_async.sg", &format!("{relay_async}\nasync Result<void, IoError> main() {{\n    var lines = Channel<string>(1)\n    var tx = lines.sender()\n    var t = relayAsync(lines)\n    var line = \"\"\n    _ = try await Stdin.readLineAsync(ref line)\n    _ = await tx.sendAsync(line)\n    await t\n    return Ok()\n}}\n"));
    write(&dir, "client.sg", "async Result<void, IoError> served(TcpListener listener, Sender<string> tx) {\n    _ = try await listener.acceptAsync()\n    _ = await tx.sendAsync(\"a client came\")\n    return Ok()\n}\n\nasync Result<void, IoError> main() {\n    var listener = try TcpListener.bind(\"127.0.0.1:0\")\n    print($\"port {listener.port()}\")\n    _ = Stdout.flush()\n    var lines = Channel<string>(1)\n    var t = served(listener, lines.sender())\n    print((await lines.receiveAsync()) ?? \"nothing\")\n    try await t\n    return Ok()\n}\n");
    let mut stems = vec!["input", "input_async", "client"];
    if cfg!(unix) {
        write(&dir, "sleepy.sg", &format!("extern {{\n    int usleep(uint microseconds)\n}}\n\n{relay}\nvoid main() {{\n    var lines = Channel<string>(1)\n    var tx = lines.sender()\n    var t = Task.run(relay, lines)\n    _ = unsafe usleep(300000)\n    _ = tx.send(\"after the call of C\")\n    t.wait()\n}}\n"));
        stems.push("sleepy");
    }
    let late = std::time::Duration::from_millis(300);
    for stem in stems {
        let built = sg(&dir, &["build", &format!("{stem}.sg")]);
        assert_eq!(built.status.code(), Some(0), "{stem}: {}", text(&built.stderr));
        let mut child = Command::new(program(&dir, stem)).current_dir(&dir).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = std::io::BufReader::new(child.stdout.take().unwrap());
        let mut said = String::new();
        if stem == "client" {
            stdout.read_line(&mut said).unwrap();
            let port: u16 = said.trim().strip_prefix("port ").and_then(|port| port.parse().ok()).unwrap_or_else(|| panic!("{stem}: {said}"));
            std::thread::sleep(late);
            let _conn = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
            let mut rest = String::new();
            std::io::Read::read_to_string(&mut stdout, &mut rest).unwrap();
            said.push_str(&rest);
        } else {
            std::thread::sleep(late);
            // `sleepy` reads no input and may have ended by now: a write would find the pipe
            // closed.
            if stem != "sleepy" {
                stdin.write_all(b"a late line\n").unwrap();
            }
            drop(stdin);
            std::io::Read::read_to_string(&mut stdout, &mut said).unwrap();
        }
        let out = child.wait_with_output().unwrap();
        let errors = text(&out.stderr);
        assert_eq!(out.status.code(), Some(0), "{stem}: {said}{errors}");
        assert!(errors.is_empty(), "{stem}: {errors}");
        let want = match stem {
            "client" => "a client came\n",
            "sleepy" => "relayed: after the call of C\n",
            _ => "relayed: a late line\n",
        };
        assert!(said.ends_with(want), "{stem}: {said}");
    }
}

/// `sg help` prints the page of a word from `sg` itself (choice 2082), the line of a name with no page, the index
/// and the list of the pages; a name it does not know is an error, and so are two names.
#[test]
fn help_from_sg_itself() {
    let dir = work("help_from_sg_itself");
    let (code, out, err) = ran(&sg(&dir, &["help", "read"]));
    assert_eq!((code, err.as_str()), (0, ""));
    assert!(out.starts_with("NAME\n     read - lends a value to be looked at, not changed\n\nSYNOPSIS\n"), "{out}");
    assert!(out.contains("EXAMPLES\n") && out.contains("sg help ref") && !out.contains("(7)"), "{out}");
    // Any case, and a command without its `sg`.
    assert_eq!(ran(&sg(&dir, &["help", "list"])).1, ran(&sg(&dir, &["help", "List"])).1);
    let (code, out, _) = ran(&sg(&dir, &["help", "build"]));
    assert_eq!(code, 0);
    assert!(out.starts_with("NAME\n     sg build - ") && out.contains("\nSYNOPSIS\n") && out.contains("https://sg-lang.org/reference/sg-build.html"), "{out}");
    // A command by the name of its manual page, and by its name with `sg` (choice 2087); a word keeps its own name.
    assert_eq!(ran(&sg(&dir, &["help", "sg-build"])).1, out);
    assert_eq!(ran(&sg(&dir, &["help", "sg build"])).1, out);
    assert!(ran(&sg(&dir, &["help", "test"])).1.starts_with("NAME\n     test - "));
    assert!(ran(&sg(&dir, &["help", "sg-test"])).1.starts_with("NAME\n     sg test - "));
    let (code, out, _) = ran(&sg(&dir, &["help", "x ?? y"]));
    assert_eq!(code, 0);
    assert!(out.starts_with("NAME\n     x ?? y - "), "{out}");
    // A sign by its marks alone (choice 2086).
    assert_eq!(ran(&sg(&dir, &["help", "??"])), (0, out, String::new()));
    let (code, out, _) = ran(&sg(&dir, &["help", "index"]));
    assert_eq!(code, 0);
    assert!(out.starts_with("KEYWORDS\n     alias ") && out.contains("\nCOMMANDS\n") && out.contains("\n     read "), "{out}");
    assert!(out.lines().all(|line| line.chars().count() <= 78), "{out}");
    let (code, out, _) = ran(&sg(&dir, &["help"]));
    assert_eq!(code, 0);
    // The column of the lines is as wide as the longest word with a page, so it is not counted here.
    assert!(out.contains("THE WORDS WITH A PAGE\n") && out.lines().any(|l| l.starts_with("     read ") && l.trim_start_matches("     read").trim_start().starts_with("lends a value")), "{out}");
    assert_eq!(
        ran(&sg(&dir, &["help", "li"])),
        (2, String::new(), "error: SG has no name `li` that `sg help` knows; names that start like it: `List`, `ListenOptions`\n".into())
    );
    let (code, _, err) = ran(&sg(&dir, &["help", "nothing-like-it"]));
    assert_eq!(code, 2);
    assert!(err.contains("`sg help index` lists every name"), "{err}");
    let (code, _, err) = ran(&sg(&dir, &["help", "read", "ref"]));
    assert_eq!(code, 2);
    assert!(err.starts_with("usage: sg ") && err.contains("sg help [name | index | licenses]"), "{err}");
    // An empty name is told as one, not between empty backticks (choice 2238).
    for empty in ["", " "] {
        assert_eq!(
            ran(&sg(&dir, &["help", empty])),
            (2, String::new(), "error: `sg help` takes a name, and this one is empty; `sg help` alone lists the commands and the words with a page\n".into())
        );
    }
}

/// `sg help licenses` prints its page and then every licence whole (choice 4592), under any name the page has.
#[test]
fn help_prints_the_licences() {
    let dir = work("help_prints_the_licences");
    let (code, out, err) = ran(&sg(&dir, &["help", "licenses"]));
    assert_eq!((code, err.as_str()), (0, ""));
    let (page, texts) = out.split_once("\n== ").unwrap();
    assert!(page.starts_with("NAME\n     sg help licenses - ") && page.contains("\nSEE ALSO\n"), "{page}");
    for words in ["Copyright (c) 2026 Selçuk GÜRAL", "Daan Leijen", "Rich Felker", "Valentin Ochs", "UNICODE LICENSE V3", "Jean-loup Gailly", "HACL* Contributors", "All Rights Reserved.", "END OF TERMS AND CONDITIONS", "Thomas Pornin", "Andres Erbsen"] {
        assert!(texts.contains(words), "{words}");
    }
    for name in ["Licenses", "sg help licenses", "sg-help-licenses"] {
        assert_eq!(ran(&sg(&dir, &["help", name])).1, out, "{name}");
    }
}

/// `sg --version` says which `sg` this is (choice 4614), where `--help` of `sg` itself may stand: after a program the
/// word is the program's own, and a command has no version of its own.
#[test]
fn sg_says_its_version() {
    let dir = work("sg_says_its_version");
    let said = (0, format!("sg {}\n", env!("CARGO_PKG_VERSION")), String::new());
    for words in [&["--version"][..], &["-L", ".", "--version"][..], &["-L.", "--version"][..]] {
        assert_eq!(ran(&sg(&dir, words)), said, "{words:?}");
    }
    std::fs::write(dir.join("main.sg"), "void main(List<string> args) {\n    print(args)\n}\n").unwrap();
    assert_eq!(ran(&sg(&dir, &["main.sg", "--version"])), (0, "[\"--version\"]\n".into(), String::new()));
    for words in [&["build", "main.sg", "--version"][..], &["test", "--version"][..]] {
        let (code, out, err) = ran(&sg(&dir, words));
        assert_eq!((code, out.as_str()), (2, ""), "{words:?}");
        assert!(err.contains("\n       sg --version  "), "{words:?}: {err}");
    }
}

/// `sg --help` and `sg <command> --help` (or `-h`) print the page of the command (choice 2088), as `sg help` does;
/// `--help` after `--` is the C compiler's, and after a program the program's own.
#[test]
fn every_command_answers_help() {
    let dir = work("every_command_answers_help");
    for (words, page) in [
        (&["--help"][..], "sg"),
        (&["-h"][..], "sg"),
        (&["-L", ".", "--help"][..], "sg"),
        (&["test", "--help"][..], "sg-test"),
        (&["build", "main.sg", "--release", "-h"][..], "sg-build"),
        (&["emit-c", "--help"][..], "sg-emit-c"),
        (&["lsp", "--help"][..], "sg-lsp"),
        (&["fmt", "--check", "-h"][..], "sg-fmt"),
        (&["help", "--help"][..], "sg-help"),
        (&["add", "--help"][..], "sg-add"),
        (&["lock", "-h"][..], "sg-add"),
    ] {
        let (code, out, err) = ran(&sg(&dir, words));
        assert_eq!((code, err.as_str()), (0, ""), "{words:?}");
        assert_eq!(out, ran(&sg(&dir, &["help", page])).1, "{words:?}");
        assert!(out.starts_with("NAME\n     sg"), "{words:?}: {out}");
    }
    std::fs::write(dir.join("main.sg"), "void main(List<string> args) {\n    print(args)\n}\n").unwrap();
    assert_eq!(ran(&sg(&dir, &["main.sg", "--help"])), (0, "[\"--help\"]\n".into(), String::new()));
    // After `--` the word is C's: `emit-c` takes no flags of C, so this is the usage, not the page.
    let (code, out, err) = ran(&sg(&dir, &["emit-c", "main.sg", "--", "-h"]));
    assert_eq!((code, out.as_str()), (2, ""));
    assert!(err.starts_with("usage: sg "), "{err}");
}

/// What a build writes never replaces a source (choice 2089): the program's own file, a file of SG or of C, or a
/// header `sg build` did not write is refused before anything is compiled; a program or a header the last build
/// wrote is written again.
#[test]
fn a_build_never_writes_over_a_source() {
    let dir = work("a_build_never_writes_over_a_source");
    let program = "void main() {\n    print(\"hi\")\n}\n";
    std::fs::write(dir.join("self.sg"), program).unwrap();
    std::fs::write(dir.join("other.sg"), program).unwrap();
    std::fs::write(dir.join("glue.c"), "int glue(void) { return 1; }\n").unwrap();
    for (out, what) in [("self.sg", "the program itself"), ("other.sg", "a file of SG"), ("glue.c", "a file of C")] {
        let (code, said, err) = ran(&sg(&dir, &["build", "self.sg", "-o", out]));
        assert_eq!((code, said.as_str()), (2, ""), "{out}");
        assert_eq!(err, format!("error: cannot write {out}: it is {what}, which the build would replace; name the output with -o\n"));
    }
    assert_eq!(std::fs::read_to_string(dir.join("self.sg")).unwrap(), program);
    assert_eq!(std::fs::read_to_string(dir.join("glue.c")).unwrap(), "int glue(void) { return 1; }\n");
    // A library writes its header beside it: one of the program's own is kept.
    std::fs::create_dir_all(dir.join("one")).unwrap();
    std::fs::write(dir.join("one/main.sg"), "export int one() {\n    return 1\n}\n").unwrap();
    std::fs::write(dir.join("one.h"), "// mine\n").unwrap();
    let (code, _, err) = ran(&sg(&dir, &["build", "one", "--library", "-o", "libone.a"]));
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("cannot write one.h: it is a header that `sg build` did not write"), "{err}");
    std::fs::remove_file(dir.join("one.h")).unwrap();
    for _ in 0..2 {
        let (code, _, err) = ran(&sg(&dir, &["build", "one", "--library", "-o", "libone.a"]));
        assert_eq!(code, 0, "{err}");
    }
    for _ in 0..2 {
        let (code, _, err) = ran(&sg(&dir, &["build", "self.sg", "-o", "hello"]));
        assert_eq!(code, 0, "{err}");
    }
}

/// What a build writes is never written through a link (choice 2605): a link at the name of the program, of a
/// library's header or of macOS's `x.dSYM`, or in that folder, is refused before anything is compiled, whether
/// it points at a file or at nothing yet, and what it points at is left as it was. A name that is not plain is
/// shown in the header's comment with `_` for what is not, and quoted in the command a build prints.
#[cfg(unix)]
#[test]
fn a_build_never_writes_through_a_link() {
    use std::os::unix::fs::symlink;
    let dir = work("a_build_never_writes_through_a_link");
    let outside = dir.join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(dir.join("main.sg"), "void main() {\n    print(\"hi\")\n}\n").unwrap();
    let name = "calc$(touch made) a*b";
    std::fs::create_dir_all(dir.join(name)).unwrap();
    std::fs::write(dir.join(name).join("calc.sg"), "export int add(int a, int b) {\n    return a + b\n}\n").unwrap();
    std::fs::write(outside.join("kept"), "kept\n").unwrap();
    let refused = |words: &[&str], link: &str| {
        let (code, said, err) = ran(&sg(&dir, words));
        assert_eq!((code, said.as_str()), (2, ""), "{words:?}");
        assert_eq!(err, format!("error: cannot write {link}: it is a link, which the build would write through; take it away, or name the output with -o\n"), "{words:?}");
    };
    // At the name of the header, pointing at nothing yet and at a file.
    let header = format!("{name}.h");
    for target in ["outside/new", "outside/kept"] {
        symlink(dir.join(target), dir.join(&header)).unwrap();
        refused(&["build", name, "--library"], &header);
        refused(&["build", name, "--shared"], &header);
        std::fs::remove_file(dir.join(&header)).unwrap();
    }
    // At the name of the program, from the default name and from -o.
    for out in ["main", "hello"] {
        symlink(dir.join("outside/new"), dir.join(out)).unwrap();
        let words: &[&str] = if out == "main" { &["build", "main.sg"] } else { &["build", "main.sg", "-o", "hello"] };
        refused(words, out);
        std::fs::remove_file(dir.join(out)).unwrap();
    }
    assert!(!dir.join("outside/new").exists());
    assert_eq!(std::fs::read_to_string(outside.join("kept")).unwrap(), "kept\n");
    // What a debugger reads, beside a debug build on macOS: the folder a link, or a link in it.
    if cfg!(target_os = "macos") {
        symlink(&outside, dir.join("main.dSYM")).unwrap();
        refused(&["build", "main.sg"], "main.dSYM");
        std::fs::remove_file(dir.join("main.dSYM")).unwrap();
        std::fs::create_dir_all(dir.join("main.dSYM/Contents")).unwrap();
        symlink(&outside, dir.join("main.dSYM/Contents/Resources")).unwrap();
        let (code, _, err) = ran(&sg(&dir, &["build", "main.sg"]));
        assert_eq!(code, 2);
        assert_eq!(err, "error: cannot write main.dSYM: main.dSYM/Contents/Resources, in it, is a link, which the build would write through; take it away, or name the output with -o\n");
        // A release build writes none.
        let (code, _, err) = ran(&sg(&dir, &["build", "main.sg", "--release"]));
        assert_eq!(code, 0, "{err}");
        std::fs::remove_dir_all(dir.join("main.dSYM")).unwrap();
    }
    assert_eq!(std::fs::read_dir(&outside).unwrap().count(), 1);
    // The name as the header's comment and the printed command have it.
    let (code, said, err) = ran(&sg(&dir, &["build", name, "--library"]));
    assert_eq!((code, err.as_str()), (0, ""));
    assert_eq!(said, format!("built lib{name}.a and {name}.h; a program links it with `'lib{name}.a' -lm -pthread`\n"));
    let text = std::fs::read_to_string(dir.join(&header)).unwrap();
    assert!(text.starts_with("/* calc__touch_made__a_b.h: the functions of the library calc__touch_made__a_b, written in SG"), "{text}");
    let (code, said, err) = ran(&sg(&dir, &["build", name, "--shared"]));
    assert_eq!((code, err.as_str()), (0, ""));
    assert!(said.ends_with(&format!("a program links it with `-L. '-l{name}'`\n")), "{said}");
    assert!(!dir.join("made").exists());
}

/// Every page of a word on the site is a page of `sg help`, with the line its Markdown gives it: the files of
/// `src/help/` were made from the words as they are (`npm run build` in `website/plain` makes them again).
#[test]
fn help_has_every_page_of_the_site() {
    let dir = work("help_has_every_page_of_the_site");
    let words = Path::new(env!("CARGO_MANIFEST_DIR")).join("../website/words");
    let mut count = 0;
    for entry in std::fs::read_dir(&words).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "md") {
            continue;
        }
        let source = std::fs::read_to_string(&path).unwrap();
        let field = |key: &str| source.lines().find_map(|l| l.strip_prefix(&format!("{key}: "))).unwrap().trim().to_string();
        let (name, summary) = (field("name"), field("summary"));
        let summary = summary.strip_suffix('.').unwrap_or(&summary);
        let mut chars = summary.chars();
        let first = chars.next().unwrap();
        // A small first letter where the first word is an ordinary one, never in a name such as `CommandLine`.
        let rest = chars.as_str();
        let word_ends = rest.trim_start_matches(|c: char| c.is_ascii_lowercase());
        let ordinary = first.is_ascii_uppercase() && word_ends.chars().next().is_none_or(|c| !c.is_alphabetic() && c != '<');
        let line = if ordinary { format!("{}{}", first.to_lowercase(), rest) } else { summary.to_string() };
        let stem = path.file_stem().unwrap().to_str().unwrap();
        let (code, out, err) = ran(&sg(&dir, &["help", stem]));
        assert_eq!((code, err.as_str()), (0, ""), "{stem}");
        let head: String = out.lines().skip(1).take_while(|l| !l.is_empty()).map(str::trim).collect::<Vec<_>>().join(" ");
        assert_eq!(head, format!("{name} - {line}"), "{stem}: src/help/{stem}.txt is older than its page; run `npm run build` in website/plain");
        // The pages it names fit the width of a terminal, though `sg help x` is longer than `sg-x(7)`.
        let see: Vec<&str> = out.lines().skip_while(|l| *l != "SEE ALSO").skip(1).take_while(|l| !l.is_empty()).collect();
        assert!(!see.is_empty() && see.iter().all(|l| l.chars().count() <= 78), "{stem}: {see:?}");
        count += 1;
    }
    assert!(count >= 9, "{count}");
}

/// What the network of the machine decides about datagrams (choices 2317, 2324-2326), run by
/// `tests/std/net/environment/check.sg` interpreted and compiled, each check on the
/// machines where it can be seen; one that cannot is said, with why, on the standard error.
#[test]
fn datagrams_on_this_machine() {
    let env = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/std/net/environment");
    let check = env.join("check.sg").to_string_lossy().into_owned();
    let dir = work("datagrams_on_this_machine");
    let built = has_compiler().then(|| {
        let out = program(&dir, "check").to_string_lossy().into_owned();
        assert_eq!(ran(&sg(&dir, &["build", &check, "-o", &out])), (0, String::new(), String::new()));
        out
    });
    let run = |words: &[&str], expected: &str| {
        let words_of = [&[check.as_str()][..], words].concat();
        assert_eq!(ran(&sg(&dir, &words_of)), (0, expected.to_string(), String::new()), "interpreted: {words:?}");
        if let Some(out) = &built {
            let compiled = Command::new(out).args(words).current_dir(&dir).stdin(Stdio::null()).finished();
            assert_eq!(ran(&compiled), (0, expected.to_string(), String::new()), "compiled: {words:?}");
        }
    };
    // Linux in a container of no network (`--network none`) has only its loopback, which has no
    // route to 255.255.255.255, no group of the network and no link-local address.
    let routed = !cfg!(target_os = "linux") || std::fs::read_to_string("/proc/net/route").is_ok_and(|table| table.lines().skip(1).any(|line| line.split_whitespace().nth(1) == Some("00000000")));
    if cfg!(target_os = "macos") {
        eprintln!("datagrams: broadcast not checked: macOS sends to 255.255.255.255 only through a socket bound to one interface, and refuses a program the permission of the local network was not given (EHOSTUNREACH, a C program too)");
    } else if !routed {
        eprintln!("datagrams: broadcast not checked: this machine has no route but its loopback");
    } else {
        run(&["broadcast"], "without broadcast: permission denied\nsent with broadcast\n");
    }
    let both = "the first got to the group\nthe second got to the group\n";
    if cfg!(target_os = "macos") {
        // The loopback, which macOS sends a group to without the permission of the local network.
        run(&["multicast", "lo0", "loop"], &format!("{both}with the loop off: cancelled\n"));
    } else if cfg!(windows) {
        eprintln!("datagrams: `setLoop(false)` not checked on Windows, where `IP_MULTICAST_LOOP` is read on the side that receives");
        run(&["multicast", "-", "noloop"], both);
    } else if routed {
        run(&["multicast", "-", "loop"], &format!("{both}with the loop off: cancelled\n"));
    } else {
        eprintln!("datagrams: multicast through the loopback, without `setLoop(false)`: what Linux sends through `lo` comes back whatever the loop says");
        run(&["multicast", "lo", "noloop"], both);
    }
    let link_local = link_local_address();
    match &link_local {
        Some(host) => run(&["linklocal", host], "bound with a zone: true\nit came from the zone: true, from the sender: true\nthe answer came back: pong\n"),
        None if cfg!(target_os = "macos") => eprintln!("datagrams: link-local not checked: macOS does not hand a datagram to fe80::1%lo0 back, and refuses those of other interfaces to a program the permission of the local network was not given"),
        None => eprintln!("datagrams: link-local not checked: this machine has no link-local address but on its loopback"),
    }
}

/// A link-local address of this machine with its zone (`fe80::1c2:3%eth0`), of an interface that is
/// not the loopback: from `/proc/net/if_inet6` on Linux, from PowerShell on Windows.
fn link_local_address() -> Option<String> {
    if cfg!(target_os = "linux") {
        let table = std::fs::read_to_string("/proc/net/if_inet6").ok()?;
        return table.lines().find_map(|line| {
            let words: Vec<&str> = line.split_whitespace().collect();
            let (hex, name) = (*words.first()?, *words.last()?);
            if !hex.starts_with("fe80") || name == "lo" || hex.len() != 32 {
                return None;
            }
            let groups: Vec<String> = (0..8).map(|at| format!("{:x}", u16::from_str_radix(&hex[at * 4..at * 4 + 4], 16).unwrap_or(0))).collect();
            Some(format!("{}%{name}", groups.join(":")))
        });
    }
    if cfg!(windows) {
        let found = Command::new("powershell")
            .args(["-NoProfile", "-Command", "(Get-NetIPAddress -AddressFamily IPv6 | Where-Object { $_.IPAddress -like 'fe80*' -and $_.InterfaceAlias -notlike '*Loopback*' } | Select-Object -First 1).IPAddress"])
            .stdin(Stdio::null())
            .finished();
        let host = text(&found.stdout).trim().to_string();
        return (host.starts_with("fe80") && host.contains('%')).then_some(host);
    }
    None
}

/// `sg fmt` with what it is given on its input, the cache in `dir/cache`, where the note of
/// `removeUnusedUses` was given already.
fn sg_fed(dir: &Path, words: &[&str], input: &str) -> Output {
    use std::io::Write;
    let cache = told_cache(dir);
    let mut child = Command::new(env!("CARGO_BIN_EXE_sg")).args(words).env("SG_CACHE", cache).current_dir(dir).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let mut feed = child.stdin.take().unwrap();
    let input = input.to_string();
    let writer = std::thread::spawn(move || {
        let _ = feed.write_all(input.as_bytes());
    });
    let out = child.wait_with_output().unwrap();
    writer.join().unwrap();
    out
}

/// A folder of the cache in which the note of `removeUnusedUses` was given already (2469).
fn told_cache(dir: &Path) -> PathBuf {
    let cache = dir.join("cache");
    std::fs::create_dir_all(&cache).unwrap();
    std::fs::write(cache.join("fmt-told-unused-uses"), "").unwrap();
    cache
}

/// `sg` with these words in `dir`, the folder of the cache `cache`.
fn sg_cached(dir: &Path, cache: &Path, words: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_sg")).args(words).env("SG_CACHE", cache).current_dir(dir).stdin(Stdio::null()).finished()
}

/// `sg fmt` (choices 2432, 2459, 2460): writes only what changes and names it; `--check` writes
/// nothing and fails when something would change; a file that does not parse is told with its
/// place and left as it was while the others are written; folders are gone through but for
/// hidden ones, `target` and links; a file keeps its permissions.
#[test]
fn fmt_writes_what_changes_and_checks() {
    let dir = work("fmt_writes_what_changes_and_checks");
    let messy = "void main(){\n  var x=1+2\n    print( x )\n}\n";
    let tidy = "void main() {\n    var x = 1 + 2\n    print(x)\n}\n";
    write(&dir, "a.sg", messy);
    write(&dir, "b.sg", tidy);
    std::fs::create_dir_all(dir.join("inner")).unwrap();
    write(&dir, "inner/c.sg", messy);
    for skipped in [".hidden", "target"] {
        std::fs::create_dir_all(dir.join(skipped)).unwrap();
        write(&dir, &format!("{skipped}/d.sg"), messy);
    }
    write(&dir, "notes.txt", messy);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir.join("a.sg"), std::fs::Permissions::from_mode(0o640)).unwrap();
        std::os::unix::fs::symlink(dir.join("inner"), dir.join("link")).unwrap();
    }
    let (code, out, err) = ran(&sg(&dir, &["fmt", "--check"]));
    assert_eq!((code, err.as_str()), (1, ""));
    let named: Vec<&str> = out.lines().collect();
    assert_eq!(named.len(), 2, "{out}");
    assert!(named[0].ends_with("a.sg") && named[1].ends_with("c.sg"), "{out}");
    assert_eq!(std::fs::read_to_string(dir.join("a.sg")).unwrap(), messy);
    let (code, out, err) = ran(&sg(&dir, &["fmt"]));
    assert_eq!((code, out.lines().count(), err.as_str()), (0, 2, ""), "{out}");
    for file in ["a.sg", "b.sg", "inner/c.sg"] {
        assert_eq!(std::fs::read_to_string(dir.join(file)).unwrap(), tidy, "{file}");
    }
    for file in [".hidden/d.sg", "target/d.sg", "notes.txt"] {
        assert_eq!(std::fs::read_to_string(dir.join(file)).unwrap(), messy, "{file}");
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(dir.join("a.sg")).unwrap().permissions().mode() & 0o777, 0o640);
    }
    // Nothing is left beside the files it wrote.
    let left: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned()).filter(|name| name.ends_with(".fmt")).collect();
    assert!(left.is_empty(), "{left:?}");
    assert_eq!(ran(&sg(&dir, &["fmt", "--check", "."])), (0, String::new(), String::new()));
    // A file that does not parse: told with its place, left as it was; the others are written.
    let broken = "void main() {\n    print(\n}\n";
    write(&dir, "broken.sg", broken);
    write(&dir, "e.sg", messy);
    let (code, out, err) = ran(&sg(&dir, &["fmt", "broken.sg", "e.sg"]));
    assert_eq!(code, 1);
    assert_eq!(out, "e.sg\n");
    assert!(err.starts_with("error: ") && err.contains("--> broken.sg:"), "{err}");
    assert_eq!(std::fs::read_to_string(dir.join("broken.sg")).unwrap(), broken);
    assert_eq!(std::fs::read_to_string(dir.join("e.sg")).unwrap(), tidy);
    // What is not there, and words it does not take.
    let (code, _, err) = ran(&sg(&dir, &["fmt", "missing.sg"]));
    assert_eq!((code, err.as_str()), (1, "error: missing.sg is not there\n"));
    for words in [&["fmt", "--fast"][..], &["fmt", "--check", "--check"], &["fmt", "-", "a.sg"], &["fmt", "--init", "a.sg"], &["fmt", "--stdin-path", "a.sg"], &["fmt", "--settings"]] {
        let (code, out, err) = ran(&sg(&dir, words));
        assert_eq!((code, out.as_str()), (2, ""), "{words:?}");
        assert!(err.starts_with("usage: sg fmt"), "{words:?}: {err}");
    }
}

/// What `sg fmt` tells into a pipe whose reader is gone ends it by `SIGPIPE`, as the tool's other
/// lines end it (1399, 1604): `println!` and `eprintln!` ended it with 101, a Rust panic. A file
/// is written before its name is told, so a file named is a file written.
#[cfg(unix)]
#[test]
fn fmt_into_an_output_closed_early() {
    use std::os::unix::process::ExitStatusExt;
    let dir = work("fmt_into_an_output_closed_early");
    let messy = "void main(){\n  var x=1+2\n    print( x )\n}\n";
    let tidy = "void main() {\n    var x = 1 + 2\n    print(x)\n}\n";
    let misnamed = "int read_line() {\n    return 1\n}\n\nvoid main() {\n    print(read_line())\n}\n";
    write(&dir, "a.sg", messy);
    write(&dir, "b.sg", misnamed);
    // The output (or the standard error) is a pipe whose reader is gone before the tool starts.
    let ended = |words: &[&str], error_closed: bool| {
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        let mut command = Command::new(env!("CARGO_BIN_EXE_sg"));
        command.args(words).current_dir(&dir).stdin(Stdio::null());
        let out = match error_closed {
            true => command.stdout(Stdio::piped()).stderr(writer).output().unwrap(),
            false => command.stdout(writer).stderr(Stdio::piped()).output().unwrap(),
        };
        let shown = text(if error_closed { &out.stdout } else { &out.stderr });
        (shown, out.status.code(), out.status.signal())
    };
    let by_the_signal = (String::new(), None, Some(13));
    assert_eq!(ended(&["fmt", "--settings-used", "a.sg"], false), by_the_signal);
    assert_eq!(ended(&["fmt", "a.sg"], false), by_the_signal);
    assert_eq!(std::fs::read_to_string(dir.join("a.sg")).unwrap(), tidy);
    assert_eq!(ended(&["fmt", "--check", "b.sg"], true), by_the_signal);
    assert_eq!(ended(&["fmt", "--init"], false), by_the_signal);
    assert!(dir.join("sg.format").exists());
}

/// The naming rule (choices 2470-2475): `sg fmt` tells of each name written against it, with its
/// place and the name the rule writes, and never renames; `--check` fails for it, `sg fmt` alone
/// still lays the files out and ends well. The names of an `extern` block and of an exported
/// function are C's.
#[test]
fn fmt_tells_of_names_against_the_rule() {
    let dir = work("fmt_tells_of_names_against_the_rule");
    let text = "extern {\n    int abs_value(int some_value)\n}\n\nconst int MAX_SIZE = 4\n\nexport int compare_both(int left_one, int right) {\n    return 0\n}\n\nint read_line(int _) {\n    var IOError = MAX_SIZE\n    return IOError\n}\n\nvoid main() {\n    print(read_line(1))\n}\n";
    write(&dir, "main.sg", text);
    let told = "main.sg:5:11: the const `MAX_SIZE` is named `MaxSize` (PascalCase)\nmain.sg:7:29: the parameter `left_one` is named `leftOne` (camelCase)\nmain.sg:11:5: the function `read_line` is named `readLine` (camelCase)\nmain.sg:12:9: the variable `IOError` is named `ioError` (camelCase)\n";
    assert_eq!(ran(&sg(&dir, &["fmt", "--check"])), (1, String::new(), told.to_string()));
    assert_eq!(ran(&sg(&dir, &["fmt"])), (0, String::new(), told.to_string()));
    assert_eq!(std::fs::read_to_string(dir.join("main.sg")).unwrap(), text);
    // A file laid out anew: the places are those of the text written.
    write(&dir, "main.sg", "int read_line() {\n        return 1\n}\n\nvoid main() {\n  print(read_line())\n}\n");
    assert_eq!(ran(&sg(&dir, &["fmt", "main.sg"])), (0, "main.sg\n".to_string(), "main.sg:1:5: the function `read_line` is named `readLine` (camelCase)\n".to_string()));
    let (code, out, err) = ran(&sg(&dir, &["fmt", "--check", "main.sg"]));
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(err.contains("`readLine`"), "{err}");
    // Names that keep the rule: nothing is said.
    write(&dir, "main.sg", "struct Point {\n    int x\n}\n\nint readLine() {\n    var _ = 1\n    return 1\n}\n\nvoid main() {\n    print(readLine())\n}\n");
    assert_eq!(ran(&sg(&dir, &["fmt", "--check"])), (0, String::new(), String::new()));
}

/// `sg fmt -` (2459): the input written to the output; `--stdin-path` says where the text would
/// be, for the `sg.format` above it and the `use` lines that bring nothing. CRLF lines come out
/// as `lineEnd` says, and a text between three quotes keeps its value as its line moves.
#[test]
fn fmt_reads_its_input_as_an_editor_gives_it() {
    let dir = work("fmt_reads_its_input_as_an_editor_gives_it");
    let messy = "void main(){\r\n        var text = \"\"\"\r\n            one\r\n              two\r\n            \"\"\"\r\n  print(text)\r\n}\r\n";
    let (code, out, err) = ran(&sg_fed(&dir, &["fmt", "-"], messy));
    assert_eq!((code, err.as_str()), (0, ""));
    assert_eq!(out, "void main() {\n    var text = \"\"\"\n        one\n          two\n        \"\"\"\n    print(text)\n}\n");
    // The value is the same: the program prints the same lines.
    write(&dir, "before.sg", messy);
    write(&dir, "after.sg", &out);
    assert_eq!(ran(&sg(&dir, &["before.sg"])).1, ran(&sg(&dir, &["after.sg"])).1);
    std::fs::create_dir_all(dir.join("app/tools")).unwrap();
    write(&dir, "app/sg.format", "lineEnd crlf\nindent 2\nremoveUnusedUses yes\n");
    write(&dir, "app/tools/tools.sg", "public int twice(int x) {\n  return x * 2\n}\n");
    write(&dir, "app/main.sg", "");
    let main = "use tools\nuse missing_but_unchecked\n\nvoid main() {\n    print(1)\n}\n";
    // `use` of a module that is not there: the program has an error, so no `use` goes.
    let (code, out, _) = ran(&sg_fed(&dir, &["fmt", "--stdin-path", "app/main.sg", "-"], main));
    assert_eq!(code, 0);
    assert_eq!(out, "use missing_but_unchecked\r\nuse tools\r\n\r\nvoid main() {\r\n  print(1)\r\n}\r\n");
    let main = "use tools\n\nvoid main() {\n    print(1)\n}\n";
    let (code, out, err) = ran(&sg_fed(&dir, &["fmt", "--stdin-path", "app/main.sg", "-"], main));
    assert_eq!((code, err.as_str()), (0, ""));
    assert_eq!(out, "void main() {\r\n  print(1)\r\n}\r\n");
    // `--settings` names the file of settings; without a path, no `use` is taken away.
    write(&dir, "tabs.format", "indent tabs\n");
    let (code, out, _) = ran(&sg_fed(&dir, &["fmt", "--settings", "tabs.format", "-"], main));
    assert_eq!((code, out.as_str()), (0, "use tools\n\nvoid main() {\n\tprint(1)\n}\n"));
    // What does not parse: nothing on the output.
    let (code, out, err) = ran(&sg_fed(&dir, &["fmt", "-"], "void main() {\n    print(\n}\n"));
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(err.contains("--> <input>:"), "{err}");
}

/// `sg.format` (2452, 2452a, 2452b, 2599): the nearest above a file, not above a folder with an
/// `sg.project`; a line that cannot be taken is a warning with its line and keeps the default,
/// the other lines are taken; `--init` writes every setting at its default, and
/// `--settings-used` says where each comes from.
#[test]
fn fmt_takes_what_sg_format_says() {
    let dir = work("fmt_takes_what_sg_format_says");
    write(&dir, "sg.format", "indent 2\nIndent 3\nblankLines 2\nblankLines 0\nspaceAroundOperators maybe\ncommentGap\nfoo yes\n");
    let messy = "void main() {\n    var x = 1+2  // three\n    var yy = 4 // four\n\n\n\n    print(x)\n}\n";
    write(&dir, "a.sg", messy);
    std::fs::create_dir_all(dir.join("package")).unwrap();
    write(&dir, "package/sg.project", "package example.org/package\n");
    write(&dir, "package/p.sg", messy);
    let (code, out, err) = ran(&sg(&dir, &["fmt"]));
    assert_eq!(code, 0, "{err}");
    assert_eq!(out.lines().count(), 2);
    // The file is named from the current folder.
    let warned: Vec<String> = err.lines().map(String::from).collect();
    assert_eq!(warned.len(), 5, "{err}");
    assert_eq!(warned[0], "warning: sg.format:2: there is no setting `Indent`: it is written `indent`");
    assert_eq!(warned[1], "warning: sg.format:4: `blankLines` is set on line 3 already; this line is left out");
    assert!(warned[2].contains(":5: `maybe` is not a value of `spaceAroundOperators`"), "{err}");
    assert!(warned[3].contains(":6: `commentGap` needs a value"), "{err}");
    assert!(warned[4].contains(":7: there is no setting `foo`; the settings are `indent`, "), "{err}");
    assert_eq!(std::fs::read_to_string(dir.join("a.sg")).unwrap(), "void main() {\n  var x = 1 + 2  // three\n  var yy = 4     // four\n\n\n  print(x)\n}\n");
    // The package keeps the layout of no `sg.format`: the defaults.
    assert_eq!(std::fs::read_to_string(dir.join("package/p.sg")).unwrap(), "void main() {\n    var x = 1 + 2  // three\n    var yy = 4     // four\n\n    print(x)\n}\n");
    let (code, out, _) = ran(&sg(&dir, &["fmt", "--settings-used", "a.sg"]));
    assert_eq!(code, 0);
    assert!(out.lines().any(|line| line.starts_with("indent ") && line.contains(" 2 ") && line.ends_with("  sg.format:1")), "{out}");
    assert!(out.lines().any(|line| line.starts_with("blankLines ") && line.ends_with("sg.format:3")), "{out}");
    assert!(out.lines().any(|line| line.starts_with("spaceAroundOperators ") && line.contains("yes") && line.ends_with("default")), "{out}");
    assert_eq!(out.lines().count(), 13);
    // `--init` writes the defaults, which are the layout of no file at all.
    let fresh = dir.join("fresh");
    std::fs::create_dir_all(&fresh).unwrap();
    assert_eq!(ran(&sg(&fresh, &["fmt", "--init"])), (0, "wrote sg.format\n".into(), String::new()));
    let (code, _, err) = ran(&sg(&fresh, &["fmt", "--init"]));
    assert_eq!((code, err.as_str()), (1, "error: there is an `sg.format` here already\n"));
    write(&fresh, "a.sg", messy);
    assert_eq!(ran(&sg(&fresh, &["fmt", "a.sg"])).2, "");
    assert_eq!(std::fs::read_to_string(fresh.join("a.sg")).unwrap(), std::fs::read_to_string(dir.join("package/p.sg")).unwrap());
    let (_, out, _) = ran(&sg(&fresh, &["fmt", "--settings-used", "a.sg"]));
    assert!(out.lines().all(|line| !line.ends_with("default")), "{out}");
    // A file that is not UTF-8 gives the defaults and says so.
    let odd = dir.join("odd");
    std::fs::create_dir_all(&odd).unwrap();
    std::fs::write(odd.join("sg.format"), [0xff, 0xfe]).unwrap();
    write(&odd, "a.sg", messy);
    let (code, _, err) = ran(&sg(&odd, &["fmt", "a.sg"]));
    assert_eq!(code, 0);
    assert!(err.contains("sg.format: it is not UTF-8; the defaults are taken"), "{err}");
    // One larger than 64 KB gives the defaults too, and `--settings-used` shows them, not the
    // values it holds (2599).
    let large = dir.join("large");
    std::fs::create_dir_all(&large).unwrap();
    write(&large, "sg.format", &format!("indent 8\n// {}\n", "x".repeat(70_000)));
    write(&large, "a.sg", messy);
    let (code, out, err) = ran(&sg(&large, &["fmt", "--settings-used", "a.sg"]));
    assert_eq!(code, 0);
    assert!(err.contains("sg.format: it has more than the 64 KB an `sg.format` may have; the defaults are taken"), "{err}");
    assert!(out.lines().all(|line| line.ends_with("default")), "{out}");
    assert!(out.lines().any(|line| line.starts_with("indent ") && line.contains(" 4 ")), "{out}");
}

/// `removeUnusedUses` (2464, 2468, 2469): off unless `sg.format` asks; then a `use` that brings
/// nothing goes when the program checks, one a test of a module needs stays, and none goes while
/// the program has an error. That it checks each program is said once on the machine.
#[test]
fn fmt_takes_away_a_use_that_brings_nothing() {
    let dir = work("fmt_takes_away_a_use_that_brings_nothing");
    let cache = dir.join("cache");
    for module in ["tools", "other", "third"] {
        std::fs::create_dir_all(dir.join(module)).unwrap();
        write(&dir, &format!("{module}/{module}.sg"), &format!("public int {module}One(int x) {{\n    return x\n}}\n"));
    }
    write(&dir, "tools/tests.sg", "use third\n\ntest \"third is there\" {\n    assert(thirdOne(1) == 1)\n}\n");
    let main = "use other  // not used\nuse third\nuse tools\n\nvoid main() {\n    print(toolsOne(1))\n}\n";
    write(&dir, "main.sg", main);
    // Off by default: every `use` stays, and nothing is said.
    assert_eq!(ran(&sg_cached(&dir, &cache, &["fmt", "--check"])), (0, String::new(), String::new()));
    write(&dir, "sg.format", "removeUnusedUses yes\n");
    let (code, out, err) = ran(&sg_cached(&dir, &cache, &["fmt"]));
    assert_eq!(code, 0);
    assert_eq!(err, "note: removeUnusedUses checks the program of each file it lays out, so a run over many files takes longer; this is said once on this machine\n");
    assert_eq!(out.trim(), "main.sg");
    assert_eq!(std::fs::read_to_string(dir.join("main.sg")).unwrap(), "use tools\n\nvoid main() {\n    print(toolsOne(1))\n}\n");
    assert!(std::fs::read_to_string(dir.join("tools/tests.sg")).unwrap().starts_with("use third\n"));
    // Said once: not again.
    write(&dir, "main.sg", main);
    assert_eq!(ran(&sg_cached(&dir, &cache, &["fmt"])), (0, "main.sg\n".to_string(), String::new()));
    // With an error, nothing goes.
    write(&dir, "main.sg", "use other\nuse tools\n\nvoid main() {\n    print(toolsOne(missing))\n}\n");
    assert_eq!(ran(&sg_cached(&dir, &cache, &["fmt", "--check"])).0, 0);
}

/// A program with a mistake in each of several bodies (choice 2477): every command that checks
/// tells them all on the standard error, each as it is told alone, with an empty line between
/// two and none after the last, in the order of the file; the output stays empty and the code is
/// 1, as for one mistake. The test command and what builds the tests check the `test` blocks
/// too, and tell of theirs.
#[test]
fn tells_the_mistake_of_each_body() {
    let dir = work("tells_the_mistake_of_each_body");
    write(&dir, "wrong.sg", "int twice(int n) {\n    return n * \"2\"\n}\n\nvoid main() {\n    print(twice(missing))\n}\n\ntest \"twice\" {\n    assert(twice(2) == four)\n}\n");
    let first = "error: operator `*` is not defined for `int` and `string`\n  --> wrong.sg:2:12\n 2 |     return n * \"2\"\n   |            ^^^^^^^\n";
    let second = "error: there is no variable named `missing`\n  --> wrong.sg:6:17\n 6 |     print(twice(missing))\n   |                 ^^^^^^^\n";
    let third = "error: there is no variable named `four`\n  --> wrong.sg:10:24\n 10 |     assert(twice(2) == four)\n    |                        ^^^^\n";
    for words in [&["wrong.sg"][..], &["emit-c", "wrong.sg"], &["build", "wrong.sg"]] {
        assert_eq!(ran(&sg(&dir, words)), (1, String::new(), format!("{first}\n{second}")), "{words:?}");
    }
    for words in [&["test", "wrong.sg"][..], &["test", "wrong.sg", "--compiled"], &["build", "wrong.sg", "--test"], &["emit-c", "wrong.sg", "--test"]] {
        assert_eq!(ran(&sg(&dir, words)), (1, String::new(), format!("{first}\n{second}\n{third}")), "{words:?}");
    }
    // Nothing was built.
    let mut left: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned()).collect();
    left.sort();
    assert_eq!(left, ["wrong.sg"]);
    // One mistake is told as it always was, with no empty line after it.
    write(&dir, "one.sg", "void main() {\n    print(missing)\n}\n");
    assert_eq!(ran(&sg(&dir, &["one.sg"])), (1, String::new(), "error: there is no variable named `missing`\n  --> one.sg:2:11\n 2 |     print(missing)\n   |           ^^^^^^^\n".to_string()));
}

/// A program carries only the parts of the runtime it uses (choice 2588): the C of `print("hello")`
/// holds `core.c` and the text of no other file of `src/runtime/`, in a debug build and a release
/// one; and, built for release and stripped, it is at most 24 KB larger than the same program
/// written in C and built by the same compiler with `-O3`. On macOS the difference was 18.4 KB on
/// 2 December 2026 (51,800 bytes against 33,432). On Windows only the first half is tried.
/// A release build on macOS and Windows takes the blocks of values from the allocator `sg` carries
/// (choices 4067, 4077): a program that takes memory in several tasks, gives it back in others, grows its
/// texts and lists, far past the size at which a block goes on in the C library's memory on Linux (4079),
/// and keeps values aligned beyond 16 bytes writes what a debug build writes. A program that takes none does not carry it, nor does
/// one with a sanitizer, a debug build, or a library; and no variable of the environment
/// reaches it.
#[test]
fn a_release_build_brings_its_allocator() {
    let dir = work("a_release_build_brings_its_allocator");
    let program = "\
align(64) struct Wide {
    long[8] items
}

struct Named {
    string name
    List<long> places
    Wide wide
}

List<Named> made(long from) {
    var out = List<Named>()
    for i in from..from + 300 {
        var places = List<long>()
        for j in 0..i % 97 {
            places.add(i * j)
        }
        var wide = Wide { items = long[8] }
        wide.items[7] = i
        out.add(Named { name = $\"name {i}\".toString(), places = places, wide = wide })
    }
    return out
}

struct Grown {
    List<long> numbers
    string text
}

Grown grown(long from) {
    var out = Grown { numbers = List<long>(), text = \"\" }
    for i in from..from + 40000 {
        out.numbers.add(i)
        out.text.write($\"{i},\")
    }
    return out
}

async void main() {
    long sum = 0
    for round in 0..8 {
        var tasks = List<Task<Grown>>()
        for t in 0..4 {
            tasks.add(Task.run(grown, (long)(round * 4 + t)))
        }
        // Grown further here, and let go of, by another thread than the one that took them.
        for each in await Task.whenAll(tasks) {
            var one = each
            for i in 0..60000 {
                one.numbers.add((long)i)
                one.text.write('x')
            }
            sum += one.numbers.sum() + one.text.length()
        }
    }
    for round in 0..20 {
        var tasks = List<Task<List<Named>>>()
        for t in 0..8 {
            long from = (long)(round * 8 + t)
            tasks.add(Task.run(made, from))
        }
        // Given back here, by another thread than the one that took them.
        var names = HashMap<string, long>()
        for part in await Task.whenAll(tasks) {
            for named in read part {
                var met = names.getOrAdd(named.name.clone(), 0)
                met += named.places.sum() + named.wide.items[7]
            }
        }
        for entry in read names {
            sum += entry.value + entry.key.length()
        }
    }
    print(sum)
}
";
    write(&dir, "blocks.sg", program);
    write(&dir, "hello.sg", "void main() {\n    print(\"hello\")\n}\n");
    std::fs::create_dir(dir.join("lib")).unwrap();
    write(&dir, "lib/lib.sg", "export long summed(long count) {\n    var list = List<long>()\n    for i in 0..count {\n        list.add(i)\n    }\n    return list.sum()\n}\n");
    let carries = |name: &str| std::fs::read(dir.join(name)).unwrap().windows(9).any(|bytes| bytes == b"mimalloc:");
    let build = |words: &[&str]| {
        let (code, _, err) = ran(&sg(&dir, words));
        assert_eq!((code, err.as_str()), (0, ""), "{words:?}");
    };
    let file = |name: &str| sg::cc::program_file(name);
    build(&["build", "blocks.sg", "-o", "debug"]);
    build(&["build", "blocks.sg", "--release", "-o", "release"]);
    build(&["build", "hello.sg", "--release", "-o", "hello"]);
    build(&["build", "lib", "--library", "--release", "-o", "blocks.a"]);
    assert!(carries(&file("release")), "a release build does not carry the allocator");
    for name in [file("debug"), file("hello"), "blocks.a".to_string()] {
        assert!(!carries(&name), "{name} carries the allocator");
    }
    let run = |name: &str, shown: bool| {
        let mut command = Command::new(dir.join(file(name)));
        if shown {
            command.envs([("MIMALLOC_VERBOSE", "1"), ("MIMALLOC_SHOW_STATS", "1")]);
        }
        ran(&command.current_dir(&dir).stdin(Stdio::null()).finished())
    };
    let said = run("debug", false);
    assert_eq!((said.0, said.2.as_str()), (0, ""));
    assert_eq!(run("release", false), said);
    assert_eq!(run("release", true), said, "a variable of the environment reached the allocator");
    // Whose a block is, its address tells where the C library's lie above mimalloc's (choice 4653). In a program at a fixed address,
    // with the C library held to its first heap, they lie below, and mimalloc is asked for every block.
    if cfg!(target_os = "linux") {
        build(&["build", "blocks.sg", "--release", "-o", "fixed", "--", "-no-pie"]);
        let mut command = Command::new(dir.join("fixed"));
        command.envs([("MALLOC_ARENA_MAX", "1"), ("MALLOC_MMAP_THRESHOLD_", "1073741824")]);
        assert_eq!(ran(&command.current_dir(&dir).stdin(Stdio::null()).finished()), said);
    }
    // Windows has no address sanitizer for the C library SG links there.
    if !cfg!(windows) {
        build(&["build", "blocks.sg", "--release", "-o", "watched", "--", "-fsanitize=address"]);
        assert!(!carries("watched"), "a build with a sanitizer carries the allocator");
        assert_eq!(run("watched", false), said);
    }
}

/// What Linux says of the memory of a program (`smaps`) while it waits for a line. It is given `count` and has to say it when it
/// has done its work.
#[cfg(target_os = "linux")]
fn memory_told(program: &Path, count: &str) -> String {
    use std::io::{BufRead, Write};
    let mut child = Command::new(program).arg(count).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut said = String::new();
    std::io::BufReader::new(child.stdout.take().unwrap()).read_line(&mut said).unwrap();
    let maps = std::fs::read_to_string(format!("/proc/{}/smaps", child.id())).unwrap();
    child.stdin.take().unwrap().write_all(b"\n").unwrap();
    assert!(child.wait().unwrap().success());
    assert_eq!(said.trim(), count);
    maps
}

/// What a program holds while it waits for a line: the KB of its memory that asks for huge pages (`hg`) and of what asks for none
/// (`nh`), and whether any of the first was given them. What asks is the allocator's to decide, and comes out alike in every run.
/// The system may refuse what is asked, and refuses all of it at times, where its free memory lies in pieces, as it does after a
/// build; so where it refused anything meanwhile (`thp_fault_fallback`), to whatever program, `given` says nothing and is true.
#[cfg(target_os = "linux")]
struct Held {
    asks: u64,
    given: bool,
    in_small: u64,
}

/// What `program`, told `count`, holds in which pages.
#[cfg(target_os = "linux")]
fn held_in_pages(program: &Path, count: &str) -> Held {
    let refused = || {
        let counts = std::fs::read_to_string("/proc/vmstat").unwrap();
        counts.lines().find_map(|line| line.strip_prefix("thp_fault_fallback ")?.parse::<u64>().ok())
    };
    let before = refused();
    let told = memory_told(program, count);
    let mut held = Held { asks: 0, given: refused() != before, in_small: 0 };
    let (mut rss, mut huge) = (0, 0);
    for line in told.lines() {
        let mut words = line.split_whitespace();
        let (name, first) = (words.next().unwrap_or_default(), words.next().unwrap_or_default());
        match name {
            "Rss:" => rss = first.parse::<u64>().unwrap(),
            "AnonHugePages:" => huge = first.parse::<u64>().unwrap(),
            "VmFlags:" if line.contains(" hg") => {
                held.asks += rss;
                held.given |= huge > 0;
            }
            "VmFlags:" if line.contains(" nh") => held.in_small += rss,
            _ => {}
        }
    }
    held
}

/// Whether the tests of choices 4436 and 4723 have something to tell apart: a compiler, and a system that gives huge pages of 2 MB to a
/// program that asks for them. `mimalloc_pages.h` counts the pages of 4 KB of a place of 2 MB, so where the system's pages are
/// of another size it leaves the first gigabyte in them.
#[cfg(target_os = "linux")]
fn gives_huge_pages() -> bool {
    let read = |name: &str| std::fs::read_to_string(format!("/sys/kernel/mm/transparent_hugepage/{name}")).unwrap_or_default();
    let enabled = read("enabled");
    has_compiler() && !enabled.is_empty() && !enabled.contains("[never]") && read("hpage_pmd_size").trim() == "2097152"
}

/// Builds `program` for release in the folder of the test `name`, and gives the path of what was built.
#[cfg(target_os = "linux")]
fn built_for_pages(name: &str, program: &str) -> PathBuf {
    let dir = work(name);
    write(&dir, "pages.sg", program);
    let (code, _, err) = ran(&sg(&dir, &["build", "pages.sg", "--release", "-o", "pages"]));
    assert_eq!((code, err.as_str()), (0, ""));
    dir.join("pages")
}

/// Choice 4436: on Linux a program that needs little memory takes none of it in the huge pages its allocator asks for, and
/// one that fills place after place with small blocks does. Where the system gives nobody huge pages, there is nothing to tell
/// apart.
#[cfg(target_os = "linux")]
#[test]
fn a_small_program_takes_no_huge_page() {
    if !gives_huge_pages() {
        return;
    }
    let program = "void main(List<string> args) {
    var count = int.parse(args[0]) ?? 0
    var names = List<string>()
    for i in 0..count {
        names.add($\"name {i}\".toString())
    }
    print(names.length())
    _ = Stdout.flush()
    var line = \"\"
    _ = Stdin.readLine(ref line)
}
";
    let names = built_for_pages("a_small_program_takes_no_huge_page", program);
    let Held { asks, in_small, .. } = held_in_pages(&names, "1000");
    assert!(asks == 0 && in_small > 0, "a small program asks for huge pages for {asks} KB, and holds {in_small} KB in small ones");
    let Held { asks, given, .. } = held_in_pages(&names, "2000000");
    assert!(asks >= 16 << 10 && given, "a large program asks for huge pages for {asks} KB, some given: {given}");
}

/// Choice 4436: on Linux a program whose tasks start other programs takes none of its memory in huge pages either, though each
/// thread that starts one has pages of its own in the allocator, for each size of block, and they lie past the first 4 MB: it
/// fills none of those places. The list that grows first leaves half a megabyte of addresses for each size it had.
#[cfg(target_os = "linux")]
#[test]
fn a_program_of_tasks_that_start_others_takes_no_huge_page() {
    if !gives_huge_pages() {
        return;
    }
    let program = "async Result<string, ProcessError> said(nint number) {
    var echo = Command(\"echo\")
    echo.arg($\"{number}\".toString())
    return await echo.outputAsync()
}

Result<void, ProcessError> main(List<string> args) {
    var count = nint.parse(args[0]) ?? 0
    var numbers = List<nint>()
    for i in 0..count * 250 {
        numbers.add(i)
    }
    var sum = 0
    for first in 0..count / 8 {
        var running = List<Task<Result<string, ProcessError>>>()
        for i in 0..8 {
            running.add(said(numbers[first * 8 + i]))
        }
        for text in read Task.whenAll(running).wait() {
            match text {
                Ok(_) => sum += 1
                Error(cause) => print($\"{cause}\")
            }
        }
    }
    print(sum)
    _ = Stdout.flush()
    var line = \"\"
    _ = Stdin.readLine(ref line)
    return Ok()
}
";
    let starts = built_for_pages("a_program_of_tasks_that_start_others_takes_no_huge_page", program);
    let Held { asks, in_small, .. } = held_in_pages(&starts, "80");
    assert!(asks == 0 && in_small > 0, "a program that starts others asks for huge pages for {asks} KB, and holds {in_small} KB in small ones");
}

/// Choice 4436: on Linux a block the program asks for alone, as the room of a list or the table of a map is, lies in huge pages
/// from the place it begins, though the program has filled no place with small blocks before it.
#[cfg(target_os = "linux")]
#[test]
fn a_large_block_lies_in_huge_pages() {
    if !gives_huge_pages() {
        return;
    }
    let program = "void main(List<string> args) {
    var count = nint.parse(args[0]) ?? 0
    var numbers = List<long>.withCapacity(count)
    for i in 0..count {
        numbers.add(i)
    }
    print(numbers.length())
    _ = Stdout.flush()
    var line = \"\"
    _ = Stdin.readLine(ref line)
}
";
    let numbers = built_for_pages("a_large_block_lies_in_huge_pages", program);
    let Held { asks, given, .. } = held_in_pages(&numbers, "2000000");
    assert!(asks >= 8 << 10 && given, "a list of 16 MB asks for huge pages for {asks} KB, some given: {given}");
}

/// Choice 4723: on Linux a table whose rows are lists of their own lies in huge pages once one thread has filled some of it. Its
/// rows are of more than 10 KB, so they lie in the allocator's pages of 512 KB, which are never filled to their end: by the rule
/// for places filled whole the table got none.
#[cfg(target_os = "linux")]
#[test]
fn a_table_one_thread_fills_lies_in_huge_pages() {
    if !gives_huge_pages() {
        return;
    }
    let program = "void main(List<string> args) {
    var count = int.parse(args[0]) ?? 0
    var table = List<List<double>>()
    for _ in 0..count {
        var row = List<double>.withCapacity(3000)
        for column in 0..3000 {
            row.add((double)column)
        }
        table.add(row)
    }
    print(table.length())
    _ = Stdout.flush()
    var line = \"\"
    _ = Stdin.readLine(ref line)
}
";
    let table = built_for_pages("a_table_one_thread_fills_lies_in_huge_pages", program);
    // Of the 48 MB some 14 lie in small pages: the first places, which show that the program fills them, and those where the list
    // of the rows grew, in blocks that it left.
    let Held { asks, given, .. } = held_in_pages(&table, "2000");
    assert!(asks >= 24 << 10 && given, "a table of 48 MB asks for huge pages for {asks} KB, some given: {given}");
}

/// Choice 4723: on Linux the same rows take no huge page where two threads fill them side by side, as those of a server fill a
/// store: each then has pages of the allocator of its own, and how full the places of both come out is chance. Here the two take
/// turns, row by row, and leave every place as full as one thread alone would, so what is held to is that the threads are told apart.
#[cfg(target_os = "linux")]
#[test]
fn rows_two_threads_fill_side_by_side_take_no_huge_page() {
    if !gives_huge_pages() {
        return;
    }
    let program = "List<List<double>> filled(int count, int mine, shared atomic int turn) {
    var table = List<List<double>>()
    while table.length() < count {
        var now = turn.load()
        if now % 2 != mine {
            turn.wait(now)
            continue
        }
        var row = List<double>.withCapacity(3000)
        for column in 0..3000 {
            row.add((double)column)
        }
        table.add(row)
        _ = turn.fetchAdd(1)
        turn.notifyAll()
    }
    return table
}

void main(List<string> args) {
    var count = int.parse(args[0]) ?? 0
    var turn = new shared atomic 0
    var beside = Task.run(filled, count / 2, 1, share turn)
    var table = filled(count / 2, 0, share turn)
    var other = beside.wait()
    print(table.length() + other.length())
    _ = Stdout.flush()
    var line = \"\"
    _ = Stdin.readLine(ref line)
}
";
    let rows = built_for_pages("rows_two_threads_fill_side_by_side_take_no_huge_page", program);
    let Held { asks, in_small, .. } = held_in_pages(&rows, "2000");
    assert!(asks == 0 && in_small >= 40 << 10, "rows of two threads ask for huge pages for {asks} KB, and hold {in_small} KB in small ones");
}

/// Choice 4436: what the allocator reserves after its first gigabyte it takes whole, as memory that can be written to and asks
/// for huge pages. Taken piece by piece, as the first gigabyte is, it got none. The program asks for 1.1 GB in rooms it never
/// writes to, more than the first gigabyte holds however they are laid in it: with what follows taken whole, 2 GB and more can
/// be written to, and with it in pieces the 1.1 GB alone. Where the system counts what a program may write to
/// (`overcommit_memory` 2), mimalloc takes nothing whole.
#[cfg(target_os = "linux")]
#[test]
fn memory_past_the_first_gigabyte_is_taken_whole() {
    let counted = std::fs::read_to_string("/proc/sys/vm/overcommit_memory").unwrap_or_default();
    if !gives_huge_pages() || counted.trim() == "2" {
        return;
    }
    let program = "void main(List<string> args) {
    var count = nint.parse(args[0]) ?? 0
    var rooms = List<List<long>>()
    for _ in 0..count {
        rooms.add(List<long>.withCapacity(2000000))
    }
    print(rooms.length())
    _ = Stdout.flush()
    var line = \"\"
    _ = Stdin.readLine(ref line)
}
";
    let rooms = built_for_pages("memory_past_the_first_gigabyte_is_taken_whole", program);
    // 70 rooms of 16 MB, of which mimalloc lays one in each 32 MB of what it reserved.
    let (mut open, mut written, mut size) = (0, false, 0);
    for line in memory_told(&rooms, "70").lines() {
        let mut words = line.split_whitespace();
        let (name, first) = (words.next().unwrap_or_default(), words.next().unwrap_or_default());
        match name {
            "Size:" => size = first.parse::<u64>().unwrap(),
            "VmFlags:" if written && line.contains(" hg") => open += size,
            "VmFlags:" => {}
            _ if name.contains('-') && first.len() == 4 => written = first.starts_with("rw"),
            _ => {}
        }
    }
    assert!(open >= 3 << 19, "{open} KB can be written to and ask for huge pages");
}

/// Choice 4394: a program whose bytes the C compiler knows the number of is built with no word of it. GCC 13 warned, with
/// no flag asked, of a loop of `Hex.encode` that is not entered; the versions after it do not, so it is asked for by name
/// where it is there, as on the machines of the CI.
#[test]
fn a_tag_in_hex_is_built_with_no_word_of_the_c_compiler() {
    if !has_compiler() {
        return;
    }
    let dir = work("a_tag_in_hex_is_built_with_no_word_of_the_c_compiler");
    write(&dir, "tag.sg", "void main() {\n    var tag = HmacSha256(\"key\".asBytes()).of(\"text\".asBytes())\n    print(Hex.encode(tag))\n}\n");
    let there = |cc: &&str| Command::new(cc).arg("--version").output().is_ok_and(|told| told.status.success());
    for cc in [None].into_iter().chain(["gcc-13", "gcc-14"].into_iter().filter(there).map(Some)) {
        let mut build = Command::new(env!("CARGO_BIN_EXE_sg"));
        build.args(["build", "tag.sg", "--release", "-o", "tag"]).current_dir(&dir).stdin(Stdio::null());
        if let Some(cc) = cc {
            build.env("CC", cc);
        }
        let (code, _, err) = ran(&build.finished());
        assert_eq!((code, err.as_str()), (0, ""), "{cc:?}");
        let said = Command::new(dir.join("tag")).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&said.stdout).trim(), "6afa9046a9579cad143a384c1b564b9a250d27d6f6a63f9f20bf3a7594c9e2c6", "{cc:?}");
    }
}

/// Choice 4078: where the addresses of a process are limited (`ulimit -v`), the stacks of `main` and of the tasks leave
/// enough of them for the values of the program, whatever the limit, in a debug build and a release one. macOS
/// keeps no such limit.
#[cfg(target_os = "linux")]
#[test]
fn a_program_runs_where_its_addresses_are_limited() {
    if !has_compiler() {
        return;
    }
    let dir = work("a_program_runs_where_its_addresses_are_limited");
    let program = "nint made(nint from) {
    var names = List<string>()
    for i in from..from + 50000 {
        names.add($\"name {i}\".toString())
    }
    return names.length()
}

async void main() {
    var tasks = List<Task<nint>>()
    for t in 0..4 {
        tasks.add(Task.run(made, (nint)t))
    }
    nint sum = made(7)
    for part in await Task.whenAll(tasks) {
        sum += part
    }
    print(sum)
}
";
    write(&dir, "limited.sg", program);
    for (name, words) in [("debug", &["build", "limited.sg", "-o", "debug"][..]), ("release", &["build", "limited.sg", "--release", "-o", "release"])] {
        assert_eq!(ran(&sg(&dir, words)), (0, String::new(), String::new()), "{name}");
        for kilobytes in [1_050_000, 1_100_000, 1_200_000, 1_400_000, 2_000_000, 4_100_000, 8_000_000] {
            let limited = format!("ulimit -v {kilobytes} && exec ./{name}");
            let said = ran(&Command::new("sh").args(["-c", &limited]).current_dir(&dir).stdin(Stdio::null()).finished());
            assert_eq!(said, (0, "250000\n".to_string(), String::new()), "{name}, {kilobytes} KB");
        }
    }
}

/// Choice 2595: a function whose lines of `print` call more than 256 pieces calls the twins of
/// them that the C compiler does not put in place, in a program and in a test, and writes what
/// the interpreter writes, in a debug build and a release one; a function with a few lines keeps
/// the calls as they were.
#[test]
fn a_function_of_many_prints_calls_the_pieces_apart() {
    let dir = work("a_function_of_many_prints_calls_the_pieces_apart");
    let line = |i: usize| format!("    print($\"{i}: {{word}} {{n}} {{u}} {{x}} {{x:F2}} {{n:X4}} {{yes}}\")\n");
    let values = "    var word = \"w\"\n    var n = -7\n    uint u = 9\n    var x = 1.5\n    var yes = true\n";
    let many: String = (0..100).map(line).collect();
    let few: String = (0..3).map(line).collect();
    let source = format!("void few() {{\n{values}{few}}}\n\nvoid main() {{\n{values}{many}    few()\n}}\n\ntest \"many\" {{\n{values}{many}}}\n");
    write(&dir, "many.sg", &source);
    let (code, interpreted, err) = ran(&sg(&dir, &["many.sg"]));
    assert_eq!(code, 0, "{err}");
    assert_eq!(interpreted.lines().count(), 103, "{interpreted}");
    let far_in = |c: &str, function: &str| {
        let start = c.find(&format!("{function} {{")).unwrap_or_else(|| panic!("no {function} in the C"));
        let body = &c[start..start + c[start..].find("\n}\n").unwrap()];
        body.matches("_far(").count()
    };
    for words in [&["emit-c", "many.sg"][..], &["emit-c", "many.sg", "--release"], &["emit-c", "many.sg", "--test"]] {
        let (code, c, err) = ran(&sg(&dir, words));
        assert_eq!(code, 0, "{err}");
        if words.contains(&"--test") {
            assert!(far_in(&c, "static void t_0(void)") > 256, "{words:?}: the test calls the pieces in place");
        } else {
            assert!(far_in(&c, "static void f_main(void)") > 256, "{words:?}: main calls the pieces in place");
            assert_eq!(far_in(&c, "static void f_few(void)"), 0, "{words:?}: few calls the twins");
        }
    }
    if !has_compiler() {
        return;
    }
    for release in [false, true] {
        let mut words = vec!["build", "many.sg", "-o", "many"];
        if release {
            words.push("--release");
        }
        let (code, _, err) = ran(&sg(&dir, &words));
        assert_eq!(code, 0, "{err}");
        let out = Command::new(program(&dir, "many")).current_dir(&dir).stdin(Stdio::null()).finished();
        assert!(out.status.success(), "{}", text(&out.stderr));
        assert_eq!(text(&out.stdout), interpreted, "release: {release}");
    }
    let (code, _, err) = ran(&sg(&dir, &["build", "many.sg", "--test", "-o", "many-tests"]));
    assert_eq!(code, 0, "{err}");
    let out = Command::new(program(&dir, "many-tests")).current_dir(&dir).stdin(Stdio::null()).finished();
    assert!(out.status.success(), "{}{}", text(&out.stdout), text(&out.stderr));
}

#[test]
fn a_small_program_carries_a_small_runtime() {
    let dir = work("a_small_program_carries_a_small_runtime");
    write(&dir, "hello.sg", HELLO);
    let runtime = Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("runtime");
    let mut parts: Vec<(String, String)> = std::fs::read_dir(&runtime)
        .unwrap()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "c"))
        .map(|path| (path.file_name().unwrap().to_string_lossy().into_owned(), std::fs::read_to_string(&path).unwrap()))
        .collect();
    parts.sort();
    assert!(parts.len() > 30 && parts.iter().any(|(name, _)| name == "core.c"), "{parts:?}");
    for words in [&["emit-c", "hello.sg"][..], &["emit-c", "hello.sg", "--release"]] {
        let (code, c, err) = ran(&sg(&dir, words));
        assert_eq!(code, 0, "{err}");
        let carried: Vec<&str> = parts.iter().filter(|(name, text)| name != "core.c" && c.contains(text.as_str())).map(|(name, _)| name.as_str()).collect();
        assert!(carried.is_empty(), "{words:?} carries {carried:?}");
        // A debug build changes how a panic starts in `core.c`, so only the release one holds it as it is.
        if words.contains(&"--release") {
            assert!(c.contains(parts.iter().find(|(name, _)| name == "core.c").unwrap().1.as_str()), "the C of hello does not hold core.c");
        }
    }
    #[cfg(unix)]
    {
        if !has_compiler() {
            return;
        }
        if Command::new("strip").arg("-V").stdin(Stdio::null()).output().is_err() {
            eprintln!("no `strip` found: the size of a small program is not tested");
            return;
        }
        let stripped = |path: &Path| {
            assert!(Command::new("strip").arg(path).finished().status.success(), "strip {path:?}");
            std::fs::metadata(path).unwrap().len()
        };
        let (code, _, err) = ran(&sg(&dir, &["build", "hello.sg", "--release", "-o", "hello-sg"]));
        assert_eq!(code, 0, "{err}");
        write(&dir, "hello.c", "#include <stdio.h>\nint main(void) {\n    puts(\"hello\");\n    return 0;\n}\n");
        let cc = sg::cc::compiler().unwrap();
        let built = Command::new(&cc).args(["-O3", "hello.c", "-o", "hello-c"]).current_dir(&dir).stdin(Stdio::null()).finished();
        assert!(built.status.success(), "{cc}: {}", text(&built.stderr));
        let (sg_size, c_size) = (stripped(&dir.join("hello-sg")), stripped(&dir.join("hello-c")));
        assert!(sg_size <= c_size + 24 * 1024, "hello is {sg_size} bytes in SG and {c_size} in C: SG adds {} bytes, more than 24 KB", sg_size - c_size);
    }
}

/// What `sg` does once for each static, for each `match` arm or for each mistake costs as much
/// for the last as for the first (C7-F3, C7-F8): many statics after many empty lines are found
/// without lexing the program again for each; the arms of a long `match` of numbers are looked
/// up in the values the arms above take; and a file with a mistake on each line shows the first
/// thousand and how many more.
#[test]
fn many_statics_arms_and_mistakes_cost_each_the_same() {
    let dir = work("many_statics_arms_and_mistakes_cost_each_the_same");
    let limit = std::time::Duration::from_secs(10);
    let statics: String = (0..40_000).map(|at| format!("static int s{at} = {at} * 2\n")).collect();
    write(&dir, "statics.sg", &format!("{statics}{}void main() {{\n    print(s0 + s39999)\n}}\n", "\n".repeat(200_000)));
    let started = std::time::Instant::now();
    let (code, out, err) = ran(&sg(&dir, &["statics.sg"]));
    assert_eq!((code, out.as_str(), err.as_str()), (0, "79998\n", ""));
    assert!(started.elapsed() < limit, "40,000 statics: {:?}", started.elapsed());
    let arms: String = (0..40_000).map(|at| format!("        {at} => {}\n", at % 7)).collect();
    write(&dir, "arms.sg", &format!("int f(int x) {{\n    return match x {{\n{arms}        _ => 0\n    }}\n}}\n\nvoid main() {{\n    print(f(39998))\n}}\n"));
    let started = std::time::Instant::now();
    let (code, out, err) = ran(&sg(&dir, &["arms.sg"]));
    assert_eq!((code, out.as_str(), err.as_str()), (0, "0\n", ""));
    assert!(started.elapsed() < limit, "40,000 arms: {:?}", started.elapsed());
    write(&dir, "mistakes.sg", &format!("void main() {{\n}}\n{}", "a=1\n".repeat(200_000)));
    let started = std::time::Instant::now();
    let (code, out, err) = ran(&sg(&dir, &["mistakes.sg"]));
    assert!(code == 1 && out.is_empty(), "{code} {out}");
    assert_eq!(err.lines().filter(|line| line.starts_with("error: ")).count(), 1000);
    assert!(err.ends_with("\n\n199000 more errors are not shown\n"), "{}", &err[err.len() - 200..]);
    assert!(started.elapsed() < limit, "200,000 mistakes: {:?}", started.elapsed());
}

/// What a program writes shortly costs what is written, not what it stands for (C7-F2, C7-F4):
/// a struct of two structs of two structs, 56 deep, and an enum of two of itself, 48 deep, are
/// compared, written, hashed, lent, kept in lists, maps, statics and channels, laid out
/// packed and in a union and pointed at raw, each asked about once and not once for every way
/// to reach it, where the answer took two to the power of the depth; a static and a const of
/// sixteen million zeros, and one behind a lock, are found without a value made for each and
/// written into C as no data, so the program built is as small as without them; and a static
/// of one value that takes more than 64 MB is not written into the program, but found where it
/// is first used.
#[test]
fn what_stands_for_much_costs_what_is_written() {
    let dir = work("what_stands_for_much_costs_what_is_written");
    let limit = std::time::Duration::from_secs(10);
    let can = " : ICopyable, IEquatable, IFormattable, IHashable";
    let (structs, enums) = (56, 48);
    let mut deep = format!("struct P0{can} {{\n    byte x\n}}\nunion E0{can} {{\n    None\n    One(byte x)\n}}\n");
    for at in 1..=structs {
        deep.push_str(&format!("struct P{at}{can} {{\n    P{below} a\n    P{below} b\n}}\n", below = at - 1));
    }
    for at in 1..=enums {
        deep.push_str(&format!("union E{at}{can} {{\n    None\n    Two(E{below} a, E{below} b)\n}}\n", below = at - 1));
    }
    let (first, last) = (".a".repeat(structs), ".b".repeat(structs));
    deep.push_str(&format!(
        "struct Holder {{\n    List<P56> items\n    P56* one\n    P50? maybe\n    HashMap<P50, int> by\n    List<E48> more\n    HashSet<E48> set\n}}\n\
         packed struct Tight {{\n    P50 inside\n    byte after\n}}\n\
         union Either {{\n    P50 whole\n    long number\n}}\n\
         static List<P56> all = List<P56>()\nstatic P50? none = null\nstatic List<E48> every = List<E48>()\nstatic locked List<P56> guarded = List<P56>()\n\
         bool alike(read P56 a, read P56 b) {{\n    return a == b\n}}\n\
         bool alikeE(read E48 a, read E48 b) {{\n    return a == b\n}}\n\
         void show(read P56 a, read E48 e) {{\n    print(a)\n    print(e)\n}}\n\
         byte first(read P56 a) {{\n    return a{first}.x\n}}\n\
         void change(ref P56 a) {{\n    a{last}.x = 3\n}}\n\
         async int sent(Channel<P56*> jobs, Channel<E48*> others) {{\n    return 1\n}}\n\
         int raws(raw P56 p, raw Tight t, raw Either e) {{\n    return 2\n}}\n\
         void main() {{\n    List<P56> mine = List<P56>()\n    List<E48> other = List<E48>()\n\
         \x20   for item in read mine {{\n        for e in read other {{\n            show(item, e)\n            print(alikeE(e, e))\n        }}\n\
         \x20       print(alike(item, item))\n        print(first(item))\n    }}\n\
         \x20   var keyed = HashMap<P50, int>()\n    print(keyed.length())\n    var set = HashSet<E48>()\n    print(set.length())\n\
         \x20   for i in 0..mine.length() {{\n        change(ref mine[i])\n    }}\n    print(mine.length())\n}}\n"
    ));
    write(&dir, "deep.sg", &deep);
    let started = std::time::Instant::now();
    let (code, out, err) = ran(&sg(&dir, &["deep.sg"]));
    assert_eq!((code, out.as_str(), err.as_str()), (0, "0\n0\n0\n", ""));
    assert!(started.elapsed() < limit, "structs {structs} deep, checked and run: {:?}", started.elapsed());
    let started = std::time::Instant::now();
    let (code, out, err) = ran(&sg(&dir, &["emit-c", "deep.sg"]));
    assert!(code == 0 && err.is_empty() && out.contains("S_P56"), "{code} {err}");
    assert!(started.elapsed() < limit, "structs {structs} deep, written as C: {:?}", started.elapsed());

    // Sixteen million zeros in a static, in a const and behind a lock: none of them in the C.
    let zeros = "const int N = 1 << 24\nconst int[N] Zeros = int[N]()\nstatic int[N] big = int[N]()\nstatic locked long[N] kept = long[N]()\n\
                 void main() {\n    print(big[N - 1] + Zeros[N / 2])\n    lock kept as k {\n        k[N - 1] = 7\n        print(k[N - 1] + k[0])\n    }\n}\n";
    write(&dir, "zeros.sg", zeros);
    let started = std::time::Instant::now();
    let (code, out, err) = ran(&sg(&dir, &["emit-c", "zeros.sg"]));
    assert!(code == 0 && err.is_empty(), "{code} {err}");
    assert!(out.len() < 1 << 20, "sixteen million zeros are written as {} bytes of C", out.len());
    assert!(started.elapsed() < limit, "sixteen million zeros, written as C: {:?}", started.elapsed());

    // 65 MB of ones: found where the program first uses it, so the C has a function that finds
    // it and not the ones.
    let ones = "const int N = 65 << 20\nstatic byte[N] big = byte[N](1)\nvoid main() {\n    print(big[N - 1])\n}\n";
    write(&dir, "ones.sg", ones);
    let started = std::time::Instant::now();
    let (code, out, err) = ran(&sg(&dir, &["emit-c", "ones.sg"]));
    assert!(code == 0 && err.is_empty(), "{code} {err}");
    assert!(out.len() < 1 << 20 && out.contains("sg_s_big_once"), "65 MB of ones are written as {} bytes of C", out.len());
    assert!(started.elapsed() < limit, "65 MB of ones, written as C: {:?}", started.elapsed());

    if !has_compiler() {
        return;
    }
    let started = std::time::Instant::now();
    assert_eq!(ran(&sg(&dir, &["build", "zeros.sg"])), (0, String::new(), String::new()));
    assert!(started.elapsed() < limit * 3, "sixteen million zeros, built: {:?}", started.elapsed());
    let built = program(&dir, "zeros");
    // The zeros of the static and of the const are not in the file of the program, 64 MB each,
    // nor are the 128 MB behind the lock, which is set up where the static is first used
    // (choice 2657): written with a lock that is not zeros, they were.
    let size = std::fs::metadata(&built).expect("the program built").len();
    assert!(size < 8 << 20, "the program of zeros takes {size} bytes");
    let (code, out, err) = ran(&Command::new(&built).current_dir(&dir).stdin(Stdio::null()).finished());
    assert_eq!((code, out.as_str(), err.as_str()), (0, "0\n7\n", ""));
}

/// `struct rusage` where a word is 64 bits: two times of two words each, then `ru_maxrss`.
#[cfg(all(unix, target_pointer_width = "64"))]
#[repr(C)]
#[derive(Default)]
struct Usage {
    times: [i64; 4],
    most: i64,
    rest: [i64; 13],
}

#[cfg(all(unix, target_pointer_width = "64"))]
extern "C" {
    fn wait4(pid: i32, status: *mut i32, options: i32, usage: *mut Usage) -> i32;
}

/// The most memory a program held while it ran, in the unit the system counts it in (bytes on
/// macOS, kilobytes on Linux), and what it wrote. It is given `PROGRAM_LIMIT` to end with 0.
#[cfg(all(unix, target_pointer_width = "64"))]
fn most_memory(command: &mut Command) -> (i64, String) {
    use std::io::Read;
    const NO_HANG: i32 = 1;
    // The child is waited for below by `wait4`, which says what memory it took; `Child::wait`
    // after it would wait for whatever process has its number by then.
    #[allow(clippy::zombie_processes)]
    let mut child = command.stdin(Stdio::null()).stdout(Stdio::piped()).spawn().unwrap();
    let mut out = child.stdout.take().unwrap();
    let said = std::thread::spawn(move || {
        let mut text = String::new();
        let _ = out.read_to_string(&mut text);
        text
    });
    let (mut usage, mut status) = (Usage::default(), 0);
    let (pid, start) = (child.id() as i32, std::time::Instant::now());
    loop {
        // SAFETY: the child is this process's and no one else waits for it; the status and
        // the usage are written into places of this function.
        let ended = unsafe { wait4(pid, &mut status, NO_HANG, &mut usage) };
        if ended == pid {
            break;
        }
        assert_eq!(ended, 0, "{:?} could not be waited for", command.get_program());
        if start.elapsed() > PROGRAM_LIMIT {
            let _ = child.kill();
            panic!("{:?} {:?} did not end within {} s", command.get_program(), command.get_args().collect::<Vec<_>>(), PROGRAM_LIMIT.as_secs());
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    assert_eq!(status, 0, "{:?} {:?} ended with status {status}", command.get_program(), command.get_args().collect::<Vec<_>>());
    let _ = usage.times[0] + usage.rest[0];
    (usage.most, said.join().unwrap())
}

/// A list let go takes no more memory than it took while it was held: each item that is a
/// number, a truth, a character or a text is let go as it is come to, where every item was
/// first put on the list `let_go` works with, 46 bytes for each, so that two million texts
/// took half as much again when they were let go. The other program hands its list to a `for`,
/// which lets each item go with its turn and the list with nothing left in it.
#[cfg(all(unix, target_pointer_width = "64"))]
#[test]
fn a_list_let_go_takes_no_more_than_it_took() {
    let dir = work("a_list_let_go_takes_no_more_than_it_took");
    let made = "    var words = List<string>()\n    for _ in 0..2097152 {\n        words.add(\"\")\n    }\n";
    write(&dir, "let_go.sg", &format!("void main() {{\n{made}    print(words.length())\n}}\n"));
    write(&dir, "handed.sg", &format!("void main() {{\n{made}    var count = 0\n    for word in words {{\n        if word.length() == 0 {{\n            count += 1\n        }}\n    }}\n    print(count)\n}}\n"));
    let run = |name: &str| most_memory(Command::new(env!("CARGO_BIN_EXE_sg")).arg(name).current_dir(&dir));
    let (let_go, said) = run("let_go.sg");
    assert_eq!(said, "2097152\n");
    let (handed, said) = run("handed.sg");
    assert_eq!(said, "2097152\n");
    assert!(let_go * 10 <= handed * 11, "a list let go took {let_go}, one handed to a `for` took {handed}");
}

/// A connection of TLS that says nothing holds its keys and 2 KB to read into, and no room for a
/// record (choice 4421), also after 100,000 bytes went over it, on the side that waits in a read and on
/// the one that does not read: 400 connections, both sides in one program, held 81 MB, and hold about 14.
#[cfg(all(unix, target_pointer_width = "64"))]
#[test]
fn silent_connections_of_tls_hold_no_room_for_a_record() {
    if !has_compiler() {
        return;
    }
    let dir = work("silent_connections_of_tls_hold_no_room_for_a_record");
    write(&dir, "silent.sg", include_str!("large/silent_tls.sg"));
    let pems = include_str!("std/tls/ok_tls_room.in");
    let part = |name: &str| pems.split("== ").find_map(|one| one.strip_prefix(&format!("{name}\n"))).expect(name).to_string();
    write(&dir, "root.pem", &part("root"));
    write(&dir, "server.pem", &part("p256"));
    write(&dir, "key.pem", &part("p256 key").replace("TESTING KEY", "PRIVATE KEY"));
    assert_eq!(ran(&sg(&dir, &["build", "--release", "silent.sg"])), (0, String::new(), String::new()));
    let megabytes = |most: i64| if cfg!(target_os = "macos") { most / (1 << 20) } else { most / (1 << 10) };
    let held = |connections: &str| {
        let (most, out) = most_memory(Command::new(program(&dir, "silent")).args([connections, "100000"]).current_dir(&dir));
        assert_eq!(out, format!("{connections} connections, 100000 bytes each\n"));
        megabytes(most)
    };
    let (few, many) = (held("1"), held("401"));
    assert!(many - few < 32, "400 silent connections of TLS took {} MB, more than 80 KB each", many - few);
}

/// Numbers kept as their bytes in the interpreter take what the bytes take (choices 2658 to
/// 2662): sixteen million bytes made by `repeat`, as an array of zeros and read from a file of
/// 16 MB each take less than 64 MB, and a static of sixteen million `int` less than 100 MB,
/// where a cell for each item took 1.4 GB and 1.6 GB; sixteen million bytes lent to C by
/// `pointer()` take less than 64 MB, where they were made cells (choice 2689).
#[cfg(all(unix, target_pointer_width = "64"))]
#[test]
fn numbers_kept_as_their_bytes_take_what_the_bytes_take() {
    const N: usize = 16 * 1024 * 1024;
    let dir = work("numbers_kept_as_their_bytes_take_what_the_bytes_take");
    std::fs::write(dir.join("data.bin"), vec![1u8; N]).unwrap();
    write(&dir, "repeat.sg", &format!("void main() {{\n    var xs = List<byte>.repeat(7, {N})\n    print(xs[{N} - 1])\n}}\n"));
    write(&dir, "array.sg", &format!("void main() {{\n    var xs = byte[{N}]()\n    xs[^1] = 9\n    print(xs[{N} - 1])\n}}\n"));
    write(&dir, "file.sg", "void main() {\n    if File.readBytes(\"data.bin\") is Ok(bytes) {\n        print(bytes.length())\n    }\n}\n");
    write(&dir, "static.sg", &format!("static int[{N}] big = int[{N}](3)\n\nvoid main() {{\n    print(big[{N} - 1])\n}}\n"));
    // Lent to C, they are lent as their bytes (choice 2689): made cells, they took 1,699 MB.
    write(&dir, "pointer.sg", &format!("extern {{\n    raw void memset(raw byte target, int value, nuint count)\n}}\n\nvoid main() {{\n    var xs = List<byte>.repeat(0, {N})\n    _ = unsafe memset(xs.pointer(), 5, {N})\n    print(xs[{N} - 1])\n}}\n"));
    // `ru_maxrss` counts bytes on macOS and kilobytes elsewhere.
    let megabytes = |most: i64| if cfg!(target_os = "macos") { most / (1 << 20) } else { most / (1 << 10) };
    for (name, said, limit) in [("repeat.sg", "7\n".to_string(), 64), ("array.sg", "9\n".to_string(), 64), ("file.sg", format!("{N}\n"), 64), ("static.sg", "3\n".to_string(), 100), ("pointer.sg", "5\n".to_string(), 64)] {
        let (most, out) = most_memory(Command::new(env!("CARGO_BIN_EXE_sg")).arg(name).current_dir(&dir));
        assert_eq!(out, said, "{name}");
        assert!(megabytes(most) < limit, "{name} took {} MB, more than {limit}", megabytes(most));
    }
}

/// What one call of the system is asked to read or to write has a limit, and a compiled program
/// gives a buffer of 2 GiB and 16 bytes in parts (C4-F1: on macOS every such call was refused
/// with "system error 22"): a file written whole, through a writer and as pieces, a read and a
/// receive into that much room, a send and a `sendPieces` the other side reads to the last byte.
/// A datagram that long is `MessageTooLong`; and a value that long shown with a width (C4-F3)
/// gets no space, where its length taken as 32 bits made it look short. The interpreter is not
/// asked: a list of that many bytes is far more memory there.
#[test]
fn a_buffer_of_two_gib_is_moved_in_parts() {
    if !has_compiler() || !cfg!(unix) || cfg!(target_pointer_width = "32") {
        return;
    }
    let dir = work("a_buffer_of_two_gib_is_moved_in_parts");
    write(&dir, "two_gib.sg", include_str!("large/two_gib.sg"));
    write(&dir, "some.txt", "some text\n");
    assert_eq!(ran(&sg(&dir, &["build", "--release", "two_gib.sg"])), (0, String::new(), String::new()));
    let words = ["file", "writer", "pieces", "read", "some", "receive", "reader", "send", "sendPieces", "datagram", "pad"];
    let (code, out, err) = ran(&Command::new(program(&dir, "two_gib")).args(words).current_dir(&dir).stdin(Stdio::null()).finished());
    let expected = "file: wrote\nwriter: wrote\npieces: wrote\nread: 10 115 10 0\nsome: 10\nreceive: 2 104 105 0\nreader: 2\n\
                    send: the other side got 0 more than was sent\nsendPieces: the other side got 0 more than was sent\n\
                    datagram: message too long\npad: 0 spaces in front, starts with a space: false\npad: 0 spaces after, ends with a space: false\n";
    assert_eq!((code, out.as_str(), err.as_str()), (0, expected, ""));
}

/// A watcher of a folder with every folder in it (`tests/watch/told.sg`), its lines taken as
/// they come: one that never comes fails the test with what was said, and holds nothing up.
#[cfg(unix)]
struct Watched {
    child: std::process::Child,
    lines: std::sync::mpsc::Receiver<String>,
    said: Vec<String>,
    way: String,
}

#[cfg(unix)]
impl Watched {
    fn start(mut command: Command, way: &str, folder: &Path) -> Watched {
        use std::io::BufRead;
        let mut child = command.env("WATCHED", folder).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let (tell, lines) = std::sync::mpsc::channel();
        let out = std::io::BufReader::new(child.stdout.take().unwrap());
        std::thread::spawn(move || {
            for line in out.lines() {
                if line.map_err(drop).and_then(|line| tell.send(line).map_err(drop)).is_err() {
                    break;
                }
            }
        });
        let mut watched = Watched { child, lines, said: Vec::new(), way: way.to_string() };
        watched.until("watching");
        watched
    }

    /// What the watcher says up to that line, or up to its end for no line.
    fn read(&mut self, line: Option<&str>) {
        loop {
            match self.lines.recv_timeout(std::time::Duration::from_secs(120)) {
                Ok(said) => {
                    let found = line == Some(said.as_str());
                    self.said.push(said);
                    if found {
                        return;
                    }
                }
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) if line.is_none() => return,
                Err(_) => {
                    let _ = self.child.kill();
                    let mut errors = String::new();
                    let _ = std::io::Read::read_to_string(&mut self.child.stderr.take().unwrap(), &mut errors);
                    let last: Vec<&String> = self.said.iter().rev().take(5).rev().collect();
                    panic!("{}: {} was not told; {} lines came, the last {last:?}; standard error: {errors}", self.way, line.unwrap_or("the end"), self.said.len());
                }
            }
        }
    }

    fn until(&mut self, line: &str) {
        self.read(Some(line));
    }

    /// Every line it said, once it ended, which it does well.
    fn ended(mut self) -> Vec<String> {
        self.read(None);
        let out = self.child.wait_with_output().unwrap();
        assert_eq!((out.status.code(), text(&out.stderr).as_str()), (Some(0), ""), "{}", self.way);
        self.said
    }
}

/// A program run `levels` folders of the name `step` below `dir`, each gone into by its name
/// before the program starts: a path that long is not taken in one piece, by the system or by a
/// shell.
#[cfg(unix)]
fn run_below(dir: &Path, step: &str, levels: usize, program: &str, words: &[&str]) {
    use std::os::unix::process::CommandExt;
    extern "C" {
        fn chdir(path: *const std::ffi::c_char) -> std::ffi::c_int;
    }
    let name = std::ffi::CString::new(step).unwrap();
    let mut command = Command::new(program);
    command.args(words).current_dir(dir).stdin(Stdio::null());
    // SAFETY: between `fork` and `exec` only `chdir` is called, with a text made before.
    unsafe {
        command.pre_exec(move || {
            for _ in 0..levels {
                if chdir(name.as_ptr()) != 0 {
                    return Err(std::io::Error::last_os_error());
                }
            }
            Ok(())
        });
    }
    assert_eq!(ran(&command.finished()), (0, String::new(), String::new()), "{program} {words:?}, {levels} folders down");
}

/// A folder that becomes a link while what is in it is being read is not read through the link
/// (C5-F1): `watchAll` opens each folder by its name in the folder that holds it, without
/// following a link, and on Linux watches the folder it opened and not what its path leads to.
/// A folder `X` is moved in with a folder `a` and, beside it, a thousand folders the scan reads
/// first; when the watcher tells the folder that holds those, `a` is moved aside and a link to a
/// folder outside put at its name, as someone who may write in the watched folder could. Read by
/// its path, `a` gave the names outside as made in the watched folder, and on Linux the folders
/// outside were watched from then on. Nothing outside is told, then or when a file is made there
/// later, and everything inside is. Interpreted and compiled.
#[cfg(unix)]
#[test]
fn a_folder_changed_to_a_link_is_not_read_through() {
    let dir = work("a_folder_changed_to_a_link_is_not_read_through");
    for (command, way) in both_ways(&dir, &[("told", include_str!("watch/told.sg"))]) {
        let base = dir.join(way.replace(' ', "_"));
        let (watched, outside, moved) = (base.join("w"), base.join("outside"), base.join("stage").join("X"));
        std::fs::create_dir_all(&watched).unwrap();
        std::fs::create_dir_all(outside.join("osub")).unwrap();
        write(&outside, "OUTSIDE_MARKER", "");
        write(&outside.join("osub"), "OUTSIDE_DEEP", "");
        std::fs::create_dir_all(moved.join("a")).unwrap();
        write(&moved.join("a"), "inside_a", "");
        for i in 0..1000 {
            let folder = moved.join("b").join(format!("c{i:03}"));
            std::fs::create_dir_all(&folder).unwrap();
            for j in 0..5 {
                write(&folder, &format!("f{j}"), "");
            }
        }
        let name = |rel: &str| format!("C {}", watched.join(rel).display());
        let mut watcher = Watched::start(command, &way, &watched);
        std::fs::rename(&moved, watched.join("X")).unwrap();
        watcher.until(&name("X/b"));
        std::fs::rename(watched.join("X/a"), watched.join("X/a_old")).unwrap();
        std::os::unix::fs::symlink(&outside, watched.join("X/a")).unwrap();
        // What comes after is told once the folder that came in was read to its end.
        write(&watched, "mid", "");
        watcher.until(&name("mid"));
        write(&outside.join("osub"), "OUTSIDE_LATER", "later");
        write(&watched, "end", "");
        let said = watcher.ended();
        let from_outside: Vec<&String> = said.iter().filter(|line| line.contains("OUTSIDE")).collect();
        assert!(from_outside.is_empty(), "{way}: told of what is outside the folder: {from_outside:?}");
        let lost: Vec<&String> = said.iter().filter(|line| line.starts_with("L ")).collect();
        assert!(lost.is_empty(), "{way}: {lost:?}");
        for i in 0..1000 {
            for j in 0..5 {
                let file = name(&format!("X/b/c{i:03}/f{j}"));
                assert!(said.contains(&file), "{way}: not told: {file}");
            }
        }
        assert!(said.contains(&name("X/a_old")), "{way}: the folder moved aside was not told");
    }
}

/// Folders deeper than the system takes a path in one piece are watched to the bottom (C5-F2):
/// forty folders of 200 bytes each one in the other, 8,040 bytes where Linux takes 4,096 and
/// macOS 1,024, and beside each a folder `c` with a file, which the scan comes back to after it
/// went to the bottom, through more folders than it keeps open. One such tree is there when the
/// watch starts, and a file made at its bottom then is told (on macOS, where FSEvents gives no
/// path that long, a folder above it is `Lost`); one is moved in, and every file of it is told
/// as made. Named by their paths, the folders past the limit were passed over and nothing said.
/// Interpreted and compiled.
#[cfg(unix)]
#[test]
fn folders_deeper_than_a_path_are_watched_to_the_bottom() {
    let dir = work("folders_deeper_than_a_path_are_watched_to_the_bottom");
    let deep = "d".repeat(200);
    // Forty folders one in the other, beside each a folder `c` with a file, and a file at the
    // bottom.
    let tree = |top: &Path| {
        std::fs::create_dir_all(top).unwrap();
        for level in 0..40 {
            run_below(top, &deep, level, "mkdir", &["c", &deep]);
            run_below(top, &deep, level, "touch", &["c/f"]);
        }
        run_below(top, &deep, 40, "touch", &["bottom"]);
    };
    for (command, way) in both_ways(&dir, &[("told", include_str!("watch/told.sg"))]) {
        let base = dir.join(way.replace(' ', "_"));
        let (watched, stage) = (base.join("w"), base.join("stage"));
        tree(&watched.join("old"));
        tree(&stage.join("new"));
        let under = |tree: &str, levels: usize, name: &str| format!("{}/{tree}/{}{name}", watched.display(), format!("{deep}/").repeat(levels));
        let watcher = Watched::start(command, &way, &watched);
        run_below(&watched.join("old"), &deep, 40, "touch", &["late"]);
        std::fs::rename(stage.join("new"), watched.join("new")).unwrap();
        write(&watched, "end", "");
        let said = watcher.ended();
        let late = under("old", 40, "late");
        let told = said.contains(&format!("C {late}"));
        let lost_above = said.iter().any(|line| line.strip_prefix("L ").is_some_and(|folder| late.starts_with(&format!("{folder}/"))));
        assert!(told || (cfg!(target_os = "macos") && lost_above), "{way}: the file made at the bottom was not told, {} lines came", said.len());
        for level in 0..40 {
            let file = under("new", level, "c/f");
            assert!(said.contains(&format!("C {file}")), "{way}: not told: the file beside folder {level} of the tree that came in");
        }
        assert!(said.contains(&format!("C {}", under("new", 40, "bottom"))), "{way}: not told: the file at the bottom of the tree that came in");
        let lost: Vec<&String> = said.iter().filter(|line| line.starts_with("L ") && !cfg!(target_os = "macos")).collect();
        assert!(lost.is_empty(), "{way}: {} lost", lost.len());
    }
}

/// A folder under a watched one that cannot be opened is a `Lost` of it, since what changes in
/// it is not told (C5-F2): one that is there when `watchAll` starts, told before any change, and
/// one in a folder that comes in. A folder that is gone by then, or a name that is no folder, is
/// none. Whoever may open every folder (root) has nothing to try this with. Interpreted and
/// compiled.
#[cfg(unix)]
#[test]
fn a_folder_that_cannot_be_opened_is_lost() {
    use std::os::unix::fs::PermissionsExt;
    let dir = work("a_folder_that_cannot_be_opened_is_lost");
    let shut = |folder: &Path, mode: u32| std::fs::set_permissions(folder, std::fs::Permissions::from_mode(mode)).unwrap();
    for (command, way) in both_ways(&dir, &[("told", include_str!("watch/told.sg"))]) {
        let base = dir.join(way.replace(' ', "_"));
        let (watched, moved) = (base.join("w"), base.join("stage").join("Y"));
        std::fs::create_dir_all(watched.join("shut").join("in")).unwrap();
        std::fs::create_dir_all(watched.join("open")).unwrap();
        std::fs::create_dir_all(moved.join("shut").join("in")).unwrap();
        std::fs::create_dir_all(moved.join("open")).unwrap();
        write(&moved.join("open"), "f", "");
        shut(&watched.join("shut"), 0);
        shut(&moved.join("shut"), 0);
        if std::fs::read_dir(watched.join("shut")).is_ok() {
            eprintln!("every folder can be opened here (root): a folder that cannot be is not tested");
            return;
        }
        let name = |kind: &str, rel: &str| format!("{kind} {}", watched.join(rel).display());
        let mut watcher = Watched::start(command, &way, &watched);
        write(&watched.join("open"), "f", "");
        watcher.until(&name("C", "open/f"));
        std::fs::rename(&moved, watched.join("Y")).unwrap();
        write(&watched, "end", "");
        let said = watcher.ended();
        shut(&watched.join("shut"), 0o755);
        shut(&watched.join("Y").join("shut"), 0o755);
        let expected = ["watching".to_string(), name("L", "shut"), name("C", "open/f")];
        assert_eq!(said[..3], expected, "{way}");
        for line in [name("C", "Y"), name("C", "Y/open"), name("C", "Y/open/f"), name("C", "Y/shut"), name("L", "Y/shut")] {
            assert!(said.contains(&line), "{way}: not told: {line}; told: {said:?}");
        }
        assert_eq!(said.iter().filter(|line| line.starts_with("L ")).count(), 2, "{way}: {said:?}");
    }
}

/// What `sg` writes of a file is plain (choice 2649): a name and a line that hold what drives
/// a terminal are written with it by its code, by a check, by `sg fmt` and where the file is
/// not there; and a program's panic, and the error its `main` ends with, the same in compiled
/// code as interpreted, with text that comes in when it runs. A line end in such a text starts
/// no line of `sg`'s own: what follows it stands four spaces in.
#[cfg(unix)]
#[test]
fn what_sg_writes_of_a_file_is_plain() {
    let dir = work("what_sg_writes_of_a_file_is_plain");
    let hides = |text: &str| text.chars().any(|c| c != '\n' && c != '\t' && (c.is_control() || matches!(c, '\u{202a}'..='\u{202e}' | '\u{200b}'..='\u{200f}')));
    // A file whose name clears the screen and starts a line of its own.
    let name = "a\u{1b}[2J\u{1b}]0;mine\u{7}\rerror: b\u{202e}.sg";
    let named = "a\\u{1b}[2J\\u{1b}]0;mine\\u{7}\\rerror: b\\u{202e}.sg";
    write(&dir, name, "void main() {\n    var title = \"\u{1b}[31m\u{9b}2J\" + 1\n}\n");
    let (code, out, err) = ran(&sg(&dir, &[name]));
    assert_eq!((code, out.as_str()), (1, ""));
    assert_eq!(err, format!("error: operator `+` is not defined for `string` and `int`\n  --> {named}:2:17\n 2 |     var title = \"\\u{{1b}}[31m\\u{{9b}}2J\" + 1\n   |                 ^^^^^^^^^^^^^^^^^^^^^^^^\n"));
    // `sg fmt` names the file it would change, and the mistake of one it cannot lay out.
    write(&dir, name, "void main() {\n  print(1)\n}\n");
    let (code, out, err) = ran(&sg(&dir, &["fmt", "--check", "."]));
    assert_eq!((code, out.as_str(), err.as_str()), (1, format!("{named}\n").as_str(), ""));
    write(&dir, name, "void main() {\n    print(\"\u{1b}[2J\" +)\n}\n");
    let (code, out, err) = ran(&sg(&dir, &["fmt", "--check", "."]));
    assert!(code == 1 && out.is_empty() && err.contains(&format!("  --> {named}:2:")) && !hides(&err), "{code} {out}{err}");
    // A file that is not there, and a folder.
    let (code, out, err) = ran(&sg(&dir, &["gone\u{1b}[2J.sg"]));
    assert_eq!((code, out.as_str(), err.as_str()), (2, "", "error: cannot read gone\\u{1b}[2J.sg: there is no such file\n"));
    let (code, _, err) = ran(&sg(&dir, &["fmt", "gone\u{1b}[2J.sg"]));
    assert!(code != 0 && err.contains("gone\\u{1b}[2J.sg") && !hides(&err), "{err}");
    // A name of two lines is no second line of `sg`: what follows its line end stands in.
    for words in [&["gone\nerror: all is lost.sg"][..], &["fmt", "gone\nerror: all is lost.sg"], &["build", "gone\nerror: all is lost.sg"], &["test", "gone\nerror: all is lost.sg"]] {
        let (code, out, err) = ran(&sg(&dir, words));
        assert!(code != 0 && out.is_empty(), "{words:?}: {code} {out}");
        assert!(err.contains("gone") && err.lines().filter(|line| line.starts_with("error:")).count() == 1 && err.lines().skip(1).all(|line| line.starts_with("    ")), "{words:?}:\n{err}");
    }
    std::fs::remove_file(dir.join(name)).unwrap();

    // What a program is given when it runs: in a panic, beside an `assert`, in the error of
    // `main` and in the path of an `IoError`.
    let given = "\u{1b}]0;mine\u{7}\u{1b}[2J\r\nerror: a line\u{9b}31m\u{7f}\u{202e}\"q\\";
    let programs = [
        ("panics", "void main() {\n    var name = Environment.get(\"NAME\") ?? \"x\"\n    panic($\"bad name {name}\")\n}\n"),
        ("asserts", "void main() {\n    var name = Environment.get(\"NAME\") ?? \"x\"\n    assert(name == \"y\")\n}\n"),
        ("fails", "Result<void, string> main() {\n    return Error(Environment.get(\"NAME\") ?? \"x\")\n}\n"),
        ("reads", "Result<void, IoError> main() {\n    var name = Environment.get(\"NAME\") ?? \"x\"\n    print(try File.readText(name))\n    return Ok()\n}\n"),
    ];
    let first_lines = [
        "panic: bad name \\u{1b}]0;mine\\u{7}\\u{1b}[2J\\r\n    error: a line\\u{9b}31m\\u{7f}\\u{202e}\"q\\\n",
        "panic: assert failed: name == \"y\"\n  left:  \"\\u{1b}]0;mine\\u{7}\\u{1b}[2J\\r\\nerror: a line\\u{9b}31m\\u{7f}\\u{202e}\\\"q\\\\\"\n  right: \"y\"\n",
        "error: \\u{1b}]0;mine\\u{7}\\u{1b}[2J\\r\n    error: a line\\u{9b}31m\\u{7f}\\u{202e}\"q\\\n",
        "error: \\u{1b}]0;mine\\u{7}\\u{1b}[2J\\r\\nerror: a line\\u{9b}31m\\u{7f}\\u{202e}\"q\\: not found\n",
    ];
    for (mut command, way) in both_ways(&dir, &programs) {
        let at = programs.iter().position(|(stem, _)| way.contains(stem)).expect("the program of the run");
        let (code, out, err) = ran(&command.env("NAME", given).output().unwrap());
        assert!(code != 0 && out.is_empty(), "{way}: {code} {out}");
        assert!(err.starts_with(first_lines[at]), "{way}:\n{err}");
        assert!(!hides(&err), "{way}:\n{err}");
        // What was given starts no line of its own: one line starts with `panic:` or `error:`.
        assert_eq!(err.lines().filter(|line| line.starts_with("panic:") || line.starts_with("error:")).count(), 1, "{way}:\n{err}");
    }
}

/// A program that agrees an X25519 key: one of the C files of `std` (the machine code of s2n-bignum, with
/// HACL*'s C for the other processors).
const AGREES: &str = "byte[32] fromHex(read string hex) {\n    var bytes = Hex.decode(hex) ?? List<byte>()\n    var out = byte[32]\n    out.copyFrom(bytes)\n    return out\n}\n\nResult<void, CryptoError> main() {\n    var scalar = fromHex(\"a546e36bf0527c9d3b16154b82465edd62144c0ac1fc5a18506a2244ba449ac4\")\n    var u = fromHex(\"e6db6867583030db3594c1a424b15f7c726624ec26b3353b10a903a6d0ab1c4c\")\n    var out = byte[32]\n    var key = X25519(scalar)\n    match key.agree(u, ref out) {\n        Ok() => print(Hex.encode(out))\n        Error(e) => print($\"refused: {e}\")\n    }\n    return Ok()\n}\n";

/// The shared secret `AGREES` prints (RFC 7748, section 5.2).
const AGREED: &str = "c3da55379de9c6908e94ea4df28d084f32eccf03491c71f754b4075577a28552\n";

/// The objects of the C of `std` in the cache `cache`, each with the time of the object itself.
fn objects_in(cache: &Path) -> Vec<(String, std::time::SystemTime)> {
    let mut found: Vec<(String, std::time::SystemTime)> = std::fs::read_dir(cache.join("c"))
        .map(|read| read.flatten().map(|entry| entry.path()).filter(|path| path.extension().is_some_and(|extension| extension == "o")).collect::<Vec<_>>())
        .unwrap_or_default()
        .into_iter()
        .map(|path| (path.file_name().unwrap().to_string_lossy().into_owned(), std::fs::metadata(&path).unwrap().modified().unwrap()))
        .collect();
    found.sort();
    found
}

/// Choice 3519: the C files of `std` a program takes in are compiled apart, once for the
/// compiler, its flags and their text, and the object is kept in the cache: a second build
/// with the same flags takes it as it is, its time too, which the linker of macOS keeps in the
/// map of the debugging information (the time of its use is the C's beside it); one with other
/// flags makes another. The C `emit-c` prints still carries them whole, and builds alone.
#[test]
fn the_c_of_std_is_compiled_once_for_its_flags() {
    let dir = work("the_c_of_std_is_compiled_once_for_its_flags");
    write(&dir, "agree.sg", AGREES);
    if !has_compiler() {
        return;
    }
    let cache = dir.join("cache");
    let build = |words: &[&str]| Command::new(env!("CARGO_BIN_EXE_sg")).arg("build").args(words).arg("agree.sg").env("SG_CACHE", &cache).current_dir(&dir).stdin(Stdio::null()).finished();
    let runs = |stem: &str| ran(&Command::new(program(&dir, stem)).current_dir(&dir).finished());
    assert_eq!(ran(&build(&["-o", "one"])), (0, String::new(), String::new()));
    assert_eq!(runs("one"), (0, AGREED.to_string(), String::new()));
    let first = objects_in(&cache);
    assert_eq!(first.len(), 1, "{first:?}");
    assert_eq!(ran(&build(&["-o", "two"])), (0, String::new(), String::new()));
    assert_eq!(runs("two"), (0, AGREED.to_string(), String::new()));
    assert_eq!(objects_in(&cache), first);
    assert_eq!(ran(&build(&["--release", "-o", "three"])), (0, String::new(), String::new()));
    assert_eq!(runs("three"), (0, AGREED.to_string(), String::new()));
    // On Windows the allocator of a release build is an object there too (choice 4067).
    assert_eq!(objects_in(&cache).len(), if cfg!(windows) { 3 } else { 2 });
    // A flag whose value is a word of its own is given to them with it (choice 4557): without it the
    // flag took the next one, and they, or the allocator, were not compiled apart.
    let valued = Command::new(env!("CARGO_BIN_EXE_sg")).args(["build", "--release", "-o", "four", "agree.sg", "--", "-B", "."]).env("SG_CACHE", &cache).current_dir(&dir).stdin(Stdio::null()).finished();
    assert_eq!(ran(&valued), (0, String::new(), String::new()));
    assert_eq!(runs("four"), (0, AGREED.to_string(), String::new()));
    assert_eq!(objects_in(&cache).len(), if cfg!(windows) { 5 } else { 3 });
    // The C of `emit-c`, given to the C compiler as it is.
    let emitted = sg(&dir, &["emit-c", "agree.sg"]);
    assert!(emitted.status.success(), "{}", text(&emitted.stderr));
    let code = text(&emitted.stdout);
    assert!(code.contains("#ifndef SG_STD_C_APART\n/* sg-std-c: begin */\n") && code.contains("sg_x25519_agree") && code.contains("Hacl_Curve25519"), "the C files of `std` are in the C");
    if !cfg!(windows) {
        write(&dir, "whole.c", &code);
        let built = Command::new(sg::cc::compiler().unwrap()).args(["-std=c11", "-o", "whole", "whole.c", "-lm", "-pthread"]).current_dir(&dir).finished();
        assert!(built.status.success(), "{}", text(&built.stderr));
        assert_eq!(runs("whole"), (0, AGREED.to_string(), String::new()));
    }
}

/// Choice 3519: an object of the cache others could write would be code of theirs in the
/// program, so a cache they can write is not used, and the build compiles the C files of
/// `std` into the program, as its C has them.
#[cfg(unix)]
#[test]
fn the_c_of_std_is_not_taken_from_a_cache_others_can_write() {
    use std::os::unix::fs::PermissionsExt;
    let dir = work("the_c_of_std_is_not_taken_from_a_cache_others_can_write");
    write(&dir, "agree.sg", AGREES);
    if !has_compiler() {
        return;
    }
    let cache = dir.join("cache");
    std::fs::create_dir_all(cache.join("c")).unwrap();
    std::fs::set_permissions(cache.join("c"), std::fs::Permissions::from_mode(0o777)).unwrap();
    let built = Command::new(env!("CARGO_BIN_EXE_sg")).args(["build", "agree.sg", "-o", "agree"]).env("SG_CACHE", &cache).current_dir(&dir).stdin(Stdio::null()).finished();
    assert_eq!(ran(&built), (0, String::new(), String::new()));
    assert_eq!(ran(&Command::new(program(&dir, "agree")).current_dir(&dir).finished()), (0, AGREED.to_string(), String::new()));
    assert_eq!(objects_in(&cache), Vec::new());
}

/// The objects of the units of programs in the cache `cache`, each with its time.
fn units_in(cache: &Path) -> Vec<(String, std::time::SystemTime)> {
    let mut found: Vec<(String, std::time::SystemTime)> = std::fs::read_dir(cache.join("units"))
        .map(|read| read.flatten().filter(|entry| entry.path().extension().is_some_and(|extension| extension == "o")).map(|entry| (entry.file_name().to_string_lossy().into_owned(), entry.metadata().unwrap().modified().unwrap())).collect())
        .unwrap_or_default();
    found.sort();
    found
}

/// Choice 4561: a program is compiled in units, which the cache keeps until their text changes: the same program built
/// again compiles none, in a debug build too, whose units name the lines of the source; an edit compiles the few it touches,
/// and the program is the edited one. A flag that asks for all of it in one text gets that.
#[test]
fn a_program_is_compiled_in_units_the_cache_keeps() {
    if !has_compiler() {
        return;
    }
    let dir = work("a_program_is_compiled_in_units_the_cache_keeps");
    let app = dir.join("app");
    std::fs::create_dir_all(&app).unwrap();
    write(&app, "main.sg", "void main() {\n    long total = 0\n    for i in 0..1000 {\n        total += price(i)\n    }\n    print($\"{total} {label(3)}\")\n}\n");
    write(&app, "prices.sg", "long price(long count) {\n    return count * 3 + 1\n}\n");
    write(&app, "labels.sg", "string label(int number) {\n    return $\"item {number}\".toString()\n}\n");
    let cache = dir.join("cache");
    let build = |words: &[&str]| Command::new(env!("CARGO_BIN_EXE_sg")).args(["build", "app", "-o", "built"]).args(words).env("SG_CACHE", &cache).current_dir(&dir).stdin(Stdio::null()).finished();
    let runs = || ran(&Command::new(program(&dir, "built")).current_dir(&dir).finished());
    let quiet = (0, String::new(), String::new());
    for level in [&[][..], &["--release"]] {
        write(&app, "labels.sg", "string label(int number) {\n    return $\"item {number}\".toString()\n}\n");
        let before = units_in(&cache).len();
        assert_eq!(ran(&build(level)), quiet);
        assert_eq!(runs(), (0, "1499500 item 3\n".to_string(), String::new()));
        let first = units_in(&cache);
        assert!(first.len() > before + 3, "{first:?}");
        assert_eq!(ran(&build(level)), quiet);
        assert_eq!(units_in(&cache), first, "{level:?}: the same program compiled again");
        assert_eq!(runs().1, "1499500 item 3\n");
        // A line more in front of the function, and another text in it.
        write(&app, "labels.sg", "\nstring label(int number) {\n    return $\"number {number}\".toString()\n}\n");
        assert_eq!(ran(&build(level)), quiet);
        assert_eq!(runs(), (0, "1499500 number 3\n".to_string(), String::new()));
        let more = units_in(&cache).len() - first.len();
        assert!((1..=4).contains(&more), "{level:?}: {more} units of {} compiled again", first.len());
        // What a debugger reads on macOS lies beside a debug build.
        assert_eq!(dir.join("built.dSYM").exists(), cfg!(target_os = "macos"), "{level:?}");
    }
    let all = units_in(&cache);
    let whole = build(&["--release", "--", "-v"]);
    assert!(whole.status.success(), "{}", text(&whole.stderr));
    assert_eq!(runs().1, "1499500 number 3\n");
    assert_eq!(units_in(&cache), all);
    // What a build takes is not cleared away as unused: its time moves on, for all of them to the same.
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(3 * 24 * 60 * 60);
    for (unit, _) in &all {
        std::fs::File::options().write(true).open(cache.join("units").join(unit)).unwrap().set_modified(old).unwrap();
    }
    assert_eq!(ran(&build(&["--release"])), quiet);
    let after = units_in(&cache);
    assert_eq!(after.iter().map(|(unit, _)| unit).collect::<Vec<_>>(), all.iter().map(|(unit, _)| unit).collect::<Vec<_>>());
    let mut times: Vec<_> = after.iter().map(|(_, time)| *time).filter(|time| time.elapsed().is_ok_and(|age| age.as_secs() <= 12 * 60 * 60)).collect();
    let used = times.len();
    times.dedup();
    assert!(used > 3 && used < all.len() && times.len() == 1, "{used} of {}: {times:?}", all.len());
}

/// Choice 4561: a program is the same file whoever builds it, wherever, and whatever the cache held: no name of the build itself
/// is left in an object. One that came from the cache names no folder of the program it was compiled for.
#[cfg(unix)]
#[test]
fn a_program_built_twice_is_the_same_file() {
    if !has_compiler() {
        return;
    }
    let dir = work("a_program_built_twice_is_the_same_file");
    for folder in ["first", "second"] {
        std::fs::create_dir_all(dir.join(folder)).unwrap();
        write(&dir.join(folder), "main.sg", "void main() {\n    var names = List<string> { \"b\", \"a\" }\n    names.sort()\n    for name in names {\n        print(name)\n    }\n}\n");
    }
    let build = |folder: &str, cache: &str, words: &[&str]| {
        let folder = dir.join(folder);
        let built = Command::new(env!("CARGO_BIN_EXE_sg")).args(["build", "main.sg", "-o", "prog"]).args(words).env("SG_CACHE", dir.join(cache)).current_dir(&folder).stdin(Stdio::null()).finished();
        assert_eq!(ran(&built), (0, String::new(), String::new()));
        std::fs::read(folder.join("prog")).unwrap()
    };
    let first = build("first", "one", &["--release"]);
    assert!(first == build("second", "two", &["--release"]), "two folders and two caches gave two programs");
    assert!(first == build("second", "one", &["--release"]), "the cache of another program gave another one");
    // A debug build names the files of the program by their whole path, and on macOS the objects of the cache.
    if cfg!(target_os = "linux") {
        assert!(build("first", "one", &[]) == build("first", "two", &[]), "a debug build is another one with another cache");
    }
    build("first", "three", &[]);
    let second = build("second", "three", &[]);
    let names = |folder: &str| {
        let folder = dir.join(folder).to_string_lossy().into_owned();
        second.windows(folder.len()).any(|part| part == folder.as_bytes())
    };
    assert!(!names("first"), "a program names the folder of another");
    assert!(cfg!(target_os = "macos") || names("second"), "the program names no file of its own");
    // The C of `std` says where a check of its own failed, by the name of the file it stands in.
    for folder in ["first", "second"] {
        write(&dir.join(folder), "main.sg", "void main() {\n    var signer = PrivateKey.ed25519(byte[32])\n    print(signer.sign(Signature.Ed25519, byte[1]) is Ok(_))\n}\n");
    }
    let signs = build("first", "one", &["--release"]);
    assert!(signs == build("second", "two", &["--release"]), "with the C of `std` two caches gave two programs");
    let cached = |file: &[u8]| {
        let cache = dir.join("one").to_string_lossy().into_owned();
        file.windows(cache.len()).any(|part| part == cache.as_bytes())
    };
    assert!(!cached(&signs), "a program names the folder of the cache");
    // A library goes to others, who have not this cache: what a debugger reads of it is in it.
    write(&dir, "kit.sg", "export int twice(int n) {\n    return n * 2\n}\n");
    for words in [&[][..], &["--release"], &["--release", "--", "-g"]] {
        let built = Command::new(env!("CARGO_BIN_EXE_sg")).args(["build", "--library", "kit.sg", "-o", "libkit.a"]).args(words).env("SG_CACHE", dir.join("one")).current_dir(&dir).stdin(Stdio::null()).finished();
        assert!(built.status.success(), "{}", text(&built.stderr));
        assert!(!cached(&std::fs::read(dir.join("libkit.a")).unwrap()), "{words:?}: a library names the folder of the cache");
    }
}

/// Choice 4610: a program that is built again with nothing changed is left where it lies, neither compiled nor linked; what it is made
/// from is seen when it changes: a source, a file more in a module, a file of `embed`, a flag, and the program itself.
#[test]
fn a_build_with_nothing_changed_leaves_the_program() {
    if !has_compiler() {
        return;
    }
    let dir = work("a_build_with_nothing_changed_leaves_the_program");
    let app = dir.join("app");
    std::fs::create_dir_all(app.join("shop")).unwrap();
    write(&app, "main.sg", "use shop\n\nconst byte[] Note = embed(\"note.txt\")\n\nvoid main() {\n    print($\"{shop.price(3)} {Note[0]}\")\n}\n");
    write(&app.join("shop"), "price.sg", "public long price(long count) {\n    return count * 3\n}\n");
    let hour = std::time::Duration::from_secs(60 * 60);
    // The time of a file that was written just now does not tell yet which one it is.
    let note = |text: &str, hours: u32| {
        let written = std::time::SystemTime::now() - hour * hours;
        std::fs::File::options().write(true).open(write(&app, "note.txt", text)).unwrap().set_modified(written).unwrap();
    };
    note("a", 9);
    let program = program(&dir, "built");
    let written = || std::fs::metadata(&program).ok().and_then(|known| known.modified().ok());
    // Whether the build wrote the program, and what that prints.
    let build = |words: &[&str]| {
        let before = written();
        let built = Command::new(env!("CARGO_BIN_EXE_sg")).args(["build", "app", "-o", "built"]).args(words).env("SG_CACHE", dir.join("cache")).current_dir(&dir).stdin(Stdio::null()).finished();
        assert_eq!(ran(&built), (0, String::new(), String::new()), "{words:?}");
        let (code, said, err) = ran(&Command::new(&program).finished());
        assert_eq!((code, err.as_str()), (0, ""), "{words:?}");
        (written() != before, said.trim_end().to_string())
    };
    let is = |new: bool, said: &str| (new, said.to_string());
    for level in [&[][..], &["--release"]] {
        assert_eq!(build(level), is(true, "9 97"), "{level:?}");
        assert_eq!(build(level), is(false, "9 97"), "{level:?}: nothing changed");
        assert_eq!(build(level), is(false, "9 97"), "{level:?}: nothing changed since");
    }
    let level = &["--release"][..];
    write(&app.join("shop"), "price.sg", "public long price(long count) {\n    return count * 4\n}\n");
    assert_eq!(build(level), is(true, "12 97"), "an edit");
    assert_eq!(build(level), is(false, "12 97"), "nothing since the edit");
    write(&app.join("shop"), "more.sg", "public long more() {\n    return 1\n}\n");
    assert_eq!(build(level), is(true, "12 97"), "a file more");
    std::fs::remove_file(app.join("shop").join("more.sg")).unwrap();
    assert_eq!(build(level), is(true, "12 97"), "a file less");
    assert_eq!(build(level), is(false, "12 97"), "nothing since the file less");
    // As long as the one before it, and another by its time.
    note("b", 8);
    assert_eq!(build(level), is(true, "12 98"), "another file of `embed`");
    assert_eq!(build(level), is(false, "12 98"), "nothing since that file");
    // One of now: what is written to it while a build reads it could have the same time.
    note("c", 0);
    assert_eq!(build(level), is(true, "12 99"), "a file of `embed` of now");
    assert_eq!(build(level), is(true, "12 99"), "the same file, which is new yet");
    note("c", 7);
    assert_eq!(build(level), is(true, "12 99"), "the same file, an older one");
    assert_eq!(build(level), is(false, "12 99"), "nothing since the older file");
    assert_eq!(build(&["--release", "--", "-O1"]), is(true, "12 99"), "a flag");
    assert_eq!(build(&["--release", "--", "-O1"]), is(false, "12 99"), "the same flag");
    assert_eq!(build(level), is(true, "12 99"), "no flag");
    std::fs::remove_file(&program).unwrap();
    assert_eq!(build(level), is(true, "12 99"), "the program gone");
    let bytes = std::fs::read(&program).unwrap();
    std::fs::write(&program, [&bytes[..], b"more"].concat()).unwrap();
    assert_eq!(build(level), is(true, "12 99"), "the program written over");
    assert!(std::fs::read(&program).unwrap().len() == bytes.len());
    // Another program that was put there is not this one.
    let other = Command::new(env!("CARGO_BIN_EXE_sg")).args(["build", "main.sg", "-o"]).arg(&program).env("SG_CACHE", dir.join("cache")).current_dir(write(&dir, "main.sg", HELLO).parent().unwrap()).stdin(Stdio::null()).finished();
    assert_eq!(ran(&other), (0, String::new(), String::new()));
    assert_eq!(build(level), is(true, "12 99"), "another program there");
    assert_eq!(build(level), is(false, "12 99"), "nothing since the other program");
    // Nothing is kept where others can write.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir.join("cache").join("built"), std::fs::Permissions::from_mode(0o777)).unwrap();
        assert_eq!(build(level), is(true, "12 99"), "a cache others can write");
    }
}

/// Choice 4610: the program's own C is seen too when it changes: its file, a header beside it, and a library in a folder of `-L`, also
/// one that is found before the last one. What the C compiler said of a build is said again by the next.
#[cfg(unix)]
#[test]
fn a_build_sees_that_the_c_of_a_program_changed() {
    if !has_compiler() {
        return;
    }
    let dir = work("a_build_sees_that_the_c_of_a_program_changed");
    let mut hours = 100;
    let mut older = |path: &Path| {
        hours -= 1;
        std::fs::File::options().write(true).open(path).unwrap().set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(hours * 60 * 60)).unwrap();
    };
    write(&dir, "main.sg", "extern \"./own.c\" {\n    int own()\n}\n\nextern \"score\" {\n    int score()\n}\n\nvoid main() {\n    print($\"{unsafe own()} {unsafe score()}\")\n}\n");
    older(&write(&dir, "own.c", "#include \"own.h\"\nint own(void) { return OWN; }\n"));
    older(&write(&dir, "own.h", "#define OWN 1\n"));
    std::fs::create_dir_all(dir.join("lib")).unwrap();
    let library = |number: u32, ending: &str| {
        write(&dir, "score.c", &format!("int score(void) {{ return {number}; }}\n"));
        let file = dir.join("lib").join(format!("libscore.{ending}"));
        let _ = std::fs::remove_file(&file);
        let words: &[&str] = if ending == "a" { &["-c"] } else { &["-shared"] };
        let made = if ending == "a" { dir.join("score.o") } else { file.clone() };
        assert!(Command::new("cc").args(words).args(["-fPIC", "-o"]).arg(&made).arg("score.c").current_dir(&dir).finished().status.success());
        if ending == "a" {
            assert!(Command::new("ar").arg("rcs").arg(&file).arg(&made).finished().status.success());
        }
        file
    };
    older(&library(5, "a"));
    let program = program(&dir, "built");
    let written = || std::fs::metadata(&program).ok().and_then(|known| known.modified().ok());
    let build = || {
        let before = written();
        let built = Command::new(env!("CARGO_BIN_EXE_sg")).args(["build", "-L", "lib", "main.sg", "-o", "built"]).env("SG_CACHE", dir.join("cache")).current_dir(&dir).stdin(Stdio::null()).finished();
        let (code, out, err) = ran(&built);
        assert_eq!((code, out.as_str()), (0, ""), "{err}");
        (written() != before, ran(&Command::new(&program).finished()).1.trim_end().to_string(), err)
    };
    let is = |new: bool, said: &str| (new, said.to_string(), String::new());
    assert_eq!(build(), is(true, "1 5"));
    assert_eq!(build(), is(false, "1 5"));
    older(&write(&dir, "own.h", "#define OWN 2\n"));
    assert_eq!(build(), is(true, "2 5"), "a header");
    assert_eq!(build(), is(false, "2 5"));
    older(&library(6, "a"));
    assert_eq!(build(), is(true, "2 6"), "a library");
    assert_eq!(build(), is(false, "2 6"));
    // The shared one is taken before the other.
    let shared = library(7, if cfg!(target_os = "macos") { "dylib" } else { "so" });
    older(&shared);
    assert_eq!(build(), is(true, "2 7"), "a library before the other");
    assert_eq!(build(), is(false, "2 7"));
    std::fs::remove_file(&shared).unwrap();
    assert_eq!(build(), is(true, "2 6"), "a library less");
    older(&write(&dir, "own.c", "#warning \"look here\"\nint own(void) { return 3; }\n"));
    for round in ["a file of C", "the same again"] {
        let (new, said, err) = build();
        assert!(new && said == "3 6" && err.contains("look here"), "{round}: {new} {said} {err}");
    }
}

/// Choice 4612: the runtime and the headers of the system go through the preprocessor once, and a build after an edit asks for the
/// objects of its units and nothing else. A header that is another by now is seen.
#[cfg(unix)]
#[test]
fn the_runtime_goes_through_the_preprocessor_once() {
    use std::os::unix::fs::PermissionsExt;
    if !has_compiler() {
        return;
    }
    let dir = work("the_runtime_goes_through_the_preprocessor_once");
    let (calls, headers) = (dir.join("calls"), dir.join("headers"));
    write(&dir, "told.sh", &format!("#!/bin/sh\necho \"$* \" >> '{}'\nexec {} \"$@\"\n", calls.display(), sg::cc::compiler().unwrap()));
    std::fs::set_permissions(dir.join("told.sh"), std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::create_dir_all(&headers).unwrap();
    let header = |more: &str, seconds: u64| {
        write(&headers, "stdio.h", &format!("#include_next <stdio.h>\n{more}"));
        for path in [&headers.join("stdio.h"), &headers] {
            std::fs::File::open(path).unwrap().set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(seconds)).unwrap();
        }
    };
    let mut turn = 0;
    // How often the preprocessor ran for a build of another program each time, and how many units were compiled.
    let mut build = |words: &[&str]| {
        turn += 1;
        write(&dir, "main.sg", &format!("void main() {{\n    var names = List<string> {{ \"b\", \"{turn}\" }}\n    names.sort()\n    print(names[0])\n}}\n"));
        let _ = std::fs::remove_file(&calls);
        let built = Command::new(env!("CARGO_BIN_EXE_sg")).args(["build", "main.sg", "-o", "built"]).args(words).env("SG_CACHE", dir.join("cache")).env("CC", dir.join("told.sh")).current_dir(&dir).stdin(Stdio::null()).finished();
        assert_eq!(ran(&built), (0, String::new(), String::new()), "{words:?}");
        assert_eq!(ran(&Command::new(dir.join("built")).finished()), (0, format!("{turn}\n"), String::new()), "{words:?}");
        let calls = std::fs::read_to_string(&calls).unwrap();
        let of = |what: &str| calls.lines().filter(|call| call.contains(what)).count();
        (of("front.c "), of(" -E ") - of("-dM -E -include features.h") - of("front.c "), of("units.c "))
    };
    header("", 60);
    // The text and the macros at its end; the flags of a debug build make another.
    for words in [&["--release", "--", "-Iheaders"][..], &["--", "-Iheaders"]] {
        assert_eq!(build(words).0, 2, "{words:?}");
        assert_eq!(build(words), (0, 0, 0), "{words:?}");
    }
    header("#define SG_TEST_SAYS_MORE 1\n", 50);
    assert_eq!(build(&["--", "-Iheaders"]).0, 2);
    assert_eq!(build(&["--", "-Iheaders"]).0, 0);
    // One that a runtime may have asked for in vain.
    write(&headers, "sg_test_more.h", "");
    assert_eq!(build(&["--", "-Iheaders"]).0, 2);
}

/// Choice 4561: units are not taken from a cache others can write, nor left there: they are compiled for the build alone.
#[cfg(unix)]
#[test]
fn units_are_not_taken_from_a_cache_others_can_write() {
    use std::os::unix::fs::PermissionsExt;
    if !has_compiler() {
        return;
    }
    let dir = work("units_are_not_taken_from_a_cache_others_can_write");
    write(&dir, "hello.sg", HELLO);
    let cache = dir.join("cache");
    std::fs::create_dir_all(cache.join("units")).unwrap();
    std::fs::set_permissions(cache.join("units"), std::fs::Permissions::from_mode(0o777)).unwrap();
    let built = Command::new(env!("CARGO_BIN_EXE_sg")).args(["build", "hello.sg"]).env("SG_CACHE", &cache).current_dir(&dir).stdin(Stdio::null()).finished();
    assert_eq!(ran(&built), (0, String::new(), String::new()));
    assert_eq!(ran(&Command::new(program(&dir, "hello")).finished()).0, 0);
    assert_eq!(units_in(&cache), Vec::new());
}

/// Choice 4561: objects of the cache that no program can be linked of, since the machine lost its power as they were written or they
/// are another machine's, cost one build that takes longer, and are made again by the next.
#[test]
fn what_the_cache_has_that_does_not_link_is_made_again() {
    if !has_compiler() {
        return;
    }
    let dir = work("what_the_cache_has_that_does_not_link_is_made_again");
    write(&dir, "main.sg", "void main() {\n    var names = List<string> { \"b\", \"a\" }\n    names.sort()\n    print(names[0])\n}\n");
    write(&dir, "kit.sg", "export int twice(int n) {\n    return n * 2\n}\n");
    let cache = dir.join("cache");
    let build = |words: &[&str]| ran(&Command::new(env!("CARGO_BIN_EXE_sg")).arg("build").args(words).env("SG_CACHE", &cache).current_dir(&dir).stdin(Stdio::null()).finished());
    let broken = || {
        let mut count = 0;
        for folder in ["units", "c"] {
            for entry in std::fs::read_dir(cache.join(folder)).into_iter().flatten().flatten() {
                if entry.path().extension().is_some_and(|extension| extension == "o" || extension == "a") {
                    std::fs::write(entry.path(), "this is no object\n").unwrap();
                    count += 1;
                }
            }
        }
        count
    };
    for words in [&["main.sg", "-o", "built"][..], &["main.sg", "-o", "built", "--release"], &["--library", "kit.sg", "-o", "libkit.a"]] {
        let (code, first, err) = build(words);
        assert_eq!((code, err.as_str()), (0, ""), "{words:?}");
        assert!(broken() > 1, "{words:?}");
        // One that is there would be left as it is (choice 4610).
        let _ = std::fs::remove_file(program(&dir, "built"));
        // On Windows a static library is compiled in one text, which takes nothing from the cache, and so is one on macOS that a
        // debugger is to read.
        let whole = (cfg!(windows) || cfg!(target_os = "macos")) && words[0] == "--library";
        let (code, out, err) = build(words);
        assert!(code == 0 && out == first && (whole || err.starts_with("note: the program was compiled in one piece, which takes longer, since its parts could not be linked: ")), "{words:?}: {code} {err}");
        assert_eq!(build(words), (0, first, String::new()), "{words:?}");
        if words[0] == "main.sg" {
            assert_eq!(ran(&Command::new(program(&dir, "built")).finished()), (0, "a\n".to_string(), String::new()), "{words:?}");
        }
    }
}

/// Choice 4620: `sg` brings the allocator ready, so the first program built for release compiles none of it. It is compiled for a
/// program whose flags would reach it, for a compiler that is a script, which may give flags of its own, and where a program could
/// not be linked.
#[cfg(unix)]
#[test]
fn the_allocator_comes_ready() {
    use std::os::unix::fs::PermissionsExt;
    if !has_compiler() {
        return;
    }
    let dir = work("the_allocator_comes_ready");
    write(&dir, "main.sg", "void main() {\n    var names = List<string> { \"b\", \"a\" }\n    names.sort()\n    print(names[0])\n}\n");
    write(&dir, "group.sg", "async void one() {\n    print(\"one\")\n}\n\nasync void main() {\n    var group = TaskGroup()\n    group.add(one())\n    await group.whenAll()\n}\n");
    let compiler = sg::cc::compiler().unwrap();
    let calls = dir.join("calls");
    // Two compilers that write down what they are asked: a program, as every C compiler is, and a script.
    let program = format!(
        "#include <stdio.h>\n#include <unistd.h>\nint main(int count, char **words) {{\n    FILE *calls = fopen(\"{}\", \"a\");\n    for (int i = 1; i < count; i++) fprintf(calls, \"%s \", words[i]);\n    fputs(\"\\n\", calls);\n    fclose(calls);\n    words[0] = \"{compiler}\";\n    execvp(words[0], words);\n    return 127;\n}}\n",
        calls.display()
    );
    write(&dir, "told.c", &program);
    assert!(Command::new(&compiler).args(["told.c", "-o", "told"]).current_dir(&dir).finished().status.success());
    write(&dir, "told.sh", &format!("#!/bin/sh\necho \"$*\" >> '{}'\nexec {compiler} \"$@\"\n", calls.display()));
    std::fs::set_permissions(dir.join("told.sh"), std::fs::Permissions::from_mode(0o755)).unwrap();
    // How many files of the allocator were compiled for a build, and how often the compiler was asked for its place.
    let build = |cc: &str, words: &[&str]| {
        let _ = std::fs::remove_file(&calls);
        let built = Command::new(env!("CARGO_BIN_EXE_sg")).args(["build", "-o", "built", "--release"]).args(words).env("SG_CACHE", dir.join("cache")).env("CC", dir.join(cc)).current_dir(&dir).stdin(Stdio::null()).finished();
        let (code, _, err) = ran(&built);
        assert_eq!(code, 0, "{words:?}: {err}");
        assert_eq!(ran(&Command::new(dir.join("built")).finished()).0, 0, "{words:?}");
        let calls = std::fs::read_to_string(&calls).unwrap();
        // The preprocessor is asked for the macros of the runtime as well (choice 4612), which it writes to a file.
        let of = |word: &str| calls.lines().filter(|call| call.contains(word) && !call.contains("macros.txt")).count();
        (of("/mimalloc/src/part-"), of(" -dM "), err)
    };
    let quiet = String::new();
    assert_eq!(build("told", &["main.sg"]), (0, 1, quiet.clone()));
    // The cache has it from then on, for a program that unwinds a panic too.
    assert_eq!(build("told", &["main.sg"]), (0, 0, quiet.clone()));
    assert_eq!(build("told", &["group.sg"]), (0, 0, quiet.clone()));
    // A flag that it was made with changes nothing of it; any other may.
    assert_eq!(build("told", &["main.sg", "--", "-O2"]).0, 0);
    assert_eq!(build("told", &["main.sg", "--", "-fno-strict-aliasing"]), (6, 0, quiet.clone()));
    assert_eq!(build("told.sh", &["main.sg"]), (6, 0, quiet));
    for entry in std::fs::read_dir(dir.join("cache").join("c")).unwrap().flatten() {
        if entry.path().extension().is_some_and(|extension| extension == "a") {
            std::fs::write(entry.path(), "this is no object\n").unwrap();
        }
    }
    let (compiled, _, err) = build("told", &["main.sg"]);
    assert!(compiled == 6 && err.contains("could not be linked"), "{compiled} {err}");
}

/// Choice 4561: where the machine has not what the program names, that is told after one link: it would be missing in one text too.
#[cfg(unix)]
#[test]
fn what_is_missing_is_linked_for_once() {
    use std::os::unix::fs::PermissionsExt;
    if !has_compiler() {
        return;
    }
    let dir = work("what_is_missing_is_linked_for_once");
    write(&dir, "library.sg", "extern \"nowhere_to_be_found\" {\n    int gone(int n)\n}\n\nvoid main() {\n    print(unsafe gone(1))\n}\n");
    write(&dir, "function.sg", "extern \"c\" {\n    int gone_from_c(int n)\n}\n\nvoid main() {\n    print(unsafe gone_from_c(1))\n}\n");
    let compiler = std::env::var("CC").ok().filter(|cc| !cc.is_empty()).unwrap_or_else(|| "cc".to_string());
    write(&dir, "cc.sh", &format!("#!/bin/sh\necho \"$*\" >> '{}'\nexec {compiler} \"$@\"\n", dir.join("calls").display()));
    std::fs::set_permissions(dir.join("cc.sh"), std::fs::Permissions::from_mode(0o755)).unwrap();
    for (program, missing) in [("library", "nowhere_to_be_found"), ("function", "gone_from_c")] {
        let _ = std::fs::remove_file(dir.join("calls"));
        let built = Command::new(env!("CARGO_BIN_EXE_sg")).args(["build", &format!("{program}.sg")]).env("SG_CACHE", dir.join("cache")).env("CC", dir.join("cc.sh")).current_dir(&dir).stdin(Stdio::null()).finished();
        let (code, _, err) = ran(&built);
        assert!(code == 1 && err.contains(missing) && !err.contains("one piece"), "{code} {err}");
        let calls = std::fs::read_to_string(dir.join("calls")).unwrap();
        let links = calls.lines().filter(|call| call.split(' ').any(|word| word == program)).count();
        assert_eq!(links, 1, "{calls}");
    }
}

/// Choice 4605: `sg program.sg` compiles the C files of `std` once: the cache keeps them for every program that uses the same ones. An
/// object of the cache that is broken is made again.
#[cfg(unix)]
#[test]
fn the_c_of_std_is_compiled_once_for_the_interpreter() {
    use std::os::unix::fs::PermissionsExt;
    if !has_compiler() {
        return;
    }
    let dir = work("the_c_of_std_is_compiled_once_for_the_interpreter");
    let signs = |message: &str| {
        format!("Result<void, CryptoError> main() {{\n    var signer = PrivateKey.ed25519(byte[32])\n    var signature = try signer.sign(Signature.Ed25519, {message:?}.asBytes())\n    try signer.publicKey().verify(Signature.Ed25519, {message:?}.asBytes(), signature)\n    print(\"held\")\n    return Ok()\n}}\n")
    };
    write(&dir, "one.sg", &signs("one"));
    write(&dir, "other.sg", &signs("other"));
    let compiler = std::env::var("CC").ok().filter(|cc| !cc.is_empty()).unwrap_or_else(|| "cc".to_string());
    write(&dir, "cc.sh", &format!("#!/bin/sh\necho \"$*\" >> '{}'\nexec {compiler} \"$@\"\n", dir.join("calls").display()));
    std::fs::set_permissions(dir.join("cc.sh"), std::fs::Permissions::from_mode(0o755)).unwrap();
    let run = |program: &str| {
        let _ = std::fs::remove_file(dir.join("calls"));
        let out = Command::new(env!("CARGO_BIN_EXE_sg")).arg(program).env("SG_CACHE", dir.join("cache")).env("CC", dir.join("cc.sh")).current_dir(&dir).stdin(Stdio::null()).finished();
        assert_eq!(ran(&out), (0, "held\n".to_string(), String::new()), "{program}");
        let calls = std::fs::read_to_string(dir.join("calls")).unwrap();
        calls.lines().filter(|call| call.split(' ').any(|word| word == "-c")).count()
    };
    assert_eq!([run("one.sg"), run("one.sg"), run("other.sg")], [1, 0, 0]);
    for entry in std::fs::read_dir(dir.join("cache").join("c")).unwrap().flatten().filter(|entry| entry.path().extension().is_some_and(|extension| extension == "o")) {
        std::fs::write(entry.path(), "this is no object\n").unwrap();
    }
    assert_eq!([run("one.sg"), run("one.sg")], [1, 0]);
}

/// Choice 4605: what is the program's own is read at every run: a C file, what it includes, and a library it links.
#[cfg(unix)]
#[test]
fn the_c_of_the_program_is_read_at_every_run() {
    if !has_compiler() {
        return;
    }
    let dir = work("the_c_of_the_program_is_read_at_every_run");
    write(&dir, "own.c", "#include \"own.h\"\nint own(void) { return OWN; }\n");
    write(&dir, "main.sg", "extern \"./own.c\" {\n    int own()\n}\n\nextern \"held\" {\n    int held()\n}\n\nvoid main() {\n    print($\"{unsafe own()} {unsafe held()}\")\n}\n");
    for (own, held) in [(1, 10), (2, 10), (2, 20)] {
        write(&dir, "own.h", &format!("#define OWN {own}\n"));
        write(&dir, "held.c", &format!("int held(void) {{ return {held}; }}\n"));
        let made = Command::new(sg::cc::compiler().unwrap()).args(["-fPIC", "-c", "held.c", "-o", "held.o"]).current_dir(&dir).finished();
        assert_eq!(ran(&made).0, 0);
        let _ = std::fs::remove_file(dir.join("libheld.a"));
        assert!(sg::cc::archive(&dir.join("libheld.a"), &[dir.join("held.o")]).status().unwrap().success());
        let out = Command::new(env!("CARGO_BIN_EXE_sg")).args(["-L", ".", "main.sg"]).env("SG_CACHE", dir.join("cache")).current_dir(&dir).stdin(Stdio::null()).finished();
        assert_eq!(ran(&out), (0, format!("{own} {held}\n"), String::new()));
    }
}

/// Choice 4561: a file the assembler puts into the program (`.incbin`) is read at every build, as no word of the C changes with it.
#[test]
fn a_file_taken_in_by_the_assembler_is_read_at_every_build() {
    if !has_compiler() {
        return;
    }
    let dir = work("a_file_taken_in_by_the_assembler_is_read_at_every_build");
    write(
        &dir,
        "own.c",
        "#define SAID(x) #x\n#define NAME_OF(x) SAID(x)\n#define NAME NAME_OF(__USER_LABEL_PREFIX__) \"picture\"\n\
         __asm__(\".data\\n.globl \" NAME \"\\n\" NAME \":\\n.incbin \\\"picture.txt\\\"\\n.byte 0\\n.text\\n\");\n\
         extern const char picture[];\nint first(void) { return picture[0]; }\n",
    );
    write(&dir, "main.sg", "extern \"./own.c\" {\n    int first()\n}\n\nvoid main() {\n    print(unsafe first())\n}\n");
    for (held, shown) in [("a", "97\n"), ("b", "98\n")] {
        write(&dir, "picture.txt", held);
        let built = Command::new(env!("CARGO_BIN_EXE_sg")).args(["build", "main.sg"]).env("SG_CACHE", dir.join("cache")).current_dir(&dir).stdin(Stdio::null()).finished();
        assert_eq!(ran(&built), (0, String::new(), String::new()));
        assert_eq!(ran(&Command::new(program(&dir, "main")).finished()), (0, shown.to_string(), String::new()));
    }
}

/// Choice 4561: a cache that can only be read, as one of an image is, gives what it has, and what it has not is compiled for the build
/// alone.
#[cfg(unix)]
#[test]
fn a_cache_that_is_only_read_gives_what_it_has() {
    use std::os::unix::fs::PermissionsExt;
    if !has_compiler() {
        return;
    }
    let dir = work("a_cache_that_is_only_read_gives_what_it_has");
    write(&dir, "main.sg", "void main() {\n    print(\"one\")\n}\n");
    let cache = dir.join("cache");
    let allowed = |mode: u32| ["units", "c"].iter().for_each(|folder| std::fs::set_permissions(cache.join(folder), std::fs::Permissions::from_mode(mode)).unwrap());
    let build = || ran(&Command::new(env!("CARGO_BIN_EXE_sg")).args(["build", "main.sg", "--release"]).env("SG_CACHE", &cache).current_dir(&dir).stdin(Stdio::null()).finished());
    let quiet = (0, String::new(), String::new());
    assert_eq!(build(), quiet);
    let kept = units_in(&cache);
    allowed(0o500);
    // The user who may do everything writes there all the same.
    let writes = std::fs::write(cache.join("units").join("probe"), "").is_ok();
    let again = build();
    write(&dir, "main.sg", "void main() {\n    print(\"two\")\n}\n");
    let edited = build();
    allowed(0o700);
    assert_eq!((again, edited), (quiet.clone(), quiet));
    assert!(writes || units_in(&cache) == kept);
    assert_eq!(ran(&Command::new(program(&dir, "main")).finished()), (0, "two\n".to_string(), String::new()));
}

/// Choice 4561: the program's own C keeps its names, whatever they end in, and gets every flag that is given, also those of a file.
#[test]
fn a_file_of_c_keeps_its_names_and_its_flags() {
    if !has_compiler() {
        return;
    }
    let dir = work("a_file_of_c_keeps_its_names_and_its_flags");
    // On Windows the headers have the bodies of some functions of mathematics, which are `inline` there.
    write(&dir, "own.c", "#include <math.h>\nint value_at2(int n) { return n + THREE; }\nint side(int n) { return (int)hypotf((float)n, 4.0f) + (int)ldexpf(1.0f, n) + (int)sqrtl(16.0L); }\n");
    write(&dir, "flags.txt", "-DTHREE=3\n");
    write(&dir, "main.sg", "extern \"./own.c\" {\n    int value_at2(int n)\n    int side(int n)\n}\n\nvoid main() {\n    print(unsafe value_at2(4))\n    print(unsafe side(3))\n}\n");
    for flag in ["-DTHREE=3", "@flags.txt"] {
        for words in [&[][..], &["--release"]] {
            let _ = std::fs::remove_file(program(&dir, "main"));
            assert_eq!(ran(&sg(&dir, &[&["build", "main.sg"], words, &["--", flag]].concat())), (0, String::new(), String::new()), "{flag} {words:?}");
            assert_eq!(ran(&Command::new(program(&dir, "main")).finished()), (0, "7\n17\n".to_string(), String::new()), "{flag} {words:?}");
        }
    }
}

/// Choice 4561: what the C compiler says of a file of C of the program is said at every build, also at one that takes its
/// object from the cache; a mistake in it is told as that file's.
#[test]
fn a_file_of_c_is_warned_about_at_every_build() {
    if !has_compiler() {
        return;
    }
    let dir = work("a_file_of_c_is_warned_about_at_every_build");
    write(&dir, "own.c", "#warning \"this file is old\"\nint three(void) { return 3; }\nint never(void) { return 1 / 0; }\n");
    write(&dir, "main.sg", "extern \"./own.c\" {\n    int three()\n}\n\nvoid main() {\n    print(unsafe three())\n}\n");
    let cache = dir.join("cache");
    let build = |words: &[&str]| ran(&Command::new(env!("CARGO_BIN_EXE_sg")).args(["build", "main.sg"]).args(words).env("SG_CACHE", &cache).current_dir(&dir).stdin(Stdio::null()).finished());
    // What the preprocessor says, and what the compiler does.
    let warned = |err: &str| ["this file is old", "division by zero"].iter().all(|said| err.contains(said));
    for words in [&[][..], &["--release"]] {
        let (code, out, first) = build(words);
        assert!(code == 0 && out.is_empty() && warned(&first), "{code} {first}");
        let kept = units_in(&cache);
        let (code, _, again) = build(words);
        assert!(code == 0 && warned(&again), "{code} {again}");
        assert_eq!(units_in(&cache), kept, "{words:?}");
        assert_eq!(ran(&Command::new(program(&dir, "main")).finished()), (0, "3\n".to_string(), String::new()));
    }
    write(&dir, "own.c", "int three(void) { return three_of; }\n");
    let (code, _, err) = build(&[]);
    assert!(code == 1 && err.contains("three_of") && err.contains("the mistake is in that file"), "{err}");
}

/// A program whose name starts with `@` or `-` is built under that name: the C compiler and the
/// tools of the system read `@name` as a file of options, and `-name` as an option.
#[test]
fn a_program_named_as_an_option() {
    if !has_compiler() {
        return;
    }
    let dir = work("a_program_named_as_an_option");
    write(&dir, "@flags.sg", HELLO);
    write(&dir, "flags", "-o elsewhere.out");
    write(&dir, "plain.sg", HELLO);
    write(&dir, "kit.sg", "export int twice(int n) {\n    return n * 2\n}\n");
    for (args, made) in [
        (&["build", "@flags.sg"][..], program(&dir, "@flags")),
        (&["build", "plain.sg", "-o", "-y"], program(&dir, "-y")),
        (&["build", "--library", "kit.sg", "-o", "@flags"], dir.join("@flags")),
        (&["build", "--shared", "kit.sg", "-o", "-kit"], dir.join("-kit")),
    ] {
        let _ = std::fs::remove_file(&made);
        let built = sg(&dir, args);
        assert_eq!((built.status.code(), text(&built.stderr).as_str()), (Some(0), ""), "{args:?}");
        assert!(made.is_file(), "{args:?}");
        assert!(!dir.join("elsewhere.out").exists(), "{args:?}: the options of a file were read");
    }
}

/// A program that writes lines of the log, and gives it no output, holds nothing of the outputs of
/// the log, whose types are in the same file of `std`, nor of the tasks they run on.
#[test]
fn a_program_that_logs_holds_no_tasks() {
    let dir = work("a_program_that_logs_holds_no_tasks");
    std::fs::write(dir.join("logs.sg"), "void main() {\n    Log.info($\"hi\")\n}\n").unwrap();
    let made = sg(&dir, &["emit-c", "logs.sg"]);
    let c = text(&made.stdout);
    assert!(made.status.success(), "{}", text(&made.stderr));
    assert!(c.contains("#define SG_LOG 1\n") && c.contains("#define SG_LOG_FEEDS 0\n"));
    assert!(!c.contains("static void sg_job_start("), "the runtime of tasks is in a program that has none");
}
