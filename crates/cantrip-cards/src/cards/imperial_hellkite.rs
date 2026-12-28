use cantrip_api::*;
use cantrip_mechanics::{library, morph, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a Dragon card?",
    "Reveal it, put it into your hand, then shuffle",
    "Search",
    "Don't search",
);

const DRAGON_CARD: Selection = Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Dragon)]).called("Dragon");

/// "You may search your library for a Dragon card, reveal it, put it into your hand, then shuffle" (CR 701.23): asked first; declining
/// skips the search and the shuffle.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_to_hand(g, item, &ASK, DRAGON_CARD)
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{6}{R}{R}")), "Morph {6}{R}{R}")],
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        search,
        "When this creature is turned face up, you may search your library for a Dragon card, reveal it, put it into your hand, then shuffle.",
    )],
    ..oracle::IMPERIAL_HELLKITE
};
