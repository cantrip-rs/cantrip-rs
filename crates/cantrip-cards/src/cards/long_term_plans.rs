use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for a card, then shuffle and put that card third from the top" (CR 701.23, 701.24b): any card, not shown, left
/// out of the shuffle; with fewer than two other cards it goes to the bottom (the ruling). Putting it there is one action, so a top
/// card shown meanwhile is only the one the library ends with (CR 401.5).
fn search_and_put_third(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let found = library::search(g, you, you, item.object, SearchDestination::TopOfLibrary, select::CARD)?;
    g.settle_once(&mut |g| {
        for card in library::shuffle_and_put_on_top(g, you, &found) {
            g.place_in_library(card, 2);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], search_and_put_third), ..oracle::LONG_TERM_PLANS };
