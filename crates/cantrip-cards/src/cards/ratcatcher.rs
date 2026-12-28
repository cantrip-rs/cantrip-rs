use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a Rat card?",
    "Reveal it, put it into your hand, then shuffle",
    "Search",
    "Don't search",
);

/// "A Rat card": any card with the subtype Rat, creature or not.
const RAT_CARD: Selection = Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Rat)]).called("Rat");

/// "You may search your library for a Rat card, reveal it, put it into your hand, then shuffle" (CR 701.23): asked first; declining
/// skips the search and the shuffle.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_to_hand(g, item, &ASK, RAT_CARD)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        search,
        "At the beginning of your upkeep, you may search your library for a Rat card, reveal it, put it into your hand, then shuffle.",
    )],
    ..oracle::RATCATCHER
};
