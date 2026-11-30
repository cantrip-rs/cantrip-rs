use cantrip_api::*;
use cantrip_mechanics::{discard_at_random, library, select};
use cantrip_oracle as oracle;

/// "Search your library for a card, put that card into your hand, discard a card at random, then shuffle." (CR 701.23a,
/// 701.9b, 701.24a.) A search for "a card" takes one if the library has any (CR 701.23b). The card found is in the hand
/// before the discard, so it may be the card discarded (the ruling), and the library is shuffled last (CR 608.2c): a card
/// put into it by the discard (Library of Leng) is shuffled in with the rest.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let me = item.controller;
    let found = library::search(g, me, me, item.object, SearchDestination::Hand, select::CARD)?;
    library::put_found_into_hand(g, me, &found, false);
    discard_at_random(g, me, 1);
    g.shuffle(me);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::GAMBLE };
