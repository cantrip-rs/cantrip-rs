use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, statics::have_lifelink, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature has lifelink." (CR 702.15, 613.1f): the creature has it, so its controller gains the life, not this
/// Aura's (CR 702.15b, the card's ruling).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(Layer::Ability, attached_object, have_lifelink, "Enchanted creature has lifelink.")],
    ..oracle::LIFELINK
};
