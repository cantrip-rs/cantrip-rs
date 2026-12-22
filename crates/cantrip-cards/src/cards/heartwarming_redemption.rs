use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, effects};
use cantrip_oracle as oracle;

/// "Discard all the cards in your hand, then draw that many cards plus one. You gain life equal to the number of cards in your
/// hand." The life is the hand after the draw, so the cards just drawn count.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::discard_hand_then_draw_that_many::<1>(g, item)?;
    let life = cards_in_hand(g, item.controller) as i32;
    g.gain_life(item.controller, life);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::HEARTWARMING_REDEMPTION };
