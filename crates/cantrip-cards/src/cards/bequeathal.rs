use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::ATTACHED_CREATURE_DIES};
use cantrip_oracle as oracle;

/// "When enchanted creature dies, you draw two cards." (CR 603.6c, 603.10a, 109.5): "you" is the Aura's controller, whoever
/// controlled the creature.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(ATTACHED_CREATURE_DIES, |g, item| effects::draw(g, item, 2), "When enchanted creature dies, you draw two cards.")],
    ..oracle::BEQUEATHAL
};
