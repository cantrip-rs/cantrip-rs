use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a Faerie card?",
    "Reveal it, then shuffle and put that card on top of your library",
    "Search",
    "Don't search",
);

const FAERIE_CARD: Selection = Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Faerie)]).called("Faerie");

/// "When this creature enters, you may search your library for a Faerie card, reveal it, then shuffle and put that card on top" (CR 701.23):
/// asked first; declining looks at nothing and shuffles nothing.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_to_top(g, item, &ASK, FAERIE_CARD)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        search,
        "When this creature enters, you may search your library for a Faerie card, reveal it, then shuffle and put that card on top.",
    )],
    ..oracle::FAERIE_HARBINGER
};
