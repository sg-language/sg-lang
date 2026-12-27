//! What the two servers in Rust ask of PostgreSQL, through `tokio-postgres` and the pool of `deadpool-postgres`. A connection keeps the
//! commands it has prepared by their text (`prepare_cached`).

use deadpool_postgres::{Manager, ManagerConfig, Object, Pool, RecyclingMethod};
use futures_util::future::try_join_all;
use serde::{Deserialize, Serialize};
use tokio_postgres::types::Json;
use tokio_postgres::{Config, NoTls, Row};

const NUMBERS: i32 = 10000;
const MOST_NUMBERS: i32 = 500;
const MOST_ITEMS: i32 = 50;
const SELECT_NUMBER: &str = "select id, number from numbers where id = $1";
const UPDATE_NUMBER: &str = "update numbers set number = $1 where id = $2";
const SELECT_ITEMS: &str = "select id, name, category, price, quantity, active, tags, rating_score, rating_count from items where price between $1 and $2 limit $3";

pub type Failure = Box<dyn std::error::Error + Send + Sync>;

/// What a request may name.
#[derive(Deserialize)]
pub struct Asked {
    id: Option<i32>,
    count: Option<i32>,
    min: Option<i32>,
    max: Option<i32>,
    limit: Option<i32>,
}

#[derive(Serialize)]
pub struct Number {
    id: i32,
    number: i32,
}

#[derive(Serialize)]
struct Rating {
    score: i32,
    count: i32,
}

#[derive(Serialize)]
struct Item<'a> {
    id: i32,
    name: &'a str,
    category: &'a str,
    price: i32,
    quantity: i32,
    active: bool,
    tags: Vec<String>,
    rating: Rating,
}

#[derive(Serialize)]
pub struct Page<'a> {
    items: Vec<Item<'a>>,
    count: usize,
}

/// `PORT DB CONNECTIONS`.
pub fn arguments() -> (u16, String, usize) {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let [port, address, connections] = &args[..]
        && let (Ok(port), Ok(connections @ 1..)) = (port.parse(), connections.parse())
    {
        return (port, address.clone(), connections);
    }
    eprintln!("usage: sql PORT DB CONNECTIONS");
    std::process::exit(2);
}

pub fn pool(address: &str, most: usize) -> Result<Pool, Failure> {
    let mut config: Config = address.parse()?;
    if let Ok(password) = std::env::var("PGPASSWORD") {
        config.password(password);
    }
    let manager = Manager::from_config(config, NoTls, ManagerConfig { recycling_method: RecyclingMethod::Fast });
    Ok(Pool::builder(manager).max_size(most).build()?)
}

fn drawn() -> i32 {
    fastrand::i32(1..=NUMBERS)
}

/// One row by its key: the one the request names, or one drawn.
pub async fn one(pool: &Pool, asked: &Asked) -> Result<Option<Number>, Failure> {
    let conn = pool.get().await?;
    let select = conn.prepare_cached(SELECT_NUMBER).await?;
    let row = conn.query_opt(&select, &[&asked.id.unwrap_or_else(drawn)]).await?;
    Ok(row.map(|row| Number { id: row.get(0), number: row.get(1) }))
}

/// So many rows drawn, each with a command of its own that waits for the answer to the one before.
async fn drawn_rows(conn: &Object, asked: &Asked) -> Result<Vec<Number>, Failure> {
    let count = asked.count.unwrap_or(1).clamp(1, MOST_NUMBERS);
    let select = conn.prepare_cached(SELECT_NUMBER).await?;
    let mut rows = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let row = conn.query_one(&select, &[&drawn()]).await?;
        rows.push(Number { id: row.get(0), number: row.get(1) });
    }
    Ok(rows)
}

pub async fn read(pool: &Pool, asked: &Asked) -> Result<Vec<Number>, Failure> {
    drawn_rows(&pool.get().await?, asked).await
}

/// The same rows with new numbers, which are written in one trip and one transaction, in the order of their keys, so that no two
/// requests wait for each other.
pub async fn update(pool: &Pool, asked: &Asked) -> Result<Vec<Number>, Failure> {
    let conn = pool.get().await?;
    let mut rows = drawn_rows(&conn, asked).await?;
    rows.sort_unstable_by_key(|row| row.id);
    for row in &mut rows {
        row.number = drawn();
    }
    let update = conn.prepare_cached(UPDATE_NUMBER).await?;
    let commands = try_join_all(rows.iter().map(async |row| conn.execute(&update, &[&row.number, &row.id]).await));
    tokio::try_join!(biased; conn.batch_execute("begin"), commands, conn.batch_execute("commit"))?;
    Ok(rows)
}

pub async fn items(pool: &Pool, asked: &Asked) -> Result<Vec<Row>, Failure> {
    let conn = pool.get().await?;
    let select = conn.prepare_cached(SELECT_ITEMS).await?;
    let limit = i64::from(asked.limit.unwrap_or(MOST_ITEMS).clamp(1, MOST_ITEMS));
    Ok(conn.query(&select, &[&asked.min.unwrap_or(10), &asked.max.unwrap_or(50), &limit]).await?)
}

impl Page<'_> {
    pub fn of(rows: &[Row]) -> Result<Page<'_>, Failure> {
        let mut items = Vec::with_capacity(rows.len());
        for row in rows {
            let Json(tags) = row.try_get(6)?;
            items.push(Item {
                id: row.get(0),
                name: row.get(1),
                category: row.get(2),
                price: row.get(3),
                quantity: row.get(4),
                active: row.get(5),
                tags,
                rating: Rating { score: row.get(7), count: row.get(8) },
            });
        }
        Ok(Page { count: items.len(), items })
    }
}
