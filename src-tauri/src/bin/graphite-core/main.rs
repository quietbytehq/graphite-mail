// Windows release builds run without a console window: graphite-core is a background service that QuietByte Office
// starts at sign-in. Debug builds keep the console for development. Messages to stderr go nowhere then.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod auth;
mod dialogs;
mod dispatch;
#[cfg(test)]
mod tests;

use std::convert::Infallible;
use std::env::{self, VarError};
use std::net::{Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};

use anyhow::Context;
use axum::extract::rejection::JsonRejection;
use axum::extract::{DefaultBodyLimit, State};
use axum::http::StatusCode;
use axum::middleware;
use axum::response::sse::{Event as SseEvent, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures::{Stream, stream};
use o365mail_lib::commands;
use o365mail_lib::host::{Event, HeadlessHost};
use serde::Serialize;
use serde_json::json;
use tokio::net::TcpListener;
use tokio::sync::broadcast::{self, error::RecvError};
use tower_http::services::ServeDir;

use auth::Auth;

#[derive(Clone)]
struct AppState {
    auth: Auth,
    host: HeadlessHost,
    events: broadcast::Sender<WireEvent>,
}

impl AppState {
    fn new(auth: Auth) -> Self {
        let (events, _) = broadcast::channel(128);
        let publisher = events.clone();
        let host = HeadlessHost::new(move |event| match WireEvent::encode(event) {
            Ok(event) => {
                let _ = publisher.send(event);
            }
            Err(error) => eprintln!("[graphite-core] could not encode event: {error}"),
        });
        Self { auth, host, events }
    }
}

#[derive(Clone)]
struct WireEvent {
    name: &'static str,
    data: String,
}

impl WireEvent {
    fn encode(event: Event) -> serde_json::Result<Self> {
        match event {
            Event::SyncFinished(result) => Self::new("sync-finished", result),
            Event::MigrationProgress(progress) => Self::new("migration-progress", progress),
            Event::Mailto(address) => Self::new("mailto", address),
            Event::LinkFailed(url) => Self::new("link-failed", url),
        }
    }

    fn new(name: &'static str, payload: impl Serialize) -> serde_json::Result<Self> {
        Ok(Self {
            name,
            data: serde_json::to_string(&payload)?,
        })
    }
}

#[derive(Debug)]
struct ApiError(StatusCode, String);

impl ApiError {
    fn bad_request(message: impl Into<String>) -> Self {
        Self(StatusCode::BAD_REQUEST, message.into())
    }

    fn internal(error: impl std::fmt::Display) -> Self {
        eprintln!("[graphite-core] {error}");
        Self(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Internal server error".into(),
        )
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(json!({ "error": self.1 }))).into_response()
    }
}

type ApiResult<T> = Result<T, ApiError>;

fn json_body<T>(body: Result<Json<T>, JsonRejection>) -> ApiResult<T> {
    body.map(|Json(value)| value)
        .map_err(|error| ApiError::bad_request(error.body_text()))
}

async fn health() -> Json<serde_json::Value> {
    Json(json!({ "ok": true, "version": env!("CARGO_PKG_VERSION") }))
}

async fn events(
    State(state): State<AppState>,
) -> Sse<impl Stream<Item = Result<SseEvent, Infallible>>> {
    let stream = stream::unfold(state.events.subscribe(), |mut receiver| async move {
        loop {
            match receiver.recv().await {
                Ok(event) => {
                    let event = SseEvent::default().event(event.name).data(event.data);
                    return Some((Ok(event), receiver));
                }
                Err(RecvError::Lagged(_)) => continue,
                Err(RecvError::Closed) => return None,
            }
        }
    });
    Sse::new(stream).keep_alive(KeepAlive::default())
}

fn app(state: AppState, dist: &Path) -> Router {
    let authenticated = Router::new()
        .route("/cmd/{name}", post(dispatch::command))
        .route("/dialog/open", post(dialogs::open))
        .route("/dialog/save", post(dialogs::save))
        .route("/events", get(events))
        // Commands can contain full message or draft bodies, as they do over Tauri IPC.
        .layer(DefaultBodyLimit::disable())
        .route_layer(middleware::from_fn_with_state(
            state.auth.clone(),
            auth::require_token,
        ));

    Router::new()
        .merge(authenticated)
        .route("/health", get(health))
        .route("/token-bootstrap", get(auth::bootstrap))
        .fallback_service(ServeDir::new(dist))
        .with_state(state)
}

fn listen_port() -> anyhow::Result<u16> {
    match env::var("GRAPHITE_CORE_PORT") {
        Ok(value) => value
            .parse()
            .context("GRAPHITE_CORE_PORT must be a TCP port number"),
        Err(VarError::NotPresent) => Ok(47610),
        Err(error) => Err(error).context("cannot read GRAPHITE_CORE_PORT"),
    }
}

fn ui_dist() -> PathBuf {
    let local_dist = PathBuf::from("dist");
    if local_dist.is_dir() {
        local_dist
    } else {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../dist")
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, listen_port()?))
        .await
        .context("cannot bind graphite-core to loopback")?;
    let addr = listener.local_addr()?;
    let state = AppState::new(Auth::create(addr.port())?);
    commands::prepare_opened_attachments();
    tokio::spawn(commands::run_background_sync(state.host.clone()));

    eprintln!("[graphite-core] listening at http://{addr}");
    axum::serve(
        listener,
        app(state, &ui_dist()).into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .context("graphite-core HTTP server failed")
}
