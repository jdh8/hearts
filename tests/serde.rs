#![cfg(feature = "serde")]
//! Serialization shapes and validated `Round` snapshots

use hearts::{Card, Hand, PassDirection, Phase, Rank, Round, RoundResult, Rules, Seat, Trick};
use serde_json::{Value, json};

fn hand(s: &str) -> Hand {
    s.parse().unwrap()
}

fn suit_deal() -> [Hand; 4] {
    [
        hand("23456789TJQKA..."),
        hand(".23456789TJQKA.."),
        hand("..23456789TJQKA."),
        hand("...23456789TJQKA"),
    ]
}

fn left_passes() -> [Hand; 4] {
    [
        hand("234..."),
        hand(".234.."),
        hand("..234."),
        hand("...234"),
    ]
}

fn passing_round() -> Round {
    let mut round = Round::from_deal(Rules::new(), PassDirection::Left, suit_deal()).unwrap();
    let passes = left_passes();
    round
        .pass(Seat::South, passes[Seat::South as usize])
        .unwrap();
    round
        .pass(Seat::North, passes[Seat::North as usize])
        .unwrap();
    round
}

fn playing_round() -> Round {
    let mut round = Round::from_deal(Rules::new(), PassDirection::Left, suit_deal()).unwrap();
    let passes = left_passes();
    // Seats may submit passes in any order; the fourth starts play.
    for seat in [Seat::West, Seat::East, Seat::North, Seat::South] {
        round.pass(seat, passes[seat as usize]).unwrap();
    }
    // Four complete tricks and half of the fifth give both history forms.
    for _ in 0..18 {
        let seat = round.turn().unwrap();
        let card = round.legal_plays(seat).into_iter().next().unwrap();
        round.play(seat, card).unwrap();
    }
    round
}

fn finished_round() -> Round {
    let mut round = Round::from_deal(Rules::new(), PassDirection::Hold, suit_deal()).unwrap();
    while let Some(seat) = round.turn() {
        let card = round.legal_plays(seat).into_iter().next().unwrap();
        round.play(seat, card).unwrap();
    }
    round
}

fn roundtrip(round: &Round) {
    let json = serde_json::to_value(round).unwrap();
    assert_eq!(serde_json::from_value::<Round>(json).unwrap(), *round);
}

fn rejects(mut json: Value, patch: impl FnOnce(&mut Value)) {
    patch(&mut json);
    assert!(serde_json::from_value::<Round>(json).is_err());
}

#[test]
fn encoding_shapes() {
    // Display-backed cards serialize in canonical rank-first form.
    assert_eq!(json!("♠Q".parse::<Card>().unwrap()), json!("Q♠"));
    assert_eq!(json!(hand("234.56T.9JK.QA")), json!("234.56T.9JK.QA"));

    // Rank is a transparent number and fieldless enums use variant names.
    assert_eq!(json!(Rank::A), json!(14));
    assert_eq!(json!(Seat::North), json!("North"));
    assert_eq!(json!(Phase::Playing), json!("Playing"));

    // A result is its validated four-seat array.
    assert_eq!(json!(RoundResult::new([26, 0, 0, 0])), json!([26, 0, 0, 0]));

    assert_eq!(serde_json::from_value::<Rank>(json!(14)).unwrap(), Rank::A);
    assert!(serde_json::from_value::<Rank>(json!(15)).is_err());
    assert!(serde_json::from_value::<Hand>(json!("A23...")).is_err());
}

#[test]
fn round_snapshots_roundtrip() {
    let passing = passing_round();
    assert_eq!(passing.phase(), Phase::Passing);
    assert!(passing.passed(Seat::North).is_some());
    assert!(passing.passed(Seat::South).is_some());
    assert!(passing.passed(Seat::East).is_none());
    roundtrip(&passing);

    let playing = playing_round();
    assert_eq!(playing.phase(), Phase::Playing);
    assert_eq!(playing.tricks().len(), 4);
    assert_eq!(playing.current_trick().unwrap().len(), 2);
    roundtrip(&playing);

    let finished = finished_round();
    assert_eq!(finished.phase(), Phase::Finished);
    assert_eq!(finished.result(), Some(RoundResult::new([26, 0, 0, 0])));
    roundtrip(&finished);
}

