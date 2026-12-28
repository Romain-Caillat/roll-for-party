use rfp_shared::{Erased, Game, PlayerId, TypedGame, Viewer};
use serde_json::json;

use super::*;

fn p(n: u128) -> PlayerId {
    PlayerId(uuid::Uuid::from_u128(n))
}

fn start(rounds: u8) -> State {
    Puissance4
        .start(Settings { rounds }, &[p(1), p(2)], 42)
        .unwrap()
}

/// Play `column` for whoever's turn it is.
fn drop(state: &mut State, column: usize) -> Result<(), GameError> {
    let player = state.players[state.turn as usize];
    Puissance4.act(state, player, Action::Drop { column }, 0)
}

/// The current first player wins with a vertical four in column 0,
/// the other player answering in column 1.
fn win_round(state: &mut State) -> u8 {
    let winner = state.turn;
    for _ in 0..3 {
        drop(state, 0).unwrap();
        drop(state, 1).unwrap();
    }
    drop(state, 0).unwrap();
    winner
}

#[test]
fn needs_two_players_and_a_valid_series() {
    assert_eq!(
        Puissance4
            .start(Settings::default(), &[p(1)], 0)
            .unwrap_err()
            .code,
        "twoPlayers"
    );
    assert_eq!(
        Puissance4
            .start(Settings { rounds: 2 }, &[p(1), p(2)], 0)
            .unwrap_err()
            .code,
        "invalidRounds"
    );
}

#[test]
fn tokens_fall_to_the_bottom_and_turns_alternate() {
    let mut s = start(1);
    let first = s.turn;
    drop(&mut s, 3).unwrap();
    assert_eq!(s.board[ROWS - 1][3], Some(first));
    assert_eq!(s.turn, 1 - first);
    drop(&mut s, 3).unwrap();
    assert_eq!(s.board[ROWS - 2][3], Some(1 - first));
    assert_eq!(s.last_move, Some((ROWS - 2, 3)));
}

#[test]
fn refuses_out_of_turn_full_and_unknown_columns() {
    let mut s = start(1);
    let waiting = s.players[1 - s.turn as usize];
    let before = s.clone();
    assert_eq!(
        Puissance4
            .act(&mut s, waiting, Action::Drop { column: 0 }, 0)
            .unwrap_err()
            .code,
        "notYourTurn"
    );
    assert_eq!(drop(&mut s, COLS).unwrap_err().code, "invalidColumn");
    assert_eq!(
        Puissance4
            .act(&mut s, p(9), Action::Drop { column: 0 }, 0)
            .unwrap_err()
            .code,
        "notAPlayer"
    );
    assert_eq!(s, before);
    // Six tokens alternating in one column: nobody aligns four.
    for _ in 0..ROWS {
        drop(&mut s, 6).unwrap();
    }
    assert_eq!(drop(&mut s, 6).unwrap_err().code, "columnFull");
}

#[test]
fn four_in_a_row_wins_in_every_direction() {
    let board = |cells: &[(usize, usize)]| {
        let mut b = empty_board();
        for (r, c) in cells {
            b[*r][*c] = Some(0);
        }
        b
    };
    let horizontal = board(&[(5, 1), (5, 2), (5, 3), (5, 4)]);
    assert_eq!(win_line(&horizontal, 5, 3).unwrap().len(), 4);
    let diagonal = board(&[(5, 0), (4, 1), (3, 2), (2, 3)]);
    assert!(win_line(&diagonal, 3, 2).is_some());
    let anti = board(&[(2, 0), (3, 1), (4, 2), (5, 3)]);
    assert!(win_line(&anti, 2, 0).is_some());
    let three = board(&[(5, 0), (5, 1), (5, 2)]);
    assert!(win_line(&three, 5, 1).is_none());
}

#[test]
fn a_single_round_ends_the_game_with_the_winner_first() {
    let mut s = start(1);
    let winner = win_round(&mut s);
    assert!(s.finished);
    assert_eq!(s.win_line.as_ref().unwrap().len(), 4);
    let out = Puissance4.outcome(&s).unwrap();
    assert_eq!(
        out.ranking,
        vec![
            vec![s.players[winner as usize]],
            vec![s.players[1 - winner as usize]]
        ]
    );
    assert_eq!(drop(&mut s, 3).unwrap_err().code, "gameOver");
}

#[test]
fn a_full_grid_is_a_draw_and_a_drawn_series_is_a_tie() {
    let mut s = start(1);
    // No four anywhere in this pattern; only the top-left cell is left.
    for (r, row) in s.board.iter_mut().enumerate() {
        for (c, cell) in row.iter_mut().enumerate() {
            *cell = Some(((c / 2 + r) % 2) as u8);
        }
    }
    s.board[0][0] = None;
    s.turn = 0;
    drop(&mut s, 0).unwrap();
    assert!(s.win_line.is_none());
    assert!(s.finished);
    assert_eq!(
        Puissance4.outcome(&s).unwrap().ranking,
        vec![vec![p(1), p(2)]]
    );
}

#[test]
fn a_best_of_three_stops_once_someone_has_two_wins() {
    let mut s = start(3);
    let mut wins = [0u8; 2];
    while !s.finished {
        assert!(Puissance4.outcome(&s).is_none());
        wins[win_round(&mut s) as usize] += 1;
        if !s.finished {
            assert!(s.round_over);
            assert_eq!(drop(&mut s, 3).unwrap_err().code, "roundOver");
            let anyone = s.players[0];
            Puissance4
                .act(&mut s, anyone, Action::NextRound, 0)
                .unwrap();
            assert!(s.board.iter().flatten().all(Option::is_none));
        }
    }
    assert_eq!(s.wins, wins);
    assert_eq!(wins.iter().max(), Some(&2));
    assert!(s.played <= 3);
    let out = Puissance4.outcome(&s).unwrap();
    assert_eq!(out.ranking.len(), 2);
    assert_eq!(out.stats[&out.ranking[0][0]]["roundsWon"], 2);
}

#[test]
fn the_json_contract_round_trips() {
    let game = Erased(Puissance4);
    let state = game
        .start(&json!({ "rounds": 3 }), &[p(1), p(2)], 7)
        .unwrap();
    let turn = state["turn"].as_u64().unwrap() as usize;
    let mover = [p(1), p(2)][turn];
    let state = game
        .act(&state, mover, &json!({ "type": "drop", "column": 3 }), 0)
        .unwrap();
    assert_eq!(state["board"][5][3], turn);
    let view = game.player_view(&state, Viewer::Player(p(2)));
    assert_eq!(view["you"], 1);
    assert_eq!(view["round"], 1);
    assert!(game.tv_view(&state)["you"].is_null());
    assert_eq!(
        game.act(&state, mover, &json!({ "type": "jump" }), 0)
            .unwrap_err()
            .code,
        "invalidAction"
    );
}
