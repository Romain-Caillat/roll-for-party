//! The TV cookie and the live channel, end to end over a real socket.

mod common;

use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use common::{Duel, call, player, read_json, test_pool};
use futures_util::{SinkExt, StreamExt};
use rfp_back::state::{AppState, Games};
use rfp_shared::Erased;
use serde_json::{Value, json};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tower::ServiceExt;

#[tokio::test]
async fn a_paired_tv_reads_its_evening_and_is_never_a_player() {
    let pool = test_pool().await;
    let app = rfp_back::app::router(
        AppState::new(pool, Games::default().with(Erased(Duel)), None),
        &[],
        None,
    );
    let ana = player("Ana");
    let (_, body) = call(&app, "POST", "/api/evenings", Some(&ana), None).await;
    let code = body["data"]["code"].as_str().unwrap().to_string();

    let pair = Request::post("/api/tv/pair")
        .header("content-type", "application/json")
        .header("x-forwarded-proto", "https")
        .body(Body::from(json!({ "code": code }).to_string()))
        .unwrap();
    let response = app.clone().oneshot(pair).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let set_cookie = response.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .to_string();
    assert!(set_cookie.contains("HttpOnly"), "{set_cookie}");
    assert!(set_cookie.contains("Secure"), "{set_cookie}");
    let cookie = set_cookie.split(';').next().unwrap().to_string();

    let get = |uri: &str| {
        Request::get(uri)
            .header(header::COOKIE, &cookie)
            .body(Body::empty())
            .unwrap()
    };
    let response = app.clone().oneshot(get("/api/tv")).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = read_json(response).await;
    assert_eq!(body["data"]["evening"]["code"], code.as_str());
    assert!(body["data"]["current"].is_null());

    // The screen cookie is no identity: no profile, no playing.
    let response = app.clone().oneshot(get("/api/me")).await.unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

async fn next_json(
    ws: &mut tokio_tungstenite::WebSocketStream<
        tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
    >,
) -> Value {
    loop {
        let msg = tokio::time::timeout(Duration::from_secs(5), ws.next())
            .await
            .expect("a live message within 5 s")
            .expect("socket open")
            .expect("valid frame");
        if let Message::Text(text) = msg {
            return serde_json::from_str(&text).unwrap();
        }
    }
}

#[tokio::test]
async fn a_write_reaches_the_socket_following_its_topic() {
    let pool = test_pool().await;
    let state = AppState::new(pool.clone(), Games::default().with(Erased(Duel)), None);
    tokio::spawn(rfp_back::live::listen(pool, state.hub.clone()));
    let app = rfp_back::app::router(state, &[], None);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    // Give the Postgres listener time to LISTEN before the first write.
    tokio::time::sleep(Duration::from_millis(500)).await;

    let ana = player("Ana");
    let bob = player("Bob");
    let http = rfp_back::app::router(
        AppState::new(test_pool().await, Games::default().with(Erased(Duel)), None),
        &[],
        None,
    );
    let (_, body) = call(
        &http,
        "POST",
        "/api/sessions",
        Some(&ana),
        Some(json!({ "gameId": "duel" })),
    )
    .await;
    let code = body["data"]["code"].as_str().unwrap().to_string();

    // Anonymous sockets are refused.
    let anonymous = format!("ws://{addr}/api/live?topics=session:{code}");
    assert!(tokio_tungstenite::connect_async(&anonymous).await.is_err());

    let mut request = anonymous.into_client_request().unwrap();
    request
        .headers_mut()
        .insert("x-nb-user", ana.0.parse().unwrap());
    let (mut ws, _) = tokio_tungstenite::connect_async(request).await.unwrap();
    let ready = next_json(&mut ws).await;
    assert_eq!(ready["type"], "ready");
    let before = ready["versions"][format!("session:{code}")]
        .as_i64()
        .unwrap();

    // Bob joins through another server instance: the signal goes through Postgres.
    let (status, _) = call(
        &http,
        "POST",
        &format!("/api/sessions/{code}/join"),
        Some(&bob),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let changed = next_json(&mut ws).await;
    assert_eq!(changed["type"], "changed");
    assert_eq!(changed["topic"], format!("session:{code}"));
    assert!(changed["version"].as_i64().unwrap() > before);

    ws.send(Message::Text("ping".into())).await.unwrap();
    assert_eq!(next_json(&mut ws).await["type"], "pong");
}
