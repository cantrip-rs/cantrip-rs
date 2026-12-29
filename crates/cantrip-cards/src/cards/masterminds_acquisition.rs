use cantrip_api::*;
use cantrip_mechanics::{choose, library, select};
use cantrip_oracle as oracle;

/// "Put a card you own from outside the game into your hand." (CR 400.11b): not optional, and not revealed; with no card
/// outside the game nothing happens.
fn bring_a_card_from_outside(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let outside = g.outside_the_game(item.controller);
    let chosen = choose::select(g, item.controller, item.object, Purpose::PutIntoHand, outside, select::cards(select::exactly(1)))?;
    g.bring_into_hand(&chosen);
    Ok(())
}

/// "Choose one - Search your library for a card, put it into your hand, then shuffle. / Put a card you own from outside the
/// game into your hand." (CR 700.2, 701.23, 701.24).
static MODAL: ModalDef = modes(&[
    mode(library::search_for_a_card_to_hand, "Search your library for a card, put it into your hand, then shuffle."),
    mode(bring_a_card_from_outside, "Put a card you own from outside the game into your hand."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::MASTERMINDS_ACQUISITION };
