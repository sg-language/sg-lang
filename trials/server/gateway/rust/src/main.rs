//! The gateway in Rust, on hyper: what `../README.md` says every gateway of this folder does.
//!
//!     gateway PORT [--http2] BACKEND BACKEND...
//!
//! The server is that of `examples/gateway.rs` of hyper. That example makes a connection for each request; the client
//! here is the one of `hyper-util`, which keeps them, as `examples/reverse-proxy` of axum has it. Which back end is
//! asked, and which headers are for one connection alone, neither says, and is ours.

use http_body_util::combinators::BoxBody;
use http_body_util::{BodyExt, Empty};
use hyper::body::{Body, Bytes, Incoming};
use hyper::header::{CONNECTION, EXPECT, HOST, HeaderMap, HeaderName, HeaderValue, PROXY_AUTHENTICATE, PROXY_AUTHORIZATION, TE, TRAILER, TRANSFER_ENCODING, UPGRADE, VIA};
use hyper::http::uri::{Authority, PathAndQuery, Scheme};
use hyper::server::conn::{http1, http2};
use hyper::service::service_fn;
use hyper::{Request, Response, StatusCode, Uri, Version};
use hyper_util::client::legacy::Client;
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::rt::{TokioExecutor, TokioIo, TokioTimer};
use std::convert::Infallible;
use std::net::{IpAddr, Ipv4Addr};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::time::{Duration, Instant};
use tokio::net::TcpListener;

type Sent = BoxBody<Bytes, hyper::Error>;

/// How long a back end that did not answer is left alone.
const LEFT_ALONE: Duration = Duration::from_secs(1);

/// What is for one connection alone (RFC 9110, 7.6.1), with those that proxies have added to it.
static HOP: [HeaderName; 9] = [
    CONNECTION,
    TE,
    TRAILER,
    TRANSFER_ENCODING,
    UPGRADE,
    PROXY_AUTHENTICATE,
    PROXY_AUTHORIZATION,
    HeaderName::from_static("keep-alive"),
    HeaderName::from_static("proxy-connection"),
];
const FORWARDED: HeaderName = HeaderName::from_static("forwarded");
const FORWARDED_FOR: HeaderName = HeaderName::from_static("x-forwarded-for");
const FORWARDED_HOST: HeaderName = HeaderName::from_static("x-forwarded-host");
const FORWARDED_PROTO: HeaderName = HeaderName::from_static("x-forwarded-proto");

struct Backend {
    address: Authority,
    /// When it is asked again, in milliseconds since the start; 0 for one that answers.
    again: AtomicU64,
}

struct Gateway {
    backends: Vec<Backend>,
    turn: AtomicUsize,
    began: Instant,
    client: Client<HttpConnector, Sent>,
}

fn without_hops(headers: &mut HeaderMap) {
    let named: Vec<HeaderName> = headers.get_all(CONNECTION).iter().filter_map(|v| v.to_str().ok()).flat_map(|v| v.split(',')).filter_map(|n| n.trim().parse().ok()).collect();
    for name in HOP.iter().chain(&named) {
        headers.remove(name);
    }
}

fn bad_gateway() -> Response<Sent> {
    let mut answer = Response::new(Empty::new().map_err(|never| match never {}).boxed());
    *answer.status_mut() = StatusCode::BAD_GATEWAY;
    answer
}

impl Gateway {
    fn now(&self) -> u64 {
        self.began.elapsed().as_millis() as u64
    }

    /// The next in turn, those left alone passed over while there is another, and never BUT.
    fn next(&self, but: Option<usize>) -> Option<usize> {
        let (first, now, count) = (self.turn.fetch_add(1, Relaxed), self.now(), self.backends.len());
        let mut left = (0..count).map(|i| (first + i) % count).filter(|&i| Some(i) != but);
        left.clone().find(|&i| self.backends[i].again.load(Relaxed) <= now).or_else(|| left.next())
    }

