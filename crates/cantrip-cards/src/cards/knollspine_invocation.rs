use cantrip_api::*;
use cantrip_mechanics::{damage_target, mana_value_x, targets};
use cantrip_oracle as oracle;

/// "A card": any card of the hand; its mana value is the cost's measure (CR 202.3).
fn a_card(_: &dyn Query, _: &Asker, _: ObjectId) -> bool {
    true
}

/// "This enchantment deals X damage to any target" (CR 120.3): the one X announced with the activation, which its {X} and its
/// discard were both paid for (CR 107.3a, 601.2b by way of 602.2b).
fn deal_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_target(g, item, 0, item.x as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{X}").and(measured(&mana_value_x::DISCARD, a_card)),
        deal_x,
        "{X}, Discard a card with mana value X: This enchantment deals X damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::KNOLLSPINE_INVOCATION
};
