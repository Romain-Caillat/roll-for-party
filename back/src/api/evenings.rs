//! Evenings: join once, the host launches games, points by rank
//! ([Evenings and scores](../../../docs/platform/server/evenings-and-scores.md)).

use std::collections::{BTreeMap, BTreeSet};

use axum::Json;
use axum::extract::{Path, State};
use rfp_shared::{PlayerId, points_by_rank};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::sessions::{self, game, named_ranking, names};
use crate::auth::Me;
use crate::codes;
use crate::error::AppError;
use crate::live;
use crate::state::AppState;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct EveningRow {
    pub id: Uuid,
    pub code: String,
    pub host_id: Uuid,
    pub ended_at: Option<chrono::DateTime<chrono::Utc>>,
    pub current_session_id: Option<Uuid>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

const EVENING_COLUMNS: &str = "id, code, host_id, ended_at, current_session_id, created_at";

/// The latest evening with `code`.
///
/// # Errors
///
/// `eveningNotFound` when no evening ever had this code.
pub async fn load(pool: &PgPool, code: &str) -> Result<EveningRow, AppError> {
    sqlx::query_as(&format!(
        "SELECT {EVENING_COLUMNS} FROM evenings WHERE code = $1 ORDER BY created_at DESC LIMIT 1"
    ))
    .bind(codes::normalise(code))
    .fetch_optional(pool)
    .await?
    .ok_or(AppError::NotFound("eveningNotFound"))
}

pub async fn load_by_id(pool: &PgPool, id: Uuid) -> Result<EveningRow, AppError> {
    Ok(sqlx::query_as(&format!(
        "SELECT {EVENING_COLUMNS} FROM evenings WHERE id = $1"
    ))
    .bind(id)
    .fetch_one(pool)
    .await?)
}

/// Points of every player over the finished games of `evening_id`.
pub async fn points(pool: &PgPool, evening_id: Uuid) -> Result<BTreeMap<Uuid, i64>, AppError> {
    let rankings: Vec<Value> = sqlx::query_scalar(
        "SELECT ranking FROM game_results WHERE evening_id = $1 ORDER BY ended_at",
    )
    .bind(evening_id)
    .fetch_all(pool)
    .await?;
    let mut total: BTreeMap<Uuid, i64> = BTreeMap::new();
    for ranking in rankings {
        let ranking: Vec<Vec<PlayerId>> = serde_json::from_value(ranking).unwrap_or_default();
        for (player, earned) in points_by_rank(&ranking) {
            *total.entry(player.0).or_default() += earned;
        }
    }
    Ok(total)
}

/// Who leads: every player with the most points (ties share the win).
#[must_use]
pub fn leaders(points: &BTreeMap<Uuid, i64>) -> Vec<Uuid> {
    let Some(best) = points.values().copied().max() else {
        return Vec::new();
    };
    if best == 0 {
        return Vec::new();
    }
    points
        .iter()
        .filter(|(_, p)| **p == best)
        .map(|(id, _)| *id)
        .collect()
}

/// The evening as everyone sees it (members, ranking, games, current game).
/// `you` is added by the caller when the viewer is a player.
pub async fn public_view(state: &AppState, row: &EveningRow) -> Result<Value, AppError> {
    let members: Vec<(Uuid, String, bool)> = sqlx::query_as(
        "SELECT a.id, a.display_name, m.left_at IS NULL FROM evening_members m
         JOIN accounts a ON a.id = m.account_id
         WHERE m.evening_id = $1 ORDER BY m.joined_at",
    )
    .bind(row.id)
    .fetch_all(&state.pool)
    .await?;
    let points = points(&state.pool, row.id).await?;
    let mut ranked: Vec<Value> = members
        .iter()
        .map(|(id, name, present)| {
            json!({ "id": id, "name": name, "present": present, "points": points.get(id).copied().unwrap_or(0) })
        })
        .collect();
    ranked.sort_by_key(|m| std::cmp::Reverse(m["points"].as_i64().unwrap_or(0)));

    let played: Vec<(String, String, Value)> = sqlx::query_as(
        "SELECT s.code, r.game_id, r.ranking FROM game_results r
         JOIN sessions s ON s.id = r.session_id
         WHERE r.evening_id = $1 ORDER BY r.ended_at",
    )
    .bind(row.id)
    .fetch_all(&state.pool)
    .await?;
    let member_names: BTreeMap<Uuid, String> =
        members.iter().map(|(id, n, _)| (*id, n.clone())).collect();
    let games: Vec<Value> = played
        .into_iter()
        .map(|(code, game_id, ranking)| {
            let ranking: Vec<Vec<PlayerId>> = serde_json::from_value(ranking).unwrap_or_default();
            json!({ "code": code, "gameId": game_id, "ranking": named_ranking(&ranking, &member_names) })
        })
        .collect();

    let current = match row.current_session_id {
        Some(id) => {
            let (code, game_id, status): (String, String, String) =
                sqlx::query_as("SELECT code, game_id, status FROM sessions WHERE id = $1")
                    .bind(id)
                    .fetch_one(&state.pool)
                    .await?;
            Some(json!({ "code": code, "gameId": game_id, "status": status }))
        }
        None => None,
    };
    let winners = if row.ended_at.is_some() {
        leaders(&points)
    } else {
        Vec::new()
    };
    Ok(json!({
        "code": row.code,
        "hostId": row.host_id,
        "createdAt": row.created_at,
        "endedAt": row.ended_at,
        "members": ranked,
        "games": games,
        "current": current,
        "winners": winners,
    }))
}

async fn player_view(state: &AppState, row: &EveningRow, me: &Me) -> Result<Value, AppError> {
    let mut view = public_view(state, row).await?;
    let member: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM evening_members WHERE evening_id = $1 AND account_id = $2 AND left_at IS NULL)",
    )
    .bind(row.id)
    .bind(me.id)
    .fetch_one(&state.pool)
    .await?;
    view["you"] = json!({ "id": me.id, "host": row.host_id == me.id, "member": member });
    Ok(view)
}