    async fn pass(&self, mut request: Request<Incoming>, peer: IpAddr) -> Response<Sent> {
        let host = request.headers_mut().remove(HOST).or_else(|| HeaderValue::from_str(request.uri().authority()?.as_str()).ok());
        let path = request.uri().path_and_query().cloned().unwrap_or(PathAndQuery::from_static("/"));
        let (mut head, body) = request.into_parts();
        let headers = &mut head.headers;
        without_hops(headers);
        for name in [EXPECT, FORWARDED] {
            headers.remove(name);
        }
        headers.insert(FORWARDED_FOR, HeaderValue::from_str(&peer.to_string()).unwrap());
        headers.insert(FORWARDED_PROTO, HeaderValue::from_static("http"));
        match host {
            Some(host) => headers.insert(FORWARDED_HOST, host),
            None => headers.remove(FORWARDED_HOST),
        };
        head.version = Version::HTTP_11;
        let nothing = body.is_end_stream();
        let mut body = Some(body.boxed());
        let mut tried = None;
        while let Some(one) = self.next(tried) {
            let backend = &self.backends[one];
            let mut head = head.clone();
            head.uri = Uri::builder().scheme(Scheme::HTTP).authority(backend.address.clone()).path_and_query(path.clone()).build().unwrap();
            let body = body.take().unwrap_or_else(|| Empty::new().map_err(|never| match never {}).boxed());
            match self.client.request(Request::from_parts(head, body)).await {
                Ok(mut answer) => {
                    if backend.again.load(Relaxed) != 0 {
                        backend.again.store(0, Relaxed);
                    }
                    without_hops(answer.headers_mut());
                    answer.headers_mut().append(VIA, HeaderValue::from_static("1.1 gateway"));
                    return answer.map(|body| body.boxed());
                }
                Err(_) => {
                    backend.again.store(self.now() + LEFT_ALONE.as_millis() as u64, Relaxed);
                    // A body may have been read, and there is none to send again.
                    if tried.is_some() || !nothing {
                        break;
                    }
                    tried = Some(one);
                }
            }
        }
        bad_gateway()
    }
}

#[tokio::main]
async fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let over_http2 = args.get(1).is_some_and(|a| a == "--http2");
    if over_http2 {
        args.remove(1);
    }
    let port = args.first().and_then(|p| p.parse::<u16>().ok());
    let backends: Vec<Backend> = args.iter().skip(1).filter_map(|a| Some(Backend { address: a.parse().ok()?, again: AtomicU64::new(0) })).collect();
    let (Some(port), false) = (port, backends.is_empty()) else {
        eprintln!("usage: gateway PORT [--http2] BACKEND BACKEND...");
        std::process::exit(2);
    };
    let mut connector = HttpConnector::new();
    connector.set_nodelay(true);
    let client = Client::builder(TokioExecutor::new()).pool_timer(TokioTimer::new()).build(connector);
    let gateway = Arc::new(Gateway { backends, turn: AtomicUsize::new(0), began: Instant::now(), client });
    let listener = match TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)).await {
        Ok(listener) => listener,
        Err(e) => {
            eprintln!("gateway: {e}");
            std::process::exit(1);
        }
    };
    loop {
        let Ok((stream, peer)) = listener.accept().await else {
            // Too many open files, say: try again soon.
            tokio::time::sleep(Duration::from_millis(10)).await;
            continue;
        };
        let _ = stream.set_nodelay(true);
        let gateway = gateway.clone();
        tokio::spawn(async move {
            let service = service_fn(|request| {
                let gateway = gateway.clone();
                async move { Ok::<_, Infallible>(gateway.pass(request, peer.ip()).await) }
            });
            // A connection that fails ends alone.
            let stream = TokioIo::new(stream);
            if over_http2 {
                let _ = http2::Builder::new(TokioExecutor::new()).serve_connection(stream, service).await;
            } else {
                let _ = http1::Builder::new().pipeline_flush(true).serve_connection(stream, service).await;
            }
        });
    }
}
