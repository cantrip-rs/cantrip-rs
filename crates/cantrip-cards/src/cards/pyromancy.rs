use cantrip_api::*;
use cantrip_mechanics::{damage_target, hand, targets};
use cantrip_oracle as oracle;

/// "{3}, Discard a card at random: This enchantment deals damage to any target equal to the mana value of the discarded card."
/// (CR 120.3, 202.3): the card discarded as the cost is read as it was discarded (the mana cost is not a numbered cost part, so
/// the discard is part 0, as in Land's Edge), and its mana value is the damage dealt to the first target if that target is still
/// legal (CR 608.2b).
fn damage_equal_to_discarded_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let amount = g
        .history()
        .ability_cost_objects(item.serial, CostPart(0))
        .filter_map(|card| g.obj(card).became)
        .find(|&card| hand::discarded_chars(g, card).is_some())
        .map_or(0, |card| g.mana_value(card));
    damage_target(g, item, 0, amount);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}").and(discard_cards_at_random(1)),
        damage_equal_to_discarded_mana_value,
        "{3}, Discard a card at random: This enchantment deals damage to any target equal to the mana value of the discarded card.",
    )
    .targets(&[targets::ANY])],
    ..oracle::PYROMANCY
};
