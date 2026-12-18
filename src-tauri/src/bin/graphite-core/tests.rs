use std::time::Duration;

use axum::body::{Body, to_bytes};
use axum::extract::ConnectInfo;
use axum::http::{Method, Request, header};
use futures::StreamExt;
use o365mail_lib::host::{Host, Progress, SyncReport};
use serde_json::Value;
use tower::ServiceExt;

use super::*;

const TOKEN: &str = "test-token";
const HOST: &str = "127.0.0.1:47610";

fn setup() -> (AppState, Router, tempfile::TempDir) {
    let state = AppState::new(Auth::new(47610, TOKEN.into()));
    let dist = tempfile::tempdir().unwrap();
    let router = app(state.clone(), dist.path());
    (state, router, dist)
}

fn command_request(name: &str, credentials: Option<(&str, &str)>, body: &str) -> Request<Body> {
    let mut request = Request::builder()
        .method(Method::POST)
        .uri(format!("/cmd/{name}"))
        .header(header::CONTENT_TYPE, "application/json");
    if let Some((header, value)) = credentials {
        request = request.header(header, value);
    }
    request.body(Body::from(body.to_owned())).unwrap()
}

async fn response_json(response: Response) -> Value {
    let bytes = to_bytes(response.into_body(), 4096).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn header_and_cookie_each_authenticate_commands() {
    let (_, router, _) = setup();
    for credentials in [
        ("x-graphite-token", TOKEN),
        (
            "cookie",
            "unrelated=abc; graphite_token=test-token; another=def",
        ),
    ] {
        let request = command_request("app_ready", Some(credentials), "{}");
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response_json(response).await, Value::Null);
    }
}

#[tokio::test]
async fn protected_endpoints_reject_missing_and_invalid_credentials() {
    let (_, router, _) = setup();
    for (method, path) in [
        (Method::POST, "/cmd/app_ready"),
        (Method::POST, "/dialog/open"),
        (Method::POST, "/dialog/save"),
        (Method::GET, "/events"),
        (
            Method::GET,
            "/events?token=test-token&graphite_token=test-token",
        ),
    ] {
        let response = router
            .clone()
            .oneshot(
                Request::builder()
                    .method(method)
                    .uri(path)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{path}");
    }
    for credentials in [
        ("x-graphite-token", "wrong"),
        ("cookie", "wrong_name=test-token"),
    ] {
        let request = command_request("app_ready", Some(credentials), "{}");
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
}

#[tokio::test]
async fn backend_errors_and_invalid_arguments_use_json_error_format() {
    let (_, router, _) = setup();
    let credential = Some(("x-graphite-token", TOKEN));
    let request = command_request("open_link", credential, r#"{"url":"invalid"}"#);
    let response = router.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        response_json(response).await,
        json!({"error":"That isn't a valid web address."})
    );

    let request = command_request(
        "list_messages",
        credential,
        r#"{"folder_id":"a","offset":0,"limit":50}"#,
    );
    let response = router.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = response_json(response).await;
    assert!(body["error"].as_str().unwrap().contains("`folderId`"));

    let request = command_request("app_ready", credential, "not JSON");
    let response = router.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert!(response_json(response).await["error"].is_string());
}

fn bootstrap_request(host: Option<&str>, origin: Option<&str>, peer: &str) -> Request<Body> {
    let mut request = Request::builder()
        .uri("/token-bootstrap")
        .extension(ConnectInfo(peer.parse::<SocketAddr>().unwrap()));
    if let Some(host) = host {
        request = request.header(header::HOST, host);
    }
    if let Some(origin) = origin {
        request = request.header(header::ORIGIN, origin);
    }
    request.body(Body::empty()).unwrap()
}

#[tokio::test]
async fn bootstrap_checks_loopback_host_port_and_optional_origin() {
    let (_, router, _) = setup();
    for (host, origin, peer) in [
        (None, None, "127.0.0.1:12345"),
        (Some("elsewhere.example:47610"), None, "127.0.0.1:12345"),
        (Some("127.0.0.1:47611"), None, "127.0.0.1:12345"),
        (
            Some(HOST),
            Some("http://elsewhere.example"),
            "127.0.0.1:12345",
        ),
        (
            Some(HOST),
            Some("http://127.0.0.1:47611"),
            "127.0.0.1:12345",
        ),
        (Some(HOST), None, "192.0.2.1:12345"),
        (Some(HOST), None, "127.0.0.2:12345"),
    ] {
        let response = router
            .clone()
            .oneshot(bootstrap_request(host, origin, peer))
            .await
            .unwrap();
        assert_eq!(
            response.status(),
            StatusCode::FORBIDDEN,
            "{host:?} {origin:?} {peer}"
        );
        assert!(!response.headers().contains_key(header::SET_COOKIE));
    }
    for origin in [None, Some("http://127.0.0.1:47610")] {
        let response = router
            .clone()
            .oneshot(bootstrap_request(Some(HOST), origin, "127.0.0.1:12345"))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        assert_eq!(
            response.headers()[header::SET_COOKIE],
            "graphite_token=test-token; HttpOnly; SameSite=Strict; Path=/",
        );
        assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
    }
}

#[tokio::test]
async fn sse_delivers_named_json_events_from_the_headless_host() {
    let (state, router, _) = setup();
    let response = router
        .oneshot(
            Request::builder()
                .uri("/events")
                .header(header::COOKIE, "graphite_token=test-token")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers()[header::CONTENT_TYPE],
        "text/event-stream"
    );

    state
        .host
        .emit(Event::Mailto("contact@example.test".into()));
    state
        .host
        .emit(Event::LinkFailed("https://example.test/".into()));
    let progress = Progress {
        phase: 2,
        label: "Copying".into(),
        done: 1,
        total: 2,
    };
    let progress_json = json!(&progress);
    state.host.emit(Event::MigrationProgress(progress));
    let sync_result = Ok(SyncReport::default());
    state.host.sync_now_finished(&sync_result);
    state.host.sync_now_finished(&Err("Offline".into()));

    let mut stream = response.into_body().into_data_stream();
    for (name, payload) in [
        ("mailto", json!("contact@example.test")),
        ("link-failed", json!("https://example.test/")),
        ("migration-progress", progress_json),
        ("sync-finished", json!(&sync_result)),
        ("sync-finished", json!({"Err":"Offline"})),
    ] {
        let bytes = tokio::time::timeout(Duration::from_secs(2), stream.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        let frame = std::str::from_utf8(&bytes).unwrap();
        let data = frame
            .strip_prefix(&format!("event: {name}\ndata: "))
            .and_then(|frame| frame.strip_suffix("\n\n"))
            .unwrap();
        assert_eq!(serde_json::from_str::<Value>(data).unwrap(), payload);
    }
}

#[tokio::test]
async fn health_and_built_ui_are_public() {
    let (_, router, dist) = setup();
    std::fs::write(dist.path().join("index.html"), "<h1>Graphite Mail</h1>").unwrap();
    let response = router
        .clone()
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response_json(response).await,
        json!({"ok":true,"version":env!("CARGO_PKG_VERSION")})
    );

    let response = router
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        to_bytes(response.into_body(), 4096).await.unwrap(),
        "<h1>Graphite Mail</h1>"
    );
}
