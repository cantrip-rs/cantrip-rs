use cantrip_api::*;
use cantrip_mechanics::{copy, discard_chosen, targets};
use cantrip_oracle as oracle;

/// Target player discards two cards, their choice. Then that player may copy this spell and choose a new target for
/// the copy (CR 707.10, 707.10c).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.target(0).player() else { return Ok(()) };
    discard_chosen(g, player, item.object, 2)?;
    copy::may_copy_this_spell(g, item, player)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effect),
    ..oracle::CHAIN_OF_SMOG
};
