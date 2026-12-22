use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::target_creature_gets::<1, 1>, "When this creature enters, target creature you control gets +1/+1 until end of turn.")
            .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::HERALD_OF_THE_FAIR
};
