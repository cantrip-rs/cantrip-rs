use cantrip_api::*;
use cantrip_mechanics::{raid, sacrifice_chosen, targets};
use cantrip_oracle as oracle;

/// "Target opponent sacrifices a permanent of their choice" (CR 701.21a): the opponent chooses when they control more than one
/// permanent and is not asked when they control only one; with none, nothing happens.
fn target_opponent_sacrifices_a_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    sacrifice_chosen(g, player, item.object, 1, |_| true).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[raid::enters(
        target_opponent_sacrifices_a_permanent,
        "Raid \u{2014} When this creature enters, if you attacked this turn, target opponent sacrifices a permanent of their choice.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::STORM_FLEET_ARSONIST
};
