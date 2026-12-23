use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::target_creature_gets_and_gains_trample::<2, 2>,
        "Whenever this creature attacks, another target creature you control gets +2/+2 and gains trample until end of turn.",
    )
    .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])],
    ..oracle::EEL_HOUNDS
};
