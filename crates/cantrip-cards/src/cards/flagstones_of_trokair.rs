use cantrip_api::*;
use cantrip_mechanics::library::{ask_may_search, find_to_battlefield};
use cantrip_mechanics::select::{self, up_to, Selection};
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a Plains card?",
    "Put it onto the battlefield tapped, then shuffle",
    "Search",
    "Don't search",
);

/// "A Plains card" (CR 205.3i, 305.6): a land card with the subtype Plains, basic or not, read as it is in the library.
const PLAINS_CARD: Selection = Selection::of(up_to(1), &[select::subtype_card(Subtype::Plains)]).called("Plains");

/// "You may search your library for a Plains card, put it onto the battlefield tapped, then shuffle" (CR 701.23): asked first, and
/// declining skips the search and the shuffle. The controller is the one the land had when it left (CR 603.10a).
fn may_search_for_a_plains(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if !ask_may_search(g, you, item.object, &ASK)? {
        return Ok(());
    }
    find_to_battlefield(g, you, item.object, PLAINS_CARD, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::W), "{T}: Add {W}."),
        triggered(
            THIS_DIES,
            may_search_for_a_plains,
            "When Flagstones of Trokair is put into a graveyard from the battlefield, you may search your library for a Plains card, put it onto the battlefield tapped, then shuffle.",
        ),
    ],
    ..oracle::FLAGSTONES_OF_TROKAIR
};
