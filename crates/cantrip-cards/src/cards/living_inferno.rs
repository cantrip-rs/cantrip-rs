use cantrip_api::*;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, fight::divided_damage_then_each_strikes_back, "{T}: This creature deals damage equal to its power divided as you choose among any number of target creatures. Each of those creatures deals damage equal to its power to this creature.")
            .targets(&[TargetSpec { min: 0, max: TargetSpec::ANY_NUMBER, ..targets::CREATURE }])
            .divide(fight::POWER_OF_THIS_DIVIDED),
    ],
    ..oracle::LIVING_INFERNO
};
