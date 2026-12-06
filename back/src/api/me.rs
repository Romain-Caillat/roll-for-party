//! The signed-in player and their profile
//! ([Profile screen](../../../docs/platform/client/profile-screen.md)).

use std::collections::BTreeMap;

use axum::Json;
use axum::extract::State;
use rfp_shared::{PlayerId, ScoreOrder};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use super::evenings::{leaders, points, winner_names};
use crate::auth::Me;
use crate::error::AppError;
use crate::state::AppState;

/// Longest display name, in characters: it must fit a TV ranking row.
const MAX_NAME: usize = 24;

/// `GET /api/me`: who is signed in, the open evening they are in (for the
/// top bar banner) and whether the development identity switch is on.
pub async fn get(State(state): State<AppState>, me: Me) -> Result<Json<Value>, AppError> {
    let evening: Option<String> = sqlx::query_scalar(
        "SELECT e.code FROM evenings e JOIN evening_members m ON m.evening_id = e.id
         WHERE m.account_id = $1 AND m.left_at IS NULL AND e.ended_at IS NULL
         ORDER BY e.created_at DESC LIMIT 1",
    )
    .bind(me.id)
    .fetch_optional(&state.pool)
    .await?;
    Ok(Json(json!({ "data": {
        "id": me.id,
        "displayName": me.display_name,
        "currentEvening": evening,
        "dev": state.dev_identity.is_some(),
    }})))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameBody {
    display_name: String,
}

/// `PATCH /api/me`: change the display name everyone sees.
pub async fn rename(
    State(state): State<AppState>,
    me: Me,
    Json(body): Json<RenameBody>,
) -> Result<Json<Value>, AppError> {
    let name = body.display_name.trim();
    if name.is_empty() || name.chars().count() > MAX_NAME {
        return Err(AppError::Refused("invalidDisplayName".into()));
    }
    sqlx::query("UPDATE accounts SET display_name = $2 WHERE id = $1")
        .bind(me.id)
        .bind(name)
        .execute(&state.pool)
        .await?;
    Ok(Json(
        json!({ "data": { "id": me.id, "displayName": name } }),
    ))
}

#[derive(Default)]
struct GameStats {
    played: i64,
    won: i64,
    best: Option<i64>,
}

/// `GET /api/me/profile`: stats computed from stored results, and the
/// evenings the player took part in.
pub async fn profile(State(state): State<AppState>, me: Me) -> Result<Json<Value>, AppError> {
    let results: Vec<(String, Value, Value)> = sqlx::query_as(
        "SELECT r.game_id, r.ranking, r.scores FROM game_results r
         JOIN session_players p ON p.session_id = r.session_id
         WHERE p.account_id = $1",
    )
    .bind(me.id)
    .fetch_all(&state.pool)
    .await?;
    let mut by_game: BTreeMap<String, GameStats> = BTreeMap::new();
    for (game_id, ranking, scores) in results {
        let ranking: Vec<Vec<PlayerId>> = serde_json::from_value(ranking).unwrap_or_default();
        let scores: BTreeMap<Uuid, i64> = serde_json::from_value(scores).unwrap_or_default();
        let order = state.games.get(&game_id).and_then(|g| g.info().score_order);
        let entry = by_game.entry(game_id).or_default();
        entry.played += 1;
        if ranking
            .first()
            .is_some_and(|g| g.contains(&PlayerId(me.id)))
        {
            entry.won += 1;
        }
        if let (Some(order), Some(score)) = (order, scores.get(&me.id).copied()) {
            entry.best = Some(match (entry.best, order) {
                (None, _) => score,
                (Some(b), ScoreOrder::HigherIsBetter) => b.max(score),
                (Some(b), ScoreOrder::LowerIsBetter) => b.min(score),
            });
        }
    }

    let evenings: Vec<(Uuid, String, chrono::DateTime<chrono::Utc>, bool)> = sqlx::query_as(
        "SELECT e.id, e.code, e.created_at, e.ended_at IS NOT NULL FROM evenings e
         JOIN evening_members m ON m.evening_id = e.id
         WHERE m.account_id = $1 ORDER BY e.created_at DESC LIMIT 50",
    )
    .bind(me.id)
    .fetch_all(&state.pool)
    .await?;
    let mut history = Vec::new();
    let mut evenings_won = 0;
    for (id, code, created_at, ended) in evenings {
        let players: Vec<String> = sqlx::query_scalar(
            "SELECT a.display_name FROM evening_members m JOIN accounts a ON a.id = m.account_id
             WHERE m.evening_id = $1 ORDER BY m.joined_at",
        )
        .bind(id)
        .fetch_all(&state.pool)
        .await?;
        let winners = if ended {
            if leaders(&points(&state.pool, id).await?).contains(&me.id) {
                evenings_won += 1;
            }
            winner_names(&state, id).await?
        } else {
            Vec::new()
        };
        history.push(json!({
            "code": code, "date": created_at, "ended": ended, "players": players, "winners": winners,
        }));
    }

    Ok(Json(json!({ "data": {
        "id": me.id,
        "displayName": me.display_name,
        "games": by_game.into_iter().map(|(game_id, s)| json!({
            "gameId": game_id, "played": s.played, "won": s.won, "bestScore": s.best,
        })).collect::<Vec<_>>(),
        "eveningsWon": evenings_won,
        "evenings": history,
    }})))
}
