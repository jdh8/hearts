# hearts

This crate implements the game mechanics of Hearts: card and trick types, a
per-deal `Round` state machine (passing, the 2♣ opening, follow-suit,
breaking hearts), and a `Game` scoreboard.  Gameplay strategy (move
selection, opponent AI, the web UI) is out of scope here and lives in the
sibling `hearts-engine` crate.  It mirrors the card-modeling patterns of the
author's [gin-rummy](https://crates.io/crates/gin-rummy) and
[contract-bridge](https://crates.io/crates/contract-bridge) crates, but the
rank encoding here is ace-HIGH (2 = 2, A = 14) because the ace wins tricks;
the crates deliberately share no code.

Domain vocabulary: each ♥ is 1 penalty point and the Q♠ is 13; *breaking
hearts* is the first heart played, before which hearts may not be *led*;
*shooting the moon* is taking all 26 points, charged to the opponents
instead.  Lowest total wins when someone crosses the game target.  For rules
questions, [Pagat](https://www.pagat.com/reverse/hearts.html) is the most
reliable source.

Design rationale the code cannot show — why APIs look the way they do,
rejected alternatives, and the variant roadmap — lives in
[docs/DESIGN.md](docs/DESIGN.md).  Read it before changing public API or
`Round`/serde internals, and follow it rather than re-deriving decisions.

## Map of the crate

- `src/lib.rs` — `Suit`, crate lints, module declarations, flat re-exports.
  The crate doc is `README.md` via `include_str!`, so README doctests must
  compile both with and without features.
- `src/hand.rs` — `Rank` (ace-high `NonZero<u8>`, 2..=14), `Card`, `Holding`
  (u16 bitset of ranks in one suit), `Hand` (`[Holding; 4]` in one u64),
  penalty constants and `points()`.
- `src/seat.rs` — `Seat` (N/E/S/W compass, clockwise = `left()`) and
  `PassDirection` (left/right/across/hold; `receiver`/`giver` inverses).
- `src/trick.rs` — `Trick`: a dumb container of four cards in play order;
  `winner()` is the highest of the led suit.  Legality lives in `Round`.
- `src/rules.rs` — `Rules { game_target }`, `#[non_exhaustive]` for the
  variant roadmap.
- `src/round.rs` — `Phase`, `Round` (runtime-checked state machine),
  `RoundResult` (validated points), the action errors, `legal_plays`, and
  the serde `RoundRepr` that validates snapshots by full replay.
- `src/game.rs` — `Game` scoreboard, the pass rotation, and `FinalScore`
  (shared victories).
- `src/deck.rs` (feature `rand`) — `Deck`, bit-trick random drawing.
- `tests/` — `fmt` (Display/FromStr fixtures), `trick` (winner fixtures),
  `round` (scripted deals reaching every `RoundError`), `game` (scoring,
  rotation, ties), `proptest` (text round-trips, random legal playouts with
  invariants asserted after every action), `serde` (encoding shapes,
  corrupt-snapshot rejection).

## Invariants — do not break; docs/DESIGN.md has the arguments

- The `u64` layout of `Hand` — the card of suit `s` and rank `r` is bit
  `16s + r` — is a documented, stable API contract.  Bits 0, 1, and 15 of
  each 16-bit suit lane are always zero (`Holding::ALL = 0x7FFC`).
- The ace is HIGH everywhere; bit position equals rank value.
- `Round` never panics on illegal input: every action returns
  `Result<_, RoundError>`.  Internal `expect`s are reserved for provable
  invariants and say why they are unreachable.
- The hands, retained passes, and played cards partition the 52 cards at
  every step; passed cards leave the giver's hand at `pass` time and land
  on the fourth pass, atomically.
- `legal_plays(seat)` is `EMPTY` off-turn, otherwise a non-empty subset of
  the hand, and `play` succeeds exactly for its members.
- `hearts_broken`, `taken`, `points_taken`, `turn`, and `played` are
  derived from the trick history, never stored.  Q♠ does not break hearts.
- `RoundResult` points always sum to 26 with a ≥13 Q♠ taker; the moon is
  priced only in `scores(&Rules)`, raw in `points()`.
- Deserializing a `Round` replays its whole recorded history through the
  real state machine and requires an exact landing.  A new `Round` field
  must be threaded through `RoundRepr` and `tests/serde.rs`, or corrupt
  snapshots become accepted.
- `Rules`, `FinalScore`, `RoundResult` construction, and the error enums
  are `#[non_exhaustive]`; `Phase` is deliberately exhaustive because UIs
  match on it, so adding a phase is a breaking change.
- Ties share the victory: use `FinalScore::winners()`; there is no
  `Game::winner()`.

## House style

- Derive order `Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash`,
  plus `Default` when meaningful; `#[must_use]`, `#[inline]`, and `const fn`
  on small methods; `#![warn(missing_docs)]` covers every public item.
- Errors use thiserror v2: unit structs for simple parse failures,
  `#[non_exhaustive]` enums with `#[from]` for composites.
- Panicking constructors pair with fallible `try_` twins and document the
  panic (const contexts turn it into a compile-time error); every `unsafe`
  carries a `SAFETY:` comment.
- serde uses three encodings: variant-name derives for fieldless enums,
  array/numeric `try_from`/`into` for `Rank` and `RoundResult`, and
  `serde_with`'s Display/FromStr for the text-format types (`Card`,
  `Holding`, `Hand`, `Deck`).
- Prose — docs, comments, CHANGELOG — uses double spaces after periods.

## Verification — mirror CI before declaring work done

CI (`.github/workflows/rust.yml`) runs five jobs; reproduce them locally:

```sh
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features
cargo test --all-features
cargo test  # no-features build, including the README doctests
```

When `Cargo.toml` dependencies change, also run the minimal-versions check:
`cargo +nightly update -Z direct-minimal-versions && cargo +nightly check
--all-features --all-targets`, then restore `Cargo.lock` (it is committed).
The MSRV (`rust-version = "1.93"`) lives in TWO places — `Cargo.toml` and
the CI test matrix — and stays out of the README on purpose.

## After updating the codebase

- Format the code with `cargo fmt`.
- Run the tests with `cargo test --all-features`, plus the rest of the
  verification gate above for anything nontrivial.
- Update [CHANGELOG.md](CHANGELOG.md) with a summary of the changes and
  their impact on users.  Keep-a-Changelog format; the pending section is
  headed `## [X.Y.Z] — Unreleased` (em dash), and maintainer-only changes
  go under a custom `### Internal` heading.
- Propose a clear and descriptive commit message.
