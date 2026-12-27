use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for any number of cards named Andromedan Automatons?",
    "Reveal them and put them into your hand, then shuffle",
    "Search",
    "Don't search",
);

/// "You may search your library for any number of cards named Andromedan Automatons, reveal them, put them into your
/// hand, then shuffle" (CR 701.23): asked first; declining skips the search and the shuffle.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_for_cards_named_to_hand(g, item, &CARD, select::ANY_NUMBER, &ASK)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, search, "When this creature enters, you may search your library for any number of cards named Andromedan Automatons, reveal them, put them into your hand, then shuffle.")
    ],
    ..oracle::ANDROMEDAN_AUTOMATONS
};
