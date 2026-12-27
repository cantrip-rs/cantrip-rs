use cantrip_api::*;
use cantrip_mechanics::{flashback, threshold, tokens};
use cantrip_oracle as oracle;

/// "Create two 2/2 green Bear creature tokens. Threshold — Create four 2/2 green Bear creature tokens instead if there are seven or
/// more cards in your graveyard." (CR 111.1, 608.2c): the threshold is read as the spell resolves, while the spell is on the stack, so
/// this card is never one of the seven, cast from the hand or from the graveyard with flashback (CR 702.34a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = if threshold(g, item.controller) { 4 } else { 2 };
    tokens::create(g, item.controller, &tokens::BEAR, count)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ways: &[flashback::way(cost("{5}{G}{G}"), "Flashback {5}{G}{G}")],
    ..oracle::GRIZZLY_FATE
};
