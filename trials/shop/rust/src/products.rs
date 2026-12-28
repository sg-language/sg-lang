//! README.md, "The products, 8" and "The stock, 3".

use crate::answers::*;
use crate::database::{all, first};
use crate::sessions::{Administrator, Long};
use crate::shop::{Shop, done};
use axum::Json;
use axum::body::Body;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use futures_util::TryStreamExt;
use http_body_util::{BodyExt, Limited};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::Path;
use std::sync::Arc;
use tokio::fs::File;
use tokio::io::{AsyncWriteExt, BufWriter};
use tokio_postgres::Row;
use tokio_postgres::error::SqlState;
use tokio_postgres::types::ToSql;
use tokio_util::io::ReaderStream;

const MOST_PRICE: i64 = 100_000_000;
const MOST_STOCK: i64 = 1_000_000;
const MOST_PICTURE: usize = 2 * 1024 * 1024;

/// How much of a picture is read or written at once.
const PIECE: usize = 64 * 1024;

#[derive(Serialize)]
pub struct Product {
    id: i64,
    sku: String,
    name: String,
    description: String,
    category: String,
    price: i64,
    active: bool,
    stock: i64,
}

impl From<Row> for Product {
    fn from(row: Row) -> Product {
        Product {
            id: row.get(0),
            sku: row.get(1),
            name: row.get(2),
            description: row.get(3),
            category: row.get(4),
            price: row.get(5),
            active: row.get(6),
            stock: row.get(7),
        }
    }
}

/// A product in a list.
#[derive(Serialize)]
pub struct Line {
    id: i64,
    name: String,
    category: String,
    price: i64,
    stock: i64,
}

impl From<Row> for Line {
    fn from(row: Row) -> Line {
        Line { id: row.get(0), name: row.get(1), category: row.get(2), price: row.get(3), stock: row.get(4) }
    }
}

#[derive(Serialize)]
pub struct Products {
    #[serde(skip_serializing_if = "Option::is_none")]
    total: Option<i64>,
    products: Vec<Line>,
}

pub async fn list(State(shop): State<Arc<Shop>>, asks: Asks) -> Result<Json<Products>, Failure> {
    let category = asks.text("category");
    hold([("category", category.is_none_or(|category| is_text(category, 1..=50)))])?;
    let least = asks.number("min", 0, 0..=MOST_PRICE)?;
    let most = asks.number("max", MOST_PRICE, 0..=MOST_PRICE)?;
    let order = match asks.text("sort") {
        None | Some("id") => "p.id",
        Some("price") => "p.price, p.id",
        Some("-price") => "p.price desc, p.id",
        Some("name") => "p.name collate \"C\", p.id",
        Some(_) => return Err(Failure::Invalid("sort")),
    };
    let page = asks.page()?;
    let (mut filter, mut values): (_, Vec<&(dyn ToSql + Sync)>) = ("p.active and p.price between $1 and $2", vec![&least, &most]);
    if let Some(category) = &category {
        filter = "p.active and p.price between $1 and $2 and p.category = $3";
        values.push(category);
    }
    let found = shop.db.within(async |db| {
        let total: Option<Long> = first(db, &format!("select count(*) from products p where {filter}"), &values).await?;
        let (size, start) = (values.len() + 1, values.len() + 2);
        values.extend([&page.size as &(dyn ToSql + Sync), &page.start]);
        let command = format!(
            "select p.id, p.name, p.category, p.price, s.count as stock from products p join stock s on s.product_id = p.id where {filter}
            order by {order} limit ${size} offset ${start}"
        );
        Ok(Products { total: total.map(|Long(total)| total), products: all(db, &command, &values).await? })
    });
    Ok(Json(found.await?))
}

pub async fn search(State(shop): State<Arc<Shop>>, asks: Asks) -> Result<Json<Products>, Failure> {
    let words = asks.text("q").unwrap_or("");
    hold([("q", is_text(words, 1..=100))])?;
    let command = "select p.id, p.name, p.category, p.price, s.count as stock from products p join stock s on s.product_id = p.id
        where p.active and p.words @@ plainto_tsquery('simple', $1) order by p.id limit 20";
    Ok(Json(Products { total: None, products: shop.db.all(command, &[&words]).await? }))
}

pub async fn show(State(shop): State<Arc<Shop>>, Number(id): Number) -> Result<Json<Product>, Failure> {
    let command = "select p.id, p.sku, p.name, p.description, p.category, p.price, p.active, s.count as stock
        from products p join stock s on s.product_id = p.id where p.id = $1 and p.active";
    Ok(Json(shop.db.first(command, &[&id]).await?.ok_or(NOT_FOUND)?))
}

