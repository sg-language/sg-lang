//! The server of HTTP in Rust, on hyper: what `../README.md` says every server of this folder
//! answers.
//!
//!     web PORT [--http2] [--tls CHAIN KEY] [--log-file PATH] [--log-net HOST:PORT]
//!
//! How the server is made (a thread for each processor, each with a runtime of one thread, a `LocalSet` and a
//! listener of its own, `SO_REUSEPORT`, `pipeline_flush`, and `http2::Builder` as it comes) is that of `frameworks/hyper` of HttpArena
//! (https://github.com/http-arena/HttpArena, commit 3ac680cc, MIT, (c) 2026 Diogo Martins). What each path
//! answers is ours.

use futures_util::stream;
use http::header::{AUTHORIZATION, CACHE_CONTROL, CONNECTION, CONTENT_LENGTH, CONTENT_TYPE, HeaderName, HeaderValue, USER_AGENT};
use http::{Method, Request, Response, StatusCode};
use http_body_util::combinators::UnsyncBoxBody;
use http_body_util::{BodyDataStream, BodyExt, Empty, Full, StreamBody};
use hyper::body::{Bytes, Frame, Incoming};
use hyper::server::conn::{http1, http2};
use hyper::service::service_fn;
use hyper_util::rt::{TokioExecutor, TokioIo};
use rustls::ServerConfig;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use socket2::{Domain, SockAddr, Socket};
use std::convert::Infallible;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::{Arc, LazyLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{io, thread};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpListener;
use tokio::runtime;
use tokio::time::{Instant, sleep_until};
use tokio_rustls::TlsAcceptor;
use tracing_appender::non_blocking::{NonBlockingBuilder, WorkerGuard};

type Body = UnsyncBoxBody<Bytes, Infallible>;

const PAGE: usize = 1024;
const LARGE: usize = 102_400;
const MEGABYTE: usize = 1_048_576;
const PIECE: usize = 65536;
const DOWNLOAD: usize = 10_485_760;
const CHUNKS: usize = 100;
const EVERY: Duration = Duration::from_millis(100);

const REQUEST_ID: HeaderName = HeaderName::from_static("x-request-id");

/// Byte O of every body made here is 32 + O % 64, so that each piece of 64 KB is the same.
static PATTERN: LazyLock<Bytes> = LazyLock::new(|| (0..MEGABYTE).map(|i| 32 + (i % 64) as u8).collect::<Vec<u8>>().into());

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

fn respond(status: StatusCode, kind: &'static str, body: impl Into<Bytes>) -> Response<Body> {
    let mut response = Response::new(Full::new(body.into()).boxed_unsync());
    *response.status_mut() = status;
    response.headers_mut().insert(CONTENT_TYPE, HeaderValue::from_static(kind));
    response
}

fn nothing(status: StatusCode) -> Response<Body> {
    let mut response = Response::new(Empty::new().boxed_unsync());
    *response.status_mut() = status;
    response
}

fn closing(mut response: Response<Body>) -> Response<Body> {
    response.headers_mut().insert(CONNECTION, HeaderValue::from_static("close"));
    response
}

/// One service calling another: who calls is asked, and the number of the request goes back with the answer.
fn call(request: &Request<Incoming>) -> Response<Body> {
    if !request.headers().contains_key(AUTHORIZATION) {
        return respond(StatusCode::UNAUTHORIZED, "text/plain", "who is it");
    }
    let mut response = respond(StatusCode::OK, "text/plain", "pong");
    if let Some(id) = request.headers().get(REQUEST_ID) {
        response.headers_mut().insert(REQUEST_ID, id.clone());
    }
    response
}

async fn order(request: Request<Incoming>) -> Response<Body> {
    let bad = || respond(StatusCode::BAD_REQUEST, "text/plain", "not an order");
    let Ok(body) = request.into_body().collect().await else { return bad() };
    let Ok(order) = serde_json::from_slice::<Order>(&body.to_bytes()) else { return bad() };
    let mut receipt = Receipt { id: order.id, customer: order.customer, currency: order.currency, lines: order.lines, total: 0 };
    for line in &mut receipt.lines {
        line.cents *= line.quantity;
        receipt.total += line.cents;
    }
    respond(StatusCode::OK, "application/json", serde_json::to_vec(&receipt).unwrap())
}

async fn upload(request: Request<Incoming>) -> Response<Body> {
    let mut body = request.into_body();
    let mut hash = Sha256::new();
    while let Some(frame) = body.frame().await {
        match frame {
            Ok(frame) => {
                if let Some(data) = frame.data_ref() {
                    hash.update(data);
                }
            }
            Err(_) => return nothing(StatusCode::BAD_REQUEST),
        }
    }
    let hex: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    respond(StatusCode::OK, "text/plain", hex)
}

/// What a form brought: its fields and the bytes of their names and values, its files and theirs.
async fn form(request: Request<Incoming>) -> Response<Body> {
    let (mut fields, mut bytes, mut files, mut size) = (0, 0, 0, 0);
    let kind = request.headers().get(CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    if let Ok(boundary) = multer::parse_boundary(&kind) {
        let mut parts = multer::Multipart::new(BodyDataStream::new(request.into_body()), boundary);
        loop {
            let mut part = match parts.next_field().await {
                Ok(Some(part)) => part,
                Ok(None) => break,
                Err(_) => return nothing(StatusCode::BAD_REQUEST),
            };
            let mut n = 0;
            loop {
                match part.chunk().await {
                    Ok(Some(chunk)) => n += chunk.len(),
                    Ok(None) => break,
                    Err(_) => return nothing(StatusCode::BAD_REQUEST),
                }
            }
            if part.file_name().is_none() {
                fields += 1;
                bytes += part.name().unwrap_or("").len() + n;
            } else {
                files += 1;
                size += n;
            }
        }
    } else {
        let Ok(body) = request.into_body().collect().await else { return nothing(StatusCode::BAD_REQUEST) };
        for (name, value) in form_urlencoded::parse(&body.to_bytes()) {
            fields += 1;
            bytes += name.len() + value.len();
        }
    }
    respond(StatusCode::OK, "text/plain", format!("fields={fields} bytes={bytes} files={files} size={size}\n"))
}

/// `count` pieces of `size` bytes, each handed over by itself.
fn pieces(kind: &'static str, count: usize, size: usize) -> Response<Body> {
    let piece = PATTERN.slice(..size);
    let body = StreamBody::new(stream::iter((0..count).map(move |_| Ok::<_, Infallible>(Frame::data(piece.clone())))));
    let mut response = Response::new(body.boxed_unsync());
    response.headers_mut().insert(CONTENT_TYPE, HeaderValue::from_static(kind));
    response
}

/// An event each 100 ms until the client is gone, each with the moment it was due, so that one that is
/// late is seen to be.
fn events(more: &'static str) -> Response<Body> {
    let wall = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let body = StreamBody::new(stream::unfold((Instant::now(), wall), move |(due, wall)| async move {
        let (due, wall) = (due + EVERY, wall + EVERY);
        sleep_until(due).await;
        let event = format!("data: {}{more}\n\n", wall.as_micros());
        Some((Ok::<_, Infallible>(Frame::data(Bytes::from(event))), (due, wall)))
    }));
    let mut response = Response::new(body.boxed_unsync());
    response.headers_mut().insert(CONTENT_TYPE, HeaderValue::from_static("text/event-stream"));
    response.headers_mut().insert(CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    response
}

static LONG: LazyLock<String> = LazyLock::new(|| format!(" {}", std::str::from_utf8(&PATTERN[..PAGE]).unwrap()));

async fn answer(request: Request<Incoming>, logged: bool) -> Result<Response<Body>, Infallible> {
    let ok = StatusCode::OK;
    Ok(match (request.method(), request.uri().path()) {
        (&Method::GET, "/ping") => {
            if logged {
                let agent = String::from_utf8_lossy(request.headers().get(USER_AGENT).map_or(b"", |v| v.as_bytes()));
                tracing::info!(method = "GET", path = "/ping", status = 200, agent = &*agent, "request served");
            }
            respond(ok, "text/plain", "pong")
        }
        (&Method::GET, "/page") => respond(ok, "text/html", PATTERN.slice(..PAGE)),
        (&Method::GET, "/large") => respond(ok, "application/octet-stream", PATTERN.slice(..LARGE)),
        (&Method::GET, "/last") => closing(respond(ok, "application/octet-stream", PATTERN.slice(..LARGE))),
        (&Method::GET, "/megabyte") => respond(ok, "application/octet-stream", PATTERN.clone()),
        (&Method::GET, "/call") => call(&request),
        (&Method::GET, "/download") => {
            let mut response = pieces("application/octet-stream", DOWNLOAD / PIECE, PIECE);
            response.headers_mut().insert(CONTENT_LENGTH, HeaderValue::from(DOWNLOAD));
            response
        }
        (&Method::GET, "/chunks") => pieces("text/csv", CHUNKS, PAGE),
        (&Method::GET, "/events") => events(""),
        (&Method::GET, "/events/long") => events(LONG.as_str()),
        (&Method::POST, "/json") => order(request).await,
        (&Method::POST, "/upload") => upload(request).await,
        (&Method::POST, "/form") => form(request).await,
        (&Method::GET | &Method::POST, _) => nothing(StatusCode::NOT_FOUND),
        _ => nothing(StatusCode::METHOD_NOT_ALLOWED),
    })
}

fn create_socket(addr: SocketAddr) -> io::Result<Socket> {
    let socket = Socket::new(Domain::IPV4, socket2::Type::STREAM, None)?;
    #[cfg(unix)]
    socket.set_reuse_port(true)?;
    socket.set_reuse_address(true)?;
    socket.set_nodelay(true)?;
    socket.set_nonblocking(true)?;
    socket.bind(&SockAddr::from(addr))?;
    socket.listen(4096)?;
    Ok(socket)
}

fn load_tls(chain: &str, key: &str, protocol: &[u8]) -> Arc<ServerConfig> {
    let open = |path: &str| io::BufReader::new(std::fs::File::open(path).unwrap_or_else(|e| fail(&format!("{path}: {e}"))));
    let certs = rustls_pemfile::certs(&mut open(chain)).filter_map(|r| r.ok()).collect();
    let key = rustls_pemfile::private_key(&mut open(key)).ok().flatten().unwrap_or_else(|| fail("the key does not read"));
    // A connection is TLS 1.3 with X25519 and AES-128-GCM and nothing else, as in the other servers of this folder (`../README.md`).
    let provider = Arc::new(rustls::crypto::CryptoProvider {
        cipher_suites: vec![rustls::crypto::aws_lc_rs::cipher_suite::TLS13_AES_128_GCM_SHA256],
        kx_groups: vec![rustls::crypto::aws_lc_rs::kx_group::X25519],
        ..rustls::crypto::aws_lc_rs::default_provider()
    });
    let mut config = ServerConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap_or_else(|e| fail(&e.to_string()))
        .with_no_client_auth()
        .with_single_cert(certs, key)
        .unwrap_or_else(|e| fail(&e.to_string()));
    config.alpn_protocols = vec![protocol.to_vec()];
    Arc::new(config)
}

/// One connection, over HTTP/1.1 or, when `http` is `None`, over HTTP/2.
async fn answer_all(stream: impl AsyncRead + AsyncWrite + Unpin + 'static, http: Option<http1::Builder>, logged: bool) {
    let (io, service) = (TokioIo::new(stream), service_fn(move |request| answer(request, logged)));
    let _ = match http {
        Some(http) => http.serve_connection(io, service).await,
        None => http2::Builder::new(TokioExecutor::new()).serve_connection(io, service).await,
    };
}

async fn serve(port: u16, over_http2: bool, tls: Option<Arc<ServerConfig>>, logged: bool) -> io::Result<()> {
    let socket = create_socket(SocketAddr::from((Ipv4Addr::UNSPECIFIED, port)))?;
    let listener = TcpListener::from_std(socket.into())?;
    let mut http = http1::Builder::new();
    http.pipeline_flush(true);
    let acceptor = tls.map(TlsAcceptor::from);
    loop {
        // Too many open files, say: try again soon.
        let Ok((stream, _)) = listener.accept().await else {
            tokio::time::sleep(Duration::from_millis(10)).await;
            continue;
        };
        let _ = stream.set_nodelay(true);
        let http = (!over_http2).then(|| http.clone());
        let acceptor = acceptor.clone();
        tokio::task::spawn_local(async move {
            match acceptor {
                Some(acceptor) => {
                    if let Ok(stream) = acceptor.accept(stream).await {
                        answer_all(stream, http, logged).await;
                    }
                }
                None => answer_all(stream, http, logged).await,
            }
        });
    }
}

fn fail(why: &str) -> ! {
    eprintln!("web: {why}");
    std::process::exit(1);
}

fn usage() -> ! {
    eprintln!("usage: web PORT [--http2] [--tls CHAIN KEY] [--log-file PATH] [--log-net HOST:PORT]");
    std::process::exit(2);
}

/// Lines of JSON written by a thread of their own, none of them dropped.
fn log_to(to: impl io::Write + Send + 'static) -> WorkerGuard {
    let (writer, guard) = NonBlockingBuilder::default().lossy(false).finish(to);
    tracing_subscriber::fmt().json().with_writer(writer).init();
    guard
}

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(port) = args.first().and_then(|p| p.parse::<u16>().ok()) else { usage() };
    let over_http2 = args.iter().any(|a| a == "--http2");
    let mut tls = None;
    let mut guard = None;
    let mut i = 1;
    while i < args.len() {
        match (args[i].as_str(), args.len() - i) {
            ("--http2", _) => i += 1,
            ("--tls", 3..) => {
                tls = Some(load_tls(&args[i + 1], &args[i + 2], if over_http2 { b"h2" } else { b"http/1.1" }));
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
    let logged = guard.is_some();
    let run = move |tls| {
        let rt = runtime::Builder::new_current_thread().enable_all().build().unwrap();
        tokio::task::LocalSet::new().block_on(&rt, serve(port, over_http2, tls, logged))
    };
    for _ in 1..num_cpus::get() {
        let tls = tls.clone();
        thread::spawn(move || run(tls).unwrap_or_else(|e| fail(&e.to_string())));
    }
    run(tls).unwrap_or_else(|e| fail(&e.to_string()));
    Ok(())
}
