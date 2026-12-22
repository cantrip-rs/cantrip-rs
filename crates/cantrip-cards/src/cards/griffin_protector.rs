use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        triggered(
        ANOTHER_CREATURE_YOU_CONTROL_ENTERS,
        effects::this_gets::<1, 1>,
        "Whenever another creature you control enters, this creature gets +1/+1 until end of turn.",
    ),
    ],
    ..oracle::GRIFFIN_PROTECTOR
};
