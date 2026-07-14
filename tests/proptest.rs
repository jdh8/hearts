//! Property tests: text round-trips, trick winners, and the big one — a
//! random legal playout asserting the crate's invariants after every action.

use hearts::{Card, Hand, Holding, PassDirection, Phase, Rank, Round, Rules, Seat, Suit, Trick};
use proptest::prelude::*;

/// A tiny deterministic generator (splitmix64), so the playouts explore
/// different lines without the `rand` feature.
struct Mix(u64);

impl Mix {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, bound: usize) -> usize {
        (self.next() % bound as u64) as usize
    }
}

/// Shuffle the whole deck with Fisher–Yates.
fn shuffled(rng: &mut Mix) -> Vec<Card> {
    let mut cards: Vec<Card> = Hand::ALL.into_iter().collect();
    for i in (1..cards.len()).rev() {
        cards.swap(i, rng.below(i + 1));
    }
    cards
}

/// A random card of a non-empty set.
fn pick(rng: &mut Mix, from: Hand) -> Card {
    let index = rng.below(from.len());
    from.into_iter().nth(index).unwrap()
}

proptest! {
    #[test]
    fn holding_text_roundtrip(bits in any::<u16>()) {
        let holding = Holding::from_bits_truncate(bits);
        prop_assert_eq!(holding.to_string().parse::<Holding>().unwrap(), holding);
    }

    #[test]
    fn hand_text_roundtrip(bits in any::<u64>()) {
        let hand = Hand::from_bits_truncate(bits);
        prop_assert_eq!(hand.to_string().parse::<Hand>().unwrap(), hand);
    }

    #[test]
    fn card_text_roundtrip(suit in 0usize..4, rank in 2u8..15) {
        let card = Card { suit: Suit::ASC[suit], rank: Rank::new(rank) };
        prop_assert_eq!(card.to_string().parse::<Card>().unwrap(), card);
        // Legacy suit-first text still parses.
        let suit_first = format!("{}{}", card.suit, card.rank);
        prop_assert_eq!(suit_first.parse::<Card>().unwrap(), card);
    }

    #[test]
    fn trick_winner_is_the_led_suit_maximum(seed in any::<u64>(), leader in 0usize..4) {
        let mut rng = Mix(seed);
        let cards = shuffled(&mut rng);
        let mut trick = Trick::new(Seat::ALL[leader]);
        for &card in &cards[..4] {
            trick.play(card).unwrap();
        }

        let led = cards[0].suit;
        let best = (0..4)
            .filter(|&i| cards[i].suit == led)
            .max_by_key(|&i| cards[i].rank)
            .unwrap();
        let mut winner = Seat::ALL[leader];
        for _ in 0..best {
            winner = winner.left();
        }
        prop_assert_eq!(trick.winner(), Some(winner));
        prop_assert_eq!(trick.points(), trick.cards().points());
    }

    #[test]
    fn random_legal_playout_upholds_the_invariants(seed in any::<u64>(), deal in any::<u32>()) {
        let mut rng = Mix(seed);
        let cards = shuffled(&mut rng);
        let hands: Vec<Hand> = cards.chunks(13).map(|c| c.iter().copied().collect()).collect();
        let hands: [Hand; 4] = hands.try_into().unwrap();
        let direction = PassDirection::from_deal_index(deal);
        let mut round = Round::from_deal(Rules::new(), direction, hands).unwrap();

        if round.phase() == Phase::Passing {
            for seat in Seat::ALL {
                let mut choice = Hand::EMPTY;
                while choice.len() < 3 {
                    choice.insert(pick(&mut rng, round.hand(seat) - choice));
                }
                round.pass(seat, choice)?;
            }
        }

        let mut plays = 0;
        while let Some(seat) = round.turn() {
            // The legal-plays contract: on turn, non-empty and within the
            // hand; off turn, empty.
            let legal = round.legal_plays(seat);
            prop_assert!(!legal.is_empty());
            prop_assert_eq!(legal - round.hand(seat), Hand::EMPTY);
            for other in Seat::ALL {
                if other != seat {
                    prop_assert_eq!(round.legal_plays(other), Hand::EMPTY);
                }
            }

            // The 52 cards stay partitioned between hands and the table.
            let held: usize = Seat::ALL.iter().map(|&s| round.hand(s).len()).sum();
            prop_assert_eq!(held + round.played().len(), 52);
            let union = Seat::ALL
                .iter()
                .fold(round.played(), |acc, &s| acc | round.hand(s));
            prop_assert_eq!(union, Hand::ALL);

            round.play(seat, pick(&mut rng, legal))?;
            plays += 1;
        }

        prop_assert_eq!(plays, 52);
        prop_assert_eq!(round.phase(), Phase::Finished);
        prop_assert_eq!(round.tricks().len(), 13);
        prop_assert_eq!(round.played(), Hand::ALL);

        let result = round.result().unwrap();
        let points = result.points();
        prop_assert_eq!(points.iter().map(|&p| u32::from(p)).sum::<u32>(), 26);
        for seat in Seat::ALL {
            prop_assert_eq!(round.points_taken(seat), points[seat as usize]);
        }
        prop_assert_eq!(result.shooter().is_some(), points.contains(&26));
    }
}
