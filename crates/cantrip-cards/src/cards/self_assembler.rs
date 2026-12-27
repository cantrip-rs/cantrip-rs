use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for an Assembly-Worker creature card?",
    "Reveal it and put it into your hand, then shuffle",
    "Search",
    "Don't search",
);

const ASSEMBLY_WORKER_CARD: Selection = Selection::of(
    select::up_to(1),
    &[select::CREATURE, select::subtype_card(Subtype::AssemblyWorker)],
)
.called("Assembly-Worker creature");

/// "You may search your library for an Assembly-Worker creature card, reveal it, put it into your hand, then shuffle" (CR
/// 701.23).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_to_hand(g, item, &ASK, ASSEMBLY_WORKER_CARD)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        search,
        "When this creature enters, you may search your library for an Assembly-Worker creature card, reveal it, put it into your hand, then shuffle.",
    )],
    ..oracle::SELF_ASSEMBLER
};
