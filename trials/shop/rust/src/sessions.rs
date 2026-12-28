//! The cookie, who asks, and README.md, "The session, 5".

use crate::answers::*;
use crate::shop::{Shop, SignedIn, random_hex};
use axum::Json;
use axum::extract::{FromRequestParts, State};
use axum::http::StatusCode;
use axum::http::request::Parts;
use axum_extra::extract::CookieJar;
use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD;
use cookie::{Cookie, CookieBuilder, SameSite, time};
use hmac::Mac;
use serde::{Deserialize, Serialize};
use std::convert::Infallible;
use std::sync::Arc;
use tokio_postgres::Row;

/// The seconds a cookie lets a customer in; it is kept for 14 days, as long as its session stands (README.md, "The cookie").
const FRESH: i64 = 30 * 60;

/// Whom a cookie names.
pub struct Caller {
    pub session: String,
    pub id: i64,
    administrator: bool,
}

/// The cookie of a session that begins or goes on, whose customer the log is told of.
fn given(shop: &Shop, signed_in: &SignedIn, session: &str, customer: i64, role: &str) -> CookieJar {
    signed_in.set(customer);
    let said = format!("{session}.{customer}.{role}.{}", chrono::Utc::now().timestamp() + FRESH);
    let tag = shop.signer.clone().chain_update(&said).finalize().into_bytes();
    let cookie = format!("{said}.{}", BASE64_URL_SAFE_NO_PAD.encode(tag));
    CookieJar::new().add(cookie_of(cookie).max_age(time::Duration::days(14)))
}

/// What takes the cookie away.
pub fn taken() -> CookieJar {
    let mut gone = cookie_of(String::new()).build();
    gone.make_removal();
    CookieJar::new().add(gone)
}

fn cookie_of(value: String) -> CookieBuilder<'static> {
    Cookie::build(("shop", value)).path("/").http_only(true).secure(true).same_site(SameSite::Lax)
}

/// Whom the cookie of a request names, when its tag is right and, unless it may be `old`, its 30 minutes have not gone by.
fn caller_of(shop: &Shop, parts: &Parts, old: bool) -> Option<Caller> {
    let jar = CookieJar::from_headers(&parts.headers);
    let (said, tag) = jar.get("shop")?.value().rsplit_once('.')?;
    // Compared in constant time.
    shop.signer.clone().chain_update(said).verify_slice(&BASE64_URL_SAFE_NO_PAD.decode(tag).ok()?).ok()?;
    let [session, customer, role, until] = said.split('.').collect::<Vec<_>>().try_into().ok()?;
    if !old && until.parse::<i64>().ok()? <= chrono::Utc::now().timestamp() {
        return None;
    }
    Some(Caller { session: session.into(), id: customer.parse().ok()?, administrator: role == "admin" })
}

impl FromRequestParts<Arc<Shop>> for SignedIn {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _: &Arc<Shop>) -> Result<SignedIn, Infallible> {
        Ok(parts.extensions.get::<SignedIn>().cloned().unwrap_or_default())
    }
}

/// Who asks, on a route that wants a customer: let in by the tag of the cookie alone.
pub struct Customer(pub Caller);

impl FromRequestParts<Arc<Shop>> for Customer {
    type Rejection = Failure;

    async fn from_request_parts(parts: &mut Parts, shop: &Arc<Shop>) -> Result<Customer, Failure> {
        let caller = caller_of(shop, parts, false).ok_or(SIGN_IN)?;
        let Ok(signed_in) = SignedIn::from_request_parts(parts, shop).await;
        signed_in.set(caller.id);
        Ok(Customer(caller))
    }
}

/// Who asks, on a route that wants an administrator: the database is asked whether the session still stands and is still an administrator's.
pub struct Administrator(pub Caller);

impl FromRequestParts<Arc<Shop>> for Administrator {
    type Rejection = Failure;

    async fn from_request_parts(parts: &mut Parts, shop: &Arc<Shop>) -> Result<Administrator, Failure> {
        let Customer(caller) = Customer::from_request_parts(parts, shop).await?;
        if !caller.administrator {
            return Err(NOT_ALLOWED);
        }
        let Text(role) = shop
            .db
            .first(
                "select c.role from sessions s join customers c on c.id = s.customer_id
                where s.id = $1 and s.customer_id = $2 and s.expires > now() and not c.closed",
                &[&caller.session, &caller.id],
            )
            .await?
            .ok_or(SIGN_IN)?;
        if role == "admin" { Ok(Administrator(caller)) } else { Err(NOT_ALLOWED) }
    }
}

/// A row of one text.
pub struct Text(pub String);

impl From<Row> for Text {
    fn from(row: Row) -> Text {
        Text(row.get(0))
    }
}

/// A row of one number, a `bigint`.
pub struct Long(pub i64);

impl From<Row> for Long {
    fn from(row: Row) -> Long {
        Long(row.get(0))
    }
}

#[derive(Serialize)]
pub struct Who {
    id: i64,
    email: String,
    name: String,
    role: String,
}

impl From<Row> for Who {
    fn from(row: Row) -> Who {
        Who { id: row.get(0), email: row.get(1), name: row.get(2), role: row.get(3) }
    }
}

#[derive(Deserialize)]
pub struct Registration {
    email: String,
    name: String,
    password: String,
}

