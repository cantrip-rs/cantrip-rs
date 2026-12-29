use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever enchanted creature attacks or blocks, you gain 4 life" (CR 603.2, 119.3): the controller of the Aura gains the life.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ENCHANTED_CREATURE_ATTACKS_OR_BLOCKS,
        effects::gain_life_amount::<4>,
        "Whenever enchanted creature attacks or blocks, you gain 4 life.",
    )],
    enchant: Some(targets::CREATURE),
    ..oracle::LUMINOUS_WAKE
};
