use cantrip_api::*;
use cantrip_mechanics::{copy, damage_target, effects, select, targets};
use cantrip_oracle as oracle;

/// "Chain of Plasma deals 3 damage to any target. Then that player or that permanent's controller may discard a card. If the
/// player does, they may copy this spell and may choose a new target for that copy." The discard is optional and is the
/// condition for the copy, a second choice of the same player (CR 701.9, 707.10, 707.10c). A target that has become illegal makes the whole spell fizzle (CR
/// 608.2b), so nobody is offered the discard.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_target(g, item, 0, 3);
    let target = item.target(0);
    let Some(player) = target.player().or_else(|| target.object().map(|id| g.controller(id))) else { return Ok(()) };
    if effects::may_discard(g, player, item.object, select::cards(select::up_to(1)))? {
        copy::may_copy_this_spell(g, item, player)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effect),
    ..oracle::CHAIN_OF_PLASMA
};
