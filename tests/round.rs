//! Scripted rounds: every rule and every [`RoundError`] variant.

use hearts::round::{DealError, InvalidResult, RoundError};
use hearts::{Card, Hand, PassDirection, Phase, Round, RoundResult, Rules, Seat, Suit};

fn hand(s: &str) -> Hand {
    s.parse().unwrap()
}

fn card(s: &str) -> Card {
    s.parse().unwrap()
}

/// Each seat holds one whole suit: North clubs, East diamonds, South hearts,
/// West spades.  On a hold deal North leads every trick and shoots the moon.
fn suit_per_seat() -> [Hand; 4] {
    [
        hand("23456789TJQKA..."),
        hand(".23456789TJQKA.."),
        hand("..23456789TJQKA."),
        hand("...23456789TJQKA"),
    ]
}

/// Drive a round to completion, always playing the lowest legal card.
fn drive(round: &mut Round) {
    while let Some(seat) = round.turn() {
        let lowest = round.legal_plays(seat).into_iter().next().unwrap();
        round.play(seat, lowest).unwrap();
    }
}

#[test]
fn deal_validation() {
    // A 12-card hand
    let short = [
        hand("23456789TJQK..."),
        hand(".23456789TJQKA.."),
        hand("..23456789TJQKA."),
        hand("...23456789TJQKA"),
    ];
    assert_eq!(
        Round::from_deal(Rules::new(), PassDirection::Hold, short).unwrap_err(),
        DealError::WrongHandSize
    );

    // The 2♣ dealt twice
    let repeated = [
        hand("23456789TJQKA..."),
        hand("2.23456789TJQK.."),
        hand("..23456789TJQKA."),
        hand("...23456789TJQKA"),
    ];
    assert_eq!(
        Round::from_deal(Rules::new(), PassDirection::Hold, repeated).unwrap_err(),
        DealError::RepeatedCard
    );

    // Thirteen set bits that are not all cards (bit 0 of the club lane
    // smuggled via from_bits_retain, a real club dropped)
    let smuggled = [
        Hand::from_bits_retain(hand("3456789TJQKA...").to_bits() | 1),
        hand(".23456789TJQKA.."),
        hand("..23456789TJQKA."),
        hand("...23456789TJQKA"),
    ];
    assert_eq!(smuggled[0].len(), 13);
    assert_eq!(
        Round::from_deal(Rules::new(), PassDirection::Hold, smuggled).unwrap_err(),
        DealError::UnknownCard
    );
}

#[test]
fn hold_skips_passing_and_moon_is_recorded() {
    let mut round = Round::from_deal(Rules::new(), PassDirection::Hold, suit_per_seat()).unwrap();
    assert_eq!(round.phase(), Phase::Playing);
    assert_eq!(round.direction(), PassDirection::Hold);
    assert_eq!(round.turn(), Some(Seat::North));
    assert_eq!(
        round.pass(Seat::North, hand("234...")).unwrap_err(),
        RoundError::WrongPhase(Phase::Playing)
    );

    // South, void in clubs with nothing but hearts, is forced to bleed a
    // heart on the very first trick.
    round.play(Seat::North, card("2♣")).unwrap();
    round.play(Seat::East, card("2♦")).unwrap();
    assert_eq!(round.legal_plays(Seat::South), hand("..23456789TJQKA."));
    round.play(Seat::South, card("2♥")).unwrap();
    assert!(round.hearts_broken());
    round.play(Seat::West, card("2♠")).unwrap();

    assert_eq!(round.tricks().len(), 1);
    assert_eq!(round.tricks()[0].winner(), Some(Seat::North));
    assert_eq!(round.points_taken(Seat::North), 1);

    drive(&mut round);
    assert_eq!(round.phase(), Phase::Finished);
    assert_eq!(round.tricks().len(), 13);
    assert_eq!(round.turn(), None);
    assert_eq!(round.current_trick(), None);
    assert_eq!(round.legal_plays(Seat::North), Hand::EMPTY);
    assert!(
        round
            .tricks()
            .iter()
            .all(|trick| trick.winner() == Some(Seat::North))
    );

    let result = round.result().unwrap();
    assert_eq!(result.points(), [26, 0, 0, 0]);
    assert_eq!(result.shooter(), Some(Seat::North));
    assert_eq!(result.scores(round.rules()), [0, 26, 26, 26]);
    assert_eq!(round.taken(Seat::North) & Hand::PENALTIES, Hand::PENALTIES);
    assert_eq!(round.played(), Hand::ALL);

    assert_eq!(
        round.play(Seat::North, card("2♣")).unwrap_err(),
        RoundError::WrongPhase(Phase::Finished)
    );
    assert_eq!(
        round.pass(Seat::North, hand("234...")).unwrap_err(),
        RoundError::WrongPhase(Phase::Finished)
    );
}

