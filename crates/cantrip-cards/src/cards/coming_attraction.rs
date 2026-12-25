use cantrip_api::*;
use cantrip_mechanics::{attractions, lands};
use cantrip_oracle as oracle;

/// "Search your library for a basic land card, put it onto the battlefield tapped, then shuffle. Open an Attraction."
/// (CR 701.23, 701.51b): the Attraction is opened whether or not a land was found.
fn a_land_then_an_attraction(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::search_basic_land_to_battlefield(g, item.controller, item.object, true)?;
    g.end_sentence();
    attractions::open_an_attraction(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], a_land_then_an_attraction), ..oracle::COMING_ATTRACTION };
