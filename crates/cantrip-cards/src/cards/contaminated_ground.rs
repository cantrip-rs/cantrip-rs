use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, lands::sub, statics::set_land_type, targets, triggers::ATTACHED_PERMANENT_BECOMES_TAPPED};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Enchant land" (CR 702.5a, 303.4a).
    enchant: Some(targets::LAND),
    // "Enchanted land is a Swamp." (CR 305.7, layer 4).
    statics: &[sets_land_subtypes(attached_object, set_land_type::<{ sub(Subtype::Swamp) }>, "Enchanted land is a Swamp.")],
    abilities: &[triggered(
        ATTACHED_PERMANENT_BECOMES_TAPPED,
        effects::lose_life_subject_controller::<2>,
        "Whenever enchanted land becomes tapped, its controller loses 2 life.",
    )],
    ..oracle::CONTAMINATED_GROUND
};
