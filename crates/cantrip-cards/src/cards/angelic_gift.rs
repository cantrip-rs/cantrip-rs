use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics::have_flying, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this Aura enters, draw a card." (CR 603.6a) and "Enchanted creature has flying." (CR 702.9, 613.1f).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(THIS_ENTERS, |g, item| effects::draw(g, item, 1), "When this Aura enters, draw a card.")],
    statics: &[static_ability(Layer::Ability, attached_object, have_flying, "Enchanted creature has flying.")],
    ..oracle::ANGELIC_GIFT
};
