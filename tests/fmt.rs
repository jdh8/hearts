//! Fixtures for `Display` and `FromStr` implementations

use hearts::hand::{ParseHandError, ParseHoldingError};
use hearts::{Card, Hand, Holding, PassDirection, Phase, Rank, Seat, Suit, Trick};

fn card(s: &str) -> Card {
    s.parse().unwrap()
}

#[test]
fn ranks() {
    assert_eq!(Rank::new(2).to_string(), "2");
    assert_eq!(Rank::T.to_string(), "T");
    assert_eq!(Rank::A.to_string(), "A");
    assert!(Rank::A > Rank::K);
    assert_eq!(Rank::A.get(), 14);

    assert_eq!("a".parse(), Ok(Rank::A));
    assert_eq!("T".parse(), Ok(Rank::T));
    assert_eq!("10".parse(), Ok(Rank::T));
    assert!("1".parse::<Rank>().is_err());
    assert!("15".parse::<Rank>().is_err());

    for rank in (2..=14).map(Rank::new) {
        assert_eq!(rank.to_string().parse(), Ok(rank));
    }
}

#[test]
fn suits() {
    let fixtures = [
        (Suit::Clubs, "♣", "C"),
        (Suit::Diamonds, "♦", "D"),
        (Suit::Hearts, "♥", "H"),
        (Suit::Spades, "♠", "S"),
    ];
    for (suit, glyph, letter) in fixtures {
        assert_eq!(suit.to_string(), glyph);
        assert_eq!(glyph.parse(), Ok(suit));
        assert_eq!(letter.parse(), Ok(suit));
        assert_eq!(letter.to_ascii_lowercase().parse(), Ok(suit));
        assert_eq!(suit.to_string().parse(), Ok(suit));
    }
    assert!("Spades".parse::<Suit>().is_err());
}

#[test]
fn cards() {
    let ace_of_spades = Card {
        suit: Suit::Spades,
        rank: Rank::A,
    };
    assert_eq!(ace_of_spades.to_string(), "A♠");
    // Rank-first is the canonical form; suit-first still parses.
    for text in ["A♠", "♠A", "AS", "SA", "as", "sa", "A♤", "♤A"] {
        assert_eq!(text.parse(), Ok(ace_of_spades));
    }

    let ten_of_hearts = Card {
        suit: Suit::Hearts,
        rank: Rank::T,
    };
    assert_eq!(ten_of_hearts.to_string(), "T♥");
    for text in ["T♥", "♥T", "10♥", "♥10", "TH", "HT", "10h", "h10"] {
        assert_eq!(text.parse(), Ok(ten_of_hearts));
    }

    assert!("♥".parse::<Card>().is_err());
    assert!("A".parse::<Card>().is_err());
    assert!("♥1".parse::<Card>().is_err());
    assert!("X7".parse::<Card>().is_err());
    assert!("".parse::<Card>().is_err());

    for card in Hand::ALL {
        assert_eq!(card.to_string().parse(), Ok(card));
    }
}

#[test]
fn holdings() {
    let holding: Holding = "23TKA".parse().unwrap();
    assert_eq!(holding.to_string(), "23TKA");
    assert_eq!(holding.to_string().parse(), Ok(holding));

    assert_eq!("2345678910JQKA".parse(), Ok(Holding::ALL));
    assert_eq!(Holding::ALL.to_string(), "23456789TJQKA");
    assert_eq!(Holding::ALL.to_string().parse(), Ok(Holding::ALL));
    assert_eq!("".parse(), Ok(Holding::EMPTY));
    assert_eq!(Holding::EMPTY.to_string(), "");

    assert_eq!(
        "A23".parse::<Holding>(),
        Err(ParseHoldingError::InvalidRanks)
    );
    assert_eq!(
        "22".parse::<Holding>(),
        Err(ParseHoldingError::RepeatedRank)
    );
    assert_eq!(
        "T10".parse::<Holding>(),
        Err(ParseHoldingError::RepeatedRank)
    );
    assert_eq!(
        "23X".parse::<Holding>(),
        Err(ParseHoldingError::InvalidRanks)
    );
    assert_eq!(
        "2345678910JQKAA".parse::<Holding>(),
        Err(ParseHoldingError::TooManyCards)
    );
}

