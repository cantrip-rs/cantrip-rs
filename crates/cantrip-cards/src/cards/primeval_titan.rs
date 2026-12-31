use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

const SEARCH: Question = Question::new(
    "SearchLibrary",
    "search your library for up to two land cards?",
    "Put them onto the battlefield tapped, then shuffle",
    "Search",
    "Don't search",
);

/// "You may search your library for up to two land cards, put them onto the battlefield tapped, then shuffle." (CR 701.23, 701.24).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if library::ask_may_search(g, item.controller, item.object, &SEARCH)? {
        library::find_to_battlefield(g, item.controller, item.object, select::land_cards(select::up_to(2)), true)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        search,
        "Whenever this creature enters or attacks, you may search your library for up to two land cards, put them onto the battlefield tapped, then shuffle.",
    )],
    ..oracle::PRIMEVAL_TITAN
};
