use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics::plus_pt, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature gets +1/+1." (CR 613.4c) and "{2}, Sacrifice this Aura: Draw a card." (CR 602.2, 701.21a).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[ability(cost("{2}").and(SACRIFICE_THIS), effects::draw_a_card, "{2}, Sacrifice this Aura: Draw a card.")],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, "Enchanted creature gets +1/+1.")],
    ..oracle::CAPASHEN_STANDARD
};
