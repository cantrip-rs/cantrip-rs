use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for an Elemental card?",
    "Reveal it, then shuffle and put that card on top of your library",
    "Search",
    "Don't search",
);

const ELEMENTAL_CARD: Selection = Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Elemental)]).called("Elemental");

/// "When this creature enters, you may search your library for an Elemental card, reveal it, then shuffle and put that card on top" (CR 701.23):
/// asked first; declining looks at nothing and shuffles nothing.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_to_top(g, item, &ASK, ELEMENTAL_CARD)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        search,
        "When this creature enters, you may search your library for an Elemental card, reveal it, then shuffle and put that card on top.",
    )],
    ..oracle::FLAMEKIN_HARBINGER
};
