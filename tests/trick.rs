//! Fixtures for trick winners, points, and card access

use hearts::trick::TrickFull;
use hearts::{Card, Hand, Seat, Suit, Trick};

fn card(s: &str) -> Card {
    s.parse().unwrap()
}

fn trick(leader: Seat, cards: &[&str]) -> Trick {
    let mut trick = Trick::new(leader);
    for text in cards {
        trick.play(card(text)).unwrap();
    }
    trick
}

#[test]
fn led_suit_max_wins() {
    let fixtures = [
        (Seat::North, ["5♦", "K♦", "A♦", "6♦"], Seat::South),
        (Seat::East, ["T♣", "2♣", "Q♣", "J♣"], Seat::West),
        (Seat::West, ["3♥", "A♠", "K♥", "A♦"], Seat::East),
    ];

    for (leader, cards, winner) in fixtures {
        assert_eq!(trick(leader, &cards).winner(), Some(winner));
    }
}

#[test]
fn off_suit_ace_never_wins() {
    let trick = trick(Seat::North, &["2♣", "A♥", "K♣", "A♠"]);
    assert_eq!(trick.winner(), Some(Seat::South));
}

#[test]
fn winner_so_far_evolves() {
    let mut trick = Trick::new(Seat::West);
    assert_eq!(trick.winner(), None);

    trick.play(card("7♦")).unwrap();
    assert_eq!(trick.winner(), Some(Seat::West));
    trick.play(card("A♠")).unwrap();
    assert_eq!(trick.winner(), Some(Seat::West));
    trick.play(card("Q♦")).unwrap();
    assert_eq!(trick.winner(), Some(Seat::East));
    trick.play(card("K♦")).unwrap();
    assert_eq!(trick.winner(), Some(Seat::South));
}

#[test]
fn penalty_points() {
    assert_eq!(trick(Seat::North, &["2♣", "5♣", "K♣", "A♣"]).points(), 0);
    assert_eq!(trick(Seat::North, &["2♣", "Q♠", "4♦", "A♥"]).points(), 14);
    assert_eq!(trick(Seat::North, &["2♥", "3♥", "4♥", "5♥"]).points(), 4);
    assert_eq!(trick(Seat::North, &["Q♠"]).points(), 13);
}

#[test]
fn card_access_and_completion() {
    let mut trick = Trick::new(Seat::South);
    assert_eq!(trick.leader(), Seat::South);
    assert_eq!(trick.suit(), None);
    assert_eq!(trick.len(), 0);
    assert!(trick.is_empty());
    assert!(!trick.is_complete());
    assert_eq!(trick.cards(), Hand::EMPTY);
    assert_eq!(trick.card_from(Seat::South), None);

    trick.play(card("9♠")).unwrap();
    trick.play(card("2♠")).unwrap();
    trick.play(card("A♥")).unwrap();
    assert_eq!(trick.suit(), Some(Suit::Spades));
    assert_eq!(trick.len(), 3);
    assert!(!trick.is_empty());
    assert!(!trick.is_complete());
    assert_eq!(trick.card_from(Seat::South), Some(card("9♠")));
    assert_eq!(trick.card_from(Seat::West), Some(card("2♠")));
    assert_eq!(trick.card_from(Seat::North), Some(card("A♥")));
    assert_eq!(trick.card_from(Seat::East), None);
    assert_eq!(trick.cards(), "..A.29".parse().unwrap());

    trick.play(card("T♠")).unwrap();
    assert_eq!(trick.len(), 4);
    assert!(trick.is_complete());
    assert_eq!(trick.card_from(Seat::East), Some(card("T♠")));
}

#[test]
fn full_trick_rejects_another_card() {
    let mut trick = trick(Seat::North, &["2♣", "3♣", "4♣", "5♣"]);
    assert_eq!(trick.play(card("6♣")), Err(TrickFull));
    assert_eq!(trick.len(), 4);
}
