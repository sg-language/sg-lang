//! What a request is refused with, and the reading of what it asks (README.md, "Every request").

use crate::shop::Unrouted;
use axum::Json;
use axum::body::Bytes;
use axum::extract::{FromRequest, FromRequestParts, Path, Query, Request};
use axum::http::request::Parts;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use deadpool_postgres::PoolError;
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::convert::Infallible;
use std::fmt;
use std::ops::RangeInclusive;
use tokio::time::error::Elapsed;
use tokio_postgres::error::SqlState;

/// Why a request has no answer but this.
#[derive(Debug)]
pub enum Failure {
    /// An answer of the page that is no success.
    Refused(StatusCode, &'static str),
    /// 422 for the field that is not what the page says.
    Invalid(&'static str),
    SoldOut(i64),
    /// A path the shop does not have, which is counted as one.
    NoRoute,
    /// The database did not answer within its time.
    Late,
    Pool(PoolError),
    Database(tokio_postgres::Error),
    /// Something else a request needs, a file that cannot be written.
    Broken(std::io::Error),
}

pub const NOT_FOUND: Failure = Failure::Refused(StatusCode::NOT_FOUND, "not found");
pub const SIGN_IN: Failure = Failure::Refused(StatusCode::UNAUTHORIZED, "sign in");
pub const NOT_ALLOWED: Failure = Failure::Refused(StatusCode::FORBIDDEN, "not allowed");
pub const TOO_LONG: Failure = Failure::Refused(StatusCode::PAYLOAD_TOO_LARGE, "too long");
const NOT_JSON: Failure = Failure::Refused(StatusCode::BAD_REQUEST, "not the JSON asked for");

impl Failure {
    /// Whether PostgreSQL refused a command with this code.
    pub fn is(&self, code: SqlState) -> bool {
        matches!(self, Failure::Database(e) if e.code() == Some(&code))
    }

    /// 409 for a value that must be one alone and is there already.
    pub fn or_taken(self) -> Failure {
        if self.is(SqlState::UNIQUE_VIOLATION) { Failure::Refused(StatusCode::CONFLICT, "taken") } else { self }
    }
}

impl From<Elapsed> for Failure {
    fn from(_: Elapsed) -> Failure {
        Failure::Late
    }
}

impl From<PoolError> for Failure {
    fn from(e: PoolError) -> Failure {
        Failure::Pool(e)
    }
}

impl From<tokio_postgres::Error> for Failure {
    fn from(e: tokio_postgres::Error) -> Failure {
        Failure::Database(e)
    }
}

impl From<std::io::Error> for Failure {
    fn from(e: std::io::Error) -> Failure {
        Failure::Broken(e)
    }
}

impl std::error::Error for Failure {}

/// What the log says of it.
impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Failure::Database(e) => match e.as_db_error() {
                // The detail of an error of PostgreSQL holds the values of the row, and with them the address of a person.
                Some(said) => write!(f, "{}: {}", said.code().code(), said.message()),
                None => e.fmt(f),
            },
            Failure::Pool(e) => e.fmt(f),
            Failure::Broken(e) => e.fmt(f),
            Failure::Late => f.write_str("it did not answer in time"),
            Failure::Refused(_, why) => f.write_str(why),
            Failure::Invalid(field) => write!(f, "invalid: {field}"),
            Failure::SoldOut(product) => write!(f, "sold out: {product}"),
            Failure::NoRoute => f.write_str("no such path"),
        }
    }
}

#[derive(Serialize)]
struct Complaint {
    error: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    field: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    product: Option<i64>,
}

impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        let complain = |status, error| (status, Json(Complaint { error, field: None, product: None })).into_response();
        match self {
            Failure::Refused(status, why) => complain(status, why),
            Failure::Invalid(field) => {
                (StatusCode::UNPROCESSABLE_ENTITY, Json(Complaint { error: "invalid", field: Some(field), product: None })).into_response()
            }
            Failure::SoldOut(product) => {
                (StatusCode::CONFLICT, Json(Complaint { error: "sold out", field: None, product: Some(product) })).into_response()
            }
            Failure::NoRoute => (Unrouted, NOT_FOUND).into_response(),
            Failure::Late | Failure::Pool(_) | Failure::Database(_) => {
                tracing::warn!(error = %self, "the database");
                complain(StatusCode::SERVICE_UNAVAILABLE, "try again")
            }
            Failure::Broken(_) => {
                tracing::error!(error = %self, "what a request needs is broken");
                complain(StatusCode::INTERNAL_SERVER_ERROR, "broken")
            }
        }
    }
}

