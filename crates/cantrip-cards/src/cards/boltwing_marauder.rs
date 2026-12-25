use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS,
        effects::target_creature_gets::<2, 0>,
        "Whenever another creature you control enters, target creature gets +2/+0 until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::BOLTWING_MARAUDER
};
