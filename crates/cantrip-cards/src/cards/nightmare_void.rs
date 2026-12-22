use cantrip_api::*;
use cantrip_mechanics::{dredge::dredge, hand::discard_chosen_from_revealed_hand, targets};
use cantrip_oracle as oracle;

/// "Target player reveals their hand. You choose a card from it. That player discards that card." (CR 701.20a, 701.9a): any card,
/// a land too.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    discard_chosen_from_revealed_hand(g, item, player, Purpose::TakeFromHand, |_, _| true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effect),
    replacements: &[dredge::<2>()],
    ..oracle::NIGHTMARE_VOID
};
