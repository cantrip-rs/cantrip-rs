use cantrip_api::*;
use cantrip_mechanics::triggers::PLUS_ONE_COUNTERS_PUT_ON_THIS;
use cantrip_mechanics::{adapt, library, select};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a card named Growth-Chamber Guardian?",
    "Reveal it and put it into your hand, then shuffle",
    "Search",
    "Don't search",
);

/// "You may search your library for a card named Growth-Chamber Guardian, reveal it, put it into your hand, then shuffle" (CR 701.23):
/// asked first; declining skips the search and the shuffle.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_for_cards_named_to_hand(g, item, &CARD, select::up_to(1), &ASK)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{G}"), adapt::adapt_this::<2>, "{2}{G}: Adapt 2."),
        triggered(
            PLUS_ONE_COUNTERS_PUT_ON_THIS,
            search,
            "Whenever one or more +1/+1 counters are put on this creature, you may search your library for a card named Growth-Chamber Guardian, reveal it, put it into your hand, then shuffle.",
        ),
    ],
    ..oracle::GROWTH_CHAMBER_GUARDIAN
};
