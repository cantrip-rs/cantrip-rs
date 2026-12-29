use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "I, II — Mill two cards, then you may return a creature card from your graveyard to your hand." (CR 701.17a, 608.2c): the
/// choice is made after the mill, and is not a target.
fn mill_then_may_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::mill_then_return_a_card(g, item, 2, select::creature_cards(select::up_to(1)))
}

/// "III — Return all land cards from your graveyard to the battlefield, then shuffle your graveyard into your library."
/// (CR 101.4, 608.2c, 701.24a): the lands enter at once, and what is left of the graveyard is shuffled in. The Saga is still on
/// the battlefield.
fn return_lands_then_shuffle(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let lands: Vec<(ObjectId, PlayerId)> =
        g.state().graveyard_cards(you).filter(|&card| g.chars(card).is(CardType::Land)).map(|card| (card, you)).collect();
    g.put_all_onto_battlefield(&lands)?;
    g.end_sentence();
    library::shuffle_graveyard_into_library(g, you);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, mill_then_may_return, "I \u{2014} Mill two cards, then you may return a creature card from your graveyard to your hand."),
        chapter(2, mill_then_may_return, "II \u{2014} Mill two cards, then you may return a creature card from your graveyard to your hand."),
        chapter(3, return_lands_then_shuffle, "III \u{2014} Return all land cards from your graveyard to the battlefield, then shuffle your graveyard into your library."),
    ],
    ..oracle::THE_MENDING_OF_DOMINARIA
};
