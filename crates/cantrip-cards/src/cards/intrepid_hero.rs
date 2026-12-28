use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::destroy_first_target, "{T}: Destroy target creature with power 4 or greater.")
        .targets(&[targets::CREATURE_WITH_POWER_4_OR_GREATER])],
    ..oracle::INTREPID_HERO
};
