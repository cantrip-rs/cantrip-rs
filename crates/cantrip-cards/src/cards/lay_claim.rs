use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, targets, triggers};
use cantrip_oracle as oracle;

/// "Enchant permanent" (CR 303.4a) and "You control enchanted permanent." (CR 613.1b, layer 2), for as long as it is attached.
/// Cycling {2} (CR 702.29a): the card is discarded from hand to draw a card.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::PERMANENT),
    statics: &[control_changing(attached_object, "You control enchanted permanent.")],
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    ..oracle::LAY_CLAIM
};
