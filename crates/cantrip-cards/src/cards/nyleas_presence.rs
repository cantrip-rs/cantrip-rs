use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics::every_basic_land_type, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::LAND),
    abilities: &[triggered(THIS_ENTERS, |g, item| effects::draw(g, item, 1), "When this Aura enters, draw a card.")],
    // "Enchanted land is every basic land type in addition to its other types." (CR 305.7, layer 4).
    statics: &[static_ability(Layer::Type, attached_object, every_basic_land_type, "Enchanted land is every basic land type in addition to its other types.")],
    ..oracle::NYLEAS_PRESENCE
};
