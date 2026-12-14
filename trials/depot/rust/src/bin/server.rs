//! The server of `depot` in Rust, on axum (choices 3444-3450), as `../../README.md` describes it:
//! the same answers as the servers in SG and Go, held by `../../check.py` to its model.
//!
//!     depot-server PORT DIR

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::body::{Body, Bytes};
use axum::extract::{DefaultBodyLimit, Multipart, Path, RawQuery, Request, State};
use axum::http::{StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Form, Json, Router};
use depot::{Generator, safe_file_name};
use http_body_util::{BodyExt, LengthLimitError, Limited};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;
use tokio::sync::watch;
use tokio_util::io::ReaderStream;

const ITEM_LIMIT: usize = 65536;
const FORM_LIMIT: usize = 1048576;
const BLOB_LIMIT: usize = 1073741824;
const PIECE: usize = 65536;

#[derive(Clone, Serialize)]
struct Stored {
    id: String,
    name: String,
    count: i64,
    tags: Vec<String>,
    version: i64,
}

#[derive(Deserialize)]
struct ItemIn {
    name: Option<String>,
    count: Option<i64>,
    tags: Option<Vec<String>>,
}

struct Blob {
    size: u64,
}

#[derive(Default)]
struct Store {
    items: HashMap<String, Stored>,
    blobs: HashMap<String, Blob>,
    requests: i64,
    // The requests whose handler hyper dropped, its client gone, before it gave an answer.
    aborted: i64,
    written: u64,
}

struct Depot {
    store: Mutex<Store>,
    folder: PathBuf,
    // One more each time an item is put, for those that wait for one.
    changed: watch::Sender<u64>,
}

type Shared = State<Arc<Depot>>;

fn refuse(status: StatusCode) -> Response {
    (status, Json(json!({"error": status.canonical_reason().unwrap_or("")}))).into_response()
}

fn valid_id(id: &str) -> bool {
    (1..=64).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// The name of the file of a blob: the hex of its id's bytes, since macOS and Windows take `a`
/// and `A` for one name.
fn file_of(depot: &Depot, id: &str) -> PathBuf {
    depot.folder.join(hex::encode(id))
}

/// The first value of `name` in the query, decoded; `None` without one.
fn query(raw: &Option<String>, name: &str) -> Option<String> {
    form_urlencoded::parse(raw.as_deref().unwrap_or("").as_bytes()).find(|(key, _)| key == name).map(|(_, value)| value.into_owned())
}

/// A number of the query: `missing` without one, -1 for a text that is not 1 to 18 digits.
fn number(raw: &Option<String>, name: &str, missing: i64) -> i64 {
    match query(raw, name) {
        None => missing,
        Some(text) if (1..=18).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit()) => text.parse().unwrap(),
        Some(_) => -1,
    }
}

async fn count(State(depot): Shared, request: Request, next: Next) -> Response {
    depot.store.lock().unwrap().requests += 1;
    let mut pending = Pending { depot: depot.clone(), answered: false };
    let answer = next.run(request).await;
    pending.answered = true;
    answer
}

// Counts the request aborted when it is dropped before its handler gave an answer.
struct Pending {
    depot: Arc<Depot>,
    answered: bool,
}

impl Drop for Pending {
    fn drop(&mut self) {
        if !self.answered
            && let Ok(mut store) = self.depot.store.lock()
        {
            store.aborted += 1;
        }
    }
}