#[derive(Deserialize)]
pub struct NewProduct {
    sku: String,
    name: String,
    description: String,
    category: String,
    price: i64,
    stock: i64,
}

fn hold_product(name: &str, description: &str, category: &str, price: i64) -> Result<(), Failure> {
    hold([
        ("name", is_text(name, 1..=200)),
        ("description", is_text(description, 0..=4000)),
        ("category", is_text(category, 1..=50)),
        ("price", (1..=MOST_PRICE).contains(&price)),
    ])
}

pub async fn add(
    State(shop): State<Arc<Shop>>,
    _: Administrator,
    Asked(asked): Asked<NewProduct>,
) -> Result<(StatusCode, Json<Product>), Failure> {
    let NewProduct { sku, name, description, category, price, stock } = asked;
    hold([("sku", is_text(&sku, 1..=40))])?;
    hold_product(&name, &description, &category, price)?;
    hold([("stock", (0..=MOST_STOCK).contains(&stock))])?;
    let command = "with p as (insert into products (sku, name, description, category, price) values ($1, $2, $3, $4, $5) returning id)
        insert into stock (product_id, count) select id, $6 from p returning product_id";
    let added = shop.db.first(command, &[&sku, &name, &description, &category, &price, &stock]).await;
    let Long(id) = added.map_err(Failure::or_taken)?.ok_or(NOT_FOUND)?;
    Ok((StatusCode::CREATED, Json(Product { id, sku, name, description, category, price, active: true, stock })))
}

#[derive(Deserialize)]
pub struct ProductChange {
    name: String,
    description: String,
    category: String,
    price: i64,
    active: bool,
}

pub async fn change(
    State(shop): State<Arc<Shop>>,
    Number(id): Number,
    _: Administrator,
    Asked(p): Asked<ProductChange>,
) -> Result<Json<Product>, Failure> {
    hold_product(&p.name, &p.description, &p.category, p.price)?;
    let command = "with p as (update products set name = $1, description = $2, category = $3, price = $4, active = $5 where id = $6
        returning id, sku, name, description, category, price, active) select p.*, s.count as stock from p join stock s on s.product_id = p.id";
    let changed = shop.db.first(command, &[&p.name, &p.description, &p.category, &p.price, &p.active, &id]).await?;
    Ok(Json(changed.ok_or(NOT_FOUND)?))
}

pub async fn drop_product(State(shop): State<Arc<Shop>>, Number(id): Number, _: Administrator) -> Result<StatusCode, Failure> {
    done(shop.db.run("update products set active = false where id = $1 and active", &[&id]).await?)
}

#[derive(Serialize)]
pub struct Picture {
    sha256: String,
    r#type: String,
    size: i64,
}

impl From<Row> for Picture {
    fn from(row: Row) -> Picture {
        Picture { sha256: row.get(0), r#type: row.get(1), size: row.get(2) }
    }
}

/// The type of a picture by its first bytes.
fn picture_type(first: &[u8]) -> Option<&'static str> {
    if first.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if first.starts_with(b"\xff\xd8\xff") {
        Some("image/jpeg")
    } else if first.starts_with(b"RIFF") && first.get(8..12) == Some(b"WEBP") {
        Some("image/webp")
    } else {
        None
    }
}

