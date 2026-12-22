// `url` in Rust, on the crate `url` (choices 4042 to 4045). See ../sg/url.sg for what it prints.

use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::process::exit;
use url::Url;

const USAGE: &str = "usage: url parse FILE | resolve COUNT | build COUNT";
const PAGE: &str = "https://docs.example.com/guide/start/index.html?lang=en";
const LINKS: [&str; 8] = [
    "install.html", "../api/list.html#items", "/search?q=x", "?lang=tr", "#top", "./../../a/b/../c", "images/logo.png",
    "https://cdn.example.com/x.js",
];
const PEOPLE: [&str; 8] = ["ada", "grace hopper", "a/b", "ayşe", "50%", "linus", "日本", "x?y#z"];
const STATES: [&str; 8] = ["open", "open&paid", "a=b", "café", "x+y", "sent", "100%", "a/b"];

fn parse(path: &str) -> io::Result<()> {
    let mut reader = BufReader::with_capacity(65536, File::open(path)?);
    let mut line = String::new();
    let (mut count, mut hosts, mut ports, mut paths, mut queries, mut fragments) = (0u64, 0, 0u64, 0, 0, 0);
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        count += 1;
        match Url::parse(line.trim_end_matches('\n')) {
            Ok(url) => {
                hosts += url.host_str().map_or(0, str::len);
                ports += url.port_or_known_default().unwrap_or(0) as u64;
                paths += url.path().len();
                queries += url.query().map_or(0, str::len);
                fragments += url.fragment().map_or(0, str::len);
            }
            Err(e) => {
                eprintln!("url: line {count}: {e}");
                exit(1);
            }
        }
    }
    println!("addresses {count}\nhosts {hosts}\nports {ports}\npaths {paths}\nqueries {queries}\nfragments {fragments}");
    Ok(())
}

#[derive(Default)]
struct Made {
    count: usize,
    bytes: usize,
    sum: u64,
}

impl Made {
    fn add(&mut self, text: &str) {
        self.sum += text.as_bytes()[self.count % text.len()] as u64;
        self.bytes += text.len();
        self.count += 1;
    }

    fn print(&self) {
        println!("addresses {}\nbytes {}\nsum {}", self.count, self.bytes, self.sum);
    }
}

fn resolve(count: usize) {
    let page = Url::parse(PAGE).expect("the page has an address");
    let mut made = Made::default();
    for i in 0..count {
        match page.join(LINKS[i % 8]) {
            Ok(url) => made.add(url.as_str()),
            Err(e) => {
                eprintln!("url: {e}");
                exit(1);
            }
        }
    }
    made.print();
}

fn build(count: usize) {
    let shop = Url::parse("https://shop.example.com/users").expect("the shop has an address");
    let mut made = Made::default();
    for i in 0..count {
        let mut url = shop.clone();
        url.path_segments_mut().expect("https has a path").extend([PEOPLE[i % 8], "orders"]);
        url.query_pairs_mut().append_pair("page", &(i % 1000).to_string()).append_pair("status", STATES[i / 8 % 8]);
        made.add(url.as_str());
    }
    made.print();
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() == 2 && args[0] == "parse" {
        if let Err(e) = parse(&args[1]) {
            eprintln!("url: {}: {e}", args[1]);
            exit(1);
        }
        return;
    }
    let known = args.len() == 2 && matches!(args[0].as_str(), "resolve" | "build");
    match if known { args[1].parse::<i64>().unwrap_or(-1) } else { -1 } {
        ..0 => {
            eprintln!("{USAGE}");
            exit(2);
        }
        count if args[0] == "resolve" => resolve(count as usize),
        count => build(count as usize),
    }
}
