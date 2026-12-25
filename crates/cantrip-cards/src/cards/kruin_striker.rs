use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS,
        effects::this_gets_and_gains_trample::<1, 0>,
        "Whenever another creature you control enters, this creature gets +1/+0 and gains trample until end of turn.",
    )],
    ..oracle::KRUIN_STRIKER
};
