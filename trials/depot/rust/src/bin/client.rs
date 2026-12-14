//! The client of `depot` in Rust, on reqwest (choices 3444-3450), as `../../README.md` describes it:
//! a task for each session of the scenario, its requests one after another, each body read from its
//! pieces as it is sent; what came back is written for `../../check.py` to hold to its model.
//!
//!     depot-client BASE SCENARIO OUT [--ca FILE]

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use bytes::Bytes;
use depot::Generator;
use reqwest::header::{CONTENT_LENGTH, CONTENT_TYPE};
use sha2::{Digest, Sha256};

const SMALL_BODY: u64 = 65536;

#[derive(Clone)]
enum Piece {
    Text(Vec<u8>),
    Run(u64, u64),
}

impl Piece {
    fn length(&self) -> u64 {
        match self {
            Piece::Text(text) => text.len() as u64,
            Piece::Run(_, n) => *n,
        }
    }
}

struct Request {
    method: reqwest::Method,
    target: String,
    headers: Vec<(String, String)>,
    has_body: bool,
    chunked: bool,
    pieces: Vec<Piece>,
    /// The SHA-256 and the length of the body, `-` without one: made before the sessions start.
    was_sent: String,
}

/// A body read from its pieces as it is sent: never held whole.
struct Pieces {
    list: Vec<Piece>,
    at: usize,
    done: u64,
    generator: Generator,
}

impl Pieces {
    fn new(list: Vec<Piece>) -> Pieces {
        Pieces { list, at: 0, done: 0, generator: Generator::new(0) }
    }

    /// The next piece of at most 64 KB; `None` at the end.
    fn next_bytes(&mut self) -> Option<Bytes> {
        while self.at < self.list.len() {
            let length = self.list[self.at].length();
            if self.done == length {
                self.at += 1;
                self.done = 0;
                continue;
            }
            let n = (length - self.done).min(65536) as usize;
            let mut buffer = vec![0u8; n];
            match &self.list[self.at] {
                Piece::Run(seed, _) => {
                    if self.done == 0 {
                        self.generator = Generator::new(*seed);
                    }
                    self.generator.fill(&mut buffer);
                }
                Piece::Text(text) => buffer.copy_from_slice(&text[self.done as usize..self.done as usize + n]),
            }
            self.done += n as u64;
            return Some(Bytes::from(buffer));
        }
        None
    }
}

/// The SHA-256 and the length of a body's bytes, made again from its pieces.
fn sent(list: &[Piece]) -> String {
    let mut pieces = Pieces::new(list.to_vec());
    let mut hash = Sha256::new();
    let mut length = 0u64;
    while let Some(bytes) = pieces.next_bytes() {
        hash.update(&bytes);
        length += bytes.len() as u64;
    }
    format!("{}.{length}", hex::encode(hash.finalize()))
}

// An error and each of its causes, the address reqwest names left out.
fn words(e: reqwest::Error) -> String {
    let e = e.without_url();
    let mut text = format!("{e}");
    let mut cause = std::error::Error::source(&e);
    while let Some(c) = cause {
        text.push_str(&format!(": {c}"));
        cause = c.source();
    }
    text.replace(['\t', '\n'], " ")
}

