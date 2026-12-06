use axum::extract::{Query, State, WebSocketUpgrade};
use axum::http::request::Parts;
use axum::response::Response;
use serde::Deserialize;

use crate::auth::{Me, Screen};
use crate::error::AppError;
use crate::live;
use crate::state::AppState;

#[derive(Deserialize)]
pub struct LiveQuery {
    /// Comma-separated topics: `session:ABCD,evening:WXYZ`.
    topics: String,
}

fn parse(topics: &str) -> Result<Vec<String>, AppError> {
    let list: Vec<String> = topics
        .split(',')
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(str::to_uppercase)
        .map(|t| {
            t.replacen("SESSION:", "session:", 1)
                .replacen("EVENING:", "evening:", 1)
        })
        .collect();
    let valid = !list.is_empty()
        && list.len() <= 4
        && list.iter().all(|t| {
            let code = t
                .strip_prefix("session:")
                .or_else(|| t.strip_prefix("evening:"));
            code.is_some_and(|c| c.len() == 4 && c.chars().all(|ch| ch.is_ascii_uppercase()))
        });
    if valid {
        Ok(list)
    } else {
        Err(AppError::Refused("invalidTopics".into()))
    }
}

/// `GET /api/live?topics=…`: a player, or a paired TV. Topics carry
/// versions only, never data, so following one reveals nothing.
pub async fn upgrade(
    State(state): State<AppState>,
    Query(query): Query<LiveQuery>,
    ws: WebSocketUpgrade,
    mut parts: Parts,
) -> Result<Response, AppError> {
    let topics = parse(&query.topics)?;
    let me =
        <Me as axum::extract::FromRequestParts<AppState>>::from_request_parts(&mut parts, &state)
            .await;
    if me.is_err() {
        <Screen as axum::extract::FromRequestParts<AppState>>::from_request_parts(
            &mut parts, &state,
        )
        .await?;
    }
    let pool = state.pool.clone();
    let hub = state.hub.clone();
    Ok(ws.on_upgrade(move |socket| live::socket(socket, pool, hub, topics)))
}
