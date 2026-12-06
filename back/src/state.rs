use std::collections::BTreeMap;
use std::sync::Arc;

use rfp_shared::Game;
use sqlx::PgPool;

use crate::live::LiveHub;

/// The games this server plays, by id. Built once at startup
/// ([Game modules](../../docs/platform/server/game-modules.md)).
#[derive(Default)]
pub struct Games {
    map: BTreeMap<&'static str, Box<dyn Game>>,
}

impl Games {
    #[must_use]
    pub fn with(mut self, game: impl Game + 'static) -> Self {
        let id = game.info().id;
        self.map.insert(id, Box::new(game));
        self
    }

    #[must_use]
    pub fn get(&self, id: &str) -> Option<&dyn Game> {
        self.map.get(id).map(AsRef::as_ref)
    }

    pub fn all(&self) -> impl Iterator<Item = &dyn Game> {
        self.map.values().map(AsRef::as_ref)
    }
}

/// Everything a handler needs, cheap to clone.
#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub games: Arc<Games>,
    pub hub: LiveHub,
    /// Development only: identity for requests without `X-NB-User`.
    pub dev_identity: Option<Arc<(String, String)>>,
}

impl AppState {
    #[must_use]
    pub fn new(pool: PgPool, games: Games, dev_identity: Option<(String, String)>) -> Self {
        Self {
            pool,
            games: Arc::new(games),
            hub: LiveHub::new(),
            dev_identity: dev_identity.map(Arc::new),
        }
    }
}
