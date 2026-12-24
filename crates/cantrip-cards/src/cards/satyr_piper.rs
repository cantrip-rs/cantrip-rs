use cantrip_api::*;
use cantrip_mechanics::{combat, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{G}"),
        combat::target_creature_must_be_blocked_this_turn,
        "{3}{G}: Target creature must be blocked this turn if able.",
    )
    .targets(&[targets::CREATURE])],
    lasting_rules: &[combat::MUST_BE_BLOCKED_THIS_TURN],
    ..oracle::SATYR_PIPER
};
