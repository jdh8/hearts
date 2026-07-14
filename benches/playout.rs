//! Benchmarks for the rule engine: legal-move generation and full playouts

use core::hint::black_box;
use criterion::{Criterion, criterion_group, criterion_main};
use hearts::{Hand, PassDirection, Round, Rules};

/// The sorted deck dealt round-robin, one card per seat.
fn round_robin() -> [Hand; 4] {
    let mut hands = [Hand::EMPTY; 4];
    for (i, card) in Hand::ALL.into_iter().enumerate() {
        hands[i % 4].insert(card);
    }
    hands
}

/// Play a fresh hold deal to completion with the lowest legal card.
fn playout(hands: [Hand; 4]) -> [u8; 4] {
    let mut round = Round::from_deal(Rules::new(), PassDirection::Hold, hands).unwrap();
    while let Some(seat) = round.turn() {
        let lowest = round.legal_plays(seat).into_iter().next().unwrap();
        round.play(seat, lowest).unwrap();
    }
    round.result().unwrap().points()
}

fn rules(c: &mut Criterion) {
    let hands = round_robin();

    // A mid-round lead decision: play out four tricks first.
    let mut lead = Round::from_deal(Rules::new(), PassDirection::Hold, hands).unwrap();
    while lead.tricks().len() < 4 {
        let seat = lead.turn().unwrap();
        let lowest = lead.legal_plays(seat).into_iter().next().unwrap();
        lead.play(seat, lowest).unwrap();
    }
    let leader = lead.turn().unwrap();
    c.bench_function("legal_plays lead", |b| {
        b.iter(|| black_box(&lead).legal_plays(black_box(leader)));
    });

    // A follow decision, one card into the same trick.
    let mut follow = lead.clone();
    let lowest = follow.legal_plays(leader).into_iter().next().unwrap();
    follow.play(leader, lowest).unwrap();
    let follower = follow.turn().unwrap();
    c.bench_function("legal_plays follow", |b| {
        b.iter(|| black_box(&follow).legal_plays(black_box(follower)));
    });

    c.bench_function("full playout", |b| {
        b.iter(|| playout(black_box(hands)));
    });
}

criterion_group!(benches, rules);
criterion_main!(benches);