/// `POST /api/evenings`: the caller hosts a new evening.
pub async fn create(State(state): State<AppState>, me: Me) -> Result<Json<Value>, AppError> {
    let code = codes::fresh_code(&state.pool).await?;
    let id = Uuid::new_v4();
    let mut tx = state.pool.begin().await?;
    sqlx::query("INSERT INTO evenings (id, code, host_id) VALUES ($1, $2, $3)")
        .bind(id)
        .bind(&code)
        .bind(me.id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("INSERT INTO evening_members (evening_id, account_id) VALUES ($1, $2)")
        .bind(id)
        .bind(me.id)
        .execute(&mut *tx)
        .await?;
    live::touch(&mut tx, &live::evening_topic(&code)).await?;
    tx.commit().await?;
    let row = load(&state.pool, &code).await?;
    Ok(Json(
        json!({ "data": player_view(&state, &row, &me).await? }),
    ))
}

/// `GET /api/evenings/{code}`.
pub async fn get(
    State(state): State<AppState>,
    me: Me,
    Path(code): Path<String>,
) -> Result<Json<Value>, AppError> {
    let row = load(&state.pool, &code).await?;
    Ok(Json(
        json!({ "data": player_view(&state, &row, &me).await? }),
    ))
}

/// Make `me` a present member of an open evening. A latecomer starts at
/// 0 points and plays from the next game.
pub async fn add_member(state: &AppState, row: &EveningRow, me: &Me) -> Result<(), AppError> {
    if row.ended_at.is_some() {
        return Err(AppError::Refused("eveningEnded".into()));
    }
    let mut tx = state.pool.begin().await?;
    sqlx::query(
        "INSERT INTO evening_members (evening_id, account_id) VALUES ($1, $2)
         ON CONFLICT (evening_id, account_id) DO UPDATE SET left_at = NULL",
    )
    .bind(row.id)
    .bind(me.id)
    .execute(&mut *tx)
    .await?;
    live::touch(&mut tx, &live::evening_topic(&row.code)).await?;
    tx.commit().await?;
    Ok(())
}

/// `POST /api/evenings/{code}/join`.
pub async fn join(
    State(state): State<AppState>,
    me: Me,
    Path(code): Path<String>,
) -> Result<Json<Value>, AppError> {
    let row = load(&state.pool, &code).await?;
    add_member(&state, &row, &me).await?;
    Ok(Json(
        json!({ "data": player_view(&state, &row, &me).await? }),
    ))
}

/// `POST /api/evenings/{code}/leave`. If the host leaves, the member who
/// joined first among those still present takes over.
pub async fn leave(
    State(state): State<AppState>,
    me: Me,
    Path(code): Path<String>,
) -> Result<Json<Value>, AppError> {
    let row = load(&state.pool, &code).await?;
    let mut tx = state.pool.begin().await?;
    sqlx::query("SELECT id FROM evenings WHERE id = $1 FOR UPDATE")
        .bind(row.id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "UPDATE evening_members SET left_at = now() WHERE evening_id = $1 AND account_id = $2",
    )
    .bind(row.id)
    .bind(me.id)
    .execute(&mut *tx)
    .await?;
    if row.host_id == me.id {
        let next: Option<Uuid> = sqlx::query_scalar(
            "SELECT account_id FROM evening_members WHERE evening_id = $1 AND left_at IS NULL
             ORDER BY joined_at LIMIT 1",
        )
        .bind(row.id)
        .fetch_optional(&mut *tx)
        .await?;
        if let Some(next) = next {
            sqlx::query("UPDATE evenings SET host_id = $2 WHERE id = $1")
                .bind(row.id)
                .bind(next)
                .execute(&mut *tx)
                .await?;
        }
    }
    live::touch(&mut tx, &live::evening_topic(&row.code)).await?;
    tx.commit().await?;
    Ok(Json(json!({ "data": { "left": true } })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchBody {
    game_id: String,
    /// Chosen by the host when the game takes fewer players than present.
    #[serde(default)]
    players: Option<Vec<Uuid>>,
    #[serde(default)]
    settings: Value,
}

/// `POST /api/evenings/{code}/games`: the host launches a game; every
/// chosen member is seated and pulled in, the others watch.
pub async fn launch(
    State(state): State<AppState>,
    me: Me,
    Path(code): Path<String>,
    Json(body): Json<LaunchBody>,
) -> Result<Json<Value>, AppError> {
    let row = load(&state.pool, &code).await?;
    if row.host_id != me.id {
        return Err(AppError::Forbidden("notHost"));
    }
    if row.ended_at.is_some() {
        return Err(AppError::Refused("eveningEnded".into()));
    }
    let game = game(&state, &body.game_id)?;
    let present: Vec<Uuid> = sqlx::query_scalar(
        "SELECT account_id FROM evening_members WHERE evening_id = $1 AND left_at IS NULL ORDER BY joined_at",
    )
    .bind(row.id)
    .fetch_all(&state.pool)
    .await?;
    let players = match body.players {
        Some(chosen) => {
            let present_set: BTreeSet<Uuid> = present.iter().copied().collect();
            let mut unique = BTreeSet::new();
            if chosen
                .iter()
                .any(|p| !present_set.contains(p) || !unique.insert(*p))
            {
                return Err(AppError::Refused("notAMember".into()));
            }
            chosen
        }
        None if present.len() > game.info().max_players => {
            return Err(AppError::Refused("pickPlayers".into()));
        }
        None => present,
    };

    let session_code = codes::fresh_code(&state.pool).await?;
    let session_id = Uuid::new_v4();
    let mut tx = state.pool.begin().await?;
    let current: Option<Uuid> =
        sqlx::query_scalar("SELECT current_session_id FROM evenings WHERE id = $1 FOR UPDATE")
            .bind(row.id)
            .fetch_one(&mut *tx)
            .await?;
    if let Some(current) = current {
        let status: String = sqlx::query_scalar("SELECT status FROM sessions WHERE id = $1")
            .bind(current)
            .fetch_one(&mut *tx)
            .await?;
        if status == "playing" {
            return Err(AppError::Refused("gamePlaying".into()));
        }
    }
    sqlx::query(
        "INSERT INTO sessions (id, code, game_id, evening_id, host_id, settings)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(session_id)
    .bind(&session_code)
    .bind(&body.game_id)
    .bind(row.id)
    .bind(me.id)
    .bind(&body.settings)
    .execute(&mut *tx)
    .await?;
    for (seat, player) in players.iter().enumerate() {
        sqlx::query(
            "INSERT INTO session_players (session_id, account_id, seat) VALUES ($1, $2, $3)",
        )
        .bind(session_id)
        .bind(player)
        .bind(i32::try_from(seat).unwrap_or(i32::MAX))
        .execute(&mut *tx)
        .await?;
    }
    sessions::start_in(&mut tx, game, session_id, &body.settings, &players).await?;
    sqlx::query("UPDATE evenings SET current_session_id = $2 WHERE id = $1")
        .bind(row.id)
        .bind(session_id)
        .execute(&mut *tx)
        .await?;
    live::touch(&mut tx, &live::session_topic(&session_code)).await?;
    live::touch(&mut tx, &live::evening_topic(&row.code)).await?;
    tx.commit().await?;
    Ok(Json(json!({ "data": { "code": session_code } })))
}

/// `POST /api/evenings/{code}/end`: the host closes the evening; the
/// players with the most points win.
pub async fn end(
    State(state): State<AppState>,
    me: Me,
    Path(code): Path<String>,
) -> Result<Json<Value>, AppError> {
    let row = load(&state.pool, &code).await?;
    if row.host_id != me.id {
        return Err(AppError::Forbidden("notHost"));
    }
    if row.ended_at.is_some() {
        return Err(AppError::Refused("eveningEnded".into()));
    }
    let mut tx = state.pool.begin().await?;
    if let Some(current) = row.current_session_id {
        let status: String = sqlx::query_scalar("SELECT status FROM sessions WHERE id = $1")
            .bind(current)
            .fetch_one(&mut *tx)
            .await?;
        if status == "playing" {
            return Err(AppError::Refused("gamePlaying".into()));
        }
    }
    sqlx::query("UPDATE evenings SET ended_at = now() WHERE id = $1")
        .bind(row.id)
        .execute(&mut *tx)
        .await?;
    live::touch(&mut tx, &live::evening_topic(&row.code)).await?;
    tx.commit().await?;
    let row = load(&state.pool, &code).await?;
    Ok(Json(
        json!({ "data": player_view(&state, &row, &me).await? }),
    ))
}

/// Names of the winners, for the profile history.
pub async fn winner_names(state: &AppState, evening_id: Uuid) -> Result<Vec<String>, AppError> {
    let points = points(&state.pool, evening_id).await?;
    let winners = leaders(&points);
    let names = names(&state.pool, &winners).await?;
    Ok(winners
        .iter()
        .filter_map(|id| names.get(id).cloned())
        .collect())
}
