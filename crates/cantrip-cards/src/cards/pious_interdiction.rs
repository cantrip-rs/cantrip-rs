use cantrip_api::*;
use cantrip_mechanics::{attach::{enchanted_creature_cant_attack, enchanted_creature_cant_block}, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Enchant creature." (CR 303.4): the Aura is attached to a creature on the battlefield when it enters.
/// "When this Aura enters, you gain 2 life." (CR 603.6a, 119.3): an enters-the-battlefield trigger, whose life gain
/// happens on resolution.
/// "Enchanted creature can't attack or block." (CR 508.1c, 509.1b): the restriction applies to the enchanted creature for as
/// long as the Aura stays attached to it.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    attack_rules: &[enchanted_creature_cant_attack],
    block_rules: &[enchanted_creature_cant_block],
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::gain_life_amount::<2>,
        "When this Aura enters, you gain 2 life.",
    )],
    ..oracle::PIOUS_INTERDICTION
};
