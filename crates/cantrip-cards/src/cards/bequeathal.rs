use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::ATTACHED_CREATURE_DIES_ABOUT_IT};
use cantrip_oracle as oracle;

/// "When enchanted creature dies, you draw two cards." (CR 603.10a): the Aura's controller draws, as the creature leaves the battlefield.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        ATTACHED_CREATURE_DIES_ABOUT_IT,
        |g, item| effects::draw(g, item, 2),
        "When enchanted creature dies, you draw two cards.",
    )],
    ..oracle::BEQUEATHAL
};
