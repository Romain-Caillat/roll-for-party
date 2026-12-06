use rand::Rng;
use sqlx::PgPool;

use crate::error::AppError;

/// Letters that read the same on a phone and on a TV: no I/O/L/0/1 lookalikes.
const ALPHABET: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ";

fn random_code() -> String {
    let mut rng = rand::thread_rng();
    (0..4)
        .map(|_| ALPHABET[rng.gen_range(0..ALPHABET.len())] as char)
        .collect()
}

/// Normalise what a player typed: trimmed, upper case.
#[must_use]
pub fn normalise(code: &str) -> String {
    code.trim().to_uppercase()
}

/// A four-letter code free among open evenings and open sessions, so one
/// "join" box serves both
/// ([Join a session with a code](../../docs/rules/sessions/join-a-session-with-a-code.md)).
///
/// # Errors
///
/// Fails on a database error, or after many collisions in a row.
pub async fn fresh_code(pool: &PgPool) -> Result<String, AppError> {
    for _ in 0..20 {
        let code = random_code();
        let taken: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM evenings WHERE code = $1 AND ended_at IS NULL)
                 OR EXISTS (SELECT 1 FROM sessions WHERE code = $1 AND status <> 'ended')",
        )
        .bind(&code)
        .fetch_one(pool)
        .await?;
        if !taken {
            return Ok(code);
        }
    }
    Err(AppError::Internal("no free code after 20 tries".into()))
}
