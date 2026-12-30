use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::target_creature_gets::<2, 2>, "{T}: Target attacking or blocking creature gets +2/+2 until end of turn.")
        .targets(&[targets::ATTACKING_OR_BLOCKING_CREATURE])],
    ..oracle::SERRA_ADVOCATE
};
