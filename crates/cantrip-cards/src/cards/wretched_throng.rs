use cantrip_api::*;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a card named Wretched Throng?",
    "Reveal it and put it into your hand, then shuffle",
    "Search",
    "Don't search",
);

/// "When this creature dies, you may search your library for a card named Wretched Throng, reveal it, put it into your
/// hand, then shuffle" (CR 701.23): asked first; declining skips the search and the shuffle. The card is the one that
/// died, so a copy in the library is found, not this one (it is in the graveyard by then).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    library::may_search_named_to_hand(g, item.controller, item.object, card, &ASK)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        search,
        "When this creature dies, you may search your library for a card named Wretched Throng, reveal it, put it into your hand, then shuffle.",
    )],
    ..oracle::WRETCHED_THRONG
};
