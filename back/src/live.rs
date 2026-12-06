//! The live channel ([Realtime sessions](../../docs/platform/server/realtime-sessions.md)).
//!
//! It carries **invalidations, never data**: "session ABCD changed, it is
//! now at version 7". A client that hears it refetches its own view over
//! HTTP, so the per-viewer projection stays the only path from the
//! database to a screen, and a secret never travels on a broadcast.
//!
//! 1. A write calls [`touch`] in its own transaction: the topic's version
//!    is bumped and `pg_notify` fires only if the write commits.
//! 2. [`listen`] relays every notification to the [`LiveHub`].
//! 3. Each socket ([`socket`]) forwards the signals of its topics.
//!
//! On (re)connection a socket first sends the current versions; after the
//! listener lost Postgres it sends them again (`resync`).

use std::collections::BTreeMap;
use std::time::Duration;

use axum::extract::ws::{Message, WebSocket};
use serde::Serialize;
use sqlx::postgres::PgListener;
use sqlx::{PgPool, Postgres, Transaction};
use tokio::sync::broadcast;
use tokio::sync::broadcast::error::RecvError;

use crate::error::AppError;

pub const CHANNEL: &str = "rfp_live";
const RESYNC: &str = "*";

#[derive(Debug, Clone)]
pub struct Signal {
    pub topic: String,
    pub version: i64,
}

/// Fan-out of signals to every open socket.
#[derive(Clone)]
pub struct LiveHub {
    tx: broadcast::Sender<Signal>,
}

impl Default for LiveHub {
    fn default() -> Self {
        Self::new()
    }
}

impl LiveHub {
    #[must_use]
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(1024);
        Self { tx }
    }

    pub fn send(&self, signal: Signal) {
        // No socket listening is fine: nothing to tell.
        let _ = self.tx.send(signal);
    }

    #[must_use]
    pub fn subscribe(&self) -> broadcast::Receiver<Signal> {
        self.tx.subscribe()
    }
}

#[must_use]
pub fn session_topic(code: &str) -> String {
    format!("session:{code}")
}

#[must_use]
pub fn evening_topic(code: &str) -> String {
    format!("evening:{code}")
}

/// Bump `topic` and notify, inside the caller's transaction.
///
/// # Errors
///
/// Fails on a database error; the caller's transaction then rolls back.
pub async fn touch(tx: &mut Transaction<'_, Postgres>, topic: &str) -> Result<(), AppError> {
    let version: i64 = sqlx::query_scalar(
        "INSERT INTO live_versions (topic, version) VALUES ($1, 1)
         ON CONFLICT (topic) DO UPDATE SET version = live_versions.version + 1
         RETURNING version",
    )
    .bind(topic)
    .fetch_one(&mut **tx)
    .await?;
    sqlx::query("SELECT pg_notify($1, $2)")
        .bind(CHANNEL)
        .bind(format!("{version} {topic}"))
        .execute(&mut **tx)
        .await?;
    Ok(())
}

async fn versions(pool: &PgPool, topics: &[String]) -> Result<BTreeMap<String, i64>, sqlx::Error> {
    let rows: Vec<(String, i64)> =
        sqlx::query_as("SELECT topic, version FROM live_versions WHERE topic = ANY($1)")
            .bind(topics)
            .fetch_all(pool)
            .await?;
    let mut map: BTreeMap<String, i64> = topics.iter().map(|t| (t.clone(), 0)).collect();
    map.extend(rows);
    Ok(map)
}

/// Relay Postgres notifications to the hub, forever. After a lost
/// connection every socket is told to resync.
pub async fn listen(pool: PgPool, hub: LiveHub) {
    loop {
        match PgListener::connect_with(&pool).await {
            Ok(mut listener) => {
                if let Err(e) = listener.listen(CHANNEL).await {
                    tracing::warn!(error = %e, "live: LISTEN failed");
                } else {
                    hub.send(Signal {
                        topic: RESYNC.into(),
                        version: 0,
                    });
                    loop {
                        match listener.recv().await {
                            Ok(n) => {
                                if let Some((v, topic)) = n.payload().split_once(' ')
                                    && let Ok(version) = v.parse()
                                {
                                    hub.send(Signal {
                                        topic: topic.to_string(),
                                        version,
                                    });
                                }
                            }
                            Err(e) => {
                                tracing::warn!(error = %e, "live: listener lost Postgres");
                                break;
                            }
                        }
                    }
                }
            }
            Err(e) => tracing::warn!(error = %e, "live: cannot connect listener"),
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
enum Out<'a> {
    Ready { versions: &'a BTreeMap<String, i64> },
    Changed { topic: &'a str, version: i64 },
    Resync { versions: &'a BTreeMap<String, i64> },
    Pong,
}

async fn send(ws: &mut WebSocket, out: &Out<'_>) -> bool {
    let Ok(text) = serde_json::to_string(out) else {
        return false;
    };
    ws.send(Message::Text(text.into())).await.is_ok()
}

/// Serve one socket following `topics`. The caller has checked access.
pub async fn socket(mut ws: WebSocket, pool: PgPool, hub: LiveHub, topics: Vec<String>) {
    let mut rx = hub.subscribe();
    let Ok(current) = versions(&pool, &topics).await else {
        return;
    };
    if !send(&mut ws, &Out::Ready { versions: &current }).await {
        return;
    }
    // A phone that lost its network keeps a socket that looks open: a
    // client silent for this long is dropped.
    let timeout = Duration::from_secs(60);
    let mut deadline = tokio::time::Instant::now() + timeout;
    loop {
        tokio::select! {
            signal = rx.recv() => {
                let resync = match signal {
                    Ok(s) if s.topic == RESYNC => true,
                    Ok(s) => {
                        if topics.contains(&s.topic)
                            && !send(&mut ws, &Out::Changed { topic: &s.topic, version: s.version }).await
                        {
                            return;
                        }
                        false
                    }
                    Err(RecvError::Lagged(_)) => true,
                    Err(RecvError::Closed) => return,
                };
                if resync {
                    let Ok(current) = versions(&pool, &topics).await else { return };
                    if !send(&mut ws, &Out::Resync { versions: &current }).await {
                        return;
                    }
                }
            }
            msg = ws.recv() => {
                match msg {
                    Some(Ok(Message::Text(text))) => {
                        deadline = tokio::time::Instant::now() + timeout;
                        if text.len() < 256 && text.contains("ping") && !send(&mut ws, &Out::Pong).await {
                            return;
                        }
                    }
                    Some(Ok(Message::Ping(_) | Message::Pong(_))) => {
                        deadline = tokio::time::Instant::now() + timeout;
                    }
                    Some(Ok(_)) | None | Some(Err(_)) => return,
                }
            }
            () = tokio::time::sleep_until(deadline) => return,
        }
    }
}
