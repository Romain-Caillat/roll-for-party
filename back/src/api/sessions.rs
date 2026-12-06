//! Game sessions: create, join, start, play, rematch
//! ([Realtime sessions](../../../docs/platform/server/realtime-sessions.md)).

use std::collections::BTreeMap;

use axum::Json;
use axum::extract::{Path, State};
use rand::RngCore;
use rfp_shared::{Game, Outcome, PlayerId, Viewer};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::auth::Me;
use crate::codes;
use crate::error::AppError;
use crate::live;
use crate::state::AppState;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct SessionRow {
    pub id: Uuid,
    pub code: String,
    pub game_id: String,
    pub evening_id: Option<Uuid>,
    pub host_id: Uuid,
    pub status: String,
    pub settings: Value,
    pub state: Option<Value>,
    pub next_code: Option<String>,
}

const SESSION_COLUMNS: &str =
    "id, code, game_id, evening_id, host_id, status, settings, state, next_code";

/// The latest session with `code` (codes are reused once a session ends).
///
/// # Errors
///
/// `sessionNotFound` when no session ever had this code.
pub async fn load(pool: &PgPool, code: &str) -> Result<SessionRow, AppError> {
    sqlx::query_as(&format!(
        "SELECT {SESSION_COLUMNS} FROM sessions WHERE code = $1 ORDER BY created_at DESC LIMIT 1"
    ))
    .bind(codes::normalise(code))
    .fetch_optional(pool)
    .await?
    .ok_or(AppError::NotFound("sessionNotFound"))
}

async fn lock(tx: &mut Transaction<'_, Postgres>, id: Uuid) -> Result<SessionRow, AppError> {
    Ok(sqlx::query_as(&format!(
        "SELECT {SESSION_COLUMNS} FROM sessions WHERE id = $1 FOR UPDATE"
    ))
    .bind(id)
    .fetch_one(&mut **tx)
    .await?)
}

/// Seated players in seat order: `(account id, display name)`.
pub async fn seated(pool: &PgPool, session_id: Uuid) -> Result<Vec<(Uuid, String)>, AppError> {
    Ok(sqlx::query_as(
        "SELECT a.id, a.display_name FROM session_players p
         JOIN accounts a ON a.id = p.account_id
         WHERE p.session_id = $1 ORDER BY p.seat",
    )
    .bind(session_id)
    .fetch_all(pool)
    .await?)
}

pub fn game<'a>(state: &'a AppState, id: &str) -> Result<&'a dyn Game, AppError> {
    state
        .games
        .get(id)
        .ok_or(AppError::NotFound("gameNotFound"))
}

fn random_seed() -> u64 {
    rand::thread_rng().next_u64()
}

pub fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

/// Names of every account in `ids`, for showing rankings.
pub async fn names(pool: &PgPool, ids: &[Uuid]) -> Result<BTreeMap<Uuid, String>, AppError> {
    let rows: Vec<(Uuid, String)> =
        sqlx::query_as("SELECT id, display_name FROM accounts WHERE id = ANY($1)")
            .bind(ids)
            .fetch_all(pool)
            .await?;
    Ok(rows.into_iter().collect())
}

/// `ranking` with names: `[[{id, name}], …]`.
pub fn named_ranking(ranking: &[Vec<PlayerId>], names: &BTreeMap<Uuid, String>) -> Value {
    Value::Array(
        ranking
            .iter()
            .map(|group| {
                Value::Array(
                    group
                        .iter()
                        .map(|p| json!({ "id": p.0, "name": names.get(&p.0) }))
                        .collect(),
                )
            })
            .collect(),
    )
}

/// What `me` sees of a session: the shared metadata plus the game's own
/// projection for this viewer.
async fn view(state: &AppState, row: &SessionRow, me: &Me) -> Result<Value, AppError> {
    let game = game(state, &row.game_id)?;
    let players = seated(&state.pool, row.id).await?;
    let seated_here = players.iter().any(|(id, _)| *id == me.id);
    let viewer = if seated_here {
        Viewer::Player(PlayerId(me.id))
    } else {
        Viewer::Spectator
    };
    let evening_code: Option<String> = match row.evening_id {
        Some(id) => {
            sqlx::query_scalar("SELECT code FROM evenings WHERE id = $1")
                .bind(id)
                .fetch_optional(&state.pool)
                .await?
        }
        None => None,
    };
    let game_view = row.state.as_ref().map(|s| game.player_view(s, viewer));
    let result = match row.state.as_ref().and_then(|s| game.outcome(s)) {
        Some(outcome) => Some(result_json(state, &outcome).await?),
        None => None,
    };
    Ok(json!({
        "code": row.code,
        "gameId": row.game_id,
        "status": row.status,
        "hostId": row.host_id,
        "eveningCode": evening_code,
        "nextCode": row.next_code,
        "settings": row.settings,
        "players": players.iter().map(|(id, name)| json!({ "id": id, "name": name })).collect::<Vec<_>>(),
        "you": { "id": me.id, "seated": seated_here, "host": row.host_id == me.id },
        "game": game_view,
        "result": result,
    }))
}

