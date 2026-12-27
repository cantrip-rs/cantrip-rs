use cantrip_api::*;
use cantrip_mechanics::{lands::sub, library, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a basic Forest or Island card?",
    "Put it onto the battlefield, then shuffle",
    "Search",
    "Don't search",
);

/// "A basic Forest or Island card" (CR 205.4a, 305.6), both land types read through this card's words (CR 612.2).
const BASIC_FOREST_OR_ISLAND_CARD: Selection = Selection::of(
    select::up_to(1),
    &[select::BASIC_LAND, select::subtype_card_of_either::<{ sub(Subtype::Forest) }, { sub(Subtype::Island) }>()],
)
.called("basic Forest or Island");

/// "You may search your library for a basic Forest or Island card, put it onto the battlefield, then shuffle" (CR 701.23). The
/// "may" is asked first; declining skips the search and the shuffle. The land enters untapped.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if library::ask_may_search(g, item.controller, item.object, &ASK)? {
        library::find_to_battlefield(g, item.controller, item.object, BASIC_FOREST_OR_ISLAND_CARD, false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        search,
        "When this creature enters, you may search your library for a basic Forest or Island card, put it onto the battlefield, then shuffle.",
    )],
    ..oracle::QUANDRIX_CULTIVATOR
};
