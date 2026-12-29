use cantrip_api::*;
use cantrip_mechanics::{hand, select, targets};
use cantrip_oracle as oracle;

/// "Look at target player's hand and choose up to two cards from it. That player discards those cards." (CR 608.2d, 701.9a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    hand::look_at_hand_and_discard_chosen(g, item, player, select::cards(select::up_to(2)))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effect),
    ..oracle::EXTORTION
};
