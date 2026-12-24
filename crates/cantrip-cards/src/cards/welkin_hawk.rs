use cantrip_api::*;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a card named Welkin Hawk?",
    "Reveal it and put it into your hand, then shuffle",
    "Search",
    "Don't search",
);

/// "When this creature dies, you may search your library for a card named Welkin Hawk, reveal that card, put it into your
/// hand, then shuffle" (CR 701.23): asked first; declining skips the search and the shuffle.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    library::may_search_named_to_hand(g, item.controller, item.object, card, &ASK)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        search,
        "When this creature dies, you may search your library for a card named Welkin Hawk, reveal that card, put it into your hand, then shuffle.",
    )],
    ..oracle::WELKIN_HAWK
};
