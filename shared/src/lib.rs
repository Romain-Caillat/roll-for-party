//! The contract between the platform and its games ([Game modules](../../docs/platform/server/game-modules.md)).
//!
//! The platform owns accounts, sessions, storage, live updates and
//! evenings. A game owns its state and rules, and nothing else: it never
//! sees the database, the network or another game. It is written against
//! [`TypedGame`] and handed to the platform as a [`Game`] trait object.

use std::collections::BTreeMap;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

/// A player of a session: the platform's account id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PlayerId(pub Uuid);

/// Who looks at a projection of the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Viewer {
    /// A seated player: may see their own secrets.
    Player(PlayerId),
    /// Someone watching (an evening member not playing): public view only.
    Spectator,
}

/// Why an action or a start was refused. `code` is machine-readable and
/// translated by the front (`games.<id>.errors.<code>`).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{code}")]
pub struct GameError {
    pub code: String,
}

impl GameError {
    #[must_use]
    pub fn new(code: impl Into<String>) -> Self {
        Self { code: code.into() }
    }
}

/// Whether a bigger score is better (points) or a smaller one (tries).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ScoreOrder {
    HigherIsBetter,
    LowerIsBetter,
}

/// How a finished game ended, reported once to the platform
/// ([An evening has a winner](../../docs/rules/evenings/an-evening-has-a-winner.md)).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Outcome {
    /// Players grouped by rank, best first: `[[a], [b, c]]` means `a`
    /// first, `b` and `c` tied second.
    pub ranking: Vec<Vec<PlayerId>>,
    /// The score each player made, when the game has one (best score
    /// in the profile).
    pub scores: BTreeMap<PlayerId, i64>,
    /// Free numbers for the recap, by player: `{"wordsFound": 3}`.
    pub stats: BTreeMap<PlayerId, BTreeMap<String, i64>>,
}

/// What the platform shows about a game before it starts.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameInfo {
    /// Stable id, also the front folder and the i18n namespace.
    pub id: &'static str,
    pub min_players: usize,
    pub max_players: usize,
    /// The element of the lobby picture this game lights up, if any.
    pub lobby_layer: Option<&'static str>,
    /// Present when the game reports a score.
    pub score_order: Option<ScoreOrder>,
}

/// A game, written with its own types. The platform stores `State` as
/// JSON, so it must round-trip through serde without loss.
pub trait TypedGame: Send + Sync + 'static {
    type Settings: DeserializeOwned + Default;
    type State: Serialize + DeserializeOwned;
    type Action: DeserializeOwned;

    fn info(&self) -> GameInfo;

    /// A new game for `players`, in seat order. `seed` makes every random
    /// choice reproducible.
    ///
    /// # Errors
    ///
    /// Refuses settings the game cannot play.
    fn start(
        &self,
        settings: Self::Settings,
        players: &[PlayerId],
        seed: u64,
    ) -> Result<Self::State, GameError>;

    /// Apply one action of `player`. On error the state must be left as it was.
    ///
    /// # Errors
    ///
    /// Refuses an action that is not allowed now (not your turn, full column…).
    fn act(
        &self,
        state: &mut Self::State,
        player: PlayerId,
        action: Self::Action,
        now_ms: i64,
    ) -> Result<(), GameError>;

    /// What `viewer` may see. Never leaks another player's secret.
    fn player_view(&self, state: &Self::State, viewer: Viewer) -> Value;

    /// What the TV shows: public information only.
    fn tv_view(&self, state: &Self::State) -> Value;

    /// `Some` once the game is over.
    fn outcome(&self, state: &Self::State) -> Option<Outcome>;
}

/// A game as the platform holds it: JSON in, JSON out.
pub trait Game: Send + Sync {
    fn info(&self) -> GameInfo;

    /// # Errors
    ///
    /// `invalidSettings` when the settings do not parse, or the game's own refusal.
    fn start(&self, settings: &Value, players: &[PlayerId], seed: u64) -> Result<Value, GameError>;

