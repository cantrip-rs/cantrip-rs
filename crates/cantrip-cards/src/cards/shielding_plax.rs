use cantrip_api::*;
use cantrip_mechanics::{attach, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Enchanted creature can't be the target of spells or abilities your opponents control." is a rule of the Aura's
/// (`attach::ENCHANTED_CANT_BE_TARGET_OF_YOUR_OPPONENTS`): what is already targeting it stays.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(triggers::THIS_ENTERS, effects::draw_a_card, "When this Aura enters, draw a card.")],
    targeting_rules: &[attach::ENCHANTED_CANT_BE_TARGET_OF_YOUR_OPPONENTS],
    ..oracle::SHIELDING_PLAX
};
