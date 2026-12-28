//! README.md, "The cart, 5", "The orders, 8" and "The order and the payment".

use crate::answers::*;
use crate::database::{all, both, first, run};
use crate::payments::{Charge, Said};
use crate::products::Count;
use crate::sessions::{Administrator, Customer, Long, Text};
use crate::shop::{Shop, Status, done};
use async_stream::stream;
use axum::Json;
use axum::extract::{FromRequestParts, State};
use axum::http::request::Parts;
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use axum::response::sse::{Event, Sse};
use chrono::{DateTime, SecondsFormat, Utc};
use deadpool_postgres::GenericClient;
use serde::{Deserialize, Serialize};
use std::fmt::Write;
use std::panic::resume_unwind;
use std::sync::Arc;
use std::time::Duration;
use tokio::time::{MissedTickBehavior, interval};
use tokio_postgres::Row;

#[derive(Serialize)]
struct CartLine {
    product: i64,
    name: String,
    price: i64,
    count: i32,
    total: i64,
}

impl From<Row> for CartLine {
    fn from(row: Row) -> CartLine {
        CartLine { product: row.get(0), name: row.get(1), price: row.get(2), count: row.get(3), total: row.get(4) }
    }
}

#[derive(Serialize)]
pub struct Cart {
    items: Vec<CartLine>,
    total: i64,
}

pub async fn show_cart(State(shop): State<Arc<Shop>>, Customer(caller): Customer) -> Result<Json<Cart>, Failure> {
    let command = "select c.product_id as product, p.name, p.price, c.count, c.count * p.price as total
        from cart_items c join products p on p.id = c.product_id where c.customer_id = $1 order by c.product_id";
    let items: Vec<CartLine> = shop.db.all(command, &[&caller.id]).await?;
    Ok(Json(Cart { total: items.iter().map(|item| item.total).sum(), items }))
}

#[derive(Deserialize)]
pub struct ItemGiven {
    product: i64,
    count: i64,
}

/// How many of a product a cart holds: 1 to 99, an `integer` of the database.
fn item_count(asked: i64) -> Result<i32, Failure> {
    i32::try_from(asked).ok().filter(|count| (1..=99).contains(count)).ok_or(Failure::Invalid("count"))
}

/// A row of one number, an `integer`.
struct Int(i32);

impl From<Row> for Int {
    fn from(row: Row) -> Int {
        Int(row.get(0))
    }
}

pub async fn add_item(State(shop): State<Arc<Shop>>, Customer(caller): Customer, Asked(asked): Asked<ItemGiven>) -> Result<Json<Count>, Failure> {
    let count = item_count(asked.count)?;
    let command = "insert into cart_items (customer_id, product_id, count) select $1, id, $2 from products where id = $3 and active
        on conflict (customer_id, product_id) do update set count = least(99, cart_items.count + excluded.count) returning count";
    let Int(count) = shop.db.first(command, &[&caller.id, &count, &asked.product]).await?.ok_or(Failure::Invalid("product"))?;
    Ok(Json(Count { product: asked.product, count: count.into() }))
}

#[derive(Deserialize)]
pub struct CountGiven {
    count: i64,
}

pub async fn change_item(
    State(shop): State<Arc<Shop>>,
    Number(product): Number,
    Customer(caller): Customer,
    Asked(asked): Asked<CountGiven>,
) -> Result<Json<Count>, Failure> {
    let count = item_count(asked.count)?;
    let command = "update cart_items set count = $1 where customer_id = $2 and product_id = $3";
    done(shop.db.run(command, &[&count, &caller.id, &product]).await?)?;
    Ok(Json(Count { product, count: count.into() }))
}

pub async fn drop_item(State(shop): State<Arc<Shop>>, Number(product): Number, Customer(caller): Customer) -> Result<StatusCode, Failure> {
    done(shop.db.run("delete from cart_items where customer_id = $1 and product_id = $2", &[&caller.id, &product]).await?)
}

pub async fn empty_cart(State(shop): State<Arc<Shop>>, Customer(caller): Customer) -> Result<StatusCode, Failure> {
    shop.db.run("delete from cart_items where customer_id = $1", &[&caller.id]).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Serialize)]
pub struct Head {
    id: i64,
    status: String,
    total: i64,
    created: DateTime<Utc>,
}

impl From<Row> for Head {
    fn from(row: Row) -> Head {
        Head { id: row.get(0), status: row.get(1), total: row.get(2), created: row.get(3) }
    }
}

/// The `idempotency-key` of a request.
pub struct Key(String);

