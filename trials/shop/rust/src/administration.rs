//! README.md, "The administration, 4".

use crate::answers::*;
use crate::database::{all, first};
use crate::sessions::{Administrator, Long};
use crate::shop::{Shop, done};
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio_postgres::Row;
use tokio_postgres::types::ToSql;

#[derive(Serialize)]
pub struct Customer {
    id: i64,
    email: String,
    name: String,
    role: String,
    created: DateTime<Utc>,
}

impl From<Row> for Customer {
    fn from(row: Row) -> Customer {
        Customer { id: row.get(0), email: row.get(1), name: row.get(2), role: row.get(3), created: row.get(4) }
    }
}

#[derive(Serialize)]
pub struct Customers {
    total: i64,
    customers: Vec<Customer>,
}

pub async fn list_customers(State(shop): State<Arc<Shop>>, _: Administrator, asks: Asks) -> Result<Json<Customers>, Failure> {
    let begins = asks.text("email").unwrap_or("").to_ascii_lowercase();
    hold([("email", is_text(&begins, 0..=254))])?;
    let page = asks.page()?;
    let found = shop.db.within(async |db| {
        let command = "select count(*) from customers where not closed and starts_with(email, $1)";
        let Long(total) = first(db, command, &[&begins]).await?.ok_or(NOT_FOUND)?;
        let command = "select id, email, name, role, created from customers where not closed and starts_with(email, $1)
            order by id limit $2 offset $3";
        Ok(Customers { total, customers: all(db, command, &[&begins, &page.size, &page.start]).await? })
    });
    Ok(Json(found.await?))
}

#[derive(Serialize)]
struct Order {
    id: i64,
    status: String,
    total: i64,
    created: DateTime<Utc>,
    customer: i64,
}

impl From<Row> for Order {
    fn from(row: Row) -> Order {
        Order { id: row.get(0), status: row.get(1), total: row.get(2), created: row.get(3), customer: row.get(4) }
    }
}

#[derive(Serialize)]
pub struct Orders {
    total: i64,
    orders: Vec<Order>,
}

pub async fn list_orders(State(shop): State<Arc<Shop>>, _: Administrator, asks: Asks) -> Result<Json<Orders>, Failure> {
    let status = asks.text("status");
    hold([("status", status.is_none_or(|status| ["placed", "paying", "paid", "cancelled", "shipped"].contains(&status)))])?;
    let page = asks.page()?;
    let (mut filter, mut values): (_, Vec<&(dyn ToSql + Sync)>) = ("true", Vec::new());
    if let Some(status) = &status {
        filter = "status = $1";
        values.push(status);
    }
    let found = shop.db.within(async |db| {
        let Long(total) = first(db, &format!("select count(*) from orders where {filter}"), &values).await?.ok_or(NOT_FOUND)?;
        let (size, start) = (values.len() + 1, values.len() + 2);
        values.extend([&page.size as &(dyn ToSql + Sync), &page.start]);
        let command = format!("select id, status, total, created, customer_id as customer from orders where {filter} order by id desc limit ${size} offset ${start}");
        Ok(Orders { total, orders: all(db, &command, &values).await? })
    });
    Ok(Json(found.await?))
}

#[derive(Deserialize)]
pub struct RoleGiven {
    role: String,
}

pub async fn change_role(
    State(shop): State<Arc<Shop>>,
    Number(id): Number,
    Administrator(caller): Administrator,
    Asked(RoleGiven { role }): Asked<RoleGiven>,
) -> Result<Json<Customer>, Failure> {
    hold([("role", role == "customer" || role == "admin")])?;
    if id == caller.id {
        return Err(Failure::Refused(StatusCode::CONFLICT, "yourself"));
    }
    let command = "with c as (update customers set role = $1 where id = $2 and not closed returning id, email, name, role, created),
        gone as (delete from sessions where customer_id in (select id from c)) select id, email, name, role, created from c";
    Ok(Json(shop.db.first(command, &[&role, &id]).await?.ok_or(NOT_FOUND)?))
}

pub async fn end_sessions(State(shop): State<Arc<Shop>>, Number(id): Number, _: Administrator) -> Result<StatusCode, Failure> {
    let command = "with gone as (delete from sessions where customer_id = $1) select count(*) from customers where id = $1 and not closed";
    let Long(there) = shop.db.first(command, &[&id]).await?.ok_or(NOT_FOUND)?;
    done(there as u64)
}
