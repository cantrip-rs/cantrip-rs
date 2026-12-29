use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you discard a card, this enchantment deals 1 damage to any target and you gain 1 life." The damage and the life are
/// the shared `effects::damage_target_and_gain_life` (Agonizing Syphon does the same with 3 and 3); the trigger is
/// `triggers::YOU_DISCARD` (Containment Construct prints it too), and it has one target, any target (CR 601.2c).
fn damage_any_target_and_gain_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_target_and_gain_life(g, item, 1, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_DISCARD,
        damage_any_target_and_gain_life,
        "Whenever you discard a card, this enchantment deals 1 damage to any target and you gain 1 life.",
    )
    .targets(&[targets::ANY])],
    ..oracle::FEAST_OF_SANITY
};
