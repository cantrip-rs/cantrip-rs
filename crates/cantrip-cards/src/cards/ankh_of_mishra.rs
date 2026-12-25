use cantrip_api::*;
use cantrip_mechanics::{effects::ping_subject_controller, triggers::a_land_enters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, a_land_enters),
            ping_subject_controller::<2>,
            "Whenever a land enters, this artifact deals 2 damage to that land's controller.",
        ),
    ],
    ..oracle::ANKH_OF_MISHRA
};
