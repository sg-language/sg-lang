//! The server of HTTP/1.1 in Rust, on actix-web: what `../README.md` says every server of this folder
//! answers.
//!
//!     web PORT [--tls CHAIN KEY] [--log-file PATH] [--log-net HOST:PORT]
//!
//! How the server is made (a worker for each processor, `max_connections`, `tcp_nodelay`, mimalloc) is that of
//! `frameworks/actix` of HttpArena (https://github.com/http-arena/HttpArena, commit 3ac680cc, MIT, (c) 2026
//! Diogo Martins). What each path answers is ours, with the extractors its documentation shows, and so are
//! the two limits of time, which are those SG's server has: left as they are, 5 seconds each, silent clients
//! would be closed before their memory is read.

use actix_multipart::Multipart;
use actix_web::body::SizedStream;
use actix_web::http::header::{CACHE_CONTROL, USER_AGENT};
use actix_web::rt::time::{Instant, sleep_until};
use actix_web::web::Bytes;
use actix_web::{App, Error, HttpRequest, HttpResponse, HttpServer, guard, web};
use futures_util::{StreamExt, TryStreamExt, stream};
use rustls::ServerConfig;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io;
use std::sync::{Arc, LazyLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tracing_appender::non_blocking::{NonBlockingBuilder, WorkerGuard};
use tracing_subscriber::filter::Targets;
use tracing_subscriber::prelude::*;

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

const PIECE: usize = 65536;
const DOWNLOAD: usize = 10_485_760;
const CHUNKS: usize = 100;
const EVERY: Duration = Duration::from_millis(100);

/// Byte O of every body made here is 32 + O % 64, so that each piece of 64 KB is the same.
static PATTERN: LazyLock<Bytes> = LazyLock::new(|| (0..102_400).map(|i| 32 + (i % 64) as u8).collect::<Vec<u8>>().into());

#[derive(Deserialize, Serialize)]
struct OrderLine {
    sku: String,
    name: String,
    quantity: i64,
    cents: i64,
}

#[derive(Deserialize)]
#[allow(dead_code)]
struct Order {
    id: i64,
    customer: String,
    email: String,
    currency: String,
    paid: bool,
    lines: Vec<OrderLine>,
}

#[derive(Serialize)]
struct Receipt {
    id: i64,
    customer: String,
    currency: String,
    lines: Vec<OrderLine>,
    total: i64,
}

#[derive(Clone, Copy)]
struct Logged(bool);

async fn ping(request: HttpRequest, logged: web::Data<Logged>) -> HttpResponse {
    if logged.0 {
        let agent = String::from_utf8_lossy(request.headers().get(USER_AGENT).map_or(b"", |v| v.as_bytes()));
        tracing::info!(method = "GET", path = request.path(), status = 200, agent = &*agent, "request served");
    }
    HttpResponse::Ok().content_type("text/plain").body("pong")
}

async fn page() -> HttpResponse {
    HttpResponse::Ok().content_type("text/html").body(PATTERN.slice(..1024))
}

async fn large() -> HttpResponse {
    HttpResponse::Ok().content_type("application/octet-stream").body(PATTERN.clone())
}

async fn last() -> HttpResponse {
    HttpResponse::Ok().force_close().content_type("application/octet-stream").body(PATTERN.clone())
}

/// An order that does not read is answered with 400 by the extractor.
async fn order(order: web::Json<Order>) -> HttpResponse {
    let order = order.into_inner();
    let mut receipt = Receipt { id: order.id, customer: order.customer, currency: order.currency, lines: order.lines, total: 0 };
    for line in &mut receipt.lines {
        line.cents *= line.quantity;
        receipt.total += line.cents;
    }
    HttpResponse::Ok().json(receipt)
}

async fn upload(mut body: web::Payload) -> Result<HttpResponse, Error> {
    let mut hash = Sha256::new();
    while let Some(chunk) = body.next().await {
        hash.update(&chunk?);
    }
    let hex: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    Ok(HttpResponse::Ok().content_type("text/plain").body(hex))
}

/// What a form brought: its fields and the bytes of their names and values, its files and theirs.
fn brought(fields: usize, bytes: usize, files: usize, size: usize) -> HttpResponse {
    HttpResponse::Ok().content_type("text/plain").body(format!("fields={fields} bytes={bytes} files={files} size={size}\n"))
}

async fn form(form: web::Form<Vec<(String, String)>>) -> HttpResponse {
    brought(form.len(), form.iter().map(|(name, value)| name.len() + value.len()).sum(), 0, 0)
}

async fn parts(mut parts: Multipart) -> Result<HttpResponse, Error> {
    let (mut fields, mut bytes, mut files, mut size) = (0, 0, 0, 0);
    while let Some(mut part) = parts.try_next().await? {
        let mut n = 0;
        while let Some(chunk) = part.try_next().await? {
            n += chunk.len();
        }
        let named = part.content_disposition().is_some_and(|d| d.get_filename().is_some());
        if named {
            files += 1;
            size += n;
        } else {
            fields += 1;
            bytes += part.name().unwrap_or("").len() + n;
        }
    }
    Ok(brought(fields, bytes, files, size))
}

fn pieces(count: usize, size: usize) -> impl futures_util::Stream<Item = Result<Bytes, Error>> {
    let piece = PATTERN.slice(..size);
    stream::iter((0..count).map(move |_| Ok(piece.clone())))
}

async fn download() -> HttpResponse {
    HttpResponse::Ok().content_type("application/octet-stream").body(SizedStream::new(DOWNLOAD as u64, pieces(DOWNLOAD / PIECE, PIECE)))
}

async fn chunks() -> HttpResponse {
    HttpResponse::Ok().content_type("text/csv").streaming(pieces(CHUNKS, 1024))
}

/// An event each 100 ms until the client is gone, each with the moment it was due, so that one that is
/// late is seen to be.
fn told(more: &'static str) -> HttpResponse {
    let wall = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let body = stream::unfold((Instant::now(), wall), move |(due, wall)| async move {
        let (due, wall) = (due + EVERY, wall + EVERY);
        sleep_until(due).await;
        let event = format!("data: {}{more}\n\n", wall.as_micros());
        Some((Ok::<_, Error>(Bytes::from(event)), (due, wall)))
    });
    HttpResponse::Ok().content_type("text/event-stream").insert_header((CACHE_CONTROL, "no-cache")).streaming(body)
}

static LONG: LazyLock<String> = LazyLock::new(|| format!(" {}", std::str::from_utf8(&PATTERN[..1024]).unwrap()));

async fn events() -> HttpResponse {
    told("")
}

async fn long_events() -> HttpResponse {
    told(LONG.as_str())
}

fn load_tls(chain: &str, key: &str) -> ServerConfig {
    let open = |path: &str| io::BufReader::new(std::fs::File::open(path).unwrap_or_else(|e| fail(&format!("{path}: {e}"))));
    let certs = rustls_pemfile::certs(&mut open(chain)).filter_map(|r| r.ok()).collect();
    let key = rustls_pemfile::private_key(&mut open(key)).ok().flatten().unwrap_or_else(|| fail("the key does not read"));
    // A connection is TLS 1.3 with X25519 and AES-128-GCM and nothing else, as in the other servers of this folder (`../README.md`).
    let provider = Arc::new(rustls::crypto::CryptoProvider {
        cipher_suites: vec![rustls::crypto::aws_lc_rs::cipher_suite::TLS13_AES_128_GCM_SHA256],
        kx_groups: vec![rustls::crypto::aws_lc_rs::kx_group::X25519],
        ..rustls::crypto::aws_lc_rs::default_provider()
    });
    ServerConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap_or_else(|e| fail(&e.to_string()))
        .with_no_client_auth()
        .with_single_cert(certs, key)
        .unwrap_or_else(|e| fail(&e.to_string()))
}

fn fail(why: &str) -> ! {
    eprintln!("web: {why}");
    std::process::exit(1);
}

fn usage() -> ! {
    eprintln!("usage: web PORT [--tls CHAIN KEY] [--log-file PATH] [--log-net HOST:PORT]");
    std::process::exit(2);
}

/// Lines of JSON written by a thread of their own, none of them dropped.
fn log_to(to: impl io::Write + Send + 'static) -> WorkerGuard {
    let (writer, guard) = NonBlockingBuilder::default().lossy(false).finish(to);
    // The lines of this program alone: actix writes some of its own when it starts.
    let ours = Targets::new().with_target(env!("CARGO_CRATE_NAME"), tracing::Level::INFO);
    let lines = tracing_subscriber::fmt::layer().json().with_writer(writer);
    tracing_subscriber::registry().with(ours).with(lines).init();
    guard
}

#[actix_web::main]
async fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(port) = args.first().and_then(|p| p.parse::<u16>().ok()) else { usage() };
    let mut tls = None;
    let mut guard = None;
    let mut i = 1;
    while i < args.len() {
        match (args[i].as_str(), args.len() - i) {
            ("--tls", 3..) => {
                tls = Some(load_tls(&args[i + 1], &args[i + 2]));
                i += 3;
            }
            ("--log-file", 2..) => {
                let file = std::fs::File::options().append(true).create(true).open(&args[i + 1]);
                guard = Some(log_to(file.unwrap_or_else(|e| fail(&format!("{}: {e}", args[i + 1])))));
                i += 2;
            }
            ("--log-net", 2..) => {
                let stream = std::net::TcpStream::connect(&args[i + 1]);
                guard = Some(log_to(stream.unwrap_or_else(|e| fail(&format!("{}: {e}", args[i + 1])))));
                i += 2;
            }
            _ => usage(),
        }
    }
    let logged = Logged(guard.is_some());
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
    let server = HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(logged))
            .app_data(web::FormConfig::default().limit(1024 * 1024))
            .route("/ping", web::get().to(ping))
            .route("/page", web::get().to(page))
            .route("/large", web::get().to(large))
            .route("/last", web::get().to(last))
            .route("/download", web::get().to(download))
            .route("/chunks", web::get().to(chunks))
            .route("/events", web::get().to(events))
            .route("/events/long", web::get().to(long_events))
            .route("/json", web::post().to(order))
            .route("/upload", web::post().to(upload))
            .service(
                web::resource("/form")
                    .route(web::post().guard(guard::Header("content-type", "application/x-www-form-urlencoded")).to(form))
                    .route(web::post().to(parts)),
            )
    })
    .workers(workers)
    .max_connections(100_000)
    .tcp_nodelay(true)
    .keep_alive(Duration::from_secs(130))
    .client_request_timeout(Duration::from_secs(30));
    let server = match tls {
        Some(tls) => server.bind_rustls_0_23(("0.0.0.0", port), tls)?,
        None => server.bind(("0.0.0.0", port))?,
    };
    server.run().await
}
