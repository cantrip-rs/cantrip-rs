use cantrip_api::*;
use cantrip_mechanics::{creature_cards_in_graveyard, pump, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, target creature gets +X/+X until end of turn, where X is the number of creature cards in your
/// graveyard" (CR 608.2h): counted as the ability resolves, your graveyard only. A target that has gone gets nothing.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = creature_cards_in_graveyard(g, item.controller) as i32;
    pump(g, item.object, creature, x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effect,
        "When this creature enters, target creature gets +X/+X until end of turn, where X is the number of creature cards in your graveyard.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::GNARLROOT_PALLBEARER
};
