use cantrip_api::*;
use cantrip_mechanics::{hand, targets};
use cantrip_oracle as oracle;

/// "Target player reveals their hand. You choose an artifact or creature card from it. That player discards that card."
/// (CR 701.20a, 701.9a, 608.2b): any player, its caster too.
fn divest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    hand::discard_chosen_artifact_or_creature_from_revealed_hand(g, item, player)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], divest), ..oracle::DIVEST };