#[test]
fn passing_collects_and_exchanges() {
    let mut round = Round::from_deal(Rules::new(), PassDirection::Left, suit_per_seat()).unwrap();
    assert_eq!(round.phase(), Phase::Passing);
    assert_eq!(round.turn(), None);
    assert_eq!(round.current_trick(), None);
    assert_eq!(round.legal_plays(Seat::North), Hand::EMPTY);
    assert_eq!(
        round.play(Seat::North, card("2♣")).unwrap_err(),
        RoundError::WrongPhase(Phase::Passing)
    );

    assert_eq!(
        round.pass(Seat::North, hand("23...")).unwrap_err(),
        RoundError::WrongPassCount(2)
    );
    assert_eq!(
        round.pass(Seat::North, hand("2345...")).unwrap_err(),
        RoundError::WrongPassCount(4)
    );
    assert_eq!(
        round.pass(Seat::North, hand(".234..")).unwrap_err(),
        RoundError::NotInHand(card("2♦"))
    );

    // Two real clubs plus a garbage bit count as three, but garbage is
    // rejected before it can corrupt the exchange.
    let smuggled = Hand::from_bits_retain(hand("23...").to_bits() | 1);
    assert_eq!(smuggled.len(), 3);
    assert_eq!(
        round.pass(Seat::North, smuggled).unwrap_err(),
        RoundError::UnknownCard
    );

    // Seats pass in any order; North gives its 2♣ away.
    round.pass(Seat::West, hand("...234")).unwrap();
    round.pass(Seat::North, hand("234...")).unwrap();
    assert_eq!(
        round.pass(Seat::North, hand("567...")).unwrap_err(),
        RoundError::AlreadyPassed(Seat::North)
    );
    assert_eq!(round.passed(Seat::North), Some(hand("234...")));
    assert_eq!(round.passed(Seat::East), None);
    assert_eq!(round.hand(Seat::North).len(), 10);
    assert_eq!(round.phase(), Phase::Passing);

    round.pass(Seat::East, hand(".234..")).unwrap();
    round.pass(Seat::South, hand("..234.")).unwrap();

    // The fourth pass triggers the exchange: everyone receives from the
    // right, and the new 2♣ holder (East) leads.
    assert_eq!(round.phase(), Phase::Playing);
    assert_eq!(round.turn(), Some(Seat::East));
    for seat in Seat::ALL {
        assert_eq!(round.hand(seat).len(), 13);
        let given = round.passed(seat).unwrap();
        assert_eq!(
            round.hand(PassDirection::Left.receiver(seat)) & given,
            given
        );
    }
    assert_eq!(round.legal_plays(Seat::East), Hand::TWO_OF_CLUBS);

    drive(&mut round);
    assert_eq!(round.phase(), Phase::Finished);
    assert_eq!(
        round
            .result()
            .unwrap()
            .points()
            .iter()
            .map(|&p| u32::from(p))
            .sum::<u32>(),
        26
    );
    // Passes stay visible after the round.
    assert_eq!(round.passed(Seat::West), Some(hand("...234")));
}

#[test]
fn all_directions_exchange_correctly() {
    for direction in [
        PassDirection::Left,
        PassDirection::Right,
        PassDirection::Across,
    ] {
        let mut round = Round::from_deal(Rules::new(), direction, suit_per_seat()).unwrap();
        for seat in Seat::ALL {
            let lowest: Hand = round.hand(seat).into_iter().take(3).collect();
            round.pass(seat, lowest).unwrap();
        }
        assert_eq!(round.phase(), Phase::Playing);
        for giver in Seat::ALL {
            let given = round.passed(giver).unwrap();
            let receiver = direction.receiver(giver);
            assert_eq!(round.hand(receiver) & given, given, "{direction}");
            assert_ne!(receiver, giver);
        }
        // North passed the 2♣ along the direction; the receiver leads.
        assert_eq!(round.turn(), Some(direction.receiver(Seat::North)));
    }
}