/// The number in a path: 1 to 18 digits, the first not 0.
pub struct Number(pub i64);

impl<S: Send + Sync> FromRequestParts<S> for Number {
    type Rejection = Failure;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Number, Failure> {
        let Path(text) = Path::<String>::from_request_parts(parts, state).await.map_err(|_| Failure::NoRoute)?;
        if !(1..=18).contains(&text.len()) || text.starts_with('0') || !text.bytes().all(|c| c.is_ascii_digit()) {
            return Err(Failure::NoRoute);
        }
        text.parse().map(Number).map_err(|_| Failure::NoRoute)
    }
}

/// The body of a request, of JSON.
pub struct Asked<T>(pub T);

impl<T: DeserializeOwned, S: Send + Sync> FromRequest<S> for Asked<T> {
    type Rejection = Failure;

    async fn from_request(request: Request, state: &S) -> Result<Asked<T>, Failure> {
        if !is_json(request.headers()) {
            return Err(Failure::Refused(StatusCode::UNSUPPORTED_MEDIA_TYPE, "not JSON"));
        }
        // The router says how long it may be.
        let body = match Bytes::from_request(request, state).await {
            Ok(body) => body,
            Err(e) if e.status() == StatusCode::PAYLOAD_TOO_LARGE => return Err(TOO_LONG),
            Err(_) => return Err(NOT_JSON),
        };
        let text = std::str::from_utf8(&body).map_err(|_| NOT_JSON)?;
        // A list of the values alone would do for serde.
        if !text.trim_ascii_start().starts_with('{') {
            return Err(NOT_JSON);
        }
        serde_json::from_str(text).map(Asked).map_err(|_| NOT_JSON)
    }
}

/// `application/json` alone, where `Json` of axum also takes `application/problem+json`.
fn is_json(headers: &HeaderMap) -> bool {
    let kind = headers.get(header::CONTENT_TYPE).and_then(|kind| kind.to_str().ok()).unwrap_or("");
    kind.split(';').next().is_some_and(|kind| kind.trim().eq_ignore_ascii_case("application/json"))
}

/// The query of a request. A value that is empty is as one that is not given.
pub struct Asks(Vec<(String, String)>);

impl<S: Send + Sync> FromRequestParts<S> for Asks {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Asks, Infallible> {
        Ok(Asks(Query::from_request_parts(parts, state).await.map(|Query(values)| values).unwrap_or_default()))
    }
}

impl Asks {
    pub fn text(&self, name: &str) -> Option<&str> {
        self.0.iter().find(|(given, _)| given == name).map(|(_, value)| value.as_str()).filter(|value| !value.is_empty())
    }

    pub fn number(&self, name: &'static str, otherwise: i64, range: RangeInclusive<i64>) -> Result<i64, Failure> {
        let Some(text) = self.text(name) else { return Ok(otherwise) };
        let digits = text.bytes().all(|c| c.is_ascii_digit());
        text.parse().ok().filter(|value| digits && range.contains(value)).ok_or(Failure::Invalid(name))
    }

    pub fn page(&self) -> Result<Page, Failure> {
        let number = self.number("page", 0, 0..=1_000_000)?;
        let size = self.number("size", 20, 1..=100)?;
        Ok(Page { start: number * size, size })
    }
}

/// A page of a list: the rows before it, and those on it.
pub struct Page {
    pub start: i64,
    pub size: i64,
}

/// Refuses the first field that is not what the page says.
pub fn hold<const N: usize>(rules: [(&'static str, bool); N]) -> Result<(), Failure> {
    rules.iter().find(|(_, fits)| !fits).map_or(Ok(()), |(field, _)| Err(Failure::Invalid(field)))
}

/// One line of so many bytes.
pub fn is_text(value: &str, bytes: RangeInclusive<usize>) -> bool {
    bytes.contains(&value.len()) && !value.chars().any(|c| c.is_control() || c == '\u{2028}' || c == '\u{2029}')
}

pub fn is_email(value: &str) -> bool {
    let sides = value.split_once('@').is_some_and(|(name, host)| !name.is_empty() && !host.is_empty() && !host.contains('@'));
    is_text(value, 3..=254) && !value.contains(' ') && sides
}

pub fn is_password(value: &str) -> bool {
    is_text(value, 10..=200)
}

/// An `idempotency-key` or a card: 1 to 64 of `A-Z a-z 0-9 _ -`.
pub fn is_key(value: &str) -> bool {
    (1..=64).contains(&value.len()) && value.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
}
