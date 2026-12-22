use cantrip_api::*;
use cantrip_mechanics::{creature_cards_in_graveyard, pump, targets, triggers};
use cantrip_oracle as oracle;

/// "Constellation — Whenever this enchantment or another enchantment you control enters, target creature gets +X/+X until end of
/// turn, where X is the number of creature cards in your graveyard." X is counted once, as the ability resolves
/// (the ruling; CR 608.2h), and stays that for the turn.
fn target_creature_gets_plus_x_for_creature_cards_in_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = creature_cards_in_graveyard(g, item.controller) as i32;
    pump(g, item.object, creature, x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::ENCHANTMENT }>),
        target_creature_gets_plus_x_for_creature_cards_in_your_graveyard,
        "Constellation — Whenever this enchantment or another enchantment you control enters, target creature gets +X/+X until end of turn, where X is the number of creature cards in your graveyard.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::STRENGTH_FROM_THE_FALLEN
};