pub async fn register(
    State(shop): State<Arc<Shop>>,
    signed_in: SignedIn,
    Asked(asked): Asked<Registration>,
) -> Result<(StatusCode, CookieJar, Json<Who>), Failure> {
    let Registration { email, name, password } = asked;
    hold([("email", is_email(&email)), ("name", is_text(&name, 1..=100)), ("password", is_password(&password))])?;
    let password = shop.passwords.hashed(password).await;
    let (email, session) = (email.to_ascii_lowercase(), random_hex());
    let command = "with c as (insert into customers (email, name, password) values ($1, $2, $3) returning id)
        insert into sessions (id, customer_id) select $4, id from c returning customer_id";
    let begun = shop.db.first(command, &[&email, &name, &password, &session]).await;
    let Long(id) = begun.map_err(Failure::or_taken)?.ok_or(NOT_FOUND)?;
    let role = "customer".to_string();
    Ok((StatusCode::CREATED, given(&shop, &signed_in, &session, id, &role), Json(Who { id, email, name, role })))
}

#[derive(Deserialize)]
pub struct Credentials {
    email: String,
    password: String,
}

/// An account with its password.
struct Account {
    who: Who,
    password: String,
}

impl From<Row> for Account {
    fn from(row: Row) -> Account {
        Account { who: Who { id: row.get(0), email: String::new(), name: row.get(1), role: row.get(2) }, password: row.get(3) }
    }
}

/// How often an address was tried, an `integer`.
struct Tried;

impl From<Row> for Tried {
    fn from(_: Row) -> Tried {
        Tried
    }
}

pub async fn sign_in(
    State(shop): State<Arc<Shop>>,
    signed_in: SignedIn,
    Asked(asked): Asked<Credentials>,
) -> Result<(CookieJar, Json<Who>), Failure> {
    hold([("email", is_email(&asked.email)), ("password", is_password(&asked.password))])?;
    let email = asked.email.to_ascii_lowercase();
    let account = shop
        .db
        .within(async |db| {
            // Counted before the password is looked at, so that many at once are held to ten as well; a password that is right takes the count away.
            let tried: Option<Tried> = crate::database::first(
                db,
                "insert into sign_in_failures as f (email, count, last) values ($1, 1, now())
                on conflict (email) do update set count = case when f.last > now() - interval '15 minutes' then f.count + 1 else 1 end, last = now()
                where f.count < 10 or f.last <= now() - interval '15 minutes' returning count",
                &[&email],
            )
            .await?;
            tried.ok_or(Failure::Refused(StatusCode::TOO_MANY_REQUESTS, "wait"))?;
            crate::database::first::<Account>(db, "select id, name, role, password from customers where email = $1 and not closed", &[&email]).await
        })
        .await?;
    let (who, kept) = match account {
        Some(Account { who, password }) => (Some(who), password),
        // An address with no account takes as long: a hash of nobody's is worked on.
        None => (None, shop.passwords.nobody.clone()),
    };
    let right = shop.passwords.verified(kept, asked.password).await;
    let Some(who) = who.filter(|_| right) else {
        return Err(Failure::Refused(StatusCode::UNAUTHORIZED, "wrong address or password"));
    };
    let session = random_hex();
    let begin = "with gone as (delete from sign_in_failures where email = $1) insert into sessions (id, customer_id) values ($2, $3)";
    shop.db.run(begin, &[&email, &session, &who.id]).await?;
    Ok((given(&shop, &signed_in, &session, who.id, &who.role), Json(Who { email, ..who })))
}

pub async fn show(State(shop): State<Arc<Shop>>, Customer(caller): Customer) -> Result<Json<Who>, Failure> {
    let command = "select id, email, name, role from customers where id = $1 and not closed";
    Ok(Json(shop.db.first(command, &[&caller.id]).await?.ok_or(SIGN_IN)?))
}

pub async fn renew(State(shop): State<Arc<Shop>>, signed_in: SignedIn, OldCaller(caller): OldCaller) -> Result<(CookieJar, Json<Who>), Failure> {
    let who: Who = shop
        .db
        .first(
            "with s as (update sessions set expires = date_trunc('second', now()) + interval '14 days'
            where id = $1 and customer_id = $2 and expires > now() returning customer_id)
            select c.id, c.email, c.name, c.role from customers c join s on s.customer_id = c.id where not c.closed",
            &[&caller.session, &caller.id],
        )
        .await?
        .ok_or(SIGN_IN)?;
    Ok((given(&shop, &signed_in, &caller.session, who.id, &who.role), Json(who)))
}

/// Whom the cookie names, also after its 30 minutes.
pub struct OldCaller(Caller);

impl FromRequestParts<Arc<Shop>> for OldCaller {
    type Rejection = Failure;

    async fn from_request_parts(parts: &mut Parts, shop: &Arc<Shop>) -> Result<OldCaller, Failure> {
        caller_of(shop, parts, true).map(OldCaller).ok_or(SIGN_IN)
    }
}

pub async fn sign_out(State(shop): State<Arc<Shop>>, Customer(caller): Customer) -> Result<(StatusCode, CookieJar), Failure> {
    shop.db.run("delete from sessions where id = $1", &[&caller.session]).await?;
    Ok((StatusCode::NO_CONTENT, taken()))
}
