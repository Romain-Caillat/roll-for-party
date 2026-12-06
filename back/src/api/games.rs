use axum::Json;
use axum::extract::State;
use serde_json::{Value, json};

use crate::state::AppState;

/// `GET /api/games`: the rebuilt games, for the lobby menu.
pub async fn list(State(state): State<AppState>) -> Json<Value> {
    let games: Vec<_> = state.games.all().map(|g| g.info()).collect();
    Json(json!({ "data": games }))
}
