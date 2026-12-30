use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{W}{W}: Target attacking creature gets -1/-0 until end of turn."
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{W}{W}"),
        effects::target_creature_gets::<-1, 0>,
        "{W}{W}: Target attacking creature gets -1/-0 until end of turn.",
    )
    .targets(&[targets::ATTACKING_CREATURE])],
    ..oracle::SWORD_DANCER
};