    /// # Errors
    ///
    /// `invalidAction` when the action does not parse, or the game's own refusal.
    fn act(
        &self,
        state: &Value,
        player: PlayerId,
        action: &Value,
        now_ms: i64,
    ) -> Result<Value, GameError>;

    fn player_view(&self, state: &Value, viewer: Viewer) -> Value;
    fn tv_view(&self, state: &Value) -> Value;
    fn outcome(&self, state: &Value) -> Option<Outcome>;
}

/// Wraps a [`TypedGame`] into a [`Game`].
pub struct Erased<G>(pub G);

fn parse<T: DeserializeOwned>(value: &Value, code: &str) -> Result<T, GameError> {
    serde_json::from_value(value.clone()).map_err(|_| GameError::new(code))
}

fn state_of<G: TypedGame>(state: &Value) -> Result<G::State, GameError> {
    parse(state, "corruptState")
}

impl<G: TypedGame> Game for Erased<G> {
    fn info(&self) -> GameInfo {
        self.0.info()
    }

    fn start(&self, settings: &Value, players: &[PlayerId], seed: u64) -> Result<Value, GameError> {
        let settings: G::Settings = if settings.is_null() {
            G::Settings::default()
        } else {
            parse(settings, "invalidSettings")?
        };
        let state = self.0.start(settings, players, seed)?;
        serde_json::to_value(state).map_err(|_| GameError::new("corruptState"))
    }

    fn act(
        &self,
        state: &Value,
        player: PlayerId,
        action: &Value,
        now_ms: i64,
    ) -> Result<Value, GameError> {
        let mut typed = state_of::<G>(state)?;
        let action: G::Action = parse(action, "invalidAction")?;
        self.0.act(&mut typed, player, action, now_ms)?;
        serde_json::to_value(typed).map_err(|_| GameError::new("corruptState"))
    }

    fn player_view(&self, state: &Value, viewer: Viewer) -> Value {
        state_of::<G>(state).map_or(Value::Null, |s| self.0.player_view(&s, viewer))
    }

    fn tv_view(&self, state: &Value) -> Value {
        state_of::<G>(state).map_or(Value::Null, |s| self.0.tv_view(&s))
    }

    fn outcome(&self, state: &Value) -> Option<Outcome> {
        state_of::<G>(state).ok().and_then(|s| self.0.outcome(&s))
    }
}

/// Evening points for one game: with `n` players, rank 1 earns `n`, the
/// last rank earns 1; tied players share the best rank of their group
/// ([An evening has a winner](../../docs/rules/evenings/an-evening-has-a-winner.md)).
#[must_use]
pub fn points_by_rank(ranking: &[Vec<PlayerId>]) -> BTreeMap<PlayerId, i64> {
    let n: usize = ranking.iter().map(Vec::len).sum();
    let mut points = BTreeMap::new();
    let mut seen = 0usize;
    for group in ranking {
        let rank = seen + 1;
        let earned = i64::try_from(n + 1 - rank).unwrap_or(0);
        for player in group {
            points.insert(*player, earned);
        }
        seen += group.len();
    }
    points
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(n: u128) -> PlayerId {
        PlayerId(Uuid::from_u128(n))
    }

    #[test]
    fn first_earns_player_count_last_earns_one() {
        let pts = points_by_rank(&[vec![p(1)], vec![p(2)], vec![p(3)]]);
        assert_eq!(pts[&p(1)], 3);
        assert_eq!(pts[&p(2)], 2);
        assert_eq!(pts[&p(3)], 1);
    }

    #[test]
    fn tied_players_share_the_best_rank() {
        let pts = points_by_rank(&[vec![p(1), p(2)], vec![p(3)]]);
        assert_eq!(pts[&p(1)], 3);
        assert_eq!(pts[&p(2)], 3);
        assert_eq!(pts[&p(3)], 1);
    }

    #[test]
    fn a_two_player_draw_gives_both_two() {
        let pts = points_by_rank(&[vec![p(1), p(2)]]);
        assert_eq!(pts.values().copied().collect::<Vec<_>>(), vec![2, 2]);
    }
}
