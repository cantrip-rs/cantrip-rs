use cantrip_api::*;
use cantrip_mechanics::triggers::{ANOTHER_CREATURE_DIES, THIS_DIES};
use cantrip_mechanics::{effects, fight, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(ANOTHER_CREATURE_DIES, effects::plus_one_counter_on_this, "Whenever another creature dies, put a +1/+1 counter on Orca."),
        triggered(THIS_DIES, effects::damage_divided_among_targets, "When Orca dies, it deals damage equal to its power divided as you choose among any number of targets.")
            .targets(&[TargetSpec { min: 0, max: TargetSpec::ANY_NUMBER, ..targets::ANY }])
            .divide(fight::POWER_OF_THIS_DIVIDED),
    ],
    ..oracle::ORCA_SIEGE_DEMON
};