async fn put_item(State(depot): Shared, Path(id): Path<String>, body: Bytes) -> Response {
    if !valid_id(&id) {
        return refuse(StatusCode::BAD_REQUEST);
    }
    let Ok(ItemIn { name: Some(name), count: Some(count), tags: Some(tags) }) = serde_json::from_slice::<ItemIn>(&body) else {
        return refuse(StatusCode::BAD_REQUEST);
    };
    if name.is_empty() || name.len() > 200 || tags.len() > 16 {
        return refuse(StatusCode::BAD_REQUEST);
    }
    let mut store = depot.store.lock().unwrap();
    let mut item = Stored { id: id.clone(), name, count, tags, version: 1 };
    let mut status = StatusCode::CREATED;
    if let Some(old) = store.items.get(&id) {
        item.version = old.version + 1;
        status = StatusCode::OK;
    }
    store.items.insert(id, item.clone());
    depot.changed.send_modify(|n| *n += 1);
    (status, Json(item)).into_response()
}

async fn get_item(State(depot): Shared, Path(id): Path<String>) -> Response {
    if !valid_id(&id) {
        return refuse(StatusCode::BAD_REQUEST);
    }
    match depot.store.lock().unwrap().items.get(&id) {
        Some(item) => Json(item.clone()).into_response(),
        None => refuse(StatusCode::NOT_FOUND),
    }
}

async fn delete_item(State(depot): Shared, Path(id): Path<String>) -> Response {
    if !valid_id(&id) {
        return refuse(StatusCode::BAD_REQUEST);
    }
    match depot.store.lock().unwrap().items.remove(&id) {
        Some(_) => StatusCode::NO_CONTENT.into_response(),
        None => refuse(StatusCode::NOT_FOUND),
    }
}

async fn list(State(depot): Shared, RawQuery(raw): RawQuery) -> Response {
    let prefix = query(&raw, "prefix").unwrap_or_default();
    let (page, size) = (number(&raw, "page", 0), number(&raw, "size", 20));
    if page < 0 || !(1..=100).contains(&size) {
        return refuse(StatusCode::BAD_REQUEST);
    }
    let store = depot.store.lock().unwrap();
    let mut ids: Vec<&String> = store.items.keys().filter(|id| id.starts_with(&prefix)).collect();
    ids.sort();
    let chosen: Vec<&Stored> = ids.iter().skip((page * size) as usize).take(size as usize).map(|id| &store.items[*id]).collect();
    Json(json!({"total": ids.len(), "items": chosen})).into_response()
}

async fn put_blob(State(depot): Shared, Path(id): Path<String>, body: Body) -> Response {
    if !valid_id(&id) {
        return refuse(StatusCode::BAD_REQUEST);
    }
    let number = {
        let mut store = depot.store.lock().unwrap();
        store.written += 1;
        store.written
    };
    let part = depot.folder.join(format!("{}.{number}.part", hex::encode(&id)));
    let Ok(mut file) = tokio::fs::File::create(&part).await else {
        return refuse(StatusCode::INTERNAL_SERVER_ERROR);
    };
    let mut hash = Sha256::new();
    let mut size = 0u64;
    let mut body = Limited::new(body, BLOB_LIMIT);
    let failed = loop {
        match body.frame().await {
            None => break None,
            Some(Ok(frame)) => {
                if let Ok(data) = frame.into_data() {
                    hash.update(&data);
                    size += data.len() as u64;
                    if file.write_all(&data).await.is_err() {
                        break Some(StatusCode::INTERNAL_SERVER_ERROR);
                    }
                }
            }
            Some(Err(e)) if e.downcast_ref::<LengthLimitError>().is_some() => break Some(StatusCode::PAYLOAD_TOO_LARGE),
            Some(Err(_)) => break Some(StatusCode::BAD_REQUEST),
        }
    };
    if let Some(status) = failed.or(if file.shutdown().await.is_err() { Some(StatusCode::INTERNAL_SERVER_ERROR) } else { None }) {
        drop(file);
        let _ = tokio::fs::remove_file(&part).await;
        return refuse(status);
    }
    drop(file);
    if tokio::fs::rename(&part, file_of(&depot, &id)).await.is_err() {
        return refuse(StatusCode::INTERNAL_SERVER_ERROR);
    }
    let sum = hex::encode(hash.finalize());
    let old = depot.store.lock().unwrap().blobs.insert(id.clone(), Blob { size }).is_some();
    let status = if old { StatusCode::OK } else { StatusCode::CREATED };
    (status, Json(json!({"id": id, "size": size, "sha256": sum}))).into_response()
}

