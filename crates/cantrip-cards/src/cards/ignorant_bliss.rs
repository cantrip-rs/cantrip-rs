use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, hand, library};
use cantrip_oracle as oracle;

/// "Exile all cards from your hand face down. At the beginning of the next end step, return those cards to your hand" (CR 406.3,
/// 603.7a, 603.7c): the delayed ability is about the objects the cards became in exile. Cast during an end step, it waits for the next
/// turn's, since that step has begun.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = hand::exile_hand_face_down(g, item, item.controller);
    delayed::at_next_end_step_about(g, item, 0, &exiled);
    Ok(())
}

/// Those still exiled come back (CR 400.7), then a card is drawn whether or not any did.
fn return_them_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = library::still_exiled(g, g.event_objects(item));
    g.return_to_hand(&cards);
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    delayed: &[delayed_trigger(return_them_then_draw, "At the beginning of the next end step, return those cards to your hand, then draw a card.")],
    ..oracle::IGNORANT_BLISS
};
