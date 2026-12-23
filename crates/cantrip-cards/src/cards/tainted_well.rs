use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, lands::sub, statics::set_land_type, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::LAND),
    abilities: &[triggered(THIS_ENTERS, |g, item| effects::draw(g, item, 1), "When this Aura enters, draw a card.")],
    // "Enchanted land is a Swamp." (CR 305.7, layer 4).
    statics: &[sets_land_subtypes(attached_object, set_land_type::<{ sub(Subtype::Swamp) }>, "Enchanted land is a Swamp.")],
    ..oracle::TAINTED_WELL
};
