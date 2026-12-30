use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}: Target blocking creature gets -1/-1 until end of turn."
pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::target_creature_gets::<-1, -1>, "{T}: Target blocking creature gets -1/-1 until end of turn.")
        .targets(&[targets::BLOCKING_CREATURE])],
    ..oracle::RABID_RATS
};