#[test]
fn hands() {
    let hand: Hand = "234.56T.9JK.QA".parse().unwrap();
    assert_eq!(hand.to_string(), "234.56T.9JK.QA");
    assert_eq!(hand.to_string().parse(), Ok(hand));
    assert_eq!(hand.len(), 11);
    assert_eq!(hand[Suit::Clubs], "234".parse().unwrap());
    assert_eq!(hand[Suit::Spades], "QA".parse().unwrap());

    assert_eq!("-".parse(), Ok(Hand::EMPTY));
    assert_eq!(Hand::EMPTY.to_string(), "-");
    assert_eq!(Hand::EMPTY.to_string().parse(), Ok(Hand::EMPTY));
    assert_eq!("...".parse(), Ok(Hand::EMPTY));

    let uneven: Hand = "234..9.QK".parse().unwrap();
    assert_eq!(uneven.to_string(), "234..9.QK");
    assert!(uneven[Suit::Diamonds].is_empty());

    assert_eq!(
        "234.56T.9JK".parse::<Hand>(),
        Err(ParseHandError::NotFourSuits)
    );
    assert_eq!(
        "234.56T.9JK.QA.".parse::<Hand>(),
        Err(ParseHandError::NotFourSuits)
    );
    assert_eq!(
        "432.56T.9JK.QA".parse::<Hand>(),
        Err(ParseHandError::Holding(ParseHoldingError::InvalidRanks))
    );
    assert_eq!(
        "223.56T.9JK.QA".parse::<Hand>(),
        Err(ParseHandError::Holding(ParseHoldingError::RepeatedRank))
    );
}

#[test]
fn seats_and_directions() {
    let seats = [
        (Seat::North, "North", "N"),
        (Seat::East, "East", "E"),
        (Seat::South, "South", "S"),
        (Seat::West, "West", "W"),
    ];
    for (seat, name, letter) in seats {
        assert_eq!(seat.to_string(), name);
        assert_eq!(name.parse(), Ok(seat));
        assert_eq!(name.to_ascii_lowercase().parse(), Ok(seat));
        assert_eq!(letter.parse(), Ok(seat));
        assert_eq!(seat.to_string().parse(), Ok(seat));
    }
    assert!("NE".parse::<Seat>().is_err());

    for direction in PassDirection::CYCLE {
        let text = direction.to_string();
        assert!(matches!(
            text.as_str(),
            "left" | "right" | "across" | "hold"
        ));
        assert_eq!(text.parse(), Ok(direction));
        assert_eq!(text.to_ascii_uppercase().parse(), Ok(direction));
    }
    assert!("up".parse::<PassDirection>().is_err());
}

#[test]
fn phases() {
    assert_eq!(Phase::Passing.to_string(), "passing");
    assert_eq!(Phase::Playing.to_string(), "playing");
    assert_eq!(Phase::Finished.to_string(), "finished");
}

#[test]
fn tricks() {
    let mut trick = Trick::new(Seat::North);
    assert_eq!(trick.to_string(), "N:");

    trick.play(card("2♣")).unwrap();
    assert_eq!(trick.to_string(), "N:2♣");
    trick.play(card("5♣")).unwrap();
    assert_eq!(trick.to_string(), "N:2♣ E:5♣");
    trick.play(card("K♣")).unwrap();
    assert_eq!(trick.to_string(), "N:2♣ E:5♣ S:K♣");
    trick.play(card("A♣")).unwrap();
    assert_eq!(trick.to_string(), "N:2♣ E:5♣ S:K♣ W:A♣");

    let mut west = Trick::new(Seat::West);
    west.play(card("Q♠")).unwrap();
    west.play(card("T♥")).unwrap();
    assert_eq!(west.to_string(), "W:Q♠ N:T♥");
}
