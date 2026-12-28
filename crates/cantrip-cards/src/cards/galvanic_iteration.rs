use cantrip_api::*;
use cantrip_mechanics::{copy, delayed, flashback};
use cantrip_oracle as oracle;

/// "When you next cast an instant or sorcery spell this turn, copy that spell. You may choose new targets for the copy." Resolving,
/// the instant sets up a delayed triggered ability that copies the next such spell its controller casts this turn, and it ends
/// with the turn if none is cast (CR 603.7b). Flashback {1}{U}{R} casts it from the graveyard and exiles it (CR 702.34).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], delayed::watch_for_the_next::<0>),
    delayed: &[copy::COPY_THE_NEXT_INSTANT_OR_SORCERY_YOU_CAST],
    ways: &[flashback::way(cost("{1}{U}{R}"), "Flashback {1}{U}{R}")],
    ..oracle::GALVANIC_ITERATION
};
