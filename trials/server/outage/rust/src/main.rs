//! The service of `../../README.md` in Rust, on axum: accounts, and transfers between them. The pool is that of `with_deadpool.rs`, or of
//! `with_sqlx.rs` with the feature `sqlx`.
//!
//!     outage PORT DB CONNECTIONS
//!
//! DB is the address of the database `trials/outage.py` made, and CONNECTIONS how many connections to it the service may have.

#[cfg(not(feature = "sqlx"))]
mod with_deadpool;
#[cfg(not(feature = "sqlx"))]
use with_deadpool::Pool;
#[cfg(feature = "sqlx")]
mod with_sqlx;
#[cfg(feature = "sqlx")]
use with_sqlx::Pool;

use axum::Json;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use serde::{Deserialize, Serialize};
use std::future::Future;
use std::time::Duration;

/// What a request has for all it does with the database.
const LIMIT: Duration = Duration::from_secs(2);

const SELECT_BALANCE: &str = "select balance from accounts where id = $1::bigint";
const SELECT_TOTAL: &str = "select sum(balance)::bigint from accounts, pg_sleep($1::bigint * 0.001::float8)";
const TAKE_AWAY: &str = "update accounts set balance = balance - $1::bigint where id = $2::bigint";
const ADD_TO: &str = "update accounts set balance = balance + $1::bigint from pg_sleep($3::bigint * 0.001::float8) where id = $2::bigint";
const WRITE_DOWN: &str = "insert into ledger (key, source, target, amount) values ($1::bigint, $2::bigint, $3::bigint, $4::bigint)";

type Failure = Box<dyn std::error::Error + Send + Sync>;

#[derive(Deserialize)]
struct Asked {
    id: i64,
}

#[derive(Deserialize)]
struct Transfer {
    from: i64,
    to: i64,
    amount: i64,
    key: i64,
    /// The milliseconds its second command takes.
    #[serde(default)]
    ms: i64,
    /// Whether it stops with a panic after the first of its three commands.
    panic: Option<i64>,
}

#[derive(Deserialize)]
struct Wait {
    ms: i64,
}

#[derive(Serialize)]
struct Account {
    id: i64,
    balance: i64,
}

#[derive(Serialize)]
struct Done {
    key: i64,
}

#[derive(Serialize)]
struct Report {
    total: i64,
}

fn refused(e: impl std::fmt::Display) -> Response {
    eprintln!("outage: {e}");
    (StatusCode::SERVICE_UNAVAILABLE, "the database did not answer").into_response()
}

/// What `find` gives, or the answer where the database did not do it in time.
async fn within<T>(find: impl Future<Output = Result<T, Failure>>) -> Result<T, Response> {
    match tokio::time::timeout(LIMIT, find).await {
        Ok(found) => found.map_err(refused),
        Err(late) => Err(refused(late)),
    }
}

async fn balance(State(pool): State<Pool>, Query(asked): Query<Asked>) -> Result<Json<Account>, Response> {
    match within(pool.balance(asked.id)).await? {
        Some(balance) => Ok(Json(Account { id: asked.id, balance })),
        None => Err((StatusCode::NOT_FOUND, "no such account").into_response()),
    }
}

async fn transfer(State(pool): State<Pool>, Query(asked): Query<Transfer>) -> Result<Json<Done>, Response> {
    within(pool.transfer(&asked)).await?;
    Ok(Json(Done { key: asked.key }))
}

async fn report(State(pool): State<Pool>, Query(asked): Query<Wait>) -> Result<Json<Report>, Response> {
    Ok(Json(Report { total: within(pool.total(asked.ms)).await? }))
}

#[tokio::main]
async fn main() -> Result<(), Failure> {
    let words: Vec<String> = std::env::args().collect();
    let [_, port, address, connections] = &words[..] else {
        eprintln!("usage: outage PORT DB CONNECTIONS");
        std::process::exit(2);
    };
    let pool = Pool::open(address, connections.parse()?).await?;
    let app = axum::Router::new().route("/balance", get(balance)).route("/transfer", post(transfer)).route("/report", get(report)).with_state(pool);
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port.parse()?)).await?;
    Ok(axum::serve(listener, app).await?)
}
