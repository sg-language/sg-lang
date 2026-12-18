//! What the tests of several files share (choice 3757). `cargo nextest` runs each test in a process
//! of its own, so what the tests of a file did once in their one process, or one at a time behind
//! a `Mutex` of it, is done once for a run, or one at a time, among the processes of the run, with a
//! lock on a file. Under `cargo test` the same holds among the threads of its process.

use std::path::Path;

/// `make` once for a run of the tests, by whichever of its processes comes first, the others
/// waiting meanwhile; what it wrote in `folder` is the run's from then on. A run of `cargo
/// nextest` is told by its `NEXTEST_RUN_ID`, which all its processes are given; a run of `cargo
/// test`, whose tests of a file share one process, by that process and the time it started.
pub fn once_for_the_run(folder: &Path, make: impl FnOnce()) {
    static RUN: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let run = RUN.get_or_init(|| {
        std::env::var("NEXTEST_RUN_ID").unwrap_or_else(|_| format!("process {} from {:?}", std::process::id(), std::time::SystemTime::now()))
    });
    std::fs::create_dir_all(folder).unwrap();
    let _held = held(&folder.join("made.lock"));
    let stamp = folder.join("made.run");
    if std::fs::read_to_string(&stamp).is_ok_and(|made| made == *run) {
        return;
    }
    let _ = std::fs::remove_file(&stamp);
    make();
    std::fs::write(&stamp, run).unwrap();
}

/// The lock of the file at `path`, made when it is not there, held until what is given back is
/// dropped, by a panic too: one process of the tests holds it at a time, and in one process one
/// thread, as a `Mutex` is held.
pub fn held(path: &Path) -> std::fs::File {
    let file = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    file.lock().unwrap_or_else(|error| panic!("{}: not locked: {error}", path.display()));
    file
}
