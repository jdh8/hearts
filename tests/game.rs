//! The scoreboard: accumulation, the rotation, and shared victories.

use hearts::game::GameError;
use hearts::{Game, PassDirection, RoundResult, Rules, Seat};

#[test]
fn scores_accumulate_and_rotation_advances() {
    let mut game = Game::new(Rules::new());
    assert_eq!(game.scores(), [0; 4]);
    assert_eq!(game.deals(), 0);
    assert_eq!(game.next_direction(), PassDirection::Left);
    assert!(!game.is_over());
    assert_eq!(game.final_score(), None);

    game.record(RoundResult::new([13, 13, 0, 0])).unwrap();
    assert_eq!(game.scores(), [13, 13, 0, 0]);
    assert_eq!(game.next_direction(), PassDirection::Right);

    game.record(RoundResult::new([0, 1, 12, 13])).unwrap();
    assert_eq!(game.scores(), [13, 14, 12, 13]);
    assert_eq!(game.next_direction(), PassDirection::Across);

    game.record(RoundResult::new([20, 2, 2, 2])).unwrap();
    assert_eq!(game.next_direction(), PassDirection::Hold);

    game.record(RoundResult::new([16, 4, 3, 3])).unwrap();
    assert_eq!(game.deals(), 4);
    assert_eq!(game.next_direction(), PassDirection::Left);
    assert_eq!(game.score(Seat::North), 49);
}

#[test]
fn moons_charge_the_opponents() {
    let mut game = Game::new(Rules::new());
    game.record(RoundResult::new([0, 26, 0, 0])).unwrap();
    assert_eq!(game.scores(), [26, 0, 26, 26]);
}

#[test]
fn crossing_the_target_ends_the_game_and_ties_share() {
    let mut rules = Rules::new();
    rules.game_target = 50;
    let mut game = Game::new(rules);

    game.record(RoundResult::new([13, 13, 0, 0])).unwrap();
    game.record(RoundResult::new([13, 13, 0, 0])).unwrap();
    assert!(!game.is_over());
    game.record(RoundResult::new([25, 1, 0, 0])).unwrap();
    assert!(game.is_over());

    let settled = game.final_score().unwrap();
    assert_eq!(settled.totals, [51, 27, 0, 0]);
    // South and West both sit on 0: the victory is shared.
    assert_eq!(
        settled.winners().collect::<Vec<_>>(),
        [Seat::South, Seat::West]
    );
    assert_eq!(settled.winner(), None);
}

#[test]
fn already_over_is_rejected() {
    let mut rules = Rules::new();
    rules.game_target = 26;
    let mut game = Game::new(rules);
    game.record(RoundResult::new([26, 0, 0, 0])).unwrap();
    assert!(game.is_over());
    assert_eq!(
        game.record(RoundResult::new([26, 0, 0, 0])).unwrap_err(),
        GameError::AlreadyOver
    );
}

#[test]
fn unique_winner() {
    let mut rules = Rules::new();
    rules.game_target = 50;
    let mut game = Game::new(rules);
    game.record(RoundResult::new([13, 13, 0, 0])).unwrap();
    game.record(RoundResult::new([13, 13, 0, 0])).unwrap();
    game.record(RoundResult::new([24, 0, 2, 0])).unwrap();
    let settled = game.final_score().unwrap();
    assert_eq!(settled.totals, [50, 26, 2, 0]);
    assert_eq!(settled.winner(), Some(Seat::West));
    assert_eq!(settled.winners().collect::<Vec<_>>(), [Seat::West]);
}
