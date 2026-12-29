use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature enters, this enchantment deals 2 damage to it." (CR 603.6a, 120.3): this enchantment too, if it enters as a
/// creature, and nothing to a creature that has left the battlefield by then (CR 400.7).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_ENTERS_ABOUT_IT,
        effects::damage_that_creature::<2>,
        "Whenever a creature enters, this enchantment deals 2 damage to it.",
    )],
    ..oracle::AETHER_FLASH
};
