//! The server of HTTP with PostgreSQL behind it in Rust, on axum and `deadpool-postgres`: what `../README.md` says every server of this
//! folder answers.
//!
//!     sql PORT DB CONNECTIONS
//!
//! One pool for all threads of `tokio`, whose connections every request may have, and commands prepared once for each connection: so is the
//! entry `axum [postgresql - deadpool]` of TechEmpower's benchmarks (https://github.com/TechEmpower/FrameworkBenchmarks, commit 57d92fbe)
//! made. What each path answers is ours.

#[path = "../../rows.rs"]
mod rows;

use axum::Json;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::serve::ListenerExt;
use deadpool_postgres::Pool;
use rows::{Asked, Failure, Page};
use serde::Serialize;

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// What was found as JSON, or 500 where the database refused.
fn answer<T: Serialize>(found: Result<T, Failure>) -> Response {
    match found {
        Ok(found) => Json(found).into_response(),
        Err(e) => {
            eprintln!("sql: {e}");
            (StatusCode::INTERNAL_SERVER_ERROR, "the database did not answer").into_response()
        }
    }
}

async fn query(State(pool): State<Pool>, Query(asked): Query<Asked>) -> Response {
    match rows::one(&pool, &asked).await {
        Ok(None) => (StatusCode::NOT_FOUND, "no such row").into_response(),
        found => answer(found),
    }
}

async fn queries(State(pool): State<Pool>, Query(asked): Query<Asked>) -> Response {
    answer(rows::read(&pool, &asked).await)
}

async fn updates(State(pool): State<Pool>, Query(asked): Query<Asked>) -> Response {
    answer(rows::update(&pool, &asked).await)
}

async fn page(State(pool): State<Pool>, Query(asked): Query<Asked>) -> Response {
    match rows::items(&pool, &asked).await {
        Ok(found) => answer(Page::of(&found)),
        Err(e) => answer::<()>(Err(e)),
    }
}

#[tokio::main]
async fn main() -> Result<(), Failure> {
    let (port, address, connections) = rows::arguments();
    let pool = rows::pool(&address, connections)?;
    let app = axum::Router::new()
        .route("/query", get(query))
        .route("/queries", get(queries))
        .route("/updates", get(updates))
        .route("/page", get(page))
        .with_state(pool);
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await?.tap_io(|stream| {
        let _ = stream.set_nodelay(true);
    });
    Ok(axum::serve(listener, app).await?)
}
