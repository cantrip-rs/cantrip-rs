use cantrip_api::*;
use cantrip_mechanics::{choose, hand, library, select, triggers};
use cantrip_oracle as oracle;

/// "You may discard a nonland card. If you do, search your library for a card with the same mana value as that card, reveal it,
/// put it into your hand, then shuffle" (CR 608.2d, 701.9a, 701.23): the choice is asked with any card in hand, so a hand of lands
/// does not show itself (CR 400.2). The mana value is that of the discarded card where it went (CR 202.3); of one whose
/// characteristics are undefined there (CR 701.9c) no card has the same, and the library is searched and shuffled all the same.
fn discard_and_search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    let Some(&chosen) = choose::select(g, you, item.object, Purpose::Discard, hand, select::NONLAND_CARD)?.first() else { return Ok(()) };
    let Some(&card) = g.discard_together(&[chosen]).first() else { return Ok(()) };
    let find = match hand::discarded_chars(&*g, card) {
        Some(_) => select::cards(select::up_to(1)).with(select::mana_value_exactly(g.mana_value(card))),
        None => select::cards(select::up_to(0)),
    };
    library::find_to_hand(g, you, item.object, find, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BECOMES_UNTAPPED,
        discard_and_search,
        "Inspired — Whenever this creature becomes untapped, you may discard a nonland card. If you do, search your library for a card with the same mana value as that card, reveal it, put it into your hand, then shuffle.",
    )],
    ..oracle::DISCIPLE_OF_DECEIT
};
