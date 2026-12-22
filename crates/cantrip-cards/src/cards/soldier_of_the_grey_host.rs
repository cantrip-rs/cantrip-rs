use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        triggered(THIS_ENTERS, effects::target_creature_gets::<2, 0>, "When this creature enters, target creature gets +2/+0 until end of turn.")
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::SOLDIER_OF_THE_GREY_HOST
};
