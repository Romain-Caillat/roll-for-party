//! Who is calling: a NetBird user (headers set by Caddy from nb-gate) or a
//! paired TV screen (cookie). See [NetBird sign-in](../../docs/platform/server/netbird-sign-in.md)
//! and [TV view](../../docs/platform/client/tv-view.md).

use axum::extract::FromRequestParts;
use axum::http::HeaderMap;
use axum::http::request::Parts;
use base64::Engine;
use percent_encoding::percent_decode_str;
use rand::RngCore;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::error::AppError;
use crate::state::AppState;

/// Cookie a paired TV holds.
pub const SCREEN_COOKIE: &str = "rfp_screen";
/// Development only: the identity a browser pretends to have.
pub const DEV_COOKIE: &str = "rfp_dev_as";

/// The signed-in player.
#[derive(Debug, Clone)]
pub struct Me {
    pub id: Uuid,
    pub display_name: String,
}

fn header(headers: &HeaderMap, name: &str) -> Option<String> {
    let raw = headers.get(name)?.to_str().ok()?;
    let decoded = percent_decode_str(raw).decode_utf8().ok()?;
    let value = decoded.trim();
    (!value.is_empty()).then(|| value.to_string())
}

pub fn cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get_all(axum::http::header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(k, _)| *k == name)
        .map(|(_, v)| v.to_string())
}

/// `(email, NetBird name)` of the caller, if any.
fn identity(headers: &HeaderMap, state: &AppState) -> Option<(String, String)> {
    if let Some(email) = header(headers, "x-nb-user") {
        let name = header(headers, "x-nb-name").unwrap_or_else(|| email.clone());
        return Some((email.to_lowercase(), name));
    }
    let dev = state.dev_identity.as_ref()?;
    if let Some(raw) = cookie(headers, DEV_COOKIE) {
        let decoded = percent_decode_str(&raw).decode_utf8().ok()?;
        if let Some((email, name)) = decoded.split_once('|') {
            return Some((email.trim().to_lowercase(), name.trim().to_string()));
        }
    }
    Some((dev.0.to_lowercase(), dev.1.clone()))
}

impl FromRequestParts<AppState> for Me {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, AppError> {
        let (email, name) = identity(&parts.headers, state).ok_or(AppError::Unauthenticated)?;
        // First visit creates the account; the display name starts as the
        // NetBird name and is the player's to change afterwards.
        let (id, display_name): (Uuid, String) = sqlx::query_as(
            "INSERT INTO accounts (id, email, netbird_name, display_name)
             VALUES ($1, $2, $3, $3)
             ON CONFLICT (email) DO UPDATE SET netbird_name = EXCLUDED.netbird_name
             RETURNING id, display_name",
        )
        .bind(Uuid::new_v4())
        .bind(&email)
        .bind(&name)
        .fetch_one(&state.pool)
        .await?;
        Ok(Self { id, display_name })
    }
}

/// A paired TV: read-only, bound to one evening.
#[derive(Debug, Clone, Copy)]
pub struct Screen {
    pub evening_id: Uuid,
}

#[must_use]
pub fn hash_token(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(digest)
}

#[must_use]
pub fn new_token() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

impl FromRequestParts<AppState> for Screen {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, AppError> {
        let token = cookie(&parts.headers, SCREEN_COOKIE).ok_or(AppError::Unauthenticated)?;
        let evening_id: Option<Uuid> =
            sqlx::query_scalar("SELECT evening_id FROM screens WHERE token_hash = $1")
                .bind(hash_token(&token))
                .fetch_optional(&state.pool)
                .await?;
        evening_id
            .map(|evening_id| Self { evening_id })
            .ok_or(AppError::Unauthenticated)
    }
}
