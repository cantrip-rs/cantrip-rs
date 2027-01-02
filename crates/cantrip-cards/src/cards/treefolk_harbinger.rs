use cantrip_api::*;
use cantrip_mechanics::{lands, library, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a Treefolk or Forest card?",
    "Reveal it, then shuffle and put that card on top of your library",
    "Search",
    "Don't search",
);

const TREEFOLK_OR_FOREST_CARD: Selection = Selection::of(
    select::up_to(1),
    &[select::subtype_card_of_either::<{ lands::sub(Subtype::Treefolk) }, { lands::sub(Subtype::Forest) }>()],
)
.called("Treefolk or Forest");

/// "When this creature enters, you may search your library for a Treefolk or Forest card, reveal it, then shuffle and put that
/// card on top." (CR 701.23): asked first; declining looks at nothing and shuffles nothing.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_to_top(g, item, &ASK, TREEFOLK_OR_FOREST_CARD)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        search,
        "When this creature enters, you may search your library for a Treefolk or Forest card, reveal it, then shuffle and put that card on top.",
    )],
    ..oracle::TREEFOLK_HARBINGER
};
