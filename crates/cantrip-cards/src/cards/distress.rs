use cantrip_api::*;
use cantrip_mechanics::{hand, targets};
use cantrip_oracle as oracle;

/// "Target player reveals their hand. You choose a nonland card from it. That player discards that card." (CR 701.20a, 701.9a).
/// The target may be the caster: its hand is revealed to everyone, as it is for any player (CR 701.20a). Nothing happens if the
/// target is no longer legal (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    hand::discard_chosen_nonland_from_revealed_hand(g, item, player)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], effect), ..oracle::DISTRESS };
