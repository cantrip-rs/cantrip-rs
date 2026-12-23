use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, lands::sub, statics::set_land_type, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Enchant land" (CR 702.5a, 303.4a).
    enchant: Some(targets::LAND),
    // "Enchanted land is an Island." (CR 305.7, layer 4: the land it is attached to).
    statics: &[sets_land_subtypes(attached_object, set_land_type::<{ sub(Subtype::Island) }>, "Enchanted land is an Island.")],
    ..oracle::SEAS_CLAIM
};