pub async fn put_image(State(shop): State<Arc<Shop>>, Number(id): Number, _: Administrator, body: Body) -> Result<Json<Picture>, Failure> {
    let there: Option<Long> = shop.db.first("select id from products where id = $1", &[&id]).await?;
    there.ok_or(NOT_FOUND)?;
    let picture = receive(&shop.folder, body).await?;
    let command = "insert into images (product_id, sha256, type, size) values ($1, $2, $3, $4)
        on conflict (product_id) do update set sha256 = excluded.sha256, type = excluded.type, size = excluded.size";
    shop.db.run(command, &[&id, &picture.sha256, &picture.r#type, &picture.size]).await?;
    Ok(Json(picture))
}

/// The body of a request into a file of its own, as it comes; the file takes its name once it is whole, and goes when it does not get that far.
async fn receive(folder: &Path, body: Body) -> Result<Picture, Failure> {
    let (file, path) = tempfile::Builder::new().suffix(".part").tempfile_in(folder)?.into_parts();
    let mut file = BufWriter::with_capacity(PIECE, File::from_std(file));
    let mut pieces = Limited::new(body, MOST_PICTURE).into_data_stream();
    let (mut hash, mut size, mut start) = (Sha256::new(), 0, Vec::with_capacity(12));
    while let Some(piece) = pieces.try_next().await.map_err(|_| TOO_LONG)? {
        // What tells a picture may come in pieces: the first twelve bytes are waited for.
        if start.len() < 12 {
            start.extend(piece.iter().take(12 - start.len()));
            if start.len() == 12 && picture_type(&start).is_none() {
                break;
            }
        }
        hash.update(&piece);
        file.write_all(&piece).await?;
        size += piece.len() as i64;
    }
    let kind = picture_type(&start).ok_or(Failure::Refused(StatusCode::UNSUPPORTED_MEDIA_TYPE, "not a picture"))?;
    file.flush().await?;
    let sha256 = hex::encode(hash.finalize());
    path.persist(folder.join(&sha256)).map_err(|e| e.error)?;
    Ok(Picture { sha256, r#type: kind.into(), size })
}

pub async fn get_image(State(shop): State<Arc<Shop>>, Number(id): Number, headers: HeaderMap) -> Result<Response, Failure> {
    let command = "select i.sha256, i.type, i.size from images i join products p on p.id = i.product_id
        where p.id = $1 and p.active";
    let found: Picture = shop.db.first(command, &[&id]).await?.ok_or(NOT_FOUND)?;
    let tag = format!("\"{}\"", found.sha256);
    let same = headers.get(header::IF_NONE_MATCH).is_some_and(|known| known.as_bytes() == tag.as_bytes());
    let kept = [(header::ETAG, tag), (header::CACHE_CONTROL, "public, max-age=3600".into())];
    if same {
        return Ok((StatusCode::NOT_MODIFIED, kept).into_response());
    }
    let file = File::open(shop.folder.join(&found.sha256)).await?;
    let what = [(header::CONTENT_TYPE, found.r#type), (header::CONTENT_LENGTH, found.size.to_string())];
    Ok((kept, what, Body::from_stream(ReaderStream::with_capacity(file, PIECE))).into_response())
}

#[derive(Serialize)]
pub struct Count {
    pub product: i64,
    pub count: i64,
}

pub async fn show_stock(State(shop): State<Arc<Shop>>, Number(id): Number) -> Result<Json<Count>, Failure> {
    let command = "select s.count from stock s join products p on p.id = s.product_id where p.id = $1 and p.active";
    let Long(count) = shop.db.first(command, &[&id]).await?.ok_or(NOT_FOUND)?;
    Ok(Json(Count { product: id, count }))
}

#[derive(Serialize)]
struct StockLine {
    product: i64,
    name: String,
    count: i64,
}

impl From<Row> for StockLine {
    fn from(row: Row) -> StockLine {
        StockLine { product: row.get(0), name: row.get(1), count: row.get(2) }
    }
}

#[derive(Serialize)]
pub struct Stock {
    stock: Vec<StockLine>,
}

pub async fn low_stock(State(shop): State<Arc<Shop>>, _: Administrator, asks: Asks) -> Result<Json<Stock>, Failure> {
    let below = asks.number("below", 10, 0..=MOST_STOCK)?;
    let page = asks.page()?;
    let command = "select p.id as product, p.name, s.count from stock s join products p on p.id = s.product_id
        where p.active and s.count < $1 order by s.count, p.id limit $2 offset $3";
    Ok(Json(Stock { stock: shop.db.all(command, &[&below, &page.size, &page.start]).await? }))
}

#[derive(Deserialize)]
pub struct StockChange {
    change: i64,
}

pub async fn change_stock(
    State(shop): State<Arc<Shop>>,
    Number(id): Number,
    _: Administrator,
    Asked(StockChange { change }): Asked<StockChange>,
) -> Result<Json<Count>, Failure> {
    hold([("change", change != 0 && (-MOST_STOCK..=MOST_STOCK).contains(&change))])?;
    let command = "update stock s set count = s.count + $1 from products p where p.id = $2 and p.active and s.product_id = p.id returning s.count";
    match shop.db.first(command, &[&change, &id]).await {
        Ok(changed) => Ok(Json(Count { product: id, count: changed.map(|Long(count)| count).ok_or(NOT_FOUND)? })),
        // The table holds no count below 0.
        Err(e) if e.is(SqlState::CHECK_VIOLATION) => Err(Failure::Refused(StatusCode::CONFLICT, "too few")),
        Err(e) => Err(e),
    }
}
