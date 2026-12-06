//! One "join" box for evening and session codes.

use axum::Json;
use axum::extract::State;
use serde::Deserialize;
use serde_json::{Value, json};

use super::{evenings, sessions};
use crate::auth::Me;
use crate::codes;
use crate::error::AppError;
use crate::state::AppState;

#[derive(Deserialize)]
pub struct JoinBody {
    code: String,
}

/// `POST /api/join`: an open evening first, else an open session.
pub async fn join(
    State(state): State<AppState>,
    me: Me,
    Json(body): Json<JoinBody>,
) -> Result<Json<Value>, AppError> {
    let code = codes::normalise(&body.code);
    if let Ok(evening) = evenings::load(&state.pool, &code).await
        && evening.ended_at.is_none()
    {
        evenings::add_member(&state, &evening, &me).await?;
        return Ok(Json(json!({ "data": { "kind": "evening", "code": code } })));
    }
    let session = sessions::load(&state.pool, &code)
        .await
        .map_err(|_| AppError::NotFound("codeNotFound"))?;
    if session.status == "ended" {
        return Err(AppError::NotFound("codeNotFound"));
    }
    sessions::seat_if_room(&state, &code, &me).await?;
    Ok(Json(json!({ "data": { "kind": "session", "code": code } })))
}
