//! The file server in Rust as a service has it: `ServeDir` of `tower-http` in axum (choice 4633).
//!
//!     files PORT ROOT
//!
//! So is `examples/static-file-server` of axum made (https://github.com/tokio-rs/axum, `using_serve_dir_only_from_root_via_fallback`),
//! without its log. Everything a request asks for is answered by the library. It reads 64 KB of a file at a time, which is what
//! `ServeDir` does when it is told nothing.

use axum::Router;
use axum::serve::ListenerExt;
use tower_http::services::ServeDir;

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [port, root] = args.as_slice() else {
        eprintln!("usage: files PORT ROOT");
        std::process::exit(2);
    };
    let Ok(port) = port.parse::<u16>() else {
        eprintln!("files: `{port}` is not a port");
        std::process::exit(2);
    };
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await?.tap_io(|stream| {
        let _ = stream.set_nodelay(true);
    });
    axum::serve(listener, Router::new().fallback_service(ServeDir::new(root))).await
}
