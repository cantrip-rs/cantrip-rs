use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{U}"), effects::tap_targets, "{2}{U}: Tap target creature with flying.")
        .targets(&[targets::CREATURE_WITH_FLYING])],
    ..oracle::AIR_SERVANT
};
