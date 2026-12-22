use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::target_creature_gets_and_gains_flying::<1, 1>,
        "When this creature enters, another target creature you control gets +1/+1 and gains flying until end of turn.",
    )
    .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])],
    ..oracle::IMPERIAL_AEROSAUR
};
