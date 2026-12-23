use cantrip_api::*;
use cantrip_mechanics::{hand, select, targets};
use cantrip_oracle as oracle;

/// Look at the player's hand, choose as many as X cards as possible, then that player discards them (CR 608.2d, 701.9a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    hand::look_at_hand_and_discard_chosen(g, item, player, select::cards(select::as_many_as_can(u32::from(item.x))))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effect),
    ..oracle::MIND_WARP
};
