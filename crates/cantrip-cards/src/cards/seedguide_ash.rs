use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for up to three Forest cards?",
    "Put them onto the battlefield tapped, then shuffle",
    "Search",
    "Don't search",
);

/// "When this creature dies, you may search your library for up to three Forest cards, put them onto the battlefield tapped, then
/// shuffle" (CR 603.2, 701.23a): the search is asked first and a declined one shuffles nothing (`ask_may_search`); a search may
/// find fewer than three, or none (CR 701.23b).
fn may_search_for_up_to_three_forests_onto_the_battlefield_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if library::ask_may_search(g, item.controller, item.object, &ASK)? {
        library::find_to_battlefield(g, item.controller, item.object, select::forest_cards(select::up_to(3)), true)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        may_search_for_up_to_three_forests_onto_the_battlefield_tapped,
        "When this creature dies, you may search your library for up to three Forest cards, put them onto the battlefield tapped, then shuffle.",
    )],
    ..oracle::SEEDGUIDE_ASH
};
