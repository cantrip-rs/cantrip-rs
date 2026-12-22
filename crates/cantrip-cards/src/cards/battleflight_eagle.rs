use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::target_creature_gets_and_gains_flying::<2, 2>,
        "When this creature enters, target creature gets +2/+2 and gains flying until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::BATTLEFLIGHT_EAGLE
};
