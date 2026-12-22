use cantrip_api::*;
use cantrip_mechanics::crew;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            crew::becomes_a_creature,
            "When this Vehicle enters, it becomes an artifact creature until end of turn.",
        ),
        crew(2, "Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::FLEETWHEEL_CRUISER
};
