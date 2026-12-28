//! README.md, "The customer, 6" and "The addresses, 4".

use crate::answers::*;
use crate::database::{all, first};
use crate::orders::Head;
use crate::sessions::{Customer, Long, Text, taken};
use crate::shop::{Shop, done};
use axum::Json;
use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use axum_extra::extract::CookieJar;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio_postgres::Row;

#[derive(Serialize)]
pub struct Account {
    id: i64,
    email: String,
    name: String,
    role: String,
    created: DateTime<Utc>,
    orders: i64,
}

impl From<Row> for Account {
    fn from(row: Row) -> Account {
        Account { id: row.get(0), email: row.get(1), name: row.get(2), role: row.get(3), created: row.get(4), orders: row.get(5) }
    }
}

const SELECT_ACCOUNT: &str = "select id, email, name, role, created, (select count(*) from orders where customer_id = c.id) as orders
    from customers c where id = $1 and not closed";

pub async fn show(State(shop): State<Arc<Shop>>, Customer(caller): Customer) -> Result<Json<Account>, Failure> {
    Ok(Json(shop.db.first(SELECT_ACCOUNT, &[&caller.id]).await?.ok_or(SIGN_IN)?))
}

#[derive(Deserialize)]
pub struct Renaming {
    name: String,
}

pub async fn rename(State(shop): State<Arc<Shop>>, Customer(caller): Customer, Asked(asked): Asked<Renaming>) -> Result<Json<Account>, Failure> {
    hold([("name", is_text(&asked.name, 1..=100))])?;
    let command = "update customers c set name = $1 where id = $2 and not closed
        returning id, email, name, role, created, (select count(*) from orders where customer_id = c.id) as orders";
    Ok(Json(shop.db.first(command, &[&asked.name, &caller.id]).await?.ok_or(SIGN_IN)?))
}

const WRONG_PASSWORD: Failure = Failure::Refused(StatusCode::FORBIDDEN, "wrong password");

/// The hash of the customer's password, once `password` is found to be the one it is of.
async fn proven(shop: &Shop, customer: i64, password: String) -> Result<String, Failure> {
    let Text(kept) = shop.db.first("select password from customers where id = $1 and not closed", &[&customer]).await?.ok_or(SIGN_IN)?;
    if shop.passwords.verified(kept.clone(), password).await { Ok(kept) } else { Err(WRONG_PASSWORD) }
}

#[derive(Deserialize)]
pub struct PasswordChange {
    password: String,
    next: String,
}

pub async fn new_password(
    State(shop): State<Arc<Shop>>,
    Customer(caller): Customer,
    Asked(asked): Asked<PasswordChange>,
) -> Result<StatusCode, Failure> {
    hold([("password", is_password(&asked.password)), ("next", is_password(&asked.next))])?;
    let kept = proven(&shop, caller.id, asked.password).await?;
    let password = shop.passwords.hashed(asked.next).await;
    // Only while the password is still the one that was proven: of two changes at once the second is of a password that is gone.
    let command = "with changed as (update customers set password = $1 where id = $2 and password = $3 returning id),
        gone as (delete from sessions where customer_id in (select id from changed) and id <> $4) select id from changed";
    let changed: Option<Long> = shop.db.first(command, &[&password, &caller.id, &kept, &caller.session]).await?;
    changed.map(|_| StatusCode::NO_CONTENT).ok_or(WRONG_PASSWORD)
}

#[derive(Deserialize)]
pub struct PasswordGiven {
    password: String,
}

pub async fn close(
    State(shop): State<Arc<Shop>>,
    Customer(caller): Customer,
    Asked(asked): Asked<PasswordGiven>,
) -> Result<(StatusCode, CookieJar), Failure> {
    hold([("password", is_password(&asked.password))])?;
    proven(&shop, caller.id, asked.password).await?;
    // Commands sent in one text are a transaction of their own. They take no values beside them, and a number needs none.
    let id = caller.id;
    let commands = format!(
        "update customers set closed = true, email = 'closed-' || id, name = '', password = '', role = 'customer' where id = {id};
        delete from sessions where customer_id = {id};
        delete from addresses where customer_id = {id};
        delete from cart_items where customer_id = {id}"
    );
    shop.db.within(async |db| Ok(db.batch_execute(&commands).await?)).await?;
    Ok((StatusCode::NO_CONTENT, taken()))
}

#[derive(Serialize)]
struct Session {
    created: DateTime<Utc>,
    expires: DateTime<Utc>,
    current: bool,
}

