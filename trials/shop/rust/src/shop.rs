//! What every request shares, the 50 routes, and what is done for each of them.

use crate::answers::{Failure, NOT_FOUND};
use crate::counters::Counters;
use crate::database::Database;
use crate::passwords::Passwords;
use crate::payments::Payments;
use crate::settings::Settings;
use crate::{administration, customers, orders, products, reports, sessions};
use axum::body::{Body, Bytes, HttpBody};
use axum::extract::{DefaultBodyLimit, MatchedPath, Request, State};
use axum::http::{HeaderValue, Method, StatusCode, Version, header};
use axum::middleware::{Next, from_fn, from_fn_with_state};
use axum::response::{IntoResponse, IntoResponseParts, Response, ResponseParts};
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use hmac::{Hmac, KeyInit};
use http_body::{Frame, SizeHint};
use http_body_util::{BodyExt, Limited};
use serde::Serialize;
use sha2::Sha256;
use std::convert::Infallible;
use std::mem::take;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering::Relaxed};
use std::task::{Context, Poll};
use std::time::{Duration, Instant};
use tokio::time::timeout;
use tokio_util::sync::CancellationToken;
use tower_http::catch_panic::CatchPanicLayer;

const BODY_LIMIT: usize = 64 * 1024;

pub struct Shop {
    pub db: Database,
    pub payments: Payments,
    pub passwords: Passwords,
    /// What signs the cookies.
    pub signer: Hmac<Sha256>,
    pub folder: PathBuf,
    pub trial: bool,
    counters: Counters,
    /// Set when the server is told to stop.
    pub ending: AtomicBool,
    /// Cancelled when it takes no more connections.
    pub ended: CancellationToken,
}

impl Shop {
    pub fn new(settings: Settings, db: Database) -> Shop {
        Shop {
            db,
            payments: Payments::new(&settings.payments),
            passwords: Passwords::new(),
            signer: Hmac::new_from_slice(&settings.secret).expect("a key of any length will do"),
            folder: settings.folder,
            trial: settings.trial,
            counters: Counters::default(),
            ending: AtomicBool::new(false),
            ended: CancellationToken::new(),
        }
    }
}

pub fn router(shop: Arc<Shop>) -> Router {
    let mut routes = Router::new()
        .route("/customers", post(sessions::register))
        .route("/session", post(sessions::sign_in).get(sessions::show).delete(sessions::sign_out))
        .route("/session/renew", post(sessions::renew))
        .route("/account", get(customers::show).put(customers::rename))
        .route("/account/password", put(customers::new_password))
        .route("/account/close", post(customers::close))
        .route("/account/sessions", get(customers::list_sessions))
        .route("/account/export", get(customers::export))
        .route("/addresses", get(customers::list_addresses).post(customers::add_address))
        .route("/addresses/{id}", put(customers::change_address).delete(customers::drop_address))
        .route("/products", get(products::list).post(products::add))
        .route("/products/search", get(products::search))
        .route("/products/{id}", get(products::show).put(products::change).delete(products::drop_product))
        .route("/products/{id}/image", put(products::put_image).get(products::get_image))
        .route("/products/{id}/stock", get(products::show_stock))
        .route("/stock", get(products::low_stock))
        .route("/stock/{id}", post(products::change_stock))
        .route("/cart", get(orders::show_cart).delete(orders::empty_cart))
        .route("/cart/items", post(orders::add_item))
        .route("/cart/items/{product}", put(orders::change_item).delete(orders::drop_item))
        .route("/orders", post(orders::place).get(orders::list))
        .route("/orders/{id}", get(orders::show))
        .route("/orders/{id}/payment", post(orders::pay))
        .route("/orders/{id}/cancel", post(orders::cancel))
        .route("/orders/{id}/shipment", post(orders::ship))
        .route("/orders/{id}/events", get(orders::events))
        .route("/orders/{id}/invoice", get(orders::invoice))
        .route("/reports/sales.csv", get(reports::sales))
        .route("/reports/stock.csv", get(reports::stock))
        .route("/reports/days", get(reports::days))
        .route("/reports/best", get(reports::best))
        .route("/admin/customers", get(administration::list_customers))
        .route("/admin/orders", get(administration::list_orders))
        .route("/admin/customers/{id}/role", put(administration::change_role))
        .route("/admin/customers/{id}/sessions", delete(administration::end_sessions))
        .route("/health", get(health))
        .route("/ready", get(ready))
        .route("/metrics", get(metrics));
    if shop.trial {
        routes = routes.route_layer(from_fn(panicking));
    }
    routes
        .fallback(async || Failure::NoRoute)
        .method_not_allowed_fallback(async || (StatusCode::METHOD_NOT_ALLOWED, Unrouted, ()))
        .layer(DefaultBodyLimit::max(BODY_LIMIT))
        .layer(CatchPanicLayer::new())
        .layer(from_fn_with_state(shop.clone(), answering))
        .with_state(shop)
}

/// Panics where a trial asks for it; an order does so by itself, once its rows are written.
async fn panicking(request: Request, next: Next) -> Response {
    let order = request.method() == Method::POST && request.uri().path() == "/orders";
    if request.headers().contains_key("x-trial") && !order {
        panic!("asked to, by a trial");
    }
    next.run(request).await
}

