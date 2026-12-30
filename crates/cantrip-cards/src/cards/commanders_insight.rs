use cantrip_api::*;
use cantrip_mechanics::{commander, targets};
use cantrip_oracle as oracle;

/// "Target player draws X cards plus an additional card for each time they've cast a commander from the command zone this game" (CR
/// 121.2, 903.8): one draw of that many, with the target's own casts counted as the spell resolves.
fn target_draws_x_and_more(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let casts = commander::times_cast_a_commander_from_the_command_zone(&*g, player);
    g.draw(player, item.x + casts);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], target_draws_x_and_more), ..oracle::COMMANDERS_INSIGHT };
