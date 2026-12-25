use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "This creature can't be blocked by creatures with power 2 or less" (CR 509.1b), a restriction the core does not read from the
/// Oracle text. "When this creature dies, it deals 6 damage to target opponent or planeswalker" (CR 120.3, 603.10a).
pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::CantBeBlockedByPowerTwoOrLess]),
    abilities: &[triggered(THIS_DIES, effects::damage_first_target::<6>, "When this creature dies, it deals 6 damage to target opponent or planeswalker.")
        .targets(&[targets::OPPONENT_OR_PLANESWALKER])],
    ..oracle::SCUTTLING_DOOM_ENGINE
};
