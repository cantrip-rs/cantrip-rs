use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, targets};
use cantrip_oracle as oracle;

/// "Target player draws X cards and loses X life, where X is the number of artifacts you control." (CR 107.3c, 121.1,
/// 119.3, 608.2h): the artifacts are counted once, as the spell resolves, and "you" is the caster, not the target.
fn draw_and_lose_for_each_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let x = artifacts_you_control(g, item.controller) as u32;
    g.draw(player, x);
    g.lose_life(player, x as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], draw_and_lose_for_each_artifact), ..oracle::MONUMENTAL_CORRUPTION };
