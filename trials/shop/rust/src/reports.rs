//! README.md, "The reports, 4". Those in CSV are written as their rows are read.

use crate::answers::*;
use crate::database::{Rows, Values};
use crate::sessions::Administrator;
use crate::shop::Shop;
use async_stream::try_stream;
use axum::Json;
use axum::body::{Body, Bytes};
use axum::extract::State;
use axum::http::header;
use axum::response::{IntoResponse, Response};
use chrono::{DateTime, SecondsFormat, Utc};
use futures_util::{Stream, TryStreamExt};
use serde::Serialize;
use std::fmt::Write;
use std::mem::replace;
use std::sync::Arc;
use tokio_postgres::Row;

/// The first moment of a day of the query.
fn asked_day(asks: &Asks, name: &'static str) -> Result<DateTime<Utc>, Failure> {
    // A moment of RFC 3339 has all its digits, where the days `chrono` reads may lack some.
    let day = DateTime::parse_from_rfc3339(&format!("{}T00:00:00Z", asks.text(name).unwrap_or("")));
    day.map(|day| day.to_utc()).map_err(|_| Failure::Invalid(name))
}

/// A field of CSV: in quotes when it holds a comma or a quote, each quote twice.
fn add_field(line: &mut String, field: &str) {
    if field.contains([',', '"']) {
        _ = write!(line, "\"{}\"", field.replace('"', "\"\""));
    } else {
        line.push_str(field);
    }
}

/// The bytes a report gathers before it writes them.
const GATHERED: usize = 16 * 1024;

/// Answers with the rows of a command as CSV, each written by `add`.
async fn report(shop: &Shop, header: &str, command: &str, values: Values<'_>, add: fn(&mut String, &Row)) -> Result<Response, Failure> {
    let rows = shop.db.rows(command, values).await?;
    let pieces = pieces(rows, header.into(), add);
    // What has begun is cut when a row does not come, so that its client does not take the half for the whole.
    let pieces = pieces.inspect_err(|e| tracing::warn!(error = %e, "an answer was cut"));
    Ok(([(header::CONTENT_TYPE, "text/csv; charset=utf-8")], Body::from_stream(pieces)).into_response())
}

fn pieces(mut rows: Rows, mut lines: String, add: fn(&mut String, &Row)) -> impl Stream<Item = Result<Bytes, Failure>> {
    try_stream! {
        while let Some(row) = rows.next().await? {
            add(&mut lines, &row);
            if lines.len() >= GATHERED {
                yield Bytes::from(replace(&mut lines, String::with_capacity(GATHERED * 2)));
            }
        }
        yield Bytes::from(lines);
    }
}

pub async fn sales(State(shop): State<Arc<Shop>>, _: Administrator, asks: Asks) -> Result<Response, Failure> {
    let (first, end) = (asked_day(&asks, "from")?, asked_day(&asks, "to")?);
    let command = "select o.id, o.created, o.customer_id, i.product_id, p.name, i.count, i.price
        from orders o join order_items i on i.order_id = o.id join products p on p.id = i.product_id
        where o.status in ('paid', 'shipped') and o.created >= $1 and o.created < $2 order by o.id, i.product_id";
    let header = "order,created,customer,product,name,count,price,total\n";
    report(&shop, header, command, &[&first, &end], |line, row| {
        let (order, created, customer, product): (i64, DateTime<Utc>, i64, i64) = (row.get(0), row.get(1), row.get(2), row.get(3));
        let (count, price): (i32, i64) = (row.get(5), row.get(6));
        _ = write!(line, "{order},{},{customer},{product},", created.to_rfc3339_opts(SecondsFormat::Secs, true));
        add_field(line, row.get(4));
        _ = writeln!(line, ",{count},{price},{}", i64::from(count) * price);
    })
    .await
}

pub async fn stock(State(shop): State<Arc<Shop>>, _: Administrator) -> Result<Response, Failure> {
    let command = "select p.id, p.sku, p.name, s.count from products p join stock s on s.product_id = p.id
        where p.active order by p.id";
    report(&shop, "product,sku,name,count\n", command, &[], |line, row| {
        _ = write!(line, "{},", row.get::<_, i64>(0));
        add_field(line, row.get(1));
        line.push(',');
        add_field(line, row.get(2));
        _ = writeln!(line, ",{}", row.get::<_, i64>(3));
    })
    .await
}

#[derive(Serialize)]
struct Day {
    day: String,
    orders: i64,
    total: i64,
}

impl From<Row> for Day {
    fn from(row: Row) -> Day {
        Day { day: row.get(0), orders: row.get(1), total: row.get(2) }
    }
}

#[derive(Serialize)]
pub struct Days {
    days: Vec<Day>,
}

pub async fn days(State(shop): State<Arc<Shop>>, _: Administrator, asks: Asks) -> Result<Json<Days>, Failure> {
    let (first, end) = (asked_day(&asks, "from")?, asked_day(&asks, "to")?);
    let command = "select to_char(created at time zone 'UTC', 'YYYY-MM-DD') as day, count(*) as orders, sum(total)::bigint as total
        from orders where status in ('paid', 'shipped') and created >= $1 and created < $2 group by 1 order by 1";
    Ok(Json(Days { days: shop.db.all(command, &[&first, &end]).await? }))
}

#[derive(Serialize)]
struct ProductSold {
    product: i64,
    name: String,
    count: i64,
    total: i64,
}

impl From<Row> for ProductSold {
    fn from(row: Row) -> ProductSold {
        ProductSold { product: row.get(0), name: row.get(1), count: row.get(2), total: row.get(3) }
    }
}

#[derive(Serialize)]
pub struct Best {
    products: Vec<ProductSold>,
}

pub async fn best(State(shop): State<Arc<Shop>>, _: Administrator, asks: Asks) -> Result<Json<Best>, Failure> {
    let (first, end) = (asked_day(&asks, "from")?, asked_day(&asks, "to")?);
    let command = "select i.product_id as product, p.name, sum(i.count)::bigint as count, sum(i.count * i.price)::bigint as total
        from orders o join order_items i on i.order_id = o.id join products p on p.id = i.product_id
        where o.status in ('paid', 'shipped') and o.created >= $1 and o.created < $2 group by i.product_id, p.name order by total desc, i.product_id limit 20";
    Ok(Json(Best { products: shop.db.all(command, &[&first, &end]).await? }))
}
