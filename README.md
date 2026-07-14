# Hearts

[![Crates.io](https://img.shields.io/crates/v/hearts)](https://crates.io/crates/hearts)
[![Docs.rs](https://docs.rs/hearts/badge.svg)](https://docs.rs/hearts)
[![Build Status](https://github.com/jdh8/hearts/actions/workflows/rust.yml/badge.svg)](https://github.com/jdh8/hearts)

This crate models the mechanics of [Hearts]: strongly typed cards and tricks,
and a rules-driven state machine for complete four-player rounds and games —
passing, the 2♣ opening, following suit, breaking hearts, and shooting the
moon.

Hearts ranks the ace HIGH: the A♥ beats the K♥.  `Rank` therefore encodes
2 = 2 through A = 14, matching crates for ace-high games such as
[contract-bridge] and unlike the ace-low [gin-rummy]; these crates share
patterns, never code.

Hands are written as four dot-separated suit groups in ascending order,
clubs first: `"23A.456.789.T"` holds ♣2 ♣3 ♣A ♦4 ♦5 ♦6 ♥7 ♥8 ♥9 ♠10.

## Modules

- [`hand`][mod-hand]: cards and card sets — [`Rank`], [`Card`],
  [`Holding`], [`Hand`] (plus [`Suit`] at the crate root)
- [`seat`][mod-seat]: the four seats and the pass rotation — [`Seat`],
  [`PassDirection`]
- [`trick`][mod-trick]: four cards in play order — [`Trick`]
- [`round`][mod-round]: one deal from the pass to the last trick —
  [`Round`], [`Phase`], [`RoundResult`]
- [`game`][mod-game]: the scoreboard across deals — [`Game`], [`FinalScore`]
- [`rules`][mod-rules]: game configuration — [`Rules`]
- [`deck`][mod-deck] (feature `rand`): shuffled dealing — [`Deck`]

## Feature flags

- `rand`: shuffled dealing (`Deck`, `Round::deal`, `Game::deal`)
- `serde`: serialization for the game-state types (cards, hands, seats,
  tricks, rounds, results, games); a mid-game [`Round`] snapshot is
  validated on deserialization by replaying its recorded history through
  the state machine

## Quick start

Playing a fixed deal needs no features:

```rust
use hearts::{Hand, PassDirection, Round, Rules};

// The sorted deck dealt round-robin; a hold deal skips the passing phase.
let mut hands = [Hand::EMPTY; 4];
for (i, card) in Hand::ALL.into_iter().enumerate() {
    hands[i % 4].insert(card);
}

let mut round = Round::from_deal(Rules::new(), PassDirection::Hold, hands)?;
while let Some(seat) = round.turn() {
    let lowest = round.legal_plays(seat).into_iter().next().unwrap();
    round.play(seat, lowest)?;
}

let result = round.result().unwrap();
assert_eq!(result.points().iter().map(|&p| u32::from(p)).sum::<u32>(), 26);
# Ok::<(), Box<dyn std::error::Error>>(())
```

A complete bot-vs-bot game with the `rand` feature:

```rust
# #[cfg(feature = "rand")]
# fn main() {
use hearts::{Game, Hand, Phase, Rules, Seat};

let mut game = Game::new(Rules::default());
while !game.is_over() {
    let mut round = game.deal(&mut rand::rng());
    if round.phase() == Phase::Passing {
        for seat in Seat::ALL {
            let highest: Hand = round.hand(seat).into_iter().rev().take(3).collect();
            round.pass(seat, highest).unwrap();
        }
    }
    while let Some(seat) = round.turn() {
        let lowest = round.legal_plays(seat).into_iter().next().unwrap();
        round.play(seat, lowest).unwrap();
    }
    game.record(round.result().expect("round finished")).unwrap();
}
println!("{:?}", game.final_score());
# }
# #[cfg(not(feature = "rand"))]
# fn main() {}
```

## Examples

- `playout`: narrate one fixed deal — `cargo run --example playout`
- `simulate`: greedy bots play a full game —
  `cargo run --features rand --example simulate`

[Hearts]: https://www.pagat.com/reverse/hearts.html
[contract-bridge]: https://crates.io/crates/contract-bridge
[gin-rummy]: https://crates.io/crates/gin-rummy
[mod-hand]: https://docs.rs/hearts/latest/hearts/hand/
[mod-seat]: https://docs.rs/hearts/latest/hearts/seat/
[mod-trick]: https://docs.rs/hearts/latest/hearts/trick/
[mod-round]: https://docs.rs/hearts/latest/hearts/round/
[mod-game]: https://docs.rs/hearts/latest/hearts/game/
[mod-rules]: https://docs.rs/hearts/latest/hearts/rules/
[mod-deck]: https://docs.rs/hearts/latest/hearts/deck/
[`Suit`]: https://docs.rs/hearts/latest/hearts/enum.Suit.html
[`Rank`]: https://docs.rs/hearts/latest/hearts/hand/struct.Rank.html
[`Card`]: https://docs.rs/hearts/latest/hearts/hand/struct.Card.html
[`Holding`]: https://docs.rs/hearts/latest/hearts/hand/struct.Holding.html
[`Hand`]: https://docs.rs/hearts/latest/hearts/hand/struct.Hand.html
[`Seat`]: https://docs.rs/hearts/latest/hearts/seat/enum.Seat.html
[`PassDirection`]: https://docs.rs/hearts/latest/hearts/seat/enum.PassDirection.html
[`Trick`]: https://docs.rs/hearts/latest/hearts/trick/struct.Trick.html
[`Round`]: https://docs.rs/hearts/latest/hearts/round/struct.Round.html
[`Phase`]: https://docs.rs/hearts/latest/hearts/round/enum.Phase.html
[`RoundResult`]: https://docs.rs/hearts/latest/hearts/round/struct.RoundResult.html
[`Game`]: https://docs.rs/hearts/latest/hearts/game/struct.Game.html
[`FinalScore`]: https://docs.rs/hearts/latest/hearts/game/struct.FinalScore.html
[`Rules`]: https://docs.rs/hearts/latest/hearts/rules/struct.Rules.html
[`Deck`]: https://docs.rs/hearts/latest/hearts/deck/struct.Deck.html
