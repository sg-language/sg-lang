//! The server of HTTP with PostgreSQL behind it in Rust, on actix-web and `deadpool-postgres`: what `../README.md` says every server of
//! this folder answers.
//!
//!     sql PORT DB CONNECTIONS
//!
//! How the server is made (a worker for each processor, each with a pool of its own that has its share of the connections, so that a
//! command never leaves the thread that serves its request; `max_connections`, `tcp_nodelay`, mimalloc) is that of `frameworks/actix` of
//! HttpArena (https://github.com/http-arena/HttpArena, commit 3ac680cc, MIT, (c) 2026 Diogo Martins), and so is the page of items. The rows
//! of numbers are those of TechEmpower's tests, written here.

#[path = "../../rows.rs"]
mod rows;

use actix_web::web::{self, Data, Query};
use actix_web::{App, HttpResponse, HttpServer};
use deadpool_postgres::Pool;
use rows::{Asked, Failure, Page};
use serde::Serialize;

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// What was found as JSON, or 500 where the database refused.
fn answer<T: Serialize>(found: Result<T, Failure>) -> HttpResponse {
    match found {
        Ok(found) => HttpResponse::Ok().json(found),
        Err(e) => {
            eprintln!("sql: {e}");
            HttpResponse::InternalServerError().content_type("text/plain").body("the database did not answer")
        }
    }
}

async fn query(pool: Data<Pool>, asked: Query<Asked>) -> HttpResponse {
    match rows::one(&pool, &asked).await {
        Ok(None) => HttpResponse::NotFound().content_type("text/plain").body("no such row"),
        found => answer(found),
    }
}

async fn queries(pool: Data<Pool>, asked: Query<Asked>) -> HttpResponse {
    answer(rows::read(&pool, &asked).await)
}

async fn updates(pool: Data<Pool>, asked: Query<Asked>) -> HttpResponse {
    answer(rows::update(&pool, &asked).await)
}

async fn page(pool: Data<Pool>, asked: Query<Asked>) -> HttpResponse {
    match rows::items(&pool, &asked).await {
        Ok(found) => answer(Page::of(&found)),
        Err(e) => answer::<()>(Err(e)),
    }
}

#[actix_web::main]
async fn main() -> Result<(), Failure> {
    let (port, address, connections) = rows::arguments();
    // No more workers than connections, so that all of them together stay within what was given.
    let workers = std::thread::available_parallelism()?.get().min(connections);
    HttpServer::new(move || {
        let pool = rows::pool(&address, connections / workers).unwrap_or_else(|e| {
            eprintln!("sql: {e}");
            std::process::exit(1);
        });
        App::new()
            .app_data(Data::new(pool))
            .route("/query", web::get().to(query))
            .route("/queries", web::get().to(queries))
            .route("/updates", web::get().to(updates))
            .route("/page", web::get().to(page))
    })
    .workers(workers)
    .max_connections(100_000)
    .tcp_nodelay(true)
    .bind(("0.0.0.0", port))?
    .run()
    .await?;
    Ok(())
}