async fn get_blob(State(depot): Shared, Path(id): Path<String>) -> Response {
    if !valid_id(&id) {
        return refuse(StatusCode::BAD_REQUEST);
    }
    let Some(size) = depot.store.lock().unwrap().blobs.get(&id).map(|blob| blob.size) else {
        return refuse(StatusCode::NOT_FOUND);
    };
    let Ok(file) = tokio::fs::File::open(file_of(&depot, &id)).await else {
        return refuse(StatusCode::INTERNAL_SERVER_ERROR);
    };
    let headers = [(header::CONTENT_TYPE, "application/octet-stream".to_string()), (header::CONTENT_LENGTH, size.to_string())];
    (headers, Body::from_stream(ReaderStream::with_capacity(file, PIECE))).into_response()
}

async fn delete_blob(State(depot): Shared, Path(id): Path<String>) -> Response {
    if !valid_id(&id) {
        return refuse(StatusCode::BAD_REQUEST);
    }
    if depot.store.lock().unwrap().blobs.remove(&id).is_none() {
        return refuse(StatusCode::NOT_FOUND);
    }
    let _ = tokio::fs::remove_file(file_of(&depot, &id)).await;
    StatusCode::NO_CONTENT.into_response()
}

#[derive(Serialize)]
struct UploadedFile {
    field: String,
    #[serde(rename = "fileName")]
    file_name: Option<String>,
    size: u64,
    sha256: String,
}

async fn upload(mut parts: Multipart) -> Response {
    let mut fields: Vec<[String; 2]> = Vec::new();
    let mut files: Vec<UploadedFile> = Vec::new();
    loop {
        let mut part = match parts.next_field().await {
            Ok(Some(part)) => part,
            Ok(None) => break,
            Err(e) => return refuse(e.status()),
        };
        let name = part.name().unwrap_or("").to_string();
        let Some(file_name) = part.file_name().map(str::to_string) else {
            let mut value = Vec::new();
            loop {
                match part.chunk().await {
                    Ok(Some(chunk)) => value.extend_from_slice(&chunk),
                    Ok(None) => break,
                    Err(e) => return refuse(e.status()),
                }
                if value.len() > 4194304 {
                    return refuse(StatusCode::PAYLOAD_TOO_LARGE);
                }
            }
            let Ok(value) = String::from_utf8(value) else {
                return refuse(StatusCode::BAD_REQUEST);
            };
            fields.push([name, value]);
            continue;
        };
        let mut hash = Sha256::new();
        let mut size = 0u64;
        loop {
            match part.chunk().await {
                Ok(Some(chunk)) => {
                    hash.update(&chunk);
                    size += chunk.len() as u64;
                }
                Ok(None) => break,
                Err(e) => return refuse(e.status()),
            }
        }
        files.push(UploadedFile { field: name, file_name: safe_file_name(&file_name), size, sha256: hex::encode(hash.finalize()) });
    }
    Json(json!({"fields": fields, "files": files})).into_response()
}

async fn form(Form(pairs): Form<Vec<(String, String)>>) -> Response {
    let mut values: serde_json::Map<String, serde_json::Value> = serde_json::Map::new();
    for (name, value) in pairs {
        values.entry(name).or_insert_with(|| json!([])).as_array_mut().unwrap().push(json!(value));
    }
    Json(json!({"values": values})).into_response()
}

