// `regex` in Rust, on the crate `regex` (choices 4042 to 4045, 4304). See ../sg/regex.sg for what it
// prints.

use regex::Regex;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader};
use std::process::exit;

const USAGE: &str =
    "usage: regex find PATTERN FILE | fields log|access FILE | replace FILE | split PATTERN FILE | check mixed|late COUNT | compile eight|words COUNT | hostile PATTERN COUNT";

fn of(pattern: &str) -> Regex {
    Regex::new(pattern).expect("a pattern of the trial")
}

fn find(re: &Regex, path: &str) -> io::Result<()> {
    let text = fs::read_to_string(path)?;
    let found: Vec<regex::Match> = re.find_iter(&text).collect();
    let (mut starts, mut bytes) = (0usize, 0usize);
    for m in &found {
        starts += m.start();
        bytes += m.len();
    }
    println!("matches {}\nstarts {starts}\nbytes {bytes}", found.len());
    Ok(())
}

/// Each line of `path`, without its end, `\n` or `\r\n` as `BufRead::lines` takes it.
fn each_line(path: &str, mut f: impl FnMut(&str)) -> io::Result<()> {
    let mut reader = BufReader::with_capacity(65536, File::open(path)?);
    let mut line = String::new();
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            return Ok(());
        }
        let text = line.strip_suffix('\n').map_or(line.as_str(), |l| l.strip_suffix('\r').unwrap_or(l));
        f(text);
    }
}

/// A line of a log: its pattern, and the groups that say who it is of, hold a number and hold words.
struct Form {
    pattern: &'static str,
    who: usize,
    number: usize,
    words: usize,
}

fn form_of(name: &str) -> Option<Form> {
    match name {
        "log" => Some(Form {
            pattern: r"^([0-9T:-]+Z) ([A-Z]+) +([^ ]+) ([A-Z]+) ([^ ]+) in ([0-9]+) ms: (.*)$",
            who: 3,
            number: 6,
            words: 7,
        }),
        "access" => Some(Form {
            pattern: r#"^([0-9.]+) ([^ ]+) ([^ ]+) \[([^\]]+)\] "([A-Z]+) ([^ "]+) HTTP/[0-9.]+" ([0-9]{3}) ([0-9]+|-) "([^"]*)" "([^"]*)"$"#,
            who: 3,
            number: 8,
            words: 10,
        }),
        _ => None,
    }
}

fn fields(form: &Form, path: &str) -> io::Result<()> {
    let re = of(form.pattern);
    let (mut count, mut who, mut numbers, mut words) = (0u64, 0, 0u64, 0);
    each_line(path, |line| {
        count += 1;
        let Some(groups) = re.captures(line) else {
            eprintln!("regex: line {count} is not one of the log");
            exit(1);
        };
        who += groups[form.who].len();
        words += groups[form.words].len();
        numbers += groups[form.number].parse::<u64>().unwrap_or(0);
    })?;
    println!("lines {count}\nwho {who}\nnumbers {numbers}\nwords {words}");
    Ok(())
}

fn replace(path: &str) -> io::Result<()> {
    let re = of(r"([a-z]+)[0-9]+@example\.com");
    let (mut count, mut bytes) = (0u64, 0);
    each_line(path, |line| {
        count += 1;
        bytes += re.replace_all(line, "${1}@hidden").len();
    })?;
    println!("lines {count}\nbytes {bytes}");
    Ok(())
}

fn split(re: &Regex, path: &str) -> io::Result<()> {
    let (mut count, mut pieces, mut last) = (0u64, 0, 0);
    each_line(path, |line| {
        count += 1;
        let cut: Vec<&str> = re.split(line).collect();
        pieces += cut.len();
        last += cut[cut.len() - 1].len();
    })?;
    println!("lines {count}\npieces {pieces}\nlast {last}");
    Ok(())
}

