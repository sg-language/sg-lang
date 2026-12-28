//! The shop of `../../README.md` in Rust, on axum and hyper with rustls, tokio-postgres with the pool of deadpool, and `tracing`.
//!
//!     shop
//!
//! Its settings come from the environment.

mod administration;
mod answers;
mod counters;
mod customers;
mod database;
mod log;
mod orders;
mod passwords;
mod payments;
mod products;
mod reports;
mod sessions;
mod settings;
mod shop;

use axum_server::accept::{TcpConfigAcceptor, TcpKeepaliveConfig, TcpSocketConfig};
use axum_server::tls_rustls::RustlsConfig;
use std::fmt::Display;
use std::net::{Ipv4Addr, SocketAddr};
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;
use tokio::signal::unix::{SignalKind, signal};

/// How long a client may take to send the head of its next request, which is also how long a connection may stand idle.
const HEAD_LIMIT: Duration = Duration::from_secs(30);

#[tokio::main]
async fn main() -> ExitCode {
    let settings = match settings::Settings::of(|name| std::env::var(name).ok()) {
        Ok(settings) => settings,
        Err(why) => return quit(2, why),
    };
    if let Err(e) = log::begin(settings.log.as_deref()) {
        return quit(2, format!("SHOP_LOG: {e}"));
    }
    let certificate = match RustlsConfig::from_pem_file(&settings.certificate, &settings.key).await {
        Ok(certificate) => certificate,
        Err(e) => return quit(2, format!("SHOP_CERTIFICATE and SHOP_KEY: {e}")),
    };
    // It connects to nothing yet: the server answers while its database is not reached.
    let db = match database::Database::open(&settings.database, settings.connections) {
        Ok(db) => db,
        Err(e) => return quit(2, format!("SHOP_DATABASE: {e}")),
    };

    let (port, drain) = (settings.port, settings.drain);
    let shop = Arc::new(shop::Shop::new(settings, db));
    let handle = axum_server::Handle::new();
    // A client that vanished without a word, its power gone, is found by asking for it; the servers of Go and SG do so by themselves, with these numbers.
    let every = Duration::from_secs(15);
    let sockets = TcpSocketConfig::new().nodelay(true).keepalive(TcpKeepaliveConfig::new().time(every).interval(every).retries(9));
    let mut server = axum_server::bind_rustls(SocketAddr::from((Ipv4Addr::LOCALHOST, port)), certificate)
        .map(|tls| tls.acceptor(TcpConfigAcceptor::new(sockets)))
        .first_request_timeout(HEAD_LIMIT)
        .handle(handle.clone());
    server.http_builder().http1().header_read_timeout(HEAD_LIMIT);
    let mut serving = tokio::spawn(server.serve(shop::router(shop.clone()).into_make_service()));

    let (Ok(mut told), Ok(mut interrupted)) = (signal(SignalKind::terminate()), signal(SignalKind::interrupt())) else {
        return quit(1, "no signal can be waited for");
    };
    tokio::select! {
        ended = &mut serving => return match ended.map_err(std::io::Error::from) {
            Ok(Err(e)) | Err(e) => quit(1, format!("port {port}: {e}")),
            Ok(Ok(())) => quit(1, "the server ended by itself"),
        },
        _ = told.recv() => {}
        _ = interrupted.recv() => {}
    }

    shop.ending.store(true, Ordering::Relaxed);
    tokio::time::sleep(drain).await;
    shop.ended.cancel();
    handle.graceful_shutdown(Some(Duration::from_secs(25)));
    let _ = serving.await;
    if handle.connection_count() > 0 {
        tracing::warn!("requests were cut");
    }
    ExitCode::SUCCESS
}

fn quit(code: u8, why: impl Display) -> ExitCode {
    eprintln!("shop: {why}");
    ExitCode::from(code)
}