/// In an answer: the shop has no such path, or not with this method.
#[derive(Clone)]
pub struct Unrouted;

impl IntoResponseParts for Unrouted {
    type Error = Infallible;

    fn into_response_parts(self, mut parts: ResponseParts) -> Result<ResponseParts, Infallible> {
        parts.extensions_mut().insert(self);
        Ok(parts)
    }
}

/// In a request: the number of the customer who signed in, 0 until one has.
#[derive(Clone, Default)]
pub struct SignedIn(Arc<AtomicI64>);

impl SignedIn {
    pub fn set(&self, customer: i64) {
        self.0.store(customer, Relaxed);
    }
}

/// What the log and the counters are told of a request, once its answer is sent or given up.
struct Line {
    shop: Arc<Shop>,
    began: Instant,
    method: Method,
    /// `GET /cart`
    route: String,
    /// 499 until there is an answer: its client is gone.
    status: u16,
    customer: SignedIn,
}

impl Drop for Line {
    fn drop(&mut self) {
        let took = self.began.elapsed();
        self.shop.counters.count(&self.route, self.status, took);
        let (ms, customer) = (took.as_micros() as f64 / 1000.0, self.customer.0.load(Relaxed));
        let request = random_hex();
        tracing::info!(method = self.method.as_str(), route = self.route, status = self.status, ms, customer, request, "request");
    }
}

async fn answering(State(shop): State<Arc<Shop>>, mut request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let route = request.extensions().get::<MatchedPath>().map_or("-".into(), |path| format!("{method} {}", path.as_str()));
    let mut line = Line { shop, began: Instant::now(), method, route, status: 499, customer: SignedIn::default() };
    request.extensions_mut().insert(line.customer.clone());
    // A client that waits to be told to go on sends nothing more once it is refused, and HTTP/2 ends one request and not the connection.
    if request.version() <= Version::HTTP_11 && !request.body().is_end_stream() && !request.headers().contains_key(header::EXPECT) {
        request = request.map(|body| Body::new(ReadOn(body)));
    }

    let mut response = next.run(request).await;
    line.status = response.status().as_u16();
    if response.extensions().get::<Unrouted>().is_some() {
        line.route = "-".into();
    }
    let headers = response.headers_mut();
    headers.entry(header::CACHE_CONTROL).or_insert(HeaderValue::from_static("no-store"));
    headers.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    response.map(|body| Body::new(Answer { body, _line: line }))
}

/// The body of an answer, which takes the line of its request with it: a stream is answered when it has ended.
struct Answer {
    body: Body,
    _line: Line,
}

impl HttpBody for Answer {
    type Data = Bytes;
    type Error = axum::Error;

    fn poll_frame(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<Result<Frame<Bytes>, axum::Error>>> {
        Pin::new(&mut self.body).poll_frame(context)
    }

    fn is_end_stream(&self) -> bool {
        self.body.is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        self.body.size_hint()
    }
}

/// 32 digits, from a generator fit for secrets.
pub fn random_hex() -> String {
    format!("{:032x}", rand::random::<u128>())
}

/// The body of a request, of which 256 KB that its route leaves are read and thrown away, as Go's library does. hyper closes the connection of a
/// request that was not read to its end, and a client that is still sending then hears of that and not what it was answered.
struct ReadOn(Body);

const LEFT: usize = 256 * 1024;

impl HttpBody for ReadOn {
    type Data = Bytes;
    type Error = axum::Error;

    fn poll_frame(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<Result<Frame<Bytes>, axum::Error>>> {
        Pin::new(&mut self.0).poll_frame(context)
    }

    fn is_end_stream(&self) -> bool {
        self.0.is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        self.0.size_hint()
    }
}

impl Drop for ReadOn {
    fn drop(&mut self) {
        if !self.0.is_end_stream() {
            let mut rest = Limited::new(take(&mut self.0), LEFT);
            tokio::spawn(timeout(Duration::from_secs(5), async move { while let Some(Ok(_)) = rest.frame().await {} }));
        }
    }
}

#[derive(Serialize)]
pub struct Status<'a> {
    pub status: &'a str,
}

async fn health() -> Json<Status<'static>> {
    Json(Status { status: "ok" })
}

async fn ready(State(shop): State<Arc<Shop>>) -> (StatusCode, Json<Status<'static>>) {
    let asked = async |db: &mut deadpool_postgres::Client| Ok(db.query_one(&db.prepare_cached("select 1").await?, &[]).await?);
    if !shop.ending.load(Relaxed) && shop.db.in_time(Duration::from_secs(1), asked).await.is_ok() {
        return (StatusCode::OK, Json(Status { status: "ready" }));
    }
    (StatusCode::SERVICE_UNAVAILABLE, Json(Status { status: "not ready" }))
}

async fn metrics(State(shop): State<Arc<Shop>>) -> impl IntoResponse {
    ([(header::CONTENT_TYPE, "text/plain; version=0.0.4")], shop.counters.text())
}

/// 204 when a command found its row.
pub fn done(rows: u64) -> Result<StatusCode, Failure> {
    if rows == 0 { Err(NOT_FOUND) } else { Ok(StatusCode::NO_CONTENT) }
}
