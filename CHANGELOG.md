# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] — Unreleased

### Added

- Card primitives with the ace HIGH (`Rank` 2..=14): `Suit`, `Rank`, `Card`,
  `Holding` (u16 rank bitset), `Hand` (u64 card bitset; the card of suit `s`
  and rank `r` is bit `16s + r`, a stable API contract).
- Penalty accounting: `Card::points`, `Hand::points`, and the constants
  `Hand::HEARTS`, `Hand::QUEEN_OF_SPADES`, `Hand::PENALTIES`,
  `Hand::TWO_OF_CLUBS`.
- `Seat` (North/East/South/West) and `PassDirection` with the standard
  left/right/across/hold rotation.
- `Trick`: four cards in play order, highest of the led suit wins.
- `Round`: a runtime-checked state machine for one deal — concurrent
  passing with an atomic exchange, the 2♣ opening, follow-suit, the
  first-trick penalty ban, breaking hearts, and `legal_plays` for exact
  legal-move sets.  Every illegal action is a `RoundError`, never a panic.
- `RoundResult`: validated raw penalty points, `shooter()`, and
  moon-pricing `scores(&Rules)`.
- `Game`: the scoreboard across deals; lowest total wins at the target and
  ties share the victory (`FinalScore::winners`).
- Feature `rand`: `Deck` and shuffled dealing (`Round::deal`, `Game::deal`).
- Feature `serde`: serialization for every public type; `Round` snapshots
  are validated on deserialization by replaying their recorded history.