fn check(late: bool, count: usize) {
    let re = of(r"^[a-z0-9._+-]{1,64}@([a-z0-9-]+\.)+[a-z]{2,10}$");
    let texts = if late {
        [
            "ada@example.co7", "grace.hopper+news@mail.example.or9", "a@b.c3", "linus@kernel.example.org2",
            "someone@a.very.long.chain.of.names.example.ne1", "barbara_liskov@department.university.example.edu4",
            "margaret-h@apollo.example.com5", "x@y.example.info6",
        ]
    } else {
        [
            "ada@example.com", "grace.hopper+news@mail.example.org", "not an address", "linus@", "a@b.co",
            "someone@a.very.long.chain.of.names.example.net", "UPPER@example.com", "x@example.c0m",
        ]
    };
    let matched = (0..count).filter(|i| re.is_match(texts[i % 8])).count();
    println!("texts {count}\nmatched {matched}");
}

/// `(?i)\b(katoka|tokaka|...)\b`: 200 words, each of three syllables and no two the same.
fn filter() -> String {
    const SYLLABLES: [&str; 10] = ["ka", "to", "mi", "ra", "ne", "su", "lo", "pe", "vi", "du"];
    let words: Vec<String> =
        (0..200).map(|i| format!("{}{}{}", SYLLABLES[i % 10], SYLLABLES[i / 10 % 10], SYLLABLES[i / 100])).collect();
    format!(r"(?i)\b({})\b", words.join("|"))
}

fn compile(words: bool, count: usize) {
    let eight = [
        "ERROR", r"[a-z]+[0-9]+@example\.com (PUT|DELETE)", r"^([0-9]{4})-([0-9]{2})-([0-9]{2})$",
        "(?i)timeout|refused|payment", r"^[a-z0-9._+-]{1,64}@([a-z0-9-]+\.)+[a-z]{2,10}$", r"\p{Lu}\p{L}*",
        "in [0-9]{4} ms: .*日本", r"^/users/(?P<id>[0-9]+)/orders/(?P<order>[0-9a-f-]{36})$",
    ];
    let filter = filter();
    let patterns = if words { vec![filter.as_str()] } else { eight.to_vec() };
    let mut groups = 0;
    for i in 0..count {
        match Regex::new(patterns[i % patterns.len()]) {
            // The whole match is a group in Rust's count.
            Ok(re) => groups += re.captures_len() - 1,
            Err(e) => {
                eprintln!("regex: {e}");
                exit(2);
            }
        }
    }
    println!("patterns {count}\ngroups {groups}");
}

fn hostile(re: &Regex, count: usize) {
    let mut text = "a".repeat(count);
    println!("letters {count}\nmatched {}", re.is_match(&text));
    text.push('b');
    println!("with another at its end {}", re.is_match(&text));
}

fn usage() -> ! {
    eprintln!("{USAGE}");
    exit(2);
}

fn done(result: io::Result<()>, path: &str) {
    if let Err(e) = result {
        eprintln!("regex: {path}: {e}");
        exit(1);
    }
}

/// The pattern of the command line.
fn given(pattern: &str) -> Regex {
    Regex::new(pattern).unwrap_or_else(|e| {
        eprintln!("regex: {e}");
        exit(2);
    })
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        ["replace", path] => return done(replace(path), path),
        ["find", pattern, path] => return done(find(&given(pattern), path), path),
        ["split", pattern, path] => return done(split(&given(pattern), path), path),
        ["fields", name, path] => {
            let Some(form) = form_of(name) else { usage() };
            return done(fields(&form, path), path);
        }
        _ => {}
    }
    let [mode, what, count] = args[..] else { usage() };
    let Ok(count) = count.parse::<usize>() else { usage() };
    match (mode, what) {
        ("check", "mixed" | "late") => check(what == "late", count),
        ("compile", "eight" | "words") => compile(what == "words", count),
        ("hostile", pattern) => hostile(&given(pattern), count),
        _ => usage(),
    }
}