#[test]
fn first_trick_and_follow_suit_rules() {
    // North: 12 clubs and the 2♦; East: the A♣ and 12 diamonds;
    // South: all hearts; West: all spades.
    let hands = [
        hand("23456789TJQK.2.."),
        hand("A.3456789TJQKA.."),
        hand("..23456789TJQKA."),
        hand("...23456789TJQKA"),
    ];
    let mut round = Round::from_deal(Rules::new(), PassDirection::Hold, hands).unwrap();

    assert_eq!(round.turn(), Some(Seat::North));
    assert_eq!(round.legal_plays(Seat::North), Hand::TWO_OF_CLUBS);
    assert_eq!(
        round.play(Seat::North, card("3♣")).unwrap_err(),
        RoundError::MustLeadTwoOfClubs
    );
    assert_eq!(
        round.play(Seat::North, card("2♦")).unwrap_err(),
        RoundError::MustLeadTwoOfClubs
    );
    assert_eq!(
        round.play(Seat::East, card("2♦")).unwrap_err(),
        RoundError::NotYourTurn(Seat::East)
    );
    round.play(Seat::North, card("2♣")).unwrap();

    // East holds a club, so it must follow.
    assert_eq!(
        round.play(Seat::East, card("3♦")).unwrap_err(),
        RoundError::MustFollowSuit(Suit::Clubs)
    );
    assert_eq!(
        round.play(Seat::East, card("2♥")).unwrap_err(),
        RoundError::NotInHand(card("2♥"))
    );
    round.play(Seat::East, card("A♣")).unwrap();

    // South, void with only hearts, may bleed on the first trick.
    round.play(Seat::South, card("2♥")).unwrap();

    // West is void but holds harmless spades: no Q♠ on the first trick.
    assert_eq!(
        round.play(Seat::West, card("Q♠")).unwrap_err(),
        RoundError::FirstTrickPenalty(card("Q♠"))
    );
    assert!(!round.legal_plays(Seat::West).contains(card("Q♠")));
    round.play(Seat::West, card("2♠")).unwrap();

    // The A♣ wins the trick; the heart was a penalty on East.
    assert_eq!(round.tricks()[0].winner(), Some(Seat::East));
    assert_eq!(round.points_taken(Seat::East), 1);
    assert_eq!(round.turn(), Some(Seat::East));
}

#[test]
fn hearts_stay_unled_until_broken() {
    // North: the 2♣ and 12 hearts; East: all diamonds; South: 12 clubs and
    // the A♥; West: all spades.
    let hands = [
        hand("2..23456789TJQK."),
        hand(".23456789TJQKA.."),
        hand("3456789TJQKA..A."),
        hand("...23456789TJQKA"),
    ];
    let mut round = Round::from_deal(Rules::new(), PassDirection::Hold, hands).unwrap();

    // Trick 1: nobody bleeds — East and West are void but hold non-penalty
    // cards, and South follows suit.
    round.play(Seat::North, card("2♣")).unwrap();
    assert_eq!(round.legal_plays(Seat::East), hand(".23456789TJQKA.."));
    round.play(Seat::East, card("2♦")).unwrap();
    round.play(Seat::South, card("3♣")).unwrap();
    round.play(Seat::West, card("2♠")).unwrap();
    assert_eq!(round.tricks()[0].winner(), Some(Seat::South));
    assert!(!round.hearts_broken());

    // South may not lead its A♥ while hearts are unbroken and it holds
    // clubs.
    assert_eq!(
        round.play(Seat::South, card("A♥")).unwrap_err(),
        RoundError::HeartsNotBroken
    );
    assert_eq!(round.legal_plays(Seat::South), hand("456789TJQKA..."));

    // Trick 2: North, out of clubs with nothing but hearts, discards one —
    // breaking hearts.  (Play order from South: S, W, N, E.)
    round.play(Seat::South, card("4♣")).unwrap();
    round.play(Seat::West, card("3♠")).unwrap();
    assert_eq!(round.legal_plays(Seat::North), hand("..23456789TJQK."));
    round.play(Seat::North, card("2♥")).unwrap();
    assert!(round.hearts_broken());
    round.play(Seat::East, card("3♦")).unwrap();
    assert_eq!(round.tricks()[1].winner(), Some(Seat::South));

    // Now the heart lead is fine.
    assert!(round.legal_plays(Seat::South).contains(card("A♥")));
    round.play(Seat::South, card("A♥")).unwrap();

    drive(&mut round);
    assert_eq!(round.phase(), Phase::Finished);
    assert_eq!(
        round
            .result()
            .unwrap()
            .points()
            .iter()
            .map(|&p| u32::from(p))
            .sum::<u32>(),
        26
    );
}

#[test]
fn results_are_validated() {
    assert!(RoundResult::try_new([26, 0, 0, 0]).is_ok());
    assert!(RoundResult::try_new([13, 13, 0, 0]).is_ok());
    assert!(RoundResult::try_new([6, 7, 13, 0]).is_ok());

    assert_eq!(
        RoundResult::try_new([25, 0, 0, 0]).unwrap_err(),
        InvalidResult([25, 0, 0, 0])
    );
    assert!(RoundResult::try_new([12, 12, 1, 1]).is_err());
    assert!(RoundResult::try_new([0, 0, 0, 0]).is_err());

    let quiet = RoundResult::new([6, 7, 13, 0]);
    assert_eq!(quiet.shooter(), None);
    assert_eq!(quiet.scores(&Rules::new()), [6, 7, 13, 0]);

    let moon = RoundResult::new([0, 0, 26, 0]);
    assert_eq!(moon.shooter(), Some(Seat::South));
    assert_eq!(moon.scores(&Rules::new()), [26, 26, 0, 26]);
}

#[test]
#[should_panic = "sum to 26"]
fn impossible_result_panics() {
    let _ = RoundResult::new([0, 0, 0, 0]);
}
