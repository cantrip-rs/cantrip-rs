use cantrip_api::*;
use cantrip_mechanics::library::{ask_may_search, find_to_battlefield};
use cantrip_mechanics::{select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for an enchantment card with mana value 3 or less?",
    "Put it onto the battlefield, then shuffle",
    "Search",
    "Don't search",
);

/// "Whenever Zur attacks, you may search your library for an enchantment card with mana value 3 or less, put it onto the battlefield,
/// then shuffle" (CR 701.23): asked first, and a declined search looks at nothing and shuffles nothing.
fn search_for_an_enchantment_onto_the_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may_search(g, item.controller, item.object, &ASK)? {
        find_to_battlefield(g, item.controller, item.object, select::ENCHANTMENT_CARD.with(select::mana_value_at_most(3)), false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        search_for_an_enchantment_onto_the_battlefield,
        "Whenever Zur attacks, you may search your library for an enchantment card with mana value 3 or less, put it onto the battlefield, then shuffle.",
    )],
    ..oracle::ZUR_THE_ENCHANTER
};