async fn generate(RawQuery(raw): RawQuery) -> Response {
    let (bytes, seed) = (number(&raw, "bytes", -1), number(&raw, "seed", -1));
    if bytes < 0 || bytes > BLOB_LIMIT as i64 || seed < 0 {
        return refuse(StatusCode::BAD_REQUEST);
    }
    let mut generator = Generator::new(seed as u64);
    let mut left = bytes as usize;
    let pieces = futures_util::stream::poll_fn(move |_| {
        if left == 0 {
            return std::task::Poll::Ready(None);
        }
        let take = left.min(PIECE);
        let mut buffer = vec![0u8; take];
        generator.fill(&mut buffer);
        left -= take;
        std::task::Poll::Ready(Some(Ok::<Bytes, std::io::Error>(Bytes::from(buffer))))
    });
    ([(header::CONTENT_TYPE, "application/octet-stream")], Body::from_stream(pieces)).into_response()
}

async fn slow(RawQuery(raw): RawQuery) -> Response {
    let ms = number(&raw, "ms", -1);
    if !(0..=60000).contains(&ms) {
        return refuse(StatusCode::BAD_REQUEST);
    }
    // A client that goes drops this future, and the sleep with it.
    tokio::time::sleep(Duration::from_millis(ms as u64)).await;
    Json(json!({"slept": ms})).into_response()
}

async fn wait(State(depot): Shared, RawQuery(raw): RawQuery) -> Response {
    let id = query(&raw, "id").unwrap_or_default();
    let ms = number(&raw, "ms", -1);
    if !valid_id(&id) || !(0..=60000).contains(&ms) {
        return refuse(StatusCode::BAD_REQUEST);
    }
    let mut changed = depot.changed.subscribe();
    let found = tokio::time::timeout(Duration::from_millis(ms as u64), async {
        loop {
            if let Some(item) = depot.store.lock().unwrap().items.get(&id) {
                return Some(item.clone());
            }
            if changed.changed().await.is_err() {
                return None;
            }
        }
    })
    .await;
    match found {
        Ok(Some(item)) => Json(item).into_response(),
        _ => StatusCode::NO_CONTENT.into_response(),
    }
}

async fn stats(State(depot): Shared) -> Response {
    let store = depot.store.lock().unwrap();
    // hyper keeps no limit of connections, so it refuses none.
    Json(json!({"requests": store.requests, "items": store.items.len(), "blobs": store.blobs.len(), "refused": 0, "aborted": store.aborted})).into_response()
}

async fn stopped() {
    let interrupt = tokio::signal::ctrl_c();
    #[cfg(unix)]
    {
        let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).expect("SIGTERM");
        tokio::select! {
            _ = interrupt => {}
            _ = term.recv() => {}
        }
    }
    #[cfg(not(unix))]
    let _ = interrupt.await;
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        eprintln!("usage: depot-server PORT DIR");
        std::process::exit(2);
    }
    let depot = Arc::new(Depot { store: Mutex::new(Store::default()), folder: PathBuf::from(&args[2]), changed: watch::channel(0).0 });
    let app = Router::new()
        .route("/items/{id}", put(put_item).get(get_item).delete(delete_item).layer(DefaultBodyLimit::max(ITEM_LIMIT)))
        .route("/items", get(list))
        .route("/blobs/{id}", put(put_blob).get(get_blob).delete(delete_blob))
        .route("/upload", post(upload).layer(DefaultBodyLimit::max(BLOB_LIMIT)))
        .route("/form", post(form).layer(DefaultBodyLimit::max(FORM_LIMIT)))
        .route("/gen", get(generate))
        .route("/slow", get(slow))
        .route("/wait", get(wait))
        .route("/stats", get(stats))
        .layer(middleware::from_fn_with_state(depot.clone(), count))
        .with_state(depot);
    let listener = match tokio::net::TcpListener::bind(format!("127.0.0.1:{}", args[1])).await {
        Ok(listener) => listener,
        Err(e) => {
            eprintln!("depot-server: {e}");
            std::process::exit(1);
        }
    };
    if let Err(e) = axum::serve(listener, app).with_graceful_shutdown(stopped()).await {
        eprintln!("depot-server: {e}");
        std::process::exit(1);
    }
}