async fn ask(client: &reqwest::Client, base: &str, session: usize, index: usize, r: Request) -> String {
    let mut line = format!("{session}\t{index}\t");
    let was_sent = r.was_sent;
    let address = if r.target.starts_with("http") { r.target.clone() } else { format!("{base}{}", r.target) };
    let mut builder = client.request(r.method, address);
    for (name, value) in &r.headers {
        builder = builder.header(name, value);
    }
    if r.has_body {
        let total: u64 = r.pieces.iter().map(Piece::length).sum();
        let mut pieces = Pieces::new(r.pieces);
        let stream = futures_util::stream::poll_fn(move |_| std::task::Poll::Ready(pieces.next_bytes().map(Ok::<Bytes, std::io::Error>)));
        if !r.chunked {
            builder = builder.header(CONTENT_LENGTH, total);
        }
        builder = builder.body(reqwest::Body::wrap_stream(stream));
    }
    let mut answer = match builder.send().await {
        Ok(answer) => answer,
        Err(e) => return format!("{line}E\t{}\t-\t{was_sent}\n", words(e)),
    };
    let kind = answer.headers().get(CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or("-").to_string();
    line.push_str(&format!("{}\t{kind}\t", answer.status().as_u16()));
    let mut hash = Sha256::new();
    let mut start = Vec::new();
    let mut length = 0u64;
    loop {
        match answer.chunk().await {
            Ok(Some(chunk)) => {
                hash.update(&chunk);
                if length <= SMALL_BODY {
                    start.extend_from_slice(&chunk);
                }
                length += chunk.len() as u64;
            }
            Ok(None) => break,
            Err(e) => return format!("{line}(the body failed: {})\t{was_sent}\n", words(e)),
        }
    }
    if length <= SMALL_BODY {
        line.push('b');
        line.push_str(&STANDARD.encode(&start));
    } else {
        line.push_str(&format!("h{}.{length}", hex::encode(hash.finalize())));
    }
    format!("{line}\t{was_sent}\n")
}

fn read_scenario(text: &str) -> Vec<Vec<Request>> {
    let mut sessions: Vec<Vec<Request>> = Vec::new();
    for line in text.lines().filter(|line| !line.is_empty()) {
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields.len(), 5, "not a line of a scenario: {line}");
        let session: usize = fields[0].parse().expect("a session");
        while sessions.len() <= session {
            sessions.push(Vec::new());
        }
        let mut r = Request {
            method: reqwest::Method::from_bytes(fields[1].as_bytes()).expect("a method"),
            target: fields[2].to_string(),
            headers: Vec::new(),
            has_body: fields[4] != "-",
            chunked: fields[4].starts_with("C:"),
            pieces: Vec::new(),
            was_sent: "-".to_string(),
        };
        if fields[3] != "-" {
            for header in fields[3].split('|') {
                let (name, value) = header.split_once(": ").expect("a header");
                r.headers.push((name.to_string(), value.to_string()));
            }
        }
        if r.has_body && fields[4].len() > 2 {
            for word in fields[4][2..].split(',') {
                if let Some(text) = word.strip_prefix('t') {
                    r.pieces.push(Piece::Text(STANDARD.decode(text).expect("Base64")));
                } else {
                    let (seed, length) = word[1..].split_once('.').expect("a piece");
                    r.pieces.push(Piece::Run(seed.parse().expect("a seed"), length.parse().expect("a length")));
                }
            }
        }
        if r.has_body {
            r.was_sent = sent(&r.pieces);
        }
        sessions[session].push(r);
    }
    sessions
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 4 && (args.len() != 6 || args[4] != "--ca") {
        eprintln!("usage: depot-client BASE SCENARIO OUT [--ca FILE]");
        std::process::exit(2);
    }
    let text = std::fs::read_to_string(&args[2]).unwrap_or_else(|e| {
        eprintln!("depot-client: {}: {e}", args[2]);
        std::process::exit(1);
    });
    let mut builder = reqwest::Client::builder().no_proxy().pool_max_idle_per_host(100);
    if args.len() == 6 {
        let pem = std::fs::read(&args[5]).unwrap_or_else(|e| {
            eprintln!("depot-client: {}: {e}", args[5]);
            std::process::exit(1);
        });
        let root = reqwest::Certificate::from_pem(&pem).expect("a root");
        builder = builder.tls_built_in_root_certs(false).add_root_certificate(root);
    }
    let client = builder.build().expect("a client");
    let base = args[1].clone();
    let mut running = Vec::new();
    for (session, requests) in read_scenario(&text).into_iter().enumerate() {
        let (client, base) = (client.clone(), base.clone());
        running.push(tokio::spawn(async move {
            let mut lines = String::new();
            for (index, r) in requests.into_iter().enumerate() {
                lines.push_str(&ask(&client, &base, session, index, r).await);
            }
            lines
        }));
    }
    let mut out = String::new();
    for task in running {
        out.push_str(&task.await.expect("a session"));
    }
    if let Err(e) = std::fs::write(&args[3], out) {
        eprintln!("depot-client: {e}");
        std::process::exit(1);
    }
}