impl From<Row> for Session {
    fn from(row: Row) -> Session {
        Session { created: row.get(0), expires: row.get(1), current: row.get(2) }
    }
}

#[derive(Serialize)]
pub struct Sessions {
    sessions: Vec<Session>,
}

pub async fn list_sessions(State(shop): State<Arc<Shop>>, Customer(caller): Customer) -> Result<Json<Sessions>, Failure> {
    let command = "select created, expires, id = $1 as current from sessions where customer_id = $2 and expires > now()
        order by number desc";
    Ok(Json(Sessions { sessions: shop.db.all(command, &[&caller.session, &caller.id]).await? }))
}

#[derive(Serialize)]
pub struct Address {
    id: i64,
    name: String,
    line: String,
    postcode: String,
    city: String,
    country: String,
}

impl From<Row> for Address {
    fn from(row: Row) -> Address {
        Address { id: row.get(0), name: row.get(1), line: row.get(2), postcode: row.get(3), city: row.get(4), country: row.get(5) }
    }
}

#[derive(Serialize)]
pub struct Addresses {
    addresses: Vec<Address>,
}

const SELECT_ADDRESSES: &str = "select id, name, line, postcode, city, country from addresses where customer_id = $1 order by id";

#[derive(Serialize)]
struct Export {
    customer: Account,
    addresses: Vec<Address>,
    orders: Vec<Head>,
}

pub async fn export(State(shop): State<Arc<Shop>>, Customer(caller): Customer) -> Result<impl IntoResponse, Failure> {
    let found = shop
        .db
        .within(async |db| {
            Ok(Export {
                customer: first(db, SELECT_ACCOUNT, &[&caller.id]).await?.ok_or(SIGN_IN)?,
                addresses: all(db, SELECT_ADDRESSES, &[&caller.id]).await?,
                orders: all(db, "select id, status, total, created from orders where customer_id = $1 order by id", &[&caller.id]).await?,
            })
        })
        .await?;
    Ok(([(header::CONTENT_DISPOSITION, "attachment; filename=\"account.json\"")], Json(found)))
}

pub async fn list_addresses(State(shop): State<Arc<Shop>>, Customer(caller): Customer) -> Result<Json<Addresses>, Failure> {
    Ok(Json(Addresses { addresses: shop.db.all(SELECT_ADDRESSES, &[&caller.id]).await? }))
}

#[derive(Deserialize)]
pub struct AddressGiven {
    name: String,
    line: String,
    postcode: String,
    city: String,
    country: String,
}

impl AddressGiven {
    fn hold(&self) -> Result<(), Failure> {
        hold([
            ("name", is_text(&self.name, 1..=100)),
            ("line", is_text(&self.line, 1..=200)),
            ("postcode", is_text(&self.postcode, 1..=20)),
            ("city", is_text(&self.city, 1..=100)),
            ("country", self.country.len() == 2 && self.country.bytes().all(|c| c.is_ascii_uppercase())),
        ])
    }
}

pub async fn add_address(
    State(shop): State<Arc<Shop>>,
    Customer(caller): Customer,
    Asked(a): Asked<AddressGiven>,
) -> Result<(StatusCode, Json<Address>), Failure> {
    a.hold()?;
    let command = "insert into addresses (customer_id, name, line, postcode, city, country) select $1, $2, $3, $4, $5, $6
        where (select count(*) from addresses where customer_id = $1) < 20 returning id, name, line, postcode, city, country";
    let added = shop.db.first(command, &[&caller.id, &a.name, &a.line, &a.postcode, &a.city, &a.country]).await?;
    Ok((StatusCode::CREATED, Json(added.ok_or(Failure::Refused(StatusCode::CONFLICT, "too many"))?)))
}

pub async fn change_address(
    State(shop): State<Arc<Shop>>,
    Number(id): Number,
    Customer(caller): Customer,
    Asked(a): Asked<AddressGiven>,
) -> Result<Json<Address>, Failure> {
    a.hold()?;
    let command = "update addresses set name = $1, line = $2, postcode = $3, city = $4, country = $5
        where id = $6 and customer_id = $7 returning id, name, line, postcode, city, country";
    let changed = shop.db.first(command, &[&a.name, &a.line, &a.postcode, &a.city, &a.country, &id, &caller.id]).await?;
    Ok(Json(changed.ok_or(NOT_FOUND)?))
}

pub async fn drop_address(State(shop): State<Arc<Shop>>, Number(id): Number, Customer(caller): Customer) -> Result<StatusCode, Failure> {
    done(shop.db.run("delete from addresses where id = $1 and customer_id = $2", &[&id, &caller.id]).await?)
}