impl<S: Send + Sync> FromRequestParts<S> for Key {
    type Rejection = Failure;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Key, Failure> {
        let key = parts.headers.get("idempotency-key").and_then(|key| key.to_str().ok()).filter(|key| is_key(key));
        key.map(|key| Key(key.into())).ok_or(Failure::Refused(StatusCode::BAD_REQUEST, "no key"))
    }
}

/// Whether an order of the trial panics once its rows are written.
pub struct Panics(bool);

impl FromRequestParts<Arc<Shop>> for Panics {
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(parts: &mut Parts, shop: &Arc<Shop>) -> Result<Panics, Self::Rejection> {
        Ok(Panics(shop.trial && parts.headers.contains_key("x-trial")))
    }
}

#[derive(Deserialize)]
pub struct AddressChosen {
    address: i64,
}

/// An address on one line.
struct Written(String);

impl From<Row> for Written {
    fn from(row: Row) -> Written {
        let [name, line, postcode, city, country]: [&str; 5] = std::array::from_fn(|at| row.get(at));
        Written(format!("{name}, {line}, {postcode} {city}, {country}"))
    }
}

/// What the database gives a new order.
struct Begun {
    id: i64,
    created: DateTime<Utc>,
}

impl From<Row> for Begun {
    fn from(row: Row) -> Begun {
        Begun { id: row.get(0), created: row.get(1) }
    }
}

/// A line of an order beside what there is of its product.
struct Wanted {
    product: i64,
    wanted: i32,
    price: i64,
    count: i64,
    active: bool,
}

impl From<Row> for Wanted {
    fn from(row: Row) -> Wanted {
        Wanted { product: row.get(0), wanted: row.get(1), price: row.get(2), count: row.get(3), active: row.get(4) }
    }
}

/// The cart becomes an order, whole or not at all: whatever ends this before its commit rolls the transaction back.
pub async fn place(
    State(shop): State<Arc<Shop>>,
    Customer(caller): Customer,
    Key(key): Key,
    Panics(panics): Panics,
    Asked(asked): Asked<AddressChosen>,
) -> Result<(StatusCode, Json<Head>), Failure> {
    let placed = shop.db.within(async |db| {
        let tx = db.transaction().await?;
        let command = "select name, line, postcode, city, country from addresses where id = $1 and customer_id = $2";
        let Written(address) = first(&tx, command, &[&asked.address, &caller.id]).await?.ok_or(Failure::Invalid("address"))?;
        let command = "insert into orders (customer_id, key, address) values ($1, $2, $3) on conflict (customer_id, key) do nothing returning id, created";
        let Some(Begun { id, created }) = first(&tx, command, &[&caller.id, &key, &address]).await? else {
            let before = "select id, status, total, created from orders where customer_id = $1 and key = $2";
            return Ok((StatusCode::OK, Json(first(&tx, before, &[&caller.id, &key]).await?.ok_or(NOT_FOUND)?)));
        };
        let command = "with cart as (delete from cart_items where customer_id = $1 returning product_id, count)
            insert into order_items (order_id, product_id, count, price) select $2, c.product_id, c.count, p.price from cart c join products p on p.id = c.product_id";
        if run(&tx, command, &[&caller.id, &id]).await? == 0 {
            return Err(Failure::Refused(StatusCode::CONFLICT, "the cart is empty"));
        }
        if panics {
            panic!("asked to, in the middle of an order");
        }
        // Locked in the order of their numbers, so that no two orders wait for each other.
        let command = "select i.product_id as product, i.count as wanted, i.price, s.count, p.active from order_items i
            join stock s on s.product_id = i.product_id join products p on p.id = i.product_id where i.order_id = $1 order by i.product_id for update of s";
        let mut total = 0;
        for item in all::<Wanted>(&tx, command, &[&id]).await? {
            if item.count < item.wanted.into() || !item.active {
                return Err(Failure::SoldOut(item.product));
            }
            total += i64::from(item.wanted) * item.price;
        }
        let lower = "update stock s set count = s.count - i.count from order_items i where i.order_id = $1 and s.product_id = i.product_id";
        both(&tx, (lower, &[&id]), ("update orders set total = $1 where id = $2", &[&total, &id])).await?;
        tx.commit().await?;
        Ok((StatusCode::CREATED, Json(Head { id, status: "placed".into(), total, created })))
    });
    placed.await
}

#[derive(Serialize)]
pub struct Orders {
    total: i64,
    orders: Vec<Head>,
}

