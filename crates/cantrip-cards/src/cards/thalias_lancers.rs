use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a legendary card?",
    "Reveal it and put it into your hand, then shuffle",
    "Search",
    "Don't search",
);

const LEGENDARY_CARD: Selection = Selection::of(select::up_to(1), &[select::LEGENDARY]).called("legendary");

/// "You may search your library for a legendary card, reveal it, put it into your hand, then shuffle" (CR 701.23). Any card
/// with the legendary supertype will do, whatever its card types (CR 205.4a).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_to_hand(g, item, &ASK, LEGENDARY_CARD)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        search,
        "When this creature enters, you may search your library for a legendary card, reveal it, put it into your hand, then shuffle.",
    )],
    ..oracle::THALIAS_LANCERS
};
