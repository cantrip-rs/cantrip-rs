use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::target_creature_gets::<0, 1>, "When this creature enters, target creature gets +0/+1 until end of turn.")
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::TENTH_DISTRICT_GUARD
};
