use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, damage_target, effects, targets};
use cantrip_oracle as oracle;

/// "Fateful Showdown deals damage to any target equal to the number of cards in your hand. Discard all the cards in your
/// hand, then draw that many cards." (CR 120.3, 608.2h, 701.9a): the hand is counted as the spell resolves, the spell itself
/// on the stack. With the target illegal the spell doesn't resolve (CR 608.2b), so nothing is discarded or drawn.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = cards_in_hand(g, item.controller) as u32;
    damage_target(g, item, 0, cards);
    g.end_sentence();
    effects::discard_hand_then_draw_that_many::<0>(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ANY], effect), ..oracle::FATEFUL_SHOWDOWN };
