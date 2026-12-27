use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a Myr card?",
    "Reveal it and put it into your hand, then shuffle",
    "Search",
    "Don't search",
);

const MYR_CARD: Selection = Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Myr)]).called("Myr");

/// "You may search your library for a Myr card, reveal it, put it into your hand, then shuffle" (CR 701.23). "Myr" is read
/// through this card's words (CR 612.2), and any Myr card will do, creature or not.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_to_hand(g, item, &ASK, MYR_CARD)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        search,
        "When this creature enters, you may search your library for a Myr card, reveal it, put it into your hand, then shuffle.",
    )],
    ..oracle::MYR_KINSMITH
};
