//! The rooms in Rust, on axum: what `../README.md` says every program of this folder does.
//!
//!     live PORT
//!
//! A room is a `broadcast` channel of `tokio`, as in `examples/chat` of axum: a message is kept once for all, and a
//! listener who falls more messages behind than the channel holds is told so, and is let go.

use axum::body::{Body, Bytes};
use axum::extract::{DefaultBodyLimit, Path, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::serve::ListenerExt;
use axum::Router;
use futures_util::stream;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::broadcast::{Sender, channel};

const ROOMS: usize = 64;
/// How many messages a listener may be behind.
const MOST_BEHIND: usize = 16;
const MOST_MESSAGE: usize = 65536;

type Rooms = Arc<Vec<Sender<Bytes>>>;

/// The event a message is sent as: a line of `data: ` for each of its lines.
fn event_of(message: &[u8]) -> Bytes {
    let mut event = Vec::with_capacity(message.len() + 16);
    for line in message.split(|&b| b == b'\n') {
        event.extend_from_slice(b"data: ");
        event.extend_from_slice(line);
        event.push(b'\n');
    }
    event.push(b'\n');
    event.into()
}

async fn listen(Path(room): Path<usize>, State(rooms): State<Rooms>) -> Response {
    let Some(room) = rooms.get(room) else { return StatusCode::NOT_FOUND.into_response() };
    let events = stream::try_unfold(room.subscribe(), |mut mine| async move {
        match mine.recv().await {
            Ok(event) => Ok(Some((event, mine))),
            Err(RecvError::Closed) => Ok(None),
            Err(RecvError::Lagged(behind)) => Err(format!("{behind} messages behind")),
        }
    });
    ([(CONTENT_TYPE, "text/event-stream"), (CACHE_CONTROL, "no-cache")], Body::from_stream(events)).into_response()
}

async fn say(Path(room): Path<usize>, State(rooms): State<Rooms>, message: Bytes) -> StatusCode {
    let Some(room) = rooms.get(room) else { return StatusCode::NOT_FOUND };
    // An error tells that nobody listens.
    let _ = room.send(event_of(&message));
    StatusCode::NO_CONTENT
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (Some(port), 2) = (args.get(1).and_then(|p| p.parse::<u16>().ok()), args.len()) else {
        eprintln!("usage: live PORT");
        std::process::exit(2);
    };
    let rooms: Rooms = Arc::new((0..ROOMS).map(|_| channel(MOST_BEHIND).0).collect());
    let app = Router::new().route("/rooms/{room}", get(listen).post(say)).layer(DefaultBodyLimit::max(MOST_MESSAGE)).with_state(rooms);
    let listener = match TcpListener::bind(("0.0.0.0", port)).await {
        Ok(listener) => listener,
        Err(e) => {
            eprintln!("live: {e}");
            std::process::exit(1);
        }
    };
    let served = axum::serve(listener.tap_io(|stream| drop(stream.set_nodelay(true))), app).await;
    eprintln!("live: {served:?}");
    std::process::exit(1);
}
