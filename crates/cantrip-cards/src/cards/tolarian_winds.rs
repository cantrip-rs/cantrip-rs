use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Discard all the cards in your hand, then draw that many cards." The number is the hand as it was discarded: nothing is
/// drawn from an empty hand.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::discard_hand_then_draw_that_many::<0>(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::TOLARIAN_WINDS };
