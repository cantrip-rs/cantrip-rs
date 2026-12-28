use cantrip_api::*;
use cantrip_mechanics::library::{ask_may_search, find_to_battlefield};
use cantrip_mechanics::{select, triggers};
use cantrip_oracle as oracle;

const SEARCH: Question = Question::new(
    "SearchLibrary",
    "search your library for a basic land card or a Desert card?",
    "Put it onto the battlefield, then shuffle",
    "Search",
    "Don't search",
);

/// "You may search your library for a basic land card or a Desert card, put it onto the battlefield, then shuffle" (CR 701.23): asked
/// first, and a declined search shuffles nothing. The land enters untapped.
fn may_search_for_a_basic_land_or_desert_onto_the_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !ask_may_search(g, item.controller, item.object, &SEARCH)? {
        return Ok(());
    }
    find_to_battlefield(g, item.controller, item.object, select::BASIC_LAND_OR_DESERT_CARD, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::cycling(mana("{3}{G}"), "Cycling {3}{G} ({3}{G}, Discard this card: Draw a card.)"),
        triggered(
            triggers::YOU_CYCLE_THIS_CARD,
            may_search_for_a_basic_land_or_desert_onto_the_battlefield,
            "When you cycle this card, you may search your library for a basic land card or a Desert card, put it onto the battlefield, then shuffle.",
        ),
    ],
    ..oracle::SHEFET_MONITOR
};
