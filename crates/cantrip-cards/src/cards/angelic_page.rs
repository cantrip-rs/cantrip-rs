use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::target_creature_gets::<1, 1>, "{T}: Target attacking or blocking creature gets +1/+1 until end of turn.")
        .targets(&[targets::ATTACKING_OR_BLOCKING_CREATURE])],
    ..oracle::ANGELIC_PAGE
};