pub async fn list(State(shop): State<Arc<Shop>>, Customer(caller): Customer, asks: Asks) -> Result<Json<Orders>, Failure> {
    let page = asks.page()?;
    let found = shop.db.within(async |db| {
        let Long(total) = first(db, "select count(*) from orders where customer_id = $1", &[&caller.id]).await?.ok_or(NOT_FOUND)?;
        let command = "select id, status, total, created from orders where customer_id = $1 order by id desc limit $2 offset $3";
        Ok(Orders { total, orders: all(db, command, &[&caller.id, &page.size, &page.start]).await? })
    });
    Ok(Json(found.await?))
}

#[derive(Serialize)]
struct OrderLine {
    product: i64,
    name: String,
    price: i64,
    count: i32,
}

impl From<Row> for OrderLine {
    fn from(row: Row) -> OrderLine {
        OrderLine { product: row.get(0), name: row.get(1), price: row.get(2), count: row.get(3) }
    }
}

#[derive(Serialize)]
pub struct Order {
    id: i64,
    status: String,
    total: i64,
    created: DateTime<Utc>,
    address: String,
    items: Vec<OrderLine>,
}

impl From<Row> for Order {
    fn from(row: Row) -> Order {
        Order { id: row.get(0), status: row.get(1), total: row.get(2), created: row.get(3), address: row.get(4), items: Vec::new() }
    }
}

/// An order of the customer with its lines, by the numbers of their products.
async fn order_of(shop: &Shop, id: i64, customer: i64) -> Result<Order, Failure> {
    let found = shop.db.within(async |db| {
        let command = "select id, status, total, created, address from orders where id = $1 and customer_id = $2";
        let order: Order = first(db, command, &[&id, &customer]).await?.ok_or(NOT_FOUND)?;
        let command = "select i.product_id as product, p.name, i.price, i.count
            from order_items i join products p on p.id = i.product_id where i.order_id = $1 order by i.product_id";
        Ok(Order { items: all(db, command, &[&id]).await?, ..order })
    });
    found.await
}

pub async fn show(State(shop): State<Arc<Shop>>, Number(id): Number, Customer(caller): Customer) -> Result<Json<Order>, Failure> {
    Ok(Json(order_of(&shop, id, caller.id).await?))
}

pub async fn invoice(State(shop): State<Arc<Shop>>, Number(id): Number, Customer(caller): Customer) -> Result<String, Failure> {
    let order = order_of(&shop, id, caller.id).await?;
    let mut text = format!("Invoice {}\n{}\n\n{}\n\n", order.id, order.created.to_rfc3339_opts(SecondsFormat::Secs, true), order.address);
    for item in &order.items {
        _ = writeln!(text, "{} x {}: {}", item.count, item.name, amount(i64::from(item.count) * item.price));
    }
    _ = writeln!(text, "Total: {}", amount(order.total));
    Ok(text)
}

/// Cents with two digits after the point.
fn amount(cents: i64) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}

#[derive(Deserialize)]
pub struct CardGiven {
    card: String,
}

pub async fn pay(
    State(shop): State<Arc<Shop>>,
    Number(id): Number,
    Customer(caller): Customer,
    Asked(CardGiven { card }): Asked<CardGiven>,
) -> Result<Json<Head>, Failure> {
    hold([("card", is_key(&card))])?;
    let Attempt { number, total } = begin_payment(&shop, id, caller.id).await?;
    // Done to its end also when the customer goes meanwhile, which drops this function: the card may have been charged.
    let paid = tokio::spawn(async move {
        let said = shop.payments.charge(Charge { order: id, amount: total, card: &card }, number).await;
        end_payment(&shop, id, number, said).await
    });
    paid.await.unwrap_or_else(|e| resume_unwind(e.into_panic())).map(Json)
}

/// The number of an attempt to pay, and what the order costs.
struct Attempt {
    number: i32,
    total: i64,
}

impl From<Row> for Attempt {
    fn from(row: Row) -> Attempt {
        Attempt { number: row.get(0), total: row.get(1) }
    }
}

/// The attempt this request makes, or goes on with.
async fn begin_payment(shop: &Shop, id: i64, customer: i64) -> Result<Attempt, Failure> {
    // `asked` is when the other service was asked, and null once it is known that its answer is not: the same attempt then goes on, as it does
    // after a minute, when the server that asked is gone.
    let command = "update orders set status = 'paying', attempt = attempt + (status = 'placed')::integer, asked = now()
        where id = $1 and customer_id = $2 and (status = 'placed' or status = 'paying' and (asked is null or asked < now() - interval '1 minute'))
        returning attempt, total";
    let begun = shop.db.within(async |db| {
        if let Some(attempt) = first(db, command, &[&id, &customer]).await? {
            return Ok(attempt);
        }
        let status = status_of(db, id, customer).await?;
        let why = if status == "placed" || status == "paying" { "being paid" } else { "not to be paid" };
        Err(Failure::Refused(StatusCode::CONFLICT, why))
    });
    begun.await
}

