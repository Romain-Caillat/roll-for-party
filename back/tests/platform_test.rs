//! The platform end to end over HTTP: accounts, sessions, evenings, TV.

mod common;

use axum::http::StatusCode;
use common::{app, call, player};
use serde_json::json;

#[tokio::test]
async fn no_identity_is_refused() {
    let app = app().await;
    let (status, body) = call(&app, "GET", "/api/me", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["error"]["code"], "UNAUTHENTICATED");
}

#[tokio::test]
async fn first_visit_creates_the_account_with_the_netbird_name() {
    let app = app().await;
    let ana = player("Ana");
    let (status, body) = call(&app, "GET", "/api/me", Some(&ana), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["displayName"], "Ana");

    let (status, body) = call(
        &app,
        "PATCH",
        "/api/me",
        Some(&ana),
        Some(json!({ "displayName": " Anouk " })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["displayName"], "Anouk");
    // A later visit keeps the chosen name, even though NetBird still says Ana.
    let (_, body) = call(&app, "GET", "/api/me", Some(&ana), None).await;
    assert_eq!(body["data"]["displayName"], "Anouk");

    let (status, body) = call(
        &app,
        "PATCH",
        "/api/me",
        Some(&ana),
        Some(json!({ "displayName": "  " })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "invalidDisplayName");
}

#[tokio::test]
async fn a_standalone_session_is_joined_started_played_and_rematched() {
    let app = app().await;
    let (ana, bob, cyd) = (player("Ana"), player("Bob"), player("Cyd"));

    let (status, body) = call(
        &app,
        "POST",
        "/api/sessions",
        Some(&ana),
        Some(json!({ "gameId": "duel" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let code = body["data"]["code"].as_str().unwrap().to_string();
    assert_eq!(code.len(), 4);
    assert_eq!(body["data"]["you"]["host"], true);

    // Too few players: refused.
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/sessions/{code}/start"),
        Some(&ana),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "notEnoughPlayers");

    // Bob joins through the shared join box.
    let (status, body) = call(
        &app,
        "POST",
        "/api/join",
        Some(&bob),
        Some(json!({ "code": code.to_lowercase() })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["kind"], "session");

    // Only the host starts.
    let (status, _) = call(
        &app,
        "POST",
        &format!("/api/sessions/{code}/start"),
        Some(&bob),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/sessions/{code}/start"),
        Some(&ana),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["status"], "playing");
    assert_eq!(body["data"]["game"]["mySecret"], 0);

    // Cyd arrives late: watches, sees no secret, cannot play.
    let (_, body) = call(
        &app,
        "POST",
        &format!("/api/sessions/{code}/join"),
        Some(&cyd),
        None,
    )
    .await;
    assert_eq!(body["data"]["you"]["seated"], false);
    assert!(body["data"]["game"]["mySecret"].is_null());
    let (status, _) = call(
        &app,
        "POST",
        &format!("/api/sessions/{code}/actions"),
        Some(&cyd),
        Some(json!({ "win": true })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // A refused move leaves the game as it was.
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/sessions/{code}/actions"),
        Some(&bob),
        Some(json!({ "fail": true })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "nope");

    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/sessions/{code}/actions"),
        Some(&bob),
        Some(json!({ "win": true })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["status"], "ended");
    assert_eq!(body["data"]["result"]["ranking"][0][0]["name"], "Bob");

    // Rematch: same players, a new code, already playing; asking twice gives the same code.
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/sessions/{code}/rematch"),
        Some(&ana),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let next = body["data"]["code"].as_str().unwrap().to_string();
    let (_, again) = call(
        &app,
        "POST",
        &format!("/api/sessions/{code}/rematch"),
        Some(&bob),
        None,
    )
    .await;
    assert_eq!(again["data"]["code"], next);
    let (_, body) = call(
        &app,
        "GET",
        &format!("/api/sessions/{next}"),
        Some(&bob),
        None,
    )
    .await;
    assert_eq!(body["data"]["status"], "playing");
    assert_eq!(body["data"]["players"].as_array().unwrap().len(), 2);

    // Bob's profile counts the win and the best score.
    let (_, body) = call(&app, "GET", "/api/me/profile", Some(&bob), None).await;
    let duel = &body["data"]["games"][0];
    assert_eq!(duel["gameId"], "duel");
    assert_eq!(duel["played"], 1);
    assert_eq!(duel["won"], 1);
    assert_eq!(duel["bestScore"], 10);
}

#[tokio::test]
async fn an_evening_pulls_players_in_and_ranks_them() {
    let app = app().await;
    let (ana, bob, cyd, dan, eve) = (
        player("Ana"),
        player("Bob"),
        player("Cyd"),
        player("Dan"),
        player("Eve"),
    );

    let (_, body) = call(&app, "POST", "/api/evenings", Some(&ana), None).await;
    let code = body["data"]["code"].as_str().unwrap().to_string();
    let (_, body) = call(&app, "GET", "/api/me", Some(&ana), None).await;
    assert_eq!(body["data"]["currentEvening"], code.as_str());
    for p in [&bob, &cyd, &dan, &eve] {
        let (status, body) = call(
            &app,
            "POST",
            "/api/join",
            Some(p),
            Some(json!({ "code": code })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["data"]["kind"], "evening");
    }

    // Five present, the duel takes four: the host must pick.
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/evenings/{code}/games"),
        Some(&ana),
        Some(json!({ "gameId": "duel" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "pickPlayers");
    // Only the host launches.
    let (status, _) = call(
        &app,
        "POST",
        &format!("/api/evenings/{code}/games"),
        Some(&bob),
        Some(json!({ "gameId": "duel" })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let id = |who: &(String, String), app: axum::Router| {
        let who = who.clone();
        async move { call(&app, "GET", "/api/me", Some(&who), None).await.1["data"]["id"].clone() }
    };
    let (ana_id, bob_id) = (id(&ana, app.clone()).await, id(&bob, app.clone()).await);
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/evenings/{code}/games"),
        Some(&ana),
        Some(json!({ "gameId": "duel", "players": [ana_id, bob_id] })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let game1 = body["data"]["code"].as_str().unwrap().to_string();

    // Everyone sees the current game; Cyd watches it.
    let (_, body) = call(
        &app,
        "GET",
        &format!("/api/evenings/{code}"),
        Some(&cyd),
        None,
    )
    .await;
    assert_eq!(body["data"]["current"]["code"], game1);
    assert_eq!(body["data"]["current"]["status"], "playing");
    // No second game while one is playing.
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/evenings/{code}/games"),
        Some(&ana),
        Some(json!({ "gameId": "duel", "players": [ana_id, bob_id] })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "gamePlaying");

    // The TV pairs with the code and sees the game.
    let (status, _) = call(
        &app,
        "POST",
        "/api/tv/pair",
        None,
        Some(json!({ "code": code })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    call(
        &app,
        "POST",
        &format!("/api/sessions/{game1}/actions"),
        Some(&bob),
        Some(json!({ "win": true })),
    )
    .await;

    // Two-player game: Bob 2 points, Ana 1, the watchers nothing.
    let (_, body) = call(
        &app,
        "GET",
        &format!("/api/evenings/{code}"),
        Some(&cyd),
        None,
    )
    .await;
    let members = body["data"]["members"].as_array().unwrap();
    let pts = |name: &str| {
        members.iter().find(|m| m["name"] == name).unwrap()["points"]
            .as_i64()
            .unwrap()
    };
    assert_eq!(pts("Bob"), 2);
    assert_eq!(pts("Ana"), 1);
    assert_eq!(pts("Cyd"), 0);

    // The host leaves: the next member present takes over and ends the evening.
    call(
        &app,
        "POST",
        &format!("/api/evenings/{code}/leave"),
        Some(&ana),
        None,
    )
    .await;
    let (_, body) = call(
        &app,
        "GET",
        &format!("/api/evenings/{code}"),
        Some(&bob),
        None,
    )
    .await;
    assert_eq!(body["data"]["you"]["host"], true);
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/evenings/{code}/end"),
        Some(&bob),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["winners"], json!([bob_id]));

    // The evening shows in Bob's history as won.
    let (_, body) = call(&app, "GET", "/api/me/profile", Some(&bob), None).await;
    assert_eq!(body["data"]["eveningsWon"], 1);
    assert_eq!(body["data"]["evenings"][0]["winners"], json!(["Bob"]));

    // An ended evening cannot be joined.
    let (status, _) = call(
        &app,
        "POST",
        &format!("/api/evenings/{code}/join"),
        Some(&eve),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn the_tv_needs_a_valid_pairing_and_never_plays() {
    let app = app().await;
    let (status, _) = call(&app, "GET", "/api/tv", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, body) = call(
        &app,
        "POST",
        "/api/tv/pair",
        None,
        Some(json!({ "code": "ZZZZ" })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "eveningNotFound");
}
