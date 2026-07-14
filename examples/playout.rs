//! Narrate one fixed deal of Hearts, always playing the lowest legal card.
//!
//! Runs without any features:
//!
//! ```console
//! cargo run --example playout
//! ```

use anyhow::{Context as _, Result};
use hearts::{Hand, PassDirection, Round, Rules, Seat};

fn main() -> Result<()> {
    // A fixed deal: the sorted deck dealt round-robin, one card per seat.
    let mut hands = [Hand::EMPTY; 4];
    for (i, card) in Hand::ALL.into_iter().enumerate() {
        hands[i % 4].insert(card);
    }

    let mut round = Round::from_deal(Rules::new(), PassDirection::Hold, hands)
        .context("a round-robin deal is a partition")?;
    for seat in Seat::ALL {
        println!("{seat:>5}: {}", round.hand(seat));
    }
    println!();

    while let Some(seat) = round.turn() {
        let done = round.tricks().len();
        let lowest = round
            .legal_plays(seat)
            .into_iter()
            .next()
            .context("a live turn always has a legal play")?;
        round.play(seat, lowest)?;

        if let Some(trick) = round.tricks().get(done) {
            let winner = trick.winner().context("a complete trick has a winner")?;
            println!(
                "Trick {:>2}: {trick}  → {winner} (+{})",
                done + 1,
                trick.points()
            );
        }
    }

    let result = round.result().context("the round just finished")?;
    println!();
    for seat in Seat::ALL {
        println!("{seat:>5}: {:>2} points", result.points()[seat as usize]);
    }
    if let Some(shooter) = result.shooter() {
        println!("{shooter} shot the moon!");
    }
    Ok(())
}