#[test]
fn corrupt_deals_and_passes_are_rejected() {
    let fresh = Round::from_deal(Rules::new(), PassDirection::Left, suit_deal()).unwrap();
    let json = serde_json::to_value(fresh).unwrap();
    assert!(serde_json::from_value::<Round>(json.clone()).is_ok());

    // Keep the hand at 13 cards but duplicate 2♣ from North into East.
    rejects(json.clone(), |v| v["hands"][1] = json!("2.3456789TJQKA.."));
    // Remove A♣, leaving North with a 12-card deal.
    rejects(json, |v| v["hands"][0] = json!("23456789TJQK..."));

    // Make North's recorded pass two cards and put the third back in its hand,
    // so deal reconstruction succeeds before pass-count validation rejects it.
    let json = serde_json::to_value(passing_round()).unwrap();
    rejects(json, |v| {
        v["passes"][0] = json!("23...");
        v["hands"][0] = json!("456789TJQKA...");
    });

    // Hold deals never accept a pass record.
    let hold = Round::from_deal(Rules::new(), PassDirection::Hold, suit_deal()).unwrap();
    let json = serde_json::to_value(hold).unwrap();
    rejects(json, |v| {
        v["passes"][0] = json!("234...");
        // Swap North's low clubs for East's low diamonds in the reconstructed
        // deal. The oversized snapshot hand then reconstructs to 13 cards,
        // ensuring rejection comes from attempting a pass during a hold deal.
        v["hands"][0] = json!("23456789TJQKA.234..");
        v["hands"][1] = json!("234.56789TJQKA..");
    });
}

#[test]
fn corrupt_play_history_and_result_are_rejected() {
    let playing = playing_round();
    let json = serde_json::to_value(&playing).unwrap();
    assert!(serde_json::from_value::<Round>(json.clone()).is_ok());

    // North won trick zero, so another leader on trick one breaks the chain.
    rejects(json.clone(), |v| v["tricks"][1]["leader"] = json!("East"));

    // East legally followed clubs in trick one and discarded a diamond in
    // trick three. Swap those plays: East then revokes while still holding
    // the club that the corrupted history postpones until trick three.
    rejects(json, |v| {
        let club = v["tricks"][1]["cards"][1].clone();
        let diamond = v["tricks"][3]["cards"][1].clone();
        v["tricks"][1]["cards"][1] = diamond;
        v["tricks"][3]["cards"][1] = club;
    });

    // The alternative array is valid alone but does not match the replay.
    let finished = finished_round();
    let json = serde_json::to_value(finished).unwrap();
    rejects(json, |v| v["result"] = json!([0, 26, 0, 0]));
}

#[test]
fn invalid_results_are_rejected() {
    // Wrong total.
    assert!(serde_json::from_value::<RoundResult>(json!([25, 0, 0, 0])).is_err());
    // The total is 26, but nobody can be the Q♠ taker.
    assert!(serde_json::from_value::<RoundResult>(json!([12, 12, 1, 1])).is_err());
}

#[test]
fn gapped_or_repeated_tricks_are_rejected() {
    // A gap in the play order would misattribute cards to seats.
    let gapped = r#"{"leader":"North","cards":[null,"2♣",null,"5♣"]}"#;
    assert!(serde_json::from_str::<Trick>(gapped).is_err());

    // The same card twice is physically impossible.
    let repeated = r#"{"leader":"North","cards":["2♣","2♣",null,null]}"#;
    assert!(serde_json::from_str::<Trick>(repeated).is_err());

    let genuine = r#"{"leader":"North","cards":["2♣","5♣",null,null]}"#;
    let trick: Trick = serde_json::from_str(genuine).unwrap();
    assert_eq!(trick.len(), 2);
}
