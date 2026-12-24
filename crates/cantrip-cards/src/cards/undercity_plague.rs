use cantrip_api::*;
use cantrip_mechanics::{cipher, effects, sacrifice_chosen, targets};
use cantrip_oracle as oracle;

/// "Target player loses 1 life, discards a card, then sacrifices a permanent of their choice. Cipher" (CR 608.2c, 119.3, 701.9a,
/// 701.21a, 702.99a): the target player does all three in that order, choosing what to discard and what to sacrifice.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    effects::target_player_loses_life::<1>(g, item)?;
    effects::target_player_discards::<1>(g, item)?;
    sacrifice_chosen(g, player, item.object, 1, |_| true)?;
    cipher::encode(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effect),
    statics: &[cipher::STATIC],
    delayed: &[cipher::TRIGGER],
    ..oracle::UNDERCITY_PLAGUE
};
