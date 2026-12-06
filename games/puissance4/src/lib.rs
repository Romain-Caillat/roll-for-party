//! Puissance 4 (Connect Four): two players, a 7x6 grid, gravity, four in a
//! row wins, a full grid is a draw. Played as a series of 1, 3 or 5 rounds
//! ([Game catalog](../../../docs/rules/games/game-catalog.md)).

use std::collections::BTreeMap;

use rfp_shared::{GameError, GameInfo, Outcome, PlayerId, TypedGame, Viewer};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const ROWS: usize = 6;
pub const COLS: usize = 7;

fn err(code: &str) -> GameError {
    GameError::new(code)
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Rounds in the series: 1, 3 or 5. The series stops as soon as one
    /// player can no longer be caught.
    pub rounds: u8,
}

impl Default for Settings {
    fn default() -> Self {
        Self { rounds: 1 }
    }
}

/// A grid cell: `None` or the seat (0 or 1) whose token is there.
pub type Cell = Option<u8>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    pub players: [PlayerId; 2],
    pub rounds: u8,
    /// Rounds won by each seat.
    pub wins: [u8; 2],
    /// Rounds played, draws included.
    pub played: u8,
    /// Rows top to bottom.
    pub board: Vec<Vec<Cell>>,
    /// Seat to play.
    pub turn: u8,
    pub last_move: Option<(usize, usize)>,
    /// The four (or more) aligned cells of the round just won.
    pub win_line: Option<Vec<(usize, usize)>>,
    /// The round is over and waits for a player to start the next one.
    pub round_over: bool,
    /// The series is over.
    pub finished: bool,
    /// Random state for each round's first player.
    pub rng: u64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Action {
    /// Drop a token in a column (0 = left).
    Drop { column: usize },
    /// Start the next round of the series.
    NextRound,
}

/// SplitMix64: small, seedable, good enough to pick who starts.
fn next_random(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn empty_board() -> Vec<Vec<Cell>> {
    vec![vec![None; COLS]; ROWS]
}

/// The aligned cells through `(row, col)`, if they make four or more.
#[must_use]
pub fn win_line(board: &[Vec<Cell>], row: usize, col: usize) -> Option<Vec<(usize, usize)>> {
    let colour = board[row][col]?;
    let at = |r: isize, c: isize| -> bool {
        (0..ROWS as isize).contains(&r)
            && (0..COLS as isize).contains(&c)
            && board[r as usize][c as usize] == Some(colour)
    };
    for (dr, dc) in [(0, 1), (1, 0), (1, 1), (1, -1)] {
        let mut cells = vec![(row, col)];
        for sign in [1, -1] {
            let (mut r, mut c) = (row as isize, col as isize);
            loop {
                r += dr * sign;
                c += dc * sign;
                if !at(r, c) {
                    break;
                }
                cells.push((r as usize, c as usize));
            }
        }
        if cells.len() >= 4 {
            cells.sort_unstable();
            return Some(cells);
        }
    }
    None
}

impl State {
    fn seat(&self, player: PlayerId) -> Option<u8> {
        self.players
            .iter()
            .position(|p| *p == player)
            .map(|i| i as u8)
    }

    fn new_round(&mut self) {
        self.board = empty_board();
        self.turn = (next_random(&mut self.rng) % 2) as u8;
        self.last_move = None;
        self.win_line = None;
        self.round_over = false;
    }

    /// Wins needed to take the series before its last round.
    fn majority(&self) -> u8 {
        self.rounds / 2 + 1
    }

    fn end_round(&mut self, winner: Option<u8>) {
        self.played += 1;
        if let Some(seat) = winner {
            self.wins[seat as usize] += 1;
        }
        self.round_over = true;
        self.finished =
            self.played >= self.rounds || self.wins.iter().any(|w| *w >= self.majority());
    }

    fn view(&self, you: Option<u8>) -> Value {
        json!({
            "board": self.board,
            "players": self.players,
            "turn": self.turn,
            "rounds": self.rounds,
            "round": if self.round_over { self.played } else { self.played + 1 },
            "wins": self.wins,
            "lastMove": self.last_move,
            "winLine": self.win_line,
            "roundOver": self.round_over,
            "finished": self.finished,
            "you": you,
        })
    }
}

pub struct Puissance4;

impl TypedGame for Puissance4 {
    type Settings = Settings;
    type State = State;
    type Action = Action;

    fn info(&self) -> GameInfo {
        GameInfo {
            id: "puissance4",
            min_players: 2,
            max_players: 2,
            lobby_layer: Some("puissance4"),
            score_order: None,
        }
    }

    fn start(
        &self,
        settings: Settings,
        players: &[PlayerId],
        seed: u64,
    ) -> Result<State, GameError> {
        if ![1, 3, 5].contains(&settings.rounds) {
            return Err(err("invalidRounds"));
        }
        let [a, b] = players else {
            return Err(err("twoPlayers"));
        };
        let mut state = State {
            players: [*a, *b],
            rounds: settings.rounds,
            wins: [0, 0],
            played: 0,
            board: empty_board(),
            turn: 0,
            last_move: None,
            win_line: None,
            round_over: false,
            finished: false,
            rng: seed,
        };
        state.new_round();
        Ok(state)
    }

    fn act(
        &self,
        state: &mut State,
        player: PlayerId,
        action: Action,
        _now_ms: i64,
    ) -> Result<(), GameError> {
        let seat = state.seat(player).ok_or_else(|| err("notAPlayer"))?;
        if state.finished {
            return Err(err("gameOver"));
        }
        match action {
            Action::NextRound => {
                if !state.round_over {
                    return Err(err("roundNotOver"));
                }
                state.new_round();
            }
            Action::Drop { column } => {
                if state.round_over {
                    return Err(err("roundOver"));
                }
                if seat != state.turn {
                    return Err(err("notYourTurn"));
                }
                if column >= COLS {
                    return Err(err("invalidColumn"));
                }
                let row = (0..ROWS)
                    .rev()
                    .find(|r| state.board[*r][column].is_none())
                    .ok_or_else(|| err("columnFull"))?;
                state.board[row][column] = Some(seat);
                state.last_move = Some((row, column));
                if let Some(line) = win_line(&state.board, row, column) {
                    state.win_line = Some(line);
                    state.end_round(Some(seat));
                } else if state.board[0].iter().all(Option::is_some) {
                    state.end_round(None);
                } else {
                    state.turn = 1 - seat;
                }
            }
        }
        Ok(())
    }

    fn player_view(&self, state: &State, viewer: Viewer) -> Value {
        let you = match viewer {
            Viewer::Player(p) => state.seat(p),
            Viewer::Spectator => None,
        };
        state.view(you)
    }

    fn tv_view(&self, state: &State) -> Value {
        state.view(None)
    }

    fn outcome(&self, state: &State) -> Option<Outcome> {
        if !state.finished {
            return None;
        }
        let [a, b] = state.players;
        let ranking = match state.wins[0].cmp(&state.wins[1]) {
            std::cmp::Ordering::Greater => vec![vec![a], vec![b]],
            std::cmp::Ordering::Less => vec![vec![b], vec![a]],
            std::cmp::Ordering::Equal => vec![vec![a, b]],
        };
        let stats = state
            .players
            .iter()
            .zip(state.wins)
            .map(|(p, w)| {
                (
                    *p,
                    BTreeMap::from([("roundsWon".to_string(), i64::from(w))]),
                )
            })
            .collect();
        Some(Outcome {
            ranking,
            scores: BTreeMap::new(),
            stats,
        })
    }
}

#[cfg(test)]
mod tests;
