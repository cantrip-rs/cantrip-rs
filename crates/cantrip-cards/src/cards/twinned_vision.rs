use cantrip_api::*;
use cantrip_mechanics::{cast_from_your_hand, flashback};
use cantrip_oracle as oracle;

/// "Draw a card. If this spell wasn't cast from your hand, draw two cards instead." Where it was cast from is the zone recorded
/// on the spell (CR 601.2a), and "your hand" is its controller's own (CR 109.5, 400.3, `cast_from_your_hand`): one cast from
/// another player's hand, or taken over on the stack after its owner cast it, was not cast from its controller's hand. A copy
/// was never cast, so it is not "cast from your hand" and draws two.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let from_hand = cast_from_your_hand(g, item.object, item.controller);
    g.draw(item.controller, if from_hand { 1 } else { 2 });
    Ok(())
}

/// "Flashback—{1}{U/R}{U/R}, Discard a card." (CR 702.34a): the discard is an additional cost of this way (CR 118.8).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ways: &[flashback::way(cost("{1}{U/R}{U/R}").and(discard_cards(1)), "Flashback\u{2014}{1}{U/R}{U/R}, Discard a card")],
    ..oracle::TWINNED_VISION
};
