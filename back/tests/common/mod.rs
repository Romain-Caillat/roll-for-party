//! Shared helpers for integration tests.
//!
//! Cargo treats files directly under `tests/` as standalone test binaries,
//! so common helpers live in `tests/common/mod.rs`. Each test file that
//! needs them includes this module with `mod common;`.

#![allow(dead_code)]

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use rfp_back::state::{AppState, Games};
use rfp_shared::{Erased, GameError, GameInfo, Outcome, PlayerId, ScoreOrder, TypedGame, Viewer};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

/// Cap on a response body read in tests: every response here is a
/// small JSON envelope.
pub const MAX_TEST_BODY: usize = 1024 * 1024;

/// Connect to the **test** database and apply the migrations.
///
/// Integration tests never touch the dev database: they read
/// `TEST_DATABASE_URL` (a separate `rfp_test` database in the dev
/// Postgres container, see `docker-compose.dev.yml`). A missing variable
/// fails the test loudly rather than skipping it: a skipped suite reads
/// as green and hides that nothing ran.
pub async fn test_pool() -> PgPool {
    let url = std::env::var("TEST_DATABASE_URL").expect(
        "TEST_DATABASE_URL must be set to run integration tests \
         (copy .env.example to .env, then `bun run db:start`)",
    );
    if std::env::var("DATABASE_URL").is_ok_and(|dev| dev == url) {
        panic!("TEST_DATABASE_URL equals DATABASE_URL: tests would write to the dev database");
    }
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(4)
        .connect(&url)
        .await
        .expect("connect to the test database");
    rfp_back::db::migrate(&pool)
        .await
        .expect("apply migrations to the test database");
    pool
}

/// A minimal game for platform tests: 2 to 4 players, whoever sends
/// `{"win": true}` ranks first, the others tie second. Sending
/// `{"pass": true}` does nothing; `{"fail": true}` is refused.
pub struct Duel;

#[derive(Serialize, Deserialize)]
pub struct DuelState {
    players: Vec<PlayerId>,
    winner: Option<PlayerId>,
    secret: Vec<u32>,
}

#[derive(Deserialize)]
pub struct DuelAction {
    #[serde(default)]
    win: bool,
    #[serde(default)]
    fail: bool,
}

impl TypedGame for Duel {
    type Settings = Value;
    type State = DuelState;
    type Action = DuelAction;

    fn info(&self) -> GameInfo {
        GameInfo {
            id: "duel",
            min_players: 2,
            max_players: 4,
            lobby_layer: None,
            score_order: Some(ScoreOrder::HigherIsBetter),
        }
    }

    fn start(&self, _: Value, players: &[PlayerId], _: u64) -> Result<DuelState, GameError> {
        Ok(DuelState {
            players: players.to_vec(),
            winner: None,
            secret: (0..players.len() as u32).collect(),
        })
    }

    fn act(&self, s: &mut DuelState, p: PlayerId, a: DuelAction, _: i64) -> Result<(), GameError> {
        if a.fail {
            return Err(GameError::new("nope"));
        }
        if a.win {
            s.winner = Some(p);
        }
        Ok(())
    }

    fn player_view(&self, s: &DuelState, viewer: Viewer) -> Value {
        let mine = match viewer {
            Viewer::Player(p) => s.players.iter().position(|x| *x == p).map(|i| s.secret[i]),
            Viewer::Spectator => None,
        };
        json!({ "players": s.players.len(), "mySecret": mine })
    }

    fn tv_view(&self, s: &DuelState) -> Value {
        json!({ "players": s.players.len() })
    }

    fn outcome(&self, s: &DuelState) -> Option<Outcome> {
        let winner = s.winner?;
        let rest: Vec<PlayerId> = s.players.iter().copied().filter(|p| *p != winner).collect();
        let mut out = Outcome {
            ranking: vec![vec![winner]],
            ..Outcome::default()
        };
        if !rest.is_empty() {
            out.ranking.push(rest);
        }
        out.scores.insert(winner, 10);
        Some(out)
    }
}

pub async fn app() -> Router {
    let pool = test_pool().await;
    let state = AppState::new(pool, Games::default().with(Erased(Duel)), None);
    rfp_back::app::router(state, &[], None)
}

/// A fresh player identity, unique per test run.
pub fn player(name: &str) -> (String, String) {
    (
        format!("{}-{}@test.local", name.to_lowercase(), Uuid::new_v4()),
        name.to_string(),
    )
}

/// One request as `who` (or anonymous), returning the status and JSON body.
pub async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    who: Option<&(String, String)>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some((email, name)) = who {
        req = req.header("x-nb-user", email).header("x-nb-name", name);
    }
    let req = match body {
        Some(b) => req
            .header("content-type", "application/json")
            .body(Body::from(b.to_string()))
            .unwrap(),
        None => req.body(Body::empty()).unwrap(),
    };
    let response = app.clone().oneshot(req).await.unwrap();
    let status = response.status();
    (status, read_json(response).await)
}

/// Consume an axum response body and decode it as JSON (null when empty).
pub async fn read_json(response: axum::response::Response) -> Value {
    let body = axum::body::to_bytes(response.into_body(), MAX_TEST_BODY)
        .await
        .expect("read response body");
    if body.is_empty() {
        return Value::Null;
    }
    serde_json::from_slice(&body).expect("decode response as JSON")
}
