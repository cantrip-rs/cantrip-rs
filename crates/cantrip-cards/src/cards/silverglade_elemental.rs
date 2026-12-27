use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a Forest card?",
    "Put it onto the battlefield, then shuffle",
    "Search",
    "Don't search",
);

/// "You may search your library for a Forest card, put that card onto the battlefield, then shuffle" (CR 701.23). The "may" is
/// asked first; declining skips the search and the shuffle. The land enters untapped.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if library::ask_may_search(g, item.controller, item.object, &ASK)? {
        library::find_to_battlefield(g, item.controller, item.object, select::FOREST_CARD, false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        search,
        "When this creature enters, you may search your library for a Forest card, put that card onto the battlefield, then shuffle.",
    )],
    ..oracle::SILVERGLADE_ELEMENTAL
};
