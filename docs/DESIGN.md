# Design rationale

Why the API looks the way it does; the code and CLAUDE.md state *what*, this
file argues *why*.  Follow these decisions rather than re-deriving them.

## Own card primitives, ace HIGH

The u64-bitset card model (bit `16s + r`) is copied from the author's other
card crates — the design is proven, and the bit layout is a stable API
contract.  The crates deliberately share **patterns, never code**: a shared
"cards" dependency would couple release cycles and force one rank encoding on
every game.  Hearts is ace-high, so `Rank` is `2..=14` with `A = 14` (like
contract-bridge, unlike gin-rummy's `1..=13`).  Bit position equals rank
value; bits 0, 1, and 15 of each suit lane are always zero, hence
`Holding::ALL = 0x7FFC`.

## Four seats, spatial passing

Hearts is fixed at four players in this crate; 3-6 player variants deal
differently and are out of scope.  Seats are compass points (bridge
precedent) because passing is spatial: `left`, `right`, `across` are total
functions on `Seat`, and `PassDirection::{receiver, giver}` are inverses.
Clockwise turn order is `left()`.

## One `Passing` phase with per-seat submissions

Passing is simultaneous in real play, so `pass(seat, cards)` accepts seats
in any order, and the fourth submission performs the exchange atomically.
Passed cards leave the giver's hand immediately (hands ∪ passes stay a
partition of the deck) and the chosen sets are retained all round — bots
remember what they passed, and the serde replay needs them.  Hold deals
skip the phase entirely: `from_deal` opens in `Playing`.

## Explicit `Seat` on every action

Unlike gin-rummy's implicit two-player alternation, four async actors make
misattribution a real bug class, so `pass` and `play` take the acting seat
and answer `NotYourTurn` otherwise.  `legal_plays(seat)` is `EMPTY`
off-turn and otherwise a non-empty subset of the hand — a UI can gray cards
out with one call.

## Derived, not stored

`hearts_broken`, `taken`, `points_taken`, `turn`, and `played` are
recomputed from the trick history: every play is public in Hearts, so the
history *is* the state.  Fewer fields, fewer serde invariants.  13 tricks
of 4 recomputations are trivially cheap next to any bot's search.

## `RoundResult` is a validated struct

Raw points per seat (`sum == 26`, `max >= 13` since someone takes the Q♠),
moon **unapplied** — a result records facts.  `scores(&Rules)` prices the
moon (shooter 0, opponents 26); the `&Rules` parameter is reserved for the
add/subtract variant.  An enum (`Moon{shooter}` vs `Normal`) would make
illegal states representable in the normal arm; the validated struct cannot
disagree with itself, and `shooter()` is derived.

## Ties share the victory

Hearts is lowest-score-wins, and equal lowest totals are a genuine shared
win in common rules.  `FinalScore::winners()` yields all champions;
`winner()` is `Some` only when unique.  (Pagat also records tables that
keep dealing until the tie breaks — that would be a `Rules` knob changing
`Game::is_over`, deferred with the other variants below.)  There is no `Game::winner()`
because its `None` would be ambiguous (game not over? tie?);
`final_score()` is the settlement entry point.

## Serde validation = replay, not re-derivation

Because passes are retained and tricks are ordered, a snapshot contains its
entire history.  Deserialization reconstructs the pre-pass deal
(hand ∪ played ∪ passed − received per seat), re-drives the real state
machine over the recorded passes and plays, and requires the result to land
exactly on the snapshotted position.  Zero rule logic is duplicated — the
state machine is its own validator — so rules can never drift from
validation.  Corrupt garbage fails at `from_deal`, mid-replay, or the final
comparison.

## `legal_plays` specification

Leading — trick 0: the 2♣ alone; hearts broken: the whole hand; otherwise
the hand minus hearts (the whole hand when only hearts remain).  Following
suit `s` — the `s` cards if any; otherwise anything, minus penalties on
trick 0 unless only penalties remain.  Q♠ does **not** break hearts in v1.

## Variant roadmap (deferred, deliberately)

`Rules` is `#[non_exhaustive]` with one knob (`game_target`) so these can
land without breakage:

- **Moon add/subtract choice**: shooter picks +26 to others or −26 to self;
  a `Rules` knob consumed by `RoundResult::scores`.
- **Omnibus**: J♦ = −10 to its taker; extends `points` accounting and the
  `RoundResult` validation bounds.
- **Q♠ breaks hearts**: a `Rules` knob consulted by `hearts_broken`.
- **No-passing games**: already representable (`PassDirection::Hold`); a
  variant knob would only change the rotation.
- 3-6 players: **out of scope** — the deal itself changes (kitty/removed
  cards), which would ripple through every type.  A fork, not a feature.
