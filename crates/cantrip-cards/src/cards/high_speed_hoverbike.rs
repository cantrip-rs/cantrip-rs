use cantrip_api::*;
use cantrip_mechanics::{crew::crew, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::tap_targets, "When this Vehicle enters, tap up to one target creature.")
            .targets(&[targets::CREATURE.between(0, 1)]),
        crew(1, "Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::HIGH_SPEED_HOVERBIKE
};
