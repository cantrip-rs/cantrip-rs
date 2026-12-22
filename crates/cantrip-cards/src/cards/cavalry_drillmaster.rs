use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::target_creature_gets_and_gains_first_strike::<2, 0>,
        "When this creature enters, target creature gets +2/+0 and gains first strike until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::CAVALRY_DRILLMASTER
};
