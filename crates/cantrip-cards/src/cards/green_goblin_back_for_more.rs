use cantrip_api::*;
use cantrip_mechanics::{effects, mayhem, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of combat on your turn, you may discard a card. If you do, each opponent discards a card." (CR 701.9, 507.1):
/// the discard is chosen as the ability resolves; with no card in hand nothing is discarded and no opponent discards.
fn may_discard_then_each_opponent_discards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::may_discard_a_card(g, item)? {
        effects::each_opponent_discards_a_card(g, item)?;
    }
    Ok(())
}

/// "Mayhem {3}{B}{B}" (CR 702.187b): cast this card from the graveyard for this cost if it was discarded this turn.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        may_discard_then_each_opponent_discards,
        "At the beginning of combat on your turn, you may discard a card. If you do, each opponent discards a card.",
    )],
    ways: &[mayhem::way(mana("{3}{B}{B}"), "Mayhem {3}{B}{B}")],
    ..oracle::GREEN_GOBLIN_BACK_FOR_MORE
};
