use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Discard all the cards in your hand, then draw that many cards" (CR 701.9, 121.1, 608.2c): the cards really discarded are
/// counted, so an empty hand draws nothing.
fn discard_hand_then_draw_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let discarded = g.discard_hand(item.controller).len() as u32;
    g.draw(item.controller, discarded);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Retrace]),
    spell: spell(&[], discard_hand_then_draw_that_many),
    ..oracle::DECAYING_TIME_LOOP
};
