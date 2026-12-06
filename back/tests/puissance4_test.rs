//! Puissance 4 through the real registry: an evening game counts.

mod common;

use axum::http::StatusCode;
use common::{call, player, test_pool};
use rfp_back::state::AppState;
use serde_json::{Value, json};

async fn id(app: &axum::Router, who: &(String, String)) -> String {
    let (_, body) = call(app, "GET", "/api/me", Some(who), None).await;
    body["data"]["id"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn a_puissance4_game_in_an_evening_scores_its_winner() {
    let app = rfp_back::app::router(
        AppState::new(test_pool().await, rfp_back::games::registry(), None),
        &[],
        None,
    );
    let (ana, bob, cyd) = (player("Ana"), player("Bob"), player("Cyd"));
    let (_, body) = call(&app, "GET", "/api/games", Some(&ana), None).await;
    assert_eq!(body["data"][0]["id"], "puissance4");
    assert_eq!(body["data"][0]["lobbyLayer"], "puissance4");

    let (_, body) = call(&app, "POST", "/api/evenings", Some(&ana), None).await;
    let evening = body["data"]["code"].as_str().unwrap().to_string();
    for p in [&bob, &cyd] {
        call(
            &app,
            "POST",
            "/api/join",
            Some(p),
            Some(json!({ "code": evening })),
        )
        .await;
    }
    let (ana_id, bob_id) = (id(&app, &ana).await, id(&app, &bob).await);

    // Three present, two seats: the host must pick.
    let launch_uri = format!("/api/evenings/{evening}/games");
    let launch = |players: Value| json!({ "gameId": "puissance4", "settings": { "rounds": 1 }, "players": players });
    let (status, body) = call(
        &app,
        "POST",
        &launch_uri,
        Some(&ana),
        Some(launch(Value::Null)),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "pickPlayers");
    let (status, body) = call(
        &app,
        "POST",
        &launch_uri,
        Some(&ana),
        Some(launch(json!([ana_id, bob_id]))),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let game = body["data"]["code"].as_str().unwrap().to_string();

    // Cyd watches: no seat, no secrets to hide, but no move either.
    let (_, body) = call(
        &app,
        "GET",
        &format!("/api/sessions/{game}"),
        Some(&cyd),
        None,
    )
    .await;
    assert!(body["data"]["game"]["you"].is_null());

    // Whoever starts stacks column 0, the other answers in column 1.
    let mut column = 0;
    let winner_id = loop {
        let (_, body) = call(
            &app,
            "GET",
            &format!("/api/sessions/{game}"),
            Some(&ana),
            None,
        )
        .await;
        let view = &body["data"]["game"];
        if view["finished"] == true {
            let line = &view["winLine"][0];
            let seat = view["board"][line[0].as_u64().unwrap() as usize]
                [line[1].as_u64().unwrap() as usize]
                .as_u64()
                .unwrap() as usize;
            break view["players"][seat].as_str().unwrap().to_string();
        }
        let mover = if view["players"][view["turn"].as_u64().unwrap() as usize] == ana_id.as_str() {
            &ana
        } else {
            &bob
        };
        let (status, _) = call(
            &app,
            "POST",
            &format!("/api/sessions/{game}/actions"),
            Some(mover),
            Some(json!({ "type": "drop", "column": column })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        column = 1 - column;
    };

    let (_, body) = call(
        &app,
        "GET",
        &format!("/api/evenings/{evening}"),
        Some(&cyd),
        None,
    )
    .await;
    let members = body["data"]["members"].as_array().unwrap();
    let points = |who: &str| {
        members.iter().find(|m| m["id"] == who).unwrap()["points"]
            .as_i64()
            .unwrap()
    };
    let loser_id = if winner_id == ana_id {
        &bob_id
    } else {
        &ana_id
    };
    assert_eq!(points(&winner_id), 2);
    assert_eq!(points(loser_id), 1);
    assert_eq!(body["data"]["games"][0]["gameId"], "puissance4");
}
