use cantrip_api::*;
use cantrip_mechanics::{attach, statics::plus_pt, targets, triggers};
use cantrip_oracle as oracle;

/// "Enchant creature" (CR 303.4a) and "Enchanted creature gets -1/-1." (CR 613.4c), with its cycling ability (CR 702.29a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    statics: &[static_ability(Layer::PtModify, attach::attached_object, plus_pt::<-1, -1>, "Enchanted creature gets -1/-1.")],
    enchant: Some(targets::CREATURE),
    ..oracle::SICKEN
};
