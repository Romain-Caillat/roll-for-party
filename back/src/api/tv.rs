//! The TV: a read-only screen paired with one evening
//! ([TV view](../../../docs/platform/client/tv-view.md)).

use axum::Json;
use axum::extract::State;
use axum::http::header::SET_COOKIE;
use axum::http::{HeaderMap, HeaderValue};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::{Value, json};

use super::evenings::{self, public_view};
use super::sessions::{self, game};
use crate::auth::{SCREEN_COOKIE, Screen, hash_token, new_token};
use crate::error::AppError;
use crate::state::AppState;

#[derive(Deserialize)]
pub struct PairBody {
    code: String,
}

/// `POST /api/tv/pair`: the TV types the evening code and receives its
/// screen token as a cookie. No identity needed.
pub async fn pair(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<PairBody>,
) -> Result<Response, AppError> {
    let evening = evenings::load(&state.pool, &body.code).await?;
    if evening.ended_at.is_some() {
        return Err(AppError::Refused("eveningEnded".into()));
    }
    let token = new_token();
    sqlx::query("INSERT INTO screens (token_hash, evening_id) VALUES ($1, $2)")
        .bind(hash_token(&token))
        .bind(evening.id)
        .execute(&state.pool)
        .await?;
    let https = headers
        .get("x-forwarded-proto")
        .is_some_and(|v| v.as_bytes() == b"https");
    let cookie = format!(
        "{SCREEN_COOKIE}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age=86400{}",
        if https { "; Secure" } else { "" }
    );
    let mut response = Json(json!({ "data": { "code": evening.code } })).into_response();
    response.headers_mut().insert(
        SET_COOKIE,
        HeaderValue::from_str(&cookie).map_err(|e| AppError::Internal(e.to_string()))?,
    );
    Ok(response)
}

/// `GET /api/tv`: the evening room, and the current game's TV view.
pub async fn get(State(state): State<AppState>, screen: Screen) -> Result<Json<Value>, AppError> {
    let evening = evenings::load_by_id(&state.pool, screen.evening_id).await?;
    let room = public_view(&state, &evening).await?;
    let current = match evening.current_session_id {
        Some(id) => {
            let code: String = sqlx::query_scalar("SELECT code FROM sessions WHERE id = $1")
                .bind(id)
                .fetch_one(&state.pool)
                .await?;
            let row = sessions::load(&state.pool, &code).await?;
            let game = game(&state, &row.game_id)?;
            let players = sessions::seated(&state.pool, row.id).await?;
            let result = match row.state.as_ref().and_then(|s| game.outcome(s)) {
                Some(outcome) => Some(sessions::result_json(&state, &outcome).await?),
                None => None,
            };
            Some(json!({
                "code": row.code,
                "gameId": row.game_id,
                "status": row.status,
                "players": players.iter().map(|(id, name)| json!({ "id": id, "name": name })).collect::<Vec<_>>(),
                "tv": row.state.as_ref().map(|s| game.tv_view(s)),
                "result": result,
            }))
        }
        None => None,
    };
    Ok(Json(
        json!({ "data": { "evening": room, "current": current } }),
    ))
}
