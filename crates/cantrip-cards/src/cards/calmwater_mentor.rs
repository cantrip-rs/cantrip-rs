use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

static SEARCH: Question = Question::new(
    "SearchLibrary",
    "search your library for up to two creature cards with power 2 or less?",
    "Reveal them, put them into your hand, then shuffle",
    "Search",
    "Don't search",
);

/// "When this creature enters, you may search your library for up to two creature cards with power 2 or less, reveal them, put
/// them into your hand, then shuffle" (CR 701.23, 701.24): asked first, so declining searches and shuffles nothing; the search may
/// find none (CR 701.23b).
fn may_search_for_two_small_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if library::ask_may_search(g, item.controller, item.object, &SEARCH)? {
        library::find_to_hand(g, item.controller, item.object, select::creature_cards(select::up_to(2)).with(select::power_at_most(2)), true)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        may_search_for_two_small_creatures,
        "When this creature enters, you may search your library for up to two creature cards with power 2 or less, reveal them, put them into your hand, then shuffle.",
    )],
    ..oracle::CALMWATER_MENTOR
};
