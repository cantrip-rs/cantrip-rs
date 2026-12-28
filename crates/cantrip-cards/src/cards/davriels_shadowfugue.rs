use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, targets};
use cantrip_oracle as oracle;

/// "Target player discards two cards and loses 2 life" (CR 701.9a, 119.3): the target chooses the two cards, then loses 2 life,
/// however many were discarded.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        discard_chosen(g, player, item.object, 2)?;
        g.lose_life(player, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effect),
    ..oracle::DAVRIELS_SHADOWFUGUE
};
