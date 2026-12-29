use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics::have_flying, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this Aura enters, draw two cards." (CR 603.6a) and "Enchanted creature has flying." (CR 702.9).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(THIS_ENTERS, |g, item| effects::draw(g, item, 2), "When this Aura enters, draw two cards.")],
    statics: &[static_ability(Layer::Ability, attached_object, have_flying, "Enchanted creature has flying.")],
    ..oracle::FLIGHT_OF_FANCY
};
