use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Discard your hand. Search your library for three cards, put them into your hand, then shuffle." (CR 701.9a, 701.23, 701.24a):
/// the hand is discarded first, so the three cards found are not discarded with it.
fn discard_hand_then_search_for_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    g.discard_hand(player);
    let found = library::search(g, player, player, item.object, SearchDestination::Hand, select::cards(select::exactly(3)))?;
    library::put_found_into_hand(g, player, &found, false);
    g.shuffle(player);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], discard_hand_then_search_for_three),
    ..oracle::BEHOLD_THE_BEYOND
};
