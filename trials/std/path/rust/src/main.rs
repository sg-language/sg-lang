//! `path` in Rust, on `std::path` (choices 1553, 1800, 4322). See ../../sg/path.sg for the ways of using it and what it
//! prints. `Path::extension` gives the extension without its `.`, which is counted as SG and Go count it.

use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "usage: path show PATH... | safe NAME... | push COUNT usual|deep | join COUNT usual|deep | inside COUNT usual|deep";
const UPLOADS: &str = "/srv/uploads";

struct Shape {
    folders: [&'static str; 10],
    names: [&'static str; 16],
    least: u64,
    range: u64,
}

const USUAL: Shape = Shape {
    folders: ["src", "lib", "docs", "tests", "assets", "build", "images", "2026", "café", "日本"],
    names: [
        "report.txt", "main.rs", "index.html", "photo.jpeg", "README", "data.json", "archive.tar.gz", "notes.md", "Makefile", "app.sg",
        "style.css", "logo.png", "LICENSE", "table.csv", "server.go", "résumé.pdf",
    ],
    least: 1,
    range: 4,
};

const DEEP: Shape = Shape {
    folders: [
        "Müşteri belgeleri", "写真とビデオ", "Фотографии 2026", "données partagées", "Αρχείο εγγράφων", "projekte und pläne", "공유 문서함",
        "yılbaşı hazırlığı", "old backups (copy)", "مستندات العمل",
    ],
    names: [
        "rapport d'activité (final).pdf", "集合写真.jpeg", "Отчёт за год.docx", "özet tablo.xlsx", "σημειώσεις.txt", "회의록.md",
        "yedek kopya.tar.gz", "LIESMICH", "façade nord.png", "فاتورة.pdf", "写真一覧", "protokoll märz.txt", "план работ.csv",
        "ışık ölçümü.json", "naïve approach.sg", "très long titre de document.odt",
    ],
    least: 8,
    range: 8,
};

#[derive(Default)]
struct Sums {
    bytes: usize,
    names: usize,
    extensions: usize,
    with_extension: usize,
    folders: usize,
}

impl Sums {
    fn take(&mut self, path: &Path) {
        self.bytes += path.as_os_str().len();
        self.names += path.file_name().map_or(0, |name| name.len());
        if let Some(extension) = path.extension() {
            self.extensions += extension.len() + 1;
            self.with_extension += 1;
        }
        self.folders += path.parent().map_or(0, |folder| folder.as_os_str().len());
    }

    fn tell(&self, count: u64) {
        println!(
            "paths {count}\nbytes {}\nnames {}\nextensions {} in {}\nfolders {}",
            self.bytes, self.names, self.extensions, self.with_extension, self.folders
        );
    }
}

fn next(x: &mut u64) -> u64 {
    *x = *x * 48271 % 2147483647;
    *x
}

fn show(paths: &[&str]) {
    for path in paths.iter().map(Path::new) {
        let name = path.file_name().unwrap_or_default().display();
        let extension = path.extension().map_or(String::new(), |extension| format!(".{}", extension.display()));
        let folder = path.parent().unwrap_or(Path::new("")).display();
        println!("{}: {name} {extension} {folder} {}", path.display(), path.join("more.txt").display());
    }
}

/// `name` joined to `folder`, or nothing where it leads out of it.
fn join_inside(folder: &Path, name: &str) -> Option<PathBuf> {
    let stays = !name.is_empty() && Path::new(name).components().all(|part| matches!(part, Component::Normal(_)));
    stays.then(|| folder.join(name))
}

fn safe(names: &[&str]) {
    for name in names {
        match join_inside(Path::new(UPLOADS), name) {
            Some(path) => println!("{name}: {}", path.display()),
            None => println!("{name}: refused"),
        }
    }
}

fn push(shape: &Shape, count: u64) {
    let mut sums = Sums::default();
    let mut x = 1;
    for _ in 0..count {
        let depth = shape.least + next(&mut x) % shape.range;
        let mut path = PathBuf::from(if next(&mut x).is_multiple_of(5) { "/" } else { "" });
        for _ in 0..depth {
            path.push(shape.folders[(next(&mut x) % 10) as usize]);
        }
        path.push(shape.names[(next(&mut x) % 16) as usize]);
        sums.take(&path);
    }
    sums.tell(count);
}

fn join(shape: &Shape, count: u64) {
    let mut sums = Sums::default();
    let mut x = 1;
    for _ in 0..count {
        let depth = shape.least + next(&mut x) % shape.range;
        let mut path = PathBuf::from(if next(&mut x).is_multiple_of(5) { "/" } else { "" });
        for _ in 0..depth {
            path = path.join(shape.folders[(next(&mut x) % 10) as usize]);
        }
        path = path.join(shape.names[(next(&mut x) % 16) as usize]);
        sums.take(&path);
    }
    sums.tell(count);
}

fn names_from_outside(shape: &Shape) -> Vec<String> {
    let mut x = 1;
    (0..1000)
        .map(|_| {
            let depth = shape.least + next(&mut x) % shape.range;
            let way = next(&mut x) % 30;
            let mut name = String::from(match way {
                0 => "../",
                10 => "/",
                _ => "",
            });
            for _ in 0..depth {
                name.push_str(shape.folders[(next(&mut x) % 10) as usize]);
                name.push('/');
            }
            if way == 20 {
                name.push_str(&"../".repeat(depth as usize + 1));
            }
            name.push_str(shape.names[(next(&mut x) % 16) as usize]);
            name
        })
        .collect()
}

fn inside(shape: &Shape, count: u64) {
    let names = names_from_outside(shape);
    let folder = Path::new(UPLOADS);
    let (mut refused, mut bytes) = (0, 0);
    for i in 0..count {
        match join_inside(folder, &names[(i % 1000) as usize]) {
            Some(path) => bytes += path.as_os_str().len(),
            None => refused += 1,
        }
    }
    println!("names {count}\nrefused {refused}\nbytes {bytes}");
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let count = args.get(1).and_then(|word| word.parse::<u64>().ok()).filter(|count| *count > 0);
    let shape = match args.get(2) {
        Some(&"usual") => Some(&USUAL),
        Some(&"deep") => Some(&DEEP),
        _ => None,
    };
    match (args.as_slice(), count, shape) {
        (["show", paths @ ..], ..) if !paths.is_empty() => show(paths),
        (["safe", names @ ..], ..) if !names.is_empty() => safe(names),
        (["push", _, _], Some(count), Some(shape)) => push(shape, count),
        (["join", _, _], Some(count), Some(shape)) => join(shape, count),
        (["inside", _, _], Some(count), Some(shape)) => inside(shape, count),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}
