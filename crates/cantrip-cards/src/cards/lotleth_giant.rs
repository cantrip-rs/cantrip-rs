use cantrip_api::*;
use cantrip_mechanics::{creature_cards_in_graveyard, damage_target, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Undergrowth \u{2014} When this creature enters, it deals 1 damage to target opponent for each creature card in your graveyard"
/// (CR 120.3, 608.2c): the count is made as the ability resolves, and nothing is dealt if the opponent has left the game.
fn undergrowth(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let amount = creature_cards_in_graveyard(g, item.controller) as u32;
    damage_target(g, item, 0, amount);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        undergrowth,
        "Undergrowth \u{2014} When this creature enters, it deals 1 damage to target opponent for each creature card in your graveyard.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::LOTLETH_GIANT
};
