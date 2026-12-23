use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::ATTACHED_PERMANENT_BECOMES_TAPPED};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Enchant nonbasic land" (CR 702.5a, 303.4a).
    enchant: Some(targets::NONBASIC_LAND),
    abilities: &[triggered(ATTACHED_PERMANENT_BECOMES_TAPPED, effects::destroy_the_land_that_became_tapped, "When enchanted land becomes tapped, destroy it.")],
    ..oracle::UNCONTROLLED_INFESTATION
};
