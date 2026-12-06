//! The games this server plays ([Game catalog](../../docs/rules/games/game-catalog.md)).
//! A game is added here and nowhere else in the server.

use crate::state::Games;

#[must_use]
pub fn registry() -> Games {
    Games::default()
}
