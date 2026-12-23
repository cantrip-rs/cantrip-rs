use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::ATTACHED_PERMANENT_BECOMES_TAPPED};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            ATTACHED_PERMANENT_BECOMES_TAPPED,
            effects::destroy_the_land_that_became_tapped,
            "When enchanted land becomes tapped, destroy it.",
        ),
    ],
    enchant: Some(targets::LAND),
    ..oracle::BLIGHT
};
