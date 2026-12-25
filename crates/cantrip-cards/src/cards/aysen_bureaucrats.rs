use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::tap_targets, "{T}: Tap target creature with power 2 or less.")
        .targets(&[targets::CREATURE_WITH_POWER_2_OR_LESS])],
    ..oracle::AYSEN_BUREAUCRATS
};
