use cantrip_api::*;
use cantrip_mechanics::{attractions, library};
use cantrip_oracle as oracle;

/// "Visit — Mill two cards, then return a card at random from your graveyard to your hand." (CR 701.17, 608.2c, 400.7): the
/// graveyard is read after the mill, so a card just milled may come back. The card is one of every card there, chosen by
/// `library::random_of`, and nothing is returned from an empty graveyard.
fn mill_then_return_a_card_at_random(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.mill(you, 2);
    let graveyard = g.graveyard_of(you);
    if let Some(card) = library::random_of(g, &graveyard) {
        g.return_to_hand(&[card]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[attractions::visit(
        mill_then_return_a_card_at_random,
        "Visit — Mill two cards, then return a card at random from your graveyard to your hand.",
    )],
    ..oracle::TRASH_BIN
};
