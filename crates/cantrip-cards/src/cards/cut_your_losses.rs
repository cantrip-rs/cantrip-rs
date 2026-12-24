use cantrip_api::*;
use cantrip_mechanics::{casualty, targets};
use cantrip_oracle as oracle;

/// "Target player mills half their library, rounded down." (CR 701.17, 107.1a) Casualty 2 copies the spell (CR 702.153a, 707.10),
/// and the copy may target a new player (CR 707.10c). A library of one card mills nothing.
fn mill_half_rounded_down(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let half = g.state().zone(Zone::library(player)).len() as u32 / 2;
    g.mill(player, half);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], mill_half_rounded_down),
    optional_cost: Some(casualty::optional::<2>()),
    labels: &["Cast without casualty", "Casualty 2: sacrifice a creature with power 2 or greater"],
    abilities: &[casualty::trigger("Casualty 2 (As you cast this spell, you may sacrifice a creature with power 2 or greater. When you do, copy this spell and you may choose a new target for the copy.)")],
    ..oracle::CUT_YOUR_LOSSES
};
