use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a Dragon card?",
    "Reveal it, put it into your hand, then shuffle",
    "Search",
    "Don't search",
);

const DRAGON_CARD: Selection = Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Dragon)]).called("Dragon");

/// "When this creature dies, you may search your library for a Dragon card, reveal it, put it into your hand, then shuffle" (CR 701.23,
/// 603.10a): asked first; declining skips the search and the shuffle.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_to_hand(g, item, &ASK, DRAGON_CARD)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        search,
        "When this creature dies, you may search your library for a Dragon card, reveal it, put it into your hand, then shuffle.",
    )],
    ..oracle::DRACONIC_MURALISTS
};
