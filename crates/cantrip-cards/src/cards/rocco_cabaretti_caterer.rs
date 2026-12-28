use cantrip_api::*;
use cantrip_mechanics::library::{ask_may_search, find_to_battlefield};
use cantrip_mechanics::{select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a creature card with mana value X or less?",
    "Put it onto the battlefield, then shuffle",
    "Search",
    "Don't search",
);

/// "You may search your library for a creature card with mana value X or less, put it onto the battlefield, then shuffle"
/// (CR 701.23, 107.3m): X is the X Rocco was cast with, which its permanent keeps. A declined search shuffles nothing.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may_search(g, item.controller, item.object, &ASK)? {
        let x = g.obj(item.object).x;
        find_to_battlefield(g, item.controller, item.object, select::CREATURE_CARD.with(select::mana_value_at_most(x)), false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        search,
        "When Rocco enters, if you cast it, you may search your library for a creature card with mana value X or less, put it onto the battlefield, then shuffle.",
    )
    .condition(triggers::if_you_cast_it)],
    ..oracle::ROCCO_CABARETTI_CATERER
};
