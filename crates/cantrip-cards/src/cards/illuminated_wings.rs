use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics::have_flying, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature has flying." (CR 702.9) and "{2}, Sacrifice this Aura: Draw a card." (CR 602.2, 701.21a).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[ability(cost("{2}").and(SACRIFICE_THIS), effects::draw_a_card, "{2}, Sacrifice this Aura: Draw a card.")],
    statics: &[static_ability(Layer::Ability, attached_object, have_flying, "Enchanted creature has flying.")],
    ..oracle::ILLUMINATED_WINGS
};
