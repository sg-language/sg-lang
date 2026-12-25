// `url` in Rust, on the crate `url` (choices 4042 to 4045, 4306). See ../sg/url.sg for what it prints.

use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::process::exit;
use url::Url;

const USAGE: &str = "usage: url parse FILE | resolve COUNT near|far | build COUNT plain|letters|long";
const PAGE: &str = "https://docs.example.com/guide/start/index.html?lang=en";
const DEEP_PAGE: &str = "https://www.example.org/docs/2026/guides/setup/linux/server/index.html?lang=en&v=12#install";
const NEAR: [&str; 8] = ["install.html", "../api/list.html#items", "/search?q=x", "?lang=tr", "#top", "./../../a/b/../c", "images/logo.png", "https://cdn.example.com/x.js"];
const FAR: [&str; 8] = ["../../../../images/a.png", "../../..", "../../../../../../../../top.html", "https://www.example.com/a/b/c.html?x=1", "http://cdn.example.net:8080/lib.js", "./././changes.html", "one/two/three/../../four.html", "../././../x/../y/?q=1#z"];
const PEOPLE: [&str; 8] = ["ada", "grace hopper", "a/b", "ayşe", "50%", "linus", "日本", "x?y#z"];
const STATES: [&str; 8] = ["open", "open&paid", "a=b", "café", "x+y", "sent", "100%", "a/b"];
const FAR_PEOPLE: [&str; 8] = ["Ayşe Yılmaz", "Łukasz Żółć", "Дмитрий", "山田太郎", "김민준", "Χρήστος", "Søren Ærø", "渋谷区神南一丁目"];
const FAR_STATES: [&str; 8] = ["açık", "отправлен", "発送済み", "완료", "εξέλιξη", "übermäßig", "zrušeno", "çözüldü"];
const TITLES: [&str; 8] = ["Quarterly report 2026 - final version reviewed by the board.pdf", "Minutes of the meeting on the new warehouse in Rotterdam - part 2.docx", "How to move a database of two terabytes without stopping the shop", "Invoice 2026-004417 for Hansen and Sons Shipping - corrected copy.pdf", "Photos of the autumn exhibition 0001 to 0480 - selected by Marta.zip", "Answers to the questions of the auditors about the travel costs of 2025.xlsx", "A long walk along the coast from Whitby to Scarborough in three days", "Release notes of version 14.2.1 with everything that changed since 14.1.0.md"];
const RETURNS: [&str; 8] = ["https://shop.example.com/cart?item=48213&from=mail#delivery", "https://www.example.org/account/orders/2026/11/A-99120?tab=invoices&print=1", "https://shop.example.com/search?q=winter-boots&size=42&color=brown&page=3", "https://help.example.com/articles/1182/return-a-parcel?lang=en#step-4", "https://www.example.org/calendar/2026/12/25?view=week&zone=Europe/Istanbul", "https://shop.example.com/lists/holiday/shared?token=b1946ac92492d2347c6235b4d2611184", "https://news.example.net/2026/12/the-year-in-numbers.html?ref=front&position=2", "https://shop.example.com/checkout/payment?step=2&method=card&retry=1"];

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
                // An IPv6 host is given in its brackets, which SG and Go leave out.
                hosts += url.host_str().map_or(0, |host| host.trim_matches(['[', ']']).len());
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

fn resolve(count: usize, page: &str, links: [&str; 8]) {
    let page = Url::parse(page).expect("the page has an address");
    let mut made = Made::default();
    for i in 0..count {
        match page.join(links[i % 8]) {
            Ok(url) => made.add(url.as_str()),
            Err(e) => {
                eprintln!("url: {e}");
                exit(1);
            }
        }
    }
    made.print();
}

fn build(count: usize, people: [&str; 8], states: [&str; 8]) {
    let shop = Url::parse("https://shop.example.com/users").expect("the shop has an address");
    let mut made = Made::default();
    for i in 0..count {
        let mut url = shop.clone();
        url.path_segments_mut().expect("https has a path").extend([people[i % 8], "orders"]);
        url.query_pairs_mut().append_pair("page", &(i % 1000).to_string()).append_pair("status", states[i / 8 % 8]);
        made.add(url.as_str());
    }
    made.print();
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let count = |word: &str| word.parse::<i64>().ok().filter(|n| *n >= 0).map(|n| n as usize);
    match words[..] {
        ["parse", path] => {
            if let Err(e) = parse(path) {
                eprintln!("url: {path}: {e}");
                exit(1);
            }
        }
        [way, number, form] if let Some(count) = count(number) => match (way, form) {
            ("resolve", "near") => resolve(count, PAGE, NEAR),
            ("resolve", "far") => resolve(count, DEEP_PAGE, FAR),
            ("build", "plain") => build(count, PEOPLE, STATES),
            ("build", "letters") => build(count, FAR_PEOPLE, FAR_STATES),
            ("build", "long") => build(count, TITLES, RETURNS),
            _ => wrong(),
        },
        _ => wrong(),
    }
}

fn wrong() -> ! {
    eprintln!("{USAGE}");
    exit(2);
}
