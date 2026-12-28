use cantrip_api::*;
use cantrip_mechanics::{attach, statics::have_indestructible, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature enters" is always another creature: an Aura that would be a creature can enchant nothing, so it
/// never enters (CR 303.4d, 303.4g).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(triggers::ANOTHER_CREATURE_ENTERS, attach::may_attach_to_it, "Whenever a creature enters, you may attach this Aura to that creature.")],
    statics: &[static_ability(Layer::Ability, attach::attached_object, have_indestructible, "Enchanted creature has indestructible.")],
    ..oracle::SHIELDED_BY_FAITH
};