pub async fn result_json(state: &AppState, outcome: &Outcome) -> Result<Value, AppError> {
    let ids: Vec<Uuid> = outcome.ranking.iter().flatten().map(|p| p.0).collect();
    let names = names(&state.pool, &ids).await?;
    Ok(json!({
        "ranking": named_ranking(&outcome.ranking, &names),
        "scores": outcome.scores.iter().map(|(p, s)| (p.0.to_string(), json!(s))).collect::<serde_json::Map<_, _>>(),
    }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateBody {
    game_id: String,
    #[serde(default)]
    settings: Value,
}

/// `POST /api/sessions`: a standalone game; the creator is host and seat 0.
pub async fn create(
    State(state): State<AppState>,
    me: Me,
    Json(body): Json<CreateBody>,
) -> Result<Json<Value>, AppError> {
    game(&state, &body.game_id)?;
    let code = codes::fresh_code(&state.pool).await?;
    let id = Uuid::new_v4();
    let mut tx = state.pool.begin().await?;
    sqlx::query(
        "INSERT INTO sessions (id, code, game_id, host_id, settings) VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(id)
    .bind(&code)
    .bind(&body.game_id)
    .bind(me.id)
    .bind(&body.settings)
    .execute(&mut *tx)
    .await?;
    sqlx::query("INSERT INTO session_players (session_id, account_id, seat) VALUES ($1, $2, 0)")
        .bind(id)
        .bind(me.id)
        .execute(&mut *tx)
        .await?;
    live::touch(&mut tx, &live::session_topic(&code)).await?;
    tx.commit().await?;
    let row = load(&state.pool, &code).await?;
    Ok(Json(json!({ "data": view(&state, &row, &me).await? })))
}

/// `GET /api/sessions/{code}`.
pub async fn get(
    State(state): State<AppState>,
    me: Me,
    Path(code): Path<String>,
) -> Result<Json<Value>, AppError> {
    let row = load(&state.pool, &code).await?;
    Ok(Json(json!({ "data": view(&state, &row, &me).await? })))
}

/// Seat `me` if the session is in its lobby and has room. Returns whether
/// anything changed. Anyone else watches.
pub async fn seat_if_room(state: &AppState, code: &str, me: &Me) -> Result<bool, AppError> {
    let row = load(&state.pool, code).await?;
    if row.status != "lobby" || row.evening_id.is_some() {
        return Ok(false);
    }
    let max = game(state, &row.game_id)?.info().max_players;
    let mut tx = state.pool.begin().await?;
    lock(&mut tx, row.id).await?;
    let seats: Vec<(Uuid, i32)> =
        sqlx::query_as("SELECT account_id, seat FROM session_players WHERE session_id = $1")
            .bind(row.id)
            .fetch_all(&mut *tx)
            .await?;
    if seats.iter().any(|(id, _)| *id == me.id) || seats.len() >= max {
        return Ok(false);
    }
    let next = seats.iter().map(|(_, s)| *s).max().map_or(0, |s| s + 1);
    sqlx::query("INSERT INTO session_players (session_id, account_id, seat) VALUES ($1, $2, $3)")
        .bind(row.id)
        .bind(me.id)
        .bind(next)
        .execute(&mut *tx)
        .await?;
    live::touch(&mut tx, &live::session_topic(&row.code)).await?;
    tx.commit().await?;
    Ok(true)
}

/// `POST /api/sessions/{code}/join`: a seat in the lobby, otherwise a
/// spectator's view.
pub async fn join(
    State(state): State<AppState>,
    me: Me,
    Path(code): Path<String>,
) -> Result<Json<Value>, AppError> {
    seat_if_room(&state, &code, &me).await?;
    let row = load(&state.pool, &code).await?;
    Ok(Json(json!({ "data": view(&state, &row, &me).await? })))
}

/// `POST /api/sessions/{code}/leave`: leave the lobby. The host role
/// passes to the next seat; an empty lobby ends.
pub async fn leave(
    State(state): State<AppState>,
    me: Me,
    Path(code): Path<String>,
) -> Result<Json<Value>, AppError> {
    let row = load(&state.pool, &code).await?;
    if row.status != "lobby" {
        return Err(AppError::Refused("notInLobby".into()));
    }
    let mut tx = state.pool.begin().await?;
    lock(&mut tx, row.id).await?;
    sqlx::query("DELETE FROM session_players WHERE session_id = $1 AND account_id = $2")
        .bind(row.id)
        .bind(me.id)
        .execute(&mut *tx)
        .await?;
    let next_host: Option<Uuid> = sqlx::query_scalar(
        "SELECT account_id FROM session_players WHERE session_id = $1 ORDER BY seat LIMIT 1",
    )
    .bind(row.id)
    .fetch_optional(&mut *tx)
    .await?;
    match next_host {
        Some(host) => {
            sqlx::query("UPDATE sessions SET host_id = $2 WHERE id = $1")
                .bind(row.id)
                .bind(host)
                .execute(&mut *tx)
                .await?;
        }
        None => {
            sqlx::query("UPDATE sessions SET status = 'ended' WHERE id = $1")
                .bind(row.id)
                .execute(&mut *tx)
                .await?;
        }
    }
    live::touch(&mut tx, &live::session_topic(&row.code)).await?;
    tx.commit().await?;
    Ok(Json(json!({ "data": { "left": true } })))
}

#[derive(Deserialize)]
pub struct SettingsBody {
    settings: Value,
}

/// `PUT /api/sessions/{code}/settings`: the host tunes the game in the lobby.
pub async fn settings(
    State(state): State<AppState>,
    me: Me,
    Path(code): Path<String>,
    Json(body): Json<SettingsBody>,
) -> Result<Json<Value>, AppError> {
    let row = load(&state.pool, &code).await?;
    if row.host_id != me.id {
        return Err(AppError::Forbidden("notHost"));
    }
    if row.status != "lobby" {
        return Err(AppError::Refused("notInLobby".into()));
    }
    let mut tx = state.pool.begin().await?;
    sqlx::query("UPDATE sessions SET settings = $2 WHERE id = $1")
        .bind(row.id)
        .bind(&body.settings)
        .execute(&mut *tx)
        .await?;
    live::touch(&mut tx, &live::session_topic(&row.code)).await?;
    tx.commit().await?;
    let row = load(&state.pool, &code).await?;
    Ok(Json(json!({ "data": view(&state, &row, &me).await? })))
}

/// Start `row` with `players` in seat order, inside `tx`.
pub async fn start_in(
    tx: &mut Transaction<'_, Postgres>,
    game: &dyn Game,
    row_id: Uuid,
    settings: &Value,
    players: &[Uuid],
) -> Result<(), AppError> {
    let info = game.info();
    if players.len() < info.min_players {
        return Err(AppError::Refused("notEnoughPlayers".into()));
    }
    if players.len() > info.max_players {
        return Err(AppError::Refused("tooManyPlayers".into()));
    }
    let ids: Vec<PlayerId> = players.iter().copied().map(PlayerId).collect();
    let initial = game.start(settings, &ids, random_seed())?;
    sqlx::query("UPDATE sessions SET status = 'playing', state = $2 WHERE id = $1")
        .bind(row_id)
        .bind(&initial)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

/// `POST /api/sessions/{code}/start`: the host starts with the seated players.
pub async fn start(
    State(state): State<AppState>,
    me: Me,
    Path(code): Path<String>,
) -> Result<Json<Value>, AppError> {
    let row = load(&state.pool, &code).await?;
    if row.host_id != me.id {
        return Err(AppError::Forbidden("notHost"));
    }
    let game = game(&state, &row.game_id)?;
    let mut tx = state.pool.begin().await?;
    let locked = lock(&mut tx, row.id).await?;
    if locked.status != "lobby" {
        return Err(AppError::Refused("notInLobby".into()));
    }
    let players: Vec<Uuid> = sqlx::query_scalar(
        "SELECT account_id FROM session_players WHERE session_id = $1 ORDER BY seat",
    )
    .bind(row.id)
    .fetch_all(&mut *tx)
    .await?;
    start_in(&mut tx, game, row.id, &locked.settings, &players).await?;
    live::touch(&mut tx, &live::session_topic(&row.code)).await?;
    tx.commit().await?;
    let row = load(&state.pool, &code).await?;
    Ok(Json(json!({ "data": view(&state, &row, &me).await? })))
}

/// `POST /api/sessions/{code}/actions`: one move of a seated player. When
/// the game reports its outcome the session ends and the result is
/// stored, once.
pub async fn act(
    State(state): State<AppState>,
    me: Me,
    Path(code): Path<String>,
    Json(action): Json<Value>,
) -> Result<Json<Value>, AppError> {
    let row = load(&state.pool, &code).await?;
    let game = game(&state, &row.game_id)?;
    let mut tx = state.pool.begin().await?;
    let locked = lock(&mut tx, row.id).await?;
    if locked.status != "playing" {
        return Err(AppError::Refused("notPlaying".into()));
    }
    let is_seated: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM session_players WHERE session_id = $1 AND account_id = $2)",
    )
    .bind(row.id)
    .bind(me.id)
    .fetch_one(&mut *tx)
    .await?;
    if !is_seated {
        return Err(AppError::Forbidden("notSeated"));
    }
    let current = locked.state.unwrap_or(Value::Null);
    let next = game.act(&current, PlayerId(me.id), &action, now_ms())?;
    let outcome = game.outcome(&next);
    let status = if outcome.is_some() {
        "ended"
    } else {
        "playing"
    };
    sqlx::query("UPDATE sessions SET state = $2, status = $3 WHERE id = $1")
        .bind(row.id)
        .bind(&next)
        .bind(status)
        .execute(&mut *tx)
        .await?;
    if let Some(outcome) = outcome {
        record_result(
            &mut tx,
            &locked.game_id,
            row.id,
            locked.evening_id,
            &outcome,
        )
        .await?;
        if let Some(evening_id) = locked.evening_id {
            let evening_code: String =
                sqlx::query_scalar("SELECT code FROM evenings WHERE id = $1")
                    .bind(evening_id)
                    .fetch_one(&mut *tx)
                    .await?;
            live::touch(&mut tx, &live::evening_topic(&evening_code)).await?;
        }
    }
    live::touch(&mut tx, &live::session_topic(&row.code)).await?;
    tx.commit().await?;
    let row = load(&state.pool, &code).await?;
    Ok(Json(json!({ "data": view(&state, &row, &me).await? })))
}

fn to_json(value: &impl serde::Serialize) -> Result<Value, AppError> {
    serde_json::to_value(value).map_err(|e| AppError::Internal(e.to_string()))
}

async fn record_result(
    tx: &mut Transaction<'_, Postgres>,
    game_id: &str,
    session_id: Uuid,
    evening_id: Option<Uuid>,
    outcome: &Outcome,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO game_results (session_id, game_id, evening_id, ranking, scores, stats)
         VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT (session_id) DO NOTHING",
    )
    .bind(session_id)
    .bind(game_id)
    .bind(evening_id)
    .bind(to_json(&outcome.ranking)?)
    .bind(to_json(&outcome.scores)?)
    .bind(to_json(&outcome.stats)?)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// `POST /api/sessions/{code}/rematch`: same game, same players, same
/// seats, outside evenings only (in an evening the host launches the next game).
pub async fn rematch(
    State(state): State<AppState>,
    me: Me,
    Path(code): Path<String>,
) -> Result<Json<Value>, AppError> {
    let row = load(&state.pool, &code).await?;
    if row.evening_id.is_some() {
        return Err(AppError::Refused("rematchInEvening".into()));
    }
    if row.status != "ended" {
        return Err(AppError::Refused("notEnded".into()));
    }
    if let Some(next) = &row.next_code {
        return Ok(Json(json!({ "data": { "code": next } })));
    }
    let players: Vec<Uuid> = seated(&state.pool, row.id)
        .await?
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    if !players.contains(&me.id) {
        return Err(AppError::Forbidden("notSeated"));
    }
    let game = game(&state, &row.game_id)?;
    let code = codes::fresh_code(&state.pool).await?;
    let id = Uuid::new_v4();
    let mut tx = state.pool.begin().await?;
    let locked = lock(&mut tx, row.id).await?;
    if let Some(next) = locked.next_code {
        return Ok(Json(json!({ "data": { "code": next } })));
    }
    sqlx::query(
        "INSERT INTO sessions (id, code, game_id, host_id, settings) VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(id)
    .bind(&code)
    .bind(&row.game_id)
    .bind(row.host_id)
    .bind(&row.settings)
    .execute(&mut *tx)
    .await?;
    for (seat, player) in players.iter().enumerate() {
        sqlx::query(
            "INSERT INTO session_players (session_id, account_id, seat) VALUES ($1, $2, $3)",
        )
        .bind(id)
        .bind(player)
        .bind(i32::try_from(seat).unwrap_or(i32::MAX))
        .execute(&mut *tx)
        .await?;
    }
    start_in(&mut tx, game, id, &row.settings, &players).await?;
    sqlx::query("UPDATE sessions SET next_code = $2 WHERE id = $1")
        .bind(row.id)
        .bind(&code)
        .execute(&mut *tx)
        .await?;
    live::touch(&mut tx, &live::session_topic(&row.code)).await?;
    live::touch(&mut tx, &live::session_topic(&code)).await?;
    tx.commit().await?;
    Ok(Json(json!({ "data": { "code": code } })))
}
