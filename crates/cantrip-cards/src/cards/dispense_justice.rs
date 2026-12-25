use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, sacrifice_one_of, targets};
use cantrip_oracle as oracle;

/// "Target player sacrifices an attacking creature of their choice. Metalcraft — That player sacrifices two attacking creatures of
/// their choice instead if you control three or more artifacts" (CR 701.21a): the choice is the target player's, among the
/// creatures attacking as this resolves; the artifact count is the caster's, read as it resolves (CR 608.2h).
fn sacrifice_attacker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let count = if artifacts_you_control(g, item.controller) >= 3 { 2 } else { 1 };
    let attacking: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.is_attacking(id)).collect();
    sacrifice_one_of(g, player, item.object, count, attacking)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], sacrifice_attacker), ..oracle::DISPENSE_JUSTICE };
