use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "Reveal cards from the top of your library until you reveal a nonland card, then put all cards revealed this way into your
/// hand" (CR 701.20): the nonland card and the lands before it, all revealed, all go to hand. A library of lands is revealed whole.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (found, rest) = library::reveal_until(g, item.controller, &|q, card| !q.chars(card).is(CardType::Land));
    let revealed: Vec<ObjectId> = found.into_iter().chain(rest).collect();
    g.return_to_hand_revealed(&revealed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ..oracle::TREASURE_HUNT
};
