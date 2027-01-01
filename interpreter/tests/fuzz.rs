//! What `fuzz/` runs at night is built and run by no other test, and a target that does not build, or
//! a harness of a module that has changed, tries nothing until someone reads the log of the night
//! (choice 4655). Here each is held to the compiler as it is.

#[path = "../../fuzz/src/lib.rs"]
mod targets;

use std::path::Path;

fn read(path: &str) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|why| panic!("{path}: {why}"))
}

/// The names of what is in `folder` and ends with `end`, without it, in order.
fn names(folder: &str, end: &str) -> Vec<String> {
    let entries = std::fs::read_dir(folder).unwrap_or_else(|why| panic!("{folder}: {why}"));
    let mut names: Vec<String> = entries.filter_map(|entry| entry.unwrap().file_name().to_str()?.strip_suffix(end).map(str::to_string)).collect();
    names.sort();
    names
}

/// Each target takes no input at all, bytes that are no text, a program, an archive, and an input of
/// the kind its first corpus is made of.
#[test]
fn the_targets_take_their_inputs() {
    let program = read("examples/calculator.sg");
    let archive = read("tests/std/compression/zip-suite/go/test.zip");
    let session = br#"%{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}
{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":"file:///sg-fuzz-nowhere/fuzz.sg","version":1,"text":"void main() {}\n"}}}
{"jsonrpc":"2.0","id":2,"method":"textDocument/documentSymbol","params":{"textDocument":{"uri":"file:///sg-fuzz-nowhere/fuzz.sg"}}}
{"jsonrpc":"2.0","id":3,"method":"shutdown"}
{"jsonrpc":"2.0","method":"exit"}"#;
    let own: [&[u8]; 5] = [b"a(b|c)+\nxabcbcy", b"\x02\x1f\x8b\x08\0\0\0\0\0\0\xff\x4b\x04\0\x43\xbe\xb7\xe8\x01\0\0\0", session, b"example.com/json 0.1.0 sha256-0\n", b"indent = 2\n\0void main() {}\n"];
    let all = [targets::parse, targets::check, targets::examine, targets::regex, targets::inflate, targets::zip, targets::lsp, targets::project, targets::fmt];
    for input in [b"".as_slice(), b"\xff\xfe\n", &program, &archive].into_iter().chain(own) {
        for target in all {
            targets::tried(input, target);
        }
    }
}

/// The night names each target and each harness there is, and no other.
#[test]
fn the_night_runs_what_there_is() {
    let night = String::from_utf8(read("../fuzz/night.sh")).unwrap();
    let listed = |list: &str| {
        let words = night.split_once(&format!("\n{list}=(")).unwrap_or_else(|| panic!("`night.sh` has no {list}")).1;
        let mut words: Vec<String> = words.split_once(')').unwrap().0.split_whitespace().map(str::to_string).collect();
        words.sort();
        words
    };
    assert_eq!(listed("of_run"), names("../fuzz/fuzz_targets", ".rs"));
    let harnesses: Vec<String> = names("../fuzz/compiled", "").into_iter().filter(|name| Path::new("../fuzz/compiled").join(name).is_dir()).collect();
    assert_eq!(listed("of_compiled"), harnesses);
}

/// Each harness gives the C of a library, as `compiled.sh` builds it.
#[test]
fn the_harnesses_are_programs_of_today() {
    let wrong: Vec<String> = std::thread::scope(|scope| {
        let given: Vec<_> = names("../fuzz/compiled", "")
            .into_iter()
            .map(|name| Path::new("../fuzz/compiled").join(name).join("harness.sg"))
            .filter(|path| path.exists())
            .map(|path| {
                scope.spawn(move || {
                    let sources = sg::load(&path, false).unwrap_or_else(|why| panic!("{}: {why:?}", path.display()));
                    sg::emit_c_library(&sources, true, "harness").err().map(|found| found.render_in(&sources))
                })
            })
            .collect();
        given.into_iter().filter_map(|one| one.join().unwrap()).collect()
    });
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
