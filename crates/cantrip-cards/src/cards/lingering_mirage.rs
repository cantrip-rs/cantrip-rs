use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, lands::sub, statics::set_land_type, targets, triggers};
use cantrip_oracle as oracle;

/// "Enchant land" (CR 702.5a, 303.4a). "Enchanted land is an Island." (CR 305.7, layer 4): the land loses its other land types and
/// gains the Island subtype, so it taps for {U} (CR 613.1d). Unlike Spreading Seas, it draws no card.
/// Cycling {2} (CR 702.29a): the card is discarded from hand to draw a card.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::LAND),
    statics: &[sets_land_subtypes(attached_object, set_land_type::<{ sub(Subtype::Island) }>, "Enchanted land is an Island.")],
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    ..oracle::LINGERING_MIRAGE
};