async fn end_payment(shop: &Shop, id: i64, attempt: i32, said: Said) -> Result<Head, Failure> {
    let given_up = match said {
        Said::Paid(payment) => {
            let command = "update orders set status = 'paid', payment = $1, asked = null where id = $2 and attempt = $3 and status = 'paying'
                returning id, status, total, created";
            let ended = shop.db.within(async |db| {
                if let Some(paid) = first(db, command, &[&payment, &id, &attempt]).await? {
                    return Ok(paid);
                }
                // Another request went on with the attempt meanwhile and was told the same.
                first(db, "select id, status, total, created from orders where id = $1", &[&id]).await?.ok_or(NOT_FOUND)
            });
            return ended.await;
        }
        Said::Refused => {
            let command = "update orders set status = 'placed', asked = null where id = $1 and attempt = $2 and status = 'paying'";
            shop.db.run(command, &[&id, &attempt]).await?;
            Failure::Refused(StatusCode::PAYMENT_REQUIRED, "refused")
        }
        Said::Unknown => {
            shop.db.run("update orders set asked = null where id = $1 and attempt = $2 and status = 'paying'", &[&id, &attempt]).await?;
            Failure::Refused(StatusCode::BAD_GATEWAY, "no answer from the payments")
        }
    };
    Err(given_up)
}

/// What an order of the customer is, or 404.
async fn status_of(db: &impl GenericClient, id: i64, customer: i64) -> Result<String, Failure> {
    let Text(status) = first(db, "select status from orders where id = $1 and customer_id = $2", &[&id, &customer]).await?.ok_or(NOT_FOUND)?;
    Ok(status)
}

pub async fn cancel(State(shop): State<Arc<Shop>>, Number(id): Number, Customer(caller): Customer) -> Result<Json<Head>, Failure> {
    let cancelled = shop.db.within(async |db| {
        let tx = db.transaction().await?;
        let command = "update orders set status = 'cancelled' where id = $1 and customer_id = $2 and status = 'placed'
            returning id, status, total, created";
        let Some(cancelled) = first(&tx, command, &[&id, &caller.id]).await? else {
            status_of(&tx, id, caller.id).await?;
            return Err(Failure::Refused(StatusCode::CONFLICT, "too late"));
        };
        // Locked in the order an order locks them.
        let lock = "select s.product_id from stock s join order_items i on i.product_id = s.product_id where i.order_id = $1 order by s.product_id for update of s";
        let raise = "update stock s set count = s.count + i.count from order_items i where i.order_id = $1 and s.product_id = i.product_id";
        both(&tx, (lock, &[&id]), (raise, &[&id])).await?;
        tx.commit().await?;
        Ok(cancelled)
    });
    Ok(Json(cancelled.await?))
}

pub async fn ship(State(shop): State<Arc<Shop>>, Number(id): Number, _: Administrator) -> Result<Json<Head>, Failure> {
    let shipped = shop.db.within(async |db| {
        let command = "update orders set status = 'shipped' where id = $1 and status = 'paid' returning id, status, total, created";
        if let Some(shipped) = first(db, command, &[&id]).await? {
            return Ok(shipped);
        }
        first::<Long>(db, "select id from orders where id = $1", &[&id]).await?.ok_or(NOT_FOUND)?;
        Err(Failure::Refused(StatusCode::CONFLICT, "not paid"))
    });
    Ok(Json(shipped.await?))
}

/// What the order is, at once and at each change, until it changes no more, its client goes or the server stops.
pub async fn events(State(shop): State<Arc<Shop>>, Number(id): Number, Customer(caller): Customer) -> Result<impl IntoResponse, Failure> {
    let mut status = shop.db.within(async |db| status_of(db, id, caller.id).await).await?;
    let events = stream! {
        let mut look = interval(Duration::from_secs(1));
        look.set_missed_tick_behavior(MissedTickBehavior::Delay);
        look.tick().await;
        loop {
            yield Event::default().event("status").json_data(Status { status: &status });
            if status == "cancelled" || status == "shipped" {
                return;
            }
            status = loop {
                tokio::select! {
                    _ = shop.ended.cancelled() => return,
                    _ = look.tick() => {}
                }
                // A database that does not answer now is asked again a second later.
                match shop.db.first("select status from orders where id = $1", &[&id]).await {
                    Ok(Some(Text(now))) if now != status => break now,
                    _ => {}
                }
            };
        }
    };
    Ok(([(header::CACHE_CONTROL, "no-store")], Sse::new(events)))
}
