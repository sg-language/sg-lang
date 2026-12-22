// `regex` in Rust, on the crate `regex` (choices 4042 to 4045). See ../sg/regex.sg for what it
// prints.

use regex::Regex;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader};
use std::process::exit;

const USAGE: &str =
    "usage: regex find PATTERN FILE | fields FILE | replace FILE | split FILE | check COUNT | compile COUNT | hostile COUNT";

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

fn fields(path: &str) -> io::Result<()> {
    let re = of(r"^([0-9T:-]+Z) ([A-Z]+) +([^ ]+) ([A-Z]+) ([^ ]+) in ([0-9]+) ms: (.*)$");
    let (mut count, mut people, mut milliseconds, mut messages) = (0u64, 0, 0u64, 0);
    each_line(path, |line| {
        count += 1;
        let Some(groups) = re.captures(line) else {
            eprintln!("regex: line {count} is not one of the log");
            exit(1);
        };
        people += groups[3].len();
        messages += groups[7].len();
        milliseconds += groups[6].parse::<u64>().unwrap_or(0);
    })?;
    println!("lines {count}\npeople {people}\nmilliseconds {milliseconds}\nmessages {messages}");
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

fn split(path: &str) -> io::Result<()> {
    let re = of(" +");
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

fn check(count: usize) {
    let re = of(r"^[a-z0-9._+-]{1,64}@([a-z0-9-]+\.)+[a-z]{2,10}$");
    let texts = [
        "ada@example.com", "grace.hopper+news@mail.example.org", "not an address", "linus@", "a@b.co",
        "someone@a.very.long.chain.of.names.example.net", "UPPER@example.com", "x@example.c0m",
    ];
    let matched = (0..count).filter(|i| re.is_match(texts[i % 8])).count();
    println!("texts {count}\nmatched {matched}");
}

fn compile(count: usize) {
    let patterns = [
        "ERROR", r"[a-z]+[0-9]+@example\.com (PUT|DELETE)", r"^([0-9]{4})-([0-9]{2})-([0-9]{2})$",
        "(?i)timeout|refused|payment", r"^[a-z0-9._+-]{1,64}@([a-z0-9-]+\.)+[a-z]{2,10}$", r"\p{Lu}\p{L}*",
        "in [0-9]{4} ms: .*日本", r"^/users/(?P<id>[0-9]+)/orders/(?P<order>[0-9a-f-]{36})$",
    ];
    let mut groups = 0;
    for i in 0..count {
        match Regex::new(patterns[i % 8]) {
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

fn hostile(count: usize) {
    let re = of("^(a+)+$");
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

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() == 3 && args[0] == "find" {
        match Regex::new(&args[1]) {
            Ok(re) => done(find(&re, &args[2]), &args[2]),
            Err(e) => {
                eprintln!("regex: {e}");
                exit(2);
            }
        }
        return;
    }
    if args.len() != 2 {
        usage();
    }
    let path = &args[1];
    match args[0].as_str() {
        "fields" => return done(fields(path), path),
        "replace" => return done(replace(path), path),
        "split" => return done(split(path), path),
        _ => {}
    }
    let Ok(count) = args[1].parse::<usize>() else { usage() };
    match args[0].as_str() {
        "check" => check(count),
        "compile" => compile(count),
        "hostile" => hostile(count),
        _ => usage(),
    }
}
