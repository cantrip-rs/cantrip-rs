use cantrip_api::*;
use cantrip_mechanics::{attach, statics::plus_pt, targets, triggers};
use cantrip_oracle as oracle;

/// "Enchant creature" (CR 303.4a) and "Enchanted creature gets +2/+5." (CR 611.3a, 613.4c).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(Layer::PtModify, attach::attached_object, plus_pt::<2, 5>, "Enchanted creature gets +2/+5.")],
    abilities: &[triggers::cycling(mana("{3}"), "Cycling {3} ({3}, Discard this card: Draw a card.)")],
    ..oracle::IMPROVISED_ARMOR
};
